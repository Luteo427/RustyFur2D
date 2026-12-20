# Записи 346001–347000

[По модулям](README.md) · [Предыдущий том](symbols-0346.md) · [Следующий том](symbols-0348.md)

<a id="sym-346001"></a>

## UAnimGraphNode_AnimNextGraph::GetNodeTitle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.cpp, строка 22 · function

```
FText UAnimGraphNode_AnimNextGraph::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_UAFModule_Title", "UAF Animation Graph". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает LOCTEXT("AnimGraphNode_UAFModule_Title", "UAF Animation Graph")
```

<a id="sym-346002"></a>

## UAnimGraphNode_AnimNextGraph::GetTooltipText

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.cpp, строка 27 · function

```
FText UAnimGraphNode_AnimNextGraph::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_UAFAnimationGraph_Tooltip", "Evaluates a UAF Animation Graph". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает LOCTEXT("AnimGraphNode_UAFAnimationGraph_Tooltip", "Evaluates a UAF Animation Graph")
```

<a id="sym-346003"></a>

## UAnimGraphNode_AnimNextGraph::GetMenuCategory

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.cpp, строка 32 · function

```
FText UAnimGraphNode_AnimNextGraph::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "Category", "Animation Framework". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает LOCTEXT("Category", "Animation Framework")
```

<a id="sym-346004"></a>

## UAnimGraphNode_AnimNextGraph::PreloadRequiredAssets

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.cpp, строка 37 · function

```
void UAnimGraphNode_AnimNextGraph::PreloadRequiredAssets()
```

AST · строки 37–46

```
39 Вызывает Super::PreloadRequiredAssets()
41 Если (Node.AnimationGraph)
43   Вызывает PreloadObject(Node.AnimationGraph)
44   Вызывает PreloadObject(Node.AnimationGraph->EditorData)
```

<a id="sym-346005"></a>

## UAnimGraphNode_AnimNextGraph::GetRequiredExtensions

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.cpp, строка 48 · function

```
void UAnimGraphNode_AnimNextGraph::GetRequiredExtensions(TArray<TSubclassOf<UAnimBlueprintExtension>> & OutExtensions) const
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-346006"></a>

## UAnimGraphNode_AnimNextGraph::CreateCustomPins

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.cpp, строка 52 · function

```
void UAnimGraphNode_AnimNextGraph::CreateCustomPins(TArray<UEdGraphPin * > * OldPins)
```

AST с фрагментами · строки 52–66

```
54 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
61 Если (!GetTargetSkeletonClass())
64   Завершает вызов без значения
```

<a id="sym-346007"></a>

## UAnimGraphNode_AnimNextGraph::ValidateAnimNodeDuringCompilation

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.cpp, строка 68 · function

```
void UAnimGraphNode_AnimNextGraph::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

AST · строки 68–75

```
70 Если (UClass* TargetClass = GetTargetClass())
74 Вызывает Super::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
```

<a id="sym-346008"></a>

## UAnimGraphNode_AnimNextGraph::RebuildExposedProperties

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.cpp, строка 77 · function

```
void UAnimGraphNode_AnimNextGraph::RebuildExposedProperties()
```

Текст тела в диапазоне Ctags · строки 77–81

```
79 Строка реализации — DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
```

<a id="sym-346009"></a>

## UAnimGraphNode_AnimNextGraph::IsInputProperty

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.cpp, строка 83 · function

```
bool UAnimGraphNode_AnimNextGraph::IsInputProperty(const FName & PropertyName) const
```

AST с фрагментами · строки 83–89

```
85 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
88 Возвращает InputVariables.Contains(PropertyName) || !OutputVariables.Contains(PropertyName)
```

<a id="sym-346010"></a>

## UAnimGraphNode_AnimNextGraph::IsPropertyExposeEnabled

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.cpp, строка 91 · function

```
bool UAnimGraphNode_AnimNextGraph::IsPropertyExposeEnabled(FName PropertyName) const
```

AST с фрагментами · строки 91–102

```
93 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
96 Если (CustomPinProperties.ContainsByPredicate([PropertyName](const FOptionalPinFromProperty& InOptionalPin){ return InOptionalPin.PropertyName == PropertyName; }))
98   Возвращает IsInputProperty(PropertyName)
101 Возвращает false
```

<a id="sym-346011"></a>

## UAnimGraphNode_AnimNextGraph::IsPropertyExposeEnabled::__anon23af7cb00102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.cpp, строка 96 · function

```
UAnimGraphNode_AnimNextGraph::IsPropertyExposeEnabled::__anon23af7cb00102(const FOptionalPinFromProperty& InOptionalPin)
```

Лямбда AST · строки 96–96

```
96 Захват лямбды — [PropertyName]
96 Возвращает InOptionalPin.PropertyName == PropertyName
```

<a id="sym-346012"></a>

## UAnimGraphNode_AnimNextGraph::IsPropertyExposed

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.cpp, строка 104 · function

```
ECheckBoxState UAnimGraphNode_AnimNextGraph::IsPropertyExposed(FName PropertyName) const
```

AST · строки 104–112

```
106 Если (CustomPinProperties.ContainsByPredicate([PropertyName](const FOptionalPinFromProperty& InOptionalPin){ return InOptionalPin.bShowPin && InOptionalPin.PropertyName == PropertyName; }))
108   Возвращает ECheckBoxState::Checked
111 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-346013"></a>

## UAnimGraphNode_AnimNextGraph::IsPropertyExposed::__anon23af7cb00202

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.cpp, строка 106 · function

```
UAnimGraphNode_AnimNextGraph::IsPropertyExposed::__anon23af7cb00202(const FOptionalPinFromProperty& InOptionalPin)
```

Лямбда AST · строки 106–106

```
106 Захват лямбды — [PropertyName]
106 Возвращает InOptionalPin.bShowPin && InOptionalPin.PropertyName == PropertyName
```

<a id="sym-346014"></a>

## UAnimGraphNode_AnimNextGraph::OnPropertyExposeCheckboxChanged

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.cpp, строка 114 · function

```
void UAnimGraphNode_AnimNextGraph::OnPropertyExposeCheckboxChanged(ECheckBoxState NewState,FName PropertyName)
```

Текст тела в диапазоне Ctags · строки 114–117

```
116 Строка реализации — DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
```

<a id="sym-346015"></a>

## UAnimGraphNode_AnimNextGraph::CustomizeDetails

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.cpp, строка 119 · function

```
void UAnimGraphNode_AnimNextGraph::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST с фрагментами · строки 119–142

```
121 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
123 Вызывает Super::CustomizeDetails(DetailBuilder)
126 Если (DetailBuilder.GetSelectedObjects().Num() > 1)
128   Завершает вызов без значения
132 Вызывает RebuildExposedProperties()
137 Объявляет — TSharedRef<IPropertyHandle> ClassHandle = DetailBuilder.GetProperty(TEXT("Node.AnimNextGraph"), GetClass());
138 Если (ClassHandle->IsValidHandle())
140   Вызывает ClassHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateUObject(this, &UAnimGraphNode_AnimNextGraph::OnInstanceClassChanged, &DetailBuilder))
```

<a id="sym-346016"></a>

## UAnimGraphNode_AnimNextGraph::GetVariables

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.cpp, строка 144 · function

```
void UAnimGraphNode_AnimNextGraph::GetVariables(bool bInput,TMap<FName,FRigVMExternalVariable> & OutVariables) const
```

AST с фрагментами · строки 144–150

```
146 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
148 Вызывает OutVariables.Reset()
```

<a id="sym-346017"></a>

## UAnimGraphNode_AnimNextGraph::PostEditChangeProperty

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.cpp, строка 152 · function

```
void UAnimGraphNode_AnimNextGraph::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST с фрагментами · строки 152–175

```
154 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
156 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
158 Объявляет — bool bRequiresNodeReconstruct = false;
159 Объявляет — FProperty* ChangedProperty = PropertyChangedEvent.Property;
161 Если (ChangedProperty)
163   Если (ChangedProperty->GetFName() == GET_MEMBER_NAME_CHECKED(FAnimNode_AnimNextGraph, AnimationGraph))
165     Записывает в bRequiresNodeReconstruct значение true
166     Вызывает RebuildExposedProperties()
170 Если (bRequiresNodeReconstruct)
172   Вызывает ReconstructNode()
173   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
```

<a id="sym-346018"></a>

## UAnimGraphNode_AnimNextGraph::PostReconstructNode

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.cpp, строка 177 · function

```
void UAnimGraphNode_AnimNextGraph::PostReconstructNode()
```

Передаёт управление Super::PostReconstructNode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 177–180

```
179 Вызывает Super::PostReconstructNode()
```

<a id="sym-346019"></a>

## UAnimGraphNode_AnimNextGraph::CustomizePinData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.cpp, строка 182 · function

```
void UAnimGraphNode_AnimNextGraph::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

Передаёт управление Super::CustomizePinData с аргументами Pin, SourcePropertyName, ArrayIndex. Сам вызов записан как отдельная инструкция.

AST · строки 182–185

```
184 Вызывает Super::CustomizePinData(Pin, SourcePropertyName, ArrayIndex)
```

<a id="sym-346020"></a>

## UAnimGraphNode_AnimNextGraph::GetJumpTargetForDoubleClick

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimGraph/AnimGraphNode_AnimNextGraph.cpp, строка 187 · function

```
UObject * UAnimGraphNode_AnimNextGraph::GetJumpTargetForDoubleClick() const
```

AST · строки 187–190

```
189 Возвращает Node.AnimationGraph
```

<a id="sym-346021"></a>

## UAnimNextAnimationGraphSchema::CanSetNodeTitle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraphSchema.cpp, строка 10 · function

```
bool UAnimNextAnimationGraphSchema::CanSetNodeTitle(URigVMController * InController,const URigVMNode * InNode) const
```

AST · строки 10–20

```
12 Если (InNode != nullptr)
14   Если (UE::UAF::UncookedOnly::FAnimGraphUtils::IsTraitStackNode(InNode))
16     Возвращает true
19 Возвращает false
```

<a id="sym-346022"></a>

## UAnimNextAnimationGraphSchema::CanRecolorNode

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraphSchema.cpp, строка 22 · function

```
bool UAnimNextAnimationGraphSchema::CanRecolorNode(URigVMController * InController,const URigVMNode * InNode,const FLinearColor & InNewColor) const
```

AST · строки 22–32

```
24 Если (InNode != nullptr)
26   Если (UE::UAF::UncookedOnly::FAnimGraphUtils::IsTraitStackNode(InNode))
28     Возвращает true
31 Возвращает false
```

<a id="sym-346023"></a>

## UAnimNextAnimationGraphSchema::CanUnfoldPin

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraphSchema.cpp, строка 34 · function

```
bool UAnimNextAnimationGraphSchema::CanUnfoldPin(URigVMController * InController,const URigVMPin * InPinToUnfold) const
```

AST · строки 34–51

```
36 Если (Super::CanUnfoldPin(InController, InPinToUnfold))
38   Возвращает true
41 Если (InPinToUnfold->IsArray())
45   Если (InPinToUnfold->IsTraitPin() && InPinToUnfold->GetDirection() == ERigVMPinDirection::Hidden)
47     Возвращает true
50 Возвращает false
```

<a id="sym-346024"></a>

## UAnimNextAnimationGraphSchema::ShouldUnfoldStruct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraphSchema.cpp, строка 53 · function

```
bool UAnimNextAnimationGraphSchema::ShouldUnfoldStruct(URigVMController * InController,const UStruct * InStruct) const
```

AST · строки 53–71

```
55 Если (!Super::ShouldUnfoldStruct(InController, InStruct))
57   Возвращает false
60 Если (InStruct->IsChildOf<FAnimNextTraitHandle>())
62   Возвращает false
65 Если (InStruct->IsChildOf<FAnimNextVariableReference>())
67   Возвращает false
70 Возвращает true
```

<a id="sym-346025"></a>

## UE::UAF::UncookedOnly::Private::FTraitEntryMapping::FTraitEntryMapping

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 60 · function

```
UE::UAF::UncookedOnly::Private::FTraitEntryMapping::FTraitEntryMapping(const URigVMNode * InDecoratorStackNode,const URigVMPin * InDecoratorEntryPin,const FTrait * InTrait)
```

AST · строки 60–64

```
61 Инициализирует — : DecoratorStackNode(InDecoratorStackNode) , DecoratorEntryPin(InDecoratorEntryPin) , Trait(InTrait)
64 Пустое тело функции.
```

<a id="sym-346026"></a>

## UE::UAF::UncookedOnly::Private::FTraitStackMapping::FTraitStackMapping

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 79 · function

```
UE::UAF::UncookedOnly::Private::FTraitStackMapping::FTraitStackMapping(const URigVMNode * InDecoratorStackNode)
```

AST · строки 79–81

```
80 Инициализирует — : DecoratorStackNode(InDecoratorStackNode)
81 Пустое тело функции.
```

<a id="sym-346027"></a>

## UE::UAF::UncookedOnly::Private::FTraitGraph::FTraitGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 90 · function

```
UE::UAF::UncookedOnly::Private::FTraitGraph::FTraitGraph(const UUAFAnimGraph * InAnimationGraph,URigVMNode * InRootNode)
```

AST · строки 90–94

```
91 Инициализирует — : RootNode(InRootNode)
93 Записывает в EntryPoint значение FName(InRootNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_AnimNextGraphRoot, EntryPoint))->GetDefaultValue())
```

<a id="sym-346028"></a>

## UE::UAF::UncookedOnly::Private::ForEachTraitInStack

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 98 · function

```
void UE::UAF::UncookedOnly::Private::ForEachTraitInStack(const URigVMNode * DecoratorStackNode,const TraitAction & Action)
```

AST · строки 98–119

```
100 Объявляет — const TArray<URigVMPin*>& Pins = DecoratorStackNode->GetPins();
101 Перебор — for (URigVMPin* Pin : Pins)
103   Если (!Pin->IsTraitPin())
105     Переходит к следующей итерации — continue;
108   Если (Pin->GetScriptStruct() == FRigDecorator_AnimNextCppDecorator::StaticStruct())
110     Объявляет — TSharedPtr<FStructOnScope> DecoratorScope = Pin->GetTraitInstance();
111     Объявляет — FRigDecorator_AnimNextCppDecorator* VMDecorator = (FRigDecorator_AnimNextCppDecorator*)DecoratorScope->GetStructMemory();
113     Если (const FTrait* Trait = VMDecorator->GetTrait())
115       Вызывает Action(DecoratorStackNode, Pin, Trait)
```

<a id="sym-346029"></a>

## UE::UAF::UncookedOnly::Private::GetTraitUIDs

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 121 · function

```
TArray<FTraitUID> UE::UAF::UncookedOnly::Private::GetTraitUIDs(const URigVMNode * DecoratorStackNode)
```

AST · строки 121–132

```
123 Объявляет — TArray<FTraitUID> Traits;
125 Вызывает ForEachTraitInStack(DecoratorStackNode, [&Traits](const URigVMNode* DecoratorStackNode, const URigVMPin* DecoratorPin, const FTrait* Trait) { Traits.Add(Trait->GetTraitUID()); })
131 Возвращает Traits
```

<a id="sym-346030"></a>

## UE::UAF::UncookedOnly::Private::GetTraitUIDs::__anon600b596e0102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 127 · function

```
UE::UAF::UncookedOnly::Private::GetTraitUIDs::__anon600b596e0102(const URigVMNode* DecoratorStackNode, const URigVMPin* DecoratorPin, const FTrait* Trait)
```

Лямбда AST · строки 127–129

```
126 Захват лямбды — [&Traits]
128 Вызывает Traits.Add(Trait->GetTraitUID())
```

<a id="sym-346031"></a>

## UE::UAF::UncookedOnly::Private::RegisterTraitNodeTemplate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 134 · function

```
FNodeHandle UE::UAF::UncookedOnly::Private::RegisterTraitNodeTemplate(FTraitWriter & TraitWriter,const URigVMNode * DecoratorStackNode)
```

AST · строки 134–142

```
136 Объявляет — const TArray<FTraitUID> TraitUIDs = GetTraitUIDs(DecoratorStackNode);
138 Объявляет — TArray<uint8> NodeTemplateBuffer;
139 Объявляет — const FNodeTemplate* NodeTemplate = FNodeTemplateBuilder::BuildNodeTemplate(TraitUIDs, NodeTemplateBuffer);
141 Возвращает TraitWriter.RegisterNode(*NodeTemplate)
```

<a id="sym-346032"></a>

## UE::UAF::UncookedOnly::Private::GetTraitProperty

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 144 · function

```
FString UE::UAF::UncookedOnly::Private::GetTraitProperty(const FTraitStackMapping & TraitStack,uint32 TraitIndex,FName PropertyName,const TArray<FTraitStackMapping> & TraitStackNodes)
```

AST · строки 144–231

```
146 Объявляет — URigVMGraph* Graph = TraitStack.DecoratorStackNode->GetGraph();
147 Вызывает check(Graph)
148 Объявляет — IRigVMClientHost* ClientHost = Graph->GetImplementingOuter<IRigVMClientHost>();
149 Вызывает check(ClientHost)
150 Объявляет — URigVMController* Controller = ClientHost->GetOrCreateController(Graph);
151 Вызывает check(Controller)
153 Объявляет — const TArray<URigVMPin*>& Pins = TraitStack.TraitEntries[TraitIndex].DecoratorEntryPin->GetSubPins();
154 Перебор — for (URigVMPin* Pin : Pins)
156   Если (Pin->GetDirection() != ERigVMPinDirection::Input && Pin->GetDirection() != ERigVMPinDirection::Hidden)
159     Переходит к следующей итерации — continue;
162   Если (Pin->GetFName() == PropertyName)
166     Объявляет — auto PatchDefaultValue = [&TraitStackNodes, Controller](URigVMPin* InPin) { // Trait handle pins don't have a value, just an optional link const TArray<URigVMLink*>& PinLinks = InPin->GetLinks(); if (!PinLinks.IsEmpty()) { // Something is connected to us, find the corresponding node handle so that we can encode it as our property value check(PinLinks.Num() == 1); const URigVMNode* SourceNode = PinLinks[0]->GetSourceNode(); FNodeHandle SourceNodeHandle; int32 SourceTraitIndex = INDEX_NONE; const FTraitStackMapping* SourceTraitStack = TraitStackNodes.FindByPredicate([SourceNode](const FTraitStackMapping& Mapping) { return Mapping.DecoratorStackNode == SourceNode; }); if (SourceTraitStack != nullptr) { SourceNodeHandle = SourceTraitStack->TraitStackNodeHandle; // If the source pin is null, we are a node where the result pin lives on the stack node instead of a decorator sub-pin // If this is the case, we bind to the first trait index since we only allowed a single base trait per stack // Otherwise we lookup the trait index we are linked to const URigVMPin* SourceDecoratorPin = PinLinks[0]->GetSourcePin()->GetParentPin(); SourceTraitIndex = SourceDecoratorPin != nullptr ? SourceTraitStack->DecoratorStackNode->GetTraitPins().IndexOfByKey(SourceDecoratorPin) : 0; } if (SourceNodeHandle.IsValid()) { check(SourceTraitIndex != INDEX_NONE); const FAnimNextTraitHandle TraitHandle(SourceNodeHandle, SourceTraitIndex); const FAnimNextTraitHandle DefaultTraitHandle; // We need an instance of a trait handle property to be able to serialize it into text, grab it from the root const FProperty* Property = FRigUnit_AnimNextGraphRoot::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_AnimNextGraphRoot, Result)); FString PropertyValue; Property->ExportText_Direct(PropertyValue, &TraitHandle, &DefaultTraitHandle, nullptr, PPF_SerializedAsImportText); Controller->SetPinDefaultValue(InPin, PropertyValue, false, false, false); } } };
209     Если (Pin->GetCPPTypeObject() == FAnimNextTraitHandle::StaticStruct())
211       Вызывает PatchDefaultValue(Pin)
213     Иначе
215       Объявляет — const TArray<URigVMPin*>& SubPins = Pin->GetAllSubPinsRecursively();
216       Перебор — for (URigVMPin* SubPin : SubPins)
218         Если (SubPin->GetCPPTypeObject() == FAnimNextTraitHandle::StaticStruct())
220           Вызывает PatchDefaultValue(SubPin)
225     Возвращает Pin->GetDefaultValue()
230 Возвращает FString()
```

<a id="sym-346033"></a>

## UE::UAF::UncookedOnly::Private::GetTraitProperty::__anon600b596e0202

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 167 · function

```
UE::UAF::UncookedOnly::Private::GetTraitProperty::__anon600b596e0202(URigVMPin* InPin)
```

Лямбда AST · строки 167–207

```
166 Захват лямбды — [&TraitStackNodes, Controller]
169 Объявляет — const TArray<URigVMLink*>& PinLinks = InPin->GetLinks();
170 Если (!PinLinks.IsEmpty())
173   Вызывает check(PinLinks.Num() == 1)
175   Объявляет — const URigVMNode* SourceNode = PinLinks[0]->GetSourceNode();
177   Объявляет — FNodeHandle SourceNodeHandle;
178   Объявляет — int32 SourceTraitIndex = INDEX_NONE;
180   Объявляет — const FTraitStackMapping* SourceTraitStack = TraitStackNodes.FindByPredicate([SourceNode](const FTraitStackMapping& Mapping) { return Mapping.DecoratorStackNode == SourceNode; });
181   Если (SourceTraitStack != nullptr)
183     Записывает в SourceNodeHandle значение SourceTraitStack->TraitStackNodeHandle
188     Объявляет — const URigVMPin* SourceDecoratorPin = PinLinks[0]->GetSourcePin()->GetParentPin();
189     Записывает в SourceTraitIndex значение SourceDecoratorPin != nullptr ? SourceTraitStack->DecoratorStackNode->GetTraitPins().IndexOfByKey(SourceDecoratorPin) : 0
192   Если (SourceNodeHandle.IsValid())
194     Вызывает check(SourceTraitIndex != INDEX_NONE)
196     Объявляет — const FAnimNextTraitHandle TraitHandle(SourceNodeHandle, SourceTraitIndex);
197     Объявляет — const FAnimNextTraitHandle DefaultTraitHandle;
200     Объявляет — const FProperty* Property = FRigUnit_AnimNextGraphRoot::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_AnimNextGraphRoot, Result));
202     Объявляет — FString PropertyValue;
203     Вызывает Property->ExportText_Direct(PropertyValue, &TraitHandle, &DefaultTraitHandle, nullptr, PPF_SerializedAsImportText)
204     Вызывает Controller->SetPinDefaultValue(InPin, PropertyValue, false, false, false)
```

<a id="sym-346034"></a>

## UE::UAF::UncookedOnly::Private::GetTraitProperty::__anon600b596e0202::__anon600b596e0302

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 180 · function

```
UE::UAF::UncookedOnly::Private::GetTraitProperty::__anon600b596e0202::__anon600b596e0302(const FTraitStackMapping& Mapping)
```

Лямбда AST · строки 180–180

```
180 Захват лямбды — [SourceNode]
180 Возвращает Mapping.DecoratorStackNode == SourceNode
```

<a id="sym-346035"></a>

## UE::UAF::UncookedOnly::Private::GetTraitLatentPropertyIndex

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 233 · function

```
uint16 UE::UAF::UncookedOnly::Private::GetTraitLatentPropertyIndex(const FTraitStackMapping & TraitStack,uint32 TraitIndex,FName PropertyName)
```

AST · строки 233–242

```
235 Объявляет — const FTraitEntryMapping& Entry = TraitStack.TraitEntries[TraitIndex];
236 Если (const uint16* RigVMIndex = Entry.LatentPropertyNameToIndexMap.Find(PropertyName))
238   Возвращает *RigVMIndex
241 Возвращает MAX_uint16
```

<a id="sym-346036"></a>

## UE::UAF::UncookedOnly::Private::WriteTraitProperties

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 244 · function

```
void UE::UAF::UncookedOnly::Private::WriteTraitProperties(FTraitWriter & TraitWriter,const FTraitStackMapping & Mapping,const TArray<FTraitStackMapping> & TraitStackNodes)
```

AST · строки 244–255

```
246 Вызывает TraitWriter.WriteNode(Mapping.TraitStackNodeHandle, [&Mapping, &TraitStackNodes](uint32 TraitIndex, FName PropertyName) { return GetTraitProperty(Mapping, TraitIndex, PropertyName, TraitStackNodes); }, [&Mapping](uint32 TraitIndex, FName PropertyName) { return GetTraitLatentPropertyIndex(Mapping, TraitIndex, PropertyName); })
```

<a id="sym-346037"></a>

## UE::UAF::UncookedOnly::Private::WriteTraitProperties::__anon600b596e0402

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 248 · function

```
UE::UAF::UncookedOnly::Private::WriteTraitProperties::__anon600b596e0402(uint32 TraitIndex, FName PropertyName)
```

Лямбда AST · строки 248–250

```
247 Захват лямбды — [&Mapping, &TraitStackNodes]
249 Возвращает GetTraitProperty(Mapping, TraitIndex, PropertyName, TraitStackNodes)
```

<a id="sym-346038"></a>

## UE::UAF::UncookedOnly::Private::WriteTraitProperties::__anon600b596e0502

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 252 · function

```
UE::UAF::UncookedOnly::Private::WriteTraitProperties::__anon600b596e0502(uint32 TraitIndex, FName PropertyName)
```

Лямбда AST · строки 252–254

```
251 Захват лямбды — [&Mapping]
253 Возвращает GetTraitLatentPropertyIndex(Mapping, TraitIndex, PropertyName)
```

<a id="sym-346039"></a>

## UE::UAF::UncookedOnly::Private::FindRootNode

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 257 · function

```
URigVMUnitNode * UE::UAF::UncookedOnly::Private::FindRootNode(const TArray<URigVMNode * > & VMNodes)
```

AST · строки 257–272

```
259 Перебор — for (URigVMNode* VMNode : VMNodes)
261   Если (URigVMUnitNode* VMUnitNode = Cast<URigVMUnitNode>(VMNode))
263     Объявляет — const UScriptStruct* ScriptStruct = VMUnitNode->GetScriptStruct();
264     Если (ScriptStruct == FRigUnit_AnimNextGraphRoot::StaticStruct())
266       Возвращает VMUnitNode
271 Возвращает nullptr
```

<a id="sym-346040"></a>

## UE::UAF::UncookedOnly::Private::AddMissingInputLinks

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 274 · function

```
void UE::UAF::UncookedOnly::Private::AddMissingInputLinks(const URigVMPin * DecoratorPin,URigVMController * VMController)
```

AST · строки 274–327

```
276 Объявляет — const TArray<URigVMPin*>& Pins = DecoratorPin->GetSubPins();
277 Перебор — for (URigVMPin* Pin : Pins)
279   Объявляет — const ERigVMPinDirection PinDirection = Pin->GetDirection();
280   Если (PinDirection != ERigVMPinDirection::Input && PinDirection != ERigVMPinDirection::Hidden)
282     Переходит к следующей итерации — continue;
285   Если (Pin->GetCPPTypeObject() != FAnimNextTraitHandle::StaticStruct())
287     Переходит к следующей итерации — continue;
290   Объявляет — const TArray<URigVMLink*>& PinLinks = Pin->GetLinks();
291   Если (!PinLinks.IsEmpty())
293     Переходит к следующей итерации — continue;
301   Объявляет — URigVMUnitNode* VMReferencePoseNode = VMController->AddUnitNode(FRigUnit_AnimNextTraitStack::StaticStruct(), FRigVMStruct::ExecuteName, FVector2D(0.0f, 0.0f), FString(), false);
302   Вызывает check(VMReferencePoseNode != nullptr)
304   Объявляет — const UScriptStruct* CppDecoratorStruct = FRigDecorator_AnimNextCppDecorator::StaticStruct();
306   Объявляет — FString DefaultValue;
308   Объявляет — constexpr UE::UAF::FTraitUID ReferencePoseTraitUID = UE::UAF::FTraitUID::MakeUID(TEXT("FReferencePoseTrait"));
309   Объявляет — const FTrait* Trait = FTraitRegistry::Get().Find(ReferencePoseTraitUID);
310   Вызывает check(Trait != nullptr)
312   Объявляет — const FRigDecorator_AnimNextCppDecorator DefaultCppDecoratorStructInstance;
313   Объявляет — FRigDecorator_AnimNextCppDecorator CppDecoratorStructInstance;
314   Записывает в CppDecoratorStructInstance.DecoratorSharedDataStruct значение Trait->GetTraitSharedDataStruct()
316   Вызывает FRigDecorator_AnimNextCppDecorator::StaticStruct()->ExportText(DefaultValue, &CppDecoratorStructInstance, &DefaultCppDecoratorStructInstance, nullptr, PPF_SerializedAsImportText, nullptr)
319   Объявляет — const FName ReferencePoseDecoratorName = VMController->AddTrait(VMReferencePoseNode->GetFName(), *CppDecoratorStruct->GetPathName(), TEXT("ReferencePose"), DefaultValue, INDEX_NONE, false, false);
320   Вызывает check(!ReferencePoseDecoratorName.IsNone())
322   Объявляет — URigVMPin* OutputPin = VMReferencePoseNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_AnimNextTraitStack, Result));
323   Вызывает check(OutputPin != nullptr)
325   Вызывает ensure(VMController->AddLink(OutputPin, Pin, false))
```

<a id="sym-346041"></a>

## UE::UAF::UncookedOnly::Private::AddMissingInputLinks

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 329 · function

```
void UE::UAF::UncookedOnly::Private::AddMissingInputLinks(const URigVMGraph * VMGraph,URigVMController * VMController)
```

AST · строки 329–349

```
331 Объявляет — const TArray<URigVMNode*> VMNodes = VMGraph->GetNodes();
332 Перебор — for (URigVMNode* VMNode : VMNodes)
334   Если (const URigVMUnitNode* VMUnitNode = Cast<URigVMUnitNode>(VMNode))
336     Объявляет — const UScriptStruct* ScriptStruct = VMUnitNode->GetScriptStruct();
337     Если (ScriptStruct != FRigUnit_AnimNextTraitStack::StaticStruct())
339       Переходит к следующей итерации — continue;
342     Вызывает ForEachTraitInStack(VMNode, [VMController](const URigVMNode* DecoratorStackNode, const URigVMPin* DecoratorPin, const FTrait* Trait) { AddMissingInputLinks(DecoratorPin, VMController); })
```

<a id="sym-346042"></a>

## UE::UAF::UncookedOnly::Private::AddMissingInputLinks::__anon600b596e0602

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 344 · function

```
UE::UAF::UncookedOnly::Private::AddMissingInputLinks::__anon600b596e0602(const URigVMNode* DecoratorStackNode, const URigVMPin* DecoratorPin, const FTrait* Trait)
```

Лямбда AST · строки 344–346

```
343 Захват лямбды — [VMController]
345 Вызывает AddMissingInputLinks(DecoratorPin, VMController)
```

<a id="sym-346043"></a>

## UE::UAF::UncookedOnly::Private::ValidateTraitStack

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 351 · function

```
bool UE::UAF::UncookedOnly::Private::ValidateTraitStack(const FRigVMCompileSettings & InSettings,const FTraitStackMapping & InMapping,URigVMUnitNode * InVMUnitNode)
```

AST · строки 351–484

```
353 Объявляет — bool bResult = true;
354 Цикл — for (int32 TraitIndex = 0; TraitIndex < InMapping.TraitEntries.Num(); ++TraitIndex)
356   Объявляет — const FTraitEntryMapping& Entry = InMapping.TraitEntries[TraitIndex];
358   Объявляет — const UScriptStruct* TraitStruct = Entry.Trait->GetTraitSharedDataStruct();
359   Если (InSettings.bWarnAboutDeprecatedNodes && TraitStruct->HasMetaData(TEXT("Deprecated")))
361     Вызывает InSettings.ASTSettings.Report(EMessageSeverity::Warning, InVMUnitNode, FText::Format(LOCTEXT("DeprecatedTraitWarning", "@@: The trait '{0}' is deprecated. Please remove or upgrade the trait."), TraitStruct->GetDisplayNameText()).ToString())
364   Выбор ветви — switch (Entry.Trait->GetTraitMode())
366     Ветка ETraitMode::Base
368       Если (Entry.Trait->GetTraitUID() == FTraitUID())
370         Вызывает InSettings.ASTSettings.Report(EMessageSeverity::Error, InVMUnitNode, LOCTEXT("TraitStatusInStack_InvalidBaseTrait", "@@: Base trait is invalid. Please select a new base trait.").ToString())
371         Записывает в bResult значение false
373       Если (Entry.Trait->GetTraitUID() != InMapping.TraitEntries[0].Trait->GetTraitUID())
375         Вызывает InSettings.ASTSettings.Report(EMessageSeverity::Error, InVMUnitNode, LOCTEXT("TraitStatusInStack_BaseNotAtTop", "@@: Base traits should be the first trait in the stack.").ToString())
376         Записывает в bResult значение false
378       Выходит из ближайшего цикла или switch — break;
380     Ветка ETraitMode::Additive
382       Если (Entry.Trait->GetTraitUID() == FTraitUID())
384         Вызывает InSettings.ASTSettings.Report(EMessageSeverity::Error, InVMUnitNode, LOCTEXT("TraitStatusInStack_InvalidAdditiveTrait", "@@: Additive trait is invalid. Please fix the stack.").ToString())
385         Записывает в bResult значение false
387       Если (Entry.Trait->GetTraitUID() == InMapping.TraitEntries[0].Trait->GetTraitUID())
389         Вызывает InSettings.ASTSettings.Report(EMessageSeverity::Error, InVMUnitNode, LOCTEXT("TraitStatusInStack_AdditiveAtTop", "@@: Additive traits cannot be at the top of the stack.").ToString())
390         Записывает в bResult значение false
392       Выходит из ближайшего цикла или switch — break;
394     Ветка default
396       Вызывает InSettings.ASTSettings.Report(EMessageSeverity::Error, InVMUnitNode, LOCTEXT("TraitStatusInStack_InvalidTraitData", "@@: Trait is invalid, please correct the stack.").ToString())
397       Записывает в bResult значение false
398       Выходит из ближайшего цикла или switch — break;
402   Объявляет — const TConstArrayView<FTraitInterfaceUID> RequiredInterfaces = Entry.Trait->GetTraitRequiredInterfaces();
403   Объявляет — const int32 NumRequired = RequiredInterfaces.Num();
404   Если (NumRequired > 0)
406     Цикл — for (int32 RequiredIndex = 0; RequiredIndex < NumRequired; RequiredIndex++)
408       Объявляет — const FTraitInterfaceUID& RequiredInterface = RequiredInterfaces[RequiredIndex];
410       Объявляет — bool bFound = false;
411       Объявляет — const int32 StartIndex = (Entry.Trait->GetTraitMode() == ETraitMode::Base) ? InMapping.TraitEntries.Num() - 1 // Base traits scan all stack to find a valid interface : TraitIndex;
415       Цикл — for (int32 SearchStartIndex = StartIndex; SearchStartIndex >= 0 && !bFound; SearchStartIndex--)
417         Объявляет — const FTraitEntryMapping& ParentEntry = InMapping.TraitEntries[SearchStartIndex];
419         Объявляет — const TConstArrayView<FTraitInterfaceUID> ParentImplementedInterfaces = ParentEntry.Trait->GetTraitInterfaces();
420         Перебор — for (const FTraitInterfaceUID& ParentImplementedInterface : ParentImplementedInterfaces)
422           Если (ParentImplementedInterface == RequiredInterface)
424             Записывает в bFound значение true
425             Выходит из ближайшего цикла или switch — break;
429       Если (!bFound)
431         Если (const ITraitInterface* TraitInterface = FTraitInterfaceRegistry::Get().Find(RequiredInterface))
433           Объявляет — const FText InterfaceName(TraitInterface->GetDisplayName());
434           Объявляет — const FText MissingError = FText::Format(LOCTEXT("TraitStatusInStack_MissingInterface", "@@: Trait '{0}' requires a parent implementing interface '{1}'"), Entry.Trait->GetTraitSharedDataStruct()->GetDisplayNameText(), InterfaceName);
435           Вызывает InSettings.ASTSettings.Report(EMessageSeverity::Warning, InVMUnitNode, MissingError.ToString())
437         Иначе
439           Объявляет — const FText UID = FText::FromString(FString::Printf(TEXT("0x%x"), RequiredInterface.GetUID()));
440           Объявляет — const FText UnknownError = FText::Format(LOCTEXT("TraitStatusInStack_UnknownInterface", "@@: Trait '{0}' requires a parent implementing unknown interface with ID '{1}'"), Entry.Trait->GetTraitSharedDataStruct()->GetDisplayNameText(), UID);
441           Вызывает InSettings.ASTSettings.Report(EMessageSeverity::Warning, InVMUnitNode, UnknownError.ToString())
448 Объявляет — const FTraitStackMapping& TraitStack = InMapping;
450 Перебор — for (const FTraitEntryMapping& TraitEntry : TraitStack.TraitEntries)
452   Перебор — for (URigVMPin* Pin : TraitEntry.DecoratorEntryPin->GetSubPins())
454     Если (!Pin->IsLazy())
456       Переходит к следующей итерации — continue;
459     Объявляет — const bool bIsProgrammaticPin = Pin->IsProgrammaticPin();
460     Объявляет — const bool bHasLinks = !Pin->GetLinks().IsEmpty();
461     Если (bHasLinks || bIsProgrammaticPin)
464       Объявляет — FString PinCPPType = Pin->GetCPPType();
465       Если (RigVMTypeUtils::IsUObjectType(PinCPPType))
467         Объявляет — const bool bImplementsGarbageCollection = TraitEntry.Trait->GetTraitInterface(IGarbageCollection::InterfaceUID) != nullptr;
468         Если (!bImplementsGarbageCollection)
470           Объявляет — const FText MissingInterfaceError = FText::Format( LOCTEXT("TraitStatusInStack_DoesNotImplementGarbageCollection", "@@: Trait is connected to a UObject but does not implement IGarbageCollection ({0} - {1})"), TraitEntry.Trait->GetTraitSharedDataStruct()->GetDisplayNameText(), FText::FromName(Pin->GetDisplayName()));
474           Вызывает InSettings.ASTSettings.Report(EMessageSeverity::Error, InVMUnitNode, MissingInterfaceError.ToString())
475           Записывает в bResult значение false
483 Возвращает bResult
```

<a id="sym-346044"></a>

## UE::UAF::UncookedOnly::Private::CollectGraphInfo

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 486 · function

```
FTraitGraph UE::UAF::UncookedOnly::Private::CollectGraphInfo(const FRigVMCompileSettings & InSettings,const UUAFAnimGraph * InAnimationGraph,const URigVMGraph * VMGraph,URigVMController * VMController)
```

AST · строки 486–566

```
488 Объявляет — const TArray<URigVMNode*>& VMNodes = VMGraph->GetNodes();
489 Объявляет — URigVMUnitNode* VMRootNode = FindRootNode(VMNodes);
492 Объявляет — TMap<URigVMNode*, FTraitStackMapping> ValidNodeMappings;
493 Вызывает ValidNodeMappings.Reserve(VMNodes.Num())
494 Перебор — for (URigVMNode* VMNode : VMNodes)
496   Если (const URigVMUnitNode* VMUnitNode = Cast<URigVMUnitNode>(VMNode))
498     Объявляет — const UScriptStruct* ScriptStruct = VMUnitNode->GetScriptStruct();
499     Если (ScriptStruct == FRigUnit_AnimNextTraitStack::StaticStruct())
501       Объявляет — FTraitStackMapping Mapping(VMNode);
502       Вызывает ForEachTraitInStack(VMNode, [&Mapping](const URigVMNode* DecoratorStackNode, const URigVMPin* DecoratorPin, const FTrait* Trait) { Mapping.TraitEntries.Add(FTraitEntryMapping(DecoratorStackNode, DecoratorPin, Trait)); })
508       Если (ValidateTraitStack(InSettings, Mapping, const_cast<URigVMUnitNode*>(VMUnitNode)))
510         Вызывает ValidNodeMappings.Add(VMNode, MoveTemp(Mapping))
516 Если (VMRootNode == nullptr)
519   Записывает в VMRootNode значение VMController->AddUnitNode(FRigUnit_AnimNextGraphRoot::StaticStruct(), FRigUnit_AnimNextGraphRoot::EventName, FVector2D(0.0f, 0.0f), FString(), false)
523 Вызывает AddMissingInputLinks(VMGraph, VMController)
525 Объявляет — FTraitGraph TraitGraph(InAnimationGraph, VMRootNode);
527 Объявляет — TArray<const URigVMNode*> NodesToVisit;
528 Вызывает NodesToVisit.Add(VMRootNode)
530 Цикл с условием — while (NodesToVisit.Num() != 0)
532   Объявляет — const URigVMNode* VMNode = NodesToVisit[0];
533   Вызывает NodesToVisit.RemoveAt(0)
535   Если (FTraitStackMapping* MappingPtr = ValidNodeMappings.Find(VMNode))
537     Вызывает TraitGraph.TraitStackNodes.Add(MoveTemp(*MappingPtr))
540   Объявляет — const TArray<URigVMNode*> SourceNodes = VMNode->GetLinkedSourceNodes();
541   Вызывает NodesToVisit.Append(SourceNodes)
544 Если (TraitGraph.TraitStackNodes.IsEmpty())
547   Объявляет — URigVMUnitNode* VMNode = VMController->AddUnitNode(FRigUnit_AnimNextTraitStack::StaticStruct(), FRigVMStruct::ExecuteName, FVector2D(0.0f, 0.0f), FString(), false);
549   Объявляет — UAnimNextController* AnimNextController = CastChecked<UAnimNextController>(VMController);
550   Объявляет — constexpr UE::UAF::FTraitUID ReferencePoseTraitUID = UE::UAF::FTraitUID::MakeUID(TEXT("FReferencePoseTrait"));
551   Объявляет — const FName RigVMTraitName = AnimNextController->AddTraitByName(VMNode->GetFName(), *UE::UAF::FTraitRegistry::Get().Find(ReferencePoseTraitUID)->GetTraitName(), INDEX_NONE, TEXT(""), false);
553   Вызывает check(RigVMTraitName != NAME_None)
555   Объявляет — FTraitStackMapping Mapping(VMNode);
556   Вызывает ForEachTraitInStack(VMNode, [&Mapping](const URigVMNode* DecoratorStackNode, const URigVMPin* DecoratorPin, const FTrait* Trait) { Mapping.TraitEntries.Add(FTraitEntryMapping(DecoratorStackNode, DecoratorPin, Trait)); })
562   Вызывает TraitGraph.TraitStackNodes.Add(MoveTemp(Mapping))
565 Возвращает TraitGraph
```

<a id="sym-346045"></a>

## UE::UAF::UncookedOnly::Private::CollectGraphInfo::__anon600b596e0702

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 504 · function

```
UE::UAF::UncookedOnly::Private::CollectGraphInfo::__anon600b596e0702(const URigVMNode* DecoratorStackNode, const URigVMPin* DecoratorPin, const FTrait* Trait)
```

Лямбда AST · строки 504–506

```
503 Захват лямбды — [&Mapping]
505 Вызывает Mapping.TraitEntries.Add(FTraitEntryMapping(DecoratorStackNode, DecoratorPin, Trait))
```

<a id="sym-346046"></a>

## UE::UAF::UncookedOnly::Private::CollectGraphInfo::__anon600b596e0802

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 558 · function

```
UE::UAF::UncookedOnly::Private::CollectGraphInfo::__anon600b596e0802(const URigVMNode* DecoratorStackNode, const URigVMPin* DecoratorPin, const FTrait* Trait)
```

Лямбда AST · строки 558–560

```
557 Захват лямбды — [&Mapping]
559 Вызывает Mapping.TraitEntries.Add(FTraitEntryMapping(DecoratorStackNode, DecoratorPin, Trait))
```

<a id="sym-346047"></a>

## UE::UAF::UncookedOnly::Private::CollectLatentPins

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 568 · function

```
void UE::UAF::UncookedOnly::Private::CollectLatentPins(TArray<FTraitStackMapping> & TraitStackNodes,FRigVMPinInfoArray & OutLatentPins,TMap<FName,URigVMPin * > & OutLatentPinMapping)
```

AST · строки 568–624

```
570 Перебор — for (FTraitStackMapping& TraitStack : TraitStackNodes)
572   Перебор — for (FTraitEntryMapping& TraitEntry : TraitStack.TraitEntries)
574     Объявляет — TSharedPtr<FStructOnScope> DecoratorScope = TraitEntry.DecoratorEntryPin->GetTraitInstance();
575     Объявляет — const FRigDecorator_AnimNextCppDecorator* Decorator = (const FRigDecorator_AnimNextCppDecorator*)DecoratorScope->GetStructMemory();
576     Объявляет — const UScriptStruct* SharedDataStruct = Decorator->GetTraitSharedDataStruct();
578     Перебор — for (URigVMPin* Pin : TraitEntry.DecoratorEntryPin->GetSubPins())
580       Если (!Pin->IsLazy())
582         Переходит к следующей итерации — continue;
586       Объявляет — const bool bIsProgrammaticPin = SharedDataStruct->FindPropertyByName(Pin->GetFName()) == nullptr;
587       Объявляет — const bool bHasLinks = !Pin->GetLinks().IsEmpty();
588       Если (bHasLinks || bIsProgrammaticPin)
591         Вызывает check(OutLatentPins.Num() < ((1 << 16) - 1))
592         Вызывает TraitEntry.LatentPropertyNameToIndexMap.Add(Pin->GetFName(), (uint16)OutLatentPins.Num())
594         Объявляет — const FName LatentPinName(TEXT("LatentPin"), OutLatentPins.Num());
596         Объявляет — FRigVMPinInfo PinInfo;
597         Записывает в PinInfo.Name значение LatentPinName
598         Записывает в PinInfo.TypeIndex значение Pin->GetTypeIndex()
601         Записывает в PinInfo.Direction значение ERigVMPinDirection::Input
602         Записывает в PinInfo.bIsLazy значение true
603         Записывает в PinInfo.DefaultValue значение Pin->GetDefaultValue()
604         Записывает в PinInfo.DefaultValueType значение ERigVMPinDefaultValueType::AutoDetect
606         Вызывает OutLatentPins.Pins.Emplace(PinInfo)
608         Если (bHasLinks)
610           Объявляет — const TArray<URigVMLink*>& PinLinks = Pin->GetLinks();
611           Вызывает check(PinLinks.Num() == 1)
613           Вызывает OutLatentPinMapping.Add(LatentPinName, PinLinks[0]->GetSourcePin())
615         Иначе
615           Если (bIsProgrammaticPin)
618             Вызывает OutLatentPinMapping.Add(LatentPinName, Pin)
```

<a id="sym-346048"></a>

## UE::UAF::UncookedOnly::Private::GetGraphEvaluatorExecuteMethod

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 626 · function

```
FAnimNextGraphEvaluatorExecuteDefinition UE::UAF::UncookedOnly::Private::GetGraphEvaluatorExecuteMethod(const FRigVMPinInfoArray & LatentPins)
```

AST · строки 626–656

```
628 Объявляет — const uint32 LatentPinListHash = GetTypeHash(LatentPins);
629 Если (const FAnimNextGraphEvaluatorExecuteDefinition* ExecuteDefinition = FRigUnit_AnimNextGraphEvaluator::FindExecuteMethod(LatentPinListHash))
631   Возвращает *ExecuteDefinition
634 Объявляет — const FRigVMRegistry& Registry = FRigVMRegistry::Get();
637 Объявляет — FAnimNextGraphEvaluatorExecuteDefinition ExecuteDefinition;
638 Записывает в ExecuteDefinition.Hash значение LatentPinListHash
639 Записывает в ExecuteDefinition.MethodName значение FString::Printf(TEXT("Execute_%X"), LatentPinListHash)
640 Вызывает ExecuteDefinition.Arguments.Reserve(LatentPins.Num())
642 Перебор — for (const FRigVMPinInfo& Pin : LatentPins)
644   Объявляет — const FRigVMTemplateArgumentType& TypeArg = Registry.GetType(Pin.TypeIndex);
646   Объявляет — FAnimNextGraphEvaluatorExecuteArgument Argument;
647   Записывает в Argument.Name значение Pin.Name.ToString()
648   Записывает в Argument.CPPType значение TypeArg.GetBaseCPPType()
650   Вызывает ExecuteDefinition.Arguments.Add(Argument)
653 Вызывает FRigUnit_AnimNextGraphEvaluator::RegisterExecuteMethod(ExecuteDefinition)
655 Возвращает ExecuteDefinition
```

<a id="sym-346049"></a>

## UUAFAnimGraph_EditorData::UUAFAnimGraph_EditorData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 659 · function

```
UUAFAnimGraph_EditorData::UUAFAnimGraph_EditorData()
```

AST · строки 659–666

```
661 Если (!HasAnyFlags(RF_ClassDefaultObject))
663   Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
664   Вызывает AssetRegistry.OnAssetRenamed().AddUObject(this, &UUAFAnimGraph_EditorData::HandleAssetRenamed)
```

<a id="sym-346050"></a>

## UUAFAnimGraph_EditorData::OnPreCompileAsset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 668 · function

```
void UUAFAnimGraph_EditorData::OnPreCompileAsset(FRigVMCompileSettings & InSettings)
```

AST · строки 668–684

```
670 Объявляет — using namespace UE::UAF::UncookedOnly;
672 Записывает в InSettings.ASTSettings.bSetupTraits значение false
674 Объявляет — UUAFAnimGraph* AnimationGraph = FUtils::GetAsset<UUAFAnimGraph>(this);
676 Вызывает AnimationGraph->EntryPoints.Empty()
677 Вызывает AnimationGraph->ResolvedRootTraitHandles.Empty()
678 Вызывает AnimationGraph->ResolvedEntryPoints.Empty()
679 Записывает в AnimationGraph->ExecuteDefinition значение FAnimNextGraphEvaluatorExecuteDefinition()
680 Вызывает AnimationGraph->SharedDataBuffer.Empty()
681 Вызывает AnimationGraph->GraphReferencedObjects.Empty()
682 Вызывает AnimationGraph->GraphReferencedSoftObjects.Empty()
683 Записывает в AnimationGraph->DefaultEntryPoint значение NAME_None
```

<a id="sym-346051"></a>

## UUAFAnimGraph_EditorData::BuildFunctionHeadersContext

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 686 · function

```
void UUAFAnimGraph_EditorData::BuildFunctionHeadersContext(const FRigVMCompileSettings & InSettings,FAnimNextGetFunctionHeaderCompileContext & OutCompileContext) const
```

AST · строки 686–741

```
688 Объявляет — using namespace UE::UAF::UncookedOnly;
689 Объявляет — using namespace UE::UAF::UncookedOnly::Private;
691 Вызывает Super::BuildFunctionHeadersContext(InSettings, OutCompileContext)
695 Объявляет — const FRigVMClient* VMClient = GetRigVMClient();
696 Перебор — for (const URigVMGraph* Graph : VMClient->GetAllModels(false, false))
698   Перебор — for(const URigVMNode* Node : Graph->GetNodes())
700     Перебор — for(const URigVMPin* TraitPin : Node->GetTraitPins())
702       Если (TraitPin->IsExecuteContext())
704         Переходит к следующей итерации — continue;
707       Объявляет — TSharedPtr<FStructOnScope> ScopedTrait = Node->GetTraitInstance(TraitPin->GetFName());
708       Если (!ScopedTrait.IsValid())
710         Переходит к следующей итерации — continue;
713       Объявляет — const FRigVMTrait* Trait = (FRigVMTrait*)ScopedTrait->GetStructMemory();
714       Объявляет — UScriptStruct* TraitSharedInstanceData = Trait->GetTraitSharedDataStruct();
715       Если (TraitSharedInstanceData == nullptr)
717         Переходит к следующей итерации — continue;
720       Если (!TraitSharedInstanceData->IsChildOf(FAnimNextCallFunctionSharedData::StaticStruct()))
722         Переходит к следующей итерации — continue;
725       Объявляет — const FString DefaultValue = TraitPin->GetDefaultValue();
726       Объявляет — TInstancedStruct<FAnimNextCallFunctionSharedData> InstancedStruct = TInstancedStruct<FAnimNextCallFunctionSharedData>::Make();
727       Объявляет — FRigVMPinDefaultValueImportErrorContext ErrorPipe(ELogVerbosity::Verbose);
728       Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogExec, ErrorPipe.GetMaxVerbosity())
729       Вызывает TraitSharedInstanceData->ImportText(*DefaultValue, InstancedStruct.GetMutableMemory(), nullptr, PPF_SerializedAsImportText, &ErrorPipe, TraitSharedInstanceData->GetName())
731       Объявляет — const FRigVMGraphFunctionHeader& FunctionHeader = InstancedStruct.Get<FAnimNextCallFunctionSharedData>().FunctionHeader;
732       Если (FunctionHeader.IsValid())
734         Объявляет — FAnimNextProgrammaticFunctionHeader AnimNextFunctionHeader = {};
735         Записывает в AnimNextFunctionHeader.FunctionHeader значение FunctionHeader
736         Вызывает OutCompileContext.AddUniqueFunctionHeader(AnimNextFunctionHeader)
```

<a id="sym-346052"></a>

## UUAFAnimGraph_EditorData::OnPreCompileProcessGraphs

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 743 · function

```
void UUAFAnimGraph_EditorData::OnPreCompileProcessGraphs(const FRigVMCompileSettings & InSettings,FAnimNextProcessGraphCompileContext & OutCompileContext)
```

AST · строки 743–877

```
745 Объявляет — using namespace UE::UAF::UncookedOnly;
746 Объявляет — using namespace UE::UAF::UncookedOnly::Private;
748 Объявляет — FRigVMClient* VMClient = GetRigVMClient();
749 Объявляет — UUAFAnimGraph* AnimationGraph = FUtils::GetAsset<UUAFAnimGraph>(this);
750 Объявляет — TArray<URigVMGraph*>& InOutGraphs = OutCompileContext.GetMutableAllGraphs();
752 Объявляет — TArray<URigVMGraph*> AnimGraphs;
753 Объявляет — TArray<URigVMGraph*> NonAnimGraphs;
754 Перебор — for(URigVMGraph* SourceGraph : InOutGraphs)
757   Если (SourceGraph->GetSchemaClass() == UAnimNextAnimationGraphSchema::StaticClass())
759     Объявляет — TMap<UObject*, UObject*> CreatedObjects;
760     Объявляет — FObjectDuplicationParameters Parameters = InitStaticDuplicateObjectParams(SourceGraph, this, NAME_None, RF_Transient);
761     Записывает в Parameters.CreatedObjects значение &CreatedObjects
762     Объявляет — URigVMGraph* TempGraph = CastChecked<URigVMGraph>(StaticDuplicateObjectEx(Parameters));
763     Вызывает TempGraph->SetExternalPackage(nullptr)
764     Перебор — for(URigVMNode* SourceNode : SourceGraph->GetNodes())
766       Объявляет — FCompilerResultsLog& CompileLog = FCompilationScope::GetLogForObject(AnimationGraph);
767       Вызывает CompileLog.NotifyIntermediateObjectCreation(CreatedObjects.FindChecked(SourceNode), SourceNode)
770     Вызывает TempGraph->SetFlags(RF_Transient)
771     Вызывает AnimGraphs.Add(TempGraph)
773   Иначе
775     Вызывает NonAnimGraphs.Add(SourceGraph)
779 Если (AnimGraphs.Num() > 0)
781   Объявляет — UAnimNextController* TempController = CastChecked<UAnimNextController>(VMClient->GetOrCreateController(AnimGraphs[0]));
783   Объявляет — UE::UAF::FTraitWriter TraitWriter;
785   Объявляет — FRigVMPinInfoArray LatentPins;
786   Объявляет — TMap<FName, URigVMPin*> LatentPinMapping;
787   Объявляет — TArray<FTraitGraph> TraitGraphs;
790   Перебор — for(const URigVMGraph* AnimGraph : AnimGraphs)
793     Объявляет — FTraitGraph& TraitGraph = TraitGraphs.Add_GetRef(CollectGraphInfo(InSettings, AnimationGraph, AnimGraph, TempController->GetControllerForGraph(AnimGraph)));
794     Вызывает check(!TraitGraph.TraitStackNodes.IsEmpty())
796     Объявляет — FAnimNextGraphEntryPoint& EntryPoint = AnimationGraph->EntryPoints.AddDefaulted_GetRef();
797     Записывает в EntryPoint.EntryPointName значение TraitGraph.EntryPoint
800     Вызывает CollectLatentPins(TraitGraph.TraitStackNodes, LatentPins, LatentPinMapping)
803     Перебор — for (FTraitStackMapping& NodeMapping : TraitGraph.TraitStackNodes)
805       Записывает в NodeMapping.TraitStackNodeHandle значение RegisterTraitNodeTemplate(TraitWriter, NodeMapping.DecoratorStackNode)
809     Если (TraitGraph.TraitStackNodes.Num() != 0)
811       Записывает в EntryPoint.RootTraitHandle значение FAnimNextEntryPointHandle(TraitGraph.TraitStackNodes[0].TraitStackNodeHandle)
816   Если (AnimationGraph->EntryPoints.Num() > 0)
818     Записывает в AnimationGraph->DefaultEntryPoint значение AnimationGraph->EntryPoints[0].EntryPointName
822   Перебор — for (FTraitGraph& TraitGraph : TraitGraphs)
824     Объявляет — URigVMController* GraphController = TempController->GetControllerForGraph(TraitGraph.RootNode->GetGraph());
825     Вызывает GraphController->RemoveNode(TraitGraph.RootNode, false, false)
828   Если (LatentPins.Num() > 0)
831     Записывает в AnimationGraph->ExecuteDefinition значение GetGraphEvaluatorExecuteMethod(LatentPins)
834     Объявляет — URigVMUnitNode* TempShimRootNode = TempController->AddUnitNode(FRigUnit_AnimNextShimRoot::StaticStruct(), FRigUnit_AnimNextShimRoot::EventName, FVector2D::ZeroVector, FString(), false);
835     Объявляет — URigVMUnitNode* GraphEvaluatorNode = TempController->AddUnitNodeWithPins(FRigUnit_AnimNextGraphEvaluator::StaticStruct(), LatentPins, *AnimationGraph->ExecuteDefinition.MethodName, FVector2D::ZeroVector, FString(), false);
838     Вызывает TempController->AddLink( TempShimRootNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_AnimNextShimRoot, ExecuteContext)), GraphEvaluatorNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_AnimNextGraphEvaluator, ExecuteContext)), false)
844     Перебор — for (const FRigVMPinInfo& LatentPin : LatentPins)
846       Вызывает TempController->AddLink( LatentPinMapping[LatentPin.Name], GraphEvaluatorNode->FindPin(LatentPin.Name.ToString()), false)
854   Вызывает TraitWriter.BeginNodeWriting()
856   Перебор — for(FTraitGraph& TraitGraph : TraitGraphs)
858     Перебор — for (const FTraitStackMapping& NodeMapping : TraitGraph.TraitStackNodes)
860       Вызывает WriteTraitProperties(TraitWriter, NodeMapping, TraitGraph.TraitStackNodes)
864   Вызывает TraitWriter.EndNodeWriting()
867   Записывает в AnimationGraph->SharedDataArchiveBuffer значение TraitWriter.GetGraphSharedData()
868   Записывает в AnimationGraph->GraphReferencedObjects значение TraitWriter.GetGraphReferencedObjects()
869   Записывает в AnimationGraph->GraphReferencedSoftObjects значение TraitWriter.GetGraphReferencedSoftObjects()
872   Вызывает AnimationGraph->LoadFromArchiveBuffer(AnimationGraph->SharedDataArchiveBuffer)
875 Записывает в InOutGraphs значение MoveTemp(AnimGraphs)
876 Вызывает InOutGraphs.Append(NonAnimGraphs)
```

<a id="sym-346053"></a>

## UUAFAnimGraph_EditorData::OnCompileJobStarted

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 879 · function

```
void UUAFAnimGraph_EditorData::OnCompileJobStarted()
```

AST · строки 879–888

```
881 Объявляет — using namespace UE::UAF::UncookedOnly;
883 Объявляет — UUAFAnimGraph* AnimationGraph = FUtils::GetAsset<UUAFAnimGraph>(this);
887 Вызывает AnimationGraph->FreezeGraphInstances()
```

<a id="sym-346054"></a>

## UUAFAnimGraph_EditorData::OnCompileJobFinished

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 890 · function

```
void UUAFAnimGraph_EditorData::OnCompileJobFinished()
```

AST · строки 890–898

```
892 Объявляет — using namespace UE::UAF::UncookedOnly;
894 Объявляет — UUAFAnimGraph* AnimationGraph = FUtils::GetAsset<UUAFAnimGraph>(this);
897 Вызывает AnimationGraph->ThawGraphInstances()
```

<a id="sym-346055"></a>

## UUAFAnimGraph_EditorData::GetEntryClasses

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 900 · function

```
TConstArrayView<TSubclassOf<UUAFRigVMAssetEntry>> UUAFAnimGraph_EditorData::GetEntryClasses() const
```

AST · строки 900–910

```
902 Объявляет — static const TSubclassOf<UUAFRigVMAssetEntry> Classes[] = { UAnimNextAnimationGraphEntry::StaticClass(), UAnimNextVariableEntry::StaticClass(), UUAFSharedVariablesEntry::StaticClass(), };
909 Возвращает Classes
```

<a id="sym-346056"></a>

## UUAFAnimGraph_EditorData::CanAddNewEntry

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 912 · function

```
bool UUAFAnimGraph_EditorData::CanAddNewEntry(TSubclassOf<UUAFRigVMAssetEntry> InClass) const
```

AST · строки 912–934

```
915 Если (InClass == UAnimNextAnimationGraphEntry::StaticClass())
917   Объявляет — auto IsAnimNextGraphEntry = [](const UUAFRigVMAssetEntry* InEntry) { if (InEntry) { return InEntry->IsA<UAnimNextAnimationGraphEntry>(); } return false; };
927   Если (Entries.ContainsByPredicate(IsAnimNextGraphEntry))
929     Возвращает false
930   Операция — ;
933 Возвращает true
```

<a id="sym-346057"></a>

## UUAFAnimGraph_EditorData::CanAddNewEntry::__anon600b596e0902

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 918 · function

```
UUAFAnimGraph_EditorData::CanAddNewEntry::__anon600b596e0902(const UUAFRigVMAssetEntry* InEntry)
```

Лямбда AST · строки 918–925

```
917 Захват лямбды — []
919 Если (InEntry)
921   Возвращает InEntry->IsA<UAnimNextAnimationGraphEntry>()
924 Возвращает false
```

<a id="sym-346058"></a>

## UAnimNextAnimationGraphLibrary::AddAnimationGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 937 · function

```
UAnimNextAnimationGraphEntry * UAnimNextAnimationGraphLibrary::AddAnimationGraph(UUAFAnimGraph * InAsset,FName InName,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 937–940

```
939 Возвращает UE::UAF::UncookedOnly::FUtils::GetEditorData<UUAFAnimGraph_EditorData>(InAsset)->AddAnimationGraph(InName, bSetupUndoRedo, bPrintPythonCommand)
```

<a id="sym-346059"></a>

## UUAFAnimGraph_EditorData::AddAnimationGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 942 · function

```
UAnimNextAnimationGraphEntry * UUAFAnimGraph_EditorData::AddAnimationGraph(FName InName,bool bSetupUndoRedo,bool bPrintPythonCommand)
```

AST · строки 942–1018

```
944 Если (InName == NAME_None)
946   Вызывает ReportError(TEXT("UUAFAnimGraph_EditorData::AddAnimationGraph: Invalid graph name supplied."))
947   Возвращает nullptr
950 Если (!GetEntryClasses().Contains(UAnimNextAnimationGraphEntry::StaticClass()) || !CanAddNewEntry(UAnimNextAnimationGraphEntry::StaticClass()))
952   Вызывает ReportError(TEXT("UUAFAnimGraph_EditorData::AddAnimationGraph: Cannot add an animation graph to this asset - entry is not allowed."))
953   Возвращает nullptr
957 Объявляет — FName NewGraphName = InName;
958 Объявляет — auto DuplicateNamePredicate = [&NewGraphName](const UUAFRigVMAssetEntry* InEntry) { return InEntry->GetEntryName() == NewGraphName; };
963 Объявляет — bool bAlreadyExists = Entries.ContainsByPredicate(DuplicateNamePredicate);
964 Объявляет — int32 NameNumber = InName.GetNumber() + 1;
965 Цикл с условием — while(bAlreadyExists)
967   Записывает в NewGraphName значение FName(InName, NameNumber++)
968   Записывает в bAlreadyExists значение Entries.ContainsByPredicate(DuplicateNamePredicate)
971 Объявляет — UAnimNextAnimationGraphEntry* NewEntry = CreateNewSubEntry<UAnimNextAnimationGraphEntry>(this);
972 Записывает в NewEntry->GraphName значение NewGraphName
973 Вызывает NewEntry->Initialize(this)
975 Если (bSetupUndoRedo)
977   Вызывает NewEntry->Modify()
978   Вызывает Modify()
981 Вызывает AddEntryInternal(NewEntry)
985 Объявляет — TGuardValue<bool> EnablePythonPrint(bSuspendPythonMessagesForRigVMClient, !bPrintPythonCommand);
986 Объявляет — TGuardValue<bool> DisableAutoCompile(bAutoRecompileVM, false);
988 Объявляет — URigVMGraph* NewRigVMGraphModel = RigVMClient.CreateModel(URigVMGraph::StaticClass()->GetFName(), UAnimNextAnimationGraphSchema::StaticClass(), bSetupUndoRedo, this);
989 Если (ensure(NewRigVMGraphModel))
992   Если (!NewRigVMGraphModel->HasAnyFlags(RF_Transient))
994     Вызывает NewRigVMGraphModel->SetExternalPackage(CastChecked<UObject>(NewEntry)->GetExternalPackage())
996   Вызывает ensure(NewRigVMGraphModel)
997   Записывает в NewEntry->Graph значение NewRigVMGraphModel
999   Вызывает RefreshExternalModels()
1000   Вызывает RigVMClient.AddModel(NewRigVMGraphModel, true)
1001   Объявляет — URigVMController* Controller = RigVMClient.GetController(NewRigVMGraphModel);
1002   Вызывает UE::UAF::UncookedOnly::FAnimGraphUtils::SetupAnimGraph(NewEntry->GetEntryName(), Controller)
1006 Вызывает CustomizeNewAssetEntry(NewEntry)
1008 Вызывает BroadcastModified(EAnimNextEditorDataNotifType::EntryAdded, NewEntry)
1010 Если (bPrintPythonCommand)
1012   Вызывает RigVMPythonUtils::Print(GetName(), FString::Printf(TEXT("asset.add_animation_graph('%s')"), *InName.ToString()))
1017 Возвращает NewEntry
```

<a id="sym-346060"></a>

## UUAFAnimGraph_EditorData::AddAnimationGraph::__anon600b596e0a02

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 959 · function

```
UUAFAnimGraph_EditorData::AddAnimationGraph::__anon600b596e0a02(const UUAFRigVMAssetEntry* InEntry)
```

Лямбда AST · строки 959–961

```
958 Захват лямбды — [&NewGraphName]
960 Возвращает InEntry->GetEntryName() == NewGraphName
```

<a id="sym-346061"></a>

## UUAFAnimGraph_EditorData::GetAssetUserDataClass

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 1020 · function

```
TSubclassOf<UAssetUserData> UUAFAnimGraph_EditorData::GetAssetUserDataClass() const
```

Возвращает результат UAnimNextAnimGraphWorkspaceAssetUserData::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1020–1023

```
1022 Возвращает UAnimNextAnimGraphWorkspaceAssetUserData::StaticClass()
```

<a id="sym-346062"></a>

## UUAFAnimGraph_EditorData::InitializeAssetUserData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 1025 · function

```
void UUAFAnimGraph_EditorData::InitializeAssetUserData()
```

AST · строки 1025–1041

```
1028 Если (IInterface_AssetUserData* OuterUserData = Cast<IInterface_AssetUserData>(GetOuter()))
1030   Если (!OuterUserData->HasAssetUserDataOfClass(GetAssetUserDataClass()))
1032     Объявляет — UAnimNextAssetWorkspaceAssetUserData* ExistingUserData = Cast<UAnimNextAssetWorkspaceAssetUserData>(OuterUserData->GetAssetUserDataOfClass(UAnimNextAssetWorkspaceAssetUserData::StaticClass()));
1033     Если (ExistingUserData)
1035       Вызывает OuterUserData->RemoveUserDataOfClass(UAnimNextAssetWorkspaceAssetUserData::StaticClass())
1040 Вызывает Super::InitializeAssetUserData()
```

<a id="sym-346063"></a>

## UUAFAnimGraph_EditorData::GetRigVMEdGraphSchemaClass

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 1043 · function

```
UClass * UUAFAnimGraph_EditorData::GetRigVMEdGraphSchemaClass() const
```

Возвращает результат UUAFAnimGraphEdGraphSchema::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1043–1046

```
1045 Возвращает UUAFAnimGraphEdGraphSchema::StaticClass()
```

<a id="sym-346064"></a>

## UUAFAnimGraph_EditorData::HandleModifiedEvent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 1048 · function

```
void UUAFAnimGraph_EditorData::HandleModifiedEvent(ERigVMGraphNotifType InNotifType,URigVMGraph * InGraph,UObject * InSubject)
```

AST · строки 1048–1066

```
1050 Вызывает Super::HandleModifiedEvent(InNotifType, InGraph, InSubject)
1052 Выбор ветви — switch (InNotifType)
1054   Ветка ERigVMGraphNotifType::PinDefaultValueChanged
1056     Объявляет — URigVMPin* Pin = CastChecked<URigVMPin>(InSubject);
1057     Если (UAnimNextTraitStackUnitNode* TraitStack = Cast<UAnimNextTraitStackUnitNode>(Pin->GetNode()))
1059       Вызывает TraitStack->HandlePinDefaultValueChanged(CastChecked<UAnimNextController>(GetController(InGraph)), Pin)
1061     Выходит из ближайшего цикла или switch — break;
1063   Ветка default
1064     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-346065"></a>

## UUAFAnimGraph_EditorData::HandleAssetRenamed

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/AnimNextAnimationGraph_EditorData.cpp, строка 1068 · function

```
void UUAFAnimGraph_EditorData::HandleAssetRenamed(const FAssetData & InAssetData,const FString & InOldName)
```

AST · строки 1068–1083

```
1070 Перебор — for (URigVMGraph* Graph : GetAllModels())
1072   Если (UAnimNextController* Controller = Cast<UAnimNextController>(GetController(Graph)))
1074     Перебор — for (URigVMNode* Node : Graph->GetNodes())
1076       Если (UAnimNextTraitStackUnitNode* TraitStack = Cast<UAnimNextTraitStackUnitNode>(Node))
1078         Вызывает TraitStack->HandleAssetRenamed(Controller, InAssetData, InOldName)
```

<a id="sym-346066"></a>

## UE::UAF::UncookedOnly::FPublicVariablesImpl::Register

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/RigVMTrait_AnimNextPublicVariablesUncookedOnly.cpp, строка 15 · function

```
void UE::UAF::UncookedOnly::FPublicVariablesImpl::Register()
```

AST · строки 15–20

```
17 Записывает в FRigVMTrait_AnimNextPublicVariables::GetDisplayNameFunc значение GetDisplayName
18 Записывает в FRigVMTrait_AnimNextPublicVariables::GetProgrammaticPinsFunc значение GetProgrammaticPins
19 Записывает в FRigVMTrait_AnimNextPublicVariables::ShouldCreatePinForPropertyFunc значение ShouldCreatePinForProperty
```

<a id="sym-346067"></a>

## UE::UAF::UncookedOnly::FPublicVariablesImpl::GetDisplayName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/RigVMTrait_AnimNextPublicVariablesUncookedOnly.cpp, строка 22 · function

```
FString UE::UAF::UncookedOnly::FPublicVariablesImpl::GetDisplayName(const FRigVMTrait_AnimNextPublicVariables & InTrait)
```

AST · строки 22–27

```
24 Объявляет — TStringBuilder<256> StringBuilder;
25 Вызывает StringBuilder.Appendf(TEXT("Variables: %s"), InTrait.InternalAsset ? *InTrait.InternalAsset->GetFName().ToString() : TEXT("None"))
26 Возвращает StringBuilder.ToString()
```

<a id="sym-346068"></a>

## UE::UAF::UncookedOnly::FPublicVariablesImpl::GetProgrammaticPins

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/RigVMTrait_AnimNextPublicVariablesUncookedOnly.cpp, строка 29 · function

```
void UE::UAF::UncookedOnly::FPublicVariablesImpl::GetProgrammaticPins(const FRigVMTrait_AnimNextPublicVariables & InTrait,URigVMController * InController,int32 InParentPinIndex,const FString & InDefaultValue,FRigVMPinInfoArray & OutPinArray)
```

AST · строки 29–81

```
31 Если (InTrait.InternalAsset == nullptr)
33   Завершает вызов без значения
36 Объявляет — UUAFRigVMAssetEditorData* EditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData<UUAFRigVMAssetEditorData>(InTrait.InternalAsset.Get());
37 Если (EditorData == nullptr)
39   Завершает вызов без значения
42 Объявляет — TArray<UUAFRigVMAssetEditorData::FVariableInfo> PublicVariablesInfoArray;
43 Вызывает EditorData->GetAllVariables(PublicVariablesInfoArray, UUAFRigVMAssetEditorData::EVariableRecursion::SelfOnly, UUAFRigVMAssetEditorData::EVariableAccessFilter::PublicOnly)
44 Если (PublicVariablesInfoArray.Num() == 0)
46   Завершает вызов без значения
49 Объявляет — TArray<FPropertyBagPropertyDesc> Descs;
50 Вызывает Descs.Reserve(PublicVariablesInfoArray.Num())
51 Объявляет — TArray<TConstArrayView<uint8>> Values;
52 Вызывает Values.Reserve(PublicVariablesInfoArray.Num())
55 Перебор — for (FName VariableName : InTrait.InternalVariableNames)
57   Объявляет — auto FindMatchingName = [&VariableName](const UUAFRigVMAssetEditorData::FVariableInfo& InVariableInfo) { return InVariableInfo.Name == VariableName; };
62   Если (UUAFRigVMAssetEditorData::FVariableInfo* PublicVariablePtr = PublicVariablesInfoArray.FindByPredicate(FindMatchingName))
64     Вызывает Descs.Emplace(PublicVariablePtr->Name, PublicVariablePtr->Property)
65     Вызывает Values.Emplace(PublicVariablePtr->DefaultValue)
70 Вызывает ensure(Values.Num() == InTrait.InternalVariableNames.Num())
72 Объявляет — FInstancedPropertyBag Defaults;
73 Вызывает Defaults.ReplaceAllPropertiesAndValues(Descs, Values)
75 Объявляет — const TFunction<ERigVMPinDefaultValueType(const FName&)> DefaultValueTypeGetter = [](const FName& InPropertyName) { return ERigVMPinDefaultValueType::AutoDetect; };
80 Вызывает OutPinArray.AddPins(const_cast<UPropertyBag*>(Defaults.GetPropertyBagStruct()), InController, ERigVMPinDirection::Input, InParentPinIndex, DefaultValueTypeGetter, Defaults.GetValue().GetMemory(), true)
```

<a id="sym-346069"></a>

## UE::UAF::UncookedOnly::FPublicVariablesImpl::GetProgrammaticPins::__anon963a1ad60102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/RigVMTrait_AnimNextPublicVariablesUncookedOnly.cpp, строка 58 · function

```
UE::UAF::UncookedOnly::FPublicVariablesImpl::GetProgrammaticPins::__anon963a1ad60102(const UUAFRigVMAssetEditorData::FVariableInfo& InVariableInfo)
```

Лямбда AST · строки 58–60

```
57 Захват лямбды — [&VariableName]
59 Возвращает InVariableInfo.Name == VariableName
```

<a id="sym-346070"></a>

## UE::UAF::UncookedOnly::FPublicVariablesImpl::GetProgrammaticPins::__anon963a1ad60202

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/RigVMTrait_AnimNextPublicVariablesUncookedOnly.cpp, строка 76 · function

```
UE::UAF::UncookedOnly::FPublicVariablesImpl::GetProgrammaticPins::__anon963a1ad60202(const FName& InPropertyName)
```

Лямбда AST · строки 76–78

```
75 Захват лямбды — []
77 Возвращает ERigVMPinDefaultValueType::AutoDetect
```

<a id="sym-346071"></a>

## UE::UAF::UncookedOnly::FPublicVariablesImpl::ShouldCreatePinForProperty

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/RigVMTrait_AnimNextPublicVariablesUncookedOnly.cpp, строка 83 · function

```
bool UE::UAF::UncookedOnly::FPublicVariablesImpl::ShouldCreatePinForProperty(const FRigVMTrait_AnimNextPublicVariables & InTrait,const FProperty * InProperty)
```

AST · строки 83–89

```
85 Возвращает InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(FRigVMTrait_AnimNextPublicVariables, InternalAsset) || InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(FRigVMTrait_AnimNextPublicVariables, InternalVariableNames) || InTrait.InternalVariableNames.Contains(InProperty->GetFName())
```

<a id="sym-346072"></a>

## UE::UAF::UncookedOnly::FPublicVariablesImpl::Register

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/RigVMTrait_AnimNextPublicVariablesUncookedOnly.h, строка 19 · prototype

```
UE_API void UE::UAF::UncookedOnly::FPublicVariablesImpl::Register()
```

[Разбор связанной реализации](symbols-0347.md#sym-346066)

<a id="sym-346073"></a>

## UE::UAF::UncookedOnly::FPublicVariablesImpl::GetDisplayName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/RigVMTrait_AnimNextPublicVariablesUncookedOnly.h, строка 20 · prototype

```
UE_API FString UE::UAF::UncookedOnly::FPublicVariablesImpl::GetDisplayName(const FRigVMTrait_AnimNextPublicVariables & InTrait)
```

[Разбор связанной реализации](symbols-0347.md#sym-346067)

<a id="sym-346074"></a>

## UE::UAF::UncookedOnly::FPublicVariablesImpl::GetProgrammaticPins

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/RigVMTrait_AnimNextPublicVariablesUncookedOnly.h, строка 21 · prototype

```
UE_API void UE::UAF::UncookedOnly::FPublicVariablesImpl::GetProgrammaticPins(const FRigVMTrait_AnimNextPublicVariables & InTrait,URigVMController * InController,int32 InParentPinIndex,const FString & InDefaultValue,FRigVMPinInfoArray & OutPinArray)
```

[Разбор связанной реализации](symbols-0347.md#sym-346068)

<a id="sym-346075"></a>

## UE::UAF::UncookedOnly::FPublicVariablesImpl::ShouldCreatePinForProperty

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/RigVMTrait_AnimNextPublicVariablesUncookedOnly.h, строка 22 · prototype

```
UE_API bool UE::UAF::UncookedOnly::FPublicVariablesImpl::ShouldCreatePinForProperty(const FRigVMTrait_AnimNextPublicVariables & InTrait,const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0347.md#sym-346071)

<a id="sym-346076"></a>

## UUAFAnimGraphEdGraphSchema::DroppedAssetsOnGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/UAFAnimGraphEdGraphSchema.cpp, строка 16 · function

```
void UUAFAnimGraphEdGraphSchema::DroppedAssetsOnGraph(const TArray<FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraph * Graph) const
```

AST · строки 16–156

```
18 Объявляет — using namespace UE::UAF;
20 Объявляет — URigVMEdGraph* EdGraph = Cast<URigVMEdGraph>(Graph);
22 Объявляет — UAnimNextController* Controller = Cast<UAnimNextController>(EdGraph->GetController());
23 Если (Controller == nullptr)
25   Завершает вызов без значения
28 Объявляет — const TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = MakeAssetReferenceFilter(Graph);
30 Объявляет — auto HandleDrop = [Controller](UUAFGraphNodeTemplate* InTemplate, UObject* InAsset, FVector2D InLocation) { Controller->OpenUndoBracket(TEXT("Drop assets on graph")); URigVMUnitNode* NewNode = InTemplate->CreateNewNode(Controller, InLocation); if (NewNode == nullptr) { Controller->CancelUndoBracket(); return; } { FEditorScriptExecutionGuard AllowScripts; InTemplate->HandleAssetDropped(Controller, NewNode, InAsset); } Controller->CloseUndoBracket(); };
49 Объявляет — TSet<FTopLevelAssetPath> MenuHandlers;
50 Объявляет — bool bShowMenu = false;
51 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
54 Перебор — for (const FAssetData& AssetData : Assets)
56   Если (AssetReferenceFilter.IsValid() && !AssetReferenceFilter->PassesFilter(AssetData))
58     Переходит к следующей итерации — continue;
61   Объявляет — TConstArrayView<FGraphNodeTemplateInfo> Handlers = FGraphNodeTemplateRegistry::GetDragDropHandlersForAsset(AssetData);
62   Если (Handlers.Num() > 1)
64     Записывает в bShowMenu значение true
66     Перебор — for (const FGraphNodeTemplateInfo& Handler : Handlers)
68       Объявляет — FSoftObjectPath SoftClassPath(Handler.ClassPath);
69       Объявляет — UClass* Class = Cast<UClass>(SoftClassPath.TryLoad());
70       Если (Class == nullptr)
72         Переходит к следующей итерации — continue;
75       Если (MenuHandlers.Contains(Handler.ClassPath))
77         Переходит к следующей итерации — continue;
80       Вызывает MenuHandlers.Add(Handler.ClassPath)
82       Объявляет — UUAFGraphNodeTemplate* Template = Class->GetDefaultObject<UUAFGraphNodeTemplate>();
84       Объявляет — FEditorScriptExecutionGuard AllowScripts;
85       Объявляет — FText MenuDesc = Template->GetMenuDescription();
86       Объявляет — FText Tooltip = Template->GetTooltipText();
87       Вызывает MenuBuilder.AddMenuEntry(MenuDesc, Tooltip, FSlateIcon(), FExecuteAction::CreateLambda([Template, AssetReferenceFilter, HandleDrop, Assets, GraphPosition]() { FVector2D Location = FVector2D(GraphPosition); for (const FAssetData& AssetData : Assets) { if (AssetReferenceFilter.IsValid() && !AssetReferenceFilter->PassesFilter(AssetData)) { continue; } UObject* Asset = AssetData.GetAsset(); if (Asset == nullptr) { continue; } HandleDrop(Template, Asset, Location); // Offset multiple spawned nodes Location.X += 100.0f; Location.Y += 100.0f; } }))
115 Если (bShowMenu)
117   Вызывает FSlateApplication::Get().PushMenu( FSlateApplication::Get().GetInteractiveTopLevelWindows()[0], FWidgetPath(), MenuBuilder.MakeWidget(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
124 Иначе
126   Объявляет — FVector2D Location = FVector2D(GraphPosition);
127   Перебор — for (const FAssetData& AssetData : Assets)
129     Если (AssetReferenceFilter.IsValid() && !AssetReferenceFilter->PassesFilter(AssetData))
131       Переходит к следующей итерации — continue;
134     Объявляет — UObject* Asset = AssetData.GetAsset();
135     Если (Asset == nullptr)
137       Переходит к следующей итерации — continue;
140     Объявляет — TConstArrayView<FGraphNodeTemplateInfo> Handlers = FGraphNodeTemplateRegistry::GetDragDropHandlersForAsset(AssetData);
141     Если (Handlers.Num() == 1)
143       Объявляет — FSoftObjectPath SoftClassPath(Handlers[0].ClassPath);
144       Объявляет — UClass* Class = Cast<UClass>(SoftClassPath.TryLoad());
145       Если (Class != nullptr)
147         Вызывает HandleDrop(Class->GetDefaultObject<UUAFGraphNodeTemplate>(), Asset, Location)
150         Обновляет Location.X операцией += с 100.0f
151         Обновляет Location.Y операцией += с 100.0f
```

<a id="sym-346077"></a>

## UUAFAnimGraphEdGraphSchema::DroppedAssetsOnGraph::__anonc15cb8f70102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/UAFAnimGraphEdGraphSchema.cpp, строка 31 · function

```
UUAFAnimGraphEdGraphSchema::DroppedAssetsOnGraph::__anonc15cb8f70102(UUAFGraphNodeTemplate* InTemplate, UObject* InAsset, FVector2D InLocation)
```

Лямбда AST · строки 31–47

```
30 Захват лямбды — [Controller]
32 Вызывает Controller->OpenUndoBracket(TEXT("Drop assets on graph"))
34 Объявляет — URigVMUnitNode* NewNode = InTemplate->CreateNewNode(Controller, InLocation);
35 Если (NewNode == nullptr)
37   Вызывает Controller->CancelUndoBracket()
38   Завершает вызов без значения
42 Объявляет — FEditorScriptExecutionGuard AllowScripts;
43 Вызывает InTemplate->HandleAssetDropped(Controller, NewNode, InAsset)
46 Вызывает Controller->CloseUndoBracket()
```

<a id="sym-346078"></a>

## UUAFAnimGraphEdGraphSchema::DroppedAssetsOnGraph::__anonc15cb8f70202

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/UAFAnimGraphEdGraphSchema.cpp, строка 88 · function

```
UUAFAnimGraphEdGraphSchema::DroppedAssetsOnGraph::__anonc15cb8f70202()
```

Лямбда AST · строки 88–109

```
87 Захват лямбды — [Template, AssetReferenceFilter, HandleDrop, Assets, GraphPosition]
89 Объявляет — FVector2D Location = FVector2D(GraphPosition);
90 Перебор — for (const FAssetData& AssetData : Assets)
92   Если (AssetReferenceFilter.IsValid() && !AssetReferenceFilter->PassesFilter(AssetData))
94     Переходит к следующей итерации — continue;
97   Объявляет — UObject* Asset = AssetData.GetAsset();
98   Если (Asset == nullptr)
100     Переходит к следующей итерации — continue;
103   Вызывает HandleDrop(Template, Asset, Location)
106   Обновляет Location.X операцией += с 100.0f
107   Обновляет Location.Y операцией += с 100.0f
```

<a id="sym-346079"></a>

## UUAFAnimGraphEdGraphSchema::GetAssetsGraphHoverMessage

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/UAFAnimGraphEdGraphSchema.cpp, строка 158 · function

```
void UUAFAnimGraphEdGraphSchema::GetAssetsGraphHoverMessage(const TArray<FAssetData> & Assets,const UEdGraph * HoverGraph,FString & OutTooltipText,bool & OutOkIcon) const
```

AST · строки 158–189

```
160 Объявляет — using namespace UE::UAF;
162 Вызывает OutTooltipText.Reset()
163 Записывает в OutOkIcon значение false
165 Объявляет — const TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = MakeAssetReferenceFilter(HoverGraph);
166 Перебор — for (const FAssetData& AssetData : Assets)
168   Объявляет — TConstArrayView<FGraphNodeTemplateInfo> Handlers = FGraphNodeTemplateRegistry::GetDragDropHandlersForAsset(AssetData);
169   Если (Handlers.Num() > 0)
171     Если (AssetReferenceFilter)
173       Объявляет — FText FailureReason;
174       Если (!AssetReferenceFilter->PassesFilter(AssetData, &FailureReason))
176         Если (OutTooltipText.IsEmpty())
178           Записывает в OutTooltipText значение FailureReason.ToString()
180         Переходит к следующей итерации — continue;
184     Записывает в OutOkIcon значение true
185     Записывает в OutTooltipText значение (Assets.Num() > 0 ? LOCTEXT("DragDropAssetMessage", "Create node for asset") : LOCTEXT("DragDropAssetsMessage", "Create nodes for assets")).ToString()
186     Завершает вызов без значения
```

<a id="sym-346080"></a>

## UUAFAnimGraphEdGraphSchema::GetPinTypeColor

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/UAFAnimGraphEdGraphSchema.cpp, строка 191 · function

```
FLinearColor UUAFAnimGraphEdGraphSchema::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

AST · строки 191–210

```
193 Если (PinType.PinCategory != UEdGraphSchema_K2::PC_Struct)
195   Возвращает Super::GetPinTypeColor(PinType)
198 Объявляет — UScriptStruct* Struct = Cast<UScriptStruct>(PinType.PinSubCategoryObject);
199 Если (Struct == nullptr)
201   Возвращает Super::GetPinTypeColor(PinType)
204 Если (!Struct->IsChildOf<FAnimNextTraitHandle>())
206   Возвращает Super::GetPinTypeColor(PinType)
209 Возвращает FLinearColor::White
```

<a id="sym-346081"></a>

## UUAFAnimGraphEdGraphSchema::DroppedAssetsOnGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/UAFAnimGraphEdGraphSchema.h, строка 15 · prototype

```
void UUAFAnimGraphEdGraphSchema::DroppedAssetsOnGraph(const TArray<FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346076)

Комментарий исходника

```
UEdGraphSchema interface
```

<a id="sym-346082"></a>

## UUAFAnimGraphEdGraphSchema::GetAssetsGraphHoverMessage

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/UAFAnimGraphEdGraphSchema.h, строка 16 · prototype

```
void UUAFAnimGraphEdGraphSchema::GetAssetsGraphHoverMessage(const TArray<FAssetData> & Assets,const UEdGraph * HoverGraph,FString & OutTooltipText,bool & OutOkIcon) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346079)

<a id="sym-346083"></a>

## UUAFAnimGraphEdGraphSchema::GetPinTypeColor

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Graph/UAFAnimGraphEdGraphSchema.h, строка 17 · prototype

```
FLinearColor UUAFAnimGraphEdGraphSchema::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346080)

<a id="sym-346084"></a>

## UK2Node_AnimNextInjection::UK2Node_AnimNextInjection

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Injection/K2Node_AnimNextInjection.cpp, строка 10 · function

```
UK2Node_AnimNextInjection::UK2Node_AnimNextInjection()
```

AST · строки 10–15

```
12 Записывает в ProxyFactoryFunctionName значение GET_FUNCTION_NAME_CHECKED(UInjectionCallbackProxy, CreateProxyObjectForInjection)
13 Записывает в ProxyFactoryClass значение UInjectionCallbackProxy::StaticClass()
14 Записывает в ProxyClass значение UInjectionCallbackProxy::StaticClass()
```

<a id="sym-346085"></a>

## UK2Node_AnimNextInjection::GetTooltipText

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Injection/K2Node_AnimNextInjection.cpp, строка 17 · function

```
FText UK2Node_AnimNextInjection::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "K2Node_Injection_Tooltip", "Injects animation into an AnimNext component". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает LOCTEXT("K2Node_Injection_Tooltip", "Injects animation into an AnimNext component")
```

<a id="sym-346086"></a>

## UK2Node_AnimNextInjection::GetNodeTitle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Injection/K2Node_AnimNextInjection.cpp, строка 22 · function

```
FText UK2Node_AnimNextInjection::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Inject", "Inject". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает LOCTEXT("Inject", "Inject")
```

<a id="sym-346087"></a>

## UK2Node_AnimNextInjection::GetMenuCategory

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Injection/K2Node_AnimNextInjection.cpp, строка 27 · function

```
FText UK2Node_AnimNextInjection::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "InjectCategory", "Animation|AnimNext". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает LOCTEXT("InjectCategory", "Animation|AnimNext")
```

<a id="sym-346088"></a>

## UK2Node_InjectionCallbackProxySetVariable::UK2Node_InjectionCallbackProxySetVariable

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Injection/K2Node_InjectionCallbackProxySetVariable.h, строка 16 · function

```
UK2Node_InjectionCallbackProxySetVariable::UK2Node_InjectionCallbackProxySetVariable()
```

AST · строки 16–19

```
18 Вызывает FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(UInjectionCallbackProxy, SetVariable), UInjectionCallbackProxy::StaticClass())
```

<a id="sym-346089"></a>

## UK2Node_AnimNextPlayAnim::UK2Node_AnimNextPlayAnim

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/PlayAnim/K2Node_AnimNextPlayAnim.cpp, строка 11 · function

```
UK2Node_AnimNextPlayAnim::UK2Node_AnimNextPlayAnim()
```

AST · строки 11–16

```
13 Записывает в ProxyFactoryFunctionName значение GET_FUNCTION_NAME_CHECKED(UPlayAnimCallbackProxy, CreateProxyObjectForPlayAnim)
14 Записывает в ProxyFactoryClass значение UPlayAnimCallbackProxy::StaticClass()
15 Записывает в ProxyClass значение UPlayAnimCallbackProxy::StaticClass()
```

<a id="sym-346090"></a>

## UK2Node_AnimNextPlayAnim::GetTooltipText

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/PlayAnim/K2Node_AnimNextPlayAnim.cpp, строка 18 · function

```
FText UK2Node_AnimNextPlayAnim::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "K2Node_PlayAnim_Tooltip", "Plays an Animation Sequence on an AnimNextComponent". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает LOCTEXT("K2Node_PlayAnim_Tooltip", "Plays an Animation Sequence on an AnimNextComponent")
```

<a id="sym-346091"></a>

## UK2Node_AnimNextPlayAnim::GetNodeTitle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/PlayAnim/K2Node_AnimNextPlayAnim.cpp, строка 23 · function

```
FText UK2Node_AnimNextPlayAnim::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "PlayAnim", "Play Animation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает LOCTEXT("PlayAnim", "Play Animation")
```

<a id="sym-346092"></a>

## UK2Node_AnimNextPlayAnim::GetMenuCategory

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/PlayAnim/K2Node_AnimNextPlayAnim.cpp, строка 28 · function

```
FText UK2Node_AnimNextPlayAnim::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "PlayAnimCategory", "Animation|AnimNext". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает LOCTEXT("PlayAnimCategory", "Animation|AnimNext")
```

<a id="sym-346093"></a>

## UDEPRECATED_K2Node_AnimNextPlayAsset::UDEPRECATED_K2Node_AnimNextPlayAsset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/PlayAnim/K2Node_AnimNextPlayAsset.cpp, строка 11 · function

```
UDEPRECATED_K2Node_AnimNextPlayAsset::UDEPRECATED_K2Node_AnimNextPlayAsset()
```

AST · строки 11–16

```
13 Записывает в ProxyFactoryFunctionName значение GET_FUNCTION_NAME_CHECKED(UPlayAnimCallbackProxy, CreateProxyObjectForPlayAnim)
14 Записывает в ProxyFactoryClass значение UPlayAnimCallbackProxy::StaticClass()
15 Записывает в ProxyClass значение UPlayAnimCallbackProxy::StaticClass()
```

<a id="sym-346094"></a>

## UDEPRECATED_K2Node_AnimNextPlayAsset::GetTooltipText

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/PlayAnim/K2Node_AnimNextPlayAsset.cpp, строка 18 · function

```
FText UDEPRECATED_K2Node_AnimNextPlayAsset::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "K2Node_PlayAsset_Tooltip", "Plays an asset on an AnimNextComponent". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает LOCTEXT("K2Node_PlayAsset_Tooltip", "Plays an asset on an AnimNextComponent")
```

<a id="sym-346095"></a>

## UDEPRECATED_K2Node_AnimNextPlayAsset::GetNodeTitle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/PlayAnim/K2Node_AnimNextPlayAsset.cpp, строка 23 · function

```
FText UDEPRECATED_K2Node_AnimNextPlayAsset::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "PlayAsset", "Play Asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает LOCTEXT("PlayAsset", "Play Asset")
```

<a id="sym-346096"></a>

## UDEPRECATED_K2Node_AnimNextPlayAsset::GetMenuCategory

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/PlayAnim/K2Node_AnimNextPlayAsset.cpp, строка 28 · function

```
FText UDEPRECATED_K2Node_AnimNextPlayAsset::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "PlayAssetCategory", "Animation|AnimNext". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает LOCTEXT("PlayAssetCategory", "Animation|AnimNext")
```

<a id="sym-346097"></a>

## UE::UAF::FGraphNodeTemplateRegistry::LazyInitialize

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/GraphNodeTemplateRegistry.cpp, строка 43 · function

```
void UE::UAF::FGraphNodeTemplateRegistry::LazyInitialize()
```

AST · строки 43–254

```
45 Если (Private::bGIsTemplateRegistryInitialized)
47   Завершает вызов без значения
50 Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
52 Объявляет — auto IsTemplateAsset = [](const FAssetData& InAssetData, FTopLevelAssetPath& OutClassPath) { IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked(); if (InAssetData.GetClass() != UBlueprint::StaticClass()) { return false; } FString GeneratedClassPathString; if (!InAssetData.GetTagValue(FBlueprintTags::GeneratedClassPath, GeneratedClassPathString)) { return false; } OutClassPath = FTopLevelAssetPath(GeneratedClassPathString); TArray<FTopLevelAssetPath> Ancestors; AssetRegistry.GetAncestorClassNames(OutClassPath, Ancestors); return Ancestors.Contains(UUAFGraphNodeTemplate::StaticClass()->GetClassPathName()); };
72 Объявляет — auto GetTemplateInfoFromAsset = [](const FAssetData& InAssetData, const FTopLevelAssetPath& InClassPath) { FGraphNodeTemplateInfo GraphNodeTemplateInfo; GraphNodeTemplateInfo.ClassPath = InClassPath; GraphNodeTemplateInfo.MenuDescription = InAssetData.GetTagValueRef<FText>(GET_MEMBER_NAME_CHECKED(UUAFGraphNodeTemplate, MenuDescription)); GraphNodeTemplateInfo.Tooltip = InAssetData.GetTagValueRef<FText>(GET_MEMBER_NAME_CHECKED(UUAFGraphNodeTemplate, TooltipText)); GraphNodeTemplateInfo.Category = InAssetData.GetTagValueRef<FText>(GET_MEMBER_NAME_CHECKED(UUAFGraphNodeTemplate, Category)); FString DragDropAssetTypesString = InAssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UUAFGraphNodeTemplate, DragDropAssetTypes)); DragDropAssetTypesString.TrimCharInline(TEXT('('), nullptr); DragDropAssetTypesString.TrimCharInline(TEXT(')'), nullptr); UE::String::ParseTokensMultiple(DragDropAssetTypesString, TEXT(","), [&GraphNodeTemplateInfo](FStringView InView) { FString DragDropAssetType(InView); DragDropAssetType.TrimQuotesInline(); GraphNodeTemplateInfo.DragDropAssetTypes.Add(FTopLevelAssetPath(DragDropAssetType)); }, UE::String::EParseTokensOptions::Trim | UE::String::EParseTokensOptions::SkipEmpty); return GraphNodeTemplateInfo; };
92 Объявляет — auto AddOrUpdateAssets = [&IsTemplateAsset, &GetTemplateInfoFromAsset](TConstArrayView<FAssetData> InAssetDataView) { for (const FAssetData& AssetData : InAssetDataView) { FTopLevelAssetPath ClassPath; if (IsTemplateAsset(AssetData, ClassPath)) { FGraphNodeTemplateInfo NewInfo = GetTemplateInfoFromAsset(AssetData, ClassPath); Private::GAllTemplates.Add(ClassPath, NewInfo); } } };
105 Объявляет — TArray<FAssetData> InitialAssetData;
106 Вызывает AssetRegistry.GetAssetsByClass(UBlueprint::StaticClass()->GetClassPathName(), InitialAssetData)
107 Вызывает AddOrUpdateAssets(InitialAssetData)
109 Записывает в Private::GOnAssetsAddedHandle значение AssetRegistry.OnAssetsAdded().AddLambda(AddOrUpdateAssets)
110 Записывает в Private::GOnAssetsUpdatedHandle значение AssetRegistry.OnAssetsUpdated().AddLambda(AddOrUpdateAssets)
111 Записывает в Private::GOnAssetsRemovedHandle значение AssetRegistry.OnAssetsRemoved().AddLambda([&IsTemplateAsset](TConstArrayView<FAssetData> InAssetDataView) { for (const FAssetData& AssetData : InAssetDataView) { FTopLevelAssetPath ClassPath; if (IsTemplateAsset(AssetData, ClassPath)) { Private::GAllTemplates.Remove(ClassPath); } } })
122 Записывает в Private::GOnAssetRenamedHandle значение AssetRegistry.OnAssetRenamed().AddLambda([&IsTemplateAsset, &GetTemplateInfoFromAsset](const FAssetData& InAssetData, const FString& InOldName) { FTopLevelAssetPath ClassPath; if (IsTemplateAsset(InAssetData, ClassPath)) { FTopLevelAssetPath OldClassPath(InOldName); // Remove old drag-drop handlers if (FGraphNodeTemplateInfo* OldTemplateInfo = Private::GAllTemplates.Find(OldClassPath)) { for (const FTopLevelAssetPath& AssetType : OldTemplateInfo->DragDropAssetTypes) { TArray<FGraphNodeTemplateInfo>& Handlers = Private::GAssetDragDropHandlers.Add(AssetType); Handlers.RemoveAll([OldTemplateInfo](const FGraphNodeTemplateInfo& InTemplateInfo) { return InTemplateInfo.ClassPath == OldTemplateInfo->ClassPath; }); } } // Remove old template Private::GAllTemplates.Remove(OldClassPath); FGraphNodeTemplateInfo NewInfo = GetTemplateInfoFromAsset(InAssetData, ClassPath); // Add new drag-drop handlers if (NewInfo.DragDropAssetTypes.Num() > 0) { for (const FTopLevelAssetPath& AssetType : NewInfo.DragDropAssetTypes) { TArray<FGraphNodeTemplateInfo>& Handlers = Private::GAssetDragDropHandlers.Add(AssetType); Handlers.Add(NewInfo); } } // Add new template Private::GAllTemplates.Add(ClassPath, MoveTemp(NewInfo)); } })
163 Записывает в Private::GOnObjectPostCDOCompiledHandle значение FCoreUObjectDelegates::OnObjectPostCDOCompiled.AddLambda([&IsTemplateAsset, &GetTemplateInfoFromAsset](UObject* InObject, const FObjectPostCDOCompiledContext&) { if (InObject->IsA<UUAFGraphNodeTemplate>() && InObject->GetClass()->ClassGeneratedBy) { FAssetData AssetData(InObject->GetClass()->ClassGeneratedBy); FTopLevelAssetPath ClassPath; if (IsTemplateAsset(AssetData, ClassPath)) { // Remove old drag-drop handlers, we might have renewed them if (FGraphNodeTemplateInfo* ExistingTemplateInfo = Private::GAllTemplates.Find(ClassPath)) { for (const FTopLevelAssetPath& AssetType : ExistingTemplateInfo->DragDropAssetTypes) { TArray<FGraphNodeTemplateInfo>& Handlers = Private::GAssetDragDropHandlers.Add(AssetType); Handlers.RemoveAll([ExistingTemplateInfo](const FGraphNodeTemplateInfo& InTemplateInfo) { return InTemplateInfo.ClassPath == ExistingTemplateInfo->ClassPath; }); } } FGraphNodeTemplateInfo NewInfo = GetTemplateInfoFromAsset(AssetData, ClassPath); // Add new drag-drop handlers if (NewInfo.DragDropAssetTypes.Num() > 0) { for (const FTopLevelAssetPath& AssetType : NewInfo.DragDropAssetTypes) { TArray<FGraphNodeTemplateInfo>& Handlers = Private::GAssetDragDropHandlers.Add(AssetType); Handlers.Add(NewInfo); } } Private::GAllTemplates.Add(ClassPath, MoveTemp(NewInfo)); } } })
202 Объявляет — TArray<UClass*> DerivedClasses;
203 Вызывает GetDerivedClasses(UUAFGraphNodeTemplate::StaticClass(), DerivedClasses)
205 Перебор — for (UClass* Class : DerivedClasses)
207   Если (!Class->HasAnyClassFlags(CLASS_Native))
209     Переходит к следующей итерации — continue;
213   Если (Class->HasAnyClassFlags(CLASS_Deprecated | CLASS_NewerVersionExists | CLASS_Hidden) || FBlueprintSupport::IsClassPlaceholder(Class) || FKismetEditorUtilities::IsClassABlueprintSkeleton(Class))
217     Переходит к следующей итерации — continue;
220   Объявляет — UUAFGraphNodeTemplate* CDO = Class->GetDefaultObject<UUAFGraphNodeTemplate>();
222   Объявляет — FTopLevelAssetPath ClassPath(Class);
224   Объявляет — FGraphNodeTemplateInfo GraphNodeTemplateInfo;
225   Записывает в GraphNodeTemplateInfo.ClassPath значение ClassPath
226   Записывает в GraphNodeTemplateInfo.MenuDescription значение CDO->GetMenuDescription()
227   Записывает в GraphNodeTemplateInfo.Tooltip значение CDO->GetTooltipText()
228   Записывает в GraphNodeTemplateInfo.Category значение CDO->GetCategory()
229   Записывает в GraphNodeTemplateInfo.DragDropAssetTypes значение CDO->GetDragDropAssetTypes()
230   Записывает в GraphNodeTemplateInfo.DragDropVariableTypes значение CDO->GetDragDropVariableTypes()
232   Если (GraphNodeTemplateInfo.DragDropAssetTypes.Num() > 0)
234     Перебор — for (const FTopLevelAssetPath& AssetType : GraphNodeTemplateInfo.DragDropAssetTypes)
236       Объявляет — TArray<FGraphNodeTemplateInfo>& Handlers = Private::GAssetDragDropHandlers.FindOrAdd(AssetType);
237       Вызывает Handlers.Add(GraphNodeTemplateInfo)
241   Если (GraphNodeTemplateInfo.DragDropVariableTypes.Num() > 0)
243     Перебор — for (const FAnimNextParamType& VariableType : GraphNodeTemplateInfo.DragDropVariableTypes)
245       Объявляет — TArray<FGraphNodeTemplateInfo>& Handlers = Private::GVariableDragDropHandlers.FindOrAdd(VariableType);
246       Вызывает Handlers.Add(GraphNodeTemplateInfo)
250   Вызывает Private::GAllTemplates.Add(ClassPath, MoveTemp(GraphNodeTemplateInfo))
253 Записывает в Private::bGIsTemplateRegistryInitialized значение true
```

<a id="sym-346098"></a>

## UE::UAF::FGraphNodeTemplateRegistry::LazyInitialize::__anon4706eda20102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/GraphNodeTemplateRegistry.cpp, строка 53 · function

```
UE::UAF::FGraphNodeTemplateRegistry::LazyInitialize::__anon4706eda20102(const FAssetData& InAssetData, FTopLevelAssetPath& OutClassPath)
```

Лямбда AST · строки 53–70

```
52 Захват лямбды — []
54 Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
55 Если (InAssetData.GetClass() != UBlueprint::StaticClass())
57   Возвращает false
60 Объявляет — FString GeneratedClassPathString;
61 Если (!InAssetData.GetTagValue(FBlueprintTags::GeneratedClassPath, GeneratedClassPathString))
63   Возвращает false
66 Записывает в OutClassPath значение FTopLevelAssetPath(GeneratedClassPathString)
67 Объявляет — TArray<FTopLevelAssetPath> Ancestors;
68 Вызывает AssetRegistry.GetAncestorClassNames(OutClassPath, Ancestors)
69 Возвращает Ancestors.Contains(UUAFGraphNodeTemplate::StaticClass()->GetClassPathName())
```

<a id="sym-346099"></a>

## UE::UAF::FGraphNodeTemplateRegistry::LazyInitialize::__anon4706eda20202

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/GraphNodeTemplateRegistry.cpp, строка 73 · function

```
UE::UAF::FGraphNodeTemplateRegistry::LazyInitialize::__anon4706eda20202(const FAssetData& InAssetData, const FTopLevelAssetPath& InClassPath)
```

Лямбда AST · строки 73–90

```
72 Захват лямбды — []
74 Объявляет — FGraphNodeTemplateInfo GraphNodeTemplateInfo;
75 Записывает в GraphNodeTemplateInfo.ClassPath значение InClassPath
76 Записывает в GraphNodeTemplateInfo.MenuDescription значение InAssetData.GetTagValueRef<FText>(GET_MEMBER_NAME_CHECKED(UUAFGraphNodeTemplate, MenuDescription))
77 Записывает в GraphNodeTemplateInfo.Tooltip значение InAssetData.GetTagValueRef<FText>(GET_MEMBER_NAME_CHECKED(UUAFGraphNodeTemplate, TooltipText))
78 Записывает в GraphNodeTemplateInfo.Category значение InAssetData.GetTagValueRef<FText>(GET_MEMBER_NAME_CHECKED(UUAFGraphNodeTemplate, Category))
79 Объявляет — FString DragDropAssetTypesString = InAssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UUAFGraphNodeTemplate, DragDropAssetTypes));
80 Вызывает DragDropAssetTypesString.TrimCharInline(TEXT('('), nullptr)
81 Вызывает DragDropAssetTypesString.TrimCharInline(TEXT(')'), nullptr)
82 Вызывает UE::String::ParseTokensMultiple(DragDropAssetTypesString, TEXT(","), [&GraphNodeTemplateInfo](FStringView InView) { FString DragDropAssetType(InView); DragDropAssetType.TrimQuotesInline(); GraphNodeTemplateInfo.DragDropAssetTypes.Add(FTopLevelAssetPath(DragDropAssetType)); }, UE::String::EParseTokensOptions::Trim | UE::String::EParseTokensOptions::SkipEmpty)
89 Возвращает GraphNodeTemplateInfo
```

<a id="sym-346100"></a>

## UE::UAF::FGraphNodeTemplateRegistry::LazyInitialize::__anon4706eda20202::__anon4706eda20302

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/GraphNodeTemplateRegistry.cpp, строка 83 · function

```
UE::UAF::FGraphNodeTemplateRegistry::LazyInitialize::__anon4706eda20202::__anon4706eda20302(FStringView InView)
```

Лямбда AST · строки 83–87

```
82 Захват лямбды — [&GraphNodeTemplateInfo]
84 Объявляет — FString DragDropAssetType(InView);
85 Вызывает DragDropAssetType.TrimQuotesInline()
86 Вызывает GraphNodeTemplateInfo.DragDropAssetTypes.Add(FTopLevelAssetPath(DragDropAssetType))
```

<a id="sym-346101"></a>

## UE::UAF::FGraphNodeTemplateRegistry::LazyInitialize::__anon4706eda20402

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/GraphNodeTemplateRegistry.cpp, строка 93 · function

```
UE::UAF::FGraphNodeTemplateRegistry::LazyInitialize::__anon4706eda20402(TConstArrayView<FAssetData> InAssetDataView)
```

Лямбда AST · строки 93–103

```
92 Захват лямбды — [&IsTemplateAsset, &GetTemplateInfoFromAsset]
94 Перебор — for (const FAssetData& AssetData : InAssetDataView)
96   Объявляет — FTopLevelAssetPath ClassPath;
97   Если (IsTemplateAsset(AssetData, ClassPath))
99     Объявляет — FGraphNodeTemplateInfo NewInfo = GetTemplateInfoFromAsset(AssetData, ClassPath);
100     Вызывает Private::GAllTemplates.Add(ClassPath, NewInfo)
```

<a id="sym-346102"></a>

## UE::UAF::FGraphNodeTemplateRegistry::LazyInitialize::__anon4706eda20502

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/GraphNodeTemplateRegistry.cpp, строка 112 · function

```
UE::UAF::FGraphNodeTemplateRegistry::LazyInitialize::__anon4706eda20502(TConstArrayView<FAssetData> InAssetDataView)
```

Лямбда AST · строки 112–121

```
111 Захват лямбды — [&IsTemplateAsset]
113 Перебор — for (const FAssetData& AssetData : InAssetDataView)
115   Объявляет — FTopLevelAssetPath ClassPath;
116   Если (IsTemplateAsset(AssetData, ClassPath))
118     Вызывает Private::GAllTemplates.Remove(ClassPath)
```

<a id="sym-346103"></a>

## UE::UAF::FGraphNodeTemplateRegistry::LazyInitialize::__anon4706eda20602

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/GraphNodeTemplateRegistry.cpp, строка 123 · function

```
UE::UAF::FGraphNodeTemplateRegistry::LazyInitialize::__anon4706eda20602(const FAssetData& InAssetData, const FString& InOldName)
```

Лямбда AST · строки 123–160

```
122 Захват лямбды — [&IsTemplateAsset, &GetTemplateInfoFromAsset]
124 Объявляет — FTopLevelAssetPath ClassPath;
125 Если (IsTemplateAsset(InAssetData, ClassPath))
127   Объявляет — FTopLevelAssetPath OldClassPath(InOldName);
130   Если (FGraphNodeTemplateInfo* OldTemplateInfo = Private::GAllTemplates.Find(OldClassPath))
132     Перебор — for (const FTopLevelAssetPath& AssetType : OldTemplateInfo->DragDropAssetTypes)
134       Объявляет — TArray<FGraphNodeTemplateInfo>& Handlers = Private::GAssetDragDropHandlers.Add(AssetType);
135       Вызывает Handlers.RemoveAll([OldTemplateInfo](const FGraphNodeTemplateInfo& InTemplateInfo) { return InTemplateInfo.ClassPath == OldTemplateInfo->ClassPath; })
143   Вызывает Private::GAllTemplates.Remove(OldClassPath)
145   Объявляет — FGraphNodeTemplateInfo NewInfo = GetTemplateInfoFromAsset(InAssetData, ClassPath);
148   Если (NewInfo.DragDropAssetTypes.Num() > 0)
150     Перебор — for (const FTopLevelAssetPath& AssetType : NewInfo.DragDropAssetTypes)
152       Объявляет — TArray<FGraphNodeTemplateInfo>& Handlers = Private::GAssetDragDropHandlers.Add(AssetType);
153       Вызывает Handlers.Add(NewInfo)
158   Вызывает Private::GAllTemplates.Add(ClassPath, MoveTemp(NewInfo))
```

<a id="sym-346104"></a>

## UE::UAF::FGraphNodeTemplateRegistry::LazyInitialize::__anon4706eda20602::__anon4706eda20702

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/GraphNodeTemplateRegistry.cpp, строка 136 · function

```
UE::UAF::FGraphNodeTemplateRegistry::LazyInitialize::__anon4706eda20602::__anon4706eda20702(const FGraphNodeTemplateInfo& InTemplateInfo)
```

Лямбда AST · строки 136–138

```
135 Захват лямбды — [OldTemplateInfo]
137 Возвращает InTemplateInfo.ClassPath == OldTemplateInfo->ClassPath
```

<a id="sym-346105"></a>

## UE::UAF::FGraphNodeTemplateRegistry::LazyInitialize::__anon4706eda20802

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/GraphNodeTemplateRegistry.cpp, строка 164 · function

```
UE::UAF::FGraphNodeTemplateRegistry::LazyInitialize::__anon4706eda20802(UObject* InObject, const FObjectPostCDOCompiledContext&)
```

Лямбда AST · строки 164–199

```
163 Захват лямбды — [&IsTemplateAsset, &GetTemplateInfoFromAsset]
165 Если (InObject->IsA<UUAFGraphNodeTemplate>() && InObject->GetClass()->ClassGeneratedBy)
167   Объявляет — FAssetData AssetData(InObject->GetClass()->ClassGeneratedBy);
168   Объявляет — FTopLevelAssetPath ClassPath;
169   Если (IsTemplateAsset(AssetData, ClassPath))
172     Если (FGraphNodeTemplateInfo* ExistingTemplateInfo = Private::GAllTemplates.Find(ClassPath))
174       Перебор — for (const FTopLevelAssetPath& AssetType : ExistingTemplateInfo->DragDropAssetTypes)
176         Объявляет — TArray<FGraphNodeTemplateInfo>& Handlers = Private::GAssetDragDropHandlers.Add(AssetType);
177         Вызывает Handlers.RemoveAll([ExistingTemplateInfo](const FGraphNodeTemplateInfo& InTemplateInfo) { return InTemplateInfo.ClassPath == ExistingTemplateInfo->ClassPath; })
184     Объявляет — FGraphNodeTemplateInfo NewInfo = GetTemplateInfoFromAsset(AssetData, ClassPath);
187     Если (NewInfo.DragDropAssetTypes.Num() > 0)
189       Перебор — for (const FTopLevelAssetPath& AssetType : NewInfo.DragDropAssetTypes)
191         Объявляет — TArray<FGraphNodeTemplateInfo>& Handlers = Private::GAssetDragDropHandlers.Add(AssetType);
192         Вызывает Handlers.Add(NewInfo)
196     Вызывает Private::GAllTemplates.Add(ClassPath, MoveTemp(NewInfo))
```

<a id="sym-346106"></a>

## UE::UAF::FGraphNodeTemplateRegistry::LazyInitialize::__anon4706eda20802::__anon4706eda20902

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/GraphNodeTemplateRegistry.cpp, строка 178 · function

```
UE::UAF::FGraphNodeTemplateRegistry::LazyInitialize::__anon4706eda20802::__anon4706eda20902(const FGraphNodeTemplateInfo& InTemplateInfo)
```

Лямбда AST · строки 178–180

```
177 Захват лямбды — [ExistingTemplateInfo]
179 Возвращает InTemplateInfo.ClassPath == ExistingTemplateInfo->ClassPath
```

<a id="sym-346107"></a>

## UE::UAF::FGraphNodeTemplateRegistry::Shutdown

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/GraphNodeTemplateRegistry.cpp, строка 256 · function

```
void UE::UAF::FGraphNodeTemplateRegistry::Shutdown()
```

AST · строки 256–278

```
258 Если (!Private::bGIsTemplateRegistryInitialized)
260   Завершает вызов без значения
263 Если (IAssetRegistry* AssetRegistry = IAssetRegistry::Get())
265   Вызывает AssetRegistry->OnAssetsAdded().Remove(Private::GOnAssetsAddedHandle)
266   Вызывает AssetRegistry->OnAssetsUpdated().Remove(Private::GOnAssetsUpdatedHandle)
267   Вызывает AssetRegistry->OnAssetsRemoved().Remove(Private::GOnAssetsRemovedHandle)
268   Вызывает AssetRegistry->OnAssetRenamed().Remove(Private::GOnAssetRenamedHandle)
271 Вызывает FCoreUObjectDelegates::OnObjectPostCDOCompiled.Remove(Private::GOnObjectPostCDOCompiledHandle)
273 Вызывает Private::GAllTemplates.Empty()
274 Вызывает Private::GAssetDragDropHandlers.Empty()
275 Вызывает Private::GVariableDragDropHandlers.Empty()
277 Записывает в Private::bGIsTemplateRegistryInitialized значение false
```

<a id="sym-346108"></a>

## UE::UAF::FGraphNodeTemplateRegistry::GetAllTemplates

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/GraphNodeTemplateRegistry.cpp, строка 280 · function

```
const TMap<FTopLevelAssetPath,FGraphNodeTemplateInfo> & UE::UAF::FGraphNodeTemplateRegistry::GetAllTemplates()
```

Границы Ctags · строки 280–284

```
282 Вызывает LazyInitialize()
283 Возвращает Private::GAllTemplates
```

<a id="sym-346109"></a>

## UE::UAF::FGraphNodeTemplateRegistry::GetDragDropHandlersForAsset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/GraphNodeTemplateRegistry.cpp, строка 286 · function

```
TConstArrayView<FGraphNodeTemplateInfo> UE::UAF::FGraphNodeTemplateRegistry::GetDragDropHandlersForAsset(const FAssetData & InAssetData)
```

AST · строки 286–294

```
288 Вызывает LazyInitialize()
289 Если (TArray<FGraphNodeTemplateInfo>* FoundHandlers = Private::GAssetDragDropHandlers.Find(InAssetData.AssetClassPath))
291   Возвращает *FoundHandlers
293 Возвращает TConstArrayView<FGraphNodeTemplateInfo>()
```

<a id="sym-346110"></a>

## UE::UAF::FGraphNodeTemplateRegistry::GetDragDropHandlersForVariable

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/GraphNodeTemplateRegistry.cpp, строка 296 · function

```
TConstArrayView<FGraphNodeTemplateInfo> UE::UAF::FGraphNodeTemplateRegistry::GetDragDropHandlersForVariable(const FAnimNextParamType & InVariableType)
```

AST · строки 296–304

```
298 Вызывает LazyInitialize()
299 Если (TArray<FGraphNodeTemplateInfo>* FoundHandlers = Private::GVariableDragDropHandlers.Find(InVariableType))
301   Возвращает *FoundHandlers
303 Возвращает TConstArrayView<FGraphNodeTemplateInfo>()
```

<a id="sym-346111"></a>

## UUAFGraphNodeTemplate::UUAFGraphNodeTemplate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/UAFGraphNodeTemplate.cpp, строка 15 · function

```
UUAFGraphNodeTemplate::UUAFGraphNodeTemplate()
```

AST · строки 15–22

```
17 Записывает в Title значение GetClass()->GetDisplayNameText()
18 Записывает в TooltipText значение GetClass()->GetDisplayNameText()
19 Записывает в Category значение LOCTEXT("DefaultCategory", "UAF")
20 Записывает в MenuDescription значение GetClass()->GetDisplayNameText()
21 Записывает в Icon значение *FUAFAnimGraphUncookedOnlyStyle::Get().GetBrush(TEXT("NodeTemplate.DefaultIcon"))
```

<a id="sym-346112"></a>

## UUAFGraphNodeTemplate::ConfigureNewNode_Implementation

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/UAFGraphNodeTemplate.cpp, строка 24 · function

```
bool UUAFGraphNodeTemplate::ConfigureNewNode_Implementation(UAnimNextController * Controller,URigVMUnitNode * Node) const
```

AST · строки 24–52

```
26 Вызывает Controller->OpenUndoBracket(LOCTEXT("AddDefaultTraits", "Add Template Traits").ToString())
28 Объявляет — int32 TraitIndex = 0;
29 Перебор — for (const TInstancedStruct<FAnimNextTraitSharedData>& Trait : Traits)
31   Объявляет — FName NewTraitName = Controller->AddTraitStruct(Node, Trait, TraitIndex++, true, true);
32   Если (NewTraitName == NAME_None)
34     Вызывает Controller->CancelUndoBracket()
35     Возвращает false
39 Объявляет — FRigVMNodeLayout Layout = GetNodeLayout();
40 Если (Layout.IsValid())
42   Вызывает Controller->SetNodeLayout(Node->GetFName(), Layout, true, true)
44 Иначе
46   Вызывает Controller->SetNodeLayout(Node->GetFName(), GetDefaultCategoryLayout(), true, true)
49 Вызывает Controller->CloseUndoBracket()
51 Возвращает true
```

<a id="sym-346113"></a>

## UUAFGraphNodeTemplate::HandleAssetDropped_Implementation

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/UAFGraphNodeTemplate.cpp, строка 54 · function

```
void UUAFGraphNodeTemplate::HandleAssetDropped_Implementation(UAnimNextController * Controller,URigVMUnitNode * Node,UObject * Asset) const
```

AST · строки 54–76

```
56 Вызывает Controller->OpenUndoBracket(LOCTEXT("ConfigureNodeOnDrop", "Configure Node On Drop").ToString())
58 Объявляет — TArray<URigVMPin*> Pins = Node->GetAllPinsRecursively();
59 Перебор — for (URigVMPin* Pin : Pins)
61   Если (Pin->HasMetaData(TEXT("FactorySource")))
63     Если (Pin->IsArray())
65       Вызывает Controller->InsertArrayPin(Pin->GetPinPath(), INDEX_NONE, Asset->GetPathName(), true)
67     Иначе
69       Вызывает Controller->SetPinDefaultValue(Pin, Asset->GetPathName(), true, true, true, true)
71     Выходит из ближайшего цикла или switch — break;
75 Вызывает Controller->CloseUndoBracket()
```

<a id="sym-346114"></a>

## UUAFGraphNodeTemplate::HandleVariableDropped_Implementation

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/UAFGraphNodeTemplate.cpp, строка 78 · function

```
void UUAFGraphNodeTemplate::HandleVariableDropped_Implementation(UAnimNextController * Controller,URigVMUnitNode * Node,FAnimNextVariableReference Variable) const
```

AST · строки 78–80

```
79 Пустое тело функции.
```

<a id="sym-346115"></a>

## UUAFGraphNodeTemplate::GetDefaultCategoryLayout

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/UAFGraphNodeTemplate.cpp, строка 82 · function

```
FRigVMNodeLayout UUAFGraphNodeTemplate::GetDefaultCategoryLayout() const
```

AST · строки 82–120

```
84 Объявляет — FRigVMNodeLayout Layout;
85 Объявляет — TMap<FString, FString> DisplayNames;
86 Объявляет — TMap<FString, int32> PinIndexInCategory;
87 Объявляет — FRigVMPinCategory NewCategory;
88 Записывает в NewCategory.Path значение FRigVMPinCategory::GetDefaultCategoryName()
89 Перебор — for (const TInstancedStruct<FAnimNextTraitSharedData>& Trait : Traits)
91   Если (const UScriptStruct* Struct = Trait.GetScriptStruct())
93     Объявляет — int32 PinIndex = 0;
94     Цикл — for (TFieldIterator<FProperty> It(Struct); It; ++It, ++PinIndex)
96       Если (!It->HasMetaData("PinHiddenByDefault") && !It->HasMetaData("Hidden"))
99         Объявляет — TStringBuilder<128> PinPathBuilder;
100         Вызывает PinPathBuilder.Append(Struct->GetName())
101         Вызывает PinPathBuilder.AppendChar(TEXT('.'))
102         Вызывает PinPathBuilder.Append(It->GetName())
103         Объявляет — FString PinPath = PinPathBuilder.ToString();
104         Вызывает NewCategory.Elements.Add(PinPath)
105         Вызывает DisplayNames.Add(PinPath, It->GetDisplayNameText().ToString())
106         Вызывает PinIndexInCategory.Add(PinPath, PinIndex)
112 Если (NewCategory.Elements.Num() > 0)
114   Вызывает Layout.Categories.Add(MoveTemp(NewCategory))
115   Записывает в Layout.PinIndexInCategory значение MoveTemp(PinIndexInCategory)
116   Записывает в Layout.DisplayNames значение MoveTemp(DisplayNames)
119 Возвращает Layout
```

<a id="sym-346116"></a>

## UUAFGraphNodeTemplate::GetPerTraitCategoriesLayout

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/UAFGraphNodeTemplate.cpp, строка 122 · function

```
FRigVMNodeLayout UUAFGraphNodeTemplate::GetPerTraitCategoriesLayout() const
```

AST · строки 122–162

```
124 Объявляет — FRigVMNodeLayout Layout;
126 Перебор — for (const TInstancedStruct<FAnimNextTraitSharedData>& Trait : Traits)
128   Если (const UScriptStruct* Struct = Trait.GetScriptStruct())
130     Объявляет — TMap<FString, FString> DisplayNames;
131     Объявляет — TMap<FString, int32> PinIndexInCategory;
132     Объявляет — FRigVMPinCategory NewCategory;
133     Записывает в NewCategory.Path значение Struct->GetDisplayNameText().ToString()
135     Объявляет — int32 PinIndex = 0;
136     Цикл — for (TFieldIterator<FProperty> It(Struct); It; ++It, ++PinIndex)
138       Если (!It->HasMetaData("PinHiddenByDefault") && !It->HasMetaData("Hidden"))
141         Объявляет — TStringBuilder<128> PinPathBuilder;
142         Вызывает PinPathBuilder.Append(Struct->GetName())
143         Вызывает PinPathBuilder.AppendChar(TEXT('.'))
144         Вызывает PinPathBuilder.Append(It->GetName())
145         Объявляет — FString PinPath = PinPathBuilder.ToString();
146         Вызывает NewCategory.Elements.Add(PinPath)
147         Вызывает DisplayNames.Add(PinPath, It->GetDisplayNameText().ToString())
148         Вызывает PinIndexInCategory.Add(PinPath, PinIndex)
152     Если (NewCategory.Elements.Num() > 0)
154       Вызывает Layout.Categories.Add(MoveTemp(NewCategory))
155       Записывает в Layout.PinIndexInCategory значение MoveTemp(PinIndexInCategory)
156       Записывает в Layout.DisplayNames значение MoveTemp(DisplayNames)
161 Возвращает Layout
```

<a id="sym-346117"></a>

## UUAFGraphNodeTemplate::AddDefaultTraitPinsToLayout

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/UAFGraphNodeTemplate.cpp, строка 164 · function

```
void UUAFGraphNodeTemplate::AddDefaultTraitPinsToLayout(const UScriptStruct * InStruct,FRigVMNodeLayout & InOutLayout)
```

AST · строки 164–199

```
166 Если (!InStruct->IsChildOf<FAnimNextTraitSharedData>())
168   Завершает вызов без значения
171 Объявляет — TMap<FString, FString> DisplayNames;
172 Объявляет — TMap<FString, int32> PinIndexInCategory;
173 Объявляет — FRigVMPinCategory NewCategory;
174 Записывает в NewCategory.Path значение InStruct->GetDisplayNameText().ToString()
176 Объявляет — int32 PinIndex = 0;
177 Цикл — for (TFieldIterator<FProperty> It(InStruct); It; ++It, ++PinIndex)
179   Если (!It->HasMetaData("PinHiddenByDefault") && !It->HasMetaData("Hidden"))
182     Объявляет — TStringBuilder<128> PinPathBuilder;
183     Вызывает PinPathBuilder.Append(InStruct->GetName())
184     Вызывает PinPathBuilder.AppendChar(TEXT('.'))
185     Вызывает PinPathBuilder.Append(It->GetName())
186     Объявляет — FString PinPath = PinPathBuilder.ToString();
187     Вызывает NewCategory.Elements.Add(PinPath)
188     Вызывает DisplayNames.Add(PinPath, It->GetDisplayNameText().ToString())
189     Вызывает PinIndexInCategory.Add(PinPath, PinIndex)
193 Если (NewCategory.Elements.Num() > 0)
195   Вызывает InOutLayout.Categories.Add(MoveTemp(NewCategory))
196   Вызывает InOutLayout.PinIndexInCategory.Append(PinIndexInCategory)
197   Вызывает InOutLayout.DisplayNames.Append(DisplayNames)
```

<a id="sym-346118"></a>

## UUAFGraphNodeTemplate::SetDisplayNameForPinInLayout

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/UAFGraphNodeTemplate.cpp, строка 201 · function

```
void UUAFGraphNodeTemplate::SetDisplayNameForPinInLayout(FString PinPath,FString PinDisplayName,FRigVMNodeLayout & Layout)
```

Передаёт управление Layout.DisplayNames.Add с аргументами PinPath, PinDisplayName. Сам вызов записан как отдельная инструкция.

AST · строки 201–204

```
203 Вызывает Layout.DisplayNames.Add(PinPath, PinDisplayName)
```

<a id="sym-346119"></a>

## UUAFGraphNodeTemplate::SetCategoryForPinsInLayout

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/UAFGraphNodeTemplate.cpp, строка 206 · function

```
void UUAFGraphNodeTemplate::SetCategoryForPinsInLayout(const TArray<FString> & PinPaths,FString CategoryPath,FRigVMNodeLayout & Layout,bool bExpandedByDefault)
```

AST · строки 206–247

```
208 Объявляет — bool bNewCategory = true;
209 Перебор — for (FRigVMPinCategory& Category : Layout.Categories)
211   Если (Category.Path != CategoryPath)
214     Перебор — for (const FString& PinPath : PinPaths)
216       Вызывает Category.Elements.RemoveAll([&PinPath](const FString& InPinPath) { return InPinPath == PinPath; })
222   Иначе
224     Записывает в bNewCategory значение false
225     Записывает в Category.bExpandedByDefault значение bExpandedByDefault
228     Перебор — for (const FString& PinPath : PinPaths)
230       Вызывает Category.Elements.AddUnique(PinPath)
235 Если (bNewCategory)
237   Объявляет — FRigVMPinCategory& NewCategory = Layout.Categories.AddDefaulted_GetRef();
238   Записывает в NewCategory.Path значение CategoryPath
239   Записывает в NewCategory.bExpandedByDefault значение bExpandedByDefault
242   Перебор — for (const FString& PinPath : PinPaths)
244     Вызывает NewCategory.Elements.AddUnique(PinPath)
```

<a id="sym-346120"></a>

## UUAFGraphNodeTemplate::SetCategoryForPinsInLayout::__anon26c330450102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/UAFGraphNodeTemplate.cpp, строка 217 · function

```
UUAFGraphNodeTemplate::SetCategoryForPinsInLayout::__anon26c330450102(const FString& InPinPath)
```

Лямбда AST · строки 217–219

```
216 Захват лямбды — [&PinPath]
218 Возвращает InPinPath == PinPath
```

<a id="sym-346121"></a>

## UUAFGraphNodeTemplate::CreateNewNode

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/UAFGraphNodeTemplate.cpp, строка 249 · function

```
URigVMUnitNode * UUAFGraphNodeTemplate::CreateNewNode(UAnimNextController * Controller,const FVector2D & InLocation) const
```

AST · строки 249–268

```
251 Объявляет — UAnimNextTraitStackUnitNode* TraitStackNode = Cast<UAnimNextTraitStackUnitNode>(Controller->AddUnitNodeOfClass(FRigUnit_AnimNextTraitStack::StaticStruct()->GetPathName(), UAnimNextTraitStackUnitNode::StaticClass()->GetPathName(), FRigVMStruct::ExecuteName, InLocation, GetName(), true, true));
252 Если (TraitStackNode == nullptr)
254   Вызывает Controller->CancelUndoBracket()
255   Возвращает nullptr
258 Записывает в TraitStackNode->Template значение GetClass()
259 Вызывает Controller->SetNodeTitle(TraitStackNode, TraitStackNode->GetDefaultNodeTitle(), true, true, true)
260 Вызывает Controller->SetNodeColor(TraitStackNode, TraitStackNode->GetDefaultNodeColor(), true, true, true)
263 Объявляет — FEditorScriptExecutionGuard AllowScripts;
264 Вызывает ConfigureNewNode(Controller, TraitStackNode)
267 Возвращает TraitStackNode
```

<a id="sym-346122"></a>

## UUAFGraphNodeTemplate::InitializeTemplateFromNode

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/UAFGraphNodeTemplate.cpp, строка 270 · function

```
void UUAFGraphNodeTemplate::InitializeTemplateFromNode(const UAnimNextTraitStackUnitNode * InNode)
```

AST · строки 270–303

```
272 Записывает в Title значение FText::FromString(InNode->GetNodeTitleRaw())
273 Записывает в SubTitle значение FText::FromString(InNode->GetNodeSubTitle())
274 Записывает в TooltipText значение InNode->GetToolTipText()
275 Записывает в Icon значение *InNode->GetDefaultNodeIconBrush()
276 Записывает в Color значение InNode->GetNodeColor()
277 Перебор — for (URigVMPin* TraitPin : InNode->GetTraitPins())
279   Объявляет — TSharedPtr<FStructOnScope> TraitScope = TraitPin->GetTraitInstance();
280   Если (!TraitScope.IsValid())
282     Переходит к следующей итерации — continue;
284   Объявляет — const FRigVMTrait* VMTrait = (FRigVMTrait*)TraitScope->GetStructMemory();
285   Объявляет — const UScriptStruct* TraitStruct = VMTrait->GetTraitSharedDataStruct();
286   Если (TraitStruct == nullptr)
288     Переходит к следующей итерации — continue;
290   Объявляет — TInstancedStruct<FAnimNextTraitSharedData> NewTrait;
291   Вызывает NewTrait.InitializeAsScriptStruct(TraitStruct)
292   Вызывает Traits.Add(MoveTemp(NewTrait))
294 Записывает в NodeLayout значение InNode->GetNodeLayout()
296 Если (InNode->Template)
298   Объявляет — UUAFGraphNodeTemplate* CDO = InNode->Template->GetDefaultObject<UUAFGraphNodeTemplate>();
299   Записывает в Category значение CDO->Category
300   Записывает в MenuDescription значение CDO->MenuDescription
301   Записывает в DragDropAssetTypes значение CDO->DragDropAssetTypes
```

<a id="sym-346123"></a>

## UUAFGraphNodeTemplate::RefreshNodeFromTemplate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/UAFGraphNodeTemplate.cpp, строка 305 · function

```
void UUAFGraphNodeTemplate::RefreshNodeFromTemplate(UAnimNextController * InController,UAnimNextTraitStackUnitNode * InNode) const
```

AST · строки 305–356

```
307 Вызывает InNode->Modify()
309 Записывает в InNode->Template значение GetClass()
311 Вызывает InController->OpenUndoBracket(TEXT("Refresh Node From Template"))
313 Вызывает InController->SetNodeTitle(InNode, InNode->GetDefaultNodeTitle(), true, true, true)
314 Вызывает InController->SetNodeColor(InNode, InNode->GetDefaultNodeColor(), true, true, true)
317 Объявляет — TMap<FString, FString> PinLinks;
320 Перебор — for (URigVMPin* TraitPin : InNode->GetTraitPins())
323   Перебор — for (URigVMPin* SubPin : TraitPin->GetAllSubPinsRecursively())
325     Если (SubPin->GetDirection() == ERigVMPinDirection::Input)
327       Перебор — for (URigVMLink* Link : SubPin->GetLinks())
329         Вызывает PinLinks.Add(Link->GetTargetPin()->GetPinPath(), Link->GetSourcePin()->GetPinPath())
334   Вызывает InController->RemoveTrait(InNode, TraitPin->GetFName(), true)
338 Объявляет — int32 TraitIndex = 0;
339 Перебор — for (const TInstancedStruct<FAnimNextTraitSharedData>& Trait : Traits)
341   Вызывает InController->AddTraitStruct(InNode, Trait, TraitIndex++, true, true)
345 Если (PinLinks.Num() > 0)
347   Перебор — for (const TPair<FString, FString>& LinkPair : PinLinks)
349     Вызывает InController->AddLink(LinkPair.Value, LinkPair.Key, true, true)
353 Вызывает InController->SetNodeLayout(InNode->GetFName(), NodeLayout, true, true)
355 Вызывает InController->CloseUndoBracket()
```

<a id="sym-346124"></a>

## UUAFGraphNodeTemplate_BlendByBool::UUAFGraphNodeTemplate_BlendByBool

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/UAFGraphNodeTemplate_BlendByBool.h, строка 20 · function

```
UUAFGraphNodeTemplate_BlendByBool::UUAFGraphNodeTemplate_BlendByBool()
```

AST · строки 20–43

```
22 Записывает в Title значение LOCTEXT("BlendByBoolTitle", "Blend By Bool")
23 Записывает в TooltipText значение LOCTEXT("BlendByBoolTooltip", "Smoothly blends two input poses based on a bool input")
24 Записывает в Category значение LOCTEXT("BlendByBoolCategory", "UAF")
25 Записывает в MenuDescription значение LOCTEXT("BlendByBoolMenuDesc", "Blend By Bool")
26 Записывает в Color значение UE::UAF::UncookedOnly::FGraphNodeColors::Blends
27 Записывает в Traits значение { TInstancedStruct<FAnimNextBlendByBoolTraitSharedData>::Make(), TInstancedStruct<FAnimNextBlendSmootherTraitSharedData>::Make() }
32 Вызывает SetCategoryForPinsInLayout( { GET_PIN_PATH_STRING_CHECKED(FAnimNextBlendByBoolTraitSharedData, TrueChild), GET_PIN_PATH_STRING_CHECKED(FAnimNextBlendByBoolTraitSharedData, FalseChild), GET_PIN_PATH_STRING_CHECKED(FAnimNextBlendByBoolTraitSharedData, bCondition), }, FRigVMPinCategory::GetDefaultCategoryName(), NodeLayout, true)
41 Вызывает SetDisplayNameForPinInLayout(GET_PIN_PATH_STRING_CHECKED(FAnimNextBlendByBoolTraitSharedData, TrueChild), TEXT("True"), NodeLayout)
42 Вызывает SetDisplayNameForPinInLayout(GET_PIN_PATH_STRING_CHECKED(FAnimNextBlendByBoolTraitSharedData, FalseChild), TEXT("False"), NodeLayout)
```

<a id="sym-346125"></a>

## UUAFGraphNodeTemplate_BlendSpacePlayer::UUAFGraphNodeTemplate_BlendSpacePlayer

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/UAFGraphNodeTemplate_BlendSpacePlayer.h, строка 20 · function

```
UUAFGraphNodeTemplate_BlendSpacePlayer::UUAFGraphNodeTemplate_BlendSpacePlayer()
```

AST · строки 20–42

```
22 Записывает в Title значение LOCTEXT("BlendSpacePlayerTitle", "Blend Space Player")
23 Записывает в TooltipText значение LOCTEXT("BlendSpacePlayerTooltip", "Plays a Blend Space")
24 Записывает в Category значение LOCTEXT("BlendSpacePlayerCategory", "UAF")
25 Записывает в MenuDescription значение LOCTEXT("BlendSpacePlayerMenuDesc", "Blend Space Player")
26 Записывает в Color значение FLinearColor(FColor(255, 168, 111))
27 Записывает в Icon значение *FSlateIconFinder::FindIconForClass(UBlendSpace::StaticClass()).GetIcon()
28 Записывает в Traits значение { TInstancedStruct<UE::UAF::FBlendSpacePlayerData>::Make() }
32 Вызывает DragDropAssetTypes.Add(UBlendSpace::StaticClass())
33 Вызывает SetCategoryForPinsInLayout( { GET_PIN_PATH_STRING_CHECKED(FAnimNextBlendSpacePlayerTraitSharedData, BlendSpace), GET_PIN_PATH_STRING_CHECKED(FAnimNextBlendSpacePlayerTraitSharedData, XAxisSamplePoint), GET_PIN_PATH_STRING_CHECKED(FAnimNextBlendSpacePlayerTraitSharedData, YAxisSamplePoint), }, FRigVMPinCategory::GetDefaultCategoryName(), NodeLayout, true)
```

<a id="sym-346126"></a>

## UUAFGraphNodeTemplate_BlendSpacePlayer::HandleAssetDropped_Implementation

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/UAFGraphNodeTemplate_BlendSpacePlayer.h, строка 44 · function

```
void UUAFGraphNodeTemplate_BlendSpacePlayer::HandleAssetDropped_Implementation(UAnimNextController * Controller,URigVMUnitNode * Node,UObject * Asset) const
```

AST · строки 44–67

```
46 Вызывает Super::HandleAssetDropped_Implementation(Controller, Node, Asset)
48 Объявляет — const bool bSetupUndoRedo = !GIsTransacting;
49 Если (Asset)
51   Если (bSetupUndoRedo)
53     Вызывает Controller->OpenUndoBracket(LOCTEXT("ConfigureNodeOnDrop", "Configure Node On Drop").ToString())
56   Вызывает Controller->SetNodeTitle(Node, FText::Format(LOCTEXT("NodeTitleFormat", "Play {0}"), FText::FromString(Asset->GetName())).ToString(), bSetupUndoRedo, true, true)
59   Объявляет — UBlendSpace* BlendSpace = CastChecked<UBlendSpace>(Asset);
60   Вызывает Controller->SetPinDefaultValue(TEXT("AnimNextBlendSpacePlayerTraitSharedData.bLoop"), LexToString(BlendSpace->bLoop), true, bSetupUndoRedo, true, true, true)
62   Если (bSetupUndoRedo)
64     Вызывает Controller->CloseUndoBracket()
```

<a id="sym-346127"></a>

## UUAFGraphNodeTemplate_BlendSpacePlayer::HandlePinDefaultValueChanged_Implementation

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/UAFGraphNodeTemplate_BlendSpacePlayer.h, строка 69 · function

```
void UUAFGraphNodeTemplate_BlendSpacePlayer::HandlePinDefaultValueChanged_Implementation(UAnimNextController * Controller,URigVMPin * Pin) const
```

AST · строки 69–89

```
71 Вызывает Super::HandlePinDefaultValueChanged_Implementation(Controller, Pin)
73 Объявляет — const bool bSetupUndoRedo = !GIsTransacting;
74 Если (Pin->GetFName() == GET_MEMBER_NAME_CHECKED(UE::UAF::FBlendSpacePlayerData, BlendSpace))
76   Если (bSetupUndoRedo)
78     Вызывает Controller->OpenUndoBracket(LOCTEXT("SetNodeTitle", "Set Node Title").ToString())
81   Объявляет — FSoftObjectPath Path(Pin->GetDefaultValue());
82   Вызывает Controller->SetNodeTitle(Pin->GetNode(), FText::Format(LOCTEXT("NodeTitleFormat", "Play {0}"), FText::FromString(Path.GetAssetName())).ToString(), bSetupUndoRedo, true, true)
84   Если (bSetupUndoRedo)
86     Вызывает Controller->CloseUndoBracket()
```

<a id="sym-346128"></a>

## UUAFGraphNodeTemplate_BlendSpacePlayer::HandleAssetRenamed_Implementation

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/UAFGraphNodeTemplate_BlendSpacePlayer.h, строка 91 · function

```
void UUAFGraphNodeTemplate_BlendSpacePlayer::HandleAssetRenamed_Implementation(UAnimNextController * Controller,URigVMNode * Node,const FAssetData & AssetData,const FString & OldName) const
```

AST · строки 91–110

```
93 Вызывает Super::HandleAssetRenamed_Implementation(Controller, Node, AssetData, OldName)
96 Объявляет — UObject* Object = AssetData.FastGetAsset();
97 Если (Object == nullptr)
99   Завершает вызов без значения
104 Объявляет — URigVMPin* Pin = Node->FindPin(GET_PIN_PATH_STRING_CHECKED(FAnimNextBlendSpacePlayerTraitSharedData, BlendSpace));
105 Если (Pin && Object == Pin->GetDefaultValueObject())
107   Объявляет — FSoftObjectPath Path(Object);
108   Вызывает Controller->SetNodeTitle(Node, FText::Format(LOCTEXT("NodeTitleFormat", "Play {0}"), FText::FromString(Path.GetAssetName())).ToString(), false, true, true)
```

<a id="sym-346129"></a>

## UUAFGraphNodeTemplate_InjectionSite::UUAFGraphNodeTemplate_InjectionSite

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/UAFGraphNodeTemplate_InjectionSite.h, строка 20 · function

```
UUAFGraphNodeTemplate_InjectionSite::UUAFGraphNodeTemplate_InjectionSite()
```

AST · строки 20–41

```
22 Записывает в Title значение LOCTEXT("InjectionSiteTitle", "Injection Site")
23 Записывает в TooltipText значение LOCTEXT("InjectionSiteTooltip", "Allows external animation logic and content to be inserted into an animation graph")
24 Записывает в Category значение LOCTEXT("InjectionSiteCategory", "UAF")
25 Записывает в MenuDescription значение LOCTEXT("InjectionSiteMenuDesc", "Injection Site")
26 Записывает в Color значение Color = UE::UAF::UncookedOnly::FGraphNodeColors::SubGraphs
27 Записывает в Traits значение { TInstancedStruct<UE::UAF::FBlendStackCoreTraitData>::Make(), TInstancedStruct<UE::UAF::FBlendSmootherCoreData>::Make(), TInstancedStruct<UE::UAF::FInjectionSiteTraitData>::Make() }
33 Вызывает SetCategoryForPinsInLayout( { GET_PIN_PATH_STRING_CHECKED(FAnimNextInjectionSiteTraitSharedData, Source), GET_PIN_PATH_STRING_CHECKED(FAnimNextInjectionSiteTraitSharedData, Graph), }, FRigVMPinCategory::GetDefaultCategoryName(), NodeLayout, true)
```

<a id="sym-346130"></a>

## UUAFGraphNodeTemplate_InlineSubGraph::UUAFGraphNodeTemplate_InlineSubGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/UAFGraphNodeTemplate_InlineSubGraph.h, строка 21 · function

```
UUAFGraphNodeTemplate_InlineSubGraph::UUAFGraphNodeTemplate_InlineSubGraph()
```

AST · строки 21–42

```
23 Записывает в Title значение LOCTEXT("InlineSubGraphTitle", "Inline SubGraph")
24 Записывает в TooltipText значение LOCTEXT("InlineSubGraphTooltip", "Hosts an inner sub-graph and wires child nodes from this graph into the inner sub-graph's inputs")
25 Записывает в Category значение LOCTEXT("InlineSubGraphCategory", "UAF")
26 Записывает в MenuDescription значение LOCTEXT("InlineSubGraphMenuDesc", "Inline SubGraph")
27 Записывает в Color значение UE::UAF::UncookedOnly::FGraphNodeColors::SubGraphs
28 Записывает в Icon значение *FSlateIconFinder::FindIconForClass(UUAFAnimGraph::StaticClass()).GetIcon()
29 Записывает в Traits значение { TInstancedStruct<FUAFInlineSubGraphTraitSharedData>::Make() }
33 Вызывает DragDropAssetTypes.Add(UUAFAnimGraph::StaticClass())
34 Вызывает SetCategoryForPinsInLayout( { GET_PIN_PATH_STRING_CHECKED(FUAFInlineSubGraphTraitSharedData, Graph), GET_PIN_PATH_STRING_CHECKED(FUAFInlineSubGraphTraitSharedData, Inputs), }, FRigVMPinCategory::GetDefaultCategoryName(), NodeLayout, true)
```

<a id="sym-346131"></a>

## UUAFGraphNodeTemplate_InlineSubGraph::HandleAssetDropped_Implementation

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/UAFGraphNodeTemplate_InlineSubGraph.h, строка 44 · function

```
void UUAFGraphNodeTemplate_InlineSubGraph::HandleAssetDropped_Implementation(UAnimNextController * Controller,URigVMUnitNode * Node,UObject * Asset) const
```

AST · строки 44–65

```
46 Объявляет — const bool bSetupUndoRedo = !GIsTransacting;
47 Если (Asset)
49   Если (bSetupUndoRedo)
51     Вызывает Controller->OpenUndoBracket(LOCTEXT("ConfigureNodeOnDrop", "Configure Node On Drop").ToString())
54   Вызывает Controller->SetPinDefaultValue( GET_PIN_PATH_STRING_CHECKED(FUAFInlineSubGraphTraitSharedData, Graph), Asset->GetPathName(), true, bSetupUndoRedo, true, true, true)
58   Вызывает Controller->SetNodeTitle(Node, FText::Format(LOCTEXT("NodeTitleFormat", "Run {0}"), FText::FromString(Asset->GetName())).ToString(), bSetupUndoRedo, true, true)
60   Если (bSetupUndoRedo)
62     Вызывает Controller->CloseUndoBracket()
```

<a id="sym-346132"></a>

## UUAFGraphNodeTemplate_InlineSubGraph::HandlePinDefaultValueChanged_Implementation

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/UAFGraphNodeTemplate_InlineSubGraph.h, строка 67 · function

```
void UUAFGraphNodeTemplate_InlineSubGraph::HandlePinDefaultValueChanged_Implementation(UAnimNextController * Controller,URigVMPin * Pin) const
```

AST · строки 67–87

```
69 Вызывает Super::HandlePinDefaultValueChanged_Implementation(Controller, Pin)
71 Объявляет — const bool bSetupUndoRedo = !GIsTransacting;
72 Если (Pin->GetFName() == GET_MEMBER_NAME_CHECKED(FUAFInlineSubGraphTraitSharedData, Graph))
74   Если (bSetupUndoRedo)
76     Вызывает Controller->OpenUndoBracket(LOCTEXT("SetNodeTitle", "Set Node Title").ToString())
79   Объявляет — FSoftObjectPath Path(Pin->GetDefaultValue());
80   Вызывает Controller->SetNodeTitle(Pin->GetNode(), FText::Format(LOCTEXT("NodeTitleFormat", "Run {0}"), FText::FromString(Path.GetAssetName())).ToString(), bSetupUndoRedo, true, true)
82   Если (bSetupUndoRedo)
84     Вызывает Controller->CloseUndoBracket()
```

<a id="sym-346133"></a>

## UUAFGraphNodeTemplate_InlineSubGraph::HandleAssetRenamed_Implementation

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/UAFGraphNodeTemplate_InlineSubGraph.h, строка 89 · function

```
void UUAFGraphNodeTemplate_InlineSubGraph::HandleAssetRenamed_Implementation(UAnimNextController * Controller,URigVMNode * Node,const FAssetData & AssetData,const FString & OldName) const
```

AST · строки 89–108

```
91 Вызывает Super::HandleAssetRenamed_Implementation(Controller, Node, AssetData, OldName)
94 Объявляет — UObject* Object = AssetData.FastGetAsset();
95 Если (Object == nullptr)
97   Завершает вызов без значения
102 Объявляет — URigVMPin* Pin = Node->FindPin(GET_PIN_PATH_STRING_CHECKED(FUAFInlineSubGraphTraitSharedData, Graph));
103 Если (Pin && Object == Pin->GetDefaultValueObject())
105   Объявляет — FSoftObjectPath Path(Object);
106   Вызывает Controller->SetNodeTitle(Node, FText::Format(LOCTEXT("NodeTitleFormat", "Run {0}"), FText::FromString(Path.GetAssetName())).ToString(), false, true, true)
```

<a id="sym-346134"></a>

## UUAFGraphNodeTemplate_InputValue::UUAFGraphNodeTemplate_InputValue

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/UAFGraphNodeTemplate_InputPose.h, строка 20 · function

```
UUAFGraphNodeTemplate_InputValue::UUAFGraphNodeTemplate_InputValue()
```

AST · строки 20–39

```
22 Записывает в Title значение LOCTEXT("InputValueTitle", "Input Value")
23 Записывает в TooltipText значение LOCTEXT("InputValueTooltip", "An input value bundle from an external source")
24 Записывает в Category значение LOCTEXT("InputValueCategory", "UAF")
25 Записывает в MenuDescription значение LOCTEXT("InputValueMenuDesc", "Input Value")
26 Записывает в Color значение FLinearColor(FColor(80, 10, 123))
27 Записывает в Traits значение { TInstancedStruct<FUAFInputValueTraitSharedData>::Make() }
31 Вызывает DragDropVariableTypes.Add(FAnimNextParamType::GetType<FUAFValueBundle>())
32 Вызывает SetCategoryForPinsInLayout( { GET_PIN_PATH_STRING_CHECKED(FUAFInputValueTraitSharedData, Input), }, FRigVMPinCategory::GetDefaultCategoryName(), NodeLayout, true)
```

<a id="sym-346135"></a>

## UUAFGraphNodeTemplate_InputValue::HandleVariableDropped_Implementation

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/UAFGraphNodeTemplate_InputPose.h, строка 41 · function

```
void UUAFGraphNodeTemplate_InputValue::HandleVariableDropped_Implementation(UAnimNextController * Controller,URigVMUnitNode * Node,FAnimNextVariableReference Variable) const
```

AST · строки 41–61

```
43 Если (Variable.IsNone())
45   Завершает вызов без значения
48 Вызывает Controller->OpenUndoBracket(LOCTEXT("ConfigureNodeOnDrop", "Configure Node On Drop").ToString())
50 Объявляет — URigVMPin* Pin = Node->FindPin(TEXT("UAFInputValueTraitSharedData.Input"));
51 Если (ensure(Pin))
53   Объявляет — FString DefaultValue;
54   Вызывает FAnimNextVariableReference::StaticStruct()->ExportText(DefaultValue, &Variable, nullptr, nullptr, PPF_None, nullptr)
55   Вызывает Controller->SetPinDefaultValue(Pin, DefaultValue, true, true, true, true)
57   Вызывает Controller->SetNodeTitle(Node, FText::Format(LOCTEXT("NodeTitleFormat", "Input Value: {0}"), FText::FromName(Variable.GetName())).ToString(), true, true, true)
60 Вызывает Controller->CloseUndoBracket()
```

<a id="sym-346136"></a>

## UUAFGraphNodeTemplate_InputValue::HandlePinDefaultValueChanged_Implementation

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/UAFGraphNodeTemplate_InputPose.h, строка 63 · function

```
void UUAFGraphNodeTemplate_InputValue::HandlePinDefaultValueChanged_Implementation(UAnimNextController * Controller,URigVMPin * Pin) const
```

AST · строки 63–78

```
65 Вызывает Super::HandlePinDefaultValueChanged_Implementation(Controller, Pin)
67 Если (Pin->GetFName() == GET_MEMBER_NAME_CHECKED(FUAFInputValueTraitSharedData, Input))
69   Вызывает Controller->OpenUndoBracket(LOCTEXT("SetNodeTitle", "Set Node Title").ToString())
71   Объявляет — FString DefaultValue = Pin->GetDefaultValue();
72   Объявляет — FAnimNextVariableReference VariableReference;
73   Вызывает FAnimNextVariableReference::StaticStruct()->ImportText(*DefaultValue, &VariableReference, nullptr, PPF_None, nullptr, FAnimNextVariableReference::StaticStruct()->GetName())
74   Вызывает Controller->SetNodeTitle(Pin->GetNode(), FText::Format(LOCTEXT("NodeTitleFormat", "Input Value: {0}"), FText::FromName(VariableReference.GetName())).ToString(), true, true, true)
76   Вызывает Controller->CloseUndoBracket()
```

<a id="sym-346137"></a>

## UUAFGraphNodeTemplate_SequencePlayer::UUAFGraphNodeTemplate_SequencePlayer

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/UAFGraphNodeTemplate_SequencePlayer.h, строка 22 · function

```
UUAFGraphNodeTemplate_SequencePlayer::UUAFGraphNodeTemplate_SequencePlayer()
```

AST · строки 22–43

```
24 Записывает в Title значение LOCTEXT("SequencePlayerTitle", "Sequence Player")
25 Записывает в TooltipText значение LOCTEXT("SequencePlayerTooltip", "Plays an animation sequence")
26 Записывает в Category значение LOCTEXT("SequencePlayerCategory", "UAF")
27 Записывает в MenuDescription значение LOCTEXT("SequencePlayerMenuDesc", "Sequence Player")
28 Записывает в Color значение FLinearColor(FColor(80, 123, 72))
29 Записывает в Icon значение *FSlateIconFinder::FindIconForClass(UAnimSequence::StaticClass()).GetIcon()
30 Записывает в Traits значение { TInstancedStruct<UE::UAF::FSequencePlayerData>::Make(), TInstancedStruct<UE::UAF::FNotifyDispatcherData>::Make() }
35 Вызывает DragDropAssetTypes.Add(UAnimSequence::StaticClass())
36 Вызывает SetCategoryForPinsInLayout( { GET_PIN_PATH_STRING_CHECKED(FAnimNextSequencePlayerTraitSharedData, AnimSequence), }, FRigVMPinCategory::GetDefaultCategoryName(), NodeLayout, true)
```

<a id="sym-346138"></a>

## UUAFGraphNodeTemplate_SequencePlayer::HandleAssetDropped_Implementation

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/UAFGraphNodeTemplate_SequencePlayer.h, строка 45 · function

```
void UUAFGraphNodeTemplate_SequencePlayer::HandleAssetDropped_Implementation(UAnimNextController * Controller,URigVMUnitNode * Node,UObject * Asset) const
```

AST · строки 45–64

```
47 Вызывает Super::HandleAssetDropped_Implementation(Controller, Node, Asset)
49 Объявляет — const bool bSetupUndoRedo = !GIsTransacting;
50 Если (Asset)
52   Если (bSetupUndoRedo)
54     Вызывает Controller->OpenUndoBracket(LOCTEXT("ConfigureNodeOnDrop", "Configure Node On Drop").ToString())
57   Вызывает Controller->SetNodeTitle(Node, FText::Format(LOCTEXT("NodeTitleFormat", "Play {0}"), FText::FromString(Asset->GetName())).ToString(), bSetupUndoRedo, true, true)
59   Если (bSetupUndoRedo)
61     Вызывает Controller->CloseUndoBracket()
```

<a id="sym-346139"></a>

## UUAFGraphNodeTemplate_SequencePlayer::HandlePinDefaultValueChanged_Implementation

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/UAFGraphNodeTemplate_SequencePlayer.h, строка 66 · function

```
void UUAFGraphNodeTemplate_SequencePlayer::HandlePinDefaultValueChanged_Implementation(UAnimNextController * Controller,URigVMPin * Pin) const
```

AST · строки 66–86

```
68 Вызывает Super::HandlePinDefaultValueChanged_Implementation(Controller, Pin)
70 Объявляет — const bool bSetupUndoRedo = !GIsTransacting;
71 Если (Pin->GetFName() == GET_MEMBER_NAME_CHECKED(UE::UAF::FSequencePlayerData, AnimSequence))
73   Если (bSetupUndoRedo)
75     Вызывает Controller->OpenUndoBracket(LOCTEXT("SetNodeTitle", "Set Node Title").ToString())
78   Объявляет — FSoftObjectPath Path(Pin->GetDefaultValue());
79   Вызывает Controller->SetNodeTitle(Pin->GetNode(), FText::Format(LOCTEXT("NodeTitleFormat", "Play {0}"), FText::FromString(Path.GetAssetName())).ToString(), bSetupUndoRedo, true, true)
81   Если (bSetupUndoRedo)
83     Вызывает Controller->CloseUndoBracket()
```

<a id="sym-346140"></a>

## UUAFGraphNodeTemplate_SequencePlayer::HandleAssetRenamed_Implementation

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/Templates/UAFGraphNodeTemplate_SequencePlayer.h, строка 88 · function

```
void UUAFGraphNodeTemplate_SequencePlayer::HandleAssetRenamed_Implementation(UAnimNextController * Controller,URigVMNode * Node,const FAssetData & AssetData,const FString & OldName) const
```

AST · строки 88–107

```
90 Вызывает Super::HandleAssetRenamed_Implementation(Controller, Node, AssetData, OldName)
93 Объявляет — UObject* Object = AssetData.FastGetAsset();
94 Если (Object == nullptr)
96   Завершает вызов без значения
101 Объявляет — URigVMPin* Pin = Node->FindPin(GET_PIN_PATH_STRING_CHECKED(FAnimNextSequencePlayerTraitSharedData, AnimSequence));
102 Если (Pin && Object == Pin->GetDefaultValueObject())
104   Объявляет — FSoftObjectPath Path(Object);
105   Вызывает Controller->SetNodeTitle(Node, FText::Format(LOCTEXT("NodeTitleFormat", "Play {0}"), FText::FromString(Path.GetAssetName())).ToString(), false, true, true)
```

<a id="sym-346141"></a>

## FUAFAnimGraphUncookedOnlyStyle::FUAFAnimGraphUncookedOnlyStyle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/UAFAnimGraphUncookedOnlyStyle.cpp, строка 13 · function

```
FUAFAnimGraphUncookedOnlyStyle::FUAFAnimGraphUncookedOnlyStyle()
```

AST · строки 13–22

```
14 Инициализирует — : FSlateStyleSet(TEXT("UAFAnimGraphUncookedOnlyStyle"))
16 Вызывает SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
17 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
19 Вызывает Set("NodeTemplate.DefaultIcon", new IMAGE_BRUSH_SVG("Starship/Common/Animation", FVector2f(16.0f, 16.0f)))
21 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-346142"></a>

## FUAFAnimGraphUncookedOnlyStyle::~FUAFAnimGraphUncookedOnlyStyle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/UAFAnimGraphUncookedOnlyStyle.cpp, строка 24 · function

```
FUAFAnimGraphUncookedOnlyStyle::~FUAFAnimGraphUncookedOnlyStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-346143"></a>

## FUAFAnimGraphUncookedOnlyStyle::Get

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/UAFAnimGraphUncookedOnlyStyle.cpp, строка 29 · function

```
FUAFAnimGraphUncookedOnlyStyle & FUAFAnimGraphUncookedOnlyStyle::Get()
```

Границы Ctags · строки 29–33

```
31 Объявляет — static FUAFAnimGraphUncookedOnlyStyle Instance;
32 Возвращает Instance
```

<a id="sym-346144"></a>

## FUAFAnimGraphUncookedOnlyStyle::InResources

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/UAFAnimGraphUncookedOnlyStyle.cpp, строка 35 · function

```
FString FUAFAnimGraphUncookedOnlyStyle::InResources(const FString & RelativePath)
```

AST · строки 35–39

```
37 Объявляет — static const FString ResourcesDir = IPluginManager::Get().FindPlugin(TEXT("UAFAnimGraph"))->GetBaseDir() / TEXT("Resources");
38 Возвращает ResourcesDir / RelativePath
```

<a id="sym-346145"></a>

## FUAFAnimGraphUncookedOnlyStyle::Get

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/UAFAnimGraphUncookedOnlyStyle.h, строка 10 · prototype

```
FUAFAnimGraphUncookedOnlyStyle & FUAFAnimGraphUncookedOnlyStyle::Get()
```

[Разбор связанной реализации](symbols-0347.md#sym-346143)

<a id="sym-346146"></a>

## FUAFAnimGraphUncookedOnlyStyle::FUAFAnimGraphUncookedOnlyStyle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/UAFAnimGraphUncookedOnlyStyle.h, строка 13 · prototype

```
FUAFAnimGraphUncookedOnlyStyle::FUAFAnimGraphUncookedOnlyStyle()
```

[Разбор связанной реализации](symbols-0347.md#sym-346141)

<a id="sym-346147"></a>

## FUAFAnimGraphUncookedOnlyStyle::~FUAFAnimGraphUncookedOnlyStyle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/UAFAnimGraphUncookedOnlyStyle.h, строка 14 · prototype

```
FUAFAnimGraphUncookedOnlyStyle::~FUAFAnimGraphUncookedOnlyStyle()
```

[Разбор связанной реализации](symbols-0347.md#sym-346142)

<a id="sym-346148"></a>

## FUAFAnimGraphUncookedOnlyStyle::InResources

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Private/UAFAnimGraphUncookedOnlyStyle.h, строка 17 · prototype

```
FString FUAFAnimGraphUncookedOnlyStyle::InResources(const FString & RelativePath)
```

[Разбор связанной реализации](symbols-0347.md#sym-346144)

Комментарий исходника

```
Resolve path relative to plugin's resources directory
```

<a id="sym-346149"></a>

## UUAFGraphNodeTemplate::UUAFGraphNodeTemplate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Public/Templates/UAFGraphNodeTemplate.h, строка 39 · prototype

```
UE_API UUAFGraphNodeTemplate::UUAFGraphNodeTemplate()
```

[Разбор связанной реализации](symbols-0347.md#sym-346111)

<a id="sym-346150"></a>

## UUAFGraphNodeTemplate::GetTitle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Public/Templates/UAFGraphNodeTemplate.h, строка 43 · prototype

```
UE_API FText UUAFGraphNodeTemplate::GetTitle() const
```

Явное объявление · строки 43–43

```
43 Событие UUAFGraphNodeTemplate::GetTitle допускает переопределение в Blueprint. Нативная точка реализации — GetTitle_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0347.md#sym-346151)

<a id="sym-346151"></a>

## UUAFGraphNodeTemplate::GetTitle_Implementation

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Public/Templates/UAFGraphNodeTemplate.h, строка 44 · function

```
FText UUAFGraphNodeTemplate::GetTitle_Implementation() const
```

AST · строки 44–47

```
46 Возвращает Title
```

<a id="sym-346152"></a>

## UUAFGraphNodeTemplate::GetSubTitle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Public/Templates/UAFGraphNodeTemplate.h, строка 51 · prototype

```
UE_API FText UUAFGraphNodeTemplate::GetSubTitle() const
```

Явное объявление · строки 51–51

```
51 Событие UUAFGraphNodeTemplate::GetSubTitle допускает переопределение в Blueprint. Нативная точка реализации — GetSubTitle_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0347.md#sym-346153)

<a id="sym-346153"></a>

## UUAFGraphNodeTemplate::GetSubTitle_Implementation

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Public/Templates/UAFGraphNodeTemplate.h, строка 52 · function

```
FText UUAFGraphNodeTemplate::GetSubTitle_Implementation() const
```

AST · строки 52–55

```
54 Возвращает SubTitle
```

<a id="sym-346154"></a>

## UUAFGraphNodeTemplate::GetTooltipText

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Public/Templates/UAFGraphNodeTemplate.h, строка 59 · prototype

```
UE_API FText UUAFGraphNodeTemplate::GetTooltipText() const
```

Явное объявление · строки 59–59

```
59 Событие UUAFGraphNodeTemplate::GetTooltipText допускает переопределение в Blueprint. Нативная точка реализации — GetTooltipText_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0347.md#sym-346155)

<a id="sym-346155"></a>

## UUAFGraphNodeTemplate::GetTooltipText_Implementation

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Public/Templates/UAFGraphNodeTemplate.h, строка 60 · function

```
FText UUAFGraphNodeTemplate::GetTooltipText_Implementation() const
```

AST · строки 60–63

```
62 Возвращает TooltipText
```

<a id="sym-346156"></a>

## UUAFGraphNodeTemplate::GetCategory

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Public/Templates/UAFGraphNodeTemplate.h, строка 67 · prototype

```
UE_API FText UUAFGraphNodeTemplate::GetCategory() const
```

Явное объявление · строки 67–67

```
67 Событие UUAFGraphNodeTemplate::GetCategory допускает переопределение в Blueprint. Нативная точка реализации — GetCategory_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0347.md#sym-346157)

<a id="sym-346157"></a>

## UUAFGraphNodeTemplate::GetCategory_Implementation

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Public/Templates/UAFGraphNodeTemplate.h, строка 68 · function

```
FText UUAFGraphNodeTemplate::GetCategory_Implementation() const
```

AST · строки 68–71

```
70 Возвращает Category
```

<a id="sym-346158"></a>

## UUAFGraphNodeTemplate::GetMenuDescription

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Public/Templates/UAFGraphNodeTemplate.h, строка 75 · prototype

```
UE_API FText UUAFGraphNodeTemplate::GetMenuDescription() const
```

Явное объявление · строки 75–75

```
75 Событие UUAFGraphNodeTemplate::GetMenuDescription допускает переопределение в Blueprint. Нативная точка реализации — GetMenuDescription_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0347.md#sym-346159)

<a id="sym-346159"></a>

## UUAFGraphNodeTemplate::GetMenuDescription_Implementation

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Public/Templates/UAFGraphNodeTemplate.h, строка 76 · function

```
FText UUAFGraphNodeTemplate::GetMenuDescription_Implementation() const
```

AST · строки 76–79

```
78 Возвращает MenuDescription
```

<a id="sym-346160"></a>

## UUAFGraphNodeTemplate::GetIcon

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Public/Templates/UAFGraphNodeTemplate.h, строка 83 · prototype

```
UE_API FSlateBrush UUAFGraphNodeTemplate::GetIcon() const
```

Явное объявление · строки 83–83

```
83 Событие UUAFGraphNodeTemplate::GetIcon допускает переопределение в Blueprint. Нативная точка реализации — GetIcon_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0347.md#sym-346161)

<a id="sym-346161"></a>

## UUAFGraphNodeTemplate::GetIcon_Implementation

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Public/Templates/UAFGraphNodeTemplate.h, строка 84 · function

```
FSlateBrush UUAFGraphNodeTemplate::GetIcon_Implementation() const
```

AST · строки 84–87

```
86 Возвращает Icon
```

<a id="sym-346162"></a>

## UUAFGraphNodeTemplate::GetIconBrush

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Public/Templates/UAFGraphNodeTemplate.h, строка 90 · function

```
const FSlateBrush * UUAFGraphNodeTemplate::GetIconBrush() const
```

AST · строки 90–94

```
92 Записывает в CachedIcon значение GetIcon()
93 Возвращает &CachedIcon
```

<a id="sym-346163"></a>

## UUAFGraphNodeTemplate::GetColor

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Public/Templates/UAFGraphNodeTemplate.h, строка 98 · prototype

```
UE_API FLinearColor UUAFGraphNodeTemplate::GetColor() const
```

Явное объявление · строки 98–98

```
98 Событие UUAFGraphNodeTemplate::GetColor допускает переопределение в Blueprint. Нативная точка реализации — GetColor_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0347.md#sym-346164)

<a id="sym-346164"></a>

## UUAFGraphNodeTemplate::GetColor_Implementation

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Public/Templates/UAFGraphNodeTemplate.h, строка 99 · function

```
FLinearColor UUAFGraphNodeTemplate::GetColor_Implementation() const
```

AST · строки 99–102

```
101 Возвращает Color
```

<a id="sym-346165"></a>

## UUAFGraphNodeTemplate::ConfigureNewNode

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Public/Templates/UAFGraphNodeTemplate.h, строка 106 · prototype

```
UE_API bool UUAFGraphNodeTemplate::ConfigureNewNode(UAnimNextController * Controller,URigVMUnitNode * Node) const
```

Явное объявление · строки 106–106

```
106 Событие UUAFGraphNodeTemplate::ConfigureNewNode допускает переопределение в Blueprint. Нативная точка реализации — ConfigureNewNode_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0347.md#sym-346112)

<a id="sym-346166"></a>

## UUAFGraphNodeTemplate::ConfigureNewNode_Implementation

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Public/Templates/UAFGraphNodeTemplate.h, строка 107 · prototype

```
UE_API bool UUAFGraphNodeTemplate::ConfigureNewNode_Implementation(UAnimNextController * Controller,URigVMUnitNode * Node) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346112)

<a id="sym-346167"></a>

## UUAFGraphNodeTemplate::GetNodeLayout

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Public/Templates/UAFGraphNodeTemplate.h, строка 111 · prototype

```
UE_API FRigVMNodeLayout UUAFGraphNodeTemplate::GetNodeLayout() const
```

Явное объявление · строки 111–111

```
111 Событие UUAFGraphNodeTemplate::GetNodeLayout допускает переопределение в Blueprint. Нативная точка реализации — GetNodeLayout_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0347.md#sym-346168)

<a id="sym-346168"></a>

## UUAFGraphNodeTemplate::GetNodeLayout_Implementation

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Public/Templates/UAFGraphNodeTemplate.h, строка 112 · function

```
FRigVMNodeLayout UUAFGraphNodeTemplate::GetNodeLayout_Implementation() const
```

AST · строки 112–115

```
114 Возвращает NodeLayout
```

<a id="sym-346169"></a>

## UUAFGraphNodeTemplate::HandleAssetDropped

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Public/Templates/UAFGraphNodeTemplate.h, строка 119 · prototype

```
UE_API void UUAFGraphNodeTemplate::HandleAssetDropped(UAnimNextController * Controller,URigVMUnitNode * Node,UObject * Asset) const
```

Явное объявление · строки 119–119

```
119 Событие UUAFGraphNodeTemplate::HandleAssetDropped допускает переопределение в Blueprint. Нативная точка реализации — HandleAssetDropped_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0347.md#sym-346113)

<a id="sym-346170"></a>

## UUAFGraphNodeTemplate::HandleAssetDropped_Implementation

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Public/Templates/UAFGraphNodeTemplate.h, строка 120 · prototype

```
UE_API void UUAFGraphNodeTemplate::HandleAssetDropped_Implementation(UAnimNextController * Controller,URigVMUnitNode * Node,UObject * Asset) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346113)

<a id="sym-346171"></a>

## UUAFGraphNodeTemplate::HandleVariableDropped

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Public/Templates/UAFGraphNodeTemplate.h, строка 124 · prototype

```
UE_API void UUAFGraphNodeTemplate::HandleVariableDropped(UAnimNextController * Controller,URigVMUnitNode * Node,FAnimNextVariableReference Variable) const
```

Явное объявление · строки 124–124

```
124 Событие UUAFGraphNodeTemplate::HandleVariableDropped допускает переопределение в Blueprint. Нативная точка реализации — HandleVariableDropped_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0347.md#sym-346114)

<a id="sym-346172"></a>

## UUAFGraphNodeTemplate::HandleVariableDropped_Implementation

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Public/Templates/UAFGraphNodeTemplate.h, строка 125 · prototype

```
UE_API void UUAFGraphNodeTemplate::HandleVariableDropped_Implementation(UAnimNextController * Controller,URigVMUnitNode * Node,FAnimNextVariableReference Variable) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346114)

<a id="sym-346173"></a>

## UUAFGraphNodeTemplate::HandlePinDefaultValueChanged

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Public/Templates/UAFGraphNodeTemplate.h, строка 129 · prototype

```
UE_API void UUAFGraphNodeTemplate::HandlePinDefaultValueChanged(UAnimNextController * Controller,URigVMPin * Pin) const
```

Явное объявление · строки 129–129

```
129 Событие UUAFGraphNodeTemplate::HandlePinDefaultValueChanged допускает переопределение в Blueprint. Нативная точка реализации — HandlePinDefaultValueChanged_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0347.md#sym-346174)

<a id="sym-346174"></a>

## UUAFGraphNodeTemplate::HandlePinDefaultValueChanged_Implementation

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Public/Templates/UAFGraphNodeTemplate.h, строка 130 · function

```
void UUAFGraphNodeTemplate::HandlePinDefaultValueChanged_Implementation(UAnimNextController * Controller,URigVMPin * Pin) const
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-346175"></a>

## UUAFGraphNodeTemplate::HandleAssetRenamed

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Public/Templates/UAFGraphNodeTemplate.h, строка 134 · prototype

```
UE_API void UUAFGraphNodeTemplate::HandleAssetRenamed(UAnimNextController * Controller,URigVMNode * Node,const FAssetData & AssetData,const FString & OldName) const
```

Явное объявление · строки 134–134

```
134 Событие UUAFGraphNodeTemplate::HandleAssetRenamed допускает переопределение в Blueprint. Нативная точка реализации — HandleAssetRenamed_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0347.md#sym-346176)

<a id="sym-346176"></a>

## UUAFGraphNodeTemplate::HandleAssetRenamed_Implementation

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Public/Templates/UAFGraphNodeTemplate.h, строка 135 · function

```
void UUAFGraphNodeTemplate::HandleAssetRenamed_Implementation(UAnimNextController * Controller,URigVMNode * Node,const FAssetData & AssetData,const FString & OldName) const
```

AST · строки 135–135

```
135 Пустое тело функции.
```

<a id="sym-346177"></a>

## UUAFGraphNodeTemplate::GetDefaultCategoryLayout

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Public/Templates/UAFGraphNodeTemplate.h, строка 139 · prototype

```
UE_API FRigVMNodeLayout UUAFGraphNodeTemplate::GetDefaultCategoryLayout() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346115)

Комментарий исходника

```
Get a layout that assigns all trait pins to the default category
```

<a id="sym-346178"></a>

## UUAFGraphNodeTemplate::GetPerTraitCategoriesLayout

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Public/Templates/UAFGraphNodeTemplate.h, строка 143 · prototype

```
UE_API FRigVMNodeLayout UUAFGraphNodeTemplate::GetPerTraitCategoriesLayout() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346116)

Комментарий исходника

```
Get a layout that assigns all trait pins categories of their traits
```

<a id="sym-346179"></a>

## UUAFGraphNodeTemplate::SetDisplayNameForPinInLayout

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Public/Templates/UAFGraphNodeTemplate.h, строка 147 · prototype

```
UE_API void UUAFGraphNodeTemplate::SetDisplayNameForPinInLayout(FString PinPath,FString PinDisplayName,FRigVMNodeLayout & Layout)
```

[Разбор связанной реализации](symbols-0347.md#sym-346118)

Комментарий исходника

```
Sets the display name for a supplied pin in a node layout
```

<a id="sym-346180"></a>

## UUAFGraphNodeTemplate::SetCategoryForPinsInLayout

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Public/Templates/UAFGraphNodeTemplate.h, строка 151 · prototype

```
UE_API void UUAFGraphNodeTemplate::SetCategoryForPinsInLayout(const TArray<FString> & PinPaths,FString CategoryPath,FRigVMNodeLayout & Layout,bool bExpandedByDefault=true)
```

[Разбор связанной реализации](symbols-0347.md#sym-346119)

Комментарий исходника

```
Sets the category of the supplied pins in a node layout
```

<a id="sym-346181"></a>

## UUAFGraphNodeTemplate::GetDragDropAssetTypes

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Public/Templates/UAFGraphNodeTemplate.h, строка 154 · function

```
TConstArrayView<TSubclassOf<UObject>> UUAFGraphNodeTemplate::GetDragDropAssetTypes() const
```

AST · строки 154–157

```
156 Возвращает DragDropAssetTypes
```

<a id="sym-346182"></a>

## UUAFGraphNodeTemplate::GetDragDropVariableTypes

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Public/Templates/UAFGraphNodeTemplate.h, строка 160 · function

```
TConstArrayView<FAnimNextParamType> UUAFGraphNodeTemplate::GetDragDropVariableTypes() const
```

AST · строки 160–163

```
162 Возвращает DragDropVariableTypes
```

<a id="sym-346183"></a>

## UUAFGraphNodeTemplate::CreateNewNode

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Public/Templates/UAFGraphNodeTemplate.h, строка 166 · prototype

```
UE_API URigVMUnitNode * UUAFGraphNodeTemplate::CreateNewNode(UAnimNextController * Controller,const FVector2D & InLocation) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346121)

Комментарий исходника

```
Utility function used to create and configure a new node according to a template
```

<a id="sym-346184"></a>

## UUAFGraphNodeTemplate::InitializeTemplateFromNode

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Public/Templates/UAFGraphNodeTemplate.h, строка 169 · prototype

```
UE_API void UUAFGraphNodeTemplate::InitializeTemplateFromNode(const UAnimNextTraitStackUnitNode * InNode)
```

[Разбор связанной реализации](symbols-0347.md#sym-346122)

Комментарий исходника

```
Utility function used to initialize this template from an existing trait stack node
```

<a id="sym-346185"></a>

## UUAFGraphNodeTemplate::RefreshNodeFromTemplate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Public/Templates/UAFGraphNodeTemplate.h, строка 172 · prototype

```
UE_API void UUAFGraphNodeTemplate::RefreshNodeFromTemplate(UAnimNextController * InController,UAnimNextTraitStackUnitNode * InNode) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346123)

Комментарий исходника

```
Utility function used to refresh an existing node from this templates
```

<a id="sym-346186"></a>

## UUAFGraphNodeTemplate::AddDefaultTraitPinsToLayout

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraphUncookedOnly/Public/Templates/UAFGraphNodeTemplate.h, строка 175 · prototype

```
UE_API void UUAFGraphNodeTemplate::AddDefaultTraitPinsToLayout(const UScriptStruct * Struct,FRigVMNodeLayout & InOutLayout)
```

[Разбор связанной реализации](symbols-0347.md#sym-346117)

Комментарий исходника

```
Utility function used to add all of a trait's pins to a category, named according to their display name
```

<a id="sym-346187"></a>

## FRunAnimNodeWorkData_v1::~FRunAnimNodeWorkData_v1

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Internal/AnimNode/RigUnit_RunAnimNode_v1.h, строка 30 · prototype

```
UE_API FRunAnimNodeWorkData_v1::~FRunAnimNodeWorkData_v1()
```

[Разбор связанной реализации](symbols-0347.md#sym-346195)

<a id="sym-346188"></a>

## FRigUnit_RunAnimNode_v1::RIGVM_METHOD

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Internal/AnimNode/RigUnit_RunAnimNode_v1.h, строка 45 · prototype

```
FRigUnit_RunAnimNode_v1::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-346189"></a>

## FRunAnimNodeWorkData_v2::~FRunAnimNodeWorkData_v2

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Internal/AnimNode/RigUnit_RunAnimNode_v2.h, строка 21 · prototype

```
UE_API FRunAnimNodeWorkData_v2::~FRunAnimNodeWorkData_v2()
```

[Разбор связанной реализации](symbols-0347.md#sym-346197)

<a id="sym-346190"></a>

## FRigUnit_RunAnimNode_v2::RIGVM_METHOD

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Internal/AnimNode/RigUnit_RunAnimNode_v2.h, строка 36 · prototype

```
FRigUnit_RunAnimNode_v2::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-346191"></a>

## UE::UAF::AnimNode::FModule::StartupModule

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/Module.cpp, строка 20 · function

```
void UE::UAF::AnimNode::FModule::StartupModule()
```

AST · строки 20–35

```
22 Записывает в SequencePath значение FUAFAnimNodeFactory::RegisterAsset(UAnimSequence::StaticClass(), [](UObject* Object, FUAFAnimGraphUpdateContext& Context) { UAnimSequence* Sequence = CastChecked<UAnimSequence>(Object); return MakeAnimNode<FUAFSequencePlayer>(Context, Sequence); })
29 Записывает в SequenceStructPath значение FUAFGraphFactoryAssetAnimNodeFactory::RegisterStruct(FUAFGraphFactoryAsset_Animation::StaticStruct() , [](TConstStructView<FUAFGraphFactoryAsset> Struct, FUAFAnimGraphUpdateContext& Context) { const FUAFGraphFactoryAsset_Animation& Animation = Struct.Get<FUAFGraphFactoryAsset_Animation>(); return MakeAnimNode<FUAFSequencePlayer>(Context, Animation.AnimationSequence, Animation.LoopMode); })
```

<a id="sym-346192"></a>

## UE::UAF::AnimNode::FModule::StartupModule::__anone9c0aa4b0102

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/Module.cpp, строка 24 · function

```
UE::UAF::AnimNode::FModule::StartupModule::__anone9c0aa4b0102(UObject* Object, FUAFAnimGraphUpdateContext& Context)
```

Лямбда AST · строки 24–27

```
23 Захват лямбды — []
25 Объявляет — UAnimSequence* Sequence = CastChecked<UAnimSequence>(Object);
26 Возвращает MakeAnimNode<FUAFSequencePlayer>(Context, Sequence)
```

<a id="sym-346193"></a>

## UE::UAF::AnimNode::FModule::StartupModule::__anone9c0aa4b0202

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/Module.cpp, строка 31 · function

```
UE::UAF::AnimNode::FModule::StartupModule::__anone9c0aa4b0202(TConstStructView<FUAFGraphFactoryAsset> Struct, FUAFAnimGraphUpdateContext& Context)
```

Лямбда AST · строки 31–34

```
30 Захват лямбды — []
32 Объявляет — const FUAFGraphFactoryAsset_Animation& Animation = Struct.Get<FUAFGraphFactoryAsset_Animation>();
33 Возвращает MakeAnimNode<FUAFSequencePlayer>(Context, Animation.AnimationSequence, Animation.LoopMode)
```

<a id="sym-346194"></a>

## UE::UAF::AnimNode::FModule::ShutdownModule

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/Module.cpp, строка 37 · function

```
void UE::UAF::AnimNode::FModule::ShutdownModule()
```

AST · строки 37–41

```
39 Вызывает FUAFAnimNodeFactory::UnregisterAsset(SequencePath)
40 Вызывает FUAFGraphFactoryAssetAnimNodeFactory::UnregisterStruct(SequenceStructPath)
```

<a id="sym-346195"></a>

## FRunAnimNodeWorkData_v1::~FRunAnimNodeWorkData_v1

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/RigUnit_RunAnimNode_v1.cpp, строка 17 · function

```
FRunAnimNodeWorkData_v1::~FRunAnimNodeWorkData_v1()
```

AST · строки 17–27

```
20 Если (AnimNodeInstance)
22   Объявляет — UE::UAF::FUAFAnimGraphUpdateContext Context(nullptr, nullptr, DebugInstanceId, *GCReferences, 0.0f);
23   Записывает в AnimNodeInstance значение nullptr
26 Записывает в GCReferences значение nullptr
```

<a id="sym-346196"></a>

## FRigUnit_RunAnimNode_v1_Execute

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/RigUnit_RunAnimNode_v1.cpp, строка 29 · function

```
FRigUnit_RunAnimNode_v1_Execute()
```

AST · строки 29–149

```
31 Вызывает SCOPED_NAMED_EVENT(UAF_Run_AnimNode, FColor::Orange)
33 Объявляет — using namespace UE::UAF;
35 Объявляет — const FAnimNextModuleContextData& ModuleContextData = ExecuteContext.GetContextData<FAnimNextModuleContextData>();
36 Объявляет — FAnimNextModuleInstance& ModuleInstance = ModuleContextData.GetModuleInstance();
38 Если (!ReferencePose.ReferencePose.IsValid())
40   Вызывает UAF_RIGUNIT_LOG(Warning, TEXT("Could not run Anim Node - Ref Pose is invalid]"))
41   Завершает вызов без значения
44 Если (!AnimNode.IsValid())
46   Вызывает UAF_RIGUNIT_LOG(Warning, TEXT("Could not run Anim Node - No Anim Node Selected]"))
47   Завершает вызов без значения
50 Ветка препроцессора — #if UAF_TRACE_ENABLED
51   Если (WorkData.DebugInstanceId == 0)
55     Записывает в WorkData.DebugInstanceId значение FObjectTrace::AllocateInstanceId()
56     Вызывает TRACE_INSTANCE(ModuleContextData.GetObject(), WorkData.DebugInstanceId, ModuleInstance.GetUniqueId(), FRigUnit_RunAnimNode_v1::StaticStruct(), "UAF Anim Graph")
60 Объявляет — const UE::UAF::FReferencePose& RefPose = ReferencePose.ReferencePose.GetRef<UE::UAF::FReferencePose>();
62 Объявляет — int32 DesiredLOD = LOD;
63 Если (DesiredLOD == -1)
65   Записывает в DesiredLOD значение RefPose.GetSourceLODLevel()
69 Если (Result.LODPose.ShouldPrepareForLOD(RefPose, DesiredLOD, false))
71   Вызывает Result.LODPose.PrepareForLOD(RefPose, DesiredLOD, true, false)
74 Вызывает ensure(Result.LODPose.LODLevel == DesiredLOD)
77 Объявляет — FMemStack& MemStack = FMemStack::Get();
78 Объявляет — FMemMark MemMark(MemStack);
82 Вызывает MemStack.Alloc(size_t(FPageAllocator::SmallPageSize) + 1, 16)
84 Если (WorkData.GCReferences == nullptr)
86   Записывает в WorkData.GCReferences значение MakeShared<FUAFAnimNodeReferenceCollector>()
89 Объявляет — FUAFAnimGraphUpdateContext Context(ModuleContextData.GetObject(), &ModuleInstance, WorkData.DebugInstanceId, *WorkData.GCReferences, ExecuteContext.GetDeltaTime());
91 Если (WorkData.AnimNodeInstance == nullptr)
94   Записывает в WorkData.AnimNodeInstance значение AnimNode.Get()->CreateInstance(Context)
97 Вызывает TRACE_UAF_MODULE(ModuleInstance)
99 Если (WorkData.AnimNodeInstance)
101   Объявляет — const TArray<FUAFAnimOp*> AnimOpList = UpdateGraph(Context, *WorkData.AnimNodeInstance);
103   Вызывает UAF_TRACE_ANIMOPS(AnimOpList, ModuleInstance, ModuleInstance.GetObject())
107   Объявляет — FUAFSystemOutputComponent& OutputPoseComponent = ModuleInstance.GetOrAddComponent<FUAFSystemOutputComponent>();
110   Объявляет — USkeletalMesh* SkeletalMesh = OutputPoseComponent.GetSkeletalMesh();
111   Объявляет — USkeleton* Skeleton = SkeletalMesh != nullptr ? SkeletalMesh->GetSkeleton() : nullptr;
113   Если (Skeleton != nullptr)
115     Объявляет — TNonNullPtr<UUAFSkeletonUserData> UserData = UUAFSkeletonUserData::FromSkeleton(Skeleton);
116     Объявляет — UAbstractSkeletonSetBinding* Binding = UserData->GetSetBinding();
118     Объявляет — FUAFEvaluateValuesArgs EvaluateArgs(*Binding, AttributeSet, SkeletalMesh, DesiredLOD, AnimOpList, RefPose);
120     Вызывает EvaluateValues(EvaluateArgs, Result)
122   Иначе
132   Объявляет — TArray<FAnimNotifyEventReference> Notifies = EvaluateNotifies(AnimOpList);
133   Если (!Notifies.IsEmpty())
136     Операция — (void)ModuleInstance.GetOrAddComponent<FUAFNotifyDispatcherComponent>()
138     Объявляет — auto NotifyDispatchEvent = MakeTraitEvent<FNotifyDispatchEvent>();
139     Записывает в NotifyDispatchEvent->Notifies значение MoveTemp(Notifies)
140     Записывает в NotifyDispatchEvent->Weight значение 1.0f
142     Вызывает ModuleInstance.QueueOutputTraitEvent(NotifyDispatchEvent)
147   Вызывает EvaluateSyncContributors(AnimOpList)
```

<a id="sym-346197"></a>

## FRunAnimNodeWorkData_v2::~FRunAnimNodeWorkData_v2

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/RigUnit_RunAnimNode_v2.cpp, строка 18 · function

```
FRunAnimNodeWorkData_v2::~FRunAnimNodeWorkData_v2()
```

AST · строки 18–28

```
21 Если (AnimNodeInstance)
23   Объявляет — UE::UAF::FUAFAnimGraphUpdateContext Context(nullptr, nullptr, DebugInstanceId, *GCReferences, 0.0f);
24   Записывает в AnimNodeInstance значение nullptr
27 Записывает в GCReferences значение nullptr
```

<a id="sym-346198"></a>

## FRigUnit_RunAnimNode_v2_Execute

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/RigUnit_RunAnimNode_v2.cpp, строка 30 · function

```
FRigUnit_RunAnimNode_v2_Execute()
```

AST · строки 30–147

```
32 Вызывает SCOPED_NAMED_EVENT(UAF_Run_AnimNode, FColor::Orange)
34 Объявляет — using namespace UE::UAF;
36 Объявляет — const FAnimNextModuleContextData& ModuleContextData = ExecuteContext.GetContextData<FAnimNextModuleContextData>();
37 Объявляет — FAnimNextModuleInstance& ModuleInstance = ModuleContextData.GetModuleInstance();
39 Если (!AnimNode.IsValid())
41   Вызывает UAF_RIGUNIT_LOG(Warning, TEXT("Could not run Anim Node - No Anim Node Selected]"))
42   Завершает вызов без значения
45 Ветка препроцессора — #if UAF_TRACE_ENABLED
46   Если (WorkData.DebugInstanceId == 0)
50     Записывает в WorkData.DebugInstanceId значение FObjectTrace::AllocateInstanceId()
51     Вызывает TRACE_INSTANCE(ModuleContextData.GetObject(), WorkData.DebugInstanceId, ModuleInstance.GetUniqueId(), FRigUnit_RunAnimNode_v2::StaticStruct(), "UAF Anim Graph")
55 Объявляет — FUAFSystemOutputComponent& OutputComponent = ModuleInstance.GetOrAddComponent<FUAFSystemOutputComponent>();
56 Объявляет — FDataHandle RefPoseDataHandle = OutputComponent.GetRefPose().ReferencePose;
57 Если (!RefPoseDataHandle.IsValid())
59   Вызывает UAF_RIGUNIT_LOG(Warning, TEXT("Could not run anim node - Ref Pose is invalid."))
60   Завершает вызов без значения
63 Объявляет — const UE::UAF::FReferencePose& RefPose = RefPoseDataHandle.GetRef<UE::UAF::FReferencePose>();
65 Объявляет — const int32 DesiredLOD = RefPose.GetSourceLODLevel();
67 Объявляет — FAnimNextGraphLODPose GraphPose;
69 Вызывает GraphPose.LODPose.PrepareForLOD(RefPose, DesiredLOD, true, false)
71 Вызывает ensure(GraphPose.LODPose.LODLevel == DesiredLOD)
74 Объявляет — FMemStack& MemStack = FMemStack::Get();
75 Объявляет — FMemMark MemMark(MemStack);
79 Вызывает MemStack.Alloc(size_t(FPageAllocator::SmallPageSize) + 1, 16)
81 Если (WorkData.GCReferences == nullptr)
83   Записывает в WorkData.GCReferences значение MakeShared<FUAFAnimNodeReferenceCollector>()
86 Объявляет — FUAFAnimGraphUpdateContext Context(ModuleContextData.GetObject(), &ModuleInstance, WorkData.DebugInstanceId, *WorkData.GCReferences, ExecuteContext.GetDeltaTime());
88 Если (WorkData.AnimNodeInstance == nullptr)
91   Записывает в WorkData.AnimNodeInstance значение AnimNode.Get()->CreateInstance(Context)
94 Вызывает TRACE_UAF_MODULE(ModuleInstance)
96 Если (WorkData.AnimNodeInstance)
98   Объявляет — const TArray<FUAFAnimOp*> AnimOpList = UpdateGraph(Context, *WorkData.AnimNodeInstance);
100   Вызывает UAF_TRACE_ANIMOPS(AnimOpList, ModuleInstance, ModuleInstance.GetObject())
105   Объявляет — USkeletalMesh* SkeletalMesh = OutputComponent.GetSkeletalMesh();
106   Объявляет — USkeleton* Skeleton = SkeletalMesh != nullptr ? SkeletalMesh->GetSkeleton() : nullptr;
108   Если (Skeleton != nullptr)
110     Объявляет — TNonNullPtr<UUAFSkeletonUserData> UserData = UUAFSkeletonUserData::FromSkeleton(Skeleton);
111     Объявляет — UAbstractSkeletonSetBinding* Binding = UserData->GetSetBinding();
113     Объявляет — FUAFEvaluateValuesArgs EvaluateArgs(*Binding, AttributeSet, SkeletalMesh, DesiredLOD, AnimOpList, RefPose);
115     Вызывает EvaluateValues(EvaluateArgs, GraphPose)
117   Иначе
127   Объявляет — TArray<FAnimNotifyEventReference> Notifies = EvaluateNotifies(AnimOpList);
128   Если (!Notifies.IsEmpty())
131     Операция — (void)ModuleInstance.GetOrAddComponent<FUAFNotifyDispatcherComponent>()
133     Объявляет — auto NotifyDispatchEvent = MakeTraitEvent<FNotifyDispatchEvent>();
134     Записывает в NotifyDispatchEvent->Notifies значение MoveTemp(Notifies)
135     Записывает в NotifyDispatchEvent->Weight значение 1.0f
137     Вызывает ModuleInstance.QueueOutputTraitEvent(NotifyDispatchEvent)
142   Вызывает EvaluateSyncContributors(AnimOpList)
146 Вызывает Result.SetAs<FVirtualValueBundle_ValueBundle>(MoveTemp(GraphPose))
```

<a id="sym-346199"></a>

## UE::UAF::FUAFAnimNode::~FUAFAnimNode

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNode.cpp, строка 9 · function

```
UE::UAF::FUAFAnimNode::~FUAFAnimNode()
```

AST · строки 9–29

```
11 Ветка препроцессора — #if DO_CHECK
12   Вызывает checkf(bIsInitialized, TEXT("Attempting to destroy an anim node that was not initialized. Did you forget to call InitializeAs?"))
15 Если (bHasAddReferencedObjects)
17   Объявляет — FUAFAnimGraphUpdateContext* UpdateContext = FUAFAnimGraphUpdateContext::GetCurrentFromTLS();
18   Вызывает checkf(UpdateContext != nullptr, TEXT("Attempting to destroy an anim node without a live update context is not allowed."))
20   Вызывает UpdateContext->GetGCReferences().UnregisterWithGC(this)
23 Ветка препроцессора — #if UAF_TRACE_ENABLED
24   Если (FUAFAnimGraphUpdateContext* UpdateContext = FUAFAnimGraphUpdateContext::GetCurrentFromTLS())
26     Вызывает TRACE_INSTANCE_LIFETIME_END(UpdateContext->GetHostObject(), DebugInstanceId)
```

<a id="sym-346200"></a>

## UE::UAF::FUAFAnimNode::Reset

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNode.cpp, строка 31 · function

```
void UE::UAF::FUAFAnimNode::Reset()
```

AST · строки 31–53

```
33 Ветка препроцессора — #if DO_CHECK
34   Вызывает checkf(Parent == nullptr, TEXT("Attempting to reset a node that has a parent."))
35   Вызывает checkf(!HasPreUpdated(), TEXT("Attempted to reset a node after PreUpdate has been called. It has already updated and queued its work."))
39 Перебор — for (const FUAFAnimNodePtr& Child : Children)
41   Если (Child)
43     Вызывает Child->ClearParent()
46 Вызывает Children.Reset()
48 Записывает в PreAnimOp значение nullptr
49 Записывает в PostAnimOp значение nullptr
50 Записывает в TotalWeight значение 0.0f
51 Записывает в bIsBlendingOut значение false
52 Записывает в bIsNewlyRelevant значение true
```

<a id="sym-346201"></a>

## UE::UAF::FUAFAnimNode::AddChild

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNode.cpp, строка 55 · function

```
int32 UE::UAF::FUAFAnimNode::AddChild(FUAFAnimNodePtr && Child)
```

AST · строки 55–66

```
57 Вызывает checkf(!Child || !Children.Contains(Child), TEXT("Attempting to add a duplicate child entry."))
59 Если (Child)
61   Вызывает checkf(Child->Parent == nullptr, TEXT("Attempting to add a child that already has a parent."))
62   Вызывает Child->SetParent(this)
65 Возвращает Children.Add(MoveTemp(Child))
```

<a id="sym-346202"></a>

## UE::UAF::FUAFAnimNode::AddChild

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNode.cpp, строка 68 · function

```
int32 UE::UAF::FUAFAnimNode::AddChild(const FUAFAnimNodePtr & Child)
```

AST · строки 68–79

```
70 Вызывает checkf(!Child || !Children.Contains(Child), TEXT("Attempting to add a duplicate child entry."))
72 Если (Child)
74   Вызывает checkf(Child->Parent == nullptr, TEXT("Attempting to add a child that already has a parent."))
75   Вызывает Child->SetParent(this)
78 Возвращает Children.Add(Child)
```

<a id="sym-346203"></a>

## UE::UAF::FUAFAnimNode::RemoveChild

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNode.cpp, строка 81 · function

```
bool UE::UAF::FUAFAnimNode::RemoveChild(const FUAFAnimNodePtr & Child)
```

AST · строки 81–106

```
83 Ветка препроцессора — #if DO_CHECK
84   Вызывает checkf(!HasPreUpdated(), TEXT("Attempted to remove a child after PreUpdate has been called. Its children have already updated and queued their work."))
87 Если (!Child)
90   Возвращает false
93 Если (Child->Parent != this)
96   Возвращает false
99 Объявляет — const int32 ChildIndex = Children.IndexOfByKey(Child);
100 Вызывает check(ChildIndex != INDEX_NONE)
102 Вызывает Child->ClearParent()
104 Вызывает Children.RemoveAt(ChildIndex, EAllowShrinking::No)
105 Возвращает true
```

<a id="sym-346204"></a>

## UE::UAF::FUAFAnimNode::RemoveChildAt

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNode.cpp, строка 108 · function

```
void UE::UAF::FUAFAnimNode::RemoveChildAt(int32 ChildIndex)
```

AST · строки 108–120

```
110 Ветка препроцессора — #if DO_CHECK
111   Вызывает checkf(!HasPreUpdated(), TEXT("Attempted to remove a child after PreUpdate has been called. Its children have already updated and queued their work."))
114 Если (FUAFAnimNodePtr& Child = Children[ChildIndex])
116   Вызывает Child->ClearParent()
119 Вызывает Children.RemoveAt(ChildIndex, EAllowShrinking::No)
```

<a id="sym-346205"></a>

## UE::UAF::FUAFAnimNode::SetChildAt

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNode.cpp, строка 122 · function

```
void UE::UAF::FUAFAnimNode::SetChildAt(int32 ChildIndex,const FUAFAnimNodePtr & Child)
```

AST · строки 122–141

```
124 Вызывает checkf(!Child || !Children.Contains(Child), TEXT("Attempting to add a duplicate child entry."))
126 Если (FUAFAnimNodePtr& PrevChild = Children[ChildIndex])
128   Ветка препроцессора — #if DO_CHECK
129     Вызывает checkf(!HasPreUpdated(), TEXT("Attempted to replace a child after PreUpdate has been called. Its children have already updated and queued their work."))
131   Вызывает PrevChild->ClearParent()
134 Если (Child)
136   Вызывает checkf(Child->Parent == nullptr, TEXT("Attempting to add a child that already has a parent."))
137   Вызывает Child->SetParent(this)
140 Записывает в Children[ChildIndex] значение Child
```

<a id="sym-346206"></a>

## UE::UAF::FUAFAnimNode::PreUpdate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNode.cpp, строка 143 · function

```
void UE::UAF::FUAFAnimNode::PreUpdate(FUAFAnimGraphUpdateContext & GraphContext)
```

AST · строки 143–146

```
144 Пустое тело функции.
```

<a id="sym-346207"></a>

## UE::UAF::FUAFAnimNode::PostUpdate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNode.cpp, строка 148 · function

```
void UE::UAF::FUAFAnimNode::PostUpdate(FUAFAnimGraphUpdateContext & GraphContext)
```

AST · строки 148–151

```
149 Пустое тело функции.
```

<a id="sym-346208"></a>

## UE::UAF::FUAFAnimNode::QueueForDestruction

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNode.cpp, строка 153 · function

```
void UE::UAF::FUAFAnimNode::QueueForDestruction()
```

AST · строки 153–165

```
155 Объявляет — FUAFAnimGraphUpdateContext* UpdateContext = FUAFAnimGraphUpdateContext::GetCurrentFromTLS();
156 Вызывает checkf(UpdateContext != nullptr, TEXT("Attempting to destroy an anim node without a live update context is not allowed."))
158 Ветка препроцессора — #if DO_CHECK
159   Вызывает checkf(!HasPreUpdated(), TEXT("Attempted to destroy an anim node after PreUpdate has been called. It has already updated and queued its work."))
160   Записывает в bIsPendingDestroy значение true
164 Вызывает UpdateContext->QueueForDestruction(this)
```

<a id="sym-346209"></a>

## UE::UAF::FUAFAnimNode::GetDebugName

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNode.cpp, строка 168 · function

```
FString UE::UAF::FUAFAnimNode::GetDebugName() const
```

AST · строки 168–172

```
170 Объявляет — static const FString Name("Anim Node");
171 Возвращает Name
```

<a id="sym-346210"></a>

## UE::UAF::FUAFAnimNode::GetDebugStruct

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNode.cpp, строка 174 · function

```
UStruct * UE::UAF::FUAFAnimNode::GetDebugStruct() const
```

Возвращает результат FUAFAnimNodeData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает FUAFAnimNodeData::StaticStruct()
```

<a id="sym-346211"></a>

## UE::UAF::FUAFAnimNodeData::CreateInstance

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNodeData.cpp, строка 9 · function

```
FUAFAnimNodePtr UE::UAF::FUAFAnimNodeData::CreateInstance(FUAFAnimGraphUpdateContext & Context) const
```

AST · строки 9–13

```
11 Вызывает ensureMsgf(false, TEXT("AnimNode CreateInstance Unimplemented!!"))
12 Возвращает nullptr
```

<a id="sym-346212"></a>

## UE::UAF::FUAFAnimNodeDataEx::Build

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNodeDataEx.cpp, строка 17 · function

```
void UE::UAF::FUAFAnimNodeDataEx::Build(const TInstancedStruct<FUAFAnimNodeData> & Base,const TArray<TInstancedStruct<FUAFModifierAnimNodeData>> & Modifiers)
```

AST · строки 17–65

```
19 Записывает в BakedNode значение Base
21 Перебор — for (const TInstancedStruct<FUAFModifierAnimNodeData>& Modifier : Modifiers)
23   Если (!Modifier.IsValid())
26     Переходит к следующей итерации — continue;
30   Объявляет — TInstancedStruct<FUAFModifierAnimNodeData> NewBase = Modifier;
32   Ветка препроцессора — #if WITH_EDITORONLY_DATA
34     Записывает в NewBase->bShowChildren значение true
38   Объявляет — const FProperty* ChildProperty = Modifier.GetScriptStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FUAFModifierAnimNodeData, Child));
39   Вызывает check(ChildProperty != nullptr)
41   Объявляет — FInstancedStruct* NestedStruct = ChildProperty->ContainerPtrToValuePtr<FInstancedStruct>(NewBase.GetMutableMemory(), 0);
42   Записывает в *NestedStruct значение (const FInstancedStruct&)BakedNode
45   Записывает в BakedNode значение MoveTemp(NewBase)
48 Ветка препроцессора — #if WITH_EDITORONLY_DATA
49   Записывает в BaseNode значение Base
50   Записывает в ModifierNodes значение Modifiers
51   Записывает в bShowBakedNode значение Private::GShowBakedAnimNodeData
53   Перебор — for (TInstancedStruct<FUAFModifierAnimNodeData>& Modifier : ModifierNodes)
55     Если (!Modifier.IsValid())
58       Переходит к следующей итерации — continue;
62     Записывает в Modifier->bShowChildren значение false
```

<a id="sym-346213"></a>

## UE::UAF::FUAFAnimNodeDataEx::Refresh

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNodeDataEx.cpp, строка 68 · function

```
void UE::UAF::FUAFAnimNodeDataEx::Refresh()
```

Передаёт управление Build с аргументами BaseNode, ModifierNodes. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает Build(BaseNode, ModifierNodes)
```

<a id="sym-346214"></a>

## UE::UAF::FUAFAnimNodeDataEx::PostSerialize

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNodeDataEx.cpp, строка 73 · function

```
void UE::UAF::FUAFAnimNodeDataEx::PostSerialize(const FArchive & Ar)
```

AST · строки 73–79

```
75 Если (Ar.IsLoading())
77   Вызывает Refresh()
```

<a id="sym-346215"></a>

## UE::UAF::FUAFAnimNodeDataEx::ImportTextItem

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNodeDataEx.cpp, строка 81 · function

```
bool UE::UAF::FUAFAnimNodeDataEx::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

AST · строки 81–91

```
85 Объявляет — const bool bAllowNativeOverride = false;
86 Объявляет — const TCHAR* Result = StaticStruct()->ImportText(Buffer, this, Parent, PortFlags, ErrorText, StaticStruct()->GetName(), bAllowNativeOverride);
88 Вызывает Refresh()
90 Возвращает Result != nullptr
```

<a id="sym-346216"></a>

## UE::UAF::FUAFAnimNodeReferenceCollector::~FUAFAnimNodeReferenceCollector

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNodeReferenceCollector.cpp, строка 7 · function

```
UE::UAF::FUAFAnimNodeReferenceCollector::~FUAFAnimNodeReferenceCollector()
```

AST · строки 7–10

```
9 Вызывает checkf(AnimNodes.IsEmpty(), TEXT("Destroying reference collector while it still holds references"))
```

<a id="sym-346217"></a>

## UE::UAF::FUAFAnimNodeReferenceCollector::RegisterWithGC

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNodeReferenceCollector.cpp, строка 12 · function

```
void UE::UAF::FUAFAnimNodeReferenceCollector::RegisterWithGC(FUAFAnimNode * AnimNode,AddReferencedObjectsFn GCFn)
```

AST · строки 12–28

```
14 Вызывает checkf(AnimNode, TEXT("Cannot register a null anim node"))
15 Вызывает checkf(GCFn, TEXT("Cannot register a null GC function"))
17 Если (!AnimNodes.IsEmpty() && AnimNodes.Last().AnimNode == AnimNode)
20   Записывает в AnimNodes.Last().GCFn значение GCFn
22 Иначе
24   Вызывает checkf(!AnimNodes.ContainsByPredicate([AnimNode](const FEntry& Entry) { return Entry.AnimNode == AnimNode; }), TEXT("Cannot register the same anim node twice"))
26   Вызывает AnimNodes.Add(FEntry{ AnimNode, GCFn })
```

<a id="sym-346218"></a>

## UE::UAF::FUAFAnimNodeReferenceCollector::RegisterWithGC::__anon6adcc3f00102

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNodeReferenceCollector.cpp, строка 24 · function

```
UE::UAF::FUAFAnimNodeReferenceCollector::RegisterWithGC::__anon6adcc3f00102(const FEntry& Entry)
```

Лямбда AST · строки 24–24

```
24 Захват лямбды — [AnimNode]
24 Возвращает Entry.AnimNode == AnimNode
```

<a id="sym-346219"></a>

## UE::UAF::FUAFAnimNodeReferenceCollector::UnregisterWithGC

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNodeReferenceCollector.cpp, строка 30 · function

```
void UE::UAF::FUAFAnimNodeReferenceCollector::UnregisterWithGC(FUAFAnimNode * AnimNode)
```

AST · строки 30–36

```
32 Объявляет — const int32 NodeIndex = AnimNodes.IndexOfByPredicate([AnimNode](const FEntry& Entry) { return Entry.AnimNode == AnimNode; });
33 Вызывает checkf(NodeIndex != INDEX_NONE, TEXT("Cannot unregister an unknown anim node"))
35 Вызывает AnimNodes.RemoveAtSwap(NodeIndex, EAllowShrinking::No)
```

<a id="sym-346220"></a>

## UE::UAF::FUAFAnimNodeReferenceCollector::UnregisterWithGC::__anon6adcc3f00202

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNodeReferenceCollector.cpp, строка 32 · function

```
UE::UAF::FUAFAnimNodeReferenceCollector::UnregisterWithGC::__anon6adcc3f00202(const FEntry& Entry)
```

Лямбда AST · строки 32–32

```
32 Захват лямбды — [AnimNode]
32 Возвращает Entry.AnimNode == AnimNode
```

<a id="sym-346221"></a>

## UE::UAF::FUAFAnimNodeReferenceCollector::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNodeReferenceCollector.cpp, строка 38 · function

```
void UE::UAF::FUAFAnimNodeReferenceCollector::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 38–44

```
40 Перебор — for (const FEntry& Entry : AnimNodes)
42   Вызывает (*Entry.GCFn)(Entry.AnimNode, Collector)
```

<a id="sym-346222"></a>

## UE::UAF::FUAFAnimNodeReferenceCollector::GetReferencerName

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNodeReferenceCollector.cpp, строка 46 · function

```
FString UE::UAF::FUAFAnimNodeReferenceCollector::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "UAF Anim Node Reference Collector". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает TEXT("UAF Anim Node Reference Collector")
```

<a id="sym-346223"></a>

## UE::UAF::TraceAnimOps

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNodeTrace.cpp, строка 47 · function

```
void UE::UAF::TraceAnimOps(const TArray<FUAFAnimOp * > & AnimOps,const FUAFAssetInstance & RootGraph,const UObject * OuterObject)
```

AST · строки 47–72

```
49 Объявляет — uint64 InstanceId = RootGraph.GetUniqueId();
51 Объявляет — double RecordingTime = 0;
52 Если (OuterObject)
54   Записывает в RecordingTime значение FObjectTrace::GetWorldElapsedTime(OuterObject->GetWorld())
57 Объявляет — TArray<uint8> ArchiveData;
58 Объявляет — FMemoryWriter WriterArchive(ArchiveData);
59 Объявляет — FObjectAsTraceIdProxyArchive Archive(WriterArchive);
61 Объявляет — static const FUAFInstancedAnimOpList Defaults;
62 Объявляет — FUAFInstancedAnimOpList InstancedAnimOpList(AnimOps);
63 Вызывает FUAFInstancedAnimOpList::StaticStruct()->SerializeItem(Archive, &InstancedAnimOpList, &Defaults)
65 Операция — UE_TRACE_LOG(UAFAnimNode, AnimOpList, UAFChannel) << AnimOpList.Cycle(FPlatformTime::Cycles64()) << AnimOpList.OuterObjectId(FObjectTrace::GetObjectId(OuterObject)) << AnimOpList.RecordingTime(RecordingTime) << AnimOpList.InstanceId(InstanceId) << AnimOpList.ListData(ArchiveData.GetData(), ArchiveData.Num())
```

<a id="sym-346224"></a>

## UE::UAF::TraceAnimNode

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNodeTrace.cpp, строка 74 · function

```
void UE::UAF::TraceAnimNode(FUAFAnimGraphUpdateContext & Context,FUAFAnimNode * Node)
```

AST · строки 74–107

```
76 Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(UAFChannel))
78   Если (FUAFAnimGraphUpdateContext* UpdateContext = FUAFAnimGraphUpdateContext::GetCurrentFromTLS())
80     Если (Node->GetDebugInstanceId() == 0)
82       Вызывает Node->SetDebugInstanceId(FObjectTrace::AllocateInstanceId())
85     Вызывает TRACE_INSTANCE(UpdateContext->GetHostObject(), Node->GetDebugInstanceId(), UpdateContext->GetOuterDebugInstanceId(), Node->GetDebugStruct(), Node->GetDebugName())
87     Объявляет — double RecordingTime = 0;
88     Если (Context.GetHostObject())
90       Записывает в RecordingTime значение FObjectTrace::GetWorldElapsedTime(Context.GetHostObject()->GetWorld())
92     Объявляет — uint64 ParentNodeId = 0;
93     Если (Node->GetParent())
95       Записывает в ParentNodeId значение Node->GetParent()->GetDebugInstanceId()
98     Операция — UE_TRACE_LOG(UAFAnimNode, AnimNodeUpdate, UAFChannel) << AnimNodeUpdate.Cycle(FPlatformTime::Cycles64()) << AnimNodeUpdate.RecordingTime(RecordingTime) << AnimNodeUpdate.NodeId(Node->GetDebugInstanceId()) << AnimNodeUpdate.ParentNodeId(ParentNodeId) << AnimNodeUpdate.RootGraphId(Context.GetOuterDebugInstanceId()) << AnimNodeUpdate.TotalWeight(Node->GetTotalWeight())
```

<a id="sym-346225"></a>

## UE::UAF::TraceAnimNodeValue

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNodeTrace.cpp, строка 109 · function

```
void UE::UAF::TraceAnimNodeValue(FUAFAnimGraphUpdateContext & Context,FUAFAnimNode * Node,EPropertyBagPropertyType Type,const UScriptStruct * StructType,FName PropertyName,TConstArrayView<uint8> Value)
```

AST · строки 109–145

```
111 Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(UAFChannel))
113   Если (FUAFAnimGraphUpdateContext* UpdateContext = FUAFAnimGraphUpdateContext::GetCurrentFromTLS())
115     Если (Node->GetDebugInstanceId() == 0)
117       Вызывает Node->SetDebugInstanceId(FObjectTrace::AllocateInstanceId())
120     Объявляет — double RecordingTime = 0;
121     Если (Context.GetHostObject())
123       Записывает в RecordingTime значение FObjectTrace::GetWorldElapsedTime(Context.GetHostObject()->GetWorld())
126     Объявляет — uint32 NameId = FAnimTrace::OutputName(PropertyName);
127     Объявляет — uint64 StructId = 0;
128     Если (StructType)
130       Вызывает TRACE_TYPE(StructType)
131       Записывает в StructId значение FObjectTrace::GetObjectId(StructType)
134     Операция — UE_TRACE_LOG(UAFAnimNode, AnimNodeValue, UAFChannel) << AnimNodeValue.Cycle(FPlatformTime::Cycles64()) << AnimNodeValue.RecordingTime(RecordingTime) << AnimNodeValue.NodeId(Node->GetDebugInstanceId()) << AnimNodeValue.RootGraphId( Context.GetOuterDebugInstanceId()) << AnimNodeValue.Type(static_cast<uint8>(Type)) << AnimNodeValue.StructType(StructId) << AnimNodeValue.NameId(NameId) << AnimNodeValue.Value(Value.GetData(), Value.Num())
```

<a id="sym-346226"></a>

## UE::UAF::TraceAnimNodeValue

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNodeTrace.cpp, строка 147 · function

```
void UE::UAF::TraceAnimNodeValue(FUAFAnimGraphUpdateContext & Context,FUAFAnimNode * Node,FName PropertyName,bool Value)
```

AST · строки 147–150

```
149 Вызывает TraceAnimNodeValue(Context, Node, EPropertyBagPropertyType::Bool, nullptr, PropertyName, TConstArrayView<uint8>(reinterpret_cast<uint8*>(&Value), sizeof(bool)))
```

<a id="sym-346227"></a>

## UE::UAF::TraceAnimNodeValue

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNodeTrace.cpp, строка 152 · function

```
void UE::UAF::TraceAnimNodeValue(FUAFAnimGraphUpdateContext & Context,FUAFAnimNode * Node,FName PropertyName,double Value)
```

AST · строки 152–155

```
154 Вызывает TraceAnimNodeValue(Context, Node, EPropertyBagPropertyType::Double, nullptr, PropertyName, TConstArrayView<uint8>(reinterpret_cast<uint8*>(&Value), sizeof(double)))
```

<a id="sym-346228"></a>

## UE::UAF::TraceAnimNodeValue

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNodeTrace.cpp, строка 157 · function

```
void UE::UAF::TraceAnimNodeValue(FUAFAnimGraphUpdateContext & Context,FUAFAnimNode * Node,FName PropertyName,const FStructView Value)
```

AST · строки 157–168

```
159 Если (const UScriptStruct* StructType = Value.GetScriptStruct())
161   Объявляет — TArray<uint8> ArchiveData;
162   Объявляет — FMemoryWriter WriterArchive(ArchiveData);
163   Объявляет — FObjectAsTraceIdProxyArchive Archive(WriterArchive);
164   Вызывает StructType->SerializeBin(Archive, Value.GetMemory())
166   Вызывает TraceAnimNodeValue(Context, Node, EPropertyBagPropertyType::Struct, StructType, PropertyName, ArchiveData)
```

<a id="sym-346229"></a>

## UE::UAF::TraceAnimNodeValue

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNodeTrace.cpp, строка 170 · function

```
void UE::UAF::TraceAnimNodeValue(FUAFAnimGraphUpdateContext & Context,FUAFAnimNode * Node,FName PropertyName,const UObject * Value)
```

AST · строки 170–174

```
172 Объявляет — uint64 ObjectId = FObjectTrace::GetObjectId(Value);
173 Вызывает TraceAnimNodeValue(Context, Node, EPropertyBagPropertyType::Object, nullptr, PropertyName, TConstArrayView<uint8>(reinterpret_cast<uint8*>(&ObjectId), sizeof(uint64)))
```

<a id="sym-346230"></a>

## UE::UAF::Private::FUAFUpdateNodeEntry::FUAFUpdateNodeEntry

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNodeUpdate.cpp, строка 45 · prototype

```
UE::UAF::Private::FUAFUpdateNodeEntry::FUAFUpdateNodeEntry(FUAFAnimNode * InNode,EUAFUpdateStep InDesiredStep,FUAFUpdateNodeEntry * InPrevStackEntry=nullptr)
```

[Разбор связанной реализации](symbols-0347.md#sym-346231)

<a id="sym-346231"></a>

## UE::UAF::Private::FUAFUpdateNodeEntry::FUAFUpdateNodeEntry

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNodeUpdate.cpp, строка 48 · function

```
UE::UAF::Private::FUAFUpdateNodeEntry::FUAFUpdateNodeEntry(FUAFAnimNode * InNode,EUAFUpdateStep InDesiredStep,FUAFUpdateNodeEntry * InPrevStackEntry)
```

AST · строки 48–53

```
49 Инициализирует — : Node(InNode) , DesiredStep(InDesiredStep) , PrevStackEntry(InPrevStackEntry)
52 Пустое тело функции.
```

<a id="sym-346232"></a>

## UE::UAF::FUAFAnimGraphUpdateContext::FUAFAnimGraphUpdateContext

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNodeUpdate.cpp, строка 64 · function

```
UE::UAF::FUAFAnimGraphUpdateContext::FUAFAnimGraphUpdateContext(UObject * InHostObject,FUAFAssetInstance * InVariablesOwner,uint64 InOuterDebugInstanceId,FUAFAnimNodeReferenceCollector & InGCReferences,float InDeltaTime)
```

AST · строки 64–86

```
65 Инициализирует — : PreviousContext(Private::GCurrentUpdateContext) , HostObject(InHostObject) , VariablesOwner(InVariablesOwner) , DeltaTime(InDeltaTime) , UpdateDeltaTime(InDeltaTime) , GCReferences(InGCReferences) #if UAF_TRACE_ENABLED , OuterDebugInstanceId(InOuterDebugInstanceId)
75 Записывает в Private::GCurrentUpdateContext значение this
77 Ветка препроцессора — #if DO_CHECK
78   Записывает в UpdateCounter значение Private::GCurrentAnimNodeUpdateCounter.fetch_add(1, std::memory_order_relaxed)
80   Если (UpdateCounter == 0)
83     Записывает в UpdateCounter значение Private::GCurrentAnimNodeUpdateCounter.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-346233"></a>

## UE::UAF::FUAFAnimGraphUpdateContext::~FUAFAnimGraphUpdateContext

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNodeUpdate.cpp, строка 88 · function

```
UE::UAF::FUAFAnimGraphUpdateContext::~FUAFAnimGraphUpdateContext()
```

AST · строки 88–106

```
90 Вызывает checkf(PreviousPlayRateStack.IsEmpty(), TEXT("A play rate was pushed and not popped."))
94 Цикл с условием — while (!NodesPendingDestruction.IsEmpty())
96   Объявляет — FUAFAnimNode* Node = NodesPendingDestruction.Pop(EAllowShrinking::No);
98   Ветка препроцессора — #if DO_CHECK
99     Вызывает check(Node->bIsPendingDestroy)
102   Операция — delete Node
105 Записывает в Private::GCurrentUpdateContext значение PreviousContext
```

<a id="sym-346234"></a>

## UE::UAF::FUAFAnimGraphUpdateContext::GetCurrentFromTLS

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNodeUpdate.cpp, строка 108 · function

```
FUAFAnimGraphUpdateContext * UE::UAF::FUAFAnimGraphUpdateContext::GetCurrentFromTLS()
```

AST · строки 108–111

```
110 Возвращает Private::GCurrentUpdateContext
```

<a id="sym-346235"></a>

## UE::UAF::FUAFAnimGraphUpdateContext::PushPlayRate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNodeUpdate.cpp, строка 113 · function

```
void UE::UAF::FUAFAnimGraphUpdateContext::PushPlayRate(float PlayRate)
```

AST · строки 113–123

```
116 Вызывает PreviousPlayRateStack.Push(CurrentPlayRate)
119 Обновляет CurrentPlayRate операцией *= с PlayRate
122 Записывает в DeltaTime значение UpdateDeltaTime * CurrentPlayRate
```

<a id="sym-346236"></a>

## UE::UAF::FUAFAnimGraphUpdateContext::PopPlayRate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNodeUpdate.cpp, строка 125 · function

```
void UE::UAF::FUAFAnimGraphUpdateContext::PopPlayRate()
```

AST · строки 125–134

```
127 Вызывает checkf(!PreviousPlayRateStack.IsEmpty(), TEXT("Attempting to pop a play rate when none was pushed."))
130 Записывает в CurrentPlayRate значение PreviousPlayRateStack.Pop(EAllowShrinking::No)
133 Записывает в DeltaTime значение UpdateDeltaTime * CurrentPlayRate
```

<a id="sym-346237"></a>

## UE::UAF::FUAFAnimGraphUpdateContext::QueueForDestruction

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNodeUpdate.cpp, строка 136 · function

```
void UE::UAF::FUAFAnimGraphUpdateContext::QueueForDestruction(FUAFAnimNode * AnimNode)
```

Передаёт управление NodesPendingDestruction.Push с аргументами AnimNode. Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает NodesPendingDestruction.Push(AnimNode)
```

<a id="sym-346238"></a>

## UE::UAF::UpdateGraph

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNodeUpdate.cpp, строка 141 · function

```
TArray<FUAFAnimOp * > UE::UAF::UpdateGraph(FUAFAnimGraphUpdateContext & UpdateContext,FUAFAnimNode & RootNode)
```

AST с фрагментами · строки 141–287

```
143 Объявляет — using namespace Private;
145 Вызывает SCOPED_NAMED_EVENT(AnimNode_UpdateGraph, FColor::Orange)
147 Объявляет — FMemStack& MemStack = FMemStack::Get();
148 Объявляет — FMemMark Mark(MemStack);
150 Объявляет — TArray<FUAFAnimOp*, TMemStackAllocator<>> AnimOps;
151 Вызывает AnimOps.Reserve(32)
154 Вызывает RootNode.SetTotalWeight(1.0f)
157 Объявляет — FUAFUpdateNodeEntry RootEntry(&RootNode, EUAFUpdateStep::PreUpdate);
158 Объявляет — FUAFUpdateNodeEntry* NodesPendingUpdateStackTop = &RootEntry;
161 Объявляет — FUAFUpdateNodeEntry* FreeEntryList = nullptr;
164 Цикл с условием — while (NodesPendingUpdateStackTop != nullptr)
167   Объявляет — FUAFUpdateNodeEntry* Entry = NodesPendingUpdateStackTop;
168   Объявляет — FUAFAnimNode* CurrentNode = Entry->Node;
170   Если (Entry->DesiredStep == EUAFUpdateStep::PreUpdate)
172     Ветка препроцессора — #if DO_CHECK
173       Вызывает checkf(CurrentNode->PreUpdateCounter == CurrentNode->PostUpdateCounter, TEXT("Pre/Post update counters mismatch."))
176     Вызывает UAF_TRACE_ANIMNODE(UpdateContext, CurrentNode)
179     Вызывает CurrentNode->PreUpdate(UpdateContext)
181     Ветка препроцессора — #if DO_CHECK
182       Записывает в CurrentNode->PreUpdateCounter значение UpdateContext.GetUpdateCounter()
187     Если (FUAFAnimOp* AnimOp = CurrentNode->GetPreAnimOp())
187       Операция — [[unlikely]] { AnimOps.Add(AnimOp); }
194     Записывает в Entry->DesiredStep значение EUAFUpdateStep::PostUpdate
197     Объявляет — const TArray<FUAFAnimNodePtr, TInlineAllocator<2>>& Children = CurrentNode->GetChildren();
199     Объявляет — const int32 NumChildren = Children.Num();
200     Цикл — for (int32 ChildIndex = NumChildren - 1; ChildIndex >= 0; --ChildIndex)
202       Объявляет — const FUAFAnimNodePtr& Child = Children[ChildIndex];
203       Если (!Child)
203         Операция — [[unlikely]] { // Skip null entries continue; }
211       Объявляет — FUAFUpdateNodeEntry* ChildEntry;
212       Если (FreeEntryList != nullptr)
212         Операция — [[likely]] { // Grab an entry from the free list ChildEntry = FreeEntryList; FreeEntryList = ChildEntry->NextFreeEntry; ChildEntry->Node = Child.GetReference(); ChildEntry->DesiredStep = EUAFUpdateStep::PreUpdate; ChildEntry->PrevStackEntry = NodesPendingUpdateStackTop; }
222       Иначе
225         Записывает в ChildEntry значение new(MemStack) FUAFUpdateNodeEntry(Child.GetReference(), EUAFUpdateStep::PreUpdate, NodesPendingUpdateStackTop)
229       Если (NumChildren == 1)
229         Операция — [[likely]] { // If we had a single child, it inherits our blend weight Child->SetTotalWeight(CurrentNode->GetTotalWeight()); }
236       Вызывает Child->SetIsBlendingOut(CurrentNode->IsBlendingOut())
238       Записывает в NodesPendingUpdateStackTop значение ChildEntry
244   Иначе
247     Вызывает CurrentNode->PostUpdate(UpdateContext)
249     Ветка препроцессора — #if DO_CHECK
250       Вызывает checkf(CurrentNode->ReferenceCount != 0, TEXT("The last reference to this node was removed during the traversal."))
251       Записывает в CurrentNode->PostUpdateCounter значение UpdateContext.GetUpdateCounter()
252       Вызывает checkf(CurrentNode->PreUpdateCounter == CurrentNode->PostUpdateCounter, TEXT("Pre/Post update counters mismatch."))
257     Если (FUAFAnimOp* AnimOp = CurrentNode->GetPostAnimOp())
257       Операция — [[likely]] { AnimOps.Add(AnimOp); }
261     Ветка препроцессора — #if DO_CHECK
262       Операция — else { checkf(Entry->Node->GetNumChildren() != 0, TEXT("Leaf nodes without children must have a PostAnimOp to produce an output.")); }
269     Записывает в CurrentNode->bIsNewlyRelevant значение false
272     Записывает в NodesPendingUpdateStackTop значение Entry->PrevStackEntry
275     Записывает в Entry->NextFreeEntry значение FreeEntryList
276     Записывает в FreeEntryList значение Entry
284 Записывает в RootNode.bIsNewlyRelevant значение false
286 Возвращает TArray<FUAFAnimOp*>(AnimOps)
```

<a id="sym-346239"></a>

## UE::UAF::FUAFEvaluateValuesArgs::FUAFEvaluateValuesArgs

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNodeUpdate.cpp, строка 289 · function

```
UE::UAF::FUAFEvaluateValuesArgs::FUAFEvaluateValuesArgs(UAbstractSkeletonSetBinding & InSkeletonSetBinding,FName InSkeletonSetName,USkeletalMesh * InSkeletalMesh,int32 InLOD,const TArray<FUAFAnimOp * > & InAnimOps,const FReferencePose & InReferencePose)
```

AST · строки 289–297

```
290 Инициализирует — : ReferencePose(InReferencePose) , AnimOps(InAnimOps) , SkeletonSetBinding(&InSkeletonSetBinding) , SkeletalMesh(InSkeletalMesh) , SkeletonSetName(InSkeletonSetName) , LOD(InLOD)
296 Пустое тело функции.
```

<a id="sym-346240"></a>

## UE::UAF::EvaluateValues

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNodeUpdate.cpp, строка 299 · function

```
void UE::UAF::EvaluateValues(const FUAFEvaluateValuesArgs & Args,FAnimNextGraphLODPose & OutputValues)
```

AST · строки 299–449

```
301 Вызывает SCOPED_NAMED_EVENT(AnimNode_EvaluateValues, FColor::Orange)
303 Объявляет — const UE::UAF::FReferencePose& RefPose = Args.GetReferencePose();
304 Объявляет — const TArray<FUAFAnimOp*>& AnimOps = Args.GetAnimOps();
305 Объявляет — const int32 LOD = Args.GetLOD();
306 Объявляет — UAbstractSkeletonSetBinding* Binding = Args.GetSkeletonSetBinding();
307 Объявляет — FName SetName = Args.GetSkeletonSetName();
308 Объявляет — USkeletalMesh* SkeletalMesh = Args.GetSkeletalMesh();
310 Объявляет — FUAFAnimOpValueEvaluator Evaluator(Binding, SkeletalMesh, SetName, LOD);
312 Объявляет — TUAFStack<FPoseValueBundleCoWRef>& EvaluationStack = Evaluator.GetEvaluationStack();
314 Перебор — for (FUAFAnimOp* AnimOp : AnimOps)
316   Если (EvaluationStack.Num() < AnimOp->GetNumInputs())
316     Операция — [[unlikely]] { UE_LOGF(LogAnimation, Warning, "Too few inputs provided, AnimOp will be skipped."); continue; }
322   Вызывает AnimOp->EvaluateValues(Evaluator)
325 Объявляет — const FValueSpace ExpectedValueSpace(EValueSpaceType::Local);
326 Объявляет — const FPoseValueBundle* BundleToConvert = nullptr;
328 Если (!EvaluationStack.IsEmpty())
328   Операция — [[likely]] { if (EvaluationStack.Num() > 1) [[unlikely]] { UE_LOGF(LogAnimation, Warning, "Value evaluation produced too many results, first one will be used."); } const FPoseValueBundleCoWRef* OutputBundleRef = EvaluationStack.Peek(); const FPoseValueBundle& OutputBundle = OutputBundleRef->Get(); if (!OutputBundle.IsEmpty()) [[likely]] { if (OutputBundle.GetValueSpace() == ExpectedValueSpace) [[likely]] { BundleToConvert = &OutputBundle; } else { UE_LOGF(LogAnimation, Warning, "Value evaluation produced a result not in local space, the bind pose will be used."); } } else { UE_LOGF(LogAnimation, Warning, "Value evaluation produced an empty result, the bind pose will be used."); } }
355 Объявляет — FPoseValueBundleStack DefaultValueBundle;
356 Если (BundleToConvert == nullptr)
358   Вызывает DefaultValueBundle.InitWithValueSpace(ExpectedValueSpace)
359   Записывает в BundleToConvert значение &DefaultValueBundle
365 Объявляет — const FCompactPoseBoneIndex RootCompactPoseBoneIndex(0);
368 Цикл — for (auto It = BundleToConvert->GetBoundValueMaps().CreateConstIterator(); It; ++It)
370   Объявляет — const FBoundValueMap* Map = It.GetMap();
371   Объявляет — const FAttributeTypedSetPtr& TypedSet = Map->GetTypedSet();
373   Если (const TBoundValueMap<FBoneTransformAnimationAttribute>* BoneTransforms = Cast<FBoneTransformAnimationAttribute>(Map))
375     Объявляет — const int32 NumPoseLODBones = OutputValues.LODPose.GetNumBones();
377     Цикл — for (int32 LODBoneIndex = 0; LODBoneIndex < NumPoseLODBones; ++LODBoneIndex)
379       Объявляет — const int32 SkeletonBoneIndex = RefPose.GetSkeletonBoneIndexFromLODBoneIndex(LODBoneIndex);
380       Объявляет — const FAttributeBindingIndex BoneBindingIndex = FAttributeBindingIndex(FSkeletonPoseBoneIndex(SkeletonBoneIndex));
381       Вызывает check(BoneBindingIndex.IsValid())
383       Объявляет — const FAttributeSetIndex BoneSetIndex = TypedSet->GetIndex(BoneBindingIndex);
384       Если (BoneSetIndex.IsValid())
386         Записывает в OutputValues.LODPose.LocalTransformsView[LODBoneIndex] значение (*BoneTransforms)[BoneSetIndex].Value
388       Иначе
391         Записывает в OutputValues.LODPose.LocalTransformsView[LODBoneIndex] значение RefPose.GetRefPoseTransform(LODBoneIndex)
395   Иначе
395     Если (const TBoundValueMap<FFloatAnimationAttribute>* Floats = Cast<FFloatAnimationAttribute>(Map))
397       Объявляет — const auto GetNameFromIndex = [&TypedSet](int32 CurveIndex) { return TypedSet->GetName(FAttributeSetIndex(CurveIndex)); };
402       Объявляет — const auto GetValueFromIndex = [Floats](int32 CurveIndex) { return (*Floats)[FAttributeSetIndex(CurveIndex)].Value; };
408       Вызывает UE::Anim::FCurveUtils::BuildSorted(OutputValues.Curves, Floats->Num(), GetNameFromIndex, GetValueFromIndex)
410     Иначе
413       Объявляет — const UScriptStruct* ValueType = Map->GetValueType();
414       Объявляет — const int32 NumAttributes = Map->Num();
416       Цикл — for (FAttributeSetIndex SetIndex(0); SetIndex < NumAttributes; ++SetIndex)
418         Объявляет — const UE::Anim::FAttributeId AttributeId(TypedSet->GetName(SetIndex), RootCompactPoseBoneIndex);
420         Объявляет — uint8* AttributePtr = OutputValues.Attributes.FindOrAdd(ValueType, AttributeId);
422         Вызывает Map->GetValueWithGetter(SetIndex, [AttributePtr](UScriptStruct* ValueType_, const uint8* ValuePtr) { ValueType_->CopyScriptStruct(AttributePtr, ValuePtr); })
431 Цикл — for (auto It = BundleToConvert->GetUnboundValueMaps().CreateConstIterator(); It; ++It)
433   Объявляет — const FUnboundValueMap* Map = It.GetMap();
434   Объявляет — const UScriptStruct* ValueType = Map->GetValueType();
435   Объявляет — const int32 NumValues = Map->Num();
437   Цикл — for (int32 ValueIndex = 0; ValueIndex < NumValues; ++ValueIndex)
439     Объявляет — const UE::Anim::FAttributeId AttributeId(Map->GetName(ValueIndex), RootCompactPoseBoneIndex);
441     Объявляет — uint8* AttributePtr = OutputValues.Attributes.FindOrAdd(ValueType, AttributeId);
443     Вызывает Map->GetValueWithGetter(ValueIndex, [AttributePtr](UScriptStruct* ValueType_, const uint8* ValuePtr) { ValueType_->CopyScriptStruct(AttributePtr, ValuePtr); })
```

<a id="sym-346241"></a>

## UE::UAF::EvaluateValues::__anon86774cbd0202

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNodeUpdate.cpp, строка 398 · function

```
UE::UAF::EvaluateValues::__anon86774cbd0202(int32 CurveIndex)
```

Лямбда AST · строки 398–400

```
397 Захват лямбды — [&TypedSet]
399 Возвращает TypedSet->GetName(FAttributeSetIndex(CurveIndex))
```

<a id="sym-346242"></a>

## UE::UAF::EvaluateValues::__anon86774cbd0302

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNodeUpdate.cpp, строка 403 · function

```
UE::UAF::EvaluateValues::__anon86774cbd0302(int32 CurveIndex)
```

Лямбда AST · строки 403–405

```
402 Захват лямбды — [Floats]
404 Возвращает (*Floats)[FAttributeSetIndex(CurveIndex)].Value
```

<a id="sym-346243"></a>

## UE::UAF::EvaluateValues::__anon86774cbd0402

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNodeUpdate.cpp, строка 423 · function

```
UE::UAF::EvaluateValues::__anon86774cbd0402(UScriptStruct* ValueType_, const uint8* ValuePtr)
```

Лямбда AST · строки 423–425

```
422 Захват лямбды — [AttributePtr]
424 Вызывает ValueType_->CopyScriptStruct(AttributePtr, ValuePtr)
```

<a id="sym-346244"></a>

## UE::UAF::EvaluateValues::__anon86774cbd0502

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNodeUpdate.cpp, строка 444 · function

```
UE::UAF::EvaluateValues::__anon86774cbd0502(UScriptStruct* ValueType_, const uint8* ValuePtr)
```

Лямбда AST · строки 444–446

```
443 Захват лямбды — [AttributePtr]
445 Вызывает ValueType_->CopyScriptStruct(AttributePtr, ValuePtr)
```

<a id="sym-346245"></a>

## UE::UAF::EvaluateNotifies

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNodeUpdate.cpp, строка 451 · function

```
TArray<FAnimNotifyEventReference> UE::UAF::EvaluateNotifies(const TArray<FUAFAnimOp * > & AnimOps)
```

AST · строки 451–469

```
453 Вызывает SCOPED_NAMED_EVENT(AnimNode_EvaluateNotifies, FColor::Orange)
455 Объявляет — FUAFAnimOpNotifyEvaluator Evaluator;
457 Перебор — for (FUAFAnimOp* AnimOp : AnimOps)
459   Если (!AnimOp->HasEvaluateNotifies())
459     Операция — [[likely]] { // We skip AnimOps that don't implement EvaluateNotifies since most of them don't continue; }
465   Вызывает AnimOp->EvaluateNotifies(Evaluator)
468 Возвращает Evaluator.GetNotifies()
```

<a id="sym-346246"></a>

## UE::UAF::EvaluateSyncContributors

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFAnimNodeUpdate.cpp, строка 471 · function

```
TArray<FUAFSyncContributor> UE::UAF::EvaluateSyncContributors(const TArray<FUAFAnimOp * > & AnimOps)
```

AST · строки 471–477

```
473 Вызывает SCOPED_NAMED_EVENT(AnimNode_EvaluateSyncContributors, FColor::Orange)
476 Возвращает TArray<FUAFSyncContributor>()
```

<a id="sym-346247"></a>

## UE::UAF::FUAFModifierAnimNode::FUAFModifierAnimNode

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFModifierAnimNode.cpp, строка 11 · function

```
UE::UAF::FUAFModifierAnimNode::FUAFModifierAnimNode(FUAFAnimGraphUpdateContext & Context)
```

AST · строки 11–16

```
12 Инициализирует — : FUAFAnimNode(Context)
15 Вызывает AddChild(nullptr)
```

<a id="sym-346248"></a>

## UE::UAF::FUAFModifierAnimNode::InitializeModifier

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFModifierAnimNode.cpp, строка 18 · function

```
void UE::UAF::FUAFModifierAnimNode::InitializeModifier(FUAFAnimGraphUpdateContext & Context,const FUAFModifierAnimNodeData & ModifierData)
```

Передаёт управление InitializeModifier с аргументами Context, ModifierData.Child. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает InitializeModifier(Context, ModifierData.Child)
```

<a id="sym-346249"></a>

## UE::UAF::FUAFModifierAnimNode::InitializeModifier

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFModifierAnimNode.cpp, строка 23 · function

```
void UE::UAF::FUAFModifierAnimNode::InitializeModifier(FUAFAnimGraphUpdateContext & Context,const TInstancedStruct<FUAFAnimNodeData> & Child)
```

AST · строки 23–37

```
25 Если (const FUAFAnimNodeData* ChildData = Child.GetPtr())
27   Если (FUAFAnimNodePtr ChildInstance = ChildData->CreateInstance(Context))
29     Вызывает SetChild(MoveTemp(ChildInstance))
33 Если (!HasChild())
35   Вызывает SetPostAnimOp(FUAFNullAnimOp::Get())
```

<a id="sym-346250"></a>

## UE::UAF::FUAFModifierAnimNode::InitializeModifier

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFModifierAnimNode.cpp, строка 39 · function

```
void UE::UAF::FUAFModifierAnimNode::InitializeModifier(FUAFAnimGraphUpdateContext & Context,const FUAFAnimNodePtr & Child)
```

AST · строки 39–49

```
41 Если (Child)
43   Вызывает SetChild(Child)
45 Иначе
47   Вызывает SetPostAnimOp(FUAFNullAnimOp::Get())
```

<a id="sym-346251"></a>

## UE::UAF::FUAFModifierAnimNode::GetInterface

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFModifierAnimNode.cpp, строка 51 · function

```
void * UE::UAF::FUAFModifierAnimNode::GetInterface(FUAFAnimNodeInterfaceId Id)
```

AST · строки 51–59

```
53 Если (const FUAFAnimNodePtr& Child = GetFirstChild())
55   Возвращает Child->GetInterface(Id)
58 Возвращает nullptr
```

<a id="sym-346252"></a>

## UE::UAF::FUAFTransitionNodeData::CreateInstance

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodeCore/UAFTransitionNodeData.cpp, строка 9 · function

```
FUAFAnimNodePtr UE::UAF::FUAFTransitionNodeData::CreateInstance(FUAFAnimGraphUpdateContext & Context,FUAFAnimNodePtr Source,FUAFAnimNodePtr Target) const
```

AST · строки 9–13

```
11 Вызывает ensureMsgf(false, TEXT("FUAFTransitionNodeData CreateInstance Unimplemented!!"))
12 Возвращает nullptr
```

<a id="sym-346253"></a>

## UE::UAF::FUAFInputValueAnimOp::ConvertLODPoseToValueBundle

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/InputValueAnimNode.cpp, строка 21 · function

```
void UE::UAF::FUAFInputValueAnimOp::ConvertLODPoseToValueBundle(const FAnimNextGraphLODPose & InputPose,const TReferencePose<FDefaultAllocator,FDefaultSetAllocator> * TargetRefPose,FPoseValueBundleStack & OutValueBundle)
```

AST · строки 21–84

```
26 Объявляет — const FLODPoseHeap& SourcePose = InputPose.LODPose;
27 Объявляет — const FReferencePose* SourceRefPose = SourcePose.RefPose;
30 Объявляет — const bool bNeedsRemap = SourceRefPose != nullptr && TargetRefPose != nullptr && FRemapPoseDataPool::NeedsRemapping(*SourceRefPose, *TargetRefPose);
34 Объявляет — const FLODPose* PoseToConvert = &SourcePose;
35 Объявляет — FLODPoseHeap RemappedPose;
37 Если (bNeedsRemap)
39   Объявляет — const FRemapPoseData& RemapData = FRemapPoseDataPool::Get().GetRemapData(*SourceRefPose, *TargetRefPose);
40   Вызывает RemapData.RemapPose(SourcePose, RemappedPose)
41   Записывает в PoseToConvert значение &RemappedPose
44 Вызывает OutValueBundle.InitWithValueSpace(FValueSpace(EValueSpaceType::Local))
45 Объявляет — FPoseValueBundle& Pose = FPoseValueBundle::From(OutValueBundle);
48 Если (TBoundValueMap<FBoneTransformAnimationAttribute>* BoneTransforms = Pose.FindBoneTransforms())
50   Объявляет — const FAttributeTypedSetPtr& TypedSet = BoneTransforms->GetTypedSet();
51   Объявляет — const FReferencePose& RefPose = PoseToConvert->GetRefPose();
52   Объявляет — const int32 NumLODBones = PoseToConvert->GetNumBones();
54   Цикл — for (int32 LODBoneIndex = 0; LODBoneIndex < NumLODBones; ++LODBoneIndex)
56     Объявляет — const int32 SkeletonBoneIndex = RefPose.GetSkeletonBoneIndexFromLODBoneIndex(LODBoneIndex);
57     Объявляет — const FAttributeBindingIndex BoneBindingIndex = FAttributeBindingIndex(FSkeletonPoseBoneIndex(SkeletonBoneIndex));
58     Если (BoneBindingIndex.IsValid())
60       Объявляет — const FAttributeSetIndex BoneSetIndex = TypedSet->GetIndex(BoneBindingIndex);
61       Если (BoneSetIndex.IsValid())
63         Записывает в (*BoneTransforms)[BoneSetIndex].Value значение PoseToConvert->LocalTransformsView[LODBoneIndex]
70 Если (TBoundValueMap<FFloatAnimationAttribute>* FloatCurves = Pose.FindFloatCurves())
72   Объявляет — const FAttributeTypedSetPtr& TypedSet = FloatCurves->GetTypedSet();
73   Объявляет — const FBlendedHeapCurve& Curves = InputPose.Curves;
75   Вызывает Curves.ForEachElement([&FloatCurves, &TypedSet](const auto& CurveElement) { const FAttributeSetIndex CurveSetIndex = TypedSet->FindIndex(CurveElement.Name); if (CurveSetIndex.IsValid()) { (*FloatCurves)[CurveSetIndex].Value = CurveElement.Value; } })
```

<a id="sym-346254"></a>

## UE::UAF::FUAFInputValueAnimOp::ConvertLODPoseToValueBundle::__anon044135f50102

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/InputValueAnimNode.cpp, строка 76 · function

```
UE::UAF::FUAFInputValueAnimOp::ConvertLODPoseToValueBundle::__anon044135f50102(const auto& CurveElement)
```

Лямбда AST · строки 76–82

```
75 Захват лямбды — [&FloatCurves, &TypedSet]
77 Объявляет — const FAttributeSetIndex CurveSetIndex = TypedSet->FindIndex(CurveElement.Name);
78 Если (CurveSetIndex.IsValid())
80   Записывает в (*FloatCurves)[CurveSetIndex].Value значение CurveElement.Value
```

<a id="sym-346255"></a>

## UE::UAF::FUAFInputValueAnimOp::FUAFInputValueAnimOp

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/InputValueAnimNode.cpp, строка 90 · function

```
UE::UAF::FUAFInputValueAnimOp::FUAFInputValueAnimOp()
```

AST · строки 90–94

```
91 Инициализирует — : FUAFAnimOp(0)
93 Вызывает InitializeAs<FUAFInputValueAnimOp>()
```

<a id="sym-346256"></a>

## UE::UAF::FUAFInputValueAnimOp::EvaluateValues

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/InputValueAnimNode.cpp, строка 96 · function

```
void UE::UAF::FUAFInputValueAnimOp::EvaluateValues(FUAFAnimOpValueEvaluator & Evaluator)
```

AST · строки 96–120

```
98 Объявляет — const FAttributeNamedSetPtr& NamedSet = Evaluator.GetActiveEvaluationContext().GetNamedSet();
102 Если (CachedBundle && !CachedBundle->IsEmpty())
104   Вызывает Evaluator.GetEvaluationStack().Push(UE::UAF::FPoseValueBundleCoWRef::MakeImmutable(static_cast<const FPoseValueBundle*>(CachedBundle)))
105   Завершает вызов без значения
109 Если (CachedLODPose && CachedLODPose->LODPose.IsValid() && NamedSet)
111   Объявляет — FPoseValueBundleStack OutValueBundle(NamedSet);
112   Вызывает ConvertLODPoseToValueBundle(*CachedLODPose, TargetRefPose, OutValueBundle)
113   Вызывает Evaluator.GetEvaluationStack().Push(UE::UAF::FPoseValueBundleCoWRef::MakeFrom(MoveTemp(OutValueBundle)))
114   Завершает вызов без значения
118 Объявляет — FPoseValueBundleStack EmptyBundle(NamedSet);
119 Вызывает Evaluator.GetEvaluationStack().Push(UE::UAF::FPoseValueBundleCoWRef::MakeFrom(MoveTemp(EmptyBundle)))
```

<a id="sym-346257"></a>

## UE::UAF::FUAFInputValueAnimNodeData::CreateInstance

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/InputValueAnimNode.cpp, строка 126 · function

```
FUAFAnimNodePtr UE::UAF::FUAFInputValueAnimNodeData::CreateInstance(FUAFAnimGraphUpdateContext & Context) const
```

AST · строки 126–129

```
128 Возвращает MakeAnimNode<FUAFInputValueAnimNode>(Context, *this)
```

<a id="sym-346258"></a>

## UE::UAF::FUAFInputValueAnimNode::FUAFInputValueAnimNode

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/InputValueAnimNode.cpp, строка 135 · function

```
UE::UAF::FUAFInputValueAnimNode::FUAFInputValueAnimNode(FUAFAnimGraphUpdateContext & Context,const FUAFInputValueAnimNodeData & InData)
```

AST · строки 135–144

```
136 Инициализирует — : FUAFAnimNode(Context)
138 Вызывает InitializeAs<FUAFInputValueAnimNode>(Context)
140 Записывает в VariableReference значение InData.Input
142 Вызывает InputValueOp.SetDebugOwner(this)
143 Вызывает SetPostAnimOp(&InputValueOp)
```

<a id="sym-346259"></a>

## UE::UAF::FUAFInputValueAnimNode::PreUpdate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/InputValueAnimNode.cpp, строка 146 · function

```
void UE::UAF::FUAFInputValueAnimNode::PreUpdate(FUAFAnimGraphUpdateContext & GraphContext)
```

AST · строки 146–200

```
149 Записывает в InputValueOp.CachedBundle значение nullptr
150 Записывает в InputValueOp.CachedLODPose значение nullptr
151 Записывает в InputValueOp.TargetRefPose значение nullptr
153 Объявляет — FUAFAssetInstance* VariablesOwner = GraphContext.GetVariablesOwner();
154 Если (!VariablesOwner || VariableReference.IsNone())
156   Завершает вызов без значения
161 Если (FAnimNextModuleInstance* ModuleInstance = VariablesOwner->GetRootInstance())
163   Если (const FUAFSystemOutputComponent* OutputComponent = ModuleInstance->TryGetComponent<FUAFSystemOutputComponent>())
165     Объявляет — const FAnimNextGraphReferencePose& GraphRefPose = OutputComponent->GetRefPose();
166     Если (GraphRefPose.ReferencePose.IsValid())
168       Записывает в InputValueOp.TargetRefPose значение &GraphRefPose.ReferencePose.GetRef<TReferencePose<FDefaultAllocator, FDefaultSetAllocator>>()
176 Вызывает VariablesOwner->AccessVariable<FUAFValueBundle>(VariableReference, [this](FUAFValueBundle& InValueBundle) { if (const IVirtualValueBundle* Impl = InValueBundle.GetImpl()) { // Try the direct FValueBundle path first (new attribute runtime) if (const FValueBundleHeap* ValueBundle = Impl->GetValueBundle()) { if (!ValueBundle->IsEmpty()) { InputValueOp.CachedBundle = ValueBundle; return; } } // Fall back to the LODPose path (old pose system) if (const FAnimNextGraphLODPose* LODPose = Impl->GetLODPose()) { if (LODPose->LODPose.IsValid()) { InputValueOp.CachedLODPose = LODPose; } } } })
```

<a id="sym-346260"></a>

## UE::UAF::FUAFInputValueAnimNode::PreUpdate::__anon044135f50202

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/InputValueAnimNode.cpp, строка 177 · function

```
UE::UAF::FUAFInputValueAnimNode::PreUpdate::__anon044135f50202(FUAFValueBundle& InValueBundle)
```

Лямбда AST · строки 177–199

```
176 Захват лямбды — [this]
178 Если (const IVirtualValueBundle* Impl = InValueBundle.GetImpl())
181   Если (const FValueBundleHeap* ValueBundle = Impl->GetValueBundle())
183     Если (!ValueBundle->IsEmpty())
185       Записывает в InputValueOp.CachedBundle значение ValueBundle
186       Завершает вызов без значения
191   Если (const FAnimNextGraphLODPose* LODPose = Impl->GetLODPose())
193     Если (LODPose->LODPose.IsValid())
195       Записывает в InputValueOp.CachedLODPose значение LODPose
```

<a id="sym-346261"></a>

## UE::UAF::FUAFInputValueAnimNode::GetDebugName

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/InputValueAnimNode.cpp, строка 203 · function

```
FString UE::UAF::FUAFInputValueAnimNode::GetDebugName() const
```

AST · строки 203–206

```
205 Возвращает FString::Printf(TEXT("InputValue: %s"), *VariableReference.GetName().ToString())
```

<a id="sym-346262"></a>

## UE::UAF::FUAFInputValueAnimNode::GetDebugStruct

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/InputValueAnimNode.cpp, строка 208 · function

```
UStruct * UE::UAF::FUAFInputValueAnimNode::GetDebugStruct() const
```

Возвращает результат FUAFInputValueAnimNodeData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает FUAFInputValueAnimNodeData::StaticStruct()
```

<a id="sym-346263"></a>

## UE::UAF::FUAFApplyAdditiveData::CreateInstance

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFApplyAdditive.cpp, строка 12 · function

```
FUAFAnimNodePtr UE::UAF::FUAFApplyAdditiveData::CreateInstance(FUAFAnimGraphUpdateContext & Context) const
```

AST · строки 12–15

```
14 Возвращает MakeAnimNode<FUAFApplyAdditiveNode>(Context, *this)
```

<a id="sym-346264"></a>

## UE::UAF::FUAFApplyAdditiveNode::FUAFApplyAdditiveNode

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFApplyAdditive.cpp, строка 17 · function

```
UE::UAF::FUAFApplyAdditiveNode::FUAFApplyAdditiveNode(FUAFAnimGraphUpdateContext & Context,const FUAFApplyAdditiveData & InData)
```

AST · строки 17–57

```
18 Инициализирует — : FUAFAnimNode(Context) , Data(InData)
21 Вызывает InitializeAs<FUAFApplyAdditiveNode>(Context)
23 Вызывает AddChild(nullptr)
24 Вызывает AddChild(nullptr)
27 Если (Data.BaseNode.IsValid())
29   Если (const FUAFAnimNodePtr BaseChild = Data.BaseNode.Get().CreateInstance(Context))
31     Вызывает SetChildAt(BaseChildIndex, BaseChild)
33     Если (Data.AdditiveNode.IsValid())
35       Если (const FUAFAnimNodePtr AdditiveChild = Data.AdditiveNode.Get().CreateInstance(Context))
37         Вызывает SetChildAt(AdditiveChildIndex, AdditiveChild)
40         Объявляет — const float ActiveAdditiveWeight = Data.AdditiveWeight.GetValue(Context.GetVariablesOwner());
42         Вызывает AdditiveAnimOp.SetAdditiveWeight(ActiveAdditiveWeight)
43         Вызывает AdditiveAnimOp.SetBlendMask(Data.BlendMask)
44         Вызывает SetPostAnimOp(&AdditiveAnimOp)
50 Если (GetChildAt(BaseChildIndex) == nullptr)
53   Вызывает SetPostAnimOp(FUAFNullAnimOp::Get())
54   Вызывает UE_LOGFMT(LogAnimation, Error, "FUAFApplyAdditiveNode - No valid base input provided. Host Object: [{0}]", GetNameSafe(Context.GetHostObject()))
```

<a id="sym-346265"></a>

## UE::UAF::FUAFApplyAdditiveNode::PreUpdate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFApplyAdditive.cpp, строка 59 · function

```
void UE::UAF::FUAFApplyAdditiveNode::PreUpdate(FUAFAnimGraphUpdateContext & GraphContext)
```

AST · строки 59–77

```
61 Вызывает FUAFAnimNode::PreUpdate(GraphContext)
63 Если (const FUAFAnimNodePtr Base = GetChildAt(BaseChildIndex))
65   Вызывает Base->SetTotalWeight(GetTotalWeight())
67   Если (const FUAFAnimNodePtr Additive = GetChildAt(AdditiveChildIndex))
69     Объявляет — const float ActiveAdditiveWeight = Data.AdditiveWeight.GetValue(GraphContext.GetVariablesOwner());
70     Вызывает Additive->SetTotalWeight(GetTotalWeight() * ActiveAdditiveWeight)
73     Вызывает AdditiveAnimOp.SetAdditiveWeight(ActiveAdditiveWeight)
74     Вызывает AdditiveAnimOp.SetBlendMask(Data.BlendMask)
```

<a id="sym-346266"></a>

## UE::UAF::FUAFApplyAdditiveNode::GetInterface

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFApplyAdditive.cpp, строка 79 · function

```
void * UE::UAF::FUAFApplyAdditiveNode::GetInterface(FUAFAnimNodeInterfaceId Id)
```

AST · строки 79–101

```
82 Если (const FUAFAnimNodePtr Base = GetChildAt(BaseChildIndex))
84   Объявляет — void* BaseInterface = Base->GetInterface(Id);
85   Если (BaseInterface != nullptr)
87     Возвращает BaseInterface
91 Если (const FUAFAnimNodePtr Additive = GetChildAt(AdditiveChildIndex))
93   Объявляет — void* AdditiveInterface = Additive->GetInterface(Id);
94   Если (AdditiveInterface != nullptr)
96     Возвращает AdditiveInterface
100 Возвращает nullptr
```

<a id="sym-346267"></a>

## UE::UAF::FUAFApplyAdditiveNode::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFApplyAdditive.cpp, строка 103 · function

```
void UE::UAF::FUAFApplyAdditiveNode::AddReferencedObjects(FUAFAnimNode * This,FReferenceCollector & Collector)
```

AST · строки 103–112

```
105 Объявляет — FUAFApplyAdditiveNode* ThisAdditiveNode = static_cast<FUAFApplyAdditiveNode*>(This);
106 Если (ThisAdditiveNode)
108   Объявляет — FUAFApplyAdditiveData& ThisData = const_cast<FUAFApplyAdditiveData&>(ThisAdditiveNode->Data);
109   Вызывает Collector.AddReferencedObject(ThisData.BlendMask)
110   Вызывает Collector.AddPropertyReferencesWithStructARO(FUAFApplyAdditiveAnimOp::StaticStruct(), &ThisAdditiveNode->AdditiveAnimOp)
```

<a id="sym-346268"></a>

## UE::UAF::FUAFApplyAdditiveNode::GetDebugName

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFApplyAdditive.cpp, строка 115 · function

```
FString UE::UAF::FUAFApplyAdditiveNode::GetDebugName() const
```

AST · строки 115–119

```
117 Объявляет — static FString ApplyAdditiveNodeName("Apply Additive");
118 Возвращает ApplyAdditiveNodeName
```

<a id="sym-346269"></a>

## UE::UAF::FUAFApplyAdditiveNode::GetDebugStruct

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFApplyAdditive.cpp, строка 121 · function

```
UStruct * UE::UAF::FUAFApplyAdditiveNode::GetDebugStruct() const
```

Возвращает результат FUAFApplyAdditiveData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает FUAFApplyAdditiveData::StaticStruct()
```

<a id="sym-346270"></a>

## UE::UAF::FUAFBlendByBoolNode::FUAFBlendByBoolNode

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFBlendByBoolNode.cpp, строка 11 · function

```
UE::UAF::FUAFBlendByBoolNode::FUAFBlendByBoolNode(FUAFAnimGraphUpdateContext & Context,const FUAFBlendByBoolNodeData * InData)
```

AST · строки 11–34

```
12 Инициализирует — : FUAFBlendStack(Context) , Data(InData)
15 Вызывает InitializeAs<FUAFBlendByBoolNode>(Context)
18 Записывает в bCurrentValue значение Data->BoolValue.GetValue(Context.GetVariablesOwner())
20 Если (bCurrentValue)
22   Если (Data->TrueNode.IsValid())
24     Вызывает TransitionTo(Context, Data->TrueNode.Get()->CreateInstance(Context))
27 Иначе
29   Если (Data->FalseNode.IsValid())
31     Вызывает TransitionTo(Context, Data->FalseNode.Get()->CreateInstance(Context))
```

<a id="sym-346271"></a>

## UE::UAF::FUAFBlendByBoolNode::PreUpdate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFBlendByBoolNode.cpp, строка 36 · function

```
void UE::UAF::FUAFBlendByBoolNode::PreUpdate(FUAFAnimGraphUpdateContext & Context)
```

AST · строки 36–64

```
38 Вызывает FUAFBlendStack::PreUpdate(Context)
40 Объявляет — bool bNewValue = Data->BoolValue.GetValue(Context.GetVariablesOwner());
42 Вызывает UAF_TRACE_ANIMNODE_VALUE(Context, this, "Bool", bNewValue)
44 Если (bCurrentValue != bNewValue)
46   Записывает в bCurrentValue значение bNewValue
47   Если (bCurrentValue)
49     Если (Data->TrueNode.IsValid())
51       Вызывает TransitionTo(Context, Data->TrueNode.Get()->CreateInstance(Context), Data->Transition.GetPtr())
54   Иначе
56     Если (Data->FalseNode.IsValid())
58       Вызывает TransitionTo(Context, Data->FalseNode.Get()->CreateInstance(Context), Data->Transition.GetPtr())
63 Вызывает ValidateSingleChild()
```

<a id="sym-346272"></a>

## UE::UAF::FUAFBlendByBoolNode::GetDebugName

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFBlendByBoolNode.cpp, строка 68 · function

```
FString UE::UAF::FUAFBlendByBoolNode::GetDebugName() const
```

AST · строки 68–72

```
70 Объявляет — static FString BlendByBoolName("Blend By Bool");
71 Возвращает BlendByBoolName
```

<a id="sym-346273"></a>

## UE::UAF::FUAFBlendByBoolNode::GetDebugStruct

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFBlendByBoolNode.cpp, строка 74 · function

```
UStruct * UE::UAF::FUAFBlendByBoolNode::GetDebugStruct() const
```

Возвращает результат FUAFBlendByBoolNodeData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает FUAFBlendByBoolNodeData::StaticStruct()
```

<a id="sym-346274"></a>

## UE::UAF::FUAFBlendByBoolNodeData::CreateInstance

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFBlendByBoolNode.cpp, строка 82 · function

```
FUAFAnimNodePtr UE::UAF::FUAFBlendByBoolNodeData::CreateInstance(FUAFAnimGraphUpdateContext & Context) const
```

AST · строки 82–106

```
84 Если (EvaluationFrequency == EBlendByBoolEvaluationFrequency::OnCreate || !BoolValue.HasBinding())
86   Объявляет — bool bValue = BoolValue.GetValue(Context.GetVariablesOwner());
88   Если (bValue)
90     Если (TrueNode.IsValid())
92       Возвращает TrueNode.Get()->CreateInstance(Context)
95   Иначе
97     Если (FalseNode.IsValid())
99       Возвращает FalseNode.Get()->CreateInstance(Context)
102   Возвращает FUAFAnimNodePtr()
105 Возвращает MakeAnimNode<FUAFBlendByBoolNode>(Context, this)
```

<a id="sym-346275"></a>

## UE::UAF::FUAFBlendProfileTransitionData::CreateInstance

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFBlendProfileTransition.cpp, строка 9 · function

```
FUAFAnimNodePtr UE::UAF::FUAFBlendProfileTransitionData::CreateInstance(FUAFAnimGraphUpdateContext & Context,FUAFAnimNodePtr Source,FUAFAnimNodePtr Target) const
```

AST · строки 9–22

```
11 Если (Duration <= 0.0f)
13   Возвращает Target
16 Если (!BlendProfile)
18   Возвращает MakeAnimNode<FUAFSimpleTransition>(Context, Source, Target, Duration, BlendOption)
21 Возвращает MakeAnimNode<FUAFBlendProfileTransition>(Context, Source, Target, BlendProfile.Get(), Duration, BlendOption)
```

<a id="sym-346276"></a>

## UE::UAF::FUAFBlendProfileTransition::FUAFBlendProfileTransition

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFBlendProfileTransition.cpp, строка 24 · function

```
UE::UAF::FUAFBlendProfileTransition::FUAFBlendProfileTransition(FUAFAnimGraphUpdateContext & Context,FUAFAnimNodePtr InSource,FUAFAnimNodePtr InTarget,TNonNullPtr<UUAFBlendProfile> InBlendProfile,float InBaseDuration,EAlphaBlendOption InBlendOption)
```

AST · строки 24–42

```
31 Инициализирует — : FUAFTimedTransition(Context, InSource, InTarget, InBaseDuration, InBlendOption) , BlendAnimOp(InBlendProfile, InBlendOption)
34 Вызывает checkf(InSource || InTarget, TEXT("Must have a source and/or target to generate a transition"))
35 Вызывает checkf(InSource != InTarget, TEXT("Cannot transition to/from the same nodes"))
36 Вызывает checkf(InBaseDuration > 0.0f, TEXT("Profile transition must have a positive duration"))
37 Вызывает InitializeAs<FUAFBlendProfileTransition>(Context)
39 Вызывает BlendAnimOp.SetDebugOwner(this)
41 Вызывает SetPostAnimOp(&BlendAnimOp)
```

<a id="sym-346277"></a>

## UE::UAF::FUAFBlendProfileTransition::PreUpdate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFBlendProfileTransition.cpp, строка 44 · function

```
void UE::UAF::FUAFBlendProfileTransition::PreUpdate(FUAFAnimGraphUpdateContext & GraphContext)
```

AST · строки 44–57

```
46 Вызывает SCOPED_NAMED_EVENT(AnimNode_Update_UAFProfileTransitionNode, FColor::Blue)
48 Вызывает FUAFTimedTransition::PreUpdate(GraphContext)
50 Если (!IsComplete())
52   Объявляет — const float SourceWeight = TimeRemaining / Duration;
53   Объявляет — const float TargetWeight = 1.0f - SourceWeight;
55   Вызывает BlendAnimOp.SetLinearWeightB(TargetWeight)
```

<a id="sym-346278"></a>

## UE::UAF::FUAFBlendProfileTransition::GetDebugName

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFBlendProfileTransition.cpp, строка 60 · function

```
FString UE::UAF::FUAFBlendProfileTransition::GetDebugName() const
```

AST · строки 60–64

```
62 Объявляет — static FString BlendProfileTransitionName("Blend Profile Transition");
63 Возвращает BlendProfileTransitionName
```

<a id="sym-346279"></a>

## UE::UAF::FUAFBlendProfileTransition::GetDebugStruct

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFBlendProfileTransition.cpp, строка 66 · function

```
UStruct * UE::UAF::FUAFBlendProfileTransition::GetDebugStruct() const
```

Возвращает результат FUAFBlendProfileTransitionData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает FUAFBlendProfileTransitionData::StaticStruct()
```

<a id="sym-346280"></a>

## UE::UAF::FUAFBlendStack::FUAFBlendStack

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFBlendStack.cpp, строка 12 · function

```
UE::UAF::FUAFBlendStack::FUAFBlendStack(FUAFAnimGraphUpdateContext & Context)
```

AST · строки 12–19

```
13 Инициализирует — : FUAFAnimNode(Context)
15 Вызывает InitializeAs<FUAFBlendStack>(Context)
18 Вызывает AddChild(nullptr)
```

<a id="sym-346281"></a>

## UE::UAF::FUAFBlendStack::PreUpdate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFBlendStack.cpp, строка 21 · function

```
void UE::UAF::FUAFBlendStack::PreUpdate(FUAFAnimGraphUpdateContext & Context)
```

AST · строки 21–28

```
23 Вызывает SCOPED_NAMED_EVENT(AnimNode_BlendStack_PreUpdate, FColor::Red)
25 Вызывает PruneTransitions()
27 Вызывает ValidateSingleChild()
```

<a id="sym-346282"></a>

## UE::UAF::FUAFBlendStack::PruneTransitions

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFBlendStack.cpp, строка 30 · function

```
void UE::UAF::FUAFBlendStack::PruneTransitions()
```

AST · строки 30–49

```
32 Если (bTransitionCompleted)
34   Если (const FUAFAnimNodePtr& Child = GetChild())
36     Если (IUAFTransitionNode* TransitionInstance = Child->GetInterface<IUAFTransitionNode>())
38       Если (TransitionInstance->IsComplete())
41         Объявляет — FUAFAnimNodePtr Target = TransitionInstance->Prune();
42         Вызывает SetChildAt(0, Target)
47   Записывает в bTransitionCompleted значение false
```

<a id="sym-346283"></a>

## UE::UAF::FUAFBlendStack::TransitionTo

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFBlendStack.cpp, строка 51 · function

```
void UE::UAF::FUAFBlendStack::TransitionTo(FUAFAnimGraphUpdateContext & Context,FUAFAnimNode * TargetChild,const FUAFTransitionNodeData * Transition)
```

AST · строки 51–74

```
53 Если (ensure(TargetChild))
55   Если (const FUAFAnimNodePtr SourceChild = ReleaseChild())
57     Объявляет — FUAFAnimNodePtr TransitionChild;
58     Если (Transition)
60       Записывает в TransitionChild значение Transition->CreateInstance(Context, SourceChild, TargetChild)
62     Иначе
64       Записывает в TransitionChild значение MakeAnimNode<FUAFSimpleTransition>(Context, SourceChild, TargetChild, 0.1f, EAlphaBlendOption::Linear)
67     Вызывает SetChild(TransitionChild)
69   Иначе
71     Вызывает SetChild(TargetChild)
```

<a id="sym-346284"></a>

## UE::UAF::FUAFBlendStack::GetDebugName

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFBlendStack.cpp, строка 78 · function

```
FString UE::UAF::FUAFBlendStack::GetDebugName() const
```

AST · строки 78–82

```
80 Объявляет — static FString BlendStackName("Blend Stack");
81 Возвращает BlendStackName
```

<a id="sym-346285"></a>

## UE::UAF::FUAFBlendStack::GetDebugStruct

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFBlendStack.cpp, строка 84 · function

```
UStruct * UE::UAF::FUAFBlendStack::GetDebugStruct() const
```

Возвращает результат FUAFAnimNodeData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает FUAFAnimNodeData::StaticStruct()
```

<a id="sym-346286"></a>

## UE::UAF::FUAFBlendStack::ValidateSingleChild

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFBlendStack.cpp, строка 91 · function

```
void UE::UAF::FUAFBlendStack::ValidateSingleChild()
```

AST · строки 91–103

```
93 Если (GetChild())
96   Вызывает SetPostAnimOp(nullptr)
98 Иначе
98   Если (!GetPostAnimOp())
101     Вызывает SetPostAnimOp(FUAFNullAnimOp::Get())
```

<a id="sym-346287"></a>

## UE::UAF::FUAFBlendStack::GetInterface

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFBlendStack.cpp, строка 105 · function

```
void * UE::UAF::FUAFBlendStack::GetInterface(FUAFAnimNodeInterfaceId Id)
```

AST · строки 105–126

```
107 Если (Id == IUAFTransitionContainerNode::InterfaceId)
109   Возвращает static_cast<IUAFTransitionContainerNode*>(this)
112 Если (Id == IUAFTransitionNode::InterfaceId)
117   Возвращает nullptr
120 Если (const FUAFAnimNodePtr& Child = GetChild())
122   Возвращает Child->GetInterface(Id)
125 Возвращает nullptr
```

<a id="sym-346288"></a>

## UE::UAF::FUAFBlendStack::NotifyTransitionComplete

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFBlendStack.cpp, строка 128 · function

```
void UE::UAF::FUAFBlendStack::NotifyTransitionComplete(const IUAFTransitionNode & TransitionNode)
```

Выполняет присваивание bTransitionCompleted из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–131

```
130 Записывает в bTransitionCompleted значение true
```

<a id="sym-346289"></a>

## UE::UAF::FUAFMakeDynamicAdditiveData::CreateInstance

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFMakeDynamicAdditive.cpp, строка 13 · function

```
FUAFAnimNodePtr UE::UAF::FUAFMakeDynamicAdditiveData::CreateInstance(FUAFAnimGraphUpdateContext & Context) const
```

AST · строки 13–16

```
15 Возвращает MakeAnimNode<FUAFMakeDynamicAdditiveNode>(Context, *this)
```

<a id="sym-346290"></a>

## UE::UAF::FUAFMakeDynamicAdditiveNode::FUAFMakeDynamicAdditiveNode

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFMakeDynamicAdditive.cpp, строка 18 · function

```
UE::UAF::FUAFMakeDynamicAdditiveNode::FUAFMakeDynamicAdditiveNode(FUAFAnimGraphUpdateContext & Context,const FUAFMakeDynamicAdditiveData & InData)
```

AST · строки 18–52

```
19 Инициализирует — : FUAFAnimNode(Context) , Data(&InData)
22 Вызывает InitializeAs<FUAFMakeDynamicAdditiveNode>(Context)
26 Объявляет — FUAFAnimNodePtr BaseChild;
27 Объявляет — FUAFAnimNodePtr SourceChild;
29 Если (Data->BaseNode.IsValid())
31   Записывает в BaseChild значение Data->BaseNode.Get().CreateInstance(Context)
34 Если (Data->SourceNode.IsValid())
36   Записывает в SourceChild значение Data->SourceNode.Get().CreateInstance(Context)
39 Если (BaseChild && SourceChild)
41   Вызывает AddChild(BaseChild)
42   Вызывает AddChild(SourceChild)
44   Вызывает MakeDynamicAdditiveAnimOp.SetMeshSpaceAdditive(Data->bMeshSpaceAdditive)
45   Вызывает SetPostAnimOp(&MakeDynamicAdditiveAnimOp)
47 Иначе
49   Вызывает SetPostAnimOp(FUAFNullAnimOp::Get())
50   Вызывает UE_LOGFMT(LogAnimation, Error, "FUAFMakeDynamicAdditiveNode - Both Base and Source inputs are required. Host Object: [{0}]", GetNameSafe(Context.GetHostObject()))
```

<a id="sym-346291"></a>

## UE::UAF::FUAFMakeDynamicAdditiveNode::PreUpdate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFMakeDynamicAdditive.cpp, строка 54 · function

```
void UE::UAF::FUAFMakeDynamicAdditiveNode::PreUpdate(FUAFAnimGraphUpdateContext & GraphContext)
```

AST · строки 54–66

```
56 Вызывает FUAFAnimNode::PreUpdate(GraphContext)
58 Вызывает check(Data)
60 Если (HasChildren())
63   Вызывает GetChildAt(BaseChildIndex)->SetTotalWeight(GetTotalWeight())
64   Вызывает GetChildAt(SourceChildIndex)->SetTotalWeight(GetTotalWeight())
```

<a id="sym-346292"></a>

## UE::UAF::FUAFMakeDynamicAdditiveNode::GetInterface

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFMakeDynamicAdditive.cpp, строка 68 · function

```
void * UE::UAF::FUAFMakeDynamicAdditiveNode::GetInterface(FUAFAnimNodeInterfaceId Id)
```

AST · строки 68–81

```
70 Если (!HasChildren())
72   Возвращает nullptr
75 Если (const FUAFAnimNodePtr& Source = GetChildAt(SourceChildIndex))
77   Возвращает Source->GetInterface(Id)
80 Возвращает nullptr
```

<a id="sym-346293"></a>

## UE::UAF::FUAFMakeDynamicAdditiveNode::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFMakeDynamicAdditive.cpp, строка 83 · function

```
void UE::UAF::FUAFMakeDynamicAdditiveNode::AddReferencedObjects(FUAFAnimNode * This,FReferenceCollector & Collector)
```

AST · строки 83–87

```
85 Объявляет — FUAFMakeDynamicAdditiveNode* ThisNode = static_cast<FUAFMakeDynamicAdditiveNode*>(This);
86 Вызывает Collector.AddPropertyReferencesWithStructARO(FUAFMakeDynamicAdditiveAnimOp::StaticStruct(), &ThisNode->MakeDynamicAdditiveAnimOp)
```

<a id="sym-346294"></a>

## UE::UAF::FUAFMakeDynamicAdditiveNode::GetDebugName

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFMakeDynamicAdditive.cpp, строка 90 · function

```
FString UE::UAF::FUAFMakeDynamicAdditiveNode::GetDebugName() const
```

AST · строки 90–94

```
92 Объявляет — static FString MakeDynamicAdditiveNodeName("Make Dynamic Additive");
93 Возвращает MakeDynamicAdditiveNodeName
```

<a id="sym-346295"></a>

## UE::UAF::FUAFMakeDynamicAdditiveNode::GetDebugStruct

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFMakeDynamicAdditive.cpp, строка 96 · function

```
UStruct * UE::UAF::FUAFMakeDynamicAdditiveNode::GetDebugStruct() const
```

Возвращает результат FUAFMakeDynamicAdditiveData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает FUAFMakeDynamicAdditiveData::StaticStruct()
```

<a id="sym-346296"></a>

## UE::UAF::FUAFNullPoseNode::FUAFNullPoseNode

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFNullPoseNode.cpp, строка 9 · function

```
UE::UAF::FUAFNullPoseNode::FUAFNullPoseNode(FUAFAnimGraphUpdateContext & Context)
```

AST · строки 9–14

```
10 Инициализирует — : FUAFAnimNode(Context)
12 Вызывает InitializeAs<FUAFNullPoseNode>(Context)
13 Вызывает SetPostAnimOp(FUAFNullAnimOp::Get())
```

<a id="sym-346297"></a>

## UE::UAF::FUAFNullPoseNode::GetDebugName

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFNullPoseNode.cpp, строка 17 · function

```
FString UE::UAF::FUAFNullPoseNode::GetDebugName() const
```

AST · строки 17–20

```
19 Возвращает "Null AnimNode"
```

<a id="sym-346298"></a>

## UE::UAF::FUAFNullPoseNode::GetDebugStruct

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFNullPoseNode.cpp, строка 22 · function

```
UStruct * UE::UAF::FUAFNullPoseNode::GetDebugStruct() const
```

Возвращает результат FUAFAnimNodeData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает FUAFAnimNodeData::StaticStruct()
```

<a id="sym-346299"></a>

## UE::UAF::FUAFOffsetRootBoneNodeData::CreateInstance

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFOffsetRootBoneNode.cpp, строка 8 · function

```
FUAFAnimNodePtr UE::UAF::FUAFOffsetRootBoneNodeData::CreateInstance(FUAFAnimGraphUpdateContext & Context) const
```

AST · строки 8–11

```
10 Возвращает MakeAnimNode<FUAFOffsetRootBoneNode>(Context, *this)
```

<a id="sym-346300"></a>

## UE::UAF::FUAFOffsetRootBoneNode::FUAFOffsetRootBoneNode

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFOffsetRootBoneNode.cpp, строка 13 · function

```
UE::UAF::FUAFOffsetRootBoneNode::FUAFOffsetRootBoneNode(FUAFAnimGraphUpdateContext & Context,const FUAFOffsetRootBoneNodeData & InData)
```

AST · строки 13–30

```
14 Инициализирует — : FUAFModifierAnimNode(Context) , Data(&InData)
17 Вызывает InitializeAs<FUAFOffsetRootBoneNode>(Context)
18 Вызывает InitializeModifier(Context, InData)
21 Записывает в OffsetRootBoneAnimOp.bClampToTranslationVelocity значение InData.bClampToTranslationVelocity
22 Записывает в OffsetRootBoneAnimOp.bClampToRotationVelocity значение InData.bClampToRotationVelocity
23 Записывает в OffsetRootBoneAnimOp.TranslationSpeedRatio значение InData.TranslationSpeedRatio
24 Записывает в OffsetRootBoneAnimOp.RotationSpeedRatio значение InData.RotationSpeedRatio
25 Записывает в OffsetRootBoneAnimOp.TeleportDistanceThreshold значение InData.TeleportDistanceThreshold
26 Записывает в OffsetRootBoneAnimOp.bResetOnTeleport значение InData.bResetOnTeleport
28 Записывает в OffsetRootBoneAnimOp.HostObject значение Context.GetHostObject()
29 Вызывает SetPostAnimOp(&OffsetRootBoneAnimOp)
```

<a id="sym-346301"></a>

## UE::UAF::FUAFOffsetRootBoneNode::GetDebugName

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFOffsetRootBoneNode.cpp, строка 33 · function

```
FString UE::UAF::FUAFOffsetRootBoneNode::GetDebugName() const
```

AST · строки 33–37

```
35 Объявляет — static FString Name(TEXT("OffsetRootBone"));
36 Возвращает Name
```

<a id="sym-346302"></a>

## UE::UAF::FUAFOffsetRootBoneNode::GetDebugStruct

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFOffsetRootBoneNode.cpp, строка 39 · function

```
UStruct * UE::UAF::FUAFOffsetRootBoneNode::GetDebugStruct() const
```

Возвращает результат FUAFOffsetRootBoneNodeData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает FUAFOffsetRootBoneNodeData::StaticStruct()
```

<a id="sym-346303"></a>

## UE::UAF::FUAFOffsetRootBoneNode::PreUpdate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFOffsetRootBoneNode.cpp, строка 45 · function

```
void UE::UAF::FUAFOffsetRootBoneNode::PreUpdate(FUAFAnimGraphUpdateContext & GraphContext)
```

AST · строки 45–63

```
47 Записывает в OffsetRootBoneAnimOp.DeltaTime значение GraphContext.GetDeltaTime()
50 Объявляет — FUAFAssetInstance* VarOwner = GraphContext.GetVariablesOwner();
51 Записывает в OffsetRootBoneAnimOp.Alpha значение Data->Alpha.GetValue(VarOwner)
52 Записывает в OffsetRootBoneAnimOp.MeshComponentTransformWorld значение Data->MeshComponentTransformWorld.GetValue(VarOwner)
53 Записывает в OffsetRootBoneAnimOp.TranslationMode значение Data->TranslationMode.GetValue<EUAFOffsetRootBoneNodeMode>(VarOwner)
54 Записывает в OffsetRootBoneAnimOp.RotationMode значение Data->RotationMode.GetValue<EUAFOffsetRootBoneNodeMode>(VarOwner)
55 Записывает в OffsetRootBoneAnimOp.TranslationSmoothingTime значение Data->TranslationSmoothingTime.GetValue(VarOwner)
56 Записывает в OffsetRootBoneAnimOp.RotationSmoothingTime значение Data->RotationSmoothingTime.GetValue(VarOwner)
57 Записывает в OffsetRootBoneAnimOp.MaxTranslationError значение Data->MaxTranslationError.GetValue(VarOwner)
58 Записывает в OffsetRootBoneAnimOp.MaxRotationErrorDegrees значение Data->MaxRotationErrorDegrees.GetValue(VarOwner)
59 Записывает в OffsetRootBoneAnimOp.bOnGround значение Data->bOnGround.GetValue(VarOwner)
60 Записывает в OffsetRootBoneAnimOp.AnimatedGroundNormal значение Data->AnimatedGroundNormal.GetValue(VarOwner)
62 Вызывает FUAFAnimNode::PreUpdate(GraphContext)
```

<a id="sym-346304"></a>

## UE::UAF::FUAFScalePlayRate::FUAFScalePlayRate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFScalePlayRate.cpp, строка 11 · function

```
UE::UAF::FUAFScalePlayRate::FUAFScalePlayRate(FUAFAnimGraphUpdateContext & Context,const FUAFScalePlayRateData & Data)
```

AST · строки 11–17

```
12 Инициализирует — : FUAFModifierAnimNode(Context) , PlayRateMultiplier(Data.PlayRateMultiplier)
15 Вызывает InitializeAs<FUAFScalePlayRate>(Context)
16 Вызывает InitializeModifier(Context, Data)
```

<a id="sym-346305"></a>

## UE::UAF::FUAFScalePlayRate::SetPlayRate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFScalePlayRate.cpp, строка 19 · function

```
void UE::UAF::FUAFScalePlayRate::SetPlayRate(float PlayRate)
```

AST · строки 19–23

```
21 Вызывает PlayRateMultiplier.ClearBinding()
22 Вызывает PlayRateMultiplier.SetConstantValue(PlayRate)
```

<a id="sym-346306"></a>

## UE::UAF::FUAFScalePlayRate::PreUpdate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFScalePlayRate.cpp, строка 25 · function

```
void UE::UAF::FUAFScalePlayRate::PreUpdate(FUAFAnimGraphUpdateContext & Context)
```

AST · строки 25–30

```
27 Объявляет — float Multiplier = PlayRateMultiplier.GetValue(Context.GetVariablesOwner());
28 Вызывает UAF_TRACE_ANIMNODE_VALUE(Context, this, "PlayRateMultiplier", Multiplier)
29 Вызывает Context.PushPlayRate(Multiplier)
```

<a id="sym-346307"></a>

## UE::UAF::FUAFScalePlayRate::PostUpdate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFScalePlayRate.cpp, строка 32 · function

```
void UE::UAF::FUAFScalePlayRate::PostUpdate(FUAFAnimGraphUpdateContext & Context)
```

Передаёт управление Context.PopPlayRate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает Context.PopPlayRate()
```

<a id="sym-346308"></a>

## UE::UAF::FUAFScalePlayRate::GetDebugName

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFScalePlayRate.cpp, строка 38 · function

```
FString UE::UAF::FUAFScalePlayRate::GetDebugName() const
```

AST · строки 38–42

```
40 Объявляет — static FString Name("Scale Play Rate");
41 Возвращает Name
```

<a id="sym-346309"></a>

## UE::UAF::FUAFScalePlayRate::GetDebugStruct

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFScalePlayRate.cpp, строка 44 · function

```
UStruct * UE::UAF::FUAFScalePlayRate::GetDebugStruct() const
```

Возвращает результат FUAFScalePlayRateData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает FUAFScalePlayRateData::StaticStruct()
```

<a id="sym-346310"></a>

## UE::UAF::FUAFScalePlayRateData::CreateInstance

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFScalePlayRate.cpp, строка 50 · function

```
FUAFAnimNodePtr UE::UAF::FUAFScalePlayRateData::CreateInstance(FUAFAnimGraphUpdateContext & Context) const
```

AST · строки 50–53

```
52 Возвращает MakeAnimNode<FUAFScalePlayRate>(Context, *this)
```

<a id="sym-346311"></a>

## UE::UAF::ShouldLoopSequence

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFSequencePlayer.cpp, строка 18 · function

```
bool UE::UAF::ShouldLoopSequence(const UAnimSequence * Sequence,EAnimAssetLoopMode LoopMode)
```

AST · строки 18–31

```
20 Выбор ветви — switch (LoopMode)
22   Ветка EAnimAssetLoopMode::Auto
23     Возвращает Sequence ? Sequence->bLoop : false
24   Ветка EAnimAssetLoopMode::ForceLoop
25     Возвращает true
26   Ветка EAnimAssetLoopMode::ForceNonLoop
27     Возвращает false
28   Ветка default
29     Возвращает false
```

<a id="sym-346312"></a>

## UE::UAF::FUAFSequencePlayer::FUAFSequencePlayer

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFSequencePlayer.cpp, строка 33 · function

```
UE::UAF::FUAFSequencePlayer::FUAFSequencePlayer(FUAFAnimGraphUpdateContext & Context,const FUAFSequencePlayerData * InData)
```

AST · строки 33–53

```
34 Инициализирует — : FUAFAnimNode(Context)
36 Вызывает InitializeAs<FUAFSequencePlayer>(Context)
38 Если (InData->Sequence)
40   Объявляет — const bool bIsLooping = ShouldLoopSequence(InData->Sequence, InData->LoopMode);
42   Объявляет — constexpr bool bInterpolate = true;
43   Объявляет — constexpr bool bExtractTrajectory = true;
44   Вызывает DecompressAnimOp.Initialize(InData->Sequence, InData->StartTime, bIsLooping, bInterpolate, bExtractTrajectory)
45   Вызывает DecompressAnimOp.SetDebugOwner(this)
47   Вызывает SetPostAnimOp(&DecompressAnimOp)
49 Иначе
51   Вызывает SetPostAnimOp(FUAFNullAnimOp::Get())
```

<a id="sym-346313"></a>

## UE::UAF::FUAFSequencePlayer::FUAFSequencePlayer

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFSequencePlayer.cpp, строка 55 · function

```
UE::UAF::FUAFSequencePlayer::FUAFSequencePlayer(FUAFAnimGraphUpdateContext & Context,const UAnimSequence * InSequence,EAnimAssetLoopMode InLoopMode)
```

AST · строки 55–75

```
56 Инициализирует — : FUAFAnimNode(Context)
58 Вызывает InitializeAs<FUAFSequencePlayer>(Context)
60 Если (InSequence)
62   Объявляет — const bool bIsLooping = ShouldLoopSequence(InSequence, InLoopMode);
64   Объявляет — constexpr bool bInterpolate = true;
65   Объявляет — constexpr bool bExtractTrajectory = true;
66   Вызывает DecompressAnimOp.Initialize(InSequence, 0.0f, bIsLooping, bInterpolate, bExtractTrajectory)
67   Вызывает DecompressAnimOp.SetDebugOwner(this)
69   Вызывает SetPostAnimOp(&DecompressAnimOp)
71 Иначе
73   Вызывает SetPostAnimOp(FUAFNullAnimOp::Get())
```

<a id="sym-346314"></a>

## UE::UAF::FUAFSequencePlayer::PreUpdate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFSequencePlayer.cpp, строка 77 · function

```
void UE::UAF::FUAFSequencePlayer::PreUpdate(FUAFAnimGraphUpdateContext & GraphContext)
```

AST · строки 77–85

```
79 Вызывает SCOPED_NAMED_EVENT(AnimNode_Update_SequenceController, FColor::Green)
81 Вызывает UAF_TRACE_ANIMNODE_VALUE(GraphContext, this, "Asset", DecompressAnimOp.GetAnimSequence())
83 Объявляет — const float DeltaTime = GraphContext.GetDeltaTime();
84 Вызывает DecompressAnimOp.AdvanceTime(DeltaTime)
```

<a id="sym-346315"></a>

## UE::UAF::FUAFSequencePlayer::GetInterface

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFSequencePlayer.cpp, строка 87 · function

```
void * UE::UAF::FUAFSequencePlayer::GetInterface(FUAFAnimNodeInterfaceId Id)
```

AST · строки 87–100

```
89 Если (Id == IUAFAnimNodeTimeline::InterfaceId)
91   Возвращает static_cast<IUAFAnimNodeTimeline*>(this)
94 Если (Id == IUAFRootMotionProvider::InterfaceId)
96   Возвращает static_cast<IUAFRootMotionProvider*>(this)
99 Возвращает nullptr
```

<a id="sym-346316"></a>

## UE::UAF::FUAFSequencePlayer::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFSequencePlayer.cpp, строка 102 · function

```
void UE::UAF::FUAFSequencePlayer::AddReferencedObjects(FUAFAnimNode * This,FReferenceCollector & Collector)
```

AST · строки 102–106

```
104 Объявляет — FUAFSequencePlayer* That = static_cast<FUAFSequencePlayer*>(This);
105 Вызывает Collector.AddPropertyReferencesWithStructARO(FUAFDecompressAnimSequenceAnimOp::StaticStruct(), &That->DecompressAnimOp)
```

<a id="sym-346317"></a>

## UE::UAF::FUAFSequencePlayer::GetDebugName

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFSequencePlayer.cpp, строка 109 · function

```
FString UE::UAF::FUAFSequencePlayer::GetDebugName() const
```

AST · строки 109–119

```
111 Если (const UAnimSequence* Sequence = DecompressAnimOp.GetAnimSequence())
113   Возвращает Sequence->GetName()
115 Иначе
117   Возвращает "Sequence Player"
```

<a id="sym-346318"></a>

## UE::UAF::FUAFSequencePlayer::GetDebugStruct

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFSequencePlayer.cpp, строка 121 · function

```
UStruct * UE::UAF::FUAFSequencePlayer::GetDebugStruct() const
```

Возвращает результат FUAFSequencePlayerData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает FUAFSequencePlayerData::StaticStruct()
```

<a id="sym-346319"></a>

## UE::UAF::FUAFSequencePlayer::SetCurrentTime

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFSequencePlayer.cpp, строка 127 · function

```
void UE::UAF::FUAFSequencePlayer::SetCurrentTime(float InCurrentTime)
```

AST · строки 127–131

```
129 Объявляет — const float DeltaTime = InCurrentTime - DecompressAnimOp.GetCurrentTime();
130 Вызывает DecompressAnimOp.AdvanceTime(DeltaTime)
```

<a id="sym-346320"></a>

## UE::UAF::FUAFSequencePlayer::GetTimeAdvanceResult

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFSequencePlayer.cpp, строка 133 · function

```
ETypeAdvanceAnim UE::UAF::FUAFSequencePlayer::GetTimeAdvanceResult() const
```

Возвращает результат DecompressAnimOp.GetTimeAdvanceResult без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает DecompressAnimOp.GetTimeAdvanceResult()
```

<a id="sym-346321"></a>

## UE::UAF::FUAFSequencePlayer::ExtractRootMotion

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFSequencePlayer.cpp, строка 138 · function

```
FTransform UE::UAF::FUAFSequencePlayer::ExtractRootMotion(float StartTime,float DeltaTime,bool bAllowLooping) const
```

AST · строки 138–154

```
140 Если (const UAnimSequence* AnimSequence = DecompressAnimOp.GetAnimSequence())
143   Вызывает check(AnimSequence->IsValidLowLevel())
145   Объявляет — const bool bIsLooping = IsLooping();
148   Записывает в StartTime значение FMath::Clamp(StartTime, 0.0f, AnimSequence->GetPlayLength())
150   Возвращает AnimSequence->ExtractRootMotion(FAnimExtractContext(static_cast<double>(StartTime), true, FDeltaTimeRecord(DeltaTime), bAllowLooping && bIsLooping))
153 Возвращает FTransform::Identity
```

<a id="sym-346322"></a>

## UE::UAF::FUAFSequencePlayer::IsLooping

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFSequencePlayer.cpp, строка 156 · function

```
bool UE::UAF::FUAFSequencePlayer::IsLooping() const
```

Возвращает результат DecompressAnimOp.IsLooping без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–159

```
158 Возвращает DecompressAnimOp.IsLooping()
```

<a id="sym-346323"></a>

## UE::UAF::FUAFSequencePlayer::GetCurrentTime

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFSequencePlayer.cpp, строка 161 · function

```
float UE::UAF::FUAFSequencePlayer::GetCurrentTime() const
```

Возвращает результат DecompressAnimOp.GetCurrentTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает DecompressAnimOp.GetCurrentTime()
```

<a id="sym-346324"></a>

## UE::UAF::FUAFSequencePlayer::GetLength

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFSequencePlayer.cpp, строка 166 · function

```
float UE::UAF::FUAFSequencePlayer::GetLength() const
```

Возвращает результат DecompressAnimOp.GetDuration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает DecompressAnimOp.GetDuration()
```

<a id="sym-346325"></a>

## UE::UAF::FUAFSequencePlayerData::CreateInstance

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFSequencePlayer.cpp, строка 171 · function

```
FUAFAnimNodePtr UE::UAF::FUAFSequencePlayerData::CreateInstance(FUAFAnimGraphUpdateContext & Context) const
```

AST · строки 171–174

```
173 Возвращает MakeAnimNode<FUAFSequencePlayer>(Context, this)
```

<a id="sym-346326"></a>

## UE::UAF::FUAFSequencePlayerData::GetInterface

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFSequencePlayer.cpp, строка 176 · function

```
void * UE::UAF::FUAFSequencePlayerData::GetInterface(FUAFAnimNodeDataInterfaceId Id)
```

AST · строки 176–184

```
178 Если (Id == IUAFAnimNodeDataHasAsset::InterfaceId)
180   Возвращает static_cast<IUAFAnimNodeDataHasAsset*>(this)
183 Возвращает nullptr
```

<a id="sym-346327"></a>

## UE::UAF::FUAFSimpleTransitionData::CreateInstance

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFSimpleTransition.cpp, строка 12 · function

```
FUAFAnimNodePtr UE::UAF::FUAFSimpleTransitionData::CreateInstance(FUAFAnimGraphUpdateContext & Context,FUAFAnimNodePtr Source,FUAFAnimNodePtr Target) const
```

AST · строки 12–20

```
14 Если (Duration <= 0.0f)
16   Возвращает Target
19 Возвращает MakeAnimNode<FUAFSimpleTransition>(Context, Source, Target, Duration, BlendOption)
```

<a id="sym-346328"></a>

## UE::UAF::FUAFSimpleTransition::FUAFSimpleTransition

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFSimpleTransition.cpp, строка 22 · function

```
UE::UAF::FUAFSimpleTransition::FUAFSimpleTransition(FUAFAnimGraphUpdateContext & Context,FUAFAnimNodePtr InSource,FUAFAnimNodePtr InTarget,float InDuration,EAlphaBlendOption InBlendOption)
```

AST · строки 22–34

```
23 Инициализирует — : FUAFTimedTransition(Context, InSource, InTarget, InDuration, InBlendOption)
25 Вызывает InitializeAs<FUAFSimpleTransition>(Context)
27 Если (InSource && InTarget && InDuration > 0.0f)
29   Вызывает BlendAnimOp.SetDebugOwner(this)
30   Вызывает BlendAnimOp.SetBlendOption(InBlendOption)
32   Вызывает SetPostAnimOp(&BlendAnimOp)
```

<a id="sym-346329"></a>

## UE::UAF::FUAFSimpleTransition::PreUpdate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFSimpleTransition.cpp, строка 36 · function

```
void UE::UAF::FUAFSimpleTransition::PreUpdate(FUAFAnimGraphUpdateContext & GraphContext)
```

AST · строки 36–49

```
38 Вызывает SCOPED_NAMED_EVENT(AnimNode_Update_UAFBasocTransitionNode, FColor::Blue)
40 Вызывает FUAFTimedTransition::PreUpdate(GraphContext)
42 Если (!IsComplete())
44   Объявляет — const float SourceWeight = TimeRemaining / Duration;
45   Объявляет — const float TargetWeight = 1.0f - SourceWeight;
47   Вызывает BlendAnimOp.SetInterpolationAlpha(TargetWeight)
```

<a id="sym-346330"></a>

## UE::UAF::FUAFSimpleTransition::GetDebugName

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFSimpleTransition.cpp, строка 52 · function

```
FString UE::UAF::FUAFSimpleTransition::GetDebugName() const
```

AST · строки 52–56

```
54 Объявляет — static FString SimpleTransitionName("Simple Transition");
55 Возвращает SimpleTransitionName
```

<a id="sym-346331"></a>

## UE::UAF::FUAFSimpleTransition::GetDebugStruct

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFSimpleTransition.cpp, строка 58 · function

```
UStruct * UE::UAF::FUAFSimpleTransition::GetDebugStruct() const
```

Возвращает результат FUAFSimpleTransitionData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает FUAFSimpleTransitionData::StaticStruct()
```

<a id="sym-346332"></a>

## UE::UAF::FUAFSteeringNodeData::CreateInstance

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFSteeringNode.cpp, строка 10 · function

```
FUAFAnimNodePtr UE::UAF::FUAFSteeringNodeData::CreateInstance(FUAFAnimGraphUpdateContext & Context) const
```

AST · строки 10–13

```
12 Возвращает MakeAnimNode<FUAFSteeringNode>(Context, *this)
```

<a id="sym-346333"></a>

## UE::UAF::FUAFSteeringNode::FUAFSteeringNode

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFSteeringNode.cpp, строка 15 · function

```
UE::UAF::FUAFSteeringNode::FUAFSteeringNode(FUAFAnimGraphUpdateContext & Context,const FUAFSteeringNodeData & InData)
```

AST · строки 15–31

```
16 Инициализирует — : FUAFModifierAnimNode(Context) , Data(&InData)
19 Вызывает InitializeAs<FUAFSteeringNode>(Context)
20 Вызывает InitializeModifier(Context, InData)
22 Если (FUAFAnimNodePtr Child = GetChild())
25   Записывает в SteeringAnimOp.RootMotionProvider значение Child->GetInterface<IUAFRootMotionProvider>()
26   Записывает в SteeringAnimOp.Timeline значение Child->GetInterface<IUAFAnimNodeTimeline>()
29 Записывает в SteeringAnimOp.HostObject значение Context.GetHostObject()
30 Вызывает SetPostAnimOp(&SteeringAnimOp)
```

<a id="sym-346334"></a>

## UE::UAF::FUAFSteeringNode::GetDebugName

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFSteeringNode.cpp, строка 34 · function

```
FString UE::UAF::FUAFSteeringNode::GetDebugName() const
```

AST · строки 34–38

```
36 Объявляет — static FString SteeringNodeName("Steering");
37 Возвращает SteeringNodeName
```

<a id="sym-346335"></a>

## UE::UAF::FUAFSteeringNode::GetDebugStruct

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFSteeringNode.cpp, строка 40 · function

```
UStruct * UE::UAF::FUAFSteeringNode::GetDebugStruct() const
```

Возвращает результат FUAFSteeringNodeData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает FUAFSteeringNodeData::StaticStruct()
```

<a id="sym-346336"></a>

## UE::UAF::FUAFSteeringNode::PreUpdate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFSteeringNode.cpp, строка 46 · function

```
void UE::UAF::FUAFSteeringNode::PreUpdate(FUAFAnimGraphUpdateContext & GraphContext)
```

AST · строки 46–64

```
49 Записывает в SteeringAnimOp.Alpha значение Data->Alpha.GetValue(GraphContext.GetVariablesOwner())
50 Записывает в SteeringAnimOp.AnimatedTargetTime значение Data->AnimatedTargetTime.GetValue(GraphContext.GetVariablesOwner())
51 Записывает в SteeringAnimOp.DisableAdditiveBelowSpeed значение Data->DisableAdditiveBelowSpeed.GetValue(GraphContext.GetVariablesOwner())
52 Записывает в SteeringAnimOp.DisableSteeringBelowSpeed значение Data->DisableSteeringBelowSpeed.GetValue(GraphContext.GetVariablesOwner())
53 Записывает в SteeringAnimOp.TargetOrientation значение Data->TargetOrientation.GetValue(GraphContext.GetVariablesOwner())
54 Записывает в SteeringAnimOp.RootBoneTransform значение Data->RootBoneTransform.GetValue(GraphContext.GetVariablesOwner())
55 Записывает в SteeringAnimOp.ProceduralTargetTime значение Data->ProceduralTargetTime.GetValue(GraphContext.GetVariablesOwner())
56 Записывает в SteeringAnimOp.RootMotionAngleThresholdDegrees значение Data->RootMotionAngleThresholdDegrees.GetValue(GraphContext.GetVariablesOwner())
57 Записывает в SteeringAnimOp.MinScaleRatio значение Data->MinScaleRatio.GetValue(GraphContext.GetVariablesOwner())
58 Записывает в SteeringAnimOp.MaxScaleRatio значение Data->MaxScaleRatio.GetValue(GraphContext.GetVariablesOwner())
60 Вызывает UAF_TRACE_ANIMNODE_VALUE(GraphContext, this, "Alpha", SteeringAnimOp.Alpha)
61 Вызывает UAF_TRACE_ANIMNODE_VALUE(GraphContext, this, "TargetOrientation", FStructView::Make(SteeringAnimOp.TargetOrientation))
63 Вызывает FUAFAnimNode::PreUpdate(GraphContext)
```

<a id="sym-346337"></a>

## UE::UAF::FUAFSteeringNode::PostUpdate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFSteeringNode.cpp, строка 66 · function

```
void UE::UAF::FUAFSteeringNode::PostUpdate(FUAFAnimGraphUpdateContext & GraphContext)
```

AST · строки 66–78

```
68 Вызывает FUAFAnimNode::PostUpdate(GraphContext)
70 Записывает в SteeringAnimOp.DeltaTime значение GraphContext.GetDeltaTime()
72 Если (FUAFAnimNodePtr Child = GetChild())
75   Записывает в SteeringAnimOp.RootMotionProvider значение Child->GetInterface<IUAFRootMotionProvider>()
76   Записывает в SteeringAnimOp.Timeline значение Child->GetInterface<IUAFAnimNodeTimeline>()
```

<a id="sym-346338"></a>

## UE::UAF::FUAFTimedTransition::FUAFTimedTransition

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFTimedTransition.cpp, строка 11 · function

```
UE::UAF::FUAFTimedTransition::FUAFTimedTransition(FUAFAnimGraphUpdateContext & Context,FUAFAnimNodePtr InSource,FUAFAnimNodePtr InTarget,float InDuration,EAlphaBlendOption InBlendOption)
```

AST · строки 11–48

```
12 Инициализирует — : FUAFAnimNode(Context) , Duration(InDuration) , BlendOption(InBlendOption) , TimeRemaining(InDuration)
17 Вызывает checkf(InSource || InTarget, TEXT("Must have a source and/or target to generate a transition"))
18 Вызывает InitializeAs<FUAFTimedTransition>(Context)
20 Вызывает SetPostAnimOp(nullptr)
22 Если (InSource && InTarget && InDuration > 0.0f)
24   Вызывает AddChild(InSource)
25   Вызывает AddChild(InTarget)
27   Вызывает InSource->SetIsBlendingOut(true)
29 Иначе
29   Если (InTarget)
32     Вызывает AddChild(nullptr)
33     Вызывает AddChild(InTarget)
35     Записывает в Duration значение 0.0f
36     Записывает в TimeRemaining значение 0.0f
38   Иначе
42     Вызывает AddChild(nullptr)
43     Вызывает AddChild(nullptr)
45     Записывает в Duration значение 0.0f
46     Записывает в TimeRemaining значение 0.0f
```

<a id="sym-346339"></a>

## UE::UAF::FUAFTimedTransition::NotifyTransitionComplete

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFTimedTransition.cpp, строка 50 · function

```
void UE::UAF::FUAFTimedTransition::NotifyTransitionComplete(const IUAFTransitionNode & TransitionNode)
```

Выполняет присваивание bNestedTransitionComplete из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–53

```
52 Записывает в bNestedTransitionComplete значение true
```

<a id="sym-346340"></a>

## UE::UAF::FUAFTimedTransition::ReleaseSource

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFTimedTransition.cpp, строка 55 · function

```
FUAFAnimNodePtr UE::UAF::FUAFTimedTransition::ReleaseSource()
```

AST · строки 55–63

```
57 Вызывает checkf(IsComplete(), TEXT("Attempting to release ownership of the transition source before it has completed."))
59 Объявляет — FUAFAnimNodePtr Source = GetChildAt(SourceChildIndex);
60 Вызывает SetChildAt(SourceChildIndex, nullptr)
62 Возвращает Source
```

<a id="sym-346341"></a>

## UE::UAF::FUAFTimedTransition::ReleaseTarget

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFTimedTransition.cpp, строка 65 · function

```
FUAFAnimNodePtr UE::UAF::FUAFTimedTransition::ReleaseTarget()
```

AST · строки 65–73

```
67 Вызывает checkf(IsComplete(), TEXT("Attempting to release ownership of the transition target before it has completed."))
69 Объявляет — FUAFAnimNodePtr Target = GetChildAt(TargetChildIndex);
70 Вызывает SetChildAt(TargetChildIndex, nullptr)
72 Возвращает Target
```

<a id="sym-346342"></a>

## UE::UAF::FUAFTimedTransition::PreUpdate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFTimedTransition.cpp, строка 75 · function

```
void UE::UAF::FUAFTimedTransition::PreUpdate(FUAFAnimGraphUpdateContext & GraphContext)
```

AST · строки 75–148

```
77 Вызывает SCOPED_NAMED_EVENT(AnimNode_Update_UAFBasocTransitionNode, FColor::Blue)
79 Если (!IsComplete())
81   Объявляет — const float CurrentWeight = GetTotalWeight();
83   Обновляет TimeRemaining операцией -= с GraphContext.GetDeltaTime()
85   Если (TimeRemaining <= 0.0f)
88     Записывает в TimeRemaining значение 0.0f
91     Вызывает SetChildAt(SourceChildIndex, nullptr)
92     Вызывает SetPostAnimOp(nullptr)
94     Если (FUAFAnimNode* ParentNode = GetParent())
97       Если (IUAFTransitionContainerNode* ParentContainer = ParentNode->GetInterface<IUAFTransitionContainerNode>())
99         Вызывает ParentContainer->NotifyTransitionComplete(*this)
103   Иначе
106     Если (bNestedTransitionComplete)
108       Если (FUAFAnimNode* SourceChild = GetChildAt(SourceChildIndex))
111         Если (IUAFTransitionNode* NestedTransition = SourceChild->GetInterface<IUAFTransitionNode>())
113           Если (NestedTransition->IsComplete())
115             Объявляет — FUAFAnimNodePtr NewSource = NestedTransition->Prune();
116             Вызывает SetChildAt(SourceChildIndex, NewSource)
120       Записывает в bNestedTransitionComplete значение false
123     Объявляет — const float SourceWeight = TimeRemaining / Duration;
124     Объявляет — const float TargetWeight = 1.0f - SourceWeight;
126     Вызывает UAF_TRACE_ANIMNODE_VALUE(GraphContext, this, "TransitionTargetWeight", TargetWeight)
128     Вызывает GetChildAt(SourceChildIndex)->SetTotalWeight(CurrentWeight * SourceWeight)
129     Вызывает GetChildAt(TargetChildIndex)->SetTotalWeight(CurrentWeight * TargetWeight)
132 Иначе
135   Вызывает ensure(GetPostAnimOp() == nullptr)
137   Если (FUAFAnimNode* ParentNode = GetParent())
142     Если (IUAFTransitionContainerNode* ParentContainer = ParentNode->GetInterface<IUAFTransitionContainerNode>())
144       Вызывает ParentContainer->NotifyTransitionComplete(*this)
```

<a id="sym-346343"></a>

## UE::UAF::FUAFTimedTransition::GetInterface

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFTimedTransition.cpp, строка 150 · function

```
void * UE::UAF::FUAFTimedTransition::GetInterface(FUAFAnimNodeInterfaceId Id)
```

AST · строки 150–167

```
152 Если (Id == IUAFTransitionNode::InterfaceId)
154   Возвращает static_cast<IUAFTransitionNode*>(this)
156 Если (Id == IUAFTransitionContainerNode::InterfaceId)
158   Возвращает static_cast<IUAFTransitionContainerNode*>(this)
161 Если (const FUAFAnimNodePtr& Target = GetChildAt(TargetChildIndex))
163   Возвращает Target->GetInterface(Id)
166 Возвращает nullptr
```

<a id="sym-346344"></a>

## UE::UAF::FUAFTimedTransition::GetDebugName

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFTimedTransition.cpp, строка 170 · function

```
FString UE::UAF::FUAFTimedTransition::GetDebugName() const
```

AST · строки 170–174

```
172 Объявляет — static FString TimedTransitionName("Timed Transition");
173 Возвращает TimedTransitionName
```

<a id="sym-346345"></a>

## UE::UAF::FUAFTimedTransition::GetDebugStruct

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimNodes/UAFTimedTransition.cpp, строка 176 · function

```
UStruct * UE::UAF::FUAFTimedTransition::GetDebugStruct() const
```

Возвращает результат FUAFTransitionNodeData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает FUAFTransitionNodeData::StaticStruct()
```

<a id="sym-346346"></a>

## UE::UAF::FUAFAnimOp::FUAFAnimOp

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOpCore/UAFAnimOp.cpp, строка 7 · function

```
UE::UAF::FUAFAnimOp::FUAFAnimOp(uint8 InNumInputs)
```

AST · строки 7–10

```
8 Инициализирует — : NumInputs(InNumInputs)
9 Пустое тело функции.
```

<a id="sym-346347"></a>

## UE::UAF::FUAFAnimOp::~FUAFAnimOp

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOpCore/UAFAnimOp.cpp, строка 12 · function

```
UE::UAF::FUAFAnimOp::~FUAFAnimOp()
```

AST · строки 12–17

```
14 Ветка препроцессора — #if DO_CHECK
15   Вызывает checkf(bIsInitialized, TEXT("Attempting to destroy an anim op that was not initialized. Did you forget to call InitializeAs?"))
```

<a id="sym-346348"></a>

## UE::UAF::FUAFAnimOp::EvaluateValues

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOpCore/UAFAnimOp.cpp, строка 19 · function

```
void UE::UAF::FUAFAnimOp::EvaluateValues(FUAFAnimOpValueEvaluator & Evaluator)
```

AST · строки 19–22

```
20 Пустое тело функции.
```

<a id="sym-346349"></a>

## UE::UAF::FUAFAnimOp::EvaluateNotifies

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOpCore/UAFAnimOp.cpp, строка 24 · function

```
void UE::UAF::FUAFAnimOp::EvaluateNotifies(FUAFAnimOpNotifyEvaluator & Evaluator)
```

AST · строки 24–27

```
25 Пустое тело функции.
```

<a id="sym-346350"></a>

## UE::UAF::FUAFAnimOp::EvaluateSynchronization

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOpCore/UAFAnimOp.cpp, строка 29 · function

```
void UE::UAF::FUAFAnimOp::EvaluateSynchronization(FUAFAnimOpSyncEvaluator & Evaluator)
```

AST · строки 29–32

```
30 Пустое тело функции.
```

<a id="sym-346351"></a>

## UE::UAF::FUAFAnimOpArrayView::GetAnimOps

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOpCore/UAFAnimOpArrayView.cpp, строка 9 · function

```
void UE::UAF::FUAFAnimOpArrayView::GetAnimOps(TAdderRef<const FUAFAnimOp * > OutAnimOps) const
```

AST · строки 9–15

```
11 Перебор — for (const FUAFAnimOp* AnimOp : AnimOps)
13   Вызывает OutAnimOps.Add(AnimOp)
```

<a id="sym-346352"></a>

## UE::UAF::FUAFAnimOpArrayView::EvaluateValues

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOpCore/UAFAnimOpArrayView.cpp, строка 17 · function

```
void UE::UAF::FUAFAnimOpArrayView::EvaluateValues(FUAFAnimOpValueEvaluator & Evaluator)
```

AST · строки 17–31

```
19 Объявляет — TUAFStack<FPoseValueBundleCoWRef>& EvaluationStack = Evaluator.GetEvaluationStack();
21 Перебор — for (FUAFAnimOp* AnimOp : AnimOps)
23   Если (EvaluationStack.Num() < AnimOp->GetNumInputs())
23     Операция — [[unlikely]] { UE_LOGF(LogAnimation, Warning, "Too few inputs provided, AnimOp will be skipped."); continue; }
29   Вызывает AnimOp->EvaluateValues(Evaluator)
```

<a id="sym-346353"></a>

## UE::UAF::FUAFAnimOpArrayView::EvaluateNotifies

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOpCore/UAFAnimOpArrayView.cpp, строка 33 · function

```
void UE::UAF::FUAFAnimOpArrayView::EvaluateNotifies(FUAFAnimOpNotifyEvaluator & Evaluator)
```

AST · строки 33–45

```
35 Перебор — for (FUAFAnimOp* AnimOp : AnimOps)
37   Если (!AnimOp->HasEvaluateNotifies())
37     Операция — [[likely]] { // We skip AnimOps that don't implement EvaluateNotifies since most of them don't continue; }
43   Вызывает AnimOp->EvaluateNotifies(Evaluator)
```

<a id="sym-346354"></a>

## UE::UAF::FUAFAnimOpArrayView::EvaluateSynchronization

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOpCore/UAFAnimOpArrayView.cpp, строка 47 · function

```
void UE::UAF::FUAFAnimOpArrayView::EvaluateSynchronization(FUAFAnimOpSyncEvaluator & Evaluator)
```

AST · строки 47–53

```
49 Перебор — for (FUAFAnimOp* AnimOp : AnimOps)
51   Вызывает AnimOp->EvaluateSynchronization(Evaluator)
```

<a id="sym-346355"></a>

## UE::UAF::FUAFAnimOpEvaluator::FUAFAnimOpEvaluator

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOpCore/UAFAnimOpEvaluator.cpp, строка 7 · prototype

```
UE::UAF::FUAFAnimOpEvaluator::FUAFAnimOpEvaluator()
```

Явное объявление · строки 7–7

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-346356"></a>

## UE::UAF::FUAFAnimOpEvaluator::~FUAFAnimOpEvaluator

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOpCore/UAFAnimOpEvaluator.cpp, строка 9 · prototype

```
UE::UAF::FUAFAnimOpEvaluator::~FUAFAnimOpEvaluator()
```

Явное объявление · строки 9–9

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-346357"></a>

## UE::UAF::FUAFAnimOpNotifyEvaluator::FUAFAnimOpNotifyEvaluator

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOpCore/UAFAnimOpNotifyEvaluator.cpp, строка 9 · prototype

```
UE::UAF::FUAFAnimOpNotifyEvaluator::FUAFAnimOpNotifyEvaluator()
```

Явное объявление · строки 9–9

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-346358"></a>

## UE::UAF::FUAFAnimOpNotifyEvaluator::~FUAFAnimOpNotifyEvaluator

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOpCore/UAFAnimOpNotifyEvaluator.cpp, строка 11 · prototype

```
UE::UAF::FUAFAnimOpNotifyEvaluator::~FUAFAnimOpNotifyEvaluator()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-346359"></a>

## UE::UAF::FUAFAnimOpValueEvaluationContext::FUAFAnimOpValueEvaluationContext

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOpCore/UAFAnimOpValueEvaluator.cpp, строка 13 · prototype

```
UE::UAF::FUAFAnimOpValueEvaluationContext::FUAFAnimOpValueEvaluationContext()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-346360"></a>

## UE::UAF::FUAFAnimOpValueEvaluationContext::FUAFAnimOpValueEvaluationContext

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOpCore/UAFAnimOpValueEvaluator.cpp, строка 15 · function

```
UE::UAF::FUAFAnimOpValueEvaluationContext::FUAFAnimOpValueEvaluationContext(TNonNullPtr<const UAbstractSkeletonSetBinding> InSetBinding,const USkeletalMesh * InSkeletalMesh,FName InSetName)
```

AST · строки 15–29

```
17 Если (const FAttributeBindingDataPtr& InBindingData = GAttributeBindingDataCache.GetOrAdd(InSetBinding, InSkeletalMesh))
19   Если (FAttributeNamedSetPtr InNamedSet = InBindingData->FindNamedSet(InSetName))
21     Записывает в SetBinding значение InSetBinding
22     Записывает в SkeletalMesh значение InSkeletalMesh
23     Записывает в Skeleton значение InSetBinding->GetSkeleton()
24     Записывает в BindingData значение InBindingData
25     Записывает в NamedSet значение MoveTemp(InNamedSet)
26     Записывает в DefaultAttributeValues значение NamedSet->GetDefaultAttributeValues()
```

<a id="sym-346361"></a>

## UE::UAF::FUAFAnimOpValueEvaluationContext::SetNamedSet

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOpCore/UAFAnimOpValueEvaluator.cpp, строка 31 · function

```
bool UE::UAF::FUAFAnimOpValueEvaluationContext::SetNamedSet(FName InSetName)
```

AST · строки 31–45

```
33 Если (BindingData)
35   Если (FAttributeNamedSetPtr InNamedSet = BindingData->FindNamedSet(InSetName))
37     Записывает в NamedSet значение MoveTemp(InNamedSet)
38     Записывает в DefaultAttributeValues значение NamedSet->GetDefaultAttributeValues()
39     Возвращает true
44 Возвращает false
```

<a id="sym-346362"></a>

## UE::UAF::FUAFAnimOpValueEvaluator::FUAFAnimOpValueEvaluator

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOpCore/UAFAnimOpValueEvaluator.cpp, строка 47 · function

```
UE::UAF::FUAFAnimOpValueEvaluator::FUAFAnimOpValueEvaluator(TNonNullPtr<const UAbstractSkeletonSetBinding> SetBinding,const USkeletalMesh * SkeletalMesh,FName SetName,int32 InCurrentLOD)
```

AST · строки 47–54

```
48 Инициализирует — : EvaluationStack(VALUE_STACK_NAME) , ValueTransformerMap(FValueRuntimeRegistry::Get().GetTransformerMap()) , CurrentLOD(InCurrentLOD)
52 Вызывает EvaluationContextStack.Push(FUAFAnimOpValueEvaluationContext(SetBinding, SkeletalMesh, SetName))
53 Вызывает checkf(EvaluationContextStack.Last().IsValid(), TEXT("Pushed an invalid AnimOp value evaluation context."))
```

<a id="sym-346363"></a>

## UE::UAF::FUAFAnimOpValueEvaluator::GetActiveEvaluationContext

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOpCore/UAFAnimOpValueEvaluator.cpp, строка 56 · function

```
const FUAFAnimOpValueEvaluationContext & UE::UAF::FUAFAnimOpValueEvaluator::GetActiveEvaluationContext() const
```

Возвращает результат EvaluationContextStack.Last без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 56–59

```
58 Возвращает EvaluationContextStack.Last()
```

<a id="sym-346364"></a>

## UE::UAF::FUAFAnimOpValueEvaluator::GetActiveNamedSet

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOpCore/UAFAnimOpValueEvaluator.cpp, строка 61 · function

```
const FAttributeNamedSetPtr & UE::UAF::FUAFAnimOpValueEvaluator::GetActiveNamedSet() const
```

Границы Ctags · строки 61–64

```
63 Возвращает EvaluationContextStack.Last().GetNamedSet()
```

<a id="sym-346365"></a>

## UE::UAF::FUAFAnimOpValueEvaluator::PushEvaluationContext

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOpCore/UAFAnimOpValueEvaluator.cpp, строка 66 · function

```
bool UE::UAF::FUAFAnimOpValueEvaluator::PushEvaluationContext(TNonNullPtr<const UAbstractSkeletonSetBinding> SetBinding,const USkeletalMesh * SkeletalMesh,FName SetName)
```

AST · строки 66–78

```
68 Объявляет — FUAFAnimOpValueEvaluationContext NewContext(SetBinding, SkeletalMesh, SetName);
69 Если (NewContext.IsValid())
71   Вызывает EvaluationContextStack.Push(MoveTemp(NewContext))
72   Вызывает checkf(EvaluationContextStack.Last().IsValid(), TEXT("Pushed an invalid AnimOp value evaluation context."))
73   Возвращает true
77 Возвращает false
```

<a id="sym-346366"></a>

## UE::UAF::FUAFAnimOpValueEvaluator::PushEvaluationContext

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOpCore/UAFAnimOpValueEvaluator.cpp, строка 80 · function

```
bool UE::UAF::FUAFAnimOpValueEvaluator::PushEvaluationContext(FName SetName)
```

AST · строки 80–93

```
83 Объявляет — FUAFAnimOpValueEvaluationContext NewContext = EvaluationContextStack.Last();
84 Если (NewContext.SetNamedSet(SetName))
86   Вызывает EvaluationContextStack.Push(MoveTemp(NewContext))
87   Вызывает checkf(EvaluationContextStack.Last().IsValid(), TEXT("Pushed an invalid AnimOp value evaluation context."))
88   Возвращает true
92 Возвращает false
```

<a id="sym-346367"></a>

## UE::UAF::FUAFAnimOpValueEvaluator::PopEvaluationContext

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOpCore/UAFAnimOpValueEvaluator.cpp, строка 95 · function

```
bool UE::UAF::FUAFAnimOpValueEvaluator::PopEvaluationContext()
```

AST · строки 95–105

```
97 Если (EvaluationContextStack.Num() > 1)
99   Вызывает EvaluationContextStack.Pop(EAllowShrinking::No)
100   Возвращает true
104 Возвращает false
```

<a id="sym-346368"></a>

## UE::UAF::Private::CollectAnimOps

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOpCore/UAFInstancedAnimOpList.cpp, строка 14 · function

```
void UE::UAF::Private::CollectAnimOps(const TArrayView<const FUAFAnimOp * const> & AnimOps,FUAFInstancedAnimOpList & OutAnimOps)
```

AST · строки 14–34

```
16 Перебор — for (const FUAFAnimOp* AnimOp : AnimOps)
18   Объявляет — const UScriptStruct* AnimOpType = AnimOp->GetStruct();
19   Если (AnimOpType == FUAFAnimOpListBase::StaticStruct())
21     Объявляет — const FUAFAnimOpListBase* AnimOpList = static_cast<const FUAFAnimOpListBase*>(AnimOp);
23     Объявляет — TArray<const FUAFAnimOp*> NestedAnimOps;
24     Вызывает AnimOpList->GetAnimOps(NestedAnimOps)
26     Вызывает CollectAnimOps(NestedAnimOps, OutAnimOps)
28   Иначе
30     Вызывает OutAnimOps.AnimOps.Add(FInstancedStruct(AnimOpType))
31     Вызывает AnimOpType->CopyScriptStruct(OutAnimOps.AnimOps.Last().GetMutableMemory(), AnimOp)
```

<a id="sym-346369"></a>

## UE::UAF::FUAFInstancedAnimOpList::FUAFInstancedAnimOpList

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOpCore/UAFInstancedAnimOpList.cpp, строка 37 · function

```
UE::UAF::FUAFInstancedAnimOpList::FUAFInstancedAnimOpList(const TArray<FUAFAnimOp * > & InAnimOps)
```

AST · строки 37–40

```
39 Вызывает Private::CollectAnimOps(MakeConstArrayView(InAnimOps.GetData(), InAnimOps.Num()), *this)
```

<a id="sym-346370"></a>

## UE::UAF::FUAFApplyAdditiveAnimOp::FUAFApplyAdditiveAnimOp

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOps/UAFApplyAdditiveAnimOp.cpp, строка 14 · function

```
UE::UAF::FUAFApplyAdditiveAnimOp::FUAFApplyAdditiveAnimOp()
```

AST · строки 14–18

```
15 Инициализирует — : FUAFAnimOp(2)
17 Вызывает InitializeAs<FUAFApplyAdditiveAnimOp>()
```

<a id="sym-346371"></a>

## UE::UAF::FUAFApplyAdditiveAnimOp::EvaluateValues

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOps/UAFApplyAdditiveAnimOp.cpp, строка 20 · function

```
void UE::UAF::FUAFApplyAdditiveAnimOp::EvaluateValues(FUAFAnimOpValueEvaluator & Evaluator)
```

AST с фрагментами · строки 20–91

```
22 Объявляет — const FUAFAnimOpValueEvaluationContext& AnimOpEvaluationContext = Evaluator.GetActiveEvaluationContext();
25 Объявляет — FPoseValueBundleCoWRef AdditiveInput = Evaluator.GetEvaluationStack().Pop();
26 Объявляет — FPoseValueBundleCoWRef BaseInput = Evaluator.GetEvaluationStack().Pop();
28 Объявляет — const FPoseValueBundle& Additive = AdditiveInput.Get();
29 Объявляет — FPoseValueBundle& Base = BaseInput.GetMutable();
33 Если (!FAnimWeight::IsRelevant(AdditiveWeight) || Additive.IsEmpty())
35   Вызывает Evaluator.GetEvaluationStack().Push(MoveTemp(BaseInput))
36   Завершает вызов без значения
40 Если (!Additive.IsAdditive())
42   Вызывает Evaluator.GetEvaluationStack().Push(MoveTemp(BaseInput))
43   Вызывает UE_LOGF(LogAnimation, Error, "FUAFApplyAdditiveAnimOp::EvaluateValues - The provided additive animation is not an additive")
44   Завершает вызов без значения
48 Если (Base.IsEmpty())
50   Вызывает check(BaseInput.IsMutable())
51   Вызывает BaseInput.GetMutable().InitWithValueSpace(FValueSpace(EValueSpaceType::Local))
53   Вызывает UE_LOGF(LogAnimation, Warning, "FUAFApplyAdditiveAnimOp::EvaluateValues - The base input is empty. Will use a ref pose instead.")
57 Вызывает check(Base.GetNamedSet() == Additive.GetNamedSet())
60 Объявляет — bool bHasToConvertBaseToMeshSpace = false;
61 Если (Additive.GetValueSpace().GetMixedSpaceFlags() == EMixedSpaceFlags::MeshRotation)
63   Объявляет — const FValueSpace BaseSpace = Base.GetValueSpace();
64   Записывает в bHasToConvertBaseToMeshSpace значение BaseSpace.GetMixedSpaceFlags() != EMixedSpaceFlags::MeshRotation
68 Если (bHasToConvertBaseToMeshSpace)
70   Вызывает Transformers::FBoneSpace::LocalToMeshRotation(Base, Base)
73 Если (OptionalBlendMask)
75   Объявляет — FValueBundleStack PerValueWeights(Evaluator.GetActiveNamedSet());
76   Вызывает BuildPerValueWeights(Evaluator, Base, PerValueWeights)
77   Вызывает Transformers::FApplyAdditiveSpace::Apply(Evaluator.GetTransformerMap(), Base, Additive, PerValueWeights, AdditiveWeight, Base)
79 Иначе
81   Вызывает Transformers::FApplyAdditiveSpace::Apply(Evaluator.GetTransformerMap(), Base, Additive, AdditiveWeight, Base)
84 Если (bHasToConvertBaseToMeshSpace)
86   Вызывает Transformers::FBoneSpace::MeshRotationToLocal(Base, Base)
89 Вызывает Transformers::FSanitize::Apply(Evaluator.GetTransformerMap(), Base)
90 Вызывает Evaluator.GetEvaluationStack().Push(MoveTemp(BaseInput))
```

<a id="sym-346372"></a>

## UE::UAF::FUAFApplyAdditiveAnimOp::SetAdditiveWeight

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOps/UAFApplyAdditiveAnimOp.cpp, строка 93 · function

```
void UE::UAF::FUAFApplyAdditiveAnimOp::SetAdditiveWeight(const float InWeight)
```

Выполняет присваивание AdditiveWeight из InWeight. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–96

```
95 Записывает в AdditiveWeight значение InWeight
```

<a id="sym-346373"></a>

## UE::UAF::FUAFApplyAdditiveAnimOp::SetBlendMask

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOps/UAFApplyAdditiveAnimOp.cpp, строка 98 · function

```
void UE::UAF::FUAFApplyAdditiveAnimOp::SetBlendMask(const TObjectPtr<UUAFBlendMask> InBlendMask)
```

Выполняет присваивание OptionalBlendMask из InBlendMask. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 98–101

```
100 Записывает в OptionalBlendMask значение InBlendMask
```

<a id="sym-346374"></a>

## UE::UAF::FUAFApplyAdditiveAnimOp::BuildPerValueWeights

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOps/UAFApplyAdditiveAnimOp.cpp, строка 103 · function

```
void UE::UAF::FUAFApplyAdditiveAnimOp::BuildPerValueWeights(const FUAFAnimOpValueEvaluator & Evaluator,const FPoseValueBundle & BaseInput,FValueBundleStack & OutPerValueWeights)
```

AST · строки 103–196

```
105 Если (OptionalBlendMask == nullptr)
107   Завершает вызов без значения
110 Объявляет — UScriptStruct* FloatAttributeType = FFloatAnimationAttribute::StaticStruct();
111 Объявляет — const TObjectPtr<USkeleton> SourceSkeleton = OptionalBlendMask->GetSkeleton();
112 Объявляет — const UUAFBlendMask::FSkeletonBoneWeightArray& BoneMaskWeights = OptionalBlendMask->GetSkeletonBoneWeights();
113 Объявляет — const UUAFBlendMask::FSkeletonCurveWeightArray& CurveMaskWeights = OptionalBlendMask->GetSkeletonCurveWeights();
114 Объявляет — const UUAFBlendMask::FSkeletonAttributeWeightArray& AttributeMaskWeights = OptionalBlendMask->GetSkeletonAttributeWeights();
117 Объявляет — FBoundMapCollection& PerValueWeightMaps = OutPerValueWeights.GetBoundValueMaps();
118 Цикл — for (auto It = BaseInput.GetBoundValueMaps().CreateConstIterator(); It; ++It)
120   Объявляет — UScriptStruct* AttributeType = It.GetAttributeType();
122   Объявляет — FAttributeMappingKey MappingKey = FAttributeMappingKey::MakeFromTo(AttributeType, FloatAttributeType);
124   Объявляет — TBoundValueMap<FFloatAnimationAttribute>* SetWeights = PerValueWeightMaps.Add<FFloatAnimationAttribute>(MappingKey);
127   Если (const TBoundValueMap<FBoneTransformAnimationAttribute>* BoneMap = Cast<FBoneTransformAnimationAttribute>(It.GetMap()))
129     Объявляет — const FAttributeTypedSetPtr& BoneSet = BoneMap->GetTypedSet();
130     Объявляет — const int32 NumBonesInSet = BoneMap->Num();
132     Вызывает check(OptionalBlendMask->GetSkeletonBoneWeights().Num() >= NumBonesInSet)
134     Объявляет — const USkeleton* TargetSkeleton = Evaluator.GetActiveEvaluationContext().GetSkeleton();
135     Объявляет — const FSkeletonRemapping& SkeletonRemapping = UE::Anim::FSkeletonRemappingRegistry::Get().GetRemapping(SourceSkeleton, TargetSkeleton);
137     Цикл — for (FAttributeSetIndex SetIndex(0); SetIndex < NumBonesInSet; ++SetIndex)
139       Объявляет — const FAttributeBindingIndex BindingIndex = BoneSet->GetBindingIndex(SetIndex);
140       Объявляет — const FSkeletonPoseBoneIndex TargetSkeletonBoneIndex = BindingIndex;
141       Объявляет — int32 WeightIndex = TargetSkeletonBoneIndex.GetInt();
142       Если (SkeletonRemapping.IsValid())
144         Объявляет — const FSkeletonPoseBoneIndex SourceSkeletonBoneIndex(SkeletonRemapping.GetSourceSkeletonBoneIndex(TargetSkeletonBoneIndex.GetInt()));
145         Записывает в WeightIndex значение SourceSkeletonBoneIndex.IsValid() ? SourceSkeletonBoneIndex.GetInt() : INDEX_NONE
148       Записывает в (*SetWeights)[SetIndex].Value значение WeightIndex != INDEX_NONE ? BoneMaskWeights[WeightIndex] : 0.0f
149       Обновляет (*SetWeights)[SetIndex].Value операцией *= с AdditiveWeight
153   Иначе
153     Если (const TBoundValueMap<FFloatAnimationAttribute>* FloatMap = Cast<FFloatAnimationAttribute>(It.GetMap()))
155       Вызывает SetWeights->FillWithValue(FFloatAnimationAttribute{ 0.0f })
158       Объявляет — const FAttributeTypedSetPtr& FloatSet = FloatMap->GetTypedSet();
159       Вызывает CurveMaskWeights.ForEachElement([&FloatSet, SetWeights, ActiveAdditiveWeight = AdditiveWeight](const UE::Anim::FCurveElement& Curve) { const FAttributeSetIndex SetIndex = FloatSet->FindIndex(Curve.Name); if (SetIndex.IsValid()) { (*SetWeights)[SetIndex].Value = Curve.Value; (*SetWeights)[SetIndex].Value *= ActiveAdditiveWeight; } })
170       Перебор — for (const FBlendProfileStandaloneCachedData::FMaskedAttributeWeight& AttributeWeight : AttributeMaskWeights)
172         Объявляет — const FAttributeSetIndex SetIndex = FloatSet->FindIndex(AttributeWeight.Attribute.GetName());
173         Если (SetIndex.IsValid())
175           Записывает в (*SetWeights)[SetIndex].Value значение AttributeWeight.Weight
176           Обновляет (*SetWeights)[SetIndex].Value операцией *= с AdditiveWeight
180     Иначе
182       Вызывает SetWeights->FillWithValue(FFloatAnimationAttribute{ 0.0f })
184       Объявляет — const FAttributeTypedSetPtr& TypedSet = It.GetMap()->GetTypedSet();
185       Перебор — for (const FBlendProfileStandaloneCachedData::FMaskedAttributeWeight& AttributeWeight : AttributeMaskWeights)
187         Объявляет — const FAttributeSetIndex SetIndex = TypedSet->FindIndex(AttributeWeight.Attribute.GetName());
188         Если (SetIndex.IsValid())
190           Записывает в (*SetWeights)[SetIndex].Value значение AttributeWeight.Weight
191           Обновляет (*SetWeights)[SetIndex].Value операцией *= с AdditiveWeight
```

<a id="sym-346375"></a>

## UE::UAF::FUAFApplyAdditiveAnimOp::BuildPerValueWeights::__anone1d1ab460102

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOps/UAFApplyAdditiveAnimOp.cpp, строка 160 · function

```
UE::UAF::FUAFApplyAdditiveAnimOp::BuildPerValueWeights::__anone1d1ab460102(const UE::Anim::FCurveElement& Curve)
```

Лямбда AST · строки 160–167

```
159 Захват лямбды — [&FloatSet, SetWeights, ActiveAdditiveWeight = AdditiveWeight]
161 Объявляет — const FAttributeSetIndex SetIndex = FloatSet->FindIndex(Curve.Name);
162 Если (SetIndex.IsValid())
164   Записывает в (*SetWeights)[SetIndex].Value значение Curve.Value
165   Обновляет (*SetWeights)[SetIndex].Value операцией *= с ActiveAdditiveWeight
```

<a id="sym-346376"></a>

## UE::UAF::FUAFBlendAccumulateAnimOp::FUAFBlendAccumulateAnimOp

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOps/UAFBlendAccumulateAnimOp.cpp, строка 10 · function

```
UE::UAF::FUAFBlendAccumulateAnimOp::FUAFBlendAccumulateAnimOp()
```

AST · строки 10–14

```
11 Инициализирует — : FUAFAnimOp(2)
13 Вызывает InitializeAs<FUAFBlendAccumulateAnimOp>()
```

<a id="sym-346377"></a>

## UE::UAF::FUAFBlendAccumulateAnimOp::EvaluateValues

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOps/UAFBlendAccumulateAnimOp.cpp, строка 16 · function

```
void UE::UAF::FUAFBlendAccumulateAnimOp::EvaluateValues(FUAFAnimOpValueEvaluator & Evaluator)
```

AST · строки 16–49

```
19 Объявляет — FPoseValueBundleCoWRef InputRefB = Evaluator.GetEvaluationStack().Pop();
20 Объявляет — FPoseValueBundleCoWRef InputRefA = Evaluator.GetEvaluationStack().Pop();
22 Объявляет — const FPoseValueBundle& InputA = InputRefA.Get();
23 Объявляет — const FPoseValueBundle& InputB = InputRefB.Get();
30 Если (InputA.IsEmpty())
32   Вызывает Evaluator.GetEvaluationStack().Push(MoveTemp(InputRefA))
34 Иначе
34   Если (InputB.IsEmpty())
36     Вызывает Evaluator.GetEvaluationStack().Push(MoveTemp(InputRefB))
38   Иначе
41     Вызывает check(InputA.GetNamedSet() == InputB.GetNamedSet())
43     Объявляет — FPoseValueBundleCoWRef& OutputRef = FindMutableCoWRef(InputRefB, InputRefA);
45     Вызывает Transformers::FAccumulate::Apply(Evaluator.GetTransformerMap(), InputB, InputA, ScaleFactor, OutputRef.GetMutable())
47     Вызывает Evaluator.GetEvaluationStack().Push(MoveTemp(OutputRef))
```

<a id="sym-346378"></a>

## UE::UAF::FUAFBlendOverwriteAnimOp::FUAFBlendOverwriteAnimOp

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOps/UAFBlendOverwriteAnimOp.cpp, строка 10 · function

```
UE::UAF::FUAFBlendOverwriteAnimOp::FUAFBlendOverwriteAnimOp()
```

AST · строки 10–14

```
11 Инициализирует — : FUAFAnimOp(1)
13 Вызывает InitializeAs<FUAFBlendOverwriteAnimOp>()
```

<a id="sym-346379"></a>

## UE::UAF::FUAFBlendOverwriteAnimOp::EvaluateValues

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOps/UAFBlendOverwriteAnimOp.cpp, строка 16 · function

```
void UE::UAF::FUAFBlendOverwriteAnimOp::EvaluateValues(FUAFAnimOpValueEvaluator & Evaluator)
```

AST · строки 16–27

```
18 Объявляет — FPoseValueBundleCoWRef* InputRef = Evaluator.GetEvaluationStack().PeekMutable();
19 Объявляет — FPoseValueBundle& Input = InputRef->GetMutable();
22 Если (!Input.IsEmpty())
25   Вызывает Transformers::FOverwrite::Apply(Evaluator.GetTransformerMap(), Input, ScaleFactor, Input)
```

<a id="sym-346380"></a>

## UE::UAF::FUAFBlendTwoAnimOp::FUAFBlendTwoAnimOp

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOps/UAFBlendTwoAnimOp.cpp, строка 13 · function

```
UE::UAF::FUAFBlendTwoAnimOp::FUAFBlendTwoAnimOp()
```

AST · строки 13–17

```
14 Инициализирует — : FUAFAnimOp(2)
16 Вызывает InitializeAs<FUAFBlendTwoAnimOp>()
```

<a id="sym-346381"></a>

## UE::UAF::FUAFBlendTwoAnimOp::SetInterpolationAlpha

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOps/UAFBlendTwoAnimOp.cpp, строка 19 · function

```
void UE::UAF::FUAFBlendTwoAnimOp::SetInterpolationAlpha(float InInterpolationAlpha)
```

Выполняет присваивание DesiredInterpolationAlpha из InInterpolationAlpha. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 19–22

```
21 Записывает в DesiredInterpolationAlpha значение InInterpolationAlpha
```

<a id="sym-346382"></a>

## UE::UAF::FUAFBlendTwoAnimOp::SetInterpolationCurve

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOps/UAFBlendTwoAnimOp.cpp, строка 24 · function

```
void UE::UAF::FUAFBlendTwoAnimOp::SetInterpolationCurve(const FName & InAlphaSourceCurveName,const int8 InAlphaCurveInputIndex,TFunction<float (float)> InInputScaleBiasClampFn)
```

AST · строки 24–29

```
26 Записывает в AlphaSourceCurveName значение InAlphaSourceCurveName
27 Записывает в AlphaCurveInputIndex значение InAlphaCurveInputIndex
28 Записывает в InputScaleBiasClampFn значение MoveTemp(InInputScaleBiasClampFn)
```

<a id="sym-346383"></a>

## UE::UAF::FUAFBlendTwoAnimOp::SetBlendOption

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOps/UAFBlendTwoAnimOp.cpp, строка 31 · function

```
void UE::UAF::FUAFBlendTwoAnimOp::SetBlendOption(EAlphaBlendOption InBlendOption)
```

Выполняет присваивание BlendOption из InBlendOption. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–34

```
33 Записывает в BlendOption значение InBlendOption
```

<a id="sym-346384"></a>

## UE::UAF::FUAFBlendTwoAnimOp::EvaluateValues

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOps/UAFBlendTwoAnimOp.cpp, строка 36 · function

```
void UE::UAF::FUAFBlendTwoAnimOp::EvaluateValues(FUAFAnimOpValueEvaluator & Evaluator)
```

AST · строки 36–99

```
38 Объявляет — const FUAFAnimOpValueEvaluationContext& AnimOpEvaluationContext = Evaluator.GetActiveEvaluationContext();
41 Объявляет — FPoseValueBundleCoWRef InputRefB = Evaluator.GetEvaluationStack().Pop();
42 Объявляет — FPoseValueBundleCoWRef InputRefA = Evaluator.GetEvaluationStack().Pop();
44 Объявляет — const FPoseValueBundle& InputA = InputRefA.Get();
45 Объявляет — const FPoseValueBundle& InputB = InputRefB.Get();
47 Объявляет — const float WeightOfPoseB = GetInterpolationAlpha(InputA, InputB);
48 Записывает в ActualInterpolationAlpha значение WeightOfPoseB
50 Если (!FAnimWeight::IsRelevant(WeightOfPoseB))
53   Вызывает Evaluator.GetEvaluationStack().Push(MoveTemp(InputRefA))
55 Иначе
55   Если (FAnimWeight::IsFullWeight(WeightOfPoseB))
58     Вызывает Evaluator.GetEvaluationStack().Push(MoveTemp(InputRefB))
60   Иначе
64     Если (InputA.IsEmpty())
66       Если (InputB.IsEmpty())
69         Вызывает Evaluator.GetEvaluationStack().Push(MoveTemp(InputRefB))
70         Завершает вызов без значения
72       Иначе
75         Вызывает check(InputRefA.IsMutable())
76         Вызывает InputRefA.GetMutable().InitWithValueSpace(InputB.GetValueSpace())
79     Иначе
81       Если (InputB.IsEmpty())
84         Вызывает check(InputRefB.IsMutable())
85         Вызывает InputRefB.GetMutable().InitWithValueSpace(InputA.GetValueSpace())
90     Вызывает check(InputA.GetNamedSet() == InputB.GetNamedSet())
92     Объявляет — FPoseValueBundleCoWRef& OutputRef = FindMutableCoWRef(InputRefB, InputRefA);
94     Вызывает Transformers::FInterpolate::Apply(Evaluator.GetTransformerMap(), InputA, InputB, WeightOfPoseB, OutputRef.GetMutable())
95     Вызывает Transformers::FSanitize::Apply(Evaluator.GetTransformerMap(), OutputRef.GetMutable())
97     Вызывает Evaluator.GetEvaluationStack().Push(MoveTemp(OutputRef))
```

<a id="sym-346385"></a>

## UE::UAF::FUAFBlendTwoAnimOp::GetInterpolationAlpha

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOps/UAFBlendTwoAnimOp.cpp, строка 101 · function

```
float UE::UAF::FUAFBlendTwoAnimOp::GetInterpolationAlpha(const FPoseValueBundle & InputA,const FPoseValueBundle & InputB) const
```

AST · строки 101–136

```
103 Объявляет — float Alpha = DesiredInterpolationAlpha;
105 Если (AlphaSourceCurveName != NAME_None && AlphaCurveInputIndex != INDEX_NONE)
107   Объявляет — const FPoseValueBundle& AlphaCurveCollection = AlphaCurveInputIndex == 0 ? InputA : InputB;
108   Если (const TBoundValueMap<FFloatAnimationAttribute>* FloatMap = AlphaCurveCollection.FindFloatCurves())
110     Объявляет — const FAttributeTypedSetPtr& TypedSet = FloatMap->GetTypedSet();
111     Если (FAttributeSetIndex CurveIndex = TypedSet->FindIndex(AlphaSourceCurveName))
113       Записывает в Alpha значение (*FloatMap)[CurveIndex].Value
115     Иначе
118       Записывает в Alpha значение 0.0f
121   Иначе
124     Записывает в Alpha значение 0.0f
127   Если (InputScaleBiasClampFn.IsSet())
129     Записывает в Alpha значение InputScaleBiasClampFn(Alpha)
133 Записывает в Alpha значение FAlphaBlend::AlphaToBlendOption(Alpha, BlendOption)
135 Возвращает FMath::Clamp(Alpha, 0.0f, 1.0f)
```

<a id="sym-346386"></a>

## UE::UAF::FUAFBlendTwoPerValueAnimOp::FUAFBlendTwoPerValueAnimOp

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOps/UAFBlendTwoPerValueAnimOp.cpp, строка 14 · function

```
UE::UAF::FUAFBlendTwoPerValueAnimOp::FUAFBlendTwoPerValueAnimOp()
```

AST · строки 14–19

```
15 Инициализирует — : FUAFAnimOp(2) , BlendProfile(nullptr)
18 Вызывает InitializeAs<FUAFBlendTwoPerValueAnimOp>()
```

<a id="sym-346387"></a>

## UE::UAF::FUAFBlendTwoPerValueAnimOp::FUAFBlendTwoPerValueAnimOp

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOps/UAFBlendTwoPerValueAnimOp.cpp, строка 21 · function

```
UE::UAF::FUAFBlendTwoPerValueAnimOp::FUAFBlendTwoPerValueAnimOp(TNonNullPtr<UUAFBlendProfile> InBlendProfile,EAlphaBlendOption InBlendOption)
```

AST · строки 21–27

```
22 Инициализирует — : FUAFAnimOp(2) , BlendProfile(InBlendProfile) , BlendOption(InBlendOption)
26 Вызывает InitializeAs<FUAFBlendTwoPerValueAnimOp>()
```

<a id="sym-346388"></a>

## UE::UAF::FUAFBlendTwoPerValueAnimOp::SetLinearWeightB

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOps/UAFBlendTwoPerValueAnimOp.cpp, строка 29 · function

```
void UE::UAF::FUAFBlendTwoPerValueAnimOp::SetLinearWeightB(float InInterpolationAlpha)
```

AST · строки 29–32

```
31 Записывает в LinearGlobalWeightB значение FMath::Clamp(InInterpolationAlpha, 0.0f, 1.0f)
```

<a id="sym-346389"></a>

## UE::UAF::FUAFBlendTwoPerValueAnimOp::EvaluateValues

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOps/UAFBlendTwoPerValueAnimOp.cpp, строка 34 · function

```
void UE::UAF::FUAFBlendTwoPerValueAnimOp::EvaluateValues(FUAFAnimOpValueEvaluator & Evaluator)
```

AST · строки 34–163

```
36 Объявляет — const FUAFAnimOpValueEvaluationContext& AnimOpEvaluationContext = Evaluator.GetActiveEvaluationContext();
39 Объявляет — FPoseValueBundleCoWRef InputRefB = Evaluator.GetEvaluationStack().Pop();
40 Объявляет — FPoseValueBundleCoWRef InputRefA = Evaluator.GetEvaluationStack().Pop();
42 Объявляет — const FPoseValueBundle& InputA = InputRefA.Get();
43 Объявляет — const FPoseValueBundle& InputB = InputRefB.Get();
45 Объявляет — const float GlobalWeightB = FAlphaBlend::AlphaToBlendOption(LinearGlobalWeightB, BlendOption);
46 Объявляет — const float GlobalWeightA = 1.0 - GlobalWeightB;
48 Если (!FAnimWeight::IsRelevant(GlobalWeightB))
51   Вызывает Evaluator.GetEvaluationStack().Push(MoveTemp(InputRefA))
53 Иначе
53   Если (FAnimWeight::IsFullWeight(GlobalWeightB))
56     Вызывает Evaluator.GetEvaluationStack().Push(MoveTemp(InputRefB))
58   Иначе
62     Если (InputA.IsEmpty())
64       Если (InputB.IsEmpty())
67         Вызывает Evaluator.GetEvaluationStack().Push(MoveTemp(InputRefB))
68         Завершает вызов без значения
70       Иначе
73         Вызывает check(InputRefA.IsMutable())
74         Вызывает InputRefA.GetMutable().InitWithValueSpace(InputB.GetValueSpace())
77     Иначе
79       Если (InputB.IsEmpty())
82         Вызывает check(InputRefB.IsMutable())
83         Вызывает InputRefB.GetMutable().InitWithValueSpace(InputA.GetValueSpace())
88     Вызывает check(InputA.GetNamedSet() == InputB.GetNamedSet())
90     Объявляет — FPoseValueBundleCoWRef& OutputRef = FindMutableCoWRef(InputRefB, InputRefA);
92     Объявляет — FValueBundleStack PerValueWeights(Evaluator.GetActiveNamedSet());
93     Вызывает PerValueWeights.InitWithValueSpace(FValueSpace(EValueSpaceType::Local))
95     Объявляет — FAttributeMappingKey MappingKey = FAttributeMappingKey::MakeFromTo<FBoneTransformAnimationAttribute, FFloatAnimationAttribute>();
96     Объявляет — TBoundValueMap<FFloatAnimationAttribute>* BoneWeightsMap = PerValueWeights.GetBoundValueMaps().Add<FFloatAnimationAttribute>(MappingKey);
100     Объявляет — const UUAFBlendProfile::FSkeletonBoneWeightArray& ProfileBoneWeights = BlendProfile->GetSkeletonBoneWeights();
101     Вызывает BoneWeightsMap->FillWithValue(FFloatAnimationAttribute{ GlobalWeightB })
103     Объявляет — const FAttributeTypedSetPtr& BoneTransforms = InputA.GetNamedSet()->FindTypedSet<FBoneTransformAnimationAttribute>();
104     Объявляет — const FReferenceSkeleton& RefSkeleton = BlendProfile->GetSkeleton()->GetReferenceSkeleton();
106     Если (BlendProfile->GetType() == EUAFBlendProfileType::TimeFactor)
110       Цикл — for (int32 BoneIndex = 0; BoneIndex < ProfileBoneWeights.Num(); ++BoneIndex)
112         Объявляет — const FName BoneName = RefSkeleton.GetBoneName(BoneIndex);
114         Объявляет — FAttributeSetKey Key = BoneTransforms->FindKey(BoneName);
115         Если (Key.IsValid())
117           Объявляет — const float ProfileValue = ProfileBoneWeights[BoneIndex];
118           Вызывает check(ProfileValue >= 0.0f && ProfileValue <= 1.0f)
120           Объявляет — const float BoneLinearWeightB = ProfileValue != 0.0f ? FMath::Clamp(LinearGlobalWeightB / ProfileValue, 0.0f, 1.0f) : 1.0f;
124           Объявляет — const float BoneWeightB = FAlphaBlend::AlphaToBlendOption(BoneLinearWeightB, BlendOption);
126           Объявляет — FAttributeSetIndex Index = BoneTransforms->FindIndex(Key);
127           Вызывает BoneWeightsMap->SetValue(Index, FFloatAnimationAttribute{ BoneWeightB })
131     Иначе
135       Цикл — for (int32 BoneIndex = 0; BoneIndex < ProfileBoneWeights.Num(); ++BoneIndex)
137         Объявляет — const FName BoneName = RefSkeleton.GetBoneName(BoneIndex);
139         Объявляет — FAttributeSetKey Key = BoneTransforms->FindKey(BoneName);
140         Если (Key.IsValid())
142           Объявляет — const float ProfileValue = ProfileBoneWeights[BoneIndex];
143           Вызывает check(ProfileValue >= 1.0f)
145           Объявляет — float BoneWeightA = GlobalWeightA / ProfileValue;
146           Объявляет — float BoneWeightB = GlobalWeightB * ProfileValue;
148           Объявляет — const float SumBoneWeights = BoneWeightA + BoneWeightB;
149           Обновляет BoneWeightB операцией /= с SumBoneWeights
151           Объявляет — FAttributeSetIndex Index = BoneTransforms->FindIndex(Key);
152           Вызывает BoneWeightsMap->SetValue(Index, FFloatAnimationAttribute{ BoneWeightB })
158     Вызывает Transformers::FInterpolate::Apply(Evaluator.GetTransformerMap(), InputA, InputB, PerValueWeights, LinearGlobalWeightB, OutputRef.GetMutable())
159     Вызывает Transformers::FSanitize::Apply(Evaluator.GetTransformerMap(), OutputRef.GetMutable())
161     Вызывает Evaluator.GetEvaluationStack().Push(MoveTemp(OutputRef))
```

<a id="sym-346390"></a>

## UE::UAF::FUAFDecompressAnimSequenceAnimOp::FUAFDecompressAnimSequenceAnimOp

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOps/UAFDecompressAnimSequenceAnimOp.cpp, строка 14 · function

```
UE::UAF::FUAFDecompressAnimSequenceAnimOp::FUAFDecompressAnimSequenceAnimOp()
```

AST · строки 14–18

```
15 Инициализирует — : FUAFAnimOp(0)
17 Вызывает InitializeAs<FUAFDecompressAnimSequenceAnimOp>()
```

<a id="sym-346391"></a>

## UE::UAF::FUAFDecompressAnimSequenceAnimOp::Initialize

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOps/UAFDecompressAnimSequenceAnimOp.cpp, строка 20 · function

```
void UE::UAF::FUAFDecompressAnimSequenceAnimOp::Initialize(TObjectPtr<const UAnimSequence> InAnimSequence,float StartTime,bool bInIsLooping,bool bInInterpolate,bool bInExtractTrajectory)
```

AST · строки 20–29

```
22 Записывает в AnimSequence значение InAnimSequence
23 Записывает в CurrentTime значение StartTime
24 Записывает в PreviousTime значение StartTime
25 Записывает в Duration значение InAnimSequence ? InAnimSequence->GetPlayLength() : 0.0f
26 Записывает в bIsLooping значение bInIsLooping
27 Записывает в bInterpolate значение bInInterpolate
28 Записывает в bExtractTrajectory значение bInExtractTrajectory
```

<a id="sym-346392"></a>

## UE::UAF::FUAFDecompressAnimSequenceAnimOp::AdvanceTime

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOps/UAFDecompressAnimSequenceAnimOp.cpp, строка 31 · function

```
ETypeAdvanceAnim UE::UAF::FUAFDecompressAnimSequenceAnimOp::AdvanceTime(float DeltaTime)
```

AST · строки 31–42

```
33 Если (AnimSequence)
35   Записывает в PreviousTime значение CurrentTime
37   Вызывает DeltaTimeRecord.Set(PreviousTime, DeltaTime)
38   Записывает в TimeAdvanceResult значение FAnimationRuntime::AdvanceTime(bIsLooping, DeltaTime, CurrentTime, Duration)
41 Возвращает TimeAdvanceResult
```

<a id="sym-346393"></a>

## UE::UAF::FUAFDecompressAnimSequenceAnimOp::EvaluateValues

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOps/UAFDecompressAnimSequenceAnimOp.cpp, строка 44 · function

```
void UE::UAF::FUAFDecompressAnimSequenceAnimOp::EvaluateValues(FUAFAnimOpValueEvaluator & Evaluator)
```

AST · строки 44–102

```
46 Объявляет — const FUAFAnimOpValueEvaluationContext& AnimOpEvaluationContext = Evaluator.GetActiveEvaluationContext();
48 Объявляет — FPoseValueBundleStack ValueBundle(AnimOpEvaluationContext.GetNamedSet());
50 Объявляет — const UAnimSequence* AnimSequencePtr = AnimSequence.Get();
51 Если (AnimSequencePtr && AnimSequencePtr->GetSkeleton())
53   Объявляет — const bool bExtractRootMotion = bExtractTrajectory;
54   Объявляет — const FAnimExtractContext ExtractionContext((double)CurrentTime, bExtractRootMotion, DeltaTimeRecord, bIsLooping);
56   Объявляет — const bool bIsAdditive = AnimSequencePtr->IsValidAdditive();
57   Объявляет — const EAdditiveAnimationType AdditiveType = AnimSequencePtr->GetAdditiveAnimType();
58   Объявляет — const bool bUseRawData = FDecompressionTools::ShouldUseRawData(AnimSequencePtr, ExtractionContext);
60   Объявляет — FValueSpace ValueSpace;
61   Если (bIsAdditive && AdditiveType == AAT_RotationOffsetMeshSpace)
63     Записывает в ValueSpace значение FValueSpace(EMixedSpaceFlags::MeshRotation, bIsAdditive)
65   Иначе
67     Записывает в ValueSpace значение FValueSpace(EValueSpaceType::Local, bIsAdditive)
70   Вызывает ValueBundle.InitWithValueSpace(ValueSpace)
73   Объявляет — FEvaluationTaskContext VMContext(AnimOpEvaluationContext.GetSetBinding(), AnimOpEvaluationContext.GetSkeletalMesh(), AnimOpEvaluationContext.GetNamedSet()->GetName());
75   Вызывает FDecompressionTools::GetAnimationPose(AnimSequencePtr, ExtractionContext, VMContext, ValueBundle, bUseRawData)
76   Вызывает FDecompressionTools::GetAnimationCurves(AnimSequencePtr, ExtractionContext, VMContext, ValueBundle, bUseRawData)
77   Вызывает FDecompressionTools::GetAnimationAttributes(AnimSequencePtr, ExtractionContext, VMContext, ValueBundle, bUseRawData)
80   Если (AnimSequence->HasRootMotion())
82     Объявляет — FAttributeNamedSetPtr NamedSet = ValueBundle.GetNamedSet();
83     Если (FAttributeTypedSetPtr AttributeTypedSet = NamedSet->FindTypedSet<FTransformAnimationAttribute>())
86       Если (const FAttributeSetIndex SetIndex = AttributeTypedSet->FindIndex(UE::Anim::IAnimRootMotionProvider::AttributeName))
90         Объявляет — FAttributeMappingKey MappingKey = FAttributeMappingKey::MakeFromTo<FTransformAnimationAttribute>();
91         Объявляет — TBoundValueMap<FTransformAnimationAttribute>* Map = ValueBundle.GetBoundValueMaps().Find<FTransformAnimationAttribute>(MappingKey);
92         Вызывает checkf(Map != nullptr, TEXT("This attribute exists within our named set but isn't present in the output value bundle"))
94         Объявляет — const FTransform RootMotionTransform = AnimSequence->ExtractRootMotion(ExtractionContext);
95         Записывает в (*Map)[SetIndex].Value значение RootMotionTransform
101 Вызывает Evaluator.GetEvaluationStack().Push(FPoseValueBundleCoWRef::MakeFrom(MoveTemp(ValueBundle)))
```

<a id="sym-346394"></a>

## UE::UAF::FUAFDecompressAnimSequenceAnimOp::EvaluateNotifies

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOps/UAFDecompressAnimSequenceAnimOp.cpp, строка 104 · function

```
void UE::UAF::FUAFDecompressAnimSequenceAnimOp::EvaluateNotifies(FUAFAnimOpNotifyEvaluator & Evaluator)
```

AST · строки 104–118

```
106 Объявляет — const UAnimSequence* AnimSequencePtr = AnimSequence.Get();
107 Если (AnimSequencePtr && AnimSequencePtr->GetSkeleton())
109   Объявляет — FAnimTickRecord TickRecord;
110   Записывает в TickRecord.TimeAccumulator значение &CurrentTime
111   Записывает в TickRecord.bLooping значение bIsLooping
113   Объявляет — FAnimNotifyContext NotifyContext(TickRecord);
114   Вызывает AnimSequencePtr->GetAnimNotifies(PreviousTime, DeltaTimeRecord.Delta, NotifyContext)
116   Вызывает Evaluator.GetNotifies().Append(NotifyContext.ActiveNotifies)
```

<a id="sym-346395"></a>

## UE::UAF::FUAFMakeDynamicAdditiveAnimOp::FUAFMakeDynamicAdditiveAnimOp

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOps/UAFMakeDynamicAdditiveAnimOp.cpp, строка 14 · function

```
UE::UAF::FUAFMakeDynamicAdditiveAnimOp::FUAFMakeDynamicAdditiveAnimOp()
```

AST · строки 14–18

```
15 Инициализирует — : FUAFAnimOp(2)
17 Вызывает InitializeAs<FUAFMakeDynamicAdditiveAnimOp>()
```

<a id="sym-346396"></a>

## UE::UAF::FUAFMakeDynamicAdditiveAnimOp::EvaluateValues

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOps/UAFMakeDynamicAdditiveAnimOp.cpp, строка 20 · function

```
void UE::UAF::FUAFMakeDynamicAdditiveAnimOp::EvaluateValues(FUAFAnimOpValueEvaluator & Evaluator)
```

AST · строки 20–77

```
24 Объявляет — FPoseValueBundleCoWRef SourceInput = Evaluator.GetEvaluationStack().Pop();
25 Объявляет — FPoseValueBundleCoWRef BaseInput = Evaluator.GetEvaluationStack().Pop();
27 Объявляет — const FValueSpace AdditiveSpace = bMeshSpaceAdditive ? FValueSpace(EMixedSpaceFlags::MeshRotation, true) : FValueSpace(EValueSpaceType::Local, true);
31 Объявляет — bool bInvalidSetup = false;
32 Если (BaseInput.Get().IsEmpty())
34   Записывает в bInvalidSetup значение true
35   Вызывает UE_LOGF(LogAnimation, Error, "FUAFMakeDynamicAdditiveAnimOp - Base input is empty.")
37 Иначе
37   Если (BaseInput.Get().IsAdditive())
39     Записывает в bInvalidSetup значение true
40     Вызывает UE_LOGF(LogAnimation, Error, "FUAFMakeDynamicAdditiveAnimOp - Base input is additive. Expected non-additive base.")
43 Если (SourceInput.Get().IsEmpty())
45   Записывает в bInvalidSetup значение true
46   Вызывает UE_LOGF(LogAnimation, Error, "FUAFMakeDynamicAdditiveAnimOp - Source input is empty.")
48 Иначе
48   Если (SourceInput.Get().IsAdditive())
50     Записывает в bInvalidSetup значение true
51     Вызывает UE_LOGF(LogAnimation, Error, "FUAFMakeDynamicAdditiveAnimOp - Source input is additive. Expected non-additive Source.")
54 Если (bInvalidSetup)
56   Объявляет — FPoseValueBundleStack Output(Evaluator.GetActiveNamedSet());
57   Вызывает Output.InitWithValueSpace(AdditiveSpace)
58   Вызывает Evaluator.GetEvaluationStack().Push(FPoseValueBundleCoWRef::MakeFrom(MoveTemp(Output)))
59   Завершает вызов без значения
62 Если (bMeshSpaceAdditive)
65   Вызывает BaseInput.ForceMutable()
66   Вызывает SourceInput.ForceMutable()
67   Вызывает Transformers::FBoneSpace::LocalToMeshRotation(BaseInput.GetMutable(), BaseInput.GetMutable())
68   Вызывает Transformers::FBoneSpace::LocalToMeshRotation(SourceInput.GetMutable(), SourceInput.GetMutable())
71 Объявляет — FPoseValueBundleStack Output(Evaluator.GetActiveNamedSet());
72 Вызывает Output.InitWithValueSpace(AdditiveSpace)
74 Вызывает Transformers::FMakeAdditiveSpace::Apply(Evaluator.GetTransformerMap(), BaseInput.Get(), SourceInput.Get(), Output)
76 Вызывает Evaluator.GetEvaluationStack().Push(FPoseValueBundleCoWRef::MakeFrom(MoveTemp(Output)))
```

<a id="sym-346397"></a>

## UE::UAF::FUAFMakeDynamicAdditiveAnimOp::SetMeshSpaceAdditive

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOps/UAFMakeDynamicAdditiveAnimOp.cpp, строка 79 · function

```
void UE::UAF::FUAFMakeDynamicAdditiveAnimOp::SetMeshSpaceAdditive(const bool bInMeshSpaceAdditive)
```

Выполняет присваивание bMeshSpaceAdditive из bInMeshSpaceAdditive. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–82

```
81 Записывает в bMeshSpaceAdditive значение bInMeshSpaceAdditive
```

<a id="sym-346398"></a>

## UE::UAF::FUAFNullAnimOp::FUAFNullAnimOp

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOps/UAFNullAnimOp.cpp, строка 15 · function

```
UE::UAF::FUAFNullAnimOp::FUAFNullAnimOp()
```

AST · строки 15–19

```
16 Инициализирует — : FUAFAnimOp(0)
18 Вызывает InitializeAs<FUAFNullAnimOp>()
```

<a id="sym-346399"></a>

## UE::UAF::FUAFNullAnimOp::Get

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOps/UAFNullAnimOp.cpp, строка 21 · function

```
FUAFNullAnimOp * UE::UAF::FUAFNullAnimOp::Get()
```

Применяет унарный оператор & к Private::GNullAnimOp и возвращает результат.

AST · строки 21–24

```
23 Возвращает &Private::GNullAnimOp
```

<a id="sym-346400"></a>

## UE::UAF::FUAFNullAnimOp::EvaluateValues

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOps/UAFNullAnimOp.cpp, строка 26 · function

```
void UE::UAF::FUAFNullAnimOp::EvaluateValues(FUAFAnimOpValueEvaluator & Evaluator)
```

AST · строки 26–32

```
28 Объявляет — const FUAFAnimOpValueEvaluationContext& AnimOpEvaluationContext = Evaluator.GetActiveEvaluationContext();
30 Объявляет — FPoseValueBundleStack EmptyBundle(AnimOpEvaluationContext.GetNamedSet());
31 Вызывает Evaluator.GetEvaluationStack().Push(FPoseValueBundleCoWRef::MakeFrom(MoveTemp(EmptyBundle)))
```

<a id="sym-346401"></a>

## UE::UAF::OffsetRootBone::ShouldExtractRootMotion

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOps/UAFOffsetRootBoneAnimOp.cpp, строка 24 · function

```
bool UE::UAF::OffsetRootBone::ShouldExtractRootMotion(const EUAFOffsetRootBoneNodeMode OffsetMode)
```

AST · строки 24–35

```
26 Выбор ветви — switch (OffsetMode)
28   Ветка EUAFOffsetRootBoneNodeMode::Accumulate
29   Ветка EUAFOffsetRootBoneNodeMode::Interpolate
30     Возвращает true
31   Ветка EUAFOffsetRootBoneNodeMode::Release
32   Ветка default
33     Возвращает false
```

<a id="sym-346402"></a>

## UE::UAF::OffsetRootBone::ShouldCounterComponentDelta

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOps/UAFOffsetRootBoneAnimOp.cpp, строка 37 · function

```
bool UE::UAF::OffsetRootBone::ShouldCounterComponentDelta(const EUAFOffsetRootBoneNodeMode OffsetMode)
```

AST · строки 37–48

```
39 Выбор ветви — switch (OffsetMode)
41   Ветка EUAFOffsetRootBoneNodeMode::Accumulate
42   Ветка EUAFOffsetRootBoneNodeMode::Interpolate
43     Возвращает false
44   Ветка EUAFOffsetRootBoneNodeMode::Release
45   Ветка default
46     Возвращает true
```

<a id="sym-346403"></a>

## UE::UAF::FUAFOffsetRootBoneAnimOp::FUAFOffsetRootBoneAnimOp

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOps/UAFOffsetRootBoneAnimOp.cpp, строка 55 · function

```
UE::UAF::FUAFOffsetRootBoneAnimOp::FUAFOffsetRootBoneAnimOp()
```

AST · строки 55–58

```
55 Инициализирует — : FUAFAnimOp(1)
57 Вызывает InitializeAs<FUAFOffsetRootBoneAnimOp>()
```

<a id="sym-346404"></a>

## UE::UAF::FUAFOffsetRootBoneAnimOp::EvaluateValues

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOps/UAFOffsetRootBoneAnimOp.cpp, строка 60 · function

```
void UE::UAF::FUAFOffsetRootBoneAnimOp::EvaluateValues(FUAFAnimOpValueEvaluator & Evaluator)
```

AST · строки 60–353

```
62 Вызывает QUICK_SCOPE_CYCLE_COUNTER(FUAFOffsetRootBoneAnimOp_EvaluateValues)
64 Если (DeltaTime == 0.f)
66   Завершает вызов без значения
69 Если (Alpha == 0.f)
71   Записывает в bIsFirstUpdate значение true
72   Завершает вызов без значения
75 Если (!gAnimNodeOffsetRootBoneEnabled)
77   Записывает в bIsFirstUpdate значение true
78   Завершает вызов без значения
82 Объявляет — const FUAFAnimOpValueEvaluationContext& AnimOpEvaluationContext = Evaluator.GetActiveEvaluationContext();
83 Объявляет — FPoseValueBundleCoWRef* ValueBundle = Evaluator.GetEvaluationStack().PeekMutable();
84 Вызывает check(ValueBundle)
86 Если (ValueBundle->Get().IsEmpty())
88   Завершает вызов без значения
91 Объявляет — FAttributeNamedSetPtr NamedSet = ValueBundle->Get().GetNamedSet();
92 Если (!NamedSet.IsValid())
94   Завершает вызов без значения
98 Объявляет — FAttributeTypedSetPtr BoneTypedSet = NamedSet->FindTypedSet<FBoneTransformAnimationAttribute>();
99 Если (!BoneTypedSet.IsValid())
101   Завершает вызов без значения
104 Объявляет — const FAttributeBindingIndex RootBoneBindingIndex(FSkeletonPoseBoneIndex(0));
105 Объявляет — const FAttributeSetIndex RootBoneSetIndex = BoneTypedSet->GetIndex(RootBoneBindingIndex);
106 Если (!RootBoneSetIndex.IsValid())
108   Завершает вызов без значения
111 Объявляет — TBoundValueMap<FBoneTransformAnimationAttribute>* BoneMap = ValueBundle->GetMutable().FindBoneTransforms();
112 Если (!BoneMap)
114   Завершает вызов без значения
117 Объявляет — const FTransform InputBoneTransform = (*BoneMap)[RootBoneSetIndex].Value;
120 Объявляет — FTransform RootMotionTransformDelta = FTransform::Identity;
121 Объявляет — bool bHasRootMotion = false;
122 Если (FAttributeTypedSetPtr RootMotionTypedSet = NamedSet->FindTypedSet<FTransformAnimationAttribute>())
124   Объявляет — const FAttributeSetIndex RootMotionSetIndex = RootMotionTypedSet->FindIndex(UE::Anim::IAnimRootMotionProvider::AttributeName);
125   Если (RootMotionSetIndex.IsValid())
127     Объявляет — FAttributeMappingKey RootMotionMappingKey = FAttributeMappingKey::MakeFromTo<FTransformAnimationAttribute>();
128     Если (const TBoundValueMap<FTransformAnimationAttribute>* RootMotionMap = ValueBundle->Get().GetBoundValueMaps().Find<FTransformAnimationAttribute>(RootMotionMappingKey))
130       Записывает в RootMotionTransformDelta значение (*RootMotionMap)[RootMotionSetIndex].Value
131       Записывает в bHasRootMotion значение true
136 Если (!bHasRootMotion)
138   Завершает вызов без значения
144 Объявляет — const FTransform ComponentTransform = MeshComponentTransformWorld;
146 Если (bIsFirstUpdate)
148   Записывает в SimulatedTranslation значение ComponentTransform.GetTranslation()
149   Записывает в SimulatedRotation значение ComponentTransform.GetRotation()
153 Объявляет — FTransform LastComponentTransform = bIsFirstUpdate ? ComponentTransform : LastMeshComponentTransformWorld;
154 Записывает в bIsFirstUpdate значение false
158 Если (FVector::Distance(LastComponentTransform.GetLocation(), ComponentTransform.GetLocation()) > TeleportDistanceThreshold)
160   Если (bResetOnTeleport)
162     Записывает в SimulatedTranslation значение ComponentTransform.GetTranslation()
163     Записывает в SimulatedRotation значение ComponentTransform.GetRotation()
165   Иначе
167     Объявляет — const FTransform OffsetTransform = FTransform(SimulatedRotation, SimulatedTranslation).GetRelativeTransformReverse(LastComponentTransform);
168     Объявляет — const FTransform TeleportedTransform = OffsetTransform * ComponentTransform;
169     Записывает в SimulatedTranslation значение TeleportedTransform.GetLocation()
170     Записывает в SimulatedRotation значение TeleportedTransform.GetRotation()
173   Записывает в LastComponentTransform значение ComponentTransform
177 Записывает в LastMeshComponentTransformWorld значение MeshComponentTransformWorld
179 Объявляет — const EUAFOffsetRootBoneNodeMode CurrentTranslationMode = TranslationMode;
180 Объявляет — const EUAFOffsetRootBoneNodeMode CurrentRotationMode = RotationMode;
182 Объявляет — const bool bShouldConsumeTranslationOffset = UE::UAF::OffsetRootBone::ShouldExtractRootMotion(CurrentTranslationMode);
183 Объявляет — const bool bShouldConsumeRotationOffset = UE::UAF::OffsetRootBone::ShouldExtractRootMotion(CurrentRotationMode);
185 Вызывает RootMotionTransformDelta.NormalizeRotation()
187 Объявляет — FTransform ConsumedRootMotionDelta = FTransform::Identity;
189 Если (bShouldConsumeTranslationOffset)
191   Вызывает ConsumedRootMotionDelta.SetTranslation(RootMotionTransformDelta.GetTranslation())
193 Если (bShouldConsumeRotationOffset)
195   Вызывает ConsumedRootMotionDelta.SetRotation(RootMotionTransformDelta.GetRotation())
198 Если (UE::UAF::OffsetRootBone::ShouldCounterComponentDelta(CurrentRotationMode))
201   Объявляет — const FQuat ComponentRotationDelta = LastComponentTransform.GetRotation().Inverse() * ComponentTransform.GetRotation();
202   Записывает в SimulatedRotation значение ComponentRotationDelta * SimulatedRotation
204 Если (UE::UAF::OffsetRootBone::ShouldCounterComponentDelta(CurrentTranslationMode))
207   Объявляет — const FVector ComponentTranslationDelta = ComponentTransform.GetLocation() - LastComponentTransform.GetLocation();
208   Обновляет SimulatedTranslation операцией += с ComponentTranslationDelta
211 Объявляет — FTransform SimulatedTransform(SimulatedRotation, SimulatedTranslation);
213 Записывает в SimulatedTransform значение ConsumedRootMotionDelta * SimulatedTransform
215 Записывает в SimulatedTranslation значение SimulatedTransform.GetLocation()
216 Записывает в SimulatedRotation значение SimulatedTransform.GetRotation()
218 Если (bOnGround)
220   Записывает в SimulatedTranslation значение FVector::PointPlaneProject(SimulatedTranslation, ComponentTransform.GetLocation(), AnimatedGroundNormal)
223 Если (TranslationMode == EUAFOffsetRootBoneNodeMode::Release || TranslationMode == EUAFOffsetRootBoneNodeMode::Interpolate)
226   Объявляет — FVector TranslationOffset = ComponentTransform.GetLocation() - SimulatedTranslation;
229   Объявляет — FVector TranslationOffsetDelta = FVector::ZeroVector;
230   Вызывает FMath::ExponentialSmoothingApprox(TranslationOffsetDelta, TranslationOffset, DeltaTime, TranslationSmoothingTime)
232   Если (bClampToTranslationVelocity)
234     Объявляет — const float RootMotionDelta = RootMotionTransformDelta.GetLocation().Size();
235     Объявляет — const float MaxDelta = TranslationSpeedRatio * RootMotionDelta;
237     Объявляет — const float AdjustmentDelta = TranslationOffsetDelta.Size();
238     Если (AdjustmentDelta > MaxDelta)
240       Записывает в TranslationOffsetDelta значение MaxDelta * TranslationOffsetDelta.GetSafeNormal2D()
244   Записывает в SimulatedTranslation значение SimulatedTranslation + TranslationOffsetDelta
247 Если (RotationMode == EUAFOffsetRootBoneNodeMode::Release || RotationMode == EUAFOffsetRootBoneNodeMode::Interpolate)
250   Объявляет — FQuat RotationOffset = ComponentTransform.GetRotation() * SimulatedRotation.Inverse();
251   Вызывает RotationOffset.EnforceShortestArcWith(FQuat::Identity)
252   Объявляет — FQuat RotationOffsetDelta = FQuat::Identity;
253   Вызывает SpringMath::ExponentialSmoothingApproxQuat(RotationOffsetDelta, RotationOffset, DeltaTime, RotationSmoothingTime)
255   Если (bClampToRotationVelocity)
257     Объявляет — float RotationMotionAngleDelta;
258     Объявляет — FVector RootMotionRotationAxis;
259     Вызывает RootMotionTransformDelta.GetRotation().ToAxisAndAngle(RootMotionRotationAxis, RotationMotionAngleDelta)
261     Объявляет — float MaxRotationAngle = RotationSpeedRatio * RotationMotionAngleDelta;
263     Объявляет — FVector DeltaAxis;
264     Объявляет — float DeltaAngle;
265     Вызывает RotationOffsetDelta.ToAxisAndAngle(DeltaAxis, DeltaAngle)
267     Если (DeltaAngle > MaxRotationAngle)
269       Записывает в RotationOffsetDelta значение FQuat(DeltaAxis, MaxRotationAngle)
273   Записывает в SimulatedRotation значение RotationOffsetDelta * SimulatedRotation
276 Если (MaxTranslationError >= 0.0f)
278   Объявляет — FVector TranslationOffset = ComponentTransform.GetLocation() - SimulatedTranslation;
279   Объявляет — const float TranslationOffsetSizeSquared = TranslationOffset.SizeSquared();
280   Если (TranslationOffsetSizeSquared > (MaxTranslationError * MaxTranslationError))
282     Записывает в TranslationOffset значение TranslationOffset.GetClampedToMaxSize(MaxTranslationError)
283     Записывает в SimulatedTranslation значение ComponentTransform.GetLocation() - TranslationOffset
287 Объявляет — const float MaxAngleRadians = FMath::DegreesToRadians(MaxRotationErrorDegrees);
288 Если (MaxAngleRadians >= 0.0f)
290   Объявляет — FQuat RotationOffset = ComponentTransform.GetRotation().Inverse() * SimulatedRotation;
291   Вызывает RotationOffset.EnforceShortestArcWith(FQuat::Identity)
293   Объявляет — FVector OffsetAxis;
294   Объявляет — float OffsetAngle;
295   Вызывает RotationOffset.ToAxisAndAngle(OffsetAxis, OffsetAngle)
297   Если (FMath::Abs(OffsetAngle) > MaxAngleRadians)
299     Записывает в RotationOffset значение FQuat(OffsetAxis, MaxAngleRadians)
300     Записывает в SimulatedRotation значение RotationOffset * ComponentTransform.GetRotation()
301     Вызывает SimulatedRotation.Normalize()
306 Вызывает SimulatedTransform.SetLocation(SimulatedTranslation)
307 Вызывает SimulatedTransform.SetRotation(SimulatedRotation)
310 Объявляет — FTransform TargetBoneTransform = InputBoneTransform;
312 Вызывает TargetBoneTransform.Accumulate(SimulatedTransform * ComponentTransform.Inverse())
315 Вызывает TargetBoneTransform.SetScale3D(InputBoneTransform.GetScale3D())
317 Вызывает TargetBoneTransform.NormalizeRotation()
318 Вызывает check(SimulatedTranslation.ContainsNaN() == false)
321 Записывает в (*BoneMap)[RootBoneSetIndex].Value значение TargetBoneTransform
323 Ветка препроцессора — #if ENABLE_VISUAL_LOG && ENABLE_ANIM_DEBUG
324   Если (FVisualLogger::IsRecording())
326     Объявляет — static const TCHAR* LogName = TEXT("OffsetRootBone");
327     Объявляет — const float InnerCircleRadius = 40.0f;
328     Объявляет — const uint16 CircleThickness = 2;
329     Объявляет — const FVector CircleOffset(0, 0, 1);
331     Объявляет — const FTransform TargetBoneInitialTransformWorld = InputBoneTransform * ComponentTransform;
332     Объявляет — const FTransform TargetBoneTransformWorld = TargetBoneTransform * ComponentTransform;
334     Если (MaxTranslationError >= 0.0f)
336       Объявляет — const float OuterCircleRadius = MaxTranslationError + InnerCircleRadius;
337       Вызывает UE_VLOG_CIRCLE_THICK(HostObject, TEXT("OffsetRootBone"), Display, ComponentTransform.GetLocation() + CircleOffset, FVector::UpVector, OuterCircleRadius, FColor::Red, CircleThickness, TEXT(""))
340     Вызывает UE_VLOG_CIRCLE_THICK(HostObject, LogName, Display, ComponentTransform.GetLocation() + CircleOffset, FVector::UpVector, InnerCircleRadius, FColor::Blue, CircleThickness, TEXT(""))
341     Вызывает UE_VLOG_ARROW(HostObject, LogName, Display, ComponentTransform.GetLocation() + CircleOffset, ComponentTransform.GetLocation() + InnerCircleRadius * ComponentTransform.GetRotation().GetRightVector() + CircleOffset, FColor::Blue, TEXT(""))
346     Вызывает UE_VLOG_CIRCLE_THICK(HostObject, LogName, Display, TargetBoneTransformWorld.GetLocation() + CircleOffset, FVector::UpVector, InnerCircleRadius, FColor::Green, CircleThickness, TEXT(""))
347     Вызывает UE_VLOG_ARROW(HostObject, LogName, Display, TargetBoneTransformWorld.GetLocation() + CircleOffset, TargetBoneTransformWorld.GetLocation() + InnerCircleRadius * TargetBoneTransformWorld.GetRotation().GetRightVector() + CircleOffset, FColor::Green, TEXT(""))
```

<a id="sym-346405"></a>

## UE::UAF::FUAFSanitizeAnimOp::FUAFSanitizeAnimOp

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOps/UAFSanitizeAnimOp.cpp, строка 10 · function

```
UE::UAF::FUAFSanitizeAnimOp::FUAFSanitizeAnimOp()
```

AST · строки 10–14

```
11 Инициализирует — : FUAFAnimOp(1)
13 Вызывает InitializeAs<FUAFSanitizeAnimOp>()
```

<a id="sym-346406"></a>

## UE::UAF::FUAFSanitizeAnimOp::EvaluateValues

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOps/UAFSanitizeAnimOp.cpp, строка 16 · function

```
void UE::UAF::FUAFSanitizeAnimOp::EvaluateValues(FUAFAnimOpValueEvaluator & Evaluator)
```

AST · строки 16–24

```
18 Объявляет — FPoseValueBundleCoWRef* InputRef = Evaluator.GetEvaluationStack().PeekMutable();
20 Если (!InputRef->Get().IsEmpty())
22   Вызывает Transformers::FSanitize::Apply(Evaluator.GetTransformerMap(), InputRef->GetMutable())
```

<a id="sym-346407"></a>

## UE::UAF::FUAFSteeringAnimOp::FUAFSteeringAnimOp

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOps/UAFSteeringAnimOp.cpp, строка 23 · function

```
UE::UAF::FUAFSteeringAnimOp::FUAFSteeringAnimOp()
```

AST · строки 23–26

```
23 Инициализирует — : FUAFAnimOp(1)
25 Вызывает InitializeAs<FUAFSteeringAnimOp>()
```

<a id="sym-346408"></a>

## UE::UAF::FUAFSteeringAnimOp::EvaluateValues

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/AnimOps/UAFSteeringAnimOp.cpp, строка 28 · function

```
void UE::UAF::FUAFSteeringAnimOp::EvaluateValues(FUAFAnimOpValueEvaluator & Evaluator)
```

AST · строки 28–182

```
30 Если (DeltaTime <= UE_SMALL_NUMBER)
32   Завершает вызов без значения
35 Если (Alpha <= UE_SMALL_NUMBER)
37   Завершает вызов без значения
40 Если (gAnimNodeSteeringEnabled == false)
42   Завершает вызов без значения
46 Объявляет — FTransform ThisFrameRootMotionTransform = FTransform::Identity;
50 Объявляет — const FUAFAnimOpValueEvaluationContext& AnimOpEvaluationContext = Evaluator.GetActiveEvaluationContext();
52 Объявляет — FPoseValueBundleCoWRef* ValueBundle = Evaluator.GetEvaluationStack().PeekMutable();
53 Вызывает check(ValueBundle != nullptr)
55 Если (ValueBundle->Get().IsEmpty())
57   Завершает вызов без значения
60 Объявляет — FAttributeNamedSetPtr NamedSet = ValueBundle->Get().GetNamedSet();
61 Если (NamedSet.IsValid() == false)
63   Завершает вызов без значения
66 Объявляет — FAttributeTypedSetPtr AttributeTypedSet = NamedSet->FindTypedSet<FTransformAnimationAttribute>();
67 Если (AttributeTypedSet.IsValid() == false)
69   Завершает вызов без значения
73 Объявляет — const FAttributeSetIndex SetIndex = AttributeTypedSet->FindIndex(UE::Anim::IAnimRootMotionProvider::AttributeName);
74 Если (SetIndex.IsValid() == false)
76   Завершает вызов без значения
79 Объявляет — FAttributeMappingKey MappingKey = FAttributeMappingKey::MakeFromTo<FTransformAnimationAttribute>();
80 Объявляет — TBoundValueMap<FTransformAnimationAttribute>* Map = ValueBundle->GetMutable().GetBoundValueMaps().Find<FTransformAnimationAttribute>(MappingKey);
81 Вызывает checkf(Map != nullptr, TEXT("This attribute exists within our named set but isn't present in the output value bundle"))
83 Записывает в ThisFrameRootMotionTransform значение (*Map)[SetIndex].Value
85 Объявляет — float CurrentSpeed = ThisFrameRootMotionTransform.GetTranslation().Length() / DeltaTime;
86 Если (CurrentSpeed < DisableSteeringBelowSpeed)
88   Завершает вызов без значения
91 Объявляет — FQuat RootBoneRotation = RootBoneTransform.GetRotation();
92 Ветка препроцессора — #if ENABLE_ANIM_DEBUG
93   Вызывает UE_VLOG_ARROW(HostObject, "Steering", Display, RootBoneTransform.GetLocation(), RootBoneTransform.GetLocation() + RootBoneRotation.GetRightVector() * 90, FColor::Green, TEXT(""))
98   Вызывает UE_VLOG_ARROW(HostObject, "Steering", Display, RootBoneTransform.GetLocation(), RootBoneTransform.GetLocation() + TargetOrientation.GetRightVector() * 100, FColor::Blue, TEXT(""))
104 Объявляет — FQuat DeltaToTargetOrientation = RootBoneRotation.Inverse() * TargetOrientation;
106 Если (Timeline != nullptr && RootMotionProvider != nullptr && AnimatedTargetTime > 0.0f)
109   Объявляет — float CurrentTime = Timeline->GetCurrentTime();
111   Объявляет — FTransform PredictedRootMotionTransform = RootMotionProvider->ExtractRootMotion(CurrentTime, AnimatedTargetTime, Timeline->IsLooping());
112   Объявляет — FQuat PredictedRootMotionQuat = PredictedRootMotionTransform.GetRotation();
113   Объявляет — FRotator PredictedRootMotionRot = FRotator(PredictedRootMotionQuat);
114   Объявляет — float PredictedRootMotionYaw = PredictedRootMotionRot.Yaw;
116   Если (fabs(PredictedRootMotionYaw) > RootMotionAngleThresholdDegrees)
118     Ветка препроцессора — #if ENABLE_ANIM_DEBUG
119       Вызывает UE_VLOG_ARROW(HostObject, "Steering", Display, RootBoneTransform.GetLocation(), RootBoneTransform.GetLocation() + (PredictedRootMotionQuat * RootBoneRotation).GetRightVector() * 100, FColor::Orange, TEXT(""))
125     Объявляет — float YawToTargetOrientation = FRotator(DeltaToTargetOrientation).Yaw;
128     Если (PredictedRootMotionYaw - YawToTargetOrientation > 180)
130       Обновляет YawToTargetOrientation операцией += с 360
132     Иначе
132       Если (YawToTargetOrientation - PredictedRootMotionYaw > 180)
134         Обновляет YawToTargetOrientation операцией -= с 360
137     Объявляет — float Ratio = YawToTargetOrientation / PredictedRootMotionYaw;
138     Записывает в Ratio значение FMath::Clamp(Ratio, MinScaleRatio, MaxScaleRatio)
141     Записывает в Ratio значение FMath::Lerp(1.0f, Ratio, Alpha)
143     Объявляет — FRotator ThisFrameRootMotionRotator(ThisFrameRootMotionTransform.GetRotation());
144     Обновляет ThisFrameRootMotionRotator.Yaw операцией *= с Ratio
145     Вызывает ThisFrameRootMotionTransform.SetRotation(FQuat(ThisFrameRootMotionRotator))
148     Обновляет PredictedRootMotionRot.Yaw операцией *= с Ratio
149     Записывает в PredictedRootMotionQuat значение PredictedRootMotionRot.Quaternion()
151     Записывает в DeltaToTargetOrientation значение PredictedRootMotionQuat.Inverse() * RootBoneRotation.Inverse() * TargetOrientation
155 Если (CurrentSpeed > DisableAdditiveBelowSpeed)
158   Объявляет — FQuat LinearCorrection = FQuat::Identity;
159   Вызывает SpringMath::CriticalSpringDamperQuat(LinearCorrection, AngularVelocity, DeltaToTargetOrientation, SpringMath::HalfLifeToSmoothingTime(ProceduralTargetTime), DeltaTime)
161   Ветка препроцессора — #if ENABLE_ANIM_DEBUG
162     Вызывает UE_VLOG_ARROW(HostObject, "Steering", Display, RootBoneTransform.GetLocation(), RootBoneTransform.GetLocation() + (RootBoneTransform.GetRotation() * LinearCorrection).GetRightVector() * 120, FColor::Magenta, TEXT(""))
168   Объявляет — FQuat ThisFrameRotation = ThisFrameRootMotionTransform.GetRotation() * LinearCorrection;
170   Ветка препроцессора — #if ENABLE_ANIM_DEBUG
171     Вызывает UE_VLOG_ARROW(HostObject, "Steering", Display, RootBoneTransform.GetLocation(), RootBoneTransform.GetLocation() + (RootBoneTransform.GetRotation() * ThisFrameRotation).GetRightVector() * 140, FColor::Red, TEXT(""))
177   Вызывает ThisFrameRootMotionTransform.SetRotation(FQuat::Slerp(ThisFrameRootMotionTransform.GetRotation(), ThisFrameRotation, Alpha))
181 Записывает в (*Map)[SetIndex].Value значение ThisFrameRootMotionTransform
```

<a id="sym-346409"></a>

## UE::UAF::FUAFStack::PeekImpl

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAF/UAFStack.cpp, строка 7 · function

```
const FUAFStack::FEntryHeader * UE::UAF::FUAFStack::PeekImpl(uint32 OffsetFromTop) const
```

AST · строки 7–27

```
9 Объявляет — const FEntryHeader* EntryHeader = Top;
11 Объявляет — uint32 Count = 0;
12 Цикл с условием — while (EntryHeader != nullptr && Count < OffsetFromTop)
14   Записывает в EntryHeader значение EntryHeader->PrevTop
15   Операция — Count++
18 Если (Count != OffsetFromTop)
21   Вызывает checkf(false, TEXT("Attempting to peek at an element that exceeds the stack size."))
22   Возвращает nullptr
25 Вызывает check(EntryHeader != nullptr)
26 Возвращает EntryHeader
```

<a id="sym-346410"></a>

## UE::UAF::FUAFAnimNodeFactory::FindAssetInitializer

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAFAnimNodeFactory.cpp, строка 12 · function

```
const FUAFAnimNodeFactory::FInitializerInfo * UE::UAF::FUAFAnimNodeFactory::FindAssetInitializer(const UClass * Class)
```

AST · строки 12–24

```
14 Вызывает check(Class != nullptr)
15 Объявляет — FInitializerInfo* InitializerInfo;
16 Объявляет — const UClass* SearchClass = Class;
17 Тело цикла — do
19   Записывает в InitializerInfo значение AssetInitializers.Find(SearchClass->GetClassPathName())
20   Записывает в SearchClass значение SearchClass->GetSuperClass()
17 Условие продолжения — (InitializerInfo == nullptr && SearchClass != nullptr)
23 Возвращает InitializerInfo
```

<a id="sym-346411"></a>

## UE::UAF::FUAFAnimNodeFactory::RegisterAsset

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAFAnimNodeFactory.cpp, строка 26 · function

```
FTopLevelAssetPath UE::UAF::FUAFAnimNodeFactory::RegisterAsset(UClass * ObjectClass,FAssetInitializer && Initializer)
```

AST · строки 26–35

```
28 Объявляет — const FTopLevelAssetPath ClassPathName = ObjectClass->GetClassPathName();
31 Вызывает checkf(AssetInitializers.Contains(ClassPathName) == false, TEXT("Attempting to register type %s in UAF::FUAFAnimNodeFactory twice"), *ObjectClass->GetFullName())
33 Вызывает AssetInitializers.Add(ClassPathName, FInitializerInfo(Initializer))
34 Возвращает ClassPathName
```

<a id="sym-346412"></a>

## UE::UAF::FUAFAnimNodeFactory::CreateUAFAnimNodeFromObject

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAFAnimNodeFactory.cpp, строка 37 · function

```
FUAFAnimNodePtr UE::UAF::FUAFAnimNodeFactory::CreateUAFAnimNodeFromObject(UObject * Object,FUAFAnimGraphUpdateContext & Context)
```

AST · строки 37–48

```
39 Вызывает check(Object != nullptr)
41 Объявляет — const FInitializerInfo* InitializerInfo = FindAssetInitializer(Object->GetClass());
42 Если (ensureMsgf(InitializerInfo != nullptr, TEXT("Unsupported object type (%s) passed to UAF::FAnimNodeFactory"), *Object->GetClass()->GetFullName()))
44   Возвращает InitializerInfo->Initializer(Object, Context)
47 Возвращает nullptr
```

<a id="sym-346413"></a>

## UE::UAF::FUAFAnimNodeFactory::UnregisterAsset

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAFAnimNodeFactory.cpp, строка 50 · function

```
void UE::UAF::FUAFAnimNodeFactory::UnregisterAsset(const FTopLevelAssetPath & InObjectClassPath)
```

AST · строки 50–56

```
52 Вызывает check(InObjectClassPath.IsValid())
54 Объявляет — int Removed = AssetInitializers.Remove(InObjectClassPath);
55 Вызывает ensure(Removed > 0)
```

<a id="sym-346414"></a>

## UE::UAF::FUAFAnimNodeFactory::IsAssetRegistered

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAFAnimNodeFactory.cpp, строка 58 · function

```
bool UE::UAF::FUAFAnimNodeFactory::IsAssetRegistered(const UClass * AssetClass)
```

AST · строки 58–61

```
60 Возвращает FindAssetInitializer(AssetClass) != nullptr
```

<a id="sym-346415"></a>

## UE::UAF::FUAFGraphFactoryAssetAnimNodeFactory::FindAssetInitializer

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAFGraphFactoryAssetAnimNodeFactory.cpp, строка 12 · function

```
const FUAFGraphFactoryAssetAnimNodeFactory::FInitializerInfo * UE::UAF::FUAFGraphFactoryAssetAnimNodeFactory::FindAssetInitializer(const UStruct * Struct)
```

AST · строки 12–24

```
14 Вызывает check(Struct != nullptr)
15 Объявляет — FInitializerInfo* InitializerInfo;
16 Объявляет — const UStruct* SearchStruct = Struct;
17 Тело цикла — do
19   Записывает в InitializerInfo значение AssetInitializers.Find(SearchStruct->GetStructPathName())
20   Записывает в SearchStruct значение SearchStruct->GetSuperStruct()
17 Условие продолжения — (InitializerInfo == nullptr && SearchStruct != nullptr)
23 Возвращает InitializerInfo
```

<a id="sym-346416"></a>

## UE::UAF::FUAFGraphFactoryAssetAnimNodeFactory::RegisterStruct

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAFGraphFactoryAssetAnimNodeFactory.cpp, строка 26 · function

```
FTopLevelAssetPath UE::UAF::FUAFGraphFactoryAssetAnimNodeFactory::RegisterStruct(TSubScriptStructOf<FUAFGraphFactoryAsset> Struct,FUAFGraphFactoryAssetAnimNodeFactory::FAssetInitializer && Initializer)
```

AST · строки 26–35

```
28 Объявляет — const FTopLevelAssetPath StructPathName = Struct->GetStructPathName();
31 Вызывает checkf(AssetInitializers.Contains(StructPathName) == false, TEXT("Attempting to register type %s in UAF::FUAFGraphFactoryAssetAnimNodeFactory twice"), *Struct->GetFullName())
33 Вызывает AssetInitializers.Add(StructPathName, FInitializerInfo(Initializer))
34 Возвращает StructPathName
```

<a id="sym-346417"></a>

## UE::UAF::FUAFGraphFactoryAssetAnimNodeFactory::CreateUAFAnimNodeFromObject

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAFGraphFactoryAssetAnimNodeFactory.cpp, строка 37 · function

```
FUAFAnimNodePtr UE::UAF::FUAFGraphFactoryAssetAnimNodeFactory::CreateUAFAnimNodeFromObject(TConstStructView<FUAFGraphFactoryAsset> Value,FUAFAnimGraphUpdateContext & Context)
```

AST · строки 37–48

```
39 Вызывает check(Value.IsValid())
41 Объявляет — const FInitializerInfo* InitializerInfo = FindAssetInitializer(Value.GetScriptStruct());
42 Если (ensureMsgf(InitializerInfo != nullptr, TEXT("Unsupported struct type (%s) passed to UAF::FAnimNodeFactory"), *Value.GetScriptStruct()->GetFullName()))
44   Возвращает InitializerInfo->Initializer(Value, Context)
47 Возвращает nullptr
```

<a id="sym-346418"></a>

## UE::UAF::FUAFGraphFactoryAssetAnimNodeFactory::UnregisterStruct

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAFGraphFactoryAssetAnimNodeFactory.cpp, строка 50 · function

```
void UE::UAF::FUAFGraphFactoryAssetAnimNodeFactory::UnregisterStruct(const FTopLevelAssetPath & InObjectClassPath)
```

AST · строки 50–56

```
52 Вызывает check(InObjectClassPath.IsValid())
54 Объявляет — int Removed = AssetInitializers.Remove(InObjectClassPath);
55 Вызывает ensure(Removed > 0)
```

<a id="sym-346419"></a>

## UE::UAF::FUAFGraphFactoryAssetAnimNodeFactory::IsStructRegistered

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Private/UAFGraphFactoryAssetAnimNodeFactory.cpp, строка 58 · function

```
bool UE::UAF::FUAFGraphFactoryAssetAnimNodeFactory::IsStructRegistered(TSubScriptStructOf<FUAFGraphFactoryAsset> InStructType)
```

AST · строки 58–61

```
60 Возвращает FindAssetInitializer(InStructType) != nullptr
```

<a id="sym-346420"></a>

## UE::UAF::IUAFTransitionContainerNode::~IUAFTransitionContainerNode

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/IUAFTransitionContainerNode.h, строка 22 · prototype

```
UE::UAF::IUAFTransitionContainerNode::~IUAFTransitionContainerNode()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-346421"></a>

## UE::UAF::IUAFTransitionContainerNode::NotifyTransitionComplete

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/IUAFTransitionContainerNode.h, строка 25 · prototype

```
void UE::UAF::IUAFTransitionContainerNode::NotifyTransitionComplete(const IUAFTransitionNode & TransitionNode)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-346422"></a>

## UE::UAF::IUAFTransitionNode::~IUAFTransitionNode

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/IUAFTransitionNode.h, строка 22 · prototype

```
UE::UAF::IUAFTransitionNode::~IUAFTransitionNode()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-346423"></a>

## UE::UAF::IUAFTransitionNode::GetSource

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/IUAFTransitionNode.h, строка 25 · prototype

```
const FUAFAnimNodePtr & UE::UAF::IUAFTransitionNode::GetSource() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-346424"></a>

## UE::UAF::IUAFTransitionNode::GetTarget

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/IUAFTransitionNode.h, строка 28 · prototype

```
const FUAFAnimNodePtr & UE::UAF::IUAFTransitionNode::GetTarget() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-346425"></a>

## UE::UAF::IUAFTransitionNode::ReleaseSource

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/IUAFTransitionNode.h, строка 32 · prototype

```
FUAFAnimNodePtr UE::UAF::IUAFTransitionNode::ReleaseSource()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-346426"></a>

## UE::UAF::IUAFTransitionNode::ReleaseTarget

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/IUAFTransitionNode.h, строка 36 · prototype

```
FUAFAnimNodePtr UE::UAF::IUAFTransitionNode::ReleaseTarget()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-346427"></a>

## UE::UAF::IUAFTransitionNode::IsComplete

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/IUAFTransitionNode.h, строка 39 · prototype

```
bool UE::UAF::IUAFTransitionNode::IsComplete() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-346428"></a>

## UE::UAF::IUAFTransitionNode::Prune

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/IUAFTransitionNode.h, строка 44 · function

```
FUAFAnimNodePtr UE::UAF::IUAFTransitionNode::Prune()
```

AST · строки 44–65

```
46 Вызывает ensure(IsComplete())
48 Объявляет — FUAFAnimNodePtr Target = ReleaseTarget();
50 Цикл с условием — while(Target)
53   Если (IUAFTransitionNode* TransitionInstance = Target->GetInterface<IUAFTransitionNode>())
55     Если (TransitionInstance->IsComplete())
57       Записывает в Target значение TransitionInstance->ReleaseTarget()
58       Переходит к следующей итерации — continue;
61   Выходит из ближайшего цикла или switch — break;
64 Возвращает Target
```

<a id="sym-346429"></a>

## UE::UAF::FUAFAnimNode::UE_NONCOPYABLE

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 32 · prototype

```
UE::UAF::FUAFAnimNode::UE_NONCOPYABLE(FUAFAnimNode)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-346430"></a>

## UE::UAF::FUAFAnimNode::FUAFAnimNode

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 35 · prototype

```
UE::UAF::FUAFAnimNode::FUAFAnimNode()
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-346431"></a>

## UE::UAF::FUAFAnimNode::Reset

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 40 · prototype

```
UE_API void UE::UAF::FUAFAnimNode::Reset()
```

[Разбор связанной реализации](symbols-0347.md#sym-346200)

Комментарий исходника

```
Resets this node to its initial state
This must be called when a node is re-used
Cannot be called if the node is attached to a parent
```

<a id="sym-346432"></a>

## UE::UAF::FUAFAnimNode::GetChildAt

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 43 · prototype

```
const FUAFAnimNodePtr & UE::UAF::FUAFAnimNode::GetChildAt(int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346481)

Комментарий исходника

```
Returns the child at the specified index
```

<a id="sym-346433"></a>

## UE::UAF::FUAFAnimNode::GetFirstChild

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 46 · prototype

```
const FUAFAnimNodePtr & UE::UAF::FUAFAnimNode::GetFirstChild() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346482)

Комментарий исходника

```
Returns the first child
```

<a id="sym-346434"></a>

## UE::UAF::FUAFAnimNode::GetParent

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 49 · prototype

```
FUAFAnimNode * UE::UAF::FUAFAnimNode::GetParent() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346483)

Комментарий исходника

```
Returns the node's parent
```

<a id="sym-346435"></a>

## UE::UAF::FUAFAnimNode::GetNumChildren

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 52 · prototype

```
int32 UE::UAF::FUAFAnimNode::GetNumChildren() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346484)

Комментарий исходника

```
Returns the number of children held by this node
```

<a id="sym-346436"></a>

## UE::UAF::FUAFAnimNode::HasChildren

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 55 · prototype

```
bool UE::UAF::FUAFAnimNode::HasChildren() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346485)

Комментарий исходника

```
Returns whether or not this node holds children
```

<a id="sym-346437"></a>

## UE::UAF::FUAFAnimNode::GetChildren

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 58 · prototype

```
const TArray<FUAFAnimNodePtr,TInlineAllocator<2>> & UE::UAF::FUAFAnimNode::GetChildren() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346486)

Комментарий исходника

```
Returns the list of children held by this node
```

<a id="sym-346438"></a>

## UE::UAF::FUAFAnimNode::GetTotalWeight

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 61 · prototype

```
float UE::UAF::FUAFAnimNode::GetTotalWeight() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346487)

Комментарий исходника

```
Returns the current total weight factoring in all inherited blend weights
```

<a id="sym-346439"></a>

## UE::UAF::FUAFAnimNode::SetTotalWeight

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 64 · prototype

```
void UE::UAF::FUAFAnimNode::SetTotalWeight(float Weight)
```

[Разбор связанной реализации](symbols-0347.md#sym-346488)

Комментарий исходника

```
Sets the total weight
```

<a id="sym-346440"></a>

## UE::UAF::FUAFAnimNode::IsBlendingOut

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 67 · prototype

```
bool UE::UAF::FUAFAnimNode::IsBlendingOut() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346489)

Комментарий исходника

```
Returns whether or not we are blending out
```

<a id="sym-346441"></a>

## UE::UAF::FUAFAnimNode::SetIsBlendingOut

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 70 · prototype

```
void UE::UAF::FUAFAnimNode::SetIsBlendingOut(bool bIsBlendingOut)
```

[Разбор связанной реализации](symbols-0347.md#sym-346490)

Комментарий исходника

```
Sets whether or not we are blending out
```

<a id="sym-346442"></a>

## UE::UAF::FUAFAnimNode::IsNewlyRelevant

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 75 · prototype

```
bool UE::UAF::FUAFAnimNode::IsNewlyRelevant() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346491)

Комментарий исходника

```
Returns whether or not we are newly relevant
A node is newly relevant the first time it updates
If you wish to re-use a node after it has fully blended out, you must first reset it
```

<a id="sym-346443"></a>

## UE::UAF::FUAFAnimNode::HintNewlyRelevant

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 80 · prototype

```
void UE::UAF::FUAFAnimNode::HintNewlyRelevant(bool bIsNewlyRelevant)
```

[Разбор связанной реализации](symbols-0347.md#sym-346492)

Комментарий исходника

```
Hints that this node is newly relevant
This should be used when nodes are manually cached and re-used to hint when they become relevant again
Note that if the node is already relevant, it cannot be made irrelevant until it updates
```

<a id="sym-346444"></a>

## UE::UAF::FUAFAnimNode::GetPreAnimOp

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 83 · prototype

```
FUAFAnimOp * UE::UAF::FUAFAnimNode::GetPreAnimOp()
```

[Разбор связанной реализации](symbols-0347.md#sym-346493)

Комментарий исходника

```
Returns the AnimOp to perform before our children evaluate theirs
```

<a id="sym-346445"></a>

## UE::UAF::FUAFAnimNode::GetPreAnimOp

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 84 · prototype

```
const FUAFAnimOp * UE::UAF::FUAFAnimNode::GetPreAnimOp() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346494)

Комментарий исходника

```
Returns the AnimOp to perform before our children evaluate theirs
```

<a id="sym-346446"></a>

## UE::UAF::FUAFAnimNode::GetPostAnimOp

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 87 · prototype

```
FUAFAnimOp * UE::UAF::FUAFAnimNode::GetPostAnimOp()
```

[Разбор связанной реализации](symbols-0347.md#sym-346496)

Комментарий исходника

```
Returns the AnimOp to perform after our children evaluate theirs
```

<a id="sym-346447"></a>

## UE::UAF::FUAFAnimNode::GetPostAnimOp

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 88 · prototype

```
const FUAFAnimOp * UE::UAF::FUAFAnimNode::GetPostAnimOp() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346497)

Комментарий исходника

```
Returns the AnimOp to perform after our children evaluate theirs
```

<a id="sym-346448"></a>

## UE::UAF::FUAFAnimNode::GetInterface

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 91 · prototype

```
InterfaceType * UE::UAF::FUAFAnimNode::GetInterface()
```

[Разбор связанной реализации](symbols-0347.md#sym-346499)

Комментарий исходника

```
Returns a pointer to the specified interface or nullptr if the interface is not supported by the current node data
```

<a id="sym-346449"></a>

## UE::UAF::FUAFAnimNode::GetInterface

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 92 · prototype

```
const InterfaceType * UE::UAF::FUAFAnimNode::GetInterface() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346500)

Комментарий исходника

```
Returns a pointer to the specified interface or nullptr if the interface is not supported by the current node data
```

<a id="sym-346450"></a>

## UE::UAF::FUAFAnimNode::GetInterface

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 93 · prototype

```
void * UE::UAF::FUAFAnimNode::GetInterface(FUAFAnimNodeInterfaceId Id)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-346451"></a>

## UE::UAF::FUAFAnimNode::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 97 · prototype

```
void UE::UAF::FUAFAnimNode::AddReferencedObjects(FUAFAnimNode * This,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0347.md#sym-346478)

Комментарий исходника

```
Called when garbage collection requests hard/strong object references
@see UObject::AddReferencedObjects
```

<a id="sym-346452"></a>

## UE::UAF::FUAFAnimNode::GetDebugName

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 100 · prototype

```
UE_API FString UE::UAF::FUAFAnimNode::GetDebugName() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346209)

<a id="sym-346453"></a>

## UE::UAF::FUAFAnimNode::GetDebugStruct

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 101 · prototype

```
UE_API UStruct * UE::UAF::FUAFAnimNode::GetDebugStruct() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346210)

<a id="sym-346454"></a>

## UE::UAF::FUAFAnimNode::GetDebugInstanceId

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 103 · function

```
uint64 UE::UAF::FUAFAnimNode::GetDebugInstanceId() const
```

AST · строки 103–106

```
105 Возвращает DebugInstanceId
```

<a id="sym-346455"></a>

## UE::UAF::FUAFAnimNode::SetDebugInstanceId

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 108 · function

```
void UE::UAF::FUAFAnimNode::SetDebugInstanceId(uint64 Id)
```

Выполняет присваивание DebugInstanceId из Id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 108–111

```
110 Записывает в DebugInstanceId значение Id
```

<a id="sym-346456"></a>

## UE::UAF::FUAFAnimNode::HasPreUpdated

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 116 · prototype

```
bool UE::UAF::FUAFAnimNode::HasPreUpdated() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346479)

Комментарий исходника

```
Tests the debug update counters to determine if Pre/PostUpdate has been called or not yet
```

<a id="sym-346457"></a>

## UE::UAF::FUAFAnimNode::HasPostUpdated

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 117 · prototype

```
bool UE::UAF::FUAFAnimNode::HasPostUpdated() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346480)

Комментарий исходника

```
Tests the debug update counters to determine if Pre/PostUpdate has been called or not yet
```

<a id="sym-346458"></a>

## UE::UAF::FUAFAnimNode::FUAFAnimNode

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 122 · prototype

```
UE::UAF::FUAFAnimNode::FUAFAnimNode(FUAFAnimGraphUpdateContext & UpdateContext)
```

[Разбор связанной реализации](symbols-0347.md#sym-346476)

Комментарий исходника

```
Only derived types can construct an anim node
```

<a id="sym-346459"></a>

## UE::UAF::FUAFAnimNode::~FUAFAnimNode

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 125 · prototype

```
UE_API UE::UAF::FUAFAnimNode::~FUAFAnimNode()
```

[Разбор связанной реализации](symbols-0347.md#sym-346199)

Комментарий исходника

```
Only a friend or derived type can call the destructor to ensure FUAFAnimNodePtr is used for lifetime management
```

<a id="sym-346460"></a>

## UE::UAF::FUAFAnimNode::InitializeAs

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 129 · prototype

```
void UE::UAF::FUAFAnimNode::InitializeAs(FUAFAnimGraphUpdateContext & UpdateContext)
```

[Разбор связанной реализации](symbols-0347.md#sym-346477)

Комментарий исходника

```
Initialization function should be called within the constructor of derived types
```

<a id="sym-346461"></a>

## UE::UAF::FUAFAnimNode::PreUpdate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 136 · prototype

```
UE_API void UE::UAF::FUAFAnimNode::PreUpdate(FUAFAnimGraphUpdateContext & GraphContext)
```

[Разбор связанной реализации](symbols-0347.md#sym-346206)

Комментарий исходника

```
Main update entry point for node instances
This function is responsible for updating topology (e.g. managing children) and advancing time/phase
Called during the update pass before children have been queued and traversed
When choosing whether to use PreUpdate or PostUpdate, favor the former when possible
This is 'protected' to ensure that no one attempts to manually update untyped nodes.
```

<a id="sym-346462"></a>

## UE::UAF::FUAFAnimNode::PostUpdate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 144 · prototype

```
UE_API void UE::UAF::FUAFAnimNode::PostUpdate(FUAFAnimGraphUpdateContext & GraphContext)
```

[Разбор связанной реализации](symbols-0347.md#sym-346207)

Комментарий исходника

```
Main update entry point for node instances
This function is responsible for updating topology (e.g. managing children) and advancing time/phase
Called during the update pass after children have been queued and traversed
Note that it is not possible to change the PreAnimOp while in PostUpdate as it has already been queued
When choosing whether to use PreUpdate or PostUpdate, favor the former when possible
This is 'protected' to ensure that no one attempts to manually update untyped nodes.
```

<a id="sym-346463"></a>

## UE::UAF::FUAFAnimNode::AddChild

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 147 · prototype

```
UE_API int32 UE::UAF::FUAFAnimNode::AddChild(FUAFAnimNodePtr && Child)
```

[Разбор связанной реализации](symbols-0347.md#sym-346201)

Комментарий исходника

```
Adds a new child to this node and returns its index
```

<a id="sym-346464"></a>

## UE::UAF::FUAFAnimNode::AddChild

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 148 · prototype

```
UE_API int32 UE::UAF::FUAFAnimNode::AddChild(const FUAFAnimNodePtr & Child)
```

[Разбор связанной реализации](symbols-0347.md#sym-346202)

<a id="sym-346465"></a>

## UE::UAF::FUAFAnimNode::RemoveChild

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 152 · prototype

```
UE_API bool UE::UAF::FUAFAnimNode::RemoveChild(const FUAFAnimNodePtr & Child)
```

[Разбор связанной реализации](symbols-0347.md#sym-346203)

Комментарий исходника

```
Removes the specified child
Returns true on success if the child was found, false otherwise
```

<a id="sym-346466"></a>

## UE::UAF::FUAFAnimNode::RemoveChildAt

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 155 · prototype

```
UE_API void UE::UAF::FUAFAnimNode::RemoveChildAt(int32 ChildIndex)
```

[Разбор связанной реализации](symbols-0347.md#sym-346204)

Комментарий исходника

```
Removes the child at the specified index
```

<a id="sym-346467"></a>

## UE::UAF::FUAFAnimNode::SetChildAt

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 158 · prototype

```
UE_API void UE::UAF::FUAFAnimNode::SetChildAt(int32 ChildIndex,const FUAFAnimNodePtr & Child)
```

[Разбор связанной реализации](symbols-0347.md#sym-346205)

Комментарий исходника

```
Sets the child at the specified index
```

<a id="sym-346468"></a>

## UE::UAF::FUAFAnimNode::SetPreAnimOp

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 162 · prototype

```
void UE::UAF::FUAFAnimNode::SetPreAnimOp(FUAFAnimOp * AnimOp)
```

[Разбор связанной реализации](symbols-0347.md#sym-346495)

Комментарий исходника

```
Sets the AnimOp to perform before our children evaluate theirs
When choosing whether to use PreAnimOp or PostAnimOp, favor the latter when possible
```

<a id="sym-346469"></a>

## UE::UAF::FUAFAnimNode::SetPostAnimOp

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 167 · prototype

```
void UE::UAF::FUAFAnimNode::SetPostAnimOp(FUAFAnimOp * AnimOp)
```

[Разбор связанной реализации](symbols-0347.md#sym-346498)

Комментарий исходника

```
Sets the AnimOp to perform after our children evaluate theirs
When choosing whether to use PreAnimOp or PostAnimOp, favor the latter when possible
Must be used by leaf nodes to produce an output
```

<a id="sym-346470"></a>

## UE::UAF::FUAFAnimNode::AddRef

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 175 · prototype

```
void UE::UAF::FUAFAnimNode::AddRef() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346501)

Комментарий исходника

```
Increments the reference count
TRefCountPtr API
```

<a id="sym-346471"></a>

## UE::UAF::FUAFAnimNode::Release

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 179 · prototype

```
void UE::UAF::FUAFAnimNode::Release() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346502)

Комментарий исходника

```
Decreases the reference count and queues this node for destruction when the count reaches zero
TRefCountPtr API
```

<a id="sym-346472"></a>

## UE::UAF::FUAFAnimNode::QueueForDestruction

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 183 · prototype

```
UE_API FORCENOINLINE void UE::UAF::FUAFAnimNode::QueueForDestruction()
```

Комментарий исходника

```
Queues this node for destruction within the current update context
Don't inline to avoid code bloat
```

<a id="sym-346473"></a>

## UE::UAF::FUAFAnimNode::ClearParent

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 186 · prototype

```
void UE::UAF::FUAFAnimNode::ClearParent()
```

[Разбор связанной реализации](symbols-0347.md#sym-346504)

Комментарий исходника

```
Clears this node's parent (should only be called by SetChild/AddChild/RemoveChild functions)
```

<a id="sym-346474"></a>

## UE::UAF::FUAFAnimNode::SetParent

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 189 · prototype

```
void UE::UAF::FUAFAnimNode::SetParent(FUAFAnimNode * Parent)
```

[Разбор связанной реализации](symbols-0347.md#sym-346503)

Комментарий исходника

```
Sets this node's parent (should only be called by SetChild/AddChild functions)
```

<a id="sym-346475"></a>

## UE::UAF::MakeAnimNode

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 245 · prototype

```
FUAFAnimNodePtr UE::UAF::MakeAnimNode(FUAFAnimGraphUpdateContext & UpdateContext,ArgTypes &&...Args)
```

[Разбор связанной реализации](symbols-0347.md#sym-346505)

Комментарий исходника

```
Constructs a new anim node of the specified type with the provided arguments and returns a smart pointer to it
```

<a id="sym-346476"></a>

## UE::UAF::FUAFAnimNode::FUAFAnimNode

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 250 · function

```
UE::UAF::FUAFAnimNode::FUAFAnimNode(FUAFAnimGraphUpdateContext & UpdateContext)
```

AST · строки 250–252

```
251 Пустое тело функции.
```

<a id="sym-346477"></a>

## UE::UAF::FUAFAnimNode::InitializeAs

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 255 · function

```
void UE::UAF::FUAFAnimNode::InitializeAs(FUAFAnimGraphUpdateContext & UpdateContext)
```

AST · строки 255–268

```
258 Записывает в bHasAddReferencedObjects значение std::conditional_t<&AnimNodeType::AddReferencedObjects != &FUAFAnimNode::AddReferencedObjects, std::true_type, std::false_type>::value
260 Ветка препроцессора — #if DO_CHECK
261   Записывает в bIsInitialized значение true
264 Если (bHasAddReferencedObjects)
266   Вызывает UpdateContext.GetGCReferences().RegisterWithGC(this, &AnimNodeType::AddReferencedObjects)
```

<a id="sym-346478"></a>

## UE::UAF::FUAFAnimNode::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 270 · function

```
void UE::UAF::FUAFAnimNode::AddReferencedObjects(FUAFAnimNode * This,FReferenceCollector & Collector)
```

AST · строки 270–272

```
271 Пустое тело функции.
```

<a id="sym-346479"></a>

## UE::UAF::FUAFAnimNode::HasPreUpdated

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 275 · function

```
bool UE::UAF::FUAFAnimNode::HasPreUpdated() const
```

AST · строки 275–279

```
278 Возвращает PreUpdateCounter == FUAFAnimGraphUpdateContext::GetCurrentFromTLS()->GetUpdateCounter()
```

<a id="sym-346480"></a>

## UE::UAF::FUAFAnimNode::HasPostUpdated

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 281 · function

```
bool UE::UAF::FUAFAnimNode::HasPostUpdated() const
```

AST · строки 281–285

```
284 Возвращает PostUpdateCounter == FUAFAnimGraphUpdateContext::GetCurrentFromTLS()->GetUpdateCounter()
```

<a id="sym-346481"></a>

## UE::UAF::FUAFAnimNode::GetChildAt

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 288 · function

```
const FUAFAnimNodePtr & UE::UAF::FUAFAnimNode::GetChildAt(int32 ChildIndex) const
```

Возвращает результат индексирования Children значением ChildIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Children.

Границы Ctags · строки 288–291

```
290 Возвращает Children[ChildIndex]
```

<a id="sym-346482"></a>

## UE::UAF::FUAFAnimNode::GetFirstChild

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 293 · function

```
const FUAFAnimNodePtr & UE::UAF::FUAFAnimNode::GetFirstChild() const
```

Возвращает результат индексирования Children значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа Children.

Границы Ctags · строки 293–296

```
295 Возвращает Children[0]
```

<a id="sym-346483"></a>

## UE::UAF::FUAFAnimNode::GetParent

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 298 · function

```
FUAFAnimNode * UE::UAF::FUAFAnimNode::GetParent() const
```

AST · строки 298–301

```
300 Возвращает Parent
```

<a id="sym-346484"></a>

## UE::UAF::FUAFAnimNode::GetNumChildren

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 303 · function

```
int32 UE::UAF::FUAFAnimNode::GetNumChildren() const
```

Возвращает результат Children.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–306

```
305 Возвращает Children.Num()
```

<a id="sym-346485"></a>

## UE::UAF::FUAFAnimNode::HasChildren

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 308 · function

```
bool UE::UAF::FUAFAnimNode::HasChildren() const
```

AST · строки 308–311

```
310 Возвращает !Children.IsEmpty()
```

<a id="sym-346486"></a>

## UE::UAF::FUAFAnimNode::GetChildren

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 313 · function

```
const TArray<FUAFAnimNodePtr,TInlineAllocator<2>> & UE::UAF::FUAFAnimNode::GetChildren() const
```

Границы Ctags · строки 313–316

```
315 Возвращает Children
```

<a id="sym-346487"></a>

## UE::UAF::FUAFAnimNode::GetTotalWeight

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 318 · function

```
float UE::UAF::FUAFAnimNode::GetTotalWeight() const
```

AST · строки 318–321

```
320 Возвращает TotalWeight
```

<a id="sym-346488"></a>

## UE::UAF::FUAFAnimNode::SetTotalWeight

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 323 · function

```
void UE::UAF::FUAFAnimNode::SetTotalWeight(float Weight)
```

AST · строки 323–330

```
325 Ветка препроцессора — #if DO_CHECK
326   Вызывает checkf(!HasPreUpdated(), TEXT("Attempted to set the total weight after PreUpdate has been called. The weight has already propagated down towards its children."))
329 Записывает в TotalWeight значение FMath::Clamp(Weight, 0.0f, 1.0f)
```

<a id="sym-346489"></a>

## UE::UAF::FUAFAnimNode::IsBlendingOut

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 332 · function

```
bool UE::UAF::FUAFAnimNode::IsBlendingOut() const
```

AST · строки 332–335

```
334 Возвращает bIsBlendingOut
```

<a id="sym-346490"></a>

## UE::UAF::FUAFAnimNode::SetIsBlendingOut

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 337 · function

```
void UE::UAF::FUAFAnimNode::SetIsBlendingOut(bool bInIsBlendingOut)
```

AST · строки 337–344

```
339 Ветка препроцессора — #if DO_CHECK
340   Вызывает checkf(!HasPreUpdated(), TEXT("Attempted to set the blending out flag after PreUpdate has been called. The blending out flag has already propagated down towards its children."))
343 Записывает в bIsBlendingOut значение bInIsBlendingOut
```

<a id="sym-346491"></a>

## UE::UAF::FUAFAnimNode::IsNewlyRelevant

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 346 · function

```
bool UE::UAF::FUAFAnimNode::IsNewlyRelevant() const
```

AST · строки 346–349

```
348 Возвращает bIsNewlyRelevant
```

<a id="sym-346492"></a>

## UE::UAF::FUAFAnimNode::HintNewlyRelevant

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 351 · function

```
void UE::UAF::FUAFAnimNode::HintNewlyRelevant(bool bInIsNewlyRelevant)
```

AST · строки 351–354

```
353 Обновляет bIsNewlyRelevant операцией |= с bInIsNewlyRelevant
```

<a id="sym-346493"></a>

## UE::UAF::FUAFAnimNode::GetPreAnimOp

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 356 · function

```
FUAFAnimOp * UE::UAF::FUAFAnimNode::GetPreAnimOp()
```

AST · строки 356–359

```
358 Возвращает PreAnimOp
```

<a id="sym-346494"></a>

## UE::UAF::FUAFAnimNode::GetPreAnimOp

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 361 · function

```
const FUAFAnimOp * UE::UAF::FUAFAnimNode::GetPreAnimOp() const
```

AST · строки 361–364

```
363 Возвращает PreAnimOp
```

<a id="sym-346495"></a>

## UE::UAF::FUAFAnimNode::SetPreAnimOp

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 366 · function

```
void UE::UAF::FUAFAnimNode::SetPreAnimOp(FUAFAnimOp * AnimOp)
```

AST · строки 366–373

```
368 Ветка препроцессора — #if DO_CHECK
369   Вызывает checkf(PreAnimOp == nullptr || !HasPreUpdated(), TEXT("Attempted to set the pre-AnimOp after PreUpdate has been called. The previous AnimOp has already been queued."))
372 Записывает в PreAnimOp значение AnimOp
```

<a id="sym-346496"></a>

## UE::UAF::FUAFAnimNode::GetPostAnimOp

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 375 · function

```
FUAFAnimOp * UE::UAF::FUAFAnimNode::GetPostAnimOp()
```

AST · строки 375–378

```
377 Возвращает PostAnimOp
```

<a id="sym-346497"></a>

## UE::UAF::FUAFAnimNode::GetPostAnimOp

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 380 · function

```
const FUAFAnimOp * UE::UAF::FUAFAnimNode::GetPostAnimOp() const
```

AST · строки 380–383

```
382 Возвращает PostAnimOp
```

<a id="sym-346498"></a>

## UE::UAF::FUAFAnimNode::SetPostAnimOp

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 385 · function

```
void UE::UAF::FUAFAnimNode::SetPostAnimOp(FUAFAnimOp * AnimOp)
```

AST · строки 385–392

```
387 Ветка препроцессора — #if DO_CHECK
388   Вызывает checkf(PostAnimOp == nullptr || !HasPostUpdated(), TEXT("Attempted to set the post-AnimOp after PostUpdate has been called. The previous AnimOp has already been queued."))
391 Записывает в PostAnimOp значение AnimOp
```

<a id="sym-346499"></a>

## UE::UAF::FUAFAnimNode::GetInterface

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 395 · function

```
InterfaceType * UE::UAF::FUAFAnimNode::GetInterface()
```

AST · строки 395–398

```
397 Возвращает static_cast<InterfaceType*>(GetInterface(InterfaceType::InterfaceId))
```

<a id="sym-346500"></a>

## UE::UAF::FUAFAnimNode::GetInterface

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 401 · function

```
const InterfaceType * UE::UAF::FUAFAnimNode::GetInterface() const
```

AST · строки 401–404

```
403 Возвращает static_cast<const InterfaceType*>(const_cast<FUAFAnimNode*>(this)->GetInterface(InterfaceType::InterfaceId))
```

<a id="sym-346501"></a>

## UE::UAF::FUAFAnimNode::AddRef

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 406 · function

```
void UE::UAF::FUAFAnimNode::AddRef() const
```

AST · строки 406–410

```
408 Вызывает checkf(ReferenceCount != MAX_uint8, TEXT("Attempting to increment the reference count past 255, this will overflow and lead to failure."))
409 Операция — ReferenceCount++
```

<a id="sym-346502"></a>

## UE::UAF::FUAFAnimNode::Release

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 412 · function

```
void UE::UAF::FUAFAnimNode::Release() const
```

AST · строки 412–419

```
414 Если (ReferenceCount-- == 1)
417   Вызывает const_cast<FUAFAnimNode*>(this)->QueueForDestruction()
```

<a id="sym-346503"></a>

## UE::UAF::FUAFAnimNode::SetParent

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 421 · function

```
void UE::UAF::FUAFAnimNode::SetParent(FUAFAnimNode * InParent)
```

AST · строки 421–425

```
423 Вызывает check(InParent)
424 Записывает в Parent значение InParent
```

<a id="sym-346504"></a>

## UE::UAF::FUAFAnimNode::ClearParent

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 427 · function

```
void UE::UAF::FUAFAnimNode::ClearParent()
```

Выполняет присваивание Parent из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 427–430

```
429 Записывает в Parent значение nullptr
```

<a id="sym-346505"></a>

## UE::UAF::MakeAnimNode

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNode.h, строка 433 · function

```
FUAFAnimNodePtr UE::UAF::MakeAnimNode(FUAFAnimGraphUpdateContext & UpdateContext,ArgTypes &&...Args)
```

AST · строки 433–438

```
436 Объявляет — constexpr bool bAddRef = false;
437 Возвращает FUAFAnimNodePtr(new AnimNodeType(UpdateContext, Forward<ArgTypes>(Args)...), bAddRef)
```

<a id="sym-346506"></a>

## UE::UAF::FUAFAnimNodeData::~FUAFAnimNodeData

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeData.h, строка 26 · prototype

```
UE::UAF::FUAFAnimNodeData::~FUAFAnimNodeData()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-346507"></a>

## UE::UAF::FUAFAnimNodeData::CreateInstance

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeData.h, строка 29 · prototype

```
UE_API FUAFAnimNodePtr UE::UAF::FUAFAnimNodeData::CreateInstance(FUAFAnimGraphUpdateContext & Context) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346211)

Комментарий исходника

```
Creates a new node instance based on the current node data
```

<a id="sym-346508"></a>

## UE::UAF::FUAFAnimNodeData::GetInterface

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeData.h, строка 32 · prototype

```
InterfaceType * UE::UAF::FUAFAnimNodeData::GetInterface()
```

[Разбор связанной реализации](symbols-0347.md#sym-346511)

Комментарий исходника

```
Returns a pointer to the specified interface or nullptr if the interface is not supported by the current node data
```

<a id="sym-346509"></a>

## UE::UAF::FUAFAnimNodeData::GetInterface

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeData.h, строка 33 · prototype

```
const InterfaceType * UE::UAF::FUAFAnimNodeData::GetInterface() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346512)

Комментарий исходника

```
Returns a pointer to the specified interface or nullptr if the interface is not supported by the current node data
```

<a id="sym-346510"></a>

## UE::UAF::FUAFAnimNodeData::GetInterface

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeData.h, строка 35 · prototype

```
void * UE::UAF::FUAFAnimNodeData::GetInterface(FUAFAnimNodeDataInterfaceId Id)
```

[Разбор связанной реализации](symbols-0347.md#sym-346513)

<a id="sym-346511"></a>

## UE::UAF::FUAFAnimNodeData::GetInterface

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeData.h, строка 42 · function

```
InterfaceType * UE::UAF::FUAFAnimNodeData::GetInterface()
```

AST · строки 42–45

```
44 Возвращает static_cast<InterfaceType*>(GetInterface(InterfaceType::InterfaceId))
```

<a id="sym-346512"></a>

## UE::UAF::FUAFAnimNodeData::GetInterface

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeData.h, строка 48 · function

```
const InterfaceType * UE::UAF::FUAFAnimNodeData::GetInterface() const
```

AST · строки 48–51

```
50 Возвращает static_cast<const InterfaceType*>(const_cast<FUAFAnimNodeData*>(this)->GetInterface(InterfaceType::InterfaceId))
```

<a id="sym-346513"></a>

## UE::UAF::FUAFAnimNodeData::GetInterface

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeData.h, строка 53 · function

```
void * UE::UAF::FUAFAnimNodeData::GetInterface(FUAFAnimNodeDataInterfaceId Id)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 53–56

```
55 Возвращает nullptr
```

<a id="sym-346514"></a>

## UE::UAF::FUAFAnimNodeDataEx::Make

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeDataEx.h, строка 33 · prototype

```
FUAFAnimNodeDataEx UE::UAF::FUAFAnimNodeDataEx::Make(const TInstancedStruct<FUAFAnimNodeData> & Base,const TArray<TInstancedStruct<FUAFModifierAnimNodeData>> & Modifiers)
```

[Разбор связанной реализации](symbols-0347.md#sym-346527)

Комментарий исходника

```
Creates an anim node from a base and a list of modifiers
The base node is wrapped by each modifier (index 0 is the first modifier to wrap the base, index 1 wraps the first modifier, etc)
```

<a id="sym-346515"></a>

## UE::UAF::FUAFAnimNodeDataEx::Build

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeDataEx.h, строка 37 · prototype

```
UE_API void UE::UAF::FUAFAnimNodeDataEx::Build(const TInstancedStruct<FUAFAnimNodeData> & Base,const TArray<TInstancedStruct<FUAFModifierAnimNodeData>> & Modifiers)
```

[Разбор связанной реализации](symbols-0347.md#sym-346212)

Комментарий исходника

```
Builds an anim node from a base and a list of modifiers
The base node is wrapped by each modifier (index 0 is the first modifier to wrap the base, index 1 wraps the first modifier, etc)
```

<a id="sym-346516"></a>

## UE::UAF::FUAFAnimNodeDataEx::IsValid

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeDataEx.h, строка 40 · prototype

```
bool UE::UAF::FUAFAnimNodeDataEx::IsValid() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346528)

Комментарий исходника

```
Returns whether or not this anim node is valid
```

<a id="sym-346517"></a>

## UE::UAF::FUAFAnimNodeDataEx::Get

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeDataEx.h, строка 43 · prototype

```
const TInstancedStruct<FUAFAnimNodeData> & UE::UAF::FUAFAnimNodeDataEx::Get() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346529)

Комментарий исходника

```
Returns the generated anim node
```

<a id="sym-346518"></a>

## UE::UAF::FUAFAnimNodeDataEx::SetBase

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeDataEx.h, строка 48 · prototype

```
void UE::UAF::FUAFAnimNodeDataEx::SetBase(const TInstancedStruct<FUAFAnimNodeData> & Base)
```

[Разбор связанной реализации](symbols-0347.md#sym-346530)

Комментарий исходника

```
Sets the base anim node
The base will be wrapped by the list of modifiers
```

<a id="sym-346519"></a>

## UE::UAF::FUAFAnimNodeDataEx::GetBase

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeDataEx.h, строка 51 · prototype

```
TInstancedStruct<FUAFAnimNodeData> & UE::UAF::FUAFAnimNodeDataEx::GetBase()
```

[Разбор связанной реализации](symbols-0347.md#sym-346531)

Комментарий исходника

```
Returns the base anim node
```

<a id="sym-346520"></a>

## UE::UAF::FUAFAnimNodeDataEx::GetBase

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeDataEx.h, строка 52 · prototype

```
const TInstancedStruct<FUAFAnimNodeData> & UE::UAF::FUAFAnimNodeDataEx::GetBase() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346532)

<a id="sym-346521"></a>

## UE::UAF::FUAFAnimNodeDataEx::SetModifiers

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeDataEx.h, строка 56 · prototype

```
void UE::UAF::FUAFAnimNodeDataEx::SetModifiers(const TArray<TInstancedStruct<FUAFModifierAnimNodeData>> & Modifiers)
```

[Разбор связанной реализации](symbols-0347.md#sym-346533)

Комментарий исходника

```
Sets the list of modifiers
The base node is wrapped by each modifier (index 0 is the first modifier to wrap the base, index 1 wraps the first modifier, etc)
```

<a id="sym-346522"></a>

## UE::UAF::FUAFAnimNodeDataEx::GetModifiers

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeDataEx.h, строка 59 · prototype

```
TArray<TInstancedStruct<FUAFModifierAnimNodeData>> & UE::UAF::FUAFAnimNodeDataEx::GetModifiers()
```

[Разбор связанной реализации](symbols-0347.md#sym-346534)

Комментарий исходника

```
Returns the list of modifiers
```

<a id="sym-346523"></a>

## UE::UAF::FUAFAnimNodeDataEx::GetModifiers

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeDataEx.h, строка 60 · prototype

```
const TArray<TInstancedStruct<FUAFModifierAnimNodeData>> & UE::UAF::FUAFAnimNodeDataEx::GetModifiers() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346535)

<a id="sym-346524"></a>

## UE::UAF::FUAFAnimNodeDataEx::PostSerialize

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeDataEx.h, строка 63 · prototype

```
UE_API void UE::UAF::FUAFAnimNodeDataEx::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0347.md#sym-346214)

Комментарий исходника

```
StructOps API
```

<a id="sym-346525"></a>

## UE::UAF::FUAFAnimNodeDataEx::ImportTextItem

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeDataEx.h, строка 64 · prototype

```
UE_API bool UE::UAF::FUAFAnimNodeDataEx::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

[Разбор связанной реализации](symbols-0347.md#sym-346215)

<a id="sym-346526"></a>

## UE::UAF::FUAFAnimNodeDataEx::Refresh

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeDataEx.h, строка 74 · prototype

```
UE_API void UE::UAF::FUAFAnimNodeDataEx::Refresh()
```

[Разбор связанной реализации](symbols-0347.md#sym-346213)

Комментарий исходника

```
Rebuilds the anim node from the editor data
```

<a id="sym-346527"></a>

## UE::UAF::FUAFAnimNodeDataEx::Make

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeDataEx.h, строка 96 · function

```
FUAFAnimNodeDataEx UE::UAF::FUAFAnimNodeDataEx::Make(const TInstancedStruct<FUAFAnimNodeData> & Base,const TArray<TInstancedStruct<FUAFModifierAnimNodeData>> & Modifiers)
```

AST · строки 96–101

```
98 Объявляет — FUAFAnimNodeDataEx Result;
99 Вызывает Result.Build(Base, Modifiers)
100 Возвращает Result
```

<a id="sym-346528"></a>

## UE::UAF::FUAFAnimNodeDataEx::IsValid

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeDataEx.h, строка 103 · function

```
bool UE::UAF::FUAFAnimNodeDataEx::IsValid() const
```

Возвращает результат BakedNode.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает BakedNode.IsValid()
```

<a id="sym-346529"></a>

## UE::UAF::FUAFAnimNodeDataEx::Get

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeDataEx.h, строка 108 · function

```
const TInstancedStruct<FUAFAnimNodeData> & UE::UAF::FUAFAnimNodeDataEx::Get() const
```

Границы Ctags · строки 108–111

```
110 Возвращает BakedNode
```

<a id="sym-346530"></a>

## UE::UAF::FUAFAnimNodeDataEx::SetBase

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeDataEx.h, строка 114 · function

```
void UE::UAF::FUAFAnimNodeDataEx::SetBase(const TInstancedStruct<FUAFAnimNodeData> & Base)
```

AST · строки 114–118

```
116 Записывает в BaseNode значение Base
117 Вызывает Refresh()
```

<a id="sym-346531"></a>

## UE::UAF::FUAFAnimNodeDataEx::GetBase

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeDataEx.h, строка 120 · function

```
TInstancedStruct<FUAFAnimNodeData> & UE::UAF::FUAFAnimNodeDataEx::GetBase()
```

Границы Ctags · строки 120–123

```
122 Возвращает BaseNode
```

<a id="sym-346532"></a>

## UE::UAF::FUAFAnimNodeDataEx::GetBase

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeDataEx.h, строка 125 · function

```
const TInstancedStruct<FUAFAnimNodeData> & UE::UAF::FUAFAnimNodeDataEx::GetBase() const
```

Границы Ctags · строки 125–128

```
127 Возвращает BaseNode
```

<a id="sym-346533"></a>

## UE::UAF::FUAFAnimNodeDataEx::SetModifiers

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeDataEx.h, строка 130 · function

```
void UE::UAF::FUAFAnimNodeDataEx::SetModifiers(const TArray<TInstancedStruct<FUAFModifierAnimNodeData>> & Modifiers)
```

AST · строки 130–134

```
132 Записывает в ModifierNodes значение Modifiers
133 Вызывает Refresh()
```

<a id="sym-346534"></a>

## UE::UAF::FUAFAnimNodeDataEx::GetModifiers

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeDataEx.h, строка 136 · function

```
TArray<TInstancedStruct<FUAFModifierAnimNodeData>> & UE::UAF::FUAFAnimNodeDataEx::GetModifiers()
```

Границы Ctags · строки 136–139

```
138 Возвращает ModifierNodes
```

<a id="sym-346535"></a>

## UE::UAF::FUAFAnimNodeDataEx::GetModifiers

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeDataEx.h, строка 141 · function

```
const TArray<TInstancedStruct<FUAFModifierAnimNodeData>> & UE::UAF::FUAFAnimNodeDataEx::GetModifiers() const
```

Границы Ctags · строки 141–144

```
143 Возвращает ModifierNodes
```

<a id="sym-346536"></a>

## UE::UAF::FUAFAnimNodeFactory::CreateUAFAnimNodeFromObject

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeFactory.h, строка 23 · prototype

```
FUAFAnimNodePtr UE::UAF::FUAFAnimNodeFactory::CreateUAFAnimNodeFromObject(UObject * Object,FUAFAnimGraphUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0347.md#sym-346412)

Комментарий исходника

```
Create a UAFAnimNode instance from the supplied Object
```

<a id="sym-346537"></a>

## UE::UAF::FUAFAnimNodeFactory::RegisterAsset

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeFactory.h, строка 31 · prototype

```
FTopLevelAssetPath UE::UAF::FUAFAnimNodeFactory::RegisterAsset(UClass * ObjectClass,FAssetInitializer && Initializer)
```

[Разбор связанной реализации](symbols-0347.md#sym-346411)

Комментарий исходника

```
Register a UAF asset with the factory
provides a function which will return a FUAFAnimNodePtr from a UObject
@return a FTopLevelAssetPath that can be used to unregister the asset type via UnregisterAsset
```

<a id="sym-346538"></a>

## UE::UAF::FUAFAnimNodeFactory::UnregisterAsset

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeFactory.h, строка 34 · prototype

```
void UE::UAF::FUAFAnimNodeFactory::UnregisterAsset(const FTopLevelAssetPath & InObjectClassPath)
```

[Разбор связанной реализации](symbols-0347.md#sym-346413)

Комментарий исходника

```
Unregister an UAF asset with the factory
```

<a id="sym-346539"></a>

## UE::UAF::FUAFAnimNodeFactory::IsAssetRegistered

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeFactory.h, строка 37 · prototype

```
bool UE::UAF::FUAFAnimNodeFactory::IsAssetRegistered(const UClass * InAssetClass)
```

[Разбор связанной реализации](symbols-0347.md#sym-346414)

Комментарий исходника

```
check if an asset type is registered
```

<a id="sym-346540"></a>

## UE::UAF::FUAFAnimNodeFactory::FInitializerInfo::FInitializerInfo

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeFactory.h, строка 43 · function

```
UE::UAF::FUAFAnimNodeFactory::FInitializerInfo::FInitializerInfo(FAssetInitializer Initializer)
```

AST · строки 43–44

```
44 Инициализирует — : Initializer(Initializer)
44 Пустое тело функции.
```

<a id="sym-346541"></a>

## UE::UAF::FUAFAnimNodeFactory::FInitializerInfo::FInitializerInfo

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeFactory.h, строка 46 · prototype

```
UE::UAF::FUAFAnimNodeFactory::FInitializerInfo::FInitializerInfo()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-346542"></a>

## UE::UAF::FUAFAnimNodeFactory::FindAssetInitializer

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeFactory.h, строка 52 · prototype

```
const FInitializerInfo * UE::UAF::FUAFAnimNodeFactory::FindAssetInitializer(const UClass * Class)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 60](symbols-0347.md#sym-346414)

<a id="sym-346543"></a>

## UE::UAF::FUAFAnimNodeReferenceCollector::FUAFAnimNodeReferenceCollector

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeReferenceCollector.h, строка 23 · prototype

```
UE::UAF::FUAFAnimNodeReferenceCollector::FUAFAnimNodeReferenceCollector()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-346544"></a>

## UE::UAF::FUAFAnimNodeReferenceCollector::~FUAFAnimNodeReferenceCollector

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeReferenceCollector.h, строка 24 · prototype

```
UE_API UE::UAF::FUAFAnimNodeReferenceCollector::~FUAFAnimNodeReferenceCollector()
```

[Разбор связанной реализации](symbols-0347.md#sym-346216)

<a id="sym-346545"></a>

## UE::UAF::FUAFAnimNodeReferenceCollector::RegisterWithGC

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeReferenceCollector.h, строка 28 · prototype

```
UE_API void UE::UAF::FUAFAnimNodeReferenceCollector::RegisterWithGC(FUAFAnimNode * AnimNode,AddReferencedObjectsFn GCFn)
```

[Разбор связанной реализации](symbols-0347.md#sym-346217)

Комментарий исходника

```
Registers the provided anim node with the GC system
Once registered, TUAFAnimNode<T>::AddReferencedObjects will be called on it during GC
```

<a id="sym-346546"></a>

## UE::UAF::FUAFAnimNodeReferenceCollector::UnregisterWithGC

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeReferenceCollector.h, строка 31 · prototype

```
UE_API void UE::UAF::FUAFAnimNodeReferenceCollector::UnregisterWithGC(FUAFAnimNode * AnimNode)
```

[Разбор связанной реализации](symbols-0347.md#sym-346219)

Комментарий исходника

```
Unregisters the provided anim node from the GC system
```

<a id="sym-346547"></a>

## UE::UAF::FUAFAnimNodeReferenceCollector::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeReferenceCollector.h, строка 34 · prototype

```
UE_API void UE::UAF::FUAFAnimNodeReferenceCollector::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0347.md#sym-346221)

Комментарий исходника

```
FGCObject implementation
```

<a id="sym-346548"></a>

## UE::UAF::FUAFAnimNodeReferenceCollector::GetReferencerName

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeReferenceCollector.h, строка 35 · prototype

```
UE_API FString UE::UAF::FUAFAnimNodeReferenceCollector::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346222)

<a id="sym-346549"></a>

## UE::UAF::TraceAnimOps

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeTrace.h, строка 21 · prototype

```
UE_API void UE::UAF::TraceAnimOps(const TArray<FUAFAnimOp * > & AnimOps,const FUAFAssetInstance & AssetInstance,const UObject * OuterObject)
```

[Разбор связанной реализации](symbols-0347.md#sym-346223)

<a id="sym-346550"></a>

## UE::UAF::TraceAnimNode

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeTrace.h, строка 22 · prototype

```
UE_API void UE::UAF::TraceAnimNode(FUAFAnimGraphUpdateContext & Context,FUAFAnimNode * Node)
```

[Разбор связанной реализации](symbols-0347.md#sym-346224)

<a id="sym-346551"></a>

## UE::UAF::TraceAnimNodeValue

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeTrace.h, строка 24 · prototype

```
UE_API void UE::UAF::TraceAnimNodeValue(FUAFAnimGraphUpdateContext & Context,FUAFAnimNode * Node,FName PropertyName,bool Value)
```

[Разбор связанной реализации](symbols-0347.md#sym-346226)

<a id="sym-346552"></a>

## UE::UAF::TraceAnimNodeValue

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeTrace.h, строка 25 · prototype

```
UE_API void UE::UAF::TraceAnimNodeValue(FUAFAnimGraphUpdateContext & Context,FUAFAnimNode * Node,FName PropertyName,double Value)
```

[Разбор связанной реализации](symbols-0347.md#sym-346227)

<a id="sym-346553"></a>

## UE::UAF::TraceAnimNodeValue

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeTrace.h, строка 26 · prototype

```
UE_API void UE::UAF::TraceAnimNodeValue(FUAFAnimGraphUpdateContext & Context,FUAFAnimNode * Node,FName PropertyName,const UObject * Value)
```

[Разбор связанной реализации](symbols-0347.md#sym-346229)

<a id="sym-346554"></a>

## UE::UAF::TraceAnimNodeValue

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeTrace.h, строка 27 · prototype

```
UE_API void UE::UAF::TraceAnimNodeValue(FUAFAnimGraphUpdateContext & Context,FUAFAnimNode * Node,FName PropertyName,FStructView Value)
```

[Разбор связанной реализации](symbols-0347.md#sym-346228)

<a id="sym-346555"></a>

## UE::UAF::FUAFAnimGraphUpdateContext::UE_NONCOPYABLE

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 40 · prototype

```
UE::UAF::FUAFAnimGraphUpdateContext::UE_NONCOPYABLE(FUAFAnimGraphUpdateContext)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-346556"></a>

## UE::UAF::FUAFAnimGraphUpdateContext::FUAFAnimGraphUpdateContext

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 42 · prototype

```
UE_API UE::UAF::FUAFAnimGraphUpdateContext::FUAFAnimGraphUpdateContext(UObject * HostObject,FUAFAssetInstance * VariablesOwner,uint64 DebugOuterInstanceId,FUAFAnimNodeReferenceCollector & GCReferences,float DeltaTime)
```

[Разбор связанной реализации](symbols-0347.md#sym-346232)

<a id="sym-346557"></a>

## UE::UAF::FUAFAnimGraphUpdateContext::~FUAFAnimGraphUpdateContext

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 43 · prototype

```
UE_API UE::UAF::FUAFAnimGraphUpdateContext::~FUAFAnimGraphUpdateContext()
```

[Разбор связанной реализации](symbols-0347.md#sym-346233)

<a id="sym-346558"></a>

## UE::UAF::FUAFAnimGraphUpdateContext::GetCurrentFromTLS

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 46 · prototype

```
UE_API FUAFAnimGraphUpdateContext * UE::UAF::FUAFAnimGraphUpdateContext::GetCurrentFromTLS()
```

[Разбор связанной реализации](symbols-0347.md#sym-346234)

Комментарий исходника

```
Returns the current update context in use on this thread or nullptr if none are within our current scope
```

<a id="sym-346559"></a>

## UE::UAF::FUAFAnimGraphUpdateContext::GetVariablesOwner

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 49 · prototype

```
FUAFAssetInstance * UE::UAF::FUAFAnimGraphUpdateContext::GetVariablesOwner()
```

[Разбор связанной реализации](symbols-0347.md#sym-346582)

Комментарий исходника

```
Returns the UAF asset that owns the shared variables
```

<a id="sym-346560"></a>

## UE::UAF::FUAFAnimGraphUpdateContext::GetHostObject

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 52 · prototype

```
UObject * UE::UAF::FUAFAnimGraphUpdateContext::GetHostObject()
```

[Разбор связанной реализации](symbols-0347.md#sym-346583)

Комментарий исходника

```
Returns the object that hosts the current graph
```

<a id="sym-346561"></a>

## UE::UAF::FUAFAnimGraphUpdateContext::GetGCReferences

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 55 · prototype

```
FUAFAnimNodeReferenceCollector & UE::UAF::FUAFAnimGraphUpdateContext::GetGCReferences()
```

[Разбор связанной реализации](symbols-0347.md#sym-346584)

Комментарий исходника

```
Returns a reference collector for anim nodes that need exposure to GC
```

<a id="sym-346562"></a>

## UE::UAF::FUAFAnimGraphUpdateContext::GetDeltaTime

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 58 · prototype

```
float UE::UAF::FUAFAnimGraphUpdateContext::GetDeltaTime() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346585)

Комментарий исходника

```
Returns how much time should the update pass advance by factoring in the current play rate scaling
```

<a id="sym-346563"></a>

## UE::UAF::FUAFAnimGraphUpdateContext::GetUpdateDeltaTime

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 61 · prototype

```
float UE::UAF::FUAFAnimGraphUpdateContext::GetUpdateDeltaTime() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346586)

Комментарий исходника

```
Returns how much time should the update pass advance by
```

<a id="sym-346564"></a>

## UE::UAF::FUAFAnimGraphUpdateContext::GetPlayRate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 64 · prototype

```
float UE::UAF::FUAFAnimGraphUpdateContext::GetPlayRate() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346587)

Комментарий исходника

```
Returns the currently applied play rate when computing the delta time
```

<a id="sym-346565"></a>

## UE::UAF::FUAFAnimGraphUpdateContext::PushPlayRate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 67 · prototype

```
void UE::UAF::FUAFAnimGraphUpdateContext::PushPlayRate(float PlayRate)
```

[Разбор связанной реализации](symbols-0347.md#sym-346235)

Комментарий исходника

```
Pushes a new play rate scale on top of the stack
```

<a id="sym-346566"></a>

## UE::UAF::FUAFAnimGraphUpdateContext::PopPlayRate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 70 · prototype

```
void UE::UAF::FUAFAnimGraphUpdateContext::PopPlayRate()
```

[Разбор связанной реализации](symbols-0347.md#sym-346236)

Комментарий исходника

```
Pops the most recent play rate scale from the top of the stack
```

<a id="sym-346567"></a>

## UE::UAF::FUAFAnimGraphUpdateContext::GetUpdateCounter

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 74 · prototype

```
uint32 UE::UAF::FUAFAnimGraphUpdateContext::GetUpdateCounter() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346588)

Комментарий исходника

```
Debug counter used to enforce invariants
```

<a id="sym-346568"></a>

## UE::UAF::FUAFAnimGraphUpdateContext::GetOuterDebugInstanceId

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 78 · function

```
uint64 UE::UAF::FUAFAnimGraphUpdateContext::GetOuterDebugInstanceId()
```

AST · строки 78–81

```
80 Возвращает OuterDebugInstanceId
```

<a id="sym-346569"></a>

## UE::UAF::FUAFAnimGraphUpdateContext::QueueForDestruction

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 84 · prototype

```
void UE::UAF::FUAFAnimGraphUpdateContext::QueueForDestruction(FUAFAnimNode * AnimNode)
```

[Разбор связанной реализации](symbols-0347.md#sym-346237)

<a id="sym-346570"></a>

## UE::UAF::UpdateGraph

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 122 · prototype

```
UE_API TArray<FUAFAnimOp * > UE::UAF::UpdateGraph(FUAFAnimGraphUpdateContext & UpdateContext,FUAFAnimNode & RootNode)
```

[Разбор связанной реализации](symbols-0347.md#sym-346238)

Комментарий исходника

```
Updates the specified animation graph and advances time forward
This populates a list of AnimOps
```

<a id="sym-346571"></a>

## UE::UAF::FUAFEvaluateValuesArgs::UE_NONCOPYABLE

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 132 · prototype

```
UE::UAF::FUAFEvaluateValuesArgs::UE_NONCOPYABLE(FUAFEvaluateValuesArgs)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-346572"></a>

## UE::UAF::FUAFEvaluateValuesArgs::FUAFEvaluateValuesArgs

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 134 · prototype

```
UE_API UE::UAF::FUAFEvaluateValuesArgs::FUAFEvaluateValuesArgs(UAbstractSkeletonSetBinding & SkeletonSetBinding,FName SkeletonSetName,USkeletalMesh * SkeletalMesh,int32 LOD,const TArray<FUAFAnimOp * > & AnimOps,const FReferencePose & ReferencePose)
```

[Разбор связанной реализации](symbols-0347.md#sym-346239)

<a id="sym-346573"></a>

## UE::UAF::FUAFEvaluateValuesArgs::GetAnimOps

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 137 · prototype

```
const TArray<FUAFAnimOp * > & UE::UAF::FUAFEvaluateValuesArgs::GetAnimOps() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346589)

Комментарий исходника

```
Returns the list of AnimOps used to produce our output values
```

<a id="sym-346574"></a>

## UE::UAF::FUAFEvaluateValuesArgs::GetReferencePose

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 140 · prototype

```
const FReferencePose & UE::UAF::FUAFEvaluateValuesArgs::GetReferencePose() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346590)

Комментарий исходника

```
Returns the reference pose used to produce our output values
```

<a id="sym-346575"></a>

## UE::UAF::FUAFEvaluateValuesArgs::GetLOD

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 143 · prototype

```
int32 UE::UAF::FUAFEvaluateValuesArgs::GetLOD() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346591)

Комментарий исходника

```
Returns the current LOD used to produce our output values
```

<a id="sym-346576"></a>

## UE::UAF::FUAFEvaluateValuesArgs::GetSkeletonSetBinding

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 146 · prototype

```
UAbstractSkeletonSetBinding * UE::UAF::FUAFEvaluateValuesArgs::GetSkeletonSetBinding() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346592)

Комментарий исходника

```
Returns the abstract skeleton set binding asset used to produce our output values
```

<a id="sym-346577"></a>

## UE::UAF::FUAFEvaluateValuesArgs::GetSkeletonSetName

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 149 · prototype

```
FName UE::UAF::FUAFEvaluateValuesArgs::GetSkeletonSetName() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346593)

Комментарий исходника

```
Returns the abstract skeleton set name used to produce our output values
```

<a id="sym-346578"></a>

## UE::UAF::FUAFEvaluateValuesArgs::GetSkeletalMesh

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 152 · prototype

```
USkeletalMesh * UE::UAF::FUAFEvaluateValuesArgs::GetSkeletalMesh() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346594)

Комментарий исходника

```
Returns the skeletal mesh used to produce our output values
```

<a id="sym-346579"></a>

## UE::UAF::EvaluateValues

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 168 · prototype

```
UE_API void UE::UAF::EvaluateValues(const FUAFEvaluateValuesArgs & Args,FAnimNextGraphLODPose & OutputValues)
```

[Разбор связанной реализации](symbols-0347.md#sym-346240)

Комментарий исходника

```
Evaluates the specified AnimOps to produce our value bundle (pose, curves, attributes, etc)
```

<a id="sym-346580"></a>

## UE::UAF::EvaluateNotifies

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 171 · prototype

```
UE_API TArray<FAnimNotifyEventReference> UE::UAF::EvaluateNotifies(const TArray<FUAFAnimOp * > & AnimOps)
```

[Разбор связанной реализации](symbols-0347.md#sym-346245)

Комментарий исходника

```
Evaluates the specified AnimOps to produce a list of notifies
```

<a id="sym-346581"></a>

## UE::UAF::EvaluateSyncContributors

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 180 · prototype

```
UE_API TArray<FUAFSyncContributor> UE::UAF::EvaluateSyncContributors(const TArray<FUAFAnimOp * > & AnimOps)
```

[Разбор связанной реализации](symbols-0347.md#sym-346246)

Комментарий исходника

```
Evaluates the specified AnimOps to produce a list of phase synchronization contributors
```

<a id="sym-346582"></a>

## UE::UAF::FUAFAnimGraphUpdateContext::GetVariablesOwner

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 185 · function

```
FUAFAssetInstance * UE::UAF::FUAFAnimGraphUpdateContext::GetVariablesOwner()
```

AST · строки 185–188

```
187 Возвращает VariablesOwner
```

<a id="sym-346583"></a>

## UE::UAF::FUAFAnimGraphUpdateContext::GetHostObject

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 190 · function

```
UObject * UE::UAF::FUAFAnimGraphUpdateContext::GetHostObject()
```

AST · строки 190–193

```
192 Возвращает HostObject
```

<a id="sym-346584"></a>

## UE::UAF::FUAFAnimGraphUpdateContext::GetGCReferences

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 195 · function

```
FUAFAnimNodeReferenceCollector & UE::UAF::FUAFAnimGraphUpdateContext::GetGCReferences()
```

Границы Ctags · строки 195–198

```
197 Возвращает GCReferences
```

<a id="sym-346585"></a>

## UE::UAF::FUAFAnimGraphUpdateContext::GetDeltaTime

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 200 · function

```
float UE::UAF::FUAFAnimGraphUpdateContext::GetDeltaTime() const
```

AST · строки 200–203

```
202 Возвращает DeltaTime
```

<a id="sym-346586"></a>

## UE::UAF::FUAFAnimGraphUpdateContext::GetUpdateDeltaTime

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 205 · function

```
float UE::UAF::FUAFAnimGraphUpdateContext::GetUpdateDeltaTime() const
```

AST · строки 205–208

```
207 Возвращает UpdateDeltaTime
```

<a id="sym-346587"></a>

## UE::UAF::FUAFAnimGraphUpdateContext::GetPlayRate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 210 · function

```
float UE::UAF::FUAFAnimGraphUpdateContext::GetPlayRate() const
```

AST · строки 210–213

```
212 Возвращает CurrentPlayRate
```

<a id="sym-346588"></a>

## UE::UAF::FUAFAnimGraphUpdateContext::GetUpdateCounter

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 216 · function

```
uint32 UE::UAF::FUAFAnimGraphUpdateContext::GetUpdateCounter() const
```

AST · строки 216–219

```
218 Возвращает UpdateCounter
```

<a id="sym-346589"></a>

## UE::UAF::FUAFEvaluateValuesArgs::GetAnimOps

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 222 · function

```
const TArray<FUAFAnimOp * > & UE::UAF::FUAFEvaluateValuesArgs::GetAnimOps() const
```

Границы Ctags · строки 222–225

```
224 Возвращает AnimOps
```

<a id="sym-346590"></a>

## UE::UAF::FUAFEvaluateValuesArgs::GetReferencePose

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 227 · function

```
const FReferencePose & UE::UAF::FUAFEvaluateValuesArgs::GetReferencePose() const
```

Границы Ctags · строки 227–230

```
229 Возвращает ReferencePose
```

<a id="sym-346591"></a>

## UE::UAF::FUAFEvaluateValuesArgs::GetLOD

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 232 · function

```
int32 UE::UAF::FUAFEvaluateValuesArgs::GetLOD() const
```

AST · строки 232–235

```
234 Возвращает LOD
```

<a id="sym-346592"></a>

## UE::UAF::FUAFEvaluateValuesArgs::GetSkeletonSetBinding

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 237 · function

```
UAbstractSkeletonSetBinding * UE::UAF::FUAFEvaluateValuesArgs::GetSkeletonSetBinding() const
```

AST · строки 237–240

```
239 Возвращает SkeletonSetBinding
```

<a id="sym-346593"></a>

## UE::UAF::FUAFEvaluateValuesArgs::GetSkeletonSetName

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 242 · function

```
FName UE::UAF::FUAFEvaluateValuesArgs::GetSkeletonSetName() const
```

AST · строки 242–245

```
244 Возвращает SkeletonSetName
```

<a id="sym-346594"></a>

## UE::UAF::FUAFEvaluateValuesArgs::GetSkeletalMesh

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFAnimNodeUpdate.h, строка 247 · function

```
USkeletalMesh * UE::UAF::FUAFEvaluateValuesArgs::GetSkeletalMesh() const
```

AST · строки 247–250

```
249 Возвращает SkeletalMesh
```

<a id="sym-346595"></a>

## UE::UAF::FUAFGraphFactoryAssetAnimNodeFactory::CreateUAFAnimNodeFromObject

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFGraphFactoryAssetAnimNodeFactory.h, строка 25 · prototype

```
FUAFAnimNodePtr UE::UAF::FUAFGraphFactoryAssetAnimNodeFactory::CreateUAFAnimNodeFromObject(TConstStructView<FUAFGraphFactoryAsset>,FUAFAnimGraphUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0347.md#sym-346417)

Комментарий исходника

```
Create a UAFAnimNode instance from the supplied Struct
```

<a id="sym-346596"></a>

## UE::UAF::FUAFGraphFactoryAssetAnimNodeFactory::RegisterStruct

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFGraphFactoryAssetAnimNodeFactory.h, строка 33 · prototype

```
FTopLevelAssetPath UE::UAF::FUAFGraphFactoryAssetAnimNodeFactory::RegisterStruct(TSubScriptStructOf<FUAFGraphFactoryAsset>,FAssetInitializer && Initializer)
```

Комментарий исходника

```
Register a Struct with the factory
provides a function which will return a FUAFAnimNodePtr from a FUAFGraphFactoryAsset
@return a FTopLevelAssetPath that can be used to unregister the asset type via UnregisterAsset
```

<a id="sym-346597"></a>

## UE::UAF::FUAFGraphFactoryAssetAnimNodeFactory::UnregisterStruct

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFGraphFactoryAssetAnimNodeFactory.h, строка 36 · prototype

```
void UE::UAF::FUAFGraphFactoryAssetAnimNodeFactory::UnregisterStruct(const FTopLevelAssetPath & InStructPath)
```

[Разбор связанной реализации](symbols-0347.md#sym-346418)

Комментарий исходника

```
Unregister an UAF asset with the factory
```

<a id="sym-346598"></a>

## UE::UAF::FUAFGraphFactoryAssetAnimNodeFactory::IsStructRegistered

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFGraphFactoryAssetAnimNodeFactory.h, строка 39 · prototype

```
bool UE::UAF::FUAFGraphFactoryAssetAnimNodeFactory::IsStructRegistered(TSubScriptStructOf<FUAFGraphFactoryAsset> InAssetClass)
```

[Разбор связанной реализации](symbols-0347.md#sym-346419)

Комментарий исходника

```
check if an asset type is registered
```

<a id="sym-346599"></a>

## UE::UAF::FUAFGraphFactoryAssetAnimNodeFactory::FInitializerInfo::FInitializerInfo

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFGraphFactoryAssetAnimNodeFactory.h, строка 45 · function

```
UE::UAF::FUAFGraphFactoryAssetAnimNodeFactory::FInitializerInfo::FInitializerInfo(FAssetInitializer Initializer)
```

AST · строки 45–46

```
46 Инициализирует — : Initializer(Initializer)
46 Пустое тело функции.
```

<a id="sym-346600"></a>

## UE::UAF::FUAFGraphFactoryAssetAnimNodeFactory::FInitializerInfo::FInitializerInfo

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFGraphFactoryAssetAnimNodeFactory.h, строка 48 · prototype

```
UE::UAF::FUAFGraphFactoryAssetAnimNodeFactory::FInitializerInfo::FInitializerInfo()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-346601"></a>

## UE::UAF::FUAFGraphFactoryAssetAnimNodeFactory::FindAssetInitializer

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFGraphFactoryAssetAnimNodeFactory.h, строка 53 · prototype

```
const FInitializerInfo * UE::UAF::FUAFGraphFactoryAssetAnimNodeFactory::FindAssetInitializer(const UStruct * Struct)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 60](symbols-0347.md#sym-346419)

<a id="sym-346602"></a>

## UE::UAF::TUAFInlineAnimNode::TUAFInlineAnimNode

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFInlineAnimNode.h, строка 24 · prototype

```
UE::UAF::TUAFInlineAnimNode::TUAFInlineAnimNode(FUAFAnimGraphUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0347.md#sym-346606)

<a id="sym-346603"></a>

## UE::UAF::TUAFInlineAnimNode::Get

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFInlineAnimNode.h, строка 27 · prototype

```
AnimNodeType * UE::UAF::TUAFInlineAnimNode::Get()
```

[Разбор связанной реализации](symbols-0347.md#sym-346607)

Комментарий исходника

```
Returns a mutable pointer to the wrapped anim node
```

<a id="sym-346604"></a>

## UE::UAF::TUAFInlineAnimNode::operator ->

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFInlineAnimNode.h, строка 30 · prototype

```
AnimNodeType * UE::UAF::TUAFInlineAnimNode::operator ->()
```

[Разбор связанной реализации](symbols-0347.md#sym-346608)

Комментарий исходника

```
Indirection operator to facilitate usage
```

<a id="sym-346605"></a>

## UE::UAF::TUAFInlineAnimNode::operator ->

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFInlineAnimNode.h, строка 31 · prototype

```
const AnimNodeType * UE::UAF::TUAFInlineAnimNode::operator ->() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346609)

Комментарий исходника

```
Indirection operator to facilitate usage
```

<a id="sym-346606"></a>

## UE::UAF::TUAFInlineAnimNode::TUAFInlineAnimNode

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFInlineAnimNode.h, строка 42 · function

```
UE::UAF::TUAFInlineAnimNode::TUAFInlineAnimNode(FUAFAnimGraphUpdateContext & Context)
```

AST · строки 42–47

```
43 Инициализирует — : Node(Context)
46 Вызывает Node.AddRef()
```

<a id="sym-346607"></a>

## UE::UAF::TUAFInlineAnimNode::Get

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFInlineAnimNode.h, строка 50 · function

```
AnimNodeType * UE::UAF::TUAFInlineAnimNode::Get()
```

Применяет унарный оператор & к Node и возвращает результат.

AST · строки 50–53

```
52 Возвращает &Node
```

<a id="sym-346608"></a>

## UE::UAF::TUAFInlineAnimNode::operator ->

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFInlineAnimNode.h, строка 56 · function

```
AnimNodeType * UE::UAF::TUAFInlineAnimNode::operator ->()
```

Применяет унарный оператор & к Node и возвращает результат.

AST · строки 56–59

```
58 Возвращает &Node
```

<a id="sym-346609"></a>

## UE::UAF::TUAFInlineAnimNode::operator ->

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFInlineAnimNode.h, строка 62 · function

```
const AnimNodeType * UE::UAF::TUAFInlineAnimNode::operator ->() const
```

Применяет унарный оператор & к Node и возвращает результат.

AST · строки 62–65

```
64 Возвращает &Node
```

<a id="sym-346610"></a>

## UE::UAF::FUAFModifierAnimNode::GetInterface

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFModifierAnimNode.h, строка 23 · prototype

```
UE_API void * UE::UAF::FUAFModifierAnimNode::GetInterface(FUAFAnimNodeInterfaceId Id)
```

[Разбор связанной реализации](symbols-0347.md#sym-346251)

Комментарий исходника

```
FUAFAnimNode impl
```

<a id="sym-346611"></a>

## UE::UAF::FUAFModifierAnimNode::HasChild

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFModifierAnimNode.h, строка 26 · prototype

```
bool UE::UAF::FUAFModifierAnimNode::HasChild() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346618)

Комментарий исходника

```
Returns whether or not this modifier has a valid child
```

<a id="sym-346612"></a>

## UE::UAF::FUAFModifierAnimNode::GetChild

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFModifierAnimNode.h, строка 29 · prototype

```
const FUAFAnimNodePtr & UE::UAF::FUAFModifierAnimNode::GetChild() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346619)

Комментарий исходника

```
Returns the modifier child, can be an invalid pointer if no child has been initialized
```

<a id="sym-346613"></a>

## UE::UAF::FUAFModifierAnimNode::FUAFModifierAnimNode

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFModifierAnimNode.h, строка 32 · prototype

```
UE_API UE::UAF::FUAFModifierAnimNode::FUAFModifierAnimNode(FUAFAnimGraphUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0347.md#sym-346247)

<a id="sym-346614"></a>

## UE::UAF::FUAFModifierAnimNode::InitializeModifier

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFModifierAnimNode.h, строка 35 · prototype

```
UE_API void UE::UAF::FUAFModifierAnimNode::InitializeModifier(FUAFAnimGraphUpdateContext & Context,const FUAFModifierAnimNodeData & ModifierData)
```

[Разбор связанной реализации](symbols-0347.md#sym-346248)

Комментарий исходника

```
Initializes the modifier with the specified child
```

<a id="sym-346615"></a>

## UE::UAF::FUAFModifierAnimNode::InitializeModifier

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFModifierAnimNode.h, строка 36 · prototype

```
UE_API void UE::UAF::FUAFModifierAnimNode::InitializeModifier(FUAFAnimGraphUpdateContext & Context,const TInstancedStruct<FUAFAnimNodeData> & Child)
```

[Разбор связанной реализации](symbols-0347.md#sym-346249)

<a id="sym-346616"></a>

## UE::UAF::FUAFModifierAnimNode::InitializeModifier

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFModifierAnimNode.h, строка 37 · prototype

```
UE_API void UE::UAF::FUAFModifierAnimNode::InitializeModifier(FUAFAnimGraphUpdateContext & Context,const FUAFAnimNodePtr & Child)
```

[Разбор связанной реализации](symbols-0347.md#sym-346250)

<a id="sym-346617"></a>

## UE::UAF::FUAFModifierAnimNode::SetChild

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFModifierAnimNode.h, строка 40 · prototype

```
void UE::UAF::FUAFModifierAnimNode::SetChild(const FUAFAnimNodePtr & NewChild)
```

[Разбор связанной реализации](symbols-0347.md#sym-346620)

Комментарий исходника

```
Sets the modifier child
```

<a id="sym-346618"></a>

## UE::UAF::FUAFModifierAnimNode::HasChild

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFModifierAnimNode.h, строка 57 · function

```
bool UE::UAF::FUAFModifierAnimNode::HasChild() const
```

AST · строки 57–60

```
59 Возвращает GetFirstChild().IsValid()
```

<a id="sym-346619"></a>

## UE::UAF::FUAFModifierAnimNode::GetChild

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFModifierAnimNode.h, строка 62 · function

```
const FUAFAnimNodePtr & UE::UAF::FUAFModifierAnimNode::GetChild() const
```

Возвращает результат GetFirstChild без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 62–65

```
64 Возвращает GetFirstChild()
```

<a id="sym-346620"></a>

## UE::UAF::FUAFModifierAnimNode::SetChild

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFModifierAnimNode.h, строка 67 · function

```
void UE::UAF::FUAFModifierAnimNode::SetChild(const FUAFAnimNodePtr & NewChild)
```

Передаёт управление SetChildAt с аргументами 0, NewChild. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает SetChildAt(0, NewChild)
```

<a id="sym-346621"></a>

## UE::UAF::FUAFModifierAnimNodeData::GetInterface

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFModifierAnimNodeData.h, строка 26 · prototype

```
void * UE::UAF::FUAFModifierAnimNodeData::GetInterface(FUAFAnimNodeDataInterfaceId Id)
```

[Разбор связанной реализации](symbols-0347.md#sym-346622)

<a id="sym-346622"></a>

## UE::UAF::FUAFModifierAnimNodeData::GetInterface

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFModifierAnimNodeData.h, строка 41 · function

```
void * UE::UAF::FUAFModifierAnimNodeData::GetInterface(FUAFAnimNodeDataInterfaceId Id)
```

AST · строки 41–49

```
43 Если (Child.IsValid())
45   Возвращает Child->GetInterface(Id)
48 Возвращает nullptr
```

<a id="sym-346623"></a>

## UE::UAF::FUAFTransitionNodeData::~FUAFTransitionNodeData

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFTransitionNodeData.h, строка 24 · prototype

```
UE::UAF::FUAFTransitionNodeData::~FUAFTransitionNodeData()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-346624"></a>

## UE::UAF::FUAFTransitionNodeData::CreateInstance

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodeCore/UAFTransitionNodeData.h, строка 26 · prototype

```
UE_API FUAFAnimNodePtr UE::UAF::FUAFTransitionNodeData::CreateInstance(FUAFAnimGraphUpdateContext & Context,FUAFAnimNodePtr Source,FUAFAnimNodePtr Target) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346252)

<a id="sym-346625"></a>

## UE::UAF::IUAFAnimNodeDataHasAsset::~IUAFAnimNodeDataHasAsset

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/IUAFAnimNodeDataHasAsset.h, строка 14 · prototype

```
UE::UAF::IUAFAnimNodeDataHasAsset::~IUAFAnimNodeDataHasAsset()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-346626"></a>

## UE::UAF::IUAFAnimNodeDataHasAsset::GetAsset

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/IUAFAnimNodeDataHasAsset.h, строка 15 · prototype

```
UObject * UE::UAF::IUAFAnimNodeDataHasAsset::GetAsset() const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-346627"></a>

## UE::UAF::IUAFAnimNodeTimeline::~IUAFAnimNodeTimeline

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/IUAFAnimNodeTimeline.h, строка 16 · prototype

```
UE::UAF::IUAFAnimNodeTimeline::~IUAFAnimNodeTimeline()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-346628"></a>

## UE::UAF::IUAFAnimNodeTimeline::GetCurrentTime

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/IUAFAnimNodeTimeline.h, строка 17 · prototype

```
float UE::UAF::IUAFAnimNodeTimeline::GetCurrentTime() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-346629"></a>

## UE::UAF::IUAFAnimNodeTimeline::GetLength

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/IUAFAnimNodeTimeline.h, строка 18 · prototype

```
float UE::UAF::IUAFAnimNodeTimeline::GetLength() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-346630"></a>

## UE::UAF::IUAFAnimNodeTimeline::IsLooping

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/IUAFAnimNodeTimeline.h, строка 19 · prototype

```
bool UE::UAF::IUAFAnimNodeTimeline::IsLooping() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-346631"></a>

## UE::UAF::IUAFAnimNodeTimeline::SetCurrentTime

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/IUAFAnimNodeTimeline.h, строка 20 · prototype

```
void UE::UAF::IUAFAnimNodeTimeline::SetCurrentTime(float CurrentTime)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-346632"></a>

## UE::UAF::IUAFAnimNodeTimeline::GetTimeAdvanceResult

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/IUAFAnimNodeTimeline.h, строка 21 · prototype

```
ETypeAdvanceAnim UE::UAF::IUAFAnimNodeTimeline::GetTimeAdvanceResult() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-346633"></a>

## UE::UAF::IUAFRootMotionProvider::~IUAFRootMotionProvider

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/IUAFRootMotionProvider.h, строка 16 · prototype

```
UE::UAF::IUAFRootMotionProvider::~IUAFRootMotionProvider()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-346634"></a>

## UE::UAF::IUAFRootMotionProvider::ExtractRootMotion

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/IUAFRootMotionProvider.h, строка 18 · prototype

```
FTransform UE::UAF::IUAFRootMotionProvider::ExtractRootMotion(float StartTime,float DeltaTime,bool AllowLooping) const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-346635"></a>

## UE::UAF::FUAFInputValueAnimOp::FUAFInputValueAnimOp

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/InputValueAnimNode.h, строка 36 · prototype

```
FUAFInputValueAnimOp UE::UAF::FUAFInputValueAnimOp::FUAFInputValueAnimOp()
```

Реализация для этой записи пока не установлена.

<a id="sym-346636"></a>

## UE::UAF::FUAFInputValueAnimOp::EvaluateValues

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/InputValueAnimNode.h, строка 38 · prototype

```
void UE::UAF::FUAFInputValueAnimOp::EvaluateValues(FUAFAnimOpValueEvaluator & Evaluator)
```

[Разбор связанной реализации](symbols-0347.md#sym-346256)

<a id="sym-346637"></a>

## UE::UAF::FUAFInputValueAnimOp::ConvertLODPoseToValueBundle

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/InputValueAnimNode.h, строка 49 · prototype

```
void UE::UAF::FUAFInputValueAnimOp::ConvertLODPoseToValueBundle(const FAnimNextGraphLODPose & InputPose,const TReferencePose<FDefaultAllocator,FDefaultSetAllocator> * TargetRefPose,FPoseValueBundleStack & OutValueBundle)
```

[Разбор связанной реализации](symbols-0347.md#sym-346253)

Комментарий исходника

```
Converts an FAnimNextGraphLODPose into a FValueBundleStack, with optional skeleton remapping.
```

<a id="sym-346638"></a>

## UE::UAF::FUAFInputValueAnimNodeData::CreateInstance

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/InputValueAnimNode.h, строка 67 · prototype

```
FUAFAnimNodePtr UE::UAF::FUAFInputValueAnimNodeData::CreateInstance(FUAFAnimGraphUpdateContext & Context) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346257)

<a id="sym-346639"></a>

## UE::UAF::FUAFInputValueAnimNode::FUAFInputValueAnimNode

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/InputValueAnimNode.h, строка 76 · prototype

```
UE::UAF::FUAFInputValueAnimNode::FUAFInputValueAnimNode(FUAFAnimGraphUpdateContext & Context,const FUAFInputValueAnimNodeData & InData)
```

[Разбор связанной реализации](symbols-0347.md#sym-346258)

<a id="sym-346640"></a>

## UE::UAF::FUAFInputValueAnimNode::GetInterface

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/InputValueAnimNode.h, строка 79 · function

```
void * UE::UAF::FUAFInputValueAnimNode::GetInterface(FUAFAnimNodeInterfaceId Id)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 79–79

```
79 Возвращает nullptr
```

<a id="sym-346641"></a>

## UE::UAF::FUAFInputValueAnimNode::PreUpdate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/InputValueAnimNode.h, строка 80 · prototype

```
void UE::UAF::FUAFInputValueAnimNode::PreUpdate(FUAFAnimGraphUpdateContext & GraphContext)
```

[Разбор связанной реализации](symbols-0347.md#sym-346259)

<a id="sym-346642"></a>

## UE::UAF::FUAFInputValueAnimNode::GetDebugName

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/InputValueAnimNode.h, строка 83 · prototype

```
FString UE::UAF::FUAFInputValueAnimNode::GetDebugName() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346261)

<a id="sym-346643"></a>

## UE::UAF::FUAFInputValueAnimNode::GetDebugStruct

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/InputValueAnimNode.h, строка 84 · prototype

```
UStruct * UE::UAF::FUAFInputValueAnimNode::GetDebugStruct() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346262)

<a id="sym-346644"></a>

## UE::UAF::FUAFApplyAdditiveData::CreateInstance

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFApplyAdditive.h, строка 40 · prototype

```
UE_API FUAFAnimNodePtr UE::UAF::FUAFApplyAdditiveData::CreateInstance(FUAFAnimGraphUpdateContext & Context) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346263)

<a id="sym-346645"></a>

## UE::UAF::FUAFApplyAdditiveNode::FUAFApplyAdditiveNode

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFApplyAdditive.h, строка 47 · prototype

```
UE_API UE::UAF::FUAFApplyAdditiveNode::FUAFApplyAdditiveNode(FUAFAnimGraphUpdateContext & Context,const FUAFApplyAdditiveData & InData)
```

[Разбор связанной реализации](symbols-0347.md#sym-346264)

<a id="sym-346646"></a>

## UE::UAF::FUAFApplyAdditiveNode::PreUpdate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFApplyAdditive.h, строка 50 · prototype

```
UE_API void UE::UAF::FUAFApplyAdditiveNode::PreUpdate(FUAFAnimGraphUpdateContext & GraphContext)
```

[Разбор связанной реализации](symbols-0347.md#sym-346265)

Комментарий исходника

```
FUAFAnimNode impl
```

<a id="sym-346647"></a>

## UE::UAF::FUAFApplyAdditiveNode::GetInterface

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFApplyAdditive.h, строка 51 · prototype

```
UE_API void * UE::UAF::FUAFApplyAdditiveNode::GetInterface(FUAFAnimNodeInterfaceId Id)
```

[Разбор связанной реализации](symbols-0347.md#sym-346266)

<a id="sym-346648"></a>

## UE::UAF::FUAFApplyAdditiveNode::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFApplyAdditive.h, строка 52 · prototype

```
UE_API void UE::UAF::FUAFApplyAdditiveNode::AddReferencedObjects(FUAFAnimNode * This,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0347.md#sym-346267)

<a id="sym-346649"></a>

## UE::UAF::FUAFApplyAdditiveNode::GetDebugName

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFApplyAdditive.h, строка 55 · prototype

```
UE_API FString UE::UAF::FUAFApplyAdditiveNode::GetDebugName() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346268)

<a id="sym-346650"></a>

## UE::UAF::FUAFApplyAdditiveNode::GetDebugStruct

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFApplyAdditive.h, строка 56 · prototype

```
UE_API UStruct * UE::UAF::FUAFApplyAdditiveNode::GetDebugStruct() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346269)

<a id="sym-346651"></a>

## UE::UAF::FUAFBlendByBoolNodeData::CreateInstance

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFBlendByBoolNode.h, строка 55 · prototype

```
UE_API FUAFAnimNodePtr UE::UAF::FUAFBlendByBoolNodeData::CreateInstance(FUAFAnimGraphUpdateContext & Context) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346274)

Комментарий исходника

```
FUAFAnimNodeData impl
```

<a id="sym-346652"></a>

## UE::UAF::FUAFBlendByBoolNode::FUAFBlendByBoolNode

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFBlendByBoolNode.h, строка 61 · prototype

```
UE_API UE::UAF::FUAFBlendByBoolNode::FUAFBlendByBoolNode(FUAFAnimGraphUpdateContext & Context,const FUAFBlendByBoolNodeData * InData)
```

[Разбор связанной реализации](symbols-0347.md#sym-346270)

<a id="sym-346653"></a>

## UE::UAF::FUAFBlendByBoolNode::PreUpdate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFBlendByBoolNode.h, строка 64 · prototype

```
UE_API void UE::UAF::FUAFBlendByBoolNode::PreUpdate(FUAFAnimGraphUpdateContext & GraphContext)
```

[Разбор связанной реализации](symbols-0347.md#sym-346271)

Комментарий исходника

```
FUAFAnimNode impl
```

<a id="sym-346654"></a>

## UE::UAF::FUAFBlendByBoolNode::GetDebugName

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFBlendByBoolNode.h, строка 67 · prototype

```
UE_API FString UE::UAF::FUAFBlendByBoolNode::GetDebugName() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346272)

<a id="sym-346655"></a>

## UE::UAF::FUAFBlendByBoolNode::GetDebugStruct

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFBlendByBoolNode.h, строка 68 · prototype

```
UE_API UStruct * UE::UAF::FUAFBlendByBoolNode::GetDebugStruct() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346273)

<a id="sym-346656"></a>

## UE::UAF::FUAFBlendProfileTransitionData::CreateInstance

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFBlendProfileTransition.h, строка 26 · prototype

```
FUAFAnimNodePtr UE::UAF::FUAFBlendProfileTransitionData::CreateInstance(FUAFAnimGraphUpdateContext & Context,FUAFAnimNodePtr Source,FUAFAnimNodePtr Target) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346275)

Комментарий исходника

```
FUAFTransitionNodeData impl
```

<a id="sym-346657"></a>

## UE::UAF::FUAFBlendProfileTransition::FUAFBlendProfileTransition

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFBlendProfileTransition.h, строка 32 · prototype

```
UE::UAF::FUAFBlendProfileTransition::FUAFBlendProfileTransition()
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-346658"></a>

## UE::UAF::FUAFBlendProfileTransition::FUAFBlendProfileTransition

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFBlendProfileTransition.h, строка 33 · prototype

```
UE_API UE::UAF::FUAFBlendProfileTransition::FUAFBlendProfileTransition(FUAFAnimGraphUpdateContext & Context,FUAFAnimNodePtr InSource,FUAFAnimNodePtr InTarget,TNonNullPtr<UUAFBlendProfile> InBlendProfile,float InBaseDuration,EAlphaBlendOption InBlendOption)
```

[Разбор связанной реализации](symbols-0347.md#sym-346276)

<a id="sym-346659"></a>

## UE::UAF::FUAFBlendProfileTransition::PreUpdate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFBlendProfileTransition.h, строка 42 · prototype

```
UE_API void UE::UAF::FUAFBlendProfileTransition::PreUpdate(FUAFAnimGraphUpdateContext & GraphContext)
```

[Разбор связанной реализации](symbols-0347.md#sym-346277)

Комментарий исходника

```
FUAFAnimNode impl
```

<a id="sym-346660"></a>

## UE::UAF::FUAFBlendProfileTransition::GetDebugName

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFBlendProfileTransition.h, строка 45 · prototype

```
UE_API FString UE::UAF::FUAFBlendProfileTransition::GetDebugName() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346278)

<a id="sym-346661"></a>

## UE::UAF::FUAFBlendProfileTransition::GetDebugStruct

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFBlendProfileTransition.h, строка 46 · prototype

```
UE_API UStruct * UE::UAF::FUAFBlendProfileTransition::GetDebugStruct() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346279)

<a id="sym-346662"></a>

## UE::UAF::FUAFBlendStack::FUAFBlendStack

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFBlendStack.h, строка 27 · prototype

```
UE::UAF::FUAFBlendStack::FUAFBlendStack(FUAFAnimGraphUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0347.md#sym-346280)

<a id="sym-346663"></a>

## UE::UAF::FUAFBlendStack::PreUpdate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFBlendStack.h, строка 30 · prototype

```
void UE::UAF::FUAFBlendStack::PreUpdate(FUAFAnimGraphUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0347.md#sym-346281)

Комментарий исходника

```
FAnimNode
```

<a id="sym-346664"></a>

## UE::UAF::FUAFBlendStack::GetInterface

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFBlendStack.h, строка 31 · prototype

```
void * UE::UAF::FUAFBlendStack::GetInterface(FUAFAnimNodeInterfaceId Id)
```

[Разбор связанной реализации](symbols-0347.md#sym-346287)

<a id="sym-346665"></a>

## UE::UAF::FUAFBlendStack::NotifyTransitionComplete

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFBlendStack.h, строка 34 · prototype

```
void UE::UAF::FUAFBlendStack::NotifyTransitionComplete(const IUAFTransitionNode & TransitionNode)
```

[Разбор связанной реализации](symbols-0347.md#sym-346288)

Комментарий исходника

```
IUAFTransitionContainerNode interface
```

<a id="sym-346666"></a>

## UE::UAF::FUAFBlendStack::TransitionTo

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFBlendStack.h, строка 37 · prototype

```
void UE::UAF::FUAFBlendStack::TransitionTo(FUAFAnimGraphUpdateContext & Context,FUAFAnimNode * TargetNodeData,const FUAFTransitionNodeData * TransitionData=nullptr)
```

[Разбор связанной реализации](symbols-0347.md#sym-346283)

Комментарий исходника

```
Trigger blend to new node instance
```

<a id="sym-346667"></a>

## UE::UAF::FUAFBlendStack::HasValidChild

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFBlendStack.h, строка 40 · prototype

```
bool UE::UAF::FUAFBlendStack::HasValidChild() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346675)

Комментарий исходника

```
returns true if the BlendStack has a valid child node
```

<a id="sym-346668"></a>

## UE::UAF::FUAFBlendStack::GetDebugName

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFBlendStack.h, строка 43 · prototype

```
FString UE::UAF::FUAFBlendStack::GetDebugName() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346284)

<a id="sym-346669"></a>

## UE::UAF::FUAFBlendStack::GetDebugStruct

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFBlendStack.h, строка 44 · prototype

```
UStruct * UE::UAF::FUAFBlendStack::GetDebugStruct() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346285)

<a id="sym-346670"></a>

## UE::UAF::FUAFBlendStack::GetChild

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFBlendStack.h, строка 48 · prototype

```
const FUAFAnimNodePtr & UE::UAF::FUAFBlendStack::GetChild() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346676)

<a id="sym-346671"></a>

## UE::UAF::FUAFBlendStack::ReleaseChild

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFBlendStack.h, строка 49 · prototype

```
FUAFAnimNodePtr UE::UAF::FUAFBlendStack::ReleaseChild()
```

[Разбор связанной реализации](symbols-0347.md#sym-346677)

<a id="sym-346672"></a>

## UE::UAF::FUAFBlendStack::SetChild

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFBlendStack.h, строка 50 · prototype

```
void UE::UAF::FUAFBlendStack::SetChild(const FUAFAnimNodePtr & NewChild)
```

[Разбор связанной реализации](symbols-0347.md#sym-346678)

<a id="sym-346673"></a>

## UE::UAF::FUAFBlendStack::ValidateSingleChild

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFBlendStack.h, строка 53 · prototype

```
void UE::UAF::FUAFBlendStack::ValidateSingleChild()
```

[Разбор связанной реализации](symbols-0347.md#sym-346286)

Комментарий исходника

```
if there is no valid child, add a Reference Pose Op, if there is a valid child clear Op
```

<a id="sym-346674"></a>

## UE::UAF::FUAFBlendStack::PruneTransitions

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFBlendStack.h, строка 57 · prototype

```
void UE::UAF::FUAFBlendStack::PruneTransitions()
```

[Разбор связанной реализации](symbols-0347.md#sym-346282)

Комментарий исходника

```
if the contained blend finished last update, replace it with it's target node
```

<a id="sym-346675"></a>

## UE::UAF::FUAFBlendStack::HasValidChild

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFBlendStack.h, строка 69 · function

```
bool UE::UAF::FUAFBlendStack::HasValidChild() const
```

AST · строки 69–72

```
71 Возвращает GetFirstChild() != nullptr
```

<a id="sym-346676"></a>

## UE::UAF::FUAFBlendStack::GetChild

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFBlendStack.h, строка 74 · function

```
const FUAFAnimNodePtr & UE::UAF::FUAFBlendStack::GetChild() const
```

Возвращает результат GetFirstChild без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 74–77

```
76 Возвращает GetFirstChild()
```

<a id="sym-346677"></a>

## UE::UAF::FUAFBlendStack::ReleaseChild

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFBlendStack.h, строка 79 · function

```
FUAFAnimNodePtr UE::UAF::FUAFBlendStack::ReleaseChild()
```

AST · строки 79–84

```
81 Объявляет — FUAFAnimNodePtr Child = GetFirstChild();
82 Вызывает SetChildAt(0, nullptr)
83 Возвращает Child
```

<a id="sym-346678"></a>

## UE::UAF::FUAFBlendStack::SetChild

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFBlendStack.h, строка 86 · function

```
void UE::UAF::FUAFBlendStack::SetChild(const FUAFAnimNodePtr & NewChild)
```

AST · строки 86–90

```
88 Вызывает ensure(!GetChild().IsValid())
89 Вызывает SetChildAt(0, NewChild)
```

<a id="sym-346679"></a>

## UE::UAF::FUAFMakeDynamicAdditiveData::CreateInstance

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFMakeDynamicAdditive.h, строка 36 · prototype

```
UE_API FUAFAnimNodePtr UE::UAF::FUAFMakeDynamicAdditiveData::CreateInstance(FUAFAnimGraphUpdateContext & Context) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346289)

<a id="sym-346680"></a>

## UE::UAF::FUAFMakeDynamicAdditiveNode::FUAFMakeDynamicAdditiveNode

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFMakeDynamicAdditive.h, строка 42 · prototype

```
UE_API UE::UAF::FUAFMakeDynamicAdditiveNode::FUAFMakeDynamicAdditiveNode(FUAFAnimGraphUpdateContext & Context,const FUAFMakeDynamicAdditiveData & InData)
```

[Разбор связанной реализации](symbols-0347.md#sym-346290)

<a id="sym-346681"></a>

## UE::UAF::FUAFMakeDynamicAdditiveNode::PreUpdate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFMakeDynamicAdditive.h, строка 45 · prototype

```
UE_API void UE::UAF::FUAFMakeDynamicAdditiveNode::PreUpdate(FUAFAnimGraphUpdateContext & GraphContext)
```

[Разбор связанной реализации](symbols-0347.md#sym-346291)

Комментарий исходника

```
FUAFAnimNode impl
```

<a id="sym-346682"></a>

## UE::UAF::FUAFMakeDynamicAdditiveNode::GetInterface

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFMakeDynamicAdditive.h, строка 46 · prototype

```
UE_API void * UE::UAF::FUAFMakeDynamicAdditiveNode::GetInterface(FUAFAnimNodeInterfaceId Id)
```

[Разбор связанной реализации](symbols-0347.md#sym-346292)

<a id="sym-346683"></a>

## UE::UAF::FUAFMakeDynamicAdditiveNode::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFMakeDynamicAdditive.h, строка 47 · prototype

```
UE_API void UE::UAF::FUAFMakeDynamicAdditiveNode::AddReferencedObjects(FUAFAnimNode * This,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0347.md#sym-346293)

<a id="sym-346684"></a>

## UE::UAF::FUAFMakeDynamicAdditiveNode::GetDebugName

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFMakeDynamicAdditive.h, строка 50 · prototype

```
UE_API FString UE::UAF::FUAFMakeDynamicAdditiveNode::GetDebugName() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346294)

<a id="sym-346685"></a>

## UE::UAF::FUAFMakeDynamicAdditiveNode::GetDebugStruct

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFMakeDynamicAdditive.h, строка 51 · prototype

```
UE_API UStruct * UE::UAF::FUAFMakeDynamicAdditiveNode::GetDebugStruct() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346295)

<a id="sym-346686"></a>

## UE::UAF::FUAFNullPoseNode::FUAFNullPoseNode

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFNullPoseNode.h, строка 19 · prototype

```
UE_API UE::UAF::FUAFNullPoseNode::FUAFNullPoseNode(FUAFAnimGraphUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0347.md#sym-346296)

<a id="sym-346687"></a>

## UE::UAF::FUAFNullPoseNode::GetInterface

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFNullPoseNode.h, строка 21 · function

```
void * UE::UAF::FUAFNullPoseNode::GetInterface(FUAFAnimNodeInterfaceId Id)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 21–24

```
23 Возвращает nullptr
```

<a id="sym-346688"></a>

## UE::UAF::FUAFNullPoseNode::GetDebugName

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFNullPoseNode.h, строка 27 · prototype

```
UE_API FString UE::UAF::FUAFNullPoseNode::GetDebugName() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346297)

<a id="sym-346689"></a>

## UE::UAF::FUAFNullPoseNode::GetDebugStruct

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFNullPoseNode.h, строка 28 · prototype

```
UE_API UStruct * UE::UAF::FUAFNullPoseNode::GetDebugStruct() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346298)

<a id="sym-346690"></a>

## UE::UAF::FUAFOffsetRootBoneNodeData::CreateInstance

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFOffsetRootBoneNode.h, строка 101 · prototype

```
FUAFAnimNodePtr UE::UAF::FUAFOffsetRootBoneNodeData::CreateInstance(FUAFAnimGraphUpdateContext & Context) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346299)

<a id="sym-346691"></a>

## UE::UAF::FUAFOffsetRootBoneNode::FUAFOffsetRootBoneNode

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFOffsetRootBoneNode.h, строка 107 · prototype

```
UE_API UE::UAF::FUAFOffsetRootBoneNode::FUAFOffsetRootBoneNode(FUAFAnimGraphUpdateContext & Context,const FUAFOffsetRootBoneNodeData & InData)
```

[Разбор связанной реализации](symbols-0347.md#sym-346300)

<a id="sym-346692"></a>

## UE::UAF::FUAFOffsetRootBoneNode::GetDebugName

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFOffsetRootBoneNode.h, строка 110 · prototype

```
FString UE::UAF::FUAFOffsetRootBoneNode::GetDebugName() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346301)

<a id="sym-346693"></a>

## UE::UAF::FUAFOffsetRootBoneNode::GetDebugStruct

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFOffsetRootBoneNode.h, строка 111 · prototype

```
UStruct * UE::UAF::FUAFOffsetRootBoneNode::GetDebugStruct() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346302)

<a id="sym-346694"></a>

## UE::UAF::FUAFOffsetRootBoneNode::PreUpdate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFOffsetRootBoneNode.h, строка 115 · prototype

```
void UE::UAF::FUAFOffsetRootBoneNode::PreUpdate(FUAFAnimGraphUpdateContext & GraphContext)
```

[Разбор связанной реализации](symbols-0347.md#sym-346303)

<a id="sym-346695"></a>

## UE::UAF::FUAFScalePlayRateData::CreateInstance

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFScalePlayRate.h, строка 26 · prototype

```
UE_API FUAFAnimNodePtr UE::UAF::FUAFScalePlayRateData::CreateInstance(FUAFAnimGraphUpdateContext & Context) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346310)

Комментарий исходника

```
FUAFAnimNodeData impl
```

<a id="sym-346696"></a>

## UE::UAF::FUAFScalePlayRate::FUAFScalePlayRate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFScalePlayRate.h, строка 32 · prototype

```
UE_API UE::UAF::FUAFScalePlayRate::FUAFScalePlayRate(FUAFAnimGraphUpdateContext & Context,const FUAFScalePlayRateData & InData)
```

[Разбор связанной реализации](symbols-0347.md#sym-346304)

<a id="sym-346697"></a>

## UE::UAF::FUAFScalePlayRate::SetPlayRate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFScalePlayRate.h, строка 36 · prototype

```
UE_API void UE::UAF::FUAFScalePlayRate::SetPlayRate(float PlayRate)
```

[Разбор связанной реализации](symbols-0347.md#sym-346305)

Комментарий исходника

```
Sets the play rate
This clears any existing bindings
```

<a id="sym-346698"></a>

## UE::UAF::FUAFScalePlayRate::PreUpdate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFScalePlayRate.h, строка 39 · prototype

```
UE_API void UE::UAF::FUAFScalePlayRate::PreUpdate(FUAFAnimGraphUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0347.md#sym-346306)

Комментарий исходника

```
FUAFAnimNode impl
```

<a id="sym-346699"></a>

## UE::UAF::FUAFScalePlayRate::PostUpdate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFScalePlayRate.h, строка 40 · prototype

```
UE_API void UE::UAF::FUAFScalePlayRate::PostUpdate(FUAFAnimGraphUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0347.md#sym-346307)

<a id="sym-346700"></a>

## UE::UAF::FUAFScalePlayRate::GetDebugName

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFScalePlayRate.h, строка 43 · prototype

```
FString UE::UAF::FUAFScalePlayRate::GetDebugName() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346308)

<a id="sym-346701"></a>

## UE::UAF::FUAFScalePlayRate::GetDebugStruct

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFScalePlayRate.h, строка 44 · prototype

```
UStruct * UE::UAF::FUAFScalePlayRate::GetDebugStruct() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346309)

<a id="sym-346702"></a>

## UE::UAF::FUAFSequencePlayerData::CreateInstance

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFSequencePlayer.h, строка 41 · prototype

```
UE_API FUAFAnimNodePtr UE::UAF::FUAFSequencePlayerData::CreateInstance(FUAFAnimGraphUpdateContext & Context) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346325)

Комментарий исходника

```
FUAFAnimNodeData impl
```

<a id="sym-346703"></a>

## UE::UAF::FUAFSequencePlayerData::GetInterface

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFSequencePlayer.h, строка 42 · prototype

```
UE_API void * UE::UAF::FUAFSequencePlayerData::GetInterface(FUAFAnimNodeDataInterfaceId Id)
```

[Разбор связанной реализации](symbols-0347.md#sym-346326)

<a id="sym-346704"></a>

## UE::UAF::FUAFSequencePlayerData::GetAsset

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFSequencePlayer.h, строка 45 · function

```
UE_API UObject * UE::UAF::FUAFSequencePlayerData::GetAsset() const
```

AST · строки 45–45

```
45 Возвращает Sequence
```

<a id="sym-346705"></a>

## UE::UAF::FUAFSequencePlayer::FUAFSequencePlayer

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFSequencePlayer.h, строка 51 · prototype

```
UE_API UE::UAF::FUAFSequencePlayer::FUAFSequencePlayer(FUAFAnimGraphUpdateContext & Context,const FUAFSequencePlayerData * InData)
```

[Разбор связанной реализации](symbols-0347.md#sym-346312)

<a id="sym-346706"></a>

## UE::UAF::FUAFSequencePlayer::FUAFSequencePlayer

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFSequencePlayer.h, строка 52 · prototype

```
UE_API UE::UAF::FUAFSequencePlayer::FUAFSequencePlayer(FUAFAnimGraphUpdateContext & Context,const UAnimSequence * Sequence,EAnimAssetLoopMode LoopMode=EAnimAssetLoopMode::Auto)
```

[Разбор связанной реализации](symbols-0347.md#sym-346313)

<a id="sym-346707"></a>

## UE::UAF::FUAFSequencePlayer::PreUpdate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFSequencePlayer.h, строка 55 · prototype

```
UE_API void UE::UAF::FUAFSequencePlayer::PreUpdate(FUAFAnimGraphUpdateContext & GraphContext)
```

[Разбор связанной реализации](symbols-0347.md#sym-346314)

Комментарий исходника

```
FUAFAnimNode impl
```

<a id="sym-346708"></a>

## UE::UAF::FUAFSequencePlayer::GetInterface

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFSequencePlayer.h, строка 56 · prototype

```
UE_API void * UE::UAF::FUAFSequencePlayer::GetInterface(FUAFAnimNodeInterfaceId Id)
```

[Разбор связанной реализации](symbols-0347.md#sym-346315)

<a id="sym-346709"></a>

## UE::UAF::FUAFSequencePlayer::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFSequencePlayer.h, строка 57 · prototype

```
UE_API void UE::UAF::FUAFSequencePlayer::AddReferencedObjects(FUAFAnimNode * This,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0347.md#sym-346316)

<a id="sym-346710"></a>

## UE::UAF::FUAFSequencePlayer::GetDebugName

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFSequencePlayer.h, строка 60 · prototype

```
UE_API FString UE::UAF::FUAFSequencePlayer::GetDebugName() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346317)

<a id="sym-346711"></a>

## UE::UAF::FUAFSequencePlayer::GetDebugStruct

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFSequencePlayer.h, строка 61 · prototype

```
UE_API UStruct * UE::UAF::FUAFSequencePlayer::GetDebugStruct() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346318)

<a id="sym-346712"></a>

## UE::UAF::FUAFSequencePlayer::GetCurrentTime

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFSequencePlayer.h, строка 65 · prototype

```
UE_API float UE::UAF::FUAFSequencePlayer::GetCurrentTime() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346323)

Комментарий исходника

```
IUAFAnimNodeTimeline
```

<a id="sym-346713"></a>

## UE::UAF::FUAFSequencePlayer::SetCurrentTime

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFSequencePlayer.h, строка 66 · prototype

```
UE_API void UE::UAF::FUAFSequencePlayer::SetCurrentTime(float InCurrentTime)
```

[Разбор связанной реализации](symbols-0347.md#sym-346319)

<a id="sym-346714"></a>

## UE::UAF::FUAFSequencePlayer::IsLooping

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFSequencePlayer.h, строка 67 · prototype

```
UE_API bool UE::UAF::FUAFSequencePlayer::IsLooping() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346322)

<a id="sym-346715"></a>

## UE::UAF::FUAFSequencePlayer::GetLength

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFSequencePlayer.h, строка 68 · prototype

```
UE_API float UE::UAF::FUAFSequencePlayer::GetLength() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346324)

<a id="sym-346716"></a>

## UE::UAF::FUAFSequencePlayer::GetTimeAdvanceResult

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFSequencePlayer.h, строка 69 · prototype

```
UE_API ETypeAdvanceAnim UE::UAF::FUAFSequencePlayer::GetTimeAdvanceResult() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346320)

<a id="sym-346717"></a>

## UE::UAF::FUAFSequencePlayer::ExtractRootMotion

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFSequencePlayer.h, строка 72 · prototype

```
UE_API FTransform UE::UAF::FUAFSequencePlayer::ExtractRootMotion(float StartTime,float DeltaTime,bool AllowLooping) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346321)

Комментарий исходника

```
IUAFRootMotionProvider
```

<a id="sym-346718"></a>

## UE::UAF::FUAFSimpleTransitionData::CreateInstance

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFSimpleTransition.h, строка 37 · prototype

```
FUAFAnimNodePtr UE::UAF::FUAFSimpleTransitionData::CreateInstance(FUAFAnimGraphUpdateContext & Context,FUAFAnimNodePtr Source,FUAFAnimNodePtr Target) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346327)

Комментарий исходника

```
FUAFTransitionNodeData impl
```

<a id="sym-346719"></a>

## UE::UAF::FUAFSimpleTransition::FUAFSimpleTransition

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFSimpleTransition.h, строка 48 · prototype

```
UE_API UE::UAF::FUAFSimpleTransition::FUAFSimpleTransition(FUAFAnimGraphUpdateContext & Context,FUAFAnimNodePtr InSource,FUAFAnimNodePtr InTarget,float InDuration,EAlphaBlendOption InBlendOption)
```

[Разбор связанной реализации](symbols-0347.md#sym-346328)

<a id="sym-346720"></a>

## UE::UAF::FUAFSimpleTransition::PreUpdate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFSimpleTransition.h, строка 51 · prototype

```
UE_API void UE::UAF::FUAFSimpleTransition::PreUpdate(FUAFAnimGraphUpdateContext & GraphContext)
```

[Разбор связанной реализации](symbols-0347.md#sym-346329)

Комментарий исходника

```
FUAFAnimNode impl
```

<a id="sym-346721"></a>

## UE::UAF::FUAFSimpleTransition::GetDebugName

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFSimpleTransition.h, строка 54 · prototype

```
UE_API FString UE::UAF::FUAFSimpleTransition::GetDebugName() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346330)

<a id="sym-346722"></a>

## UE::UAF::FUAFSimpleTransition::GetDebugStruct

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFSimpleTransition.h, строка 55 · prototype

```
UE_API UStruct * UE::UAF::FUAFSimpleTransition::GetDebugStruct() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346331)

<a id="sym-346723"></a>

## UE::UAF::FUAFSteeringNodeData::CreateInstance

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFSteeringNode.h, строка 59 · prototype

```
FUAFAnimNodePtr UE::UAF::FUAFSteeringNodeData::CreateInstance(FUAFAnimGraphUpdateContext & Context) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346332)

Комментарий исходника

```
FUAFTransitionNodeData impl
```

<a id="sym-346724"></a>

## UE::UAF::FUAFSteeringNode::FUAFSteeringNode

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFSteeringNode.h, строка 65 · prototype

```
UE_API UE::UAF::FUAFSteeringNode::FUAFSteeringNode(FUAFAnimGraphUpdateContext & Context,const FUAFSteeringNodeData & InData)
```

[Разбор связанной реализации](symbols-0347.md#sym-346333)

<a id="sym-346725"></a>

## UE::UAF::FUAFSteeringNode::GetDebugName

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFSteeringNode.h, строка 68 · prototype

```
FString UE::UAF::FUAFSteeringNode::GetDebugName() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346334)

<a id="sym-346726"></a>

## UE::UAF::FUAFSteeringNode::GetDebugStruct

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFSteeringNode.h, строка 69 · prototype

```
UStruct * UE::UAF::FUAFSteeringNode::GetDebugStruct() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346335)

<a id="sym-346727"></a>

## UE::UAF::FUAFSteeringNode::PreUpdate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFSteeringNode.h, строка 73 · prototype

```
void UE::UAF::FUAFSteeringNode::PreUpdate(FUAFAnimGraphUpdateContext & GraphContext)
```

[Разбор связанной реализации](symbols-0347.md#sym-346336)

<a id="sym-346728"></a>

## UE::UAF::FUAFSteeringNode::PostUpdate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFSteeringNode.h, строка 74 · prototype

```
void UE::UAF::FUAFSteeringNode::PostUpdate(FUAFAnimGraphUpdateContext & GraphContext)
```

[Разбор связанной реализации](symbols-0347.md#sym-346337)

<a id="sym-346729"></a>

## UE::UAF::FUAFTimedTransition::FUAFTimedTransition

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFTimedTransition.h, строка 21 · prototype

```
UE_API UE::UAF::FUAFTimedTransition::FUAFTimedTransition(FUAFAnimGraphUpdateContext & Context,FUAFAnimNodePtr InSource,FUAFAnimNodePtr InTarget,float InDuration,EAlphaBlendOption InBlendOption)
```

[Разбор связанной реализации](symbols-0347.md#sym-346338)

<a id="sym-346730"></a>

## UE::UAF::FUAFTimedTransition::GetSource

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFTimedTransition.h, строка 24 · prototype

```
const FUAFAnimNodePtr & UE::UAF::FUAFTimedTransition::GetSource() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346740)

Комментарий исходника

```
ITransitionInstance impl
```

<a id="sym-346731"></a>

## UE::UAF::FUAFTimedTransition::GetTarget

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFTimedTransition.h, строка 25 · prototype

```
const FUAFAnimNodePtr & UE::UAF::FUAFTimedTransition::GetTarget() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346741)

<a id="sym-346732"></a>

## UE::UAF::FUAFTimedTransition::ReleaseSource

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFTimedTransition.h, строка 26 · prototype

```
UE_API FUAFAnimNodePtr UE::UAF::FUAFTimedTransition::ReleaseSource()
```

[Разбор связанной реализации](symbols-0347.md#sym-346340)

<a id="sym-346733"></a>

## UE::UAF::FUAFTimedTransition::ReleaseTarget

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFTimedTransition.h, строка 27 · prototype

```
UE_API FUAFAnimNodePtr UE::UAF::FUAFTimedTransition::ReleaseTarget()
```

[Разбор связанной реализации](symbols-0347.md#sym-346341)

<a id="sym-346734"></a>

## UE::UAF::FUAFTimedTransition::IsComplete

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFTimedTransition.h, строка 28 · prototype

```
bool UE::UAF::FUAFTimedTransition::IsComplete() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346742)

<a id="sym-346735"></a>

## UE::UAF::FUAFTimedTransition::NotifyTransitionComplete

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFTimedTransition.h, строка 31 · prototype

```
UE_API void UE::UAF::FUAFTimedTransition::NotifyTransitionComplete(const IUAFTransitionNode & TransitionNode)
```

[Разбор связанной реализации](symbols-0347.md#sym-346339)

Комментарий исходника

```
ITransitionContainer impl
```

<a id="sym-346736"></a>

## UE::UAF::FUAFTimedTransition::PreUpdate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFTimedTransition.h, строка 34 · prototype

```
UE_API void UE::UAF::FUAFTimedTransition::PreUpdate(FUAFAnimGraphUpdateContext & GraphContext)
```

[Разбор связанной реализации](symbols-0347.md#sym-346342)

Комментарий исходника

```
FUAFAnimNode impl
```

<a id="sym-346737"></a>

## UE::UAF::FUAFTimedTransition::GetInterface

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFTimedTransition.h, строка 35 · prototype

```
UE_API void * UE::UAF::FUAFTimedTransition::GetInterface(FUAFAnimNodeInterfaceId Id)
```

[Разбор связанной реализации](symbols-0347.md#sym-346343)

<a id="sym-346738"></a>

## UE::UAF::FUAFTimedTransition::GetDebugName

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFTimedTransition.h, строка 38 · prototype

```
UE_API FString UE::UAF::FUAFTimedTransition::GetDebugName() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346344)

<a id="sym-346739"></a>

## UE::UAF::FUAFTimedTransition::GetDebugStruct

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFTimedTransition.h, строка 39 · prototype

```
UE_API UStruct * UE::UAF::FUAFTimedTransition::GetDebugStruct() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346345)

<a id="sym-346740"></a>

## UE::UAF::FUAFTimedTransition::GetSource

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFTimedTransition.h, строка 56 · function

```
const FUAFAnimNodePtr & UE::UAF::FUAFTimedTransition::GetSource() const
```

Возвращает результат GetChildAt с аргументами SourceChildIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 56–59

```
58 Возвращает GetChildAt(SourceChildIndex)
```

<a id="sym-346741"></a>

## UE::UAF::FUAFTimedTransition::GetTarget

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFTimedTransition.h, строка 61 · function

```
const FUAFAnimNodePtr & UE::UAF::FUAFTimedTransition::GetTarget() const
```

Возвращает результат GetChildAt с аргументами TargetChildIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 61–64

```
63 Возвращает GetChildAt(TargetChildIndex)
```

<a id="sym-346742"></a>

## UE::UAF::FUAFTimedTransition::IsComplete

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimNodes/UAFTimedTransition.h, строка 66 · function

```
bool UE::UAF::FUAFTimedTransition::IsComplete() const
```

Результат определяет оператор <= для левого операнда TimeRemaining и правого операнда 0.0f.

AST · строки 66–69

```
68 Возвращает TimeRemaining <= 0.0f
```

<a id="sym-346743"></a>

## UE::UAF::FUAFAnimOp::FUAFAnimOp

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOp.h, строка 40 · prototype

```
UE::UAF::FUAFAnimOp::FUAFAnimOp(EForceInit)
```

[Разбор связанной реализации](symbols-0347.md#sym-346757)

Комментарий исходника

```
ForceInit constructor for TCppStructOps that creates an invalid AnimOp
```

<a id="sym-346744"></a>

## UE::UAF::FUAFAnimOp::~FUAFAnimOp

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOp.h, строка 41 · prototype

```
UE_API UE::UAF::FUAFAnimOp::~FUAFAnimOp()
```

[Разбор связанной реализации](symbols-0347.md#sym-346347)

<a id="sym-346745"></a>

## UE::UAF::FUAFAnimOp::GetStruct

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOp.h, строка 44 · prototype

```
const UScriptStruct * UE::UAF::FUAFAnimOp::GetStruct() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346758)

Комментарий исходника

```
Returns the derived type for the AnimOp
```

<a id="sym-346746"></a>

## UE::UAF::FUAFAnimOp::GetNumInputs

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOp.h, строка 47 · prototype

```
uint8 UE::UAF::FUAFAnimOp::GetNumInputs() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346759)

Комментарий исходника

```
Returns the number of inputs this AnimOp consumes
```

<a id="sym-346747"></a>

## UE::UAF::FUAFAnimOp::HasEvaluateValues

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOp.h, строка 50 · prototype

```
bool UE::UAF::FUAFAnimOp::HasEvaluateValues() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346760)

Комментарий исходника

```
Whether or not this op implements EvaluateValues(..)
```

<a id="sym-346748"></a>

## UE::UAF::FUAFAnimOp::HasEvaluateNotifies

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOp.h, строка 53 · prototype

```
bool UE::UAF::FUAFAnimOp::HasEvaluateNotifies() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346761)

Комментарий исходника

```
Whether or not this op implements EvaluateNotifies(..)
```

<a id="sym-346749"></a>

## UE::UAF::FUAFAnimOp::HasEvaluateSynchronization

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOp.h, строка 56 · prototype

```
bool UE::UAF::FUAFAnimOp::HasEvaluateSynchronization() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346762)

Комментарий исходника

```
Whether or not this op implements EvaluateSynchronization(..)
```

<a id="sym-346750"></a>

## UE::UAF::FUAFAnimOp::EvaluateValues

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOp.h, строка 60 · prototype

```
UE_API void UE::UAF::FUAFAnimOp::EvaluateValues(FUAFAnimOpValueEvaluator & Evaluator)
```

[Разбор связанной реализации](symbols-0347.md#sym-346348)

Комментарий исходника

```
Entry point for AnimOps that manipulate animated values
Values are evaluated first
```

<a id="sym-346751"></a>

## UE::UAF::FUAFAnimOp::EvaluateNotifies

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOp.h, строка 64 · prototype

```
UE_API void UE::UAF::FUAFAnimOp::EvaluateNotifies(FUAFAnimOpNotifyEvaluator & Evaluator)
```

[Разбор связанной реализации](symbols-0347.md#sym-346349)

Комментарий исходника

```
Entry point for AnimOps that manipulate notifies
Notifies are evaluated second
```

<a id="sym-346752"></a>

## UE::UAF::FUAFAnimOp::EvaluateSynchronization

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOp.h, строка 68 · prototype

```
UE_API void UE::UAF::FUAFAnimOp::EvaluateSynchronization(FUAFAnimOpSyncEvaluator & Evaluator)
```

[Разбор связанной реализации](symbols-0347.md#sym-346350)

Комментарий исходника

```
Entry point for AnimOps that manipulate synchronization contributors
Synchronization is evaluated third
```

<a id="sym-346753"></a>

## UE::UAF::FUAFAnimOp::GetDebugOwner

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOp.h, строка 72 · prototype

```
const FUAFAnimNode * UE::UAF::FUAFAnimOp::GetDebugOwner() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346764)

Комментарий исходника

```
Gets the debug owner for this AnimOp
Can be nullptr
```

<a id="sym-346754"></a>

## UE::UAF::FUAFAnimOp::SetDebugOwner

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOp.h, строка 75 · prototype

```
void UE::UAF::FUAFAnimOp::SetDebugOwner(const FUAFAnimNode * Owner)
```

[Разбор связанной реализации](symbols-0347.md#sym-346765)

Комментарий исходника

```
Sets the debug owner for this AnimOp
```

<a id="sym-346755"></a>

## UE::UAF::FUAFAnimOp::InitializeAs

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOp.h, строка 80 · prototype

```
void UE::UAF::FUAFAnimOp::InitializeAs()
```

[Разбор связанной реализации](symbols-0347.md#sym-346763)

Комментарий исходника

```
Initialization function should be called within the constructor of derived types
```

<a id="sym-346756"></a>

## UE::UAF::FUAFAnimOp::FUAFAnimOp

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOp.h, строка 82 · prototype

```
UE_API UE::UAF::FUAFAnimOp::FUAFAnimOp(uint8 NumInputs)
```

[Разбор связанной реализации](symbols-0347.md#sym-346346)

<a id="sym-346757"></a>

## UE::UAF::FUAFAnimOp::FUAFAnimOp

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOp.h, строка 112 · function

```
UE::UAF::FUAFAnimOp::FUAFAnimOp(EForceInit)
```

AST · строки 112–118

```
113 Инициализирует — : NumInputs(0)
115 Ветка препроцессора — #if DO_CHECK
116   Записывает в bIsInitialized значение true
```

<a id="sym-346758"></a>

## UE::UAF::FUAFAnimOp::GetStruct

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOp.h, строка 120 · function

```
const UScriptStruct * UE::UAF::FUAFAnimOp::GetStruct() const
```

Возвращает результат FUAFAnimOp::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает FUAFAnimOp::StaticStruct()
```

<a id="sym-346759"></a>

## UE::UAF::FUAFAnimOp::GetNumInputs

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOp.h, строка 125 · function

```
uint8 UE::UAF::FUAFAnimOp::GetNumInputs() const
```

AST · строки 125–128

```
127 Возвращает NumInputs
```

<a id="sym-346760"></a>

## UE::UAF::FUAFAnimOp::HasEvaluateValues

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOp.h, строка 130 · function

```
bool UE::UAF::FUAFAnimOp::HasEvaluateValues() const
```

AST · строки 130–133

```
132 Возвращает bHasEvaluateValues
```

<a id="sym-346761"></a>

## UE::UAF::FUAFAnimOp::HasEvaluateNotifies

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOp.h, строка 135 · function

```
bool UE::UAF::FUAFAnimOp::HasEvaluateNotifies() const
```

AST · строки 135–138

```
137 Возвращает bHasEvaluateNotifies
```

<a id="sym-346762"></a>

## UE::UAF::FUAFAnimOp::HasEvaluateSynchronization

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOp.h, строка 140 · function

```
bool UE::UAF::FUAFAnimOp::HasEvaluateSynchronization() const
```

AST · строки 140–143

```
142 Возвращает bHasEvaluateSynchronization
```

<a id="sym-346763"></a>

## UE::UAF::FUAFAnimOp::InitializeAs

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOp.h, строка 146 · function

```
void UE::UAF::FUAFAnimOp::InitializeAs()
```

AST · строки 146–155

```
148 Записывает в bHasEvaluateValues значение !std::is_same_v<decltype(&AnimOpType::EvaluateValues), decltype(&FUAFAnimOp::EvaluateValues)>
149 Записывает в bHasEvaluateNotifies значение !std::is_same_v<decltype(&AnimOpType::EvaluateNotifies), decltype(&FUAFAnimOp::EvaluateNotifies)>
150 Записывает в bHasEvaluateSynchronization значение !std::is_same_v<decltype(&AnimOpType::EvaluateSynchronization), decltype(&FUAFAnimOp::EvaluateSynchronization)>
152 Ветка препроцессора — #if DO_CHECK
153   Записывает в bIsInitialized значение true
```

<a id="sym-346764"></a>

## UE::UAF::FUAFAnimOp::GetDebugOwner

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOp.h, строка 157 · function

```
const FUAFAnimNode * UE::UAF::FUAFAnimOp::GetDebugOwner() const
```

AST · строки 157–164

```
159 Ветка препроцессора — #if UAF_ENABLE_DEBUG_ANIMOP_OWNER
160   Возвращает DebugOwner
161   Ветка препроцессора — #else
162     Возвращает nullptr
```

<a id="sym-346765"></a>

## UE::UAF::FUAFAnimOp::SetDebugOwner

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOp.h, строка 166 · function

```
void UE::UAF::FUAFAnimOp::SetDebugOwner(const FUAFAnimNode * Owner)
```

AST · строки 166–171

```
168 Ветка препроцессора — #if UAF_ENABLE_DEBUG_ANIMOP_OWNER
169   Записывает в DebugOwner значение Owner
```

<a id="sym-346766"></a>

## UE::UAF::FUAFAnimOpArrayView::FUAFAnimOpArrayView

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpArrayView.h, строка 20 · prototype

```
UE::UAF::FUAFAnimOpArrayView::FUAFAnimOpArrayView()
```

[Разбор связанной реализации](symbols-0347.md#sym-346775)

<a id="sym-346767"></a>

## UE::UAF::FUAFAnimOpArrayView::Make

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpArrayView.h, строка 23 · prototype

```
FUAFAnimOpArrayView UE::UAF::FUAFAnimOpArrayView::Make(FUAFAnimOp * (& AnimOps)[Count])
```

[Разбор связанной реализации](symbols-0347.md#sym-346776)

Комментарий исходника

```
Creates an array view from a C-style array
```

<a id="sym-346768"></a>

## UE::UAF::FUAFAnimOpArrayView::Make

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpArrayView.h, строка 24 · prototype

```
FUAFAnimOpArrayView UE::UAF::FUAFAnimOpArrayView::Make(FUAFAnimOp * (& AnimOps)[Count],int32 Num)
```

[Разбор связанной реализации](symbols-0347.md#sym-346777)

Комментарий исходника

```
Creates an array view from a C-style array
```

<a id="sym-346769"></a>

## UE::UAF::FUAFAnimOpArrayView::Make

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpArrayView.h, строка 27 · prototype

```
FUAFAnimOpArrayView UE::UAF::FUAFAnimOpArrayView::Make(const TArray<FUAFAnimOp *,AllocatorType> & AnimOps)
```

[Разбор связанной реализации](symbols-0347.md#sym-346778)

Комментарий исходника

```
Creates an array view from a TArray with any allocator
```

<a id="sym-346770"></a>

## UE::UAF::FUAFAnimOpArrayView::Make

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpArrayView.h, строка 28 · prototype

```
FUAFAnimOpArrayView UE::UAF::FUAFAnimOpArrayView::Make(const TArray<FUAFAnimOp *,AllocatorType> & AnimOps,int32 Num)
```

[Разбор связанной реализации](symbols-0347.md#sym-346779)

Комментарий исходника

```
Creates an array view from a TArray with any allocator
```

<a id="sym-346771"></a>

## UE::UAF::FUAFAnimOpArrayView::EvaluateValues

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpArrayView.h, строка 31 · prototype

```
UE_API void UE::UAF::FUAFAnimOpArrayView::EvaluateValues(FUAFAnimOpValueEvaluator & Evaluator)
```

[Разбор связанной реализации](symbols-0347.md#sym-346352)

Комментарий исходника

```
FUAFAnimOp impl
```

<a id="sym-346772"></a>

## UE::UAF::FUAFAnimOpArrayView::EvaluateNotifies

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpArrayView.h, строка 32 · prototype

```
UE_API void UE::UAF::FUAFAnimOpArrayView::EvaluateNotifies(FUAFAnimOpNotifyEvaluator & Evaluator)
```

[Разбор связанной реализации](symbols-0347.md#sym-346353)

<a id="sym-346773"></a>

## UE::UAF::FUAFAnimOpArrayView::EvaluateSynchronization

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpArrayView.h, строка 33 · prototype

```
UE_API void UE::UAF::FUAFAnimOpArrayView::EvaluateSynchronization(FUAFAnimOpSyncEvaluator & Evaluator)
```

[Разбор связанной реализации](symbols-0347.md#sym-346354)

<a id="sym-346774"></a>

## UE::UAF::FUAFAnimOpArrayView::GetAnimOps

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpArrayView.h, строка 37 · prototype

```
UE_API void UE::UAF::FUAFAnimOpArrayView::GetAnimOps(TAdderRef<const FUAFAnimOp * > OutAnimOps) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346351)

Комментарий исходника

```
FUAFAnimOpListBase impl
```

<a id="sym-346775"></a>

## UE::UAF::FUAFAnimOpArrayView::FUAFAnimOpArrayView

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpArrayView.h, строка 46 · function

```
UE::UAF::FUAFAnimOpArrayView::FUAFAnimOpArrayView()
```

AST · строки 46–50

```
47 Инициализирует — : FUAFAnimOpListBase()
49 Вызывает InitializeAs<FUAFAnimOpArrayView>()
```

<a id="sym-346776"></a>

## UE::UAF::FUAFAnimOpArrayView::Make

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpArrayView.h, строка 53 · function

```
FUAFAnimOpArrayView UE::UAF::FUAFAnimOpArrayView::Make(FUAFAnimOp * (& AnimOps)[Count])
```

AST · строки 53–58

```
55 Объявляет — FUAFAnimOpArrayView Result;
56 Записывает в Result.AnimOps значение MakeArrayView(AnimOps, Count)
57 Возвращает Result
```

<a id="sym-346777"></a>

## UE::UAF::FUAFAnimOpArrayView::Make

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpArrayView.h, строка 61 · function

```
FUAFAnimOpArrayView UE::UAF::FUAFAnimOpArrayView::Make(FUAFAnimOp * (& AnimOps)[Count],int32 Num)
```

AST · строки 61–68

```
63 Вызывает checkf(Num <= Count, TEXT("Cannot create a view that extends past the end of the input array."))
65 Объявляет — FUAFAnimOpArrayView Result;
66 Записывает в Result.AnimOps значение MakeArrayView(AnimOps, Num)
67 Возвращает Result
```

<a id="sym-346778"></a>

## UE::UAF::FUAFAnimOpArrayView::Make

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpArrayView.h, строка 71 · function

```
FUAFAnimOpArrayView UE::UAF::FUAFAnimOpArrayView::Make(const TArray<FUAFAnimOp *,AllocatorType> & AnimOps)
```

AST · строки 71–76

```
73 Объявляет — FUAFAnimOpArrayView Result;
74 Записывает в Result.AnimOps значение MakeArrayView(AnimOps)
75 Возвращает Result
```

<a id="sym-346779"></a>

## UE::UAF::FUAFAnimOpArrayView::Make

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpArrayView.h, строка 79 · function

```
FUAFAnimOpArrayView UE::UAF::FUAFAnimOpArrayView::Make(const TArray<FUAFAnimOp *,AllocatorType> & AnimOps,int32 Num)
```

AST · строки 79–86

```
81 Вызывает checkf(Num <= AnimOps.Num(), TEXT("Cannot create a view that extends past the end of the input array."))
83 Объявляет — FUAFAnimOpArrayView Result;
84 Записывает в Result.AnimOps значение MakeArrayView(AnimOps.GetData(), Num)
85 Возвращает Result
```

<a id="sym-346780"></a>

## UE::UAF::FUAFAnimOpEvaluator::UE_NONCOPYABLE

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpEvaluator.h, строка 20 · prototype

```
UE::UAF::FUAFAnimOpEvaluator::UE_NONCOPYABLE(FUAFAnimOpEvaluator)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-346781"></a>

## UE::UAF::FUAFAnimOpEvaluator::GetOrCreateStack

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpEvaluator.h, строка 24 · prototype

```
TUAFStack<ValueType> & UE::UAF::FUAFAnimOpEvaluator::GetOrCreateStack(const FUAFStackName & StackName)
```

[Разбор связанной реализации](symbols-0347.md#sym-346786)

Комментарий исходника

```
Returns a user defined stack and creates it if it doesn't exist yet
```

<a id="sym-346782"></a>

## UE::UAF::FUAFAnimOpEvaluator::FindStack

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpEvaluator.h, строка 28 · prototype

```
TUAFStack<ValueType> * UE::UAF::FUAFAnimOpEvaluator::FindStack(const FUAFStackName & StackName)
```

[Разбор связанной реализации](symbols-0347.md#sym-346787)

Комментарий исходника

```
Returns a pointer to a user defined stack, can be nullptr if it doesn't exist yet
```

<a id="sym-346783"></a>

## UE::UAF::FUAFAnimOpEvaluator::FindStack

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpEvaluator.h, строка 32 · prototype

```
const TUAFStack<ValueType> * UE::UAF::FUAFAnimOpEvaluator::FindStack(const FUAFStackName & StackName) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346788)

Комментарий исходника

```
Returns a pointer to a user defined stack, can be nullptr if it doesn't exist yet
```

<a id="sym-346784"></a>

## UE::UAF::FUAFAnimOpEvaluator::FUAFAnimOpEvaluator

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpEvaluator.h, строка 35 · prototype

```
UE_API UE::UAF::FUAFAnimOpEvaluator::FUAFAnimOpEvaluator()
```

[Разбор связанной реализации](symbols-0347.md#sym-346355)

<a id="sym-346785"></a>

## UE::UAF::FUAFAnimOpEvaluator::~FUAFAnimOpEvaluator

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpEvaluator.h, строка 36 · prototype

```
UE_API UE::UAF::FUAFAnimOpEvaluator::~FUAFAnimOpEvaluator()
```

[Разбор связанной реализации](symbols-0347.md#sym-346356)

<a id="sym-346786"></a>

## UE::UAF::FUAFAnimOpEvaluator::GetOrCreateStack

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpEvaluator.h, строка 47 · function

```
TUAFStack<ValueType> & UE::UAF::FUAFAnimOpEvaluator::GetOrCreateStack(const FUAFStackName & StackName)
```

Границы Ctags · строки 47–57

```
49 Если (TUniquePtr<FUAFStack>* Stack = UserDefinedStacks.FindByHash(StackName.GetNameHash(), StackName.GetName()))
51   Вызывает checkf(Stack->Get()->GetTypeID() == GetStackTypeID<ValueType>(), TEXT("Type mismatch! This stack is being queried with a different type than it was created with."))
52   Возвращает *static_cast<TUAFStack<ValueType>*>(Stack->Get())
55 Объявляет — TUniquePtr<FUAFStack> Stack = MakeUnique<FUAFStack>(TUAFStack<ValueType>(StackName));
56 Возвращает *static_cast<TUAFStack<ValueType>*>(UserDefinedStacks.AddByHash(StackName.GetNameHash(), StackName.GetName(), MoveTemp(Stack)).Get())
```

<a id="sym-346787"></a>

## UE::UAF::FUAFAnimOpEvaluator::FindStack

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpEvaluator.h, строка 60 · function

```
TUAFStack<ValueType> * UE::UAF::FUAFAnimOpEvaluator::FindStack(const FUAFStackName & StackName)
```

AST · строки 60–65

```
62 Объявляет — TUniquePtr<FUAFStack>* Stack = UserDefinedStacks.FindByHash(StackName.GetNameHash(), StackName.GetName());
63 Вызывает checkf(Stack == nullptr || Stack->Get()->GetTypeID() == GetStackTypeID<ValueType>(), TEXT("Type mismatch! This stack is being queried with a different type than it was created with."))
64 Возвращает static_cast<TUAFStack<ValueType>*>(Stack->Get())
```

<a id="sym-346788"></a>

## UE::UAF::FUAFAnimOpEvaluator::FindStack

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpEvaluator.h, строка 68 · function

```
const TUAFStack<ValueType> * UE::UAF::FUAFAnimOpEvaluator::FindStack(const FUAFStackName & StackName) const
```

AST · строки 68–73

```
70 Объявляет — const TUniquePtr<FUAFStack>* Stack = UserDefinedStacks.FindByHash(StackName.GetNameHash(), StackName.GetName());
71 Вызывает checkf(Stack == nullptr || Stack->Get()->GetTypeID() == GetStackTypeID<ValueType>(), TEXT("Type mismatch! This stack is being queried with a different type than it was created with."))
72 Возвращает static_cast<const TUAFStack<ValueType>*>(Stack->Get())
```

<a id="sym-346789"></a>

## UE::UAF::FUAFAnimOpListBase::FUAFAnimOpListBase

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpListBase.h, строка 25 · prototype

```
FUAFAnimOpListBase UE::UAF::FUAFAnimOpListBase::FUAFAnimOpListBase(EForceInit)
```

Комментарий исходника

```
ForceInit constructor for TCppStructOps that creates an invalid AnimOp
```

<a id="sym-346790"></a>

## UE::UAF::FUAFAnimOpListBase::GetAnimOps

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpListBase.h, строка 28 · prototype

```
void UE::UAF::FUAFAnimOpListBase::GetAnimOps(TAdderRef<const FUAFAnimOp * > OutAnimOps) const
```

Явное объявление · строки 28–28

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-346791"></a>

## UE::UAF::FUAFAnimOpListBase::FUAFAnimOpListBase

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpListBase.h, строка 31 · prototype

```
UE::UAF::FUAFAnimOpListBase::FUAFAnimOpListBase()
```

[Разбор связанной реализации](symbols-0347.md#sym-346793)

<a id="sym-346792"></a>

## UE::UAF::FUAFAnimOpListBase::FUAFAnimOpListBase

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpListBase.h, строка 37 · function

```
UE::UAF::FUAFAnimOpListBase::FUAFAnimOpListBase(EForceInit ForceInit)
```

AST · строки 37–40

```
38 Инициализирует — : FUAFAnimOp(ForceInit)
39 Пустое тело функции.
```

<a id="sym-346793"></a>

## UE::UAF::FUAFAnimOpListBase::FUAFAnimOpListBase

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpListBase.h, строка 42 · function

```
UE::UAF::FUAFAnimOpListBase::FUAFAnimOpListBase()
```

AST · строки 42–45

```
43 Инициализирует — : FUAFAnimOp(0)
44 Пустое тело функции.
```

<a id="sym-346794"></a>

## UE::UAF::FUAFAnimOpNotifyEvaluator::FUAFAnimOpNotifyEvaluator

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpNotifyEvaluator.h, строка 22 · prototype

```
UE_API UE::UAF::FUAFAnimOpNotifyEvaluator::FUAFAnimOpNotifyEvaluator()
```

[Разбор связанной реализации](symbols-0347.md#sym-346357)

<a id="sym-346795"></a>

## UE::UAF::FUAFAnimOpNotifyEvaluator::~FUAFAnimOpNotifyEvaluator

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpNotifyEvaluator.h, строка 23 · prototype

```
UE_API UE::UAF::FUAFAnimOpNotifyEvaluator::~FUAFAnimOpNotifyEvaluator()
```

[Разбор связанной реализации](symbols-0347.md#sym-346358)

<a id="sym-346796"></a>

## UE::UAF::FUAFAnimOpNotifyEvaluator::GetNotifies

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpNotifyEvaluator.h, строка 26 · prototype

```
TArray<FAnimNotifyEventReference> & UE::UAF::FUAFAnimOpNotifyEvaluator::GetNotifies()
```

[Разбор связанной реализации](symbols-0347.md#sym-346798)

Комментарий исходника

```
Returns the list of notifies currently being evaluated
```

<a id="sym-346797"></a>

## UE::UAF::FUAFAnimOpNotifyEvaluator::GetNotifies

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpNotifyEvaluator.h, строка 27 · prototype

```
const TArray<FAnimNotifyEventReference> & UE::UAF::FUAFAnimOpNotifyEvaluator::GetNotifies() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346799)

Комментарий исходника

```
Returns the list of notifies currently being evaluated
```

<a id="sym-346798"></a>

## UE::UAF::FUAFAnimOpNotifyEvaluator::GetNotifies

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpNotifyEvaluator.h, строка 37 · function

```
TArray<FAnimNotifyEventReference> & UE::UAF::FUAFAnimOpNotifyEvaluator::GetNotifies()
```

Границы Ctags · строки 37–40

```
39 Возвращает Notifies
```

<a id="sym-346799"></a>

## UE::UAF::FUAFAnimOpNotifyEvaluator::GetNotifies

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpNotifyEvaluator.h, строка 42 · function

```
const TArray<FAnimNotifyEventReference> & UE::UAF::FUAFAnimOpNotifyEvaluator::GetNotifies() const
```

Границы Ctags · строки 42–45

```
44 Возвращает Notifies
```

<a id="sym-346800"></a>

## UE::UAF::TUAFAnimOpTuple::TUAFAnimOpTuple

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpTuple.h, строка 20 · prototype

```
UE::UAF::TUAFAnimOpTuple::TUAFAnimOpTuple()
```

[Разбор связанной реализации](symbols-0347.md#sym-346807)

<a id="sym-346801"></a>

## UE::UAF::TUAFAnimOpTuple::Get

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpTuple.h, строка 23 · prototype

```
UE_REWRITE decltype(auto) UE::UAF::TUAFAnimOpTuple::Get()
```

Комментарий исходника

```
Returns the AnimOp with the specified index from the specified order
```

<a id="sym-346802"></a>

## UE::UAF::TUAFAnimOpTuple::Get

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpTuple.h, строка 24 · prototype

```
UE_REWRITE decltype(auto) UE::UAF::TUAFAnimOpTuple::Get() const
```

Комментарий исходника

```
Returns the AnimOp with the specified index from the specified order
```

<a id="sym-346803"></a>

## UE::UAF::TUAFAnimOpTuple::EvaluateValues

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpTuple.h, строка 27 · prototype

```
void UE::UAF::TUAFAnimOpTuple::EvaluateValues(FUAFAnimOpValueEvaluator & Evaluator)
```

[Разбор связанной реализации](symbols-0347.md#sym-346812)

Комментарий исходника

```
FUAFAnimOp impl
```

<a id="sym-346804"></a>

## UE::UAF::TUAFAnimOpTuple::EvaluateNotifies

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpTuple.h, строка 28 · prototype

```
void UE::UAF::TUAFAnimOpTuple::EvaluateNotifies(FUAFAnimOpNotifyEvaluator & Evaluator)
```

[Разбор связанной реализации](symbols-0347.md#sym-346814)

<a id="sym-346805"></a>

## UE::UAF::TUAFAnimOpTuple::EvaluateSynchronization

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpTuple.h, строка 29 · prototype

```
void UE::UAF::TUAFAnimOpTuple::EvaluateSynchronization(FUAFAnimOpSyncEvaluator & Evaluator)
```

[Разбор связанной реализации](symbols-0347.md#sym-346816)

<a id="sym-346806"></a>

## UE::UAF::TUAFAnimOpTuple::GetAnimOps

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpTuple.h, строка 33 · prototype

```
void UE::UAF::TUAFAnimOpTuple::GetAnimOps(TAdderRef<const FUAFAnimOp * > OutAnimOps) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346810)

Комментарий исходника

```
FUAFAnimOpListBase impl
```

<a id="sym-346807"></a>

## UE::UAF::TUAFAnimOpTuple::TUAFAnimOpTuple

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpTuple.h, строка 43 · function

```
UE::UAF::TUAFAnimOpTuple::TUAFAnimOpTuple()
```

AST · строки 43–47

```
44 Инициализирует — : FUAFAnimOpListBase()
46 Вызывает InitializeAs<TUAFAnimOpTuple<AnimOpTypes...>>()
```

<a id="sym-346808"></a>

## UE::UAF::TUAFAnimOpTuple::Get

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpTuple.h, строка 51 · function

```
decltype(auto) UE::UAF::TUAFAnimOpTuple::Get()
```

AST · строки 51–54

```
53 Возвращает AnimOps.template Get<Index>()
```

<a id="sym-346809"></a>

## UE::UAF::TUAFAnimOpTuple::Get

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpTuple.h, строка 58 · function

```
decltype(auto) UE::UAF::TUAFAnimOpTuple::Get() const
```

AST · строки 58–61

```
60 Возвращает AnimOps.template Get<Index>()
```

<a id="sym-346810"></a>

## UE::UAF::TUAFAnimOpTuple::GetAnimOps

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpTuple.h, строка 64 · function

```
void UE::UAF::TUAFAnimOpTuple::GetAnimOps(TAdderRef<const FUAFAnimOp * > OutAnimOps) const
```

AST · строки 64–67

```
66 Вызывает VisitTupleElements([&OutAnimOps](auto& AnimOp) { OutAnimOps.Add(&AnimOp); }, AnimOps)
```

<a id="sym-346811"></a>

## UE::UAF::TUAFAnimOpTuple::GetAnimOps::__anon832172bf0102

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpTuple.h, строка 66 · function

```
UE::UAF::TUAFAnimOpTuple::GetAnimOps::__anon832172bf0102(auto& AnimOp)
```

Лямбда AST · строки 66–66

```
66 Захват лямбды — [&OutAnimOps]
66 Вызывает OutAnimOps.Add(&AnimOp)
```

<a id="sym-346812"></a>

## UE::UAF::TUAFAnimOpTuple::EvaluateValues

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpTuple.h, строка 70 · function

```
void UE::UAF::TUAFAnimOpTuple::EvaluateValues(FUAFAnimOpValueEvaluator & Evaluator)
```

AST · строки 70–85

```
72 Объявляет — TUAFStack<FPoseValueBundleCoWRef>& EvaluationStack = Evaluator.GetEvaluationStack();
74 Вызывает VisitTupleElements( [&Evaluator, &EvaluationStack](auto& AnimOp) { if (EvaluationStack.Num() < AnimOp.GetNumInputs()) [[unlikely]] { UE_LOGF(LogAnimation, Warning, "Too few inputs provided, AnimOp will be skipped."); return; } AnimOp.EvaluateValues(Evaluator); }, AnimOps)
```

<a id="sym-346813"></a>

## UE::UAF::TUAFAnimOpTuple::EvaluateValues::__anon832172bf0202

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpTuple.h, строка 76 · function

```
UE::UAF::TUAFAnimOpTuple::EvaluateValues::__anon832172bf0202(auto& AnimOp)
```

Лямбда AST · строки 76–84

```
75 Захват лямбды — [&Evaluator, &EvaluationStack]
77 Если (EvaluationStack.Num() < AnimOp.GetNumInputs())
77   Операция — [[unlikely]] { UE_LOGF(LogAnimation, Warning, "Too few inputs provided, AnimOp will be skipped."); return; }
83 Вызывает AnimOp.EvaluateValues(Evaluator)
```

<a id="sym-346814"></a>

## UE::UAF::TUAFAnimOpTuple::EvaluateNotifies

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpTuple.h, строка 88 · function

```
void UE::UAF::TUAFAnimOpTuple::EvaluateNotifies(FUAFAnimOpNotifyEvaluator & Evaluator)
```

AST · строки 88–101

```
90 Вызывает VisitTupleElements( [&Evaluator](auto& AnimOp) { if (!AnimOp.HasEvaluateNotifies()) [[likely]] { // We skip AnimOps that don't implement EvaluateNotifies since most of them don't return; } AnimOp.EvaluateNotifies(Evaluator); }, AnimOps)
```

<a id="sym-346815"></a>

## UE::UAF::TUAFAnimOpTuple::EvaluateNotifies::__anon832172bf0302

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpTuple.h, строка 92 · function

```
UE::UAF::TUAFAnimOpTuple::EvaluateNotifies::__anon832172bf0302(auto& AnimOp)
```

Лямбда AST · строки 92–100

```
91 Захват лямбды — [&Evaluator]
93 Если (!AnimOp.HasEvaluateNotifies())
93   Операция — [[likely]] { // We skip AnimOps that don't implement EvaluateNotifies since most of them don't return; }
99 Вызывает AnimOp.EvaluateNotifies(Evaluator)
```

<a id="sym-346816"></a>

## UE::UAF::TUAFAnimOpTuple::EvaluateSynchronization

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpTuple.h, строка 104 · function

```
void UE::UAF::TUAFAnimOpTuple::EvaluateSynchronization(FUAFAnimOpSyncEvaluator & Evaluator)
```

AST · строки 104–111

```
106 Вызывает VisitTupleElements( [&Evaluator](auto& AnimOp) { AnimOp.EvaluateSynchronization(Evaluator); }, AnimOps)
```

<a id="sym-346817"></a>

## UE::UAF::TUAFAnimOpTuple::EvaluateSynchronization::__anon832172bf0402

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpTuple.h, строка 108 · function

```
UE::UAF::TUAFAnimOpTuple::EvaluateSynchronization::__anon832172bf0402(auto& AnimOp)
```

Лямбда AST · строки 108–110

```
107 Захват лямбды — [&Evaluator]
109 Вызывает AnimOp.EvaluateSynchronization(Evaluator)
```

<a id="sym-346818"></a>

## UE::UAF::UE_UAF_REGISTER_STACK_TYPE

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpValueEvaluator.h, строка 23 · prototype

```
UE::UAF::UE_UAF_REGISTER_STACK_TYPE(FPoseValueBundleCoWRef)
```

[Одноимённые определения макроса](macros.md#macro-1997)

<a id="sym-346819"></a>

## UE::UAF::FUAFAnimOpValueEvaluationContext::FUAFAnimOpValueEvaluationContext

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpValueEvaluator.h, строка 33 · prototype

```
UE_API UE::UAF::FUAFAnimOpValueEvaluationContext::FUAFAnimOpValueEvaluationContext()
```

[Разбор связанной реализации](symbols-0347.md#sym-346359)

<a id="sym-346820"></a>

## UE::UAF::FUAFAnimOpValueEvaluationContext::FUAFAnimOpValueEvaluationContext

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpValueEvaluator.h, строка 34 · prototype

```
UE_API UE::UAF::FUAFAnimOpValueEvaluationContext::FUAFAnimOpValueEvaluationContext(TNonNullPtr<const UAbstractSkeletonSetBinding> SetBinding,const USkeletalMesh * SkeletalMesh,FName SetName)
```

[Разбор связанной реализации](symbols-0347.md#sym-346360)

<a id="sym-346821"></a>

## UE::UAF::FUAFAnimOpValueEvaluationContext::IsValid

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpValueEvaluator.h, строка 37 · prototype

```
bool UE::UAF::FUAFAnimOpValueEvaluationContext::IsValid() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346843)

Комментарий исходника

```
Returns whether or not this context is valid
```

<a id="sym-346822"></a>

## UE::UAF::FUAFAnimOpValueEvaluationContext::GetSetBinding

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpValueEvaluator.h, строка 40 · prototype

```
const UAbstractSkeletonSetBinding * UE::UAF::FUAFAnimOpValueEvaluationContext::GetSetBinding() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346838)

Комментарий исходника

```
Returns the abstract skeleton set binding asset we are evaluating with (or nullptr if we aren't valid)
```

<a id="sym-346823"></a>

## UE::UAF::FUAFAnimOpValueEvaluationContext::GetSkeleton

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpValueEvaluator.h, строка 43 · prototype

```
const USkeleton * UE::UAF::FUAFAnimOpValueEvaluationContext::GetSkeleton() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346839)

Комментарий исходника

```
Returns the concrete skeleton we are evaluating with (or nullptr if we aren't valid)
```

<a id="sym-346824"></a>

## UE::UAF::FUAFAnimOpValueEvaluationContext::GetSkeletalMesh

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpValueEvaluator.h, строка 46 · prototype

```
const USkeletalMesh * UE::UAF::FUAFAnimOpValueEvaluationContext::GetSkeletalMesh() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346840)

Комментарий исходника

```
Returns the skeletal mesh we are evaluating with, may be nullptr)
```

<a id="sym-346825"></a>

## UE::UAF::FUAFAnimOpValueEvaluationContext::GetNamedSet

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpValueEvaluator.h, строка 49 · prototype

```
const FAttributeNamedSetPtr & UE::UAF::FUAFAnimOpValueEvaluationContext::GetNamedSet() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346841)

Комментарий исходника

```
Returns the named set we are currently evaluating with (or nullptr if we aren't valid)
```

<a id="sym-346826"></a>

## UE::UAF::FUAFAnimOpValueEvaluationContext::SetNamedSet

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpValueEvaluator.h, строка 53 · prototype

```
UE_API bool UE::UAF::FUAFAnimOpValueEvaluationContext::SetNamedSet(FName SetName)
```

[Разбор связанной реализации](symbols-0347.md#sym-346361)

Комментарий исходника

```
Sets the named set
Returns true if we succeeded and the set exists in the current binding, false otherwise
```

<a id="sym-346827"></a>

## UE::UAF::FUAFAnimOpValueEvaluationContext::GetDefaultAttributeValues

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpValueEvaluator.h, строка 56 · prototype

```
const FPoseValueBundlePtr & UE::UAF::FUAFAnimOpValueEvaluationContext::GetDefaultAttributeValues() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346842)

Комментарий исходника

```
Returns the default attribute values for the current named set (or nullptr if we aren't valid)
```

<a id="sym-346828"></a>

## UE::UAF::FUAFAnimOpValueEvaluator::FUAFAnimOpValueEvaluator

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpValueEvaluator.h, строка 86 · prototype

```
UE_API UE::UAF::FUAFAnimOpValueEvaluator::FUAFAnimOpValueEvaluator(TNonNullPtr<const UAbstractSkeletonSetBinding> SetBinding,const USkeletalMesh * SkeletalMesh,FName SetName,int32 CurrentLOD)
```

[Разбор связанной реализации](symbols-0347.md#sym-346362)

<a id="sym-346829"></a>

## UE::UAF::FUAFAnimOpValueEvaluator::GetEvaluationStack

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpValueEvaluator.h, строка 89 · prototype

```
TUAFStack<FPoseValueBundleCoWRef> & UE::UAF::FUAFAnimOpValueEvaluator::GetEvaluationStack()
```

[Разбор связанной реализации](symbols-0347.md#sym-346844)

Комментарий исходника

```
Returns the evaluation stack for value bundles
```

<a id="sym-346830"></a>

## UE::UAF::FUAFAnimOpValueEvaluator::GetEvaluationStack

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpValueEvaluator.h, строка 90 · prototype

```
const TUAFStack<FPoseValueBundleCoWRef> & UE::UAF::FUAFAnimOpValueEvaluator::GetEvaluationStack() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346845)

Комментарий исходника

```
Returns the evaluation stack for value bundles
```

<a id="sym-346831"></a>

## UE::UAF::FUAFAnimOpValueEvaluator::GetActiveEvaluationContext

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpValueEvaluator.h, строка 93 · prototype

```
UE_API const FUAFAnimOpValueEvaluationContext & UE::UAF::FUAFAnimOpValueEvaluator::GetActiveEvaluationContext() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346363)

Комментарий исходника

```
Returns the evaluation context that controls what values we produce
```

<a id="sym-346832"></a>

## UE::UAF::FUAFAnimOpValueEvaluator::GetActiveNamedSet

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpValueEvaluator.h, строка 96 · prototype

```
UE_API const FAttributeNamedSetPtr & UE::UAF::FUAFAnimOpValueEvaluator::GetActiveNamedSet() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346364)

Комментарий исходника

```
Returns the named set we are currently evaluating with
```

<a id="sym-346833"></a>

## UE::UAF::FUAFAnimOpValueEvaluator::PushEvaluationContext

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpValueEvaluator.h, строка 100 · prototype

```
UE_API bool UE::UAF::FUAFAnimOpValueEvaluator::PushEvaluationContext(TNonNullPtr<const UAbstractSkeletonSetBinding> SetBinding,const USkeletalMesh * SkeletalMesh,FName SetName)
```

[Разбор связанной реализации](symbols-0347.md#sym-346365)

Комментарий исходника

```
Pushes a new binding and named set to evaluate with
Returns true if we succeeded and the set exists in the specified binding, false otherwise
```

<a id="sym-346834"></a>

## UE::UAF::FUAFAnimOpValueEvaluator::PushEvaluationContext

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpValueEvaluator.h, строка 104 · prototype

```
UE_API bool UE::UAF::FUAFAnimOpValueEvaluator::PushEvaluationContext(FName SetName)
```

[Разбор связанной реализации](symbols-0347.md#sym-346366)

Комментарий исходника

```
Pushes a new named set to evaluate with
Returns true if we succeeded and the set exists in the currently active binding, false otherwise
```

<a id="sym-346835"></a>

## UE::UAF::FUAFAnimOpValueEvaluator::PopEvaluationContext

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpValueEvaluator.h, строка 108 · prototype

```
UE_API bool UE::UAF::FUAFAnimOpValueEvaluator::PopEvaluationContext()
```

[Разбор связанной реализации](symbols-0347.md#sym-346367)

Комментарий исходника

```
Pops the current active named set
Returns whether or not we succeeded (we need to retain at least one named set)
```

<a id="sym-346836"></a>

## UE::UAF::FUAFAnimOpValueEvaluator::GetCurrentLOD

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpValueEvaluator.h, строка 111 · prototype

```
int32 UE::UAF::FUAFAnimOpValueEvaluator::GetCurrentLOD() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346846)

Комментарий исходника

```
Returns the current LOD
```

<a id="sym-346837"></a>

## UE::UAF::FUAFAnimOpValueEvaluator::GetTransformerMap

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpValueEvaluator.h, строка 114 · prototype

```
const FValueTransformerMapPtr & UE::UAF::FUAFAnimOpValueEvaluator::GetTransformerMap() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346847)

Комментарий исходника

```
Returns the value transformer map
```

<a id="sym-346838"></a>

## UE::UAF::FUAFAnimOpValueEvaluationContext::GetSetBinding

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpValueEvaluator.h, строка 133 · function

```
const UAbstractSkeletonSetBinding * UE::UAF::FUAFAnimOpValueEvaluationContext::GetSetBinding() const
```

AST · строки 133–136

```
135 Возвращает SetBinding
```

<a id="sym-346839"></a>

## UE::UAF::FUAFAnimOpValueEvaluationContext::GetSkeleton

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpValueEvaluator.h, строка 138 · function

```
const USkeleton * UE::UAF::FUAFAnimOpValueEvaluationContext::GetSkeleton() const
```

AST · строки 138–141

```
140 Возвращает Skeleton
```

<a id="sym-346840"></a>

## UE::UAF::FUAFAnimOpValueEvaluationContext::GetSkeletalMesh

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpValueEvaluator.h, строка 143 · function

```
const USkeletalMesh * UE::UAF::FUAFAnimOpValueEvaluationContext::GetSkeletalMesh() const
```

AST · строки 143–146

```
145 Возвращает SkeletalMesh
```

<a id="sym-346841"></a>

## UE::UAF::FUAFAnimOpValueEvaluationContext::GetNamedSet

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpValueEvaluator.h, строка 148 · function

```
const FAttributeNamedSetPtr & UE::UAF::FUAFAnimOpValueEvaluationContext::GetNamedSet() const
```

Границы Ctags · строки 148–151

```
150 Возвращает NamedSet
```

<a id="sym-346842"></a>

## UE::UAF::FUAFAnimOpValueEvaluationContext::GetDefaultAttributeValues

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpValueEvaluator.h, строка 153 · function

```
const FPoseValueBundlePtr & UE::UAF::FUAFAnimOpValueEvaluationContext::GetDefaultAttributeValues() const
```

Границы Ctags · строки 153–156

```
155 Возвращает DefaultAttributeValues
```

<a id="sym-346843"></a>

## UE::UAF::FUAFAnimOpValueEvaluationContext::IsValid

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpValueEvaluator.h, строка 158 · function

```
bool UE::UAF::FUAFAnimOpValueEvaluationContext::IsValid() const
```

Результат определяет оператор != для левого операнда SetBinding и правого операнда nullptr.

AST · строки 158–161

```
160 Возвращает SetBinding != nullptr
```

<a id="sym-346844"></a>

## UE::UAF::FUAFAnimOpValueEvaluator::GetEvaluationStack

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpValueEvaluator.h, строка 163 · function

```
TUAFStack<FPoseValueBundleCoWRef> & UE::UAF::FUAFAnimOpValueEvaluator::GetEvaluationStack()
```

Границы Ctags · строки 163–166

```
165 Возвращает EvaluationStack
```

<a id="sym-346845"></a>

## UE::UAF::FUAFAnimOpValueEvaluator::GetEvaluationStack

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpValueEvaluator.h, строка 168 · function

```
const TUAFStack<FPoseValueBundleCoWRef> & UE::UAF::FUAFAnimOpValueEvaluator::GetEvaluationStack() const
```

Границы Ctags · строки 168–171

```
170 Возвращает EvaluationStack
```

<a id="sym-346846"></a>

## UE::UAF::FUAFAnimOpValueEvaluator::GetCurrentLOD

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpValueEvaluator.h, строка 173 · function

```
int32 UE::UAF::FUAFAnimOpValueEvaluator::GetCurrentLOD() const
```

AST · строки 173–176

```
175 Возвращает CurrentLOD
```

<a id="sym-346847"></a>

## UE::UAF::FUAFAnimOpValueEvaluator::GetTransformerMap

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFAnimOpValueEvaluator.h, строка 178 · function

```
const FValueTransformerMapPtr & UE::UAF::FUAFAnimOpValueEvaluator::GetTransformerMap() const
```

Границы Ctags · строки 178–181

```
180 Возвращает ValueTransformerMap
```

<a id="sym-346848"></a>

## UE::UAF::FUAFInstancedAnimOpList::FUAFInstancedAnimOpList

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFInstancedAnimOpList.h, строка 21 · prototype

```
UE::UAF::FUAFInstancedAnimOpList::FUAFInstancedAnimOpList()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-346849"></a>

## UE::UAF::FUAFInstancedAnimOpList::FUAFInstancedAnimOpList

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOpCore/UAFInstancedAnimOpList.h, строка 22 · prototype

```
UE_API UE::UAF::FUAFInstancedAnimOpList::FUAFInstancedAnimOpList(const TArray<FUAFAnimOp * > & AnimOps)
```

[Разбор связанной реализации](symbols-0347.md#sym-346369)

<a id="sym-346850"></a>

## UE::UAF::FUAFApplyAdditiveAnimOp::FUAFApplyAdditiveAnimOp

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFApplyAdditiveAnimOp.h, строка 25 · prototype

```
UE::UAF::FUAFApplyAdditiveAnimOp::FUAFApplyAdditiveAnimOp()
```

[Разбор связанной реализации](symbols-0347.md#sym-346370)

<a id="sym-346851"></a>

## UE::UAF::FUAFApplyAdditiveAnimOp::EvaluateValues

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFApplyAdditiveAnimOp.h, строка 28 · prototype

```
UE_API void UE::UAF::FUAFApplyAdditiveAnimOp::EvaluateValues(FUAFAnimOpValueEvaluator & Evaluator)
```

[Разбор связанной реализации](symbols-0347.md#sym-346371)

Комментарий исходника

```
FUAFAnimOp impl
```

<a id="sym-346852"></a>

## UE::UAF::FUAFApplyAdditiveAnimOp::SetAdditiveWeight

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFApplyAdditiveAnimOp.h, строка 30 · prototype

```
UE_API void UE::UAF::FUAFApplyAdditiveAnimOp::SetAdditiveWeight(float InWeight)
```

[Разбор связанной реализации](symbols-0347.md#sym-346372)

<a id="sym-346853"></a>

## UE::UAF::FUAFApplyAdditiveAnimOp::SetBlendMask

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFApplyAdditiveAnimOp.h, строка 31 · prototype

```
UE_API void UE::UAF::FUAFApplyAdditiveAnimOp::SetBlendMask(const TObjectPtr<UUAFBlendMask> InBlendMask)
```

[Разбор связанной реализации](symbols-0347.md#sym-346373)

<a id="sym-346854"></a>

## UE::UAF::FUAFApplyAdditiveAnimOp::BuildPerValueWeights

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFApplyAdditiveAnimOp.h, строка 34 · prototype

```
void UE::UAF::FUAFApplyAdditiveAnimOp::BuildPerValueWeights(const FUAFAnimOpValueEvaluator & Evaluator,const FPoseValueBundle & BaseInput,FValueBundleStack & OutPerValueWeights)
```

[Разбор связанной реализации](symbols-0347.md#sym-346374)

<a id="sym-346855"></a>

## UE::UAF::FUAFBlendAccumulateAnimOp::UAF_DECLARE_ANIMOP

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFBlendAccumulateAnimOp.h, строка 27 · prototype

```
UE::UAF::FUAFBlendAccumulateAnimOp::UAF_DECLARE_ANIMOP(FUAFBlendAccumulateAnimOp)
```

[Одноимённые определения макроса](macros.md#macro-1894)

<a id="sym-346856"></a>

## UE::UAF::FUAFBlendAccumulateAnimOp::GetScaleFactor

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFBlendAccumulateAnimOp.h, строка 32 · prototype

```
float UE::UAF::FUAFBlendAccumulateAnimOp::GetScaleFactor() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346859)

Комментарий исходника

```
Returns the scale factor to apply to the top-1 result of the evaluation stack
```

<a id="sym-346857"></a>

## UE::UAF::FUAFBlendAccumulateAnimOp::SetScaleFactor

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFBlendAccumulateAnimOp.h, строка 35 · prototype

```
void UE::UAF::FUAFBlendAccumulateAnimOp::SetScaleFactor(float ScaleFactor)
```

[Разбор связанной реализации](symbols-0347.md#sym-346860)

Комментарий исходника

```
Sets the scale factor to apply to the top-1 result of the evaluation stack
```

<a id="sym-346858"></a>

## UE::UAF::FUAFBlendAccumulateAnimOp::EvaluateValues

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFBlendAccumulateAnimOp.h, строка 38 · prototype

```
UE_API void UE::UAF::FUAFBlendAccumulateAnimOp::EvaluateValues(FUAFAnimOpValueEvaluator & Evaluator)
```

[Разбор связанной реализации](symbols-0347.md#sym-346377)

Комментарий исходника

```
FUAFAnimOp impl
```

<a id="sym-346859"></a>

## UE::UAF::FUAFBlendAccumulateAnimOp::GetScaleFactor

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFBlendAccumulateAnimOp.h, строка 49 · function

```
float UE::UAF::FUAFBlendAccumulateAnimOp::GetScaleFactor() const
```

AST · строки 49–52

```
51 Возвращает ScaleFactor
```

<a id="sym-346860"></a>

## UE::UAF::FUAFBlendAccumulateAnimOp::SetScaleFactor

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFBlendAccumulateAnimOp.h, строка 54 · function

```
void UE::UAF::FUAFBlendAccumulateAnimOp::SetScaleFactor(float InScaleFactor)
```

Выполняет присваивание ScaleFactor из InScaleFactor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 54–57

```
56 Записывает в ScaleFactor значение InScaleFactor
```

<a id="sym-346861"></a>

## UE::UAF::FUAFBlendOverwriteAnimOp::UAF_DECLARE_ANIMOP

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFBlendOverwriteAnimOp.h, строка 23 · prototype

```
UE::UAF::FUAFBlendOverwriteAnimOp::UAF_DECLARE_ANIMOP(FUAFBlendOverwriteAnimOp)
```

[Одноимённые определения макроса](macros.md#macro-1894)

<a id="sym-346862"></a>

## UE::UAF::FUAFBlendOverwriteAnimOp::GetScaleFactor

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFBlendOverwriteAnimOp.h, строка 28 · prototype

```
float UE::UAF::FUAFBlendOverwriteAnimOp::GetScaleFactor() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346865)

Комментарий исходника

```
Returns the scale factor to apply to the top result of the evaluation stack
```

<a id="sym-346863"></a>

## UE::UAF::FUAFBlendOverwriteAnimOp::SetScaleFactor

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFBlendOverwriteAnimOp.h, строка 31 · prototype

```
void UE::UAF::FUAFBlendOverwriteAnimOp::SetScaleFactor(float ScaleFactor)
```

[Разбор связанной реализации](symbols-0347.md#sym-346866)

Комментарий исходника

```
Sets the scale factor to apply to the top result of the evaluation stack
```

<a id="sym-346864"></a>

## UE::UAF::FUAFBlendOverwriteAnimOp::EvaluateValues

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFBlendOverwriteAnimOp.h, строка 34 · prototype

```
UE_API void UE::UAF::FUAFBlendOverwriteAnimOp::EvaluateValues(FUAFAnimOpValueEvaluator & Evaluator)
```

[Разбор связанной реализации](symbols-0347.md#sym-346379)

Комментарий исходника

```
FUAFAnimOp impl
```

<a id="sym-346865"></a>

## UE::UAF::FUAFBlendOverwriteAnimOp::GetScaleFactor

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFBlendOverwriteAnimOp.h, строка 45 · function

```
float UE::UAF::FUAFBlendOverwriteAnimOp::GetScaleFactor() const
```

AST · строки 45–48

```
47 Возвращает ScaleFactor
```

<a id="sym-346866"></a>

## UE::UAF::FUAFBlendOverwriteAnimOp::SetScaleFactor

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFBlendOverwriteAnimOp.h, строка 50 · function

```
void UE::UAF::FUAFBlendOverwriteAnimOp::SetScaleFactor(float InScaleFactor)
```

Выполняет присваивание ScaleFactor из InScaleFactor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–53

```
52 Записывает в ScaleFactor значение InScaleFactor
```

<a id="sym-346867"></a>

## UE::UAF::FUAFBlendTwoAnimOp::UAF_DECLARE_ANIMOP

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFBlendTwoAnimOp.h, строка 36 · prototype

```
UE::UAF::FUAFBlendTwoAnimOp::UAF_DECLARE_ANIMOP(FUAFBlendTwoAnimOp)
```

[Одноимённые определения макроса](macros.md#macro-1894)

<a id="sym-346868"></a>

## UE::UAF::FUAFBlendTwoAnimOp::SetInterpolationAlpha

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFBlendTwoAnimOp.h, строка 40 · prototype

```
UE_API void UE::UAF::FUAFBlendTwoAnimOp::SetInterpolationAlpha(float InterpolationAlpha)
```

[Разбор связанной реализации](symbols-0347.md#sym-346381)

<a id="sym-346869"></a>

## UE::UAF::FUAFBlendTwoAnimOp::SetInterpolationCurve

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFBlendTwoAnimOp.h, строка 41 · prototype

```
UE_API void UE::UAF::FUAFBlendTwoAnimOp::SetInterpolationCurve(const FName & AlphaSourceCurveName,const int8 AlphaCurveInputIndex,TFunction<float (float)> InputScaleBiasClampFn)
```

[Разбор связанной реализации](symbols-0347.md#sym-346382)

<a id="sym-346870"></a>

## UE::UAF::FUAFBlendTwoAnimOp::SetBlendOption

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFBlendTwoAnimOp.h, строка 43 · prototype

```
UE_API void UE::UAF::FUAFBlendTwoAnimOp::SetBlendOption(EAlphaBlendOption InBlendOption)
```

[Разбор связанной реализации](symbols-0347.md#sym-346383)

<a id="sym-346871"></a>

## UE::UAF::FUAFBlendTwoAnimOp::EvaluateValues

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFBlendTwoAnimOp.h, строка 46 · prototype

```
UE_API void UE::UAF::FUAFBlendTwoAnimOp::EvaluateValues(FUAFAnimOpValueEvaluator & Evaluator)
```

[Разбор связанной реализации](symbols-0347.md#sym-346384)

Комментарий исходника

```
FUAFAnimOp impl
```

<a id="sym-346872"></a>

## UE::UAF::FUAFBlendTwoAnimOp::GetInterpolationAlpha

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFBlendTwoAnimOp.h, строка 50 · prototype

```
UE_API float UE::UAF::FUAFBlendTwoAnimOp::GetInterpolationAlpha(const FPoseValueBundle & InputA,const FPoseValueBundle & InputB) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346385)

Комментарий исходника

```
Compute the current alpha value for curves or return the interpolation alpha otherwise
```

<a id="sym-346873"></a>

## UE::UAF::FUAFBlendTwoPerValueAnimOp::UAF_DECLARE_ANIMOP

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFBlendTwoPerValueAnimOp.h, строка 21 · prototype

```
UE::UAF::FUAFBlendTwoPerValueAnimOp::UAF_DECLARE_ANIMOP(FUAFBlendTwoPerValueAnimOp)
```

[Одноимённые определения макроса](macros.md#macro-1894)

<a id="sym-346874"></a>

## UE::UAF::FUAFBlendTwoPerValueAnimOp::FUAFBlendTwoPerValueAnimOp

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFBlendTwoPerValueAnimOp.h, строка 24 · prototype

```
UE_API UE::UAF::FUAFBlendTwoPerValueAnimOp::FUAFBlendTwoPerValueAnimOp(TNonNullPtr<UUAFBlendProfile> BlendProfile,EAlphaBlendOption BlendOption)
```

[Разбор связанной реализации](symbols-0347.md#sym-346387)

<a id="sym-346875"></a>

## UE::UAF::FUAFBlendTwoPerValueAnimOp::SetLinearWeightB

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFBlendTwoPerValueAnimOp.h, строка 26 · prototype

```
UE_API void UE::UAF::FUAFBlendTwoPerValueAnimOp::SetLinearWeightB(float InterpolationAlpha)
```

[Разбор связанной реализации](symbols-0347.md#sym-346388)

<a id="sym-346876"></a>

## UE::UAF::FUAFBlendTwoPerValueAnimOp::EvaluateValues

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFBlendTwoPerValueAnimOp.h, строка 29 · prototype

```
UE_API void UE::UAF::FUAFBlendTwoPerValueAnimOp::EvaluateValues(FUAFAnimOpValueEvaluator & Evaluator)
```

[Разбор связанной реализации](symbols-0347.md#sym-346389)

Комментарий исходника

```
FUAFAnimOp impl
```

<a id="sym-346877"></a>

## UE::UAF::FUAFDecompressAnimSequenceAnimOp::UAF_DECLARE_ANIMOP

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFDecompressAnimSequenceAnimOp.h, строка 26 · prototype

```
UE::UAF::FUAFDecompressAnimSequenceAnimOp::UAF_DECLARE_ANIMOP(FUAFDecompressAnimSequenceAnimOp)
```

[Одноимённые определения макроса](macros.md#macro-1894)

<a id="sym-346878"></a>

## UE::UAF::FUAFDecompressAnimSequenceAnimOp::Initialize

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFDecompressAnimSequenceAnimOp.h, строка 31 · prototype

```
UE_API void UE::UAF::FUAFDecompressAnimSequenceAnimOp::Initialize(TObjectPtr<const UAnimSequence> AnimSequence,float StartTime,bool bIsLooping,bool bInterpolate,bool bExtractTrajectory)
```

[Разбор связанной реализации](symbols-0347.md#sym-346391)

Комментарий исходника

```
Initializes the AnimOp
```

<a id="sym-346879"></a>

## UE::UAF::FUAFDecompressAnimSequenceAnimOp::AdvanceTime

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFDecompressAnimSequenceAnimOp.h, строка 34 · prototype

```
UE_API ETypeAdvanceAnim UE::UAF::FUAFDecompressAnimSequenceAnimOp::AdvanceTime(float DeltaTime)
```

[Разбор связанной реализации](symbols-0347.md#sym-346392)

Комментарий исходника

```
Advances time by the specified delta
```

<a id="sym-346880"></a>

## UE::UAF::FUAFDecompressAnimSequenceAnimOp::GetAnimSequence

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFDecompressAnimSequenceAnimOp.h, строка 37 · prototype

```
const UAnimSequence * UE::UAF::FUAFDecompressAnimSequenceAnimOp::GetAnimSequence() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346888)

Комментарий исходника

```
Returns the current animation sequence being decompressed
```

<a id="sym-346881"></a>

## UE::UAF::FUAFDecompressAnimSequenceAnimOp::GetCurrentTime

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFDecompressAnimSequenceAnimOp.h, строка 40 · prototype

```
float UE::UAF::FUAFDecompressAnimSequenceAnimOp::GetCurrentTime() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346889)

Комментарий исходника

```
Returns the current time being sampled
```

<a id="sym-346882"></a>

## UE::UAF::FUAFDecompressAnimSequenceAnimOp::GetPreviousTime

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFDecompressAnimSequenceAnimOp.h, строка 43 · prototype

```
float UE::UAF::FUAFDecompressAnimSequenceAnimOp::GetPreviousTime() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346890)

Комментарий исходника

```
Returns the previous time being sampled
```

<a id="sym-346883"></a>

## UE::UAF::FUAFDecompressAnimSequenceAnimOp::GetDuration

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFDecompressAnimSequenceAnimOp.h, строка 46 · prototype

```
float UE::UAF::FUAFDecompressAnimSequenceAnimOp::GetDuration() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346891)

Комментарий исходника

```
Returns the animation sequence duration
```

<a id="sym-346884"></a>

## UE::UAF::FUAFDecompressAnimSequenceAnimOp::GetTimeAdvanceResult

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFDecompressAnimSequenceAnimOp.h, строка 49 · prototype

```
ETypeAdvanceAnim UE::UAF::FUAFDecompressAnimSequenceAnimOp::GetTimeAdvanceResult() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346892)

Комментарий исходника

```
Returns how time was advanced in the last call to AdvanceTime(..)
```

<a id="sym-346885"></a>

## UE::UAF::FUAFDecompressAnimSequenceAnimOp::IsLooping

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFDecompressAnimSequenceAnimOp.h, строка 52 · prototype

```
bool UE::UAF::FUAFDecompressAnimSequenceAnimOp::IsLooping() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346893)

Комментарий исходника

```
Returns whether or not this AnimOp is looping
```

<a id="sym-346886"></a>

## UE::UAF::FUAFDecompressAnimSequenceAnimOp::EvaluateValues

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFDecompressAnimSequenceAnimOp.h, строка 55 · prototype

```
UE_API void UE::UAF::FUAFDecompressAnimSequenceAnimOp::EvaluateValues(FUAFAnimOpValueEvaluator & Evaluator)
```

[Разбор связанной реализации](symbols-0347.md#sym-346393)

Комментарий исходника

```
FUAFAnimOp impl
```

<a id="sym-346887"></a>

## UE::UAF::FUAFDecompressAnimSequenceAnimOp::EvaluateNotifies

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFDecompressAnimSequenceAnimOp.h, строка 56 · prototype

```
UE_API void UE::UAF::FUAFDecompressAnimSequenceAnimOp::EvaluateNotifies(FUAFAnimOpNotifyEvaluator & Evaluator)
```

[Разбор связанной реализации](symbols-0347.md#sym-346394)

<a id="sym-346888"></a>

## UE::UAF::FUAFDecompressAnimSequenceAnimOp::GetAnimSequence

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFDecompressAnimSequenceAnimOp.h, строка 98 · function

```
const UAnimSequence * UE::UAF::FUAFDecompressAnimSequenceAnimOp::GetAnimSequence() const
```

AST · строки 98–101

```
100 Возвращает AnimSequence
```

<a id="sym-346889"></a>

## UE::UAF::FUAFDecompressAnimSequenceAnimOp::GetCurrentTime

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFDecompressAnimSequenceAnimOp.h, строка 103 · function

```
float UE::UAF::FUAFDecompressAnimSequenceAnimOp::GetCurrentTime() const
```

AST · строки 103–106

```
105 Возвращает CurrentTime
```

<a id="sym-346890"></a>

## UE::UAF::FUAFDecompressAnimSequenceAnimOp::GetPreviousTime

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFDecompressAnimSequenceAnimOp.h, строка 108 · function

```
float UE::UAF::FUAFDecompressAnimSequenceAnimOp::GetPreviousTime() const
```

AST · строки 108–111

```
110 Возвращает PreviousTime
```

<a id="sym-346891"></a>

## UE::UAF::FUAFDecompressAnimSequenceAnimOp::GetDuration

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFDecompressAnimSequenceAnimOp.h, строка 113 · function

```
float UE::UAF::FUAFDecompressAnimSequenceAnimOp::GetDuration() const
```

AST · строки 113–116

```
115 Возвращает Duration
```

<a id="sym-346892"></a>

## UE::UAF::FUAFDecompressAnimSequenceAnimOp::GetTimeAdvanceResult

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFDecompressAnimSequenceAnimOp.h, строка 118 · function

```
ETypeAdvanceAnim UE::UAF::FUAFDecompressAnimSequenceAnimOp::GetTimeAdvanceResult() const
```

AST · строки 118–121

```
120 Возвращает TimeAdvanceResult
```

<a id="sym-346893"></a>

## UE::UAF::FUAFDecompressAnimSequenceAnimOp::IsLooping

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFDecompressAnimSequenceAnimOp.h, строка 123 · function

```
bool UE::UAF::FUAFDecompressAnimSequenceAnimOp::IsLooping() const
```

AST · строки 123–126

```
125 Возвращает bIsLooping
```

<a id="sym-346894"></a>

## UE::UAF::FUAFMakeDynamicAdditiveAnimOp::FUAFMakeDynamicAdditiveAnimOp

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFMakeDynamicAdditiveAnimOp.h, строка 25 · prototype

```
UE::UAF::FUAFMakeDynamicAdditiveAnimOp::FUAFMakeDynamicAdditiveAnimOp()
```

[Разбор связанной реализации](symbols-0347.md#sym-346395)

<a id="sym-346895"></a>

## UE::UAF::FUAFMakeDynamicAdditiveAnimOp::EvaluateValues

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFMakeDynamicAdditiveAnimOp.h, строка 28 · prototype

```
UE_API void UE::UAF::FUAFMakeDynamicAdditiveAnimOp::EvaluateValues(FUAFAnimOpValueEvaluator & Evaluator)
```

[Разбор связанной реализации](symbols-0347.md#sym-346396)

Комментарий исходника

```
FUAFAnimOp impl
```

<a id="sym-346896"></a>

## UE::UAF::FUAFMakeDynamicAdditiveAnimOp::SetMeshSpaceAdditive

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFMakeDynamicAdditiveAnimOp.h, строка 30 · prototype

```
UE_API void UE::UAF::FUAFMakeDynamicAdditiveAnimOp::SetMeshSpaceAdditive(bool bInMeshSpaceAdditive)
```

[Разбор связанной реализации](symbols-0347.md#sym-346397)

<a id="sym-346897"></a>

## UE::UAF::FUAFNullAnimOp::UAF_DECLARE_ANIMOP

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFNullAnimOp.h, строка 27 · prototype

```
UE::UAF::FUAFNullAnimOp::UAF_DECLARE_ANIMOP(FUAFNullAnimOp)
```

[Одноимённые определения макроса](macros.md#macro-1894)

<a id="sym-346898"></a>

## UE::UAF::FUAFNullAnimOp::Get

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFNullAnimOp.h, строка 32 · prototype

```
UE_API FUAFNullAnimOp * UE::UAF::FUAFNullAnimOp::Get()
```

[Разбор связанной реализации](symbols-0347.md#sym-346399)

Комментарий исходника

```
Returns a globally static instance of a Null AnimOp
```

<a id="sym-346899"></a>

## UE::UAF::FUAFNullAnimOp::EvaluateValues

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFNullAnimOp.h, строка 35 · prototype

```
UE_API void UE::UAF::FUAFNullAnimOp::EvaluateValues(FUAFAnimOpValueEvaluator & Evaluator)
```

[Разбор связанной реализации](symbols-0347.md#sym-346400)

Комментарий исходника

```
FUAFAnimOp impl
```

<a id="sym-346900"></a>

## UE::UAF::FUAFOffsetRootBoneAnimOp::FUAFOffsetRootBoneAnimOp

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFOffsetRootBoneAnimOp.h, строка 36 · prototype

```
FUAFOffsetRootBoneAnimOp UE::UAF::FUAFOffsetRootBoneAnimOp::FUAFOffsetRootBoneAnimOp()
```

Реализация для этой записи пока не установлена.

<a id="sym-346901"></a>

## UE::UAF::FUAFOffsetRootBoneAnimOp::EvaluateValues

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFOffsetRootBoneAnimOp.h, строка 39 · prototype

```
UE_API void UE::UAF::FUAFOffsetRootBoneAnimOp::EvaluateValues(FUAFAnimOpValueEvaluator & Evaluator)
```

[Разбор связанной реализации](symbols-0347.md#sym-346404)

Комментарий исходника

```
FUAFAnimOp impl
```

<a id="sym-346902"></a>

## UE::UAF::FUAFSanitizeAnimOp::UAF_DECLARE_ANIMOP

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFSanitizeAnimOp.h, строка 25 · prototype

```
UE::UAF::FUAFSanitizeAnimOp::UAF_DECLARE_ANIMOP(FUAFSanitizeAnimOp)
```

[Одноимённые определения макроса](macros.md#macro-1894)

<a id="sym-346903"></a>

## UE::UAF::FUAFSanitizeAnimOp::EvaluateValues

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFSanitizeAnimOp.h, строка 30 · prototype

```
UE_API void UE::UAF::FUAFSanitizeAnimOp::EvaluateValues(FUAFAnimOpValueEvaluator & Evaluator)
```

[Разбор связанной реализации](symbols-0347.md#sym-346406)

Комментарий исходника

```
FUAFAnimOp impl
```

<a id="sym-346904"></a>

## UE::UAF::FUAFSteeringAnimOp::FUAFSteeringAnimOp

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFSteeringAnimOp.h, строка 26 · prototype

```
FUAFSteeringAnimOp UE::UAF::FUAFSteeringAnimOp::FUAFSteeringAnimOp()
```

Реализация для этой записи пока не установлена.

<a id="sym-346905"></a>

## UE::UAF::FUAFSteeringAnimOp::EvaluateValues

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/AnimOps/UAFSteeringAnimOp.h, строка 29 · prototype

```
UE_API void UE::UAF::FUAFSteeringAnimOp::EvaluateValues(FUAFAnimOpValueEvaluator & Evaluator)
```

[Разбор связанной реализации](symbols-0347.md#sym-346408)

Комментарий исходника

```
FUAFAnimOp impl
```

<a id="sym-346906"></a>

## UE::UAF::TUAFCoWRef::MakeFrom

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFCoWRef.h, строка 43 · prototype

```
TUAFCoWRef<ValueType,AllocatorType> UE::UAF::TUAFCoWRef::MakeFrom(ValueType && Value)
```

[Разбор связанной реализации](symbols-0347.md#sym-346926)

Комментарий исходника

```
Constructs a new mutable reference from the specified value by performing a move of the input.
The reference will be unique as its memory will be owned by us.
```

<a id="sym-346907"></a>

## UE::UAF::TUAFCoWRef::MakeMutable

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFCoWRef.h, строка 47 · prototype

```
TUAFCoWRef<ValueType,AllocatorType> UE::UAF::TUAFCoWRef::MakeMutable(ValueType * ValuePtr)
```

[Разбор связанной реализации](symbols-0347.md#sym-346927)

Комментарий исходника

```
Constructs a new mutable reference from the specified value pointer.
The reference will not be unique as its memory will not be owned by us.
```

<a id="sym-346908"></a>

## UE::UAF::TUAFCoWRef::MakeImmutable

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFCoWRef.h, строка 51 · prototype

```
TUAFCoWRef<ValueType,AllocatorType> UE::UAF::TUAFCoWRef::MakeImmutable(const ValueType * ValuePtr)
```

[Разбор связанной реализации](symbols-0347.md#sym-346928)

Комментарий исходника

```
Constructs a new immutable reference from the specified value pointer.
The reference will not be unique as its memory will not be owned by us.
```

<a id="sym-346909"></a>

## UE::UAF::TUAFCoWRef::TUAFCoWRef

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFCoWRef.h, строка 55 · prototype

```
UE::UAF::TUAFCoWRef::TUAFCoWRef(const TUAFCoWRef<ValueType,AllocatorType> & Other)
```

[Разбор связанной реализации](symbols-0347.md#sym-346929)

Комментарий исходника

```
Constructs a new mutable reference by performing a copy of the input reference.
The reference will be unique as its memory will be owned by us.
```

<a id="sym-346910"></a>

## UE::UAF::TUAFCoWRef::TUAFCoWRef

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFCoWRef.h, строка 60 · prototype

```
UE::UAF::TUAFCoWRef::TUAFCoWRef(const TUAFCoWRef<ValueType,OtherAllocatorType> & Other)
```

[Разбор связанной реализации](symbols-0347.md#sym-346930)

Комментарий исходника

```
Constructs a new mutable reference by performing a copy of the input reference.
The reference will be unique as its memory will be owned by us.
```

<a id="sym-346911"></a>

## UE::UAF::TUAFCoWRef::TUAFCoWRef

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFCoWRef.h, строка 63 · prototype

```
UE::UAF::TUAFCoWRef::TUAFCoWRef(TUAFCoWRef<ValueType,AllocatorType> && Other)
```

[Разбор связанной реализации](symbols-0347.md#sym-346931)

Комментарий исходника

```
Move a reference into another
```

<a id="sym-346912"></a>

## UE::UAF::TUAFCoWRef::~TUAFCoWRef

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFCoWRef.h, строка 67 · prototype

```
UE::UAF::TUAFCoWRef::~TUAFCoWRef()
```

[Разбор связанной реализации](symbols-0347.md#sym-346932)

Комментарий исходника

```
Destroys the current reference
If it owned the memory within, it is freed
```

<a id="sym-346913"></a>

## UE::UAF::TUAFCoWRef::operator =

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFCoWRef.h, строка 71 · prototype

```
TUAFCoWRef<ValueType,AllocatorType> & UE::UAF::TUAFCoWRef::operator =(const TUAFCoWRef<ValueType,AllocatorType> & Other)
```

[Разбор связанной реализации](symbols-0347.md#sym-346933)

Комментарий исходника

```
Assign a new mutable reference by performing a copy of the input reference.
The reference will be unique as its memory will be owned by us.
```

<a id="sym-346914"></a>

## UE::UAF::TUAFCoWRef::operator =

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFCoWRef.h, строка 76 · prototype

```
TUAFCoWRef<ValueType,AllocatorType> & UE::UAF::TUAFCoWRef::operator =(const TUAFCoWRef<ValueType,OtherAllocatorType> & Other)
```

[Разбор связанной реализации](symbols-0347.md#sym-346934)

Комментарий исходника

```
Assign a new mutable reference by performing a copy of the input reference.
The reference will be unique as its memory will be owned by us.
```

<a id="sym-346915"></a>

## UE::UAF::TUAFCoWRef::operator =

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFCoWRef.h, строка 79 · prototype

```
TUAFCoWRef<ValueType,AllocatorType> & UE::UAF::TUAFCoWRef::operator =(TUAFCoWRef<ValueType,AllocatorType> && Other)
```

[Разбор связанной реализации](symbols-0347.md#sym-346935)

Комментарий исходника

```
Move assign a reference into another
```

<a id="sym-346916"></a>

## UE::UAF::TUAFCoWRef::operator =

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFCoWRef.h, строка 83 · prototype

```
TUAFCoWRef<ValueType,AllocatorType> & UE::UAF::TUAFCoWRef::operator =(ValueType && Value)
```

[Разбор связанной реализации](symbols-0347.md#sym-346936)

Комментарий исходника

```
Move assign a value into a reference by performing a move of the input.
The reference will be unique as its memory will be owned by us.
```

<a id="sym-346917"></a>

## UE::UAF::TUAFCoWRef::Get

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFCoWRef.h, строка 86 · prototype

```
const ValueType & UE::UAF::TUAFCoWRef::Get() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346937)

Комментарий исходника

```
Returns an immutable reference to the value contained within
```

<a id="sym-346918"></a>

## UE::UAF::TUAFCoWRef::GetMutable

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFCoWRef.h, строка 89 · prototype

```
ValueType & UE::UAF::TUAFCoWRef::GetMutable()
```

[Разбор связанной реализации](symbols-0347.md#sym-346938)

Комментарий исходника

```
Returns a mutable reference to the value contained within
```

<a id="sym-346919"></a>

## UE::UAF::TUAFCoWRef::ForceMutable

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFCoWRef.h, строка 94 · prototype

```
void UE::UAF::TUAFCoWRef::ForceMutable()
```

[Разбор связанной реализации](symbols-0347.md#sym-346939)

Комментарий исходника

```
Ensures that this reference is mutable
If the current reference was immutable and we do not own the memory, this performs a copy (Copy-on-Write)
Note that any existing const references will remain valid since the original owner is keeping it alive
```

<a id="sym-346920"></a>

## UE::UAF::TUAFCoWRef::IsMutable

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFCoWRef.h, строка 97 · prototype

```
bool UE::UAF::TUAFCoWRef::IsMutable() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346940)

Комментарий исходника

```
Returns whether or not this reference is mutable
```

<a id="sym-346921"></a>

## UE::UAF::TUAFCoWRef::IsUnique

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFCoWRef.h, строка 101 · prototype

```
bool UE::UAF::TUAFCoWRef::IsUnique() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346941)

Комментарий исходника

```
Returns whether or not this reference is unique
A reference is unique if we own its memory
```

<a id="sym-346922"></a>

## UE::UAF::TUAFCoWRef::TUAFCoWRef

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFCoWRef.h, строка 110 · prototype

```
UE::UAF::TUAFCoWRef::TUAFCoWRef()
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-346923"></a>

## UE::UAF::TUAFCoWRef::GetValuePtr

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFCoWRef.h, строка 112 · prototype

```
ValueType * UE::UAF::TUAFCoWRef::GetValuePtr()
```

[Разбор связанной реализации](symbols-0347.md#sym-346942)

<a id="sym-346924"></a>

## UE::UAF::TUAFCoWRef::GetValuePtr

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFCoWRef.h, строка 113 · prototype

```
const ValueType * UE::UAF::TUAFCoWRef::GetValuePtr() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346943)

<a id="sym-346925"></a>

## UE::UAF::FindMutableCoWRef

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFCoWRef.h, строка 124 · prototype

```
TUAFCoWRef<ValueType,AllocatorType> & UE::UAF::FindMutableCoWRef(TUAFCoWRef<ValueType,AllocatorType> & Arg0,TUAFCoWRef<ValueType,AllocatorType> & Arg1)
```

[Разбор связанной реализации](symbols-0347.md#sym-346944)

Комментарий исходника

```
Returns a mutable reference from a list of potential candidates.
If candidates are mutable, the first one will be returned.
Otherwise, the first unique immutable reference is returned.
If none of the candidates are mutable or unique, we perform a Copy-on-Write with the last immutable reference.
```

<a id="sym-346926"></a>

## UE::UAF::TUAFCoWRef::MakeFrom

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFCoWRef.h, строка 130 · function

```
TUAFCoWRef<ValueType,AllocatorType> UE::UAF::TUAFCoWRef::MakeFrom(ValueType && Value)
```

AST · строки 130–143

```
132 Объявляет — TUAFCoWRef<ValueType, AllocatorType> Result;
134 Объявляет — uint8* CopyPtr = FAllocatorTypeTrait<AllocatorType>::Realloc(nullptr, 0, sizeof(ValueType));
135 Операция — new(CopyPtr) ValueType(MoveTemp(Value))
137 Записывает в Result.ValuePtrAndFlags значение reinterpret_cast<uintptr_t>(CopyPtr)
138 Вызывает checkf((Result.ValuePtrAndFlags & FLAGS_MASK) == 0, TEXT("Pointer must be aligned to 4 bytes to support CoW."))
139 Обновляет Result.ValuePtrAndFlags операцией |= с IS_MUTABLE_FLAG_BIT
140 Обновляет Result.ValuePtrAndFlags операцией |= с OWNS_MEMORY_FLAG_BIT
142 Возвращает Result
```

<a id="sym-346927"></a>

## UE::UAF::TUAFCoWRef::MakeMutable

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFCoWRef.h, строка 146 · function

```
TUAFCoWRef<ValueType,AllocatorType> UE::UAF::TUAFCoWRef::MakeMutable(ValueType * ValuePtr)
```

AST · строки 146–157

```
148 Вызывает checkf(ValuePtr != nullptr, TEXT("Cannot create a CoW reference from a null pointer."))
150 Объявляет — TUAFCoWRef<ValueType, AllocatorType> Result;
152 Записывает в Result.ValuePtrAndFlags значение reinterpret_cast<uintptr_t>(ValuePtr)
153 Вызывает checkf((Result.ValuePtrAndFlags & FLAGS_MASK) == 0, TEXT("Pointer must be aligned to 4 bytes to support CoW."))
154 Обновляет Result.ValuePtrAndFlags операцией |= с IS_MUTABLE_FLAG_BIT
156 Возвращает Result
```

<a id="sym-346928"></a>

## UE::UAF::TUAFCoWRef::MakeImmutable

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFCoWRef.h, строка 160 · function

```
TUAFCoWRef<ValueType,AllocatorType> UE::UAF::TUAFCoWRef::MakeImmutable(const ValueType * ValuePtr)
```

AST · строки 160–170

```
162 Вызывает checkf(ValuePtr != nullptr, TEXT("Cannot create a CoW reference from a null pointer."))
164 Объявляет — TUAFCoWRef<ValueType, AllocatorType> Result;
166 Записывает в Result.ValuePtrAndFlags значение reinterpret_cast<uintptr_t>(ValuePtr)
167 Вызывает checkf((Result.ValuePtrAndFlags & FLAGS_MASK) == 0, TEXT("Pointer must be aligned to 4 bytes to support CoW."))
169 Возвращает Result
```

<a id="sym-346929"></a>

## UE::UAF::TUAFCoWRef::TUAFCoWRef

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFCoWRef.h, строка 173 · function

```
UE::UAF::TUAFCoWRef::TUAFCoWRef(const TUAFCoWRef<ValueType,AllocatorType> & Other)
```

AST · строки 173–182

```
175 Объявляет — uint8* CopyPtr = FAllocatorTypeTrait<AllocatorType>::Realloc(nullptr, 0, sizeof(ValueType));
176 Операция — new(CopyPtr) ValueType(*Other.GetValuePtr())
178 Записывает в ValuePtrAndFlags значение reinterpret_cast<uintptr_t>(CopyPtr)
179 Вызывает checkf((ValuePtrAndFlags & FLAGS_MASK) == 0, TEXT("Pointer must be aligned to 4 bytes to support CoW."))
180 Обновляет ValuePtrAndFlags операцией |= с IS_MUTABLE_FLAG_BIT
181 Обновляет ValuePtrAndFlags операцией |= с OWNS_MEMORY_FLAG_BIT
```

<a id="sym-346930"></a>

## UE::UAF::TUAFCoWRef::TUAFCoWRef

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFCoWRef.h, строка 186 · function

```
UE::UAF::TUAFCoWRef::TUAFCoWRef(const TUAFCoWRef<ValueType,OtherAllocatorType> & Other)
```

AST · строки 186–195

```
188 Объявляет — uint8* CopyPtr = FAllocatorTypeTrait<AllocatorType>::Realloc(nullptr, 0, sizeof(ValueType));
189 Операция — new(CopyPtr) ValueType(*Other.GetValuePtr())
191 Записывает в ValuePtrAndFlags значение reinterpret_cast<uintptr_t>(CopyPtr)
192 Вызывает checkf((ValuePtrAndFlags & FLAGS_MASK) == 0, TEXT("Pointer must be aligned to 4 bytes to support CoW."))
193 Обновляет ValuePtrAndFlags операцией |= с IS_MUTABLE_FLAG_BIT
194 Обновляет ValuePtrAndFlags операцией |= с OWNS_MEMORY_FLAG_BIT
```

<a id="sym-346931"></a>

## UE::UAF::TUAFCoWRef::TUAFCoWRef

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFCoWRef.h, строка 198 · function

```
UE::UAF::TUAFCoWRef::TUAFCoWRef(TUAFCoWRef<ValueType,AllocatorType> && Other)
```

AST · строки 198–202

```
199 Инициализирует — : ValuePtrAndFlags(Other.ValuePtrAndFlags)
201 Записывает в Other.ValuePtrAndFlags значение 0
```

<a id="sym-346932"></a>

## UE::UAF::TUAFCoWRef::~TUAFCoWRef

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFCoWRef.h, строка 205 · function

```
UE::UAF::TUAFCoWRef::~TUAFCoWRef()
```

AST · строки 205–214

```
207 Если ((ValuePtrAndFlags & OWNS_MEMORY_FLAG_BIT) != 0)
209   Объявляет — ValueType* ValuePtr = GetValuePtr();
211   Вызывает ValuePtr->~ValueType()
212   Вызывает FAllocatorTypeTrait<AllocatorType>::Realloc(reinterpret_cast<uint8*>(ValuePtr), sizeof(ValueType), 0)
```

<a id="sym-346933"></a>

## UE::UAF::TUAFCoWRef::operator =

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFCoWRef.h, строка 217 · function

```
TUAFCoWRef<ValueType,AllocatorType> & UE::UAF::TUAFCoWRef::operator =(const TUAFCoWRef<ValueType,AllocatorType> & Other)
```

Границы Ctags · строки 217–239

```
219 Если (this != &Other)
221   Если ((ValuePtrAndFlags & OWNS_MEMORY_FLAG_BIT) != 0)
223     Объявляет — ValueType* ValuePtr = GetValuePtr();
225     Вызывает ValuePtr->~ValueType()
226     Вызывает FAllocatorTypeTrait<AllocatorType>::Realloc(reinterpret_cast<uint8*>(ValuePtr), sizeof(ValueType), 0)
229   Объявляет — uint8* CopyPtr = FAllocatorTypeTrait<AllocatorType>::Realloc(nullptr, 0, sizeof(ValueType));
230   Операция — new(CopyPtr) ValueType(*Other.GetValuePtr())
232   Записывает в ValuePtrAndFlags значение reinterpret_cast<uintptr_t>(CopyPtr)
233   Вызывает checkf((ValuePtrAndFlags & FLAGS_MASK) == 0, TEXT("Pointer must be aligned to 4 bytes to support CoW."))
234   Обновляет ValuePtrAndFlags операцией |= с IS_MUTABLE_FLAG_BIT
235   Обновляет ValuePtrAndFlags операцией |= с OWNS_MEMORY_FLAG_BIT
238 Возвращает *this
```

<a id="sym-346934"></a>

## UE::UAF::TUAFCoWRef::operator =

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFCoWRef.h, строка 243 · function

```
TUAFCoWRef<ValueType,AllocatorType> & UE::UAF::TUAFCoWRef::operator =(const TUAFCoWRef<ValueType,OtherAllocatorType> & Other)
```

Границы Ctags · строки 243–262

```
245 Если ((ValuePtrAndFlags & OWNS_MEMORY_FLAG_BIT) != 0)
247   Объявляет — ValueType* ValuePtr = GetValuePtr();
249   Вызывает ValuePtr->~ValueType()
250   Вызывает FAllocatorTypeTrait<AllocatorType>::Realloc(reinterpret_cast<uint8*>(ValuePtr), sizeof(ValueType), 0)
253 Объявляет — uint8* CopyPtr = FAllocatorTypeTrait<AllocatorType>::Realloc(nullptr, 0, sizeof(ValueType));
254 Операция — new(CopyPtr) ValueType(*Other.GetValuePtr())
256 Записывает в ValuePtrAndFlags значение reinterpret_cast<uintptr_t>(CopyPtr)
257 Вызывает checkf((ValuePtrAndFlags & FLAGS_MASK) == 0, TEXT("Pointer must be aligned to 4 bytes to support CoW."))
258 Обновляет ValuePtrAndFlags операцией |= с IS_MUTABLE_FLAG_BIT
259 Обновляет ValuePtrAndFlags операцией |= с OWNS_MEMORY_FLAG_BIT
261 Возвращает *this
```

<a id="sym-346935"></a>

## UE::UAF::TUAFCoWRef::operator =

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFCoWRef.h, строка 265 · function

```
TUAFCoWRef<ValueType,AllocatorType> & UE::UAF::TUAFCoWRef::operator =(TUAFCoWRef<ValueType,AllocatorType> && Other)
```

Границы Ctags · строки 265–282

```
267 Если (this != &Other)
269   Если ((ValuePtrAndFlags & OWNS_MEMORY_FLAG_BIT) != 0)
271     Объявляет — ValueType* ValuePtr = GetValuePtr();
273     Вызывает ValuePtr->~ValueType()
274     Вызывает FAllocatorTypeTrait<AllocatorType>::Realloc(reinterpret_cast<uint8*>(ValuePtr), sizeof(ValueType), 0)
277   Записывает в ValuePtrAndFlags значение Other.ValuePtrAndFlags
278   Записывает в Other.ValuePtrAndFlags значение 0
281 Возвращает *this
```

<a id="sym-346936"></a>

## UE::UAF::TUAFCoWRef::operator =

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFCoWRef.h, строка 285 · function

```
TUAFCoWRef<ValueType,AllocatorType> & UE::UAF::TUAFCoWRef::operator =(ValueType && Value)
```

Границы Ctags · строки 285–304

```
287 Если ((ValuePtrAndFlags & OWNS_MEMORY_FLAG_BIT) != 0)
289   Объявляет — ValueType* ValuePtr = GetValuePtr();
291   Вызывает ValuePtr->~ValueType()
292   Вызывает FAllocatorTypeTrait<AllocatorType>::Realloc(reinterpret_cast<uint8*>(ValuePtr), sizeof(ValueType), 0)
295 Объявляет — uint8* CopyPtr = FAllocatorTypeTrait<AllocatorType>::Realloc(nullptr, 0, sizeof(ValueType));
296 Операция — new(CopyPtr) ValueType(MoveTemp(Value))
298 Записывает в ValuePtrAndFlags значение reinterpret_cast<uintptr_t>(CopyPtr)
299 Вызывает checkf((ValuePtrAndFlags & FLAGS_MASK) == 0, TEXT("Pointer must be aligned to 4 bytes to support CoW."))
300 Обновляет ValuePtrAndFlags операцией |= с IS_MUTABLE_FLAG_BIT
301 Обновляет ValuePtrAndFlags операцией |= с OWNS_MEMORY_FLAG_BIT
303 Возвращает *this
```

<a id="sym-346937"></a>

## UE::UAF::TUAFCoWRef::Get

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFCoWRef.h, строка 307 · function

```
const ValueType & UE::UAF::TUAFCoWRef::Get() const
```

Границы Ctags · строки 307–310

```
309 Возвращает *GetValuePtr()
```

<a id="sym-346938"></a>

## UE::UAF::TUAFCoWRef::GetMutable

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFCoWRef.h, строка 313 · function

```
ValueType & UE::UAF::TUAFCoWRef::GetMutable()
```

Границы Ctags · строки 313–317

```
315 Вызывает checkf((ValuePtrAndFlags & IS_MUTABLE_FLAG_BIT) != 0, TEXT("Attempting to get a mutable reference from an immutable CoW Ref."))
316 Возвращает *GetValuePtr()
```

<a id="sym-346939"></a>

## UE::UAF::TUAFCoWRef::ForceMutable

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFCoWRef.h, строка 320 · function

```
void UE::UAF::TUAFCoWRef::ForceMutable()
```

AST · строки 320–346

```
322 Если ((ValuePtrAndFlags & IS_MUTABLE_FLAG_BIT) != 0)
322   Операция — [[likely]] { // We are mutable, all good return; }
327 Иначе
330   Если ((ValuePtrAndFlags & OWNS_MEMORY_FLAG_BIT) != 0)
333     Обновляет ValuePtrAndFlags операцией |= с IS_MUTABLE_FLAG_BIT
334     Завершает вызов без значения
338   Объявляет — uint8* CopyPtr = FAllocatorTypeTrait<AllocatorType>::Realloc(nullptr, 0, sizeof(ValueType));
339   Операция — new(CopyPtr) ValueType(*GetValuePtr())
341   Записывает в ValuePtrAndFlags значение reinterpret_cast<uintptr_t>(CopyPtr)
342   Вызывает checkf((ValuePtrAndFlags & FLAGS_MASK) == 0, TEXT("Pointer must be aligned to 4 bytes to support CoW."))
343   Обновляет ValuePtrAndFlags операцией |= с IS_MUTABLE_FLAG_BIT
344   Обновляет ValuePtrAndFlags операцией |= с OWNS_MEMORY_FLAG_BIT
```

<a id="sym-346940"></a>

## UE::UAF::TUAFCoWRef::IsMutable

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFCoWRef.h, строка 349 · function

```
bool UE::UAF::TUAFCoWRef::IsMutable() const
```

AST · строки 349–352

```
351 Возвращает (ValuePtrAndFlags & IS_MUTABLE_FLAG_BIT) != 0
```

<a id="sym-346941"></a>

## UE::UAF::TUAFCoWRef::IsUnique

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFCoWRef.h, строка 355 · function

```
bool UE::UAF::TUAFCoWRef::IsUnique() const
```

AST · строки 355–358

```
357 Возвращает (ValuePtrAndFlags & OWNS_MEMORY_FLAG_BIT) != 0
```

<a id="sym-346942"></a>

## UE::UAF::TUAFCoWRef::GetValuePtr

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFCoWRef.h, строка 361 · function

```
ValueType * UE::UAF::TUAFCoWRef::GetValuePtr()
```

AST · строки 361–364

```
363 Возвращает reinterpret_cast<ValueType*>(ValuePtrAndFlags & VALUE_PTR_MASK)
```

<a id="sym-346943"></a>

## UE::UAF::TUAFCoWRef::GetValuePtr

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFCoWRef.h, строка 367 · function

```
const ValueType * UE::UAF::TUAFCoWRef::GetValuePtr() const
```

AST · строки 367–370

```
369 Возвращает reinterpret_cast<const ValueType*>(ValuePtrAndFlags & VALUE_PTR_MASK)
```

<a id="sym-346944"></a>

## UE::UAF::FindMutableCoWRef

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFCoWRef.h, строка 373 · function

```
TUAFCoWRef<ValueType,AllocatorType> & UE::UAF::FindMutableCoWRef(TUAFCoWRef<ValueType,AllocatorType> & Arg0,TUAFCoWRef<ValueType,AllocatorType> & Arg1)
```

Границы Ctags · строки 373–393

```
375 Если (Arg0.IsMutable())
377   Возвращает Arg0
380 Если (Arg1.IsMutable())
382   Возвращает Arg1
385 Если (Arg0.IsUnique())
387   Вызывает Arg0.ForceMutable()
388   Возвращает Arg0
391 Вызывает Arg1.ForceMutable()
392 Возвращает Arg1
```

<a id="sym-346945"></a>

## UE::UAF::GetStackTypeID

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFStack.h, строка 25 · function

```
uint32 UE::UAF::GetStackTypeID()
```

AST · строки 25–29

```
27 Операция — static_assert(false, "Not implemented! See UE_UAF_REGISTER_STACK_TYPE for details and register your type");
28 Возвращает 0
```

<a id="sym-346946"></a>

## UE::UAF::FUAFStackName::FUAFStackName

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFStack.h, строка 40 · function

```
UE::UAF::FUAFStackName::FUAFStackName(const FName & InName)
```

AST · строки 40–44

```
41 Инициализирует — : Name(InName) , NameHash(GetTypeHash(InName))
43 Пустое тело функции.
```

<a id="sym-346947"></a>

## UE::UAF::FUAFStackName::GetName

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFStack.h, строка 47 · prototype

```
const FName & UE::UAF::FUAFStackName::GetName() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346963)

Комментарий исходника

```
Returns the stack name
```

<a id="sym-346948"></a>

## UE::UAF::FUAFStackName::GetNameHash

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFStack.h, строка 50 · prototype

```
uint32 UE::UAF::FUAFStackName::GetNameHash() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346964)

Комментарий исходника

```
Returns the stack name hash
```

<a id="sym-346949"></a>

## UE::UAF::FUAFStack::~FUAFStack

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFStack.h, строка 70 · prototype

```
UE::UAF::FUAFStack::~FUAFStack()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-346950"></a>

## UE::UAF::FUAFStack::GetName

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFStack.h, строка 73 · prototype

```
const FName & UE::UAF::FUAFStack::GetName() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346965)

Комментарий исходника

```
Returns the stack name
```

<a id="sym-346951"></a>

## UE::UAF::FUAFStack::Num

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFStack.h, строка 76 · prototype

```
uint32 UE::UAF::FUAFStack::Num() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346966)

Комментарий исходника

```
Returns the number of stack entries
```

<a id="sym-346952"></a>

## UE::UAF::FUAFStack::IsEmpty

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFStack.h, строка 79 · prototype

```
bool UE::UAF::FUAFStack::IsEmpty() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346967)

Комментарий исходника

```
Returns whether or not the stack is empty
```

<a id="sym-346953"></a>

## UE::UAF::FUAFStack::GetTypeID

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFStack.h, строка 82 · prototype

```
uint32 UE::UAF::FUAFStack::GetTypeID() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346968)

Комментарий исходника

```
Returns the stack type ID
```

<a id="sym-346954"></a>

## UE::UAF::FUAFStack::FEntryHeader::GetValuePtr

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFStack.h, строка 98 · prototype

```
void * UE::UAF::FUAFStack::FEntryHeader::GetValuePtr()
```

[Разбор связанной реализации](symbols-0347.md#sym-346970)

<a id="sym-346955"></a>

## UE::UAF::FUAFStack::FEntryHeader::GetValuePtr

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFStack.h, строка 99 · prototype

```
const void * UE::UAF::FUAFStack::FEntryHeader::GetValuePtr() const
```

[Разбор связанной реализации](symbols-0347.md#sym-346971)

<a id="sym-346956"></a>

## UE::UAF::FUAFStack::FUAFStack

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFStack.h, строка 102 · prototype

```
UE::UAF::FUAFStack::FUAFStack(const FUAFStackName & Name,uint32 TypeID)
```

[Разбор связанной реализации](symbols-0347.md#sym-346969)

<a id="sym-346957"></a>

## UE::UAF::FUAFStack::PeekImpl

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFStack.h, строка 103 · prototype

```
UE_API const FEntryHeader * UE::UAF::FUAFStack::PeekImpl(uint32 OffsetFromTop) const
```

Реализация для этой записи пока не установлена.

<a id="sym-346958"></a>

## UE::UAF::TUAFStack::TUAFStack

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFStack.h, строка 132 · prototype

```
UE::UAF::TUAFStack::TUAFStack(const FUAFStackName & Name)
```

[Разбор связанной реализации](symbols-0347.md#sym-346972)

Комментарий исходника

```
Constructs a named stack
```

<a id="sym-346959"></a>

## UE::UAF::TUAFStack::Push

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFStack.h, строка 136 · prototype

```
void UE::UAF::TUAFStack::Push(ValueType && Value)
```

[Разбор связанной реализации](symbols-0347.md#sym-346974)

Комментарий исходника

```
Pushes a new value onto the stack
```

<a id="sym-346960"></a>

## UE::UAF::TUAFStack::Pop

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFStack.h, строка 139 · prototype

```
ValueType UE::UAF::TUAFStack::Pop()
```

[Разбор связанной реализации](symbols-0347.md#sym-346975)

Комментарий исходника

```
Pops and returns a value from the stack
```

<a id="sym-346961"></a>

## UE::UAF::TUAFStack::Peek

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFStack.h, строка 142 · prototype

```
const ValueType * UE::UAF::TUAFStack::Peek(uint32 OffsetFromTop=0) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346976)

Комментарий исходника

```
Peeks at an element with the specified offset from the top and returns it
```

<a id="sym-346962"></a>

## UE::UAF::TUAFStack::PeekMutable

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFStack.h, строка 143 · prototype

```
ValueType * UE::UAF::TUAFStack::PeekMutable(uint32 OffsetFromTop=0)
```

[Разбор связанной реализации](symbols-0347.md#sym-346977)

Комментарий исходника

```
Peeks at an element with the specified offset from the top and returns it
```

<a id="sym-346963"></a>

## UE::UAF::FUAFStackName::GetName

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFStack.h, строка 149 · function

```
const FName & UE::UAF::FUAFStackName::GetName() const
```

Границы Ctags · строки 149–152

```
151 Возвращает Name
```

<a id="sym-346964"></a>

## UE::UAF::FUAFStackName::GetNameHash

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFStack.h, строка 154 · function

```
uint32 UE::UAF::FUAFStackName::GetNameHash() const
```

AST · строки 154–157

```
156 Возвращает NameHash
```

<a id="sym-346965"></a>

## UE::UAF::FUAFStack::GetName

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFStack.h, строка 159 · function

```
const FName & UE::UAF::FUAFStack::GetName() const
```

Возвращает результат Name.GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 159–162

```
161 Возвращает Name.GetName()
```

<a id="sym-346966"></a>

## UE::UAF::FUAFStack::Num

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFStack.h, строка 164 · function

```
uint32 UE::UAF::FUAFStack::Num() const
```

AST · строки 164–167

```
166 Возвращает NumEntries
```

<a id="sym-346967"></a>

## UE::UAF::FUAFStack::IsEmpty

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFStack.h, строка 169 · function

```
bool UE::UAF::FUAFStack::IsEmpty() const
```

Результат определяет оператор == для левого операнда Top и правого операнда nullptr.

AST · строки 169–172

```
171 Возвращает Top == nullptr
```

<a id="sym-346968"></a>

## UE::UAF::FUAFStack::GetTypeID

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFStack.h, строка 174 · function

```
uint32 UE::UAF::FUAFStack::GetTypeID() const
```

AST · строки 174–177

```
176 Возвращает TypeID
```

<a id="sym-346969"></a>

## UE::UAF::FUAFStack::FUAFStack

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFStack.h, строка 179 · function

```
UE::UAF::FUAFStack::FUAFStack(const FUAFStackName & InName,uint32 InTypeID)
```

AST · строки 179–183

```
180 Инициализирует — : Name(InName) , TypeID(InTypeID)
182 Пустое тело функции.
```

<a id="sym-346970"></a>

## UE::UAF::FUAFStack::FEntryHeader::GetValuePtr

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFStack.h, строка 185 · function

```
void * UE::UAF::FUAFStack::FEntryHeader::GetValuePtr()
```

Границы Ctags · строки 185–188

```
187 Возвращает reinterpret_cast<uint8*>(this) + Offset
```

<a id="sym-346971"></a>

## UE::UAF::FUAFStack::FEntryHeader::GetValuePtr

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFStack.h, строка 190 · function

```
const void * UE::UAF::FUAFStack::FEntryHeader::GetValuePtr() const
```

Границы Ctags · строки 190–193

```
192 Возвращает reinterpret_cast<const uint8*>(this) + Offset
```

<a id="sym-346972"></a>

## UE::UAF::TUAFStack::TUAFStack

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFStack.h, строка 196 · function

```
UE::UAF::TUAFStack::TUAFStack(const FUAFStackName & Name)
```

AST · строки 196–199

```
197 Инициализирует — : FUAFStack(Name, GetStackTypeID<ValueType>())
198 Пустое тело функции.
```

<a id="sym-346973"></a>

## UE::UAF::TUAFStack::~TUAFStack

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFStack.h, строка 202 · function

```
UE::UAF::TUAFStack::~TUAFStack()
```

AST · строки 202–214

```
204 Объявляет — FEntryHeader* EntryHeader = Top;
205 Цикл с условием — while (EntryHeader != nullptr)
207   Объявляет — FEntryHeader* PrevEntryHeader = EntryHeader->PrevTop;
209   Вызывает static_cast<ValueType*>(EntryHeader->GetValuePtr())->~ValueType()
210   Вызывает FMemory::Free(EntryHeader)
212   Записывает в EntryHeader значение PrevEntryHeader
```

<a id="sym-346974"></a>

## UE::UAF::TUAFStack::Push

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFStack.h, строка 217 · function

```
void UE::UAF::TUAFStack::Push(ValueType && Value)
```

AST · строки 217–236

```
219 Вызывает checkf(TypeID == GetStackTypeID<ValueType>(), TEXT("Type mismatch! This stack is being queried with a different type than it was created with."))
221 Объявляет — constexpr uint32 MinAlign = alignof(ValueType) < alignof(FEntryHeader) ? alignof(FEntryHeader) : alignof(ValueType);
222 Объявляет — const uint32 EntryOffset = Align(sizeof(FEntryHeader), alignof(ValueType));
223 Объявляет — const uint32 AllocationSize = EntryOffset + sizeof(ValueType);
225 Объявляет — FEntryHeader* EntryHeader = static_cast<FEntryHeader*>(FMemory::Malloc(AllocationSize, MinAlign));
226 Записывает в EntryHeader->PrevTop значение Top
227 Записывает в EntryHeader->Size значение AllocationSize
228 Записывает в EntryHeader->Offset значение EntryOffset
231 Объявляет — ValueType* ValuePtr = static_cast<ValueType*>(EntryHeader->GetValuePtr());
232 Операция — new(ValuePtr) ValueType(MoveTemp(Value))
234 Записывает в Top значение EntryHeader
235 Операция — NumEntries++
```

<a id="sym-346975"></a>

## UE::UAF::TUAFStack::Pop

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFStack.h, строка 239 · function

```
ValueType UE::UAF::TUAFStack::Pop()
```

AST · строки 239–256

```
241 Вызывает checkf(TypeID == GetStackTypeID<ValueType>(), TEXT("Type mismatch! This stack is being queried with a different type than it was created with."))
242 Вызывает checkf(Top != nullptr, TEXT("Attempting to pop an element from an empty stack."))
244 Объявляет — FEntryHeader* EntryHeader = Top;
245 Записывает в Top значение EntryHeader->PrevTop
246 Операция — NumEntries--
248 Объявляет — ValueType* ValuePtr = static_cast<ValueType*>(EntryHeader->GetValuePtr());
250 Объявляет — ValueType Result = MoveTemp(*ValuePtr);
252 Вызывает ValuePtr->~ValueType()
253 Вызывает FMemory::Free(EntryHeader)
255 Возвращает Result
```

<a id="sym-346976"></a>

## UE::UAF::TUAFStack::Peek

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFStack.h, строка 259 · function

```
const ValueType * UE::UAF::TUAFStack::Peek(uint32 OffsetFromTop) const
```

AST · строки 259–265

```
261 Вызывает checkf(TypeID == GetStackTypeID<ValueType>(), TEXT("Type mismatch! This stack is being queried with a different type than it was created with."))
262 Вызывает checkf(Top != nullptr, TEXT("Attempting to peek at an element from an empty stack."))
264 Возвращает static_cast<const ValueType*>(PeekImpl(OffsetFromTop)->GetValuePtr())
```

<a id="sym-346977"></a>

## UE::UAF::TUAFStack::PeekMutable

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNode/Public/UAF/UAFStack.h, строка 268 · function

```
ValueType * UE::UAF::TUAFStack::PeekMutable(uint32 OffsetFromTop)
```

AST · строки 268–274

```
270 Вызывает checkf(TypeID == GetStackTypeID<ValueType>(), TEXT("Type mismatch! This stack is being queried with a different type than it was created with."))
271 Вызывает checkf(Top != nullptr, TEXT("Attempting to peek at an element from an empty stack."))
273 Возвращает static_cast<ValueType*>(const_cast<FEntryHeader*>(PeekImpl(OffsetFromTop))->GetValuePtr())
```

<a id="sym-346978"></a>

## FUAFAnimNodeAnalyzer::FUAFAnimNodeAnalyzer

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeAnalyzer.cpp, строка 14 · function

```
FUAFAnimNodeAnalyzer::FUAFAnimNodeAnalyzer(TraceServices::IAnalysisSession & InSession,FUAFAnimNodeProvider & InProvider)
```

AST · строки 14–18

```
15 Инициализирует — : Session(InSession) , Provider(InProvider)
17 Пустое тело функции.
```

<a id="sym-346979"></a>

## FUAFAnimNodeAnalyzer::OnAnalysisBegin

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeAnalyzer.cpp, строка 20 · function

```
void FUAFAnimNodeAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 20–27

```
22 Объявляет — auto& Builder = Context.InterfaceBuilder;
24 Вызывает Builder.RouteEvent(RouteId_AnimOpList, "UAFAnimNode", "AnimOpList")
25 Вызывает Builder.RouteEvent(RouteId_AnimNodeUpdate, "UAFAnimNode", "AnimNodeUpdate")
26 Вызывает Builder.RouteEvent(RouteId_AnimNodeValue, "UAFAnimNode", "AnimNodeValue")
```

<a id="sym-346980"></a>

## FUAFAnimNodeAnalyzer::OnEvent

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeAnalyzer.cpp, строка 29 · function

```
bool FUAFAnimNodeAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 29–79

```
31 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FUAFAnimNodeAnalyzer"))
33 Объявляет — TraceServices::FProviderEditScopeLock ProviderEditScope(Provider);
35 Объявляет — const auto& EventData = Context.EventData;
36 Выбор ветви — switch (RouteId)
38   Ветка RouteId_AnimOpList
40     Объявляет — uint64 OuterObjectId = EventData.GetValue<uint64>("OuterObjectId");
41     Объявляет — uint64 GraphInstanceId = EventData.GetValue<uint64>("InstanceId");
42     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
43     Объявляет — double RecordingTime = EventData.GetValue<double>("RecordingTime");
45     Объявляет — TArrayView<const uint8> ListData = EventData.GetArrayView<uint8>("ListData");
47     Вызывает Provider.AppendAnimOpList(Context.EventTime.AsSeconds(Cycle), RecordingTime, OuterObjectId, GraphInstanceId, ListData)
48     Выходит из ближайшего цикла или switch — break;
50   Ветка RouteId_AnimNodeUpdate
52     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
53     Объявляет — double RecordingTime = EventData.GetValue<double>("RecordingTime");
54     Объявляет — uint64 RootGraphId = EventData.GetValue<uint64>("RootGraphId");
55     Объявляет — uint64 NodeId = EventData.GetValue<uint64>("NodeId");
56     Объявляет — uint64 ParentNodeId = EventData.GetValue<uint64>("ParentNodeId");
57     Объявляет — float TotalWeight = EventData.GetValue<float>("TotalWeight");
59     Вызывает Provider.AppendAnimNodeUpdate(Context.EventTime.AsSeconds(Cycle), RecordingTime, RootGraphId, NodeId, ParentNodeId, TotalWeight)
60     Выходит из ближайшего цикла или switch — break;
62   Ветка RouteId_AnimNodeValue
64     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
65     Объявляет — double RecordingTime = EventData.GetValue<double>("RecordingTime");
66     Объявляет — uint64 RootGraphId = EventData.GetValue<uint64>("RootGraphId");
67     Объявляет — uint64 NodeId = EventData.GetValue<uint64>("NodeId");
68     Объявляет — uint32 NameId = EventData.GetValue<uint32>("NameId");
69     Объявляет — uint8 Type = EventData.GetValue<uint8>("Type");
70     Объявляет — uint64 StructType = EventData.GetValue<uint64>("StructType");
71     Объявляет — TArrayView<const uint8> Value = EventData.GetArrayView<uint8>("Value");
72     Вызывает Provider.AppendAnimNodeValue(Context.EventTime.AsSeconds(Cycle), RecordingTime, RootGraphId, NodeId, Type, StructType, NameId, Value)
73     Выходит из ближайшего цикла или switch — break;
78 Возвращает true
```

<a id="sym-346981"></a>

## FUAFAnimNodeAnalyzer::FUAFAnimNodeAnalyzer

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeAnalyzer.h, строка 13 · prototype

```
FUAFAnimNodeAnalyzer::FUAFAnimNodeAnalyzer(TraceServices::IAnalysisSession & InSession,FUAFAnimNodeProvider & InProvider)
```

[Разбор связанной реализации](symbols-0347.md#sym-346978)

<a id="sym-346982"></a>

## FUAFAnimNodeAnalyzer::OnAnalysisBegin

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeAnalyzer.h, строка 15 · prototype

```
void FUAFAnimNodeAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0347.md#sym-346979)

<a id="sym-346983"></a>

## FUAFAnimNodeAnalyzer::OnAnalysisEnd

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeAnalyzer.h, строка 16 · function

```
void FUAFAnimNodeAnalyzer::OnAnalysisEnd()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-346984"></a>

## FUAFAnimNodeAnalyzer::OnEvent

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeAnalyzer.h, строка 17 · prototype

```
bool FUAFAnimNodeAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0347.md#sym-346980)

<a id="sym-346985"></a>

## FUAFAnimNodeProvider::FUAFAnimNodeProvider

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeProvider.cpp, строка 17 · function

```
FUAFAnimNodeProvider::FUAFAnimNodeProvider(TraceServices::IAnalysisSession & InSession)
```

AST · строки 17–20

```
18 Инициализирует — : Session(InSession)
19 Пустое тело функции.
```

<a id="sym-346986"></a>

## FUAFAnimNodeProvider::AppendAnimOpList

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeProvider.cpp, строка 22 · function

```
void FUAFAnimNodeProvider::AppendAnimOpList(double ProfileTime,double RecordingTime,uint64 OuterObjectId,uint64 GraphInstanceId,const TArrayView<const uint8> & ListData)
```

AST · строки 22–41

```
24 Вызывает EditAccessCheck()
26 Вызывает EvaluationGraphs.Add(OuterObjectId, GraphInstanceId)
28 Объявляет — const TSharedRef<FAnimOpData>* Data = AnimOpData.Find(GraphInstanceId);
29 Если (Data == nullptr)
31   Объявляет — TSharedRef<FAnimOpData> NewData = MakeShared<FAnimOpData>(Session);
32   Записывает в NewData->GraphInstanceId значение GraphInstanceId
33   Вызывает AnimOpData.Add(GraphInstanceId, NewData)
34   Записывает в Data значение AnimOpData.Find(GraphInstanceId)
37 Если (!ListData.IsEmpty())
39   Вызывает (*Data)->AnimOpTimeline.AppendEvent(ProfileTime, TArray<uint8>(ListData))
```

<a id="sym-346987"></a>

## FUAFAnimNodeProvider::AppendAnimNodeUpdate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeProvider.cpp, строка 43 · function

```
void FUAFAnimNodeProvider::AppendAnimNodeUpdate(double ProfileTime,double RecordingTime,uint64 RootGraphId,uint64 NodeId,uint64 ParentNodeId,float TotalWeight)
```

AST · строки 43–57

```
45 Вызывает EditAccessCheck()
47 Объявляет — const TSharedRef<FAnimNodeUpdateTimelineData>* Data = AnimNodeUpdateTimelineData.Find(RootGraphId);
48 Если (Data == nullptr)
50   Объявляет — TSharedRef<FAnimNodeUpdateTimelineData> NewData = MakeShared<FAnimNodeUpdateTimelineData>(Session);
51   Записывает в NewData->GraphInstanceId значение RootGraphId
52   Вызывает AnimNodeUpdateTimelineData.Add(RootGraphId, NewData)
53   Записывает в Data значение AnimNodeUpdateTimelineData.Find(RootGraphId)
56 Вызывает (*Data)->NodeUpdateTimeline.AppendEvent(ProfileTime, { ProfileTime, RecordingTime, ParentNodeId, NodeId, TotalWeight })
```

<a id="sym-346988"></a>

## FUAFAnimNodeProvider::AppendAnimNodeValue

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeProvider.cpp, строка 60 · function

```
void FUAFAnimNodeProvider::AppendAnimNodeValue(double ProfileTime,double RecordingTime,uint64 RootGraphId,uint64 NodeId,uint8 Type,uint64 StructType,uint32 NameId,TConstArrayView<uint8> Value)
```

AST · строки 60–93

```
62 Вызывает EditAccessCheck()
64 Объявляет — const TSharedRef<FAnimNodeValueTimelineData>* Data = AnimNodeValueTimelineData.Find(RootGraphId);
65 Если (Data == nullptr)
67   Объявляет — TSharedRef<FAnimNodeValueTimelineData> NewData = MakeShared<FAnimNodeValueTimelineData>(Session);
68   Записывает в NewData->GraphInstanceId значение RootGraphId
69   Вызывает AnimNodeValueTimelineData.Add(RootGraphId, NewData)
70   Записывает в Data значение AnimNodeValueTimelineData.Find(RootGraphId)
73 Объявляет — FAnimNodeValueData ValueData;
75 Записывает в ValueData.ProfileTime значение ProfileTime
76 Записывает в ValueData.RecordingTime значение RecordingTime
77 Записывает в ValueData.NodeId значение NodeId
78 Записывает в ValueData.NameId значение NameId
79 Записывает в ValueData.Type значение Type
80 Если (StructType != 0)
82   Если (const IGameplayProvider* GameplayProvider = Session.ReadProvider<IGameplayProvider>("GameplayProvider"))
84     Вызывает GameplayProvider->BeginRead()
85     Объявляет — const FObjectInfo& StructInfo = GameplayProvider->GetObjectInfo(StructType);
86     Вызывает GameplayProvider->EndRead()
87     Записывает в ValueData.StructType значение FindObject<UScriptStruct>(nullptr, StructInfo.PathName)
90 Записывает в ValueData.Value значение Value
92 Вызывает (*Data)->NodeValueTimeline.AppendEvent(ProfileTime, ValueData)
```

<a id="sym-346989"></a>

## FUAFAnimNodeProvider::GetAnimOpData

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeProvider.cpp, строка 95 · function

```
const FAnimOpData * FUAFAnimNodeProvider::GetAnimOpData(uint64 GraphInstanceId) const
```

AST · строки 95–105

```
97 Вызывает ReadAccessCheck()
99 Объявляет — const TSharedRef<FAnimOpData>* Data = AnimOpData.Find(GraphInstanceId);
100 Если (Data)
102   Возвращает &**Data
104 Возвращает nullptr
```

<a id="sym-346990"></a>

## FUAFAnimNodeProvider::GetAnimNodeTimelineData

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeProvider.cpp, строка 107 · function

```
const FAnimNodeUpdateTimelineData * FUAFAnimNodeProvider::GetAnimNodeTimelineData(uint64 GraphInstanceId) const
```

AST · строки 107–118

```
109 Вызывает ReadAccessCheck()
111 Объявляет — const TSharedRef<FAnimNodeUpdateTimelineData>* Data = AnimNodeUpdateTimelineData.Find(GraphInstanceId);
112 Если (Data)
114   Возвращает &Data->Get()
117 Возвращает nullptr
```

<a id="sym-346991"></a>

## FUAFAnimNodeProvider::GetAnimNodeValueTimelineData

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeProvider.cpp, строка 120 · function

```
const FAnimNodeValueTimelineData * FUAFAnimNodeProvider::GetAnimNodeValueTimelineData(uint64 GraphInstanceId) const
```

AST · строки 120–131

```
122 Вызывает ReadAccessCheck()
124 Объявляет — const TSharedRef<FAnimNodeValueTimelineData>* Data = AnimNodeValueTimelineData.Find(GraphInstanceId);
125 Если (Data)
127   Возвращает &Data->Get()
130 Возвращает nullptr
```

<a id="sym-346992"></a>

## FUAFAnimNodeProvider::EnumerateEvaluationGraphs

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeProvider.cpp, строка 133 · function

```
void FUAFAnimNodeProvider::EnumerateEvaluationGraphs(uint64 OuterObjectId,TFunctionRef<void (uint64 GraphInstanceId)> Callback) const
```

AST · строки 133–144

```
135 Вызывает ReadAccessCheck()
137 Объявляет — TArray<uint64> GraphIds;
138 Вызывает EvaluationGraphs.MultiFind(OuterObjectId, GraphIds)
140 Перебор — for (uint64 GraphId : GraphIds)
142   Вызывает Callback(GraphId)
```

<a id="sym-346993"></a>

## FAnimOpData::FAnimOpData

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeProvider.h, строка 30 · function

```
FAnimOpData::FAnimOpData(TraceServices::IAnalysisSession & Session)
```

AST · строки 30–35

```
31 Инициализирует — : GraphInstanceId(0), AnimOpTimeline(Session.GetLinearAllocator())
34 Пустое тело функции.
```

<a id="sym-346994"></a>

## FAnimNodeUpdateTimelineData::FAnimNodeUpdateTimelineData

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeProvider.h, строка 52 · function

```
FAnimNodeUpdateTimelineData::FAnimNodeUpdateTimelineData(TraceServices::IAnalysisSession & Session)
```

AST · строки 52–56

```
53 Инициализирует — : GraphInstanceId(0), NodeUpdateTimeline(Session.GetLinearAllocator())
55 Пустое тело функции.
```

<a id="sym-346995"></a>

## FAnimNodeValueTimelineData::FAnimNodeValueTimelineData

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeProvider.h, строка 76 · function

```
FAnimNodeValueTimelineData::FAnimNodeValueTimelineData(TraceServices::IAnalysisSession & Session)
```

AST · строки 76–80

```
77 Инициализирует — : GraphInstanceId(0), NodeValueTimeline(Session.GetLinearAllocator())
79 Пустое тело функции.
```

<a id="sym-346996"></a>

## FUAFAnimNodeProvider::FUAFAnimNodeProvider

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeProvider.h, строка 91 · prototype

```
FUAFAnimNodeProvider::FUAFAnimNodeProvider(TraceServices::IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-0347.md#sym-346985)

<a id="sym-346997"></a>

## FUAFAnimNodeProvider::BeginRead

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeProvider.h, строка 94 · function

```
void FUAFAnimNodeProvider::BeginRead() const
```

Передаёт управление Lock.BeginRead с аргументами TraceServices::GUAFAnimNodeProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает Lock.BeginRead(TraceServices::GUAFAnimNodeProviderLockState)
```

<a id="sym-346998"></a>

## FUAFAnimNodeProvider::EndRead

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeProvider.h, строка 99 · function

```
void FUAFAnimNodeProvider::EndRead() const
```

Передаёт управление Lock.EndRead с аргументами TraceServices::GUAFAnimNodeProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 99–102

```
101 Вызывает Lock.EndRead(TraceServices::GUAFAnimNodeProviderLockState)
```

<a id="sym-346999"></a>

## FUAFAnimNodeProvider::ReadAccessCheck

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeProvider.h, строка 104 · function

```
void FUAFAnimNodeProvider::ReadAccessCheck() const
```

Передаёт управление Lock.ReadAccessCheck с аргументами TraceServices::GUAFAnimNodeProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает Lock.ReadAccessCheck(TraceServices::GUAFAnimNodeProviderLockState)
```

<a id="sym-347000"></a>

## FUAFAnimNodeProvider::BeginEdit

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeProvider.h, строка 110 · function

```
void FUAFAnimNodeProvider::BeginEdit() const
```

Передаёт управление Lock.BeginWrite с аргументами TraceServices::GUAFAnimNodeProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает Lock.BeginWrite(TraceServices::GUAFAnimNodeProviderLockState)
```

