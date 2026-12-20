# Записи 739001–740000

[По модулям](README.md) · [Предыдущий том](symbols-0739.md) · [Следующий том](symbols-0741.md)

<a id="sym-739001"></a>

## FRigVMEdGraphConnectionDrawingPolicy::GetAverageConnectedPositionForPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/RigVMEdGraphConnectionDrawingPolicy.cpp, строка 221 · function

```
bool FRigVMEdGraphConnectionDrawingPolicy::GetAverageConnectedPositionForPin(UEdGraphPin * InPin,FVector2f & OutPos) const
```

AST · строки 221–245

```
223 Объявляет — FVector2f Result = FVector2f::ZeroVector;
224 Объявляет — int32 ResultCount = 0;
226 Перебор — for (UEdGraphPin* LinkedPin : InPin->LinkedTo)
228   Объявляет — FVector2f CenterPoint;
229   Если (FindPinCenter(LinkedPin, /*out*/ CenterPoint))
231     Обновляет Result операцией += с CenterPoint
232     Операция — ResultCount++
236 Если (ResultCount > 0)
238   Записывает в OutPos значение Result * (1.0f / static_cast<float>(ResultCount))
239   Возвращает true
241 Иначе
243   Возвращает false
```

<a id="sym-739002"></a>

## FRigVMEdGraphConnectionDrawingPolicy::DetermineWiringStyle

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/RigVMEdGraphConnectionDrawingPolicy.cpp, строка 247 · function

```
void FRigVMEdGraphConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FConnectionParams & Params)
```

AST · строки 247–358

```
249 Вызывает FKismetConnectionDrawingPolicy::DetermineWiringStyle(OutputPin, InputPin, Params)
250 Если (OutputPin == nullptr || InputPin == nullptr || UseLowDetailConnections())
252   Завершает вызов без значения
255 Если (OutputPin->Direction == EGPD_Input)
257   Вызывает Swap(OutputPin, InputPin)
260 Объявляет — URigVMEdGraphNode* OutputNode = Cast<URigVMEdGraphNode>(OutputPin->GetOwningNode());
261 Объявляет — URigVMEdGraphNode* InputNode = Cast<URigVMEdGraphNode>(InputPin->GetOwningNode());
262 Если (OutputNode && InputNode)
266   Если (ShouldChangeTangentForReouteControlPoint(OutputNode))
268     Записывает в Params.StartDirection значение EGPD_Input
271   Если (ShouldChangeTangentForReouteControlPoint(InputNode))
273     Записывает в Params.EndDirection значение EGPD_Output
277   Объявляет — bool bInjectionIsSelected = false;
278   Объявляет — URigVMPin* OutputModelPin = OutputNode->GetModelPinFromPinPath(OutputPin->GetName());
279   Объявляет — URigVMPin* InputModelPin = InputNode->GetModelPinFromPinPath(InputPin->GetName());
281   Если (OutputModelPin)
283     Записывает в OutputModelPin значение OutputModelPin->GetPinForLink()
284     Если (URigVMInjectionInfo* OutputInjection = OutputModelPin->GetNode()->GetInjectionInfo())
286       Если (OutputModelPin->GetNode()->IsSelected())
288         Записывает в bInjectionIsSelected значение true
293   Если (!bInjectionIsSelected)
295     Если (InputModelPin)
297       Записывает в InputModelPin значение InputModelPin->GetPinForLink()
298       Если (InputModelPin)
300         Если (URigVMInjectionInfo* InputInjection = InputModelPin->GetNode()->GetInjectionInfo())
302           Если (InputModelPin->GetNode()->IsSelected())
304             Записывает в bInjectionIsSelected значение true
311   Если (bInjectionIsSelected)
313     Записывает в Params.WireThickness значение Settings->TraceAttackWireThickness
314     Записывает в Params.WireColor значение Settings->TraceAttackColor
317   Если (OutputModelPin && InputModelPin)
320     Объявляет — bool bVisited = true;
321     Объявляет — int32 OutputInstructionIndex = OutputNode->GetInstructionIndex(false);
322     Объявляет — int32 InputInstructionIndex = InputNode->GetInstructionIndex(true);
324     Если (OutputInstructionIndex != INDEX_NONE && InputInstructionIndex != INDEX_NONE)
326       Если (FRigVMEditorAssetInterfacePtr RigBlueprint = FRigVMBlueprintUtils::FindAssetForNode(OutputNode))
328         Если (URigVMHost* Host = Cast<URigVMHost>(RigBlueprint->GetObjectBeingDebugged()))
331           Записывает в bVisited значение false
332           Если (const URigVM* VM = Host->GetVM())
334             Если (VM->WasInstructionVisitedDuringLastRun(Host->GetRigVMExtendedExecuteContext(), OutputInstructionIndex) && VM->WasInstructionVisitedDuringLastRun(Host->GetRigVMExtendedExecuteContext(), InputInstructionIndex))
337               Записывает в bVisited значение true
344     Если (bVisited)
347       Записывает в Params.WireThickness значение Settings->DefaultExecutionWireThickness
349     Иначе
351       Записывает в Params.WireColor значение Params.WireColor * 0.5f
355   Объявляет — const float FadedState = FMath::Min(OutputNode->GetFadedOutState(), InputNode->GetFadedOutState());
356   Обновляет Params.WireColor.A операцией *= с FadedState
```

<a id="sym-739003"></a>

## FRigVMEdGraphPanelNodeFactory::GetFactoryName

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/RigVMEdGraphPanelNodeFactory.cpp, строка 14 · function

```
FName FRigVMEdGraphPanelNodeFactory::GetFactoryName() const
```

AST · строки 14–17

```
16 Возвращает IRigVMEditorAssetInterface::RigVMPanelNodeFactoryName
```

<a id="sym-739004"></a>

## FRigVMEdGraphPanelNodeFactory::CreateNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/RigVMEdGraphPanelNodeFactory.cpp, строка 19 · function

```
TSharedPtr<SGraphNode> FRigVMEdGraphPanelNodeFactory::CreateNode(UEdGraphNode * Node) const
```

AST · строки 19–67

```
22 Если (const URigVMEdGraph* EdGraph = Node->GetTypedOuter<URigVMEdGraph>())
24   Если (const FRigVMEditorAssetInterfacePtr Blueprint = EdGraph->GetAssetDefaultObject())
26     Если (Blueprint->GetPanelNodeFactoryName() != GetFactoryName())
28       Возвращает nullptr
33 Если (URigVMEdGraphNode* RigVMEdGraphNode = Cast<URigVMEdGraphNode>(Node))
35   Объявляет — int32 InputPin = 0, OutputPin = 0;
36   Если (Node->ShouldDrawNodeAsControlPointOnly(InputPin, OutputPin))
38     Объявляет — TSharedRef<SGraphNode> GraphNode = SNew(SRigVMGraphNodeKnot, Node);
39     Возвращает GraphNode
42   Объявляет — TSharedRef<SGraphNode> GraphNode = SNew(SRigVMGraphNode) .GraphNodeObj(RigVMEdGraphNode);
46   Вызывает GraphNode->SlatePrepass()
47   Вызывает RigVMEdGraphNode->SetDimensions(GraphNode->GetDesiredSize())
48   Возвращает GraphNode
51 Если (UEdGraphNode_Comment* CommentNode = Cast<UEdGraphNode_Comment>(Node))
53   Если (const UEdGraphSchema* Schema = CommentNode->GetSchema())
55     Если (Schema->IsA(URigVMEdGraphSchema::StaticClass()))
57       Объявляет — TSharedRef<SGraphNode> GraphNode = SNew(SRigVMGraphNodeComment, CommentNode);
60       Вызывает GraphNode->SlatePrepass()
61       Возвращает GraphNode
66 Возвращает nullptr
```

<a id="sym-739005"></a>

## FRigVMEdGraphPanelPinFactory::GetFactoryName

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/RigVMEdGraphPanelPinFactory.cpp, строка 25 · function

```
FName FRigVMEdGraphPanelPinFactory::GetFactoryName() const
```

AST · строки 25–28

```
27 Возвращает IRigVMEditorAssetInterface::RigVMPanelPinFactoryName
```

<a id="sym-739006"></a>

## FRigVMEdGraphPanelPinFactory::CreatePin

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/RigVMEdGraphPanelPinFactory.cpp, строка 30 · function

```
TSharedPtr<SGraphPin> FRigVMEdGraphPanelPinFactory::CreatePin(UEdGraphPin * InPin) const
```

AST · строки 30–69

```
32 Если (InPin == nullptr)
34   Возвращает nullptr
38 Если (const UEdGraphNode* EdGraphNode = InPin->GetOuter())
40   Если (const URigVMEdGraph* EdGraph = EdGraphNode->GetTypedOuter<URigVMEdGraph>())
42     Если (const FRigVMEditorAssetInterfacePtr Blueprint = EdGraph->GetAssetDefaultObject())
44       Если (Blueprint->GetPanelPinFactoryName() != GetFactoryName())
46         Возвращает nullptr
52 Объявляет — TSharedPtr<SGraphPin> InternalResult = CreatePin_Internal(InPin);
53 Если (InternalResult.IsValid())
55   Возвращает InternalResult
59 Если (const UEdGraphNode* OwningNode = InPin->GetOwningNode())
62   Если (Cast<URigVMEdGraph>(OwningNode->GetGraph()) == nullptr)
64     Возвращает nullptr
68 Возвращает FNodeFactory::CreateK2PinWidget(InPin)
```

<a id="sym-739007"></a>

## FRigVMEdGraphPanelPinFactory::CreatePin_Internal

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/EdGraph/RigVMEdGraphPanelPinFactory.cpp, строка 71 · function

```
TSharedPtr<SGraphPin> FRigVMEdGraphPanelPinFactory::CreatePin_Internal(UEdGraphPin * InPin) const
```

AST · строки 71–157

```
73 Если (InPin)
75   Если (const UEdGraphNode* OwningNode = InPin->GetOwningNode())
78     Если (Cast<URigVMEdGraph>(OwningNode->GetGraph()) == nullptr)
80       Возвращает nullptr
84   Если (URigVMEdGraphNode* RigNode = Cast<URigVMEdGraphNode>(InPin->GetOwningNode()))
86     Объявляет — URigVMEdGraph* RigGraph = Cast<URigVMEdGraph>(RigNode->GetGraph());
88     Объявляет — URigVMPin* ModelPin = RigNode->GetModelPinFromPinPath(InPin->GetName());
89     Если (ModelPin)
91       Если ((ModelPin->GetDirection() == ERigVMPinDirection::Input || ModelPin->GetDirection() == ERigVMPinDirection::Visible) && (ModelPin->IsBoundToVariable() || ModelPin->IsDefinedAsInputVariable()))
94         Если (FRigVMEditorAssetInterfacePtr Blueprint = IRigVMEditorAssetInterface::GetInterfaceOuter(RigGraph))
96           Возвращает SNew(SRigVMGraphPinVariableBinding, InPin) .ModelPins({ModelPin}) .Asset(Blueprint)
102       Объявляет — FName CustomWidgetName = ModelPin->GetCustomWidgetName();
103       Если (CustomWidgetName == TEXT("EntryName"))
105         Возвращает SNew(SRigVMGraphPinNameList, InPin) .ModelPin(ModelPin) .OnGetNameListContent_UObject(RigGraph, &URigVMEdGraph::GetEntryNameList)
109       Если (CustomWidgetName == TEXT("VariableName"))
111         Возвращает SNew(SRigVMGraphPinVariableName, InPin)
113       Иначе
113         Если (CustomWidgetName == TEXT("UserDataNameSpace"))
115           Возвращает SNew(SRigVMGraphPinUserDataNameSpace, InPin)
117         Иначе
117           Если (CustomWidgetName == TEXT("UserDataPath"))
119             Возвращает SNew(SRigVMGraphPinUserDataPath, InPin) .ModelPins({ModelPin})
123       Если (ModelPin->GetCPPTypeObject() == UEnum::StaticClass())
125         Возвращает SNew(SRigVMGraphPinEnumPicker, InPin) .ModelPin(ModelPin)
129     Иначе
129       Если (const URigVMNode* ModelNode = RigNode->GetModelNode())
131         Если (ModelNode->GetPinCategories().Contains(InPin->GetName()))
133           Возвращает SNew(SRigVMGraphPinCategory, InPin)
137     Если (InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Struct)
139       Объявляет — const UStruct* Struct = Cast<UStruct>(InPin->PinType.PinSubCategoryObject);
140       Если (Struct && Struct->IsChildOf(FRigVMExecutePin::StaticStruct()))
142         Возвращает SNew(SGraphPinExec, InPin)
144       Если (InPin->PinType.PinSubCategoryObject == FRuntimeFloatCurve::StaticStruct())
146         Возвращает SNew(SRigVMGraphPinCurveFloat, InPin)
148       Если (ModelPin && (InPin->PinType.PinSubCategoryObject == TBaseStructure<FQuat>::Get()))
150         Возвращает SNew(SRigVMGraphPinQuat, InPin).ModelPin(ModelPin)
156 Возвращает nullptr
```

<a id="sym-739008"></a>

## FLevelBlueprintAssetHandler::RetrieveBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintAssetHandler.cpp, строка 23 · function

```
UBlueprint * FLevelBlueprintAssetHandler::RetrieveBlueprint(UObject * InObject) const
```

AST · строки 23–29

```
25 Объявляет — UWorld* World = CastChecked<UWorld>(InObject);
27 Объявляет — const bool bDontCreate = true;
28 Возвращает World->PersistentLevel ? World->PersistentLevel->GetLevelScriptBlueprint(bDontCreate) : nullptr
```

<a id="sym-739009"></a>

## FLevelBlueprintAssetHandler::AssetContainsBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintAssetHandler.cpp, строка 31 · function

```
bool FLevelBlueprintAssetHandler::AssetContainsBlueprint(const FAssetData & InAssetData) const
```

AST · строки 31–35

```
34 Возвращает InAssetData.TagsAndValues.Contains(FBlueprintTags::FindInBlueprintsData) || InAssetData.TagsAndValues.Contains(FBlueprintTags::UnversionedFindInBlueprintsData)
```

<a id="sym-739010"></a>

## FBlueprintAssetTypeHandler::RetrieveBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintAssetHandler.cpp, строка 41 · function

```
UBlueprint * FBlueprintAssetTypeHandler::RetrieveBlueprint(UObject * InObject) const
```

AST · строки 41–45

```
44 Возвращает CastChecked<UBlueprint>(InObject)
```

<a id="sym-739011"></a>

## FBlueprintAssetTypeHandler::AssetContainsBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintAssetHandler.cpp, строка 47 · function

```
bool FBlueprintAssetTypeHandler::AssetContainsBlueprint(const FAssetData & InAssetData) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–50

```
49 Возвращает true
```

<a id="sym-739012"></a>

## FRigVMBlueprintAssetHandler::FRigVMBlueprintAssetHandler

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintAssetHandler.cpp, строка 53 · function

```
FRigVMBlueprintAssetHandler::FRigVMBlueprintAssetHandler()
```

AST · строки 53–58

```
56 Вызывает RegisterHandler<FLevelBlueprintAssetHandler>(UWorld::StaticClass()->GetClassPathName())
57 Вызывает RegisterHandler<FBlueprintAssetTypeHandler>(UBlueprint::StaticClass()->GetClassPathName())
```

<a id="sym-739013"></a>

## FRigVMBlueprintAssetHandler::Get

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintAssetHandler.cpp, строка 60 · function

```
FRigVMBlueprintAssetHandler & FRigVMBlueprintAssetHandler::Get()
```

Границы Ctags · строки 60–64

```
62 Объявляет — static FRigVMBlueprintAssetHandler Singleton;
63 Возвращает Singleton
```

<a id="sym-739014"></a>

## FRigVMBlueprintAssetHandler::RegisterHandler

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintAssetHandler.cpp, строка 66 · function

```
void FRigVMBlueprintAssetHandler::RegisterHandler(FTopLevelAssetPath EligibleClass,TUniquePtr<IRigVMBlueprintAssetHandler> && InHandler)
```

AST · строки 66–70

```
68 Вызывает ClassNames.Add(EligibleClass)
69 Вызывает Handlers.Add(MoveTemp(InHandler))
```

<a id="sym-739015"></a>

## FRigVMBlueprintAssetHandler::FindHandler

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintAssetHandler.cpp, строка 72 · function

```
const IRigVMBlueprintAssetHandler * FRigVMBlueprintAssetHandler::FindHandler(const UClass * InClass) const
```

AST · строки 72–87

```
74 Объявляет — UClass* StopAtClass = UObject::StaticClass();
75 Цикл с условием — while (InClass && InClass != StopAtClass)
77   Объявляет — int32 Index = ClassNames.IndexOfByKey(InClass->GetClassPathName());
78   Если (Index != INDEX_NONE)
80     Возвращает Handlers[Index].Get()
83   Записывает в InClass значение InClass->GetSuperClass()
86 Возвращает nullptr
```

<a id="sym-739016"></a>

## IRigVMBlueprintAssetHandler::~IRigVMBlueprintAssetHandler

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintAssetHandler.h, строка 26 · prototype

```
IRigVMBlueprintAssetHandler::~IRigVMBlueprintAssetHandler()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-739017"></a>

## IRigVMBlueprintAssetHandler::RetrieveBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintAssetHandler.h, строка 34 · prototype

```
UBlueprint * IRigVMBlueprintAssetHandler::RetrieveBlueprint(UObject * InAsset) const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-739018"></a>

## IRigVMBlueprintAssetHandler::AssetContainsBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintAssetHandler.h, строка 43 · prototype

```
bool IRigVMBlueprintAssetHandler::AssetContainsBlueprint(const FAssetData & InAssetData) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-739019"></a>

## FRigVMBlueprintAssetHandler::Get

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintAssetHandler.h, строка 57 · prototype

```
FRigVMBlueprintAssetHandler & FRigVMBlueprintAssetHandler::Get()
```

[Разбор связанной реализации](symbols-0740.md#sym-739013)

Комментарий исходника

```
Retrieve the singleton instance of this class
```

<a id="sym-739020"></a>

## FRigVMBlueprintAssetHandler::GetRegisteredClassNames

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintAssetHandler.h, строка 63 · function

```
TArrayView<const FTopLevelAssetPath> FRigVMBlueprintAssetHandler::GetRegisteredClassNames() const
```

AST · строки 63–66

```
65 Возвращает ClassNames
```

<a id="sym-739021"></a>

## FRigVMBlueprintAssetHandler::RegisterHandler

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintAssetHandler.h, строка 76 · function

```
void FRigVMBlueprintAssetHandler::RegisterHandler(FTopLevelAssetPath ClassPathName)
```

AST · строки 76–79

```
78 Вызывает RegisterHandler(ClassPathName, MakeUnique<HandlerType>())
```

<a id="sym-739022"></a>

## FRigVMBlueprintAssetHandler::RegisterHandler

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintAssetHandler.h, строка 89 · prototype

```
void FRigVMBlueprintAssetHandler::RegisterHandler(FTopLevelAssetPath ClassPathName,TUniquePtr<IRigVMBlueprintAssetHandler> && InHandler)
```

[Разбор связанной реализации](symbols-0740.md#sym-739014)

Комментарий исходника

```
Register an asset for the specified class name
@note: Any assets whose class is a child of the specified class will use this handler (unless there is a more specific handler registered)

@param ClassPathName  The path name of the class this handler relates to.
@param InHandler      The implementation of the handler to use
```

<a id="sym-739023"></a>

## FRigVMBlueprintAssetHandler::FindHandler

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintAssetHandler.h, строка 98 · prototype

```
const IRigVMBlueprintAssetHandler * FRigVMBlueprintAssetHandler::FindHandler(const UClass * InClass) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739015)

Комментарий исходника

```
Find a handler that applies to the specified class

@param InClass        The class to find a handler for
@return A valid asset handler, or nullptr if none exists for this class
```

<a id="sym-739024"></a>

## FRigVMBlueprintAssetHandler::FRigVMBlueprintAssetHandler

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintAssetHandler.h, строка 104 · prototype

```
FRigVMBlueprintAssetHandler::FRigVMBlueprintAssetHandler()
```

[Разбор связанной реализации](symbols-0740.md#sym-739012)

Комментарий исходника

```
Private constructor - use singleton accessor (::Get)
```

<a id="sym-739025"></a>

## FRigVMBlueprintCompilationManagerImpl::FRigVMBlueprintCompilationManagerImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 155 · prototype

```
FRigVMBlueprintCompilationManagerImpl::FRigVMBlueprintCompilationManagerImpl()
```

[Разбор связанной реализации](symbols-0740.md#sym-739057)

<a id="sym-739026"></a>

## FRigVMBlueprintCompilationManagerImpl::~FRigVMBlueprintCompilationManagerImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 156 · prototype

```
FRigVMBlueprintCompilationManagerImpl::~FRigVMBlueprintCompilationManagerImpl()
```

[Разбор связанной реализации](symbols-0740.md#sym-739058)

<a id="sym-739027"></a>

## FRigVMBlueprintCompilationManagerImpl::AddReferencedObjects

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 159 · prototype

```
void FRigVMBlueprintCompilationManagerImpl::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0740.md#sym-739059)

Комментарий исходника

```
FGCObject:
```

<a id="sym-739028"></a>

## FRigVMBlueprintCompilationManagerImpl::GetReferencerName

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 160 · prototype

```
FString FRigVMBlueprintCompilationManagerImpl::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739060)

<a id="sym-739029"></a>

## FRigVMBlueprintCompilationManagerImpl::RegisterCompilerExtension

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 162 · prototype

```
void FRigVMBlueprintCompilationManagerImpl::RegisterCompilerExtension(TSubclassOf<UBlueprint> BlueprintType,URigVMBlueprintCompilerExtension * Extension)
```

[Разбор связанной реализации](symbols-0740.md#sym-739061)

<a id="sym-739030"></a>

## FRigVMBlueprintCompilationManagerImpl::QueueForCompilation

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 164 · prototype

```
void FRigVMBlueprintCompilationManagerImpl::QueueForCompilation(const FRigVMBPCompileRequest & CompileJob)
```

[Разбор связанной реализации](symbols-0740.md#sym-739062)

<a id="sym-739031"></a>

## FRigVMBlueprintCompilationManagerImpl::CompileSynchronouslyImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 165 · prototype

```
void FRigVMBlueprintCompilationManagerImpl::CompileSynchronouslyImpl(const FRigVMBPCompileRequest & Request)
```

[Разбор связанной реализации](symbols-0740.md#sym-739063)

<a id="sym-739032"></a>

## FRigVMBlueprintCompilationManagerImpl::FlushCompilationQueueImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 166 · prototype

```
void FRigVMBlueprintCompilationManagerImpl::FlushCompilationQueueImpl(bool bSuppressBroadcastCompiled,TArray<UBlueprint * > * BlueprintsCompiled,TArray<UBlueprint * > * BlueprintsCompiledOrSkeletonCompiled,FUObjectSerializeContext * InLoadContext,TMap<UClass *,TMap<UObject *,UObject * >> * OldToNewTemplates=nullptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 356](symbols-0740.md#sym-739063)

<a id="sym-739033"></a>

## FRigVMBlueprintCompilationManagerImpl::FixupDelegateProperties

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 167 · prototype

```
void FRigVMBlueprintCompilationManagerImpl::FixupDelegateProperties(const TArray<FCompilerData> & CurrentlyCompilingBPs)
```

[Разбор связанной реализации](symbols-0740.md#sym-739099)

<a id="sym-739034"></a>

## FRigVMBlueprintCompilationManagerImpl::ProcessExtensions

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 168 · prototype

```
void FRigVMBlueprintCompilationManagerImpl::ProcessExtensions(const TArray<FCompilerData> & InCurrentlyCompilingBPs)
```

[Разбор связанной реализации](symbols-0740.md#sym-739101)

<a id="sym-739035"></a>

## FRigVMBlueprintCompilationManagerImpl::FlushReinstancingQueueImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 169 · prototype

```
void FRigVMBlueprintCompilationManagerImpl::FlushReinstancingQueueImpl(bool bFindAndReplaceCDOReferences=false,TMap<UClass *,TMap<UObject *,UObject * >> * OldToNewTemplates=nullptr)
```

[Разбор связанной реализации](symbols-0740.md#sym-739102)

<a id="sym-739036"></a>

## FRigVMBlueprintCompilationManagerImpl::HasBlueprintsToCompile

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 170 · prototype

```
bool FRigVMBlueprintCompilationManagerImpl::HasBlueprintsToCompile() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739103)

<a id="sym-739037"></a>

## FRigVMBlueprintCompilationManagerImpl::IsGeneratedClassLayoutReady

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 171 · prototype

```
bool FRigVMBlueprintCompilationManagerImpl::IsGeneratedClassLayoutReady() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739104)

<a id="sym-739038"></a>

## FRigVMBlueprintCompilationManagerImpl::GetDefaultValue

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 172 · prototype

```
void FRigVMBlueprintCompilationManagerImpl::GetDefaultValue(const UClass * ForClass,const FProperty * Property,FString & OutDefaultValueAsString) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739105)

<a id="sym-739039"></a>

## FRigVMBlueprintCompilationManagerImpl::VerifyNoQueuedRequests

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 173 · prototype

```
void FRigVMBlueprintCompilationManagerImpl::VerifyNoQueuedRequests(const TArray<FCompilerData> & CurrentlyCompilingBPs)
```

[Разбор связанной реализации](symbols-0740.md#sym-739106)

<a id="sym-739040"></a>

## FRigVMBlueprintCompilationManagerImpl::SaveConstructionHashes

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 174 · prototype

```
void FRigVMBlueprintCompilationManagerImpl::SaveConstructionHashes(const TArray<FCompilerData> & CurrentlyCompilingBPs)
```

[Разбор связанной реализации](symbols-0740.md#sym-739107)

<a id="sym-739041"></a>

## FRigVMBlueprintCompilationManagerImpl::ReparentHierarchies

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 176 · prototype

```
void FRigVMBlueprintCompilationManagerImpl::ReparentHierarchies(const TMap<UClass *,UClass * > & OldClassToNewClass,EReparentClassOptions Options)
```

[Разбор связанной реализации](symbols-0740.md#sym-739108)

<a id="sym-739042"></a>

## FRigVMBlueprintCompilationManagerImpl::BuildDSOMap

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 177 · prototype

```
void FRigVMBlueprintCompilationManagerImpl::BuildDSOMap(UObject * OldObject,UObject * NewObject,const TMap<UClass *,UClass * > & InOldToNewClassMap,TMap<UObject *,UObject * > & OutOldToNewDSO)
```

[Разбор связанной реализации](symbols-0740.md#sym-739110)

<a id="sym-739043"></a>

## FRigVMBlueprintCompilationManagerImpl::ReinstanceBatch

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 178 · prototype

```
void FRigVMBlueprintCompilationManagerImpl::ReinstanceBatch(TArray<FReinstancingJob> & Reinstancers,TMap<UClass *,UClass * > & InOutOldToNewClassMap,FUObjectSerializeContext * InLoadContext,TMap<UClass *,TMap<UObject *,UObject * >> * OldToNewTemplates=nullptr)
```

[Разбор связанной реализации](symbols-0740.md#sym-739112)

<a id="sym-739044"></a>

## FRigVMBlueprintCompilationManagerImpl::FastGenerateSkeletonClass

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 179 · prototype

```
UClass * FRigVMBlueprintCompilationManagerImpl::FastGenerateSkeletonClass(UBlueprint * BP,FKismetCompilerContext & CompilerContext,bool bIsSkeletonOnly,TArray<FSkeletonFixupData> & OutSkeletonFixupData)
```

[Разбор связанной реализации](symbols-0740.md#sym-739124)

<a id="sym-739045"></a>

## FRigVMBlueprintCompilationManagerImpl::IsQueuedForCompilation

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 180 · prototype

```
bool FRigVMBlueprintCompilationManagerImpl::IsQueuedForCompilation(UBlueprint * BP)
```

[Разбор связанной реализации](symbols-0740.md#sym-739129)

<a id="sym-739046"></a>

## FRigVMBlueprintCompilationManagerImpl::ConformToParentAndInterfaces

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 181 · prototype

```
void FRigVMBlueprintCompilationManagerImpl::ConformToParentAndInterfaces(UBlueprint * BP)
```

[Разбор связанной реализации](symbols-0740.md#sym-739130)

<a id="sym-739047"></a>

## FRigVMBlueprintCompilationManagerImpl::RelinkSkeleton

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 182 · prototype

```
void FRigVMBlueprintCompilationManagerImpl::RelinkSkeleton(UClass * SkeletonToRelink)
```

[Разбор связанной реализации](symbols-0740.md#sym-739131)

<a id="sym-739048"></a>

## FRigVMBlueprintCompilationManagerImpl::GatherOutOfDateDependenciesRecursive

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 183 · prototype

```
void FRigVMBlueprintCompilationManagerImpl::GatherOutOfDateDependenciesRecursive(TObjectPtr<UBlueprint> Gather,TSet<TObjectPtr<UBlueprint>> & OutOfDateDeps)
```

[Разбор связанной реализации](symbols-0740.md#sym-739132)

<a id="sym-739049"></a>

## FRigVMBlueprintCompilationManagerImpl::QueueOutOfDateDependencies

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 184 · prototype

```
void FRigVMBlueprintCompilationManagerImpl::QueueOutOfDateDependencies(const TArray<FRigVMBPCompileRequest> & QueuedRequests,TArray<UBlueprint * > & OutBlueprintsToRecompile,TArray<FCompilerData> & CurrentlyCompilingBPs)
```

[Разбор связанной реализации](symbols-0740.md#sym-739133)

<a id="sym-739050"></a>

## FRigVMBlueprintCompilationManagerImpl::FFixupBytecodeReferences::FFixupBytecodeReferences

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 190 · prototype

```
FRigVMBlueprintCompilationManagerImpl::FFixupBytecodeReferences::FFixupBytecodeReferences(UObject * InObject)
```

[Разбор связанной реализации](symbols-0740.md#sym-739136)

<a id="sym-739051"></a>

## FRigVMBlueprintCompilationManagerImpl::FFixupBytecodeReferences::operator <<

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 193 · prototype

```
FArchive & FRigVMBlueprintCompilationManagerImpl::FFixupBytecodeReferences::operator <<(UObject * & Obj)
```

[Разбор связанной реализации](symbols-0740.md#sym-739142)

<a id="sym-739052"></a>

## FRigVMBlueprintCompilationManagerImpl::FFixupBytecodeReferences::operator <<

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 194 · prototype

```
FArchive & FRigVMBlueprintCompilationManagerImpl::FFixupBytecodeReferences::operator <<(FField * & Field)
```

[Разбор связанной реализации](symbols-0740.md#sym-739143)

<a id="sym-739053"></a>

## FlushReinstancingQueueImplWrapper

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 227 · prototype

```
void FlushReinstancingQueueImplWrapper()
```

[Разбор связанной реализации](symbols-0740.md#sym-739144)

Комментарий исходника

```
free function that we use to cross a module boundary (from CoreUObject to here)
```

<a id="sym-739054"></a>

## FlushCompilationQueueImplWrapper

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 228 · prototype

```
void FlushCompilationQueueImplWrapper(FUObjectSerializeContext * InLoadContext)
```

[Разбор связанной реализации](symbols-0740.md#sym-739145)

<a id="sym-739055"></a>

## MoveSkelCDOAside

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 229 · prototype

```
void MoveSkelCDOAside(UClass * Class,TMap<UClass *,UClass * > & OldToNewMap)
```

[Разбор связанной реализации](symbols-0740.md#sym-739146)

<a id="sym-739056"></a>

## ReparentHierarchiesWrapper

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 230 · function

```
void ReparentHierarchiesWrapper(const TMap<UClass *,UClass * > & OldToNewMap)
```

Передаёт управление FRigVMBlueprintCompilationManagerImpl::ReparentHierarchies с аргументами OldToNewMap, EReparentClassOptions::ReplaceReferencesToOldClasses. Сам вызов записан как отдельная инструкция.

AST · строки 230–233

```
232 Вызывает FRigVMBlueprintCompilationManagerImpl::ReparentHierarchies(OldToNewMap, EReparentClassOptions::ReplaceReferencesToOldClasses)
```

<a id="sym-739057"></a>

## FRigVMBlueprintCompilationManagerImpl::FRigVMBlueprintCompilationManagerImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 235 · function

```
FRigVMBlueprintCompilationManagerImpl::FRigVMBlueprintCompilationManagerImpl()
```

AST · строки 235–241

```
237 Вызывает FBlueprintSupport::SetFlushReinstancingQueueFPtr(&FlushReinstancingQueueImplWrapper)
238 Вызывает FBlueprintSupport::SetFlushCompilationQueueFPtr(&FlushCompilationQueueImplWrapper)
239 Вызывает FBlueprintSupport::SetClassReparentingFPtr(&ReparentHierarchiesWrapper)
240 Записывает в bGeneratedClassLayoutReady значение true
```

<a id="sym-739058"></a>

## FRigVMBlueprintCompilationManagerImpl::~FRigVMBlueprintCompilationManagerImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 243 · function

```
FRigVMBlueprintCompilationManagerImpl::~FRigVMBlueprintCompilationManagerImpl()
```

AST · строки 243–248

```
245 Вызывает FBlueprintSupport::SetFlushReinstancingQueueFPtr(nullptr)
246 Вызывает FBlueprintSupport::SetFlushCompilationQueueFPtr(nullptr)
247 Вызывает FBlueprintSupport::SetClassReparentingFPtr(nullptr)
```

<a id="sym-739059"></a>

## FRigVMBlueprintCompilationManagerImpl::AddReferencedObjects

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 250 · function

```
void FRigVMBlueprintCompilationManagerImpl::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 250–266

```
252 Перебор — for (auto& Extensions : CompilerExtensions)
254   Вызывает Collector.AddReferencedObject(Extensions.Key)
255   Вызывает Collector.AddReferencedObjects(Extensions.Value)
258 Перебор — for (FRigVMBPCompileRequest& Job : QueuedRequests)
260   Вызывает Collector.AddReferencedObject(Job.BPToCompile)
263 Вызывает Collector.AddReferencedObjects(ClassesToReinstance)
264 Вызывает Collector.AddReferencedObjects(ClassHashes)
265 Вызывает Collector.AddReferencedObjects(OldCDOs)
```

<a id="sym-739060"></a>

## FRigVMBlueprintCompilationManagerImpl::GetReferencerName

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 268 · function

```
FString FRigVMBlueprintCompilationManagerImpl::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FRigVMBlueprintCompilationManagerImpl". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–271

```
270 Возвращает TEXT("FRigVMBlueprintCompilationManagerImpl")
```

<a id="sym-739061"></a>

## FRigVMBlueprintCompilationManagerImpl::RegisterCompilerExtension

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 273 · function

```
void FRigVMBlueprintCompilationManagerImpl::RegisterCompilerExtension(TSubclassOf<UBlueprint> BlueprintType,URigVMBlueprintCompilerExtension * Extension)
```

AST · строки 273–276

```
275 Вызывает CompilerExtensions.FindOrAdd(BlueprintType).Emplace(Extension)
```

<a id="sym-739062"></a>

## FRigVMBlueprintCompilationManagerImpl::QueueForCompilation

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 278 · function

```
void FRigVMBlueprintCompilationManagerImpl::QueueForCompilation(const FRigVMBPCompileRequest & CompileJob)
```

AST · строки 278–305

```
280 Ветка препроцессора — #if WITH_EDITOR
281   Объявляет — FScopeLock ScopeLock(&Lock);
283 Если (!CompileJob.BPToCompile->bQueuedForCompilation)
285   Если (GCompilingBlueprint)
287     Объявляет — FString CurrentlyCompiling;
288     Перебор — for (const TPair<TObjectPtr<UClass>, TObjectPtr<UClass>>& CompilerData : ClassesToReinstance)
290       Если (!CompilerData.Value)
292         Переходит к следующей итерации — continue;
294       Обновляет CurrentlyCompiling операцией += с CompilerData.Value->GetName() + TEXT(" ")
296     Вызывает ensureMsgf(false, TEXT("Attempting to enqueue %s for compile while compiling: %s"), *CompileJob.BPToCompile->GetName(), *CurrentlyCompiling)
302   Записывает в CompileJob.BPToCompile->bQueuedForCompilation значение true
303   Вызывает QueuedRequests.Add(CompileJob)
```

<a id="sym-739063"></a>

## FRigVMBlueprintCompilationManagerImpl::CompileSynchronouslyImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 307 · function

```
void FRigVMBlueprintCompilationManagerImpl::CompileSynchronouslyImpl(const FRigVMBPCompileRequest & Request)
```

AST с фрагментами · строки 307–440

```
309 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CompileSynchronouslyImpl)
311 Ветка препроцессора — #if WITH_EDITOR
312   Объявляет — FScopeLock ScopeLock(&Lock);
314 Записывает в Request.BPToCompile->bQueuedForCompilation значение true
316 Объявляет — const bool bIsRegeneratingOnLoad = (Request.CompileOptions & EBlueprintCompileOptions::IsRegeneratingOnLoad ) != EBlueprintCompileOptions::None;
317 Объявляет — const bool bRegenerateSkeletonOnly = (Request.CompileOptions & EBlueprintCompileOptions::RegenerateSkeletonOnly ) != EBlueprintCompileOptions::None;
318 Объявляет — const bool bSkipGarbageCollection = (Request.CompileOptions & EBlueprintCompileOptions::SkipGarbageCollection ) != EBlueprintCompileOptions::None || bRegenerateSkeletonOnly;
320 Объявляет — const bool bBatchCompile = (Request.CompileOptions & EBlueprintCompileOptions::BatchCompile ) != EBlueprintCompileOptions::None;
321 Объявляет — const bool bSkipReinstancing = (Request.CompileOptions & EBlueprintCompileOptions::SkipReinstancing ) != EBlueprintCompileOptions::None;
322 Объявляет — const bool bSkipSaving = (Request.CompileOptions & EBlueprintCompileOptions::SkipSave ) != EBlueprintCompileOptions::None;
323 Объявляет — const bool bFindAndReplaceCDOReferences = (Request.CompileOptions & EBlueprintCompileOptions::IncludeCDOInReferenceReplacement ) != EBlueprintCompileOptions::None || // when fast reinstancing we want to always include CDO References as instances have a habit of caching object // references from the CDO. This works fine when they are reconstructed any time the CDO is regenerated // but fast reinstancing attempts to avoid expensive object recreation/reference replacment: (UE::RigVM::RigVMBlueprintCompilationManager::Private::ConsoleVariables::bAllowFastReinstancing);
329 Вызывает ensure(!bIsRegeneratingOnLoad)
330 Вызывает ensure(!bSkipReinstancing)
331 Вызывает ensure(QueuedRequests.Num() == 0)
334 Вызывает Request.BPToCompile->PreCompileLog.Reset()
337 Записывает в Request.BPToCompile->bDisplayCompilePIEWarning значение true
343 Если (GEditor && GIsEditor && !bIsRegeneratingOnLoad && !bRegenerateSkeletonOnly)
345   Вызывает FRigVMFindInBlueprintSearchManager::Get().AddOrUpdateBlueprintSearchMetadata(Request.BPToCompile)
348 Вызывает QueuedRequests.Add(Request)
352 Объявляет — const bool bSuppressBroadcastCompiled = true;
353 Объявляет — TMap<UClass*, TMap<UObject*, UObject*>> OldToNewTemplates;
354 Объявляет — TArray<UBlueprint*> CompiledBlueprints;
355 Объявляет — TArray<UBlueprint*> SkeletonCompiledBlueprints;
356 Вызывает FlushCompilationQueueImpl(bSuppressBroadcastCompiled, &CompiledBlueprints, &SkeletonCompiledBlueprints, nullptr, bFindAndReplaceCDOReferences ? &OldToNewTemplates : nullptr)
357 Вызывает FlushReinstancingQueueImpl(bFindAndReplaceCDOReferences, bFindAndReplaceCDOReferences ? &OldToNewTemplates : nullptr)
359 Если (FBlueprintEditorUtils::IsLevelScriptBlueprint(Request.BPToCompile) && !bRegenerateSkeletonOnly)
362   Объявляет — ULevelScriptBlueprint* LevelScriptBP = CastChecked<ULevelScriptBlueprint>(Request.BPToCompile);
366   Если (ULevel* BPLevel = LevelScriptBP->GetLevel())
369     Если (BPLevel->GetLevelScriptBlueprint(true))
371       Вызывает BPLevel->OnLevelScriptBlueprintChanged(LevelScriptBP)
376 Если (GEditor && !bRegenerateSkeletonOnly)
378   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BroadcastBlueprintReinstanced)
382   Объявляет — TGuardValue<bool> GuardTemplateNameFlag(GCompilingBlueprint, true);
383   Вызывает GEditor->BroadcastBlueprintReinstanced()
386 Вызывает ensure(Request.BPToCompile->bQueuedForCompilation == false)
388 Если (!bSkipGarbageCollection)
390   Объявляет — TGuardValue<bool> GuardTemplateNameFlag(GIsGCingAfterBlueprintCompile, true);
391   Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
394 Если (!bRegenerateSkeletonOnly)
396   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BroadcastChanged)
398   Перебор — for(UBlueprint* BP : SkeletonCompiledBlueprints)
400     Вызывает BP->BroadcastChanged()
403 Иначе
405   Вызывает ensure(SkeletonCompiledBlueprints.Num() == 1)
408 Если (!bBatchCompile && !bRegenerateSkeletonOnly)
410   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BroadCastCompiled)
412   Перебор — for (UBlueprint* BP : SkeletonCompiledBlueprints)
414     Вызывает BP->BroadcastCompiled()
417   Если (GEditor)
419     Вызывает GEditor->BroadcastBlueprintCompiled()
423 Если (CompiledBlueprintsToSave.Num() > 0 && !bRegenerateSkeletonOnly)
425   Если (!bSkipSaving)
427     Объявляет — TArray<UPackage*> PackagesToSave;
428     Перебор — for (UBlueprint* BP : CompiledBlueprintsToSave)
430       Вызывает PackagesToSave.Add(BP->GetOutermost())
433     Вызывает FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, /*bCheckDirty =*/true, /*bPromptToSave =*/false)
435   Вызывает CompiledBlueprintsToSave.Empty()
439 Вызывает OldCDOs.Empty()
```

<a id="sym-739064"></a>

## FSkeletonFixupData::FixUpDelegateProperty

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 457 · function

```
void FSkeletonFixupData::FixUpDelegateProperty(T * DelegateProperty,const FSimpleMemberReference & MemberReference,UClass * SkeletonGeneratedClass)
```

AST · строки 457–470

```
459 Вызывает check(DelegateProperty)
461 Объявляет — UFunction* OldFunction = DelegateProperty->SignatureFunction;
462 Записывает в DelegateProperty->SignatureFunction значение FMemberReference::ResolveSimpleMemberReference<UFunction>(MemberReference, SkeletonGeneratedClass)
463 Объявляет — UStruct* Owner = DelegateProperty->template GetOwnerChecked<UStruct>();
465 Объявляет — int32 Index = Owner->ScriptAndPropertyObjectReferences.Find(OldFunction);
466 Если (Index != INDEX_NONE)
468   Записывает в Owner->ScriptAndPropertyObjectReferences[Index] значение DelegateProperty->SignatureFunction.Get()
```

<a id="sym-739065"></a>

## FCompilerData::FCompilerData

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 475 · function

```
FCompilerData::FCompilerData(UBlueprint * InBP,ECompilationManagerJobType InJobType,FCompilerResultsLog * InResultsLogOverride,EBlueprintCompileOptions UserOptions,bool bBytecodeOnly)
```

AST · строки 475–511

```
482 Вызывает check(InBP)
483 Записывает в BP значение InBP
484 Записывает в JobType значение InJobType
485 Объявляет — UPackage* Package = BP->GetOutermost();
486 Записывает в bPackageWasDirty значение Package ? Package->IsDirty() : false
487 Записывает в OriginalBPStatus значение BP->Status
489 Записывает в ActiveResultsLog значение InResultsLogOverride
490 Если (InResultsLogOverride == nullptr)
492   Записывает в ResultsLog значение MakeUnique<FCompilerResultsLog>()
493   Вызывает ResultsLog->BeginEvent(TEXT("RigVMBlueprintCompilationManager Compile"))
494   Вызывает ResultsLog->SetSourcePath(InBP->GetPathName())
495   Записывает в ActiveResultsLog значение ResultsLog.Get()
498 Объявляет — static const FBoolConfigValueHelper IgnoreCompileOnLoadErrorsOnBuildMachine(TEXT("Kismet"), TEXT("bIgnoreCompileOnLoadErrorsOnBuildMachine"), GEngineIni);
499 Записывает в ActiveResultsLog->bLogInfoOnly значение !BP->bHasBeenRegenerated && GIsBuildMachine && IgnoreCompileOnLoadErrorsOnBuildMachine
501 Записывает в InternalOptions.bRegenerateSkelton значение false
502 Записывает в InternalOptions.bReinstanceAndStubOnFailure значение false
503 Записывает в InternalOptions.bSaveIntermediateProducts значение (UserOptions & EBlueprintCompileOptions::SaveIntermediateProducts) != EBlueprintCompileOptions::None
504 Записывает в InternalOptions.bSkipDefaultObjectValidation значение (UserOptions & EBlueprintCompileOptions::SkipDefaultObjectValidation) != EBlueprintCompileOptions::None
505 Записывает в InternalOptions.bSkipFiBSearchMetaUpdate значение (UserOptions & EBlueprintCompileOptions::SkipFiBSearchMetaUpdate) != EBlueprintCompileOptions::None
506 Записывает в InternalOptions.bUseDeltaSerializationDuringReinstancing значение (UserOptions & EBlueprintCompileOptions::UseDeltaSerializationDuringReinstancing) != EBlueprintCompileOptions::None
507 Записывает в InternalOptions.bSkipNewVariableDefaultsDetection значение (UserOptions & EBlueprintCompileOptions::SkipNewVariableDefaultsDetection) != EBlueprintCompileOptions::None
508 Записывает в InternalOptions.CompileType значение bBytecodeOnly ? EKismetCompileType::BytecodeOnly : EKismetCompileType::Full
510 Записывает в Compiler значение FKismetCompilerContext::GetCompilerForBP(BP, *ActiveResultsLog, InternalOptions)
```

<a id="sym-739066"></a>

## FCompilerData::IsSkeletonOnly

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 513 · function

```
bool FCompilerData::IsSkeletonOnly() const
```

Результат определяет оператор == для левого операнда JobType и правого операнда ECompilationManagerJobType::SkeletonOnly.

AST · строки 513–513

```
513 Возвращает JobType == ECompilationManagerJobType::SkeletonOnly
```

<a id="sym-739067"></a>

## FCompilerData::ShouldSetTemporaryBlueprintFlags

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 514 · function

```
bool FCompilerData::ShouldSetTemporaryBlueprintFlags() const
```

Результат определяет оператор != для левого операнда JobType и правого операнда ECompilationManagerJobType::RelinkOnly.

AST · строки 514–514

```
514 Возвращает JobType != ECompilationManagerJobType::RelinkOnly
```

<a id="sym-739068"></a>

## FCompilerData::ShouldResetErrorState

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 515 · function

```
bool FCompilerData::ShouldResetErrorState() const
```

AST · строки 515–515

```
515 Возвращает JobType == ECompilationManagerJobType::Normal && InternalOptions.CompileType != EKismetCompileType::BytecodeOnly
```

<a id="sym-739069"></a>

## FCompilerData::ShouldResetAndPopulateGeneratedVariables

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 516 · function

```
bool FCompilerData::ShouldResetAndPopulateGeneratedVariables() const
```

Результат определяет оператор != для левого операнда JobType и правого операнда ECompilationManagerJobType::RelinkOnly.

AST · строки 516–516

```
516 Возвращает JobType != ECompilationManagerJobType::RelinkOnly
```

<a id="sym-739070"></a>

## FCompilerData::ShouldValidate

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 517 · function

```
bool FCompilerData::ShouldValidate() const
```

Результат определяет оператор == для левого операнда JobType и правого операнда ECompilationManagerJobType::Normal.

AST · строки 517–517

```
517 Возвращает JobType == ECompilationManagerJobType::Normal
```

<a id="sym-739071"></a>

## FCompilerData::ShouldRegenerateSkeleton

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 518 · function

```
bool FCompilerData::ShouldRegenerateSkeleton() const
```

Результат определяет оператор != для левого операнда JobType и правого операнда ECompilationManagerJobType::RelinkOnly.

AST · строки 518–518

```
518 Возвращает JobType != ECompilationManagerJobType::RelinkOnly
```

<a id="sym-739072"></a>

## FCompilerData::ShouldMarkUpToDateAfterSkeletonStage

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 519 · function

```
bool FCompilerData::ShouldMarkUpToDateAfterSkeletonStage() const
```

Возвращает результат IsSkeletonOnly без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 519–519

```
519 Возвращает IsSkeletonOnly()
```

<a id="sym-739073"></a>

## FCompilerData::ShouldReconstructNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 520 · function

```
bool FCompilerData::ShouldReconstructNodes() const
```

AST · строки 520–520

```
520 Возвращает JobType == ECompilationManagerJobType::Normal || (!IsSkeletonOnly() && BP->bIsRegeneratingOnLoad)
```

<a id="sym-739074"></a>

## FCompilerData::ShouldSkipReinstancerCreation

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 521 · function

```
bool FCompilerData::ShouldSkipReinstancerCreation() const
```

AST · строки 521–521

```
521 Возвращает (IsSkeletonOnly() && (!BP->ParentClass || BP->ParentClass->IsNative()))
```

<a id="sym-739075"></a>

## FCompilerData::ShouldInitiateReinstancing

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 522 · function

```
bool FCompilerData::ShouldInitiateReinstancing() const
```

AST · строки 522–522

```
522 Возвращает JobType == ECompilationManagerJobType::Normal || BP->bIsRegeneratingOnLoad
```

<a id="sym-739076"></a>

## FCompilerData::ShouldCompileClassLayout

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 523 · function

```
bool FCompilerData::ShouldCompileClassLayout() const
```

Результат определяет оператор == для левого операнда JobType и правого операнда ECompilationManagerJobType::Normal.

AST · строки 523–523

```
523 Возвращает JobType == ECompilationManagerJobType::Normal
```

<a id="sym-739077"></a>

## FCompilerData::ShouldCompileClassFunctions

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 524 · function

```
bool FCompilerData::ShouldCompileClassFunctions() const
```

Результат определяет оператор == для левого операнда JobType и правого операнда ECompilationManagerJobType::Normal.

AST · строки 524–524

```
524 Возвращает JobType == ECompilationManagerJobType::Normal
```

<a id="sym-739078"></a>

## FCompilerData::ShouldRegisterCompilerResults

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 525 · function

```
bool FCompilerData::ShouldRegisterCompilerResults() const
```

Результат определяет оператор == для левого операнда JobType и правого операнда ECompilationManagerJobType::Normal.

AST · строки 525–525

```
525 Возвращает JobType == ECompilationManagerJobType::Normal
```

<a id="sym-739079"></a>

## FCompilerData::ShouldSkipIfDependenciesAreUnchanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 526 · function

```
bool FCompilerData::ShouldSkipIfDependenciesAreUnchanged() const
```

AST · строки 526–526

```
526 Возвращает InternalOptions.CompileType == EKismetCompileType::BytecodeOnly || JobType == ECompilationManagerJobType::RelinkOnly
```

<a id="sym-739080"></a>

## FCompilerData::ShouldValidateClassDefaultObject

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 527 · function

```
bool FCompilerData::ShouldValidateClassDefaultObject() const
```

AST · строки 527–527

```
527 Возвращает JobType == ECompilationManagerJobType::Normal && !InternalOptions.bSkipDefaultObjectValidation
```

<a id="sym-739081"></a>

## FCompilerData::ShouldUpdateBlueprintSearchMetadata

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 528 · function

```
bool FCompilerData::ShouldUpdateBlueprintSearchMetadata() const
```

AST · строки 528–528

```
528 Возвращает JobType == ECompilationManagerJobType::Normal && !InternalOptions.bSkipFiBSearchMetaUpdate
```

<a id="sym-739082"></a>

## FCompilerData::UseDeltaSerializationDuringReinstancing

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 529 · function

```
bool FCompilerData::UseDeltaSerializationDuringReinstancing() const
```

AST · строки 529–529

```
529 Возвращает InternalOptions.bUseDeltaSerializationDuringReinstancing
```

<a id="sym-739083"></a>

## FCompilerData::ShouldSkipNewVariableDefaultsDetection

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 530 · function

```
bool FCompilerData::ShouldSkipNewVariableDefaultsDetection() const
```

AST · строки 530–530

```
530 Возвращает InternalOptions.bSkipNewVariableDefaultsDetection
```

<a id="sym-739084"></a>

## FReinstancingJob::FReinstancingJob

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 549 · prototype

```
FReinstancingJob::FReinstancingJob(TSharedPtr<FBlueprintCompileReinstancer> InReinstancer)
```

[Разбор связанной реализации](symbols-0740.md#sym-739090)

<a id="sym-739085"></a>

## FReinstancingJob::FReinstancingJob

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 550 · prototype

```
FReinstancingJob::FReinstancingJob(TSharedPtr<FBlueprintCompileReinstancer> InReinstancer,TSharedPtr<FKismetCompilerContext> InCompiler)
```

[Разбор связанной реализации](symbols-0740.md#sym-739091)

<a id="sym-739086"></a>

## FReinstancingJob::FReinstancingJob

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 551 · prototype

```
FReinstancingJob::FReinstancingJob(TPair<UClass *,UClass * > InOldToNew)
```

[Разбор связанной реализации](symbols-0740.md#sym-739092)

<a id="sym-739087"></a>

## FReinstancingJob::FArchetypeInfo::FArchetypeInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 562 · function

```
FReinstancingJob::FArchetypeInfo::FArchetypeInfo(UObject * Archetype)
```

AST · строки 562–565

```
563 Инициализирует — : Archetype(Archetype) , ArchetypeTemplate(Archetype ? Archetype->GetArchetype() : nullptr)
565 Пустое тело функции.
```

<a id="sym-739088"></a>

## FReinstancingJob::FArchetypeInfo::operator ==

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 567 · function

```
bool FReinstancingJob::FArchetypeInfo::operator ==(const FArchetypeInfo & Other) const
```

Результат определяет оператор == для левого операнда Archetype и правого операнда Other.Archetype.

AST · строки 567–570

```
569 Возвращает Archetype == Other.Archetype
```

<a id="sym-739089"></a>

## FReinstancingJob::GetTypeHash

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 572 · function

```
int32 FReinstancingJob::GetTypeHash(const FArchetypeInfo & Info)
```

Возвращает результат GetTypeHash с аргументами Info.Archetype. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 572–575

```
574 Возвращает GetTypeHash(Info.Archetype)
```

<a id="sym-739090"></a>

## FReinstancingJob::FReinstancingJob

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 586 · function

```
FReinstancingJob::FReinstancingJob(TSharedPtr<FBlueprintCompileReinstancer> InReinstancer)
```

AST · строки 586–594

```
587 Инициализирует — : Reinstancer(InReinstancer) , Compiler() , OldToNew(nullptr, nullptr)
591 Вызывает check(InReinstancer.IsValid())
592 Записывает в OldToNew.Key значение InReinstancer->DuplicatedClass
593 Записывает в OldToNew.Value значение InReinstancer->ClassToReinstance
```

<a id="sym-739091"></a>

## FReinstancingJob::FReinstancingJob

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 596 · function

```
FReinstancingJob::FReinstancingJob(TSharedPtr<FBlueprintCompileReinstancer> InReinstancer,TSharedPtr<FKismetCompilerContext> InCompiler)
```

AST · строки 596–604

```
597 Инициализирует — : Reinstancer(InReinstancer) , Compiler(InCompiler) , OldToNew(nullptr, nullptr)
601 Вызывает check(InReinstancer.IsValid())
602 Записывает в OldToNew.Key значение InReinstancer->DuplicatedClass
603 Записывает в OldToNew.Value значение InReinstancer->ClassToReinstance
```

<a id="sym-739092"></a>

## FReinstancingJob::FReinstancingJob

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 606 · function

```
FReinstancingJob::FReinstancingJob(TPair<UClass *,UClass * > InOldToNew)
```

AST · строки 606–611

```
607 Инициализирует — : Reinstancer() , Compiler() , OldToNew(InOldToNew)
610 Пустое тело функции.
```

<a id="sym-739093"></a>

## UE_TRACE_EVENT_BEGIN

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 613 · function

```
UE_TRACE_EVENT_BEGIN(Cpu,FlushCompilationQueue,NoSync)
```

Границы Ctags · строки 613–1840

```
620 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FlushCompilationQueueImpl)
622 Ветка препроцессора — #if WITH_EDITOR
623   Объявляет — FScopeLock ScopeLock(&Lock);
626 Объявляет — TGuardValue<bool> GuardTemplateNameFlag(GCompilingBlueprint, true);
627 Вызывает ensure(bGeneratedClassLayoutReady)
629 Если ( QueuedRequests.Num() == 0 )
631   Завершает вызов без значения
634 Объявляет — FScopedSlowTask SlowTask(17.f /* Number of steps */, LOCTEXT("FlushCompilationQueue", "Compiling blueprints..."));
635 Вызывает SlowTask.MakeDialogDelayed(1.0f)
637 Объявляет — TArray<FCompilerData> CurrentlyCompilingBPs;
638 Объявляет — double TimeCompiling = 0.0;
641 Объявляет — FScopedDurationTimer SetupTimer(TimeCompiling);
644 Объявляет — TArray<UBlueprint*> BlueprintsToRecompile;
648 Вызывает QueueOutOfDateDependencies(QueuedRequests, BlueprintsToRecompile, CurrentlyCompilingBPs)
650 Вызывает SlowTask.EnterProgressFrame()
653 Перебор — for (const FRigVMBPCompileRequest& CompileJob : QueuedRequests)
655   Если ((CompileJob.CompileOptions & EBlueprintCompileOptions::RegenerateSkeletonOnly) != EBlueprintCompileOptions::None)
657     Переходит к следующей итерации — continue;
664   Объявляет — TArray<UBlueprint*> DependentBlueprints;
665   Вызывает FBlueprintEditorUtils::GetDependentBlueprints(CompileJob.BPToCompile, DependentBlueprints)
666   Перебор — for (UBlueprint* DependentBlueprint : DependentBlueprints)
668     Если (!IsQueuedForCompilation(DependentBlueprint))
670       Записывает в DependentBlueprint->bQueuedForCompilation значение true
674       Вызывает CurrentlyCompilingBPs.Emplace( FCompilerData( DependentBlueprint, ECompilationManagerJobType::Normal, nullptr, EBlueprintCompileOptions::None, true ) )
683       Вызывает BlueprintsToRecompile.Add(DependentBlueprint)
688 Вызывает SlowTask.EnterProgressFrame()
691 Цикл — for (int32 I = 0; I < QueuedRequests.Num(); ++I)
693   Объявляет — FRigVMBPCompileRequest& QueuedJob = QueuedRequests[I];
694   Объявляет — UBlueprint* QueuedBP = QueuedJob.BPToCompile;
696   Вызывает ensure(!QueuedBP->GeneratedClass || !QueuedBP->GeneratedClass->GetDefaultObject(false) || !(QueuedBP->GeneratedClass->GetDefaultObject(false)->HasAnyFlags(RF_NeedLoad)))
699   Объявляет — bool bDefaultComponentMustBeAdded = false;
700   Объявляет — bool bHasPendingUberGraphFrame = false;
701   Объявляет — UBlueprintGeneratedClass* BPGC = Cast<UBlueprintGeneratedClass>(QueuedBP->GeneratedClass);
703   Если (BPGC)
705     Если ( BPGC->SimpleConstructionScript && BPGC->SimpleConstructionScript->GetSceneRootComponentTemplate(true) == nullptr)
708       Записывает в bDefaultComponentMustBeAdded значение FBlueprintEditorUtils::SupportsConstructionScript(QueuedBP)
711     Записывает в bHasPendingUberGraphFrame значение BPGC->UberGraphFramePointerProperty || BPGC->UberGraphFunction
714   Объявляет — bool bSkipCompile = false;
715   Объявляет — const UClass* ParentClass = QueuedBP->ParentClass;
716   Объявляет — const bool bHasClassAndMatchesParent = BPGC && BPGC->GetSuperClass() == ParentClass;
717   Если ( bHasClassAndMatchesParent && FBlueprintEditorUtils::IsDataOnlyBlueprint(QueuedBP) && !QueuedBP->bHasBeenRegenerated && QueuedBP->GetLinker() && !bDefaultComponentMustBeAdded && !bHasPendingUberGraphFrame )
722     Если (ParentClass && ParentClass->HasAllClassFlags(CLASS_Native))
724       Записывает в bSkipCompile значение true
726     Иначе
726       Если (const UClass* CurrentClass = QueuedBP->GeneratedClass)
728         Если (FStructUtils::TheSameLayout(CurrentClass, CurrentClass->GetSuperStruct()))
730           Записывает в bSkipCompile значение true
735   Если (bSkipCompile)
737     Вызывает CurrentlyCompilingBPs.Emplace( FCompilerData( QueuedBP, ECompilationManagerJobType::SkeletonOnly, QueuedJob.ClientResultsLog, QueuedJob.CompileOptions, false ) )
746     Если (QueuedBP->GeneratedClass != nullptr)
749       Записывает в QueuedBP->bIsRegeneratingOnLoad значение true
750       Вызывает FBlueprintEditorUtils::RemoveStaleFunctions(Cast<UBlueprintGeneratedClass>(QueuedBP->GeneratedClass), QueuedBP)
751       Записывает в QueuedBP->bIsRegeneratingOnLoad значение false
755     Вызывает FKismetEditorUtilities::ConformBlueprintFlagsAndComponents(QueuedBP)
757     Если (QueuedBP->GeneratedClass)
759       Вызывает FBlueprintEditorUtils::RecreateClassMetaData(QueuedBP, QueuedBP->GeneratedClass, true)
762     Вызывает QueuedRequests.RemoveAtSwap(I)
763     Операция — --I
765   Иначе
767     Объявляет — ECompilationManagerJobType JobType = ECompilationManagerJobType::Normal;
768     Если ((QueuedJob.CompileOptions & EBlueprintCompileOptions::RegenerateSkeletonOnly) != EBlueprintCompileOptions::None)
770       Записывает в JobType значение ECompilationManagerJobType::SkeletonOnly
773     Вызывает CurrentlyCompilingBPs.Emplace( FCompilerData( QueuedBP, JobType, QueuedJob.ClientResultsLog, QueuedJob.CompileOptions, false ) )
783     Вызывает BlueprintsToRecompile.Add(QueuedBP)
787 Вызывает SlowTask.EnterProgressFrame()
789 Перебор — for (UBlueprint* BP : BlueprintsToRecompile)
792   Если (UClass* OldSkeletonClass = BP->SkeletonGeneratedClass)
794     Объявляет — TArray<UClass*> SkeletonClassesToReparentList;
797     Вызывает GetDerivedClasses(OldSkeletonClass, SkeletonClassesToReparentList)
799     Перебор — for (UClass* ChildClass : SkeletonClassesToReparentList)
801       Если (UBlueprint* ChildBlueprint = UBlueprint::GetBlueprintFromClass(ChildClass))
803         Если (!IsQueuedForCompilation(ChildBlueprint))
805           Записывает в ChildBlueprint->bQueuedForCompilation значение true
806           Вызывает ensure(ChildBlueprint->bHasBeenRegenerated)
807           Вызывает CurrentlyCompilingBPs.Emplace( FCompilerData( ChildBlueprint, ECompilationManagerJobType::RelinkOnly, nullptr, EBlueprintCompileOptions::None, false ) )
823   Вызывает SlowTask.TickProgress()
840 Вызывает CurrentlyCompilingBPs.RemoveAll( [](FCompilerData& Data) { if(!IsValid(Data.BP)) { check(!Data.BP->bBeingCompiled); check(Data.BP->CurrentMessageLog == nullptr); if(UPackage* Package = Data.BP->GetOutermost()) { Package->SetDirtyFlag(Data.bPackageWasDirty); } if(Data.ResultsLog) { Data.ResultsLog->EndEvent(); } Data.BP->bQueuedForCompilation = false; return true; } return false; } )
862 Вызывает BlueprintsToRecompile.Empty()
863 Вызывает QueuedRequests.Empty()
865 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
866   Объявляет — const FString& FirstBlueprintName = (CurrentlyCompilingBPs.Num() > 0) ? CurrentlyCompilingBPs[0].BP->GetFullName() : TEXT("<No Blueprints to compile>");
869   Операция — UE_TRACE_LOG_SCOPED_T(Cpu, FlushCompilationQueue, CpuChannel) << FlushCompilationQueue.BlueprintPath(*FirstBlueprintName) << FlushCompilationQueue.TotalBlueprints(CurrentlyCompilingBPs.Num())
874 Вызывает SlowTask.EnterProgressFrame()
877 Объявляет — auto HierarchyDepthSortFn = [](const FCompilerData& CompilerDataA, const FCompilerData& CompilerDataB) { UBlueprint& A = *(CompilerDataA.BP); UBlueprint& B = *(CompilerDataB.BP); bool bAIsInterface = FBlueprintEditorUtils::IsInterfaceBlueprint(&A); bool bBIsInterface = FBlueprintEditorUtils::IsInterfaceBlueprint(&B); if(bAIsInterface && !bBIsInterface) { return true; } else if(bBIsInterface && !bAIsInterface) { return false; } // BPs that do not yet have classes should be compiled last, // so that we can guarantee their parent class is compiled // before them. We know they do not yet have child types // because they have no class themselves: if(A.GeneratedClass == nullptr && B.GeneratedClass == nullptr) { return A.GetFName().LexicalLess(B.GetFName()); } else if(A.GeneratedClass == nullptr) { return false; } else if(B.GeneratedClass == nullptr) { return true; } return FBlueprintCompileReinstancer::ReinstancerOrderingFunction(A.GeneratedClass, B.GeneratedClass); };
913 Вызывает CurrentlyCompilingBPs.Sort( HierarchyDepthSortFn )
915 Вызывает SlowTask.EnterProgressFrame()
918 Вызывает SaveConstructionHashes(CurrentlyCompilingBPs)
921 Перебор — for (FCompilerData& CompilerData : CurrentlyCompilingBPs)
923   Если (!CompilerData.ShouldSetTemporaryBlueprintFlags())
925     Переходит к следующей итерации — continue;
928   Объявляет — UBlueprint* BP = CompilerData.BP;
929   Записывает в BP->bBeingCompiled значение true
930   Записывает в BP->CurrentMessageLog значение CompilerData.ActiveResultsLog
931   Записывает в BP->bIsRegeneratingOnLoad значение !BP->bHasBeenRegenerated && BP->GetLinker()
933   Если (CompilerData.ShouldResetErrorState())
935     Объявляет — TArray<UEdGraph*> AllGraphs;
936     Вызывает BP->GetAllGraphs(AllGraphs)
937     Перебор — for (UEdGraph* Graph : AllGraphs )
939       Перебор — for (UEdGraphNode* GraphNode : Graph->Nodes)
941         Если (GraphNode)
943           Вызывает GraphNode->ClearCompilerMessage()
950 Вызывает SlowTask.EnterProgressFrame()
953 Перебор — for (FCompilerData& CompilerData : CurrentlyCompilingBPs)
955   Если (CompilerData.ShouldResetAndPopulateGeneratedVariables())
957     Вызывает CompilerData.Compiler->ResetAndPopulateBlueprintGeneratedVariables()
960   Если (!CompilerData.ShouldValidate())
962     Переходит к следующей итерации — continue;
965   Вызывает CompilerData.Compiler->ValidateVariableNames()
966   Вызывает CompilerData.Compiler->ValidateClassPropertyDefaults()
969 Вызывает SlowTask.EnterProgressFrame()
972 Перебор — for (FCompilerData& CompilerData : CurrentlyCompilingBPs)
974   Объявляет — UBlueprint* BP = CompilerData.BP;
975   Если (BP->bIsRegeneratingOnLoad)
977     Объявляет — FKismetCompilerContext& CompilerContext = *(CompilerData.Compiler);
978     Вызывает CompilerContext.PreCompileUpdateBlueprintOnLoad(BP)
982 Вызывает SlowTask.EnterProgressFrame()
985 Перебор — for (FCompilerData& CompilerData : CurrentlyCompilingBPs)
987   Объявляет — UBlueprint* BP = CompilerData.BP;
988   Если (BP->bIsRegeneratingOnLoad)
990     Вызывает FBlueprintEditorUtils::PurgeNullGraphs(BP)
991     Вызывает BP->ConformNativeComponents()
992     Если (FLinkerLoad* Linker = BP->GetLinker())
994       Если (Linker->UEVer() < VER_UE4_EDITORONLY_BLUEPRINTS)
996         Вызывает BP->ChangeOwnerOfTemplates()
1002 Вызывает SlowTask.EnterProgressFrame()
1006 Объявляет — using namespace UE::RigVM::RigVMBlueprintCompilationManager;
1008 Объявляет — TMap<UClass*, UClass*> NewSkeletonToOldSkeleton;
1009 Перебор — for (FCompilerData& CompilerData : CurrentlyCompilingBPs)
1011   Объявляет — UBlueprint* BP = CompilerData.BP;
1012   Объявляет — UClass* OldSkeletonClass = BP->SkeletonGeneratedClass;
1013   Если (OldSkeletonClass)
1015     Если (Private::ConsoleVariables::bEnableSkelReinstUpdate)
1017       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MoveDependentSkelToReinst)
1019       Вызывает FBlueprintCompileReinstancer::MoveDependentSkelToReinst(OldSkeletonClass, NewSkeletonToOldSkeleton)
1021     Иначе
1024       Вызывает MoveSkelCDOAside(OldSkeletonClass, NewSkeletonToOldSkeleton)
1034 Объявляет — bool bSkipUnneededDependencyCompilation = !Private::ConsoleVariables::bForceAllDependenciesToRecompile;
1035 Объявляет — TSet<UObject*> OldFunctionsWithSignatureChanges;
1037 Перебор — for (FCompilerData& CompilerData : CurrentlyCompilingBPs)
1039   Объявляет — UBlueprint* BP = CompilerData.BP;
1041   Если (CompilerData.ShouldRegenerateSkeleton())
1043     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RecompileSkeleton)
1044     Вызывает SCOPED_LOADTIMER_ASSET_TEXT(*BP->GetPathName())
1046     Если (BlueprintsCompiledOrSkeletonCompiled)
1048       Вызывает BlueprintsCompiledOrSkeletonCompiled->Add(BP)
1051     Записывает в BP->SkeletonGeneratedClass значение FastGenerateSkeletonClass(BP, *(CompilerData.Compiler), CompilerData.IsSkeletonOnly(), CompilerData.SkeletonFixupData)
1052     Объявляет — UBlueprintGeneratedClass* AuthoritativeClass = Cast<UBlueprintGeneratedClass>(BP->GeneratedClass);
1053     Если (AuthoritativeClass && bSkipUnneededDependencyCompilation)
1055       Если (CompilerData.InternalOptions.CompileType == EKismetCompileType::Full )
1057         Цикл — for (TFieldIterator<UFunction> FuncIt(AuthoritativeClass, EFieldIteratorFlags::ExcludeSuper); FuncIt; ++FuncIt)
1059           Объявляет — UFunction* OldFunction = *FuncIt;
1061           Если (!OldFunction->HasAnyFunctionFlags(EFunctionFlags::FUNC_BlueprintCallable))
1063             Переходит к следующей итерации — continue;
1069           Объявляет — UFunction* NewFunction = BP->SkeletonGeneratedClass->FindFunctionByName((OldFunction)->GetFName());
1070           Если ( NewFunction == nullptr || !NewFunction->IsSignatureCompatibleWith(OldFunction) || // If a function changes its net flags, callers may now need to do a full EX_FinalFunction/EX_VirtualFunction // instead of a EX_LocalFinalFunction/EX_LocalVirtualFunction: NewFunction->HasAnyFunctionFlags(FUNC_NetFuncFlags) != OldFunction->HasAnyFunctionFlags(FUNC_NetFuncFlags))
1076             Вызывает OldFunctionsWithSignatureChanges.Add(OldFunction)
1077             Выходит из ближайшего цикла или switch — break;
1083   Иначе
1085     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RelinkSkeleton)
1089     Вызывает RelinkSkeleton(BP->SkeletonGeneratedClass)
1092   Если (CompilerData.ShouldMarkUpToDateAfterSkeletonStage())
1095     Записывает в BP->Status значение BP->bHasBeenRegenerated ? CompilerData.OriginalBPStatus : BS_UpToDate
1096     Записывает в BP->bHasBeenRegenerated значение true
1097     Если (BP->GeneratedClass)
1099       Вызывает BP->GeneratedClass->ClearFunctionMapsCaches()
1106 Перебор — for (FCompilerData& CompilerData : CurrentlyCompilingBPs)
1108   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FixUpDelegateParameters)
1110   Объявляет — UBlueprint* BP = CompilerData.BP;
1111   Объявляет — TArray<FSkeletonFixupData>& ParamsToFix = CompilerData.SkeletonFixupData;
1112   Перебор — for( const FSkeletonFixupData& FixupData : ParamsToFix )
1114     Если (FDelegateProperty* DelegateProperty = CastField<FDelegateProperty>(FixupData.DelegateProperty))
1116       Вызывает FSkeletonFixupData::FixUpDelegateProperty(DelegateProperty, FixupData.MemberReference, BP->SkeletonGeneratedClass)
1118     Иначе
1118       Если (FMulticastDelegateProperty* MCDelegateProperty = CastField<FMulticastDelegateProperty>(FixupData.DelegateProperty))
1120         Вызывает FSkeletonFixupData::FixUpDelegateProperty(MCDelegateProperty, FixupData.MemberReference, BP->SkeletonGeneratedClass)
1127 Если (bSkipUnneededDependencyCompilation)
1129   Объявляет — const auto HasNoReferencesToChangedFunctions = [&OldFunctionsWithSignatureChanges](FCompilerData& Data) { if(!Data.ShouldSkipIfDependenciesAreUnchanged()) { return false; } // Anim BPs cannot skip un-needed dependency compilation as their property access bytecode // will need refreshing due to external class layouts changing (they require at least a bytecode recompile or a relink) const bool bIsAnimBlueprintClass = !!Cast<UAnimBlueprint>(Data.BP); if(bIsAnimBlueprintClass) { return false; } // if our parent is still being compiled, then we still need to be compiled: UClass* Iter = Data.BP->ParentClass; while(Iter) { if(UBlueprint* BP = Cast<UBlueprint>(Iter->ClassGeneratedBy)) { if(BP->bBeingCompiled) { return false; } } Iter = Iter->GetSuperClass(); } // look for references to a function with a signature change // in the old class, if it has none, we can skip bytecode recompile: bool bHasNoReferencesToChangedFunctions = true; UBlueprintGeneratedClass* BPGC = Cast<UBlueprintGeneratedClass>(Data.BP->GeneratedClass); if(BPGC) { for(UFunction* CalledFunction : BPGC->CalledFunctions) { if(OldFunctionsWithSignatureChanges.Contains(CalledFunction)) { bHasNoReferencesToChangedFunctions = false; break; } } } if(bHasNoReferencesToChangedFunctions) { // This BP is not actually going to be compiled, clean it up: Data.BP->bBeingCompiled = false; Data.BP->CurrentMessageLog = nullptr; if(UPackage* Package = Data.BP->GetOutermost()) { Package->SetDirtyFlag(Data.bPackageWasDirty); } if(Data.ResultsLog) { Data.ResultsLog->EndEvent(); } Data.BP->bQueuedForCompilation = false; } return bHasNoReferencesToChangedFunctions; };
1194   Вызывает CurrentlyCompilingBPs.RemoveAll(HasNoReferencesToChangedFunctions)
1201 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DetectNewDefaultVariables)
1203 Перебор — for (FCompilerData& CompilerData : CurrentlyCompilingBPs)
1205   Если (CompilerData.JobType == ECompilationManagerJobType::Normal && CompilerData.BP->bHasBeenRegenerated && // Note: This ensures that we'll only do this after the Blueprint has been loaded/created; otherwise the class may not contain any properties to find. CompilerData.BP->GeneratedClass && !CompilerData.ShouldSkipNewVariableDefaultsDetection())
1210     Объявляет — const UClass* ParentClass = CompilerData.BP->ParentClass;
1211     Цикл с условием — while (const UBlueprint* ParentBP = UBlueprint::GetBlueprintFromClass(ParentClass))
1213       Перебор — for (const FBPVariableDescription& ParentBPVarDesc : ParentBP->NewVariables)
1215         Если (!CompilerData.BP->GeneratedClass->FindPropertyByName(ParentBPVarDesc.VarName))
1217           Вызывает CompilerData.NewDefaultVariables.Add(ParentBPVarDesc)
1221       Записывает в ParentClass значение ParentBP->ParentClass
1227 Вызывает SlowTask.EnterProgressFrame()
1230 Перебор — for (FCompilerData& CompilerData : CurrentlyCompilingBPs)
1232   Если (!CompilerData.ShouldReconstructNodes())
1234     Переходит к следующей итерации — continue;
1237   Объявляет — UBlueprint* BP = CompilerData.BP;
1238   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ReconstructNodes)
1239   Вызывает SCOPED_LOADTIMER_ASSET_TEXT(*BP->GetPathName())
1240   Вызывает UE_TRACK_REFERENCING_PACKAGE_SCOPED(BP, PackageAccessTrackingOps::NAME_CookerBuildObject)
1242   Вызывает ConformToParentAndInterfaces(BP)
1245   Если (BP->bIsRegeneratingOnLoad)
1247     Вызывает FBlueprintEditorUtils::ReconstructAllNodes(BP)
1248     Вызывает FBlueprintEditorUtils::ReplaceDeprecatedNodes(BP)
1250   Иначе
1254     Вызывает FBlueprintCompileReinstancer::OptionallyRefreshNodes(BP)
1255     Объявляет — TArray<UBlueprint*> DependentBlueprints;
1256     Вызывает FBlueprintEditorUtils::GetDependentBlueprints(BP, DependentBlueprints)
1258     Перебор — for (UBlueprint* CurrentBP : DependentBlueprints)
1260       Объявляет — const EBlueprintStatus OriginalStatus = CurrentBP->Status;
1261       Объявляет — UPackage* const Package = CurrentBP->GetOutermost();
1262       Объявляет — const bool bStartedWithUnsavedChanges = Package != nullptr ? Package->IsDirty() : true;
1264       Вызывает FBlueprintEditorUtils::RefreshExternalBlueprintDependencyNodes(CurrentBP, BP->GeneratedClass)
1266       Записывает в CurrentBP->Status значение OriginalStatus
1267       Если (Package != nullptr && Package->IsDirty() && !bStartedWithUnsavedChanges)
1269         Вызывает Package->SetDirtyFlag(false)
1276   Если (GEditor && GIsEditor)
1278     Вызывает GEditor->BroadcastBlueprintPreCompile(BP)
1282   Если (CompilerData.ShouldUpdateBlueprintSearchMetadata())
1285     Если (GEditor && GIsEditor)
1288       Если (!BP->bIsRegeneratingOnLoad)
1290         Вызывает FRigVMFindInBlueprintSearchManager::Get().AddOrUpdateBlueprintSearchMetadata(BP)
1299   Записывает в BP->bHasBeenRegenerated значение true
1302 Вызывает SlowTask.EnterProgressFrame()
1308 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ReinstanceQueued)
1309 Перебор — for (FCompilerData& CompilerData : CurrentlyCompilingBPs)
1314   Если (CompilerData.ShouldSkipReinstancerCreation())
1316     Переходит к следующей итерации — continue;
1320   Объявляет — bool bRequiresReinstance = CompilerData.ShouldInitiateReinstancing();
1321   Если (!bRequiresReinstance)
1323     Объявляет — UClass* Iter = CompilerData.BP->GeneratedClass;
1324     Если (!Iter)
1326       Записывает в bRequiresReinstance значение true
1328     Цикл с условием — while (Iter)
1330       Если (Iter->HasAnyClassFlags(CLASS_NewerVersionExists))
1332         Записывает в bRequiresReinstance значение true
1333         Выходит из ближайшего цикла или switch — break;
1336       Записывает в Iter значение Iter->GetSuperClass()
1340   Если (!bRequiresReinstance)
1342     Переходит к следующей итерации — continue;
1345   Объявляет — UBlueprint* BP = CompilerData.BP;
1346   Вызывает SCOPED_LOADTIMER_ASSET_TEXT(*BP->GetPathName())
1348   Если (BP->GeneratedClass)
1350     Вызывает OldCDOs.Add(BP, BP->GeneratedClass->GetDefaultObject(false))
1353   Объявляет — EBlueprintCompileReinstancerFlags CompileReinstancerFlags = EBlueprintCompileReinstancerFlags::AutoInferSaveOnCompile | EBlueprintCompileReinstancerFlags::AvoidCDODuplication;
1357   Если (CompilerData.UseDeltaSerializationDuringReinstancing())
1359     Обновляет CompileReinstancerFlags операцией |= с EBlueprintCompileReinstancerFlags::UseDeltaSerialization
1362   Записывает в CompilerData.Reinstancer значение TSharedPtr<FBlueprintCompileReinstancer>( new FBlueprintCompileReinstancer( BP->GeneratedClass, CompileReinstancerFlags ) )
1369   Если (CompilerData.Compiler.IsValid())
1371     Записывает в CompilerData.Compiler->OldClass значение Cast<UBlueprintGeneratedClass>(CompilerData.Reinstancer->DuplicatedClass)
1374   Если (BP->GeneratedClass)
1376     Записывает в BP->GeneratedClass->bLayoutChanging значение true
1377     Вызывает CompilerData.Reinstancer->SaveSparseClassData(BP->GeneratedClass)
1382 Вызывает SlowTask.EnterProgressFrame()
1385 Перебор — for (FCompilerData& CompilerData : CurrentlyCompilingBPs)
1387   Объявляет — UBlueprint* BP = CompilerData.BP;
1388   Если (BP->GeneratedClass && BP->GeneratedClass->GetSuperClass()->HasAnyClassFlags(CLASS_NewerVersionExists))
1390     Вызывает BP->GeneratedClass->SetSuperStruct(BP->GeneratedClass->GetSuperClass()->GetAuthoritativeClass())
1392   Если (BP->GeneratedClass && CompilerData.Reinstancer.IsValid())
1394     Вызывает CompilerData.Reinstancer->TakeOwnershipOfSparseClassData(BP->GeneratedClass)
1398 Вызывает SlowTask.EnterProgressFrame()
1401 Записывает в bGeneratedClassLayoutReady значение false
1402 Перебор — for (FCompilerData& CompilerData : CurrentlyCompilingBPs)
1404   Объявляет — UBlueprint* BP = CompilerData.BP;
1405   Если (CompilerData.ShouldCompileClassLayout())
1407     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CompileClassLayout)
1408     Вызывает SCOPED_LOADTIMER_ASSET_TEXT(*BP->GetPathName())
1410     Вызывает ensure( BP->GeneratedClass == nullptr || BP->GeneratedClass->GetDefaultObject(false) == nullptr || BP->GeneratedClass->GetDefaultObject(false)->GetClass() != BP->GeneratedClass)
1414     Если (BP->ParentClass)
1416       Если (BP->GeneratedClass)
1418         Вызывает BP->GeneratedClass->SetDefaultObject(nullptr)
1422       Записывает в BP->bDisplayCompilePIEWarning значение true
1426       Объявляет — FKismetCompilerContext& CompilerContext = *(CompilerData.Compiler);
1427       Вызывает CompilerContext.CompileClassLayout(EInternalCompilerFlags::PostponeLocalsGenerationUntilPhaseTwo)
1430       Объявляет — TArray<UClass*> ClassesToRelink;
1431       Вызывает GetDerivedClasses(BP->GeneratedClass, ClassesToRelink, false)
1432       Перебор — for (UClass* ChildClass : ClassesToRelink)
1434         Вызывает ChildClass->Bind()
1435         Вызывает ChildClass->StaticLink()
1436         Вызывает ensure(ChildClass->GetDefaultObject(false) == nullptr)
1439     Иначе
1441       Вызывает CompilerData.ActiveResultsLog->Error(*LOCTEXT("KismetCompileError_MalformedParentClasss", "Blueprint @@ has missing or NULL parent class.").ToString(), BP)
1444   Иначе
1444     Если (CompilerData.Compiler.IsValid() && BP->GeneratedClass)
1446       Вызывает CompilerData.Compiler->SetNewClass( CastChecked<UBlueprintGeneratedClass>(BP->GeneratedClass) )
1462 Вызывает FixupDelegateProperties(CurrentlyCompilingBPs)
1464 Записывает в bGeneratedClassLayoutReady значение true
1466 Вызывает ProcessExtensions(CurrentlyCompilingBPs)
1468 Вызывает SlowTask.EnterProgressFrame()
1471 Объявляет — UBlueprintEditorSettings* Settings = GetMutableDefault<UBlueprintEditorSettings>();
1473 Объявляет — const bool bSaveBlueprintsAfterCompile = Settings->SaveOnCompile == SoC_Always;
1474 Объявляет — const bool bSaveBlueprintAfterCompileSucceeded = Settings->SaveOnCompile == SoC_SuccessOnly;
1476 Перебор — for (FCompilerData& CompilerData : CurrentlyCompilingBPs)
1478   Объявляет — UBlueprint* BP = CompilerData.BP;
1479   Объявляет — UClass* BPGC = BP->GeneratedClass;
1481   Если (!CompilerData.ShouldCompileClassFunctions())
1483     Если ( BPGC && ( BPGC->GetDefaultObject(false) == nullptr || BPGC->GetDefaultObject(false)->GetClass() != BPGC) )
1487       Если (CompilerData.Reinstancer.IsValid())
1489         Вызывает CompilerData.Reinstancer->PropagateSparseClassDataToNewClass(BPGC)
1492       Записывает в BPGC->bLayoutChanging значение false
1493       Вызывает BPGC->Bind()
1494       Вызывает BPGC->StaticLink(true)
1495       Вызывает BPGC->SetDefaultObject(nullptr)
1496       Вызывает BPGC->GetDefaultObject(true)
1499   Иначе
1501     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CompileClassFunctions)
1502     Вызывает SCOPED_LOADTIMER_ASSET_TEXT(*BP->GetPathName())
1505     Если (BPGC)
1507       Если (CompilerData.Reinstancer.IsValid())
1509         Вызывает CompilerData.Reinstancer->PropagateSparseClassDataToNewClass(BPGC)
1512       Если ( BPGC->GetDefaultObject(false) && BPGC->GetDefaultObject(false)->GetClass() == BPGC)
1517         Вызывает ensureAlwaysMsgf(false, TEXT("ClassDefaultObject for %s created at the wrong time - it may be corrupt. It is recommended that you save all data and restart the editor session"), *BP->GetName() )
1522         Вызывает BPGC->GetDefaultObject(false)->Rename( nullptr, // destination - this is the important part of this call. Moving the object // out of the way so we can reuse its name: GetTransientPackage(), // Rename options: REN_DoNotDirty | REN_DontCreateRedirectors )
1531       Вызывает BPGC->SetDefaultObject(nullptr)
1534       Записывает в BPGC->bLayoutChanging значение false
1536       Объявляет — FKismetCompilerContext& CompilerContext = *(CompilerData.Compiler);
1537       Вызывает CompilerContext.CompileFunctions( EInternalCompilerFlags::PostponeLocalsGenerationUntilPhaseTwo |EInternalCompilerFlags::PostponeDefaultObjectAssignmentUntilReinstancing |EInternalCompilerFlags::SkipRefreshExternalBlueprintDependencyNodes )
1544     Если (CompilerData.ActiveResultsLog->NumErrors == 0)
1547       Записывает в BP->Status значение (0 == CompilerData.ActiveResultsLog->NumWarnings) ? BS_UpToDate : BS_UpToDateWithWarnings
1549       Записывает в BP->BlueprintSystemVersion значение UBlueprint::GetCurrentBlueprintSystemVersion()
1552       Вызывает FKismetDebugUtilities::ForeachBreakpoint( BP, [](FBlueprintBreakpoint& Breakpoint) { FKismetDebugUtilities::ReapplyBreakpoint(Breakpoint); } )
1560     Иначе
1562       Записывает в BP->Status значение BS_Error
1566     Если (!BP->bIsRegeneratingOnLoad)
1568       Если (bSaveBlueprintsAfterCompile || (bSaveBlueprintAfterCompileSucceeded && BP->Status == BS_UpToDate))
1570         Вызывает CompiledBlueprintsToSave.Add(BP)
1575   Если (BPGC)
1577     Обновляет BPGC->ClassFlags операцией &= с ~CLASS_ReplicationDataIsSetUp
1578     Вызывает BPGC->SetUpRuntimeReplicationData()
1581   Вызывает FKismetCompilerUtilities::UpdateDependentBlueprints(BP)
1583   Вызывает ensure(BPGC == nullptr || BPGC->GetDefaultObject(false)->GetClass() == BPGC)
1587 Вызывает SlowTask.EnterProgressFrame()
1590 Объявляет — double TimeReinstancing = 0.0;
1593 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MoveOldClassesToNewClasses)
1595 Объявляет — TArray<FReinstancingJob> Reinstancers;
1598 Перебор — for (FCompilerData& CompilerData : CurrentlyCompilingBPs)
1600   Если (CompilerData.Reinstancer.IsValid() && CompilerData.Reinstancer->ClassToReinstance)
1602     Вызывает Reinstancers.Push( FReinstancingJob( CompilerData.Reinstancer, CompilerData.Compiler ) )
1608 Объявляет — FScopedDurationTimer ReinstTimer(TimeReinstancing);
1609 Вызывает ReinstanceBatch(Reinstancers, MutableView(ClassesToReinstance), InLoadContext, OldToNewTemplates)
1616 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SetNewDefaultVariables)
1618 Перебор — for (FCompilerData& CompilerData : CurrentlyCompilingBPs)
1620   Если (!CompilerData.NewDefaultVariables.Num())
1622     Переходит к следующей итерации — continue;
1625   Объявляет — const UBlueprintGeneratedClass* GenClass = Cast<UBlueprintGeneratedClass>(CompilerData.BP->GeneratedClass);
1627   Если (GenClass && GenClass->GetDefaultObject(false))
1629     Перебор — for (const FBPVariableDescription& NewInheritedVar : CompilerData.NewDefaultVariables)
1631       Если (const FProperty* MatchingProperty = GenClass->FindPropertyByName(NewInheritedVar.VarName))
1633         Вызывает FBlueprintEditorUtils::PropertyValueFromString(MatchingProperty, NewInheritedVar.DefaultValue, reinterpret_cast<uint8*>(GenClass->GetDefaultObject(false)))
1641 Перебор — for (FCompilerData& CompilerData : CurrentlyCompilingBPs)
1643   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PostCDOCompiled)
1645   Если (CompilerData.Compiler.IsValid())
1647     Вызывает SCOPED_LOADTIMER_ASSET_TEXT(*CompilerData.BP->GetPathName())
1648     Объявляет — UObject::FPostCDOCompiledContext PostCDOCompiledContext;
1649     Записывает в PostCDOCompiledContext.bIsRegeneratingOnLoad значение CompilerData.BP->bIsRegeneratingOnLoad
1650     Записывает в PostCDOCompiledContext.bIsSkeletonOnly значение CompilerData.IsSkeletonOnly()
1652     Вызывает CompilerData.Compiler->PostCDOCompiled(PostCDOCompiledContext)
1657 Перебор — for (FCompilerData& CompilerData : CurrentlyCompilingBPs)
1659   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ClearTemporaryFlags)
1661   Объявляет — UBlueprint* BP = CompilerData.BP;
1665   Вызывает FBlueprintEditorUtils::UpdateDelegatesInBlueprint(BP)
1670   Если (!CompilerData.IsSkeletonOnly() && !BP->bIsRegeneratingOnLoad && BP->GeneratedClass)
1672     Вызывает FKismetEditorUtilities::StripExternalComponents(BP)
1674     Если (BP->SimpleConstructionScript)
1676       Вызывает BP->SimpleConstructionScript->FixupRootNodeParentReferences()
1679     Если (BP->Status != BS_Error)
1681       Если (CompilerData.Compiler.IsValid())
1684         Вызывает CompilerData.Compiler->ValidateGeneratedClass(CastChecked<UBlueprintGeneratedClass>(BP->GeneratedClass))
1686         Если (CompilerData.ShouldValidateClassDefaultObject())
1689           Объявляет — const UObject* ClassDefaultObject = BP->GeneratedClass->GetDefaultObject(false);
1690           Если (ensureAlways(ClassDefaultObject))
1692             Вызывает FKismetCompilerUtilities::ValidateEnumProperties(ClassDefaultObject, *CompilerData.ActiveResultsLog)
1695             Объявляет — FDataValidationContext Context;
1696             Объявляет — EDataValidationResult ValidateCDOResult = ClassDefaultObject->IsDataValid(/*out*/ Context);
1697             Если (Context.GetNumErrors() + Context.GetNumWarnings() > 0)
1699               Объявляет — TArray<FText> Warnings, Errors;
1700               Вызывает Context.SplitIssues(Warnings, Errors)
1702               Перебор — for (const FText& Warning : Warnings)
1704                 Вызывает CompilerData.ActiveResultsLog->Warning(*Warning.ToString())
1707               Перебор — for (const FText& Error : Errors)
1709                 Вызывает CompilerData.ActiveResultsLog->Error(*Error.ToString())
1714             Если (CompilerData.ActiveResultsLog->NumErrors > 0)
1716               Записывает в BP->Status значение BS_Error
1718             Иначе
1718               Если (BP->Status == BS_UpToDate && CompilerData.ActiveResultsLog->NumWarnings > 0)
1720                 Записывает в BP->Status значение BS_UpToDateWithWarnings
1725       Иначе
1727         Вызывает UBlueprint::ValidateGeneratedClass(BP->GeneratedClass)
1732   Если (CompilerData.ShouldRegisterCompilerResults())
1734     Если (IsInGameThread())
1737       Объявляет — FScopedBlueprintMessageLog MessageLog(BP);
1738       Вызывает MessageLog.Log->ClearMessages()
1739       Вызывает MessageLog.Log->AddMessages(CompilerData.ActiveResultsLog->Messages, false)
1741     Иначе
1743       Вызывает Async(EAsyncExecution::TaskGraphMainThread, [Messages = CompilerData.ActiveResultsLog->Messages, WeakBP = TWeakObjectPtr<UBlueprint>(BP)]() { if (WeakBP.IsValid()) { FScopedBlueprintMessageLog MessageLog(WeakBP.Get()); MessageLog.Log->ClearMessages(); MessageLog.Log->AddMessages(Messages, false); } } )
1758   Если (CompilerData.ShouldSetTemporaryBlueprintFlags())
1760     Записывает в BP->bBeingCompiled значение false
1761     Записывает в BP->CurrentMessageLog значение nullptr
1762     Записывает в BP->bIsRegeneratingOnLoad значение false
1765   Если (UPackage* Package = BP->GetOutermost())
1767     Вызывает Package->SetDirtyFlag(CompilerData.bPackageWasDirty)
1773 Перебор — for (FCompilerData& CompilerData : CurrentlyCompilingBPs)
1775   Если (CompilerData.ShouldCompileClassFunctions())
1777     Если (BlueprintsCompiled)
1779       Вызывает BlueprintsCompiled->Add(CompilerData.BP)
1782     Если (!bSuppressBroadcastCompiled)
1785       Объявляет — TGuardValue<std::atomic<bool>, bool> ReinstancingGuard(GIsReinstancing, true);
1786       Вызывает CompilerData.BP->BroadcastCompiled()
1789     Переходит к следующей итерации — continue;
1792   Объявляет — UBlueprint* BP = CompilerData.BP;
1793   Цикл — for( TFieldIterator<UFunction> FuncIter(BP->GeneratedClass, EFieldIteratorFlags::ExcludeSuper); FuncIter; ++FuncIter )
1795     Объявляет — UFunction* CurrentFunction = *FuncIter;
1796     Если ( CurrentFunction->Script.Num() > 0 )
1798       Объявляет — FFixupBytecodeReferences ValidateAr(CurrentFunction);
1803 Если (!bSuppressBroadcastCompiled)
1805   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BroadcastBlueprintCompiled)
1807   Если (GEditor)
1809     Вызывает GEditor->BroadcastBlueprintCompiled()
1814 Вызывает SlowTask.EnterProgressFrame()
1816 Перебор — for (FCompilerData& CompilerData : CurrentlyCompilingBPs)
1818   Если (CompilerData.ResultsLog)
1820     Вызывает CompilerData.ResultsLog->EndEvent()
1822   Записывает в CompilerData.BP->bQueuedForCompilation значение false
1826 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UEdGraphPin::Purge)
1827 Вызывает UEdGraphPin::Purge()
1830 Вызывает SlowTask.EnterProgressFrame()
1832 Вызывает UE_LOGFMT(LogRigVMDeveloper, Display, "Finished compiling {0} Blueprint(s):", CurrentlyCompilingBPs.Num())
1833 Перебор — for (const FCompilerData& CompilerData : CurrentlyCompilingBPs)
1835   Вызывает UE_LOGFMT(LogRigVMDeveloper, Display, "\t{0}", CompilerData.BP->GetFullName())
1837 Вызывает UE_LOGFMT(LogRigVMDeveloper, Display, "\tTime Compiling: {0} ms. Time Reinstancing: {1} ms.", TimeCompiling * 1000.0, TimeReinstancing * 1000.0)
1839 Вызывает VerifyNoQueuedRequests(CurrentlyCompilingBPs)
```

<a id="sym-739094"></a>

## UE_TRACE_EVENT_BEGIN::__anon3f0046390102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 842 · function

```
UE_TRACE_EVENT_BEGIN::__anon3f0046390102(FCompilerData& Data)
```

Лямбда AST · строки 842–859

```
841 Захват лямбды — []
843 Если (!IsValid(Data.BP))
845   Вызывает check(!Data.BP->bBeingCompiled)
846   Вызывает check(Data.BP->CurrentMessageLog == nullptr)
847   Если (UPackage* Package = Data.BP->GetOutermost())
849     Вызывает Package->SetDirtyFlag(Data.bPackageWasDirty)
851   Если (Data.ResultsLog)
853     Вызывает Data.ResultsLog->EndEvent()
855   Записывает в Data.BP->bQueuedForCompilation значение false
856   Возвращает true
858 Возвращает false
```

<a id="sym-739095"></a>

## UE_TRACE_EVENT_BEGIN::__anon3f0046390202

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 878 · function

```
UE_TRACE_EVENT_BEGIN::__anon3f0046390202(const FCompilerData& CompilerDataA, const FCompilerData& CompilerDataB)
```

Лямбда AST · строки 878–912

```
877 Захват лямбды — []
879 Объявляет — UBlueprint& A = *(CompilerDataA.BP);
880 Объявляет — UBlueprint& B = *(CompilerDataB.BP);
882 Объявляет — bool bAIsInterface = FBlueprintEditorUtils::IsInterfaceBlueprint(&A);
883 Объявляет — bool bBIsInterface = FBlueprintEditorUtils::IsInterfaceBlueprint(&B);
885 Если (bAIsInterface && !bBIsInterface)
887   Возвращает true
889 Иначе
889   Если (bBIsInterface && !bAIsInterface)
891     Возвращает false
898 Если (A.GeneratedClass == nullptr && B.GeneratedClass == nullptr)
900   Возвращает A.GetFName().LexicalLess(B.GetFName())
902 Иначе
902   Если (A.GeneratedClass == nullptr)
904     Возвращает false
906   Иначе
906     Если (B.GeneratedClass == nullptr)
908       Возвращает true
911 Возвращает FBlueprintCompileReinstancer::ReinstancerOrderingFunction(A.GeneratedClass, B.GeneratedClass)
```

<a id="sym-739096"></a>

## UE_TRACE_EVENT_BEGIN::__anon3f0046390302

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 1130 · function

```
UE_TRACE_EVENT_BEGIN::__anon3f0046390302(FCompilerData& Data)
```

Лямбда AST · строки 1130–1191

```
1129 Захват лямбды — [&OldFunctionsWithSignatureChanges]
1131 Если (!Data.ShouldSkipIfDependenciesAreUnchanged())
1133   Возвращает false
1138 Объявляет — const bool bIsAnimBlueprintClass = !!Cast<UAnimBlueprint>(Data.BP);
1139 Если (bIsAnimBlueprintClass)
1141   Возвращает false
1145 Объявляет — UClass* Iter = Data.BP->ParentClass;
1146 Цикл с условием — while(Iter)
1148   Если (UBlueprint* BP = Cast<UBlueprint>(Iter->ClassGeneratedBy))
1150     Если (BP->bBeingCompiled)
1152       Возвращает false
1155   Записывает в Iter значение Iter->GetSuperClass()
1160 Объявляет — bool bHasNoReferencesToChangedFunctions = true;
1161 Объявляет — UBlueprintGeneratedClass* BPGC = Cast<UBlueprintGeneratedClass>(Data.BP->GeneratedClass);
1162 Если (BPGC)
1164   Перебор — for(UFunction* CalledFunction : BPGC->CalledFunctions)
1166     Если (OldFunctionsWithSignatureChanges.Contains(CalledFunction))
1168       Записывает в bHasNoReferencesToChangedFunctions значение false
1169       Выходит из ближайшего цикла или switch — break;
1174 Если (bHasNoReferencesToChangedFunctions)
1177   Записывает в Data.BP->bBeingCompiled значение false
1178   Записывает в Data.BP->CurrentMessageLog значение nullptr
1179   Если (UPackage* Package = Data.BP->GetOutermost())
1181     Вызывает Package->SetDirtyFlag(Data.bPackageWasDirty)
1183   Если (Data.ResultsLog)
1185     Вызывает Data.ResultsLog->EndEvent()
1187   Записывает в Data.BP->bQueuedForCompilation значение false
1190 Возвращает bHasNoReferencesToChangedFunctions
```

<a id="sym-739097"></a>

## UE_TRACE_EVENT_BEGIN::__anon3f0046390402

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 1555 · function

```
UE_TRACE_EVENT_BEGIN::__anon3f0046390402(FBlueprintBreakpoint& Breakpoint)
```

Лямбда AST · строки 1555–1557

```
1554 Захват лямбды — []
1556 Вызывает FKismetDebugUtilities::ReapplyBreakpoint(Breakpoint)
```

<a id="sym-739098"></a>

## UE_TRACE_EVENT_BEGIN::__anon3f0046390502

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 1745 · function

```
UE_TRACE_EVENT_BEGIN::__anon3f0046390502()
```

Лямбда AST · строки 1745–1752

```
1744 Захват лямбды — [Messages = CompilerData.ActiveResultsLog->Messages, WeakBP = TWeakObjectPtr<UBlueprint>(BP)]
1746 Если (WeakBP.IsValid())
1748   Объявляет — FScopedBlueprintMessageLog MessageLog(WeakBP.Get());
1749   Вызывает MessageLog.Log->ClearMessages()
1750   Вызывает MessageLog.Log->AddMessages(Messages, false)
```

<a id="sym-739099"></a>

## FRigVMBlueprintCompilationManagerImpl::FixupDelegateProperties

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 1842 · function

```
void FRigVMBlueprintCompilationManagerImpl::FixupDelegateProperties(const TArray<FCompilerData> & InCurrentlyCompilingBPs)
```

AST · строки 1842–1892

```
1844 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FixupDelegateProperties)
1846 Если (InCurrentlyCompilingBPs.Num() <= 1)
1849   Завершает вызов без значения
1853 Объявляет — TMap<FFieldVariant, FFieldVariant> AllFieldMappings;
1854 Перебор — for (const FCompilerData& CompilerData : InCurrentlyCompilingBPs)
1857   Если (CompilerData.Reinstancer.IsValid())
1859     Объявляет — TMap<FFieldVariant, FFieldVariant> FieldMappings;
1860     Вызывает CompilerData.Reinstancer->GenerateFieldMappings(FieldMappings)
1861     Вызывает AllFieldMappings.Append(MoveTemp(FieldMappings))
1865 Объявляет — auto FixupDelegateProperty = [&AllFieldMappings](FDelegateProperty* DelegateProperty) { // See if the current signature references a stale function (i.e. one that has been regenerated). auto* PossiblyStaleFunctionPtr = &DelegateProperty->SignatureFunction; if (FFieldVariant* GeneratedFunctionMapping = AllFieldMappings.Find(*PossiblyStaleFunctionPtr)) { // Update the stale reference to point to the regenerated function instead. *PossiblyStaleFunctionPtr = CastChecked<UFunction>(GeneratedFunctionMapping->ToUObject()); } };
1876 Перебор — for (const TPair<FFieldVariant, FFieldVariant>& FieldMapping : AllFieldMappings)
1879   Если (FDelegateProperty* ClassDelegateProperty = CastField<FDelegateProperty>(FieldMapping.Value.ToField()))
1881     Вызывает FixupDelegateProperty(ClassDelegateProperty)
1883   Иначе
1883     Если (UFunction* Function = Cast<UFunction>(FieldMapping.Value.ToUObject()))
1886       Перебор — for (FDelegateProperty* LocalDelegateProperty : TFieldRange<FDelegateProperty>(Function, EFieldIterationFlags::IncludeDeprecated))
1888         Вызывает FixupDelegateProperty(LocalDelegateProperty)
```

<a id="sym-739100"></a>

## FRigVMBlueprintCompilationManagerImpl::FixupDelegateProperties::__anon3f0046390602

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 1866 · function

```
FRigVMBlueprintCompilationManagerImpl::FixupDelegateProperties::__anon3f0046390602(FDelegateProperty* DelegateProperty)
```

Лямбда AST · строки 1866–1874

```
1865 Захват лямбды — [&AllFieldMappings]
1868 Объявляет — auto* PossiblyStaleFunctionPtr = &DelegateProperty->SignatureFunction;
1869 Если (FFieldVariant* GeneratedFunctionMapping = AllFieldMappings.Find(*PossiblyStaleFunctionPtr))
1872   Записывает в *PossiblyStaleFunctionPtr значение CastChecked<UFunction>(GeneratedFunctionMapping->ToUObject())
```

<a id="sym-739101"></a>

## FRigVMBlueprintCompilationManagerImpl::ProcessExtensions

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 1894 · function

```
void FRigVMBlueprintCompilationManagerImpl::ProcessExtensions(const TArray<FCompilerData> & InCurrentlyCompilingBPs)
```

AST · строки 1894–1945

```
1896 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProcessExtensions)
1898 Если (CompilerExtensions.Num() == 0)
1900   Завершает вызов без значения
1903 Перебор — for (const FCompilerData& CompilerData : InCurrentlyCompilingBPs)
1905   Объявляет — UBlueprint* BP = CompilerData.BP;
1906   Объявляет — FRigVMBlueprintCompiledData CompiledData;
1908   Если (CompilerData.ShouldCompileClassLayout())
1911     Объявляет — UClass* Iter = BP->GetClass();
1912     Цикл с условием — while(Iter != UBlueprint::StaticClass()->GetSuperClass())
1914       Объявляет — auto* Extensions = CompilerExtensions.Find(Iter);
1915       Если (Extensions)
1918         Если (CompiledData.IntermediateGraphs.Num() == 0)
1920           Если (CompilerData.Compiler->ConsolidatedEventGraph)
1922             Вызывает CompiledData.IntermediateGraphs.Emplace(CompilerData.Compiler->ConsolidatedEventGraph)
1925           Перебор — for(const FKismetFunctionContext& Fn : CompilerData.Compiler->FunctionList)
1927             Если (Fn.SourceGraph == CompilerData.Compiler->ConsolidatedEventGraph)
1929               Переходит к следующей итерации — continue;
1932             Вызывает CompiledData.IntermediateGraphs.Emplace(Fn.SourceGraph)
1936         Перебор — for(URigVMBlueprintCompilerExtension* Extension : *Extensions)
1938           Вызывает Extension->BlueprintCompiled(*CompilerData.Compiler, CompiledData)
1941       Записывает в Iter значение Iter->GetSuperClass()
```

<a id="sym-739102"></a>

## FRigVMBlueprintCompilationManagerImpl::FlushReinstancingQueueImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 1947 · function

```
void FRigVMBlueprintCompilationManagerImpl::FlushReinstancingQueueImpl(bool bFindAndReplaceCDOReferences,TMap<UClass *,TMap<UObject *,UObject * >> * OldToNewTemplates)
```

AST · строки 1947–2027

```
1949 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FlushReinstancingQueueImpl)
1951 Ветка препроцессора — #if WITH_EDITOR
1952   Объявляет — FScopeLock ScopeLock(&Lock);
1955 Если (GCompilingBlueprint)
1957   Завершает вызов без значения
1960 Объявляет — TGuardValue<bool> GuardTemplateNameFlag(GCompilingBlueprint, true);
1962 Если (ClassesToReinstance.Num() == 0)
1964   Вызывает ClassHashes.Reset()
1965   Завершает вызов без значения
1968 Объявляет — double TimeReinstancing = 0.0;
1969 Объявляет — int NumClassesToReinstance = ClassesToReinstance.Num();
1971 Объявляет — FScopedDurationTimer ReinstTimer(TimeReinstancing);
1973 Объявляет — TGuardValue<std::atomic<bool>, bool> ReinstancingGuard(GIsReinstancing, true);
1975 Объявляет — TMap<UClass*, UClass*> ClassesToReinstanceOwned = ObjectPtrDecay(MoveTemp(ClassesToReinstance));
1976 Записывает в ClassesToReinstance значение {}
1978 Объявляет — FReplaceInstancesOfClassParameters Options;
1979 Записывает в Options.bArchetypesAreUpToDate значение true
1980 Записывает в Options.bReplaceReferencesToOldCDOs значение bFindAndReplaceCDOReferences
1981 Записывает в Options.OldToNewTemplates значение OldToNewTemplates
1982 Записывает в Options.ConstructionVersioningData значение ClassHashes.Num() > 0 ? &ClassHashes : nullptr
1983 Вызывает FBlueprintCompileReinstancer::BatchReplaceInstancesOfClass(ClassesToReinstanceOwned, Options)
1984 Вызывает ClassHashes.Reset()
1987 Если (IsAsyncLoading() && (!IsAsyncLoadingMultithreaded() || !IsInActualLoadingThread()))
1993   Цикл — for (TMap<UClass*, UClass*>::TIterator It(ClassesToReinstanceOwned); It; ++It)
1995     Если (!ClassHasInstancesAsyncLoading(It->Key))
1998       Вызывает It->Key->DestroyPropertiesPendingDestruction()
1999       Вызывает It->Value->DestroyPropertiesPendingDestruction()
2000       Вызывает It.RemoveCurrent()
2004   Записывает в ClassesToReinstance значение ObjectPtrWrap(MoveTemp(ClassesToReinstanceOwned))
2006 Иначе
2009   Цикл — for (decltype(ClassesToReinstanceOwned)::TIterator It(ClassesToReinstanceOwned); It; ++It)
2011     Вызывает It->Key->DestroyPropertiesPendingDestruction()
2012     Вызывает It->Value->DestroyPropertiesPendingDestruction()
2017 Ветка препроцессора — #if VERIFY_NO_STALE_CLASS_REFERENCES
2018   Вызывает FBlueprintSupport::ValidateNoRefsToOutOfDateClasses()
2021 Ветка препроцессора — #if VERIFY_NO_BAD_SKELETON_REFERENCES
2022   Вызывает FBlueprintSupport::ValidateNoExternalRefsToSkeletons()
2025 Вызывает UE_LOGFMT(LogRigVMDeveloper, Display, "Finished reinstancing for {0} class(es):", NumClassesToReinstance)
2026 Вызывает UE_LOGFMT(LogRigVMDeveloper, Display, "\tTime Reinstancing: {0} ms.", TimeReinstancing * 1000.0)
```

<a id="sym-739103"></a>

## FRigVMBlueprintCompilationManagerImpl::HasBlueprintsToCompile

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 2029 · function

```
bool FRigVMBlueprintCompilationManagerImpl::HasBlueprintsToCompile() const
```

AST · строки 2029–2032

```
2031 Возвращает QueuedRequests.Num() != 0
```

<a id="sym-739104"></a>

## FRigVMBlueprintCompilationManagerImpl::IsGeneratedClassLayoutReady

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 2034 · function

```
bool FRigVMBlueprintCompilationManagerImpl::IsGeneratedClassLayoutReady() const
```

AST · строки 2034–2037

```
2036 Возвращает bGeneratedClassLayoutReady
```

<a id="sym-739105"></a>

## FRigVMBlueprintCompilationManagerImpl::GetDefaultValue

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 2039 · function

```
void FRigVMBlueprintCompilationManagerImpl::GetDefaultValue(const UClass * ForClass,const FProperty * Property,FString & OutDefaultValueAsString) const
```

AST · строки 2039–2067

```
2041 Если (!ForClass || !Property)
2043   Завершает вызов без значения
2046 Если (ForClass->GetDefaultObject(false))
2048   Вызывает FBlueprintEditorUtils::PropertyValueToString(Property, (uint8*)ForClass->GetDefaultObject(false), OutDefaultValueAsString)
2050 Иначе
2052   Объявляет — UBlueprint* BP = Cast<UBlueprint>(ForClass->ClassGeneratedBy);
2053   Если (ensure(BP))
2055     Объявляет — const auto* OldCDO = OldCDOs.Find(BP);
2056     Если (OldCDO && *OldCDO)
2058       Объявляет — const UClass* OldClass = (*OldCDO)->GetClass();
2059       Объявляет — const FProperty* OldProperty = OldClass->FindPropertyByName(Property->GetFName());
2060       Если (OldProperty)
2062         Вызывает FBlueprintEditorUtils::PropertyValueToString(OldProperty, (uint8*)OldCDO->Get(), OutDefaultValueAsString)
```

<a id="sym-739106"></a>

## FRigVMBlueprintCompilationManagerImpl::VerifyNoQueuedRequests

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 2069 · function

```
void FRigVMBlueprintCompilationManagerImpl::VerifyNoQueuedRequests(const TArray<FCompilerData> & CurrentlyCompilingBPs)
```

AST · строки 2069–2088

```
2071 Если (QueuedRequests.Num() != 0)
2073   Объявляет — FString QueuedBlueprints = TEXT("");
2074   Перебор — for (const FRigVMBPCompileRequest& Request: QueuedRequests)
2076     Обновляет QueuedBlueprints операцией += с Request.BPToCompile->GetName() + TEXT(" ")
2078   Объявляет — FString CompilingBlueprints = TEXT("");
2079   Перебор — for (const FCompilerData& CompilerData : CurrentlyCompilingBPs)
2081     Обновляет CompilingBlueprints операцией += с CompilerData.BP->GetName() + TEXT(" ")
2084   Вызывает ensureMsgf(false, TEXT("Blueprints requested compilation while compiling other blueprints: %s\nWhile Compiling: %s"), *QueuedBlueprints, *CompilingBlueprints)
```

<a id="sym-739107"></a>

## FRigVMBlueprintCompilationManagerImpl::SaveConstructionHashes

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 2090 · function

```
void FRigVMBlueprintCompilationManagerImpl::SaveConstructionHashes(const TArray<FCompilerData> & CurrentlyCompilingBPs)
```

AST · строки 2090–2131

```
2092 Если ( !UE::RigVM::RigVMBlueprintCompilationManager::Private::ConsoleVariables::bAllowFastReinstancing )
2094   Завершает вызов без значения
2100 Перебор — for (const FCompilerData& CompilerData : CurrentlyCompilingBPs)
2102   Объявляет — UBlueprint* BP = CompilerData.BP;
2103   Если (const UClass* OriginalClass = BP->GeneratedClass)
2105     Если ( const UObject* CDO = OriginalClass->GetDefaultObject(false) )
2107       Если ( FOverridableManager::Get().IsEnabled(CDO) )
2109         Завершает вызов без значения
2115 Перебор — for (const FCompilerData& CompilerData : CurrentlyCompilingBPs)
2117   Объявляет — UBlueprint* BP = CompilerData.BP;
2118   Если (const UClass* OriginalClass = BP->GeneratedClass)
2120     Если (OriginalClass->GetDefaultObject(false))
2123       Объявляет — FBlake3Hash ConstructionHash = FBlueprintCompileReinstancer::CalculateConstructionHashIfNecessary(OriginalClass);
2124       Если (ConstructionHash != FBlake3Hash())
2126         Вызывает ClassHashes.Add(OriginalClass, ConstructionHash)
```

<a id="sym-739108"></a>

## FRigVMBlueprintCompilationManagerImpl::ReparentHierarchies

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 2133 · function

```
void FRigVMBlueprintCompilationManagerImpl::ReparentHierarchies(const TMap<UClass *,UClass * > & OldToNewClasses,EReparentClassOptions Options)
```

AST · строки 2133–2298

```
2135 Объявляет — const bool bReplaceReferencesToOldClasses = (Options & EReparentClassOptions::ReplaceReferencesToOldClasses) != EReparentClassOptions::None;
2136 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ReparentHierarchies)
2139 Объявляет — TArray<UClass*> ClassesOrdered;
2141 Объявляет — TMap<UClass*, UClass*> NewToOldClasses;
2143 Объявляет — TSet<UClass*> Classes;
2144 Перебор — for (const TPair<UClass*, UClass*>& OldToNewClass : OldToNewClasses)
2147   Если (OldToNewClass.Key->GetDefaultObject(false) == nullptr)
2149     Переходит к следующей итерации — continue;
2152   Вызывает Classes.Add(OldToNewClass.Value)
2153   Вызывает NewToOldClasses.Add(OldToNewClass.Value, OldToNewClass.Key)
2155   Объявляет — TArray<UClass*> DerivedClasses;
2158   Вызывает GetDerivedClasses(OldToNewClass.Key, DerivedClasses)
2160   Перебор — for (UClass* DerivedClass : DerivedClasses)
2162     Если (DerivedClass->GetDefaultObject(false) == nullptr && DerivedClass->GetSparseClassData(EGetSparseClassDataMethod::ReturnIfNull) == nullptr)
2167       Переходит к следующей итерации — continue;
2170     Если (DerivedClass->HasAnyClassFlags(CLASS_NewerVersionExists))
2173       Переходит к следующей итерации — continue;
2176     Если (OldToNewClasses.Find(DerivedClass) == nullptr)
2178       Вызывает Classes.Add(DerivedClass)
2183 Записывает в ClassesOrdered значение Classes.Array()
2188 Вызывает ClassesOrdered.Sort( [](UClass& A, UClass& B)->bool { return FBlueprintCompileReinstancer::ReinstancerOrderingFunction(&A, &B); } )
2191 Объявляет — TArray<FReinstancingJob> Reinstancers;
2192 Перебор — for (UClass* Class : ClassesOrdered)
2194   Объявляет — UClass* const* OldClass = NewToOldClasses.Find(Class);
2195   Если (OldClass)
2197     Вызывает Reinstancers.Push( FReinstancingJob( TPair<UClass*, UClass*>(*OldClass, Class) ) )
2199   Иначе
2201     Вызывает Reinstancers.Push( FReinstancingJob( TSharedPtr<FBlueprintCompileReinstancer>( new FBlueprintCompileReinstancer( Class, EBlueprintCompileReinstancerFlags::AutoInferSaveOnCompile | EBlueprintCompileReinstancerFlags::AvoidCDODuplication ) ), TSharedPtr<FKismetCompilerContext>() ) )
2211     Объявляет — FReinstancingJob& ReinstancingJob = Reinstancers.Last();
2212     Вызывает ReinstancingJob.Reinstancer->SaveSparseClassData(Class)
2213     Вызывает ensure(ReinstancingJob.Reinstancer->DuplicatedClass && ReinstancingJob.Reinstancer->ClassToReinstance)
2217 Перебор — for (const FReinstancingJob& ReinstancingJob : Reinstancers)
2219   Если (ReinstancingJob.Reinstancer.IsValid())
2221     Вызывает ReinstancingJob.Reinstancer->TakeOwnershipOfSparseClassData(ReinstancingJob.OldToNew.Value)
2227 Объявляет — TMap<UClass*, UClass*> OldClassToNewClassIncludingChildren = OldToNewClasses;
2228 Перебор — for (const FReinstancingJob& ReinstancingJob : Reinstancers)
2230   Объявляет — UClass* ClassToReinstance = ReinstancingJob.OldToNew.Value;
2233   Если (ReinstancingJob.Reinstancer.IsValid())
2235     Записывает в ClassToReinstance->ClassConstructor значение nullptr
2236     Записывает в ClassToReinstance->ClassVTableHelperCtorCaller значение nullptr
2237     Вызывает ClassToReinstance->CppClassStaticFunctions.Reset()
2240     Объявляет — UClass* const* NewParent = OldToNewClasses.Find(ClassToReinstance->GetSuperClass());
2241     Если (NewParent)
2243       Вызывает ClassToReinstance->SetSuperStruct(*NewParent)
2246     Вызывает ClassToReinstance->Bind()
2247     Вызывает ClassToReinstance->ClearFunctionMapsCaches()
2248     Вызывает ClassToReinstance->StaticLink(true)
2251   Вызывает OldClassToNewClassIncludingChildren.Add(ReinstancingJob.OldToNew.Key, ClassToReinstance)
2255 Объявляет — TMap<UClass*, TMap<UObject*, UObject*>> OldToNewTemplates;
2256 Вызывает ReinstanceBatch(Reinstancers, OldClassToNewClassIncludingChildren, nullptr, &OldToNewTemplates)
2259 Объявляет — TMap<UClass*, UClass*> OldClassToNewClassDerivedTypes;
2261 Если (bReplaceReferencesToOldClasses)
2263   Записывает в OldClassToNewClassDerivedTypes значение OldClassToNewClassIncludingChildren
2266 Перебор — for (const FReinstancingJob& ReinstancingJob : Reinstancers)
2268   Вызывает OldClassToNewClassDerivedTypes.Add(ReinstancingJob.OldToNew)
2270 Объявляет — TGuardValue<std::atomic<bool>, bool> ReinstancingGuard(GIsReinstancing, true);
2271 Объявляет — FReplaceInstancesOfClassParameters BatchOptions;
2272 Записывает в BatchOptions.bArchetypesAreUpToDate значение true
2273 Записывает в BatchOptions.bReplaceReferencesToOldClasses значение bReplaceReferencesToOldClasses
2276 Объявляет — TSet<UObject*> OldObjects;
2277 Перебор — for (TPair<UClass*, UClass*> OldToNew : OldClassToNewClassDerivedTypes)
2279   Вызывает ensure(OldToNew.Value->HasAnyClassFlags(CLASS_TokenStreamAssembled))
2281   Объявляет — TArray< UObject* > OldObjectsOfType;
2282   Вызывает GetObjectsOfClass(OldToNew.Key, OldObjectsOfType)
2284   Перебор — for (UObject* Obj : OldObjectsOfType)
2286     Если (Obj->HasAnyFlags(RF_NewerVersionExists))
2288       Вызывает OldObjects.Add(Obj)
2292 Записывает в BatchOptions.ObjectsThatShouldUseOldStuff значение &OldObjects
2293 Записывает в BatchOptions.InstancesThatShouldUseOldClass значение &OldObjects
2294 Записывает в BatchOptions.bReplaceReferencesToOldCDOs значение true
2295 Записывает в BatchOptions.OldToNewTemplates значение &OldToNewTemplates
2297 Вызывает FBlueprintCompileReinstancer::BatchReplaceInstancesOfClass(OldClassToNewClassDerivedTypes, BatchOptions )
```

<a id="sym-739109"></a>

## FRigVMBlueprintCompilationManagerImpl::ReparentHierarchies::__anon3f0046390702

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 2188 · function

```
bool FRigVMBlueprintCompilationManagerImpl::ReparentHierarchies::__anon3f0046390702(UClass& A, UClass& B)
```

Лямбда AST · строки 2188–2188

```
2188 Захват лямбды — []
2188 Возвращает FBlueprintCompileReinstancer::ReinstancerOrderingFunction(&A, &B)
```

<a id="sym-739110"></a>

## FRigVMBlueprintCompilationManagerImpl::BuildDSOMap

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 2301 · function

```
void FRigVMBlueprintCompilationManagerImpl::BuildDSOMap(UObject * OldObject,UObject * NewObject,const TMap<UClass *,UClass * > & InOldToNewClassMap,TMap<UObject *,UObject * > & OutOldToNewDSO)
```

AST · строки 2301–2329

```
2304 Объявляет — TArray<UObject*> OldSubobjects;
2305 Вызывает ForEachObjectWithOuter(OldObject, [&OldSubobjects](UObject* Object) { if (Object->HasAnyFlags(RF_DefaultSubObject|RF_ArchetypeObject)) { OldSubobjects.Add(Object); } }, EGetObjectsFlags::None)
2313 Перебор — for(UObject* OldSubobject : OldSubobjects)
2315   Объявляет — UObject* NewSubobject = NewObject ? StaticFindObjectFast(UObject::StaticClass(), NewObject, OldSubobject->GetFName()) : nullptr;
2319   Если (NewSubobject && InOldToNewClassMap.Contains(NewSubobject->GetClass()))
2321     Переходит к следующей итерации — continue;
2326   Вызывает OutOldToNewDSO.Add(OldSubobject, NewSubobject)
2327   Вызывает BuildDSOMap(OldSubobject, NewSubobject, InOldToNewClassMap, OutOldToNewDSO)
```

<a id="sym-739111"></a>

## FRigVMBlueprintCompilationManagerImpl::BuildDSOMap::__anon3f0046390802

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 2306 · function

```
FRigVMBlueprintCompilationManagerImpl::BuildDSOMap::__anon3f0046390802(UObject* Object)
```

Лямбда AST · строки 2306–2311

```
2305 Захват лямбды — [&OldSubobjects]
2307 Если (Object->HasAnyFlags(RF_DefaultSubObject|RF_ArchetypeObject))
2309   Вызывает OldSubobjects.Add(Object)
```

<a id="sym-739112"></a>

## FRigVMBlueprintCompilationManagerImpl::ReinstanceBatch

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 2331 · function

```
void FRigVMBlueprintCompilationManagerImpl::ReinstanceBatch(TArray<FReinstancingJob> & Reinstancers,TMap<UClass *,UClass * > & InOutOldToNewClassMap,FUObjectSerializeContext * InLoadContext,TMap<UClass *,TMap<UObject *,UObject * >> * OldToNewTemplates)
```

AST · строки 2331–3021

```
2333 Объявляет — TGuardValue<std::atomic<bool>, bool> ReinstancingGuard(GIsReinstancing, true);
2337 Объявляет — UE::Core::Private::FPlayInEditorLoadingScope PlayInEditorIDScope(INDEX_NONE);
2339 Объявляет — const auto FilterOutOfDateClasses = [](TArray<UClass*>& ClassList) { // Old versions of classes can be abandoned, classes without CDOs have no instances and don't require reinstancing // but they may still require reparenting.. ClassList.RemoveAllSwap( [](UClass* Class) { return Class->HasAnyClassFlags(CLASS_NewerVersionExists); } ); };
2346 Объявляет — const auto HasChildren = [FilterOutOfDateClasses](UClass* InClass) -> bool { TArray<UClass*> ChildTypes; GetDerivedClasses(InClass, ChildTypes, false); FilterOutOfDateClasses(ChildTypes); return ChildTypes.Num() > 0; };
2354 Объявляет — TSet<UClass*> ClassesToReparentSet;
2355 Объявляет — TArray<UClass*> ClassesToReparent;
2356 Объявляет — TSet<UClass*> ClassesToReinstance;
2360 Перебор — for (const FReinstancingJob& ReinstancingJob : Reinstancers)
2362   Объявляет — UClass* OldClass = ReinstancingJob.OldToNew.Key;
2363   Если (!OldClass)
2365     Переходит к следующей итерации — continue;
2368   Объявляет — UClass* NewClass = ReinstancingJob.OldToNew.Value;
2370   Вызывает InOutOldToNewClassMap.Add(OldClass, NewClass)
2372   Если (!HasChildren(OldClass))
2374     Переходит к следующей итерации — continue;
2377   Объявляет — bool bParentLayoutChanged = !FStructUtils::TheSameLayout(OldClass, NewClass);
2379   Если (!bParentLayoutChanged)
2382     Объявляет — UBlueprintGeneratedClass* OldParent = Cast<UBlueprintGeneratedClass>(OldClass);
2383     Объявляет — UBlueprintGeneratedClass* NewBPGC = Cast<UBlueprintGeneratedClass>(NewClass);
2385     Если (OldParent && NewBPGC && OldParent->UberGraphFunction)
2387       Записывает в bParentLayoutChanged значение !FStructUtils::TheSameLayout(OldParent->UberGraphFunction, NewBPGC->UberGraphFunction)
2391   Если (bParentLayoutChanged)
2394     Объявляет — TArray<UClass*> ClassesToReinstanceList;
2395     Вызывает GetDerivedClasses(OldClass, ClassesToReinstanceList)
2396     Вызывает FilterOutOfDateClasses(ClassesToReinstanceList)
2398     Перебор — for(UClass* ClassToReinstance : ClassesToReinstanceList)
2400       Если (IsValid(ClassToReinstance))
2402         Если (ClassToReinstance->GetDefaultObject(false))
2404           Вызывает ClassesToReinstance.Add(ClassToReinstance)
2406         Иначе
2408           Объявляет — bool bAlreadyInSet = false;
2409           Вызывает ClassesToReparentSet.Add(ClassToReinstance, &bAlreadyInSet)
2410           Если (!bAlreadyInSet)
2412             Вызывает ClassesToReparent.Add(ClassToReinstance)
2418   Иначе
2421     Объявляет — TArray<UClass*> ClassesToReparentList;
2422     Вызывает GetDerivedClasses(OldClass, ClassesToReparentList, false)
2423     Вызывает FilterOutOfDateClasses(ClassesToReparentList)
2425     Перебор — for(UClass* ClassToReparent : ClassesToReparentList)
2427       Если (IsValid(ClassToReparent))
2429         Объявляет — bool bAlreadyInSet = false;
2430         Вызывает ClassesToReparentSet.Add(ClassToReparent, &bAlreadyInSet)
2431         Если (!bAlreadyInSet)
2433           Вызывает ClassesToReparent.Add(ClassToReparent)
2440 Вызывает Algo::TopologicalSort(ClassesToReparent, [&InOutOldToNewClassMap](UClass* Class) { TArray<UClass*> Dependencies; UClass* CurrentClass = Class; while (UClass* SuperClass = CurrentClass->GetSuperClass()) { if(UClass** NewSuperClass = InOutOldToNewClassMap.Find(SuperClass)) { Dependencies.Add(*NewSuperClass); } else { Dependencies.Add(SuperClass); } CurrentClass = SuperClass; } return Dependencies; })
2461 Перебор — for(UClass* Class : ClassesToReparent)
2463   Объявляет — UClass** NewParent = InOutOldToNewClassMap.Find(Class->GetSuperClass());
2464   Вызывает check(NewParent && *NewParent)
2465   Вызывает Class->SetSuperStruct(*NewParent)
2466   Вызывает Class->Bind()
2467   Вызывает Class->StaticLink(true)
2469   Обновляет Class->ClassFlags операцией &= с ~CLASS_ReplicationDataIsSetUp
2470   Вызывает Class->SetUpRuntimeReplicationData()
2474 Перебор — for(UClass* Class : ClassesToReinstance)
2476   Объявляет — UObject* OriginalCDO = Class->GetDefaultObject(false);
2477   Вызывает Reinstancers.Emplace( FReinstancingJob ( TSharedPtr<FBlueprintCompileReinstancer>( new FBlueprintCompileReinstancer( Class, EBlueprintCompileReinstancerFlags::AutoInferSaveOnCompile|EBlueprintCompileReinstancerFlags::AvoidCDODuplication ) ), TSharedPtr<FKismetCompilerContext>() ) )
2490   Объявляет — TSharedPtr<FBlueprintCompileReinstancer>& NewestReinstancer = Reinstancers.Last().Reinstancer;
2491   Вызывает ensure(NewestReinstancer->DuplicatedClass && NewestReinstancer->ClassToReinstance)
2493   Объявляет — UClass* SuperClass = NewestReinstancer->ClassToReinstance->GetSuperClass();
2494   Если (ensure(SuperClass))
2496     Если (SuperClass->HasAnyClassFlags(CLASS_NewerVersionExists))
2498       Вызывает NewestReinstancer->ClassToReinstance->SetSuperStruct(SuperClass->GetAuthoritativeClass())
2503   Вызывает NewestReinstancer->ClassToReinstance->Bind()
2504   Вызывает NewestReinstancer->ClassToReinstance->StaticLink(true)
2506   Обновляет NewestReinstancer->ClassToReinstance->ClassFlags операцией &= с ~CLASS_ReplicationDataIsSetUp
2507   Вызывает NewestReinstancer->ClassToReinstance->SetUpRuntimeReplicationData()
2512 Объявляет — TSet<UBlueprint*> DependentBPs;
2513 Объявляет — TMap<FFieldVariant, FFieldVariant> FieldMappings;
2514 Перебор — for (FReinstancingJob& ReinstancingJob : Reinstancers)
2516   Если (ReinstancingJob.OldToNew.Key)
2518     Вызывает InOutOldToNewClassMap.Add(ReinstancingJob.OldToNew.Key, ReinstancingJob.OldToNew.Value)
2521   Если (ReinstancingJob.Reinstancer.IsValid())
2523     Объявляет — UBlueprint* CompiledBlueprint = UBlueprint::GetBlueprintFromClass(ReinstancingJob.OldToNew.Value);
2524     Вызывает ReinstancingJob.Reinstancer->UpdateBytecodeReferences(DependentBPs, FieldMappings)
2528 Вызывает FBlueprintCompileReinstancer::FinishUpdateBytecodeReferences(DependentBPs, FieldMappings)
2534 Объявляет — TArray<FReinstancingJob*> ReinstancersPtr;
2535 Вызывает ReinstancersPtr.Reset(Reinstancers.Num())
2536 Перебор — for (FReinstancingJob& ReinstancingJob : Reinstancers)
2538   Вызывает ReinstancersPtr.Add(&ReinstancingJob)
2541 Вызывает Algo::TopologicalSort(ReinstancersPtr, [&Reinstancers](FReinstancingJob* ReinstancingJob) { TArray<FReinstancingJob*> Dependencies; auto AddDependentClass = [&Dependencies,&Reinstancers](UClass* DependentClass) { if (FReinstancingJob* ReinstancingJob = Reinstancers.FindByPredicate([DependentClass](FReinstancingJob& ReinstancingJob) { return ReinstancingJob.OldToNew.Key == DependentClass;})) { Dependencies.Add(ReinstancingJob); } }; if (UClass* OldClass = ReinstancingJob->OldToNew.Key) { AddDependentClass(OldClass->GetSuperClass()); if (const UObject* CDO = OldClass->GetDefaultObject(false)) { TArray<UObject*> ContainedOldObjects; GetObjectsWithOuter(CDO, ContainedOldObjects); for (const UObject* OldObject : ContainedOldObjects) { AddDependentClass(OldObject->GetClass()); } } } return Dependencies; })
2571 Перебор — for (const FReinstancingJob* ReinstancingJobPtr : ReinstancersPtr)
2573   Объявляет — TSharedPtr<FBlueprintCompileReinstancer> const& Reinstancer = ReinstancingJobPtr->Reinstancer;
2574   Если (!Reinstancer.IsValid())
2576     Переходит к следующей итерации — continue;
2581   Объявляет — UClass* NewClass = ReinstancingJobPtr->OldToNew.Value;
2582   Если (!NewClass || NewClass->GetSparseClassData(EGetSparseClassDataMethod::ReturnIfNull) != nullptr)
2584     Переходит к следующей итерации — continue;
2588   Вызывает Reinstancer->PropagateSparseClassDataToNewClass(NewClass)
2593 Перебор — for (const FReinstancingJob* ReinstancingJobPtr : ReinstancersPtr)
2595   Объявляет — const FReinstancingJob& ReinstancingJob = *ReinstancingJobPtr;
2596   Объявляет — UObject* OldCDO = nullptr;
2597   Объявляет — UClass* OldClass = ReinstancingJob.OldToNew.Key;
2599   Если (OldClass)
2601     Записывает в OldCDO значение OldClass->GetDefaultObject(false)
2602     Если (OldCDO && ReinstancingJob.Reinstancer.IsValid())
2606       Объявляет — const bool bUsingOverrideSerialization = FOverridableManager::Get().IsEnabled(OldCDO);
2607       Объявляет — const bool bUseDeltaSerialization = bUsingOverrideSerialization ? true : (ReinstancingJob.Reinstancer.IsValid() ? ReinstancingJob.Reinstancer->bUseDeltaSerializationToCopyProperties : false);
2608       Объявляет — UClass* NewClass = ReinstancingJob.OldToNew.Value;
2612       Если (NewClass->GetDefaultObject(false) != nullptr && bUsingOverrideSerialization)
2621         Вызывает NewClass->GetDefaultObject(false)->Rename(nullptr, GetTransientPackage(), REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
2622         Вызывает NewClass->SetDefaultObject(nullptr)
2624       Объявляет — UObject* NewCDO = NewClass->GetDefaultObject(true);
2626       Объявляет — UBlueprint* CompiledBlueprint = UBlueprint::GetBlueprintFromClass(OldClass);
2627       Если (CompiledBlueprint && CompiledBlueprint->bIsRegeneratingOnLoad)
2630         Вызывает FBlueprintSupport::RepairDeferredDependenciesInObject(OldCDO)
2633       Объявляет — TMap<UObject*, UObject*> CreatedInstanceMap;
2634       Объявляет — TArray< TTuple<UObject*, UObject*>> OrderedListOfObjectToCopy;
2635       Вызывает FBlueprintCompileReinstancer::PreCreateSubObjectsForReinstantiation(InOutOldToNewClassMap, OldCDO, NewCDO, CreatedInstanceMap, nullptr, &OrderedListOfObjectToCopy)
2638       Объявляет — TMap<UObject*, UObject*> OldToNewInstanceMap(CreatedInstanceMap);
2639       Если (TMap<UObject*, UObject*>* OldToNewTemplateMap = OldToNewTemplates ? OldToNewTemplates->Find(OldClass->GetSuperClass()) : nullptr)
2641         Вызывает OldToNewInstanceMap.Append(*OldToNewTemplateMap)
2643       Перебор — for(const auto& Pair : OrderedListOfObjectToCopy)
2645         Вызывает FBlueprintCompileReinstancer::CopyPropertiesForUnrelatedObjects(Pair.Key, Pair.Value, /*bClearExternalReferences*/true, bUseDeltaSerialization, /*bOnlyHandleDirectSubObjects*/true, &OldToNewInstanceMap, &InOutOldToNewClassMap)
2648       Если (OldToNewTemplates && !OldToNewInstanceMap.IsEmpty())
2650         Вызывает OldToNewTemplates->FindOrAdd(OldClass).Append(OldToNewInstanceMap)
2653       Если (ReinstancingJob.Compiler.IsValid())
2655         Вызывает ReinstancingJob.Compiler->PropagateValuesToCDO(NewCDO, OldCDO)
2660   Если (UBlueprintGeneratedClass* BPGClass = Cast<UBlueprintGeneratedClass>(ReinstancingJob.OldToNew.Value))
2662     Вызывает BPGClass->UpdateCustomPropertyListForPostConstruction()
2665     Если (ReinstancingJob.Reinstancer.IsValid())
2667       Объявляет — UBlueprint* CurrentBP = CastChecked<UBlueprint>(BPGClass->ClassGeneratedBy);
2668       Объявляет — UObject* NewCDO = CurrentBP->GeneratedClass->GetDefaultObject(false);
2669       Объявляет — FLinkerLoad* CurrentLinker = CurrentBP->GetLinker();
2670       Если (CurrentLinker)
2672         Объявляет — int32 OldCDOIndex = INDEX_NONE;
2673         Объявляет — int32 OldClassIndex = INDEX_NONE;
2675         Цикл — for (int32 i = 0; i < CurrentLinker->ExportMap.Num(); i++)
2677           Объявляет — FObjectExport& ThisExport = CurrentLinker->ExportMap[i];
2686           Если ((ThisExport.ObjectFlags & RF_ClassDefaultObject) && (ThisExport.ObjectName == NewCDO->GetFName()))
2688             Записывает в OldCDOIndex значение i
2691           Если (ThisExport.ObjectName == BPGClass->GetFName() && ThisExport.OuterIndex.IsNull() /* The class has to be a direct subobject of the package */ )
2695             Записывает в OldClassIndex значение i
2699         Если (OldCDOIndex != INDEX_NONE)
2701           Вызывает CurrentLinker->PRIVATE_PatchNewObjectIntoExport(OldCDOIndex, NewCDO, InLoadContext)
2702           Вызывает NewCDO->CheckDefaultSubobjects()
2704         Если (OldClassIndex != INDEX_NONE)
2706           Вызывает CurrentLinker->PRIVATE_PatchNewObjectIntoExport(OldClassIndex, BPGClass, InLoadContext)
2713 Объявляет — TMap<UObject*, UObject*> OldArchetypeToNewArchetype;
2717 Объявляет — TSet<UObject*> ArchetypeReferencers;
2721 Если (IsInGameThread() && GUnrealEd && GUnrealEd->Trans)
2723   Вызывает ArchetypeReferencers.Add(GUnrealEd->Trans)
2726 Перебор — for (FReinstancingJob* ReinstancingJobPtr : ReinstancersPtr)
2728   Объявляет — FReinstancingJob& ReinstancingJob = *ReinstancingJobPtr;
2729   Объявляет — UClass* OldClass = ReinstancingJob.OldToNew.Key;
2730   Если (OldClass)
2732     Вызывает SCOPED_LOADTIMER_ASSET_TEXT(*WriteToString<256>(TEXT("Reinstancing "), *GetPathNameSafe(ReinstancingJob.OldToNew.Value)))
2734     Объявляет — UClass* NewClass = ReinstancingJob.OldToNew.Value;
2735     Если (NewClass && OldClass->GetDefaultObject(false) && NewClass->GetDefaultObject(false) && OldClass->GetDefaultObject(false) != NewClass->GetDefaultObject(false))
2740       Вызывает OldArchetypeToNewArchetype.Add(OldClass->GetDefaultObject(false), NewClass->GetDefaultObject(false))
2742       Вызывает BuildDSOMap(OldClass->GetDefaultObject(false), NewClass->GetDefaultObject(false), InOutOldToNewClassMap, OldArchetypeToNewArchetype)
2745     Объявляет — TArray<UObject*> ArchetypeObjects;
2746     Вызывает GetObjectsOfClass(OldClass, ArchetypeObjects, /*bIncludeDerivedClasses*/false, RF_NoFlags, EInternalObjectFlags::Garbage)
2752     Вызывает ArchetypeObjects.RemoveAllSwap( [&InOutOldToNewClassMap](UObject* Obj) { bool bIsArchetype = Obj->HasAnyFlags(RF_ArchetypeObject|RF_InheritableComponentTemplate) || (FOverridableManager::Get().IsEnabled(Obj) && Obj->GetOutermostObject()->HasAnyFlags(RF_ClassDefaultObject)) || Obj->GetTypedOuter<UBlueprintGeneratedClass>() || Obj->GetTypedOuter<UBlueprint>(); // remove if this is not an archetype or its already in the transient package, note // that things that are not directly outered to the transient package will be // 'reinst'd', this is specifically to handle components, which need to be up to date // on the REINST_ actor class: // Also no need to reinstantiate if our outer is also being reinstantiated as an archetype. return !bIsArchetype || Obj->GetOutermost() == GetTransientPackage() || Obj->HasAnyFlags(RF_NewerVersionExists) || InOutOldToNewClassMap.Find(Obj->GetOuter()->GetClass()); } )
2773     Перебор — for (UObject* Archetype : ArchetypeObjects)
2775       Вызывает ReinstancingJob.OldArchetypeObjects.Add(Archetype)
2779       Объявляет — UObject* Iter = Archetype->GetOuter();
2780       Цикл с условием — while(Iter)
2782         Объявляет — UBlueprintGeneratedClass* IterAsBPGC = Cast<UBlueprintGeneratedClass>(Iter);
2783         Объявляет — UBlueprint* IterAsBP = Cast<UBlueprint>(Iter);
2784         Если (Iter->HasAnyFlags(RF_ClassDefaultObject) || (IterAsBPGC && !IterAsBPGC->HasAnyClassFlags(CLASS_NewerVersionExists)) || IterAsBP)
2788           Вызывает ArchetypeReferencers.Add(Iter)
2793           Если (IterAsBPGC)
2795             Вызывает ArchetypeReferencers.Add(IterAsBPGC->ClassGeneratedBy)
2796             Записывает в IterAsBP значение Cast<UBlueprint>(IterAsBPGC->ClassGeneratedBy)
2798           Если (IterAsBP)
2800             Если (IterAsBP->SkeletonGeneratedClass)
2802               Вызывает ArchetypeReferencers.Add(IterAsBP->SkeletonGeneratedClass)
2807           Если (FOverridableManager::Get().IsEnabled(Archetype))
2809             Вызывает ForEachObjectWithOuter(Iter, [Archetype, &ArchetypeReferencers](UObject* SubObject) { if (SubObject != Archetype && !SubObject->IsIn(Archetype)) { ArchetypeReferencers.Add(SubObject); } })
2817           Иначе
2819             Объявляет — TArray<UObject*> ContainedObjects;
2820             Вызывает GetObjectsWithOuter(Iter, ContainedObjects)
2821             Вызывает ArchetypeReferencers.Append(ContainedObjects)
2824         Записывает в Iter значение Iter->GetOuter()
2831     Вызывает Algo::TopologicalSort(ReinstancingJob.OldArchetypeObjects, [&ArchetypeObjects](const FReinstancingJob::FArchetypeInfo& OldArchetypeInfo) { TArray<UObject*> Dependencies; if (OldArchetypeInfo.ArchetypeTemplate && !OldArchetypeInfo.ArchetypeTemplate->HasAnyFlags(RF_ClassDefaultObject)) { if(ArchetypeObjects.Contains(OldArchetypeInfo.ArchetypeTemplate)) { Dependencies.Add(OldArchetypeInfo.ArchetypeTemplate); } else { UE_LOGF(LogRigVMDeveloper, Warning, "Expecting the template object (%ls) of archetype (%ls) to already be in the list of archetypes", *GetNameSafe(OldArchetypeInfo.ArchetypeTemplate), *GetNameSafe(OldArchetypeInfo.Archetype)); } } return Dependencies; })
2852 Перебор — for (const FReinstancingJob* ReinstancingJobPtr : ReinstancersPtr)
2854   Объявляет — const FReinstancingJob& ReinstancingJob = *ReinstancingJobPtr;
2855   Объявляет — UClass* OldClass = ReinstancingJob.OldToNew.Key;
2856   Если (OldClass)
2858     Вызывает SCOPED_LOADTIMER_ASSET_TEXT(*WriteToString<256>(TEXT("FinishReinstancing "), *GetPathNameSafe(ReinstancingJob.OldToNew.Value)))
2860     Объявляет — UClass* NewClass = ReinstancingJob.OldToNew.Value;
2862     Объявляет — TSet<UObject*> CachedArchetypeObjects;
2863     Объявляет — FEditorCacheArchetypeManager& CacheManager = FEditorCacheArchetypeManager::Get();
2864     Объявляет — TMap<UObject*, UObject*>* OldToNewTemplatesForClass = OldToNewTemplates ? &OldToNewTemplates->FindOrAdd(OldClass) : nullptr;
2866     Перебор — for(const FReinstancingJob::FArchetypeInfo& OldArchetypeInfo : ReinstancingJob.OldArchetypeObjects)
2868       Объявляет — UObject* OldInstance = OldArchetypeInfo.Archetype;
2871       Объявляет — FName OriginalName = OldInstance->GetFName();
2872       Объявляет — UObject* OriginalOuter = OldInstance->GetOuter();
2873       Объявляет — EObjectFlags OriginalFlags = OldInstance->GetFlags();
2878       Объявляет — TArray<UObject*> ArchetypeInstances;
2879       Вызывает OldInstance->GetArchetypeInstances(ArchetypeInstances)
2880       Перебор — for (UObject* ArchetypeInstance : ArchetypeInstances)
2882         Вызывает CacheManager.CacheArchetype(ArchetypeInstance)
2883         Вызывает CachedArchetypeObjects.Add(ArchetypeInstance)
2885         Вызывает ForEachObjectWithOuter(ArchetypeInstance, [&CachedArchetypeObjects, &CacheManager](UObject* SubObject) { CacheManager.CacheArchetype(SubObject); CachedArchetypeObjects.Add(SubObject); })
2892       Объявляет — UObject* Destination = GetTransientOuterForRename(OldInstance->GetClass());
2893       Вызывает OldInstance->Rename( nullptr, // destination - this is the important part of this call. Moving the object // out of the way so we can reuse its name: Destination, // Rename options: REN_DoNotDirty | REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
2902       Объявляет — FMakeClassSpawnableOnScope TemporarilySpawnable(NewClass);
2903       Объявляет — const EObjectFlags FlagMask = RF_Public | RF_ArchetypeObject | RF_Transactional | RF_Transient | RF_TextExportTransient | RF_InheritableComponentTemplate | RF_Standalone;
2905       Объявляет — UObject* Template = nullptr;
2906       Если (UObject** NewArchetypeTemplate = OldArchetypeInfo.ArchetypeTemplate ? OldArchetypeToNewArchetype.Find(OldArchetypeInfo.ArchetypeTemplate) : nullptr)
2908         Записывает в Template значение *NewArchetypeTemplate
2910       Объявляет — UObject* NewArchetype = NewObject<UObject>(OriginalOuter, NewClass, OriginalName, OriginalFlags & FlagMask, Template);
2912       Вызывает OldArchetypeToNewArchetype.Add(OldInstance, NewArchetype)
2913       Если (OldToNewTemplatesForClass)
2915         Вызывает OldToNewTemplatesForClass->Add(OldInstance, NewArchetype)
2919       Вызывает BuildDSOMap(OldInstance, NewArchetype, InOutOldToNewClassMap, OldArchetypeToNewArchetype)
2921       Вызывает ArchetypeReferencers.Add(NewArchetype)
2923       Вызывает FLinkerLoad::PRIVATE_PatchNewObjectIntoExport(OldInstance, NewArchetype)
2926       Если (NewArchetype)
2931         Объявляет — const bool bUseDeltaSerialization = ReinstancingJob.Reinstancer.IsValid() ? ReinstancingJob.Reinstancer->bUseDeltaSerializationToCopyProperties : false;
2933         Объявляет — TMap<UObject*, UObject*> CreatedInstanceMap;
2934         Объявляет — TArray< TTuple<UObject*, UObject*>> OrderedListOfObjectToCopy;
2935         Вызывает FBlueprintCompileReinstancer::PreCreateSubObjectsForReinstantiation(InOutOldToNewClassMap, OldInstance, NewArchetype, CreatedInstanceMap, nullptr, &OrderedListOfObjectToCopy)
2938         Объявляет — TMap<UObject*, UObject*> OldToNewInstanceMap(CreatedInstanceMap);
2939         Если (TMap<UObject*, UObject*>* OldToNewTemplateMap = OldToNewTemplates ? OldToNewTemplates->Find(OldClass->GetSuperClass()) : nullptr)
2941           Вызывает OldToNewInstanceMap.Append(*OldToNewTemplateMap)
2943         Перебор — for (const auto& Pair : OrderedListOfObjectToCopy)
2945           Вызывает FBlueprintCompileReinstancer::CopyPropertiesForUnrelatedObjects(Pair.Key, Pair.Value, /*bClearExternalReferences*/false, bUseDeltaSerialization, /*bOnlyHandleDirectSubObjects*/true, &OldToNewInstanceMap, &InOutOldToNewClassMap)
2948         Если (OldToNewTemplates && !OldToNewInstanceMap.IsEmpty())
2950           Вызывает OldToNewTemplates->FindOrAdd(OldClass).Append(OldToNewInstanceMap)
2953         Вызывает OldInstance->RemoveFromRoot()
2954         Вызывает OldInstance->MarkAsGarbage()
2959     Перебор — for (UObject* CachedArchetypeObject : CachedArchetypeObjects)
2961       Вызывает CacheManager.ResetCacheArchetype(CachedArchetypeObject)
2968 Вызывает UE::FPropertyBagRepository::Get().ReassociateObjects(OldArchetypeToNewArchetype)
2973 Перебор — for (const FReinstancingJob* ReinstancingJobPtr : ReinstancersPtr)
2975   Объявляет — const FReinstancingJob& ReinstancingJob = *ReinstancingJobPtr;
2976   Вызывает ArchetypeReferencers.Add(ReinstancingJob.OldToNew.Value)
2977   Вызывает ArchetypeReferencers.Add(ReinstancingJob.OldToNew.Value->ClassGeneratedBy)
2979   Если (!ReinstancingJob.Reinstancer.IsValid())
2981     Переходит к следующей итерации — continue;
2984   Если (UBlueprint* BP = Cast<UBlueprint>(ReinstancingJob.OldToNew.Value->ClassGeneratedBy))
2988     Если ( ensure(BP->SkeletonGeneratedClass) )
2990       Вызывает ArchetypeReferencers.Add(BP->SkeletonGeneratedClass)
2992     Перебор — for(const TWeakObjectPtr<UBlueprint>& Dependency : BP->CachedDependencies)
2994       Если (UBlueprint* DependencyBP = Dependency.Get())
2996         Вызывает ArchetypeReferencers.Add(DependencyBP)
3004 Цикл — for (TObjectIterator<UObjectRedirector> Itr; Itr; ++Itr)
3006   Если (Itr->DestinationObject && Itr->DestinationObject->HasAnyFlags(RF_ClassDefaultObject|RF_ArchetypeObject))
3009     Вызывает ArchetypeReferencers.Add(*Itr)
3013 Перебор — for(UObject* ArchetypeReferencer : ArchetypeReferencers)
3016   Если (IsValid(ArchetypeReferencer))
3018     Объявляет — FArchiveReplaceObjectRef<UObject> ReplaceInCDOAr(ArchetypeReferencer, OldArchetypeToNewArchetype);
```

<a id="sym-739113"></a>

## FRigVMBlueprintCompilationManagerImpl::ReinstanceBatch::__anon3f0046390902

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 2340 · function

```
FRigVMBlueprintCompilationManagerImpl::ReinstanceBatch::__anon3f0046390902(TArray<UClass*>& ClassList)
```

Лямбда AST · строки 2340–2344

```
2339 Захват лямбды — []
2343 Вызывает ClassList.RemoveAllSwap( [](UClass* Class) { return Class->HasAnyClassFlags(CLASS_NewerVersionExists); } )
```

<a id="sym-739114"></a>

## FRigVMBlueprintCompilationManagerImpl::ReinstanceBatch::__anon3f0046390902::__anon3f0046390a02

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 2343 · function

```
FRigVMBlueprintCompilationManagerImpl::ReinstanceBatch::__anon3f0046390902::__anon3f0046390a02(UClass* Class)
```

Лямбда AST · строки 2343–2343

```
2343 Захват лямбды — []
2343 Возвращает Class->HasAnyClassFlags(CLASS_NewerVersionExists)
```

<a id="sym-739115"></a>

## FRigVMBlueprintCompilationManagerImpl::ReinstanceBatch::__anon3f0046390b02

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 2347 · function

```
bool FRigVMBlueprintCompilationManagerImpl::ReinstanceBatch::__anon3f0046390b02(UClass* InClass)
```

Лямбда AST · строки 2347–2352

```
2346 Захват лямбды — [FilterOutOfDateClasses]
2348 Объявляет — TArray<UClass*> ChildTypes;
2349 Вызывает GetDerivedClasses(InClass, ChildTypes, false)
2350 Вызывает FilterOutOfDateClasses(ChildTypes)
2351 Возвращает ChildTypes.Num() > 0
```

<a id="sym-739116"></a>

## FRigVMBlueprintCompilationManagerImpl::ReinstanceBatch::__anon3f0046390c02

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 2441 · function

```
FRigVMBlueprintCompilationManagerImpl::ReinstanceBatch::__anon3f0046390c02(UClass* Class)
```

Лямбда AST · строки 2441–2459

```
2440 Захват лямбды — [&InOutOldToNewClassMap]
2442 Объявляет — TArray<UClass*> Dependencies;
2444 Объявляет — UClass* CurrentClass = Class;
2445 Цикл с условием — while (UClass* SuperClass = CurrentClass->GetSuperClass())
2447   Если (UClass** NewSuperClass = InOutOldToNewClassMap.Find(SuperClass))
2449     Вызывает Dependencies.Add(*NewSuperClass)
2451   Иначе
2453     Вызывает Dependencies.Add(SuperClass)
2455   Записывает в CurrentClass значение SuperClass
2458 Возвращает Dependencies
```

<a id="sym-739117"></a>

## FRigVMBlueprintCompilationManagerImpl::ReinstanceBatch::__anon3f0046390d02

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 2542 · function

```
FRigVMBlueprintCompilationManagerImpl::ReinstanceBatch::__anon3f0046390d02(FReinstancingJob* ReinstancingJob)
```

Лямбда AST · строки 2542–2568

```
2541 Захват лямбды — [&Reinstancers]
2543 Объявляет — TArray<FReinstancingJob*> Dependencies;
2544 Объявляет — auto AddDependentClass = [&Dependencies,&Reinstancers](UClass* DependentClass) { if (FReinstancingJob* ReinstancingJob = Reinstancers.FindByPredicate([DependentClass](FReinstancingJob& ReinstancingJob) { return ReinstancingJob.OldToNew.Key == DependentClass;})) { Dependencies.Add(ReinstancingJob); } };
2552 Если (UClass* OldClass = ReinstancingJob->OldToNew.Key)
2554   Вызывает AddDependentClass(OldClass->GetSuperClass())
2556   Если (const UObject* CDO = OldClass->GetDefaultObject(false))
2558     Объявляет — TArray<UObject*> ContainedOldObjects;
2559     Вызывает GetObjectsWithOuter(CDO, ContainedOldObjects)
2560     Перебор — for (const UObject* OldObject : ContainedOldObjects)
2562       Вызывает AddDependentClass(OldObject->GetClass())
2567 Возвращает Dependencies
```

<a id="sym-739118"></a>

## FRigVMBlueprintCompilationManagerImpl::ReinstanceBatch::__anon3f0046390d02::__anon3f0046390e02

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 2545 · function

```
FRigVMBlueprintCompilationManagerImpl::ReinstanceBatch::__anon3f0046390d02::__anon3f0046390e02(UClass* DependentClass)
```

Лямбда AST · строки 2545–2550

```
2544 Захват лямбды — [&Dependencies,&Reinstancers]
2546 Если (FReinstancingJob* ReinstancingJob = Reinstancers.FindByPredicate([DependentClass](FReinstancingJob& ReinstancingJob) { return ReinstancingJob.OldToNew.Key == DependentClass;}))
2548   Вызывает Dependencies.Add(ReinstancingJob)
```

<a id="sym-739119"></a>

## FRigVMBlueprintCompilationManagerImpl::ReinstanceBatch::__anon3f0046390d02::__anon3f0046390e02::__anon3f0046390f02

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 2546 · function

```
FRigVMBlueprintCompilationManagerImpl::ReinstanceBatch::__anon3f0046390d02::__anon3f0046390e02::__anon3f0046390f02(FReinstancingJob& ReinstancingJob)
```

Лямбда AST · строки 2546–2546

```
2546 Захват лямбды — [DependentClass]
2546 Возвращает ReinstancingJob.OldToNew.Key == DependentClass
```

<a id="sym-739120"></a>

## FRigVMBlueprintCompilationManagerImpl::ReinstanceBatch::__anon3f0046391002

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 2754 · function

```
FRigVMBlueprintCompilationManagerImpl::ReinstanceBatch::__anon3f0046391002(UObject* Obj)
```

Лямбда AST · строки 2754–2769

```
2753 Захват лямбды — [&InOutOldToNewClassMap]
2755 Объявляет — bool bIsArchetype = Obj->HasAnyFlags(RF_ArchetypeObject|RF_InheritableComponentTemplate) || (FOverridableManager::Get().IsEnabled(Obj) && Obj->GetOutermostObject()->HasAnyFlags(RF_ClassDefaultObject)) || Obj->GetTypedOuter<UBlueprintGeneratedClass>() || Obj->GetTypedOuter<UBlueprint>();
2765 Возвращает !bIsArchetype || Obj->GetOutermost() == GetTransientPackage() || Obj->HasAnyFlags(RF_NewerVersionExists) || InOutOldToNewClassMap.Find(Obj->GetOuter()->GetClass())
```

<a id="sym-739121"></a>

## FRigVMBlueprintCompilationManagerImpl::ReinstanceBatch::__anon3f0046391102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 2810 · function

```
FRigVMBlueprintCompilationManagerImpl::ReinstanceBatch::__anon3f0046391102(UObject* SubObject)
```

Лямбда AST · строки 2810–2815

```
2809 Захват лямбды — [Archetype, &ArchetypeReferencers]
2811 Если (SubObject != Archetype && !SubObject->IsIn(Archetype))
2813   Вызывает ArchetypeReferencers.Add(SubObject)
```

<a id="sym-739122"></a>

## FRigVMBlueprintCompilationManagerImpl::ReinstanceBatch::__anon3f0046391202

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 2832 · function

```
FRigVMBlueprintCompilationManagerImpl::ReinstanceBatch::__anon3f0046391202(const FReinstancingJob::FArchetypeInfo& OldArchetypeInfo)
```

Лямбда AST · строки 2832–2847

```
2831 Захват лямбды — [&ArchetypeObjects]
2833 Объявляет — TArray<UObject*> Dependencies;
2834 Если (OldArchetypeInfo.ArchetypeTemplate && !OldArchetypeInfo.ArchetypeTemplate->HasAnyFlags(RF_ClassDefaultObject))
2836   Если (ArchetypeObjects.Contains(OldArchetypeInfo.ArchetypeTemplate))
2838     Вызывает Dependencies.Add(OldArchetypeInfo.ArchetypeTemplate)
2840   Иначе
2842     Вызывает UE_LOGF(LogRigVMDeveloper, Warning, "Expecting the template object (%ls) of archetype (%ls) to already be in the list of archetypes", *GetNameSafe(OldArchetypeInfo.ArchetypeTemplate), *GetNameSafe(OldArchetypeInfo.Archetype))
2846 Возвращает Dependencies
```

<a id="sym-739123"></a>

## FRigVMBlueprintCompilationManagerImpl::ReinstanceBatch::__anon3f0046391302

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 2886 · function

```
FRigVMBlueprintCompilationManagerImpl::ReinstanceBatch::__anon3f0046391302(UObject* SubObject)
```

Лямбда AST · строки 2886–2889

```
2885 Захват лямбды — [&CachedArchetypeObjects, &CacheManager]
2887 Вызывает CacheManager.CacheArchetype(SubObject)
2888 Вызывает CachedArchetypeObjects.Add(SubObject)
```

<a id="sym-739124"></a>

## FRigVMBlueprintCompilationManagerImpl::FastGenerateSkeletonClass

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 3030 · function

```
UClass * FRigVMBlueprintCompilationManagerImpl::FastGenerateSkeletonClass(UBlueprint * BP,FKismetCompilerContext & CompilerContext,bool bIsSkeletonOnly,TArray<FSkeletonFixupData> & OutSkeletonFixupData)
```

AST с фрагментами · строки 3030–3591

```
3032 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
3034 Объявляет — FCompilerResultsLog MessageLog;
3036 Объявляет — UClass* ParentClass = BP->ParentClass;
3037 Если (ParentClass == nullptr)
3039   Возвращает nullptr
3042 Если (ParentClass->ClassGeneratedBy)
3044   Если (UBlueprint* ParentBP = Cast<UBlueprint>(ParentClass->ClassGeneratedBy))
3046     Если (ParentBP->SkeletonGeneratedClass)
3048       Записывает в ParentClass значение ParentBP->SkeletonGeneratedClass
3053 Объявляет — UBlueprintGeneratedClass* Ret = nullptr;
3054 Объявляет — UBlueprintGeneratedClass* OriginalNewClass = CompilerContext.NewClass;
3055 Объявляет — FString SkelClassName = FString::Printf(TEXT("SKEL_%s_C"), *BP->GetName());
3058 Объявляет — TGuardValue<EKismetCompileType::Type> GuardCompileType(CompilerContext.CompileOptions.CompileType, EKismetCompileType::SkeletonOnly);
3060 Если (BP->SkeletonGeneratedClass == nullptr)
3063   Записывает в BP->SkeletonGeneratedClass значение FindObject<UBlueprintGeneratedClass>(BP->GetOutermost(), *SkelClassName)
3066 Если (BP->SkeletonGeneratedClass == nullptr)
3068   Вызывает CompilerContext.SpawnNewClass(SkelClassName)
3069   Записывает в Ret значение CompilerContext.NewClass
3070   Вызывает Ret->SetFlags(RF_Transient)
3071   Записывает в CompilerContext.NewClass значение OriginalNewClass
3073 Иначе
3075   Записывает в Ret значение CastChecked<UBlueprintGeneratedClass>(*(BP->SkeletonGeneratedClass))
3078   Если (Ret->GetSuperClass() != ParentClass)
3080     Вызывает CompilerContext.ValidateVariableNames()
3083   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS CompilerContext.CleanAndSanitizeClass(Ret, MutableView(Ret->ClassDefaultObject));
3085   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
3088 Записывает в Ret->ClassGeneratedBy значение BP
3091 Объявляет — const auto MakeFunction = [Ret, ParentClass, Schema, BP, &MessageLog, &OutSkeletonFixupData] ( FName FunctionNameFName, UField::FLinkedListBuilder& UFieldListBuilder, EFunctionFlags InFunctionFlags, const TArray<UK2Node_FunctionResult*>& ReturnNodes, const TArray<UEdGraphPin*>& InputPins, bool bIsStaticFunction, bool bForceArrayStructRefsConst, UFunction* SignatureOverride) -> UFunction* { if(!ensure(FunctionNameFName != FName()) || FindObjectFast<UField>(Ret, FunctionNameFName)) { return nullptr; } UFunction* NewFunction = NewObject<UFunction>(Ret, FunctionNameFName, RF_Public|RF_Transient); Ret->AddFunctionToFunctionMap(NewFunction, NewFunction->GetFName()); UFieldListBuilder.AppendNoTerminate(*NewFunction); if(bIsStaticFunction) { NewFunction->FunctionFlags |= FUNC_Static; } UFunction* ParentFn = ParentClass->FindFunctionByName(NewFunction->GetFName()); // Set the parent function prior to searching for a corresponding interface class function. This matches what // is done in the full path (@see FKismetCompilerContext::PrecompileFunction). It is ok for this to be NULL. NewFunction->SetSuperStruct(ParentFn); if(ParentFn == nullptr) { // check for function in implemented interfaces: for(const FBPInterfaceDescription& BPID : BP->ImplementedInterfaces) { // we only want the *skeleton* version of the function: UClass* InterfaceClass = BPID.Interface; // We need to null check because FBlueprintEditorUtils::ConformImplementedInterfaces won't run until
				// after the skeleton classes have been generated:
				if(InterfaceClass)
				{
					if(UBlueprint* Owner = Cast<UBlueprint>(InterfaceClass->ClassGeneratedBy))
					{
						if( ensure(Owner->SkeletonGeneratedClass) )
						{
							InterfaceClass = Owner->SkeletonGeneratedClass;
						}
					}

					if(UFunction* ParentInterfaceFn = InterfaceClass->FindFunctionByName(NewFunction->GetFName()))
					{
						ParentFn = ParentInterfaceFn;
						break;
					}
				}
			}
		}

		FField::FLinkedListBuilder PropertyListBuilder(&NewFunction->ChildProperties);

		// params:
		if(ParentFn || SignatureOverride)
		{
			UFunction* SignatureFn = ParentFn ? ParentFn : SignatureOverride;
			NewFunction->FunctionFlags |= (SignatureFn->FunctionFlags & (FUNC_FuncInherit | FUNC_Public | FUNC_Protected | FUNC_Private | FUNC_BlueprintPure));
			for (TFieldIterator<FProperty> PropIt(SignatureFn); PropIt && (PropIt->PropertyFlags & CPF_Parm); ++PropIt)
			{
				FProperty* ClonedParam = CastField<FProperty>(FField::Duplicate(*PropIt, NewFunction, PropIt->GetFName(), RF_AllFlags, EInternalObjectFlags_AllFlags & ~(EInternalObjectFlags::Native)));
				check(ClonedParam);
				ClonedParam->PropertyFlags |= CPF_BlueprintVisible|CPF_BlueprintReadOnly;
				ClonedParam->Next = nullptr;
				PropertyListBuilder.AppendNoTerminate(*ClonedParam);
			}
			FMetaData::CopyMetadata(SignatureFn, NewFunction);
		}
		else
		{
			NewFunction->FunctionFlags |= InFunctionFlags;
			for(UEdGraphPin* Pin : InputPins)
			{
				if(Pin->Direction == EEdGraphPinDirection::EGPD_Output && !Schema->IsExecPin(*Pin) && Pin->ParentPin == nullptr && Pin->GetFName() != UK2Node_Event::DelegateOutputName)
				{
					// Reimplementation of FKismetCompilerContext::CreatePropertiesFromList without dependence on 'terms'
					FProperty* Param = FKismetCompilerUtilities::CreatePropertyOnScope(NewFunction, Pin->PinName, Pin->PinType, Ret, CPF_BlueprintVisible|CPF_BlueprintReadOnly, Schema, MessageLog);
					if(Param)
					{
						Param->SetFlags(RF_Transient);
						Param->PropertyFlags |= CPF_Parm;
						if(Pin->PinType.bIsReference)
						{
							Param->PropertyFlags |= CPF_ReferenceParm | CPF_OutParm;
						}

						if(Pin->PinType.bIsConst || (bForceArrayStructRefsConst && (Pin->PinType.IsArray() || Pin->PinType.PinCategory == UEdGraphSchema_K2::PC_Struct) && Pin->PinType.bIsReference))
						{
							Param->PropertyFlags |= CPF_ConstParm;
						}

						if (FObjectProperty* ObjProp = CastField<FObjectProperty>(Param))
						{
							UClass* EffectiveClass = nullptr;
							if (ObjProp->PropertyClass != nullptr)
							{
								EffectiveClass = ObjProp->PropertyClass;
							}
							else if (FClassProperty* ClassProp = CastField<FClassProperty>(ObjProp))
							{
								EffectiveClass = ClassProp->MetaClass;
							}

							if ((EffectiveClass != nullptr) && (EffectiveClass->HasAnyClassFlags(CLASS_Const)))
							{
								Param->PropertyFlags |= CPF_ConstParm;
							}
						}
						else if (FArrayProperty* ArrayProp = CastField<FArrayProperty>(Param))
						{
							Param->PropertyFlags |= CPF_ReferenceParm;

							// ALWAYS pass array parameters as out params, so they're set up as passed by ref Param->PropertyFlags |= CPF_OutParm; } // Delegate properties have a direct reference to a UFunction that we may currently be generating, so we're going
						// to track them and fix them after all UFunctions have been generated. As you can tell we're tightly coupled // to the implementation of CreatePropertyOnScope else if( FDelegateProperty* DelegateProp = CastField<FDelegateProperty>(Param)) { OutSkeletonFixupData.Add( { Pin->PinType.PinSubCategoryMemberReference, DelegateProp } ); } else if( FMulticastDelegateProperty* MCDelegateProp = CastField<FMulticastDelegateProperty>(Param)) { OutSkeletonFixupData.Add( { Pin->PinType.PinSubCategoryMemberReference, MCDelegateProp } ); } PropertyListBuilder.AppendNoTerminate(*Param); } } } if(ReturnNodes.Num() > 0) { // Gather all input pins on these nodes, these are // the outputs of the function: TSet<FName> UsedPinNames; for(UK2Node_FunctionResult* Node : ReturnNodes) { for(UEdGraphPin* Pin : Node->Pins) { if(!Schema->IsExecPin(*Pin) && Pin->ParentPin == nullptr) { if(!UsedPinNames.Contains(Pin->PinName)) { UsedPinNames.Add(Pin->PinName); FProperty* Param = FKismetCompilerUtilities::CreatePropertyOnScope(NewFunction, Pin->PinName, Pin->PinType, Ret, CPF_None, Schema, MessageLog); if(Param) { Param->SetFlags(RF_Transient); // we only tag things as CPF_ReturnParm if the value is named ReturnValue.... this is *terrible* behavior: if(Param->GetFName() == UEdGraphSchema_K2::PN_ReturnValue) { Param->PropertyFlags |= CPF_ReturnParm; } Param->PropertyFlags |= CPF_Parm|CPF_OutParm; PropertyListBuilder.AppendNoTerminate(*Param); } } } } } } } // We're linking the skeleton function because TProperty::LinkInternal // will assign add TTypeFundamentals::GetComputedFlagsPropertyFlags() // to PropertyFlags. PropertyFlags must (mostly) match in order for // functions to be compatible: NewFunction->StaticLink(true); return NewFunction; };
3283 Объявляет — const auto AddFunctionForGraphs = [Schema, &MessageLog, ParentClass, Ret, BP, MakeFunction, &CompilerContext](const TCHAR* FunctionNamePostfix, const TArray<UEdGraph*>& Graphs, UField::FLinkedListBuilder& UFieldListBuilder, bool bIsStaticFunction, bool bAreDelegateGraphs) { for( const UEdGraph* Graph : Graphs ) { TArray<UK2Node_FunctionEntry*> EntryNodes; Graph->GetNodesOfClass(EntryNodes); if(EntryNodes.Num() > 0) { TArray<UK2Node_FunctionResult*> ReturnNodes; Graph->GetNodesOfClass(ReturnNodes); UK2Node_FunctionEntry* EntryNode = EntryNodes[0]; FName NewFunctionName = (EntryNode->CustomGeneratedFunctionName != NAME_None) ? EntryNode->CustomGeneratedFunctionName : Graph->GetFName(); UFunction* NewFunction = MakeFunction( FName(*(NewFunctionName.ToString() + FunctionNamePostfix)), UFieldListBuilder, (EFunctionFlags)(EntryNode->GetFunctionFlags() & ~FUNC_Native), ReturnNodes, EntryNode->Pins, bIsStaticFunction, false, nullptr ); if(NewFunction) { FField::FLinkedListBuilder PropertyListBuilder(&NewFunction->ChildProperties); PropertyListBuilder.MoveToEnd(); if(bAreDelegateGraphs) { NewFunction->FunctionFlags |= FUNC_Delegate; } // locals: for( const FBPVariableDescription& BPVD : EntryNode->LocalVariables ) { if(FProperty* LocalVariable = FKismetCompilerContext::CreateUserDefinedLocalVariableForFunction(BPVD, NewFunction, Ret, PropertyListBuilder, Schema, MessageLog) ) { LocalVariable->SetFlags(RF_Transient); } } // __WorldContext: if(bIsStaticFunction) { if( FindFProperty<FObjectProperty>(NewFunction, TEXT("__WorldContext")) == nullptr ) { FEdGraphPinType WorldContextPinType(UEdGraphSchema_K2::PC_Object, NAME_None, UObject::StaticClass(), EPinContainerType::None, false, FEdGraphTerminalType()); FProperty* Param = FKismetCompilerUtilities::CreatePropertyOnScope(NewFunction, TEXT("__WorldContext"), WorldContextPinType, Ret, CPF_None, Schema, MessageLog); if(Param) { Param->SetFlags(RF_Transient); Param->PropertyFlags |= CPF_Parm; PropertyListBuilder.AppendNoTerminate(*Param); } } // set the metdata: NewFunction->SetMetaData(FBlueprintMetadata::MD_WorldContext, TEXT("__WorldContext")); } CompilerContext.SetCalculatedMetaDataAndFlags(NewFunction, EntryNode, Schema); if (EntryNode->MetaData.HasMetaData(FBlueprintMetadata::MD_FieldNotify) && Ret->ImplementsInterface(UNotifyFieldValueChanged::StaticClass())) { ensure(!Ret->FieldNotifies.Contains(FFieldNotificationId(NewFunction->GetFName()))); Ret->FieldNotifies.Add(FFieldNotificationId(NewFunction->GetFName())); } } if (BP->bIsRegeneratingOnLoad) { // Ensure that the function's variable cache is up-to-date after property creation. Note that
					// this may incur a load if the variable's default value (a string) refers to an external asset; // that won't result in a package import until after the BP is compiled, and sometimes users will
					// save the Blueprint after having set the variable's default value without also recompiling it. // In that case we want to ensure these assets are loaded as part of regenerating classes on load. EntryNode->RefreshFunctionVariableCache(); } } } };
3368 Объявляет — auto RetChildrenScope = MutableView(Ret->Children);
3369 Объявляет — UField::FLinkedListBuilder UFieldListBuilder(ToRawPtr(RetChildrenScope));
3372 Объявляет — const auto MakeEventFunction = [&UFieldListBuilder, MakeFunction, Schema]( FName InName, EFunctionFlags ExtraFnFlags, const TArray<UEdGraphPin*>& InputPins, const TArray< TSharedPtr<FUserPinInfo> >& UserPins, UFunction* InSourceFN, bool bInCallInEditor, bool bIsDeprecated, const FString& DeprecationMessage, FKismetUserDeclaredFunctionMetadata* UserDefinedMetaData = nullptr) { UFunction* NewFunction = MakeFunction( InName, UFieldListBuilder, ExtraFnFlags|FUNC_BlueprintCallable|FUNC_BlueprintEvent, TArray<UK2Node_FunctionResult*>(), InputPins, false, true, InSourceFN ); if(NewFunction) { FKismetCompilerContext::SetDefaultInputValueMetaData(NewFunction, UserPins); if (bIsDeprecated) { NewFunction->SetMetaData(FBlueprintMetadata::MD_DeprecatedFunction, TEXT("true")); if (!DeprecationMessage.IsEmpty()) { NewFunction->SetMetaData(FBlueprintMetadata::MD_DeprecationMessage, *DeprecationMessage); } } if(bInCallInEditor) { NewFunction->SetMetaData(FBlueprintMetadata::MD_CallInEditor, TEXT( "true" )); } if (UserDefinedMetaData) { NewFunction->SetMetaData(FBlueprintMetadata::MD_FunctionKeywords, *(UserDefinedMetaData->Keywords).ToString()); } NewFunction->Bind(); NewFunction->StaticLink(true); } };
3413 Объявляет — const auto CreateDelegateProxyFunctions = [Ret, &CompilerContext](UField::FLinkedListBuilder& UFieldListBuilder) { for (const auto& DelegateInfo : CompilerContext.ConvertibleDelegates) { check(DelegateInfo.Key); const UFunction* DelegateSignature = DelegateInfo.Key->GetDelegateSignature(); // The original signature function is actually a UDelegateFunction type. // When we create our own function from the original, we need to ensure that it's a standard UFunction. UObject* NewObject = StaticDuplicateObject(DelegateSignature, Ret, DelegateInfo.Value.ProxyFunctionName, RF_AllFlags, UFunction::StaticClass()); UFunction* NewFunction = CastChecked<UFunction>(NewObject); NewFunction->FunctionFlags &= ~(FUNC_Delegate | FUNC_MulticastDelegate); UFieldListBuilder.AppendNoTerminate(*NewFunction); } };
3434 Вызывает Ret->SetSuperStruct(ParentClass)
3436 Обновляет Ret->ClassFlags операцией |= с (ParentClass->ClassFlags & CLASS_Inherit)
3437 Обновляет Ret->ClassCastFlags операцией |= с ParentClass->ClassCastFlags
3439 Если (FBlueprintEditorUtils::IsInterfaceBlueprint(BP))
3441   Обновляет Ret->ClassFlags операцией |= с CLASS_Interface
3445 Вызывает AddFunctionForGraphs(HEADER_GENERATED_DELEGATE_SIGNATURE_SUFFIX, BP->DelegateSignatureGraphs, UFieldListBuilder, false, true)
3449 Объявляет — TArray<UEdGraph*> AllEventGraphs;
3451 Перебор — for (UEdGraph* UberGraph : BP->UbergraphPages)
3453   Вызывает AllEventGraphs.Add(UberGraph)
3454   Вызывает UberGraph->GetAllChildrenGraphs(AllEventGraphs)
3457 Перебор — for( const UEdGraph* Graph : AllEventGraphs )
3459   Объявляет — TArray<UK2Node_Event*> EventNodes;
3460   Вызывает Graph->GetNodesOfClass(EventNodes)
3461   Перебор — for( UK2Node_Event* Event : EventNodes )
3463     Объявляет — FString DeprecationMessage;
3464     Объявляет — bool bIsDeprecated = false;
3465     Объявляет — bool bCallInEditor = false;
3466     Объявляет — FKismetUserDeclaredFunctionMetadata* UserMetaData = nullptr;
3467     Если (UK2Node_CustomEvent* CustomEvent = Cast<UK2Node_CustomEvent>(Event))
3469       Записывает в bCallInEditor значение CustomEvent->bCallInEditor
3470       Записывает в bIsDeprecated значение CustomEvent->bIsDeprecated
3471       Если (bIsDeprecated)
3473         Записывает в DeprecationMessage значение CustomEvent->DeprecationMessage
3475       Записывает в UserMetaData значение &(CustomEvent->GetUserDefinedMetaData())
3477     Вызывает MakeEventFunction( CompilerContext.GetEventStubFunctionName(Event), (EFunctionFlags)Event->FunctionFlags, Event->Pins, Event->UserDefinedPins, Event->FindEventSignatureFunction(), bCallInEditor, bIsDeprecated, DeprecationMessage, UserMetaData )
3491 Перебор — for (UTimelineTemplate* Timeline : BP->Timelines)
3493   Если (Timeline)
3496     Если (Timeline->HasAllFlags(RF_NeedPostLoad) && Timeline->GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::StoreTimelineNamesInTemplate)
3498       Вызывает FUpdateTimelineCachedNames::Execute(Timeline)
3501     Перебор — for (const FTTEventTrack& EventTrack : Timeline->EventTracks)
3503       Вызывает MakeEventFunction(EventTrack.GetFunctionName(), EFunctionFlags::FUNC_None, TArray<UEdGraphPin*>(), TArray< TSharedPtr<FUserPinInfo> >(), nullptr, false, false, FString())
3506     Вызывает MakeEventFunction(Timeline->GetUpdateFunctionName(), EFunctionFlags::FUNC_None, TArray<UEdGraphPin*>(), TArray< TSharedPtr<FUserPinInfo> >(), nullptr, false, false, FString())
3507     Вызывает MakeEventFunction(Timeline->GetFinishedFunctionName(), EFunctionFlags::FUNC_None, TArray<UEdGraphPin*>(), TArray< TSharedPtr<FUserPinInfo> >(), nullptr, false, false, FString())
3512 Записывает в CompilerContext.NewClass значение Ret
3513 Вызывает CompilerContext.RegisterClassDelegateProxiesFromBlueprint()
3514 Записывает в CompilerContext.NewClass значение OriginalNewClass
3518 Записывает в CompilerContext.NewClass значение Ret
3519 Объявляет — TGuardValue<bool> GuardAssignDelegateSignatureFunction( CompilerContext.bAssignDelegateSignatureFunction, true);
3520 Вызывает CompilerContext.CreateClassVariablesFromBlueprint()
3521 Записывает в CompilerContext.NewClass значение OriginalNewClass
3525 Вызывает UFieldListBuilder.Restart()
3526 Вызывает UFieldListBuilder.MoveToEnd()
3528 Вызывает CreateDelegateProxyFunctions(UFieldListBuilder)
3530 Вызывает AddFunctionForGraphs(TEXT(""), BP->FunctionGraphs, UFieldListBuilder, BPTYPE_FunctionLibrary == BP->BlueprintType, false)
3531 Вызывает AddFunctionForGraphs(TEXT(""), CompilerContext.GeneratedFunctionGraphs, UFieldListBuilder, BPTYPE_FunctionLibrary == BP->BlueprintType, false)
3535 Перебор — for(const FBPInterfaceDescription& BPID : BP->ImplementedInterfaces)
3537   Объявляет — UClass* InterfaceClass = BPID.Interface;
3540   Если (InterfaceClass)
3542     Если (UBlueprint* Owner = Cast<UBlueprint>(InterfaceClass->ClassGeneratedBy))
3544       Если ( ensure(Owner->SkeletonGeneratedClass) )
3546         Записывает в InterfaceClass значение Owner->SkeletonGeneratedClass
3550     Вызывает AddFunctionForGraphs(TEXT(""), BPID.Graphs, UFieldListBuilder, BPTYPE_FunctionLibrary == BP->BlueprintType, false)
3552     Цикл — for (TFieldIterator<UFunction> FunctionIt(InterfaceClass, EFieldIteratorFlags::ExcludeSuper); FunctionIt; ++FunctionIt)
3554       Объявляет — UFunction* Fn = *FunctionIt;
3557       Вызывает MakeFunction( Fn->GetFName(), UFieldListBuilder, Fn->FunctionFlags & ~FUNC_Native, TArray<UK2Node_FunctionResult*>(), TArray<UEdGraphPin*>(), false, false, nullptr )
3572 Если (CompilerContext.UsePersistentUberGraphFrame() && AllEventGraphs.Num() != 0)
3575   Объявляет — FEdGraphPinType Type(TEXT("struct"), NAME_None, FPointerToUberGraphFrame::StaticStruct(), EPinContainerType::None, false, FEdGraphTerminalType());
3576   Записывает в CompilerContext.NewClass значение Ret
3577   Объявляет — FProperty* Property = CompilerContext.CreateVariable(UBlueprintGeneratedClass::GetUberGraphFrameName(), Type);
3578   Записывает в CompilerContext.NewClass значение OriginalNewClass
3579   Вызывает Property->SetPropertyFlags(CPF_DuplicateTransient | CPF_Transient)
3582 Записывает в CompilerContext.NewClass значение Ret
3583 Записывает в CompilerContext.bAssignDelegateSignatureFunction значение true
3584 Вызывает CompilerContext.FinishCompilingClass(Ret)
3585 Записывает в CompilerContext.bAssignDelegateSignatureFunction значение false
3586 Записывает в CompilerContext.NewClass значение OriginalNewClass
3588 Вызывает Ret->GetDefaultObject()->SetFlags(RF_Transient)
3590 Возвращает Ret
```

<a id="sym-739125"></a>

## FRigVMBlueprintCompilationManagerImpl::FastGenerateSkeletonClass::__anon3f0046391402

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 3100 · function

```
UFunction * FRigVMBlueprintCompilationManagerImpl::FastGenerateSkeletonClass::__anon3f0046391402( FName FunctionNameFName, UField::FLinkedListBuilder& UFieldListBuilder, EFunctionFlags InFunctionFlags, const TArray<UK2Node_FunctionResult*>& ReturnNodes, const TArray<UEdGraphPin*>& InputPins, bool bIsStaticFunction, bool bForceArrayStructRefsConst, UFunction* SignatureOverride)
```

Лямбда AST · строки 3100–3279

```
3091 Захват лямбды — [Ret, ParentClass, Schema, BP, &MessageLog, &OutSkeletonFixupData]
3101 Если (!ensure(FunctionNameFName != FName()) || FindObjectFast<UField>(Ret, FunctionNameFName))
3104   Возвращает nullptr
3107 Объявляет — UFunction* NewFunction = NewObject<UFunction>(Ret, FunctionNameFName, RF_Public|RF_Transient);
3109 Вызывает Ret->AddFunctionToFunctionMap(NewFunction, NewFunction->GetFName())
3111 Вызывает UFieldListBuilder.AppendNoTerminate(*NewFunction)
3113 Если (bIsStaticFunction)
3115   Обновляет NewFunction->FunctionFlags операцией |= с FUNC_Static
3118 Объявляет — UFunction* ParentFn = ParentClass->FindFunctionByName(NewFunction->GetFName());
3122 Вызывает NewFunction->SetSuperStruct(ParentFn)
3124 Если (ParentFn == nullptr)
3127   Перебор — for(const FBPInterfaceDescription& BPID : BP->ImplementedInterfaces)
3130     Объявляет — UClass* InterfaceClass = BPID.Interface;
3133     Если (InterfaceClass)
3135       Если (UBlueprint* Owner = Cast<UBlueprint>(InterfaceClass->ClassGeneratedBy))
3137         Если ( ensure(Owner->SkeletonGeneratedClass) )
3139           Записывает в InterfaceClass значение Owner->SkeletonGeneratedClass
3143       Если (UFunction* ParentInterfaceFn = InterfaceClass->FindFunctionByName(NewFunction->GetFName()))
3145         Записывает в ParentFn значение ParentInterfaceFn
3146         Выходит из ближайшего цикла или switch — break;
3152 Объявляет — FField::FLinkedListBuilder PropertyListBuilder(&NewFunction->ChildProperties);
3155 Если (ParentFn || SignatureOverride)
3157   Объявляет — UFunction* SignatureFn = ParentFn ? ParentFn : SignatureOverride;
3158   Обновляет NewFunction->FunctionFlags операцией |= с (SignatureFn->FunctionFlags & (FUNC_FuncInherit | FUNC_Public | FUNC_Protected | FUNC_Private | FUNC_BlueprintPure))
3159   Цикл — for (TFieldIterator<FProperty> PropIt(SignatureFn); PropIt && (PropIt->PropertyFlags & CPF_Parm); ++PropIt)
3161     Объявляет — FProperty* ClonedParam = CastField<FProperty>(FField::Duplicate(*PropIt, NewFunction, PropIt->GetFName(), RF_AllFlags, EInternalObjectFlags_AllFlags & ~(EInternalObjectFlags::Native)));
3162     Вызывает check(ClonedParam)
3163     Обновляет ClonedParam->PropertyFlags операцией |= с CPF_BlueprintVisible|CPF_BlueprintReadOnly
3164     Записывает в ClonedParam->Next значение nullptr
3165     Вызывает PropertyListBuilder.AppendNoTerminate(*ClonedParam)
3167   Вызывает FMetaData::CopyMetadata(SignatureFn, NewFunction)
3169 Иначе
3171   Обновляет NewFunction->FunctionFlags операцией |= с InFunctionFlags
3172   Перебор — for(UEdGraphPin* Pin : InputPins)
3174     Если (Pin->Direction == EEdGraphPinDirection::EGPD_Output && !Schema->IsExecPin(*Pin) && Pin->ParentPin == nullptr && Pin->GetFName() != UK2Node_Event::DelegateOutputName)
3177       Объявляет — FProperty* Param = FKismetCompilerUtilities::CreatePropertyOnScope(NewFunction, Pin->PinName, Pin->PinType, Ret, CPF_BlueprintVisible|CPF_BlueprintReadOnly, Schema, MessageLog);
3178       Если (Param)
3180         Вызывает Param->SetFlags(RF_Transient)
3181         Обновляет Param->PropertyFlags операцией |= с CPF_Parm
3182         Если (Pin->PinType.bIsReference)
3184           Обновляет Param->PropertyFlags операцией |= с CPF_ReferenceParm | CPF_OutParm
3187         Если (Pin->PinType.bIsConst || (bForceArrayStructRefsConst && (Pin->PinType.IsArray() || Pin->PinType.PinCategory == UEdGraphSchema_K2::PC_Struct) && Pin->PinType.bIsReference))
3189           Обновляет Param->PropertyFlags операцией |= с CPF_ConstParm
3192         Если (FObjectProperty* ObjProp = CastField<FObjectProperty>(Param))
3194           Объявляет — UClass* EffectiveClass = nullptr;
3195           Если (ObjProp->PropertyClass != nullptr)
3197             Записывает в EffectiveClass значение ObjProp->PropertyClass
3199           Иначе
3199             Если (FClassProperty* ClassProp = CastField<FClassProperty>(ObjProp))
3201               Записывает в EffectiveClass значение ClassProp->MetaClass
3204           Если ((EffectiveClass != nullptr) && (EffectiveClass->HasAnyClassFlags(CLASS_Const)))
3206             Обновляет Param->PropertyFlags операцией |= с CPF_ConstParm
3209         Иначе
3209           Если (FArrayProperty* ArrayProp = CastField<FArrayProperty>(Param))
3211             Обновляет Param->PropertyFlags операцией |= с CPF_ReferenceParm
3214             Обновляет Param->PropertyFlags операцией |= с CPF_OutParm
3219           Иначе
3219             Если ( FDelegateProperty* DelegateProp = CastField<FDelegateProperty>(Param))
3221               Вызывает OutSkeletonFixupData.Add( { Pin->PinType.PinSubCategoryMemberReference, DelegateProp } )
3226             Иначе
3226               Если ( FMulticastDelegateProperty* MCDelegateProp = CastField<FMulticastDelegateProperty>(Param))
3228                 Вызывает OutSkeletonFixupData.Add( { Pin->PinType.PinSubCategoryMemberReference, MCDelegateProp } )
3234         Вызывает PropertyListBuilder.AppendNoTerminate(*Param)
3239   Если (ReturnNodes.Num() > 0)
3243     Объявляет — TSet<FName> UsedPinNames;
3244     Перебор — for(UK2Node_FunctionResult* Node : ReturnNodes)
3246       Перебор — for(UEdGraphPin* Pin : Node->Pins)
3248         Если (!Schema->IsExecPin(*Pin) && Pin->ParentPin == nullptr)
3250           Если (!UsedPinNames.Contains(Pin->PinName))
3252             Вызывает UsedPinNames.Add(Pin->PinName)
3254             Объявляет — FProperty* Param = FKismetCompilerUtilities::CreatePropertyOnScope(NewFunction, Pin->PinName, Pin->PinType, Ret, CPF_None, Schema, MessageLog);
3255             Если (Param)
3257               Вызывает Param->SetFlags(RF_Transient)
3259               Если (Param->GetFName() == UEdGraphSchema_K2::PN_ReturnValue)
3261                 Обновляет Param->PropertyFlags операцией |= с CPF_ReturnParm
3263               Обновляет Param->PropertyFlags операцией |= с CPF_Parm|CPF_OutParm
3264               Вызывает PropertyListBuilder.AppendNoTerminate(*Param)
3277 Вызывает NewFunction->StaticLink(true)
3278 Возвращает NewFunction
```

<a id="sym-739126"></a>

## FRigVMBlueprintCompilationManagerImpl::FastGenerateSkeletonClass::__anon3f0046391502

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 3284 · function

```
FRigVMBlueprintCompilationManagerImpl::FastGenerateSkeletonClass::__anon3f0046391502(const TCHAR* FunctionNamePostfix, const TArray<UEdGraph*>& Graphs, UField::FLinkedListBuilder& UFieldListBuilder, bool bIsStaticFunction, bool bAreDelegateGraphs)
```

Лямбда AST · строки 3284–3365

```
3283 Захват лямбды — [Schema, &MessageLog, ParentClass, Ret, BP, MakeFunction, &CompilerContext]
3285 Перебор — for( const UEdGraph* Graph : Graphs )
3287   Объявляет — TArray<UK2Node_FunctionEntry*> EntryNodes;
3288   Вызывает Graph->GetNodesOfClass(EntryNodes)
3289   Если (EntryNodes.Num() > 0)
3291     Объявляет — TArray<UK2Node_FunctionResult*> ReturnNodes;
3292     Вызывает Graph->GetNodesOfClass(ReturnNodes)
3293     Объявляет — UK2Node_FunctionEntry* EntryNode = EntryNodes[0];
3294     Объявляет — FName NewFunctionName = (EntryNode->CustomGeneratedFunctionName != NAME_None) ? EntryNode->CustomGeneratedFunctionName : Graph->GetFName();
3296     Объявляет — UFunction* NewFunction = MakeFunction( FName(*(NewFunctionName.ToString() + FunctionNamePostfix)), UFieldListBuilder, (EFunctionFlags)(EntryNode->GetFunctionFlags() & ~FUNC_Native), ReturnNodes, EntryNode->Pins, bIsStaticFunction, false, nullptr );
3307     Если (NewFunction)
3309       Объявляет — FField::FLinkedListBuilder PropertyListBuilder(&NewFunction->ChildProperties);
3310       Вызывает PropertyListBuilder.MoveToEnd()
3312       Если (bAreDelegateGraphs)
3314         Обновляет NewFunction->FunctionFlags операцией |= с FUNC_Delegate
3318       Перебор — for( const FBPVariableDescription& BPVD : EntryNode->LocalVariables )
3320         Если (FProperty* LocalVariable = FKismetCompilerContext::CreateUserDefinedLocalVariableForFunction(BPVD, NewFunction, Ret, PropertyListBuilder, Schema, MessageLog) )
3322           Вызывает LocalVariable->SetFlags(RF_Transient)
3327       Если (bIsStaticFunction)
3329         Если ( FindFProperty<FObjectProperty>(NewFunction, TEXT("__WorldContext")) == nullptr )
3331           Объявляет — FEdGraphPinType WorldContextPinType(UEdGraphSchema_K2::PC_Object, NAME_None, UObject::StaticClass(), EPinContainerType::None, false, FEdGraphTerminalType());
3332           Объявляет — FProperty* Param = FKismetCompilerUtilities::CreatePropertyOnScope(NewFunction, TEXT("__WorldContext"), WorldContextPinType, Ret, CPF_None, Schema, MessageLog);
3333           Если (Param)
3335             Вызывает Param->SetFlags(RF_Transient)
3336             Обновляет Param->PropertyFlags операцией |= с CPF_Parm
3337             Вызывает PropertyListBuilder.AppendNoTerminate(*Param)
3342         Вызывает NewFunction->SetMetaData(FBlueprintMetadata::MD_WorldContext, TEXT("__WorldContext"))
3345       Вызывает CompilerContext.SetCalculatedMetaDataAndFlags(NewFunction, EntryNode, Schema)
3347       Если (EntryNode->MetaData.HasMetaData(FBlueprintMetadata::MD_FieldNotify) && Ret->ImplementsInterface(UNotifyFieldValueChanged::StaticClass()))
3349         Вызывает ensure(!Ret->FieldNotifies.Contains(FFieldNotificationId(NewFunction->GetFName())))
3350         Вызывает Ret->FieldNotifies.Add(FFieldNotificationId(NewFunction->GetFName()))
3354     Если (BP->bIsRegeneratingOnLoad)
3361       Вызывает EntryNode->RefreshFunctionVariableCache()
```

<a id="sym-739127"></a>

## FRigVMBlueprintCompilationManagerImpl::FastGenerateSkeletonClass::__anon3f0046391602

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 3373 · function

```
FRigVMBlueprintCompilationManagerImpl::FastGenerateSkeletonClass::__anon3f0046391602( FName InName, EFunctionFlags ExtraFnFlags, const TArray<UEdGraphPin*>& InputPins, const TArray< TSharedPtr<FUserPinInfo> >& UserPins, UFunction* InSourceFN, bool bInCallInEditor, bool bIsDeprecated, const FString& DeprecationMessage, FKismetUserDeclaredFunctionMetadata* UserDefinedMetaData = nullptr)
```

Лямбда AST · строки 3373–3411

```
3372 Захват лямбды — [&UFieldListBuilder, MakeFunction, Schema]
3374 Объявляет — UFunction* NewFunction = MakeFunction( InName, UFieldListBuilder, ExtraFnFlags|FUNC_BlueprintCallable|FUNC_BlueprintEvent, TArray<UK2Node_FunctionResult*>(), InputPins, false, true, InSourceFN );
3385 Если (NewFunction)
3387   Вызывает FKismetCompilerContext::SetDefaultInputValueMetaData(NewFunction, UserPins)
3389   Если (bIsDeprecated)
3391     Вызывает NewFunction->SetMetaData(FBlueprintMetadata::MD_DeprecatedFunction, TEXT("true"))
3392     Если (!DeprecationMessage.IsEmpty())
3394       Вызывает NewFunction->SetMetaData(FBlueprintMetadata::MD_DeprecationMessage, *DeprecationMessage)
3398   Если (bInCallInEditor)
3400     Вызывает NewFunction->SetMetaData(FBlueprintMetadata::MD_CallInEditor, TEXT( "true" ))
3403   Если (UserDefinedMetaData)
3405     Вызывает NewFunction->SetMetaData(FBlueprintMetadata::MD_FunctionKeywords, *(UserDefinedMetaData->Keywords).ToString())
3408   Вызывает NewFunction->Bind()
3409   Вызывает NewFunction->StaticLink(true)
```

<a id="sym-739128"></a>

## FRigVMBlueprintCompilationManagerImpl::FastGenerateSkeletonClass::__anon3f0046391702

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 3414 · function

```
FRigVMBlueprintCompilationManagerImpl::FastGenerateSkeletonClass::__anon3f0046391702(UField::FLinkedListBuilder& UFieldListBuilder)
```

Лямбда AST · строки 3414–3432

```
3413 Захват лямбды — [Ret, &CompilerContext]
3415 Перебор — for (const auto& DelegateInfo : CompilerContext.ConvertibleDelegates)
3417   Вызывает check(DelegateInfo.Key)
3419   Объявляет — const UFunction* DelegateSignature = DelegateInfo.Key->GetDelegateSignature();
3424   Объявляет — UObject* NewObject = StaticDuplicateObject(DelegateSignature, Ret, DelegateInfo.Value.ProxyFunctionName, RF_AllFlags, UFunction::StaticClass());
3426   Объявляет — UFunction* NewFunction = CastChecked<UFunction>(NewObject);
3428   Обновляет NewFunction->FunctionFlags операцией &= с ~(FUNC_Delegate | FUNC_MulticastDelegate)
3430   Вызывает UFieldListBuilder.AppendNoTerminate(*NewFunction)
```

<a id="sym-739129"></a>

## FRigVMBlueprintCompilationManagerImpl::IsQueuedForCompilation

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 3593 · function

```
bool FRigVMBlueprintCompilationManagerImpl::IsQueuedForCompilation(UBlueprint * BP)
```

AST · строки 3593–3596

```
3595 Возвращает BP->bQueuedForCompilation
```

<a id="sym-739130"></a>

## FRigVMBlueprintCompilationManagerImpl::ConformToParentAndInterfaces

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 3598 · function

```
void FRigVMBlueprintCompilationManagerImpl::ConformToParentAndInterfaces(UBlueprint * BP)
```

AST · строки 3598–3616

```
3602 Объявляет — TGuardValue<bool> LockDependenciesUpToDate(BP->bCachedDependenciesUpToDate, BP->bCachedDependenciesUpToDate);
3605 Вызывает FBlueprintEditorUtils::ConformCallsToParentFunctions(BP)
3608 Вызывает FBlueprintEditorUtils::ConformImplementedEvents(BP)
3611 Вызывает FBlueprintEditorUtils::ConformImplementedInterfaces(BP)
3615 Вызывает FBlueprintEditorUtils::ConformDelegateSignatureGraphs(BP)
```

<a id="sym-739131"></a>

## FRigVMBlueprintCompilationManagerImpl::RelinkSkeleton

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 3618 · function

```
void FRigVMBlueprintCompilationManagerImpl::RelinkSkeleton(UClass * SkeletonToRelink)
```

AST · строки 3618–3642

```
3621 Вызывает ensure(SkeletonToRelink->GetDefaultObject(false) == nullptr)
3622 Вызывает ensure(!SkeletonToRelink->GetSuperClass()->HasAnyClassFlags(CLASS_NewerVersionExists))
3624 Записывает в SkeletonToRelink->ClassConstructor значение nullptr
3625 Записывает в SkeletonToRelink->ClassVTableHelperCtorCaller значение nullptr
3626 Вызывает SkeletonToRelink->CppClassStaticFunctions.Reset()
3627 Вызывает SkeletonToRelink->Bind()
3628 Вызывает SkeletonToRelink->ClearFunctionMapsCaches()
3629 Вызывает SkeletonToRelink->StaticLink(true)
3630 Вызывает SkeletonToRelink->GetDefaultObject()->SetFlags(RF_Transient)
3635 Цикл — for (TFieldIterator<UFunction> FuncIter(SkeletonToRelink, EFieldIteratorFlags::ExcludeSuper); FuncIter; ++FuncIter)
3637   Если (UFunction* SuperFunction = SkeletonToRelink->GetSuperClass()->FindFunctionByName(FuncIter->GetFName()))
3639     Вызывает FuncIter->SetSuperStruct(SuperFunction)
```

<a id="sym-739132"></a>

## FRigVMBlueprintCompilationManagerImpl::GatherOutOfDateDependenciesRecursive

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 3644 · function

```
void FRigVMBlueprintCompilationManagerImpl::GatherOutOfDateDependenciesRecursive(TObjectPtr<UBlueprint> Gather,TSet<TObjectPtr<UBlueprint>> & OutOfDateDeps)
```

AST · строки 3644–3663

```
3646 Вызывает FBlueprintEditorUtils::EnsureCachedDependenciesUpToDate(Gather)
3649 Перебор — for (TWeakObjectPtr<UBlueprint> BPWeak : Gather->CachedDependencies)
3651   Если (UBlueprint* BP = BPWeak.Get())
3653     Если (BP->Status == BS_Dirty && BP->bQueuedForCompilation == false)
3655       Если (!OutOfDateDeps.Contains(BP))
3657         Вызывает OutOfDateDeps.Add(BP)
3658         Вызывает GatherOutOfDateDependenciesRecursive(BP, OutOfDateDeps)
```

<a id="sym-739133"></a>

## FRigVMBlueprintCompilationManagerImpl::QueueOutOfDateDependencies

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 3665 · function

```
void FRigVMBlueprintCompilationManagerImpl::QueueOutOfDateDependencies(const TArray<FRigVMBPCompileRequest> & QueuedRequests,TArray<UBlueprint * > & OutBlueprintsToRecompile,TArray<FCompilerData> & CurrentlyCompilingBPs)
```

AST · строки 3665–3753

```
3667 Объявляет — TArray<TObjectPtr<UBlueprint>> RootCompilationRequests;
3672 Вызывает Algo::TransformIf(QueuedRequests, RootCompilationRequests, [](const FRigVMBPCompileRequest& CompileRequest) -> bool { return CompileRequest.BPToCompile->GeneratedClass != nullptr && CompileRequest.BPToCompile->GeneratedClass->GetDefaultObject(false) != nullptr && (CompileRequest.CompileOptions & EBlueprintCompileOptions::RegenerateSkeletonOnly) == EBlueprintCompileOptions::None; }, [](const FRigVMBPCompileRequest& CompileRequest) { return CompileRequest.BPToCompile; } )
3690 Объявляет — TArray<TObjectPtr<UBlueprint>> FullCompilationRequests;
3691 Вызывает FullCompilationRequests.Reserve(RootCompilationRequests.Num())
3692 Перебор — for(TObjectPtr<UBlueprint> BP : RootCompilationRequests)
3694   Вызывает FullCompilationRequests.Add(BP)
3696   Если (!BP->bHasBeenRegenerated && BP->GetLinker())
3699     Записывает в BP->bCachedDependenciesUpToDate значение false
3702   Объявляет — const bool bWasDependencyCacheOutOfDate = !BP->bCachedDependenciesUpToDate;
3704   Если (BP->BlueprintType == BPTYPE_MacroLibrary)
3706     Объявляет — TArray<UBlueprint*> DependentBlueprints;
3707     Вызывает FBlueprintEditorUtils::GetDependentBlueprints(BP, DependentBlueprints)
3708     Перебор — for(UBlueprint* DependentBlueprint : DependentBlueprints)
3711       Обновляет DependentBlueprint->bCachedDependenciesUpToDate операцией &= с !bWasDependencyCacheOutOfDate
3712       Вызывает FullCompilationRequests.Add(DependentBlueprint)
3719 Объявляет — TSet<TObjectPtr<UBlueprint>> DependenciesToRecompile;
3720 Перебор — for(TObjectPtr<UBlueprint> BP : FullCompilationRequests)
3722   Если (!BP->bQueuedForCompilation)
3724     Если (!DependenciesToRecompile.Contains(BP))
3726       Вызывает DependenciesToRecompile.Add(BP)
3727       Вызывает GatherOutOfDateDependenciesRecursive(BP, DependenciesToRecompile)
3730   Иначе
3734     Вызывает GatherOutOfDateDependenciesRecursive(BP, DependenciesToRecompile)
3738 Перебор — for(TObjectPtr<UBlueprint> BP : DependenciesToRecompile)
3740   Вызывает ensure(!BP->bQueuedForCompilation)
3741   Записывает в BP->bQueuedForCompilation значение true
3742   Вызывает CurrentlyCompilingBPs.Emplace( FCompilerData( BP, ECompilationManagerJobType::Normal, nullptr, EBlueprintCompileOptions::None, false // full compile ) )
3751   Вызывает OutBlueprintsToRecompile.Add(BP)
```

<a id="sym-739134"></a>

## FRigVMBlueprintCompilationManagerImpl::QueueOutOfDateDependencies::__anon3f0046391802

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 3674 · function

```
bool FRigVMBlueprintCompilationManagerImpl::QueueOutOfDateDependencies::__anon3f0046391802(const FRigVMBPCompileRequest& CompileRequest)
```

Лямбда AST · строки 3674–3680

```
3673 Захват лямбды — []
3675 Возвращает CompileRequest.BPToCompile->GeneratedClass != nullptr && CompileRequest.BPToCompile->GeneratedClass->GetDefaultObject(false) != nullptr && (CompileRequest.CompileOptions & EBlueprintCompileOptions::RegenerateSkeletonOnly) == EBlueprintCompileOptions::None
```

<a id="sym-739135"></a>

## FRigVMBlueprintCompilationManagerImpl::QueueOutOfDateDependencies::__anon3f0046391902

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 3682 · function

```
FRigVMBlueprintCompilationManagerImpl::QueueOutOfDateDependencies::__anon3f0046391902(const FRigVMBPCompileRequest& CompileRequest)
```

Лямбда AST · строки 3682–3684

```
3681 Захват лямбды — []
3683 Возвращает CompileRequest.BPToCompile
```

<a id="sym-739136"></a>

## FRigVMBlueprintCompilationManagerImpl::FFixupBytecodeReferences::FFixupBytecodeReferences

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 3756 · function

```
FRigVMBlueprintCompilationManagerImpl::FFixupBytecodeReferences::FFixupBytecodeReferences(UObject * InObject)
```

Границы Ctags · строки 3756–3793

```
3758 Записывает в ArIsObjectReferenceCollector значение true
3760 Вызывает InObject->Serialize(*this)
3761 Объявляет — class FArchiveProxyCollector : public FReferenceCollector { /** Archive we are a proxy for */ FArchive& Archive; public: FArchiveProxyCollector(FArchive& InArchive) : Archive(InArchive) { } virtual void HandleObjectReference(UObject*& Object, const UObject* ReferencingObject, const FProperty* ReferencingProperty) override { Archive << Object; } virtual void HandleObjectReferences(UObject** InObjects, const int32 ObjectNum, const UObject* InReferencingObject, const FProperty* InReferencingProperty) override { for (int32 ObjectIndex = 0; ObjectIndex < ObjectNum; ++ObjectIndex) { UObject*& Object = InObjects[ObjectIndex]; Archive << Object; } } virtual bool IsIgnoringArchetypeRef() const override { return false; } virtual bool IsIgnoringTransient() const override { return false; } } ArchiveProxyCollector(*this);
3792 Вызывает InObject->GetClass()->CallAddReferencedObjects(InObject, ArchiveProxyCollector)
```

<a id="sym-739137"></a>

## FRigVMBlueprintCompilationManagerImpl::FFixupBytecodeReferences::FFixupBytecodeReferences::FArchiveProxyCollector::FArchiveProxyCollector

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 3766 · function

```
FRigVMBlueprintCompilationManagerImpl::FFixupBytecodeReferences::FFixupBytecodeReferences::FArchiveProxyCollector::FArchiveProxyCollector(FArchive & InArchive)
```

AST · строки 3766–3769

```
3767 Инициализирует — : Archive(InArchive)
3768 Пустое тело функции.
```

<a id="sym-739138"></a>

## FRigVMBlueprintCompilationManagerImpl::FFixupBytecodeReferences::FFixupBytecodeReferences::FArchiveProxyCollector::HandleObjectReference

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 3770 · function

```
void FRigVMBlueprintCompilationManagerImpl::FFixupBytecodeReferences::FFixupBytecodeReferences::FArchiveProxyCollector::HandleObjectReference(UObject * & Object,const UObject * ReferencingObject,const FProperty * ReferencingProperty)
```

AST · строки 3770–3773

```
3772 Операция — Archive << Object
```

<a id="sym-739139"></a>

## FRigVMBlueprintCompilationManagerImpl::FFixupBytecodeReferences::FFixupBytecodeReferences::FArchiveProxyCollector::HandleObjectReferences

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 3774 · function

```
void FRigVMBlueprintCompilationManagerImpl::FFixupBytecodeReferences::FFixupBytecodeReferences::FArchiveProxyCollector::HandleObjectReferences(UObject ** InObjects,const int32 ObjectNum,const UObject * InReferencingObject,const FProperty * InReferencingProperty)
```

AST · строки 3774–3781

```
3776 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < ObjectNum; ++ObjectIndex)
3778   Объявляет — UObject*& Object = InObjects[ObjectIndex];
3779   Операция — Archive << Object
```

<a id="sym-739140"></a>

## FRigVMBlueprintCompilationManagerImpl::FFixupBytecodeReferences::FFixupBytecodeReferences::FArchiveProxyCollector::IsIgnoringArchetypeRef

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 3782 · function

```
bool FRigVMBlueprintCompilationManagerImpl::FFixupBytecodeReferences::FFixupBytecodeReferences::FArchiveProxyCollector::IsIgnoringArchetypeRef() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3782–3785

```
3784 Возвращает false
```

<a id="sym-739141"></a>

## FRigVMBlueprintCompilationManagerImpl::FFixupBytecodeReferences::FFixupBytecodeReferences::FArchiveProxyCollector::IsIgnoringTransient

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 3786 · function

```
bool FRigVMBlueprintCompilationManagerImpl::FFixupBytecodeReferences::FFixupBytecodeReferences::FArchiveProxyCollector::IsIgnoringTransient() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3786–3789

```
3788 Возвращает false
```

<a id="sym-739142"></a>

## FRigVMBlueprintCompilationManagerImpl::FFixupBytecodeReferences::operator <<

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 3795 · function

```
FArchive & FRigVMBlueprintCompilationManagerImpl::FFixupBytecodeReferences::operator <<(UObject * & Obj)
```

Границы Ctags · строки 3795–3857

```
3797 Если (Obj != NULL)
3799   Если (UClass* RelatedClass = Cast<UClass>(Obj))
3801     Объявляет — UClass* NewClass = RelatedClass->GetAuthoritativeClass();
3802     Вызывает ensure(NewClass)
3803     Если (NewClass != RelatedClass)
3805       Записывает в Obj значение NewClass
3808   Иначе
3808     Если (UField* AsField = Cast<UField>(Obj))
3810       Объявляет — UClass* OwningClass = AsField->GetOwnerClass();
3811       Если (OwningClass)
3813         Объявляет — UClass* NewClass = OwningClass->GetAuthoritativeClass();
3814         Вызывает ensure(NewClass)
3815         Если (NewClass != OwningClass)
3818           Объявляет — TArray<FName> Names;
3819           Объявляет — UObject* Iter = Obj;
3820           Цикл с условием — while (Iter && Iter != OwningClass)
3822             Вызывает Names.Add(Iter->GetFName())
3823             Записывает в Iter значение Iter->GetOuter()
3826           Объявляет — UObject* Owner = NewClass;
3827           Объявляет — UObject* Match = nullptr;
3828           Цикл — for(int32 I = Names.Num() - 1; I >= 0; --I)
3830             Объявляет — UObject* Next = StaticFindObjectFast( UObject::StaticClass(), Owner, Names[I]);
3831             Если ( Next )
3833               Если (I == 0)
3835                 Записывает в Match значение Next
3837               Иначе
3839                 Записывает в Owner значение Match
3842             Иначе
3844               Выходит из ближайшего цикла или switch — break;
3848           Если (Match)
3850             Записывает в Obj значение Match
3856 Возвращает *this
```

<a id="sym-739143"></a>

## FRigVMBlueprintCompilationManagerImpl::FFixupBytecodeReferences::operator <<

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 3859 · function

```
FArchive & FRigVMBlueprintCompilationManagerImpl::FFixupBytecodeReferences::operator <<(FField * & Field)
```

Границы Ctags · строки 3859–3892

```
3861 Если (Field != nullptr)
3863   Объявляет — UClass* OwningClass = Field->GetOwnerClass();
3864   Если (OwningClass)
3866     Объявляет — UClass* NewClass = OwningClass->GetAuthoritativeClass();
3867     Вызывает ensure(NewClass)
3868     Если (NewClass && NewClass != OwningClass)
3871       Объявляет — TArray<FFieldVariant> OwnerChain;
3872       Цикл — for (FFieldVariant Iter = Field; Iter.IsValid() && Iter.Get<UObject>(); Iter = Iter.GetOwnerVariant())
3874         Вызывает OwnerChain.Add(Iter)
3876       Объявляет — FString MatchPath = NewClass->GetPathName();
3877       Цикл — for (int32 ChainIndex = OwnerChain.Num() - 1; ChainIndex >= 0; --ChainIndex)
3879         Обновляет MatchPath операцией += с SUBOBJECT_DELIMITER_CHAR
3880         Обновляет MatchPath операцией += с OwnerChain[ChainIndex].GetName()
3882       Объявляет — TFieldPath<FField> Match;
3883       Вызывает Match.Generate(*MatchPath)
3884       Если (Match.Get())
3886         Записывает в Field значение Match.Get()
3891 Возвращает *this
```

<a id="sym-739144"></a>

## FlushReinstancingQueueImplWrapper

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 3897 · function

```
void FlushReinstancingQueueImplWrapper()
```

Передаёт управление BPCMImpl->FlushReinstancingQueueImpl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3897–3900

```
3899 Вызывает BPCMImpl->FlushReinstancingQueueImpl()
```

<a id="sym-739145"></a>

## FlushCompilationQueueImplWrapper

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 3902 · function

```
void FlushCompilationQueueImplWrapper(FUObjectSerializeContext * InLoadContext)
```

Передаёт управление FRigVMBlueprintCompilationManager::FlushCompilationQueue с аргументами InLoadContext. Сам вызов записан как отдельная инструкция.

AST · строки 3902–3905

```
3904 Вызывает FRigVMBlueprintCompilationManager::FlushCompilationQueue(InLoadContext)
```

<a id="sym-739146"></a>

## MoveSkelCDOAside

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 3912 · function

```
void MoveSkelCDOAside(UClass * Class,TMap<UClass *,UClass * > & OutOldToNewMap)
```

AST · строки 3912–3937

```
3914 Объявляет — UClass* CopyOfOldClass = FBlueprintCompileReinstancer::MoveCDOToNewClass(Class, OutOldToNewMap, true);
3915 Вызывает OutOldToNewMap.Add(Class, CopyOfOldClass)
3919 Объявляет — TArray<UClass*> Children;
3920 Вызывает GetDerivedClasses(Class, Children)
3921 Перебор — for(UClass* Child : Children)
3923   Если (UBlueprint* BP = Cast<UBlueprint>(Child->ClassGeneratedBy))
3925     Если (BP->SkeletonGeneratedClass != Child)
3927       Если ( ensureMsgf ( BP->GeneratedClass != Child, TEXT("Class in skeleton hierarchy is cached as GeneratedClass")) )
3932         Вызывает MoveSkelCDOAside(Child, OutOldToNewMap)
```

<a id="sym-739147"></a>

## FRigVMBPCompileRequest::FRigVMBPCompileRequest

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 3943 · function

```
FRigVMBPCompileRequest::FRigVMBPCompileRequest(UBlueprint * InBPToCompile,EBlueprintCompileOptions InCompileOptions,FCompilerResultsLog * InClientResultsLog)
```

AST · строки 3943–3947

```
3943 Инициализирует — : BPToCompile(InBPToCompile) , CompileOptions(InBPToCompile ? InCompileOptions | InBPToCompile->GetDefaultCompileOptions() : InCompileOptions) , ClientResultsLog(InClientResultsLog)
3946 Пустое тело функции.
```

<a id="sym-739148"></a>

## FRigVMBlueprintCompilationManager::Initialize

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 3952 · function

```
void FRigVMBlueprintCompilationManager::Initialize()
```

AST · строки 3952–3958

```
3954 Если (!BPCMImpl)
3956   Записывает в BPCMImpl значение new FRigVMBlueprintCompilationManagerImpl()
```

<a id="sym-739149"></a>

## FRigVMBlueprintCompilationManager::Shutdown

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 3960 · function

```
void FRigVMBlueprintCompilationManager::Shutdown()
```

AST · строки 3960–3964

```
3962 Операция — delete BPCMImpl
3963 Записывает в BPCMImpl значение nullptr
```

<a id="sym-739150"></a>

## FRigVMBlueprintCompilationManager::FlushCompilationQueue

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 3967 · function

```
void FRigVMBlueprintCompilationManager::FlushCompilationQueue(FUObjectSerializeContext * InLoadContext)
```

AST · строки 3967–3978

```
3969 Если (BPCMImpl)
3971   Вызывает LLM_SCOPE_BYNAME(TEXT("Blueprints"))
3972   Вызывает BPCMImpl->FlushCompilationQueueImpl(false, nullptr, nullptr, InLoadContext)
3975   Вызывает BPCMImpl->CompiledBlueprintsToSave.Empty()
3976   Вызывает BPCMImpl->OldCDOs.Empty()
```

<a id="sym-739151"></a>

## FRigVMBlueprintCompilationManager::FlushCompilationQueueAndReinstance

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 3980 · function

```
void FRigVMBlueprintCompilationManager::FlushCompilationQueueAndReinstance()
```

AST · строки 3980–3989

```
3982 Если (BPCMImpl)
3984   Вызывает BPCMImpl->FlushCompilationQueueImpl(false, nullptr, nullptr, nullptr)
3985   Вызывает BPCMImpl->FlushReinstancingQueueImpl()
3987   Вызывает BPCMImpl->OldCDOs.Empty()
```

<a id="sym-739152"></a>

## FRigVMBlueprintCompilationManager::CompileSynchronously

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 3991 · function

```
void FRigVMBlueprintCompilationManager::CompileSynchronously(const FRigVMBPCompileRequest & Request)
```

AST · строки 3991–3997

```
3993 Если (BPCMImpl)
3995   Вызывает BPCMImpl->CompileSynchronouslyImpl(Request)
```

<a id="sym-739153"></a>

## FRigVMBlueprintCompilationManager::NotifyBlueprintLoaded

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 3999 · function

```
void FRigVMBlueprintCompilationManager::NotifyBlueprintLoaded(UBlueprint * BPLoaded)
```

AST · строки 3999–4014

```
4002 Если (!BPCMImpl)
4004   Вызывает FRigVMBlueprintCompilationManager::Initialize()
4007 Если (FBlueprintEditorUtils::IsCompileOnLoadDisabled(BPLoaded))
4009   Завершает вызов без значения
4012 Вызывает check(BPLoaded->GetLinker())
4013 Вызывает BPCMImpl->QueueForCompilation(FRigVMBPCompileRequest(BPLoaded, EBlueprintCompileOptions::IsRegeneratingOnLoad, nullptr))
```

<a id="sym-739154"></a>

## FRigVMBlueprintCompilationManager::QueueForCompilation

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 4016 · function

```
void FRigVMBlueprintCompilationManager::QueueForCompilation(UBlueprint * BPLoaded)
```

AST · строки 4016–4019

```
4018 Вызывает BPCMImpl->QueueForCompilation(FRigVMBPCompileRequest(BPLoaded, EBlueprintCompileOptions::None, nullptr))
```

<a id="sym-739155"></a>

## FRigVMBlueprintCompilationManager::IsGeneratedClassLayoutReady

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 4021 · function

```
bool FRigVMBlueprintCompilationManager::IsGeneratedClassLayoutReady()
```

AST · строки 4021–4029

```
4023 Если (!BPCMImpl)
4026   Возвращает true
4028 Возвращает BPCMImpl->IsGeneratedClassLayoutReady()
```

<a id="sym-739156"></a>

## FRigVMBlueprintCompilationManager::GetDefaultValue

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 4031 · function

```
bool FRigVMBlueprintCompilationManager::GetDefaultValue(const UClass * ForClass,const FProperty * Property,FString & OutDefaultValueAsString)
```

AST · строки 4031–4041

```
4033 Если (!BPCMImpl)
4036   Возвращает false
4039 Вызывает BPCMImpl->GetDefaultValue(ForClass, Property, OutDefaultValueAsString)
4040 Возвращает true
```

<a id="sym-739157"></a>

## FRigVMBlueprintCompilationManager::ReparentHierarchies

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 4044 · function

```
void FRigVMBlueprintCompilationManager::ReparentHierarchies(const TMap<UClass *,UClass * > & OldClassToNewClass)
```

Передаёт управление FRigVMBlueprintCompilationManagerImpl::ReparentHierarchies с аргументами OldClassToNewClass, EReparentClassOptions::None. Сам вызов записан как отдельная инструкция.

AST · строки 4044–4047

```
4046 Вызывает FRigVMBlueprintCompilationManagerImpl::ReparentHierarchies(OldClassToNewClass, EReparentClassOptions::None)
```

<a id="sym-739158"></a>

## FRigVMBlueprintCompilationManager::RegisterCompilerExtension

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.cpp, строка 4049 · function

```
void FRigVMBlueprintCompilationManager::RegisterCompilerExtension(TSubclassOf<UBlueprint> BlueprintType,URigVMBlueprintCompilerExtension * Extension)
```

AST · строки 4049–4053

```
4051 Вызывает Initialize()
4052 Вызывает BPCMImpl->RegisterCompilerExtension(BlueprintType, Extension)
```

<a id="sym-739159"></a>

## FRigVMBPCompileRequest::FRigVMBPCompileRequest

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.h, строка 25 · prototype

```
FRigVMBPCompileRequest::FRigVMBPCompileRequest(UBlueprint * InBPToCompile,EBlueprintCompileOptions InCompileOptions,FCompilerResultsLog * InClientResultsLog)
```

[Разбор связанной реализации](symbols-0740.md#sym-739147)

<a id="sym-739160"></a>

## FRigVMBlueprintCompilationManager::Initialize

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.h, строка 40 · prototype

```
void FRigVMBlueprintCompilationManager::Initialize()
```

[Разбор связанной реализации](symbols-0740.md#sym-739148)

<a id="sym-739161"></a>

## FRigVMBlueprintCompilationManager::Shutdown

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.h, строка 41 · prototype

```
void FRigVMBlueprintCompilationManager::Shutdown()
```

[Разбор связанной реализации](symbols-0740.md#sym-739149)

<a id="sym-739162"></a>

## FRigVMBlueprintCompilationManager::FlushCompilationQueue

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.h, строка 50 · prototype

```
void FRigVMBlueprintCompilationManager::FlushCompilationQueue(FUObjectSerializeContext * InLoadContext)
```

[Разбор связанной реализации](symbols-0740.md#sym-739150)

Комментарий исходника

```
Compiles all blueprints that have been placed in the compilation queue. 
ObjLoaded is a list of objects that need to be PostLoaded by the linker,
when changing CDOs we will replace objects in this list. It is not a list
of objects the compilation manager has loaded. The compilation manager
will not load data while processing the compilation queue)
```

<a id="sym-739163"></a>

## FRigVMBlueprintCompilationManager::FlushCompilationQueueAndReinstance

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.h, строка 55 · prototype

```
void FRigVMBlueprintCompilationManager::FlushCompilationQueueAndReinstance()
```

[Разбор связанной реализации](symbols-0740.md#sym-739151)

Комментарий исходника

```
Flushes the compilation queue and finishes reinstancing
```

<a id="sym-739164"></a>

## FRigVMBlueprintCompilationManager::CompileSynchronously

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.h, строка 62 · prototype

```
void FRigVMBlueprintCompilationManager::CompileSynchronously(const FRigVMBPCompileRequest & Request)
```

[Разбор связанной реализации](symbols-0740.md#sym-739152)

Комментарий исходника

```
Immediately compiles the blueprint, no expectation that related blueprints be subsequently compiled.
It will be significantly more efficient to queue blueprints and then flush the compilation queue
if there are several blueprints that require compilation (e.g. typical case on PIE):
```

<a id="sym-739165"></a>

## FRigVMBlueprintCompilationManager::NotifyBlueprintLoaded

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.h, строка 67 · prototype

```
void FRigVMBlueprintCompilationManager::NotifyBlueprintLoaded(UBlueprint * BPLoaded)
```

[Разбор связанной реализации](symbols-0740.md#sym-739153)

Комментарий исходника

```
Adds a newly loaded blueprint to the compilation queue
```

<a id="sym-739166"></a>

## FRigVMBlueprintCompilationManager::QueueForCompilation

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.h, строка 72 · prototype

```
void FRigVMBlueprintCompilationManager::QueueForCompilation(UBlueprint * BP)
```

[Разбор связанной реализации](symbols-0740.md#sym-739154)

Комментарий исходника

```
Adds a blueprint to the compilation queue - useful for batch compilation
```

<a id="sym-739167"></a>

## FRigVMBlueprintCompilationManager::IsGeneratedClassLayoutReady

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.h, строка 75 · prototype

```
bool FRigVMBlueprintCompilationManager::IsGeneratedClassLayoutReady()
```

[Разбор связанной реализации](symbols-0740.md#sym-739155)

Комментарий исходника

```
Returns true when UBlueprint::GeneratedClass members are up to date
```

<a id="sym-739168"></a>

## FRigVMBlueprintCompilationManager::GetDefaultValue

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.h, строка 82 · prototype

```
bool FRigVMBlueprintCompilationManager::GetDefaultValue(const UClass * ForClass,const FProperty * Property,FString & OutDefaultValueAsString)
```

[Разбор связанной реализации](symbols-0740.md#sym-739156)

Комментарий исходника

```
Returns the Default Value associated with ForClass::Property, if ForClass is currently 
being compiled this function can look at the old version of the CDO and read the default
value from there
```

<a id="sym-739169"></a>

## FRigVMBlueprintCompilationManager::ReparentHierarchies

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.h, строка 89 · prototype

```
void FRigVMBlueprintCompilationManager::ReparentHierarchies(const TMap<UClass *,UClass * > & OldClassToNewClass)
```

[Разбор связанной реализации](symbols-0740.md#sym-739157)

Комментарий исходника

```
Safely reparents all child classes of every Key in OldClassToNewClass to the class in 
the corresponding Value. Typically this means every child type will be reinstanced - although
reinstancing could be avoided when layouts match.
```

<a id="sym-739170"></a>

## FRigVMBlueprintCompilationManager::RegisterCompilerExtension

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.h, строка 97 · prototype

```
void FRigVMBlueprintCompilationManager::RegisterCompilerExtension(TSubclassOf<UBlueprint> BlueprintType,URigVMBlueprintCompilerExtension * Extension)
```

[Разбор связанной реализации](symbols-0740.md#sym-739158)

Комментарий исходника

```
Registers a blueprint compiler extension - anytime a blueprint of the provided type is compiled
the extension will be activated. Note that because editor initialization may require blueprint
compilation there may be blueprints compiled before the extension is registed unless special
care has been taken.
```

<a id="sym-739171"></a>

## FRigVMBlueprintCompilationManager::FRigVMBlueprintCompilationManager

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilationManager.h, строка 99 · prototype

```
FRigVMBlueprintCompilationManager::FRigVMBlueprintCompilationManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-739172"></a>

## URigVMBlueprintCompilerExtension::URigVMBlueprintCompilerExtension

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilerExtension.cpp, строка 10 · function

```
URigVMBlueprintCompilerExtension::URigVMBlueprintCompilerExtension(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–13

```
11 Инициализирует — : UObject(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-739173"></a>

## URigVMBlueprintCompilerExtension::BlueprintCompiled

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilerExtension.cpp, строка 17 · function

```
void URigVMBlueprintCompilerExtension::BlueprintCompiled(const FKismetCompilerContext & CompilationContext,const FRigVMBlueprintCompiledData & Data)
```

Передаёт управление ProcessBlueprintCompiled с аргументами CompilationContext, Data. Сам вызов записан как отдельная инструкция.

AST · строки 17–21

```
20 Вызывает ProcessBlueprintCompiled(CompilationContext, Data)
```

<a id="sym-739174"></a>

## URigVMBlueprintCompilerExtension::URigVMBlueprintCompilerExtension

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilerExtension.h, строка 33 · prototype

```
UE_API URigVMBlueprintCompilerExtension::URigVMBlueprintCompilerExtension(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0740.md#sym-739172)

<a id="sym-739175"></a>

## URigVMBlueprintCompilerExtension::BlueprintCompiled

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilerExtension.h, строка 36 · prototype

```
UE_API void URigVMBlueprintCompilerExtension::BlueprintCompiled(const FKismetCompilerContext & CompilationContext,const FRigVMBlueprintCompiledData & Data)
```

[Разбор связанной реализации](symbols-0740.md#sym-739173)

<a id="sym-739176"></a>

## URigVMBlueprintCompilerExtension::ProcessBlueprintCompiled

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMBlueprintCompilerExtension.h, строка 43 · function

```
void URigVMBlueprintCompilerExtension::ProcessBlueprintCompiled(const FKismetCompilerContext & CompilationContext,const FRigVMBlueprintCompiledData & Data)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-739177"></a>

## FFiBToken::FFiBToken

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 29 · function

```
FFiBToken::FFiBToken(bool bInValue)
```

AST · строки 29–32

```
30 Инициализирует — : bValue(bInValue)
31 Пустое тело функции.
```

<a id="sym-739178"></a>

## FFiBToken::FFiBToken

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 34 · function

```
FFiBToken::FFiBToken(bool bInValue,TMultiMap<const FRigVMImaginaryFiBData *,FRigVMComponentUniqueDisplay> & InMatchingSearchComponents)
```

AST · строки 34–38

```
35 Инициализирует — : MatchingSearchComponents(MoveTemp(InMatchingSearchComponents)) , bValue(bInValue)
37 Пустое тело функции.
```

<a id="sym-739179"></a>

## FFiBToken::FFiBToken

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 40 · function

```
FFiBToken::FFiBToken(bool bInValue,TArray<const FRigVMImaginaryFiBData * > & InMatchesSearchQuery)
```

AST · строки 40–44

```
41 Инициализирует — : MatchesSearchQuery(InMatchesSearchQuery) , bValue(bInValue)
43 Пустое тело функции.
```

<a id="sym-739180"></a>

## FFiBToken::FFiBToken

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 46 · function

```
FFiBToken::FFiBToken(const FFiBToken & Other)
```

AST · строки 46–51

```
47 Инициализирует — : MatchesSearchQuery(Other.MatchesSearchQuery) , MatchingSearchComponents(Other.MatchingSearchComponents) , bValue(Other.bValue)
50 Пустое тело функции.
```

<a id="sym-739181"></a>

## FFiBToken::FFiBToken

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 53 · function

```
FFiBToken::FFiBToken(FFiBToken && Other)
```

AST · строки 53–58

```
54 Инициализирует — : MatchesSearchQuery(MoveTemp(Other.MatchesSearchQuery)) , MatchingSearchComponents(MoveTemp(Other.MatchingSearchComponents)) , bValue(Other.bValue)
57 Пустое тело функции.
```

<a id="sym-739182"></a>

## FFiBToken::operator =

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 60 · function

```
FFiBToken & FFiBToken::operator =(const FFiBToken & Other)
```

Границы Ctags · строки 60–65

```
62 Записывает в MatchesSearchQuery значение Other.MatchesSearchQuery
63 Записывает в bValue значение Other.bValue
64 Возвращает *this
```

<a id="sym-739183"></a>

## FFiBToken::operator =

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 67 · function

```
FFiBToken & FFiBToken::operator =(FFiBToken && Other)
```

Границы Ctags · строки 67–72

```
69 Записывает в MatchesSearchQuery значение MoveTemp(Other.MatchesSearchQuery)
70 Записывает в bValue значение Other.bValue
71 Возвращает *this
```

<a id="sym-739184"></a>

## FFiBToken::CombineToken

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 75 · function

```
void FFiBToken::CombineToken(const FFiBToken & InToken)
```

AST · строки 75–79

```
77 Вызывает MergeMatchesSearchQuery(InToken.MatchesSearchQuery)
78 Вызывает MergeMatchingSearchComponents(InToken.MatchingSearchComponents)
```

<a id="sym-739185"></a>

## FFiBToken::MergeMatchesSearchQuery

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 82 · function

```
void FFiBToken::MergeMatchesSearchQuery(const TArray<const FRigVMImaginaryFiBData * > & InMatchesSearchQuery)
```

AST · строки 82–88

```
84 Перебор — for (const FRigVMImaginaryFiBData* MatchesItem : InMatchesSearchQuery)
86   Вызывает MatchesSearchQuery.AddUnique(MatchesItem)
```

<a id="sym-739186"></a>

## FFiBToken::MergeMatchingSearchComponents

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 91 · function

```
void FFiBToken::MergeMatchingSearchComponents(const TMultiMap<const FRigVMImaginaryFiBData *,FRigVMComponentUniqueDisplay> & InMatchingSearchComponents)
```

AST · строки 91–97

```
93 Перебор — for (auto& MatchesItem : InMatchingSearchComponents)
95   Вызывает MatchingSearchComponents.AddUnique(MatchesItem.Key, MatchesItem.Value)
```

<a id="sym-739187"></a>

## FFiBContextHelper::FFiBContextHelper

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 121 · function

```
FFiBContextHelper::FFiBContextHelper()
```

AST · строки 121–124

```
122 Пустое тело функции.
```

<a id="sym-739188"></a>

## FFiBContextHelper::FFiBContextHelper

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 126 · function

```
FFiBContextHelper::FFiBContextHelper(FRigVMImaginaryFiBDataWeakPtr InContext)
```

AST · строки 126–129

```
127 Инициализирует — : Context(InContext)
128 Пустое тело функции.
```

<a id="sym-739189"></a>

## FFiBContextHelper::TestBasicStringExpression

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 131 · function

```
bool FFiBContextHelper::TestBasicStringExpression(const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 131–139

```
133 Если (Context.IsValid())
135   Возвращает Context.Pin()->TestBasicStringExpression(InValue, InTextComparisonMode, MatchingSearchComponents)
138 Возвращает false
```

<a id="sym-739190"></a>

## FFiBContextHelper::TestComplexExpression

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 141 · function

```
bool FFiBContextHelper::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 141–149

```
143 Если (Context.IsValid())
145   Возвращает Context.Pin()->TestComplexExpression(InKey, InValue, InComparisonOperation, InTextComparisonMode, MatchingSearchComponents)
148 Возвращает false
```

<a id="sym-739191"></a>

## FRigVMFiBSearchInstance::StartSearchQuery

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 161 · function

```
FRigVMSearchResult FRigVMFiBSearchInstance::StartSearchQuery(const FString & InSearchString,FRigVMImaginaryFiBDataSharedPtr InImaginaryBlueprintRoot)
```

AST · строки 161–167

```
163 Вызывает PendingSearchables.Add(InImaginaryBlueprintRoot)
164 Вызывает DoSearchQuery(InSearchString)
166 Возвращает GetSearchResults(InImaginaryBlueprintRoot)
```

<a id="sym-739192"></a>

## FRigVMFiBSearchInstance::MakeSearchQuery

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 169 · function

```
void FRigVMFiBSearchInstance::MakeSearchQuery(const FString & InSearchString,FRigVMImaginaryFiBDataSharedPtr InImaginaryBlueprintRoot)
```

AST · строки 169–173

```
171 Вызывает PendingSearchables.Add(InImaginaryBlueprintRoot)
172 Вызывает DoSearchQuery(InSearchString)
```

<a id="sym-739193"></a>

## FRigVMFiBSearchInstance::GetSearchResults

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 175 · function

```
FRigVMSearchResult FRigVMFiBSearchInstance::GetSearchResults(FRigVMImaginaryFiBDataSharedPtr InImaginaryBlueprintRoot)
```

AST · строки 175–179

```
177 Объявляет — FRigVMSearchResult CachedSearchResult = FRigVMImaginaryFiBData::CreateSearchTree(nullptr, InImaginaryBlueprintRoot, MatchesSearchQuery, MatchingSearchComponents);
178 Возвращает MatchesSearchQuery.Num() > 0? CachedSearchResult : nullptr
```

<a id="sym-739194"></a>

## FRigVMFiBSearchInstance::DoSearchQuery

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 181 · function

```
bool FRigVMFiBSearchInstance::DoSearchQuery(const FString & InSearchString,bool bInComplete)
```

AST · строки 181–226

```
183 Объявляет — TSharedPtr< FFindInBlueprintExpressionEvaluator> ExpressionEvaluator(new FFindInBlueprintExpressionEvaluator(ETextFilterExpressionEvaluatorMode::Complex, this));
186 Вызывает ExpressionEvaluator->AddFunctionTokenCallback( TEXT("All"), FTokenFunctionHandler::CreateRaw(this, &FRigVMFiBSearchInstance::OnFilterFunction, ERigVMSearchQueryFilter::RigVMAllFilter))
187 Вызывает ExpressionEvaluator->AddFunctionTokenCallback( TEXT("Blueprint"), FTokenFunctionHandler::CreateRaw(this, &FRigVMFiBSearchInstance::OnFilterFunction, ERigVMSearchQueryFilter::RigVMBlueprintFilter))
188 Вызывает ExpressionEvaluator->AddFunctionTokenCallback( TEXT("Graphs"), FTokenFunctionHandler::CreateRaw(this, &FRigVMFiBSearchInstance::OnFilterFunction, ERigVMSearchQueryFilter::RigVMGraphsFilter))
189 Вызывает ExpressionEvaluator->AddFunctionTokenCallback( TEXT("EventGraphs"), FTokenFunctionHandler::CreateRaw(this, &FRigVMFiBSearchInstance::OnFilterFunction, ERigVMSearchQueryFilter::RigVMUberGraphsFilter))
190 Вызывает ExpressionEvaluator->AddFunctionTokenCallback( TEXT("Functions"), FTokenFunctionHandler::CreateRaw(this, &FRigVMFiBSearchInstance::OnFilterFunction, ERigVMSearchQueryFilter::RigVMFunctionsFilter))
191 Вызывает ExpressionEvaluator->AddFunctionTokenCallback( TEXT("Macros"), FTokenFunctionHandler::CreateRaw(this, &FRigVMFiBSearchInstance::OnFilterFunction, ERigVMSearchQueryFilter::RigVMMacrosFilter))
192 Вызывает ExpressionEvaluator->AddFunctionTokenCallback( TEXT("Properties"), FTokenFunctionHandler::CreateRaw(this, &FRigVMFiBSearchInstance::OnFilterFunction, ERigVMSearchQueryFilter::RigVMPropertiesFilter))
193 Вызывает ExpressionEvaluator->AddFunctionTokenCallback( TEXT("Variables"), FTokenFunctionHandler::CreateRaw(this, &FRigVMFiBSearchInstance::OnFilterFunction, ERigVMSearchQueryFilter::RigVMPropertiesFilter))
194 Вызывает ExpressionEvaluator->AddFunctionTokenCallback( TEXT("Components"), FTokenFunctionHandler::CreateRaw(this, &FRigVMFiBSearchInstance::OnFilterFunction, ERigVMSearchQueryFilter::RigVMComponentsFilter))
195 Вызывает ExpressionEvaluator->AddFunctionTokenCallback( TEXT("Nodes"), FTokenFunctionHandler::CreateRaw(this, &FRigVMFiBSearchInstance::OnFilterFunction, ERigVMSearchQueryFilter::RigVMNodesFilter))
196 Вызывает ExpressionEvaluator->AddFunctionTokenCallback( TEXT("Pins"), FTokenFunctionHandler::CreateRaw(this, &FRigVMFiBSearchInstance::OnFilterFunction, ERigVMSearchQueryFilter::RigVMPinsFilter))
197 Вызывает ExpressionEvaluator->SetDefaultFunctionHandler(FTokenDefaultFunctionHandler::CreateRaw(this, &FRigVMFiBSearchInstance::OnFilterDefaultFunction))
198 Вызывает ExpressionEvaluator->SetFilterText(FText::FromString(InSearchString))
200 Цикл — for (int SearchableIdx = 0; SearchableIdx < PendingSearchables.Num(); ++SearchableIdx)
202   Записывает в CurrentSearchable значение PendingSearchables[SearchableIdx]
203   Объявляет — FRigVMImaginaryFiBDataSharedPtr CurrentSearchablePinned = CurrentSearchable.Pin();
204   Вызывает CurrentSearchablePinned->ParseAllChildData()
205   Если (ExpressionEvaluator->TestTextFilter(*CurrentSearchablePinned.Get()))
207     Вызывает MatchesSearchQuery.AddUnique(CurrentSearchablePinned.Get())
210   Если (bInComplete || CurrentSearchablePinned->IsCategory())
213     Объявляет — TArray<FRigVMImaginaryFiBDataSharedPtr> Children = CurrentSearchablePinned->GetAllParsedChildData();
214     Перебор — for (FRigVMImaginaryFiBDataSharedPtr Child : Children)
216       Если (!Child->IsTagAndValueCategory())
218         Вызывает PendingSearchables.Add(Child)
223 Вызывает CurrentSearchable.Reset()
225 Возвращает MatchesSearchQuery.Num() > 0
```

<a id="sym-739195"></a>

## FRigVMFiBSearchInstance::CreateFilteredResultsListFromTree

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 228 · function

```
void FRigVMFiBSearchInstance::CreateFilteredResultsListFromTree(ERigVMSearchQueryFilter InSearchQueryFilter,TArray<FRigVMImaginaryFiBDataSharedPtr> & InOutValidSearchResults)
```

AST · строки 228–238

```
230 Перебор — for (const FRigVMImaginaryFiBData* ImaginaryDataPtr : MatchesSearchQuery)
232   Если (!ImaginaryDataPtr->IsCategory() && ImaginaryDataPtr->IsCompatibleWithFilter(InSearchQueryFilter))
234     Объявляет — FRigVMImaginaryFiBData* NonCastImaginaryDataPtr = const_cast<FRigVMImaginaryFiBData*>(ImaginaryDataPtr);
235     Вызывает InOutValidSearchResults.Add(NonCastImaginaryDataPtr->AsShared())
```

<a id="sym-739196"></a>

## FRigVMFiBSearchInstance::BuildFunctionTargets

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 240 · function

```
void FRigVMFiBSearchInstance::BuildFunctionTargets(FRigVMImaginaryFiBDataSharedPtr InRootData,ERigVMSearchQueryFilter InSearchQueryFilter,TArray<FRigVMImaginaryFiBDataWeakPtr> & OutTargetPendingSearchables)
```

AST · строки 240–254

```
242 Перебор — for (FRigVMImaginaryFiBDataSharedPtr ChildData : InRootData->GetAllParsedChildData())
244   Если (!ChildData->IsCategory() && ChildData->IsCompatibleWithFilter(InSearchQueryFilter))
246     Вызывает OutTargetPendingSearchables.Add(ChildData)
248   Иначе
248     Если (ChildData->IsCategory() || ChildData->CanCallFilter(InSearchQueryFilter))
250       Вызывает ChildData->ParseAllChildData()
251       Вызывает BuildFunctionTargets(ChildData, InSearchQueryFilter, OutTargetPendingSearchables)
```

<a id="sym-739197"></a>

## FRigVMFiBSearchInstance::BuildFunctionTargetsByName

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 256 · function

```
void FRigVMFiBSearchInstance::BuildFunctionTargetsByName(FRigVMImaginaryFiBDataSharedPtr InRootData,FString InTagName,TArray<FRigVMImaginaryFiBDataWeakPtr> & OutTargetPendingSearchables)
```

AST · строки 256–273

```
258 Перебор — for (FRigVMImaginaryFiBDataSharedPtr ChildData : InRootData->GetAllParsedChildData())
260   Если (ChildData->IsCategory())
262     Объявляет — FRigVMCategorySectionHelper* CategoryData = static_cast<FRigVMCategorySectionHelper*>(ChildData.Get());
263     Если (CategoryData->GetCategoryFunctionName().Equals(InTagName, ESearchCase::IgnoreCase))
265       Вызывает OutTargetPendingSearchables.Add(ChildData)
267     Иначе
267       Если (CategoryData->IsTagAndValueCategory())
269         Вызывает BuildFunctionTargetsByName(ChildData, InTagName, OutTargetPendingSearchables)
```

<a id="sym-739198"></a>

## FRigVMFiBSearchInstance::OnFilterFunction

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 275 · function

```
bool FRigVMFiBSearchInstance::OnFilterFunction(const FTextFilterString & A,ERigVMSearchQueryFilter InSearchQueryFilter)
```

AST · строки 275–333

```
277 Вызывает CSV_SCOPED_TIMING_STAT(RigVMFindInBlueprint, OnFilterFunction)
279 Если (CurrentSearchable.IsValid())
281   Объявляет — TSharedPtr< FRigVMFiBSearchInstance > SubSearchInstance(new FRigVMFiBSearchInstance);
282   Объявляет — bool bSearchSuccess = false;
284   Объявляет — FRigVMImaginaryFiBDataSharedPtr CurrentSearchablePinned = CurrentSearchable.Pin();
285   Если (CurrentSearchablePinned->CanCallFilter(InSearchQueryFilter))
287     Вызывает CurrentSearchablePinned->ParseAllChildData()
288     Вызывает BuildFunctionTargets(CurrentSearchablePinned, InSearchQueryFilter, SubSearchInstance->PendingSearchables)
290   Иначе
290     Если (InSearchQueryFilter == ERigVMSearchQueryFilter::RigVMBlueprintFilter && CurrentSearchablePinned->IsCompatibleWithFilter(ERigVMSearchQueryFilter::RigVMBlueprintFilter))
293       Вызывает SubSearchInstance->PendingSearchables.Add(CurrentSearchable)
297   Если (SubSearchInstance->PendingSearchables.Num() > 0)
300     Объявляет — TSet<FRigVMImaginaryFiBData*> InitialResultsCopy;
301     Перебор — for (const FRigVMImaginaryFiBDataWeakPtr& ResultCopy : SubSearchInstance->PendingSearchables)
303       Если (ResultCopy.IsValid())
305         Вызывает InitialResultsCopy.Add(ResultCopy.Pin().Get())
309     Записывает в bSearchSuccess значение SubSearchInstance->DoSearchQuery(A.AsString(), InSearchQueryFilter == ERigVMSearchQueryFilter::RigVMAllFilter)
310     Если (bSearchSuccess)
312       Перебор — for (const FRigVMImaginaryFiBData* MatchesItem : SubSearchInstance->MatchesSearchQuery)
314         Если (InitialResultsCopy.Contains(MatchesItem))
316           Вызывает LastFunctionResultMatchesSearchQuery.AddUnique(MatchesItem)
320       Перебор — for (const TPair<const FRigVMImaginaryFiBData*, FRigVMComponentUniqueDisplay>& MatchesItem : SubSearchInstance->MatchingSearchComponents)
322         Если (InitialResultsCopy.Contains(MatchesItem.Key))
324           Вызывает LastFunctionMatchingSearchComponents.AddUnique(MatchesItem.Key, MatchesItem.Value)
329   Возвращает bSearchSuccess
332 Возвращает false
```

<a id="sym-739199"></a>

## FRigVMFiBSearchInstance::OnFilterDefaultFunction

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 335 · function

```
bool FRigVMFiBSearchInstance::OnFilterDefaultFunction(const FTextFilterString & InFunctionName,const FTextFilterString & InFunctionParams)
```

AST · строки 335–369

```
337 Вызывает CSV_SCOPED_TIMING_STAT(RigVMFindInBlueprint, OnFilterDefaultFunction)
339 Если (CurrentSearchable.IsValid())
341   Объявляет — TSharedPtr< FRigVMFiBSearchInstance > SubSearchInstance(new FRigVMFiBSearchInstance);
342   Объявляет — bool bSearchSuccess = false;
344   Объявляет — FRigVMImaginaryFiBDataSharedPtr CurrentSearchablePinned = CurrentSearchable.Pin();
345   Вызывает CurrentSearchablePinned->ParseAllChildData()
346   Вызывает BuildFunctionTargetsByName(CurrentSearchablePinned, InFunctionName.AsString(), SubSearchInstance->PendingSearchables)
349   Если (SubSearchInstance->PendingSearchables.Num() > 0)
351     Записывает в bSearchSuccess значение SubSearchInstance->DoSearchQuery(InFunctionParams.AsString(), true)
352     Если (bSearchSuccess)
354       Перебор — for (auto& MatchesItem : SubSearchInstance->MatchesSearchQuery)
356         Вызывает LastFunctionResultMatchesSearchQuery.AddUnique(MatchesItem)
359       Перебор — for (auto& MatchesItem : SubSearchInstance->MatchingSearchComponents)
361         Вызывает LastFunctionMatchingSearchComponents.AddUnique(MatchesItem.Key, MatchesItem.Value)
365   Возвращает bSearchSuccess
368 Возвращает false
```

<a id="sym-739200"></a>

## FFindInBlueprintExpressionEvaluator::EvaluateCompiledExpression

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 374 · function

```
bool FFindInBlueprintExpressionEvaluator::EvaluateCompiledExpression(const ExpressionParser::CompileResultType & InCompiledResult,const ITextFilterExpressionContext & InContext,FText * OutErrorText) const
```

AST · строки 374–427

```
376 Вызывает CSV_SCOPED_TIMING_STAT(RigVMFindInBlueprint, EvaluateCompiledExpression)
378 Объявляет — using namespace TextFilterExpressionParser;
379 Объявляет — using TextFilterExpressionParser::FTextToken;
381 Если (InCompiledResult.IsValid())
383   Объявляет — auto EvalResult = ExpressionParser::Evaluate(InCompiledResult.GetValue(), JumpTable, &InContext);
384   Если (EvalResult.IsValid())
386     Если (const bool* BoolResult = EvalResult.GetValue().Cast<bool>())
388       Возвращает *BoolResult
390     Иначе
390       Если (const FTextToken* TextResult = EvalResult.GetValue().Cast<FTextToken>())
392         Объявляет — FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable);
393         Объявляет — bool bResult = TextResult->EvaluateAsBasicStringExpression(&ContextHelper);
394         Если (bResult)
396           Перебор — for (auto& MatchesItem : ContextHelper.MatchingSearchComponents)
398             Вызывает SearchInstance->MatchingSearchComponents.AddUnique(MatchesItem.Key, MatchesItem.Value)
401         Возвращает bResult
403       Иначе
403         Если (const FFiBToken* FiBToken = EvalResult.GetValue().Cast<FFiBToken>())
405           Если (FiBToken->bValue)
407             Перебор — for (auto& MatchesItem : FiBToken->MatchesSearchQuery)
409               Вызывает SearchInstance->MatchesSearchQuery.AddUnique(MatchesItem)
412             Перебор — for (auto& MatchesItem : FiBToken->MatchingSearchComponents)
414               Вызывает SearchInstance->MatchingSearchComponents.AddUnique(MatchesItem.Key, MatchesItem.Value)
417           Возвращает FiBToken->bValue
420   Иначе
420     Если (OutErrorText)
422       Записывает в *OutErrorText значение EvalResult.GetError().Text
426 Возвращает false
```

<a id="sym-739201"></a>

## FFindInBlueprintExpressionEvaluator::MapBasicJumps

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 429 · function

```
void FFindInBlueprintExpressionEvaluator::MapBasicJumps()
```

AST · строки 429–495

```
431 Объявляет — using namespace TextFilterExpressionParser;
432 Объявляет — using TextFilterExpressionParser::FTextToken;
434 Вызывает JumpTable.MapBinary<FLessOrEqual>( [this](const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext) { FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable); bool bResult = B.EvaluateAsComplexExpression(&ContextHelper, A.GetString(), ETextFilterComparisonOperation::LessOrEqual); return FFiBToken(bResult, ContextHelper.MatchingSearchComponents); })
442 Вызывает JumpTable.MapBinary<FLess>( [this](const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext) { FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable); bool bResult = B.EvaluateAsComplexExpression(&ContextHelper, A.GetString(), ETextFilterComparisonOperation::Less); return FFiBToken(bResult, ContextHelper.MatchingSearchComponents); })
450 Вызывает JumpTable.MapBinary<FGreaterOrEqual>( [this](const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext) { FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable); bool bResult = B.EvaluateAsComplexExpression(&ContextHelper, A.GetString(), ETextFilterComparisonOperation::GreaterOrEqual); return FFiBToken(bResult, ContextHelper.MatchingSearchComponents); })
458 Вызывает JumpTable.MapBinary<FGreater>( [this](const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext) { FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable); bool bResult = B.EvaluateAsComplexExpression(&ContextHelper, A.GetString(), ETextFilterComparisonOperation::Greater); return FFiBToken(bResult, ContextHelper.MatchingSearchComponents); })
466 Вызывает JumpTable.MapBinary<FNotEqual>( [this](const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext) { FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable); bool bResult = B.EvaluateAsComplexExpression(&ContextHelper, A.GetString(), ETextFilterComparisonOperation::NotEqual); return FFiBToken(bResult, ContextHelper.MatchingSearchComponents); })
474 Вызывает JumpTable.MapBinary<FEqual>( [this](const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext) { FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable); bool bResult = B.EvaluateAsComplexExpression(&ContextHelper, A.GetString(), ETextFilterComparisonOperation::Equal); return FFiBToken(bResult, ContextHelper.MatchingSearchComponents); })
482 Вызывает JumpTable.MapPreUnary<FNot>( [this](const FTextToken& V, const ITextFilterExpressionContext* InContext) { FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable); bool bResult = !V.EvaluateAsBasicStringExpression(&ContextHelper); return FFiBToken(bResult, ContextHelper.MatchingSearchComponents); })
490 Вызывает JumpTable.MapPreUnary<FNot>( [](bool V, const ITextFilterExpressionContext* InContext) { return !V; })
```

<a id="sym-739202"></a>

## FFindInBlueprintExpressionEvaluator::MapBasicJumps::__anondcbb7ce60102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 436 · function

```
FFindInBlueprintExpressionEvaluator::MapBasicJumps::__anondcbb7ce60102(const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 436–440

```
435 Захват лямбды — [this]
437 Объявляет — FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable);
438 Объявляет — bool bResult = B.EvaluateAsComplexExpression(&ContextHelper, A.GetString(), ETextFilterComparisonOperation::LessOrEqual);
439 Возвращает FFiBToken(bResult, ContextHelper.MatchingSearchComponents)
```

<a id="sym-739203"></a>

## FFindInBlueprintExpressionEvaluator::MapBasicJumps::__anondcbb7ce60202

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 444 · function

```
FFindInBlueprintExpressionEvaluator::MapBasicJumps::__anondcbb7ce60202(const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 444–448

```
443 Захват лямбды — [this]
445 Объявляет — FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable);
446 Объявляет — bool bResult = B.EvaluateAsComplexExpression(&ContextHelper, A.GetString(), ETextFilterComparisonOperation::Less);
447 Возвращает FFiBToken(bResult, ContextHelper.MatchingSearchComponents)
```

<a id="sym-739204"></a>

## FFindInBlueprintExpressionEvaluator::MapBasicJumps::__anondcbb7ce60302

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 452 · function

```
FFindInBlueprintExpressionEvaluator::MapBasicJumps::__anondcbb7ce60302(const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 452–456

```
451 Захват лямбды — [this]
453 Объявляет — FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable);
454 Объявляет — bool bResult = B.EvaluateAsComplexExpression(&ContextHelper, A.GetString(), ETextFilterComparisonOperation::GreaterOrEqual);
455 Возвращает FFiBToken(bResult, ContextHelper.MatchingSearchComponents)
```

<a id="sym-739205"></a>

## FFindInBlueprintExpressionEvaluator::MapBasicJumps::__anondcbb7ce60402

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 460 · function

```
FFindInBlueprintExpressionEvaluator::MapBasicJumps::__anondcbb7ce60402(const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 460–464

```
459 Захват лямбды — [this]
461 Объявляет — FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable);
462 Объявляет — bool bResult = B.EvaluateAsComplexExpression(&ContextHelper, A.GetString(), ETextFilterComparisonOperation::Greater);
463 Возвращает FFiBToken(bResult, ContextHelper.MatchingSearchComponents)
```

<a id="sym-739206"></a>

## FFindInBlueprintExpressionEvaluator::MapBasicJumps::__anondcbb7ce60502

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 468 · function

```
FFindInBlueprintExpressionEvaluator::MapBasicJumps::__anondcbb7ce60502(const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 468–472

```
467 Захват лямбды — [this]
469 Объявляет — FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable);
470 Объявляет — bool bResult = B.EvaluateAsComplexExpression(&ContextHelper, A.GetString(), ETextFilterComparisonOperation::NotEqual);
471 Возвращает FFiBToken(bResult, ContextHelper.MatchingSearchComponents)
```

<a id="sym-739207"></a>

## FFindInBlueprintExpressionEvaluator::MapBasicJumps::__anondcbb7ce60602

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 476 · function

```
FFindInBlueprintExpressionEvaluator::MapBasicJumps::__anondcbb7ce60602(const FTextToken& A, const FTextToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 476–480

```
475 Захват лямбды — [this]
477 Объявляет — FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable);
478 Объявляет — bool bResult = B.EvaluateAsComplexExpression(&ContextHelper, A.GetString(), ETextFilterComparisonOperation::Equal);
479 Возвращает FFiBToken(bResult, ContextHelper.MatchingSearchComponents)
```

<a id="sym-739208"></a>

## FFindInBlueprintExpressionEvaluator::MapBasicJumps::__anondcbb7ce60702

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 484 · function

```
FFindInBlueprintExpressionEvaluator::MapBasicJumps::__anondcbb7ce60702(const FTextToken& V, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 484–488

```
483 Захват лямбды — [this]
485 Объявляет — FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable);
486 Объявляет — bool bResult = !V.EvaluateAsBasicStringExpression(&ContextHelper);
487 Возвращает FFiBToken(bResult, ContextHelper.MatchingSearchComponents)
```

<a id="sym-739209"></a>

## FFindInBlueprintExpressionEvaluator::MapBasicJumps::__anondcbb7ce60802

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 492 · function

```
FFindInBlueprintExpressionEvaluator::MapBasicJumps::__anondcbb7ce60802(bool V, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 492–494

```
491 Захват лямбды — []
493 Возвращает !V
```

<a id="sym-739210"></a>

## FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 497 · function

```
void FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps()
```

AST · строки 497–664

```
499 Объявляет — using namespace TextFilterExpressionParser;
502 Вызывает JumpTable.MapBinary<FOr>( [this](const TextFilterExpressionParser::FTextToken& A, const TextFilterExpressionParser::FTextToken& B, const ITextFilterExpressionContext* InContext) { FFiBContextHelper ContextHelperA(SearchInstance->CurrentSearchable); bool bAResult = A.EvaluateAsBasicStringExpression(&ContextHelperA); FFiBContextHelper ContextHelperB(SearchInstance->CurrentSearchable); bool bBResult = B.EvaluateAsBasicStringExpression(&ContextHelperB); bool bResult = bAResult || bBResult; FFiBToken ResultToken(bResult); if (bResult) { ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FRigVMImaginaryFiBData*>(InContext)); if (bAResult) { ResultToken.MergeMatchingSearchComponents(ContextHelperA.MatchingSearchComponents); } if (bBResult) { ResultToken.MergeMatchingSearchComponents(ContextHelperB.MatchingSearchComponents); } } return ResultToken; })
530 Вызывает JumpTable.MapBinary<FOr>( [this](const TextFilterExpressionParser::FTextToken& A, bool B, const ITextFilterExpressionContext* InContext) { FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable); bool bAResult = A.EvaluateAsBasicStringExpression(&ContextHelper); bool bResult = bAResult || B; FFiBToken ResultToken(bResult); if (bResult) { ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FRigVMImaginaryFiBData*>(InContext)); if (bAResult) { ResultToken.MergeMatchingSearchComponents(ContextHelper.MatchingSearchComponents); } } return ResultToken; })
550 Вызывает JumpTable.MapBinary<FOr>( [this](bool A, const TextFilterExpressionParser::FTextToken& B, const ITextFilterExpressionContext* InContext) { FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable); bool bBResult = B.EvaluateAsBasicStringExpression(&ContextHelper); bool bResult = A || bBResult; FFiBToken ResultToken(bResult); if (bResult) { ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FRigVMImaginaryFiBData*>(InContext)); if (bBResult) { ResultToken.MergeMatchingSearchComponents(ContextHelper.MatchingSearchComponents); } } return ResultToken; })
570 Вызывает JumpTable.MapBinary<FOr>( [this](bool A, bool B, const ITextFilterExpressionContext* InContext) { return A || B; })
577 Вызывает JumpTable.MapBinary<FOr>( [](const FFiBToken& A, const FFiBToken& B, const ITextFilterExpressionContext* InContext) { bool bResult = A.bValue || B.bValue; FFiBToken ResultToken(bResult); if (A.bValue) { ResultToken.CombineToken(A); } if (B.bValue) { ResultToken.CombineToken(B); } return ResultToken; })
594 Вызывает JumpTable.MapBinary<FOr>( [](const FFiBToken& A, bool B, const ITextFilterExpressionContext* InContext) { bool bResult = A.bValue || B; FFiBToken ResultToken(bResult); if (A.bValue) { ResultToken.CombineToken(A); } if (B) { ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FRigVMImaginaryFiBData*>(InContext)); } return ResultToken; })
610 Вызывает JumpTable.MapBinary<FOr>( [](bool A, const FFiBToken& B, const ITextFilterExpressionContext* InContext) { bool bResult = A || B.bValue; FFiBToken ResultToken(bResult); if (A) { ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FRigVMImaginaryFiBData*>(InContext)); } if (B.bValue) { ResultToken.CombineToken(B); } return ResultToken; })
627 Вызывает JumpTable.MapBinary<FOr>( [this](const FFiBToken& A, TextFilterExpressionParser::FTextToken B, const ITextFilterExpressionContext* InContext) { FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable); bool bBResult = B.EvaluateAsBasicStringExpression(&ContextHelper); bool bResult = A.bValue || bBResult; FFiBToken ResultToken(bResult); if (A.bValue) { ResultToken.CombineToken(A); } if (bBResult) { ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FRigVMImaginaryFiBData*>(InContext)); ResultToken.MergeMatchingSearchComponents(ContextHelper.MatchingSearchComponents); } return ResultToken; })
645 Вызывает JumpTable.MapBinary<FOr>( [this](TextFilterExpressionParser::FTextToken A, const FFiBToken& B, const ITextFilterExpressionContext* InContext) { FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable); bool bAResult = A.EvaluateAsBasicStringExpression(&ContextHelper); bool bResult = bAResult || B.bValue; FFiBToken ResultToken(bResult); if (bAResult) { ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FRigVMImaginaryFiBData*>(InContext)); ResultToken.MergeMatchingSearchComponents(ContextHelper.MatchingSearchComponents); } if (B.bValue) { ResultToken.CombineToken(B); } return ResultToken; })
```

<a id="sym-739211"></a>

## FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps::__anondcbb7ce60902

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 504 · function

```
FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps::__anondcbb7ce60902(const TextFilterExpressionParser::FTextToken& A, const TextFilterExpressionParser::FTextToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 504–528

```
503 Захват лямбды — [this]
505 Объявляет — FFiBContextHelper ContextHelperA(SearchInstance->CurrentSearchable);
506 Объявляет — bool bAResult = A.EvaluateAsBasicStringExpression(&ContextHelperA);
508 Объявляет — FFiBContextHelper ContextHelperB(SearchInstance->CurrentSearchable);
509 Объявляет — bool bBResult = B.EvaluateAsBasicStringExpression(&ContextHelperB);
510 Объявляет — bool bResult = bAResult || bBResult;
512 Объявляет — FFiBToken ResultToken(bResult);
513 Если (bResult)
515   Вызывает ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FRigVMImaginaryFiBData*>(InContext))
517   Если (bAResult)
519     Вызывает ResultToken.MergeMatchingSearchComponents(ContextHelperA.MatchingSearchComponents)
522   Если (bBResult)
524     Вызывает ResultToken.MergeMatchingSearchComponents(ContextHelperB.MatchingSearchComponents)
527 Возвращает ResultToken
```

<a id="sym-739212"></a>

## FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps::__anondcbb7ce60a02

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 532 · function

```
FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps::__anondcbb7ce60a02(const TextFilterExpressionParser::FTextToken& A, bool B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 532–548

```
531 Захват лямбды — [this]
533 Объявляет — FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable);
534 Объявляет — bool bAResult = A.EvaluateAsBasicStringExpression(&ContextHelper);
535 Объявляет — bool bResult = bAResult || B;
537 Объявляет — FFiBToken ResultToken(bResult);
538 Если (bResult)
540   Вызывает ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FRigVMImaginaryFiBData*>(InContext))
542   Если (bAResult)
544     Вызывает ResultToken.MergeMatchingSearchComponents(ContextHelper.MatchingSearchComponents)
547 Возвращает ResultToken
```

<a id="sym-739213"></a>

## FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps::__anondcbb7ce60b02

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 552 · function

```
FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps::__anondcbb7ce60b02(bool A, const TextFilterExpressionParser::FTextToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 552–568

```
551 Захват лямбды — [this]
553 Объявляет — FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable);
554 Объявляет — bool bBResult = B.EvaluateAsBasicStringExpression(&ContextHelper);
555 Объявляет — bool bResult = A || bBResult;
557 Объявляет — FFiBToken ResultToken(bResult);
558 Если (bResult)
560   Вызывает ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FRigVMImaginaryFiBData*>(InContext))
562   Если (bBResult)
564     Вызывает ResultToken.MergeMatchingSearchComponents(ContextHelper.MatchingSearchComponents)
567 Возвращает ResultToken
```

<a id="sym-739214"></a>

## FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps::__anondcbb7ce60c02

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 572 · function

```
FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps::__anondcbb7ce60c02(bool A, bool B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 572–574

```
571 Захват лямбды — [this]
573 Возвращает A || B
```

<a id="sym-739215"></a>

## FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps::__anondcbb7ce60d02

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 579 · function

```
FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps::__anondcbb7ce60d02(const FFiBToken& A, const FFiBToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 579–593

```
578 Захват лямбды — []
580 Объявляет — bool bResult = A.bValue || B.bValue;
581 Объявляет — FFiBToken ResultToken(bResult);
583 Если (A.bValue)
585   Вызывает ResultToken.CombineToken(A)
588 Если (B.bValue)
590   Вызывает ResultToken.CombineToken(B)
592 Возвращает ResultToken
```

<a id="sym-739216"></a>

## FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps::__anondcbb7ce60e02

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 596 · function

```
FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps::__anondcbb7ce60e02(const FFiBToken& A, bool B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 596–609

```
595 Захват лямбды — []
597 Объявляет — bool bResult = A.bValue || B;
599 Объявляет — FFiBToken ResultToken(bResult);
600 Если (A.bValue)
602   Вызывает ResultToken.CombineToken(A)
604 Если (B)
606   Вызывает ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FRigVMImaginaryFiBData*>(InContext))
608 Возвращает ResultToken
```

<a id="sym-739217"></a>

## FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps::__anondcbb7ce60f02

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 612 · function

```
FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps::__anondcbb7ce60f02(bool A, const FFiBToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 612–626

```
611 Захват лямбды — []
613 Объявляет — bool bResult = A || B.bValue;
615 Объявляет — FFiBToken ResultToken(bResult);
617 Если (A)
619   Вызывает ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FRigVMImaginaryFiBData*>(InContext))
621 Если (B.bValue)
623   Вызывает ResultToken.CombineToken(B)
625 Возвращает ResultToken
```

<a id="sym-739218"></a>

## FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps::__anondcbb7ce61002

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 629 · function

```
FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps::__anondcbb7ce61002(const FFiBToken& A, TextFilterExpressionParser::FTextToken B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 629–644

```
628 Захват лямбды — [this]
630 Объявляет — FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable);
631 Объявляет — bool bBResult = B.EvaluateAsBasicStringExpression(&ContextHelper);
632 Объявляет — bool bResult = A.bValue || bBResult;
633 Объявляет — FFiBToken ResultToken(bResult);
634 Если (A.bValue)
636   Вызывает ResultToken.CombineToken(A)
638 Если (bBResult)
640   Вызывает ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FRigVMImaginaryFiBData*>(InContext))
641   Вызывает ResultToken.MergeMatchingSearchComponents(ContextHelper.MatchingSearchComponents)
643 Возвращает ResultToken
```

<a id="sym-739219"></a>

## FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps::__anondcbb7ce61102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 647 · function

```
FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps::__anondcbb7ce61102(TextFilterExpressionParser::FTextToken A, const FFiBToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 647–663

```
646 Захват лямбды — [this]
648 Объявляет — FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable);
649 Объявляет — bool bAResult = A.EvaluateAsBasicStringExpression(&ContextHelper);
650 Объявляет — bool bResult = bAResult || B.bValue;
651 Объявляет — FFiBToken ResultToken(bResult);
653 Если (bAResult)
655   Вызывает ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FRigVMImaginaryFiBData*>(InContext))
656   Вызывает ResultToken.MergeMatchingSearchComponents(ContextHelper.MatchingSearchComponents)
658 Если (B.bValue)
660   Вызывает ResultToken.CombineToken(B)
662 Возвращает ResultToken
```

<a id="sym-739220"></a>

## FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 666 · function

```
void FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps()
```

AST · строки 666–801

```
668 Объявляет — using namespace TextFilterExpressionParser;
671 Вызывает JumpTable.MapBinary<FAnd>( [this](const TextFilterExpressionParser::FTextToken& A, const TextFilterExpressionParser::FTextToken& B, const ITextFilterExpressionContext* InContext) { FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable); bool bResult = A.EvaluateAsBasicStringExpression(&ContextHelper) && B.EvaluateAsBasicStringExpression(&ContextHelper); FFiBToken ResultToken(bResult); if (bResult) { ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FRigVMImaginaryFiBData*>(InContext)); ResultToken.MergeMatchingSearchComponents(ContextHelper.MatchingSearchComponents); } return ResultToken; })
686 Вызывает JumpTable.MapBinary<FAnd>( [this](const TextFilterExpressionParser::FTextToken& A, bool B, const ITextFilterExpressionContext* InContext) { FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable); bool bResult = A.EvaluateAsBasicStringExpression(&ContextHelper) && B; FFiBToken ResultToken(bResult); if (bResult) { ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FRigVMImaginaryFiBData*>(InContext)); ResultToken.MergeMatchingSearchComponents(ContextHelper.MatchingSearchComponents); } return ResultToken; })
701 Вызывает JumpTable.MapBinary<FAnd>( [this](bool A, const TextFilterExpressionParser::FTextToken& B, const ITextFilterExpressionContext* InContext) { FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable); bool bResult = A && B.EvaluateAsBasicStringExpression(&ContextHelper); FFiBToken ResultToken(bResult); if (bResult) { ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FRigVMImaginaryFiBData*>(InContext)); ResultToken.MergeMatchingSearchComponents(ContextHelper.MatchingSearchComponents); } return ResultToken; })
716 Вызывает JumpTable.MapBinary<FAnd>( [](bool A, bool B, const ITextFilterExpressionContext* InContext) { return A && B; })
723 Вызывает JumpTable.MapBinary<FAnd>( [](const FFiBToken& A, const FFiBToken& B, const ITextFilterExpressionContext* InContext) { bool bResult = A.bValue && B.bValue; FFiBToken ResultToken(bResult); if (bResult) { ResultToken.CombineToken(A); ResultToken.CombineToken(B); } return ResultToken; })
735 Вызывает JumpTable.MapBinary<FAnd>( [](const FFiBToken& A, bool B, const ITextFilterExpressionContext* InContext) { bool bResult = A.bValue && B; FFiBToken ResultToken(bResult); if (bResult) { ResultToken.CombineToken(A); } if (B) { ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FRigVMImaginaryFiBData*>(InContext)); } return ResultToken; })
750 Вызывает JumpTable.MapBinary<FAnd>( [](bool A, const FFiBToken& B, const ITextFilterExpressionContext* InContext) { bool bResult = A && B.bValue; FFiBToken ResultToken(bResult); if (A) { ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FRigVMImaginaryFiBData*>(InContext)); } if (bResult) { ResultToken.CombineToken(B); } return ResultToken; })
765 Вызывает JumpTable.MapBinary<FAnd>( [this](const FFiBToken& A, TextFilterExpressionParser::FTextToken B, const ITextFilterExpressionContext* InContext) { FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable); bool bBResult = B.EvaluateAsBasicStringExpression(&ContextHelper); bool bResult = A.bValue && bBResult; FFiBToken ResultToken(bResult); if (bResult) { ResultToken.CombineToken(A); } if (bBResult) { ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FRigVMImaginaryFiBData*>(InContext)); ResultToken.MergeMatchingSearchComponents(ContextHelper.MatchingSearchComponents); } return ResultToken; })
783 Вызывает JumpTable.MapBinary<FAnd>( [this](TextFilterExpressionParser::FTextToken A, const FFiBToken& B, const ITextFilterExpressionContext* InContext) { FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable); bool bAResult = A.EvaluateAsBasicStringExpression(&ContextHelper); bool bResult = bAResult && B.bValue; FFiBToken ResultToken(bResult); if (bAResult) { ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FRigVMImaginaryFiBData*>(InContext)); ResultToken.MergeMatchingSearchComponents(ContextHelper.MatchingSearchComponents); } if (bResult) { ResultToken.CombineToken(B); } return ResultToken; })
```

<a id="sym-739221"></a>

## FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps::__anondcbb7ce61202

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 673 · function

```
FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps::__anondcbb7ce61202(const TextFilterExpressionParser::FTextToken& A, const TextFilterExpressionParser::FTextToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 673–684

```
672 Захват лямбды — [this]
674 Объявляет — FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable);
675 Объявляет — bool bResult = A.EvaluateAsBasicStringExpression(&ContextHelper) && B.EvaluateAsBasicStringExpression(&ContextHelper);
677 Объявляет — FFiBToken ResultToken(bResult);
678 Если (bResult)
680   Вызывает ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FRigVMImaginaryFiBData*>(InContext))
681   Вызывает ResultToken.MergeMatchingSearchComponents(ContextHelper.MatchingSearchComponents)
683 Возвращает ResultToken
```

<a id="sym-739222"></a>

## FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps::__anondcbb7ce61302

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 688 · function

```
FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps::__anondcbb7ce61302(const TextFilterExpressionParser::FTextToken& A, bool B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 688–699

```
687 Захват лямбды — [this]
689 Объявляет — FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable);
690 Объявляет — bool bResult = A.EvaluateAsBasicStringExpression(&ContextHelper) && B;
692 Объявляет — FFiBToken ResultToken(bResult);
693 Если (bResult)
695   Вызывает ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FRigVMImaginaryFiBData*>(InContext))
696   Вызывает ResultToken.MergeMatchingSearchComponents(ContextHelper.MatchingSearchComponents)
698 Возвращает ResultToken
```

<a id="sym-739223"></a>

## FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps::__anondcbb7ce61402

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 703 · function

```
FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps::__anondcbb7ce61402(bool A, const TextFilterExpressionParser::FTextToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 703–714

```
702 Захват лямбды — [this]
704 Объявляет — FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable);
705 Объявляет — bool bResult = A && B.EvaluateAsBasicStringExpression(&ContextHelper);
707 Объявляет — FFiBToken ResultToken(bResult);
708 Если (bResult)
710   Вызывает ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FRigVMImaginaryFiBData*>(InContext))
711   Вызывает ResultToken.MergeMatchingSearchComponents(ContextHelper.MatchingSearchComponents)
713 Возвращает ResultToken
```

<a id="sym-739224"></a>

## FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps::__anondcbb7ce61502

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 718 · function

```
FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps::__anondcbb7ce61502(bool A, bool B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 718–720

```
717 Захват лямбды — []
719 Возвращает A && B
```

<a id="sym-739225"></a>

## FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps::__anondcbb7ce61602

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 725 · function

```
FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps::__anondcbb7ce61602(const FFiBToken& A, const FFiBToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 725–734

```
724 Захват лямбды — []
726 Объявляет — bool bResult = A.bValue && B.bValue;
727 Объявляет — FFiBToken ResultToken(bResult);
728 Если (bResult)
730   Вызывает ResultToken.CombineToken(A)
731   Вызывает ResultToken.CombineToken(B)
733 Возвращает ResultToken
```

<a id="sym-739226"></a>

## FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps::__anondcbb7ce61702

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 737 · function

```
FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps::__anondcbb7ce61702(const FFiBToken& A, bool B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 737–749

```
736 Захват лямбды — []
738 Объявляет — bool bResult = A.bValue && B;
739 Объявляет — FFiBToken ResultToken(bResult);
740 Если (bResult)
742   Вызывает ResultToken.CombineToken(A)
744 Если (B)
746   Вызывает ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FRigVMImaginaryFiBData*>(InContext))
748 Возвращает ResultToken
```

<a id="sym-739227"></a>

## FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps::__anondcbb7ce61802

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 752 · function

```
FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps::__anondcbb7ce61802(bool A, const FFiBToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 752–764

```
751 Захват лямбды — []
753 Объявляет — bool bResult = A && B.bValue;
754 Объявляет — FFiBToken ResultToken(bResult);
755 Если (A)
757   Вызывает ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FRigVMImaginaryFiBData*>(InContext))
759 Если (bResult)
761   Вызывает ResultToken.CombineToken(B)
763 Возвращает ResultToken
```

<a id="sym-739228"></a>

## FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps::__anondcbb7ce61902

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 767 · function

```
FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps::__anondcbb7ce61902(const FFiBToken& A, TextFilterExpressionParser::FTextToken B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 767–782

```
766 Захват лямбды — [this]
768 Объявляет — FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable);
769 Объявляет — bool bBResult = B.EvaluateAsBasicStringExpression(&ContextHelper);
770 Объявляет — bool bResult = A.bValue && bBResult;
771 Объявляет — FFiBToken ResultToken(bResult);
772 Если (bResult)
774   Вызывает ResultToken.CombineToken(A)
776 Если (bBResult)
778   Вызывает ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FRigVMImaginaryFiBData*>(InContext))
779   Вызывает ResultToken.MergeMatchingSearchComponents(ContextHelper.MatchingSearchComponents)
781 Возвращает ResultToken
```

<a id="sym-739229"></a>

## FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps::__anondcbb7ce61a02

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 785 · function

```
FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps::__anondcbb7ce61a02(TextFilterExpressionParser::FTextToken A, const FFiBToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 785–800

```
784 Захват лямбды — [this]
786 Объявляет — FFiBContextHelper ContextHelper(SearchInstance->CurrentSearchable);
787 Объявляет — bool bAResult = A.EvaluateAsBasicStringExpression(&ContextHelper);
788 Объявляет — bool bResult = bAResult && B.bValue;
789 Объявляет — FFiBToken ResultToken(bResult);
790 Если (bAResult)
792   Вызывает ResultToken.MatchesSearchQuery.AddUnique(static_cast<const FRigVMImaginaryFiBData*>(InContext))
793   Вызывает ResultToken.MergeMatchingSearchComponents(ContextHelper.MatchingSearchComponents)
795 Если (bResult)
797   Вызывает ResultToken.CombineToken(B)
799 Возвращает ResultToken
```

<a id="sym-739230"></a>

## FFindInBlueprintExpressionEvaluator::ConstructExpressionParser

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 803 · function

```
void FFindInBlueprintExpressionEvaluator::ConstructExpressionParser()
```

AST · строки 803–828

```
805 Вызывает SetupGrammar()
806 Вызывает MapBasicJumps()
807 Вызывает MapOrBinaryJumps()
808 Вызывает MapAndBinaryJumps()
810 Объявляет — using namespace TextFilterExpressionParser;
812 Вызывает JumpTable.MapBinary<TextFilterExpressionParser::FFunction>( [this](const TextFilterExpressionParser::FTextToken& A, const TextFilterExpressionParser::FTextToken& B, const ITextFilterExpressionContext* InContext) { bool bResult = false; if (FTokenFunctionHandler* FunctionCallback = TokenFunctionHandlers.Find(A.GetString().AsString())) { bResult = FunctionCallback->Execute(B.GetString()); } else { bResult = DefaultFunctionHandler.Execute(A.GetString(), B.GetString()); } FFiBToken Result(bResult, SearchInstance->LastFunctionResultMatchesSearchQuery); Result.MatchingSearchComponents = SearchInstance->LastFunctionMatchingSearchComponents; return Result; })
```

<a id="sym-739231"></a>

## FFindInBlueprintExpressionEvaluator::ConstructExpressionParser::__anondcbb7ce61b02

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.cpp, строка 814 · function

```
FFindInBlueprintExpressionEvaluator::ConstructExpressionParser::__anondcbb7ce61b02(const TextFilterExpressionParser::FTextToken& A, const TextFilterExpressionParser::FTextToken& B, const ITextFilterExpressionContext* InContext)
```

Лямбда AST · строки 814–827

```
813 Захват лямбды — [this]
815 Объявляет — bool bResult = false;
816 Если (FTokenFunctionHandler* FunctionCallback = TokenFunctionHandlers.Find(A.GetString().AsString()))
818   Записывает в bResult значение FunctionCallback->Execute(B.GetString())
820 Иначе
822   Записывает в bResult значение DefaultFunctionHandler.Execute(A.GetString(), B.GetString())
824 Объявляет — FFiBToken Result(bResult, SearchInstance->LastFunctionResultMatchesSearchQuery);
825 Записывает в Result.MatchingSearchComponents значение SearchInstance->LastFunctionMatchingSearchComponents
826 Возвращает Result
```

<a id="sym-739232"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.h, строка 23 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FTokenDefaultFunctionHandler,const FTextFilterString &,const FTextFilterString &)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FTokenDefaultFunctionHandler,const FTextFilterString &,const FTextFilterString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-739233"></a>

## FFindInBlueprintExpressionEvaluator::FFindInBlueprintExpressionEvaluator

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.h, строка 30 · function

```
FFindInBlueprintExpressionEvaluator::FFindInBlueprintExpressionEvaluator(const ETextFilterExpressionEvaluatorMode InMode,FRigVMFiBSearchInstance * InSearchInstance)
```

AST · строки 30–35

```
31 Инициализирует — : FTextFilterExpressionEvaluator(InMode) , SearchInstance(InSearchInstance)
34 Вызывает ConstructExpressionParser()
```

<a id="sym-739234"></a>

## FFindInBlueprintExpressionEvaluator::SetDefaultFunctionHandler

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.h, строка 38 · function

```
void FFindInBlueprintExpressionEvaluator::SetDefaultFunctionHandler(FTokenDefaultFunctionHandler InFunctionHandler)
```

Выполняет присваивание DefaultFunctionHandler из InFunctionHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–41

```
40 Записывает в DefaultFunctionHandler значение InFunctionHandler
```

<a id="sym-739235"></a>

## FFindInBlueprintExpressionEvaluator::ConstructExpressionParser

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.h, строка 45 · prototype

```
void FFindInBlueprintExpressionEvaluator::ConstructExpressionParser()
```

[Разбор связанной реализации](symbols-0740.md#sym-739230)

Комментарий исходника

```
FTextFilterExpressionEvaluator Interface
```

<a id="sym-739236"></a>

## FFindInBlueprintExpressionEvaluator::EvaluateCompiledExpression

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.h, строка 46 · prototype

```
bool FFindInBlueprintExpressionEvaluator::EvaluateCompiledExpression(const ExpressionParser::CompileResultType & InCompiledResult,const ITextFilterExpressionContext & InContext,FText * OutErrorText) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739200)

<a id="sym-739237"></a>

## FFindInBlueprintExpressionEvaluator::MapBasicJumps

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.h, строка 50 · prototype

```
void FFindInBlueprintExpressionEvaluator::MapBasicJumps()
```

[Разбор связанной реализации](symbols-0740.md#sym-739201)

Комментарий исходника

```
Helper function to make a mapping of all basic jump operations
```

<a id="sym-739238"></a>

## FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.h, строка 53 · prototype

```
void FFindInBlueprintExpressionEvaluator::MapOrBinaryJumps()
```

[Разбор связанной реализации](symbols-0740.md#sym-739210)

Комментарий исходника

```
Helper function to make a mapping of all "Or" binary jump operations
```

<a id="sym-739239"></a>

## FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.h, строка 56 · prototype

```
void FFindInBlueprintExpressionEvaluator::MapAndBinaryJumps()
```

[Разбор связанной реализации](symbols-0740.md#sym-739220)

Комментарий исходника

```
Helper function to make a mapping of all "And" binary jump operations
```

<a id="sym-739240"></a>

## FRigVMFiBSearchInstance::StartSearchQuery

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.h, строка 77 · prototype

```
FRigVMSearchResult FRigVMFiBSearchInstance::StartSearchQuery(const FString & InSearchString,FRigVMImaginaryFiBDataSharedPtr InImaginaryBlueprintRoot)
```

[Разбор связанной реализации](symbols-0740.md#sym-739191)

Комментарий исходника

```
Starts a search query given a string and an imaginary Blueprint

@param InSearchString				The string to search using
@param InImaginaryBlueprintRoot		The imaginary Blueprint to search through
@return								Search result shared pointer, can be used for display in the search results window
```

<a id="sym-739241"></a>

## FRigVMFiBSearchInstance::MakeSearchQuery

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.h, строка 85 · prototype

```
void FRigVMFiBSearchInstance::MakeSearchQuery(const FString & InSearchString,FRigVMImaginaryFiBDataSharedPtr InImaginaryBlueprintRoot)
```

[Разбор связанной реализации](symbols-0740.md#sym-739192)

Комментарий исходника

```
Starts a search query given a string and an imaginary Blueprint

@param InSearchString				The string to search using
@param InImaginaryBlueprintRoot		The imaginary Blueprint to search through
```

<a id="sym-739242"></a>

## FRigVMFiBSearchInstance::DoSearchQuery

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.h, строка 94 · prototype

```
bool FRigVMFiBSearchInstance::DoSearchQuery(const FString & InSearchString,bool bInComplete=true)
```

[Разбор связанной реализации](symbols-0740.md#sym-739194)

Комментарий исходника

```
Runs a search query on any pending imaginary data

@param InSearchString		The string to search using
@param bInComplete			TRUE if a complete search of all child items should also be done, this should be FALSE when you only want to compare the string against the immediate items and not their children
@return						TRUE if the search was successful.
```

<a id="sym-739243"></a>

## FRigVMFiBSearchInstance::BuildFunctionTargets

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.h, строка 103 · prototype

```
void FRigVMFiBSearchInstance::BuildFunctionTargets(FRigVMImaginaryFiBDataSharedPtr InRootData,ERigVMSearchQueryFilter InSearchQueryFilter,TArray<FRigVMImaginaryFiBDataWeakPtr> & OutTargetPendingSearchables)
```

[Разбор связанной реализации](symbols-0740.md#sym-739196)

Комментарий исходника

```
Builds a list of imaginary items that can be targeted by a function

@param InRootData						Item to find the child imaginary data that can have be sub-searched for the function
@param InSearchQueryFilter				A filter to decide if the imaginary item is compatible with the function
@param OutTargetPendingSearchables		List of pending imaginary items that will be sub-searched, this gets filled out by the function
```

<a id="sym-739244"></a>

## FRigVMFiBSearchInstance::BuildFunctionTargetsByName

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.h, строка 112 · prototype

```
void FRigVMFiBSearchInstance::BuildFunctionTargetsByName(FRigVMImaginaryFiBDataSharedPtr InRootData,FString InTagName,TArray<FRigVMImaginaryFiBDataWeakPtr> & OutTargetPendingSearchables)
```

[Разбор связанной реализации](symbols-0740.md#sym-739197)

Комментарий исходника

```
Builds a list of imaginary items, using their names, that can be targeted by a function

@param InRootData						Item to find the child imaginary data that can have be sub-searched for the function
@param InTagName							The name of objects to find
@param OutTargetPendingSearchables		List of pending imaginary items that will be sub-searched, this gets filled out by the function
```

<a id="sym-739245"></a>

## FRigVMFiBSearchInstance::OnFilterFunction

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.h, строка 121 · prototype

```
bool FRigVMFiBSearchInstance::OnFilterFunction(const FTextFilterString & A,ERigVMSearchQueryFilter InSearchQueryFilter)
```

[Разбор связанной реализации](symbols-0740.md#sym-739198)

Комментарий исходника

```
Callback when a function is called by the evaluator

@param InParameterString		The parameter string to sub-search using
@param InSearchQueryFilter	Effectively this is the function being called, the filter is used to determine if the current item can have the function called on it and whether it's sub items can have it called on them
@return						TRUE if the function was successful at finding valid results
```

<a id="sym-739246"></a>

## FRigVMFiBSearchInstance::OnFilterDefaultFunction

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.h, строка 130 · prototype

```
bool FRigVMFiBSearchInstance::OnFilterDefaultFunction(const FTextFilterString & InFunctionName,const FTextFilterString & InFunctionParams)
```

[Разбор связанной реализации](symbols-0740.md#sym-739199)

Комментарий исходника

```
Callback when a default/generic function is called by the evaluator

@param InFunctionName		The function name to call, will query for sub-objects with this name to do a sub-search on
@param InFunctionParams		The parameter string to sub-search using
@return						TRUE if the function was successful at finding valid results
```

<a id="sym-739247"></a>

## FRigVMFiBSearchInstance::CreateFilteredResultsListFromTree

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.h, строка 133 · prototype

```
void FRigVMFiBSearchInstance::CreateFilteredResultsListFromTree(ERigVMSearchQueryFilter InSearchQueryFilter,TArray<FRigVMImaginaryFiBDataSharedPtr> & InOutValidSearchResults)
```

[Разбор связанной реализации](symbols-0740.md#sym-739195)

Комментарий исходника

```
Builds a list of search results in their imaginary data form, filtered by an object type
```

<a id="sym-739248"></a>

## FRigVMFiBSearchInstance::GetSearchResults

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFiBSearchInstance.h, строка 136 · prototype

```
FRigVMSearchResult FRigVMFiBSearchInstance::GetSearchResults(FRigVMImaginaryFiBDataSharedPtr InImaginaryBlueprintRoot)
```

[Разбор связанной реализации](symbols-0740.md#sym-739193)

Комментарий исходника

```
Helper function to return search results given an imaginary Blueprint root
```

<a id="sym-739249"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 67 · prototype

```
DEFINE_LOG_CATEGORY(LogRigVMFindInBlueprint)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-739250"></a>

## CSV_DEFINE_CATEGORY

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 68 · prototype

```
CSV_DEFINE_CATEGORY(RigVMFindInBlueprint,false)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-739251"></a>

## GetAssetObject

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 130 · function

```
UObject * GetAssetObject(UObject * InObject)
```

AST · строки 130–138

```
132 Объявляет — UObject* AssetObject = InObject;
133 Цикл с условием — while (AssetObject && !AssetObject->GetOuter()->IsA<UPackage>())
135   Записывает в AssetObject значение AssetObject->GetOuter()
137 Возвращает AssetObject
```

<a id="sym-739252"></a>

## FRigVMStreamSearch::FRigVMStreamSearch

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 153 · function

```
FRigVMStreamSearch::FRigVMStreamSearch(const FString & InSearchValue,const FRigVMStreamSearchOptions & InSearchOptions)
```

AST · строки 153–166

```
154 Инициализирует — : SearchValue(InSearchValue) , SearchOptions(InSearchOptions) , BlueprintCountBelowVersion(0) , bThreadCompleted(false) , StopTaskCounter(0)
161 Объявляет — static int32 GlobalSearchCounter = 0;
162 Записывает в SearchId значение GlobalSearchCounter++
165 Записывает в Thread значение TUniquePtr<FRunnableThread>(FRunnableThread::Create( this, *FString::Printf(TEXT("FRigVMStreamSearch_%d"), SearchId), 0, TPri_BelowNormal ))
```

<a id="sym-739253"></a>

## FRigVMStreamSearch::Init

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 168 · function

```
bool FRigVMStreamSearch::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 168–171

```
170 Возвращает true
```

<a id="sym-739254"></a>

## FRigVMStreamSearch::Run

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 173 · function

```
uint32 FRigVMStreamSearch::Run()
```

AST · строки 173–227

```
175 Объявляет — const double StartTime = FPlatformTime::Seconds();
176 Вызывает CSV_EVENT(RigVMFindInBlueprint, TEXT("FRigVMStreamSearch_%d START"), SearchId)
178 Вызывает FRigVMFindInBlueprintSearchManager::Get().BeginSearchQuery(this)
180 Объявляет — TFunction<void(const FRigVMSearchResult&)> OnResultReady = [this](const FRigVMSearchResult& Result) { FScopeLock ScopeLock(&SearchCriticalSection); ItemsFound.Add(Result); };
186 Объявляет — FRigVMSearchData QueryResult;
187 Цикл с условием — while (FRigVMFindInBlueprintSearchManager::Get().ContinueSearchQuery(this, QueryResult))
189   Если (QueryResult.ImaginaryBlueprint.IsValid())
192     Если (QueryResult.VersionInfo.FiBDataVersion < SearchOptions.MinimiumVersionRequirement)
194       Операция — ++BlueprintCountBelowVersion
197     Объявляет — TSharedPtr< FRigVMFiBSearchInstance > SearchInstance(new FRigVMFiBSearchInstance);
198     Объявляет — FRigVMSearchResult SearchResult;
199     Если (SearchOptions.ImaginaryDataFilter != ERigVMSearchQueryFilter::RigVMAllFilter)
201       Вызывает SearchInstance->MakeSearchQuery(*SearchValue, QueryResult.ImaginaryBlueprint)
202       Вызывает SearchInstance->CreateFilteredResultsListFromTree(SearchOptions.ImaginaryDataFilter, FilteredImaginaryResults)
203       Записывает в SearchResult значение SearchInstance->GetSearchResults(QueryResult.ImaginaryBlueprint)
205     Иначе
207       Записывает в SearchResult значение SearchInstance->StartSearchQuery(*SearchValue, QueryResult.ImaginaryBlueprint)
211     Если (SearchResult.IsValid() && SearchResult->Children.Num() != 0)
213       Вызывает OnResultReady(SearchResult)
219 Вызывает FRigVMFindInBlueprintSearchManager::Get().EnsureSearchQueryEnds(this)
221 Записывает в bThreadCompleted значение true
223 Вызывает CSV_EVENT(RigVMFindInBlueprint, TEXT("FRigVMStreamSearch_%d END"), SearchId)
224 Вызывает UE_LOGF(LogRigVMFindInBlueprint, Log, "Search completed in %0.2f seconds.", FPlatformTime::Seconds() - StartTime)
226 Возвращает 0
```

<a id="sym-739255"></a>

## FRigVMStreamSearch::Run::__anonf8a922720102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 180 · function

```
FRigVMStreamSearch::Run::__anonf8a922720102(const FRigVMSearchResult& Result)
```

Лямбда AST · строки 180–183

```
180 Захват лямбды — [this]
181 Объявляет — FScopeLock ScopeLock(&SearchCriticalSection);
182 Вызывает ItemsFound.Add(Result)
```

<a id="sym-739256"></a>

## FRigVMStreamSearch::Stop

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 229 · function

```
void FRigVMStreamSearch::Stop()
```

Передаёт управление StopTaskCounter.Increment без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 229–232

```
231 Вызывает StopTaskCounter.Increment()
```

<a id="sym-739257"></a>

## FRigVMStreamSearch::Exit

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 234 · function

```
void FRigVMStreamSearch::Exit()
```

AST · строки 234–237

```
235 Пустое тело функции.
```

<a id="sym-739258"></a>

## FRigVMStreamSearch::EnsureCompletion

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 239 · function

```
void FRigVMStreamSearch::EnsureCompletion()
```

AST · строки 239–262

```
242 Объявляет — FScopeLock CritSectionLock(&SearchCriticalSection);
243 Вызывает ItemsFound.Empty()
247 Вызывает Stop()
250 Цикл с условием — while (!IsComplete())
254   Вызывает FTaskGraphInterface::Get().ProcessThreadUntilIdle(FTaskGraphInterface::Get().GetCurrentThreadIfKnown())
257   Вызывает FPlatformProcess::Sleep(0.1f)
261 Вызывает Thread->WaitForCompletion()
```

<a id="sym-739259"></a>

## FRigVMStreamSearch::IsComplete

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 264 · function

```
bool FRigVMStreamSearch::IsComplete() const
```

AST · строки 264–267

```
266 Возвращает bThreadCompleted
```

<a id="sym-739260"></a>

## FRigVMStreamSearch::WasStopped

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 269 · function

```
bool FRigVMStreamSearch::WasStopped() const
```

AST · строки 269–272

```
271 Возвращает StopTaskCounter.GetValue() > 0
```

<a id="sym-739261"></a>

## FRigVMStreamSearch::GetFilteredItems

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 274 · function

```
void FRigVMStreamSearch::GetFilteredItems(TArray<FRigVMSearchResult> & OutItemsFound)
```

AST · строки 274–279

```
276 Объявляет — FScopeLock ScopeLock(&SearchCriticalSection);
277 Вызывает OutItemsFound.Append(ItemsFound)
278 Вызывает ItemsFound.Empty()
```

<a id="sym-739262"></a>

## FRigVMStreamSearch::GetPercentComplete

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 281 · function

```
float FRigVMStreamSearch::GetPercentComplete() const
```

AST · строки 281–284

```
283 Возвращает FRigVMFindInBlueprintSearchManager::Get().GetPercentComplete(this)
```

<a id="sym-739263"></a>

## FRigVMStreamSearch::GetFilteredImaginaryResults

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 286 · function

```
void FRigVMStreamSearch::GetFilteredImaginaryResults(TArray<FRigVMImaginaryFiBDataSharedPtr> & OutFilteredImaginaryResults)
```

AST · строки 286–289

```
288 Записывает в OutFilteredImaginaryResults значение MoveTemp(FilteredImaginaryResults)
```

<a id="sym-739264"></a>

## FTemporarilyUseFriendlyNodeTitles::FTemporarilyUseFriendlyNodeTitles

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 294 · function

```
FTemporarilyUseFriendlyNodeTitles::FTemporarilyUseFriendlyNodeTitles()
```

AST · строки 294–303

```
296 Объявляет — UEditorStyleSettings* EditorSettings = GetMutableDefault<UEditorStyleSettings>();
299 Записывает в bCacheShowFriendlyNames значение EditorSettings->bShowFriendlyNames
301 Записывает в EditorSettings->bShowFriendlyNames значение true
302 Вызывает ForceVisualizationCacheClear()
```

<a id="sym-739265"></a>

## FTemporarilyUseFriendlyNodeTitles::~FTemporarilyUseFriendlyNodeTitles

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 305 · function

```
FTemporarilyUseFriendlyNodeTitles::~FTemporarilyUseFriendlyNodeTitles()
```

AST · строки 305–310

```
307 Объявляет — UEditorStyleSettings* EditorSettings = GetMutableDefault<UEditorStyleSettings>();
308 Записывает в EditorSettings->bShowFriendlyNames значение bCacheShowFriendlyNames
309 Вызывает ForceVisualizationCacheClear()
```

<a id="sym-739266"></a>

## FTemporarilyUseFriendlyNodeTitles::ForceVisualizationCacheClear

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 313 · function

```
void FTemporarilyUseFriendlyNodeTitles::ForceVisualizationCacheClear()
```

AST · строки 313–324

```
316 Если (!bCacheShowFriendlyNames)
319   Цикл — for ( TObjectIterator<UEdGraphSchema> SchemaIt(RF_NoFlags); SchemaIt; ++SchemaIt)
321     Вызывает SchemaIt->ForceVisualizationCacheClear()
```

<a id="sym-739267"></a>

## FiBSerializationHelpers::Serialize

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 343 · function

```
const FString FiBSerializationHelpers::Serialize(Type & InValue,bool bInIncludeSize)
```

AST · строки 343–363

```
345 Объявляет — TArray<uint8> SerializedData;
346 Объявляет — FMemoryWriter Ar(SerializedData);
348 Операция — Ar << InValue
349 Вызывает Ar.Close()
350 Объявляет — FString Result = BytesToString(SerializedData.GetData(), SerializedData.Num());
353 Если (bInIncludeSize)
355   Вызывает SerializedData.Empty()
356   Объявляет — FMemoryWriter ArWithLength(SerializedData);
357   Объявляет — int32 Length = Result.Len();
358   Операция — ArWithLength << Length
360   Записывает в Result значение BytesToString(SerializedData.GetData(), SerializedData.Num()) + Result
362 Возвращает Result
```

<a id="sym-739268"></a>

## FiBSerializationHelpers::DecodeFromStream

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 366 · function

```
void FiBSerializationHelpers::DecodeFromStream(FBufferReader & InStream,int32 InBytes,TArray<uint8> & OutDerivedData)
```

AST · строки 366–378

```
369 Объявляет — FString SizeOfDataAsHex;
370 Вызывает SizeOfDataAsHex.GetCharArray().AddUninitialized(InBytes + 1)
371 Записывает в SizeOfDataAsHex.GetCharArray()[InBytes] значение TEXT('\0')
372 Вызывает InStream.Serialize((char*)SizeOfDataAsHex.GetCharArray().GetData(), sizeof(TCHAR) * InBytes)
375 Вызывает OutDerivedData.Empty()
376 Вызывает OutDerivedData.AddUninitialized(InBytes)
377 Вызывает StringToBytes(SizeOfDataAsHex, OutDerivedData.GetData(), InBytes)
```

<a id="sym-739269"></a>

## FiBSerializationHelpers::Deserialize

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 382 · function

```
Type FiBSerializationHelpers::Deserialize(FBufferReader & InStream)
```

AST · строки 382–393

```
384 Объявляет — TArray<uint8> DerivedData;
385 Вызывает DecodeFromStream(InStream, sizeof(Type), DerivedData)
387 Объявляет — FMemoryReader SizeOfDataAr(DerivedData);
388 Вызывает SizeOfDataAr.SetCustomVersions(InStream.GetCustomVersions())
390 Объявляет — Type ReturnValue;
391 Операция — SizeOfDataAr << ReturnValue
392 Возвращает ReturnValue
```

<a id="sym-739270"></a>

## FiBSerializationHelpers::Deserialize

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 397 · function

```
Type FiBSerializationHelpers::Deserialize(FBufferReader & InStream,int32 InBytes)
```

AST · строки 397–408

```
399 Объявляет — TArray<uint8> DerivedData;
400 Вызывает DecodeFromStream(InStream, InBytes, DerivedData)
402 Объявляет — FMemoryReader SizeOfDataAr(DerivedData);
403 Вызывает SizeOfDataAr.SetCustomVersions(InStream.GetCustomVersions())
405 Объявляет — Type ReturnValue;
406 Операция — SizeOfDataAr << ReturnValue
407 Возвращает ReturnValue
```

<a id="sym-739271"></a>

## FiBSerializationHelpers::ValidateSearchDataVersionInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 411 · function

```
bool FiBSerializationHelpers::ValidateSearchDataVersionInfo(const FRigVMSearchDataVersionInfo & InVersionInfo)
```

AST · строки 411–414

```
413 Возвращает InVersionInfo.FiBDataVersion != ERigVMFiBVersion::RIGVM_FIB_VER_NONE && InVersionInfo.EditorObjectVersion >= 0
```

<a id="sym-739272"></a>

## FiBSerializationHelpers::ValidateSearchDataVersionInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 417 · function

```
bool FiBSerializationHelpers::ValidateSearchDataVersionInfo(const FString & InAssetPath,const FString & InFiBData,FRigVMSearchDataVersionInfo & InOutVersionInfo)
```

AST · строки 417–460

```
419 Вызывает CSV_SCOPED_TIMING_STAT(RigVMFindInBlueprint, ValidateSearchDataVersionInfo)
421 Если (InOutVersionInfo.FiBDataVersion == ERigVMFiBVersion::RIGVM_FIB_VER_NONE)
424   Объявляет — const int32 FiBDataLength = InFiBData.Len();
425   Если (ensureMsgf(FiBDataLength > 0, TEXT("Versioned search data was zero length!")))
427     Объявляет — FBufferReader ReaderStream((void*)*InFiBData, FiBDataLength * sizeof(TCHAR), false);
428     Записывает в InOutVersionInfo.FiBDataVersion значение FiBSerializationHelpers::Deserialize<int32>(ReaderStream)
432 Если (InOutVersionInfo.EditorObjectVersion < 0)
435   Объявляет — FString PackageFilename;
436   Объявляет — const FString PackageName = FPackageName::ObjectPathToPackageName(InAssetPath);
437   Если (ensureMsgf(FPackageName::DoesPackageExist(PackageName, &PackageFilename), TEXT("FiB: Failed to map package to filename.")))
440     Объявляет — FArchive* PackageFile = IFileManager::Get().CreateFileReader(*PackageFilename);
441     Если (ensureMsgf(PackageFile != nullptr, TEXT("FiB: Unable to open package to read file summary.")))
444       Объявляет — FPackageFileSummary PackageFileSummary;
445       Операция — *PackageFile << PackageFileSummary
448       Операция — delete PackageFile
451       Если (const FCustomVersion* const EditorObjectVersion = PackageFileSummary.GetCustomVersionContainer().GetVersion(FEditorObjectVersion::GUID))
453         Записывает в InOutVersionInfo.EditorObjectVersion значение EditorObjectVersion->Version
459 Возвращает ValidateSearchDataVersionInfo(InOutVersionInfo)
```

<a id="sym-739273"></a>

## BlueprintSearchMetaDataHelpers::TRigVMFindInBlueprintJsonStringWriter::TRigVMFindInBlueprintJsonStringWriter

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 483 · function

```
BlueprintSearchMetaDataHelpers::TRigVMFindInBlueprintJsonStringWriter::TRigVMFindInBlueprintJsonStringWriter(FString * const InOutString,int32 InFormatVersion)
```

AST · строки 483–487

```
484 Инициализирует — : TJsonStringWriter<PrintPolicy>(InOutString, 0) , CachedFormatVersion(InFormatVersion)
486 Пустое тело функции.
```

<a id="sym-739274"></a>

## BlueprintSearchMetaDataHelpers::TRigVMFindInBlueprintJsonStringWriter::GetFormatVersion

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 491 · function

```
const int32 & BlueprintSearchMetaDataHelpers::TRigVMFindInBlueprintJsonStringWriter::GetFormatVersion() const
```

Границы Ctags · строки 491–494

```
493 Возвращает CachedFormatVersion
```

<a id="sym-739275"></a>

## BlueprintSearchMetaDataHelpers::TRigVMFindInBlueprintJsonStringWriter::WriteObjectStart

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 496 · function

```
void BlueprintSearchMetaDataHelpers::TRigVMFindInBlueprintJsonStringWriter::WriteObjectStart(const FText & Identifier)
```

AST · строки 496–507

```
498 Вызывает check( this->Stack.Top() == EJson::Object )
499 Вызывает WriteIdentifier( Identifier )
501 Вызывает PrintPolicy::WriteLineTerminator(this->Stream)
502 Вызывает PrintPolicy::WriteTabs(this->Stream, this->IndentLevel)
503 Вызывает PrintPolicy::WriteChar(this->Stream, TCHAR('{'))
504 Операция — ++(this->IndentLevel)
505 Вызывает this->Stack.Push( EJson::Object )
506 Записывает в this->PreviousTokenWritten значение EJsonToken::CurlyOpen
```

<a id="sym-739276"></a>

## BlueprintSearchMetaDataHelpers::TRigVMFindInBlueprintJsonStringWriter::WriteArrayStart

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 509 · function

```
void BlueprintSearchMetaDataHelpers::TRigVMFindInBlueprintJsonStringWriter::WriteArrayStart(const FText & Identifier)
```

AST · строки 509–519

```
511 Вызывает check( this->Stack.Top() == EJson::Object )
512 Вызывает WriteIdentifier( Identifier )
514 Вызывает PrintPolicy::WriteSpace( this->Stream )
515 Вызывает PrintPolicy::WriteChar(this->Stream, TCHAR('['))
516 Операция — ++(this->IndentLevel)
517 Вызывает this->Stack.Push( EJson::Array )
518 Записывает в this->PreviousTokenWritten значение EJsonToken::SquareOpen
```

<a id="sym-739277"></a>

## BlueprintSearchMetaDataHelpers::TRigVMFindInBlueprintJsonStringWriter::WriteValueOnly

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 523 · function

```
EJsonToken BlueprintSearchMetaDataHelpers::TRigVMFindInBlueprintJsonStringWriter::WriteValueOnly(const FText & Value)
```

AST · строки 523–527

```
525 Вызывает WriteTextValue(Value)
526 Возвращает EJsonToken::String
```

<a id="sym-739278"></a>

## BlueprintSearchMetaDataHelpers::TRigVMFindInBlueprintJsonStringWriter::WriteValue

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 530 · function

```
void BlueprintSearchMetaDataHelpers::TRigVMFindInBlueprintJsonStringWriter::WriteValue(const FText & Identifier,FValue Value)
```

AST · строки 530–537

```
532 Вызывает check( this->Stack.Top() == EJson::Object )
533 Вызывает WriteIdentifier( Identifier )
535 Вызывает PrintPolicy::WriteSpace(this->Stream)
536 Записывает в this->PreviousTokenWritten значение this->WriteValueOnly( Value )
```

<a id="sym-739279"></a>

## BlueprintSearchMetaDataHelpers::TRigVMFindInBlueprintJsonStringWriter::WriteTextValue

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 540 · function

```
void BlueprintSearchMetaDataHelpers::TRigVMFindInBlueprintJsonStringWriter::WriteTextValue(const FText & Text)
```

AST · строки 540–543

```
542 Вызывает TJsonStringWriter<PrintPolicy>::WriteStringValue(Text.ToString())
```

<a id="sym-739280"></a>

## BlueprintSearchMetaDataHelpers::TRigVMFindInBlueprintJsonStringWriter::WriteIdentifier

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 545 · function

```
void BlueprintSearchMetaDataHelpers::TRigVMFindInBlueprintJsonStringWriter::WriteIdentifier(const FText & Identifier)
```

AST · строки 545–554

```
547 Вызывает this->WriteCommaIfNeeded()
548 Вызывает PrintPolicy::WriteLineTerminator(this->Stream)
550 Вызывает PrintPolicy::WriteTabs(this->Stream, this->IndentLevel)
552 Вызывает WriteTextValue( Identifier )
553 Вызывает PrintPolicy::WriteChar(this->Stream, TCHAR(':'))
```

<a id="sym-739281"></a>

## BlueprintSearchMetaDataHelpers::FRigVMFindInBlueprintJsonWriter::FRigVMFindInBlueprintJsonWriter

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 569 · function

```
BlueprintSearchMetaDataHelpers::FRigVMFindInBlueprintJsonWriter::FRigVMFindInBlueprintJsonWriter(FString * const InOutString,int32 InFormatVersion)
```

AST · строки 569–573

```
570 Инициализирует — :TRigVMFindInBlueprintJsonStringWriter<TCondensedJsonPrintPolicy<TCHAR>>(InOutString, InFormatVersion) ,JsonOutput(InOutString)
572 Пустое тело функции.
```

<a id="sym-739282"></a>

## BlueprintSearchMetaDataHelpers::FRigVMFindInBlueprintJsonWriter::Close

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 575 · function

```
bool BlueprintSearchMetaDataHelpers::FRigVMFindInBlueprintJsonWriter::Close()
```

AST · строки 575–587

```
578 Объявляет — bool bResult = TRigVMFindInBlueprintJsonStringWriter<TCondensedJsonPrintPolicy<TCHAR>>::Close();
581 Объявляет — int32 DataVersion = GetFormatVersion();
582 Записывает в *JsonOutput значение FiBSerializationHelpers::Serialize(DataVersion, false) + FiBSerializationHelpers::Serialize(LookupTable, true) + MoveTemp(*JsonOutput)
586 Возвращает bResult
```

<a id="sym-739283"></a>

## BlueprintSearchMetaDataHelpers::FRigVMFindInBlueprintJsonWriter::WriteStringValue

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 590 · function

```
void BlueprintSearchMetaDataHelpers::FRigVMFindInBlueprintJsonWriter::WriteStringValue(const FString & String)
```

AST · строки 590–594

```
593 Вызывает WriteTextValue(FText::FromString(String))
```

<a id="sym-739284"></a>

## BlueprintSearchMetaDataHelpers::FRigVMFindInBlueprintJsonWriter::WriteStringValue

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 596 · function

```
void BlueprintSearchMetaDataHelpers::FRigVMFindInBlueprintJsonWriter::WriteStringValue(FStringView String)
```

AST · строки 596–600

```
599 Вызывает WriteTextValue(FText::FromStringView(String))
```

<a id="sym-739285"></a>

## BlueprintSearchMetaDataHelpers::FRigVMFindInBlueprintJsonWriter::WriteTextValue

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 602 · function

```
void BlueprintSearchMetaDataHelpers::FRigVMFindInBlueprintJsonWriter::WriteTextValue(const FText & Text)
```

AST · строки 602–619

```
605 Если (int32* TableLookupValuePtr = ReverseLookupTable.Find(FLookupTableItem(Text)))
607   Вызывает TRigVMFindInBlueprintJsonStringWriter<TCondensedJsonPrintPolicy<TCHAR>>::WriteStringValue(FString::FromInt(*TableLookupValuePtr))
609 Иначе
612   Объявляет — int32 TableLookupValue = LookupTable.Num();
614   Вызывает LookupTable.Add(TableLookupValue, Text)
615   Вызывает ReverseLookupTable.Add(FLookupTableItem(Text), TableLookupValue)
617   Вызывает TRigVMFindInBlueprintJsonStringWriter<TCondensedJsonPrintPolicy<TCHAR>>::WriteStringValue(FString::FromInt(TableLookupValue))
```

<a id="sym-739286"></a>

## BlueprintSearchMetaDataHelpers::FRigVMFindInBlueprintJsonWriter::FLookupTableItem::FLookupTableItem

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 626 · function

```
BlueprintSearchMetaDataHelpers::FRigVMFindInBlueprintJsonWriter::FLookupTableItem::FLookupTableItem(FText InText)
```

AST · строки 626–630

```
627 Инициализирует — : Text(InText)
628 Пустое тело функции.
```

<a id="sym-739287"></a>

## BlueprintSearchMetaDataHelpers::FRigVMFindInBlueprintJsonWriter::FLookupTableItem::operator ==

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 632 · function

```
bool BlueprintSearchMetaDataHelpers::FRigVMFindInBlueprintJsonWriter::FLookupTableItem::operator ==(const FLookupTableItem & InObject) const
```

AST · строки 632–646

```
634 Если (!Text.CompareTo(InObject.Text))
636   Если (FTextInspector::GetNamespace(Text).Get(TEXT("DefaultNamespace")) == FTextInspector::GetNamespace(InObject.Text).Get(TEXT("DefaultNamespace")))
638     Если (FTextInspector::GetKey(Text).Get(TEXT("DefaultKey")) == FTextInspector::GetKey(InObject.Text).Get(TEXT("DefaultKey")))
640       Возвращает true
645 Возвращает false
```

<a id="sym-739288"></a>

## BlueprintSearchMetaDataHelpers::FRigVMFindInBlueprintJsonWriter::GetTypeHash

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 648 · function

```
uint32 BlueprintSearchMetaDataHelpers::FRigVMFindInBlueprintJsonWriter::GetTypeHash(const FLookupTableItem & InObject)
```

AST · строки 648–654

```
650 Объявляет — FString Namespace = FTextInspector::GetNamespace(InObject.Text).Get(TEXT("DefaultNamespace"));
651 Объявляет — FString Key = FTextInspector::GetKey(InObject.Text).Get(TEXT("DefaultKey"));
652 Объявляет — uint32 Hash = HashCombine(GetTypeHash(InObject.Text.ToString()), HashCombine(GetTypeHash(Namespace), GetTypeHash(Key)));
653 Возвращает Hash
```

<a id="sym-739289"></a>

## BlueprintSearchMetaDataHelpers::CheckIfJsonValueIsSearchable

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 673 · function

```
bool BlueprintSearchMetaDataHelpers::CheckIfJsonValueIsSearchable(TSharedPtr<FJsonValue> InJsonValue)
```

AST · строки 673–742

```
682 Объявляет — bool bValidPropertyValue = true;
683 Если (InJsonValue->Type == EJson::Boolean || InJsonValue->Type == EJson::None || InJsonValue->Type == EJson::Null)
685   Записывает в bValidPropertyValue значение false
687 Иначе
687   Если (InJsonValue->Type == EJson::String)
689     Объявляет — FString temp = InJsonValue->AsString();
690     Если (InJsonValue->AsString().IsEmpty())
692       Записывает в bValidPropertyValue значение false
695   Иначе
695     Если (InJsonValue->Type == EJson::Number)
697       Если (InJsonValue->AsNumber() == 0.0)
699         Записывает в bValidPropertyValue значение false
702     Иначе
702       Если (InJsonValue->Type == EJson::Array)
704         Объявляет — const TArray<TSharedPtr<FJsonValue>>& JsonArray = InJsonValue->AsArray();
705         Если (JsonArray.Num() > 0)
709           Если (JsonArray[0]->Type != EJson::Array && JsonArray[0]->Type != EJson::String && JsonArray[0]->Type != EJson::Number && JsonArray[0]->Type != EJson::Object)
711             Записывает в bValidPropertyValue значение false
715       Иначе
715         Если (InJsonValue->Type == EJson::Object)
718           Записывает в bValidPropertyValue значение false
721           Объявляет — const TSharedPtr<FJsonObject>& JsonObject = InJsonValue->AsObject();
722           Цикл — for(TMap<FJsonObject::FStringType, TSharedPtr<FJsonValue>>::TIterator Iter = JsonObject->Values.CreateIterator(); Iter; ++Iter)
726             Объявляет — const bool bHasEmptyKey = Iter->Key.IsEmpty();
728             Если (!CheckIfJsonValueIsSearchable(Iter->Value) || bHasEmptyKey)
731               Вызывает Iter.RemoveCurrent()
733             Иначе
735               Записывает в bValidPropertyValue значение true
741 Возвращает bValidPropertyValue
```

<a id="sym-739290"></a>

## BlueprintSearchMetaDataHelpers::SavePinTypeToJson

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 751 · function

```
void BlueprintSearchMetaDataHelpers::SavePinTypeToJson(const TSharedRef<TRigVMFindInBlueprintJsonStringWriter<PrintPolicy>> & InWriter,const FEdGraphPinType & InPinType)
```

AST · строки 751–772

```
755 Если (!InPinType.PinCategory.IsNone())
757   Вызывает InWriter->WriteValue(FRigVMFindInBlueprintSearchTags::FiB_PinCategory, InPinType.PinCategory.ToString())
760 Если (!InPinType.PinSubCategory.IsNone())
762   Вызывает InWriter->WriteValue(FRigVMFindInBlueprintSearchTags::FiB_PinSubCategory, InPinType.PinSubCategory.ToString())
765 Если (InPinType.PinSubCategoryObject.IsValid())
768   Вызывает InWriter->WriteValue(FRigVMFindInBlueprintSearchTags::FiB_ObjectClass, FText::FromString(InPinType.PinSubCategoryObject->GetPathName()))
770 Вызывает InWriter->WriteValue(FRigVMFindInBlueprintSearchTags::FiB_IsArray, InPinType.IsArray())
771 Вызывает InWriter->WriteValue(FRigVMFindInBlueprintSearchTags::FiB_IsReference, InPinType.bIsReference)
```

<a id="sym-739291"></a>

## BlueprintSearchMetaDataHelpers::SaveVariableDescriptionToJson

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 782 · function

```
void BlueprintSearchMetaDataHelpers::SaveVariableDescriptionToJson(const TSharedRef<TRigVMFindInBlueprintJsonStringWriter<PrintPolicy>> & InWriter,const UBlueprint * InBlueprint,const FBPVariableDescription & InVariableDescription)
```

AST · строки 782–818

```
784 Объявляет — FEdGraphPinType VariableType = InVariableDescription.VarType;
786 Вызывает InWriter->WriteObjectStart()
788 Вызывает InWriter->WriteValue(FRigVMFindInBlueprintSearchTags::FiB_Name, InVariableDescription.FriendlyName)
791 Объявляет — FString TooltipResult;
793 Если (InVariableDescription.HasMetaData(FBlueprintMetadata::MD_Tooltip))
795   Записывает в TooltipResult значение InVariableDescription.GetMetaData(FBlueprintMetadata::MD_Tooltip)
797 Вызывает InWriter->WriteValue(FRigVMFindInBlueprintSearchTags::FiB_Tooltip, TooltipResult)
800 Вызывает SavePinTypeToJson(InWriter, VariableType)
803 Объявляет — FProperty* VariableProperty = FindFProperty<FProperty>(InBlueprint->GeneratedClass, InVariableDescription.VarName);
804 Если (VariableProperty)
806   Объявляет — const uint8* PropData = VariableProperty->ContainerPtrToValuePtr<uint8>(InBlueprint->GeneratedClass->GetDefaultObject());
807   Объявляет — auto JsonValue = FJsonObjectConverter::UPropertyToJsonValue(VariableProperty, PropData, 0, 0);
810   Если (BlueprintSearchMetaDataHelpers::CheckIfJsonValueIsSearchable(JsonValue))
812     Объявляет — TSharedRef< FJsonValue > JsonValueAsSharedRef = JsonValue.ToSharedRef();
813     Вызывает FJsonSerializer::Serialize<TCHAR, PrintPolicy>(JsonValue, FRigVMFindInBlueprintSearchTags::FiB_DefaultValue.ToString(), InWriter, false )
817 Вызывает InWriter->WriteObjectEnd()
```

<a id="sym-739292"></a>

## BlueprintSearchMetaDataHelpers::GatherSearchableProperties

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 837 · prototype

```
void BlueprintSearchMetaDataHelpers::GatherSearchableProperties(const TSharedRef<TRigVMFindInBlueprintJsonStringWriter<PrintPolicy>> & InWriter,const void * InValue,UStruct * InStruct,EGatherSearchableType InSearchableType=SEARCHABLE_AS_DESIRED)
```

[Разбор связанной реализации](symbols-0740.md#sym-739294)

Комментарий исходника

```
Gathers all searchable properties in a UObject and writes them out to Json

@param InWriter				Json writer
@param InValue				Value of the Object to serialize
@param InStruct				Struct or class that represent the UObject's layout
@param InSearchableType		Informs the system how it should examine the properties to determine if they are searchable. All sub-properties of searchable properties are automatically gathered unless marked as not being searchable
```

<a id="sym-739293"></a>

## BlueprintSearchMetaDataHelpers::GatherSearchablesFromProperty

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 848 · function

```
void BlueprintSearchMetaDataHelpers::GatherSearchablesFromProperty(const TSharedRef<TRigVMFindInBlueprintJsonStringWriter<PrintPolicy>> & InWriter,FProperty * InProperty,const void * InValue,UStruct * InStruct)
```

AST · строки 848–900

```
850 Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(InProperty))
852   Объявляет — FScriptArrayHelper Helper(ArrayProperty, InValue);
853   Вызывает InWriter->WriteArrayStart(FText::FromString(InProperty->GetName()))
854   Цикл — for (int32 i=0, n=Helper.Num(); i<n; ++i)
856     Вызывает GatherSearchablesFromProperty(InWriter, ArrayProperty->Inner, Helper.GetRawPtr(i), InStruct)
858   Вызывает InWriter->WriteArrayEnd()
860 Иначе
860   Если (FStructProperty* StructProperty = CastField<FStructProperty>(InProperty))
862     Если (!InProperty->HasMetaData(*FRigVMFiBMD::FiBSearchableMD) || InProperty->GetBoolMetaData(*FRigVMFiBMD::FiBSearchableMD))
864       Вызывает GatherSearchableProperties(InWriter, InValue, StructProperty->Struct, SEARCHABLE_FULL)
867   Иначе
867     Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(InProperty))
869       Объявляет — UObject* SubObject = ObjectProperty->GetObjectPropertyValue(InValue);
870       Если (SubObject)
873         Объявляет — EGatherSearchableType searchType = SEARCHABLE_SHALLOW;
876         Если (InProperty->HasMetaData(*FRigVMFiBMD::FiBSearchableMD))
879           Объявляет — bool bSearchable = InProperty->GetBoolMetaData(*FRigVMFiBMD::FiBSearchableMD);
880           Если (bSearchable)
882             Вызывает GatherSearchableProperties(InWriter, SubObject, SubObject->GetClass(), SEARCHABLE_FULL)
885         Иначе
888           Объявляет — TSharedPtr<FJsonValue> JsonValue;
889           Записывает в JsonValue значение FJsonObjectConverter::UPropertyToJsonValue(InProperty, InValue, 0, 0)
890           Вызывает FJsonSerializer::Serialize<TCHAR, PrintPolicy>(JsonValue, InProperty->GetName(), InWriter, false)
894     Иначе
896       Объявляет — TSharedPtr<FJsonValue> JsonValue;
897       Записывает в JsonValue значение FJsonObjectConverter::UPropertyToJsonValue(InProperty, InValue, 0, 0)
898       Вызывает FJsonSerializer::Serialize<TCHAR, PrintPolicy>(JsonValue, InProperty->GetName(), InWriter, false)
```

<a id="sym-739294"></a>

## BlueprintSearchMetaDataHelpers::GatherSearchableProperties

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 903 · function

```
void BlueprintSearchMetaDataHelpers::GatherSearchableProperties(const TSharedRef<TRigVMFindInBlueprintJsonStringWriter<PrintPolicy>> & InWriter,const void * InValue,UStruct * InStruct,EGatherSearchableType InSearchableType)
```

AST · строки 903–957

```
905 Если (InValue)
907   Объявляет — TArray<FSearchableProperty>* SearchablePropertyData = InWriter->CachedPropertyMapping.Find(InStruct);
908   Вызывает check(SearchablePropertyData)
910   Перебор — for (FSearchableProperty& SearchableProperty : *SearchablePropertyData)
912     Объявляет — FProperty* Property = SearchableProperty.TargetProperty;
913     Объявляет — bool bIsSearchableMD = SearchableProperty.bIsSearchableMD;
914     Объявляет — bool bIsShallowSearchableMD = SearchableProperty.bIsShallowSearchableMD;
916     Объявляет — bool bIsMarkedNotSearchableMD = SearchableProperty.bIsMarkedNotSearchableMD;
918     Объявляет — const bool bShouldGatherSearchableProperty = (InSearchableType != SEARCHABLE_AS_DESIRED && !bIsMarkedNotSearchableMD) || bIsShallowSearchableMD || bIsSearchableMD;
920     Если (bShouldGatherSearchableProperty && InWriter->GetFormatVersion() >= SearchableProperty.MinDataFormatVersion)
922       Объявляет — const void* Value = Property->ContainerPtrToValuePtr<uint8>(InValue);
925       Вызывает InWriter->WriteObjectStart(FText::FromString(Property->GetName()))
927       Вызывает InWriter->WriteObjectStart(FRigVMFindInBlueprintSearchTags::FiBMetaDataTag)
929       Если (Property->GetBoolMetaData(*FRigVMFiBMD::FiBSearchableHiddenExplicitMD))
931         Вызывает InWriter->WriteValue(FText::FromString(FRigVMFiBMD::FiBSearchableHiddenExplicitMD), true)
933       Иначе
933         Если (Property->GetBoolMetaData(*FRigVMFiBMD::FiBSearchableExplicitMD))
935           Вызывает InWriter->WriteValue(FText::FromString(FRigVMFiBMD::FiBSearchableExplicitMD), true)
938       Вызывает InWriter->WriteObjectEnd()
940       Если (Property->ArrayDim == 1)
942         Вызывает GatherSearchablesFromProperty(InWriter, Property, Value, InStruct)
944       Иначе
946         Объявляет — TArray< TSharedPtr<FJsonValue> > Array;
947         Цикл — for (int Index = 0; Index != Property->ArrayDim; ++Index)
949           Вызывает GatherSearchablesFromProperty(InWriter, Property, (char*)Value + Index * Property->GetElementSize(), InStruct)
953       Вызывает InWriter->WriteObjectEnd()
```

<a id="sym-739295"></a>

## BlueprintSearchMetaDataHelpers::CacheSearchableProperties

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 967 · prototype

```
void BlueprintSearchMetaDataHelpers::CacheSearchableProperties(TMap<UStruct *,TArray<FSearchableProperty>> & InOutCachePropertyMapping,const void * InValue,UStruct * InStruct,EGatherSearchableType InSearchableType=SEARCHABLE_AS_DESIRED)
```

[Разбор связанной реализации](symbols-0740.md#sym-739297)

Комментарий исходника

```
Caches all properties that have searchability metadata

@param InOutCachePropertyMapping		Mapping of all the searchable properties that we are building
@param InValue						Value of the Object to serialize
@param InStruct						Struct or class that represent the UObject's layout
@param InSearchableType				Informs the system how it should examine the properties to determine if they are searchable. All sub-properties of searchable properties are automatically gathered unless marked as not being searchable
```

<a id="sym-739296"></a>

## BlueprintSearchMetaDataHelpers::CacheSubPropertySearchables

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 977 · function

```
void BlueprintSearchMetaDataHelpers::CacheSubPropertySearchables(TMap<UStruct *,TArray<FSearchableProperty>> & InOutCachePropertyMapping,FProperty * InProperty,const void * InValue,UStruct * InStruct)
```

AST · строки 977–1020

```
979 Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(InProperty))
981   Объявляет — FScriptArrayHelper Helper(ArrayProperty, InValue);
982   Цикл — for (int32 i = 0, n = Helper.Num(); i < n; ++i)
984     Вызывает CacheSubPropertySearchables(InOutCachePropertyMapping, ArrayProperty->Inner, Helper.GetRawPtr(i), InStruct)
987 Иначе
987   Если (FStructProperty* StructProperty = CastField<FStructProperty>(InProperty))
989     Если (!InOutCachePropertyMapping.Find(StructProperty->Struct))
991       Если (!InProperty->HasMetaData(*FRigVMFiBMD::FiBSearchableMD) || InProperty->GetBoolMetaData(*FRigVMFiBMD::FiBSearchableMD))
993         Вызывает CacheSearchableProperties(InOutCachePropertyMapping, InValue, StructProperty->Struct, SEARCHABLE_FULL)
997   Иначе
997     Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(InProperty))
999       Объявляет — UObject* SubObject = ObjectProperty->GetObjectPropertyValue(InValue);
1000       Если (SubObject)
1003         Объявляет — EGatherSearchableType SearchType = SEARCHABLE_SHALLOW;
1006         Если (InProperty->HasMetaData(*FRigVMFiBMD::FiBSearchableMD))
1008           Если (!InOutCachePropertyMapping.Find(SubObject->GetClass()))
1011             Объявляет — bool bSearchable = InProperty->GetBoolMetaData(*FRigVMFiBMD::FiBSearchableMD);
1012             Если (bSearchable)
1014               Вызывает CacheSearchableProperties(InOutCachePropertyMapping, SubObject, SubObject->GetClass(), SEARCHABLE_FULL)
```

<a id="sym-739297"></a>

## BlueprintSearchMetaDataHelpers::CacheSearchableProperties

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 1022 · function

```
void BlueprintSearchMetaDataHelpers::CacheSearchableProperties(TMap<UStruct *,TArray<FSearchableProperty>> & InOutCachePropertyMapping,const void * InValue,UStruct * InStruct,EGatherSearchableType InSearchableType)
```

AST · строки 1022–1081

```
1024 Если (InValue)
1026   Объявляет — TArray<FSearchableProperty> SearchableProperties;
1028   Цикл — for (TFieldIterator<FProperty> PropIt(InStruct); PropIt; ++PropIt)
1030     Объявляет — FProperty* Property = *PropIt;
1031     Объявляет — bool bIsSearchableMD = Property->GetBoolMetaData(*FRigVMFiBMD::FiBSearchableMD);
1032     Объявляет — bool bIsShallowSearchableMD = Property->GetBoolMetaData(*FRigVMFiBMD::FiBSearchableShallowMD);
1034     Объявляет — bool bIsMarkedNotSearchableMD = Property->HasMetaData(*FRigVMFiBMD::FiBSearchableMD) && !bIsSearchableMD;
1037     Объявляет — ERigVMFiBVersion MinDataFormatVersion = ERigVMFiBVersion::RIGVM_FIB_VER_LATEST;
1038     Если (Property->HasMetaData(*FRigVMFiBMD::FiBSearchableFormatVersionMD))
1040       Объявляет — const FString VersionString = Property->GetMetaData(*FRigVMFiBMD::FiBSearchableFormatVersionMD);
1041       Если (!VersionString.IsEmpty())
1043         Объявляет — const UEnum* FiBVersionEnum = StaticEnum<ERigVMFiBVersion>();
1044         Объявляет — const int64 VersionValue = FiBVersionEnum->GetValueByNameString(VersionString);
1045         Если (VersionValue != INDEX_NONE)
1047           Записывает в MinDataFormatVersion значение static_cast<ERigVMFiBVersion>(VersionValue)
1052     Если ((InSearchableType != SEARCHABLE_AS_DESIRED && !bIsMarkedNotSearchableMD) || bIsShallowSearchableMD || bIsSearchableMD)
1055       Объявляет — const void* Value = Property->ContainerPtrToValuePtr<uint8>(InValue);
1057       Объявляет — FSearchableProperty SearchableProperty;
1058       Записывает в SearchableProperty.TargetProperty значение Property
1059       Записывает в SearchableProperty.bIsSearchableMD значение bIsSearchableMD
1060       Записывает в SearchableProperty.bIsShallowSearchableMD значение bIsShallowSearchableMD
1061       Записывает в SearchableProperty.bIsMarkedNotSearchableMD значение bIsMarkedNotSearchableMD
1062       Записывает в SearchableProperty.MinDataFormatVersion значение MinDataFormatVersion
1064       Если (Property->ArrayDim == 1)
1066         Вызывает CacheSubPropertySearchables(InOutCachePropertyMapping, Property, Value, InStruct)
1068       Иначе
1070         Объявляет — TArray< TSharedPtr<FJsonValue> > Array;
1071         Цикл — for (int Index = 0; Index != Property->ArrayDim; ++Index)
1073           Вызывает CacheSubPropertySearchables(InOutCachePropertyMapping, Property, (char*)Value + Index * Property->GetElementSize(), InStruct)
1076       Вызывает SearchableProperties.Add(MoveTemp(SearchableProperty))
1078     Вызывает InOutCachePropertyMapping.Add(InStruct, SearchableProperties)
```

<a id="sym-739298"></a>

## BlueprintSearchMetaDataHelpers::GatherNodesFromGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 1090 · function

```
void BlueprintSearchMetaDataHelpers::GatherNodesFromGraph(const TSharedRef<TRigVMFindInBlueprintJsonStringWriter<PrintPolicy>> & InWriter,const UEdGraph * InGraph)
```

AST · строки 1090–1167

```
1093 Вызывает InWriter->WriteArrayStart(FRigVMFindInBlueprintSearchTags::FiB_Nodes)
1095 Перебор — for(auto& Node : InGraph->Nodes)
1097   Если (Node)
1101     Если (!IsValid(Node->GetOuter()))
1103       Переходит к следующей итерации — continue;
1106     Вызывает InWriter->WriteObjectStart()
1108     Если (URigVMEdGraphNode* RigVMEdGraphNode = Cast<URigVMEdGraphNode>(Node))
1111       Объявляет — TArray<struct UBlueprintExtension::FSearchTagDataPair> Tags;
1112       Вызывает RigVMEdGraphNode->AddRigVMSearchMetaDataInfo(Tags)
1115       Перебор — for (const UBlueprintExtension::FSearchTagDataPair& SearchData : Tags)
1117         Вызывает InWriter->WriteValue(SearchData.Key, SearchData.Value)
1124     Вызывает InWriter->WriteArrayStart(FRigVMFindInBlueprintSearchTags::FiB_Pins)
1125     Перебор — for (const UEdGraphPin* Pin : Node->Pins)
1130       Если (Pin->bHidden == false || Pin->PinName == UEdGraphSchema_K2::PN_Self)
1132         Вызывает InWriter->WriteObjectStart()
1134         Если (URigVMEdGraphNode* RigVMEdGraphNode = Cast<URigVMEdGraphNode>(Node))
1137           Объявляет — TArray<struct UBlueprintExtension::FSearchTagDataPair> Tags;
1138           Вызывает RigVMEdGraphNode->AddRigVMPinSearchMetaDataInfo(Pin, Tags)
1141           Перебор — for (const UBlueprintExtension::FSearchTagDataPair& SearchData : Tags)
1143             Вызывает InWriter->WriteValue(SearchData.Key, SearchData.Value)
1147         Вызывает SavePinTypeToJson(InWriter, Pin->PinType)
1148         Вызывает InWriter->WriteObjectEnd()
1151     Вызывает InWriter->WriteArrayEnd()
1153     Если (!InWriter->CachedPropertyMapping.Find(Node->GetClass()))
1155       Вызывает CacheSearchableProperties(InWriter->CachedPropertyMapping, Node, Node->GetClass())
1158     Вызывает GatherSearchableProperties(InWriter, Node, Node->GetClass())
1160     Вызывает InWriter->WriteObjectEnd()
1166 Вызывает InWriter->WriteArrayEnd()
```

<a id="sym-739299"></a>

## BlueprintSearchMetaDataHelpers::GatherGraphSearchData

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 1178 · function

```
void BlueprintSearchMetaDataHelpers::GatherGraphSearchData(const TSharedRef<TRigVMFindInBlueprintJsonStringWriter<PrintPolicy>> & InWriter,const UBlueprint * InBlueprint,const TArray<UEdGraph * > & InGraphArray,FText InTitle,TArray<UEdGraph * > * InOutSubGraphs)
```

AST · строки 1178–1238

```
1180 Если (InGraphArray.Num() > 0)
1183   Вызывает InWriter->WriteArrayStart(InTitle)
1185   Перебор — for(const UEdGraph* Graph : InGraphArray)
1188     Если (!ensure(Graph != nullptr))
1190       Переходит к следующей итерации — continue;
1192     Вызывает InWriter->WriteObjectStart()
1194     Объявляет — FGraphDisplayInfo DisplayInfo;
1195     Если (auto GraphSchema = Graph->GetSchema())
1197       Вызывает GraphSchema->GetGraphDisplayInformation(*Graph, DisplayInfo)
1199     Вызывает InWriter->WriteValue(FRigVMFindInBlueprintSearchTags::FiB_Name, DisplayInfo.PlainName)
1201     Объявляет — FText GraphDescription = FBlueprintEditorUtils::GetGraphDescription(Graph);
1202     Если (!GraphDescription.IsEmpty())
1204       Вызывает InWriter->WriteValue(FRigVMFindInBlueprintSearchTags::FiB_Description, GraphDescription)
1207     Вызывает GatherNodesFromGraph(InWriter, Graph)
1210     Объявляет — TArray<UK2Node_FunctionEntry*> FunctionEntryNodes;
1211     Вызывает Graph->GetNodesOfClass<UK2Node_FunctionEntry>(FunctionEntryNodes)
1213     Вызывает InWriter->WriteArrayStart(FRigVMFindInBlueprintSearchTags::FiB_Properties)
1216     Объявляет — FString ActionCategory;
1217     Перебор — for (UK2Node_FunctionEntry* const FunctionEntry : FunctionEntryNodes)
1219       Перебор — for( const FBPVariableDescription& Variable : FunctionEntry->LocalVariables )
1221         Вызывает SaveVariableDescriptionToJson(InWriter, InBlueprint, Variable)
1225     Вызывает InWriter->WriteArrayEnd()
1227     Вызывает InWriter->WriteObjectEnd()
1230     Если (InOutSubGraphs)
1232       Вызывает Graph->GetAllChildrenGraphs(*InOutSubGraphs)
1236   Вызывает InWriter->WriteArrayEnd()
```

<a id="sym-739300"></a>

## BlueprintSearchMetaDataHelpers::GatherExtensionsSearchData_Recursive

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 1241 · function

```
void BlueprintSearchMetaDataHelpers::GatherExtensionsSearchData_Recursive(const TSharedRef<TRigVMFindInBlueprintJsonStringWriter<PrintPolicy>> & InWriter,const UBlueprintExtension::FSearchData & SearchData)
```

AST · строки 1241–1259

```
1243 Перебор — for (const UBlueprintExtension::FSearchTagDataPair& Data : SearchData.Datas)
1245   Вызывает InWriter->WriteValue(Data.Key, Data.Value)
1248 Перебор — for (const TUniquePtr<UBlueprintExtension::FSearchArrayData>& ArrayData : SearchData.SearchArrayDatas)
1250   Вызывает InWriter->WriteArrayStart(ArrayData->Identifier.IsEmpty() ? FRigVMFindInBlueprintSearchTags::FiB_Extensions : ArrayData->Identifier)
1251   Перебор — for (const UBlueprintExtension::FSearchData& Data : ArrayData->SearchSubList)
1253     Вызывает InWriter->WriteObjectStart()
1254     Вызывает GatherExtensionsSearchData_Recursive(InWriter, Data)
1255     Вызывает InWriter->WriteObjectEnd()
1257   Вызывает InWriter->WriteArrayEnd()
```

<a id="sym-739301"></a>

## BlueprintSearchMetaDataHelpers::GatherExtensionsSearchData

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 1262 · function

```
void BlueprintSearchMetaDataHelpers::GatherExtensionsSearchData(const TSharedRef<TRigVMFindInBlueprintJsonStringWriter<PrintPolicy>> & InWriter,const UBlueprint * InBlueprint)
```

AST · строки 1262–1295

```
1264 Если (InBlueprint->GetExtensions().Num() > 0)
1267   Объявляет — bool bExtensionArrayStarted = false;
1268   Перебор — for (UBlueprintExtension* Extension : InBlueprint->GetExtensions())
1270     Если (Extension)
1272       Если (!bExtensionArrayStarted)
1274         Вызывает InWriter->WriteArrayStart(FRigVMFindInBlueprintSearchTags::FiB_Extensions)
1275         Записывает в bExtensionArrayStarted значение true
1278       Вызывает InWriter->WriteObjectStart()
1279       Вызывает InWriter->WriteValue(FRigVMFindInBlueprintSearchTags::FiB_Name, FText::FromString(Extension->GetName()))
1280       Вызывает InWriter->WriteValue(FRigVMFindInBlueprintSearchTags::FiB_ClassName, FText::FromString(Extension->GetClass()->GetName()))
1283       Объявляет — UBlueprintExtension::FSearchData SearchData = Extension->GatherSearchData(InBlueprint);
1284       Вызывает GatherExtensionsSearchData_Recursive(InWriter, SearchData)
1286       Вызывает InWriter->WriteObjectEnd()
1290   Если (bExtensionArrayStarted)
1292     Вызывает InWriter->WriteArrayEnd()
```

<a id="sym-739302"></a>

## BlueprintSearchMetaDataHelpers::GatherBlueprintSearchMetadata

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 1298 · function

```
void BlueprintSearchMetaDataHelpers::GatherBlueprintSearchMetadata(const TSharedRef<TRigVMFindInBlueprintJsonStringWriter<PrintPolicy>> & InWriter,const UBlueprint * Blueprint)
```

AST · строки 1298–1393

```
1300 Объявляет — FTemporarilyUseFriendlyNodeTitles TemporarilyUseFriendlyNodeTitles;
1302 Объявляет — TMap<FString, TMap<FString, int>> AllPaths;
1303 Вызывает InWriter->WriteObjectStart()
1306 Если (Blueprint->SkeletonGeneratedClass)
1308   Вызывает InWriter->WriteArrayStart(FRigVMFindInBlueprintSearchTags::FiB_Properties)
1310   Перебор — for (const FBPVariableDescription& Variable : Blueprint->NewVariables)
1312     Вызывает SaveVariableDescriptionToJson(InWriter, Blueprint, Variable)
1315   Вызывает InWriter->WriteArrayEnd()
1319 Объявляет — TArray< UEdGraph* > SubGraphs;
1322 Вызывает GatherGraphSearchData(InWriter, Blueprint, Blueprint->UbergraphPages, FRigVMFindInBlueprintSearchTags::FiB_UberGraphs, &SubGraphs)
1325 Перебор — for (UBlueprintExtension* Extension : Blueprint->GetExtensions())
1327   Если (Extension)
1329     Объявляет — TArray<UEdGraph*> ExtensionGraphs;
1330     Вызывает Extension->GetAllGraphs(ExtensionGraphs)
1331     Вызывает GatherGraphSearchData(InWriter, Blueprint, ExtensionGraphs, FRigVMFindInBlueprintSearchTags::FiB_ExtensionGraphs, &SubGraphs)
1337 Объявляет — TArray<UEdGraph*> CompleteGraphList;
1338 Вызывает CompleteGraphList.Append(Blueprint->FunctionGraphs)
1341 Если (InWriter->GetFormatVersion() >= ERigVMFiBVersion::RIGVM_FIB_VER_INTERFACE_GRAPHS)
1343   Перебор — for (const FBPInterfaceDescription& InterfaceDesc : Blueprint->ImplementedInterfaces)
1345     Вызывает CompleteGraphList.Append(InterfaceDesc.Graphs)
1349 Вызывает GatherGraphSearchData(InWriter, Blueprint, CompleteGraphList, FRigVMFindInBlueprintSearchTags::FiB_Functions, &SubGraphs)
1353 Вызывает GatherGraphSearchData(InWriter, Blueprint, Blueprint->MacroGraphs, FRigVMFindInBlueprintSearchTags::FiB_Macros, &SubGraphs)
1356 Вызывает GatherGraphSearchData(InWriter, Blueprint, SubGraphs, FRigVMFindInBlueprintSearchTags::FiB_SubGraphs, nullptr)
1360 Если (Blueprint->SimpleConstructionScript)
1363   Объявляет — const TArray<USCS_Node*>& AllSCSNodes = Blueprint->SimpleConstructionScript->GetAllNodes();
1364   Вызывает InWriter->WriteArrayStart(FRigVMFindInBlueprintSearchTags::FiB_Components)
1365   Цикл — for (TFieldIterator<FProperty> PropertyIt(Blueprint->SkeletonGeneratedClass, EFieldIteratorFlags::ExcludeSuper); PropertyIt; ++PropertyIt)
1367     Объявляет — FProperty* Property = *PropertyIt;
1368     Объявляет — FObjectPropertyBase* Obj = CastField<FObjectPropertyBase>(Property);
1369     Объявляет — const bool bComponentProperty = Obj && Obj->PropertyClass ? Obj->PropertyClass->IsChildOf<UActorComponent>() : false;
1370     Объявляет — FName PropName = Property->GetFName();
1371     Если (bComponentProperty && FBlueprintEditorUtils::FindSCS_Node(Blueprint, PropName))
1373       Объявляет — FEdGraphPinType PropertyPinType;
1374       Если (UEdGraphSchema_K2::StaticClass()->GetDefaultObject<UEdGraphSchema_K2>()->ConvertPropertyToPinType(Property, PropertyPinType))
1376         Вызывает InWriter->WriteObjectStart()
1378         Вызывает InWriter->WriteValue(FRigVMFindInBlueprintSearchTags::FiB_Name, FText::FromName(PropName))
1379         Вызывает InWriter->WriteValue(FRigVMFindInBlueprintSearchTags::FiB_IsSCSComponent, true)
1380         Вызывает SavePinTypeToJson(InWriter, PropertyPinType)
1382         Вызывает InWriter->WriteObjectEnd()
1386   Вызывает InWriter->WriteArrayEnd()
1389 Вызывает GatherExtensionsSearchData(InWriter, Blueprint)
1391 Вызывает InWriter->WriteObjectEnd()
1392 Вызывает InWriter->Close()
```

<a id="sym-739303"></a>

## BlueprintSearchMetaDataHelpers::GatherBlueprintSearchMetadata

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 1396 · function

```
FString BlueprintSearchMetaDataHelpers::GatherBlueprintSearchMetadata(const UBlueprint * Blueprint,int32 FiBDataVersion)
```

AST · строки 1396–1409

```
1398 Вызывает CSV_SCOPED_TIMING_STAT(RigVMFindInBlueprint, GatherBlueprintSearchMetadata)
1400 Объявляет — FString SearchMetaData;
1403 Объявляет — TSharedRef<JsonWriterType> Writer = MakeShared<JsonWriterType>(&SearchMetaData, FiBDataVersion);
1405 Операция — typedef typename JsonWriterType::InnerPrintPolicy PrintPolicyType;
1406 Вызывает GatherBlueprintSearchMetadata<PrintPolicyType>(Writer, Blueprint)
1408 Возвращает SearchMetaData
```

<a id="sym-739304"></a>

## IAsyncSearchIndexTaskController::IsWorkPending

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 1417 · prototype

```
bool IAsyncSearchIndexTaskController::IsWorkPending() const
```

Явное объявление · строки 1417–1417

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-739305"></a>

## IAsyncSearchIndexTaskController::GetAssetPathsToIndex

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 1420 · prototype

```
void IAsyncSearchIndexTaskController::GetAssetPathsToIndex(TArray<FSoftObjectPath> & OutAssetPaths)
```

Явное объявление · строки 1420–1420

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-739306"></a>

## IAsyncSearchIndexTaskController::ShouldFullyIndexAssets

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 1423 · prototype

```
bool IAsyncSearchIndexTaskController::ShouldFullyIndexAssets() const
```

Явное объявление · строки 1423–1423

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-739307"></a>

## IAsyncSearchIndexTaskController::ShouldEnableMultiprocessing

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 1426 · prototype

```
bool IAsyncSearchIndexTaskController::ShouldEnableMultiprocessing() const
```

Явное объявление · строки 1426–1426

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-739308"></a>

## IAsyncSearchIndexTaskController::AddAssetPathToGatherQueue

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 1429 · prototype

```
void IAsyncSearchIndexTaskController::AddAssetPathToGatherQueue(const FSoftObjectPath & InAssetPath)
```

Явное объявление · строки 1429–1429

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-739309"></a>

## IAsyncSearchIndexTaskController::IndexCompletedForAssetPath

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 1432 · prototype

```
void IAsyncSearchIndexTaskController::IndexCompletedForAssetPath(const FSoftObjectPath & InAssetPath)
```

Явное объявление · строки 1432–1432

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-739310"></a>

## FAsyncSearchIndexTaskRunnable::FAsyncSearchIndexTaskRunnable

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 1439 · function

```
FAsyncSearchIndexTaskRunnable::FAsyncSearchIndexTaskRunnable(IAsyncSearchIndexTaskController * InController)
```

AST · строки 1439–1443

```
1440 Инициализирует — :Controller(InController)
1442 Записывает в Thread значение TUniquePtr<FRunnableThread>(FRunnableThread::Create(this, TEXT("FAsyncSearchIndexTaskRunnable"), 0, TPri_BelowNormal))
```

<a id="sym-739311"></a>

## FAsyncSearchIndexTaskRunnable::Run

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 1445 · function

```
uint32 FAsyncSearchIndexTaskRunnable::Run()
```

AST · строки 1445–1525

```
1447 Цикл с условием — while (Controller->IsWorkPending())
1450   Объявляет — TArray<FSoftObjectPath> AssetPathsToIndex;
1451   Вызывает Controller->GetAssetPathsToIndex(AssetPathsToIndex)
1454   Объявляет — const bool bEnableFullIndexingPass = Controller->ShouldFullyIndexAssets();
1457   Объявляет — EParallelForFlags ParallelForFlags = EParallelForFlags::Unbalanced | EParallelForFlags::BackgroundPriority;
1458   Если (!Controller->ShouldEnableMultiprocessing())
1461     Обновляет ParallelForFlags операцией |= с EParallelForFlags::ForceSingleThread
1464   Вызывает ParallelFor(AssetPathsToIndex.Num(), [&AssetPathsToIndex, Controller = this->Controller, bEnableFullIndexingPass, ParallelForFlags](int32 ArrayIdx) { CSV_CUSTOM_STAT(RigVMFindInBlueprint, IndexedAssetCountThisFrame, 1, ECsvCustomStatOp::Accumulate); FSoftObjectPath AssetPath = AssetPathsToIndex[ArrayIdx]; FRigVMFindInBlueprintSearchManager& FindManager = FRigVMFindInBlueprintSearchManager::Get(); FRigVMSearchData SearchData = FindManager.GetSearchDataForAssetPath(AssetPath); if (SearchData.IsValid() && !SearchData.IsMarkedForDeletion() && !SearchData.IsIndexingCompleted()) { // Generate the metadata tag value if it was not previously cached or loaded. if (!SearchData.HasEncodedValue()) { // This must be done on the main thread, so enqueue it and continue. Controller->AddAssetPathToGatherQueue(AssetPath); } else { if (bEnableFullIndexingPass) { // Unpack the metadata tag and rebuild the index for this asset. if (FindManager.ProcessEncodedValueForUnloadedBlueprint(SearchData)) { // Build the full index using a BFS traversal. TArray<FRigVMImaginaryFiBDataSharedPtr> IndexNodes = { SearchData.ImaginaryBlueprint }; while (IndexNodes.Num() > 0) { ParallelFor(IndexNodes.Num(), [&IndexNodes](int32 NodeIdx) { IndexNodes[NodeIdx]->ParseAllChildData(); }, ParallelForFlags); TArray<FRigVMImaginaryFiBDataSharedPtr> ChildNodes; for (FRigVMImaginaryFiBDataSharedPtr& NodePtr : IndexNodes) { ChildNodes.Append(NodePtr->GetAllParsedChildData()); } IndexNodes = MoveTemp(ChildNodes); } } // Signal that this asset has now been fully indexed. SearchData.StateFlags |= ERigVMSearchDataStateFlags::IsIndexed; // Update this entry in the search database (thread-safe). FindManager.ApplySearchDataToDatabase(MoveTemp(SearchData)); } // Signal that indexing has been completed for this asset path. Controller->IndexCompletedForAssetPath(AssetPath); } } else { // Signal that indexing has been completed for this asset path, even though its cache entry is invalid. Controller->IndexCompletedForAssetPath(AssetPath); } }, ParallelForFlags)
1524 Возвращает 0
```

<a id="sym-739312"></a>

## FAsyncSearchIndexTaskRunnable::Run::__anonf8a922720202

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 1465 · function

```
FAsyncSearchIndexTaskRunnable::Run::__anonf8a922720202(int32 ArrayIdx)
```

Лямбда AST · строки 1465–1521

```
1464 Захват лямбды — [&AssetPathsToIndex, Controller = this->Controller, bEnableFullIndexingPass, ParallelForFlags]
1466 Вызывает CSV_CUSTOM_STAT(RigVMFindInBlueprint, IndexedAssetCountThisFrame, 1, ECsvCustomStatOp::Accumulate)
1468 Объявляет — FSoftObjectPath AssetPath = AssetPathsToIndex[ArrayIdx];
1469 Объявляет — FRigVMFindInBlueprintSearchManager& FindManager = FRigVMFindInBlueprintSearchManager::Get();
1470 Объявляет — FRigVMSearchData SearchData = FindManager.GetSearchDataForAssetPath(AssetPath);
1471 Если (SearchData.IsValid() && !SearchData.IsMarkedForDeletion() && !SearchData.IsIndexingCompleted())
1474   Если (!SearchData.HasEncodedValue())
1477     Вызывает Controller->AddAssetPathToGatherQueue(AssetPath)
1479   Иначе
1481     Если (bEnableFullIndexingPass)
1484       Если (FindManager.ProcessEncodedValueForUnloadedBlueprint(SearchData))
1487         Объявляет — TArray<FRigVMImaginaryFiBDataSharedPtr> IndexNodes = { SearchData.ImaginaryBlueprint };
1488         Цикл с условием — while (IndexNodes.Num() > 0)
1490           Вызывает ParallelFor(IndexNodes.Num(), [&IndexNodes](int32 NodeIdx) { IndexNodes[NodeIdx]->ParseAllChildData(); }, ParallelForFlags)
1495           Объявляет — TArray<FRigVMImaginaryFiBDataSharedPtr> ChildNodes;
1496           Перебор — for (FRigVMImaginaryFiBDataSharedPtr& NodePtr : IndexNodes)
1498             Вызывает ChildNodes.Append(NodePtr->GetAllParsedChildData())
1501           Записывает в IndexNodes значение MoveTemp(ChildNodes)
1506       Обновляет SearchData.StateFlags операцией |= с ERigVMSearchDataStateFlags::IsIndexed
1509       Вызывает FindManager.ApplySearchDataToDatabase(MoveTemp(SearchData))
1513     Вызывает Controller->IndexCompletedForAssetPath(AssetPath)
1516 Иначе
1519   Вызывает Controller->IndexCompletedForAssetPath(AssetPath)
```

<a id="sym-739313"></a>

## FAsyncSearchIndexTaskRunnable::Run::__anonf8a922720202::__anonf8a922720302

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 1491 · function

```
FAsyncSearchIndexTaskRunnable::Run::__anonf8a922720202::__anonf8a922720302(int32 NodeIdx)
```

Лямбда AST · строки 1491–1493

```
1490 Захват лямбды — [&IndexNodes]
1492 Вызывает IndexNodes[NodeIdx]->ParseAllChildData()
```

<a id="sym-739314"></a>

## FAsyncSearchIndexTaskRunnable::EnsureCompletion

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 1527 · function

```
void FAsyncSearchIndexTaskRunnable::EnsureCompletion()
```

AST · строки 1527–1533

```
1529 Если (Thread.IsValid())
1531   Вызывает Thread->WaitForCompletion()
```

<a id="sym-739315"></a>

## FCacheAllBlueprintsTickableObject::DECLARE_DELEGATE_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 1543 · prototype

```
FCacheAllBlueprintsTickableObject::DECLARE_DELEGATE_OneParam(FOnAssetCached,FSoftObjectPath)
```

Явное объявление · строки 1543–1543

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAssetCached,FSoftObjectPath). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-739316"></a>

## FCacheAllBlueprintsTickableObject::FRigVMCacheParams::FRigVMCacheParams

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 1562 · function

```
FCacheAllBlueprintsTickableObject::FRigVMCacheParams::FRigVMCacheParams()
```

AST · строки 1562–1566

```
1563 Инициализирует — :OpFlags(ERigVMFiBCacheOpFlags::None) ,AsyncTaskBatchSize(0)
1565 Пустое тело функции.
```

<a id="sym-739317"></a>

## FCacheAllBlueprintsTickableObject::FCacheAllBlueprintsTickableObject

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 1569 · function

```
FCacheAllBlueprintsTickableObject::FCacheAllBlueprintsTickableObject(const TSet<FSoftObjectPath> & InAssets,const FRigVMCacheParams & InParams)
```

AST · строки 1569–1603

```
1570 Инициализирует — : UncachedAssets(InAssets.Array()) , CacheParams(InParams) , TickCacheIndex(0) , AsyncTaskBatchIndex(0) , bIsGatheringSearchMetadata(false) , bHasAssetsPendingGatherWork(false) , bIsStarted(false) , bIsCancelled(false)
1579 Если (CacheParams.AsyncTaskBatchSize <= 0)
1581   Записывает в CacheParams.AsyncTaskBatchSize значение UncachedAssets.Num()
1584 Если (EnumHasAnyFlags(CacheParams.OpFlags, ERigVMFiBCacheOpFlags::ShowProgress) && !EnumHasAnyFlags(CacheParams.OpFlags, ERigVMFiBCacheOpFlags::HideNotifications))
1588   Объявляет — FNotificationInfo Info(LOCTEXT("BlueprintIndexMessage", "Indexing Blueprints..."));
1589   Записывает в Info.bFireAndForget значение false
1590   Если (EnumHasAnyFlags(CacheParams.OpFlags, ERigVMFiBCacheOpFlags::AllowUserCancel))
1592     Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo( LOCTEXT("BlueprintIndexCancel", "Cancel"), LOCTEXT("BlueprintIndexCancelToolTip", "Cancels indexing Blueprints."), FSimpleDelegate::CreateRaw(this, &FCacheAllBlueprintsTickableObject::OnCancelCaching, false)))
1597   Записывает в ProgressNotification значение FSlateNotificationManager::Get().AddNotification(Info)
1598   Если (ProgressNotification.IsValid())
1600     Вызывает ProgressNotification.Pin()->SetCompletionState(SNotificationItem::CS_Pending)
```

<a id="sym-739318"></a>

## FCacheAllBlueprintsTickableObject::~FCacheAllBlueprintsTickableObject

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 1605 · function

```
FCacheAllBlueprintsTickableObject::~FCacheAllBlueprintsTickableObject()
```

AST · строки 1605–1608

```
1606 Пустое тело функции.
```

<a id="sym-739319"></a>

## FCacheAllBlueprintsTickableObject::GetCurrentCacheIndex

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 1611 · function

```
int32 FCacheAllBlueprintsTickableObject::GetCurrentCacheIndex() const
```

AST · строки 1611–1614

```
1613 Возвращает TickCacheIndex + 1
```

<a id="sym-739320"></a>

## FCacheAllBlueprintsTickableObject::GetCurrentCacheOpType

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 1617 · function

```
ERigVMFiBCacheOpType FCacheAllBlueprintsTickableObject::GetCurrentCacheOpType() const
```

AST · строки 1617–1620

```
1619 Возвращает CacheParams.OpType
```

<a id="sym-739321"></a>

## FCacheAllBlueprintsTickableObject::GetCurrentCacheOpFlags

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 1623 · function

```
ERigVMFiBCacheOpFlags FCacheAllBlueprintsTickableObject::GetCurrentCacheOpFlags() const
```

AST · строки 1623–1626

```
1625 Возвращает CacheParams.OpFlags
```

<a id="sym-739322"></a>

## FCacheAllBlueprintsTickableObject::GetCurrentCacheBlueprintPath

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 1629 · function

```
FSoftObjectPath FCacheAllBlueprintsTickableObject::GetCurrentCacheBlueprintPath() const
```

AST · строки 1629–1636

```
1631 Если (UncachedAssets.Num() && TickCacheIndex >= 0)
1633   Возвращает UncachedAssets[TickCacheIndex]
1635 Возвращает {}
```

<a id="sym-739323"></a>

## FCacheAllBlueprintsTickableObject::GetCacheProgress

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 1639 · function

```
float FCacheAllBlueprintsTickableObject::GetCacheProgress() const
```

AST · строки 1639–1642

```
1641 Возвращает UncachedAssets.Num() > 0 ? (float)TickCacheIndex / (float)UncachedAssets.Num() : 1.0f
```

<a id="sym-739324"></a>

## FCacheAllBlueprintsTickableObject::GetUncachedAssetCount

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 1645 · function

```
int32 FCacheAllBlueprintsTickableObject::GetUncachedAssetCount()
```

Возвращает результат UncachedAssets.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1645–1648

```
1647 Возвращает UncachedAssets.Num()
```

<a id="sym-739325"></a>

## FCacheAllBlueprintsTickableObject::GetUncachedAssetList

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 1651 · function

```
const TArray<FSoftObjectPath> & FCacheAllBlueprintsTickableObject::GetUncachedAssetList() const
```

Границы Ctags · строки 1651–1654

```
1653 Возвращает UncachedAssets
```

<a id="sym-739326"></a>

## FCacheAllBlueprintsTickableObject::HasPostCacheWork

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 1657 · function

```
bool FCacheAllBlueprintsTickableObject::HasPostCacheWork() const
```

Возвращает результат CacheParams.OnFinished.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1657–1660

```
1659 Возвращает CacheParams.OnFinished.IsBound()
```

<a id="sym-739327"></a>

## FCacheAllBlueprintsTickableObject::OnCancelCaching

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 1663 · function

```
void FCacheAllBlueprintsTickableObject::OnCancelCaching(bool bIsImmediate)
```

AST · строки 1663–1686

```
1665 Если (!bIsCancelled)
1667   Если (ProgressNotification.IsValid())
1669     Вызывает ProgressNotification.Pin()->SetText(LOCTEXT("BlueprintIndexCancelled", "Cancelled Indexing Blueprints!"))
1671     Вызывает ProgressNotification.Pin()->SetCompletionState(SNotificationItem::CS_Fail)
1672     Вызывает ProgressNotification.Pin()->ExpireAndFadeout()
1676   Если (bIsImmediate)
1679     Вызывает FRigVMFindInBlueprintSearchManager::Get().FinishedCachingBlueprints(CacheParams.OpType, CacheParams.OpFlags, TickCacheIndex, FailedToCacheList)
1681   Иначе
1683     Записывает в bIsCancelled значение true
```

<a id="sym-739328"></a>

## FCacheAllBlueprintsTickableObject::IsWorkPending

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 1688 · function

```
bool FCacheAllBlueprintsTickableObject::IsWorkPending() const
```

AST · строки 1688–1698

```
1690 Если (!GIsRunning)
1692   Возвращает false
1695 Объявляет — const int32 AsyncTaskBatchSize = CacheParams.AsyncTaskBatchSize;
1696 Объявляет — const int32 StartIndex = AsyncTaskBatchIndex * AsyncTaskBatchSize;
1697 Возвращает StartIndex < UncachedAssets.Num() || !AssetsPendingAsyncIndexing.IsEmpty() || bHasAssetsPendingGatherWork || bIsGatheringSearchMetadata
```

<a id="sym-739329"></a>

## FCacheAllBlueprintsTickableObject::ShouldFullyIndexAssets

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 1700 · function

```
bool FCacheAllBlueprintsTickableObject::ShouldFullyIndexAssets() const
```

AST · строки 1700–1703

```
1702 Возвращает !EnumHasAnyFlags(CacheParams.OpFlags, ERigVMFiBCacheOpFlags::ExecuteGatherPhaseOnly)
```

<a id="sym-739330"></a>

## FCacheAllBlueprintsTickableObject::ShouldEnableMultiprocessing

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 1705 · function

```
bool FCacheAllBlueprintsTickableObject::ShouldEnableMultiprocessing() const
```

AST · строки 1705–1721

```
1707 Если (CacheParams.OpType == ERigVMFiBCacheOpType::CachePendingAssets)
1714   Возвращает FSlateThrottleManager::Get().IsAllowingExpensiveTasks() && (FRigVMFindInBlueprintSearchManager::Get().IsGlobalFindResultsOpen() || FRigVMFindInBlueprintSearchManager::Get().IsAsyncSearchQueryInProgress()) && !FRigVMFindInBlueprintSearchManager::Get().IsAssetDiscoveryInProgress() && !EnumHasAnyFlags(CacheParams.OpFlags, ERigVMFiBCacheOpFlags::ExecuteOnSingleThread)
1720 Возвращает false
```

<a id="sym-739331"></a>

## FCacheAllBlueprintsTickableObject::GetAssetPathsToIndex

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 1723 · function

```
void FCacheAllBlueprintsTickableObject::GetAssetPathsToIndex(TArray<FSoftObjectPath> & OutAssetPaths)
```

AST · строки 1723–1748

```
1725 Вызывает OutAssetPaths.Empty()
1727 Объявляет — const int32 AsyncTaskBatchSize = CacheParams.AsyncTaskBatchSize;
1728 Объявляет — const int32 StartIndex = AsyncTaskBatchIndex * AsyncTaskBatchSize;
1729 Если (StartIndex < UncachedAssets.Num())
1731   Цикл — for (int32 i = StartIndex; i < FMath::Min(StartIndex + AsyncTaskBatchSize, UncachedAssets.Num()); ++i)
1733     Вызывает OutAssetPaths.Add(UncachedAssets[i])
1736   Операция — AsyncTaskBatchIndex++
1738 Иначе
1740   Объявляет — FSoftObjectPath AssetPath;
1741   Объявляет — int32 Count = 0;
1742   Цикл с условием — while (Count < AsyncTaskBatchSize && AssetsPendingAsyncIndexing.Dequeue(AssetPath))
1744     Вызывает OutAssetPaths.Add(AssetPath)
1745     Операция — ++Count
```

<a id="sym-739332"></a>

## FCacheAllBlueprintsTickableObject::AddAssetPathToGatherQueue

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 1750 · function

```
void FCacheAllBlueprintsTickableObject::AddAssetPathToGatherQueue(const FSoftObjectPath & InAssetPath)
```

AST · строки 1750–1754

```
1752 Записывает в bHasAssetsPendingGatherWork значение true
1753 Вызывает AssetsPendingGatherQueue.Enqueue(InAssetPath)
```

<a id="sym-739333"></a>

## FCacheAllBlueprintsTickableObject::IndexCompletedForAssetPath

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 1756 · function

```
void FCacheAllBlueprintsTickableObject::IndexCompletedForAssetPath(const FSoftObjectPath & InAssetPath)
```

AST · строки 1756–1761

```
1758 Объявляет — FScopeLock Lock(&AsyncTaskCompletionMutex);
1760 Вызывает CompletedAsyncTaskAssets.Add(InAssetPath)
```

<a id="sym-739334"></a>

## FCacheAllBlueprintsTickableObject::Start

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 1764 · function

```
void FCacheAllBlueprintsTickableObject::Start()
```

AST · строки 1764–1776

```
1766 Если (!bIsStarted)
1768   Записывает в bIsStarted значение true
1769   Вызывает FRigVMFindInBlueprintSearchManager::Get().StartedCachingBlueprints(CacheParams.OpType, CacheParams.OpFlags)
1771   Если (CacheParams.OpType == ERigVMFiBCacheOpType::CachePendingAssets && !EnumHasAnyFlags(CacheParams.OpFlags, ERigVMFiBCacheOpFlags::ExecuteOnMainThread))
1773     Записывает в AsyncIndexBuilderTask значение MakeUnique<FAsyncSearchIndexTaskRunnable>(this)
```

<a id="sym-739335"></a>

## FCacheAllBlueprintsTickableObject::Tick

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 1778 · function

```
void FCacheAllBlueprintsTickableObject::Tick(float InDeltaTime)
```

AST · строки 1778–2009

```
1780 Если (!bIsStarted)
1782   Завершает вызов без значения
1785 Если (UncachedAssets.Num() == 0)
1788   Вызывает Finish()
1790   Завершает вызов без значения
1793 Если (bIsCancelled || GWarn->ReceivedUserCancel())
1796   Вызывает FRigVMFindInBlueprintSearchManager::Get().FinishedCachingBlueprints(CacheParams.OpType, CacheParams.OpFlags, TickCacheIndex, FailedToCacheList)
1798 Иначе
1800   Если (CacheParams.OpType == ERigVMFiBCacheOpType::CachePendingAssets)
1802     Если (AsyncIndexBuilderTask.IsValid())
1805       Если (!AssetsPendingGatherQueue.IsEmpty())
1808         Записывает в bIsGatheringSearchMetadata значение true
1810         Объявляет — FSoftObjectPath AssetPath;
1811         Если (AssetsPendingGatherQueue.Dequeue(AssetPath))
1813           Объявляет — bool bEnqueueForAsyncIndexing = false;
1815           Объявляет — FRigVMSearchData SearchData = FRigVMFindInBlueprintSearchManager::Get().GetSearchDataForAssetPath(AssetPath);
1816           Если (SearchData.IsValid() && !SearchData.IsMarkedForDeletion())
1818             Если (UBlueprint* Blueprint = SearchData.Blueprint.Get())
1820               Объявляет — using namespace BlueprintSearchMetaDataHelpers;
1821               Записывает в SearchData.Value значение GatherBlueprintSearchMetadata<FRigVMFindInBlueprintJsonWriter>(Blueprint, SearchData.VersionInfo.FiBDataVersion)
1823               Если (SearchData.Value.Len() > 0)
1825                 Записывает в bEnqueueForAsyncIndexing значение ShouldFullyIndexAssets()
1827               Иначе
1829                 Обновляет SearchData.StateFlags операцией |= с ERigVMSearchDataStateFlags::IsIndexed
1834             Вызывает FRigVMFindInBlueprintSearchManager::Get().ApplySearchDataToDatabase(MoveTemp(SearchData))
1837           Если (bEnqueueForAsyncIndexing)
1840             Вызывает AssetsPendingAsyncIndexing.Enqueue(AssetPath)
1842           Иначе
1845             Вызывает IndexCompletedForAssetPath(AssetPath)
1850         Записывает в bHasAssetsPendingGatherWork значение !AssetsPendingGatherQueue.IsEmpty()
1853         Записывает в bIsGatheringSearchMetadata значение false
1857       Объявляет — FScopeLock Lock(&AsyncTaskCompletionMutex);
1860       Перебор — for (const FSoftObjectPath& AssetPath : CompletedAsyncTaskAssets)
1863         Вызывает CacheParams.OnCached.ExecuteIfBound(AssetPath)
1866         Операция — ++TickCacheIndex
1870       Вызывает CompletedAsyncTaskAssets.Empty()
1872     Иначе
1875       Объявляет — FSoftObjectPath AssetPath = UncachedAssets[TickCacheIndex];
1876       Объявляет — FRigVMSearchData SearchData = FRigVMFindInBlueprintSearchManager::Get().GetSearchDataForAssetPath(AssetPath);
1877       Если (SearchData.IsValid() && !SearchData.IsMarkedForDeletion() && SearchData.Value.Len() == 0)
1879         Если (UBlueprint* Blueprint = SearchData.Blueprint.Get())
1881           Объявляет — using namespace BlueprintSearchMetaDataHelpers;
1882           Записывает в SearchData.Value значение GatherBlueprintSearchMetadata<FRigVMFindInBlueprintJsonWriter>(Blueprint, SearchData.VersionInfo.FiBDataVersion)
1887       Обновляет SearchData.StateFlags операцией |= с ERigVMSearchDataStateFlags::IsIndexed
1890       Вызывает FRigVMFindInBlueprintSearchManager::Get().ApplySearchDataToDatabase(MoveTemp(SearchData))
1893       Вызывает CacheParams.OnCached.ExecuteIfBound(AssetPath)
1896       Операция — ++TickCacheIndex
1899   Иначе
1901     Объявляет — const bool bIncludeOnlyOnDiskAssets = false;
1902     Объявляет — FAssetRegistryModule* AssetRegistryModule = &FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
1903     Объявляет — FAssetData AssetData = AssetRegistryModule->Get().GetAssetByObjectPath(UncachedAssets[TickCacheIndex], bIncludeOnlyOnDiskAssets);
1904     Если (AssetData.IsValid())
1906       Объявляет — const bool bIsWorldAsset = AssetData.AssetClassPath == UWorld::StaticClass()->GetClassPathName();
1909       Объявляет — FString FinalPackageFilename = FPackageName::LongPackageNameToFilename(AssetData.PackageName.ToString());
1910       Если (FinalPackageFilename.Len() > 0 && FPaths::GetExtension(FinalPackageFilename).Len() == 0)
1912         Обновляет FinalPackageFilename операцией += с bIsWorldAsset ? FPackageName::GetMapPackageExtension() : FPackageName::GetAssetPackageExtension()
1914       Объявляет — FText ErrorMessage;
1915       Объявляет — bool bValidFilename = FFileHelper::IsFilenameValidForSaving(FinalPackageFilename, ErrorMessage);
1916       Если (bValidFilename)
1918         Записывает в bValidFilename значение bIsWorldAsset ? FEditorFileUtils::IsValidMapFilename(FinalPackageFilename, ErrorMessage) : FPackageName::IsValidLongPackageName(FinalPackageFilename, false, &ErrorMessage)
1921       Объявляет — const bool bCheckOutAndSave = EnumHasAnyFlags(CacheParams.OpFlags, ERigVMFiBCacheOpFlags::CheckOutAndSave);
1923       Объявляет — bool bIsAssetReadOnlyOnDisk = IFileManager::Get().IsReadOnly(*FinalPackageFilename);
1924       Объявляет — bool bFailedToCache = bCheckOutAndSave;
1926       Если (!bIsAssetReadOnlyOnDisk || !bCheckOutAndSave)
1928         Объявляет — UObject* Asset = AssetData.GetAsset();
1929         Если (Asset && bCheckOutAndSave)
1931           Если (UBlueprint* BlueprintAsset = Cast<UBlueprint>(Asset))
1933             Если (BlueprintAsset->SkeletonGeneratedClass == nullptr)
1936               Записывает в bFailedToCache значение false
1941           Если (bFailedToCache)
1944             Объявляет — bool bOutPackageLocallyWritable = true;
1946             Объявляет — UPackage* Package = AssetData.GetPackage();
1948             Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
1950             Объявляет — const FSourceControlStatePtr SourceControlState = SourceControlProvider.GetState(Package, EStateCacheUsage::Use);
1952             Объявляет — const bool bSCCCanEdit = !SourceControlState.IsValid() || SourceControlState->CanCheckIn() || SourceControlState->IsIgnored() || SourceControlState->IsUnknown();
1953             Объявляет — const bool bSCCIsCheckedOut = SourceControlState.IsValid() && SourceControlState->IsCheckedOut();
1954             Объявляет — const bool bInDepot = SourceControlState.IsValid() && SourceControlState->IsSourceControlled();
1955             Если (!bSCCCanEdit && bInDepot && !bIsAssetReadOnlyOnDisk && SourceControlProvider.UsesLocalReadOnlyState() && !bSCCIsCheckedOut)
1957               Записывает в bOutPackageLocallyWritable значение false
1961             Если (bOutPackageLocallyWritable)
1963               Объявляет — UWorld* WorldAsset = Cast<UWorld>(Asset);
1966               Объявляет — FSavePackageArgs SaveArgs;
1967               Записывает в SaveArgs.TopLevelFlags значение (WorldAsset == nullptr) ? RF_Standalone : RF_NoFlags
1968               Записывает в SaveArgs.SaveFlags значение SAVE_NoError
1969               Если (GEditor->SavePackage(Package, WorldAsset, *FinalPackageFilename, SaveArgs))
1971                 Записывает в bFailedToCache значение false
1978       Если (bFailedToCache)
1980         Вызывает FailedToCacheList.Add(UncachedAssets[TickCacheIndex])
1982       Иначе
1984         Вызывает CacheParams.OnCached.ExecuteIfBound(UncachedAssets[TickCacheIndex])
1987       Операция — ++TickCacheIndex
1989     Иначе
1991       Вызывает FailedToCacheList.Add(UncachedAssets[TickCacheIndex])
1992       Операция — ++TickCacheIndex
1997   Если (TickCacheIndex == UncachedAssets.Num())
2000     Вызывает Finish()
2002   Иначе
2002     Если (ProgressNotification.IsValid())
2004       Объявляет — FFormatNamedArguments Args;
2005       Вызывает Args.Add(TEXT("Percent"), FText::AsPercent(GetCacheProgress()))
2006       Вызывает ProgressNotification.Pin()->SetText(FText::Format(LOCTEXT("BlueprintIndexProgress", "Indexing Blueprints... ({Percent})"), Args))
```

<a id="sym-739336"></a>

## FCacheAllBlueprintsTickableObject::Finish

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 2013 · function

```
void FCacheAllBlueprintsTickableObject::Finish()
```

AST · строки 2013–2033

```
2015 Если (AsyncIndexBuilderTask.IsValid())
2017   Вызывает AsyncIndexBuilderTask->EnsureCompletion()
2020 Если (ProgressNotification.IsValid())
2022   Вызывает ProgressNotification.Pin()->SetCompletionState(SNotificationItem::CS_Success)
2023   Вызывает ProgressNotification.Pin()->ExpireAndFadeout()
2025   Вызывает ProgressNotification.Pin()->SetText(LOCTEXT("BlueprintIndexComplete", "Finished indexing Blueprints!"))
2029 Вызывает CacheParams.OnFinished.ExecuteIfBound()
2032 Вызывает FRigVMFindInBlueprintSearchManager::Get().FinishedCachingBlueprints(CacheParams.OpType, CacheParams.OpFlags, TickCacheIndex, FailedToCacheList)
```

<a id="sym-739337"></a>

## FRigVMFindInBlueprintSearchManager::Get

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 2082 · function

```
FRigVMFindInBlueprintSearchManager & FRigVMFindInBlueprintSearchManager::Get()
```

Границы Ctags · строки 2082–2091

```
2084 Если (Instance == NULL)
2086   Записывает в Instance значение new FRigVMFindInBlueprintSearchManager()
2087   Вызывает Instance->Initialize()
2090 Возвращает *Instance
```

<a id="sym-739338"></a>

## FRigVMFindInBlueprintSearchManager::FRigVMFindInBlueprintSearchManager

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 2093 · function

```
FRigVMFindInBlueprintSearchManager::FRigVMFindInBlueprintSearchManager()
```

AST · строки 2093–2111

```
2094 Инициализирует — : AssetRegistryModule(nullptr) , CachingObject(nullptr) , AsyncTaskBatchSize(0) , bIsPausing(false) , bHasFirstSearchOccurred(false) , bEnableGatheringData(true) , bDisableDeferredIndexing(false) , bEnableCSVStatsProfiling(false) , bEnableDeveloperMenuTools(false) , bDisableSearchResultTemplates(false) , bDisableImmediateAssetDiscovery(false)
2106 Цикл — for (int32 TabIdx = 0; TabIdx < UE_ARRAY_COUNT(GlobalFindResultsTabIDs); TabIdx++)
2108   Объявляет — const FName TabID = FName(*FString::Printf(TEXT("GlobalFindResults_%02d"), TabIdx + 1));
2109   Записывает в GlobalFindResultsTabIDs[TabIdx] значение TabID
```

<a id="sym-739339"></a>

## FRigVMFindInBlueprintSearchManager::~FRigVMFindInBlueprintSearchManager

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 2113 · function

```
FRigVMFindInBlueprintSearchManager::~FRigVMFindInBlueprintSearchManager()
```

AST · строки 2113–2134

```
2115 Если (AssetRegistryModule)
2117   Объявляет — IAssetRegistry* AssetRegistry = AssetRegistryModule->TryGet();
2118   Если (AssetRegistry)
2120     Вызывает AssetRegistry->OnAssetAdded().RemoveAll(this)
2121     Вызывает AssetRegistry->OnAssetRemoved().RemoveAll(this)
2122     Вызывает AssetRegistry->OnAssetRenamed().RemoveAll(this)
2123     Вызывает AssetRegistry->OnFilesLoaded().RemoveAll(this)
2126 Вызывает FKismetEditorUtilities::OnBlueprintUnloaded.RemoveAll(this)
2127 Вызывает FCoreUObjectDelegates::GetPreGarbageCollectDelegate().RemoveAll(this)
2128 Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().RemoveAll(this)
2129 Вызывает FCoreUObjectDelegates::OnAssetLoaded.RemoveAll(this)
2130 Вызывает FCoreUObjectDelegates::ReloadCompleteDelegate.RemoveAll(this)
2133 Вызывает EnableGlobalFindResults(false)
```

<a id="sym-739340"></a>

## FRigVMFindInBlueprintSearchManager::Initialize

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 2136 · function

```
void FRigVMFindInBlueprintSearchManager::Initialize()
```

AST · строки 2136–2198

```
2139 Вызывает GConfig->GetInt(TEXT("BlueprintSearchSettings"), TEXT("AsyncTaskBatchSize"), AsyncTaskBatchSize, GEditorIni)
2140 Вызывает GConfig->GetBool(TEXT("BlueprintSearchSettings"), TEXT("bDisableDeferredIndexing"), bDisableDeferredIndexing, GEditorIni)
2141 Вызывает GConfig->GetBool(TEXT("BlueprintSearchSettings"), TEXT("bDisableThreadedIndexing"), bDisableThreadedIndexing, GEditorIni)
2142 Вызывает GConfig->GetBool(TEXT("BlueprintSearchSettings"), TEXT("bEnableCsvStatsProfiling"), bEnableCSVStatsProfiling, GEditorIni)
2143 Вызывает GConfig->GetBool(TEXT("BlueprintSearchSettings"), TEXT("bEnableDeveloperMenuTools"), bEnableDeveloperMenuTools, GEditorIni)
2144 Вызывает GConfig->GetBool(TEXT("BlueprintSearchSettings"), TEXT("bDisableSearchResultTemplates"), bDisableSearchResultTemplates, GEditorIni)
2145 Вызывает GConfig->GetBool(TEXT("BlueprintSearchSettings"), TEXT("bDisableImmediateAssetDiscovery"), bDisableImmediateAssetDiscovery, GEditorIni)
2147 Ветка препроцессора — #if CSV_PROFILER
2149   Если (bEnableCSVStatsProfiling)
2151     Вызывает FCsvProfiler::Get()->EnableCategoryByString(TEXT("RigVMFindInBlueprint"))
2152     Если (!FCsvProfiler::Get()->IsCapturing())
2154       Объявляет — const FString CaptureFolder = FPaths::ProfilingDir() + TEXT("CSV/RigVMFindInBlueprint");
2155       Вызывает FCsvProfiler::Get()->BeginCapture(-1, CaptureFolder)
2161 Если (!UE::IsSavingPackage() || (UE::IsSavingPackage() && FModuleManager::Get().IsModuleLoaded(TEXT("AssetRegistry"))))
2163   Записывает в AssetRegistryModule значение &FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"))
2164   Объявляет — IAssetRegistry* AssetRegistry = AssetRegistryModule->TryGet();
2165   Если (AssetRegistry)
2167     Вызывает AssetRegistry->OnFilesLoaded().AddRaw(this, &FRigVMFindInBlueprintSearchManager::OnAssetRegistryFilesLoaded)
2170 Иначе
2175   Если (!IsRunningCommandlet())
2177     Вызывает UE_LOGF(LogBlueprint, Warning, "Find-in-Blueprints could not pre-cache all unloaded Blueprints due to the Asset Registry module being unable to initialize because a package is currently being saved. Pre-cache will not be reattempted!")
2181 Вызывает FKismetEditorUtilities::OnBlueprintUnloaded.AddRaw(this, &FRigVMFindInBlueprintSearchManager::OnBlueprintUnloaded)
2183 Вызывает FCoreUObjectDelegates::GetPreGarbageCollectDelegate().AddRaw(this, &FRigVMFindInBlueprintSearchManager::PauseFindInBlueprintSearch)
2184 Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().AddRaw(this, &FRigVMFindInBlueprintSearchManager::UnpauseFindInBlueprintSearch)
2185 Вызывает FCoreUObjectDelegates::OnAssetLoaded.AddRaw(this, &FRigVMFindInBlueprintSearchManager::OnAssetLoaded)
2188 Вызывает FCoreUObjectDelegates::ReloadCompleteDelegate.AddRaw(this, &FRigVMFindInBlueprintSearchManager::OnReloadComplete)
2190 Если (!UE::IsSavingPackage() && AssetRegistryModule && (!bDisableImmediateAssetDiscovery || !AssetRegistryModule->GetRegistry().IsLoadingAssets()))
2193   Вызывает BuildCache()
2197 Вызывает EnableGlobalFindResults(true)
```

<a id="sym-739341"></a>

## FRigVMFindInBlueprintSearchManager::OnAssetAdded

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 2200 · function

```
void FRigVMFindInBlueprintSearchManager::OnAssetAdded(const FAssetData & InAssetData)
```

AST · строки 2200–2242

```
2202 Объявляет — const UClass* AssetClass = nullptr;
2204 Объявляет — TWeakObjectPtr<const UClass> FoundClass = CachedAssetClasses.FindRef(InAssetData.AssetClassPath);
2205 Если (FoundClass.IsValid())
2207   Записывает в AssetClass значение FoundClass.Get()
2209 Иначе
2211   Записывает в AssetClass значение InAssetData.GetClass()
2212   Если (AssetClass)
2214     Вызывает CachedAssetClasses.Add(InAssetData.AssetClassPath, TWeakObjectPtr<const UClass>(AssetClass))
2219 Объявляет — const IRigVMBlueprintAssetHandler* Handler = AssetClass ? FRigVMBlueprintAssetHandler::Get().FindHandler(AssetClass) : nullptr;
2222 Если (!Handler)
2224   Завершает вызов без значения
2227 Если (UObject* AssetObject = InAssetData.FastGetAsset(false))
2229   Если (ensureMsgf(AssetObject->IsA(AssetClass), TEXT("AssetClass (%s) matched handler, but does not match actual object type (%s) for asset: %s."), *AssetClass->GetName(), *AssetObject->GetClass()->GetName(), *AssetObject->GetPathName()))
2231     Объявляет — UBlueprint* Blueprint = Handler->RetrieveBlueprint(AssetObject);
2232     Если (Blueprint)
2234       Вызывает AddOrUpdateBlueprintSearchMetadata(Blueprint)
2238 Иначе
2238   Если (Handler->AssetContainsBlueprint(InAssetData))
2240     Вызывает AddUnloadedBlueprintSearchMetadata(InAssetData)
```

<a id="sym-739342"></a>

## FRigVMFindInBlueprintSearchManager::AddUnloadedBlueprintSearchMetadata

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 2244 · function

```
void FRigVMFindInBlueprintSearchManager::AddUnloadedBlueprintSearchMetadata(const FAssetData & InAssetData)
```

AST · строки 2244–2291

```
2247 Объявляет — FAssetDataTagMapSharedView::FFindTagResult Result = InAssetData.TagsAndValues.FindTag(FBlueprintTags::FindInBlueprintsData);
2248 Если (Result.IsSet())
2250   Если (bDisableImmediateAssetDiscovery)
2253     Вызывает ExtractUnloadedFiBData(InAssetData, nullptr, FBlueprintTags::FindInBlueprintsData, ERigVMFiBVersion::RIGVM_FIB_VER_NONE)
2255   Иначе
2258     Объявляет — FString FiBVersionedSearchData = Result.GetValue();
2259     Если (FiBVersionedSearchData.Len() == 0)
2261       Вызывает UnindexedAssets.Add(InAssetData.GetSoftObjectPath())
2263     Иначе
2265       Вызывает ExtractUnloadedFiBData(InAssetData, &FiBVersionedSearchData, NAME_None, ERigVMFiBVersion::RIGVM_FIB_VER_NONE)
2269 Иначе
2272   Объявляет — FAssetDataTagMapSharedView::FFindTagResult ResultLegacy = InAssetData.TagsAndValues.FindTag(FBlueprintTags::UnversionedFindInBlueprintsData);
2273   Если (ResultLegacy.IsSet())
2275     Если (bDisableImmediateAssetDiscovery)
2277       Вызывает ExtractUnloadedFiBData(InAssetData, nullptr, FBlueprintTags::UnversionedFindInBlueprintsData, ERigVMFiBVersion::RIGVM_FIB_VER_BASE)
2279     Иначе
2281       Объявляет — FString FiBUnversionedSearchData = ResultLegacy.GetValue();
2282       Вызывает ExtractUnloadedFiBData(InAssetData, &FiBUnversionedSearchData, NAME_None, ERigVMFiBVersion::RIGVM_FIB_VER_BASE)
2286   Иначе
2288     Вызывает UnindexedAssets.Add(InAssetData.GetSoftObjectPath())
```

<a id="sym-739343"></a>

## FRigVMFindInBlueprintSearchManager::ProcessEncodedValueForUnloadedBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 2293 · function

```
bool FRigVMFindInBlueprintSearchManager::ProcessEncodedValueForUnloadedBlueprint(FRigVMSearchData & SearchData)
```

AST · строки 2293–2331

```
2295 Объявляет — const FString AssetPath = SearchData.AssetPath.ToString();
2296 Объявляет — FString TempEncodedString;
2297 Если (!SearchData.AssetKeyForValue.IsNone() && SearchData.Value.IsEmpty())
2300   Объявляет — FAssetData AssetData;
2301   Записывает в AssetData значение AssetRegistryModule->Get().GetAssetByObjectPath(SearchData.AssetPath, true)
2302   Если (ensure(AssetData.IsValid()))
2304     Объявляет — FAssetDataTagMapSharedView::FFindTagResult Result = AssetData.TagsAndValues.FindTag(SearchData.AssetKeyForValue);
2305     Если (Result.IsSet())
2308       Записывает в TempEncodedString значение Result.GetValue()
2311   Если (TempEncodedString.Len() == 0)
2314     Вызывает UE_LOGF(LogRigVMFindInBlueprint, Warning, "%ls AssetData loaded with %ls has an invalid FiB tag!", *AssetData.GetSoftObjectPath().ToString(), *AssetPath)
2316     Возвращает false
2320 Объявляет — const FString& EncodedString = !TempEncodedString.IsEmpty() ? TempEncodedString : SearchData.Value;
2321 Если (FiBSerializationHelpers::ValidateSearchDataVersionInfo(AssetPath, EncodedString, SearchData.VersionInfo))
2324   Записывает в SearchData.ImaginaryBlueprint значение MakeShareable(new FRigVMImaginaryBlueprint(FPaths::GetBaseFilename(AssetPath), AssetPath, SearchData.ParentClass, SearchData.Interfaces, EncodedString, SearchData.VersionInfo))
2325   Вызывает SearchData.ClearEncodedValue()
2327   Возвращает true
2330 Возвращает false
```

<a id="sym-739344"></a>

## FRigVMFindInBlueprintSearchManager::ExtractUnloadedFiBData

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 2333 · function

```
void FRigVMFindInBlueprintSearchManager::ExtractUnloadedFiBData(const FAssetData & InAssetData,FString * InFiBData,FName InKeyForFiBData,ERigVMFiBVersion InFiBDataVersion)
```

AST · строки 2333–2425

```
2335 Вызывает CSV_SCOPED_TIMING_STAT(RigVMFindInBlueprint, ExtractUnloadedFiBData)
2336 Вызывает CSV_CUSTOM_STAT(RigVMFindInBlueprint, ExtractUnloadedCountThisFrame, 1, ECsvCustomStatOp::Accumulate)
2339 Объявляет — FRigVMSearchData SearchData = GetSearchDataForAssetPath(InAssetData.GetSoftObjectPath());
2340 Если (SearchData.IsValid() && !SearchData.IsMarkedForDeletion())
2342   Завершает вызов без значения
2345 Объявляет — FRigVMSearchData NewSearchData;
2346 Записывает в NewSearchData.AssetPath значение InAssetData.GetSoftObjectPath()
2347 Вызывает InAssetData.GetTagValue(FBlueprintTags::ParentClassPath, NewSearchData.ParentClass)
2349 Объявляет — const FString ImplementedInterfaces = InAssetData.GetTagValueRef<FString>(FBlueprintTags::ImplementedInterfaces);
2350 Если (!ImplementedInterfaces.IsEmpty())
2363   Объявляет — auto FindSubStringPosLambda = [&ImplementedInterfaces](const FString& InSubString, int32 StartPosition) -> int32 { return ImplementedInterfaces.Find(InSubString, ESearchCase::CaseSensitive, ESearchDir::FromStart, StartPosition); };
2368   Объявляет — static const FString InterfaceFieldName = GET_MEMBER_NAME_STRING_CHECKED(FBPInterfaceDescription, Interface);
2370   Объявляет — int32 CurPos = FindSubStringPosLambda(InterfaceFieldName, 0);
2371   Цикл с условием — while (CurPos != INDEX_NONE)
2373     Записывает в CurPos значение FindSubStringPosLambda(TEXT("="), CurPos)
2374     Если (CurPos != INDEX_NONE)
2376       Записывает в CurPos значение FindSubStringPosLambda(TEXT("."), CurPos)
2377       Если (CurPos != INDEX_NONE)
2379         Объявляет — const int32 StartPos = CurPos + 1;
2380         Записывает в CurPos значение FindSubStringPosLambda(TEXT("\'"), StartPos)
2381         Если (CurPos != INDEX_NONE)
2383           Объявляет — const FString InterfaceName = ImplementedInterfaces.Mid(StartPos, CurPos - StartPos);
2384           Если (!InterfaceName.IsEmpty())
2386             Вызывает NewSearchData.Interfaces.Add(InterfaceName.TrimQuotes())
2389           Записывает в CurPos значение FindSubStringPosLambda(InterfaceFieldName, CurPos + 1)
2396 Если (InFiBData)
2398   Записывает в NewSearchData.Value значение MoveTemp(*InFiBData)
2400 Иначе
2402   Вызывает NewSearchData.Value.Empty()
2405 Записывает в NewSearchData.AssetKeyForValue значение InKeyForFiBData
2408 Записывает в NewSearchData.VersionInfo.FiBDataVersion значение InFiBDataVersion
2411 Если (!bDisableDeferredIndexing && !bDisableThreadedIndexing && NewSearchData.HasEncodedValue())
2414   Вызывает PendingAssets.Add(NewSearchData.AssetPath)
2416 Иначе
2419   Обновляет NewSearchData.StateFlags операцией |= с ERigVMSearchDataStateFlags::IsIndexed
2423 Объявляет — const bool bAllowNewEntry = true;
2424 Вызывает ApplySearchDataToDatabase(MoveTemp(NewSearchData), bAllowNewEntry)
```

<a id="sym-739345"></a>

## FRigVMFindInBlueprintSearchManager::ExtractUnloadedFiBData::__anonf8a922720402

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 2364 · function

```
int32 FRigVMFindInBlueprintSearchManager::ExtractUnloadedFiBData::__anonf8a922720402(const FString& InSubString, int32 StartPosition)
```

Лямбда AST · строки 2364–2366

```
2363 Захват лямбды — [&ImplementedInterfaces]
2365 Возвращает ImplementedInterfaces.Find(InSubString, ESearchCase::CaseSensitive, ESearchDir::FromStart, StartPosition)
```

<a id="sym-739346"></a>

## FRigVMFindInBlueprintSearchManager::GetSearchDataForIndex

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 2427 · function

```
FRigVMSearchData FRigVMFindInBlueprintSearchManager::GetSearchDataForIndex(int32 CacheIndex)
```

AST · строки 2427–2437

```
2429 Объявляет — FScopeLock ScopeLock(&SafeModifyCacheCriticalSection);
2431 Если (CacheIndex >= 0 && CacheIndex < SearchArray.Num())
2433   Возвращает SearchArray[CacheIndex]
2436 Возвращает FRigVMSearchData()
```

<a id="sym-739347"></a>

## FRigVMFindInBlueprintSearchManager::GetSearchDataForAssetPath

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 2439 · function

```
FRigVMSearchData FRigVMFindInBlueprintSearchManager::GetSearchDataForAssetPath(const FSoftObjectPath & InAssetPath)
```

AST · строки 2439–2455

```
2441 Объявляет — FScopeLock ScopeLock(&SafeModifyCacheCriticalSection);
2443 Объявляет — const int32* ArrayIdx = SearchMap.Find(InAssetPath);
2444 Если (ArrayIdx)
2446   Вызывает checkf(*ArrayIdx < SearchArray.Num(), TEXT("ArrayIdx:%d, SearchArray.Num():%d"), *ArrayIdx, SearchArray.Num())
2451   Возвращает SearchArray[*ArrayIdx]
2454 Возвращает FRigVMSearchData()
```

<a id="sym-739348"></a>

## FRigVMFindInBlueprintSearchManager::ApplySearchDataToDatabase

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 2457 · function

```
void FRigVMFindInBlueprintSearchManager::ApplySearchDataToDatabase(FRigVMSearchData InSearchData,bool bAllowNewEntry)
```

AST · строки 2457–2480

```
2459 Объявляет — FScopeLock ScopeLock(&SafeModifyCacheCriticalSection);
2461 Объявляет — const int32* ArrayIdx = SearchMap.Find(InSearchData.AssetPath);
2462 Если (ArrayIdx)
2464   Вызывает checkf(*ArrayIdx < SearchArray.Num(), TEXT("ArrayIdx:%d, SearchArray.Num():%d"), *ArrayIdx, SearchArray.Num())
2469   Записывает в SearchArray[*ArrayIdx] значение MoveTemp(InSearchData)
2471 Иначе
2471   Если (bAllowNewEntry)
2473     Объявляет — FSoftObjectPath AssetPath = InSearchData.AssetPath;
2475     Объявляет — int32 ArrayIndex = SearchArray.Add(MoveTemp(InSearchData));
2478     Вызывает SearchMap.Add(AssetPath, ArrayIndex)
```

<a id="sym-739349"></a>

## FRigVMFindInBlueprintSearchManager::RemoveBlueprintByPath

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 2482 · function

```
void FRigVMFindInBlueprintSearchManager::RemoveBlueprintByPath(const FSoftObjectPath & InPath)
```

AST · строки 2482–2493

```
2484 Объявляет — FScopeLock ScopeLock(&SafeModifyCacheCriticalSection);
2486 Объявляет — int32* SearchIdx = SearchMap.Find(InPath);
2488 Если (SearchIdx)
2491   Обновляет SearchArray[*SearchIdx].StateFlags операцией |= с ERigVMSearchDataStateFlags::WasRemoved
```

<a id="sym-739350"></a>

## FRigVMFindInBlueprintSearchManager::OnAssetRemoved

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 2494 · function

```
void FRigVMFindInBlueprintSearchManager::OnAssetRemoved(const struct FAssetData & InAssetData)
```

AST · строки 2494–2500

```
2496 Если (InAssetData.IsAssetLoaded())
2498   Вызывает RemoveBlueprintByPath(InAssetData.GetSoftObjectPath())
```

<a id="sym-739351"></a>

## FRigVMFindInBlueprintSearchManager::OnAssetRenamed

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 2502 · function

```
void FRigVMFindInBlueprintSearchManager::OnAssetRenamed(const struct FAssetData & InAssetData,const FString & InOldName)
```

AST · строки 2502–2509

```
2505 Если (InAssetData.IsAssetLoaded())
2507   Вызывает RemoveBlueprintByPath(FSoftObjectPath(InOldName))
```

<a id="sym-739352"></a>

## FRigVMFindInBlueprintSearchManager::OnAssetRegistryFilesLoaded

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 2511 · function

```
void FRigVMFindInBlueprintSearchManager::OnAssetRegistryFilesLoaded()
```

AST · строки 2511–2533

```
2513 Вызывает CSV_EVENT(RigVMFindInBlueprint, TEXT("OnAssetRegistryFilesLoaded"))
2517 Если (bDisableImmediateAssetDiscovery)
2519   Вызывает BuildCache()
2522 Если (!IsCacheInProgress() && PendingAssets.Num() == 0)
2525   Перебор — for (TWeakPtr<SRigVMFindInBlueprints> FindResultsPtr : GlobalFindResults)
2527     Если (FindResultsPtr.IsValid())
2529       Вызывает FindResultsPtr.Pin()->OnCacheComplete(ERigVMFiBCacheOpType::CachePendingAssets, ERigVMFiBCacheOpFlags::None)
```

<a id="sym-739353"></a>

## FRigVMFindInBlueprintSearchManager::OnAssetLoaded

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 2535 · function

```
void FRigVMFindInBlueprintSearchManager::OnAssetLoaded(UObject * InAsset)
```

AST · строки 2535–2563

```
2537 Объявляет — const IRigVMBlueprintAssetHandler* Handler = FRigVMBlueprintAssetHandler::Get().FindHandler(InAsset->GetClass());
2538 Объявляет — UBlueprint* BlueprintObject = Handler ? Handler->RetrieveBlueprint(InAsset) : nullptr;
2540 Если (BlueprintObject)
2542   Объявляет — FSoftObjectPath AssetPath(InAsset);
2547   Объявляет — FRigVMSearchData SearchData = GetSearchDataForAssetPath(AssetPath);
2550   Если (SearchData.IsValid())
2553     Вызывает ensureMsgf(!SearchData.Blueprint.IsValid() || SearchData.Blueprint == BlueprintObject, TEXT("Blueprint in database has path %s and is being stomped by %s"), *(SearchData.AssetPath.ToString()), *AssetPath.ToString())
2554     Вызывает ensureMsgf(!SearchData.Blueprint.IsValid() || SearchData.AssetPath == AssetPath, TEXT("Blueprint in database has path %s and is being stomped by %s"), *(SearchData.AssetPath.ToString()), *AssetPath.ToString())
2555     Записывает в SearchData.Blueprint значение BlueprintObject
2558     Вызывает ApplySearchDataToDatabase(MoveTemp(SearchData))
2561   Вызывает UnindexedAssets.Remove(AssetPath)
```

<a id="sym-739354"></a>

## FRigVMFindInBlueprintSearchManager::OnBlueprintUnloaded

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 2565 · function

```
void FRigVMFindInBlueprintSearchManager::OnBlueprintUnloaded(UBlueprint * InBlueprint)
```

AST · строки 2565–2641

```
2567 Если (InBlueprint)
2570   Если (InBlueprint->HasAnyFlags(RF_Transient))
2572     Объявляет — FScopeLock ScopeLock(&SafeModifyCacheCriticalSection);
2575     Цикл — for (int32 SearchIdx = 0; SearchIdx < SearchArray.Num(); ++SearchIdx)
2577       Если (SearchArray[SearchIdx].Blueprint.Get() == InBlueprint)
2580         Вызывает SearchMap.Remove(SearchArray[SearchIdx].AssetPath)
2583         Обновляет SearchArray[SearchIdx].StateFlags операцией |= с ERigVMSearchDataStateFlags::WasRemoved
2584         Выходит из ближайшего цикла или switch — break;
2588     Завершает вызов без значения
2592   Если (InBlueprint->HasAnyFlags(RF_NewerVersionExists))
2594     Завершает вызов без значения
2598   Если (const UObject* AssetObject = GetAssetObject(InBlueprint))
2601     Объявляет — const FSoftObjectPath AssetPath{AssetObject};
2602     Вызывает RemoveBlueprintByPath(AssetPath)
2605     Если (ensure(AssetRegistryModule != nullptr))
2607       Объявляет — const bool bIncludeOnlyOnDiskAssets = true;
2608       Объявляет — FAssetData AssetData = AssetRegistryModule->Get().GetAssetByObjectPath(AssetPath, bIncludeOnlyOnDiskAssets);
2609       Если (AssetData.IsValid() && AssetData.IsAssetLoaded())
2612         Объявляет — const FString PackageName = AssetData.PackageName.ToString();
2613         Если (FPackageName::IsValidLongPackageName(PackageName))
2615           Объявляет — FPackagePath PackagePath;
2616           Если (FPackagePath::TryFromPackageName(PackageName, PackagePath))
2618             Объявляет — FPackagePath OutPackagePath;
2619             Объявляет — const FPackageName::EPackageLocationFilter PackageLocation = FPackageName::DoesPackageExistEx(PackagePath, FPackageName::EPackageLocationFilter::Any, /*bMatchCaseOnDisk*/ false, &OutPackagePath);
2620             Если (PackageLocation != FPackageName::EPackageLocationFilter::None)
2622               Если (PackageLocation == FPackageName::EPackageLocationFilter::FileSystem && OutPackagePath.HasLocalPath())
2624                 Объявляет — TArray<FString> FilesToScan = { OutPackagePath.GetLocalFullPath() };
2625                 Вызывает AssetRegistryModule->Get().ScanModifiedAssetFiles(FilesToScan)
2627                 Записывает в AssetData значение AssetRegistryModule->Get().GetAssetByObjectPath(AssetPath, bIncludeOnlyOnDiskAssets)
2630               Если (AssetData.IsValid())
2632                 Вызывает AddUnloadedBlueprintSearchMetadata(AssetData)
```

<a id="sym-739355"></a>

## FRigVMFindInBlueprintSearchManager::OnReloadComplete

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 2643 · function

```
void FRigVMFindInBlueprintSearchManager::OnReloadComplete(EReloadCompleteReason Reason)
```

Передаёт управление CachedAssetClasses.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2643–2646

```
2645 Вызывает CachedAssetClasses.Reset()
```

<a id="sym-739356"></a>

## FRigVMFindInBlueprintSearchManager::AddOrUpdateBlueprintSearchMetadata

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 2648 · function

```
void FRigVMFindInBlueprintSearchManager::AddOrUpdateBlueprintSearchMetadata(UBlueprint * InBlueprint,ERigVMAddOrUpdateBlueprintSearchMetadataFlags InFlags,ERigVMFiBVersion InVersion)
```

AST · строки 2648–2751

```
2650 Вызывает CSV_SCOPED_TIMING_STAT(RigVMFindInBlueprint, AddOrUpdateBlueprintSearchMetadata)
2651 Вызывает CSV_CUSTOM_STAT(RigVMFindInBlueprint, AddOrUpdateCountThisFrame, 1, ECsvCustomStatOp::Accumulate)
2653 Вызывает check(InBlueprint)
2655 Объявляет — const bool bIsTransientBlueprint = InBlueprint->HasAnyFlags(RF_Transient) || InBlueprint->IsInPackage(GetTransientPackage());
2663 Если (!bEnableGatheringData || bIsTransientBlueprint || InBlueprint->HasAnyFlags(RF_NeedLoad | RF_NeedPostLoad) || InBlueprint->GetOutermost()->HasAnyPackageFlags(PKG_ForDiffing | PKG_PlayInEditor))
2668   Завершает вызов без значения
2672 Объявляет — const bool bForceRecache = EnumHasAllFlags(InFlags, ERigVMAddOrUpdateBlueprintSearchMetadataFlags::ForceRecache);
2673 Объявляет — const bool bClearCachedValue = EnumHasAllFlags(InFlags, ERigVMAddOrUpdateBlueprintSearchMetadataFlags::ClearCachedValue);
2675 Объявляет — UObject* AssetObject = GetAssetObject(InBlueprint);
2677 Вызывает check(AssetObject)
2679 Объявляет — FSoftObjectPath AssetPath(AssetObject);
2680 Объявляет — FRigVMSearchData SearchData = GetSearchDataForAssetPath(AssetPath);
2682 Если (SearchData.IsValid())
2684   Записывает в SearchData.Blueprint значение InBlueprint
2685   Обновляет SearchData.StateFlags операцией &= с ~(ERigVMSearchDataStateFlags::IsIndexed | ERigVMSearchDataStateFlags::WasRemoved)
2687 Иначе
2689   Записывает в SearchData значение FRigVMSearchData()
2690   Записывает в SearchData.AssetPath значение AssetPath
2691   Записывает в SearchData.Blueprint значение InBlueprint
2695 Если (FProperty* ParentClassProp = InBlueprint->GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UBlueprint, ParentClass)))
2697   Вызывает ParentClassProp->ExportTextItem_Direct(SearchData.ParentClass, ParentClassProp->ContainerPtrToValuePtr<uint8>(InBlueprint), nullptr, InBlueprint, 0)
2700 Если (SearchData.IsValid())
2703   Вызывает SearchData.ClearEncodedValue()
2706   Записывает в SearchData.VersionInfo значение FRigVMSearchDataVersionInfo::Current
2707   Если (InVersion != ERigVMFiBVersion::RIGVM_FIB_VER_NONE)
2709     Записывает в SearchData.VersionInfo.FiBDataVersion значение InVersion
2713   Если (bForceRecache || bClearCachedValue || IsUnindexedCacheInProgress() || bDisableDeferredIndexing)
2716     Если (!bClearCachedValue && InBlueprint->SkeletonGeneratedClass != nullptr)
2718       Объявляет — using namespace BlueprintSearchMetaDataHelpers;
2721       Записывает в SearchData.Value значение GatherBlueprintSearchMetadata<FRigVMFindInBlueprintJsonWriter>(InBlueprint, SearchData.VersionInfo.FiBDataVersion)
2727     Если (bDisableDeferredIndexing || bDisableThreadedIndexing || SearchData.Value.Len() == 0)
2730       Обновляет SearchData.StateFlags операцией |= с ERigVMSearchDataStateFlags::IsIndexed
2733       Вызывает PendingAssets.Remove(AssetPath)
2735     Иначе
2735       Если (!bDisableThreadedIndexing)
2738         Вызывает PendingAssets.Add(AssetPath)
2741   Иначе
2741     Если (!bDisableDeferredIndexing)
2744       Вызывает PendingAssets.Add(AssetPath)
2748   Объявляет — const bool bAllowNewEntry = true;
2749   Вызывает ApplySearchDataToDatabase(MoveTemp(SearchData), bAllowNewEntry)
```

<a id="sym-739357"></a>

## FRigVMFindInBlueprintSearchManager::FindSearchQuery

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 2753 · function

```
FRigVMFindInBlueprintSearchManager::FActiveSearchQueryPtr FRigVMFindInBlueprintSearchManager::FindSearchQuery(const class FRigVMStreamSearch * InSearchOriginator) const
```

AST · строки 2753–2759

```
2756 Объявляет — FScopeLock ScopeLock(&SafeQueryModifyCriticalSection);
2758 Возвращает ActiveSearchQueries.FindRef(InSearchOriginator)
```

<a id="sym-739358"></a>

## FRigVMFindInBlueprintSearchManager::GetNextSearchDataForQuery

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 2761 · function

```
FRigVMSearchData FRigVMFindInBlueprintSearchManager::GetNextSearchDataForQuery(const FRigVMStreamSearch * SearchOriginator,FActiveSearchQueryPtr SearchQuery,bool bCheckDeferredList)
```

AST · строки 2761–2870

```
2763 Вызывает check(SearchOriginator)
2766 Если (SearchOriginator->WasStopped())
2768   Возвращает FRigVMSearchData()
2772 Объявляет — FRigVMSearchData SearchData = GetSearchDataForIndex(SearchQuery->NextIndex);
2773 Цикл с условием — while (SearchData.IsValid())
2776   Операция — ++SearchQuery->NextIndex
2779   Если (!SearchData.IsIndexingCompleted())
2781     Вызывает SearchQuery->DeferredAssetPaths.Enqueue(SearchData.AssetPath)
2783   Иначе
2783     Если (!SearchData.IsMarkedForDeletion())
2786       Выходит из ближайшего цикла или switch — break;
2790   Записывает в SearchData значение GetSearchDataForIndex(SearchQuery->NextIndex)
2794 Если (!SearchData.IsValid() && bCheckDeferredList)
2796   Объявляет — FSoftObjectPath AssetPath, FirstAssetPath;
2797   Цикл с условием — while (SearchQuery->DeferredAssetPaths.Dequeue(AssetPath))
2800     Если (AssetPath.IsNull())
2802       Переходит к следующей итерации — continue;
2804     Иначе
2804       Если (AssetPath == FirstAssetPath)
2806         Если (bIsPausing)
2809           Вызывает BlockSearchQueryIfPaused()
2811         Иначе
2814           Вызывает FPlatformProcess::Sleep(0.1f)
2818         Если (SearchOriginator->WasStopped())
2820           Возвращает FRigVMSearchData()
2824         Записывает в SearchData значение GetNextSearchDataForQuery(SearchOriginator, SearchQuery, /*bCheckDeferredList = */false)
2825         Если (SearchData.IsValid())
2828           Выходит из ближайшего цикла или switch — break;
2832     Записывает в SearchData значение GetSearchDataForAssetPath(AssetPath)
2833     Если (SearchData.IsValid() && !SearchData.IsMarkedForDeletion())
2836       Если (!SearchData.IsIndexingCompleted())
2839         Если (IsCacheInProgress() || PendingAssets.Contains(AssetPath) || AssetsToIndexOnFirstSearch.Contains(AssetPath))
2841           Вызывает SearchQuery->DeferredAssetPaths.Enqueue(AssetPath)
2843         Иначе
2845           Вызывает UE_LOGF(LogRigVMFindInBlueprint, Warning, "%ls has been unexpectedly excluded from indexing and will not be included in the search.", *AssetPath.ToString())
2849         Если (FirstAssetPath.IsNull())
2851           Записывает в FirstAssetPath значение AssetPath
2854       Иначе
2857         Выходит из ближайшего цикла или switch — break;
2864 Если (SearchData.IsValid())
2866   Операция — ++SearchQuery->SearchCount
2869 Возвращает SearchData
```

<a id="sym-739359"></a>

## FRigVMFindInBlueprintSearchManager::BlockSearchQueryIfPaused

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 2872 · function

```
void FRigVMFindInBlueprintSearchManager::BlockSearchQueryIfPaused()
```

AST · строки 2872–2882

```
2875 Если (bIsPausing == true)
2878   Вызывает ActiveSearchCounter.Decrement()
2879   Объявляет — FScopeLock ScopeLock(&PauseThreadsCriticalSection);
2880   Вызывает ActiveSearchCounter.Increment()
```

<a id="sym-739360"></a>

## FRigVMFindInBlueprintSearchManager::BeginSearchQuery

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 2884 · function

```
void FRigVMFindInBlueprintSearchManager::BeginSearchQuery(const FRigVMStreamSearch * InSearchOriginator)
```

AST · строки 2884–2903

```
2886 Если (AssetRegistryModule == nullptr)
2888   Вызывает UE_LOGF(LogBlueprint, Warning, "Find-in-Blueprints was not fully initialized, possibly due to problems being initialized while saving a package. Please explicitly initialize earlier!")
2892 Записывает в bHasFirstSearchOccurred значение true
2895 Объявляет — FScopeLock ScopeLock(&PauseThreadsCriticalSection);
2896 Объявляет — FScopeLock ScopeLock2(&SafeQueryModifyCriticalSection);
2898 Объявляет — FActiveSearchQueryPtr NewSearchQuery = MakeShared<FActiveSearchQuery, ESPMode::ThreadSafe>();
2899 Вызывает check(NewSearchQuery.IsValid())
2901 Вызывает ActiveSearchCounter.Increment()
2902 Вызывает ActiveSearchQueries.Add(InSearchOriginator, NewSearchQuery)
```

<a id="sym-739361"></a>

## FRigVMFindInBlueprintSearchManager::ContinueSearchQuery

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 2905 · function

```
bool FRigVMFindInBlueprintSearchManager::ContinueSearchQuery(const FRigVMStreamSearch * InSearchOriginator,FRigVMSearchData & OutSearchData)
```

AST · строки 2905–2961

```
2908 Вызывает BlockSearchQueryIfPaused()
2910 Вызывает check(InSearchOriginator)
2913 Если (InSearchOriginator->WasStopped())
2915   Возвращает false
2919 Объявляет — FActiveSearchQueryPtr SearchQuery = FindSearchQuery(InSearchOriginator);
2920 Если (!SearchQuery.IsValid())
2923   Возвращает false
2927 Объявляет — const bool bCheckDeferredList = true;
2928 Объявляет — FRigVMSearchData SearchData = GetNextSearchDataForQuery(InSearchOriginator, SearchQuery, bCheckDeferredList);
2929 Если (SearchData.IsValid())
2932   Если (bDisableDeferredIndexing || bDisableThreadedIndexing)
2935     Объявляет — FScopeLock Lock(&SafeModifyCacheCriticalSection);
2938     Записывает в SearchData значение GetSearchDataForAssetPath(SearchData.AssetPath)
2941     Если (SearchData.IsValid() && SearchData.HasEncodedValue())
2943       Если (ProcessEncodedValueForUnloadedBlueprint(SearchData))
2945         Вызывает check(SearchData.ImaginaryBlueprint.IsValid())
2948         Вызывает SearchData.ImaginaryBlueprint->EnableInterlockedParsing()
2952       Вызывает ApplySearchDataToDatabase(SearchData)
2956   Записывает в OutSearchData значение SearchData
2957   Возвращает true
2960 Возвращает false
```

<a id="sym-739362"></a>

## FRigVMFindInBlueprintSearchManager::EnsureSearchQueryEnds

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 2963 · function

```
void FRigVMFindInBlueprintSearchManager::EnsureSearchQueryEnds(const class FRigVMStreamSearch * InSearchOriginator)
```

AST · строки 2963–2974

```
2966 Объявляет — FScopeLock ScopeLock(&SafeQueryModifyCriticalSection);
2969 Если (ActiveSearchQueries.Contains(InSearchOriginator))
2971   Вызывает ActiveSearchQueries.Remove(InSearchOriginator)
2972   Вызывает ActiveSearchCounter.Decrement()
```

<a id="sym-739363"></a>

## FRigVMFindInBlueprintSearchManager::GetPercentComplete

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 2976 · function

```
float FRigVMFindInBlueprintSearchManager::GetPercentComplete(const FRigVMStreamSearch * InSearchOriginator) const
```

AST · строки 2976–2989

```
2978 Объявляет — FScopeLock ScopeLock(&SafeQueryModifyCriticalSection);
2979 Объявляет — FActiveSearchQueryPtr SearchQuery = FindSearchQuery(InSearchOriginator);
2981 Объявляет — float ReturnPercent = 0.0f;
2983 Если (SearchQuery.IsValid())
2985   Записывает в ReturnPercent значение (float)SearchQuery->SearchCount / (float)SearchArray.Num()
2988 Возвращает ReturnPercent
```

<a id="sym-739364"></a>

## FRigVMFindInBlueprintSearchManager::QuerySingleBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 2991 · function

```
FRigVMSearchData FRigVMFindInBlueprintSearchManager::QuerySingleBlueprint(UBlueprint * InBlueprint,bool bInRebuildSearchData)
```

AST · строки 2991–3027

```
2996 Объявляет — const bool bIsDiffingBlueprint = InBlueprint->GetOutermost()->HasAnyPackageFlags(PKG_ForDiffing);
2997 Если (!bIsDiffingBlueprint)
2999   Если (bInRebuildSearchData)
3002     Вызывает AddOrUpdateBlueprintSearchMetadata(InBlueprint, ERigVMAddOrUpdateBlueprintSearchMetadataFlags::ForceRecache)
3005   Объявляет — UObject* AssetObject = GetAssetObject(InBlueprint);
3006   Вызывает check(AssetObject)
3008   Объявляет — FSoftObjectPath Key(AssetObject);
3009   Объявляет — FRigVMSearchData SearchData = GetSearchDataForAssetPath(Key);
3010   Если (SearchData.IsValid())
3012     Возвращает SearchData
3014   Иначе
3014     Если (bInRebuildSearchData)
3018       Вызывает UE_LOGF(LogBlueprint, Warning, "Attempted to query a Blueprint (%ls) that was not re-indexed even after rebuilding. No results can be returned.", *InBlueprint->GetPathName())
3021 Иначе
3024   Вызывает UE_LOGF(LogBlueprint, Warning, "Attempted to query an old Blueprint package opened for diffing!")
3026 Возвращает FRigVMSearchData()
```

<a id="sym-739365"></a>

## FRigVMFindInBlueprintSearchManager::PauseFindInBlueprintSearch

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 3029 · function

```
void FRigVMFindInBlueprintSearchManager::PauseFindInBlueprintSearch()
```

AST · строки 3029–3054

```
3032 Вызывает PauseThreadsCriticalSection.Lock()
3033 Записывает в bIsPausing значение true
3038 Вызывает check(IsInGameThread())
3039 Объявляет — FTaskGraphInterface& TaskGraphInterface = FTaskGraphInterface::Get();
3042 Цикл с условием — while(ActiveSearchCounter.GetValue() > 0)
3046   Если (TaskGraphInterface.IsThreadProcessingTasks(ENamedThreads::GameThread))
3048     Вызывает TaskGraphInterface.ProcessThreadUntilIdle(ENamedThreads::GameThread)
3052   Вызывает FPlatformProcess::Sleep(0.1f)
```

<a id="sym-739366"></a>

## FRigVMFindInBlueprintSearchManager::UnpauseFindInBlueprintSearch

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 3056 · function

```
void FRigVMFindInBlueprintSearchManager::UnpauseFindInBlueprintSearch()
```

AST · строки 3056–3064

```
3059 Вызывает CleanCache()
3060 Записывает в bIsPausing значение false
3063 Вызывает PauseThreadsCriticalSection.Unlock()
```

<a id="sym-739367"></a>

## FRigVMFindInBlueprintSearchManager::CleanCache

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 3066 · function

```
void FRigVMFindInBlueprintSearchManager::CleanCache()
```

AST · строки 3066–3143

```
3069 Объявляет — TMap<const FRigVMStreamSearch*, FSoftObjectPath> CacheQueries;
3070 Цикл — for( auto It = ActiveSearchQueries.CreateIterator() ; It ; ++It )
3072   Объявляет — const FRigVMStreamSearch* ActiveSearch = It.Key();
3073   Вызывает check(ActiveSearch)
3075   Объявляет — FActiveSearchQueryPtr SearchQuery = FindSearchQuery(ActiveSearch);
3076   Если (SearchQuery.IsValid())
3080     Объявляет — const bool bCheckDeferredList = false;
3081     Объявляет — FRigVMSearchData SearchData = GetNextSearchDataForQuery(ActiveSearch, SearchQuery, bCheckDeferredList);
3082     Если (SearchData.IsValid())
3084       Объявляет — FSoftObjectPath CachePath = SearchData.AssetPath;
3085       Вызывает CacheQueries.Add(ActiveSearch, CachePath)
3091 Объявляет — TMap<FSoftObjectPath, int32> NewSearchMap;
3092 Объявляет — TArray<FRigVMSearchData> NewSearchArray;
3095 Объявляет — FScopeLock Lock(&SafeModifyCacheCriticalSection);
3097 Перебор — for(const TPair<FSoftObjectPath, int32>& SearchValuePair : SearchMap)
3102   Объявляет — const bool bEvenIfPendingKill = true;
3103   Объявляет — FRigVMSearchData& SearchData = SearchArray[SearchValuePair.Value];
3104   Если (!SearchData.IsValid() || SearchData.IsMarkedForDeletion() || SearchData.Blueprint.IsStale() || (SearchData.Blueprint.IsValid(bEvenIfPendingKill) && !IsValid(SearchData.Blueprint.Get(bEvenIfPendingKill))))
3110     Вызывает PendingAssets.Remove(SearchData.AssetPath)
3111     Вызывает UnindexedAssets.Remove(SearchData.AssetPath)
3113   Иначе
3116     Вызывает NewSearchMap.Add(SearchValuePair.Key, NewSearchArray.Add(MoveTemp(SearchData)))
3120 Записывает в SearchMap значение MoveTemp( NewSearchMap )
3121 Записывает в SearchArray значение MoveTemp( NewSearchArray )
3124 Перебор — for( auto& CacheQuery : CacheQueries )
3126   Объявляет — int32 NewMappedIndex = 0;
3128   Если (!CacheQuery.Value.IsNull())
3130     Объявляет — int32* NewMappedIndexPtr = SearchMap.Find(CacheQuery.Value);
3131     Вызывает check(NewMappedIndexPtr)
3133     Записывает в NewMappedIndex значение *NewMappedIndexPtr
3135   Иначе
3137     Записывает в NewMappedIndex значение SearchArray.Num()
3141   Записывает в (ActiveSearchQueries.FindRef(CacheQuery.Key))->NextIndex значение NewMappedIndex
```

<a id="sym-739368"></a>

## FRigVMFindInBlueprintSearchManager::BuildCache

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 3145 · function

```
void FRigVMFindInBlueprintSearchManager::BuildCache()
```

AST · строки 3145–3180

```
3147 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRigVMFindInBlueprintSearchManager::BuildCache)
3149 Если (!ensure(AssetRegistryModule))
3151   Завершает вызов без значения
3154 Объявляет — IAssetRegistry* AssetRegistry = AssetRegistryModule->TryGet();
3155 Если (!AssetRegistry)
3157   Завершает вызов без значения
3160 Объявляет — TArray< FAssetData > BlueprintAssets;
3161 Объявляет — FARFilter ClassFilter;
3162 Записывает в ClassFilter.bRecursiveClasses значение true
3164 Перебор — for (FTopLevelAssetPath ClassPathName : FRigVMBlueprintAssetHandler::Get().GetRegisteredClassNames())
3166   Вызывает ClassFilter.ClassPaths.Add(ClassPathName)
3169 Вызывает AssetRegistry->GetAssets(ClassFilter, BlueprintAssets)
3171 Перебор — for( FAssetData& Asset : BlueprintAssets )
3173   Вызывает OnAssetAdded(Asset)
3177 Вызывает AssetRegistry->OnAssetAdded().AddRaw(this, &FRigVMFindInBlueprintSearchManager::OnAssetAdded)
3178 Вызывает AssetRegistry->OnAssetRemoved().AddRaw(this, &FRigVMFindInBlueprintSearchManager::OnAssetRemoved)
3179 Вызывает AssetRegistry->OnAssetRenamed().AddRaw(this, &FRigVMFindInBlueprintSearchManager::OnAssetRenamed)
```

<a id="sym-739369"></a>

## FRigVMFindInBlueprintSearchManager::DumpCache

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 3182 · function

```
void FRigVMFindInBlueprintSearchManager::DumpCache(FArchive & Ar)
```

AST · строки 3182–3193

```
3184 Объявляет — FScopeLock ScopeLock(&SafeModifyCacheCriticalSection);
3186 Перебор — for (const FRigVMSearchData& SearchData : SearchArray)
3188   Если (SearchData.ImaginaryBlueprint.IsValid())
3190     Вызывает SearchData.ImaginaryBlueprint->DumpParsedObject(Ar)
```

<a id="sym-739370"></a>

## FRigVMFindInBlueprintSearchManager::DoRandomIndexCacheRebuild

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 3195 · function

```
void FRigVMFindInBlueprintSearchManager::DoRandomIndexCacheRebuild()
```

AST · строки 3195–3232

```
3197 Если (AssetRegistryModule && bHasFirstSearchOccurred && !IsCacheInProgress())
3199   Объявляет — FARFilter ARFilter;
3200   Записывает в ARFilter.bRecursiveClasses значение true
3201   Перебор — for (FTopLevelAssetPath ClassPathName : FRigVMBlueprintAssetHandler::Get().GetRegisteredClassNames())
3203     Вызывает ARFilter.ClassPaths.Add(ClassPathName)
3206   Объявляет — TArray<FAssetData> AssetList;
3207   Вызывает AssetRegistryModule->Get().GetAssets(ARFilter, AssetList)
3208   Если (AssetList.IsEmpty())
3210     Завершает вызов без значения
3213   Объявляет — const int32 MinSize = FMath::Min(1000, AssetList.Num());
3214   Объявляет — const int32 MaxSize = FMath::Min(10000, AssetList.Num());
3215   Объявляет — const int32 SubsetSize = MinSize + (FMath::Rand() % (MaxSize - MinSize + 1));
3216   Объявляет — const int32 StartingIndex = FMath::Rand() % (AssetList.Num() - SubsetSize + 1);
3217   Цикл — for (int32 i = StartingIndex; i < StartingIndex + SubsetSize; ++i)
3219     Вызывает RemoveBlueprintByPath(AssetList[i].ToSoftObjectPath())
3221     Если (AssetList[i].IsAssetLoaded())
3223       Объявляет — UBlueprint* Blueprint = CastChecked<UBlueprint>(AssetList[i].GetAsset());
3224       Вызывает AddOrUpdateBlueprintSearchMetadata(Blueprint)
3226     Иначе
3228       Вызывает AddUnloadedBlueprintSearchMetadata(AssetList[i])
```

<a id="sym-739371"></a>

## FRigVMFindInBlueprintSearchManager::ConvertHexStringToFText

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 3234 · function

```
FText FRigVMFindInBlueprintSearchManager::ConvertHexStringToFText(FString InHexString)
```

AST · строки 3234–3248

```
3236 Объявляет — TArray<uint8> SerializedData;
3237 Вызывает SerializedData.AddZeroed(InHexString.Len())
3239 Вызывает HexToBytes(InHexString, SerializedData.GetData())
3241 Объявляет — FText ResultText;
3243 Объявляет — FMemoryReader Ar(SerializedData);
3244 Операция — Ar << ResultText
3245 Вызывает Ar.Close()
3247 Возвращает ResultText
```

<a id="sym-739372"></a>

## FRigVMFindInBlueprintSearchManager::ConvertFTextToHexString

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 3250 · function

```
FString FRigVMFindInBlueprintSearchManager::ConvertFTextToHexString(FText InValue)
```

AST · строки 3250–3259

```
3252 Объявляет — TArray<uint8> SerializedData;
3253 Объявляет — FMemoryWriter Ar(SerializedData);
3255 Операция — Ar << InValue
3256 Вызывает Ar.Close()
3258 Возвращает BytesToHex(SerializedData.GetData(), SerializedData.Num())
```

<a id="sym-739373"></a>

## FRigVMFindInBlueprintSearchManager::GenerateSearchIndexForDebugging

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 3261 · function

```
FString FRigVMFindInBlueprintSearchManager::GenerateSearchIndexForDebugging(UBlueprint * InBlueprint)
```

AST · строки 3261–3265

```
3263 Объявляет — using namespace BlueprintSearchMetaDataHelpers;
3264 Возвращает GatherBlueprintSearchMetadata<TRigVMFindInBlueprintJsonStringWriter<TPrettyJsonPrintPolicy<TCHAR>>>(InBlueprint, ERigVMFiBVersion::RIGVM_FIB_VER_LATEST)
```

<a id="sym-739374"></a>

## FRigVMFindInBlueprintSearchManager::OnCacheAllUnindexedAssets

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 3267 · function

```
void FRigVMFindInBlueprintSearchManager::OnCacheAllUnindexedAssets(bool bInSourceControlActive,bool bInCheckoutAndSave)
```

AST · строки 3267–3288

```
3270 Если (CachingObject.IsValid())
3272   Если (bInSourceControlActive && bInCheckoutAndSave)
3274     Объявляет — TArray<FString> UncachedAssetStrings;
3275     Объявляет — const TArray<FSoftObjectPath>& TotalUncachedAssets = CachingObject->GetUncachedAssetList();
3277     Вызывает UncachedAssetStrings.Reserve(TotalUncachedAssets.Num())
3278     Перебор — for (const FSoftObjectPath& UncachedAsset : TotalUncachedAssets)
3280       Вызывает UncachedAssetStrings.Add(UncachedAsset.ToString())
3282     Вызывает FEditorFileUtils::CheckoutPackages(UncachedAssetStrings)
3286   Вызывает CachingObject->Start()
```

<a id="sym-739375"></a>

## FRigVMFindInBlueprintSearchManager::CacheAllAssets

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 3290 · function

```
void FRigVMFindInBlueprintSearchManager::CacheAllAssets(TWeakPtr<SRigVMFindInBlueprints> InSourceWidget,const FRigVMFindInBlueprintCachingOptions & InOptions)
```

AST · строки 3290–3461

```
3293 Если (!IsCacheInProgress())
3295   Объявляет — FCacheAllBlueprintsTickableObject::FRigVMCacheParams CacheParams;
3296   Записывает в CacheParams.OpType значение InOptions.OpType
3298   Если (CacheParams.OpType == ERigVMFiBCacheOpType::CachePendingAssets)
3300     Записывает в CacheParams.OnFinished значение InOptions.OnFinished
3301     Записывает в CacheParams.AsyncTaskBatchSize значение AsyncTaskBatchSize
3304     Объявляет — const bool bIsPIESimulating = (GEditor->bIsSimulatingInEditor || GEditor->PlayWorld);
3307     Если ((PendingAssets.Num() > 1) && !bIsPIESimulating)
3309       Обновляет CacheParams.OpFlags операцией |= с ERigVMFiBCacheOpFlags::ShowProgress
3313     Обновляет CacheParams.OpFlags операцией |= с ERigVMFiBCacheOpFlags::HideNotifications
3315     Объявляет — const bool bIsAssetDiscoveryInProgress = IsAssetDiscoveryInProgress();
3318     Объявляет — bool bIsCachingDiscoveredAssets = EnumHasAnyFlags(InOptions.OpFlags, ERigVMFiBCacheOpFlags::IsCachingDiscoveredAssets);
3319     Если (!bIsCachingDiscoveredAssets)
3322       Записывает в bIsCachingDiscoveredAssets значение !bDisableDeferredIndexing && bIsAssetDiscoveryInProgress
3325     Если (bIsCachingDiscoveredAssets)
3327       Обновляет CacheParams.OpFlags операцией |= с ERigVMFiBCacheOpFlags::IsCachingDiscoveredAssets
3329       Если (bIsAssetDiscoveryInProgress)
3332         Обновляет CacheParams.OpFlags операцией |= с ERigVMFiBCacheOpFlags::HideProgressBars
3333         Обновляет CacheParams.OpFlags операцией |= с ERigVMFiBCacheOpFlags::KeepProgressVisibleOnCompletion
3337     Если (bDisableThreadedIndexing)
3339       Обновляет CacheParams.OpFlags операцией |= с ERigVMFiBCacheOpFlags::ExecuteOnMainThread
3347     Записывает в SourceCachingWidget значение InSourceWidget
3350     Если (bDisableThreadedIndexing || bHasFirstSearchOccurred)
3353       Записывает в CachingObject значение MakeUnique<FCacheAllBlueprintsTickableObject>(PendingAssets, CacheParams)
3355     Иначе
3358       Объявляет — TSet<FSoftObjectPath> AssetsToPartiallyCache;
3359       Перебор — for (const FSoftObjectPath& AssetPath : PendingAssets)
3361         Если (const int32* IndexPtr = SearchMap.Find(AssetPath))
3363           Объявляет — const FRigVMSearchData& SearchData = SearchArray[*IndexPtr];
3364           Если (!SearchData.IsIndexingCompleted() && SearchData.Value.Len() == 0)
3366             Вызывает AssetsToPartiallyCache.Add(AssetPath)
3371         Вызывает AssetsToIndexOnFirstSearch.Add(AssetPath)
3375       Если (AssetsToPartiallyCache.Num() > 0)
3378         Обновляет CacheParams.OpFlags операцией |= с ERigVMFiBCacheOpFlags::ExecuteGatherPhaseOnly
3381         Записывает в CachingObject значение MakeUnique<FCacheAllBlueprintsTickableObject>(MoveTemp(AssetsToPartiallyCache), CacheParams)
3386     Если (CachingObject.IsValid())
3388       Вызывает CachingObject->Start()
3392     Вызывает PendingAssets.Empty()
3394   Иначе
3396     Объявляет — TArray<FSoftObjectPath> BlueprintsToUpdate;
3398     Перебор — for (FRigVMSearchData SearchData : SearchArray)
3400       Если ((SearchData.Value.Len() != 0 || SearchData.ImaginaryBlueprint.IsValid()) && SearchData.VersionInfo.FiBDataVersion < InOptions.MinimiumVersionRequirement)
3402         Вызывает BlueprintsToUpdate.Add(SearchData.AssetPath)
3406     Объявляет — FText DialogTitle = LOCTEXT("ConfirmIndexAll_Title", "Indexing All");
3407     Объявляет — FFormatNamedArguments Args;
3408     Вызывает Args.Add(TEXT("PackageCount"), UnindexedAssets.Num() + BlueprintsToUpdate.Num())
3409     Вызывает Args.Add(TEXT("UnindexedCount"), UnindexedAssets.Num())
3410     Вызывает Args.Add(TEXT("OutOfDateCount"), BlueprintsToUpdate.Num())
3413     Объявляет — const bool bCanCheckoutResaveAll = GetDefault<UBlueprintEditorSettings>()->AllowIndexAllBlueprints == (EFiBIndexAllPermission)ERigVMFiBIndexAllPermission::CheckoutAndResave;
3416     Объявляет — EAppReturnType::Type ReturnValue;
3417     Если (bCanCheckoutResaveAll)
3419       Объявляет — const FText DialogDisplayText = FText::Format(LOCTEXT("CacheAllConfirmationMessage_UnindexedAndOutOfDate_WithCheckout", "About to CHECKOUT and RESAVE {PackageCount} Blueprints ({UnindexedCount} unindexed/{OutOfDateCount} out-of-date)! The editor may become unresponsive while these assets are loaded for indexing. Save your work before initiating this: broken assets and memory usage can affect editor stability. \n\nLoaded assets must be resaved to make this indexing permanent, otherwise their updated searchability is for this editor session only. Select 'Yes' to checkout, load and resave all Blueprints with an outdated index. Select 'No' to load these Blueprints only without checking out and resaving them."), Args);
3420       Записывает в ReturnValue значение FMessageDialog::Open(EAppMsgType::YesNoCancel, DialogDisplayText, DialogTitle)
3422     Иначе
3424       Объявляет — const FText DialogDisplayText = FText::Format(LOCTEXT("CacheAllConfirmationMessage_UnindexedAndOutOfDate_LoadOnly", "About to load {PackageCount} Blueprints ({UnindexedCount} unindexed/{OutOfDateCount} out-of-date)! The editor may become unresponsive while these assets are loaded for indexing. Save your work before initiating this: broken assets and memory usage can affect editor stability. \n\nLoaded assets must be resaved to make this indexing permanent, otherwise their updated searchability is for this editor session only. Your editor settings disallow resaving all these assets from this window, see Blueprint Editor Settings: AllowIndexAllBlueprints."), Args);
3425       Записывает в ReturnValue значение FMessageDialog::Open(EAppMsgType::OkCancel, DialogDisplayText, DialogTitle)
3429     Если (ReturnValue != EAppReturnType::Cancel)
3431       Вызывает FailedToCachePaths.Empty()
3433       Объявляет — TSet<FSoftObjectPath> TempUncachedAssets;
3434       Вызывает TempUncachedAssets.Append(UnindexedAssets)
3435       Вызывает TempUncachedAssets.Append(BlueprintsToUpdate)
3437       Объявляет — const bool bCheckOutAndSave = bCanCheckoutResaveAll && (ReturnValue == EAppReturnType::Yes);
3438       Записывает в CacheParams.OpFlags значение ERigVMFiBCacheOpFlags::ShowProgress | ERigVMFiBCacheOpFlags::AllowUserCancel | ERigVMFiBCacheOpFlags::AllowUserCloseProgress
3439       Если (bCheckOutAndSave)
3441         Обновляет CacheParams.OpFlags операцией |= с ERigVMFiBCacheOpFlags::CheckOutAndSave
3443       Записывает в CacheParams.OnFinished значение InOptions.OnFinished
3444       Записывает в CachingObject значение MakeUnique<FCacheAllBlueprintsTickableObject>(TempUncachedAssets, CacheParams)
3446       Объявляет — const bool bIsSourceControlEnabled = ISourceControlModule::Get().IsEnabled();
3447       Если (!bIsSourceControlEnabled && bCheckOutAndSave)
3450         Вызывает ISourceControlModule::Get().ShowLoginDialog(FSourceControlLoginClosed::CreateRaw(this, &FRigVMFindInBlueprintSearchManager::OnCacheAllUnindexedAssets, bCheckOutAndSave), ELoginWindowMode::Modeless, EOnLoginWindowStartup::PreserveProvider)
3452       Иначе
3454         Вызывает OnCacheAllUnindexedAssets(bIsSourceControlEnabled, bCheckOutAndSave)
3457       Записывает в SourceCachingWidget значение InSourceWidget
```

<a id="sym-739376"></a>

## FRigVMFindInBlueprintSearchManager::ExportOutdatedAssetList

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 3463 · function

```
void FRigVMFindInBlueprintSearchManager::ExportOutdatedAssetList()
```

AST · строки 3463–3515

```
3466 Объявляет — const FString FileLocation = FPaths::ConvertRelativePathToFull(FPaths::ProjectSavedDir());
3467 Объявляет — const FString FullPath = FString::Printf(TEXT("%s/RigVMFindInBlueprints_OutdatedAssetList.txt"), *FileLocation);
3469 Если (FArchive* Ar = IFileManager::Get().CreateFileWriter(*FullPath))
3472   Объявляет — const FString UnindexedHeader = TEXT("Unindexed assets:\n");
3473   Вызывает Ar->Serialize(TCHAR_TO_ANSI(*UnindexedHeader), UnindexedHeader.Len())
3475   Перебор — for (const FSoftObjectPath& SoftObjPath : UnindexedAssets)
3477     Объявляет — const FString UnindexedEntry = FString::Printf(TEXT("%s\n"), *SoftObjPath.ToString());
3478     Вызывает Ar->Serialize(TCHAR_TO_ANSI(*UnindexedEntry), UnindexedEntry.Len())
3482   Объявляет — const FString OutOfDateHeader = TEXT("\nOut-of-date assets:\n");
3483   Вызывает Ar->Serialize(TCHAR_TO_ANSI(*OutOfDateHeader), OutOfDateHeader.Len())
3484   Перебор — for (FRigVMSearchData SearchData : SearchArray)
3486     Если ((SearchData.Value.Len() != 0 || SearchData.ImaginaryBlueprint.IsValid()) && SearchData.VersionInfo.FiBDataVersion < ERigVMFiBVersion::RIGVM_FIB_VER_LATEST)
3488       Объявляет — const FString OutdatedEntry = FString::Printf(TEXT("%s\n"), *SearchData.AssetPath.ToString());
3489       Вызывает Ar->Serialize(TCHAR_TO_ANSI(*OutdatedEntry), OutdatedEntry.Len())
3493   Вызывает Ar->Close()
3494   Операция — delete Ar
3497   Объявляет — FFormatNamedArguments Args;
3498   Вызывает Args.Add(TEXT("OutputPath"), FText::FromString(FullPath))
3499   Объявляет — const FText ExportConfirmationText = FText::Format(LOCTEXT("ExportListConfirmationMessage", "Saved list of blueprints with out-of-date metadata to {OutputPath}"), Args);
3501   Вызывает UE_LOGF(LogRigVMFindInBlueprint, Log, "%ls", *ExportConfirmationText.ToString())
3502   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ExportConfirmationText)
3504 Иначе
3507   Объявляет — FFormatNamedArguments Args;
3508   Вызывает Args.Add(TEXT("OutputPath"), FText::FromString(FullPath))
3509   Объявляет — const FText ExportFailureText = LOCTEXT("ExportListFailureMessage", "Failed to write to {OutputPath}");
3511   Вызывает UE_LOGF(LogRigVMFindInBlueprint, Log, "%ls", *ExportFailureText.ToString())
3512   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ExportFailureText)
```

<a id="sym-739377"></a>

## FRigVMFindInBlueprintSearchManager::CancelCacheAll

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 3517 · function

```
void FRigVMFindInBlueprintSearchManager::CancelCacheAll(SRigVMFindInBlueprints * InFindInBlueprintWidget)
```

AST · строки 3517–3524

```
3519 Если (IsCacheInProgress() && ((SourceCachingWidget.IsValid() && SourceCachingWidget.Pin().Get() == InFindInBlueprintWidget) || !SourceCachingWidget.IsValid()))
3521   Вызывает CachingObject->OnCancelCaching(!SourceCachingWidget.IsValid())
3522   Вызывает SourceCachingWidget.Reset()
```

<a id="sym-739378"></a>

## FRigVMFindInBlueprintSearchManager::GetCurrentCacheIndex

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 3526 · function

```
int32 FRigVMFindInBlueprintSearchManager::GetCurrentCacheIndex() const
```

AST · строки 3526–3535

```
3528 Объявляет — int32 CachingIndex = 0;
3529 Если (CachingObject.IsValid())
3531   Записывает в CachingIndex значение CachingObject->GetCurrentCacheIndex()
3534 Возвращает CachingIndex
```

<a id="sym-739379"></a>

## FRigVMFindInBlueprintSearchManager::GetCurrentCacheBlueprintPath

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 3537 · function

```
FSoftObjectPath FRigVMFindInBlueprintSearchManager::GetCurrentCacheBlueprintPath() const
```

AST · строки 3537–3546

```
3539 Объявляет — FSoftObjectPath CachingBPPath;
3540 Если (CachingObject.IsValid())
3542   Записывает в CachingBPPath значение CachingObject->GetCurrentCacheBlueprintPath()
3545 Возвращает CachingBPPath
```

<a id="sym-739380"></a>

## FRigVMFindInBlueprintSearchManager::GetCacheProgress

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 3548 · function

```
float FRigVMFindInBlueprintSearchManager::GetCacheProgress() const
```

AST · строки 3548–3558

```
3550 Объявляет — float ReturnCacheValue = 1.0f;
3552 Если (CachingObject.IsValid())
3554   Записывает в ReturnCacheValue значение CachingObject->GetCacheProgress()
3557 Возвращает ReturnCacheValue
```

<a id="sym-739381"></a>

## FRigVMFindInBlueprintSearchManager::GetNumberUnindexedAssets

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 3560 · function

```
int32 FRigVMFindInBlueprintSearchManager::GetNumberUnindexedAssets() const
```

Возвращает результат UnindexedAssets.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3560–3563

```
3562 Возвращает UnindexedAssets.Num()
```

<a id="sym-739382"></a>

## FRigVMFindInBlueprintSearchManager::GetNumberUncachedAssets

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 3565 · function

```
int32 FRigVMFindInBlueprintSearchManager::GetNumberUncachedAssets() const
```

AST · строки 3565–3573

```
3567 Если (CachingObject.IsValid())
3569   Возвращает CachingObject->GetUncachedAssetCount()
3572 Возвращает 0
```

<a id="sym-739383"></a>

## FRigVMFindInBlueprintSearchManager::StartedCachingBlueprints

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 3575 · function

```
void FRigVMFindInBlueprintSearchManager::StartedCachingBlueprints(ERigVMFiBCacheOpType InCacheOpType,ERigVMFiBCacheOpFlags InCacheOpFlags)
```

AST · строки 3575–3585

```
3578 Перебор — for (TWeakPtr<SRigVMFindInBlueprints> FindResultsPtr : GlobalFindResults)
3580   Если (FindResultsPtr.IsValid())
3582     Вызывает FindResultsPtr.Pin()->OnCacheStarted(InCacheOpType, InCacheOpFlags)
```

<a id="sym-739384"></a>

## FRigVMFindInBlueprintSearchManager::FinishedCachingBlueprints

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 3587 · function

```
void FRigVMFindInBlueprintSearchManager::FinishedCachingBlueprints(ERigVMFiBCacheOpType InCacheOpType,ERigVMFiBCacheOpFlags InCacheOpFlags,int32 InNumberCached,TSet<FSoftObjectPath> & InFailedToCacheList)
```

AST · строки 3587–3640

```
3590 Записывает в FailedToCachePaths значение InFailedToCacheList
3592 Объявляет — bool bContinueCachingPendingAssets = false;
3593 Если (InCacheOpType == ERigVMFiBCacheOpType::CachePendingAssets)
3596   Объявляет — const bool bIsCachingDiscoveredAssets = EnumHasAnyFlags(InCacheOpFlags, ERigVMFiBCacheOpFlags::IsCachingDiscoveredAssets);
3597   Если (bIsCachingDiscoveredAssets && PendingAssets.Num() > 0)
3600     Записывает в bContinueCachingPendingAssets значение true
3602   Иначе
3602     Если (!IsAssetDiscoveryInProgress())
3605       Обновляет InCacheOpFlags операцией &= с ~(ERigVMFiBCacheOpFlags::HideProgressBars | ERigVMFiBCacheOpFlags::IsCachingDiscoveredAssets | ERigVMFiBCacheOpFlags::KeepProgressVisibleOnCompletion)
3610 Перебор — for (TWeakPtr<SRigVMFindInBlueprints> FindResultsPtr : GlobalFindResults)
3612   Если (FindResultsPtr.IsValid() && FindResultsPtr != SourceCachingWidget)
3614     Вызывает FindResultsPtr.Pin()->OnCacheComplete(InCacheOpType, InCacheOpFlags)
3619 Если (SourceCachingWidget.IsValid() && !CachingObject->HasPostCacheWork())
3621   Вызывает SourceCachingWidget.Pin()->OnCacheComplete(InCacheOpType, InCacheOpFlags)
3625 Вызывает CachingObject.Reset()
3628 Если (bContinueCachingPendingAssets)
3630   Объявляет — FRigVMFindInBlueprintCachingOptions CacheOptions;
3631   Записывает в CacheOptions.OpType значение InCacheOpType
3632   Записывает в CacheOptions.OpFlags значение InCacheOpFlags
3633   Вызывает CacheAllAssets(SourceCachingWidget, CacheOptions)
3635 Иначе
3638   Вызывает SourceCachingWidget.Reset()
```

<a id="sym-739385"></a>

## FRigVMFindInBlueprintSearchManager::IsCacheInProgress

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 3642 · function

```
bool FRigVMFindInBlueprintSearchManager::IsCacheInProgress() const
```

Возвращает результат CachingObject.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3642–3645

```
3644 Возвращает CachingObject.IsValid()
```

<a id="sym-739386"></a>

## FRigVMFindInBlueprintSearchManager::IsUnindexedCacheInProgress

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 3647 · function

```
bool FRigVMFindInBlueprintSearchManager::IsUnindexedCacheInProgress() const
```

AST · строки 3647–3650

```
3649 Возвращает IsCacheInProgress() && CachingObject->GetCurrentCacheOpType() == ERigVMFiBCacheOpType::CacheUnindexedAssets
```

<a id="sym-739387"></a>

## FRigVMFindInBlueprintSearchManager::IsAssetDiscoveryInProgress

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 3652 · function

```
bool FRigVMFindInBlueprintSearchManager::IsAssetDiscoveryInProgress() const
```

AST · строки 3652–3655

```
3654 Возвращает GIsRunning && AssetRegistryModule && AssetRegistryModule->Get().IsLoadingAssets()
```

<a id="sym-739388"></a>

## FRigVMFindInBlueprintSearchManager::IsAsyncSearchQueryInProgress

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 3657 · function

```
bool FRigVMFindInBlueprintSearchManager::IsAsyncSearchQueryInProgress() const
```

AST · строки 3657–3661

```
3660 Возвращает ActiveSearchQueries.Num() > 0
```

<a id="sym-739389"></a>

## FRigVMFindInBlueprintSearchManager::ConvertJsonStringToObject

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 3663 · function

```
TSharedPtr<FJsonObject> FRigVMFindInBlueprintSearchManager::ConvertJsonStringToObject(FRigVMSearchDataVersionInfo InVersionInfo,const FString & InJsonString,TMap<int32,FText> & OutFTextLookupTable)
```

AST · строки 3663–3709

```
3673 Объявляет — TArray<uint8> DerivedData;
3677 Объявляет — int32 SizeOfData;
3678 Объявляет — FBufferReader ReaderStream((void*)*InJsonString, InJsonString.Len() * sizeof(TCHAR), false);
3681 Вызывает checkf(FiBSerializationHelpers::ValidateSearchDataVersionInfo(InVersionInfo), TEXT("FiB: Invalid JSON stream data version."))
3684 Если (InVersionInfo.FiBDataVersion > ERigVMFiBVersion::RIGVM_FIB_VER_BASE)
3687   Объявляет — const int32 Version = FiBSerializationHelpers::Deserialize<int32>(ReaderStream);
3690   Вызывает ensureMsgf(Version == InVersionInfo.FiBDataVersion, TEXT("FiB: JSON stream data does not match search data version from database. This is unexpected."))
3694 Вызывает ReaderStream.SetCustomVersion(FEditorObjectVersion::GUID, InVersionInfo.EditorObjectVersion, TEXT("Dev-Editor"))
3697 Записывает в SizeOfData значение FiBSerializationHelpers::Deserialize<int32>(ReaderStream)
3700 Объявляет — TMap<int32, FText> LookupTable;
3701 Записывает в OutFTextLookupTable значение LookupTable = FiBSerializationHelpers::Deserialize< TMap<int32, FText> >(ReaderStream, SizeOfData)
3704 Объявляет — TSharedPtr<FJsonObject> JsonObject = nullptr;
3705 Объявляет — TSharedRef<TJsonReader<TCHAR>> Reader = TJsonReader<TCHAR>::Create(&ReaderStream);
3706 Вызывает FJsonSerializer::Deserialize( Reader, JsonObject )
3708 Возвращает JsonObject
```

<a id="sym-739390"></a>

## FRigVMFindInBlueprintSearchManager::GlobalFindResultsClosed

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 3711 · function

```
void FRigVMFindInBlueprintSearchManager::GlobalFindResultsClosed(const TSharedRef<SRigVMFindInBlueprints> & FindResults)
```

AST · строки 3711–3728

```
3713 Вызывает CSV_EVENT(RigVMFindInBlueprint, TEXT("GlobalFindResultsClosed: %s"), *FindResults->GetHostTabId().ToString())
3715 Перебор — for (TWeakPtr<SRigVMFindInBlueprints> FindResultsPtr : GlobalFindResults)
3717   Если (FindResultsPtr.Pin() == FindResults)
3719     Вызывает GlobalFindResults.Remove(FindResultsPtr)
3721     Если (IsCacheInProgress() && SourceCachingWidget == FindResultsPtr)
3723       Вызывает SourceCachingWidget.Reset()
3725     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-739391"></a>

## FRigVMFindInBlueprintSearchManager::GetGlobalFindResultsTabLabel

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 3730 · function

```
FText FRigVMFindInBlueprintSearchManager::GetGlobalFindResultsTabLabel(int32 TabIdx)
```

AST · строки 3730–3753

```
3732 Объявляет — int32 NumOpenGlobalFindResultsTabs = 0;
3733 Цикл — for (int32 i = GlobalFindResults.Num() - 1; i >= 0; --i)
3735   Если (GlobalFindResults[i].IsValid())
3737     Операция — ++NumOpenGlobalFindResultsTabs
3739   Иначе
3741     Вызывает GlobalFindResults.RemoveAt(i)
3745 Если (NumOpenGlobalFindResultsTabs > 1 || TabIdx > 0)
3747   Возвращает FText::Format(LOCTEXT("GlobalFindResultsTabNameWithIndex", "Find in Blueprints {0}"), FText::AsNumber(TabIdx + 1))
3749 Иначе
3751   Возвращает LOCTEXT("GlobalFindResultsTabName", "Find in Blueprints")
```

<a id="sym-739392"></a>

## FRigVMFindInBlueprintSearchManager::SpawnGlobalFindResultsTab

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 3755 · function

```
TSharedRef<SDockTab> FRigVMFindInBlueprintSearchManager::SpawnGlobalFindResultsTab(const FSpawnTabArgs & SpawnTabArgs,int32 TabIdx)
```

AST · строки 3755–3780

```
3757 Вызывает CSV_EVENT(RigVMFindInBlueprint, TEXT("SpawnGlobalFindResultsTab: %d"), TabIdx)
3759 Объявляет — TAttribute<FText> Label = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateRaw(this, &FRigVMFindInBlueprintSearchManager::GetGlobalFindResultsTabLabel, TabIdx));
3761 Объявляет — TSharedRef<SDockTab> NewTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab) .Label(Label) .ToolTipText(LOCTEXT("GlobalFindResultsTabTooltip", "Search for a string in all Blueprint assets."));
3766 Объявляет — TSharedRef<SRigVMFindInBlueprints> FindResults = SNew(SRigVMFindInBlueprints) .ContainingTab(NewTab);
3770 Если (IsCacheInProgress())
3772   Вызывает FindResults->OnCacheStarted(CachingObject->GetCurrentCacheOpType(), CachingObject->GetCurrentCacheOpFlags())
3775 Вызывает GlobalFindResults.Add(FindResults)
3777 Вызывает NewTab->SetContent(FindResults)
3779 Возвращает NewTab
```

<a id="sym-739393"></a>

## FRigVMFindInBlueprintSearchManager::OpenGlobalFindResultsTab

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 3782 · function

```
TSharedPtr<SRigVMFindInBlueprints> FRigVMFindInBlueprintSearchManager::OpenGlobalFindResultsTab()
```

AST · строки 3782–3814

```
3784 Объявляет — TSet<FName> OpenGlobalTabIDs;
3786 Перебор — for (TWeakPtr<SRigVMFindInBlueprints> FindResultsPtr : GlobalFindResults)
3788   Объявляет — TSharedPtr<SRigVMFindInBlueprints> FindResults = FindResultsPtr.Pin();
3789   Если (FindResults.IsValid())
3791     Вызывает OpenGlobalTabIDs.Add(FindResults->GetHostTabId())
3795 Цикл — for (int32 Idx = 0; Idx < UE_ARRAY_COUNT(GlobalFindResultsTabIDs); ++Idx)
3797   Объявляет — const FName GlobalTabId = GlobalFindResultsTabIDs[Idx];
3798   Если (!OpenGlobalTabIDs.Contains(GlobalTabId))
3800     Объявляет — TSharedPtr<SDockTab> NewTab = FGlobalTabmanager::Get()->TryInvokeTab(GlobalTabId);
3801     Если (NewTab.IsValid())
3803       Объявляет — TSharedRef<SRigVMFindInBlueprints> NewFindTab = StaticCastSharedRef<SRigVMFindInBlueprints>(NewTab->GetContent());
3804       Возвращает NewFindTab
3806     Иначе
3808       Выходит из ближайшего цикла или switch — break;
3813 Возвращает TSharedPtr<SRigVMFindInBlueprints>()
```

<a id="sym-739394"></a>

## FRigVMFindInBlueprintSearchManager::GetGlobalFindResults

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 3816 · function

```
TSharedPtr<SRigVMFindInBlueprints> FRigVMFindInBlueprintSearchManager::GetGlobalFindResults()
```

AST · строки 3816–3840

```
3818 Объявляет — TSharedPtr<SRigVMFindInBlueprints> FindResultsToUse;
3820 Перебор — for (TWeakPtr<SRigVMFindInBlueprints> FindResultsPtr : GlobalFindResults)
3822   Объявляет — TSharedPtr<SRigVMFindInBlueprints> FindResults = FindResultsPtr.Pin();
3823   Если (FindResults.IsValid() && !FindResults->IsLocked())
3825     Записывает в FindResultsToUse значение FindResults
3826     Выходит из ближайшего цикла или switch — break;
3830 Если (FindResultsToUse.IsValid())
3832   Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FindResultsToUse->GetHostTabId())
3834 Иначе
3836   Записывает в FindResultsToUse значение OpenGlobalFindResultsTab()
3839 Возвращает FindResultsToUse
```

<a id="sym-739395"></a>

## FRigVMFindInBlueprintSearchManager::EnableGlobalFindResults

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 3842 · function

```
void FRigVMFindInBlueprintSearchManager::EnableGlobalFindResults(bool bEnable)
```

AST · строки 3842–3907

```
3844 Объявляет — const TSharedRef<FGlobalTabmanager>& GlobalTabManager = FGlobalTabmanager::Get();
3846 Если (bEnable)
3849   Объявляет — const FSlateIcon GlobalFindResultsIcon(FAppStyle::GetAppStyleSetName(), "BlueprintEditor.RigVMFindInBlueprints.MenuIcon");
3850   Записывает в GlobalFindResultsMenuItem значение WorkspaceMenu::GetMenuStructure().GetToolsCategory()->AddGroup( "RigVMFindInBlueprints", LOCTEXT("WorkspaceMenu_GlobalFindResultsCategory", "Find in Blueprints"), LOCTEXT("GlobalFindResultsMenuTooltipText", "Find references to functions, events and variables in all Blueprints."), GlobalFindResultsIcon, true)
3857   Цикл — for (int32 TabIdx = 0; TabIdx < UE_ARRAY_COUNT(GlobalFindResultsTabIDs); TabIdx++)
3859     Объявляет — const FName TabID = GlobalFindResultsTabIDs[TabIdx];
3860     Если (!GlobalTabManager->HasTabSpawner(TabID))
3862       Объявляет — const FText DisplayName = FText::Format(LOCTEXT("GlobalFindResultsDisplayName", "Find in Blueprints {0}"), FText::AsNumber(TabIdx + 1));
3864       Вызывает GlobalTabManager->RegisterNomadTabSpawner(TabID, FOnSpawnTab::CreateRaw(this, &FRigVMFindInBlueprintSearchManager::SpawnGlobalFindResultsTab, TabIdx)) .SetDisplayName(DisplayName) .SetIcon(GlobalFindResultsIcon) .SetGroup(GlobalFindResultsMenuItem.ToSharedRef())
3871 Иначе
3874   Объявляет — TSet<TSharedPtr<SRigVMFindInBlueprints>> FindResultsToClose;
3876   Перебор — for (TWeakPtr<SRigVMFindInBlueprints> FindResultsPtr : GlobalFindResults)
3878     Объявляет — TSharedPtr<SRigVMFindInBlueprints> FindResults = FindResultsPtr.Pin();
3879     Если (FindResults.IsValid())
3881       Вызывает FindResultsToClose.Add(FindResults)
3885   Перебор — for (TSharedPtr<SRigVMFindInBlueprints> FindResults : FindResultsToClose)
3887     Вызывает FindResults->CloseHostTab()
3890   Вызывает GlobalFindResults.Empty()
3892   Цикл — for (int32 TabIdx = 0; TabIdx < UE_ARRAY_COUNT(GlobalFindResultsTabIDs); TabIdx++)
3894     Объявляет — const FName TabID = GlobalFindResultsTabIDs[TabIdx];
3895     Если (GlobalTabManager->HasTabSpawner(TabID))
3897       Вызывает GlobalTabManager->UnregisterNomadTabSpawner(TabID)
3901   Если (GlobalFindResultsMenuItem.IsValid())
3903     Вызывает WorkspaceMenu::GetMenuStructure().GetToolsCategory()->RemoveItem(GlobalFindResultsMenuItem.ToSharedRef())
3904     Вызывает GlobalFindResultsMenuItem.Reset()
```

<a id="sym-739396"></a>

## FRigVMFindInBlueprintSearchManager::CloseOrphanedGlobalFindResultsTabs

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 3909 · function

```
void FRigVMFindInBlueprintSearchManager::CloseOrphanedGlobalFindResultsTabs(TSharedPtr<class FTabManager> TabManager)
```

AST · строки 3909–3926

```
3911 Если (TabManager.IsValid())
3913   Цикл — for (int32 TabIdx = 0; TabIdx < UE_ARRAY_COUNT(GlobalFindResultsTabIDs); TabIdx++)
3915     Объявляет — const FName TabID = GlobalFindResultsTabIDs[TabIdx];
3916     Если (!FGlobalTabmanager::Get()->HasTabSpawner(TabID))
3918       Объявляет — TSharedPtr<SDockTab> OrphanedTab = TabManager->FindExistingLiveTab(FTabId(TabID));
3919       Если (OrphanedTab.IsValid())
3921         Вызывает OrphanedTab->RequestCloseTab()
```

<a id="sym-739397"></a>

## FRigVMFindInBlueprintSearchManager::Tick

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 3928 · function

```
void FRigVMFindInBlueprintSearchManager::Tick(float DeltaTime)
```

AST · строки 3928–3954

```
3930 Вызывает CSV_SCOPED_TIMING_STAT(RigVMFindInBlueprint, Tick)
3932 Если (bHasFirstSearchOccurred && AssetsToIndexOnFirstSearch.Num() > 0)
3934   Записывает в PendingAssets значение PendingAssets.Union(AssetsToIndexOnFirstSearch)
3935   Вызывает AssetsToIndexOnFirstSearch.Empty()
3938 Если (IsCacheInProgress())
3940   Вызывает check(CachingObject)
3941   Вызывает CachingObject->Tick(DeltaTime)
3943 Иначе
3943   Если (PendingAssets.Num() > 0)
3946     Объявляет — FRigVMFindInBlueprintCachingOptions CachingOptions;
3947     Записывает в CachingOptions.OpType значение ERigVMFiBCacheOpType::CachePendingAssets
3948     Вызывает CacheAllAssets(nullptr, CachingOptions)
3950   Иначе
3950     Если (CVarRandomSearchIndexCacheRebuildEachTick.GetValueOnGameThread())
3952       Вызывает DoRandomIndexCacheRebuild()
```

<a id="sym-739398"></a>

## FRigVMFindInBlueprintSearchManager::IsTickable

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 3956 · function

```
bool FRigVMFindInBlueprintSearchManager::IsTickable() const
```

AST · строки 3956–3963

```
3958 Объявляет — const bool bHasPendingAssets = PendingAssets.Num() > 0;
3959 Объявляет — const bool bNeedsFirstIndex = bHasFirstSearchOccurred && AssetsToIndexOnFirstSearch.Num() > 0;
3962 Возвращает IsCacheInProgress() || bNeedsFirstIndex || (bHasPendingAssets && (IsGlobalFindResultsOpen() || IsAsyncSearchQueryInProgress())) || CVarRandomSearchIndexCacheRebuildEachTick.GetValueOnGameThread()
```

<a id="sym-739399"></a>

## FRigVMFindInBlueprintSearchManager::GetStatId

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 3965 · function

```
TStatId FRigVMFindInBlueprintSearchManager::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FRigVMFindInBlueprintSearchManager, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 3965–3968

```
3967 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FRigVMFindInBlueprintSearchManager, STATGROUP_Tickables)
```

<a id="sym-739400"></a>

## FFiBDumpIndexCacheToFileExecHelper::Exec_Editor

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.cpp, строка 3972 · function

```
bool FFiBDumpIndexCacheToFileExecHelper::Exec_Editor(class UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 3972–3992

```
3974 Если (FParse::Command(&Cmd, TEXT("DUMPFIBINDEXCACHE")))
3976   Объявляет — FString FileLocation = FPaths::ConvertRelativePathToFull(FPaths::ProjectIntermediateDir() + TEXT("BlueprintSearchTools"));
3977   Объявляет — FString FullPath = FString::Printf(TEXT("%s/FullBlueprintIndexCacheDump.csv"), *FileLocation);
3979   Объявляет — FArchive* DumpFile = IFileManager::Get().CreateFileWriter(*FullPath);
3980   Если (DumpFile)
3982     Вызывает FRigVMFindInBlueprintSearchManager::Get().DumpCache(*DumpFile)
3984     Вызывает DumpFile->Close()
3985     Операция — delete DumpFile
3987     Вызывает UE_LOGF(LogRigVMFindInBlueprint, Log, "Wrote full index cache to %ls", *FullPath)
3989   Возвращает true
3991 Возвращает false
```

<a id="sym-739401"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 52 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRigVMFindInBlueprint,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-739402"></a>

## CSV_DECLARE_CATEGORY_EXTERN

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 55 · prototype

```
CSV_DECLARE_CATEGORY_EXTERN(RigVMFindInBlueprint)
```

[Одноимённые определения макроса](macros.md#macro-198)

Комментарий исходника

```
CSV stats profiling category
```

<a id="sym-739403"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 195 · prototype

```
ENUM_CLASS_FLAGS(ERigVMSearchDataStateFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-739404"></a>

## FRigVMSearchData::FRigVMSearchData

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 227 · function

```
FRigVMSearchData::FRigVMSearchData()
```

AST · строки 227–231

```
228 Инициализирует — : Blueprint(nullptr) , StateFlags(ERigVMSearchDataStateFlags::None)
230 Пустое тело функции.
```

<a id="sym-739405"></a>

## FRigVMSearchData::IsValid

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 234 · function

```
bool FRigVMSearchData::IsValid() const
```

AST · строки 234–237

```
236 Возвращает !AssetPath.IsNull()
```

<a id="sym-739406"></a>

## FRigVMSearchData::HasEncodedValue

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 240 · function

```
bool FRigVMSearchData::HasEncodedValue() const
```

AST · строки 240–243

```
242 Возвращает !Value.IsEmpty() || !AssetKeyForValue.IsNone()
```

<a id="sym-739407"></a>

## FRigVMSearchData::ClearEncodedValue

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 246 · function

```
void FRigVMSearchData::ClearEncodedValue()
```

AST · строки 246–250

```
248 Вызывает Value.Reset()
249 Записывает в AssetKeyForValue значение NAME_None
```

<a id="sym-739408"></a>

## FRigVMSearchData::IsIndexingCompleted

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 252 · function

```
bool FRigVMSearchData::IsIndexingCompleted() const
```

Возвращает результат EnumHasAllFlags с аргументами StateFlags, ERigVMSearchDataStateFlags::IsIndexed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–255

```
254 Возвращает EnumHasAllFlags(StateFlags, ERigVMSearchDataStateFlags::IsIndexed)
```

<a id="sym-739409"></a>

## FRigVMSearchData::IsMarkedForDeletion

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 257 · function

```
bool FRigVMSearchData::IsMarkedForDeletion() const
```

Возвращает результат EnumHasAllFlags с аргументами StateFlags, ERigVMSearchDataStateFlags::WasRemoved. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–260

```
259 Возвращает EnumHasAllFlags(StateFlags, ERigVMSearchDataStateFlags::WasRemoved)
```

<a id="sym-739410"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 335 · prototype

```
ENUM_CLASS_FLAGS(ERigVMFiBCacheOpFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-739411"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 363 · prototype

```
ENUM_CLASS_FLAGS(ERigVMAddOrUpdateBlueprintSearchMetadataFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-739412"></a>

## FRigVMFindInBlueprintsResult::FRigVMFindInBlueprintsResult

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 372 · prototype

```
FRigVMFindInBlueprintsResult::FRigVMFindInBlueprintsResult()
```

Явное объявление · строки 372–372

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-739413"></a>

## FRigVMFindInBlueprintsResult::~FRigVMFindInBlueprintsResult

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 373 · prototype

```
FRigVMFindInBlueprintsResult::~FRigVMFindInBlueprintsResult()
```

Явное объявление · строки 373–373

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-739414"></a>

## FRigVMFindInBlueprintsResult::FRigVMFindInBlueprintsResult

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 376 · prototype

```
FRigVMFindInBlueprintsResult::FRigVMFindInBlueprintsResult(const FText & InDisplayText)
```

[Разбор связанной реализации](symbols-0740.md#sym-739520)

Комментарий исходника

```
Create a root
```

<a id="sym-739415"></a>

## FRigVMFindInBlueprintsResult::OnClick

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 379 · prototype

```
FReply FRigVMFindInBlueprintsResult::OnClick()
```

[Разбор связанной реализации](symbols-0740.md#sym-739521)

Комментарий исходника

```
Called when user clicks on the search item
```

<a id="sym-739416"></a>

## FRigVMFindInBlueprintsResult::GetCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 382 · prototype

```
FText FRigVMFindInBlueprintsResult::GetCategory() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739523)

Комментарий исходника

```
Get Category for this search result
```

<a id="sym-739417"></a>

## FRigVMFindInBlueprintsResult::CreateIcon

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 385 · prototype

```
TSharedRef<SWidget> FRigVMFindInBlueprintsResult::CreateIcon() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739524)

Комментарий исходника

```
Create an icon to represent the result
```

<a id="sym-739418"></a>

## FRigVMFindInBlueprintsResult::FinalizeSearchData

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 388 · function

```
void FRigVMFindInBlueprintsResult::FinalizeSearchData()
```

Границы Ctags · строки 388–388

```
388 Пустое тело функции.
```

<a id="sym-739419"></a>

## FRigVMFindInBlueprintsResult::GetCommentText

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 391 · prototype

```
FString FRigVMFindInBlueprintsResult::GetCommentText() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739525)

Комментарий исходника

```
Gets the comment on this node if any
```

<a id="sym-739420"></a>

## FRigVMFindInBlueprintsResult::GetParentBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 394 · prototype

```
UBlueprint * FRigVMFindInBlueprintsResult::GetParentBlueprint() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739526)

Комментарий исходника

```
gets the blueprint housing all these search results
```

<a id="sym-739421"></a>

## FRigVMFindInBlueprintsResult::ParseSearchInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 404 · function

```
void FRigVMFindInBlueprintsResult::ParseSearchInfo(FText InKey,FText InValue)
```

Границы Ctags · строки 404–404

```
404 Пустое тело функции.
```

<a id="sym-739422"></a>

## FRigVMFindInBlueprintsResult::GetObject

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 407 · prototype

```
UObject * FRigVMFindInBlueprintsResult::GetObject(UBlueprint * InBlueprint) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739522)

Комментарий исходника

```
Returns the Object represented by this search information give the Blueprint it can be found in
```

<a id="sym-739423"></a>

## FRigVMFindInBlueprintsResult::GetDisplayString

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 410 · prototype

```
FText FRigVMFindInBlueprintsResult::GetDisplayString() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739527)

Комментарий исходника

```
Returns the display string for the row
```

<a id="sym-739424"></a>

## FRigVMStreamSearchOptions::FRigVMStreamSearchOptions

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 440 · function

```
FRigVMStreamSearchOptions::FRigVMStreamSearchOptions()
```

AST · строки 440–444

```
441 Инициализирует — :ImaginaryDataFilter(ERigVMSearchQueryFilter::RigVMAllFilter) ,MinimiumVersionRequirement(ERigVMFiBVersion::RIGVM_FIB_VER_LATEST)
443 Пустое тело функции.
```

<a id="sym-739425"></a>

## FRigVMStreamSearch::FRigVMStreamSearch

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 454 · prototype

```
FRigVMStreamSearch::FRigVMStreamSearch(const FString & InSearchValue,const FRigVMStreamSearchOptions & InSearchOptions=FRigVMStreamSearchOptions ())
```

[Разбор связанной реализации](symbols-0740.md#sym-739252)

Комментарий исходника

```
Constructor
```

<a id="sym-739426"></a>

## FRigVMStreamSearch::Init

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 457 · prototype

```
bool FRigVMStreamSearch::Init()
```

[Разбор связанной реализации](symbols-0740.md#sym-739253)

Комментарий исходника

```
Begin FRunnable Interface
```

<a id="sym-739427"></a>

## FRigVMStreamSearch::Run

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 459 · prototype

```
uint32 FRigVMStreamSearch::Run()
```

[Разбор связанной реализации](symbols-0740.md#sym-739254)

<a id="sym-739428"></a>

## FRigVMStreamSearch::Stop

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 461 · prototype

```
void FRigVMStreamSearch::Stop()
```

[Разбор связанной реализации](symbols-0740.md#sym-739256)

<a id="sym-739429"></a>

## FRigVMStreamSearch::Exit

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 463 · prototype

```
void FRigVMStreamSearch::Exit()
```

[Разбор связанной реализации](symbols-0740.md#sym-739257)

<a id="sym-739430"></a>

## FRigVMStreamSearch::EnsureCompletion

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 467 · prototype

```
void FRigVMStreamSearch::EnsureCompletion()
```

[Разбор связанной реализации](symbols-0740.md#sym-739258)

Комментарий исходника

```
Brings the thread to a safe stop before continuing.
```

<a id="sym-739431"></a>

## FRigVMStreamSearch::IsComplete

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 470 · prototype

```
bool FRigVMStreamSearch::IsComplete() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739259)

Комментарий исходника

```
Returns TRUE if the thread is done with it's work.
```

<a id="sym-739432"></a>

## FRigVMStreamSearch::WasStopped

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 473 · prototype

```
bool FRigVMStreamSearch::WasStopped() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739260)

Комментарий исходника

```
Returns TRUE if Stop() was called while work is still pending.
```

<a id="sym-739433"></a>

## FRigVMStreamSearch::GetFilteredItems

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 480 · prototype

```
void FRigVMStreamSearch::GetFilteredItems(TArray<TSharedPtr<class FRigVMFindInBlueprintsResult>> & OutItemsFound)
```

Комментарий исходника

```
Appends the items filtered through the search filter to the passed array

@param OutItemsFound		All the items found since last queried
```

<a id="sym-739434"></a>

## FRigVMStreamSearch::GetPercentComplete

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 483 · prototype

```
float FRigVMStreamSearch::GetPercentComplete() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739262)

Комментарий исходника

```
Helper function to query the percent complete this search is
```

<a id="sym-739435"></a>

## FRigVMStreamSearch::GetOutOfDateCount

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 486 · function

```
int32 FRigVMStreamSearch::GetOutOfDateCount() const
```

AST · строки 486–489

```
488 Возвращает BlueprintCountBelowVersion
```

<a id="sym-739436"></a>

## FRigVMStreamSearch::GetFilteredImaginaryResults

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 492 · prototype

```
void FRigVMStreamSearch::GetFilteredImaginaryResults(TArray<FRigVMImaginaryFiBDataSharedPtr> & OutFilteredImaginaryResults)
```

[Разбор связанной реализации](symbols-0740.md#sym-739263)

Комментарий исходника

```
Returns the FilteredImaginaryResults from the search query, these results have been filtered by the ImaginaryDataFilter.
```

<a id="sym-739437"></a>

## FRigVMFindInBlueprintSearchManager::Get

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 535 · prototype

```
FRigVMFindInBlueprintSearchManager & FRigVMFindInBlueprintSearchManager::Get()
```

[Разбор связанной реализации](symbols-0740.md#sym-739337)

<a id="sym-739438"></a>

## FRigVMFindInBlueprintSearchManager::FRigVMFindInBlueprintSearchManager

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 537 · prototype

```
FRigVMFindInBlueprintSearchManager::FRigVMFindInBlueprintSearchManager()
```

[Разбор связанной реализации](symbols-0740.md#sym-739338)

<a id="sym-739439"></a>

## FRigVMFindInBlueprintSearchManager::~FRigVMFindInBlueprintSearchManager

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 538 · prototype

```
FRigVMFindInBlueprintSearchManager::~FRigVMFindInBlueprintSearchManager()
```

[Разбор связанной реализации](symbols-0740.md#sym-739339)

<a id="sym-739440"></a>

## FRigVMFindInBlueprintSearchManager::Tick

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 541 · prototype

```
void FRigVMFindInBlueprintSearchManager::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0740.md#sym-739397)

Комментарий исходника

```
~ Begin FTickableObject Interface
```

<a id="sym-739441"></a>

## FRigVMFindInBlueprintSearchManager::IsTickable

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 542 · prototype

```
bool FRigVMFindInBlueprintSearchManager::IsTickable() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739398)

<a id="sym-739442"></a>

## FRigVMFindInBlueprintSearchManager::GetStatId

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 543 · prototype

```
TStatId FRigVMFindInBlueprintSearchManager::GetStatId() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739399)

<a id="sym-739443"></a>

## FRigVMFindInBlueprintSearchManager::ApplySearchDataToDatabase

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 552 · prototype

```
void FRigVMFindInBlueprintSearchManager::ApplySearchDataToDatabase(FRigVMSearchData InSearchData,bool bAllowNewEntry=false)
```

[Разбор связанной реализации](symbols-0740.md#sym-739348)

Комментарий исходника

```
Applies the given search data to a matching entry in the database. Optionally adds a new entry if a match is not found.

@param InSearchData		Search data to be applied
@param bAllowNewEntry	Whether to allow a new entry to be added if a match is not found
```

<a id="sym-739444"></a>

## FRigVMFindInBlueprintSearchManager::GetSearchDataForAssetPath

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 560 · prototype

```
FRigVMSearchData FRigVMFindInBlueprintSearchManager::GetSearchDataForAssetPath(const FSoftObjectPath & InAssetPath)
```

[Разбор связанной реализации](symbols-0740.md#sym-739347)

Комментарий исходника

```
Given an asset path, locate and return a copy of its matching search data in the index cache.

@param InAssetPath				Asset path (search index key).
@return							Matching search data from the index cache. Will return invalid (empty) search data if a matching entry was not found.
```

<a id="sym-739445"></a>

## FRigVMFindInBlueprintSearchManager::AddOrUpdateBlueprintSearchMetadata

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 569 · prototype

```
void FRigVMFindInBlueprintSearchManager::AddOrUpdateBlueprintSearchMetadata(UBlueprint * InBlueprint,ERigVMAddOrUpdateBlueprintSearchMetadataFlags InFlags=ERigVMAddOrUpdateBlueprintSearchMetadataFlags::None,ERigVMFiBVersion InVersion=ERigVMFiBVersion::RIGVM_FIB_VER_NONE)
```

[Разбор связанной реализации](symbols-0740.md#sym-739356)

Комментарий исходника

```
Gathers the Blueprint's search metadata and adds or updates it in the cache

@param InBlueprint		Blueprint to cache the searchable data for
@param InFlags			Flags to assist with controlling this function's behavior
@param InVersion			Allows the caller to override the format version to use for caching
```

<a id="sym-739446"></a>

## FRigVMFindInBlueprintSearchManager::BeginSearchQuery

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 576 · prototype

```
void FRigVMFindInBlueprintSearchManager::BeginSearchQuery(const class FRigVMStreamSearch * InSearchOriginator)
```

[Разбор связанной реализации](symbols-0740.md#sym-739360)

Комментарий исходника

```
Starts a search query, the FiB manager handles where the thread is at in the search query at all times so that post-save of the cache to disk it can correct the index

@param InSearchOriginator		Pointer to the thread object that the query originates from
```

<a id="sym-739447"></a>

## FRigVMFindInBlueprintSearchManager::ContinueSearchQuery

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 585 · prototype

```
bool FRigVMFindInBlueprintSearchManager::ContinueSearchQuery(const class FRigVMStreamSearch * InSearchOriginator,FRigVMSearchData & OutSearchData)
```

[Разбор связанной реализации](symbols-0740.md#sym-739361)

Комментарий исходника

```
Continues a search query, returning a single piece of search data

@param InSearchOriginator		Pointer to the thread object that the query originates from
@param OutSearchData				Result of the search, if there is any Blueprint search data still available to query
@return							TRUE if the search was successful, FALSE if the search is complete
```

<a id="sym-739448"></a>

## FRigVMFindInBlueprintSearchManager::EnsureSearchQueryEnds

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 593 · prototype

```
void FRigVMFindInBlueprintSearchManager::EnsureSearchQueryEnds(const class FRigVMStreamSearch * InSearchOriginator)
```

[Разбор связанной реализации](symbols-0740.md#sym-739362)

Комментарий исходника

```
This function ensures that the passed in search query ends in a safe manner. The search will no longer be valid to this manager, though it does not destroy any objects.
Use this whenever the search is finished or canceled.

@param InSearchOriginator	Identifying search stream to be stopped
```

<a id="sym-739449"></a>

## FRigVMFindInBlueprintSearchManager::GetPercentComplete

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 601 · prototype

```
float FRigVMFindInBlueprintSearchManager::GetPercentComplete(const class FRigVMStreamSearch * InSearchOriginator) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739363)

Комментарий исходника

```
Query how far along a search thread is

@param OutSearchData				Result of the search, if there is any Blueprint search data still available to query
@return							Percent along the search thread is
```

<a id="sym-739450"></a>

## FRigVMFindInBlueprintSearchManager::QuerySingleBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 610 · prototype

```
FRigVMSearchData FRigVMFindInBlueprintSearchManager::QuerySingleBlueprint(UBlueprint * InBlueprint,bool bInRebuildSearchData)
```

[Разбор связанной реализации](symbols-0740.md#sym-739364)

Комментарий исходника

```
Query for a single, specific Blueprint's search data.

@param InBlueprint				The Blueprint to search for
@param bInRebuildSearchData		When TRUE the search data will be freshly collected
@return							The search data, or invalid (empty) search data if not found
```

<a id="sym-739451"></a>

## FRigVMFindInBlueprintSearchManager::ProcessEncodedValueForUnloadedBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 613 · prototype

```
bool FRigVMFindInBlueprintSearchManager::ProcessEncodedValueForUnloadedBlueprint(FRigVMSearchData & SearchData)
```

[Разбор связанной реализации](symbols-0740.md#sym-739343)

Комментарий исходника

```
Processes the encoded string value in the SearchData into the intermediate format, return true if string and version were valid
```

<a id="sym-739452"></a>

## FRigVMFindInBlueprintSearchManager::GetNumberUnindexedAssets

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 616 · prototype

```
int32 FRigVMFindInBlueprintSearchManager::GetNumberUnindexedAssets() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739381)

Комментарий исходника

```
Returns the number of unindexed Blueprints, either due to not having been indexed before, or AR data being out-of-date
```

<a id="sym-739453"></a>

## FRigVMFindInBlueprintSearchManager::GetNumberUncachedAssets

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 619 · prototype

```
int32 FRigVMFindInBlueprintSearchManager::GetNumberUncachedAssets() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739382)

Комментарий исходника

```
Returns the number of uncached assets during an active indexing operation
```

<a id="sym-739454"></a>

## FRigVMFindInBlueprintSearchManager::CacheAllAssets

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 627 · prototype

```
void FRigVMFindInBlueprintSearchManager::CacheAllAssets(TWeakPtr<class SRigVMFindInBlueprints> InSourceWidget,const FRigVMFindInBlueprintCachingOptions & InCachingOptions)
```

[Разбор связанной реализации](symbols-0740.md#sym-739375)

Комментарий исходника

```
Starts a task to cache Blueprints at a rate of 1 per tick

@param InSourceWidget				The source RigVMFindInBlueprints widget, this widget will be informed when caching is complete
@param InCachingOptions				Options to configure the caching task
```

<a id="sym-739455"></a>

## FRigVMFindInBlueprintSearchManager::ExportOutdatedAssetList

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 632 · prototype

```
void FRigVMFindInBlueprintSearchManager::ExportOutdatedAssetList()
```

[Разбор связанной реализации](symbols-0740.md#sym-739376)

Комментарий исходника

```
Exports a list of all unindexed assets to Saved/RigVMFindInBlueprints_OutdatedAssetList.txt
```

<a id="sym-739456"></a>

## FRigVMFindInBlueprintSearchManager::OnCacheAllUnindexedAssets

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 640 · prototype

```
void FRigVMFindInBlueprintSearchManager::OnCacheAllUnindexedAssets(bool bInSourceControlActive,bool bInCheckoutAndSave)
```

[Разбор связанной реализации](symbols-0740.md#sym-739374)

Комментарий исходника

```
Starts the actual caching process

@param bInSourceControlActive		TRUE if source control is active
@param bInCheckoutAndSave			TRUE if the system should checkout and save all assets that need to be reindexed
```

<a id="sym-739457"></a>

## FRigVMFindInBlueprintSearchManager::CancelCacheAll

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 643 · prototype

```
void FRigVMFindInBlueprintSearchManager::CancelCacheAll(SRigVMFindInBlueprints * InFindInBlueprintWidget)
```

[Разбор связанной реализации](symbols-0740.md#sym-739377)

Комментарий исходника

```
Stops the caching process where it currently is at, the rest can be continued later
```

<a id="sym-739458"></a>

## FRigVMFindInBlueprintSearchManager::GetCurrentCacheIndex

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 646 · prototype

```
int32 FRigVMFindInBlueprintSearchManager::GetCurrentCacheIndex() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739378)

Комментарий исходника

```
Returns the current index in the caching
```

<a id="sym-739459"></a>

## FRigVMFindInBlueprintSearchManager::GetCurrentCacheBlueprintPath

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 649 · prototype

```
FSoftObjectPath FRigVMFindInBlueprintSearchManager::GetCurrentCacheBlueprintPath() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739379)

Комментарий исходника

```
Returns the path of the current Blueprint being cached
```

<a id="sym-739460"></a>

## FRigVMFindInBlueprintSearchManager::GetCacheProgress

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 652 · prototype

```
float FRigVMFindInBlueprintSearchManager::GetCacheProgress() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739380)

Комментарий исходника

```
Returns the progress complete on the caching
```

<a id="sym-739461"></a>

## FRigVMFindInBlueprintSearchManager::GetFailedToCachePathList

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 655 · function

```
TSet<FSoftObjectPath> FRigVMFindInBlueprintSearchManager::GetFailedToCachePathList() const
```

AST · строки 655–655

```
655 Возвращает FailedToCachePaths
```

<a id="sym-739462"></a>

## FRigVMFindInBlueprintSearchManager::GetFailedToCacheCount

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 658 · function

```
int32 FRigVMFindInBlueprintSearchManager::GetFailedToCacheCount() const
```

Возвращает результат FailedToCachePaths.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 658–658

```
658 Возвращает FailedToCachePaths.Num()
```

<a id="sym-739463"></a>

## FRigVMFindInBlueprintSearchManager::HasCachingFailed

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 661 · function

```
bool FRigVMFindInBlueprintSearchManager::HasCachingFailed() const
```

AST · строки 661–661

```
661 Возвращает FailedToCachePaths.Num() > 0
```

<a id="sym-739464"></a>

## FRigVMFindInBlueprintSearchManager::StartedCachingBlueprints

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 664 · prototype

```
void FRigVMFindInBlueprintSearchManager::StartedCachingBlueprints(ERigVMFiBCacheOpType InCacheOpType,ERigVMFiBCacheOpFlags InCacheOpFlags)
```

[Разбор связанной реализации](symbols-0740.md#sym-739383)

Комментарий исходника

```
Callback to note that Blueprint caching is started
```

<a id="sym-739465"></a>

## FRigVMFindInBlueprintSearchManager::FinishedCachingBlueprints

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 671 · prototype

```
void FRigVMFindInBlueprintSearchManager::FinishedCachingBlueprints(ERigVMFiBCacheOpType InCacheOpType,ERigVMFiBCacheOpFlags InCacheOpFlags,int32 InNumberCached,TSet<FSoftObjectPath> & InFailedToCacheList)
```

[Разбор связанной реализации](symbols-0740.md#sym-739384)

Комментарий исходника

```
Callback to note that Blueprint caching is complete

@param InNumberCached		The number of Blueprints cached, to be chopped off the existing array so the rest (if any) can be finished later
```

<a id="sym-739466"></a>

## FRigVMFindInBlueprintSearchManager::IsCacheInProgress

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 674 · prototype

```
bool FRigVMFindInBlueprintSearchManager::IsCacheInProgress() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739385)

Комментарий исходника

```
Returns TRUE if Blueprints are being cached.
```

<a id="sym-739467"></a>

## FRigVMFindInBlueprintSearchManager::IsUnindexedCacheInProgress

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 677 · prototype

```
bool FRigVMFindInBlueprintSearchManager::IsUnindexedCacheInProgress() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739386)

Комментарий исходника

```
Returns TRUE if unindexed Blueprints are being cached (since this can block the UI)
```

<a id="sym-739468"></a>

## FRigVMFindInBlueprintSearchManager::IsAssetDiscoveryInProgress

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 680 · prototype

```
bool FRigVMFindInBlueprintSearchManager::IsAssetDiscoveryInProgress() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739387)

Комментарий исходника

```
Returns TRUE if we're still inside the initial asset discovery and registration stage
```

<a id="sym-739469"></a>

## FRigVMFindInBlueprintSearchManager::IsAsyncSearchQueryInProgress

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 683 · prototype

```
bool FRigVMFindInBlueprintSearchManager::IsAsyncSearchQueryInProgress() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739388)

Комментарий исходника

```
Returns TRUE if there are one or more active asynchronous search queries
```

<a id="sym-739470"></a>

## FRigVMFindInBlueprintSearchManager::GetSourceCachingWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 686 · function

```
TWeakPtr<SRigVMFindInBlueprints> FRigVMFindInBlueprintSearchManager::GetSourceCachingWidget() const
```

AST · строки 686–686

```
686 Возвращает SourceCachingWidget
```

<a id="sym-739471"></a>

## FRigVMFindInBlueprintSearchManager::EnableGatheringData

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 688 · function

```
void FRigVMFindInBlueprintSearchManager::EnableGatheringData(bool bInEnableGatheringData)
```

Выполняет присваивание bEnableGatheringData из bInEnableGatheringData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 688–688

```
688 Записывает в bEnableGatheringData значение bInEnableGatheringData
```

<a id="sym-739472"></a>

## FRigVMFindInBlueprintSearchManager::IsGatheringDataEnabled

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 690 · function

```
bool FRigVMFindInBlueprintSearchManager::IsGatheringDataEnabled() const
```

AST · строки 690–690

```
690 Возвращает bEnableGatheringData
```

<a id="sym-739473"></a>

## FRigVMFindInBlueprintSearchManager::ShouldEnableDeveloperMenuTools

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 693 · function

```
bool FRigVMFindInBlueprintSearchManager::ShouldEnableDeveloperMenuTools() const
```

AST · строки 693–693

```
693 Возвращает bEnableDeveloperMenuTools
```

<a id="sym-739474"></a>

## FRigVMFindInBlueprintSearchManager::ShouldEnableSearchResultTemplates

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 696 · function

```
bool FRigVMFindInBlueprintSearchManager::ShouldEnableSearchResultTemplates() const
```

Возвращает результат применения оператора ! к bDisableSearchResultTemplates.

AST · строки 696–696

```
696 Возвращает !bDisableSearchResultTemplates
```

<a id="sym-739475"></a>

## FRigVMFindInBlueprintSearchManager::GetGlobalFindResults

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 699 · prototype

```
TSharedPtr<SRigVMFindInBlueprints> FRigVMFindInBlueprintSearchManager::GetGlobalFindResults()
```

[Разбор связанной реализации](symbols-0740.md#sym-739394)

Комментарий исходника

```
Find or create the global find results widget
```

<a id="sym-739476"></a>

## FRigVMFindInBlueprintSearchManager::EnableGlobalFindResults

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 702 · prototype

```
void FRigVMFindInBlueprintSearchManager::EnableGlobalFindResults(bool bEnable)
```

[Разбор связанной реализации](symbols-0740.md#sym-739395)

Комментарий исходника

```
Enable or disable the global find results tab feature
```

<a id="sym-739477"></a>

## FRigVMFindInBlueprintSearchManager::CloseOrphanedGlobalFindResultsTabs

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 705 · prototype

```
void FRigVMFindInBlueprintSearchManager::CloseOrphanedGlobalFindResultsTabs(TSharedPtr<class FTabManager> TabManager)
```

[Разбор связанной реализации](symbols-0740.md#sym-739396)

Комментарий исходника

```
Close any orphaned global find results tabs for a particular tab manager
```

<a id="sym-739478"></a>

## FRigVMFindInBlueprintSearchManager::IsGlobalFindResultsOpen

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 708 · function

```
bool FRigVMFindInBlueprintSearchManager::IsGlobalFindResultsOpen() const
```

AST · строки 708–708

```
708 Возвращает GlobalFindResults.Num() > 0
```

<a id="sym-739479"></a>

## FRigVMFindInBlueprintSearchManager::GlobalFindResultsClosed

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 710 · prototype

```
void FRigVMFindInBlueprintSearchManager::GlobalFindResultsClosed(const TSharedRef<SRigVMFindInBlueprints> & FindResults)
```

[Разбор связанной реализации](symbols-0740.md#sym-739390)

<a id="sym-739480"></a>

## FRigVMFindInBlueprintSearchManager::DumpCache

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 713 · prototype

```
void FRigVMFindInBlueprintSearchManager::DumpCache(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0740.md#sym-739369)

Комментарий исходника

```
Dumps the full index cache to the given stream (for debugging purposes)
```

<a id="sym-739481"></a>

## FRigVMFindInBlueprintSearchManager::DoRandomIndexCacheRebuild

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 716 · prototype

```
void FRigVMFindInBlueprintSearchManager::DoRandomIndexCacheRebuild()
```

[Разбор связанной реализации](symbols-0740.md#sym-739370)

Комментарий исходника

```
Randomly initiates a partial rebuild of the index cache (for debugging purposes)
```

<a id="sym-739482"></a>

## FRigVMFindInBlueprintSearchManager::ConvertHexStringToFText

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 720 · prototype

```
FText FRigVMFindInBlueprintSearchManager::ConvertHexStringToFText(FString InHexString)
```

[Разбор связанной реализации](symbols-0740.md#sym-739371)

Комментарий исходника

```
Converts a string of hex characters, previously converted by ConvertFTextToHexString, to an FText.
```

<a id="sym-739483"></a>

## FRigVMFindInBlueprintSearchManager::ConvertFTextToHexString

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 723 · prototype

```
FString FRigVMFindInBlueprintSearchManager::ConvertFTextToHexString(FText InValue)
```

[Разбор связанной реализации](symbols-0740.md#sym-739372)

Комментарий исходника

```
Serializes an FText to memory and converts the memory into a string of hex characters
```

<a id="sym-739484"></a>

## FRigVMFindInBlueprintSearchManager::ConvertJsonStringToObject

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 726 · prototype

```
TSharedPtr<class FJsonObject> FRigVMFindInBlueprintSearchManager::ConvertJsonStringToObject(FRigVMSearchDataVersionInfo InVersionInfo,const FString & InJsonString,TMap<int32,FText> & OutFTextLookupTable)
```

[Разбор связанной реализации](symbols-0740.md#sym-739389)

Комментарий исходника

```
Given a fully constructed Find-in-Blueprint FString of searchable data, will parse and construct a JsonObject
```

<a id="sym-739485"></a>

## FRigVMFindInBlueprintSearchManager::GenerateSearchIndexForDebugging

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 729 · prototype

```
FString FRigVMFindInBlueprintSearchManager::GenerateSearchIndexForDebugging(UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-0740.md#sym-739373)

Комментарий исходника

```
Generates a human-readable search index for the given Blueprint (for debugging purposes)
```

<a id="sym-739486"></a>

## FRigVMFindInBlueprintSearchManager::Initialize

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 733 · prototype

```
void FRigVMFindInBlueprintSearchManager::Initialize()
```

[Разбор связанной реализации](symbols-0740.md#sym-739340)

Комментарий исходника

```
Initializes the FiB manager
```

<a id="sym-739487"></a>

## FRigVMFindInBlueprintSearchManager::PauseFindInBlueprintSearch

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 736 · prototype

```
void FRigVMFindInBlueprintSearchManager::PauseFindInBlueprintSearch()
```

[Разбор связанной реализации](symbols-0740.md#sym-739365)

Комментарий исходника

```
Callback hook during pre-garbage collection, pauses all processing searches so that the GC can do it's job
```

<a id="sym-739488"></a>

## FRigVMFindInBlueprintSearchManager::UnpauseFindInBlueprintSearch

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 739 · prototype

```
void FRigVMFindInBlueprintSearchManager::UnpauseFindInBlueprintSearch()
```

[Разбор связанной реализации](symbols-0740.md#sym-739366)

Комментарий исходника

```
Callback hook during post-garbage collection, saves the cache to disk and unpauses all processing searches
```

<a id="sym-739489"></a>

## FRigVMFindInBlueprintSearchManager::OnAssetAdded

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 742 · prototype

```
void FRigVMFindInBlueprintSearchManager::OnAssetAdded(const struct FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0740.md#sym-739341)

Комментарий исходника

```
Callback hook from the Asset Registry when an asset is added
```

<a id="sym-739490"></a>

## FRigVMFindInBlueprintSearchManager::OnAssetRemoved

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 745 · prototype

```
void FRigVMFindInBlueprintSearchManager::OnAssetRemoved(const struct FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0740.md#sym-739350)

Комментарий исходника

```
Callback hook from the Asset Registry, marks the asset for deletion from the cache
```

<a id="sym-739491"></a>

## FRigVMFindInBlueprintSearchManager::OnAssetRenamed

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 748 · prototype

```
void FRigVMFindInBlueprintSearchManager::OnAssetRenamed(const struct FAssetData & InAssetData,const FString & InOldName)
```

[Разбор связанной реализации](symbols-0740.md#sym-739351)

Комментарий исходника

```
Callback hook from the Asset Registry, marks the asset for deletion from the cache
```

<a id="sym-739492"></a>

## FRigVMFindInBlueprintSearchManager::OnAssetRegistryFilesLoaded

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 751 · prototype

```
void FRigVMFindInBlueprintSearchManager::OnAssetRegistryFilesLoaded()
```

[Разбор связанной реализации](symbols-0740.md#sym-739352)

Комментарий исходника

```
Callback hook from the Asset Registry, signals that the initial asset discovery stage has been completed
```

<a id="sym-739493"></a>

## FRigVMFindInBlueprintSearchManager::OnAssetLoaded

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 754 · prototype

```
void FRigVMFindInBlueprintSearchManager::OnAssetLoaded(class UObject * InAsset)
```

[Разбор связанной реализации](symbols-0740.md#sym-739353)

Комментарий исходника

```
Callback hook from the Asset Registry when an asset is loaded
```

<a id="sym-739494"></a>

## FRigVMFindInBlueprintSearchManager::OnBlueprintUnloaded

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 757 · prototype

```
void FRigVMFindInBlueprintSearchManager::OnBlueprintUnloaded(class UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-0740.md#sym-739354)

Комментарий исходника

```
Callback from Kismet when a Blueprint is unloaded
```

<a id="sym-739495"></a>

## FRigVMFindInBlueprintSearchManager::OnReloadComplete

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 760 · prototype

```
void FRigVMFindInBlueprintSearchManager::OnReloadComplete(EReloadCompleteReason Reason)
```

[Разбор связанной реализации](symbols-0740.md#sym-739355)

Комментарий исходника

```
Callback hook from the Reload manager that indicates that a module has been reloaded
```

<a id="sym-739496"></a>

## FRigVMFindInBlueprintSearchManager::GetSearchDataForIndex

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 763 · prototype

```
FRigVMSearchData FRigVMFindInBlueprintSearchManager::GetSearchDataForIndex(int32 CacheIndex)
```

[Разбор связанной реализации](symbols-0740.md#sym-739346)

Комментарий исходника

```
Returns a copy of the search data that's cached at the given index. Will return invalid (empty) search data if the index is out of range
```

<a id="sym-739497"></a>

## FRigVMFindInBlueprintSearchManager::CleanCache

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 766 · prototype

```
void FRigVMFindInBlueprintSearchManager::CleanCache()
```

[Разбор связанной реализации](symbols-0740.md#sym-739367)

Комментарий исходника

```
Cleans the cache of any excess data from Blueprints that have been moved, renamed, or deleted. Occurs during post-garbage collection
```

<a id="sym-739498"></a>

## FRigVMFindInBlueprintSearchManager::BuildCache

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 769 · prototype

```
void FRigVMFindInBlueprintSearchManager::BuildCache()
```

[Разбор связанной реализации](symbols-0740.md#sym-739368)

Комментарий исходника

```
Builds the cache from all available Blueprint assets that the asset registry has discovered at the time of this function. Occurs on startup
```

<a id="sym-739499"></a>

## FRigVMFindInBlueprintSearchManager::AddSearchDataToDatabase

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 777 · prototype

```
int32 FRigVMFindInBlueprintSearchManager::AddSearchDataToDatabase(FRigVMSearchData InSearchData)
```

Комментарий исходника

```
Helper to properly add a Blueprint's SearchData to the database

@param InSearchData		Data to add to the database
@return					Index into the SearchArray for looking up the added item
```

<a id="sym-739500"></a>

## FRigVMFindInBlueprintSearchManager::RemoveBlueprintByPath

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 780 · prototype

```
void FRigVMFindInBlueprintSearchManager::RemoveBlueprintByPath(const FSoftObjectPath & InPath)
```

[Разбор связанной реализации](symbols-0740.md#sym-739349)

Комментарий исходника

```
Removes a Blueprint from being managed by the FiB system by passing in the UBlueprint's path
```

<a id="sym-739501"></a>

## FRigVMFindInBlueprintSearchManager::AddUnloadedBlueprintSearchMetadata

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 783 · prototype

```
void FRigVMFindInBlueprintSearchManager::AddUnloadedBlueprintSearchMetadata(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0740.md#sym-739342)

Комментарий исходника

```
Adds a new search database entry for unloaded asset data
```

<a id="sym-739502"></a>

## FRigVMFindInBlueprintSearchManager::ExtractUnloadedFiBData

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 786 · prototype

```
void FRigVMFindInBlueprintSearchManager::ExtractUnloadedFiBData(const FAssetData & InAssetData,FString * InFiBData,FName InKeyForFiBData,ERigVMFiBVersion InFiBDataVersion)
```

[Разбор связанной реализации](symbols-0740.md#sym-739344)

Комментарий исходника

```
Begins the process of extracting FiB data from an unloaded asset
```

<a id="sym-739503"></a>

## FRigVMFindInBlueprintSearchManager::GetGlobalFindResultsTabLabel

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 789 · prototype

```
FText FRigVMFindInBlueprintSearchManager::GetGlobalFindResultsTabLabel(int32 TabIdx)
```

[Разбор связанной реализации](symbols-0740.md#sym-739391)

Комментарий исходника

```
Determines the global find results tab label
```

<a id="sym-739504"></a>

## FRigVMFindInBlueprintSearchManager::SpawnGlobalFindResultsTab

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 792 · prototype

```
TSharedRef<SDockTab> FRigVMFindInBlueprintSearchManager::SpawnGlobalFindResultsTab(const FSpawnTabArgs & SpawnTabArgs,int32 TabIdx)
```

[Разбор связанной реализации](symbols-0740.md#sym-739392)

Комментарий исходника

```
Handler for a request to spawn a new global find results tab
```

<a id="sym-739505"></a>

## FRigVMFindInBlueprintSearchManager::OpenGlobalFindResultsTab

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 795 · prototype

```
TSharedPtr<SRigVMFindInBlueprints> FRigVMFindInBlueprintSearchManager::OpenGlobalFindResultsTab()
```

[Разбор связанной реализации](symbols-0740.md#sym-739393)

Комментарий исходника

```
Creates and opens a new global find results tab
```

<a id="sym-739506"></a>

## FRigVMFindInBlueprintSearchManager::FActiveSearchQuery::FActiveSearchQuery

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 808 · function

```
FRigVMFindInBlueprintSearchManager::FActiveSearchQuery::FActiveSearchQuery()
```

AST · строки 808–812

```
809 Инициализирует — :NextIndex(0) ,SearchCount(0)
811 Пустое тело функции.
```

<a id="sym-739507"></a>

## FRigVMFindInBlueprintSearchManager::FindSearchQuery

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 818 · prototype

```
FActiveSearchQueryPtr FRigVMFindInBlueprintSearchManager::FindSearchQuery(const class FRigVMStreamSearch * InSearchOriginator) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739357)

Комментарий исходника

```
Thread-safe access to the active search query that's mapped to the given stream search
```

<a id="sym-739508"></a>

## FRigVMFindInBlueprintSearchManager::GetNextSearchDataForQuery

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 821 · prototype

```
FRigVMSearchData FRigVMFindInBlueprintSearchManager::GetNextSearchDataForQuery(const FRigVMStreamSearch * InSearchOriginator,FActiveSearchQueryPtr InSearchQueryPtr,bool bCheckDeferredList)
```

[Разбор связанной реализации](symbols-0740.md#sym-739358)

Комментарий исходника

```
Returns the next pending search data for the given query and advances the index to the next entry
```

<a id="sym-739509"></a>

## FRigVMFindInBlueprintSearchManager::BlockSearchQueryIfPaused

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 824 · prototype

```
void FRigVMFindInBlueprintSearchManager::BlockSearchQueryIfPaused()
```

[Разбор связанной реализации](symbols-0740.md#sym-739359)

Комментарий исходника

```
If searches are paused, blocks the calling thread until searching is resumed
```

<a id="sym-739510"></a>

## FRigVMDisableGatheringDataOnScope::FRigVMDisableGatheringDataOnScope

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 919 · function

```
FRigVMDisableGatheringDataOnScope::FRigVMDisableGatheringDataOnScope()
```

AST · строки 919–922

```
919 Инициализирует — : bOriginallyEnabled(FRigVMFindInBlueprintSearchManager::Get().IsGatheringDataEnabled())
921 Вызывает FRigVMFindInBlueprintSearchManager::Get().EnableGatheringData(false)
```

<a id="sym-739511"></a>

## FRigVMDisableGatheringDataOnScope::~FRigVMDisableGatheringDataOnScope

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprintManager.h, строка 923 · function

```
FRigVMDisableGatheringDataOnScope::~FRigVMDisableGatheringDataOnScope()
```

AST · строки 923–926

```
925 Вызывает FRigVMFindInBlueprintSearchManager::Get().EnableGatheringData(bOriginallyEnabled)
```

<a id="sym-739512"></a>

## RigVMFindInBlueprintsHelpers::GetFunctionOriginClass

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 108 · function

```
UClass * RigVMFindInBlueprintsHelpers::GetFunctionOriginClass(const UFunction * Function)
```

AST · строки 108–148

```
111 Если (!Function)
113   Возвращает nullptr
117 Цикл с условием — while (const UFunction* SuperFunction = Function->GetSuperFunction())
119   Записывает в Function значение SuperFunction
123 Объявляет — UClass* OwnerClass = Function->GetOwnerClass() && Function->GetOwnerClass()->GetAuthoritativeClass() ? Function->GetOwnerClass()->GetAuthoritativeClass() : Function->GetOwnerClass();
126 Если (const UBlueprintGeneratedClass* BPGC = Cast<UBlueprintGeneratedClass>(OwnerClass))
128   Объявляет — const FName FunctionName = Function->GetFName();
129   Перебор — for (const FImplementedInterface& Interface : BPGC->Interfaces)
131     Если (!Interface.Class)
133       Переходит к следующей итерации — continue;
136     Если (UFunction* InterfaceFunction = Interface.Class->FindFunctionByName(FunctionName))
138       Если (InterfaceFunction->IsSignatureCompatibleWith(Function))
140         Записывает в OwnerClass значение Interface.Class
141         Выходит из ближайшего цикла или switch — break;
147 Возвращает OwnerClass
```

<a id="sym-739513"></a>

## RigVMFindInBlueprintsHelpers::ConstructSearchTermFromFunction

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 150 · function

```
bool RigVMFindInBlueprintsHelpers::ConstructSearchTermFromFunction(const UFunction * Function,FString & SearchTerm)
```

AST · строки 150–167

```
152 Если (!Function)
154   Возвращает false
157 Объявляет — const UClass* FuncOriginClass = GetFunctionOriginClass(Function);
158 Если (!FuncOriginClass)
160   Возвращает false
163 Объявляет — const FString FunctionNativeName = Function->GetName();
164 Объявляет — const FString TargetTypeName = FuncOriginClass->GetPathName();
165 Записывает в SearchTerm значение FString::Printf(TEXT("Nodes(\"Native Name\"=+\"%s\" && (Pins(Name=Target && ObjectClass=+\"%s\") || FuncOriginClass=+\"%s\"))"), *FunctionNativeName, *TargetTypeName, *TargetTypeName)
166 Возвращает true
```

<a id="sym-739514"></a>

## RigVMFindInBlueprintsHelpers::AsFText

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 169 · function

```
FText RigVMFindInBlueprintsHelpers::AsFText(TSharedPtr<FJsonValue> InJsonValue,const TMap<int32,FText> & InLookupTable)
```

AST · строки 169–177

```
171 Если (const FText* LookupText = InLookupTable.Find(FCString::Atoi(*InJsonValue->AsString())))
173   Возвращает *LookupText
176 Возвращает LOCTEXT("FiBSerializationError", "There was an error in serialization!")
```

<a id="sym-739515"></a>

## RigVMFindInBlueprintsHelpers::AsFText

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 179 · function

```
FText RigVMFindInBlueprintsHelpers::AsFText(int32 InValue,const TMap<int32,FText> & InLookupTable)
```

AST · строки 179–187

```
181 Если (const FText* LookupText = InLookupTable.Find(InValue))
183   Возвращает *LookupText
186 Возвращает LOCTEXT("FiBSerializationError", "There was an error in serialization!")
```

<a id="sym-739516"></a>

## RigVMFindInBlueprintsHelpers::IsTextEqualToString

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 189 · function

```
bool RigVMFindInBlueprintsHelpers::IsTextEqualToString(const FText & InText,const FString & InString)
```

AST · строки 189–192

```
191 Возвращает InString == InText.ToString() || InString == *FTextInspector::GetSourceString(InText)
```

<a id="sym-739517"></a>

## RigVMFindInBlueprintsHelpers::GetPinTypeAsString

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 194 · function

```
FString RigVMFindInBlueprintsHelpers::GetPinTypeAsString(const FEdGraphPinType & InPinType)
```

AST · строки 194–207

```
196 Объявляет — FString Result = InPinType.PinCategory.ToString();
197 Если (UObject* SubCategoryObject = InPinType.PinSubCategoryObject.Get())
199   Обновляет Result операцией += с FString(" '") + SubCategoryObject->GetName() + "'"
201 Иначе
203   Обновляет Result операцией += с FString(" '") + InPinType.PinSubCategory.ToString() + "'"
206 Возвращает Result
```

<a id="sym-739518"></a>

## RigVMFindInBlueprintsHelpers::ParsePinType

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 209 · function

```
bool RigVMFindInBlueprintsHelpers::ParsePinType(FText InKey,FText InValue,FEdGraphPinType & InOutPinType)
```

AST · строки 209–239

```
211 Объявляет — bool bParsed = true;
213 Если (InKey.CompareTo(FRigVMFindInBlueprintSearchTags::FiB_PinCategory) == 0)
215   Записывает в InOutPinType.PinCategory значение *InValue.ToString()
217 Иначе
217   Если (InKey.CompareTo(FRigVMFindInBlueprintSearchTags::FiB_PinSubCategory) == 0)
219     Записывает в InOutPinType.PinSubCategory значение *InValue.ToString()
221   Иначе
221     Если (InKey.CompareTo(FRigVMFindInBlueprintSearchTags::FiB_ObjectClass) == 0)
223       Записывает в InOutPinType.PinSubCategory значение *InValue.ToString()
225     Иначе
225       Если (InKey.CompareTo(FRigVMFindInBlueprintSearchTags::FiB_IsArray) == 0)
227         Записывает в InOutPinType.ContainerType значение (InValue.ToString().ToBool() ? EPinContainerType::Array : EPinContainerType::None)
229       Иначе
229         Если (InKey.CompareTo(FRigVMFindInBlueprintSearchTags::FiB_IsReference) == 0)
231           Записывает в InOutPinType.bIsReference значение InValue.ToString().ToBool()
233         Иначе
235           Записывает в bParsed значение false
238 Возвращает bParsed
```

<a id="sym-739519"></a>

## RigVMFindInBlueprintsHelpers::ExpandAllChildren

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 241 · function

```
void RigVMFindInBlueprintsHelpers::ExpandAllChildren(FRigVMSearchResult InTreeNode,TSharedPtr<STreeView<TSharedPtr<FRigVMFindInBlueprintsResult>>> InTreeView)
```

AST · строки 241–251

```
243 Если (InTreeNode->Children.Num())
245   Вызывает InTreeView->SetItemExpansion(InTreeNode, true)
246   Цикл — for (int32 i = 0; i < InTreeNode->Children.Num(); i++)
248     Вызывает ExpandAllChildren(InTreeNode->Children[i], InTreeView)
```

<a id="sym-739520"></a>

## FRigVMFindInBlueprintsResult::FRigVMFindInBlueprintsResult

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 256 · function

```
FRigVMFindInBlueprintsResult::FRigVMFindInBlueprintsResult(const FText & InDisplayText)
```

AST · строки 256–259

```
257 Инициализирует — : DisplayText(InDisplayText)
258 Пустое тело функции.
```

<a id="sym-739521"></a>

## FRigVMFindInBlueprintsResult::OnClick

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 261 · function

```
FReply FRigVMFindInBlueprintsResult::OnClick()
```

AST · строки 261–279

```
264 Если (Parent.IsValid())
266   Возвращает Parent.Pin()->OnClick()
268 Иначе
271   Объявляет — UBlueprint* Blueprint = GetParentBlueprint();
272   Если (Blueprint)
274     Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(Blueprint, false)
278 Возвращает FReply::Handled()
```

<a id="sym-739522"></a>

## FRigVMFindInBlueprintsResult::GetObject

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 281 · function

```
UObject * FRigVMFindInBlueprintsResult::GetObject(UBlueprint * InBlueprint) const
```

Возвращает результат GetParentBlueprint без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает GetParentBlueprint()
```

<a id="sym-739523"></a>

## FRigVMFindInBlueprintsResult::GetCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 286 · function

```
FText FRigVMFindInBlueprintsResult::GetCategory() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–289

```
288 Возвращает FText::GetEmpty()
```

<a id="sym-739524"></a>

## FRigVMFindInBlueprintsResult::CreateIcon

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 291 · function

```
TSharedRef<SWidget> FRigVMFindInBlueprintsResult::CreateIcon() const
```

AST · строки 291–299

```
293 Объявляет — const FSlateBrush* Brush = NULL;
295 Возвращает SNew(SImage) .Image(Brush) .ColorAndOpacity(FStyleColors::Foreground) .ToolTipText( GetCategory() )
```

<a id="sym-739525"></a>

## FRigVMFindInBlueprintsResult::GetCommentText

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 301 · function

```
FString FRigVMFindInBlueprintsResult::GetCommentText() const
```

AST · строки 301–304

```
303 Возвращает CommentText
```

<a id="sym-739526"></a>

## FRigVMFindInBlueprintsResult::GetParentBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 306 · function

```
UBlueprint * FRigVMFindInBlueprintsResult::GetParentBlueprint() const
```

AST · строки 306–335

```
308 Объявляет — UBlueprint* ResultBlueprint = nullptr;
309 Если (Parent.IsValid())
311   Записывает в ResultBlueprint значение Parent.Pin()->GetParentBlueprint()
313 Иначе
315   Объявляет — UObject* Object;
317   Объявляет — TGuardValueAccessors<bool> IsEditorLoadingPackageGuard(UE::GetIsEditorLoadingPackage, UE::SetIsEditorLoadingPackage, true);
318   Записывает в Object значение LoadObject<UObject>(NULL, *DisplayText.ToString(), NULL, 0, NULL)
321   Если (UBlueprint* BlueprintObj = Cast<UBlueprint>(Object))
323     Записывает в ResultBlueprint значение BlueprintObj
325   Иначе
325     Если (UWorld* WorldObj = Cast<UWorld>(Object))
327       Если (WorldObj->PersistentLevel)
329         Записывает в ResultBlueprint значение Cast<UBlueprint>((UObject*)WorldObj->PersistentLevel->GetLevelScriptBlueprint(true))
334 Возвращает ResultBlueprint
```

<a id="sym-739527"></a>

## FRigVMFindInBlueprintsResult::GetDisplayString

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 337 · function

```
FText FRigVMFindInBlueprintsResult::GetDisplayString() const
```

AST · строки 337–340

```
339 Возвращает DisplayText
```

<a id="sym-739528"></a>

## FRigVMFindInBlueprintsGraphNode::FRigVMFindInBlueprintsGraphNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 345 · function

```
FRigVMFindInBlueprintsGraphNode::FRigVMFindInBlueprintsGraphNode()
```

AST · строки 345–349

```
346 Инициализирует — : Glyph(FAppStyle::GetAppStyleSetName(), "") , Class(nullptr)
348 Пустое тело функции.
```

<a id="sym-739529"></a>

## FRigVMFindInBlueprintsGraphNode::OnClick

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 351 · function

```
FReply FRigVMFindInBlueprintsGraphNode::OnClick()
```

AST · строки 351–365

```
353 Объявляет — UBlueprint* Blueprint = GetParentBlueprint();
354 Если (Blueprint)
356   Объявляет — UEdGraphNode* OutNode = NULL;
357   Если ( UEdGraphNode* GraphNode = FBlueprintEditorUtils::GetNodeByGUID(Blueprint, NodeGuid) )
359     Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(GraphNode, /*bRequestRename=*/false)
360     Возвращает FReply::Handled()
364 Возвращает FRigVMFindInBlueprintsResult::OnClick()
```

<a id="sym-739530"></a>

## FRigVMFindInBlueprintsGraphNode::CreateIcon

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 367 · function

```
TSharedRef<SWidget> FRigVMFindInBlueprintsGraphNode::CreateIcon() const
```

AST · строки 367–373

```
369 Возвращает SNew(SImage) .Image(Glyph.GetOptionalIcon()) .ColorAndOpacity(GlyphColor) .ToolTipText( GetCategory() )
```

<a id="sym-739531"></a>

## FRigVMFindInBlueprintsGraphNode::ParseSearchInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 375 · function

```
void FRigVMFindInBlueprintsGraphNode::ParseSearchInfo(FText InKey,FText InValue)
```

AST · строки 375–407

```
377 Если (InKey.CompareTo(FRigVMFindInBlueprintSearchTags::FiB_NodeGuid) == 0)
379   Объявляет — FString NodeGUIDAsString = InValue.ToString();
380   Вызывает FGuid::Parse(NodeGUIDAsString, NodeGuid)
383 Если (InKey.CompareTo(FRigVMFindInBlueprintSearchTags::FiB_ClassName) == 0)
385   Записывает в ClassName значение InValue.ToString()
387 Иначе
387   Если (InKey.CompareTo(FRigVMFindInBlueprintSearchTags::FiB_Name) == 0)
389     Записывает в DisplayText значение InValue
391   Иначе
391     Если (InKey.CompareTo(FRigVMFindInBlueprintSearchTags::FiB_Comment) == 0)
393       Записывает в CommentText значение InValue.ToString()
395     Иначе
395       Если (InKey.CompareTo(FRigVMFindInBlueprintSearchTags::FiB_Glyph) == 0)
397         Записывает в Glyph значение FSlateIcon(Glyph.GetStyleSetName(), *InValue.ToString())
399       Иначе
399         Если (InKey.CompareTo(FRigVMFindInBlueprintSearchTags::FiB_GlyphStyleSet) == 0)
401           Записывает в Glyph значение FSlateIcon(*InValue.ToString(), Glyph.GetStyleName())
403         Иначе
403           Если (InKey.CompareTo(FRigVMFindInBlueprintSearchTags::FiB_GlyphColor) == 0)
405             Вызывает GlyphColor.InitFromString(InValue.ToString())
```

<a id="sym-739532"></a>

## FRigVMFindInBlueprintsGraphNode::GetCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 409 · function

```
FText FRigVMFindInBlueprintsGraphNode::GetCategory() const
```

AST · строки 409–433

```
411 Если (Class == UK2Node_CallFunction::StaticClass())
413   Возвращает LOCTEXT("CallFuctionCat", "Function Call")
415 Иначе
415   Если (Class == UK2Node_MacroInstance::StaticClass())
417     Возвращает LOCTEXT("MacroCategory", "Macro")
419   Иначе
419     Если (Class == UK2Node_Event::StaticClass())
421       Возвращает LOCTEXT("EventCat", "Event")
423     Иначе
423       Если (Class == UK2Node_VariableGet::StaticClass())
425         Возвращает LOCTEXT("VariableGetCategory", "Variable Get")
427       Иначе
427         Если (Class == UK2Node_VariableSet::StaticClass())
429           Возвращает LOCTEXT("VariableSetCategory", "Variable Set")
432 Возвращает LOCTEXT("NodeCategory", "Node")
```

<a id="sym-739533"></a>

## FRigVMFindInBlueprintsGraphNode::FinalizeSearchData

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 435 · function

```
void FRigVMFindInBlueprintsGraphNode::FinalizeSearchData()
```

AST · строки 435–454

```
437 Если (!ClassName.IsEmpty())
440   Объявляет — TArray<UClass*> NodeClasses;
441   Вызывает GetDerivedClasses(UEdGraphNode::StaticClass(), NodeClasses, /*bRecursive=*/true)
443   Перебор — for (UClass* FoundClass : NodeClasses)
445     Если (FoundClass->GetName() == ClassName)
447       Записывает в Class значение FoundClass
448       Выходит из ближайшего цикла или switch — break;
452   Вызывает ClassName.Empty()
```

<a id="sym-739534"></a>

## FRigVMFindInBlueprintsGraphNode::GetObject

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 456 · function

```
UObject * FRigVMFindInBlueprintsGraphNode::GetObject(UBlueprint * InBlueprint) const
```

Возвращает результат FBlueprintEditorUtils::GetNodeByGUID с аргументами InBlueprint, NodeGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 456–459

```
458 Возвращает FBlueprintEditorUtils::GetNodeByGUID(InBlueprint, NodeGuid)
```

<a id="sym-739535"></a>

## FRigVMFindInBlueprintsPin::FRigVMFindInBlueprintsPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 464 · function

```
FRigVMFindInBlueprintsPin::FRigVMFindInBlueprintsPin(FString InSchemaName)
```

AST · строки 464–468

```
465 Инициализирует — : SchemaName(InSchemaName) , IconColor(FSlateColor::UseForeground())
467 Пустое тело функции.
```

<a id="sym-739536"></a>

## FRigVMFindInBlueprintsPin::CreateIcon

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 470 · function

```
TSharedRef<SWidget> FRigVMFindInBlueprintsPin::CreateIcon() const
```

AST · строки 470–491

```
472 Объявляет — const FSlateBrush* Brush = nullptr;
474 Если ( PinType.IsArray() )
476   Записывает в Brush значение FAppStyle::Get().GetBrush( TEXT("GraphEditor.ArrayPinIcon") )
478 Иначе
478   Если ( PinType.bIsReference )
480     Записывает в Brush значение FAppStyle::Get().GetBrush( TEXT("GraphEditor.RefPinIcon") )
482   Иначе
484     Записывает в Brush значение FAppStyle::Get().GetBrush( TEXT("GraphEditor.PinIcon") )
487 Возвращает SNew(SImage) .Image(Brush) .ColorAndOpacity(IconColor) .ToolTipText(FText::FromString(RigVMFindInBlueprintsHelpers::GetPinTypeAsString(PinType)))
```

<a id="sym-739537"></a>

## FRigVMFindInBlueprintsPin::ParseSearchInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 493 · function

```
void FRigVMFindInBlueprintsPin::ParseSearchInfo(FText InKey,FText InValue)
```

AST · строки 493–503

```
495 Если (InKey.CompareTo(FRigVMFindInBlueprintSearchTags::FiB_Name) == 0)
497   Записывает в DisplayText значение InValue
499 Иначе
501   Вызывает RigVMFindInBlueprintsHelpers::ParsePinType(InKey, InValue, PinType)
```

<a id="sym-739538"></a>

## FRigVMFindInBlueprintsPin::GetCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 505 · function

```
FText FRigVMFindInBlueprintsPin::GetCategory() const
```

Возвращает результат LOCTEXT с аргументами "PinCategory", "Pin". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 505–508

```
507 Возвращает LOCTEXT("PinCategory", "Pin")
```

<a id="sym-739539"></a>

## FRigVMFindInBlueprintsPin::FinalizeSearchData

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 510 · function

```
void FRigVMFindInBlueprintsPin::FinalizeSearchData()
```

AST · строки 510–547

```
512 Если (!PinType.PinSubCategory.IsNone())
515   Если (FPackageName::IsShortPackageName(PinType.PinSubCategory))
519   Иначе
521     Записывает в PinType.PinSubCategoryObject значение FindObject<UObject>(UObject::StaticClass(), *PinType.PinSubCategory.ToString())
522     Если (PinType.PinSubCategoryObject.IsValid())
524       Записывает в PinType.PinSubCategory значение NAME_None
529 Если (!SchemaName.IsEmpty())
532   Объявляет — TArray<UClass*> SchemaClasses;
533   Вызывает GetDerivedClasses(UEdGraphSchema::StaticClass(), SchemaClasses, /*bRecursive=*/true)
535   Перебор — for (UClass* FoundClass : SchemaClasses)
537     Если (FoundClass->GetName() == SchemaName)
539       Объявляет — UEdGraphSchema* Schema = FoundClass->GetDefaultObject<UEdGraphSchema>();
540       Записывает в IconColor значение Schema->GetPinTypeColor(PinType)
541       Выходит из ближайшего цикла или switch — break;
545   Вызывает SchemaName.Empty()
```

<a id="sym-739540"></a>

## FRigVMFindInBlueprintsProperty::FRigVMFindInBlueprintsProperty

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 552 · function

```
FRigVMFindInBlueprintsProperty::FRigVMFindInBlueprintsProperty()
```

AST · строки 552–555

```
553 Инициализирует — : bIsSCSComponent(false)
554 Пустое тело функции.
```

<a id="sym-739541"></a>

## FRigVMFindInBlueprintsProperty::OnClick

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 557 · function

```
FReply FRigVMFindInBlueprintsProperty::OnClick()
```

AST · строки 557–599

```
559 Если (bIsSCSComponent)
561   Объявляет — UBlueprint* Blueprint = GetParentBlueprint();
562   Если (Blueprint)
564     Объявляет — TSharedPtr<IBlueprintEditor> BlueprintEditor = FKismetEditorUtilities::GetIBlueprintEditorForObject(Blueprint, true);
566     Если (BlueprintEditor.IsValid())
569       Вызывает BlueprintEditor->FocusWindow()
573       Объявляет — const TArray<USCS_Node*>& Nodes = Blueprint->SimpleConstructionScript->GetAllNodes();
574       Перебор — for (USCS_Node* Node : Nodes)
576         Если (Node->GetVariableName().ToString() == DisplayText.ToString())
578           Объявляет — UBlueprintGeneratedClass* GeneratedClass = Cast<UBlueprintGeneratedClass>(Blueprint->GeneratedClass);
579           Если (GeneratedClass)
581             Объявляет — UActorComponent* Component = Node->GetActualComponentTemplate(GeneratedClass);
582             Если (Component)
584               Вызывает BlueprintEditor->FindAndSelectSubobjectEditorTreeNode(Component, false)
587           Выходит из ближайшего цикла или switch — break;
593 Иначе
595   Возвращает FRigVMFindInBlueprintsResult::OnClick()
598 Возвращает FReply::Handled()
```

<a id="sym-739542"></a>

## FRigVMFindInBlueprintsProperty::CreateIcon

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 601 · function

```
TSharedRef<SWidget> FRigVMFindInBlueprintsProperty::CreateIcon() const
```

AST · строки 601–611

```
603 Объявляет — FLinearColor IconColor = FStyleColors::Foreground.GetSpecifiedColor();
604 Объявляет — const FSlateBrush* Brush = UK2Node_Variable::GetVarIconFromPinType(PinType, IconColor).GetOptionalIcon();
605 Записывает в IconColor значение UEdGraphSchema_K2::StaticClass()->GetDefaultObject<UEdGraphSchema_K2>()->GetPinTypeColor(PinType)
607 Возвращает SNew(SImage) .Image(Brush) .ColorAndOpacity(FStyleColors::Foreground) .ToolTipText( FText::FromString(RigVMFindInBlueprintsHelpers::GetPinTypeAsString(PinType)) )
```

<a id="sym-739543"></a>

## FRigVMFindInBlueprintsProperty::ParseSearchInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 613 · function

```
void FRigVMFindInBlueprintsProperty::ParseSearchInfo(FText InKey,FText InValue)
```

AST · строки 613–627

```
615 Если (InKey.CompareTo(FRigVMFindInBlueprintSearchTags::FiB_Name) == 0)
617   Записывает в DisplayText значение InValue
619 Иначе
619   Если (InKey.CompareTo(FRigVMFindInBlueprintSearchTags::FiB_IsSCSComponent) == 0)
621     Записывает в bIsSCSComponent значение true
623   Иначе
625     Вызывает RigVMFindInBlueprintsHelpers::ParsePinType(InKey, InValue, PinType)
```

<a id="sym-739544"></a>

## FRigVMFindInBlueprintsProperty::GetCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 629 · function

```
FText FRigVMFindInBlueprintsProperty::GetCategory() const
```

AST · строки 629–636

```
631 Если (bIsSCSComponent)
633   Возвращает LOCTEXT("Component", "Component")
635 Возвращает LOCTEXT("Variable", "Variable")
```

<a id="sym-739545"></a>

## FRigVMFindInBlueprintsProperty::FinalizeSearchData

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 638 · function

```
void FRigVMFindInBlueprintsProperty::FinalizeSearchData()
```

AST · строки 638–656

```
640 Если (!PinType.PinSubCategory.IsNone())
643   Если (FPackageName::IsShortPackageName(PinType.PinSubCategory))
647   Иначе
649     Записывает в PinType.PinSubCategoryObject значение FindObject<UObject>(UObject::StaticClass(), *PinType.PinSubCategory.ToString())
650     Если (PinType.PinSubCategoryObject.IsValid())
652       Записывает в PinType.PinSubCategory значение NAME_None
```

<a id="sym-739546"></a>

## FRigVMFindInBlueprintsGraph::FRigVMFindInBlueprintsGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 661 · function

```
FRigVMFindInBlueprintsGraph::FRigVMFindInBlueprintsGraph(EGraphType InGraphType)
```

AST · строки 661–664

```
662 Инициализирует — : GraphType(InGraphType)
663 Пустое тело функции.
```

<a id="sym-739547"></a>

## FRigVMFindInBlueprintsGraph::OnClick

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 666 · function

```
FReply FRigVMFindInBlueprintsGraph::OnClick()
```

AST · строки 666–691

```
668 Объявляет — UBlueprint* Blueprint = GetParentBlueprint();
669 Если (Blueprint)
671   Объявляет — TArray<UEdGraph*> BlueprintGraphs;
672   Вызывает Blueprint->GetAllGraphs(BlueprintGraphs)
674   Перебор — for( auto Graph : BlueprintGraphs)
676     Объявляет — FGraphDisplayInfo DisplayInfo;
677     Вызывает Graph->GetSchema()->GetGraphDisplayInformation(*Graph, DisplayInfo)
679     Если (DisplayInfo.PlainName.EqualTo(DisplayText))
681       Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(Graph)
682       Выходит из ближайшего цикла или switch — break;
686 Иначе
688   Возвращает FRigVMFindInBlueprintsResult::OnClick()
690 Возвращает FReply::Handled()
```

<a id="sym-739548"></a>

## FRigVMFindInBlueprintsGraph::CreateIcon

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 693 · function

```
TSharedRef<SWidget> FRigVMFindInBlueprintsGraph::CreateIcon() const
```

AST · строки 693–708

```
695 Объявляет — const FSlateBrush* Brush = NULL;
696 Если (GraphType == GT_Function)
698   Записывает в Brush значение FAppStyle::GetBrush(TEXT("GraphEditor.Function_16x"))
700 Иначе
700   Если (GraphType == GT_Macro)
702     Записывает в Brush значение FAppStyle::GetBrush(TEXT("GraphEditor.Macro_16x"))
705 Возвращает SNew(SImage) .Image(Brush) .ToolTipText( GetCategory() )
```

<a id="sym-739549"></a>

## FRigVMFindInBlueprintsGraph::ParseSearchInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 710 · function

```
void FRigVMFindInBlueprintsGraph::ParseSearchInfo(FText InKey,FText InValue)
```

AST · строки 710–716

```
712 Если (InKey.CompareTo(FRigVMFindInBlueprintSearchTags::FiB_Name) == 0)
714   Записывает в DisplayText значение InValue
```

<a id="sym-739550"></a>

## FRigVMFindInBlueprintsGraph::GetCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 718 · function

```
FText FRigVMFindInBlueprintsGraph::GetCategory() const
```

AST · строки 718–729

```
720 Если (GraphType == GT_Function)
722   Возвращает LOCTEXT("FunctionGraphCategory", "Function")
724 Иначе
724   Если (GraphType == GT_Macro)
726     Возвращает LOCTEXT("MacroGraphCategory", "Macro")
728 Возвращает LOCTEXT("GraphCategory", "Graph")
```

<a id="sym-739551"></a>

## SRigVMFindInBlueprints::Construct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 734 · function

```
void SRigVMFindInBlueprints::Construct(const FArguments & InArgs,TSharedPtr<FRigVMEditorBase> InEditor)
```

AST · строки 734–869

```
736 Записывает в OutOfDateWithLastSearchBPCount значение 0
737 Записывает в LastSearchedFiBVersion значение ERigVMFiBVersion::RIGVM_FIB_VER_LATEST
738 Записывает в EditorPtr значение InEditor
740 Записывает в HostTab значение InArgs._ContainingTab
741 Записывает в bIsLocked значение false
743 Записывает в bHideProgressBars значение false
744 Записывает в bShowCacheBarCloseButton значение false
745 Записывает в bShowCacheBarCancelButton значение false
746 Записывает в bShowCacheBarUnresponsiveEditorWarningText значение false
747 Записывает в bKeepCacheBarProgressVisible значение false
749 Если (HostTab.IsValid())
751   Вызывает HostTab.Pin()->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateSP(this, &SRigVMFindInBlueprints::OnHostTabClosed))
754 Если (InArgs._bIsSearchWindow)
756   Вызывает RegisterCommands()
759 Записывает в bIsInFindWithinBlueprintMode значение EditorPtr.IsValid()
761 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) [ SAssignNew(MainVerticalBox, SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(8.f, 5.f, 8.f, 5.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1) [ SAssignNew(SearchTextField, SSearchBox) .HintText(LOCTEXT("BlueprintSearchHint", "Enter function or event name to find references...")) .OnTextChanged(this, &SRigVMFindInBlueprints::OnSearchTextChanged) .OnTextCommitted(this, &SRigVMFindInBlueprints::OnSearchTextCommitted) .Visibility(InArgs._bHideSearchBar? EVisibility::Collapsed : EVisibility::Visible) .DelayChangeNotificationsWhileTyping(false) ] +SHorizontalBox::Slot() .Padding(4.f, 0.f, 2.f, 0.f) .AutoWidth() [ SNew(SButton) .OnClicked(this, &SRigVMFindInBlueprints::OnOpenGlobalFindResults) .Visibility(!InArgs._bHideFindGlobalButton && EditorPtr.IsValid() ? EVisibility::Visible : EVisibility::Collapsed) .ToolTipText(LOCTEXT("OpenInGlobalFindResultsButtonTooltip", "Find in all Blueprints")) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "FindResults.RigVMFindInBlueprints") .Text(FText::FromString(FString(TEXT("\xf1e5"))) /*fa-binoculars*/) ] ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .VAlign(EVerticalAlignment::VAlign_Center) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(4.f) .OnClicked(this, &SRigVMFindInBlueprints::OnLockButtonClicked) .Visibility(!InArgs._bHideSearchBar && !EditorPtr.IsValid() ? EVisibility::Visible : EVisibility::Collapsed) [ SNew(SImage) .Image(this, &SRigVMFindInBlueprints::OnGetLockButtonImage) ] ] ] +SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .Padding(FMargin(8.f, 8.f, 4.f, 0.f)) [ SAssignNew(TreeView, SRigVMTreeViewType) .TreeItemsSource( &ItemsFound ) .OnGenerateRow( this, &SRigVMFindInBlueprints::OnGenerateRow ) .OnGetChildren( this, &SRigVMFindInBlueprints::OnGetChildren ) .OnMouseButtonDoubleClick(this,&SRigVMFindInBlueprints::OnTreeSelectionDoubleClicked) .SelectionMode( ESelectionMode::Multi ) .OnContextMenuOpening(this, &SRigVMFindInBlueprints::OnContextMenuOpening) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding( FMargin( 16.f, 8.f ) ) [ SNew(SHorizontalBox) // Text +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font( FAppStyle::Get().GetFontStyle("Text.Large") ) .Text( LOCTEXT("SearchResults", "Searching...") ) .Visibility(this, &SRigVMFindInBlueprints::GetSearchBarWidgetVisiblity, ERigVMFiBSearchBarWidget::StatusText) ] // Throbber +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(12.f, 8.f, 16.f, 8.f)) .VAlign(VAlign_Center) [ SNew(SThrobber) .Visibility(this, &SRigVMFindInBlueprints::GetSearchBarWidgetVisiblity, ERigVMFiBSearchBarWidget::Throbber) ] // Progress bar +SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(FMargin(12.f, 8.f, 16.f, 8.f)) .VAlign(VAlign_Center) [ SNew(SProgressBar) .Visibility(this, &SRigVMFindInBlueprints::GetSearchBarWidgetVisiblity, ERigVMFiBSearchBarWidget::ProgressBar) .Percent(this, &SRigVMFindInBlueprints::GetPercentCompleteSearch) ] ] ] ]
```

<a id="sym-739552"></a>

## SRigVMFindInBlueprints::ConditionallyAddCacheBar

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 871 · function

```
void SRigVMFindInBlueprints::ConditionallyAddCacheBar()
```

AST · строки 871–1074

```
874 Если (GetCacheBarVisibility() == EVisibility::Visible)
877   Если (MainVerticalBox.IsValid() && !CacheBarSlot.IsValid())
880     Объявляет — FString PathList;
881     Объявляет — TSet<FSoftObjectPath> FailedToCacheList = FRigVMFindInBlueprintSearchManager::Get().GetFailedToCachePathList();
882     Перебор — for (const FSoftObjectPath& Path : FailedToCacheList)
884       Обновляет PathList операцией += с Path.ToString() + TEXT("\n")
888     Объявляет — auto OnDisplayCacheFailLambda = [](TWeakPtr<SWidget> InParentWidget, FString InPathList)->FReply { if (InParentWidget.IsValid()) { TSharedRef<SWidget> DisplayWidget = SNew(SBox) .MaxDesiredHeight(512.0f) .MaxDesiredWidth(512.0f) .Content() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SScrollBox) +SScrollBox::Slot() [ SNew(SMultiLineEditableText) .AutoWrapText(true) .IsReadOnly(true) .Text(FText::FromString(InPathList)) ] ] ]; FSlateApplication::Get().PushMenu( InParentWidget.Pin().ToSharedRef(), FWidgetPath(), DisplayWidget, FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::TypeInPopup) ); } return FReply::Handled(); };
923     Объявляет — float VPadding = 8.f;
924     Объявляет — float HPadding = 12.f;
926     Операция — MainVerticalBox.Pin()->AddSlot() .AutoHeight() [ SAssignNew(CacheBarSlot, SBorder) .Visibility( this, &SRigVMFindInBlueprints::GetCacheBarVisibility ) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding( FMargin( 16.f, 8.f ) ) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SWarningOrErrorBox) .Message(this, &SRigVMFindInBlueprints::GetCacheBarStatusText) .Visibility(this, &SRigVMFindInBlueprints::GetCacheBarWidgetVisibility, ERigVMFiBCacheBarWidget::CacheAllUnindexedButton) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("DismissIndexAllWarning", "Dismiss")) .Visibility( this, &SRigVMFindInBlueprints::GetCacheBarWidgetVisibility, ERigVMFiBCacheBarWidget::CloseButton ) .OnClicked( this, &SRigVMFindInBlueprints::OnRemoveCacheBar ) ] // View of failed Blueprint paths +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("ShowFailedPackages", "Show Failed Packages")) .OnClicked(FOnClicked::CreateLambda(OnDisplayCacheFailLambda, TWeakPtr<SWidget>(SharedThis(this)), PathList)) .Visibility(this, &SRigVMFindInBlueprints::GetCacheBarWidgetVisibility, ERigVMFiBCacheBarWidget::ShowCacheFailuresButton) .ToolTip(IDocumentation::Get()->CreateToolTip( LOCTEXT("FailedCache_Tooltip", "Displays a list of packages that failed to save."), NULL, TEXT("Shared/Editors/BlueprintEditor"), TEXT("RigVMFindInBlueprint_FailedCache") )) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(HPadding, 0.f, 0.f, 0.f) .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("IndexAllBlueprints", "Index All")) .IsEnabled( this, &SRigVMFindInBlueprints::CanCacheAllUnindexedBlueprints ) .OnClicked( this, &SRigVMFindInBlueprints::OnCacheAllUnindexedBlueprints ) .ToolTip(IDocumentation::Get()->CreateToolTip( LOCTEXT("IndexAlLBlueprints_Tooltip", "Loads all Blueprints with an out-of-date index (search metadata) and resaves them with an up-to-date index. This can be a very slow process and the editor may become unresponsive. This action can be disabled via Blueprint Editor settings."), NULL, TEXT("Shared/Editors/BlueprintEditor"), TEXT("RigVMFindInBlueprint_IndexAll")) ) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(HPadding, 0.f, 0.f, 0.f) .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("IndexExportList", "Export Asset List")) .OnClicked(this, &SRigVMFindInBlueprints::OnExportUnindexedAssetList) .ToolTip(IDocumentation::Get()->CreateToolTip( LOCTEXT("IndexExportList_Tooltip", "Exports a list of all Blueprints that have an out-of-date index (search metadata)."), NULL, TEXT("Shared/Editors/BlueprintEditor"), TEXT("RigVMFindInBlueprint_IndexExportList_Tooltip")) ) ] ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.f, VPadding, 0.f, 0.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Visibility(this, &SRigVMFindInBlueprints::GetCacheBarWidgetVisibility, ERigVMFiBCacheBarWidget::ShowCacheStatusText) .Text(this, &SRigVMFindInBlueprints::GetCacheBarStatusText) ] // Cache progress bar +SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(HPadding, 0.f, 0.f, 0.f) .VAlign(VAlign_Center) [ SNew(SProgressBar) .Percent( this, &SRigVMFindInBlueprints::GetPercentCompleteCache ) .Visibility( this, &SRigVMFindInBlueprints::GetCacheBarWidgetVisibility, ERigVMFiBCacheBarWidget::ProgressBar ) ] // Cancel button +SHorizontalBox::Slot() .AutoWidth() .Padding(HPadding, 0.f, 0.f, 0.f) .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("CancelCacheAll", "Cancel")) .OnClicked( this, &SRigVMFindInBlueprints::OnCancelCacheAll ) .Visibility( this, &SRigVMFindInBlueprints::GetCacheBarWidgetVisibility, ERigVMFiBCacheBarWidget::CancelButton ) .ToolTipText( LOCTEXT("CancelCacheAll_Tooltip", "Stops the caching process from where ever it is, can be started back up where it left off when needed.") ) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.f, VPadding, 0.f, 0.f) [ SNew(STextBlock) .Text(this, &SRigVMFindInBlueprints::GetCacheBarCurrentAssetName) .Visibility( this, &SRigVMFindInBlueprints::GetCacheBarWidgetVisibility, ERigVMFiBCacheBarWidget::CurrentAssetNameText ) .ColorAndOpacity( FCoreStyle::Get().GetColor("ErrorReporting.ForegroundColor") ) ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.f, VPadding, 0.f, 0.f) [ SNew(STextBlock) .Text(LOCTEXT("FiBUnresponsiveEditorWarning", "NOTE: The editor may become unresponsive while these assets are loaded for indexing. This may take some time!")) .TextStyle(&FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>( "SmallText" )) .Visibility(this, &SRigVMFindInBlueprints::GetCacheBarWidgetVisibility, ERigVMFiBCacheBarWidget::UnresponsiveEditorWarningText) ] ] ]
1069 Иначе
1072   Вызывает OnRemoveCacheBar()
```

<a id="sym-739553"></a>

## SRigVMFindInBlueprints::ConditionallyAddCacheBar::__anon96c2038a0102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 889 · function

```
FReply SRigVMFindInBlueprints::ConditionallyAddCacheBar::__anon96c2038a0102(TWeakPtr<SWidget> InParentWidget, FString InPathList)
```

Лямбда AST · строки 889–921

```
888 Захват лямбды — []
890 Если (InParentWidget.IsValid())
892   Объявляет — TSharedRef<SWidget> DisplayWidget = SNew(SBox) .MaxDesiredHeight(512.0f) .MaxDesiredWidth(512.0f) .Content() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SScrollBox) +SScrollBox::Slot() [ SNew(SMultiLineEditableText) .AutoWrapText(true) .IsReadOnly(true) .Text(FText::FromString(InPathList)) ] ] ];
912   Вызывает FSlateApplication::Get().PushMenu( InParentWidget.Pin().ToSharedRef(), FWidgetPath(), DisplayWidget, FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::TypeInPopup) )
920 Возвращает FReply::Handled()
```

<a id="sym-739554"></a>

## SRigVMFindInBlueprints::OnRemoveCacheBar

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1076 · function

```
FReply SRigVMFindInBlueprints::OnRemoveCacheBar()
```

AST · строки 1076–1084

```
1078 Если (MainVerticalBox.IsValid() && CacheBarSlot.IsValid())
1080   Вызывает MainVerticalBox.Pin()->RemoveSlot(CacheBarSlot.Pin().ToSharedRef())
1083 Возвращает FReply::Handled()
```

<a id="sym-739555"></a>

## SRigVMFindInBlueprints::~SRigVMFindInBlueprints

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1086 · function

```
SRigVMFindInBlueprints::~SRigVMFindInBlueprints()
```

AST · строки 1086–1099

```
1088 Если (StreamSearch.IsValid())
1090   Вызывает StreamSearch->Stop()
1091   Вызывает StreamSearch->EnsureCompletion()
1095 Если (FRigVMFindInBlueprintSearchManager::Get().IsUnindexedCacheInProgress())
1097   Вызывает FRigVMFindInBlueprintSearchManager::Get().CancelCacheAll(this)
```

<a id="sym-739556"></a>

## SRigVMFindInBlueprints::UpdateSearchResults

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1101 · function

```
EActiveTimerReturnType SRigVMFindInBlueprints::UpdateSearchResults(double InCurrentTime,float InDeltaTime)
```

AST · строки 1101–1151

```
1103 Если ( StreamSearch.IsValid() )
1105   Объявляет — bool bShouldShutdownThread = false;
1106   Записывает в bShouldShutdownThread значение StreamSearch->IsComplete()
1108   Объявляет — TArray<FRigVMSearchResult> BackgroundItemsFound;
1110   Вызывает StreamSearch->GetFilteredItems( BackgroundItemsFound )
1111   Если ( BackgroundItemsFound.Num() )
1113     Перебор — for ( auto& Item : BackgroundItemsFound )
1115       Вызывает RigVMFindInBlueprintsHelpers::ExpandAllChildren(Item, TreeView)
1116       Вызывает ItemsFound.Add( Item )
1118     Вызывает TreeView->RequestTreeRefresh()
1122   Если ( bShouldShutdownThread )
1124     Если ( ItemsFound.Num() == 0 )
1127       Вызывает ItemsFound.Add( FRigVMSearchResult( new FRigVMFindInBlueprintsNoResult( LOCTEXT( "BlueprintSearchNoResults", "No Results found" ) ) ) )
1128       Вызывает TreeView->RequestTreeRefresh()
1132     Вызывает ConditionallyAddCacheBar()
1134     Вызывает StreamSearch->EnsureCompletion()
1136     Объявляет — TArray<FRigVMImaginaryFiBDataSharedPtr> ImaginaryResults;
1137     Если (OnSearchComplete.IsBound())
1140       Вызывает StreamSearch->GetFilteredImaginaryResults(ImaginaryResults)
1142     Записывает в OutOfDateWithLastSearchBPCount значение StreamSearch->GetOutOfDateCount()
1144     Вызывает StreamSearch.Reset()
1146     Вызывает OnSearchComplete.ExecuteIfBound(ImaginaryResults)
1150 Возвращает StreamSearch.IsValid() ? EActiveTimerReturnType::Continue : EActiveTimerReturnType::Stop
```

<a id="sym-739557"></a>

## SRigVMFindInBlueprints::RegisterCommands

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1153 · function

```
void SRigVMFindInBlueprints::RegisterCommands()
```

AST с фрагментами · строки 1153–1167

```
1155 Фрагмент с неоднозначным синтаксисом — CommandList = #if WITH_EDITOR EditorPtr.IsValid() ? EditorPtr.Pin()->GetToolkitCommands() : MakeShareable(new FUICommandList()); #else MakeShareable(new FUICommandList() #endif CommandList->MapAction( FGenericCommands::Get().Copy, FExecuteAction::CreateSP(this, &SRigVMFindInBlueprints::OnCopyAction) ); CommandList->MapAction( FGenericCommands::Get().SelectAll, FExecuteAction::CreateSP(this, &SRigVMFindInBlueprints::OnSelectAllAction) );
```

<a id="sym-739558"></a>

## SRigVMFindInBlueprints::FocusForUse

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1169 · function

```
void SRigVMFindInBlueprints::FocusForUse(bool bSetFindWithinBlueprint,FString NewSearchTerms,bool bSelectFirstResult)
```

AST · строки 1169–1201

```
1172 Объявляет — FWidgetPath FilterTextBoxWidgetPath;
1173 Вызывает FSlateApplication::Get().GeneratePathToWidgetUnchecked( SearchTextField.ToSharedRef(), FilterTextBoxWidgetPath )
1176 Вызывает FSlateApplication::Get().SetKeyboardFocus( FilterTextBoxWidgetPath, EFocusCause::SetDirectly )
1179 Записывает в bIsInFindWithinBlueprintMode значение bSetFindWithinBlueprint
1181 Если (!NewSearchTerms.IsEmpty())
1183   Вызывает SearchTextField->SetText(FText::FromString(NewSearchTerms))
1184   Вызывает MakeSearchQuery(SearchValue, bIsInFindWithinBlueprintMode)
1187   Если (bSelectFirstResult && ItemsFound.Num())
1189     Объявляет — auto ItemToFocusOn = ItemsFound[0];
1193     Цикл с условием — while(ItemToFocusOn->Children.Num())
1195       Записывает в ItemToFocusOn значение ItemToFocusOn->Children[0]
1197     Вызывает TreeView->SetSelection(ItemToFocusOn)
1198     Вызывает ItemToFocusOn->OnClick()
```

<a id="sym-739559"></a>

## SRigVMFindInBlueprints::MakeSearchQuery

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1203 · function

```
void SRigVMFindInBlueprints::MakeSearchQuery(FString InSearchString,bool bInIsFindWithinBlueprint,const FRigVMStreamSearchOptions & InSearchOptions,FRigVMOnSearchComplete InOnSearchComplete)
```

AST · строки 1203–1323

```
1205 Вызывает SearchTextField->SetText(FText::FromString(InSearchString))
1206 Записывает в LastSearchedFiBVersion значение InSearchOptions.MinimiumVersionRequirement
1208 Если (ItemsFound.Num())
1211   Вызывает TreeView->RequestScrollIntoView(ItemsFound[0])
1214 Вызывает ItemsFound.Empty()
1216 Если (InSearchString.Len() > 0)
1219   Если (!IsCacheInProgress())
1221     Вызывает OnRemoveCacheBar()
1224   Вызывает TreeView->RequestTreeRefresh()
1225   Записывает в HighlightText значение FText::FromString( InSearchString )
1227   Если (bInIsFindWithinBlueprint && ensureMsgf(EditorPtr.IsValid(), TEXT("A local search was requested, but this widget does not support it.")))
1230     Объявляет — const double StartTime = FPlatformTime::Seconds();
1232     Если (StreamSearch.IsValid() && !StreamSearch->IsComplete())
1234       Вызывает StreamSearch->Stop()
1235       Вызывает StreamSearch->EnsureCompletion()
1236       Записывает в OutOfDateWithLastSearchBPCount значение StreamSearch->GetOutOfDateCount()
1237       Вызывает StreamSearch.Reset()
1240     Объявляет — UBlueprint* Blueprint = nullptr;
1241     Ветка препроцессора — #if WITH_EDITOR
1242       Если (TSharedPtr<FRigVMEditorBase> StrongEditor = EditorPtr.Pin())
1244         Записывает в Blueprint значение Cast<UBlueprint>(EditorPtr.Pin()->GetRigVMAssetInterface().GetObject())
1248     Если (!Blueprint)
1250       Завершает вызов без значения
1253     Объявляет — FString ParentClass;
1254     Если (FProperty* ParentClassProp = Blueprint->GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UBlueprint, ParentClass)))
1256       Вызывает ParentClassProp->ExportTextItem_Direct(ParentClass, ParentClassProp->ContainerPtrToValuePtr<uint8>(Blueprint), nullptr, Blueprint, 0)
1259     Объявляет — TArray<FString> Interfaces;
1261     Перебор — for (FBPInterfaceDescription& InterfaceDesc : Blueprint->ImplementedInterfaces)
1263       Вызывает Interfaces.Add(InterfaceDesc.Interface->GetPathName())
1266     Объявляет — const bool bRebuildSearchData = true;
1267     Объявляет — FRigVMSearchData SearchData = FRigVMFindInBlueprintSearchManager::Get().QuerySingleBlueprint(Blueprint, bRebuildSearchData);
1268     Объявляет — const bool bHasValidSearchData = SearchData.IsValid() && !SearchData.Value.IsEmpty();
1270     Если (bHasValidSearchData)
1272       Объявляет — FRigVMImaginaryFiBDataSharedPtr ImaginaryBlueprint(new FRigVMImaginaryBlueprint(Blueprint->GetName(), Blueprint->GetPathName(), ParentClass, Interfaces, SearchData.Value, SearchData.VersionInfo));
1273       Объявляет — TSharedPtr< FRigVMFiBSearchInstance > SearchInstance(new FRigVMFiBSearchInstance);
1274       Объявляет — FRigVMSearchResult SearchResult = RootSearchResult = SearchInstance->StartSearchQuery(SearchValue, ImaginaryBlueprint);
1276       Если (SearchResult.IsValid())
1278         Записывает в ItemsFound значение SearchResult->Children
1282       Если (InOnSearchComplete.IsBound())
1284         Объявляет — TArray<FRigVMImaginaryFiBDataSharedPtr> FilteredImaginaryResults;
1285         Вызывает SearchInstance->CreateFilteredResultsListFromTree(InSearchOptions.ImaginaryDataFilter, FilteredImaginaryResults)
1286         Вызывает InOnSearchComplete.Execute(FilteredImaginaryResults)
1290     Если (ItemsFound.Num() == 0)
1292       Объявляет — FText NoResultsText;
1293       Если (bHasValidSearchData)
1295         Записывает в NoResultsText значение LOCTEXT("BlueprintSearchNoResults", "No Results found")
1297       Иначе
1299         Записывает в NoResultsText значение LOCTEXT("BlueprintSearchNotIndexed", "This Blueprint is not indexed for searching")
1303       Вызывает ItemsFound.Add(FRigVMSearchResult(new FRigVMFindInBlueprintsNoResult(NoResultsText)))
1304       Записывает в HighlightText значение FText::GetEmpty()
1306     Иначе
1308       Перебор — for(auto Item : ItemsFound)
1310         Вызывает RigVMFindInBlueprintsHelpers::ExpandAllChildren(Item, TreeView)
1314     Вызывает TreeView->RequestTreeRefresh()
1316     Вызывает UE_LOGF(LogRigVMFindInBlueprint, Log, "Search completed in %0.2f seconds.", FPlatformTime::Seconds() - StartTime)
1318   Иначе
1320     Вызывает LaunchStreamThread(InSearchString, InSearchOptions, InOnSearchComplete)
```

<a id="sym-739560"></a>

## SRigVMFindInBlueprints::OnSearchTextChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1325 · function

```
void SRigVMFindInBlueprints::OnSearchTextChanged(const FText & Text)
```

AST · строки 1325–1328

```
1327 Записывает в SearchValue значение Text.ToString()
```

<a id="sym-739561"></a>

## SRigVMFindInBlueprints::OnSearchTextCommitted

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1330 · function

```
void SRigVMFindInBlueprints::OnSearchTextCommitted(const FText & Text,ETextCommit::Type CommitType)
```

AST · строки 1330–1336

```
1332 Если (CommitType == ETextCommit::OnEnter)
1334   Вызывает MakeSearchQuery(SearchValue, bIsInFindWithinBlueprintMode)
```

<a id="sym-739562"></a>

## SRigVMFindInBlueprints::LaunchStreamThread

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1338 · function

```
void SRigVMFindInBlueprints::LaunchStreamThread(const FString & InSearchValue,const FRigVMStreamSearchOptions & InSearchOptions,FRigVMOnSearchComplete InOnSearchComplete)
```

AST · строки 1338–1353

```
1340 Если (StreamSearch.IsValid() && !StreamSearch->IsComplete())
1342   Вызывает StreamSearch->Stop()
1343   Вызывает StreamSearch->EnsureCompletion()
1345 Иначе
1348   Вызывает RegisterActiveTimer( 0.f, FWidgetActiveTimerDelegate::CreateSP( this, &SRigVMFindInBlueprints::UpdateSearchResults ) )
1351 Записывает в StreamSearch значение MakeShared<FRigVMStreamSearch>(InSearchValue, InSearchOptions)
1352 Записывает в OnSearchComplete значение InOnSearchComplete
```

<a id="sym-739563"></a>

## SRigVMFindInBlueprints::OnGenerateRow

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1355 · function

```
TSharedRef<ITableRow> SRigVMFindInBlueprints::OnGenerateRow(FRigVMSearchResult InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1355–1423

```
1358 Вызывает InItem->FinalizeSearchData()
1360 Объявляет — bool bIsACategoryWidget = !bIsInFindWithinBlueprintMode && !InItem->Parent.IsValid();
1362 Если (bIsACategoryWidget)
1364   Возвращает SNew( STableRow< TSharedPtr<FRigVMFindInBlueprintsResult> >, OwnerTable ) .Style( &FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("ShowParentsTableView.Row") ) .Padding(FMargin(2.f, 3.f, 2.f, 3.f)) [ SNew(STextBlock) .Text(InItem.Get(), &FRigVMFindInBlueprintsResult::GetDisplayString) .ToolTipText(LOCTEXT("BlueprintCatSearchToolTip", "Blueprint")) ]
1373 Иначе
1375   Объявляет — FText CommentText = FText::GetEmpty();
1377   Если (!InItem->GetCommentText().IsEmpty())
1379     Объявляет — FFormatNamedArguments Args;
1380     Вызывает Args.Add(TEXT("Comment"), FText::FromString(InItem->GetCommentText()))
1382     Записывает в CommentText значение FText::Format(LOCTEXT("NodeComment", "Node Comment:[{Comment}]"), Args)
1385   Объявляет — FFormatNamedArguments Args;
1386   Вызывает Args.Add(TEXT("Category"), InItem->GetCategory())
1387   Вызывает Args.Add(TEXT("DisplayTitle"), InItem->DisplayText)
1389   Объявляет — FText Tooltip = FText::Format(LOCTEXT("BlueprintResultSearchToolTip", "{Category} : {DisplayTitle}"), Args);
1391   Возвращает SNew( STableRow< TSharedPtr<FRigVMFindInBlueprintsResult> >, OwnerTable ) .Style( &FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("ShowParentsTableView.Row") ) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ InItem->CreateIcon() ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f) [ SNew(STextBlock) .Text(InItem.Get(), &FRigVMFindInBlueprintsResult::GetDisplayString) .HighlightText(HighlightText) .ToolTipText(Tooltip) ] +SHorizontalBox::Slot() .FillWidth(1) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(2.f) [ SNew(STextBlock) .Text( CommentText ) .HighlightText(HighlightText) ] ]
```

<a id="sym-739564"></a>

## SRigVMFindInBlueprints::OnGetChildren

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1425 · function

```
void SRigVMFindInBlueprints::OnGetChildren(FRigVMSearchResult InItem,TArray<FRigVMSearchResult> & OutChildren)
```

AST · строки 1425–1428

```
1427 Обновляет OutChildren операцией += с InItem->Children
```

<a id="sym-739565"></a>

## SRigVMFindInBlueprints::OnTreeSelectionDoubleClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1430 · function

```
void SRigVMFindInBlueprints::OnTreeSelectionDoubleClicked(FRigVMSearchResult Item)
```

AST · строки 1430–1436

```
1432 Если (Item.IsValid())
1434   Вызывает Item->OnClick()
```

<a id="sym-739566"></a>

## SRigVMFindInBlueprints::GetPercentCompleteSearch

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1438 · function

```
TOptional<float> SRigVMFindInBlueprints::GetPercentCompleteSearch() const
```

AST · строки 1438–1445

```
1440 Если (StreamSearch.IsValid())
1442   Возвращает StreamSearch->GetPercentComplete()
1444 Возвращает 0.0f
```

<a id="sym-739567"></a>

## SRigVMFindInBlueprints::GetSearchBarWidgetVisiblity

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1447 · function

```
EVisibility SRigVMFindInBlueprints::GetSearchBarWidgetVisiblity(ERigVMFiBSearchBarWidget InSearchBarWidget) const
```

AST · строки 1447–1484

```
1449 Объявляет — const bool bShowSearchBarWidgets = StreamSearch.IsValid();
1450 Если (bShowSearchBarWidgets)
1452   Объявляет — EVisibility Result = EVisibility::Visible;
1453   Объявляет — const bool bShouldShowProgressBarWidget = !bHideProgressBars;
1455   Выбор ветви — switch (InSearchBarWidget)
1457     Ветка ERigVMFiBSearchBarWidget::Throbber
1459       Если (bShouldShowProgressBarWidget)
1461         Записывает в Result значение EVisibility::Collapsed
1463       Выходит из ближайшего цикла или switch — break;
1465     Ветка ERigVMFiBSearchBarWidget::ProgressBar
1467       Если (!bShouldShowProgressBarWidget)
1469         Записывает в Result значение EVisibility::Collapsed
1471       Выходит из ближайшего цикла или switch — break;
1473     Ветка default
1475       Выходит из ближайшего цикла или switch — break;
1478   Возвращает Result
1480 Иначе
1482   Возвращает EVisibility::Collapsed
```

<a id="sym-739568"></a>

## SRigVMFindInBlueprints::CacheAllBlueprints

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1486 · function

```
void SRigVMFindInBlueprints::CacheAllBlueprints(const FRigVMFindInBlueprintCachingOptions & InOptions)
```

Передаёт управление OnCacheAllBlueprints с аргументами InOptions. Сам вызов записан как отдельная инструкция.

AST · строки 1486–1489

```
1488 Вызывает OnCacheAllBlueprints(InOptions)
```

<a id="sym-739569"></a>

## SRigVMFindInBlueprints::OnCacheAllUnindexedBlueprints

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1491 · function

```
FReply SRigVMFindInBlueprints::OnCacheAllUnindexedBlueprints()
```

AST · строки 1491–1496

```
1493 Объявляет — FRigVMFindInBlueprintCachingOptions CachingOptions;
1494 Записывает в CachingOptions.OpType значение ERigVMFiBCacheOpType::CacheUnindexedAssets
1495 Возвращает OnCacheAllBlueprints(CachingOptions)
```

<a id="sym-739570"></a>

## SRigVMFindInBlueprints::OnExportUnindexedAssetList

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1498 · function

```
FReply SRigVMFindInBlueprints::OnExportUnindexedAssetList()
```

AST · строки 1498–1503

```
1500 Объявляет — FRigVMFindInBlueprintSearchManager& FindInBlueprintManager = FRigVMFindInBlueprintSearchManager::Get();
1501 Вызывает FindInBlueprintManager.ExportOutdatedAssetList()
1502 Возвращает FReply::Handled()
```

<a id="sym-739571"></a>

## SRigVMFindInBlueprints::OnCacheAllBlueprints

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1505 · function

```
FReply SRigVMFindInBlueprints::OnCacheAllBlueprints(const FRigVMFindInBlueprintCachingOptions & InOptions)
```

AST · строки 1505–1513

```
1507 Если (!FRigVMFindInBlueprintSearchManager::Get().IsCacheInProgress())
1509   Вызывает FRigVMFindInBlueprintSearchManager::Get().CacheAllAssets(SharedThis(this), InOptions)
1512 Возвращает FReply::Handled()
```

<a id="sym-739572"></a>

## SRigVMFindInBlueprints::OnCancelCacheAll

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1515 · function

```
FReply SRigVMFindInBlueprints::OnCancelCacheAll()
```

AST · строки 1515–1523

```
1517 Вызывает FRigVMFindInBlueprintSearchManager::Get().CancelCacheAll(this)
1520 Вызывает OnSearchTextCommitted(SearchTextField->GetText(), ETextCommit::OnEnter)
1522 Возвращает FReply::Handled()
```

<a id="sym-739573"></a>

## SRigVMFindInBlueprints::GetCurrentCacheIndex

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1525 · function

```
int32 SRigVMFindInBlueprints::GetCurrentCacheIndex() const
```

AST · строки 1525–1528

```
1527 Возвращает FRigVMFindInBlueprintSearchManager::Get().GetCurrentCacheIndex()
```

<a id="sym-739574"></a>

## SRigVMFindInBlueprints::GetPercentCompleteCache

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1530 · function

```
TOptional<float> SRigVMFindInBlueprints::GetPercentCompleteCache() const
```

AST · строки 1530–1533

```
1532 Возвращает FRigVMFindInBlueprintSearchManager::Get().GetCacheProgress()
```

<a id="sym-739575"></a>

## SRigVMFindInBlueprints::GetCacheBarVisibility

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1535 · function

```
EVisibility SRigVMFindInBlueprints::GetCacheBarVisibility() const
```

AST · строки 1535–1540

```
1537 Объявляет — const bool bIsPIESimulating = (GEditor->bIsSimulatingInEditor || GEditor->PlayWorld);
1538 Объявляет — FRigVMFindInBlueprintSearchManager& FindInBlueprintManager = FRigVMFindInBlueprintSearchManager::Get();
1539 Возвращает (bKeepCacheBarProgressVisible || FindInBlueprintManager.GetNumberUncachedAssets() > 0 || (!bIsPIESimulating && (FindInBlueprintManager.GetNumberUnindexedAssets() > 0 || FindInBlueprintManager.GetFailedToCacheCount()))) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-739576"></a>

## SRigVMFindInBlueprints::GetCacheBarWidgetVisibility

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1542 · function

```
EVisibility SRigVMFindInBlueprints::GetCacheBarWidgetVisibility(ERigVMFiBCacheBarWidget InCacheBarWidget) const
```

AST · строки 1542–1625

```
1544 Объявляет — EVisibility Result = EVisibility::Visible;
1546 Объявляет — const bool bIsCaching = IsCacheInProgress() || bKeepCacheBarProgressVisible;
1547 Объявляет — const bool bNotCurrentlyCaching = !bIsCaching;
1549 Выбор ветви — switch (InCacheBarWidget)
1551   Ветка ERigVMFiBCacheBarWidget::ProgressBar
1553     Если (bNotCurrentlyCaching || bHideProgressBars)
1555       Записывает в Result значение EVisibility::Hidden
1557     Выходит из ближайшего цикла или switch — break;
1559   Ветка ERigVMFiBCacheBarWidget::CloseButton
1561     Если ((bIsCaching && !bShowCacheBarCloseButton))
1563       Записывает в Result значение EVisibility::Collapsed
1565     Выходит из ближайшего цикла или switch — break;
1567   Ветка ERigVMFiBCacheBarWidget::CancelButton
1569     Если (bNotCurrentlyCaching || !bShowCacheBarCancelButton)
1571       Записывает в Result значение EVisibility::Collapsed
1573     Выходит из ближайшего цикла или switch — break;
1576   Ветка ERigVMFiBCacheBarWidget::CacheAllUnindexedButton
1578     Если (bIsCaching)
1580       Записывает в Result значение EVisibility::Collapsed
1582     Выходит из ближайшего цикла или switch — break;
1584   Ветка ERigVMFiBCacheBarWidget::CurrentAssetNameText
1586     Если (bNotCurrentlyCaching)
1588       Записывает в Result значение EVisibility::Collapsed
1590     Выходит из ближайшего цикла или switch — break;
1592   Ветка ERigVMFiBCacheBarWidget::UnresponsiveEditorWarningText
1595     Если (bNotCurrentlyCaching && !bShowCacheBarUnresponsiveEditorWarningText)
1597       Записывает в Result значение EVisibility::Collapsed
1599     Выходит из ближайшего цикла или switch — break;
1601   Ветка ERigVMFiBCacheBarWidget::ShowCacheFailuresButton
1603     Если (bIsCaching || FRigVMFindInBlueprintSearchManager::Get().GetFailedToCacheCount() == 0 )
1605       Записывает в Result значение EVisibility::Collapsed
1607     Выходит из ближайшего цикла или switch — break;
1609   Ветка ERigVMFiBCacheBarWidget::ShowCacheStatusText
1612     Если (bNotCurrentlyCaching)
1614       Записывает в Result значение EVisibility::Collapsed
1616     Выходит из ближайшего цикла или switch — break;
1619   Ветка default
1621     Выходит из ближайшего цикла или switch — break;
1624 Возвращает Result
```

<a id="sym-739577"></a>

## SRigVMFindInBlueprints::IsCacheInProgress

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1627 · function

```
bool SRigVMFindInBlueprints::IsCacheInProgress() const
```

AST · строки 1627–1630

```
1629 Возвращает FRigVMFindInBlueprintSearchManager::Get().IsCacheInProgress()
```

<a id="sym-739578"></a>

## SRigVMFindInBlueprints::GetCacheBarImage

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1632 · function

```
const FSlateBrush * SRigVMFindInBlueprints::GetCacheBarImage() const
```

AST · строки 1632–1641

```
1634 Объявляет — const FSlateBrush* ReturnBrush = FCoreStyle::Get().GetBrush("ErrorReporting.Box");
1635 Если ((IsCacheInProgress() || bKeepCacheBarProgressVisible) && !FRigVMFindInBlueprintSearchManager::Get().IsUnindexedCacheInProgress())
1638   Записывает в ReturnBrush значение FAppStyle::GetBrush("NoBorder")
1640 Возвращает ReturnBrush
```

<a id="sym-739579"></a>

## SRigVMFindInBlueprints::GetCacheBarStatusText

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1643 · function

```
FText SRigVMFindInBlueprints::GetCacheBarStatusText() const
```

AST · строки 1643–1703

```
1645 Объявляет — FRigVMFindInBlueprintSearchManager& FindInBlueprintManager = FRigVMFindInBlueprintSearchManager::Get();
1647 Объявляет — FFormatNamedArguments Args;
1648 Объявляет — FText ReturnDisplayText;
1649 Если (IsCacheInProgress() || bKeepCacheBarProgressVisible)
1651   Если (bHideProgressBars)
1653     Записывает в ReturnDisplayText значение LOCTEXT("CachingBlueprintsWithUnknownEndpoint", "Indexing Blueprints...")
1655   Иначе
1657     Вызывает Args.Add(TEXT("CurrentIndex"), FindInBlueprintManager.GetCurrentCacheIndex())
1658     Вызывает Args.Add(TEXT("Count"), FindInBlueprintManager.GetNumberUncachedAssets())
1660     Записывает в ReturnDisplayText значение FText::Format(LOCTEXT("CachingBlueprints", "Indexing Blueprints... {CurrentIndex}/{Count}"), Args)
1663 Иначе
1665   Объявляет — const int32 UnindexedCount = FindInBlueprintManager.GetNumberUnindexedAssets();
1666   Вызывает Args.Add(TEXT("UnindexedCount"), UnindexedCount)
1667   Вызывает Args.Add(TEXT("OutOfDateCount"), OutOfDateWithLastSearchBPCount)
1668   Вызывает Args.Add(TEXT("Count"), UnindexedCount + OutOfDateWithLastSearchBPCount)
1671   Объявляет — const EFiBIndexAllPermission IndexAllPermission = GetDefault<UBlueprintEditorSettings>()->AllowIndexAllBlueprints;
1672   Объявляет — const FText IndexAllDisabledText = LOCTEXT("IndexAllDisabled", "Your editor settings disallow loading all these assets from this window, see Blueprint Editor Settings: AllowIndexAllBlueprints. Export the asset list to inspect which assets do not have optimal searchability.");
1673   Объявляет — const FText IndexAllWarningText_LoadOnly = LOCTEXT("IndexAllWarning_LoadOnly", "Press \"Index All\" to load these assets right now. The editor may become unresponsive while these assets are loaded for indexing. Save your work before initiating this: broken assets and memory usage can affect editor stability. Alternatively, export the asset list to inspect which assets do not have optimal searchability.");
1674   Объявляет — const FText IndexAllWarningText_Checkout = LOCTEXT("IndexAllWarning_Checkout", "Press \"Index All\" to load, and optionally checkout and resave, these assets right now. The editor may become unresponsive while these assets are loaded for indexing. Save your work before initiating this: broken assets and memory usage can affect editor stability. Alternatively, export the asset list to inspect which assets do not have optimal searchability.");
1675   Выбор ветви — switch (IndexAllPermission)
1677     Ветка EFiBIndexAllPermission::CheckoutAndResave
1678       Вызывает Args.Add(TEXT("Instruction"), IndexAllWarningText_Checkout)
1679       Выходит из ближайшего цикла или switch — break;
1680     Ветка EFiBIndexAllPermission::LoadOnly
1681       Вызывает Args.Add(TEXT("Instruction"), IndexAllWarningText_LoadOnly)
1682       Выходит из ближайшего цикла или switch — break;
1683     Ветка EFiBIndexAllPermission::None
1684       Вызывает Args.Add(TEXT("Instruction"), IndexAllDisabledText)
1685       Выходит из ближайшего цикла или switch — break;
1686     Ветка default
1687       Вызывает ensureMsgf(false, TEXT("Unhandled case"))
1690   Записывает в ReturnDisplayText значение FText::Format(LOCTEXT("UncachedAssets", "Search incomplete: {Count} blueprints don't have an up-to-date index ({UnindexedCount} unindexed/{OutOfDateCount} out-of-date). These assets are searchable but some results may be missing. Load and resave these assets to improve their searchability. \n\n{Instruction}"), Args)
1692   Объявляет — const int32 FailedToCacheCount = FindInBlueprintManager.GetFailedToCacheCount();
1693   Если (FailedToCacheCount > 0)
1695     Объявляет — FFormatNamedArguments ArgsWithCacheFails;
1696     Вызывает ArgsWithCacheFails.Add(TEXT("BaseMessage"), ReturnDisplayText)
1697     Вызывает ArgsWithCacheFails.Add(TEXT("CacheFails"), FailedToCacheCount)
1698     Записывает в ReturnDisplayText значение FText::Format(LOCTEXT("UncachedAssetsWithCacheFails", "{BaseMessage} {CacheFails} Blueprints failed to cache."), ArgsWithCacheFails)
1702 Возвращает ReturnDisplayText
```

<a id="sym-739580"></a>

## SRigVMFindInBlueprints::GetCacheBarCurrentAssetName

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1705 · function

```
FText SRigVMFindInBlueprints::GetCacheBarCurrentAssetName() const
```

AST · строки 1705–1713

```
1707 Если (IsCacheInProgress())
1709   Записывает в LastCachedAssetPath значение FRigVMFindInBlueprintSearchManager::Get().GetCurrentCacheBlueprintPath()
1712 Возвращает FText::FromString(LastCachedAssetPath.ToString())
```

<a id="sym-739581"></a>

## SRigVMFindInBlueprints::CanCacheAllUnindexedBlueprints

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1715 · function

```
bool SRigVMFindInBlueprints::CanCacheAllUnindexedBlueprints() const
```

AST · строки 1715–1718

```
1717 Возвращает GetDefault<UBlueprintEditorSettings>()->AllowIndexAllBlueprints != (EFiBIndexAllPermission)ERigVMFiBIndexAllPermission::None
```

<a id="sym-739582"></a>

## SRigVMFindInBlueprints::OnCacheStarted

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1720 · function

```
void SRigVMFindInBlueprints::OnCacheStarted(ERigVMFiBCacheOpType InOpType,ERigVMFiBCacheOpFlags InOpFlags)
```

AST · строки 1720–1744

```
1722 Объявляет — const bool bShowProgress = EnumHasAnyFlags(InOpFlags, ERigVMFiBCacheOpFlags::ShowProgress);
1723 Если (bShowProgress)
1726   Записывает в bHideProgressBars значение EnumHasAnyFlags(InOpFlags, ERigVMFiBCacheOpFlags::HideProgressBars)
1729   Записывает в bShowCacheBarCloseButton значение EnumHasAnyFlags(InOpFlags, ERigVMFiBCacheOpFlags::AllowUserCloseProgress)
1732   Записывает в bShowCacheBarCancelButton значение EnumHasAnyFlags(InOpFlags, ERigVMFiBCacheOpFlags::AllowUserCancel)
1735   Записывает в bShowCacheBarUnresponsiveEditorWarningText значение (InOpType == ERigVMFiBCacheOpType::CacheUnindexedAssets)
1738   Объявляет — const bool bIsCacheBarAdded = CacheBarSlot.IsValid();
1739   Если (!bIsCacheBarAdded)
1741     Вызывает ConditionallyAddCacheBar()
```

<a id="sym-739583"></a>

## SRigVMFindInBlueprints::OnCacheComplete

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1746 · function

```
void SRigVMFindInBlueprints::OnCacheComplete(ERigVMFiBCacheOpType InOpType,ERigVMFiBCacheOpFlags InOpFlags)
```

AST · строки 1746–1766

```
1749 Записывает в bHideProgressBars значение EnumHasAnyFlags(InOpFlags, ERigVMFiBCacheOpFlags::HideProgressBars)
1752 Записывает в bKeepCacheBarProgressVisible значение EnumHasAnyFlags(InOpFlags, ERigVMFiBCacheOpFlags::KeepProgressVisibleOnCompletion)
1754 Объявляет — TWeakPtr<SRigVMFindInBlueprints> SourceCachingWidgetPtr = FRigVMFindInBlueprintSearchManager::Get().GetSourceCachingWidget();
1755 Если (InOpType == ERigVMFiBCacheOpType::CacheUnindexedAssets && SourceCachingWidgetPtr.IsValid() && SourceCachingWidgetPtr.Pin() == SharedThis(this))
1759   Вызывает OnSearchTextCommitted(SearchTextField->GetText(), ETextCommit::OnEnter)
1761 Иначе
1761   Если (CacheBarSlot.IsValid() && !bKeepCacheBarProgressVisible)
1764     Вызывает OnRemoveCacheBar()
```

<a id="sym-739584"></a>

## SRigVMFindInBlueprints::OnContextMenuOpening

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1768 · function

```
TSharedPtr<SWidget> SRigVMFindInBlueprints::OnContextMenuOpening()
```

AST · строки 1768–1780

```
1770 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
1771 Объявляет — FMenuBuilder MenuBuilder( bShouldCloseWindowAfterMenuSelection, CommandList);
1773 Вызывает MenuBuilder.BeginSection("BasicOperations")
1775 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().SelectAll)
1776 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy)
1779 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-739585"></a>

## SRigVMFindInBlueprints::SelectAllItemsHelper

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1782 · function

```
void SRigVMFindInBlueprints::SelectAllItemsHelper(FRigVMSearchResult InItemToSelect)
```

AST · строки 1782–1791

```
1785 Вызывает TreeView->SetItemSelection(InItemToSelect, true)
1787 Перебор — for( const auto& Child : InItemToSelect->Children )
1789   Вызывает SelectAllItemsHelper(Child)
```

<a id="sym-739586"></a>

## SRigVMFindInBlueprints::OnSelectAllAction

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1793 · function

```
void SRigVMFindInBlueprints::OnSelectAllAction()
```

AST · строки 1793–1799

```
1795 Перебор — for( const auto& Item : ItemsFound )
1797   Вызывает SelectAllItemsHelper(Item)
```

<a id="sym-739587"></a>

## SRigVMFindInBlueprints::OnCopyAction

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1801 · function

```
void SRigVMFindInBlueprints::OnCopyAction()
```

AST · строки 1801–1831

```
1803 Объявляет — TArray< FRigVMSearchResult > SelectedItems = TreeView->GetSelectedItems();
1805 Объявляет — FString SelectedText;
1807 Перебор — for( const auto& SelectedItem : SelectedItems)
1810   Цикл — for(auto ParentItem = SelectedItem->Parent; ParentItem.IsValid(); ParentItem = ParentItem.Pin()->Parent)
1812     Обновляет SelectedText операцией += с TEXT("\t")
1816   Обновляет SelectedText операцией += с SelectedItem->GetDisplayString().ToString()
1819   Объявляет — FString CommentText = SelectedItem->GetCommentText();
1820   Если (!CommentText.IsEmpty())
1822     Обновляет SelectedText операцией += с TEXT("\t\t") + CommentText
1826   Обновляет SelectedText операцией += с LINE_TERMINATOR
1830 Вызывает FPlatformApplicationMisc::ClipboardCopy( *SelectedText )
```

<a id="sym-739588"></a>

## SRigVMFindInBlueprints::OnOpenGlobalFindResults

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1833 · function

```
FReply SRigVMFindInBlueprints::OnOpenGlobalFindResults()
```

AST · строки 1833–1842

```
1835 Объявляет — TSharedPtr<SRigVMFindInBlueprints> GlobalFindResults = FRigVMFindInBlueprintSearchManager::Get().GetGlobalFindResults();
1836 Если (GlobalFindResults.IsValid())
1838   Вызывает GlobalFindResults->FocusForUse(false, SearchValue, true)
1841 Возвращает FReply::Handled()
```

<a id="sym-739589"></a>

## SRigVMFindInBlueprints::OnHostTabClosed

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1844 · function

```
void SRigVMFindInBlueprints::OnHostTabClosed(TSharedRef<SDockTab> DockTab)
```

AST · строки 1844–1847

```
1846 Вызывает FRigVMFindInBlueprintSearchManager::Get().GlobalFindResultsClosed(SharedThis(this))
```

<a id="sym-739590"></a>

## SRigVMFindInBlueprints::OnLockButtonClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1849 · function

```
FReply SRigVMFindInBlueprints::OnLockButtonClicked()
```

AST · строки 1849–1853

```
1851 Записывает в bIsLocked значение !bIsLocked
1852 Возвращает FReply::Handled()
```

<a id="sym-739591"></a>

## SRigVMFindInBlueprints::OnGetLockButtonImage

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1855 · function

```
const FSlateBrush * SRigVMFindInBlueprints::OnGetLockButtonImage() const
```

AST · строки 1855–1865

```
1857 Если (bIsLocked)
1859   Возвращает FAppStyle::Get().GetBrush("Icons.Lock")
1861 Иначе
1863   Возвращает FAppStyle::Get().GetBrush("Icons.Unlock")
```

<a id="sym-739592"></a>

## SRigVMFindInBlueprints::GetHostTabId

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1867 · function

```
FName SRigVMFindInBlueprints::GetHostTabId() const
```

AST · строки 1867–1876

```
1869 Объявляет — TSharedPtr<SDockTab> HostTabPtr = HostTab.Pin();
1870 Если (HostTabPtr.IsValid())
1872   Возвращает HostTabPtr->GetLayoutIdentifier().TabType
1875 Возвращает NAME_None
```

<a id="sym-739593"></a>

## SRigVMFindInBlueprints::CloseHostTab

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1878 · function

```
void SRigVMFindInBlueprints::CloseHostTab()
```

AST · строки 1878–1885

```
1880 Объявляет — TSharedPtr<SDockTab> HostTabPtr = HostTab.Pin();
1881 Если (HostTabPtr.IsValid())
1883   Вызывает HostTabPtr->RequestCloseTab()
```

<a id="sym-739594"></a>

## SRigVMFindInBlueprints::IsSearchInProgress

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1887 · function

```
bool SRigVMFindInBlueprints::IsSearchInProgress() const
```

AST · строки 1887–1890

```
1889 Возвращает StreamSearch.IsValid() && !StreamSearch->IsComplete()
```

<a id="sym-739595"></a>

## SRigVMFindInBlueprints::OnKeyDown

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1892 · function

```
FReply SRigVMFindInBlueprints::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 1892–1904

```
1896 Если (!EditorPtr.IsValid() && CommandList.IsValid())
1898   Если ( CommandList->ProcessCommandBindings(InKeyEvent))
1900     Возвращает FReply::Handled()
1903 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-739596"></a>

## SRigVMFindInBlueprints::ClearResults

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.cpp, строка 1906 · function

```
void SRigVMFindInBlueprints::ClearResults()
```

AST · строки 1906–1914

```
1908 Вызывает ItemsFound.Empty()
1910 Если (TreeView.IsValid())
1912   Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-739597"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 63 · prototype

```
DECLARE_DELEGATE_OneParam(FRigVMOnSearchComplete,TArray<FRigVMImaginaryFiBDataSharedPtr> &)
```

Явное объявление · строки 63–63

```
Объявляет одноадресный делегат. Аргументы объявления — (FRigVMOnSearchComplete,TArray<FRigVMImaginaryFiBDataSharedPtr> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-739598"></a>

## RigVMFindInBlueprintsHelpers::FSimpleFTextKeyStorage::FSimpleFTextKeyStorage

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 73 · function

```
RigVMFindInBlueprintsHelpers::FSimpleFTextKeyStorage::FSimpleFTextKeyStorage(FText InText)
```

AST · строки 73–77

```
74 Инициализирует — : Text(InText)
75 Пустое тело функции.
```

<a id="sym-739599"></a>

## RigVMFindInBlueprintsHelpers::FSimpleFTextKeyStorage::operator ==

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 79 · function

```
bool RigVMFindInBlueprintsHelpers::FSimpleFTextKeyStorage::operator ==(const FSimpleFTextKeyStorage & InObject) const
```

AST · строки 79–82

```
81 Возвращает Text.ToString() == InObject.Text.ToString() || Text.BuildSourceString() == InObject.Text.BuildSourceString()
```

<a id="sym-739600"></a>

## RigVMFindInBlueprintsHelpers::GetFunctionOriginClass

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 86 · prototype

```
UClass * RigVMFindInBlueprintsHelpers::GetFunctionOriginClass(const UFunction * Function)
```

[Разбор связанной реализации](symbols-0740.md#sym-739512)

Комментарий исходника

```
Utility function to find the ancestor class or interface from which a function is inherited.
```

<a id="sym-739601"></a>

## RigVMFindInBlueprintsHelpers::ConstructSearchTermFromFunction

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 89 · prototype

```
bool RigVMFindInBlueprintsHelpers::ConstructSearchTermFromFunction(const UFunction * Function,FString & SearchTerm)
```

[Разбор связанной реализации](symbols-0740.md#sym-739513)

Комментарий исходника

```
Constructs a search term for a function using Find-in-Blueprints search syntax
```

<a id="sym-739602"></a>

## RigVMFindInBlueprintsHelpers::GetTypeHash

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 91 · function

```
uint32 RigVMFindInBlueprintsHelpers::GetTypeHash(const RigVMFindInBlueprintsHelpers::FSimpleFTextKeyStorage & InObject)
```

AST · строки 91–94

```
93 Возвращает GetTypeHash(InObject.Text.BuildSourceString())
```

<a id="sym-739603"></a>

## RigVMFindInBlueprintsHelpers::AsFText

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 97 · prototype

```
FText RigVMFindInBlueprintsHelpers::AsFText(TSharedPtr<FJsonValue> InJsonValue,const TMap<int32,FText> & InLookupTable)
```

[Разбор связанной реализации](symbols-0740.md#sym-739514)

Комментарий исходника

```
Looks up a JsonValue's FText from the passed lookup table
```

<a id="sym-739604"></a>

## RigVMFindInBlueprintsHelpers::AsFText

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 100 · prototype

```
FText RigVMFindInBlueprintsHelpers::AsFText(int32 InValue,const TMap<int32,FText> & InLookupTable)
```

[Разбор связанной реализации](symbols-0740.md#sym-739515)

Комментарий исходника

```
Looks up a JsonValue's FText from the passed lookup table
```

<a id="sym-739605"></a>

## RigVMFindInBlueprintsHelpers::IsTextEqualToString

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 102 · prototype

```
bool RigVMFindInBlueprintsHelpers::IsTextEqualToString(const FText & InText,const FString & InString)
```

[Разбор связанной реализации](symbols-0740.md#sym-739516)

<a id="sym-739606"></a>

## RigVMFindInBlueprintsHelpers::GetPinTypeAsString

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 111 · prototype

```
FString RigVMFindInBlueprintsHelpers::GetPinTypeAsString(const FEdGraphPinType & InPinType)
```

[Разбор связанной реализации](symbols-0740.md#sym-739517)

Комментарий исходника

```
Retrieves the pin type as a string value

@param InPinType		The pin type to look at

@return				The pin type as a string in format [category]'[sub-category object]'
```

<a id="sym-739607"></a>

## RigVMFindInBlueprintsHelpers::ParsePinType

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 121 · prototype

```
bool RigVMFindInBlueprintsHelpers::ParsePinType(FText InKey,FText InValue,FEdGraphPinType & InOutPinType)
```

[Разбор связанной реализации](symbols-0740.md#sym-739518)

Комментарий исходника

```
Parses a pin type from passed in key names and values

@param InKey					The key name for what the data should be translated as
@param InValue				Value to be be translated
@param InOutPinType			Modifies the PinType based on the passed parameters, building it up over multiple calls
@return						TRUE when the parsing is successful
```

<a id="sym-739608"></a>

## RigVMFindInBlueprintsHelpers::ExpandAllChildren

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 126 · prototype

```
void RigVMFindInBlueprintsHelpers::ExpandAllChildren(FRigVMSearchResult InTreeNode,TSharedPtr<STreeView<TSharedPtr<FRigVMFindInBlueprintsResult>>> InTreeView)
```

[Разбор связанной реализации](symbols-0740.md#sym-739519)

Комментарий исходника

```
Iterates through all the given tree node's children and tells the tree view to expand them
```

<a id="sym-739609"></a>

## FRigVMFindInBlueprintsNoResult::FRigVMFindInBlueprintsNoResult

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 133 · function

```
FRigVMFindInBlueprintsNoResult::FRigVMFindInBlueprintsNoResult(const FText & InDisplayText)
```

AST · строки 133–136

```
134 Инициализирует — :FRigVMFindInBlueprintsResult(InDisplayText)
135 Пустое тело функции.
```

<a id="sym-739610"></a>

## FRigVMFindInBlueprintsNoResult::OnClick

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 139 · function

```
FReply FRigVMFindInBlueprintsNoResult::OnClick()
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–143

```
142 Возвращает FReply::Handled()
```

<a id="sym-739611"></a>

## FRigVMFindInBlueprintsGraphNode::FRigVMFindInBlueprintsGraphNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 151 · prototype

```
FRigVMFindInBlueprintsGraphNode::FRigVMFindInBlueprintsGraphNode()
```

[Разбор связанной реализации](symbols-0740.md#sym-739528)

<a id="sym-739612"></a>

## FRigVMFindInBlueprintsGraphNode::~FRigVMFindInBlueprintsGraphNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 152 · prototype

```
FRigVMFindInBlueprintsGraphNode::~FRigVMFindInBlueprintsGraphNode()
```

Явное объявление · строки 152–152

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-739613"></a>

## FRigVMFindInBlueprintsGraphNode::OnClick

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 155 · prototype

```
FReply FRigVMFindInBlueprintsGraphNode::OnClick()
```

[Разбор связанной реализации](symbols-0740.md#sym-739529)

Комментарий исходника

```
FRigVMFindInBlueprintsResult Interface
```

<a id="sym-739614"></a>

## FRigVMFindInBlueprintsGraphNode::CreateIcon

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 156 · prototype

```
TSharedRef<SWidget> FRigVMFindInBlueprintsGraphNode::CreateIcon() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739530)

<a id="sym-739615"></a>

## FRigVMFindInBlueprintsGraphNode::ParseSearchInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 157 · prototype

```
void FRigVMFindInBlueprintsGraphNode::ParseSearchInfo(FText InKey,FText InValue)
```

[Разбор связанной реализации](symbols-0740.md#sym-739531)

<a id="sym-739616"></a>

## FRigVMFindInBlueprintsGraphNode::GetCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 158 · prototype

```
FText FRigVMFindInBlueprintsGraphNode::GetCategory() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739532)

<a id="sym-739617"></a>

## FRigVMFindInBlueprintsGraphNode::FinalizeSearchData

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 159 · prototype

```
void FRigVMFindInBlueprintsGraphNode::FinalizeSearchData()
```

[Разбор связанной реализации](symbols-0740.md#sym-739533)

<a id="sym-739618"></a>

## FRigVMFindInBlueprintsGraphNode::GetObject

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 160 · prototype

```
UObject * FRigVMFindInBlueprintsGraphNode::GetObject(UBlueprint * InBlueprint) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739534)

<a id="sym-739619"></a>

## FRigVMFindInBlueprintsPin::FRigVMFindInBlueprintsPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 184 · prototype

```
FRigVMFindInBlueprintsPin::FRigVMFindInBlueprintsPin(FString InSchemaName)
```

[Разбор связанной реализации](symbols-0740.md#sym-739535)

<a id="sym-739620"></a>

## FRigVMFindInBlueprintsPin::~FRigVMFindInBlueprintsPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 185 · prototype

```
FRigVMFindInBlueprintsPin::~FRigVMFindInBlueprintsPin()
```

Явное объявление · строки 185–185

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-739621"></a>

## FRigVMFindInBlueprintsPin::CreateIcon

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 188 · prototype

```
TSharedRef<SWidget> FRigVMFindInBlueprintsPin::CreateIcon() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739536)

Комментарий исходника

```
FRigVMFindInBlueprintsResult Interface
```

<a id="sym-739622"></a>

## FRigVMFindInBlueprintsPin::ParseSearchInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 189 · prototype

```
void FRigVMFindInBlueprintsPin::ParseSearchInfo(FText InKey,FText InValue)
```

[Разбор связанной реализации](symbols-0740.md#sym-739537)

<a id="sym-739623"></a>

## FRigVMFindInBlueprintsPin::GetCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 190 · prototype

```
FText FRigVMFindInBlueprintsPin::GetCategory() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739538)

<a id="sym-739624"></a>

## FRigVMFindInBlueprintsPin::FinalizeSearchData

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 191 · prototype

```
void FRigVMFindInBlueprintsPin::FinalizeSearchData()
```

[Разбор связанной реализации](symbols-0740.md#sym-739539)

<a id="sym-739625"></a>

## FRigVMFindInBlueprintsProperty::FRigVMFindInBlueprintsProperty

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 209 · prototype

```
FRigVMFindInBlueprintsProperty::FRigVMFindInBlueprintsProperty()
```

[Разбор связанной реализации](symbols-0740.md#sym-739540)

<a id="sym-739626"></a>

## FRigVMFindInBlueprintsProperty::~FRigVMFindInBlueprintsProperty

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 210 · prototype

```
FRigVMFindInBlueprintsProperty::~FRigVMFindInBlueprintsProperty()
```

Явное объявление · строки 210–210

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-739627"></a>

## FRigVMFindInBlueprintsProperty::OnClick

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 213 · prototype

```
FReply FRigVMFindInBlueprintsProperty::OnClick()
```

[Разбор связанной реализации](symbols-0740.md#sym-739541)

Комментарий исходника

```
FRigVMFindInBlueprintsResult Interface
```

<a id="sym-739628"></a>

## FRigVMFindInBlueprintsProperty::CreateIcon

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 214 · prototype

```
TSharedRef<SWidget> FRigVMFindInBlueprintsProperty::CreateIcon() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739542)

<a id="sym-739629"></a>

## FRigVMFindInBlueprintsProperty::ParseSearchInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 215 · prototype

```
void FRigVMFindInBlueprintsProperty::ParseSearchInfo(FText InKey,FText InValue)
```

[Разбор связанной реализации](symbols-0740.md#sym-739543)

<a id="sym-739630"></a>

## FRigVMFindInBlueprintsProperty::GetCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 216 · prototype

```
FText FRigVMFindInBlueprintsProperty::GetCategory() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739544)

<a id="sym-739631"></a>

## FRigVMFindInBlueprintsProperty::FinalizeSearchData

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 217 · prototype

```
void FRigVMFindInBlueprintsProperty::FinalizeSearchData()
```

[Разбор связанной реализации](symbols-0740.md#sym-739545)

<a id="sym-739632"></a>

## FRigVMFindInBlueprintsGraph::FRigVMFindInBlueprintsGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 235 · prototype

```
FRigVMFindInBlueprintsGraph::FRigVMFindInBlueprintsGraph(EGraphType InGraphType)
```

[Разбор связанной реализации](symbols-0740.md#sym-739546)

<a id="sym-739633"></a>

## FRigVMFindInBlueprintsGraph::~FRigVMFindInBlueprintsGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 236 · prototype

```
FRigVMFindInBlueprintsGraph::~FRigVMFindInBlueprintsGraph()
```

Явное объявление · строки 236–236

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-739634"></a>

## FRigVMFindInBlueprintsGraph::OnClick

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 239 · prototype

```
FReply FRigVMFindInBlueprintsGraph::OnClick()
```

[Разбор связанной реализации](symbols-0740.md#sym-739547)

Комментарий исходника

```
FRigVMFindInBlueprintsResult Interface
```

<a id="sym-739635"></a>

## FRigVMFindInBlueprintsGraph::CreateIcon

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 240 · prototype

```
TSharedRef<SWidget> FRigVMFindInBlueprintsGraph::CreateIcon() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739548)

<a id="sym-739636"></a>

## FRigVMFindInBlueprintsGraph::ParseSearchInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 241 · prototype

```
void FRigVMFindInBlueprintsGraph::ParseSearchInfo(FText InKey,FText InValue)
```

[Разбор связанной реализации](symbols-0740.md#sym-739549)

<a id="sym-739637"></a>

## FRigVMFindInBlueprintsGraph::GetCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 242 · prototype

```
FText FRigVMFindInBlueprintsGraph::GetCategory() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739550)

<a id="sym-739638"></a>

## SRigVMFindInBlueprints::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 291 · function

```
SRigVMFindInBlueprints::SLATE_BEGIN_ARGS(SRigVMFindInBlueprints)
```

AST · строки 291–296

```
292 Инициализирует — : _bIsSearchWindow(true) , _bHideSearchBar(false) , _bHideFindGlobalButton(false) , _ContainingTab()
296 Пустое тело функции.
```

<a id="sym-739639"></a>

## SRigVMFindInBlueprints::SLATE_ARGUMENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 297 · prototype

```
SRigVMFindInBlueprints::SLATE_ARGUMENT(bool,bIsSearchWindow)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-739640"></a>

## SRigVMFindInBlueprints::~SRigVMFindInBlueprints

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 304 · prototype

```
SRigVMFindInBlueprints::~SRigVMFindInBlueprints()
```

[Разбор связанной реализации](symbols-0740.md#sym-739555)

<a id="sym-739641"></a>

## SRigVMFindInBlueprints::FocusForUse

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 307 · prototype

```
void SRigVMFindInBlueprints::FocusForUse(bool bSetFindWithinBlueprint,FString NewSearchTerms=FString (),bool bSelectFirstResult=false)
```

[Разбор связанной реализации](symbols-0740.md#sym-739558)

Комментарий исходника

```
Focuses this widget's search box, and changes the mode as well, and optionally the search terms
```

<a id="sym-739642"></a>

## SRigVMFindInBlueprints::MakeSearchQuery

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 317 · prototype

```
void SRigVMFindInBlueprints::MakeSearchQuery(FString InSearchString,bool bInIsFindWithinBlueprint,const FRigVMStreamSearchOptions & InSearchOptions=FRigVMStreamSearchOptions (),FRigVMOnSearchComplete InOnSearchComplete=FRigVMOnSearchComplete ())
```

[Разбор связанной реализации](symbols-0740.md#sym-739559)

Комментарий исходника

```
Submits a search query

@param InSearchString						String to search using
@param bInIsFindWithinBlueprint				TRUE if searching within the current Blueprint only
@param InSearchOptions						Optional search parameters.
@param InOnSearchComplete					Callback when the search is complete, passing the filtered imaginary data (if any).
```

<a id="sym-739643"></a>

## SRigVMFindInBlueprints::OnCacheStarted

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 320 · prototype

```
void SRigVMFindInBlueprints::OnCacheStarted(ERigVMFiBCacheOpType InOpType,ERigVMFiBCacheOpFlags InOpFlags)
```

[Разбор связанной реализации](symbols-0740.md#sym-739582)

Комментарий исходника

```
Called when caching Blueprints is started
```

<a id="sym-739644"></a>

## SRigVMFindInBlueprints::OnCacheComplete

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 323 · prototype

```
void SRigVMFindInBlueprints::OnCacheComplete(ERigVMFiBCacheOpType InOpType,ERigVMFiBCacheOpFlags InOpFlags)
```

[Разбор связанной реализации](symbols-0740.md#sym-739583)

Комментарий исходника

```
Called when caching Blueprints is complete
```

<a id="sym-739645"></a>

## SRigVMFindInBlueprints::CacheAllBlueprints

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 330 · prototype

```
void SRigVMFindInBlueprints::CacheAllBlueprints(const FRigVMFindInBlueprintCachingOptions & InOptions)
```

[Разбор связанной реализации](symbols-0740.md#sym-739568)

Комментарий исходника

```
Asynchronously caches all Blueprints below a specified version.

@param InOptions								Options to configure the caching task
```

<a id="sym-739646"></a>

## SRigVMFindInBlueprints::GetHostTabId

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 333 · prototype

```
FName SRigVMFindInBlueprints::GetHostTabId() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739592)

Комментарий исходника

```
If this is a global find results widget, returns the host tab's unique ID. Otherwise, returns NAME_None.
```

<a id="sym-739647"></a>

## SRigVMFindInBlueprints::CloseHostTab

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 336 · prototype

```
void SRigVMFindInBlueprints::CloseHostTab()
```

[Разбор связанной реализации](symbols-0740.md#sym-739593)

Комментарий исходника

```
If this is a global find results widget, ask the host tab to close
```

<a id="sym-739648"></a>

## SRigVMFindInBlueprints::IsLocked

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 339 · function

```
bool SRigVMFindInBlueprints::IsLocked() const
```

AST · строки 339–342

```
341 Возвращает bIsLocked
```

<a id="sym-739649"></a>

## SRigVMFindInBlueprints::IsSearchInProgress

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 345 · prototype

```
bool SRigVMFindInBlueprints::IsSearchInProgress() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739594)

Комментарий исходника

```
Determines whether a search query is actively in progress
```

<a id="sym-739650"></a>

## SRigVMFindInBlueprints::OnKeyDown

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 348 · prototype

```
FReply SRigVMFindInBlueprints::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0740.md#sym-739595)

Комментарий исходника

```
SWidget overrides
```

<a id="sym-739651"></a>

## SRigVMFindInBlueprints::ClearResults

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 351 · prototype

```
void SRigVMFindInBlueprints::ClearResults()
```

[Разбор связанной реализации](symbols-0740.md#sym-739596)

Комментарий исходника

```
Clears the currently visible results
```

<a id="sym-739652"></a>

## SRigVMFindInBlueprints::UpdateSearchResults

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 355 · prototype

```
EActiveTimerReturnType SRigVMFindInBlueprints::UpdateSearchResults(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0740.md#sym-739556)

Комментарий исходника

```
Processes results of the ongoing async stream search
```

<a id="sym-739653"></a>

## SRigVMFindInBlueprints::RegisterCommands

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 358 · prototype

```
void SRigVMFindInBlueprints::RegisterCommands()
```

[Разбор связанной реализации](symbols-0740.md#sym-739557)

Комментарий исходника

```
Register any Find-in-Blueprint commands
```

<a id="sym-739654"></a>

## SRigVMFindInBlueprints::OnSearchTextChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 361 · prototype

```
void SRigVMFindInBlueprints::OnSearchTextChanged(const FText & Text)
```

[Разбор связанной реализации](symbols-0740.md#sym-739560)

Комментарий исходника

```
Called when user changes the text they are searching for
```

<a id="sym-739655"></a>

## SRigVMFindInBlueprints::OnSearchTextCommitted

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 364 · prototype

```
void SRigVMFindInBlueprints::OnSearchTextCommitted(const FText & Text,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0740.md#sym-739561)

Комментарий исходника

```
Called when user changes commits text to the search box
```

<a id="sym-739656"></a>

## SRigVMFindInBlueprints::OnGetChildren

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 367 · prototype

```
void SRigVMFindInBlueprints::OnGetChildren(FRigVMSearchResult InItem,TArray<FRigVMSearchResult> & OutChildren)
```

[Разбор связанной реализации](symbols-0740.md#sym-739564)

Комментарий исходника

```
Get the children of a row
```

<a id="sym-739657"></a>

## SRigVMFindInBlueprints::OnTreeSelectionDoubleClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 370 · prototype

```
void SRigVMFindInBlueprints::OnTreeSelectionDoubleClicked(FRigVMSearchResult Item)
```

[Разбор связанной реализации](symbols-0740.md#sym-739565)

Комментарий исходника

```
Called when user double clicks on a new result
```

<a id="sym-739658"></a>

## SRigVMFindInBlueprints::OnGenerateRow

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 373 · prototype

```
TSharedRef<ITableRow> SRigVMFindInBlueprints::OnGenerateRow(FRigVMSearchResult InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0740.md#sym-739563)

Комментарий исходника

```
Called when a new row is being generated
```

<a id="sym-739659"></a>

## SRigVMFindInBlueprints::LaunchStreamThread

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 376 · prototype

```
void SRigVMFindInBlueprints::LaunchStreamThread(const FString & InSearchValue,const FRigVMStreamSearchOptions & InSearchOptions=FRigVMStreamSearchOptions (),FRigVMOnSearchComplete InOnSearchComplete=FRigVMOnSearchComplete ())
```

[Разбор связанной реализации](symbols-0740.md#sym-739562)

Комментарий исходника

```
Launches a thread for streaming more content into the results widget
```

<a id="sym-739660"></a>

## SRigVMFindInBlueprints::GetPercentCompleteSearch

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 379 · prototype

```
TOptional<float> SRigVMFindInBlueprints::GetPercentCompleteSearch() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739566)

Комментарий исходника

```
Returns the percent complete on the search for the progress bar
```

<a id="sym-739661"></a>

## SRigVMFindInBlueprints::GetSearchBarWidgetVisiblity

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 382 · prototype

```
EVisibility SRigVMFindInBlueprints::GetSearchBarWidgetVisiblity(ERigVMFiBSearchBarWidget InSearchBarWidget) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739567)

Комментарий исходника

```
Returns the search bar visiblity for the given widget
```

<a id="sym-739662"></a>

## SRigVMFindInBlueprints::ConditionallyAddCacheBar

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 385 · prototype

```
void SRigVMFindInBlueprints::ConditionallyAddCacheBar()
```

[Разбор связанной реализации](symbols-0740.md#sym-739552)

Комментарий исходника

```
Adds the "cache" bar at the bottom of the Find-in-Blueprints widget, to notify the user that the search is incomplete
```

<a id="sym-739663"></a>

## SRigVMFindInBlueprints::OnRemoveCacheBar

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 388 · prototype

```
FReply SRigVMFindInBlueprints::OnRemoveCacheBar()
```

[Разбор связанной реализации](symbols-0740.md#sym-739554)

Комментарий исходника

```
Callback to remove the "cache" bar when a button is pressed
```

<a id="sym-739664"></a>

## SRigVMFindInBlueprints::GetCacheBarStatusText

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 391 · prototype

```
FText SRigVMFindInBlueprints::GetCacheBarStatusText() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739579)

Комментарий исходника

```
Callback to return the cache bar's display text, informing the user of the situation
```

<a id="sym-739665"></a>

## SRigVMFindInBlueprints::GetCacheBarCurrentAssetName

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 394 · prototype

```
FText SRigVMFindInBlueprints::GetCacheBarCurrentAssetName() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739580)

Комментарий исходника

```
Callback to return the current asset name during a cache operation
```

<a id="sym-739666"></a>

## SRigVMFindInBlueprints::CanCacheAllUnindexedBlueprints

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 397 · prototype

```
bool SRigVMFindInBlueprints::CanCacheAllUnindexedBlueprints() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739581)

Комментарий исходника

```
Whether user is allowed to initiate loading and indexing all blueprints with out-of-date metadata
```

<a id="sym-739667"></a>

## SRigVMFindInBlueprints::OnCacheAllUnindexedBlueprints

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 400 · prototype

```
FReply SRigVMFindInBlueprints::OnCacheAllUnindexedBlueprints()
```

[Разбор связанной реализации](symbols-0740.md#sym-739569)

Комментарий исходника

```
Callback to cache all unindexed Blueprints
```

<a id="sym-739668"></a>

## SRigVMFindInBlueprints::OnExportUnindexedAssetList

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 403 · prototype

```
FReply SRigVMFindInBlueprints::OnExportUnindexedAssetList()
```

[Разбор связанной реализации](symbols-0740.md#sym-739570)

Комментарий исходника

```
Callback to export a list of all blueprints that need reindexing
```

<a id="sym-739669"></a>

## SRigVMFindInBlueprints::OnCacheAllBlueprints

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 406 · prototype

```
FReply SRigVMFindInBlueprints::OnCacheAllBlueprints(const FRigVMFindInBlueprintCachingOptions & InOptions)
```

[Разбор связанной реализации](symbols-0740.md#sym-739571)

Комментарий исходника

```
Callback to cache all Blueprints according to the given options
```

<a id="sym-739670"></a>

## SRigVMFindInBlueprints::OnCancelCacheAll

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 409 · prototype

```
FReply SRigVMFindInBlueprints::OnCancelCacheAll()
```

[Разбор связанной реализации](symbols-0740.md#sym-739572)

Комментарий исходника

```
Callback to cancel the caching process
```

<a id="sym-739671"></a>

## SRigVMFindInBlueprints::GetCurrentCacheIndex

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 412 · prototype

```
int32 SRigVMFindInBlueprints::GetCurrentCacheIndex() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739573)

Комментарий исходника

```
Retrieves the current index of the Blueprint caching process
```

<a id="sym-739672"></a>

## SRigVMFindInBlueprints::GetPercentCompleteCache

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 415 · prototype

```
TOptional<float> SRigVMFindInBlueprints::GetPercentCompleteCache() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739574)

Комментарий исходника

```
Gets the percent complete of the caching process
```

<a id="sym-739673"></a>

## SRigVMFindInBlueprints::GetCacheBarVisibility

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 418 · prototype

```
EVisibility SRigVMFindInBlueprints::GetCacheBarVisibility() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739575)

Комментарий исходника

```
Returns the caching bar's visibility, it goes invisible when there is nothing to be cached. The next search will remove this bar or make it visible again
```

<a id="sym-739674"></a>

## SRigVMFindInBlueprints::GetCacheBarWidgetVisibility

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 421 · prototype

```
EVisibility SRigVMFindInBlueprints::GetCacheBarWidgetVisibility(ERigVMFiBCacheBarWidget InCacheBarWidget) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739576)

Комментарий исходника

```
Returns the cache bar visibility for the given widget
```

<a id="sym-739675"></a>

## SRigVMFindInBlueprints::IsCacheInProgress

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 424 · prototype

```
bool SRigVMFindInBlueprints::IsCacheInProgress() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739577)

Комментарий исходника

```
Returns TRUE if Blueprint caching is in progress
```

<a id="sym-739676"></a>

## SRigVMFindInBlueprints::GetCacheBarImage

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 427 · prototype

```
const FSlateBrush * SRigVMFindInBlueprints::GetCacheBarImage() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739578)

Комментарий исходника

```
Returns the BG image used for the cache bar
```

<a id="sym-739677"></a>

## SRigVMFindInBlueprints::OnContextMenuOpening

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 430 · prototype

```
TSharedPtr<SWidget> SRigVMFindInBlueprints::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-0740.md#sym-739584)

Комментарий исходника

```
Callback to build the context menu when right clicking in the tree
```

<a id="sym-739678"></a>

## SRigVMFindInBlueprints::SelectAllItemsHelper

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 433 · prototype

```
void SRigVMFindInBlueprints::SelectAllItemsHelper(FRigVMSearchResult InItemToSelect)
```

[Разбор связанной реализации](symbols-0740.md#sym-739585)

Комментарий исходника

```
Helper function to select all items
```

<a id="sym-739679"></a>

## SRigVMFindInBlueprints::OnSelectAllAction

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 436 · prototype

```
void SRigVMFindInBlueprints::OnSelectAllAction()
```

[Разбор связанной реализации](symbols-0740.md#sym-739586)

Комментарий исходника

```
Callback when user attempts to select all items in the search results
```

<a id="sym-739680"></a>

## SRigVMFindInBlueprints::OnCopyAction

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 439 · prototype

```
void SRigVMFindInBlueprints::OnCopyAction()
```

[Разбор связанной реализации](symbols-0740.md#sym-739587)

Комментарий исходника

```
Callback when user attempts to copy their selection in the Find-in-Blueprints
```

<a id="sym-739681"></a>

## SRigVMFindInBlueprints::OnOpenGlobalFindResults

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 442 · prototype

```
FReply SRigVMFindInBlueprints::OnOpenGlobalFindResults()
```

[Разбор связанной реализации](symbols-0740.md#sym-739588)

Комментарий исходника

```
Called when the user clicks the global find results button
```

<a id="sym-739682"></a>

## SRigVMFindInBlueprints::OnHostTabClosed

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 445 · prototype

```
void SRigVMFindInBlueprints::OnHostTabClosed(TSharedRef<SDockTab> DockTab)
```

[Разбор связанной реализации](symbols-0740.md#sym-739589)

Комментарий исходника

```
Called when the host tab is closed (if valid)
```

<a id="sym-739683"></a>

## SRigVMFindInBlueprints::OnLockButtonClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 448 · prototype

```
FReply SRigVMFindInBlueprints::OnLockButtonClicked()
```

[Разбор связанной реализации](symbols-0740.md#sym-739590)

Комментарий исходника

```
Called when the lock button is clicked in a global find results tab
```

<a id="sym-739684"></a>

## SRigVMFindInBlueprints::OnGetLockButtonImage

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMFindInBlueprints.h, строка 451 · prototype

```
const FSlateBrush * SRigVMFindInBlueprints::OnGetLockButtonImage() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739591)

Комментарий исходника

```
Returns the image used for the lock button in a global find results tab
```

<a id="sym-739685"></a>

## FRigVMSearchableValueInfo::GetDisplayText

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 34 · function

```
FText FRigVMSearchableValueInfo::GetDisplayText(const TMap<int32,FText> & InLookupTable) const
```

AST · строки 34–73

```
36 Объявляет — FText Result;
37 Если (!DisplayText.IsEmpty() || LookupTableKey == -1)
39   Записывает в Result значение DisplayText
41 Иначе
43   Записывает в Result значение RigVMFindInBlueprintsHelpers::AsFText(LookupTableKey, InLookupTable)
46 Если (Result.IsFromStringTable() && FTextInspector::GetSourceString(Result) == &FStringTableEntry::GetPlaceholderSourceString() && !IsInGameThread())
50   Объявляет — FName TableId;
51   Объявляет — FString Key;
52   Если (FTextInspector::GetTableIdAndKey(Result, TableId, Key) && IStringTableEngineBridge::IsStringTableFromAsset(TableId))
54     Объявляет — TPromise<bool> Promise;
57     Вызывает AsyncTask(ENamedThreads::GameThread, [TableId, &Promise]() { FName ResolvedTableId = TableId; if (IStringTableEngineBridge::CanFindOrLoadStringTableAsset()) { IStringTableEngineBridge::FullyLoadStringTableAsset(ResolvedTableId); // Trigger the asset load } Promise.SetValue(true); // Signal completion })
68     Вызывает Promise.GetFuture().Get()
72 Возвращает Result
```

<a id="sym-739686"></a>

## FRigVMSearchableValueInfo::GetDisplayText::__anon0414869a0102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 58 · function

```
FRigVMSearchableValueInfo::GetDisplayText::__anon0414869a0102()
```

Лямбда AST · строки 58–65

```
57 Захват лямбды — [TableId, &Promise]
59 Объявляет — FName ResolvedTableId = TableId;
60 Если (IStringTableEngineBridge::CanFindOrLoadStringTableAsset())
62   Вызывает IStringTableEngineBridge::FullyLoadStringTableAsset(ResolvedTableId)
64 Вызывает Promise.SetValue(true)
```

<a id="sym-739687"></a>

## FRigVMComponentUniqueDisplay::operator ==

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 78 · function

```
bool FRigVMComponentUniqueDisplay::operator ==(const FRigVMComponentUniqueDisplay & Other)
```

AST · строки 78–82

```
81 Возвращает SearchResult.IsValid() && Other.SearchResult.IsValid() && SearchResult->GetDisplayString().CompareTo(Other.SearchResult->GetDisplayString()) == 0
```

<a id="sym-739688"></a>

## FRigVMImaginaryFiBData::FRigVMImaginaryFiBData

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 89 · function

```
FRigVMImaginaryFiBData::FRigVMImaginaryFiBData(FRigVMImaginaryFiBDataWeakPtr InOuter,TSharedPtr<FJsonObject> InUnparsedJsonObject,TMap<int32,FText> * InLookupTablePtr)
```

AST · строки 89–102

```
90 Инициализирует — : UnparsedJsonObject(InUnparsedJsonObject) , LookupTablePtr(InLookupTablePtr) , Outer(InOuter) , bHasParsedJsonObject(false) , bRequiresInterlockedParsing(false)
97 Объявляет — const FRigVMImaginaryFiBDataSharedPtr OuterPtr = Outer.Pin();
98 Если (OuterPtr.IsValid())
100   Записывает в bRequiresInterlockedParsing значение OuterPtr->bRequiresInterlockedParsing
```

<a id="sym-739689"></a>

## FRigVMImaginaryFiBData::CreateSearchResult

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 104 · function

```
FRigVMSearchResult FRigVMImaginaryFiBData::CreateSearchResult(FRigVMSearchResult InParent) const
```

AST · строки 104–127

```
106 Вызывает CSV_SCOPED_TIMING_STAT(RigVMFindInBlueprint, CreateSearchResult)
108 Объявляет — FRigVMSearchResult ReturnSearchResult = CreateSearchResult_Internal(SearchResultTemplate);
109 Если (ReturnSearchResult.IsValid())
111   Записывает в ReturnSearchResult->Parent значение InParent
113   Если (!FRigVMFindInBlueprintSearchManager::Get().ShouldEnableSearchResultTemplates())
115     Перебор — for (const TPair<RigVMFindInBlueprintsHelpers::FSimpleFTextKeyStorage, FRigVMSearchableValueInfo>& TagsAndValues : ParsedTagsAndValues)
117       Если (TagsAndValues.Value.IsCoreDisplay() || !TagsAndValues.Value.IsSearchable())
119         Объявляет — FText Value = TagsAndValues.Value.GetDisplayText(*LookupTablePtr);
120         Вызывает ReturnSearchResult->ParseSearchInfo(TagsAndValues.Key.Text, Value)
126 Возвращает ReturnSearchResult
```

<a id="sym-739690"></a>

## FRigVMImaginaryFiBData::CreateSearchTree

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 129 · function

```
FRigVMSearchResult FRigVMImaginaryFiBData::CreateSearchTree(FRigVMSearchResult InParentSearchResult,FRigVMImaginaryFiBDataWeakPtr InCurrentPointer,TArray<const FRigVMImaginaryFiBData * > & InValidSearchResults,TMultiMap<const FRigVMImaginaryFiBData *,FRigVMComponentUniqueDisplay> & InMatchingSearchComponents)
```

AST · строки 129–175

```
131 Вызывает CSV_SCOPED_TIMING_STAT(RigVMFindInBlueprint, CreateSearchTree)
132 Вызывает CSV_CUSTOM_STAT(RigVMFindInBlueprint, CreateSearchTreeIterations, 1, ECsvCustomStatOp::Accumulate)
134 Объявляет — FRigVMImaginaryFiBDataSharedPtr CurrentDataPtr = InCurrentPointer.Pin();
135 Если (FRigVMImaginaryFiBData* CurrentData = CurrentDataPtr.Get())
137   Объявляет — FRigVMSearchResult CurrentSearchResult = CurrentData->CreateSearchResult(InParentSearchResult);
138   Объявляет — bool bValidSearchResults = false;
141   Перебор — for (FRigVMImaginaryFiBDataSharedPtr ChildData : CurrentData->ParsedChildData)
143     Объявляет — FRigVMSearchResult Result = CreateSearchTree(CurrentSearchResult, ChildData, InValidSearchResults, InMatchingSearchComponents);
144     Если (Result.IsValid())
146       Записывает в bValidSearchResults значение true
147       Вызывает CurrentSearchResult->Children.Add(Result)
153   Объявляет — const bool bInvalidSearchResultsCategory = CurrentData->IsCategory() && !CurrentData->IsTagAndValueCategory();
154   Если (!bValidSearchResults && !bInvalidSearchResultsCategory && (InValidSearchResults.Find(CurrentData) != INDEX_NONE || InMatchingSearchComponents.Find(CurrentData)))
156     Записывает в bValidSearchResults значение true
159   Если (bValidSearchResults)
161     Объявляет — TArray< FRigVMComponentUniqueDisplay > SearchResultList;
162     Вызывает InMatchingSearchComponents.MultiFind(CurrentData, SearchResultList, true)
163     Вызывает CurrentSearchResult->Children.Reserve(CurrentSearchResult->Children.Num() + SearchResultList.Num())
166     Перебор — for (FRigVMComponentUniqueDisplay& SearchResultWrapper : SearchResultList)
168       Записывает в SearchResultWrapper.SearchResult->Parent значение CurrentSearchResult
169       Вызывает CurrentSearchResult->Children.Add(SearchResultWrapper.SearchResult)
171     Возвращает CurrentSearchResult
174 Возвращает nullptr
```

<a id="sym-739691"></a>

## FRigVMImaginaryFiBData::IsCompatibleWithFilter

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 177 · function

```
bool FRigVMImaginaryFiBData::IsCompatibleWithFilter(ERigVMSearchQueryFilter InSearchQueryFilter) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 177–180

```
179 Возвращает true
```

<a id="sym-739692"></a>

## FRigVMImaginaryFiBData::CanCallFilter

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 182 · function

```
bool FRigVMImaginaryFiBData::CanCallFilter(ERigVMSearchQueryFilter InSearchQueryFilter) const
```

Результат определяет оператор == для левого операнда InSearchQueryFilter и правого операнда ERigVMSearchQueryFilter::RigVMAllFilter.

AST · строки 182–186

```
185 Возвращает InSearchQueryFilter == ERigVMSearchQueryFilter::RigVMAllFilter
```

<a id="sym-739693"></a>

## FRigVMImaginaryFiBData::ParseAllChildData_Internal

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 188 · function

```
void FRigVMImaginaryFiBData::ParseAllChildData_Internal(ERigVMSearchableValueStatus InSearchabilityOverride)
```

AST · строки 188–260

```
190 Если (UnparsedJsonObject.IsValid())
192   Если (InSearchabilityOverride & ERigVMSearchableValueStatus::RigVMSearchable)
194     Объявляет — TSharedPtr< FJsonObject > MetaDataField;
195     Перебор — for (auto MapValues : UnparsedJsonObject->Values)
197       Объявляет — FText KeyText = RigVMFindInBlueprintsHelpers::AsFText(FCString::Atoi(*MapValues.Key), *LookupTablePtr);
198       Если (!KeyText.CompareTo(FRigVMFindInBlueprintSearchTags::FiBMetaDataTag))
200         Записывает в MetaDataField значение MapValues.Value->AsObject()
201         Выходит из ближайшего цикла или switch — break;
205     Если (MetaDataField.IsValid())
207       Объявляет — TSharedPtr<FRigVMFiBMetaData, ESPMode::ThreadSafe> MetaDataFiBInfo = MakeShareable(new FRigVMFiBMetaData(AsShared(), MetaDataField, LookupTablePtr));
208       Вызывает MetaDataFiBInfo->ParseAllChildData_Internal()
210       Если (MetaDataFiBInfo->IsHidden() && MetaDataFiBInfo->IsExplicit())
212         Записывает в InSearchabilityOverride значение ERigVMSearchableValueStatus::RigVMExplicitySearchableHidden
214       Иначе
214         Если (MetaDataFiBInfo->IsExplicit())
216           Записывает в InSearchabilityOverride значение ERigVMSearchableValueStatus::RigVMExplicitySearchable
221   Перебор — for( auto MapValues : UnparsedJsonObject->Values )
223     Объявляет — FText KeyText = RigVMFindInBlueprintsHelpers::AsFText(FCString::Atoi(*MapValues.Key), *LookupTablePtr);
224     Объявляет — TSharedPtr< FJsonValue > JsonValue = MapValues.Value;
226     Если (!KeyText.CompareTo(FRigVMFindInBlueprintSearchTags::FiBMetaDataTag))
229       Переходит к следующей итерации — continue;
231     Если (!TrySpecialHandleJsonValue(KeyText, JsonValue))
233       Объявляет — TArray<FRigVMSearchableValueInfo> ParsedValues;
234       Вызывает ParseJsonValue(KeyText, KeyText, JsonValue, ParsedValues, false, InSearchabilityOverride)
236       Если (FRigVMFindInBlueprintSearchManager::Get().ShouldEnableSearchResultTemplates())
238         Перебор — for (const FRigVMSearchableValueInfo& ParsedValue : ParsedValues)
240           Если (ParsedValue.IsCoreDisplay() || !ParsedValue.IsSearchable())
243             Если (!SearchResultTemplate.IsValid())
245               Объявляет — FRigVMSearchResult NullTemplate;
246               Записывает в SearchResultTemplate значение CreateSearchResult_Internal(NullTemplate)
247               Вызывает check(SearchResultTemplate.IsValid())
251             Вызывает SearchResultTemplate->ParseSearchInfo(KeyText, ParsedValue.GetDisplayText(*LookupTablePtr))
259 Вызывает UnparsedJsonObject.Reset()
```

<a id="sym-739694"></a>

## FRigVMImaginaryFiBData::ParseAllChildData

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 262 · function

```
void FRigVMImaginaryFiBData::ParseAllChildData(ERigVMSearchableValueStatus InSearchabilityOverride)
```

AST · строки 262–282

```
264 Вызывает CSV_SCOPED_TIMING_STAT(RigVMFindInBlueprint, ParseAllChildData)
265 Вызывает CSV_CUSTOM_STAT(RigVMFindInBlueprint, ParseAllChildDataIterations, 1, ECsvCustomStatOp::Accumulate)
267 Если (bRequiresInterlockedParsing)
269   Вызывает ParseChildDataCriticalSection.Lock()
272 Если (!bHasParsedJsonObject)
274   Вызывает ParseAllChildData_Internal(InSearchabilityOverride)
275   Записывает в bHasParsedJsonObject значение true
278 Если (bRequiresInterlockedParsing)
280   Вызывает ParseChildDataCriticalSection.Unlock()
```

<a id="sym-739695"></a>

## FRigVMImaginaryFiBData::ParseJsonValue

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 284 · function

```
void FRigVMImaginaryFiBData::ParseJsonValue(FText InKey,FText InDisplayKey,TSharedPtr<FJsonValue> InJsonValue,TArray<FRigVMSearchableValueInfo> & OutParsedValues,bool bIsInArray,ERigVMSearchableValueStatus InSearchabilityOverride)
```

AST · строки 284–319

```
286 Объявляет — ERigVMSearchableValueStatus SearchabilityStatus = (InSearchabilityOverride == ERigVMSearchableValueStatus::RigVMSearchable)? GetSearchabilityStatus(InKey.ToString()) : InSearchabilityOverride;
287 Если ( InJsonValue->Type == EJson::Array)
289   Объявляет — TSharedPtr< FRigVMCategorySectionHelper, ESPMode::ThreadSafe > ArrayCategory = MakeShareable(new FRigVMCategorySectionHelper(AsShared(), LookupTablePtr, InKey, true));
290   Вызывает ParsedChildData.Add(ArrayCategory)
291   Объявляет — TArray<TSharedPtr< FJsonValue > > ArrayList = InJsonValue->AsArray();
292   Цикл — for( int32 ArrayIdx = 0; ArrayIdx < ArrayList.Num(); ++ArrayIdx)
294     Объявляет — TSharedPtr< FJsonValue > ArrayValue = ArrayList[ArrayIdx];
295     Вызывает ArrayCategory->ParseJsonValue(InKey, FText::FromString(FString::FromInt(ArrayIdx)), ArrayValue, OutParsedValues, /*bIsInArray=*/true, SearchabilityStatus)
298 Иначе
298   Если (InJsonValue->Type == EJson::Object)
300     Объявляет — TSharedPtr< FRigVMCategorySectionHelper, ESPMode::ThreadSafe > SubObjectCategory = MakeShareable(new FRigVMCategorySectionHelper(AsShared(), InJsonValue->AsObject(), LookupTablePtr, InDisplayKey, bIsInArray));
301     Вызывает SubObjectCategory->ParseAllChildData(SearchabilityStatus)
302     Вызывает ParsedChildData.Add(SubObjectCategory)
304   Иначе
306     Объявляет — FRigVMSearchableValueInfo& ParsedValue = OutParsedValues.AddDefaulted_GetRef();
307     Если (InJsonValue->Type == EJson::String)
309       Записывает в ParsedValue значение FRigVMSearchableValueInfo(InDisplayKey, FCString::Atoi(*InJsonValue->AsString()), SearchabilityStatus)
311     Иначе
314       Записывает в ParsedValue значение FRigVMSearchableValueInfo(InDisplayKey, FText::FromString(InJsonValue->AsString()), SearchabilityStatus)
317     Вызывает ParsedTagsAndValues.Add(RigVMFindInBlueprintsHelpers::FSimpleFTextKeyStorage(InKey), ParsedValue)
```

<a id="sym-739696"></a>

## FRigVMImaginaryFiBData::CreateSearchComponentDisplayText

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 321 · function

```
FText FRigVMImaginaryFiBData::CreateSearchComponentDisplayText(FText InKey,FText InValue) const
```

AST · строки 321–327

```
323 Объявляет — FFormatNamedArguments Args;
324 Вызывает Args.Add(TEXT("Key"), InKey)
325 Вызывает Args.Add(TEXT("Value"), InValue)
326 Возвращает FText::Format(LOCTEXT("ExtraSearchInfo", "{Key}: {Value}"), Args)
```

<a id="sym-739697"></a>

## FRigVMImaginaryFiBData::TestBasicStringExpression

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 329 · function

```
bool FRigVMImaginaryFiBData::TestBasicStringExpression(const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode,TMultiMap<const FRigVMImaginaryFiBData *,FRigVMComponentUniqueDisplay> & InOutMatchingSearchComponents) const
```

AST · строки 329–360

```
331 Объявляет — bool bMatchesSearchQuery = false;
332 Перебор — for(const TPair< RigVMFindInBlueprintsHelpers::FSimpleFTextKeyStorage, FRigVMSearchableValueInfo >& ParsedValues : ParsedTagsAndValues )
334   Если (ParsedValues.Value.IsSearchable() && !ParsedValues.Value.IsExplicitSearchable())
336     Объявляет — FText Value = ParsedValues.Value.GetDisplayText(*LookupTablePtr);
337     Объявляет — FString ValueAsString = Value.ToString();
338     Вызывает ValueAsString.ReplaceInline(TEXT(" "), TEXT(""))
339     Объявляет — bool bMatchesSearch = TextFilterUtils::TestBasicStringExpression(MoveTemp(ValueAsString), InValue, InTextComparisonMode) || TextFilterUtils::TestBasicStringExpression(Value.BuildSourceString(), InValue, InTextComparisonMode);
341     Если (bMatchesSearch && !ParsedValues.Value.IsCoreDisplay())
343       Объявляет — FRigVMSearchResult SearchResult = MakeShared<FRigVMFindInBlueprintsResult>(CreateSearchComponentDisplayText(ParsedValues.Value.GetDisplayKey(), Value));
344       Вызывает InOutMatchingSearchComponents.Add(this, FRigVMComponentUniqueDisplay(SearchResult))
347     Обновляет bMatchesSearchQuery операцией |= с bMatchesSearch
351 Перебор — for (const FRigVMImaginaryFiBDataSharedPtr& Child : ParsedChildData)
353   Если (Child->IsTagAndValueCategory())
355     Обновляет bMatchesSearchQuery операцией |= с Child->TestBasicStringExpression(InValue, InTextComparisonMode, InOutMatchingSearchComponents)
359 Возвращает bMatchesSearchQuery
```

<a id="sym-739698"></a>

## FRigVMImaginaryFiBData::TestComplexExpression

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 362 · function

```
bool FRigVMImaginaryFiBData::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode,TMultiMap<const FRigVMImaginaryFiBData *,FRigVMComponentUniqueDisplay> & InOutMatchingSearchComponents) const
```

AST · строки 362–395

```
364 Объявляет — bool bMatchesSearchQuery = false;
365 Перебор — for (const TPair< RigVMFindInBlueprintsHelpers::FSimpleFTextKeyStorage, FRigVMSearchableValueInfo >& TagsValuePair : ParsedTagsAndValues)
367   Если (TagsValuePair.Value.IsSearchable())
369     Если (TagsValuePair.Key.Text.ToString() == InKey.ToString() || TagsValuePair.Key.Text.BuildSourceString() == InKey.ToString())
371       Объявляет — FText Value = TagsValuePair.Value.GetDisplayText(*LookupTablePtr);
372       Объявляет — FString ValueAsString = Value.ToString();
373       Вызывает ValueAsString.ReplaceInline(TEXT(" "), TEXT(""))
374       Объявляет — bool bMatchesSearch = TextFilterUtils::TestComplexExpression(MoveTemp(ValueAsString), InValue, InComparisonOperation, InTextComparisonMode) || TextFilterUtils::TestComplexExpression(Value.BuildSourceString(), InValue, InComparisonOperation, InTextComparisonMode);
376       Если (bMatchesSearch && !TagsValuePair.Value.IsCoreDisplay())
378         Объявляет — FRigVMSearchResult SearchResult = MakeShared<FRigVMFindInBlueprintsResult>(CreateSearchComponentDisplayText(TagsValuePair.Value.GetDisplayKey(), Value));
379         Вызывает InOutMatchingSearchComponents.Add(this, FRigVMComponentUniqueDisplay(SearchResult))
381       Обновляет bMatchesSearchQuery операцией |= с bMatchesSearch
387 Перебор — for (const FRigVMImaginaryFiBDataSharedPtr& Child : ParsedChildData)
389   Если (Child->IsTagAndValueCategory())
391     Обновляет bMatchesSearchQuery операцией |= с Child->TestComplexExpression(InKey, InValue, InComparisonOperation, InTextComparisonMode, InOutMatchingSearchComponents)
394 Возвращает bMatchesSearchQuery
```

<a id="sym-739699"></a>

## FRigVMImaginaryFiBData::GetObject

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 397 · function

```
UObject * FRigVMImaginaryFiBData::GetObject(UBlueprint * InBlueprint) const
```

AST · строки 397–400

```
399 Возвращает CreateSearchResult(nullptr)->GetObject(InBlueprint)
```

<a id="sym-739700"></a>

## FRigVMImaginaryFiBData::DumpParsedObject

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 402 · function

```
void FRigVMImaginaryFiBData::DumpParsedObject(FArchive & Ar,int32 InTreeLevel) const
```

AST · строки 402–434

```
404 Объявляет — FString CommaStr = TEXT(",");
405 Цикл — for (int32 i = 0; i < InTreeLevel; ++i)
407   Вызывает Ar.Serialize(TCHAR_TO_ANSI(*CommaStr), CommaStr.Len())
410 Вызывает DumpParsedObject_Internal(Ar)
412 Перебор — for (const TPair< RigVMFindInBlueprintsHelpers::FSimpleFTextKeyStorage, FRigVMSearchableValueInfo >& TagsValuePair : ParsedTagsAndValues)
414   Объявляет — FText Value = TagsValuePair.Value.GetDisplayText(*LookupTablePtr);
415   Объявляет — FString ValueAsString = Value.ToString();
416   Вызывает ValueAsString.ReplaceInline(TEXT(" "), TEXT(""))
418   Объявляет — FString LineStr = FString::Printf(TEXT(",%s:%s"), *TagsValuePair.Key.Text.ToString(), *ValueAsString);
419   Вызывает Ar.Serialize(TCHAR_TO_ANSI(*LineStr), LineStr.Len())
422 Объявляет — FString NewLine(TEXT("\n"));
423 Вызывает Ar.Serialize(TCHAR_TO_ANSI(*NewLine), NewLine.Len())
425 Перебор — for (const FRigVMImaginaryFiBDataSharedPtr& Child : ParsedChildData)
427   Вызывает Child->DumpParsedObject(Ar, InTreeLevel + 1)
430 Если (InTreeLevel == 0)
432   Вызывает Ar.Serialize(TCHAR_TO_ANSI(*NewLine), NewLine.Len())
```

<a id="sym-739701"></a>

## FRigVMFiBMetaData::FRigVMFiBMetaData

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 439 · function

```
FRigVMFiBMetaData::FRigVMFiBMetaData(FRigVMImaginaryFiBDataWeakPtr InOuter,TSharedPtr<FJsonObject> InUnparsedJsonObject,TMap<int32,FText> * InLookupTablePtr)
```

AST · строки 439–444

```
440 Инициализирует — : FRigVMImaginaryFiBData(InOuter, InUnparsedJsonObject, InLookupTablePtr) , bIsHidden(false) , bIsExplicit(false)
443 Пустое тело функции.
```

<a id="sym-739702"></a>

## FRigVMFiBMetaData::TrySpecialHandleJsonValue

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 446 · function

```
bool FRigVMFiBMetaData::TrySpecialHandleJsonValue(FText InKey,TSharedPtr<FJsonValue> InJsonValue)
```

AST · строки 446–462

```
448 Объявляет — bool bResult = false;
449 Если (InKey.ToString() == FRigVMFiBMD::FiBSearchableExplicitMD)
451   Записывает в bIsExplicit значение true
452   Записывает в bResult значение true
454 Иначе
454   Если (InKey.ToString() == FRigVMFiBMD::FiBSearchableHiddenExplicitMD)
456     Записывает в bIsExplicit значение true
457     Записывает в bIsHidden значение true
458     Записывает в bResult значение true
460 Вызывает ensure(bResult)
461 Возвращает bResult
```

<a id="sym-739703"></a>

## FRigVMCategorySectionHelper::FRigVMCategorySectionHelper

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 467 · function

```
FRigVMCategorySectionHelper::FRigVMCategorySectionHelper(FRigVMImaginaryFiBDataWeakPtr InOuter,TMap<int32,FText> * InLookupTablePtr,FText InCategoryName,bool bInTagAndValueCategory)
```

AST · строки 467–472

```
468 Инициализирует — : FRigVMImaginaryFiBData(InOuter, nullptr, InLookupTablePtr) , CategoryName(InCategoryName) , bIsTagAndValue(bInTagAndValueCategory)
471 Пустое тело функции.
```

<a id="sym-739704"></a>

## FRigVMCategorySectionHelper::FRigVMCategorySectionHelper

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 474 · function

```
FRigVMCategorySectionHelper::FRigVMCategorySectionHelper(FRigVMImaginaryFiBDataWeakPtr InOuter,TSharedPtr<FJsonObject> InUnparsedJsonObject,TMap<int32,FText> * InLookupTablePtr,FText InCategoryName,bool bInTagAndValueCategory)
```

AST · строки 474–479

```
475 Инициализирует — : FRigVMImaginaryFiBData(InOuter, InUnparsedJsonObject, InLookupTablePtr) , CategoryName(InCategoryName) , bIsTagAndValue(bInTagAndValueCategory)
478 Пустое тело функции.
```

<a id="sym-739705"></a>

## FRigVMCategorySectionHelper::FRigVMCategorySectionHelper

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 481 · function

```
FRigVMCategorySectionHelper::FRigVMCategorySectionHelper(FRigVMImaginaryFiBDataWeakPtr InOuter,TSharedPtr<FJsonObject> InUnparsedJsonObject,TMap<int32,FText> * InLookupTablePtr,FText InCategoryName,bool bInTagAndValueCategory,FRigVMCategorySectionHelperCallback InSpecialHandlingCallback)
```

AST · строки 481–488

```
482 Инициализирует — : FRigVMImaginaryFiBData(InOuter, InUnparsedJsonObject, InLookupTablePtr) , SpecialHandlingCallback(InSpecialHandlingCallback) , CategoryName(InCategoryName) , bIsTagAndValue(bInTagAndValueCategory)
486 Пустое тело функции.
```

<a id="sym-739706"></a>

## FRigVMCategorySectionHelper::CanCallFilter

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 490 · function

```
bool FRigVMCategorySectionHelper::CanCallFilter(ERigVMSearchQueryFilter InSearchQueryFilter) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 490–493

```
492 Возвращает true
```

<a id="sym-739707"></a>

## FRigVMCategorySectionHelper::CreateSearchResult_Internal

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 495 · function

```
FRigVMSearchResult FRigVMCategorySectionHelper::CreateSearchResult_Internal(FRigVMSearchResult InTemplate) const
```

AST · строки 495–505

```
497 Если (InTemplate.IsValid())
499   Возвращает MakeShared<FRigVMFindInBlueprintsResult>(*InTemplate)
501 Иначе
503   Возвращает MakeShared<FRigVMFindInBlueprintsResult>(CategoryName)
```

<a id="sym-739708"></a>

## FRigVMCategorySectionHelper::ParseAllChildData_Internal

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 507 · function

```
void FRigVMCategorySectionHelper::ParseAllChildData_Internal(ERigVMSearchableValueStatus InSearchabilityOverride)
```

AST · строки 507–539

```
509 Если (UnparsedJsonObject.IsValid() && SpecialHandlingCallback.IsBound())
511   Вызывает SpecialHandlingCallback.Execute(UnparsedJsonObject, ParsedChildData)
512   Вызывает UnparsedJsonObject.Reset()
514 Иначе
516   Объявляет — bool bHasMetaData = false;
517   Объявляет — bool bHasOneOtherItem = false;
518   Если (UnparsedJsonObject.IsValid() && UnparsedJsonObject->Values.Num() == 2)
520     Перебор — for( auto MapValues : UnparsedJsonObject->Values )
522       Объявляет — FText KeyText = RigVMFindInBlueprintsHelpers::AsFText(FCString::Atoi(*MapValues.Key), *LookupTablePtr);
523       Если (!KeyText.CompareTo(FRigVMFindInBlueprintSearchTags::FiBMetaDataTag))
525         Записывает в bHasMetaData значение true
527       Иначе
529         Записывает в bHasOneOtherItem значение true
534     Обновляет bIsTagAndValue операцией |= с (bHasOneOtherItem && bHasMetaData)
537   Вызывает FRigVMImaginaryFiBData::ParseAllChildData_Internal(InSearchabilityOverride)
```

<a id="sym-739709"></a>

## FRigVMCategorySectionHelper::DumpParsedObject_Internal

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 541 · function

```
void FRigVMCategorySectionHelper::DumpParsedObject_Internal(FArchive & Ar) const
```

AST · строки 541–545

```
543 Объявляет — FString OutputString = FString::Printf(TEXT("FRigVMCategorySectionHelper,CategoryName:%s,IsTagAndValueCategory:%s"), *CategoryName.ToString(), IsTagAndValueCategory() ? TEXT("true") : TEXT("false"));
544 Вызывает Ar.Serialize(TCHAR_TO_ANSI(*OutputString), OutputString.Len())
```

<a id="sym-739710"></a>

## FRigVMImaginaryBlueprint::FRigVMImaginaryBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 550 · function

```
FRigVMImaginaryBlueprint::FRigVMImaginaryBlueprint(const FString & InBlueprintName,const FString & InBlueprintPath,const FString & InBlueprintParentClass,const TArray<FString> & InInterfaces,const FString & InUnparsedStringData,FRigVMSearchDataVersionInfo InVersionInfo)
```

AST · строки 550–569

```
551 Инициализирует — : FRigVMImaginaryFiBData(nullptr) , BlueprintPath(InBlueprintPath)
554 Вызывает ParseToJson(InVersionInfo, InUnparsedStringData)
555 Записывает в LookupTablePtr значение &LookupTable
556 Вызывает ParsedTagsAndValues.Add(RigVMFindInBlueprintsHelpers::FSimpleFTextKeyStorage(FRigVMFindInBlueprintSearchTags::FiB_Name), FRigVMSearchableValueInfo(FRigVMFindInBlueprintSearchTags::FiB_Name, FText::FromString(InBlueprintName), ERigVMSearchableValueStatus::RigVMExplicitySearchable))
557 Вызывает ParsedTagsAndValues.Add(RigVMFindInBlueprintsHelpers::FSimpleFTextKeyStorage(FRigVMFindInBlueprintSearchTags::FiB_Path), FRigVMSearchableValueInfo(FRigVMFindInBlueprintSearchTags::FiB_Path, FText::FromString(InBlueprintPath), ERigVMSearchableValueStatus::RigVMExplicitySearchable))
558 Вызывает ParsedTagsAndValues.Add(RigVMFindInBlueprintsHelpers::FSimpleFTextKeyStorage(FRigVMFindInBlueprintSearchTags::FiB_ParentClass), FRigVMSearchableValueInfo(FRigVMFindInBlueprintSearchTags::FiB_ParentClass, FText::FromString(InBlueprintParentClass), ERigVMSearchableValueStatus::RigVMExplicitySearchable))
560 Объявляет — TSharedPtr< FRigVMCategorySectionHelper, ESPMode::ThreadSafe > InterfaceCategory = MakeShareable(new FRigVMCategorySectionHelper(nullptr, &LookupTable, FRigVMFindInBlueprintSearchTags::FiB_Interfaces, true));
561 Цикл — for( int32 InterfaceIdx = 0; InterfaceIdx < InInterfaces.Num(); ++InterfaceIdx)
563   Объявляет — const FString& Interface = InInterfaces[InterfaceIdx];
564   Объявляет — FText Key = FText::FromString(FString::FromInt(InterfaceIdx));
565   Объявляет — FRigVMSearchableValueInfo Value(Key, FText::FromString(Interface), ERigVMSearchableValueStatus::RigVMExplicitySearchable);
566   Вызывает InterfaceCategory->AddKeyValuePair(FRigVMFindInBlueprintSearchTags::FiB_Interfaces, Value)
568 Вызывает ParsedChildData.Add(InterfaceCategory)
```

<a id="sym-739711"></a>

## FRigVMImaginaryBlueprint::CreateSearchResult_Internal

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 571 · function

```
FRigVMSearchResult FRigVMImaginaryBlueprint::CreateSearchResult_Internal(FRigVMSearchResult InTemplate) const
```

AST · строки 571–581

```
573 Если (InTemplate.IsValid())
575   Возвращает MakeShared<FRigVMFindInBlueprintsResult>(*InTemplate)
577 Иначе
579   Возвращает MakeShared<FRigVMFindInBlueprintsResult>(ParsedTagsAndValues.Find(RigVMFindInBlueprintsHelpers::FSimpleFTextKeyStorage(FRigVMFindInBlueprintSearchTags::FiB_Path))->GetDisplayText(LookupTable))
```

<a id="sym-739712"></a>

## FRigVMImaginaryBlueprint::DumpParsedObject_Internal

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 583 · function

```
void FRigVMImaginaryBlueprint::DumpParsedObject_Internal(FArchive & Ar) const
```

AST · строки 583–587

```
585 Объявляет — FString OutputString = FString::Printf(TEXT("FRigVMImaginaryBlueprint"));
586 Вызывает Ar.Serialize(TCHAR_TO_ANSI(*OutputString), OutputString.Len())
```

<a id="sym-739713"></a>

## FRigVMImaginaryBlueprint::GetBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 589 · function

```
UBlueprint * FRigVMImaginaryBlueprint::GetBlueprint() const
```

AST · строки 589–592

```
591 Возвращает Cast<UBlueprint>(GetObject(nullptr))
```

<a id="sym-739714"></a>

## FRigVMImaginaryBlueprint::IsCompatibleWithFilter

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 594 · function

```
bool FRigVMImaginaryBlueprint::IsCompatibleWithFilter(ERigVMSearchQueryFilter InSearchQueryFilter) const
```

AST · строки 594–597

```
596 Возвращает InSearchQueryFilter == ERigVMSearchQueryFilter::RigVMAllFilter || InSearchQueryFilter == ERigVMSearchQueryFilter::RigVMBlueprintFilter
```

<a id="sym-739715"></a>

## FRigVMImaginaryBlueprint::CanCallFilter

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 599 · function

```
bool FRigVMImaginaryBlueprint::CanCallFilter(ERigVMSearchQueryFilter InSearchQueryFilter) const
```

AST · строки 599–611

```
601 Возвращает InSearchQueryFilter == ERigVMSearchQueryFilter::RigVMNodesFilter || InSearchQueryFilter == ERigVMSearchQueryFilter::RigVMPinsFilter || InSearchQueryFilter == ERigVMSearchQueryFilter::RigVMGraphsFilter || InSearchQueryFilter == ERigVMSearchQueryFilter::RigVMUberGraphsFilter || InSearchQueryFilter == ERigVMSearchQueryFilter::RigVMFunctionsFilter || InSearchQueryFilter == ERigVMSearchQueryFilter::RigVMMacrosFilter || InSearchQueryFilter == ERigVMSearchQueryFilter::RigVMPropertiesFilter || InSearchQueryFilter == ERigVMSearchQueryFilter::RigVMVariablesFilter || InSearchQueryFilter == ERigVMSearchQueryFilter::RigVMComponentsFilter || FRigVMImaginaryFiBData::CanCallFilter(InSearchQueryFilter)
```

<a id="sym-739716"></a>

## FRigVMImaginaryBlueprint::ParseToJson

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 613 · function

```
void FRigVMImaginaryBlueprint::ParseToJson(FRigVMSearchDataVersionInfo InVersionInfo,const FString & UnparsedStringData)
```

AST · строки 613–616

```
615 Записывает в UnparsedJsonObject значение FRigVMFindInBlueprintSearchManager::ConvertJsonStringToObject(InVersionInfo, UnparsedStringData, LookupTable)
```

<a id="sym-739717"></a>

## FRigVMImaginaryBlueprint::TrySpecialHandleJsonValue

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 618 · function

```
bool FRigVMImaginaryBlueprint::TrySpecialHandleJsonValue(FText InKey,TSharedPtr<FJsonValue> InJsonValue)
```

AST · строки 618–671

```
620 Объявляет — bool bResult = false;
622 Если (!InKey.CompareTo(FRigVMFindInBlueprintSearchTags::FiB_Properties))
625   Объявляет — TArray<TSharedPtr< FJsonValue > > PropertyList = InJsonValue->AsArray();
626   Перебор — for( TSharedPtr< FJsonValue > PropertyValue : PropertyList )
628     Вызывает ParsedChildData.Add(MakeShareable(new FRigVMImaginaryProperty(AsShared(), PropertyValue->AsObject(), &LookupTable)))
630   Записывает в bResult значение true
632 Иначе
632   Если (!InKey.CompareTo(FRigVMFindInBlueprintSearchTags::FiB_Functions))
634     Вызывает ParseGraph(InJsonValue, FRigVMFindInBlueprintSearchTags::FiB_Functions.ToString(), GT_Function)
635     Записывает в bResult значение true
637   Иначе
637     Если (!InKey.CompareTo(FRigVMFindInBlueprintSearchTags::FiB_Macros))
639       Вызывает ParseGraph(InJsonValue, FRigVMFindInBlueprintSearchTags::FiB_Macros.ToString(), GT_Macro)
640       Записывает в bResult значение true
642     Иначе
642       Если (!InKey.CompareTo(FRigVMFindInBlueprintSearchTags::FiB_UberGraphs))
644         Вызывает ParseGraph(InJsonValue, FRigVMFindInBlueprintSearchTags::FiB_UberGraphs.ToString(), GT_Ubergraph)
645         Записывает в bResult значение true
647       Иначе
647         Если (!InKey.CompareTo(FRigVMFindInBlueprintSearchTags::FiB_SubGraphs))
649           Вызывает ParseGraph(InJsonValue, FRigVMFindInBlueprintSearchTags::FiB_SubGraphs.ToString(), GT_Ubergraph)
650           Записывает в bResult значение true
652         Иначе
652           Если (!InKey.CompareTo(FRigVMFindInBlueprintSearchTags::FiB_ExtensionGraphs))
654             Вызывает ParseGraph(InJsonValue, FRigVMFindInBlueprintSearchTags::FiB_ExtensionGraphs.ToString(), GT_Ubergraph)
655             Записывает в bResult значение true
657           Иначе
657             Если (!InKey.CompareTo(FRigVMFindInBlueprintSearchTags::FiB_Components))
659               Объявляет — TArray<TSharedPtr< FJsonValue > > ComponentList = InJsonValue->AsArray();
660               Объявляет — TSharedPtr< FJsonObject > ComponentsWrapperObject(new FJsonObject);
661               Вызывает ComponentsWrapperObject->Values.Add(FRigVMFindInBlueprintSearchTags::FiB_Components.ToString(), InJsonValue)
662               Вызывает ParsedChildData.Add(MakeShareable(new FRigVMCategorySectionHelper(AsShared(), ComponentsWrapperObject, &LookupTable, FRigVMFindInBlueprintSearchTags::FiB_Components, false, FRigVMCategorySectionHelper::FRigVMCategorySectionHelperCallback::CreateRaw(this, &FRigVMImaginaryBlueprint::ParseComponents))))
663               Записывает в bResult значение true
666 Если (!bResult)
668   Записывает в bResult значение FRigVMImaginaryFiBData::TrySpecialHandleJsonValue(InKey, InJsonValue)
670 Возвращает bResult
```

<a id="sym-739718"></a>

## FRigVMImaginaryBlueprint::ParseGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 673 · function

```
void FRigVMImaginaryBlueprint::ParseGraph(TSharedPtr<FJsonValue> InJsonValue,FString InCategoryTitle,EGraphType InGraphType)
```

AST · строки 673–680

```
675 Объявляет — TArray<TSharedPtr< FJsonValue > > GraphList = InJsonValue->AsArray();
676 Перебор — for( TSharedPtr< FJsonValue > GraphValue : GraphList )
678   Вызывает ParsedChildData.Add(MakeShareable(new FRigVMImaginaryGraph(AsShared(), GraphValue->AsObject(), &LookupTable, InGraphType)))
```

<a id="sym-739719"></a>

## FRigVMImaginaryBlueprint::ParseComponents

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 682 · function

```
void FRigVMImaginaryBlueprint::ParseComponents(TSharedPtr<FJsonObject> InJsonObject,TArray<FRigVMImaginaryFiBDataSharedPtr> & OutParsedChildData)
```

AST · строки 682–690

```
685 Объявляет — TArray<TSharedPtr< FJsonValue > > ComponentList = InJsonObject->GetArrayField(FRigVMFindInBlueprintSearchTags::FiB_Components.ToString());
686 Перебор — for( TSharedPtr< FJsonValue > ComponentValue : ComponentList )
688   Вызывает OutParsedChildData.Add(MakeShareable(new FRigVMImaginaryComponent(AsShared(), ComponentValue->AsObject(), &LookupTable)))
```

<a id="sym-739720"></a>

## FRigVMImaginaryGraph::FRigVMImaginaryGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 695 · function

```
FRigVMImaginaryGraph::FRigVMImaginaryGraph(FRigVMImaginaryFiBDataWeakPtr InOuter,TSharedPtr<FJsonObject> InUnparsedJsonObject,TMap<int32,FText> * InLookupTablePtr,EGraphType InGraphType)
```

AST · строки 695–699

```
696 Инициализирует — : FRigVMImaginaryFiBData(InOuter, InUnparsedJsonObject, InLookupTablePtr) , GraphType(InGraphType)
698 Пустое тело функции.
```

<a id="sym-739721"></a>

## FRigVMImaginaryGraph::CreateSearchResult_Internal

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 701 · function

```
FRigVMSearchResult FRigVMImaginaryGraph::CreateSearchResult_Internal(FRigVMSearchResult InTemplate) const
```

AST · строки 701–711

```
703 Если (InTemplate.IsValid())
705   Возвращает MakeShared<FRigVMFindInBlueprintsGraph>(*StaticCastSharedPtr<FRigVMFindInBlueprintsGraph>(InTemplate))
707 Иначе
709   Возвращает MakeShared<FRigVMFindInBlueprintsGraph>(GraphType)
```

<a id="sym-739722"></a>

## FRigVMImaginaryGraph::DumpParsedObject_Internal

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 713 · function

```
void FRigVMImaginaryGraph::DumpParsedObject_Internal(FArchive & Ar) const
```

AST · строки 713–717

```
715 Объявляет — FString OutputString = FString::Printf(TEXT("FRigVMImaginaryGraph"));
716 Вызывает Ar.Serialize(TCHAR_TO_ANSI(*OutputString), OutputString.Len())
```

<a id="sym-739723"></a>

## FRigVMImaginaryGraph::IsCompatibleWithFilter

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 719 · function

```
bool FRigVMImaginaryGraph::IsCompatibleWithFilter(ERigVMSearchQueryFilter InSearchQueryFilter) const
```

AST · строки 719–726

```
721 Возвращает InSearchQueryFilter == ERigVMSearchQueryFilter::RigVMAllFilter || InSearchQueryFilter == ERigVMSearchQueryFilter::RigVMGraphsFilter || (GraphType == GT_Ubergraph && InSearchQueryFilter == ERigVMSearchQueryFilter::RigVMUberGraphsFilter) || (GraphType == GT_Function && InSearchQueryFilter == ERigVMSearchQueryFilter::RigVMFunctionsFilter) || (GraphType == GT_Macro && InSearchQueryFilter == ERigVMSearchQueryFilter::RigVMMacrosFilter)
```

<a id="sym-739724"></a>

## FRigVMImaginaryGraph::CanCallFilter

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 728 · function

```
bool FRigVMImaginaryGraph::CanCallFilter(ERigVMSearchQueryFilter InSearchQueryFilter) const
```

AST · строки 728–735

```
730 Возвращает InSearchQueryFilter == ERigVMSearchQueryFilter::RigVMPinsFilter || InSearchQueryFilter == ERigVMSearchQueryFilter::RigVMNodesFilter || (GraphType == GT_Function && InSearchQueryFilter == ERigVMSearchQueryFilter::RigVMPropertiesFilter) || (GraphType == GT_Function && InSearchQueryFilter == ERigVMSearchQueryFilter::RigVMVariablesFilter) || FRigVMImaginaryFiBData::CanCallFilter(InSearchQueryFilter)
```

<a id="sym-739725"></a>

## FRigVMImaginaryGraph::GetSearchabilityStatus

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 737 · function

```
ERigVMSearchableValueStatus FRigVMImaginaryGraph::GetSearchabilityStatus(FString InKey)
```

AST · строки 737–748

```
740 Если (RigVMFindInBlueprintsHelpers::IsTextEqualToString(FRigVMFindInBlueprintSearchTags::FiB_Name, InKey) || RigVMFindInBlueprintsHelpers::IsTextEqualToString(FRigVMFindInBlueprintSearchTags::FiB_NativeName, InKey) )
744   Возвращает ERigVMSearchableValueStatus::RigVMCoreDisplayItem
747 Возвращает ERigVMSearchableValueStatus::RigVMSearchable
```

<a id="sym-739726"></a>

## FRigVMImaginaryGraph::TrySpecialHandleJsonValue

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 750 · function

```
bool FRigVMImaginaryGraph::TrySpecialHandleJsonValue(FText InKey,TSharedPtr<FJsonValue> InJsonValue)
```

AST · строки 750–773

```
752 Если (!InKey.CompareTo(FRigVMFindInBlueprintSearchTags::FiB_Nodes))
754   Объявляет — TArray< TSharedPtr< FJsonValue > > NodeList = InJsonValue->AsArray();
756   Перебор — for( TSharedPtr< FJsonValue > NodeValue : NodeList )
758     Вызывает ParsedChildData.Add(MakeShareable(new FRigVMImaginaryGraphNode(AsShared(), NodeValue->AsObject(), LookupTablePtr)))
760   Возвращает true
762 Иначе
762   Если (!InKey.CompareTo(FRigVMFindInBlueprintSearchTags::FiB_Properties))
765     Объявляет — TArray<TSharedPtr< FJsonValue > > PropertyList = InJsonValue->AsArray();
766     Перебор — for( TSharedPtr< FJsonValue > PropertyValue : PropertyList )
768       Вызывает ParsedChildData.Add(MakeShareable(new FRigVMImaginaryProperty(AsShared(), PropertyValue->AsObject(), LookupTablePtr)))
770     Возвращает true
772 Возвращает false
```

<a id="sym-739727"></a>

## FRigVMImaginaryGraphNode::FRigVMImaginaryGraphNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 778 · function

```
FRigVMImaginaryGraphNode::FRigVMImaginaryGraphNode(FRigVMImaginaryFiBDataWeakPtr InOuter,TSharedPtr<FJsonObject> InUnparsedJsonObject,TMap<int32,FText> * InLookupTablePtr)
```

AST · строки 778–781

```
779 Инициализирует — : FRigVMImaginaryFiBData(InOuter, InUnparsedJsonObject, InLookupTablePtr)
780 Пустое тело функции.
```

<a id="sym-739728"></a>

## FRigVMImaginaryGraphNode::CreateSearchResult_Internal

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 783 · function

```
FRigVMSearchResult FRigVMImaginaryGraphNode::CreateSearchResult_Internal(FRigVMSearchResult InTemplate) const
```

AST · строки 783–793

```
785 Если (InTemplate.IsValid())
787   Возвращает MakeShared<FRigVMFindInBlueprintsGraphNode>(*StaticCastSharedPtr<FRigVMFindInBlueprintsGraphNode>(InTemplate))
789 Иначе
791   Возвращает MakeShared<FRigVMFindInBlueprintsGraphNode>()
```

<a id="sym-739729"></a>

## FRigVMImaginaryGraphNode::DumpParsedObject_Internal

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 795 · function

```
void FRigVMImaginaryGraphNode::DumpParsedObject_Internal(FArchive & Ar) const
```

AST · строки 795–799

```
797 Объявляет — FString OutputString = FString::Printf(TEXT("FRigVMImaginaryGraphNode"));
798 Вызывает Ar.Serialize(TCHAR_TO_ANSI(*OutputString), OutputString.Len())
```

<a id="sym-739730"></a>

## FRigVMImaginaryGraphNode::IsCompatibleWithFilter

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 801 · function

```
bool FRigVMImaginaryGraphNode::IsCompatibleWithFilter(ERigVMSearchQueryFilter InSearchQueryFilter) const
```

AST · строки 801–804

```
803 Возвращает InSearchQueryFilter == ERigVMSearchQueryFilter::RigVMAllFilter || InSearchQueryFilter == ERigVMSearchQueryFilter::RigVMNodesFilter
```

<a id="sym-739731"></a>

## FRigVMImaginaryGraphNode::CanCallFilter

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 806 · function

```
bool FRigVMImaginaryGraphNode::CanCallFilter(ERigVMSearchQueryFilter InSearchQueryFilter) const
```

AST · строки 806–810

```
808 Возвращает InSearchQueryFilter == ERigVMSearchQueryFilter::RigVMPinsFilter || FRigVMImaginaryFiBData::CanCallFilter(InSearchQueryFilter)
```

<a id="sym-739732"></a>

## FRigVMImaginaryGraphNode::GetSearchabilityStatus

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 812 · function

```
ERigVMSearchableValueStatus FRigVMImaginaryGraphNode::GetSearchabilityStatus(FString InKey)
```

AST · строки 812–835

```
815 Если (RigVMFindInBlueprintsHelpers::IsTextEqualToString(FRigVMFindInBlueprintSearchTags::FiB_Name, InKey) || RigVMFindInBlueprintsHelpers::IsTextEqualToString(FRigVMFindInBlueprintSearchTags::FiB_NativeName, InKey) || RigVMFindInBlueprintsHelpers::IsTextEqualToString(FRigVMFindInBlueprintSearchTags::FiB_Comment, InKey) )
820   Возвращает ERigVMSearchableValueStatus::RigVMCoreDisplayItem
822 Иначе
822   Если (RigVMFindInBlueprintsHelpers::IsTextEqualToString(FRigVMFindInBlueprintSearchTags::FiB_Glyph, InKey) || RigVMFindInBlueprintsHelpers::IsTextEqualToString(FRigVMFindInBlueprintSearchTags::FiB_GlyphStyleSet, InKey) || RigVMFindInBlueprintsHelpers::IsTextEqualToString(FRigVMFindInBlueprintSearchTags::FiB_GlyphColor, InKey) || RigVMFindInBlueprintsHelpers::IsTextEqualToString(FRigVMFindInBlueprintSearchTags::FiB_NodeGuid, InKey) )
828     Возвращает ERigVMSearchableValueStatus::RigVMNotSearchable
830   Иначе
830     Если (RigVMFindInBlueprintsHelpers::IsTextEqualToString(FRigVMFindInBlueprintSearchTags::FiB_ClassName, InKey))
832       Возвращает ERigVMSearchableValueStatus::RigVMExplicitySearchable
834 Возвращает ERigVMSearchableValueStatus::RigVMSearchable
```

<a id="sym-739733"></a>

## FRigVMImaginaryGraphNode::TrySpecialHandleJsonValue

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 837 · function

```
bool FRigVMImaginaryGraphNode::TrySpecialHandleJsonValue(FText InKey,TSharedPtr<FJsonValue> InJsonValue)
```

AST · строки 837–856

```
839 Если (!InKey.CompareTo(FRigVMFindInBlueprintSearchTags::FiB_Pins))
841   Объявляет — TArray< TSharedPtr< FJsonValue > > PinsList = InJsonValue->AsArray();
843   Перебор — for( TSharedPtr< FJsonValue > Pin : PinsList )
845     Вызывает ParsedChildData.Add(MakeShareable(new FRigVMImaginaryPin(AsShared(), Pin->AsObject(), LookupTablePtr, SchemaName)))
847   Возвращает true
849 Иначе
849   Если (!InKey.CompareTo(FRigVMFindInBlueprintSearchTags::FiB_SchemaName))
852     Возвращает true
855 Возвращает false
```

<a id="sym-739734"></a>

## FRigVMImaginaryGraphNode::ParseAllChildData_Internal

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 858 · function

```
void FRigVMImaginaryGraphNode::ParseAllChildData_Internal(ERigVMSearchableValueStatus InSearchabilityOverride)
```

AST · строки 858–877

```
860 Если (UnparsedJsonObject.IsValid())
862   Объявляет — TSharedPtr< FJsonObject > JsonObject = UnparsedJsonObject;
864   Перебор — for (auto MapValues : UnparsedJsonObject->Values)
866     Объявляет — FText KeyText = RigVMFindInBlueprintsHelpers::AsFText(FCString::Atoi(*MapValues.Key), *LookupTablePtr);
867     Если (!KeyText.CompareTo(FRigVMFindInBlueprintSearchTags::FiB_SchemaName))
869       Объявляет — TSharedPtr< FJsonValue > SchemaNameValue = MapValues.Value;
870       Записывает в SchemaName значение RigVMFindInBlueprintsHelpers::AsFText(SchemaNameValue, *LookupTablePtr).ToString()
871       Выходит из ближайшего цикла или switch — break;
875   Вызывает FRigVMImaginaryFiBData::ParseAllChildData_Internal(InSearchabilityOverride)
```

<a id="sym-739735"></a>

## FRigVMImaginaryProperty::FRigVMImaginaryProperty

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 882 · function

```
FRigVMImaginaryProperty::FRigVMImaginaryProperty(FRigVMImaginaryFiBDataWeakPtr InOuter,TSharedPtr<FJsonObject> InUnparsedJsonObject,TMap<int32,FText> * InLookupTablePtr)
```

AST · строки 882–885

```
883 Инициализирует — : FRigVMImaginaryFiBData(InOuter, InUnparsedJsonObject, InLookupTablePtr)
884 Пустое тело функции.
```

<a id="sym-739736"></a>

## FRigVMImaginaryProperty::IsCompatibleWithFilter

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 887 · function

```
bool FRigVMImaginaryProperty::IsCompatibleWithFilter(ERigVMSearchQueryFilter InSearchQueryFilter) const
```

AST · строки 887–892

```
889 Возвращает InSearchQueryFilter == ERigVMSearchQueryFilter::RigVMAllFilter || InSearchQueryFilter == ERigVMSearchQueryFilter::RigVMPropertiesFilter || InSearchQueryFilter == ERigVMSearchQueryFilter::RigVMVariablesFilter
```

<a id="sym-739737"></a>

## FRigVMImaginaryProperty::CreateSearchResult_Internal

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 894 · function

```
FRigVMSearchResult FRigVMImaginaryProperty::CreateSearchResult_Internal(FRigVMSearchResult InTemplate) const
```

AST · строки 894–904

```
896 Если (InTemplate.IsValid())
898   Возвращает MakeShared<FRigVMFindInBlueprintsProperty>(*StaticCastSharedPtr<FRigVMFindInBlueprintsProperty>(InTemplate))
900 Иначе
902   Возвращает MakeShared<FRigVMFindInBlueprintsProperty>()
```

<a id="sym-739738"></a>

## FRigVMImaginaryProperty::DumpParsedObject_Internal

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 906 · function

```
void FRigVMImaginaryProperty::DumpParsedObject_Internal(FArchive & Ar) const
```

AST · строки 906–910

```
908 Объявляет — FString OutputString = FString::Printf(TEXT("FRigVMImaginaryProperty"));
909 Вызывает Ar.Serialize(TCHAR_TO_ANSI(*OutputString), OutputString.Len())
```

<a id="sym-739739"></a>

## FRigVMImaginaryProperty::GetSearchabilityStatus

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 912 · function

```
ERigVMSearchableValueStatus FRigVMImaginaryProperty::GetSearchabilityStatus(FString InKey)
```

AST · строки 912–932

```
915 Если (RigVMFindInBlueprintsHelpers::IsTextEqualToString(FRigVMFindInBlueprintSearchTags::FiB_Name, InKey) || RigVMFindInBlueprintsHelpers::IsTextEqualToString(FRigVMFindInBlueprintSearchTags::FiB_NativeName, InKey) )
919   Возвращает ERigVMSearchableValueStatus::RigVMCoreDisplayItem
921 Иначе
921   Если (RigVMFindInBlueprintsHelpers::IsTextEqualToString(FRigVMFindInBlueprintSearchTags::FiB_PinCategory, InKey) || RigVMFindInBlueprintsHelpers::IsTextEqualToString(FRigVMFindInBlueprintSearchTags::FiB_PinSubCategory, InKey) || RigVMFindInBlueprintsHelpers::IsTextEqualToString(FRigVMFindInBlueprintSearchTags::FiB_ObjectClass, InKey) || RigVMFindInBlueprintsHelpers::IsTextEqualToString(FRigVMFindInBlueprintSearchTags::FiB_IsArray, InKey) || RigVMFindInBlueprintsHelpers::IsTextEqualToString(FRigVMFindInBlueprintSearchTags::FiB_IsReference, InKey) || RigVMFindInBlueprintsHelpers::IsTextEqualToString(FRigVMFindInBlueprintSearchTags::FiB_IsSCSComponent, InKey) )
929     Возвращает ERigVMSearchableValueStatus::RigVMExplicitySearchableHidden
931 Возвращает ERigVMSearchableValueStatus::RigVMSearchable
```

<a id="sym-739740"></a>

## FRigVMImaginaryComponent::FRigVMImaginaryComponent

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 937 · function

```
FRigVMImaginaryComponent::FRigVMImaginaryComponent(FRigVMImaginaryFiBDataWeakPtr InOuter,TSharedPtr<FJsonObject> InUnparsedJsonObject,TMap<int32,FText> * InLookupTablePtr)
```

AST · строки 937–940

```
938 Инициализирует — : FRigVMImaginaryProperty(InOuter, InUnparsedJsonObject, InLookupTablePtr)
939 Пустое тело функции.
```

<a id="sym-739741"></a>

## FRigVMImaginaryComponent::IsCompatibleWithFilter

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 942 · function

```
bool FRigVMImaginaryComponent::IsCompatibleWithFilter(ERigVMSearchQueryFilter InSearchQueryFilter) const
```

AST · строки 942–945

```
944 Возвращает FRigVMImaginaryProperty::IsCompatibleWithFilter(InSearchQueryFilter) || InSearchQueryFilter == ERigVMSearchQueryFilter::RigVMComponentsFilter
```

<a id="sym-739742"></a>

## FRigVMImaginaryPin::FRigVMImaginaryPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 950 · function

```
FRigVMImaginaryPin::FRigVMImaginaryPin(FRigVMImaginaryFiBDataWeakPtr InOuter,TSharedPtr<FJsonObject> InUnparsedJsonObject,TMap<int32,FText> * InLookupTablePtr,FString InSchemaName)
```

AST · строки 950–954

```
951 Инициализирует — : FRigVMImaginaryFiBData(InOuter, InUnparsedJsonObject, InLookupTablePtr) , SchemaName(InSchemaName)
953 Пустое тело функции.
```

<a id="sym-739743"></a>

## FRigVMImaginaryPin::IsCompatibleWithFilter

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 956 · function

```
bool FRigVMImaginaryPin::IsCompatibleWithFilter(ERigVMSearchQueryFilter InSearchQueryFilter) const
```

AST · строки 956–959

```
958 Возвращает InSearchQueryFilter == ERigVMSearchQueryFilter::RigVMAllFilter || InSearchQueryFilter == ERigVMSearchQueryFilter::RigVMPinsFilter
```

<a id="sym-739744"></a>

## FRigVMImaginaryPin::CreateSearchResult_Internal

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 961 · function

```
FRigVMSearchResult FRigVMImaginaryPin::CreateSearchResult_Internal(FRigVMSearchResult InTemplate) const
```

AST · строки 961–971

```
963 Если (InTemplate.IsValid())
965   Возвращает MakeShared<FRigVMFindInBlueprintsPin>(*StaticCastSharedPtr<FRigVMFindInBlueprintsPin>(InTemplate))
967 Иначе
969   Возвращает MakeShared<FRigVMFindInBlueprintsPin>(SchemaName)
```

<a id="sym-739745"></a>

## FRigVMImaginaryPin::DumpParsedObject_Internal

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 973 · function

```
void FRigVMImaginaryPin::DumpParsedObject_Internal(FArchive & Ar) const
```

AST · строки 973–977

```
975 Объявляет — FString OutputString = FString::Printf(TEXT("FRigVMImaginaryPin"));
976 Вызывает Ar.Serialize(TCHAR_TO_ANSI(*OutputString), OutputString.Len())
```

<a id="sym-739746"></a>

## FRigVMImaginaryPin::GetSearchabilityStatus

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 979 · function

```
ERigVMSearchableValueStatus FRigVMImaginaryPin::GetSearchabilityStatus(FString InKey)
```

AST · строки 979–998

```
981 Если (RigVMFindInBlueprintsHelpers::IsTextEqualToString(FRigVMFindInBlueprintSearchTags::FiB_Name, InKey) || RigVMFindInBlueprintsHelpers::IsTextEqualToString(FRigVMFindInBlueprintSearchTags::FiB_NativeName, InKey) )
985   Возвращает ERigVMSearchableValueStatus::RigVMCoreDisplayItem
987 Иначе
987   Если (RigVMFindInBlueprintsHelpers::IsTextEqualToString(FRigVMFindInBlueprintSearchTags::FiB_PinCategory, InKey) || RigVMFindInBlueprintsHelpers::IsTextEqualToString(FRigVMFindInBlueprintSearchTags::FiB_PinSubCategory, InKey) || RigVMFindInBlueprintsHelpers::IsTextEqualToString(FRigVMFindInBlueprintSearchTags::FiB_ObjectClass, InKey) || RigVMFindInBlueprintsHelpers::IsTextEqualToString(FRigVMFindInBlueprintSearchTags::FiB_IsArray, InKey) || RigVMFindInBlueprintsHelpers::IsTextEqualToString(FRigVMFindInBlueprintSearchTags::FiB_IsReference, InKey) || RigVMFindInBlueprintsHelpers::IsTextEqualToString(FRigVMFindInBlueprintSearchTags::FiB_IsSCSComponent, InKey) )
995     Возвращает ERigVMSearchableValueStatus::RigVMExplicitySearchableHidden
997 Возвращает ERigVMSearchableValueStatus::RigVMSearchable
```

<a id="sym-739747"></a>

## FRigVMImaginaryPin::TrySpecialHandleJsonValue

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.cpp, строка 1000 · function

```
bool FRigVMImaginaryPin::TrySpecialHandleJsonValue(FText InKey,TSharedPtr<FJsonValue> InJsonValue)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1000–1003

```
1002 Возвращает false
```

<a id="sym-739748"></a>

## FRigVMSearchableValueInfo::FRigVMSearchableValueInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 47 · function

```
FRigVMSearchableValueInfo::FRigVMSearchableValueInfo()
```

AST · строки 47–51

```
48 Инициализирует — : SearchableValueStatus(ERigVMSearchableValueStatus::RigVMNotSearchable) , LookupTableKey(-1)
50 Пустое тело функции.
```

<a id="sym-739749"></a>

## FRigVMSearchableValueInfo::FRigVMSearchableValueInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 53 · function

```
FRigVMSearchableValueInfo::FRigVMSearchableValueInfo(FText InDisplayKey,int32 InLookUpTableKey)
```

AST · строки 53–58

```
54 Инициализирует — : SearchableValueStatus(ERigVMSearchableValueStatus::RigVMSearchable) , DisplayKey(InDisplayKey) , LookupTableKey(InLookUpTableKey)
57 Пустое тело функции.
```

<a id="sym-739750"></a>

## FRigVMSearchableValueInfo::FRigVMSearchableValueInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 60 · function

```
FRigVMSearchableValueInfo::FRigVMSearchableValueInfo(FText InDisplayKey,FText InDisplayText)
```

AST · строки 60–66

```
61 Инициализирует — : SearchableValueStatus(ERigVMSearchableValueStatus::RigVMSearchable) , DisplayKey(InDisplayKey) , LookupTableKey(-1) , DisplayText(InDisplayText)
65 Пустое тело функции.
```

<a id="sym-739751"></a>

## FRigVMSearchableValueInfo::FRigVMSearchableValueInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 68 · function

```
FRigVMSearchableValueInfo::FRigVMSearchableValueInfo(FText InDisplayKey,int32 InLookUpTableKey,ERigVMSearchableValueStatus InSearchableValueStatus)
```

AST · строки 68–73

```
69 Инициализирует — : SearchableValueStatus(InSearchableValueStatus) , DisplayKey(InDisplayKey) , LookupTableKey(InLookUpTableKey)
72 Пустое тело функции.
```

<a id="sym-739752"></a>

## FRigVMSearchableValueInfo::FRigVMSearchableValueInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 75 · function

```
FRigVMSearchableValueInfo::FRigVMSearchableValueInfo(FText InDisplayKey,FText InDisplayText,ERigVMSearchableValueStatus InSearchableValueStatus)
```

AST · строки 75–81

```
76 Инициализирует — : SearchableValueStatus(InSearchableValueStatus) , DisplayKey(InDisplayKey) , LookupTableKey(-1) , DisplayText(InDisplayText)
80 Пустое тело функции.
```

<a id="sym-739753"></a>

## FRigVMSearchableValueInfo::IsSearchable

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 84 · function

```
bool FRigVMSearchableValueInfo::IsSearchable() const
```

AST · строки 84–84

```
84 Возвращает (SearchableValueStatus & ERigVMSearchableValueStatus::RigVMSearchable) != 0
```

<a id="sym-739754"></a>

## FRigVMSearchableValueInfo::IsCoreDisplay

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 87 · function

```
bool FRigVMSearchableValueInfo::IsCoreDisplay() const
```

AST · строки 87–87

```
87 Возвращает (SearchableValueStatus & ERigVMSearchableValueStatus::RigVMCoreDisplayItem) == ERigVMSearchableValueStatus::RigVMCoreDisplayItem
```

<a id="sym-739755"></a>

## FRigVMSearchableValueInfo::IsExplicitSearchable

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 90 · function

```
bool FRigVMSearchableValueInfo::IsExplicitSearchable() const
```

AST · строки 90–90

```
90 Возвращает (SearchableValueStatus & ERigVMSearchableValueStatus::RigVMExplicitySearchable) == ERigVMSearchableValueStatus::RigVMExplicitySearchable
```

<a id="sym-739756"></a>

## FRigVMSearchableValueInfo::GetDisplayText

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 93 · prototype

```
FText FRigVMSearchableValueInfo::GetDisplayText(const TMap<int32,FText> & InLookupTable) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739685)

Комментарий исходника

```
Returns the display text to use for this item
```

<a id="sym-739757"></a>

## FRigVMSearchableValueInfo::GetDisplayKey

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 96 · function

```
FText FRigVMSearchableValueInfo::GetDisplayKey() const
```

AST · строки 96–99

```
98 Возвращает DisplayKey
```

<a id="sym-739758"></a>

## FRigVMComponentUniqueDisplay::FRigVMComponentUniqueDisplay

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 118 · function

```
FRigVMComponentUniqueDisplay::FRigVMComponentUniqueDisplay(FRigVMSearchResult InSearchResult)
```

AST · строки 118–120

```
119 Инициализирует — : SearchResult(InSearchResult)
120 Пустое тело функции.
```

<a id="sym-739759"></a>

## FRigVMComponentUniqueDisplay::operator ==

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 122 · prototype

```
bool FRigVMComponentUniqueDisplay::operator ==(const FRigVMComponentUniqueDisplay & Other)
```

[Разбор связанной реализации](symbols-0740.md#sym-739687)

<a id="sym-739760"></a>

## FRigVMImaginaryFiBData::FRigVMImaginaryFiBData

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 131 · prototype

```
FRigVMImaginaryFiBData::FRigVMImaginaryFiBData(FRigVMImaginaryFiBDataWeakPtr InOuter,TSharedPtr<FJsonObject> InUnparsedJsonObject=TSharedPtr<FJsonObject> (),TMap<int32,FText> * InLookupTablePtr=nullptr)
```

[Разбор связанной реализации](symbols-0740.md#sym-739688)

<a id="sym-739761"></a>

## FRigVMImaginaryFiBData::TestBasicStringExpression

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 135 · function

```
bool FRigVMImaginaryFiBData::TestBasicStringExpression(const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 135–135

```
135 Вызывает ensure(0)
135 Возвращает false
```

<a id="sym-739762"></a>

## FRigVMImaginaryFiBData::TestComplexExpression

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 136 · function

```
bool FRigVMImaginaryFiBData::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 136–136

```
136 Вызывает ensure(0)
136 Возвращает false
```

<a id="sym-739763"></a>

## FRigVMImaginaryFiBData::IsCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 140 · function

```
bool FRigVMImaginaryFiBData::IsCategory() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 140–140

```
140 Возвращает false
```

<a id="sym-739764"></a>

## FRigVMImaginaryFiBData::IsTagAndValueCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 143 · function

```
bool FRigVMImaginaryFiBData::IsTagAndValueCategory() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 143–143

```
143 Возвращает false
```

<a id="sym-739765"></a>

## FRigVMImaginaryFiBData::IsCompatibleWithFilter

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 146 · prototype

```
bool FRigVMImaginaryFiBData::IsCompatibleWithFilter(ERigVMSearchQueryFilter InSearchQueryFilter) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739691)

Комментарий исходника

```
Checks if the filter is compatible with the current object, returns TRUE by default
```

<a id="sym-739766"></a>

## FRigVMImaginaryFiBData::CanCallFilter

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 149 · prototype

```
bool FRigVMImaginaryFiBData::CanCallFilter(ERigVMSearchQueryFilter InSearchQueryFilter) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739692)

Комментарий исходника

```
Checks if the filter can call functions for the passed filter, returns FALSE by default if the filter is not the AllFilter
```

<a id="sym-739767"></a>

## FRigVMImaginaryFiBData::ParseAllChildData

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 152 · prototype

```
void FRigVMImaginaryFiBData::ParseAllChildData(ERigVMSearchableValueStatus InSearchabilityOverride=ERigVMSearchableValueStatus::RigVMSearchable)
```

[Разбор связанной реализации](symbols-0740.md#sym-739694)

Комментарий исходника

```
Parses, in a thread-safe manner, all child data, non-recursively, so children will be left in an unparsed Json state
```

<a id="sym-739768"></a>

## FRigVMImaginaryFiBData::TestBasicStringExpression

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 155 · prototype

```
bool FRigVMImaginaryFiBData::TestBasicStringExpression(const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode,TMultiMap<const FRigVMImaginaryFiBData *,FRigVMComponentUniqueDisplay> & InOutMatchingSearchComponents) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739697)

Комментарий исходника

```
Test the given value against the strings extracted from the current item. Will return the matching search components if any (can return TRUE without having any if the search components are hidden)
```

<a id="sym-739769"></a>

## FRigVMImaginaryFiBData::TestComplexExpression

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 158 · prototype

```
bool FRigVMImaginaryFiBData::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode,TMultiMap<const FRigVMImaginaryFiBData *,FRigVMComponentUniqueDisplay> & InOutMatchingSearchComponents) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739698)

Комментарий исходника

```
Perform a complex expression test for the current item. Will return the matching search components if any (can return TRUE without having any if the search components are hidden)
```

<a id="sym-739770"></a>

## FRigVMImaginaryFiBData::GetObject

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 161 · prototype

```
UObject * FRigVMImaginaryFiBData::GetObject(UBlueprint * InBlueprint) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739699)

Комментарий исходника

```
Returns the UObject represented by this Imaginary data give the UBlueprint owner.
```

<a id="sym-739771"></a>

## FRigVMImaginaryFiBData::GetBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 164 · function

```
UBlueprint * FRigVMImaginaryFiBData::GetBlueprint() const
```

AST · строки 164–171

```
166 Если (Outer.IsValid())
168   Возвращает Outer.Pin()->GetBlueprint()
170 Возвращает nullptr
```

<a id="sym-739772"></a>

## FRigVMImaginaryFiBData::CreateSearchResult

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 174 · prototype

```
FRigVMSearchResult FRigVMImaginaryFiBData::CreateSearchResult(FRigVMSearchResult InParent) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739689)

Комментарий исходника

```
Requests internal creation of the search result and properly initializes the visual representation of the result
```

<a id="sym-739773"></a>

## FRigVMImaginaryFiBData::GetAllParsedChildData

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 177 · function

```
const TArray<FRigVMImaginaryFiBDataSharedPtr> & FRigVMImaginaryFiBData::GetAllParsedChildData() const
```

Границы Ctags · строки 177–180

```
179 Возвращает ParsedChildData
```

<a id="sym-739774"></a>

## FRigVMImaginaryFiBData::AddKeyValuePair

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 183 · function

```
void FRigVMImaginaryFiBData::AddKeyValuePair(FText InKey,FRigVMSearchableValueInfo & InValue)
```

AST · строки 183–186

```
185 Вызывает ParsedTagsAndValues.Add(RigVMFindInBlueprintsHelpers::FSimpleFTextKeyStorage(InKey), InValue)
```

<a id="sym-739775"></a>

## FRigVMImaginaryFiBData::GetOuter

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 189 · function

```
FRigVMImaginaryFiBDataWeakPtr FRigVMImaginaryFiBData::GetOuter() const
```

AST · строки 189–192

```
191 Возвращает Outer
```

<a id="sym-739776"></a>

## FRigVMImaginaryFiBData::EnableInterlockedParsing

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 195 · function

```
void FRigVMImaginaryFiBData::EnableInterlockedParsing()
```

Выполняет присваивание bRequiresInterlockedParsing из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 195–198

```
197 Записывает в bRequiresInterlockedParsing значение true
```

<a id="sym-739777"></a>

## FRigVMImaginaryFiBData::DumpParsedObject

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 201 · prototype

```
void FRigVMImaginaryFiBData::DumpParsedObject(FArchive & Ar,int32 InTreeLevel=0) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739700)

Комментарий исходника

```
Dumps the parsed object (including all children) to the given archive
```

<a id="sym-739778"></a>

## FRigVMImaginaryFiBData::CreateSearchTree

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 204 · prototype

```
FRigVMSearchResult FRigVMImaginaryFiBData::CreateSearchTree(FRigVMSearchResult InParentSearchResult,FRigVMImaginaryFiBDataWeakPtr InCurrentPointer,TArray<const FRigVMImaginaryFiBData * > & InValidSearchResults,TMultiMap<const FRigVMImaginaryFiBData *,FRigVMComponentUniqueDisplay> & InMatchingSearchComponents)
```

[Разбор связанной реализации](symbols-0740.md#sym-739690)

Комментарий исходника

```
Builds a SearchTree ready to be displayed in the Find-in-Blueprints window
```

<a id="sym-739779"></a>

## FRigVMImaginaryFiBData::TrySpecialHandleJsonValue

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 214 · function

```
bool FRigVMImaginaryFiBData::TrySpecialHandleJsonValue(FText InKey,TSharedPtr<FJsonValue> InJsonValue)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 214–214

```
214 Возвращает false
```

<a id="sym-739780"></a>

## FRigVMImaginaryFiBData::GetSearchabilityStatus

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 217 · function

```
ERigVMSearchableValueStatus FRigVMImaginaryFiBData::GetSearchabilityStatus(FString InKey)
```

AST · строки 217–217

```
217 Возвращает ERigVMSearchableValueStatus::RigVMSearchable
```

<a id="sym-739781"></a>

## FRigVMImaginaryFiBData::CreateSearchResult_Internal

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 220 · prototype

```
FRigVMSearchResult FRigVMImaginaryFiBData::CreateSearchResult_Internal(FRigVMSearchResult InTemplate) const
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-739782"></a>

## FRigVMImaginaryFiBData::CreateSearchComponentDisplayText

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 223 · prototype

```
FText FRigVMImaginaryFiBData::CreateSearchComponentDisplayText(FText InKey,FText InValue) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739696)

Комментарий исходника

```
Creates a display string for this item in search results
```

<a id="sym-739783"></a>

## FRigVMImaginaryFiBData::ParseJsonValue

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 226 · prototype

```
void FRigVMImaginaryFiBData::ParseJsonValue(FText InKey,FText InDisplayKey,TSharedPtr<FJsonValue> InJsonValue,TArray<FRigVMSearchableValueInfo> & OutParsedValues,bool bIsInArray=false,ERigVMSearchableValueStatus InSearchabilityOverride=ERigVMSearchableValueStatus::RigVMSearchable)
```

[Разбор связанной реализации](symbols-0740.md#sym-739695)

Комментарий исходника

```
Helper function for parsing Json values into usable properties
```

<a id="sym-739784"></a>

## FRigVMImaginaryFiBData::ParseAllChildData_Internal

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 229 · prototype

```
void FRigVMImaginaryFiBData::ParseAllChildData_Internal(ERigVMSearchableValueStatus InSearchabilityOverride=ERigVMSearchableValueStatus::RigVMSearchable)
```

[Разбор связанной реализации](symbols-0740.md#sym-739693)

Комментарий исходника

```
Internal version of the ParseAllChildData function, handles the bulk of the work
```

<a id="sym-739785"></a>

## FRigVMImaginaryFiBData::DumpParsedObject_Internal

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 232 · function

```
void FRigVMImaginaryFiBData::DumpParsedObject_Internal(FArchive & Ar) const
```

AST · строки 232–232

```
232 Пустое тело функции.
```

<a id="sym-739786"></a>

## FRigVMFiBMetaData::FRigVMFiBMetaData

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 267 · prototype

```
FRigVMFiBMetaData::FRigVMFiBMetaData(FRigVMImaginaryFiBDataWeakPtr InOuter,TSharedPtr<FJsonObject> InUnparsedJsonObject,TMap<int32,FText> * InLookupTablePtr)
```

[Разбор связанной реализации](symbols-0740.md#sym-739701)

<a id="sym-739787"></a>

## FRigVMFiBMetaData::IsHidden

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 270 · function

```
bool FRigVMFiBMetaData::IsHidden() const
```

AST · строки 270–275

```
273 Вызывает ensure(!bIsHidden || (bIsHidden && bIsExplicit))
274 Возвращает bIsHidden
```

<a id="sym-739788"></a>

## FRigVMFiBMetaData::IsExplicit

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 278 · function

```
bool FRigVMFiBMetaData::IsExplicit() const
```

AST · строки 278–281

```
280 Возвращает bIsExplicit
```

<a id="sym-739789"></a>

## FRigVMFiBMetaData::TrySpecialHandleJsonValue

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 285 · prototype

```
bool FRigVMFiBMetaData::TrySpecialHandleJsonValue(FText InKey,TSharedPtr<FJsonValue> InJsonValue)
```

[Разбор связанной реализации](symbols-0740.md#sym-739702)

Комментарий исходника

```
FRigVMImaginaryFiBData Interface
```

<a id="sym-739790"></a>

## FRigVMFiBMetaData::CreateSearchResult_Internal

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 286 · function

```
FRigVMSearchResult FRigVMFiBMetaData::CreateSearchResult_Internal(FRigVMSearchResult InTemplate) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 286–289

```
288 Возвращает nullptr
```

<a id="sym-739791"></a>

## FRigVMCategorySectionHelper::DECLARE_DELEGATE_TwoParams

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 304 · prototype

```
FRigVMCategorySectionHelper::DECLARE_DELEGATE_TwoParams(FRigVMCategorySectionHelperCallback,TSharedPtr<FJsonObject>,TArray<FRigVMImaginaryFiBDataSharedPtr> &)
```

Явное объявление · строки 304–304

```
Объявляет одноадресный делегат. Аргументы объявления — (FRigVMCategorySectionHelperCallback,TSharedPtr<FJsonObject>,TArray<FRigVMImaginaryFiBDataSharedPtr> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-739792"></a>

## FRigVMCategorySectionHelper::FRigVMCategorySectionHelper

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 306 · prototype

```
FRigVMCategorySectionHelper::FRigVMCategorySectionHelper(FRigVMImaginaryFiBDataWeakPtr InOuter,TMap<int32,FText> * InLookupTablePtr,FText InCategoryName,bool bInTagAndValueCategory)
```

[Разбор связанной реализации](symbols-0740.md#sym-739703)

<a id="sym-739793"></a>

## FRigVMCategorySectionHelper::FRigVMCategorySectionHelper

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 307 · prototype

```
FRigVMCategorySectionHelper::FRigVMCategorySectionHelper(FRigVMImaginaryFiBDataWeakPtr InOuter,TSharedPtr<FJsonObject> InUnparsedJsonObject,TMap<int32,FText> * InLookupTablePtr,FText InCategoryName,bool bInTagAndValueCategory)
```

[Разбор связанной реализации](symbols-0740.md#sym-739704)

<a id="sym-739794"></a>

## FRigVMCategorySectionHelper::FRigVMCategorySectionHelper

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 308 · prototype

```
FRigVMCategorySectionHelper::FRigVMCategorySectionHelper(FRigVMImaginaryFiBDataWeakPtr InOuter,TSharedPtr<FJsonObject> InUnparsedJsonObject,TMap<int32,FText> * InLookupTablePtr,FText InCategoryName,bool bInTagAndValueCategory,FRigVMCategorySectionHelperCallback InSpecialHandlingCallback)
```

[Разбор связанной реализации](symbols-0740.md#sym-739705)

<a id="sym-739795"></a>

## FRigVMCategorySectionHelper::IsCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 311 · function

```
bool FRigVMCategorySectionHelper::IsCategory() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 311–311

```
311 Возвращает true
```

<a id="sym-739796"></a>

## FRigVMCategorySectionHelper::IsTagAndValueCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 312 · function

```
bool FRigVMCategorySectionHelper::IsTagAndValueCategory() const
```

AST · строки 312–312

```
312 Возвращает bIsTagAndValue
```

<a id="sym-739797"></a>

## FRigVMCategorySectionHelper::CanCallFilter

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 313 · prototype

```
bool FRigVMCategorySectionHelper::CanCallFilter(ERigVMSearchQueryFilter InSearchQueryFilter) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739706)

<a id="sym-739798"></a>

## FRigVMCategorySectionHelper::GetCategoryFunctionName

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 317 · function

```
FString FRigVMCategorySectionHelper::GetCategoryFunctionName() const
```

Возвращает результат CategoryName.BuildSourceString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–320

```
319 Возвращает CategoryName.BuildSourceString()
```

<a id="sym-739799"></a>

## FRigVMCategorySectionHelper::CreateSearchResult_Internal

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 324 · prototype

```
FRigVMSearchResult FRigVMCategorySectionHelper::CreateSearchResult_Internal(FRigVMSearchResult InTemplate) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739707)

Комментарий исходника

```
FRigVMImaginaryFiBData Interface
```

<a id="sym-739800"></a>

## FRigVMCategorySectionHelper::ParseAllChildData_Internal

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 325 · prototype

```
void FRigVMCategorySectionHelper::ParseAllChildData_Internal(ERigVMSearchableValueStatus InSearchabilityOverride)
```

[Разбор связанной реализации](symbols-0740.md#sym-739708)

<a id="sym-739801"></a>

## FRigVMCategorySectionHelper::DumpParsedObject_Internal

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 326 · prototype

```
void FRigVMCategorySectionHelper::DumpParsedObject_Internal(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739709)

<a id="sym-739802"></a>

## FRigVMImaginaryBlueprint::FRigVMImaginaryBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 344 · prototype

```
FRigVMImaginaryBlueprint::FRigVMImaginaryBlueprint(const FString & InBlueprintName,const FString & InBlueprintPath,const FString & InBlueprintParentClass,const TArray<FString> & InInterfaces,const FString & InUnparsedStringData,FRigVMSearchDataVersionInfo InVersionInfo)
```

[Разбор связанной реализации](symbols-0740.md#sym-739710)

<a id="sym-739803"></a>

## FRigVMImaginaryBlueprint::IsCompatibleWithFilter

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 347 · prototype

```
bool FRigVMImaginaryBlueprint::IsCompatibleWithFilter(ERigVMSearchQueryFilter InSearchQueryFilter) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739714)

Комментарий исходника

```
FRigVMImaginaryFiBData Interface
```

<a id="sym-739804"></a>

## FRigVMImaginaryBlueprint::CanCallFilter

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 348 · prototype

```
bool FRigVMImaginaryBlueprint::CanCallFilter(ERigVMSearchQueryFilter InSearchQueryFilter) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739715)

<a id="sym-739805"></a>

## FRigVMImaginaryBlueprint::GetBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 349 · prototype

```
UBlueprint * FRigVMImaginaryBlueprint::GetBlueprint() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739713)

<a id="sym-739806"></a>

## FRigVMImaginaryBlueprint::TrySpecialHandleJsonValue

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 354 · prototype

```
bool FRigVMImaginaryBlueprint::TrySpecialHandleJsonValue(FText InKey,TSharedPtr<FJsonValue> InJsonValue)
```

[Разбор связанной реализации](symbols-0740.md#sym-739717)

Комментарий исходника

```
FRigVMImaginaryFiBData Interface
```

<a id="sym-739807"></a>

## FRigVMImaginaryBlueprint::CreateSearchResult_Internal

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 355 · prototype

```
FRigVMSearchResult FRigVMImaginaryBlueprint::CreateSearchResult_Internal(FRigVMSearchResult InTemplate) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739711)

<a id="sym-739808"></a>

## FRigVMImaginaryBlueprint::DumpParsedObject_Internal

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 356 · prototype

```
void FRigVMImaginaryBlueprint::DumpParsedObject_Internal(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739712)

<a id="sym-739809"></a>

## FRigVMImaginaryBlueprint::ParseGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 360 · prototype

```
void FRigVMImaginaryBlueprint::ParseGraph(TSharedPtr<FJsonValue> InJsonValue,FString InCategoryTitle,EGraphType InGraphType)
```

[Разбор связанной реализации](symbols-0740.md#sym-739718)

Комментарий исходника

```
Helper function to parse an array of Json Object representing graphs
```

<a id="sym-739810"></a>

## FRigVMImaginaryBlueprint::ParseComponents

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 363 · prototype

```
void FRigVMImaginaryBlueprint::ParseComponents(TSharedPtr<FJsonObject> InJsonObject,TArray<FRigVMImaginaryFiBDataSharedPtr> & OutParsedChildData)
```

[Разбор связанной реализации](symbols-0740.md#sym-739719)

Комментарий исходника

```
Callback to specially parse an array of Json Objects representing components
```

<a id="sym-739811"></a>

## FRigVMImaginaryBlueprint::ParseToJson

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 366 · prototype

```
void FRigVMImaginaryBlueprint::ParseToJson(FRigVMSearchDataVersionInfo InVersionInfoconst,const FString & UnparsedStringData)
```

[Разбор связанной реализации](symbols-0740.md#sym-739716)

Комментарий исходника

```
Parses a raw string of Json to a Json object hierarchy
```

<a id="sym-739812"></a>

## FRigVMImaginaryGraph::FRigVMImaginaryGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 380 · prototype

```
FRigVMImaginaryGraph::FRigVMImaginaryGraph(FRigVMImaginaryFiBDataWeakPtr InOuter,TSharedPtr<FJsonObject> InUnparsedJsonObject,TMap<int32,FText> * InLookupTablePtr,EGraphType InGraphType)
```

[Разбор связанной реализации](symbols-0740.md#sym-739720)

<a id="sym-739813"></a>

## FRigVMImaginaryGraph::IsCompatibleWithFilter

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 383 · prototype

```
bool FRigVMImaginaryGraph::IsCompatibleWithFilter(ERigVMSearchQueryFilter InSearchQueryFilter) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739723)

Комментарий исходника

```
FRigVMImaginaryFiBData Interface
```

<a id="sym-739814"></a>

## FRigVMImaginaryGraph::CanCallFilter

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 384 · prototype

```
bool FRigVMImaginaryGraph::CanCallFilter(ERigVMSearchQueryFilter InSearchQueryFilter) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739724)

<a id="sym-739815"></a>

## FRigVMImaginaryGraph::TrySpecialHandleJsonValue

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 389 · prototype

```
bool FRigVMImaginaryGraph::TrySpecialHandleJsonValue(FText InKey,TSharedPtr<FJsonValue> InJsonValue)
```

[Разбор связанной реализации](symbols-0740.md#sym-739726)

Комментарий исходника

```
FRigVMImaginaryFiBData Interface
```

<a id="sym-739816"></a>

## FRigVMImaginaryGraph::GetSearchabilityStatus

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 390 · prototype

```
ERigVMSearchableValueStatus FRigVMImaginaryGraph::GetSearchabilityStatus(FString InKey)
```

[Разбор связанной реализации](symbols-0740.md#sym-739725)

<a id="sym-739817"></a>

## FRigVMImaginaryGraph::CreateSearchResult_Internal

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 391 · prototype

```
FRigVMSearchResult FRigVMImaginaryGraph::CreateSearchResult_Internal(FRigVMSearchResult InTemplate) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739721)

<a id="sym-739818"></a>

## FRigVMImaginaryGraph::DumpParsedObject_Internal

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 392 · prototype

```
void FRigVMImaginaryGraph::DumpParsedObject_Internal(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739722)

<a id="sym-739819"></a>

## FRigVMImaginaryGraphNode::FRigVMImaginaryGraphNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 404 · prototype

```
FRigVMImaginaryGraphNode::FRigVMImaginaryGraphNode(FRigVMImaginaryFiBDataWeakPtr InOuter,TSharedPtr<FJsonObject> InUnparsedJsonObject,TMap<int32,FText> * InLookupTablePtr)
```

[Разбор связанной реализации](symbols-0740.md#sym-739727)

<a id="sym-739820"></a>

## FRigVMImaginaryGraphNode::IsCompatibleWithFilter

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 407 · prototype

```
bool FRigVMImaginaryGraphNode::IsCompatibleWithFilter(ERigVMSearchQueryFilter InSearchQueryFilter) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739730)

Комментарий исходника

```
FRigVMImaginaryFiBData Interface
```

<a id="sym-739821"></a>

## FRigVMImaginaryGraphNode::CanCallFilter

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 408 · prototype

```
bool FRigVMImaginaryGraphNode::CanCallFilter(ERigVMSearchQueryFilter InSearchQueryFilter) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739731)

<a id="sym-739822"></a>

## FRigVMImaginaryGraphNode::TrySpecialHandleJsonValue

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 413 · prototype

```
bool FRigVMImaginaryGraphNode::TrySpecialHandleJsonValue(FText InKey,TSharedPtr<FJsonValue> InJsonValue)
```

[Разбор связанной реализации](symbols-0740.md#sym-739733)

Комментарий исходника

```
FRigVMImaginaryFiBData Interface
```

<a id="sym-739823"></a>

## FRigVMImaginaryGraphNode::GetSearchabilityStatus

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 414 · prototype

```
ERigVMSearchableValueStatus FRigVMImaginaryGraphNode::GetSearchabilityStatus(FString InKey)
```

[Разбор связанной реализации](symbols-0740.md#sym-739732)

<a id="sym-739824"></a>

## FRigVMImaginaryGraphNode::CreateSearchResult_Internal

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 415 · prototype

```
FRigVMSearchResult FRigVMImaginaryGraphNode::CreateSearchResult_Internal(FRigVMSearchResult InTemplate) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739728)

<a id="sym-739825"></a>

## FRigVMImaginaryGraphNode::ParseAllChildData_Internal

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 416 · prototype

```
void FRigVMImaginaryGraphNode::ParseAllChildData_Internal(ERigVMSearchableValueStatus InSearchabilityOverride)
```

[Разбор связанной реализации](symbols-0740.md#sym-739734)

<a id="sym-739826"></a>

## FRigVMImaginaryGraphNode::DumpParsedObject_Internal

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 417 · prototype

```
void FRigVMImaginaryGraphNode::DumpParsedObject_Internal(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739729)

<a id="sym-739827"></a>

## FRigVMImaginaryProperty::FRigVMImaginaryProperty

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 429 · prototype

```
FRigVMImaginaryProperty::FRigVMImaginaryProperty(FRigVMImaginaryFiBDataWeakPtr InOuter,TSharedPtr<FJsonObject> InUnparsedJsonObject,TMap<int32,FText> * InLookupTablePtr)
```

[Разбор связанной реализации](symbols-0740.md#sym-739735)

<a id="sym-739828"></a>

## FRigVMImaginaryProperty::IsCompatibleWithFilter

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 432 · prototype

```
bool FRigVMImaginaryProperty::IsCompatibleWithFilter(ERigVMSearchQueryFilter InSearchQueryFilter) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739736)

Комментарий исходника

```
FRigVMImaginaryFiBData Interface
```

<a id="sym-739829"></a>

## FRigVMImaginaryProperty::GetSearchabilityStatus

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 437 · prototype

```
ERigVMSearchableValueStatus FRigVMImaginaryProperty::GetSearchabilityStatus(FString InKey)
```

[Разбор связанной реализации](symbols-0740.md#sym-739739)

Комментарий исходника

```
FRigVMImaginaryFiBData Interface
```

<a id="sym-739830"></a>

## FRigVMImaginaryProperty::CreateSearchResult_Internal

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 438 · prototype

```
FRigVMSearchResult FRigVMImaginaryProperty::CreateSearchResult_Internal(FRigVMSearchResult InTemplate) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739737)

<a id="sym-739831"></a>

## FRigVMImaginaryProperty::DumpParsedObject_Internal

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 439 · prototype

```
void FRigVMImaginaryProperty::DumpParsedObject_Internal(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739738)

<a id="sym-739832"></a>

## FRigVMImaginaryComponent::FRigVMImaginaryComponent

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 447 · prototype

```
FRigVMImaginaryComponent::FRigVMImaginaryComponent(FRigVMImaginaryFiBDataWeakPtr InOuter,TSharedPtr<FJsonObject> InUnparsedJsonObject,TMap<int32,FText> * InLookupTablePtr)
```

[Разбор связанной реализации](symbols-0740.md#sym-739740)

<a id="sym-739833"></a>

## FRigVMImaginaryComponent::IsCompatibleWithFilter

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 450 · prototype

```
bool FRigVMImaginaryComponent::IsCompatibleWithFilter(ERigVMSearchQueryFilter InSearchQueryFilter) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739741)

Комментарий исходника

```
FRigVMImaginaryFiBData Interface
```

<a id="sym-739834"></a>

## FRigVMImaginaryPin::FRigVMImaginaryPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 458 · prototype

```
FRigVMImaginaryPin::FRigVMImaginaryPin(FRigVMImaginaryFiBDataWeakPtr InOuter,TSharedPtr<FJsonObject> InUnparsedJsonObject,TMap<int32,FText> * InLookupTablePtr,FString InSchemaName)
```

[Разбор связанной реализации](symbols-0740.md#sym-739742)

<a id="sym-739835"></a>

## FRigVMImaginaryPin::IsCompatibleWithFilter

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 461 · prototype

```
bool FRigVMImaginaryPin::IsCompatibleWithFilter(ERigVMSearchQueryFilter InSearchQueryFilter) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739743)

Комментарий исходника

```
FRigVMImaginaryFiBData Interface
```

<a id="sym-739836"></a>

## FRigVMImaginaryPin::TrySpecialHandleJsonValue

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 466 · prototype

```
bool FRigVMImaginaryPin::TrySpecialHandleJsonValue(FText InKey,TSharedPtr<FJsonValue> InJsonValue)
```

[Разбор связанной реализации](symbols-0740.md#sym-739747)

Комментарий исходника

```
FRigVMImaginaryFiBData Interface
```

<a id="sym-739837"></a>

## FRigVMImaginaryPin::GetSearchabilityStatus

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 467 · prototype

```
ERigVMSearchableValueStatus FRigVMImaginaryPin::GetSearchabilityStatus(FString InKey)
```

[Разбор связанной реализации](symbols-0740.md#sym-739746)

<a id="sym-739838"></a>

## FRigVMImaginaryPin::CreateSearchResult_Internal

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 468 · prototype

```
FRigVMSearchResult FRigVMImaginaryPin::CreateSearchResult_Internal(FRigVMSearchResult InTemplate) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739744)

<a id="sym-739839"></a>

## FRigVMImaginaryPin::DumpParsedObject_Internal

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/Kismet/RigVMImaginaryBlueprintData.h, строка 469 · prototype

```
void FRigVMImaginaryPin::DumpParsedObject_Internal(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739745)

<a id="sym-739840"></a>

## UE::RigVMEditor::Private::GetDialogTitle

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RemoveUnusedMembers/RigVMEditorRemoveUnusedMembers.cpp, строка 14 · function

```
FText UE::RigVMEditor::Private::GetDialogTitle()
```

Возвращает результат LOCTEXT с аргументами "RemoveUnusedFunctionsDialogTitle", "Remove Unused Functions". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает LOCTEXT("RemoveUnusedFunctionsDialogTitle", "Remove Unused Functions")
```

<a id="sym-739841"></a>

## UE::RigVMEditor::Private::GetDialogTitle

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RemoveUnusedMembers/RigVMEditorRemoveUnusedMembers.cpp, строка 20 · function

```
FText UE::RigVMEditor::Private::GetDialogTitle()
```

Возвращает результат LOCTEXT с аргументами "RemoveUnusedVariablesDialogTitle", "Remove Unused Variables". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает LOCTEXT("RemoveUnusedVariablesDialogTitle", "Remove Unused Variables")
```

<a id="sym-739842"></a>

## UE::RigVMEditor::Private::RemoveDisconnectedNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RemoveUnusedMembers/RigVMEditorRemoveUnusedMembers.cpp, строка 27 · function

```
void UE::RigVMEditor::Private::RemoveDisconnectedNodes(URigVMController & Controller,const TSharedRef<FRigVMEdGraphNodeRegistry> & EdGraphNodeRegistry,const TArray<FName> & MemberNamesToRemove)
```

AST · строки 27–64

```
32 Объявляет — TArray<URigVMNode*> NodesToRemove;
33 Вызывает Algo::TransformIf(EdGraphNodeRegistry->GetDisconnectedEdGrapNodes(), NodesToRemove, [&MemberNamesToRemove](const TWeakObjectPtr<URigVMEdGraphNode>& WeakEdGraphNode) { URigVMFunctionReferenceNode* FunctionReferenceNode = WeakEdGraphNode.IsValid() ? Cast<URigVMFunctionReferenceNode>(WeakEdGraphNode->GetModelNode()) : nullptr; if (FunctionReferenceNode && MemberNamesToRemove.Contains(FunctionReferenceNode->GetFunctionIdentifier().GetFunctionFName())) { return true; } return false; }, [](const TWeakObjectPtr<URigVMEdGraphNode>& WeakEdGraphNode) { URigVMFunctionReferenceNode* FunctionReferenceNode = WeakEdGraphNode.IsValid() ? Cast<URigVMFunctionReferenceNode>(WeakEdGraphNode->GetModelNode()) : nullptr; check(FunctionReferenceNode); return FunctionReferenceNode; })
58 Если (!NodesToRemove.IsEmpty())
60   Объявляет — constexpr bool bSetupUndoRedo = true;
61   Объявляет — constexpr bool bPrintPythonCommand = false;
62   Вызывает Controller.RemoveNodes(NodesToRemove, bSetupUndoRedo, bPrintPythonCommand)
```

<a id="sym-739843"></a>

## UE::RigVMEditor::Private::RemoveDisconnectedNodes::__anon180c419e0102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RemoveUnusedMembers/RigVMEditorRemoveUnusedMembers.cpp, строка 35 · function

```
UE::RigVMEditor::Private::RemoveDisconnectedNodes::__anon180c419e0102(const TWeakObjectPtr<URigVMEdGraphNode>& WeakEdGraphNode)
```

Лямбда AST · строки 35–47

```
34 Захват лямбды — [&MemberNamesToRemove]
36 Объявляет — URigVMFunctionReferenceNode* FunctionReferenceNode = WeakEdGraphNode.IsValid() ? Cast<URigVMFunctionReferenceNode>(WeakEdGraphNode->GetModelNode()) : nullptr;
40 Если (FunctionReferenceNode && MemberNamesToRemove.Contains(FunctionReferenceNode->GetFunctionIdentifier().GetFunctionFName()))
43   Возвращает true
46 Возвращает false
```

<a id="sym-739844"></a>

## UE::RigVMEditor::Private::RemoveDisconnectedNodes::__anon180c419e0202

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RemoveUnusedMembers/RigVMEditorRemoveUnusedMembers.cpp, строка 49 · function

```
UE::RigVMEditor::Private::RemoveDisconnectedNodes::__anon180c419e0202(const TWeakObjectPtr<URigVMEdGraphNode>& WeakEdGraphNode)
```

Лямбда AST · строки 49–56

```
48 Захват лямбды — []
50 Объявляет — URigVMFunctionReferenceNode* FunctionReferenceNode = WeakEdGraphNode.IsValid() ? Cast<URigVMFunctionReferenceNode>(WeakEdGraphNode->GetModelNode()) : nullptr;
54 Вызывает check(FunctionReferenceNode)
55 Возвращает FunctionReferenceNode
```

<a id="sym-739845"></a>

## UE::RigVMEditor::Private::RemoveDisconnectedNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RemoveUnusedMembers/RigVMEditorRemoveUnusedMembers.cpp, строка 68 · function

```
void UE::RigVMEditor::Private::RemoveDisconnectedNodes(URigVMController & Controller,const TSharedRef<FRigVMEdGraphNodeRegistry> & EdGraphNodeRegistry,const TArray<FName> & MemberNamesToRemove)
```

AST · строки 68–105

```
73 Объявляет — TArray<URigVMNode*> NodesToRemove;
74 Вызывает Algo::TransformIf(EdGraphNodeRegistry->GetDisconnectedEdGrapNodes(), NodesToRemove, [&MemberNamesToRemove](const TWeakObjectPtr<URigVMEdGraphNode>& WeakEdGraphNode) { URigVMVariableNode* VariableNode = WeakEdGraphNode.IsValid() ? Cast<URigVMVariableNode>(WeakEdGraphNode->GetModelNode()) : nullptr; if (VariableNode && MemberNamesToRemove.Contains(VariableNode->GetVariableName())) { return true; } return false; }, [](const TWeakObjectPtr<URigVMEdGraphNode>& WeakEdGraphNode) { URigVMVariableNode* VariableNode = WeakEdGraphNode.IsValid() ? Cast<URigVMVariableNode>(WeakEdGraphNode->GetModelNode()) : nullptr; check(VariableNode); return VariableNode; })
99 Если (!NodesToRemove.IsEmpty())
101   Объявляет — constexpr bool bSetupUndoRedo = true;
102   Объявляет — constexpr bool bPrintPythonCommand = false;
103   Вызывает Controller.RemoveNodes(NodesToRemove, bSetupUndoRedo, bPrintPythonCommand)
```

<a id="sym-739846"></a>

## UE::RigVMEditor::Private::RemoveDisconnectedNodes::__anon180c419e0302

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RemoveUnusedMembers/RigVMEditorRemoveUnusedMembers.cpp, строка 76 · function

```
UE::RigVMEditor::Private::RemoveDisconnectedNodes::__anon180c419e0302(const TWeakObjectPtr<URigVMEdGraphNode>& WeakEdGraphNode)
```

Лямбда AST · строки 76–88

```
75 Захват лямбды — [&MemberNamesToRemove]
77 Объявляет — URigVMVariableNode* VariableNode = WeakEdGraphNode.IsValid() ? Cast<URigVMVariableNode>(WeakEdGraphNode->GetModelNode()) : nullptr;
81 Если (VariableNode && MemberNamesToRemove.Contains(VariableNode->GetVariableName()))
84   Возвращает true
87 Возвращает false
```

<a id="sym-739847"></a>

## UE::RigVMEditor::Private::RemoveDisconnectedNodes::__anon180c419e0402

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RemoveUnusedMembers/RigVMEditorRemoveUnusedMembers.cpp, строка 90 · function

```
UE::RigVMEditor::Private::RemoveDisconnectedNodes::__anon180c419e0402(const TWeakObjectPtr<URigVMEdGraphNode>& WeakEdGraphNode)
```

Лямбда AST · строки 90–97

```
89 Захват лямбды — []
91 Объявляет — URigVMVariableNode* VariableNode = WeakEdGraphNode.IsValid() ? Cast<URigVMVariableNode>(WeakEdGraphNode->GetModelNode()) : nullptr;
95 Вызывает check(VariableNode)
96 Возвращает VariableNode
```

<a id="sym-739848"></a>

## UE::RigVMEditor::Private::RemoveMembers

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RemoveUnusedMembers/RigVMEditorRemoveUnusedMembers.cpp, строка 109 · function

```
void UE::RigVMEditor::Private::RemoveMembers(const TScriptInterface<IRigVMEditorAssetInterface> & Asset,const TArray<FName> & MemberNamesToRemove)
```

AST · строки 109–136

```
113 Если (!Asset)
115   Завершает вызов без значения
118 Объявляет — const URigVMEdGraphSchema* Schema = GetDefault<URigVMEdGraphSchema>();
119 Если (!Schema)
121   Завершает вызов без значения
124 Перебор — for (const FName& MemberNameToRemove : MemberNamesToRemove)
126   Объявляет — URigVMFunctionLibrary* Library = Asset->GetLocalFunctionLibrary();
127   Объявляет — URigVMLibraryNode* Function = Library ? Library->FindFunction(MemberNameToRemove) : nullptr;
128   Если (Library && Function)
130     Если (UEdGraph* EdGraph = Asset->GetEdGraph(Function->GetContainedGraph()))
132       Вызывает Schema->TryDeleteGraph(EdGraph)
```

<a id="sym-739849"></a>

## UE::RigVMEditor::Private::RemoveMembers

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RemoveUnusedMembers/RigVMEditorRemoveUnusedMembers.cpp, строка 140 · function

```
void UE::RigVMEditor::Private::RemoveMembers(const TScriptInterface<IRigVMEditorAssetInterface> & Asset,const TArray<FName> & MemberNamesToRemove)
```

AST · строки 140–174

```
144 Объявляет — UObject* Object = Asset ? Asset->GetObject() : nullptr;
145 Объявляет — URigVMGraph* FocusedGraph = Asset ? Asset->GetFocusedModel() : nullptr;
146 Объявляет — FRigVMClient* RigVMClient = Asset ? Asset->GetRigVMClient() : nullptr;
147 Объявляет — URigVMController* Controller = RigVMClient ? RigVMClient->GetController(FocusedGraph) : nullptr;
148 Если (!Asset || !Object || !FocusedGraph || !RigVMClient || !Controller)
154   Завершает вызов без значения
158 Вызывает Object->Modify()
159 Если (!Asset->BulkRemoveMemberVariables(MemberNamesToRemove))
161   Завершает вызов без значения
165 Перебор — for (const FRigVMGraphVariableDescription& VariableDescription : FocusedGraph->GetLocalVariables())
167   Если (MemberNamesToRemove.Contains(VariableDescription.Name))
169     Объявляет — constexpr bool bSetupUndo = true;
170     Объявляет — constexpr bool bPrintPythonCommand = false;
171     Вызывает Controller->RemoveLocalVariable(VariableDescription.Name, bSetupUndo, bPrintPythonCommand)
```

<a id="sym-739850"></a>

## UE::RigVMEditor::Private::FindUnusedMemberNames

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RemoveUnusedMembers/RigVMEditorRemoveUnusedMembers.cpp, строка 177 · function

```
void UE::RigVMEditor::Private::FindUnusedMemberNames(const TScriptInterface<IRigVMEditorAssetInterface> & InAsset,const TSharedRef<FRigVMEdGraphNodeRegistry> & InEdGraphNodeRegistry,TMap<FRigVMUnusedMemberCategory,TArray<FName>> & OutCategoryToUnusedMemberNamesMap)
```

AST · строки 177–274

```
182 Объявляет — TArray<FName> UnusedMemberNames;
184 Объявляет — const FRigVMClient* RigVMClient = InAsset ? InAsset->GetRigVMClient() : nullptr;
185 Объявляет — URigVMFunctionLibrary* Library = RigVMClient ? RigVMClient->GetFunctionLibrary() : nullptr;
186 Если (!RigVMClient || !Library)
188   Завершает вызов без значения
191 Объявляет — const TArray<TWeakObjectPtr<URigVMEdGraphNode>> ConnectedEdGraphNodes = InEdGraphNodeRegistry->GetConnectedEdGrapNodes();
193 Объявляет — TArray<URigVMFunctionReferenceNode*> FunctionReferenceNodes;
194 Вызывает Algo::TransformIf(ConnectedEdGraphNodes, FunctionReferenceNodes, [](const TWeakObjectPtr<URigVMEdGraphNode>& WeakEdGraphNode) { return WeakEdGraphNode.IsValid() && Cast<URigVMFunctionReferenceNode>(WeakEdGraphNode->GetModelNode()) != nullptr; }, [](const TWeakObjectPtr<URigVMEdGraphNode>& WeakEdGraphNode) { check(WeakEdGraphNode.IsValid()); return Cast<URigVMFunctionReferenceNode>(WeakEdGraphNode->GetModelNode()); })
207 Объявляет — TArray<FName>* PublicFunctionMemberNamesPtr = nullptr;
208 Объявляет — TArray<FName>* PrivateFunctionMemberNamesPtr = nullptr;
210 Перебор — for (const URigVMLibraryNode* Function : Library->GetFunctions())
212   Если (!Function)
214     Переходит к следующей итерации — continue;
217   Объявляет — const bool bConnectedInGraph = FunctionReferenceNodes.ContainsByPredicate( [Function](const URigVMFunctionReferenceNode* FunctionReferenceNode) { if (ensureMsgf(FunctionReferenceNode, TEXT("Unexpected nullptr in PrivateFunctionReferenceNodes"))) { return FunctionReferenceNode->GetFunctionIdentifier().GetFunctionFName() == Function->GetFName(); } return true; });
228   Если (bConnectedInGraph)
230     Переходит к следующей итерации — continue;
233   Объявляет — const FRigVMGraphFunctionIdentifier FunctionIdentifier = Function->GetFunctionIdentifier();
234   Объявляет — const FSoftObjectPath& FunctionHostPath = Function->GetFunctionIdentifier().HostObject;
235   Объявляет — const UObject* RigVMBlueprintGeneratedClassObj = FunctionHostPath.TryLoad();
236   Объявляет — const IRigVMGraphFunctionHost* FunctionHost = Cast<const IRigVMGraphFunctionHost>(RigVMBlueprintGeneratedClassObj);
237   Объявляет — const FRigVMGraphFunctionStore* FunctionStore = FunctionHost ? FunctionHost->GetRigVMGraphFunctionStore() : nullptr;
239   Объявляет — const bool bPublicFunction = FunctionStore && FunctionStore->IsFunctionPublic(FunctionIdentifier);
241   Если (bPublicFunction)
243     Если (!PublicFunctionMemberNamesPtr)
245       Объявляет — constexpr bool bSafeToRemove = false;
246       Объявляет — const FRigVMUnusedMemberCategory PublicFunctionsCategory( "PublicFunctions", LOCTEXT("PublicFunctionsCategory", "Public Functions"), bSafeToRemove);
251       Записывает в PublicFunctionMemberNamesPtr значение &OutCategoryToUnusedMemberNamesMap.Add(PublicFunctionsCategory)
253     Вызывает check(PublicFunctionMemberNamesPtr)
255     Вызывает PublicFunctionMemberNamesPtr->Add(Function->GetFName())
257   Иначе
259     Если (!PrivateFunctionMemberNamesPtr)
261       Объявляет — constexpr bool bSafeToRemove = true;
262       Объявляет — const FRigVMUnusedMemberCategory PrivateFunctionsCategory( "PrivateFunctions", LOCTEXT("PrivateFunctionsCategory", "Private Functions"), bSafeToRemove);
267       Записывает в PrivateFunctionMemberNamesPtr значение &OutCategoryToUnusedMemberNamesMap.Add(PrivateFunctionsCategory)
269     Вызывает check(PrivateFunctionMemberNamesPtr)
271     Вызывает PrivateFunctionMemberNamesPtr->Add(Function->GetFName())
```

<a id="sym-739851"></a>

## UE::RigVMEditor::Private::FindUnusedMemberNames::__anon180c419e0502

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RemoveUnusedMembers/RigVMEditorRemoveUnusedMembers.cpp, строка 196 · function

```
UE::RigVMEditor::Private::FindUnusedMemberNames::__anon180c419e0502(const TWeakObjectPtr<URigVMEdGraphNode>& WeakEdGraphNode)
```

Лямбда AST · строки 196–200

```
195 Захват лямбды — []
197 Возвращает WeakEdGraphNode.IsValid() && Cast<URigVMFunctionReferenceNode>(WeakEdGraphNode->GetModelNode()) != nullptr
```

<a id="sym-739852"></a>

## UE::RigVMEditor::Private::FindUnusedMemberNames::__anon180c419e0602

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RemoveUnusedMembers/RigVMEditorRemoveUnusedMembers.cpp, строка 202 · function

```
UE::RigVMEditor::Private::FindUnusedMemberNames::__anon180c419e0602(const TWeakObjectPtr<URigVMEdGraphNode>& WeakEdGraphNode)
```

Лямбда AST · строки 202–205

```
201 Захват лямбды — []
203 Вызывает check(WeakEdGraphNode.IsValid())
204 Возвращает Cast<URigVMFunctionReferenceNode>(WeakEdGraphNode->GetModelNode())
```

<a id="sym-739853"></a>

## UE::RigVMEditor::Private::FindUnusedMemberNames::__anon180c419e0702

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RemoveUnusedMembers/RigVMEditorRemoveUnusedMembers.cpp, строка 219 · function

```
UE::RigVMEditor::Private::FindUnusedMemberNames::__anon180c419e0702(const URigVMFunctionReferenceNode* FunctionReferenceNode)
```

Лямбда AST · строки 219–226

```
218 Захват лямбды — [Function]
220 Если (ensureMsgf(FunctionReferenceNode, TEXT("Unexpected nullptr in PrivateFunctionReferenceNodes")))
222   Возвращает FunctionReferenceNode->GetFunctionIdentifier().GetFunctionFName() == Function->GetFName()
225 Возвращает true
```

<a id="sym-739854"></a>

## UE::RigVMEditor::Private::FindUnusedMemberNames

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RemoveUnusedMembers/RigVMEditorRemoveUnusedMembers.cpp, строка 277 · function

```
void UE::RigVMEditor::Private::FindUnusedMemberNames(const TScriptInterface<IRigVMEditorAssetInterface> & InAsset,const TSharedRef<FRigVMEdGraphNodeRegistry> & InEdGraphNodeRegistry,TMap<FRigVMUnusedMemberCategory,TArray<FName>> & OutCategoryToUnusedMemberNamesMap)
```

AST · строки 277–360

```
282 Если (!InAsset)
284   Завершает вызов без значения
287 Объявляет — const auto IsVariableConnectedInGraph = [&InEdGraphNodeRegistry](const FRigVMGraphVariableDescription& VariableDescription) { const bool bConnectedInGraph = InEdGraphNodeRegistry->GetConnectedEdGrapNodes().ContainsByPredicate( [&VariableDescription](const TWeakObjectPtr<URigVMEdGraphNode>& WeakEdGraphNode) { URigVMVariableNode* VariableNode = WeakEdGraphNode.IsValid() ? Cast<URigVMVariableNode>(WeakEdGraphNode->GetModelNode()) : nullptr; if (VariableNode) { return VariableNode->GetVariableName() == VariableDescription.Name; } return false; }); return bConnectedInGraph; };
309 Объявляет — constexpr bool bSafeToRemove = true;
311 Объявляет — TArray<FName>* VariableMemberNamesPtr = nullptr;
312 Объявляет — TArray<FName>* LocalVariableMemberNamesPtr = nullptr;
315 Перебор — for (const FRigVMGraphVariableDescription& VariableDescription : InAsset->GetAssetVariables())
317   Если (IsVariableConnectedInGraph(VariableDescription))
319     Переходит к следующей итерации — continue;
322   Если (!VariableMemberNamesPtr)
324     Объявляет — const FRigVMUnusedMemberCategory VariablesCategory( "Variables", LOCTEXT("VariablesCategory", "Variables"), bSafeToRemove);
329     Записывает в VariableMemberNamesPtr значение &OutCategoryToUnusedMemberNamesMap.Add(VariablesCategory)
331   Вызывает check(VariableMemberNamesPtr)
333   Вызывает VariableMemberNamesPtr->Add(VariableDescription.Name)
337 Если (URigVMGraph* FocusedGraph = InAsset->GetFocusedModel())
339   Перебор — for (const FRigVMGraphVariableDescription& VariableDescription : FocusedGraph->GetLocalVariables())
341     Если (IsVariableConnectedInGraph(VariableDescription))
343       Переходит к следующей итерации — continue;
346     Если (!LocalVariableMemberNamesPtr)
348       Объявляет — const FRigVMUnusedMemberCategory LocalVariablesCategory( "LocalVariables", LOCTEXT("LocalVariablesCategory", "Local Variables"), bSafeToRemove);
353       Записывает в LocalVariableMemberNamesPtr значение &OutCategoryToUnusedMemberNamesMap.Add(LocalVariablesCategory)
355     Вызывает check(LocalVariableMemberNamesPtr)
357     Вызывает LocalVariableMemberNamesPtr->Add(VariableDescription.Name)
```

<a id="sym-739855"></a>

## UE::RigVMEditor::Private::FindUnusedMemberNames::__anon180c419e0802

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RemoveUnusedMembers/RigVMEditorRemoveUnusedMembers.cpp, строка 289 · function

```
UE::RigVMEditor::Private::FindUnusedMemberNames::__anon180c419e0802(const FRigVMGraphVariableDescription& VariableDescription)
```

Лямбда AST · строки 289–306

```
288 Захват лямбды — [&InEdGraphNodeRegistry]
290 Объявляет — const bool bConnectedInGraph = InEdGraphNodeRegistry->GetConnectedEdGrapNodes().ContainsByPredicate( [&VariableDescription](const TWeakObjectPtr<URigVMEdGraphNode>& WeakEdGraphNode) { URigVMVariableNode* VariableNode = WeakEdGraphNode.IsValid() ? Cast<URigVMVariableNode>(WeakEdGraphNode->GetModelNode()) : nullptr; if (VariableNode) { return VariableNode->GetVariableName() == VariableDescription.Name; } return false; });
305 Возвращает bConnectedInGraph
```

<a id="sym-739856"></a>

## UE::RigVMEditor::Private::FindUnusedMemberNames::__anon180c419e0802::__anon180c419e0902

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RemoveUnusedMembers/RigVMEditorRemoveUnusedMembers.cpp, строка 292 · function

```
UE::RigVMEditor::Private::FindUnusedMemberNames::__anon180c419e0802::__anon180c419e0902(const TWeakObjectPtr<URigVMEdGraphNode>& WeakEdGraphNode)
```

Лямбда AST · строки 292–303

```
291 Захват лямбды — [&VariableDescription]
293 Объявляет — URigVMVariableNode* VariableNode = WeakEdGraphNode.IsValid() ? Cast<URigVMVariableNode>(WeakEdGraphNode->GetModelNode()) : nullptr;
297 Если (VariableNode)
299   Возвращает VariableNode->GetVariableName() == VariableDescription.Name
302 Возвращает false
```

<a id="sym-739857"></a>

## UE::RigVMEditor::Private::GetDialogTitle

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RemoveUnusedMembers/RigVMEditorRemoveUnusedMembers.h, строка 30 · prototype

```
requires ConceptTypeSupportsRemoveUnusedMembers<TRigVMNode> FText UE::RigVMEditor::Private::GetDialogTitle()
```

Комментарий исходника

```
Returns a type specific dialog title
```

<a id="sym-739858"></a>

## UE::RigVMEditor::Private::FindUnusedMemberNames

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RemoveUnusedMembers/RigVMEditorRemoveUnusedMembers.h, строка 34 · prototype

```
requires ConceptTypeSupportsRemoveUnusedMembers<TRigVMNode> void UE::RigVMEditor::Private::FindUnusedMemberNames(const TScriptInterface<IRigVMEditorAssetInterface> & InAsset,const TSharedRef<FRigVMEdGraphNodeRegistry> & InEdGraphNodeRegistry,TMap<FRigVMUnusedMemberCategory,TArray<FName>> & OutCategoryToUnusedMemberNamesMap)
```

Комментарий исходника

```
Finds unused member names. Considers members with disconnected nodes as unused
```

<a id="sym-739859"></a>

## UE::RigVMEditor::Private::RemoveDisconnectedNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RemoveUnusedMembers/RigVMEditorRemoveUnusedMembers.h, строка 41 · prototype

```
requires ConceptTypeSupportsRemoveUnusedMembers<TRigVMNode> void UE::RigVMEditor::Private::RemoveDisconnectedNodes(URigVMController & Controller,const TSharedRef<FRigVMEdGraphNodeRegistry> & EdGraphNodeRegistry,const TArray<FName> & MemberNamesToRemove)
```

Комментарий исходника

```
Removes disconnected nodes
```

<a id="sym-739860"></a>

## UE::RigVMEditor::Private::RemoveMembers

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RemoveUnusedMembers/RigVMEditorRemoveUnusedMembers.h, строка 48 · prototype

```
requires ConceptTypeSupportsRemoveUnusedMembers<TRigVMNode> void UE::RigVMEditor::Private::RemoveMembers(const TScriptInterface<IRigVMEditorAssetInterface> & Asset,const TArray<FName> & MemberNamesToRemove)
```

Комментарий исходника

```
Removes members
```

<a id="sym-739861"></a>

## UE::RigVMEditor::RemoveUnusedMembersFromAsset

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RemoveUnusedMembers/RigVMEditorRemoveUnusedMembers.h, строка 61 · function

```
requires ConceptTypeSupportsRemoveUnusedMembers<TRigVMNode> void UE::RigVMEditor::RemoveUnusedMembersFromAsset(const TScriptInterface<IRigVMEditorAssetInterface> & Asset,const FText & TransactionText=FText::GetEmpty (),const FText & AllMembersReferencedMessage=FText::GetEmpty ())
```

AST · строки 61–128

```
66 Объявляет — using namespace UE::RigVMEditor::Private;
68 Объявляет — URigVMController* Controller = Asset ? Asset->GetController() : nullptr;
69 Объявляет — const FRigVMClient* RigVMClient = Asset ? Asset->GetRigVMClient() : nullptr;
70 Если (!Asset || !Asset->GetObject() || !RigVMClient || !Controller)
75   Завершает вызов без значения
79 Объявляет — constexpr bool bForceUpdate = true;
80 Объявляет — const TSharedRef<FRigVMEdGraphNodeRegistry> EdGraphNodeRegistry = FRigVMEdGraphNodeRegistry::GetOrCreateRegistry(Asset, TRigVMNode::StaticClass(), bForceUpdate);
83 Объявляет — TMap<FRigVMUnusedMemberCategory, TArray<FName>> CategoryToUnusedMemberNamesMap;
84 Вызывает FindUnusedMemberNames<TRigVMNode>(Asset, EdGraphNodeRegistry, CategoryToUnusedMemberNamesMap)
86 Если (CategoryToUnusedMemberNamesMap.IsEmpty())
88   Завершает вызов без значения
92 Объявляет — const FRigVMEditorRemoveUnusedMembersDialog::FResult DialogResult = FRigVMEditorRemoveUnusedMembersDialog::Open(GetDialogTitle<TRigVMNode>(), CategoryToUnusedMemberNamesMap);
95 Если (DialogResult.AppReturnType != EAppReturnType::Ok)
97   Завершает вызов без значения
100 Если (DialogResult.MemberNames.IsEmpty() && !AllMembersReferencedMessage.IsEmpty())
104   Объявляет — FNotificationInfo Info(AllMembersReferencedMessage);
105   Записывает в Info.bFireAndForget значение true
106   Записывает в Info.FadeOutDuration значение 5.0f
107   Записывает в Info.ExpireDuration значение 5.0f
109   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
111 Иначе
113   Объявляет — const bool bTransact = !GIsTransacting && !TransactionText.IsEmpty();
114   Если (bTransact)
116     Вызывает Asset->GetObject()->Modify()
117     Вызывает Controller->OpenUndoBracket(TransactionText.ToString())
120   Вызывает Private::RemoveDisconnectedNodes<TRigVMNode>(*Controller, EdGraphNodeRegistry, DialogResult.MemberNames)
121   Вызывает Private::RemoveMembers<TRigVMNode>(Asset, DialogResult.MemberNames)
123   Если (bTransact)
125     Вызывает Controller->CloseUndoBracket()
```

<a id="sym-739862"></a>

## UE::RigVMEditor::FRigVMUnusedMemberCategory::FRigVMUnusedMemberCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RemoveUnusedMembers/RigVMEditorRemoveUnusedMembersCategory.h, строка 17 · prototype

```
UE::RigVMEditor::FRigVMUnusedMemberCategory::FRigVMUnusedMemberCategory()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-739863"></a>

## UE::RigVMEditor::FRigVMUnusedMemberCategory::FRigVMUnusedMemberCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RemoveUnusedMembers/RigVMEditorRemoveUnusedMembersCategory.h, строка 19 · function

```
UE::RigVMEditor::FRigVMUnusedMemberCategory::FRigVMUnusedMemberCategory(const FName InID,const FText & InCategoryNameText,const bool bInSafeToRemove)
```

AST · строки 19–23

```
20 Инициализирует — : ID(InID) , CategoryNameText(InCategoryNameText) , bSafeToRemove(bInSafeToRemove)
23 Пустое тело функции.
```

<a id="sym-739864"></a>

## UE::RigVMEditor::FRigVMUnusedMemberCategory::operator ==

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RemoveUnusedMembers/RigVMEditorRemoveUnusedMembersCategory.h, строка 34 · function

```
bool UE::RigVMEditor::FRigVMUnusedMemberCategory::operator ==(const FRigVMUnusedMemberCategory & Other) const
```

Результат определяет оператор == для левого операнда Other.ID и правого операнда ID.

AST · строки 34–37

```
36 Возвращает Other.ID == ID
```

<a id="sym-739865"></a>

## UE::RigVMEditor::FRigVMUnusedMemberCategory::operator !=

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RemoveUnusedMembers/RigVMEditorRemoveUnusedMembersCategory.h, строка 39 · function

```
bool UE::RigVMEditor::FRigVMUnusedMemberCategory::operator !=(const FRigVMUnusedMemberCategory & Other) const
```

Результат определяет оператор != для левого операнда Other.ID и правого операнда ID.

AST · строки 39–42

```
41 Возвращает Other.ID != ID
```

<a id="sym-739866"></a>

## UE::RigVMEditor::GetTypeHash

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RemoveUnusedMembers/RigVMEditorRemoveUnusedMembersCategory.h, строка 44 · function

```
uint32 UE::RigVMEditor::GetTypeHash(const FRigVMUnusedMemberCategory & Category)
```

Возвращает результат GetTypeHash с аргументами Category.ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает GetTypeHash(Category.ID)
```

<a id="sym-739867"></a>

## UE::RigVMEditor::FRigVMEditorRemoveUnusedMembersDialog::Open

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RemoveUnusedMembers/RigVMEditorRemoveUnusedMembersDialog.cpp, строка 15 · function

```
FRigVMEditorRemoveUnusedMembersDialog::FResult UE::RigVMEditor::FRigVMEditorRemoveUnusedMembersDialog::Open(const FText & DialogTitle,const TMap<FRigVMUnusedMemberCategory,TArray<FName>> & CategoryToUnusedMemberNamesMap)
```

AST · строки 15–59

```
19 Объявляет — const TSharedPtr<SWindow> ParentWindow = []() -> TSharedPtr<SWindow> { if (FModuleManager::Get().IsModuleLoaded("MainFrame")) { IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame"); return MainFrame.GetParentWindow(); } return nullptr; }();
30 Если (!ParentWindow.IsValid())
32   Возвращает FResult()
35 Объявляет — const FVector2D WindowSize(480.0, 640.0);
37 Объявляет — const TSharedRef<SWindow> Window = SNew(SWindow) .Title(DialogTitle) .SizingRule(ESizingRule::UserSized) .AutoCenter(EAutoCenter::PreferredWorkArea) .ClientSize(WindowSize);
43 Объявляет — FResult Result;
44 Вызывает Window->SetContent ( SNew(SRigVMEditorRemoveUnusedMembersDialog, Window, CategoryToUnusedMemberNamesMap) .OnDialogEnded_Lambda( [&Result](const EAppReturnType::Type AppReturnType, const TArray<FName>& SelectedMemberNames) { Result.AppReturnType = AppReturnType; Result.MemberNames = SelectedMemberNames; }) )
55 Объявляет — constexpr bool bSlowTaskWindow = false;
56 Вызывает FSlateApplication::Get().AddModalWindow(Window, ParentWindow, bSlowTaskWindow)
58 Возвращает Result
```

<a id="sym-739868"></a>

## UE::RigVMEditor::FRigVMEditorRemoveUnusedMembersDialog::Open::__anon0f4899ee0102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RemoveUnusedMembers/RigVMEditorRemoveUnusedMembersDialog.cpp, строка 20 · function

```
TSharedPtr<SWindow> UE::RigVMEditor::FRigVMEditorRemoveUnusedMembersDialog::Open::__anon0f4899ee0102()
```

Лямбда AST · строки 20–28

```
19 Захват лямбды — []
21 Если (FModuleManager::Get().IsModuleLoaded("MainFrame"))
23   Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
24   Возвращает MainFrame.GetParentWindow()
27 Возвращает nullptr
```

<a id="sym-739869"></a>

## UE::RigVMEditor::FRigVMEditorRemoveUnusedMembersDialog::Open::__anon0f4899ee0202

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RemoveUnusedMembers/RigVMEditorRemoveUnusedMembersDialog.cpp, строка 49 · function

```
UE::RigVMEditor::FRigVMEditorRemoveUnusedMembersDialog::Open::__anon0f4899ee0202(const EAppReturnType::Type AppReturnType, const TArray<FName>& SelectedMemberNames)
```

Лямбда AST · строки 49–52

```
48 Захват лямбды — [&Result]
50 Записывает в Result.AppReturnType значение AppReturnType
51 Записывает в Result.MemberNames значение SelectedMemberNames
```

<a id="sym-739870"></a>

## UE::RigVMEditor::FRigVMEditorRemoveUnusedMembersDialog::Open

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RemoveUnusedMembers/RigVMEditorRemoveUnusedMembersDialog.h, строка 36 · prototype

```
FResult UE::RigVMEditor::FRigVMEditorRemoveUnusedMembersDialog::Open(const FText & DialogTitle,const TMap<FRigVMUnusedMemberCategory,TArray<FName>> & CategoryToUnusedMemberNamesMap)
```

[Разбор связанной реализации](symbols-0740.md#sym-739867)

Комментарий исходника

```
Opens the dialog.

@param DialogTitle						The tile of the dialog
@param CategoryToUnusedMemberNamesMap	A map of categories with their unused member names

@return									The Result of the dialog.
```

<a id="sym-739871"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuBuilder.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogRigVMActionMenuItemFactory,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-739872"></a>

## FRigVMActionMenuItemFactory::FRigVMActionMenuItemFactory

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuBuilder.cpp, строка 40 · prototype

```
FRigVMActionMenuItemFactory::FRigVMActionMenuItemFactory(FBlueprintActionContext const & Context)
```

[Разбор связанной реализации](symbols-0740.md#sym-739877)

Комментарий исходника

```
Menu item factory constructor. Sets up the blueprint context, which
is utilized when configuring blueprint menu items' names/tooltips/etc.

@param  Context	The blueprint context for the menu being built.
```

<a id="sym-739873"></a>

## FRigVMActionMenuItemFactory::MakeActionMenuItem

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuBuilder.cpp, строка 54 · prototype

```
TSharedPtr<FRigVMActionMenuItem> FRigVMActionMenuItemFactory::MakeActionMenuItem(FBlueprintActionInfo const & ActionInfo)
```

[Разбор связанной реализации](symbols-0740.md#sym-739878)

Комментарий исходника

```
Spawns a new FRigVMActionMenuItem with the node-spawner. Constructs
the menu item's category, name, tooltip, etc.

@param  Action			The node-spawner that the new menu item should wrap.
@return A newly allocated FRigVMActionMenuItem (which wraps the supplied action).
```

<a id="sym-739874"></a>

## FRigVMActionMenuItemFactory::GetTargetBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuBuilder.cpp, строка 64 · prototype

```
UBlueprint * FRigVMActionMenuItemFactory::GetTargetBlueprint() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739879)

Комментарий исходника

```
Utility getter function that retrieves the blueprint context for the menu
items being made.

@return The first blueprint out of the cached FBlueprintActionContext.
```

<a id="sym-739875"></a>

## FRigVMActionMenuItemFactory::GetTargetGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuBuilder.cpp, строка 69 · prototype

```
UEdGraph * FRigVMActionMenuItemFactory::GetTargetGraph() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739880)

Комментарий исходника

```
@return
```

<a id="sym-739876"></a>

## FRigVMActionMenuItemFactory::GetActionUiSignature

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuBuilder.cpp, строка 75 · prototype

```
FBlueprintActionUiSpec FRigVMActionMenuItemFactory::GetActionUiSignature(FBlueprintActionInfo const & ActionInfo)
```

[Разбор связанной реализации](symbols-0740.md#sym-739881)

Комментарий исходника

```
@param  ActionInfo
@return
```

<a id="sym-739877"></a>

## FRigVMActionMenuItemFactory::FRigVMActionMenuItemFactory

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuBuilder.cpp, строка 79 · function

```
FRigVMActionMenuItemFactory::FRigVMActionMenuItemFactory(FBlueprintActionContext const & ContextIn)
```

AST · строки 79–83

```
80 Инициализирует — : RootCategory(FText::GetEmpty()) , Context(ContextIn)
82 Пустое тело функции.
```

<a id="sym-739878"></a>

## FRigVMActionMenuItemFactory::MakeActionMenuItem

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuBuilder.cpp, строка 86 · function

```
TSharedPtr<FRigVMActionMenuItem> FRigVMActionMenuItemFactory::MakeActionMenuItem(FBlueprintActionInfo const & ActionInfo)
```

AST · строки 86–96

```
88 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRigVMActionMenuItemFactory::MakeActionMenuItem)
90 Объявляет — FBlueprintActionUiSpec UiSignature = GetActionUiSignature(ActionInfo);
92 Объявляет — UBlueprintNodeSpawner const* Action = ActionInfo.NodeSpawner;
93 Объявляет — FRigVMActionMenuItem* NewMenuItem = new FRigVMActionMenuItem(Action, UiSignature, IBlueprintNodeBinder::FBindingSet(), FText::FromString(RootCategory.ToString() + TEXT('|') + UiSignature.Category.ToString()));
95 Возвращает MakeShareable(NewMenuItem)
```

<a id="sym-739879"></a>

## FRigVMActionMenuItemFactory::GetTargetBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuBuilder.cpp, строка 99 · function

```
UBlueprint * FRigVMActionMenuItemFactory::GetTargetBlueprint() const
```

AST · строки 99–107

```
101 Объявляет — UBlueprint* TargetBlueprint = nullptr;
102 Если (Context.Blueprints.Num() > 0)
104   Записывает в TargetBlueprint значение Context.Blueprints[0]
106 Возвращает TargetBlueprint
```

<a id="sym-739880"></a>

## FRigVMActionMenuItemFactory::GetTargetGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuBuilder.cpp, строка 110 · function

```
UEdGraph * FRigVMActionMenuItemFactory::GetTargetGraph() const
```

AST · строки 110–133

```
112 Объявляет — UEdGraph* TargetGraph = nullptr;
113 Если (Context.Graphs.Num() > 0)
115   Записывает в TargetGraph значение Context.Graphs[0]
117 Иначе
119   Объявляет — UBlueprint* Blueprint = GetTargetBlueprint();
120   Вызывает check(Blueprint != nullptr)
122   Если (Blueprint->UbergraphPages.Num() > 0)
124     Записывает в TargetGraph значение Blueprint->UbergraphPages[0]
132 Возвращает TargetGraph
```

<a id="sym-739881"></a>

## FRigVMActionMenuItemFactory::GetActionUiSignature

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuBuilder.cpp, строка 136 · function

```
FBlueprintActionUiSpec FRigVMActionMenuItemFactory::GetActionUiSignature(FBlueprintActionInfo const & ActionInfo)
```

AST · строки 136–146

```
138 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRigVMActionMenuItemFactory::GetActionUiSignature)
140 Объявляет — UBlueprintNodeSpawner const* Action = ActionInfo.NodeSpawner;
142 Объявляет — UEdGraph* TargetGraph = GetTargetGraph();
143 Вызывает Action->PrimeDefaultUiSpec(TargetGraph)
145 Возвращает Action->GetUiSpec(Context, ActionInfo.GetBindings())
```

<a id="sym-739882"></a>

## FRigVMActionMenuBuilderImpl::FMenuSectionDefinition::FMenuSectionDefinition

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuBuilder.cpp, строка 159 · prototype

```
FRigVMActionMenuBuilderImpl::FMenuSectionDefinition::FMenuSectionDefinition(FBlueprintActionFilter const & SectionFilter)
```

[Разбор связанной реализации](symbols-0740.md#sym-739892)

<a id="sym-739883"></a>

## FRigVMActionMenuBuilderImpl::FMenuSectionDefinition::SetSectionHeading

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuBuilder.cpp, строка 165 · prototype

```
void FRigVMActionMenuBuilderImpl::FMenuSectionDefinition::SetSectionHeading(FText const & RootCategory)
```

[Разбор связанной реализации](symbols-0740.md#sym-739893)

Комментарий исходника

```
Sets the root category for menu items in this section.
```

<a id="sym-739884"></a>

## FRigVMActionMenuBuilderImpl::FMenuSectionDefinition::GetSectionHeading

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuBuilder.cpp, строка 167 · prototype

```
FText const & FRigVMActionMenuBuilderImpl::FMenuSectionDefinition::GetSectionHeading() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739894)

Комментарий исходника

```
Gets the root category for menu items in this section.
```

<a id="sym-739885"></a>

## FRigVMActionMenuBuilderImpl::FMenuSectionDefinition::MakeMenuItems

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuBuilder.cpp, строка 178 · prototype

```
TArray<TSharedPtr<FEdGraphSchemaAction>> FRigVMActionMenuBuilderImpl::FMenuSectionDefinition::MakeMenuItems(FBlueprintActionInfo & DatabaseAction)
```

[Разбор связанной реализации](symbols-0740.md#sym-739895)

Комментарий исходника

```
Filters the supplied action and if it passes, spawns a new 
FRigVMActionMenuItem for the specified menu (does not add the 
item to the menu-builder itself).

@param  DatabaseAction	The node-spawner that the new menu item should wrap.
@return An empty TSharedPtr if the action was filtered out, otherwise a newly allocated FRigVMActionMenuItem.
```

<a id="sym-739886"></a>

## FRigVMActionMenuBuilderImpl::FMenuItemListAddHelper::Reset

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuBuilder.cpp, строка 190 · function

```
void FRigVMActionMenuBuilderImpl::FMenuItemListAddHelper::Reset(int32 NewSize)
```

AST · строки 190–194

```
192 Записывает в NextIndex значение 0
193 Вызывает PendingActionList.Reset(NewSize)
```

<a id="sym-739887"></a>

## FRigVMActionMenuBuilderImpl::FMenuItemListAddHelper::AddPendingAction

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuBuilder.cpp, строка 197 · function

```
void FRigVMActionMenuBuilderImpl::FMenuItemListAddHelper::AddPendingAction(FBlueprintActionInfo && Action)
```

AST · строки 197–200

```
199 Вызывает PendingActionList.Add(Forward<FBlueprintActionInfo>(Action))
```

<a id="sym-739888"></a>

## FRigVMActionMenuBuilderImpl::FMenuItemListAddHelper::GetNextAction

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuBuilder.cpp, строка 203 · function

```
FBlueprintActionInfo * FRigVMActionMenuBuilderImpl::FMenuItemListAddHelper::GetNextAction()
```

AST · строки 203–206

```
205 Возвращает PendingActionList.IsValidIndex(NextIndex) ? &PendingActionList[NextIndex++] : nullptr
```

<a id="sym-739889"></a>

## FRigVMActionMenuBuilderImpl::FMenuItemListAddHelper::GetAllocatedSize

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuBuilder.cpp, строка 209 · function

```
SIZE_T FRigVMActionMenuBuilderImpl::FMenuItemListAddHelper::GetAllocatedSize() const
```

Возвращает результат PendingActionList.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает PendingActionList.GetAllocatedSize()
```

<a id="sym-739890"></a>

## FRigVMActionMenuBuilderImpl::FMenuItemListAddHelper::GetNumPendingActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuBuilder.cpp, строка 215 · function

```
int32 FRigVMActionMenuBuilderImpl::FMenuItemListAddHelper::GetNumPendingActions() const
```

AST · строки 215–218

```
217 Возвращает PendingActionList.IsValidIndex(NextIndex) ? PendingActionList.Num() - NextIndex : 0
```

<a id="sym-739891"></a>

## FRigVMActionMenuBuilderImpl::FMenuItemListAddHelper::GetNumTotalAddedActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuBuilder.cpp, строка 221 · function

```
int32 FRigVMActionMenuBuilderImpl::FMenuItemListAddHelper::GetNumTotalAddedActions() const
```

Возвращает результат PendingActionList.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–224

```
223 Возвращает PendingActionList.Num()
```

<a id="sym-739892"></a>

## FRigVMActionMenuBuilderImpl::FMenuSectionDefinition::FMenuSectionDefinition

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuBuilder.cpp, строка 236 · function

```
FRigVMActionMenuBuilderImpl::FMenuSectionDefinition::FMenuSectionDefinition(FBlueprintActionFilter const & SectionFilterIn)
```

Границы Ctags · строки 236–240

```
239 Пустое тело функции.
```

<a id="sym-739893"></a>

## FRigVMActionMenuBuilderImpl::FMenuSectionDefinition::SetSectionHeading

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuBuilder.cpp, строка 243 · function

```
void FRigVMActionMenuBuilderImpl::FMenuSectionDefinition::SetSectionHeading(FText const & RootCategory)
```

Выполняет присваивание ItemFactory.RootCategory из RootCategory. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 243–246

```
245 Записывает в ItemFactory.RootCategory значение RootCategory
```

<a id="sym-739894"></a>

## FRigVMActionMenuBuilderImpl::FMenuSectionDefinition::GetSectionHeading

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuBuilder.cpp, строка 249 · function

```
FText const & FRigVMActionMenuBuilderImpl::FMenuSectionDefinition::GetSectionHeading() const
```

Границы Ctags · строки 249–252

```
251 Возвращает ItemFactory.RootCategory
```

<a id="sym-739895"></a>

## FRigVMActionMenuBuilderImpl::FMenuSectionDefinition::MakeMenuItems

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuBuilder.cpp, строка 255 · function

```
TArray<TSharedPtr<FEdGraphSchemaAction>> FRigVMActionMenuBuilderImpl::FMenuSectionDefinition::MakeMenuItems(FBlueprintActionInfo & DatabaseAction)
```

Границы Ctags · строки 255–274

```
257 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMenuSectionDefinition::MakeMenuItems)
259 Объявляет — TSharedPtr<FEdGraphSchemaAction> UnBoundMenuEntry;
260 Объявляет — bool bPassedFilter = !Filter.IsFiltered(DatabaseAction);
262 Если (!UnBoundMenuEntry.IsValid() && bPassedFilter)
264   Записывает в UnBoundMenuEntry значение ItemFactory.MakeActionMenuItem(DatabaseAction)
267 Объявляет — TArray< TSharedPtr<FEdGraphSchemaAction> > MenuItems;
268 Если (UnBoundMenuEntry.IsValid())
270   Вызывает MenuItems.Add(UnBoundMenuEntry)
273 Возвращает MenuItems
```

<a id="sym-739896"></a>

## FRigVMActionMenuBuilder::FRigVMActionMenuBuilder

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuBuilder.cpp, строка 282 · function

```
FRigVMActionMenuBuilder::FRigVMActionMenuBuilder(EConfigFlags ConfigFlags)
```

AST · строки 282–286

```
284 Записывает в bUsePendingActionList значение !!(ConfigFlags & EConfigFlags::UseTimeSlicing)
285 Записывает в MenuItemListAddHelper значение MakeShared<FRigVMActionMenuBuilderImpl::FMenuItemListAddHelper>()
```

<a id="sym-739897"></a>

## FRigVMActionMenuBuilder::Empty

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuBuilder.cpp, строка 289 · function

```
void FRigVMActionMenuBuilder::Empty()
```

AST · строки 289–293

```
291 Вызывает FGraphActionListBuilderBase::Empty()
292 Вызывает MenuSections.Empty()
```

<a id="sym-739898"></a>

## FRigVMActionMenuBuilder::AddMenuSection

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuBuilder.cpp, строка 296 · function

```
void FRigVMActionMenuBuilder::AddMenuSection(FBlueprintActionFilter const & Filter,FText const & Heading)
```

AST · строки 296–304

```
298 Объявляет — using namespace FRigVMActionMenuBuilderImpl;
300 Объявляет — TSharedRef<FMenuSectionDefinition> SectionDescRef = MakeShareable(new FMenuSectionDefinition(Filter));
301 Вызывает SectionDescRef->SetSectionHeading(Heading)
303 Вызывает MenuSections.Add(SectionDescRef)
```

<a id="sym-739899"></a>

## FRigVMActionMenuBuilder::RebuildActionList

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuBuilder.cpp, строка 307 · function

```
void FRigVMActionMenuBuilder::RebuildActionList()
```

AST · строки 307–350

```
309 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRigVMActionMenuBuilder::RebuildActionList)
311 Объявляет — using namespace FRigVMActionMenuBuilderImpl;
313 Вызывает FGraphActionListBuilderBase::Empty()
315 Объявляет — FBlueprintActionDatabase& ActionDatabase = FBlueprintActionDatabase::Get();
316 Объявляет — FBlueprintActionDatabase::FActionRegistry const& ActionRegistry = ActionDatabase.GetAllActions();
318 Если (bUsePendingActionList)
320   Вызывает MenuItemListAddHelper->Reset(ActionRegistry.Num())
323 Цикл — for (auto Iterator(ActionRegistry.CreateConstIterator()); Iterator; ++Iterator)
325   Объявляет — const FObjectKey& ObjKey = Iterator->Key;
326   Объявляет — const FBlueprintActionDatabase::FActionList& ActionList = Iterator->Value;
328   Если (UObject* ActionObject = ObjKey.ResolveObjectPtr())
330     Перебор — for (UBlueprintNodeSpawner const* NodeSpawner : ActionList)
332       Объявляет — FBlueprintActionInfo BlueprintAction(ActionObject, NodeSpawner);
334       Если (bUsePendingActionList)
336         Вызывает MenuItemListAddHelper->AddPendingAction(MoveTemp(BlueprintAction))
338       Иначе
340         Вызывает MakeMenuItems(BlueprintAction)
344   Иначе
347     Вызывает ActionDatabase.DeferredRemoveEntry(ObjKey)
```

<a id="sym-739900"></a>

## FRigVMActionMenuBuilder::MakeMenuItems

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuBuilder.cpp, строка 352 · function

```
void FRigVMActionMenuBuilder::MakeMenuItems(FBlueprintActionInfo & InAction)
```

AST · строки 352–363

```
354 Объявляет — using namespace FRigVMActionMenuBuilderImpl;
356 Перебор — for (TSharedRef<FMenuSectionDefinition> const& MenuSection : MenuSections)
358   Перебор — for (TSharedPtr<FEdGraphSchemaAction> MenuEntry : MenuSection->MakeMenuItems(InAction))
360     Вызывает AddAction(MenuEntry)
```

<a id="sym-739901"></a>

## FRigVMActionMenuBuilder::GetNumPendingActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuBuilder.cpp, строка 365 · function

```
int32 FRigVMActionMenuBuilder::GetNumPendingActions() const
```

Возвращает результат MenuItemListAddHelper->GetNumPendingActions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 365–368

```
367 Возвращает MenuItemListAddHelper->GetNumPendingActions()
```

<a id="sym-739902"></a>

## FRigVMActionMenuBuilder::GetPendingActionsProgress

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuBuilder.cpp, строка 370 · function

```
float FRigVMActionMenuBuilder::GetPendingActionsProgress() const
```

AST · строки 370–377

```
372 Объявляет — const float NumPendingActions = static_cast<float>(MenuItemListAddHelper->GetNumPendingActions());
373 Объявляет — const float NumTotalAddedActions = static_cast<float>(MenuItemListAddHelper->GetNumTotalAddedActions());
375 Вызывает check(NumTotalAddedActions > 0.0f)
376 Возвращает 1.0f - (NumPendingActions / NumTotalAddedActions)
```

<a id="sym-739903"></a>

## FRigVMActionMenuBuilder::ProcessPendingActions

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuBuilder.cpp, строка 379 · function

```
bool FRigVMActionMenuBuilder::ProcessPendingActions()
```

AST · строки 379–407

```
381 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRigVMActionMenuBuilder::ProcessPendingActions)
383 Объявляет — using namespace FRigVMActionMenuBuilderImpl;
385 Объявляет — bool bProcessedActions = false;
386 Объявляет — const double StartTime = FPlatformTime::Seconds();
387 Объявляет — const float MaxTimeThresholdSeconds = static_cast<float>(GetDefault<UBlueprintEditorSettings>()->ContextMenuTimeSlicingThresholdMs) / 1000.0f;
389 Объявляет — FBlueprintActionInfo* CurrentAction = MenuItemListAddHelper->GetNextAction();
390 Цикл с условием — while (CurrentAction)
392   Записывает в bProcessedActions значение true
394   Вызывает MakeMenuItems(*CurrentAction)
396   Если ((FPlatformTime::Seconds() - StartTime) < MaxTimeThresholdSeconds)
398     Записывает в CurrentAction значение MenuItemListAddHelper->GetNextAction()
400   Иначе
402     Выходит из ближайшего цикла или switch — break;
406 Возвращает bProcessedActions
```

<a id="sym-739904"></a>

## FBlueprintMenuActionItemImpl::DirtyBlueprintFromNewNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuItem.cpp, строка 50 · prototype

```
void FBlueprintMenuActionItemImpl::DirtyBlueprintFromNewNode(UEdGraphNode * SpawnedNode)
```

[Разбор связанной реализации](symbols-0740.md#sym-739908)

Комментарий исходника

```
Utility function for marking blueprints dirty and recompiling them after 
a node has been added.

@param  SpawnedNode	The node that was just added to the blueprint.
```

<a id="sym-739905"></a>

## FBlueprintMenuActionItemImpl::InvokeAction

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuItem.cpp, строка 61 · prototype

```
UEdGraphNode * FBlueprintMenuActionItemImpl::InvokeAction(const UBlueprintNodeSpawner * Action,UEdGraph * ParentGraph,FVector2D const Location,IBlueprintNodeBinder::FBindingSet const & Bindings,bool & bOutNewNode)
```

[Разбор связанной реализации](symbols-0740.md#sym-739909)

Комментарий исходника

```
@param  Action			The action you wish to invoke.
@param  ParentGraph		The graph you want the action to spawn a node into.
@param  Location			The position in the graph that you want the node spawned.
@param  Bindings			Any bindings you want applied after the node has been spawned.
@return The spawned node (could be an existing one if the event was already placed).
```

<a id="sym-739906"></a>

## FBlueprintMenuActionItemImpl::IsNodeLinked

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuItem.cpp, строка 70 · prototype

```
bool FBlueprintMenuActionItemImpl::IsNodeLinked(UEdGraphPin * LeadingPin,UEdGraphNode & Node)
```

[Разбор связанной реализации](symbols-0740.md#sym-739910)

Комментарий исходника

```
@param  LeadingPin    
@param  Node    
@return
```

<a id="sym-739907"></a>

## FBlueprintMenuActionItemImpl::AutowireSpawnedNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuItem.cpp, строка 80 · prototype

```
UEdGraphNode * FBlueprintMenuActionItemImpl::AutowireSpawnedNodes(UEdGraphPin * FromPin,const TArray<UEdGraphNode * > & GraphNodes,TArray<UEdGraphNode * > & NewNodes)
```

[Разбор связанной реализации](symbols-0740.md#sym-739911)

Комментарий исходника

```
@param  ParentGraph    
@param  FromPin    
@param  SpawnedNodesBeginIndex    
@return
```

<a id="sym-739908"></a>

## FBlueprintMenuActionItemImpl::DirtyBlueprintFromNewNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuItem.cpp, строка 84 · function

```
void FBlueprintMenuActionItemImpl::DirtyBlueprintFromNewNode(UEdGraphNode * SpawnedNode)
```

AST · строки 84–113

```
86 Если (!SpawnedNode)
88   Завершает вызов без значения
90 Объявляет — UEdGraph const* const NodeGraph = SpawnedNode->GetGraph();
91 Вызывает check(NodeGraph != nullptr)
93 Объявляет — FRigVMEditorAssetInterfacePtr Blueprint = FRigVMBlueprintUtils::FindAssetForGraph(NodeGraph);
94 Вызывает check(Blueprint != nullptr)
96 Если (!Blueprint || !SpawnedNode)
98   Завершает вызов без значения
101 Объявляет — UK2Node* K2Node = Cast<UK2Node>(SpawnedNode);
105 Если ((K2Node == nullptr) || K2Node->NodeCausesStructuralBlueprintChange())
107   Вызывает Blueprint->MarkAssetAsStructurallyModified()
109 Иначе
111   Вызывает Blueprint->MarkAssetAsModified()
```

<a id="sym-739909"></a>

## FBlueprintMenuActionItemImpl::InvokeAction

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuItem.cpp, строка 116 · function

```
UEdGraphNode * FBlueprintMenuActionItemImpl::InvokeAction(const UBlueprintNodeSpawner * Action,UEdGraph * ParentGraph,FVector2D const Location,IBlueprintNodeBinder::FBindingSet const & Bindings,bool & bOutNewNode)
```

AST · строки 116–140

```
118 Объявляет — int32 const PreSpawnNodeCount = ParentGraph->Nodes.Num();
120 Объявляет — UEdGraphNode* SpawnedNode = Action->Invoke(ParentGraph, Bindings, Location);
123 Объявляет — const bool bNewNode = PreSpawnNodeCount < ParentGraph->Nodes.Num();
124 Записывает в bOutNewNode значение bNewNode
125 Если (bNewNode)
127   Вызывает check(SpawnedNode != nullptr)
128   Вызывает SpawnedNode->SnapToGrid(SNodePanel::GetSnapGridSize())
130   Вызывает FBlueprintEditorUtils::AnalyticsTrackNewNode(SpawnedNode)
134 Иначе
134   Если (SpawnedNode != nullptr)
136     Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(SpawnedNode)
139 Возвращает SpawnedNode
```

<a id="sym-739910"></a>

## FBlueprintMenuActionItemImpl::IsNodeLinked

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuItem.cpp, строка 143 · function

```
bool FBlueprintMenuActionItemImpl::IsNodeLinked(UEdGraphPin * LeadingPin,UEdGraphNode & Node)
```

AST · строки 143–169

```
145 Объявляет — const EEdGraphPinDirection PinDirection = LeadingPin->Direction;
147 Перебор — for (UEdGraphPin* Link : LeadingPin->LinkedTo)
149   Объявляет — UEdGraphNode* LinkNode = Link->GetOwningNode();
150   Если (LinkNode == &Node)
152     Возвращает true
155   Перебор — for (UEdGraphPin* NodePin : LinkNode->Pins)
157     Если (NodePin->Direction != PinDirection)
159       Переходит к следующей итерации — continue;
162     Если (IsNodeLinked(NodePin, Node))
164       Возвращает true
168 Возвращает false
```

<a id="sym-739911"></a>

## FBlueprintMenuActionItemImpl::AutowireSpawnedNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuItem.cpp, строка 172 · function

```
UEdGraphNode * FBlueprintMenuActionItemImpl::AutowireSpawnedNodes(UEdGraphPin * FromPin,const TArray<UEdGraphNode * > & GraphNodes,TArray<UEdGraphNode * > & OrderedNewNodes)
```

AST · строки 172–217

```
174 Объявляет — const EEdGraphPinDirection PinDirection = FromPin->Direction;
176 Вызывает OrderedNewNodes.Sort([PinDirection](UEdGraphNode& Lhs, UEdGraphNode& Rhs)->bool { for (UEdGraphPin* NodePin : Rhs.Pins) { if (NodePin->Direction != PinDirection) { continue; } if (IsNodeLinked(NodePin, Lhs)) { return false; } } return true; })
194 Объявляет — int32 const PreAutowireConnectionCount = FromPin->LinkedTo.Num();
196 Объявляет — UEdGraphPin* OldPinLink = nullptr;
197 Если (PreAutowireConnectionCount > 0)
199   Записывает в OldPinLink значение FromPin->LinkedTo[0]
202 Перебор — for (UEdGraphNode* NewNode : OrderedNewNodes)
204   Вызывает NewNode->AutowireNewNode(FromPin)
206   Объявляет — int32 const NewConnectionCount = FromPin->LinkedTo.Num();
207   Если (NewConnectionCount == 0)
209     Переходит к следующей итерации — continue;
211   Иначе
211     Если ((NewConnectionCount != PreAutowireConnectionCount) || (FromPin->LinkedTo[0] != OldPinLink))
213       Возвращает NewNode
216 Возвращает nullptr
```

<a id="sym-739912"></a>

## FBlueprintMenuActionItemImpl::AutowireSpawnedNodes::__anon05873a100102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuItem.cpp, строка 177 · function

```
bool FBlueprintMenuActionItemImpl::AutowireSpawnedNodes::__anon05873a100102(UEdGraphNode& Lhs, UEdGraphNode& Rhs)
```

Лямбда AST · строки 177–191

```
176 Захват лямбды — [PinDirection]
178 Перебор — for (UEdGraphPin* NodePin : Rhs.Pins)
180   Если (NodePin->Direction != PinDirection)
182     Переходит к следующей итерации — continue;
185   Если (IsNodeLinked(NodePin, Lhs))
187     Возвращает false
190 Возвращает true
```

<a id="sym-739913"></a>

## FRigVMActionMenuItem::FRigVMActionMenuItem

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuItem.cpp, строка 224 · function

```
FRigVMActionMenuItem::FRigVMActionMenuItem(UBlueprintNodeSpawner const * NodeSpawner,FBlueprintActionUiSpec const & UiSpec,IBlueprintNodeBinder::FBindingSet const & InBindings,FText InNodeCategory,int32 InGrouping)
```

AST · строки 224–232

```
225 Инициализирует — : FEdGraphSchemaAction(MoveTemp(InNodeCategory), UiSpec.MenuName, UiSpec.Tooltip, InGrouping, UiSpec.Keywords) , Action(NodeSpawner) , IconTint(UiSpec.IconTint) , IconBrush(UiSpec.Icon.GetOptionalIcon()) , Bindings(InBindings)
231 Вызывает check(Action != nullptr)
```

<a id="sym-739914"></a>

## FRigVMActionMenuItem::PerformAction

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuItem.cpp, строка 235 · function

```
UEdGraphNode * FRigVMActionMenuItem::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 235–319

```
237 Объявляет — using namespace FBlueprintMenuActionItemImpl;
238 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddNodeTransaction", "Add Node"));
240 Объявляет — FVector2f ModifiedLocation = Location;
241 Если (FromPin != nullptr)
245   Если (FromPin->Direction == EGPD_Input)
247     Объявляет — UEdGraphNode* FromNode = FromPin->GetOwningNode();
248     Вызывает check(FromNode != nullptr)
249     Объявляет — const float FromNodeX = static_cast<float>(FromNode->NodePosX);
251     Объявляет — constexpr float MinNodeDistance = 60.0f;
252     Если (MinNodeDistance > FMath::Abs(FromNodeX - Location.X))
254       Записывает в ModifiedLocation.X значение FromNodeX - MinNodeDistance
259   Вызывает FromPin->Modify()
262 Объявляет — TSet<const UEdGraphNode*> NodesToFocus;
263 Объявляет — const int32 PreSpawnNodeCount = ParentGraph->Nodes.Num();
265 Объявляет — UEdGraphNode* LastSpawnedNode = nullptr;
266 Объявляет — auto BoundObjIt = Bindings.CreateConstIterator();
267 Тело цикла — do
269   Объявляет — IBlueprintNodeBinder::FBindingSet BindingsSubset;
270   Цикл — for (; BoundObjIt && (Action->CanBindMultipleObjects() || (BindingsSubset.Num() == 0)); ++BoundObjIt)
272     Если (BoundObjIt->IsValid())
274       Вызывает BindingsSubset.Add(*BoundObjIt)
278   Объявляет — const TSet<UEdGraphNode*> OldNodes(ParentGraph->Nodes);
280   Объявляет — bool bNewNode = false;
281   Записывает в LastSpawnedNode значение InvokeAction(Action, ParentGraph, FDeprecateSlateVector2D(ModifiedLocation), BindingsSubset, /*out*/ bNewNode)
283   Объявляет — TArray<UEdGraphNode*> NewNodes = TSet<UEdGraphNode*>(ParentGraph->Nodes).Difference(OldNodes).Array();
286   Вызывает NodesToFocus.Add(LastSpawnedNode)
290   Если (FromPin != nullptr)
294     Вызывает FBlueprintMenuActionItemImpl::AutowireSpawnedNodes(FromPin, ParentGraph->Nodes, NewNodes)
297   Если (bNewNode)
299     Вызывает DirtyBlueprintFromNewNode(LastSpawnedNode)
303   Обновляет ModifiedLocation.Y операцией += с UEdGraphSchema_K2::EstimateNodeHeight(LastSpawnedNode)
267 Условие продолжения — (BoundObjIt)
307 Если (bSelectNewNode)
309   Объявляет — const int32 PostSpawnCount = ParentGraph->Nodes.Num();
310   Цикл — for (int32 NodeIndex = PreSpawnNodeCount; NodeIndex < PostSpawnCount; ++NodeIndex)
312     Вызывает NodesToFocus.Add(ParentGraph->Nodes[NodeIndex])
314   Вызывает ParentGraph->SelectNodeSet(NodesToFocus, /*bFromUI =*/true)
318 Возвращает LastSpawnedNode
```

<a id="sym-739915"></a>

## FRigVMActionMenuItem::PerformAction

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuItem.cpp, строка 322 · function

```
UEdGraphNode * FRigVMActionMenuItem::PerformAction(UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 322–338

```
324 Объявляет — UEdGraphPin* FromPin = nullptr;
325 Если (FromPins.Num() > 0)
327   Записывает в FromPin значение FromPins[0]
330 Объявляет — UEdGraphNode* SpawnedNode = PerformAction(ParentGraph, FromPin, Location, bSelectNewNode);
332 Цикл — for (int32 PinIndex = 1; PinIndex < FromPins.Num(); ++PinIndex)
334   Вызывает SpawnedNode->AutowireNewNode(FromPins[PinIndex])
337 Возвращает SpawnedNode
```

<a id="sym-739916"></a>

## FRigVMActionMenuItem::AddReferencedObjects

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuItem.cpp, строка 341 · function

```
void FRigVMActionMenuItem::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 341–348

```
343 Вызывает FEdGraphSchemaAction::AddReferencedObjects(Collector)
347 Вызывает Collector.AddReferencedObject(Action)
```

<a id="sym-739917"></a>

## FRigVMActionMenuItem::GetRawAction

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuItem.cpp, строка 351 · function

```
UBlueprintNodeSpawner const * FRigVMActionMenuItem::GetRawAction() const
```

AST · строки 351–354

```
353 Возвращает Action
```

<a id="sym-739918"></a>

## FRigVMActionMenuItem::GetMenuIcon

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuItem.cpp, строка 356 · function

```
FSlateBrush const * FRigVMActionMenuItem::GetMenuIcon(FSlateColor & ColorOut)
```

AST · строки 356–360

```
358 Записывает в ColorOut значение IconTint
359 Возвращает IconBrush
```

<a id="sym-739919"></a>

## FRigVMActionMenuUtils::MakeContextMenu

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuUtils.cpp, строка 17 · function

```
void FRigVMActionMenuUtils::MakeContextMenu(FBlueprintActionContext const & Context,bool bIsContextSensitive,uint32 ClassTargetMask,FRigVMActionMenuBuilder & MenuOut)
```

AST · строки 17–39

```
19 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRigVMActionMenuUtils::MakeContextMenu)
21 Объявляет — FBlueprintActionFilter::EFlags FilterFlags = FBlueprintActionFilter::BPFILTER_NoFlags;
22 Объявляет — FBlueprintActionFilter MainMenuFilter(FilterFlags);
23 Записывает в MainMenuFilter.Context значение Context
24 Вызывает MainMenuFilter.Context.SelectedObjects.Empty()
30 Вызывает MenuOut.Empty()
32 Вызывает MenuOut.AddMenuSection(MainMenuFilter, FText::GetEmpty())
38 Вызывает MenuOut.RebuildActionList()
```

<a id="sym-739920"></a>

## FRigVMActionMenuUtils::ExtractNodeTemplateFromAction

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuUtils.cpp, строка 42 · function

```
const UK2Node * FRigVMActionMenuUtils::ExtractNodeTemplateFromAction(const TSharedPtr<FEdGraphSchemaAction> & PaletteAction)
```

AST · строки 42–50

```
44 Если (PaletteAction.IsValid())
46   Возвращает ExtractNodeTemplateFromAction(*PaletteAction)
49 Возвращает nullptr
```

<a id="sym-739921"></a>

## FRigVMActionMenuUtils::ExtractNodeTemplateFromAction

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMActionMenuUtils.cpp, строка 52 · function

```
const UK2Node * FRigVMActionMenuUtils::ExtractNodeTemplateFromAction(const FEdGraphSchemaAction & PaletteAction)
```

AST · строки 52–63

```
54 Объявляет — UK2Node const* TemplateNode = nullptr;
55 Объявляет — FName const ActionId = PaletteAction.GetTypeId();
56 Если (ActionId == FRigVMActionMenuItem::StaticGetTypeId())
58   Объявляет — const FRigVMActionMenuItem& NewNodeActionMenuItem = (const FRigVMActionMenuItem&)PaletteAction;
59   Записывает в TemplateNode значение Cast<UK2Node>(NewNodeActionMenuItem.GetRawAction()->GetTemplateNode())
62 Возвращает TemplateNode
```

<a id="sym-739922"></a>

## FRigVMClassSettingsDetailCustomization::MakeInstance

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMClassSettingsDetailCustomization.cpp, строка 14 · function

```
TSharedRef<IDetailCustomization> FRigVMClassSettingsDetailCustomization::MakeInstance(TSharedPtr<IRigVMEditor> InEditor)
```

AST · строки 14–31

```
16 Объявляет — const TArray<UObject*>* Objects = (InEditor.IsValid() ? InEditor->GetObjectsCurrentlyBeingEdited() : nullptr);
17 Если (Objects && Objects->Num() == 1)
19   Если (FRigVMEditorAssetInterfacePtr Blueprint = (*Objects)[0])
21     Возвращает MakeShareable(new FRigVMClassSettingsDetailCustomization(InEditor, Blueprint))
23   Иначе
23     Если ((*Objects)[0]->Implements<URigVMRuntimeAssetInterface>())
25       Объявляет — TScriptInterface<IRigVMRuntimeAssetInterface> RuntimeAsset = (*Objects)[0];
26       Возвращает MakeShareable(new FRigVMClassSettingsDetailCustomization(InEditor, RuntimeAsset->GetEditorOnlyData()))
30 Возвращает MakeShareable(new FRigVMClassSettingsDetailCustomization((TSharedPtr<IRigVMEditor>)nullptr, FRigVMEditorAssetInterfacePtr(nullptr)))
```

<a id="sym-739923"></a>

## FRigVMClassSettingsDetailCustomization::FRigVMClassSettingsDetailCustomization

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMClassSettingsDetailCustomization.cpp, строка 33 · function

```
FRigVMClassSettingsDetailCustomization::FRigVMClassSettingsDetailCustomization(TSharedPtr<IRigVMEditor> InEditor,FRigVMEditorAssetInterfacePtr Asset)
```

AST · строки 33–36

```
34 Инициализирует — : EditorPtr(InEditor) , AssetPtr(Asset)
36 Пустое тело функции.
```

<a id="sym-739924"></a>

## FRigVMClassSettingsDetailCustomization::CustomizeDetails

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMClassSettingsDetailCustomization.cpp, строка 38 · function

```
void FRigVMClassSettingsDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 38–76

```
40 Объявляет — TSharedPtr<IRigVMEditor> Editor = EditorPtr.Pin();
41 Если (!Editor.IsValid())
43   Завершает вызов без значения
46 Объявляет — TStrongObjectPtr<UObject> AssetObj = AssetPtr.GetWeakObjectPtr().Pin();
47 Объявляет — FRigVMEditorAssetInterfacePtr Asset;
48 Если (AssetObj.IsValid())
50   Записывает в Asset значение AssetObj.Get()
52 Иначе
54   Завершает вызов без значения
57 Если (Editor->IsDetailsPanelEditingClassDefaults())
59   Вызывает CustomizeDefaults(DetailLayout, Editor, Asset)
61 Иначе
63   Вызывает CustomizeSettings(DetailLayout, Editor, Asset)
66 Если (TSharedPtr<class SRigVMDetailsInspector> Inspector = Editor->GetRigVMInspector())
68   Объявляет — TSharedPtr<IDetailsView> DetailsView;
69   Записывает в DetailsView значение Editor->GetRigVMInspector()->GetPropertyView()
71   Если (DetailsView.IsValid())
73     Вызывает DetailsView->OnFinishedChangingProperties().AddSP(this, &FRigVMClassSettingsDetailCustomization::OnFinishedChangingSettings)
```

<a id="sym-739925"></a>

## FRigVMClassSettingsDetailCustomization::CustomizeSettings

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMClassSettingsDetailCustomization.cpp, строка 78 · function

```
void FRigVMClassSettingsDetailCustomization::CustomizeSettings(IDetailLayoutBuilder & DetailLayout,TSharedPtr<IRigVMEditor> Editor,FRigVMEditorAssetInterfacePtr Asset)
```

AST · строки 78–110

```
80 Вызывает DetailLayout.HideCategory(TEXT("Default"))
83 Объявляет — IDetailCategoryBuilder& UserInterfaceCategory = DetailLayout.EditCategory("User Interface", LOCTEXT("UserInterfaceCategory", "User Interface"));
85 Объявляет — FRigVMEdGraphDisplaySettings& DisplaySettings = Asset->GetRigGraphDisplaySettings();
86 Объявляет — TSharedPtr<FStructOnScope> StructOnScope = MakeShared<FStructOnScope>(DisplaySettings.StaticStruct(), (uint8*) &DisplaySettings);
87 Вызывает UserInterfaceCategory.AddExternalStructure(StructOnScope)
91 Объявляет — IDetailCategoryBuilder& VMCategory = DetailLayout.EditCategory("VM", LOCTEXT("VMCategory", "VM"));
95 Объявляет — FAddPropertyParams AddPropertyParams;
96 Вызывает VMCategory.AddExternalObjectProperty({Asset.GetObject()}, GET_MEMBER_NAME_CHECKED(URigVMEditorAsset, CompileSettings), EPropertyLocation::Default, AddPropertyParams)
103 Объявляет — IDetailCategoryBuilder& PythonCategory = DetailLayout.EditCategory("Python", LOCTEXT("PythonCategory", "Python"));
105 Операция — PythonCategory.AddCustomRow(LOCTEXT("PythonButtons", "Python")) [ SNew(SRigVMPythonLogDetails, Asset) ]
```

<a id="sym-739926"></a>

## FRigVMClassSettingsDetailCustomization::CustomizeDefaults

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMClassSettingsDetailCustomization.cpp, строка 112 · function

```
void FRigVMClassSettingsDetailCustomization::CustomizeDefaults(IDetailLayoutBuilder & DetailLayout,TSharedPtr<IRigVMEditor> Editor,FRigVMEditorAssetInterfacePtr Asset)
```

AST · строки 112–134

```
114 Вызывает DetailLayout.HideCategory(TEXT("VM"))
115 Вызывает DetailLayout.HideCategory(TEXT("Variant"))
116 Вызывает DetailLayout.HideCategory(TEXT("Dependencies"))
118 Объявляет — IDetailCategoryBuilder& VariablesCategory = DetailLayout.EditCategory("Variables", LOCTEXT("VariablesCategory", "Variables"));
119 Если (FRigVMPropertyBag* InstancedPropertyBag = Asset->GetVariablesPropertyBag())
121   Объявляет — FStructView StructView = InstancedPropertyBag->GetMutableValue();
122   Если (StructView.IsValid())
124     Объявляет — TSharedRef<FStructOnScope> StructOnScope = MakeShared<FStructOnScope>( StructView.GetScriptStruct(), StructView.GetMemory() );
128     Объявляет — FAddPropertyParams Params;
129     Вызывает Params.HideRootObjectNode(true)
130     Вызывает Params.CreateCategoryNodes(true)
131     Вызывает VariablesCategory.AddExternalStructureProperty(StructOnScope, NAME_None, EPropertyLocation::Default, Params)
```

<a id="sym-739927"></a>

## FRigVMClassSettingsDetailCustomization::OnFinishedChangingSettings

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMClassSettingsDetailCustomization.cpp, строка 136 · function

```
void FRigVMClassSettingsDetailCustomization::OnFinishedChangingSettings(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 136–155

```
138 Объявляет — TSharedPtr<IRigVMEditor> Editor = EditorPtr.Pin();
139 Если (!Editor)
141   Завершает вызов без значения
144 Объявляет — TStrongObjectPtr<UObject> AssetObj = AssetPtr.GetWeakObjectPtr().Pin();
145 Если (!AssetObj)
147   Завершает вызов без значения
150 Если (FRigVMEditorAssetInterfacePtr Asset = AssetObj.Get())
152   Вызывает Asset->MarkAssetAsModified()
153   Вызывает Asset->RecompileVM()
```

<a id="sym-739928"></a>

## FRigVMCommentNodeDetailCustomization::CustomizeDetails

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMCommentNodeDetailCustomization.cpp, строка 20 · function

```
void FRigVMCommentNodeDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 20–125

```
22 Вызывает ObjectsBeingCustomized.Reset()
24 Объявляет — TArray<TWeakObjectPtr<UObject>> DetailObjects;
25 Вызывает DetailBuilder.GetObjectsBeingCustomized(DetailObjects)
26 Перебор — for(TWeakObjectPtr<UObject> DetailObject : DetailObjects)
28   Объявляет — URigVMCommentNode* Node = CastChecked<URigVMCommentNode>(DetailObject.Get());
29   Вызывает ObjectsBeingCustomized.Add(Node)
32 Если (!ObjectsBeingCustomized.IsEmpty() && ObjectsBeingCustomized[0].IsValid())
34   Если (IRigVMEditorAssetInterface* InterfacePtr = ObjectsBeingCustomized[0]->GetImplementingOuter<IRigVMEditorAssetInterface>())
36     Записывает в BlueprintBeingCustomized значение InterfacePtr->GetObject()
40 Объявляет — IDetailCategoryBuilder& Category = DetailBuilder.EditCategory(TEXT("Comment Node"));
42 Объявляет — const UEdGraphSchema* Schema = GetDefault<URigVMEdGraphSchema>();
44 Объявляет — const FSlateFontInfo DetailFontInfo = IDetailLayoutBuilder::GetDetailFont();
45 Операция — Category.AddCustomRow( LOCTEXT("CommentNodeText", "Comment Text") ) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("CommentNodeText", "Comment Text")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MaxDesiredWidth(250.0f) [ SNew(SEditableTextBox) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FRigVMCommentNodeDetailCustomization::GetText) .OnTextCommitted(this, &FRigVMCommentNodeDetailCustomization::SetText) ]
61 Операция — Category.AddCustomRow( LOCTEXT("CommentNodeColor", "Comment Color") ) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("CommentNodeColor", "Comment Color")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MaxDesiredWidth(250.0f) [ SNew(SColorBlock) .Color(this, &FRigVMCommentNodeDetailCustomization::GetColor) .OnMouseButtonDown(this, &FRigVMCommentNodeDetailCustomization::OnChooseColor) .AlphaBackgroundBrush(FAppStyle::Get().GetBrush("ColorPicker.RoundedAlphaBackground")) .ShowBackgroundForAlpha(true) .AlphaDisplayMode(EColorBlockAlphaDisplayMode::Ignore) .Size(FVector2D(70.0f, 20.0f)) .CornerRadius(FVector4(4.0f,4.0f,4.0f,4.0f)) ]
81 Операция — Category.AddCustomRow( LOCTEXT("CommentNodeShowBubble", "Show Bubble") ) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("CommentNodeShowBubble", "Show Bubble")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MaxDesiredWidth(250.0f) [ SNew(SCheckBox) .IsChecked(this, &FRigVMCommentNodeDetailCustomization::IsShowingBubbleEnabled) .OnCheckStateChanged(this, &FRigVMCommentNodeDetailCustomization::OnShowingBubbleStateChanged) ]
96 Операция — Category.AddCustomRow( LOCTEXT("CommentNodeColorBubble", "Color Bubble") ) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("CommentNodeColorBubble", "Color Bubble")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MaxDesiredWidth(250.0f) [ SNew(SCheckBox) .IsChecked(this, &FRigVMCommentNodeDetailCustomization::IsColorBubbleEnabled) .OnCheckStateChanged(this, &FRigVMCommentNodeDetailCustomization::OnColorBubbleStateChanged) ]
111 Операция — Category.AddCustomRow( LOCTEXT("CommentNodeFontSize", "Font Size") ) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("CommentNodeFontSize", "Font Size")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MaxDesiredWidth(250.0f) [ SNew(SNumericEntryBox<int32>) .Value(this, &FRigVMCommentNodeDetailCustomization::GetFontSize) .OnValueCommitted(this, &FRigVMCommentNodeDetailCustomization::OnFontSizeChanged) ]
```

<a id="sym-739929"></a>

## FRigVMCommentNodeDetailCustomization::CleanupInvalidObjects

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMCommentNodeDetailCustomization.cpp, строка 127 · function

```
void FRigVMCommentNodeDetailCustomization::CleanupInvalidObjects() const
```

AST · строки 127–133

```
129 Записывает в ObjectsBeingCustomized значение ObjectsBeingCustomized.FilterByPredicate([](const TWeakObjectPtr<URigVMCommentNode>& InNode) { return InNode.IsValid(); })
```

<a id="sym-739930"></a>

## FRigVMCommentNodeDetailCustomization::CleanupInvalidObjects::__anon60251f530102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMCommentNodeDetailCustomization.cpp, строка 130 · function

```
FRigVMCommentNodeDetailCustomization::CleanupInvalidObjects::__anon60251f530102(const TWeakObjectPtr<URigVMCommentNode>& InNode)
```

Лямбда AST · строки 130–132

```
129 Захват лямбды — []
131 Возвращает InNode.IsValid()
```

<a id="sym-739931"></a>

## FRigVMCommentNodeDetailCustomization::GetValuesFromNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMCommentNodeDetailCustomization.cpp, строка 135 · function

```
void FRigVMCommentNodeDetailCustomization::GetValuesFromNode(TWeakObjectPtr<URigVMCommentNode> WeakNode)
```

AST · строки 135–144

```
137 Если (TStrongObjectPtr<URigVMCommentNode> Node = WeakNode.Pin())
139   Записывает в CommentText значение Node->GetCommentText()
140   Записывает в bShowingBubble значение Node->GetCommentBubbleVisible()
141   Записывает в bBubbleColorEnabled значение Node->GetCommentColorBubble()
142   Записывает в FontSize значение Node->GetCommentFontSize()
```

<a id="sym-739932"></a>

## FRigVMCommentNodeDetailCustomization::SetValues

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMCommentNodeDetailCustomization.cpp, строка 146 · function

```
void FRigVMCommentNodeDetailCustomization::SetValues(TWeakObjectPtr<URigVMCommentNode> WeakNode)
```

AST · строки 146–156

```
148 Если (BlueprintBeingCustomized)
150   Если (TStrongObjectPtr<URigVMCommentNode> Node = WeakNode.Pin())
152     Объявляет — URigVMController* Controller = BlueprintBeingCustomized->GetController(Node->GetGraph());
153     Вызывает Controller->SetCommentText(Node.Get(), CommentText, FontSize, bShowingBubble, bBubbleColorEnabled, true, true)
```

<a id="sym-739933"></a>

## FRigVMCommentNodeDetailCustomization::GetText

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMCommentNodeDetailCustomization.cpp, строка 158 · function

```
FText FRigVMCommentNodeDetailCustomization::GetText() const
```

AST · строки 158–178

```
160 Вызывает CleanupInvalidObjects()
161 Если (!ObjectsBeingCustomized.IsEmpty())
163   Объявляет — FString Value = ObjectsBeingCustomized[0]->GetCommentText();
164   Цикл — for (int32 i=1; i<ObjectsBeingCustomized.Num(); ++i)
166     Если (ObjectsBeingCustomized[i].IsValid())
168       Если (!Value.Equals(ObjectsBeingCustomized[i]->GetCommentText()))
170         Записывает в Value значение TEXT("Multiple Values")
171         Выходит из ближайшего цикла или switch — break;
175   Возвращает FText::FromString(Value)
177 Возвращает FText::GetEmpty()
```

<a id="sym-739934"></a>

## FRigVMCommentNodeDetailCustomization::SetText

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMCommentNodeDetailCustomization.cpp, строка 180 · function

```
void FRigVMCommentNodeDetailCustomization::SetText(const FText & InNewText,ETextCommit::Type InCommitType)
```

AST · строки 180–189

```
182 Вызывает CleanupInvalidObjects()
183 Перебор — for (TWeakObjectPtr<URigVMCommentNode> WeakNode : ObjectsBeingCustomized)
185   Вызывает GetValuesFromNode(WeakNode)
186   Записывает в CommentText значение InNewText.ToString()
187   Вызывает SetValues(WeakNode)
```

<a id="sym-739935"></a>

## FRigVMCommentNodeDetailCustomization::GetColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMCommentNodeDetailCustomization.cpp, строка 191 · function

```
FLinearColor FRigVMCommentNodeDetailCustomization::GetColor() const
```

AST · строки 191–211

```
193 Вызывает CleanupInvalidObjects()
194 Если (!ObjectsBeingCustomized.IsEmpty())
196   Объявляет — FLinearColor Value = ObjectsBeingCustomized[0]->GetNodeColor();
197   Цикл — for (int32 i=1; i<ObjectsBeingCustomized.Num(); ++i)
199     Если (ObjectsBeingCustomized[i].IsValid())
201       Если (!Value.Equals(ObjectsBeingCustomized[i]->GetNodeColor()))
203         Записывает в Value значение FLinearColor::Black
204         Выходит из ближайшего цикла или switch — break;
208   Возвращает Value
210 Возвращает FLinearColor::Black
```

<a id="sym-739936"></a>

## FRigVMCommentNodeDetailCustomization::OnChooseColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMCommentNodeDetailCustomization.cpp, строка 213 · function

```
FReply FRigVMCommentNodeDetailCustomization::OnChooseColor(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 213–222

```
215 Объявляет — FColorPickerArgs PickerArgs;
216 Записывает в PickerArgs.bUseAlpha значение false
217 Записывает в PickerArgs.DisplayGamma значение TAttribute<float>::Create(TAttribute<float>::FGetter::CreateUObject(GEngine, &UEngine::GetDisplayGamma))
218 Записывает в PickerArgs.InitialColor значение GetColor()
219 Записывает в PickerArgs.OnColorCommitted значение FOnLinearColorValueChanged::CreateSP(this, &FRigVMCommentNodeDetailCustomization::OnColorPicked)
220 Вызывает OpenColorPicker(PickerArgs)
221 Возвращает FReply::Handled()
```

<a id="sym-739937"></a>

## FRigVMCommentNodeDetailCustomization::OnColorPicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMCommentNodeDetailCustomization.cpp, строка 224 · function

```
void FRigVMCommentNodeDetailCustomization::OnColorPicked(FLinearColor LinearColor)
```

AST · строки 224–239

```
226 Если (BlueprintBeingCustomized)
228   Вызывает CleanupInvalidObjects()
229   Перебор — for (TWeakObjectPtr<URigVMCommentNode> WeakNode : ObjectsBeingCustomized)
231     Если (TStrongObjectPtr<URigVMCommentNode> Node = WeakNode.Pin())
233       Объявляет — URigVMController* Controller = BlueprintBeingCustomized->GetController(Node->GetGraph());
234       Вызывает Controller->SetNodeColor(Node.Get(), LinearColor, true, true)
```

<a id="sym-739938"></a>

## FRigVMCommentNodeDetailCustomization::IsShowingBubbleEnabled

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMCommentNodeDetailCustomization.cpp, строка 241 · function

```
ECheckBoxState FRigVMCommentNodeDetailCustomization::IsShowingBubbleEnabled() const
```

AST · строки 241–261

```
243 Вызывает CleanupInvalidObjects()
244 Если (!ObjectsBeingCustomized.IsEmpty())
246   Объявляет — bool Value = ObjectsBeingCustomized[0]->GetCommentBubbleVisible();
247   Цикл — for (int32 i=1; i<ObjectsBeingCustomized.Num(); ++i)
249     Если (ObjectsBeingCustomized[i].IsValid())
251       Если (Value != (ObjectsBeingCustomized[i]->GetCommentBubbleVisible()))
253         Записывает в Value значение false
254         Выходит из ближайшего цикла или switch — break;
258   Возвращает Value ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
260 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-739939"></a>

## FRigVMCommentNodeDetailCustomization::OnShowingBubbleStateChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMCommentNodeDetailCustomization.cpp, строка 263 · function

```
void FRigVMCommentNodeDetailCustomization::OnShowingBubbleStateChanged(ECheckBoxState InValue)
```

AST · строки 263–272

```
265 Вызывает CleanupInvalidObjects()
266 Перебор — for (TWeakObjectPtr<URigVMCommentNode> WeakNode : ObjectsBeingCustomized)
268   Вызывает GetValuesFromNode(WeakNode)
269   Записывает в bShowingBubble значение InValue == ECheckBoxState::Checked ? true : false
270   Вызывает SetValues(WeakNode)
```

<a id="sym-739940"></a>

## FRigVMCommentNodeDetailCustomization::IsColorBubbleEnabled

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMCommentNodeDetailCustomization.cpp, строка 274 · function

```
ECheckBoxState FRigVMCommentNodeDetailCustomization::IsColorBubbleEnabled() const
```

AST · строки 274–294

```
276 Вызывает CleanupInvalidObjects()
277 Если (!ObjectsBeingCustomized.IsEmpty())
279   Объявляет — bool Value = ObjectsBeingCustomized[0]->GetCommentColorBubble();
280   Цикл — for (int32 i=1; i<ObjectsBeingCustomized.Num(); ++i)
282     Если (ObjectsBeingCustomized[i].IsValid())
284       Если (Value != (ObjectsBeingCustomized[i]->GetCommentColorBubble()))
286         Записывает в Value значение false
287         Выходит из ближайшего цикла или switch — break;
291   Возвращает Value ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
293 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-739941"></a>

## FRigVMCommentNodeDetailCustomization::OnColorBubbleStateChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMCommentNodeDetailCustomization.cpp, строка 296 · function

```
void FRigVMCommentNodeDetailCustomization::OnColorBubbleStateChanged(ECheckBoxState InValue)
```

AST · строки 296–305

```
298 Вызывает CleanupInvalidObjects()
299 Перебор — for (TWeakObjectPtr<URigVMCommentNode> WeakNode : ObjectsBeingCustomized)
301   Вызывает GetValuesFromNode(WeakNode)
302   Записывает в bBubbleColorEnabled значение InValue == ECheckBoxState::Checked ? true : false
303   Вызывает SetValues(WeakNode)
```

<a id="sym-739942"></a>

## FRigVMCommentNodeDetailCustomization::GetFontSize

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMCommentNodeDetailCustomization.cpp, строка 307 · function

```
TOptional<int> FRigVMCommentNodeDetailCustomization::GetFontSize() const
```

AST · строки 307–326

```
309 Вызывает CleanupInvalidObjects()
310 Если (!ObjectsBeingCustomized.IsEmpty())
312   Объявляет — TOptional<int32> Value = ObjectsBeingCustomized[0]->GetCommentFontSize();
313   Цикл — for (int32 i=1; i<ObjectsBeingCustomized.Num(); ++i)
315     Если (ObjectsBeingCustomized[i].IsValid())
317       Если (Value != (ObjectsBeingCustomized[i]->GetCommentFontSize()))
319         Возвращает TOptional<int32>()
323   Возвращает Value
325 Возвращает TOptional<int32>()
```

<a id="sym-739943"></a>

## FRigVMCommentNodeDetailCustomization::OnFontSizeChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMCommentNodeDetailCustomization.cpp, строка 328 · function

```
void FRigVMCommentNodeDetailCustomization::OnFontSizeChanged(int32 InValue,ETextCommit::Type Arg)
```

AST · строки 328–337

```
330 Вызывает CleanupInvalidObjects()
331 Перебор — for (TWeakObjectPtr<URigVMCommentNode> WeakNode : ObjectsBeingCustomized)
333   Вызывает GetValuesFromNode(WeakNode)
334   Записывает в FontSize значение InValue
335   Вызывает SetValues(WeakNode)
```

<a id="sym-739944"></a>

## FRigVMCompilerResultsTabSummoner::FRigVMCompilerResultsTabSummoner

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMCompilerResultsTabSummoner.cpp, строка 11 · function

```
FRigVMCompilerResultsTabSummoner::FRigVMCompilerResultsTabSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp)
```

AST · строки 11–21

```
12 Инициализирует — : FWorkflowTabFactory(TabID(), InHostingApp)
14 Записывает в TabLabel значение LOCTEXT("CompilerResultsTabTitle", "Compiler Results")
15 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.CompilerResults")
17 Записывает в bIsSingleton значение true
19 Записывает в ViewMenuDescription значение LOCTEXT("CompilerResultsView", "Compiler Results")
20 Записывает в ViewMenuTooltip значение LOCTEXT("CompilerResultsView_ToolTip", "Show compiler results of all functions and variables")
```

<a id="sym-739945"></a>

## FRigVMCompilerResultsTabSummoner::CreateTabBody

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMCompilerResultsTabSummoner.cpp, строка 24 · function

```
TSharedRef<SWidget> FRigVMCompilerResultsTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 24–29

```
26 Объявляет — TSharedPtr<FRigVMNewEditor> EditorPtr = StaticCastSharedPtr<FRigVMNewEditor>(HostingApp.Pin());
28 Возвращает EditorPtr->GetCompilerResults()
```

<a id="sym-739946"></a>

## FRigVMDetailsInspectorTabSummoner::FRigVMDetailsInspectorTabSummoner

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMDetailsInspectorTabSummoner.cpp, строка 9 · function

```
FRigVMDetailsInspectorTabSummoner::FRigVMDetailsInspectorTabSummoner(const TSharedRef<FRigVMNewEditor> & InRigVMEditor)
```

AST · строки 9–20

```
10 Инициализирует — : FWorkflowTabFactory(TabID(), InRigVMEditor.Get().GetHostingApp()) , RigVMEditor(InRigVMEditor)
13 Записывает в TabLabel значение LOCTEXT("RigVMDetailsInspectorTabLabel", "Details")
14 Записывает в TabIcon значение FSlateIcon(TEXT("RigVMEditorStyle"), "DetailsInspector.TabIcon")
16 Записывает в bIsSingleton значение true
18 Записывает в ViewMenuDescription значение LOCTEXT("RigVMDetailsInspector_ViewMenu_Desc", "Details")
19 Записывает в ViewMenuTooltip значение LOCTEXT("RigVMDetailsInspector_ViewMenu_ToolTip", "Show the RigVM Details tab")
```

<a id="sym-739947"></a>

## FRigVMDetailsInspectorTabSummoner::CreateTabBody

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMDetailsInspectorTabSummoner.cpp, строка 22 · function

```
TSharedRef<SWidget> FRigVMDetailsInspectorTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 22–30

```
24 Объявляет — TSharedRef<SRigVMDetailsInspector> Inspector = SNew(SRigVMDetailsInspector) .Editor(RigVMEditor) .OnFinishedChangingProperties(FOnFinishedChangingProperties::FDelegate::CreateSP(RigVMEditor.Pin().Get(), &FRigVMNewEditor::OnFinishedChangingProperties));
28 Вызывает RigVMEditor.Pin()->SetInspector(Inspector)
29 Возвращает Inspector
```

<a id="sym-739948"></a>

## FRigVMDetailsInspectorTabSummoner::SpawnTab

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMDetailsInspectorTabSummoner.cpp, строка 32 · function

```
TSharedRef<SDockTab> FRigVMDetailsInspectorTabSummoner::SpawnTab(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 32–42

```
34 Объявляет — TSharedRef<SDockTab> Tab = FWorkflowTabFactory::SpawnTab(Info);
36 Объявляет — TSharedPtr<FRigVMNewEditor> BlueprintEditorPtr = StaticCastSharedPtr<FRigVMNewEditor>(HostingApp.Pin());
37 Вызывает BlueprintEditorPtr->GetRigVMInspector()->SetOwnerTab(Tab)
39 Вызывает BlueprintEditorPtr->GetRigVMInspector()->GetPropertyView()->SetHostTabManager(Info.TabManager)
41 Возвращает Tab
```

<a id="sym-739949"></a>

## URigVMDetailsViewWrapperObject::URigVMDetailsViewWrapperObject

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMDetailsViewWrapperObject.cpp, строка 29 · function

```
URigVMDetailsViewWrapperObject::URigVMDetailsViewWrapperObject()
```

AST · строки 29–32

```
30 Инициализирует — : bIsSettingValue(false)
31 Пустое тело функции.
```

<a id="sym-739950"></a>

## URigVMDetailsViewWrapperObject::GetClassForStruct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMDetailsViewWrapperObject.cpp, строка 34 · function

```
UClass * URigVMDetailsViewWrapperObject::GetClassForStruct(UScriptStruct * InStruct,bool bCreateIfNeeded) const
```

AST · строки 34–184

```
36 Вызывает check(InStruct != nullptr)
38 Если (UClass** ExistingClass = InfoToClass.Find(InStruct))
42   Если (OutdatedClassToRecreate.Contains(*ExistingClass))
44     Вызывает OutdatedClassToRecreate.Remove(*ExistingClass)
46     Вызывает InfoToClass.Remove(InStruct)
47     Вызывает ClassToInfo.Remove(*ExistingClass)
49     Объявляет — FString DiscardedWrapperClassName;
50     Объявляет — static int32 DiscardedWrapperClassIndex = 0;
51     Тело цикла — do
53       Записывает в DiscardedWrapperClassName значение FString::Printf(TEXT("%s_%d"), DiscardedWrapperClassTemplateName, DiscardedWrapperClassIndex++)
54       Если (StaticFindObjectFast(nullptr, GetTransientPackage(), *DiscardedWrapperClassName) == nullptr)
56         Выходит из ближайшего цикла или switch — break;
51     Условие продолжения — (DiscardedWrapperClassIndex < INT_MAX)
61     Вызывает (*ExistingClass)->Rename(*DiscardedWrapperClassName, GetTransientPackage(), REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
63     Вызывает (*ExistingClass)->RemoveFromRoot()
65   Иначе
67     Возвращает *ExistingClass
71 Если (!bCreateIfNeeded)
73   Возвращает nullptr
76 Объявляет — UClass* SuperClass = GetClass();
77 Объявляет — const FName WrapperClassName(FString::Printf(TEXT("%s_%s"), *SuperClass->GetName(), *InStruct->GetStructCPPName()));
79 Объявляет — UClass* WrapperClass = NewObject<UClass>( GetTransientPackage(), WrapperClassName, RF_Public | RF_Transient );
86 Вызывает WrapperClass->AddToRoot()
89 Вызывает WrapperClass->PurgeClass(false)
90 Записывает в WrapperClass->PropertyLink значение SuperClass->PropertyLink
92 Вызывает WrapperClass->SetSuperStruct(SuperClass)
93 Записывает в WrapperClass->ClassWithin значение UObject::StaticClass()
94 Записывает в WrapperClass->ClassConfigName значение SuperClass->ClassConfigName
95 Обновляет WrapperClass->ClassFlags операцией |= с CLASS_NotPlaceable | CLASS_Hidden
96 Вызывает WrapperClass->SetMetaData(TEXT("DisplayName"), *InStruct->GetDisplayNameText().ToString())
98 Операция — struct Local { static bool IsStructHashable(const UScriptStruct* InStructType) { if (InStructType->IsNative()) { return InStructType->GetCppStructOps() && InStructType->GetCppStructOps()->HasGetTypeHash(); } else { for (TFieldIterator<FProperty> It(InStructType); It; ++It) { if (CastField<FBoolProperty>(*It)) { continue; } else if (!It->HasAllPropertyFlags(CPF_HasGetValueTypeHash)) { return false; } } return true; } } }
125 Объявляет — FField::FLinkedListBuilder PropertyListBuilder(&WrapperClass->ChildProperties);
127 Цикл — for (TFieldIterator<FProperty> PropertyIt(InStruct); PropertyIt; ++PropertyIt)
129   Объявляет — const FProperty* InProperty = *PropertyIt;
130   Объявляет — FProperty* NewProperty = CastFieldChecked<FProperty>(FField::Duplicate(InProperty, WrapperClass, InProperty->GetFName()));
131   Вызывает check(NewProperty)
132   Вызывает FField::CopyMetaData(InProperty, NewProperty)
134   Если (NewProperty->HasMetaData(TEXT("Input")) || NewProperty->HasMetaData(TEXT("Visible")))
137     Объявляет — bool bIsEditable = true;
138     Если (FStructProperty* StructProperty = CastField<FStructProperty>(NewProperty))
140       Если (StructProperty->Struct->IsChildOf(FRigVMExecutePin::StaticStruct()))
142         Записывает в bIsEditable значение false
146     Если (bIsEditable)
148       Вызывает NewProperty->SetPropertyFlags(NewProperty->GetPropertyFlags() | CPF_Edit)
152   Вызывает PropertyListBuilder.AppendNoTerminate(*NewProperty)
156 Вызывает WrapperClass->Bind()
157 Вызывает WrapperClass->StaticLink(true)
160 Вызывает WrapperClass->AssembleReferenceTokenStream()
162 Вызывает InfoToClass.Add(InStruct, WrapperClass)
163 Вызывает ClassToInfo.Add(WrapperClass, InStruct)
165 Объявляет — UObject* CDO = WrapperClass->GetDefaultObject(true);
166 Вызывает CDO->AddToRoot()
169 Объявляет — TSharedPtr<FStructOnScope> DefaultStruct = MakeShareable(new FStructOnScope(InStruct));
170 Вызывает CopyPropertiesForUnrelatedStructs((uint8*)CDO, WrapperClass, DefaultStruct->GetStructMemory(), DefaultStruct->GetStruct())
172 Ветка препроцессора — #if WITH_EDITOR
173   Если (InStruct->IsChildOf(FRigVMGraphVariableDescription::StaticStruct()))
175     Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
176     Если (!PropertyEditorModule.GetClassNameToDetailLayoutNameMap().Contains(WrapperClassName))
178       Вызывает PropertyEditorModule.RegisterCustomClassLayout(WrapperClassName, FOnGetDetailCustomizationInstance::CreateStatic(&FRigVMLocalVariableDetailCustomization::MakeInstance))
183 Возвращает WrapperClass
```

<a id="sym-739951"></a>

## URigVMDetailsViewWrapperObject::GetClassForStruct::Local::IsStructHashable

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMDetailsViewWrapperObject.cpp, строка 100 · function

```
bool URigVMDetailsViewWrapperObject::GetClassForStruct::Local::IsStructHashable(const UScriptStruct * InStructType)
```

AST · строки 100–121

```
102 Если (InStructType->IsNative())
104   Возвращает InStructType->GetCppStructOps() && InStructType->GetCppStructOps()->HasGetTypeHash()
106 Иначе
108   Цикл — for (TFieldIterator<FProperty> It(InStructType); It; ++It)
110     Если (CastField<FBoolProperty>(*It))
112       Переходит к следующей итерации — continue;
114     Иначе
114       Если (!It->HasAllPropertyFlags(CPF_HasGetValueTypeHash))
116         Возвращает false
119   Возвращает true
```

<a id="sym-739952"></a>

## URigVMDetailsViewWrapperObject::MakeInstance

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMDetailsViewWrapperObject.cpp, строка 186 · function

```
URigVMDetailsViewWrapperObject * URigVMDetailsViewWrapperObject::MakeInstance(UClass * InWrapperObjectClass,UObject * InOuter,UScriptStruct * InStruct,uint8 * InStructMemory,UObject * InSubject)
```

AST · строки 186–209

```
188 Вызывает check(InWrapperObjectClass != nullptr)
189 Вызывает check(InStruct != nullptr)
191 Записывает в InOuter значение InOuter == nullptr ? GetTransientPackage() : InOuter
193 Объявляет — const URigVMDetailsViewWrapperObject* CDO = CastChecked<URigVMDetailsViewWrapperObject>(InWrapperObjectClass->GetDefaultObject());
194 Объявляет — const UClass* WrapperClass = CDO->GetClassForStruct(InStruct);
195 Если (WrapperClass == nullptr)
197   Возвращает nullptr
200 Объявляет — URigVMDetailsViewWrapperObject* Instance = GetOrCreateNewInstance(WrapperClass, InOuter);
202 Если (Instance)
204   Вызывает Instance->SetContent(InStructMemory, InStruct)
205   Вызывает Instance->SetSubject(InSubject)
208 Возвращает Instance
```

<a id="sym-739953"></a>

## URigVMDetailsViewWrapperObject::GetWrappedStruct

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMDetailsViewWrapperObject.cpp, строка 211 · function

```
UScriptStruct * URigVMDetailsViewWrapperObject::GetWrappedStruct() const
```

AST · строки 211–214

```
213 Возвращает ClassToInfo.FindChecked(GetClass()).ScriptStruct
```

<a id="sym-739954"></a>

## URigVMDetailsViewWrapperObject::GetClassForNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMDetailsViewWrapperObject.cpp, строка 216 · function

```
UClass * URigVMDetailsViewWrapperObject::GetClassForNodes(TArray<URigVMNode * > InNodes,bool bCreateIfNeeded) const
```

AST · строки 216–649

```
218 Если (InNodes.IsEmpty())
220   Возвращает nullptr
223 Объявляет — static TArray<ERigVMPinDirection> PinDirectionsToCheck = { ERigVMPinDirection::IO, ERigVMPinDirection::Input, ERigVMPinDirection::Visible };
230 Объявляет — TArray<UScriptStruct*> UnitStructs;
231 Объявляет — TArray<const FRigVMDispatchFactory*> DispatchFactories;
232 Объявляет — TArray<const FRigVMGraphFunctionIdentifier> FunctionIdentifiers;
234 Объявляет — const UClass* NodeClass = InNodes[0]->GetClass();
235 Объявляет — bool bMatchingNodes = true;
236 Перебор — for(URigVMNode* Node : InNodes)
238   Если (URigVMUnitNode* UnitNode = Cast<URigVMUnitNode>(Node))
240     Если (UScriptStruct* ScriptStruct = UnitNode->GetScriptStruct())
242       Вызывает UnitStructs.AddUnique(ScriptStruct)
245   Иначе
245     Если (URigVMDispatchNode* DispatchNode = Cast<URigVMDispatchNode>(Node))
247       Если (const FRigVMDispatchFactory* Factory = DispatchNode->GetFactory())
249         Вызывает DispatchFactories.AddUnique(Factory)
252     Иначе
252       Если (URigVMFunctionReferenceNode* FunctionReferenceNode = Cast<URigVMFunctionReferenceNode>(Node))
254         Вызывает FunctionIdentifiers.AddUnique(FunctionReferenceNode->GetReferencedFunctionHeader().LibraryPointer)
257   Если (NodeClass != Node->GetClass())
259     Записывает в bMatchingNodes значение false
263 Если (bMatchingNodes)
265   Если (!UnitStructs.IsEmpty())
267     Записывает в bMatchingNodes значение UnitStructs.Num() == 1
269   Иначе
269     Если (!DispatchFactories.IsEmpty())
271       Записывает в bMatchingNodes значение DispatchFactories.Num() == 1
273     Иначе
273       Если (!FunctionIdentifiers.IsEmpty())
275         Записывает в bMatchingNodes значение FunctionIdentifiers.Num() == 1
280 Объявляет — TArray<URigVMPin*> PinsToInspect;
282 Перебор — for(const ERigVMPinDirection PinDirectionToCheck : PinDirectionsToCheck)
284   Перебор — for(URigVMPin* Pin : InNodes[0]->GetPins())
286     Если (Pin->IsExecuteContext())
288       Переходит к следующей итерации — continue;
291     Если (Pin->GetDirection() != PinDirectionToCheck)
293       Переходит к следующей итерации — continue;
296     Объявляет — bool bInspectPin = true;
298     Цикл — for(int32 NodeIndex=1; NodeIndex<InNodes.Num(); NodeIndex++)
300       Объявляет — URigVMPin* OtherPin = InNodes[NodeIndex]->FindPin(Pin->GetName());
301       Если (OtherPin == nullptr)
303         Записывает в bInspectPin значение false
304         Выходит из ближайшего цикла или switch — break;
307       Если (Pin->GetCPPType() != OtherPin->GetCPPType())
309         Записывает в bInspectPin значение false
310         Выходит из ближайшего цикла или switch — break;
314     Если (bInspectPin)
316       Вызывает PinsToInspect.Add(Pin)
321 Объявляет — TArray<FString> PinNotations;
322 Перебор — for(URigVMPin* Pin : PinsToInspect)
324   Вызывает PinNotations.Add(FString::Printf(TEXT("%s %s"), *Pin->GetCPPType(), *Pin->GetName()))
327 Объявляет — FString Notation = FString::Join(PinNotations, TEXT(", "));
328 Если (UnitStructs.Num() > 0)
331   Вызывает Algo::Sort(UnitStructs, [](UScriptStruct* A, UScriptStruct* B) -> bool { return A->GetStructCPPName() > B->GetStructCPPName(); })
336   Объявляет — TArray<FString> StructNames;
337   Перебор — for(UScriptStruct* UnitStruct : UnitStructs)
339     Вызывает StructNames.Add(UnitStruct->GetStructCPPName())
341   Записывает в Notation значение FString::Printf(TEXT("%s(%s)"), *FString::Join(StructNames, TEXT("|")), *Notation)
343 Если (DispatchFactories.Num() > 0)
346   Вызывает Algo::Sort(DispatchFactories, [](const FRigVMDispatchFactory* A, const FRigVMDispatchFactory* B) -> bool { return B->GetFactoryName().LexicalLess(A->GetFactoryName()); })
351   Объявляет — TArray<FString> FactoryNames;
352   Перебор — for(const FRigVMDispatchFactory* Factory : DispatchFactories)
354     Вызывает FactoryNames.Add(Factory->GetFactoryName().ToString())
356   Записывает в Notation значение FString::Printf(TEXT("%s(%s)"), *FString::Join(FactoryNames, TEXT("|")), *Notation)
358 Если (FunctionIdentifiers.Num() > 0)
361   Вызывает Algo::Sort(FunctionIdentifiers, [](const FRigVMGraphFunctionIdentifier& A, const FRigVMGraphFunctionIdentifier& B) -> bool { return A.GetLibraryNodePath() > B.GetLibraryNodePath(); })
366   Объявляет — TArray<FString> IdentifierStrings;
367   Перебор — for(const FRigVMGraphFunctionIdentifier& Identifier : FunctionIdentifiers)
369     Вызывает IdentifierStrings.Add(Identifier.GetLibraryNodePath())
371   Записывает в Notation значение FString::Printf(TEXT("%s(%s)"), *FString::Join(IdentifierStrings, TEXT("|")), *Notation)
374 Объявляет — const FPerClassInfo PerClassInfo(Notation);
375 Если (UClass** ExistingClass = InfoToClass.Find(PerClassInfo))
379   Если (OutdatedClassToRecreate.Contains(*ExistingClass))
381     Вызывает OutdatedClassToRecreate.Remove(*ExistingClass)
383     Вызывает InfoToClass.Remove(PerClassInfo)
384     Вызывает ClassToInfo.Remove(*ExistingClass)
386     Объявляет — FString DiscardedWrapperClassName;
387     Объявляет — static int32 DiscardedWrapperClassIndex = 0;
388     Тело цикла — do
390       Записывает в DiscardedWrapperClassName значение FString::Printf(TEXT("%s_%d"), DiscardedWrapperClassTemplateName, DiscardedWrapperClassIndex++)
391       Если (StaticFindObjectFast(nullptr, GetTransientPackage(), *DiscardedWrapperClassName) == nullptr)
393         Выходит из ближайшего цикла или switch — break;
388     Условие продолжения — (DiscardedWrapperClassIndex < INT_MAX)
398     Вызывает (*ExistingClass)->Rename(*DiscardedWrapperClassName, GetTransientPackage(), REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
400     Вызывает (*ExistingClass)->RemoveFromRoot()
402   Иначе
404     Возвращает *ExistingClass
408 Если (!bCreateIfNeeded)
410   Возвращает nullptr
413 Объявляет — UClass* SuperClass = GetClass();
414 Объявляет — const int32 HashForNotation = (int32)GetTypeHash(PerClassInfo);
415 Объявляет — const FName WrapperClassName(FString::Printf(TEXT("%s_%d"), *SuperClass->GetName(), HashForNotation));
417 Объявляет — UClass* WrapperClass = NewObject<UClass>( GetTransientPackage(), WrapperClassName, RF_Public | RF_Transient );
424 Вызывает WrapperClass->AddToRoot()
427 Вызывает WrapperClass->PurgeClass(false)
428 Записывает в WrapperClass->PropertyLink значение SuperClass->PropertyLink
430 Вызывает WrapperClass->SetSuperStruct(SuperClass)
431 Записывает в WrapperClass->ClassWithin значение UObject::StaticClass()
432 Записывает в WrapperClass->ClassConfigName значение SuperClass->ClassConfigName
433 Обновляет WrapperClass->ClassFlags операцией |= с CLASS_NotPlaceable | CLASS_Hidden
435 Вызывает WrapperClass->SetMetaData(TEXT("DisplayName"), TEXT("RigVM Node"))
438 Объявляет — FField::FLinkedListBuilder PropertyListBuilder(&WrapperClass->ChildProperties);
440 Перебор — for(URigVMPin* Pin : PinsToInspect)
442   Объявляет — FProperty* Property = nullptr;
443   Объявляет — FProperty** ElementProperty = &Property;
444   Объявляет — FFieldVariant PropertyOwner = WrapperClass;
446   Объявляет — const FString CPPType = Pin->GetCPPType();
447   Объявляет — FString BaseCPPType = CPPType;
448   Если (RigVMTypeUtils::IsArrayType(CPPType))
450     Записывает в BaseCPPType значение RigVMTypeUtils::BaseTypeFromArrayType(CPPType)
453     Объявляет — FArrayProperty* ArrayProperty = new FArrayProperty(PropertyOwner, Pin->GetFName());
454     Записывает в Property значение ArrayProperty
455     Записывает в ElementProperty значение &ArrayProperty->Inner
456     Записывает в PropertyOwner значение ArrayProperty
459     Если (RigVMTypeUtils::IsArrayType(BaseCPPType))
461       Записывает в BaseCPPType значение RigVMTypeUtils::BaseTypeFromArrayType(BaseCPPType)
464       Объявляет — FArrayProperty* InnerArrayProperty = new FArrayProperty(PropertyOwner, Pin->GetFName());
465       Записывает в (*ElementProperty) значение InnerArrayProperty
466       Записывает в ElementProperty значение &InnerArrayProperty->Inner
467       Записывает в PropertyOwner значение InnerArrayProperty
471   Если (BaseCPPType.Equals(RigVMTypeUtils::BoolType, ESearchCase::IgnoreCase))
473     Записывает в (*ElementProperty) значение new FBoolProperty(PropertyOwner, Pin->GetFName())
475   Иначе
475     Если (BaseCPPType.Equals(RigVMTypeUtils::Int32Type, ESearchCase::IgnoreCase) || BaseCPPType.Equals(RigVMTypeUtils::IntType, ESearchCase::IgnoreCase))
478       Записывает в (*ElementProperty) значение new FIntProperty(PropertyOwner, Pin->GetFName())
480     Иначе
480       Если (BaseCPPType.Equals(RigVMTypeUtils::FloatType, ESearchCase::IgnoreCase))
482         Записывает в (*ElementProperty) значение new FFloatProperty(PropertyOwner, Pin->GetFName())
484       Иначе
484         Если (BaseCPPType.Equals(RigVMTypeUtils::DoubleType, ESearchCase::IgnoreCase))
486           Записывает в (*ElementProperty) значение new FDoubleProperty(PropertyOwner, Pin->GetFName())
488         Иначе
488           Если (BaseCPPType.Equals(RigVMTypeUtils::FStringType, ESearchCase::IgnoreCase))
490             Записывает в (*ElementProperty) значение new FStrProperty(PropertyOwner, Pin->GetFName())
492           Иначе
492             Если (BaseCPPType.Equals(RigVMTypeUtils::FNameType, ESearchCase::IgnoreCase))
494               Записывает в (*ElementProperty) значение new FNameProperty(PropertyOwner, Pin->GetFName())
496             Иначе
496               Если (Pin->GetCPPTypeObject())
498                 Если (UEnum* Enum = Cast<UEnum>(Pin->GetCPPTypeObject()))
500                   Объявляет — FByteProperty* ByteProperty = new FByteProperty(PropertyOwner, Pin->GetFName());
501                   Записывает в ByteProperty->Enum значение Enum
502                   Записывает в (*ElementProperty) значение ByteProperty
504                 Иначе
504                   Если (UClass* Class = Cast<UClass>(Pin->GetCPPTypeObject()))
506                     Объявляет — const bool bIsClass = RigVMTypeUtils::IsUClassType(Pin->GetCPPType());
507                     Если (bIsClass)
509                       Объявляет — FClassProperty* ClassProperty = new FClassProperty(PropertyOwner, Pin->GetFName());
510                       Записывает в ClassProperty->MetaClass значение Class
511                       Записывает в (*ElementProperty) значение ClassProperty
513                     Иначе
515                       Объявляет — FObjectProperty* ObjectProperty = new FObjectProperty(PropertyOwner, Pin->GetFName());
516                       Записывает в ObjectProperty->PropertyClass значение Class
517                       Записывает в (*ElementProperty) значение ObjectProperty
520                   Иначе
520                     Если (UScriptStruct* ScriptStruct = Cast<UScriptStruct>(Pin->GetCPPTypeObject()))
522                       Объявляет — FStructProperty* StructProperty = new FStructProperty(PropertyOwner, Pin->GetFName());
523                       Записывает в StructProperty->Struct значение ScriptStruct
524                       Записывает в (*ElementProperty) значение StructProperty
528   Если (Property == nullptr)
530     Возвращает nullptr
532   Если (ElementProperty && *ElementProperty == nullptr)
534     Возвращает nullptr
536   Вызывает Property->SetPropertyFlags(CPF_Edit)
538   Перебор — for(UScriptStruct* UnitStruct : UnitStructs)
540     Если (const FProperty* UnitProperty = UnitStruct->FindPropertyByName(Property->GetFName()))
542       Если (Property->SameType(UnitProperty))
544         Вызывает FField::CopyMetaData(UnitProperty, Property)
545         Выходит из ближайшего цикла или switch — break;
550   Вызывает Property->SetMetaData(TEXT("Category"), TEXT("Nodes"))
552   Вызывает PropertyListBuilder.AppendNoTerminate(*Property)
556 Вызывает WrapperClass->Bind()
557 Вызывает WrapperClass->StaticLink(true)
560 Вызывает WrapperClass->AssembleReferenceTokenStream()
562 Вызывает InfoToClass.Add(PerClassInfo, WrapperClass)
563 Вызывает ClassToInfo.Add(WrapperClass, PerClassInfo)
565 Объявляет — URigVMDetailsViewWrapperObject* CDO = Cast<URigVMDetailsViewWrapperObject>(WrapperClass->GetDefaultObject(true));
566 Вызывает CDO->AddToRoot()
569 Если (UnitStructs.Num() > 0)
571   Объявляет — UScriptStruct* UnitStruct = UnitStructs[0];
572   Объявляет — FStructOnScope DefaultStructScope(UnitStruct);
573   Объявляет — const FRigVMStruct* DefaultStruct = (const FRigVMStruct*)DefaultStructScope.GetStructMemory();
575   Цикл — for (TFieldIterator<FProperty> UnitProperty(UnitStruct); UnitProperty; ++UnitProperty)
577     Если (FProperty* Property = WrapperClass->FindPropertyByName(UnitProperty->GetFName()))
579       Если (Property->SameType(*UnitProperty))
581         Объявляет — const uint8* SourceMemory = UnitProperty->ContainerPtrToValuePtr<uint8>(DefaultStruct);
582         Объявляет — uint8* TargetMemory = Property->ContainerPtrToValuePtr<uint8>(CDO);
583         Вызывает Property->CopyCompleteValue(TargetMemory, SourceMemory)
589 Если (bMatchingNodes)
591   Если (DispatchFactories.Num() > 0)
593     Объявляет — const FRigVMDispatchFactory* Factory = DispatchFactories[0];
595     Перебор — for(URigVMPin* Pin : PinsToInspect)
597       Объявляет — const FString DefaultValue = Factory->GetArgumentDefaultValue(Pin->GetFName(), Pin->GetTypeIndex());
598       Если (!DefaultValue.IsEmpty())
600         Если (FProperty* Property = WrapperClass->FindPropertyByName(Pin->GetFName()))
602           Объявляет — uint8* TargetMemory = Property->ContainerPtrToValuePtr<uint8>(CDO);
605           Объявляет — FRigVMPinDefaultValueImportErrorContext ErrorPipe;
606           Вызывает Property->ImportText_Direct(*DefaultValue, TargetMemory, CDO, PPF_None, &ErrorPipe)
612   Если (FunctionIdentifiers.Num() > 0)
614     Объявляет — const FRigVMGraphFunctionIdentifier Identifier = FunctionIdentifiers[0];
615     Объявляет — const FRigVMGraphFunctionHeader Header = FRigVMGraphFunctionHeader::FindGraphFunctionHeader(Identifier);
617     Перебор — for(URigVMPin* Pin : PinsToInspect)
619       Объявляет — const FRigVMGraphFunctionArgument* Argument = Header.Arguments.FindByPredicate([Pin](const FRigVMGraphFunctionArgument& InArgument)-> bool { return InArgument.Name == Pin->GetFName(); });
623       Если (Argument)
625         Если (!Argument->DefaultValue.IsEmpty())
627           Если (FProperty* Property = WrapperClass->FindPropertyByName(Pin->GetFName()))
629             Объявляет — uint8* TargetMemory = Property->ContainerPtrToValuePtr<uint8>(CDO);
632             Объявляет — FRigVMPinDefaultValueImportErrorContext ErrorPipe;
633             Вызывает Property->ImportText_Direct(*Argument->DefaultValue, TargetMemory, CDO, PPF_None, &ErrorPipe)
642 Ветка препроцессора — #if WITH_EDITOR
643   Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
644   Вызывает EditModule.RegisterCustomClassLayout(WrapperClass->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FRigVMWrappedNodeDetailCustomization::MakeInstance))
648 Возвращает WrapperClass
```

<a id="sym-739955"></a>

## URigVMDetailsViewWrapperObject::GetClassForNodes::__anona413aae70102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMDetailsViewWrapperObject.cpp, строка 332 · function

```
bool URigVMDetailsViewWrapperObject::GetClassForNodes::__anona413aae70102(UScriptStruct* A, UScriptStruct* B)
```

Лямбда AST · строки 332–334

```
331 Захват лямбды — []
333 Возвращает A->GetStructCPPName() > B->GetStructCPPName()
```

<a id="sym-739956"></a>

## URigVMDetailsViewWrapperObject::GetClassForNodes::__anona413aae70202

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMDetailsViewWrapperObject.cpp, строка 347 · function

```
bool URigVMDetailsViewWrapperObject::GetClassForNodes::__anona413aae70202(const FRigVMDispatchFactory* A, const FRigVMDispatchFactory* B)
```

Лямбда AST · строки 347–349

```
346 Захват лямбды — []
348 Возвращает B->GetFactoryName().LexicalLess(A->GetFactoryName())
```

<a id="sym-739957"></a>

## URigVMDetailsViewWrapperObject::GetClassForNodes::__anona413aae70302

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMDetailsViewWrapperObject.cpp, строка 362 · function

```
bool URigVMDetailsViewWrapperObject::GetClassForNodes::__anona413aae70302(const FRigVMGraphFunctionIdentifier& A, const FRigVMGraphFunctionIdentifier& B)
```

Лямбда AST · строки 362–364

```
361 Захват лямбды — []
363 Возвращает A.GetLibraryNodePath() > B.GetLibraryNodePath()
```

<a id="sym-739958"></a>

## URigVMDetailsViewWrapperObject::GetClassForNodes::__anona413aae70402

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMDetailsViewWrapperObject.cpp, строка 620 · function

```
bool URigVMDetailsViewWrapperObject::GetClassForNodes::__anona413aae70402(const FRigVMGraphFunctionArgument& InArgument)
```

Лямбда AST · строки 620–622

```
619 Захват лямбды — [Pin]
621 Возвращает InArgument.Name == Pin->GetFName()
```

<a id="sym-739959"></a>

## URigVMDetailsViewWrapperObject::MakeInstance

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMDetailsViewWrapperObject.cpp, строка 651 · function

```
URigVMDetailsViewWrapperObject * URigVMDetailsViewWrapperObject::MakeInstance(UClass * InWrapperObjectClass,UObject * InOuter,TArray<URigVMNode * > InNodes,URigVMNode * InSubject)
```

AST · строки 651–674

```
653 Записывает в InOuter значение InOuter == nullptr ? GetTransientPackage() : InOuter
655 Объявляет — const URigVMDetailsViewWrapperObject* CDO = CastChecked<URigVMDetailsViewWrapperObject>(InWrapperObjectClass->GetDefaultObject());
656 Объявляет — const UClass* WrapperClass = CDO->GetClassForNodes(InNodes);
657 Если (WrapperClass == nullptr)
659   Возвращает nullptr
662 Объявляет — URigVMDetailsViewWrapperObject* Instance = GetOrCreateNewInstance(WrapperClass, InOuter);
664 Если (Instance)
666   Вызывает Instance->SetContent(InSubject)
667   Вызывает Instance->SetSubject(InSubject)
669   Вызывает InSubject->GetGraph()->OnModified().AddUObject(Instance, &URigVMDetailsViewWrapperObject::HandleModifiedEvent)
672 Возвращает Instance
```

<a id="sym-739960"></a>

## URigVMDetailsViewWrapperObject::MarkOutdatedClass

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMDetailsViewWrapperObject.cpp, строка 676 · function

```
void URigVMDetailsViewWrapperObject::MarkOutdatedClass(UClass * InClass)
```

AST · строки 676–683

```
678 Если (InClass)
680   Вызывает OutdatedClassToRecreate.Add(InClass)
681   Вызывает ClearClassPool(InClass)
```

<a id="sym-739961"></a>

## URigVMDetailsViewWrapperObject::IsValidClass

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMDetailsViewWrapperObject.cpp, строка 685 · function

```
bool URigVMDetailsViewWrapperObject::IsValidClass(UClass * InClass)
```

AST · строки 685–703

```
687 Если (!InClass)
689   Возвращает false
692 Если (!InClass->IsChildOf(StaticClass()))
694   Возвращает false
697 Если (InClass->GetName().Contains(DiscardedWrapperClassTemplateName))
699   Возвращает false
702 Возвращает true
```

<a id="sym-739962"></a>

## URigVMDetailsViewWrapperObject::IsActive

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMDetailsViewWrapperObject.cpp, строка 705 · function

```
bool URigVMDetailsViewWrapperObject::IsActive() const
```

AST · строки 705–708

```
707 Возвращает SubjectPtr.IsValid() && IsValidClass(GetClass())
```

<a id="sym-739963"></a>

## URigVMDetailsViewWrapperObject::GetOrCreateNewInstance

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMDetailsViewWrapperObject.cpp, строка 710 · function

```
URigVMDetailsViewWrapperObject * URigVMDetailsViewWrapperObject::GetOrCreateNewInstance(const UClass * InWrapperObjectClass,UObject * InOuter)
```

AST · строки 710–742

```
712 Объявляет — URigVMDetailsViewWrapperObject* Instance = nullptr;
715 Если (TArray<URigVMDetailsViewWrapperObject*>* Pool = InstancePool.Find(InWrapperObjectClass))
718   Вызывает Pool->RemoveAll([](URigVMDetailsViewWrapperObject* Candidate) { return !IsValid(Candidate); })
723   Если (Pool->Num() > 0)
725     Записывает в Instance значение Pool->Pop()
728     Если (Instance->GetOuter() != InOuter)
730       Вызывает Instance->Rename(nullptr, InOuter, REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
736 Если (Instance == nullptr || !IsValid(Instance))
738   Записывает в Instance значение NewObject<URigVMDetailsViewWrapperObject>(InOuter, InWrapperObjectClass, NAME_None, RF_Public | RF_Transient | RF_TextExportTransient | RF_DuplicateTransient)
741 Возвращает Instance
```

<a id="sym-739964"></a>

## URigVMDetailsViewWrapperObject::GetOrCreateNewInstance::__anona413aae70502

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMDetailsViewWrapperObject.cpp, строка 719 · function

```
URigVMDetailsViewWrapperObject::GetOrCreateNewInstance::__anona413aae70502(URigVMDetailsViewWrapperObject* Candidate)
```

Лямбда AST · строки 719–721

```
718 Захват лямбды — []
720 Возвращает !IsValid(Candidate)
```

<a id="sym-739965"></a>

## URigVMDetailsViewWrapperObject::ReturnToPool

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMDetailsViewWrapperObject.cpp, строка 744 · function

```
void URigVMDetailsViewWrapperObject::ReturnToPool(URigVMDetailsViewWrapperObject * InInstance)
```

AST · строки 744–772

```
746 Если (!InInstance || !IsValid(InInstance))
747   Завершает вызов без значения
749 Объявляет — UClass* InstanceClass = InInstance->GetClass();
752 Если (OutdatedClassToRecreate.Contains(InstanceClass))
754   Вызывает InInstance->RemoveFromRoot()
755   Вызывает InInstance->MarkAsGarbage()
756   Завершает вызов без значения
759 Объявляет — TArray<URigVMDetailsViewWrapperObject*>& Pool = InstancePool.FindOrAdd(InstanceClass);
762 Если (Pool.Num() >= MaxPoolSizePerClass)
764   Вызывает InInstance->RemoveFromRoot()
765   Вызывает InInstance->MarkAsGarbage()
766   Завершает вызов без значения
770 Вызывает InInstance->ResetForReuse()
771 Вызывает Pool.Add(InInstance)
```

<a id="sym-739966"></a>

## URigVMDetailsViewWrapperObject::ClearClassPool

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMDetailsViewWrapperObject.cpp, строка 774 · function

```
void URigVMDetailsViewWrapperObject::ClearClassPool(UClass * InClass)
```

AST · строки 774–788

```
776 Объявляет — TArray<URigVMDetailsViewWrapperObject*> Pool;
777 Если (InstancePool.RemoveAndCopyValue(InClass, Pool))
779   Перебор — for (URigVMDetailsViewWrapperObject* Instance : Pool)
781     Если (IsValid(Instance))
783       Вызывает Instance->RemoveFromRoot()
784       Вызывает Instance->MarkAsGarbage()
```

<a id="sym-739967"></a>

## URigVMDetailsViewWrapperObject::ClearAllClassPools

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMDetailsViewWrapperObject.cpp, строка 790 · function

```
void URigVMDetailsViewWrapperObject::ClearAllClassPools()
```

AST · строки 790–805

```
793 Если (!IsEngineExitRequested())
795   Объявляет — TArray<UClass*> Keys;
796   Вызывает InstancePool.GetKeys(Keys)
798   Перебор — for (UClass* Key : Keys)
800     Вызывает ClearClassPool(Key)
804 Вызывает InstancePool.Empty()
```

<a id="sym-739968"></a>

## URigVMDetailsViewWrapperObject::GetWrappedNodeNotation

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMDetailsViewWrapperObject.cpp, строка 807 · function

```
FString URigVMDetailsViewWrapperObject::GetWrappedNodeNotation() const
```

AST · строки 807–810

```
809 Возвращает ClassToInfo.FindChecked(GetClass()).Notation
```

<a id="sym-739969"></a>

## URigVMDetailsViewWrapperObject::SetContent

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMDetailsViewWrapperObject.cpp, строка 812 · function

```
void URigVMDetailsViewWrapperObject::SetContent(const uint8 * InStructMemory,const UStruct * InStruct)
```

AST · строки 812–815

```
814 Вызывает CopyPropertiesForUnrelatedStructs((uint8*)this, GetClass(), InStructMemory, InStruct)
```

<a id="sym-739970"></a>

## URigVMDetailsViewWrapperObject::GetContent

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMDetailsViewWrapperObject.cpp, строка 817 · function

```
void URigVMDetailsViewWrapperObject::GetContent(uint8 * OutStructMemory,const UStruct * InStruct) const
```

AST · строки 817–820

```
819 Вызывает CopyPropertiesForUnrelatedStructs(OutStructMemory, InStruct, (const uint8*)this, GetClass())
```

<a id="sym-739971"></a>

## URigVMDetailsViewWrapperObject::SetContent

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMDetailsViewWrapperObject.cpp, строка 822 · function

```
void URigVMDetailsViewWrapperObject::SetContent(URigVMNode * InNode)
```

AST · строки 822–828

```
824 Перебор — for(URigVMPin* Pin : InNode->GetPins())
826   Вызывает SetContentForPin(Pin)
```

<a id="sym-739972"></a>

## URigVMDetailsViewWrapperObject::GetSubject

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMDetailsViewWrapperObject.cpp, строка 830 · function

```
UObject * URigVMDetailsViewWrapperObject::GetSubject() const
```

AST · строки 830–837

```
832 Если (SubjectPtr.IsValid())
834   Возвращает SubjectPtr.Get()
836 Возвращает nullptr
```

<a id="sym-739973"></a>

## URigVMDetailsViewWrapperObject::SetSubject

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMDetailsViewWrapperObject.cpp, строка 839 · function

```
void URigVMDetailsViewWrapperObject::SetSubject(UObject * InSubject)
```

AST · строки 839–842

```
841 Записывает в SubjectPtr значение TWeakObjectPtr<UObject>(InSubject)
```

<a id="sym-739974"></a>

## URigVMDetailsViewWrapperObject::PostEditChangeChainProperty

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMDetailsViewWrapperObject.cpp, строка 844 · function

```
void URigVMDetailsViewWrapperObject::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 844–881

```
846 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
848 Объявляет — FString PropertyPath;
850 Объявляет — const TDoubleLinkedList<FProperty*>::TDoubleLinkedListNode* PropertyNode = PropertyChangedEvent.PropertyChain.GetHead();
851 Тело цикла — do
853   Объявляет — FString PropertyName = PropertyNode->GetValue()->GetNameCPP();
854   Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ToggleEditable && PropertyNode->GetValue() == PropertyChangedEvent.Property)
856     Объявляет — bool bNegate;
857     Если (FProperty* EditProperty = PropertyCustomizationHelpers::GetEditConditionProperty(PropertyChangedEvent.Property, bNegate))
859       Записывает в PropertyName значение EditProperty->GetName()
862   Объявляет — int32 Index = PropertyChangedEvent.GetArrayIndex(PropertyName);
863   Если (Index != INDEX_NONE)
865     Записывает в PropertyName значение FString::Printf(TEXT("%s[%d]"), *PropertyName, Index)
867   Если (PropertyPath.IsEmpty())
869     Записывает в PropertyPath значение PropertyName
871   Иначе
873     Записывает в PropertyPath значение FString::Printf(TEXT("%s->%s"), *PropertyPath, *PropertyName)
875   Записывает в PropertyNode значение PropertyNode->GetNextNode()
851 Условие продолжения — (PropertyNode)
879 Объявляет — TGuardValue<bool> ValueSettingGuard(bIsSettingValue, true);
880 Вызывает WrappedPropertyChangedChainEvent.Broadcast(this, PropertyPath, PropertyChangedEvent)
```

<a id="sym-739975"></a>

## URigVMDetailsViewWrapperObject::ResetForReuse

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMDetailsViewWrapperObject.cpp, строка 883 · function

```
void URigVMDetailsViewWrapperObject::ResetForReuse()
```

AST · строки 883–921

```
886 Если (URigVMNode* Node = Cast<URigVMNode>(GetSubject()))
888   Если (URigVMGraph* Graph = Node->GetGraph())
890     Вызывает Graph->OnModified().RemoveAll(this)
895 Вызывает SubjectPtr.Reset()
898 Вызывает WrappedPropertyChangedChainEvent.Clear()
901 Записывает в bIsSettingValue значение false
904 Объявляет — UClass* MyClass = GetClass();
905 Объявляет — UObject* CDO = MyClass->GetDefaultObject();
906 Цикл — for (TFieldIterator<FProperty> It(MyClass); It; ++It)
908   Объявляет — FProperty* Property = *It;
910   Если (Property->GetOwnerClass() != MyClass)
911     Переходит к следующей итерации — continue;
913   Объявляет — uint8* DestPtr = Property->ContainerPtrToValuePtr<uint8>(this);
914   Объявляет — const uint8* SrcPtr = Property->ContainerPtrToValuePtr<uint8>(CDO);
915   Вызывает Property->CopyCompleteValue(DestPtr, SrcPtr)
919 Вызывает Rename(nullptr, GetTransientPackage(), REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
920 Вызывает AddToRoot()
```

<a id="sym-739976"></a>

## URigVMDetailsViewWrapperObject::CopyPropertiesForUnrelatedStructs

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMDetailsViewWrapperObject.cpp, строка 923 · function

```
void URigVMDetailsViewWrapperObject::CopyPropertiesForUnrelatedStructs(uint8 * InTargetMemory,const UStruct * InTargetStruct,const uint8 * InSourceMemory,const UStruct * InSourceStruct)
```

AST · строки 923–945

```
926 Вызывает check(InTargetMemory)
927 Вызывает check(InTargetStruct)
928 Вызывает check(InSourceMemory)
929 Вызывает check(InSourceStruct)
931 Цикл — for (TFieldIterator<FProperty> PropertyIt(InTargetStruct); PropertyIt; ++PropertyIt)
933   Объявляет — const FProperty* TargetProperty = *PropertyIt;
934   Объявляет — const FProperty* SourceProperty = InSourceStruct->FindPropertyByName(TargetProperty->GetFName());
935   Если (SourceProperty == nullptr)
937     Переходит к следующей итерации — continue;
939   Вызывает check(TargetProperty->SameType(SourceProperty))
941   Объявляет — uint8* TargetPropertyMemory = TargetProperty->ContainerPtrToValuePtr<uint8>(InTargetMemory);
942   Объявляет — const uint8* SourcePropertyMemory = SourceProperty->ContainerPtrToValuePtr<uint8>(InSourceMemory);
943   Вызывает TargetProperty->CopyCompleteValue(TargetPropertyMemory, SourcePropertyMemory)
```

<a id="sym-739977"></a>

## URigVMDetailsViewWrapperObject::HandleModifiedEvent

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMDetailsViewWrapperObject.cpp, строка 947 · function

```
void URigVMDetailsViewWrapperObject::HandleModifiedEvent(ERigVMGraphNotifType InNotifType,URigVMGraph * InGraph,UObject * InSubject)
```

AST · строки 947–962

```
950 Если (InNotifType != ERigVMGraphNotifType::PinDefaultValueChanged)
952   Завершает вызов без значения
955 Объявляет — URigVMPin* Pin = CastChecked<URigVMPin>(InSubject);
956 Если (Pin->GetNode() != GetSubject())
958   Завершает вызов без значения
961 Вызывает SetContentForPin(Pin->GetRootPin())
```

<a id="sym-739978"></a>

## URigVMDetailsViewWrapperObject::SetContentForPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMDetailsViewWrapperObject.cpp, строка 964 · function

```
void URigVMDetailsViewWrapperObject::SetContentForPin(URigVMPin * InPin)
```

AST · строки 964–1005

```
966 Если (bIsSettingValue)
968   Завершает вызов без значения
970 Объявляет — TGuardValue<bool> SetValueGuard(bIsSettingValue, true);
972 Вызывает ensure(InPin->IsRootPin())
974 Объявляет — const FString DefaultValue = InPin->GetDefaultValue();
975 Если (DefaultValue.IsEmpty())
977   Завершает вызов без значения
980 Операция — class FRigVMDetailsViewWrapperObjectImportErrorContext : public FOutputDevice { public: int32 NumErrors; FRigVMDetailsViewWrapperObjectImportErrorContext() : FOutputDevice() , NumErrors(0) { } virtual void Serialize(const TCHAR* V, ELogVerbosity::Type Verbosity, const class FName& Category) override { UE_LOGF(LogRigVMDeveloper, Error, "Error Importing To Hierarchy: %ls", V); NumErrors++; } }
1000 Если (const FProperty* Property = GetClass()->FindPropertyByName(InPin->GetFName()))
1002   Объявляет — FRigVMDetailsViewWrapperObjectImportErrorContext ErrorPipe;
1003   Вызывает Property->ImportText_InContainer(*DefaultValue, this, nullptr, EPropertyPortFlags::PPF_None, &ErrorPipe)
```

<a id="sym-739979"></a>

## URigVMDetailsViewWrapperObject::SetContentForPin::FRigVMDetailsViewWrapperObjectImportErrorContext::FRigVMDetailsViewWrapperObjectImportErrorContext

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMDetailsViewWrapperObject.cpp, строка 986 · function

```
URigVMDetailsViewWrapperObject::SetContentForPin::FRigVMDetailsViewWrapperObjectImportErrorContext::FRigVMDetailsViewWrapperObjectImportErrorContext()
```

AST · строки 986–990

```
987 Инициализирует — : FOutputDevice() , NumErrors(0)
989 Пустое тело функции.
```

<a id="sym-739980"></a>

## URigVMDetailsViewWrapperObject::SetContentForPin::FRigVMDetailsViewWrapperObjectImportErrorContext::Serialize

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMDetailsViewWrapperObject.cpp, строка 992 · function

```
void URigVMDetailsViewWrapperObject::SetContentForPin::FRigVMDetailsViewWrapperObjectImportErrorContext::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 992–996

```
994 Вызывает UE_LOGF(LogRigVMDeveloper, Error, "Error Importing To Hierarchy: %ls", V)
995 Операция — NumErrors++
```

<a id="sym-739981"></a>

## UE::RigVMEditor::FRigVMEdGraphNodeRegistry::GetOrCreateRegistry

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMEdGraphNodeRegistry.cpp, строка 14 · function

```
TSharedRef<FRigVMEdGraphNodeRegistry> UE::RigVMEditor::FRigVMEdGraphNodeRegistry::GetOrCreateRegistry(const TScriptInterface<IRigVMEditorAssetInterface> & InRigVMAssetInterface,UClass * InRigVMNodeClass,const bool bForceUpdate)
```

AST · строки 14–65

```
19 Если (!ensureMsgf(InRigVMNodeClass->IsChildOf(URigVMNode::StaticClass()), TEXT("Node class is not a RigVMNode type, creating empty Rig VM Node Registry")) || !ensureMsgf(InRigVMAssetInterface, TEXT("Rig VM Asset Interface is invalid, creating empty Rig VM Node Registry")))
22   Возвращает MakeShared<FRigVMEdGraphNodeRegistry>()
26 Цикл — for (auto It = TypeIDToRegistryMap.CreateIterator(); It; ++It)
28   Если (!(*It).Value.IsValid())
30     Вызывает It.RemoveCurrent()
35 Объявляет — const FName TypeID = *(InRigVMNodeClass->GetFName().ToString() + TEXT("_") + InRigVMAssetInterface->GetObject()->GetFName().ToString());
37 Объявляет — const TWeakPtr<FRigVMEdGraphNodeRegistry>* InstancePtr = TypeIDToRegistryMap.Find(TypeID);
38 Если (InstancePtr && InstancePtr->IsValid())
40   Если (bForceUpdate)
42     Вызывает (*InstancePtr).Pin()->ForceUpdate()
45   Возвращает (*InstancePtr).Pin().ToSharedRef()
47 Иначе
49   Объявляет — const TSharedRef<FRigVMEdGraphNodeRegistry> NewRegistry = MakeShared<FRigVMEdGraphNodeRegistry>(InRigVMAssetInterface, InRigVMNodeClass, FRigVMEdGraphNodeRegistry::FPrivateToken());
50   Вызывает NewRegistry->Initialize()
52   Если (bForceUpdate)
54     Вызывает NewRegistry->ForceUpdate()
56   Иначе
58     Вызывает NewRegistry->RequestUpdate()
61   Вызывает TypeIDToRegistryMap.Add(TypeID, NewRegistry)
63   Возвращает NewRegistry
```

<a id="sym-739982"></a>

## UE::RigVMEditor::FRigVMEdGraphNodeRegistry::FRigVMEdGraphNodeRegistry

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMEdGraphNodeRegistry.cpp, строка 67 · function

```
UE::RigVMEditor::FRigVMEdGraphNodeRegistry::FRigVMEdGraphNodeRegistry(const TScriptInterface<IRigVMEditorAssetInterface> & InRigVMAssetInterface,UClass * InRigVMNodeClass,FRigVMEdGraphNodeRegistry::FPrivateToken)
```

AST · строки 67–70

```
68 Инициализирует — : WeakAssetInterface(InRigVMAssetInterface) , RigVMNodeClass(InRigVMNodeClass)
70 Пустое тело функции.
```

<a id="sym-739983"></a>

## UE::RigVMEditor::FRigVMEdGraphNodeRegistry::Initialize

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMEdGraphNodeRegistry.cpp, строка 72 · function

```
void UE::RigVMEditor::FRigVMEdGraphNodeRegistry::Initialize()
```

AST · строки 72–81

```
74 Объявляет — FRigVMClient* ClientPtr = WeakAssetInterface.IsValid() ? WeakAssetInterface->GetRigVMClient() : nullptr;
75 Если (!ensureMsgf(WeakAssetInterface.IsValid() && ClientPtr, TEXT("Cannot update Rig VM Node Registry, Rig VM Asset Interface or Client is invalid")))
77   Завершает вызов без значения
80 Вызывает ClientPtr->GetPostGraphModified().AddSP(this, &FRigVMEdGraphNodeRegistry::PostGraphModified)
```

<a id="sym-739984"></a>

## UE::RigVMEditor::FRigVMEdGraphNodeRegistry::RequestUpdate

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMEdGraphNodeRegistry.cpp, строка 83 · function

```
void UE::RigVMEditor::FRigVMEdGraphNodeRegistry::RequestUpdate()
```

AST · строки 83–97

```
85 Если (!RequestUpdateTimerHandle.IsValid())
87   Записывает в RequestUpdateTimerHandle значение GEditor->GetTimerManager()->SetTimerForNextTick( [WeakThis = AsWeak(), this]() { if (WeakThis.IsValid()) { ForceUpdate(); RequestUpdateTimerHandle.Invalidate(); } })
```

<a id="sym-739985"></a>

## UE::RigVMEditor::FRigVMEdGraphNodeRegistry::RequestUpdate::__anonc05674880102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMEdGraphNodeRegistry.cpp, строка 89 · function

```
UE::RigVMEditor::FRigVMEdGraphNodeRegistry::RequestUpdate::__anonc05674880102()
```

Лямбда AST · строки 89–95

```
88 Захват лямбды — [WeakThis = AsWeak(), this]
90 Если (WeakThis.IsValid())
92   Вызывает ForceUpdate()
93   Вызывает RequestUpdateTimerHandle.Invalidate()
```

<a id="sym-739986"></a>

## UE::RigVMEditor::FRigVMEdGraphNodeRegistry::ForceUpdate

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMEdGraphNodeRegistry.cpp, строка 99 · function

```
void UE::RigVMEditor::FRigVMEdGraphNodeRegistry::ForceUpdate()
```

AST · строки 99–153

```
101 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRigVMEdGraphNodeRegistry::ForceUpdate)
103 Если (!WeakAssetInterface.IsValid())
105   Завершает вызов без значения
108 Объявляет — TArray<UEdGraph*> EdGraphs;
109 Вызывает WeakAssetInterface->GetAllEdGraphs(EdGraphs)
111 Объявляет — TArray<TWeakObjectPtr<URigVMEdGraphNode>> NewWeakConnectedEdGraphNodes;
112 Вызывает NewWeakConnectedEdGraphNodes.Reserve(WeakConnectedEdGraphNodes.Num())
113 Объявляет — TArray<TWeakObjectPtr<URigVMEdGraphNode>> NewWeakDisconnectedEdGraphNodes;
114 Вызывает NewWeakDisconnectedEdGraphNodes.Reserve(WeakDisconnectedEdGraphNodes.Num())
116 Объявляет — const bool bOnlyConsiderExecPin = RigVMNodeClass->IsChildOf(URigVMFunctionReferenceNode::StaticClass());
117 Перебор — for (UEdGraph* Graph : EdGraphs)
119   Если (URigVMEdGraph* RigVMEdGraph = Cast<URigVMEdGraph>(Graph))
121     Объявляет — TArray<URigVMEdGraphNode*> EdGraphNodes;
122     Вызывает RigVMEdGraph->GetNodesOfClass<URigVMEdGraphNode>(EdGraphNodes)
124     Перебор — for (URigVMEdGraphNode* EdGraphNode : EdGraphNodes)
126       Объявляет — URigVMNode* ModelNode = EdGraphNode->GetModelNode();
127       Если (ModelNode && ModelNode->GetClass() == RigVMNodeClass)
130         Объявляет — const bool bConnectedNode = IsNodeConnected(*EdGraphNode, bOnlyConsiderExecPin);
132         Если (bConnectedNode)
134           Вызывает NewWeakConnectedEdGraphNodes.Add(EdGraphNode)
136         Иначе
138           Вызывает NewWeakDisconnectedEdGraphNodes.Add(EdGraphNode)
145 Если (NewWeakConnectedEdGraphNodes != WeakConnectedEdGraphNodes || NewWeakDisconnectedEdGraphNodes != WeakDisconnectedEdGraphNodes)
148   Записывает в WeakConnectedEdGraphNodes значение NewWeakConnectedEdGraphNodes
149   Записывает в WeakDisconnectedEdGraphNodes значение NewWeakDisconnectedEdGraphNodes
151   Вызывает OnPostRegistryUpdated.Broadcast()
```

<a id="sym-739987"></a>

## UE::RigVMEditor::FRigVMEdGraphNodeRegistry::PostGraphModified

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMEdGraphNodeRegistry.cpp, строка 155 · function

```
void UE::RigVMEditor::FRigVMEdGraphNodeRegistry::PostGraphModified(ERigVMGraphNotifType InNotifType,URigVMGraph * InGraph,UObject * InSubject)
```

AST · строки 155–164

```
157 Если (InNotifType == ERigVMGraphNotifType::NodeAdded || InNotifType == ERigVMGraphNotifType::NodeRemoved || InNotifType == ERigVMGraphNotifType::LinkAdded || InNotifType == ERigVMGraphNotifType::LinkRemoved)
162   Вызывает RequestUpdate()
```

<a id="sym-739988"></a>

## UE::RigVMEditor::FRigVMEdGraphNodeRegistry::IsNodeConnected

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMEdGraphNodeRegistry.cpp, строка 166 · function

```
bool UE::RigVMEditor::FRigVMEdGraphNodeRegistry::IsNodeConnected(const URigVMEdGraphNode & EdGraphNode,const bool bOnlyConsiderExecPin) const
```

AST · строки 166–191

```
168 Если (EdGraphNode.Pins.IsEmpty())
170   Возвращает false
174 Если (bOnlyConsiderExecPin && !EdGraphNode.GetExecutePins().IsEmpty())
177   Возвращает EdGraphNode.GetExecutePins().ContainsByPredicate( [](const URigVMPin* Pin) { return Pin && !Pin->GetLinks().IsEmpty(); })
183 Иначе
185   Возвращает EdGraphNode.Pins.ContainsByPredicate( [](const UEdGraphPin* Pin) { return Pin && !Pin->LinkedTo.IsEmpty(); })
```

<a id="sym-739989"></a>

## UE::RigVMEditor::FRigVMEdGraphNodeRegistry::IsNodeConnected::__anonc05674880202

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMEdGraphNodeRegistry.cpp, строка 179 · function

```
UE::RigVMEditor::FRigVMEdGraphNodeRegistry::IsNodeConnected::__anonc05674880202(const URigVMPin* Pin)
```

Лямбда AST · строки 179–181

```
178 Захват лямбды — []
180 Возвращает Pin && !Pin->GetLinks().IsEmpty()
```

<a id="sym-739990"></a>

## UE::RigVMEditor::FRigVMEdGraphNodeRegistry::IsNodeConnected::__anonc05674880302

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMEdGraphNodeRegistry.cpp, строка 187 · function

```
UE::RigVMEditor::FRigVMEdGraphNodeRegistry::IsNodeConnected::__anonc05674880302(const UEdGraphPin* Pin)
```

Лямбда AST · строки 187–189

```
186 Захват лямбды — []
188 Возвращает Pin && !Pin->LinkedTo.IsEmpty()
```

<a id="sym-739991"></a>

## FRigVMEditorBase::FRigVMEditorBase

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMEditor.cpp, строка 60 · function

```
FRigVMEditorBase::FRigVMEditorBase()
```

AST · строки 60–74

```
61 Инициализирует — : bAnyErrorsLeft(false) , KnownInstructionLimitWarnings() , LastDebuggedHost() , bSuspendDetailsPanelRefresh(false) , bDetailsPanelRequiresClear(false) , bAllowBulkEdits(false) , bIsSettingObjectBeingDebugged(false) , bRigVMEditorInitialized(false) , bIsCompilingThroughUI(false) , WrapperObjects() , LastEventQueue() , bRunGraphOnce(false)
73 Пустое тело функции.
```

<a id="sym-739992"></a>

## FRigVMEditorBase::UnbindEditor

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMEditor.cpp, строка 76 · function

```
void FRigVMEditorBase::UnbindEditor()
```

AST · строки 76–154

```
78 Объявляет — FRigVMEditorAssetInterfacePtr RigVMBlueprint = GetRigVMAssetInterface();
79 Вызывает RigVMEditorClosedDelegate.Broadcast(this, RigVMBlueprint)
81 Записывает в GraphExplorerWidget значение nullptr
82 Вызывает ClearDetailObject()
84 Если (PropertyChangedHandle.IsValid())
86   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Remove(PropertyChangedHandle)
89 Вызывает FEditorDelegates::EndPIE.RemoveAll(this)
90 Вызывает FEditorDelegates::CancelPIE.RemoveAll(this)
91 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OnAssetEditorRequestedOpen().RemoveAll(this)
92 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OnAssetEditorRequestClose().RemoveAll(this)
94 Вызывает UnbindCommands()
96 Если (RigVMBlueprint)
99   Вызывает RigVMBlueprint->SetObjectBeingDebugged(nullptr)
101   Вызывает IRigVMEditorAssetInterface::sCurrentlyOpenedRigVMBlueprints.Remove(RigVMBlueprint)
103   Вызывает RigVMBlueprint->OnRefreshEditor().RemoveAll(this)
104   Вызывает RigVMBlueprint->OnVariableDropped().RemoveAll(this)
105   Вызывает RigVMBlueprint->OnNodeDoubleClicked().RemoveAll(this)
106   Вызывает RigVMBlueprint->OnGraphImported().RemoveAll(this)
107   Вызывает RigVMBlueprint->OnRequestLocalizeFunctionDialog().RemoveAll(this)
108   Вызывает RigVMBlueprint->OnRequestBulkEditDialog().Unbind()
109   Вызывает RigVMBlueprint->OnRequestBreakLinksDialog().Unbind()
110   Вызывает RigVMBlueprint->OnRequestPinTypeSelectionDialog().Unbind()
111   Вызывает RigVMBlueprint->OnRequestJumpToHyperlink().Unbind()
112   Вызывает RigVMBlueprint->OnReportCompilerMessage().RemoveAll(this)
114   Вызывает RigVMBlueprint->OnModified().RemoveAll(this)
115   Вызывает RigVMBlueprint->OnVMCompiled().RemoveAll(this)
116   Вызывает RigVMBlueprint->OnRequestInspectObject().RemoveAll(this)
117   Вызывает RigVMBlueprint->OnRequestInspectMemoryStorage().RemoveAll(this)
119   Перебор — for(UEdGraph* Graph : RigVMBlueprint->GetUberGraphs())
121     Если (URigVMEdGraph* RigGraph = Cast<URigVMEdGraph>(Graph))
123       Вызывает RigGraph->OnGraphNodeClicked.RemoveAll(this)
127   Ветка препроцессора — #if WITH_EDITOR
128     Вызывает RigVMBlueprint->OnGetFocusedGraph().Unbind()
131   Если (URigVMHost* RigVMHost = GetRigVMHost())
133     Вызывает RigVMHost->OnInitialized_AnyThread().RemoveAll(this)
134     Вызывает RigVMHost->OnExecuted_AnyThread().RemoveAll(this)
135     Вызывает RigVMHost->GetDebugInfo().ExecutionHalted().RemoveAll(this)
139 Вызывает FRigVMEditorModule::GetOnRequestFindNodeReferences().RemoveAll(this)
141 Если (bRequestedReopen)
147   Записывает в bRequestedReopen значение false
148   Объявляет — FSoftObjectPath AssetToReopen = RigVMBlueprint->GetAssetObjectForEditor();
149   Вызывает GEditor->GetTimerManager()->SetTimerForNextTick([AssetToReopen]() { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(AssetToReopen); })
```

<a id="sym-739993"></a>

## FRigVMEditorBase::UnbindEditor::__anon505690b50102

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMEditor.cpp, строка 150 · function

```
FRigVMEditorBase::UnbindEditor::__anon505690b50102()
```

Лямбда AST · строки 150–152

```
149 Захват лямбды — [AssetToReopen]
151 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(AssetToReopen)
```

<a id="sym-739994"></a>

## FRigVMEditorBase::GetFromAssetEditorInstance

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMEditor.cpp, строка 156 · function

```
FRigVMEditorBase * FRigVMEditorBase::GetFromAssetEditorInstance(IAssetEditorInstance * Instance)
```

AST · строки 156–178

```
158 Объявляет — FRigVMEditorBase* Editor = nullptr;
159 Объявляет — FWorkflowCentricApplication* App = static_cast<FWorkflowCentricApplication*>(Instance);
161 Объявляет — TSharedRef<FAssetEditorToolkit> SharedApp = App->AsShared();
162 Ветка препроцессора — #if WITH_RIGVMLEGACYEDITOR
163   Если (SharedApp->IsBlueprintEditor())
165     Объявляет — TSharedPtr<FRigVMLegacyEditor> LegacyEditor = StaticCastSharedPtr<FRigVMLegacyEditor>(App->AsShared().ToSharedPtr());
166     Записывает в Editor значение LegacyEditor.Get()
168   Иначе
170     Объявляет — TSharedPtr<FRigVMNewEditor> NewEditor = StaticCastSharedPtr<FRigVMNewEditor>(App->AsShared().ToSharedPtr());
171     Записывает в Editor значение NewEditor.Get()
173   Ветка препроцессора — #else
174     Объявляет — TSharedPtr<FRigVMNewEditor> NewEditor = StaticCastSharedPtr<FRigVMNewEditor>(App->AsShared().ToSharedPtr());
175     Записывает в Editor значение NewEditor.Get()
177 Возвращает Editor
```

<a id="sym-739995"></a>

## FRigVMEditorBase::InitRigVMEditor

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMEditor.cpp, строка 180 · function

```
void FRigVMEditorBase::InitRigVMEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,FRigVMEditorAssetInterfacePtr InRigVMBlueprint)
```

AST с фрагментами · строки 180–508

```
182 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
184 Вызывает check(InRigVMBlueprint)
186 Ветка препроцессора — #if WITH_RIGVMLEGACYEDITOR
187   Если (InRigVMBlueprint->IsBlueprintAsset())
189     Вызывает FBlueprintCompilationManager::FlushCompilationQueue(nullptr)
191   Ветка препроцессора — #else
196 Вызывает CreateEditorToolbar()
198 Вызывает FEditorDelegates::EndPIE.AddRaw(this, &FRigVMEditorBase::OnPIEStopped)
199 Вызывает FEditorDelegates::CancelPIE.AddRaw(this, &FRigVMEditorBase::OnPIEStopped, false)
202 Объявляет — TArray<UObject*> ObjectsBeingEdited;
203 Вызывает ObjectsBeingEdited.Add(InRigVMBlueprint.GetObject())
206 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
207 Объявляет — const bool bCreateDefaultToolbar = true;
208 Вызывает InitAssetEditor(Mode, InitToolkitHost, GetEditorAppName(), FTabManager::FLayout::NullLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, ObjectsBeingEdited)
209 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OnAssetEditorRequestedOpen().AddSP(StaticCastSharedRef<FRigVMEditorBase>(SharedRef()), &FRigVMEditorBase::HandleAssetRequestedOpen)
210 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OnAssetEditorRequestClose().AddSP(StaticCastSharedRef<FRigVMEditorBase>(SharedRef()), &FRigVMEditorBase::HandleAssetRequestClose)
212 Вызывает CreateDefaultCommands()
214 Если (UModeManagerInteractiveToolsContext* ToolsContext = GetToolkitEditorModeManager().GetInteractiveToolsContext())
216   Вызывает ToolsContext->SetViewportInteractionsEnabled(true)
219 Объявляет — TArray<FRigVMEditorAssetInterfacePtr> Blueprints;
220 Вызывает Blueprints.Add(InRigVMBlueprint)
221 Вызывает InRigVMBlueprint->InitializeModelIfRequired()
223 Вызывает CommonInitialization(Blueprints, false)
227 Объявляет — UClass* ActionKey = InRigVMBlueprint->GetObject()->GetClass();
228 Объявляет — FBlueprintActionDatabase& ActionDatabase = FBlueprintActionDatabase::Get();
229 Объявляет — FBlueprintActionDatabase::FActionRegistry const& ActionRegistry = ActionDatabase.GetAllActions();
230 Вызывает ActionDatabase.ClearAssetActions(ActionKey)
231 Вызывает ActionDatabase.RefreshClassActions(ActionKey)
237 Вызывает InRigVMBlueprint->RefreshAllModels(ERigVMLoadType::CheckUserDefinedStructs)
240 Объявляет — TArray<UEdGraph*> EdGraphs;
241 Вызывает InRigVMBlueprint->GetAllEdGraphs(EdGraphs)
243 Перебор — for (UEdGraph* Graph : EdGraphs)
245   Объявляет — URigVMEdGraph* RigVMEdGraph = Cast<URigVMEdGraph>(Graph);
246   Если (RigVMEdGraph == nullptr)
248     Переходит к следующей итерации — continue;
251   Вызывает RigVMEdGraph->InitializeFromAsset(InRigVMBlueprint)
256 Вызывает IRigVMEditorAssetInterface::sCurrentlyOpenedRigVMBlueprints.AddUnique(InRigVMBlueprint)
258 Вызывает InRigVMBlueprint->OnModified().AddSP(StaticCastSharedRef<FRigVMEditorBase>(SharedRef()), &FRigVMEditorBase::HandleModifiedEvent)
259 Вызывает InRigVMBlueprint->OnVMCompiled().AddSP(StaticCastSharedRef<FRigVMEditorBase>(SharedRef()), &FRigVMEditorBase::HandleVMCompiledEvent)
260 Вызывает InRigVMBlueprint->OnRequestInspectObject().AddSP(StaticCastSharedRef<FRigVMEditorBase>(SharedRef()), &FRigVMEditorBase::SetDetailObjects)
261 Вызывает InRigVMBlueprint->OnRequestInspectMemoryStorage().AddSP(StaticCastSharedRef<FRigVMEditorBase>(SharedRef()), &FRigVMEditorBase::SetMemoryStorageDetails)
263 Вызывает BindCommands()
265 Объявляет — TSharedPtr<FApplicationMode> ApplicationMode = CreateEditorMode();
266 Если (ApplicationMode.IsValid())
268   Вызывает AddApplicationMode( GetEditorModeName(), ApplicationMode.ToSharedRef() )
274 Вызывает ExtendMenu()
275 Вызывает ExtendToolbar()
276 Вызывает RegenerateMenusAndToolbars()
278 Если (ApplicationMode.IsValid())
281   Вызывает SetCurrentMode(GetEditorModeName())
284   Вызывает GetToolkitEditorModeManager().SetDefaultMode(GetEditorModeName())
285   Вызывает GetToolkitEditorModeManager().ActivateMode(GetEditorModeName())
289 Объявляет — TGuardValue<bool> GuardCompileReEntry(bIsCompilingThroughUI, true);
290 Вызывает UpdateRigVMHost()
294 Вызывает PostLayoutBlueprintEditorInitialization()
297 Объявляет — FString ActiveTabNodePath;
298 Объявляет — TArray<FString> OpenedTabNodePaths;
300 Если (ShouldOpenGraphByDefault() && (Blueprints.Num() > 0))
302   Объявляет — bool bBroughtGraphToFront = false;
303   Перебор — for(UEdGraph* Graph : Blueprints[0]->GetUberGraphs())
305     Если (URigVMEdGraph* RigGraph = Cast<URigVMEdGraph>(Graph))
307       Если (!bBroughtGraphToFront)
309         Вызывает OpenGraphAndBringToFront(Graph, false)
310         Записывает в bBroughtGraphToFront значение true
313       Вызывает RigGraph->OnGraphNodeClicked.AddSP(StaticCastSharedRef<FRigVMEditorBase>(SharedRef()), &FRigVMEditorBase::OnGraphNodeClicked)
314       Записывает в ActiveTabNodePath значение RigGraph->ModelNodePath
320 Если (URigVMGraph* Model = InRigVMBlueprint->GetDefaultModel())
322   Если (Model->GetNodes().Num() == 0)
324     Вызывает CreateEmptyGraphContent(InRigVMBlueprint->GetController())
326   Иначе
329     Объявляет — TArray<UEdGraph*> EdGraphs;
330     Вызывает InRigVMBlueprint->GetAllEdGraphs(EdGraphs)
332     Перебор — for (UEdGraph* EdGraph : EdGraphs)
334       Если (URigVMEdGraph* RigVMEdGraph = Cast<URigVMEdGraph>(EdGraph))
336         Объявляет — TArray<TSharedPtr<SDockTab>> TabsForEdGraph;
337         Вызывает FindOpenTabsContainingDocument(EdGraph, TabsForEdGraph)
339         Если (TabsForEdGraph.Num() > 0)
341           Вызывает OpenedTabNodePaths.Add(RigVMEdGraph->ModelNodePath)
343           Если (RigVMEdGraph->bIsFunctionDefinition)
345             Вызывает CloseDocumentTab(RigVMEdGraph)
351     Вызывает InRigVMBlueprint->RebuildGraphFromModel()
354     Перебор — for (URigVMGraph* Graph : InRigVMBlueprint->GetAllModels())
356       Вызывает InRigVMBlueprint->GetController(Graph)->ClearNodeSelection(false)
359     Если (UPackage* Package = InRigVMBlueprint->GetObject()->GetOutermost())
361       Вызывает Package->SetDirtyFlag(InRigVMBlueprint->IsMarkedDirtyDuringLoad())
366 Вызывает InRigVMBlueprint->OnRefreshEditor().AddSP(StaticCastSharedRef<FRigVMEditorBase>(SharedRef()), &FRigVMEditorBase::HandleRefreshEditorFromBlueprint)
367 Вызывает InRigVMBlueprint->OnVariableDropped().AddSP(StaticCastSharedRef<FRigVMEditorBase>(SharedRef()), &FRigVMEditorBase::HandleVariableDroppedFromBlueprint)
369 Вызывает InRigVMBlueprint->OnNodeDoubleClicked().AddSP(StaticCastSharedRef<FRigVMEditorBase>(SharedRef()), &FRigVMEditorBase::OnNodeDoubleClicked)
370 Вызывает InRigVMBlueprint->OnGraphImported().AddSP(StaticCastSharedRef<FRigVMEditorBase>(SharedRef()), &FRigVMEditorBase::OnGraphImported)
371 Вызывает InRigVMBlueprint->OnRequestLocalizeFunctionDialog().AddSP(StaticCastSharedRef<FRigVMEditorBase>(SharedRef()), &FRigVMEditorBase::OnRequestLocalizeFunctionDialog)
372 Вызывает InRigVMBlueprint->OnRequestBulkEditDialog().BindSP(StaticCastSharedRef<FRigVMEditorBase>(SharedRef()), &FRigVMEditorBase::OnRequestBulkEditDialog)
373 Вызывает InRigVMBlueprint->OnRequestBreakLinksDialog().BindSP(StaticCastSharedRef<FRigVMEditorBase>(SharedRef()), &FRigVMEditorBase::OnRequestBreakLinksDialog)
374 Вызывает InRigVMBlueprint->OnRequestPinTypeSelectionDialog().BindSP(StaticCastSharedRef<FRigVMEditorBase>(SharedRef()), &FRigVMEditorBase::OnRequestPinTypeSelectionDialog)
375 Вызывает InRigVMBlueprint->OnRequestJumpToHyperlink().BindSP(StaticCastSharedRef<FRigVMEditorBase>(SharedRef()), &FRigVMEditorBase::HandleJumpToHyperlink)
376 Ветка препроцессора — #if WITH_EDITOR
377   Вызывает InRigVMBlueprint->OnGetFocusedGraph().BindSP(StaticCastSharedRef<FRigVMEditorBase>(SharedRef()), &FRigVMEditorBase::GetFocusedModel)
381 Перебор — for (const FString& OpenedTabNodePath : OpenedTabNodePaths)
383   Если (UEdGraph* EdGraph = InRigVMBlueprint->GetEdGraph(OpenedTabNodePath))
385     Вызывает OpenDocument(EdGraph, FDocumentTracker::RestorePreviousDocument)
389 Если (ShouldOpenGraphByDefault())
391   Если (UEdGraph* ActiveGraph = InRigVMBlueprint->GetEdGraph(ActiveTabNodePath))
393     Вызывает OpenGraphAndBringToFront(ActiveGraph, true)
397 Вызывает FRigVMBlueprintUtils::HandleRefreshAllNodes(InRigVMBlueprint)
399 Если (Blueprints.Num() > 0)
401   Если (Blueprints[0]->GetAssetStatus() == RVMA_Error || Blueprints[0]->GetAssetStatus() == RVMA_Dirty || Blueprints[0]->GetAssetStatus() == RVMA_Unknown)
405     Вызывает Compile()
409 Объявляет — TWeakPtr<IRigVMEditor> ThisWeakPtr = SharedRef().ToWeakPtr();
410 Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [ThisWeakPtr, InRigVMBlueprint]() { if (TSharedPtr<IRigVMEditor> Editor = ThisWeakPtr.Pin()) { // no need to do anything if the the CR is not opened anymore // (i.e. destructor has been called before that task actually got a chance to start) if (!IRigVMEditorAssetInterface::sCurrentlyOpenedRigVMBlueprints.Contains(InRigVMBlueprint)) { return; } TSharedPtr<FTabManager> TabManager = Editor->GetTabManager(); if (!TabManager.IsValid()) { return; } // Always show the myblueprint tab static const FTabId MyBlueprintTabId(Editor->GetGraphExplorerWidgetID()); if (!TabManager->FindExistingLiveTab(MyBlueprintTabId).IsValid()) { TabManager->TryInvokeTab(MyBlueprintTabId); } } })
436 Записывает в bRigVMEditorInitialized значение true
437 Вызывает InRigVMBlueprint->ClearPinWatches()
439 Ветка препроцессора — #if WITH_EDITOR
440   Объявляет — FString BlueprintName = InRigVMBlueprint->GetObject()->GetPathName();
441   Вызывает RigVMPythonUtils::PrintPythonContext(BlueprintName)
444 Объявляет — TArray<UScriptStruct*> StructsToCustomize = { TBaseStructure<FVector>::Get(), TBaseStructure<FVector2D>::Get(), TBaseStructure<FVector4>::Get(), TBaseStructure<FRotator>::Get(), TBaseStructure<FQuat>::Get(), TBaseStructure<FTransform>::Get(), TBaseStructure<FEulerTransform>::Get(), };
454 Объявляет — auto Task = [&]<typename T>(T Inspector, UScriptStruct* StructToCustomize) { Inspector->GetPropertyView()->RegisterInstancedCustomPropertyTypeLayout(StructToCustomize->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateLambda([=]() { return FRigVMGraphMathTypeDetailCustomization::MakeInstance(); })); };
463 Объявляет — TSharedRef<FAssetEditorToolkit> SharedApp = GetHostingApp().ToSharedRef();
464 Перебор — for(UScriptStruct* StructToCustomize : StructsToCustomize)
466   Ветка препроцессора — #if WITH_RIGVMLEGACYEDITOR
467     Если (SharedApp->IsBlueprintEditor())
469       Если (TSharedPtr<SKismetInspector> Inspector = GetKismetInspector())
471         Вызывает Task(Inspector, StructToCustomize)
475   Если (TSharedPtr<SRigVMDetailsInspector> Inspector = GetRigVMInspector())
477     Вызывает Task(Inspector, StructToCustomize)
481 Ветка препроцессора — #if WITH_RIGVMLEGACYEDITOR
482   Если (SharedApp->IsBlueprintEditor())
484     Если (TSharedPtr<SKismetInspector> Inspector = GetKismetInspector())
486       Вызывает Inspector->GetPropertyView()->RegisterInstancedCustomPropertyTypeLayout(UEnum::StaticClass()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateLambda([=]() { return FRigVMGraphEnumDetailCustomization::MakeInstance(); }))
496 Если (TSharedPtr<SRigVMDetailsInspector> Inspector = GetRigVMInspector())
498   Вызывает Inspector->GetPropertyView()->RegisterInstancedCustomPropertyTypeLayout(UEnum::StaticClass()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateLambda([=]() { return FRigVMGraphEnumDetailCustomization::MakeInstance(); }))
505 Записывает в PropertyChangedHandle значение FCoreUObjectDelegates::OnObjectPropertyChanged.AddSP(StaticCastSharedRef<FRigVMEditorBase>(SharedRef()), &FRigVMEditorBase::OnPropertyChanged)
507 Вызывает FRigVMEditorModule::GetOnRequestFindNodeReferences().AddSP(StaticCastSharedRef<FRigVMEditorBase>(SharedRef()), &FRigVMEditorBase::OnRequestFindNodeReferences)
```

<a id="sym-739996"></a>

## FRigVMEditorBase::InitRigVMEditor::__anon505690b50202

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMEditor.cpp, строка 411 · function

```
FRigVMEditorBase::InitRigVMEditor::__anon505690b50202()
```

Лямбда AST · строки 411–434

```
410 Захват лямбды — [ThisWeakPtr, InRigVMBlueprint]
412 Если (TSharedPtr<IRigVMEditor> Editor = ThisWeakPtr.Pin())
416   Если (!IRigVMEditorAssetInterface::sCurrentlyOpenedRigVMBlueprints.Contains(InRigVMBlueprint))
418     Завершает вызов без значения
421   Объявляет — TSharedPtr<FTabManager> TabManager = Editor->GetTabManager();
422   Если (!TabManager.IsValid())
424     Завершает вызов без значения
428   Объявляет — static const FTabId MyBlueprintTabId(Editor->GetGraphExplorerWidgetID());
429   Если (!TabManager->FindExistingLiveTab(MyBlueprintTabId).IsValid())
431     Вызывает TabManager->TryInvokeTab(MyBlueprintTabId)
```

<a id="sym-739997"></a>

## FRigVMEditorBase::InitRigVMEditor::__anon505690b50302

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMEditor.cpp, строка 458 · function

```
FRigVMEditorBase::InitRigVMEditor::__anon505690b50302()
```

Лямбда AST · строки 458–460

```
457 Захват лямбды — [=]
459 Возвращает FRigVMGraphMathTypeDetailCustomization::MakeInstance()
```

<a id="sym-739998"></a>

## FRigVMEditorBase::InitRigVMEditor::__anon505690b50402

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMEditor.cpp, строка 488 · function

```
FRigVMEditorBase::InitRigVMEditor::__anon505690b50402()
```

Лямбда AST · строки 488–490

```
487 Захват лямбды — [=]
489 Возвращает FRigVMGraphEnumDetailCustomization::MakeInstance()
```

<a id="sym-739999"></a>

## FRigVMEditorBase::InitRigVMEditor::__anon505690b50502

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMEditor.cpp, строка 500 · function

```
FRigVMEditorBase::InitRigVMEditor::__anon505690b50502()
```

Лямбда AST · строки 500–502

```
499 Захват лямбды — [=]
501 Возвращает FRigVMGraphEnumDetailCustomization::MakeInstance()
```

<a id="sym-740000"></a>

## FRigVMEditorBase::HandleAssetRequestedOpen

Plugins/Runtime/RigVM/Source/RigVMEditor/Private/Editor/RigVMEditor.cpp, строка 510 · function

```
void FRigVMEditorBase::HandleAssetRequestedOpen(UObject * InObject)
```

AST · строки 510–530

```
512 Если (InObject == GetRigVMAssetInterface()->GetObject())
514   Записывает в bRequestedReopen значение true
519   Объявляет — TWeakPtr<IRigVMEditor> WeakThis = SharedRef().ToWeakPtr();
520   Объявляет — FTimerHandle RequestedReopenTimerHandle;
521   Вызывает GEditor->GetTimerManager()->SetTimer(RequestedReopenTimerHandle, [WeakThis]() { if (TSharedPtr<IRigVMEditor> StrongThis = WeakThis.Pin()) { FRigVMEditorBase* Editor = static_cast<FRigVMEditorBase*>(StrongThis.Get()); Editor->bRequestedReopen = false; } }, 2.0f, false, 1.0f)
```

