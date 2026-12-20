# Записи 735001–736000

[По модулям](README.md) · [Предыдущий том](symbols-0735.md) · [Следующий том](symbols-0737.md)

<a id="sym-735001"></a>

## URigVMController::PatchRerouteNodesOnLoad::__anon19d554c04902

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMController.cpp, строка 24492 · function

```
FString URigVMController::PatchRerouteNodesOnLoad::__anon19d554c04902(const FString& InPinPath, bool bIsInput)
```

Лямбда AST · строки 24492–24517

```
24491 Захват лямбды — [NodeNamePrefix, RerouteNode, BreakStructNode]
24493 Если (InPinPath.StartsWith(NodeNamePrefix, ESearchCase::CaseSensitive))
24495   Объявляет — const URigVMNode* NewNode = bIsInput ? RerouteNode : BreakStructNode;
24496   Объявляет — const FString RemainingPinPath = InPinPath.Mid(NodeNamePrefix.Len());
24497   Объявляет — FString Left, Right;
24498   Если (!URigVMPin::SplitPinPathAtStart(RemainingPinPath, Left, Right))
24500     Записывает в Left значение RemainingPinPath
24502   Иначе
24504     Записывает в Right значение URigVMPin::JoinPinPath({FString(), Right})
24507   Объявляет — static const FString& ValueName = URigVMRerouteNode::ValueName;
24508   Объявляет — static const FString ElementsName = FRigVMDispatch_BreakStruct::ElementsName.ToString();
24510   Если (Left.Equals(ValueName, ESearchCase::CaseSensitive) && !Right.IsEmpty())
24512     Объявляет — const FString NewNodeNamePrefix = URigVMPin::JoinPinPath({NewNode->GetName(), FString()});
24513     Возвращает NewNodeNamePrefix + ElementsName + Right
24516 Возвращает InPinPath
```

<a id="sym-735002"></a>

## URigVMController::PatchUnitNodesOnLoad

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMController.cpp, строка 24541 · function

```
FRigVMClientPatchResult URigVMController::PatchUnitNodesOnLoad()
```

AST · строки 24541–24626

```
24543 Объявляет — FRigVMClientPatchResult Result;
24545 Если (const URigVMGraph* Graph = GetGraph())
24547   Объявляет — TArray<URigVMUnitNode*> UnitNodesToTurnToDispatches;
24550   Перебор — for(URigVMNode* Node : Graph->GetNodes())
24552     Если (URigVMUnitNode* UnitNode = Cast<URigVMUnitNode>(Node))
24554       Если (const FRigVMTemplate* Template = UnitNode->GetTemplate())
24556         Если (Template->GetDispatchFactory() != nullptr)
24558           Вызывает UnitNodesToTurnToDispatches.Add(UnitNode)
24565   Перебор — for(URigVMUnitNode* UnitNode : UnitNodesToTurnToDispatches)
24567     Объявляет — TArray<FLinkedPath> LinkedPaths = GetLinkedPaths(UnitNode, true);
24568     Объявляет — const FVector2D NodePosition = UnitNode->GetPosition();
24569     Объявляет — const FString NodeName = UnitNode->GetName();
24570     Объявляет — TMap<FString, FPinState> PinStates = GetPinStates(UnitNode, false);
24572     Объявляет — FRigVMTemplate::FTypeMap TypeMap = UnitNode->GetTemplatePinTypeMap();
24573     Объявляет — const FRigVMTemplate* Template = UnitNode->GetTemplate();
24575     Вызывает Result.RemovedNodes.Add(UnitNode->GetPathName())
24576     Записывает в Result.bChangedContent значение true
24578     Вызывает FastBreakLinkedPaths(LinkedPaths)
24584     Объявляет — const FString DeletedName = GetSchema()->GetValidNodeName(Graph, FString::Printf(TEXT("%s_Deleted"), *NodeName));
24585     Вызывает RenameNode(UnitNode, *DeletedName, false, false)
24587     Объявляет — const FString NewNodeName = NodeName + TEXT("_") + URigVMUnitNode::StaticClass()->GetName();
24588     Объявляет — FRestoreLinkedPathSettings RestoreLinkedPathSettings;
24589     Вызывает RestoreLinkedPathSettings.NodeNameMap.Add(NodeName, NewNodeName)
24591     Объявляет — URigVMTemplateNode* NewNode = AddTemplateNode( Template->GetNotation(), NodePosition, NewNodeName, false, false);
24598     Вызывает Result.AddedNodes.Add(NewNode)
24600     Объявляет — TArray<int32> Permutations;
24601     Вызывает Template->Resolve(TypeMap, Permutations, false)
24603     Перебор — for(URigVMPin* Pin : NewNode->GetPins())
24605       Если (Pin->IsWildCard())
24607         Если (const TRigVMTypeIndex* ResolvedTypeIndex = TypeMap.Find(Pin->GetFName()))
24609           Если (!FRigVMRegistry::Get().IsWildCardType(*ResolvedTypeIndex))
24611             Вызывает ChangePinType(Pin, *ResolvedTypeIndex, false, false)
24617     Вызывает ApplyPinStates(NewNode, PinStates, {}, false)
24619     Вызывает RemoveNode(UnitNode, false, false)
24621     Вызывает RestoreLinkedPaths(LinkedPaths, RestoreLinkedPathSettings)
24625 Возвращает Result
```

<a id="sym-735003"></a>

## URigVMController::PatchDispatchNodesOnLoad

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMController.cpp, строка 24628 · function

```
FRigVMClientPatchResult URigVMController::PatchDispatchNodesOnLoad()
```

AST · строки 24628–24687

```
24630 Объявляет — FRigVMClientPatchResult Result;
24632 Если (const URigVMGraph* Graph = GetGraph())
24634   Перебор — for(URigVMNode* Node : Graph->GetNodes())
24636     Если (URigVMDispatchNode* DispatchNode = Cast<URigVMDispatchNode>(Node))
24639       Если (const FRigVMTemplate* Template = DispatchNode->GetTemplate())
24641         Если (Template->GetNotation() != DispatchNode->TemplateNotation)
24643           Записывает в Result.bChangedContent значение Result.bChangedContent || DispatchNode->TemplateNotation != Template->GetNotation()
24644           Записывает в DispatchNode->TemplateNotation значение Template->GetNotation()
24646           Если (!DispatchNode->ResolvedFunctionName.IsEmpty())
24648             Объявляет — FString FactoryName, ArgumentsString;
24649             Если (DispatchNode->ResolvedFunctionName.Split(TEXT("::"), &FactoryName, &ArgumentsString))
24651               Объявляет — const FString PreviousResolvedFunctionName = DispatchNode->ResolvedFunctionName;
24652               Объявляет — const int32 PreviousResolvedPermutation = DispatchNode->ResolvedPermutation;
24654               Вызывает DispatchNode->ResolvedFunctionName.Reset()
24655               Записывает в DispatchNode->ResolvedPermutation значение INDEX_NONE
24657               Объявляет — const FRigVMTemplateTypeMap ArgumentTypes = Template->GetArgumentTypesFromString(ArgumentsString);
24658               Если (ArgumentTypes.Num() == Template->NumArguments())
24660                 Если (const FRigVMDispatchFactory* Factory = Template->GetDispatchFactory())
24662                   Объявляет — const FString ResolvedPermutationName = Factory->GetPermutationName(ArgumentTypes);
24663                   Если (const FRigVMFunction* Function = FRigVMRegistry::Get().FindFunction(*ResolvedPermutationName))
24665                     Записывает в DispatchNode->ResolvedFunctionName значение Function->GetName()
24666                     Записывает в DispatchNode->ResolvedPermutation значение Template->FindPermutation(Function)
24667                     Записывает в Result.bChangedContent значение true
24673               Если (DispatchNode->ResolvedFunctionName.IsEmpty())
24675                 Записывает в DispatchNode->ResolvedFunctionName значение PreviousResolvedFunctionName
24676                 Записывает в DispatchNode->ResolvedPermutation значение PreviousResolvedPermutation
24686 Возвращает Result
```

<a id="sym-735004"></a>

## URigVMController::PatchBranchNodesOnLoad

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMController.cpp, строка 24689 · function

```
FRigVMClientPatchResult URigVMController::PatchBranchNodesOnLoad()
```

AST · строки 24689–24741

```
24691 Объявляет — FRigVMClientPatchResult Result;
24693 Если (const URigVMGraph* Graph = GetGraph())
24695   Объявляет — TArray<URigVMNode*> BranchNodes = Graph->GetNodes().FilterByPredicate([](URigVMNode* Node) { return Node && Node->IsA<UDEPRECATED_RigVMBranchNode>(); });
24700   Перебор — for(URigVMNode* BranchNode : BranchNodes)
24702     Объявляет — TArray<FLinkedPath> LinkedPaths = GetLinkedPaths(BranchNode, true);
24703     Объявляет — const FVector2D NodePosition = BranchNode->GetPosition();
24704     Объявляет — const FString NodeName = BranchNode->GetName();
24705     Объявляет — const URigVMPin* OldConditionPin = BranchNode->FindPin(GET_MEMBER_NAME_CHECKED(FRigVMFunction_ControlFlowBranch, Condition).ToString());
24706     Объявляет — const FString ConditionDefault = GetPinDefaultValue(OldConditionPin->GetPinPath());
24708     Вызывает Result.RemovedNodes.Add(BranchNode->GetPathName())
24709     Записывает в Result.bChangedContent значение true
24711     Вызывает FastBreakLinkedPaths(LinkedPaths)
24717     Объявляет — const FString DeletedName = GetSchema()->GetValidNodeName(Graph, FString::Printf(TEXT("%s_Deleted"), *NodeName));
24718     Вызывает RenameNode(BranchNode, *DeletedName, false, false)
24722     Объявляет — const FString NewNodeName = NodeName + TEXT("_") + URigVMUnitNode::StaticClass()->GetName();
24723     Объявляет — FRestoreLinkedPathSettings RestoreLinkedPathSettings;
24724     Вызывает RestoreLinkedPathSettings.NodeNameMap.Add(NodeName, NewNodeName)
24725     Объявляет — const URigVMNode* NewNode = AddUnitNode(FRigVMFunction_ControlFlowBranch::StaticStruct(), FRigVMStruct::ExecuteName, NodePosition, NewNodeName, false, false);
24727     Вызывает Result.AddedNodes.Add(NewNode)
24729     Если (!ConditionDefault.IsEmpty())
24731       Объявляет — const URigVMPin* ConditionPin = NewNode->FindPin(GET_MEMBER_NAME_CHECKED(FRigVMFunction_ControlFlowBranch, Condition).ToString());
24732       Вызывает SetPinDefaultValue(ConditionPin->GetPinPath(), ConditionDefault, false, false, false, false)
24734     Вызывает RestoreLinkedPaths(LinkedPaths, RestoreLinkedPathSettings)
24736     Вызывает RemoveNode(BranchNode, false, false)
24740 Возвращает Result
```

<a id="sym-735005"></a>

## URigVMController::PatchBranchNodesOnLoad::__anon19d554c04a02

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMController.cpp, строка 24696 · function

```
URigVMController::PatchBranchNodesOnLoad::__anon19d554c04a02(URigVMNode* Node)
```

Лямбда AST · строки 24696–24698

```
24695 Захват лямбды — []
24697 Возвращает Node && Node->IsA<UDEPRECATED_RigVMBranchNode>()
```

<a id="sym-735006"></a>

## URigVMController::PatchIfSelectNodesOnLoad

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMController.cpp, строка 24743 · function

```
FRigVMClientPatchResult URigVMController::PatchIfSelectNodesOnLoad()
```

AST · строки 24743–24827

```
24745 Объявляет — FRigVMClientPatchResult Result;
24747 Если (const URigVMGraph* Graph = GetGraph())
24749   Объявляет — TArray<URigVMNode*> IfOrSelectNodes = Graph->GetNodes().FilterByPredicate([](URigVMNode* Node) { return Node && (Node->IsA<UDEPRECATED_RigVMIfNode>() || Node->IsA<UDEPRECATED_RigVMSelectNode>()); });
24755   Перебор — for(URigVMNode* IfOrSelectNode : IfOrSelectNodes)
24757     Объявляет — const bool bIsIfNode = IfOrSelectNode->IsA<UDEPRECATED_RigVMIfNode>();
24758     Объявляет — TArray<FLinkedPath> LinkedPaths = GetLinkedPaths(IfOrSelectNode, true);
24759     Объявляет — const FVector2D NodePosition = IfOrSelectNode->GetPosition();
24760     Объявляет — const FString NodeName = IfOrSelectNode->GetName();
24761     Объявляет — const TRigVMTypeIndex TypeIndex = IfOrSelectNode->GetPins().Last()->GetTypeIndex();
24762     Объявляет — TMap<FString, FPinState> PinStates = GetPinStates(IfOrSelectNode, true);
24764     Вызывает Result.RemovedNodes.Add(IfOrSelectNode->GetPathName())
24765     Записывает в Result.bChangedContent значение true
24767     Вызывает FastBreakLinkedPaths(LinkedPaths)
24773     Объявляет — const FString DeletedName = GetSchema()->GetValidNodeName(Graph, FString::Printf(TEXT("%s_Deleted"), *NodeName));
24774     Вызывает RenameNode(IfOrSelectNode, *DeletedName, false, false)
24776     Объявляет — const FRigVMDispatchFactory* Factory = FRigVMRegistry::Get().FindOrAddDispatchFactory( bIsIfNode ? FRigVMDispatch_If::StaticStruct() : FRigVMDispatch_SelectInt32::StaticStruct());
24779     Объявляет — FRigVMTemplate* Template = const_cast<FRigVMTemplate*>(Factory->GetTemplate());
24780     Объявляет — const FString NewNodeName = NodeName + TEXT("_") + Factory->GetFactoryName().ToString();
24781     Объявляет — FRestoreLinkedPathSettings RestoreLinkedPathSettings;
24782     Вызывает RestoreLinkedPathSettings.NodeNameMap.Add(NodeName, NewNodeName)
24783     Объявляет — URigVMTemplateNode* NewNode = AddTemplateNode( Template->GetNotation(), NodePosition, NewNodeName, false, false);
24790     Вызывает Result.AddedNodes.Add(NewNode)
24792     Если (!FRigVMRegistry::Get().IsWildCardType(TypeIndex))
24794       Объявляет — TArray<int32> Permutations;
24795       Объявляет — FRigVMTemplateTypeMap Types;
24796       Вызывает Types.Add(IfOrSelectNode->GetPins().Last()->GetFName(), TypeIndex)
24797       Вызывает Template->Resolve(Types, Permutations, false)
24798       Если (Permutations.Num() == 1)
24800         Вызывает Template->GetOrCreatePermutation(Permutations[0])
24803       Перебор — for(URigVMPin* Pin : NewNode->GetPins())
24805         Если (Pin->IsWildCard())
24807           Если (const TRigVMTypeIndex* ResolvedTypeIndex = Types.Find(Pin->GetFName()))
24809             Если (!FRigVMRegistry::Get().IsWildCardType(*ResolvedTypeIndex))
24811               Вызывает ResolveWildCardPin(Pin, *ResolvedTypeIndex, false)
24818     Вызывает ApplyPinStates(NewNode, PinStates, {}, false)
24820     Вызывает RestoreLinkedPaths(LinkedPaths, RestoreLinkedPathSettings)
24822     Вызывает RemoveNode(IfOrSelectNode, false, false)
24826 Возвращает Result
```

<a id="sym-735007"></a>

## URigVMController::PatchIfSelectNodesOnLoad::__anon19d554c04b02

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMController.cpp, строка 24750 · function

```
URigVMController::PatchIfSelectNodesOnLoad::__anon19d554c04b02(URigVMNode* Node)
```

Лямбда AST · строки 24750–24753

```
24749 Захват лямбды — []
24751 Возвращает Node && (Node->IsA<UDEPRECATED_RigVMIfNode>() || Node->IsA<UDEPRECATED_RigVMSelectNode>())
```

<a id="sym-735008"></a>

## URigVMController::PatchArrayNodesOnLoad

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMController.cpp, строка 24829 · function

```
FRigVMClientPatchResult URigVMController::PatchArrayNodesOnLoad()
```

AST · строки 24829–24877

```
24831 Объявляет — FRigVMClientPatchResult Result;
24833 Если (const URigVMGraph* Graph = GetGraph())
24835   Объявляет — TArray<URigVMNode*> ArrayNodes = Graph->GetNodes().FilterByPredicate([](URigVMNode* Node) { return Node && Node->IsA<UDEPRECATED_RigVMArrayNode>(); });
24840   Перебор — for(URigVMNode* ModelNode : ArrayNodes)
24842     Объявляет — UDEPRECATED_RigVMArrayNode* ArrayNode = CastChecked<UDEPRECATED_RigVMArrayNode>(ModelNode);
24843     Объявляет — TArray<FLinkedPath> LinkedPaths = GetLinkedPaths(ArrayNode, true);
24844     Объявляет — const FVector2D NodePosition = ArrayNode->GetPosition();
24845     Объявляет — const FString NodeName = ArrayNode->GetName();
24846     Объявляет — const FString CPPType = ArrayNode->GetCPPType();
24847     Объявляет — UObject* CPPTypeObject = ArrayNode->GetCPPTypeObject();
24848     Объявляет — const ERigVMOpCode OpCode = ArrayNode->GetOpCode();
24849     Объявляет — TMap<FString, FPinState> PinStates = GetPinStates(ArrayNode, true);
24851     Вызывает Result.RemovedNodes.Add(ArrayNode->GetPathName())
24852     Записывает в Result.bChangedContent значение true
24854     Вызывает FastBreakLinkedPaths(LinkedPaths)
24860     Объявляет — const FString DeletedName = GetSchema()->GetValidNodeName(Graph, FString::Printf(TEXT("%s_Deleted"), *NodeName));
24861     Вызывает RenameNode(ArrayNode, *DeletedName, false)
24863     Объявляет — const FString NewNodeName = NodeName + TEXT("_") + StaticEnum<ERigVMOpCode>()->GetDisplayNameTextByValue((int64)OpCode).ToString();
24864     Объявляет — FRestoreLinkedPathSettings RestoreLinkedPathSettings;
24865     Вызывает RestoreLinkedPathSettings.NodeNameMap.Add(NodeName, NewNodeName)
24866     Объявляет — URigVMNode* NewNode = AddArrayNode(OpCode, CPPType, CPPTypeObject, NodePosition, NewNodeName, false, false, true);
24867     Вызывает ApplyPinStates(NewNode, PinStates, {}, false)
24868     Вызывает Result.AddedNodes.Add(NewNode)
24870     Вызывает RemoveNode(ArrayNode, false, false)
24872     Вызывает RestoreLinkedPaths(LinkedPaths, RestoreLinkedPathSettings)
24876 Возвращает Result
```

<a id="sym-735009"></a>

## URigVMController::PatchArrayNodesOnLoad::__anon19d554c04c02

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMController.cpp, строка 24836 · function

```
URigVMController::PatchArrayNodesOnLoad::__anon19d554c04c02(URigVMNode* Node)
```

Лямбда AST · строки 24836–24838

```
24835 Захват лямбды — []
24837 Возвращает Node && Node->IsA<UDEPRECATED_RigVMArrayNode>()
```

<a id="sym-735010"></a>

## URigVMController::PatchReduceArrayFloatDoubleConvertsionsOnLoad

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMController.cpp, строка 24879 · function

```
FRigVMClientPatchResult URigVMController::PatchReduceArrayFloatDoubleConvertsionsOnLoad()
```

AST · строки 24879–24966

```
24881 Объявляет — FRigVMClientPatchResult Result;
24883 Объявляет — const FRigVMRegistry& Registry = FRigVMRegistry::Get();
24884 Если (const URigVMGraph* Graph = GetGraph())
24886   Объявляет — bool bChangedType = false;
24887   Объявляет — TArray<FString> NodesModified;
24888   Тело цикла — do
24890     Записывает в bChangedType значение false
24891     Перебор — for (URigVMLink* Link : Graph->GetLinks())
24893       Объявляет — URigVMPin* SourcePin = Link->GetSourcePin();
24894       Объявляет — URigVMPin* TargetPin = Link->GetTargetPin();
24895       Если (!SourcePin || !TargetPin)
24897         Переходит к следующей итерации — continue;
24900       Объявляет — URigVMTemplateNode* TemplateNode = Cast<URigVMTemplateNode>(TargetPin->GetNode());
24901       Если (!TemplateNode)
24903         Переходит к следующей итерации — continue;
24906       Объявляет — const TRigVMTypeIndex SourceType = SourcePin->GetTypeIndex();
24907       Объявляет — const TRigVMTypeIndex TargetType = TargetPin->GetTypeIndex();
24910       Если (!Registry.IsArrayType(TargetType))
24912         Переходит к следующей итерации — continue;
24915       Объявляет — TRigVMTypeIndex SourceBaseType = SourceType;
24916       Объявляет — TRigVMTypeIndex TargetBaseType = TargetType;
24917       Цикл с условием — while (Registry.IsArrayType(SourceBaseType) || Registry.IsArrayType(TargetBaseType))
24919         Записывает в SourceBaseType значение Registry.GetBaseTypeFromArrayTypeIndex(SourceBaseType)
24920         Записывает в TargetBaseType значение Registry.GetBaseTypeFromArrayTypeIndex(TargetBaseType)
24923       Если ((SourceBaseType != RigVMTypeUtils::TypeIndex::Float && SourceBaseType != RigVMTypeUtils::TypeIndex::Double) || (TargetBaseType != RigVMTypeUtils::TypeIndex::Float && TargetBaseType != RigVMTypeUtils::TypeIndex::Double))
24926         Переходит к следующей итерации — continue;
24929       Если (SourceBaseType == TargetBaseType)
24931         Переходит к следующей итерации — continue;
24936       Если (NodesModified.Contains(TemplateNode->GetName()))
24938         Записывает в Result.bSucceeded значение false
24939         Выходит из ближайшего цикла или switch — break;
24942       Если (TemplateNode->SupportsType(TargetPin, SourceType))
24944         Объявляет — FRigVMTemplate::FTypeMap TypeMap;
24945         Вызывает TypeMap.Add(TargetPin->GetFName(), SourceType)
24946         Объявляет — TArray<int32> Permutations;
24947         Вызывает TemplateNode->GetTemplate()->Resolve(TypeMap, Permutations, false)
24948         Если (Permutations.Num() == 1)
24950           Объявляет — FRigVMTemplateTypeMap NewTypes = TemplateNode->GetTemplate()->GetTypesForPermutation(Permutations[0]);
24951           Перебор — for (auto Pair : NewTypes)
24953             Объявляет — const FRigVMTemplateArgumentType Type = Registry.GetType(Pair.Value);
24954             Вызывает ChangePinType(TemplateNode->FindPin(Pair.Key.ToString()), Type.CPPType.ToString(), Type.GetCPPTypeObjectPath(), false, false, false, false, false)
24955             Записывает в bChangedType значение true
24956             Вызывает NodesModified.Add(TemplateNode->GetName())
24957             Записывает в Result.bChangedContent значение true
24888   Условие продолжения — (bChangedType && Result.bSucceeded)
24965 Возвращает Result
```

<a id="sym-735011"></a>

## URigVMController::PatchInvalidLinksOnWildcards

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMController.cpp, строка 24968 · function

```
FRigVMClientPatchResult URigVMController::PatchInvalidLinksOnWildcards()
```

AST · строки 24968–25033

```
24970 Объявляет — FRigVMClientPatchResult Result;
24972 Если (const URigVMGraph* Graph = GetGraph())
24975   Объявляет — TArray<URigVMLink*> LinksToRemove;
24976   Перебор — for (URigVMLink* Link : Graph->GetLinks())
24978     Объявляет — bool bRemove = false;
24979     Если (URigVMPin* SourcePin = Link->GetSourcePin())
24981       Если (SourcePin->IsWildCard())
24983         Записывает в bRemove значение true
24986     Если (URigVMPin* TargetPin = Link->GetTargetPin())
24988       Если (TargetPin->IsWildCard())
24990         Записывает в bRemove значение true
24993     Если (bRemove)
24995       Вызывает LinksToRemove.Add(Link)
24998   Если (!LinksToRemove.IsEmpty())
25000     Записывает в Result.bChangedContent значение true
25002   Перебор — for (URigVMLink* Link : LinksToRemove)
25004     Если (!BreakLink(Link->GetSourcePin(), Link->GetTargetPin()))
25006       Вызывает Result.ErrorMessages.Add(FString::Printf(TEXT("Error breaking link %s in PatchInvalidLinksOnWildcards"), *Link->GetPinPathRepresentation()))
25007       Записывает в Result.bSucceeded значение false
25012   Если (const URigVMCollapseNode* CollapseNode = Cast<URigVMCollapseNode>(Graph->GetOuter()))
25014     Объявляет — TArray<URigVMPin*> ExposedPins = CollapseNode->GetPins();
25015     Перебор — for (const URigVMPin* ExposedPin : ExposedPins)
25017       Если (ExposedPin->IsWildCard())
25019         Если (URigVMController* CollapseController = GetControllerForGraph(CollapseNode->GetContainedGraph()))
25021           Если (!CollapseController->RemoveExposedPin(ExposedPin->GetFName(), false))
25023             Вызывает Result.ErrorMessages.Add(FString::Printf(TEXT("Error removing exposed pin %s PatchInvalidLinksOnWildcards"), *ExposedPin->GetPinPath(true)))
25024             Записывает в Result.bSucceeded значение false
25032 Возвращает Result
```

<a id="sym-735012"></a>

## URigVMController::PatchFunctionsWithInvalidReturnPaths

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMController.cpp, строка 25035 · function

```
FRigVMClientPatchResult URigVMController::PatchFunctionsWithInvalidReturnPaths()
```

AST · строки 25035–25210

```
25037 Объявляет — FRigVMClientPatchResult Result;
25038 Объявляет — TGuardValue<bool> GuardReportWarningsAndErrors(bSuspendNotifications, true);
25040 Объявляет — auto FindExecutePin = [](URigVMNode* Node, ERigVMPinDirection Direction = ERigVMPinDirection::Invalid) -> URigVMPin* { URigVMPin* const* Result = Node->GetPins().FindByPredicate([Direction](const URigVMPin* Pin) { if (Direction == ERigVMPinDirection::Invalid) { return Pin->IsExecuteContext(); } else { return Pin->IsExecuteContext() && Pin->GetDirection() == Direction; } }); if (Result) { return *Result; } return nullptr; };
25060 Если (URigVMGraph* Graph = GetGraph())
25062   Если (!Graph->GetOuter()->IsA<URigVMCollapseNode>())
25064     Записывает в Result.bSucceeded значение false
25065     Возвращает Result
25068   Объявляет — URigVMFunctionEntryNode* EntryNode = Graph->GetEntryNode();
25069   Объявляет — URigVMFunctionReturnNode* ReturnNode = Graph->GetReturnNode();
25070   Объявляет — bool bEntryIsMutable = false;
25071   Объявляет — bool bReturnIsMutable = false;
25072   Если (EntryNode)
25074     Вызывает RefreshFunctionPins(EntryNode)
25075     Записывает в bEntryIsMutable значение EntryNode->IsMutable()
25077   Если (ReturnNode)
25079     Вызывает RefreshFunctionPins(ReturnNode)
25080     Записывает в bReturnIsMutable значение ReturnNode->IsMutable()
25083   Если (!bEntryIsMutable && !bReturnIsMutable)
25085     Возвращает Result
25089   Если (!EntryNode)
25091     Записывает в EntryNode значение NewObject<URigVMFunctionEntryNode>(Graph, TEXT("Entry"))
25092     Если (AddGraphNode(EntryNode, false))
25094       Вызывает RefreshFunctionPins(EntryNode)
25095       Записывает в bEntryIsMutable значение EntryNode->IsMutable()
25098   Если (!ReturnNode)
25100     Записывает в ReturnNode значение NewObject<URigVMFunctionReturnNode>(Graph, TEXT("Return"))
25101     Если (AddGraphNode(ReturnNode, false))
25103       Вызывает RefreshFunctionPins(ReturnNode)
25104       Записывает в bReturnIsMutable значение ReturnNode->IsMutable()
25108   Объявляет — bool bReturnExecuteIsLinked = false;
25109   Если (bReturnIsMutable)
25111     Если (URigVMPin* ReturnExecutePin = FindExecutePin(ReturnNode))
25113       Записывает в bReturnExecuteIsLinked значение ReturnExecutePin->IsLinked()
25117   Если (bEntryIsMutable && (!bReturnIsMutable || !bReturnExecuteIsLinked))
25119     Объявляет — URigVMPin* EntryExecutePin = FindExecutePin(EntryNode);
25120     Вызывает check(EntryExecutePin)
25122     Объявляет — URigVMPin* OtherExecutePin = nullptr;
25123     Если (EntryExecutePin->IsLinked())
25125       Записывает в OtherExecutePin значение EntryExecutePin->GetLinkedTargetPins()[0]
25129     Если (!bEntryIsMutable || !bReturnIsMutable)
25131       Объявляет — const FName ExecutePinName = EntryExecutePin->GetFName();
25132       Объявляет — const FString ExecuteCPPType = EntryExecutePin->GetCPPType();
25133       Объявляет — const FName ExecuteCPPTypeObjectPath = *EntryExecutePin->GetCPPTypeObject()->GetPathName();
25134       Вызывает RemoveExposedPin_Internal(ExecutePinName, false, /*bPrintPythonCommand=*/ false, /*bAllowExecutePinManagement=*/ true)
25135       Вызывает AddExposedPin_Internal(ExecutePinName, ERigVMPinDirection::IO, ExecuteCPPType, ExecuteCPPTypeObjectPath, FString(), false, /*bPrintPythonCommand=*/ false, /*bIsInputVariable=*/ false, /*bAllowExecutePinManagement=*/ true)
25138     Записывает в EntryExecutePin значение FindExecutePin(EntryNode)
25139     Вызывает check(EntryExecutePin)
25140     Объявляет — URigVMPin* ReturnExecutePin = FindExecutePin(ReturnNode);
25141     Вызывает check(ReturnExecutePin)
25143     Если (OtherExecutePin)
25145       Объявляет — URigVMNode* SequenceNode = AddUnitNode(FRigVMFunction_Sequence::StaticStruct(), FRigVMStruct::ExecuteName, EntryNode->GetPosition() + FVector2D(200.f, 0), FString(), false);
25149       Вызывает AddLink(SequenceNode->Pins[1], OtherExecutePin, false)
25150       Вызывает AddLink(EntryExecutePin, SequenceNode->Pins[0], false)
25151       Вызывает AddLink(SequenceNode->Pins[2], ReturnExecutePin, false)
25153     Иначе
25155       Вызывает AddLink(EntryExecutePin, ReturnExecutePin, false)
25158     Записывает в Result.bChangedContent значение true
25159     Возвращает Result
25162   Если (bReturnIsMutable && !bEntryIsMutable)
25164     Объявляет — URigVMPin* ReturnExecutePin = FindExecutePin(ReturnNode);
25165     Объявляет — const FName ExecutePinName = ReturnExecutePin->GetFName();
25166     Объявляет — const FString ExecuteCPPType = ReturnExecutePin->GetCPPType();
25167     Объявляет — const FName ExecuteCPPTypeObjectPath = *ReturnExecutePin->GetCPPTypeObject()->GetPathName();
25168     Вызывает RemoveExposedPin_Internal(ExecutePinName, false, /*bPrintPythonCommand=*/ false, /*bAllowExecutePinManagement=*/ true)
25169     Вызывает AddExposedPin_Internal(ExecutePinName, ERigVMPinDirection::IO, ExecuteCPPType, ExecuteCPPTypeObjectPath, FString(), false, /*bPrintPythonCommand=*/ false, /*bIsInputVariable=*/ false, /*bAllowExecutePinManagement=*/ true)
25172   Объявляет — URigVMPin* EntryExecutePin = FindExecutePin(EntryNode);
25173   Объявляет — URigVMPin* ReturnExecutePin = FindExecutePin(ReturnNode);
25175   Объявляет — const TArray<URigVMPin*> LinkedSourcePins = ReturnExecutePin->GetLinkedSourcePins();
25176   Объявляет — URigVMPin* ExecuteSourcePin = LinkedSourcePins.IsEmpty() ? nullptr : LinkedSourcePins[0];
25177   Цикл с условием — while(ExecuteSourcePin && !ExecuteSourcePin->GetNode()->IsA<URigVMFunctionEntryNode>())
25179     Объявляет — URigVMPin* ExecuteTargetPin = ExecuteSourcePin;
25180     Если (ExecuteSourcePin->GetNode()->IsControlFlowNode())
25182       Если (ExecuteSourcePin->GetFName() != FRigVMStruct::ControlFlowCompletedName)
25184         Объявляет — URigVMPin* CompletedPin = ExecuteSourcePin->GetNode()->FindPin(FRigVMStruct::ControlFlowCompletedName.ToString());
25185         Вызывает AddLink(CompletedPin, ReturnExecutePin)
25186         Записывает в ExecuteSourcePin значение CompletedPin
25187         Записывает в Result.bChangedContent значение true
25191     Если (ExecuteSourcePin->GetDirection() == ERigVMPinDirection::Output)
25193       Записывает в ExecuteTargetPin значение *ExecuteSourcePin->GetNode()->GetPins().FindByPredicate([](URigVMPin* Pin) { return Pin->IsExecuteContext() && (Pin->GetDirection() == ERigVMPinDirection::Input || Pin->GetDirection() == ERigVMPinDirection::IO); })
25199     Объявляет — const TArray<URigVMPin*>& SourcePins = ExecuteTargetPin->GetLinkedSourcePins();
25200     Если (SourcePins.IsEmpty())
25202       Вызывает AddLink(EntryExecutePin, ExecuteTargetPin)
25203       Выходит из ближайшего цикла или switch — break;
25205     Записывает в ExecuteSourcePin значение SourcePins[0]
25209 Возвращает Result
```

<a id="sym-735013"></a>

## URigVMController::PatchFunctionsWithInvalidReturnPaths::__anon19d554c04d02

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMController.cpp, строка 25041 · function

```
URigVMPin * URigVMController::PatchFunctionsWithInvalidReturnPaths::__anon19d554c04d02(URigVMNode* Node, ERigVMPinDirection Direction = ERigVMPinDirection::Invalid)
```

Лямбда AST · строки 25041–25058

```
25040 Захват лямбды — []
25042 Объявляет — URigVMPin* const* Result = Node->GetPins().FindByPredicate([Direction](const URigVMPin* Pin) { if (Direction == ERigVMPinDirection::Invalid) { return Pin->IsExecuteContext(); } else { return Pin->IsExecuteContext() && Pin->GetDirection() == Direction; } });
25053 Если (Result)
25055   Возвращает *Result
25057 Возвращает nullptr
```

<a id="sym-735014"></a>

## URigVMController::PatchFunctionsWithInvalidReturnPaths::__anon19d554c04d02::__anon19d554c04e02

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMController.cpp, строка 25043 · function

```
URigVMController::PatchFunctionsWithInvalidReturnPaths::__anon19d554c04d02::__anon19d554c04e02(const URigVMPin* Pin)
```

Лямбда AST · строки 25043–25052

```
25042 Захват лямбды — [Direction]
25044 Если (Direction == ERigVMPinDirection::Invalid)
25046   Возвращает Pin->IsExecuteContext()
25048 Иначе
25050   Возвращает Pin->IsExecuteContext() && Pin->GetDirection() == Direction
```

<a id="sym-735015"></a>

## URigVMController::PatchFunctionsWithInvalidReturnPaths::__anon19d554c04f02

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMController.cpp, строка 25194 · function

```
URigVMController::PatchFunctionsWithInvalidReturnPaths::__anon19d554c04f02(URigVMPin* Pin)
```

Лямбда AST · строки 25194–25196

```
25193 Захват лямбды — []
25195 Возвращает Pin->IsExecuteContext() && (Pin->GetDirection() == ERigVMPinDirection::Input || Pin->GetDirection() == ERigVMPinDirection::IO)
```

<a id="sym-735016"></a>

## URigVMController::PatchExecutePins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMController.cpp, строка 25212 · function

```
FRigVMClientPatchResult URigVMController::PatchExecutePins()
```

AST · строки 25212–25223

```
25214 Объявляет — FRigVMClientPatchResult Result;
25215 Если (const URigVMGraph* Graph = GetGraph())
25217   Перебор — for (URigVMNode* Node : Graph->GetNodes())
25219     Обновляет Result.bChangedContent операцией |= с CorrectExecutePinsOnNode(Node)
25222 Возвращает Result
```

<a id="sym-735017"></a>

## URigVMController::PatchLazyPins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMController.cpp, строка 25225 · function

```
FRigVMClientPatchResult URigVMController::PatchLazyPins()
```

AST · строки 25225–25249

```
25227 Объявляет — FRigVMClientPatchResult Result;
25228 Если (const URigVMGraph* Graph = GetGraph())
25230   Перебор — for (const URigVMNode* Node : Graph->GetNodes())
25232     Перебор — for(URigVMPin* Pin : Node->GetPins())
25234       Объявляет — const bool bShouldBeLazy = Node->ShouldInputPinComputeLazily(Pin);
25235       Если (Pin->bIsLazy != bShouldBeLazy)
25237         Объявляет — TArray<URigVMPin*> AllPins = {Pin};
25238         Цикл — for(int32 Index = 0; Index < AllPins.Num(); Index++)
25240           Записывает в AllPins[Index]->bIsLazy значение true
25241           Вызывает AllPins.Append(AllPins[Index]->GetSubPins())
25243         Записывает в Result.bChangedContent значение true
25248 Возвращает Result
```

<a id="sym-735018"></a>

## URigVMController::PatchConstantPins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMController.cpp, строка 25251 · function

```
FRigVMClientPatchResult URigVMController::PatchConstantPins()
```

AST · строки 25251–25270

```
25253 Объявляет — FRigVMClientPatchResult Result;
25254 Если (const URigVMGraph* Graph = GetGraph())
25256   Перебор — for (const URigVMNode* Node : Graph->GetNodes())
25258     Перебор — for(URigVMPin* Pin : Node->GetPins())
25260       Объявляет — const bool bShouldBeConstant = Node->IsPinConstant(Pin);
25261       Если (Pin->bIsConstant != bShouldBeConstant)
25263         Записывает в Pin->bIsConstant значение bShouldBeConstant
25264         Записывает в Result.bChangedContent значение true
25269 Возвращает Result
```

<a id="sym-735019"></a>

## URigVMController::PatchPinDefaultValues

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMController.cpp, строка 25272 · function

```
FRigVMClientPatchResult URigVMController::PatchPinDefaultValues()
```

AST · строки 25272–25337

```
25274 Объявляет — FRigVMClientPatchResult Result;
25275 Если (!CVarRigVMEnablePinOverrides.GetValueOnAnyThread())
25277   Возвращает Result
25280 Объявляет — FRigVMDefaultValueTypeGuard AutoDetectGuard(this, ERigVMPinDefaultValueType::AutoDetect, true);
25281 Если (const URigVMGraph* Graph = GetGraph())
25283   Перебор — for (const URigVMNode* Node : Graph->GetNodes())
25285     Объявляет — const TArray<URigVMPin*> Pins = Node->GetAllPinsRecursively();
25286     Перебор — for(URigVMPin* Pin : Pins)
25288       Если (Pin->CanProvideDefaultValue() && Pin->GetSubPins().IsEmpty())
25290         Если (Pin->GetDefaultValueType() == ERigVMPinDefaultValueType::AutoDetect)
25292           Объявляет — const FString DefaultValue = Pin->GetDefaultValue();
25293           Если (!DefaultValue.IsEmpty())
25297             Объявляет — const ERigVMPinDefaultValueType DefaultValueType = GetDefaultValueType(Pin, DefaultValue);
25298             Если (Pin->DefaultValueType != DefaultValueType)
25300               Записывает в Pin->DefaultValueType значение DefaultValueType
25301               Записывает в Result.bChangedContent значение true
25305         Иначе
25305           Если (!Pin->GetRootPin()->HasDefaultValueOverride())
25307             Если (Pin->GetDefaultValueType() == ERigVMPinDefaultValueType::Unset)
25312               Объявляет — FString OriginalDefaultValue = Pin->GetOriginalDefaultValue();
25313               Вызывает PostProcessDefaultValue(Pin, OriginalDefaultValue)
25314               Если (!OriginalDefaultValue.IsEmpty() && (Pin->GetCPPType() != RigVMTypeUtils::FStringType))
25316                 Если (Pin->IsValidDefaultValue(OriginalDefaultValue))
25318                   Объявляет — const FString DefaultValue = Pin->GetDefaultValue();
25319                   Если (!DefaultValue.Equals(OriginalDefaultValue, ESearchCase::CaseSensitive))
25321                     Объявляет — FRigVMDefaultValueTypeGuard OverrideGuard(this, ERigVMPinDefaultValueType::Unset, true);
25322                     Если (SetPinDefaultValue(Pin, OriginalDefaultValue, true, false, false))
25324                       Записывает в Result.bChangedContent значение true
25335 Возвращает Result
```

<a id="sym-735020"></a>

## URigVMController::PatchUserDefinedStructPinNames

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMController.cpp, строка 25339 · function

```
FRigVMClientPatchResult URigVMController::PatchUserDefinedStructPinNames()
```

AST · строки 25339–25400

```
25341 Объявляет — FRigVMClientPatchResult Result;
25342 Если (const URigVMGraph* Graph = GetGraph())
25344   Перебор — for (const URigVMNode* Node : Graph->GetNodes())
25346     Перебор — for (URigVMPin* Pin : Node->GetAllPinsRecursively())
25348       Если (UUserDefinedStruct* UDStruct = Cast<UUserDefinedStruct>(Pin->GetCPPTypeObject()))
25350         Перебор — for (URigVMPin* SubPin : Pin->GetSubPins())
25352           Объявляет — FString SubPinPath = SubPin->GetSubPinPath(Pin);
25353           Объявляет — const FProperty* StructSubProperty = UDStruct->FindPropertyByName(*SubPinPath);
25354           Если (!StructSubProperty)
25357             Записывает в StructSubProperty значение UDStruct->CustomFindProperty(*SubPinPath)
25359           Если (StructSubProperty)
25361             Объявляет — FString NewNameSubPin = *StructSubProperty->GetName();
25362             Если (!NewNameSubPin.Equals(SubPin->GetName(), ESearchCase::IgnoreCase))
25364               Записывает в Result.bChangedContent значение true
25368               Перебор — for (URigVMLink* Link : SubPin->GetSourceLinks(true))
25370                 Вызывает Link->UpdatePinPointers()
25372               Перебор — for (URigVMLink* Link : SubPin->GetTargetLinks(true))
25374                 Вызывает Link->UpdatePinPointers()
25376               Вызывает RenameObject(SubPin, *NewNameSubPin)
25377               Перебор — for (URigVMLink* Link : SubPin->GetSourceLinks(true))
25379                 Вызывает Link->UpdatePinPaths()
25381               Перебор — for (URigVMLink* Link : SubPin->GetTargetLinks(true))
25383                 Вызывает Link->UpdatePinPaths()
25387             Объявляет — FName DisplayName = *StructSubProperty->GetAuthoredName();
25388             Если (SubPin->GetDisplayName() != DisplayName)
25390               Записывает в Result.bChangedContent значение true
25391               Вызывает SubPin->SetDisplayName(DisplayName)
25399 Возвращает Result
```

<a id="sym-735021"></a>

## URigVMController::PatchLocalVariableTypes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMController.cpp, строка 25402 · function

```
FRigVMClientPatchResult URigVMController::PatchLocalVariableTypes()
```

AST · строки 25402–25413

```
25404 Объявляет — FRigVMClientPatchResult Result;
25405 Если (const URigVMGraph* Graph = GetGraph())
25407   Если (EnsureLocalVariableValidity())
25409     Записывает в Result.bChangedContent значение true
25412 Возвращает Result
```

<a id="sym-735022"></a>

## URigVMController::PatchPinGuidInCollapseNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMController.cpp, строка 25415 · function

```
FRigVMClientPatchResult URigVMController::PatchPinGuidInCollapseNodes()
```

AST · строки 25415–25469

```
25417 Объявляет — FRigVMClientPatchResult Result;
25418 Если (URigVMGraph* Graph = GetGraph())
25420   Перебор — for (URigVMNode* Node : Graph->GetNodes())
25422     Если (URigVMCollapseNode* CollapseNode = Cast<URigVMCollapseNode>(Node))
25424       Перебор — for (URigVMPin* Pin : CollapseNode->GetPins())
25426         Если (FGuid* PinGuid = CollapseNode->PinNameToGuid.Find(Pin->GetFName()))
25428           Если (Pin->IsDefinedAsInputVariable())
25430             Объявляет — FRigVMExternalVariable ExternalVariable = GetVariableByName(Pin->GetFName(), true);
25432             Если (ExternalVariable.GetGuid() != *PinGuid)
25434               Записывает в *PinGuid значение ExternalVariable.GetGuid()
25435               Записывает в Result.bChangedContent значение true
25438           Иначе
25443         Иначе
25445           Если (Pin->IsDefinedAsInputVariable())
25447             Объявляет — FRigVMExternalVariable ExternalVariable = GetVariableByName(Pin->GetFName(), true);
25448             Записывает в CollapseNode->PinNameToGuid.FindOrAdd(Pin->GetFName()) значение ExternalVariable.GetGuid()
25450           Иначе
25452             Записывает в CollapseNode->PinNameToGuid.FindOrAdd(Pin->GetFName()) значение FGuid::NewDeterministicGuid(Pin->GetPathName())
25454           Записывает в Result.bChangedContent значение true
25460   Перебор — for (FRigVMGraphVariableDescription& LocalVariable : Graph->LocalVariables)
25462     Объявляет — const FString VariablePath = FString::Printf(TEXT("%s.%s:%s"), *Graph->GetPathName(), *LocalVariable.Name.ToString(), *LocalVariable.CPPType);
25463     Записывает в LocalVariable.Guid значение FGuid::NewDeterministicGuid(VariablePath)
25464     Записывает в Result.bChangedContent значение true
25468 Возвращает Result
```

<a id="sym-735023"></a>

## URigVMController::PatchExternalVariablesToArguments

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMController.cpp, строка 25471 · function

```
FRigVMClientPatchResult URigVMController::PatchExternalVariablesToArguments(bool bInSetupUndoRedo)
```

AST · строки 25471–25540

```
25473 Объявляет — FRigVMClientPatchResult Result;
25474 Если (const URigVMGraph* Graph = GetGraph())
25476   Если (const URigVMFunctionLibrary* FunctionLibrary = Cast<URigVMFunctionLibrary>(Graph->GetParentGraph()))
25478     Если (const URigVMLibraryNode* CollapseNode = Cast<URigVMLibraryNode>(Graph->GetOuter()))
25481       Если (!FunctionLibrary->PublicFunctionNames.Contains(CollapseNode->GetFName()))
25483         Возвращает Result
25486       Объявляет — const TArray<FRigVMExternalVariable> ExternalVariables = Graph->GetExternalVariables();
25487       Объявляет — const TArray<FRigVMGraphVariableDescription> LocalVariables = Graph->GetLocalVariables(false);
25488       Перебор — for (const FRigVMExternalVariable& ExternalVariable : ExternalVariables)
25490         Если (CollapseNode->FindRootPinByName(ExternalVariable.GetName()))
25492           Переходит к следующей итерации — continue;
25494         Если (LocalVariables.ContainsByPredicate([&ExternalVariable](const FRigVMGraphVariableDescription& LocalVariable) -> bool { return ExternalVariable.GetName() == LocalVariable.Name; }))
25499           Переходит к следующей итерации — continue;
25502         Объявляет — const FString TypeName = ExternalVariable.GetExtendedCPPType().ToString();
25503         Объявляет — const FName PinName = AddExposedPin(ExternalVariable.GetName(), ERigVMPinDirection::Input, TypeName, *ExternalVariable.GetCPPTypeObjectPathName(), FString(), bInSetupUndoRedo, false, true);
25504         Записывает в Result.bSucceeded значение !PinName.IsNone()
25505         Если (Result.bSucceeded)
25507           Записывает в Result.bChangedContent значение true
25512   Иначе
25514     Перебор — for (const URigVMNode* Node : Graph->GetNodes())
25516       Объявляет — const URigVMFunctionReferenceNode* FunctionReferenceNode = Cast<URigVMFunctionReferenceNode>(Node);
25517       Если (!FunctionReferenceNode)
25519         Переходит к следующей итерации — continue;
25521       Перебор — for (URigVMPin* Pin : Node->GetPins())
25523         Если (Pin->IsDefinedAsInputVariable())
25525           Объявляет — const FString MappedVariablePath = FunctionReferenceNode->GetOuterVariablePath(Pin->GetFName());
25526           Если (MappedVariablePath.IsEmpty())
25528             Переходит к следующей итерации — continue;
25530           Если (BindPinToVariable(Pin, MappedVariablePath, bInSetupUndoRedo))
25532             Записывает в Result.bChangedContent значение true
25539 Возвращает Result
```

<a id="sym-735024"></a>

## URigVMController::PatchExternalVariablesToArguments::__anon19d554c05002

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMController.cpp, строка 25495 · function

```
bool URigVMController::PatchExternalVariablesToArguments::__anon19d554c05002(const FRigVMGraphVariableDescription& LocalVariable)
```

Лямбда AST · строки 25495–25497

```
25494 Захват лямбды — [&ExternalVariable]
25496 Возвращает ExternalVariable.GetName() == LocalVariable.Name
```

<a id="sym-735025"></a>

## URigVMController::GetDefaultValueType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMController.cpp, строка 25542 · function

```
ERigVMPinDefaultValueType URigVMController::GetDefaultValueType(const URigVMPin * InPin,const FString & InDefaultValue) const
```

AST · строки 25542–25581

```
25544 Если (!CVarRigVMEnablePinOverrides.GetValueOnAnyThread())
25546   Возвращает ERigVMPinDefaultValueType::AutoDetect
25550 Объявляет — ERigVMPinDefaultValueType Type = OptionalDefaultValueType.Get(InPin->GetDefaultValueType());
25552 Если (Type == ERigVMPinDefaultValueType::AutoDetect)
25554   Если (InDefaultValue.IsEmpty())
25556     Возвращает ERigVMPinDefaultValueType::Unset
25559   Объявляет — FString OriginalDefaultValue = InPin->GetOriginalDefaultValue();
25560   Вызывает PostProcessDefaultValue(InPin, OriginalDefaultValue)
25561   Если (OriginalDefaultValue.Equals(InDefaultValue, ESearchCase::CaseSensitive))
25563     Возвращает ERigVMPinDefaultValueType::Unset
25567   Если (OriginalDefaultValue.IsEmpty() && (InPin->GetCPPType() != RigVMTypeUtils::FStringType))
25569     Возвращает ERigVMPinDefaultValueType::AutoDetect
25572   Возвращает ERigVMPinDefaultValueType::Override
25575 Если (Type == ERigVMPinDefaultValueType::KeepValueType)
25577   Возвращает InPin->GetDefaultValueType()
25580 Возвращает Type
```

<a id="sym-735026"></a>

## URigVMController::GetActionStack

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMController.cpp, строка 25585 · function

```
URigVMActionStack * URigVMController::GetActionStack() const
```

AST · строки 25585–25589

```
25587 Объявляет — UE::TScopeLock Lock(ActionStackLock);
25588 Возвращает GetActionStack_NoLock()
```

<a id="sym-735027"></a>

## URigVMController::GetActionStack_NoLock

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMController.cpp, строка 25591 · function

```
URigVMActionStack * URigVMController::GetActionStack_NoLock() const
```

AST · строки 25591–25611

```
25593 Если (WeakActionStack.IsValid())
25595   Возвращает WeakActionStack.Get()
25597 Если (bIsRunningUnitTest)
25599   Объявляет — URigVMActionStack* ActionStack = NewObject<URigVMActionStack>(GetTransientPackage(), TEXT("ActionStack"));
25600   Записывает в WeakActionStack значение ActionStack
25601   Записывает в ActionStackHandle значение ActionStack->OnModified().AddLambda([&](ERigVMGraphNotifType NotifType, URigVMGraph* InGraph, UObject* InSubject) -> void { if(InGraph == GetGraph()) { Notify(NotifType, InSubject); } })
25607   Возвращает WeakActionStack.Get()
25609 Вызывает checkNoEntry()
25610 Возвращает nullptr
```

<a id="sym-735028"></a>

## URigVMController::GetActionStack_NoLock::__anon19d554c05102

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMController.cpp, строка 25601 · function

```
void URigVMController::GetActionStack_NoLock::__anon19d554c05102(ERigVMGraphNotifType NotifType, URigVMGraph* InGraph, UObject* InSubject)
```

Лямбда AST · строки 25601–25606

```
25601 Захват лямбды — [&]
25602 Если (InGraph == GetGraph())
25604   Вызывает Notify(NotifType, InSubject)
```

<a id="sym-735029"></a>

## URigVMController::SetActionStack

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMController.cpp, строка 25613 · function

```
void URigVMController::SetActionStack(URigVMActionStack * InActionStack)
```

AST · строки 25613–25617

```
25615 Объявляет — UE::TScopeLock Lock(ActionStackLock);
25616 Вызывает SetActionStack_NoLock(InActionStack)
```

<a id="sym-735030"></a>

## URigVMController::SetActionStack_NoLock

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMController.cpp, строка 25619 · function

```
void URigVMController::SetActionStack_NoLock(URigVMActionStack * InActionStack)
```

AST · строки 25619–25638

```
25621 Если (URigVMActionStack* PreviousActionStack = WeakActionStack.Get())
25623   Вызывает PreviousActionStack->OnModified().Remove(ActionStackHandle)
25624   Вызывает ActionStackHandle.Reset()
25627 Записывает в WeakActionStack значение InActionStack
25629 Если (URigVMActionStack* NewActionStack = WeakActionStack.Get())
25631   Записывает в ActionStackHandle значение NewActionStack->OnModified().AddLambda([&](ERigVMGraphNotifType NotifType, URigVMGraph* InGraph, UObject* InSubject) -> void { if(InGraph == GetGraph()) { Notify(NotifType, InSubject); } })
```

<a id="sym-735031"></a>

## URigVMController::SetActionStack_NoLock::__anon19d554c05202

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMController.cpp, строка 25631 · function

```
void URigVMController::SetActionStack_NoLock::__anon19d554c05202(ERigVMGraphNotifType NotifType, URigVMGraph* InGraph, UObject* InSubject)
```

Лямбда AST · строки 25631–25636

```
25631 Захват лямбды — [&]
25632 Если (InGraph == GetGraph())
25634   Вызывает Notify(NotifType, InSubject)
```

<a id="sym-735032"></a>

## URigVMControllerSettings::URigVMControllerSettings

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMController.cpp, строка 25640 · function

```
URigVMControllerSettings::URigVMControllerSettings(const FObjectInitializer & Initializer)
```

AST · строки 25640–25644

```
25641 Инициализирует — : Super(Initializer)
25643 Записывает в bAutoResolveTemplateNodesWhenLinkingExecute значение true
```

<a id="sym-735033"></a>

## FRigVMActionKey::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 15 · function

```
UScriptStruct * FRigVMActionKey::GetScriptStruct() const
```

AST · строки 15–18

```
17 Возвращает FindObjectChecked<UScriptStruct>(nullptr, *ScriptStructPath)
```

<a id="sym-735034"></a>

## FRigVMActionKey::GetAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 20 · function

```
TSharedPtr<FStructOnScope> FRigVMActionKey::GetAction() const
```

AST · строки 20–26

```
22 Объявляет — UScriptStruct* ScriptStruct = GetScriptStruct();
23 Объявляет — TSharedPtr<FStructOnScope> StructOnScope = MakeShareable(new FStructOnScope(ScriptStruct));
24 Вызывает ScriptStruct->ImportText(*ExportedText, StructOnScope->GetStructMemory(), nullptr, PPF_None, nullptr, ScriptStruct->GetName())
25 Возвращает StructOnScope
```

<a id="sym-735035"></a>

## FRigVMActionWrapper::FRigVMActionWrapper

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 28 · function

```
FRigVMActionWrapper::FRigVMActionWrapper(const FRigVMActionKey & Key)
```

AST · строки 28–31

```
30 Записывает в StructOnScope значение Key.GetAction()
```

<a id="sym-735036"></a>

## FRigVMActionWrapper::~FRigVMActionWrapper

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 32 · function

```
FRigVMActionWrapper::~FRigVMActionWrapper()
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-735037"></a>

## FRigVMActionWrapper::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 36 · function

```
const UScriptStruct * FRigVMActionWrapper::GetScriptStruct() const
```

AST · строки 36–39

```
38 Возвращает CastChecked<UScriptStruct>(StructOnScope->GetStruct())
```

<a id="sym-735038"></a>

## FRigVMActionWrapper::GetAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 41 · function

```
FRigVMBaseAction * FRigVMActionWrapper::GetAction(URigVMController * InLastController) const
```

AST · строки 41–56

```
43 Объявляет — FRigVMBaseAction* Action = (FRigVMBaseAction*)StructOnScope->GetStructMemory();
44 Вызывает Action->EnsureControllerValidity()
48 Если (Action->WeakController.IsValid() && IsValid(InLastController) && InLastController->IsValidGraph())
50   Если (Action->ControllerPath.ToString() == InLastController->GetPathName())
52     Записывает в Action->WeakController значение InLastController
55 Возвращает Action
```

<a id="sym-735039"></a>

## FRigVMActionWrapper::ExportText

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 58 · function

```
FString FRigVMActionWrapper::ExportText() const
```

AST · строки 58–68

```
60 Объявляет — FString ExportedText;
61 Если (StructOnScope.IsValid() && StructOnScope->IsValid())
63   Объявляет — const UScriptStruct* ScriptStruct = GetScriptStruct();
64   Объявляет — FStructOnScope DefaultScope(ScriptStruct);
65   Вызывает ScriptStruct->ExportText(ExportedText, GetAction(), DefaultScope.GetStructMemory(), nullptr, PPF_None, nullptr)
67 Возвращает ExportedText
```

<a id="sym-735040"></a>

## URigVMActionStack::GetDisabledActionStack

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 70 · function

```
URigVMActionStack * URigVMActionStack::GetDisabledActionStack()
```

AST · строки 70–73

```
72 Возвращает StaticClass()->GetDefaultObject<URigVMActionStack>()
```

<a id="sym-735041"></a>

## URigVMActionStack::OpenUndoBracket

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 75 · function

```
bool URigVMActionStack::OpenUndoBracket(URigVMController * InController,const FString & InTitle)
```

AST · строки 75–86

```
77 Если (IsDisabled())
79   Возвращает true
81 Объявляет — FRigVMBaseAction* Action = new FRigVMBaseAction(InController);
82 Записывает в Action->Title значение InTitle
83 Вызывает BracketActions.Add(Action)
84 Вызывает BeginAction(*Action)
85 Возвращает true
```

<a id="sym-735042"></a>

## URigVMActionStack::CloseUndoBracket

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 88 · function

```
bool URigVMActionStack::CloseUndoBracket(URigVMController * InController)
```

AST · строки 88–105

```
90 Если (IsDisabled())
92   Возвращает true
94 Если (ensure(BracketActions.Num() > 0))
96   Если (BracketActions.Last()->IsEmpty())
98     Возвращает CancelUndoBracket(InController)
100   Объявляет — FRigVMBaseAction* Action = BracketActions.Pop();
101   Вызывает EndAction(*Action)
102   Операция — delete(Action)
104 Возвращает true
```

<a id="sym-735043"></a>

## URigVMActionStack::CancelUndoBracket

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 107 · function

```
bool URigVMActionStack::CancelUndoBracket(URigVMController * InController)
```

AST · строки 107–118

```
109 Если (IsDisabled())
111   Возвращает true
113 Вызывает ensure(BracketActions.Num() > 0)
114 Объявляет — FRigVMBaseAction* Action = BracketActions.Pop();
115 Вызывает CancelAction(*Action)
116 Операция — delete(Action)
117 Возвращает true
```

<a id="sym-735044"></a>

## URigVMActionStack::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 120 · function

```
bool URigVMActionStack::Undo(URigVMController * InController)
```

AST · строки 120–149

```
122 Если (UndoActions.Num() == 0 && InController)
124   Вызывает InController->ReportWarning(TEXT("Nothing to undo."))
125   Возвращает false
128 Объявляет — FRigVMActionKey KeyToUndo = UndoActions.Pop();
129 Записывает в ActionIndex значение UndoActions.Num()
131 Объявляет — FRigVMActionWrapper Wrapper(KeyToUndo);
133 Ветка препроцессора — #if RIGVM_ACTIONSTACK_VERBOSE_LOG
134   Объявляет — TGuardValue<int32> TabDepthGuard(LogActionDepth, 0);
135   Вызывает LogAction(Wrapper.GetScriptStruct(), *Wrapper.GetAction(), FRigVMBaseAction::UndoPrefix)
138 Если (Wrapper.GetAction(InController)->Undo())
140   Вызывает RedoActions.Add(KeyToUndo)
141   Возвращает true
144 Если (InController)
146   Вызывает InController->ReportAndNotifyErrorf(TEXT("Error while undoing action %s."), *Wrapper.GetAction()->Title)
148 Возвращает false
```

<a id="sym-735045"></a>

## URigVMActionStack::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 151 · function

```
bool URigVMActionStack::Redo(URigVMController * InController)
```

AST · строки 151–180

```
153 Если (RedoActions.Num() == 0 && InController)
155   Вызывает InController->ReportWarning(TEXT("Nothing to redo."))
156   Возвращает false
159 Объявляет — FRigVMActionKey KeyToRedo = RedoActions.Pop();
161 Объявляет — FRigVMActionWrapper Wrapper(KeyToRedo);
163 Ветка препроцессора — #if RIGVM_ACTIONSTACK_VERBOSE_LOG
164   Объявляет — TGuardValue<int32> TabDepthGuard(LogActionDepth, 0);
165   Вызывает LogAction(Wrapper.GetScriptStruct(), *Wrapper.GetAction(), FRigVMBaseAction::RedoPrefix)
168 Если (Wrapper.GetAction(InController)->Redo())
170   Вызывает UndoActions.Add(KeyToRedo)
171   Записывает в ActionIndex значение UndoActions.Num()
172   Возвращает true
175 Если (InController)
177   Вызывает InController->ReportAndNotifyErrorf(TEXT("Error while undoing action %s."), *Wrapper.GetAction()->Title)
179 Возвращает false
```

<a id="sym-735046"></a>

## URigVMActionStack::PostTransacted

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 184 · function

```
void URigVMActionStack::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

AST · строки 184–225

```
186 Если (TransactionEvent.GetEventType() == ETransactionObjectEventType::UndoRedo)
188   Объявляет — int32 DesiredActionIndex = ActionIndex;
189   Записывает в ActionIndex значение UndoActions.Num()
191   Если (DesiredActionIndex == ActionIndex)
193     Завершает вызов без значения
196   Вызывает ModifiedEvent.Broadcast(ERigVMGraphNotifType::InteractionBracketOpened, nullptr, nullptr)
198   Цикл с условием — while (DesiredActionIndex < ActionIndex)
200     Если (UndoActions.Num() == 0)
202       Выходит из ближайшего цикла или switch — break;
204     Если (!Undo(nullptr))
206       Вызывает ModifiedEvent.Broadcast(ERigVMGraphNotifType::InteractionBracketCanceled, nullptr, nullptr)
207       Завершает вызов без значения
210   Цикл с условием — while (DesiredActionIndex > ActionIndex)
212     Если (RedoActions.Num() == 0)
214       Выходит из ближайшего цикла или switch — break;
216     Если (!Redo(nullptr))
218       Вызывает ModifiedEvent.Broadcast(ERigVMGraphNotifType::InteractionBracketCanceled, nullptr, nullptr)
219       Завершает вызов без значения
223   Вызывает ModifiedEvent.Broadcast(ERigVMGraphNotifType::InteractionBracketClosed, nullptr, nullptr)
```

<a id="sym-735047"></a>

## URigVMActionStack::IsDisabled

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 227 · function

```
bool URigVMActionStack::IsDisabled() const
```

Возвращает результат HasAnyFlags с аргументами RF_ClassDefaultObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает HasAnyFlags(RF_ClassDefaultObject)
```

<a id="sym-735048"></a>

## URigVMActionStack::LogAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 234 · function

```
void URigVMActionStack::LogAction(const UScriptStruct * InActionStruct,const FRigVMBaseAction & InAction,const FString & InPrefix)
```

AST · строки 234–264

```
236 Если (bSuspendLogActions)
238   Завершает вызов без значения
241 Если (URigVMController* Controller = InAction.GetController())
243   Объявляет — static TArray<FString> TabPrefix = {TEXT(""), TEXT("  ")};
245   Цикл с условием — while(TabPrefix.Num() <= LogActionDepth)
247     Вызывает TabPrefix.Add(TabPrefix.Last() + TabPrefix[1])
250   Объявляет — const FString ActionContent = FRigVMStruct::ExportToFullyQualifiedText(InActionStruct, (const uint8*)&InAction);
251   Вызывает Controller->ReportInfof(TEXT("%s%s: %s (%s) '%s"), *TabPrefix[LogActionDepth], *InPrefix, *InAction.GetTitle(), *InActionStruct->GetStructCPPName(), *ActionContent)
254 Если (InPrefix == FRigVMBaseAction::AddActionPrefix)
256   Объявляет — URigVMController* Controller = InAction.GetController();
257   Объявляет — TGuardValue<int32> ActionDepthGuard(LogActionDepth, LogActionDepth + 1);
258   Перебор — for(const FRigVMActionKey& SubAction : InAction.SubActions)
260     Объявляет — const FRigVMActionWrapper Wrapper(SubAction);
261     Вызывает LogAction(Wrapper.GetScriptStruct(), *Wrapper.GetAction(Controller), InPrefix)
```

<a id="sym-735049"></a>

## FRigVMBaseAction::FRigVMBaseAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 271 · function

```
FRigVMBaseAction::FRigVMBaseAction(URigVMController * InController)
```

AST · строки 271–291

```
272 Инициализирует — : WeakController(InController) , Title(TEXT("Action"))
275 Если (InController)
277   Записывает в ControllerPath значение InController
279   Если (IRigVMClientHost* ClientHost = InController->GetClientHost())
281     Если (FRigVMClient* Client = ClientHost->GetRigVMClient())
283       Если (UObject* ClientOuter = Client->GetOuter())
285         Записывает в ClientHostPath значение ClientOuter
286         Записывает в ControllerModelPath значение InController->GetGraph()->GetNodePath()
```

<a id="sym-735050"></a>

## FRigVMBaseAction::GetController

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 293 · function

```
URigVMController * FRigVMBaseAction::GetController() const
```

AST · строки 293–320

```
295 Вызывает EnsureControllerValidity()
296 Если (!WeakController.IsValid())
298   Если (URigVMController* Controller = Cast<URigVMController>(ControllerPath.ResolveObject()))
300     Записывает в WeakController значение Controller
303 Если (!WeakController.IsValid())
305   Если (UObject* ClientOuter = ClientHostPath.ResolveObject())
307     Если (IRigVMClientHost* ClientHost = Cast<IRigVMClientHost>(ClientOuter))
309       Если (FRigVMClient* Client = ClientHost->GetRigVMClient())
311         Если (const URigVMGraph* Graph = Client->GetModel(ControllerModelPath))
313           Записывает в WeakController значение Client->GetOrCreateController(Graph)
319 Возвращает WeakController.Get()
```

<a id="sym-735051"></a>

## FRigVMBaseAction::EnsureControllerValidity

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 322 · function

```
void FRigVMBaseAction::EnsureControllerValidity() const
```

AST · строки 322–334

```
324 Если (WeakController.IsValid())
326   Если (const URigVMController* Controller = WeakController.Get())
328     Если (!IsValid(Controller) || !Controller->IsValidGraph())
330       Вызывает WeakController.Reset()
```

<a id="sym-735052"></a>

## FRigVMBaseAction::Merge

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 336 · function

```
bool FRigVMBaseAction::Merge(const FRigVMBaseAction * Other)
```

AST · строки 336–339

```
338 Возвращает SubActions.Num() == 0 && Other->SubActions.Num() == 0
```

<a id="sym-735053"></a>

## FRigVMBaseAction::MakesObsolete

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 341 · function

```
bool FRigVMBaseAction::MakesObsolete(const FRigVMBaseAction * Other) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 341–344

```
343 Возвращает false
```

<a id="sym-735054"></a>

## FRigVMBaseAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 346 · function

```
bool FRigVMBaseAction::Undo()
```

AST · строки 346–376

```
348 Объявляет — URigVMController* Controller = GetController();
349 Если (Controller == nullptr)
351   Возвращает false
354 Ветка препроцессора — #if RIGVM_ACTIONSTACK_VERBOSE_LOG
355   Объявляет — URigVMActionStack* Stack = Controller->GetActionStack();
356   Вызывает check(Stack)
357   Объявляет — TGuardValue<int32> TabDepthGuard(Stack->LogActionDepth, Stack->LogActionDepth + 1);
359 Объявляет — TGuardValue<bool> TransactionGuard(Controller->bIsTransacting, true);
361 Объявляет — bool Result = true;
362 Цикл — for (int32 KeyIndex = SubActions.Num() - 1; KeyIndex >= 0; KeyIndex--)
364   Объявляет — FRigVMActionWrapper Wrapper(SubActions[KeyIndex]);
365   Объявляет — FRigVMBaseAction* SubAction = Wrapper.GetAction(Controller);
366   Ветка препроцессора — #if RIGVM_ACTIONSTACK_VERBOSE_LOG
367     Вызывает SubAction->LogAction(UndoPrefix)
369   Если (!SubAction->Undo())
371     Вызывает Controller->ReportAndNotifyErrorf(TEXT("Error while undoing action '%s'."), *SubAction->Title)
372     Записывает в Result значение false
375 Возвращает Result
```

<a id="sym-735055"></a>

## FRigVMBaseAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 378 · function

```
bool FRigVMBaseAction::Redo()
```

AST · строки 378–407

```
380 Объявляет — URigVMController* Controller = GetController();
381 Если (Controller == nullptr)
383   Возвращает false
386 Ветка препроцессора — #if RIGVM_ACTIONSTACK_VERBOSE_LOG
387   Объявляет — URigVMActionStack* Stack = Controller->GetActionStack();
388   Вызывает check(Stack)
389   Объявляет — TGuardValue<int32> TabDepthGuard(Stack->LogActionDepth, Stack->LogActionDepth + 1);
391 Объявляет — TGuardValue<bool> TransactionGuard(Controller->bIsTransacting, true);
393 Объявляет — bool Result = true;
394 Цикл — for (int32 KeyIndex = 0; KeyIndex < SubActions.Num(); KeyIndex++)
396   Объявляет — FRigVMActionWrapper Wrapper(SubActions[KeyIndex]);
397   Ветка препроцессора — #if RIGVM_ACTIONSTACK_VERBOSE_LOG
398     Вызывает Wrapper.GetAction()->LogAction(RedoPrefix)
400   Если (!Wrapper.GetAction()->Redo())
402     Вызывает Controller->ReportAndNotifyErrorf(TEXT("Error while redoing action '%s'."), *Wrapper.GetAction()->Title)
403     Записывает в Result значение false
406 Возвращает Result
```

<a id="sym-735056"></a>

## FRigVMBaseAction::StoreNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 409 · function

```
bool FRigVMBaseAction::StoreNode(const URigVMNode * InNode,bool bIsPriorChange)
```

AST · строки 409–433

```
411 Объявляет — URigVMController* Controller = GetController();
412 Если (Controller == nullptr)
414   Возвращает false
417 Вызывает check(InNode)
419 Объявляет — const FString& Content = Controller->ExportNodesToText({InNode->GetFName()}, true);
420 Если (!Content.IsEmpty())
422   Объявляет — FRigVMActionNodeContent& StoredContent = ExportedNodes.FindOrAdd(InNode->GetFName());
423   Если (bIsPriorChange)
425     Записывает в StoredContent.Old значение Content
427   Иначе
429     Записывает в StoredContent.New значение Content
432 Возвращает !Content.IsEmpty()
```

<a id="sym-735057"></a>

## FRigVMBaseAction::RestoreNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 435 · function

```
bool FRigVMBaseAction::RestoreNode(const FName & InNodeName,bool bIsUndoing)
```

AST · строки 435–467

```
437 Объявляет — URigVMController* Controller = GetController();
438 Если (Controller == nullptr)
440   Возвращает false
443 Объявляет — URigVMGraph* Graph = Controller->GetGraph();
444 Вызывает check(Graph)
446 Объявляет — FRigVMActionNodeContent& Content = ExportedNodes.FindChecked(InNodeName);
448 Если (URigVMNode* ExistingNode = Graph->FindNodeByName(InNodeName))
450   Если (!Controller->RemoveNode(ExistingNode, false, false))
452     Возвращает false
456 Объявляет — const FString& ContentToImport = bIsUndoing ? Content.Old : Content.New;
457 Объявляет — const TArray<FName> ImportedNodeNames = Controller->ImportNodesFromText(ContentToImport, false, false);
458 Если (ImportedNodeNames.Num() == 1)
460   Если (!ImportedNodeNames[0].IsEqual(InNodeName, ENameCase::CaseSensitive))
462     Возвращает false
466 Возвращает true
```

<a id="sym-735058"></a>

## FRigVMBaseAction::LogAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 471 · function

```
void FRigVMBaseAction::LogAction(const FString & InPrefix) const
```

AST · строки 471–484

```
473 Объявляет — URigVMController* Controller = GetController();
474 Если (Controller == nullptr)
476   Завершает вызов без значения
479 Объявляет — URigVMActionStack* Stack = Controller->GetActionStack();
480 Вызывает check(Stack)
481 Объявляет — TGuardValue<int32> TabDepthGuard(Stack->LogActionDepth, Stack->LogActionDepth + 1);
483 Вызывает Stack->LogAction(GetScriptStruct(), *this, InPrefix)
```

<a id="sym-735059"></a>

## FRigVMInjectNodeIntoPinAction::FRigVMInjectNodeIntoPinAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 488 · function

```
FRigVMInjectNodeIntoPinAction::FRigVMInjectNodeIntoPinAction()
```

AST · строки 488–496

```
489 Инициализирует — : FRigVMBaseAction(nullptr) , PinPath() , bAsInput(false) , InputPinName(NAME_None) , OutputPinName(NAME_None) , NodePath()
495 Пустое тело функции.
```

<a id="sym-735060"></a>

## FRigVMInjectNodeIntoPinAction::FRigVMInjectNodeIntoPinAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 498 · function

```
FRigVMInjectNodeIntoPinAction::FRigVMInjectNodeIntoPinAction(URigVMController * InController,URigVMInjectionInfo * InInjectionInfo)
```

AST · строки 498–512

```
499 Инициализирует — : FRigVMBaseAction(InController) , PinPath(InInjectionInfo->GetPin()->GetPinPath()) , bAsInput(InInjectionInfo->bInjectedAsInput) , NodePath(InInjectionInfo->Node->GetName())
504 Если (InInjectionInfo->InputPin)
506   Записывает в InputPinName значение InInjectionInfo->InputPin->GetFName()
508 Если (InInjectionInfo->OutputPin)
510   Записывает в OutputPinName значение InInjectionInfo->OutputPin->GetFName()
```

<a id="sym-735061"></a>

## FRigVMInjectNodeIntoPinAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 514 · function

```
bool FRigVMInjectNodeIntoPinAction::Undo()
```

AST · строки 514–521

```
516 Если (!FRigVMBaseAction::Undo())
518   Возвращает false
520 Возвращает GetController()->EjectNodeFromPin(*PinPath, false) != nullptr
```

<a id="sym-735062"></a>

## FRigVMInjectNodeIntoPinAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 523 · function

```
bool FRigVMInjectNodeIntoPinAction::Redo()
```

AST · строки 523–536

```
525 Если (!CanUndoRedo())
527   Возвращает false
529 Ветка препроцессора — #if WITH_EDITOR
530   Если (URigVMInjectionInfo* InjectionInfo = GetController()->InjectNodeIntoPin(PinPath, bAsInput, InputPinName, OutputPinName, false))
532     Возвращает FRigVMBaseAction::Redo()
535 Возвращает false
```

<a id="sym-735063"></a>

## FRigVMEjectNodeFromPinAction::FRigVMEjectNodeFromPinAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 538 · function

```
FRigVMEjectNodeFromPinAction::FRigVMEjectNodeFromPinAction()
```

AST · строки 538–541

```
539 Инициализирует — : FRigVMInjectNodeIntoPinAction()
540 Пустое тело функции.
```

<a id="sym-735064"></a>

## FRigVMEjectNodeFromPinAction::FRigVMEjectNodeFromPinAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 543 · function

```
FRigVMEjectNodeFromPinAction::FRigVMEjectNodeFromPinAction(URigVMController * InController,URigVMInjectionInfo * InInjectionInfo)
```

AST · строки 543–546

```
544 Инициализирует — : FRigVMInjectNodeIntoPinAction(InController, InInjectionInfo)
545 Пустое тело функции.
```

<a id="sym-735065"></a>

## FRigVMEjectNodeFromPinAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 548 · function

```
bool FRigVMEjectNodeFromPinAction::Undo()
```

AST · строки 548–560

```
550 Если (!FRigVMBaseAction::Undo())
552   Возвращает false
554 Ветка препроцессора — #if WITH_EDITOR
555   Объявляет — const URigVMInjectionInfo* InjectionInfo = GetController()->InjectNodeIntoPin(PinPath, bAsInput, InputPinName, OutputPinName, false);
556   Возвращает InjectionInfo != nullptr
557   Ветка препроцессора — #else
558     Возвращает false
```

<a id="sym-735066"></a>

## FRigVMEjectNodeFromPinAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 562 · function

```
bool FRigVMEjectNodeFromPinAction::Redo()
```

AST · строки 562–573

```
564 Если (!CanUndoRedo())
566   Возвращает false
568 Если (GetController()->EjectNodeFromPin(*PinPath, false) != nullptr)
570   Возвращает FRigVMBaseAction::Redo()
572 Возвращает false
```

<a id="sym-735067"></a>

## FRigVMRemoveNodesAction::FRigVMRemoveNodesAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 575 · function

```
FRigVMRemoveNodesAction::FRigVMRemoveNodesAction()
```

AST · строки 575–578

```
576 Инициализирует — : FRigVMBaseAction(nullptr)
577 Пустое тело функции.
```

<a id="sym-735068"></a>

## FRigVMRemoveNodesAction::FRigVMRemoveNodesAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 580 · function

```
FRigVMRemoveNodesAction::FRigVMRemoveNodesAction(URigVMController * InController,TArray<URigVMNode * > InNodes)
```

AST · строки 580–588

```
581 Инициализирует — : FRigVMBaseAction(InController)
583 Вызывает Algo::Transform(InNodes, NodeNames, [](const URigVMNode* Node) -> FName { return Node->GetFName(); })
587 Записывает в ExportedContent значение InController->ExportNodesToText(NodeNames, true)
```

<a id="sym-735069"></a>

## FRigVMRemoveNodesAction::FRigVMRemoveNodesAction::__anon8ec89eb10102

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 584 · function

```
FName FRigVMRemoveNodesAction::FRigVMRemoveNodesAction::__anon8ec89eb10102(const URigVMNode* Node)
```

Лямбда AST · строки 584–586

```
583 Захват лямбды — []
585 Возвращает Node->GetFName()
```

<a id="sym-735070"></a>

## FRigVMRemoveNodesAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 590 · function

```
bool FRigVMRemoveNodesAction::Undo()
```

AST · строки 590–598

```
592 Если (!FRigVMBaseAction::Undo())
594   Возвращает false
596 Объявляет — const TArray<FName> NewNodeNames = GetController()->ImportNodesFromText(ExportedContent, false, false);
597 Возвращает NewNodeNames.Num() == NodeNames.Num()
```

<a id="sym-735071"></a>

## FRigVMRemoveNodesAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 600 · function

```
bool FRigVMRemoveNodesAction::Redo()
```

AST · строки 600–611

```
602 Если (!CanUndoRedo())
604   Возвращает false
606 Если (GetController()->RemoveNodesByName(NodeNames, false, false))
608   Возвращает FRigVMBaseAction::Redo()
610 Возвращает false
```

<a id="sym-735072"></a>

## FRigVMSetNodeSelectionAction::FRigVMSetNodeSelectionAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 613 · function

```
FRigVMSetNodeSelectionAction::FRigVMSetNodeSelectionAction()
```

AST · строки 613–616

```
614 Инициализирует — : FRigVMBaseAction(nullptr)
615 Пустое тело функции.
```

<a id="sym-735073"></a>

## FRigVMSetNodeSelectionAction::FRigVMSetNodeSelectionAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 618 · function

```
FRigVMSetNodeSelectionAction::FRigVMSetNodeSelectionAction(URigVMController * InController,URigVMGraph * InGraph,TArray<FName> InNewSelection)
```

AST · строки 618–623

```
619 Инициализирует — : FRigVMBaseAction(InController)
621 Записывает в OldSelection значение InGraph->GetSelectNodes()
622 Записывает в NewSelection значение InNewSelection
```

<a id="sym-735074"></a>

## FRigVMSetNodeSelectionAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 625 · function

```
bool FRigVMSetNodeSelectionAction::Undo()
```

AST · строки 625–632

```
627 Если (!FRigVMBaseAction::Undo())
629   Возвращает false
631 Возвращает GetController()->SetNodeSelection(OldSelection, false)
```

<a id="sym-735075"></a>

## FRigVMSetNodeSelectionAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 634 · function

```
bool FRigVMSetNodeSelectionAction::Redo()
```

AST · строки 634–645

```
636 Если (!CanUndoRedo())
638   Возвращает false
640 Если (!GetController()->SetNodeSelection(NewSelection, false))
642   Возвращает false
644 Возвращает FRigVMBaseAction::Redo()
```

<a id="sym-735076"></a>

## FRigVMSetNodePositionAction::FRigVMSetNodePositionAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 647 · function

```
FRigVMSetNodePositionAction::FRigVMSetNodePositionAction()
```

AST · строки 647–652

```
648 Инициализирует — : FRigVMBaseAction(nullptr) , OldPosition(FVector2D::ZeroVector) , NewPosition(FVector2D::ZeroVector)
651 Пустое тело функции.
```

<a id="sym-735077"></a>

## FRigVMSetNodePositionAction::FRigVMSetNodePositionAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 654 · function

```
FRigVMSetNodePositionAction::FRigVMSetNodePositionAction(URigVMController * InController,URigVMNode * InNode,const FVector2D & InNewPosition)
```

AST · строки 654–660

```
655 Инициализирует — : FRigVMBaseAction(InController) , NodePath(InNode->GetNodePath()) , OldPosition(InNode->GetPosition()) , NewPosition(InNewPosition)
659 Пустое тело функции.
```

<a id="sym-735078"></a>

## FRigVMSetNodePositionAction::Merge

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 662 · function

```
bool FRigVMSetNodePositionAction::Merge(const FRigVMBaseAction * Other)
```

AST · строки 662–677

```
664 Если (!FRigVMBaseAction::Merge(Other))
666   Возвращает false
669 Объявляет — const FRigVMSetNodePositionAction* Action = (const FRigVMSetNodePositionAction*)Other;
670 Если (NodePath != Action->NodePath)
672   Возвращает false
675 Записывает в NewPosition значение Action->NewPosition
676 Возвращает true
```

<a id="sym-735079"></a>

## FRigVMSetNodePositionAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 679 · function

```
bool FRigVMSetNodePositionAction::Undo()
```

AST · строки 679–686

```
681 Если (!FRigVMBaseAction::Undo())
683   Возвращает false
685 Возвращает GetController()->SetNodePositionByName(*NodePath, OldPosition, false)
```

<a id="sym-735080"></a>

## FRigVMSetNodePositionAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 688 · function

```
bool FRigVMSetNodePositionAction::Redo()
```

AST · строки 688–699

```
690 Если (!CanUndoRedo())
692   Возвращает false
694 Если (!GetController()->SetNodePositionByName(*NodePath, NewPosition, false))
696   Возвращает false
698 Возвращает FRigVMBaseAction::Redo()
```

<a id="sym-735081"></a>

## FRigVMSetNodeSizeAction::FRigVMSetNodeSizeAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 701 · function

```
FRigVMSetNodeSizeAction::FRigVMSetNodeSizeAction()
```

AST · строки 701–706

```
702 Инициализирует — : FRigVMBaseAction(nullptr) , OldSize(FVector2D::ZeroVector) , NewSize(FVector2D::ZeroVector)
705 Пустое тело функции.
```

<a id="sym-735082"></a>

## FRigVMSetNodeSizeAction::FRigVMSetNodeSizeAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 708 · function

```
FRigVMSetNodeSizeAction::FRigVMSetNodeSizeAction(URigVMController * InController,URigVMNode * InNode,const FVector2D & InNewSize)
```

AST · строки 708–714

```
709 Инициализирует — : FRigVMBaseAction(InController) , NodePath(InNode->GetNodePath()) , OldSize(InNode->GetSize()) , NewSize(InNewSize)
713 Пустое тело функции.
```

<a id="sym-735083"></a>

## FRigVMSetNodeSizeAction::Merge

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 716 · function

```
bool FRigVMSetNodeSizeAction::Merge(const FRigVMBaseAction * Other)
```

AST · строки 716–731

```
718 Если (!FRigVMBaseAction::Merge(Other))
720   Возвращает false
723 Объявляет — const FRigVMSetNodeSizeAction* Action = (const FRigVMSetNodeSizeAction*)Other;
724 Если (NodePath != Action->NodePath)
726   Возвращает false
729 Записывает в NewSize значение Action->NewSize
730 Возвращает true
```

<a id="sym-735084"></a>

## FRigVMSetNodeSizeAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 733 · function

```
bool FRigVMSetNodeSizeAction::Undo()
```

AST · строки 733–740

```
735 Если (!FRigVMBaseAction::Undo())
737   Возвращает false
739 Возвращает GetController()->SetNodeSizeByName(*NodePath, OldSize, false)
```

<a id="sym-735085"></a>

## FRigVMSetNodeSizeAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 742 · function

```
bool FRigVMSetNodeSizeAction::Redo()
```

AST · строки 742–753

```
744 Если (!CanUndoRedo())
746   Возвращает false
748 Если (!GetController()->SetNodeSizeByName(*NodePath, NewSize, false))
750   Возвращает false
752 Возвращает FRigVMBaseAction::Redo()
```

<a id="sym-735086"></a>

## FRigVMSetNodeTitleAction::FRigVMSetNodeTitleAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 755 · function

```
FRigVMSetNodeTitleAction::FRigVMSetNodeTitleAction()
```

AST · строки 755–760

```
756 Инициализирует — : FRigVMBaseAction(nullptr) , OldTitle() , NewTitle()
759 Пустое тело функции.
```

<a id="sym-735087"></a>

## FRigVMSetNodeTitleAction::FRigVMSetNodeTitleAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 762 · function

```
FRigVMSetNodeTitleAction::FRigVMSetNodeTitleAction(URigVMController * InController,URigVMNode * InNode,const FString & InNewTitle)
```

AST · строки 762–768

```
763 Инициализирует — : FRigVMBaseAction(InController) , NodePath(InNode->GetNodePath()) , OldTitle(InNode->GetNodeTitleRaw()) , NewTitle(InNewTitle)
767 Пустое тело функции.
```

<a id="sym-735088"></a>

## FRigVMSetNodeTitleAction::Merge

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 770 · function

```
bool FRigVMSetNodeTitleAction::Merge(const FRigVMBaseAction * Other)
```

AST · строки 770–785

```
772 Если (!FRigVMBaseAction::Merge(Other))
774   Возвращает false
777 Объявляет — const FRigVMSetNodeTitleAction* Action = (const FRigVMSetNodeTitleAction*)Other;
778 Если (NodePath != Action->NodePath)
780   Возвращает false
783 Записывает в NewTitle значение Action->NewTitle
784 Возвращает true
```

<a id="sym-735089"></a>

## FRigVMSetNodeTitleAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 787 · function

```
bool FRigVMSetNodeTitleAction::Undo()
```

AST · строки 787–794

```
789 Если (!FRigVMBaseAction::Undo())
791   Возвращает false
793 Возвращает GetController()->SetNodeTitleByName(*NodePath, OldTitle, false)
```

<a id="sym-735090"></a>

## FRigVMSetNodeTitleAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 796 · function

```
bool FRigVMSetNodeTitleAction::Redo()
```

AST · строки 796–807

```
798 Если (!CanUndoRedo())
800   Возвращает false
802 Если (!GetController()->SetNodeTitleByName(*NodePath, NewTitle, false))
804   Возвращает false
806 Возвращает FRigVMBaseAction::Redo()
```

<a id="sym-735091"></a>

## FRigVMSetNodeColorAction::FRigVMSetNodeColorAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 809 · function

```
FRigVMSetNodeColorAction::FRigVMSetNodeColorAction()
```

AST · строки 809–814

```
810 Инициализирует — : FRigVMBaseAction(nullptr) , OldColor(FLinearColor::Black) , NewColor(FLinearColor::Black)
813 Пустое тело функции.
```

<a id="sym-735092"></a>

## FRigVMSetNodeColorAction::FRigVMSetNodeColorAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 816 · function

```
FRigVMSetNodeColorAction::FRigVMSetNodeColorAction(URigVMController * InController,URigVMNode * InNode,const FLinearColor & InNewColor)
```

AST · строки 816–822

```
817 Инициализирует — : FRigVMBaseAction(InController) , NodePath(InNode->GetNodePath()) , OldColor(InNode->GetNodeColor()) , NewColor(InNewColor)
821 Пустое тело функции.
```

<a id="sym-735093"></a>

## FRigVMSetNodeColorAction::Merge

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 824 · function

```
bool FRigVMSetNodeColorAction::Merge(const FRigVMBaseAction * Other)
```

AST · строки 824–839

```
826 Если (!FRigVMBaseAction::Merge(Other))
828   Возвращает false
831 Объявляет — const FRigVMSetNodeColorAction* Action = (const FRigVMSetNodeColorAction*)Other;
832 Если (NodePath != Action->NodePath)
834   Возвращает false
837 Записывает в NewColor значение Action->NewColor
838 Возвращает true
```

<a id="sym-735094"></a>

## FRigVMSetNodeColorAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 841 · function

```
bool FRigVMSetNodeColorAction::Undo()
```

AST · строки 841–848

```
843 Если (!FRigVMBaseAction::Undo())
845   Возвращает false
847 Возвращает GetController()->SetNodeColorByName(*NodePath, OldColor, false)
```

<a id="sym-735095"></a>

## FRigVMSetNodeColorAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 850 · function

```
bool FRigVMSetNodeColorAction::Redo()
```

AST · строки 850–861

```
852 Если (!CanUndoRedo())
854   Возвращает false
856 Если (!GetController()->SetNodeColorByName(*NodePath, NewColor, false))
858   Возвращает false
860 Возвращает FRigVMBaseAction::Redo()
```

<a id="sym-735096"></a>

## FRigVMSetNodeCategoryAction::FRigVMSetNodeCategoryAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 863 · function

```
FRigVMSetNodeCategoryAction::FRigVMSetNodeCategoryAction()
```

AST · строки 863–868

```
864 Инициализирует — : FRigVMBaseAction(nullptr) , OldCategory() , NewCategory()
867 Пустое тело функции.
```

<a id="sym-735097"></a>

## FRigVMSetNodeCategoryAction::FRigVMSetNodeCategoryAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 870 · function

```
FRigVMSetNodeCategoryAction::FRigVMSetNodeCategoryAction(URigVMController * InController,URigVMCollapseNode * InNode,const FString & InNewCategory)
```

AST · строки 870–876

```
871 Инициализирует — : FRigVMBaseAction(InController) , NodePath(InNode->GetNodePath()) , OldCategory(InNode->GetNodeCategory()) , NewCategory(InNewCategory)
875 Пустое тело функции.
```

<a id="sym-735098"></a>

## FRigVMSetNodeCategoryAction::Merge

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 878 · function

```
bool FRigVMSetNodeCategoryAction::Merge(const FRigVMBaseAction * Other)
```

AST · строки 878–893

```
880 Если (!FRigVMBaseAction::Merge(Other))
882   Возвращает false
885 Объявляет — const FRigVMSetNodeCategoryAction* Action = (const FRigVMSetNodeCategoryAction*)Other;
886 Если (NodePath != Action->NodePath)
888   Возвращает false
891 Записывает в NewCategory значение Action->NewCategory
892 Возвращает true
```

<a id="sym-735099"></a>

## FRigVMSetNodeCategoryAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 895 · function

```
bool FRigVMSetNodeCategoryAction::Undo()
```

AST · строки 895–902

```
897 Если (!FRigVMBaseAction::Undo())
899   Возвращает false
901 Возвращает GetController()->SetNodeCategoryByName(*NodePath, OldCategory, false)
```

<a id="sym-735100"></a>

## FRigVMSetNodeCategoryAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 904 · function

```
bool FRigVMSetNodeCategoryAction::Redo()
```

AST · строки 904–915

```
906 Если (!CanUndoRedo())
908   Возвращает false
910 Если (!GetController()->SetNodeCategoryByName(*NodePath, NewCategory, false))
912   Возвращает false
914 Возвращает FRigVMBaseAction::Redo()
```

<a id="sym-735101"></a>

## FRigVMSetNodeKeywordsAction::FRigVMSetNodeKeywordsAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 917 · function

```
FRigVMSetNodeKeywordsAction::FRigVMSetNodeKeywordsAction()
```

AST · строки 917–922

```
918 Инициализирует — : FRigVMBaseAction(nullptr) , OldKeywords() , NewKeywords()
921 Пустое тело функции.
```

<a id="sym-735102"></a>

## FRigVMSetNodeKeywordsAction::FRigVMSetNodeKeywordsAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 924 · function

```
FRigVMSetNodeKeywordsAction::FRigVMSetNodeKeywordsAction(URigVMController * InController,URigVMCollapseNode * InNode,const FString & InNewKeywords)
```

AST · строки 924–930

```
925 Инициализирует — : FRigVMBaseAction(InController) , NodePath(InNode->GetNodePath()) , OldKeywords(InNode->GetNodeKeywords()) , NewKeywords(InNewKeywords)
929 Пустое тело функции.
```

<a id="sym-735103"></a>

## FRigVMSetNodeKeywordsAction::Merge

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 932 · function

```
bool FRigVMSetNodeKeywordsAction::Merge(const FRigVMBaseAction * Other)
```

AST · строки 932–947

```
934 Если (!FRigVMBaseAction::Merge(Other))
936   Возвращает false
939 Объявляет — const FRigVMSetNodeKeywordsAction* Action = (const FRigVMSetNodeKeywordsAction*)Other;
940 Если (NodePath != Action->NodePath)
942   Возвращает false
945 Записывает в NewKeywords значение Action->NewKeywords
946 Возвращает true
```

<a id="sym-735104"></a>

## FRigVMSetNodeKeywordsAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 949 · function

```
bool FRigVMSetNodeKeywordsAction::Undo()
```

AST · строки 949–956

```
951 Если (!FRigVMBaseAction::Undo())
953   Возвращает false
955 Возвращает GetController()->SetNodeKeywordsByName(*NodePath, OldKeywords, false)
```

<a id="sym-735105"></a>

## FRigVMSetNodeKeywordsAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 958 · function

```
bool FRigVMSetNodeKeywordsAction::Redo()
```

AST · строки 958–969

```
960 Если (!CanUndoRedo())
962   Возвращает false
964 Если (!GetController()->SetNodeKeywordsByName(*NodePath, NewKeywords, false))
966   Возвращает false
968 Возвращает FRigVMBaseAction::Redo()
```

<a id="sym-735106"></a>

## FRigVMSetNodeDescriptionAction::FRigVMSetNodeDescriptionAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 971 · function

```
FRigVMSetNodeDescriptionAction::FRigVMSetNodeDescriptionAction()
```

AST · строки 971–976

```
972 Инициализирует — : FRigVMBaseAction(nullptr) , OldDescription() , NewDescription()
975 Пустое тело функции.
```

<a id="sym-735107"></a>

## FRigVMSetNodeDescriptionAction::FRigVMSetNodeDescriptionAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 978 · function

```
FRigVMSetNodeDescriptionAction::FRigVMSetNodeDescriptionAction(URigVMController * InController,URigVMCollapseNode * InNode,const FString & InNewDescription)
```

AST · строки 978–984

```
979 Инициализирует — : FRigVMBaseAction(InController) , NodePath(InNode->GetNodePath()) , OldDescription(InNode->GetNodeDescription()) , NewDescription(InNewDescription)
983 Пустое тело функции.
```

<a id="sym-735108"></a>

## FRigVMSetNodeDescriptionAction::Merge

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 986 · function

```
bool FRigVMSetNodeDescriptionAction::Merge(const FRigVMBaseAction * Other)
```

AST · строки 986–1001

```
988 Если (!FRigVMBaseAction::Merge(Other))
990   Возвращает false
993 Объявляет — const FRigVMSetNodeDescriptionAction* Action = (const FRigVMSetNodeDescriptionAction*)Other;
994 Если (NodePath != Action->NodePath)
996   Возвращает false
999 Записывает в NewDescription значение Action->NewDescription
1000 Возвращает true
```

<a id="sym-735109"></a>

## FRigVMSetNodeDescriptionAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1003 · function

```
bool FRigVMSetNodeDescriptionAction::Undo()
```

AST · строки 1003–1010

```
1005 Если (!FRigVMBaseAction::Undo())
1007   Возвращает false
1009 Возвращает GetController()->SetNodeDescriptionByName(*NodePath, OldDescription, false)
```

<a id="sym-735110"></a>

## FRigVMSetNodeDescriptionAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1012 · function

```
bool FRigVMSetNodeDescriptionAction::Redo()
```

AST · строки 1012–1023

```
1014 Если (!CanUndoRedo())
1016   Возвращает false
1018 Если (!GetController()->SetNodeDescriptionByName(*NodePath, NewDescription, false))
1020   Возвращает false
1022 Возвращает FRigVMBaseAction::Redo()
```

<a id="sym-735111"></a>

## FRigVMSetCommentTextAction::FRigVMSetCommentTextAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1025 · function

```
FRigVMSetCommentTextAction::FRigVMSetCommentTextAction()
```

AST · строки 1025–1038

```
1026 Инициализирует — : FRigVMBaseAction(nullptr) , NodePath() , OldText() , NewText() , OldFontSize(18) , NewFontSize(18) , bOldBubbleVisible(false) , bNewBubbleVisible(false) , bOldColorBubble(false) , bNewColorBubble(false)
1036 Пустое тело функции.
```

<a id="sym-735112"></a>

## FRigVMSetCommentTextAction::FRigVMSetCommentTextAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1041 · function

```
FRigVMSetCommentTextAction::FRigVMSetCommentTextAction(URigVMController * InController,URigVMCommentNode * InNode,const FString & InNewText,const int32 & InNewFontSize,const bool & bInNewBubbleVisible,const bool & bInNewColorBubble)
```

AST · строки 1041–1053

```
1042 Инициализирует — : FRigVMBaseAction(InController) , NodePath(InNode->GetNodePath()) , OldText(InNode->GetCommentText()) , NewText(InNewText) , OldFontSize(InNode->GetCommentFontSize()) , NewFontSize(InNewFontSize) , bOldBubbleVisible(InNode->GetCommentBubbleVisible()) , bNewBubbleVisible(bInNewBubbleVisible) , bOldColorBubble(InNode->GetCommentColorBubble()) , bNewColorBubble(bInNewColorBubble)
1052 Пустое тело функции.
```

<a id="sym-735113"></a>

## FRigVMSetCommentTextAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1055 · function

```
bool FRigVMSetCommentTextAction::Undo()
```

AST · строки 1055–1062

```
1057 Если (!FRigVMBaseAction::Undo())
1059   Возвращает false
1061 Возвращает GetController()->SetCommentTextByName(*NodePath, OldText, OldFontSize, bOldBubbleVisible, bOldColorBubble, false)
```

<a id="sym-735114"></a>

## FRigVMSetCommentTextAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1064 · function

```
bool FRigVMSetCommentTextAction::Redo()
```

AST · строки 1064–1075

```
1066 Если (!CanUndoRedo())
1068   Возвращает false
1070 Если (!GetController()->SetCommentTextByName(*NodePath, NewText, NewFontSize, bNewBubbleVisible, bNewColorBubble, false))
1072   Возвращает false
1074 Возвращает FRigVMBaseAction::Redo()
```

<a id="sym-735115"></a>

## FRigVMRenameVariableAction::FRigVMRenameVariableAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1077 · function

```
FRigVMRenameVariableAction::FRigVMRenameVariableAction()
```

AST · строки 1077–1080

```
1078 Инициализирует — : FRigVMBaseAction(nullptr)
1079 Пустое тело функции.
```

<a id="sym-735116"></a>

## FRigVMRenameVariableAction::FRigVMRenameVariableAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1082 · function

```
FRigVMRenameVariableAction::FRigVMRenameVariableAction(URigVMController * InController,const FGuid & InVariableGuid,const FName & InOldVariableName,const FName & InNewVariableName)
```

AST · строки 1082–1088

```
1083 Инициализирует — : FRigVMBaseAction(InController) , VariableGuid(InVariableGuid) , OldVariableName(InOldVariableName.ToString()) , NewVariableName(InNewVariableName.ToString())
1087 Пустое тело функции.
```

<a id="sym-735117"></a>

## FRigVMRenameVariableAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1090 · function

```
bool FRigVMRenameVariableAction::Undo()
```

AST · строки 1090–1097

```
1092 Если (!FRigVMBaseAction::Undo())
1094   Возвращает false
1096 Возвращает GetController()->OnExternalVariableRenamed(VariableGuid, *OldVariableName, false)
```

<a id="sym-735118"></a>

## FRigVMRenameVariableAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1099 · function

```
bool FRigVMRenameVariableAction::Redo()
```

AST · строки 1099–1110

```
1101 Если (!CanUndoRedo())
1103   Возвращает false
1105 Если (!GetController()->OnExternalVariableRenamed(VariableGuid, *NewVariableName, false))
1107   Возвращает false
1109 Возвращает FRigVMBaseAction::Redo()
```

<a id="sym-735119"></a>

## FRigVMSetPinExpansionAction::FRigVMSetPinExpansionAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1112 · function

```
FRigVMSetPinExpansionAction::FRigVMSetPinExpansionAction()
```

AST · строки 1112–1118

```
1113 Инициализирует — : FRigVMBaseAction(nullptr) , PinPath() , OldIsExpanded(false) , NewIsExpanded(false)
1117 Пустое тело функции.
```

<a id="sym-735120"></a>

## FRigVMSetPinExpansionAction::FRigVMSetPinExpansionAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1120 · function

```
FRigVMSetPinExpansionAction::FRigVMSetPinExpansionAction(URigVMController * InController,URigVMPin * InPin,bool bNewIsExpanded)
```

AST · строки 1120–1126

```
1121 Инициализирует — : FRigVMBaseAction(InController) , PinPath(InPin->GetPinPath()) , OldIsExpanded(InPin->IsExpanded()) , NewIsExpanded(bNewIsExpanded)
1125 Пустое тело функции.
```

<a id="sym-735121"></a>

## FRigVMSetPinExpansionAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1128 · function

```
bool FRigVMSetPinExpansionAction::Undo()
```

AST · строки 1128–1135

```
1130 Если (!FRigVMBaseAction::Undo())
1132   Возвращает false
1134 Возвращает GetController()->SetPinExpansion(PinPath, OldIsExpanded, false)
```

<a id="sym-735122"></a>

## FRigVMSetPinExpansionAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1137 · function

```
bool FRigVMSetPinExpansionAction::Redo()
```

AST · строки 1137–1148

```
1139 Если (!CanUndoRedo())
1141   Возвращает false
1143 Если (!GetController()->SetPinExpansion(PinPath, NewIsExpanded, false))
1145   Возвращает false
1147 Возвращает FRigVMBaseAction::Redo()
```

<a id="sym-735123"></a>

## FRigVMSetPinDisplayNameAction::FRigVMSetPinDisplayNameAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1150 · function

```
FRigVMSetPinDisplayNameAction::FRigVMSetPinDisplayNameAction()
```

AST · строки 1150–1156

```
1151 Инициализирует — : FRigVMBaseAction(nullptr) , PinPath() , OldDisplayName() , NewDisplayName()
1155 Пустое тело функции.
```

<a id="sym-735124"></a>

## FRigVMSetPinDisplayNameAction::FRigVMSetPinDisplayNameAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1158 · function

```
FRigVMSetPinDisplayNameAction::FRigVMSetPinDisplayNameAction(URigVMController * InController,URigVMPin * InPin,const FString & InNewDisplayName)
```

AST · строки 1158–1164

```
1159 Инициализирует — : FRigVMBaseAction(InController) , PinPath(InPin->GetPinPath()) , OldDisplayName(InPin->DisplayName.IsNone() ? FString() : InPin->DisplayName.ToString()) , NewDisplayName(InNewDisplayName)
1163 Пустое тело функции.
```

<a id="sym-735125"></a>

## FRigVMSetPinDisplayNameAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1166 · function

```
bool FRigVMSetPinDisplayNameAction::Undo()
```

AST · строки 1166–1173

```
1168 Если (!FRigVMBaseAction::Undo())
1170   Возвращает false
1172 Возвращает GetController()->SetPinDisplayName(PinPath, OldDisplayName, false)
```

<a id="sym-735126"></a>

## FRigVMSetPinDisplayNameAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1175 · function

```
bool FRigVMSetPinDisplayNameAction::Redo()
```

AST · строки 1175–1186

```
1177 Если (!CanUndoRedo())
1179   Возвращает false
1181 Если (!GetController()->SetPinDisplayName(PinPath, NewDisplayName, false))
1183   Возвращает false
1185 Возвращает FRigVMBaseAction::Redo()
```

<a id="sym-735127"></a>

## FRigVMSetPinCategoryAction::FRigVMSetPinCategoryAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1188 · function

```
FRigVMSetPinCategoryAction::FRigVMSetPinCategoryAction()
```

AST · строки 1188–1195

```
1189 Инициализирует — : FRigVMBaseAction(nullptr) , PinPath() , OldCategory() , OldPinIndex(INDEX_NONE) , NewCategory()
1194 Пустое тело функции.
```

<a id="sym-735128"></a>

## FRigVMSetPinCategoryAction::FRigVMSetPinCategoryAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1197 · function

```
FRigVMSetPinCategoryAction::FRigVMSetPinCategoryAction(URigVMController * InController,URigVMPin * InPin,const FString & InNewCategory)
```

AST · строки 1197–1204

```
1198 Инициализирует — : FRigVMBaseAction(InController) , PinPath(InPin->GetPinPath()) , OldCategory(InPin->UserDefinedCategory) , OldPinIndex(InPin->GetIndexInCategory()) , NewCategory(InNewCategory)
1203 Пустое тело функции.
```

<a id="sym-735129"></a>

## FRigVMSetPinCategoryAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1206 · function

```
bool FRigVMSetPinCategoryAction::Undo()
```

AST · строки 1206–1220

```
1208 Если (!FRigVMBaseAction::Undo())
1210   Возвращает false
1212 Если (const URigVMGraph* Graph = GetController()->GetGraph())
1214   Если (URigVMPin* Pin = Graph->FindPin(PinPath))
1216     Возвращает GetController()->SetPinCategory(Pin, OldCategory, OldPinIndex, false)
1219 Возвращает false
```

<a id="sym-735130"></a>

## FRigVMSetPinCategoryAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1222 · function

```
bool FRigVMSetPinCategoryAction::Redo()
```

AST · строки 1222–1233

```
1224 Если (!CanUndoRedo())
1226   Возвращает false
1228 Если (!GetController()->SetPinCategory(PinPath, NewCategory, false))
1230   Возвращает false
1232 Возвращает FRigVMBaseAction::Redo()
```

<a id="sym-735131"></a>

## FRigVMChangeNodePinCategoriesAction::FRigVMChangeNodePinCategoriesAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1235 · function

```
FRigVMChangeNodePinCategoriesAction::FRigVMChangeNodePinCategoriesAction()
```

AST · строки 1235–1241

```
1236 Инициализирует — : FRigVMBaseAction(nullptr) , NodeName() , OldCategories() , NewCategories()
1240 Пустое тело функции.
```

<a id="sym-735132"></a>

## FRigVMChangeNodePinCategoriesAction::FRigVMChangeNodePinCategoriesAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1243 · function

```
FRigVMChangeNodePinCategoriesAction::FRigVMChangeNodePinCategoriesAction(URigVMController * InController,const URigVMNode * InNode)
```

AST · строки 1243–1249

```
1244 Инициализирует — : FRigVMBaseAction(InController) , NodeName(InNode->GetName()) , OldCategories(InNode->GetPinCategories()) , NewCategories()
1248 Пустое тело функции.
```

<a id="sym-735133"></a>

## FRigVMChangeNodePinCategoriesAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1251 · function

```
bool FRigVMChangeNodePinCategoriesAction::Undo()
```

AST · строки 1251–1258

```
1253 Если (!FRigVMBaseAction::Undo())
1255   Возвращает false
1257 Возвращает GetController()->SetPinCategories(*NodeName, OldCategories, false)
```

<a id="sym-735134"></a>

## FRigVMChangeNodePinCategoriesAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1260 · function

```
bool FRigVMChangeNodePinCategoriesAction::Redo()
```

AST · строки 1260–1271

```
1262 Если (!CanUndoRedo())
1264   Возвращает false
1266 Если (!GetController()->SetPinCategories(*NodeName, NewCategories, false))
1268   Возвращает false
1270 Возвращает FRigVMBaseAction::Redo()
```

<a id="sym-735135"></a>

## FRigVMChangeNodePinCategoriesAction::UpdateAfterModification

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1273 · function

```
void FRigVMChangeNodePinCategoriesAction::UpdateAfterModification(const URigVMNode * InNode)
```

AST · строки 1273–1276

```
1275 Записывает в NewCategories значение InNode->GetPinCategories()
```

<a id="sym-735136"></a>

## FRigVMSetPinCategoryExpansionAction::FRigVMSetPinCategoryExpansionAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1278 · function

```
FRigVMSetPinCategoryExpansionAction::FRigVMSetPinCategoryExpansionAction()
```

AST · строки 1278–1284

```
1279 Инициализирует — : FRigVMBaseAction(nullptr) , NodeName() , PinCategory() , bOldExpansionState(false)
1283 Пустое тело функции.
```

<a id="sym-735137"></a>

## FRigVMSetPinCategoryExpansionAction::FRigVMSetPinCategoryExpansionAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1286 · function

```
FRigVMSetPinCategoryExpansionAction::FRigVMSetPinCategoryExpansionAction(URigVMController * InController,const URigVMNode * InNode,const FString & InPinCategory)
```

AST · строки 1286–1292

```
1287 Инициализирует — : FRigVMBaseAction(InController) , NodeName(InNode->GetName()) , PinCategory(InPinCategory) , bOldExpansionState(InNode->IsPinCategoryExpanded(InPinCategory))
1291 Пустое тело функции.
```

<a id="sym-735138"></a>

## FRigVMSetPinCategoryExpansionAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1294 · function

```
bool FRigVMSetPinCategoryExpansionAction::Undo()
```

AST · строки 1294–1301

```
1296 Если (!FRigVMBaseAction::Undo())
1298   Возвращает false
1300 Возвращает GetController()->SetPinCategoryExpansion(*NodeName, PinCategory, bOldExpansionState, false)
```

<a id="sym-735139"></a>

## FRigVMSetPinCategoryExpansionAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1303 · function

```
bool FRigVMSetPinCategoryExpansionAction::Redo()
```

AST · строки 1303–1314

```
1305 Если (!CanUndoRedo())
1307   Возвращает false
1309 Если (!GetController()->SetPinCategoryExpansion(*NodeName, PinCategory, !bOldExpansionState, false))
1311   Возвращает false
1313 Возвращает FRigVMBaseAction::Redo()
```

<a id="sym-735140"></a>

## FRigVMSetPinIndexInCategoryAction::FRigVMSetPinIndexInCategoryAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1316 · function

```
FRigVMSetPinIndexInCategoryAction::FRigVMSetPinIndexInCategoryAction()
```

AST · строки 1316–1322

```
1317 Инициализирует — : FRigVMBaseAction(nullptr) , PinPath() , OldIndexInCategory(INDEX_NONE) , NewIndexInCategory(INDEX_NONE)
1321 Пустое тело функции.
```

<a id="sym-735141"></a>

## FRigVMSetPinIndexInCategoryAction::FRigVMSetPinIndexInCategoryAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1324 · function

```
FRigVMSetPinIndexInCategoryAction::FRigVMSetPinIndexInCategoryAction(URigVMController * InController,URigVMPin * InPin,int32 InNewIndexInCategory)
```

AST · строки 1324–1330

```
1325 Инициализирует — : FRigVMBaseAction(InController) , PinPath(InPin->GetPinPath()) , OldIndexInCategory(InPin->GetIndexInCategory()) , NewIndexInCategory(InNewIndexInCategory)
1329 Пустое тело функции.
```

<a id="sym-735142"></a>

## FRigVMSetPinIndexInCategoryAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1332 · function

```
bool FRigVMSetPinIndexInCategoryAction::Undo()
```

AST · строки 1332–1339

```
1334 Если (!FRigVMBaseAction::Undo())
1336   Возвращает false
1338 Возвращает GetController()->SetPinIndexInCategory(PinPath, OldIndexInCategory, false)
```

<a id="sym-735143"></a>

## FRigVMSetPinIndexInCategoryAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1341 · function

```
bool FRigVMSetPinIndexInCategoryAction::Redo()
```

AST · строки 1341–1352

```
1343 Если (!CanUndoRedo())
1345   Возвращает false
1347 Если (!GetController()->SetPinIndexInCategory(PinPath, NewIndexInCategory, false))
1349   Возвращает false
1351 Возвращает FRigVMBaseAction::Redo()
```

<a id="sym-735144"></a>

## FRigVMSetPinWatchAction::FRigVMSetPinWatchAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1354 · function

```
FRigVMSetPinWatchAction::FRigVMSetPinWatchAction()
```

AST · строки 1354–1359

```
1355 Инициализирует — : FRigVMBaseAction(nullptr) , OldIsWatched(false) , NewIsWatched(false)
1358 Пустое тело функции.
```

<a id="sym-735145"></a>

## FRigVMSetPinWatchAction::FRigVMSetPinWatchAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1361 · function

```
FRigVMSetPinWatchAction::FRigVMSetPinWatchAction(URigVMController * InController,URigVMPin * InPin,bool bNewIsWatched)
```

AST · строки 1361–1367

```
1362 Инициализирует — : FRigVMBaseAction(InController) , PinPath(InPin->GetPinPath()) , OldIsWatched(InPin->RequiresWatch()) , NewIsWatched(bNewIsWatched)
1366 Пустое тело функции.
```

<a id="sym-735146"></a>

## FRigVMSetPinWatchAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1369 · function

```
bool FRigVMSetPinWatchAction::Undo()
```

AST · строки 1369–1376

```
1371 Если (!FRigVMBaseAction::Undo())
1373   Возвращает false
1375 Возвращает GetController()->SetPinIsWatched(PinPath, OldIsWatched, false)
```

<a id="sym-735147"></a>

## FRigVMSetPinWatchAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1378 · function

```
bool FRigVMSetPinWatchAction::Redo()
```

AST · строки 1378–1389

```
1380 Если (!CanUndoRedo())
1382   Возвращает false
1384 Если (!GetController()->SetPinIsWatched(PinPath, NewIsWatched, false))
1386   Возвращает false
1388 Возвращает FRigVMBaseAction::Redo()
```

<a id="sym-735148"></a>

## FRigVMSetPinDefaultValueAction::FRigVMSetPinDefaultValueAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1391 · function

```
FRigVMSetPinDefaultValueAction::FRigVMSetPinDefaultValueAction()
```

AST · строки 1391–1396

```
1392 Инициализирует — : FRigVMBaseAction(nullptr) , OldDefaultValueType(ERigVMPinDefaultValueType::AutoDetect) , NewDefaultValueType(ERigVMPinDefaultValueType::AutoDetect)
1395 Пустое тело функции.
```

<a id="sym-735149"></a>

## FRigVMSetPinDefaultValueAction::FRigVMSetPinDefaultValueAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1398 · function

```
FRigVMSetPinDefaultValueAction::FRigVMSetPinDefaultValueAction(URigVMController * InController,URigVMPin * InPin,const FString & InNewDefaultValue)
```

AST · строки 1398–1417

```
1399 Инициализирует — : FRigVMBaseAction(InController) , PinPath(InPin->GetPinPath()) , OldDefaultValue(InPin->GetDefaultValueStoredByUserInterface()) , NewDefaultValue(InNewDefaultValue) , OldDefaultValueType(InPin->GetDefaultValueType()) , NewDefaultValueType(InController->GetDefaultValueType(InPin, InNewDefaultValue))
1413 Если (!NewDefaultValue.IsEmpty())
1415   Вызывает check(InPin->IsValidDefaultValue(NewDefaultValue))
```

<a id="sym-735150"></a>

## FRigVMSetPinDefaultValueAction::Merge

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1419 · function

```
bool FRigVMSetPinDefaultValueAction::Merge(const FRigVMBaseAction * Other)
```

AST · строки 1419–1435

```
1421 Если (!FRigVMBaseAction::Merge(Other))
1423   Возвращает false
1426 Объявляет — const FRigVMSetPinDefaultValueAction* Action = (const FRigVMSetPinDefaultValueAction*)Other;
1427 Если (PinPath != Action->PinPath)
1429   Возвращает false
1432 Записывает в NewDefaultValue значение Action->NewDefaultValue
1433 Записывает в NewDefaultValueType значение Action->NewDefaultValueType
1434 Возвращает true
```

<a id="sym-735151"></a>

## FRigVMSetPinDefaultValueAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1437 · function

```
bool FRigVMSetPinDefaultValueAction::Undo()
```

AST · строки 1437–1458

```
1439 Если (!FRigVMBaseAction::Undo())
1441   Возвращает false
1443 Если (OldDefaultValue.IsEmpty())
1446   Если (const URigVMPin* Pin = GetController()->GetGraph()->FindPin(PinPath))
1448     Если ((Pin->GetCPPType() != RigVMTypeUtils::FStringType) && !Pin->IsWildCard())
1451       Возвращает true
1456 Объявляет — FRigVMDefaultValueTypeGuard _(GetController(), OldDefaultValueType, true);
1457 Возвращает GetController()->SetPinDefaultValue(PinPath, OldDefaultValue, true, false)
```

<a id="sym-735152"></a>

## FRigVMSetPinDefaultValueAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1460 · function

```
bool FRigVMSetPinDefaultValueAction::Redo()
```

AST · строки 1460–1491

```
1462 Если (!CanUndoRedo())
1464   Возвращает false
1466 Объявляет — bool bIsValidDefaultValue = !NewDefaultValue.IsEmpty();
1467 Если (!bIsValidDefaultValue)
1470   Если (const URigVMPin* Pin = GetController()->GetGraph()->FindPin(PinPath))
1472     Если (Pin->GetCPPType() == RigVMTypeUtils::FStringType)
1474       Записывает в bIsValidDefaultValue значение true
1476     Иначе
1476       Если (Pin->IsWildCard())
1478         Записывает в bIsValidDefaultValue значение true
1482 Если (bIsValidDefaultValue)
1484   Объявляет — FRigVMDefaultValueTypeGuard _(GetController(), NewDefaultValueType, true);
1485   Если (!GetController()->SetPinDefaultValue(PinPath, NewDefaultValue, true, false))
1487     Возвращает false
1490 Возвращает FRigVMBaseAction::Redo()
```

<a id="sym-735153"></a>

## FRigVMInsertArrayPinAction::FRigVMInsertArrayPinAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1493 · function

```
FRigVMInsertArrayPinAction::FRigVMInsertArrayPinAction()
```

AST · строки 1493–1498

```
1494 Инициализирует — : FRigVMBaseAction(nullptr) , Index(0) , NewDefaultValueType(ERigVMPinDefaultValueType::AutoDetect)
1497 Пустое тело функции.
```

<a id="sym-735154"></a>

## FRigVMInsertArrayPinAction::FRigVMInsertArrayPinAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1500 · function

```
FRigVMInsertArrayPinAction::FRigVMInsertArrayPinAction(URigVMController * InController,URigVMPin * InArrayPin,int32 InIndex,const FString & InNewDefaultValue,const ERigVMPinDefaultValueType & InNewDefaultValueType)
```

AST · строки 1500–1507

```
1501 Инициализирует — : FRigVMBaseAction(InController) , ArrayPinPath(InArrayPin->GetPinPath()) , Index(InIndex) , NewDefaultValue(InNewDefaultValue) , NewDefaultValueType(InNewDefaultValueType)
1506 Пустое тело функции.
```

<a id="sym-735155"></a>

## FRigVMInsertArrayPinAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1509 · function

```
bool FRigVMInsertArrayPinAction::Undo()
```

AST · строки 1509–1516

```
1511 Если (!FRigVMBaseAction::Undo())
1513   Возвращает false
1515 Возвращает GetController()->RemoveArrayPin(FString::Printf(TEXT("%s.%d"), *ArrayPinPath, Index), false)
```

<a id="sym-735156"></a>

## FRigVMInsertArrayPinAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1518 · function

```
bool FRigVMInsertArrayPinAction::Redo()
```

AST · строки 1518–1531

```
1520 Если (!CanUndoRedo())
1522   Возвращает false
1525 Объявляет — FRigVMDefaultValueTypeGuard _(GetController(), NewDefaultValueType, true);
1526 Если (GetController()->InsertArrayPin(ArrayPinPath, Index, NewDefaultValue, false).IsEmpty())
1528   Возвращает false
1530 Возвращает FRigVMBaseAction::Redo()
```

<a id="sym-735157"></a>

## FRigVMRemoveArrayPinAction::FRigVMRemoveArrayPinAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1533 · function

```
FRigVMRemoveArrayPinAction::FRigVMRemoveArrayPinAction()
```

AST · строки 1533–1538

```
1534 Инициализирует — : FRigVMBaseAction(nullptr) , Index(0) , DefaultValueType(ERigVMPinDefaultValueType::AutoDetect)
1537 Пустое тело функции.
```

<a id="sym-735158"></a>

## FRigVMRemoveArrayPinAction::FRigVMRemoveArrayPinAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1540 · function

```
FRigVMRemoveArrayPinAction::FRigVMRemoveArrayPinAction(URigVMController * InController,URigVMPin * InArrayElementPin)
```

AST · строки 1540–1547

```
1541 Инициализирует — : FRigVMBaseAction(InController) , ArrayPinPath(InArrayElementPin->GetParentPin()->GetPinPath()) , Index(InArrayElementPin->GetPinIndex()) , DefaultValue(InArrayElementPin->GetDefaultValue()) , DefaultValueType(InArrayElementPin->GetDefaultValueType())
1546 Пустое тело функции.
```

<a id="sym-735159"></a>

## FRigVMRemoveArrayPinAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1549 · function

```
bool FRigVMRemoveArrayPinAction::Undo()
```

AST · строки 1549–1563

```
1551 Если (!CanUndoRedo())
1553   Возвращает false
1556 Объявляет — FRigVMDefaultValueTypeGuard _(GetController(), DefaultValueType, true);
1557 Если (GetController()->InsertArrayPin(*ArrayPinPath, Index, DefaultValue, false).IsEmpty())
1559   Возвращает false
1562 Возвращает FRigVMBaseAction::Undo()
```

<a id="sym-735160"></a>

## FRigVMRemoveArrayPinAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1565 · function

```
bool FRigVMRemoveArrayPinAction::Redo()
```

AST · строки 1565–1573

```
1567 Если (!FRigVMBaseAction::Redo())
1569   Возвращает false
1572 Возвращает GetController()->RemoveArrayPin(FString::Printf(TEXT("%s.%d"), *ArrayPinPath, Index), false)
```

<a id="sym-735161"></a>

## FRigVMAddLinkAction::FRigVMAddLinkAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1575 · function

```
FRigVMAddLinkAction::FRigVMAddLinkAction()
```

AST · строки 1575–1578

```
1576 Инициализирует — : FRigVMBaseAction(nullptr)
1577 Пустое тело функции.
```

<a id="sym-735162"></a>

## FRigVMAddLinkAction::FRigVMAddLinkAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1580 · function

```
FRigVMAddLinkAction::FRigVMAddLinkAction(URigVMController * InController,URigVMPin * InOutputPin,URigVMPin * InInputPin)
```

AST · строки 1580–1585

```
1581 Инициализирует — : FRigVMBaseAction(InController) , OutputPinPath(InOutputPin->GetPinPath()) , InputPinPath(InInputPin->GetPinPath())
1584 Пустое тело функции.
```

<a id="sym-735163"></a>

## FRigVMAddLinkAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1587 · function

```
bool FRigVMAddLinkAction::Undo()
```

AST · строки 1587–1594

```
1589 Если (!FRigVMBaseAction::Undo())
1591   Возвращает false
1593 Возвращает GetController()->BreakLink(OutputPinPath, InputPinPath, false)
```

<a id="sym-735164"></a>

## FRigVMAddLinkAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1596 · function

```
bool FRigVMAddLinkAction::Redo()
```

AST · строки 1596–1607

```
1598 Если (!CanUndoRedo())
1600   Возвращает false
1602 Если (!GetController()->AddLink(OutputPinPath, InputPinPath, false))
1604   Возвращает false
1606 Возвращает FRigVMBaseAction::Redo()
```

<a id="sym-735165"></a>

## FRigVMBreakLinkAction::FRigVMBreakLinkAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1609 · function

```
FRigVMBreakLinkAction::FRigVMBreakLinkAction()
```

AST · строки 1609–1612

```
1610 Инициализирует — : FRigVMBaseAction(nullptr)
1611 Пустое тело функции.
```

<a id="sym-735166"></a>

## FRigVMBreakLinkAction::FRigVMBreakLinkAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1614 · function

```
FRigVMBreakLinkAction::FRigVMBreakLinkAction(URigVMController * InController,URigVMPin * InOutputPin,URigVMPin * InInputPin)
```

AST · строки 1614–1620

```
1615 Инициализирует — : FRigVMBaseAction(InController) , OutputPinPath(InOutputPin->GetPinPath()) , InputPinPath(InInputPin->GetPinPath())
1619 Записывает в GraphPath значение TSoftObjectPtr<URigVMGraph>(Cast<URigVMGraph>(InOutputPin->GetGraph())).GetUniqueID()
```

<a id="sym-735167"></a>

## FRigVMBreakLinkAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1622 · function

```
bool FRigVMBreakLinkAction::Undo()
```

AST · строки 1622–1629

```
1624 Если (!FRigVMBaseAction::Undo())
1626   Возвращает false
1628 Возвращает GetController()->AddLink(OutputPinPath, InputPinPath, false)
```

<a id="sym-735168"></a>

## FRigVMBreakLinkAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1631 · function

```
bool FRigVMBreakLinkAction::Redo()
```

AST · строки 1631–1642

```
1633 Если (!CanUndoRedo())
1635   Возвращает false
1637 Если (!GetController()->BreakLink(OutputPinPath, InputPinPath, false))
1639   Возвращает false
1641 Возвращает FRigVMBaseAction::Redo()
```

<a id="sym-735169"></a>

## FRigVMChangePinTypeAction::FRigVMChangePinTypeAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1644 · function

```
FRigVMChangePinTypeAction::FRigVMChangePinTypeAction()
```

AST · строки 1644–1652

```
1645 Инициализирует — : FRigVMBaseAction(nullptr) , PinPath() , OldTypeIndex(INDEX_NONE) , NewTypeIndex(INDEX_NONE) , bSetupOrphanPins(true) , bBreakLinks(true) , bRemoveSubPins(true)
1652 Пустое тело функции.
```

<a id="sym-735170"></a>

## FRigVMChangePinTypeAction::FRigVMChangePinTypeAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1654 · function

```
FRigVMChangePinTypeAction::FRigVMChangePinTypeAction(URigVMController * InController,URigVMPin * InPin,int32 InTypeIndex,bool InSetupOrphanPins,bool InBreakLinks,bool InRemoveSubPins)
```

AST · строки 1654–1663

```
1655 Инициализирует — : FRigVMBaseAction(InController) , PinPath(InPin->GetPinPath()) , OldTypeIndex(InPin->GetTypeIndex()) , NewTypeIndex(InTypeIndex) , bSetupOrphanPins(InSetupOrphanPins) , bBreakLinks(InBreakLinks) , bRemoveSubPins(InRemoveSubPins)
1662 Пустое тело функции.
```

<a id="sym-735171"></a>

## FRigVMChangePinTypeAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1665 · function

```
bool FRigVMChangePinTypeAction::Undo()
```

AST · строки 1665–1708

```
1667 Если (!FRigVMBaseAction::Undo())
1669   Возвращает false
1672 Объявляет — URigVMController* Controller = GetController();
1673 Если (Controller == nullptr)
1675   Возвращает false
1678 Объявляет — const URigVMGraph* Graph = Controller->GetGraph();
1679 Если (Graph == nullptr)
1681   Возвращает false
1684 Объявляет — URigVMPin* Pin = Graph->FindPin(PinPath);
1685 Если (Pin == nullptr)
1687   Возвращает false
1690 Если (!Controller->ChangePinType(Pin, OldTypeIndex, false, bSetupOrphanPins, bBreakLinks, bRemoveSubPins))
1692   Возвращает false
1700 Если (URigVMCollapseNode* CollapseNode = Cast<URigVMCollapseNode>(Pin->GetNode()))
1702   Если (CollapseNode->IsGraphFunctionDefinition())
1704     Вызывает Controller->PropagateExposedPinTypeChangeToReferencesAndInterface(CollapseNode, bSetupOrphanPins)
1707 Возвращает true
```

<a id="sym-735172"></a>

## FRigVMChangePinTypeAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1710 · function

```
bool FRigVMChangePinTypeAction::Redo()
```

AST · строки 1710–1750

```
1712 Если (!CanUndoRedo())
1714   Возвращает false
1717 Объявляет — URigVMController* Controller = GetController();
1718 Если (Controller == nullptr)
1720   Возвращает false
1723 Объявляет — const URigVMGraph* Graph = Controller->GetGraph();
1724 Если (Graph == nullptr)
1726   Возвращает false
1729 Объявляет — URigVMPin* Pin = Graph->FindPin(PinPath);
1730 Если (Pin == nullptr)
1732   Возвращает false
1735 Если (!Controller->ChangePinType(Pin, NewTypeIndex, false, bSetupOrphanPins, bBreakLinks, bRemoveSubPins))
1737   Возвращает false
1741 Если (URigVMCollapseNode* CollapseNode = Cast<URigVMCollapseNode>(Pin->GetNode()))
1743   Если (CollapseNode->IsGraphFunctionDefinition())
1745     Вызывает Controller->PropagateExposedPinTypeChangeToReferencesAndInterface(CollapseNode, bSetupOrphanPins)
1749 Возвращает FRigVMBaseAction::Redo()
```

<a id="sym-735173"></a>

## FRigVMCollapseNodesAction::FRigVMCollapseNodesAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1752 · function

```
FRigVMCollapseNodesAction::FRigVMCollapseNodesAction()
```

AST · строки 1752–1757

```
1753 Инициализирует — : FRigVMBaseAction(nullptr) , LibraryNodePath() , bIsAggregate(false)
1756 Пустое тело функции.
```

<a id="sym-735174"></a>

## FRigVMCollapseNodesAction::FRigVMCollapseNodesAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1759 · function

```
FRigVMCollapseNodesAction::FRigVMCollapseNodesAction(URigVMController * InController,const TArray<URigVMNode * > & InNodes,const FString & InNodePath,const bool bIsAggregate)
```

AST · строки 1759–1772

```
1760 Инициализирует — : FRigVMBaseAction(InController) , LibraryNodePath(InNodePath) , bIsAggregate(bIsAggregate)
1764 Объявляет — TArray<FName> NodesToExport;
1765 Перебор — for (const URigVMNode* InNode : InNodes)
1767   Вызывает CollapsedNodesPaths.Add(InNode->GetName())
1768   Вызывает NodesToExport.Add(InNode->GetFName())
1771 Записывает в CollapsedNodesContent значение InController->ExportNodesToText(NodesToExport, true)
```

<a id="sym-735175"></a>

## FRigVMCollapseNodesAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1774 · function

```
bool FRigVMCollapseNodesAction::Undo()
```

AST · строки 1774–1796

```
1776 Если (!FRigVMBaseAction::Undo())
1778   Возвращает false
1783 Если (!GetController()->RemoveNodeByName(*LibraryNodePath, false, false))
1785   Возвращает false
1789 Объявляет — const TArray<FName> RecoveredNodes = GetController()->ImportNodesFromText(CollapsedNodesContent, false, false);
1790 Если (RecoveredNodes.Num() != CollapsedNodesPaths.Num())
1792   Возвращает false
1795 Возвращает true
```

<a id="sym-735176"></a>

## FRigVMCollapseNodesAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1798 · function

```
bool FRigVMCollapseNodesAction::Redo()
```

AST · строки 1798–1818

```
1800 Если (!CanUndoRedo())
1802   Возвращает false
1804 Ветка препроцессора — #if WITH_EDITOR
1805   Объявляет — TArray<FName> NodeNames;
1806   Перебор — for (const FString& NodePath : CollapsedNodesPaths)
1808     Вызывает NodeNames.Add(*NodePath)
1811   Объявляет — URigVMLibraryNode* LibraryNode = GetController()->CollapseNodes(NodeNames, LibraryNodePath, false, false, bIsAggregate);
1812   Если (LibraryNode)
1814     Возвращает FRigVMBaseAction::Redo()
1817 Возвращает false
```

<a id="sym-735177"></a>

## FRigVMExpandNodeAction::FRigVMExpandNodeAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1820 · function

```
FRigVMExpandNodeAction::FRigVMExpandNodeAction()
```

AST · строки 1820–1824

```
1821 Инициализирует — : FRigVMBaseAction(nullptr) , LibraryNodePath()
1823 Пустое тело функции.
```

<a id="sym-735178"></a>

## FRigVMExpandNodeAction::FRigVMExpandNodeAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1826 · function

```
FRigVMExpandNodeAction::FRigVMExpandNodeAction(URigVMController * InController,URigVMLibraryNode * InLibraryNode)
```

AST · строки 1826–1833

```
1827 Инициализирует — : FRigVMBaseAction(InController) , LibraryNodePath(InLibraryNode->GetName())
1830 Объявляет — TArray<FName> NodesToExport;
1831 Вызывает NodesToExport.Add(InLibraryNode->GetFName())
1832 Записывает в LibraryNodeContent значение InController->ExportNodesToText(NodesToExport, true)
```

<a id="sym-735179"></a>

## FRigVMExpandNodeAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1835 · function

```
bool FRigVMExpandNodeAction::Undo()
```

AST · строки 1835–1860

```
1837 Если (!FRigVMBaseAction::Undo())
1839   Возвращает false
1843 Объявляет — TArray<FName> NodeNames;
1844 Вызывает Algo::Transform(ExpandedNodePaths, NodeNames, [](const FString& NodePath) { return FName(*NodePath); })
1848 Если (!GetController()->RemoveNodesByName(NodeNames, false, false))
1850   Возвращает false
1853 Объявляет — const TArray<FName> RecoveredNodes = GetController()->ImportNodesFromText(LibraryNodeContent, false, false);
1854 Если (RecoveredNodes.Num() != 1)
1856   Возвращает false
1859 Возвращает true
```

<a id="sym-735180"></a>

## FRigVMExpandNodeAction::Undo::__anon8ec89eb10202

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1845 · function

```
FRigVMExpandNodeAction::Undo::__anon8ec89eb10202(const FString& NodePath)
```

Лямбда AST · строки 1845–1847

```
1844 Захват лямбды — []
1846 Возвращает FName(*NodePath)
```

<a id="sym-735181"></a>

## FRigVMExpandNodeAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1862 · function

```
bool FRigVMExpandNodeAction::Redo()
```

AST · строки 1862–1876

```
1864 Если (!CanUndoRedo())
1866   Возвращает false
1868 Ветка препроцессора — #if WITH_EDITOR
1869   Объявляет — const TArray<URigVMNode*> ExpandedNodes = GetController()->ExpandLibraryNode(*LibraryNodePath, false);
1870   Если (ExpandedNodes.Num() == ExpandedNodePaths.Num())
1872     Возвращает FRigVMBaseAction::Redo()
1875 Возвращает false
```

<a id="sym-735182"></a>

## FRigVMRenameNodeAction::FRigVMRenameNodeAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1878 · function

```
FRigVMRenameNodeAction::FRigVMRenameNodeAction()
```

AST · строки 1878–1881

```
1879 Инициализирует — : FRigVMBaseAction(nullptr)
1880 Пустое тело функции.
```

<a id="sym-735183"></a>

## FRigVMRenameNodeAction::FRigVMRenameNodeAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1883 · function

```
FRigVMRenameNodeAction::FRigVMRenameNodeAction(URigVMController * InController,const FName & InOldNodeName,const FName & InNewNodeName)
```

AST · строки 1883–1888

```
1884 Инициализирует — : FRigVMBaseAction(InController) , OldNodeName(InOldNodeName.ToString()) , NewNodeName(InNewNodeName.ToString())
1887 Пустое тело функции.
```

<a id="sym-735184"></a>

## FRigVMRenameNodeAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1890 · function

```
bool FRigVMRenameNodeAction::Undo()
```

AST · строки 1890–1901

```
1892 Если (!FRigVMBaseAction::Undo())
1894   Возвращает false
1896 Если (URigVMNode* Node = GetController()->GetGraph()->FindNode(NewNodeName))
1898   Возвращает GetController()->RenameNode(Node, *OldNodeName, false)
1900 Возвращает false
```

<a id="sym-735185"></a>

## FRigVMRenameNodeAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1903 · function

```
bool FRigVMRenameNodeAction::Redo()
```

AST · строки 1903–1914

```
1905 Если (!CanUndoRedo())
1907   Возвращает false
1909 Если (URigVMNode* Node = GetController()->GetGraph()->FindNode(OldNodeName))
1911   Возвращает GetController()->RenameNode(Node, *NewNodeName, false)
1913 Возвращает false
```

<a id="sym-735186"></a>

## FRigVMAddExposedPinAction::FRigVMAddExposedPinAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1916 · function

```
FRigVMAddExposedPinAction::FRigVMAddExposedPinAction()
```

AST · строки 1916–1920

```
1917 Инициализирует — : FRigVMBaseAction(nullptr) , Direction(ERigVMPinDirection::Input)
1919 Пустое тело функции.
```

<a id="sym-735187"></a>

## FRigVMAddExposedPinAction::FRigVMAddExposedPinAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1922 · function

```
FRigVMAddExposedPinAction::FRigVMAddExposedPinAction(URigVMController * InController,URigVMPin * InPin)
```

AST · строки 1922–1934

```
1923 Инициализирует — : FRigVMBaseAction(InController) , PinName(InPin->GetName()) , Direction(InPin->GetDirection()) , CPPType(InPin->GetCPPType()) , CPPTypeObjectPath() , DefaultValue(InPin->GetDefaultValue())
1930 Если (UObject* CPPTypeObject = InPin->GetCPPTypeObject())
1932   Записывает в CPPTypeObjectPath значение CPPTypeObject->GetPathName()
```

<a id="sym-735188"></a>

## FRigVMAddExposedPinAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1936 · function

```
bool FRigVMAddExposedPinAction::Undo()
```

AST · строки 1936–1943

```
1938 Если (!FRigVMBaseAction::Undo())
1940   Возвращает false
1942 Возвращает GetController()->RemoveExposedPin(*PinName, false)
```

<a id="sym-735189"></a>

## FRigVMAddExposedPinAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1945 · function

```
bool FRigVMAddExposedPinAction::Redo()
```

AST · строки 1945–1956

```
1947 Если (!CanUndoRedo())
1949   Возвращает false
1951 Если (!GetController()->AddExposedPin(*PinName, Direction, CPPType, *CPPTypeObjectPath, DefaultValue, false).IsNone())
1953   Возвращает FRigVMBaseAction::Redo()
1955 Возвращает false
```

<a id="sym-735190"></a>

## FRigVMRemoveExposedPinAction::FRigVMRemoveExposedPinAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1958 · function

```
FRigVMRemoveExposedPinAction::FRigVMRemoveExposedPinAction()
```

AST · строки 1958–1963

```
1959 Инициализирует — : FRigVMBaseAction(nullptr) , Direction(ERigVMPinDirection::Input) , PinIndex(INDEX_NONE)
1962 Пустое тело функции.
```

<a id="sym-735191"></a>

## FRigVMRemoveExposedPinAction::FRigVMRemoveExposedPinAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1965 · function

```
FRigVMRemoveExposedPinAction::FRigVMRemoveExposedPinAction(URigVMController * InController,URigVMPin * InPin)
```

AST · строки 1965–1978

```
1966 Инициализирует — : FRigVMBaseAction(InController) , PinName(InPin->GetName()) , Direction(InPin->GetDirection()) , CPPType(InPin->GetCPPType()) , CPPTypeObjectPath() , DefaultValue(InPin->GetDefaultValue()) , PinIndex(InPin->GetPinIndex())
1974 Если (UObject* CPPTypeObject = InPin->GetCPPTypeObject())
1976   Записывает в CPPTypeObjectPath значение CPPTypeObject->GetPathName()
```

<a id="sym-735192"></a>

## FRigVMRemoveExposedPinAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1980 · function

```
bool FRigVMRemoveExposedPinAction::Undo()
```

AST · строки 1980–1994

```
1982 Если (!CanUndoRedo())
1984   Возвращает false
1986 Если (!GetController()->AddExposedPin(*PinName, Direction, CPPType, *CPPTypeObjectPath, DefaultValue, false).IsNone())
1988   Если (GetController()->SetExposedPinIndex(*PinName, PinIndex, false))
1990     Возвращает FRigVMBaseAction::Undo()
1993 Возвращает false
```

<a id="sym-735193"></a>

## FRigVMRemoveExposedPinAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 1996 · function

```
bool FRigVMRemoveExposedPinAction::Redo()
```

AST · строки 1996–2007

```
1998 Если (!CanUndoRedo())
2000   Возвращает false
2002 Если (FRigVMBaseAction::Redo())
2004   Возвращает GetController()->RemoveExposedPin(*PinName, false)
2006 Возвращает false
```

<a id="sym-735194"></a>

## FRigVMRenameExposedPinAction::FRigVMRenameExposedPinAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2009 · function

```
FRigVMRenameExposedPinAction::FRigVMRenameExposedPinAction()
```

AST · строки 2009–2012

```
2010 Инициализирует — : FRigVMBaseAction(nullptr)
2011 Пустое тело функции.
```

<a id="sym-735195"></a>

## FRigVMRenameExposedPinAction::FRigVMRenameExposedPinAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2014 · function

```
FRigVMRenameExposedPinAction::FRigVMRenameExposedPinAction(URigVMController * InController,const FName & InOldPinName,const FName & InNewPinName)
```

AST · строки 2014–2019

```
2015 Инициализирует — : FRigVMBaseAction(InController) , OldPinName(InOldPinName.ToString()) , NewPinName(InNewPinName.ToString())
2018 Пустое тело функции.
```

<a id="sym-735196"></a>

## FRigVMRenameExposedPinAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2021 · function

```
bool FRigVMRenameExposedPinAction::Undo()
```

AST · строки 2021–2028

```
2023 Если (!FRigVMBaseAction::Undo())
2025   Возвращает false
2027 Возвращает GetController()->RenameExposedPin(*NewPinName, *OldPinName, false)
```

<a id="sym-735197"></a>

## FRigVMRenameExposedPinAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2030 · function

```
bool FRigVMRenameExposedPinAction::Redo()
```

AST · строки 2030–2041

```
2032 Если (!CanUndoRedo())
2034   Возвращает false
2036 Если (!GetController()->RenameExposedPin(*OldPinName, *NewPinName, false))
2038   Возвращает false
2040 Возвращает FRigVMBaseAction::Redo()
```

<a id="sym-735198"></a>

## FRigVMSetPinIndexAction::FRigVMSetPinIndexAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2043 · function

```
FRigVMSetPinIndexAction::FRigVMSetPinIndexAction()
```

AST · строки 2043–2049

```
2044 Инициализирует — : FRigVMBaseAction(nullptr) , PinPath() , OldIndex(INDEX_NONE) , NewIndex(INDEX_NONE)
2048 Пустое тело функции.
```

<a id="sym-735199"></a>

## FRigVMSetPinIndexAction::FRigVMSetPinIndexAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2051 · function

```
FRigVMSetPinIndexAction::FRigVMSetPinIndexAction(URigVMController * InController,URigVMPin * InPin,int32 InNewIndex)
```

AST · строки 2051–2057

```
2052 Инициализирует — : FRigVMBaseAction(InController) , PinPath(InPin->GetName()) , OldIndex(InPin->GetPinIndex()) , NewIndex(InNewIndex)
2056 Пустое тело функции.
```

<a id="sym-735200"></a>

## FRigVMSetPinIndexAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2059 · function

```
bool FRigVMSetPinIndexAction::Undo()
```

AST · строки 2059–2066

```
2061 Если (!FRigVMBaseAction::Undo())
2063   Возвращает false
2065 Возвращает GetController()->SetExposedPinIndex(*PinPath, OldIndex, false)
```

<a id="sym-735201"></a>

## FRigVMSetPinIndexAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2068 · function

```
bool FRigVMSetPinIndexAction::Redo()
```

AST · строки 2068–2079

```
2070 Если (!CanUndoRedo())
2072   Возвращает false
2074 Если (!GetController()->SetExposedPinIndex(*PinPath, NewIndex, false))
2076   Возвращает false
2078 Возвращает FRigVMBaseAction::Redo()
```

<a id="sym-735202"></a>

## FRigVMMarkExposedPinAsInputVariableAction::FRigVMMarkExposedPinAsInputVariableAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2081 · function

```
FRigVMMarkExposedPinAsInputVariableAction::FRigVMMarkExposedPinAsInputVariableAction()
```

AST · строки 2081–2087

```
2082 Инициализирует — : FRigVMBaseAction(nullptr) , PinPath() , OldState(false) , NewState(false)
2086 Пустое тело функции.
```

<a id="sym-735203"></a>

## FRigVMMarkExposedPinAsInputVariableAction::FRigVMMarkExposedPinAsInputVariableAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2089 · function

```
FRigVMMarkExposedPinAsInputVariableAction::FRigVMMarkExposedPinAsInputVariableAction(URigVMController * InController,URigVMPin * InPin,bool bNewDefinedAsExternalVariableState)
```

AST · строки 2089–2095

```
2090 Инициализирует — : FRigVMBaseAction(InController) , PinPath(InPin->GetName()) , OldState(InPin->IsDefinedAsInputVariable()) , NewState(bNewDefinedAsExternalVariableState)
2094 Пустое тело функции.
```

<a id="sym-735204"></a>

## FRigVMMarkExposedPinAsInputVariableAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2097 · function

```
bool FRigVMMarkExposedPinAsInputVariableAction::Undo()
```

AST · строки 2097–2104

```
2099 Если (!FRigVMBaseAction::Undo())
2101   Возвращает false
2103 Возвращает GetController()->MarkExposedPinAsInputVariable(*PinPath, OldState, false)
```

<a id="sym-735205"></a>

## FRigVMMarkExposedPinAsInputVariableAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2106 · function

```
bool FRigVMMarkExposedPinAsInputVariableAction::Redo()
```

AST · строки 2106–2117

```
2108 Если (!CanUndoRedo())
2110   Возвращает false
2112 Если (!GetController()->MarkExposedPinAsInputVariable(*PinPath, NewState, false))
2114   Возвращает false
2116 Возвращает FRigVMBaseAction::Redo()
```

<a id="sym-735206"></a>

## FRigVMAddLocalVariableAction::FRigVMAddLocalVariableAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2119 · function

```
FRigVMAddLocalVariableAction::FRigVMAddLocalVariableAction()
```

AST · строки 2119–2122

```
2120 Инициализирует — : FRigVMBaseAction(nullptr)
2121 Пустое тело функции.
```

<a id="sym-735207"></a>

## FRigVMAddLocalVariableAction::FRigVMAddLocalVariableAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2124 · function

```
FRigVMAddLocalVariableAction::FRigVMAddLocalVariableAction(URigVMController * InController,const FRigVMGraphVariableDescription & InLocalVariable)
```

AST · строки 2124–2129

```
2125 Инициализирует — : FRigVMBaseAction(InController) , LocalVariable(InLocalVariable)
2127 Пустое тело функции.
```

<a id="sym-735208"></a>

## FRigVMAddLocalVariableAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2131 · function

```
bool FRigVMAddLocalVariableAction::Undo()
```

AST · строки 2131–2138

```
2133 Если (!FRigVMBaseAction::Undo())
2135   Возвращает false
2137 Возвращает GetController()->RemoveLocalVariable(LocalVariable.Name, false)
```

<a id="sym-735209"></a>

## FRigVMAddLocalVariableAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2140 · function

```
bool FRigVMAddLocalVariableAction::Redo()
```

AST · строки 2140–2151

```
2142 Если (!CanUndoRedo())
2144   Возвращает false
2146 Если (!LocalVariable.Name.IsNone())
2148   Возвращает GetController()->AddLocalVariable(LocalVariable.Name, LocalVariable.CPPType, LocalVariable.CPPTypeObject, LocalVariable.DefaultValue, false).Name.IsNone() == false
2150 Возвращает FRigVMBaseAction::Redo()
```

<a id="sym-735210"></a>

## FRigVMRemoveLocalVariableAction::FRigVMRemoveLocalVariableAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2153 · function

```
FRigVMRemoveLocalVariableAction::FRigVMRemoveLocalVariableAction()
```

AST · строки 2153–2156

```
2154 Инициализирует — : FRigVMBaseAction(nullptr)
2155 Пустое тело функции.
```

<a id="sym-735211"></a>

## FRigVMRemoveLocalVariableAction::FRigVMRemoveLocalVariableAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2158 · function

```
FRigVMRemoveLocalVariableAction::FRigVMRemoveLocalVariableAction(URigVMController * InController,const FRigVMGraphVariableDescription & InLocalVariable)
```

AST · строки 2158–2162

```
2159 Инициализирует — : FRigVMBaseAction(InController) , LocalVariable(InLocalVariable)
2161 Пустое тело функции.
```

<a id="sym-735212"></a>

## FRigVMRemoveLocalVariableAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2164 · function

```
bool FRigVMRemoveLocalVariableAction::Undo()
```

AST · строки 2164–2171

```
2166 Если (!FRigVMBaseAction::Undo())
2168   Возвращает false
2170 Возвращает !GetController()->AddLocalVariable(LocalVariable.Name, LocalVariable.CPPType, LocalVariable.CPPTypeObject, LocalVariable.DefaultValue, false).Name.IsNone()
```

<a id="sym-735213"></a>

## FRigVMRemoveLocalVariableAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2173 · function

```
bool FRigVMRemoveLocalVariableAction::Redo()
```

AST · строки 2173–2184

```
2175 Если (!CanUndoRedo())
2177   Возвращает false
2179 Если (!LocalVariable.Name.IsNone())
2181   Возвращает GetController()->RemoveLocalVariable(LocalVariable.Name, false)
2183 Возвращает FRigVMBaseAction::Redo()
```

<a id="sym-735214"></a>

## FRigVMRenameLocalVariableAction::FRigVMRenameLocalVariableAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2186 · function

```
FRigVMRenameLocalVariableAction::FRigVMRenameLocalVariableAction()
```

AST · строки 2186–2191

```
2187 Инициализирует — : FRigVMBaseAction(nullptr) , OldVariableName(NAME_None) , NewVariableName(NAME_None)
2190 Пустое тело функции.
```

<a id="sym-735215"></a>

## FRigVMRenameLocalVariableAction::FRigVMRenameLocalVariableAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2193 · function

```
FRigVMRenameLocalVariableAction::FRigVMRenameLocalVariableAction(URigVMController * InController,const FName & InOldName,const FName & InNewName)
```

AST · строки 2193–2199

```
2194 Инициализирует — : FRigVMBaseAction(InController) , OldVariableName(InOldName) , NewVariableName(InNewName)
2197 Пустое тело функции.
```

<a id="sym-735216"></a>

## FRigVMRenameLocalVariableAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2201 · function

```
bool FRigVMRenameLocalVariableAction::Undo()
```

AST · строки 2201–2208

```
2203 Если (!FRigVMBaseAction::Undo())
2205   Возвращает false
2207 Возвращает GetController()->RenameLocalVariable(NewVariableName, OldVariableName, false)
```

<a id="sym-735217"></a>

## FRigVMRenameLocalVariableAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2210 · function

```
bool FRigVMRenameLocalVariableAction::Redo()
```

AST · строки 2210–2221

```
2212 Если (!CanUndoRedo())
2214   Возвращает false
2216 Если (!GetController()->RenameLocalVariable(OldVariableName, NewVariableName, false))
2218   Возвращает false
2220 Возвращает FRigVMBaseAction::Redo()
```

<a id="sym-735218"></a>

## FRigVMChangeLocalVariableTypeAction::FRigVMChangeLocalVariableTypeAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2223 · function

```
FRigVMChangeLocalVariableTypeAction::FRigVMChangeLocalVariableTypeAction()
```

AST · строки 2223–2229

```
2224 Инициализирует — : FRigVMBaseAction(nullptr) , LocalVariable() , CPPType() , CPPTypeObject(nullptr)
2228 Пустое тело функции.
```

<a id="sym-735219"></a>

## FRigVMChangeLocalVariableTypeAction::FRigVMChangeLocalVariableTypeAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2231 · function

```
FRigVMChangeLocalVariableTypeAction::FRigVMChangeLocalVariableTypeAction(URigVMController * InController,const FRigVMGraphVariableDescription & InLocalVariable,const FString & InCPPType,UObject * InCPPTypeObject)
```

AST · строки 2231–2241

```
2236 Инициализирует — : FRigVMBaseAction(InController) , LocalVariable(InLocalVariable) , CPPType(InCPPType) , CPPTypeObject(InCPPTypeObject)
2240 Пустое тело функции.
```

<a id="sym-735220"></a>

## FRigVMChangeLocalVariableTypeAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2243 · function

```
bool FRigVMChangeLocalVariableTypeAction::Undo()
```

AST · строки 2243–2250

```
2245 Если (!FRigVMBaseAction::Undo())
2247   Возвращает false
2249 Возвращает GetController()->SetLocalVariableType(LocalVariable.Name, LocalVariable.CPPType, LocalVariable.CPPTypeObject, false)
```

<a id="sym-735221"></a>

## FRigVMChangeLocalVariableTypeAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2252 · function

```
bool FRigVMChangeLocalVariableTypeAction::Redo()
```

AST · строки 2252–2263

```
2254 Если (!CanUndoRedo())
2256   Возвращает false
2258 Если (!GetController()->SetLocalVariableType(LocalVariable.Name, CPPType, CPPTypeObject, false))
2260   Возвращает false
2262 Возвращает FRigVMBaseAction::Redo()
```

<a id="sym-735222"></a>

## FRigVMChangeLocalVariableDefaultValueAction::FRigVMChangeLocalVariableDefaultValueAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2265 · function

```
FRigVMChangeLocalVariableDefaultValueAction::FRigVMChangeLocalVariableDefaultValueAction()
```

AST · строки 2265–2270

```
2266 Инициализирует — : FRigVMBaseAction(nullptr) , LocalVariable() , DefaultValue()
2269 Пустое тело функции.
```

<a id="sym-735223"></a>

## FRigVMChangeLocalVariableDefaultValueAction::FRigVMChangeLocalVariableDefaultValueAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2272 · function

```
FRigVMChangeLocalVariableDefaultValueAction::FRigVMChangeLocalVariableDefaultValueAction(URigVMController * InController,const FRigVMGraphVariableDescription & InLocalVariable,const FString & InDefaultValue)
```

AST · строки 2272–2280

```
2276 Инициализирует — : FRigVMBaseAction(InController) , LocalVariable(InLocalVariable) , DefaultValue(InDefaultValue)
2279 Пустое тело функции.
```

<a id="sym-735224"></a>

## FRigVMChangeLocalVariableDefaultValueAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2282 · function

```
bool FRigVMChangeLocalVariableDefaultValueAction::Undo()
```

AST · строки 2282–2289

```
2284 Если (!FRigVMBaseAction::Undo())
2286   Возвращает false
2288 Возвращает GetController()->SetLocalVariableDefaultValue(LocalVariable.Name, LocalVariable.DefaultValue, false)
```

<a id="sym-735225"></a>

## FRigVMChangeLocalVariableDefaultValueAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2291 · function

```
bool FRigVMChangeLocalVariableDefaultValueAction::Redo()
```

AST · строки 2291–2302

```
2293 Если (!CanUndoRedo())
2295   Возвращает false
2297 Если (!GetController()->SetLocalVariableDefaultValue(LocalVariable.Name, DefaultValue, false))
2299   Возвращает false
2301 Возвращает FRigVMBaseAction::Redo()
```

<a id="sym-735226"></a>

## FRigVMSetLocalVariableIndexAction::FRigVMSetLocalVariableIndexAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2304 · function

```
FRigVMSetLocalVariableIndexAction::FRigVMSetLocalVariableIndexAction()
```

AST · строки 2304–2310

```
2305 Инициализирует — : FRigVMBaseAction(nullptr) , VariableGuid() , OldIndex(INDEX_NONE) , NewIndex(INDEX_NONE)
2309 Пустое тело функции.
```

<a id="sym-735227"></a>

## FRigVMSetLocalVariableIndexAction::FRigVMSetLocalVariableIndexAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2312 · function

```
FRigVMSetLocalVariableIndexAction::FRigVMSetLocalVariableIndexAction(URigVMController * InController,const FGuid & InVariableGuid,int32 InOldIndex,int32 InNewIndex)
```

AST · строки 2312–2322

```
2317 Инициализирует — : FRigVMBaseAction(InController) , VariableGuid(InVariableGuid) , OldIndex(InOldIndex) , NewIndex(InNewIndex)
2321 Пустое тело функции.
```

<a id="sym-735228"></a>

## FRigVMSetLocalVariableIndexAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2324 · function

```
bool FRigVMSetLocalVariableIndexAction::Undo()
```

AST · строки 2324–2331

```
2326 Если (!FRigVMBaseAction::Undo())
2328   Возвращает false
2330 Возвращает GetController()->SetLocalVariableIndex(VariableGuid, OldIndex, false)
```

<a id="sym-735229"></a>

## FRigVMSetLocalVariableIndexAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2333 · function

```
bool FRigVMSetLocalVariableIndexAction::Redo()
```

AST · строки 2333–2344

```
2335 Если (!CanUndoRedo())
2337   Возвращает false
2339 Если (!GetController()->SetLocalVariableIndex(VariableGuid, NewIndex, false))
2341   Возвращает false
2343 Возвращает FRigVMBaseAction::Redo()
```

<a id="sym-735230"></a>

## FRigVMPromoteNodeAction::FRigVMPromoteNodeAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2346 · function

```
FRigVMPromoteNodeAction::FRigVMPromoteNodeAction()
```

AST · строки 2346–2352

```
2347 Инициализирует — : FRigVMBaseAction(nullptr) , LibraryNodePath() , FunctionDefinitionPath() , bFromFunctionToCollapseNode(false)
2351 Пустое тело функции.
```

<a id="sym-735231"></a>

## FRigVMPromoteNodeAction::FRigVMPromoteNodeAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2354 · function

```
FRigVMPromoteNodeAction::FRigVMPromoteNodeAction(URigVMController * InController,const URigVMNode * InNodeToPromote,const FString & InNodePath,const FString & InFunctionDefinitionPath)
```

AST · строки 2354–2360

```
2355 Инициализирует — : FRigVMBaseAction(InController) , LibraryNodePath(InNodePath) , FunctionDefinitionPath(InFunctionDefinitionPath) , bFromFunctionToCollapseNode(InNodeToPromote->IsA<URigVMFunctionReferenceNode>())
2359 Пустое тело функции.
```

<a id="sym-735232"></a>

## FRigVMPromoteNodeAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2362 · function

```
bool FRigVMPromoteNodeAction::Undo()
```

AST · строки 2362–2372

```
2364 Если (bFromFunctionToCollapseNode)
2366   Объявляет — const FName FunctionRefNodeName = GetController()->PromoteCollapseNodeToFunctionReferenceNode(*LibraryNodePath, false, false, FunctionDefinitionPath);
2367   Возвращает FunctionRefNodeName.ToString() == LibraryNodePath
2370 Объявляет — const FName CollapseNodeName = GetController()->PromoteFunctionReferenceNodeToCollapseNode(*LibraryNodePath, false, false, true);
2371 Возвращает CollapseNodeName.ToString() == LibraryNodePath
```

<a id="sym-735233"></a>

## FRigVMPromoteNodeAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2374 · function

```
bool FRigVMPromoteNodeAction::Redo()
```

AST · строки 2374–2387

```
2376 Если (!CanUndoRedo())
2378   Возвращает false
2380 Если (bFromFunctionToCollapseNode)
2382   Объявляет — const FName CollapseNodeName = GetController()->PromoteFunctionReferenceNodeToCollapseNode(*LibraryNodePath, false, false, false);
2383   Возвращает CollapseNodeName.ToString() == LibraryNodePath
2385 Объявляет — const FName FunctionRefNodeName = GetController()->PromoteCollapseNodeToFunctionReferenceNode(*LibraryNodePath, false, false);
2386 Возвращает FunctionRefNodeName.ToString() == LibraryNodePath
```

<a id="sym-735234"></a>

## FRigVMMarkFunctionPublicAction::FRigVMMarkFunctionPublicAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2389 · function

```
FRigVMMarkFunctionPublicAction::FRigVMMarkFunctionPublicAction()
```

AST · строки 2389–2394

```
2390 Инициализирует — : FRigVMBaseAction(nullptr) , FunctionName(NAME_None) , bIsPublic(false)
2393 Пустое тело функции.
```

<a id="sym-735235"></a>

## FRigVMMarkFunctionPublicAction::FRigVMMarkFunctionPublicAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2396 · function

```
FRigVMMarkFunctionPublicAction::FRigVMMarkFunctionPublicAction(URigVMController * InController,const FName & InFunctionName,bool bInIsPublic)
```

AST · строки 2396–2401

```
2397 Инициализирует — : FRigVMBaseAction(InController) , FunctionName(InFunctionName) , bIsPublic(bInIsPublic)
2400 Пустое тело функции.
```

<a id="sym-735236"></a>

## FRigVMMarkFunctionPublicAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2403 · function

```
bool FRigVMMarkFunctionPublicAction::Undo()
```

AST · строки 2403–2410

```
2405 Если (!FRigVMBaseAction::Undo())
2407   Возвращает false
2409 Возвращает GetController()->MarkFunctionAsPublic(FunctionName, !bIsPublic, false)
```

<a id="sym-735237"></a>

## FRigVMMarkFunctionPublicAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2412 · function

```
bool FRigVMMarkFunctionPublicAction::Redo()
```

AST · строки 2412–2425

```
2414 Если (!CanUndoRedo())
2416   Возвращает false
2418 Ветка препроцессора — #if WITH_EDITOR
2419   Если (GetController()->MarkFunctionAsPublic(FunctionName, bIsPublic, false))
2421     Возвращает FRigVMBaseAction::Redo()
2424 Возвращает false
```

<a id="sym-735238"></a>

## FRigVMCreateFunctionVariantAction::FRigVMCreateFunctionVariantAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2427 · function

```
FRigVMCreateFunctionVariantAction::FRigVMCreateFunctionVariantAction()
```

AST · строки 2427–2431

```
2428 Инициализирует — : FRigVMBaseAction(nullptr) , FunctionName(NAME_None)
2430 Пустое тело функции.
```

<a id="sym-735239"></a>

## FRigVMCreateFunctionVariantAction::FRigVMCreateFunctionVariantAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2433 · function

```
FRigVMCreateFunctionVariantAction::FRigVMCreateFunctionVariantAction(URigVMController * InController,const FName & InFunctionName,const FName & InNewFunctionName)
```

AST · строки 2433–2438

```
2434 Инициализирует — : FRigVMBaseAction(InController) , FunctionName(InFunctionName) , NewFunctionName(InNewFunctionName)
2437 Пустое тело функции.
```

<a id="sym-735240"></a>

## FRigVMCreateFunctionVariantAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2440 · function

```
bool FRigVMCreateFunctionVariantAction::Undo()
```

AST · строки 2440–2447

```
2442 Если (!FRigVMBaseAction::Undo())
2444   Возвращает false
2446 Возвращает GetController()->RemoveFunctionFromLibrary(NewFunctionName)
```

<a id="sym-735241"></a>

## FRigVMCreateFunctionVariantAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2449 · function

```
bool FRigVMCreateFunctionVariantAction::Redo()
```

AST · строки 2449–2462

```
2451 Если (!CanUndoRedo())
2453   Возвращает false
2455 Ветка препроцессора — #if WITH_EDITOR
2456   Если (GetController()->CreateFunctionVariant(FunctionName, NewFunctionName, false))
2458     Возвращает FRigVMBaseAction::Redo()
2461 Возвращает false
```

<a id="sym-735242"></a>

## FRigVMAddFunctionVariantTagAction::FRigVMAddFunctionVariantTagAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2464 · function

```
FRigVMAddFunctionVariantTagAction::FRigVMAddFunctionVariantTagAction()
```

AST · строки 2464–2469

```
2465 Инициализирует — : FRigVMBaseAction(nullptr) , FunctionName(NAME_None)
2467 Пустое тело функции.
```

<a id="sym-735243"></a>

## FRigVMAddFunctionVariantTagAction::FRigVMAddFunctionVariantTagAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2471 · function

```
FRigVMAddFunctionVariantTagAction::FRigVMAddFunctionVariantTagAction(URigVMController * InController,const FName & InFunctionName,const FRigVMTag & InTag)
```

AST · строки 2471–2476

```
2472 Инициализирует — : FRigVMBaseAction(InController) , FunctionName(InFunctionName) , FunctionTag(InTag)
2475 Пустое тело функции.
```

<a id="sym-735244"></a>

## FRigVMAddFunctionVariantTagAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2478 · function

```
bool FRigVMAddFunctionVariantTagAction::Undo()
```

AST · строки 2478–2485

```
2480 Если (!FRigVMBaseAction::Undo())
2482   Возвращает false
2484 Возвращает GetController()->RemoveTagFromFunctionVariant(FunctionName, FunctionTag.Name, false)
```

<a id="sym-735245"></a>

## FRigVMAddFunctionVariantTagAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2487 · function

```
bool FRigVMAddFunctionVariantTagAction::Redo()
```

AST · строки 2487–2500

```
2489 Если (!CanUndoRedo())
2491   Возвращает false
2493 Ветка препроцессора — #if WITH_EDITOR
2494   Если (GetController()->AddTagToFunctionVariant(FunctionName, FunctionTag, false))
2496     Возвращает FRigVMBaseAction::Redo()
2499 Возвращает false
```

<a id="sym-735246"></a>

## FRigVMRemoveFunctionVariantTagAction::FRigVMRemoveFunctionVariantTagAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2502 · function

```
FRigVMRemoveFunctionVariantTagAction::FRigVMRemoveFunctionVariantTagAction()
```

AST · строки 2502–2507

```
2503 Инициализирует — : FRigVMBaseAction(nullptr) , FunctionName(NAME_None)
2505 Пустое тело функции.
```

<a id="sym-735247"></a>

## FRigVMRemoveFunctionVariantTagAction::FRigVMRemoveFunctionVariantTagAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2509 · function

```
FRigVMRemoveFunctionVariantTagAction::FRigVMRemoveFunctionVariantTagAction(URigVMController * InController,const FName & InFunctionName,const FName & InTagName)
```

AST · строки 2509–2526

```
2510 Инициализирует — : FRigVMBaseAction(InController) , FunctionName(InFunctionName)
2513 Если (URigVMFunctionLibrary* Library = Cast<URigVMFunctionLibrary>(InController->GetGraph()))
2515   Если (const FRigVMVariant* Variant = Library->GetFunctionVariant(InFunctionName))
2517     Если (const FRigVMTag* Tag = Variant->Tags.FindByPredicate([InTagName](const FRigVMTag& InTag) { return InTag.Name == InTagName; }))
2522       Записывает в FunctionTag значение *Tag
```

<a id="sym-735248"></a>

## FRigVMRemoveFunctionVariantTagAction::FRigVMRemoveFunctionVariantTagAction::__anon8ec89eb10302

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2518 · function

```
FRigVMRemoveFunctionVariantTagAction::FRigVMRemoveFunctionVariantTagAction::__anon8ec89eb10302(const FRigVMTag& InTag)
```

Лямбда AST · строки 2518–2520

```
2517 Захват лямбды — [InTagName]
2519 Возвращает InTag.Name == InTagName
```

<a id="sym-735249"></a>

## FRigVMRemoveFunctionVariantTagAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2528 · function

```
bool FRigVMRemoveFunctionVariantTagAction::Undo()
```

AST · строки 2528–2535

```
2530 Если (!FRigVMBaseAction::Undo())
2532   Возвращает false
2534 Возвращает GetController()->AddTagToFunctionVariant(FunctionName, FunctionTag, false)
```

<a id="sym-735250"></a>

## FRigVMRemoveFunctionVariantTagAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2537 · function

```
bool FRigVMRemoveFunctionVariantTagAction::Redo()
```

AST · строки 2537–2550

```
2539 Если (!CanUndoRedo())
2541   Возвращает false
2543 Ветка препроцессора — #if WITH_EDITOR
2544   Если (GetController()->RemoveTagFromFunctionVariant(FunctionName, FunctionTag.Name, false))
2546     Возвращает FRigVMBaseAction::Redo()
2549 Возвращает false
```

<a id="sym-735251"></a>

## FRigVMImportFromTextAction::FRigVMImportFromTextAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2552 · function

```
FRigVMImportFromTextAction::FRigVMImportFromTextAction()
```

AST · строки 2552–2555

```
2553 Инициализирует — : FRigVMBaseAction(nullptr)
2554 Пустое тело функции.
```

<a id="sym-735252"></a>

## FRigVMImportFromTextAction::FRigVMImportFromTextAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2557 · function

```
FRigVMImportFromTextAction::FRigVMImportFromTextAction(URigVMController * InController,const FString & InContent,const TArray<FName> & InTopLevelNodeNames)
```

AST · строки 2557–2562

```
2558 Инициализирует — : FRigVMBaseAction(InController) , Content(InContent) , TopLevelNodeNames(InTopLevelNodeNames)
2561 Пустое тело функции.
```

<a id="sym-735253"></a>

## FRigVMImportFromTextAction::FRigVMImportFromTextAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2564 · function

```
FRigVMImportFromTextAction::FRigVMImportFromTextAction(URigVMController * InController,URigVMNode * InNode,bool bIncludeExteriorLinks)
```

AST · строки 2564–2568

```
2565 Инициализирует — : FRigVMBaseAction(InController)
2567 Вызывает SetContent({InNode}, bIncludeExteriorLinks)
```

<a id="sym-735254"></a>

## FRigVMImportFromTextAction::FRigVMImportFromTextAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2570 · function

```
FRigVMImportFromTextAction::FRigVMImportFromTextAction(URigVMController * InController,const TArray<URigVMNode * > & InNodes,bool bIncludeExteriorLinks)
```

AST · строки 2570–2574

```
2571 Инициализирует — : FRigVMBaseAction(InController)
2573 Вызывает SetContent(InNodes, bIncludeExteriorLinks)
```

<a id="sym-735255"></a>

## FRigVMImportFromTextAction::SetContent

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2576 · function

```
void FRigVMImportFromTextAction::SetContent(const TArray<URigVMNode * > & InNodes,bool bIncludeExteriorLinks)
```

AST · строки 2576–2584

```
2578 Вызывает TopLevelNodeNames.Reset()
2579 Вызывает Algo::Transform(InNodes, TopLevelNodeNames, [](const URigVMNode* Node) { return Node->GetFName(); })
2583 Записывает в Content значение GetController()->ExportNodesToText(TopLevelNodeNames, bIncludeExteriorLinks)
```

<a id="sym-735256"></a>

## FRigVMImportFromTextAction::SetContent::__anon8ec89eb10402

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2580 · function

```
FRigVMImportFromTextAction::SetContent::__anon8ec89eb10402(const URigVMNode* Node)
```

Лямбда AST · строки 2580–2582

```
2579 Захват лямбды — []
2581 Возвращает Node->GetFName()
```

<a id="sym-735257"></a>

## FRigVMImportFromTextAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2586 · function

```
bool FRigVMImportFromTextAction::Undo()
```

AST · строки 2586–2593

```
2588 Если (!FRigVMBaseAction::Undo())
2590   Возвращает false
2592 Возвращает GetController()->RemoveNodesByName(TopLevelNodeNames, false, false)
```

<a id="sym-735258"></a>

## FRigVMImportFromTextAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2595 · function

```
bool FRigVMImportFromTextAction::Redo()
```

AST · строки 2595–2607

```
2597 Если (!CanUndoRedo())
2599   Возвращает false
2601 Объявляет — const TArray<FName> ImportedNames = GetController()->ImportNodesFromText(Content, false, false);
2602 Если (ImportedNames.Num() != TopLevelNodeNames.Num())
2604   Возвращает false
2606 Возвращает FRigVMBaseAction::Redo()
```

<a id="sym-735259"></a>

## FRigVMReplaceNodesAction::FRigVMReplaceNodesAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2609 · function

```
FRigVMReplaceNodesAction::FRigVMReplaceNodesAction()
```

AST · строки 2609–2612

```
2610 Инициализирует — : FRigVMBaseAction(nullptr)
2611 Пустое тело функции.
```

<a id="sym-735260"></a>

## FRigVMReplaceNodesAction::FRigVMReplaceNodesAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2614 · function

```
FRigVMReplaceNodesAction::FRigVMReplaceNodesAction(URigVMController * InController,const TArray<URigVMNode * > & InNodes)
```

AST · строки 2614–2621

```
2615 Инициализирует — : FRigVMBaseAction(InController)
2617 Перебор — for(const URigVMNode* Node : InNodes)
2619   Вызывает StoreNode(Node, true)
```

<a id="sym-735261"></a>

## FRigVMReplaceNodesAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2623 · function

```
bool FRigVMReplaceNodesAction::Undo()
```

AST · строки 2623–2639

```
2625 Если (!FRigVMBaseAction::Undo())
2627   Возвращает false
2630 Перебор — for(const TPair<FName, FRigVMActionNodeContent>& Pair : ExportedNodes)
2632   Если (!RestoreNode(Pair.Key, true))
2634     Возвращает false
2638 Возвращает true
```

<a id="sym-735262"></a>

## FRigVMReplaceNodesAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2641 · function

```
bool FRigVMReplaceNodesAction::Redo()
```

AST · строки 2641–2656

```
2643 Если (!CanUndoRedo())
2645   Возвращает false
2647 Перебор — for(const TPair<FName, FRigVMActionNodeContent>& Pair : ExportedNodes)
2649   Если (!RestoreNode(Pair.Key, false))
2651     Возвращает false
2655 Возвращает FRigVMBaseAction::Redo()
```

<a id="sym-735263"></a>

## FRigVMAddTraitAction::FRigVMAddTraitAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2658 · function

```
FRigVMAddTraitAction::FRigVMAddTraitAction()
```

AST · строки 2658–2666

```
2659 Инициализирует — : FRigVMBaseAction() , NodeName(NAME_None) , TraitName(NAME_None) , ScriptStructPath() , TraitDefault() , PinIndex(INDEX_NONE)
2665 Пустое тело функции.
```

<a id="sym-735264"></a>

## FRigVMAddTraitAction::FRigVMAddTraitAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2668 · function

```
FRigVMAddTraitAction::FRigVMAddTraitAction(URigVMController * InController,const URigVMNode * InNode,const FName & InTraitName,const UScriptStruct * InTraitScriptStruct,const FString & InTraitDefault,int32 InPinIndex)
```

AST · строки 2668–2677

```
2670 Инициализирует — : FRigVMBaseAction(InController) , NodeName(InNode->GetFName()) , TraitName(InTraitName) , ScriptStructPath(InTraitScriptStruct->GetPathName()) , TraitDefault(InTraitDefault) , PinIndex(InPinIndex)
2676 Пустое тело функции.
```

<a id="sym-735265"></a>

## FRigVMAddTraitAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2679 · function

```
bool FRigVMAddTraitAction::Undo()
```

AST · строки 2679–2686

```
2681 Если (!FRigVMBaseAction::Undo())
2683   Возвращает false
2685 Возвращает GetController()->RemoveTrait(NodeName, TraitName, false)
```

<a id="sym-735266"></a>

## FRigVMAddTraitAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2688 · function

```
bool FRigVMAddTraitAction::Redo()
```

AST · строки 2688–2699

```
2690 Если (!CanUndoRedo())
2692   Возвращает false
2694 Если (GetController()->AddTrait(NodeName, *ScriptStructPath, TraitName, TraitDefault, PinIndex, false, false) == TraitName)
2696   Возвращает FRigVMBaseAction::Redo()
2698 Возвращает false
```

<a id="sym-735267"></a>

## FRigVMRemoveTraitAction::FRigVMRemoveTraitAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2701 · function

```
FRigVMRemoveTraitAction::FRigVMRemoveTraitAction()
```

AST · строки 2701–2704

```
2702 Инициализирует — : FRigVMAddTraitAction()
2703 Пустое тело функции.
```

<a id="sym-735268"></a>

## FRigVMRemoveTraitAction::FRigVMRemoveTraitAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2706 · function

```
FRigVMRemoveTraitAction::FRigVMRemoveTraitAction(URigVMController * InController,const URigVMNode * InNode,const FName & InTraitName,const UScriptStruct * InTraitScriptStruct,const FString & InTraitDefault,int32 InPinIndex)
```

AST · строки 2706–2710

```
2708 Инициализирует — : FRigVMAddTraitAction(InController, InNode, InTraitName, InTraitScriptStruct, InTraitDefault, InPinIndex)
2709 Пустое тело функции.
```

<a id="sym-735269"></a>

## FRigVMRemoveTraitAction::Undo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2712 · function

```
bool FRigVMRemoveTraitAction::Undo()
```

AST · строки 2712–2719

```
2714 Если (!FRigVMBaseAction::Undo())
2716   Возвращает false
2718 Возвращает GetController()->AddTrait(NodeName, *ScriptStructPath, TraitName, TraitDefault, PinIndex, false, false) == TraitName
```

<a id="sym-735270"></a>

## FRigVMRemoveTraitAction::Redo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMControllerActions.cpp, строка 2721 · function

```
bool FRigVMRemoveTraitAction::Redo()
```

AST · строки 2721–2732

```
2723 Если (!CanUndoRedo())
2725   Возвращает false
2727 Если (GetController()->RemoveTrait(NodeName, TraitName, false))
2729   Возвращает FRigVMBaseAction::Redo()
2731 Возвращает false
```

<a id="sym-735271"></a>

## IRigVMExternalDependencyManager::GetExternalDependencyCategories

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMExternalDependency.cpp, строка 13 · function

```
const TArray<FName> & IRigVMExternalDependencyManager::GetExternalDependencyCategories() const
```

Границы Ctags · строки 13–16

```
15 Возвращает IRigVMExternalDependencyManager::DependencyCategories
```

<a id="sym-735272"></a>

## IRigVMExternalDependencyManager::GetAllExternalDependencies

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMExternalDependency.cpp, строка 18 · function

```
TArray<FRigVMExternalDependency> IRigVMExternalDependencyManager::GetAllExternalDependencies() const
```

AST · строки 18–27

```
20 Объявляет — const TArray<FName>& Categories = GetExternalDependencyCategories();
21 Объявляет — TArray<FRigVMExternalDependency> Dependencies;
22 Перебор — for(const FName& Category : Categories)
24   Вызывает Dependencies.Append(GetExternalDependenciesForCategory(Category))
26 Возвращает Dependencies
```

<a id="sym-735273"></a>

## IRigVMExternalDependencyManager::CollectExternalDependencies

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMExternalDependency.cpp, строка 29 · function

```
void IRigVMExternalDependencyManager::CollectExternalDependencies(TArray<FRigVMExternalDependency> & OutDependencies,const FName & InCategory,const FRigVMClient * InClient) const
```

AST · строки 29–38

```
31 Вызывает check(InClient)
33 Объявляет — const TArray<URigVMGraph*> Graphs = InClient->GetAllModels(true, true);
34 Перебор — for(const URigVMGraph* Graph : Graphs)
36   Вызывает CollectExternalDependencies(OutDependencies, InCategory, Graph)
```

<a id="sym-735274"></a>

## IRigVMExternalDependencyManager::CollectExternalDependencies

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMExternalDependency.cpp, строка 40 · function

```
void IRigVMExternalDependencyManager::CollectExternalDependencies(TArray<FRigVMExternalDependency> & OutDependencies,const FName & InCategory,const FRigVMGraphFunctionStore * InFunctionStore) const
```

AST · строки 40–51

```
42 Вызывает check(InFunctionStore)
43 Перебор — for(const FRigVMGraphFunctionData& Function : InFunctionStore->PublicFunctions)
45   Вызывает CollectExternalDependencies(OutDependencies, InCategory, &Function)
47 Перебор — for(const FRigVMGraphFunctionData& Function : InFunctionStore->PrivateFunctions)
49   Вызывает CollectExternalDependencies(OutDependencies, InCategory, &Function)
```

<a id="sym-735275"></a>

## IRigVMExternalDependencyManager::CollectExternalDependencies

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMExternalDependency.cpp, строка 53 · function

```
void IRigVMExternalDependencyManager::CollectExternalDependencies(TArray<FRigVMExternalDependency> & OutDependencies,const FName & InCategory,const FRigVMGraphFunctionData * InFunction) const
```

AST · строки 53–58

```
55 Вызывает check(InFunction)
56 Вызывает CollectExternalDependencies(OutDependencies, InCategory, &InFunction->Header)
57 Вызывает CollectExternalDependencies(OutDependencies, InCategory, &InFunction->CompilationData)
```

<a id="sym-735276"></a>

## IRigVMExternalDependencyManager::CollectExternalDependencies

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMExternalDependency.cpp, строка 60 · function

```
void IRigVMExternalDependencyManager::CollectExternalDependencies(TArray<FRigVMExternalDependency> & OutDependencies,const FName & InCategory,const FRigVMGraphFunctionHeader * InHeader) const
```

AST · строки 60–71

```
62 Вызывает check(InHeader)
63 Если (InCategory == RigVMGraphFunctionCategory)
65   Вызывает OutDependencies.AddUnique({InHeader->LibraryPointer.GetLibraryNodePath(), InCategory})
67 Перебор — for(const FRigVMGraphFunctionArgument& Argument : InHeader->Arguments)
69   Вызывает CollectExternalDependenciesForCPPTypeObject(OutDependencies, InCategory, Argument.CPPTypeObject.Get())
```

<a id="sym-735277"></a>

## IRigVMExternalDependencyManager::CollectExternalDependencies

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMExternalDependency.cpp, строка 73 · function

```
void IRigVMExternalDependencyManager::CollectExternalDependencies(TArray<FRigVMExternalDependency> & OutDependencies,const FName & InCategory,const FRigVMFunctionCompilationData * InFunction) const
```

AST · строки 73–101

```
75 Вызывает check(InFunction)
77 Перебор — for(const FRigVMFunctionCompilationPropertyDescription& Property : InFunction->LiteralPropertyDescriptions)
79   Вызывает CollectExternalDependenciesForCPPTypeObject(OutDependencies, InCategory, Property.CPPTypeObject.Get())
81 Перебор — for(const FRigVMFunctionCompilationPropertyDescription& Property : InFunction->WorkPropertyDescriptions)
83   Вызывает CollectExternalDependenciesForCPPTypeObject(OutDependencies, InCategory, Property.CPPTypeObject.Get())
86 Объявляет — const FRigVMRegistry& Registry = FRigVMRegistry::Get();
87 Перебор — for(const FName& FunctionName : InFunction->FunctionNames)
89   Если (const FRigVMFunction* Function = Registry.FindFunction(*FunctionName.ToString()))
91     Перебор — for(const FRigVMFunctionArgument& Argument : Function->Arguments)
93       Объявляет — const FRigVMTemplateArgumentType& ArgumentType = Registry.FindTypeFromCPPType(Argument.Type);
94       Если (ArgumentType.IsValid())
96         Вызывает CollectExternalDependenciesForCPPTypeObject(OutDependencies, InCategory, ArgumentType.CPPTypeObject.Get())
```

<a id="sym-735278"></a>

## IRigVMExternalDependencyManager::CollectExternalDependencies

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMExternalDependency.cpp, строка 103 · function

```
void IRigVMExternalDependencyManager::CollectExternalDependencies(TArray<FRigVMExternalDependency> & OutDependencies,const FName & InCategory,const URigVMGraph * InGraph) const
```

AST · строки 103–115

```
105 Перебор — for(const URigVMNode* Node : InGraph->GetNodes())
107   Вызывает CollectExternalDependencies(OutDependencies, InCategory, Node)
110 Объявляет — const TArray<FRigVMGraphVariableDescription> LocalVariables = InGraph->GetLocalVariables();
111 Перебор — for(const FRigVMGraphVariableDescription& LocalVariable : LocalVariables)
113   Вызывает CollectExternalDependenciesForCPPTypeObject(OutDependencies, InCategory, LocalVariable.CPPTypeObject.Get())
```

<a id="sym-735279"></a>

## IRigVMExternalDependencyManager::CollectExternalDependencies

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMExternalDependency.cpp, строка 117 · function

```
void IRigVMExternalDependencyManager::CollectExternalDependencies(TArray<FRigVMExternalDependency> & OutDependencies,const FName & InCategory,const URigVMNode * InNode) const
```

AST · строки 117–130

```
119 Перебор — for(const URigVMPin* Pin : InNode->GetPins())
121   Вызывает CollectExternalDependencies(OutDependencies, InCategory, Pin)
123 Если (const URigVMFunctionReferenceNode* FunctionReferenceNode = Cast<URigVMFunctionReferenceNode>(InNode))
125   Если (const FRigVMGraphFunctionData* Function = FunctionReferenceNode->GetReferencedFunctionData(true))
127     Вызывает CollectExternalDependencies(OutDependencies, InCategory, Function)
```

<a id="sym-735280"></a>

## IRigVMExternalDependencyManager::CollectExternalDependencies

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMExternalDependency.cpp, строка 132 · function

```
void IRigVMExternalDependencyManager::CollectExternalDependencies(TArray<FRigVMExternalDependency> & OutDependencies,const FName & InCategory,const URigVMPin * InPin) const
```

AST · строки 132–139

```
134 Вызывает CollectExternalDependenciesForCPPTypeObject(OutDependencies, InCategory, InPin->GetCPPTypeObject())
135 Перебор — for(const URigVMPin* SubPin : InPin->GetSubPins())
137   Вызывает CollectExternalDependencies(OutDependencies, InCategory, SubPin)
```

<a id="sym-735281"></a>

## IRigVMExternalDependencyManager::CollectExternalDependencies

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMExternalDependency.cpp, строка 141 · function

```
void IRigVMExternalDependencyManager::CollectExternalDependencies(TArray<FRigVMExternalDependency> & OutDependencies,const FName & InCategory,const UStruct * InStruct) const
```

AST · строки 141–177

```
143 Вызывает check(InStruct)
144 Если (InCategory == UserDefinedStructCategory)
146   Если (const UUserDefinedStruct* UserDefinedStruct = Cast<UUserDefinedStruct>(InStruct))
148     Вызывает OutDependencies.AddUnique({UserDefinedStruct->GetPathName(), InCategory})
151 Цикл — for (TFieldIterator<FProperty> PropertyIt(InStruct); PropertyIt; ++PropertyIt)
153   Объявляет — const FProperty* Property = *PropertyIt;
154   Цикл с условием — while(const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
156     Записывает в Property значение ArrayProperty->Inner
158   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
160     Вызывает CollectExternalDependencies(OutDependencies, InCategory, StructProperty->Struct)
162   Иначе
162     Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
164       Если (const UEnum* Enum = EnumProperty->GetEnum())
166         Вызывает CollectExternalDependencies(OutDependencies, InCategory, Enum)
169     Иначе
169       Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(Property))
171         Если (const UEnum* Enum = ByteProperty->Enum)
173           Вызывает CollectExternalDependencies(OutDependencies, InCategory, Enum)
```

<a id="sym-735282"></a>

## IRigVMExternalDependencyManager::CollectExternalDependencies

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMExternalDependency.cpp, строка 179 · function

```
void IRigVMExternalDependencyManager::CollectExternalDependencies(TArray<FRigVMExternalDependency> & OutDependencies,const FName & InCategory,const UEnum * InEnum) const
```

AST · строки 179–189

```
181 Вызывает check(InEnum)
182 Если (InCategory == UserDefinedEnumCategory)
184   Если (const UUserDefinedEnum* UserDefinedEnum = Cast<UUserDefinedEnum>(InEnum))
186     Вызывает OutDependencies.AddUnique({UserDefinedEnum->GetPathName(), InCategory})
```

<a id="sym-735283"></a>

## IRigVMExternalDependencyManager::CollectExternalDependenciesForCPPTypeObject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMExternalDependency.cpp, строка 191 · function

```
void IRigVMExternalDependencyManager::CollectExternalDependenciesForCPPTypeObject(TArray<FRigVMExternalDependency> & OutDependencies,const FName & InCategory,const UObject * InObject) const
```

AST · строки 191–204

```
193 Если (InObject)
195   Если (const UEnum* Enum = Cast<UEnum>(InObject))
197     Вызывает CollectExternalDependencies(OutDependencies, InCategory, Enum)
199   Иначе
199     Если (const UStruct* Struct = Cast<UStruct>(InObject))
201       Вызывает CollectExternalDependencies(OutDependencies, InCategory, Struct)
```

<a id="sym-735284"></a>

## URigVMFunctionLibrary::URigVMFunctionLibrary

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMFunctionLibrary.cpp, строка 9 · function

```
URigVMFunctionLibrary::URigVMFunctionLibrary()
```

AST · строки 9–13

```
10 Инициализирует — : URigVMGraph()
11 Пустое тело функции.
```

<a id="sym-735285"></a>

## URigVMFunctionLibrary::GetNodePath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMFunctionLibrary.cpp, строка 15 · function

```
FString URigVMFunctionLibrary::GetNodePath() const
```

AST · строки 15–19

```
17 Объявляет — static constexpr TCHAR FunctionLibraryNodePath[] = TEXT("FunctionLibrary::");
18 Возвращает FunctionLibraryNodePath
```

<a id="sym-735286"></a>

## URigVMFunctionLibrary::GetDefaultFunctionLibrary

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMFunctionLibrary.cpp, строка 21 · function

```
URigVMFunctionLibrary * URigVMFunctionLibrary::GetDefaultFunctionLibrary() const
```

AST · строки 21–28

```
23 Если (URigVMFunctionLibrary* DefaultFunctionLibrary = Super::GetDefaultFunctionLibrary())
25   Возвращает DefaultFunctionLibrary
27 Возвращает (URigVMFunctionLibrary*)this
```

<a id="sym-735287"></a>

## URigVMFunctionLibrary::GetFunctions

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMFunctionLibrary.cpp, строка 30 · function

```
TArray<URigVMLibraryNode * > URigVMFunctionLibrary::GetFunctions() const
```

AST · строки 30–42

```
32 Объявляет — TArray<URigVMLibraryNode*> Functions;
34 Перебор — for (URigVMNode* Node : GetNodes())
37   Объявляет — URigVMLibraryNode* LibraryNode = CastChecked<URigVMLibraryNode>(Node);
38   Вызывает Functions.Add(LibraryNode)
41 Возвращает Functions
```

<a id="sym-735288"></a>

## URigVMFunctionLibrary::FindFunction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMFunctionLibrary.cpp, строка 44 · function

```
URigVMLibraryNode * URigVMFunctionLibrary::FindFunction(const FName & InFunctionName) const
```

AST · строки 44–52

```
46 Объявляет — FString FunctionNameStr = InFunctionName.ToString();
47 Если (FunctionNameStr.StartsWith(TEXT("FunctionLibrary::|")))
49   Вызывает FunctionNameStr.RightChopInline(18)
51 Возвращает Cast<URigVMLibraryNode>(FindNodeByName(*FunctionNameStr))
```

<a id="sym-735289"></a>

## URigVMFunctionLibrary::FindFunctionForNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMFunctionLibrary.cpp, строка 54 · function

```
URigVMLibraryNode * URigVMFunctionLibrary::FindFunctionForNode(URigVMNode * InNode) const
```

AST · строки 54–72

```
56 Если (InNode == nullptr)
58   Возвращает nullptr
61 Объявляет — UObject* Subject = InNode;
62 Цикл с условием — while (Subject->GetOuter() != this)
64   Записывает в Subject значение Subject->GetOuter()
65   Если (Subject == nullptr)
67     Возвращает nullptr
71 Возвращает Cast<URigVMLibraryNode>(Subject)
```

<a id="sym-735290"></a>

## URigVMFunctionLibrary::GetReferencesForFunction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMFunctionLibrary.cpp, строка 74 · function

```
TArray<TSoftObjectPtr<URigVMFunctionReferenceNode>> URigVMFunctionLibrary::GetReferencesForFunction(const FName & InFunctionName)
```

AST · строки 74–84

```
76 Объявляет — TArray< TSoftObjectPtr<URigVMFunctionReferenceNode> > Result;
78 Вызывает ForEachReferenceSoftPtr(InFunctionName, [&Result](TSoftObjectPtr<URigVMFunctionReferenceNode> Reference) { Result.Add(TSoftObjectPtr<URigVMFunctionReferenceNode>(Reference.GetUniqueID())); })
83 Возвращает Result
```

<a id="sym-735291"></a>

## URigVMFunctionLibrary::GetReferencesForFunction::__anon242505970102

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMFunctionLibrary.cpp, строка 79 · function

```
URigVMFunctionLibrary::GetReferencesForFunction::__anon242505970102(TSoftObjectPtr<URigVMFunctionReferenceNode> Reference)
```

Лямбда AST · строки 79–81

```
78 Захват лямбды — [&Result]
80 Вызывает Result.Add(TSoftObjectPtr<URigVMFunctionReferenceNode>(Reference.GetUniqueID()))
```

<a id="sym-735292"></a>

## URigVMFunctionLibrary::GetReferencePathsForFunction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMFunctionLibrary.cpp, строка 86 · function

```
TArray<FString> URigVMFunctionLibrary::GetReferencePathsForFunction(const FName & InFunctionName)
```

AST · строки 86–96

```
88 Объявляет — TArray< FString > Result;
90 Вызывает ForEachReferenceSoftPtr(InFunctionName, [&Result](TSoftObjectPtr<URigVMFunctionReferenceNode> Reference) { Result.Add(Reference.ToString()); })
95 Возвращает Result
```

<a id="sym-735293"></a>

## URigVMFunctionLibrary::GetReferencePathsForFunction::__anon242505970202

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMFunctionLibrary.cpp, строка 91 · function

```
URigVMFunctionLibrary::GetReferencePathsForFunction::__anon242505970202(TSoftObjectPtr<URigVMFunctionReferenceNode> Reference)
```

Лямбда AST · строки 91–93

```
90 Захват лямбды — [&Result]
92 Вызывает Result.Add(Reference.ToString())
```

<a id="sym-735294"></a>

## URigVMFunctionLibrary::ForEachReference

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMFunctionLibrary.cpp, строка 98 · function

```
void URigVMFunctionLibrary::ForEachReference(const FName & InFunctionName,TFunction<void (URigVMFunctionReferenceNode *)> PerReferenceFunction,bool bLoadIfNecessary) const
```

AST · строки 98–109

```
102 Если (URigVMLibraryNode* Function = FindFunction(InFunctionName))
104   Если (const URigVMBuildData* BuildData = URigVMBuildData::Get())
106     Вызывает BuildData->ForEachFunctionReference(Function->GetFunctionIdentifier(),PerReferenceFunction, bLoadIfNecessary)
```

<a id="sym-735295"></a>

## URigVMFunctionLibrary::ForEachReferenceSoftPtr

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMFunctionLibrary.cpp, строка 111 · function

```
void URigVMFunctionLibrary::ForEachReferenceSoftPtr(const FName & InFunctionName,TFunction<void (TSoftObjectPtr<URigVMFunctionReferenceNode>)> PerReferenceFunction) const
```

AST · строки 111–121

```
114 Если (URigVMLibraryNode* Function = FindFunction(InFunctionName))
116   Если (const URigVMBuildData* BuildData = URigVMBuildData::Get())
118     Вызывает BuildData->ForEachFunctionReferenceSoftPtr(Function->GetFunctionIdentifier(), PerReferenceFunction)
```

<a id="sym-735296"></a>

## URigVMFunctionLibrary::FindPreviouslyLocalizedFunction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMFunctionLibrary.cpp, строка 123 · function

```
URigVMLibraryNode * URigVMFunctionLibrary::FindPreviouslyLocalizedFunction(FRigVMGraphFunctionIdentifier InFunctionToLocalize)
```

AST · строки 123–160

```
125 Объявляет — const FString& PathName = InFunctionToLocalize.GetLibraryNodePath();
126 Если (!LocalizedFunctions.Contains((PathName)))
128   Возвращает nullptr
131 Объявляет — FRigVMGraphFunctionData* FunctionData = FRigVMGraphFunctionData::FindFunctionData(InFunctionToLocalize);
132 Если (!FunctionData)
134   Возвращает nullptr
136 Объявляет — FRigVMGraphFunctionHeader& Header = FunctionData->Header;
138 Объявляет — URigVMLibraryNode* LocalizedFunction = LocalizedFunctions.FindChecked(PathName);
141 Если (LocalizedFunction->GetPins().Num() != Header.Arguments.Num())
143   Возвращает nullptr
145 Цикл — for(int32 PinIndex=0; PinIndex < Header.Arguments.Num(); PinIndex++)
147   Объявляет — FRigVMGraphFunctionArgument& Argument = Header.Arguments[PinIndex];
148   Объявляет — URigVMPin* Pin = LocalizedFunction->GetPins()[PinIndex];
150   Если ((Argument.Name != Pin->GetFName()) || (Argument.CPPType.ToString() != Pin->GetCPPType()) || (Argument.CPPTypeObject != Pin->GetCPPTypeObject()) || (Argument.bIsArray != Pin->IsArray()))
155     Возвращает nullptr
159 Возвращает LocalizedFunction
```

<a id="sym-735297"></a>

## URigVMFunctionLibrary::GetFunctionHostObjectPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMFunctionLibrary.cpp, строка 162 · function

```
const FSoftObjectPath URigVMFunctionLibrary::GetFunctionHostObjectPath() const
```

AST · строки 162–169

```
164 Если (GetFunctionHostObjectPathDelegate.IsBound())
166   Возвращает GetFunctionHostObjectPathDelegate.Execute()
168 Возвращает FSoftObjectPath()
```

<a id="sym-735298"></a>

## URigVMFunctionLibrary::GetFunctionVariant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMFunctionLibrary.cpp, строка 171 · function

```
const FRigVMVariant * URigVMFunctionLibrary::GetFunctionVariant(const FName & InFunctionName) const
```

AST · строки 171–174

```
173 Возвращает const_cast<URigVMFunctionLibrary*>(this)->GetFunctionVariant(InFunctionName)
```

<a id="sym-735299"></a>

## URigVMFunctionLibrary::GetFunctionVariant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMFunctionLibrary.cpp, строка 176 · function

```
FRigVMVariant * URigVMFunctionLibrary::GetFunctionVariant(const FName & InFunctionName)
```

Возвращает результат FunctionToVariant.Find с аргументами InFunctionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает FunctionToVariant.Find(InFunctionName)
```

<a id="sym-735300"></a>

## URigVMGraph::URigVMGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 25 · function

```
URigVMGraph::URigVMGraph()
```

AST · строки 25–33

```
26 Инициализирует — : DiagnosticsAST(nullptr) , RuntimeAST(nullptr) , bEditable(true) , SchemaClass(nullptr) , bSectionsEnabled(false)
32 Вызывает SetExecuteContextStruct(FRigVMExecuteContext::StaticStruct())
```

<a id="sym-735301"></a>

## URigVMGraph::PostLoad

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 35 · function

```
void URigVMGraph::PostLoad()
```

AST · строки 35–89

```
37 Вызывает Super::PostLoad()
39 Вызывает Nodes.Remove(nullptr)
40 Вызывает Links.Remove(nullptr)
45 Перебор — for (URigVMNode* Node : Nodes)
47   Вызывает Node->Pins.Remove(nullptr)
48   Вызывает Node->OrphanedPins.Remove(nullptr)
50   Перебор — for (const TObjectPtr<URigVMPin>& Pin : Node->Pins)
52     Вызывает Pin->ConditionalPostLoad()
54   Перебор — for (const TObjectPtr<URigVMPin>& OrphanedPin : Node->OrphanedPins)
56     Вызывает OrphanedPin->ConditionalPostLoad()
59   Вызывает Node->ConditionalPostLoad()
63 Объявляет — TArray<URigVMLink*> UnresolvableLinks;
64 Перебор — for(URigVMLink* Link : Links)
66   Объявляет — URigVMPin* SourcePin = Link->GetSourcePin();
67   Объявляет — URigVMPin* TargetPin = Link->GetTargetPin();
71   Если (SourcePin == nullptr || TargetPin == nullptr)
73     Объявляет — static constexpr TCHAR Format[] = TEXT("Cannot add link %s in package %s. Removing it.");
74     Вызывает UE_LOG(LogRigVMDeveloper, Warning, Format, *Link->GetPinPathRepresentation(), *GetPackage()->GetPathName())
75     Вызывает UnresolvableLinks.Add(Link)
76     Переходит к следующей итерации — continue;
79   Вызывает SourcePin->Links.AddUnique(Link)
80   Вызывает TargetPin->Links.AddUnique(Link)
83 Перебор — for (URigVMLink* UnresolvableLink : UnresolvableLinks)
85   Вызывает Links.Remove(UnresolvableLink)
88 Вызывает SetupScribbleGraph()
```

<a id="sym-735302"></a>

## URigVMGraph::GetNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 91 · function

```
const TArray<URigVMNode * > & URigVMGraph::GetNodes() const
```

Границы Ctags · строки 91–94

```
93 Возвращает Nodes
```

<a id="sym-735303"></a>

## URigVMGraph::GetLinks

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 96 · function

```
const TArray<URigVMLink * > & URigVMGraph::GetLinks() const
```

Границы Ctags · строки 96–99

```
98 Возвращает Links
```

<a id="sym-735304"></a>

## URigVMGraph::ContainsLink

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 101 · function

```
bool URigVMGraph::ContainsLink(const FString & InPinPathRepresentation) const
```

AST · строки 101–104

```
103 Возвращает FindLink(InPinPathRepresentation) != nullptr
```

<a id="sym-735305"></a>

## URigVMGraph::GetContainedGraphs

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 106 · function

```
TArray<URigVMGraph * > URigVMGraph::GetContainedGraphs(bool bRecursive) const
```

AST · строки 106–124

```
108 Объявляет — TArray<URigVMGraph*> Graphs;
109 Перебор — for (URigVMNode* Node : GetNodes())
111   Если (const URigVMCollapseNode* CollapseNode = Cast<URigVMCollapseNode>(Node))
113     Если (ensure(CollapseNode->GetContainedGraph()))
115       Вызывает Graphs.AddUnique(CollapseNode->GetContainedGraph())
116       Если (bRecursive)
118         Вызывает Graphs.Append(CollapseNode->GetContainedGraph()->GetContainedGraphs(true))
123 Возвращает Graphs
```

<a id="sym-735306"></a>

## URigVMGraph::GetParentGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 126 · function

```
URigVMGraph * URigVMGraph::GetParentGraph() const
```

AST · строки 126–133

```
128 Если (URigVMCollapseNode* CollapseNode = Cast<URigVMCollapseNode>(GetOuter()))
130   Возвращает CollapseNode->GetGraph()
132 Возвращает nullptr
```

<a id="sym-735307"></a>

## URigVMGraph::GetRootGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 135 · function

```
URigVMGraph * URigVMGraph::GetRootGraph() const
```

AST · строки 135–142

```
137 Если (URigVMGraph* ParentGraph = GetParentGraph())
139   Возвращает ParentGraph->GetRootGraph()
141 Возвращает (URigVMGraph*)this
```

<a id="sym-735308"></a>

## URigVMGraph::GetGraphDepth

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 144 · function

```
int32 URigVMGraph::GetGraphDepth() const
```

AST · строки 144–151

```
146 Если (const URigVMGraph* ParentGraph = GetParentGraph())
148   Возвращает ParentGraph->GetGraphDepth() + 1
150 Возвращает 0
```

<a id="sym-735309"></a>

## URigVMGraph::IsRootGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 153 · function

```
bool URigVMGraph::IsRootGraph() const
```

AST · строки 153–156

```
155 Возвращает GetRootGraph() == this
```

<a id="sym-735310"></a>

## URigVMGraph::GetEntryNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 158 · function

```
URigVMFunctionEntryNode * URigVMGraph::GetEntryNode() const
```

AST · строки 158–168

```
160 Перебор — for (URigVMNode* Node : Nodes)
162   Если (URigVMFunctionEntryNode* EntryNode = Cast<URigVMFunctionEntryNode>(Node))
164     Возвращает EntryNode
167 Возвращает nullptr
```

<a id="sym-735311"></a>

## URigVMGraph::GetReturnNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 170 · function

```
URigVMFunctionReturnNode * URigVMGraph::GetReturnNode() const
```

AST · строки 170–180

```
172 Перебор — for (URigVMNode* Node : Nodes)
174   Если (URigVMFunctionReturnNode* ReturnNode = Cast<URigVMFunctionReturnNode>(Node))
176     Возвращает ReturnNode
179 Возвращает nullptr
```

<a id="sym-735312"></a>

## URigVMGraph::GetEventNames

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 182 · function

```
TArray<FName> URigVMGraph::GetEventNames() const
```

AST · строки 182–205

```
184 Объявляет — TArray<FName> EventNames;
186 Если (!IsTopLevelGraph())
188   Возвращает EventNames
191 Если (IsA<URigVMFunctionLibrary>())
193   Возвращает EventNames
196 Перебор — for (const URigVMNode* Node : Nodes)
198   Если (Node->IsEvent())
200     Вызывает EventNames.Add(Node->GetEventName())
204 Возвращает EventNames
```

<a id="sym-735313"></a>

## URigVMGraph::GetVariableDescriptions

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 207 · function

```
TArray<FRigVMGraphVariableDescription> URigVMGraph::GetVariableDescriptions() const
```

AST · строки 207–218

```
209 Объявляет — TArray<FRigVMGraphVariableDescription> Variables;
210 Перебор — for (URigVMNode* Node : Nodes)
212   Если (URigVMVariableNode* VariableNode = Cast<URigVMVariableNode>(Node))
214     Вызывает Variables.AddUnique(VariableNode->GetVariableDescription())
217 Возвращает Variables
```

<a id="sym-735314"></a>

## URigVMGraph::GetNodePath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 220 · function

```
FString URigVMGraph::GetNodePath() const
```

AST · строки 220–229

```
222 Если (URigVMCollapseNode* CollapseNode = Cast<URigVMCollapseNode>(GetOuter()))
224   Возвращает CollapseNode->GetNodePath(true /* recursive */)
227 Объявляет — static constexpr TCHAR NodePathFormat[] = TEXT("%s::");
228 Возвращает FString::Printf(NodePathFormat, *GetName())
```

<a id="sym-735315"></a>

## URigVMGraph::GetGraphName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 231 · function

```
FString URigVMGraph::GetGraphName() const
```

AST · строки 231–238

```
233 Если (URigVMCollapseNode* CollapseNode = Cast<URigVMCollapseNode>(GetOuter()))
235   Возвращает CollapseNode->GetNodePath(false /* recursive */)
237 Возвращает GetName()
```

<a id="sym-735316"></a>

## URigVMGraph::FindNodeByName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 240 · function

```
URigVMNode * URigVMGraph::FindNodeByName(const FName & InNodeName) const
```

AST · строки 240–255

```
242 Перебор — for (URigVMNode* Node : Nodes)
244   Если (Node == nullptr)
246     Переходит к следующей итерации — continue;
249   Если (Node->GetFName() == InNodeName)
251     Возвращает Node
254 Возвращает nullptr
```

<a id="sym-735317"></a>

## URigVMGraph::FindNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 257 · function

```
URigVMNode * URigVMGraph::FindNode(const FString & InNodePath) const
```

AST · строки 257–297

```
259 Если (InNodePath.IsEmpty())
261   Возвращает nullptr
264 Объявляет — FString Path = InNodePath;
266 Если (IsRootGraph())
268   Объявляет — const FString MyNodePath = GetNodePath();
269   Если (Path.StartsWith(MyNodePath))
271     Вызывает Path.RightChopInline(MyNodePath.Len() + 1)
275 Объявляет — FString Left = Path, Right;
276 Вызывает URigVMNode::SplitNodePathAtStart(Path, Left, Right)
278 Если (Right.IsEmpty())
280   Возвращает FindNodeByName(*Left)
283 Если (URigVMCollapseNode* CollapseNode = Cast< URigVMCollapseNode>(FindNodeByName(*Left)))
285   Если (const URigVMGraph* ContainedGraph = CollapseNode->GetContainedGraph())
287     Возвращает ContainedGraph->FindNode(Right)
289   Иначе
291     Объявляет — static constexpr TCHAR Format[] = TEXT("Collapse Node '%s' does not contain a subgraph.");
292     Вызывает UE_LOG(LogRigVMDeveloper, Warning, Format, *CollapseNode->GetPathName())
296 Возвращает nullptr
```

<a id="sym-735318"></a>

## URigVMGraph::FindPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 299 · function

```
URigVMPin * URigVMGraph::FindPin(const FString & InPinPath) const
```

AST · строки 299–317

```
301 Объявляет — FString Left, Right;
302 Если (!URigVMPin::SplitPinPathAtStart(InPinPath, Left, Right))
304   Записывает в Left значение InPinPath
307 Объявляет — URigVMNode* Node = FindNode(Left);
308 Если (Node)
310   Если (URigVMPin* Pin = Node->FindPin(Right))
312     Возвращает Pin
316 Возвращает nullptr
```

<a id="sym-735319"></a>

## URigVMGraph::FindLink

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 319 · function

```
URigVMLink * URigVMGraph::FindLink(const FString & InLinkPinPathRepresentation) const
```

AST · строки 319–329

```
321 Перебор — for(URigVMLink* Link : Links)
323   Если (Link->GetPinPathRepresentation() == InLinkPinPathRepresentation)
325     Возвращает Link
328 Возвращает nullptr
```

<a id="sym-735320"></a>

## URigVMGraph::IsNodeSelected

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 331 · function

```
bool URigVMGraph::IsNodeSelected(const FName & InNodeName) const
```

Возвращает результат SelectedNodes.Contains с аргументами InNodeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 331–334

```
333 Возвращает SelectedNodes.Contains(InNodeName)
```

<a id="sym-735321"></a>

## URigVMGraph::GetSelectNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 336 · function

```
const TArray<FName> & URigVMGraph::GetSelectNodes() const
```

Границы Ctags · строки 336–339

```
338 Возвращает SelectedNodes
```

<a id="sym-735322"></a>

## URigVMGraph::IsNodeHighlighted

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 341 · function

```
bool URigVMGraph::IsNodeHighlighted(const FName & InNodeName) const
```

AST · строки 341–351

```
343 Перебор — for (const FRigVMGraphSection& MatchingSection : SectionsMatchingTheSelection)
345   Если (MatchingSection.ContainsNode(InNodeName))
347     Возвращает true
350 Возвращает false
```

<a id="sym-735323"></a>

## URigVMGraph::IsTopLevelGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 353 · function

```
bool URigVMGraph::IsTopLevelGraph() const
```

AST · строки 353–360

```
355 Если (GetOuter()->IsA<URigVMLibraryNode>())
357   Возвращает false
359 Возвращает true
```

<a id="sym-735324"></a>

## URigVMGraph::GetDefaultFunctionLibrary

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 362 · function

```
URigVMFunctionLibrary * URigVMGraph::GetDefaultFunctionLibrary() const
```

AST · строки 362–377

```
364 Если (DefaultFunctionLibraryPtr.IsValid())
366   Возвращает CastChecked<URigVMFunctionLibrary>(DefaultFunctionLibraryPtr.Get())
369 Если (URigVMLibraryNode* OuterLibraryNode = Cast<URigVMLibraryNode>(GetOuter()))
371   Если (URigVMGraph* OuterGraph = OuterLibraryNode->GetGraph())
373     Возвращает OuterGraph->GetDefaultFunctionLibrary()
376 Возвращает nullptr
```

<a id="sym-735325"></a>

## URigVMGraph::SetDefaultFunctionLibrary

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 379 · function

```
void URigVMGraph::SetDefaultFunctionLibrary(URigVMFunctionLibrary * InFunctionLibrary)
```

Выполняет присваивание DefaultFunctionLibraryPtr из InFunctionLibrary. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 379–382

```
381 Записывает в DefaultFunctionLibraryPtr значение InFunctionLibrary
```

<a id="sym-735326"></a>

## URigVMGraph::GetExternalVariables

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 384 · function

```
TArray<FRigVMExternalVariable> URigVMGraph::GetExternalVariables() const
```

AST · строки 384–417

```
386 Объявляет — TArray<FRigVMExternalVariable> Variables;
388 Перебор — for(const URigVMNode* Node : GetNodes())
390   Если (const URigVMFunctionReferenceNode* FunctionReferenceNode = Cast<URigVMFunctionReferenceNode>(Node))
392     Объявляет — const TArray<FRigVMExternalVariable> FuncRefVariables = FunctionReferenceNode->GetExternalVariables();
393     Перебор — for(const FRigVMExternalVariable& FuncRefVariable : FuncRefVariables)
395       Вызывает FRigVMExternalVariable::MergeExternalVariable(Variables, FuncRefVariable)
398   Иначе
398     Если (const URigVMCollapseNode* CollapseNode = Cast<URigVMCollapseNode>(Node))
400       Объявляет — const TArray<FRigVMExternalVariable> ContainedVariables = CollapseNode->GetExternalVariables();
401       Перебор — for(const FRigVMExternalVariable& ContainedVariable : ContainedVariables)
403         Вызывает FRigVMExternalVariable::MergeExternalVariable(Variables, ContainedVariable)
406     Иначе
406       Если (const URigVMVariableNode* VariableNode = Cast<URigVMVariableNode>(Node))
409         Если (VariableNode->IsExternalVariable())
411           Вызывает FRigVMExternalVariable::MergeExternalVariable(Variables, VariableNode->GetVariableDescription().ToExternalVariable())
416 Возвращает Variables
```

<a id="sym-735327"></a>

## URigVMGraph::GetLocalVariables

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 419 · function

```
TArray<FRigVMGraphVariableDescription> URigVMGraph::GetLocalVariables(bool bIncludeInputArguments) const
```

AST · строки 419–430

```
421 Если (bIncludeInputArguments)
423   Объявляет — TArray<FRigVMGraphVariableDescription> Variables;
424   Вызывает Variables.Append(GetInputArguments())
425   Вызывает Variables.Append(LocalVariables)
426   Возвращает Variables
429 Возвращает LocalVariables
```

<a id="sym-735328"></a>

## URigVMGraph::GetInputArguments

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 432 · function

```
TArray<FRigVMGraphVariableDescription> URigVMGraph::GetInputArguments() const
```

AST · строки 432–466

```
434 Объявляет — TArray<FRigVMGraphVariableDescription> Inputs;
435 Если (URigVMFunctionEntryNode* EntryNode = GetEntryNode())
437   Перебор — for (URigVMPin* Pin : EntryNode->GetPins())
439     Если (Pin->IsExecuteContext())
441       Переходит к следующей итерации — continue;
443     Если (Pin->IsDefinedAsInputVariable())
445       Переходит к следующей итерации — continue;
447     Объявляет — FRigVMGraphVariableDescription Description;
448     Если (const URigVMPin* ReferencedPin = EntryNode->FindReferencedPin(Pin))
450       Если (const URigVMCollapseNode* CollapseNode = EntryNode->FindReferencedNode())
452         Записывает в Description.Guid значение CollapseNode->FindPinGuid(ReferencedPin)
455     Записывает в Description.Name значение Pin->GetFName()
456     Записывает в Description.CPPType значение Pin->GetCPPType()
457     Записывает в Description.CPPTypeObject значение Pin->GetCPPTypeObject()
458     Если (Description.CPPTypeObject)
460       Записывает в Description.CPPTypeObjectPath значение *Description.CPPTypeObject->GetPathName()
462     Вызывает Inputs.Add(Description)
465 Возвращает Inputs
```

<a id="sym-735329"></a>

## URigVMGraph::GetOutputArguments

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 468 · function

```
TArray<FRigVMGraphVariableDescription> URigVMGraph::GetOutputArguments() const
```

AST · строки 468–491

```
470 Объявляет — TArray<FRigVMGraphVariableDescription> Outputs;
471 Если (URigVMFunctionReturnNode* ReturnNode = GetReturnNode())
473   Перебор — for (URigVMPin* Pin : ReturnNode->GetPins())
475     Если (Pin->IsExecuteContext())
477       Переходит к следующей итерации — continue;
479     Объявляет — FRigVMGraphVariableDescription Description;
480     Записывает в Description.Name значение Pin->GetFName()
481     Записывает в Description.CPPType значение Pin->GetCPPType()
482     Записывает в Description.CPPTypeObject значение Pin->GetCPPTypeObject()
483     Если (Description.CPPTypeObject)
485       Записывает в Description.CPPTypeObjectPath значение *Description.CPPTypeObject->GetPathName()
487     Вызывает Outputs.Add(Description)
490 Возвращает Outputs
```

<a id="sym-735330"></a>

## URigVMGraph::GetInputVariables

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 493 · function

```
TArray<FRigVMGraphVariableDescription> URigVMGraph::GetInputVariables() const
```

AST · строки 493–508

```
495 Объявляет — TArray<FRigVMGraphVariableDescription> InputVariables;
496 Если (URigVMFunctionEntryNode* EntryNode = GetEntryNode())
498   Перебор — for (URigVMPin* Pin : EntryNode->GetPins())
500     Если (!Pin->IsDefinedAsInputVariable())
502       Переходит к следующей итерации — continue;
504     Вызывает InputVariables.Add(Pin->GetInputVariableDescription())
507 Возвращает InputVariables
```

<a id="sym-735331"></a>

## URigVMGraph::GetSchema

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 510 · function

```
URigVMSchema * URigVMGraph::GetSchema() const
```

AST · строки 510–513

```
512 Возвращает SchemaClass ? SchemaClass->GetDefaultObject<URigVMSchema>() : nullptr
```

<a id="sym-735332"></a>

## URigVMGraph::SetSchemaClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 515 · function

```
void URigVMGraph::SetSchemaClass(TSubclassOf<URigVMSchema> InSchemaClass)
```

Выполняет присваивание SchemaClass из InSchemaClass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 515–518

```
517 Записывает в SchemaClass значение InSchemaClass
```

<a id="sym-735333"></a>

## URigVMGraph::OnModified

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 520 · function

```
FRigVMGraphModifiedEvent & URigVMGraph::OnModified()
```

Границы Ctags · строки 520–523

```
522 Возвращает ModifiedEvent
```

<a id="sym-735334"></a>

## URigVMGraph::SetExecuteContextStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 525 · function

```
void URigVMGraph::SetExecuteContextStruct(UScriptStruct * InExecuteContextStruct)
```

AST · строки 525–530

```
527 Вызывает check(InExecuteContextStruct)
528 Вызывает ensure(InExecuteContextStruct->IsChildOf(FRigVMExecuteContext::StaticStruct()))
529 Записывает в ExecuteContextStruct значение InExecuteContextStruct
```

<a id="sym-735335"></a>

## URigVMGraph::GetExecuteContextStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 532 · function

```
UScriptStruct * URigVMGraph::GetExecuteContextStruct() const
```

AST · строки 532–539

```
534 Если (URigVMGraph* RootGraph = GetRootGraph())
536   Возвращает RootGraph->ExecuteContextStruct.Get()
538 Возвращает nullptr
```

<a id="sym-735336"></a>

## URigVMGraph::GetMatchingSections

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 541 · function

```
TArray<FRigVMGraphSection> URigVMGraph::GetMatchingSections(const FRigVMGraphSection & InSection) const
```

AST · строки 541–552

```
543 Объявляет — TArray<FRigVMGraphSection> Matches;
544 Перебор — for (const FRigVMGraphSection& Match : SectionsMatchingTheSelection)
546   Если (Match.Hash == InSection.Hash)
548     Вызывает Matches.Add(Match)
551 Возвращает Matches
```

<a id="sym-735337"></a>

## URigVMGraph::UpdateSections

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 554 · function

```
void URigVMGraph::UpdateSections(bool bForce)
```

AST · строки 554–581

```
556 Вызывает SelectedSections.Reset()
557 Вызывает SectionsMatchingTheSelection.Reset()
559 Если (SelectedNodes.IsEmpty())
561   Завершает вызов без значения
564 Если (!AreSectionsEnabled() && !bForce)
566   Завершает вызов без значения
569 Записывает в SelectedSections значение FRigVMGraphSection::GetSectionsFromSelection(this)
571 Объявляет — TArray<URigVMNode*> AvailableNodes = Nodes;
572 Вызывает AvailableNodes.RemoveAll([this]( const URigVMNode* Node) -> bool { return SelectedNodes.Contains(Node->GetFName()) || !FRigVMGraphSection::IsValidNode(Node); })
577 Перебор — for (const FRigVMGraphSection& SelectedSection : SelectedSections)
579   Вызывает SectionsMatchingTheSelection.Append(SelectedSection.FindMatches(AvailableNodes))
```

<a id="sym-735338"></a>

## URigVMGraph::UpdateSections::__anon5c15eaae0102

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 573 · function

```
bool URigVMGraph::UpdateSections::__anon5c15eaae0102( const URigVMNode* Node)
```

Лямбда AST · строки 573–575

```
572 Захват лямбды — [this]
574 Возвращает SelectedNodes.Contains(Node->GetFName()) || !FRigVMGraphSection::IsValidNode(Node)
```

<a id="sym-735339"></a>

## URigVMGraph::Notify

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 583 · function

```
void URigVMGraph::Notify(ERigVMGraphNotifType InNotifType,UObject * InSubject)
```

Передаёт управление ModifiedEvent.Broadcast с аргументами InNotifType, this, InSubject. Сам вызов записан как отдельная инструкция.

AST · строки 583–586

```
585 Вызывает ModifiedEvent.Broadcast(InNotifType, this, InSubject)
```

<a id="sym-735340"></a>

## URigVMGraph::GetDiagnosticsAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 588 · function

```
TSharedPtr<FRigVMParserAST> URigVMGraph::GetDiagnosticsAST(bool bForceRefresh,TArray<URigVMLink * > InLinksToSkip)
```

AST · строки 588–618

```
591 Если (!bForceRefresh && DiagnosticsAST.IsValid())
593   Объявляет — const TArray<URigVMLink*> PreviousLinksToSkip = DiagnosticsAST->GetSettings().LinksToSkip;
594   Если (PreviousLinksToSkip.Num() < InLinksToSkip.Num())
596     Записывает в bForceRefresh значение true
598   Иначе
600     Цикл — for (int32 LinkIndex = 0; LinkIndex < InLinksToSkip.Num(); LinkIndex++)
602       Если (PreviousLinksToSkip[LinkIndex] != InLinksToSkip[LinkIndex])
604         Записывает в bForceRefresh значение true
605         Выходит из ближайшего цикла или switch — break;
611 Если (DiagnosticsAST == nullptr || bForceRefresh)
613   Объявляет — FRigVMParserASTSettings Settings = FRigVMParserASTSettings::Fast();
614   Записывает в Settings.LinksToSkip значение InLinksToSkip
615   Записывает в DiagnosticsAST значение MakeShareable(new FRigVMParserAST({this}, nullptr, Settings))
617 Возвращает DiagnosticsAST
```

<a id="sym-735341"></a>

## URigVMGraph::GetRuntimeAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 620 · function

```
TSharedPtr<FRigVMParserAST> URigVMGraph::GetRuntimeAST(const FRigVMParserASTSettings & InSettings,bool bForceRefresh)
```

AST · строки 620–627

```
622 Если (RuntimeAST == nullptr || bForceRefresh)
624   Записывает в RuntimeAST значение MakeShareable(new FRigVMParserAST({this}, nullptr, InSettings))
626 Возвращает RuntimeAST
```

<a id="sym-735342"></a>

## URigVMGraph::ClearAST

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 629 · function

```
void URigVMGraph::ClearAST(bool bClearDiagnostics,bool bClearRuntime)
```

AST · строки 629–639

```
631 Если (bClearDiagnostics)
633   Вызывает DiagnosticsAST.Reset()
635 Если (bClearRuntime)
637   Вызывает RuntimeAST.Reset()
```

<a id="sym-735343"></a>

## URigVMGraph::GetStructureHash

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 641 · function

```
uint32 URigVMGraph::GetStructureHash() const
```

AST · строки 641–650

```
643 Объявляет — uint32 Hash = GetTypeHash(GetName());
644 Перебор — for(const URigVMNode* Node : Nodes)
646   Объявляет — const uint32 NodeHash = Node->GetStructureHash();
647   Записывает в Hash значение HashCombine(Hash, NodeHash)
649 Возвращает Hash
```

<a id="sym-735344"></a>

## URigVMGraph::PreSave

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 652 · function

```
void URigVMGraph::PreSave(FObjectPreSaveContext SaveContext)
```

AST · строки 652–659

```
654 Вызывает UObject::PreSave(SaveContext)
658 Записывает в LastStructureHash значение GetStructureHash()
```

<a id="sym-735345"></a>

## URigVMGraph::AreSectionsEnabled

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 661 · function

```
bool URigVMGraph::AreSectionsEnabled() const
```

AST · строки 661–674

```
663 Ветка препроцессора — #if WITH_EDITOR
664   Если (const IRigVMClientHost* ClientHost = GetImplementingOuter<IRigVMClientHost>())
666     Объявляет — const URigVMEditorSettings* Settings = GetDefault<URigVMEditorSettings>(ClientHost->GetRigVMEditorSettingsClass());
667     Если (Settings && Settings->bHighlightSimilarNodes)
669       Возвращает true
673 Возвращает bSectionsEnabled
```

<a id="sym-735346"></a>

## URigVMGraph::IsNameAvailable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 676 · function

```
bool URigVMGraph::IsNameAvailable(const FString & InName) const
```

AST · строки 676–686

```
678 Перебор — for (const URigVMNode* Node : Nodes)
680   Если (Node->GetName() == InName)
682     Возвращает false
685 Возвращает true
```

<a id="sym-735347"></a>

## URigVMGraph::IsNameAvailable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 688 · function

```
bool URigVMGraph::IsNameAvailable(FName InName) const
```

AST · строки 688–698

```
690 Перебор — for (const URigVMNode* Node : Nodes)
692   Если (Node->GetFName() == InName)
694     Возвращает false
697 Возвращает true
```

<a id="sym-735348"></a>

## URigVMGraph::SetupScribbleGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 700 · function

```
TSharedPtr<FScribbleGraphData> URigVMGraph::SetupScribbleGraph(bool bCreateIfMissing)
```

AST · строки 700–762

```
702 Если (!ScribbleGraph.IsValid())
704   Если (bCreateIfMissing)
706     Вызывает Modify()
707     Операция — (void)ScribbleGraph.GetOrCreateDataPtr()
709   Иначе
711     Возвращает nullptr
715 Объявляет — TSharedPtr<FScribbleGraphData> Graph = ScribbleGraph.GetDataPtr();
716 Если (!Graph.IsValid())
718   Возвращает nullptr
721 Вызывает Graph->OnModify().Clear()
723 Объявляет — TWeakObjectPtr<URigVMGraph> WeakThis = this;
724 Вызывает Graph->OnModify().AddLambda([WeakThis]() { if (!WeakThis.IsValid()) { return; } WeakThis->Modify(); })
733 Вызывает Graph->OnGetCurrentAnchor().BindLambda([WeakThis]() -> FName { if (!WeakThis.IsValid()) { return NAME_None; } const TArray<FName> SelectedNodes = WeakThis->GetSelectNodes(); if (SelectedNodes.IsEmpty()) { return NAME_None; } return SelectedNodes[0]; })
747 Вызывает Graph->OnResolveAnchor().BindLambda([WeakThis](const FName& InNodeName) -> TOptional<FVector2f> { if (!WeakThis.IsValid()) { return {}; } const URigVMNode* Node = WeakThis->FindNodeByName(InNodeName); if (!Node) { return {}; } return FVector2f(Node->GetPosition()); })
761 Возвращает Graph
```

<a id="sym-735349"></a>

## URigVMGraph::SetupScribbleGraph::__anon5c15eaae0202

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 725 · function

```
URigVMGraph::SetupScribbleGraph::__anon5c15eaae0202()
```

Лямбда AST · строки 725–731

```
724 Захват лямбды — [WeakThis]
726 Если (!WeakThis.IsValid())
728   Завершает вызов без значения
730 Вызывает WeakThis->Modify()
```

<a id="sym-735350"></a>

## URigVMGraph::SetupScribbleGraph::__anon5c15eaae0302

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 734 · function

```
FName URigVMGraph::SetupScribbleGraph::__anon5c15eaae0302()
```

Лямбда AST · строки 734–745

```
733 Захват лямбды — [WeakThis]
735 Если (!WeakThis.IsValid())
737   Возвращает NAME_None
739 Объявляет — const TArray<FName> SelectedNodes = WeakThis->GetSelectNodes();
740 Если (SelectedNodes.IsEmpty())
742   Возвращает NAME_None
744 Возвращает SelectedNodes[0]
```

<a id="sym-735351"></a>

## URigVMGraph::SetupScribbleGraph::__anon5c15eaae0402

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 748 · function

```
TOptional<FVector2f> URigVMGraph::SetupScribbleGraph::__anon5c15eaae0402(const FName& InNodeName)
```

Лямбда AST · строки 748–759

```
747 Захват лямбды — [WeakThis]
749 Если (!WeakThis.IsValid())
751   Возвращает {}
753 Объявляет — const URigVMNode* Node = WeakThis->FindNodeByName(InNodeName);
754 Если (!Node)
756   Возвращает {}
758 Возвращает FVector2f(Node->GetPosition())
```

<a id="sym-735352"></a>

## URigVMGraph::PrepareCycleChecking

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 764 · function

```
void URigVMGraph::PrepareCycleChecking(URigVMPin * InPin,bool bAsInput)
```

AST · строки 764–789

```
766 Объявляет — TArray<URigVMLink*> LinksToSkip;
767 Если (InPin)
769   Записывает в LinksToSkip значение InPin->GetLinks()
773   Если (InPin->IsExecuteContext() && InPin->GetDirection() == ERigVMPinDirection::Output)
775     Перебор — for(const URigVMPin* OtherPin : InPin->GetNode()->GetPins())
777       Если (OtherPin != InPin)
779         Если (OtherPin->IsExecuteContext() && OtherPin->GetDirection() == ERigVMPinDirection::Output)
781           Вызывает LinksToSkip.Append(OtherPin->GetLinks())
788 Вызывает GetDiagnosticsAST(false, LinksToSkip)->PrepareCycleChecking(InPin)
```

<a id="sym-735353"></a>

## __anon5c15eaae0511::AreNodesLinked

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 793 · function

```
bool __anon5c15eaae0511::AreNodesLinked(const URigVMNode * InNodeToGetLinksFrom,const URigVMNode * InNodeToCheck,TSet<URigVMNode * > & OutNodes,const bool bSource)
```

AST · строки 793–817

```
795 Объявляет — const TArray<URigVMLink*> RigVMLinks = InNodeToGetLinksFrom->GetLinks();
796 Перебор — for (const URigVMLink* Link: RigVMLinks)
798   Объявляет — const URigVMPin* Pin = bSource ? Link->GetSourcePin() : Link->GetTargetPin();
799   Если (URigVMNode* Node = Pin ? Pin->GetNode() : nullptr)
801     Если (Node != InNodeToGetLinksFrom && !OutNodes.Contains(Node))
803       Если (Node == InNodeToCheck)
805         Возвращает true
807       Вызывает OutNodes.Add(Node)
809       Если (AreNodesLinked(Node, InNodeToCheck, OutNodes, bSource))
811         Возвращает true
816 Возвращает false
```

<a id="sym-735354"></a>

## __anon5c15eaae0511::AreNodesGoingToCycle

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 819 · function

```
bool __anon5c15eaae0511::AreNodesGoingToCycle(const URigVMNode * InSourceNode,const URigVMNode * InTargetNode)
```

AST · строки 819–837

```
821 Объявляет — TSet<URigVMNode*> CheckedNodes;
823 Объявляет — const bool bIsTargetAlreadyASource = AreNodesLinked(InSourceNode, InTargetNode, CheckedNodes, true);
824 Если (bIsTargetAlreadyASource)
826   Возвращает true
829 Вызывает CheckedNodes.Reset()
830 Объявляет — const bool bIsSourceAlreadyATarget = AreNodesLinked(InTargetNode, InSourceNode, CheckedNodes, false);
831 Если (bIsSourceAlreadyATarget)
833   Возвращает true
836 Возвращает false
```

<a id="sym-735355"></a>

## __anon5c15eaae0511::AreNodesAlreadyConnected

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 839 · function

```
bool __anon5c15eaae0511::AreNodesAlreadyConnected(const URigVMNode * InSourceNode,const URigVMNode * InTargetNode)
```

AST · строки 839–857

```
841 Объявляет — TSet<URigVMNode*> CheckedNodes;
843 Объявляет — const bool bIsTargetAlreadyATarget = AreNodesLinked(InSourceNode, InTargetNode, CheckedNodes, false);
844 Если (bIsTargetAlreadyATarget)
846   Возвращает true
849 Вызывает CheckedNodes.Reset()
850 Объявляет — const bool bIsSourceAlreadyASource = AreNodesLinked(InTargetNode, InSourceNode, CheckedNodes, true);
851 Если (bIsSourceAlreadyASource)
853   Возвращает true
856 Возвращает false
```

<a id="sym-735356"></a>

## URigVMGraph::CanLink

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraph.cpp, строка 860 · function

```
bool URigVMGraph::CanLink(URigVMPin * InSourcePin,URigVMPin * InTargetPin,FString * OutFailureReason,const FRigVMByteCode * InByteCode,ERigVMPinDirection InUserLinkDirection,bool bEnableTypeCasting)
```

AST · строки 860–926

```
862 Если (!URigVMPin::CanLink(InSourcePin, InTargetPin, OutFailureReason, InByteCode, InUserLinkDirection, false, bEnableTypeCasting))
864   Возвращает false
867 Объявляет — const URigVMNode* SourceNode = InSourcePin->GetNode();
868 Объявляет — const URigVMNode* TargetNode = InTargetPin->GetNode();
872 Если (AreNodesGoingToCycle(SourceNode, TargetNode))
874   Если (OutFailureReason)
876     Записывает в *OutFailureReason значение TEXT("Cycles are not allowed.")
878   Возвращает false
888 Если (const URigVMUnitNode* TargetUnitNode = Cast<URigVMUnitNode>(TargetNode))
890   Объявляет — const UScriptStruct* TargetStruct = TargetUnitNode->GetScriptStruct();
891   Объявляет — const bool bTargetRequiresLoopScope = TargetStruct && (TargetStruct->IsChildOf(FRigVMFunction_BreakFromLoop::StaticStruct()) || TargetStruct->IsChildOf(FRigVMFunction_ContinueLoop::StaticStruct()));
895   Если (bTargetRequiresLoopScope)
897     Объявляет — const bool bSourceIsCompletedExec = InSourcePin->IsExecuteContext() && InSourcePin->GetFName() == FRigVMStruct::ForLoopCompletedPinName;
901     Объявляет — const bool bSourceIsLoopNonCompletedPin = SourceNode->IsLoopNode() && !bSourceIsCompletedExec;
904     Объявляет — const bool bSourceIsInsideLoop = bSourceIsLoopNonCompletedPin || SourceNode->IsWithinLoop();
907     Если (!bSourceIsInsideLoop)
909       Если (OutFailureReason)
911         Объявляет — const TCHAR* TargetTypeName = TargetStruct->IsChildOf(FRigVMFunction_BreakFromLoop::StaticStruct()) ? TEXT("Break From Loop") : TEXT("Continue Loop");
915         Записывает в *OutFailureReason значение FString::Printf( TEXT("%s can only be connected from inside a loop body."), TargetTypeName)
919       Возвращает false
925 Возвращает GetDiagnosticsAST()->CanLink(InSourcePin, InTargetPin, OutFailureReason)
```

<a id="sym-735357"></a>

## FRigVMGraphSectionLink::FindSourcePinSkippingReroutes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraphSection.cpp, строка 16 · function

```
URigVMPin * FRigVMGraphSectionLink::FindSourcePinSkippingReroutes(const URigVMLink * InLink)
```

AST · строки 16–39

```
18 Вызывает check(InLink)
20 Объявляет — URigVMPin* SourcePin = InLink->GetSourcePin();
21 Если (SourcePin == nullptr)
23   Возвращает nullptr
27 Цикл с условием — while (SourcePin->GetNode()->IsA<URigVMRerouteNode>())
29   Объявляет — TArray<URigVMPin*> SourcePins = SourcePin->GetLinkedSourcePins();
30   Если (SourcePins.Num() == 0)
32     Записывает в SourcePin значение nullptr
33     Выходит из ближайшего цикла или switch — break;
35   Записывает в SourcePin значение SourcePins[0]
38 Возвращает SourcePin
```

<a id="sym-735358"></a>

## FRigVMGraphSectionLink::FindTargetPinsSkippingReroutes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraphSection.cpp, строка 41 · function

```
TArray<URigVMPin * > FRigVMGraphSectionLink::FindTargetPinsSkippingReroutes(const URigVMLink * InLink)
```

AST · строки 41–64

```
43 Объявляет — TArray<URigVMPin*> AllTargetPins = {InLink->GetTargetPin()};
44 Объявляет — TArray<URigVMPin*> FilteredTargetPins;
46 Цикл — for (int32 TargetPinIndex = 0; TargetPinIndex < AllTargetPins.Num(); ++TargetPinIndex)
48   Объявляет — URigVMPin* TargetPin = AllTargetPins[TargetPinIndex];
49   Если (TargetPin == nullptr)
51     Переходит к следующей итерации — continue;
54   Если (TargetPin->GetNode()->IsA<URigVMRerouteNode>())
56     Вызывает AllTargetPins.Append(TargetPin->GetLinkedTargetPins())
57     Переходит к следующей итерации — continue;
60   Вызывает FilteredTargetPins.Add(TargetPin)
63 Возвращает FilteredTargetPins
```

<a id="sym-735359"></a>

## FRigVMGraphSectionLink::FindLinksSkippingReroutes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraphSection.cpp, строка 66 · function

```
TArray<FRigVMGraphSectionLink::FPinTuple> FRigVMGraphSectionLink::FindLinksSkippingReroutes(const URigVMNode * InNode)
```

AST · строки 66–93

```
68 Вызывает check(InNode)
69 Объявляет — const TArray<URigVMLink*> AllLinks = InNode->GetLinks();
70 Объявляет — TArray<FPinTuple> FilteredLinks;
71 Вызывает FilteredLinks.Reserve(AllLinks.Num())
73 Перебор — for (const URigVMLink* Link : AllLinks)
75   Объявляет — const URigVMPin* SourcePin = FindSourcePinSkippingReroutes(Link);
76   Если (SourcePin == nullptr)
78     Переходит к следующей итерации — continue;
81   Объявляет — const TArray<URigVMPin*> TargetPins = FindTargetPinsSkippingReroutes(Link);
82   Перебор — for (const URigVMPin* TargetPin : TargetPins)
84     Если (TargetPin == nullptr)
86       Переходит к следующей итерации — continue;
88     Вызывает FilteredLinks.Emplace(SourcePin, TargetPin)
92 Возвращает FilteredLinks
```

<a id="sym-735360"></a>

## FRigVMGraphSectionLink::FindSourceNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraphSection.cpp, строка 95 · function

```
const URigVMNode * FRigVMGraphSectionLink::FindSourceNode(const URigVMNode * InTargetNode) const
```

AST · строки 95–134

```
97 Вызывает check(InTargetNode)
99 Объявляет — const URigVMPin* TargetPin = InTargetNode->FindPin(TargetPinPath);
100 Если (TargetPin == nullptr)
102   Возвращает nullptr
105 Объявляет — const TArray<URigVMLink*>& Links = TargetPin->GetLinks();
106 Перебор — for (const URigVMLink* Link : Links)
108   Объявляет — const URigVMPin* SourcePin = FindSourcePinSkippingReroutes(Link);
109   Если (SourcePin == nullptr)
111     Переходит к следующей итерации — continue;
114   Если (SourcePin->GetSegmentPath(true) != SourcePinPath)
116     Переходит к следующей итерации — continue;
119   Объявляет — const URigVMNode* SourceNode = SourcePin->GetNode();
120   Если (SourceNode == nullptr)
122     Переходит к следующей итерации — continue;
125   Если (SourceNodeHash != FRigVMGraphSection::GetNodeHash(SourceNode))
127     Переходит к следующей итерации — continue;
130   Возвращает SourceNode
133 Возвращает nullptr
```

<a id="sym-735361"></a>

## FRigVMGraphSectionLink::FindTargetNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraphSection.cpp, строка 136 · function

```
TArray<const URigVMNode * > FRigVMGraphSectionLink::FindTargetNodes(const URigVMNode * InSourceNode) const
```

AST · строки 136–175

```
138 Вызывает check(InSourceNode)
140 Объявляет — TArray<const URigVMNode*> TargetNodes;
142 Объявляет — const URigVMPin* SourcePin = InSourceNode->FindPin(SourcePinPath);
143 Если (SourcePin == nullptr)
145   Возвращает TargetNodes
148 Объявляет — const TArray<URigVMLink*>& Links = SourcePin->GetLinks();
149 Перебор — for (const URigVMLink* Link : Links)
151   Объявляет — const TArray<URigVMPin*> TargetPins = FindTargetPinsSkippingReroutes(Link);
152   Перебор — for (const URigVMPin* TargetPin : TargetPins)
154     Если (TargetPin->GetSegmentPath(true) != TargetPinPath)
156       Переходит к следующей итерации — continue;
159     Объявляет — const URigVMNode* TargetNode = TargetPin->GetNode();
160     Если (TargetNode == nullptr)
162       Переходит к следующей итерации — continue;
165     Если (TargetNodeHash != FRigVMGraphSection::GetNodeHash(TargetNode))
167       Переходит к следующей итерации — continue;
170     Вызывает TargetNodes.Add(TargetNode)
174 Возвращает TargetNodes
```

<a id="sym-735362"></a>

## FRigVMGraphSection::FRigVMGraphSection

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraphSection.cpp, строка 177 · function

```
FRigVMGraphSection::FRigVMGraphSection()
```

AST · строки 177–180

```
178 Инициализирует — : Hash(UINT32_MAX)
179 Пустое тело функции.
```

<a id="sym-735363"></a>

## FRigVMGraphSection::FRigVMGraphSection

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraphSection.cpp, строка 182 · function

```
FRigVMGraphSection::FRigVMGraphSection(const TArray<URigVMNode * > & InNodes)
```

AST · строки 182–391

```
183 Инициализирует — : Hash(UINT32_MAX)
185 Если (InNodes.Contains(nullptr))
187   Завершает вызов без значения
190 Объявляет — TArray<URigVMNode*> SortedNodes;
191 Вызывает SortedNodes.Append(InNodes)
193 Вызывает SortedNodes.RemoveAll([](const URigVMNode* Node) -> bool { return !IsValidNode(Node); })
198 Если (SortedNodes.IsEmpty())
200   Завершает вызов без значения
203 Объявляет — const URigVMGraph* Graph = SortedNodes[0]->GetGraph();
205 Перебор — for(const URigVMNode* Node : SortedNodes)
207   Если (Node->GetGraph() != Graph)
209     Вызывает UE_LOGF(LogRigVM, Error, "Provided nodes are not on the same graph.")
210     Вызывает Reset()
211     Завершает вызов без значения
216 Объявляет — TArray<bool> bNodeHasOutputLink;
217 Вызывает bNodeHasOutputLink.AddZeroed(SortedNodes.Num())
219 Объявляет — TArray<TArray<FRigVMGraphSectionLink::FPinTuple>> PerNodeInputLinks;
220 Вызывает PerNodeInputLinks.SetNum(SortedNodes.Num())
222 Цикл — for(int32 TargetNodeIndex = 0; TargetNodeIndex < SortedNodes.Num(); TargetNodeIndex++)
224   Объявляет — const URigVMNode* TargetNode = SortedNodes[TargetNodeIndex];
227   Объявляет — const TArray<FRigVMGraphSectionLink::FPinTuple> AllLinks = FRigVMGraphSectionLink::FindLinksSkippingReroutes(TargetNode);
228   Вызывает PerNodeInputLinks[TargetNodeIndex].Reserve(AllLinks.Num())
230   Перебор — for (const FRigVMGraphSectionLink::FPinTuple& Link : AllLinks)
232     Объявляет — const URigVMPin* SourcePin = Link.Get<0>();
233     Вызывает check(SourcePin)
235     Объявляет — const int32 SourceNodeIndex = SortedNodes.Find(SourcePin->GetNode());
236     Если (SourceNodeIndex == INDEX_NONE)
238       Переходит к следующей итерации — continue;
241     Объявляет — const URigVMPin* TargetPin = Link.Get<1>();
242     Вызывает check(TargetPin)
244     Если (TargetPin->GetNode() == TargetNode)
246       Вызывает PerNodeInputLinks[TargetNodeIndex].Emplace(SourcePin, TargetPin)
248     Иначе
250       Объявляет — URigVMNode* OtherTargetNode = TargetPin->GetNode();
251       Объявляет — const int32 OtherTargetNodeIndex = SortedNodes.Find(OtherTargetNode);
252       Если (OtherTargetNodeIndex != INDEX_NONE)
254         Записывает в bNodeHasOutputLink[SourceNodeIndex] значение true
261 Вызывает LeafNodes.Reserve(SortedNodes.Num())
262 Цикл — for(int32 NodeIndex = 0; NodeIndex < SortedNodes.Num(); NodeIndex++)
264   Вызывает LeafNodes.Add(NodeIndex)
266 Вызывает LeafNodes.RemoveAll([bNodeHasOutputLink](const int32& NodeIndex) -> bool { return bNodeHasOutputLink[NodeIndex]; })
271 Если (LeafNodes.IsEmpty())
273   Вызывает Reset()
274   Завершает вызов без значения
277 Объявляет — TMap<int32, int32> NodeTraversalByInt32;
278 Операция — struct Local { static void VisitNode( const TArray<URigVMNode*>& InNodes, int32 NodeIndex, int32& TraversalIndex, const TArray<TArray<FRigVMGraphSectionLink::FPinTuple>>& InPerNodeInputLinks, TMap<int32, int32>& NodeTraversalIndex) { if(NodeTraversalIndex.Contains(NodeIndex)) { return; } NodeTraversalIndex.Add(NodeIndex, TraversalIndex++); const TArray<FRigVMGraphSectionLink::FPinTuple>& LinksForNode = InPerNodeInputLinks[NodeIndex]; for(const FRigVMGraphSectionLink::FPinTuple& LinkForNode : LinksForNode) { const URigVMPin* SourcePin = LinkForNode.Get<0>(); if (SourcePin == nullptr) { continue; } URigVMNode* SourceNode = SourcePin->GetNode(); const int32 SourceNodeIndex = InNodes.Find(SourceNode); if (SourceNodeIndex != INDEX_NONE) { VisitNode(InNodes, SourceNodeIndex, TraversalIndex, InPerNodeInputLinks, NodeTraversalIndex); } } } }
313 Объявляет — int32 TraversalIndex = 0;
314 Объявляет — TArray<FName> LeafNodeNames;
315 Перебор — for(const int32& LeafNodeIndex : LeafNodes)
317   Вызывает LeafNodeNames.Add(SortedNodes[LeafNodeIndex]->GetFName())
318   Вызывает Local::VisitNode(SortedNodes, LeafNodeIndex, TraversalIndex, PerNodeInputLinks, NodeTraversalByInt32)
322 Объявляет — TMap<const URigVMNode*, int32> NodeTraversalByPtr;
323 Цикл — for(int32 NodeIndex = 0; NodeIndex < SortedNodes.Num(); NodeIndex++)
325   Вызывает NodeTraversalByPtr.Add(SortedNodes[NodeIndex], NodeTraversalByInt32.FindChecked(NodeIndex))
329 Вызывает Algo::Sort(SortedNodes, [NodeTraversalByPtr](const URigVMNode* InNodeA, const URigVMNode* InNodeB) -> bool { return NodeTraversalByPtr.FindChecked(InNodeA) < NodeTraversalByPtr.FindChecked(InNodeB); })
334 Вызывает Nodes.Reserve(SortedNodes.Num())
335 Вызывает NodeHashes.Reserve(SortedNodes.Num())
337 Перебор — for(URigVMNode* Node : SortedNodes)
339   Вызывает Nodes.Add(Node->GetFName())
340   Вызывает NodeHashes.Add(GetNodeHash(Node))
343 Перебор — for(URigVMNode* Node : SortedNodes)
345   Объявляет — const TArray<FRigVMGraphSectionLink::FPinTuple> PerNodeLinks = FRigVMGraphSectionLink::FindLinksSkippingReroutes(Node);
346   Перебор — for (const FRigVMGraphSectionLink::FPinTuple& Link : PerNodeLinks)
348     Объявляет — const URigVMPin* SourcePin = Link.Get<0>();
349     Объявляет — const URigVMPin* TargetPin = Link.Get<1>();
350     Если (SourcePin == nullptr || TargetPin == nullptr)
352       Переходит к следующей итерации — continue;
355     Объявляет — URigVMNode* SourceNode = SourcePin->GetNode();
356     Объявляет — URigVMNode* TargetNode = TargetPin->GetNode();
358     Если (TargetNode == Node)
360       Если (SortedNodes.Contains(SourceNode))
362         Объявляет — FRigVMGraphSectionLink LinkInfo;
363         Записывает в LinkInfo.SourceNodeIndex значение SortedNodes.Find(SourceNode)
364         Записывает в LinkInfo.TargetNodeIndex значение SortedNodes.Find(TargetNode)
365         Записывает в LinkInfo.SourceNodeHash значение NodeHashes[LinkInfo.SourceNodeIndex]
366         Записывает в LinkInfo.TargetNodeHash значение NodeHashes[LinkInfo.TargetNodeIndex]
367         Записывает в LinkInfo.SourcePinPath значение SourcePin->GetSegmentPath(true)
368         Записывает в LinkInfo.TargetPinPath значение TargetPin->GetSegmentPath(true)
370         Вызывает Links.Add(LinkInfo)
376 Вызывает LeafNodes.Reset()
377 Вызывает Algo::Transform(LeafNodeNames, LeafNodes, [this](const FName& LeafNodeName) -> int32 { return Nodes.Find(LeafNodeName); })
382 Записывает в Hash значение 0
383 Перебор — for(uint32 NodeHash : NodeHashes)
385   Записывает в Hash значение HashCombine(Hash, NodeHash)
387 Перебор — for (const FRigVMGraphSectionLink& Link : Links)
389   Записывает в Hash значение HashCombine(Hash, GetLinkHash(Link))
```

<a id="sym-735364"></a>

## FRigVMGraphSection::FRigVMGraphSection::__anonc66b43e30102

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraphSection.cpp, строка 194 · function

```
bool FRigVMGraphSection::FRigVMGraphSection::__anonc66b43e30102(const URigVMNode* Node)
```

Лямбда AST · строки 194–196

```
193 Захват лямбды — []
195 Возвращает !IsValidNode(Node)
```

<a id="sym-735365"></a>

## FRigVMGraphSection::FRigVMGraphSection::__anonc66b43e30202

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraphSection.cpp, строка 267 · function

```
bool FRigVMGraphSection::FRigVMGraphSection::__anonc66b43e30202(const int32& NodeIndex)
```

Лямбда AST · строки 267–269

```
266 Захват лямбды — [bNodeHasOutputLink]
268 Возвращает bNodeHasOutputLink[NodeIndex]
```

<a id="sym-735366"></a>

## FRigVMGraphSection::FRigVMGraphSection::Local::VisitNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraphSection.cpp, строка 280 · function

```
void FRigVMGraphSection::FRigVMGraphSection::Local::VisitNode(const TArray<URigVMNode * > & InNodes,int32 NodeIndex,int32 & TraversalIndex,const TArray<TArray<FRigVMGraphSectionLink::FPinTuple>> & InPerNodeInputLinks,TMap<int32,int32> & NodeTraversalIndex)
```

AST · строки 280–309

```
287 Если (NodeTraversalIndex.Contains(NodeIndex))
289   Завершает вызов без значения
291 Вызывает NodeTraversalIndex.Add(NodeIndex, TraversalIndex++)
293 Объявляет — const TArray<FRigVMGraphSectionLink::FPinTuple>& LinksForNode = InPerNodeInputLinks[NodeIndex];
294 Перебор — for(const FRigVMGraphSectionLink::FPinTuple& LinkForNode : LinksForNode)
296   Объявляет — const URigVMPin* SourcePin = LinkForNode.Get<0>();
297   Если (SourcePin == nullptr)
299     Переходит к следующей итерации — continue;
302   Объявляет — URigVMNode* SourceNode = SourcePin->GetNode();
303   Объявляет — const int32 SourceNodeIndex = InNodes.Find(SourceNode);
304   Если (SourceNodeIndex != INDEX_NONE)
306     Вызывает VisitNode(InNodes, SourceNodeIndex, TraversalIndex, InPerNodeInputLinks, NodeTraversalIndex)
```

<a id="sym-735367"></a>

## FRigVMGraphSection::FRigVMGraphSection::__anonc66b43e30302

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraphSection.cpp, строка 330 · function

```
bool FRigVMGraphSection::FRigVMGraphSection::__anonc66b43e30302(const URigVMNode* InNodeA, const URigVMNode* InNodeB)
```

Лямбда AST · строки 330–332

```
329 Захват лямбды — [NodeTraversalByPtr]
331 Возвращает NodeTraversalByPtr.FindChecked(InNodeA) < NodeTraversalByPtr.FindChecked(InNodeB)
```

<a id="sym-735368"></a>

## FRigVMGraphSection::FRigVMGraphSection::__anonc66b43e30402

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraphSection.cpp, строка 378 · function

```
int32 FRigVMGraphSection::FRigVMGraphSection::__anonc66b43e30402(const FName& LeafNodeName)
```

Лямбда AST · строки 378–380

```
377 Захват лямбды — [this]
379 Возвращает Nodes.Find(LeafNodeName)
```

<a id="sym-735369"></a>

## FRigVMGraphSection::GetSectionsFromSelection

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraphSection.cpp, строка 393 · function

```
TArray<FRigVMGraphSection> FRigVMGraphSection::GetSectionsFromSelection(const URigVMGraph * InGraph)
```

AST · строки 393–415

```
395 Объявляет — TArray<FRigVMGraphSection> Sections;
396 Объявляет — TArray<URigVMNode*> AllSelectedNodes;
397 Вызывает Algo::Transform(InGraph->GetSelectNodes(), AllSelectedNodes, [InGraph](const FName& NodeName) -> URigVMNode* { return InGraph->FindNodeByName(NodeName); })
402 Вызывает AllSelectedNodes.Remove(nullptr)
403 Если (AllSelectedNodes.Num() == 0)
405   Возвращает Sections
408 Объявляет — const TArray<TArray<URigVMNode*>> Islands = FRigVMGraphSection::GetNodeIslands(AllSelectedNodes);
409 Перебор — for (const TArray<URigVMNode*>& Island : Islands)
411   Вызывает Sections.Emplace(Island)
414 Возвращает Sections
```

<a id="sym-735370"></a>

## FRigVMGraphSection::GetSectionsFromSelection::__anonc66b43e30502

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraphSection.cpp, строка 398 · function

```
URigVMNode * FRigVMGraphSection::GetSectionsFromSelection::__anonc66b43e30502(const FName& NodeName)
```

Лямбда AST · строки 398–400

```
397 Захват лямбды — [InGraph]
399 Возвращает InGraph->FindNodeByName(NodeName)
```

<a id="sym-735371"></a>

## FRigVMGraphSection::IsValid

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraphSection.cpp, строка 417 · function

```
bool FRigVMGraphSection::IsValid() const
```

AST · строки 417–420

```
419 Возвращает Hash != UINT32_MAX && !Nodes.IsEmpty()
```

<a id="sym-735372"></a>

## FRigVMGraphSection::IsValidNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraphSection.cpp, строка 422 · function

```
bool FRigVMGraphSection::IsValidNode(const URigVMNode * InNode)
```

AST · строки 422–430

```
424 Если (InNode)
426   Возвращает !InNode->IsA<URigVMCommentNode>() && !InNode->IsA<URigVMRerouteNode>()
429 Возвращает true
```

<a id="sym-735373"></a>

## FRigVMGraphSection::Reset

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraphSection.cpp, строка 432 · function

```
void FRigVMGraphSection::Reset()
```

AST · строки 432–439

```
434 Записывает в Hash значение UINT32_MAX
435 Вызывает Nodes.Reset()
436 Вызывает NodeHashes.Reset()
437 Вызывает LeafNodes.Reset()
438 Вызывает Links.Reset()
```

<a id="sym-735374"></a>

## FRigVMGraphSection::GetNodeHash

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraphSection.cpp, строка 441 · function

```
uint32 FRigVMGraphSection::GetNodeHash(const URigVMNode * InNode)
```

AST · строки 441–480

```
443 Вызывает check(InNode)
445 Объявляет — uint32 Hash = GetTypeHash(InNode->GetClass());
447 Если (const URigVMFunctionReferenceNode* FunctionRefNode = Cast<URigVMFunctionReferenceNode>(InNode))
449   Объявляет — const FRigVMGraphFunctionIdentifier Identifier = FunctionRefNode->GetFunctionIdentifier();
450   Если (Identifier.IsValid())
452     Записывает в Hash значение HashCombine(Hash, GetTypeHash(Identifier))
455 Иначе
455   Если (const URigVMTemplateNode* TemplateNode = Cast<URigVMTemplateNode>(InNode))
457     Если (const FRigVMFunction* Function = TemplateNode->GetResolvedFunction())
459       Записывает в Hash значение HashCombine(Hash, GetTypeHash(Function->Name))
461     Иначе
461       Если (const FRigVMTemplate* Template = TemplateNode->GetTemplate())
463         Записывает в Hash значение HashCombine(Hash, GetTypeHash(Template->GetNotation()))
465         Объявляет — const FRigVMTemplateTypeMap Types = TemplateNode->GetTemplatePinTypeMap();
466         Перебор — for(const TPair<FName, TRigVMTypeIndex>& Pair : Types)
468           Записывает в Hash значение HashCombine(Hash, GetTypeHash(Pair.Key))
469           Записывает в Hash значение HashCombine(Hash, GetTypeHash((int32)Pair.Value))
473   Иначе
473     Если (const URigVMVariableNode* VariableNode = Cast<URigVMVariableNode>(InNode))
475       Записывает в Hash значение HashCombine(Hash, GetTypeHash(VariableNode->GetVariableName()))
476       Записывает в Hash значение HashCombine(Hash, GetTypeHash(VariableNode->IsGetter()))
479 Возвращает Hash
```

<a id="sym-735375"></a>

## FRigVMGraphSection::GetLinkHash

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraphSection.cpp, строка 482 · function

```
uint32 FRigVMGraphSection::GetLinkHash(const FRigVMGraphSectionLink & InLink)
```

AST · строки 482–488

```
484 Объявляет — uint32 Hash = HashCombine(GetTypeHash(InLink.SourceNodeIndex), GetTypeHash(InLink.TargetNodeIndex));
485 Записывает в Hash значение HashCombine(Hash, GetTypeHash(InLink.SourcePinPath))
486 Записывает в Hash значение HashCombine(Hash, GetTypeHash(InLink.TargetPinPath))
487 Возвращает Hash
```

<a id="sym-735376"></a>

## FRigVMGraphSection::FindMatches

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraphSection.cpp, строка 490 · function

```
TArray<FRigVMGraphSection> FRigVMGraphSection::FindMatches(const URigVMGraph * InGraph) const
```

AST · строки 490–493

```
492 Возвращает FindMatches(InGraph->GetNodes())
```

<a id="sym-735377"></a>

## FRigVMGraphSection::FindMatches

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraphSection.cpp, строка 495 · function

```
TArray<FRigVMGraphSection> FRigVMGraphSection::FindMatches(const TArray<URigVMNode * > & InAvailableNodes) const
```

AST · строки 495–526

```
497 Объявляет — TArray<URigVMNode*> AvailableNodes = InAvailableNodes;
498 Объявляет — TArray<FRigVMGraphSection> Matches;
499 Объявляет — TArray<URigVMNode*> MatchedNodes;
501 Объявляет — bool bFoundMatch = true;
502 Цикл с условием — while (bFoundMatch)
504   Записывает в bFoundMatch значение false
506   Перебор — for (const URigVMNode* AvailableNode : AvailableNodes)
508     Вызывает MatchedNodes.Reset()
509     Если (MatchesNode(AvailableNode, AvailableNodes, &MatchedNodes))
511       Объявляет — FRigVMGraphSection Match(MatchedNodes);
512       Если (Match.IsValid() && Match.Hash == Hash)
514         Вызывает Matches.Add(Match)
515         Вызывает AvailableNodes.RemoveAll([&MatchedNodes]( const URigVMNode* Node) -> bool { return MatchedNodes.Contains(Node); })
519         Записывает в bFoundMatch значение true
520         Выходит из ближайшего цикла или switch — break;
525 Возвращает Matches
```

<a id="sym-735378"></a>

## FRigVMGraphSection::FindMatches::__anonc66b43e30602

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraphSection.cpp, строка 516 · function

```
bool FRigVMGraphSection::FindMatches::__anonc66b43e30602( const URigVMNode* Node)
```

Лямбда AST · строки 516–518

```
515 Захват лямбды — [&MatchedNodes]
517 Возвращает MatchedNodes.Contains(Node)
```

<a id="sym-735379"></a>

## FRigVMGraphSection::GetNodeIslands

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraphSection.cpp, строка 528 · function

```
TArray<TArray<URigVMNode * >> FRigVMGraphSection::GetNodeIslands(const TArray<URigVMNode * > & InNodes)
```

AST · строки 528–570

```
530 Объявляет — TArray<TArray<URigVMNode*>> Islands;
534 Объявляет — TArray<int32> IslandIndexPerNode;
535 Вызывает IslandIndexPerNode.AddZeroed(InNodes.Num())
537 Цикл с условием — while (IslandIndexPerNode.Contains(0))
539   Объявляет — TArray<int32> NodeIndices = {IslandIndexPerNode.Find(0)};
540   Вызывает Islands.Add({})
542   Цикл — for (int32 Index = 0; Index < NodeIndices.Num(); Index++)
544     Объявляет — const int32& NodeIndex = NodeIndices[Index];
545     Объявляет — URigVMNode* Node = InNodes[NodeIndex];
547     Вызывает Islands.Last().Add(Node)
548     Записывает в IslandIndexPerNode[NodeIndex] значение Islands.Num()
550     Объявляет — TArray<URigVMNode*> LinkedNodes = Node->GetLinkedSourceNodes();
551     Вызывает LinkedNodes.Append(Node->GetLinkedTargetNodes())
553     Перебор — for (URigVMNode* LinkedNode : LinkedNodes)
555       Объявляет — const int32 LinkedNodeIndex = InNodes.Find(LinkedNode);
556       Если (LinkedNodeIndex == INDEX_NONE)
558         Переходит к следующей итерации — continue;
561       Если (IslandIndexPerNode[LinkedNodeIndex] == 0)
563         Вызывает NodeIndices.AddUnique(LinkedNodeIndex)
569 Возвращает Islands
```

<a id="sym-735380"></a>

## FRigVMGraphSection::ContainsNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraphSection.cpp, строка 572 · function

```
bool FRigVMGraphSection::ContainsNode(const FName & InNodeName) const
```

Возвращает результат Nodes.Contains с аргументами InNodeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 572–575

```
574 Возвращает Nodes.Contains(InNodeName)
```

<a id="sym-735381"></a>

## FRigVMGraphSection::MatchesNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraphSection.cpp, строка 577 · function

```
bool FRigVMGraphSection::MatchesNode(const URigVMNode * InNode,const TArray<URigVMNode * > & InAvailableNodes,TArray<URigVMNode * > * OutMatchingNodesForSet) const
```

AST · строки 577–605

```
579 Если (!IsValidNode(InNode))
581   Возвращает false
584 Объявляет — const uint32 NodeHash = GetNodeHash(InNode);
585 Цикл — for (int32 NodeIndex = 0; NodeIndex < Nodes.Num(); NodeIndex++)
587   Если (NodeHash != NodeHashes[NodeIndex])
589     Переходит к следующей итерации — continue;
592   Объявляет — TArray<URigVMNode*> VisitedNodes;
593   Вызывает VisitedNodes.AddZeroed(Nodes.Num())
594   Если (MatchesNode_Impl(InNode, InAvailableNodes, NodeIndex, VisitedNodes))
596     Если (OutMatchingNodesForSet)
598       Вызывает OutMatchingNodesForSet->Append(VisitedNodes)
600     Возвращает true
604 Возвращает false
```

<a id="sym-735382"></a>

## FRigVMGraphSection::MatchesNode_Impl

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMGraphSection.cpp, строка 607 · function

```
bool FRigVMGraphSection::MatchesNode_Impl(const URigVMNode * InNode,const TArray<URigVMNode * > & InAvailableNodes,int32 InNodeIndex,TArray<URigVMNode * > & VisitedNodes) const
```

AST · строки 607–708

```
609 Если (!InAvailableNodes.Contains(InNode))
611   Возвращает false
613 Если (VisitedNodes[InNodeIndex])
615   Возвращает true
617 Если (VisitedNodes.Contains(InNode))
619   Возвращает false
621 Записывает в VisitedNodes[InNodeIndex] значение const_cast<URigVMNode*>(InNode)
624 Перебор — for (const FRigVMGraphSectionLink& Link : Links)
626   Если (Link.TargetNodeIndex == InNodeIndex)
628     Если (VisitedNodes[Link.SourceNodeIndex])
630       Переходит к следующей итерации — continue;
633     Если (const URigVMNode* LinkedNode = Link.FindSourceNode(InNode))
635       Если (!MatchesNode_Impl(LinkedNode, InAvailableNodes, Link.SourceNodeIndex, VisitedNodes))
637         Записывает в VisitedNodes[InNodeIndex] значение nullptr
638         Возвращает false
641     Иначе
643       Записывает в VisitedNodes[InNodeIndex] значение nullptr
644       Возвращает false
650 Перебор — for (const FRigVMGraphSectionLink& Link : Links)
652   Если (Link.SourceNodeIndex == InNodeIndex)
654     Если (VisitedNodes[Link.TargetNodeIndex])
656       Переходит к следующей итерации — continue;
659     Объявляет — TArray<const URigVMNode*> LinkedNodes = Link.FindTargetNodes(InNode);
660     Если (LinkedNodes.Num() == 0)
662       Записывает в VisitedNodes[InNodeIndex] значение nullptr
663       Возвращает false
666     Если (LinkedNodes.Num() == 1)
668       Если (!MatchesNode_Impl(LinkedNodes[0], InAvailableNodes, Link.TargetNodeIndex, VisitedNodes))
670         Записывает в VisitedNodes[InNodeIndex] значение nullptr
671         Возвращает false
679     Иначе
681       Объявляет — const TArray<URigVMNode*> VisitedNodesCopy = VisitedNodes;
683       Объявляет — bool bFoundMatch = false;
684       Перебор — for (const URigVMNode* LinkedNode : LinkedNodes)
686         Если (!MatchesNode_Impl(LinkedNode, InAvailableNodes, Link.TargetNodeIndex, VisitedNodes))
689           Записывает в VisitedNodes значение VisitedNodesCopy
691         Иначе
693           Записывает в bFoundMatch значение true
694           Выходит из ближайшего цикла или switch — break;
698       Если (!bFoundMatch)
700         Записывает в VisitedNodes[InNodeIndex] значение nullptr
701         Возвращает false
707 Возвращает true
```

<a id="sym-735383"></a>

## URigVMLink::GetGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMLink.cpp, строка 8 · function

```
URigVMGraph * URigVMLink::GetGraph() const
```

AST · строки 8–11

```
10 Возвращает Cast<URigVMGraph>(GetOuter())
```

<a id="sym-735384"></a>

## URigVMLink::GetGraphDepth

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMLink.cpp, строка 13 · function

```
int32 URigVMLink::GetGraphDepth() const
```

AST · строки 13–16

```
15 Возвращает GetGraph()->GetGraphDepth()
```

<a id="sym-735385"></a>

## URigVMLink::Serialize

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMLink.cpp, строка 18 · function

```
void URigVMLink::Serialize(FArchive & Ar)
```

AST · строки 18–46

```
20 Если (Ar.IsLoading())
22   Операция — Ar << SourcePinPath
23   Операция — Ar << TargetPinPath
25 Иначе
27   Объявляет — FString SourcePinPathTemp;
28   Если (SourcePin)
30     Если (SourcePin->GetNode())
32       Записывает в SourcePinPathTemp значение SourcePin->GetPinPath()
35   Объявляет — FString TargetPinPathTemp;
36   Если (TargetPin)
38     Если (TargetPin->GetNode())
40       Записывает в TargetPinPathTemp значение TargetPin->GetPinPath()
43   Операция — Ar << SourcePinPathTemp
44   Операция — Ar << TargetPinPathTemp
```

<a id="sym-735386"></a>

## URigVMLink::GetLinkIndex

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMLink.cpp, строка 48 · function

```
int32 URigVMLink::GetLinkIndex() const
```

AST · строки 48–55

```
50 Если (const URigVMGraph* Graph = GetGraph())
52   Возвращает Graph->GetLinks().Find((URigVMLink*)this)
54 Возвращает INDEX_NONE
```

<a id="sym-735387"></a>

## URigVMLink::GetSourcePin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMLink.cpp, строка 57 · function

```
URigVMPin * URigVMLink::GetSourcePin() const
```

AST · строки 57–74

```
59 Если (SourcePin)
61   Если (SourcePin->GetOutermost() == GetTransientPackage())
63     Если (GetOutermost() != GetTransientPackage())
65       Записывает в SourcePin значение nullptr
69 Если (SourcePin == nullptr)
71   Вызывает UpdatePinPointers()
73 Возвращает SourcePin
```

<a id="sym-735388"></a>

## URigVMLink::GetTargetPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMLink.cpp, строка 76 · function

```
URigVMPin * URigVMLink::GetTargetPin() const
```

AST · строки 76–93

```
78 Если (TargetPin)
80   Если (TargetPin->GetOutermost() == GetTransientPackage())
82     Если (GetOutermost() != GetTransientPackage())
84       Записывает в TargetPin значение nullptr
88 Если (TargetPin == nullptr)
90   Вызывает UpdatePinPointers()
92 Возвращает TargetPin
```

<a id="sym-735389"></a>

## URigVMLink::GetSourceNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMLink.cpp, строка 95 · function

```
URigVMNode * URigVMLink::GetSourceNode() const
```

AST · строки 95–102

```
97 Если (const URigVMPin* CurrentSourcePin = GetSourcePin())
99   Возвращает CurrentSourcePin->GetNode()
101 Возвращает nullptr
```

<a id="sym-735390"></a>

## URigVMLink::GetTargetNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMLink.cpp, строка 104 · function

```
URigVMNode * URigVMLink::GetTargetNode() const
```

AST · строки 104–111

```
106 Если (const URigVMPin* CurrentTargetPin = GetTargetPin())
108   Возвращает CurrentTargetPin->GetNode()
110 Возвращает nullptr
```

<a id="sym-735391"></a>

## URigVMLink::GetSourcePinPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMLink.cpp, строка 113 · function

```
FString URigVMLink::GetSourcePinPath() const
```

AST · строки 113–120

```
115 Если (SourcePin)
117   Возвращает SourcePin->GetPinPath()
119 Возвращает SourcePinPath
```

<a id="sym-735392"></a>

## URigVMLink::GetTargetPinPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMLink.cpp, строка 122 · function

```
FString URigVMLink::GetTargetPinPath() const
```

AST · строки 122–129

```
124 Если (TargetPin)
126   Возвращает TargetPin->GetPinPath()
128 Возвращает TargetPinPath
```

<a id="sym-735393"></a>

## URigVMLink::SetSourcePinPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMLink.cpp, строка 131 · function

```
bool URigVMLink::SetSourcePinPath(const FString & InPinPath)
```

AST · строки 131–138

```
133 Объявляет — URigVMLink* MutableThis = (URigVMLink*)this;
134 Вызывает MutableThis->Detach()
135 Записывает в SourcePinPath значение InPinPath
136 Вызывает MutableThis->Attach()
137 Возвращает true
```

<a id="sym-735394"></a>

## URigVMLink::SetTargetPinPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMLink.cpp, строка 140 · function

```
bool URigVMLink::SetTargetPinPath(const FString & InPinPath)
```

AST · строки 140–147

```
142 Объявляет — URigVMLink* MutableThis = (URigVMLink*)this;
143 Вызывает MutableThis->Detach()
144 Записывает в TargetPinPath значение InPinPath
145 Вызывает MutableThis->Attach()
146 Возвращает true
```

<a id="sym-735395"></a>

## URigVMLink::SetSourceAndTargetPinPaths

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMLink.cpp, строка 149 · function

```
bool URigVMLink::SetSourceAndTargetPinPaths(const FString & InSourcePinPath,const FString & InTargetPinPath)
```

AST · строки 149–156

```
151 Объявляет — URigVMLink* MutableThis = (URigVMLink*)this;
152 Вызывает MutableThis->Detach()
153 Записывает в SourcePinPath значение InSourcePinPath
154 Записывает в TargetPinPath значение InTargetPinPath
155 Возвращает MutableThis->Attach()
```

<a id="sym-735396"></a>

## URigVMLink::IsAttached

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMLink.cpp, строка 158 · function

```
bool URigVMLink::IsAttached() const
```

AST · строки 158–161

```
160 Возвращает SourcePin != nullptr && TargetPin != nullptr
```

<a id="sym-735397"></a>

## URigVMLink::Detach

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMLink.cpp, строка 163 · function

```
bool URigVMLink::Detach()
```

AST · строки 163–168

```
165 Вызывает UpdatePinPaths()
166 Записывает в SourcePin значение TargetPin = nullptr
167 Возвращает !SourcePinPath.IsEmpty() && !TargetPinPath.IsEmpty()
```

<a id="sym-735398"></a>

## URigVMLink::Attach

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMLink.cpp, строка 170 · function

```
bool URigVMLink::Attach(FString * OutFailureReason)
```

AST · строки 170–204

```
172 Если (IsAttached())
174   Возвращает false
177 Вызывает UpdatePinPointers()
179 Если (SourcePin == nullptr)
181   Если (OutFailureReason)
183     Объявляет — static constexpr TCHAR Format[] = TEXT("Source pin '%s' cannot be found.");
184     Записывает в *OutFailureReason значение FString::Printf(Format, *SourcePinPath)
187   Записывает в SourcePin значение TargetPin = nullptr
188   Возвращает false
191 Если (TargetPin == nullptr)
193   Если (OutFailureReason)
195     Объявляет — static constexpr TCHAR Format[] = TEXT("Target pin '%s' cannot be found.");
196     Записывает в *OutFailureReason значение FString::Printf(Format, *TargetPinPath)
199   Записывает в SourcePin значение TargetPin = nullptr
200   Возвращает false
203 Возвращает true
```

<a id="sym-735399"></a>

## URigVMLink::UpdatePinPaths

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMLink.cpp, строка 206 · function

```
void URigVMLink::UpdatePinPaths()
```

AST · строки 206–219

```
208 Если (IsAttached())
210   Если (const URigVMPin* CurrentSourcePin = GetSourcePin())
212     Записывает в SourcePinPath значение CurrentSourcePin->GetPinPath()
214   Если (const URigVMPin* CurrenTargetPin = GetTargetPin())
216     Записывает в TargetPinPath значение CurrenTargetPin->GetPinPath()
```

<a id="sym-735400"></a>

## URigVMLink::UpdatePinPointers

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMLink.cpp, строка 221 · function

```
void URigVMLink::UpdatePinPointers() const
```

AST · строки 221–228

```
223 Если (URigVMGraph* Graph = GetGraph())
225   Записывает в SourcePin значение Graph->FindPin(SourcePinPath)
226   Записывает в TargetPin значение Graph->FindPin(TargetPinPath)
```

<a id="sym-735401"></a>

## URigVMLink::GetOppositePin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMLink.cpp, строка 230 · function

```
URigVMPin * URigVMLink::GetOppositePin(const URigVMPin * InPin) const
```

AST · строки 230–241

```
232 Если (InPin == GetSourcePin())
234   Возвращает GetTargetPin()
236 Иначе
236   Если (InPin == GetTargetPin())
238     Возвращает GetSourcePin()
240 Возвращает nullptr
```

<a id="sym-735402"></a>

## URigVMLink::GetPinPathRepresentation

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMLink.cpp, строка 243 · function

```
FString URigVMLink::GetPinPathRepresentation() const
```

AST · строки 243–246

```
245 Возвращает GetPinPathRepresentation(GetSourcePinPath(), GetTargetPinPath())
```

<a id="sym-735403"></a>

## URigVMLink::GetPinPathRepresentation

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMLink.cpp, строка 248 · function

```
FString URigVMLink::GetPinPathRepresentation(const FString & InSourcePinPath,const FString & InTargetPinPath)
```

AST · строки 248–252

```
250 Объявляет — static constexpr TCHAR Format[] = TEXT("%s -> %s");
251 Возвращает FString::Printf(Format, *InSourcePinPath, *InTargetPinPath)
```

<a id="sym-735404"></a>

## URigVMLink::SplitPinPathRepresentation

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMLink.cpp, строка 254 · function

```
bool URigVMLink::SplitPinPathRepresentation(const FString & InString,FString & OutSource,FString & OutTarget)
```

AST · строки 254–258

```
256 Объявляет — static constexpr TCHAR Format[] = TEXT(" -> ");
257 Возвращает InString.Split(Format, &OutSource, &OutTarget)
```

<a id="sym-735405"></a>

## URigVMNode::URigVMNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 25 · function

```
URigVMNode::URigVMNode()
```

AST · строки 25–38

```
26 Инициализирует — : UObject() , Position(FVector2D::ZeroVector) , Size(FVector2D::ZeroVector) , NodeColor(FLinearColor::White) , NodeColorType(ERigVMNodeColorType::FromMetadata) , bHasEarlyExitMarker(false) , bIsExcludedByEarlyExit(false) , NodeVersion(0) #if WITH_EDITOR , ProfilingHash(0)
37 Пустое тело функции.
```

<a id="sym-735406"></a>

## URigVMNode::~URigVMNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 40 · function

```
URigVMNode::~URigVMNode()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-735407"></a>

## URigVMNode::Serialize

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 44 · function

```
void URigVMNode::Serialize(FArchive & Ar)
```

AST · строки 44–61

```
46 Вызывает Super::Serialize(Ar)
48 Перебор — for (const FString& TraitRootPinName : TraitRootPinNames)
50   Если (!TraitDefaultValues.Contains(TraitRootPinName))
52     Если (URigVMPin* TraitPin = FindPin(TraitRootPinName))
54       Объявляет — UScriptStruct* TraitScriptStruct = TraitPin->GetScriptStruct();
55       Объявляет — FRigVMTraitDefaultValueStruct& TraitDefaultValueStruct = TraitDefaultValues.Add(TraitRootPinName);
56       Вызывает TraitDefaultValueStruct.Init(TraitScriptStruct)
57       Вызывает TraitDefaultValueStruct.SetValue(TraitPin->DefaultValue)
```

<a id="sym-735408"></a>

## URigVMNode::GetNodePath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 63 · function

```
FString URigVMNode::GetNodePath(bool bRecursive) const
```

AST · строки 63–77

```
65 Если (bRecursive)
67   Если (URigVMGraph* Graph = GetGraph())
69     Объявляет — const FString ParentNodePath = Graph->GetNodePath();
70     Если (!ParentNodePath.IsEmpty())
72       Возвращает JoinNodePath(ParentNodePath, GetName())
76 Возвращает GetName()
```

<a id="sym-735409"></a>

## URigVMNode::SplitNodePathAtStart

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 79 · function

```
bool URigVMNode::SplitNodePathAtStart(const FString & InNodePath,FString & LeftMost,FString & Right)
```

Возвращает результат RigVMStringUtils::SplitNodePathAtStart с аргументами InNodePath, LeftMost, Right. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает RigVMStringUtils::SplitNodePathAtStart(InNodePath, LeftMost, Right)
```

<a id="sym-735410"></a>

## URigVMNode::SplitNodePathAtEnd

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 84 · function

```
bool URigVMNode::SplitNodePathAtEnd(const FString & InNodePath,FString & Left,FString & RightMost)
```

Возвращает результат RigVMStringUtils::SplitNodePathAtEnd с аргументами InNodePath, Left, RightMost. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает RigVMStringUtils::SplitNodePathAtEnd(InNodePath, Left, RightMost)
```

<a id="sym-735411"></a>

## URigVMNode::SplitNodePath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 89 · function

```
bool URigVMNode::SplitNodePath(const FString & InNodePath,TArray<FString> & Parts)
```

Возвращает результат RigVMStringUtils::SplitNodePath с аргументами InNodePath, Parts. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает RigVMStringUtils::SplitNodePath(InNodePath, Parts)
```

<a id="sym-735412"></a>

## URigVMNode::JoinNodePath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 94 · function

```
FString URigVMNode::JoinNodePath(const FString & Left,const FString & Right)
```

Возвращает результат RigVMStringUtils::JoinNodePath с аргументами Left, Right. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает RigVMStringUtils::JoinNodePath(Left, Right)
```

<a id="sym-735413"></a>

## URigVMNode::JoinNodePath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 99 · function

```
FString URigVMNode::JoinNodePath(const TArray<FString> & InParts)
```

Возвращает результат RigVMStringUtils::JoinNodePath с аргументами InParts. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает RigVMStringUtils::JoinNodePath(InParts)
```

<a id="sym-735414"></a>

## URigVMNode::GetNodeIndex

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 104 · function

```
int32 URigVMNode::GetNodeIndex() const
```

AST · строки 104–113

```
106 Объявляет — int32 Index = INDEX_NONE;
107 Объявляет — URigVMGraph* Graph = GetGraph();
108 Если (Graph != nullptr)
110   Вызывает Graph->GetNodes().Find((URigVMNode*)this, Index)
112 Возвращает Index
```

<a id="sym-735415"></a>

## URigVMNode::GetPins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 115 · function

```
const TArray<URigVMPin * > & URigVMNode::GetPins() const
```

Границы Ctags · строки 115–118

```
117 Возвращает Pins
```

<a id="sym-735416"></a>

## URigVMNode::GetAllPinsRecursively

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 120 · function

```
TArray<URigVMPin * > URigVMNode::GetAllPinsRecursively() const
```

AST · строки 120–140

```
122 Операция — struct Local { static void VisitPinRecursively(URigVMPin* InPin, TArray<URigVMPin*>& OutPins) { OutPins.Add(InPin); for (URigVMPin* SubPin : InPin->GetSubPins()) { VisitPinRecursively(SubPin, OutPins); } } }
134 Объявляет — TArray<URigVMPin*> Result;
135 Перебор — for (URigVMPin* Pin : GetPins())
137   Вызывает Local::VisitPinRecursively(Pin, Result)
139 Возвращает Result
```

<a id="sym-735417"></a>

## URigVMNode::GetAllPinsRecursively::Local::VisitPinRecursively

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 124 · function

```
void URigVMNode::GetAllPinsRecursively::Local::VisitPinRecursively(URigVMPin * InPin,TArray<URigVMPin * > & OutPins)
```

AST · строки 124–131

```
126 Вызывает OutPins.Add(InPin)
127 Перебор — for (URigVMPin* SubPin : InPin->GetSubPins())
129   Вызывает VisitPinRecursively(SubPin, OutPins)
```

<a id="sym-735418"></a>

## URigVMNode::GetPinCategories

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 142 · function

```
TArray<FString> URigVMNode::GetPinCategories() const
```

AST · строки 142–145

```
144 Возвращает PinCategories
```

<a id="sym-735419"></a>

## URigVMNode::GetSubPinCategories

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 147 · function

```
TArray<FString> URigVMNode::GetSubPinCategories(const FString InCategory,bool bOnlyExisting,bool bRecursive) const
```

AST · строки 147–204

```
149 Если (InCategory.IsEmpty())
151   Возвращает {}
154 Объявляет — const TArray<FString> ExistingCategories = GetPinCategories();
155 Объявляет — const FString Prefix = InCategory + TEXT("|");
157 Объявляет — const TArray<FString> IncompleteSubCategories = ExistingCategories.FilterByPredicate([Prefix](const FString& ExistingCategory) { return ExistingCategory.StartsWith(Prefix, ESearchCase::CaseSensitive); });
162 Объявляет — TArray<FString> SubCategories;
163 Перебор — for(const FString& SubCategory : IncompleteSubCategories)
165   Объявляет — TArray<FString> Parts;
166   Вызывает verify(RigVMStringUtils::SplitNodePath(SubCategory, Parts))
168   Объявляет — TArray<FString> ParentsOfSubCategory;
169   Цикл с условием — while(!Parts.IsEmpty())
171     Объявляет — const FString ParentCategory = RigVMStringUtils::JoinNodePath(Parts);
172     Если (!ParentCategory.StartsWith(Prefix))
174       Выходит из ближайшего цикла или switch — break;
176     Вызывает ParentsOfSubCategory.Add(ParentCategory)
177     Вызывает Parts.Pop()
180   Цикл — for(int32 Index = ParentsOfSubCategory.Num() - 1; Index >= 0; Index--)
182     Вызывает SubCategories.AddUnique(ParentsOfSubCategory[Index])
186 Если (!bRecursive)
189   Вызывает SubCategories.RemoveAll([Prefix](const FString& InCategory) -> bool { return InCategory.Mid(Prefix.Len()).Contains(TEXT("|")); })
195 Если (bOnlyExisting)
197   Вызывает SubCategories.RemoveAll([&ExistingCategories](const FString& InCategory) -> bool { return !ExistingCategories.Contains(InCategory); })
203 Возвращает SubCategories
```

<a id="sym-735420"></a>

## URigVMNode::GetSubPinCategories::__anon78ba37e20102

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 158 · function

```
URigVMNode::GetSubPinCategories::__anon78ba37e20102(const FString& ExistingCategory)
```

Лямбда AST · строки 158–160

```
157 Захват лямбды — [Prefix]
159 Возвращает ExistingCategory.StartsWith(Prefix, ESearchCase::CaseSensitive)
```

<a id="sym-735421"></a>

## URigVMNode::GetSubPinCategories::__anon78ba37e20202

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 190 · function

```
bool URigVMNode::GetSubPinCategories::__anon78ba37e20202(const FString& InCategory)
```

Лямбда AST · строки 190–192

```
189 Захват лямбды — [Prefix]
191 Возвращает InCategory.Mid(Prefix.Len()).Contains(TEXT("|"))
```

<a id="sym-735422"></a>

## URigVMNode::GetSubPinCategories::__anon78ba37e20302

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 198 · function

```
bool URigVMNode::GetSubPinCategories::__anon78ba37e20302(const FString& InCategory)
```

Лямбда AST · строки 198–200

```
197 Захват лямбды — [&ExistingCategories]
199 Возвращает !ExistingCategories.Contains(InCategory)
```

<a id="sym-735423"></a>

## URigVMNode::GetPinCategoryName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 206 · function

```
FString URigVMNode::GetPinCategoryName(const FString InCategory) const
```

AST · строки 206–218

```
208 Если (InCategory.IsEmpty())
210   Возвращает FString()
212 Объявляет — FString ParentCategory, CategoryName;
213 Если (RigVMStringUtils::SplitNodePathAtEnd(InCategory, ParentCategory, CategoryName))
215   Возвращает CategoryName
217 Возвращает FString()
```

<a id="sym-735424"></a>

## URigVMNode::GetParentPinCategory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 220 · function

```
FString URigVMNode::GetParentPinCategory(const FString InCategory,bool bOnlyExisting) const
```

AST · строки 220–232

```
222 Если (InCategory.IsEmpty())
224   Возвращает FString()
226 Объявляет — FString ParentCategory, CategoryName;
227 Если (RigVMStringUtils::SplitNodePathAtEnd(InCategory, ParentCategory, CategoryName))
229   Возвращает ParentCategory
231 Возвращает FString()
```

<a id="sym-735425"></a>

## URigVMNode::GetParentPinCategories

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 234 · function

```
TArray<FString> URigVMNode::GetParentPinCategories(const FString InCategory,bool bOnlyExisting,bool bIncludeSelf) const
```

AST · строки 234–267

```
236 Если (InCategory.IsEmpty())
238   Возвращает {}
241 Объявляет — const TArray<FString> ExistingCategories = GetPinCategories();
243 Объявляет — TArray<FString> Parts;
244 Вызывает verify(RigVMStringUtils::SplitNodePath(InCategory, Parts))
246 Объявляет — TArray<FString> ParentCategories;
247 Цикл с условием — while(!Parts.IsEmpty())
249   Вызывает ParentCategories.Add(RigVMStringUtils::JoinNodePath(Parts))
250   Вызывает Parts.Pop()
253 Если (!bIncludeSelf)
255   Вызывает ParentCategories.Remove(InCategory)
258 Если (bOnlyExisting)
260   Вызывает ParentCategories.RemoveAll([&ExistingCategories](const FString& InCategory) -> bool { return !ExistingCategories.Contains(InCategory); })
266 Возвращает ParentCategories
```

<a id="sym-735426"></a>

## URigVMNode::GetParentPinCategories::__anon78ba37e20402

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 261 · function

```
bool URigVMNode::GetParentPinCategories::__anon78ba37e20402(const FString& InCategory)
```

Лямбда AST · строки 261–263

```
260 Захват лямбды — [&ExistingCategories]
262 Возвращает !ExistingCategories.Contains(InCategory)
```

<a id="sym-735427"></a>

## URigVMNode::GetPinCategoryDepth

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 269 · function

```
int32 URigVMNode::GetPinCategoryDepth(const FString & InCategory)
```

AST · строки 269–277

```
271 Объявляет — TArray<FString> Parts;
272 Если (RigVMStringUtils::SplitNodePath(InCategory, Parts))
274   Возвращает Parts.Num() - 1
276 Возвращает 0
```

<a id="sym-735428"></a>

## URigVMNode::GetPinsForCategory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 279 · function

```
TArray<URigVMPin * > URigVMNode::GetPinsForCategory(FString InCategory) const
```

AST · строки 279–304

```
281 Вызывает InCategory.TrimStartAndEndInline()
282 Если (InCategory.IsEmpty())
284   Возвращает {}
287 Объявляет — const TArray<URigVMPin*> AllPins = GetAllPinsRecursively();
289 Объявляет — TArray<URigVMPin*> PinsInCategory;
290 Перебор — for(URigVMPin* Pin : AllPins)
292   Если (Pin->GetCategory().Equals(InCategory))
294     Вызывает PinsInCategory.Add(Pin)
298 Вызывает Algo::SortBy(PinsInCategory, [](const URigVMPin* Pin) -> int32 { return Pin->GetIndexInCategory(); })
303 Возвращает PinsInCategory
```

<a id="sym-735429"></a>

## URigVMNode::GetPinsForCategory::__anon78ba37e20502

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 299 · function

```
int32 URigVMNode::GetPinsForCategory::__anon78ba37e20502(const URigVMPin* Pin)
```

Лямбда AST · строки 299–301

```
298 Захват лямбды — []
300 Возвращает Pin->GetIndexInCategory()
```

<a id="sym-735430"></a>

## URigVMNode::IsPinCategoryExpanded

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 306 · function

```
bool URigVMNode::IsPinCategoryExpanded(FString InCategory) const
```

AST · строки 306–317

```
308 Если (InCategory.Equals(FRigVMPinCategory::GetDefaultCategoryName(), ESearchCase::IgnoreCase))
310   Возвращает true
312 Если (const bool* ExpansionState = PinCategoryExpansion.Find(InCategory))
314   Возвращает *ExpansionState
316 Возвращает false
```

<a id="sym-735431"></a>

## URigVMNode::GetNodeLayout

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 319 · function

```
FRigVMNodeLayout URigVMNode::GetNodeLayout(bool bIncludeEmptyCategories) const
```

AST · строки 319–405

```
321 Объявляет — FRigVMNodeLayout Layout;
324 Объявляет — const TArray<URigVMPin*> AllPins = GetAllPinsRecursively();
325 Объявляет — TMap<FString, FRigVMPinCategory> CategoryMap;
326 Перебор — for(const URigVMPin* Pin : AllPins)
328   Если (!Pin->UserDefinedCategory.IsEmpty())
330     Объявляет — FRigVMPinCategory& Category = CategoryMap.FindOrAdd(Pin->UserDefinedCategory);
331     Записывает в Category.Path значение Pin->UserDefinedCategory
332     Вызывает Category.Elements.Add(Pin->GetSegmentPath(true))
337 Перебор — for(const FString& PinCategory : PinCategories)
339   Если (const FRigVMPinCategory* Category = CategoryMap.Find(PinCategory))
341     Объявляет — FRigVMPinCategory CategoryCopy = *Category;
347     Объявляет — TMap<FString,int32> PinPathToIndex;
348     Перебор — for(const FString& PinPath : CategoryCopy.Elements)
350       Объявляет — const int32 Index = CategoryCopy.Elements.Num() + PinPathToIndex.Num();
351       Вызывает PinPathToIndex.Add(PinPath, Index)
353     Перебор — for(const FString& PinPath : CategoryCopy.Elements)
355       Если (const URigVMPin* Pin = FindPin(PinPath))
357         Объявляет — const int32 Index = Pin->GetIndexInCategory();
358         Если (CategoryCopy.Elements.IsValidIndex(Index))
360           Записывает в PinPathToIndex.FindChecked(PinPath) значение Index
365     Вызывает Algo::SortBy(CategoryCopy.Elements, [PinPathToIndex](const FString& PinPath) -> int32 { return PinPathToIndex.FindChecked(PinPath); })
370     Вызывает Layout.Categories.Add(CategoryCopy)
372   Иначе
372     Если (bIncludeEmptyCategories)
374       Объявляет — FRigVMPinCategory EmptyCategory;
375       Записывает в EmptyCategory.Path значение PinCategory
376       Вызывает Layout.Categories.Add(EmptyCategory)
380 Перебор — for(FRigVMPinCategory& Category : Layout.Categories)
382   Записывает в Category.bExpandedByDefault значение IsPinCategoryExpanded(Category.Path)
386 Перебор — for(const URigVMPin* Pin : AllPins)
388   Если (!Pin->GetCategory().IsEmpty() && Pin->GetIndexInCategory() != INDEX_NONE)
390     Объявляет — const FString SegmentPath = Pin->GetSegmentPath(true);
391     Вызывает Layout.PinIndexInCategory.Add(SegmentPath, Pin->GetIndexInCategory())
394   Если (!Pin->DisplayName.IsNone())
396     Если (!Pin->DisplayName.IsEqual(GetDisplayNameForPin(Pin), ENameCase::CaseSensitive))
398       Объявляет — const FString SegmentPath = Pin->GetSegmentPath(true);
399       Вызывает Layout.DisplayNames.Add(SegmentPath, Pin->DisplayName.ToString())
404 Возвращает Layout
```

<a id="sym-735432"></a>

## URigVMNode::GetNodeLayout::__anon78ba37e20602

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 366 · function

```
int32 URigVMNode::GetNodeLayout::__anon78ba37e20602(const FString& PinPath)
```

Лямбда AST · строки 366–368

```
365 Захват лямбды — [PinPathToIndex]
367 Возвращает PinPathToIndex.FindChecked(PinPath)
```

<a id="sym-735433"></a>

## URigVMNode::GetOriginalPinDefaultValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 407 · function

```
FString URigVMNode::GetOriginalPinDefaultValue(const URigVMPin * InPin) const
```

AST · строки 407–494

```
409 Объявляет — const FString CompleteSegmentPath = InPin->GetSegmentPath(true);
410 Если (const FString* CachedOriginalPinDefaultValue = CachedOriginalPinDefaultValues.Find(CompleteSegmentPath))
412   Возвращает *CachedOriginalPinDefaultValue
415 Объявляет — const URigVMPin* RootPin = InPin->GetRootPin();
416 Объявляет — const FString OriginalDefaultValue = GetOriginalDefaultValueForRootPin(RootPin);
417 Если ((RootPin != InPin) && !OriginalDefaultValue.IsEmpty())
419   Операция — struct Local { static FString TraverseArrayElement(TMap<FString, FString>& Cache, const URigVMPin* InPin, const FString& InSegmentPath, const FString& InRemainingSegmentPath, const FString& InDefaultValue) { FString Left = InRemainingSegmentPath, Right; (void)URigVMPin::SplitPinPathAtStart(InRemainingSegmentPath, Left, Right); if(const URigVMPin* SubPin = InPin->FindSubPin(Left)) { const TArray<FString> DefaultValues = URigVMPin::SplitDefaultValue(InDefaultValue); if(DefaultValues.IsValidIndex(SubPin->GetPinIndex())) { const FString SubPinDefaultValue = DefaultValues[SubPin->GetPinIndex()]; return Traverse(Cache, SubPin, URigVMPin::JoinPinPath(InSegmentPath, Left), Right, SubPinDefaultValue); } } return FString(); } static FString TraverseStructMember(TMap<FString, FString>& Cache, const URigVMPin* InPin, const FString& InSegmentPath, const FString& InRemainingSegmentPath, const FString& InDefaultValue) { FString Left = InRemainingSegmentPath, Right; (void)URigVMPin::SplitPinPathAtStart(InRemainingSegmentPath, Left, Right); const TArray<FString> DefaultValues = URigVMPin::SplitDefaultValue(InDefaultValue); for(const FString& DefaultValue : DefaultValues) { FString Name, Value; if (DefaultValue.Split(TEXT("="), &Name, &Value)) { if(Left.Equals(Name, ESearchCase::CaseSensitive)) { if(const URigVMPin* SubPin = InPin->FindSubPin(Left)) { return Traverse(Cache, SubPin, URigVMPin::JoinPinPath(InSegmentPath, Left), Right, Value); } } } } return FString(); } static FString Traverse(TMap<FString, FString>& Cache, const URigVMPin* InPin, const FString& InSegmentPath, const FString& InRemainingSegmentPath, const FString& InDefaultValue) { FString DefaultValue = InDefaultValue; if(!InRemainingSegmentPath.IsEmpty()) { if(InPin->IsArray()) { DefaultValue = TraverseArrayElement(Cache, InPin, InSegmentPath, InRemainingSegmentPath, InDefaultValue); } else if(InPin->IsStruct()) { DefaultValue = TraverseStructMember(Cache, InPin, InSegmentPath, InRemainingSegmentPath, InDefaultValue); } } if(!InDefaultValue.IsEmpty()) { Cache.FindOrAdd(InSegmentPath, InDefaultValue); } return DefaultValue; } }
485   Объявляет — const FString SegmentPath = InPin->GetSegmentPath(false);
486   Возвращает Local::Traverse(CachedOriginalPinDefaultValues, RootPin, RootPin->GetName(), SegmentPath, OriginalDefaultValue)
489 Если (!OriginalDefaultValue.IsEmpty())
491   Вызывает CachedOriginalPinDefaultValues.FindOrAdd(CompleteSegmentPath, OriginalDefaultValue)
493 Возвращает OriginalDefaultValue
```

<a id="sym-735434"></a>

## URigVMNode::GetOriginalPinDefaultValue::Local::TraverseArrayElement

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 421 · function

```
FString URigVMNode::GetOriginalPinDefaultValue::Local::TraverseArrayElement(TMap<FString,FString> & Cache,const URigVMPin * InPin,const FString & InSegmentPath,const FString & InRemainingSegmentPath,const FString & InDefaultValue)
```

AST · строки 421–436

```
423 Объявляет — FString Left = InRemainingSegmentPath, Right;
424 Операция — (void)URigVMPin::SplitPinPathAtStart(InRemainingSegmentPath, Left, Right)
426 Если (const URigVMPin* SubPin = InPin->FindSubPin(Left))
428   Объявляет — const TArray<FString> DefaultValues = URigVMPin::SplitDefaultValue(InDefaultValue);
429   Если (DefaultValues.IsValidIndex(SubPin->GetPinIndex()))
431     Объявляет — const FString SubPinDefaultValue = DefaultValues[SubPin->GetPinIndex()];
432     Возвращает Traverse(Cache, SubPin, URigVMPin::JoinPinPath(InSegmentPath, Left), Right, SubPinDefaultValue)
435 Возвращает FString()
```

<a id="sym-735435"></a>

## URigVMNode::GetOriginalPinDefaultValue::Local::TraverseStructMember

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 438 · function

```
FString URigVMNode::GetOriginalPinDefaultValue::Local::TraverseStructMember(TMap<FString,FString> & Cache,const URigVMPin * InPin,const FString & InSegmentPath,const FString & InRemainingSegmentPath,const FString & InDefaultValue)
```

AST · строки 438–460

```
440 Объявляет — FString Left = InRemainingSegmentPath, Right;
441 Операция — (void)URigVMPin::SplitPinPathAtStart(InRemainingSegmentPath, Left, Right)
443 Объявляет — const TArray<FString> DefaultValues = URigVMPin::SplitDefaultValue(InDefaultValue);
444 Перебор — for(const FString& DefaultValue : DefaultValues)
446   Объявляет — FString Name, Value;
447   Если (DefaultValue.Split(TEXT("="), &Name, &Value))
449     Если (Left.Equals(Name, ESearchCase::CaseSensitive))
451       Если (const URigVMPin* SubPin = InPin->FindSubPin(Left))
453         Возвращает Traverse(Cache, SubPin, URigVMPin::JoinPinPath(InSegmentPath, Left), Right, Value)
459 Возвращает FString()
```

<a id="sym-735436"></a>

## URigVMNode::GetOriginalPinDefaultValue::Local::Traverse

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 462 · function

```
FString URigVMNode::GetOriginalPinDefaultValue::Local::Traverse(TMap<FString,FString> & Cache,const URigVMPin * InPin,const FString & InSegmentPath,const FString & InRemainingSegmentPath,const FString & InDefaultValue)
```

AST · строки 462–482

```
464 Объявляет — FString DefaultValue = InDefaultValue;
465 Если (!InRemainingSegmentPath.IsEmpty())
467   Если (InPin->IsArray())
469     Записывает в DefaultValue значение TraverseArrayElement(Cache, InPin, InSegmentPath, InRemainingSegmentPath, InDefaultValue)
471   Иначе
471     Если (InPin->IsStruct())
473       Записывает в DefaultValue значение TraverseStructMember(Cache, InPin, InSegmentPath, InRemainingSegmentPath, InDefaultValue)
477 Если (!InDefaultValue.IsEmpty())
479   Вызывает Cache.FindOrAdd(InSegmentPath, InDefaultValue)
481 Возвращает DefaultValue
```

<a id="sym-735437"></a>

## URigVMNode::GetPinDefaultValueOverrideState

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 496 · function

```
ERigVMNodeDefaultValueOverrideState::Type URigVMNode::GetPinDefaultValueOverrideState() const
```

AST · строки 496–523

```
498 Объявляет — int32 NumPinsWithDefaultValue = 0;
499 Объявляет — int32 NumPinsWithDefaultValueOverride = 0;
500 Если (CVarRigVMEnablePinOverrides.GetValueOnAnyThread())
502   Перебор — for(const URigVMPin* Pin : Pins)
504     Если (Pin->CanProvideDefaultValue())
506       Операция — NumPinsWithDefaultValue++
507       Если (Pin->HasDefaultValueOverride())
509         Операция — NumPinsWithDefaultValueOverride++
514 Если (NumPinsWithDefaultValueOverride == 0)
516   Возвращает ERigVMNodeDefaultValueOverrideState::None
518 Если (NumPinsWithDefaultValueOverride < NumPinsWithDefaultValue)
520   Возвращает ERigVMNodeDefaultValueOverrideState::SomePins
522 Возвращает ERigVMNodeDefaultValueOverrideState::AllPins
```

<a id="sym-735438"></a>

## URigVMNode::FindPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 525 · function

```
URigVMPin * URigVMNode::FindPin(const FString & InPinPath) const
```

AST · строки 525–584

```
527 Объявляет — FStringView Left, Right;
528 Если (!URigVMPin::SplitPinPathAtStart(InPinPath, Left, Right))
530   Записывает в Left значение InPinPath
533 Перебор — for (URigVMPin* Pin : GetPins())
535   Если (Pin == nullptr)
537     Переходит к следующей итерации — continue;
539   Если (Pin->NameEquals(Left, true))
541     Если (Right.IsEmpty())
543       Возвращает Pin
545     Возвращает Pin->FindSubPinView(Right)
549 Если (Left.StartsWith(URigVMPin::OrphanPinPrefix))
551   Перебор — for (URigVMPin* Pin : OrphanedPins)
553     Если (Pin == nullptr)
555       Переходит к следующей итерации — continue;
557     Если (Pin->GetName() == InPinPath)
559       Возвращает Pin
561     Если (Pin->GetName() == Left)
563       Если (Right.IsEmpty())
565         Возвращает Pin
567       Возвращает Pin->FindSubPinView(Right)
572 Если (Right.IsEmpty())
574   Объявляет — static const FString ExecuteContextNameString = FRigVMStruct::ExecuteContextName.ToString();
575   Объявляет — static const FString ExecutePinNameString = FRigVMStruct::ExecutePinName.ToString();
576   Если (Left.Equals(ExecuteContextNameString, ESearchCase::IgnoreCase) || Left.Equals(ExecutePinNameString, ESearchCase::IgnoreCase))
579     Возвращает FindExecutePin()
583 Возвращает nullptr
```

<a id="sym-735439"></a>

## URigVMNode::FindRootPinByName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 586 · function

```
URigVMPin * URigVMNode::FindRootPinByName(const FName & InPinName) const
```

AST · строки 586–609

```
588 Перебор — for(TObjectPtr<URigVMPin> Pin : Pins)
590   Если (Pin->GetFName().IsEqual(InPinName, ENameCase::CaseSensitive))
592     Возвращает Pin
595 Перебор — for(TObjectPtr<URigVMPin> OrphanedPin : OrphanedPins)
597   Если (OrphanedPin->GetFName().IsEqual(InPinName, ENameCase::CaseSensitive))
599     Возвращает OrphanedPin
603 Если (InPinName == FRigVMStruct::ExecuteContextName || InPinName == FRigVMStruct::ExecutePinName)
606   Возвращает FindExecutePin()
608 Возвращает nullptr
```

<a id="sym-735440"></a>

## URigVMNode::FindExecutePin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 611 · function

```
URigVMPin * URigVMNode::FindExecutePin() const
```

AST · строки 611–621

```
613 Перебор — for(TObjectPtr<URigVMPin> Pin : Pins)
615   Если (Pin && Pin->IsExecuteContext())
617     Возвращает Pin
620 Возвращает nullptr
```

<a id="sym-735441"></a>

## URigVMNode::GetOrphanedPins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 623 · function

```
const TArray<URigVMPin * > & URigVMNode::GetOrphanedPins() const
```

Границы Ctags · строки 623–626

```
625 Возвращает OrphanedPins
```

<a id="sym-735442"></a>

## URigVMNode::GetGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 628 · function

```
URigVMGraph * URigVMNode::GetGraph() const
```

AST · строки 628–639

```
630 Если (URigVMGraph* Graph = Cast<URigVMGraph>(GetOuter()))
632   Возвращает Graph
634 Если (URigVMInjectionInfo* InjectionInfo = GetInjectionInfo())
636   Возвращает InjectionInfo->GetGraph()
638 Возвращает nullptr
```

<a id="sym-735443"></a>

## URigVMNode::GetRootGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 641 · function

```
URigVMGraph * URigVMNode::GetRootGraph() const
```

AST · строки 641–648

```
643 Если (URigVMGraph* Graph = GetGraph())
645   Возвращает Graph->GetRootGraph()
647 Возвращает nullptr
```

<a id="sym-735444"></a>

## URigVMNode::GetGraphDepth

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 650 · function

```
int32 URigVMNode::GetGraphDepth() const
```

AST · строки 650–653

```
652 Возвращает GetGraph()->GetGraphDepth()
```

<a id="sym-735445"></a>

## URigVMNode::GetInjectionInfo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 655 · function

```
URigVMInjectionInfo * URigVMNode::GetInjectionInfo() const
```

AST · строки 655–658

```
657 Возвращает Cast<URigVMInjectionInfo>(GetOuter())
```

<a id="sym-735446"></a>

## URigVMNode::GetNodeTitle

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 660 · function

```
FString URigVMNode::GetNodeTitle() const
```

AST · строки 660–667

```
662 Если (!NodeTitle.IsEmpty())
664   Возвращает NodeTitle
666 Возвращает GetName()
```

<a id="sym-735447"></a>

## URigVMNode::GetNodeTitleRaw

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 669 · function

```
const FString & URigVMNode::GetNodeTitleRaw() const
```

Границы Ctags · строки 669–672

```
671 Возвращает NodeTitle
```

<a id="sym-735448"></a>

## URigVMNode::GetNodeSubTitle

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 674 · function

```
FString URigVMNode::GetNodeSubTitle() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 674–677

```
676 Возвращает FString()
```

<a id="sym-735449"></a>

## URigVMNode::SupportsRenaming

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 679 · function

```
bool URigVMNode::SupportsRenaming() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 679–682

```
681 Возвращает false
```

<a id="sym-735450"></a>

## URigVMNode::GetPosition

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 684 · function

```
FVector2D URigVMNode::GetPosition() const
```

AST · строки 684–687

```
686 Возвращает Position
```

<a id="sym-735451"></a>

## URigVMNode::GetSize

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 689 · function

```
FVector2D URigVMNode::GetSize() const
```

AST · строки 689–692

```
691 Возвращает Size
```

<a id="sym-735452"></a>

## URigVMNode::GetNodeColor

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 694 · function

```
FLinearColor URigVMNode::GetNodeColor() const
```

AST · строки 694–697

```
696 Возвращает NodeColor
```

<a id="sym-735453"></a>

## URigVMNode::GetNodeIcon

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 699 · function

```
FSlateIcon URigVMNode::GetNodeIcon() const
```

AST · строки 699–703

```
701 Объявляет — static FSlateIcon FunctionIcon(FAppStyle::GetAppStyleSetName(), "Kismet.AllClasses.FunctionIcon");
702 Возвращает FunctionIcon
```

<a id="sym-735454"></a>

## URigVMNode::GetToolTipText

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 705 · function

```
FText URigVMNode::GetToolTipText() const
```

AST · строки 705–708

```
707 Возвращает FText::FromName(GetFName())
```

<a id="sym-735455"></a>

## URigVMNode::GetToolTipTextForPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 710 · function

```
FText URigVMNode::GetToolTipTextForPin(const URigVMPin * InPin) const
```

AST · строки 710–714

```
712 Объявляет — const FText NodePinToolTipText = FText::FromName(InPin->GetFName());
713 Возвращает GetTypedToolTipText(InPin, NodePinToolTipText)
```

<a id="sym-735456"></a>

## URigVMNode::GetOriginalDefaultValueForRootPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 716 · function

```
FString URigVMNode::GetOriginalDefaultValueForRootPin(const URigVMPin * InRootPin) const
```

AST · строки 716–720

```
718 Вызывает ensure(InRootPin->IsRootPin())
719 Возвращает FString()
```

<a id="sym-735457"></a>

## URigVMNode::UpdateTraitRootPinNames

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 722 · function

```
void URigVMNode::UpdateTraitRootPinNames()
```

AST · строки 722–737

```
724 Объявляет — TArray<FString> NewTraitRootPinNames;
725 Перебор — for(URigVMPin* Pin : GetPins())
727   Если (Pin->IsTraitPin())
729     Если (URigVMPin* NamePin = Pin->FindSubPin(TEXT("Name")))
731       Записывает в NamePin->DefaultValue значение Pin->GetName()
733     Вызывает NewTraitRootPinNames.Add(Pin->GetName())
736 Записывает в TraitRootPinNames значение NewTraitRootPinNames
```

<a id="sym-735458"></a>

## URigVMNode::IncrementVersion

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 739 · function

```
void URigVMNode::IncrementVersion()
```

AST · строки 739–742

```
741 Операция — NodeVersion++
```

<a id="sym-735459"></a>

## URigVMNode::IsSelected

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 744 · function

```
bool URigVMNode::IsSelected() const
```

AST · строки 744–751

```
746 Если (const URigVMGraph* Graph = GetGraph())
748   Возвращает Graph->IsNodeSelected(GetFName())
750 Возвращает false
```

<a id="sym-735460"></a>

## URigVMNode::IsHighlighted

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 753 · function

```
bool URigVMNode::IsHighlighted() const
```

AST · строки 753–760

```
755 Если (const URigVMGraph* Graph = GetGraph())
757   Возвращает Graph->IsNodeHighlighted(GetFName())
759 Возвращает false
```

<a id="sym-735461"></a>

## URigVMNode::IsInjected

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 762 · function

```
bool URigVMNode::IsInjected() const
```

AST · строки 762–765

```
764 Возвращает Cast<URigVMInjectionInfo>(GetOuter()) != nullptr
```

<a id="sym-735462"></a>

## URigVMNode::IsVisibleInUI

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 767 · function

```
bool URigVMNode::IsVisibleInUI() const
```

AST · строки 767–770

```
769 Возвращает !IsInjected()
```

<a id="sym-735463"></a>

## URigVMNode::IsPure

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 772 · function

```
bool URigVMNode::IsPure() const
```

AST · строки 772–788

```
774 Если (IsMutable())
776   Возвращает false
779 Перебор — for (URigVMPin* Pin : GetPins())
781   Если (Pin->GetDirection() == ERigVMPinDirection::Hidden)
783     Возвращает false
787 Возвращает true
```

<a id="sym-735464"></a>

## URigVMNode::IsMutable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 790 · function

```
bool URigVMNode::IsMutable() const
```

AST · строки 790–800

```
792 Перебор — for (const URigVMPin* Pin : GetPins())
794   Если (Pin->IsExecuteContext())
796     Возвращает true
799 Возвращает false
```

<a id="sym-735465"></a>

## URigVMNode::HasWildCardPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 802 · function

```
bool URigVMNode::HasWildCardPin() const
```

AST · строки 802–812

```
804 Перебор — for (const URigVMPin* Pin : GetPins())
806   Если (Pin->IsWildCard())
808     Возвращает true
811 Возвращает false
```

<a id="sym-735466"></a>

## URigVMNode::IsEvent

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 814 · function

```
bool URigVMNode::IsEvent() const
```

AST · строки 814–817

```
816 Возвращает IsMutable() && !GetEventName().IsNone()
```

<a id="sym-735467"></a>

## URigVMNode::GetEventName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 819 · function

```
FName URigVMNode::GetEventName() const
```

AST · строки 819–822

```
821 Возвращает NAME_None
```

<a id="sym-735468"></a>

## URigVMNode::CanOnlyExistOnce

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 824 · function

```
bool URigVMNode::CanOnlyExistOnce() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 824–827

```
826 Возвращает false
```

<a id="sym-735469"></a>

## URigVMNode::HasInputPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 829 · function

```
bool URigVMNode::HasInputPin(bool bIncludeIO) const
```

AST · строки 829–841

```
831 Если (HasPinOfDirection(ERigVMPinDirection::Input))
833   Возвращает true
835 Если (bIncludeIO)
837   Возвращает HasPinOfDirection(ERigVMPinDirection::IO)
839 Возвращает false
```

<a id="sym-735470"></a>

## URigVMNode::HasIOPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 843 · function

```
bool URigVMNode::HasIOPin() const
```

Возвращает результат HasPinOfDirection с аргументами ERigVMPinDirection::IO. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 843–846

```
845 Возвращает HasPinOfDirection(ERigVMPinDirection::IO)
```

<a id="sym-735471"></a>

## URigVMNode::HasLazyPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 848 · function

```
bool URigVMNode::HasLazyPin(bool bOnlyConsiderPinsWithLinks) const
```

AST · строки 848–862

```
850 Возвращает Pins.ContainsByPredicate([bOnlyConsiderPinsWithLinks](const URigVMPin* Pin) -> bool { if(Pin->IsLazy()) { if(bOnlyConsiderPinsWithLinks) { return Pin->GetLinkedSourcePins(true).Num() > 0; } return true; } return false; })
```

<a id="sym-735472"></a>

## URigVMNode::HasLazyPin::__anon78ba37e20702

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 851 · function

```
bool URigVMNode::HasLazyPin::__anon78ba37e20702(const URigVMPin* Pin)
```

Лямбда AST · строки 851–861

```
850 Захват лямбды — [bOnlyConsiderPinsWithLinks]
852 Если (Pin->IsLazy())
854   Если (bOnlyConsiderPinsWithLinks)
856     Возвращает Pin->GetLinkedSourcePins(true).Num() > 0
858   Возвращает true
860 Возвращает false
```

<a id="sym-735473"></a>

## URigVMNode::HasOutputPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 864 · function

```
bool URigVMNode::HasOutputPin(bool bIncludeIO) const
```

AST · строки 864–875

```
866 Если (HasPinOfDirection(ERigVMPinDirection::Output))
868   Возвращает true
870 Если (bIncludeIO)
872   Возвращает HasPinOfDirection(ERigVMPinDirection::IO)
874 Возвращает false
```

<a id="sym-735474"></a>

## URigVMNode::HasPinOfDirection

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 877 · function

```
bool URigVMNode::HasPinOfDirection(ERigVMPinDirection InDirection) const
```

AST · строки 877–887

```
879 Перебор — for (URigVMPin* Pin : GetPins())
881   Если (Pin->GetDirection() == InDirection)
883     Возвращает true
886 Возвращает false
```

<a id="sym-735475"></a>

## URigVMNode::IsLinkedTo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 889 · function

```
bool URigVMNode::IsLinkedTo(URigVMNode * InNode) const
```

AST · строки 889–911

```
891 Если (InNode == nullptr)
893   Возвращает false
895 Если (InNode == this)
897   Возвращает false
899 Если (GetGraph() != InNode->GetGraph())
901   Возвращает false
903 Перебор — for (URigVMPin* Pin : GetPins())
905   Если (IsLinkedToRecursive(Pin, InNode))
907     Возвращает true
910 Возвращает false
```

<a id="sym-735476"></a>

## URigVMNode::GetStructureHash

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 913 · function

```
uint32 URigVMNode::GetStructureHash() const
```

AST · строки 913–922

```
915 Объявляет — uint32 Hash = GetTypeHash(GetName());
916 Перебор — for(const URigVMPin* Pin : Pins)
918   Объявляет — const uint32 PinHash = Pin->GetStructureHash();
919   Записывает в Hash значение HashCombine(Hash, PinHash)
921 Возвращает Hash
```

<a id="sym-735477"></a>

## URigVMNode::GetTraitPins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 924 · function

```
TArray<URigVMPin * > URigVMNode::GetTraitPins() const
```

AST · строки 924–938

```
926 Объявляет — TArray<URigVMPin*> TraitPins;
927 Вызывает TraitPins.Reserve(TraitRootPinNames.Num())
929 Перебор — for(const FString& TraitRootPinName : TraitRootPinNames)
931   Объявляет — URigVMPin* TraitPin = FindPin(TraitRootPinName);
932   Вызывает check(TraitPin)
934   Вызывает TraitPins.Add(TraitPin)
937 Возвращает TraitPins
```

<a id="sym-735478"></a>

## URigVMNode::IsTraitPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 940 · function

```
bool URigVMNode::IsTraitPin(FName InName) const
```

AST · строки 940–947

```
942 Если (const URigVMPin* Pin = FindPin(InName.ToString()))
944   Возвращает IsTraitPin(Pin)
946 Возвращает false
```

<a id="sym-735479"></a>

## URigVMNode::IsTraitPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 949 · function

```
bool URigVMNode::IsTraitPin(const URigVMPin * InTraitPin) const
```

AST · строки 949–952

```
951 Возвращает FindTrait(InTraitPin) != nullptr
```

<a id="sym-735480"></a>

## URigVMNode::FindTrait

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 954 · function

```
URigVMPin * URigVMNode::FindTrait(const FName & InName,const FString & InSubPinPath) const
```

AST · строки 954–969

```
956 Объявляет — const FString NameString = InName.ToString();
957 Перебор — for(const FString& TraitRootPinName : TraitRootPinNames)
959   Если (TraitRootPinName.Equals(NameString, ESearchCase::CaseSensitive))
961     Если (InSubPinPath.IsEmpty())
963       Возвращает FindPin(TraitRootPinName)
965     Возвращает FindPin(URigVMPin::JoinPinPath(TraitRootPinName, InSubPinPath))
968 Возвращает nullptr
```

<a id="sym-735481"></a>

## URigVMNode::FindTrait

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 971 · function

```
URigVMPin * URigVMNode::FindTrait(const URigVMPin * InTraitPin) const
```

AST · строки 971–982

```
973 Если (InTraitPin)
975   Объявляет — const URigVMPin* RootPin = InTraitPin->GetRootPin();
976   Если (RootPin->GetNode() == this)
978     Возвращает FindTrait(RootPin->GetFName())
981 Возвращает nullptr
```

<a id="sym-735482"></a>

## URigVMNode::GetTraitInstance

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 984 · function

```
TSharedPtr<FStructOnScope> URigVMNode::GetTraitInstance(const FName & InName,bool bUseDefaultValueFromPin) const
```

AST · строки 984–987

```
986 Возвращает GetTraitInstance(FindPin(InName.ToString()), bUseDefaultValueFromPin)
```

<a id="sym-735483"></a>

## URigVMNode::GetTraitInstance

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 989 · function

```
TSharedPtr<FStructOnScope> URigVMNode::GetTraitInstance(const URigVMPin * InTraitPin,bool bUseDefaultValueFromPin) const
```

AST · строки 989–1022

```
991 Если (const URigVMPin* RootPin = FindTrait(InTraitPin))
993   Вызывает check(RootPin->IsStruct())
995   Объявляет — UScriptStruct* ScriptStruct = RootPin->GetScriptStruct();
996   Вызывает check(ScriptStruct->IsChildOf(FRigVMTrait::StaticStruct()))
998   Объявляет — TSharedPtr<FStructOnScope> Scope(new FStructOnScope(ScriptStruct));
999   Объявляет — FRigVMTrait* Trait = (FRigVMTrait*)Scope->GetStructMemory();
1001   Если (bUseDefaultValueFromPin)
1003     Объявляет — const FString DefaultValue = RootPin->GetDefaultValue();
1004     Если (!DefaultValue.IsEmpty())
1006       Объявляет — FRigVMPinDefaultValueImportErrorContext ErrorPipe(ELogVerbosity::Verbose);
1009       Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogExec, ErrorPipe.GetMaxVerbosity())
1010       Вызывает ScriptStruct->ImportText(*DefaultValue, Trait, nullptr, PPF_SerializedAsImportText, &ErrorPipe, ScriptStruct->GetName())
1015   Записывает в Trait->Name значение RootPin->GetName()
1017   Возвращает Scope
1020 Объявляет — static const TSharedPtr<FStructOnScope> EmptyScope;
1021 Возвращает EmptyScope
```

<a id="sym-735484"></a>

## URigVMNode::GetTraitScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 1024 · function

```
UScriptStruct * URigVMNode::GetTraitScriptStruct(const FName & InName) const
```

AST · строки 1024–1027

```
1026 Возвращает GetTraitScriptStruct(FindPin(InName.ToString()))
```

<a id="sym-735485"></a>

## URigVMNode::GetTraitScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 1029 · function

```
UScriptStruct * URigVMNode::GetTraitScriptStruct(const URigVMPin * InTraitPin) const
```

AST · строки 1029–1041

```
1031 Если (const URigVMPin* RootPin = FindTrait(InTraitPin))
1033   Вызывает check(RootPin->IsStruct())
1035   Объявляет — UScriptStruct* ScriptStruct = RootPin->GetScriptStruct();
1036   Вызывает check(ScriptStruct->IsChildOf(FRigVMTrait::StaticStruct()))
1037   Возвращает ScriptStruct
1040 Возвращает nullptr
```

<a id="sym-735486"></a>

## URigVMNode::GetDisplayNameForPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 1043 · function

```
FName URigVMNode::GetDisplayNameForPin(const FString & InPinPath) const
```

AST · строки 1043–1050

```
1045 Если (const URigVMPin* Pin = FindPin(InPinPath))
1047   Возвращает GetDisplayNameForPin(Pin)
1049 Возвращает NAME_None
```

<a id="sym-735487"></a>

## URigVMNode::GetDisplayNameForPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 1052 · function

```
FName URigVMNode::GetDisplayNameForPin(const URigVMPin * InPin) const
```

AST · строки 1052–1075

```
1054 Вызывает check(InPin)
1055 Если (InPin->IsArrayElement())
1057   Возвращает *FString::FromInt(InPin->GetPinIndex())
1059 Если (InPin->IsExecuteContext())
1061   Если (InPin->GetDirection() == ERigVMPinDirection::IO)
1063     Возвращает FRigVMStruct::ExecuteName
1065   Объявляет — const int32 NumExecutePins = static_cast<int32>(Algo::CountIf(GetPins(), [](const URigVMPin* Pin) -> bool { return Pin->IsExecuteContext(); }));
1069   Если (NumExecutePins == 1)
1071     Возвращает FRigVMStruct::ExecuteName
1074 Возвращает GetDisplayNameForStructMember(InPin)
```

<a id="sym-735488"></a>

## URigVMNode::GetDisplayNameForPin::__anon78ba37e20802

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 1066 · function

```
bool URigVMNode::GetDisplayNameForPin::__anon78ba37e20802(const URigVMPin* Pin)
```

Лямбда AST · строки 1066–1068

```
1065 Захват лямбды — []
1067 Возвращает Pin->IsExecuteContext()
```

<a id="sym-735489"></a>

## URigVMNode::GetDisplayNameForStructMember

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 1077 · function

```
FName URigVMNode::GetDisplayNameForStructMember(const URigVMPin * InPin)
```

AST · строки 1077–1118

```
1079 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1080   Если (InPin)
1082     Если (const URigVMPin* ParentPin = InPin->GetParentPin())
1084       Если (const UStruct* Struct = ParentPin->GetScriptStruct())
1086         Если (const FProperty* Property = Struct->FindPropertyByName(InPin->GetFName()))
1088           Объявляет — const FText DisplayNameText = Property->GetDisplayNameText();
1089           Если (!DisplayNameText.IsEmpty())
1091             Возвращает *DisplayNameText.ToString()
1094         Иначе
1097           Объявляет — TSharedPtr<FStructOnScope> TraitScope = InPin->GetTraitInstance();
1098           Если (TraitScope.IsValid())
1100             Объявляет — const FRigVMTrait* VMTrait = (FRigVMTrait*)TraitScope->GetStructMemory();
1101             Записывает в Struct значение VMTrait->GetTraitSharedDataStruct()
1102             Записывает в Property значение Struct != nullptr ? Struct->FindPropertyByName(InPin->GetFName()) : nullptr
1103             Если (Property)
1105               Объявляет — const FText DisplayNameText = Property->GetDisplayNameText();
1106               Если (!DisplayNameText.IsEmpty())
1108                 Возвращает *DisplayNameText.ToString()
1117 Возвращает NAME_None
```

<a id="sym-735490"></a>

## URigVMNode::GetDisplayNameForStructMember

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 1120 · function

```
FName URigVMNode::GetDisplayNameForStructMember(const UStruct * InStruct,const FString & InPath)
```

AST · строки 1120–1137

```
1122 Вызывает check(InStruct)
1123 Если (!InPath.IsEmpty())
1125   Объявляет — FString Left, Right;
1126   Если (!RigVMStringUtils::SplitPinPathAtStart(InPath, Left, Right))
1128     Записывает в Left значение InPath
1131   Если (const FProperty* Property = InStruct->FindPropertyByName(*Left))
1133     Возвращает GetDisplayNameForProperty(Property, Right)
1136 Возвращает NAME_None
```

<a id="sym-735491"></a>

## URigVMNode::GetDisplayNameForProperty

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 1139 · function

```
FName URigVMNode::GetDisplayNameForProperty(const FProperty * InProperty,const FString & InRemainingPath)
```

AST · строки 1139–1162

```
1141 Вызывает check(InProperty)
1143 Объявляет — FText DisplayNameText = InProperty->GetDisplayNameText();
1145 Если (!InRemainingPath.IsEmpty())
1147   Объявляет — const FRigVMPropertyPath PropertyPath(InProperty, InRemainingPath);
1148   Если (PropertyPath.IsValid())
1150     Если (const FProperty* TailProperty = PropertyPath.GetTailProperty())
1152       Записывает в DisplayNameText значение TailProperty->GetDisplayNameText()
1157 Если (DisplayNameText.IsEmpty())
1159   Возвращает NAME_None
1161 Возвращает *DisplayNameText.ToString()
```

<a id="sym-735492"></a>

## URigVMNode::GetCategoryForPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 1164 · function

```
FString URigVMNode::GetCategoryForPin(const FString & InPinPath) const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1164–1167

```
1166 Возвращает FString()
```

<a id="sym-735493"></a>

## URigVMNode::GetIndexInCategoryForPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 1169 · function

```
int32 URigVMNode::GetIndexInCategoryForPin(const FString & InPinPath) const
```

AST · строки 1169–1172

```
1171 Возвращает INDEX_NONE
```

<a id="sym-735494"></a>

## URigVMNode::GetTypedToolTipText

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 1174 · function

```
FText URigVMNode::GetTypedToolTipText(const URigVMPin * InPin,const FText & ToolTipBody) const
```

AST · строки 1174–1202

```
1176 Объявляет — FText PinTypeText = FText::GetEmpty();
1178 Если (UObject* PinTypeObject = InPin->GetCPPTypeObject())
1180   Если (const UField* Field = Cast<const UField>(PinTypeObject))
1182     Записывает в PinTypeText значение Field->GetDisplayNameText()
1184   Иначе
1186     Записывает в PinTypeText значение FText::FromName(PinTypeObject->GetFName())
1189 Иначе
1191   Записывает в PinTypeText значение FText::FromString(InPin->GetCPPType())
1194 Если (!ToolTipBody.IsEmptyOrWhitespace())
1196   Возвращает FText::Format(INVTEXT("{0}\n{1}"), ToolTipBody, PinTypeText)
1198 Иначе
1200   Возвращает PinTypeText
```

<a id="sym-735495"></a>

## URigVMNode::FindFunctionForNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 1204 · function

```
URigVMLibraryNode * URigVMNode::FindFunctionForNode() const
```

AST · строки 1204–1217

```
1206 Объявляет — const UObject* Subject = this;
1207 Цикл с условием — while (Subject->GetOuter() && !Subject->GetOuter()->IsA<URigVMFunctionLibrary>())
1209   Записывает в Subject значение Subject->GetOuter()
1210   Если (Subject == nullptr)
1212     Возвращает nullptr
1216 Возвращает const_cast<URigVMLibraryNode*>(Cast<URigVMLibraryNode>(Subject))
```

<a id="sym-735496"></a>

## URigVMNode::IsLinkedToRecursive

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 1219 · function

```
bool URigVMNode::IsLinkedToRecursive(URigVMPin * InPin,URigVMNode * InNode) const
```

AST · строки 1219–1243

```
1221 Перебор — for (URigVMPin* LinkedPin : InPin->GetLinkedSourcePins())
1223   Если (LinkedPin->GetNode() == InNode)
1225     Возвращает true
1228 Перебор — for (URigVMPin* LinkedPin : InPin->GetLinkedTargetPins())
1230   Если (LinkedPin->GetNode() == InNode)
1232     Возвращает true
1235 Перебор — for (URigVMPin* SubPin : InPin->GetSubPins())
1237   Если (IsLinkedToRecursive(SubPin, InNode))
1239     Возвращает true
1242 Возвращает false
```

<a id="sym-735497"></a>

## URigVMNode::GetLinks

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 1245 · function

```
TArray<URigVMLink * > URigVMNode::GetLinks() const
```

AST · строки 1245–1267

```
1247 Объявляет — TArray<URigVMLink*> Links;
1249 Операция — struct Local { static void Traverse(URigVMPin* InPin, TArray<URigVMLink*>& Links) { Links.Append(InPin->GetLinks()); for (URigVMPin* SubPin : InPin->GetSubPins()) { Local::Traverse(SubPin, Links); } } }
1261 Перебор — for (URigVMPin* Pin : GetPins())
1263   Вызывает Local::Traverse(Pin, Links)
1266 Возвращает Links
```

<a id="sym-735498"></a>

## URigVMNode::GetLinks::Local::Traverse

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 1251 · function

```
void URigVMNode::GetLinks::Local::Traverse(URigVMPin * InPin,TArray<URigVMLink * > & Links)
```

AST · строки 1251–1258

```
1253 Вызывает Links.Append(InPin->GetLinks())
1254 Перебор — for (URigVMPin* SubPin : InPin->GetSubPins())
1256   Вызывает Local::Traverse(SubPin, Links)
```

<a id="sym-735499"></a>

## URigVMNode::GetLinkedSourceNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 1269 · function

```
TArray<URigVMNode * > URigVMNode::GetLinkedSourceNodes() const
```

AST · строки 1269–1277

```
1271 Объявляет — TArray<URigVMNode*> Nodes;
1272 Перебор — for (URigVMPin* Pin : GetPins())
1274   Вызывает GetLinkedNodesRecursive(Pin, true, Nodes)
1276 Возвращает Nodes
```

<a id="sym-735500"></a>

## URigVMNode::GetLinkedTargetNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 1279 · function

```
TArray<URigVMNode * > URigVMNode::GetLinkedTargetNodes() const
```

AST · строки 1279–1287

```
1281 Объявляет — TArray<URigVMNode*> Nodes;
1282 Перебор — for (URigVMPin* Pin : GetPins())
1284   Вызывает GetLinkedNodesRecursive(Pin, false, Nodes)
1286 Возвращает Nodes
```

<a id="sym-735501"></a>

## URigVMNode::GetLinkedNodesRecursive

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 1289 · function

```
void URigVMNode::GetLinkedNodesRecursive(URigVMPin * InPin,bool bLookForSources,TArray<URigVMNode * > & OutNodes) const
```

AST · строки 1289–1300

```
1291 Объявляет — TArray<URigVMPin*> LinkedPins = bLookForSources ? InPin->GetLinkedSourcePins() : InPin->GetLinkedTargetPins();
1292 Перебор — for (URigVMPin* LinkedPin : LinkedPins)
1294   Вызывает OutNodes.AddUnique(LinkedPin->GetNode())
1296 Перебор — for (URigVMPin* SubPin : InPin->GetSubPins())
1298   Вызывает GetLinkedNodesRecursive(SubPin, bLookForSources, OutNodes)
```

<a id="sym-735502"></a>

## URigVMNode::InvalidateCache

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 1302 · function

```
void URigVMNode::InvalidateCache()
```

AST · строки 1302–1306

```
1304 Вызывает CachedOriginalPinDefaultValues.Reset()
1305 Вызывает IncrementVersion()
```

<a id="sym-735503"></a>

## URigVMNode::GetInstructionsForVM

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 1308 · function

```
const TArray<int32> & URigVMNode::GetInstructionsForVM(const FRigVMExtendedExecuteContext & Context,URigVM * InVM,const FRigVMASTProxy & InProxy) const
```

Границы Ctags · строки 1308–1315

```
1310 Если (const FProfilingCache* Cache = UpdateProfilingCacheIfNeeded(Context, InVM, InProxy))
1312   Возвращает Cache->Instructions
1314 Возвращает EmptyInstructionArray
```

<a id="sym-735504"></a>

## URigVMNode::GetInstructionsForVMImpl

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 1317 · function

```
TArray<int32> URigVMNode::GetInstructionsForVMImpl(const FRigVMExtendedExecuteContext & Context,URigVM * InVM,const FRigVMASTProxy & InProxy) const
```

AST · строки 1317–1340

```
1319 Объявляет — TArray<int32> Instructions;
1321 Ветка препроцессора — #if WITH_EDITOR
1323   Если (InVM == nullptr)
1325     Возвращает Instructions
1328   Если (InProxy.IsValid())
1330     Объявляет — const FRigVMASTProxy Proxy = InProxy.GetChild((UObject*)this);
1331     Возвращает InVM->GetByteCode().GetAllInstructionIndicesForCallstack(Proxy.GetCallstack().GetStack())
1333   Иначе
1335     Возвращает InVM->GetByteCode().GetAllInstructionIndicesForSubject((URigVMNode*)this)
1337   Ветка препроцессора — #else
1338     Возвращает Instructions
```

<a id="sym-735505"></a>

## URigVMNode::GetInstructionVisitedCount

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 1342 · function

```
int32 URigVMNode::GetInstructionVisitedCount(const FRigVMExtendedExecuteContext & Context,URigVM * InVM,const FRigVMASTProxy & InProxy) const
```

AST · строки 1342–1354

```
1344 Ветка препроцессора — #if WITH_EDITOR
1345   Если (InVM)
1347     Если (const FProfilingCache* Cache = UpdateProfilingCacheIfNeeded(Context, InVM, InProxy))
1349       Возвращает Cache->VisitedCount
1353 Возвращает 0
```

<a id="sym-735506"></a>

## URigVMNode::GetInstructionMicroSeconds

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 1356 · function

```
double URigVMNode::GetInstructionMicroSeconds(const FRigVMExtendedExecuteContext & Context,URigVM * InVM,const FRigVMASTProxy & InProxy) const
```

AST · строки 1356–1368

```
1358 Ветка препроцессора — #if WITH_EDITOR
1359   Если (InVM)
1361     Если (const FProfilingCache* Cache = UpdateProfilingCacheIfNeeded(Context, InVM, InProxy))
1363       Возвращает Cache->MicroSeconds
1367 Возвращает -1.0
```

<a id="sym-735507"></a>

## URigVMNode::IsLoopNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 1370 · function

```
bool URigVMNode::IsLoopNode() const
```

AST · строки 1370–1384

```
1372 Если (IsControlFlowNode())
1374   Объявляет — const TArray<FName>& Blocks = GetControlFlowBlocks();
1375   Если (Blocks.Num() == 2 && Blocks[1] == FRigVMStruct::ForLoopCompletedPinName)
1379     Возвращает Blocks[0] == FRigVMStruct::ExecuteContextName || Blocks[0] == FRigVMStruct::ExecutePinName
1383 Возвращает false
```

<a id="sym-735508"></a>

## URigVMNode::IsControlFlowNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 1386 · function

```
bool URigVMNode::IsControlFlowNode() const
```

AST · строки 1386–1389

```
1388 Возвращает !GetControlFlowBlocks().IsEmpty()
```

<a id="sym-735509"></a>

## URigVMNode::GetControlFlowBlocks

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 1391 · function

```
const TArray<FName> & URigVMNode::GetControlFlowBlocks() const
```

Границы Ctags · строки 1391–1395

```
1393 Объявляет — static const TArray<FName> EmptyArray;
1394 Возвращает EmptyArray
```

<a id="sym-735510"></a>

## URigVMNode::IsControlFlowBlockSliced

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 1397 · function

```
const bool URigVMNode::IsControlFlowBlockSliced(const FName & InBlockName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1397–1400

```
1399 Возвращает false
```

<a id="sym-735511"></a>

## URigVMNode::IsWithinLoop

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 1402 · function

```
bool URigVMNode::IsWithinLoop() const
```

AST · строки 1402–1434

```
1404 Объявляет — TArray<URigVMNode*> SourceNodes;
1405 Перебор — for(const URigVMPin* Pin : Pins)
1407   Объявляет — const TArray<URigVMPin*> SourcePins = Pin->GetLinkedSourcePins(true);
1408   Перебор — for(const URigVMPin* SourcePin : SourcePins)
1410     Если (SourcePin->GetNode()->IsLoopNode())
1412       Если (!SourcePin->IsExecuteContext() || SourcePin->GetFName() != FRigVMStruct::ForLoopCompletedPinName)
1414         Возвращает true
1419   Перебор — for (const URigVMPin* SourcePin : SourcePins)
1421     Вызывает SourceNodes.AddUnique(SourcePin->GetNode())
1425 Перебор — for(const URigVMNode* SourceNode : SourceNodes)
1427   Если (SourceNode->IsWithinLoop())
1429     Возвращает true
1433 Возвращает false
```

<a id="sym-735512"></a>

## URigVMNode::GetSupportedWorkflows

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 1436 · function

```
TArray<FRigVMUserWorkflow> URigVMNode::GetSupportedWorkflows(ERigVMUserWorkflowType InType,const UObject * InSubject) const
```

AST · строки 1436–1449

```
1438 Если (InSubject == nullptr)
1440   Записывает в InSubject значение this
1443 Объявляет — const UScriptStruct* Struct = nullptr;
1444 Если (const URigVMUnitNode* UnitNode = Cast<URigVMUnitNode>(this))
1446   Записывает в Struct значение UnitNode->GetScriptStruct()
1448 Возвращает URigVMUserWorkflowRegistry::Get()->GetWorkflows(InType, Struct, InSubject)
```

<a id="sym-735513"></a>

## URigVMNode::HasEarlyExitMarker

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 1451 · function

```
bool URigVMNode::HasEarlyExitMarker() const
```

AST · строки 1451–1454

```
1453 Возвращает bHasEarlyExitMarker
```

<a id="sym-735514"></a>

## URigVMNode::SetHasEarlyExitMarker

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 1456 · function

```
void URigVMNode::SetHasEarlyExitMarker(const bool bValue)
```

AST · строки 1456–1471

```
1458 Если (bHasEarlyExitMarker == bValue)
1460   Завершает вызов без значения
1462 Записывает в bHasEarlyExitMarker значение bValue
1464 Объявляет — URigVMGraph* Graph = GetGraph();
1465 Если (Graph == nullptr)
1467   Завершает вызов без значения
1470 Вызывает Graph->Notify(ERigVMGraphNotifType::NodeEarlyExitChanged, this)
```

<a id="sym-735515"></a>

## URigVMNode::IsExcludedByEarlyExit

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 1473 · function

```
bool URigVMNode::IsExcludedByEarlyExit() const
```

AST · строки 1473–1476

```
1475 Возвращает bIsExcludedByEarlyExit
```

<a id="sym-735516"></a>

## URigVMNode::SetIsExcludedByEarlyExit

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 1478 · function

```
void URigVMNode::SetIsExcludedByEarlyExit(bool bIsExcluded)
```

Выполняет присваивание bIsExcludedByEarlyExit из bIsExcluded. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1478–1481

```
1480 Записывает в bIsExcludedByEarlyExit значение bIsExcluded
```

<a id="sym-735517"></a>

## URigVMNode::IsAggregate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 1483 · function

```
bool URigVMNode::IsAggregate() const
```

AST · строки 1483–1508

```
1485 Ветка препроцессора — #if UE_RIGVM_AGGREGATE_NODES_ENABLED
1486   Объявляет — const TArray<URigVMPin*> AggregateInputs = GetAggregateInputs();
1487   Объявляет — const TArray<URigVMPin*> AggregateOutputs = GetAggregateOutputs();
1489   Если ((AggregateInputs.Num() == 2 && AggregateOutputs.Num() == 1) || (AggregateInputs.Num() == 1 && AggregateOutputs.Num() == 2))
1492     Объявляет — TArray<URigVMPin*> AggregateAll = AggregateInputs;
1493     Вызывает AggregateAll.Append(AggregateOutputs)
1494     Цикл — for (int32 i = 1; i < 3; ++i)
1496       Если (AggregateAll[0]->GetCPPType() != AggregateAll[i]->GetCPPType() || AggregateAll[0]->GetCPPTypeObject() != AggregateAll[i]->GetCPPTypeObject())
1499         Возвращает false
1503     Возвращает true
1507 Возвращает false
```

<a id="sym-735518"></a>

## URigVMNode::GetFirstAggregatePin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 1510 · function

```
URigVMPin * URigVMNode::GetFirstAggregatePin() const
```

AST · строки 1510–1525

```
1512 Ветка препроцессора — #if UE_RIGVM_AGGREGATE_NODES_ENABLED
1513   Объявляет — const TArray<URigVMPin*> Inputs = GetAggregateInputs();
1514   Объявляет — const TArray<URigVMPin*> Outputs = GetAggregateOutputs();
1515   Если (Inputs.Num() == 2 && Outputs.Num() == 1)
1517     Возвращает Inputs[0]
1519   Если (Inputs.Num() == 1 && Outputs.Num() == 2)
1521     Возвращает Outputs[0]
1524 Возвращает nullptr
```

<a id="sym-735519"></a>

## URigVMNode::GetSecondAggregatePin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 1527 · function

```
URigVMPin * URigVMNode::GetSecondAggregatePin() const
```

AST · строки 1527–1542

```
1529 Ветка препроцессора — #if UE_RIGVM_AGGREGATE_NODES_ENABLED
1530   Объявляет — const TArray<URigVMPin*> Inputs = GetAggregateInputs();
1531   Объявляет — const TArray<URigVMPin*> Outputs = GetAggregateOutputs();
1532   Если (Inputs.Num() == 2 && Outputs.Num() == 1)
1534     Возвращает Inputs[1]
1536   Если (Inputs.Num() == 1 && Outputs.Num() == 2)
1538     Возвращает Outputs[1]
1541 Возвращает nullptr
```

<a id="sym-735520"></a>

## URigVMNode::GetOppositeAggregatePin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 1544 · function

```
URigVMPin * URigVMNode::GetOppositeAggregatePin() const
```

AST · строки 1544–1559

```
1546 Ветка препроцессора — #if UE_RIGVM_AGGREGATE_NODES_ENABLED
1547   Объявляет — const TArray<URigVMPin*> Inputs = GetAggregateInputs();
1548   Объявляет — const TArray<URigVMPin*> Outputs = GetAggregateOutputs();
1549   Если (Inputs.Num() == 2 && Outputs.Num() == 1)
1551     Возвращает Outputs[0]
1553   Если (Inputs.Num() == 1 && Outputs.Num() == 2)
1555     Возвращает Inputs[0]
1558 Возвращает nullptr
```

<a id="sym-735521"></a>

## URigVMNode::IsInputAggregate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 1561 · function

```
bool URigVMNode::IsInputAggregate() const
```

AST · строки 1561–1564

```
1563 Возвращает GetAggregateInputs().Num() == 2
```

<a id="sym-735522"></a>

## URigVMNode::UpdateProfilingCacheIfNeeded

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMNode.cpp, строка 1568 · function

```
const URigVMNode::FProfilingCache * URigVMNode::UpdateProfilingCacheIfNeeded(const FRigVMExtendedExecuteContext & Context,URigVM * InVM,const FRigVMASTProxy & InProxy) const
```

AST · строки 1568–1620

```
1570 Если (InVM == nullptr)
1572   Возвращает nullptr
1575 Объявляет — const uint32 VMHash = HashCombine(GetTypeHash(InVM), GetTypeHash(Context.GetNumExecutions()));
1576 Если (VMHash != ProfilingHash)
1578   Вызывает ProfilingCache.Reset()
1580 Записывает в ProfilingHash значение VMHash
1582 Объявляет — const uint32 ProxyHash = InProxy.IsValid() ? GetTypeHash(InProxy) : GetTypeHash(this);
1584 Объявляет — const TSharedPtr<FProfilingCache>* ExistingCache = ProfilingCache.Find(ProxyHash);
1585 Если (ExistingCache)
1587   Возвращает ExistingCache->Get()
1590 Объявляет — TSharedPtr<FProfilingCache> Cache(new FProfilingCache);
1592 Записывает в Cache->Instructions значение GetInstructionsForVMImpl(Context, InVM, InProxy)
1593 Записывает в Cache->VisitedCount значение 0
1594 Записывает в Cache->MicroSeconds значение -1.0
1596 Если (Cache->Instructions.Num() > 0)
1598   Перебор — for(const int32 Instruction : Cache->Instructions)
1600     Объявляет — const int32 CountPerInstruction = InVM->GetInstructionVisitedCount(Context, Instruction);
1601     Обновляет Cache->VisitedCount операцией += с CountPerInstruction
1603     Объявляет — const double MicroSecondsPerInstruction = InVM->GetInstructionMicroSeconds(Context, Instruction);
1604     Если (MicroSecondsPerInstruction >= 0.0)
1606       Если (Cache->MicroSeconds < 0.0)
1608         Записывает в Cache->MicroSeconds значение MicroSecondsPerInstruction
1610       Иначе
1612         Обновляет Cache->MicroSeconds операцией += с MicroSecondsPerInstruction
1618 Вызывает ProfilingCache.Add(ProxyHash, Cache)
1619 Возвращает Cache.Get()
1619 Операция — ;
```

<a id="sym-735523"></a>

## URigVMInjectionInfo::GetGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 40 · function

```
URigVMGraph * URigVMInjectionInfo::GetGraph() const
```

AST · строки 40–47

```
42 Если (URigVMPin* Pin = GetPin())
44   Возвращает Pin->GetGraph()
46 Возвращает nullptr
```

<a id="sym-735524"></a>

## URigVMInjectionInfo::GetPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 49 · function

```
URigVMPin * URigVMInjectionInfo::GetPin() const
```

AST · строки 49–52

```
51 Возвращает Cast<URigVMPin>(GetOuter())
```

<a id="sym-735525"></a>

## URigVMInjectionInfo::GetWeakInfo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 54 · function

```
URigVMInjectionInfo::FWeakInfo URigVMInjectionInfo::GetWeakInfo() const
```

AST · строки 54–68

```
56 Объявляет — FWeakInfo Info;
57 Записывает в Info.bInjectedAsInput значение bInjectedAsInput
58 Записывает в Info.Node значение Node
59 Ветка препроцессора — #if WITH_EDITOR
60   Если (!Node)
62     Записывает в Info.Node значение UnitNode_DEPRECATED
65 Записывает в Info.InputPinName значение InputPin != nullptr ? InputPin->GetFName() : NAME_None
66 Записывает в Info.OutputPinName значение OutputPin != nullptr ? OutputPin->GetFName() : NAME_None
67 Возвращает Info
```

<a id="sym-735526"></a>

## URigVMPin::Serialize

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 73 · function

```
void URigVMPin::Serialize(FArchive & Ar)
```

AST · строки 73–78

```
75 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
77 Вызывает Super::Serialize(Ar)
```

<a id="sym-735527"></a>

## URigVMPin::PostLoad

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 80 · function

```
void URigVMPin::PostLoad()
```

AST · строки 80–108

```
82 Вызывает Super::PostLoad()
85 Перебор — for (const TObjectPtr<URigVMPin>& SubPin : SubPins)
87   Если (SubPin)
89     Вызывает SubPin->ConditionalPostLoad()
93 Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::RigVMPinDefaultValueObjectPtr)
95   Если (IsUObject() && DefaultValueObject == nullptr)
98     Объявляет — FSoftObjectPath SoftObjectPath(DefaultValue.TrimQuotes());
99     Записывает в DefaultValueObject значение SoftObjectPath.ResolveObject()
100     Если (!SoftObjectPath.IsNull())
103       Вызывает UE_CLOGF(DefaultValueObject == nullptr, LogRigVMDeveloper, Display, "Could not resolve legacy text pin reference to '%ls'", *SoftObjectPath.ToString())
105     Вызывает DefaultValue.Empty()
```

<a id="sym-735528"></a>

## URigVMPin::SplitPinPathAtStart

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 110 · function

```
bool URigVMPin::SplitPinPathAtStart(const FString & InPinPath,FString & LeftMost,FString & Right)
```

Возвращает результат RigVMStringUtils::SplitPinPathAtStart с аргументами InPinPath, LeftMost, Right. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает RigVMStringUtils::SplitPinPathAtStart(InPinPath, LeftMost, Right)
```

<a id="sym-735529"></a>

## URigVMPin::SplitPinPathAtStart

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 115 · function

```
bool URigVMPin::SplitPinPathAtStart(FStringView InPinPath,FStringView & LeftMost,FStringView & Right)
```

Возвращает результат RigVMStringUtils::SplitPinPathAtStart с аргументами InPinPath, LeftMost, Right. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает RigVMStringUtils::SplitPinPathAtStart(InPinPath, LeftMost, Right)
```

<a id="sym-735530"></a>

## URigVMPin::SplitPinPathAtEnd

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 120 · function

```
bool URigVMPin::SplitPinPathAtEnd(const FString & InPinPath,FString & Left,FString & RightMost)
```

Возвращает результат RigVMStringUtils::SplitPinPathAtEnd с аргументами InPinPath, Left, RightMost. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает RigVMStringUtils::SplitPinPathAtEnd(InPinPath, Left, RightMost)
```

<a id="sym-735531"></a>

## URigVMPin::SplitPinPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 125 · function

```
bool URigVMPin::SplitPinPath(const FString & InPinPath,TArray<FString> & Parts)
```

Возвращает результат RigVMStringUtils::SplitPinPath с аргументами InPinPath, Parts. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает RigVMStringUtils::SplitPinPath(InPinPath, Parts)
```

<a id="sym-735532"></a>

## URigVMPin::JoinPinPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 130 · function

```
FString URigVMPin::JoinPinPath(const FString & Left,const FString & Right)
```

Возвращает результат RigVMStringUtils::JoinPinPath с аргументами Left, Right. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает RigVMStringUtils::JoinPinPath(Left, Right)
```

<a id="sym-735533"></a>

## URigVMPin::JoinPinPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 135 · function

```
FString URigVMPin::JoinPinPath(const TArray<FString> & InParts)
```

Возвращает результат RigVMStringUtils::JoinPinPath с аргументами InParts. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает RigVMStringUtils::JoinPinPath(InParts)
```

<a id="sym-735534"></a>

## URigVMPin::SplitDefaultValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 140 · function

```
TArray<FString> URigVMPin::SplitDefaultValue(const FString & InDefaultValue)
```

Возвращает результат RigVMStringUtils::SplitDefaultValue с аргументами InDefaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает RigVMStringUtils::SplitDefaultValue(InDefaultValue)
```

<a id="sym-735535"></a>

## URigVMPin::GetDefaultValueForArray

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 145 · function

```
FString URigVMPin::GetDefaultValueForArray(TConstArrayView<FString> DefaultValues)
```

AST · строки 145–159

```
147 Объявляет — TStringBuilder<256> Builder;
148 Операция — Builder << TCHAR('(')
149 Если (DefaultValues.Num())
151   Операция — Builder << DefaultValues[0]
152   Перебор — for (const FString& CurrentDefaultValue : DefaultValues.Slice(1, DefaultValues.Num() - 1))
154     Операция — Builder << TCHAR(',') << CurrentDefaultValue
157 Операция — Builder << TCHAR(')')
158 Возвращает FString(Builder)
```

<a id="sym-735536"></a>

## URigVMPin::URigVMPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 161 · function

```
URigVMPin::URigVMPin()
```

AST · строки 161–192

```
162 Инициализирует — : Direction(ERigVMPinDirection::Invalid) , bIsExpanded(false) , bIsConstant(false) , bIsInputVariable(false) , bRequiresWatch(false) , bIsDynamicArray(false) , bIsLazy(false) , CPPType(FString()) , CPPTypeObject(nullptr) , CPPTypeObjectPath(NAME_None) , DefaultValue(FString()) , DefaultValueType(ERigVMPinDefaultValueType::AutoDetect) , CustomWidgetName(NAME_None) , IndexInCategory(INDEX_NONE) , BoundVariablePath_DEPRECATED() , PinVersion(0) , CombinedPinVersion(0) , LastKnownTypeIndex(INDEX_NONE) , CachedIsStringType(this) , CachedDefaultValue(this) , CachedAdaptedDefaultValue(this) , CachedCPPTypeObjectHash(this) , CachedShowInDetailsPanelOnly(this) , CachedPinPath(this) , CachedPinPathWithNodePath(this) , CachedPinCategory(this) , CachedDisplayName(this) , CachedDefaultValueOverride(this) , CachedHasOriginalDefaultValue(this)
191 Пустое тело функции.
```

<a id="sym-735537"></a>

## URigVMPin::NameEquals

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 194 · function

```
bool URigVMPin::NameEquals(FStringView InName,bool bFollowCoreRedirectors) const
```

AST · строки 194–245

```
196 Если (InName.Equals(GetName(), ESearchCase::IgnoreCase))
198   Возвращает true
200 Ветка препроцессора — #if WITH_EDITOR
201   Если (bFollowCoreRedirectors)
203     Объявляет — UScriptStruct* Struct = nullptr;
204     Если (const URigVMPin* ParentPin = GetParentPin())
206       Записывает в Struct значение ParentPin->GetScriptStruct()
208     Иначе
208       Если (const URigVMUnitNode* UnitNode = Cast<URigVMUnitNode>(GetNode()))
210         Записывает в Struct значение UnitNode->GetScriptStruct()
213     Если (Struct)
215       Операция — typedef TPair<FName, FString> FRedirectPinPair;
216       Объявляет — const FRedirectPinPair Key(Struct->GetFName(), InName);
217       Объявляет — static FRWLock RedirectedPinNamesLock;
218       Объявляет — static TMap<FRedirectPinPair, FName> RedirectedPinNames;
220       Объявляет — FWriteScopeLock ScopeLock(RedirectedPinNamesLock);
221       Если (const FName* RedirectedNamePtr = RedirectedPinNames.Find(Key))
223         Если (RedirectedNamePtr->IsNone())
225           Возвращает false
227         Возвращает NameEquals(*RedirectedNamePtr->ToString(), false)
230       Объявляет — const FCoreRedirectObjectName OldObjectName(FName(InName), Struct->GetFName(), *Struct->GetOutermost()->GetPathName());
231       Объявляет — const FCoreRedirectObjectName NewObjectName = FCoreRedirects::GetRedirectedName(ECoreRedirectFlags::Type_Property, OldObjectName);
232       Если (OldObjectName != NewObjectName)
234         Вызывает RedirectedPinNames.Add(Key, NewObjectName.ObjectName)
236         Объявляет — const FString RedirectedName = NewObjectName.ObjectName.ToString();
237         Возвращает NameEquals(RedirectedName, false)
240       Вызывает RedirectedPinNames.Add(Key, NAME_None)
244 Возвращает false
```

<a id="sym-735538"></a>

## URigVMPin::GetPinPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 247 · function

```
FString URigVMPin::GetPinPath(bool bUseNodePath) const
```

AST · строки 247–268

```
249 Объявляет — TRigVMModelCachedValue<URigVMPin, FString>& Cache = bUseNodePath ? CachedPinPathWithNodePath : CachedPinPath;
250 Если (Cache.IsValid())
252   Возвращает Cache.GetValue()
255 Вызывает Cache.ResetCachedValue()
257 Если (const URigVMPin* ParentPin = GetParentPin())
259   Записывает в Cache значение JoinPinPath(ParentPin->GetPinPath(bUseNodePath), GetName())
261 Иначе
261   Если (const URigVMNode* Node = GetNode())
263     Записывает в Cache значение JoinPinPath(Node->GetNodePath(bUseNodePath), GetName())
266 Объявляет — static const FString EmptyPinPath;
267 Возвращает Cache.Get(EmptyPinPath)
```

<a id="sym-735539"></a>

## URigVMPin::GetSubPinPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 270 · function

```
FString URigVMPin::GetSubPinPath(const URigVMPin * InParentPin,bool bIncludeParentPinName) const
```

AST · строки 270–287

```
272 Если (const URigVMPin* ParentPin = GetParentPin())
274   Если (ParentPin == InParentPin)
276     Если (bIncludeParentPinName)
278       Возвращает JoinPinPath(ParentPin->GetName(),GetName())
281   Иначе
283     Возвращает JoinPinPath(ParentPin->GetSubPinPath(InParentPin, bIncludeParentPinName), GetName())
286 Возвращает GetName()
```

<a id="sym-735540"></a>

## URigVMPin::GetCategory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 289 · function

```
FString URigVMPin::GetCategory() const
```

AST · строки 289–313

```
291 Если (UserDefinedCategory.IsEmpty())
293   Если (CachedPinCategory.IsValid())
295     Возвращает CachedPinCategory.GetValue()
298   Вызывает CachedPinCategory.ResetCachedValue()
300   Если (const URigVMNode* Node = GetNode())
302     Объявляет — const FString CategoryFromNode = Node->GetCategoryForPin(this->GetSegmentPath(true));
303     Если (!CategoryFromNode.IsEmpty())
305       Записывает в CachedPinCategory значение CategoryFromNode
309   Объявляет — static const FString EmptyCategory;
310   Возвращает CachedPinCategory.Get(EmptyCategory)
312 Возвращает UserDefinedCategory
```

<a id="sym-735541"></a>

## URigVMPin::GetIndexInCategory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 315 · function

```
int32 URigVMPin::GetIndexInCategory() const
```

AST · строки 315–329

```
317 Если (IndexInCategory == INDEX_NONE)
319   Если (const URigVMNode* Node = GetNode())
321     Объявляет — int32 IndexFromNode = Node->GetIndexInCategoryForPin(this->GetSegmentPath(true));
322     Если (IndexFromNode != INDEX_NONE)
324       Возвращает IndexFromNode
328 Возвращает IndexInCategory
```

<a id="sym-735542"></a>

## URigVMPin::GetSegmentPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 331 · function

```
FString URigVMPin::GetSegmentPath(bool bIncludeRootPin) const
```

AST · строки 331–350

```
333 Объявляет — URigVMPin* ParentPin = GetParentPin();
334 Если (ParentPin)
336   Объявляет — FString ParentSegmentPath = ParentPin->GetSegmentPath(bIncludeRootPin);
337   Если (ParentSegmentPath.IsEmpty())
339     Возвращает GetName()
341   Возвращает JoinPinPath(ParentSegmentPath, GetName())
344 Если (bIncludeRootPin)
346   Возвращает GetName()
349 Возвращает FString()
```

<a id="sym-735543"></a>

## URigVMPin::GetExposedPinChain

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 352 · function

```
void URigVMPin::GetExposedPinChain(TArray<const URigVMPin * > & OutExposedPins) const
```

AST · строки 352–356

```
354 Объявляет — TArray<const URigVMPin*> VisitedPins = {this};
355 Вызывает GetExposedPinChainImpl(OutExposedPins, VisitedPins)
```

<a id="sym-735544"></a>

## URigVMPin::GetExposedPinChainImpl

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 358 · function

```
void URigVMPin::GetExposedPinChainImpl(TArray<const URigVMPin * > & OutExposedPins,TArray<const URigVMPin * > & VisitedPins) const
```

AST · строки 358–468

```
361 Если (GetNode()->IsA<URigVMVariableNode>() && GetDirection() == ERigVMPinDirection::Input)
363   Вызывает OutExposedPins.Add(this)
364   Завершает вызов без значения
368 Перебор — for (URigVMLink* Link : GetSourceLinks())
370   Объявляет — URigVMPin* SourcePin = Link->GetSourcePin();
371   Вызывает check(SourcePin != nullptr)
374   Если (VisitedPins.Contains(SourcePin))
376     Завершает вызов без значения
378   Вызывает VisitedPins.Add(SourcePin)
381   Если (URigVMFunctionEntryNode* EntryNode = Cast<URigVMFunctionEntryNode>(SourcePin->GetNode()))
383     Объявляет — URigVMGraph* Graph = EntryNode->GetGraph();
384     Если (URigVMCollapseNode* CollapseNode = Cast<URigVMCollapseNode>(Graph->GetOuter()))
386       Если (URigVMPin* CollapseNodePin = CollapseNode->FindPin(SourcePin->GetName()))
388         Вызывает CollapseNodePin->GetExposedPinChainImpl(OutExposedPins, VisitedPins)
392   Иначе
392     Если (URigVMFunctionReturnNode* ReturnNode = Cast<URigVMFunctionReturnNode>(SourcePin->GetNode()))
394       Объявляет — URigVMGraph* Graph = ReturnNode->GetGraph();
395       Если (URigVMCollapseNode* CollapseNode = Cast<URigVMCollapseNode>(Graph->GetOuter()))
397         Если (URigVMPin* CollapseNodePin = CollapseNode->FindPin(SourcePin->GetName()))
399           Вызывает CollapseNodePin->GetExposedPinChainImpl(OutExposedPins, VisitedPins)
404     Иначе
404       Если (SourcePin->GetNode()->IsA<URigVMVariableNode>())
406         Переходит к следующей итерации — continue;
408       Иначе
410         Вызывает SourcePin->GetExposedPinChainImpl(OutExposedPins, VisitedPins)
413   Завершает вызов без значения
417 Объявляет — TSet<const URigVMPin*> FoundPins;
418 Объявляет — TArray<const URigVMPin*> ToProcess;
419 Вызывает ToProcess.Push(this)
420 Цикл с условием — while (!ToProcess.IsEmpty())
422   Объявляет — const URigVMPin* Current = ToProcess.Pop();
423   Если (FoundPins.Contains(Current))
425     Переходит к следующей итерации — continue;
427   Вызывает FoundPins.Add(Current)
428   Вызывает OutExposedPins.Add(Current)
431   Перебор — for (URigVMLink* Link : Current->GetTargetLinks())
433     Если (URigVMPin* TargetPin = Link->GetTargetPin())
436       Если (TargetPin->GetNode()->IsA<URigVMVariableNode>())
438         Переходит к следующей итерации — continue;
440       Вызывает ToProcess.Push(TargetPin)
445   Если (URigVMCollapseNode* CollapseNode = Cast<URigVMCollapseNode>(Current->GetNode()))
447     Объявляет — URigVMFunctionEntryNode* EntryNode = CollapseNode->GetEntryNode();
448     Объявляет — URigVMPin* EntryPin = EntryNode->FindPin(Current->GetName());
449     Если (EntryPin)
451       Вызывает ToProcess.Push(EntryPin)
455   Иначе
455     Если (URigVMFunctionReturnNode* ReturnNode = Cast<URigVMFunctionReturnNode>(Current->GetNode()))
457       Объявляет — URigVMGraph* Graph = ReturnNode->GetGraph();
458       Если (URigVMCollapseNode* ParentNode = Cast<URigVMCollapseNode>(Graph->GetOuter()))
460         Объявляет — URigVMPin* CollapseNodePin = ParentNode->FindPin(Current->GetName());
461         Если (CollapseNodePin)
463           Вызывает ToProcess.Push(CollapseNodePin)
```

<a id="sym-735545"></a>

## URigVMPin::ClearPinPathCache

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 470 · function

```
void URigVMPin::ClearPinPathCache() const
```

AST · строки 470–478

```
472 Перебор — for (URigVMPin* SubPin : GetSubPins())
474   Вызывает SubPin->ClearPinPathCache()
476 Вызывает CachedPinPath.ResetCachedValue()
477 Вызывает CachedPinPathWithNodePath.ResetCachedValue()
```

<a id="sym-735546"></a>

## URigVMPin::GetDisplayName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 480 · function

```
FName URigVMPin::GetDisplayName() const
```

AST · строки 480–531

```
482 Если (CachedDisplayName.IsValid())
484   Возвращает CachedDisplayName.GetValue()
487 Если (DisplayName == NAME_None)
489   Если (const URigVMNode* Node = GetNode())
491     Объявляет — const FName DisplayNameFromNode = Node->GetDisplayNameForPin(this);
492     Если (!DisplayNameFromNode.IsNone())
494       Записывает в CachedDisplayName значение DisplayNameFromNode
495       Возвращает CachedDisplayName.GetValue()
499   Объявляет — const FName StructMemberDisplayName = URigVMNode::GetDisplayNameForStructMember(this);
500   Если (!StructMemberDisplayName.IsNone())
502     Записывает в CachedDisplayName значение StructMemberDisplayName
503     Возвращает CachedDisplayName.GetValue()
506   Записывает в CachedDisplayName значение GetFName()
507   Возвращает CachedDisplayName.GetValue()
510 Если (InjectionInfos.Num() > 0)
512   Объявляет — FString ProcessedDisplayName = DisplayName.ToString();
514   Перебор — for (URigVMInjectionInfo* Injection : InjectionInfos)
516     Если (URigVMUnitNode* InjectedUnitNode = Cast<URigVMUnitNode>(Injection->Node))
518       Если (TSharedPtr<FStructOnScope> DefaultStructScope = InjectedUnitNode->ConstructStructInstance())
520         Объявляет — FRigVMStruct* DefaultStruct = (FRigVMStruct*)DefaultStructScope->GetStructMemory();
521         Записывает в ProcessedDisplayName значение DefaultStruct->ProcessPinLabelForInjection(ProcessedDisplayName)
526   Записывает в CachedDisplayName значение *ProcessedDisplayName
527   Возвращает CachedDisplayName.GetValue()
530 Возвращает DisplayName
```

<a id="sym-735547"></a>

## URigVMPin::GetDirection

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 533 · function

```
ERigVMPinDirection URigVMPin::GetDirection() const
```

AST · строки 533–536

```
535 Возвращает Direction
```

<a id="sym-735548"></a>

## URigVMPin::IsExpanded

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 538 · function

```
bool URigVMPin::IsExpanded() const
```

AST · строки 538–548

```
540 Если (!bIsExpanded)
542   Если (ShouldOnlyShowSubPins())
544     Возвращает true
547 Возвращает bIsExpanded
```

<a id="sym-735549"></a>

## URigVMPin::IsDefinedAsConstant

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 550 · function

```
bool URigVMPin::IsDefinedAsConstant() const
```

AST · строки 550–557

```
552 Если (IsArrayElement())
554   Возвращает GetParentPin()->IsDefinedAsConstant()
556 Возвращает bIsConstant
```

<a id="sym-735550"></a>

## URigVMPin::IsDefinedAsInputVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 559 · function

```
bool URigVMPin::IsDefinedAsInputVariable() const
```

AST · строки 559–570

```
561 Если (!IsRootPin())
563   Возвращает false
565 Если (IsDefinedAsConstant())
567   Возвращает false
569 Возвращает bIsInputVariable
```

<a id="sym-735551"></a>

## URigVMPin::GetInputVariableDescription

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 572 · function

```
FRigVMGraphVariableDescription URigVMPin::GetInputVariableDescription() const
```

AST · строки 572–602

```
574 Объявляет — FRigVMGraphVariableDescription Description;
575 Если (IsDefinedAsInputVariable())
577   Объявляет — const URigVMPin* PinToQueryGuid = this;
578   Объявляет — const URigVMCollapseNode* CollapseNode = Cast<URigVMCollapseNode>(GetNode());
579   Если (!CollapseNode)
581     Если (URigVMFunctionInterfaceNode* InterfaceNode = Cast<URigVMFunctionInterfaceNode>(GetNode()))
583       Записывает в CollapseNode значение InterfaceNode->FindReferencedNode()
584       Записывает в PinToQueryGuid значение InterfaceNode->FindReferencedPin(this)
588   Если (CollapseNode && PinToQueryGuid)
590     Записывает в Description.Guid значение CollapseNode->FindPinGuid(PinToQueryGuid)
593   Записывает в Description.Name значение GetFName()
594   Записывает в Description.CPPType значение GetCPPType()
595   Записывает в Description.CPPTypeObject значение GetCPPTypeObject()
596   Если (Description.CPPTypeObject)
598     Записывает в Description.CPPTypeObjectPath значение *Description.CPPTypeObject->GetPathName()
601 Возвращает Description
```

<a id="sym-735552"></a>

## URigVMPin::RequiresWatch

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 604 · function

```
bool URigVMPin::RequiresWatch(const bool bCheckExposedPinChain) const
```

AST · строки 604–621

```
606 Если (!bRequiresWatch && bCheckExposedPinChain)
608   Объявляет — TArray<const URigVMPin*> VirtualPins;
609   Вызывает GetExposedPinChain(VirtualPins)
611   Перебор — for (const URigVMPin* VirtualPin : VirtualPins)
613     Если (VirtualPin->bRequiresWatch)
615       Возвращает true
620 Возвращает bRequiresWatch
```

<a id="sym-735553"></a>

## URigVMPin::IsEnum

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 623 · function

```
bool URigVMPin::IsEnum() const
```

AST · строки 623–630

```
625 Если (IsArray())
627   Возвращает false
629 Возвращает GetEnum() != nullptr
```

<a id="sym-735554"></a>

## URigVMPin::IsStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 632 · function

```
bool URigVMPin::IsStruct() const
```

AST · строки 632–639

```
634 Если (IsArray())
636   Возвращает false
638 Возвращает GetScriptStruct() != nullptr
```

<a id="sym-735555"></a>

## URigVMPin::IsStructMember

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 641 · function

```
bool URigVMPin::IsStructMember() const
```

AST · строки 641–649

```
643 Объявляет — URigVMPin* ParentPin = GetParentPin();
644 Если (ParentPin == nullptr)
646   Возвращает false
648 Возвращает ParentPin->IsStruct()
```

<a id="sym-735556"></a>

## URigVMPin::IsUObject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 651 · function

```
bool URigVMPin::IsUObject() const
```

Возвращает результат RigVMTypeUtils::IsUObjectType с аргументами CPPType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 651–654

```
653 Возвращает RigVMTypeUtils::IsUObjectType(CPPType)
```

<a id="sym-735557"></a>

## URigVMPin::IsInterface

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 656 · function

```
bool URigVMPin::IsInterface() const
```

Возвращает результат RigVMTypeUtils::IsInterfaceType с аргументами CPPType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 656–659

```
658 Возвращает RigVMTypeUtils::IsInterfaceType(CPPType)
```

<a id="sym-735558"></a>

## URigVMPin::IsArray

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 661 · function

```
bool URigVMPin::IsArray() const
```

Возвращает результат RigVMTypeUtils::IsArrayType с аргументами CPPType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 661–664

```
663 Возвращает RigVMTypeUtils::IsArrayType(CPPType)
```

<a id="sym-735559"></a>

## URigVMPin::IsArrayElement

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 666 · function

```
bool URigVMPin::IsArrayElement() const
```

AST · строки 666–674

```
668 Объявляет — URigVMPin* ParentPin = GetParentPin();
669 Если (ParentPin == nullptr)
671   Возвращает false
673 Возвращает ParentPin->IsArray()
```

<a id="sym-735560"></a>

## URigVMPin::IsDynamicArray

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 676 · function

```
bool URigVMPin::IsDynamicArray() const
```

AST · строки 676–679

```
678 Возвращает bIsDynamicArray
```

<a id="sym-735561"></a>

## URigVMPin::IsLazy

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 681 · function

```
bool URigVMPin::IsLazy() const
```

AST · строки 681–684

```
683 Возвращает bIsLazy
```

<a id="sym-735562"></a>

## URigVMPin::GetPinIndex

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 686 · function

```
int32 URigVMPin::GetPinIndex() const
```

AST · строки 686–704

```
688 Объявляет — int32 Index = INDEX_NONE;
690 Объявляет — URigVMPin* ParentPin = GetParentPin();
691 Если (ParentPin != nullptr)
693   Вызывает ParentPin->GetSubPins().Find((URigVMPin*)this, Index)
695 Иначе
697   Объявляет — URigVMNode* Node = GetNode();
698   Если (Node != nullptr)
700     Вызывает Node->GetPins().Find((URigVMPin*)this, Index)
703 Возвращает Index
```

<a id="sym-735563"></a>

## URigVMPin::GetAbsolutePinIndex

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 706 · function

```
int32 URigVMPin::GetAbsolutePinIndex() const
```

AST · строки 706–709

```
708 Возвращает GetNode()->GetAllPinsRecursively().Find((URigVMPin*)this)
```

<a id="sym-735564"></a>

## URigVMPin::SetNameFromIndex

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 711 · function

```
void URigVMPin::SetNameFromIndex()
```

AST · строки 711–714

```
713 Вызывает LowLevelRename(*FString::FormatAsNumber(GetPinIndex()))
```

<a id="sym-735565"></a>

## URigVMPin::SetDisplayName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 716 · function

```
void URigVMPin::SetDisplayName(const FName & InDisplayName)
```

AST · строки 716–726

```
718 Если (InDisplayName == GetFName())
720   Записывает в DisplayName значение NAME_None
722 Иначе
724   Записывает в DisplayName значение InDisplayName
```

<a id="sym-735566"></a>

## URigVMPin::IncrementVersion

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 728 · function

```
void URigVMPin::IncrementVersion(bool bAffectParentPin,bool bAffectSubPins)
```

AST · строки 728–756

```
730 Операция — PinVersion++
732 Если (bAffectParentPin)
734   Если (URigVMPin* ParentPin = GetParentPin())
736     Вызывает ParentPin->IncrementVersion(true, false)
739 Если (bAffectSubPins)
741   Перебор — for(URigVMPin* SubPin : SubPins)
743     Вызывает SubPin->IncrementVersion(false, true)
747 Если (IsRootPin())
751   Если (URigVMNode* Node = GetNode())
753     Вызывает Node->IncrementVersion()
```

<a id="sym-735567"></a>

## URigVMPin::GetArraySize

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 758 · function

```
int32 URigVMPin::GetArraySize() const
```

Возвращает результат SubPins.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 758–761

```
760 Возвращает SubPins.Num()
```

<a id="sym-735568"></a>

## URigVMPin::GetCPPType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 763 · function

```
FString URigVMPin::GetCPPType() const
```

AST · строки 763–766

```
765 Возвращает RigVMTypeUtils::PostProcessCPPType(CPPType, GetCPPTypeObject())
```

<a id="sym-735569"></a>

## URigVMPin::GetArrayElementCppType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 768 · function

```
FString URigVMPin::GetArrayElementCppType() const
```

AST · строки 768–777

```
770 Если (!IsArray())
772   Возвращает FString()
775 Объявляет — const FString ResolvedType = GetCPPType();
776 Возвращает RigVMTypeUtils::BaseTypeFromArrayType(ResolvedType)
```

<a id="sym-735570"></a>

## URigVMPin::GetTemplateArgumentType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 779 · function

```
FRigVMTemplateArgumentType URigVMPin::GetTemplateArgumentType() const
```

AST · строки 779–782

```
781 Возвращает FRigVMRegistry::Get().GetType(GetTypeIndex())
```

<a id="sym-735571"></a>

## URigVMPin::GetTypeIndex

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 784 · function

```
TRigVMTypeIndex URigVMPin::GetTypeIndex() const
```

AST · строки 784–804

```
786 Если (LastKnownCPPType != GetCPPType())
788   Записывает в LastKnownTypeIndex значение INDEX_NONE
790 Если (LastKnownTypeIndex == INDEX_NONE)
792   Записывает в LastKnownCPPType значение GetCPPType()
794   Если (!LastKnownCPPType.IsEmpty())
796     Объявляет — const FRigVMTemplateArgumentType Type(*LastKnownCPPType, GetCPPTypeObject());
797     Записывает в LastKnownTypeIndex значение FRigVMRegistry::Get().FindOrAddType(Type)
803 Возвращает LastKnownTypeIndex
```

<a id="sym-735572"></a>

## URigVMPin::IsStringType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 806 · function

```
bool URigVMPin::IsStringType() const
```

AST · строки 806–814

```
808 Если (!CachedIsStringType.IsValid())
810   Объявляет — const FString ResolvedType = GetCPPType();
811   Записывает в CachedIsStringType значение ResolvedType.Equals(TEXT("FString")) || ResolvedType.Equals(TEXT("FName"))
813 Возвращает CachedIsStringType.GetValue()
```

<a id="sym-735573"></a>

## URigVMPin::IsExecuteContext

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 816 · function

```
bool URigVMPin::IsExecuteContext() const
```

AST · строки 816–826

```
818 Если (const UScriptStruct* ScriptStruct = GetScriptStruct())
820   Если (ScriptStruct->IsChildOf(FRigVMExecutePin::StaticStruct()))
822     Возвращает true
825 Возвращает false
```

<a id="sym-735574"></a>

## URigVMPin::IsWildCard

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 828 · function

```
bool URigVMPin::IsWildCard() const
```

AST · строки 828–843

```
830 Если (const UScriptStruct* ScriptStruct = GetScriptStruct())
832   Если (ScriptStruct->IsChildOf(FRigVMUnknownType::StaticStruct()))
834     Возвращает true
837 Если (CPPType.IsEmpty())
840   Возвращает true
842 Возвращает false
```

<a id="sym-735575"></a>

## URigVMPin::ContainsWildCardSubPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 845 · function

```
bool URigVMPin::ContainsWildCardSubPin() const
```

AST · строки 845–855

```
847 Перебор — for(const URigVMPin* SubPin : SubPins)
849   Если (SubPin->IsWildCard() || SubPin->ContainsWildCardSubPin())
851     Возвращает true
854 Возвращает false
```

<a id="sym-735576"></a>

## URigVMPin::IsFixedSizeArray

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 857 · function

```
bool URigVMPin::IsFixedSizeArray() const
```

AST · строки 857–890

```
859 Ветка препроцессора — #if WITH_EDITOR
861   Если (IsArray() && IsRootPin())
863     Если (const URigVMNode* Node = GetNode())
865       Если (const URigVMUnitNode* UnitNode = Cast<URigVMUnitNode>(Node))
867         Если (const UScriptStruct* Struct = UnitNode->GetScriptStruct())
869           Если (const FProperty* Property = Struct->FindPropertyByName(GetFName()))
871             Возвращает Property->HasMetaData(FRigVMStruct::FixedSizeArrayMetaName)
875       Иначе
875         Если (const URigVMDispatchNode* DispatchNode = Cast<URigVMDispatchNode>(Node))
877           Если (const FRigVMDispatchFactory* Factory = DispatchNode->GetFactory())
879             Возвращает Factory->HasArgumentMetaData(GetFName(), FRigVMStruct::FixedSizeArrayMetaName)
882         Иначе
882           Если (Node->IsA<UDEPRECATED_RigVMSelectNode>())
884             Возвращает GetFName().ToString() == UDEPRECATED_RigVMSelectNode::ValueName
889 Возвращает false
```

<a id="sym-735577"></a>

## URigVMPin::ShouldOnlyShowSubPins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 892 · function

```
bool URigVMPin::ShouldOnlyShowSubPins() const
```

AST · строки 892–922

```
894 Ветка препроцессора — #if WITH_EDITOR
896   Если (IsRootPin())
898     Если (const URigVMNode* Node = GetNode())
900       Если (const URigVMUnitNode* UnitNode = Cast<URigVMUnitNode>(Node))
902         Если (const UScriptStruct* Struct = UnitNode->GetScriptStruct())
904           Если (const FProperty* Property = Struct->FindPropertyByName(GetFName()))
906             Возвращает Property->HasMetaData(FRigVMStruct::ShowOnlySubPinsMetaName)
910       Иначе
910         Если (const URigVMDispatchNode* DispatchNode = Cast<URigVMDispatchNode>(Node))
912           Если (const FRigVMDispatchFactory* Factory = DispatchNode->GetFactory())
914             Возвращает Factory->HasArgumentMetaData(GetFName(), FRigVMStruct::ShowOnlySubPinsMetaName)
921 Возвращает false
```

<a id="sym-735578"></a>

## URigVMPin::ShouldHideSubPins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 924 · function

```
bool URigVMPin::ShouldHideSubPins() const
```

AST · строки 924–962

```
926 Ветка препроцессора — #if WITH_EDITOR
927   Если (ShouldOnlyShowSubPins())
929     Возвращает false
932   Если (IsRootPin())
934     Если (const URigVMNode* Node = GetNode())
936       Если (const URigVMUnitNode* UnitNode = Cast<URigVMUnitNode>(Node))
938         Если (const UScriptStruct* Struct = UnitNode->GetScriptStruct())
940           Если (const FProperty* Property = Struct->FindPropertyByName(GetFName()))
942             Возвращает Property->HasMetaData(FRigVMStruct::HideSubPinsMetaName)
946       Иначе
946         Если (const URigVMDispatchNode* DispatchNode = Cast<URigVMDispatchNode>(Node))
948           Если (const FRigVMDispatchFactory* Factory = DispatchNode->GetFactory())
950             Возвращает Factory->HasArgumentMetaData(GetFName(), FRigVMStruct::HideSubPinsMetaName)
954     Если (IsDefinedAsInputVariable() && GetDirection() == ERigVMPinDirection::Input)
956       Возвращает true
961 Возвращает false
```

<a id="sym-735579"></a>

## URigVMPin::GetOriginalDefaultValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 964 · function

```
FString URigVMPin::GetOriginalDefaultValue() const
```

AST · строки 964–971

```
966 Если (const URigVMNode* Node = GetNode())
968   Возвращает Node->GetOriginalPinDefaultValue(this)
970 Возвращает FString()
```

<a id="sym-735580"></a>

## URigVMPin::HasOriginalDefaultValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 973 · function

```
bool URigVMPin::HasOriginalDefaultValue() const
```

AST · строки 973–1011

```
975 Если (CachedHasOriginalDefaultValue.IsValid())
977   Возвращает CachedHasOriginalDefaultValue.GetValue()
980 Если (!CanProvideDefaultValue())
982   Записывает в CachedHasOriginalDefaultValue значение false
983   Возвращает false
986 Записывает в CachedHasOriginalDefaultValue значение true
988 Если (SubPins.IsEmpty())
990   Объявляет — const FString CurrentDefaultValue = GetDefaultValue();
991   Объявляет — FString OriginalDefaultValue = GetOriginalDefaultValue();
992   Вызывает URigVMController::PostProcessDefaultValue(this, OriginalDefaultValue)
993   Если (CurrentDefaultValue != OriginalDefaultValue)
995     Записывает в CachedHasOriginalDefaultValue значение false
998 Иначе
1000   Перебор — for(const URigVMPin* SubPin : SubPins)
1002     Если (!SubPin->HasOriginalDefaultValue())
1004       Записывает в CachedHasOriginalDefaultValue значение false
1005       Выходит из ближайшего цикла или switch — break;
1010 Возвращает CachedHasOriginalDefaultValue.GetValue()
```

<a id="sym-735581"></a>

## URigVMPin::GetDefaultValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 1013 · function

```
FString URigVMPin::GetDefaultValue() const
```

Возвращает результат GetDefaultValue с аргументами EmptyPinOverride, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1013–1016

```
1015 Возвращает GetDefaultValue(EmptyPinOverride, true)
```

<a id="sym-735582"></a>

## URigVMPin::GetDefaultValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 1018 · function

```
FString URigVMPin::GetDefaultValue(const URigVMPin::FPinOverride & InOverride,bool bAdaptValueForPinType) const
```

AST · строки 1018–1166

```
1020 Если (FPinOverrideValue const* OverrideValuePtr = InOverride.Value.Find(InOverride.Key.GetSibling((URigVMPin*)this)))
1022   Возвращает OverrideValuePtr->DefaultValue
1025 Объявляет — TRigVMModelCachedValue<URigVMPin, FString>& Cache = bAdaptValueForPinType ? CachedAdaptedDefaultValue : CachedDefaultValue;
1027 Если (Cache.IsValid())
1029   Возвращает Cache.GetValue()
1032 Если (IsArray())
1034   Объявляет — FRigVMRegistry& Registry = FRigVMRegistry::Get();
1035   Объявляет — const TRigVMTypeIndex ArrayType = GetTypeIndex();
1036   Если (!Registry.IsArrayType(ArrayType))
1038     Записывает в Cache значение TEXT("()")
1039     Возвращает Cache.GetValue()
1041   Если (SubPins.Num() > 0)
1043     Объявляет — const TRigVMTypeIndex ElementType = Registry.GetBaseTypeFromArrayTypeIndex(ArrayType);
1044     Объявляет — TArray<FString> ElementDefaultValues;
1045     Перебор — for (URigVMPin* SubPin : SubPins)
1047       Если (SubPin->GetTypeIndex() != ElementType)
1049         Записывает в Cache значение TEXT("()")
1050         Возвращает Cache.GetValue()
1052       Объявляет — FString ElementDefaultValue = SubPin->GetDefaultValue(InOverride, bAdaptValueForPinType);
1053       Если (SubPin->IsStringType())
1055         Записывает в ElementDefaultValue значение TEXT("\"") + ElementDefaultValue + TEXT("\"")
1058       Вызывает ElementDefaultValues.Add(ElementDefaultValue)
1060     Если (ElementDefaultValues.Num() == 0)
1062       Записывает в Cache значение TEXT("()")
1063       Возвращает Cache.GetValue()
1065     Записывает в Cache значение FString::Printf(TEXT("(%s)"), *FString::Join(ElementDefaultValues, TEXT(",")))
1066     Возвращает Cache.GetValue()
1069   Возвращает DefaultValue.IsEmpty() ? TEXT("()") : DefaultValue
1071 Иначе
1071   Если (IsStruct())
1073     Объявляет — static const FString EmptyStructDefaultValue = TEXT("()");
1075     Если ((GetScriptStruct()->StructFlags & (STRUCT_ImportTextItemNative | STRUCT_ExportTextItemNative)) == (STRUCT_ImportTextItemNative | STRUCT_ExportTextItemNative))
1078       Возвращает DefaultValue
1080     Иначе
1085       Если (SubPins.Num() > 0 || IsTraitPin())
1087         Объявляет — FString FinalDefaultValue = DefaultValue;
1091         Если (IsTraitPin() && IsRootPin())
1093           Объявляет — FRigVMTraitDefaultValueStruct* DefaultValueStructPtr = GetNode()->TraitDefaultValues.Find(GetName());
1094           Если (ensure(DefaultValueStructPtr))
1096             Записывает в FinalDefaultValue значение DefaultValueStructPtr->GetValue()
1100         Перебор — for (const URigVMPin* SubPin : SubPins)
1102           Объявляет — FString MemberDefaultValue = SubPin->GetDefaultValue(InOverride, bAdaptValueForPinType);
1103           Если (SubPin->IsStringType() && !MemberDefaultValue.IsEmpty())
1105             Записывает в MemberDefaultValue значение TEXT("\"") + MemberDefaultValue + TEXT("\"")
1107           Иначе
1107             Если (MemberDefaultValue.IsEmpty() || MemberDefaultValue == TEXT("()"))
1109               Переходит к следующей итерации — continue;
1112           Вызывает URigVMController::OverrideDefaultValueMember(SubPin->GetName(), MemberDefaultValue, FinalDefaultValue)
1115         Записывает в Cache значение !FinalDefaultValue.IsEmpty() ? FinalDefaultValue : EmptyStructDefaultValue
1116         Возвращает Cache.GetValue()
1123     Если (bAdaptValueForPinType && !DefaultValue.IsEmpty() && DefaultValue != EmptyStructDefaultValue)
1125       Если (GetScriptStruct() == TBaseStructure<FQuat>::Get())
1128         Объявляет — FRigVMPinDefaultValueImportErrorContext ErrorPipe(ELogVerbosity::Verbose);
1129         Объявляет — FRotator Rotator = FRotator::ZeroRotator;
1130         Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogExec, ErrorPipe.GetMaxVerbosity())
1131         Вызывает TBaseStructure<FRotator>::Get()->ImportText(*DefaultValue, &Rotator, nullptr, PPF_None, &ErrorPipe, TBaseStructure<FRotator>::Get()->GetName())
1132         Если (ErrorPipe.NumErrors == 0)
1134           Объявляет — const FQuat Quat = FQuat::MakeFromRotator(Rotator);
1135           Объявляет — FString AdaptedDefaultValue;
1136           Вызывает TBaseStructure<FQuat>::Get()->ExportText(AdaptedDefaultValue, &Quat, &Quat, nullptr, PPF_None, nullptr)
1137           Записывает в Cache значение AdaptedDefaultValue
1138           Возвращает Cache.GetValue()
1143     Возвращает DefaultValue.IsEmpty() ? EmptyStructDefaultValue : DefaultValue
1145   Иначе
1145     Если (IsArrayElement() && ((!IsUObject() && DefaultValue.IsEmpty()) || (IsUObject() && DefaultValueObject == nullptr)))
1155       Записывает в Cache значение URigVMController::GetPinInitialDefaultValue(this)
1156       Возвращает Cache.GetValue()
1158     Иначе
1158       Если (IsUObject())
1160         Объявляет — FSoftObjectPath Object(DefaultValueObject);
1161         Записывает в Cache значение Object.ToString()
1162         Возвращает Cache.GetValue()
1165 Возвращает DefaultValue
```

<a id="sym-735583"></a>

## URigVMPin::GetDefaultValueObject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 1168 · function

```
UObject * URigVMPin::GetDefaultValueObject() const
```

AST · строки 1168–1171

```
1170 Возвращает DefaultValueObject
```

<a id="sym-735584"></a>

## URigVMPin::GetDefaultValueStoredByUserInterface

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 1173 · function

```
FString URigVMPin::GetDefaultValueStoredByUserInterface() const
```

Возвращает результат GetDefaultValue с аргументами EmptyPinOverride, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1173–1176

```
1175 Возвращает GetDefaultValue(EmptyPinOverride, false)
```

<a id="sym-735585"></a>

## ClampValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 1179 · function

```
FString ClampValue(const FString & InValueString,const FString & InMinValueString,const FString & InMaxValueString)
```

AST · строки 1179–1204

```
1181 Объявляет — FString RetValString = InValueString;
1182 Объявляет — Type RetVal;
1183 Вызывает TTypeFromString<Type>::FromString(RetVal, *RetValString)
1186 Если (!InMinValueString.IsEmpty())
1188   Вызывает checkSlow(InMinValueString.IsNumeric())
1189   Объявляет — Type MinValue;
1190   Вызывает TTypeFromString<Type>::FromString(MinValue, *InMinValueString)
1191   Записывает в RetVal значение FMath::Max<Type>(MinValue, RetVal)
1194 Если (!InMaxValueString.IsEmpty())
1196   Вызывает checkSlow(InMaxValueString.IsNumeric())
1197   Объявляет — Type MaxValue;
1198   Вызывает TTypeFromString<Type>::FromString(MaxValue, *InMaxValueString)
1199   Записывает в RetVal значение FMath::Min<Type>(MaxValue, RetVal)
1202 Записывает в RetValString значение TTypeToString<Type>::ToString(RetVal)
1203 Возвращает RetValString
```

<a id="sym-735586"></a>

## URigVMPin::IsValidDefaultValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 1206 · function

```
bool URigVMPin::IsValidDefaultValue(const FString & InDefaultValue) const
```

AST · строки 1206–1363

```
1208 Объявляет — TArray<FString> DefaultValues;
1210 Если (IsArray())
1212   Если (InDefaultValue.IsEmpty())
1214     Возвращает false
1217   Если (InDefaultValue[0] != TCHAR('('))
1219     Возвращает false
1222   Если (InDefaultValue[InDefaultValue.Len() - 1] != TCHAR(')'))
1224     Возвращает false
1227   Записывает в DefaultValues значение URigVMPin::SplitDefaultValue(InDefaultValue)
1229 Иначе
1231   Вызывает DefaultValues.Add(InDefaultValue)
1234 Объявляет — FString BaseCPPType = GetCPPType() .Replace(RigVMTypeUtils::TArrayPrefix, TEXT("")) .Replace(RigVMTypeUtils::TObjectPtrPrefix, TEXT("")) .Replace(RigVMTypeUtils::TScriptInterfacePrefix, TEXT("")) .Replace(TEXT(">"), TEXT(""));
1240 Перебор — for (const FString& Value : DefaultValues)
1243   Если (UClass* Class = Cast<UClass>(GetCPPTypeObject()))
1246     Объявляет — static const FString NoneString = TEXT("None");
1247     Если (Value.IsEmpty() || Value.Equals(NoneString, ESearchCase::CaseSensitive))
1249       Возвращает true
1252     Объявляет — UObject* Object = RigVMTypeUtils::FindObjectFromCPPTypeObjectPath(Value);
1253     Если (Object == nullptr)
1255       Возвращает false
1258     Объявляет — const bool bIsClass = RigVMTypeUtils::IsUClassType(GetCPPType());
1259     Если (bIsClass)
1261       Если (!CastChecked<UClass>(Object)->IsChildOf(Class))
1263         Возвращает false
1266     Иначе
1268       Если (!Object->GetClass()->IsChildOf(Class))
1270         Возвращает false
1274   Иначе
1274     Если (UScriptStruct* ScriptStruct = Cast<UScriptStruct>(GetCPPTypeObject()))
1277       Если (ScriptStruct == TBaseStructure<FQuat>::Get())
1280         Объявляет — FRigVMPinDefaultValueImportErrorContext ErrorPipe(ELogVerbosity::Verbose);
1281         Объявляет — FRotator Rotator = FRotator::ZeroRotator;
1282         Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogExec, ErrorPipe.GetMaxVerbosity())
1283         Вызывает TBaseStructure<FRotator>::Get()->ImportText(*Value, &Rotator, nullptr, PPF_None, &ErrorPipe, TBaseStructure<FRotator>::Get()->GetName())
1284         Если (ErrorPipe.NumErrors == 0)
1286           Возвращает true
1290       Объявляет — TArray<uint8> TempStructBuffer;
1291       Вызывает TempStructBuffer.AddUninitialized(ScriptStruct->GetStructureSize())
1292       Вызывает ScriptStruct->InitializeDefaultValue(TempStructBuffer.GetData())
1294       Объявляет — FRigVMPinDefaultValueImportErrorContext ErrorPipe(ELogVerbosity::Verbose);
1297       Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogExec, ErrorPipe.GetMaxVerbosity())
1299       Вызывает ScriptStruct->ImportText(*Value, TempStructBuffer.GetData(), nullptr, PPF_UseDeprecatedProperties, &ErrorPipe, ScriptStruct->GetName())
1302       Вызывает ScriptStruct->DestroyStruct(TempStructBuffer.GetData())
1304       Если (ErrorPipe.NumErrors > 0)
1306         Возвращает false
1309     Иначе
1309       Если (UEnum* EnumType = Cast<UEnum>(GetCPPTypeObject()))
1311         Объявляет — FName EnumName(EnumType->GenerateFullEnumName(*Value));
1312         Если (!EnumType->IsValidEnumName(EnumName))
1314           Возвращает false
1316         Иначе
1318           Если (EnumType->HasMetaData(TEXT("Hidden"), EnumType->GetIndexByName(EnumName)))
1320             Возвращает false
1324       Иначе
1324         Если (BaseCPPType == TEXT("float"))
1326           Если (!FDefaultValueHelper::IsStringValidFloat(Value))
1328             Возвращает false
1331         Иначе
1331           Если (BaseCPPType == TEXT("double"))
1333             Если (!FDefaultValueHelper::IsStringValidFloat(Value))
1335               Возвращает false
1338           Иначе
1338             Если (BaseCPPType == TEXT("int32"))
1340               Если (!FDefaultValueHelper::IsStringValidInteger(Value))
1342                 Возвращает false
1345             Иначе
1345               Если (BaseCPPType == TEXT("bool"))
1347                 Если (Value != TEXT("True") && Value != TEXT("False"))
1349                   Возвращает false
1352               Иначе
1352                 Если (BaseCPPType == TEXT("FString"))
1356                 Иначе
1356                   Если (BaseCPPType == TEXT("FName"))
1362 Возвращает true
```

<a id="sym-735587"></a>

## URigVMPin::HasUserProvidedDefaultValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 1365 · function

```
bool URigVMPin::HasUserProvidedDefaultValue() const
```

Возвращает результат HasDefaultValueOverride без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1365–1368

```
1367 Возвращает HasDefaultValueOverride()
```

<a id="sym-735588"></a>

## URigVMPin::HasDefaultValueOverride

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 1370 · function

```
bool URigVMPin::HasDefaultValueOverride() const
```

AST · строки 1370–1408

```
1372 Если (!CVarRigVMEnablePinOverrides.GetValueOnAnyThread())
1374   Возвращает false
1377 Если (!CanProvideDefaultValue())
1379   Возвращает false
1382 Если (CachedDefaultValueOverride.IsValid())
1384   Возвращает CachedDefaultValueOverride.GetValue()
1387 Если (DefaultValueType == ERigVMPinDefaultValueType::Override)
1389   Записывает в CachedDefaultValueOverride значение true
1390   Возвращает CachedDefaultValueOverride.GetValue()
1393 Перебор — for(const TObjectPtr<URigVMPin>& SubPin : SubPins)
1395   Если (SubPin->HasDefaultValueOverride())
1397     Записывает в CachedDefaultValueOverride значение true
1398     Возвращает CachedDefaultValueOverride.GetValue()
1402 Записывает в CachedDefaultValueOverride значение false
1403 Если (!HasOriginalDefaultValue())
1405   Записывает в CachedDefaultValueOverride значение true
1407 Возвращает CachedDefaultValueOverride.GetValue()
```

<a id="sym-735589"></a>

## URigVMPin::CanProvideDefaultValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 1410 · function

```
bool URigVMPin::CanProvideDefaultValue() const
```

AST · строки 1410–1427

```
1412 Если ((GetDirection() != ERigVMPinDirection::Input) && (GetDirection() != ERigVMPinDirection::IO) && (GetDirection() != ERigVMPinDirection::Visible))
1416   Возвращает false
1418 Если (IsWildCard() && !IsArray())
1420   Возвращает false
1422 Если (IsExecuteContext())
1424   Возвращает false
1426 Возвращает true
```

<a id="sym-735590"></a>

## URigVMPin::ClampDefaultValueFromMetaData

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 1429 · function

```
FString URigVMPin::ClampDefaultValueFromMetaData(const FString & InDefaultValue) const
```

AST · строки 1429–1505

```
1431 Объявляет — FString RetVal = InDefaultValue;
1432 Если (URigVMUnitNode* UnitNode = Cast<URigVMUnitNode>(GetNode()))
1434   Объявляет — TArray<FString> RetVals;
1435   Объявляет — TArray<FString> DefaultValues;
1437   Если (IsArray())
1439     Записывает в DefaultValues значение URigVMPin::SplitDefaultValue(InDefaultValue)
1441   Иначе
1443     Вызывает DefaultValues.Add(InDefaultValue)
1446   Объявляет — FString MinValue, MaxValue;
1447   Если (UScriptStruct* ScriptStruct = UnitNode->GetScriptStruct())
1449     Если (FProperty* Property = ScriptStruct->FindPropertyByName(*GetName()))
1451       Записывает в MinValue значение Property->GetMetaData(TEXT("ClampMin"))
1452       Записывает в MaxValue значение Property->GetMetaData(TEXT("ClampMax"))
1457   Объявляет — FString BaseCPPType = GetCPPType() .Replace(RigVMTypeUtils::TArrayPrefix, TEXT("")) .Replace(RigVMTypeUtils::TObjectPtrPrefix, TEXT("")) .Replace(RigVMTypeUtils::TScriptInterfacePrefix, TEXT("")) .Replace(TEXT(">"), TEXT(""));
1463   Вызывает RetVals.SetNumZeroed(DefaultValues.Num())
1464   Цикл — for (int32 Index = 0; Index < DefaultValues.Num(); ++Index)
1466     Объявляет — const FString& Value = DefaultValues[Index];
1468     Если (!MinValue.IsEmpty() || !MaxValue.IsEmpty())
1471       Если (BaseCPPType == TEXT("float"))
1473         Записывает в RetVals[Index] значение ClampValue<float>(Value, MinValue, MaxValue)
1475       Иначе
1475         Если (BaseCPPType == TEXT("double"))
1477           Записывает в RetVals[Index] значение ClampValue<double>(Value, MinValue, MaxValue)
1479         Иначе
1479           Если (BaseCPPType == TEXT("int32"))
1481             Записывает в RetVals[Index] значение ClampValue<int32>(Value, MinValue, MaxValue)
1483           Иначе
1485             Записывает в RetVals[Index] значение Value
1488     Иначе
1490       Записывает в RetVals[Index] значение Value
1494   Если (IsArray())
1496     Записывает в RetVal значение GetDefaultValueForArray(RetVals)
1498   Иначе
1500     Записывает в RetVal значение RetVals[0]
1504 Возвращает RetVal
```

<a id="sym-735591"></a>

## URigVMPin::GetCustomWidgetName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 1507 · function

```
FName URigVMPin::GetCustomWidgetName() const
```

AST · строки 1507–1521

```
1509 Если (IsArrayElement())
1511   Возвращает GetParentPin()->GetCustomWidgetName()
1514 Ветка препроцессора — #if WITH_EDITOR
1515   Если (CustomWidgetName.IsNone())
1517     Возвращает FName(GetMetaData(FRigVMStruct::CustomWidgetMetaName))
1520 Возвращает CustomWidgetName
```

<a id="sym-735592"></a>

## URigVMPin::GetMetaData

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 1523 · function

```
FString URigVMPin::GetMetaData(FName InKey) const
```

AST · строки 1523–1578

```
1525 Если (IsArrayElement())
1527   Возвращает GetParentPin()->GetMetaData(InKey)
1530 Ветка препроцессора — #if WITH_EDITOR
1531   Если (const URigVMUnitNode* UnitNode = Cast<URigVMUnitNode>(GetNode()))
1533     Если (IsTraitPin())
1535       Если (const UScriptStruct* Struct = GetTraitScriptStruct())
1537         Если (const FProperty* Property = Struct->FindPropertyByName(GetFName()))
1539           Возвращает Property->GetMetaData(InKey)
1541         Иначе
1544           Объявляет — TSharedPtr<FStructOnScope> TraitScope = GetTraitInstance();
1545           Если (TraitScope.IsValid())
1547             Объявляет — const FRigVMTrait* VMTrait = (FRigVMTrait*)TraitScope->GetStructMemory();
1548             Записывает в Struct значение VMTrait->GetTraitSharedDataStruct()
1549             Записывает в Property значение Struct != nullptr ? Struct->FindPropertyByName(GetFName()) : nullptr
1550             Если (Property)
1552               Возвращает Property->GetMetaData(InKey)
1560     Если (const UScriptStruct* Struct = GetParentScriptStruct(UnitNode))
1562       Если (const FProperty* Property = Struct->FindPropertyByName(GetFName()))
1564         Возвращает Property->GetMetaData(InKey)
1568   Если (const URigVMTemplateNode* TemplateNode = Cast<URigVMTemplateNode>(GetNode()))
1570     Если (const FRigVMTemplate* Template = TemplateNode->GetTemplate())
1572       Возвращает Template->GetArgumentMetaData(GetFName(), InKey)
1577 Возвращает FString()
```

<a id="sym-735593"></a>

## URigVMPin::HasMetaData

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 1580 · function

```
bool URigVMPin::HasMetaData(FName InKey) const
```

AST · строки 1580–1636

```
1582 Если (IsArrayElement())
1584   Возвращает GetParentPin()->HasMetaData(InKey)
1587 Ветка препроцессора — #if WITH_EDITOR
1588   Если (const URigVMUnitNode* UnitNode = Cast<URigVMUnitNode>(GetNode()))
1590     Если (IsTraitPin())
1592       Если (const UScriptStruct* Struct = GetTraitScriptStruct())
1594         Если (const FProperty* Property = Struct->FindPropertyByName(GetFName()))
1596           Возвращает Property->HasMetaData(InKey)
1598         Иначе
1601           Объявляет — TSharedPtr<FStructOnScope> TraitScope = GetTraitInstance();
1602           Если (TraitScope.IsValid())
1604             Объявляет — const FRigVMTrait* VMTrait = (FRigVMTrait*)TraitScope->GetStructMemory();
1605             Записывает в Struct значение VMTrait->GetTraitSharedDataStruct()
1606             Записывает в Property значение Struct != nullptr ? Struct->FindPropertyByName(GetFName()) : nullptr
1607             Если (Property)
1609               Возвращает Property->HasMetaData(InKey)
1615     Иначе
1617       Если (const UScriptStruct* Struct = GetParentScriptStruct(UnitNode))
1619         Если (const FProperty* Property = Struct->FindPropertyByName(GetFName()))
1621           Возвращает Property->HasMetaData(InKey)
1626   Если (const URigVMTemplateNode* TemplateNode = Cast<URigVMTemplateNode>(GetNode()))
1628     Если (const FRigVMTemplate* Template = TemplateNode->GetTemplate())
1630       Возвращает !Template->GetArgumentMetaData(GetFName(), InKey).IsEmpty()
1635 Возвращает false
```

<a id="sym-735594"></a>

## URigVMPin::GetToolTipText

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 1638 · function

```
FText URigVMPin::GetToolTipText() const
```

AST · строки 1638–1645

```
1640 Если (URigVMNode* Node = GetNode())
1642   Возвращает Node->GetToolTipTextForPin(this)
1644 Возвращает FText()
```

<a id="sym-735595"></a>

## URigVMPin::GetBoundVariableNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 1647 · function

```
URigVMVariableNode * URigVMPin::GetBoundVariableNode() const
```

AST · строки 1647–1674

```
1649 Перебор — for (const TObjectPtr<URigVMInjectionInfo>& InjectionInfo : InjectionInfos)
1651   Если (URigVMVariableNode* VariableNode = Cast<URigVMVariableNode>(InjectionInfo->Node))
1653     Возвращает VariableNode
1656 Если (IsDefinedAsInputVariable() && Links.Num() == 1)
1658   Если (Links[0]->GetTargetPin() == this)
1660     Если (const URigVMPin* SourcePin = Links[0]->GetSourcePin())
1662       Если (URigVMVariableNode* VariableNode = Cast<URigVMVariableNode>(SourcePin->GetNode()))
1664         Если (VariableNode->GetValuePin() == SourcePin->GetRootPin())
1666           Возвращает VariableNode
1673 Возвращает nullptr
```

<a id="sym-735596"></a>

## URigVMPin::GetBoundVariablePath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 1677 · function

```
const FString URigVMPin::GetBoundVariablePath() const
```

Возвращает результат GetBoundVariablePath с аргументами EmptyPinOverride. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1677–1680

```
1679 Возвращает GetBoundVariablePath(EmptyPinOverride)
```

<a id="sym-735597"></a>

## URigVMPin::GetBoundVariablePath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 1683 · function

```
const FString URigVMPin::GetBoundVariablePath(const URigVMPin::FPinOverride & InOverride) const
```

AST · строки 1683–1737

```
1685 Если (FPinOverrideValue const* OverrideValuePtr = InOverride.Value.Find(InOverride.Key.GetSibling((URigVMPin*)this)))
1687   Возвращает OverrideValuePtr->BoundVariablePath
1690 Перебор — for (const TObjectPtr<URigVMInjectionInfo>& InjectionInfo : InjectionInfos)
1692   Если (URigVMVariableNode* VariableNode = Cast<URigVMVariableNode>(InjectionInfo->Node))
1694     Если (URigVMPin* Pin = InjectionInfo->GetPin())
1696       Объявляет — FString SegmentPath = Pin->GetSegmentPath(false);
1697       Если (SegmentPath.IsEmpty())
1699         Возвращает VariableNode->GetVariableName().ToString()
1701       Возвращает VariableNode->GetVariableName().ToString() + TEXT(".") + SegmentPath
1705 Если (IsDefinedAsInputVariable() && Links.Num() == 1)
1707   Если (Links[0]->GetTargetPin() == this)
1709     Если (const URigVMPin* SourcePin = Links[0]->GetSourcePin())
1711       Если (URigVMVariableNode* VariableNode = Cast<URigVMVariableNode>(SourcePin->GetNode()))
1713         Если (VariableNode->GetValuePin() == SourcePin->GetRootPin())
1715           Объявляет — const FString SegmentPath = SourcePin->GetSegmentPath(false);
1716           Если (SegmentPath.IsEmpty())
1718             Возвращает VariableNode->GetVariableName().ToString()
1720           Возвращает VariableNode->GetVariableName().ToString() + TEXT(".") + SegmentPath
1723       Если (SourcePin->IsDefinedAsInputVariable() && Cast<URigVMFunctionEntryNode>(SourcePin->GetNode()))
1725         Объявляет — const FString SegmentPath = SourcePin->GetSegmentPath(false);
1726         Если (SegmentPath.IsEmpty())
1728           Возвращает SourcePin->GetName()
1730         Возвращает SourcePin->GetName() + TEXT(".") + SegmentPath
1736 Возвращает FString()
```

<a id="sym-735598"></a>

## URigVMPin::GetBoundVariableName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 1740 · function

```
FString URigVMPin::GetBoundVariableName() const
```

AST · строки 1740–1761

```
1742 Если (URigVMVariableNode* VariableNode = GetBoundVariableNode())
1744   Возвращает VariableNode->GetVariableName().ToString()
1746 Если (IsDefinedAsInputVariable() && Links.Num() == 1)
1748   Если (Links[0]->GetTargetPin() == this)
1750     Если (const URigVMPin* SourcePin = Links[0]->GetSourcePin())
1752       Если (SourcePin->IsDefinedAsInputVariable() && Cast<URigVMFunctionEntryNode>(SourcePin->GetNode()))
1754         Возвращает SourcePin->GetName()
1760 Возвращает FString()
```

<a id="sym-735599"></a>

## URigVMPin::IsBoundToVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 1764 · function

```
bool URigVMPin::IsBoundToVariable() const
```

Возвращает результат IsBoundToVariable с аргументами EmptyPinOverride. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1764–1767

```
1766 Возвращает IsBoundToVariable(EmptyPinOverride)
```

<a id="sym-735600"></a>

## URigVMPin::IsBoundToVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 1770 · function

```
bool URigVMPin::IsBoundToVariable(const URigVMPin::FPinOverride & InOverride) const
```

AST · строки 1770–1773

```
1772 Возвращает !GetBoundVariablePath(InOverride).IsEmpty()
```

<a id="sym-735601"></a>

## URigVMPin::IsBoundToExternalVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 1775 · function

```
bool URigVMPin::IsBoundToExternalVariable() const
```

AST · строки 1775–1793

```
1777 Объявляет — FString VariableName = GetBoundVariableName();
1778 Если (VariableName.IsEmpty())
1780   Возвращает false
1783 Объявляет — TArray<FRigVMGraphVariableDescription> LocalVariables = GetGraph()->GetLocalVariables(true);
1784 Перебор — for (FRigVMGraphVariableDescription& LocalVariable : LocalVariables)
1786   Если (LocalVariable.Name == *VariableName)
1788     Возвращает false
1792 Возвращает true
```

<a id="sym-735602"></a>

## URigVMPin::IsBoundToLocalVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 1795 · function

```
bool URigVMPin::IsBoundToLocalVariable() const
```

AST · строки 1795–1813

```
1797 Объявляет — FString VariableName = GetBoundVariableName();
1798 Если (VariableName.IsEmpty())
1800   Возвращает false
1803 Объявляет — TArray<FRigVMGraphVariableDescription> LocalVariables = GetGraph()->GetLocalVariables(false);
1804 Перебор — for (FRigVMGraphVariableDescription& LocalVariable : LocalVariables)
1806   Если (LocalVariable.Name == *VariableName)
1808     Возвращает true
1812 Возвращает false
```

<a id="sym-735603"></a>

## URigVMPin::IsBoundToInputArgument

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 1815 · function

```
bool URigVMPin::IsBoundToInputArgument() const
```

AST · строки 1815–1832

```
1817 Объявляет — FString VariableName = GetBoundVariableName();
1818 Если (VariableName.IsEmpty())
1820   Возвращает false
1823 Если (URigVMFunctionEntryNode* EntryNode = GetGraph()->GetEntryNode())
1825   Если (const URigVMPin* InterfacePin = EntryNode->FindPin(VariableName))
1827     Возвращает !InterfacePin->IsDefinedAsInputVariable()
1831 Возвращает false
```

<a id="sym-735604"></a>

## URigVMPin::CanBeBoundToVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 1834 · function

```
bool URigVMPin::CanBeBoundToVariable(const FRigVMExternalVariable & InExternalVariable,const FString & InSegmentPath) const
```

AST · строки 1834–1884

```
1836 Если (!InExternalVariable.IsValid(true))
1838   Возвращает false
1841 Если (bIsConstant)
1843   Возвращает false
1846 Если (bIsInputVariable && InExternalVariable.IsReadOnly())
1848   Возвращает false
1852 Если (Direction == ERigVMPinDirection::Output)
1854   Возвращает false
1859 Если (IsArray() && !InSegmentPath.IsEmpty())
1861   Возвращает false
1863 Если (IsArray() != InExternalVariable.IsArray())
1865   Возвращает false
1868 Объявляет — FName ExternalCPPType = InExternalVariable.GetExtendedCPPType();
1869 Объявляет — UObject* ExternalCPPTypeObject = const_cast<UObject*>(InExternalVariable.GetCPPTypeObject());
1871 Если (!InSegmentPath.IsEmpty())
1873   Вызывает check(InExternalVariable.GetProperty())
1875   Объявляет — const FProperty* Property = InExternalVariable.GetProperty();
1876   Объявляет — const FRigVMPropertyPath PropertyPath(Property, InSegmentPath);
1877   Записывает в Property значение PropertyPath.GetTailProperty()
1879   Вызывает RigVMPropertyUtils::GetTypeFromProperty(Property, ExternalCPPType, ExternalCPPTypeObject)
1882 Объявляет — const FString CPPBaseType = IsArray() ? GetArrayElementCppType() : GetCPPType();
1883 Возвращает RigVMTypeUtils::AreCompatible(ExternalCPPType, ExternalCPPTypeObject, *CPPBaseType, GetCPPTypeObject())
```

<a id="sym-735605"></a>

## URigVMPin::ShowInDetailsPanelOnly

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 1886 · function

```
bool URigVMPin::ShowInDetailsPanelOnly() const
```

AST · строки 1886–1922

```
1888 Если (CachedShowInDetailsPanelOnly.IsValid())
1890   Возвращает CachedShowInDetailsPanelOnly.GetValue()
1892 Вызывает CachedShowInDetailsPanelOnly.ResetCachedValue()
1894 Ветка препроцессора — #if WITH_EDITOR
1895   Если (GetParentPin() == nullptr)
1897     Если (URigVMUnitNode* UnitNode = Cast<URigVMUnitNode>(GetNode()))
1899       Если (UScriptStruct* ScriptStruct = UnitNode->GetScriptStruct())
1901         Если (FProperty* Property = ScriptStruct->FindPropertyByName(GetFName()))
1903           Если (Property->HasMetaData(FRigVMStruct::DetailsOnlyMetaName))
1905             Записывает в CachedShowInDetailsPanelOnly значение true
1910     Иначе
1910       Если (const URigVMTemplateNode* TemplateNode = Cast<URigVMTemplateNode>(GetNode()))
1912         Если (const FRigVMTemplate* Template = TemplateNode->GetTemplate())
1914           Записывает в CachedShowInDetailsPanelOnly значение !Template->GetArgumentMetaData(GetFName(), FRigVMStruct::DetailsOnlyMetaName).IsEmpty()
1920 Объявляет — static constexpr bool bShowOnlyInDetailsPanel = false;
1921 Возвращает CachedShowInDetailsPanelOnly.Get(bShowOnlyInDetailsPanel)
```

<a id="sym-735606"></a>

## URigVMPin::ToExternalVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 1925 · function

```
FRigVMExternalVariable URigVMPin::ToExternalVariable() const
```

AST · строки 1925–1944

```
1927 Объявляет — FRigVMExternalVariable ExternalVariable;
1929 Объявляет — FString VariableName = GetBoundVariableName();
1930 Если (VariableName.IsEmpty())
1932   Объявляет — FString NodeName, PinPath;
1933   Если (!SplitPinPathAtStart(GetPinPath(), NodeName, VariableName))
1935     Возвращает ExternalVariable
1938   Записывает в VariableName значение VariableName.Replace(TEXT("."), TEXT("_"))
1941 Записывает в ExternalVariable значение RigVMTypeUtils::ExternalVariableFromCPPType(FGuid(), *VariableName, CPPType, GetCPPTypeObject(), false, false)
1943 Возвращает ExternalVariable
```

<a id="sym-735607"></a>

## URigVMPin::IsOrphanPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 1946 · function

```
bool URigVMPin::IsOrphanPin() const
```

AST · строки 1946–1960

```
1948 Если (URigVMPin* RootPin = GetRootPin())
1950   Если (RootPin != this)
1952     Возвращает RootPin->IsOrphanPin()
1955 Если (URigVMNode* Node = GetNode())
1957   Возвращает Node->OrphanedPins.Contains(this)
1959 Возвращает false
```

<a id="sym-735608"></a>

## URigVMPin::GetStructureHash

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 1962 · function

```
uint32 URigVMPin::GetStructureHash() const
```

AST · строки 1962–1969

```
1964 Объявляет — uint32 Hash = GetTypeHash(GetName());
1965 Записывает в Hash значение HashCombine(Hash, GetTypeHash(GetCPPType()))
1966 Записывает в Hash значение HashCombine(Hash, GetTypeHash((int32)GetDirection()))
1967 Записывает в Hash значение HashCombine(Hash, FRigVMRegistry::Get().GetHashForType(GetTypeIndex()))
1968 Возвращает Hash
```

<a id="sym-735609"></a>

## URigVMPin::IsTraitPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 1971 · function

```
bool URigVMPin::IsTraitPin() const
```

AST · строки 1971–1978

```
1973 Если (const URigVMNode* Node = GetNode())
1975   Возвращает Node->IsTraitPin(GetRootPin())
1977 Возвращает false
```

<a id="sym-735610"></a>

## URigVMPin::IsProgrammaticPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 1980 · function

```
bool URigVMPin::IsProgrammaticPin() const
```

AST · строки 1980–1997

```
1984 Если (const URigVMPin* ParentPin = GetParentPin())
1986   Объявляет — UScriptStruct* ScriptStruct = ParentPin->GetScriptStruct();
1987   Если (ScriptStruct && ScriptStruct->IsChildOf(FRigVMTrait::StaticStruct()))
1989     Если (ScriptStruct->FindPropertyByName(GetFName()) == nullptr)
1991       Возвращает true
1996 Возвращает false
```

<a id="sym-735611"></a>

## URigVMPin::GetProgrammaticSubPins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 1999 · function

```
TArray<URigVMPin * > URigVMPin::GetProgrammaticSubPins() const
```

AST · строки 1999–2011

```
2001 Объявляет — TArray<URigVMPin*> ProgrammaticPins;
2002 Перебор — for(URigVMPin* SubPin : SubPins)
2004   Если (SubPin->IsProgrammaticPin())
2006     Вызывает ProgrammaticPins.Add(SubPin)
2010 Возвращает ProgrammaticPins
```

<a id="sym-735612"></a>

## URigVMPin::GetTraitInstance

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 2013 · function

```
TSharedPtr<FStructOnScope> URigVMPin::GetTraitInstance(bool bUseDefaultValueFromPin) const
```

AST · строки 2013–2022

```
2015 Если (const URigVMNode* Node = GetNode())
2017   Возвращает Node->GetTraitInstance(GetRootPin(), bUseDefaultValueFromPin)
2020 Объявляет — static const TSharedPtr<FStructOnScope> EmptyTrait;
2021 Возвращает EmptyTrait
```

<a id="sym-735613"></a>

## URigVMPin::GetTraitScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 2024 · function

```
UScriptStruct * URigVMPin::GetTraitScriptStruct() const
```

AST · строки 2024–2032

```
2026 Если (const URigVMNode* Node = GetNode())
2028   Возвращает Node->GetTraitScriptStruct(GetRootPin())
2031 Возвращает nullptr
```

<a id="sym-735614"></a>

## URigVMPin::GetNodeCachedValueVersion

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 2034 · function

```
const uint32 & URigVMPin::GetNodeCachedValueVersion() const
```

Границы Ctags · строки 2034–2042

```
2036 Если (const URigVMNode* Node = GetNode())
2038   Возвращает Node->GetCachedValueVersion()
2040 Объявляет — static constexpr uint32 InvalidVersion = 0;
2041 Возвращает InvalidVersion
```

<a id="sym-735615"></a>

## URigVMPin::GetCachedValueVersion

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 2044 · function

```
const uint32 & URigVMPin::GetCachedValueVersion() const
```

Границы Ctags · строки 2044–2048

```
2046 Записывает в CombinedPinVersion значение HashCombine(GetNodeCachedValueVersion(), PinVersion)
2047 Возвращает CombinedPinVersion
```

<a id="sym-735616"></a>

## URigVMPin::UpdateTypeInformationIfRequired

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 2050 · function

```
void URigVMPin::UpdateTypeInformationIfRequired() const
```

AST · строки 2050–2083

```
2052 Объявляет — const uint32 CPPTypeObjectHash = GetTypeHash(CPPTypeObject);
2053 Если (CachedCPPTypeObjectHash.IsValid())
2055   Если (CachedCPPTypeObjectHash == CPPTypeObjectHash)
2057     Завершает вызов без значения
2060 Записывает в CachedCPPTypeObjectHash значение CPPTypeObjectHash
2062 Если (CPPTypeObject == nullptr)
2064   Если (CPPTypeObjectPath != NAME_None)
2066     Объявляет — URigVMPin* MutableThis = (URigVMPin*)this;
2067     Записывает в MutableThis->CPPTypeObject значение RigVMTypeUtils::FindObjectFromCPPTypeObjectPath(CPPTypeObjectPath.ToString())
2068     Вызывает RigVMTypeUtils::FixCPPTypeAndObject(MutableThis->CPPType, MutableThis->CPPTypeObject)
2069     Если (!MutableThis->CPPType.IsEmpty())
2071       Записывает в MutableThis->LastKnownTypeIndex значение FRigVMRegistry::Get().FindOrAddType(FRigVMTemplateArgumentType(*CPPType, CPPTypeObject))
2072       Записывает в MutableThis->LastKnownCPPType значение MutableThis->CPPType
2077 Если (CPPTypeObject)
2080   Объявляет — URigVMPin* MutableThis = (URigVMPin*)this;
2081   Записывает в MutableThis->CPPType значение RigVMTypeUtils::PostProcessCPPType(CPPType, CPPTypeObject)
```

<a id="sym-735617"></a>

## URigVMPin::GetCPPTypeObject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 2085 · function

```
UObject * URigVMPin::GetCPPTypeObject() const
```

AST · строки 2085–2089

```
2087 Вызывает UpdateTypeInformationIfRequired()
2088 Возвращает CPPTypeObject
```

<a id="sym-735618"></a>

## URigVMPin::GetScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 2091 · function

```
UScriptStruct * URigVMPin::GetScriptStruct() const
```

AST · строки 2091–2094

```
2093 Возвращает Cast<UScriptStruct>(GetCPPTypeObject())
```

<a id="sym-735619"></a>

## URigVMPin::GetParentScriptStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 2096 · function

```
UScriptStruct * URigVMPin::GetParentScriptStruct(const URigVMUnitNode * FallbackNode) const
```

AST · строки 2096–2111

```
2098 Если (const URigVMPin* ParentPin = GetParentPin())
2100   Если (ParentPin->GetScriptStruct())
2102     Возвращает ParentPin->GetScriptStruct()
2104   Иначе
2106     Возвращает nullptr
2110 Возвращает FallbackNode ? FallbackNode->GetScriptStruct() : nullptr
```

<a id="sym-735620"></a>

## URigVMPin::GetEnum

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 2113 · function

```
UEnum * URigVMPin::GetEnum() const
```

AST · строки 2113–2116

```
2115 Возвращает Cast<UEnum>(GetCPPTypeObject())
```

<a id="sym-735621"></a>

## URigVMPin::GetParentPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 2118 · function

```
URigVMPin * URigVMPin::GetParentPin() const
```

AST · строки 2118–2121

```
2120 Возвращает Cast<URigVMPin>(GetOuter())
```

<a id="sym-735622"></a>

## URigVMPin::GetRootPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 2123 · function

```
URigVMPin * URigVMPin::GetRootPin() const
```

AST · строки 2123–2131

```
2125 Объявляет — URigVMPin* ParentPin = GetParentPin();
2126 Если (ParentPin == nullptr)
2128   Возвращает const_cast<URigVMPin*>(this)
2130 Возвращает ParentPin->GetRootPin()
```

<a id="sym-735623"></a>

## URigVMPin::IsRootPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 2133 · function

```
bool URigVMPin::IsRootPin() const
```

AST · строки 2133–2136

```
2135 Возвращает GetParentPin() == nullptr
```

<a id="sym-735624"></a>

## URigVMPin::GetPinForLink

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 2138 · function

```
URigVMPin * URigVMPin::GetPinForLink() const
```

AST · строки 2138–2159

```
2140 Объявляет — URigVMPin* RootPin = GetRootPin();
2142 Если (!RootPin->HasInjectedUnitNodes())
2144   Возвращает const_cast<URigVMPin*>(this)
2147 Объявляет — URigVMPin* PinForLink = ((Direction == ERigVMPinDirection::Input) || (Direction == ERigVMPinDirection::IO)) ? RootPin->InjectionInfos.Last()->InputPin : RootPin->InjectionInfos.Last()->OutputPin;
2152 Если (RootPin != this)
2154   Объявляет — FString SegmentPath = GetSegmentPath();
2155   Возвращает PinForLink->FindSubPin(SegmentPath)
2158 Возвращает PinForLink
```

<a id="sym-735625"></a>

## URigVMPin::FindLinkForPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 2161 · function

```
URigVMLink * URigVMPin::FindLinkForPin(const URigVMPin * InOtherPin) const
```

AST · строки 2161–2172

```
2163 Перебор — for (URigVMLink* Link : Links)
2165   Если ((Link->GetSourcePin() == this && Link->GetTargetPin() == InOtherPin) || (Link->GetSourcePin() == InOtherPin && Link->GetTargetPin() == this))
2168     Возвращает Link
2171 Возвращает nullptr
```

<a id="sym-735626"></a>

## URigVMPin::GetOriginalPinFromInjectedNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 2174 · function

```
URigVMPin * URigVMPin::GetOriginalPinFromInjectedNode() const
```

AST · строки 2174–2213

```
2176 Если (GetNode() == nullptr)
2178   Возвращает nullptr
2181 Если (URigVMInjectionInfo* Injection = GetNode()->GetInjectionInfo())
2183   Объявляет — URigVMPin* RootPin = GetRootPin();
2184   Объявляет — URigVMPin* OriginalPin = nullptr;
2185   Если (Injection->bInjectedAsInput && Injection->InputPin == RootPin && Injection->OutputPin)
2187     Объявляет — TArray<URigVMPin*> LinkedPins = Injection->OutputPin->GetLinkedTargetPins();
2188     Если (LinkedPins.Num() == 1)
2190       Записывает в OriginalPin значение LinkedPins[0]->GetOriginalPinFromInjectedNode()
2193   Иначе
2193     Если (!Injection->bInjectedAsInput && Injection->OutputPin == RootPin && Injection->InputPin)
2195       Объявляет — TArray<URigVMPin*> LinkedPins = Injection->InputPin->GetLinkedSourcePins();
2196       Если (LinkedPins.Num() == 1)
2198         Записывает в OriginalPin значение LinkedPins[0]->GetOriginalPinFromInjectedNode()
2202   Если (OriginalPin)
2204     Если (this != RootPin)
2206       Записывает в OriginalPin значение OriginalPin->FindSubPin(GetSegmentPath())
2208     Возвращает OriginalPin
2212 Возвращает const_cast<URigVMPin*>(this)
```

<a id="sym-735627"></a>

## URigVMPin::GetSubPins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 2215 · function

```
const TArray<URigVMPin * > & URigVMPin::GetSubPins() const
```

Границы Ctags · строки 2215–2218

```
2217 Возвращает SubPins
```

<a id="sym-735628"></a>

## URigVMPin::GetAllSubPinsRecursively

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 2220 · function

```
TArray<URigVMPin * > URigVMPin::GetAllSubPinsRecursively() const
```

AST · строки 2220–2229

```
2222 Объявляет — TArray<URigVMPin*> AllSubPins;
2223 Вызывает AllSubPins.Append(SubPins)
2224 Перебор — for(const TObjectPtr<URigVMPin>& SubPin : SubPins)
2226   Вызывает AllSubPins.Append(SubPin->GetAllSubPinsRecursively())
2228 Возвращает AllSubPins
```

<a id="sym-735629"></a>

## URigVMPin::FindSubPinView

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 2231 · function

```
URigVMPin * URigVMPin::FindSubPinView(FStringView InPinPath) const
```

AST · строки 2231–2251

```
2233 Объявляет — FStringView Left, Right;
2234 Если (!URigVMPin::SplitPinPathAtStart(InPinPath, Left, Right))
2236   Записывает в Left значение InPinPath
2239 Перебор — for (URigVMPin* Pin : SubPins)
2241   Если (Pin->NameEquals(Left, true))
2243     Если (Right.IsEmpty())
2245       Возвращает Pin
2247     Возвращает Pin->FindSubPinView(Right)
2250 Возвращает nullptr
```

<a id="sym-735630"></a>

## URigVMPin::FindSubPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 2253 · function

```
URigVMPin * URigVMPin::FindSubPin(const FString & InPinPath) const
```

Возвращает результат FindSubPinView с аргументами InPinPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2253–2256

```
2255 Возвращает FindSubPinView(InPinPath)
```

<a id="sym-735631"></a>

## URigVMPin::IsLinkedTo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 2258 · function

```
bool URigVMPin::IsLinkedTo(const URigVMPin * InPin) const
```

AST · строки 2258–2268

```
2260 Перебор — for (const URigVMLink* Link : Links)
2262   Если (Link->GetSourcePin() == InPin || Link->GetTargetPin() == InPin)
2264     Возвращает true
2267 Возвращает false
```

<a id="sym-735632"></a>

## URigVMPin::IsLinked

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 2270 · function

```
bool URigVMPin::IsLinked(bool bRecursive) const
```

AST · строки 2270–2289

```
2272 Если (!GetLinks().IsEmpty())
2274   Возвращает true
2277 Если (bRecursive)
2279   Перебор — for (const URigVMPin* SubPin : SubPins)
2281     Если (SubPin->IsLinked(true))
2283       Возвращает true
2288 Возвращает false
```

<a id="sym-735633"></a>

## URigVMPin::GetLinks

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 2291 · function

```
const TArray<URigVMLink * > & URigVMPin::GetLinks() const
```

Границы Ctags · строки 2291–2294

```
2293 Возвращает Links
```

<a id="sym-735634"></a>

## URigVMPin::GetLinkedSourcePins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 2296 · function

```
TArray<URigVMPin * > URigVMPin::GetLinkedSourcePins(bool bRecursive) const
```

AST · строки 2296–2316

```
2298 Объявляет — TArray<URigVMPin*> Pins;
2299 Перебор — for (URigVMLink* Link : Links)
2301   Если (Link->GetTargetPin() == this)
2303     Вызывает Pins.AddUnique(Link->GetSourcePin())
2307 Если (bRecursive)
2309   Перебор — for (URigVMPin* SubPin : SubPins)
2311     Вызывает Pins.Append(SubPin->GetLinkedSourcePins(bRecursive))
2315 Возвращает Pins
```

<a id="sym-735635"></a>

## URigVMPin::GetLinkedTargetPins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 2318 · function

```
TArray<URigVMPin * > URigVMPin::GetLinkedTargetPins(bool bRecursive) const
```

AST · строки 2318–2338

```
2320 Объявляет — TArray<URigVMPin*> Pins;
2321 Перебор — for (URigVMLink* Link : Links)
2323   Если (Link->GetSourcePin() == this)
2325     Вызывает Pins.AddUnique(Link->GetTargetPin())
2329 Если (bRecursive)
2331   Перебор — for (URigVMPin* SubPin : SubPins)
2333     Вызывает Pins.Append(SubPin->GetLinkedTargetPins(bRecursive))
2337 Возвращает Pins
```

<a id="sym-735636"></a>

## URigVMPin::GetSourceLinks

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 2340 · function

```
TArray<URigVMLink * > URigVMPin::GetSourceLinks(bool bRecursive) const
```

AST · строки 2340–2363

```
2342 Объявляет — TArray<URigVMLink*> Results;
2343 Если (GetDirection() == ERigVMPinDirection::IO || GetDirection() == ERigVMPinDirection::Input)
2346   Перебор — for (URigVMLink* Link : Links)
2348     Если (Link->GetTargetPin() == this)
2350       Вызывает Results.Add(Link)
2354   Если (bRecursive)
2356     Перебор — for (URigVMPin* SubPin : SubPins)
2358       Вызывает Results.Append(SubPin->GetSourceLinks(bRecursive))
2362 Возвращает Results
```

<a id="sym-735637"></a>

## URigVMPin::GetTargetLinks

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 2365 · function

```
TArray<URigVMLink * > URigVMPin::GetTargetLinks(bool bRecursive) const
```

AST · строки 2365–2388

```
2367 Объявляет — TArray<URigVMLink*> Results;
2368 Если (GetDirection() == ERigVMPinDirection::IO || GetDirection() == ERigVMPinDirection::Output)
2371   Перебор — for (URigVMLink* Link : Links)
2373     Если (Link->GetSourcePin() == this)
2375       Вызывает Results.Add(Link)
2379   Если (bRecursive)
2381     Перебор — for (URigVMPin* SubPin : SubPins)
2383       Вызывает Results.Append(SubPin->GetTargetLinks(bRecursive))
2387 Возвращает Results
```

<a id="sym-735638"></a>

## URigVMPin::GetNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 2390 · function

```
URigVMNode * URigVMPin::GetNode() const
```

AST · строки 2390–2405

```
2392 Объявляет — URigVMPin* ParentPin = GetParentPin();
2393 Если (ParentPin)
2395   Возвращает ParentPin->GetNode()
2398 Объявляет — URigVMNode* Node = Cast<URigVMNode>(GetOuter());
2399 Если (IsValid(Node))
2401   Возвращает Node
2404 Возвращает nullptr
```

<a id="sym-735639"></a>

## URigVMPin::GetGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 2407 · function

```
URigVMGraph * URigVMPin::GetGraph() const
```

AST · строки 2407–2416

```
2409 Объявляет — URigVMNode* Node = GetNode();
2410 Если (IsValid(Node))
2412   Возвращает Node->GetGraph()
2415 Возвращает nullptr
```

<a id="sym-735640"></a>

## URigVMPin::CanLink

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 2418 · function

```
bool URigVMPin::CanLink(const URigVMPin * InSourcePin,const URigVMPin * InTargetPin,FString * OutFailureReason,const FRigVMByteCode * InByteCode,ERigVMPinDirection InUserLinkDirection,bool bInAllowNonArgumentPins,bool bEnableTypeCasting)
```

AST · строки 2418–2967

```
2420 Если (InSourcePin == nullptr || InTargetPin == nullptr)
2422   Если (OutFailureReason)
2424     Записывает в *OutFailureReason значение TEXT("One of the pins is nullptr.")
2426   Возвращает false
2429 Если (InSourcePin == InTargetPin)
2431   Если (OutFailureReason)
2433     Записывает в *OutFailureReason значение TEXT("Source and target pins are the same.")
2435   Возвращает false
2438 Если (InSourcePin->ShouldOnlyShowSubPins() || InSourcePin->IsFixedSizeArray())
2440   Если (OutFailureReason)
2442     Записывает в *OutFailureReason значение TEXT("Source pin only allows links to sub-pins.")
2444   Возвращает false
2447 Если (InTargetPin->ShouldOnlyShowSubPins() || InTargetPin->IsFixedSizeArray())
2449   Если (OutFailureReason)
2451     Записывает в *OutFailureReason значение TEXT("Target pin only allows links to sub-pins.")
2453   Возвращает false
2456 Если ((InSourcePin->IsTraitPin() && InSourcePin->IsRootPin()) || (InTargetPin->IsTraitPin() && InTargetPin->IsRootPin()))
2459   Если (OutFailureReason)
2461     Записывает в *OutFailureReason значение TEXT("Cannot add link to root trait pins.")
2463   Возвращает false
2466 Объявляет — URigVMNode* SourceNode = InSourcePin->GetNode();
2467 Объявляет — URigVMNode* TargetNode = InTargetPin->GetNode();
2468 Если (SourceNode == TargetNode)
2470   Если (OutFailureReason)
2472     Записывает в *OutFailureReason значение TEXT("Source and target pins are on the same node.")
2474   Возвращает false
2477 Если (InSourcePin->GetGraph() != InTargetPin->GetGraph())
2479   Если (OutFailureReason)
2481     Записывает в *OutFailureReason значение TEXT("Source and target pins are in different graphs.")
2483   Возвращает false
2486 Если (InSourcePin->Direction != ERigVMPinDirection::Output && InSourcePin->Direction != ERigVMPinDirection::IO)
2489   Если (OutFailureReason)
2491     Записывает в *OutFailureReason значение TEXT("Source pin is not an output.")
2493   Возвращает false
2496 Если (InTargetPin->Direction != ERigVMPinDirection::Input && InTargetPin->Direction != ERigVMPinDirection::IO)
2499   Если (OutFailureReason)
2501     Записывает в *OutFailureReason значение TEXT("Target pin is not an input.")
2503   Возвращает false
2506 Если (InSourcePin->CPPType != InTargetPin->CPPType)
2508   Объявляет — bool bCPPTypesDiffer = true;
2509   Объявляет — static const FString Float = TEXT("float");
2510   Объявляет — static const FString Double = TEXT("double");
2512   Если (FRigVMRegistry::Get().CanMatchTypes(InSourcePin->GetTypeIndex(), InTargetPin->GetTypeIndex(), true))
2514     Записывает в bCPPTypesDiffer значение false
2517   Если (bCPPTypesDiffer)
2519     Если (bEnableTypeCasting && RigVMTypeUtils::CanCastTypes(InSourcePin->GetTypeIndex(), InTargetPin->GetTypeIndex()))
2521       Записывает в bCPPTypesDiffer значение false
2524     Если (bCPPTypesDiffer)
2526       Объявляет — auto TemplateNodeSupportsType = [](const URigVMPin* InPin, const int32& InTypeIndex, FString* OutFailureReason) -> bool { if (URigVMTemplateNode* TemplateNode = Cast<URigVMTemplateNode>(InPin->GetNode())) { if (TemplateNode->SupportsType(InPin, InTypeIndex)) { if (OutFailureReason) { *OutFailureReason = FString(); } } else { return false; } } return true; };
2545       Если (InSourcePin->IsWildCard() && !InTargetPin->IsWildCard())
2547         Записывает в bCPPTypesDiffer значение !TemplateNodeSupportsType(InSourcePin, InTargetPin->GetTypeIndex(), OutFailureReason)
2549       Иначе
2549         Если (InTargetPin->IsWildCard() && !InSourcePin->IsWildCard())
2551           Записывает в bCPPTypesDiffer значение !TemplateNodeSupportsType(InTargetPin, InSourcePin->GetTypeIndex(), OutFailureReason)
2553         Иначе
2553           Если (InSourcePin->IsWildCard() && InTargetPin->IsWildCard())
2556             Объявляет — uint8 SourceLevels = 0;
2557             Объявляет — uint8 TargetLevels = 0;
2558             Объявляет — const URigVMPin* RootSourcePin = InSourcePin;
2559             Объявляет — const URigVMPin* RootTargetPin = InTargetPin;
2560             Цикл с условием — while (RootSourcePin->IsArrayElement())
2562               Операция — SourceLevels++
2563               Записывает в RootSourcePin значение RootSourcePin->GetParentPin()
2565             Цикл с условием — while (RootTargetPin->IsArrayElement())
2567               Операция — TargetLevels++
2568               Записывает в RootTargetPin значение RootTargetPin->GetParentPin()
2571             Объявляет — URigVMTemplateNode* SourceTemplateNode = Cast<URigVMTemplateNode>(RootSourcePin->GetNode());
2572             Объявляет — URigVMTemplateNode* TargetTemplateNode = Cast<URigVMTemplateNode>(RootTargetPin->GetNode());
2573             Объявляет — TArray<int32> SourcePermutations = SourceTemplateNode->GetResolvedPermutationIndices(true);
2574             Объявляет — TArray<int32> TargetPermutations = TargetTemplateNode->GetResolvedPermutationIndices(true);
2575             Объявляет — const FRigVMTemplate* SourceTemplate = SourceTemplateNode->GetTemplate();
2576             Объявляет — const FRigVMTemplate* TargetTemplate = TargetTemplateNode->GetTemplate();
2578             Вызывает ensureMsgf(SourceTemplate != nullptr, TEXT("Source Template can not be resolved. Might have a pin with a type not registered in the RigVM Registry."))
2579             Вызывает ensureMsgf(TargetTemplate != nullptr, TEXT("Target Template can not be resolved. Might have a pin with a type not registered in the RigVM Registry."))
2580             Если (SourceTemplate == nullptr || TargetTemplate == nullptr)
2582               Если (OutFailureReason)
2584                 Записывает в *OutFailureReason значение TEXT("One of the templates can not be resolved. Might have a pin with a type not registered in the RigVM Registry.")
2587               Возвращает false
2590             Объявляет — const FRigVMTemplateArgument* SourceRootArgument = SourceTemplate->FindArgument(RootSourcePin->GetFName());
2591             Объявляет — const FRigVMTemplateArgument* TargetRootArgument = TargetTemplate->FindArgument(RootTargetPin->GetFName());
2593             Объявляет — TArray<TRigVMTypeIndex> SourceTypes;
2594             Объявляет — FRigVMRegistry& Registry = FRigVMRegistry::Get();
2595             Перебор — for (int32 Permutation : SourcePermutations)
2597               Объявляет — TRigVMTypeIndex Type = SourceRootArgument->GetTypeIndex(Permutation);
2598               Цикл — for (int32 i=0; i<SourceLevels; ++i)
2600                 Вызывает check(Registry.IsArrayType(Type))
2601                 Записывает в Type значение Registry.GetBaseTypeFromArrayTypeIndex(Type)
2603               Вызывает SourceTypes.Add(Type)
2605             Перебор — for (int32 Permutation : TargetPermutations)
2607               Объявляет — TRigVMTypeIndex Type = TargetRootArgument->GetTypeIndex(Permutation);
2608               Цикл — for (int32 i=0; i<TargetLevels; ++i)
2610                 Вызывает check(Registry.IsArrayType(Type))
2611                 Записывает в Type значение Registry.GetBaseTypeFromArrayTypeIndex(Type)
2613               Если (SourceTypes.Contains(Type))
2615                 Записывает в bCPPTypesDiffer значение false
2616                 Выходит из ближайшего цикла или switch — break;
2623   Если (bCPPTypesDiffer)
2625     Если (OutFailureReason)
2627       Записывает в *OutFailureReason значение TEXT("Source and target pin types are not compatible.")
2629       Объявляет — const URigVMPin* TemplatePinToCheck = nullptr;
2630       Выбор ветви — switch(InUserLinkDirection)
2632         Ветка ERigVMPinDirection::Input
2634           Записывает в TemplatePinToCheck значение InSourcePin
2635           Выходит из ближайшего цикла или switch — break;
2637         Ветка ERigVMPinDirection::Output
2639           Записывает в TemplatePinToCheck значение InTargetPin
2640           Выходит из ближайшего цикла или switch — break;
2642         Ветка default
2644           Выходит из ближайшего цикла или switch — break;
2648       Если (TemplatePinToCheck)
2650         Если (const URigVMTemplateNode* TemplateNode = Cast<URigVMTemplateNode>(TemplatePinToCheck->GetNode()))
2652           Если (const FRigVMTemplate* Template = TemplateNode->GetTemplate())
2654             Если (const FRigVMTemplateArgument* Argument = Template->FindArgument(TemplatePinToCheck->GetFName()))
2656               Объявляет — const URigVMPin* OtherPin = TemplatePinToCheck == InSourcePin ? InTargetPin : InSourcePin;
2657               Если (Argument->SupportsTypeIndex(OtherPin->GetTypeIndex()))
2659                 Записывает в *OutFailureReason значение TEXT("Link supported - please unresolve template node.")
2666     Возвращает false
2670 Если (!SourceNode->AllowsLinksOn(InSourcePin))
2672   Если (OutFailureReason)
2674     Записывает в *OutFailureReason значение TEXT("Node doesn't allow links on this pin.")
2676   Возвращает false
2679 Если (!TargetNode->AllowsLinksOn(InTargetPin))
2681   Если (OutFailureReason)
2683     Записывает в *OutFailureReason значение TEXT("Node doesn't allow links on this pin.")
2685   Возвращает false
2688 Если (InTargetPin->IsDefinedAsInputVariable())
2690   Если (!InSourcePin->IsDefinedAsInputVariable())
2692     Если (!InSourcePin->IsRootPin())
2694       Если (OutFailureReason)
2696         Записывает в *OutFailureReason значение TEXT("Variable / Ref pins can only be connected to other root variable pins.")
2698       Возвращает false
2701     Объявляет — const URigVMVariableNode* SourceVariableNode = Cast<URigVMVariableNode>(SourceNode);
2702     Если (!SourceVariableNode)
2704       Если (OutFailureReason)
2706         Записывает в *OutFailureReason значение TEXT("Variable / Ref pins can only be connected to other root variable pins.")
2708       Возвращает false
2711     Если (SourceVariableNode->GetValuePin() != InSourcePin)
2713       Если (OutFailureReason)
2715         Записывает в *OutFailureReason значение TEXT("Variable / Ref pins can only be connected to other root variable pins.")
2717       Возвращает false
2720     Если (SourceVariableNode->IsInputArgument())
2722       Если (OutFailureReason)
2724         Записывает в *OutFailureReason значение TEXT("Variable / Ref pins cannot be connected to input arguments.")
2726       Возвращает false
2731 Если (!bInAllowNonArgumentPins)
2733   Если (const URigVMTemplateNode* SourceTemplateNode = Cast<URigVMTemplateNode>(SourceNode))
2735     Если (!SourceNode->IsA<URigVMFunctionEntryNode>() && !SourceNode->IsA<URigVMFunctionReturnNode>())
2737       Если (const FRigVMTemplate* Template = SourceTemplateNode->GetTemplate())
2739         Объявляет — const URigVMPin* RootPin = InSourcePin->GetRootPin();
2740         Если (!RootPin->IsOrphanPin())
2742           Если (!Template->FindArgument(RootPin->GetFName()))
2744             Если (!RootPin->IsExecuteContext())
2746               Если (OutFailureReason)
2748                 Записывает в *OutFailureReason значение FString::Printf(TEXT("Library pin %s supported types need to be reduced."), *RootPin->GetPinPath(true))
2750               Возвращает false
2757   Если (const URigVMTemplateNode* TargetTemplateNode = Cast<URigVMTemplateNode>(TargetNode))
2759     Если (!TargetNode->IsA<URigVMFunctionEntryNode>() && !TargetNode->IsA<URigVMFunctionReturnNode>())
2761       Если (const FRigVMTemplate* Template = TargetTemplateNode->GetTemplate())
2763         Объявляет — const URigVMPin* RootPin = InTargetPin->GetRootPin();
2764         Если (!RootPin->IsOrphanPin())
2766           Если (!Template->FindArgument(RootPin->GetFName()))
2768             Если (!RootPin->IsExecuteContext())
2770               Если (OutFailureReason)
2772                 Записывает в *OutFailureReason значение FString::Printf(TEXT("Library pin %s supported types need to be reduced."), *RootPin->GetPinPath(true))
2774               Возвращает false
2784 Если (const URigVMInjectionInfo* SourceInjectionInfo = SourceNode->GetInjectionInfo())
2786   Если (SourceInjectionInfo->OutputPin != InSourcePin->GetRootPin())
2788     Если (OutFailureReason)
2790       Записывает в *OutFailureReason значение TEXT("Cannot link to a non-exposed pin on an injected node.")
2792     Возвращает false
2797 Если (const URigVMInjectionInfo* TargetInjectionInfo = TargetNode->GetInjectionInfo())
2799   Если (TargetInjectionInfo->InputPin != InTargetPin->GetRootPin())
2801     Если (OutFailureReason)
2803       Записывает в *OutFailureReason значение TEXT("Cannot link to a non-exposed pin on an injected node.")
2805     Возвращает false
2809 Если (InSourcePin->IsLinkedTo(InTargetPin))
2811   Если (OutFailureReason)
2813     Записывает в *OutFailureReason значение TEXT("Source and target pins are already connected.")
2815   Возвращает false
2818 Объявляет — TArray<URigVMNode*> SourceNodes;
2819 Вызывает SourceNodes.Add(SourceNode)
2821 Если (InByteCode)
2823   Объявляет — int32 TargetNodeInstructionIndex = InByteCode->GetFirstInstructionIndexForSubject(TargetNode);
2824   Если (TargetNodeInstructionIndex != INDEX_NONE)
2826     Цикл — for (int32 SourceNodeIndex = 0; SourceNodeIndex < SourceNodes.Num(); SourceNodeIndex++)
2828       Объявляет — bool bNodeCanLinkAnywhere = SourceNodes[SourceNodeIndex]->IsA<URigVMRerouteNode>() || SourceNodes[SourceNodeIndex]->IsA<URigVMVariableNode>();
2831       Если (!bNodeCanLinkAnywhere)
2835         Если (!SourceNodes[SourceNodeIndex]->IsMutable())
2837           Записывает в bNodeCanLinkAnywhere значение true
2841       Если (!bNodeCanLinkAnywhere)
2843         Объявляет — const int32 SourceNodeInstructionIndex = InByteCode->GetFirstInstructionIndexForSubject(SourceNodes[SourceNodeIndex]);
2844         Если (SourceNodeInstructionIndex != INDEX_NONE && SourceNodeInstructionIndex > TargetNodeInstructionIndex)
2847           Если (OutFailureReason)
2849             Объявляет — static constexpr TCHAR IncorrectNodeOrderMessage[] = TEXT("Source node %s (%s) and target node %s (%s) are in the incorrect order.");
2850             Записывает в *OutFailureReason значение FString::Printf( IncorrectNodeOrderMessage, *SourceNodes[SourceNodeIndex]->GetName(), *SourceNodes[SourceNodeIndex]->GetNodeTitle(), *TargetNode->GetName(), *TargetNode->GetNodeTitle())
2858           Возвращает false
2860         Объявляет — const TArray<URigVMNode*> LinkedSourceNodes = SourceNodes[SourceNodeIndex]->GetLinkedSourceNodes();
2861         Перебор — for(URigVMNode* LinkedSourceNode : LinkedSourceNodes)
2863           Вызывает SourceNodes.AddUnique(LinkedSourceNode)
2874 Если (const URigVMCollapseNode* OwningFunction = Cast<URigVMCollapseNode>(SourceNode->FindFunctionForNode()))
2876   Если (OwningFunction->IsPure() && !InSourcePin->IsExecuteContext() && !InTargetPin->IsExecuteContext())
2878     Объявляет — const URigVMPin* SourcePin = InSourcePin;
2879     Цикл с условием — while (SourcePin->GetNode()->IsA<URigVMRerouteNode>())
2881       Если (URigVMRerouteNode* RereouteNode = Cast<URigVMRerouteNode>(SourcePin->GetNode()))
2883         Объявляет — TArray<URigVMPin*> SourcePins = RereouteNode->FindPin(URigVMRerouteNode::ValueName)->GetLinkedSourcePins();
2884         Если (SourcePins.Num() == 1)
2886           Записывает в SourcePin значение SourcePins[0]
2888         Иначе
2890           Выходит из ближайшего цикла или switch — break;
2894     Записывает в SourceNode значение SourcePin->GetNode()
2896     Объявляет — TArray<const URigVMPin*> PinsToVisit = {InTargetPin};
2897     Объявляет — TArray<const URigVMPin*> TargetPins;
2898     Цикл с условием — while (!PinsToVisit.IsEmpty())
2900       Объявляет — const URigVMPin* PinToVisit = PinsToVisit.Pop();
2901       Если (URigVMRerouteNode* RereouteNode = Cast<URigVMRerouteNode>(PinToVisit->GetNode()))
2903         Вызывает PinsToVisit.Append(RereouteNode->FindPin(URigVMRerouteNode::ValueName)->GetLinkedTargetPins())
2905       Иначе
2907         Вызывает TargetPins.Add(PinToVisit)
2911     Перебор — for (const URigVMPin* TargetPin : TargetPins)
2913       Записывает в TargetNode значение TargetPin->GetNode()
2918       Объявляет — const bool bIsIOPin = (TargetPin->GetDirection() == ERigVMPinDirection::IO);
2919       Объявляет — const bool bIsInputVariablePin = TargetPin->IsDefinedAsInputVariable();
2920       Объявляет — const bool bIsConstPin = TargetPin->IsDefinedAsConstant();
2922       Если (bIsConstPin)
2924         Переходит к следующей итерации — continue;
2927       Если (bIsIOPin || bIsInputVariablePin)
2930         Объявляет — const TCHAR* TargetPinKind = bIsInputVariablePin ? TEXT("input variable") : TEXT("IO");
2934         Если (const URigVMVariableNode* VarNode = Cast<URigVMVariableNode>(SourcePin->GetNode()))
2936           Если (VarNode->IsGetter() && !VarNode->IsLocalVariable())
2938             Если (OutFailureReason)
2940               Записывает в *OutFailureReason значение FString::Printf( TEXT("Only local variables can connect to %s pin '%s' in a pure function %s. Non-local data cannot be modified."), TargetPinKind, *TargetPin->GetPinPath(), *OwningFunction->GetName())
2945             Возвращает false
2951         Если (SourceNode->IsA<URigVMFunctionEntryNode>())
2953           Если (OutFailureReason)
2955             Записывает в *OutFailureReason значение FString::Printf( TEXT("Input parameter '%s' cannot connect to %s pin '%s' in a pure function %s. This would allow modification of the input."), *SourcePin->GetName(), TargetPinKind, *TargetPin->GetPinPath(), *OwningFunction->GetName())
2959           Возвращает false
2966 Возвращает true
```

<a id="sym-735641"></a>

## URigVMPin::CanLink::__anonce4546430102

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 2527 · function

```
bool URigVMPin::CanLink::__anonce4546430102(const URigVMPin* InPin, const int32& InTypeIndex, FString* OutFailureReason)
```

Лямбда AST · строки 2527–2543

```
2526 Захват лямбды — []
2528 Если (URigVMTemplateNode* TemplateNode = Cast<URigVMTemplateNode>(InPin->GetNode()))
2530   Если (TemplateNode->SupportsType(InPin, InTypeIndex))
2532     Если (OutFailureReason)
2534       Записывает в *OutFailureReason значение FString()
2537   Иначе
2539     Возвращает false
2542 Возвращает true
```

<a id="sym-735642"></a>

## URigVMPin::HasInjectedUnitNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMPin.cpp, строка 2969 · function

```
bool URigVMPin::HasInjectedUnitNodes() const
```

AST · строки 2969–2980

```
2971 Перебор — for (URigVMInjectionInfo* Info : InjectionInfos)
2973   Если (Info->Node.IsA<URigVMUnitNode>())
2975     Возвращает true
2979 Возвращает false
```

<a id="sym-735643"></a>

## URigVMSchema::URigVMSchema

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 14 · function

```
URigVMSchema::URigVMSchema()
```

AST · строки 14–19

```
15 Инициализирует — : ExecuteContextStruct(nullptr) , Registry(&FRigVMRegistry::Get())
18 Вызывает SetExecuteContextStruct(FRigVMExecuteContext::StaticStruct())
```

<a id="sym-735644"></a>

## URigVMSchema::URigVMSchema

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 21 · function

```
URigVMSchema::URigVMSchema(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–27

```
22 Инициализирует — : Super(ObjectInitializer) , ExecuteContextStruct(nullptr) , Registry(&FRigVMRegistry::Get())
26 Вызывает SetExecuteContextStruct(FRigVMExecuteContext::StaticStruct())
```

<a id="sym-735645"></a>

## URigVMSchema::GetEdGraphSchemaClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 29 · function

```
UClass * URigVMSchema::GetEdGraphSchemaClass() const
```

Возвращает результат URigVMEdGraphSchema::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает URigVMEdGraphSchema::StaticClass()
```

<a id="sym-735646"></a>

## URigVMSchema::GetRuntimeAssetClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 34 · function

```
UClass * URigVMSchema::GetRuntimeAssetClass() const
```

Возвращает результат URigVMRuntimeAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает URigVMRuntimeAsset::StaticClass()
```

<a id="sym-735647"></a>

## URigVMSchema::GetEditorAssetClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 39 · function

```
UClass * URigVMSchema::GetEditorAssetClass() const
```

Возвращает результат URigVMEditorAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает URigVMEditorAsset::StaticClass()
```

<a id="sym-735648"></a>

## URigVMSchema::SupportsType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 44 · function

```
bool URigVMSchema::SupportsType(URigVMController * InController,TRigVMTypeIndex InTypeIndex) const
```

AST · строки 44–49

```
46 Вызывает check(Registry)
47 Объявляет — FRigVMRegistryWriteLock Lock(*Registry);
48 Возвращает SupportsType_NoLock(InController, InTypeIndex, Lock)
```

<a id="sym-735649"></a>

## URigVMSchema::SupportsType_NoLock

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 51 · function

```
bool URigVMSchema::SupportsType_NoLock(URigVMController * InController,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 51–68

```
54 Если (InRegistry->IsExecuteType_NoLock(InTypeIndex))
56   Объявляет — const UStruct* Struct = CastChecked<UStruct>(InRegistry->GetType_NoLock(InTypeIndex).CPPTypeObject);
57   Если (!ValidExecuteContextStructs.Contains(Struct))
59     Если (InController)
61       Объявляет — static constexpr TCHAR Format[] = TEXT("ExecuteContext struct '%s' is not supported.");
62       Вызывает InController->ReportErrorf(Format, *Struct->GetName())
64     Возвращает false
67 Возвращает true
```

<a id="sym-735650"></a>

## URigVMSchema::SupportsUnitFunction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 70 · function

```
bool URigVMSchema::SupportsUnitFunction(URigVMController * InController,const FRigVMFunction * InUnitFunction) const
```

AST · строки 70–75

```
72 Вызывает check(Registry)
73 Объявляет — FRigVMRegistryWriteLock Lock(*Registry);
74 Возвращает SupportsUnitFunction_NoLock(InController, InUnitFunction, Lock)
```

<a id="sym-735651"></a>

## URigVMSchema::SupportsUnitFunction_NoLock

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 77 · function

```
bool URigVMSchema::SupportsUnitFunction_NoLock(URigVMController * InController,const FRigVMFunction * InUnitFunction,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 77–108

```
79 Если (InUnitFunction)
81   Если (const UScriptStruct* FunctionExecuteContextStruct = InUnitFunction->GetExecuteContextStruct_NoLock(InRegistry))
83     Объявляет — const TRigVMTypeIndex TypeIndex = InRegistry->GetTypeIndexFromCPPType_NoLock(FunctionExecuteContextStruct->GetStructCPPName());
84     Если (!SupportsType_NoLock(InController, TypeIndex, InRegistry))
86       Возвращает false
90   Объявляет — const TArray<TRigVMTypeIndex>& ArgumentTypes = InUnitFunction->GetArgumentTypeIndices_NoLock(InRegistry);
91   Перебор — for(const TRigVMTypeIndex& ArgumentType : ArgumentTypes)
93     Если (!SupportsType_NoLock(InController, ArgumentType, InRegistry))
95       Если (InController)
97         Объявляет — const FString CPPTypeString = InRegistry->GetType_NoLock(ArgumentType).CPPType.ToString();
98         Объявляет — static constexpr TCHAR Format[] = TEXT("Unit function '%s' is not supported since type '%s' is not supported.");
99         Вызывает InController->ReportErrorf(Format, *InUnitFunction->GetName(), *CPPTypeString)
101       Возвращает false
104   Возвращает true
107 Возвращает false
```

<a id="sym-735652"></a>

## URigVMSchema::SupportsDispatchFactory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 110 · function

```
bool URigVMSchema::SupportsDispatchFactory(URigVMController * InController,const FRigVMDispatchFactory * InDispatchFactory) const
```

AST · строки 110–115

```
112 Вызывает check(Registry)
113 Объявляет — FRigVMRegistryWriteLock Lock(*Registry);
114 Возвращает SupportsDispatchFactory_NoLock(InController, InDispatchFactory, Lock)
```

<a id="sym-735653"></a>

## URigVMSchema::SupportsDispatchFactory_NoLock

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 117 · function

```
bool URigVMSchema::SupportsDispatchFactory_NoLock(URigVMController * InController,const FRigVMDispatchFactory * InDispatchFactory,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 117–141

```
119 Если (InDispatchFactory)
121   Если (const UScriptStruct* DispatchExecuteContextStruct = InDispatchFactory->GetExecuteContextStruct())
123     Объявляет — const TRigVMTypeIndex TypeIndex = InRegistry->GetTypeIndexFromCPPType_NoLock(DispatchExecuteContextStruct->GetStructCPPName());
124     Если (!SupportsType_NoLock(InController, TypeIndex, InRegistry))
126       Возвращает false
130   Если (const FRigVMTemplate* Template = InDispatchFactory->GetTemplate())
132     Если (!SupportsTemplate_NoLock(InController, Template, InRegistry))
134       Возвращает false
137   Возвращает true
140 Возвращает false
```

<a id="sym-735654"></a>

## URigVMSchema::SupportsTemplate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 143 · function

```
bool URigVMSchema::SupportsTemplate(URigVMController * InController,const FRigVMTemplate * InTemplate) const
```

AST · строки 143–148

```
145 Вызывает check(Registry)
146 Объявляет — FRigVMRegistryWriteLock Lock(*Registry);
147 Возвращает SupportsTemplate_NoLock(InController, InTemplate, Lock)
```

<a id="sym-735655"></a>

## URigVMSchema::SupportsTemplate_NoLock

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 150 · function

```
bool URigVMSchema::SupportsTemplate_NoLock(URigVMController * InController,const FRigVMTemplate * InTemplate,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 150–177

```
152 Если (InTemplate)
158   Объявляет — static const FRigVMDispatchContext DispatchContext;
159   Цикл — for(int32 Index = 0; Index < InTemplate->NumExecuteArguments(DispatchContext); Index++)
161     Объявляет — const TRigVMTypeIndex& TypeIndex = InTemplate->GetExecuteArgument(Index, DispatchContext)->TypeIndex;
162     Если (!SupportsType_NoLock(InController, TypeIndex, InRegistry))
164       Если (InController)
166         Объявляет — const FString CPPTypeString = InRegistry->GetType_NoLock(TypeIndex).CPPType.ToString();
167         Объявляет — static constexpr TCHAR Format[] = TEXT("Template '%s' is not supported since type '%s' is not supported.");
168         Вызывает InController->ReportErrorf(Format, *InTemplate->GetNotation().ToString(), *CPPTypeString)
170       Возвращает false
173   Возвращает true
176 Возвращает false
```

<a id="sym-735656"></a>

## URigVMSchema::SupportsGraphFunction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 179 · function

```
bool URigVMSchema::SupportsGraphFunction(URigVMController * InController,const FRigVMGraphFunctionHeader * InGraphFunction) const
```

AST · строки 179–184

```
181 Вызывает check(Registry)
182 Объявляет — FRigVMRegistryWriteLock Lock(*Registry);
183 Возвращает SupportsGraphFunction_NoLock(InController, InGraphFunction, Lock)
```

<a id="sym-735657"></a>

## URigVMSchema::SupportsGraphFunction_NoLock

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 186 · function

```
bool URigVMSchema::SupportsGraphFunction_NoLock(URigVMController * InController,const FRigVMGraphFunctionHeader * InGraphFunction,FRigVMRegistryHandle & InRegistry) const
```

AST с фрагментами · строки 186–292

```
188 Объявляет — RIGVMSCHEMA_DEFAULT_FUNCTION_BODY if (!Graph)
192 Возвращает false
195 Вызывает check(InGraphFunction)
197 Если (Graph->IsA<URigVMFunctionLibrary>())
199   Если (InController)
201     Объявляет — static const FString Message = TEXT("You cannot place functions inside of the top level function library graph.");
202     Вызывает InController->ReportError(Message)
204   Возвращает false
208 Перебор — for (const FRigVMGraphFunctionArgument& Argument : InGraphFunction->Arguments)
210   Объявляет — TRigVMTypeIndex Type = InRegistry->GetTypeIndexFromCPPType_NoLock(Argument.CPPType.ToString());
211   Если (Type == INDEX_NONE)
213     Если (Argument.IsCPPTypeObjectValid())
215       Объявляет — FRigVMTemplateArgumentType ArgumentType(Argument.CPPType, Argument.CPPTypeObject.Get());
216       Записывает в Type значение InRegistry->FindOrAddType_NoLock(ArgumentType)
220   Если (Type == INDEX_NONE)
222     Если (InController)
224       Вызывает InController->ReportErrorf(TEXT("Cannot add function reference to %s because argument %s has invalid type %s."), *InGraphFunction->Name.ToString(), *Argument.Name.ToString(), *Argument.CPPType.ToString())
226     Возвращает false
230 Объявляет — bool bAllowPrivateFunctions = true;
231 Если (InController)
233   Записывает в bAllowPrivateFunctions значение InController->bAllowPrivateFunctions
236 Если (!bAllowPrivateFunctions)
238   Если (IRigVMClientHost* ClientHost = Graph->GetImplementingOuter<IRigVMClientHost>())
240     Объявляет — bool bIsAvailable = ClientHost->GetRigVMClient()->GetFunctionLibrary()->GetFunctionHostObjectPath() == InGraphFunction->LibraryPointer.HostObject;
242     Если (!bIsAvailable)
244       Если (IRigVMGraphFunctionHost* Host = Cast<IRigVMGraphFunctionHost>(InGraphFunction->LibraryPointer.HostObject.TryLoad()))
246         Записывает в bIsAvailable значение Host->GetRigVMGraphFunctionStore()->IsFunctionPublic(InGraphFunction->LibraryPointer)
249     Если (!bIsAvailable)
251       Если (InController)
253         Вызывает InController->ReportError(TEXT("Function is not available for placement in another graph host."))
255       Возвращает false
260 Если (const URigVMNode* Node = Cast<URigVMNode>(Graph->GetOuter()))
262   Если (const URigVMLibraryNode* LibraryNode = Node->FindFunctionForNode())
264     Если (InGraphFunction->Dependencies.Contains(LibraryNode->GetFunctionIdentifier()))
266       Если (InController)
268         Объявляет — static const FString Message = TEXT("Function is not available for placement in this graph host due to dependency cycles.");
269         Вызывает InController->ReportError(Message)
271       Возвращает false
276 Объявляет — URigVMLibraryNode* ParentLibraryNode = Cast<URigVMLibraryNode>(Graph->GetOuter());
277 Цикл с условием — while (ParentLibraryNode)
279   Если (TSoftObjectPtr<UObject>(ParentLibraryNode).ToSoftObjectPath() == InGraphFunction->LibraryPointer.GetNodeSoftPath())
281     Если (InController)
283       Объявляет — static const FString Message = TEXT("You cannot place functions inside of itself or an indirect recursion.");
284       Вызывает InController->ReportError(Message)
286     Возвращает false
288   Записывает в ParentLibraryNode значение Cast<URigVMLibraryNode>(ParentLibraryNode->GetGraph()->GetOuter())
291 Возвращает true
```

<a id="sym-735658"></a>

## URigVMSchema::SupportsExternalVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 294 · function

```
bool URigVMSchema::SupportsExternalVariable(URigVMController * InController,const FRigVMExternalVariable * InExternalVariable) const
```

AST · строки 294–299

```
296 Вызывает check(Registry)
297 Объявляет — FRigVMRegistryWriteLock Lock(*Registry);
298 Возвращает SupportsExternalVariable_NoLock(InController, InExternalVariable, Lock)
```

<a id="sym-735659"></a>

## URigVMSchema::SupportsExternalVariable_NoLock

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 301 · function

```
bool URigVMSchema::SupportsExternalVariable_NoLock(URigVMController * InController,const FRigVMExternalVariable * InExternalVariable,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 301–316

```
303 Вложенное определение — RIGVMSCHEMA_DEFAULT_FUNCTION_BODY
315 Возвращает false
```

<a id="sym-735660"></a>

## URigVMSchema::SupportsNodeLayouts

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 318 · function

```
bool URigVMSchema::SupportsNodeLayouts(const URigVMGraph * InGraph) const
```

Возвращает результат CVarRigVMEnableNodeLayouts.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–321

```
320 Возвращает CVarRigVMEnableNodeLayouts.GetValueOnAnyThread()
```

<a id="sym-735661"></a>

## URigVMSchema::ShouldUnfoldStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 323 · function

```
bool URigVMSchema::ShouldUnfoldStruct(URigVMController * InController,const UStruct * InStruct) const
```

AST с фрагментами · строки 323–345

```
325 Объявляет — RIGVMSCHEMA_DEFAULT_FUNCTION_BODY if (InStruct == nullptr)
329 Возвращает false
331 Если (InStruct->IsChildOf(UClass::StaticClass()))
333   Возвращает false
335 Если (InStruct->IsChildOf(FRigVMExecutePin::StaticStruct()))
337   Возвращает false
339 Если (InStruct->IsChildOf(RigVMTypeUtils::GetWildCardCPPTypeObject()))
341   Возвращает false
344 Возвращает true
```

<a id="sym-735662"></a>

## URigVMSchema::IsValidNodeName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 347 · function

```
bool URigVMSchema::IsValidNodeName(const URigVMGraph * InGraph,const FName & InNodeName) const
```

AST · строки 347–350

```
349 Возвращает InGraph->IsNameAvailable(InNodeName.ToString())
```

<a id="sym-735663"></a>

## URigVMSchema::CanAddNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 352 · function

```
bool URigVMSchema::CanAddNode(URigVMController * InController,const URigVMNode * InNode) const
```

AST с фрагментами · строки 352–517

```
354 Объявляет — RIGVMSCHEMA_DEFAULT_FUNCTION_BODY if (!Graph)
358 Возвращает false
361 Если (InNode == nullptr)
363   Возвращает false
366 Если (Graph->IsA<URigVMFunctionLibrary>())
368   Если (!CanAddFunction(InController, InNode))
370     Возвращает false
374 Если (const URigVMFunctionReferenceNode* FunctionRefNode = Cast<URigVMFunctionReferenceNode>(InNode))
376   Объявляет — FRigVMGraphFunctionHeader FunctionDefinition = FunctionRefNode->GetReferencedFunctionHeader();
378   Объявляет — bool bSupportsGraphFunction;
380   Объявляет — TGuardValue<bool> GuardErrorReporting(InController->bReportWarningsAndErrors, false);
381   Записывает в bSupportsGraphFunction значение SupportsGraphFunction(InController, &FunctionDefinition)
383   Если (!bSupportsGraphFunction)
385     Объявляет — URigVMFunctionLibrary* TargetLibrary = Graph->GetDefaultFunctionLibrary();
386     Объявляет — URigVMLibraryNode* LocalizedFunctionDefinition = TargetLibrary->FindPreviouslyLocalizedFunction(FunctionDefinition.LibraryPointer);
388     Если ((LocalizedFunctionDefinition == nullptr) && InController->RequestLocalizeFunctionDelegate.IsBound())
390       Если (InController->RequestLocalizeFunctionDelegate.Execute(FunctionDefinition.LibraryPointer))
392         Записывает в LocalizedFunctionDefinition значение TargetLibrary->FindPreviouslyLocalizedFunction(FunctionDefinition.LibraryPointer)
396     Если (LocalizedFunctionDefinition == nullptr)
398       Возвращает false
401     Вызывает InController->SetReferencedFunction(const_cast<URigVMFunctionReferenceNode*>(FunctionRefNode), LocalizedFunctionDefinition, false)
402     Записывает в FunctionDefinition значение FunctionRefNode->GetReferencedFunctionHeader()
404     Если (!SupportsGraphFunction(InController, &FunctionDefinition))
406       Возвращает false
410 Иначе
410   Если (InNode->IsA<URigVMFunctionInterfaceNode>())
413     Если (Graph->IsRootGraph())
415       Объявляет — static const FString Message("Entry and Return nodes can only be added to sub graphs.");
416       Вызывает InController->ReportError(Message)
417       Возвращает false
421     Если (InNode->IsA<URigVMFunctionEntryNode>())
423       Если (const URigVMFunctionEntryNode* ExistingEntryNode = Graph->GetEntryNode())
425         Если (ExistingEntryNode != InNode)
427           Объявляет — static const FString Message("Graphs can only contain on Entry node.");
428           Вызывает InController->ReportError(Message)
429           Возвращает false
434     Иначе
434       Если (InNode->IsA<URigVMFunctionReturnNode>())
436         Если (const URigVMFunctionReturnNode* ExistingReturnNode = Graph->GetReturnNode())
438           Если (ExistingReturnNode != InNode)
440             Объявляет — static const FString Message("Graphs can only contain on Return node.");
441             Вызывает InController->ReportError(Message)
442             Возвращает false
447   Иначе
447     Если (const URigVMCollapseNode* CollapseNode = Cast<URigVMCollapseNode>(InNode))
449       Объявляет — URigVMGraph* ContainedGraph = CollapseNode->GetContainedGraph();
450       Объявляет — const TArray<URigVMNode*> ContainedNodes = CollapseNode->GetContainedNodes();
451       Объявляет — URigVMController* ContainedController = InController->GetControllerForGraph(ContainedGraph);
452       Объявляет — TGuardValue<bool> GuardEditGraph(ContainedGraph->bEditable, true);
453       Перебор — for(const URigVMNode* ContainedNode : ContainedNodes)
455         Если (!CanAddNode(ContainedController, ContainedNode))
457           Возвращает false
461     Иначе
461       Если (const URigVMVariableNode* VariableNode = Cast<URigVMVariableNode>(InNode))
463         Если (const URigVMPin* NamePin = VariableNode->FindPin(URigVMVariableNode::VariableName))
465           Объявляет — const FString VarNameString = NamePin->GetDefaultValue();
466           Если (!VarNameString.IsEmpty())
468             Объявляет — const FName VarName = *VarNameString;
470             Объявляет — TArray<FRigVMExternalVariable> AllVariables = InController->GetAllVariables(true);
471             Перебор — for(const FRigVMExternalVariable& Variable : AllVariables)
473               Если (Variable.GetName().IsEqual(VarName, ENameCase::CaseSensitive))
475                 Возвращает true
478             Возвращает false
482       Иначе
482         Если (InNode->IsEvent())
484           Если (const URigVMUnitNode* InUnitNode = Cast<URigVMUnitNode>(InNode))
486             Если (const UScriptStruct* EventStruct = InUnitNode->GetScriptStruct())
489               Если (!Graph->IsTopLevelGraph())
491                 Объявляет — static const FString Message = TEXT("Event nodes can only be added to top level graphs.");
492                 Вызывает InController->ReportError(Message)
493                 Возвращает false
496               Если (InController->GetAllEventNames().Contains(InUnitNode->GetEventName()))
498                 Объявляет — static const FString Message = FString::Printf(TEXT("An event named %s already exists."), *InUnitNode->GetEventName().ToString());
499                 Вызывает InController->ReportError(Message)
500                 Возвращает false
503               Объявляет — const TObjectPtr<URigVMNode> EventNode = FindEventNode(InController, EventStruct);
504               Объявляет — const bool bHasEventNode = (EventNode != nullptr) && EventNode->CanOnlyExistOnce();
505               Если (bHasEventNode)
507                 Объявляет — const FString ErrorMessage = FString::Printf(TEXT("Rig Graph can only contain one single %s node."), *EventStruct->GetDisplayNameText().ToString());
509                 Вызывает InController->ReportError(ErrorMessage)
510                 Возвращает false
516 Возвращает true
```

<a id="sym-735664"></a>

## URigVMSchema::CanRemoveNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 519 · function

```
bool URigVMSchema::CanRemoveNode(URigVMController * InController,const URigVMNode * InNode) const
```

AST с фрагментами · строки 519–529

```
521 Объявляет — RIGVMSCHEMA_DEFAULT_FUNCTION_BODY if(InNode->IsA<URigVMFunctionInterfaceNode>())
525 Возвращает false
528 Возвращает true
```

<a id="sym-735665"></a>

## URigVMSchema::CanRenameNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 531 · function

```
bool URigVMSchema::CanRenameNode(URigVMController * InController,const URigVMNode * InNode,const FName & InNewNodeName) const
```

AST · строки 531–547

```
533 Вложенное определение — RIGVMSCHEMA_DEFAULT_FUNCTION_BODY
546 Возвращает false
```

<a id="sym-735666"></a>

## URigVMSchema::CanMoveNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 549 · function

```
bool URigVMSchema::CanMoveNode(URigVMController * InController,const URigVMNode * InNode,const FVector2D & InNewPosition) const
```

AST с фрагментами · строки 549–559

```
551 Объявляет — RIGVMSCHEMA_DEFAULT_FUNCTION_BODY if ((InNode->Position - InNewPosition).IsNearlyZero())
555 Возвращает false
558 Возвращает true
```

<a id="sym-735667"></a>

## URigVMSchema::CanResizeNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 561 · function

```
bool URigVMSchema::CanResizeNode(URigVMController * InController,const URigVMNode * InNode,const FVector2D & InNewSize) const
```

AST с фрагментами · строки 561–571

```
563 Объявляет — RIGVMSCHEMA_DEFAULT_FUNCTION_BODY if ((InNode->Size - InNewSize).IsNearlyZero())
567 Возвращает false
570 Возвращает InNode->IsA<URigVMCommentNode>()
```

<a id="sym-735668"></a>

## URigVMSchema::CanSetNodeTitle

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 573 · function

```
bool URigVMSchema::CanSetNodeTitle(URigVMController * InController,const URigVMNode * InNode) const
```

AST · строки 573–589

```
575 Вложенное определение — RIGVMSCHEMA_DEFAULT_FUNCTION_BODY
588 Возвращает false
```

<a id="sym-735669"></a>

## URigVMSchema::CanRecolorNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 591 · function

```
bool URigVMSchema::CanRecolorNode(URigVMController * InController,const URigVMNode * InNode,const FLinearColor & InNewColor) const
```

AST с фрагментами · строки 591–601

```
593 Объявляет — RIGVMSCHEMA_DEFAULT_FUNCTION_BODY if (InNode->NodeColor.Equals(InNewColor, 0.001f))
597 Возвращает false
600 Возвращает InNode->IsA<URigVMCommentNode>() || InNode->IsA<URigVMLibraryNode>()
```

<a id="sym-735670"></a>

## URigVMSchema::CanAddLink

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 603 · function

```
bool URigVMSchema::CanAddLink(URigVMController * InController,const URigVMPin * InSourcePin,const URigVMPin * InTargetPin,const FRigVMByteCode * InByteCode,ERigVMPinDirection InUserLinkDirection,bool bInAllowWildcard,bool bEnableTypeCasting,FString * OutFailureReason) const
```

AST с фрагментами · строки 603–658

```
605 Объявляет — RIGVMSCHEMA_DEFAULT_FUNCTION_BODY if (!Graph)
609 Возвращает false
612 Если (Graph->IsA<URigVMFunctionLibrary>())
614   Объявляет — static const FString FailureReason = TEXT("Cannot add links in function library graphs.");
615   Если (OutFailureReason)
617     Записывает в *OutFailureReason значение FailureReason
619   Возвращает false
622 Если (InSourcePin == nullptr)
624   Объявляет — static const FString FailureReason = TEXT("SourcePin is nullptr.");
625   Если (OutFailureReason)
627     Записывает в *OutFailureReason значение FailureReason
629   Возвращает false
632 Если (InTargetPin == nullptr)
634   Объявляет — static const FString FailureReason = TEXT("TargetPin is nullptr.");
635   Если (OutFailureReason)
637     Записывает в *OutFailureReason значение FailureReason
639   Возвращает false
642 Если ((InSourcePin->GetGraph() != Graph) || (InTargetPin->GetGraph() != Graph))
644   Объявляет — static const FString FailureReason = TEXT("Pin is not valid for graph.");
645   Если (OutFailureReason)
647     Записывает в *OutFailureReason значение FailureReason
649   Возвращает false
652 Если (!URigVMPin::CanLink(InSourcePin, InTargetPin, OutFailureReason, InByteCode, InUserLinkDirection, bInAllowWildcard))
654   Возвращает false
657 Возвращает true
```

<a id="sym-735671"></a>

## URigVMSchema::CanBreakLink

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 660 · function

```
bool URigVMSchema::CanBreakLink(URigVMController * InController,const URigVMPin * InSourcePin,const URigVMPin * InTargetPin) const
```

AST с фрагментами · строки 660–704

```
662 Объявляет — RIGVMSCHEMA_DEFAULT_FUNCTION_BODY if (!Graph)
666 Возвращает false
669 Если (Graph->IsA<URigVMFunctionLibrary>())
671   Объявляет — static const FString FailureReason = TEXT("Cannot break links in function library graphs.");
672   Вызывает InController->ReportError(FailureReason)
673   Возвращает false
676 Если (InSourcePin == nullptr)
678   Объявляет — static const FString FailureReason = TEXT("SourcePin is nullptr.");
679   Вызывает InController->ReportError(FailureReason)
680   Возвращает false
683 Если (InTargetPin == nullptr)
685   Объявляет — static const FString FailureReason = TEXT("TargetPin is nullptr.");
686   Вызывает InController->ReportError(FailureReason)
687   Возвращает false
690 Если ((InSourcePin->GetGraph() != Graph) || (InTargetPin->GetGraph() != Graph))
692   Объявляет — static const FString FailureReason = TEXT("Pin is not valid for graph.");
693   Вызывает InController->ReportError(FailureReason)
694   Возвращает false
697 Если (!InSourcePin->IsLinkedTo(InTargetPin))
699   Возвращает false
701 Вызывает ensure(InTargetPin->IsLinkedTo(InSourcePin))
703 Возвращает true
```

<a id="sym-735672"></a>

## URigVMSchema::CanCollapseNodes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 706 · function

```
bool URigVMSchema::CanCollapseNodes(URigVMController * InController,const TArrayView<URigVMNode * const> & InNodesToCollapse) const
```

AST с фрагментами · строки 706–731

```
708 Если (InNodesToCollapse.IsEmpty())
710   Возвращает false
713 Объявляет — RIGVMSCHEMA_DEFAULT_FUNCTION_BODY if (!Graph)
717 Возвращает false
720 Цикл — for(int32 Index = 0; Index < InNodesToCollapse.Num(); Index++)
722   Если (InNodesToCollapse[Index]->GetGraph() != Graph)
724     Объявляет — static const FString Message = TEXT("You can only collapse nodes within the same graph.");
725     Вызывает InController->ReportError(Message)
726     Возвращает false
730 Возвращает true
```

<a id="sym-735673"></a>

## URigVMSchema::CanExpandNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 733 · function

```
bool URigVMSchema::CanExpandNode(URigVMController * InController,const URigVMNode * InNodeToExpand) const
```

AST с фрагментами · строки 733–752

```
735 Вызывает check(InNodeToExpand)
737 Объявляет — RIGVMSCHEMA_DEFAULT_FUNCTION_BODY if (!Graph)
741 Возвращает false
744 Если (Graph->IsA<URigVMFunctionLibrary>())
746   Объявляет — static const FString Message = TEXT("You cannot expand subgraphs within a function library graph.");
747   Вызывает InController->ReportError(Message)
748   Возвращает false
751 Возвращает true
```

<a id="sym-735674"></a>

## URigVMSchema::CanUnfoldPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 754 · function

```
bool URigVMSchema::CanUnfoldPin(URigVMController * InController,const URigVMPin * InPinToUnfold) const
```

AST с фрагментами · строки 754–773

```
756 Объявляет — RIGVMSCHEMA_DEFAULT_FUNCTION_BODY if (InPinToUnfold->ShouldHideSubPins())
760 Возвращает false
762 Если (InPinToUnfold->IsStruct())
764   Возвращает ShouldUnfoldStruct(InController, InPinToUnfold->GetScriptStruct())
766 Если (InPinToUnfold->IsArray())
768   Возвращает InPinToUnfold->GetDirection() == ERigVMPinDirection::Input || InPinToUnfold->GetDirection() == ERigVMPinDirection::IO || InPinToUnfold->IsFixedSizeArray()
772 Возвращает false
```

<a id="sym-735675"></a>

## URigVMSchema::CanBindVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 775 · function

```
bool URigVMSchema::CanBindVariable(URigVMController * InController,const URigVMPin * InPinToBind,const FRigVMExternalVariable * InVariableToBind,const FString & InNewBoundVariablePath) const
```

AST с фрагментами · строки 775–813

```
777 Объявляет — RIGVMSCHEMA_DEFAULT_FUNCTION_BODY if (!Graph)
781 Возвращает false
784 Если (Graph->IsA<URigVMFunctionLibrary>())
786   Вызывает InController->ReportError(TEXT("Cannot bind pins to variables in function library graphs."))
787   Возвращает false
790 Если (InPinToBind->GetBoundVariablePath() == InNewBoundVariablePath)
792   Возвращает false
795 Если (InPinToBind->GetDirection() != ERigVMPinDirection::Input)
797   Вызывает InController->ReportError(TEXT("Variables can only be bound to input pins."))
798   Возвращает false
801 Если (!InPinToBind->IsRootPin())
803   Вызывает InController->ReportError(TEXT("Variables can only be bound to root pins."))
804   Возвращает false
807 Если (!SupportsType(InController, InVariableToBind->GetTypeIndex()))
809   Возвращает false
812 Возвращает true
```

<a id="sym-735676"></a>

## URigVMSchema::CanUnbindVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 815 · function

```
bool URigVMSchema::CanUnbindVariable(URigVMController * InController,const URigVMPin * InBoundPin) const
```

AST с фрагментами · строки 815–838

```
817 Объявляет — RIGVMSCHEMA_DEFAULT_FUNCTION_BODY if (!Graph)
821 Возвращает false
824 Вызывает check(InBoundPin)
826 Если (Graph->IsA<URigVMFunctionLibrary>())
828   Вызывает InController->ReportError(TEXT("Cannot unbind pins from variables in function library graphs."))
829   Возвращает false
831 Если (!InBoundPin->IsBoundToVariable())
833   Вызывает InController->ReportError(TEXT("Pin is not bound to any variable."))
834   Возвращает false
837 Возвращает true
```

<a id="sym-735677"></a>

## URigVMSchema::CanAddFunction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 840 · function

```
bool URigVMSchema::CanAddFunction(URigVMController * InController,const URigVMNode * InFunctionNode) const
```

AST с фрагментами · строки 840–864

```
842 Объявляет — RIGVMSCHEMA_DEFAULT_FUNCTION_BODY if (!Graph)
846 Возвращает false
849 Если (!Graph->IsA<URigVMFunctionLibrary>())
851   Вызывает InController->ReportError(TEXT("Can only add function definitions to function library graphs."))
852   Возвращает false
855 Если (InFunctionNode)
857   Если (!InFunctionNode->IsA<URigVMCollapseNode>())
859     Возвращает false
863 Возвращает true
```

<a id="sym-735678"></a>

## URigVMSchema::CanRemoveFunction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 866 · function

```
bool URigVMSchema::CanRemoveFunction(URigVMController * InController,const URigVMNode * InFunctionNode) const
```

AST с фрагментами · строки 866–884

```
868 Объявляет — RIGVMSCHEMA_DEFAULT_FUNCTION_BODY if (!Graph)
872 Возвращает false
875 Вызывает check(InFunctionNode)
877 Если (!Graph->IsA<URigVMFunctionLibrary>())
879   Вызывает InController->ReportError(TEXT("Can only remove function definitions from function library graphs."))
880   Возвращает false
883 Возвращает true
```

<a id="sym-735679"></a>

## URigVMSchema::GetSanitizedName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 886 · function

```
FString URigVMSchema::GetSanitizedName(const FString & InName,bool bAllowPeriod,bool bAllowSpace) const
```

AST · строки 886–891

```
888 Объявляет — FString CopiedName = InName;
889 Вызывает SanitizeName(CopiedName, bAllowPeriod, bAllowSpace)
890 Возвращает CopiedName
```

<a id="sym-735680"></a>

## URigVMSchema::GetSanitizedGraphName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 893 · function

```
FString URigVMSchema::GetSanitizedGraphName(const FString & InName) const
```

Возвращает результат GetSanitizedName с аргументами InName, true, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 893–896

```
895 Возвращает GetSanitizedName(InName, true, true)
```

<a id="sym-735681"></a>

## URigVMSchema::GetSanitizedNodeName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 898 · function

```
FString URigVMSchema::GetSanitizedNodeName(const FString & InName) const
```

Возвращает результат GetSanitizedName с аргументами InName, false, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 898–901

```
900 Возвращает GetSanitizedName(InName, false, true)
```

<a id="sym-735682"></a>

## URigVMSchema::GetSanitizedVariableName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 903 · function

```
FString URigVMSchema::GetSanitizedVariableName(const FString & InName) const
```

Возвращает результат GetSanitizedName с аргументами InName, false, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 903–906

```
905 Возвращает GetSanitizedName(InName, false, true)
```

<a id="sym-735683"></a>

## URigVMSchema::GetSanitizedPinName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 908 · function

```
FString URigVMSchema::GetSanitizedPinName(const FString & InName) const
```

Возвращает результат GetSanitizedName с аргументами InName, false, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 908–911

```
910 Возвращает GetSanitizedName(InName, false, true)
```

<a id="sym-735684"></a>

## URigVMSchema::GetSanitizedPinPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 913 · function

```
FString URigVMSchema::GetSanitizedPinPath(const FString & InName) const
```

Возвращает результат GetSanitizedName с аргументами InName, true, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 913–916

```
915 Возвращает GetSanitizedName(InName, true, true)
```

<a id="sym-735685"></a>

## URigVMSchema::GetGraphOuterName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 918 · function

```
FString URigVMSchema::GetGraphOuterName(const URigVMGraph * InGraph) const
```

AST · строки 918–922

```
920 Вызывает check(InGraph)
921 Возвращает GetSanitizedName(InGraph->GetRootGraph()->GetOuter()->GetFName().ToString(), true, false)
```

<a id="sym-735686"></a>

## URigVMSchema::GetValidNodeName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 924 · function

```
FString URigVMSchema::GetValidNodeName(const URigVMGraph * InGraph,const FString & InPrefix) const
```

AST · строки 924–931

```
926 Вызывает check(InGraph)
928 Возвращает GetUniqueName(*InPrefix, [&](const FName& InName) { return InGraph->IsNameAvailable(InName); }, false, true).ToString()
```

<a id="sym-735687"></a>

## URigVMSchema::GetValidNodeName::__anon723b0aad0102

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 928 · function

```
URigVMSchema::GetValidNodeName::__anon723b0aad0102(const FName& InName)
```

Лямбда AST · строки 928–930

```
928 Захват лямбды — [&]
929 Возвращает InGraph->IsNameAvailable(InName)
```

<a id="sym-735688"></a>

## URigVMSchema::SanitizeName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 933 · function

```
void URigVMSchema::SanitizeName(FString & InOutName,bool bAllowPeriod,bool bAllowSpace)
```

AST · строки 933–936

```
935 Вызывает RigVMStringUtils::SanitizeName(InOutName, bAllowPeriod, bAllowSpace, GetMaxNameLength())
```

<a id="sym-735689"></a>

## URigVMSchema::GetUniqueName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 938 · function

```
FName URigVMSchema::GetUniqueName(const FName & InName,TFunction<bool (const FName &)> IsNameAvailablePredicate,bool bAllowPeriod,bool bAllowSpace)
```

AST · строки 938–961

```
941 Объявляет — FString SanitizedPrefix = InName.ToString();
942 Вызывает SanitizeName(SanitizedPrefix, bAllowPeriod, bAllowSpace)
944 Объявляет — static constexpr int32 InitialSuffix = 2;
945 Объявляет — int32 NameSuffix = InitialSuffix;
946 Объявляет — FName Name = *SanitizedPrefix;
948 Цикл с условием — while (!IsNameAvailablePredicate(Name))
950   Если (NameSuffix == InitialSuffix)
952     Записывает в Name значение FName(Name, NameSuffix)
954   Иначе
956     Вызывает Name.SetNumber(NameSuffix)
958   Операция — NameSuffix++
960 Возвращает Name
```

<a id="sym-735690"></a>

## URigVMSchema::SetExecuteContextStruct

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 963 · function

```
void URigVMSchema::SetExecuteContextStruct(UScriptStruct * InExecuteContextStruct)
```

AST · строки 963–982

```
965 Если (InExecuteContextStruct != ExecuteContextStruct)
967   Если (GetClass() == URigVMSchema::StaticClass() && HasAnyFlags(RF_ClassDefaultObject))
971     Вызывает verify(InExecuteContextStruct == FRigVMExecuteContext::StaticStruct())
974   Записывает в ExecuteContextStruct значение InExecuteContextStruct
975   Вызывает ValidExecuteContextStructs.Reset()
977   Если (ExecuteContextStruct)
979     Записывает в ValidExecuteContextStructs значение FRigVMTemplate::GetSuperStructs(ExecuteContextStruct, true)
```

<a id="sym-735691"></a>

## URigVMSchema::IsGraphEditable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 984 · function

```
bool URigVMSchema::IsGraphEditable(const URigVMGraph * InGraph) const
```

AST · строки 984–991

```
986 Если (InGraph)
988   Возвращает InGraph->bEditable
990 Возвращает false
```

<a id="sym-735692"></a>

## URigVMSchema::FindEventNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 993 · function

```
TObjectPtr<URigVMNode> URigVMSchema::FindEventNode(URigVMController * InController,const UScriptStruct * InScriptStruct) const
```

AST · строки 993–1028

```
995 Объявляет — const URigVMGraph* Graph = InController->GetGraph();
996 Вызывает check(Graph)
997 Вызывает check(InScriptStruct)
999 Если (Graph)
1002   Объявляет — FStructOnScope InDefaultStructScope(InScriptStruct);
1004   Объявляет — const TObjectPtr<URigVMNode>* FoundNode = Graph->Nodes.FindByPredicate( [&InDefaultStructScope](const TObjectPtr<URigVMNode>& Node) { if (Node->IsEvent()) { if (URigVMUnitNode* UnitNode = Cast<URigVMUnitNode>(Node)) { // compare default structures TSharedPtr<FStructOnScope> DefaultStructScope = UnitNode->ConstructStructInstance(true); if (DefaultStructScope.IsValid() && InDefaultStructScope.GetStruct() == DefaultStructScope->GetStruct()) { return true; } } } return false; });
1021   Если (FoundNode)
1023     Возвращает *FoundNode
1027 Возвращает TObjectPtr<URigVMNode>()
```

<a id="sym-735693"></a>

## URigVMSchema::FindEventNode::__anon723b0aad0202

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMSchema.cpp, строка 1005 · function

```
URigVMSchema::FindEventNode::__anon723b0aad0202(const TObjectPtr<URigVMNode>& Node)
```

Лямбда AST · строки 1005–1019

```
1005 Захват лямбды — [&InDefaultStructScope]
1006 Если (Node->IsEvent())
1008   Если (URigVMUnitNode* UnitNode = Cast<URigVMUnitNode>(Node))
1011     Объявляет — TSharedPtr<FStructOnScope> DefaultStructScope = UnitNode->ConstructStructInstance(true);
1012     Если (DefaultStructScope.IsValid() && InDefaultStructScope.GetStruct() == DefaultStructScope->GetStruct())
1014       Возвращает true
1018 Возвращает false
```

<a id="sym-735694"></a>

## FRigVMTraitDefaultValueStruct::Init

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMTraitDefaultValueStruct.cpp, строка 9 · function

```
void FRigVMTraitDefaultValueStruct::Init(UScriptStruct * InTraitScriptStruct)
```

Передаёт управление PropertyBag.AddProperty с аргументами DefaultValuePropertyName, EPropertyBagPropertyType::Struct, InTraitScriptStruct. Сам вызов записан как отдельная инструкция.

AST · строки 9–12

```
11 Вызывает PropertyBag.AddProperty(DefaultValuePropertyName, EPropertyBagPropertyType::Struct, InTraitScriptStruct)
```

<a id="sym-735695"></a>

## FRigVMTraitDefaultValueStruct::SetValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMTraitDefaultValueStruct.cpp, строка 14 · function

```
void FRigVMTraitDefaultValueStruct::SetValue(const FString & InDefaultValue)
```

Передаёт управление PropertyBag.SetValueSerializedString с аргументами DefaultValuePropertyName, InDefaultValue. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает PropertyBag.SetValueSerializedString(DefaultValuePropertyName, InDefaultValue)
```

<a id="sym-735696"></a>

## FRigVMTraitDefaultValueStruct::GetValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMModel/RigVMTraitDefaultValueStruct.cpp, строка 19 · function

```
FString FRigVMTraitDefaultValueStruct::GetValue() const
```

AST с фрагментами · строки 19–25

```
21 Объявляет — TValueOrError<FString, EPropertyBagResult> TraitDefaultValue = PropertyBag.GetValueSerializedString(DefaultValuePropertyName);
23 Вызывает check(TraitDefaultValue.HasValue())
24 Возвращает TraitDefaultValue.GetValue()
```

<a id="sym-735697"></a>

## RigVMPythonUtils::PythonizeName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMPythonUtils.cpp, строка 15 · function

```
FString RigVMPythonUtils::PythonizeName(FStringView InName,const RigVMPythonUtils::EPythonizeNameCase InNameCase)
```

AST · строки 15–112

```
19 Объявляет — static const TSet<FString> ReservedKeywords = { TEXT("and"), TEXT("as"), TEXT("assert"), TEXT("async"), TEXT("break"), TEXT("class"), TEXT("continue"), TEXT("def"), TEXT("del"), TEXT("elif"), TEXT("else"), TEXT("except"), TEXT("finally"), TEXT("for"), TEXT("from"), TEXT("global"), TEXT("if"), TEXT("import"), TEXT("in"), TEXT("is"), TEXT("lambda"), TEXT("nonlocal"), TEXT("not"), TEXT("or"), TEXT("pass"), TEXT("raise"), TEXT("return"), TEXT("try"), TEXT("while"), TEXT("with"), TEXT("yield"), TEXT("property"), };
55 Объявляет — FString Name = InName.GetData();
56 Вызывает Name.ReplaceCharInline(' ', '_')
58 Объявляет — FString PythonizedName;
59 Вызывает PythonizedName.Reserve(Name.Len() + 10)
61 Объявляет — static TSharedPtr<IBreakIterator> NameBreakIterator;
62 Если (!NameBreakIterator.IsValid())
64   Записывает в NameBreakIterator значение FBreakIterator::CreateCamelCaseBreakIterator()
67 Вызывает NameBreakIterator->SetStringRef(Name)
68 Цикл — for (int32 PrevBreak = 0, NameBreak = NameBreakIterator->MoveToNext(); NameBreak != INDEX_NONE; NameBreak = NameBreakIterator->MoveToNext())
70   Объявляет — const int32 OrigPythonizedNameLen = PythonizedName.Len();
73   Если (OrigPythonizedNameLen > 0 && PythonizedName[OrigPythonizedNameLen - 1] != TEXT('_'))
75     Обновляет PythonizedName операцией += с TEXT('_')
79   Вызывает PythonizedName.AppendChars(&Name[PrevBreak], NameBreak - PrevBreak)
82   Цикл с условием — while (PythonizedName.Len() > OrigPythonizedNameLen)
84     Объявляет — const int32 CharIndex = PythonizedName.Len() - 1;
85     Если (PythonizedName[CharIndex] != TEXT('_'))
87       Выходит из ближайшего цикла или switch — break;
89     Вызывает PythonizedName.RemoveAt(CharIndex, EAllowShrinking::No)
92   Записывает в PrevBreak значение NameBreak
94 Вызывает NameBreakIterator->ClearString()
96 Если (InNameCase == EPythonizeNameCase::Lower)
98   Вызывает PythonizedName.ToLowerInline()
100 Иначе
100   Если (InNameCase == EPythonizeNameCase::Upper)
102     Вызывает PythonizedName.ToUpperInline()
106 Если (ReservedKeywords.Contains(PythonizedName))
108   Обновляет PythonizedName операцией += с TEXT('_')
111 Возвращает PythonizedName
```

<a id="sym-735698"></a>

## RigVMPythonUtils::TransformToPythonString

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMPythonUtils.cpp, строка 114 · function

```
FString RigVMPythonUtils::TransformToPythonString(const FTransform & Transform)
```

AST · строки 114–127

```
116 Объявляет — static constexpr TCHAR TransformFormat[] = TEXT("unreal.Transform(location=[%f,%f,%f],rotation=[%f,%f,%f],scale=[%f,%f,%f])");
117 Возвращает FString::Printf(TransformFormat, Transform.GetLocation().X, Transform.GetLocation().Y, Transform.GetLocation().Z, Transform.Rotator().Pitch, Transform.Rotator().Yaw, Transform.Rotator().Roll, Transform.GetScale3D().X, Transform.GetScale3D().Y, Transform.GetScale3D().Z)
```

<a id="sym-735699"></a>

## RigVMPythonUtils::Vector2DToPythonString

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMPythonUtils.cpp, строка 129 · function

```
FString RigVMPythonUtils::Vector2DToPythonString(const FVector2D & Vector)
```

AST · строки 129–135

```
131 Объявляет — static constexpr TCHAR Vector2DFormat[] = TEXT("unreal.Vector2D(%f, %f)");
132 Возвращает FString::Printf(Vector2DFormat, Vector.X, Vector.Y)
```

<a id="sym-735700"></a>

## RigVMPythonUtils::LinearColorToPythonString

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMPythonUtils.cpp, строка 137 · function

```
FString RigVMPythonUtils::LinearColorToPythonString(const FLinearColor & Color)
```

AST · строки 137–142

```
139 Объявляет — static constexpr TCHAR LinearColorFormat[] = TEXT("unreal.LinearColor(%f, %f, %f, %f)");
140 Возвращает FString::Printf(LinearColorFormat, Color.R, Color.G, Color.B, Color.A)
```

<a id="sym-735701"></a>

## RigVMPythonUtils::EnumValueToPythonString

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMPythonUtils.cpp, строка 144 · function

```
FString RigVMPythonUtils::EnumValueToPythonString(UEnum * Enum,int64 Value)
```

AST · строки 144–157

```
146 Объявляет — static constexpr TCHAR EnumPrefix[] = TEXT("E");
147 Объявляет — static constexpr TCHAR EnumValueFormat[] = TEXT("unreal.%s.%s");
149 Объявляет — FString EnumName = Enum->GetName();
150 Вызывает EnumName.RemoveFromStart(EnumPrefix, ESearchCase::CaseSensitive)
152 Возвращает FString::Printf( EnumValueFormat, *EnumName, *PythonizeName(Enum->GetNameStringByValue((int64)Value), EPythonizeNameCase::Upper) )
```

<a id="sym-735702"></a>

## RigVMPythonUtils::Print

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMPythonUtils.cpp, строка 160 · function

```
void RigVMPythonUtils::Print(const FString & BlueprintTitle,const FString & InMessage)
```

AST · строки 160–178

```
162 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
164 Если (!MessageLogModule.IsRegisteredLogListing("ControlRigPythonLog"))
166   Объявляет — FMessageLogInitializationOptions InitOptions;
167   Записывает в InitOptions.bShowFilters значение true
168   Записывает в InitOptions.bShowPages значение true
169   Записывает в InitOptions.bAllowClear значение true
170   Записывает в InitOptions.bScrollToBottom значение true
171   Вызывает MessageLogModule.RegisterLogListing("ControlRigPythonLog", LOCTEXT("ControlRigPythonLog", "Control Rig Python Log"), InitOptions)
173 Объявляет — TSharedRef<IMessageLogListing> PythonLog = MessageLogModule.GetLogListing( TEXT("ControlRigPythonLog") );
174 Вызывает PythonLog->SetCurrentPage(FText::FromString(BlueprintTitle))
176 Объявляет — TSharedRef<FTokenizedMessage> Token = FTokenizedMessage::Create(EMessageSeverity::Info, FText::FromString(InMessage));
177 Вызывает PythonLog->AddMessage(Token, false)
```

<a id="sym-735703"></a>

## RigVMPythonUtils::PrintPythonContext

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMPythonUtils.cpp, строка 180 · function

```
void RigVMPythonUtils::PrintPythonContext(const FString & InBlueprintPath)
```

AST · строки 180–208

```
182 Объявляет — FString BlueprintName = InBlueprintPath;
183 Объявляет — int32 DotIndex = BlueprintName.Find(TEXT("."), ESearchCase::IgnoreCase, ESearchDir::FromEnd);
184 Если (DotIndex != INDEX_NONE)
186   Записывает в BlueprintName значение BlueprintName.Right(BlueprintName.Len() - DotIndex - 1)
189 Объявляет — static constexpr TCHAR LoadObjectFormat[] = TEXT("blueprint = unreal.load_object(name = '%s', outer = None)");
190 Объявляет — static constexpr TCHAR DefineFunctionLibraryFormat[] = TEXT("library = blueprint.get_local_function_library()");
191 Объявляет — static constexpr TCHAR DefineLibraryControllerFormat[] = TEXT("library_controller = blueprint.get_controller(library)");
192 Объявляет — static constexpr TCHAR DefineHierarchyFormat[] = TEXT("hierarchy = blueprint.hierarchy");
193 Объявляет — static constexpr TCHAR DefineHierarchyControllerFormat[] = TEXT("hierarchy_controller = hierarchy.get_controller()");
195 Объявляет — TArray<FString> PyCommands = { TEXT("import unreal"), FString::Printf(LoadObjectFormat, *InBlueprintPath), DefineFunctionLibraryFormat, DefineLibraryControllerFormat, DefineHierarchyFormat, DefineHierarchyControllerFormat };
204 Перебор — for (FString& Command : PyCommands)
206   Вызывает RigVMPythonUtils::Print(BlueprintName, Command)
```

<a id="sym-735704"></a>

## URigVMUserWorkflowRegistry::Get

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMUserWorkflowRegistry.cpp, строка 8 · function

```
URigVMUserWorkflowRegistry * URigVMUserWorkflowRegistry::Get()
```

AST · строки 8–11

```
10 Возвращает StaticClass()->GetDefaultObject<URigVMUserWorkflowRegistry>()
```

<a id="sym-735705"></a>

## URigVMUserWorkflowRegistry::RegisterProvider

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMUserWorkflowRegistry.cpp, строка 13 · function

```
int32 URigVMUserWorkflowRegistry::RegisterProvider(const UScriptStruct * InStruct,FRigVMUserWorkflowProvider InProvider)
```

AST · строки 13–18

```
15 Объявляет — const int32 Handle = ++MaxHandle;
16 Вызывает ProvidersForUnits.Emplace(Handle, InStruct, InProvider)
17 Возвращает Handle
```

<a id="sym-735706"></a>

## URigVMUserWorkflowRegistry::RegisterProviderForFunction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMUserWorkflowRegistry.cpp, строка 20 · function

```
int32 URigVMUserWorkflowRegistry::RegisterProviderForFunction(const FString InFunctionNotation,FRigVMUserWorkflowProvider InProvider)
```

AST · строки 20–25

```
22 Объявляет — const int32 Handle = ++MaxHandle;
23 Вызывает ProvidersForDispatchFunctions.Emplace(Handle, InFunctionNotation, InProvider)
24 Возвращает Handle
```

<a id="sym-735707"></a>

## URigVMUserWorkflowRegistry::UnregisterProvider

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMUserWorkflowRegistry.cpp, строка 27 · function

```
void URigVMUserWorkflowRegistry::UnregisterProvider(int32 InHandle)
```

AST · строки 27–40

```
29 Объявляет — int32 NumRemoved = ProvidersForUnits.RemoveAll([InHandle](const TTuple<int32, const UScriptStruct*, FRigVMUserWorkflowProvider>& Provider) -> bool { return Provider.Get<0>() == InHandle; });
33 Если (NumRemoved == 0)
35   Вызывает ProvidersForDispatchFunctions.RemoveAll([InHandle](const TTuple<int32, const FString, FRigVMUserWorkflowProvider>& Provider) -> bool { return Provider.Get<0>() == InHandle; })
```

<a id="sym-735708"></a>

## URigVMUserWorkflowRegistry::UnregisterProvider::__anon50ca4e0a0102

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMUserWorkflowRegistry.cpp, строка 30 · function

```
bool URigVMUserWorkflowRegistry::UnregisterProvider::__anon50ca4e0a0102(const TTuple<int32, const UScriptStruct*, FRigVMUserWorkflowProvider>& Provider)
```

Лямбда AST · строки 30–32

```
29 Захват лямбды — [InHandle]
31 Возвращает Provider.Get<0>() == InHandle
```

<a id="sym-735709"></a>

## URigVMUserWorkflowRegistry::UnregisterProvider::__anon50ca4e0a0202

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMUserWorkflowRegistry.cpp, строка 36 · function

```
bool URigVMUserWorkflowRegistry::UnregisterProvider::__anon50ca4e0a0202(const TTuple<int32, const FString, FRigVMUserWorkflowProvider>& Provider)
```

Лямбда AST · строки 36–38

```
35 Захват лямбды — [InHandle]
37 Возвращает Provider.Get<0>() == InHandle
```

<a id="sym-735710"></a>

## URigVMUserWorkflowRegistry::GetWorkflows

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMUserWorkflowRegistry.cpp, строка 42 · function

```
TArray<FRigVMUserWorkflow> URigVMUserWorkflowRegistry::GetWorkflows(ERigVMUserWorkflowType InType,const UScriptStruct * InStruct,const UObject * InSubject) const
```

AST · строки 42–89

```
44 Объявляет — TArray<FRigVMUserWorkflow> Workflows;
47 Вызывает ProvidersForUnits.RemoveAll([](const TTuple<int32, const UScriptStruct*, FRigVMUserWorkflowProvider>& Provider) -> bool { return !Provider.Get<2>().IsBound(); })
51 Вызывает ProvidersForDispatchFunctions.RemoveAll([](const TTuple<int32, const FString, FRigVMUserWorkflowProvider>& Provider) -> bool { return !Provider.Get<2>().IsBound(); })
57 Если (InStruct)
59   Перебор — for(const TTuple<int32, const UScriptStruct*, FRigVMUserWorkflowProvider>& Provider : ProvidersForUnits)
61     Если (Provider.Get<1>() == InStruct || Provider.Get<1>() == nullptr)
63       Вызывает Workflows.Append(Provider.Get<2>().Execute(InSubject))
67 Иначе
67   Если (const URigVMTemplateNode* TemplateNode = Cast<URigVMTemplateNode>(InSubject))
69     Если (const FRigVMFunction* Function = TemplateNode->GetResolvedFunction())
71       Объявляет — const FString FunctionName = Function->GetName();
72       Перебор — for(const TTuple<int32, const FString, FRigVMUserWorkflowProvider>& Provider : ProvidersForDispatchFunctions)
74         Если (Provider.Get<1>() == FunctionName)
76           Вызывает Workflows.Append(Provider.Get<2>().Execute(InSubject))
82 Записывает в Workflows значение Workflows.FilterByPredicate([InType](const FRigVMUserWorkflow& InWorkflow) -> bool { return uint32(InWorkflow.GetType()) & uint32(InType) && InWorkflow.IsValid(); })
88 Возвращает Workflows
```

<a id="sym-735711"></a>

## URigVMUserWorkflowRegistry::GetWorkflows::__anon50ca4e0a0302

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMUserWorkflowRegistry.cpp, строка 48 · function

```
bool URigVMUserWorkflowRegistry::GetWorkflows::__anon50ca4e0a0302(const TTuple<int32, const UScriptStruct*, FRigVMUserWorkflowProvider>& Provider)
```

Лямбда AST · строки 48–50

```
47 Захват лямбды — []
49 Возвращает !Provider.Get<2>().IsBound()
```

<a id="sym-735712"></a>

## URigVMUserWorkflowRegistry::GetWorkflows::__anon50ca4e0a0402

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMUserWorkflowRegistry.cpp, строка 52 · function

```
bool URigVMUserWorkflowRegistry::GetWorkflows::__anon50ca4e0a0402(const TTuple<int32, const FString, FRigVMUserWorkflowProvider>& Provider)
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — []
53 Возвращает !Provider.Get<2>().IsBound()
```

<a id="sym-735713"></a>

## URigVMUserWorkflowRegistry::GetWorkflows::__anon50ca4e0a0502

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Private/RigVMUserWorkflowRegistry.cpp, строка 83 · function

```
bool URigVMUserWorkflowRegistry::GetWorkflows::__anon50ca4e0a0502(const FRigVMUserWorkflow& InWorkflow)
```

Лямбда AST · строки 83–86

```
82 Захват лямбды — [InType]
84 Возвращает uint32(InWorkflow.GetType()) & uint32(InType) && InWorkflow.IsValid()
```

<a id="sym-735714"></a>

## FRigVMStringTag::FRigVMStringTag

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 25 · function

```
FRigVMStringTag::FRigVMStringTag()
```

AST · строки 25–28

```
26 Инициализирует — : Name(NAME_None) , Color(FLinearColor::Red)
28 Пустое тело функции.
```

<a id="sym-735715"></a>

## FRigVMStringTag::FRigVMStringTag

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 30 · function

```
FRigVMStringTag::FRigVMStringTag(const FName & InName,const FLinearColor & InColor)
```

AST · строки 30–34

```
31 Инициализирует — : Name(InName) , Color(InColor)
33 Пустое тело функции.
```

<a id="sym-735716"></a>

## FRigVMStringTag::GetName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 36 · function

```
const FName & FRigVMStringTag::GetName() const
```

Границы Ctags · строки 36–39

```
38 Возвращает Name
```

<a id="sym-735717"></a>

## FRigVMStringTag::GetColor

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 41 · function

```
const FLinearColor & FRigVMStringTag::GetColor() const
```

Границы Ctags · строки 41–44

```
43 Возвращает Color
```

<a id="sym-735718"></a>

## FRigVMStringTag::IsValid

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 46 · function

```
bool FRigVMStringTag::IsValid() const
```

AST · строки 46–49

```
48 Возвращает !Name.IsNone()
```

<a id="sym-735719"></a>

## FRigVMStringTag::Equals

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 51 · function

```
bool FRigVMStringTag::Equals(const FName & InOther) const
```

AST · строки 51–54

```
53 Возвращает GetName().IsEqual(InOther, ENameCase::CaseSensitive)
```

<a id="sym-735720"></a>

## FRigVMStringTag::Equals

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 56 · function

```
bool FRigVMStringTag::Equals(const FRigVMStringTag & InOther) const
```

AST · строки 56–59

```
58 Возвращает Equals(InOther.GetName())
```

<a id="sym-735721"></a>

## FRigVMStringWithTag::FRigVMStringWithTag

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 70 · prototype

```
FRigVMStringWithTag::FRigVMStringWithTag()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-735722"></a>

## FRigVMStringWithTag::FRigVMStringWithTag

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 72 · function

```
FRigVMStringWithTag::FRigVMStringWithTag(const FString & InString,const FRigVMStringTag & InTag=FRigVMStringTag ())
```

AST · строки 72–76

```
73 Инициализирует — : String(InString) , Tag(InTag)
75 Пустое тело функции.
```

<a id="sym-735723"></a>

## FRigVMStringWithTag::GetString

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 78 · function

```
const FString & FRigVMStringWithTag::GetString() const
```

Границы Ctags · строки 78–81

```
80 Возвращает String
```

<a id="sym-735724"></a>

## FRigVMStringWithTag::GetStringWithTag

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 83 · function

```
FString FRigVMStringWithTag::GetStringWithTag() const
```

AST · строки 83–91

```
85 Если (HasTag())
87   Объявляет — static constexpr TCHAR Format[] = TEXT("%s (%s)");
88   Возвращает FString::Printf(Format, *GetString(), *GetTag().GetName().ToString())
90 Возвращает GetString()
```

<a id="sym-735725"></a>

## FRigVMStringWithTag::HasTag

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 93 · function

```
bool FRigVMStringWithTag::HasTag() const
```

Возвращает результат Tag.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает Tag.IsValid()
```

<a id="sym-735726"></a>

## FRigVMStringWithTag::GetTag

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 98 · function

```
const FRigVMStringTag & FRigVMStringWithTag::GetTag() const
```

Границы Ctags · строки 98–101

```
100 Возвращает Tag
```

<a id="sym-735727"></a>

## FRigVMStringWithTag::operator ==

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 103 · function

```
bool FRigVMStringWithTag::operator ==(const FRigVMStringWithTag & InOther) const
```

Возвращает результат Equals с аргументами InOther. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает Equals(InOther)
```

<a id="sym-735728"></a>

## FRigVMStringWithTag::operator >

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 108 · function

```
bool FRigVMStringWithTag::operator >(const FRigVMStringWithTag & InOther) const
```

AST · строки 108–111

```
110 Возвращает GetString() > InOther.GetString()
```

<a id="sym-735729"></a>

## FRigVMStringWithTag::operator <

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 113 · function

```
bool FRigVMStringWithTag::operator <(const FRigVMStringWithTag & InOther) const
```

AST · строки 113–116

```
115 Возвращает GetString() < InOther.GetString()
```

<a id="sym-735730"></a>

## FRigVMStringWithTag::Equals

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 118 · function

```
bool FRigVMStringWithTag::Equals(const FString & InOther) const
```

AST · строки 118–121

```
120 Возвращает GetString().Equals(InOther, ESearchCase::CaseSensitive)
```

<a id="sym-735731"></a>

## FRigVMStringWithTag::Equals

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 123 · function

```
bool FRigVMStringWithTag::Equals(const FRigVMStringWithTag & InOther) const
```

AST · строки 123–126

```
125 Возвращает Equals(InOther.GetString())
```

<a id="sym-735732"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 133 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FRigVMEdGraphNodeClicked,URigVMEdGraphNode *,const FGeometry &,const FPointerEvent &)
```

Явное объявление · строки 133–133

```
Объявляет многоадресный делегат. Аргументы объявления — (FRigVMEdGraphNodeClicked,URigVMEdGraphNode *,const FGeometry &,const FPointerEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-735733"></a>

## URigVMEdGraph::URigVMEdGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 141 · prototype

```
UE_API URigVMEdGraph::URigVMEdGraph()
```

[Разбор связанной реализации](symbols-0734.md#sym-733172)

<a id="sym-735734"></a>

## URigVMEdGraph::GetRigVMClient

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 144 · prototype

```
UE_API FRigVMClient * URigVMEdGraph::GetRigVMClient() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733173)

Комментарий исходника

```
IRigVMEditorSideObject interface
```

<a id="sym-735735"></a>

## URigVMEdGraph::GetRigVMNodePath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 145 · prototype

```
UE_API FString URigVMEdGraph::GetRigVMNodePath() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733174)

<a id="sym-735736"></a>

## URigVMEdGraph::HandleRigVMGraphRenamed

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 146 · prototype

```
UE_API void URigVMEdGraph::HandleRigVMGraphRenamed(const FString & InOldNodePath,const FString & InNewNodePath)
```

[Разбор связанной реализации](symbols-0734.md#sym-733175)

<a id="sym-735737"></a>

## URigVMEdGraph::GetBlueprintDefaultObject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 150 · prototype

```
UE_API const URigVMBlueprint * URigVMEdGraph::GetBlueprintDefaultObject() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733176)

Комментарий исходника

```
Set up this graph
```

<a id="sym-735738"></a>

## URigVMEdGraph::GetAssetDefaultObject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 151 · prototype

```
UE_API const FRigVMEditorAssetInterfacePtr URigVMEdGraph::GetAssetDefaultObject() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733177)

<a id="sym-735739"></a>

## URigVMEdGraph::SetBlueprintClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 152 · prototype

```
UE_API void URigVMEdGraph::SetBlueprintClass(const UClass * InClass)
```

[Разбор связанной реализации](symbols-0734.md#sym-733178)

<a id="sym-735740"></a>

## URigVMEdGraph::InitializeFromBlueprint

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 154 · function

```
void URigVMEdGraph::InitializeFromBlueprint(URigVMBlueprint * InBlueprint)
```

AST · строки 154–154

```
154 Пустое тело функции.
```

<a id="sym-735741"></a>

## URigVMEdGraph::InitializeFromAsset

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 155 · prototype

```
UE_API void URigVMEdGraph::InitializeFromAsset(FRigVMEditorAssetInterfacePtr InAsset)
```

[Разбор связанной реализации](symbols-0734.md#sym-733179)

<a id="sym-735742"></a>

## URigVMEdGraph::IsPreviewGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 156 · prototype

```
UE_API bool URigVMEdGraph::IsPreviewGraph() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733180)

<a id="sym-735743"></a>

## URigVMEdGraph::GetRigVMEdGraphSchema

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 159 · prototype

```
UE_API const URigVMEdGraphSchema * URigVMEdGraph::GetRigVMEdGraphSchema()
```

[Разбор связанной реализации](symbols-0734.md#sym-733181)

Комментарий исходника

```
Get the ed graph schema
```

<a id="sym-735744"></a>

## URigVMEdGraph::Serialize

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 163 · prototype

```
UE_API void URigVMEdGraph::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0734.md#sym-733182)

Комментарий исходника

```
Customize blueprint changes based on backwards compatibility
```

<a id="sym-735745"></a>

## URigVMEdGraph::FindNodeForModelNodeName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 172 · prototype

```
UE_API UEdGraphNode * URigVMEdGraph::FindNodeForModelNodeName(const FName & InModelNodeName,const bool bCacheIfRequired=true)
```

[Разбор связанной реализации](symbols-0734.md#sym-733189)

<a id="sym-735746"></a>

## URigVMEdGraph::GetBlueprint

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 175 · prototype

```
UE_API URigVMBlueprint * URigVMEdGraph::GetBlueprint() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733190)

<a id="sym-735747"></a>

## URigVMEdGraph::GetAsset

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 176 · prototype

```
UE_API FRigVMEditorAssetInterfacePtr URigVMEdGraph::GetAsset() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733192)

<a id="sym-735748"></a>

## URigVMEdGraph::GetModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 177 · prototype

```
UE_API URigVMGraph * URigVMEdGraph::GetModel() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733193)

<a id="sym-735749"></a>

## URigVMEdGraph::GetController

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 178 · prototype

```
UE_API URigVMController * URigVMEdGraph::GetController() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733194)

<a id="sym-735750"></a>

## URigVMEdGraph::IsRootGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 179 · function

```
bool URigVMEdGraph::IsRootGraph() const
```

AST · строки 179–179

```
179 Возвращает GetRootGraph() == this
```

<a id="sym-735751"></a>

## URigVMEdGraph::GetRootGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 180 · prototype

```
UE_API const URigVMEdGraph * URigVMEdGraph::GetRootGraph() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733195)

<a id="sym-735752"></a>

## URigVMEdGraph::HandleModifiedEvent

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 182 · prototype

```
UE_API void URigVMEdGraph::HandleModifiedEvent(ERigVMGraphNotifType InNotifType,URigVMGraph * InGraph,UObject * InSubject)
```

[Разбор связанной реализации](symbols-0734.md#sym-733183)

<a id="sym-735753"></a>

## URigVMEdGraph::HandleModifiedEvent_Internal

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 183 · prototype

```
UE_API bool URigVMEdGraph::HandleModifiedEvent_Internal(ERigVMGraphNotifType InNotifType,URigVMGraph * InGraph,UObject * InSubject)
```

[Разбор связанной реализации](symbols-0734.md#sym-733184)

<a id="sym-735754"></a>

## URigVMEdGraph::GetInstructionIndex

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 185 · prototype

```
UE_API int32 URigVMEdGraph::GetInstructionIndex(const URigVMEdGraphNode * InNode,bool bAsInput)
```

[Разбор связанной реализации](symbols-0734.md#sym-733185)

<a id="sym-735755"></a>

## URigVMEdGraph::CacheEntryNameList

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 187 · prototype

```
UE_API void URigVMEdGraph::CacheEntryNameList()
```

[Разбор связанной реализации](symbols-0734.md#sym-733187)

<a id="sym-735756"></a>

## URigVMEdGraph::GetEntryNameList

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 188 · prototype

```
UE_API const TArray<TSharedPtr<FRigVMStringWithTag>> * URigVMEdGraph::GetEntryNameList(URigVMPin * InPin=nullptr) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733188)

<a id="sym-735757"></a>

## URigVMEdGraph::GetNameListForWidget

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 190 · function

```
const TArray<TSharedPtr<FRigVMStringWithTag>> * URigVMEdGraph::GetNameListForWidget(const FString & InWidgetName) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 190–190

```
190 Возвращает nullptr
```

<a id="sym-735758"></a>

## URigVMEdGraph::AddLocalVariableSearchMetaDataInfo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 192 · prototype

```
UE_API void URigVMEdGraph::AddLocalVariableSearchMetaDataInfo(const FName InVariableName,TArray<UBlueprintExtension::FSearchTagDataPair> & OutTaggedMetaData) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733191)

<a id="sym-735759"></a>

## URigVMEdGraph::AddNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 202 · prototype

```
UE_API void URigVMEdGraph::AddNode(UEdGraphNode * NodeToAdd,bool bUserAction=false,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0734.md#sym-733196)

<a id="sym-735760"></a>

## URigVMEdGraph::RemoveNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 210 · prototype

```
UE_API void URigVMEdGraph::RemoveNode(UEdGraphNode * InNode)
```

[Разбор связанной реализации](symbols-0734.md#sym-733197)

<a id="sym-735761"></a>

## URigVMEdGraph::HandleVMCompiledEvent

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraph.h, строка 213 · prototype

```
UE_API void URigVMEdGraph::HandleVMCompiledEvent(UObject * InCompiledObject,URigVM * InVM,FRigVMExtendedExecuteContext & InContext)
```

[Разбор связанной реализации](symbols-0734.md#sym-733198)

<a id="sym-735762"></a>

## URigVMEdGraphNode::SetSubTitleEnabled

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 84 · function

```
void URigVMEdGraphNode::SetSubTitleEnabled(bool bEnabled=true)
```

Выполняет присваивание bSubTitleEnabled из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–87

```
86 Записывает в bSubTitleEnabled значение bEnabled
```

<a id="sym-735763"></a>

## URigVMEdGraphNode::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 89 · prototype

```
URigVMEdGraphNode::DECLARE_MULTICAST_DELEGATE(FNodeTitleDirtied)
```

Явное объявление · строки 89–89

```
Объявляет многоадресный делегат. Аргументы объявления — (FNodeTitleDirtied). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-735764"></a>

## URigVMEdGraphNode::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 90 · prototype

```
URigVMEdGraphNode::DECLARE_MULTICAST_DELEGATE(FNodePinsChanged)
```

Явное объявление · строки 90–90

```
Объявляет многоадресный делегат. Аргументы объявления — (FNodePinsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-735765"></a>

## URigVMEdGraphNode::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 91 · prototype

```
URigVMEdGraphNode::DECLARE_MULTICAST_DELEGATE(FNodePinExpansionChanged)
```

Явное объявление · строки 91–91

```
Объявляет многоадресный делегат. Аргументы объявления — (FNodePinExpansionChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-735766"></a>

## URigVMEdGraphNode::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 92 · prototype

```
URigVMEdGraphNode::DECLARE_MULTICAST_DELEGATE(FNodeBeginRemoval)
```

Явное объявление · строки 92–92

```
Объявляет многоадресный делегат. Аргументы объявления — (FNodeBeginRemoval). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-735767"></a>

## URigVMEdGraphNode::FPinPair::FPinPair

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 96 · function

```
URigVMEdGraphNode::FPinPair::FPinPair()
```

AST · строки 96–99

```
97 Инициализирует — : InputPin(nullptr) , OutputPin(nullptr)
99 Пустое тело функции.
```

<a id="sym-735768"></a>

## URigVMEdGraphNode::FPinPair::IsValid

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 103 · function

```
bool URigVMEdGraphNode::FPinPair::IsValid() const
```

AST · строки 103–103

```
103 Возвращает InputPin != nullptr || OutputPin != nullptr
```

<a id="sym-735769"></a>

## URigVMEdGraphNode::URigVMEdGraphNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 106 · prototype

```
UE_API URigVMEdGraphNode::URigVMEdGraphNode()
```

[Разбор связанной реализации](symbols-0734.md#sym-733199)

<a id="sym-735770"></a>

## URigVMEdGraphNode::Modify

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 110 · function

```
bool URigVMEdGraphNode::Modify(bool bAlwaysMarkDirty=true)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 110–110

```
110 Возвращает false
```

<a id="sym-735771"></a>

## URigVMEdGraphNode::GetNodeTitle

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 114 · prototype

```
UE_API FText URigVMEdGraphNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733200)

Комментарий исходника

```
UEdGraphNode Interface.
```

<a id="sym-735772"></a>

## URigVMEdGraphNode::GetNodeTitleColor

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 115 · prototype

```
UE_API FLinearColor URigVMEdGraphNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733270)

<a id="sym-735773"></a>

## URigVMEdGraphNode::GetNodeBodyTintColor

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 116 · prototype

```
UE_API FLinearColor URigVMEdGraphNode::GetNodeBodyTintColor() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733271)

<a id="sym-735774"></a>

## URigVMEdGraphNode::ShowPaletteIconOnNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 117 · prototype

```
UE_API bool URigVMEdGraphNode::ShowPaletteIconOnNode() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733272)

<a id="sym-735775"></a>

## URigVMEdGraphNode::GetIconAndTint

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 118 · prototype

```
UE_API FSlateIcon URigVMEdGraphNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733273)

<a id="sym-735776"></a>

## URigVMEdGraphNode::AllocateDefaultPins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 119 · prototype

```
UE_API void URigVMEdGraphNode::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0734.md#sym-733268)

<a id="sym-735777"></a>

## URigVMEdGraphNode::ReconstructNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 120 · prototype

```
UE_API void URigVMEdGraphNode::ReconstructNode()
```

[Разбор связанной реализации](symbols-0734.md#sym-733201)

<a id="sym-735778"></a>

## URigVMEdGraphNode::ReconstructNode_Internal

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 121 · prototype

```
UE_API void URigVMEdGraphNode::ReconstructNode_Internal(bool bForce=false)
```

[Разбор связанной реализации](symbols-0734.md#sym-733202)

<a id="sym-735779"></a>

## URigVMEdGraphNode::GetNodeContextMenuActions

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 122 · prototype

```
UE_API void URigVMEdGraphNode::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733274)

<a id="sym-735780"></a>

## URigVMEdGraphNode::DestroyNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 123 · prototype

```
UE_API void URigVMEdGraphNode::DestroyNode()
```

[Разбор связанной реализации](symbols-0734.md#sym-733276)

<a id="sym-735781"></a>

## URigVMEdGraphNode::PinDefaultValueChanged

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 124 · prototype

```
UE_API void URigVMEdGraphNode::PinDefaultValueChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0734.md#sym-733277)

<a id="sym-735782"></a>

## URigVMEdGraphNode::GetTooltipText

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 125 · prototype

```
UE_API FText URigVMEdGraphNode::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733289)

<a id="sym-735783"></a>

## URigVMEdGraphNode::CanCreateUnderSpecifiedSchema

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 126 · prototype

```
UE_API bool URigVMEdGraphNode::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * InSchema) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733292)

<a id="sym-735784"></a>

## URigVMEdGraphNode::AutowireNewNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 127 · prototype

```
UE_API void URigVMEdGraphNode::AutowireNewNode(UEdGraphPin * FromPin)
```

[Разбор связанной реализации](symbols-0734.md#sym-733293)

<a id="sym-735785"></a>

## URigVMEdGraphNode::SupportsCommentBubble

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 128 · function

```
bool URigVMEdGraphNode::SupportsCommentBubble() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 128–128

```
128 Возвращает false
```

<a id="sym-735786"></a>

## URigVMEdGraphNode::IsSelectedInEditor

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 129 · prototype

```
UE_API bool URigVMEdGraphNode::IsSelectedInEditor() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733294)

<a id="sym-735787"></a>

## URigVMEdGraphNode::ShouldDrawNodeAsControlPointOnly

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 130 · prototype

```
UE_API bool URigVMEdGraphNode::ShouldDrawNodeAsControlPointOnly(int32 & OutInputPinIndex,int32 & OutOutputPinIndex) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733295)

<a id="sym-735788"></a>

## URigVMEdGraphNode::BeginDestroy

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 131 · prototype

```
UE_API void URigVMEdGraphNode::BeginDestroy()
```

[Разбор связанной реализации](symbols-0734.md#sym-733296)

<a id="sym-735789"></a>

## URigVMEdGraphNode::AddPinSearchMetaDataInfo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 134 · prototype

```
UE_API void URigVMEdGraphNode::AddPinSearchMetaDataInfo(const UEdGraphPin * Pin,TArray<FSearchTagDataPair> & OutTaggedMetaData) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733297)

<a id="sym-735790"></a>

## URigVMEdGraphNode::AddRigVMSearchMetaDataInfo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 136 · prototype

```
UE_API void URigVMEdGraphNode::AddRigVMSearchMetaDataInfo(TArray<struct UBlueprintExtension::FSearchTagDataPair> & OutTaggedMetaData) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733298)

<a id="sym-735791"></a>

## URigVMEdGraphNode::AddRigVMPinSearchMetaDataInfo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 137 · prototype

```
UE_API void URigVMEdGraphNode::AddRigVMPinSearchMetaDataInfo(const UEdGraphPin * Pin,TArray<UBlueprintExtension::FSearchTagDataPair> & OutTaggedMetaData) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733299)

<a id="sym-735792"></a>

## URigVMEdGraphNode::GetPinMetaData

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 140 · prototype

```
UE_API FString URigVMEdGraphNode::GetPinMetaData(FName InPinName,FName InKey)
```

[Разбор связанной реализации](symbols-0734.md#sym-733305)

<a id="sym-735793"></a>

## URigVMEdGraphNode::MakeNameValidator

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 141 · prototype

```
UE_API TSharedPtr<class INameValidatorInterface> URigVMEdGraphNode::MakeNameValidator() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733306)

<a id="sym-735794"></a>

## URigVMEdGraphNode::RequestRename

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 142 · prototype

```
UE_API void URigVMEdGraphNode::RequestRename(float InDelay=0.f)
```

[Разбор связанной реализации](symbols-0734.md#sym-733307)

<a id="sym-735795"></a>

## URigVMEdGraphNode::IsDeprecated

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 144 · prototype

```
UE_API bool URigVMEdGraphNode::IsDeprecated() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733203)

<a id="sym-735796"></a>

## URigVMEdGraphNode::IsOutDated

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 145 · prototype

```
UE_API bool URigVMEdGraphNode::IsOutDated() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733204)

<a id="sym-735797"></a>

## URigVMEdGraphNode::GetDeprecationResponse

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 146 · prototype

```
UE_API FEdGraphNodeDeprecationResponse URigVMEdGraphNode::GetDeprecationResponse(EEdGraphNodeDeprecationType DeprecationType) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733205)

<a id="sym-735798"></a>

## URigVMEdGraphNode::SetDimensions

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 149 · function

```
void URigVMEdGraphNode::SetDimensions(const FVector2D & InDimensions)
```

Выполняет присваивание Dimensions из InDimensions. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 149–149

```
149 Записывает в Dimensions значение InDimensions
```

<a id="sym-735799"></a>

## URigVMEdGraphNode::GetDimensions

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 152 · function

```
const FVector2D & URigVMEdGraphNode::GetDimensions() const
```

Границы Ctags · строки 152–152

```
152 Возвращает Dimensions
```

<a id="sym-735800"></a>

## URigVMEdGraphNode::IsPinExpanded

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 155 · prototype

```
UE_API bool URigVMEdGraphNode::IsPinExpanded(const FString & InPinPath)
```

[Разбор связанной реализации](symbols-0734.md#sym-733275)

Комментарий исходника

```
Check a pin's expansion state
```

<a id="sym-735801"></a>

## URigVMEdGraphNode::CopyPinDefaultsToModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 158 · prototype

```
UE_API void URigVMEdGraphNode::CopyPinDefaultsToModel(UEdGraphPin * Pin,bool bUndo=false,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0734.md#sym-733278)

Комментарий исходника

```
Propagate pin defaults to underlying properties if they have changed
```

<a id="sym-735802"></a>

## URigVMEdGraphNode::GetBlueprint

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 162 · prototype

```
UE_API URigVMBlueprint * URigVMEdGraphNode::GetBlueprint() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733279)

Комментарий исходника

```
Get the blueprint that this node is contained within
```

<a id="sym-735803"></a>

## URigVMEdGraphNode::GetAsset

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 163 · prototype

```
UE_API FRigVMEditorAssetInterfacePtr URigVMEdGraphNode::GetAsset() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733280)

<a id="sym-735804"></a>

## URigVMEdGraphNode::GetModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 166 · prototype

```
UE_API URigVMGraph * URigVMEdGraphNode::GetModel() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733281)

Комментарий исходника

```
Get the VM model this node lives within
```

<a id="sym-735805"></a>

## URigVMEdGraphNode::GetController

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 169 · prototype

```
UE_API URigVMController * URigVMEdGraphNode::GetController() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733282)

Комментарий исходника

```
Get the blueprint that this node is contained within
```

<a id="sym-735806"></a>

## URigVMEdGraphNode::GetModelNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 172 · prototype

```
UE_API URigVMNode * URigVMEdGraphNode::GetModelNode() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733283)

Комментарий исходника

```
Get the VM node this is node is wrapping
```

<a id="sym-735807"></a>

## URigVMEdGraphNode::GetModelNodeName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 175 · prototype

```
UE_API FName URigVMEdGraphNode::GetModelNodeName() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733284)

Комментарий исходника

```
Get the VM node name this node is wrapping
```

<a id="sym-735808"></a>

## URigVMEdGraphNode::GetModelNodePath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 178 · prototype

```
UE_API const FString & URigVMEdGraphNode::GetModelNodePath() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733285)

Комментарий исходника

```
Get the VM node path this node is wrapping
```

<a id="sym-735809"></a>

## URigVMEdGraphNode::GetModelPinFromPinPath

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 180 · prototype

```
UE_API URigVMPin * URigVMEdGraphNode::GetModelPinFromPinPath(const FString & InPinPath) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733286)

<a id="sym-735810"></a>

## URigVMEdGraphNode::HandleAddAggregateElement

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 183 · prototype

```
UE_API void URigVMEdGraphNode::HandleAddAggregateElement(const FString & InNodePath)
```

[Разбор связанной реализации](symbols-0734.md#sym-733287)

Комментарий исходника

```
Add a new element to the aggregate node referred to by the property path
```

<a id="sym-735811"></a>

## URigVMEdGraphNode::HandleAddArrayElement

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 186 · prototype

```
UE_API void URigVMEdGraphNode::HandleAddArrayElement(FString InPinPath)
```

[Разбор связанной реализации](symbols-0734.md#sym-733212)

Комментарий исходника

```
Add a new array element to the array referred to by the property path
```

<a id="sym-735812"></a>

## URigVMEdGraphNode::HandleClearArray

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 189 · prototype

```
UE_API void URigVMEdGraphNode::HandleClearArray(FString InPinPath)
```

[Разбор связанной реализации](symbols-0734.md#sym-733211)

Комментарий исходника

```
Clear the array referred to by the property path
```

<a id="sym-735813"></a>

## URigVMEdGraphNode::HandleRemoveArrayElement

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 192 · prototype

```
UE_API void URigVMEdGraphNode::HandleRemoveArrayElement(FString InPinPath)
```

[Разбор связанной реализации](symbols-0734.md#sym-733213)

Комментарий исходника

```
Remove the array element referred to by the property path
```

<a id="sym-735814"></a>

## URigVMEdGraphNode::HandleInsertArrayElement

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 195 · prototype

```
UE_API void URigVMEdGraphNode::HandleInsertArrayElement(FString InPinPath)
```

[Разбор связанной реализации](symbols-0734.md#sym-733214)

Комментарий исходника

```
Insert a new array element after the element referred to by the property path
```

<a id="sym-735815"></a>

## URigVMEdGraphNode::GetInstructionIndex

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 197 · prototype

```
UE_API int32 URigVMEdGraphNode::GetInstructionIndex(bool bAsInput) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733215)

<a id="sym-735816"></a>

## URigVMEdGraphNode::IsExcludedFromPreview

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 198 · prototype

```
UE_API bool URigVMEdGraphNode::IsExcludedFromPreview() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733216)

<a id="sym-735817"></a>

## URigVMEdGraphNode::GetTemplate

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 200 · prototype

```
UE_API const FRigVMTemplate * URigVMEdGraphNode::GetTemplate() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733217)

<a id="sym-735818"></a>

## URigVMEdGraphNode::ClearErrorInfo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 202 · prototype

```
UE_API void URigVMEdGraphNode::ClearErrorInfo()
```

[Разбор связанной реализации](symbols-0734.md#sym-733218)

<a id="sym-735819"></a>

## URigVMEdGraphNode::AddErrorInfo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 204 · prototype

```
UE_API void URigVMEdGraphNode::AddErrorInfo(const EMessageSeverity::Type & InSeverity,const FString & InMessage)
```

[Разбор связанной реализации](symbols-0734.md#sym-733219)

<a id="sym-735820"></a>

## URigVMEdGraphNode::SetErrorInfo

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 206 · prototype

```
UE_API void URigVMEdGraphNode::SetErrorInfo(const EMessageSeverity::Type & InSeverity,const FString & InMessage)
```

[Разбор связанной реализации](symbols-0734.md#sym-733220)

<a id="sym-735821"></a>

## URigVMEdGraphNode::FindModelPinFromGraphPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 208 · prototype

```
UE_API URigVMPin * URigVMEdGraphNode::FindModelPinFromGraphPin(const UEdGraphPin * InGraphPin) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733221)

<a id="sym-735822"></a>

## URigVMEdGraphNode::FindGraphPinFromModelPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 209 · prototype

```
UE_API UEdGraphPin * URigVMEdGraphNode::FindGraphPinFromModelPin(const URigVMPin * InModelPin,bool bAsInput) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733222)

<a id="sym-735823"></a>

## URigVMEdGraphNode::FindGraphPinFromCategory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 210 · prototype

```
UE_API UEdGraphPin * URigVMEdGraphNode::FindGraphPinFromCategory(const FString & InCategory,bool bAsInput) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733223)

<a id="sym-735824"></a>

## URigVMEdGraphNode::SynchronizeGraphPinNameWithModelPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 214 · prototype

```
UE_API void URigVMEdGraphNode::SynchronizeGraphPinNameWithModelPin(const URigVMPin * InModelPin,bool bNotify=true)
```

[Разбор связанной реализации](symbols-0734.md#sym-733224)

Комментарий исходника

```
Synchronize the stored name/value/type on the graph pin with the value stored on the node.
If the pin has sub-pins, the value update is done recursively.
```

<a id="sym-735825"></a>

## URigVMEdGraphNode::SynchronizeGraphPinValueWithModelPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 215 · prototype

```
UE_API void URigVMEdGraphNode::SynchronizeGraphPinValueWithModelPin(const URigVMPin * InModelPin)
```

[Разбор связанной реализации](symbols-0734.md#sym-733226)

<a id="sym-735826"></a>

## URigVMEdGraphNode::SynchronizeGraphPinTypeWithModelPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 216 · prototype

```
UE_API void URigVMEdGraphNode::SynchronizeGraphPinTypeWithModelPin(const URigVMPin * InModelPin)
```

[Разбор связанной реализации](symbols-0734.md#sym-733228)

<a id="sym-735827"></a>

## URigVMEdGraphNode::SynchronizeGraphPinExpansionWithModelPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 217 · prototype

```
UE_API void URigVMEdGraphNode::SynchronizeGraphPinExpansionWithModelPin(const URigVMPin * InModelPin)
```

[Разбор связанной реализации](symbols-0734.md#sym-733230)

<a id="sym-735828"></a>

## URigVMEdGraphNode::SyncGraphNodeTitleWithModelNodeTitle

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 219 · prototype

```
UE_API void URigVMEdGraphNode::SyncGraphNodeTitleWithModelNodeTitle()
```

[Разбор связанной реализации](symbols-0734.md#sym-733231)

<a id="sym-735829"></a>

## URigVMEdGraphNode::SyncGraphNodeNameWithModelNodeName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 220 · prototype

```
UE_API void URigVMEdGraphNode::SyncGraphNodeNameWithModelNodeName(const URigVMNode * InModelNode)
```

[Разбор связанной реализации](symbols-0734.md#sym-733232)

<a id="sym-735830"></a>

## URigVMEdGraphNode::OnNodeTitleDirtied

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 222 · function

```
FNodeTitleDirtied & URigVMEdGraphNode::OnNodeTitleDirtied()
```

Границы Ctags · строки 222–222

```
222 Возвращает NodeTitleDirtied
```

<a id="sym-735831"></a>

## URigVMEdGraphNode::OnNodePinsChanged

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 223 · function

```
FNodePinsChanged & URigVMEdGraphNode::OnNodePinsChanged()
```

Границы Ctags · строки 223–223

```
223 Возвращает NodePinsChanged
```

<a id="sym-735832"></a>

## URigVMEdGraphNode::OnNodePinExpansionChanged

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 224 · function

```
FNodePinExpansionChanged & URigVMEdGraphNode::OnNodePinExpansionChanged()
```

Границы Ctags · строки 224–224

```
224 Возвращает NodePinExpansionChanged
```

<a id="sym-735833"></a>

## URigVMEdGraphNode::OnNodeBeginRemoval

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 225 · function

```
FNodeBeginRemoval & URigVMEdGraphNode::OnNodeBeginRemoval()
```

Границы Ctags · строки 225–225

```
225 Возвращает NodeBeginRemoval
```

<a id="sym-735834"></a>

## URigVMEdGraphNode::ModelPinsChanged

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 228 · prototype

```
UE_API bool URigVMEdGraphNode::ModelPinsChanged(bool bForce=false)
```

[Разбор связанной реализации](symbols-0734.md#sym-733243)

Комментарий исходника

```
Called when there's a drastic change in the pins
```

<a id="sym-735835"></a>

## URigVMEdGraphNode::ModelPinAdded

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 231 · prototype

```
UE_API bool URigVMEdGraphNode::ModelPinAdded(const URigVMPin * InModelPin)
```

[Разбор связанной реализации](symbols-0734.md#sym-733252)

Комментарий исходника

```
Called when a model pin is added after the node creation
```

<a id="sym-735836"></a>

## URigVMEdGraphNode::ModelPinRemoved

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 234 · prototype

```
UE_API bool URigVMEdGraphNode::ModelPinRemoved(const URigVMPin * InModelPin)
```

[Разбор связанной реализации](symbols-0734.md#sym-733254)

Комментарий исходника

```
Called when a model pin is being removed
```

<a id="sym-735837"></a>

## URigVMEdGraphNode::DrawAsCompactNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 237 · prototype

```
UE_API bool URigVMEdGraphNode::DrawAsCompactNode() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733255)

Комментарий исходника

```
Returns true if this node is relying on the cast template
```

<a id="sym-735838"></a>

## URigVMEdGraphNode::SetModelNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 240 · prototype

```
UE_API void URigVMEdGraphNode::SetModelNode(URigVMNode * InModelNode)
```

[Разбор связанной реализации](symbols-0734.md#sym-733258)

Комментарий исходника

```
Sets the node's content from an external client, used for preview nodes without a graph
```

<a id="sym-735839"></a>

## URigVMEdGraphNode::GetInputPins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 243 · function

```
const TArray<URigVMPin * > & URigVMEdGraphNode::GetInputPins() const
```

Границы Ctags · строки 243–243

```
243 Возвращает InputPins
```

<a id="sym-735840"></a>

## URigVMEdGraphNode::GetExecutePins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 246 · function

```
const TArray<URigVMPin * > & URigVMEdGraphNode::GetExecutePins() const
```

Границы Ctags · строки 246–246

```
246 Возвращает ExecutePins
```

<a id="sym-735841"></a>

## URigVMEdGraphNode::IsFadedOut

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 249 · prototype

```
UE_API bool URigVMEdGraphNode::IsFadedOut() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733259)

Комментарий исходника

```
Returns true if this Node should be faded out
```

<a id="sym-735842"></a>

## URigVMEdGraphNode::GetFadedOutState

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 252 · prototype

```
UE_API float URigVMEdGraphNode::GetFadedOutState() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733260)

Комментарий исходника

```
Returns 1.0 if the node is 100% opaque, and 0.0 if the node isn't visible.
```

<a id="sym-735843"></a>

## URigVMEdGraphNode::OverrideFadeOutState

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 255 · prototype

```
UE_API void URigVMEdGraphNode::OverrideFadeOutState(TOptional<float> InFadedOutState)
```

[Разбор связанной реализации](symbols-0734.md#sym-733261)

Комментарий исходника

```
Overrides the fade out state of this node
```

<a id="sym-735844"></a>

## URigVMEdGraphNode::ResetFadedOutState

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 258 · function

```
void URigVMEdGraphNode::ResetFadedOutState()
```

Передаёт управление OverrideFadeOutState с аргументами {}. Сам вызов записан как отдельная инструкция.

AST · строки 258–258

```
258 Вызывает OverrideFadeOutState({})
```

<a id="sym-735845"></a>

## URigVMEdGraphNode::UpdatePinLists

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 263 · prototype

```
UE_API void URigVMEdGraphNode::UpdatePinLists()
```

[Разбор связанной реализации](symbols-0734.md#sym-733267)

Комментарий исходника

```
Helper function for AllocateDefaultPins
```

<a id="sym-735846"></a>

## URigVMEdGraphNode::CreateGraphPinFromCategory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 264 · prototype

```
UE_API bool URigVMEdGraphNode::CreateGraphPinFromCategory(const FString & InCategory,EEdGraphPinDirection InDirection)
```

[Разбор связанной реализации](symbols-0734.md#sym-733236)

<a id="sym-735847"></a>

## URigVMEdGraphNode::CreateGraphPinFromModelPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 265 · prototype

```
UE_API bool URigVMEdGraphNode::CreateGraphPinFromModelPin(const URigVMPin * InModelPin,EEdGraphPinDirection InDirection,UEdGraphPin * InParentPin=nullptr)
```

[Разбор связанной реализации](symbols-0734.md#sym-733233)

<a id="sym-735848"></a>

## URigVMEdGraphNode::RemoveGraphSubPins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 266 · prototype

```
UE_API void URigVMEdGraphNode::RemoveGraphSubPins(UEdGraphPin * InParentPin,const TArray<UEdGraphPin * > & InPinsToKeep=TArray<UEdGraphPin * > ())
```

[Разбор связанной реализации](symbols-0734.md#sym-733239)

<a id="sym-735849"></a>

## URigVMEdGraphNode::ModelPinAdded_Internal

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 267 · prototype

```
UE_API bool URigVMEdGraphNode::ModelPinAdded_Internal(const URigVMPin * InModelPin)
```

[Разбор связанной реализации](symbols-0734.md#sym-733253)

<a id="sym-735850"></a>

## URigVMEdGraphNode::ModelPinRemoved_Internal

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 268 · prototype

```
UE_API bool URigVMEdGraphNode::ModelPinRemoved_Internal(const URigVMPin * InModelPin)
```

[Разбор связанной реализации](symbols-0734.md#sym-733262)

<a id="sym-735851"></a>

## URigVMEdGraphNode::CategoryPinAdded_Internal

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 269 · prototype

```
UE_API bool URigVMEdGraphNode::CategoryPinAdded_Internal(const FString & InCategory,EEdGraphPinDirection InDirection)
```

[Разбор связанной реализации](symbols-0734.md#sym-733264)

<a id="sym-735852"></a>

## URigVMEdGraphNode::CategoryPinRemoved_Internal

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 270 · prototype

```
UE_API bool URigVMEdGraphNode::CategoryPinRemoved_Internal(const FString & InCategory)
```

[Разбор связанной реализации](symbols-0734.md#sym-733265)

<a id="sym-735853"></a>

## URigVMEdGraphNode::SetupPinDefaultsFromModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 273 · prototype

```
UE_API void URigVMEdGraphNode::SetupPinDefaultsFromModel(UEdGraphPin * Pin,const URigVMPin * InModelPin=nullptr)
```

[Разбор связанной реализации](symbols-0734.md#sym-733288)

Комментарий исходника

```
Copies default values from underlying properties into pin defaults, for editing
```

<a id="sym-735854"></a>

## URigVMEdGraphNode::ReallocatePinsDuringReconstruction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 276 · prototype

```
UE_API void URigVMEdGraphNode::ReallocatePinsDuringReconstruction(const TArray<UEdGraphPin * > & OldPins)
```

[Разбор связанной реализации](symbols-0734.md#sym-733206)

Комментарий исходника

```
Recreate pins when we reconstruct this node
```

<a id="sym-735855"></a>

## URigVMEdGraphNode::RewireOldPinsToNewPins

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 279 · prototype

```
UE_API void URigVMEdGraphNode::RewireOldPinsToNewPins(TArray<UEdGraphPin * > & InOldPins,TArray<UEdGraphPin * > & InNewPins)
```

[Разбор связанной реализации](symbols-0734.md#sym-733207)

Комментарий исходника

```
Wire-up new pins given old pin wiring
```

<a id="sym-735856"></a>

## URigVMEdGraphNode::PostReconstructNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 282 · prototype

```
UE_API void URigVMEdGraphNode::PostReconstructNode()
```

[Разбор связанной реализации](symbols-0734.md#sym-733209)

Комментарий исходника

```
Handle anything post-reconstruction
```

<a id="sym-735857"></a>

## URigVMEdGraphNode::InvalidateNodeTitle

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 285 · prototype

```
UE_API void URigVMEdGraphNode::InvalidateNodeTitle() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733290)

Комментарий исходника

```
Something that could change our title has changed
```

<a id="sym-735858"></a>

## URigVMEdGraphNode::InvalidateNodeColor

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 288 · prototype

```
UE_API void URigVMEdGraphNode::InvalidateNodeColor()
```

[Разбор связанной реализации](symbols-0734.md#sym-733291)

Комментарий исходника

```
Something that could change our color has changed
```

<a id="sym-735859"></a>

## URigVMEdGraphNode::DestroyPinList

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 291 · prototype

```
UE_API void URigVMEdGraphNode::DestroyPinList(TArray<UEdGraphPin * > & InPins)
```

[Разбор связанной реализации](symbols-0734.md#sym-733208)

Комментарий исходника

```
Destroy all pins in an array
```

<a id="sym-735860"></a>

## URigVMEdGraphNode::SetColorFromModel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 294 · prototype

```
UE_API void URigVMEdGraphNode::SetColorFromModel(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-0734.md#sym-733210)

Комментарий исходника

```
Sets the body + title color from a color provided by the model
```

<a id="sym-735861"></a>

## URigVMEdGraphNode::GetPinTypeForModelPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 296 · prototype

```
UE_API FEdGraphPinType URigVMEdGraphNode::GetPinTypeForModelPin(const URigVMPin * InModelPin)
```

[Разбор связанной реализации](symbols-0734.md#sym-733300)

<a id="sym-735862"></a>

## URigVMEdGraphNode::GetPinTypeForCategoryPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 297 · prototype

```
UE_API FEdGraphPinType URigVMEdGraphNode::GetPinTypeForCategoryPin()
```

[Разбор связанной реализации](symbols-0734.md#sym-733301)

<a id="sym-735863"></a>

## URigVMEdGraphNode::ConfigurePin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 299 · prototype

```
UE_API void URigVMEdGraphNode::ConfigurePin(UEdGraphPin * EdGraphPin,const URigVMPin * ModelPin) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733302)

<a id="sym-735864"></a>

## URigVMEdGraphNode::GetNodeTopologyVersion

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 302 · function

```
int32 URigVMEdGraphNode::GetNodeTopologyVersion() const
```

AST · строки 302–302

```
302 Возвращает NodeTopologyVersion
```

<a id="sym-735865"></a>

## URigVMEdGraphNode::PinListForPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 305 · prototype

```
UE_API TArray<URigVMPin * > & URigVMEdGraphNode::PinListForPin(const URigVMPin * InModelPin)
```

[Разбор связанной реализации](symbols-0734.md#sym-733303)

<a id="sym-735866"></a>

## URigVMEdGraphNode::UpdateVisualSettings

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 311 · prototype

```
UE_API void URigVMEdGraphNode::UpdateVisualSettings()
```

[Разбор связанной реализации](symbols-0734.md#sym-733304)

<a id="sym-735867"></a>

## FRigVMGraphNodeNameValidator::FRigVMGraphNodeNameValidator

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 358 · prototype

```
FRigVMGraphNodeNameValidator::FRigVMGraphNodeNameValidator(const URigVMController * InController)
```

[Разбор связанной реализации](symbols-0734.md#sym-733310)

<a id="sym-735868"></a>

## FRigVMGraphNodeNameValidator::IsValid

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 361 · prototype

```
EValidatorResult FRigVMGraphNodeNameValidator::IsValid(const FString & Name,bool bOriginal)
```

[Разбор связанной реализации](symbols-0734.md#sym-733311)

Комментарий исходника

```
Begin FNameValidatorInterface
```

<a id="sym-735869"></a>

## FRigVMGraphNodeNameValidator::IsValid

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphNode.h, строка 362 · prototype

```
EValidatorResult FRigVMGraphNodeNameValidator::IsValid(const FName & Name,bool bOriginal)
```

[Разбор связанной реализации](symbols-0734.md#sym-733312)

<a id="sym-735870"></a>

## FRigVMPinConnectionResponse::FRigVMPinConnectionResponse

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 69 · function

```
FRigVMPinConnectionResponse::FRigVMPinConnectionResponse(const ECanCreateConnectionResponse InResponse,FText InMessage,ECanCreateConnectionResponse_Extended InExtendedResponse=ECanCreateConnectionResponse_Extended::None)
```

AST · строки 69–73

```
70 Инициализирует — : Response(InResponse, MoveTemp(InMessage)) , ExtendedResponse(InExtendedResponse)
72 Пустое тело функции.
```

<a id="sym-735871"></a>

## operator ==

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 75 · function

```
bool operator ==(const FRigVMPinConnectionResponse & A,const FRigVMPinConnectionResponse & B)
```

AST · строки 75–78

```
77 Возвращает (A.Response == B.Response) && (A.ExtendedResponse == B.ExtendedResponse)
```

<a id="sym-735872"></a>

## FRigVMLocalVariableNameValidator::FRigVMLocalVariableNameValidator

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 90 · prototype

```
UE_API FRigVMLocalVariableNameValidator::FRigVMLocalVariableNameValidator(const FRigVMEditorAssetInterfacePtr Blueprint,const URigVMGraph * Graph,FName InExistingName=NAME_None)
```

[Разбор связанной реализации](symbols-0734.md#sym-733313)

<a id="sym-735873"></a>

## FRigVMLocalVariableNameValidator::IsValid

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 93 · prototype

```
UE_API EValidatorResult FRigVMLocalVariableNameValidator::IsValid(const FString & Name,bool bOriginal)
```

[Разбор связанной реализации](symbols-0734.md#sym-733314)

Комментарий исходника

```
Begin FNameValidatorInterface
```

<a id="sym-735874"></a>

## FRigVMLocalVariableNameValidator::IsValid

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 94 · prototype

```
UE_API EValidatorResult FRigVMLocalVariableNameValidator::IsValid(const FName & Name,bool bOriginal)
```

[Разбор связанной реализации](symbols-0734.md#sym-733315)

<a id="sym-735875"></a>

## FRigVMNameValidator::FRigVMNameValidator

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 104 · prototype

```
UE_API FRigVMNameValidator::FRigVMNameValidator(const class UBlueprint * Blueprint,const UStruct * ValidationScope,FName InExistingName=NAME_None)
```

[Разбор связанной реализации](symbols-0734.md#sym-733316)

<a id="sym-735876"></a>

## FRigVMNameValidator::FRigVMNameValidator

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 105 · prototype

```
UE_API FRigVMNameValidator::FRigVMNameValidator(const FRigVMEditorAssetInterfacePtr Blueprint,const UStruct * ValidationScope,FName InExistingName=NAME_None)
```

[Разбор связанной реализации](symbols-0734.md#sym-733317)

<a id="sym-735877"></a>

## FRigVMNameValidator::IsValid

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 108 · prototype

```
UE_API EValidatorResult FRigVMNameValidator::IsValid(const FString & Name,bool bOriginal)
```

[Разбор связанной реализации](symbols-0734.md#sym-733318)

Комментарий исходника

```
Begin FNameValidatorInterface
```

<a id="sym-735878"></a>

## FRigVMNameValidator::IsValid

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 109 · prototype

```
UE_API EValidatorResult FRigVMNameValidator::IsValid(const FName & Name,bool bOriginal)
```

[Разбор связанной реализации](symbols-0734.md#sym-733319)

<a id="sym-735879"></a>

## FRigVMEdGraphSchemaAction_LocalVar::StaticGetTypeId

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 122 · function

```
FName FRigVMEdGraphSchemaAction_LocalVar::StaticGetTypeId()
```

AST · строки 122–126

```
124 Объявляет — static const FLazyName Type("FRigVMEdGraphSchemaAction_LocalVar");
125 Возвращает Type
```

<a id="sym-735880"></a>

## FRigVMEdGraphSchemaAction_LocalVar::GetTypeId

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 127 · function

```
FName FRigVMEdGraphSchemaAction_LocalVar::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает StaticGetTypeId()
```

<a id="sym-735881"></a>

## FRigVMEdGraphSchemaAction_LocalVar::FRigVMEdGraphSchemaAction_LocalVar

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 129 · function

```
FRigVMEdGraphSchemaAction_LocalVar::FRigVMEdGraphSchemaAction_LocalVar()
```

AST · строки 129–131

```
130 Инициализирует — : FEdGraphSchemaAction_BlueprintVariableBase()
131 Пустое тело функции.
```

<a id="sym-735882"></a>

## FRigVMEdGraphSchemaAction_LocalVar::FRigVMEdGraphSchemaAction_LocalVar

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 133 · function

```
FRigVMEdGraphSchemaAction_LocalVar::FRigVMEdGraphSchemaAction_LocalVar(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping,const int32 InSectionID)
```

AST · строки 133–135

```
134 Инициализирует — : FEdGraphSchemaAction_BlueprintVariableBase(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping, InSectionID)
135 Пустое тело функции.
```

<a id="sym-735883"></a>

## FRigVMEdGraphSchemaAction_LocalVar::IsA

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 137 · function

```
bool FRigVMEdGraphSchemaAction_LocalVar::IsA(const FName & InType) const
```

AST · строки 137–140

```
139 Возвращает InType == GetTypeId() || InType == FEdGraphSchemaAction_BlueprintVariableBase::StaticGetTypeId()
```

<a id="sym-735884"></a>

## FRigVMEdGraphSchemaAction_LocalVar::GetPinType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 142 · prototype

```
UE_API FEdGraphPinType FRigVMEdGraphSchemaAction_LocalVar::GetPinType() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733320)

<a id="sym-735885"></a>

## FRigVMEdGraphSchemaAction_LocalVar::ChangeVariableType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 144 · prototype

```
UE_API void FRigVMEdGraphSchemaAction_LocalVar::ChangeVariableType(const FEdGraphPinType & NewPinType)
```

[Разбор связанной реализации](symbols-0734.md#sym-733321)

<a id="sym-735886"></a>

## FRigVMEdGraphSchemaAction_LocalVar::RenameVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 146 · prototype

```
UE_API void FRigVMEdGraphSchemaAction_LocalVar::RenameVariable(const FName & NewName)
```

[Разбор связанной реализации](symbols-0734.md#sym-733322)

<a id="sym-735887"></a>

## FRigVMEdGraphSchemaAction_LocalVar::IsValidName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 148 · prototype

```
UE_API bool FRigVMEdGraphSchemaAction_LocalVar::IsValidName(const FName & NewName,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733323)

<a id="sym-735888"></a>

## FRigVMEdGraphSchemaAction_LocalVar::DeleteVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 150 · prototype

```
UE_API void FRigVMEdGraphSchemaAction_LocalVar::DeleteVariable()
```

[Разбор связанной реализации](symbols-0734.md#sym-733324)

<a id="sym-735889"></a>

## FRigVMEdGraphSchemaAction_LocalVar::IsVariableUsed

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 152 · prototype

```
UE_API bool FRigVMEdGraphSchemaAction_LocalVar::IsVariableUsed()
```

[Разбор связанной реализации](symbols-0734.md#sym-733325)

<a id="sym-735890"></a>

## FRigVMEdGraphSchemaAction_PromoteToVariable::StaticGetTypeId

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 163 · function

```
FName FRigVMEdGraphSchemaAction_PromoteToVariable::StaticGetTypeId()
```

AST · строки 163–167

```
165 Объявляет — static const FLazyName Type("FRigVMEdGraphSchemaAction_PromoteToVariable");
166 Возвращает Type
```

<a id="sym-735891"></a>

## FRigVMEdGraphSchemaAction_PromoteToVariable::GetTypeId

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 168 · function

```
FName FRigVMEdGraphSchemaAction_PromoteToVariable::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–168

```
168 Возвращает StaticGetTypeId()
```

<a id="sym-735892"></a>

## FRigVMEdGraphSchemaAction_PromoteToVariable::FRigVMEdGraphSchemaAction_PromoteToVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 170 · function

```
FRigVMEdGraphSchemaAction_PromoteToVariable::FRigVMEdGraphSchemaAction_PromoteToVariable()
```

AST · строки 170–174

```
171 Инициализирует — : FEdGraphSchemaAction() , EdGraphPin(nullptr) , bLocalVariable(false)
174 Пустое тело функции.
```

<a id="sym-735893"></a>

## FRigVMEdGraphSchemaAction_PromoteToVariable::FRigVMEdGraphSchemaAction_PromoteToVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 176 · prototype

```
UE_API FRigVMEdGraphSchemaAction_PromoteToVariable::FRigVMEdGraphSchemaAction_PromoteToVariable(UEdGraphPin * InEdGraphPin,bool InLocalVariable)
```

[Разбор связанной реализации](symbols-0734.md#sym-733326)

<a id="sym-735894"></a>

## FRigVMEdGraphSchemaAction_PromoteToVariable::IsA

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 178 · function

```
bool FRigVMEdGraphSchemaAction_PromoteToVariable::IsA(const FName & InType) const
```

AST · строки 178–181

```
180 Возвращает InType == GetTypeId()
```

<a id="sym-735895"></a>

## FRigVMEdGraphSchemaAction_PromoteToVariable::PerformAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 183 · prototype

```
UE_API UEdGraphNode * FRigVMEdGraphSchemaAction_PromoteToVariable::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

[Разбор связанной реализации](symbols-0734.md#sym-733327)

<a id="sym-735896"></a>

## FRigVMEdGraphSchemaAction_PromoteToExposedPin::StaticGetTypeId

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 199 · function

```
FName FRigVMEdGraphSchemaAction_PromoteToExposedPin::StaticGetTypeId()
```

AST · строки 199–203

```
201 Объявляет — static const FLazyName Type("FRigVMEdGraphSchemaAction_PromoteToExposedPin");
202 Возвращает Type
```

<a id="sym-735897"></a>

## FRigVMEdGraphSchemaAction_PromoteToExposedPin::GetTypeId

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 204 · function

```
FName FRigVMEdGraphSchemaAction_PromoteToExposedPin::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–204

```
204 Возвращает StaticGetTypeId()
```

<a id="sym-735898"></a>

## FRigVMEdGraphSchemaAction_PromoteToExposedPin::FRigVMEdGraphSchemaAction_PromoteToExposedPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 206 · function

```
FRigVMEdGraphSchemaAction_PromoteToExposedPin::FRigVMEdGraphSchemaAction_PromoteToExposedPin()
```

AST · строки 206–209

```
207 Инициализирует — : FEdGraphSchemaAction() , EdGraphPin(nullptr)
209 Пустое тело функции.
```

<a id="sym-735899"></a>

## FRigVMEdGraphSchemaAction_PromoteToExposedPin::FRigVMEdGraphSchemaAction_PromoteToExposedPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 211 · prototype

```
UE_API FRigVMEdGraphSchemaAction_PromoteToExposedPin::FRigVMEdGraphSchemaAction_PromoteToExposedPin(UEdGraphPin * InEdGraphPin)
```

[Разбор связанной реализации](symbols-0734.md#sym-733328)

<a id="sym-735900"></a>

## FRigVMEdGraphSchemaAction_PromoteToExposedPin::IsA

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 213 · function

```
bool FRigVMEdGraphSchemaAction_PromoteToExposedPin::IsA(const FName & InType) const
```

AST · строки 213–216

```
215 Возвращает InType == GetTypeId()
```

<a id="sym-735901"></a>

## FRigVMEdGraphSchemaAction_PromoteToExposedPin::PerformAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 218 · prototype

```
UE_API UEdGraphNode * FRigVMEdGraphSchemaAction_PromoteToExposedPin::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

[Разбор связанной реализации](symbols-0734.md#sym-733329)

<a id="sym-735902"></a>

## FRigVMEdGraphSchemaAction_Event::StaticGetTypeId

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 233 · function

```
FName FRigVMEdGraphSchemaAction_Event::StaticGetTypeId()
```

AST · строки 233–237

```
235 Объявляет — static const FLazyName Type("FRigVMEdGraphSchemaAction_Event");
236 Возвращает Type
```

<a id="sym-735903"></a>

## FRigVMEdGraphSchemaAction_Event::GetTypeId

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 238 · function

```
FName FRigVMEdGraphSchemaAction_Event::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–238

```
238 Возвращает StaticGetTypeId()
```

<a id="sym-735904"></a>

## FRigVMEdGraphSchemaAction_Event::FRigVMEdGraphSchemaAction_Event

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 240 · function

```
FRigVMEdGraphSchemaAction_Event::FRigVMEdGraphSchemaAction_Event()
```

AST · строки 240–242

```
241 Инициализирует — : FEdGraphSchemaAction()
242 Пустое тело функции.
```

<a id="sym-735905"></a>

## FRigVMEdGraphSchemaAction_Event::FRigVMEdGraphSchemaAction_Event

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 244 · prototype

```
UE_API FRigVMEdGraphSchemaAction_Event::FRigVMEdGraphSchemaAction_Event(const FName & InEventName,const FString & InNodePath,const FText & InNodeCategory)
```

[Разбор связанной реализации](symbols-0734.md#sym-733330)

<a id="sym-735906"></a>

## FRigVMEdGraphSchemaAction_Event::IsA

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 246 · function

```
bool FRigVMEdGraphSchemaAction_Event::IsA(const FName & InType) const
```

AST · строки 246–249

```
248 Возвращает InType == GetTypeId() || Super::IsA(InType)
```

<a id="sym-735907"></a>

## FRigVMEdGraphSchemaAction_Event::IsParentable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 250 · function

```
bool FRigVMEdGraphSchemaAction_Event::IsParentable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 250–250

```
250 Возвращает true
```

<a id="sym-735908"></a>

## FRigVMEdGraphSchemaAction_Event::OnDoubleClick

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 251 · prototype

```
UE_API FReply FRigVMEdGraphSchemaAction_Event::OnDoubleClick(UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-0734.md#sym-733331)

<a id="sym-735909"></a>

## FRigVMEdGraphSchemaAction_Event::CanBeRenamed

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 252 · function

```
bool FRigVMEdGraphSchemaAction_Event::CanBeRenamed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 252–252

```
252 Возвращает false
```

<a id="sym-735910"></a>

## FRigVMEdGraphSchemaAction_Event::GetPaletteIcon

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 253 · prototype

```
UE_API FSlateBrush const * FRigVMEdGraphSchemaAction_Event::GetPaletteIcon() const
```

[Разбор связанной реализации](symbols-0734.md#sym-733332)

<a id="sym-735911"></a>

## FRigVMFunctionDragDropAction::DRAG_DROP_OPERATOR_TYPE

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 265 · prototype

```
FRigVMFunctionDragDropAction::DRAG_DROP_OPERATOR_TYPE(FRigVMFunctionDragDropAction,FGraphSchemaActionDragDropAction)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-735912"></a>

## FRigVMFunctionDragDropAction::DroppedOnPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 269 · prototype

```
UE_API FReply FRigVMFunctionDragDropAction::DroppedOnPin(const FVector2f & ScreenPosition,const FVector2f & GraphPosition)
```

[Разбор связанной реализации](symbols-0734.md#sym-733336)

<a id="sym-735913"></a>

## FRigVMFunctionDragDropAction::DroppedOnAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 270 · prototype

```
UE_API FReply FRigVMFunctionDragDropAction::DroppedOnAction(TSharedRef<FEdGraphSchemaAction> Action)
```

[Разбор связанной реализации](symbols-0734.md#sym-733337)

<a id="sym-735914"></a>

## FRigVMFunctionDragDropAction::DroppedOnCategory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 271 · prototype

```
UE_API FReply FRigVMFunctionDragDropAction::DroppedOnCategory(FText Category)
```

[Разбор связанной реализации](symbols-0734.md#sym-733338)

<a id="sym-735915"></a>

## FRigVMFunctionDragDropAction::HoverTargetChanged

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 272 · prototype

```
UE_API void FRigVMFunctionDragDropAction::HoverTargetChanged()
```

[Разбор связанной реализации](symbols-0734.md#sym-733339)

<a id="sym-735916"></a>

## FRigVMFunctionDragDropAction::SetAltDrag

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 276 · function

```
void FRigVMFunctionDragDropAction::SetAltDrag(bool InIsAltDrag)
```

Выполняет присваивание bAltDrag из InIsAltDrag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 276–276

```
276 Записывает в bAltDrag значение InIsAltDrag
```

<a id="sym-735917"></a>

## FRigVMFunctionDragDropAction::SetCtrlDrag

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 279 · function

```
void FRigVMFunctionDragDropAction::SetCtrlDrag(bool InIsCtrlDrag)
```

Выполняет присваивание bControlDrag из InIsCtrlDrag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 279–279

```
279 Записывает в bControlDrag значение InIsCtrlDrag
```

<a id="sym-735918"></a>

## FRigVMFunctionDragDropAction::FRigVMFunctionDragDropAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 284 · prototype

```
UE_API FRigVMFunctionDragDropAction::FRigVMFunctionDragDropAction()
```

[Разбор связанной реализации](symbols-0734.md#sym-733340)

Комментарий исходника

```
Constructor
```

<a id="sym-735919"></a>

## FRigVMFunctionDragDropAction::New

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 286 · prototype

```
UE_API TSharedRef<FRigVMFunctionDragDropAction> FRigVMFunctionDragDropAction::New(TSharedPtr<FEdGraphSchemaAction> InAction,FRigVMEditorAssetInterfacePtr InRigBlueprint,URigVMEdGraph * InRigGraph)
```

[Разбор связанной реализации](symbols-0734.md#sym-733341)

<a id="sym-735920"></a>

## URigVMEdGraphSchema::URigVMEdGraphSchema

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 308 · prototype

```
UE_API URigVMEdGraphSchema::URigVMEdGraphSchema()
```

[Разбор связанной реализации](symbols-0734.md#sym-733342)

<a id="sym-735921"></a>

## URigVMEdGraphSchema::GetRootGraphName

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 310 · function

```
const FLazyName & URigVMEdGraphSchema::GetRootGraphName() const
```

Границы Ctags · строки 310–310

```
310 Возвращает GraphName_RigVM
```

<a id="sym-735922"></a>

## URigVMEdGraphSchema::GetGraphContextActions

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 313 · prototype

```
UE_API void URigVMEdGraphSchema::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733343)

Комментарий исходника

```
UEdGraphSchema interface
```

<a id="sym-735923"></a>

## URigVMEdGraphSchema::GetContextMenuActions

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 314 · prototype

```
UE_API void URigVMEdGraphSchema::GetContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733344)

<a id="sym-735924"></a>

## URigVMEdGraphSchema::TryCreateConnection

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 315 · prototype

```
UE_API bool URigVMEdGraphSchema::TryCreateConnection(UEdGraphPin * PinA,UEdGraphPin * PinB) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733345)

<a id="sym-735925"></a>

## URigVMEdGraphSchema::CanCreateConnection

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 316 · prototype

```
UE_API const FPinConnectionResponse URigVMEdGraphSchema::CanCreateConnection(const UEdGraphPin * A,const UEdGraphPin * B) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733348)

<a id="sym-735926"></a>

## URigVMEdGraphSchema::GetPinTypeColor

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 317 · prototype

```
UE_API FLinearColor URigVMEdGraphSchema::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733349)

<a id="sym-735927"></a>

## URigVMEdGraphSchema::SupportsPinType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 318 · prototype

```
UE_API bool URigVMEdGraphSchema::SupportsPinType(TWeakPtr<const FEdGraphSchemaAction> SchemaAction,const FEdGraphPinType & PinType) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733367)

<a id="sym-735928"></a>

## URigVMEdGraphSchema::SupportsPinTypeContainer

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 319 · prototype

```
UE_API bool URigVMEdGraphSchema::SupportsPinTypeContainer(TWeakPtr<const FEdGraphSchemaAction> SchemaAction,const FEdGraphPinType & PinType,const EPinContainerType & ContainerType) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733368)

<a id="sym-735929"></a>

## URigVMEdGraphSchema::BreakPinLinks

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 320 · prototype

```
UE_API void URigVMEdGraphSchema::BreakPinLinks(UEdGraphPin & TargetPin,bool bSendsNodeNotifcation) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733369)

<a id="sym-735930"></a>

## URigVMEdGraphSchema::BreakSinglePinLink

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 321 · prototype

```
UE_API void URigVMEdGraphSchema::BreakSinglePinLink(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733370)

<a id="sym-735931"></a>

## URigVMEdGraphSchema::CanGraphBeDropped

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 322 · prototype

```
UE_API bool URigVMEdGraphSchema::CanGraphBeDropped(TSharedPtr<FEdGraphSchemaAction> InAction) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733371)

<a id="sym-735932"></a>

## URigVMEdGraphSchema::GetFindReferenceSearchTerm

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 323 · prototype

```
UE_API FString URigVMEdGraphSchema::GetFindReferenceSearchTerm(const FEdGraphSchemaAction * InGraphAction) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733372)

<a id="sym-735933"></a>

## URigVMEdGraphSchema::BeginGraphDragAction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 324 · prototype

```
UE_API FReply URigVMEdGraphSchema::BeginGraphDragAction(TSharedPtr<FEdGraphSchemaAction> InAction,const FPointerEvent & MouseEvent=FPointerEvent ()) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733373)

<a id="sym-735934"></a>

## URigVMEdGraphSchema::CreateConnectionDrawingPolicy

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 325 · prototype

```
UE_API class FConnectionDrawingPolicy * URigVMEdGraphSchema::CreateConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,class FSlateWindowElementList & InDrawElements,class UEdGraph * InGraphObj) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733374)

<a id="sym-735935"></a>

## URigVMEdGraphSchema::ShouldHidePinDefaultValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 326 · prototype

```
UE_API bool URigVMEdGraphSchema::ShouldHidePinDefaultValue(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733375)

<a id="sym-735936"></a>

## URigVMEdGraphSchema::TrySetDefaultValue

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 327 · prototype

```
UE_API void URigVMEdGraphSchema::TrySetDefaultValue(UEdGraphPin & InPin,const FString & InNewDefaultValue,bool bMarkAsModified=true) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733396)

<a id="sym-735937"></a>

## URigVMEdGraphSchema::TrySetDefaultObject

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 328 · prototype

```
UE_API void URigVMEdGraphSchema::TrySetDefaultObject(UEdGraphPin & InPin,UObject * InNewDefaultObject,bool bMarkAsModified) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733397)

<a id="sym-735938"></a>

## URigVMEdGraphSchema::TrySetDefaultText

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 329 · prototype

```
UE_API void URigVMEdGraphSchema::TrySetDefaultText(UEdGraphPin & InPin,const FText & InNewDefaultText,bool bMarkAsModified) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733398)

<a id="sym-735939"></a>

## URigVMEdGraphSchema::ShouldAlwaysPurgeOnModification

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 330 · function

```
bool URigVMEdGraphSchema::ShouldAlwaysPurgeOnModification() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 330–330

```
330 Возвращает false
```

<a id="sym-735940"></a>

## URigVMEdGraphSchema::ArePinsCompatible

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 331 · prototype

```
UE_API bool URigVMEdGraphSchema::ArePinsCompatible(const UEdGraphPin * PinA,const UEdGraphPin * PinB,const UClass * CallingContext,bool bIgnoreArray) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733399)

<a id="sym-735941"></a>

## URigVMEdGraphSchema::DoesSupportPinWatching

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 332 · function

```
bool URigVMEdGraphSchema::DoesSupportPinWatching() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 332–332

```
332 Возвращает true
```

<a id="sym-735942"></a>

## URigVMEdGraphSchema::IsPinBeingWatched

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 333 · prototype

```
UE_API bool URigVMEdGraphSchema::IsPinBeingWatched(UEdGraphPin const * Pin) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733376)

<a id="sym-735943"></a>

## URigVMEdGraphSchema::ClearPinWatch

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 334 · prototype

```
UE_API void URigVMEdGraphSchema::ClearPinWatch(UEdGraphPin const * Pin) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733377)

<a id="sym-735944"></a>

## URigVMEdGraphSchema::OnPinConnectionDoubleCicked

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 335 · prototype

```
UE_API void URigVMEdGraphSchema::OnPinConnectionDoubleCicked(UEdGraphPin * PinA,UEdGraphPin * PinB,const FVector2f & GraphPosition) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733378)

<a id="sym-735945"></a>

## URigVMEdGraphSchema::MarkBlueprintDirtyFromNewNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 336 · prototype

```
UE_API bool URigVMEdGraphSchema::MarkBlueprintDirtyFromNewNode(UBlueprint * InBlueprint,UEdGraphNode * InEdGraphNode) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733379)

<a id="sym-735946"></a>

## URigVMEdGraphSchema::SafeDeleteNodeFromGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 337 · prototype

```
UE_API bool URigVMEdGraphSchema::SafeDeleteNodeFromGraph(UEdGraph * Graph,UEdGraphNode * Node) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733405)

<a id="sym-735947"></a>

## URigVMEdGraphSchema::CanVariableBeDropped

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 338 · prototype

```
UE_API bool URigVMEdGraphSchema::CanVariableBeDropped(UEdGraph * InGraph,FProperty * InVariableToDrop) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733406)

<a id="sym-735948"></a>

## URigVMEdGraphSchema::RequestFunctionDropOnPanel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 339 · prototype

```
UE_API bool URigVMEdGraphSchema::RequestFunctionDropOnPanel(UEdGraph * InGraph,const FRigVMGraphFunctionIdentifier & InFunction,const FVector2D & InDropPosition,const FVector2D & InScreenPosition) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733407)

<a id="sym-735949"></a>

## URigVMEdGraphSchema::RequestVariableDropOnPanel

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 340 · prototype

```
UE_API bool URigVMEdGraphSchema::RequestVariableDropOnPanel(UEdGraph * InGraph,FProperty * InVariableToDrop,const FVector2f & InDropPosition,const FVector2f & InScreenPosition) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733408)

<a id="sym-735950"></a>

## URigVMEdGraphSchema::RequestVariableDropOnPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 341 · prototype

```
UE_API bool URigVMEdGraphSchema::RequestVariableDropOnPin(UEdGraph * InGraph,FProperty * InVariableToDrop,UEdGraphPin * InPin,const FVector2f & InDropPosition,const FVector2f & InScreenPosition) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733409)

<a id="sym-735951"></a>

## URigVMEdGraphSchema::RequestVariableDropOnPin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 343 · prototype

```
UE_API bool URigVMEdGraphSchema::RequestVariableDropOnPin(UEdGraph * InGraph,const FRigVMExternalVariable & InVariableToDrop,UEdGraphPin * InPin,const FVector2D & InDropPosition,const FVector2D & InScreenPosition) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733410)

<a id="sym-735952"></a>

## URigVMEdGraphSchema::IsStructEditable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 344 · prototype

```
UE_API bool URigVMEdGraphSchema::IsStructEditable(UStruct * InStruct) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733380)

<a id="sym-735953"></a>

## URigVMEdGraphSchema::SetNodePosition

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 345 · prototype

```
UE_API void URigVMEdGraphSchema::SetNodePosition(UEdGraphNode * Node,const FVector2f & Position) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733381)

<a id="sym-735954"></a>

## URigVMEdGraphSchema::SetNodePosition

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 347 · prototype

```
UE_API void URigVMEdGraphSchema::SetNodePosition(UEdGraphNode * Node,const FVector2D & Position,bool bSetupUndo) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733382)

<a id="sym-735955"></a>

## URigVMEdGraphSchema::GetGraphDisplayInformation

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 348 · prototype

```
UE_API void URigVMEdGraphSchema::GetGraphDisplayInformation(const UEdGraph & Graph,FGraphDisplayInfo & DisplayInfo) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733383)

<a id="sym-735956"></a>

## URigVMEdGraphSchema::GetLocalVariables

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 349 · prototype

```
UE_API bool URigVMEdGraphSchema::GetLocalVariables(const UEdGraph * InGraph,TArray<FBPVariableDescription> & OutLocalVariables) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733385)

<a id="sym-735957"></a>

## URigVMEdGraphSchema::MakeActionFromVariableDescription

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 350 · prototype

```
UE_API TSharedPtr<FEdGraphSchemaAction> URigVMEdGraphSchema::MakeActionFromVariableDescription(const UEdGraph * InEdGraph,const FBPVariableDescription & Variable) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733386)

<a id="sym-735958"></a>

## URigVMEdGraphSchema::GetGraphCategory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 351 · prototype

```
UE_API FText URigVMEdGraphSchema::GetGraphCategory(const UEdGraph * InGraph) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733387)

<a id="sym-735959"></a>

## URigVMEdGraphSchema::GetGraphType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 352 · prototype

```
UE_API EGraphType URigVMEdGraphSchema::GetGraphType(const UEdGraph * TestEdGraph) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733388)

<a id="sym-735960"></a>

## URigVMEdGraphSchema::TrySetGraphCategory

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 353 · prototype

```
UE_API FReply URigVMEdGraphSchema::TrySetGraphCategory(const UEdGraph * InGraph,const FText & InCategory) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733389)

<a id="sym-735961"></a>

## URigVMEdGraphSchema::TryDeleteGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 354 · prototype

```
UE_API bool URigVMEdGraphSchema::TryDeleteGraph(UEdGraph * GraphToDelete) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733390)

<a id="sym-735962"></a>

## URigVMEdGraphSchema::TryRenameGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 355 · prototype

```
UE_API bool URigVMEdGraphSchema::TryRenameGraph(UEdGraph * GraphToRename,const FName & InNewName) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733391)

<a id="sym-735963"></a>

## URigVMEdGraphSchema::TryToGetChildEvents

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 356 · prototype

```
UE_API bool URigVMEdGraphSchema::TryToGetChildEvents(const UEdGraph * Graph,const int32 SectionId,TArray<TSharedPtr<FEdGraphSchemaAction>> & Actions,const FText & ParentCategory) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733392)

<a id="sym-735964"></a>

## URigVMEdGraphSchema::CanDuplicateGraph

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 357 · function

```
bool URigVMEdGraphSchema::CanDuplicateGraph(UEdGraph * InSourceGraph) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 357–357

```
357 Возвращает false
```

<a id="sym-735965"></a>

## URigVMEdGraphSchema::AllowsFunctionVariants

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 358 · function

```
bool URigVMEdGraphSchema::AllowsFunctionVariants() const
```

Возвращает результат CVarRigVMEnableVariants.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–358

```
358 Возвращает CVarRigVMEnableVariants.GetValueOnAnyThread()
```

<a id="sym-735966"></a>

## URigVMEdGraphSchema::DropPinOnNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 359 · prototype

```
UE_API UEdGraphPin * URigVMEdGraphSchema::DropPinOnNode(UEdGraphNode * InTargetNode,const FName & InSourcePinName,const FEdGraphPinType & InSourcePinType,EEdGraphPinDirection InSourcePinDirection) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733393)

<a id="sym-735967"></a>

## URigVMEdGraphSchema::SupportsDropPinOnNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 360 · prototype

```
UE_API bool URigVMEdGraphSchema::SupportsDropPinOnNode(UEdGraphNode * InTargetNode,const FEdGraphPinType & InSourcePinType,EEdGraphPinDirection InSourcePinDirection,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733394)

<a id="sym-735968"></a>

## URigVMEdGraphSchema::SetPinBeingDroppedOnNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 361 · function

```
void URigVMEdGraphSchema::SetPinBeingDroppedOnNode(UEdGraphPin * InSourcePin) const
```

Выполняет присваивание PinBeingDropped из InSourcePin. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 361–361

```
361 Записывает в PinBeingDropped значение InSourcePin
```

<a id="sym-735969"></a>

## URigVMEdGraphSchema::InsertAdditionalActions

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 362 · prototype

```
UE_API void URigVMEdGraphSchema::InsertAdditionalActions(TArray<UBlueprint * > InBlueprints,TArray<UEdGraph * > InGraphs,TArray<UEdGraphPin * > InPins,FGraphActionListBuilderBase & OutAllActions) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733350)

<a id="sym-735970"></a>

## URigVMEdGraphSchema::InsertAdditionalActions

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 363 · prototype

```
UE_API void URigVMEdGraphSchema::InsertAdditionalActions(TArray<FRigVMEditorAssetInterfacePtr> InAssets,TArray<UEdGraph * > InGraphs,TArray<UEdGraphPin * > InPins,FGraphActionListBuilderBase & OutAllActions) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733352)

<a id="sym-735971"></a>

## URigVMEdGraphSchema::GetNameValidator

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 364 · prototype

```
UE_API TSharedPtr<INameValidatorInterface> URigVMEdGraphSchema::GetNameValidator(const UBlueprint * BlueprintObj,const FName & OriginalName,const UStruct * ValidationScope,const FName & ActionTypeId) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733353)

<a id="sym-735972"></a>

## URigVMEdGraphSchema::GetNameValidator

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 365 · prototype

```
UE_API TSharedPtr<INameValidatorInterface> URigVMEdGraphSchema::GetNameValidator(const FRigVMEditorAssetInterfacePtr Asset,const FName & OriginalName,const UStruct * ValidationScope) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733354)

<a id="sym-735973"></a>

## URigVMEdGraphSchema::CanPromotePinToVariable

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 366 · prototype

```
UE_API bool URigVMEdGraphSchema::CanPromotePinToVariable(const UEdGraphPin & Pin,bool bCond) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733355)

<a id="sym-735974"></a>

## URigVMEdGraphSchema::SupportsPreviewFromHereOnNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 367 · prototype

```
UE_API bool URigVMEdGraphSchema::SupportsPreviewFromHereOnNode(const UEdGraphNode * InNode) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733356)

<a id="sym-735975"></a>

## URigVMEdGraphSchema::AllowsFuzzyActionFiltering

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 368 · prototype

```
UE_API bool URigVMEdGraphSchema::AllowsFuzzyActionFiltering(const FEdGraphSchemaAction & InCurrentAction) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733357)

<a id="sym-735976"></a>

## URigVMEdGraphSchema::GetActionFilteredWeight

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 369 · prototype

```
UE_API float URigVMEdGraphSchema::GetActionFilteredWeight(const FEdGraphSchemaAction & InCurrentAction,const TArray<FString> & InFilterTerms,const TArray<FString> & InSanitizedFilterTerms,const TArray<UEdGraphPin * > & DraggedFromPins) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733358)

<a id="sym-735977"></a>

## URigVMEdGraphSchema::SupportsPinType

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 372 · prototype

```
UE_API bool URigVMEdGraphSchema::SupportsPinType(const UScriptStruct * ScriptStruct) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733366)

Комментарий исходника

```
Returns true if the schema supports the script type
```

<a id="sym-735978"></a>

## URigVMEdGraphSchema::CreateGraphNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 375 · prototype

```
UE_API URigVMEdGraphNode * URigVMEdGraphSchema::CreateGraphNode(URigVMEdGraph * InGraph,const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733395)

Комментарий исходника

```
Create a graph node for a rig
```

<a id="sym-735979"></a>

## URigVMEdGraphSchema::RenameNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 378 · prototype

```
UE_API void URigVMEdGraphSchema::RenameNode(URigVMEdGraphNode * Node,const FName & InNewNodeName) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733402)

Комментарий исходника

```
Helper function to rename a node
```

<a id="sym-735980"></a>

## URigVMEdGraphSchema::ResetPinDefaultsRecursive

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 381 · prototype

```
UE_API void URigVMEdGraphSchema::ResetPinDefaultsRecursive(UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733403)

Комментарий исходника

```
Helper function to recursively reset the pin defaults
```

<a id="sym-735981"></a>

## URigVMEdGraphSchema::GetVariablePinTypes

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 384 · prototype

```
UE_API void URigVMEdGraphSchema::GetVariablePinTypes(TArray<FEdGraphPinType> & PinTypes) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733404)

Комментарий исходника

```
Returns all of the applicable pin types for variables within a rigvm host
```

<a id="sym-735982"></a>

## URigVMEdGraphSchema::StartGraphNodeInteraction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 386 · prototype

```
UE_API void URigVMEdGraphSchema::StartGraphNodeInteraction(UEdGraphNode * InNode) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733411)

<a id="sym-735983"></a>

## URigVMEdGraphSchema::EndGraphNodeInteraction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 387 · prototype

```
UE_API void URigVMEdGraphSchema::EndGraphNodeInteraction(UEdGraphNode * InNode) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733412)

<a id="sym-735984"></a>

## URigVMEdGraphSchema::GetNodesToMoveForNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 388 · prototype

```
UE_API TArray<UEdGraphNode * > URigVMEdGraphSchema::GetNodesToMoveForNode(UEdGraphNode * InNode)
```

[Разбор связанной реализации](symbols-0734.md#sym-733413)

<a id="sym-735985"></a>

## URigVMEdGraphSchema::GetNodePositionAtStartOfInteraction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 389 · prototype

```
UE_API FVector2D URigVMEdGraphSchema::GetNodePositionAtStartOfInteraction(const UEdGraphNode * InNode) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733414)

<a id="sym-735986"></a>

## URigVMEdGraphSchema::AutowireNewNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 391 · prototype

```
UE_API bool URigVMEdGraphSchema::AutowireNewNode(URigVMEdGraphNode * NewNode,UEdGraphPin * FromPin) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733415)

<a id="sym-735987"></a>

## URigVMEdGraphSchema::HandleModifiedEvent

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 393 · prototype

```
UE_API void URigVMEdGraphSchema::HandleModifiedEvent(ERigVMGraphNotifType InNotifType,URigVMGraph * InGraph,UObject * InSubject)
```

[Разбор связанной реализации](symbols-0734.md#sym-733416)

<a id="sym-735988"></a>

## URigVMEdGraphSchema::GetGraphNodeClass

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 396 · prototype

```
UE_API TSubclassOf<URigVMEdGraphNode> URigVMEdGraphSchema::GetGraphNodeClass(const URigVMEdGraph * InGraph) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733417)

Комментарий исходника

```
Allow derived classes to spawn derived node classes
```

<a id="sym-735989"></a>

## URigVMEdGraphSchema::IsRigVMDefaultEvent

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 398 · prototype

```
UE_API bool URigVMEdGraphSchema::IsRigVMDefaultEvent(const FName & InEventName) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733418)

<a id="sym-735990"></a>

## URigVMEdGraphSchema::ShouldHidePinOnNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/EdGraph/RigVMEdGraphSchema.h, строка 401 · prototype

```
UE_API bool URigVMEdGraphSchema::ShouldHidePinOnNode(const URigVMPin * InModelPin) const
```

[Разбор связанной реализации](symbols-0734.md#sym-733419)

Комментарий исходника

```
Allows to hide an input variable pin from node node
```

<a id="sym-735991"></a>

## FRigVMBlueprintCompiler::CanCompile

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintCompiler.h, строка 17 · function

```
bool FRigVMBlueprintCompiler::CanCompile(const UBlueprint * Blueprint)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 17–17

```
17 Возвращает false
```

<a id="sym-735992"></a>

## FRigVMBlueprintCompiler::Compile

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintCompiler.h, строка 18 · prototype

```
UE_API void FRigVMBlueprintCompiler::Compile(UBlueprint * Blueprint,const FKismetCompilerOptions & CompileOptions,FCompilerResultsLog & Results)
```

[Разбор связанной реализации](symbols-0734.md#sym-733421)

<a id="sym-735993"></a>

## FRigVMBlueprintCompilerContext::FRigVMBlueprintCompilerContext

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintCompiler.h, строка 24 · function

```
FRigVMBlueprintCompilerContext::FRigVMBlueprintCompilerContext(UBlueprint * SourceSketch,FCompilerResultsLog & InMessageLog,const FKismetCompilerOptions & InCompilerOptions)
```

AST · строки 24–28

```
25 Инициализирует — : FKismetCompilerContext(SourceSketch, InMessageLog, InCompilerOptions) , NewRigVMBlueprintGeneratedClass(nullptr)
27 Пустое тело функции.
```

<a id="sym-735994"></a>

## FRigVMBlueprintCompilerContext::ValidateLink

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintCompiler.h, строка 31 · function

```
void FRigVMBlueprintCompilerContext::ValidateLink(const UEdGraphPin * PinA,const UEdGraphPin * PinB) const
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-735995"></a>

## FRigVMBlueprintCompilerContext::ValidatePin

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintCompiler.h, строка 32 · function

```
void FRigVMBlueprintCompilerContext::ValidatePin(const UEdGraphPin * Pin) const
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-735996"></a>

## FRigVMBlueprintCompilerContext::ValidateNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintCompiler.h, строка 33 · function

```
void FRigVMBlueprintCompilerContext::ValidateNode(const UEdGraphNode * Node) const
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-735997"></a>

## FRigVMBlueprintCompilerContext::CanIgnoreNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintCompiler.h, строка 34 · function

```
bool FRigVMBlueprintCompilerContext::CanIgnoreNode(const UEdGraphNode * Node) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–34

```
34 Возвращает true
```

<a id="sym-735998"></a>

## FRigVMBlueprintCompilerContext::ShouldForceKeepNode

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintCompiler.h, строка 35 · function

```
bool FRigVMBlueprintCompilerContext::ShouldForceKeepNode(const UEdGraphNode * Node) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–35

```
35 Возвращает false
```

<a id="sym-735999"></a>

## FRigVMBlueprintCompilerContext::PrecompileFunction

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintCompiler.h, строка 36 · function

```
void FRigVMBlueprintCompilerContext::PrecompileFunction(FKismetFunctionContext & Context,EInternalCompilerFlags InternalFlags)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-736000"></a>

## FRigVMBlueprintCompilerContext::OnPostCDOCompiled

Plugins/Runtime/RigVM/Source/RigVMDeveloper/Public/RigVMBlueprintCompiler.h, строка 37 · prototype

```
UE_API void FRigVMBlueprintCompilerContext::OnPostCDOCompiled(const UObject::FPostCDOCompiledContext & Context)
```

[Разбор связанной реализации](symbols-0734.md#sym-733423)

