# Записи 997001–998000

[По модулям](README.md) · [Предыдущий том](symbols-0997.md) · [Следующий том](symbols-0999.md)

<a id="sym-997001"></a>

## FAnimBlueprintCompilerContext::CopyTermDefaultsToDefaultObject

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 67 · prototype

```
void FAnimBlueprintCompilerContext::CopyTermDefaultsToDefaultObject(UObject * DefaultObject)
```

[Разбор связанной реализации](symbols-0997.md#sym-996948)

<a id="sym-997002"></a>

## FAnimBlueprintCompilerContext::PostCompile

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 68 · prototype

```
void FAnimBlueprintCompilerContext::PostCompile()
```

[Разбор связанной реализации](symbols-0997.md#sym-996969)

<a id="sym-997003"></a>

## FAnimBlueprintCompilerContext::PostCompileDiagnostics

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 69 · prototype

```
void FAnimBlueprintCompilerContext::PostCompileDiagnostics()
```

[Разбор связанной реализации](symbols-0997.md#sym-996970)

<a id="sym-997004"></a>

## FAnimBlueprintCompilerContext::EnsureProperGeneratedClass

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 70 · prototype

```
void FAnimBlueprintCompilerContext::EnsureProperGeneratedClass(UClass * & TargetClass)
```

[Разбор связанной реализации](symbols-0997.md#sym-996957)

<a id="sym-997005"></a>

## FAnimBlueprintCompilerContext::CleanAndSanitizeClass

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 71 · prototype

```
void FAnimBlueprintCompilerContext::CleanAndSanitizeClass(UBlueprintGeneratedClass * ClassToClean,UObject * & InOldCDO)
```

[Разбор связанной реализации](symbols-0997.md#sym-996964)

<a id="sym-997006"></a>

## FAnimBlueprintCompilerContext::FinishCompilingClass

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 72 · prototype

```
void FAnimBlueprintCompilerContext::FinishCompilingClass(UClass * Class)
```

[Разбор связанной реализации](symbols-0997.md#sym-996966)

<a id="sym-997007"></a>

## FAnimBlueprintCompilerContext::PrecompileFunction

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 73 · prototype

```
void FAnimBlueprintCompilerContext::PrecompileFunction(FKismetFunctionContext & Context,EInternalCompilerFlags InternalFlags)
```

[Разбор связанной реализации](symbols-0997.md#sym-996976)

<a id="sym-997008"></a>

## FAnimBlueprintCompilerContext::SetCalculatedMetaDataAndFlags

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 74 · prototype

```
void FAnimBlueprintCompilerContext::SetCalculatedMetaDataAndFlags(UFunction * Function,UK2Node_FunctionEntry * EntryNode,const UEdGraphSchema_K2 * Schema)
```

[Разбор связанной реализации](symbols-0997.md#sym-996978)

<a id="sym-997009"></a>

## FAnimBlueprintCompilerContext::ShouldForceKeepNode

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 75 · prototype

```
bool FAnimBlueprintCompilerContext::ShouldForceKeepNode(const UEdGraphNode * Node) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996934)

<a id="sym-997010"></a>

## FAnimBlueprintCompilerContext::PostExpansionStep

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 76 · prototype

```
void FAnimBlueprintCompilerContext::PostExpansionStep(const UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-0997.md#sym-996935)

<a id="sym-997011"></a>

## FAnimBlueprintCompilerContext::PreCompileUpdateBlueprintOnLoad

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 77 · prototype

```
void FAnimBlueprintCompilerContext::PreCompileUpdateBlueprintOnLoad(UBlueprint * BP)
```

[Разбор связанной реализации](symbols-0997.md#sym-996991)

<a id="sym-997012"></a>

## FAnimBlueprintCompilerContext::GetNewAnimBlueprintClass

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 141 · function

```
UAnimBlueprintGeneratedClass * FAnimBlueprintCompilerContext::GetNewAnimBlueprintClass() const
```

AST · строки 141–141

```
141 Возвращает CastChecked<UAnimBlueprintGeneratedClass>(NewClass)
```

<a id="sym-997013"></a>

## FAnimBlueprintCompilerContext::ForAllSubGraphs

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 144 · prototype

```
void FAnimBlueprintCompilerContext::ForAllSubGraphs(UEdGraph * InGraph,TFunctionRef<void (UEdGraph *)> InPerGraphFunction)
```

[Разбор связанной реализации](symbols-0997.md#sym-996925)

Комментарий исходника

```
Run a function on the passed-in graph and each subgraph of it
```

<a id="sym-997014"></a>

## FAnimBlueprintCompilerContext::PruneIsolatedAnimationNodes

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 147 · prototype

```
void FAnimBlueprintCompilerContext::PruneIsolatedAnimationNodes(const TArray<UAnimGraphNode_Base * > & RootSet,TArray<UAnimGraphNode_Base * > & GraphNodes)
```

[Разбор связанной реализации](symbols-0997.md#sym-996937)

Комментарий исходника

```
Prunes any nodes that aren't reachable via a pose link
```

<a id="sym-997015"></a>

## FAnimBlueprintCompilerContext::ProcessAnimationNode

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 150 · prototype

```
void FAnimBlueprintCompilerContext::ProcessAnimationNode(UAnimGraphNode_Base * VisualAnimNode)
```

[Разбор связанной реализации](symbols-0997.md#sym-996929)

Комментарий исходника

```
Compiles one animation node
```

<a id="sym-997016"></a>

## FAnimBlueprintCompilerContext::GatherFoldRecordsForAnimationNode

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 153 · prototype

```
void FAnimBlueprintCompilerContext::GatherFoldRecordsForAnimationNode(const UScriptStruct * InNodeType,FStructProperty * InNodeProperty,UAnimGraphNode_Base * InVisualAnimNode)
```

[Разбор связанной реализации](symbols-0997.md#sym-996932)

Комментарий исходника

```
Called during ProcessAnimationNode - gather property folding records for the node
```

<a id="sym-997017"></a>

## FAnimBlueprintCompilerContext::ProcessAllAnimationNodes

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 156 · prototype

```
void FAnimBlueprintCompilerContext::ProcessAllAnimationNodes()
```

[Разбор связанной реализации](symbols-0997.md#sym-996944)

Комментарий исходника

```
Compiles an entire animation graph
```

<a id="sym-997018"></a>

## FAnimBlueprintCompilerContext::ProcessAnimationNodes

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 159 · prototype

```
void FAnimBlueprintCompilerContext::ProcessAnimationNodes(TArray<UAnimGraphNode_Base * > & AnimNodeList)
```

[Разбор связанной реализации](symbols-0997.md#sym-996940)

Комментарий исходника

```
Processes all the supplied anim nodes
```

<a id="sym-997019"></a>

## FAnimBlueprintCompilerContext::ProcessExtensions

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 162 · prototype

```
void FAnimBlueprintCompilerContext::ProcessExtensions()
```

[Разбор связанной реализации](symbols-0997.md#sym-996930)

Комментарий исходника

```
Process all the requested extensions
```

<a id="sym-997020"></a>

## FAnimBlueprintCompilerContext::GetLinkedAnimNodes

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 165 · prototype

```
void FAnimBlueprintCompilerContext::GetLinkedAnimNodes(UAnimGraphNode_Base * InGraphNode,TArray<UAnimGraphNode_Base * > & LinkedAnimNodes) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996941)

Комментарий исходника

```
Gets all anim graph nodes that are piped into the provided node (traverses input pins)
```

<a id="sym-997021"></a>

## FAnimBlueprintCompilerContext::GetLinkedAnimNodes_TraversePin

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 166 · prototype

```
void FAnimBlueprintCompilerContext::GetLinkedAnimNodes_TraversePin(UEdGraphPin * InPin,TArray<UAnimGraphNode_Base * > & LinkedAnimNodes) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996942)

<a id="sym-997022"></a>

## FAnimBlueprintCompilerContext::GetLinkedAnimNodes_ProcessAnimNode

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 167 · prototype

```
void FAnimBlueprintCompilerContext::GetLinkedAnimNodes_ProcessAnimNode(UAnimGraphNode_Base * AnimNode,TArray<UAnimGraphNode_Base * > & LinkedAnimNodes) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996943)

<a id="sym-997023"></a>

## FAnimBlueprintCompilerContext::GetAllocationIndexOfNode

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 170 · prototype

```
int32 FAnimBlueprintCompilerContext::GetAllocationIndexOfNode(UAnimGraphNode_Base * VisualAnimNode)
```

[Разбор связанной реализации](symbols-0997.md#sym-996933)

Комментарий исходника

```
Returns the allocation index of the specified node, processing it if it was pending
```

<a id="sym-997024"></a>

## FAnimBlueprintCompilerContext::CreateAnimGraphStubFunctions

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 173 · prototype

```
void FAnimBlueprintCompilerContext::CreateAnimGraphStubFunctions()
```

[Разбор связанной реализации](symbols-0997.md#sym-996971)

Комментарий исходника

```
Create transient stub functions for each anim graph we are compiling
```

<a id="sym-997025"></a>

## FAnimBlueprintCompilerContext::DestroyAnimGraphStubFunctions

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 176 · prototype

```
void FAnimBlueprintCompilerContext::DestroyAnimGraphStubFunctions()
```

[Разбор связанной реализации](symbols-0997.md#sym-996974)

Комментарий исходника

```
Clean up transient stub functions
```

<a id="sym-997026"></a>

## FAnimBlueprintCompilerContext::ExpandSplitPins

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 179 · prototype

```
void FAnimBlueprintCompilerContext::ExpandSplitPins(UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-0997.md#sym-996950)

Комментарий исходника

```
Expands split pins for a graph
```

<a id="sym-997027"></a>

## FAnimBlueprintCompilerContext::AddAttributesToNode

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 182 · prototype

```
void FAnimBlueprintCompilerContext::AddAttributesToNode(UAnimGraphNode_Base * InNode,TArrayView<const FName> InAttributes) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996980)

Комментарий исходника

```
Add the specified compiled-in attribute uniquely to the specified node
```

<a id="sym-997028"></a>

## FAnimBlueprintCompilerContext::GetAttributesFromNode

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 185 · prototype

```
TArrayView<const FName> FAnimBlueprintCompilerContext::GetAttributesFromNode(UAnimGraphNode_Base * InNode) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996981)

Комментарий исходника

```
Get the current compiled-in attributes uniquely assigned to the specified node
```

<a id="sym-997029"></a>

## FAnimBlueprintCompilerContext::RecreateMutables

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 188 · prototype

```
void FAnimBlueprintCompilerContext::RecreateMutables()
```

[Разбор связанной реализации](symbols-0997.md#sym-996959)

Комментарий исходника

```
Called at the start of compilation to (re-) create the mutable struct
```

<a id="sym-997030"></a>

## FAnimBlueprintCompilerContext::RecreateSparseClassData

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 194 · prototype

```
void FAnimBlueprintCompilerContext::RecreateSparseClassData()
```

[Разбор связанной реализации](symbols-0997.md#sym-996958)

Комментарий исходника

```
(Re-)creates sparse class data structure. Called at the start of compilation to (re-) create the internal sparse
class data. For derived anim BPs this is called just-in-time before CDO copy. This is to ensure that the sparse
class data is always updated, as in some cases as the layout does not change a full compilation of a (data-only)
derived anim BP may be skipped.
```

<a id="sym-997031"></a>

## FAnimBlueprintCompilerContext::CreateUniqueVariable

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 197 · prototype

```
FProperty * FAnimBlueprintCompilerContext::CreateUniqueVariable(UObject * InForObject,const FEdGraphPinType & Type)
```

[Разбор связанной реализации](symbols-0997.md#sym-996982)

Комментарий исходника

```
Create a uniquely named variable corresponding to an object in the current class
```

<a id="sym-997032"></a>

## FAnimBlueprintCompilerContext::CreateStructVariable

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 200 · prototype

```
FProperty * FAnimBlueprintCompilerContext::CreateStructVariable(UScriptStruct * InStruct,const FName VarName,const FEdGraphPinType & VarType)
```

[Разбор связанной реализации](symbols-0997.md#sym-996983)

Комментарий исходника

```
Creates a variable on the specified struct
```

<a id="sym-997033"></a>

## FAnimBlueprintCompilerContext::AddFoldedPropertyRecord

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 203 · prototype

```
void FAnimBlueprintCompilerContext::AddFoldedPropertyRecord(UAnimGraphNode_Base * InAnimGraphNode,FStructProperty * InAnimNodeProperty,FProperty * InProperty,bool bInExposedOnPin,bool bInPinConnected,bool bInAlwaysDynamic)
```

[Разбор связанной реализации](symbols-0997.md#sym-996984)

Комментарий исходника

```
Adds a record for a potentially-folded anim node property
```

<a id="sym-997034"></a>

## FAnimBlueprintCompilerContext::ProcessFoldedPropertyRecords

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 206 · prototype

```
void FAnimBlueprintCompilerContext::ProcessFoldedPropertyRecords()
```

[Разбор связанной реализации](symbols-0997.md#sym-996985)

Комментарий исходника

```
Process any anim node properties that are 'foldable'
```

<a id="sym-997035"></a>

## FAnimBlueprintCompilerContext::IsAnimGraphNodeFolded

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 209 · prototype

```
bool FAnimBlueprintCompilerContext::IsAnimGraphNodeFolded(UAnimGraphNode_Base * InNode) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996989)

Комментарий исходника

```
Check whether an anim node participates in constant folding
```

<a id="sym-997036"></a>

## FAnimBlueprintCompilerContext::CopyAnimNodeDataFromRoot

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 212 · prototype

```
void FAnimBlueprintCompilerContext::CopyAnimNodeDataFromRoot() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996954)

Комментарий исходника

```
Copy the AnimNodeData array etc. from root anim BP class to a derived anim BP
```

<a id="sym-997037"></a>

## FAnimBlueprintCompilerContext::GetFoldedPropertyRecord

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 215 · prototype

```
const IAnimBlueprintCompilationContext::FFoldedPropertyRecord * FAnimBlueprintCompilerContext::GetFoldedPropertyRecord(UAnimGraphNode_Base * InNode,FName InPropertyName) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996990)

Комментарий исходника

```
Get the folded property record, if any, for the supplied node & named property
```

<a id="sym-997038"></a>

## FAnimBlueprintCompilerCreationContext::RegisterKnownGraphSchema

Source/Editor/AnimGraph/Private/AnimBlueprintCompilerCreationContext.cpp, строка 7 · function

```
void FAnimBlueprintCompilerCreationContext::RegisterKnownGraphSchema(TSubclassOf<UEdGraphSchema> InGraphSchemaClass)
```

Передаёт управление CompilerContext->KnownGraphSchemas.AddUnique с аргументами InGraphSchemaClass. Сам вызов записан как отдельная инструкция.

AST · строки 7–10

```
9 Вызывает CompilerContext->KnownGraphSchemas.AddUnique(InGraphSchemaClass)
```

<a id="sym-997039"></a>

## FAnimBlueprintCompilerCreationContext::FAnimBlueprintCompilerCreationContext

Source/Editor/AnimGraph/Private/AnimBlueprintCompilerCreationContext.h, строка 16 · function

```
FAnimBlueprintCompilerCreationContext::FAnimBlueprintCompilerCreationContext(FAnimBlueprintCompilerContext * InCompilerContext)
```

AST · строки 16–18

```
17 Инициализирует — : CompilerContext(InCompilerContext)
18 Пустое тело функции.
```

<a id="sym-997040"></a>

## FAnimBlueprintCompilerCreationContext::RegisterKnownGraphSchema

Source/Editor/AnimGraph/Private/AnimBlueprintCompilerCreationContext.h, строка 21 · prototype

```
void FAnimBlueprintCompilerCreationContext::RegisterKnownGraphSchema(TSubclassOf<UEdGraphSchema> InGraphSchemaClass)
```

[Разбор связанной реализации](symbols-0998.md#sym-997038)

Комментарий исходника

```
IAnimBlueprintCompilerCreationContext interface
```

<a id="sym-997041"></a>

## FAnimBlueprintDetails::CustomizeDetails

Source/Editor/AnimGraph/Private/AnimBlueprintDetails.cpp, строка 18 · function

```
void FAnimBlueprintDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 18–29

```
20 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
21 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
22 Объявляет — UAnimBlueprint* Asset = CastChecked<UAnimBlueprint>(Objects[0].Get());
24 Если (Asset->bIsTemplate)
26   Объявляет — TSharedRef<IPropertyHandle> TargetSkeletonHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UAnimBlueprint, TargetSkeleton));
27   Вызывает TargetSkeletonHandle->MarkHiddenByCustomization()
```

<a id="sym-997042"></a>

## FAnimBlueprintDetails::MakeInstance

Source/Editor/AnimGraph/Private/AnimBlueprintDetails.h, строка 13 · function

```
TSharedRef<IDetailCustomization> FAnimBlueprintDetails::MakeInstance()
```

AST · строки 13–16

```
15 Возвращает MakeShareable(new FAnimBlueprintDetails())
```

<a id="sym-997043"></a>

## FAnimBlueprintDetails::CustomizeDetails

Source/Editor/AnimGraph/Private/AnimBlueprintDetails.h, строка 19 · prototype

```
void FAnimBlueprintDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0998.md#sym-997041)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-997044"></a>

## UAnimBlueprintExtension::RequestExtension

Source/Editor/AnimGraph/Private/AnimBlueprintExtension.cpp, строка 24 · function

```
UAnimBlueprintExtension * UAnimBlueprintExtension::RequestExtension(UAnimBlueprint * InAnimBlueprint,TSubclassOf<UAnimBlueprintExtension> InExtensionType)
```

AST · строки 24–44

```
26 Если (GIsRefreshingExtensions)
28   Вызывает RefreshSet.Add(InExtensionType)
32 Если (UAnimBlueprintExtension* ExistingExtension = GetExtension(InAnimBlueprint, InExtensionType))
34   Возвращает ExistingExtension
38 Вызывает ensure(!InAnimBlueprint->bBeingCompiled)
41 Объявляет — UAnimBlueprintExtension* NewExtension = NewObject<UAnimBlueprintExtension>(InAnimBlueprint, InExtensionType.Get());
42 Вызывает InAnimBlueprint->AddExtension(NewExtension)
43 Возвращает NewExtension
```

<a id="sym-997045"></a>

## UAnimBlueprintExtension::GetExtension

Source/Editor/AnimGraph/Private/AnimBlueprintExtension.cpp, строка 46 · function

```
UAnimBlueprintExtension * UAnimBlueprintExtension::GetExtension(UAnimBlueprint * InAnimBlueprint,TSubclassOf<UAnimBlueprintExtension> InExtensionType)
```

AST · строки 46–58

```
49 Перебор — for(TObjectPtr<UBlueprintExtension> Extension : InAnimBlueprint->GetExtensions())
51   Если (Extension && Extension->GetClass() == InExtensionType)
53     Возвращает CastChecked<UAnimBlueprintExtension>(Extension)
57 Возвращает nullptr
```

<a id="sym-997046"></a>

## UAnimBlueprintExtension::GetExtensions

Source/Editor/AnimGraph/Private/AnimBlueprintExtension.cpp, строка 60 · function

```
TArray<UAnimBlueprintExtension * > UAnimBlueprintExtension::GetExtensions(UAnimBlueprint * InAnimBlueprint)
```

AST · строки 60–73

```
62 Объявляет — TArray<UAnimBlueprintExtension*> Extensions;
64 Перебор — for(TObjectPtr<UBlueprintExtension> Extension : InAnimBlueprint->GetExtensions())
66   Если (Extension && Extension->GetClass()->IsChildOf(UAnimBlueprintExtension::StaticClass()))
68     Вызывает Extensions.Add(CastChecked<UAnimBlueprintExtension>(Extension))
72 Возвращает Extensions
```

<a id="sym-997047"></a>

## UAnimBlueprintExtension::RequestExtensionsForNode

Source/Editor/AnimGraph/Private/AnimBlueprintExtension.cpp, строка 75 · function

```
void UAnimBlueprintExtension::RequestExtensionsForNode(UAnimGraphNode_Base * InAnimGraphNode)
```

AST · строки 75–119

```
77 Если (UAnimBlueprint* AnimBlueprint = InAnimGraphNode->GetAnimBlueprint())
79   Объявляет — TArray<TSubclassOf<UAnimBlueprintExtension>> ExtensionClasses = { UAnimBlueprintExtension_Base::StaticClass(), UAnimBlueprintExtension_Attributes::StaticClass(), UAnimBlueprintExtension_PropertyAccess::StaticClass() };
86   Если (AnimBlueprint->bEnableLinkedAnimLayerInstanceSharing)
88     Вызывает ExtensionClasses.Add(UAnimBlueprintExtension_SharedLinkedAnimLayers::StaticClass())
95   Если (UAnimGraphNode_Base::IsPotentiallyBoundFunction(InAnimGraphNode->InitialUpdateFunction) || UAnimGraphNode_Base::IsPotentiallyBoundFunction(InAnimGraphNode->BecomeRelevantFunction))
98     Вызывает ExtensionClasses.Add(UAnimBlueprintExtension_NodeRelevancy::StaticClass())
101   Если (InAnimGraphNode->Tag != NAME_None)
103     Вызывает ExtensionClasses.Add(UAnimBlueprintExtension_Tag::StaticClass())
106   Вызывает InAnimGraphNode->GetRequiredExtensions(ExtensionClasses)
108   Если (const UAnimGraphNodeBinding* Binding = InAnimGraphNode->GetBinding())
110     Вызывает Binding->GetRequiredExtensions(ExtensionClasses)
113   Перебор — for(const TSubclassOf<UAnimBlueprintExtension>& ExtensionClass : ExtensionClasses)
116     Вызывает RequestExtension(AnimBlueprint, ExtensionClass)
```

<a id="sym-997048"></a>

## UAnimBlueprintExtension::RefreshExtensions

Source/Editor/AnimGraph/Private/AnimBlueprintExtension.cpp, строка 121 · function

```
void UAnimBlueprintExtension::RefreshExtensions(UAnimBlueprint * InAnimBlueprint)
```

AST · строки 121–146

```
123 Записывает в GIsRefreshingExtensions значение true
124 Вызывает RefreshSet.Empty()
126 Объявляет — TArray<UAnimGraphNode_Base*> AllNodes;
127 Вызывает FBlueprintEditorUtils::GetAllNodesOfClass<UAnimGraphNode_Base>(InAnimBlueprint, AllNodes)
128 Перебор — for(UAnimGraphNode_Base* Node : AllNodes)
130   Вызывает RequestExtensionsForNode(Node)
134 Вызывает InAnimBlueprint->RemoveAllExtension([](UBlueprintExtension* InExtension) { if(UAnimBlueprintExtension* AnimBlueprintExtension = Cast<UAnimBlueprintExtension>(InExtension)) { return !RefreshSet.Contains(AnimBlueprintExtension->GetClass()); } return false; })
144 Вызывает RefreshSet.Empty()
145 Записывает в GIsRefreshingExtensions значение false
```

<a id="sym-997049"></a>

## UAnimBlueprintExtension::RefreshExtensions::__anon550d5e930102

Source/Editor/AnimGraph/Private/AnimBlueprintExtension.cpp, строка 135 · function

```
UAnimBlueprintExtension::RefreshExtensions::__anon550d5e930102(UBlueprintExtension* InExtension)
```

Лямбда AST · строки 135–142

```
134 Захват лямбды — []
136 Если (UAnimBlueprintExtension* AnimBlueprintExtension = Cast<UAnimBlueprintExtension>(InExtension))
138   Возвращает !RefreshSet.Contains(AnimBlueprintExtension->GetClass())
141 Возвращает false
```

<a id="sym-997050"></a>

## UAnimBlueprintExtension::ForEachExtension

Source/Editor/AnimGraph/Private/AnimBlueprintExtension.cpp, строка 148 · function

```
void UAnimBlueprintExtension::ForEachExtension(UAnimBlueprint * InAnimBlueprint,TFunctionRef<void (UAnimBlueprintExtension *)> InFunction)
```

AST · строки 148–157

```
150 Перебор — for (const TObjectPtr<UBlueprintExtension>& BlueprintExtension : InAnimBlueprint->GetExtensions())
152   Если (UAnimBlueprintExtension* AnimBlueprintExtension = Cast<UAnimBlueprintExtension>(BlueprintExtension))
154     Вызывает InFunction(AnimBlueprintExtension)
```

<a id="sym-997051"></a>

## UAnimBlueprintExtension::GetInstanceDataType

Source/Editor/AnimGraph/Private/AnimBlueprintExtension.cpp, строка 159 · function

```
const UScriptStruct * UAnimBlueprintExtension::GetInstanceDataType() const
```

AST · строки 159–176

```
161 Объявляет — UScriptStruct* FoundStruct = FAnimSubsystemInstance::StaticStruct();
163 Цикл — for (TFieldIterator<FProperty> PropIt(GetClass(), EFieldIteratorFlags::IncludeSuper); PropIt; ++PropIt)
165   Если (FStructProperty* StructProp = CastField<FStructProperty>(*PropIt))
167     Если (StructProp->Struct->IsChildOf(FAnimSubsystemInstance::StaticStruct()))
169       Записывает в FoundStruct значение StructProp->Struct
170       Выходит из ближайшего цикла или switch — break;
175 Возвращает FoundStruct
```

<a id="sym-997052"></a>

## UAnimBlueprintExtension::GetClassDataType

Source/Editor/AnimGraph/Private/AnimBlueprintExtension.cpp, строка 178 · function

```
const UScriptStruct * UAnimBlueprintExtension::GetClassDataType() const
```

AST · строки 178–195

```
180 Объявляет — UScriptStruct* FoundStruct = FAnimSubsystem::StaticStruct();
182 Цикл — for (TFieldIterator<FProperty> PropIt(GetClass(), EFieldIteratorFlags::IncludeSuper); PropIt; ++PropIt)
184   Если (FStructProperty* StructProp = CastField<FStructProperty>(*PropIt))
186     Если (StructProp->Struct->IsChildOf(FAnimSubsystem::StaticStruct()))
188       Записывает в FoundStruct значение StructProp->Struct
189       Выходит из ближайшего цикла или switch — break;
194 Возвращает FoundStruct
```

<a id="sym-997053"></a>

## UAnimBlueprintExtension::GetInstanceDataProperty

Source/Editor/AnimGraph/Private/AnimBlueprintExtension.cpp, строка 197 · function

```
const FStructProperty * UAnimBlueprintExtension::GetInstanceDataProperty() const
```

AST · строки 197–211

```
199 Цикл — for (TFieldIterator<FProperty> PropIt(GetClass(), EFieldIteratorFlags::IncludeSuper); PropIt; ++PropIt)
201   Если (FStructProperty* StructProp = CastField<FStructProperty>(*PropIt))
203     Если (StructProp->Struct->IsChildOf(FAnimSubsystemInstance::StaticStruct()))
205       Возвращает StructProp
210 Возвращает nullptr
```

<a id="sym-997054"></a>

## UAnimBlueprintExtension::GetClassDataProperty

Source/Editor/AnimGraph/Private/AnimBlueprintExtension.cpp, строка 213 · function

```
const FStructProperty * UAnimBlueprintExtension::GetClassDataProperty() const
```

AST · строки 213–227

```
215 Цикл — for (TFieldIterator<FProperty> PropIt(GetClass(), EFieldIteratorFlags::IncludeSuper); PropIt; ++PropIt)
217   Если (FStructProperty* StructProp = CastField<FStructProperty>(*PropIt))
219     Если (StructProp->Struct->IsChildOf(FAnimSubsystem::StaticStruct()))
221       Возвращает StructProp
226 Возвращает nullptr
```

<a id="sym-997055"></a>

## UAnimBlueprintExtension::GetAnimBlueprint

Source/Editor/AnimGraph/Private/AnimBlueprintExtension.cpp, строка 229 · function

```
UAnimBlueprint * UAnimBlueprintExtension::GetAnimBlueprint() const
```

AST · строки 229–232

```
231 Возвращает CastChecked<UAnimBlueprint>(GetOuter())
```

<a id="sym-997056"></a>

## UAnimBlueprintExtension::GetClassDataInternal

Source/Editor/AnimGraph/Private/AnimBlueprintExtension.cpp, строка 234 · function

```
void * UAnimBlueprintExtension::GetClassDataInternal()
```

AST · строки 234–243

```
236 Если (const FStructProperty* Property = GetClassDataProperty())
238   Возвращает Property->ContainerPtrToValuePtr<void>(this)
241 Объявляет — static FAnimSubsystem Default;
242 Возвращает &Default
```

<a id="sym-997057"></a>

## UAnimBlueprintExtension::GetInstanceDataInternal

Source/Editor/AnimGraph/Private/AnimBlueprintExtension.cpp, строка 245 · function

```
void * UAnimBlueprintExtension::GetInstanceDataInternal()
```

AST · строки 245–254

```
247 Если (const FStructProperty* Property = GetInstanceDataProperty())
249   Возвращает Property->ContainerPtrToValuePtr<void>(this)
252 Объявляет — static FAnimSubsystemInstance Default;
253 Возвращает &Default
```

<a id="sym-997058"></a>

## UAnimBlueprintExtension::BeginCompilation

Source/Editor/AnimGraph/Private/AnimBlueprintExtension.cpp, строка 256 · function

```
void UAnimBlueprintExtension::BeginCompilation(IAnimBlueprintCompilerCreationContext & InCreationContext)
```

Передаёт управление HandleBeginCompilation с аргументами InCreationContext. Сам вызов записан как отдельная инструкция.

AST · строки 256–259

```
258 Вызывает HandleBeginCompilation(InCreationContext)
```

<a id="sym-997059"></a>

## UAnimBlueprintExtension::StartCompilingClass

Source/Editor/AnimGraph/Private/AnimBlueprintExtension.cpp, строка 261 · function

```
void UAnimBlueprintExtension::StartCompilingClass(const UClass * InClass,IAnimBlueprintCompilationBracketContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

Передаёт управление HandleStartCompilingClass с аргументами InClass, InCompilationContext, OutCompiledData. Сам вызов записан как отдельная инструкция.

AST · строки 261–264

```
263 Вызывает HandleStartCompilingClass(InClass, InCompilationContext, OutCompiledData)
```

<a id="sym-997060"></a>

## UAnimBlueprintExtension::PreProcessAnimationNodes

Source/Editor/AnimGraph/Private/AnimBlueprintExtension.cpp, строка 266 · function

```
void UAnimBlueprintExtension::PreProcessAnimationNodes(TArrayView<UAnimGraphNode_Base * > InAnimNodes,IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

Передаёт управление HandlePreProcessAnimationNodes с аргументами InAnimNodes, InCompilationContext, OutCompiledData. Сам вызов записан как отдельная инструкция.

AST · строки 266–269

```
268 Вызывает HandlePreProcessAnimationNodes(InAnimNodes, InCompilationContext, OutCompiledData)
```

<a id="sym-997061"></a>

## UAnimBlueprintExtension::PostProcessAnimationNodes

Source/Editor/AnimGraph/Private/AnimBlueprintExtension.cpp, строка 271 · function

```
void UAnimBlueprintExtension::PostProcessAnimationNodes(TArrayView<UAnimGraphNode_Base * > InAnimNodes,IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

Передаёт управление HandlePostProcessAnimationNodes с аргументами InAnimNodes, InCompilationContext, OutCompiledData. Сам вызов записан как отдельная инструкция.

AST · строки 271–274

```
273 Вызывает HandlePostProcessAnimationNodes(InAnimNodes, InCompilationContext, OutCompiledData)
```

<a id="sym-997062"></a>

## UAnimBlueprintExtension::FinishCompilingClass

Source/Editor/AnimGraph/Private/AnimBlueprintExtension.cpp, строка 276 · function

```
void UAnimBlueprintExtension::FinishCompilingClass(const UClass * InClass,IAnimBlueprintCompilationBracketContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

Передаёт управление HandleFinishCompilingClass с аргументами InClass, InCompilationContext, OutCompiledData. Сам вызов записан как отдельная инструкция.

AST · строки 276–279

```
278 Вызывает HandleFinishCompilingClass(InClass, InCompilationContext, OutCompiledData)
```

<a id="sym-997063"></a>

## UAnimBlueprintExtension::PostExpansionStep

Source/Editor/AnimGraph/Private/AnimBlueprintExtension.cpp, строка 281 · function

```
void UAnimBlueprintExtension::PostExpansionStep(const UEdGraph * InGraph,IAnimBlueprintPostExpansionStepContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

Передаёт управление HandlePostExpansionStep с аргументами InGraph, InCompilationContext, OutCompiledData. Сам вызов записан как отдельная инструкция.

AST · строки 281–284

```
283 Вызывает HandlePostExpansionStep(InGraph, InCompilationContext, OutCompiledData)
```

<a id="sym-997064"></a>

## UAnimBlueprintExtension::CopyTermDefaultsToDefaultObject

Source/Editor/AnimGraph/Private/AnimBlueprintExtension.cpp, строка 286 · function

```
void UAnimBlueprintExtension::CopyTermDefaultsToDefaultObject(UObject * InDefaultObject,IAnimBlueprintCopyTermDefaultsContext & InCompilationContext,IAnimBlueprintExtensionCopyTermDefaultsContext & InPerExtensionContext)
```

AST · строки 286–294

```
288 Если (InPerExtensionContext.GetTargetProperty() && InPerExtensionContext.GetDestinationPtr() && InPerExtensionContext.GetSourcePtr())
290   Вызывает InPerExtensionContext.GetTargetProperty()->CopyCompleteValue(InPerExtensionContext.GetDestinationPtr(), InPerExtensionContext.GetSourcePtr())
293 Вызывает HandleCopyTermDefaultsToDefaultObject(InDefaultObject, InCompilationContext, InPerExtensionContext)
```

<a id="sym-997065"></a>

## UAnimBlueprintExtension::CopyTermDefaultsToSparseClassData

Source/Editor/AnimGraph/Private/AnimBlueprintExtension.cpp, строка 296 · function

```
void UAnimBlueprintExtension::CopyTermDefaultsToSparseClassData(IAnimBlueprintCopyTermDefaultsContext & InCompilationContext,IAnimBlueprintExtensionCopyTermDefaultsContext & InPerExtensionContext)
```

AST · строки 296–304

```
298 Если (InPerExtensionContext.GetTargetProperty() && InPerExtensionContext.GetDestinationPtr() && InPerExtensionContext.GetSourcePtr())
300   Вызывает InPerExtensionContext.GetTargetProperty()->CopyCompleteValue(InPerExtensionContext.GetDestinationPtr(), InPerExtensionContext.GetSourcePtr())
303 Вызывает HandleCopyTermDefaultsToSparseClassData(InCompilationContext, InPerExtensionContext)
```

<a id="sym-997066"></a>

## UAnimBlueprintExtension::EndCompilation

Source/Editor/AnimGraph/Private/AnimBlueprintExtension.cpp, строка 306 · function

```
void UAnimBlueprintExtension::EndCompilation()
```

Передаёт управление HandleEndCompilation без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 306–309

```
308 Вызывает HandleEndCompilation()
```

<a id="sym-997067"></a>

## UAnimBlueprintExtension_Attributes::HandlePostProcessAnimationNodes

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Attributes.cpp, строка 28 · function

```
void UAnimBlueprintExtension_Attributes::HandlePostProcessAnimationNodes(TArrayView<UAnimGraphNode_Base * > InAnimNodes,IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 28–257

```
30 Операция — using FNodeAttributeMap = TMap<UAnimGraphNode_Base*, UAnimGraphNode_Base::FNodeAttributeArray>;
31 Операция — using FCachedPoseMap = TMultiMap<UAnimGraphNode_SaveCachedPose*, UAnimGraphNode_UseCachedPose*>;
33 Объявляет — FNodeAttributeMap AttributeInputNodes;
34 Объявляет — FNodeAttributeMap AttributeOutputNodes;
35 Объявляет — FCachedPoseMap SaveCachedPoseMap;
36 Объявляет — UAnimGraphNode_Base::FNodeAttributeArray Attributes;
38 Перебор — for(UAnimGraphNode_Base* Node : InAnimNodes)
41   Если (UAnimGraphNode_UseCachedPose* UseCachedPoseNode = Cast<UAnimGraphNode_UseCachedPose>(Node))
43     Если (UseCachedPoseNode->SaveCachedPoseNode.IsValid())
45       Вызывает SaveCachedPoseMap.Add(UseCachedPoseNode->SaveCachedPoseNode.Get(), UseCachedPoseNode)
50   Вызывает Node->GetInputLinkAttributes(Attributes)
51   Если (Attributes.Num() > 0)
53     Вызывает AttributeInputNodes.Add(Node, Attributes)
56   Вызывает Attributes.Reset()
58   Вызывает Node->GetOutputLinkAttributes(Attributes)
59   Если (Attributes.Num() > 0)
61     Вызывает AttributeOutputNodes.Add(Node, Attributes)
64   Вызывает Attributes.Reset()
68 Операция — struct FCheckOutputNodes { private: IAnimBlueprintCompilationContext& CompilationContext; const UAnimGraphNode_Base::FNodeAttributeArray& BaseAttributes; const FNodeAttributeMap& AttributeInputNodes; const FCachedPoseMap& SaveCachedPoseMap; UAnimGraphNode_Base* OutputNode; TSet<UEdGraphNode*> VisitedNodes; public: FCheckOutputNodes(IAnimBlueprintCompilationContext& InCompilationContext, const UAnimGraphNode_Base::FNodeAttributeArray& InAttributes, const FNodeAttributeMap& InAttributeInputNodes, const FCachedPoseMap& InSaveCachedPoseMap, UAnimGraphNode_Base* InNode) : CompilationContext(InCompilationContext) , BaseAttributes(InAttributes) , AttributeInputNodes(InAttributeInputNodes) , SaveCachedPoseMap(InSaveCachedPoseMap) , OutputNode(InNode) { UAnimGraphNode_Base::FNodeAttributeArray AbsorbedAttributes = TraverseNodes_Recursive(OutputNode, BaseAttributes); if(AbsorbedAttributes.Num() > 0) { // Push only absorbed attributes to the source node's internal set CompilationContext.AddAttributesToNode(OutputNode, AbsorbedAttributes); } } private: UAnimGraphNode_Base::FNodeAttributeArray TraverseNodes_Recursive_PerNode(UAnimGraphNode_Base* InLinkedNode, const UAnimGraphNode_Base::FNodeAttributeArray& InAttributes) { UAnimGraphNode_Base::FNodeAttributeArray AbsorbedAttributes; if (InLinkedNode) { if(!VisitedNodes.Contains(InLinkedNode)) { // See if this node absorbs this attribute const UAnimGraphNode_Base::FNodeAttributeArray* AbsorbedAttributesPtr = AttributeInputNodes.Find(InLinkedNode); auto HasAttribute = [AbsorbedAttributesPtr, InLinkedNode](FName InAttribute) { return (AbsorbedAttributesPtr && AbsorbedAttributesPtr->Contains(InAttribute)); }; if(InLinkedNode->IsA<UAnimGraphNode_Root>() || InLinkedNode->IsA<UAnimGraphNode_TransitionResult>() || InAttributes.ContainsByPredicate(HasAttribute)) { UAnimGraphNode_Base::FNodeAttributeArray ReducedAttributes; if(InLinkedNode->IsA<UAnimGraphNode_Root>() || InLinkedNode->IsA<UAnimGraphNode_TransitionResult>()) { const UAnimGraphAttributes* AnimGraphAttributes = GetDefault<UAnimGraphAttributes>(); auto IsAttributeBlendable = [AnimGraphAttributes](const FName& InAttribute) { const FAnimGraphAttributeDesc* Desc = AnimGraphAttributes->FindAttributeDesc(InAttribute); return Desc && Desc->Blend == EAnimGraphAttributeBlend::Blendable; }; // Absorb all blendables at the root for(const FName& Attribute : InAttributes) { if(IsAttributeBlendable(Attribute)) { AbsorbedAttributes.Add(Attribute); } else { ReducedAttributes.Add(Attribute); } } } else { // Reduce the set of attributes that we are using in this traversal for(const FName& Attribute : InAttributes) { if(HasAttribute(Attribute)) { AbsorbedAttributes.Add(Attribute); } else { ReducedAttributes.Add(Attribute); } } } if(ReducedAttributes.Num() > 0) { UAnimGraphNode_Base::FNodeAttributeArray AbsorbedAttributesBelow = TraverseNodes_Recursive(InLinkedNode, ReducedAttributes); AbsorbedAttributes.Append(AbsorbedAttributesBelow); } } else { UAnimGraphNode_Base::FNodeAttributeArray AbsorbedAttributesBelow = TraverseNodes_Recursive(InLinkedNode, InAttributes); AbsorbedAttributes.Append(AbsorbedAttributesBelow); } } else { // already visited by another branch of a cached pose, see if any attributes got absorbed the last time we took this branch TArrayView<const FName> PreviouslyAbsorbedAttributes = CompilationContext.GetAttributesFromNode(InLinkedNode); AbsorbedAttributes.Append(PreviouslyAbsorbedAttributes.GetData(), PreviouslyAbsorbedAttributes.Num()); } } // Post-recursion, we add any pass through attributes that got absorbed CompilationContext.AddAttributesToNode(InLinkedNode, AbsorbedAttributes); return AbsorbedAttributes; } UAnimGraphNode_Base::FNodeAttributeArray TraverseNodes_Recursive(UEdGraphNode* InNode, const UAnimGraphNode_Base::FNodeAttributeArray& InAttributes) { VisitedNodes.Add(InNode); for (UEdGraphPin* Pin : InNode->Pins) { if (UAnimationGraphSchema::IsPosePin(Pin->PinType) && Pin->Direction == EGPD_Output) { // Traverse pins for (UEdGraphPin* LinkedPin : Pin->LinkedTo) { UEdGraphNode* OwningNode = LinkedPin->GetOwningNode(); if(UAnimGraphNode_Base* LinkedNode = Cast<UAnimGraphNode_Base>(OwningNode)) { return TraverseNodes_Recursive_PerNode(LinkedNode, InAttributes); } else if(OwningNode != nullptr) { // Its a pose link, but not on an anim node, likely a knot return TraverseNodes_Recursive(OwningNode, InAttributes); } } } } // Traverse saved cached pose->all use cached pose nodes if(UAnimGraphNode_SaveCachedPose* SaveCachedPoseNode = Cast<UAnimGraphNode_SaveCachedPose>(InNode)) { TArray<UAnimGraphNode_UseCachedPose*> UseCachedPoseNodes; SaveCachedPoseMap.MultiFind(SaveCachedPoseNode, UseCachedPoseNodes); for(int32 UseCachedPoseIndex = 0; UseCachedPoseIndex < UseCachedPoseNodes.Num(); ++UseCachedPoseIndex) { UAnimGraphNode_UseCachedPose* UsedCachedPoseNode = UseCachedPoseNodes[UseCachedPoseIndex]; UAnimGraphNode_Base::FNodeAttributeArray AbsorbedAttributesBelow = TraverseNodes_Recursive_PerNode(UsedCachedPoseNode, InAttributes); if(UseCachedPoseIndex == UseCachedPoseNodes.Num() - 1) { return AbsorbedAttributesBelow; } } } // Traverse out of custom transitions else if(UAnimGraphNode_CustomTransitionResult* TransitionResultNode = Cast<UAnimGraphNode_CustomTransitionResult>(InNode)) { UAnimationCustomTransitionGraph* TransitionGraph = CastChecked<UAnimationCustomTransitionGraph>(TransitionResultNode->GetGraph()); UAnimStateTransitionNode* TransitionNode = CastChecked<UAnimStateTransitionNode>(TransitionGraph->GetOuter()); UAnimationStateMachineGraph* StateMachineGraph = CastChecked<UAnimationStateMachineGraph>(TransitionNode->GetOuter()); UAnimGraphNode_StateMachineBase* StateMachineNode = CastChecked<UAnimGraphNode_StateMachineBase>(StateMachineGraph->GetOuter()); return TraverseNodes_Recursive_PerNode(StateMachineNode, InAttributes); } // Traverse out of state machines else if(UAnimGraphNode_StateResult* StateResultNode = Cast<UAnimGraphNode_StateResult>(InNode)) { UAnimationStateGraph* StateGraph = CastChecked<UAnimationStateGraph>(StateResultNode->GetGraph()); UAnimStateNode* StateNode = CastChecked<UAnimStateNode>(StateGraph->GetOuter()); UAnimationStateMachineGraph* StateMachineGraph = CastChecked<UAnimationStateMachineGraph>(StateNode->GetOuter()); UAnimGraphNode_StateMachineBase* StateMachineNode = CastChecked<UAnimGraphNode_StateMachineBase>(StateMachineGraph->GetOuter()); return TraverseNodes_Recursive_PerNode(StateMachineNode, InAttributes); } else if(UAnimGraphNode_BlendSpaceSampleResult* SampleResultNode = Cast<UAnimGraphNode_BlendSpaceSampleResult>(InNode)) { UAnimationBlendSpaceSampleGraph* SampleGraph = CastChecked<UAnimationBlendSpaceSampleGraph>(SampleResultNode->GetGraph()); UBlendSpaceGraph* BlendSpaceGraph = CastChecked<UBlendSpaceGraph>(SampleGraph->GetOuter()); UAnimGraphNode_BlendSpaceGraphBase* BlendSpaceGraphNode = CastChecked<UAnimGraphNode_BlendSpaceGraphBase>(BlendSpaceGraph->GetOuter()); return TraverseNodes_Recursive_PerNode(BlendSpaceGraphNode, InAttributes); } return UAnimGraphNode_Base::FNodeAttributeArray(); } }
253 Перебор — for(auto& NodeAttributesPair : AttributeOutputNodes)
255   Объявляет — FCheckOutputNodes Checker(InCompilationContext, NodeAttributesPair.Value, AttributeInputNodes, SaveCachedPoseMap, NodeAttributesPair.Key);
```

<a id="sym-997068"></a>

## UAnimBlueprintExtension_Attributes::HandlePostProcessAnimationNodes::FCheckOutputNodes::FCheckOutputNodes

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Attributes.cpp, строка 79 · function

```
UAnimBlueprintExtension_Attributes::HandlePostProcessAnimationNodes::FCheckOutputNodes::FCheckOutputNodes(IAnimBlueprintCompilationContext & InCompilationContext,const UAnimGraphNode_Base::FNodeAttributeArray & InAttributes,const FNodeAttributeMap & InAttributeInputNodes,const FCachedPoseMap & InSaveCachedPoseMap,UAnimGraphNode_Base * InNode)
```

AST · строки 79–93

```
80 Инициализирует — : CompilationContext(InCompilationContext) , BaseAttributes(InAttributes) , AttributeInputNodes(InAttributeInputNodes) , SaveCachedPoseMap(InSaveCachedPoseMap) , OutputNode(InNode)
86 Объявляет — UAnimGraphNode_Base::FNodeAttributeArray AbsorbedAttributes = TraverseNodes_Recursive(OutputNode, BaseAttributes);
88 Если (AbsorbedAttributes.Num() > 0)
91   Вызывает CompilationContext.AddAttributesToNode(OutputNode, AbsorbedAttributes)
```

<a id="sym-997069"></a>

## UAnimBlueprintExtension_Attributes::HandlePostProcessAnimationNodes::FCheckOutputNodes::TraverseNodes_Recursive_PerNode

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Attributes.cpp, строка 96 · function

```
UAnimGraphNode_Base::FNodeAttributeArray UAnimBlueprintExtension_Attributes::HandlePostProcessAnimationNodes::FCheckOutputNodes::TraverseNodes_Recursive_PerNode(UAnimGraphNode_Base * InLinkedNode,const UAnimGraphNode_Base::FNodeAttributeArray & InAttributes)
```

AST · строки 96–179

```
98 Объявляет — UAnimGraphNode_Base::FNodeAttributeArray AbsorbedAttributes;
100 Если (InLinkedNode)
102   Если (!VisitedNodes.Contains(InLinkedNode))
105     Объявляет — const UAnimGraphNode_Base::FNodeAttributeArray* AbsorbedAttributesPtr = AttributeInputNodes.Find(InLinkedNode);
107     Объявляет — auto HasAttribute = [AbsorbedAttributesPtr, InLinkedNode](FName InAttribute) { return (AbsorbedAttributesPtr && AbsorbedAttributesPtr->Contains(InAttribute)); };
112     Если (InLinkedNode->IsA<UAnimGraphNode_Root>() || InLinkedNode->IsA<UAnimGraphNode_TransitionResult>() || InAttributes.ContainsByPredicate(HasAttribute))
114       Объявляет — UAnimGraphNode_Base::FNodeAttributeArray ReducedAttributes;
116       Если (InLinkedNode->IsA<UAnimGraphNode_Root>() || InLinkedNode->IsA<UAnimGraphNode_TransitionResult>())
118         Объявляет — const UAnimGraphAttributes* AnimGraphAttributes = GetDefault<UAnimGraphAttributes>();
120         Объявляет — auto IsAttributeBlendable = [AnimGraphAttributes](const FName& InAttribute) { const FAnimGraphAttributeDesc* Desc = AnimGraphAttributes->FindAttributeDesc(InAttribute); return Desc && Desc->Blend == EAnimGraphAttributeBlend::Blendable; };
127         Перебор — for(const FName& Attribute : InAttributes)
129           Если (IsAttributeBlendable(Attribute))
131             Вызывает AbsorbedAttributes.Add(Attribute)
133           Иначе
135             Вызывает ReducedAttributes.Add(Attribute)
139       Иначе
142         Перебор — for(const FName& Attribute : InAttributes)
144           Если (HasAttribute(Attribute))
146             Вызывает AbsorbedAttributes.Add(Attribute)
148           Иначе
150             Вызывает ReducedAttributes.Add(Attribute)
155       Если (ReducedAttributes.Num() > 0)
157         Объявляет — UAnimGraphNode_Base::FNodeAttributeArray AbsorbedAttributesBelow = TraverseNodes_Recursive(InLinkedNode, ReducedAttributes);
158         Вызывает AbsorbedAttributes.Append(AbsorbedAttributesBelow)
161     Иначе
163       Объявляет — UAnimGraphNode_Base::FNodeAttributeArray AbsorbedAttributesBelow = TraverseNodes_Recursive(InLinkedNode, InAttributes);
164       Вызывает AbsorbedAttributes.Append(AbsorbedAttributesBelow)
167   Иначе
170     Объявляет — TArrayView<const FName> PreviouslyAbsorbedAttributes = CompilationContext.GetAttributesFromNode(InLinkedNode);
171     Вызывает AbsorbedAttributes.Append(PreviouslyAbsorbedAttributes.GetData(), PreviouslyAbsorbedAttributes.Num())
176 Вызывает CompilationContext.AddAttributesToNode(InLinkedNode, AbsorbedAttributes)
178 Возвращает AbsorbedAttributes
```

<a id="sym-997070"></a>

## UAnimBlueprintExtension_Attributes::HandlePostProcessAnimationNodes::FCheckOutputNodes::TraverseNodes_Recursive_PerNode::__anon40f37bd90102

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Attributes.cpp, строка 108 · function

```
UAnimBlueprintExtension_Attributes::HandlePostProcessAnimationNodes::FCheckOutputNodes::TraverseNodes_Recursive_PerNode::__anon40f37bd90102(FName InAttribute)
```

Лямбда AST · строки 108–110

```
107 Захват лямбды — [AbsorbedAttributesPtr, InLinkedNode]
109 Возвращает (AbsorbedAttributesPtr && AbsorbedAttributesPtr->Contains(InAttribute))
```

<a id="sym-997071"></a>

## UAnimBlueprintExtension_Attributes::HandlePostProcessAnimationNodes::FCheckOutputNodes::TraverseNodes_Recursive_PerNode::__anon40f37bd90202

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Attributes.cpp, строка 121 · function

```
UAnimBlueprintExtension_Attributes::HandlePostProcessAnimationNodes::FCheckOutputNodes::TraverseNodes_Recursive_PerNode::__anon40f37bd90202(const FName& InAttribute)
```

Лямбда AST · строки 121–124

```
120 Захват лямбды — [AnimGraphAttributes]
122 Объявляет — const FAnimGraphAttributeDesc* Desc = AnimGraphAttributes->FindAttributeDesc(InAttribute);
123 Возвращает Desc && Desc->Blend == EAnimGraphAttributeBlend::Blendable
```

<a id="sym-997072"></a>

## UAnimBlueprintExtension_Attributes::HandlePostProcessAnimationNodes::FCheckOutputNodes::TraverseNodes_Recursive

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Attributes.cpp, строка 181 · function

```
UAnimGraphNode_Base::FNodeAttributeArray UAnimBlueprintExtension_Attributes::HandlePostProcessAnimationNodes::FCheckOutputNodes::TraverseNodes_Recursive(UEdGraphNode * InNode,const UAnimGraphNode_Base::FNodeAttributeArray & InAttributes)
```

AST · строки 181–249

```
183 Вызывает VisitedNodes.Add(InNode)
185 Перебор — for (UEdGraphPin* Pin : InNode->Pins)
187   Если (UAnimationGraphSchema::IsPosePin(Pin->PinType) && Pin->Direction == EGPD_Output)
190     Перебор — for (UEdGraphPin* LinkedPin : Pin->LinkedTo)
192       Объявляет — UEdGraphNode* OwningNode = LinkedPin->GetOwningNode();
193       Если (UAnimGraphNode_Base* LinkedNode = Cast<UAnimGraphNode_Base>(OwningNode))
195         Возвращает TraverseNodes_Recursive_PerNode(LinkedNode, InAttributes)
197       Иначе
197         Если (OwningNode != nullptr)
200           Возвращает TraverseNodes_Recursive(OwningNode, InAttributes)
207 Если (UAnimGraphNode_SaveCachedPose* SaveCachedPoseNode = Cast<UAnimGraphNode_SaveCachedPose>(InNode))
209   Объявляет — TArray<UAnimGraphNode_UseCachedPose*> UseCachedPoseNodes;
210   Вызывает SaveCachedPoseMap.MultiFind(SaveCachedPoseNode, UseCachedPoseNodes)
211   Цикл — for(int32 UseCachedPoseIndex = 0; UseCachedPoseIndex < UseCachedPoseNodes.Num(); ++UseCachedPoseIndex)
213     Объявляет — UAnimGraphNode_UseCachedPose* UsedCachedPoseNode = UseCachedPoseNodes[UseCachedPoseIndex];
214     Объявляет — UAnimGraphNode_Base::FNodeAttributeArray AbsorbedAttributesBelow = TraverseNodes_Recursive_PerNode(UsedCachedPoseNode, InAttributes);
215     Если (UseCachedPoseIndex == UseCachedPoseNodes.Num() - 1)
217       Возвращает AbsorbedAttributesBelow
222 Иначе
222   Если (UAnimGraphNode_CustomTransitionResult* TransitionResultNode = Cast<UAnimGraphNode_CustomTransitionResult>(InNode))
224     Объявляет — UAnimationCustomTransitionGraph* TransitionGraph = CastChecked<UAnimationCustomTransitionGraph>(TransitionResultNode->GetGraph());
225     Объявляет — UAnimStateTransitionNode* TransitionNode = CastChecked<UAnimStateTransitionNode>(TransitionGraph->GetOuter());
226     Объявляет — UAnimationStateMachineGraph* StateMachineGraph = CastChecked<UAnimationStateMachineGraph>(TransitionNode->GetOuter());
227     Объявляет — UAnimGraphNode_StateMachineBase* StateMachineNode = CastChecked<UAnimGraphNode_StateMachineBase>(StateMachineGraph->GetOuter());
228     Возвращает TraverseNodes_Recursive_PerNode(StateMachineNode, InAttributes)
231   Иначе
231     Если (UAnimGraphNode_StateResult* StateResultNode = Cast<UAnimGraphNode_StateResult>(InNode))
233       Объявляет — UAnimationStateGraph* StateGraph = CastChecked<UAnimationStateGraph>(StateResultNode->GetGraph());
234       Объявляет — UAnimStateNode* StateNode = CastChecked<UAnimStateNode>(StateGraph->GetOuter());
235       Объявляет — UAnimationStateMachineGraph* StateMachineGraph = CastChecked<UAnimationStateMachineGraph>(StateNode->GetOuter());
236       Объявляет — UAnimGraphNode_StateMachineBase* StateMachineNode = CastChecked<UAnimGraphNode_StateMachineBase>(StateMachineGraph->GetOuter());
237       Возвращает TraverseNodes_Recursive_PerNode(StateMachineNode, InAttributes)
239     Иначе
239       Если (UAnimGraphNode_BlendSpaceSampleResult* SampleResultNode = Cast<UAnimGraphNode_BlendSpaceSampleResult>(InNode))
241         Объявляет — UAnimationBlendSpaceSampleGraph* SampleGraph = CastChecked<UAnimationBlendSpaceSampleGraph>(SampleResultNode->GetGraph());
242         Объявляет — UBlendSpaceGraph* BlendSpaceGraph = CastChecked<UBlendSpaceGraph>(SampleGraph->GetOuter());
243         Объявляет — UAnimGraphNode_BlendSpaceGraphBase* BlendSpaceGraphNode = CastChecked<UAnimGraphNode_BlendSpaceGraphBase>(BlendSpaceGraph->GetOuter());
245         Возвращает TraverseNodes_Recursive_PerNode(BlendSpaceGraphNode, InAttributes)
248 Возвращает UAnimGraphNode_Base::FNodeAttributeArray()
```

<a id="sym-997073"></a>

## UAnimBlueprintExtension_Attributes::HandlePostProcessAnimationNodes

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Attributes.h, строка 22 · prototype

```
void UAnimBlueprintExtension_Attributes::HandlePostProcessAnimationNodes(TArrayView<UAnimGraphNode_Base * > InAnimNodes,IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997067)

Комментарий исходника

```
UAnimBlueprintExtension interface
```

<a id="sym-997074"></a>

## UAnimBlueprintExtension_Base::HandleCopyTermDefaultsToDefaultObject

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Base.cpp, строка 47 · function

```
UAnimBlueprintExtension_Base::HandleCopyTermDefaultsToDefaultObject(UObject * InDefaultObject,IAnimBlueprintCopyTermDefaultsContext & InCompilationContext,IAnimBlueprintExtensionCopyTermDefaultsContext & InPerExtensionContext)
```

AST · строки 47–109

```
49 Объявляет — UAnimInstance* DefaultAnimInstance = Cast<UAnimInstance>(InDefaultObject);
51 Если (DefaultAnimInstance)
53   Вызывает Subsystem.PatchValueHandlers(DefaultAnimInstance->GetClass())
56   Перебор — for (const TPair<UAnimGraphNode_Base*, FEvaluationHandlerRecord>& EvaluationHandlerPair : PerNodeStructEvalHandlers)
58     Если (EvaluationHandlerPair.Value.bHasProperties && EvaluationHandlerPair.Value.ServicedProperties.Num() == 0)
60       Объявляет — UAnimGraphNode_Base* Node = CastChecked<UAnimGraphNode_Base>(EvaluationHandlerPair.Key);
61       Объявляет — UAnimGraphNode_Base* TrueNode = InCompilationContext.GetMessageLog().FindSourceObjectTypeChecked<UAnimGraphNode_Base>(Node);
62       Записывает в TrueNode->BlueprintUsage значение EBlueprintUsage::DoesNotUseBlueprint
66   Перебор — for(const FEvaluationHandlerRecord& EvaluationHandler : ValidEvaluationHandlerList)
68     Если (EvaluationHandler.AnimGraphNode)
70       Объявляет — UAnimGraphNode_Base* Node = CastChecked<UAnimGraphNode_Base>(EvaluationHandler.AnimGraphNode);
71       Объявляет — UAnimGraphNode_Base* TrueNode = InCompilationContext.GetMessageLog().FindSourceObjectTypeChecked<UAnimGraphNode_Base>(Node);
73       Если (EvaluationHandler.EvaluationHandlerIdx != INDEX_NONE && EvaluationHandler.ServicedProperties.Num() > 0)
75         Объявляет — const FAnimNodeSinglePropertyHandler& Handler = EvaluationHandler.ServicedProperties.CreateConstIterator()->Value;
76         Вызывает check(Handler.CopyRecords.Num() > 0)
78         Объявляет — bool bHandlerUsesBlueprint = false;
79         Если (Subsystem.ExposedValueHandlers[EvaluationHandler.EvaluationHandlerIdx].GetHandlerStruct()->IsChildOf(FAnimNodeExposedValueHandler_Base::StaticStruct()))
81           Объявляет — const FAnimNodeExposedValueHandler_Base* BaseHandler = static_cast<const FAnimNodeExposedValueHandler_Base*>(Subsystem.ExposedValueHandlers[EvaluationHandler.EvaluationHandlerIdx].GetHandler());
82           Записывает в bHandlerUsesBlueprint значение BaseHandler->BoundFunction != NAME_None
84         Записывает в TrueNode->BlueprintUsage значение bHandlerUsesBlueprint ? EBlueprintUsage::UsesBlueprint : EBlueprintUsage::DoesNotUseBlueprint
86         Ветка препроцессора — #if WITH_EDITORONLY_DATA // ANIMINST_PostCompileValidation
87           Объявляет — const bool bWarnAboutBlueprintUsage = InCompilationContext.GetAnimBlueprint()->bWarnAboutBlueprintUsage || DefaultAnimInstance->PCV_ShouldWarnAboutNodesNotUsingFastPath();
88           Объявляет — const bool bNotifyAboutBlueprintUsage = DefaultAnimInstance->PCV_ShouldNotifyAboutNodesNotUsingFastPath();
89           Ветка препроцессора — #else
90             Объявляет — const bool bWarnAboutBlueprintUsage = InCompilationContext.GetAnimBlueprint()->bWarnAboutBlueprintUsage;
91             Объявляет — const bool bNotifyAboutBlueprintUsage = false;
93         Если ((TrueNode->BlueprintUsage == EBlueprintUsage::UsesBlueprint) && (bWarnAboutBlueprintUsage || bNotifyAboutBlueprintUsage))
95           Объявляет — const FString MessageString = LOCTEXT("BlueprintUsageWarning", "Node @@ uses Blueprint to update its values, access member variables directly or use a constant value for better performance.").ToString();
96           Если (bWarnAboutBlueprintUsage)
98             Вызывает InCompilationContext.GetMessageLog().Warning(*MessageString, Node)
100           Иначе
102             Вызывает InCompilationContext.GetMessageLog().Note(*MessageString, Node)
```

<a id="sym-997075"></a>

## UAnimBlueprintExtension_Base::HandlePostExpansionStep

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Base.cpp, строка 111 · function

```
void UAnimBlueprintExtension_Base::HandlePostExpansionStep(const UEdGraph * InGraph,IAnimBlueprintPostExpansionStepContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 111–147

```
113 Объявляет — UEdGraph* ConsolidatedEventGraph = InCompilationContext.GetConsolidatedEventGraph();
114 Если (InGraph == ConsolidatedEventGraph)
119   Если (IModularFeatures::Get().IsModularFeatureAvailable("PropertyAccessEditor"))
121     Перебор — for(FEvaluationHandlerRecord& HandlerRecord : ValidEvaluationHandlerList)
123       Вызывает HandlerRecord.BuildFastPathCopyRecords(InCompilationContext)
125       Если (HandlerRecord.IsFastPath())
127         Перебор — for(UEdGraphNode* CustomEventNode : HandlerRecord.CustomEventNodes)
130           Вызывает ConsolidatedEventGraph->RemoveNode(CustomEventNode)
137   Цикл — for (int32 NodeIndex = 0; NodeIndex < ConsolidatedEventGraph->Nodes.Num(); ++NodeIndex)
139     Если (UAnimGraphNode_Base* Node = Cast<UAnimGraphNode_Base>(ConsolidatedEventGraph->Nodes[NodeIndex]))
141       Вызывает Node->BreakAllNodeLinks()
142       Вызывает ConsolidatedEventGraph->Nodes.RemoveAtSwap(NodeIndex)
143       Операция — --NodeIndex
```

<a id="sym-997076"></a>

## UAnimBlueprintExtension_Base::PatchEvaluationHandlers

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Base.cpp, строка 149 · function

```
void UAnimBlueprintExtension_Base::PatchEvaluationHandlers(const UClass * InClass,IAnimBlueprintCompilationBracketContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 149–167

```
153 Объявляет — const int32 NumAllocatedNodes = InCompilationContext.GetAllocatedAnimNodeIndices().Num();
155 Перебор — for(const TPair<UAnimGraphNode_Base*, int32>& GraphNodePair : InCompilationContext.GetAllocatedAnimNodeIndices())
157   Если (int32* EvaluationHandlerIndexPtr = ValidEvaluationHandlerMap.Find(GraphNodePair.Key))
160     Объявляет — const int32 NodePropertyIndex = NumAllocatedNodes - 1 - GraphNodePair.Value;
162     Объявляет — FEvaluationHandlerRecord& EvaluationHandlerRecord = ValidEvaluationHandlerList[*EvaluationHandlerIndexPtr];
163     Записывает в EvaluationHandlerRecord.EvaluationHandlerIdx значение NodePropertyIndex
164     Вызывает EvaluationHandlerRecord.PatchAnimNodeExposedValueHandler(InClass, InCompilationContext)
```

<a id="sym-997077"></a>

## UAnimBlueprintExtension_Base::HandleStartCompilingClass

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Base.cpp, строка 169 · function

```
void UAnimBlueprintExtension_Base::HandleStartCompilingClass(const UClass * InClass,IAnimBlueprintCompilationBracketContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 169–254

```
171 Вызывает PerNodeStructEvalHandlers.Empty()
172 Вызывает ValidEvaluationHandlerList.Empty()
173 Вызывает ValidEvaluationHandlerMap.Empty()
174 Вызывает HandlerFunctionNames.Empty()
175 Вызывает PreLibraryCompiledDelegateHandle.Reset()
176 Вызывает PostLibraryCompiledDelegateHandle.Reset()
178 Объявляет — UAnimBlueprintExtension_PropertyAccess* PropertyAccessExtension = UAnimBlueprintExtension::GetExtension<UAnimBlueprintExtension_PropertyAccess>(GetAnimBlueprint());
179 Если (PropertyAccessExtension)
181   Записывает в PreLibraryCompiledDelegateHandle значение PropertyAccessExtension->OnPreLibraryCompiled().AddLambda([this, PropertyAccessExtension, InClass]() { if(IModularFeatures::Get().IsModularFeatureAvailable("PropertyAccessEditor")) { IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor"); // Build the classes property access library before the library is compiled for(FEvaluationHandlerRecord& HandlerRecord : ValidEvaluationHandlerList) { for(TPair<FName, FAnimNodeSinglePropertyHandler>& PropertyHandler : HandlerRecord.ServicedProperties) { for(FPropertyCopyRecord& Record : PropertyHandler.Value.CopyRecords) { if(Record.IsFastPath()) { Record.LibraryHandle = PropertyAccessExtension->AddCopy(Record.SourcePropertyPath, Record.DestPropertyPath, Record.BindingContextId, HandlerRecord.AnimGraphNode); } } } } } PropertyAccessExtension->OnPreLibraryCompiled().Remove(PreLibraryCompiledDelegateHandle); })
206   Записывает в PostLibraryCompiledDelegateHandle значение PropertyAccessExtension->OnPostLibraryCompiled().AddLambda([this, PropertyAccessExtension, InClass](IAnimBlueprintCompilationBracketContext& InCompilationContext, IAnimBlueprintGeneratedClassCompiledData& OutCompiledData) { for(FEvaluationHandlerRecord& HandlerRecord : ValidEvaluationHandlerList) { UAnimGraphNode_Base* OriginalNode = Cast<UAnimGraphNode_Base>(InCompilationContext.GetMessageLog().FindSourceObject(HandlerRecord.AnimGraphNode)); // Map global copy index to batched indices for(TPair<FName, FAnimNodeSinglePropertyHandler>& PropertyHandler : HandlerRecord.ServicedProperties) { for(FPropertyCopyRecord& CopyRecord : PropertyHandler.Value.CopyRecords) { if(CopyRecord.IsFastPath()) { CopyRecord.LibraryCompiledHandle = PropertyAccessExtension->GetCompiledHandle(CopyRecord.LibraryHandle); // Push compiled desc back to original node for feedback FName BindingName = CopyRecord.DestProperty->GetFName(); if(CopyRecord.DestArrayIndex != INDEX_NONE) { BindingName.SetNumber(CopyRecord.DestArrayIndex + 1); } if(UAnimGraphNodeBinding_Base* Binding = Cast<UAnimGraphNodeBinding_Base>(OriginalNode->GetMutableBinding())) { if(FAnimGraphNodePropertyBinding* PropertyBinding = Binding->PropertyBindings.Find(BindingName)) { if(CopyRecord.LibraryCompiledHandle.IsValid()) { PropertyBinding->CompiledContext = UAnimBlueprintExtension_PropertyAccess::GetCompiledHandleContext(CopyRecord.LibraryCompiledHandle); PropertyBinding->CompiledContextDesc = UAnimBlueprintExtension_PropertyAccess::GetCompiledHandleContextDesc(CopyRecord.LibraryCompiledHandle); } else { PropertyBinding->CompiledContext = FText::GetEmpty(); PropertyBinding->CompiledContextDesc = FText::GetEmpty(); } } } } } } } PatchEvaluationHandlers(InClass, InCompilationContext, OutCompiledData); PropertyAccessExtension->OnPostLibraryCompiled().Remove(PostLibraryCompiledDelegateHandle); })
```

<a id="sym-997078"></a>

## UAnimBlueprintExtension_Base::HandleStartCompilingClass::__anon83e8258d0102

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Base.cpp, строка 182 · function

```
UAnimBlueprintExtension_Base::HandleStartCompilingClass::__anon83e8258d0102()
```

Лямбда AST · строки 182–204

```
181 Захват лямбды — [this, PropertyAccessExtension, InClass]
183 Если (IModularFeatures::Get().IsModularFeatureAvailable("PropertyAccessEditor"))
185   Объявляет — IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor");
188   Перебор — for(FEvaluationHandlerRecord& HandlerRecord : ValidEvaluationHandlerList)
190     Перебор — for(TPair<FName, FAnimNodeSinglePropertyHandler>& PropertyHandler : HandlerRecord.ServicedProperties)
192       Перебор — for(FPropertyCopyRecord& Record : PropertyHandler.Value.CopyRecords)
194         Если (Record.IsFastPath())
196           Записывает в Record.LibraryHandle значение PropertyAccessExtension->AddCopy(Record.SourcePropertyPath, Record.DestPropertyPath, Record.BindingContextId, HandlerRecord.AnimGraphNode)
203 Вызывает PropertyAccessExtension->OnPreLibraryCompiled().Remove(PreLibraryCompiledDelegateHandle)
```

<a id="sym-997079"></a>

## UAnimBlueprintExtension_Base::HandleStartCompilingClass::__anon83e8258d0202

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Base.cpp, строка 207 · function

```
UAnimBlueprintExtension_Base::HandleStartCompilingClass::__anon83e8258d0202(IAnimBlueprintCompilationBracketContext& InCompilationContext, IAnimBlueprintGeneratedClassCompiledData& OutCompiledData)
```

Лямбда AST · строки 207–252

```
206 Захват лямбды — [this, PropertyAccessExtension, InClass]
208 Перебор — for(FEvaluationHandlerRecord& HandlerRecord : ValidEvaluationHandlerList)
210   Объявляет — UAnimGraphNode_Base* OriginalNode = Cast<UAnimGraphNode_Base>(InCompilationContext.GetMessageLog().FindSourceObject(HandlerRecord.AnimGraphNode));
213   Перебор — for(TPair<FName, FAnimNodeSinglePropertyHandler>& PropertyHandler : HandlerRecord.ServicedProperties)
215     Перебор — for(FPropertyCopyRecord& CopyRecord : PropertyHandler.Value.CopyRecords)
217       Если (CopyRecord.IsFastPath())
219         Записывает в CopyRecord.LibraryCompiledHandle значение PropertyAccessExtension->GetCompiledHandle(CopyRecord.LibraryHandle)
222         Объявляет — FName BindingName = CopyRecord.DestProperty->GetFName();
223         Если (CopyRecord.DestArrayIndex != INDEX_NONE)
225           Вызывает BindingName.SetNumber(CopyRecord.DestArrayIndex + 1)
228         Если (UAnimGraphNodeBinding_Base* Binding = Cast<UAnimGraphNodeBinding_Base>(OriginalNode->GetMutableBinding()))
230           Если (FAnimGraphNodePropertyBinding* PropertyBinding = Binding->PropertyBindings.Find(BindingName))
232             Если (CopyRecord.LibraryCompiledHandle.IsValid())
234               Записывает в PropertyBinding->CompiledContext значение UAnimBlueprintExtension_PropertyAccess::GetCompiledHandleContext(CopyRecord.LibraryCompiledHandle)
235               Записывает в PropertyBinding->CompiledContextDesc значение UAnimBlueprintExtension_PropertyAccess::GetCompiledHandleContextDesc(CopyRecord.LibraryCompiledHandle)
237             Иначе
239               Записывает в PropertyBinding->CompiledContext значение FText::GetEmpty()
240               Записывает в PropertyBinding->CompiledContextDesc значение FText::GetEmpty()
249 Вызывает PatchEvaluationHandlers(InClass, InCompilationContext, OutCompiledData)
251 Вызывает PropertyAccessExtension->OnPostLibraryCompiled().Remove(PostLibraryCompiledDelegateHandle)
```

<a id="sym-997080"></a>

## UAnimBlueprintExtension_Base::HandleFinishCompilingClass

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Base.cpp, строка 256 · function

```
void UAnimBlueprintExtension_Base::HandleFinishCompilingClass(const UClass * InClass,IAnimBlueprintCompilationBracketContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 256–264

```
258 Объявляет — UAnimBlueprintExtension_PropertyAccess* PropertyAccessExtension = UAnimBlueprintExtension::GetExtension<UAnimBlueprintExtension_PropertyAccess>(GetAnimBlueprint());
259 Если (PropertyAccessExtension == nullptr)
262   Вызывает PatchEvaluationHandlers(InClass, InCompilationContext, OutCompiledData)
```

<a id="sym-997081"></a>

## UAnimBlueprintExtension_Base::ProcessPosePins

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Base.cpp, строка 266 · function

```
void UAnimBlueprintExtension_Base::ProcessPosePins(UAnimGraphNode_Base * InNode,IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 266–292

```
268 Объявляет — const UAnimationGraphSchema* AnimGraphDefaultSchema = GetDefault<UAnimationGraphSchema>();
270 Объявляет — FStructProperty* NodeProperty = CastFieldChecked<FStructProperty>(InCompilationContext.GetAllocatedPropertiesByNode().FindChecked(InNode));
272 Цикл — for (auto SourcePinIt = InNode->Pins.CreateIterator(); SourcePinIt; ++SourcePinIt)
274   Объявляет — UEdGraphPin* SourcePin = *SourcePinIt;
277   Если ((SourcePin->Direction == EGPD_Input) && (AnimGraphDefaultSchema->IsPosePin(SourcePin->PinType)))
280     Объявляет — FPoseLinkMappingRecord LinkRecord = InNode->GetLinkIDLocation(NodeProperty->Struct, SourcePin);
281     Если (LinkRecord.IsValid())
283       Вызывает InCompilationContext.AddPoseLinkMappingRecord(LinkRecord)
285     Иначе
288       Вызывает InCompilationContext.GetMessageLog().Note(TEXT("@@ was visible but ignored"), SourcePin)
```

<a id="sym-997082"></a>

## UAnimBlueprintExtension_Base::ProcessNonPosePins

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Base.cpp, строка 294 · function

```
void UAnimBlueprintExtension_Base::ProcessNonPosePins(UAnimGraphNode_Base * InNode,IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData,EPinProcessingFlags InFlags)
```

AST · строки 294–436

```
296 Объявляет — const UAnimationGraphSchema* AnimGraphDefaultSchema = GetDefault<UAnimationGraphSchema>();
298 Объявляет — FStructProperty* NodeProperty = CastFieldChecked<FStructProperty>(InCompilationContext.GetAllocatedPropertiesByNode().FindChecked(InNode));
300 Цикл — for (auto SourcePinIt = InNode->Pins.CreateIterator(); SourcePinIt; ++SourcePinIt)
302   Объявляет — UEdGraphPin* SourcePin = *SourcePinIt;
303   Объявляет — bool bConsumed = false;
305   Если ((SourcePin->Direction == EGPD_Input) && (AnimGraphDefaultSchema->IsPosePin(SourcePin->PinType)))
307     Записывает в bConsumed значение true
309   Иначе
309     Если (!InNode->ShouldCreateStructEvalHandlers() || !EnumHasAnyFlags(InFlags, EPinProcessingFlags::All))
311       Записывает в bConsumed значение true
313     Иначе
315       Объявляет — FEvaluationHandlerRecord& EvalHandler = PerNodeStructEvalHandlers.FindOrAdd(InNode);
319       Объявляет — FProperty* SourcePinProperty = nullptr;
320       Объявляет — int32 SourceArrayIndex = INDEX_NONE;
321       Объявляет — bool bInstancePropertyExists = false;
324       Объявляет — UAnimGraphNode_CustomProperty* CustomPropertyNode = Cast<UAnimGraphNode_CustomProperty>(InNode);
326       Вызывает InNode->GetPinAssociatedProperty(NodeProperty->Struct, SourcePin, /*out*/ SourcePinProperty, /*out*/ SourceArrayIndex)
329       Если (!SourcePinProperty && CustomPropertyNode)
333         Вызывает CustomPropertyNode->GetInstancePinProperty(InCompilationContext, SourcePin, SourcePinProperty)
334         Записывает в bInstancePropertyExists значение true
337       Если (SourcePinProperty != NULL)
339         Записывает в EvalHandler.bHasProperties значение true
341         Если (SourcePin->LinkedTo.Num() == 0)
343           Если (EnumHasAnyFlags(InFlags, EPinProcessingFlags::Constants))
346             Записывает в bConsumed значение true
349         Иначе
351           Если (EnumHasAnyFlags(InFlags, EPinProcessingFlags::BlueprintHandlers))
354             Объявляет — const FString& EvaluationHandlerStr = SourcePinProperty->GetMetaData(AnimGraphDefaultSchema->NAME_OnEvaluate);
355             Объявляет — FName EvaluationHandlerName(*EvaluationHandlerStr);
356             Если (EvaluationHandlerName != NAME_None)
359               Вызывает InCompilationContext.GetMessageLog().Warning(*LOCTEXT("OnEvaluateDeprecated", "OnEvaluate meta data is deprecated, found on @@").ToString(), SourcePinProperty)
362             Вызывает ensure(EvalHandler.NodeVariableProperty == nullptr || EvalHandler.NodeVariableProperty == NodeProperty)
363             Записывает в EvalHandler.AnimGraphNode значение InNode
364             Записывает в EvalHandler.NodeVariableProperty значение NodeProperty
365             Вызывает EvalHandler.RegisterPin(SourcePin, SourcePinProperty, SourceArrayIndex, EnumHasAnyFlags(InFlags, EPinProcessingFlags::PropertyAccessFastPath))
367             Записывает в EvalHandler.bServicesNodeProperties значение EvalHandler.bServicesNodeProperties || !bInstancePropertyExists
369             Если (CustomPropertyNode)
371               Записывает в EvalHandler.bServicesInstanceProperties значение EvalHandler.bServicesInstanceProperties || bInstancePropertyExists
373               Объявляет — FAnimNodeSinglePropertyHandler* SinglePropHandler = EvalHandler.ServicedProperties.Find(SourcePinProperty->GetFName());
374               Вызывает check(SinglePropHandler)
377               Записывает в SinglePropHandler->bInstanceIsTarget значение bInstancePropertyExists
380             Записывает в bConsumed значение true
384         Объявляет — UEdGraphPin* TrueSourcePin = InCompilationContext.GetMessageLog().FindSourcePin(SourcePin);
385         Если (TrueSourcePin)
387           Вызывает OutCompiledData.GetBlueprintDebugData().RegisterClassPropertyAssociation(TrueSourcePin, SourcePinProperty)
392   Если (!bConsumed && (SourcePin->Direction == EGPD_Input) && !AnimGraphDefaultSchema->IsPosePin(SourcePin->PinType))
395     Вызывает InCompilationContext.GetMessageLog().Note(TEXT("@@ was visible but ignored"), SourcePin)
399 Если (EnumHasAnyFlags(InFlags, EPinProcessingFlags::PropertyAccessBindings))
402   Если (UAnimGraphNodeBinding_Base* Binding = Cast<UAnimGraphNodeBinding_Base>(InNode->GetMutableBinding()))
404     Цикл — for(auto Iter = Binding->PropertyBindings.CreateIterator(); Iter; ++Iter)
406       Если (Iter.Value().bIsBound)
408         Объявляет — FEvaluationHandlerRecord& EvalHandler = PerNodeStructEvalHandlers.FindOrAdd(InNode);
409         Записывает в EvalHandler.AnimGraphNode значение InNode
412         Объявляет — FName ComparisonName = Iter.Key();
413         Вызывает ComparisonName.SetNumber(0)
415         Если (FProperty* Property = FindFProperty<FProperty>(NodeProperty->Struct, ComparisonName))
417           Записывает в EvalHandler.NodeVariableProperty значение NodeProperty
418           Записывает в EvalHandler.bServicesNodeProperties значение true
419           Вызывает EvalHandler.RegisterPropertyBinding(Property, Iter.Value())
421         Иначе
421           Если (FProperty* ClassProperty = FindFProperty<FProperty>(InCompilationContext.GetBlueprint()->SkeletonGeneratedClass, Iter.Value().PropertyName))
423             Записывает в EvalHandler.NodeVariableProperty значение NodeProperty
424             Записывает в EvalHandler.bServicesInstanceProperties значение true
425             Вызывает EvalHandler.RegisterPropertyBinding(ClassProperty, Iter.Value())
427           Иначе
430             Вызывает Iter.RemoveCurrent()
```

<a id="sym-997083"></a>

## UAnimBlueprintExtension_Base::CreateEvaluationHandlerForNode

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Base.cpp, строка 438 · function

```
void UAnimBlueprintExtension_Base::CreateEvaluationHandlerForNode(IAnimBlueprintCompilationContext & InCompilationContext,UAnimGraphNode_Base * InNode)
```

AST · строки 438–455

```
440 Если (FEvaluationHandlerRecord* RecordPtr = PerNodeStructEvalHandlers.Find(InNode))
443   Объявляет — FEvaluationHandlerRecord& Record = *RecordPtr;
445   Если (Record.NodeVariableProperty)
447     Вызывает CreateEvaluationHandler(InCompilationContext, InNode, Record)
449     Вызывает RedirectPropertyAccesses(InCompilationContext, InNode, Record)
451     Объявляет — int32 NewIndex = ValidEvaluationHandlerList.Add(Record);
452     Вызывает ValidEvaluationHandlerMap.Add(InNode, NewIndex)
```

<a id="sym-997084"></a>

## FInternalOptionalPinManager::FInternalOptionalPinManager

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Base.cpp, строка 460 · function

```
FInternalOptionalPinManager::FInternalOptionalPinManager(UAnimGraphNode_Base * InNode,FStructProperty * InNodeProperty,IAnimBlueprintCompilationContext & InCompilationContext)
```

AST · строки 460–464

```
461 Инициализирует — : Node(InNode) , NodeProperty(InNodeProperty) , CompilationContext(InCompilationContext)
464 Пустое тело функции.
```

<a id="sym-997085"></a>

## FInternalOptionalPinManager::BuildPropertyList

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Base.cpp, строка 466 · function

```
void FInternalOptionalPinManager::BuildPropertyList(TArray<FOptionalPinFromProperty> & Properties,UStruct * SourceStruct)
```

AST · строки 466–490

```
469 Цикл — for(TFieldIterator<FProperty> It(SourceStruct); It; ++It)
471   Объявляет — FOptionalPinFromProperty& OptionalPin = Properties.AddDefaulted_GetRef();
472   Записывает в OptionalPin.PropertyName значение It->GetFName()
476 Цикл — for(TFieldIterator<FProperty> It(NodeProperty->Struct); It; ++It)
478   Если (const IAnimBlueprintCompilationContext::FFoldedPropertyRecord* FoldedPropertyRecord = CompilationContext.GetFoldedPropertyRecord(Node, It->GetFName()))
481     Если (!FoldedPropertyRecord->bIsOnClass && !FoldedPropertyRecord->GeneratedProperty->IsA<FArrayProperty>())
483       Объявляет — FOptionalPinFromProperty& OptionalPin = Properties[Properties.Num() - 1 - FoldedPropertyRecord->PropertyIndex];
485       Вызывает check(OptionalPin.PropertyName == FoldedPropertyRecord->GeneratedProperty->GetFName())
486       Записывает в OptionalPin.bShowPin значение true
```

<a id="sym-997086"></a>

## FInternalOptionalPinManager::CreateVisiblePinsEx

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Base.cpp, строка 493 · function

```
void FInternalOptionalPinManager::CreateVisiblePinsEx(TArray<FOptionalPinFromProperty> & Properties,UStruct * SourceStruct,EEdGraphPinDirection Direction,UK2Node * TargetNode)
```

AST · строки 493–531

```
495 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
497 Перебор — for (FOptionalPinFromProperty& PropertyEntry : Properties)
499   Если (PropertyEntry.bShowPin)
501     Если (FProperty* OuterProperty = FindFieldChecked<FProperty>(SourceStruct, PropertyEntry.PropertyName))
504       Объявляет — FEdGraphPinType PinType;
505       Если (Schema->ConvertPropertyToPinType(OuterProperty, /*out*/ PinType))
508         Объявляет — const FName PinName = PropertyEntry.PropertyName;
509         Объявляет — UEdGraphPin* NewPin = TargetNode->CreatePin(Direction, PinType, PinName);
510         Записывает в NewPin->PinFriendlyName значение FText::FromString(PropertyEntry.PropertyFriendlyName.IsEmpty() ? PinName.ToString() : PropertyEntry.PropertyFriendlyName)
511         Записывает в NewPin->bNotConnectable значение !PropertyEntry.bIsSetValuePinVisible
512         Записывает в NewPin->bDefaultValueIsIgnored значение !PropertyEntry.bIsSetValuePinVisible
514         Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(OuterProperty))
516           Записывает в NewPin->DefaultValue значение EnumProperty->GetEnum()->GetNameStringByIndex(0)
518         Иначе
518           Если (FByteProperty* ByteProperty = CastField<FByteProperty>(OuterProperty))
520             Если (ByteProperty->IsEnum())
522               Записывает в NewPin->DefaultValue значение ByteProperty->GetIntPropertyEnum()->GetNameStringByIndex(0)
526         Вызывает Schema->ConstructBasicPinTooltip(*NewPin, PropertyEntry.PropertyTooltip, NewPin->PinToolTip)
```

<a id="sym-997087"></a>

## UAnimBlueprintExtension_Base::CreateEvaluationHandler

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Base.cpp, строка 538 · function

```
void UAnimBlueprintExtension_Base::CreateEvaluationHandler(IAnimBlueprintCompilationContext & InCompilationContext,UAnimGraphNode_Base * InNode,FEvaluationHandlerRecord & Record)
```

AST · строки 538–815

```
540 Вызывает BP_SCOPED_COMPILER_EVENT_STAT(EAnimBlueprintCompilerStats_CreateEvaluationHandler)
543 Вызывает check(Record.ServicedProperties.Num() > 0)
544 Вызывает check(Record.NodeVariableProperty != NULL)
546 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
547 Объявляет — const UAnimationGraphSchema* AnimGraphDefaultSchema = GetDefault<UAnimationGraphSchema>();
550 Объявляет — FString FunctionName = FString::Printf(TEXT("%s_%s_%s_%s"), *AnimGraphDefaultSchema->DefaultEvaluationHandlerName.ToString(), *InNode->GetOuter()->GetName(), *InNode->GetClass()->GetName(), *InNode->NodeGuid.ToString());
551 Записывает в Record.HandlerFunctionName значение FName(*FunctionName)
554 Объявляет — int32 ExtensionIndex = 0;
555 Объявляет — FName* ExistingName = HandlerFunctionNames.Find(Record.HandlerFunctionName);
556 Цикл с условием — while (ExistingName != nullptr)
558   Записывает в FunctionName значение FString::Printf(TEXT("%s_%s_%s_%s_%d"), *AnimGraphDefaultSchema->DefaultEvaluationHandlerName.ToString(), *InNode->GetOuter()->GetName(), *InNode->GetClass()->GetName(), *InNode->NodeGuid.ToString(), ExtensionIndex)
559   Записывает в Record.HandlerFunctionName значение FName(*FunctionName)
560   Записывает в ExistingName значение HandlerFunctionNames.Find(Record.HandlerFunctionName)
561   Операция — ExtensionIndex++
564 Вызывает HandlerFunctionNames.Add(Record.HandlerFunctionName)
567 Объявляет — UK2Node_CustomEvent* CustomEventNode = InCompilationContext.SpawnIntermediateNode<UK2Node_CustomEvent>(InNode, InCompilationContext.GetConsolidatedEventGraph());
568 Записывает в CustomEventNode->bInternalEvent значение true
569 Записывает в CustomEventNode->CustomFunctionName значение Record.HandlerFunctionName
570 Вызывает CustomEventNode->AllocateDefaultPins()
571 Вызывает Record.CustomEventNodes.Add(CustomEventNode)
574 Объявляет — UEdGraphPin* ExecChain = K2Schema->FindExecutionPin(*CustomEventNode, EGPD_Output);
575 Если (Record.bServicesInstanceProperties)
578   Перебор — for (TPair<FName, FAnimNodeSinglePropertyHandler>& PropHandlerPair : Record.ServicedProperties)
580     Объявляет — FAnimNodeSinglePropertyHandler& PropHandler = PropHandlerPair.Value;
581     Объявляет — FName PropertyName = PropHandlerPair.Key;
584     Если (PropHandler.bInstanceIsTarget)
586       Перебор — for (FPropertyCopyRecord& CopyRecord : PropHandler.CopyRecords)
588         Если (CopyRecord.DestPin)
591           Объявляет — UK2Node_VariableSet* VarAssignNode = InCompilationContext.SpawnIntermediateNode<UK2Node_VariableSet>(InNode, InCompilationContext.GetConsolidatedEventGraph());
592           Вызывает VarAssignNode->VariableReference.SetSelfMember(CopyRecord.DestProperty->GetFName())
593           Вызывает VarAssignNode->AllocateDefaultPins()
594           Вызывает Record.CustomEventNodes.Add(VarAssignNode)
597           Объявляет — UEdGraphPin* ExecVariablesIn = K2Schema->FindExecutionPin(*VarAssignNode, EGPD_Input);
598           Вызывает ExecChain->MakeLinkTo(ExecVariablesIn)
599           Записывает в ExecChain значение K2Schema->FindExecutionPin(*VarAssignNode, EGPD_Output)
602           Перебор — for (UEdGraphPin* TargetPin : VarAssignNode->Pins)
604             Объявляет — FName PinPropertyName(TargetPin->PinName);
606             Если (PinPropertyName == PropertyName)
609               Объявляет — UEdGraphPin* DestPin = CopyRecord.DestPin;
612               Вызывает TargetPin->CopyPersistentDataFromOldPin(*DestPin)
613               Вызывает InCompilationContext.GetMessageLog().NotifyIntermediatePinCreation(TargetPin, DestPin)
615               Выходит из ближайшего цикла или switch — break;
624 Если (Record.bServicesNodeProperties)
626   Вызывает BP_SCOPED_COMPILER_EVENT_STAT(EAnimBlueprintCompilerStats_CreateEvaluationHandler_NodeProperties)
628   Объявляет — UK2Node_StructMemberSet* AssignmentNode;
630   Вызывает BP_SCOPED_COMPILER_EVENT_STAT(EAnimBlueprintCompilerStats_CreateEvaluationHandler_CreateAssignmentNode)
633   Записывает в AssignmentNode значение InCompilationContext.SpawnIntermediateNode<UK2Node_StructMemberSet>(InNode, InCompilationContext.GetConsolidatedEventGraph())
634   Вызывает AssignmentNode->VariableReference.SetSelfMember(Record.NodeVariableProperty->GetFName())
635   Записывает в AssignmentNode->StructType значение Record.NodeVariableProperty->Struct
636   Вызывает AssignmentNode->AllocateExecPins()
640   Операция — struct FAssignmentNodeOptionalPinManager : public FOptionalPinManager { // FOptionalPinManager Interface virtual void GetRecordDefaults(FProperty* TestProperty, FOptionalPinFromProperty& Record) const override { // Pins are always visible Record.bCanToggleVisibility = true; Record.bShowPin = true; } }
651   Объявляет — FAssignmentNodeOptionalPinManager OptionalPinManager;
652   Вызывает OptionalPinManager.RebuildPropertyList(AssignmentNode->ShowPinForProperties, AssignmentNode->StructType)
653   Вызывает OptionalPinManager.CreateVisiblePins(AssignmentNode->ShowPinForProperties, AssignmentNode->StructType, EGPD_Input, AssignmentNode)
655   Вызывает Record.CustomEventNodes.Add(AssignmentNode)
659   Объявляет — const FStructProperty* MutableDataProperty = InCompilationContext.GetMutableDataProperty();
660   Объявляет — UK2Node_StructMemberSet* InstanceAssignmentNode = nullptr;
661   Если (InCompilationContext.IsAnimGraphNodeFolded(InNode) && MutableDataProperty != nullptr)
663     Вызывает BP_SCOPED_COMPILER_EVENT_STAT(EAnimBlueprintCompilerStats_CreateEvaluationHandler_CreateInstanceAssignmentNode)
665     Записывает в InstanceAssignmentNode значение InCompilationContext.SpawnIntermediateNode<UK2Node_StructMemberSet>(InNode, InCompilationContext.GetConsolidatedEventGraph())
666     Вызывает InstanceAssignmentNode->VariableReference.SetSelfMember(MutableDataProperty->GetFName())
667     Записывает в InstanceAssignmentNode->StructType значение MutableDataProperty->Struct
671     Вызывает InstanceAssignmentNode->AllocateExecPins()
674     Объявляет — FInternalOptionalPinManager OptionalPinManager(InNode, InNode->GetFNodeProperty(), InCompilationContext);
676     Вызывает BP_SCOPED_COMPILER_EVENT_STAT(EAnimBlueprintCompilerStats_CreateEvaluationHandler_CreateInstanceAssignmentNode_BuildPropertyList)
677     Вызывает OptionalPinManager.BuildPropertyList(InstanceAssignmentNode->ShowPinForProperties, MutableDataProperty->Struct)
680     Вызывает BP_SCOPED_COMPILER_EVENT_STAT(EAnimBlueprintCompilerStats_CreateEvaluationHandler_CreateInstanceAssignmentNode_CreateVisiblePins)
681     Вызывает OptionalPinManager.CreateVisiblePinsEx(InstanceAssignmentNode->ShowPinForProperties, MutableDataProperty->Struct, EGPD_Input, InstanceAssignmentNode)
685     Вызывает Record.CustomEventNodes.Add(InstanceAssignmentNode)
689   Объявляет — TSet<FName> PropertiesBeingSet;
691   Цикл — for (auto TargetPinIt = AssignmentNode->Pins.CreateIterator(); TargetPinIt; ++TargetPinIt)
693     Объявляет — UEdGraphPin* TargetPin = *TargetPinIt;
694     Объявляет — FName PropertyName(TargetPin->PinName);
697     Если (FAnimNodeSinglePropertyHandler* SourceInfo = Record.ServicedProperties.Find(PropertyName))
700       Объявляет — const IAnimBlueprintCompilationContext::FFoldedPropertyRecord* FoldedPropertyRecord = InCompilationContext.GetFoldedPropertyRecord(InNode, PropertyName);
702       Если (FoldedPropertyRecord != nullptr)
705         Если (!FoldedPropertyRecord->bIsOnClass)
708           Вызывает check(InstanceAssignmentNode != nullptr)
711           Записывает в PropertyName значение FoldedPropertyRecord->GeneratedProperty->GetFName()
714           Если (!TargetPin->PinType.IsArray())
716             Записывает в TargetPin значение InstanceAssignmentNode->FindPinChecked(FoldedPropertyRecord->GeneratedProperty->GetFName())
721       Если (TargetPin->PinType.IsArray())
724         Объявляет — UK2Node_StructMemberGet* FetchArrayNode = InCompilationContext.SpawnIntermediateNode<UK2Node_StructMemberGet>(InNode, InCompilationContext.GetConsolidatedEventGraph());
725         Вызывает FetchArrayNode->VariableReference.SetSelfMember(FoldedPropertyRecord ? MutableDataProperty->GetFName() : Record.NodeVariableProperty->GetFName())
726         Записывает в FetchArrayNode->StructType значение FoldedPropertyRecord ? MutableDataProperty->Struct : Record.NodeVariableProperty->Struct
727         Вызывает FetchArrayNode->AllocatePinsForSingleMemberGet(PropertyName)
728         Вызывает Record.CustomEventNodes.Add(FetchArrayNode)
730         Объявляет — UEdGraphPin* ArrayVariableNode = FetchArrayNode->FindPin(PropertyName);
732         Если (SourceInfo->CopyRecords.Num() > 0)
735           Перебор — for (FPropertyCopyRecord& CopyRecord : SourceInfo->CopyRecords)
737             Объявляет — int32 ArrayIndex = CopyRecord.DestArrayIndex;
738             Если (UEdGraphPin* DestPin = CopyRecord.DestPin)
741               Объявляет — UK2Node_CallArrayFunction* ArrayNode = InCompilationContext.SpawnIntermediateNode<UK2Node_CallArrayFunction>(InNode, InCompilationContext.GetConsolidatedEventGraph());
742               Вызывает ArrayNode->FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(UKismetArrayLibrary, Array_Set), UKismetArrayLibrary::StaticClass())
743               Вызывает ArrayNode->AllocateDefaultPins()
744               Вызывает Record.CustomEventNodes.Add(ArrayNode)
747               Вызывает ExecChain->MakeLinkTo(ArrayNode->GetExecPin())
748               Записывает в ExecChain значение ArrayNode->GetThenPin()
751               Объявляет — UEdGraphPin* TargetArrayPin = ArrayNode->FindPinChecked(TEXT("TargetArray"));
752               Вызывает TargetArrayPin->MakeLinkTo(ArrayVariableNode)
753               Вызывает ArrayNode->PinConnectionListChanged(TargetArrayPin)
756               Объявляет — UEdGraphPin* TargetIndexPin = ArrayNode->FindPinChecked(TEXT("Index"));
757               Записывает в TargetIndexPin->DefaultValue значение FString::FromInt(ArrayIndex)
760               Объявляет — UEdGraphPin* TargetItemPin = ArrayNode->FindPinChecked(TEXT("Item"));
761               Вызывает TargetItemPin->CopyPersistentDataFromOldPin(*DestPin)
762               Вызывает InCompilationContext.GetMessageLog().NotifyIntermediatePinCreation(TargetItemPin, DestPin)
767       Иначе
770         Если (SourceInfo->CopyRecords.Num() > 0 && SourceInfo->CopyRecords[0].DestPin != nullptr)
772           Объявляет — UEdGraphPin* DestPin = SourceInfo->CopyRecords[0].DestPin;
774           Вызывает PropertiesBeingSet.Add(PropertyName)
775           Вызывает TargetPin->CopyPersistentDataFromOldPin(*DestPin)
776           Вызывает InCompilationContext.GetMessageLog().NotifyIntermediatePinCreation(TargetPin, DestPin)
783   Объявляет — bool bAnyNodePropertiesSet = false;
784   Цикл — for (int32 PinIndex = 0; PinIndex < AssignmentNode->ShowPinForProperties.Num(); ++PinIndex)
786     Объявляет — FOptionalPinFromProperty& TestProperty = AssignmentNode->ShowPinForProperties[PinIndex];
787     Записывает в TestProperty.bShowPin значение PropertiesBeingSet.Contains(TestProperty.PropertyName)
788     Обновляет bAnyNodePropertiesSet операцией |= с TestProperty.bShowPin
791   Если (bAnyNodePropertiesSet)
793     Вызывает AssignmentNode->ReconstructNode()
795     Объявляет — UEdGraphPin* ExecVariablesIn = K2Schema->FindExecutionPin(*AssignmentNode, EGPD_Input);
796     Вызывает ExecChain->MakeLinkTo(ExecVariablesIn)
797     Записывает в ExecChain значение K2Schema->FindExecutionPin(*AssignmentNode, EGPD_Output)
800   Если (InstanceAssignmentNode != nullptr)
802     Цикл — for (int32 PinIndex = 0; PinIndex < InstanceAssignmentNode->ShowPinForProperties.Num(); ++PinIndex)
804       Объявляет — FOptionalPinFromProperty& TestProperty = InstanceAssignmentNode->ShowPinForProperties[PinIndex];
805       Если (TestProperty.bShowPin)
807         Объявляет — UEdGraphPin* ExecVariablesIn = K2Schema->FindExecutionPin(*InstanceAssignmentNode, EGPD_Input);
808         Вызывает ExecChain->MakeLinkTo(ExecVariablesIn)
809         Записывает в ExecChain значение K2Schema->FindExecutionPin(*InstanceAssignmentNode, EGPD_Output)
810         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-997088"></a>

## UAnimBlueprintExtension_Base::CreateEvaluationHandler::FAssignmentNodeOptionalPinManager::GetRecordDefaults

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Base.cpp, строка 643 · function

```
void UAnimBlueprintExtension_Base::CreateEvaluationHandler::FAssignmentNodeOptionalPinManager::GetRecordDefaults(FProperty * TestProperty,FOptionalPinFromProperty & Record) const
```

AST · строки 643–648

```
646 Записывает в Record.bCanToggleVisibility значение true
647 Записывает в Record.bShowPin значение true
```

<a id="sym-997089"></a>

## UAnimBlueprintExtension_Base::RedirectPropertyAccesses

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Base.cpp, строка 817 · function

```
void UAnimBlueprintExtension_Base::RedirectPropertyAccesses(IAnimBlueprintCompilationContext & InCompilationContext,UAnimGraphNode_Base * InNode,FEvaluationHandlerRecord & InRecord)
```

AST · строки 817–856

```
819 Объявляет — const FStructProperty* MutableDataProperty = InCompilationContext.GetMutableDataProperty();
820 Если (InCompilationContext.IsAnimGraphNodeFolded(InNode) && MutableDataProperty != nullptr)
822   Перебор — for (TPair<FName, FAnimNodeSinglePropertyHandler>& NamePropertyPair : InRecord.ServicedProperties)
824     Если (const IAnimBlueprintCompilationContext::FFoldedPropertyRecord* FoldedPropertyRecord = InCompilationContext.GetFoldedPropertyRecord(InNode, NamePropertyPair.Key))
826       Перебор — for (FPropertyCopyRecord& CopyRecord : NamePropertyPair.Value.CopyRecords)
828         Если (CopyRecord.DestPropertyPath.Num() > 1)
831           Если (CopyRecord.DestPropertyPath[0] == InRecord.NodeVariableProperty->GetName())
833             Записывает в CopyRecord.DestPropertyPath[0] значение MutableDataProperty->GetName()
835             Объявляет — FString DestPropertyPathTail = CopyRecord.DestPropertyPath[1];
836             Объявляет — FString DestPropertyPathWithoutArray = DestPropertyPathTail;
837             Объявляет — FString ArrayIndex;
838             Объявляет — int32 ArrayDelim = INDEX_NONE;
839             Если (DestPropertyPathTail.FindChar(TEXT('['), ArrayDelim))
841               Записывает в DestPropertyPathWithoutArray значение DestPropertyPathTail.Left(ArrayDelim)
842               Записывает в ArrayIndex значение DestPropertyPathTail.RightChop(ArrayDelim)
846             Если (DestPropertyPathWithoutArray == FoldedPropertyRecord->Property->GetName())
848               Записывает в CopyRecord.DestPropertyPath[1] значение FoldedPropertyRecord->GeneratedProperty->GetName() + ArrayIndex
```

<a id="sym-997090"></a>

## UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::PatchAnimNodeExposedValueHandler

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Base.cpp, строка 858 · function

```
void UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::PatchAnimNodeExposedValueHandler(const UClass * InClass,IAnimBlueprintCompilationBracketContext & InCompilationContext) const
```

Границы Ctags · строки 858–899

```
860 Объявляет — UAnimBlueprintGeneratedClass* AnimClass = Cast<UAnimBlueprintGeneratedClass>(const_cast<UClass*>(InClass));
861 Объявляет — FStructProperty* HandlerProperty = CastFieldChecked<FStructProperty>(InCompilationContext.GetAllocatedHandlerPropertiesByNode().FindChecked(AnimGraphNode));
862 Вызывает check(HandlerProperty->GetOwner<UScriptStruct>() == AnimClass->GetSparseClassDataStruct())
863 Объявляет — void* ConstantNodeData = const_cast<void*>(AnimClass->GetSparseClassData(EGetSparseClassDataMethod::ReturnIfNull));
864 Вызывает check(ConstantNodeData)
866 Если (HandlerProperty->Struct == FAnimNodeExposedValueHandler_PropertyAccess::StaticStruct())
868   Объявляет — FAnimNodeExposedValueHandler_PropertyAccess* Handler = HandlerProperty->ContainerPtrToValuePtr<FAnimNodeExposedValueHandler_PropertyAccess>(ConstantNodeData);
870   Вызывает Handler->CopyRecords.Empty()
872   Перебор — for (const TPair<FName, FAnimNodeSinglePropertyHandler>& ServicedPropPair : ServicedProperties)
874     Объявляет — const FName& PropertyName = ServicedPropPair.Key;
875     Объявляет — const FAnimNodeSinglePropertyHandler& PropertyHandler = ServicedPropPair.Value;
877     Перебор — for (const FPropertyCopyRecord& PropertyCopyRecord : PropertyHandler.CopyRecords)
881       Если (PropertyCopyRecord.LibraryCompiledHandle.IsValid() && PropertyCopyRecord.LibraryCompiledHandle.GetBatchId() == (int32)EAnimPropertyAccessCallSite::WorkerThread_Unbatched)
883         Вызывает Handler->CopyRecords.Emplace(PropertyCopyRecord.LibraryCompiledHandle.GetId(), PropertyCopyRecord.Operation, PropertyCopyRecord.bOnlyUpdateWhenActive)
889 Если (HandlerProperty->Struct->IsChildOf(FAnimNodeExposedValueHandler_Base::StaticStruct()))
891   Объявляет — FAnimNodeExposedValueHandler_Base* Handler = HandlerProperty->ContainerPtrToValuePtr<FAnimNodeExposedValueHandler_Base>(ConstantNodeData);
893   Если (!IsFastPath())
896     Записывает в Handler->BoundFunction значение HandlerFunctionName
```

<a id="sym-997091"></a>

## FindFirstInputPin

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Base.cpp, строка 901 · function

```
UEdGraphPin * FindFirstInputPin(UEdGraphNode * InNode)
```

AST · строки 901–914

```
903 Объявляет — const UAnimationGraphSchema* Schema = GetDefault<UAnimationGraphSchema>();
905 Перебор — for(UEdGraphPin* Pin : InNode->Pins)
907   Если (Pin && Pin->Direction == EGPD_Input && !Schema->IsExecPin(*Pin) && !Schema->IsSelfPin(*Pin))
909     Возвращает Pin
913 Возвращает nullptr
```

<a id="sym-997092"></a>

## ForEachInputPin

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Base.cpp, строка 916 · function

```
bool ForEachInputPin(UEdGraphNode * InNode,TFunctionRef<bool (UEdGraphPin *)> InFunction)
```

AST · строки 916–930

```
918 Объявляет — const UAnimationGraphSchema* Schema = GetDefault<UAnimationGraphSchema>();
919 Объявляет — bool bResult = false;
921 Перебор — for(UEdGraphPin* Pin : InNode->Pins)
923   Если (Pin && Pin->Direction == EGPD_Input && !Schema->IsExecPin(*Pin) && !Schema->IsSelfPin(*Pin))
925     Обновляет bResult операцией |= с InFunction(Pin)
929 Возвращает bResult
```

<a id="sym-997093"></a>

## FollowKnots

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Base.cpp, строка 932 · function

```
UEdGraphNode * FollowKnots(UEdGraphPin * FromPin,UEdGraphPin * & ToPin)
```

AST · строки 932–965

```
934 Если (FromPin->LinkedTo.Num() == 0)
936   Возвращает nullptr
939 Объявляет — UEdGraphPin* LinkedPin = FromPin->LinkedTo[0];
940 Записывает в ToPin значение LinkedPin
941 Если (LinkedPin)
943   Объявляет — UEdGraphNode* LinkedNode = LinkedPin->GetOwningNode();
944   Объявляет — UK2Node_Knot* KnotNode = Cast<UK2Node_Knot>(LinkedNode);
945   Цикл с условием — while(KnotNode)
947     Если (UEdGraphPin* InputPin = FindFirstInputPin(KnotNode))
949       Если (InputPin->LinkedTo.Num() > 0 && InputPin->LinkedTo[0])
951         Записывает в ToPin значение InputPin->LinkedTo[0]
952         Записывает в LinkedNode значение InputPin->LinkedTo[0]->GetOwningNode()
953         Записывает в KnotNode значение Cast<UK2Node_Knot>(LinkedNode)
955       Иначе
957         Записывает в KnotNode значение nullptr
961   Возвращает LinkedNode
964 Возвращает nullptr
```

<a id="sym-997094"></a>

## UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::RegisterPin

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Base.cpp, строка 967 · function

```
void UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::RegisterPin(UEdGraphPin * DestPin,FProperty * AssociatedProperty,int32 AssociatedPropertyArrayIndex,bool bAllowFastPath)
```

Границы Ctags · строки 967–990

```
969 Объявляет — FAnimNodeSinglePropertyHandler& Handler = ServicedProperties.FindOrAdd(AssociatedProperty->GetFName());
971 Объявляет — TArray<FString> DestPropertyPath;
974 Если (Cast<UClass>(AssociatedProperty->Owner.ToUObject()) == nullptr)
976   Вызывает DestPropertyPath.Add(NodeVariableProperty->GetName())
979 Если (AssociatedPropertyArrayIndex != INDEX_NONE)
981   Вызывает DestPropertyPath.Add(FString::Printf(TEXT("%s[%d]"), *AssociatedProperty->GetName(), AssociatedPropertyArrayIndex))
983 Иначе
985   Вызывает DestPropertyPath.Add(AssociatedProperty->GetName())
988 Вызывает Handler.CopyRecords.Emplace(DestPin, AssociatedProperty, AssociatedPropertyArrayIndex, MoveTemp(DestPropertyPath))
989 Записывает в Handler.CopyRecords.Last().bIsFastPath значение bAllowFastPath
```

<a id="sym-997095"></a>

## UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::RegisterPropertyBinding

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Base.cpp, строка 992 · function

```
void UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::RegisterPropertyBinding(FProperty * InProperty,const FAnimGraphNodePropertyBinding & InBinding)
```

Границы Ctags · строки 992–1023

```
994 Объявляет — FAnimNodeSinglePropertyHandler& Handler = ServicedProperties.FindOrAdd(InProperty->GetFName());
996 Объявляет — TArray<FString> DestPropertyPath;
999 Если (Cast<UClass>(InProperty->Owner.ToUObject()) == nullptr)
1001   Записывает в Handler.bInstanceIsTarget значение false
1002   Вызывает DestPropertyPath.Add(NodeVariableProperty->GetName())
1004 Иначе
1006   Записывает в Handler.bInstanceIsTarget значение true
1009 Если (InBinding.ArrayIndex != INDEX_NONE)
1011   Вызывает DestPropertyPath.Add(FString::Printf(TEXT("%s[%d]"), *InProperty->GetName(), InBinding.ArrayIndex))
1013 Иначе
1015   Вызывает DestPropertyPath.Add(InProperty->GetName())
1018 Объявляет — FPropertyCopyRecord& CopyRecord = Handler.CopyRecords.Emplace_GetRef(InBinding.PropertyPath, DestPropertyPath);
1019 Записывает в CopyRecord.DestProperty значение InProperty
1020 Записывает в CopyRecord.DestArrayIndex значение InBinding.ArrayIndex
1021 Записывает в CopyRecord.BindingContextId значение InBinding.ContextId
1022 Записывает в CopyRecord.bOnlyUpdateWhenActive значение InBinding.bOnlyUpdateWhenActive
```

<a id="sym-997096"></a>

## UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::BuildFastPathCopyRecords

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Base.cpp, строка 1025 · function

```
void UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::BuildFastPathCopyRecords(IAnimBlueprintPostExpansionStepContext & InCompilationContext)
```

Границы Ctags с фрагментами · строки 1025–1085

```
1027 Операция — typedef bool (UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::*GraphCheckerFunc)(FCopyRecordGraphCheckContext&, UEdGraphPin*);
1029 Объявляет — GraphCheckerFunc GraphCheckerFuncs[] = { &UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::CheckForSplitPinAccess, &UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::CheckForVariableGet, &UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::CheckForLogicalNot, &UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::CheckForStructMemberAccess, &UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::CheckForArrayAccess, };
1038 Если (GetDefault<UEngine>()->bOptimizeAnimBlueprintMemberVariableAccess)
1040   Перебор — for (TPair<FName, FAnimNodeSinglePropertyHandler>& ServicedPropPair : ServicedProperties)
1042     Объявляет — TArray<FPropertyCopyRecord> AllAdditionalCopyRecords;
1044     Перебор — for (FPropertyCopyRecord& CopyRecord : ServicedPropPair.Value.CopyRecords)
1046       Если (CopyRecord.SourcePropertyPath.Num() == 0)
1048         Объявляет — TArray<FPropertyCopyRecord> AdditionalCopyRecords;
1050         Объявляет — FCopyRecordGraphCheckContext Context(CopyRecord, AdditionalCopyRecords, InCompilationContext.GetMessageLog());
1052         Перебор — for (GraphCheckerFunc& CheckFunc : GraphCheckerFuncs)
1054           Если ((this->*CheckFunc)(Context, CopyRecord.DestPin))
1056             Выходит из ближайшего цикла или switch — break;
1060         Если (AdditionalCopyRecords.Num() > 0)
1062           Перебор — for(FPropertyCopyRecord& AdditionalCopyRecord : AdditionalCopyRecords)
1064             Вызывает CheckForMemberOnlyAccess(AdditionalCopyRecord, AdditionalCopyRecord.DestPin)
1067           Записывает в CopyRecord значение AdditionalCopyRecords[0]
1069           Цикл — for(int32 AdditionalRecordIndex = 1; AdditionalRecordIndex < AdditionalCopyRecords.Num(); ++AdditionalRecordIndex)
1071             Вызывает AllAdditionalCopyRecords.Add(AdditionalCopyRecords[AdditionalRecordIndex])
1074         Иначе
1076           Вызывает CheckForMemberOnlyAccess(CopyRecord, CopyRecord.DestPin)
1082     Вызывает ServicedPropPair.Value.CopyRecords.Append(AllAdditionalCopyRecords)
```

<a id="sym-997097"></a>

## GetFullyQualifiedPathFromPin

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Base.cpp, строка 1087 · function

```
void GetFullyQualifiedPathFromPin(const UEdGraphPin * Pin,TArray<FString> & OutPath)
```

AST · строки 1087–1100

```
1089 Объявляет — FString PinName = Pin->PinName.ToString();
1090 Цикл с условием — while (Pin->ParentPin != nullptr)
1092   Записывает в PinName[Pin->ParentPin->PinName.GetStringLength()] значение TEXT('.')
1093   Записывает в Pin значение Pin->ParentPin
1096 Вызывает UE::String::ParseTokens(PinName, TEXT('.'), [&OutPath](FStringView InStringView) { OutPath.Add(FString(InStringView)); })
```

<a id="sym-997098"></a>

## GetFullyQualifiedPathFromPin::__anon83e8258d0302

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Base.cpp, строка 1097 · function

```
GetFullyQualifiedPathFromPin::__anon83e8258d0302(FStringView InStringView)
```

Лямбда AST · строки 1097–1099

```
1096 Захват лямбды — [&OutPath]
1098 Вызывает OutPath.Add(FString(InStringView))
```

<a id="sym-997099"></a>

## UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::CheckForVariableGet

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Base.cpp, строка 1102 · function

```
bool UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::CheckForVariableGet(FCopyRecordGraphCheckContext & Context,UEdGraphPin * DestPin)
```

Границы Ctags · строки 1102–1121

```
1104 Если (DestPin)
1106   Объявляет — UEdGraphPin* SourcePin = nullptr;
1107   Если (UK2Node_VariableGet* VariableGetNode = Cast<UK2Node_VariableGet>(FollowKnots(DestPin, SourcePin)))
1109     Если (VariableGetNode && VariableGetNode->IsNodePure() && VariableGetNode->VariableReference.IsSelfContext())
1111       Если (SourcePin)
1113         Вызывает GetFullyQualifiedPathFromPin(SourcePin, Context.CopyRecord->SourcePropertyPath)
1114         Возвращает true
1120 Возвращает false
```

<a id="sym-997100"></a>

## UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::CheckForLogicalNot

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Base.cpp, строка 1123 · function

```
bool UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::CheckForLogicalNot(FCopyRecordGraphCheckContext & Context,UEdGraphPin * DestPin)
```

Границы Ctags · строки 1123–1146

```
1125 Если (DestPin)
1127   Объявляет — UEdGraphPin* SourcePin = nullptr;
1128   Объявляет — UK2Node_CallFunction* CallFunctionNode = Cast<UK2Node_CallFunction>(FollowKnots(DestPin, SourcePin));
1129   Если (CallFunctionNode && CallFunctionNode->FunctionReference.GetMemberName() == FName(TEXT("Not_PreBool")))
1132     Если (UEdGraphPin* InputPin = FindFirstInputPin(CallFunctionNode))
1134       Вызывает check(InputPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Boolean)
1135       Если (CheckForVariableGet(Context, InputPin) || CheckForStructMemberAccess(Context, InputPin) || CheckForArrayAccess(Context, InputPin))
1137         Вызывает check(Context.CopyRecord->SourcePropertyPath.Num() > 0)
1138         Записывает в Context.CopyRecord->Operation значение EPostCopyOperation::LogicalNegateBool
1139         Возвращает true
1145 Возвращает false
```

<a id="sym-997101"></a>

## IsNativeBreakAllowed

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Base.cpp, строка 1157 · function

```
bool IsNativeBreakAllowed(const FName & InFunctionName)
```

AST · строки 1157–1168

```
1159 Перебор — for(const FName& FunctionName : NativeBreakFunctionNameAllowList)
1161   Если (InFunctionName == FunctionName)
1163     Возвращает true
1167 Возвращает false
```

<a id="sym-997102"></a>

## IsNativeMakeAllowed

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Base.cpp, строка 1179 · function

```
bool IsNativeMakeAllowed(const FName & InFunctionName)
```

AST · строки 1179–1190

```
1181 Перебор — for(const FName& FunctionName : NativeMakeFunctionNameAllowList)
1183   Если (InFunctionName == FunctionName)
1185     Возвращает true
1189 Возвращает false
```

<a id="sym-997103"></a>

## UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::CheckForStructMemberAccess

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Base.cpp, строка 1192 · function

```
bool UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::CheckForStructMemberAccess(FCopyRecordGraphCheckContext & Context,UEdGraphPin * DestPin)
```

Границы Ctags · строки 1192–1229

```
1194 Если (DestPin)
1196   Объявляет — UEdGraphPin* SourcePin = nullptr;
1197   Если (UK2Node_BreakStruct* BreakStructNode = Cast<UK2Node_BreakStruct>(FollowKnots(DestPin, SourcePin)))
1199     Если (UEdGraphPin* InputPin = FindFirstInputPin(BreakStructNode))
1201       Если (CheckForStructMemberAccess(Context, InputPin) || CheckForVariableGet(Context, InputPin) || CheckForArrayAccess(Context, InputPin))
1203         Вызывает check(Context.CopyRecord->SourcePropertyPath.Num() > 0)
1204         Вызывает Context.CopyRecord->SourcePropertyPath.Add(SourcePin->PinName.ToString())
1205         Возвращает true
1210   Иначе
1210     Если (UK2Node_CallFunction* NativeBreakNode = Cast<UK2Node_CallFunction>(FollowKnots(DestPin, SourcePin)))
1212       Объявляет — UFunction* Function = NativeBreakNode->FunctionReference.ResolveMember<UFunction>(UKismetMathLibrary::StaticClass());
1213       Если (Function && Function->HasMetaData(TEXT("NativeBreakFunc")) && IsNativeBreakAllowed(Function->GetFName()))
1215         Если (UEdGraphPin* InputPin = FindFirstInputPin(NativeBreakNode))
1217           Если (CheckForStructMemberAccess(Context, InputPin) || CheckForVariableGet(Context, InputPin) || CheckForArrayAccess(Context, InputPin))
1219             Вызывает check(Context.CopyRecord->SourcePropertyPath.Num() > 0)
1220             Вызывает Context.CopyRecord->SourcePropertyPath.Add(SourcePin->PinName.ToString())
1221             Возвращает true
1228 Возвращает false
```

<a id="sym-997104"></a>

## UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::CheckForSplitPinAccess

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Base.cpp, строка 1231 · function

```
bool UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::CheckForSplitPinAccess(FCopyRecordGraphCheckContext & Context,UEdGraphPin * DestPin)
```

Границы Ctags · строки 1231–1293

```
1233 Если (DestPin)
1235   Объявляет — FPropertyCopyRecord OriginalRecord = *Context.CopyRecord;
1237   Объявляет — UEdGraphPin* SourcePin = nullptr;
1238   Если (UK2Node_MakeStruct* MakeStructNode = Cast<UK2Node_MakeStruct>(FollowKnots(DestPin, SourcePin)))
1241     Объявляет — UObject* SourceObject = Context.MessageLog.FindSourceObject(MakeStructNode);
1242     Если (SourceObject && SourceObject->IsA<UAnimGraphNode_Base>())
1244       Возвращает ForEachInputPin(MakeStructNode, [this, &Context, &OriginalRecord](UEdGraphPin* InputPin) { Context.CopyRecord->SourcePropertyPath = OriginalRecord.SourcePropertyPath; if(CheckForStructMemberAccess(Context, InputPin) || CheckForVariableGet(Context, InputPin) || CheckForArrayAccess(Context, InputPin)) { check(Context.CopyRecord->DestPropertyPath.Num() > 0); FPropertyCopyRecord RecordCopy = *Context.CopyRecord; FPropertyCopyRecord& NewRecord = Context.AdditionalCopyRecords.Add_GetRef(MoveTemp(RecordCopy)); NewRecord.DestPropertyPath = OriginalRecord.DestPropertyPath; NewRecord.DestPropertyPath.Add(InputPin->PinName.ToString()); return true; } return false; })
1262   Иначе
1262     Если (UK2Node_CallFunction* NativeMakeNode = Cast<UK2Node_CallFunction>(FollowKnots(DestPin, SourcePin)))
1264       Объявляет — UFunction* Function = NativeMakeNode->FunctionReference.ResolveMember<UFunction>(UKismetMathLibrary::StaticClass());
1265       Если (Function && Function->HasMetaData(TEXT("NativeMakeFunc")) && IsNativeMakeAllowed(Function->GetFName()))
1268         Объявляет — UObject* SourceObject = Context.MessageLog.FindSourceObject(NativeMakeNode);
1269         Если (SourceObject && SourceObject->IsA<UAnimGraphNode_Base>())
1271           Возвращает ForEachInputPin(NativeMakeNode, [this, &Context, &OriginalRecord](UEdGraphPin* InputPin) { Context.CopyRecord->SourcePropertyPath = OriginalRecord.SourcePropertyPath; if(CheckForStructMemberAccess(Context, InputPin) || CheckForVariableGet(Context, InputPin) || CheckForArrayAccess(Context, InputPin)) { check(Context.CopyRecord->DestPropertyPath.Num() > 0); FPropertyCopyRecord RecordCopy = *Context.CopyRecord; FPropertyCopyRecord& NewRecord = Context.AdditionalCopyRecords.Add_GetRef(MoveTemp(RecordCopy)); NewRecord.DestPropertyPath = OriginalRecord.DestPropertyPath; NewRecord.DestPropertyPath.Add(InputPin->PinName.ToString()); return true; } return false; })
1292 Возвращает false
```

<a id="sym-997105"></a>

## UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::CheckForSplitPinAccess::__anon83e8258d0402

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Base.cpp, строка 1245 · function

```
UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::CheckForSplitPinAccess::__anon83e8258d0402(UEdGraphPin* InputPin)
```

Лямбда AST · строки 1245–1259

```
1244 Захват лямбды — [this, &Context, &OriginalRecord]
1246 Записывает в Context.CopyRecord->SourcePropertyPath значение OriginalRecord.SourcePropertyPath
1247 Если (CheckForStructMemberAccess(Context, InputPin) || CheckForVariableGet(Context, InputPin) || CheckForArrayAccess(Context, InputPin))
1249   Вызывает check(Context.CopyRecord->DestPropertyPath.Num() > 0)
1250   Объявляет — FPropertyCopyRecord RecordCopy = *Context.CopyRecord;
1251   Объявляет — FPropertyCopyRecord& NewRecord = Context.AdditionalCopyRecords.Add_GetRef(MoveTemp(RecordCopy));
1253   Записывает в NewRecord.DestPropertyPath значение OriginalRecord.DestPropertyPath
1254   Вызывает NewRecord.DestPropertyPath.Add(InputPin->PinName.ToString())
1255   Возвращает true
1258 Возвращает false
```

<a id="sym-997106"></a>

## UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::CheckForSplitPinAccess::__anon83e8258d0502

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Base.cpp, строка 1272 · function

```
UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::CheckForSplitPinAccess::__anon83e8258d0502(UEdGraphPin* InputPin)
```

Лямбда AST · строки 1272–1286

```
1271 Захват лямбды — [this, &Context, &OriginalRecord]
1273 Записывает в Context.CopyRecord->SourcePropertyPath значение OriginalRecord.SourcePropertyPath
1274 Если (CheckForStructMemberAccess(Context, InputPin) || CheckForVariableGet(Context, InputPin) || CheckForArrayAccess(Context, InputPin))
1276   Вызывает check(Context.CopyRecord->DestPropertyPath.Num() > 0)
1277   Объявляет — FPropertyCopyRecord RecordCopy = *Context.CopyRecord;
1278   Объявляет — FPropertyCopyRecord& NewRecord = Context.AdditionalCopyRecords.Add_GetRef(MoveTemp(RecordCopy));
1280   Записывает в NewRecord.DestPropertyPath значение OriginalRecord.DestPropertyPath
1281   Вызывает NewRecord.DestPropertyPath.Add(InputPin->PinName.ToString())
1282   Возвращает true
1285 Возвращает false
```

<a id="sym-997107"></a>

## UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::CheckForArrayAccess

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Base.cpp, строка 1295 · function

```
bool UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::CheckForArrayAccess(FCopyRecordGraphCheckContext & Context,UEdGraphPin * DestPin)
```

Границы Ctags · строки 1295–1332

```
1297 Если (DestPin)
1299   Объявляет — UEdGraphPin* SourcePin = nullptr;
1300   Если (UK2Node_CallArrayFunction* CallArrayFunctionNode = Cast<UK2Node_CallArrayFunction>(FollowKnots(DestPin, SourcePin)))
1302     Если (CallArrayFunctionNode->GetTargetFunction() == UKismetArrayLibrary::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UKismetArrayLibrary, Array_Get)))
1305       Объявляет — int32 ArrayIndex = INDEX_NONE;
1306       Если (UEdGraphPin* IndexPin = CallArrayFunctionNode->FindPin(TEXT("Index")))
1308         Если (IndexPin->LinkedTo.Num() > 0)
1310           Возвращает false
1313         Записывает в ArrayIndex значение FCString::Atoi(*IndexPin->DefaultValue)
1316       Если (UEdGraphPin* TargetArrayPin = CallArrayFunctionNode->FindPin(TEXT("TargetArray")))
1318         Если (CheckForVariableGet(Context, TargetArrayPin) || CheckForStructMemberAccess(Context, TargetArrayPin))
1320           Вызывает check(Context.CopyRecord->SourcePropertyPath.Num() > 0)
1321           Вызывает Context.CopyRecord->SourcePropertyPath.Last().Append(FString::Printf(TEXT("[%d]"), ArrayIndex))
1322           Возвращает true
1331 Возвращает false
```

<a id="sym-997108"></a>

## UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::CheckForMemberOnlyAccess

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Base.cpp, строка 1334 · function

```
bool UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::CheckForMemberOnlyAccess(FPropertyCopyRecord & CopyRecord,UEdGraphPin * DestPin)
```

Границы Ctags · строки 1334–1390

```
1336 Объявляет — const UAnimationGraphSchema* AnimGraphDefaultSchema = GetDefault<UAnimationGraphSchema>();
1338 Если (DestPin)
1341   Объявляет — TArray<UEdGraphPin*> PinStack;
1342   Вызывает PinStack.Add(DestPin)
1343   Цикл с условием — while(PinStack.Num() > 0)
1345     Объявляет — UEdGraphPin* CurrentPin = PinStack.Pop(EAllowShrinking::No);
1346     Перебор — for(auto& LinkedPin : CurrentPin->LinkedTo)
1348       Объявляет — UEdGraphNode* LinkedNode = LinkedPin->GetOwningNode();
1349       Если (LinkedNode)
1351         Объявляет — bool bLeafNode = true;
1352         Перебор — for(auto& Pin : LinkedNode->Pins)
1354           Если (Pin != LinkedPin && Pin->Direction == EGPD_Input && !AnimGraphDefaultSchema->IsPosePin(Pin->PinType))
1356             Записывает в bLeafNode значение false
1357             Вызывает PinStack.Add(Pin)
1361         Если (bLeafNode)
1363           Если (UK2Node_VariableGet* LinkedVariableGetNode = Cast<UK2Node_VariableGet>(LinkedNode))
1365             Если (!LinkedVariableGetNode->IsNodePure() || !LinkedVariableGetNode->VariableReference.IsSelfContext())
1368               Вызывает CopyRecord.InvalidateFastPath()
1371           Иначе
1371             Если (UK2Node_CallFunction* CallFunctionNode = Cast<UK2Node_CallFunction>(LinkedNode))
1373               Если (!CallFunctionNode->IsNodePure())
1376                 Вызывает CopyRecord.InvalidateFastPath()
1379             Иначе
1379               Если (!LinkedNode->IsA<UK2Node_TransitionRuleGetter>())
1381                 Вызывает CopyRecord.InvalidateFastPath()
1389 Возвращает CopyRecord.IsFastPath()
```

<a id="sym-997109"></a>

## UAnimBlueprintExtension_BlendSpaceGraph::HandleStartCompilingClass

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_BlendSpaceGraph.cpp, строка 8 · function

```
void UAnimBlueprintExtension_BlendSpaceGraph::HandleStartCompilingClass(const UClass * InClass,IAnimBlueprintCompilationBracketContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 8–12

```
10 Вызывает Subsystem.BlendSpaces.Empty()
11 Записывает в Class значение const_cast<UClass*>(InClass)
```

<a id="sym-997110"></a>

## UAnimBlueprintExtension_BlendSpaceGraph::AddBlendSpace

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_BlendSpaceGraph.cpp, строка 14 · function

```
UBlendSpace * UAnimBlueprintExtension_BlendSpaceGraph::AddBlendSpace(UBlendSpace * InSourceBlendSpace)
```

AST · строки 14–24

```
16 Объявляет — UBlendSpace* CopiedBlendSpace = DuplicateObject(InSourceBlendSpace, Class);
17 Вызывает CopiedBlendSpace->ClearFlags(RF_Transient)
20 Вызывает CopiedBlendSpace->SetFlags(RF_Public)
22 Вызывает Subsystem.BlendSpaces.Add(CopiedBlendSpace)
23 Возвращает CopiedBlendSpace
```

<a id="sym-997111"></a>

## UAnimBlueprintExtension_BlendSpaceGraph::HandleStartCompilingClass

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_BlendSpaceGraph.h, строка 19 · prototype

```
void UAnimBlueprintExtension_BlendSpaceGraph::HandleStartCompilingClass(const UClass * InClass,IAnimBlueprintCompilationBracketContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997109)

Комментарий исходника

```
UAnimBlueprintExtension interface
```

<a id="sym-997112"></a>

## UAnimBlueprintExtension_BlendSpaceGraph::AddBlendSpace

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_BlendSpaceGraph.h, строка 24 · prototype

```
UBlendSpace * UAnimBlueprintExtension_BlendSpaceGraph::AddBlendSpace(UBlendSpace * InSourceBlendSpace)
```

[Разбор связанной реализации](symbols-0998.md#sym-997110)

Комментарий исходника

```
Add a class-internal blendspace
@param	InSourceBlendSpace	The blendspace to duplicate
@return a duplicate of the blendspace outered to the class
```

<a id="sym-997113"></a>

## UAnimBlueprintExtension_CachedPose::HandleStartCompilingClass

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_CachedPose.cpp, строка 17 · function

```
void UAnimBlueprintExtension_CachedPose::HandleStartCompilingClass(const UClass * InClass,IAnimBlueprintCompilationBracketContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

Передаёт управление SaveCachedPoseNodes.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает SaveCachedPoseNodes.Empty()
```

<a id="sym-997114"></a>

## UAnimBlueprintExtension_CachedPose::HandlePreProcessAnimationNodes

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_CachedPose.cpp, строка 22 · function

```
void UAnimBlueprintExtension_CachedPose::HandlePreProcessAnimationNodes(TArrayView<UAnimGraphNode_Base * > InAnimNodes,IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 22–32

```
24 Перебор — for(UAnimGraphNode_Base* Node : InAnimNodes)
26   Если (UAnimGraphNode_SaveCachedPose* SavePoseRoot = Cast<UAnimGraphNode_SaveCachedPose>(Node))
29     Вызывает SaveCachedPoseNodes.Add(SavePoseRoot->CacheName, SavePoseRoot)
```

<a id="sym-997115"></a>

## UAnimBlueprintExtension_CachedPose::HandlePostProcessAnimationNodes

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_CachedPose.cpp, строка 34 · function

```
void UAnimBlueprintExtension_CachedPose::HandlePostProcessAnimationNodes(TArrayView<UAnimGraphNode_Base * > InAnimNodes,IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

Передаёт управление BuildCachedPoseNodeUpdateOrder с аргументами InCompilationContext, OutCompiledData. Сам вызов записан как отдельная инструкция.

AST · строки 34–38

```
37 Вызывает BuildCachedPoseNodeUpdateOrder(InCompilationContext, OutCompiledData)
```

<a id="sym-997116"></a>

## UAnimBlueprintExtension_CachedPose::BuildCachedPoseNodeUpdateOrder

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_CachedPose.cpp, строка 42 · function

```
void UAnimBlueprintExtension_CachedPose::BuildCachedPoseNodeUpdateOrder(IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST с фрагментами · строки 42–91

```
44 Объявляет — TArray<UAnimGraphNode_Root*> RootNodes;
45 Вызывает InCompilationContext.GetConsolidatedEventGraph()->GetNodesOfClass<UAnimGraphNode_Root>(RootNodes)
48 Вызывает RootNodes.RemoveAll([](UAnimGraphNode_Root* InPossibleRootNode) { return InPossibleRootNode->GetClass() != UAnimGraphNode_Root::StaticClass(); })
53 Объявляет — const bool bEnableDebug = (CVarAnimDebugCachePoseNodeUpdateOrder.GetValueOnAnyThread() == 1);
55 Перебор — for(UAnimGraphNode_Root* RootNode : RootNodes)
57   Объявляет — TArray<UAnimGraphNode_SaveCachedPose*> OrderedSavePoseNodes;
59   Объявляет — TArray<UAnimGraphNode_Base*> VisitedRootNodes;
61   Вызывает UE_CLOGF(bEnableDebug, LogAnimation, Display, "CachePoseNodeOrdering BEGIN")
63   Вызывает CachePoseNodeOrdering_StartNewTraversal(InCompilationContext, RootNode, OrderedSavePoseNodes, VisitedRootNodes)
65   Вызывает UE_CLOGF(bEnableDebug, LogAnimation, Display, "CachePoseNodeOrdering END")
67   Если (bEnableDebug)
69     Вызывает UE_LOGF(LogAnimation, Display, "Ordered Save Pose Node List:")
70     Перебор — for (UAnimGraphNode_SaveCachedPose* SavedPoseNode : OrderedSavePoseNodes)
72       Вызывает UE_LOGF(LogAnimation, Display, "\t%ls", *SavedPoseNode->Node.CachePoseName.ToString())
74     Вызывает UE_LOGF(LogAnimation, Display, "End List")
77   Объявляет — FCachedPoseIndices& OrderedSavedPoseIndices = OutCompiledData.GetOrderedSavedPoseIndicesMap().FindOrAdd(RootNode->Node.GetName());
79   Перебор — for(UAnimGraphNode_SaveCachedPose* PoseNode : OrderedSavePoseNodes)
81     Если (const int32* NodeIndex = InCompilationContext.GetAllocatedAnimNodeIndices().Find(PoseNode))
83       Вызывает OrderedSavedPoseIndices.OrderedSavedPoseNodeIndices.Add(*NodeIndex)
85     Иначе
87       Вызывает InCompilationContext.GetMessageLog().Error(TEXT("Failed to find index for a saved pose node while building ordered pose list."))
```

<a id="sym-997117"></a>

## UAnimBlueprintExtension_CachedPose::BuildCachedPoseNodeUpdateOrder::__anonafb07d810102

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_CachedPose.cpp, строка 49 · function

```
UAnimBlueprintExtension_CachedPose::BuildCachedPoseNodeUpdateOrder::__anonafb07d810102(UAnimGraphNode_Root* InPossibleRootNode)
```

Лямбда AST · строки 49–51

```
48 Захват лямбды — []
50 Возвращает InPossibleRootNode->GetClass() != UAnimGraphNode_Root::StaticClass()
```

<a id="sym-997118"></a>

## UAnimBlueprintExtension_CachedPose::CachePoseNodeOrdering_StartNewTraversal

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_CachedPose.cpp, строка 93 · function

```
void UAnimBlueprintExtension_CachedPose::CachePoseNodeOrdering_StartNewTraversal(IAnimBlueprintCompilationContext & InCompilationContext,UAnimGraphNode_Base * InRootNode,TArray<UAnimGraphNode_SaveCachedPose * > & OrderedSavePoseNodes,TArray<UAnimGraphNode_Base * > VisitedRootNodes)
```

AST · строки 93–132

```
95 Вызывает check(InRootNode)
96 Объявляет — UAnimGraphNode_SaveCachedPose* RootCacheNode = Cast<UAnimGraphNode_SaveCachedPose>(InRootNode);
97 Объявляет — FString RootName = RootCacheNode ? RootCacheNode->CacheName : InRootNode->GetName();
99 Объявляет — const bool bEnableDebug = (CVarAnimDebugCachePoseNodeUpdateOrder.GetValueOnAnyThread() == 1);
101 Вызывает UE_CLOGF(bEnableDebug, LogAnimation, Display, "StartNewTraversal %ls", *RootName)
104 Вызывает VisitedRootNodes.Add(InRootNode)
107 Объявляет — TArray<UAnimGraphNode_SaveCachedPose*> InternalOrderedNodes;
110 Вызывает CachePoseNodeOrdering_TraverseInternal(InCompilationContext, InRootNode, InternalOrderedNodes)
113 Вызывает UE_CLOGF(bEnableDebug, LogAnimation, Display, "Process Queue for %ls", *RootName)
114 Перебор — for (UAnimGraphNode_SaveCachedPose* QueuedCacheNode : InternalOrderedNodes)
116   Если (VisitedRootNodes.Contains(QueuedCacheNode))
118     Вызывает UE_CLOGF(bEnableDebug, LogAnimation, Display, "Process Queue SaveCachePose %ls. ALREADY VISITED, INFINITE RECURSION DETECTED! SKIPPING", *QueuedCacheNode->CacheName)
119     Вызывает InCompilationContext.GetMessageLog().Error(*FString::Printf(TEXT("Infinite recursion detected with SaveCachePose %s and %s"), *RootName, *QueuedCacheNode->CacheName))
120     Переходит к следующей итерации — continue;
122   Иначе
124     Вызывает OrderedSavePoseNodes.Remove(QueuedCacheNode)
125     Вызывает OrderedSavePoseNodes.Add(QueuedCacheNode)
127     Вызывает CachePoseNodeOrdering_StartNewTraversal(InCompilationContext, QueuedCacheNode, OrderedSavePoseNodes, VisitedRootNodes)
131 Вызывает UE_CLOGF(bEnableDebug, LogAnimation, Display, "EndNewTraversal %ls", *RootName)
```

<a id="sym-997119"></a>

## UAnimBlueprintExtension_CachedPose::CachePoseNodeOrdering_TraverseInternal_SubGraph

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_CachedPose.cpp, строка 134 · function

```
void UAnimBlueprintExtension_CachedPose::CachePoseNodeOrdering_TraverseInternal_SubGraph(IAnimBlueprintCompilationContext & InCompilationContext,UEdGraph * InGraph,TArray<UAnimGraphNode_SaveCachedPose * > & OrderedSavePoseNodes)
```

AST · строки 134–159

```
136 Объявляет — const bool bEnableDebug = (CVarAnimDebugCachePoseNodeUpdateOrder.GetValueOnAnyThread() == 1);
137 Вызывает UE_CLOGF(bEnableDebug, LogAnimation, Display, "ProcessGraph %ls", *InGraph->GetName())
139 Если (InGraph->Schema->IsChildOf(UAnimationGraphSchema::StaticClass()))
141   Объявляет — TArray<UAnimGraphNode_Base*> PotentialRootNodes;
142   Вызывает InGraph->GetNodesOfClass(PotentialRootNodes)
144   Перебор — for (UAnimGraphNode_Base* PotentialRootNode : PotentialRootNodes)
146     Если (PotentialRootNode->IsNodeRootSet())
148       Вызывает CachePoseNodeOrdering_TraverseInternal(InCompilationContext, PotentialRootNode, OrderedSavePoseNodes)
152 Иначе
154   Перебор — for(UEdGraph* SubGraph : InGraph->SubGraphs)
156     Вызывает CachePoseNodeOrdering_TraverseInternal_SubGraph(InCompilationContext, SubGraph, OrderedSavePoseNodes)
```

<a id="sym-997120"></a>

## UAnimBlueprintExtension_CachedPose::CachePoseNodeOrdering_TraverseInternal

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_CachedPose.cpp, строка 161 · function

```
void UAnimBlueprintExtension_CachedPose::CachePoseNodeOrdering_TraverseInternal(IAnimBlueprintCompilationContext & InCompilationContext,UAnimGraphNode_Base * InAnimGraphNode,TArray<UAnimGraphNode_SaveCachedPose * > & OrderedSavePoseNodes)
```

AST · строки 161–198

```
163 Объявляет — TArray<UAnimGraphNode_Base*> LinkedAnimNodes;
164 Вызывает InCompilationContext.GetLinkedAnimNodes(InAnimGraphNode, LinkedAnimNodes)
166 Объявляет — const bool bEnableDebug = (CVarAnimDebugCachePoseNodeUpdateOrder.GetValueOnAnyThread() == 1);
168 Перебор — for (UAnimGraphNode_Base* LinkedNode : LinkedAnimNodes)
170   Вызывает UE_CLOGF(bEnableDebug, LogAnimation, Display, "\t Processing %ls", *LinkedNode->GetName())
171   Если (UAnimGraphNode_UseCachedPose* UsePoseNode = Cast<UAnimGraphNode_UseCachedPose>(LinkedNode))
173     Если (UAnimGraphNode_SaveCachedPose* SaveNode = UsePoseNode->SaveCachedPoseNode.Get())
175       Вызывает UE_CLOGF(bEnableDebug, LogAnimation, Display, "\t Queueing SaveCachePose %ls", *SaveNode->CacheName)
178       Вызывает OrderedSavePoseNodes.Remove(SaveNode)
179       Вызывает OrderedSavePoseNodes.Add(SaveNode)
182   Иначе
184     Объявляет — TArray<UEdGraph*> SubGraphs = LinkedNode->GetSubGraphs();
185     Если (SubGraphs.Num() > 0)
187       Перебор — for (UEdGraph* SubGraph : SubGraphs)
189         Вызывает CachePoseNodeOrdering_TraverseInternal_SubGraph(InCompilationContext, SubGraph, OrderedSavePoseNodes)
192     Иначе
194       Вызывает CachePoseNodeOrdering_TraverseInternal(InCompilationContext, LinkedNode, OrderedSavePoseNodes)
```

<a id="sym-997121"></a>

## UAnimBlueprintExtension_CachedPose::GetSaveCachedPoseNodes

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_CachedPose.cpp, строка 200 · function

```
const TMap<FString,UAnimGraphNode_SaveCachedPose * > & UAnimBlueprintExtension_CachedPose::GetSaveCachedPoseNodes() const
```

Границы Ctags · строки 200–203

```
202 Возвращает SaveCachedPoseNodes
```

<a id="sym-997122"></a>

## UAnimBlueprintExtension_CachedPose::GetSaveCachedPoseNodes

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_CachedPose.h, строка 23 · prototype

```
const TMap<FString,UAnimGraphNode_SaveCachedPose * > & UAnimBlueprintExtension_CachedPose::GetSaveCachedPoseNodes() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997121)

Комментарий исходника

```
Get the map of cache name to encountered save cached pose nodes
```

<a id="sym-997123"></a>

## UAnimBlueprintExtension_CachedPose::HandleStartCompilingClass

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_CachedPose.h, строка 26 · prototype

```
void UAnimBlueprintExtension_CachedPose::HandleStartCompilingClass(const UClass * InClass,IAnimBlueprintCompilationBracketContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997113)

<a id="sym-997124"></a>

## UAnimBlueprintExtension_CachedPose::HandlePreProcessAnimationNodes

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_CachedPose.h, строка 27 · prototype

```
void UAnimBlueprintExtension_CachedPose::HandlePreProcessAnimationNodes(TArrayView<UAnimGraphNode_Base * > InAnimNodes,IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997114)

<a id="sym-997125"></a>

## UAnimBlueprintExtension_CachedPose::HandlePostProcessAnimationNodes

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_CachedPose.h, строка 28 · prototype

```
void UAnimBlueprintExtension_CachedPose::HandlePostProcessAnimationNodes(TArrayView<UAnimGraphNode_Base * > InAnimNodes,IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997115)

<a id="sym-997126"></a>

## UAnimBlueprintExtension_CachedPose::BuildCachedPoseNodeUpdateOrder

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_CachedPose.h, строка 31 · prototype

```
void UAnimBlueprintExtension_CachedPose::BuildCachedPoseNodeUpdateOrder(IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997116)

Комментарий исходника

```
Builds the update order list for saved pose nodes in this blueprint
```

<a id="sym-997127"></a>

## UAnimBlueprintExtension_CachedPose::CachePoseNodeOrdering_StartNewTraversal

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_CachedPose.h, строка 34 · prototype

```
void UAnimBlueprintExtension_CachedPose::CachePoseNodeOrdering_StartNewTraversal(IAnimBlueprintCompilationContext & InCompilationContext,UAnimGraphNode_Base * InRootNode,TArray<UAnimGraphNode_SaveCachedPose * > & OrderedSavePoseNodes,TArray<UAnimGraphNode_Base * > VisitedRootNodes)
```

[Разбор связанной реализации](symbols-0998.md#sym-997118)

Комментарий исходника

```
Traverses a graph to collect save pose nodes starting at InRootNode, then processes each node
```

<a id="sym-997128"></a>

## UAnimBlueprintExtension_CachedPose::CachePoseNodeOrdering_TraverseInternal_SubGraph

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_CachedPose.h, строка 37 · prototype

```
void UAnimBlueprintExtension_CachedPose::CachePoseNodeOrdering_TraverseInternal_SubGraph(IAnimBlueprintCompilationContext & InCompilationContext,UEdGraph * InGraph,TArray<UAnimGraphNode_SaveCachedPose * > & OrderedSavePoseNodes)
```

[Разбор связанной реализации](symbols-0998.md#sym-997119)

Комментарий исходника

```
Traverse a node's subgraph to collect save pose nodes
```

<a id="sym-997129"></a>

## UAnimBlueprintExtension_CachedPose::CachePoseNodeOrdering_TraverseInternal

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_CachedPose.h, строка 40 · prototype

```
void UAnimBlueprintExtension_CachedPose::CachePoseNodeOrdering_TraverseInternal(IAnimBlueprintCompilationContext & InCompilationContext,UAnimGraphNode_Base * InAnimGraphNode,TArray<UAnimGraphNode_SaveCachedPose * > & OrderedSavePoseNodes)
```

[Разбор связанной реализации](symbols-0998.md#sym-997120)

Комментарий исходника

```
Traverses a graph to collect save pose nodes starting at InAnimGraphNode, does NOT process saved pose nodes afterwards
```

<a id="sym-997130"></a>

## UAnimBlueprintExtension_CallFunction::HandleStartCompilingClass

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_CallFunction.cpp, строка 8 · function

```
void UAnimBlueprintExtension_CallFunction::HandleStartCompilingClass(const UClass * InClass,IAnimBlueprintCompilationBracketContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 8–12

```
10 Записывает в Counter значение 0
11 Вызывает CustomEventNames.Empty()
```

<a id="sym-997131"></a>

## UAnimBlueprintExtension_CallFunction::AddCustomEventName

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_CallFunction.cpp, строка 14 · function

```
FName UAnimBlueprintExtension_CallFunction::AddCustomEventName(UAnimGraphNode_Base * InNode)
```

AST · строки 14–21

```
16 Объявляет — static FName BaseName(TEXT("AnimNode_CallFunction_EventStub"));
17 Объявляет — FName Name(BaseName, Counter++);
18 Вызывает CustomEventNames.Add(InNode, Name)
20 Возвращает Name
```

<a id="sym-997132"></a>

## UAnimBlueprintExtension_CallFunction::FindCustomEventName

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_CallFunction.cpp, строка 23 · function

```
FName UAnimBlueprintExtension_CallFunction::FindCustomEventName(UAnimGraphNode_Base * InNode) const
```

AST · строки 23–30

```
25 Если (const FName* ExistingName = CustomEventNames.Find(InNode))
27   Возвращает *ExistingName
29 Возвращает NAME_None
```

<a id="sym-997133"></a>

## UAnimBlueprintExtension_CallFunction::HandleStartCompilingClass

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_CallFunction.h, строка 17 · prototype

```
void UAnimBlueprintExtension_CallFunction::HandleStartCompilingClass(const UClass * InClass,IAnimBlueprintCompilationBracketContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997130)

<a id="sym-997134"></a>

## UAnimBlueprintExtension_CallFunction::AddCustomEventName

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_CallFunction.h, строка 20 · prototype

```
FName UAnimBlueprintExtension_CallFunction::AddCustomEventName(UAnimGraphNode_Base * InNode)
```

[Разбор связанной реализации](symbols-0998.md#sym-997131)

Комментарий исходника

```
Add a custom event name for the specified node
```

<a id="sym-997135"></a>

## UAnimBlueprintExtension_CallFunction::FindCustomEventName

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_CallFunction.h, строка 23 · prototype

```
FName UAnimBlueprintExtension_CallFunction::FindCustomEventName(UAnimGraphNode_Base * InNode) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997132)

Комментарий исходника

```
Find the custom event name for the specified node. @return NAME_None if the node was not found
```

<a id="sym-997136"></a>

## UAnimBlueprintExtension_LinkedAnimGraph::HandlePreProcessAnimationNodes

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_LinkedAnimGraph.cpp, строка 12 · function

```
void UAnimBlueprintExtension_LinkedAnimGraph::HandlePreProcessAnimationNodes(TArrayView<UAnimGraphNode_Base * > InAnimNodes,IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 12–21

```
14 Перебор — for(UAnimGraphNode_Base* AnimNode : InAnimNodes)
16   Если (UAnimGraphNode_LinkedAnimGraphBase* LinkedAnimGraphBase = Cast<UAnimGraphNode_LinkedAnimGraphBase>(AnimNode))
18     Вызывает LinkedAnimGraphBase->AllocatePoseLinks()
```

<a id="sym-997137"></a>

## UAnimBlueprintExtension_LinkedAnimGraph::HandlePreProcessAnimationNodes

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_LinkedAnimGraph.h, строка 21 · prototype

```
void UAnimBlueprintExtension_LinkedAnimGraph::HandlePreProcessAnimationNodes(TArrayView<UAnimGraphNode_Base * > InAnimNodes,IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997136)

Комментарий исходника

```
UAnimBlueprintExtension interface
```

<a id="sym-997138"></a>

## UAnimBlueprintExtension_LinkedInputPose::HandlePreProcessAnimationNodes

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_LinkedInputPose.cpp, строка 12 · function

```
void UAnimBlueprintExtension_LinkedInputPose::HandlePreProcessAnimationNodes(TArrayView<UAnimGraphNode_Base * > InAnimNodes,IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 12–21

```
14 Перебор — for(UAnimGraphNode_Base* AnimNode : InAnimNodes)
16   Если (UAnimGraphNode_LinkedInputPose* LinkedInputPose = Cast<UAnimGraphNode_LinkedInputPose>(AnimNode))
18     Вызывает LinkedInputPose->AnalyzeLinks(InAnimNodes)
```

<a id="sym-997139"></a>

## UAnimBlueprintExtension_LinkedInputPose::HandlePreProcessAnimationNodes

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_LinkedInputPose.h, строка 21 · prototype

```
void UAnimBlueprintExtension_LinkedInputPose::HandlePreProcessAnimationNodes(TArrayView<UAnimGraphNode_Base * > InAnimNodes,IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997138)

Комментарий исходника

```
UAnimBlueprintExtension interface
```

<a id="sym-997140"></a>

## UAnimBlueprintExtension_PropertyAccess::ContextId_Automatic

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_PropertyAccess.cpp, строка 41 · prototype

```
const FName UAnimBlueprintExtension_PropertyAccess::ContextId_Automatic(NAME_None)
```

Реализация для этой записи пока не установлена.

<a id="sym-997141"></a>

## UAnimBlueprintExtension_PropertyAccess::AddCopy

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_PropertyAccess.cpp, строка 48 · function

```
FPropertyAccessHandle UAnimBlueprintExtension_PropertyAccess::AddCopy(TArrayView<FString> InSourcePath,TArrayView<FString> InDestPath,const FName & InContextId,UObject * InObject)
```

AST · строки 48–55

```
50 Если (PropertyAccessLibraryCompiler.IsValid())
52   Возвращает PropertyAccessLibraryCompiler->AddCopy(InSourcePath, InDestPath, InContextId, InObject)
54 Возвращает FPropertyAccessHandle()
```

<a id="sym-997142"></a>

## UAnimBlueprintExtension_PropertyAccess::AddAccess

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_PropertyAccess.cpp, строка 57 · function

```
FPropertyAccessHandle UAnimBlueprintExtension_PropertyAccess::AddAccess(TArrayView<FString> InPath,UObject * InObject)
```

AST · строки 57–64

```
59 Если (PropertyAccessLibraryCompiler.IsValid())
61   Возвращает PropertyAccessLibraryCompiler->AddAccess(InPath, InObject)
63 Возвращает FPropertyAccessHandle()
```

<a id="sym-997143"></a>

## UAnimBlueprintExtension_PropertyAccess::HandleStartCompilingClass

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_PropertyAccess.cpp, строка 66 · function

```
void UAnimBlueprintExtension_PropertyAccess::HandleStartCompilingClass(const UClass * InClass,IAnimBlueprintCompilationBracketContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 66–162

```
68 Объявляет — IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor");
70 Объявляет — FCompilerResultsLog& MessageLog = InCompilationContext.GetMessageLog();
72 Объявляет — FPropertyAccessLibraryCompilerArgs Args(Subsystem.Library, InClass);
73 Записывает в Args.OnDetermineBatchId значение FOnPropertyAccessDetermineBatchId::CreateLambda([&MessageLog](const FPropertyAccessCopyContext& InContext) -> int32 { if(InContext.ContextId == ContextId_Automatic) { if(InContext.bSourceThreadSafe && InContext.bDestThreadSafe) { // Can only be in the worker thread batch if both endpoints are thread-safe return (int32)EAnimPropertyAccessCallSite::WorkerThread_Unbatched; } else { return (int32)EAnimPropertyAccessCallSite::GameThread_Batched_PreEventGraph; } } else if(InContext.ContextId == ContextId_UnBatched_ThreadSafe) { if(InContext.bSourceThreadSafe && InContext.bDestThreadSafe) { // Can only be in the worker thread batch if both endpoints are thread-safe return (int32)EAnimPropertyAccessCallSite::WorkerThread_Unbatched; } else { if(!InContext.bSourceThreadSafe) { MessageLog.Warning(*FText::Format(LOCTEXT("ThreadSafetyIncompatible", "@@ '{0}' is not thread-safe, access will be performed on the game thread (pre-event graph) and cached"), InContext.SourcePathAsText).ToString(), InContext.Object); } if(!InContext.bDestThreadSafe) { MessageLog.Warning(*FText::Format(LOCTEXT("ThreadSafetyIncompatible", "@@ '{0}' is not thread-safe, access will be performed on the game thread (pre-event graph) and cached"), InContext.DestPathAsText).ToString(), InContext.Object); } return (int32)EAnimPropertyAccessCallSite::GameThread_Batched_PreEventGraph; } } else if(InContext.ContextId == ContextId_Batched_GameThreadPreEventGraph) { return (int32)EAnimPropertyAccessCallSite::GameThread_Batched_PreEventGraph; } else if(InContext.ContextId == ContextId_Batched_GameThreadPostEventGraph) { return (int32)EAnimPropertyAccessCallSite::GameThread_Batched_PostEventGraph; } else if(InContext.ContextId == ContextId_Batched_WorkerThreadPreEventGraph) { if(InContext.bSourceThreadSafe && InContext.bDestThreadSafe) { return (int32)EAnimPropertyAccessCallSite::WorkerThread_Batched_PreEventGraph; } else { if(!InContext.bSourceThreadSafe) { MessageLog.Warning(*FText::Format(LOCTEXT("ThreadSafetyIncompatible", "@@ '{0}' is not thread-safe, access will be performed on the game thread (pre-event graph) and cached"), InContext.SourcePathAsText).ToString(), InContext.Object); } if(!InContext.bDestThreadSafe) { MessageLog.Warning(*FText::Format(LOCTEXT("ThreadSafetyIncompatible", "@@ '{0}' is not thread-safe, access will be performed on the game thread (pre-event graph) and cached"), InContext.DestPathAsText).ToString(), InContext.Object); } return (int32)EAnimPropertyAccessCallSite::GameThread_Batched_PreEventGraph; } } else if(InContext.ContextId == ContextId_Batched_WorkerThreadPostEventGraph) { if(InContext.bSourceThreadSafe && InContext.bDestThreadSafe) { return (int32)EAnimPropertyAccessCallSite::WorkerThread_Batched_PostEventGraph; } else { if(!InContext.bSourceThreadSafe) { MessageLog.Warning(*FText::Format(LOCTEXT("ThreadSafetyIncompatible", "@@ '{0}' is not thread-safe, access will be performed on the game thread (pre-event graph) and cached"), InContext.SourcePathAsText).ToString(), InContext.Object); } if(!InContext.bDestThreadSafe) { MessageLog.Warning(*FText::Format(LOCTEXT("ThreadSafetyIncompatible", "@@ '{0}' is not thread-safe, access will be performed on the game thread (pre-event graph) and cached"), InContext.DestPathAsText).ToString(), InContext.Object); } return (int32)EAnimPropertyAccessCallSite::GameThread_Batched_PreEventGraph; } } else { MessageLog.Warning(*FText::Format(LOCTEXT("UnknownContext", "@@ has unknown context '{0}', access will be performed on the game thread (pre-event graph) and cached"), FText::FromName(InContext.ContextId)).ToString(), InContext.Object); return (int32)EAnimPropertyAccessCallSite::GameThread_Batched_PreEventGraph; } })
160 Записывает в PropertyAccessLibraryCompiler значение PropertyAccessEditor.MakePropertyAccessCompiler(Args)
161 Вызывает PropertyAccessLibraryCompiler->BeginCompilation()
```

<a id="sym-997144"></a>

## UAnimBlueprintExtension_PropertyAccess::HandleStartCompilingClass::__anonb1fe06090102

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_PropertyAccess.cpp, строка 74 · function

```
int32 UAnimBlueprintExtension_PropertyAccess::HandleStartCompilingClass::__anonb1fe06090102(const FPropertyAccessCopyContext& InContext)
```

Лямбда AST · строки 74–158

```
73 Захват лямбды — [&MessageLog]
75 Если (InContext.ContextId == ContextId_Automatic)
77   Если (InContext.bSourceThreadSafe && InContext.bDestThreadSafe)
80     Возвращает (int32)EAnimPropertyAccessCallSite::WorkerThread_Unbatched
82   Иначе
84     Возвращает (int32)EAnimPropertyAccessCallSite::GameThread_Batched_PreEventGraph
87 Иначе
87   Если (InContext.ContextId == ContextId_UnBatched_ThreadSafe)
89     Если (InContext.bSourceThreadSafe && InContext.bDestThreadSafe)
92       Возвращает (int32)EAnimPropertyAccessCallSite::WorkerThread_Unbatched
94     Иначе
96       Если (!InContext.bSourceThreadSafe)
98         Вызывает MessageLog.Warning(*FText::Format(LOCTEXT("ThreadSafetyIncompatible", "@@ '{0}' is not thread-safe, access will be performed on the game thread (pre-event graph) and cached"), InContext.SourcePathAsText).ToString(), InContext.Object)
100       Если (!InContext.bDestThreadSafe)
102         Вызывает MessageLog.Warning(*FText::Format(LOCTEXT("ThreadSafetyIncompatible", "@@ '{0}' is not thread-safe, access will be performed on the game thread (pre-event graph) and cached"), InContext.DestPathAsText).ToString(), InContext.Object)
104       Возвращает (int32)EAnimPropertyAccessCallSite::GameThread_Batched_PreEventGraph
107   Иначе
107     Если (InContext.ContextId == ContextId_Batched_GameThreadPreEventGraph)
109       Возвращает (int32)EAnimPropertyAccessCallSite::GameThread_Batched_PreEventGraph
111     Иначе
111       Если (InContext.ContextId == ContextId_Batched_GameThreadPostEventGraph)
113         Возвращает (int32)EAnimPropertyAccessCallSite::GameThread_Batched_PostEventGraph
115       Иначе
115         Если (InContext.ContextId == ContextId_Batched_WorkerThreadPreEventGraph)
117           Если (InContext.bSourceThreadSafe && InContext.bDestThreadSafe)
119             Возвращает (int32)EAnimPropertyAccessCallSite::WorkerThread_Batched_PreEventGraph
121           Иначе
123             Если (!InContext.bSourceThreadSafe)
125               Вызывает MessageLog.Warning(*FText::Format(LOCTEXT("ThreadSafetyIncompatible", "@@ '{0}' is not thread-safe, access will be performed on the game thread (pre-event graph) and cached"), InContext.SourcePathAsText).ToString(), InContext.Object)
127             Если (!InContext.bDestThreadSafe)
129               Вызывает MessageLog.Warning(*FText::Format(LOCTEXT("ThreadSafetyIncompatible", "@@ '{0}' is not thread-safe, access will be performed on the game thread (pre-event graph) and cached"), InContext.DestPathAsText).ToString(), InContext.Object)
131             Возвращает (int32)EAnimPropertyAccessCallSite::GameThread_Batched_PreEventGraph
134         Иначе
134           Если (InContext.ContextId == ContextId_Batched_WorkerThreadPostEventGraph)
136             Если (InContext.bSourceThreadSafe && InContext.bDestThreadSafe)
138               Возвращает (int32)EAnimPropertyAccessCallSite::WorkerThread_Batched_PostEventGraph
140             Иначе
142               Если (!InContext.bSourceThreadSafe)
144                 Вызывает MessageLog.Warning(*FText::Format(LOCTEXT("ThreadSafetyIncompatible", "@@ '{0}' is not thread-safe, access will be performed on the game thread (pre-event graph) and cached"), InContext.SourcePathAsText).ToString(), InContext.Object)
146               Если (!InContext.bDestThreadSafe)
148                 Вызывает MessageLog.Warning(*FText::Format(LOCTEXT("ThreadSafetyIncompatible", "@@ '{0}' is not thread-safe, access will be performed on the game thread (pre-event graph) and cached"), InContext.DestPathAsText).ToString(), InContext.Object)
150               Возвращает (int32)EAnimPropertyAccessCallSite::GameThread_Batched_PreEventGraph
153           Иначе
155             Вызывает MessageLog.Warning(*FText::Format(LOCTEXT("UnknownContext", "@@ has unknown context '{0}', access will be performed on the game thread (pre-event graph) and cached"), FText::FromName(InContext.ContextId)).ToString(), InContext.Object)
156             Возвращает (int32)EAnimPropertyAccessCallSite::GameThread_Batched_PreEventGraph
```

<a id="sym-997145"></a>

## UAnimBlueprintExtension_PropertyAccess::HandleFinishCompilingClass

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_PropertyAccess.cpp, строка 164 · function

```
void UAnimBlueprintExtension_PropertyAccess::HandleFinishCompilingClass(const UClass * InClass,IAnimBlueprintCompilationBracketContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 164–187

```
166 Вызывает OnPreLibraryCompiledDelegate.Broadcast()
168 Если (!PropertyAccessLibraryCompiler->FinishCompilation())
170   Вызывает PropertyAccessLibraryCompiler->IterateErrors([&InCompilationContext](const FText& InErrorText, UObject* InObject) { // Output any property access errors as warnings if(InObject) { InCompilationContext.GetMessageLog().Warning(*InErrorText.ToString(), InObject); } else { InCompilationContext.GetMessageLog().Warning(*InErrorText.ToString()); } })
184 Вызывает OnPostLibraryCompiledDelegate.Broadcast(InCompilationContext, OutCompiledData)
186 Вызывает PropertyAccessLibraryCompiler.Reset()
```

<a id="sym-997146"></a>

## UAnimBlueprintExtension_PropertyAccess::HandleFinishCompilingClass::__anonb1fe06090202

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_PropertyAccess.cpp, строка 171 · function

```
UAnimBlueprintExtension_PropertyAccess::HandleFinishCompilingClass::__anonb1fe06090202(const FText& InErrorText, UObject* InObject)
```

Лямбда AST · строки 171–181

```
170 Захват лямбды — [&InCompilationContext]
173 Если (InObject)
175   Вызывает InCompilationContext.GetMessageLog().Warning(*InErrorText.ToString(), InObject)
177 Иначе
179   Вызывает InCompilationContext.GetMessageLog().Warning(*InErrorText.ToString())
```

<a id="sym-997147"></a>

## UAnimBlueprintExtension_PropertyAccess::GetCompiledHandle

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_PropertyAccess.cpp, строка 189 · function

```
FCompiledPropertyAccessHandle UAnimBlueprintExtension_PropertyAccess::GetCompiledHandle(FPropertyAccessHandle InHandle) const
```

AST · строки 189–196

```
191 Если (PropertyAccessLibraryCompiler.IsValid())
193   Возвращает PropertyAccessLibraryCompiler->GetCompiledHandle(InHandle)
195 Возвращает FCompiledPropertyAccessHandle()
```

<a id="sym-997148"></a>

## UAnimBlueprintExtension_PropertyAccess::GetCompiledHandleAccessType

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_PropertyAccess.cpp, строка 198 · function

```
EPropertyAccessCopyType UAnimBlueprintExtension_PropertyAccess::GetCompiledHandleAccessType(FPropertyAccessHandle InHandle) const
```

AST · строки 198–205

```
200 Если (PropertyAccessLibraryCompiler.IsValid())
202   Возвращает PropertyAccessLibraryCompiler->GetCompiledHandleAccessType(InHandle)
204 Возвращает EPropertyAccessCopyType::None
```

<a id="sym-997149"></a>

## UAnimBlueprintExtension_PropertyAccess::GetCompiledHandleContext

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_PropertyAccess.cpp, строка 207 · function

```
FText UAnimBlueprintExtension_PropertyAccess::GetCompiledHandleContext(FCompiledPropertyAccessHandle InHandle)
```

AST · строки 207–212

```
209 Объявляет — UEnum* EnumClass = StaticEnum<EAnimPropertyAccessCallSite>();
210 Вызывает check(EnumClass != nullptr)
211 Возвращает EnumClass->GetDisplayNameTextByValue(InHandle.GetBatchId())
```

<a id="sym-997150"></a>

## UAnimBlueprintExtension_PropertyAccess::GetCompiledHandleContextDesc

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_PropertyAccess.cpp, строка 214 · function

```
FText UAnimBlueprintExtension_PropertyAccess::GetCompiledHandleContextDesc(FCompiledPropertyAccessHandle InHandle)
```

AST · строки 214–219

```
216 Объявляет — UEnum* EnumClass = StaticEnum<EAnimPropertyAccessCallSite>();
217 Вызывает check(EnumClass != nullptr)
218 Возвращает EnumClass->GetToolTipTextByIndex(InHandle.GetBatchId())
```

<a id="sym-997151"></a>

## UAnimBlueprintExtension_PropertyAccess::ContextRequiresCachedVariable

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_PropertyAccess.cpp, строка 221 · function

```
bool UAnimBlueprintExtension_PropertyAccess::ContextRequiresCachedVariable(FName InName)
```

AST · строки 221–250

```
223 Если (InName == ContextId_Automatic)
226   Возвращает false
228 Иначе
228   Если (InName == ContextId_UnBatched_ThreadSafe)
230     Возвращает false
232   Иначе
232     Если (InName == ContextId_Batched_WorkerThreadPreEventGraph)
234       Возвращает true
236     Иначе
236       Если (InName == ContextId_Batched_WorkerThreadPostEventGraph)
238         Возвращает true
240       Иначе
240         Если (InName == ContextId_Batched_GameThreadPreEventGraph)
242           Возвращает true
244         Иначе
244           Если (InName == ContextId_Batched_GameThreadPostEventGraph)
246             Возвращает true
249 Возвращает false
```

<a id="sym-997152"></a>

## UAnimBlueprintExtension_PropertyAccess::ExpandPropertyAccess

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_PropertyAccess.cpp, строка 252 · function

```
void UAnimBlueprintExtension_PropertyAccess::ExpandPropertyAccess(FKismetCompilerContext & InCompilerContext,TArrayView<FString> InSourcePath,UEdGraph * InParentGraph,UEdGraphPin * InTargetPin) const
```

AST · строки 252–470

```
254 Вызывает check(InParentGraph)
255 Вызывает check(InTargetPin)
257 Объявляет — IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor");
259 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
261 Объявляет — UEdGraphNode* SourceNode = InTargetPin->GetOwningNode();
262 Вызывает check(SourceNode)
265 Объявляет — UEdGraphPin* CurrentPin = nullptr;
267 Объявляет — auto SpawnVariableGetNode = [&CurrentPin, &InCompilerContext, &SourceNode, &InParentGraph](FName InPropertyName) { const UEdGraphSchema* GraphSchema = InParentGraph->GetSchema(); if(CurrentPin == nullptr) { // No current pin means we must be at the start of a chain with a 'self' member UK2Node_VariableGet* VariableGetNode = InCompilerContext.SpawnIntermediateNode<UK2Node_VariableGet>(SourceNode, InParentGraph); VariableGetNode->VariableReference.SetSelfMember(InPropertyName); VariableGetNode->AllocateDefaultPins(); // Find pin that we just created - variable out pin is now CurrentPin CurrentPin = VariableGetNode->FindPinChecked(VariableGetNode->GetVarName()); } else { // Current pin means we must be a class or a struct context if(UClass* Class = Cast<UClass>(CurrentPin->PinType.PinSubCategoryObject.Get())) { UK2Node_VariableGet* VariableGetNode = InCompilerContext.SpawnIntermediateNode<UK2Node_VariableGet>(SourceNode, InParentGraph); VariableGetNode->VariableReference.SetExternalMember(InPropertyName, Class); VariableGetNode->AllocateDefaultPins(); // Link current to target, connection must succeed UEdGraphPin* TargetPin = VariableGetNode->FindPinChecked(UEdGraphSchema_K2::PN_Self); bool bSucceeded = GraphSchema->TryCreateConnection(CurrentPin, TargetPin); if(!bSucceeded) { InCompilerContext.MessageLog.Error(*LOCTEXT("VariableConnectionFailed", "@@ ICE: could not connect variable when expanding node").ToString(), SourceNode); } // Find pin that we just created - variable out pin is now CurrentPin CurrentPin = VariableGetNode->FindPinChecked(VariableGetNode->GetVarName()); } else if(UScriptStruct* ScriptStruct = Cast<UScriptStruct>(CurrentPin->PinType.PinSubCategoryObject.Get())) { // Create a break struct/split pin node const UEdGraphSchema_K2* K2Schema = CastChecked<UEdGraphSchema_K2>(InParentGraph->GetSchema()); UK2Node* SplitPinNode = K2Schema->CreateSplitPinNode(CurrentPin, UEdGraphSchema_K2::FCreateSplitPinNodeParams(&InCompilerContext, InParentGraph)); if(UK2Node_BreakStruct* BreakStructNode = Cast<UK2Node_BreakStruct>(SplitPinNode)) { // If we made a 'break struct' node, then we need to take into account that all the pins may not be visible for(FOptionalPinFromProperty& OptionalPin : BreakStructNode->ShowPinForProperties) { OptionalPin.bShowPin = true; } BreakStructNode->ReconstructNode(); } UEdGraphPin* InputPin = SplitPinNode->FindPinByPredicate([ScriptStruct](UEdGraphPin* InPin) { if(InPin && InPin->Direction == EGPD_Input && InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Struct) { if(UScriptStruct* PinStruct = Cast<UScriptStruct>(InPin->PinType.PinSubCategoryObject.Get())) { return PinStruct == ScriptStruct; } } return false; }); check(InputPin); CurrentPin->MakeLinkTo(InputPin); // Current pin is the property of the struct // Note that this can fail if the struct failed to spawn a valid pin // Some custom struct pin logic (e.g. bOverride_* pins) can cause this to occur if(UEdGraphPin* FoundPin = SplitPinNode->FindPin(InPropertyName)) { CurrentPin = FoundPin; } } } };
342 Объявляет — IPropertyAccessEditor::FResolvePropertyAccessArgs Args;
343 Записывает в Args.PropertyFunction значение [&CurrentPin, &InCompilerContext, &SourceNode, &InParentGraph, &SpawnVariableGetNode](int32 InSegmentIndex, FProperty* InProperty, int32 InStaticArrayIndex) { SpawnVariableGetNode(InProperty->GetFName()); }
348 Записывает в Args.ArrayFunction значение [&CurrentPin, &InCompilerContext, &SourceNode, &InParentGraph, &SpawnVariableGetNode](int32 InSegmentIndex, FArrayProperty* InProperty, int32 InArrayIndex) { // First spawn a variable get to get the array into CurrentPin SpawnVariableGetNode(InProperty->GetFName()); // Spawn an array item getter UK2Node_GetArrayItem* GetArrayItemNode = InCompilerContext.SpawnIntermediateNode<UK2Node_GetArrayItem>(SourceNode, InParentGraph); GetArrayItemNode->AllocateDefaultPins(); UEdGraphPin* ArrayPin = GetArrayItemNode->GetTargetArrayPin(); UEdGraphPin* ResultPin = GetArrayItemNode->GetResultPin(); UEdGraphPin* IndexPin = GetArrayItemNode->GetIndexPin(); check(ArrayPin && ResultPin && IndexPin); // Fill in the array index pin default value IndexPin->DefaultValue = FString::FromInt(InArrayIndex); // Connect up the array variable output (CurrentPin) to the array pin const UEdGraphSchema* GraphSchema = InParentGraph->GetSchema(); check(CurrentPin); bool bSucceeded = GraphSchema->TryCreateConnection(CurrentPin, ArrayPin); if(!bSucceeded) { InCompilerContext.MessageLog.Error(*LOCTEXT("ArrayConnectionFailed", "@@ ICE: could not connect array when expanding node").ToString(), SourceNode); } // Array element is now the current pin CurrentPin = ResultPin; }
378 Записывает в Args.FunctionFunction значение [&CurrentPin, &InCompilerContext, &SourceNode, &InParentGraph](int32 InSegmentIndex, UFunction* InFunction, FProperty* InReturnProperty) { // Spawn a function call UK2Node_CallFunction* CallFunctionNode = InCompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(SourceNode, InParentGraph); CallFunctionNode->SetFromFunction(InFunction); CallFunctionNode->AllocateDefaultPins(); if(CurrentPin) { // If we have a current pin, hook it up to self UEdGraphPin* SelfPin = CallFunctionNode->FindPinChecked(UEdGraphSchema_K2::PN_Self); const UEdGraphSchema* GraphSchema = InParentGraph->GetSchema(); bool bSucceeded = GraphSchema->TryCreateConnection(CurrentPin, SelfPin); if(!bSucceeded) { InCompilerContext.MessageLog.Error(*LOCTEXT("FunctionConnectionFailed", "@@ ICE: could not connect function when expanding node").ToString(), SourceNode); } } // The new current pin is the return value UEdGraphPin* ReturnValuePin = CallFunctionNode->GetReturnValuePin(); check(ReturnValuePin); CurrentPin = ReturnValuePin; }
404 Объявляет — FPropertyAccessResolveResult Result = PropertyAccessEditor.ResolvePropertyAccess(InCompilerContext.Blueprint->SkeletonGeneratedClass, InSourcePath, Args);
405 Если (Result.Result == EPropertyAccessResolveResult::Succeeded)
407   Объявляет — const UEdGraphSchema* GraphSchema = InParentGraph->GetSchema();
410   Вызывает check(CurrentPin)
411   Если (InTargetPin->Direction == CurrentPin->Direction)
413     Если (K2Schema->ArePinTypesCompatible(InTargetPin->PinType, CurrentPin->PinType, InCompilerContext.NewClass))
415       Вызывает InCompilerContext.MovePinLinksToIntermediate(*InTargetPin, *CurrentPin)
417     Иначе
420       Если (TOptional<UEdGraphSchema_K2::FSearchForAutocastFunctionResults> AutoCastResults = K2Schema->SearchForAutocastFunction(CurrentPin->PinType, InTargetPin->PinType))
422         Объявляет — UK2Node_CallFunction* AutoCastNode = InCompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(SourceNode, InParentGraph);
423         Вызывает AutoCastNode->FunctionReference.SetExternalMember(AutoCastResults->TargetFunction, AutoCastResults->FunctionOwner)
424         Вызывает AutoCastNode->AllocateDefaultPins()
427         Объявляет — UEdGraphPin* OutputPin = AutoCastNode->FindPinByPredicate([K2Schema, InTargetPin, &InCompilerContext](UEdGraphPin* InPin) { return InPin->Direction == EGPD_Output && K2Schema->ArePinTypesCompatible(InPin->PinType, InTargetPin->PinType, InCompilerContext.NewClass); });
432         Объявляет — UEdGraphPin* InputPin = AutoCastNode->FindPinByPredicate([K2Schema, CurrentPin, &InCompilerContext](UEdGraphPin* InPin) { return InPin->Direction == EGPD_Input && K2Schema->ArePinTypesCompatible(InPin->PinType, CurrentPin->PinType, InCompilerContext.NewClass); });
437         Если (InputPin && OutputPin)
439           Объявляет — bool bSucceeded = GraphSchema->TryCreateConnection(CurrentPin, InputPin);
440           Если (!bSucceeded)
442             Вызывает InCompilerContext.MessageLog.Error(*LOCTEXT("AutocastConnectionFailed", "@@ ICE: could not connect autocast when expanding node").ToString(), SourceNode)
444           Иначе
446             Записывает в CurrentPin значение OutputPin
447             Вызывает InCompilerContext.MovePinLinksToIntermediate(*InTargetPin, *CurrentPin)
450         Иначе
452           Вызывает InCompilerContext.MessageLog.Error(*LOCTEXT("AutocastPinsConnectionFailed", "@@ ICE: could not find pins on autocast when expanding node").ToString(), SourceNode)
455       Иначе
457         Вызывает InCompilerContext.MessageLog.Error(*LOCTEXT("AutocastFunctionExpansionFailed", "@@ could not make auto-cast function when expanding node").ToString(), SourceNode)
461   Иначе
463     Объявляет — bool bSucceeded = GraphSchema->TryCreateConnection(CurrentPin, InTargetPin);
464     Если (!bSucceeded)
466       Вызывает InCompilerContext.MessageLog.Error(*LOCTEXT("TargetConnectionFailed", "@@ ICE: could not connect target when expanding node").ToString(), SourceNode)
```

<a id="sym-997153"></a>

## UAnimBlueprintExtension_PropertyAccess::ExpandPropertyAccess::__anonb1fe06090302

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_PropertyAccess.cpp, строка 268 · function

```
UAnimBlueprintExtension_PropertyAccess::ExpandPropertyAccess::__anonb1fe06090302(FName InPropertyName)
```

Лямбда AST · строки 268–340

```
267 Захват лямбды — [&CurrentPin, &InCompilerContext, &SourceNode, &InParentGraph]
269 Объявляет — const UEdGraphSchema* GraphSchema = InParentGraph->GetSchema();
271 Если (CurrentPin == nullptr)
274   Объявляет — UK2Node_VariableGet* VariableGetNode = InCompilerContext.SpawnIntermediateNode<UK2Node_VariableGet>(SourceNode, InParentGraph);
275   Вызывает VariableGetNode->VariableReference.SetSelfMember(InPropertyName)
276   Вызывает VariableGetNode->AllocateDefaultPins()
279   Записывает в CurrentPin значение VariableGetNode->FindPinChecked(VariableGetNode->GetVarName())
281 Иначе
284   Если (UClass* Class = Cast<UClass>(CurrentPin->PinType.PinSubCategoryObject.Get()))
286     Объявляет — UK2Node_VariableGet* VariableGetNode = InCompilerContext.SpawnIntermediateNode<UK2Node_VariableGet>(SourceNode, InParentGraph);
287     Вызывает VariableGetNode->VariableReference.SetExternalMember(InPropertyName, Class)
288     Вызывает VariableGetNode->AllocateDefaultPins()
291     Объявляет — UEdGraphPin* TargetPin = VariableGetNode->FindPinChecked(UEdGraphSchema_K2::PN_Self);
292     Объявляет — bool bSucceeded = GraphSchema->TryCreateConnection(CurrentPin, TargetPin);
293     Если (!bSucceeded)
295       Вызывает InCompilerContext.MessageLog.Error(*LOCTEXT("VariableConnectionFailed", "@@ ICE: could not connect variable when expanding node").ToString(), SourceNode)
299     Записывает в CurrentPin значение VariableGetNode->FindPinChecked(VariableGetNode->GetVarName())
301   Иначе
301     Если (UScriptStruct* ScriptStruct = Cast<UScriptStruct>(CurrentPin->PinType.PinSubCategoryObject.Get()))
304       Объявляет — const UEdGraphSchema_K2* K2Schema = CastChecked<UEdGraphSchema_K2>(InParentGraph->GetSchema());
305       Объявляет — UK2Node* SplitPinNode = K2Schema->CreateSplitPinNode(CurrentPin, UEdGraphSchema_K2::FCreateSplitPinNodeParams(&InCompilerContext, InParentGraph));
306       Если (UK2Node_BreakStruct* BreakStructNode = Cast<UK2Node_BreakStruct>(SplitPinNode))
309         Перебор — for(FOptionalPinFromProperty& OptionalPin : BreakStructNode->ShowPinForProperties)
311           Записывает в OptionalPin.bShowPin значение true
314         Вызывает BreakStructNode->ReconstructNode()
316       Объявляет — UEdGraphPin* InputPin = SplitPinNode->FindPinByPredicate([ScriptStruct](UEdGraphPin* InPin) { if(InPin && InPin->Direction == EGPD_Input && InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Struct) { if(UScriptStruct* PinStruct = Cast<UScriptStruct>(InPin->PinType.PinSubCategoryObject.Get())) { return PinStruct == ScriptStruct; } } return false; });
328       Вызывает check(InputPin)
329       Вызывает CurrentPin->MakeLinkTo(InputPin)
334       Если (UEdGraphPin* FoundPin = SplitPinNode->FindPin(InPropertyName))
336         Записывает в CurrentPin значение FoundPin
```

<a id="sym-997154"></a>

## UAnimBlueprintExtension_PropertyAccess::ExpandPropertyAccess::__anonb1fe06090302::__anonb1fe06090402

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_PropertyAccess.cpp, строка 317 · function

```
UAnimBlueprintExtension_PropertyAccess::ExpandPropertyAccess::__anonb1fe06090302::__anonb1fe06090402(UEdGraphPin* InPin)
```

Лямбда AST · строки 317–327

```
316 Захват лямбды — [ScriptStruct]
318 Если (InPin && InPin->Direction == EGPD_Input && InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Struct)
320   Если (UScriptStruct* PinStruct = Cast<UScriptStruct>(InPin->PinType.PinSubCategoryObject.Get()))
322     Возвращает PinStruct == ScriptStruct
326 Возвращает false
```

<a id="sym-997155"></a>

## UAnimBlueprintExtension_PropertyAccess::ExpandPropertyAccess::__anonb1fe06090502

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_PropertyAccess.cpp, строка 344 · function

```
UAnimBlueprintExtension_PropertyAccess::ExpandPropertyAccess::__anonb1fe06090502(int32 InSegmentIndex, FProperty* InProperty, int32 InStaticArrayIndex)
```

Лямбда AST · строки 344–346

```
343 Захват лямбды — [&CurrentPin, &InCompilerContext, &SourceNode, &InParentGraph, &SpawnVariableGetNode]
345 Вызывает SpawnVariableGetNode(InProperty->GetFName())
```

<a id="sym-997156"></a>

## UAnimBlueprintExtension_PropertyAccess::ExpandPropertyAccess::__anonb1fe06090602

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_PropertyAccess.cpp, строка 349 · function

```
UAnimBlueprintExtension_PropertyAccess::ExpandPropertyAccess::__anonb1fe06090602(int32 InSegmentIndex, FArrayProperty* InProperty, int32 InArrayIndex)
```

Лямбда AST · строки 349–376

```
348 Захват лямбды — [&CurrentPin, &InCompilerContext, &SourceNode, &InParentGraph, &SpawnVariableGetNode]
351 Вызывает SpawnVariableGetNode(InProperty->GetFName())
354 Объявляет — UK2Node_GetArrayItem* GetArrayItemNode = InCompilerContext.SpawnIntermediateNode<UK2Node_GetArrayItem>(SourceNode, InParentGraph);
355 Вызывает GetArrayItemNode->AllocateDefaultPins()
357 Объявляет — UEdGraphPin* ArrayPin = GetArrayItemNode->GetTargetArrayPin();
358 Объявляет — UEdGraphPin* ResultPin = GetArrayItemNode->GetResultPin();
359 Объявляет — UEdGraphPin* IndexPin = GetArrayItemNode->GetIndexPin();
360 Вызывает check(ArrayPin && ResultPin && IndexPin)
363 Записывает в IndexPin->DefaultValue значение FString::FromInt(InArrayIndex)
366 Объявляет — const UEdGraphSchema* GraphSchema = InParentGraph->GetSchema();
367 Вызывает check(CurrentPin)
368 Объявляет — bool bSucceeded = GraphSchema->TryCreateConnection(CurrentPin, ArrayPin);
369 Если (!bSucceeded)
371   Вызывает InCompilerContext.MessageLog.Error(*LOCTEXT("ArrayConnectionFailed", "@@ ICE: could not connect array when expanding node").ToString(), SourceNode)
375 Записывает в CurrentPin значение ResultPin
```

<a id="sym-997157"></a>

## UAnimBlueprintExtension_PropertyAccess::ExpandPropertyAccess::__anonb1fe06090702

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_PropertyAccess.cpp, строка 379 · function

```
UAnimBlueprintExtension_PropertyAccess::ExpandPropertyAccess::__anonb1fe06090702(int32 InSegmentIndex, UFunction* InFunction, FProperty* InReturnProperty)
```

Лямбда AST · строки 379–402

```
378 Захват лямбды — [&CurrentPin, &InCompilerContext, &SourceNode, &InParentGraph]
381 Объявляет — UK2Node_CallFunction* CallFunctionNode = InCompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(SourceNode, InParentGraph);
382 Вызывает CallFunctionNode->SetFromFunction(InFunction)
383 Вызывает CallFunctionNode->AllocateDefaultPins()
385 Если (CurrentPin)
388   Объявляет — UEdGraphPin* SelfPin = CallFunctionNode->FindPinChecked(UEdGraphSchema_K2::PN_Self);
390   Объявляет — const UEdGraphSchema* GraphSchema = InParentGraph->GetSchema();
391   Объявляет — bool bSucceeded = GraphSchema->TryCreateConnection(CurrentPin, SelfPin);
392   Если (!bSucceeded)
394     Вызывает InCompilerContext.MessageLog.Error(*LOCTEXT("FunctionConnectionFailed", "@@ ICE: could not connect function when expanding node").ToString(), SourceNode)
399 Объявляет — UEdGraphPin* ReturnValuePin = CallFunctionNode->GetReturnValuePin();
400 Вызывает check(ReturnValuePin)
401 Записывает в CurrentPin значение ReturnValuePin
```

<a id="sym-997158"></a>

## UAnimBlueprintExtension_PropertyAccess::ExpandPropertyAccess::__anonb1fe06090802

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_PropertyAccess.cpp, строка 428 · function

```
UAnimBlueprintExtension_PropertyAccess::ExpandPropertyAccess::__anonb1fe06090802(UEdGraphPin* InPin)
```

Лямбда AST · строки 428–430

```
427 Захват лямбды — [K2Schema, InTargetPin, &InCompilerContext]
429 Возвращает InPin->Direction == EGPD_Output && K2Schema->ArePinTypesCompatible(InPin->PinType, InTargetPin->PinType, InCompilerContext.NewClass)
```

<a id="sym-997159"></a>

## UAnimBlueprintExtension_PropertyAccess::ExpandPropertyAccess::__anonb1fe06090902

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_PropertyAccess.cpp, строка 433 · function

```
UAnimBlueprintExtension_PropertyAccess::ExpandPropertyAccess::__anonb1fe06090902(UEdGraphPin* InPin)
```

Лямбда AST · строки 433–435

```
432 Захват лямбды — [K2Schema, CurrentPin, &InCompilerContext]
434 Возвращает InPin->Direction == EGPD_Input && K2Schema->ArePinTypesCompatible(InPin->PinType, CurrentPin->PinType, InCompilerContext.NewClass)
```

<a id="sym-997160"></a>

## UAnimBlueprintExtension_StateMachine::HandleBeginCompilation

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_StateMachine.cpp, строка 23 · function

```
void UAnimBlueprintExtension_StateMachine::HandleBeginCompilation(IAnimBlueprintCompilerCreationContext & InCreationContext)
```

AST · строки 23–26

```
25 Вызывает InCreationContext.RegisterKnownGraphSchema(UAnimationStateMachineSchema::StaticClass())
```

<a id="sym-997161"></a>

## UAnimBlueprintExtension_StateMachine::HandleStartCompilingClass

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_StateMachine.cpp, строка 28 · function

```
void UAnimBlueprintExtension_StateMachine::HandleStartCompilingClass(const UClass * InClass,IAnimBlueprintCompilationBracketContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 28–33

```
30 Вызывает FoundGetterNodes.Empty()
31 Вызывает RootTransitionGetters.Empty()
32 Вызывает RootGraphAnimGetters.Empty()
```

<a id="sym-997162"></a>

## UAnimBlueprintExtension_StateMachine::HandlePreProcessAnimationNodes

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_StateMachine.cpp, строка 35 · function

```
void UAnimBlueprintExtension_StateMachine::HandlePreProcessAnimationNodes(TArrayView<UAnimGraphNode_Base * > InAnimNodes,IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 35–41

```
37 Вызывает InCompilationContext.GetConsolidatedEventGraph()->GetNodesOfClass<UK2Node_TransitionRuleGetter>(RootTransitionGetters)
40 Вызывает InCompilationContext.GetConsolidatedEventGraph()->GetNodesOfClass<UK2Node_AnimGetter>(RootGraphAnimGetters)
```

<a id="sym-997163"></a>

## UAnimBlueprintExtension_StateMachine::HandlePostProcessAnimationNodes

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_StateMachine.cpp, строка 43 · function

```
void UAnimBlueprintExtension_StateMachine::HandlePostProcessAnimationNodes(TArrayView<UAnimGraphNode_Base * > InAnimNodes,IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 43–62

```
46 Цикл — for (auto GetterIt = RootTransitionGetters.CreateIterator(); GetterIt; ++GetterIt)
48   Вызывает ProcessTransitionGetter(*GetterIt, nullptr, InCompilationContext, OutCompiledData)
52 Перебор — for(UK2Node_AnimGetter* RootGraphGetter : RootGraphAnimGetters)
54   Вызывает AutoWireAnimGetter(RootGraphGetter, nullptr, InCompilationContext, OutCompiledData)
58 Перебор — for(UK2Node_AnimGetter* Getter : FoundGetterNodes)
60   Вызывает AutoWireAnimGetter(Getter, nullptr, InCompilationContext, OutCompiledData)
```

<a id="sym-997164"></a>

## UAnimBlueprintExtension_StateMachine::SpawnCallAnimInstanceFunction

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_StateMachine.cpp, строка 64 · function

```
UK2Node_CallFunction * UAnimBlueprintExtension_StateMachine::SpawnCallAnimInstanceFunction(IAnimBlueprintCompilationContext & InCompilationContext,UEdGraphNode * SourceNode,FName FunctionName)
```

AST · строки 64–72

```
67 Объявляет — UK2Node_CallFunction* FunctionCall = InCompilationContext.SpawnIntermediateNode<UK2Node_CallFunction>(SourceNode);
68 Вызывает FunctionCall->FunctionReference.SetSelfMember(FunctionName)
69 Вызывает FunctionCall->AllocateDefaultPins()
71 Возвращает FunctionCall
```

<a id="sym-997165"></a>

## UAnimBlueprintExtension_StateMachine::ProcessTransitionGetter

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_StateMachine.cpp, строка 74 · function

```
void UAnimBlueprintExtension_StateMachine::ProcessTransitionGetter(UK2Node_TransitionRuleGetter * Getter,UAnimStateTransitionNode * TransitionNode,IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 74–393

```
77 Объявляет — UEdGraphPin* OutputPin = Getter->GetOutputPin();
79 Объявляет — UEdGraphPin* SourceTimePin = NULL;
80 Объявляет — UAnimationAsset* AnimAsset= NULL;
81 Объявляет — int32 PlayerNodeIndex = INDEX_NONE;
83 Если (UAnimGraphNode_Base* SourcePlayerNode = Getter->AssociatedAnimAssetPlayerNode)
86   Объявляет — UAnimGraphNode_Base* TrueSourceNode = InCompilationContext.GetMessageLog().FindSourceObjectTypeChecked<UAnimGraphNode_Base>(SourcePlayerNode);
87   Объявляет — UAnimGraphNode_Base* UndertypedPlayerNode = InCompilationContext.GetSourceNodeToProcessedNodeMap().FindRef(TrueSourceNode);
89   Если (UndertypedPlayerNode == NULL)
91     Вызывает InCompilationContext.GetMessageLog().Error(TEXT("ICE: Player node @@ was not processed prior to handling a transition getter @@ that used it"), SourcePlayerNode, Getter)
92     Завершает вызов без значения
96   Объявляет — UEdGraph* PlayerGraph = UndertypedPlayerNode->GetGraph();
97   Если (!PlayerGraph->Nodes.Contains(UndertypedPlayerNode))
99     Вызывает InCompilationContext.GetMessageLog().Error(TEXT("@@ is not associated with a node in @@; please delete and recreate it"), Getter, PlayerGraph)
103   Записывает в PlayerNodeIndex значение InCompilationContext.GetAllocationIndexOfNode(UndertypedPlayerNode)
104   Если (PlayerNodeIndex == INDEX_NONE)
106     Вызывает InCompilationContext.GetMessageLog().Error(*LOCTEXT("BadAnimAssetNodeUsedInGetter", "@@ doesn't have a valid associated AnimAsset node.  Delete and recreate it").ToString(), Getter)
110   Объявляет — UScriptStruct* TimePropertyInStructType = NULL;
111   Объявляет — const TCHAR* TimePropertyName = NULL;
112   Если (UndertypedPlayerNode->DoesSupportTimeForTransitionGetter())
114     Записывает в AnimAsset значение UndertypedPlayerNode->GetAnimationAsset()
115     Записывает в TimePropertyInStructType значение UndertypedPlayerNode->GetTimePropertyStruct()
116     Записывает в TimePropertyName значение UndertypedPlayerNode->GetTimePropertyName()
118   Иначе
120     Вызывает InCompilationContext.GetMessageLog().Error(TEXT("@@ is associated with @@, which is an unexpected type"), Getter, UndertypedPlayerNode)
123   Объявляет — bool bNeedTimePin = false;
126   Выбор ветви — switch (Getter->GetterType)
128     Ветка ETransitionGetter::AnimationAsset_GetCurrentTime
129     Ветка ETransitionGetter::AnimationAsset_GetCurrentTimeFraction
130     Ветка ETransitionGetter::AnimationAsset_GetTimeFromEnd
131     Ветка ETransitionGetter::AnimationAsset_GetTimeFromEndFraction
132       Записывает в bNeedTimePin значение true
133       Выходит из ближайшего цикла или switch — break;
134     Ветка default
135       Записывает в bNeedTimePin значение false
136       Выходит из ближайшего цикла или switch — break;
139   Если (bNeedTimePin && (PlayerNodeIndex != INDEX_NONE) && (TimePropertyName != NULL) && (TimePropertyInStructType != NULL))
141     Объявляет — const FProperty* NodeProperty = InCompilationContext.GetAllocatedPropertiesByIndex().FindChecked(PlayerNodeIndex);
144     Объявляет — UK2Node_StructMemberGet* TimeReadNode = InCompilationContext.SpawnIntermediateNode<UK2Node_StructMemberGet>(Getter, InCompilationContext.GetConsolidatedEventGraph());
145     Вызывает TimeReadNode->VariableReference.SetSelfMember(NodeProperty->GetFName())
146     Записывает в TimeReadNode->StructType значение TimePropertyInStructType
148     Вызывает TimeReadNode->AllocatePinsForSingleMemberGet(TimePropertyName)
149     Записывает в SourceTimePin значение TimeReadNode->FindPinChecked(TimePropertyName)
154 Объявляет — UK2Node_CallFunction* GetterHelper = NULL;
155 Выбор ветви — switch (Getter->GetterType)
157   Ветка ETransitionGetter::AnimationAsset_GetCurrentTime
158     Если ((AnimAsset != NULL) && (SourceTimePin != NULL))
160       Записывает в GetterHelper значение SpawnCallAnimInstanceFunction(InCompilationContext, Getter, TEXT("GetInstanceAssetPlayerTime"))
161       Записывает в GetterHelper->FindPinChecked(TEXT("AssetPlayerIndex"))->DefaultValue значение FString::FromInt(PlayerNodeIndex)
163     Иначе
165       Если (Getter->AssociatedAnimAssetPlayerNode)
167         Вызывает InCompilationContext.GetMessageLog().Error(TEXT("Please replace @@ with Get Relevant Anim Time. @@ has no animation asset"), Getter, Getter->AssociatedAnimAssetPlayerNode)
169       Иначе
171         Вызывает InCompilationContext.GetMessageLog().Error(TEXT("@@ is not asscociated with an asset player"), Getter)
174     Выходит из ближайшего цикла или switch — break;
175   Ветка ETransitionGetter::AnimationAsset_GetLength
176     Если (AnimAsset != NULL)
178       Записывает в GetterHelper значение SpawnCallAnimInstanceFunction(InCompilationContext, Getter, TEXT("GetInstanceAssetPlayerLength"))
179       Записывает в GetterHelper->FindPinChecked(TEXT("AssetPlayerIndex"))->DefaultValue значение FString::FromInt(PlayerNodeIndex)
181     Иначе
183       Если (Getter->AssociatedAnimAssetPlayerNode)
185         Вызывает InCompilationContext.GetMessageLog().Error(TEXT("Please replace @@ with Get Relevant Anim Length. @@ has no animation asset"), Getter, Getter->AssociatedAnimAssetPlayerNode)
187       Иначе
189         Вызывает InCompilationContext.GetMessageLog().Error(TEXT("@@ is not asscociated with an asset player"), Getter)
192     Выходит из ближайшего цикла или switch — break;
193   Ветка ETransitionGetter::AnimationAsset_GetCurrentTimeFraction
194     Если ((AnimAsset != NULL) && (SourceTimePin != NULL))
196       Записывает в GetterHelper значение SpawnCallAnimInstanceFunction(InCompilationContext, Getter, TEXT("GetInstanceAssetPlayerTimeFraction"))
197       Записывает в GetterHelper->FindPinChecked(TEXT("AssetPlayerIndex"))->DefaultValue значение FString::FromInt(PlayerNodeIndex)
199     Иначе
201       Если (Getter->AssociatedAnimAssetPlayerNode)
203         Вызывает InCompilationContext.GetMessageLog().Error(TEXT("Please replace @@ with Get Relevant Anim Time Fraction. @@ has no animation asset"), Getter, Getter->AssociatedAnimAssetPlayerNode)
205       Иначе
207         Вызывает InCompilationContext.GetMessageLog().Error(TEXT("@@ is not asscociated with an asset player"), Getter)
210     Выходит из ближайшего цикла или switch — break;
211   Ветка ETransitionGetter::AnimationAsset_GetTimeFromEnd
212     Если ((AnimAsset != NULL) && (SourceTimePin != NULL))
214       Записывает в GetterHelper значение SpawnCallAnimInstanceFunction(InCompilationContext, Getter, TEXT("GetInstanceAssetPlayerTimeFromEnd"))
215       Записывает в GetterHelper->FindPinChecked(TEXT("AssetPlayerIndex"))->DefaultValue значение FString::FromInt(PlayerNodeIndex)
217     Иначе
219       Если (Getter->AssociatedAnimAssetPlayerNode)
221         Вызывает InCompilationContext.GetMessageLog().Error(TEXT("Please replace @@ with Get Relevant Anim Time Remaining. @@ has no animation asset"), Getter, Getter->AssociatedAnimAssetPlayerNode)
223       Иначе
225         Вызывает InCompilationContext.GetMessageLog().Error(TEXT("@@ is not asscociated with an asset player"), Getter)
228     Выходит из ближайшего цикла или switch — break;
229   Ветка ETransitionGetter::AnimationAsset_GetTimeFromEndFraction
230     Если ((AnimAsset != NULL) && (SourceTimePin != NULL))
232       Записывает в GetterHelper значение SpawnCallAnimInstanceFunction(InCompilationContext, Getter, TEXT("GetInstanceAssetPlayerTimeFromEndFraction"))
233       Записывает в GetterHelper->FindPinChecked(TEXT("AssetPlayerIndex"))->DefaultValue значение FString::FromInt(PlayerNodeIndex)
235     Иначе
237       Если (Getter->AssociatedAnimAssetPlayerNode)
239         Вызывает InCompilationContext.GetMessageLog().Error(TEXT("Please replace @@ with Get Relevant Anim Time Remaining Fraction. @@ has no animation asset"), Getter, Getter->AssociatedAnimAssetPlayerNode)
241       Иначе
243         Вызывает InCompilationContext.GetMessageLog().Error(TEXT("@@ is not asscociated with an asset player"), Getter)
246     Выходит из ближайшего цикла или switch — break;
248   Ветка ETransitionGetter::CurrentTransitionDuration
250     Вызывает check(TransitionNode)
251     Если (UAnimStateNode* SourceStateNode = InCompilationContext.GetMessageLog().FindSourceObjectTypeChecked<UAnimStateNode>(TransitionNode->GetPreviousState()))
253       Если (UObject* SourceTransitionNode = InCompilationContext.GetMessageLog().FindSourceObject(TransitionNode))
255         Если (FStateMachineDebugData* DebugData = OutCompiledData.GetAnimBlueprintDebugData().StateMachineDebugData.Find(SourceStateNode->GetGraph()))
257           Если (int32* pStateIndex = DebugData->NodeToStateIndex.Find(SourceStateNode))
259             Объявляет — const int32 StateIndex = *pStateIndex;
262             Объявляет — UAnimGraphNode_Base* CompiledMachineInstanceNode = InCompilationContext.GetSourceNodeToProcessedNodeMap().FindChecked(DebugData->MachineInstanceNode.Get());
263             Объявляет — const int32 MachinePropertyIndex = InCompilationContext.GetAllocatedAnimNodeIndices().FindChecked(CompiledMachineInstanceNode);
264             Объявляет — int32 TransitionPropertyIndex = INDEX_NONE;
266             Цикл — for(auto TransIt = DebugData->NodeToTransitionIndex.CreateConstIterator(); TransIt; ++TransIt)
268               Объявляет — const UEdGraphNode* CurrTransNode = TransIt.Key().Get();
270               Если (CurrTransNode == SourceTransitionNode)
272                 Записывает в TransitionPropertyIndex значение TransIt.Value()
273                 Выходит из ближайшего цикла или switch — break;
277             Если (TransitionPropertyIndex != INDEX_NONE)
279               Записывает в GetterHelper значение SpawnCallAnimInstanceFunction(InCompilationContext, Getter, TEXT("GetInstanceTransitionCrossfadeDuration"))
280               Записывает в GetterHelper->FindPinChecked(TEXT("MachineIndex"))->DefaultValue значение FString::FromInt(MachinePropertyIndex)
281               Записывает в GetterHelper->FindPinChecked(TEXT("TransitionIndex"))->DefaultValue значение FString::FromInt(TransitionPropertyIndex)
288     Выходит из ближайшего цикла или switch — break;
290   Ветка ETransitionGetter::ArbitraryState_GetBlendWeight
292     Если (Getter->AssociatedStateNode)
294       Если (UAnimStateNode* SourceStateNode = InCompilationContext.GetMessageLog().FindSourceObjectTypeChecked<UAnimStateNode>(Getter->AssociatedStateNode))
296         Если (FStateMachineDebugData* DebugData = OutCompiledData.GetAnimBlueprintDebugData().StateMachineDebugData.Find(SourceStateNode->GetGraph()))
298           Если (int32* pStateIndex = DebugData->NodeToStateIndex.Find(SourceStateNode))
300             Объявляет — const int32 StateIndex = *pStateIndex;
304             Объявляет — UAnimGraphNode_Base* CompiledMachineInstanceNode = InCompilationContext.GetSourceNodeToProcessedNodeMap().FindChecked(DebugData->MachineInstanceNode.Get());
305             Объявляет — const int32 MachinePropertyIndex = InCompilationContext.GetAllocatedAnimNodeIndices().FindChecked(CompiledMachineInstanceNode);
307             Записывает в GetterHelper значение SpawnCallAnimInstanceFunction(InCompilationContext, Getter, TEXT("GetInstanceStateWeight"))
308             Записывает в GetterHelper->FindPinChecked(TEXT("MachineIndex"))->DefaultValue значение FString::FromInt(MachinePropertyIndex)
309             Записывает в GetterHelper->FindPinChecked(TEXT("StateIndex"))->DefaultValue значение FString::FromInt(StateIndex)
315     Если (GetterHelper == NULL)
317       Вызывает InCompilationContext.GetMessageLog().Error(TEXT("@@ is not associated with a valid state"), Getter)
320     Выходит из ближайшего цикла или switch — break;
322   Ветка ETransitionGetter::CurrentState_ElapsedTime
324     Вызывает check(TransitionNode)
325     Если (UAnimStateNode* SourceStateNode = InCompilationContext.GetMessageLog().FindSourceObjectTypeChecked<UAnimStateNode>(TransitionNode->GetPreviousState()))
327       Если (FStateMachineDebugData* DebugData = OutCompiledData.GetAnimBlueprintDebugData().StateMachineDebugData.Find(SourceStateNode->GetGraph()))
330         Объявляет — UAnimGraphNode_Base* CompiledMachineInstanceNode = InCompilationContext.GetSourceNodeToProcessedNodeMap().FindChecked(DebugData->MachineInstanceNode.Get());
331         Объявляет — const int32 MachinePropertyIndex = InCompilationContext.GetAllocatedAnimNodeIndices().FindChecked(CompiledMachineInstanceNode);
333         Записывает в GetterHelper значение SpawnCallAnimInstanceFunction(InCompilationContext, Getter, TEXT("GetInstanceCurrentStateElapsedTime"))
334         Записывает в GetterHelper->FindPinChecked(TEXT("MachineIndex"))->DefaultValue значение FString::FromInt(MachinePropertyIndex)
337     Если (GetterHelper == NULL)
339       Вызывает InCompilationContext.GetMessageLog().Error(TEXT("@@ is not associated with a valid state"), Getter)
342     Выходит из ближайшего цикла или switch — break;
344   Ветка ETransitionGetter::CurrentState_GetBlendWeight
346     Вызывает check(TransitionNode)
347     Если (UAnimStateNode* SourceStateNode = InCompilationContext.GetMessageLog().FindSourceObjectTypeChecked<UAnimStateNode>(TransitionNode->GetPreviousState()))
350       Если (FStateMachineDebugData* DebugData = OutCompiledData.GetAnimBlueprintDebugData().StateMachineDebugData.Find(SourceStateNode->GetGraph()))
352         Если (int32* pStateIndex = DebugData->NodeToStateIndex.Find(SourceStateNode))
354           Объявляет — const int32 StateIndex = *pStateIndex;
358           Объявляет — UAnimGraphNode_Base* CompiledMachineInstanceNode = InCompilationContext.GetSourceNodeToProcessedNodeMap().FindChecked(DebugData->MachineInstanceNode.Get());
359           Объявляет — const int32 MachinePropertyIndex = InCompilationContext.GetAllocatedAnimNodeIndices().FindChecked(CompiledMachineInstanceNode);
361           Записывает в GetterHelper значение SpawnCallAnimInstanceFunction(InCompilationContext, Getter, TEXT("GetInstanceStateWeight"))
362           Записывает в GetterHelper->FindPinChecked(TEXT("MachineIndex"))->DefaultValue значение FString::FromInt(MachinePropertyIndex)
363           Записывает в GetterHelper->FindPinChecked(TEXT("StateIndex"))->DefaultValue значение FString::FromInt(StateIndex)
368     Если (GetterHelper == NULL)
370       Вызывает InCompilationContext.GetMessageLog().Error(TEXT("@@ is not associated with a valid state"), Getter)
373     Выходит из ближайшего цикла или switch — break;
375   Ветка default
376     Вызывает InCompilationContext.GetMessageLog().Error(TEXT("Unrecognized getter type on @@"), Getter)
377     Выходит из ближайшего цикла или switch — break;
381 Если (GetterHelper != NULL)
383   Вызывает check(GetterHelper->IsNodePure())
385   Объявляет — UEdGraphPin* NewReturnPin = GetterHelper->FindPinChecked(TEXT("ReturnValue"));
386   Вызывает InCompilationContext.GetMessageLog().NotifyIntermediatePinCreation(NewReturnPin, OutputPin)
388   Вызывает NewReturnPin->CopyPersistentDataFromOldPin(*OutputPin)
392 Вызывает Getter->BreakAllNodeLinks()
```

<a id="sym-997166"></a>

## UAnimBlueprintExtension_StateMachine::AutoWireAnimGetter

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_StateMachine.cpp, строка 395 · function

```
void UAnimBlueprintExtension_StateMachine::AutoWireAnimGetter(class UK2Node_AnimGetter * Getter,UAnimStateTransitionNode * InTransitionNode,IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 395–485

```
397 Объявляет — UEdGraphPin* ReferencedNodeTimePin = nullptr;
398 Объявляет — int32 ReferencedNodeIndex = INDEX_NONE;
399 Объявляет — int32 SubNodeIndex = INDEX_NONE;
401 Объявляет — UAnimGraphNode_Base* ProcessedNodeCheck = NULL;
403 Если (UAnimGraphNode_Base* SourceNode = Getter->SourceNode)
405   Объявляет — UAnimGraphNode_Base* ActualSourceNode = InCompilationContext.GetMessageLog().FindSourceObjectTypeChecked<UAnimGraphNode_Base>(SourceNode);
407   Если (UAnimGraphNode_Base* ProcessedSourceNode = InCompilationContext.GetSourceNodeToProcessedNodeMap().FindRef(ActualSourceNode))
409     Записывает в ProcessedNodeCheck значение ProcessedSourceNode
411     Записывает в ReferencedNodeIndex значение InCompilationContext.GetAllocationIndexOfNode(ProcessedSourceNode)
413     Если (ProcessedSourceNode->DoesSupportTimeForTransitionGetter())
415       Объявляет — UScriptStruct* TimePropertyInStructType = ProcessedSourceNode->GetTimePropertyStruct();
416       Объявляет — const TCHAR* TimePropertyName = ProcessedSourceNode->GetTimePropertyName();
418       Если (ReferencedNodeIndex != INDEX_NONE && TimePropertyName && TimePropertyInStructType)
420         Объявляет — FProperty* NodeProperty = InCompilationContext.GetAllocatedPropertiesByIndex().FindChecked(ReferencedNodeIndex);
422         Объявляет — UK2Node_StructMemberGet* ReaderNode = InCompilationContext.SpawnIntermediateNode<UK2Node_StructMemberGet>(Getter, InCompilationContext.GetConsolidatedEventGraph());
423         Вызывает ReaderNode->VariableReference.SetSelfMember(NodeProperty->GetFName())
424         Записывает в ReaderNode->StructType значение TimePropertyInStructType
425         Вызывает ReaderNode->AllocatePinsForSingleMemberGet(TimePropertyName)
427         Записывает в ReferencedNodeTimePin значение ReaderNode->FindPinChecked(TimePropertyName)
433 Если (Getter->SourceStateNode)
435   Объявляет — UObject* SourceObject = InCompilationContext.GetMessageLog().FindSourceObject(Getter->SourceStateNode);
436   Если (UAnimStateNode* SourceStateNode = Cast<UAnimStateNode>(SourceObject))
438     Если (FStateMachineDebugData* DebugData = OutCompiledData.GetAnimBlueprintDebugData().StateMachineDebugData.Find(SourceStateNode->GetGraph()))
440       Если (int32* StateIndexPtr = DebugData->NodeToStateIndex.Find(SourceStateNode))
442         Записывает в SubNodeIndex значение *StateIndexPtr
446   Иначе
446     Если (UAnimStateTransitionNode* TransitionNode = Cast<UAnimStateTransitionNode>(SourceObject))
448       Если (FStateMachineDebugData* DebugData = OutCompiledData.GetAnimBlueprintDebugData().StateMachineDebugData.Find(TransitionNode->GetGraph()))
450         Объявляет — TArray<int32> TransitionIndices;
451         Вызывает DebugData->NodeToTransitionIndex.MultiFind(TransitionNode, TransitionIndices)
452         Объявляет — const int32 TransNum = TransitionIndices.Num();
454         Если (TransNum > 0)
456           Записывает в SubNodeIndex значение TransitionIndices[0]
462 Вызывает check(Getter->IsNodePure())
464 Перебор — for(UEdGraphPin* Pin : Getter->Pins)
467   Если (Pin->PinName == TEXT("CurrentTime"))
469     Вызывает Pin->MakeLinkTo(ReferencedNodeTimePin)
471   Иначе
471     Если (Pin->PinName == TEXT("AssetPlayerIndex") || Pin->PinName == TEXT("MachineIndex"))
473       Записывает в Pin->DefaultValue значение FString::FromInt(ReferencedNodeIndex)
475     Иначе
475       Если (Pin->PinName == TEXT("StateIndex") || Pin->PinName == TEXT("TransitionIndex"))
479         Если (SubNodeIndex != INDEX_NONE)
481           Записывает в Pin->DefaultValue значение FString::FromInt(SubNodeIndex)
```

<a id="sym-997167"></a>

## UAnimBlueprintExtension_StateMachine::ExpandGraphAndProcessNodes

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_StateMachine.cpp, строка 487 · function

```
int32 UAnimBlueprintExtension_StateMachine::ExpandGraphAndProcessNodes(UEdGraph * SourceGraph,UAnimGraphNode_Base * SourceRootNode,IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData,UAnimStateTransitionNode * TransitionNode,TArray<UEdGraphNode * > * ClonedNodes)
```

AST · строки 487–565

```
492 Объявляет — UEdGraph* ClonedGraph = FEdGraphUtilities::CloneGraph(SourceGraph, InCompilationContext.GetConsolidatedEventGraph(), &InCompilationContext.GetMessageLog(), true);
495 Объявляет — UAnimGraphNode_Base* TargetRootNode = nullptr;
496 Объявляет — TArray<UAnimGraphNode_Base*> AnimNodeList;
497 Объявляет — TArray<UK2Node_TransitionRuleGetter*> Getters;
498 Объявляет — TArray<UK2Node_AnimGetter*> AnimGetterNodes;
500 Цикл — for (auto NodeIt = ClonedGraph->Nodes.CreateIterator(); NodeIt; ++NodeIt)
502   Объявляет — UEdGraphNode* Node = *NodeIt;
504   Если (UK2Node_TransitionRuleGetter* GetterNode = Cast<UK2Node_TransitionRuleGetter>(Node))
506     Вызывает Getters.Add(GetterNode)
508   Иначе
508     Если (UK2Node_AnimGetter* NewGetterNode = Cast<UK2Node_AnimGetter>(Node))
510       Вызывает AnimGetterNodes.Add(NewGetterNode)
512     Иначе
512       Если (UAnimGraphNode_Base* TestNode = Cast<UAnimGraphNode_Base>(Node))
514         Вызывает AnimNodeList.Add(TestNode)
517         Если (InCompilationContext.GetMessageLog().FindSourceObject(TestNode) == InCompilationContext.GetMessageLog().FindSourceObject(SourceRootNode))
519           Записывает в TargetRootNode значение TestNode
523   Если (ClonedNodes != NULL)
525     Вызывает ClonedNodes->Add(Node)
528 Вызывает check(TargetRootNode)
531 Вызывает InCompilationContext.ExpansionStep(ClonedGraph, false)
534 Вызывает InCompilationContext.ValidateGraphIsWellFormed(ClonedGraph)
537 Объявляет — const bool bIsLoading = InCompilationContext.GetBlueprint()->bIsRegeneratingOnLoad || IsAsyncLoading();
538 Объявляет — const bool bIsCompiling = InCompilationContext.GetBlueprint()->bBeingCompiled;
539 Вызывает ClonedGraph->MoveNodesToAnotherGraph(InCompilationContext.GetConsolidatedEventGraph(), bIsLoading, bIsCompiling)
543 Объявляет — TArray<UAnimGraphNode_Base*> RootSet;
544 Вызывает RootSet.Add(TargetRootNode)
546 Вызывает InCompilationContext.PruneIsolatedAnimationNodes(RootSet, AnimNodeList)
548 Вызывает InCompilationContext.ProcessAnimationNodes(AnimNodeList)
552 Цикл — for (auto GetterIt = Getters.CreateIterator(); GetterIt; ++GetterIt)
554   Вызывает ProcessTransitionGetter(*GetterIt, TransitionNode, InCompilationContext, OutCompiledData)
558 Перебор — for(UK2Node_AnimGetter* GetterNode : AnimGetterNodes)
560   Вызывает FoundGetterNodes.Add(GetterNode)
564 Возвращает InCompilationContext.GetAllocationIndexOfNode(TargetRootNode)
```

<a id="sym-997168"></a>

## UAnimBlueprintExtension_StateMachine::ExpandGraphAndProcessNodes

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_StateMachine.h, строка 34 · prototype

```
int32 UAnimBlueprintExtension_StateMachine::ExpandGraphAndProcessNodes(UEdGraph * SourceGraph,UAnimGraphNode_Base * SourceRootNode,IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData,UAnimStateTransitionNode * TransitionNode=nullptr,TArray<UEdGraphNode * > * ClonedNodes=nullptr)
```

[Разбор связанной реализации](symbols-0998.md#sym-997167)

Комментарий исходника

```
This function does the following steps:
Clones the nodes in the specified source graph
Merges them into the ConsolidatedEventGraph
Processes any animation nodes
Returns the index of the processed cloned version of SourceRootNode
If supplied, will also return an array of all cloned nodes
```

<a id="sym-997169"></a>

## UAnimBlueprintExtension_StateMachine::HandleBeginCompilation

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_StateMachine.h, строка 38 · prototype

```
void UAnimBlueprintExtension_StateMachine::HandleBeginCompilation(IAnimBlueprintCompilerCreationContext & InCreationContext)
```

[Разбор связанной реализации](symbols-0998.md#sym-997160)

Комментарий исходника

```
UAnimBlueprintExtension interface
```

<a id="sym-997170"></a>

## UAnimBlueprintExtension_StateMachine::HandleStartCompilingClass

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_StateMachine.h, строка 39 · prototype

```
void UAnimBlueprintExtension_StateMachine::HandleStartCompilingClass(const UClass * InClass,IAnimBlueprintCompilationBracketContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997161)

<a id="sym-997171"></a>

## UAnimBlueprintExtension_StateMachine::HandlePreProcessAnimationNodes

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_StateMachine.h, строка 40 · prototype

```
void UAnimBlueprintExtension_StateMachine::HandlePreProcessAnimationNodes(TArrayView<UAnimGraphNode_Base * > InAnimNodes,IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997162)

<a id="sym-997172"></a>

## UAnimBlueprintExtension_StateMachine::HandlePostProcessAnimationNodes

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_StateMachine.h, строка 41 · prototype

```
void UAnimBlueprintExtension_StateMachine::HandlePostProcessAnimationNodes(TArrayView<UAnimGraphNode_Base * > InAnimNodes,IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997163)

<a id="sym-997173"></a>

## UAnimBlueprintExtension_StateMachine::SpawnCallAnimInstanceFunction

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_StateMachine.h, строка 44 · prototype

```
UK2Node_CallFunction * UAnimBlueprintExtension_StateMachine::SpawnCallAnimInstanceFunction(IAnimBlueprintCompilationContext & InCompilationContext,UEdGraphNode * SourceNode,FName FunctionName)
```

[Разбор связанной реализации](symbols-0998.md#sym-997164)

Комментарий исходника

```
Spawns a function call node, calling a function on the anim instance
```

<a id="sym-997174"></a>

## UAnimBlueprintExtension_StateMachine::ProcessTransitionGetter

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_StateMachine.h, строка 47 · prototype

```
void UAnimBlueprintExtension_StateMachine::ProcessTransitionGetter(UK2Node_TransitionRuleGetter * Getter,UAnimStateTransitionNode * TransitionNode,IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997165)

Комментарий исходника

```
Convert transition getters into a function call/etc...
```

<a id="sym-997175"></a>

## UAnimBlueprintExtension_StateMachine::AutoWireAnimGetter

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_StateMachine.h, строка 50 · prototype

```
void UAnimBlueprintExtension_StateMachine::AutoWireAnimGetter(UK2Node_AnimGetter * Getter,UAnimStateTransitionNode * InTransitionNode,IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997166)

Комментарий исходника

```
Automatically fill in parameters for the specified Getter node
```

<a id="sym-997176"></a>

## UAnimBlueprintExtension_Tag::HandleStartCompilingClass

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Tag.cpp, строка 16 · function

```
void UAnimBlueprintExtension_Tag::HandleStartCompilingClass(const UClass * InClass,IAnimBlueprintCompilationBracketContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 16–21

```
18 Вызывает TaggedNodes.Empty()
19 Вызывает Subsystem.NodeIndices.Empty()
20 Вызывает RequestedNodes.Empty()
```

<a id="sym-997177"></a>

## UAnimBlueprintExtension_Tag::HandlePostExpansionStep

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Tag.cpp, строка 23 · function

```
void UAnimBlueprintExtension_Tag::HandlePostExpansionStep(const UEdGraph * InGraph,IAnimBlueprintPostExpansionStepContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 23–41

```
25 Цикл — for (int32 Index = RequestedNodes.Num() - 1; Index >= 0; --Index)
27   Объявляет — const FNodeReferenceTag& RefTag = RequestedNodes[Index];
29   Если (UAnimGraphNode_Base* const* TaggedNode = TaggedNodes.Find(RefTag.Tag))
31     Если (UEdGraphPin* IndexPin = RefTag.CallFunction->FindPin(TEXT("Index"), EGPD_Input))
33       Если (const int32* NodeIndex = InCompilationContext.GetAllocatedAnimNodeIndices().Find(*TaggedNode))
35         Записывает в IndexPin->DefaultValue значение FString::FromInt(*NodeIndex)
36         Вызывает RequestedNodes.RemoveAt(Index, EAllowShrinking::No)
```

<a id="sym-997178"></a>

## UAnimBlueprintExtension_Tag::HandleFinishCompilingClass

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Tag.cpp, строка 43 · function

```
void UAnimBlueprintExtension_Tag::HandleFinishCompilingClass(const UClass * InClass,IAnimBlueprintCompilationBracketContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 43–57

```
45 Перебор — for (const FNodeReferenceTag& RefTag : RequestedNodes)
47   Вызывает InCompilationContext.GetMessageLog().Error(*FText::Format(LOCTEXT("MissingTaggedNodeError", "@@ cannot find referenced node with tag '{0}', ensure it is present and connected to the graph"), FText::FromName(RefTag.Tag)).ToString(), this)
50 Перебор — for (const TPair<FName, UAnimGraphNode_Base*>& TaggedNodePair : TaggedNodes)
52   Если (const int32* IndexPtr = InCompilationContext.GetAllocatedAnimNodeIndices().Find(TaggedNodePair.Value))
54     Вызывает Subsystem.NodeIndices.Add(TaggedNodePair.Value->GetTag(), *IndexPtr)
```

<a id="sym-997179"></a>

## UAnimBlueprintExtension_Tag::AddTaggedNode

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Tag.cpp, строка 59 · function

```
void UAnimBlueprintExtension_Tag::AddTaggedNode(UAnimGraphNode_Base * InNode,IAnimBlueprintCompilationContext & InCompilationContext)
```

AST · строки 59–72

```
61 Если (InNode->GetTag() != NAME_None)
63   Если (UAnimGraphNode_Base** ExistingNode = TaggedNodes.Find(InNode->GetTag()))
65     Вызывает InCompilationContext.GetMessageLog().Error(*FText::Format(LOCTEXT("DuplicateLabelError", "Nodes @@ and @@ have the same reference tag '{0}'"), FText::FromName(InNode->GetTag())).ToString(), InNode, *ExistingNode)
67   Иначе
69     Вызывает TaggedNodes.Add(InNode->GetTag(), InNode)
```

<a id="sym-997180"></a>

## UAnimBlueprintExtension_Tag::RequestTaggedNode

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Tag.cpp, строка 74 · function

```
void UAnimBlueprintExtension_Tag::RequestTaggedNode(UK2Node_AnimNodeReference * InNode,const FName InTag,UK2Node_CallFunction * InCallFunction)
```

AST · строки 74–78

```
76 Вызывает check(InNode && InTag != NAME_None && InCallFunction)
77 Вызывает RequestedNodes.Add({ InNode, InCallFunction, InTag })
```

<a id="sym-997181"></a>

## UAnimBlueprintExtension_Tag::AddTaggedNode

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Tag.h, строка 22 · prototype

```
void UAnimBlueprintExtension_Tag::AddTaggedNode(UAnimGraphNode_Base * InNode,IAnimBlueprintCompilationContext & InCompilationContext)
```

[Разбор связанной реализации](symbols-0998.md#sym-997179)

Комментарий исходника

```
Add a tagged node
```

<a id="sym-997182"></a>

## UAnimBlueprintExtension_Tag::RequestTaggedNode

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Tag.h, строка 25 · prototype

```
void UAnimBlueprintExtension_Tag::RequestTaggedNode(UK2Node_AnimNodeReference * InNode,const FName InTag,UK2Node_CallFunction * InCallFunction)
```

[Разбор связанной реализации](symbols-0998.md#sym-997180)

Комментарий исходника

```
Register the provided node to be hooked-up to the given tag during HandlePostProcessAnimationNodes, if the tag exists, error otherwise
```

<a id="sym-997183"></a>

## UAnimBlueprintExtension_Tag::HandleStartCompilingClass

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Tag.h, строка 29 · prototype

```
void UAnimBlueprintExtension_Tag::HandleStartCompilingClass(const UClass * InClass,IAnimBlueprintCompilationBracketContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997176)

Комментарий исходника

```
UAnimBlueprintExtension interface
```

<a id="sym-997184"></a>

## UAnimBlueprintExtension_Tag::HandlePostExpansionStep

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Tag.h, строка 30 · prototype

```
void UAnimBlueprintExtension_Tag::HandlePostExpansionStep(const UEdGraph * InGraph,IAnimBlueprintPostExpansionStepContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997177)

<a id="sym-997185"></a>

## UAnimBlueprintExtension_Tag::HandleFinishCompilingClass

Source/Editor/AnimGraph/Private/AnimBlueprintExtension_Tag.h, строка 31 · prototype

```
void UAnimBlueprintExtension_Tag::HandleFinishCompilingClass(const UClass * InClass,IAnimBlueprintCompilationBracketContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997178)

<a id="sym-997186"></a>

## FAnimBlueprintGeneratedClassCompiledData::GetBakedStateMachines

Source/Editor/AnimGraph/Private/AnimBlueprintGeneratedClassCompiledData.cpp, строка 6 · function

```
TArray<FBakedAnimationStateMachine> & FAnimBlueprintGeneratedClassCompiledData::GetBakedStateMachines() const
```

Границы Ctags · строки 6–9

```
8 Возвращает Class->BakedStateMachines
```

<a id="sym-997187"></a>

## FAnimBlueprintGeneratedClassCompiledData::GetOrderedSavedPoseIndicesMap

Source/Editor/AnimGraph/Private/AnimBlueprintGeneratedClassCompiledData.cpp, строка 11 · function

```
TMap<FName,FCachedPoseIndices> & FAnimBlueprintGeneratedClassCompiledData::GetOrderedSavedPoseIndicesMap() const
```

Границы Ctags · строки 11–14

```
13 Возвращает Class->OrderedSavedPoseIndicesMap
```

<a id="sym-997188"></a>

## FAnimBlueprintGeneratedClassCompiledData::GetBlueprintDebugData

Source/Editor/AnimGraph/Private/AnimBlueprintGeneratedClassCompiledData.cpp, строка 16 · function

```
FBlueprintDebugData & FAnimBlueprintGeneratedClassCompiledData::GetBlueprintDebugData() const
```

Границы Ctags · строки 16–19

```
18 Возвращает Class->DebugData
```

<a id="sym-997189"></a>

## FAnimBlueprintGeneratedClassCompiledData::FindOrAddNotify

Source/Editor/AnimGraph/Private/AnimBlueprintGeneratedClassCompiledData.cpp, строка 21 · function

```
int32 FAnimBlueprintGeneratedClassCompiledData::FindOrAddNotify(FAnimNotifyEvent & Notify) const
```

AST · строки 21–47

```
23 Если ((Notify.NotifyName == NAME_None) && (Notify.Notify == nullptr) && (Notify.NotifyStateClass == nullptr))
26   Возвращает INDEX_NONE
29 Объявляет — int32 NewIndex = INDEX_NONE;
30 Цикл — for (int32 NotifyIdx = 0; NotifyIdx < Class->AnimNotifies.Num(); NotifyIdx++)
32   Если ( (Class->AnimNotifies[NotifyIdx].NotifyName == Notify.NotifyName) && (Class->AnimNotifies[NotifyIdx].Notify == Notify.Notify) && (Class->AnimNotifies[NotifyIdx].NotifyStateClass == Notify.NotifyStateClass) )
37     Записывает в NewIndex значение NotifyIdx
38     Выходит из ближайшего цикла или switch — break;
42 Если (NewIndex == INDEX_NONE)
44   Записывает в NewIndex значение Class->AnimNotifies.Add(Notify)
46 Возвращает NewIndex
```

<a id="sym-997190"></a>

## FAnimBlueprintGeneratedClassCompiledData::GetAnimNotifies

Source/Editor/AnimGraph/Private/AnimBlueprintGeneratedClassCompiledData.cpp, строка 49 · function

```
TArray<FAnimNotifyEvent> & FAnimBlueprintGeneratedClassCompiledData::GetAnimNotifies() const
```

Границы Ctags · строки 49–52

```
51 Возвращает Class->AnimNotifies
```

<a id="sym-997191"></a>

## FAnimBlueprintGeneratedClassCompiledData::GetAnimBlueprintDebugData

Source/Editor/AnimGraph/Private/AnimBlueprintGeneratedClassCompiledData.cpp, строка 54 · function

```
FAnimBlueprintDebugData & FAnimBlueprintGeneratedClassCompiledData::GetAnimBlueprintDebugData() const
```

Границы Ctags · строки 54–57

```
56 Возвращает Class->AnimBlueprintDebugData
```

<a id="sym-997192"></a>

## FAnimBlueprintGeneratedClassCompiledData::GetGraphAssetPlayerInformation

Source/Editor/AnimGraph/Private/AnimBlueprintGeneratedClassCompiledData.cpp, строка 59 · function

```
TMap<FName,FGraphAssetPlayerInformation> & FAnimBlueprintGeneratedClassCompiledData::GetGraphAssetPlayerInformation() const
```

Границы Ctags · строки 59–62

```
61 Возвращает Class->GraphAssetPlayerInformation
```

<a id="sym-997193"></a>

## FAnimBlueprintGeneratedClassCompiledData::AddBlendSpace

Source/Editor/AnimGraph/Private/AnimBlueprintGeneratedClassCompiledData.cpp, строка 64 · function

```
UBlendSpace * FAnimBlueprintGeneratedClassCompiledData::AddBlendSpace(UBlendSpace * InSourceBlendSpace)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 64–67

```
66 Возвращает nullptr
```

<a id="sym-997194"></a>

## FAnimBlueprintGeneratedClassCompiledData::FAnimBlueprintGeneratedClassCompiledData

Source/Editor/AnimGraph/Private/AnimBlueprintGeneratedClassCompiledData.h, строка 12 · function

```
FAnimBlueprintGeneratedClassCompiledData::FAnimBlueprintGeneratedClassCompiledData(UAnimBlueprintGeneratedClass * InClass)
```

AST · строки 12–14

```
13 Инициализирует — : Class(InClass)
14 Пустое тело функции.
```

<a id="sym-997195"></a>

## FAnimBlueprintGeneratedClassCompiledData::GetBakedStateMachines

Source/Editor/AnimGraph/Private/AnimBlueprintGeneratedClassCompiledData.h, строка 18 · prototype

```
TArray<FBakedAnimationStateMachine> & FAnimBlueprintGeneratedClassCompiledData::GetBakedStateMachines() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997186)

Комментарий исходника

```
IAnimBlueprintGeneratedClassCompiledData interface
```

<a id="sym-997196"></a>

## FAnimBlueprintGeneratedClassCompiledData::GetOrderedSavedPoseIndicesMap

Source/Editor/AnimGraph/Private/AnimBlueprintGeneratedClassCompiledData.h, строка 19 · prototype

```
TMap<FName,FCachedPoseIndices> & FAnimBlueprintGeneratedClassCompiledData::GetOrderedSavedPoseIndicesMap() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997187)

<a id="sym-997197"></a>

## FAnimBlueprintGeneratedClassCompiledData::GetBlueprintDebugData

Source/Editor/AnimGraph/Private/AnimBlueprintGeneratedClassCompiledData.h, строка 20 · prototype

```
FBlueprintDebugData & FAnimBlueprintGeneratedClassCompiledData::GetBlueprintDebugData() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997188)

<a id="sym-997198"></a>

## FAnimBlueprintGeneratedClassCompiledData::GetAnimNotifies

Source/Editor/AnimGraph/Private/AnimBlueprintGeneratedClassCompiledData.h, строка 21 · prototype

```
TArray<FAnimNotifyEvent> & FAnimBlueprintGeneratedClassCompiledData::GetAnimNotifies() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997190)

<a id="sym-997199"></a>

## FAnimBlueprintGeneratedClassCompiledData::FindOrAddNotify

Source/Editor/AnimGraph/Private/AnimBlueprintGeneratedClassCompiledData.h, строка 22 · prototype

```
int32 FAnimBlueprintGeneratedClassCompiledData::FindOrAddNotify(FAnimNotifyEvent & Notify) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997189)

<a id="sym-997200"></a>

## FAnimBlueprintGeneratedClassCompiledData::GetAnimBlueprintDebugData

Source/Editor/AnimGraph/Private/AnimBlueprintGeneratedClassCompiledData.h, строка 23 · prototype

```
FAnimBlueprintDebugData & FAnimBlueprintGeneratedClassCompiledData::GetAnimBlueprintDebugData() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997191)

<a id="sym-997201"></a>

## FAnimBlueprintGeneratedClassCompiledData::GetGraphAssetPlayerInformation

Source/Editor/AnimGraph/Private/AnimBlueprintGeneratedClassCompiledData.h, строка 24 · prototype

```
TMap<FName,FGraphAssetPlayerInformation> & FAnimBlueprintGeneratedClassCompiledData::GetGraphAssetPlayerInformation() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997192)

<a id="sym-997202"></a>

## FAnimBlueprintGeneratedClassCompiledData::AddBlendSpace

Source/Editor/AnimGraph/Private/AnimBlueprintGeneratedClassCompiledData.h, строка 25 · prototype

```
UBlendSpace * FAnimBlueprintGeneratedClassCompiledData::AddBlendSpace(UBlendSpace * InSourceBlendSpace)
```

[Разбор связанной реализации](symbols-0998.md#sym-997193)

<a id="sym-997203"></a>

## FAnimBlueprintNodeOptionalPinManager::FAnimBlueprintNodeOptionalPinManager

Source/Editor/AnimGraph/Private/AnimBlueprintNodeOptionalPinManager.cpp, строка 12 · function

```
FAnimBlueprintNodeOptionalPinManager::FAnimBlueprintNodeOptionalPinManager(class UAnimGraphNode_Base * Node,TArray<UEdGraphPin * > * InOldPins)
```

AST · строки 12–23

```
13 Инициализирует — : BaseNode(Node) , OldPins(InOldPins)
16 Если (OldPins)
18   Перебор — for (UEdGraphPin* Pin : *OldPins)
20     Вызывает OldPinMap.Add(Pin->PinName, Pin)
```

<a id="sym-997204"></a>

## FAnimBlueprintNodeOptionalPinManager::GetRecordDefaults

Source/Editor/AnimGraph/Private/AnimBlueprintNodeOptionalPinManager.cpp, строка 25 · function

```
void FAnimBlueprintNodeOptionalPinManager::GetRecordDefaults(FProperty * TestProperty,FOptionalPinFromProperty & Record) const
```

AST · строки 25–45

```
27 Объявляет — const UAnimationGraphSchema* Schema = GetDefault<UAnimationGraphSchema>();
30 Объявляет — FArrayProperty* ArrayProp = CastField<FArrayProperty>(TestProperty);
31 Объявляет — FStructProperty* StructProp = CastField<FStructProperty>(ArrayProp ? ArrayProp->Inner : TestProperty);
32 Объявляет — const bool bIsPoseInput = (StructProp && StructProp->Struct->IsChildOf(FPoseLinkBase::StaticStruct()));
35 Объявляет — const bool bAlwaysShow = TestProperty->HasMetaData(Schema->NAME_AlwaysAsPin) || bIsPoseInput;
36 Объявляет — const bool bOptional_ShowByDefault = TestProperty->HasMetaData(Schema->NAME_PinShownByDefault);
37 Объявляет — const bool bOptional_HideByDefault = TestProperty->HasMetaData(Schema->NAME_PinHiddenByDefault);
38 Объявляет — const bool bNeverShow = TestProperty->HasMetaData(Schema->NAME_NeverAsPin);
39 Объявляет — const bool bPropertyIsCustomized = TestProperty->HasMetaData(Schema->NAME_CustomizeProperty);
40 Объявляет — const bool bCanTreatPropertyAsOptional = CanTreatPropertyAsOptional(TestProperty);
42 Записывает в Record.bCanToggleVisibility значение bCanTreatPropertyAsOptional && (bOptional_ShowByDefault || bOptional_HideByDefault)
43 Записывает в Record.bShowPin значение bAlwaysShow || bOptional_ShowByDefault
44 Записывает в Record.bPropertyIsCustomized значение bPropertyIsCustomized
```

<a id="sym-997205"></a>

## FAnimBlueprintNodeOptionalPinManager::CustomizePinData

Source/Editor/AnimGraph/Private/AnimBlueprintNodeOptionalPinManager.cpp, строка 47 · function

```
void FAnimBlueprintNodeOptionalPinManager::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex,FProperty * Property) const
```

AST · строки 47–53

```
49 Если (BaseNode != nullptr)
51   Вызывает BaseNode->CustomizePinData(Pin, SourcePropertyName, ArrayIndex)
```

<a id="sym-997206"></a>

## FAnimBlueprintNodeOptionalPinManager::PostInitNewPin

Source/Editor/AnimGraph/Private/AnimBlueprintNodeOptionalPinManager.cpp, строка 55 · function

```
void FAnimBlueprintNodeOptionalPinManager::PostInitNewPin(UEdGraphPin * Pin,FOptionalPinFromProperty & Record,int32 ArrayIndex,FProperty * Property,uint8 * PropertyAddress,uint8 * DefaultPropertyAddress) const
```

AST · строки 55–106

```
57 Вызывает check(PropertyAddress != nullptr)
58 Вызывает check(Record.bShowPin)
60 Объявляет — const UAnimationGraphSchema* Schema = GetDefault<UAnimationGraphSchema>();
63 Если (DefaultPropertyAddress)
65   Объявляет — FString LiteralValue;
66   Вызывает FBlueprintEditorUtils::PropertyValueToString_Direct(Property, DefaultPropertyAddress, LiteralValue)
68   Вызывает Schema->SetPinAutogeneratedDefaultValue(Pin, LiteralValue)
70 Иначе
72   Вызывает Schema->SetPinAutogeneratedDefaultValueBasedOnType(Pin)
75 Если (OldPins == nullptr)
78   Объявляет — FString LiteralValue;
79   Вызывает FBlueprintEditorUtils::PropertyValueToString_Direct(Property, PropertyAddress, LiteralValue)
81   Вызывает Schema->SetPinDefaultValueAtConstruction(Pin, LiteralValue)
83 Иначе
83   Если (Record.bCanToggleVisibility)
85     Если (UEdGraphPin* OldPin = OldPinMap.FindRef(Pin->PinName))
89     Иначе
92       Объявляет — FString LiteralValue;
93       Вызывает FBlueprintEditorUtils::PropertyValueToString_Direct(Property, PropertyAddress, LiteralValue)
95       Вызывает Schema->SetPinDefaultValueAtConstruction(Pin, LiteralValue)
100     Объявляет — FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property);
101     Если (ObjectProperty)
103       Вызывает ObjectProperty->SetObjectPropertyValue(PropertyAddress, nullptr)
```

<a id="sym-997207"></a>

## FAnimBlueprintNodeOptionalPinManager::PostRemovedOldPin

Source/Editor/AnimGraph/Private/AnimBlueprintNodeOptionalPinManager.cpp, строка 108 · function

```
void FAnimBlueprintNodeOptionalPinManager::PostRemovedOldPin(FOptionalPinFromProperty & Record,int32 ArrayIndex,FProperty * Property,uint8 * PropertyAddress,uint8 * DefaultPropertyAddress) const
```

AST · строки 108–123

```
110 Вызывает check(PropertyAddress != nullptr)
111 Вызывает check(!Record.bShowPin)
113 Если (Record.bCanToggleVisibility && (OldPins != nullptr))
115   Объявляет — const FName OldPinName = (ArrayIndex != INDEX_NONE) ? *FString::Printf(TEXT("%s_%d"), *(Record.PropertyName.ToString()), ArrayIndex) : Record.PropertyName;
117   Если (UEdGraphPin* OldPin = OldPinMap.FindRef(OldPinName))
120     Вызывает FBlueprintEditorUtils::PropertyValueFromString_Direct(Property, OldPin->GetDefaultAsString(), PropertyAddress, OldPin->GetOwningNodeUnchecked())
```

<a id="sym-997208"></a>

## FAnimBlueprintNodeOptionalPinManager::AllocateDefaultPins

Source/Editor/AnimGraph/Private/AnimBlueprintNodeOptionalPinManager.cpp, строка 125 · function

```
void FAnimBlueprintNodeOptionalPinManager::AllocateDefaultPins(UStruct * SourceStruct,uint8 * StructBasePtr,uint8 * DefaultsPtr)
```

AST · строки 125–162

```
127 Вызывает RebuildPropertyList(BaseNode->ShowPinForProperties, SourceStruct)
129 Объявляет — const UAnimationGraphSchema* Schema = GetDefault<UAnimationGraphSchema>();
130 Объявляет — static const FName NAME_DisplayPriority("DisplayPriority");
132 Объявляет — constexpr auto GetDisplayPriority = [](const FProperty* Prop) { const FString& DisplayPriorityStr = Prop->GetMetaData(NAME_DisplayPriority); int32 DisplayPriority = (DisplayPriorityStr.IsEmpty() ? MAX_int32 : FCString::Atoi(*DisplayPriorityStr)); if (DisplayPriority == 0 && !FCString::IsNumeric(*DisplayPriorityStr)) { // If there was a malformed display priority str Atoi will say it is 0, but we want to treat it as unset DisplayPriority = MAX_int32; } return DisplayPriority; };
146 Вызывает Algo::StableSort(BaseNode->ShowPinForProperties, [SourceStruct, Schema, GetDisplayPriority](const FOptionalPinFromProperty& InPin0, const FOptionalPinFromProperty& InPin1) { FProperty* Property0 = FindFieldChecked<FProperty>(SourceStruct, InPin0.PropertyName); FProperty* Property1 = FindFieldChecked<FProperty>(SourceStruct, InPin1.PropertyName); const int32 Priority0 = GetDisplayPriority(Property0); const int32 Priority1 = GetDisplayPriority(Property1); if (Priority0 != Priority1) { return Priority0 < Priority1; } return Property0->GetOffset_ForInternal() < Property1->GetOffset_ForInternal(); })
161 Вызывает CreateVisiblePins(BaseNode->ShowPinForProperties, SourceStruct, EGPD_Input, BaseNode, StructBasePtr, DefaultsPtr)
```

<a id="sym-997209"></a>

## FAnimBlueprintNodeOptionalPinManager::AllocateDefaultPins::__anonc5d543040102

Source/Editor/AnimGraph/Private/AnimBlueprintNodeOptionalPinManager.cpp, строка 133 · function

```
FAnimBlueprintNodeOptionalPinManager::AllocateDefaultPins::__anonc5d543040102(const FProperty* Prop)
```

Лямбда AST · строки 133–143

```
132 Захват лямбды — []
134 Объявляет — const FString& DisplayPriorityStr = Prop->GetMetaData(NAME_DisplayPriority);
135 Объявляет — int32 DisplayPriority = (DisplayPriorityStr.IsEmpty() ? MAX_int32 : FCString::Atoi(*DisplayPriorityStr));
136 Если (DisplayPriority == 0 && !FCString::IsNumeric(*DisplayPriorityStr))
139   Записывает в DisplayPriority значение MAX_int32
142 Возвращает DisplayPriority
```

<a id="sym-997210"></a>

## FAnimBlueprintNodeOptionalPinManager::AllocateDefaultPins::__anonc5d543040202

Source/Editor/AnimGraph/Private/AnimBlueprintNodeOptionalPinManager.cpp, строка 147 · function

```
FAnimBlueprintNodeOptionalPinManager::AllocateDefaultPins::__anonc5d543040202(const FOptionalPinFromProperty& InPin0, const FOptionalPinFromProperty& InPin1)
```

Лямбда AST · строки 147–159

```
146 Захват лямбды — [SourceStruct, Schema, GetDisplayPriority]
148 Объявляет — FProperty* Property0 = FindFieldChecked<FProperty>(SourceStruct, InPin0.PropertyName);
149 Объявляет — FProperty* Property1 = FindFieldChecked<FProperty>(SourceStruct, InPin1.PropertyName);
151 Объявляет — const int32 Priority0 = GetDisplayPriority(Property0);
152 Объявляет — const int32 Priority1 = GetDisplayPriority(Property1);
153 Если (Priority0 != Priority1)
155   Возвращает Priority0 < Priority1
158 Возвращает Property0->GetOffset_ForInternal() < Property1->GetOffset_ForInternal()
```

<a id="sym-997211"></a>

## FAnimBlueprintNodeOptionalPinManager::FAnimBlueprintNodeOptionalPinManager

Source/Editor/AnimGraph/Private/AnimBlueprintNodeOptionalPinManager.h, строка 19 · prototype

```
FAnimBlueprintNodeOptionalPinManager::FAnimBlueprintNodeOptionalPinManager(class UAnimGraphNode_Base * Node,TArray<UEdGraphPin * > * InOldPins)
```

[Разбор связанной реализации](symbols-0998.md#sym-997203)

<a id="sym-997212"></a>

## FAnimBlueprintNodeOptionalPinManager::GetRecordDefaults

Source/Editor/AnimGraph/Private/AnimBlueprintNodeOptionalPinManager.h, строка 22 · prototype

```
void FAnimBlueprintNodeOptionalPinManager::GetRecordDefaults(FProperty * TestProperty,FOptionalPinFromProperty & Record) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997204)

Комментарий исходника

```
FOptionalPinManager interface
```

<a id="sym-997213"></a>

## FAnimBlueprintNodeOptionalPinManager::CustomizePinData

Source/Editor/AnimGraph/Private/AnimBlueprintNodeOptionalPinManager.h, строка 23 · prototype

```
void FAnimBlueprintNodeOptionalPinManager::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex,FProperty * Property) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997205)

<a id="sym-997214"></a>

## FAnimBlueprintNodeOptionalPinManager::PostInitNewPin

Source/Editor/AnimGraph/Private/AnimBlueprintNodeOptionalPinManager.h, строка 24 · prototype

```
void FAnimBlueprintNodeOptionalPinManager::PostInitNewPin(UEdGraphPin * Pin,FOptionalPinFromProperty & Record,int32 ArrayIndex,FProperty * Property,uint8 * PropertyAddress,uint8 * DefaultPropertyAddress) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997206)

<a id="sym-997215"></a>

## FAnimBlueprintNodeOptionalPinManager::PostRemovedOldPin

Source/Editor/AnimGraph/Private/AnimBlueprintNodeOptionalPinManager.h, строка 25 · prototype

```
void FAnimBlueprintNodeOptionalPinManager::PostRemovedOldPin(FOptionalPinFromProperty & Record,int32 ArrayIndex,FProperty * Property,uint8 * PropertyAddress,uint8 * DefaultPropertyAddress) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997207)

<a id="sym-997216"></a>

## FAnimBlueprintNodeOptionalPinManager::AllocateDefaultPins

Source/Editor/AnimGraph/Private/AnimBlueprintNodeOptionalPinManager.h, строка 27 · prototype

```
void FAnimBlueprintNodeOptionalPinManager::AllocateDefaultPins(UStruct * SourceStruct,uint8 * StructBasePtr,uint8 * DefaultsPtr)
```

[Разбор связанной реализации](symbols-0998.md#sym-997208)

<a id="sym-997217"></a>

## FAnimBlueprintFunctionPinInfoDetails::CustomizeHeader

Source/Editor/AnimGraph/Private/AnimBlueprintPinInfoDetails.cpp, строка 21 · function

```
void FAnimBlueprintFunctionPinInfoDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

AST · строки 21–90

```
23 Объявляет — TArray<UObject*> OuterObjects;
24 Вызывает InStructPropertyHandle->GetOuterObjects(OuterObjects)
25 Если (OuterObjects.Num() != 1)
27   Завершает вызов без значения
31 Объявляет — UAnimGraphNode_LinkedInputPose* Node = CastChecked<UAnimGraphNode_LinkedInputPose>(OuterObjects[0]);
32 Если (!Node->CanUserDeleteNode())
34   Завершает вызов без значения
37 Записывает в WeakOuterNode значение Node
39 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
41 Записывает в StructPropertyHandle значение InStructPropertyHandle
42 Записывает в NamePropertyHandle значение InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimBlueprintFunctionPinInfo, Name))
43 Записывает в TypePropertyHandle значение InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimBlueprintFunctionPinInfo, Type))
45 Вызывает StructPropertyHandle->MarkResetToDefaultCustomized(true)
47 Операция — InHeaderRow .OverrideResetToDefault(FResetToDefaultOverride::Hide()) .NameContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .MinDesiredWidth(125.0f) .MaxDesiredWidth(250.0f) [ SAssignNew(NameTextBox, SEditableTextBox) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([this]() { FName Value; NamePropertyHandle->GetValue(Value); return FText::FromName(Value); }) .OnTextChanged(this, &FAnimBlueprintFunctionPinInfoDetails::HandleTextChanged) .OnTextCommitted(this, &FAnimBlueprintFunctionPinInfoDetails::HandleTextCommitted) ] ] ] .ValueContent() .MaxDesiredWidth(980.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) .AutoWidth() [ SNew(SPinTypeSelector, FGetPinTypeTree::CreateUObject(K2Schema, &UEdGraphSchema_K2::GetVariableTypeTree)) .TargetPinType(this, &FAnimBlueprintFunctionPinInfoDetails::GetTargetPinType) .OnPinTypeChanged(this, &FAnimBlueprintFunctionPinInfoDetails::HandlePinTypeChanged) .Schema(K2Schema) .TypeTreeFilter(ETypeTreeFilter::None) .bAllowArrays(true) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-997218"></a>

## FAnimBlueprintFunctionPinInfoDetails::CustomizeHeader::__anon14a0d02f0102

Source/Editor/AnimGraph/Private/AnimBlueprintPinInfoDetails.cpp, строка 62 · function

```
FAnimBlueprintFunctionPinInfoDetails::CustomizeHeader::__anon14a0d02f0102()
```

Лямбда AST · строки 62–66

```
61 Захват лямбды — [this]
63 Объявляет — FName Value;
64 Вызывает NamePropertyHandle->GetValue(Value)
65 Возвращает FText::FromName(Value)
```

<a id="sym-997219"></a>

## FAnimBlueprintFunctionPinInfoDetails::GetTargetPinType

Source/Editor/AnimGraph/Private/AnimBlueprintPinInfoDetails.cpp, строка 92 · function

```
FEdGraphPinType FAnimBlueprintFunctionPinInfoDetails::GetTargetPinType() const
```

AST · строки 92–101

```
94 Объявляет — void* ValuePtr = nullptr;
95 Если (TypePropertyHandle->GetValueData(ValuePtr) != FPropertyAccess::Fail)
97   Возвращает *((FEdGraphPinType*)ValuePtr)
100 Возвращает FEdGraphPinType()
```

<a id="sym-997220"></a>

## FAnimBlueprintFunctionPinInfoDetails::HandlePinTypeChanged

Source/Editor/AnimGraph/Private/AnimBlueprintPinInfoDetails.cpp, строка 103 · function

```
void FAnimBlueprintFunctionPinInfoDetails::HandlePinTypeChanged(const FEdGraphPinType & InPinType)
```

AST · строки 103–120

```
105 Объявляет — void* ValuePtr = nullptr;
106 Если (TypePropertyHandle->GetValueData(ValuePtr) != FPropertyAccess::Fail)
108   Вызывает TypePropertyHandle->NotifyPreChange()
110   Записывает в *((FEdGraphPinType*)ValuePtr) значение InPinType
112   Вызывает TypePropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
114   Объявляет — UAnimBlueprint* AnimBlueprint = WeakOuterNode->GetAnimBlueprint();
115   Объявляет — IAssetEditorInstance* AssetEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(AnimBlueprint, false);
116   Вызывает check(AssetEditor->GetEditorName() == "AnimationBlueprintEditor")
118   Вызывает static_cast<IAnimationBlueprintEditor*>(AssetEditor)->SetLastGraphPinTypeUsed(InPinType)
```

<a id="sym-997221"></a>

## FAnimBlueprintFunctionPinInfoDetails::IsNameValid

Source/Editor/AnimGraph/Private/AnimBlueprintPinInfoDetails.cpp, строка 122 · function

```
bool FAnimBlueprintFunctionPinInfoDetails::IsNameValid(const FString & InNewName)
```

AST · строки 122–167

```
124 Если (WeakOuterNode.IsValid())
126   Объявляет — UAnimBlueprint* AnimBlueprint = CastChecked<UAnimBlueprint>(WeakOuterNode->GetGraph()->GetOuter());
127   Перебор — for(UEdGraph* Graph : AnimBlueprint->FunctionGraphs)
129     Если (Graph->Schema->IsChildOf(UAnimationGraphSchema::StaticClass()))
131       Объявляет — TArray<UAnimGraphNode_LinkedInputPose*> LinkedInputPoseNodes;
132       Вызывает Graph->GetNodesOfClass(LinkedInputPoseNodes)
134       Перебор — for(UAnimGraphNode_LinkedInputPose* LinkedInputPose : LinkedInputPoseNodes)
136         Объявляет — const TArray<FAnimBlueprintFunctionPinInfo>& Inputs = LinkedInputPose->Inputs;
137         Если (LinkedInputPose == WeakOuterNode.Get())
139           Объявляет — const int32 CurrentIndex = StructPropertyHandle->GetIndexInArray();
140           Цикл — for(int32 InputIndex = 0; InputIndex < Inputs.Num(); ++InputIndex)
142             Если (InputIndex != CurrentIndex)
144               Если (Inputs[InputIndex].Name.ToString().Equals(InNewName, ESearchCase::IgnoreCase))
146                 Возвращает false
151         Иначе
153           Цикл — for(int32 InputIndex = 0; InputIndex < Inputs.Num(); ++InputIndex)
155             Если (Inputs[InputIndex].Name.ToString().Equals(InNewName, ESearchCase::IgnoreCase))
157               Возвращает false
166 Возвращает true
```

<a id="sym-997222"></a>

## FAnimBlueprintFunctionPinInfoDetails::HandleTextChanged

Source/Editor/AnimGraph/Private/AnimBlueprintPinInfoDetails.cpp, строка 169 · function

```
void FAnimBlueprintFunctionPinInfoDetails::HandleTextChanged(const FText & InNewText)
```

AST · строки 169–181

```
171 Объявляет — const FString NewTextAsString = InNewText.ToString();
173 Если (!IsNameValid(NewTextAsString))
175   Вызывает NameTextBox->SetError(LOCTEXT("DuplicateInputError", "This input name already exists in this blueprint."))
177 Иначе
179   Вызывает NameTextBox->SetError(FText::GetEmpty())
```

<a id="sym-997223"></a>

## FAnimBlueprintFunctionPinInfoDetails::HandleTextCommitted

Source/Editor/AnimGraph/Private/AnimBlueprintPinInfoDetails.cpp, строка 183 · function

```
void FAnimBlueprintFunctionPinInfoDetails::HandleTextCommitted(const FText & InNewText,ETextCommit::Type InCommitType)
```

AST · строки 183–193

```
185 Объявляет — const FString NewTextAsString = InNewText.ToString();
186 Если (IsNameValid(NewTextAsString))
188   Объявляет — FName NewName = *InNewText.ToString();
189   Вызывает NamePropertyHandle->SetValue(NewName)
192 Вызывает NameTextBox->SetError(FText::GetEmpty())
```

<a id="sym-997224"></a>

## FAnimBlueprintFunctionPinInfoDetails::MakeInstance

Source/Editor/AnimGraph/Private/AnimBlueprintPinInfoDetails.h, строка 15 · function

```
TSharedRef<IPropertyTypeCustomization> FAnimBlueprintFunctionPinInfoDetails::MakeInstance()
```

AST · строки 15–18

```
17 Возвращает MakeShareable(new FAnimBlueprintFunctionPinInfoDetails())
```

<a id="sym-997225"></a>

## FAnimBlueprintFunctionPinInfoDetails::CustomizeHeader

Source/Editor/AnimGraph/Private/AnimBlueprintPinInfoDetails.h, строка 21 · prototype

```
void FAnimBlueprintFunctionPinInfoDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0998.md#sym-997217)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-997226"></a>

## FAnimBlueprintFunctionPinInfoDetails::CustomizeChildren

Source/Editor/AnimGraph/Private/AnimBlueprintPinInfoDetails.h, строка 22 · function

```
void FAnimBlueprintFunctionPinInfoDetails::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

Границы Ctags · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-997227"></a>

## FAnimBlueprintFunctionPinInfoDetails::IsNameValid

Source/Editor/AnimGraph/Private/AnimBlueprintPinInfoDetails.h, строка 26 · prototype

```
bool FAnimBlueprintFunctionPinInfoDetails::IsNameValid(const FString & InNewName)
```

[Разбор связанной реализации](symbols-0998.md#sym-997221)

Комментарий исходника

```
Check to see if this name is valid
```

<a id="sym-997228"></a>

## FAnimBlueprintFunctionPinInfoDetails::GetTargetPinType

Source/Editor/AnimGraph/Private/AnimBlueprintPinInfoDetails.h, строка 29 · prototype

```
FEdGraphPinType FAnimBlueprintFunctionPinInfoDetails::GetTargetPinType() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997219)

Комментарий исходника

```
UI handlers
```

<a id="sym-997229"></a>

## FAnimBlueprintFunctionPinInfoDetails::HandlePinTypeChanged

Source/Editor/AnimGraph/Private/AnimBlueprintPinInfoDetails.h, строка 30 · prototype

```
void FAnimBlueprintFunctionPinInfoDetails::HandlePinTypeChanged(const FEdGraphPinType & InPinType)
```

[Разбор связанной реализации](symbols-0998.md#sym-997220)

<a id="sym-997230"></a>

## FAnimBlueprintFunctionPinInfoDetails::HandleTextChanged

Source/Editor/AnimGraph/Private/AnimBlueprintPinInfoDetails.h, строка 31 · prototype

```
void FAnimBlueprintFunctionPinInfoDetails::HandleTextChanged(const FText & InNewText)
```

[Разбор связанной реализации](symbols-0998.md#sym-997222)

<a id="sym-997231"></a>

## FAnimBlueprintFunctionPinInfoDetails::HandleTextCommitted

Source/Editor/AnimGraph/Private/AnimBlueprintPinInfoDetails.h, строка 32 · prototype

```
void FAnimBlueprintFunctionPinInfoDetails::HandleTextCommitted(const FText & InNewText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0998.md#sym-997223)

<a id="sym-997232"></a>

## UAnimBlueprintPostCompileValidation::UAnimBlueprintPostCompileValidation

Source/Editor/AnimGraph/Private/AnimBlueprintPostCompileValidation.cpp, строка 12 · function

```
UAnimBlueprintPostCompileValidation::UAnimBlueprintPostCompileValidation(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-997233"></a>

## UAnimBlueprintPostCompileValidation::DoPostCompileValidation

Source/Editor/AnimGraph/Private/AnimBlueprintPostCompileValidation.cpp, строка 17 · function

```
void UAnimBlueprintPostCompileValidation::DoPostCompileValidation(FAnimBPCompileValidationParams & InParams) const
```

AST · строки 17–20

```
18 Пустое тело функции.
```

<a id="sym-997234"></a>

## UAnimBlueprintPostCompileValidation::PCV_PreloadObject

Source/Editor/AnimGraph/Private/AnimBlueprintPostCompileValidation.cpp, строка 23 · function

```
void UAnimBlueprintPostCompileValidation::PCV_PreloadObject(const UObject * const ReferencedObject)
```

AST · строки 23–29

```
25 Если (ReferencedObject)
27   Вызывает const_cast<UObject*>(ReferencedObject)->ConditionalPreload()
```

<a id="sym-997235"></a>

## UAnimBlueprintPostCompileValidation::PCV_GatherAllReferencedAnimSequences

Source/Editor/AnimGraph/Private/AnimBlueprintPostCompileValidation.cpp, строка 31 · function

```
void UAnimBlueprintPostCompileValidation::PCV_GatherAllReferencedAnimSequences(TArray<FPCV_ReferencedAnimSequence> & OutRefAnimSequences,FAnimBPCompileValidationParams & PCV_Params)
```

AST · строки 31–36

```
33 Вызывает PCV_PreloadObject(PCV_Params.DefaultAnimInstance)
34 Объявляет — TArray<FPCV_PropertyAndValue> PropertyCallChain;
35 Вызывает PCV_GatherAnimSequencesFromStruct(OutRefAnimSequences, PCV_Params, PCV_Params.NewAnimBlueprintClass, PCV_Params.DefaultAnimInstance, PropertyCallChain)
```

<a id="sym-997236"></a>

## UAnimBlueprintPostCompileValidation::PCV_GatherAnimSequencesFromStruct

Source/Editor/AnimGraph/Private/AnimBlueprintPostCompileValidation.cpp, строка 38 · function

```
void UAnimBlueprintPostCompileValidation::PCV_GatherAnimSequencesFromStruct(TArray<FPCV_ReferencedAnimSequence> & OutRefAnimSequences,FAnimBPCompileValidationParams & PCV_Params,const UStruct * InStruct,const void * InData,TArray<FPCV_PropertyAndValue> InPropertyCallChain)
```

AST · строки 38–48

```
40 Цикл — for (TFieldIterator<FProperty> PropIt(InStruct, EFieldIteratorFlags::IncludeSuper); PropIt; ++PropIt)
42   Если (const FProperty* Property = *PropIt)
44     Объявляет — const void* PropertyData = Property->ContainerPtrToValuePtr<void>(InData);
45     Вызывает PCV_GatherAnimSequencesFromProperty(OutRefAnimSequences, PCV_Params, Property, PropertyData, InPropertyCallChain)
```

<a id="sym-997237"></a>

## UAnimBlueprintPostCompileValidation::PCV_GatherAnimSequencesFromProperty

Source/Editor/AnimGraph/Private/AnimBlueprintPostCompileValidation.cpp, строка 50 · function

```
void UAnimBlueprintPostCompileValidation::PCV_GatherAnimSequencesFromProperty(TArray<FPCV_ReferencedAnimSequence> & OutRefAnimSequences,FAnimBPCompileValidationParams & PCV_Params,const FProperty * InProperty,const void * InData,TArray<FPCV_PropertyAndValue> InPropertyCallChain)
```

AST · строки 50–118

```
52 Вызывает InPropertyCallChain.Add(FPCV_PropertyAndValue(InProperty, InData))
55 Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(InProperty))
57   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, InData);
58   Объявляет — const int32 NumElements = ArrayHelper.Num();
59   Цикл — for (int32 Index = 0; Index < NumElements; Index++)
61     Объявляет — const void* const ArrayData = ArrayHelper.GetRawPtr(Index);
62     Вызывает PCV_GatherAnimSequencesFromProperty(OutRefAnimSequences, PCV_Params, ArrayProperty->Inner, ArrayData, InPropertyCallChain)
65 Иначе
65   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(InProperty))
67     Вызывает PCV_GatherAnimSequencesFromStruct(OutRefAnimSequences, PCV_Params, StructProperty->Struct, InData, InPropertyCallChain)
71   Иначе
71     Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(InProperty))
73       Объявляет — const UObject* const ObjectPropertyValue = ObjectProperty->GetObjectPropertyValue(InData);
74       Если (const UAnimSequence* const AnimSequence = Cast<UAnimSequence>(ObjectPropertyValue))
77         Перебор — for (const FPCV_ReferencedAnimSequence& AnimSequenceRef : OutRefAnimSequences)
79           Если (AnimSequenceRef.AnimSequence == AnimSequence)
81             Завершает вызов без значения
86         Объявляет — const UObject* Referencer = PCV_Params.DefaultAnimInstance;
87         Цикл — for (int32 Index = InPropertyCallChain.Num() - 2; Index >= 0; Index--)
89           Объявляет — const FPCV_PropertyAndValue& Parent = InPropertyCallChain[Index];
90           Если (const FStructProperty* ParentStructProperty = CastField<FStructProperty>(Parent.Property))
92             Если (const UAnimGraphNode_Base* AnimGraphVisualNode = PCV_Params.AllocatedNodePropertiesToNodes.FindRef(ParentStructProperty))
94               Записывает в Referencer значение AnimGraphVisualNode
95               Выходит из ближайшего цикла или switch — break;
98           Иначе
98             Если (const FObjectProperty* ParentObjectProperty = CastField<FObjectProperty>(Parent.Property))
100               Если (ParentObjectProperty->PropertyClass && ParentObjectProperty->PropertyClass->IsChildOf(UBlendSpace::StaticClass()))
102                 Записывает в Referencer значение ParentObjectProperty->GetObjectPropertyValue(Parent.Value)
103                 Выходит из ближайшего цикла или switch — break;
108         Вызывает OutRefAnimSequences.Add(FPCV_ReferencedAnimSequence(AnimSequence, Referencer))
110       Иначе
110         Если (const UBlendSpace* const BlendSpace = Cast<UBlendSpace>(ObjectPropertyValue))
112           Вызывает PCV_PreloadObject(BlendSpace)
115           Вызывает PCV_GatherAnimSequencesFromStruct(OutRefAnimSequences, PCV_Params, BlendSpace->GetClass(), BlendSpace, InPropertyCallChain)
```

<a id="sym-997238"></a>

## UAnimBlueprintPostCompileValidation::PCV_GatherAnimSequences

Source/Editor/AnimGraph/Private/AnimBlueprintPostCompileValidation.cpp, строка 120 · function

```
void UAnimBlueprintPostCompileValidation::PCV_GatherAnimSequences(TArray<const UAnimSequence * > & OutAnimSequences,const UAnimSequenceBase * const InAnimSequenceBase)
```

AST · строки 120–126

```
122 Если (const UAnimSequence* const AnimSeq = Cast<UAnimSequence>(InAnimSequenceBase))
124   Вызывает OutAnimSequences.AddUnique(AnimSeq)
```

<a id="sym-997239"></a>

## UAnimBlueprintPostCompileValidation::PCV_GatherAnimSequences

Source/Editor/AnimGraph/Private/AnimBlueprintPostCompileValidation.cpp, строка 128 · function

```
void UAnimBlueprintPostCompileValidation::PCV_GatherAnimSequences(TArray<const UAnimSequence * > & OutAnimSequences,const class UBlendSpace * const InBlendSpace)
```

AST · строки 128–140

```
131 Вызывает PCV_PreloadObject(InBlendSpace)
133 Если (InBlendSpace)
135   Перебор — for (const FBlendSample& BlendSample : InBlendSpace->GetBlendSamples())
137     Вызывает PCV_GatherAnimSequences(OutAnimSequences, BlendSample.Animation)
```

<a id="sym-997240"></a>

## UAnimBlueprintPostCompileValidation::PCV_GatherAnimSequencesFromGraph

Source/Editor/AnimGraph/Private/AnimBlueprintPostCompileValidation.cpp, строка 142 · function

```
void UAnimBlueprintPostCompileValidation::PCV_GatherAnimSequencesFromGraph(TArray<const UAnimSequence * > & OutAnimSequences,FAnimBPCompileValidationParams & PCV_Params,const FPCV_GatherParams & GatherParams)
```

AST · строки 142–171

```
144 Перебор — for (FStructProperty* Property : TFieldRange<FStructProperty>(PCV_Params.NewAnimBlueprintClass, EFieldIteratorFlags::IncludeSuper))
146   Если (Property->Struct->IsChildOf(FAnimNode_BlendSpacePlayer::StaticStruct()))
148     Если (const FAnimNode_BlendSpacePlayer* const BlendSpacePlayer = Property->ContainerPtrToValuePtr<FAnimNode_BlendSpacePlayer>(PCV_Params.DefaultAnimInstance))
150       Объявляет — const bool bPassSyncGroupFilter = !GatherParams.bFilterBySyncGroup || (BlendSpacePlayer->GetGroupName() == GatherParams.SyncGroupName);
151       Объявляет — const bool bPassLoopingFilter = !GatherParams.bFilterByLoopingCondition || (BlendSpacePlayer->IsLooping() == GatherParams.bLoopingCondition);
152       Если (bPassSyncGroupFilter && bPassLoopingFilter)
154         Вызывает PCV_GatherAnimSequences(OutAnimSequences, BlendSpacePlayer->GetBlendSpace())
158   Иначе
158     Если (Property->Struct->IsChildOf(FAnimNode_SequencePlayer::StaticStruct()))
160       Если (const FAnimNode_SequencePlayer* const SequencePlayer = Property->ContainerPtrToValuePtr<FAnimNode_SequencePlayer>(PCV_Params.DefaultAnimInstance))
162         Объявляет — const bool bPassSyncGroupFilter = !GatherParams.bFilterBySyncGroup || (SequencePlayer->GetGroupName() == GatherParams.SyncGroupName);
163         Объявляет — const bool bPassLoopingFilter = !GatherParams.bFilterByLoopingCondition || (SequencePlayer->IsLooping() == GatherParams.bLoopingCondition);
164         Если (bPassSyncGroupFilter && bPassLoopingFilter)
166           Вызывает PCV_GatherAnimSequences(OutAnimSequences, SequencePlayer->GetSequence())
```

<a id="sym-997241"></a>

## UAnimBlueprintPostCompileValidation::PCV_GatherBlendSpacesFromGraph

Source/Editor/AnimGraph/Private/AnimBlueprintPostCompileValidation.cpp, строка 173 · function

```
void UAnimBlueprintPostCompileValidation::PCV_GatherBlendSpacesFromGraph(TArray<const class UBlendSpace * > & OutBlendSpaces,FAnimBPCompileValidationParams & PCV_Params)
```

AST · строки 173–185

```
175 Перебор — for (FStructProperty* Property : TFieldRange<FStructProperty>(PCV_Params.NewAnimBlueprintClass, EFieldIteratorFlags::IncludeSuper))
177   Если (Property->Struct->IsChildOf(FAnimNode_BlendSpacePlayer::StaticStruct()))
179     Если (const FAnimNode_BlendSpacePlayer* const BlendSpacePlayer = Property->ContainerPtrToValuePtr<FAnimNode_BlendSpacePlayer>(PCV_Params.DefaultAnimInstance))
181       Вызывает OutBlendSpaces.AddUnique(BlendSpacePlayer->GetBlendSpace())
```

<a id="sym-997242"></a>

## FAnimBlueprintVariableCreationContext::CreateVariable

Source/Editor/AnimGraph/Private/AnimBlueprintVariableCreationContext.cpp, строка 6 · function

```
FProperty * FAnimBlueprintVariableCreationContext::CreateVariable(const FName Name,const FEdGraphPinType & Type)
```

Возвращает результат CompilerContext->CreateVariable с аргументами Name, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6–9

```
8 Возвращает CompilerContext->CreateVariable(Name, Type)
```

<a id="sym-997243"></a>

## FAnimBlueprintVariableCreationContext::CreateUniqueVariable

Source/Editor/AnimGraph/Private/AnimBlueprintVariableCreationContext.cpp, строка 11 · function

```
FProperty * FAnimBlueprintVariableCreationContext::CreateUniqueVariable(UObject * InForObject,const FEdGraphPinType & Type)
```

Возвращает результат CompilerContext->CreateUniqueVariable с аргументами InForObject, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает CompilerContext->CreateUniqueVariable(InForObject, Type)
```

<a id="sym-997244"></a>

## FAnimBlueprintVariableCreationContext::FAnimBlueprintVariableCreationContext

Source/Editor/AnimGraph/Private/AnimBlueprintVariableCreationContext.h, строка 14 · function

```
FAnimBlueprintVariableCreationContext::FAnimBlueprintVariableCreationContext(FAnimBlueprintCompilerContext * InCompilerContext)
```

AST · строки 14–16

```
15 Инициализирует — : CompilerContext(InCompilerContext)
16 Пустое тело функции.
```

<a id="sym-997245"></a>

## FAnimBlueprintVariableCreationContext::CreateVariable

Source/Editor/AnimGraph/Private/AnimBlueprintVariableCreationContext.h, строка 19 · prototype

```
FProperty * FAnimBlueprintVariableCreationContext::CreateVariable(const FName Name,const FEdGraphPinType & Type)
```

[Разбор связанной реализации](symbols-0998.md#sym-997242)

Комментарий исходника

```
IAnimBlueprintVariableCreationContext interface
```

<a id="sym-997246"></a>

## FAnimBlueprintVariableCreationContext::CreateUniqueVariable

Source/Editor/AnimGraph/Private/AnimBlueprintVariableCreationContext.h, строка 20 · prototype

```
FProperty * FAnimBlueprintVariableCreationContext::CreateUniqueVariable(UObject * InForObject,const FEdGraphPinType & Type)
```

[Разбор связанной реализации](symbols-0998.md#sym-997243)

<a id="sym-997247"></a>

## UAnimGraphAttributes::Register

Source/Editor/AnimGraph/Private/AnimGraphAttributes.cpp, строка 11 · function

```
void UAnimGraphAttributes::Register(const FAnimGraphAttributeDesc & InDesc)
```

AST · строки 11–22

```
13 Если (AttributesMap.Find(InDesc.Name) == nullptr)
15   Объявляет — FAnimGraphAttributeDesc& NewDesc = Attributes.Add_GetRef(InDesc);
16   Если (NewDesc.SortOrder == INDEX_NONE)
18     Записывает в NewDesc.SortOrder значение Attributes.Num() - 1
20   Вызывает AttributesMap.Add(InDesc.Name, Attributes.Num() - 1)
```

<a id="sym-997248"></a>

## UAnimGraphAttributes::FindAttributeDesc

Source/Editor/AnimGraph/Private/AnimGraphAttributes.cpp, строка 24 · function

```
const FAnimGraphAttributeDesc * UAnimGraphAttributes::FindAttributeDesc(FName InName) const
```

AST · строки 24–32

```
26 Если (const int32* IndexPtr = AttributesMap.Find(InName))
28   Возвращает &Attributes[*IndexPtr]
31 Возвращает nullptr
```

<a id="sym-997249"></a>

## UAnimGraphAttributes::ForEachAttribute

Source/Editor/AnimGraph/Private/AnimGraphAttributes.cpp, строка 34 · function

```
void UAnimGraphAttributes::ForEachAttribute(TFunctionRef<void (const FAnimGraphAttributeDesc &)> InFunction) const
```

AST · строки 34–40

```
36 Перебор — for(const FAnimGraphAttributeDesc& Desc : Attributes)
38   Вызывает InFunction(Desc)
```

<a id="sym-997250"></a>

## UAnimGraphAttributes::PostEditChangeProperty

Source/Editor/AnimGraph/Private/AnimGraphAttributes.cpp, строка 42 · function

```
void UAnimGraphAttributes::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 42–54

```
44 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
47 Вызывает AttributesMap.Reset()
49 Цикл — for(int32 DescIndex = 0; DescIndex < Attributes.Num(); ++DescIndex)
51   Объявляет — const FAnimGraphAttributeDesc& Desc = Attributes[DescIndex];
52   Вызывает AttributesMap.Add(Desc.Name, DescIndex)
```

<a id="sym-997251"></a>

## UE_DEFINE_TCOMMANDS

Source/Editor/AnimGraph/Private/AnimGraphCommands.cpp, строка 10 · function

```
UE_DEFINE_TCOMMANDS(FAnimGraphCommands)
```

Границы Ctags с фрагментами · строки 10–40

```
14 Вызывает UI_COMMAND(TogglePoseWatch, "Toggle Pose Watch", "Toggle pose watching on this node", EUserInterfaceActionType::Button, FInputChord())
15 Вызывает UI_COMMAND(HideUnboundPropertyPins, "Hide Unbound/Unset Property Pins", "Unexpose all unbound/unset property pins from this node", EUserInterfaceActionType::Button, FInputChord())
17 Вызывает UI_COMMAND( SelectBone, "Select Bone", "Assign or change the bone for skeletal controls", EUserInterfaceActionType::Button, FInputChord() )
18 Вызывает UI_COMMAND( AddBlendListPin, "Add Blend Pin", "Add blend pin to blend list", EUserInterfaceActionType::Button, FInputChord() )
19 Вызывает UI_COMMAND( RemoveBlendListPin, "Remove Blend Pin", "Remove blend pin", EUserInterfaceActionType::Button, FInputChord() )
21 Вызывает UI_COMMAND( ConvertToSeqEvaluator, "Convert to Single Frame Animation", "Convert to one frame animation that requires position", EUserInterfaceActionType::Button, FInputChord() )
22 Вызывает UI_COMMAND( ConvertToSeqPlayer, "Convert to Sequence Player", "Convert back to sequence player without manual position set up", EUserInterfaceActionType::Button, FInputChord() )
24 Вызывает UI_COMMAND( ConvertToBSEvaluator, "Convert to Single Frame Blend Space Player", "Convert to one frame blend space player that requires position", EUserInterfaceActionType::Button, FInputChord() )
25 Вызывает UI_COMMAND( ConvertToBSPlayer, "Convert to Blend Space Player", "Convert back to blend space player without manual position set up", EUserInterfaceActionType::Button, FInputChord() )
26 Вызывает UI_COMMAND( ConvertToBSGraph, "Convert to Blend Space Graph", "Convert to blend space graph", EUserInterfaceActionType::Button, FInputChord() )
28 Вызывает UI_COMMAND( ConvertToAimOffsetLookAt, "Convert to LookAt AimOffset", "Convert to one AimOffset that automatically tracks a Target", EUserInterfaceActionType::Button, FInputChord())
29 Вызывает UI_COMMAND( ConvertToAimOffsetSimple, "Convert to simple AimOffset", "Convert to a manual AimOffset", EUserInterfaceActionType::Button, FInputChord())
30 Вызывает UI_COMMAND( ConvertToAimOffsetGraph, "Convert to AimOffset Graph", "Convert to an AimOffset graph", EUserInterfaceActionType::Button, FInputChord())
32 Вызывает UI_COMMAND(ConvertToPoseBlender, "Convert to Pose Blender", "Convert to pose blender that can blend by source curves", EUserInterfaceActionType::Button, FInputChord())
33 Вызывает UI_COMMAND(ConvertToPoseByName, "Convert to Pose By Name", "Convert to pose node that returns by name", EUserInterfaceActionType::Button, FInputChord())
35 Вызывает UI_COMMAND( OpenRelatedAsset, "Open Asset", "Opens the asset related to this node", EUserInterfaceActionType::Button, FInputChord() )
37 Вызывает UI_COMMAND( CreateSelfTransition, "Create Self Transition", "Creates an alias for this state and adds a 'self' transition from the alias to this state", EUserInterfaceActionType::Button, FInputChord() )
38 Вызывает UI_COMMAND( SetActiveState, "Set Active State", "Sets the currently-selected state as active", EUserInterfaceActionType::Button, FInputChord() )
39 Вызывает UI_COMMAND( ReverseTransition, "Reverse Transition", "Reverses this transition", EUserInterfaceActionType::Button, FInputChord() )
```

<a id="sym-997252"></a>

## FAnimGraphDetails::MakeInstance

Source/Editor/AnimGraph/Private/AnimGraphDetails.cpp, строка 29 · function

```
TSharedPtr<IDetailCustomization> FAnimGraphDetails::MakeInstance(TSharedPtr<IBlueprintEditor> InBlueprintEditor)
```

AST · строки 29–41

```
31 Объявляет — const TArray<UObject*>* Objects = (InBlueprintEditor.IsValid() ? InBlueprintEditor->GetObjectsCurrentlyBeingEdited() : nullptr);
32 Если (Objects && Objects->Num() == 1)
34   Если (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>((*Objects)[0]))
36     Возвращает MakeShareable(new FAnimGraphDetails(StaticCastSharedPtr<IAnimationBlueprintEditor>(InBlueprintEditor), AnimBlueprint))
40 Возвращает nullptr
```

<a id="sym-997253"></a>

## FAnimGraphDetails::CustomizeDetails

Source/Editor/AnimGraph/Private/AnimGraphDetails.cpp, строка 43 · function

```
void FAnimGraphDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 43–283

```
45 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
46 Вызывает DetailLayout.GetObjectsBeingCustomized(Objects)
48 Записывает в Graph значение CastChecked<UEdGraph>(Objects[0].Get())
50 Если (IsInterface())
52   Вызывает DetailLayout.HideCategory("GraphBlending")
55 Объявляет — bool const bIsStateMachine = !Graph->GetOuter()->IsA(UAnimBlueprint::StaticClass());
57 Если (Objects.Num() > 1 || bIsStateMachine)
59   Объявляет — IDetailCategoryBuilder& InputsCategory = DetailLayout.EditCategory("Inputs", LOCTEXT("LinkedInputPoseInputsCategory", "Inputs"));
60   Вызывает InputsCategory.SetCategoryVisibility(false)
61   Завершает вызов без значения
64 Объявляет — const bool bIsDefaultGraph = Graph->GetFName() == UEdGraphSchema_K2::GN_AnimGraph;
66 Если (!Graph->bAllowDeletion && !bIsDefaultGraph)
68   Объявляет — FText ReadOnlyWarning = LOCTEXT("ReadOnlyWarning", "This graph's inputs are read-only and cannot be edited");
70   Объявляет — IDetailCategoryBuilder& InputsCategory = DetailLayout.EditCategory("Inputs", LOCTEXT("LinkedInputPoseInputsCategory", "Inputs"));
71   Вызывает InputsCategory.SetCategoryVisibility(false)
73   Объявляет — IDetailCategoryBuilder& WarningCategoryBuilder = DetailLayout.EditCategory("GraphInputs", LOCTEXT("GraphInputsCategory", "Graph Inputs"));
74   Операция — WarningCategoryBuilder.AddCustomRow(ReadOnlyWarning) .WholeRowContent() [ SNew(STextBlock) .Text(ReadOnlyWarning) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
82   Завершает вызов без значения
85 Если (!bIsDefaultGraph)
87   Объявляет — IDetailCategoryBuilder& LayerCategory = DetailLayout.EditCategory("Layer", LOCTEXT("LayerCategory", "Layer"));
89   Объявляет — FText GroupLabel(LOCTEXT("LayerGroup", "Group"));
90   Объявляет — FText GroupToolTip(LOCTEXT("LayerGroupToolTip", "The group of this layer. Grouped layers will run using the same underlying instance, so can share state."));
92   Вызывает RefreshGroupSource()
94   Операция — LayerCategory.AddCustomRow(GroupLabel) .NameContent() [ SNew(STextBlock) .Text(GroupLabel) .ToolTipText(GroupToolTip) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SAssignNew(GroupComboButton, SComboButton) .ContentPadding(FMargin(0,0,5,0)) .ToolTipText(GroupToolTip) .ButtonContent() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(FMargin(0, 0, 5, 0)) [ SNew(SEditableTextBox) .Text(this, &FAnimGraphDetails::OnGetGroupText) .OnTextCommitted(this, &FAnimGraphDetails::OnGroupTextCommitted) .ToolTipText(GroupToolTip) .SelectAllTextWhenFocused(true) .RevertTextOnEscape(true) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] .MenuContent() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .MaxHeight(400.0f) [ SAssignNew(GroupListView, SListView<TSharedPtr<FText>>) .ListItemsSource(&GroupSource) .OnGenerateRow(this, &FAnimGraphDetails::MakeGroupViewWidget) .OnSelectionChanged(this, &FAnimGraphDetails::OnGroupSelectionChanged) ] ] ]
139 Объявляет — IDetailCategoryBuilder& InputsCategory = DetailLayout.EditCategory("Inputs", LOCTEXT("LinkedInputPoseInputsCategory", "Inputs"));
140 Вызывает InputsCategory.RestoreExpansionState(true)
142 Записывает в DetailLayoutBuilder значение &DetailLayout
145 Объявляет — TArray<UAnimGraphNode_LinkedInputPose*> LinkedInputPoseInputs;
146 Вызывает Graph->GetNodesOfClass<UAnimGraphNode_LinkedInputPose>(LinkedInputPoseInputs)
148 Объявляет — TSharedRef<SHorizontalBox> InputsHeaderContentWidget = SNew(SHorizontalBox);
149 Объявляет — TWeakPtr<SWidget> WeakInputsHeaderWidget = InputsHeaderContentWidget;
150 Операция — InputsHeaderContentWidget->AddSlot() [ SNew(SHorizontalBox) ]
154 Операция — InputsHeaderContentWidget->AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "RoundButton") .ForegroundColor(FAppStyle::GetSlateColor("DefaultForeground")) .ContentPadding(FMargin(2, 0)) .OnClicked(this, &FAnimGraphDetails::OnAddNewInputPoseClicked) .HAlign(HAlign_Right) .ToolTipText(LOCTEXT("NewInputPoseTooltip", "Create a new input pose")) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0, 1)) [ SNew(SImage) .Image(FAppStyle::GetBrush("Plus")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(2, 0, 0, 0)) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFontBold()) .Text(LOCTEXT("NewInputPoseButtonText", "New Input Pose")) .Visibility(this, &FAnimGraphDetails::OnGetNewInputPoseTextVisibility, WeakInputsHeaderWidget) .ShadowOffset(FVector2D(1, 1)) ] ] ]
188 Вызывает InputsCategory.HeaderContent(InputsHeaderContentWidget)
190 Если (LinkedInputPoseInputs.Num())
192   Перебор — for(UAnimGraphNode_LinkedInputPose* LinkedInputPoseNode : LinkedInputPoseInputs)
194     Объявляет — auto GetLinkedInputPoseLabel = [WeakLinkedInputPoseNode = TWeakObjectPtr<UAnimGraphNode_LinkedInputPose>(LinkedInputPoseNode)]() { if(WeakLinkedInputPoseNode.IsValid()) { return FText::FromName(WeakLinkedInputPoseNode->Node.Name); } return FText::GetEmpty(); };
204     Объявляет — TArray<UObject*> ExternalObjects;
205     Вызывает ExternalObjects.Add(LinkedInputPoseNode)
206     Объявляет — FAddPropertyParams AddPropertyParams;
207     Вызывает AddPropertyParams.UniqueId(LinkedInputPoseNode->GetFName())
209     Если (IDetailPropertyRow* LinkedInputPoseRow = InputsCategory.AddExternalObjects(ExternalObjects, EPropertyLocation::Default, AddPropertyParams))
211       Операция — LinkedInputPoseRow->CustomWidget() .NameContent() [ SNew(SBox) .Padding(2.0f) [ SNew(STextBlock) .Text(LOCTEXT("InputPose", "Input Pose")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] .ValueContent() .MaxDesiredWidth(250.0f) [ SNew(SBox) .Padding(2.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.0f) [ SNew(STextBlock) .Text_Lambda(GetLinkedInputPoseLabel) .Font(IDetailLayoutBuilder::GetDetailFont()) ] +SHorizontalBox::Slot() .Padding(4.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ForegroundColor(FAppStyle::GetSlateColor("DefaultForeground")) .ContentPadding(FMargin(2, 2)) .OnClicked(this, &FAnimGraphDetails::OnRemoveInputPoseClicked, LinkedInputPoseNode) .ToolTipText(LOCTEXT("RemoveInputPoseTooltip", "Remove this input pose")) [ SNew(SImage) .Image(FAppStyle::GetBrush("Cross")) ] ] ] ]
259 Иначе
262   Операция — InputsCategory.AddCustomRow(FText::GetEmpty()) .WholeRowContent() .MaxDesiredWidth(980.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("NoInputPosesAddedForAnimGraph", "Please press the + icon above to add input poses")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
279 Если (IsInterface())
281   Вызывает UAnimationGraphSchema::AutoArrangeInterfaceGraph(*Graph)
```

<a id="sym-997254"></a>

## FAnimGraphDetails::CustomizeDetails::__anon996507390102

Source/Editor/AnimGraph/Private/AnimGraphDetails.cpp, строка 195 · function

```
FAnimGraphDetails::CustomizeDetails::__anon996507390102()
```

Лямбда AST · строки 195–202

```
194 Захват лямбды — [WeakLinkedInputPoseNode = TWeakObjectPtr<UAnimGraphNode_LinkedInputPose>(LinkedInputPoseNode)]
196 Если (WeakLinkedInputPoseNode.IsValid())
198   Возвращает FText::FromName(WeakLinkedInputPoseNode->Node.Name)
201 Возвращает FText::GetEmpty()
```

<a id="sym-997255"></a>

## FAnimGraphDetails::OnAddNewInputPoseClicked

Source/Editor/AnimGraph/Private/AnimGraphDetails.cpp, строка 285 · function

```
FReply FAnimGraphDetails::OnAddNewInputPoseClicked()
```

AST · строки 285–304

```
287 Объявляет — EK2NewNodeFlags NewNodeOperation = EK2NewNodeFlags::None;
288 Объявляет — FVector2D NewNodePosition(0.0f, 0.0f);
290 Если (!IsInterface())
292   Записывает в NewNodePosition значение UAnimationGraphSchema::GetPositionForNewLinkedInputPoseNode(*Graph)
295 Вызывает FEdGraphSchemaAction_K2NewNode::SpawnNode<UAnimGraphNode_LinkedInputPose>(Graph, NewNodePosition, EK2NewNodeFlags::None)
297 Объявляет — TSharedPtr<IAnimationBlueprintEditor> AnimBlueprintEditor = AnimBlueprintEditorPtr.Pin();
298 Объявляет — UBlueprint* Blueprint = AnimBlueprintEditor->GetBlueprintObj();
299 Вызывает UAnimGraphNode_LinkedInputPose::ReconstructLayerNodes(Blueprint)
301 Вызывает DetailLayoutBuilder->ForceRefreshDetails()
303 Возвращает FReply::Handled()
```

<a id="sym-997256"></a>

## FAnimGraphDetails::OnGetNewInputPoseTextVisibility

Source/Editor/AnimGraph/Private/AnimGraphDetails.cpp, строка 306 · function

```
EVisibility FAnimGraphDetails::OnGetNewInputPoseTextVisibility(TWeakPtr<SWidget> WeakInputsHeaderWidget) const
```

AST · строки 306–309

```
308 Возвращает WeakInputsHeaderWidget.Pin()->IsHovered() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-997257"></a>

## FAnimGraphDetails::OnRemoveInputPoseClicked

Source/Editor/AnimGraph/Private/AnimGraphDetails.cpp, строка 311 · function

```
FReply FAnimGraphDetails::OnRemoveInputPoseClicked(UAnimGraphNode_LinkedInputPose * InLinkedInputPose)
```

AST · строки 311–327

```
314 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveInputPose", "Remove Linked Input Pose"));
315 Вызывает Graph->RemoveNode(InLinkedInputPose)
318 Объявляет — TSharedPtr<IAnimationBlueprintEditor> AnimBlueprintEditor = AnimBlueprintEditorPtr.Pin();
319 Объявляет — UBlueprint* Blueprint = AnimBlueprintEditor->GetBlueprintObj();
320 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
322 Вызывает UAnimGraphNode_LinkedInputPose::ReconstructLayerNodes(Blueprint)
324 Вызывает DetailLayoutBuilder->ForceRefreshDetails()
326 Возвращает FReply::Handled()
```

<a id="sym-997258"></a>

## FAnimGraphDetails::OnGetGroupText

Source/Editor/AnimGraph/Private/AnimGraphDetails.cpp, строка 329 · function

```
FText FAnimGraphDetails::OnGetGroupText() const
```

AST · строки 329–342

```
331 Объявляет — UAnimGraphNode_Root* Root = FBlueprintEditorUtils::GetAnimGraphRoot(Graph);
332 Если (Root->Node.GetGroup() == FAnimNode_Root::DefaultSharedGroup)
334   Возвращает LOCTEXT("DefaultGroupSharedGroup", "Default Shared Group")
336 Иначе
336   Если (Root->Node.GetGroup() == NAME_None)
338     Возвращает LOCTEXT("DefaultGroupUngrouped", "Ungrouped")
341 Возвращает FText::FromName(Root->Node.GetGroup())
```

<a id="sym-997259"></a>

## FAnimGraphDetails::OnGroupTextCommitted

Source/Editor/AnimGraph/Private/AnimGraphDetails.cpp, строка 344 · function

```
void FAnimGraphDetails::OnGroupTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit)
```

AST · строки 344–361

```
346 Если (InTextCommit == ETextCommit::OnEnter || InTextCommit == ETextCommit::OnUserMovedFocus)
349   Объявляет — FText GroupName = FText::TrimPrecedingAndTrailing(NewText);
350   Если (GroupName.ToString().Equals(TEXT("Ungrouped")))
352     Записывает в GroupName значение FText::GetEmpty()
355   Вызывает FBlueprintEditorUtils::SetAnimationGraphLayerGroup(Graph, GroupName)
357   Вызывает AnimBlueprintEditorPtr.Pin()->RefreshMyBlueprint()
359   Вызывает RefreshGroupSource()
```

<a id="sym-997260"></a>

## FAnimGraphDetails::OnGroupSelectionChanged

Source/Editor/AnimGraph/Private/AnimGraphDetails.cpp, строка 363 · function

```
void FAnimGraphDetails::OnGroupSelectionChanged(TSharedPtr<FText> ProposedSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 363–381

```
365 Если (ProposedSelection.IsValid())
367   Объявляет — FText GroupName = *ProposedSelection.Get();
368   Если (GroupName.ToString().Equals(TEXT("Ungrouped")))
370     Записывает в GroupName значение FText::GetEmpty()
373   Вызывает FBlueprintEditorUtils::SetAnimationGraphLayerGroup(Graph, GroupName)
374   Вызывает AnimBlueprintEditorPtr.Pin()->RefreshMyBlueprint()
376   Вызывает GroupListView.Pin()->ClearSelection()
377   Вызывает GroupComboButton.Pin()->SetIsOpen(false)
379   Вызывает RefreshGroupSource()
```

<a id="sym-997261"></a>

## FAnimGraphDetails::MakeGroupViewWidget

Source/Editor/AnimGraph/Private/AnimGraphDetails.cpp, строка 383 · function

```
TSharedRef<ITableRow> FAnimGraphDetails::MakeGroupViewWidget(TSharedPtr<FText> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 383–391

```
385 Возвращает SNew(STableRow<TSharedPtr<FString>>, OwnerTable) [ SNew(STextBlock) .Text(*Item.Get()) ]
```

<a id="sym-997262"></a>

## FAnimGraphDetails::IsInterface

Source/Editor/AnimGraph/Private/AnimGraphDetails.cpp, строка 393 · function

```
bool FAnimGraphDetails::IsInterface() const
```

AST · строки 393–397

```
395 Объявляет — TSharedPtr<IAnimationBlueprintEditor> AnimBlueprintEditor = AnimBlueprintEditorPtr.Pin();
396 Возвращает AnimBlueprintEditor->GetBlueprintObj()->BlueprintType == BPTYPE_Interface
```

<a id="sym-997263"></a>

## FAnimGraphDetails::RefreshGroupSource

Source/Editor/AnimGraph/Private/AnimGraphDetails.cpp, строка 399 · function

```
void FAnimGraphDetails::RefreshGroupSource()
```

AST · строки 399–441

```
401 Объявляет — TSharedPtr<IAnimationBlueprintEditor> AnimBlueprintEditor = AnimBlueprintEditorPtr.Pin();
402 Объявляет — UClass* Class = AnimBlueprintEditor->GetBlueprintObj()->SkeletonGeneratedClass;
404 Вызывает GroupSource.Empty()
406 Объявляет — UAnimGraphNode_Root* Root = FBlueprintEditorUtils::GetAnimGraphRoot(Graph);
407 Если (Root->Node.GetGroup() != NAME_None)
409   Вызывает GroupSource.Add(MakeShared<FText>(LOCTEXT("DefaultGroupUngrouped", "Ungrouped")))
413 Цикл — for (TFieldIterator<UFunction> FunctionIt(Class, EFieldIteratorFlags::IncludeSuper); FunctionIt; ++FunctionIt)
415   Объявляет — const UFunction* Function = *FunctionIt;
417   Если (Function->HasMetaData(FBlueprintMetadata::MD_AnimBlueprintFunction))
419     Объявляет — FText Group = FObjectEditorUtils::GetCategoryText(Function);
421     Если (!Group.IsEmpty())
423       Объявляет — bool bNewCategory = true;
424       Цикл — for (int32 GroupIndex = 0; GroupIndex < GroupSource.Num() && bNewCategory; ++GroupIndex)
426         Обновляет bNewCategory операцией &= с !GroupSource[GroupIndex].Get()->EqualTo(Group)
429       Если (bNewCategory)
431         Вызывает GroupSource.Add(MakeShared<FText>(Group))
437 Если (GroupListView.IsValid())
439   Вызывает GroupListView.Pin()->RequestListRefresh()
```

<a id="sym-997264"></a>

## FAnimGraphDetails::MakeInstance

Source/Editor/AnimGraph/Private/AnimGraphDetails.h, строка 27 · prototype

```
TSharedPtr<IDetailCustomization> FAnimGraphDetails::MakeInstance(TSharedPtr<IBlueprintEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-0998.md#sym-997252)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-997265"></a>

## FAnimGraphDetails::FAnimGraphDetails

Source/Editor/AnimGraph/Private/AnimGraphDetails.h, строка 29 · function

```
FAnimGraphDetails::FAnimGraphDetails(TSharedPtr<IAnimationBlueprintEditor> InAnimBlueprintEditor,UAnimBlueprint * AnimBlueprint)
```

AST · строки 29–32

```
30 Инициализирует — : AnimBlueprintEditorPtr(InAnimBlueprintEditor) , AnimBlueprintPtr(AnimBlueprint)
32 Пустое тело функции.
```

<a id="sym-997266"></a>

## FAnimGraphDetails::CustomizeDetails

Source/Editor/AnimGraph/Private/AnimGraphDetails.h, строка 35 · prototype

```
void FAnimGraphDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0998.md#sym-997253)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-997267"></a>

## FAnimGraphDetails::OnAddNewInputPoseClicked

Source/Editor/AnimGraph/Private/AnimGraphDetails.h, строка 39 · prototype

```
FReply FAnimGraphDetails::OnAddNewInputPoseClicked()
```

[Разбор связанной реализации](symbols-0998.md#sym-997255)

Комментарий исходника

```
UI handlers
```

<a id="sym-997268"></a>

## FAnimGraphDetails::OnGetNewInputPoseTextVisibility

Source/Editor/AnimGraph/Private/AnimGraphDetails.h, строка 40 · prototype

```
EVisibility FAnimGraphDetails::OnGetNewInputPoseTextVisibility(TWeakPtr<SWidget> WeakInputsHeaderWidget) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997256)

<a id="sym-997269"></a>

## FAnimGraphDetails::OnRemoveInputPoseClicked

Source/Editor/AnimGraph/Private/AnimGraphDetails.h, строка 41 · prototype

```
FReply FAnimGraphDetails::OnRemoveInputPoseClicked(UAnimGraphNode_LinkedInputPose * InLinkedInputPose)
```

[Разбор связанной реализации](symbols-0998.md#sym-997257)

<a id="sym-997270"></a>

## FAnimGraphDetails::OnGetGroupText

Source/Editor/AnimGraph/Private/AnimGraphDetails.h, строка 42 · prototype

```
FText FAnimGraphDetails::OnGetGroupText() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997258)

<a id="sym-997271"></a>

## FAnimGraphDetails::OnGroupTextCommitted

Source/Editor/AnimGraph/Private/AnimGraphDetails.h, строка 43 · prototype

```
void FAnimGraphDetails::OnGroupTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-0998.md#sym-997259)

<a id="sym-997272"></a>

## FAnimGraphDetails::OnGroupSelectionChanged

Source/Editor/AnimGraph/Private/AnimGraphDetails.h, строка 44 · prototype

```
void FAnimGraphDetails::OnGroupSelectionChanged(TSharedPtr<FText> ProposedSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0998.md#sym-997260)

<a id="sym-997273"></a>

## FAnimGraphDetails::MakeGroupViewWidget

Source/Editor/AnimGraph/Private/AnimGraphDetails.h, строка 45 · prototype

```
TSharedRef<ITableRow> FAnimGraphDetails::MakeGroupViewWidget(TSharedPtr<FText> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0998.md#sym-997261)

<a id="sym-997274"></a>

## FAnimGraphDetails::IsInterface

Source/Editor/AnimGraph/Private/AnimGraphDetails.h, строка 48 · prototype

```
bool FAnimGraphDetails::IsInterface() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997262)

Комментарий исходника

```
Helper function to check if this is the anim graph details for an anim bp interface
```

<a id="sym-997275"></a>

## FAnimGraphDetails::RefreshGroupSource

Source/Editor/AnimGraph/Private/AnimGraphDetails.h, строка 51 · prototype

```
void FAnimGraphDetails::RefreshGroupSource()
```

[Разбор связанной реализации](symbols-0998.md#sym-997263)

Комментарий исходника

```
Refresh the displayed groups
```

<a id="sym-997276"></a>

## FAnimGraphModule::StartupModule

Source/Editor/AnimGraph/Private/AnimGraphModule.cpp, строка 43 · prototype

```
void FAnimGraphModule::StartupModule()
```

[Разбор связанной реализации](symbols-0998.md#sym-997279)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-997277"></a>

## FAnimGraphModule::ShutdownModule

Source/Editor/AnimGraph/Private/AnimGraphModule.cpp, строка 44 · prototype

```
void FAnimGraphModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0998.md#sym-997282)

<a id="sym-997278"></a>

## IMPLEMENT_MODULE

Source/Editor/AnimGraph/Private/AnimGraphModule.cpp, строка 49 · prototype

```
IMPLEMENT_MODULE(FAnimGraphModule,AnimGraph)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-997279"></a>

## FAnimGraphModule::StartupModule

Source/Editor/AnimGraph/Private/AnimGraphModule.cpp, строка 53 · function

```
void FAnimGraphModule::StartupModule()
```

AST · строки 53–175

```
55 Вызывает FAnimGraphCommands::Register()
57 Вызывает FKismetCompilerContext::RegisterCompilerForBP(UAnimBlueprint::StaticClass(), [](UBlueprint* InBlueprint, FCompilerResultsLog& InMessageLog, const FKismetCompilerOptions& InCompileOptions) { return MakeShared<FAnimBlueprintCompilerContext>(CastChecked<UAnimBlueprint>(InBlueprint), InMessageLog, InCompileOptions); })
61 Объявляет — IKismetCompilerInterface& KismetCompilerModule = FModuleManager::LoadModuleChecked<IKismetCompilerInterface>("KismetCompiler");
62 Вызывает KismetCompilerModule.OverrideBPTypeForClass(UAnimInstance::StaticClass(), UAnimBlueprint::StaticClass())
64 Вызывает IModularFeatures::Get().RegisterModularFeature("PropertyAccessBlueprintBinding", &PropertyAccessAnimBlueprintBinding)
67 Вызывает FEditorModeRegistry::Get().RegisterMode<FAnimDynamicsEditMode>(AnimNodeEditModes::AnimDynamics, LOCTEXT("AnimDynamicsEditMode", "Anim Dynamics"), FSlateIcon(), false)
68 Вызывает FEditorModeRegistry::Get().RegisterMode<FAnimNodeEditMode>(AnimNodeEditModes::AnimNode, LOCTEXT("AnimNodeEditMode", "Anim Node"), FSlateIcon(), false)
69 Вызывает FEditorModeRegistry::Get().RegisterMode<FTwoBoneIKEditMode>(AnimNodeEditModes::TwoBoneIK, LOCTEXT("TwoBoneIKEditMode", "2-Bone IK"), FSlateIcon(), false)
70 Вызывает FEditorModeRegistry::Get().RegisterMode<FObserveBoneEditMode>(AnimNodeEditModes::ObserveBone, LOCTEXT("ObserveBoneEditMode", "Observe Bone"), FSlateIcon(), false)
71 Вызывает FEditorModeRegistry::Get().RegisterMode<FModifyBoneEditMode>(AnimNodeEditModes::ModifyBone, LOCTEXT("ModifyBoneEditMode", "Modify Bone"), FSlateIcon(), false)
72 Вызывает FEditorModeRegistry::Get().RegisterMode<FFabrikEditMode>(AnimNodeEditModes::Fabrik, LOCTEXT("FabrikEditMode", "Fabrik"), FSlateIcon(), false)
73 Вызывает FEditorModeRegistry::Get().RegisterMode<FPoseDriverEditMode>(AnimNodeEditModes::PoseDriver, LOCTEXT("PoseDriverEditMode", "PoseDriver"), FSlateIcon(), false)
74 Вызывает FEditorModeRegistry::Get().RegisterMode<FSplineIKEditMode>(AnimNodeEditModes::SplineIK, LOCTEXT("SplineIKEditMode", "Spline IK"), FSlateIcon(), false)
75 Вызывает FEditorModeRegistry::Get().RegisterMode<FLookAtEditMode>(AnimNodeEditModes::LookAt, LOCTEXT("LookAtEditMode", "LookAt"), FSlateIcon(), false)
76 Вызывает FEditorModeRegistry::Get().RegisterMode<FCCDIKEditMode>(AnimNodeEditModes::CCDIK, LOCTEXT("CCDIKEditMode", "CCD IK"), FSlateIcon(), false)
79 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
80 Вызывает PropertyModule.RegisterCustomClassLayout(UAnimBlueprint::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FAnimBlueprintDetails::MakeInstance))
81 Вызывает PropertyModule.RegisterCustomClassLayout(UAnimGraphNode_PoseDriver::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FPoseDriverDetails::MakeInstance))
83 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("AnimBlueprintFunctionPinInfo", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FAnimBlueprintFunctionPinInfoDetails::MakeInstance))
84 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("AnimSequenceTransformProviderLayer", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FAnimSequenceTransformProviderLayerCustomization::MakeInstance))
85 Если (GIsEditor)
88   Объявляет — UAnimGraphAttributes* AnimGraphAttributes = GetMutableDefault<UAnimGraphAttributes>();
89   Вызывает AnimGraphAttributes->LoadConfig()
91   Вызывает AnimGraphAttributes->Register( FAnimGraphAttributeDesc( UE::Anim::FAttributes::Pose, EAnimGraphAttributeBlend::Blendable, FSlateBrush(), LOCTEXT("Pose", "Pose"), LOCTEXT("PoseToolTip", "Pose: Transforms for all bones in the current LOD, blendable"), FAppStyle::GetSlateColor("AnimGraph.Attribute.Pose.Color"), EAnimGraphAttributesDisplayMode::HideOnPins) )
102   Вызывает AnimGraphAttributes->Register( FAnimGraphAttributeDesc( UE::Anim::FAttributes::Curves, EAnimGraphAttributeBlend::Blendable, *FAppStyle::GetBrush("AnimGraph.Attribute.Curves.Icon"), LOCTEXT("Curves", "Curves"), LOCTEXT("CurvesToolTip", "Curves: Floating point curve attributes, blendable"), FAppStyle::GetSlateColor("AnimGraph.Attribute.Curves.Color"), EAnimGraphAttributesDisplayMode::Automatic) )
113   Вызывает AnimGraphAttributes->Register( FAnimGraphAttributeDesc( UE::Anim::FAttributes::Attributes, EAnimGraphAttributeBlend::Blendable, *FAppStyle::GetBrush("AnimGraph.Attribute.Attributes.Icon"), LOCTEXT("Attributes", "Attributes"), LOCTEXT("AttributesToolTip", "Attributes: Misc. custom attributes, blendable"), FAppStyle::GetSlateColor("AnimGraph.Attribute.Attributes.Color"), EAnimGraphAttributesDisplayMode::Automatic) )
124   Вызывает AnimGraphAttributes->Register( FAnimGraphAttributeDesc( UE::Anim::FAnimSync::Attribute, EAnimGraphAttributeBlend::NonBlendable, *FAppStyle::Get().GetBrush("AnimGraph.Attribute.Sync.Icon"), LOCTEXT("Sync", "Sync"), LOCTEXT("SyncToolTip", "Sync: Synchronization between the playback of different assets present in the graph, not blendable"), FAppStyle::Get().GetSlateColor("AnimGraph.Attribute.Sync.Color"), EAnimGraphAttributesDisplayMode::Automatic) )
135   Вызывает AnimGraphAttributes->Register( FAnimGraphAttributeDesc( UE::Anim::IAnimRootMotionProvider::AttributeName, EAnimGraphAttributeBlend::Blendable, *FAppStyle::Get().GetBrush("AnimGraph.Attribute.RootMotionDelta.Icon"), LOCTEXT("RootMotionDelta", "Root Motion Delta"), LOCTEXT("RootMotionDeltaToolTip", "Root Motion Delta: Per-frame root motion delta transform, blendable"), FAppStyle::Get().GetSlateColor("AnimGraph.Attribute.RootMotionDelta.Color"), EAnimGraphAttributesDisplayMode::Automatic) )
146   Вызывает AnimGraphAttributes->Register( FAnimGraphAttributeDesc( UE::Anim::IInertializationRequester::Attribute, EAnimGraphAttributeBlend::NonBlendable, *FAppStyle::Get().GetBrush("AnimGraph.Attribute.InertialBlending.Icon"), LOCTEXT("InertialBlending", "Inertialize"), LOCTEXT("InertialBlendingToolTip", "Inertial Blending: Used to blend between poses preserving bone velocities, not blendable"), FAppStyle::Get().GetSlateColor("AnimGraph.Attribute.InertialBlending.Color"), EAnimGraphAttributesDisplayMode::Automatic) )
159 Если (FModuleManager::Get().IsModuleLoaded("Kismet"))
161   Объявляет — FBlueprintEditorModule& BlueprintEditorModule = FModuleManager::GetModuleChecked<FBlueprintEditorModule>("Kismet");
162   Вызывает BlueprintEditorModule.RegisterGraphCustomization(GetDefault<UAnimationGraphSchema>(), FOnGetGraphCustomizationInstance::CreateStatic(&FAnimGraphDetails::MakeInstance))
164 Иначе
166   Вызывает FModuleManager::Get().OnModulesChanged().AddLambda([](FName InModuleName, EModuleChangeReason InReason) { if (InReason == EModuleChangeReason::ModuleLoaded && InModuleName == "Kismet") { FBlueprintEditorModule& BlueprintEditorModule = FModuleManager::LoadModuleChecked<FBlueprintEditorModule>("Kismet"); BlueprintEditorModule.RegisterGraphCustomization(GetDefault<UAnimationGraphSchema>(), FOnGetGraphCustomizationInstance::CreateStatic(&FAnimGraphDetails::MakeInstance)); } })
```

<a id="sym-997280"></a>

## FAnimGraphModule::StartupModule::__anon8f11a2390102

Source/Editor/AnimGraph/Private/AnimGraphModule.cpp, строка 58 · function

```
FAnimGraphModule::StartupModule::__anon8f11a2390102(UBlueprint* InBlueprint, FCompilerResultsLog& InMessageLog, const FKismetCompilerOptions& InCompileOptions)
```

Лямбда AST · строки 58–60

```
57 Захват лямбды — []
59 Возвращает MakeShared<FAnimBlueprintCompilerContext>(CastChecked<UAnimBlueprint>(InBlueprint), InMessageLog, InCompileOptions)
```

<a id="sym-997281"></a>

## FAnimGraphModule::StartupModule::__anon8f11a2390202

Source/Editor/AnimGraph/Private/AnimGraphModule.cpp, строка 167 · function

```
FAnimGraphModule::StartupModule::__anon8f11a2390202(FName InModuleName, EModuleChangeReason InReason)
```

Лямбда AST · строки 167–173

```
166 Захват лямбды — []
168 Если (InReason == EModuleChangeReason::ModuleLoaded && InModuleName == "Kismet")
170   Объявляет — FBlueprintEditorModule& BlueprintEditorModule = FModuleManager::LoadModuleChecked<FBlueprintEditorModule>("Kismet");
171   Вызывает BlueprintEditorModule.RegisterGraphCustomization(GetDefault<UAnimationGraphSchema>(), FOnGetGraphCustomizationInstance::CreateStatic(&FAnimGraphDetails::MakeInstance))
```

<a id="sym-997282"></a>

## FAnimGraphModule::ShutdownModule

Source/Editor/AnimGraph/Private/AnimGraphModule.cpp, строка 177 · function

```
void FAnimGraphModule::ShutdownModule()
```

AST · строки 177–208

```
180 Вызывает FEditorModeRegistry::Get().UnregisterMode(AnimNodeEditModes::CCDIK)
181 Вызывает FEditorModeRegistry::Get().UnregisterMode(AnimNodeEditModes::SplineIK)
182 Вызывает FEditorModeRegistry::Get().UnregisterMode(AnimNodeEditModes::PoseDriver)
183 Вызывает FEditorModeRegistry::Get().UnregisterMode(AnimNodeEditModes::Fabrik)
184 Вызывает FEditorModeRegistry::Get().UnregisterMode(AnimNodeEditModes::ModifyBone)
185 Вызывает FEditorModeRegistry::Get().UnregisterMode(AnimNodeEditModes::ObserveBone)
186 Вызывает FEditorModeRegistry::Get().UnregisterMode(AnimNodeEditModes::TwoBoneIK)
187 Вызывает FEditorModeRegistry::Get().UnregisterMode(AnimNodeEditModes::AnimNode)
189 Вызывает IModularFeatures::Get().UnregisterModularFeature("PropertyAccessBlueprintBinding", &PropertyAccessAnimBlueprintBinding)
192 Если (UObjectInitialized() && FModuleManager::Get().IsModuleLoaded(TEXT("PropertyEditor")))
195   Объявляет — FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor");
196   Если (PropertyModule)
198     Вызывает PropertyModule->UnregisterCustomClassLayout(UAnimGraphNode_PoseDriver::StaticClass()->GetFName())
199     Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout("AnimBlueprintFunctionPinInfo")
202   Объявляет — FBlueprintEditorModule* BlueprintEditorModule = FModuleManager::GetModulePtr<FBlueprintEditorModule>("Kismet");
203   Если (BlueprintEditorModule)
205     Вызывает BlueprintEditorModule->UnregisterGraphCustomization(GetDefault<UAnimationGraphSchema>())
```

<a id="sym-997283"></a>

## UAnimGraphNodeBinding_Base::GetAnimNodeHandlerStruct

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 23 · function

```
UScriptStruct * UAnimGraphNodeBinding_Base::GetAnimNodeHandlerStruct() const
```

Возвращает результат FAnimNodeExposedValueHandler_PropertyAccess::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает FAnimNodeExposedValueHandler_PropertyAccess::StaticStruct()
```

<a id="sym-997284"></a>

## UAnimGraphNodeBinding_Base::OnInternalPinCreation

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 28 · function

```
void UAnimGraphNodeBinding_Base::OnInternalPinCreation(UAnimGraphNode_Base * InNode)
```

AST · строки 28–39

```
30 Если (InNode->HasValidBlueprint())
33   Объявляет — IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor");
34   Перебор — for (TPair<FName, FAnimGraphNodePropertyBinding>& BindingPair : PropertyBindings)
36     Записывает в BindingPair.Value.PathAsText значение PropertyAccessEditor.MakeTextPath(BindingPair.Value.PropertyPath, InNode->GetBlueprint()->SkeletonGeneratedClass)
```

<a id="sym-997285"></a>

## UAnimGraphNodeBinding_Base::RecalculateBindingType

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 41 · function

```
void UAnimGraphNodeBinding_Base::RecalculateBindingType(UAnimGraphNode_Base * InNode,FAnimGraphNodePropertyBinding & InBinding)
```

AST · строки 41–78

```
43 Если (FProperty* BindingProperty = InNode->GetPinProperty(InBinding.PropertyName))
46   Если (BindingProperty->IsA<FArrayProperty>() && InBinding.ArrayIndex != INDEX_NONE)
48     Записывает в BindingProperty значение CastFieldChecked<FArrayProperty>(BindingProperty)->Inner
51   Объявляет — UAnimBlueprint* AnimBlueprint = InNode->GetAnimBlueprint();
53   Объявляет — IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor");
54   Объявляет — const UAnimationGraphSchema* Schema = GetDefault<UAnimationGraphSchema>();
56   Объявляет — FProperty* LeafProperty = nullptr;
57   Объявляет — int32 ArrayIndex = INDEX_NONE;
58   Объявляет — FPropertyAccessResolveResult Result = PropertyAccessEditor.ResolvePropertyAccess(AnimBlueprint->SkeletonGeneratedClass, InBinding.PropertyPath, LeafProperty, ArrayIndex);
59   Если (Result.Result == EPropertyAccessResolveResult::Succeeded)
61     Если (LeafProperty)
63       Вызывает Schema->ConvertPropertyToPinType(LeafProperty, InBinding.PinType)
65       Если (PropertyAccessEditor.GetPropertyCompatibility(LeafProperty, BindingProperty) == EPropertyAccessCompatibility::Promotable)
67         Записывает в InBinding.bIsPromotion значение true
68         Вызывает Schema->ConvertPropertyToPinType(LeafProperty, InBinding.PromotedPinType)
70       Иначе
72         Записывает в InBinding.bIsPromotion значение false
73         Записывает в InBinding.PromotedPinType значение InBinding.PinType
```

<a id="sym-997286"></a>

## UAnimGraphNodeBinding_Base::OnReconstructNode

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 80 · function

```
void UAnimGraphNodeBinding_Base::OnReconstructNode(UAnimGraphNode_Base * InNode)
```

AST · строки 80–90

```
82 Если (InNode->HasValidBlueprint())
85   Перебор — for (auto& BindingPair : PropertyBindings)
87     Вызывает RecalculateBindingType(InNode, BindingPair.Value)
```

<a id="sym-997287"></a>

## UAnimGraphNodeBinding_Base::HasBinding

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 92 · function

```
bool UAnimGraphNodeBinding_Base::HasBinding(FName InBindingName,bool bCheckArrayIndexName) const
```

AST · строки 92–115

```
94 Если (bCheckArrayIndexName)
97   Возвращает PropertyBindings.Find(InBindingName) != nullptr
99 Иначе
103   Объявляет — const FName ComparisonName = FName(InBindingName, 0);
105   Перебор — for (const TPair<FName, FAnimGraphNodePropertyBinding>& BindingPair : PropertyBindings)
107     Если (ComparisonName == FName(BindingPair.Key, 0))
109       Возвращает true
113   Возвращает false
```

<a id="sym-997288"></a>

## UAnimGraphNodeBinding_Base::RemoveBindings

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 117 · function

```
void UAnimGraphNodeBinding_Base::RemoveBindings(FName InBindingName)
```

AST · строки 117–128

```
119 Объявляет — const FName ComparisonName = FName(InBindingName, 0);
121 Цикл — for (auto Iter = PropertyBindings.CreateIterator(); Iter; ++Iter)
123   Если (ComparisonName == FName(Iter.Key(), 0))
125     Вызывает Iter.RemoveCurrent()
```

<a id="sym-997289"></a>

## UAnimGraphNodeBinding_Base::AddPinSearchMetaDataInfo

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 130 · function

```
void UAnimGraphNodeBinding_Base::AddPinSearchMetaDataInfo(const UEdGraphPin * InPin,FName InBindingName,TArray<FSearchTagDataPair> & OutTaggedMetaData) const
```

AST · строки 130–136

```
132 Если (const FAnimGraphNodePropertyBinding* BindingInfo = PropertyBindings.Find(InBindingName))
134   Вызывает OutTaggedMetaData.Add(FSearchTagDataPair(FText::FromString(TEXT("Binding")), BindingInfo->PathAsText))
```

<a id="sym-997290"></a>

## UAnimGraphNodeBinding_Base::HandleVariableRenamed

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 138 · function

```
void UAnimGraphNodeBinding_Base::HandleVariableRenamed(UBlueprint * InBlueprint,UClass * InVariableClass,UEdGraph * InGraph,const FName & InOldVarName,const FName & InNewVarName)
```

AST · строки 138–172

```
140 Объявляет — IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor");
142 Объявляет — UClass* SkeletonVariableClass = FBlueprintEditorUtils::GetMostUpToDateClass(InVariableClass);
143 Объявляет — UBlueprint* OuterBlueprint = GetTypedOuter<UBlueprint>();
145 Если (OuterBlueprint)
148   Перебор — for (auto& BindingPair : PropertyBindings)
150     Объявляет — TArray<int32> RenameIndices;
151     Объявляет — IPropertyAccessEditor::FResolvePropertyAccessArgs ResolveArgs;
152     Записывает в ResolveArgs.bUseMostUpToDateClasses значение true
153     Записывает в ResolveArgs.PropertyFunction значение [InOldVarName, SkeletonVariableClass, &RenameIndices](int32 InSegmentIndex, FProperty* InProperty, int32 InStaticArrayIndex) { UClass* OwnerClass = InProperty->GetOwnerClass(); if (OwnerClass && InProperty->GetFName() == InOldVarName && OwnerClass->IsChildOf(SkeletonVariableClass)) { RenameIndices.Add(InSegmentIndex); } }
162     Вызывает PropertyAccessEditor.ResolvePropertyAccess(OuterBlueprint->SkeletonGeneratedClass, BindingPair.Value.PropertyPath, ResolveArgs)
165     Перебор — for (const int32& RenameIndex : RenameIndices)
167       Записывает в BindingPair.Value.PropertyPath[RenameIndex] значение InNewVarName.ToString()
168       Записывает в BindingPair.Value.PathAsText значение PropertyAccessEditor.MakeTextPath(BindingPair.Value.PropertyPath, OuterBlueprint->SkeletonGeneratedClass)
```

<a id="sym-997291"></a>

## UAnimGraphNodeBinding_Base::HandleVariableRenamed::__anon9f5b98ee0102

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 154 · function

```
UAnimGraphNodeBinding_Base::HandleVariableRenamed::__anon9f5b98ee0102(int32 InSegmentIndex, FProperty* InProperty, int32 InStaticArrayIndex)
```

Лямбда AST · строки 154–160

```
153 Захват лямбды — [InOldVarName, SkeletonVariableClass, &RenameIndices]
155 Объявляет — UClass* OwnerClass = InProperty->GetOwnerClass();
156 Если (OwnerClass && InProperty->GetFName() == InOldVarName && OwnerClass->IsChildOf(SkeletonVariableClass))
158   Вызывает RenameIndices.Add(InSegmentIndex)
```

<a id="sym-997292"></a>

## UAnimGraphNodeBinding_Base::HandleFunctionRenamed

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 174 · function

```
void UAnimGraphNodeBinding_Base::HandleFunctionRenamed(UBlueprint * InBlueprint,UClass * InFunctionClass,UEdGraph * InGraph,const FName & InOldFuncName,const FName & InNewFuncName)
```

AST · строки 174–209

```
176 Объявляет — IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor");
178 Объявляет — UBlueprint* OuterBlueprint = GetTypedOuter<UBlueprint>();
180 Если (OuterBlueprint)
182   Объявляет — UClass* SkeletonFunctionClass = FBlueprintEditorUtils::GetMostUpToDateClass(InFunctionClass);
185   Перебор — for (auto& BindingPair : PropertyBindings)
187     Объявляет — TArray<int32> RenameIndices;
188     Объявляет — IPropertyAccessEditor::FResolvePropertyAccessArgs ResolveArgs;
189     Записывает в ResolveArgs.bUseMostUpToDateClasses значение true
190     Записывает в ResolveArgs.FunctionFunction значение [InOldFuncName, SkeletonFunctionClass, &RenameIndices](int32 InSegmentIndex, UFunction* InFunction, FProperty* InReturnProperty) { const UClass* OwnerSkeletonFunctionClass = FBlueprintEditorUtils::GetMostUpToDateClass(InFunction->GetOuterUClass()); if (OwnerSkeletonFunctionClass && InFunction->GetFName() == InOldFuncName && OwnerSkeletonFunctionClass->IsChildOf(SkeletonFunctionClass)) { RenameIndices.Add(InSegmentIndex); } }
199     Вызывает PropertyAccessEditor.ResolvePropertyAccess(OuterBlueprint->SkeletonGeneratedClass, BindingPair.Value.PropertyPath, ResolveArgs)
202     Перебор — for (const int32& RenameIndex : RenameIndices)
204       Записывает в BindingPair.Value.PropertyPath[RenameIndex] значение InNewFuncName.ToString()
205       Записывает в BindingPair.Value.PathAsText значение PropertyAccessEditor.MakeTextPath(BindingPair.Value.PropertyPath, OuterBlueprint->SkeletonGeneratedClass)
```

<a id="sym-997293"></a>

## UAnimGraphNodeBinding_Base::HandleFunctionRenamed::__anon9f5b98ee0202

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 191 · function

```
UAnimGraphNodeBinding_Base::HandleFunctionRenamed::__anon9f5b98ee0202(int32 InSegmentIndex, UFunction* InFunction, FProperty* InReturnProperty)
```

Лямбда AST · строки 191–197

```
190 Захват лямбды — [InOldFuncName, SkeletonFunctionClass, &RenameIndices]
192 Объявляет — const UClass* OwnerSkeletonFunctionClass = FBlueprintEditorUtils::GetMostUpToDateClass(InFunction->GetOuterUClass());
193 Если (OwnerSkeletonFunctionClass && InFunction->GetFName() == InOldFuncName && OwnerSkeletonFunctionClass->IsChildOf(SkeletonFunctionClass))
195   Вызывает RenameIndices.Add(InSegmentIndex)
```

<a id="sym-997294"></a>

## UAnimGraphNodeBinding_Base::ReplaceReferences

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 211 · function

```
void UAnimGraphNodeBinding_Base::ReplaceReferences(UBlueprint * InBlueprint,UBlueprint * InReplacementBlueprint,const FMemberReference & InSource,const FMemberReference & InReplacement)
```

AST · строки 211–250

```
213 Объявляет — IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor");
215 Объявляет — UBlueprint* OuterBlueprint = GetTypedOuter<UBlueprint>();
217 Если (OuterBlueprint)
219   Объявляет — UClass* SkeletonClass = InBlueprint->SkeletonGeneratedClass;
221   Объявляет — FMemberReference Source = InSource;
222   Объявляет — FProperty* SourceProperty = Source.ResolveMember<FProperty>(InBlueprint);
223   Объявляет — FMemberReference Replacement = InReplacement;
224   Объявляет — FProperty* ReplacementProperty = Replacement.ResolveMember<FProperty>(InReplacementBlueprint);
227   Перебор — for (auto& BindingPair : PropertyBindings)
229     Объявляет — TArray<int32> ReplaceIndices;
230     Объявляет — IPropertyAccessEditor::FResolvePropertyAccessArgs ResolveArgs;
231     Записывает в ResolveArgs.bUseMostUpToDateClasses значение true
232     Записывает в ResolveArgs.PropertyFunction значение [SourceProperty, &ReplaceIndices](int32 InSegmentIndex, FProperty* InProperty, int32 InStaticArrayIndex) { if (InProperty == SourceProperty) { ReplaceIndices.Add(InSegmentIndex); } }
240     Вызывает PropertyAccessEditor.ResolvePropertyAccess(GetTypedOuter<UBlueprint>()->SkeletonGeneratedClass, BindingPair.Value.PropertyPath, ResolveArgs)
243     Перебор — for (const int32& RenameIndex : ReplaceIndices)
245       Записывает в BindingPair.Value.PropertyPath[RenameIndex] значение ReplacementProperty->GetName()
246       Записывает в BindingPair.Value.PathAsText значение PropertyAccessEditor.MakeTextPath(BindingPair.Value.PropertyPath, OuterBlueprint->SkeletonGeneratedClass)
```

<a id="sym-997295"></a>

## UAnimGraphNodeBinding_Base::ReplaceReferences::__anon9f5b98ee0302

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 233 · function

```
UAnimGraphNodeBinding_Base::ReplaceReferences::__anon9f5b98ee0302(int32 InSegmentIndex, FProperty* InProperty, int32 InStaticArrayIndex)
```

Лямбда AST · строки 233–238

```
232 Захват лямбды — [SourceProperty, &ReplaceIndices]
234 Если (InProperty == SourceProperty)
236   Вызывает ReplaceIndices.Add(InSegmentIndex)
```

<a id="sym-997296"></a>

## UAnimGraphNodeBinding_Base::ReferencesVariable

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 252 · function

```
bool UAnimGraphNodeBinding_Base::ReferencesVariable(const FName & InVarName,const UStruct * InScope) const
```

AST · строки 252–296

```
254 Объявляет — IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor");
256 Объявляет — UBlueprint* OuterBlueprint = GetTypedOuter<UBlueprint>();
258 Если (OuterBlueprint)
260   Объявляет — const UClass* SkeletonVariableClass = FBlueprintEditorUtils::GetMostUpToDateClass(Cast<UClass>(InScope));
263   Перебор — for (const auto& BindingPair : PropertyBindings)
265     Объявляет — bool bReferencesVariable = false;
267     Объявляет — IPropertyAccessEditor::FResolvePropertyAccessArgs ResolveArgs;
268     Записывает в ResolveArgs.bUseMostUpToDateClasses значение true
269     Записывает в ResolveArgs.PropertyFunction значение [InVarName, SkeletonVariableClass, &bReferencesVariable](int32 InSegmentIndex, FProperty* InProperty, int32 InStaticArrayIndex) { if (SkeletonVariableClass) { const UClass* OwnerSkeletonVariableClass = FBlueprintEditorUtils::GetMostUpToDateClass(Cast<UClass>(InProperty->GetOwnerStruct())); if (OwnerSkeletonVariableClass && InProperty->GetFName() == InVarName && OwnerSkeletonVariableClass->IsChildOf(SkeletonVariableClass)) { bReferencesVariable = true; } } else if (InProperty->GetFName() == InVarName) { bReferencesVariable = true; } }
286     Вызывает PropertyAccessEditor.ResolvePropertyAccess(OuterBlueprint->SkeletonGeneratedClass, BindingPair.Value.PropertyPath, ResolveArgs)
288     Если (bReferencesVariable)
290       Возвращает true
295 Возвращает false
```

<a id="sym-997297"></a>

## UAnimGraphNodeBinding_Base::ReferencesVariable::__anon9f5b98ee0402

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 270 · function

```
UAnimGraphNodeBinding_Base::ReferencesVariable::__anon9f5b98ee0402(int32 InSegmentIndex, FProperty* InProperty, int32 InStaticArrayIndex)
```

Лямбда AST · строки 270–284

```
269 Захват лямбды — [InVarName, SkeletonVariableClass, &bReferencesVariable]
271 Если (SkeletonVariableClass)
273   Объявляет — const UClass* OwnerSkeletonVariableClass = FBlueprintEditorUtils::GetMostUpToDateClass(Cast<UClass>(InProperty->GetOwnerStruct()));
275   Если (OwnerSkeletonVariableClass && InProperty->GetFName() == InVarName && OwnerSkeletonVariableClass->IsChildOf(SkeletonVariableClass))
277     Записывает в bReferencesVariable значение true
280 Иначе
280   Если (InProperty->GetFName() == InVarName)
282     Записывает в bReferencesVariable значение true
```

<a id="sym-997298"></a>

## UAnimGraphNodeBinding_Base::ReferencesFunction

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 298 · function

```
bool UAnimGraphNodeBinding_Base::ReferencesFunction(const FName & InFunctionName,const UStruct * InScope) const
```

AST · строки 298–343

```
300 Объявляет — IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor");
302 Объявляет — UBlueprint* OuterBlueprint = GetTypedOuter<UBlueprint>();
304 Если (OuterBlueprint)
306   Объявляет — const UClass* SkeletonFunctionClass = FBlueprintEditorUtils::GetMostUpToDateClass(Cast<UClass>(InScope));
309   Перебор — for (const auto& BindingPair : PropertyBindings)
311     Объявляет — bool bReferencesFunction = false;
313     Объявляет — IPropertyAccessEditor::FResolvePropertyAccessArgs ResolveArgs;
314     Записывает в ResolveArgs.bUseMostUpToDateClasses значение true
315     Записывает в ResolveArgs.FunctionFunction значение [InFunctionName, SkeletonFunctionClass, &bReferencesFunction](int32 InSegmentIndex, UFunction* InFunction, FProperty* InProperty) { if (SkeletonFunctionClass) { const UClass* OwnerSkeletonFunctionClass = FBlueprintEditorUtils::GetMostUpToDateClass(InFunction->GetOuterUClass()); if (OwnerSkeletonFunctionClass && InFunction->GetFName() == InFunctionName && OwnerSkeletonFunctionClass->IsChildOf(SkeletonFunctionClass)) { bReferencesFunction = true; } } else if (InFunction->GetFName() == InFunctionName) { bReferencesFunction = true; } }
332     Вызывает PropertyAccessEditor.ResolvePropertyAccess(OuterBlueprint->SkeletonGeneratedClass, BindingPair.Value.PropertyPath, ResolveArgs)
334     Если (bReferencesFunction)
336       Возвращает true
342 Возвращает false
```

<a id="sym-997299"></a>

## UAnimGraphNodeBinding_Base::ReferencesFunction::__anon9f5b98ee0502

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 316 · function

```
UAnimGraphNodeBinding_Base::ReferencesFunction::__anon9f5b98ee0502(int32 InSegmentIndex, UFunction* InFunction, FProperty* InProperty)
```

Лямбда AST · строки 316–330

```
315 Захват лямбды — [InFunctionName, SkeletonFunctionClass, &bReferencesFunction]
317 Если (SkeletonFunctionClass)
319   Объявляет — const UClass* OwnerSkeletonFunctionClass = FBlueprintEditorUtils::GetMostUpToDateClass(InFunction->GetOuterUClass());
321   Если (OwnerSkeletonFunctionClass && InFunction->GetFName() == InFunctionName && OwnerSkeletonFunctionClass->IsChildOf(SkeletonFunctionClass))
323     Записывает в bReferencesFunction значение true
326 Иначе
326   Если (InFunction->GetFName() == InFunctionName)
328     Записывает в bReferencesFunction значение true
```

<a id="sym-997300"></a>

## UAnimGraphNodeBinding_Base::UpdateBindingNames

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 345 · function

```
void UAnimGraphNodeBinding_Base::UpdateBindingNames(TFunctionRef<FString (const FString & InOldName)> InModifierFunction)
```

AST · строки 345–371

```
347 Если (UAnimGraphNode_Base* Node = GetTypedOuter<UAnimGraphNode_Base>())
349   Объявляет — TMap<FName, FAnimGraphNodePropertyBinding> NewBindings;
351   Перебор — for (const TPair<FName, FAnimGraphNodePropertyBinding>& BindingPair : PropertyBindings)
353     Объявляет — FString BindingNameString = BindingPair.Key.ToString();
355     Объявляет — FString NewNameString = InModifierFunction(BindingNameString);
357     Если (NewNameString != BindingNameString)
359       Объявляет — FName NewName = *NewNameString;
360       Объявляет — FAnimGraphNodePropertyBinding NewBinding = BindingPair.Value;
361       Записывает в NewBinding.PropertyName значение NewName
362       Вызывает NewBindings.Add(NewName, NewBinding)
366   Если (NewBindings.Num() > 0)
368     Записывает в PropertyBindings значение NewBindings
```

<a id="sym-997301"></a>

## UAnimGraphNodeBinding_Base::ProcessDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 373 · function

```
void UAnimGraphNodeBinding_Base::ProcessDuringCompilation(IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 373–385

```
375 Если (UAnimGraphNode_Base* Node = GetTypedOuter<UAnimGraphNode_Base>())
377   Если (UAnimBlueprint* AnimBlueprint = Node->GetTypedOuter<UAnimBlueprint>())
379     Объявляет — UAnimBlueprintExtension_Base* Extension = UAnimBlueprintExtension::GetExtension<UAnimBlueprintExtension_Base>(AnimBlueprint);
382     Вызывает Extension->ProcessNonPosePins(Node, InCompilationContext, OutCompiledData, UAnimBlueprintExtension_Base::EPinProcessingFlags::All)
```

<a id="sym-997302"></a>

## UAnimGraphNodeBinding_Base::MakePropertyBindingWidget

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 389 · function

```
TSharedRef<SWidget> UAnimGraphNodeBinding_Base::MakePropertyBindingWidget(const UAnimGraphNode_Base::FAnimPropertyBindingWidgetArgs & InArgs)
```

AST · строки 389–1233

```
391 Объявляет — UAnimGraphNode_Base* FirstAnimGraphNode = InArgs.Nodes[0];
392 Объявляет — const bool bMultiSelect = InArgs.Nodes.Num() > 1;
394 Если (FirstAnimGraphNode->HasValidBlueprint() && IModularFeatures::Get().IsModularFeatureAvailable("PropertyAccessEditor"))
396   Объявляет — UBlueprint* Blueprint = FirstAnimGraphNode->GetAnimBlueprint();
398   Объявляет — int32 PinArrayIndex = InArgs.PinName.GetNumber() - 1;
399   Объявляет — const bool bIsArrayOrArrayElement = InArgs.PinProperty->IsA<FArrayProperty>();
400   Объявляет — const bool bIsArrayElement = bIsArrayOrArrayElement && PinArrayIndex != INDEX_NONE && InArgs.bPropertyIsOnFNode;
401   Объявляет — const bool bIsArray = bIsArrayOrArrayElement && PinArrayIndex == INDEX_NONE && InArgs.bPropertyIsOnFNode;
403   Объявляет — FProperty* PropertyToBindTo = bIsArrayElement ? CastField<FArrayProperty>(InArgs.PinProperty)->Inner : InArgs.PinProperty;
406   Объявляет — TFieldPath<FProperty> BindingPropertyPath(PropertyToBindTo);
407   Объявляет — TFieldPath<FProperty> PinPropertyPath(InArgs.PinProperty);
409   Объявляет — auto OnCanBindProperty = [BindingPropertyPath](FProperty* InProperty, TConstArrayView<FBindingChainElement> InBindingChain) { // Note: We support type promotion here IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor"); FProperty* BindingProperty = BindingPropertyPath.Get(); return BindingProperty && PropertyAccessEditor.GetPropertyCompatibility(InProperty, BindingProperty) != EPropertyAccessCompatibility::Incompatible; };
417   Объявляет — auto OnCanBindFunction = [BindingPropertyPath](UFunction* InFunction) { IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor"); FProperty* BindingProperty = BindingPropertyPath.Get(); // Note: We support type promotion here return InFunction->NumParms == 1 && BindingProperty != nullptr && PropertyAccessEditor.GetPropertyCompatibility(InFunction->GetReturnProperty(), BindingProperty) != EPropertyAccessCompatibility::Incompatible && InFunction->HasAnyFunctionFlags(FUNC_BlueprintPure); };
428   Объявляет — auto OnAddBinding = [InArgs, Blueprint, BindingPropertyPath, PinPropertyPath, bIsArrayElement, bIsArray](FName InPropertyName, const TArray<FBindingChainElement>& InBindingChain) { const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>(); IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor"); for(UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes) { if(UAnimGraphNodeBinding_Base* Binding = Cast<UAnimGraphNodeBinding_Base>(AnimGraphNode->GetMutableBinding())) { Binding->Modify(); // Reset to default so that references are not preserved FProperty* BindingProperty = BindingPropertyPath.Get(); if(BindingProperty && BindingProperty->GetOwner<UStruct>() && AnimGraphNode->GetFNodeType()->IsChildOf(BindingProperty->GetOwner<UStruct>()) && BindingProperty->IsA<FObjectPropertyBase>()) { void* PropertyAddress = BindingProperty->ContainerPtrToValuePtr<void>(AnimGraphNode->GetFNode()); BindingProperty->InitializeValue(PropertyAddress); } // Pins are exposed if we have a binding or not - and after running this we do. InArgs.OnSetPinVisibility.ExecuteIfBound(AnimGraphNode, true, InArgs.OptionalPinIndex); // Need to break all pin links now we have a binding if(UEdGraphPin* Pin = AnimGraphNode->FindPin(InArgs.PinName)) { Pin->BreakAllPinLinks(); } if(bIsArray) { // Remove bindings for array elements if this is an array FName ComparisonName(InArgs.BindingName, 0); for(auto Iter = Binding->PropertyBindings.CreateIterator(); Iter; ++Iter) { if(ComparisonName == FName(Iter.Key(), 0)) { Iter.RemoveCurrent(); } } } else if(bIsArrayElement) { // If we are an array element, remove only whole-array bindings FName ComparisonName(InArgs.BindingName, 0); for(auto Iter = Binding->PropertyBindings.CreateIterator(); Iter; ++Iter) { if(ComparisonName == Iter.Key()) { Iter.RemoveCurrent(); } } } const FFieldVariant& LeafField = InBindingChain.Last().Field; FProperty* PinProperty = PinPropertyPath.Get(); if(PinProperty && BindingProperty) { FAnimGraphNodePropertyBinding PropertyBinding; PropertyBinding.PropertyName = InArgs.BindingName; if(bIsArrayElement) { // Pull array index from the pin's FName if this is an array property PropertyBinding.ArrayIndex = InArgs.PinName.GetNumber() - 1; } PropertyAccessEditor.MakeStringPath(InBindingChain, PropertyBinding.PropertyPath); PropertyBinding.PathAsText = PropertyAccessEditor.MakeTextPath(PropertyBinding.PropertyPath, Blueprint->SkeletonGeneratedClass); PropertyBinding.Type = LeafField.IsA<UFunction>() ? EAnimGraphNodePropertyBindingType::Function : EAnimGraphNodePropertyBindingType::Property; PropertyBinding.bIsBound = true; RecalculateBindingType(AnimGraphNode, PropertyBinding); Binding->PropertyBindings.Add(InArgs.BindingName, PropertyBinding); } } AnimGraphNode->ReconstructNode(); } FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint); };
509   Объявляет — auto OnRemoveBinding = [InArgs, Blueprint](FName InPropertyName) { for(UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes) { if (UAnimGraphNodeBinding_Base* Binding = Cast<UAnimGraphNodeBinding_Base>(AnimGraphNode->GetMutableBinding())) { Binding->Modify(); Binding->PropertyBindings.Remove(InArgs.BindingName); } } FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint); };
523   Объявляет — auto CanRemoveBinding = [InArgs](FName InPropertyName) { for(UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes) { if(const UAnimGraphNodeBinding_Base* Binding = Cast<UAnimGraphNodeBinding_Base>(AnimGraphNode->GetBinding())) { if(Binding->PropertyBindings.Contains(InArgs.BindingName)) { return true; } } } return false; };
539   Операция — enum class ECurrentValueType : int32 { None, Pin, Binding, Dynamic, MultipleValues, }
548   Объявляет — auto CurrentBindingText = [InArgs]() { ECurrentValueType CurrentValueType = ECurrentValueType::None; const FText MultipleValues = LOCTEXT("MultipleValuesLabel", "Multiple Values"); const FText Bind = LOCTEXT("BindLabel", "Bind"); const FText ExposedAsPin = LOCTEXT("ExposedAsPinLabel", "Pin"); const FText Dynamic = LOCTEXT("DynamicLabel", "Dynamic"); FText CurrentValue = Bind; auto SetAssignValue = [&CurrentValueType, &CurrentValue, &MultipleValues](const FText& InValue, ECurrentValueType InType) { if(CurrentValueType != ECurrentValueType::MultipleValues) { if(CurrentValueType == ECurrentValueType::None) { CurrentValueType = InType; CurrentValue = InValue; } else if(CurrentValueType == InType) { if(!CurrentValue.EqualTo(InValue)) { CurrentValueType = ECurrentValueType::MultipleValues; CurrentValue = MultipleValues; } } else { CurrentValueType = ECurrentValueType::MultipleValues; CurrentValue = MultipleValues; } } }; const FName ComparisonName = FName(InArgs.PinName, 0); for(UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes) { if(const UAnimGraphNodeBinding_Base* Binding = Cast<UAnimGraphNodeBinding_Base>(AnimGraphNode->GetBinding())) { if(const FAnimGraphNodePropertyBinding* BindingPtr = Binding->PropertyBindings.Find(InArgs.BindingName)) { SetAssignValue(BindingPtr->PathAsText, ECurrentValueType::Binding); } else if(AnimGraphNode->AlwaysDynamicProperties.Find(ComparisonName)) { SetAssignValue(Dynamic, ECurrentValueType::Dynamic); } else { TArrayView<FOptionalPinFromProperty> OptionalPins; InArgs.OnGetOptionalPins.ExecuteIfBound(AnimGraphNode, OptionalPins); if(OptionalPins.IsValidIndex(InArgs.OptionalPinIndex) && OptionalPins[InArgs.OptionalPinIndex].bShowPin) { SetAssignValue(InArgs.bOnGraphNode ? Bind : ExposedAsPin, ECurrentValueType::Pin); } else { SetAssignValue(Bind, ECurrentValueType::None); } } } } return CurrentValue; };
616   Объявляет — auto CurrentBindingToolTipText = [InArgs]() { ECurrentValueType CurrentValueType = ECurrentValueType::None; const FText MultipleValues = LOCTEXT("MultipleValuesToolTip", "Bindings Have Multiple Values"); const FText ExposedAsPin = LOCTEXT("ExposedAsPinToolTip", "Exposed As a Pin on the Node"); const FText BindValue = LOCTEXT("BindValueToolTip", "Bind This Value"); const FText DynamicValue = LOCTEXT("DynamicValueToolTip", "Dynamic value that can be set externally"); FText CurrentValue; auto SetAssignValue = [&CurrentValueType, &CurrentValue, &MultipleValues](const FText& InValue, ECurrentValueType InType) { if(CurrentValueType != ECurrentValueType::MultipleValues) { if(CurrentValueType == ECurrentValueType::None) { CurrentValueType = InType; CurrentValue = InValue; } else if(CurrentValueType == InType) { if(!CurrentValue.EqualTo(InValue)) { CurrentValueType = ECurrentValueType::MultipleValues; CurrentValue = MultipleValues; } } else { CurrentValueType = ECurrentValueType::MultipleValues; CurrentValue = MultipleValues; } } }; const FName ComparisonName = FName(InArgs.PinName, 0); for(UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes) { if(const UAnimGraphNodeBinding_Base* Binding = Cast<UAnimGraphNodeBinding_Base>(AnimGraphNode->GetBinding())) { if(const FAnimGraphNodePropertyBinding* BindingPtr = Binding->PropertyBindings.Find(InArgs.BindingName)) { if(BindingPtr->PathAsText.IsEmpty()) { SetAssignValue(BindValue, ECurrentValueType::Binding); } else { IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor"); const FText UnderlyingPath = PropertyAccessEditor.MakeTextPath(BindingPtr->PropertyPath); const FText& CompilationContext = BindingPtr->CompiledContext; const FText& CompilationContextDesc = BindingPtr->CompiledContextDesc; if(CompilationContext.IsEmpty() && CompilationContextDesc.IsEmpty()) { SetAssignValue(FText::Format(LOCTEXT("BindingToolTipFormat", "Pin is bound to property '{0}'\nNative: {1}"), BindingPtr->PathAsText, UnderlyingPath), ECurrentValueType::Binding); } else { SetAssignValue(FText::Format(LOCTEXT("BindingToolTipFormatWithDesc", "Pin is bound to property '{0}'\nNative: {1}\n{2}\n{2}"), BindingPtr->PathAsText, UnderlyingPath, CompilationContext, CompilationContextDesc), ECurrentValueType::Binding); } } } else if(AnimGraphNode->AlwaysDynamicProperties.Find(ComparisonName)) { SetAssignValue(DynamicValue, ECurrentValueType::Dynamic); } else { TArrayView<FOptionalPinFromProperty> OptionalPins; InArgs.OnGetOptionalPins.ExecuteIfBound(AnimGraphNode, OptionalPins); if(OptionalPins.IsValidIndex(InArgs.OptionalPinIndex) && OptionalPins[InArgs.OptionalPinIndex].bShowPin) { SetAssignValue(InArgs.bOnGraphNode ? BindValue : ExposedAsPin, ECurrentValueType::Pin); } else { SetAssignValue(BindValue, ECurrentValueType::None); } } } } return CurrentValue; };
702   Объявляет — auto CurrentBindingImage = [InArgs, BindingPropertyPath]() -> const FSlateBrush* { static FName PropertyIcon(TEXT("Kismet.VariableList.TypeIcon")); static FName FunctionIcon(TEXT("GraphEditor.Function_16x")); EAnimGraphNodePropertyBindingType BindingType = EAnimGraphNodePropertyBindingType::None; for(UObject* OuterObject : InArgs.Nodes) { if(UAnimGraphNode_Base* AnimGraphNode = Cast<UAnimGraphNode_Base>(OuterObject)) { if(const UAnimGraphNodeBinding_Base* Binding = Cast<UAnimGraphNodeBinding_Base>(AnimGraphNode->GetBinding())) { TArrayView<FOptionalPinFromProperty> OptionalPins; InArgs.OnGetOptionalPins.ExecuteIfBound(AnimGraphNode, OptionalPins); if(OptionalPins.IsValidIndex(InArgs.OptionalPinIndex) && OptionalPins[InArgs.OptionalPinIndex].bShowPin) { BindingType = EAnimGraphNodePropertyBindingType::None; break; } else if(const FAnimGraphNodePropertyBinding* BindingPtr = Binding->PropertyBindings.Find(InArgs.BindingName)) { if(BindingType == EAnimGraphNodePropertyBindingType::None) { BindingType = BindingPtr->Type; } else if(BindingType != BindingPtr->Type) { BindingType = EAnimGraphNodePropertyBindingType::None; break; } } else if(BindingType != EAnimGraphNodePropertyBindingType::None) { BindingType = EAnimGraphNodePropertyBindingType::None; break; } } } } if (BindingType == EAnimGraphNodePropertyBindingType::Function) { return FAppStyle::GetBrush(FunctionIcon); } else { const UAnimationGraphSchema* AnimationGraphSchema = GetDefault<UAnimationGraphSchema>(); FProperty* BindingProperty = BindingPropertyPath.Get(); FEdGraphPinType PinType; if(BindingProperty != nullptr && AnimationGraphSchema->ConvertPropertyToPinType(BindingProperty, PinType)) { return FBlueprintEditorUtils::GetIconFromPin(PinType, false); } else { return FAppStyle::GetBrush(PropertyIcon); } } };
762   Объявляет — auto CurrentBindingColor = [InArgs, BindingPropertyPath]() -> FLinearColor { const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>(); FLinearColor BindingColor = FLinearColor::Gray; FProperty* BindingProperty = BindingPropertyPath.Get(); FEdGraphPinType PinType; if(BindingProperty != nullptr && Schema->ConvertPropertyToPinType(BindingProperty, PinType)) { BindingColor = Schema->GetPinTypeColor(PinType); enum class EPromotionState { NotChecked, NotPromoted, Promoted, } Promotion = EPromotionState::NotChecked; for(UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes) { if(const UAnimGraphNodeBinding_Base* Binding = Cast<UAnimGraphNodeBinding_Base>(AnimGraphNode->GetBinding())) { TArrayView<FOptionalPinFromProperty> OptionalPins; InArgs.OnGetOptionalPins.ExecuteIfBound(AnimGraphNode, OptionalPins); if(const FAnimGraphNodePropertyBinding* BindingPtr = Binding->PropertyBindings.Find(InArgs.BindingName)) { if(Promotion == EPromotionState::NotChecked) { if(BindingPtr->bIsPromotion) { Promotion = EPromotionState::Promoted; BindingColor = Schema->GetPinTypeColor(BindingPtr->PromotedPinType); } else { Promotion = EPromotionState::NotPromoted; } } else { EPromotionState NewPromotion = BindingPtr->bIsPromotion ? EPromotionState::Promoted : EPromotionState::NotPromoted; if(Promotion != NewPromotion) { BindingColor = FLinearColor::Gray; break; } } } else if(OptionalPins.IsValidIndex(InArgs.OptionalPinIndex) && OptionalPins[InArgs.OptionalPinIndex].bShowPin) { if(Promotion == EPromotionState::NotChecked) { Promotion = EPromotionState::NotPromoted; } else if(Promotion == EPromotionState::Promoted) { BindingColor = FLinearColor::Gray; break; } } } } } return BindingColor; };
830   Объявляет — auto AddMenuExtension = [InArgs, Blueprint, BindingPropertyPath, PinPropertyPath](FMenuBuilder& InMenuBuilder) { InMenuBuilder.BeginSection("Pins", LOCTEXT("Pin", "Pin")); { auto ExposeAsPin = [InArgs, Blueprint]() { bool bHasBinding = false; for(UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes) { if(AnimGraphNode->HasBinding(InArgs.BindingName)) { bHasBinding = true; break; } } { FScopedTransaction Transaction(LOCTEXT("PinExposure", "Pin Exposure")); // Switching from non-pin to pin, remove any bindings for(UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes) { if(UAnimGraphNodeBinding_Base* Binding = Cast<UAnimGraphNodeBinding_Base>(AnimGraphNode->GetMutableBinding())) { Binding->Modify(); AnimGraphNode->Modify(); TArrayView<FOptionalPinFromProperty> OptionalPins; InArgs.OnGetOptionalPins.ExecuteIfBound(AnimGraphNode, OptionalPins); const bool bVisible = OptionalPins.IsValidIndex(InArgs.OptionalPinIndex) && OptionalPins[InArgs.OptionalPinIndex].bShowPin; InArgs.OnSetPinVisibility.ExecuteIfBound(AnimGraphNode, !bVisible || bHasBinding, InArgs.OptionalPinIndex); // Remove all bindings that match the property, array or array elements const FName ComparisonName = FName(InArgs.BindingName, 0); for(auto It = Binding->PropertyBindings.CreateIterator(); It; ++It) { if(ComparisonName == FName(It.Key(), 0)) { It.RemoveCurrent(); } } } } FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint); } }; auto GetExposedAsPinCheckState = [InArgs]() { bool bPinShown = false; bool bHasBinding = false; for(UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes) { if(AnimGraphNode->HasBinding(InArgs.BindingName)) { bHasBinding = true; break; } TArrayView<FOptionalPinFromProperty> OptionalPins; InArgs.OnGetOptionalPins.ExecuteIfBound(AnimGraphNode, OptionalPins); bPinShown |= OptionalPins.IsValidIndex(InArgs.OptionalPinIndex) && OptionalPins[InArgs.OptionalPinIndex].bShowPin; } // Pins are exposed if we have a binding or not, so treat as unchecked only if we have // no binding return bPinShown && !bHasBinding ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }; InMenuBuilder.AddMenuEntry( LOCTEXT("ExposeAsPin", "Expose As Pin"), LOCTEXT("ExposeAsPinTooltip", "Show/hide this property as a pin on the node"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.PinIcon"), FUIAction( FExecuteAction::CreateLambda(ExposeAsPin), FCanExecuteAction(), FGetActionCheckState::CreateLambda(GetExposedAsPinCheckState) ), NAME_None, EUserInterfaceActionType::Check ); if(InArgs.bPropertyIsOnFNode) { auto MakeDynamic = [InArgs, Blueprint]() { // Comparison without name index to deal with arrays const FName ComparisonName = FName(InArgs.PinName, 0); bool bIsAlwaysDynamic = false; for(UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes) { if(AnimGraphNode->AlwaysDynamicProperties.Contains(ComparisonName)) { bIsAlwaysDynamic = true; break; } } { FScopedTransaction Transaction(LOCTEXT("AlwaysDynamic", "Always Dynamic")); for(UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes) { AnimGraphNode->Modify(); if(bIsAlwaysDynamic) { AnimGraphNode->AlwaysDynamicProperties.Remove(ComparisonName); } else { AnimGraphNode->AlwaysDynamicProperties.Add(ComparisonName); } } FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint); } }; auto GetDynamicCheckState = [InArgs]() { // Comparison without name index to deal with arrays const FName ComparisonName = FName(InArgs.PinName, 0); bool bIsAlwaysDynamic = false; for(UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes) { for(const FName& AlwaysDynamicPropertyName : AnimGraphNode->AlwaysDynamicProperties) { if(ComparisonName == FName(AlwaysDynamicPropertyName, 0)) { bIsAlwaysDynamic = true; break; } } } return bIsAlwaysDynamic ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }; InMenuBuilder.AddMenuEntry( LOCTEXT("DynamicValue", "Dynamic Value"), LOCTEXT("DynamicValueTooltip", "Flag this value as dynamic. This way it can be set from functions even when not exposed as a pin."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda(MakeDynamic), FCanExecuteAction(), FGetActionCheckState::CreateLambda(GetDynamicCheckState) ), NAME_None, EUserInterfaceActionType::Check ); // Only Update When Active flag. { auto ToggleOnlyUpdateWhenActive = [InArgs, Blueprint]() { // by default, the new desired value is true... bool bNewOnlyUpdateWhenActive = true; for(const UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes) { if (const UAnimGraphNodeBinding_Base* GraphNodeBinding = Cast<const UAnimGraphNodeBinding_Base>(AnimGraphNode->GetBinding())) { if (const FAnimGraphNodePropertyBinding* PropertyBinding = GraphNodeBinding->PropertyBindings.Find(InArgs.BindingName)) { //... unless any currently selected nodes already have it enabled. Set all to false to respect multiple values behavior in blueprints. if (PropertyBinding->bOnlyUpdateWhenActive == true) { bNewOnlyUpdateWhenActive = false; break; } } } } FScopedTransaction Transaction(LOCTEXT("ToggleOnlyUpdateWhenActive", "Toggle Only Update When Active")); for(UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes) { AnimGraphNode->Modify(); if (UAnimGraphNodeBinding_Base* GraphNodeBinding = Cast<UAnimGraphNodeBinding_Base>(AnimGraphNode->GetMutableBinding())) { if (FAnimGraphNodePropertyBinding* PropertyBinding = GraphNodeBinding->PropertyBindings.Find(InArgs.BindingName)) { PropertyBinding->bOnlyUpdateWhenActive = bNewOnlyUpdateWhenActive; } } } FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint); }; auto GetOnlyUpdateWhenActiveState = [InArgs]() { ECheckBoxState OutCheckboxState = ECheckBoxState::Unchecked; for(const UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes) { if (const UAnimGraphNodeBinding_Base* GraphNodeBinding = Cast<const UAnimGraphNodeBinding_Base>(AnimGraphNode->GetBinding())) { if (const FAnimGraphNodePropertyBinding* PropertyBinding = GraphNodeBinding->PropertyBindings.Find(InArgs.BindingName)) { if (PropertyBinding->bOnlyUpdateWhenActive == true) { // If any selected node has the option enabled, add a check mark. // @todo: Ideally for multiple values, we'd use a different icon, but that's not what the other settings do. OutCheckboxState = ECheckBoxState::Checked; break; } } } } return OutCheckboxState; }; auto CanToggleUpdateWhenActiveState = [InArgs]() { for(const UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes) { if (const UAnimGraphNodeBinding_Base* GraphNodeBinding = Cast<const UAnimGraphNodeBinding_Base>(AnimGraphNode->GetBinding())) { // If any selected node doesn't have a binding object, disable this option. // We only support this feature through property access bindings on the node. if (GraphNodeBinding->PropertyBindings.Find(InArgs.BindingName) == nullptr) { return false; } } } return true; }; InMenuBuilder.AddMenuEntry( LOCTEXT("OnlyUpdateWhenActive", "Only Update When Active"), LOCTEXT("OnlyUpdateWhenActiveTooltip", "Only update this property when the node is in an active graph branch (not blending out). To enable this, the property must be bound through property access."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda(ToggleOnlyUpdateWhenActive), FCanExecuteAction::CreateLambda(CanToggleUpdateWhenActiveState), FGetActionCheckState::CreateLambda(GetOnlyUpdateWhenActiveState) ), NAME_None, EUserInterfaceActionType::Check ); } } } InMenuBuilder.EndSection(); };
1083   Объявляет — FPropertyBindingWidgetArgs Args;
1084   Записывает в Args.Property значение PropertyToBindTo
1085   Записывает в Args.OnCanBindPropertyWithBindingChain значение FOnCanBindPropertyWithBindingChain::CreateLambda(OnCanBindProperty)
1086   Записывает в Args.OnCanBindFunction значение FOnCanBindFunction::CreateLambda(OnCanBindFunction)
1087   Записывает в Args.OnCanBindToClass значение FOnCanBindToClass::CreateLambda([](UClass* InClass){ return true; })
1088   Записывает в Args.OnAddBinding значение FOnAddBinding::CreateLambda(OnAddBinding)
1089   Записывает в Args.OnRemoveBinding значение FOnRemoveBinding::CreateLambda(OnRemoveBinding)
1090   Записывает в Args.OnCanRemoveBinding значение FOnCanRemoveBinding::CreateLambda(CanRemoveBinding)
1091   Записывает в Args.CurrentBindingText значение MakeAttributeLambda(CurrentBindingText)
1092   Записывает в Args.CurrentBindingToolTipText значение MakeAttributeLambda(CurrentBindingToolTipText)
1093   Записывает в Args.CurrentBindingImage значение MakeAttributeLambda(CurrentBindingImage)
1094   Записывает в Args.CurrentBindingColor значение MakeAttributeLambda(CurrentBindingColor)
1095   Записывает в Args.MenuExtender значение MakeShared<FExtender>()
1096   Вызывает Args.MenuExtender->AddMenuExtension("BindingActions", EExtensionHook::Before, nullptr, FMenuExtensionDelegate::CreateLambda(AddMenuExtension))
1097   Если (InArgs.MenuExtender.IsValid())
1099     Записывает в Args.MenuExtender значение FExtender::Combine( { Args.MenuExtender, InArgs.MenuExtender } )
1102   Объявляет — IPropertyAccessBlueprintBinding::FContext BindingContext;
1103   Записывает в BindingContext.Blueprint значение FBlueprintEditorUtils::FindBlueprintForNode(FirstAnimGraphNode)
1104   Записывает в BindingContext.Graph значение FirstAnimGraphNode->GetGraph()
1105   Записывает в BindingContext.Node значение FirstAnimGraphNode
1106   Записывает в BindingContext.Pin значение FirstAnimGraphNode->FindPin(InArgs.PinName)
1108   Объявляет — auto OnSetPropertyAccessContextId = [InArgs, Blueprint](const FName& InContextId) { for(UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes) { UAnimGraphNodeBinding_Base* Binding = CastChecked<UAnimGraphNodeBinding_Base>(AnimGraphNode->GetMutableBinding()); if(FAnimGraphNodePropertyBinding* PropertyBinding = Binding->PropertyBindings.Find(InArgs.BindingName)) { Binding->Modify(); PropertyBinding->ContextId = InContextId; } } FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint); };
1123   Объявляет — auto OnCanSetPropertyAccessContextId = [InArgs, FirstAnimGraphNode](const FName& InContextId) { const UAnimGraphNodeBinding_Base* Binding = CastChecked<UAnimGraphNodeBinding_Base>(FirstAnimGraphNode->GetBinding()); return Binding->PropertyBindings.Find(InArgs.BindingName) != nullptr; };
1129   Объявляет — auto OnGetPropertyAccessContextId = [InArgs]() -> FName { FName CurrentContext = NAME_None; for(UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes) { const UAnimGraphNodeBinding_Base* Binding = CastChecked<UAnimGraphNodeBinding_Base>(AnimGraphNode->GetBinding()); if(const FAnimGraphNodePropertyBinding* PropertyBinding = Binding->PropertyBindings.Find(InArgs.BindingName)) { if(CurrentContext != NAME_None && CurrentContext != PropertyBinding->ContextId) { return NAME_None; } else { CurrentContext = PropertyBinding->ContextId; } } } return CurrentContext; };
1151   Объявляет — IPropertyAccessBlueprintBinding::FBindingMenuArgs MenuArgs;
1152   Записывает в MenuArgs.OnSetPropertyAccessContextId значение FOnSetPropertyAccessContextId::CreateLambda(OnSetPropertyAccessContextId)
1153   Записывает в MenuArgs.OnCanSetPropertyAccessContextId значение FOnCanSetPropertyAccessContextId::CreateLambda(OnCanSetPropertyAccessContextId)
1154   Записывает в MenuArgs.OnGetPropertyAccessContextId значение FOnGetPropertyAccessContextId::CreateLambda(OnGetPropertyAccessContextId)
1157   Объявляет — TArray<TSharedPtr<FExtender>> Extenders( { Args.MenuExtender } );
1158   Перебор — for(IPropertyAccessBlueprintBinding* Binding : IModularFeatures::Get().GetModularFeatureImplementations<IPropertyAccessBlueprintBinding>("PropertyAccessBlueprintBinding"))
1160     Объявляет — TSharedPtr<FExtender> BindingExtender = Binding->MakeBindingMenuExtender(BindingContext, MenuArgs);
1161     Если (BindingExtender)
1163       Вызывает Extenders.Add(BindingExtender)
1167   Если (Extenders.Num() > 0)
1169     Записывает в Args.MenuExtender значение FExtender::Combine(Extenders)
1172   Записывает в Args.bAllowNewBindings значение false
1173   Записывает в Args.bAllowArrayElementBindings значение !bIsArray
1174   Записывает в Args.bAllowUObjectFunctions значение !bIsArray
1175   Записывает в Args.bAllowStructFunctions значение !bIsArray
1177   Объявляет — IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor");
1179   Объявляет — const FTextBlockStyle& TextBlockStyle = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("PropertyAccess.CompiledContext.Text");
1181   Возвращает SNew(SBox) .MaxDesiredWidth(200.0f) [ SNew(SOverlay) +SOverlay::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) [ SNew(SBorder) .Padding(FMargin(1.0f, 3.0f, 1.0f, 1.0f)) .Visibility(InArgs.bOnGraphNode ? EVisibility::Visible : EVisibility::Collapsed) .BorderImage(FAppStyle::GetBrush("PropertyAccess.CompiledContext.Border")) .RenderTransform_Lambda([InArgs, FirstAnimGraphNode, &TextBlockStyle]() { const UAnimGraphNodeBinding_Base* Binding = CastChecked<UAnimGraphNodeBinding_Base>(FirstAnimGraphNode->GetBinding()); const FAnimGraphNodePropertyBinding* PropertyBindingPtr = Binding->PropertyBindings.Find(InArgs.BindingName); FVector2D TextSize(0.0f, 0.0f); if(PropertyBindingPtr) { const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService(); TextSize = FontMeasureService->Measure(PropertyBindingPtr->CompiledContext, TextBlockStyle.Font); } return FSlateRenderTransform(FVector2D(0.0f, TextSize.Y - 1.0f)); }) [ SNew(STextBlock) .TextStyle(&TextBlockStyle) .Visibility_Lambda([InArgs, FirstAnimGraphNode, bMultiSelect]() { const UAnimGraphNodeBinding_Base* Binding = CastChecked<UAnimGraphNodeBinding_Base>(FirstAnimGraphNode->GetBinding()); const FAnimGraphNodePropertyBinding* PropertyBindingPtr = Binding->PropertyBindings.Find(InArgs.BindingName); return bMultiSelect || PropertyBindingPtr == nullptr || PropertyBindingPtr->CompiledContext.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible; }) .Text_Lambda([InArgs, FirstAnimGraphNode]() { const UAnimGraphNodeBinding_Base* Binding = CastChecked<UAnimGraphNodeBinding_Base>(FirstAnimGraphNode->GetBinding()); const FAnimGraphNodePropertyBinding* PropertyBindingPtr = Binding->PropertyBindings.Find(InArgs.BindingName); return PropertyBindingPtr != nullptr ? PropertyBindingPtr->CompiledContext : FText::GetEmpty(); }) ] ] +SOverlay::Slot() [ PropertyAccessEditor.MakePropertyBindingWidget(Blueprint, Args) ] ]
1229 Иначе
1231   Возвращает SNew(SSpacer)
```

<a id="sym-997303"></a>

## UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee0602

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 410 · function

```
UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee0602(FProperty* InProperty, TConstArrayView<FBindingChainElement> InBindingChain)
```

Лямбда AST · строки 410–415

```
409 Захват лямбды — [BindingPropertyPath]
412 Объявляет — IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor");
413 Объявляет — FProperty* BindingProperty = BindingPropertyPath.Get();
414 Возвращает BindingProperty && PropertyAccessEditor.GetPropertyCompatibility(InProperty, BindingProperty) != EPropertyAccessCompatibility::Incompatible
```

<a id="sym-997304"></a>

## UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee0702

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 418 · function

```
UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee0702(UFunction* InFunction)
```

Лямбда AST · строки 418–426

```
417 Захват лямбды — [BindingPropertyPath]
419 Объявляет — IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor");
420 Объявляет — FProperty* BindingProperty = BindingPropertyPath.Get();
423 Возвращает InFunction->NumParms == 1 && BindingProperty != nullptr && PropertyAccessEditor.GetPropertyCompatibility(InFunction->GetReturnProperty(), BindingProperty) != EPropertyAccessCompatibility::Incompatible && InFunction->HasAnyFunctionFlags(FUNC_BlueprintPure)
```

<a id="sym-997305"></a>

## UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee0802

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 429 · function

```
UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee0802(FName InPropertyName, const TArray<FBindingChainElement>& InBindingChain)
```

Лямбда AST · строки 429–507

```
428 Захват лямбды — [InArgs, Blueprint, BindingPropertyPath, PinPropertyPath, bIsArrayElement, bIsArray]
430 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
431 Объявляет — IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor");
433 Перебор — for(UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes)
435   Если (UAnimGraphNodeBinding_Base* Binding = Cast<UAnimGraphNodeBinding_Base>(AnimGraphNode->GetMutableBinding()))
437     Вызывает Binding->Modify()
440     Объявляет — FProperty* BindingProperty = BindingPropertyPath.Get();
441     Если (BindingProperty && BindingProperty->GetOwner<UStruct>() && AnimGraphNode->GetFNodeType()->IsChildOf(BindingProperty->GetOwner<UStruct>()) && BindingProperty->IsA<FObjectPropertyBase>())
443       Объявляет — void* PropertyAddress = BindingProperty->ContainerPtrToValuePtr<void>(AnimGraphNode->GetFNode());
444       Вызывает BindingProperty->InitializeValue(PropertyAddress)
448     Вызывает InArgs.OnSetPinVisibility.ExecuteIfBound(AnimGraphNode, true, InArgs.OptionalPinIndex)
451     Если (UEdGraphPin* Pin = AnimGraphNode->FindPin(InArgs.PinName))
453       Вызывает Pin->BreakAllPinLinks()
456     Если (bIsArray)
459       Объявляет — FName ComparisonName(InArgs.BindingName, 0);
460       Цикл — for(auto Iter = Binding->PropertyBindings.CreateIterator(); Iter; ++Iter)
462         Если (ComparisonName == FName(Iter.Key(), 0))
464           Вызывает Iter.RemoveCurrent()
468     Иначе
468       Если (bIsArrayElement)
471         Объявляет — FName ComparisonName(InArgs.BindingName, 0);
472         Цикл — for(auto Iter = Binding->PropertyBindings.CreateIterator(); Iter; ++Iter)
474           Если (ComparisonName == Iter.Key())
476             Вызывает Iter.RemoveCurrent()
481     Объявляет — const FFieldVariant& LeafField = InBindingChain.Last().Field;
483     Объявляет — FProperty* PinProperty = PinPropertyPath.Get();
484     Если (PinProperty && BindingProperty)
486       Объявляет — FAnimGraphNodePropertyBinding PropertyBinding;
487       Записывает в PropertyBinding.PropertyName значение InArgs.BindingName
488       Если (bIsArrayElement)
491         Записывает в PropertyBinding.ArrayIndex значение InArgs.PinName.GetNumber() - 1
493       Вызывает PropertyAccessEditor.MakeStringPath(InBindingChain, PropertyBinding.PropertyPath)
494       Записывает в PropertyBinding.PathAsText значение PropertyAccessEditor.MakeTextPath(PropertyBinding.PropertyPath, Blueprint->SkeletonGeneratedClass)
495       Записывает в PropertyBinding.Type значение LeafField.IsA<UFunction>() ? EAnimGraphNodePropertyBindingType::Function : EAnimGraphNodePropertyBindingType::Property
496       Записывает в PropertyBinding.bIsBound значение true
497       Вызывает RecalculateBindingType(AnimGraphNode, PropertyBinding)
499       Вызывает Binding->PropertyBindings.Add(InArgs.BindingName, PropertyBinding)
503   Вызывает AnimGraphNode->ReconstructNode()
506 Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
```

<a id="sym-997306"></a>

## UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee0902

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 510 · function

```
UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee0902(FName InPropertyName)
```

Лямбда AST · строки 510–521

```
509 Захват лямбды — [InArgs, Blueprint]
511 Перебор — for(UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes)
513   Если (UAnimGraphNodeBinding_Base* Binding = Cast<UAnimGraphNodeBinding_Base>(AnimGraphNode->GetMutableBinding()))
515     Вызывает Binding->Modify()
516     Вызывает Binding->PropertyBindings.Remove(InArgs.BindingName)
520 Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
```

<a id="sym-997307"></a>

## UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee0a02

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 524 · function

```
UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee0a02(FName InPropertyName)
```

Лямбда AST · строки 524–537

```
523 Захват лямбды — [InArgs]
525 Перебор — for(UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes)
527   Если (const UAnimGraphNodeBinding_Base* Binding = Cast<UAnimGraphNodeBinding_Base>(AnimGraphNode->GetBinding()))
529     Если (Binding->PropertyBindings.Contains(InArgs.BindingName))
531       Возвращает true
536 Возвращает false
```

<a id="sym-997308"></a>

## UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee0b02

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 549 · function

```
UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee0b02()
```

Лямбда AST · строки 549–614

```
548 Захват лямбды — [InArgs]
550 Объявляет — ECurrentValueType CurrentValueType = ECurrentValueType::None;
552 Объявляет — const FText MultipleValues = LOCTEXT("MultipleValuesLabel", "Multiple Values");
553 Объявляет — const FText Bind = LOCTEXT("BindLabel", "Bind");
554 Объявляет — const FText ExposedAsPin = LOCTEXT("ExposedAsPinLabel", "Pin");
555 Объявляет — const FText Dynamic = LOCTEXT("DynamicLabel", "Dynamic");
556 Объявляет — FText CurrentValue = Bind;
558 Объявляет — auto SetAssignValue = [&CurrentValueType, &CurrentValue, &MultipleValues](const FText& InValue, ECurrentValueType InType) { if(CurrentValueType != ECurrentValueType::MultipleValues) { if(CurrentValueType == ECurrentValueType::None) { CurrentValueType = InType; CurrentValue = InValue; } else if(CurrentValueType == InType) { if(!CurrentValue.EqualTo(InValue)) { CurrentValueType = ECurrentValueType::MultipleValues; CurrentValue = MultipleValues; } } else { CurrentValueType = ECurrentValueType::MultipleValues; CurrentValue = MultipleValues; } } };
583 Объявляет — const FName ComparisonName = FName(InArgs.PinName, 0);
585 Перебор — for(UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes)
587   Если (const UAnimGraphNodeBinding_Base* Binding = Cast<UAnimGraphNodeBinding_Base>(AnimGraphNode->GetBinding()))
589     Если (const FAnimGraphNodePropertyBinding* BindingPtr = Binding->PropertyBindings.Find(InArgs.BindingName))
591       Вызывает SetAssignValue(BindingPtr->PathAsText, ECurrentValueType::Binding)
593     Иначе
593       Если (AnimGraphNode->AlwaysDynamicProperties.Find(ComparisonName))
595         Вызывает SetAssignValue(Dynamic, ECurrentValueType::Dynamic)
597       Иначе
599         Объявляет — TArrayView<FOptionalPinFromProperty> OptionalPins;
600         Вызывает InArgs.OnGetOptionalPins.ExecuteIfBound(AnimGraphNode, OptionalPins)
601         Если (OptionalPins.IsValidIndex(InArgs.OptionalPinIndex) && OptionalPins[InArgs.OptionalPinIndex].bShowPin)
603           Вызывает SetAssignValue(InArgs.bOnGraphNode ? Bind : ExposedAsPin, ECurrentValueType::Pin)
605         Иначе
607           Вызывает SetAssignValue(Bind, ECurrentValueType::None)
613 Возвращает CurrentValue
```

<a id="sym-997309"></a>

## UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee0b02::__anon9f5b98ee0c02

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 559 · function

```
UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee0b02::__anon9f5b98ee0c02(const FText& InValue, ECurrentValueType InType)
```

Лямбда AST · строки 559–581

```
558 Захват лямбды — [&CurrentValueType, &CurrentValue, &MultipleValues]
560 Если (CurrentValueType != ECurrentValueType::MultipleValues)
562   Если (CurrentValueType == ECurrentValueType::None)
564     Записывает в CurrentValueType значение InType
565     Записывает в CurrentValue значение InValue
567   Иначе
567     Если (CurrentValueType == InType)
569       Если (!CurrentValue.EqualTo(InValue))
571         Записывает в CurrentValueType значение ECurrentValueType::MultipleValues
572         Записывает в CurrentValue значение MultipleValues
575     Иначе
577       Записывает в CurrentValueType значение ECurrentValueType::MultipleValues
578       Записывает в CurrentValue значение MultipleValues
```

<a id="sym-997310"></a>

## UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee0d02

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 617 · function

```
UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee0d02()
```

Лямбда AST · строки 617–700

```
616 Захват лямбды — [InArgs]
618 Объявляет — ECurrentValueType CurrentValueType = ECurrentValueType::None;
620 Объявляет — const FText MultipleValues = LOCTEXT("MultipleValuesToolTip", "Bindings Have Multiple Values");
621 Объявляет — const FText ExposedAsPin = LOCTEXT("ExposedAsPinToolTip", "Exposed As a Pin on the Node");
622 Объявляет — const FText BindValue = LOCTEXT("BindValueToolTip", "Bind This Value");
623 Объявляет — const FText DynamicValue = LOCTEXT("DynamicValueToolTip", "Dynamic value that can be set externally");
624 Объявляет — FText CurrentValue;
626 Объявляет — auto SetAssignValue = [&CurrentValueType, &CurrentValue, &MultipleValues](const FText& InValue, ECurrentValueType InType) { if(CurrentValueType != ECurrentValueType::MultipleValues) { if(CurrentValueType == ECurrentValueType::None) { CurrentValueType = InType; CurrentValue = InValue; } else if(CurrentValueType == InType) { if(!CurrentValue.EqualTo(InValue)) { CurrentValueType = ECurrentValueType::MultipleValues; CurrentValue = MultipleValues; } } else { CurrentValueType = ECurrentValueType::MultipleValues; CurrentValue = MultipleValues; } } };
651 Объявляет — const FName ComparisonName = FName(InArgs.PinName, 0);
653 Перебор — for(UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes)
655   Если (const UAnimGraphNodeBinding_Base* Binding = Cast<UAnimGraphNodeBinding_Base>(AnimGraphNode->GetBinding()))
657     Если (const FAnimGraphNodePropertyBinding* BindingPtr = Binding->PropertyBindings.Find(InArgs.BindingName))
659       Если (BindingPtr->PathAsText.IsEmpty())
661         Вызывает SetAssignValue(BindValue, ECurrentValueType::Binding)
663       Иначе
665         Объявляет — IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor");
666         Объявляет — const FText UnderlyingPath = PropertyAccessEditor.MakeTextPath(BindingPtr->PropertyPath);
667         Объявляет — const FText& CompilationContext = BindingPtr->CompiledContext;
668         Объявляет — const FText& CompilationContextDesc = BindingPtr->CompiledContextDesc;
669         Если (CompilationContext.IsEmpty() && CompilationContextDesc.IsEmpty())
671           Вызывает SetAssignValue(FText::Format(LOCTEXT("BindingToolTipFormat", "Pin is bound to property '{0}'\nNative: {1}"), BindingPtr->PathAsText, UnderlyingPath), ECurrentValueType::Binding)
673         Иначе
675           Вызывает SetAssignValue(FText::Format(LOCTEXT("BindingToolTipFormatWithDesc", "Pin is bound to property '{0}'\nNative: {1}\n{2}\n{2}"), BindingPtr->PathAsText, UnderlyingPath, CompilationContext, CompilationContextDesc), ECurrentValueType::Binding)
679     Иначе
679       Если (AnimGraphNode->AlwaysDynamicProperties.Find(ComparisonName))
681         Вызывает SetAssignValue(DynamicValue, ECurrentValueType::Dynamic)
683       Иначе
685         Объявляет — TArrayView<FOptionalPinFromProperty> OptionalPins;
686         Вызывает InArgs.OnGetOptionalPins.ExecuteIfBound(AnimGraphNode, OptionalPins)
687         Если (OptionalPins.IsValidIndex(InArgs.OptionalPinIndex) && OptionalPins[InArgs.OptionalPinIndex].bShowPin)
689           Вызывает SetAssignValue(InArgs.bOnGraphNode ? BindValue : ExposedAsPin, ECurrentValueType::Pin)
691         Иначе
693           Вызывает SetAssignValue(BindValue, ECurrentValueType::None)
699 Возвращает CurrentValue
```

<a id="sym-997311"></a>

## UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee0d02::__anon9f5b98ee0e02

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 627 · function

```
UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee0d02::__anon9f5b98ee0e02(const FText& InValue, ECurrentValueType InType)
```

Лямбда AST · строки 627–649

```
626 Захват лямбды — [&CurrentValueType, &CurrentValue, &MultipleValues]
628 Если (CurrentValueType != ECurrentValueType::MultipleValues)
630   Если (CurrentValueType == ECurrentValueType::None)
632     Записывает в CurrentValueType значение InType
633     Записывает в CurrentValue значение InValue
635   Иначе
635     Если (CurrentValueType == InType)
637       Если (!CurrentValue.EqualTo(InValue))
639         Записывает в CurrentValueType значение ECurrentValueType::MultipleValues
640         Записывает в CurrentValue значение MultipleValues
643     Иначе
645       Записывает в CurrentValueType значение ECurrentValueType::MultipleValues
646       Записывает в CurrentValue значение MultipleValues
```

<a id="sym-997312"></a>

## UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee0f02

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 703 · function

```
const FSlateBrush * UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee0f02()
```

Лямбда AST · строки 703–760

```
702 Захват лямбды — [InArgs, BindingPropertyPath]
704 Объявляет — static FName PropertyIcon(TEXT("Kismet.VariableList.TypeIcon"));
705 Объявляет — static FName FunctionIcon(TEXT("GraphEditor.Function_16x"));
707 Объявляет — EAnimGraphNodePropertyBindingType BindingType = EAnimGraphNodePropertyBindingType::None;
708 Перебор — for(UObject* OuterObject : InArgs.Nodes)
710   Если (UAnimGraphNode_Base* AnimGraphNode = Cast<UAnimGraphNode_Base>(OuterObject))
712     Если (const UAnimGraphNodeBinding_Base* Binding = Cast<UAnimGraphNodeBinding_Base>(AnimGraphNode->GetBinding()))
714       Объявляет — TArrayView<FOptionalPinFromProperty> OptionalPins;
715       Вызывает InArgs.OnGetOptionalPins.ExecuteIfBound(AnimGraphNode, OptionalPins)
716       Если (OptionalPins.IsValidIndex(InArgs.OptionalPinIndex) && OptionalPins[InArgs.OptionalPinIndex].bShowPin)
718         Записывает в BindingType значение EAnimGraphNodePropertyBindingType::None
719         Выходит из ближайшего цикла или switch — break;
721       Иначе
721         Если (const FAnimGraphNodePropertyBinding* BindingPtr = Binding->PropertyBindings.Find(InArgs.BindingName))
723           Если (BindingType == EAnimGraphNodePropertyBindingType::None)
725             Записывает в BindingType значение BindingPtr->Type
727           Иначе
727             Если (BindingType != BindingPtr->Type)
729               Записывает в BindingType значение EAnimGraphNodePropertyBindingType::None
730               Выходит из ближайшего цикла или switch — break;
733         Иначе
733           Если (BindingType != EAnimGraphNodePropertyBindingType::None)
735             Записывает в BindingType значение EAnimGraphNodePropertyBindingType::None
736             Выходит из ближайшего цикла или switch — break;
742 Если (BindingType == EAnimGraphNodePropertyBindingType::Function)
744   Возвращает FAppStyle::GetBrush(FunctionIcon)
746 Иначе
748   Объявляет — const UAnimationGraphSchema* AnimationGraphSchema = GetDefault<UAnimationGraphSchema>();
749   Объявляет — FProperty* BindingProperty = BindingPropertyPath.Get();
750   Объявляет — FEdGraphPinType PinType;
751   Если (BindingProperty != nullptr && AnimationGraphSchema->ConvertPropertyToPinType(BindingProperty, PinType))
753     Возвращает FBlueprintEditorUtils::GetIconFromPin(PinType, false)
755   Иначе
757     Возвращает FAppStyle::GetBrush(PropertyIcon)
```

<a id="sym-997313"></a>

## UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee1002

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 763 · function

```
FLinearColor UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee1002()
```

Лямбда AST · строки 763–828

```
762 Захват лямбды — [InArgs, BindingPropertyPath]
764 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
766 Объявляет — FLinearColor BindingColor = FLinearColor::Gray;
768 Объявляет — FProperty* BindingProperty = BindingPropertyPath.Get();
769 Объявляет — FEdGraphPinType PinType;
770 Если (BindingProperty != nullptr && Schema->ConvertPropertyToPinType(BindingProperty, PinType))
772   Записывает в BindingColor значение Schema->GetPinTypeColor(PinType)
774   Объявляет — enum class EPromotionState { NotChecked, NotPromoted, Promoted, } Promotion = EPromotionState::NotChecked;
781   Перебор — for(UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes)
783     Если (const UAnimGraphNodeBinding_Base* Binding = Cast<UAnimGraphNodeBinding_Base>(AnimGraphNode->GetBinding()))
785       Объявляет — TArrayView<FOptionalPinFromProperty> OptionalPins;
786       Вызывает InArgs.OnGetOptionalPins.ExecuteIfBound(AnimGraphNode, OptionalPins)
787       Если (const FAnimGraphNodePropertyBinding* BindingPtr = Binding->PropertyBindings.Find(InArgs.BindingName))
789         Если (Promotion == EPromotionState::NotChecked)
791           Если (BindingPtr->bIsPromotion)
793             Записывает в Promotion значение EPromotionState::Promoted
794             Записывает в BindingColor значение Schema->GetPinTypeColor(BindingPtr->PromotedPinType)
796           Иначе
798             Записывает в Promotion значение EPromotionState::NotPromoted
801         Иначе
803           Объявляет — EPromotionState NewPromotion = BindingPtr->bIsPromotion ? EPromotionState::Promoted : EPromotionState::NotPromoted;
804           Если (Promotion != NewPromotion)
806             Записывает в BindingColor значение FLinearColor::Gray
807             Выходит из ближайшего цикла или switch — break;
811       Иначе
811         Если (OptionalPins.IsValidIndex(InArgs.OptionalPinIndex) && OptionalPins[InArgs.OptionalPinIndex].bShowPin)
813           Если (Promotion == EPromotionState::NotChecked)
815             Записывает в Promotion значение EPromotionState::NotPromoted
817           Иначе
817             Если (Promotion == EPromotionState::Promoted)
819               Записывает в BindingColor значение FLinearColor::Gray
820               Выходит из ближайшего цикла или switch — break;
827 Возвращает BindingColor
```

<a id="sym-997314"></a>

## UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee1102

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 831 · function

```
UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee1102(FMenuBuilder& InMenuBuilder)
```

Лямбда AST · строки 831–1081

```
830 Захват лямбды — [InArgs, Blueprint, BindingPropertyPath, PinPropertyPath]
832 Вызывает InMenuBuilder.BeginSection("Pins", LOCTEXT("Pin", "Pin"))
834 Объявляет — auto ExposeAsPin = [InArgs, Blueprint]() { bool bHasBinding = false; for(UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes) { if(AnimGraphNode->HasBinding(InArgs.BindingName)) { bHasBinding = true; break; } } { FScopedTransaction Transaction(LOCTEXT("PinExposure", "Pin Exposure")); // Switching from non-pin to pin, remove any bindings for(UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes) { if(UAnimGraphNodeBinding_Base* Binding = Cast<UAnimGraphNodeBinding_Base>(AnimGraphNode->GetMutableBinding())) { Binding->Modify(); AnimGraphNode->Modify(); TArrayView<FOptionalPinFromProperty> OptionalPins; InArgs.OnGetOptionalPins.ExecuteIfBound(AnimGraphNode, OptionalPins); const bool bVisible = OptionalPins.IsValidIndex(InArgs.OptionalPinIndex) && OptionalPins[InArgs.OptionalPinIndex].bShowPin; InArgs.OnSetPinVisibility.ExecuteIfBound(AnimGraphNode, !bVisible || bHasBinding, InArgs.OptionalPinIndex); // Remove all bindings that match the property, array or array elements const FName ComparisonName = FName(InArgs.BindingName, 0); for(auto It = Binding->PropertyBindings.CreateIterator(); It; ++It) { if(ComparisonName == FName(It.Key(), 0)) { It.RemoveCurrent(); } } } } FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint); } };
879 Объявляет — auto GetExposedAsPinCheckState = [InArgs]() { bool bPinShown = false; bool bHasBinding = false; for(UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes) { if(AnimGraphNode->HasBinding(InArgs.BindingName)) { bHasBinding = true; break; } TArrayView<FOptionalPinFromProperty> OptionalPins; InArgs.OnGetOptionalPins.ExecuteIfBound(AnimGraphNode, OptionalPins); bPinShown |= OptionalPins.IsValidIndex(InArgs.OptionalPinIndex) && OptionalPins[InArgs.OptionalPinIndex].bShowPin; } // Pins are exposed if we have a binding or not, so treat as unchecked only if we have // no binding return bPinShown && !bHasBinding ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; };
902 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("ExposeAsPin", "Expose As Pin"), LOCTEXT("ExposeAsPinTooltip", "Show/hide this property as a pin on the node"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.PinIcon"), FUIAction( FExecuteAction::CreateLambda(ExposeAsPin), FCanExecuteAction(), FGetActionCheckState::CreateLambda(GetExposedAsPinCheckState) ), NAME_None, EUserInterfaceActionType::Check )
915 Если (InArgs.bPropertyIsOnFNode)
917   Объявляет — auto MakeDynamic = [InArgs, Blueprint]() { // Comparison without name index to deal with arrays const FName ComparisonName = FName(InArgs.PinName, 0); bool bIsAlwaysDynamic = false; for(UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes) { if(AnimGraphNode->AlwaysDynamicProperties.Contains(ComparisonName)) { bIsAlwaysDynamic = true; break; } } { FScopedTransaction Transaction(LOCTEXT("AlwaysDynamic", "Always Dynamic")); for(UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes) { AnimGraphNode->Modify(); if(bIsAlwaysDynamic) { AnimGraphNode->AlwaysDynamicProperties.Remove(ComparisonName); } else { AnimGraphNode->AlwaysDynamicProperties.Add(ComparisonName); } } FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint); } };
953   Объявляет — auto GetDynamicCheckState = [InArgs]() { // Comparison without name index to deal with arrays const FName ComparisonName = FName(InArgs.PinName, 0); bool bIsAlwaysDynamic = false; for(UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes) { for(const FName& AlwaysDynamicPropertyName : AnimGraphNode->AlwaysDynamicProperties) { if(ComparisonName == FName(AlwaysDynamicPropertyName, 0)) { bIsAlwaysDynamic = true; break; } } } return bIsAlwaysDynamic ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; };
974   Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("DynamicValue", "Dynamic Value"), LOCTEXT("DynamicValueTooltip", "Flag this value as dynamic. This way it can be set from functions even when not exposed as a pin."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda(MakeDynamic), FCanExecuteAction(), FGetActionCheckState::CreateLambda(GetDynamicCheckState) ), NAME_None, EUserInterfaceActionType::Check )
989   Объявляет — auto ToggleOnlyUpdateWhenActive = [InArgs, Blueprint]() { // by default, the new desired value is true... bool bNewOnlyUpdateWhenActive = true; for(const UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes) { if (const UAnimGraphNodeBinding_Base* GraphNodeBinding = Cast<const UAnimGraphNodeBinding_Base>(AnimGraphNode->GetBinding())) { if (const FAnimGraphNodePropertyBinding* PropertyBinding = GraphNodeBinding->PropertyBindings.Find(InArgs.BindingName)) { //... unless any currently selected nodes already have it enabled. Set all to false to respect multiple values behavior in blueprints. if (PropertyBinding->bOnlyUpdateWhenActive == true) { bNewOnlyUpdateWhenActive = false; break; } } } } FScopedTransaction Transaction(LOCTEXT("ToggleOnlyUpdateWhenActive", "Toggle Only Update When Active")); for(UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes) { AnimGraphNode->Modify(); if (UAnimGraphNodeBinding_Base* GraphNodeBinding = Cast<UAnimGraphNodeBinding_Base>(AnimGraphNode->GetMutableBinding())) { if (FAnimGraphNodePropertyBinding* PropertyBinding = GraphNodeBinding->PropertyBindings.Find(InArgs.BindingName)) { PropertyBinding->bOnlyUpdateWhenActive = bNewOnlyUpdateWhenActive; } } } FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint); };
1024   Объявляет — auto GetOnlyUpdateWhenActiveState = [InArgs]() { ECheckBoxState OutCheckboxState = ECheckBoxState::Unchecked; for(const UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes) { if (const UAnimGraphNodeBinding_Base* GraphNodeBinding = Cast<const UAnimGraphNodeBinding_Base>(AnimGraphNode->GetBinding())) { if (const FAnimGraphNodePropertyBinding* PropertyBinding = GraphNodeBinding->PropertyBindings.Find(InArgs.BindingName)) { if (PropertyBinding->bOnlyUpdateWhenActive == true) { // If any selected node has the option enabled, add a check mark. // @todo: Ideally for multiple values, we'd use a different icon, but that's not what the other settings do. OutCheckboxState = ECheckBoxState::Checked; break; } } } } return OutCheckboxState; };
1047   Объявляет — auto CanToggleUpdateWhenActiveState = [InArgs]() { for(const UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes) { if (const UAnimGraphNodeBinding_Base* GraphNodeBinding = Cast<const UAnimGraphNodeBinding_Base>(AnimGraphNode->GetBinding())) { // If any selected node doesn't have a binding object, disable this option. // We only support this feature through property access bindings on the node. if (GraphNodeBinding->PropertyBindings.Find(InArgs.BindingName) == nullptr) { return false; } } } return true; };
1065   Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("OnlyUpdateWhenActive", "Only Update When Active"), LOCTEXT("OnlyUpdateWhenActiveTooltip", "Only update this property when the node is in an active graph branch (not blending out). To enable this, the property must be bound through property access."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda(ToggleOnlyUpdateWhenActive), FCanExecuteAction::CreateLambda(CanToggleUpdateWhenActiveState), FGetActionCheckState::CreateLambda(GetOnlyUpdateWhenActiveState) ), NAME_None, EUserInterfaceActionType::Check )
1080 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-997315"></a>

## UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee1102::__anon9f5b98ee1202

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 835 · function

```
UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee1102::__anon9f5b98ee1202()
```

Лямбда AST · строки 835–877

```
834 Захват лямбды — [InArgs, Blueprint]
836 Объявляет — bool bHasBinding = false;
838 Перебор — for(UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes)
840   Если (AnimGraphNode->HasBinding(InArgs.BindingName))
842     Записывает в bHasBinding значение true
843     Выходит из ближайшего цикла или switch — break;
848 Объявляет — FScopedTransaction Transaction(LOCTEXT("PinExposure", "Pin Exposure"));
851 Перебор — for(UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes)
853   Если (UAnimGraphNodeBinding_Base* Binding = Cast<UAnimGraphNodeBinding_Base>(AnimGraphNode->GetMutableBinding()))
855     Вызывает Binding->Modify()
856     Вызывает AnimGraphNode->Modify()
858     Объявляет — TArrayView<FOptionalPinFromProperty> OptionalPins;
859     Вызывает InArgs.OnGetOptionalPins.ExecuteIfBound(AnimGraphNode, OptionalPins)
860     Объявляет — const bool bVisible = OptionalPins.IsValidIndex(InArgs.OptionalPinIndex) && OptionalPins[InArgs.OptionalPinIndex].bShowPin;
861     Вызывает InArgs.OnSetPinVisibility.ExecuteIfBound(AnimGraphNode, !bVisible || bHasBinding, InArgs.OptionalPinIndex)
864     Объявляет — const FName ComparisonName = FName(InArgs.BindingName, 0);
865     Цикл — for(auto It = Binding->PropertyBindings.CreateIterator(); It; ++It)
867       Если (ComparisonName == FName(It.Key(), 0))
869         Вызывает It.RemoveCurrent()
875 Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
```

<a id="sym-997316"></a>

## UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee1102::__anon9f5b98ee1302

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 880 · function

```
UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee1102::__anon9f5b98ee1302()
```

Лямбда AST · строки 880–900

```
879 Захват лямбды — [InArgs]
881 Объявляет — bool bPinShown = false;
882 Объявляет — bool bHasBinding = false;
884 Перебор — for(UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes)
886   Если (AnimGraphNode->HasBinding(InArgs.BindingName))
888     Записывает в bHasBinding значение true
889     Выходит из ближайшего цикла или switch — break;
892   Объявляет — TArrayView<FOptionalPinFromProperty> OptionalPins;
893   Вызывает InArgs.OnGetOptionalPins.ExecuteIfBound(AnimGraphNode, OptionalPins)
894   Обновляет bPinShown операцией |= с OptionalPins.IsValidIndex(InArgs.OptionalPinIndex) && OptionalPins[InArgs.OptionalPinIndex].bShowPin
899 Возвращает bPinShown && !bHasBinding ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-997317"></a>

## UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee1102::__anon9f5b98ee1402

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 918 · function

```
UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee1102::__anon9f5b98ee1402()
```

Лямбда AST · строки 918–951

```
917 Захват лямбды — [InArgs, Blueprint]
920 Объявляет — const FName ComparisonName = FName(InArgs.PinName, 0);
922 Объявляет — bool bIsAlwaysDynamic = false;
923 Перебор — for(UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes)
925   Если (AnimGraphNode->AlwaysDynamicProperties.Contains(ComparisonName))
927     Записывает в bIsAlwaysDynamic значение true
928     Выходит из ближайшего цикла или switch — break;
933 Объявляет — FScopedTransaction Transaction(LOCTEXT("AlwaysDynamic", "Always Dynamic"));
935 Перебор — for(UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes)
937   Вызывает AnimGraphNode->Modify()
939   Если (bIsAlwaysDynamic)
941     Вызывает AnimGraphNode->AlwaysDynamicProperties.Remove(ComparisonName)
943   Иначе
945     Вызывает AnimGraphNode->AlwaysDynamicProperties.Add(ComparisonName)
949 Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
```

<a id="sym-997318"></a>

## UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee1102::__anon9f5b98ee1502

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 954 · function

```
UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee1102::__anon9f5b98ee1502()
```

Лямбда AST · строки 954–972

```
953 Захват лямбды — [InArgs]
956 Объявляет — const FName ComparisonName = FName(InArgs.PinName, 0);
958 Объявляет — bool bIsAlwaysDynamic = false;
959 Перебор — for(UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes)
961   Перебор — for(const FName& AlwaysDynamicPropertyName : AnimGraphNode->AlwaysDynamicProperties)
963     Если (ComparisonName == FName(AlwaysDynamicPropertyName, 0))
965       Записывает в bIsAlwaysDynamic значение true
966       Выходит из ближайшего цикла или switch — break;
971 Возвращает bIsAlwaysDynamic ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-997319"></a>

## UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee1102::__anon9f5b98ee1602

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 990 · function

```
UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee1102::__anon9f5b98ee1602()
```

Лямбда AST · строки 990–1022

```
989 Захват лямбды — [InArgs, Blueprint]
992 Объявляет — bool bNewOnlyUpdateWhenActive = true;
993 Перебор — for(const UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes)
995   Если (const UAnimGraphNodeBinding_Base* GraphNodeBinding = Cast<const UAnimGraphNodeBinding_Base>(AnimGraphNode->GetBinding()))
997     Если (const FAnimGraphNodePropertyBinding* PropertyBinding = GraphNodeBinding->PropertyBindings.Find(InArgs.BindingName))
1000       Если (PropertyBinding->bOnlyUpdateWhenActive == true)
1002         Записывает в bNewOnlyUpdateWhenActive значение false
1003         Выходит из ближайшего цикла или switch — break;
1009 Объявляет — FScopedTransaction Transaction(LOCTEXT("ToggleOnlyUpdateWhenActive", "Toggle Only Update When Active"));
1010 Перебор — for(UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes)
1012   Вызывает AnimGraphNode->Modify()
1013   Если (UAnimGraphNodeBinding_Base* GraphNodeBinding = Cast<UAnimGraphNodeBinding_Base>(AnimGraphNode->GetMutableBinding()))
1015     Если (FAnimGraphNodePropertyBinding* PropertyBinding = GraphNodeBinding->PropertyBindings.Find(InArgs.BindingName))
1017       Записывает в PropertyBinding->bOnlyUpdateWhenActive значение bNewOnlyUpdateWhenActive
1021 Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
```

<a id="sym-997320"></a>

## UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee1102::__anon9f5b98ee1702

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 1025 · function

```
UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee1102::__anon9f5b98ee1702()
```

Лямбда AST · строки 1025–1045

```
1024 Захват лямбды — [InArgs]
1026 Объявляет — ECheckBoxState OutCheckboxState = ECheckBoxState::Unchecked;
1027 Перебор — for(const UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes)
1029   Если (const UAnimGraphNodeBinding_Base* GraphNodeBinding = Cast<const UAnimGraphNodeBinding_Base>(AnimGraphNode->GetBinding()))
1031     Если (const FAnimGraphNodePropertyBinding* PropertyBinding = GraphNodeBinding->PropertyBindings.Find(InArgs.BindingName))
1033       Если (PropertyBinding->bOnlyUpdateWhenActive == true)
1037         Записывает в OutCheckboxState значение ECheckBoxState::Checked
1038         Выходит из ближайшего цикла или switch — break;
1044 Возвращает OutCheckboxState
```

<a id="sym-997321"></a>

## UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee1102::__anon9f5b98ee1802

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 1048 · function

```
UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee1102::__anon9f5b98ee1802()
```

Лямбда AST · строки 1048–1063

```
1047 Захват лямбды — [InArgs]
1049 Перебор — for(const UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes)
1051   Если (const UAnimGraphNodeBinding_Base* GraphNodeBinding = Cast<const UAnimGraphNodeBinding_Base>(AnimGraphNode->GetBinding()))
1055     Если (GraphNodeBinding->PropertyBindings.Find(InArgs.BindingName) == nullptr)
1057       Возвращает false
1062 Возвращает true
```

<a id="sym-997322"></a>

## UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee1902

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 1087 · function

```
UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee1902(UClass* InClass)
```

Лямбда AST · строки 1087–1087

```
1087 Захват лямбды — []
1087 Возвращает true
```

<a id="sym-997323"></a>

## UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee1a02

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 1109 · function

```
UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee1a02(const FName& InContextId)
```

Лямбда AST · строки 1109–1121

```
1108 Захват лямбды — [InArgs, Blueprint]
1110 Перебор — for(UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes)
1112   Объявляет — UAnimGraphNodeBinding_Base* Binding = CastChecked<UAnimGraphNodeBinding_Base>(AnimGraphNode->GetMutableBinding());
1113   Если (FAnimGraphNodePropertyBinding* PropertyBinding = Binding->PropertyBindings.Find(InArgs.BindingName))
1115     Вызывает Binding->Modify()
1116     Записывает в PropertyBinding->ContextId значение InContextId
1120 Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
```

<a id="sym-997324"></a>

## UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee1b02

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 1124 · function

```
UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee1b02(const FName& InContextId)
```

Лямбда AST · строки 1124–1127

```
1123 Захват лямбды — [InArgs, FirstAnimGraphNode]
1125 Объявляет — const UAnimGraphNodeBinding_Base* Binding = CastChecked<UAnimGraphNodeBinding_Base>(FirstAnimGraphNode->GetBinding());
1126 Возвращает Binding->PropertyBindings.Find(InArgs.BindingName) != nullptr
```

<a id="sym-997325"></a>

## UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee1c02

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 1130 · function

```
FName UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee1c02()
```

Лямбда AST · строки 1130–1149

```
1129 Захват лямбды — [InArgs]
1131 Объявляет — FName CurrentContext = NAME_None;
1132 Перебор — for(UAnimGraphNode_Base* AnimGraphNode : InArgs.Nodes)
1134   Объявляет — const UAnimGraphNodeBinding_Base* Binding = CastChecked<UAnimGraphNodeBinding_Base>(AnimGraphNode->GetBinding());
1135   Если (const FAnimGraphNodePropertyBinding* PropertyBinding = Binding->PropertyBindings.Find(InArgs.BindingName))
1137     Если (CurrentContext != NAME_None && CurrentContext != PropertyBinding->ContextId)
1139       Возвращает NAME_None
1141     Иначе
1143       Записывает в CurrentContext значение PropertyBinding->ContextId
1148 Возвращает CurrentContext
```

<a id="sym-997326"></a>

## UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee1d02

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 1195 · function

```
UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee1d02()
```

Лямбда AST · строки 1195–1205

```
1194 Захват лямбды — [InArgs, FirstAnimGraphNode, &TextBlockStyle]
1196 Объявляет — const UAnimGraphNodeBinding_Base* Binding = CastChecked<UAnimGraphNodeBinding_Base>(FirstAnimGraphNode->GetBinding());
1197 Объявляет — const FAnimGraphNodePropertyBinding* PropertyBindingPtr = Binding->PropertyBindings.Find(InArgs.BindingName);
1198 Объявляет — FVector2D TextSize(0.0f, 0.0f);
1199 Если (PropertyBindingPtr)
1201   Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
1202   Записывает в TextSize значение FontMeasureService->Measure(PropertyBindingPtr->CompiledContext, TextBlockStyle.Font)
1204 Возвращает FSlateRenderTransform(FVector2D(0.0f, TextSize.Y - 1.0f))
```

<a id="sym-997327"></a>

## UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee1e02

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 1210 · function

```
UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee1e02()
```

Лямбда AST · строки 1210–1214

```
1209 Захват лямбды — [InArgs, FirstAnimGraphNode, bMultiSelect]
1211 Объявляет — const UAnimGraphNodeBinding_Base* Binding = CastChecked<UAnimGraphNodeBinding_Base>(FirstAnimGraphNode->GetBinding());
1212 Объявляет — const FAnimGraphNodePropertyBinding* PropertyBindingPtr = Binding->PropertyBindings.Find(InArgs.BindingName);
1213 Возвращает bMultiSelect || PropertyBindingPtr == nullptr || PropertyBindingPtr->CompiledContext.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-997328"></a>

## UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee1f02

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.cpp, строка 1216 · function

```
UAnimGraphNodeBinding_Base::MakePropertyBindingWidget::__anon9f5b98ee1f02()
```

Лямбда AST · строки 1216–1220

```
1215 Захват лямбды — [InArgs, FirstAnimGraphNode]
1217 Объявляет — const UAnimGraphNodeBinding_Base* Binding = CastChecked<UAnimGraphNodeBinding_Base>(FirstAnimGraphNode->GetBinding());
1218 Объявляет — const FAnimGraphNodePropertyBinding* PropertyBindingPtr = Binding->PropertyBindings.Find(InArgs.BindingName);
1219 Возвращает PropertyBindingPtr != nullptr ? PropertyBindingPtr->CompiledContext : FText::GetEmpty()
```

<a id="sym-997329"></a>

## UAnimGraphNodeBinding_Base::GetAnimNodeHandlerStruct

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.h, строка 18 · prototype

```
UScriptStruct * UAnimGraphNodeBinding_Base::GetAnimNodeHandlerStruct() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997283)

Комментарий исходника

```
UAnimGraphNodeBinding interface
```

<a id="sym-997330"></a>

## UAnimGraphNodeBinding_Base::OnInternalPinCreation

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.h, строка 19 · prototype

```
void UAnimGraphNodeBinding_Base::OnInternalPinCreation(UAnimGraphNode_Base * InNode)
```

[Разбор связанной реализации](symbols-0998.md#sym-997284)

<a id="sym-997331"></a>

## UAnimGraphNodeBinding_Base::OnReconstructNode

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.h, строка 20 · prototype

```
void UAnimGraphNodeBinding_Base::OnReconstructNode(UAnimGraphNode_Base * InNode)
```

[Разбор связанной реализации](symbols-0998.md#sym-997286)

<a id="sym-997332"></a>

## UAnimGraphNodeBinding_Base::HasBinding

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.h, строка 21 · prototype

```
bool UAnimGraphNodeBinding_Base::HasBinding(FName InBindingName,bool bCheckArrayIndexName) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997287)

<a id="sym-997333"></a>

## UAnimGraphNodeBinding_Base::RemoveBindings

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.h, строка 22 · prototype

```
void UAnimGraphNodeBinding_Base::RemoveBindings(FName InBindingName)
```

[Разбор связанной реализации](symbols-0998.md#sym-997288)

<a id="sym-997334"></a>

## UAnimGraphNodeBinding_Base::AddPinSearchMetaDataInfo

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.h, строка 23 · prototype

```
void UAnimGraphNodeBinding_Base::AddPinSearchMetaDataInfo(const UEdGraphPin * InPin,FName InBindingName,TArray<struct FSearchTagDataPair> & OutTaggedMetaData) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997289)

<a id="sym-997335"></a>

## UAnimGraphNodeBinding_Base::HandleVariableRenamed

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.h, строка 24 · prototype

```
void UAnimGraphNodeBinding_Base::HandleVariableRenamed(UBlueprint * InBlueprint,UClass * InVariableClass,UEdGraph * InGraph,const FName & InOldVarName,const FName & InNewVarName)
```

[Разбор связанной реализации](symbols-0998.md#sym-997290)

<a id="sym-997336"></a>

## UAnimGraphNodeBinding_Base::HandleFunctionRenamed

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.h, строка 25 · prototype

```
void UAnimGraphNodeBinding_Base::HandleFunctionRenamed(UBlueprint * InBlueprint,UClass * InFunctionClass,UEdGraph * InGraph,const FName & InOldFuncName,const FName & InNewFuncName)
```

[Разбор связанной реализации](symbols-0998.md#sym-997292)

<a id="sym-997337"></a>

## UAnimGraphNodeBinding_Base::ReplaceReferences

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.h, строка 26 · prototype

```
void UAnimGraphNodeBinding_Base::ReplaceReferences(UBlueprint * InBlueprint,UBlueprint * InReplacementBlueprint,const FMemberReference & InSource,const FMemberReference & InReplacement)
```

[Разбор связанной реализации](symbols-0998.md#sym-997294)

<a id="sym-997338"></a>

## UAnimGraphNodeBinding_Base::ReferencesVariable

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.h, строка 27 · prototype

```
bool UAnimGraphNodeBinding_Base::ReferencesVariable(const FName & InVarName,const UStruct * InScope) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997296)

<a id="sym-997339"></a>

## UAnimGraphNodeBinding_Base::ReferencesFunction

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.h, строка 28 · prototype

```
bool UAnimGraphNodeBinding_Base::ReferencesFunction(const FName & InFunctionName,const UStruct * InScope) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997298)

<a id="sym-997340"></a>

## UAnimGraphNodeBinding_Base::UpdateBindingNames

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.h, строка 29 · prototype

```
void UAnimGraphNodeBinding_Base::UpdateBindingNames(TFunctionRef<FString (const FString & InOldName)> InModifierFunction)
```

[Разбор связанной реализации](symbols-0998.md#sym-997300)

<a id="sym-997341"></a>

## UAnimGraphNodeBinding_Base::ProcessDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.h, строка 30 · prototype

```
void UAnimGraphNodeBinding_Base::ProcessDuringCompilation(IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997301)

<a id="sym-997342"></a>

## UAnimGraphNodeBinding_Base::MakePropertyBindingWidget

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.h, строка 32 · prototype

```
TSharedRef<SWidget> UAnimGraphNodeBinding_Base::MakePropertyBindingWidget(const UAnimGraphNode_Base::FAnimPropertyBindingWidgetArgs & InArgs)
```

[Разбор связанной реализации](symbols-0998.md#sym-997302)

<a id="sym-997343"></a>

## UAnimGraphNodeBinding_Base::RecalculateBindingType

Source/Editor/AnimGraph/Private/AnimGraphNodeBinding_Base.h, строка 35 · prototype

```
void UAnimGraphNodeBinding_Base::RecalculateBindingType(UAnimGraphNode_Base * InNode,FAnimGraphNodePropertyBinding & InBinding)
```

[Разбор связанной реализации](symbols-0998.md#sym-997285)

<a id="sym-997344"></a>

## UAnimGraphNode_AimOffsetLookAt::UAnimGraphNode_AimOffsetLookAt

Source/Editor/AnimGraph/Private/AnimGraphNode_AimOffsetLookAt.cpp, строка 23 · function

```
UAnimGraphNode_AimOffsetLookAt::UAnimGraphNode_AimOffsetLookAt(const FObjectInitializer & ObjectInitializer)
```

AST · строки 23–26

```
24 Инициализирует — : Super(ObjectInitializer)
25 Пустое тело функции.
```

<a id="sym-997345"></a>

## UAnimGraphNode_AimOffsetLookAt::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_AimOffsetLookAt.cpp, строка 28 · function

```
FText UAnimGraphNode_AimOffsetLookAt::GetTooltipText() const
```

Возвращает результат GetNodeTitle с аргументами ENodeTitleType::ListView. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–32

```
31 Возвращает GetNodeTitle(ENodeTitleType::ListView)
```

<a id="sym-997346"></a>

## UAnimGraphNode_AimOffsetLookAt::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_AimOffsetLookAt.cpp, строка 34 · function

```
FText UAnimGraphNode_AimOffsetLookAt::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 34–74

```
36 Объявляет — UBlendSpace* BlendSpaceToCheck = Node.GetBlendSpace();
37 Объявляет — UEdGraphPin* BlendSpacePin = FindPin(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_AimOffsetLookAt, BlendSpace));
38 Если (BlendSpacePin != nullptr && BlendSpaceToCheck == nullptr)
40   Записывает в BlendSpaceToCheck значение Cast<UBlendSpace>(BlendSpacePin->DefaultObject)
43 Если (BlendSpaceToCheck == nullptr)
45   Если (TitleType == ENodeTitleType::ListView || TitleType == ENodeTitleType::MenuTitle)
47     Возвращает LOCTEXT("AimOffsetLookAt_NONE_ListTitle", "LookAt AimOffset '(None)'")
49   Иначе
51     Возвращает LOCTEXT("AimOffsetLookAt_NONE_Title", "(None)\nLookAt AimOffset")
56 Иначе
58   Объявляет — const FText BlendSpaceName = FText::FromString(BlendSpaceToCheck->GetName());
60   Объявляет — FFormatNamedArguments Args;
61   Вызывает Args.Add(TEXT("BlendSpaceName"), BlendSpaceName)
64   Если (TitleType == ENodeTitleType::ListView || TitleType == ENodeTitleType::MenuTitle)
66     Вызывает CachedNodeTitles.SetCachedTitle(TitleType, FText::Format(LOCTEXT("AimOffsetLookAtListTitle", "LookAt AimOffset '{BlendSpaceName}'"), Args), this)
68   Иначе
70     Вызывает CachedNodeTitles.SetCachedTitle(TitleType, FText::Format(LOCTEXT("AimOffsetLookAtFullTitle", "{BlendSpaceName}\nLookAt AimOffset"), Args), this)
73 Возвращает CachedNodeTitles[TitleType]
```

<a id="sym-997347"></a>

## UAnimGraphNode_AimOffsetLookAt::GetMenuActions

Source/Editor/AnimGraph/Private/AnimGraphNode_AimOffsetLookAt.cpp, строка 76 · function

```
void UAnimGraphNode_AimOffsetLookAt::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 76–133

```
78 Операция — struct GetMenuActions_Utils { static void SetNodeBlendSpace(UEdGraphNode* NewNode, bool /*bIsTemplateNode*/, TWeakObjectPtr<UBlendSpace> BlendSpace) { UAnimGraphNode_AimOffsetLookAt* BlendSpaceNode = CastChecked<UAnimGraphNode_AimOffsetLookAt>(NewNode); BlendSpaceNode->Node.SetBlendSpace(BlendSpace.Get()); } static UBlueprintNodeSpawner* MakeBlendSpaceAction(TSubclassOf<UEdGraphNode> const NodeClass, const UBlendSpace* BlendSpace) { UBlueprintNodeSpawner* NodeSpawner = nullptr; bool const bIsAimOffset = BlendSpace->IsA(UAimOffsetBlendSpace::StaticClass()) || BlendSpace->IsA(UAimOffsetBlendSpace1D::StaticClass()); if (bIsAimOffset) { NodeSpawner = UBlueprintNodeSpawner::Create(NodeClass); check(NodeSpawner != nullptr); TWeakObjectPtr<UBlendSpace> BlendSpacePtr = MakeWeakObjectPtr(const_cast<UBlendSpace*>(BlendSpace)); NodeSpawner->CustomizeNodeDelegate = UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateStatic(GetMenuActions_Utils::SetNodeBlendSpace, BlendSpacePtr); } return NodeSpawner; } }
104 Если (const UObject* RegistrarTarget = ActionRegistrar.GetActionKeyFilter())
106   Если (const UBlendSpace* TargetBlendSpace = Cast<UBlendSpace>(RegistrarTarget))
108     Если (TargetBlendSpace->IsAsset())
110       Если (UBlueprintNodeSpawner* NodeSpawner = GetMenuActions_Utils::MakeBlendSpaceAction(GetClass(), TargetBlendSpace))
112         Вызывает ActionRegistrar.AddBlueprintAction(TargetBlendSpace, NodeSpawner)
118 Иначе
120   Объявляет — UClass* NodeClass = GetClass();
121   Цикл — for (TObjectIterator<UBlendSpace> BlendSpaceIt; BlendSpaceIt; ++BlendSpaceIt)
123     Объявляет — UBlendSpace* BlendSpace = *BlendSpaceIt;
124     Если (BlendSpace->IsAsset())
126       Если (UBlueprintNodeSpawner* NodeSpawner = GetMenuActions_Utils::MakeBlendSpaceAction(NodeClass, BlendSpace))
128         Вызывает ActionRegistrar.AddBlueprintAction(BlendSpace, NodeSpawner)
```

<a id="sym-997348"></a>

## UAnimGraphNode_AimOffsetLookAt::GetMenuActions::GetMenuActions_Utils::SetNodeBlendSpace

Source/Editor/AnimGraph/Private/AnimGraphNode_AimOffsetLookAt.cpp, строка 80 · function

```
void UAnimGraphNode_AimOffsetLookAt::GetMenuActions::GetMenuActions_Utils::SetNodeBlendSpace(UEdGraphNode * NewNode,bool,TWeakObjectPtr<UBlendSpace> BlendSpace)
```

AST · строки 80–84

```
82 Объявляет — UAnimGraphNode_AimOffsetLookAt* BlendSpaceNode = CastChecked<UAnimGraphNode_AimOffsetLookAt>(NewNode);
83 Вызывает BlendSpaceNode->Node.SetBlendSpace(BlendSpace.Get())
```

<a id="sym-997349"></a>

## UAnimGraphNode_AimOffsetLookAt::GetMenuActions::GetMenuActions_Utils::MakeBlendSpaceAction

Source/Editor/AnimGraph/Private/AnimGraphNode_AimOffsetLookAt.cpp, строка 86 · function

```
UBlueprintNodeSpawner * UAnimGraphNode_AimOffsetLookAt::GetMenuActions::GetMenuActions_Utils::MakeBlendSpaceAction(TSubclassOf<UEdGraphNode> const NodeClass,const UBlendSpace * BlendSpace)
```

AST · строки 86–101

```
88 Объявляет — UBlueprintNodeSpawner* NodeSpawner = nullptr;
90 Объявляет — bool const bIsAimOffset = BlendSpace->IsA(UAimOffsetBlendSpace::StaticClass()) || BlendSpace->IsA(UAimOffsetBlendSpace1D::StaticClass());
92 Если (bIsAimOffset)
94   Записывает в NodeSpawner значение UBlueprintNodeSpawner::Create(NodeClass)
95   Вызывает check(NodeSpawner != nullptr)
97   Объявляет — TWeakObjectPtr<UBlendSpace> BlendSpacePtr = MakeWeakObjectPtr(const_cast<UBlendSpace*>(BlendSpace));
98   Записывает в NodeSpawner->CustomizeNodeDelegate значение UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateStatic(GetMenuActions_Utils::SetNodeBlendSpace, BlendSpacePtr)
100 Возвращает NodeSpawner
```

<a id="sym-997350"></a>

## UAnimGraphNode_AimOffsetLookAt::GetSignature

Source/Editor/AnimGraph/Private/AnimGraphNode_AimOffsetLookAt.cpp, строка 135 · function

```
FBlueprintNodeSignature UAnimGraphNode_AimOffsetLookAt::GetSignature() const
```

AST · строки 135–141

```
137 Объявляет — FBlueprintNodeSignature NodeSignature = Super::GetSignature();
138 Вызывает NodeSignature.AddSubObject(Node.GetBlendSpace())
140 Возвращает NodeSignature
```

<a id="sym-997351"></a>

## UAnimGraphNode_AimOffsetLookAt::SetAnimationAsset

Source/Editor/AnimGraph/Private/AnimGraphNode_AimOffsetLookAt.cpp, строка 143 · function

```
void UAnimGraphNode_AimOffsetLookAt::SetAnimationAsset(UAnimationAsset * Asset)
```

AST · строки 143–149

```
145 Если (UBlendSpace* BlendSpace = Cast<UBlendSpace>(Asset))
147   Вызывает Node.SetBlendSpace(BlendSpace)
```

<a id="sym-997352"></a>

## UAnimGraphNode_AimOffsetLookAt::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_AimOffsetLookAt.cpp, строка 151 · function

```
void UAnimGraphNode_AimOffsetLookAt::ValidateAnimNodeDuringCompilation(class USkeleton * ForSkeleton,class FCompilerResultsLog & MessageLog)
```

AST · строки 151–244

```
153 Вызывает Super::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
155 Вызывает ValidateAnimNodeDuringCompilationHelper(ForSkeleton, MessageLog, Node.GetBlendSpace(), UBlendSpace::StaticClass(), FindPin(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_AimOffsetLookAt, BlendSpace)), GET_MEMBER_NAME_CHECKED(FAnimNode_AimOffsetLookAt, BlendSpace))
157 Объявляет — UBlendSpace* BlendSpaceToCheck = Node.GetBlendSpace();
158 Объявляет — UEdGraphPin* BlendSpacePin = FindPin(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_AimOffsetLookAt, BlendSpace));
159 Если (BlendSpacePin != nullptr && BlendSpaceToCheck == nullptr)
161   Записывает в BlendSpaceToCheck значение Cast<UBlendSpace>(BlendSpacePin->DefaultObject)
164 Если (BlendSpaceToCheck)
166   Если (Cast<UAimOffsetBlendSpace>(BlendSpaceToCheck) == NULL && Cast<UAimOffsetBlendSpace1D>(BlendSpaceToCheck) == NULL)
169     Вызывает MessageLog.Error(TEXT("@@ references an invalid blend space (one that is not an aim offset)"), this)
172   Объявляет — const USkeleton* BlendSpaceSkeleton = BlendSpaceToCheck->GetSkeleton();
173   Если (BlendSpaceSkeleton)
176     Если (!BlendSpaceSkeleton->HasAnyFlags(RF_NeedPostLoad))
180       Объявляет — UEdGraphPin* SocketNamePin = FindPin(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_AimOffsetLookAt, SourceSocketName));
181       Объявляет — FName SocketNameToCheck = (SocketNamePin != nullptr) ? FName(*SocketNamePin->DefaultValue) : Node.SourceSocketName;
183       Объявляет — const FReferenceSkeleton& RefSkel = BlendSpaceSkeleton->GetReferenceSkeleton();
185       Объявляет — const bool bValidValue = SocketNamePin == nullptr && ( BlendSpaceSkeleton->FindSocket(Node.SourceSocketName) || RefSkel.FindBoneIndex(Node.SourceSocketName) != INDEX_NONE);
188       Объявляет — const bool bValidPinValue = SocketNamePin != nullptr && ( BlendSpaceSkeleton->FindSocket(FName(*SocketNamePin->DefaultValue)) || RefSkel.FindBoneIndex(FName(*SocketNamePin->DefaultValue)) != INDEX_NONE);
191       Объявляет — const bool bValidConnectedPin = SocketNamePin != nullptr && SocketNamePin->LinkedTo.Num();
193       Если (!bValidValue && !bValidPinValue && !bValidConnectedPin)
195         Объявляет — FFormatNamedArguments Args;
196         Вызывает Args.Add(TEXT("SocketName"), FText::FromName(SocketNameToCheck))
198         Объявляет — const FText Msg = FText::Format(LOCTEXT("SocketNameNotFound", "@@ - Socket {SocketName} not found in Skeleton"), Args);
199         Вызывает MessageLog.Error(*Msg.ToString(), this)
206       Объявляет — UEdGraphPin* SocketNamePin = FindPin(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_AimOffsetLookAt, PivotSocketName));
207       Объявляет — FName SocketNameToCheck = (SocketNamePin != nullptr) ? FName(*SocketNamePin->DefaultValue) : Node.PivotSocketName;
208       Объявляет — const FReferenceSkeleton& RefSkel = BlendSpaceSkeleton->GetReferenceSkeleton();
210       Объявляет — const bool bValidValue = SocketNamePin == nullptr && ( Node.PivotSocketName.IsNone() || BlendSpaceSkeleton->FindSocket(Node.PivotSocketName) || RefSkel.FindBoneIndex(Node.PivotSocketName) != INDEX_NONE);
214       Объявляет — const bool bValidPinValue = SocketNamePin != nullptr && ( BlendSpaceSkeleton->FindSocket(FName(*SocketNamePin->DefaultValue)) || RefSkel.FindBoneIndex(FName(*SocketNamePin->DefaultValue)) != INDEX_NONE);
217       Объявляет — const bool bValidConnectedPin = SocketNamePin != nullptr && SocketNamePin->LinkedTo.Num();
219       Если (!bValidValue && !bValidPinValue && !bValidConnectedPin)
221         Объявляет — FFormatNamedArguments Args;
222         Вызывает Args.Add(TEXT("SocketName"), FText::FromName(SocketNameToCheck))
224         Объявляет — const FText Msg = FText::Format(LOCTEXT("PivotSocketNameNotFound", "@@ - PivotSocket {SocketName} not found in Skeleton"), Args);
225         Вызывает MessageLog.Error(*Msg.ToString(), this)
232 Если (UAnimationSettings::Get()->bEnablePerformanceLog)
234   Если (Node.LODThreshold < 0)
236     Вызывает MessageLog.Warning(TEXT("@@ contains no LOD Threshold."), this)
240 Если (FMath::IsNearlyZero(Node.SocketAxis.SizeSquared()))
242   Вызывает MessageLog.Error(TEXT("Socket axis for node @@ is zero."), this)
```

<a id="sym-997353"></a>

## UAnimGraphNode_AimOffsetLookAt::GetNodeContextMenuActions

Source/Editor/AnimGraph/Private/AnimGraphNode_AimOffsetLookAt.cpp, строка 246 · function

```
void UAnimGraphNode_AimOffsetLookAt::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 246–257

```
248 Если (!Context->bIsDebugging)
252   Объявляет — FToolMenuSection& Section = Menu->AddSection("AnimGraphNodeBlendSpacePlayer", NSLOCTEXT("A3Nodes", "BlendSpaceHeading", "Blend Space"));
253   Вызывает Section.AddMenuEntry(FAnimGraphCommands::Get().OpenRelatedAsset)
254   Вызывает Section.AddMenuEntry(FAnimGraphCommands::Get().ConvertToAimOffsetSimple)
```

<a id="sym-997354"></a>

## UAnimGraphNode_AimOffsetLookAt::GetAllAnimationSequencesReferred

Source/Editor/AnimGraph/Private/AnimGraphNode_AimOffsetLookAt.cpp, строка 259 · function

```
void UAnimGraphNode_AimOffsetLookAt::GetAllAnimationSequencesReferred(TArray<UAnimationAsset * > & AnimationAssets) const
```

AST · строки 259–265

```
261 Если (Node.GetBlendSpace())
263   Вызывает HandleAnimReferenceCollection(Node.BlendSpace, AnimationAssets)
```

<a id="sym-997355"></a>

## UAnimGraphNode_AimOffsetLookAt::ReplaceReferredAnimations

Source/Editor/AnimGraph/Private/AnimGraphNode_AimOffsetLookAt.cpp, строка 267 · function

```
void UAnimGraphNode_AimOffsetLookAt::ReplaceReferredAnimations(const TMap<UAnimationAsset *,UAnimationAsset * > & AnimAssetReplacementMap)
```

Передаёт управление HandleAnimReferenceReplacement с аргументами Node.BlendSpace, AnimAssetReplacementMap. Сам вызов записан как отдельная инструкция.

AST · строки 267–270

```
269 Вызывает HandleAnimReferenceReplacement(Node.BlendSpace, AnimAssetReplacementMap)
```

<a id="sym-997356"></a>

## UAnimGraphNode_AimOffsetLookAt::CustomizePinData

Source/Editor/AnimGraph/Private/AnimGraphNode_AimOffsetLookAt.cpp, строка 272 · function

```
void UAnimGraphNode_AimOffsetLookAt::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

AST · строки 272–293

```
274 Вызывает Super::CustomizePinData(Pin, SourcePropertyName, ArrayIndex)
277 Объявляет — UBlendSpace * BlendSpace = GetBlendSpace();
278 Если (BlendSpace != NULL)
280   Если ((SourcePropertyName == TEXT("X")) || (SourcePropertyName == FName(*BlendSpace->GetBlendParameter(0).DisplayName)))
282     Записывает в Pin->bHidden значение true
284   Если ((SourcePropertyName == TEXT("Y")) || (SourcePropertyName == FName(*BlendSpace->GetBlendParameter(1).DisplayName)))
286     Записывает в Pin->bHidden значение true
288   Если ((SourcePropertyName == TEXT("Z")) || (SourcePropertyName == FName(*BlendSpace->GetBlendParameter(2).DisplayName)))
290     Записывает в Pin->bHidden значение true
```

<a id="sym-997357"></a>

## UAnimGraphNode_AnimDynamics::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_AnimDynamics.cpp, строка 32 · function

```
FText UAnimGraphNode_AnimDynamics::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Anim Dynamics". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает LOCTEXT("NodeTooltip", "Anim Dynamics")
```

<a id="sym-997358"></a>

## UAnimGraphNode_AnimDynamics::GetNodeCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_AnimDynamics.cpp, строка 38 · function

```
FString UAnimGraphNode_AnimDynamics::GetNodeCategory() const
```

Возвращает результат TEXT с аргументами "Animation|Dynamics". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает TEXT("Animation|Dynamics")
```

<a id="sym-997359"></a>

## UAnimGraphNode_AnimDynamics::GetOnScreenDebugInfo

Source/Editor/AnimGraph/Private/AnimGraphNode_AnimDynamics.cpp, строка 43 · function

```
void UAnimGraphNode_AnimDynamics::GetOnScreenDebugInfo(TArray<FText> & DebugInfo,FAnimNode_Base * RuntimeAnimNode,USkeletalMeshComponent * PreviewSkelMeshComp) const
```

AST · строки 43–62

```
45 Если (RuntimeAnimNode)
47   Объявляет — const FAnimNode_AnimDynamics* PreviewNode = static_cast<FAnimNode_AnimDynamics*>(RuntimeAnimNode);
49   Перебор — for(const FAnimPhysBodyDefinition& PhysicsBodyDef : PreviewNode->PhysicsBodyDefinitions)
51     Объявляет — const FName BoneName = PhysicsBodyDef.BoundBone.BoneName;
52     Объявляет — const int32 SkelBoneIndex = PreviewSkelMeshComp->GetBoneIndex(BoneName);
53     Если (SkelBoneIndex != INDEX_NONE)
55       Объявляет — FTransform BoneTransform = PreviewSkelMeshComp->GetBoneTransform(SkelBoneIndex);
56       Вызывает DebugInfo.Add(FText::Format(LOCTEXT("DebugOnScreenName", "Anim Dynamics (Bone:{0})"), FText::FromName(BoneName)))
57       Вызывает DebugInfo.Add(FText::Format(LOCTEXT("DebugOnScreenTranslation", "    Translation: {0}"), FText::FromString(BoneTransform.GetTranslation().ToString())))
58       Вызывает DebugInfo.Add(FText::Format(LOCTEXT("DebugOnScreenRotation", "    Rotation: {0}"), FText::FromString(BoneTransform.Rotator().ToString())))
```

<a id="sym-997360"></a>

## UAnimGraphNode_AnimDynamics::GetControllerDescription

Source/Editor/AnimGraph/Private/AnimGraphNode_AnimDynamics.cpp, строка 64 · function

```
FText UAnimGraphNode_AnimDynamics::GetControllerDescription() const
```

Возвращает результат LOCTEXT с аргументами "Description", "Anim Dynamics". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает LOCTEXT("Description", "Anim Dynamics")
```

<a id="sym-997361"></a>

## UAnimGraphNode_AnimDynamics::CustomizeDetails

Source/Editor/AnimGraph/Private/AnimGraphNode_AnimDynamics.cpp, строка 69 · function

```
void UAnimGraphNode_AnimDynamics::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 69–114

```
71 Вызывает Super::CustomizeDetails(DetailBuilder)
73 Объявляет — TSharedRef<IPropertyHandle> PreviewFlagHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UAnimGraphNode_AnimDynamics, bPreviewLive));
75 Объявляет — IDetailCategoryBuilder& PreviewCategory = DetailBuilder.EditCategory(TEXT("Preview"));
76 Вызывает PreviewCategory.AddProperty(PreviewFlagHandle)
78 Объявляет — FDetailWidgetRow& WidgetRow = PreviewCategory.AddCustomRow(LOCTEXT("ResetButtonRow", "Reset"));
80 Операция — WidgetRow [ SNew(SButton) .Text(LOCTEXT("ResetButtonText", "Reset Simulation")) .ToolTipText(LOCTEXT("ResetButtonToolTip", "Resets the simulation for this node")) .OnClicked(FOnClicked::CreateStatic(&UAnimGraphNode_AnimDynamics::ResetButtonClicked, &DetailBuilder)) ]
89 Объявляет — IDetailCategoryBuilder& PhysicsParametersCategory = DetailBuilder.EditCategory(TEXT("PhysicsParameters"));
90 Объявляет — TSharedRef< IPropertyHandle > PhysicsBodyDefinitionsProperty = DetailBuilder.GetProperty("Node.PhysicsBodyDefinitions", GetClass());
91 Если (PhysicsBodyDefinitionsProperty->AsArray().IsValid())
93   Объявляет — TSharedRef<FDetailArrayBuilder> PropertyBuilder = MakeShared<FDetailArrayBuilder>(PhysicsBodyDefinitionsProperty, /*InGenerateHeader*/ true, /*InDisplayResetToDefault*/ true, /*InDisplayElementNum*/ true);
94   Вызывает PropertyBuilder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateUObject(this, &UAnimGraphNode_AnimDynamics::OnPhysicsBodyDefCustomizeDetails, &DetailBuilder))
95   Вызывает PhysicsParametersCategory.AddCustomBuilder(PropertyBuilder, false)
100 Объявляет — uint32 SortOrder = 0;
101 Вызывает DetailBuilder.EditCategory("Preview").SetSortOrder(SortOrder++)
102 Вызывает DetailBuilder.EditCategory("Setup").SetSortOrder(SortOrder++)
103 Вызывает DetailBuilder.EditCategory("PhysicsParameters").SetSortOrder(SortOrder++)
104 Вызывает DetailBuilder.EditCategory("Settings").SetSortOrder(SortOrder++)
105 Вызывает DetailBuilder.EditCategory("SphericalLimit").SetSortOrder(SortOrder++)
106 Вызывает DetailBuilder.EditCategory("PlanarLimit").SetSortOrder(SortOrder++)
107 Вызывает DetailBuilder.EditCategory("Forces").SetSortOrder(SortOrder++)
108 Вызывает DetailBuilder.EditCategory("Wind").SetSortOrder(SortOrder++)
109 Вызывает DetailBuilder.EditCategory("Retargetting").SetSortOrder(SortOrder++)
110 Вызывает DetailBuilder.EditCategory("Performance").SetSortOrder(SortOrder++)
111 Вызывает DetailBuilder.EditCategory("Functions").SetSortOrder(SortOrder++)
112 Вызывает DetailBuilder.EditCategory("Alpha").SetSortOrder(SortOrder++)
```

<a id="sym-997362"></a>

## UAnimGraphNode_AnimDynamics::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_AnimDynamics.cpp, строка 116 · function

```
void UAnimGraphNode_AnimDynamics::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

Передаёт управление Super::ValidateAnimNodeDuringCompilation с аргументами ForSkeleton, MessageLog. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает Super::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
```

<a id="sym-997363"></a>

## UAnimGraphNode_AnimDynamics::UpdatePreviewDynamicsNode

Source/Editor/AnimGraph/Private/AnimGraphNode_AnimDynamics.cpp, строка 121 · function

```
void UAnimGraphNode_AnimDynamics::UpdatePreviewDynamicsNode(const int32 PhysicsBodyIndex)
```

AST · строки 121–133

```
125 Если (FAnimNode_AnimDynamics* const ActivePreviewNode = GetPreviewDynamicsNode())
127   Если (ActivePreviewNode->PhysicsBodyDefinitions.IsValidIndex(PhysicsBodyIndex) && Node.PhysicsBodyDefinitions.IsValidIndex(PhysicsBodyIndex))
129     Записывает в ActivePreviewNode->PhysicsBodyDefinitions[PhysicsBodyIndex] значение Node.PhysicsBodyDefinitions[PhysicsBodyIndex]
130     Вызывает ResetSim()
```

<a id="sym-997364"></a>

## UAnimGraphNode_AnimDynamics::GetEditorMode

Source/Editor/AnimGraph/Private/AnimGraphNode_AnimDynamics.cpp, строка 135 · function

```
FEditorModeID UAnimGraphNode_AnimDynamics::GetEditorMode() const
```

AST · строки 135–138

```
137 Возвращает AnimNodeEditModes::AnimDynamics
```

<a id="sym-997365"></a>

## UAnimGraphNode_AnimDynamics::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_AnimDynamics.cpp, строка 140 · function

```
FText UAnimGraphNode_AnimDynamics::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 140–179

```
142 Объявляет — FFormatNamedArguments Arguments;
143 Вызывает Arguments.Add(TEXT("ControllerDescription"), GetControllerDescription())
144 Вызывает Arguments.Add(TEXT("BoundBoneName"), FText::FromName(Node.BoundBone.BoneName))
145 Если (Node.bChain)
147   Вызывает Arguments.Add(TEXT("ChainEndBoneName"), FText::FromName(Node.ChainEnd.BoneName))
150 Если (TitleType == ENodeTitleType::ListView || TitleType == ENodeTitleType::MenuTitle)
152   Если (Node.BoundBone.BoneName == NAME_None || (Node.bChain && Node.ChainEnd.BoneName == NAME_None))
154     Возвращает GetControllerDescription()
157   Если (Node.bChain)
159     Вызывает CachedNodeTitles.SetCachedTitle(TitleType, FText::Format(LOCTEXT("AnimDynamicsNodeTitleSmallChain", "{ControllerDescription} - Chain: {BoundBoneName} -> {ChainEndBoneName}"), Arguments), this)
161   Иначе
163     Вызывает CachedNodeTitles.SetCachedTitle(TitleType, FText::Format(LOCTEXT("AnimDynamicsNodeTitleSmall", "{ControllerDescription} - Bone: {BoundBoneName}"), Arguments), this)
166 Иначе
168   Если (Node.bChain)
170     Вызывает CachedNodeTitles.SetCachedTitle(TitleType, FText::Format(LOCTEXT("AnimDynamicsNodeTitleLargeChain", "{ControllerDescription}\nChain: {BoundBoneName} -> {ChainEndBoneName}"), Arguments), this)
172   Иначе
174     Вызывает CachedNodeTitles.SetCachedTitle(TitleType, FText::Format(LOCTEXT("AnimDynamicsNodeTitleLarge", "{ControllerDescription}\nBone: {BoundBoneName}"), Arguments), this)
178 Возвращает CachedNodeTitles[TitleType]
```

<a id="sym-997366"></a>

## UAnimGraphNode_AnimDynamics::GetSkeleton

Source/Editor/AnimGraph/Private/AnimGraphNode_AnimDynamics.cpp, строка 182 · function

```
USkeleton * UAnimGraphNode_AnimDynamics::GetSkeleton() const
```

AST · строки 182–192

```
184 Объявляет — USkeleton* Skeleton = nullptr;
186 Если (UAnimBlueprint* const AnimBlueprint = Cast<UAnimBlueprint>(FBlueprintEditorUtils::FindBlueprintForNode(this)))
188   Записывает в Skeleton значение AnimBlueprint->TargetSkeleton
191 Возвращает Skeleton
```

<a id="sym-997367"></a>

## UAnimGraphNode_AnimDynamics::PostEditChangeProperty

Source/Editor/AnimGraph/Private/AnimGraphNode_AnimDynamics.cpp, строка 194 · function

```
void UAnimGraphNode_AnimDynamics::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 194–230

```
196 Объявляет — bool bShouldRebuildChain = false;
198 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FAnimNode_AnimDynamics, ChainEnd))
201   Если (Node.bChain)
203     Записывает в Node.ChainEnd значение Node.PhysicsBodyDefinitions[0].BoundBone
205   Иначе
207     Записывает в Node.ChainEnd.BoneName значение NAME_None
210   Записывает в bShouldRebuildChain значение true
213 Обновляет bShouldRebuildChain операцией |= с (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FBoneReference, BoneName))
215 Если (USkeleton* const Skeleton = GetSkeleton())
217   Если (bShouldRebuildChain)
220     Вызывает Node.UpdateChainPhysicsBodyDefinitions(Skeleton->GetReferenceSkeleton())
222   Иначе
225     Вызывает Node.ValidateChainPhysicsBodyDefinitions(Skeleton->GetReferenceSkeleton())
229 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-997368"></a>

## UAnimGraphNode_AnimDynamics::PostLoad

Source/Editor/AnimGraph/Private/AnimGraphNode_AnimDynamics.cpp, строка 232 · function

```
void UAnimGraphNode_AnimDynamics::PostLoad()
```

Передаёт управление Super::PostLoad без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 232–235

```
234 Вызывает Super::PostLoad()
```

<a id="sym-997369"></a>

## UAnimGraphNode_AnimDynamics::ResetSim

Source/Editor/AnimGraph/Private/AnimGraphNode_AnimDynamics.cpp, строка 237 · function

```
void UAnimGraphNode_AnimDynamics::ResetSim()
```

AST · строки 237–244

```
239 Объявляет — FAnimNode_AnimDynamics* PreviewNode = GetPreviewDynamicsNode();
240 Если (PreviewNode)
242   Вызывает PreviewNode->RequestInitialise(ETeleportType::ResetPhysics)
```

<a id="sym-997370"></a>

## UAnimGraphNode_AnimDynamics::GetPreviewDynamicsNode

Source/Editor/AnimGraph/Private/AnimGraphNode_AnimDynamics.cpp, строка 246 · function

```
FAnimNode_AnimDynamics * UAnimGraphNode_AnimDynamics::GetPreviewDynamicsNode() const
```

AST · строки 246–249

```
248 Возвращает GetDebuggedAnimNode<FAnimNode_AnimDynamics>()
```

<a id="sym-997371"></a>

## UAnimGraphNode_AnimDynamics::ResetButtonClicked

Source/Editor/AnimGraph/Private/AnimGraphNode_AnimDynamics.cpp, строка 251 · function

```
FReply UAnimGraphNode_AnimDynamics::ResetButtonClicked(IDetailLayoutBuilder * DetailLayoutBuilder)
```

AST · строки 251–263

```
253 Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjectsList = DetailLayoutBuilder->GetSelectedObjects();
254 Перебор — for(TWeakObjectPtr<UObject> Object : SelectedObjectsList)
256   Если (UAnimGraphNode_AnimDynamics* AnimDynamicsNode = Cast<UAnimGraphNode_AnimDynamics>(Object.Get()))
258     Вызывает AnimDynamicsNode->ResetSim()
262 Возвращает FReply::Handled()
```

<a id="sym-997372"></a>

## UAnimGraphNode_AnimDynamics::Serialize

Source/Editor/AnimGraph/Private/AnimGraphNode_AnimDynamics.cpp, строка 265 · function

```
void UAnimGraphNode_AnimDynamics::Serialize(FArchive & Ar)
```

AST · строки 265–300

```
267 Вызывает Super::Serialize(Ar)
269 Вызывает Ar.UsingCustomVersion(FAnimationCustomVersion::GUID)
271 Объявляет — const int32 CustomAnimVersion = Ar.CustomVer(FAnimationCustomVersion::GUID);
273 Если (CustomAnimVersion < FAnimationCustomVersion::AnimDynamicsAddAngularOffsets)
275   Объявляет — FAnimPhysConstraintSetup& ConSetup = Node.ConstraintSetup_DEPRECATED;
276   Записывает в ConSetup.AngularLimitsMin значение FVector(-ConSetup.AngularXAngle_DEPRECATED, -ConSetup.AngularYAngle_DEPRECATED, -ConSetup.AngularZAngle_DEPRECATED)
277   Записывает в ConSetup.AngularLimitsMax значение FVector(ConSetup.AngularXAngle_DEPRECATED, ConSetup.AngularYAngle_DEPRECATED, ConSetup.AngularZAngle_DEPRECATED)
280 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
282 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::GravityOverrideDefinedInWorldSpace)
284   Записывает в Node.bGravityOverrideInSimSpace значение true
287 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::AnimDynamicsEditableChainParameters)
290   Вызывает Node.PhysicsBodyDefinitions.Reset()
291   Объявляет — FAnimPhysBodyDefinition PhysBodyDef;
292   Записывает в PhysBodyDef.BoundBone значение Node.BoundBone
293   Записывает в PhysBodyDef.BoxExtents значение Node.BoxExtents_DEPRECATED
294   Записывает в PhysBodyDef.LocalJointOffset значение -Node.LocalJointOffset_DEPRECATED
295   Записывает в PhysBodyDef.ConstraintSetup значение Node.ConstraintSetup_DEPRECATED
296   Записывает в PhysBodyDef.CollisionType значение Node.CollisionType_DEPRECATED
297   Записывает в PhysBodyDef.SphereCollisionRadius значение Node.SphereCollisionRadius_DEPRECATED
298   Вызывает Node.PhysicsBodyDefinitions.Add(PhysBodyDef)
```

<a id="sym-997373"></a>

## UAnimGraphNode_AnimDynamics::OnPhysicsBodyDefCustomizeDetails

Source/Editor/AnimGraph/Private/AnimGraphNode_AnimDynamics.cpp, строка 302 · function

```
void UAnimGraphNode_AnimDynamics::OnPhysicsBodyDefCustomizeDetails(TSharedRef<IPropertyHandle> ElementProperty,int32 ElementIndex,IDetailChildrenBuilder & ChildrenBuilder,IDetailLayoutBuilder * DetailLayout)
```

AST · строки 302–330

```
304 Объявляет — TSharedPtr<IPropertyHandle> BoundBoneProperty = ElementProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimPhysBodyDefinition, BoundBone));
307 Объявляет — FName BoneName;
309 Если (BoundBoneProperty)
311   Объявляет — TSharedPtr<IPropertyHandle> BoundBoneNameProperty = BoundBoneProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBoneReference, BoneName));
312   Если (BoundBoneNameProperty)
314     Вызывает BoundBoneNameProperty->GetValue(BoneName)
317   Вызывает DetailLayout->HideProperty(BoundBoneProperty)
318   Объявляет — IDetailPropertyRow& Row = ChildrenBuilder.AddProperty(ElementProperty);
321   Операция — Row.CustomWidget(true) .NameContent() [ SNew(STextBlock) .Text_Lambda([this, ElementIndex]() -> FText { return this->BodyDefinitionUINameString(ElementIndex); }) ]
329 Вызывает ElementProperty->SetOnChildPropertyValueChanged(FSimpleDelegate::CreateLambda([this, ElementIndex]() { this->UpdatePreviewDynamicsNode(ElementIndex); }))
```

<a id="sym-997374"></a>

## UAnimGraphNode_AnimDynamics::OnPhysicsBodyDefCustomizeDetails::__anon6c9ce6150102

Source/Editor/AnimGraph/Private/AnimGraphNode_AnimDynamics.cpp, строка 325 · function

```
FText UAnimGraphNode_AnimDynamics::OnPhysicsBodyDefCustomizeDetails::__anon6c9ce6150102()
```

Лямбда AST · строки 325–325

```
325 Захват лямбды — [this, ElementIndex]
325 Возвращает this->BodyDefinitionUINameString(ElementIndex)
```

<a id="sym-997375"></a>

## UAnimGraphNode_AnimDynamics::OnPhysicsBodyDefCustomizeDetails::__anon6c9ce6150202

Source/Editor/AnimGraph/Private/AnimGraphNode_AnimDynamics.cpp, строка 329 · function

```
UAnimGraphNode_AnimDynamics::OnPhysicsBodyDefCustomizeDetails::__anon6c9ce6150202()
```

Лямбда AST · строки 329–329

```
329 Захват лямбды — [this, ElementIndex]
329 Вызывает this->UpdatePreviewDynamicsNode(ElementIndex)
```

<a id="sym-997376"></a>

## UAnimGraphNode_AnimDynamics::BodyDefinitionUINameString

Source/Editor/AnimGraph/Private/AnimGraphNode_AnimDynamics.cpp, строка 332 · function

```
FText UAnimGraphNode_AnimDynamics::BodyDefinitionUINameString(const uint32 BodyIndex) const
```

AST · строки 332–341

```
334 Если (Node.PhysicsBodyDefinitions.IsValidIndex(BodyIndex))
336   Объявляет — const FName BoneName = Node.PhysicsBodyDefinitions[BodyIndex].BoundBone.BoneName;
337   Возвращает FText::Format(INVTEXT("[{0}] {1}"), FText::AsNumber(BodyIndex), FText::FromName(BoneName))
340 Возвращает FText::GetEmpty()
```

<a id="sym-997377"></a>

## UAnimGraphNode_ApplyAdditive::UAnimGraphNode_ApplyAdditive

Source/Editor/AnimGraph/Private/AnimGraphNode_ApplyAdditive.cpp, строка 19 · function

```
UAnimGraphNode_ApplyAdditive::UAnimGraphNode_ApplyAdditive(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–22

```
20 Инициализирует — : Super(ObjectInitializer)
21 Пустое тело функции.
```

<a id="sym-997378"></a>

## UAnimGraphNode_ApplyAdditive::GetNodeTitleColor

Source/Editor/AnimGraph/Private/AnimGraphNode_ApplyAdditive.cpp, строка 24 · function

```
FLinearColor UAnimGraphNode_ApplyAdditive::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.75f, 0.75f, 0.75f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает FLinearColor(0.75f, 0.75f, 0.75f)
```

<a id="sym-997379"></a>

## UAnimGraphNode_ApplyAdditive::Serialize

Source/Editor/AnimGraph/Private/AnimGraphNode_ApplyAdditive.cpp, строка 29 · function

```
void UAnimGraphNode_ApplyAdditive::Serialize(FArchive & Ar)
```

AST · строки 29–45

```
32 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
33 Если (Ar.IsLoading())
35   Объявляет — const int32 CustomVersion = Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID);
36   Если (CustomVersion < FFortniteMainBranchObjectVersion::ChangeDefaultAlphaBlendType)
40     Записывает в Node.AlphaBoolBlend.BlendOption значение EAlphaBlendOption::Linear
44 Вызывает Super::Serialize(Ar)
```

<a id="sym-997380"></a>

## UAnimGraphNode_ApplyAdditive::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_ApplyAdditive.cpp, строка 47 · function

```
FText UAnimGraphNode_ApplyAdditive::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_ApplyAdditive_Tooltip", "Apply additive animation to normal pose". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает LOCTEXT("AnimGraphNode_ApplyAdditive_Tooltip", "Apply additive animation to normal pose")
```

<a id="sym-997381"></a>

## UAnimGraphNode_ApplyAdditive::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_ApplyAdditive.cpp, строка 52 · function

```
FText UAnimGraphNode_ApplyAdditive::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_ApplyAdditive_Title", "Apply Additive". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает LOCTEXT("AnimGraphNode_ApplyAdditive_Title", "Apply Additive")
```

<a id="sym-997382"></a>

## UAnimGraphNode_ApplyAdditive::CustomizePinData

Source/Editor/AnimGraph/Private/AnimGraphNode_ApplyAdditive.cpp, строка 57 · function

```
void UAnimGraphNode_ApplyAdditive::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

AST · строки 57–85

```
59 Вызывает Super::CustomizePinData(Pin, SourcePropertyName, ArrayIndex)
61 Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_ApplyAdditive, Alpha))
63   Записывает в Pin->bHidden значение (Node.AlphaInputType != EAnimAlphaInputType::Float)
65   Если (!Pin->bHidden)
67     Записывает в Pin->PinFriendlyName значение Node.AlphaScaleBias.GetFriendlyName(Node.AlphaScaleBiasClamp.GetFriendlyName(Pin->PinFriendlyName))
71 Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_ApplyAdditive, bAlphaBoolEnabled))
73   Записывает в Pin->bHidden значение (Node.AlphaInputType != EAnimAlphaInputType::Bool)
76 Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_ApplyAdditive, AlphaCurveName))
78   Записывает в Pin->bHidden значение (Node.AlphaInputType != EAnimAlphaInputType::Curve)
80   Если (!Pin->bHidden)
82     Записывает в Pin->PinFriendlyName значение Node.AlphaScaleBiasClamp.GetFriendlyName(Pin->PinFriendlyName)
```

<a id="sym-997383"></a>

## UAnimGraphNode_ApplyAdditive::PostEditChangeProperty

Source/Editor/AnimGraph/Private/AnimGraphNode_ApplyAdditive.cpp, строка 87 · function

```
void UAnimGraphNode_ApplyAdditive::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 87–149

```
89 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : NAME_None);
92 Если ((PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_ApplyAdditive, AlphaScaleBias)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, bMapRange)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputRange, Min)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputRange, Max)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, Scale)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, Bias)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, bClampResult)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, ClampMin)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, ClampMax)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, bInterpResult)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, InterpSpeedIncreasing)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, InterpSpeedDecreasing)))
105   Вызывает ReconstructNode()
108 Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_ApplyAdditive, AlphaInputType))
110   Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeAlphaInputType", "Change Alpha Input Type"));
111   Вызывает Modify()
114   Цикл — for (int32 PinIndex = 0; PinIndex < Pins.Num(); ++PinIndex)
116     Объявляет — UEdGraphPin* Pin = Pins[PinIndex];
117     Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_ApplyAdditive, Alpha))
119       Если (Node.AlphaInputType != EAnimAlphaInputType::Float)
121         Вызывает Pin->BreakAllPinLinks()
122         Вызывает RemoveBindings(Pin->PinName)
125     Иначе
125       Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_ApplyAdditive, bAlphaBoolEnabled))
127         Если (Node.AlphaInputType != EAnimAlphaInputType::Bool)
129           Вызывает Pin->BreakAllPinLinks()
130           Вызывает RemoveBindings(Pin->PinName)
133       Иначе
133         Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_ApplyAdditive, AlphaCurveName))
135           Если (Node.AlphaInputType != EAnimAlphaInputType::Curve)
137             Вызывает Pin->BreakAllPinLinks()
138             Вызывает RemoveBindings(Pin->PinName)
143   Вызывает ReconstructNode()
145   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
148 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-997384"></a>

## UAnimGraphNode_ApplyAdditive::CustomizeDetails

Source/Editor/AnimGraph/Private/AnimGraphNode_ApplyAdditive.cpp, строка 151 · function

```
void UAnimGraphNode_ApplyAdditive::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 151–179

```
153 Вызывает Super::CustomizeDetails(DetailBuilder)
155 Объявляет — TSharedRef<IPropertyHandle> NodeHandle = DetailBuilder.GetProperty(FName(TEXT("Node")), GetClass());
157 Если (Node.AlphaInputType != EAnimAlphaInputType::Bool)
159   Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_ApplyAdditive, bAlphaBoolEnabled)))
160   Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_ApplyAdditive, AlphaBoolBlend)))
163 Если (Node.AlphaInputType != EAnimAlphaInputType::Float)
165   Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_ApplyAdditive, Alpha)))
166   Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_ApplyAdditive, AlphaScaleBias)))
169 Если (Node.AlphaInputType != EAnimAlphaInputType::Curve)
171   Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_ApplyAdditive, AlphaCurveName)))
174 Если ((Node.AlphaInputType != EAnimAlphaInputType::Float) && (Node.AlphaInputType != EAnimAlphaInputType::Curve))
177   Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_ApplyAdditive, AlphaScaleBiasClamp)))
```

<a id="sym-997385"></a>

## UAnimGraphNode_ApplyAdditive::GetNodeCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_ApplyAdditive.cpp, строка 181 · function

```
FString UAnimGraphNode_ApplyAdditive::GetNodeCategory() const
```

Возвращает результат TEXT с аргументами "Animation|Blends". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–185

```
183 Возвращает TEXT("Animation|Blends")
```

<a id="sym-997386"></a>

## UAnimGraphNode_ApplyAdditive::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_ApplyAdditive.cpp, строка 187 · function

```
void UAnimGraphNode_ApplyAdditive::ValidateAnimNodeDuringCompilation(class USkeleton * ForSkeleton,class FCompilerResultsLog & MessageLog)
```

AST · строки 187–198

```
189 Вызывает Super::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
191 Если (UAnimationSettings::Get()->bEnablePerformanceLog)
193   Если (Node.LODThreshold < 0)
195     Вызывает MessageLog.Warning(TEXT("@@ contains no LOD Threshold."), this)
```

<a id="sym-997387"></a>

## UAnimGraphNode_ApplyLimits::UAnimGraphNode_ApplyLimits

Source/Editor/AnimGraph/Private/AnimGraphNode_ApplyLimits.cpp, строка 15 · function

```
UAnimGraphNode_ApplyLimits::UAnimGraphNode_ApplyLimits(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–18

```
16 Инициализирует — : Super(ObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-997388"></a>

## UAnimGraphNode_ApplyLimits::GetControllerDescription

Source/Editor/AnimGraph/Private/AnimGraphNode_ApplyLimits.cpp, строка 20 · function

```
FText UAnimGraphNode_ApplyLimits::GetControllerDescription() const
```

Возвращает результат LOCTEXT с аргументами "ApplyLimits", "Apply Limits". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает LOCTEXT("ApplyLimits", "Apply Limits")
```

<a id="sym-997389"></a>

## UAnimGraphNode_ApplyLimits::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_ApplyLimits.cpp, строка 25 · function

```
FText UAnimGraphNode_ApplyLimits::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_ApplyLimits_Tooltip", "Apply Limits.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает LOCTEXT("AnimGraphNode_ApplyLimits_Tooltip", "Apply Limits.")
```

<a id="sym-997390"></a>

## UAnimGraphNode_ApplyLimits::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_ApplyLimits.cpp, строка 30 · function

```
FText UAnimGraphNode_ApplyLimits::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат GetControllerDescription без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает GetControllerDescription()
```

<a id="sym-997391"></a>

## UAnimGraphNode_ApplyLimits::Draw

Source/Editor/AnimGraph/Private/AnimGraphNode_ApplyLimits.cpp, строка 35 · function

```
void UAnimGraphNode_ApplyLimits::Draw(FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * PreviewSkelMeshComp) const
```

Передаёт управление DrawAngularLimits с аргументами PDI, PreviewSkelMeshComp, Node. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает DrawAngularLimits(PDI, PreviewSkelMeshComp, Node)
```

<a id="sym-997392"></a>

## UAnimGraphNode_ApplyLimits::DrawAngularLimits

Source/Editor/AnimGraph/Private/AnimGraphNode_ApplyLimits.cpp, строка 40 · function

```
void UAnimGraphNode_ApplyLimits::DrawAngularLimits(FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * SkelMeshComp,const FAnimNode_ApplyLimits & NodeToVisualize) const
```

AST · строки 40–71

```
42 Перебор — for(const FAngularRangeLimit& AngularRangeLimit : NodeToVisualize.AngularRangeLimits)
44   Объявляет — const int32 BoneIndex = SkelMeshComp->GetBoneIndex(AngularRangeLimit.Bone.BoneName);
45   Если (BoneIndex != INDEX_NONE)
47     Объявляет — FTransform JointTransform = SkelMeshComp->GetBoneTransform(BoneIndex);
49     Объявляет — FVector XAxis = JointTransform.GetUnitAxis(EAxis::X);
50     Объявляет — FVector YAxis = JointTransform.GetUnitAxis(EAxis::Y);
51     Объявляет — FVector ZAxis = JointTransform.GetUnitAxis(EAxis::Z);
53     Объявляет — const FVector& MinAngles = AngularRangeLimit.LimitMin;
54     Объявляет — const FVector& MaxAngles = AngularRangeLimit.LimitMax;
55     Объявляет — FVector AngleRange = MaxAngles - MinAngles;
56     Объявляет — FVector Middle = MinAngles + AngleRange * 0.5f;
58     Объявляет — FTransform XAxisConeTM(YAxis, XAxis ^ YAxis, XAxis, JointTransform.GetTranslation());
59     Вызывает XAxisConeTM.SetRotation(FQuat(XAxis, FMath::DegreesToRadians(-Middle.X)) * XAxisConeTM.GetRotation())
60     Вызывает DrawCone(PDI, FScaleMatrix(30.0f) * XAxisConeTM.ToMatrixWithScale(), static_cast<float>(FMath::DegreesToRadians(AngleRange.X / 2.0)), 0.0f, 24, false, FLinearColor::Red, GEngine->ConstraintLimitMaterialX->GetRenderProxy(), SDPG_World)
62     Объявляет — FTransform YAxisConeTM(ZAxis, YAxis ^ ZAxis, YAxis, JointTransform.GetTranslation());
63     Вызывает YAxisConeTM.SetRotation(FQuat(YAxis, FMath::DegreesToRadians(Middle.Y)) * YAxisConeTM.GetRotation())
64     Вызывает DrawCone(PDI, FScaleMatrix(30.0f) * YAxisConeTM.ToMatrixWithScale(), static_cast<float>(FMath::DegreesToRadians(AngleRange.Y / 2.0)), 0.0f, 24, false, FLinearColor::Green, GEngine->ConstraintLimitMaterialY->GetRenderProxy(), SDPG_World)
66     Объявляет — FTransform ZAxisConeTM(XAxis, ZAxis ^ XAxis, ZAxis, JointTransform.GetTranslation());
67     Вызывает ZAxisConeTM.SetRotation(FQuat(ZAxis, FMath::DegreesToRadians(Middle.Z)) * ZAxisConeTM.GetRotation())
68     Вызывает DrawCone(PDI, FScaleMatrix(30.0f) * ZAxisConeTM.ToMatrixWithScale(), static_cast<float>(FMath::DegreesToRadians(AngleRange.Z / 2.0)), 0.0f, 24, false, FLinearColor::Blue, GEngine->ConstraintLimitMaterialZ->GetRenderProxy(), SDPG_World)
```

<a id="sym-997393"></a>

## UAnimGraphNode_ApplyLimits::PostEditChangeProperty

Source/Editor/AnimGraph/Private/AnimGraphNode_ApplyLimits.cpp, строка 73 · function

```
void UAnimGraphNode_ApplyLimits::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 73–84

```
75 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
77 Объявляет — FName PropertyName = (PropertyChangedEvent.Property != NULL) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
78 Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAnimNode_ApplyLimits, AngularRangeLimits))
80   Вызывает Node.RecalcLimits()
82   Вызывает ReconstructNode()
```

<a id="sym-997394"></a>

## UAnimGraphNode_ApplyMeshSpaceAdditive::UAnimGraphNode_ApplyMeshSpaceAdditive

Source/Editor/AnimGraph/Private/AnimGraphNode_ApplyMeshSpaceAdditive.cpp, строка 20 · function

```
UAnimGraphNode_ApplyMeshSpaceAdditive::UAnimGraphNode_ApplyMeshSpaceAdditive(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–23

```
21 Инициализирует — : Super(ObjectInitializer)
22 Пустое тело функции.
```

<a id="sym-997395"></a>

## UAnimGraphNode_ApplyMeshSpaceAdditive::GetNodeTitleColor

Source/Editor/AnimGraph/Private/AnimGraphNode_ApplyMeshSpaceAdditive.cpp, строка 25 · function

```
FLinearColor UAnimGraphNode_ApplyMeshSpaceAdditive::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.75f, 0.75f, 0.75f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает FLinearColor(0.75f, 0.75f, 0.75f)
```

<a id="sym-997396"></a>

## UAnimGraphNode_ApplyMeshSpaceAdditive::Serialize

Source/Editor/AnimGraph/Private/AnimGraphNode_ApplyMeshSpaceAdditive.cpp, строка 30 · function

```
void UAnimGraphNode_ApplyMeshSpaceAdditive::Serialize(FArchive & Ar)
```

AST · строки 30–46

```
33 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
34 Если (Ar.IsLoading())
36   Объявляет — const int32 CustomVersion = Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID);
37   Если (CustomVersion < FFortniteMainBranchObjectVersion::ChangeDefaultAlphaBlendType)
41     Записывает в Node.AlphaBoolBlend.BlendOption значение EAlphaBlendOption::Linear
45 Вызывает Super::Serialize(Ar)
```

<a id="sym-997397"></a>

## UAnimGraphNode_ApplyMeshSpaceAdditive::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_ApplyMeshSpaceAdditive.cpp, строка 48 · function

```
FText UAnimGraphNode_ApplyMeshSpaceAdditive::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_ApplyMeshSpaceAdditive_Tooltip", "Apply mesh space additive animation to normal pose". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает LOCTEXT("AnimGraphNode_ApplyMeshSpaceAdditive_Tooltip", "Apply mesh space additive animation to normal pose")
```

<a id="sym-997398"></a>

## UAnimGraphNode_ApplyMeshSpaceAdditive::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_ApplyMeshSpaceAdditive.cpp, строка 53 · function

```
FText UAnimGraphNode_ApplyMeshSpaceAdditive::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_ApplyMeshSpaceAdditive_Title", "Apply Mesh Space Additive". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает LOCTEXT("AnimGraphNode_ApplyMeshSpaceAdditive_Title", "Apply Mesh Space Additive")
```

<a id="sym-997399"></a>

## UAnimGraphNode_ApplyMeshSpaceAdditive::CustomizePinData

Source/Editor/AnimGraph/Private/AnimGraphNode_ApplyMeshSpaceAdditive.cpp, строка 58 · function

```
void UAnimGraphNode_ApplyMeshSpaceAdditive::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

AST · строки 58–84

```
60 Вызывает Super::CustomizePinData(Pin, SourcePropertyName, ArrayIndex)
62 Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_ApplyMeshSpaceAdditive, Alpha))
64   Записывает в Pin->bHidden значение Node.AlphaInputType != EAnimAlphaInputType::Float
66   Если (!Pin->bHidden)
68     Записывает в Pin->PinFriendlyName значение Node.AlphaScaleBiasClamp.GetFriendlyName(Node.AlphaScaleBias.GetFriendlyName(Pin->PinFriendlyName))
71 Иначе
71   Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_ApplyMeshSpaceAdditive, bAlphaBoolEnabled))
73     Записывает в Pin->bHidden значение Node.AlphaInputType != EAnimAlphaInputType::Bool
75   Иначе
75     Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_ApplyMeshSpaceAdditive, AlphaCurveName))
77       Записывает в Pin->bHidden значение Node.AlphaInputType != EAnimAlphaInputType::Curve
79       Если (!Pin->bHidden)
81         Записывает в Pin->PinFriendlyName значение Node.AlphaScaleBiasClamp.GetFriendlyName(Pin->PinFriendlyName)
```

<a id="sym-997400"></a>

## UAnimGraphNode_ApplyMeshSpaceAdditive::CustomizeDetails

Source/Editor/AnimGraph/Private/AnimGraphNode_ApplyMeshSpaceAdditive.cpp, строка 86 · function

```
void UAnimGraphNode_ApplyMeshSpaceAdditive::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 86–113

```
88 Вызывает Super::CustomizeDetails(DetailBuilder)
90 Объявляет — TSharedRef<IPropertyHandle> NodeHandle = DetailBuilder.GetProperty(FName(TEXT("Node")), GetClass());
92 Если (Node.AlphaInputType != EAnimAlphaInputType::Bool)
94   Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_ApplyMeshSpaceAdditive, bAlphaBoolEnabled)))
95   Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_ApplyMeshSpaceAdditive, AlphaBoolBlend)))
98 Если (Node.AlphaInputType != EAnimAlphaInputType::Float)
100   Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_ApplyMeshSpaceAdditive, Alpha)))
101   Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_ApplyMeshSpaceAdditive, AlphaScaleBias)))
104 Если (Node.AlphaInputType != EAnimAlphaInputType::Curve)
106   Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_ApplyMeshSpaceAdditive, AlphaCurveName)))
109 Если (Node.AlphaInputType == EAnimAlphaInputType::Bool)
111   Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_ApplyMeshSpaceAdditive, AlphaScaleBiasClamp)))
```

<a id="sym-997401"></a>

## UAnimGraphNode_ApplyMeshSpaceAdditive::PostEditChangeProperty

Source/Editor/AnimGraph/Private/AnimGraphNode_ApplyMeshSpaceAdditive.cpp, строка 115 · function

```
void UAnimGraphNode_ApplyMeshSpaceAdditive::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 115–178

```
117 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : NAME_None);
120 Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_ApplyMeshSpaceAdditive, AlphaScaleBias) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, bMapRange) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputRange, Min) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputRange, Max) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, Scale) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, Bias) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, bClampResult) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, ClampMin) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, ClampMax) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, bInterpResult) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, InterpSpeedIncreasing) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, InterpSpeedDecreasing))
133   Вызывает ReconstructNode()
135 Иначе
135   Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_ApplyMeshSpaceAdditive, AlphaInputType))
137     Объявляет — UEdGraphPin* PinToBreakLinksTo = nullptr;
140     Перебор — for (UEdGraphPin* Pin: Pins)
142       Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_ApplyMeshSpaceAdditive, Alpha) && Node.AlphaInputType != EAnimAlphaInputType::Float)
145         Записывает в PinToBreakLinksTo значение Pin
146         Выходит из ближайшего цикла или switch — break;
148       Иначе
148         Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_ApplyMeshSpaceAdditive, bAlphaBoolEnabled) && Node.AlphaInputType != EAnimAlphaInputType::Bool)
151           Записывает в PinToBreakLinksTo значение Pin
152           Выходит из ближайшего цикла или switch — break;
154         Иначе
154           Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_ApplyMeshSpaceAdditive, AlphaCurveName) && Node.AlphaInputType != EAnimAlphaInputType::Curve)
157             Записывает в PinToBreakLinksTo значение Pin
158             Выходит из ближайшего цикла или switch — break;
162     Если (PinToBreakLinksTo != nullptr)
164       Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeAlphaInputType", "Change Alpha Input Type"));
165       Вызывает Modify()
166       Вызывает PinToBreakLinksTo->BreakAllPinLinks()
167       Вызывает RemoveBindings(PinToBreakLinksTo->PinName)
168       Вызывает ReconstructNode()
170       Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
177 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-997402"></a>

## UAnimGraphNode_ApplyMeshSpaceAdditive::GetNodeCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_ApplyMeshSpaceAdditive.cpp, строка 180 · function

```
FString UAnimGraphNode_ApplyMeshSpaceAdditive::GetNodeCategory() const
```

Возвращает результат TEXT с аргументами "Animation|Blends". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает TEXT("Animation|Blends")
```

<a id="sym-997403"></a>

## UAnimGraphNode_ApplyMeshSpaceAdditive::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_ApplyMeshSpaceAdditive.cpp, строка 185 · function

```
void UAnimGraphNode_ApplyMeshSpaceAdditive::ValidateAnimNodeDuringCompilation(class USkeleton * ForSkeleton,class FCompilerResultsLog & MessageLog)
```

AST · строки 185–196

```
187 Вызывает Super::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
189 Если (UAnimationSettings::Get()->bEnablePerformanceLog)
191   Если (Node.LODThreshold < 0)
193     Вызывает MessageLog.Warning(TEXT("@@ contains no LOD Threshold."), this)
```

<a id="sym-997404"></a>

## UAnimGraphNode_AssetPlayerBase::Serialize

Source/Editor/AnimGraph/Private/AnimGraphNode_AssetPlayerBase.cpp, строка 25 · function

```
void UAnimGraphNode_AssetPlayerBase::Serialize(FArchive & Ar)
```

AST · строки 25–50

```
27 Вызывает Super::Serialize(Ar)
29 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
31 Если (Ar.IsLoading() && Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::AnimSyncGroupsExplicitSyncMethod)
33   Если (SyncGroup_DEPRECATED.GroupName != NAME_None)
35     Записывает в SyncGroup_DEPRECATED.Method значение EAnimSyncMethod::SyncGroup
39 Если (Ar.IsLoading() && Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::AnimNodeConstantDataRefactorPhase0)
41   Объявляет — FStructProperty* NodeProperty = GetFNodeProperty();
42   Если (NodeProperty->Struct->IsChildOf(FAnimNode_AssetPlayerBase::StaticStruct()))
44     Объявляет — FAnimNode_AssetPlayerBase* Node = NodeProperty->ContainerPtrToValuePtr<FAnimNode_AssetPlayerBase>(this);
45     Вызывает Node->SetGroupName(SyncGroup_DEPRECATED.GroupName)
46     Вызывает Node->SetGroupRole(SyncGroup_DEPRECATED.GroupRole)
47     Вызывает Node->SetGroupMethod(SyncGroup_DEPRECATED.Method)
```

<a id="sym-997405"></a>

## UAnimGraphNode_AssetPlayerBase::PostEditChangeProperty

Source/Editor/AnimGraph/Private/AnimGraphNode_AssetPlayerBase.cpp, строка 52 · function

```
void UAnimGraphNode_AssetPlayerBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 52–69

```
54 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
56 Объявляет — FStructProperty* NodeProperty = GetFNodeProperty();
57 Если (NodeProperty->Struct->IsChildOf(FAnimNode_AssetPlayerBase::StaticStruct()))
59   Если (PropertyChangedEvent.GetPropertyName() == TEXT("Method"))
61     Объявляет — FAnimNode_AssetPlayerBase* Node = NodeProperty->ContainerPtrToValuePtr<FAnimNode_AssetPlayerBase>(this);
62     Если (Node->GetGroupMethod() != EAnimSyncMethod::SyncGroup)
64       Вызывает Node->SetGroupName(NAME_None)
65       Вызывает Node->SetGroupRole(EAnimGroupRole::CanBeLeader)
```

<a id="sym-997406"></a>

## UAnimGraphNode_AssetPlayerBase::PinConnectionListChanged

Source/Editor/AnimGraph/Private/AnimGraphNode_AssetPlayerBase.cpp, строка 71 · function

```
void UAnimGraphNode_AssetPlayerBase::PinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 71–83

```
73 Вызывает Super::PinConnectionListChanged(Pin)
75 Если (Pin->PinType.PinCategory == UEdGraphSchema_K2::PC_Object)
78   Если (const UEdGraphSchema* Schema = GetSchema())
80     Вызывает Schema->ForceVisualizationCacheClear()
```

<a id="sym-997407"></a>

## UAnimGraphNode_AssetPlayerBase::PinDefaultValueChanged

Source/Editor/AnimGraph/Private/AnimGraphNode_AssetPlayerBase.cpp, строка 85 · function

```
void UAnimGraphNode_AssetPlayerBase::PinDefaultValueChanged(UEdGraphPin * Pin)
```

AST · строки 85–97

```
87 Вызывает Super::PinDefaultValueChanged(Pin)
89 Если (Pin->PinType.PinCategory == UEdGraphSchema_K2::PC_Object)
92   Если (const UEdGraphSchema* Schema = GetSchema())
94     Вызывает Schema->ForceVisualizationCacheClear()
```

<a id="sym-997408"></a>

## UAnimGraphNode_AssetPlayerBase::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_AssetPlayerBase.cpp, строка 99 · function

```
FText UAnimGraphNode_AssetPlayerBase::GetTooltipText() const
```

AST · строки 99–111

```
101 Объявляет — bool const bIsTemplateNode = GetGraph() == nullptr || FBlueprintNodeTemplateCache::IsTemplateOuter(GetGraph());
102 Если (bIsTemplateNode)
104   Возвращает FText::GetEmpty()
106 Иначе
109   Возвращает GetNodeTitle(ENodeTitleType::ListView)
```

<a id="sym-997409"></a>

## UAnimGraphNode_AssetPlayerBase::OnProcessDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_AssetPlayerBase.cpp, строка 113 · function

```
void UAnimGraphNode_AssetPlayerBase::OnProcessDuringCompilation(IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 113–153

```
115 Объявляет — UBlueprint* Blueprint = GetBlueprint();
118 Объявляет — auto ProcessGraph = [this, &OutCompiledData](UEdGraph* Graph) { FString GraphName = Graph->GetName(); // Also make sure we do not process any empty stub graphs if (!GraphName.Contains(ANIM_FUNC_DECORATOR)) { if (Graph->Nodes.ContainsByPredicate([this, &OutCompiledData](UEdGraphNode* Node) { return Node && Node->NodeGuid == NodeGuid; })) { if (int32* IndexPtr = OutCompiledData.GetAnimBlueprintDebugData().NodeGuidToIndexMap.Find(NodeGuid)) { FGraphAssetPlayerInformation& Info = OutCompiledData.GetGraphAssetPlayerInformation().FindOrAdd(FName(*GraphName)); Info.PlayerNodeIndices.AddUnique(*IndexPtr); } } } };
136 Перебор — for (UEdGraph* Graph : Blueprint->FunctionGraphs)
138   Вызывает ProcessGraph(Graph)
142 Перебор — for (FBPInterfaceDescription& InterfaceDesc : Blueprint->ImplementedInterfaces)
145   Если (InterfaceDesc.Interface->IsChildOf<UAnimLayerInterface>())
147     Перебор — for (UEdGraph* Graph : InterfaceDesc.Graphs)
149       Вызывает ProcessGraph(Graph)
```

<a id="sym-997410"></a>

## UAnimGraphNode_AssetPlayerBase::OnProcessDuringCompilation::__anonbd0e74800102

Source/Editor/AnimGraph/Private/AnimGraphNode_AssetPlayerBase.cpp, строка 119 · function

```
UAnimGraphNode_AssetPlayerBase::OnProcessDuringCompilation::__anonbd0e74800102(UEdGraph* Graph)
```

Лямбда AST · строки 119–133

```
118 Захват лямбды — [this, &OutCompiledData]
120 Объявляет — FString GraphName = Graph->GetName();
122 Если (!GraphName.Contains(ANIM_FUNC_DECORATOR))
124   Если (Graph->Nodes.ContainsByPredicate([this, &OutCompiledData](UEdGraphNode* Node) { return Node && Node->NodeGuid == NodeGuid; }))
126     Если (int32* IndexPtr = OutCompiledData.GetAnimBlueprintDebugData().NodeGuidToIndexMap.Find(NodeGuid))
128       Объявляет — FGraphAssetPlayerInformation& Info = OutCompiledData.GetGraphAssetPlayerInformation().FindOrAdd(FName(*GraphName));
129       Вызывает Info.PlayerNodeIndices.AddUnique(*IndexPtr)
```

<a id="sym-997411"></a>

## UAnimGraphNode_AssetPlayerBase::OnProcessDuringCompilation::__anonbd0e74800102::__anonbd0e74800202

Source/Editor/AnimGraph/Private/AnimGraphNode_AssetPlayerBase.cpp, строка 124 · function

```
UAnimGraphNode_AssetPlayerBase::OnProcessDuringCompilation::__anonbd0e74800102::__anonbd0e74800202(UEdGraphNode* Node)
```

Лямбда AST · строки 124–124

```
124 Захват лямбды — [this, &OutCompiledData]
124 Возвращает Node && Node->NodeGuid == NodeGuid
```

<a id="sym-997412"></a>

## UAnimGraphNode_AssetPlayerBase::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_AssetPlayerBase.cpp, строка 155 · function

```
void UAnimGraphNode_AssetPlayerBase::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

AST · строки 155–175

```
157 Вызывает Super::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
159 Объявляет — FStructProperty* NodeProperty = GetFNodeProperty();
160 Если (NodeProperty->Struct->IsChildOf(FAnimNode_AssetPlayerBase::StaticStruct()))
162   Объявляет — FAnimNode_AssetPlayerBase* Node = NodeProperty->ContainerPtrToValuePtr<FAnimNode_AssetPlayerBase>(this);
164   Объявляет — const FName GroupName = Node->GetGroupName();
165   Если (Node->GetGroupMethod() == EAnimSyncMethod::SyncGroup && GroupName == NAME_None)
167     Вызывает MessageLog.Error(*LOCTEXT("NoSyncGroupSupplied", "Node @@ is set to use sync groups, but no sync group has been supplied").ToString(), this)
169   Иначе
169     Если (Node->GetGroupMethod() != EAnimSyncMethod::SyncGroup && GroupName != NAME_None)
171       Объявляет — FText const ErrorFormat = LOCTEXT("InvalidSyncGroupSupplied", "Node @@ is set to not use named sync groups, but a sync group {0} is set.");
172       Вызывает MessageLog.Error( *FText::Format(ErrorFormat, FText::FromName(GroupName)).ToString(), this )
```

<a id="sym-997413"></a>

## UAnimGraphNode_AssetPlayerBase::GetOutputLinkAttributes

Source/Editor/AnimGraph/Private/AnimGraphNode_AssetPlayerBase.cpp, строка 177 · function

```
void UAnimGraphNode_AssetPlayerBase::GetOutputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

AST · строки 177–191

```
179 Вызывает OutAttributes.Add(UE::Anim::FAttributes::Curves)
180 Вызывает OutAttributes.Add(UE::Anim::FAttributes::Attributes)
182 Объявляет — FStructProperty* NodeProperty = GetFNodeProperty();
183 Если (NodeProperty->Struct->IsChildOf(FAnimNode_AssetPlayerBase::StaticStruct()))
185   Объявляет — const FAnimNode_AssetPlayerBase* Node = NodeProperty->ContainerPtrToValuePtr<FAnimNode_AssetPlayerBase>(this);
186   Если (Node->GetGroupMethod() == EAnimSyncMethod::Graph)
188     Вызывает OutAttributes.Add(UE::Anim::FAnimSync::Attribute)
```

<a id="sym-997414"></a>

## GetNodeClassForAsset

Source/Editor/AnimGraph/Private/AnimGraphNode_AssetPlayerBase.cpp, строка 193 · function

```
UClass * GetNodeClassForAsset(const UClass * AssetClass)
```

AST · строки 193–215

```
195 Объявляет — UClass* NodeClass = nullptr;
198 Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
200   Объявляет — UClass *Class = *ClassIt;
202   Если (Class->IsChildOf(UAnimGraphNode_Base::StaticClass()))
205     Объявляет — const UAnimGraphNode_Base* NodeCDO = Class->GetDefaultObject<UAnimGraphNode_Base>();
206     Если (NodeCDO->SupportsAssetClass(AssetClass) == EAnimAssetHandlerType::PrimaryHandler)
208       Записывает в NodeClass значение Class
209       Выходит из ближайшего цикла или switch — break;
214 Возвращает NodeClass
```

<a id="sym-997415"></a>

## SupportNodeClassForAsset

Source/Editor/AnimGraph/Private/AnimGraphNode_AssetPlayerBase.cpp, строка 217 · function

```
bool SupportNodeClassForAsset(const UClass * AssetClass,UClass * NodeClass)
```

AST · строки 217–223

```
220 Объявляет — const UAnimGraphNode_Base* NodeCDO = NodeClass->GetDefaultObject<UAnimGraphNode_Base>();
222 Возвращает (NodeCDO->SupportsAssetClass(AssetClass) != EAnimAssetHandlerType::NotSupported)
```

<a id="sym-997416"></a>

## UAnimGraphNode_AssetPlayerBase::SetupNewNode

Source/Editor/AnimGraph/Private/AnimGraphNode_AssetPlayerBase.cpp, строка 225 · function

```
void UAnimGraphNode_AssetPlayerBase::SetupNewNode(UEdGraphNode * InNewNode,bool bInIsTemplateNode,const FAssetData InAssetData)
```

AST · строки 225–242

```
227 Объявляет — UAnimGraphNode_AssetPlayerBase* GraphNode = CastChecked<UAnimGraphNode_AssetPlayerBase>(InNewNode);
229 Если (InAssetData.IsValid())
231   Вызывает InAssetData.GetTagValue("Skeleton", GraphNode->UnloadedSkeletonName)
232   Если (GraphNode->UnloadedSkeletonName == TEXT("None"))
234     Вызывает GraphNode->UnloadedSkeletonName.Empty()
237   Если (!bInIsTemplateNode)
239     Вызывает GraphNode->SetAnimationAsset(CastChecked<UAnimationAsset>(InAssetData.GetAsset()))
```

<a id="sym-997417"></a>

## UAnimGraphNode_AssetPlayerBase::GetMenuActionsHelper

Source/Editor/AnimGraph/Private/AnimGraphNode_AssetPlayerBase.cpp, строка 244 · function

```
void UAnimGraphNode_AssetPlayerBase::GetMenuActionsHelper(FBlueprintActionDatabaseRegistrar & InActionRegistrar,TSubclassOf<UAnimGraphNode_Base> InNodeClass,const TArray<TSubclassOf<UObject>> & InAssetTypes,const TArray<TSubclassOf<UObject>> & InExcludedAssetTypes,const TFunctionRef<FText (const FAssetData &,UClass *)> & InMenuNameFunction,const TFunctionRef<FText (const FAssetData &,UClass *)> & InMenuTooltipFunction,const TFunction<void (UEdGraphNode *,bool,const FAssetData)> & InSetupNewNodeFromAssetFunction,const TFunction<void (UEdGraphNode *,bool,TSubclassOf<UObject>)> & InSetupNewNodeFromClassFunction,const TFunction<FText (const FAssetData &)> & InMenuCategoryFunction)
```

AST · строки 244–342

```
255 Объявляет — auto MakeActionFromAsset = [&InActionRegistrar, &InMenuNameFunction, &InMenuTooltipFunction, InSetupNewNodeFromAssetFunction, InNodeClass, InMenuCategoryFunction](const FAssetData& InAssetData) { auto AssetSetup = [InSetupNewNodeFromAssetFunction, InAssetData, InMenuCategoryFunction](UEdGraphNode* InNewNode, bool bInIsTemplateNode) { InSetupNewNodeFromAssetFunction(InNewNode, bInIsTemplateNode, InAssetData); }; UBlueprintAssetNodeSpawner* NodeSpawner = UBlueprintAssetNodeSpawner::Create(InNodeClass.Get(), InAssetData); NodeSpawner->CustomizeNodeDelegate = UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateLambda(AssetSetup); NodeSpawner->DefaultMenuSignature.MenuName = InMenuNameFunction(InAssetData, InAssetData.GetClass()); NodeSpawner->DefaultMenuSignature.Category = InMenuCategoryFunction != nullptr ? InMenuCategoryFunction(InAssetData) : FText::GetEmpty(); NodeSpawner->DefaultMenuSignature.Tooltip = InMenuTooltipFunction(InAssetData, InAssetData.GetClass()); InActionRegistrar.AddBlueprintAction(InAssetData, NodeSpawner); };
270 Объявляет — auto MakeActionFromClass = [&InActionRegistrar, &InMenuNameFunction, &InMenuTooltipFunction, InSetupNewNodeFromClassFunction, InNodeClass](const TSubclassOf<UObject>& InAssetClass) { if(InSetupNewNodeFromClassFunction != nullptr) { auto AssetSetup = [InSetupNewNodeFromClassFunction, InAssetClass](UEdGraphNode* InNewNode, bool bInIsTemplateNode) { InSetupNewNodeFromClassFunction(InNewNode, bInIsTemplateNode, InAssetClass); }; UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(InNodeClass.Get()); NodeSpawner->CustomizeNodeDelegate = UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateLambda(AssetSetup); NodeSpawner->DefaultMenuSignature.MenuName = InMenuNameFunction(FAssetData(), InAssetClass.Get()); NodeSpawner->DefaultMenuSignature.Tooltip = InMenuTooltipFunction(FAssetData(), InAssetClass.Get()); InActionRegistrar.AddBlueprintAction(InAssetClass, NodeSpawner); } };
287 Объявляет — const UObject* QueryObject = InActionRegistrar.GetActionKeyFilter();
288 Объявляет — bool bIsObjectOfAssetType = false;
289 Перебор — for(const TSubclassOf<UObject>& AssetType : InAssetTypes)
291   Если (QueryObject && QueryObject->IsA(AssetType.Get()))
293     Записывает в bIsObjectOfAssetType значение true
294     Выходит из ближайшего цикла или switch — break;
298 Если (QueryObject == nullptr || QueryObject == InNodeClass.Get())
300   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
302   Объявляет — FARFilter Filter;
303   Перебор — for(const TSubclassOf<UObject>& AssetType : InAssetTypes)
305     Вызывает Filter.ClassPaths.Add(AssetType.Get()->GetClassPathName())
307   Перебор — for(const TSubclassOf<UObject>& ExcludedAssetType : InExcludedAssetTypes)
309     Вызывает Filter.RecursiveClassPathsExclusionSet.Add(ExcludedAssetType.Get()->GetClassPathName())
311   Записывает в Filter.bRecursiveClasses значение true
313   Объявляет — TArray<FAssetData> Assets;
314   Вызывает AssetRegistryModule.Get().GetAssets(Filter, Assets)
316   Перебор — for (const FAssetData& AssetData : Assets)
318     Если (AssetData.IsUAsset())
320       Вызывает MakeActionFromAsset(AssetData)
324   Если (InSetupNewNodeFromClassFunction != nullptr)
327     Перебор — for(const TSubclassOf<UObject>& AssetType : InAssetTypes)
329       Вызывает MakeActionFromClass(AssetType)
332   Иначе
335     Вызывает MakeActionFromAsset(FAssetData())
338 Иначе
338   Если (bIsObjectOfAssetType)
340     Вызывает MakeActionFromAsset(FAssetData(QueryObject))
```

<a id="sym-997418"></a>

## UAnimGraphNode_AssetPlayerBase::GetMenuActionsHelper::__anonbd0e74800302

Source/Editor/AnimGraph/Private/AnimGraphNode_AssetPlayerBase.cpp, строка 256 · function

```
UAnimGraphNode_AssetPlayerBase::GetMenuActionsHelper::__anonbd0e74800302(const FAssetData& InAssetData)
```

Лямбда AST · строки 256–268

```
255 Захват лямбды — [&InActionRegistrar, &InMenuNameFunction, &InMenuTooltipFunction, InSetupNewNodeFromAssetFunction, InNodeClass, InMenuCategoryFunction]
257 Объявляет — auto AssetSetup = [InSetupNewNodeFromAssetFunction, InAssetData, InMenuCategoryFunction](UEdGraphNode* InNewNode, bool bInIsTemplateNode) { InSetupNewNodeFromAssetFunction(InNewNode, bInIsTemplateNode, InAssetData); };
262 Объявляет — UBlueprintAssetNodeSpawner* NodeSpawner = UBlueprintAssetNodeSpawner::Create(InNodeClass.Get(), InAssetData);
263 Записывает в NodeSpawner->CustomizeNodeDelegate значение UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateLambda(AssetSetup)
264 Записывает в NodeSpawner->DefaultMenuSignature.MenuName значение InMenuNameFunction(InAssetData, InAssetData.GetClass())
265 Записывает в NodeSpawner->DefaultMenuSignature.Category значение InMenuCategoryFunction != nullptr ? InMenuCategoryFunction(InAssetData) : FText::GetEmpty()
266 Записывает в NodeSpawner->DefaultMenuSignature.Tooltip значение InMenuTooltipFunction(InAssetData, InAssetData.GetClass())
267 Вызывает InActionRegistrar.AddBlueprintAction(InAssetData, NodeSpawner)
```

<a id="sym-997419"></a>

## UAnimGraphNode_AssetPlayerBase::GetMenuActionsHelper::__anonbd0e74800302::__anonbd0e74800402

Source/Editor/AnimGraph/Private/AnimGraphNode_AssetPlayerBase.cpp, строка 258 · function

```
UAnimGraphNode_AssetPlayerBase::GetMenuActionsHelper::__anonbd0e74800302::__anonbd0e74800402(UEdGraphNode* InNewNode, bool bInIsTemplateNode)
```

Лямбда AST · строки 258–260

```
257 Захват лямбды — [InSetupNewNodeFromAssetFunction, InAssetData, InMenuCategoryFunction]
259 Вызывает InSetupNewNodeFromAssetFunction(InNewNode, bInIsTemplateNode, InAssetData)
```

<a id="sym-997420"></a>

## UAnimGraphNode_AssetPlayerBase::GetMenuActionsHelper::__anonbd0e74800502

Source/Editor/AnimGraph/Private/AnimGraphNode_AssetPlayerBase.cpp, строка 271 · function

```
UAnimGraphNode_AssetPlayerBase::GetMenuActionsHelper::__anonbd0e74800502(const TSubclassOf<UObject>& InAssetClass)
```

Лямбда AST · строки 271–285

```
270 Захват лямбды — [&InActionRegistrar, &InMenuNameFunction, &InMenuTooltipFunction, InSetupNewNodeFromClassFunction, InNodeClass]
272 Если (InSetupNewNodeFromClassFunction != nullptr)
274   Объявляет — auto AssetSetup = [InSetupNewNodeFromClassFunction, InAssetClass](UEdGraphNode* InNewNode, bool bInIsTemplateNode) { InSetupNewNodeFromClassFunction(InNewNode, bInIsTemplateNode, InAssetClass); };
279   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(InNodeClass.Get());
280   Записывает в NodeSpawner->CustomizeNodeDelegate значение UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateLambda(AssetSetup)
281   Записывает в NodeSpawner->DefaultMenuSignature.MenuName значение InMenuNameFunction(FAssetData(), InAssetClass.Get())
282   Записывает в NodeSpawner->DefaultMenuSignature.Tooltip значение InMenuTooltipFunction(FAssetData(), InAssetClass.Get())
283   Вызывает InActionRegistrar.AddBlueprintAction(InAssetClass, NodeSpawner)
```

<a id="sym-997421"></a>

## UAnimGraphNode_AssetPlayerBase::GetMenuActionsHelper::__anonbd0e74800502::__anonbd0e74800602

Source/Editor/AnimGraph/Private/AnimGraphNode_AssetPlayerBase.cpp, строка 275 · function

```
UAnimGraphNode_AssetPlayerBase::GetMenuActionsHelper::__anonbd0e74800502::__anonbd0e74800602(UEdGraphNode* InNewNode, bool bInIsTemplateNode)
```

Лямбда AST · строки 275–277

```
274 Захват лямбды — [InSetupNewNodeFromClassFunction, InAssetClass]
276 Вызывает InSetupNewNodeFromClassFunction(InNewNode, bInIsTemplateNode, InAssetClass)
```

<a id="sym-997422"></a>

## UAnimGraphNode_AssetPlayerBase::IsActionFilteredOut

Source/Editor/AnimGraph/Private/AnimGraphNode_AssetPlayerBase.cpp, строка 344 · function

```
bool UAnimGraphNode_AssetPlayerBase::IsActionFilteredOut(class FBlueprintActionFilter const & Filter)
```

AST · строки 344–381

```
346 Объявляет — bool bIsFilteredOut = false;
347 Объявляет — FBlueprintActionContext const& FilterContext = Filter.Context;
349 Перебор — for (UBlueprint* Blueprint : FilterContext.Blueprints)
351   Объявляет — UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(Blueprint);
352   Если (AnimBlueprint)
354     Объявляет — UAnimationAsset* Asset = GetAnimationAsset();
355     Если (Asset)
357       Если (AnimBlueprint->TargetSkeleton == nullptr || !AnimBlueprint->TargetSkeleton->IsCompatibleForEditor(Asset->GetSkeleton()))
360         Записывает в bIsFilteredOut значение true
361         Выходит из ближайшего цикла или switch — break;
364     Иначе
364       Если (!UnloadedSkeletonName.IsEmpty())
366         Если (AnimBlueprint->TargetSkeleton == nullptr || !AnimBlueprint->TargetSkeleton->IsCompatibleForEditor(UnloadedSkeletonName))
368           Записывает в bIsFilteredOut значение true
369           Выходит из ближайшего цикла или switch — break;
373   Иначе
376     Записывает в bIsFilteredOut значение true
377     Выходит из ближайшего цикла или switch — break;
380 Возвращает bIsFilteredOut
```

<a id="sym-997423"></a>

## UAnimGraphNode_AssetPlayerBase::GetNodeTitleHelper

Source/Editor/AnimGraph/Private/AnimGraphNode_AssetPlayerBase.cpp, строка 383 · function

```
FText UAnimGraphNode_AssetPlayerBase::GetNodeTitleHelper(ENodeTitleType::Type InTitleType,UEdGraphPin * InAssetPin,const FText & InAssetDesc,const TFunction<FText (UAnimationAsset *)> InPostFixFunctionRef) const
```

AST · строки 383–417

```
385 Объявляет — UAnimationAsset* Asset = GetAnimationAsset();
386 Если (Asset == nullptr)
389   Объявляет — bool bHasBinding = false;
390   Если (InAssetPin != nullptr)
392     Если (HasBinding(InAssetPin->GetFName()))
394       Записывает в bHasBinding значение true
399   Если (bHasBinding || (InAssetPin && InAssetPin->LinkedTo.Num() > 0))
401     Возвращает InAssetDesc
404   Иначе
404     Если (InAssetPin && InAssetPin->DefaultObject != nullptr)
406       Возвращает GetNodeTitleForAsset(InTitleType, CastChecked<UAnimationAsset>(InAssetPin->DefaultObject), InAssetDesc, InPostFixFunctionRef)
408     Иначе
410       Возвращает InAssetDesc
413 Иначе
415   Возвращает GetNodeTitleForAsset(InTitleType, Asset, InAssetDesc, InPostFixFunctionRef)
```

<a id="sym-997424"></a>

## UAnimGraphNode_AssetPlayerBase::GetNodeTitleForAsset

Source/Editor/AnimGraph/Private/AnimGraphNode_AssetPlayerBase.cpp, строка 419 · function

```
FText UAnimGraphNode_AssetPlayerBase::GetNodeTitleForAsset(ENodeTitleType::Type InTitleType,UAnimationAsset * InAsset,const FText & InAssetDesc,const TFunction<FText (UAnimationAsset *)> InPostFixFunctionRef) const
```

AST · строки 419–456

```
421 Объявляет — UAnimationAsset* Asset = GetAnimationAsset();
422 Вызывает check(Asset)
423 Объявляет — const FText AssetName = FText::FromString(Asset->GetName());
425 Если (InTitleType == ENodeTitleType::ListView || InTitleType == ENodeTitleType::MenuTitle)
427   Объявляет — FFormatNamedArguments Args;
428   Вызывает Args.Add(TEXT("AssetName"), AssetName)
429   Вызывает Args.Add(TEXT("AssetDesc"), InAssetDesc)
431   Если (InPostFixFunctionRef != nullptr)
433     Объявляет — const FText PostFix = InPostFixFunctionRef(InAsset);
434     Если (!PostFix.IsEmpty())
436       Вызывает Args.Add(TEXT("PostFix"), PostFix)
437       Объявляет — static const FTextFormat FormatWithPostFix(LOCTEXT("AssetPlayerTitlewithPostFix", "{AssetDesc} {PostFix} '{AssetName}'"));
438       Возвращает FText::Format(FormatWithPostFix, Args)
442   Объявляет — static const FTextFormat FormatWithoutPostFix(LOCTEXT("AssetPlayerTitle", "{AssetDesc} '{AssetName}'"));
443   Возвращает FText::Format(FormatWithoutPostFix, Args)
445 Иначе
447   Объявляет — FFormatNamedArguments TitleArgs;
448   Вызывает TitleArgs.Add(TEXT("AssetName"), AssetName)
449   Вызывает TitleArgs.Add(TEXT("AssetDesc"), InAssetDesc)
450   Объявляет — FText Title = FText::Format(LOCTEXT("AssetPlayerFullTitle", "{AssetName}\n{AssetDesc}"), TitleArgs);
452   Вызывает AddSyncGroupToNodeTitle(InTitleType, Title)
454   Возвращает Title
```

<a id="sym-997425"></a>

## UAnimGraphNode_AssetPlayerBase::AddSyncGroupToNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_AssetPlayerBase.cpp, строка 458 · function

```
void UAnimGraphNode_AssetPlayerBase::AddSyncGroupToNodeTitle(ENodeTitleType::Type InTitleType,FText & InOutTitle) const
```

AST · строки 458–499

```
460 Если (InTitleType == ENodeTitleType::FullTitle)
462   Объявляет — FStructProperty* NodeProperty = GetFNodeProperty();
463   Если (NodeProperty->Struct->IsChildOf(FAnimNode_AssetPlayerBase::StaticStruct()))
465     Объявляет — const FAnimNode_AssetPlayerBase* Node = NodeProperty->ContainerPtrToValuePtr<FAnimNode_AssetPlayerBase>(this);
467     Объявляет — FFormatNamedArguments Args;
468     Вызывает Args.Add(TEXT("Title"), InOutTitle)
470     Если (Node->GetGroupMethod() == EAnimSyncMethod::SyncGroup)
472       Вызывает Args.Add(TEXT("SyncGroupName"), FText::FromName(Node->GetGroupName()))
473       Объявляет — static const FTextFormat FormatAssetPlayerNodeSyncGroupSubtitle(LOCTEXT("AssetPlayerNodeSyncGroupSubtitle", "{Title}\nSync group {SyncGroupName}"));
474       Записывает в InOutTitle значение FText::Format(FormatAssetPlayerNodeSyncGroupSubtitle, Args)
476     Иначе
476       Если (Node->GetGroupMethod() == EAnimSyncMethod::Graph)
478         Объявляет — static const FTextFormat FormatAssetPlayerNodeGraphSyncGroupSubtitle(LOCTEXT("AssetPlayerNodeGraphSyncGroupSubtitle", "{Title}\nGraph sync group"));
479         Записывает в InOutTitle значение FText::Format(FormatAssetPlayerNodeGraphSyncGroupSubtitle, Args)
481         Объявляет — UObject* ObjectBeingDebugged = GetAnimBlueprint()->GetObjectBeingDebugged();
482         Объявляет — UAnimBlueprintGeneratedClass* GeneratedClass = GetAnimBlueprint()->GetAnimBlueprintGeneratedClass();
483         Если (ObjectBeingDebugged && GeneratedClass)
485           Объявляет — int32 NodeIndex = GeneratedClass->GetNodeIndexFromGuid(NodeGuid);
486           Если (NodeIndex != INDEX_NONE)
488             Если (const FName* SyncGroupNamePtr = GeneratedClass->GetAnimBlueprintDebugData().NodeSyncsThisFrame.Find(NodeIndex))
490               Вызывает Args.Add(TEXT("SyncGroupName"), FText::FromName(*SyncGroupNamePtr))
491               Объявляет — static const FTextFormat FormatAssetPlayerNodeDynamicGraphSyncGroupSubtitle(LOCTEXT("AssetPlayerNodeDynamicGraphSyncGroupSubtitle", "{Title}\nGraph sync group {SyncGroupName}"));
492               Записывает в InOutTitle значение FText::Format(FormatAssetPlayerNodeDynamicGraphSyncGroupSubtitle, Args)
```

<a id="sym-997426"></a>

## UAnimGraphNode_AssetPlayerBase::ValidateAnimNodeDuringCompilationHelper

Source/Editor/AnimGraph/Private/AnimGraphNode_AssetPlayerBase.cpp, строка 501 · function

```
void UAnimGraphNode_AssetPlayerBase::ValidateAnimNodeDuringCompilationHelper(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog,UAnimationAsset * InAsset,TSubclassOf<UAnimationAsset> InAssetType,UEdGraphPin * InExposedPin,FName InPropertyName)
```

AST · строки 501–549

```
503 Объявляет — UAnimationAsset* AssetToCheck = InAsset;
504 Если (InExposedPin != nullptr && AssetToCheck == nullptr)
506   Записывает в AssetToCheck значение Cast<UAnimationAsset>(InExposedPin->DefaultObject)
509 Если (AssetToCheck == nullptr)
511   Если (!GetAnimBlueprint()->bIsTemplate)
514     Объявляет — bool bHasBinding = false;
515     Объявляет — bool bAlwaysDynamic = false;
516     Если (InExposedPin != nullptr)
518       Если (HasBinding(InExposedPin->GetFName()))
520         Записывает в bHasBinding значение true
524     Если (AlwaysDynamicProperties.Contains(InPropertyName))
526       Записывает в bAlwaysDynamic значение true
530     Если (!bAlwaysDynamic)
532       Если (InExposedPin == nullptr || (InExposedPin->LinkedTo.Num() == 0 && !bHasBinding))
534         Вызывает MessageLog.Error(*FText::Format(LOCTEXT("MissingAssetFormat", "@@ references an unknown {0}"), InAssetType->GetDisplayNameText()).ToString(), this)
539 Иначе
541   Объявляет — USkeleton* AssetSkeleton = AssetToCheck->GetSkeleton();
544   Если (AssetSkeleton == nullptr)
546     Вызывает MessageLog.Error(*FText::Format(LOCTEXT("MissingSkeletonFormat", "@@ references {0} that uses a missing skeleton @@"), InAssetType->GetDisplayNameText()).ToString(), this, AssetSkeleton)
```

<a id="sym-997427"></a>

## UAnimGraphNode_AssetPlayerBase::PreloadRequiredAssetsHelper

Source/Editor/AnimGraph/Private/AnimGraphNode_AssetPlayerBase.cpp, строка 551 · function

```
void UAnimGraphNode_AssetPlayerBase::PreloadRequiredAssetsHelper(UAnimationAsset * InAsset,UEdGraphPin * InExposedPin)
```

AST · строки 551–592

```
553 Объявляет — UAnimationAsset* AssetToLoad = InAsset;
554 Если (InExposedPin != nullptr && AssetToLoad == nullptr)
556   Записывает в AssetToLoad значение Cast<UAnimationAsset>(InExposedPin->DefaultObject)
559 Если (AssetToLoad)
562   Объявляет — TSet<UAnimationAsset*> PreloadedAssets;
563   Объявляет — TSet<UAnimationAsset*> DiscoveredAssets;
564   Объявляет — TArray<UAnimationAsset*> AssetAndDependencies;
565   Вызывает AssetToLoad->HandleAnimReferenceCollection(AssetAndDependencies, true)
566   Вызывает DiscoveredAssets.Append(AssetAndDependencies)
568   Цикл с условием — while(AssetAndDependencies.Num() != 0)
570     Объявляет — UAnimationAsset* Asset = AssetAndDependencies.Pop(EAllowShrinking::No);
571     Если (!PreloadedAssets.Contains(Asset))
573       Вызывает PreloadedAssets.Add(Asset)
574       Вызывает PreloadObject(Asset)
579       Объявляет — TArray<UAnimationAsset*> Dependencies;
580       Вызывает Asset->HandleAnimReferenceCollection(Dependencies, true)
581       Перебор — for (UAnimationAsset* AssetDependency : Dependencies)
583         Если (!DiscoveredAssets.Contains(AssetDependency))
585           Вызывает DiscoveredAssets.Add(AssetDependency)
586           Вызывает AssetAndDependencies.Add(AssetDependency)
```

<a id="sym-997428"></a>

## UAnimGraphNode_Base::UAnimGraphNode_Base

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 55 · function

```
UAnimGraphNode_Base::UAnimGraphNode_Base(const FObjectInitializer & ObjectInitializer)
```

AST · строки 55–58

```
56 Инициализирует — : Super(ObjectInitializer)
57 Пустое тело функции.
```

<a id="sym-997429"></a>

## UAnimGraphNode_Base::ExpandNode

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 60 · function

```
void UAnimGraphNode_Base::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 60–70

```
62 Объявляет — TUniquePtr<IAnimBlueprintCompilationContext> CompilationContext = IAnimBlueprintCompilationContext::Get(CompilerContext);
63 Объявляет — UAnimBlueprintExtension_Base* Extension = UAnimBlueprintExtension_Base::GetExtension<UAnimBlueprintExtension_Base>(GetAnimBlueprint());
64 Вызывает Extension->CreateEvaluationHandlerForNode(*CompilationContext.Get(), this)
66 Если (Binding)
68   Вызывает Binding->OnExpandNode(*CompilationContext.Get(), this, SourceGraph)
```

<a id="sym-997430"></a>

## UAnimGraphNode_Base::PreEditChange

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 72 · function

```
void UAnimGraphNode_Base::PreEditChange(FProperty * PropertyThatWillChange)
```

AST · строки 72–80

```
74 Вызывает Super::PreEditChange(PropertyThatWillChange)
76 Если (PropertyThatWillChange && PropertyThatWillChange->GetFName() == GET_MEMBER_NAME_CHECKED(FOptionalPinFromProperty, bShowPin))
78   Вызывает FOptionalPinManager::CacheShownPins(ShowPinForProperties, OldShownPins)
```

<a id="sym-997431"></a>

## UAnimGraphNode_Base::PostEditUndo

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 82 · function

```
void UAnimGraphNode_Base::PostEditUndo()
```

AST · строки 82–91

```
84 Вызывает Super::PostEditUndo()
86 Если (HasValidBlueprint())
89   Вызывает GetAnimBlueprint()->RequestRefreshExtensions()
```

<a id="sym-997432"></a>

## UAnimGraphNode_Base::PostEditChangeProperty

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 93 · function

```
void UAnimGraphNode_Base::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 93–134

```
95 Объявляет — FName PropertyName = (PropertyChangedEvent.Property != NULL) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
96 Объявляет — FName MemberPropertyName = (PropertyChangedEvent.MemberProperty != NULL) ? PropertyChangedEvent.MemberProperty->GetFName() : NAME_None;
98 Если (PropertyName == GET_MEMBER_NAME_CHECKED(FOptionalPinFromProperty, bShowPin) && MemberPropertyName == GET_MEMBER_NAME_CHECKED(UAnimGraphNode_Base, ShowPinForProperties))
100   Вызывает FOptionalPinManager::EvaluateOldShownPins(ShowPinForProperties, OldShownPins, this)
101   Вызывает GetSchema()->ReconstructNode(*this)
103 Иначе
103   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UAnimGraphNode_Base, InitialUpdateFunction))
105     Вызывает GetFNode()->InitialUpdateFunction.SetFromFunction(InitialUpdateFunction.ResolveMember<UFunction>(GetBlueprintClassFromNode()))
106     Вызывает GetAnimBlueprint()->RequestRefreshExtensions()
107     Вызывает GetSchema()->ReconstructNode(*this)
109   Иначе
109     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UAnimGraphNode_Base, BecomeRelevantFunction))
111       Вызывает GetFNode()->BecomeRelevantFunction.SetFromFunction(BecomeRelevantFunction.ResolveMember<UFunction>(GetBlueprintClassFromNode()))
112       Вызывает GetAnimBlueprint()->RequestRefreshExtensions()
113       Вызывает GetSchema()->ReconstructNode(*this)
115     Иначе
115       Если (PropertyName == GET_MEMBER_NAME_CHECKED(UAnimGraphNode_Base, UpdateFunction))
117         Вызывает GetFNode()->UpdateFunction.SetFromFunction(UpdateFunction.ResolveMember<UFunction>(GetBlueprintClassFromNode()))
118         Вызывает GetSchema()->ReconstructNode(*this)
120       Иначе
120         Если (PropertyName == GET_MEMBER_NAME_CHECKED(UAnimGraphNode_Base, Tag))
122           Вызывает GetAnimBlueprint()->RequestRefreshExtensions()
123           Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetAnimBlueprint())
125         Иначе
125           Если (PropertyName == GET_MEMBER_NAME_CHECKED(UAnimGraphNode_Base, Binding))
127             Вызывает GetAnimBlueprint()->RequestRefreshExtensions()
128             Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetAnimBlueprint())
131 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
133 Вызывает PropertyChangeEvent.Broadcast(PropertyChangedEvent)
```

<a id="sym-997433"></a>

## UAnimGraphNode_Base::SetPinVisibility

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 136 · function

```
void UAnimGraphNode_Base::SetPinVisibility(bool bInVisible,int32 InOptionalPinIndex)
```

AST · строки 136–149

```
138 Если (ShowPinForProperties[InOptionalPinIndex].bShowPin != bInVisible)
140   Вызывает FOptionalPinManager::CacheShownPins(ShowPinForProperties, OldShownPins)
142   Записывает в ShowPinForProperties[InOptionalPinIndex].bShowPin значение bInVisible
144   Вызывает FOptionalPinManager::EvaluateOldShownPins(ShowPinForProperties, OldShownPins, this)
145   Вызывает ReconstructNode()
147   Вызывает PinVisibilityChangedEvent.Broadcast(bInVisible, InOptionalPinIndex)
```

<a id="sym-997434"></a>

## UAnimGraphNode_Base::Serialize

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 151 · function

```
void UAnimGraphNode_Base::Serialize(FArchive & Ar)
```

AST · строки 151–198

```
153 Вызывает Super::Serialize(Ar)
155 Вызывает Ar.UsingCustomVersion(FReleaseObjectVersion::GUID)
156 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
158 Если (Ar.IsLoading())
160   Если (Ar.CustomVer(FReleaseObjectVersion::GUID) < FReleaseObjectVersion::AnimationGraphNodeBindingsDisplayedAsPins)
163     Объявляет — bool bPushedBinding = false;
164     Перебор — for(const TPair<FName, FAnimGraphNodePropertyBinding>& BindingPair : PropertyBindings_DEPRECATED)
166       Перебор — for(FOptionalPinFromProperty& OptionalPin : ShowPinForProperties)
168         Если (OptionalPin.bCanToggleVisibility && !OptionalPin.bShowPin && OptionalPin.PropertyName == BindingPair.Key)
170           Записывает в OptionalPin.bShowPin значение true
171           Записывает в bPushedBinding значение true
176     Если (bPushedBinding)
178       Вызывает FOptionalPinManager::EvaluateOldShownPins(ShowPinForProperties, OldShownPins, this)
182   Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::AnimGraphNodeBindingExtensions)
185     Объявляет — UAnimGraphNodeBinding_Base* NewBinding = NewObject<UAnimGraphNodeBinding_Base>(this);
186     Записывает в NewBinding->PropertyBindings значение PropertyBindings_DEPRECATED
187     Записывает в Binding значение NewBinding
190   Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::FixMissingAnimGraphNodeBindingExtensions)
192     Если (Binding == nullptr)
194       Записывает в Binding значение NewObject<UAnimGraphNodeBinding_Base>(this)
```

<a id="sym-997435"></a>

## UAnimGraphNode_Base::EnsureBindingsArePresent

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 200 · function

```
void UAnimGraphNode_Base::EnsureBindingsArePresent()
```

AST · строки 200–215

```
202 Если (Binding == nullptr)
204   Если (UAnimBlueprint* AnimBlueprint = GetTypedOuter<UAnimBlueprint>())
206     Объявляет — UClass* BindingClass = AnimBlueprint->GetDefaultBindingClass();
207     Если (BindingClass == nullptr)
209       Записывает в BindingClass значение UAnimGraphNodeBinding_Base::StaticClass()
212     Записывает в Binding значение NewObject<UAnimGraphNodeBinding>(this, BindingClass)
```

<a id="sym-997436"></a>

## UAnimGraphNode_Base::PostPlacedNewNode

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 217 · function

```
void UAnimGraphNode_Base::PostPlacedNewNode()
```

AST · строки 217–225

```
219 Вызывает Super::PostPlacedNewNode()
221 Вызывает EnsureBindingsArePresent()
224 Вызывает UAnimBlueprintExtension::RequestExtensionsForNode(this)
```

<a id="sym-997437"></a>

## UAnimGraphNode_Base::PostPasteNode

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 227 · function

```
void UAnimGraphNode_Base::PostPasteNode()
```

AST · строки 227–235

```
229 Вызывает Super::PostPasteNode()
231 Вызывает EnsureBindingsArePresent()
234 Вызывает UAnimBlueprintExtension::RequestExtensionsForNode(this)
```

<a id="sym-997438"></a>

## UAnimGraphNode_Base::DestroyNode

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 237 · function

```
void UAnimGraphNode_Base::DestroyNode()
```

AST · строки 237–249

```
239 Если (HasValidBlueprint())
242   Вызывает GetAnimBlueprint()->RequestRefreshExtensions()
245   Вызывает AnimationEditorUtils::RemovePoseWatchFromNode(this, GetAnimBlueprint())
248 Вызывает Super::DestroyNode()
```

<a id="sym-997439"></a>

## UAnimGraphNode_Base::CreateOutputPins

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 251 · function

```
void UAnimGraphNode_Base::CreateOutputPins()
```

AST · строки 251–257

```
253 Если (!IsSinkNode())
255   Вызывает CreatePin(EGPD_Output, UAnimationGraphSchema::PC_Struct, FPoseLink::StaticStruct(), TEXT("Pose"))
```

<a id="sym-997440"></a>

## UAnimGraphNode_Base::ValidateFunctionRef

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 259 · function

```
void UAnimGraphNode_Base::ValidateFunctionRef(FName InPropertyName,const FMemberReference & InRef,const FText & InFunctionName,FCompilerResultsLog & MessageLog)
```

AST · строки 259–287

```
261 Если (InRef.GetMemberName() != NAME_None)
263   Объявляет — const UFunction* Function = InRef.ResolveMember<UFunction>(GetAnimBlueprint()->SkeletonGeneratedClass);
264   Если (Function == nullptr)
266     Вызывает MessageLog.Error(*FText::Format(LOCTEXT("CouldNotResolveFunctionErrorFormat", "Could not resolve {0} function @@"), InFunctionName).ToString(), this)
268   Иначе
271     Объявляет — const FProperty* Property = GetClass()->FindPropertyByName(InPropertyName);
272     Вызывает check(Property)
273     Объявляет — const FString& PrototypeFunctionName = Property->GetMetaData("PrototypeFunction");
274     Объявляет — const UFunction* PrototypeFunction = PrototypeFunctionName.IsEmpty() ? nullptr : FindObject<UFunction>(nullptr, *PrototypeFunctionName);
275     Если (PrototypeFunction != nullptr && !PrototypeFunction->IsSignatureCompatibleWith(Function))
277       Вызывает MessageLog.Error(*FText::Format(LOCTEXT("FunctionSignatureErrorFormat", "{0} function's signature is not compatible @@"), InFunctionName).ToString(), this)
281     Если (!FBlueprintEditorUtils::HasFunctionBlueprintThreadSafeMetaData(Function))
283       Вызывает MessageLog.Error(*FText::Format(LOCTEXT("FunctionThreadSafetyErrorFormat", "{0} function is not thread safe @@"), InFunctionName).ToString(), this)
```

<a id="sym-997441"></a>

## UAnimGraphNode_Base::GetBoundFunctionsInfo

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 289 · function

```
void UAnimGraphNode_Base::GetBoundFunctionsInfo(TArray<TPair<FName,FName>> & InOutBindingsInfo)
```

AST · строки 289–307

```
291 Объявляет — FName CategoryName = TEXT("Functions");
293 Если (InitialUpdateFunction.ResolveMember<UFunction>(GetBlueprintClassFromNode()) != nullptr)
295   Вызывает InOutBindingsInfo.Emplace(CategoryName, GET_MEMBER_NAME_CHECKED(UAnimGraphNode_Base, InitialUpdateFunction))
298 Если (BecomeRelevantFunction.ResolveMember<UFunction>(GetBlueprintClassFromNode()) != nullptr)
300   Вызывает InOutBindingsInfo.Emplace(CategoryName, GET_MEMBER_NAME_CHECKED(UAnimGraphNode_Base, BecomeRelevantFunction))
303 Если (UpdateFunction.ResolveMember<UFunction>(GetBlueprintClassFromNode()) != nullptr)
305   Вызывает InOutBindingsInfo.Emplace(CategoryName, GET_MEMBER_NAME_CHECKED(UAnimGraphNode_Base, UpdateFunction))
```

<a id="sym-997442"></a>

## UAnimGraphNode_Base::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 309 · function

```
void UAnimGraphNode_Base::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

AST · строки 309–351

```
312 Перебор — for(const TPair<const FStructProperty*, const void*>& PropertyValuePair : TPropertyValueRange<FStructProperty>(GetClass(), this))
314   Если (PropertyValuePair.Key->Struct == FBoneReference::StaticStruct())
316     Объявляет — const FBoneReference& BoneReference = *(const FBoneReference*)PropertyValuePair.Value;
319     Если (ForSkeleton && !ForSkeleton->HasAnyFlags(RF_NeedPostLoad))
321       Если (BoneReference.BoneName != NAME_None)
323         Если (ForSkeleton->GetReferenceSkeleton().FindBoneIndex(BoneReference.BoneName) == INDEX_NONE)
325           Объявляет — FFormatNamedArguments Args;
326           Вызывает Args.Add(TEXT("BoneName"), FText::FromName(BoneReference.BoneName))
328           Вызывает MessageLog.Warning(*FText::Format(LOCTEXT("NoBoneFoundToModify", "@@ - Bone {BoneName} not found in Skeleton"), Args).ToString(), this)
335 Объявляет — bool bBaseClassIsExperimental = false;
336 Объявляет — bool bBaseClassIsEarlyAccess = false;
337 Объявляет — FString MostDerivedDevelopmentClassName;
338 Вызывает FObjectEditorUtils::GetClassDevelopmentStatus(GetClass(), bBaseClassIsExperimental, bBaseClassIsEarlyAccess, MostDerivedDevelopmentClassName)
339 Если (bBaseClassIsExperimental)
341   Вызывает MessageLog.Note(*(LOCTEXT("ExperimentalNode", "@@ - Node is experimental")).ToString(), this)
343 Если (bBaseClassIsEarlyAccess)
345   Вызывает MessageLog.Note(*(LOCTEXT("EarlyAccessNode", "@@ - Node is in early access")).ToString(), this)
348 Вызывает ValidateFunctionRef(GET_MEMBER_NAME_CHECKED(UAnimGraphNode_Base, InitialUpdateFunction), InitialUpdateFunction, LOCTEXT("InitialUpdateFunctionName", "Initial Update"), MessageLog)
349 Вызывает ValidateFunctionRef(GET_MEMBER_NAME_CHECKED(UAnimGraphNode_Base, BecomeRelevantFunction), BecomeRelevantFunction, LOCTEXT("BecomeRelevantFunctionName", "Become Relevant"), MessageLog)
350 Вызывает ValidateFunctionRef(GET_MEMBER_NAME_CHECKED(UAnimGraphNode_Base, UpdateFunction), UpdateFunction, LOCTEXT("UpdateFunctionName", "Update"), MessageLog)
```

<a id="sym-997443"></a>

## UAnimGraphNode_Base::CopyTermDefaultsToDefaultObject

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 353 · function

```
void UAnimGraphNode_Base::CopyTermDefaultsToDefaultObject(IAnimBlueprintCopyTermDefaultsContext & InCompilationContext,IAnimBlueprintNodeCopyTermDefaultsContext & InPerNodeContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 353–358

```
355 Вызывает InPerNodeContext.GetTargetProperty()->CopyCompleteValue(InPerNodeContext.GetDestinationPtr(), InPerNodeContext.GetSourcePtr())
357 Вызывает OnCopyTermDefaultsToDefaultObject(InCompilationContext, InPerNodeContext, OutCompiledData)
```

<a id="sym-997444"></a>

## UAnimGraphNode_Base::OverrideAssets

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 360 · function

```
void UAnimGraphNode_Base::OverrideAssets(IAnimBlueprintNodeOverrideAssetsContext & InContext) const
```

Передаёт управление OnOverrideAssets с аргументами InContext. Сам вызов записан как отдельная инструкция.

AST · строки 360–363

```
362 Вызывает OnOverrideAssets(InContext)
```

<a id="sym-997445"></a>

## UAnimGraphNode_Base::InternalPinCreation

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 365 · function

```
void UAnimGraphNode_Base::InternalPinCreation(TArray<UEdGraphPin * > * OldPins)
```

AST · строки 365–388

```
368 Вызывает PreloadRequiredAssets()
370 Объявляет — const UAnimationGraphSchema* Schema = GetDefault<UAnimationGraphSchema>();
371 Если (const FStructProperty* NodeStruct = GetFNodeProperty())
375   Объявляет — UObject* NodeDefaults = GetArchetype();
376   Объявляет — FAnimBlueprintNodeOptionalPinManager OptionalPinManager(this, OldPins);
377   Вызывает OptionalPinManager.AllocateDefaultPins(NodeStruct->Struct, NodeStruct->ContainerPtrToValuePtr<uint8>(this), NodeDefaults ? NodeStruct->ContainerPtrToValuePtr<uint8>(NodeDefaults) : nullptr)
381   Вызывает CreateOutputPins()
384 Если (Binding)
386   Вызывает Binding->OnInternalPinCreation(this)
```

<a id="sym-997446"></a>

## UAnimGraphNode_Base::AllocateDefaultPins

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 390 · function

```
void UAnimGraphNode_Base::AllocateDefaultPins()
```

AST · строки 390–395

```
392 Вызывает InternalPinCreation(nullptr)
394 Вызывает CreateCustomPins(nullptr)
```

<a id="sym-997447"></a>

## UAnimGraphNode_Base::ReconstructNode

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 397 · function

```
void UAnimGraphNode_Base::ReconstructNode()
```

AST · строки 397–405

```
399 Если (Binding)
401   Вызывает Binding->OnReconstructNode(this)
404 Вызывает Super::ReconstructNode()
```

<a id="sym-997448"></a>

## UAnimGraphNode_Base::ReallocatePinsDuringReconstruction

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 407 · function

```
void UAnimGraphNode_Base::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

AST · строки 407–414

```
409 Вызывает InternalPinCreation(&OldPins)
411 Вызывает CreateCustomPins(&OldPins)
413 Вызывает RestoreSplitPins(OldPins)
```

<a id="sym-997449"></a>

## UAnimGraphNode_Base::CanJumpToDefinition

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 416 · function

```
bool UAnimGraphNode_Base::CanJumpToDefinition() const
```

AST · строки 416–419

```
418 Возвращает GetJumpTargetForDoubleClick() != nullptr
```

<a id="sym-997450"></a>

## UAnimGraphNode_Base::JumpToDefinition

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 421 · function

```
void UAnimGraphNode_Base::JumpToDefinition() const
```

AST · строки 421–427

```
423 Если (UObject* HyperlinkTarget = GetJumpTargetForDoubleClick())
425   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(HyperlinkTarget)
```

<a id="sym-997451"></a>

## UAnimGraphNode_Base::GetNodeTitleColor

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 429 · function

```
FLinearColor UAnimGraphNode_Base::GetNodeTitleColor() const
```

AST · строки 429–432

```
431 Возвращает FLinearColor::Black
```

<a id="sym-997452"></a>

## UAnimGraphNode_Base::GetFNodeType

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 434 · function

```
UScriptStruct * UAnimGraphNode_Base::GetFNodeType() const
```

AST · строки 434–450

```
436 Объявляет — UScriptStruct* BaseFStruct = FAnimNode_Base::StaticStruct();
438 Цикл — for (TFieldIterator<FProperty> PropIt(GetClass(), EFieldIteratorFlags::IncludeSuper); PropIt; ++PropIt)
440   Если (FStructProperty* StructProp = CastField<FStructProperty>(*PropIt))
442     Если (StructProp->Struct->IsChildOf(BaseFStruct))
444       Возвращает StructProp->Struct
449 Возвращает NULL
```

<a id="sym-997453"></a>

## UAnimGraphNode_Base::GetFNodeProperty

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 452 · function

```
FStructProperty * UAnimGraphNode_Base::GetFNodeProperty() const
```

AST · строки 452–468

```
454 Объявляет — UScriptStruct* BaseFStruct = FAnimNode_Base::StaticStruct();
456 Цикл — for (TFieldIterator<FProperty> PropIt(GetClass(), EFieldIteratorFlags::IncludeSuper); PropIt; ++PropIt)
458   Если (FStructProperty* StructProp = CastField<FStructProperty>(*PropIt))
460     Если (StructProp->Struct->IsChildOf(BaseFStruct))
462       Возвращает StructProp
467 Возвращает NULL
```

<a id="sym-997454"></a>

## UAnimGraphNode_Base::GetFNode

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 470 · function

```
FAnimNode_Base * UAnimGraphNode_Base::GetFNode()
```

AST · строки 470–478

```
472 Если (FStructProperty* Property = GetFNodeProperty())
474   Возвращает Property->ContainerPtrToValuePtr<FAnimNode_Base>(this)
477 Возвращает nullptr
```

<a id="sym-997455"></a>

## UAnimGraphNode_Base::GetNodeCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 480 · function

```
FString UAnimGraphNode_Base::GetNodeCategory() const
```

Возвращает результат TEXT с аргументами "Misc.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 480–483

```
482 Возвращает TEXT("Misc.")
```

<a id="sym-997456"></a>

## UAnimGraphNode_Base::GetNodeAttributes

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 485 · function

```
void UAnimGraphNode_Base::GetNodeAttributes(TArray<TKeyValuePair<FString,FString>> & OutNodeAttributes) const
```

AST · строки 485–490

```
487 Вызывает OutNodeAttributes.Add( TKeyValuePair<FString, FString>( TEXT( "Type" ), TEXT( "AnimGraphNode" ) ))
488 Вызывает OutNodeAttributes.Add( TKeyValuePair<FString, FString>( TEXT( "Class" ), GetClass()->GetName() ))
489 Вызывает OutNodeAttributes.Add( TKeyValuePair<FString, FString>( TEXT( "Name" ), GetName() ))
```

<a id="sym-997457"></a>

## UAnimGraphNode_Base::GetMenuActions

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 492 · function

```
void UAnimGraphNode_Base::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 492–509

```
498 Объявляет — UClass* ActionKey = GetClass();
503 Если (ActionRegistrar.IsOpenForRegistration(ActionKey))
505   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
506   Вызывает check(NodeSpawner != nullptr)
507   Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-997458"></a>

## UAnimGraphNode_Base::GetMenuCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 511 · function

```
FText UAnimGraphNode_Base::GetMenuCategory() const
```

AST · строки 511–514

```
513 Возвращает FText::FromString(GetNodeCategory())
```

<a id="sym-997459"></a>

## UAnimGraphNode_Base::GetPinAssociatedProperty

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 516 · function

```
void UAnimGraphNode_Base::GetPinAssociatedProperty(const UScriptStruct * NodeType,const UEdGraphPin * InputPin,FProperty * & OutProperty,int32 & OutIndex) const
```

AST · строки 516–546

```
518 Записывает в OutProperty значение nullptr
519 Записывает в OutIndex значение INDEX_NONE
522 Объявляет — const FString PinNameStr = InputPin->PinName.ToString();
523 Объявляет — const int32 UnderscoreIndex = PinNameStr.Find(TEXT("_"), ESearchCase::CaseSensitive);
524 Если (UnderscoreIndex != INDEX_NONE)
526   Объявляет — const FString ArrayName = PinNameStr.Left(UnderscoreIndex);
528   Если (FArrayProperty* ArrayProperty = FindFProperty<FArrayProperty>(NodeType, *ArrayName))
530     Объявляет — const int32 ArrayIndex = FCString::Atoi(*(PinNameStr.Mid(UnderscoreIndex + 1)));
532     Записывает в OutProperty значение ArrayProperty
533     Записывает в OutIndex значение ArrayIndex
538 Если (OutProperty == nullptr)
540   Если (FProperty* Property = FindFProperty<FProperty>(NodeType, InputPin->PinName))
542     Записывает в OutProperty значение Property
543     Записывает в OutIndex значение INDEX_NONE
```

<a id="sym-997460"></a>

## UAnimGraphNode_Base::GetLinkIDLocation

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 548 · function

```
FPoseLinkMappingRecord UAnimGraphNode_Base::GetLinkIDLocation(const UScriptStruct * NodeType,UEdGraphPin * SourcePin)
```

AST · строки 548–587

```
550 Если (SourcePin->LinkedTo.Num() > 0)
552   Если (UAnimGraphNode_Base* LinkedNode = Cast<UAnimGraphNode_Base>(FBlueprintEditorUtils::FindFirstCompilerRelevantNode(SourcePin->LinkedTo[0])))
555     Объявляет — const FString SourcePinName = SourcePin->PinName.ToString();
556     Объявляет — const int32 UnderscoreIndex = SourcePinName.Find(TEXT("_"), ESearchCase::CaseSensitive);
557     Если (UnderscoreIndex != INDEX_NONE)
559       Объявляет — const FString ArrayName = SourcePinName.Left(UnderscoreIndex);
561       Если (FArrayProperty* ArrayProperty = FindFProperty<FArrayProperty>(NodeType, *ArrayName))
563         Если (FStructProperty* Property = CastField<FStructProperty>(ArrayProperty->Inner))
565           Если (Property->Struct->IsChildOf(FPoseLinkBase::StaticStruct()))
567             Объявляет — const int32 ArrayIndex = FCString::Atoi(*(SourcePinName.Mid(UnderscoreIndex + 1)));
568             Возвращает FPoseLinkMappingRecord::MakeFromArrayEntry(this, LinkedNode, ArrayProperty, ArrayIndex)
573     Иначе
575       Если (FStructProperty* Property = FindFProperty<FStructProperty>(NodeType, SourcePin->PinName))
577         Если (Property->Struct->IsChildOf(FPoseLinkBase::StaticStruct()))
579           Возвращает FPoseLinkMappingRecord::MakeFromMember(this, LinkedNode, Property)
586 Возвращает FPoseLinkMappingRecord::MakeInvalid()
```

<a id="sym-997461"></a>

## UAnimGraphNode_Base::CreatePinsForPoseLink

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 589 · function

```
void UAnimGraphNode_Base::CreatePinsForPoseLink(FProperty * PoseProperty,int32 ArrayIndex)
```

AST · строки 589–596

```
591 Объявляет — UScriptStruct* A2PoseStruct = FA2Pose::StaticStruct();
594 Объявляет — const FName NewPinName = (ArrayIndex == INDEX_NONE) ? PoseProperty->GetFName() : *FString::Printf(TEXT("%s_%d"), *(PoseProperty->GetName()), ArrayIndex);
595 Вызывает CreatePin(EGPD_Input, UAnimationGraphSchema::PC_Struct, A2PoseStruct, NewPinName)
```

<a id="sym-997462"></a>

## UAnimGraphNode_Base::PostProcessPinName

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 598 · function

```
void UAnimGraphNode_Base::PostProcessPinName(const UEdGraphPin * Pin,FString & DisplayName) const
```

AST · строки 598–607

```
600 Если (Pin->Direction == EGPD_Output)
602   Если (Pin->PinName == TEXT("Pose"))
604     Вызывает DisplayName.Reset()
```

<a id="sym-997463"></a>

## UAnimGraphNode_Base::CanCreateUnderSpecifiedSchema

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 609 · function

```
bool UAnimGraphNode_Base::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * DesiredSchema) const
```

AST · строки 609–612

```
611 Возвращает DesiredSchema->GetClass()->IsChildOf(UAnimationGraphSchema::StaticClass())
```

<a id="sym-997464"></a>

## UAnimGraphNode_Base::GetDocumentationLink

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 614 · function

```
FString UAnimGraphNode_Base::GetDocumentationLink() const
```

Возвращает результат TEXT с аргументами "Shared/GraphNodes/Animation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 614–617

```
616 Возвращает TEXT("Shared/GraphNodes/Animation")
```

<a id="sym-997465"></a>

## UAnimGraphNode_Base::GetPinHoverText

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 619 · function

```
void UAnimGraphNode_Base::GetPinHoverText(const UEdGraphPin & Pin,FString & HoverTextOut) const
```

AST · строки 619–633

```
621 Если (UAnimationGraphSchema::IsLocalSpacePosePin(Pin.PinType))
623   Записывает в HoverTextOut значение TEXT("Animation Pose")
625 Иначе
625   Если (UAnimationGraphSchema::IsComponentSpacePosePin(Pin.PinType))
627     Записывает в HoverTextOut значение TEXT("Animation Pose (Component Space)")
629   Иначе
631     Вызывает Super::GetPinHoverText(Pin, HoverTextOut)
```

<a id="sym-997466"></a>

## UAnimGraphNode_Base::ProcessDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 635 · function

```
void UAnimGraphNode_Base::ProcessDuringCompilation(IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 635–662

```
637 Объявляет — UAnimBlueprintExtension_Base* Extension = UAnimBlueprintExtension::GetExtension<UAnimBlueprintExtension_Base>(GetAnimBlueprint());
640 Вызывает Extension->ProcessPosePins(this, InCompilationContext, OutCompiledData)
643 Если (Binding)
645   Вызывает Binding->ProcessDuringCompilation(InCompilationContext, OutCompiledData)
649 Вызывает GetFNode()->InitialUpdateFunction.SetFromFunction(InitialUpdateFunction.ResolveMember<UFunction>(GetBlueprintClassFromNode()))
650 Вызывает GetFNode()->BecomeRelevantFunction.SetFromFunction(BecomeRelevantFunction.ResolveMember<UFunction>(GetBlueprintClassFromNode()))
651 Вызывает GetFNode()->UpdateFunction.SetFromFunction(UpdateFunction.ResolveMember<UFunction>(GetBlueprintClassFromNode()))
654 Если (Tag != NAME_None)
656   Объявляет — UAnimBlueprintExtension_Tag* TagExtension = UAnimBlueprintExtension::GetExtension<UAnimBlueprintExtension_Tag>(GetAnimBlueprint());
657   Вызывает TagExtension->AddTaggedNode(this, InCompilationContext)
661 Вызывает OnProcessDuringCompilation(InCompilationContext, OutCompiledData)
```

<a id="sym-997467"></a>

## UAnimGraphNode_Base::HandleAnimReferenceCollection

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 664 · function

```
void UAnimGraphNode_Base::HandleAnimReferenceCollection(UAnimationAsset * AnimAsset,TArray<UAnimationAsset * > & AnimationAssets) const
```

AST · строки 664–670

```
666 Если (AnimAsset)
668   Вызывает AnimAsset->HandleAnimReferenceCollection(AnimationAssets, true)
```

<a id="sym-997468"></a>

## UAnimGraphNode_Base::OnNodeSelected

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 672 · function

```
void UAnimGraphNode_Base::OnNodeSelected(bool bInIsSelected,FEditorModeTools & InModeTools,FAnimNode_Base * InRuntimeNode)
```

AST · строки 672–694

```
674 Объявляет — const FEditorModeID ModeID = GetEditorMode();
675 Если (ModeID != NAME_None)
677   Если (bInIsSelected)
679     Вызывает InModeTools.ActivateMode(ModeID)
680     Если (FEdMode* EdMode = InModeTools.GetActiveMode(ModeID))
682       Вызывает static_cast<IAnimNodeEditMode*>(EdMode)->EnterMode(this, InRuntimeNode)
685   Иначе
687     Если (FEdMode* EdMode = InModeTools.GetActiveMode(ModeID))
689       Вызывает static_cast<IAnimNodeEditMode*>(EdMode)->ExitMode()
691     Вызывает InModeTools.DeactivateMode(ModeID)
```

<a id="sym-997469"></a>

## UAnimGraphNode_Base::OnPoseWatchChanged

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 696 · function

```
void UAnimGraphNode_Base::OnPoseWatchChanged(const bool IsPoseWatchEnabled,TObjectPtr<class UPoseWatch> InPoseWatch,FEditorModeTools & InModeTools,FAnimNode_Base * InRuntimeNode)
```

AST · строки 696–729

```
698 Объявляет — const FEditorModeID ModeID = GetEditorMode();
699 Если (ModeID != NAME_None)
701   Если (IsPoseWatchEnabled)
703     Вызывает InModeTools.ActivateMode(ModeID)
704     Если (FEdMode* EdMode = InModeTools.GetActiveMode(ModeID))
706       Объявляет — const bool bSupportsPoseWatch = static_cast<IAnimNodeEditMode*>(EdMode)->SupportsPoseWatch() || EdMode->GetID() == AnimNodeEditModes::AnimNode;
710       Если (bSupportsPoseWatch)
712         Вызывает static_cast<IAnimNodeEditMode*>(EdMode)->RegisterPoseWatchedNode(this, InRuntimeNode)
714       Иначе
716         Вызывает InModeTools.DeactivateMode(ModeID)
720   Иначе
722     Если (FEdMode* EdMode = InModeTools.GetActiveMode(ModeID))
724       Вызывает static_cast<IAnimNodeEditMode*>(EdMode)->ExitMode()
726     Вызывает InModeTools.DeactivateMode(ModeID)
```

<a id="sym-997470"></a>

## UAnimGraphNode_Base::GetEditorMode

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 731 · function

```
FEditorModeID UAnimGraphNode_Base::GetEditorMode() const
```

AST · строки 731–734

```
733 Возвращает AnimNodeEditModes::AnimNode
```

<a id="sym-997471"></a>

## UAnimGraphNode_Base::Draw

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 736 · function

```
void UAnimGraphNode_Base::Draw(FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * PreviewSkelMeshComp,const bool IsSelected,const bool IsPoseWatchEnabled) const
```

AST · строки 736–742

```
738 Если (IsSelected)
740   Вызывает Draw(PDI, PreviewSkelMeshComp)
```

<a id="sym-997472"></a>

## UAnimGraphNode_Base::FindDebugAnimNode

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 744 · function

```
FAnimNode_Base * UAnimGraphNode_Base::FindDebugAnimNode(USkeletalMeshComponent * InPreviewSkelMeshComp) const
```

AST · строки 744–784

```
746 Объявляет — FAnimNode_Base* DebugNode = nullptr;
748 Если (InPreviewSkelMeshComp != nullptr)
750   Объявляет — auto FindDebugNode = [this](UAnimInstance* InAnimInstance) -> FAnimNode_Base* { if (!InAnimInstance) { return nullptr; } UAnimBlueprintGeneratedClass* AnimBlueprintClass = Cast<UAnimBlueprintGeneratedClass>(InAnimInstance->GetClass()); if (!AnimBlueprintClass) { return nullptr; } // Search for the node by GUID, since we can have multiple instantiations of this node, and therefore // different pointers from ourselves even though they represent the same node in the graph. const int32 AnimNodeIndex = AnimBlueprintClass->GetNodeIndexFromGuid(NodeGuid, EPropertySearchMode::Hierarchy); if (AnimNodeIndex == INDEX_NONE) { return nullptr; } return AnimBlueprintClass->GetAnimNodeProperties()[AnimNodeIndex]->ContainerPtrToValuePtr<FAnimNode_Base>(InAnimInstance); };
774   Записывает в DebugNode значение FindDebugNode(InPreviewSkelMeshComp->GetAnimInstance())
777   Если (!DebugNode)
779     Записывает в DebugNode значение FindDebugNode(InPreviewSkelMeshComp->GetPostProcessInstance())
783 Возвращает DebugNode
```

<a id="sym-997473"></a>

## UAnimGraphNode_Base::FindDebugAnimNode::__anon2c0cdd330102

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 751 · function

```
FAnimNode_Base * UAnimGraphNode_Base::FindDebugAnimNode::__anon2c0cdd330102(UAnimInstance* InAnimInstance)
```

Лямбда AST · строки 751–771

```
750 Захват лямбды — [this]
752 Если (!InAnimInstance)
754   Возвращает nullptr
756 Объявляет — UAnimBlueprintGeneratedClass* AnimBlueprintClass = Cast<UAnimBlueprintGeneratedClass>(InAnimInstance->GetClass());
757 Если (!AnimBlueprintClass)
759   Возвращает nullptr
764 Объявляет — const int32 AnimNodeIndex = AnimBlueprintClass->GetNodeIndexFromGuid(NodeGuid, EPropertySearchMode::Hierarchy);
765 Если (AnimNodeIndex == INDEX_NONE)
767   Возвращает nullptr
770 Возвращает AnimBlueprintClass->GetAnimNodeProperties()[AnimNodeIndex]->ContainerPtrToValuePtr<FAnimNode_Base>(InAnimInstance)
```

<a id="sym-997474"></a>

## UAnimGraphNode_Base::SupportsAssetClass

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 786 · function

```
EAnimAssetHandlerType UAnimGraphNode_Base::SupportsAssetClass(const UClass * AssetClass) const
```

AST · строки 786–789

```
788 Возвращает EAnimAssetHandlerType::NotSupported
```

<a id="sym-997475"></a>

## UAnimGraphNode_Base::PinDefaultValueChanged

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 792 · function

```
void UAnimGraphNode_Base::PinDefaultValueChanged(UEdGraphPin * Pin)
```

AST · строки 792–802

```
794 Вызывает Super::PinDefaultValueChanged(Pin)
796 Вызывает CopyPinDefaultsToNodeData(Pin)
798 Если (UAnimationGraph* AnimationGraph = Cast<UAnimationGraph>(GetGraph()))
800   Вызывает AnimationGraph->OnPinDefaultValueChanged.Broadcast(Pin)
```

<a id="sym-997476"></a>

## UAnimGraphNode_Base::GetPinMetaData

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 804 · function

```
FString UAnimGraphNode_Base::GetPinMetaData(FName InPinName,FName InKey)
```

AST · строки 804–823

```
806 Объявляет — FString MetaData = Super::GetPinMetaData(InPinName, InKey);
807 Если (MetaData.IsEmpty())
810   Если (FStructProperty* NodeStructProperty = GetFNodeProperty())
812     Цикл — for (TFieldIterator<FProperty> It(NodeStructProperty->Struct); It; ++It)
814       Объявляет — const FProperty* Property = *It;
815       Если (Property && Property->GetFName() == InPinName)
817         Возвращает Property->GetMetaData(InKey)
822 Возвращает MetaData
```

<a id="sym-997477"></a>

## UAnimGraphNode_Base::AddSearchMetaDataInfo

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 825 · function

```
void UAnimGraphNode_Base::AddSearchMetaDataInfo(TArray<struct FSearchTagDataPair> & OutTaggedMetaData) const
```

AST · строки 825–847

```
827 Вызывает Super::AddSearchMetaDataInfo(OutTaggedMetaData)
829 Объявляет — const auto ConditionallyTagNodeFuncRef = [&OutTaggedMetaData](const FMemberReference& FuncMember, const FText& LocText) { if (IsPotentiallyBoundFunction(FuncMember)) { const FText FunctionName = FText::FromName(FuncMember.GetMemberName()); OutTaggedMetaData.Add(FSearchTagDataPair(LocText, FunctionName)); } };
839 Вызывает ConditionallyTagNodeFuncRef(InitialUpdateFunction, LOCTEXT("InitialUpdateFunctionName", "Initial Update"))
840 Вызывает ConditionallyTagNodeFuncRef(BecomeRelevantFunction, LOCTEXT("BecomeRelevantFunctionName", "Become Relevant"))
841 Вызывает ConditionallyTagNodeFuncRef(UpdateFunction, LOCTEXT("UpdateFunctionName", "Update"))
843 Если (Tag != NAME_None)
845   Вызывает OutTaggedMetaData.Add(FSearchTagDataPair(LOCTEXT("Tag", "Tag"), FText::FromName(Tag)))
```

<a id="sym-997478"></a>

## UAnimGraphNode_Base::AddSearchMetaDataInfo::__anon2c0cdd330202

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 830 · function

```
UAnimGraphNode_Base::AddSearchMetaDataInfo::__anon2c0cdd330202(const FMemberReference& FuncMember, const FText& LocText)
```

Лямбда AST · строки 830–836

```
829 Захват лямбды — [&OutTaggedMetaData]
831 Если (IsPotentiallyBoundFunction(FuncMember))
833   Объявляет — const FText FunctionName = FText::FromName(FuncMember.GetMemberName());
834   Вызывает OutTaggedMetaData.Add(FSearchTagDataPair(LocText, FunctionName))
```

<a id="sym-997479"></a>

## UAnimGraphNode_Base::AddPinSearchMetaDataInfo

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 849 · function

```
void UAnimGraphNode_Base::AddPinSearchMetaDataInfo(const UEdGraphPin * InPin,TArray<struct FSearchTagDataPair> & OutTaggedMetaData) const
```

AST · строки 849–863

```
851 Вызывает Super::AddPinSearchMetaDataInfo(InPin, OutTaggedMetaData)
853 Если (Binding)
855   Объявляет — FName BindingName;
856   Объявляет — FProperty* PinProperty;
857   Объявляет — int32 OptionalPinIndex;
858   Если (GetPinBindingInfo(InPin->GetFName(), BindingName, PinProperty, OptionalPinIndex))
860     Вызывает Binding->AddPinSearchMetaDataInfo(InPin, BindingName, OutTaggedMetaData)
```

<a id="sym-997480"></a>

## UAnimGraphNode_Base::IsPinExposedAndLinked

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 865 · function

```
bool UAnimGraphNode_Base::IsPinExposedAndLinked(const FString & InPinName,const EEdGraphPinDirection InDirection) const
```

AST · строки 865–869

```
867 Объявляет — UEdGraphPin* Pin = FindPin(InPinName, InDirection);
868 Возвращает Pin != nullptr && Pin->LinkedTo.Num() > 0 && Pin->LinkedTo[0] != nullptr
```

<a id="sym-997481"></a>

## UAnimGraphNode_Base::IsPinExposedAndBound

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 871 · function

```
bool UAnimGraphNode_Base::IsPinExposedAndBound(const FString & InPinName,const EEdGraphPinDirection InDirection) const
```

AST · строки 871–875

```
873 Объявляет — UEdGraphPin* Pin = FindPin(InPinName, InDirection);
874 Возвращает Pin != nullptr && Pin->LinkedTo.Num() == 0 && Binding && Binding->HasBinding(Pin->GetFName(), true)
```

<a id="sym-997482"></a>

## UAnimGraphNode_Base::IsPinUnlinkedUnboundAndUnset

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 877 · function

```
bool UAnimGraphNode_Base::IsPinUnlinkedUnboundAndUnset(const FString & InPinName,const EEdGraphPinDirection InDirection) const
```

AST · строки 877–885

```
879 Объявляет — UEdGraphPin* Pin = FindPin(InPinName, InDirection);
880 Если (Pin)
882   Возвращает Pin->LinkedTo.Num() == 0 && (Binding == nullptr || !Binding->HasBinding(Pin->GetFName(), true)) && Pin->DefaultValue == Pin->AutogeneratedDefaultValue
884 Возвращает false
```

<a id="sym-997483"></a>

## UAnimGraphNode_Base::IsPinBindable

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 887 · function

```
bool UAnimGraphNode_Base::IsPinBindable(const UEdGraphPin * InPin) const
```

AST · строки 887–900

```
889 Если (const FProperty* PinProperty = GetPinProperty(InPin->GetFName()))
891   Объявляет — const int32 OptionalPinIndex = ShowPinForProperties.IndexOfByPredicate([PinProperty](const FOptionalPinFromProperty& InOptionalPin) { return PinProperty->GetFName() == InOptionalPin.PropertyName; });
896   Возвращает OptionalPinIndex != INDEX_NONE
899 Возвращает false
```

<a id="sym-997484"></a>

## UAnimGraphNode_Base::IsPinBindable::__anon2c0cdd330302

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 892 · function

```
UAnimGraphNode_Base::IsPinBindable::__anon2c0cdd330302(const FOptionalPinFromProperty& InOptionalPin)
```

Лямбда AST · строки 892–894

```
891 Захват лямбды — [PinProperty]
893 Возвращает PinProperty->GetFName() == InOptionalPin.PropertyName
```

<a id="sym-997485"></a>

## UAnimGraphNode_Base::GetPinBindingInfo

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 902 · function

```
bool UAnimGraphNode_Base::GetPinBindingInfo(FName InPinName,FName & OutBindingName,FProperty * & OutPinProperty,int32 & OutOptionalPinIndex) const
```

AST · строки 902–917

```
904 Записывает в OutPinProperty значение GetPinProperty(InPinName)
905 Если (OutPinProperty)
907   Записывает в OutOptionalPinIndex значение ShowPinForProperties.IndexOfByPredicate([OutPinProperty](const FOptionalPinFromProperty& InOptionalPin) { return OutPinProperty->GetFName() == InOptionalPin.PropertyName; })
912   Записывает в OutBindingName значение InPinName
913   Возвращает OutOptionalPinIndex != INDEX_NONE
916 Возвращает false
```

<a id="sym-997486"></a>

## UAnimGraphNode_Base::GetPinBindingInfo::__anon2c0cdd330402

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 908 · function

```
UAnimGraphNode_Base::GetPinBindingInfo::__anon2c0cdd330402(const FOptionalPinFromProperty& InOptionalPin)
```

Лямбда AST · строки 908–910

```
907 Захват лямбды — [OutPinProperty]
909 Возвращает OutPinProperty->GetFName() == InOptionalPin.PropertyName
```

<a id="sym-997487"></a>

## UAnimGraphNode_Base::HasBinding

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 919 · function

```
bool UAnimGraphNode_Base::HasBinding(FName InBindingName) const
```

AST · строки 919–927

```
921 Если (Binding)
923   Возвращает Binding->HasBinding(InBindingName, false)
926 Возвращает false
```

<a id="sym-997488"></a>

## UAnimGraphNode_Base::RedirectBinding

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 929 · function

```
bool UAnimGraphNode_Base::RedirectBinding(FName OldPropertyBindingName,FName NewPropertyBindingName)
```

AST · строки 929–964

```
931 Объявляет — bool bRenamed = false;
933 Если (Binding)
935   Объявляет — const FString OldPropertyBindingNameStr = OldPropertyBindingName.ToString();
936   Объявляет — const FString NewPropertyBindingNameStr = NewPropertyBindingName.ToString();
938   Вызывает Binding->UpdateBindingNames([this, &bRenamed, &OldPropertyBindingNameStr, &NewPropertyBindingNameStr](const FString& InBindingName) -> FString { // Ignore any property binding that does not match exactly with what we requested. if (InBindingName != OldPropertyBindingNameStr) { return InBindingName; } // We found our target binding name, replace it! bRenamed = true; return NewPropertyBindingNameStr; })
951   Если (bRenamed)
954     Если (HasBinding(OldPropertyBindingName))
956       Вызывает Binding->RemoveBindings(OldPropertyBindingName)
959     Вызывает Binding->Modify()
963 Возвращает bRenamed
```

<a id="sym-997489"></a>

## UAnimGraphNode_Base::RedirectBinding::__anon2c0cdd330502

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 939 · function

```
FString UAnimGraphNode_Base::RedirectBinding::__anon2c0cdd330502(const FString& InBindingName)
```

Лямбда AST · строки 939–949

```
938 Захват лямбды — [this, &bRenamed, &OldPropertyBindingNameStr, &NewPropertyBindingNameStr]
941 Если (InBindingName != OldPropertyBindingNameStr)
943   Возвращает InBindingName
947 Записывает в bRenamed значение true
948 Возвращает NewPropertyBindingNameStr
```

<a id="sym-997490"></a>

## UAnimGraphNode_Base::RemoveBindings

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 966 · function

```
void UAnimGraphNode_Base::RemoveBindings(FName InBindingName)
```

AST · строки 966–972

```
968 Если (Binding)
970   Возвращает Binding->RemoveBindings(InBindingName)
```

<a id="sym-997491"></a>

## UAnimGraphNode_Base::SetTag

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 974 · function

```
void UAnimGraphNode_Base::SetTag(FName InTag)
```

AST · строки 974–983

```
976 Объявляет — FName OldTag = Tag;
977 Записывает в Tag значение InTag
978 Если (Tag != OldTag)
980   Вызывает GetAnimBlueprint()->RequestRefreshExtensions()
981   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetAnimBlueprint())
```

<a id="sym-997492"></a>

## UAnimGraphNode_Base::GetPinProperty

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 985 · function

```
FProperty * UAnimGraphNode_Base::GetPinProperty(const UEdGraphPin * InPin) const
```

AST · строки 985–988

```
987 Возвращает GetPinProperty(InPin->GetFName())
```

<a id="sym-997493"></a>

## UAnimGraphNode_Base::GetPinProperty

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 991 · function

```
FProperty * UAnimGraphNode_Base::GetPinProperty(FName InPinName) const
```

AST · строки 991–998

```
994 Объявляет — FName ComparisonName = InPinName;
995 Вызывает ComparisonName.SetNumber(0)
997 Возвращает GetFNodeType()->FindPropertyByName(ComparisonName)
```

<a id="sym-997494"></a>

## UAnimGraphNode_Base::PinConnectionListChanged

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 1000 · function

```
void UAnimGraphNode_Base::PinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 1000–1016

```
1002 Вызывает Super::PinConnectionListChanged(Pin)
1004 Если (Pin->LinkedTo.Num() > 0)
1006   Если (Binding)
1010     Объявляет — FName ComparisonName = Pin->GetFName();
1011     Вызывает ComparisonName.SetNumber(0)
1013     Вызывает Binding->RemoveBindings(ComparisonName)
```

<a id="sym-997495"></a>

## UAnimGraphNode_Base::AutowireNewNode

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 1018 · function

```
void UAnimGraphNode_Base::AutowireNewNode(UEdGraphPin * FromPin)
```

AST · строки 1018–1056

```
1021 Если (FromPin && UAnimationGraphSchema::IsPosePin(FromPin->PinType))
1023   Объявляет — auto FindFirstPosePinInDirection = [this](EEdGraphPinDirection Direction) -> UEdGraphPin* { UEdGraphPin** PinToConnectTo = Pins.FindByPredicate([Direction](UEdGraphPin* Pin) -> bool { return Pin && Pin->Direction == Direction && UAnimationGraphSchema::IsPosePin(Pin->PinType); }); return PinToConnectTo ? *PinToConnectTo : nullptr; };
1034   Объявляет — UEdGraphPin* LinkedPin = FromPin->LinkedTo.Num() == 1 ? FromPin->LinkedTo[0] : nullptr;
1035   Если (LinkedPin && UAnimationGraphSchema::IsPosePin(LinkedPin->PinType))
1038     Объявляет — UEdGraphPin* PinToConnectTo = FindFirstPosePinInDirection(FromPin->Direction);
1039     Если (PinToConnectTo)
1041       Вызывает ensure(GetSchema()->TryCreateConnection(LinkedPin, PinToConnectTo))
1046   Объявляет — UEdGraphPin* PinToConnectTo = FindFirstPosePinInDirection(FromPin->Direction == EEdGraphPinDirection::EGPD_Input ? EEdGraphPinDirection::EGPD_Output : EEdGraphPinDirection::EGPD_Input);
1047   Если (PinToConnectTo)
1049     Вызывает ensure(GetSchema()->TryCreateConnection(FromPin, PinToConnectTo))
1052 Иначе
1054   Вызывает UK2Node::AutowireNewNode(FromPin)
```

<a id="sym-997496"></a>

## UAnimGraphNode_Base::AutowireNewNode::__anon2c0cdd330602

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 1024 · function

```
UEdGraphPin * UAnimGraphNode_Base::AutowireNewNode::__anon2c0cdd330602(EEdGraphPinDirection Direction)
```

Лямбда AST · строки 1024–1031

```
1023 Захват лямбды — [this]
1025 Объявляет — UEdGraphPin** PinToConnectTo = Pins.FindByPredicate([Direction](UEdGraphPin* Pin) -> bool { return Pin && Pin->Direction == Direction && UAnimationGraphSchema::IsPosePin(Pin->PinType); });
1030 Возвращает PinToConnectTo ? *PinToConnectTo : nullptr
```

<a id="sym-997497"></a>

## UAnimGraphNode_Base::AutowireNewNode::__anon2c0cdd330602::__anon2c0cdd330702

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 1026 · function

```
bool UAnimGraphNode_Base::AutowireNewNode::__anon2c0cdd330602::__anon2c0cdd330702(UEdGraphPin* Pin)
```

Лямбда AST · строки 1026–1028

```
1025 Захват лямбды — [Direction]
1027 Возвращает Pin && Pin->Direction == Direction && UAnimationGraphSchema::IsPosePin(Pin->PinType)
```

<a id="sym-997498"></a>

## UAnimGraphNode_Base::MakePropertyBindingWidget

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 1058 · function

```
TSharedRef<SWidget> UAnimGraphNode_Base::MakePropertyBindingWidget(const FAnimPropertyBindingWidgetArgs & InArgs)
```

AST · строки 1058–1087

```
1060 Объявляет — const UAnimGraphNode_Base* FirstAnimGraphNode = InArgs.Nodes[0];
1061 Объявляет — UClass* BindingClass = FirstAnimGraphNode->Binding ? FirstAnimGraphNode->Binding->GetClass() : nullptr;
1062 Объявляет — UAnimGraphNodeBinding* BindingCDO = BindingClass ? CastChecked<UAnimGraphNodeBinding>(BindingClass->GetDefaultObject()) : nullptr;
1065 Если (InArgs.Nodes.Num() > 0)
1067   Цикл — for (int32 NodeIndex = 1; NodeIndex < InArgs.Nodes.Num(); ++NodeIndex)
1069     Объявляет — UAnimGraphNode_Base* OtherAnimGraphNode = InArgs.Nodes[NodeIndex];
1070     Объявляет — UClass* OtherBindingClass = OtherAnimGraphNode->Binding ? OtherAnimGraphNode->Binding->GetClass() : nullptr;
1071     Если (OtherBindingClass == nullptr || BindingClass != OtherBindingClass)
1073       Записывает в BindingCDO значение nullptr
1074       Выходит из ближайшего цикла или switch — break;
1079 Если (BindingCDO)
1081   Возвращает BindingCDO->MakePropertyBindingWidget(InArgs)
1083 Иначе
1085   Возвращает SNew(SSpacer)
```

<a id="sym-997499"></a>

## UAnimGraphNode_Base::HandleVariableRenamed

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 1089 · function

```
void UAnimGraphNode_Base::HandleVariableRenamed(UBlueprint * InBlueprint,UClass * InVariableClass,UEdGraph * InGraph,const FName & InOldVarName,const FName & InNewVarName)
```

AST · строки 1089–1095

```
1091 Если (Binding)
1093   Вызывает Binding->HandleVariableRenamed(InBlueprint, InVariableClass, InGraph, InOldVarName, InNewVarName)
```

<a id="sym-997500"></a>

## UAnimGraphNode_Base::HandleFunctionRenamed

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 1097 · function

```
void UAnimGraphNode_Base::HandleFunctionRenamed(UBlueprint * InBlueprint,UClass * InFunctionClass,UEdGraph * InGraph,const FName & InOldFuncName,const FName & InNewFuncName)
```

AST · строки 1097–1103

```
1099 Если (Binding)
1101   Вызывает Binding->HandleFunctionRenamed(InBlueprint, InFunctionClass, InGraph, InOldFuncName, InNewFuncName)
```

<a id="sym-997501"></a>

## UAnimGraphNode_Base::ReplaceReferences

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 1105 · function

```
void UAnimGraphNode_Base::ReplaceReferences(UBlueprint * InBlueprint,UBlueprint * InReplacementBlueprint,const FMemberReference & InSource,const FMemberReference & InReplacement)
```

AST · строки 1105–1111

```
1107 Если (Binding)
1109   Вызывает Binding->ReplaceReferences(InBlueprint, InReplacementBlueprint, InSource, InReplacement)
```

<a id="sym-997502"></a>

## UAnimGraphNode_Base::ReferencesVariable

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 1113 · function

```
bool UAnimGraphNode_Base::ReferencesVariable(const FName & InVarName,const UStruct * InScope) const
```

AST · строки 1113–1121

```
1115 Если (Binding)
1117   Возвращает Binding->ReferencesVariable(InVarName, InScope)
1120 Возвращает false
```

<a id="sym-997503"></a>

## UAnimGraphNode_Base::ReferencesFunction

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 1123 · function

```
bool UAnimGraphNode_Base::ReferencesFunction(const FName & InFunctionName,const UStruct * InScope) const
```

AST · строки 1123–1132

```
1125 Если (Binding && Binding->ReferencesFunction(InFunctionName, InScope))
1127   Возвращает true
1131 Возвращает InitialUpdateFunction.GetMemberName() == InFunctionName || BecomeRelevantFunction.GetMemberName() == InFunctionName || UpdateFunction.GetMemberName() == InFunctionName
```

<a id="sym-997504"></a>

## UAnimGraphNode_Base::PostEditRefreshDebuggedComponent

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 1134 · function

```
void UAnimGraphNode_Base::PostEditRefreshDebuggedComponent()
```

AST · строки 1134–1155

```
1136 Если (FAnimNode_Base* DebuggedAnimNode = GetDebuggedAnimNode())
1138   Если (const IAnimClassInterface* AnimClassInterface = DebuggedAnimNode->GetAnimClassInterface())
1140     Если (const UAnimInstance* HostingInstance = Cast<UAnimInstance>(IAnimClassInterface::GetObjectPtrFromAnimNode(AnimClassInterface, DebuggedAnimNode)))
1142       Если (UWorld* World = HostingInstance->GetWorld())
1144         Если (World->IsPaused() || World->WorldType == EWorldType::Editor)
1146           Если (USkeletalMeshComponent* SkelMeshComponent = HostingInstance->GetSkelMeshComponent())
1148             Вызывает SkelMeshComponent->RefreshBoneTransforms()
```

<a id="sym-997505"></a>

## UAnimGraphNode_Base::GetObjectBeingDebugged

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 1157 · function

```
UObject * UAnimGraphNode_Base::GetObjectBeingDebugged() const
```

AST · строки 1157–1165

```
1159 Если (UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNode(this))
1161   Возвращает Blueprint->GetObjectBeingDebugged()
1164 Возвращает nullptr
```

<a id="sym-997506"></a>

## UAnimGraphNode_Base::IsPotentiallyBoundFunction

Source/Editor/AnimGraph/Private/AnimGraphNode_Base.cpp, строка 1167 · function

```
bool UAnimGraphNode_Base::IsPotentiallyBoundFunction(const FMemberReference & FunctionReference)
```

AST · строки 1167–1170

```
1169 Возвращает FunctionReference.GetMemberGuid().IsValid() || FunctionReference.GetMemberName() != NAME_None
```

<a id="sym-997507"></a>

## UAnimGraphNode_BlendBoneByChannel::UAnimGraphNode_BlendBoneByChannel

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendBoneByChannel.cpp, строка 12 · function

```
UAnimGraphNode_BlendBoneByChannel::UAnimGraphNode_BlendBoneByChannel(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-997508"></a>

## UAnimGraphNode_BlendBoneByChannel::GetNodeCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendBoneByChannel.cpp, строка 17 · function

```
FString UAnimGraphNode_BlendBoneByChannel::GetNodeCategory() const
```

Возвращает результат TEXT с аргументами "Animation|Blends". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает TEXT("Animation|Blends")
```

<a id="sym-997509"></a>

## UAnimGraphNode_BlendBoneByChannel::GetNodeTitleColor

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendBoneByChannel.cpp, строка 22 · function

```
FLinearColor UAnimGraphNode_BlendBoneByChannel::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.75f, 0.75f, 0.75f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает FLinearColor(0.75f, 0.75f, 0.75f)
```

<a id="sym-997510"></a>

## UAnimGraphNode_BlendBoneByChannel::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendBoneByChannel.cpp, строка 27 · function

```
FText UAnimGraphNode_BlendBoneByChannel::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "BlendBoneByChannelTooltip", "Blend bones by channel from two poses together.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает LOCTEXT("BlendBoneByChannelTooltip", "Blend bones by channel from two poses together.")
```

<a id="sym-997511"></a>

## UAnimGraphNode_BlendBoneByChannel::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendBoneByChannel.cpp, строка 32 · function

```
FText UAnimGraphNode_BlendBoneByChannel::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "BlendBoneByChannel", "Blend Bone By Channel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает LOCTEXT("BlendBoneByChannel", "Blend Bone By Channel")
```

<a id="sym-997512"></a>

## UAnimGraphNode_BlendListBase::UAnimGraphNode_BlendListBase

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListBase.cpp, строка 13 · function

```
UAnimGraphNode_BlendListBase::UAnimGraphNode_BlendListBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–17

```
14 Инициализирует — : Super(ObjectInitializer) , RemovedPinArrayIndex(INDEX_NONE)
16 Пустое тело функции.
```

<a id="sym-997513"></a>

## UAnimGraphNode_BlendListBase::Serialize

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListBase.cpp, строка 19 · function

```
void UAnimGraphNode_BlendListBase::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 19–53

```
22 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
23 Если (Ar.IsLoading())
25   Объявляет — FAnimNode_BlendListBase* Node = static_cast<FAnimNode_BlendListBase*>(GetFNode());
26   Объявляет — const int32 CustomVersion = Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID);
27   Если (CustomVersion < FFortniteMainBranchObjectVersion::ChangeDefaultAlphaBlendType)
31     Записывает в Node->BlendType значение EAlphaBlendOption::Linear
35 Вызывает Super::Serialize(Ar)
37 Если (Ar.IsLoading())
39   Объявляет — FAnimNode_BlendListBase* Node = static_cast<FAnimNode_BlendListBase*>(GetFNode());
41   Если (Node != nullptr)
43     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Handle deprecation if (Node->bResetChildOnActivation_DEPRECATED)
47     Записывает в Node->ChildUpateMode значение EBlendListChildUpdateMode::ResetChildOnActivate
48     Записывает в Node->bResetChildOnActivation_DEPRECATED значение false
50     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-997514"></a>

## UAnimGraphNode_BlendListBase::GetNodeTitleColor

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListBase.cpp, строка 55 · function

```
FLinearColor UAnimGraphNode_BlendListBase::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.2f, 0.8f, 0.2f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает FLinearColor(0.2f, 0.8f, 0.2f)
```

<a id="sym-997515"></a>

## UAnimGraphNode_BlendListBase::PostEditChangeProperty

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListBase.cpp, строка 60 · function

```
void UAnimGraphNode_BlendListBase::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 60–70

```
62 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : NAME_None);
64 Если ((PropertyName == TEXT("Node")))
66   Вызывает ReconstructNode()
69 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-997516"></a>

## UAnimGraphNode_BlendListBase::GetNodeCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListBase.cpp, строка 72 · function

```
FString UAnimGraphNode_BlendListBase::GetNodeCategory() const
```

Возвращает результат TEXT с аргументами "Animation|Blends". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает TEXT("Animation|Blends")
```

<a id="sym-997517"></a>

## UAnimGraphNode_BlendListBase::RemovePinsFromOldPins

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListBase.cpp, строка 77 · function

```
void UAnimGraphNode_BlendListBase::RemovePinsFromOldPins(TArray<UEdGraphPin * > & OldPins,int32 RemovedArrayIndex)
```

AST · строки 77–133

```
79 Объявляет — TArray<FString> RemovedPropertyNames;
80 Объявляет — TArray<FName> NewPinNames;
83 Цикл — for (int32 NewPinIndx = 0; NewPinIndx < Pins.Num(); NewPinIndx++)
85   Вызывает NewPinNames.Add(Pins[NewPinIndx]->PinName)
89 Цикл — for (int32 OldPinIdx = 0; OldPinIdx < OldPins.Num(); OldPinIdx++)
91   Объявляет — const FName OldPinName = OldPins[OldPinIdx]->PinName;
92   Если (!NewPinNames.Contains(OldPinName))
94     Объявляет — const FString OldPinNameStr = OldPinName.ToString();
95     Объявляет — const int32 UnderscoreIndex = OldPinNameStr.Find(TEXT("_"), ESearchCase::CaseSensitive);
96     Если (UnderscoreIndex != INDEX_NONE)
98       Объявляет — FString PropertyName = OldPinNameStr.Left(UnderscoreIndex);
99       Вызывает RemovedPropertyNames.Add(MoveTemp(PropertyName))
104 Цикл — for (int32 PinIdx = 0; PinIdx < OldPins.Num(); PinIdx++)
107   Объявляет — const FString OldPinNameStr = OldPins[PinIdx]->PinName.ToString();
108   Объявляет — const int32 UnderscoreIndex = OldPinNameStr.Find(TEXT("_"), ESearchCase::CaseSensitive);
110   Если (UnderscoreIndex != INDEX_NONE)
112     Объявляет — const FString PropertyName = OldPinNameStr.Left(UnderscoreIndex);
114     Если (RemovedPropertyNames.Contains(PropertyName))
116       Объявляет — const int32 ArrayIndex = FCString::Atoi(*(OldPinNameStr.Mid(UnderscoreIndex + 1)));
120       Если (ArrayIndex == RemovedArrayIndex)
122         Вызывает OldPins[PinIdx]->MarkAsGarbage()
123         Вызывает OldPins.RemoveAt(PinIdx)
124         Операция — --PinIdx
126       Иначе
126         Если (ArrayIndex > RemovedArrayIndex)
128           Записывает в OldPins[PinIdx]->PinName значение *FString::Printf(TEXT("%s_%d"), *PropertyName, ArrayIndex - 1)
```

<a id="sym-997518"></a>

## UAnimGraphNode_BlendListBase::ReallocatePinsDuringReconstruction

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListBase.cpp, строка 135 · function

```
void UAnimGraphNode_BlendListBase::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

AST · строки 135–147

```
137 Вызывает Super::ReallocatePinsDuringReconstruction(OldPins)
140 Если (RemovedPinArrayIndex != INDEX_NONE)
142   Вызывает RemovePinsFromOldPins(OldPins, RemovedPinArrayIndex)
145   Записывает в RemovedPinArrayIndex значение INDEX_NONE
```

<a id="sym-997519"></a>

## UAnimGraphNode_BlendListBase::GetOutputLinkAttributes

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListBase.cpp, строка 149 · function

```
void UAnimGraphNode_BlendListBase::GetOutputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

AST · строки 149–160

```
151 Если (GetFNodeProperty()->Struct->IsChildOf(FAnimNode_BlendListBase::StaticStruct()))
153   Объявляет — const FAnimNode_BlendListBase* BaseNode = GetFNodeProperty()->ContainerPtrToValuePtr<FAnimNode_BlendListBase>(this);
155   Если (BaseNode->GetTransitionType() == EBlendListTransitionType::Inertialization)
157     Вызывает OutAttributes.Add(UE::Anim::IInertializationRequester::Attribute)
```

<a id="sym-997520"></a>

## UAnimGraphNode_BlendListByBool::UAnimGraphNode_BlendListByBool

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListByBool.cpp, строка 13 · function

```
UAnimGraphNode_BlendListByBool::UAnimGraphNode_BlendListByBool(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–18

```
14 Инициализирует — : Super(ObjectInitializer)
16 Вызывает Node.AddPose()
17 Вызывает Node.AddPose()
```

<a id="sym-997521"></a>

## UAnimGraphNode_BlendListByBool::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListByBool.cpp, строка 20 · function

```
FText UAnimGraphNode_BlendListByBool::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "UAnimGraphNode_BlendListByBool_Tooltip", "Blend Poses by bool". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает LOCTEXT("UAnimGraphNode_BlendListByBool_Tooltip", "Blend Poses by bool")
```

<a id="sym-997522"></a>

## UAnimGraphNode_BlendListByBool::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListByBool.cpp, строка 25 · function

```
FText UAnimGraphNode_BlendListByBool::GetTooltipText() const
```

AST · строки 25–28

```
27 Возвращает LOCTEXT("UAnimGraphNode_BlendListByBool_Title", "Blend List (by bool)")
```

<a id="sym-997523"></a>

## UAnimGraphNode_BlendListByBool::CustomizePinData

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListByBool.cpp, строка 30 · function

```
void UAnimGraphNode_BlendListByBool::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

AST · строки 30–50

```
32 Объявляет — FName BlendPoses(TEXT("BlendPose"));
33 Объявляет — FName BlendTimes(TEXT("BlendTime"));
35 Если (ArrayIndex != INDEX_NONE)
38   Объявляет — FFormatNamedArguments Args;
39   Вызывает Args.Add(TEXT("TrueFalse"), (ArrayIndex == 0) ? LOCTEXT("True", "True") : LOCTEXT("False", "False"))
41   Если (SourcePropertyName == BlendPoses)
43     Записывает в Pin->PinFriendlyName значение FText::Format(LOCTEXT("BoolPoseFriendlyName", "{TrueFalse} Pose"), Args)
45   Иначе
45     Если (SourcePropertyName == BlendTimes)
47       Записывает в Pin->PinFriendlyName значение FText::Format(LOCTEXT("BoolBlendTimeFriendlyName", "{TrueFalse} Blend Time"), Args)
```

<a id="sym-997524"></a>

## UAnimGraphNode_BlendListByEnum::UAnimGraphNode_BlendListByEnum

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListByEnum.cpp, строка 28 · function

```
UAnimGraphNode_BlendListByEnum::UAnimGraphNode_BlendListByEnum(const FObjectInitializer & ObjectInitializer)
```

AST · строки 28–33

```
29 Инициализирует — : Super(ObjectInitializer)
32 Вызывает Node.AddPose()
```

<a id="sym-997525"></a>

## UAnimGraphNode_BlendListByEnum::GetMenuCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListByEnum.cpp, строка 35 · function

```
FText UAnimGraphNode_BlendListByEnum::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_BlendListByEnum_GetMenuCategory", "Animation|Blends". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает LOCTEXT("AnimGraphNode_BlendListByEnum_GetMenuCategory", "Animation|Blends")
```

<a id="sym-997526"></a>

## UAnimGraphNode_BlendListByEnum::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListByEnum.cpp, строка 40 · function

```
FText UAnimGraphNode_BlendListByEnum::GetTooltipText() const
```

Возвращает результат GetNodeTitle с аргументами ENodeTitleType::ListView. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–44

```
43 Возвращает GetNodeTitle(ENodeTitleType::ListView)
```

<a id="sym-997527"></a>

## UAnimGraphNode_BlendListByEnum::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListByEnum.cpp, строка 46 · function

```
FText UAnimGraphNode_BlendListByEnum::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 46–63

```
48 Если (BoundEnum == nullptr)
50   Возвращает LOCTEXT("AnimGraphNode_BlendListByEnum_TitleError", "Blend Poses by enum")
55 Иначе
57   Объявляет — FFormatNamedArguments Args;
58   Вызывает Args.Add(TEXT("EnumName"), FText::FromString(BoundEnum->GetName()))
60   Вызывает CachedNodeTitle.SetCachedText(FText::Format(LOCTEXT("AnimGraphNode_BlendListByEnum_Title", "Blend Poses ({EnumName})"), Args), this)
62 Возвращает CachedNodeTitle
```

<a id="sym-997528"></a>

## UAnimGraphNode_BlendListByEnum::GetMenuActions

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListByEnum.cpp, строка 65 · function

```
void UAnimGraphNode_BlendListByEnum::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 65–93

```
67 Если (!GetDefault<UAnimGraphSettings>()->bShowInstancedEnumBlendAnimNodeBlueprintActions)
69   Вызывает Super::GetMenuActions(ActionRegistrar)
70   Завершает вызов без значения
73 Операция — struct GetMenuActions_Utils { static void SetNodeEnum(UEdGraphNode* NewNode, bool /*bIsTemplateNode*/, TWeakObjectPtr<UEnum> NonConstEnumPtr) { UAnimGraphNode_BlendListByEnum* BlendListEnumNode = CastChecked<UAnimGraphNode_BlendListByEnum>(NewNode); BlendListEnumNode->BoundEnum = NonConstEnumPtr.Get(); } }
82 Объявляет — UClass* NodeClass = GetClass();
84 Вызывает ActionRegistrar.RegisterEnumActions( FBlueprintActionDatabaseRegistrar::FMakeEnumSpawnerDelegate::CreateLambda([NodeClass](const UEnum* Enum)->UBlueprintNodeSpawner* { UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(NodeClass); check(NodeSpawner != nullptr); TWeakObjectPtr<UEnum> NonConstEnumPtr = MakeWeakObjectPtr(const_cast<UEnum*>(Enum)); NodeSpawner->CustomizeNodeDelegate = UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateStatic(GetMenuActions_Utils::SetNodeEnum, NonConstEnumPtr); return NodeSpawner; }) )
```

<a id="sym-997529"></a>

## UAnimGraphNode_BlendListByEnum::GetMenuActions::GetMenuActions_Utils::SetNodeEnum

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListByEnum.cpp, строка 75 · function

```
void UAnimGraphNode_BlendListByEnum::GetMenuActions::GetMenuActions_Utils::SetNodeEnum(UEdGraphNode * NewNode,bool,TWeakObjectPtr<UEnum> NonConstEnumPtr)
```

AST · строки 75–79

```
77 Объявляет — UAnimGraphNode_BlendListByEnum* BlendListEnumNode = CastChecked<UAnimGraphNode_BlendListByEnum>(NewNode);
78 Записывает в BlendListEnumNode->BoundEnum значение NonConstEnumPtr.Get()
```

<a id="sym-997530"></a>

## UAnimGraphNode_BlendListByEnum::GetMenuActions::__anon6ca4f5690102

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListByEnum.cpp, строка 85 · function

```
UBlueprintNodeSpawner * UAnimGraphNode_BlendListByEnum::GetMenuActions::__anon6ca4f5690102(const UEnum* Enum)
```

Лямбда AST · строки 85–92

```
84 Захват лямбды — [NodeClass]
86 Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(NodeClass);
87 Вызывает check(NodeSpawner != nullptr)
88 Объявляет — TWeakObjectPtr<UEnum> NonConstEnumPtr = MakeWeakObjectPtr(const_cast<UEnum*>(Enum));
89 Записывает в NodeSpawner->CustomizeNodeDelegate значение UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateStatic(GetMenuActions_Utils::SetNodeEnum, NonConstEnumPtr)
91 Возвращает NodeSpawner
```

<a id="sym-997531"></a>

## UAnimGraphNode_BlendListByEnum::GetNodeContextMenuActions

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListByEnum.cpp, строка 95 · function

```
void UAnimGraphNode_BlendListByEnum::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 95–141

```
97 Если (!Context->bIsDebugging && BoundEnum)
99   Если (Context->Pin && (Context->Pin->Direction == EGPD_Input))
101     Объявляет — int32 RawArrayIndex = 0;
102     Объявляет — bool bIsPosePin = false;
103     Объявляет — bool bIsTimePin = false;
104     Вызывает GetPinInformation(Context->Pin->PinName.ToString(), /*out*/ RawArrayIndex, /*out*/ bIsPosePin, /*out*/ bIsTimePin)
106     Если (bIsPosePin || bIsTimePin)
108       Объявляет — const int32 ExposedEnumIndex = RawArrayIndex - 1;
110       Если (ExposedEnumIndex != INDEX_NONE)
113         Объявляет — FUIAction Action = FUIAction( FExecuteAction::CreateUObject( const_cast<UAnimGraphNode_BlendListByEnum*>(this), &UAnimGraphNode_BlendListByEnum::RemovePinFromBlendList, const_cast<UEdGraphPin*>(Context->Pin)) );
114         Объявляет — FToolMenuSection& Section = Menu->AddSection("RemovePose");
115         Вызывает Section.AddMenuEntry("RemovePose", LOCTEXT("RemovePose", "Remove Pose"), FText::GetEmpty(), FSlateIcon(), Action)
121   Объявляет — FToolMenuSection* Section = nullptr;
122   Объявляет — const int32 MaxIndex = BoundEnum->NumEnums() - 1;
123   Цикл — for (int32 Index = 0; Index < MaxIndex; ++Index)
125     Объявляет — FName ElementName = BoundEnum->GetNameByIndex(Index);
126     Если (!VisibleEnumEntries.Contains(ElementName))
128       Объявляет — FText PrettyElementName = BoundEnum->GetDisplayNameTextByIndex(Index);
131       Если (!Section)
133         Записывает в Section значение &Menu->AddSection("AnimGraphNodeAddElementPin", LOCTEXT("ExposeHeader", "Add pin for element"))
136       Объявляет — FUIAction Action = FUIAction( FExecuteAction::CreateUObject( const_cast<UAnimGraphNode_BlendListByEnum*>(this), &UAnimGraphNode_BlendListByEnum::ExposeEnumElementAsPin, ElementName) );
137       Вызывает Section->AddMenuEntry(NAME_None, PrettyElementName, PrettyElementName, FSlateIcon(), Action)
```

<a id="sym-997532"></a>

## UAnimGraphNode_BlendListByEnum::ExposeEnumElementAsPin

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListByEnum.cpp, строка 143 · function

```
void UAnimGraphNode_BlendListByEnum::ExposeEnumElementAsPin(FName EnumElementName)
```

AST · строки 143–158

```
145 Если (!VisibleEnumEntries.Contains(EnumElementName))
147   Объявляет — FScopedTransaction Transaction( LOCTEXT("ExposeElement", "ExposeElement") );
148   Вызывает Modify()
150   Вызывает VisibleEnumEntries.Add(EnumElementName)
152   Вызывает Node.AddPose()
154   Вызывает ReconstructNode()
156   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
```

<a id="sym-997533"></a>

## UAnimGraphNode_BlendListByEnum::RemovePinFromBlendList

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListByEnum.cpp, строка 160 · function

```
void UAnimGraphNode_BlendListByEnum::RemovePinFromBlendList(UEdGraphPin * Pin)
```

AST · строки 160–192

```
162 Объявляет — int32 RawArrayIndex = 0;
163 Объявляет — bool bIsPosePin = false;
164 Объявляет — bool bIsTimePin = false;
165 Вызывает GetPinInformation(Pin->PinName.ToString(), /*out*/ RawArrayIndex, /*out*/ bIsPosePin, /*out*/ bIsTimePin)
167 Объявляет — const int32 ExposedEnumIndex = (bIsPosePin || bIsTimePin) ? (RawArrayIndex - 1) : INDEX_NONE;
169 Если (ExposedEnumIndex != INDEX_NONE)
171   Объявляет — FScopedTransaction Transaction( LOCTEXT("RemovePin", "RemovePin") );
172   Вызывает Modify()
175   Вызывает VisibleEnumEntries.RemoveAt(ExposedEnumIndex)
178   Объявляет — FProperty* AssociatedProperty;
179   Объявляет — int32 ArrayIndex;
180   Вызывает GetPinAssociatedProperty(GetFNodeType(), Pin, /*out*/ AssociatedProperty, /*out*/ ArrayIndex)
182   Вызывает ensure(ArrayIndex == (ExposedEnumIndex + 1))
185   Записывает в RemovedPinArrayIndex значение ArrayIndex
186   Вызывает Node.RemovePose(ArrayIndex)
187   Вызывает Pin->SetSavePinIfOrphaned(false)
188   Вызывает ReconstructNode()
190   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
```

<a id="sym-997534"></a>

## UAnimGraphNode_BlendListByEnum::GetPinInformation

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListByEnum.cpp, строка 194 · function

```
void UAnimGraphNode_BlendListByEnum::GetPinInformation(const FString & InPinName,int32 & Out_PinIndex,bool & Out_bIsPosePin,bool & Out_bIsTimePin)
```

AST · строки 194–211

```
196 Объявляет — const int32 UnderscoreIndex = InPinName.Find(TEXT("_"), ESearchCase::CaseSensitive);
197 Если (UnderscoreIndex != INDEX_NONE)
199   Объявляет — const FString ArrayName = InPinName.Left(UnderscoreIndex);
200   Записывает в Out_PinIndex значение FCString::Atoi(*(InPinName.Mid(UnderscoreIndex + 1)))
202   Записывает в Out_bIsPosePin значение (ArrayName == TEXT("BlendPose"))
203   Записывает в Out_bIsTimePin значение (ArrayName == TEXT("BlendTime"))
205 Иначе
207   Записывает в Out_bIsPosePin значение false
208   Записывает в Out_bIsTimePin значение false
209   Записывает в Out_PinIndex значение INDEX_NONE
```

<a id="sym-997535"></a>

## UAnimGraphNode_BlendListByEnum::CustomizePinData

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListByEnum.cpp, строка 213 · function

```
void UAnimGraphNode_BlendListByEnum::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

AST · строки 213–267

```
216 Объявляет — bool bIsPosePin;
217 Объявляет — bool bIsTimePin;
218 Объявляет — int32 RawArrayIndex;
219 Вызывает GetPinInformation(Pin->PinName.ToString(), /*out*/ RawArrayIndex, /*out*/ bIsPosePin, /*out*/ bIsTimePin)
220 Вызывает checkSlow(RawArrayIndex == ArrayIndex)
222 Если (bIsPosePin || bIsTimePin)
224   Если (RawArrayIndex > 0)
226     Объявляет — const int32 ExposedEnumPinIndex = RawArrayIndex - 1;
229     Если (VisibleEnumEntries.IsValidIndex(ExposedEnumPinIndex) && (BoundEnum != NULL))
231       Объявляет — const FName& EnumElementName = VisibleEnumEntries[ExposedEnumPinIndex];
232       Объявляет — const int32 EnumIndex = BoundEnum->GetIndexByName(EnumElementName);
233       Если (EnumIndex != INDEX_NONE)
235         Записывает в Pin->PinFriendlyName значение BoundEnum->GetDisplayNameTextByIndex(EnumIndex)
237       Иначе
239         Записывает в Pin->PinFriendlyName значение FText::FromName(EnumElementName)
242     Иначе
244       Записывает в Pin->PinFriendlyName значение LOCTEXT("InvalidIndex", "Invalid index")
247   Иначе
247     Если (ensure(RawArrayIndex == 0))
249       Записывает в Pin->PinFriendlyName значение LOCTEXT("Default", "Default")
253   Если (bIsPosePin)
255     Объявляет — FFormatNamedArguments Args;
256     Вызывает Args.Add(TEXT("PinFriendlyName"), Pin->PinFriendlyName)
257     Записывает в Pin->PinFriendlyName значение FText::Format(LOCTEXT("FriendlyNamePose", "{PinFriendlyName} Pose"), Args)
260   Если (bIsTimePin)
262     Объявляет — FFormatNamedArguments Args;
263     Вызывает Args.Add(TEXT("PinFriendlyName"), Pin->PinFriendlyName)
264     Записывает в Pin->PinFriendlyName значение FText::Format(LOCTEXT("FriendlyNameBlendTime", "{PinFriendlyName} Blend Time"), Args)
```

<a id="sym-997536"></a>

## UAnimGraphNode_BlendListByEnum::Serialize

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListByEnum.cpp, строка 269 · function

```
void UAnimGraphNode_BlendListByEnum::Serialize(FArchive & Ar)
```

AST · строки 269–298

```
271 Вызывает Super::Serialize(Ar)
273 Если (Ar.IsLoading())
275   Если (BoundEnum != NULL)
277     Вызывает PreloadObject(BoundEnum)
278     Вызывает BoundEnum->ConditionalPostLoad()
280     Цикл — for (auto ExposedIt = VisibleEnumEntries.CreateIterator(); ExposedIt; ++ExposedIt)
282       Объявляет — FName& EnumElementName = *ExposedIt;
283       Объявляет — const int32 EnumIndex = BoundEnum->GetIndexByName(EnumElementName);
285       Если (EnumIndex != INDEX_NONE)
288         Объявляет — FName NewElementName = BoundEnum->GetNameByIndex(EnumIndex);
290         Если (NewElementName != EnumElementName)
292           Записывает в EnumElementName значение NewElementName
```

<a id="sym-997537"></a>

## UAnimGraphNode_BlendListByEnum::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListByEnum.cpp, строка 300 · function

```
void UAnimGraphNode_BlendListByEnum::ValidateAnimNodeDuringCompilation(class USkeleton * ForSkeleton,class FCompilerResultsLog & MessageLog)
```

AST · строки 300–308

```
302 Вызывает Super::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
304 Если (BoundEnum == NULL)
306   Вызывает MessageLog.Error(TEXT("@@ references an unknown enum; please select the enum to use"), this)
```

<a id="sym-997538"></a>

## UAnimGraphNode_BlendListByEnum::PreloadRequiredAssets

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListByEnum.cpp, строка 310 · function

```
void UAnimGraphNode_BlendListByEnum::PreloadRequiredAssets()
```

AST · строки 310–315

```
312 Вызывает PreloadObject(BoundEnum)
314 Вызывает Super::PreloadRequiredAssets()
```

<a id="sym-997539"></a>

## UAnimGraphNode_BlendListByEnum::BakeDataDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListByEnum.cpp, строка 317 · function

```
void UAnimGraphNode_BlendListByEnum::BakeDataDuringCompilation(class FCompilerResultsLog & MessageLog)
```

AST · строки 317–350

```
319 Если (BoundEnum != NULL)
321   Вызывает PreloadObject(BoundEnum)
322   Вызывает BoundEnum->ConditionalPostLoad()
325   Объявляет — TArray<int32> EnumToPoseIndex;
326   Вызывает EnumToPoseIndex.Empty()
327   Вызывает EnumToPoseIndex.AddZeroed(BoundEnum->NumEnums())
328   Объявляет — int32 PinIndex = 1;
331   Цикл — for (auto ExposedIt = VisibleEnumEntries.CreateConstIterator(); ExposedIt; ++ExposedIt)
333     Объявляет — const FName& EnumElementName = *ExposedIt;
334     Объявляет — const int32 EnumIndex = BoundEnum->GetIndexByName(EnumElementName);
336     Если (EnumIndex != INDEX_NONE)
338       Записывает в EnumToPoseIndex[EnumIndex] значение PinIndex
340     Иначе
342       Вызывает MessageLog.Error(*FString::Printf(TEXT("@@ references an unknown enum entry %s"), *EnumElementName.ToString()), this)
345     Операция — ++PinIndex
348   Вызывает Node.SetEnumToPoseIndex(EnumToPoseIndex)
```

<a id="sym-997540"></a>

## UAnimGraphNode_BlendListByEnum::ReloadEnum

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListByEnum.cpp, строка 352 · function

```
void UAnimGraphNode_BlendListByEnum::ReloadEnum(class UEnum * InEnum)
```

AST · строки 352–356

```
354 Записывает в BoundEnum значение InEnum
355 Вызывает CachedNodeTitle.MarkDirty()
```

<a id="sym-997541"></a>

## UAnimGraphNode_BlendListByEnum::CustomizeDetails

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListByEnum.cpp, строка 358 · function

```
void UAnimGraphNode_BlendListByEnum::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 358–419

```
360 Вызывает Super::CustomizeDetails(DetailBuilder)
362 Объявляет — IDetailCategoryBuilder& SettingsCategory = DetailBuilder.EditCategory("Settings", LOCTEXT("SettingsCategoryName", "Settings"));
364 Вызывает RefreshAvailableEnums()
366 Объявляет — TSharedPtr<FString> SelectedEnum = nullptr;
367 Если (BoundEnum != nullptr)
369   Объявляет — TSharedPtr<FString>* FoundEnum = AvailableEnums.FindByPredicate([this](const TSharedPtr<FString> Candidate) { return *Candidate == BoundEnum.GetPathName(); });
374   Если (FoundEnum == nullptr)
376     Вызывает ClearEnum()
378   Иначе
380     Записывает в SelectedEnum значение *FoundEnum
384 Операция — SettingsCategory.AddCustomRow(LOCTEXT("BoundEnum", "Bound Enum")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("BoundEnum", "Bound Enum")) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) ] .ValueContent() [ SNew(SSearchableComboBox) .InitiallySelectedItem(SelectedEnum) .OptionsSource(&AvailableEnums) .OnGenerateWidget_Lambda([](TSharedPtr<FString> InItem) { return SNew(STextBlock).Text(FText::FromString(*InItem)); }) .OnSelectionChanged_Lambda([this](TSharedPtr<FString> NewChoice, ESelectInfo::Type SelectType) { FScopedTransaction Transaction( LOCTEXT("ModifyBoundEnum", "Modify Bound Enum") ); Modify(); ClearEnum(); BoundEnum = FindObject<UEnum>(nullptr, **NewChoice); ReconstructNode(); }) [ SNew(STextBlock) .Text_Lambda([this]() { return FText::FromString(BoundEnum->GetFullName()); }) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ]
```

<a id="sym-997542"></a>

## UAnimGraphNode_BlendListByEnum::CustomizeDetails::__anon6ca4f5690202

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListByEnum.cpp, строка 370 · function

```
UAnimGraphNode_BlendListByEnum::CustomizeDetails::__anon6ca4f5690202(const TSharedPtr<FString> Candidate)
```

Лямбда AST · строки 370–372

```
369 Захват лямбды — [this]
371 Возвращает *Candidate == BoundEnum.GetPathName()
```

<a id="sym-997543"></a>

## UAnimGraphNode_BlendListByEnum::CustomizeDetails::__anon6ca4f5690302

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListByEnum.cpp, строка 397 · function

```
UAnimGraphNode_BlendListByEnum::CustomizeDetails::__anon6ca4f5690302(TSharedPtr<FString> InItem)
```

Лямбда AST · строки 397–399

```
396 Захват лямбды — []
398 Возвращает SNew(STextBlock).Text(FText::FromString(*InItem))
```

<a id="sym-997544"></a>

## UAnimGraphNode_BlendListByEnum::CustomizeDetails::__anon6ca4f5690402

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListByEnum.cpp, строка 401 · function

```
UAnimGraphNode_BlendListByEnum::CustomizeDetails::__anon6ca4f5690402(TSharedPtr<FString> NewChoice, ESelectInfo::Type SelectType)
```

Лямбда AST · строки 401–409

```
400 Захват лямбды — [this]
402 Объявляет — FScopedTransaction Transaction( LOCTEXT("ModifyBoundEnum", "Modify Bound Enum") );
403 Вызывает Modify()
405 Вызывает ClearEnum()
407 Записывает в BoundEnum значение FindObject<UEnum>(nullptr, **NewChoice)
408 Вызывает ReconstructNode()
```

<a id="sym-997545"></a>

## UAnimGraphNode_BlendListByEnum::CustomizeDetails::__anon6ca4f5690502

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListByEnum.cpp, строка 413 · function

```
UAnimGraphNode_BlendListByEnum::CustomizeDetails::__anon6ca4f5690502()
```

Лямбда AST · строки 413–415

```
412 Захват лямбды — [this]
414 Возвращает FText::FromString(BoundEnum->GetFullName())
```

<a id="sym-997546"></a>

## UAnimGraphNode_BlendListByEnum::RefreshAvailableEnums

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListByEnum.cpp, строка 421 · function

```
void UAnimGraphNode_BlendListByEnum::RefreshAvailableEnums()
```

AST · строки 421–443

```
423 Вызывает AvailableEnums.Empty()
424 Объявляет — const FPathPermissionList& Permissions = GetMutableDefault<UBlueprintEditorSettings>()->GetEnumPermissions();
426 Цикл — for (TObjectIterator<UEnum> EnumIt; EnumIt; ++EnumIt)
428   Если (!EnumIt->HasAnyEnumFlags(EEnumFlags::NewerVersionExists) && UEdGraphSchema_K2::IsAllowableBlueprintVariableType(*EnumIt))
430     Если (Permissions.HasFiltering())
432       Объявляет — TStringBuilder<256> ResultBuilder;
433       Вызывает EnumIt->GetPathName(nullptr, ResultBuilder)
434       Если (!Permissions.PassesFilter(ResultBuilder.ToView()))
436         Завершает вызов без значения
440     Вызывает AvailableEnums.Add(MakeShared<FString>(EnumIt->GetPathName()))
```

<a id="sym-997547"></a>

## UAnimGraphNode_BlendListByEnum::ClearEnum

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListByEnum.cpp, строка 445 · function

```
void UAnimGraphNode_BlendListByEnum::ClearEnum()
```

AST · строки 445–454

```
447 Цикл — for (int32 EnumPoseIndex = VisibleEnumEntries.Num() - 1; EnumPoseIndex >= 0; --EnumPoseIndex)
449   Вызывает Node.RemovePose(EnumPoseIndex + 1)
451 Вызывает VisibleEnumEntries.Empty()
453 Записывает в BoundEnum значение nullptr
```

<a id="sym-997548"></a>

## UAnimGraphNode_BlendListByInt::UAnimGraphNode_BlendListByInt

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListByInt.cpp, строка 18 · function

```
UAnimGraphNode_BlendListByInt::UAnimGraphNode_BlendListByInt(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–23

```
19 Инициализирует — : Super(ObjectInitializer)
22 Вызывает Node.AddPose()
```

<a id="sym-997549"></a>

## UAnimGraphNode_BlendListByInt::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListByInt.cpp, строка 25 · function

```
FText UAnimGraphNode_BlendListByInt::GetTooltipText() const
```

AST · строки 25–28

```
27 Возвращает LOCTEXT("AnimGraphNode_BlendListByInt_Tooltip", "Blend List (by int)")
```

<a id="sym-997550"></a>

## UAnimGraphNode_BlendListByInt::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListByInt.cpp, строка 30 · function

```
FText UAnimGraphNode_BlendListByInt::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_BlendListByInt_Title", "Blend Poses by int". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает LOCTEXT("AnimGraphNode_BlendListByInt_Title", "Blend Poses by int")
```

<a id="sym-997551"></a>

## UAnimGraphNode_BlendListByInt::PostPlacedNewNode

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListByInt.cpp, строка 35 · function

```
void UAnimGraphNode_BlendListByInt::PostPlacedNewNode()
```

AST · строки 35–41

```
37 Вызывает Super::PostPlacedNewNode()
39 Вызывает Node.AddPose()
40 Вызывает ReconstructNode()
```

<a id="sym-997552"></a>

## UAnimGraphNode_BlendListByInt::AddPinToBlendList

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListByInt.cpp, строка 43 · function

```
void UAnimGraphNode_BlendListByInt::AddPinToBlendList()
```

AST · строки 43–52

```
45 Объявляет — FScopedTransaction Transaction( NSLOCTEXT("A3Nodes", "AddBlendListPin", "AddBlendListPin") );
46 Вызывает Modify()
48 Вызывает Node.AddPose()
49 Вызывает ReconstructNode()
51 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
```

<a id="sym-997553"></a>

## UAnimGraphNode_BlendListByInt::RemovePinFromBlendList

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListByInt.cpp, строка 54 · function

```
void UAnimGraphNode_BlendListByInt::RemovePinFromBlendList(UEdGraphPin * Pin)
```

AST · строки 54–74

```
56 Объявляет — FScopedTransaction Transaction( NSLOCTEXT("A3Nodes", "RemoveBlendListPin", "RemoveBlendListPin") );
57 Вызывает Modify()
59 Объявляет — FProperty* AssociatedProperty;
60 Объявляет — int32 ArrayIndex;
61 Вызывает GetPinAssociatedProperty(GetFNodeType(), Pin, /*out*/ AssociatedProperty, /*out*/ ArrayIndex)
63 Если (ArrayIndex != INDEX_NONE)
67   Записывает в RemovedPinArrayIndex значение ArrayIndex
68   Вызывает Node.RemovePose(ArrayIndex)
71   Вызывает ReconstructNode()
72   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
```

<a id="sym-997554"></a>

## UAnimGraphNode_BlendListByInt::GetNodeContextMenuActions

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendListByInt.cpp, строка 76 · function

```
void UAnimGraphNode_BlendListByInt::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 76–96

```
78 Если (!Context->bIsDebugging)
81   Объявляет — FToolMenuSection& Section = Menu->AddSection("AnimGraphBlendList", NSLOCTEXT("A3Nodes", "BlendListHeader", "BlendList"));
82   Если (Context->Pin != NULL)
85     Если ( Context->Pin->Direction == EGPD_Input )
87       Вызывает Section.AddMenuEntry(FAnimGraphCommands::Get().RemoveBlendListPin)
90   Иначе
92     Вызывает Section.AddMenuEntry(FAnimGraphCommands::Get().AddBlendListPin)
```

<a id="sym-997555"></a>

## UAnimGraphNode_BlendSpaceBase::UAnimGraphNode_BlendSpaceBase

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceBase.cpp, строка 21 · function

```
UAnimGraphNode_BlendSpaceBase::UAnimGraphNode_BlendSpaceBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–24

```
22 Инициализирует — : Super(ObjectInitializer)
23 Пустое тело функции.
```

<a id="sym-997556"></a>

## UAnimGraphNode_BlendSpaceBase::GetNodeTitleColor

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceBase.cpp, строка 26 · function

```
FLinearColor UAnimGraphNode_BlendSpaceBase::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.2f, 0.8f, 0.2f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает FLinearColor(0.2f, 0.8f, 0.2f)
```

<a id="sym-997557"></a>

## UAnimGraphNode_BlendSpaceBase::GetIconAndTint

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceBase.cpp, строка 31 · function

```
FSlateIcon UAnimGraphNode_BlendSpaceBase::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 31–34

```
33 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.BlendSpace")
```

<a id="sym-997558"></a>

## UAnimGraphNode_BlendSpaceBase::CustomizePinData

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceBase.cpp, строка 36 · function

```
void UAnimGraphNode_BlendSpaceBase::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

AST · строки 36–56

```
38 Объявляет — UBlendSpace * BlendSpace = GetBlendSpace();
40 Если (BlendSpace != NULL)
42   Если (SourcePropertyName == TEXT("X"))
44     Записывает в Pin->PinFriendlyName значение FText::FromString(BlendSpace->GetBlendParameter(0).DisplayName)
46   Иначе
46     Если (SourcePropertyName == TEXT("Y"))
48       Записывает в Pin->PinFriendlyName значение FText::FromString(BlendSpace->GetBlendParameter(1).DisplayName)
49       Записывает в Pin->bHidden значение BlendSpace->IsA<UBlendSpace1D>() ? 1 : 0
51     Иначе
51       Если (SourcePropertyName == TEXT("Z"))
53         Записывает в Pin->PinFriendlyName значение FText::FromString(BlendSpace->GetBlendParameter(2).DisplayName)
```

<a id="sym-997559"></a>

## UAnimGraphNode_BlendSpaceBase::PreloadRequiredAssets

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceBase.cpp, строка 59 · function

```
void UAnimGraphNode_BlendSpaceBase::PreloadRequiredAssets()
```

AST · строки 59–64

```
61 Вызывает PreloadRequiredAssetsHelper(GetBlendSpace(), FindPin(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_BlendSpacePlayer, BlendSpace)))
63 Вызывает Super::PreloadRequiredAssets()
```

<a id="sym-997560"></a>

## UAnimGraphNode_BlendSpaceBase::PostProcessPinName

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceBase.cpp, строка 66 · function

```
void UAnimGraphNode_BlendSpaceBase::PostProcessPinName(const UEdGraphPin * Pin,FString & DisplayName) const
```

AST · строки 66–90

```
68 Если (Pin->Direction == EGPD_Input)
70   Объявляет — UBlendSpace * BlendSpace = GetBlendSpace();
72   Если (BlendSpace != NULL)
74     Если (Pin->PinName == TEXT("X"))
76       Записывает в DisplayName значение BlendSpace->GetBlendParameter(0).DisplayName
78     Иначе
78       Если (Pin->PinName == TEXT("Y"))
80         Записывает в DisplayName значение BlendSpace->GetBlendParameter(1).DisplayName
82       Иначе
82         Если (Pin->PinName == TEXT("Z"))
84           Записывает в DisplayName значение BlendSpace->GetBlendParameter(2).DisplayName
89 Вызывает Super::PostProcessPinName(Pin, DisplayName)
```

<a id="sym-997561"></a>

## UAnimGraphNode_BlendSpaceBase::GetOutputLinkAttributes

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceBase.cpp, строка 92 · function

```
void UAnimGraphNode_BlendSpaceBase::GetOutputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

AST · строки 92–100

```
94 Вызывает Super::GetOutputLinkAttributes(OutAttributes)
96 Если (UE::Anim::IAnimRootMotionProvider::Get())
98   Вызывает OutAttributes.Add(UE::Anim::IAnimRootMotionProvider::AttributeName)
```

<a id="sym-997562"></a>

## UAnimGraphNode_BlendSpaceBase::CustomizeDetails

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceBase.cpp, строка 102 · function

```
void UAnimGraphNode_BlendSpaceBase::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 102–119

```
104 Объявляет — const UBlendSpace* BlendSpace = GetBlendSpace();
105 Если (BlendSpace)
107   Объявляет — TSharedRef<IPropertyHandle> XHandle = InDetailBuilder.GetProperty(TEXT("Node.X"), GetClass());
108   Вызывает XHandle->SetPropertyDisplayName(FText::FromString(BlendSpace->GetBlendParameter(0).DisplayName))
109   Объявляет — TSharedRef<IPropertyHandle> YHandle = InDetailBuilder.GetProperty(TEXT("Node.Y"), GetClass());
110   Если (BlendSpace->IsA<UBlendSpace1D>())
112     Вызывает InDetailBuilder.HideProperty(YHandle)
114   Иначе
116     Вызывает YHandle->SetPropertyDisplayName(FText::FromString(BlendSpace->GetBlendParameter(1).DisplayName))
```

<a id="sym-997563"></a>

## UAnimGraphNode_BlendSpaceBase::GetMenuCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceBase.cpp, строка 122 · function

```
FText UAnimGraphNode_BlendSpaceBase::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "BlendSpaceCategory_Label", "Animation|Blend Spaces". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает LOCTEXT("BlendSpaceCategory_Label", "Animation|Blend Spaces")
```

<a id="sym-997564"></a>

## UAnimGraphNode_BlendSpaceBase::IsAimOffsetBlendSpace

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceBase.cpp, строка 127 · function

```
bool UAnimGraphNode_BlendSpaceBase::IsAimOffsetBlendSpace(const UClass * BlendSpaceClass)
```

AST · строки 127–131

```
129 Возвращает BlendSpaceClass->IsChildOf(UAimOffsetBlendSpace::StaticClass()) || BlendSpaceClass->IsChildOf(UAimOffsetBlendSpace1D::StaticClass())
```

<a id="sym-997565"></a>

## UAnimGraphNode_BlendSpaceEvaluator::UAnimGraphNode_BlendSpaceEvaluator

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceEvaluator.cpp, строка 20 · function

```
UAnimGraphNode_BlendSpaceEvaluator::UAnimGraphNode_BlendSpaceEvaluator(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–23

```
21 Инициализирует — : Super(ObjectInitializer)
22 Пустое тело функции.
```

<a id="sym-997566"></a>

## UAnimGraphNode_BlendSpaceEvaluator::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceEvaluator.cpp, строка 25 · function

```
FText UAnimGraphNode_BlendSpaceEvaluator::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 25–29

```
27 Объявляет — UEdGraphPin* BlendSpacePin = FindPin(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_BlendSpaceEvaluator, BlendSpace));
28 Возвращает GetNodeTitleHelper(TitleType, BlendSpacePin, LOCTEXT("PlayerDesc", "Blendspace Evaluator"))
```

<a id="sym-997567"></a>

## UAnimGraphNode_BlendSpaceEvaluator::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceEvaluator.cpp, строка 31 · function

```
FText UAnimGraphNode_BlendSpaceEvaluator::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "BlendSpaceEvaluatorTooltip", "Evaluates a BlendSpace at a specific using a specific time input rather than advancing time " "internally. Typically the playback position of the animation for this node will represent " "something other than time, like jump height. Note that events output from the sequences playing " "and being blended together should not be used. In addition, synchronisation of animations " "will potentially be discontinuous if the blend weights are updated, as the leader/follower changes.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–39

```
33 Возвращает LOCTEXT("BlendSpaceEvaluatorTooltip", "Evaluates a BlendSpace at a specific using a specific time input rather than advancing time " "internally. Typically the playback position of the animation for this node will represent " "something other than time, like jump height. Note that events output from the sequences playing " "and being blended together should not be used. In addition, synchronisation of animations " "will potentially be discontinuous if the blend weights are updated, as the leader/follower changes.")
```

<a id="sym-997568"></a>

## UAnimGraphNode_BlendSpaceEvaluator::GetMenuActions

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceEvaluator.cpp, строка 42 · function

```
void UAnimGraphNode_BlendSpaceEvaluator::GetMenuActions(FBlueprintActionDatabaseRegistrar & InActionRegistrar) const
```

AST · строки 42–75

```
44 Вызывает GetMenuActionsHelper( InActionRegistrar, GetClass(), { UBlendSpace::StaticClass() }, { }, [](const FAssetData& InAssetData, UClass* InClass) { if(InAssetData.IsValid()) { return FText::Format(LOCTEXT("MenuDescFormat", "Blendspace Evaluator '{0}'"), FText::FromName(InAssetData.AssetName)); } else { return LOCTEXT("MenuDesc", "Blendspace Evaluator"); } }, [](const FAssetData& InAssetData, UClass* InClass) { if(InAssetData.IsValid()) { return FText::Format(LOCTEXT("MenuDescTooltipFormat", "Blendspace Evaluator\n'{0}'"), FText::FromString(InAssetData.GetObjectPathString())); } else { return LOCTEXT("MenuDescTooltip", "Blendspace Evaluator"); } }, [](UEdGraphNode* InNewNode, bool bInIsTemplateNode, const FAssetData InAssetData) { UAnimGraphNode_AssetPlayerBase::SetupNewNode(InNewNode, bInIsTemplateNode, InAssetData); })
```

<a id="sym-997569"></a>

## UAnimGraphNode_BlendSpaceEvaluator::GetMenuActions::__anon891c1e9c0102

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceEvaluator.cpp, строка 50 · function

```
UAnimGraphNode_BlendSpaceEvaluator::GetMenuActions::__anon891c1e9c0102(const FAssetData& InAssetData, UClass* InClass)
```

Лямбда AST · строки 50–59

```
49 Захват лямбды — []
51 Если (InAssetData.IsValid())
53   Возвращает FText::Format(LOCTEXT("MenuDescFormat", "Blendspace Evaluator '{0}'"), FText::FromName(InAssetData.AssetName))
55 Иначе
57   Возвращает LOCTEXT("MenuDesc", "Blendspace Evaluator")
```

<a id="sym-997570"></a>

## UAnimGraphNode_BlendSpaceEvaluator::GetMenuActions::__anon891c1e9c0202

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceEvaluator.cpp, строка 61 · function

```
UAnimGraphNode_BlendSpaceEvaluator::GetMenuActions::__anon891c1e9c0202(const FAssetData& InAssetData, UClass* InClass)
```

Лямбда AST · строки 61–70

```
60 Захват лямбды — []
62 Если (InAssetData.IsValid())
64   Возвращает FText::Format(LOCTEXT("MenuDescTooltipFormat", "Blendspace Evaluator\n'{0}'"), FText::FromString(InAssetData.GetObjectPathString()))
66 Иначе
68   Возвращает LOCTEXT("MenuDescTooltip", "Blendspace Evaluator")
```

<a id="sym-997571"></a>

## UAnimGraphNode_BlendSpaceEvaluator::GetMenuActions::__anon891c1e9c0302

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceEvaluator.cpp, строка 72 · function

```
UAnimGraphNode_BlendSpaceEvaluator::GetMenuActions::__anon891c1e9c0302(UEdGraphNode* InNewNode, bool bInIsTemplateNode, const FAssetData InAssetData)
```

Лямбда AST · строки 72–74

```
71 Захват лямбды — []
73 Вызывает UAnimGraphNode_AssetPlayerBase::SetupNewNode(InNewNode, bInIsTemplateNode, InAssetData)
```

<a id="sym-997572"></a>

## UAnimGraphNode_BlendSpaceEvaluator::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceEvaluator.cpp, строка 77 · function

```
void UAnimGraphNode_BlendSpaceEvaluator::ValidateAnimNodeDuringCompilation(class USkeleton * ForSkeleton,class FCompilerResultsLog & MessageLog)
```

AST · строки 77–82

```
79 Вызывает Super::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
81 Вызывает ValidateAnimNodeDuringCompilationHelper(ForSkeleton, MessageLog, Node.GetBlendSpace(), UBlendSpace::StaticClass(), FindPin(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_BlendSpaceEvaluator, BlendSpace)), GET_MEMBER_NAME_CHECKED(FAnimNode_BlendSpaceEvaluator, BlendSpace))
```

<a id="sym-997573"></a>

## UAnimGraphNode_BlendSpaceEvaluator::BakeDataDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceEvaluator.cpp, строка 84 · function

```
void UAnimGraphNode_BlendSpaceEvaluator::BakeDataDuringCompilation(class FCompilerResultsLog & MessageLog)
```

AST · строки 84–88

```
86 Объявляет — UAnimBlueprint* AnimBlueprint = GetAnimBlueprint();
87 Вызывает AnimBlueprint->FindOrAddGroup(Node.GetGroupName())
```

<a id="sym-997574"></a>

## UAnimGraphNode_BlendSpaceEvaluator::GetNodeContextMenuActions

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceEvaluator.cpp, строка 90 · function

```
void UAnimGraphNode_BlendSpaceEvaluator::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 90–101

```
92 Если (!Context->bIsDebugging)
96   Объявляет — FToolMenuSection& Section = Menu->AddSection("AnimGraphNodeBlendSpacePlayer", LOCTEXT("BlendSpaceHeading", "Blend Space"));
97   Вызывает Section.AddMenuEntry(FAnimGraphCommands::Get().OpenRelatedAsset)
98   Вызывает Section.AddMenuEntry(FAnimGraphCommands::Get().ConvertToBSPlayer)
```

<a id="sym-997575"></a>

## UAnimGraphNode_BlendSpaceEvaluator::SetAnimationAsset

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceEvaluator.cpp, строка 103 · function

```
void UAnimGraphNode_BlendSpaceEvaluator::SetAnimationAsset(UAnimationAsset * Asset)
```

AST · строки 103–109

```
105 Если (UBlendSpace* BlendSpace = Cast<UBlendSpace>(Asset))
107   Вызывает Node.SetBlendSpace(BlendSpace)
```

<a id="sym-997576"></a>

## UAnimGraphNode_BlendSpaceEvaluator::CopySettingsFromAnimationAsset

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceEvaluator.cpp, строка 111 · function

```
void UAnimGraphNode_BlendSpaceEvaluator::CopySettingsFromAnimationAsset(UAnimationAsset * Asset)
```

AST · строки 111–117

```
113 Если (UBlendSpace* BlendSpace = Cast<UBlendSpace>(Asset))
115   Вызывает Node.SetLoop(BlendSpace->bLoop)
```

<a id="sym-997577"></a>

## UAnimGraphNode_BlendSpaceEvaluator::OnOverrideAssets

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceEvaluator.cpp, строка 119 · function

```
void UAnimGraphNode_BlendSpaceEvaluator::OnOverrideAssets(IAnimBlueprintNodeOverrideAssetsContext & InContext) const
```

AST · строки 119–129

```
121 Если (InContext.GetAssets().Num() > 0)
123   Если (UBlendSpace* BlendSpace = Cast<UBlendSpace>(InContext.GetAssets()[0]))
125     Объявляет — FAnimNode_BlendSpaceEvaluator& AnimNode = InContext.GetAnimNode<FAnimNode_BlendSpaceEvaluator>();
126     Вызывает AnimNode.SetBlendSpace(BlendSpace)
```

<a id="sym-997578"></a>

## UAnimGraphNode_BlendSpaceEvaluator::DoesSupportTimeForTransitionGetter

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceEvaluator.cpp, строка 131 · function

```
bool UAnimGraphNode_BlendSpaceEvaluator::DoesSupportTimeForTransitionGetter() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 131–134

```
133 Возвращает true
```

<a id="sym-997579"></a>

## UAnimGraphNode_BlendSpaceEvaluator::GetAnimationAsset

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceEvaluator.cpp, строка 136 · function

```
UAnimationAsset * UAnimGraphNode_BlendSpaceEvaluator::GetAnimationAsset() const
```

AST · строки 136–146

```
138 Объявляет — UBlendSpace* BlendSpace = Node.GetBlendSpace();
139 Объявляет — UEdGraphPin* BlendSpacePin = FindPin(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_BlendSpaceEvaluator, BlendSpace));
140 Если (BlendSpacePin != nullptr && BlendSpace == nullptr)
142   Записывает в BlendSpace значение Cast<UBlendSpace>(BlendSpacePin->DefaultObject)
145 Возвращает BlendSpace
```

<a id="sym-997580"></a>

## UAnimGraphNode_BlendSpaceEvaluator::GetTimePropertyName

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceEvaluator.cpp, строка 148 · function

```
const TCHAR * UAnimGraphNode_BlendSpaceEvaluator::GetTimePropertyName() const
```

Возвращает результат TEXT с аргументами "InternalTimeAccumulator". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает TEXT("InternalTimeAccumulator")
```

<a id="sym-997581"></a>

## UAnimGraphNode_BlendSpaceEvaluator::GetTimePropertyStruct

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceEvaluator.cpp, строка 153 · function

```
UScriptStruct * UAnimGraphNode_BlendSpaceEvaluator::GetTimePropertyStruct() const
```

Возвращает результат FAnimNode_BlendSpaceEvaluator::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает FAnimNode_BlendSpaceEvaluator::StaticStruct()
```

<a id="sym-997582"></a>

## UAnimGraphNode_BlendSpaceEvaluator::SupportsAssetClass

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceEvaluator.cpp, строка 158 · function

```
EAnimAssetHandlerType UAnimGraphNode_BlendSpaceEvaluator::SupportsAssetClass(const UClass * AssetClass) const
```

AST · строки 158–168

```
160 Если (AssetClass->IsChildOf(UBlendSpace::StaticClass()) && !IsAimOffsetBlendSpace(AssetClass))
162   Возвращает EAnimAssetHandlerType::Supported
164 Иначе
166   Возвращает EAnimAssetHandlerType::NotSupported
```

<a id="sym-997583"></a>

## UAnimGraphNode_BlendSpaceGraph::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraph.cpp, строка 16 · function

```
FText UAnimGraphNode_BlendSpaceGraph::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 16–57

```
18 Если (BlendSpaceGraph || BlendSpace)
20   Объявляет — const FText BlendSpaceName = FText::FromString(BlendSpaceGraph ? GetBlendSpaceGraphName() : GetBlendSpaceName());
22   Если (TitleType == ENodeTitleType::EditableTitle)
24     Возвращает BlendSpaceName
26   Иначе
26     Если (TitleType == ENodeTitleType::ListView || TitleType == ENodeTitleType::MenuTitle)
28       Объявляет — FFormatNamedArguments Args;
29       Вызывает Args.Add(TEXT("BlendSpaceName"), BlendSpaceName)
30       Возвращает FText::Format(LOCTEXT("BlendspaceListTitle", "Blendspace '{BlendSpaceName}'"), Args)
32     Иначе
34       Объявляет — FFormatNamedArguments TitleArgs;
35       Вызывает TitleArgs.Add(TEXT("BlendSpaceName"), BlendSpaceName)
36       Объявляет — FText Title = FText::Format(LOCTEXT("BlendSpaceFullTitle", "{BlendSpaceName}\nBlendspace"), TitleArgs);
38       Если ((TitleType == ENodeTitleType::FullTitle) && (Node.GetGroupName() != NAME_None))
40         Объявляет — FFormatNamedArguments Args;
41         Вызывает Args.Add(TEXT("Title"), Title)
42         Вызывает Args.Add(TEXT("SyncGroupName"), FText::FromName(Node.GetGroupName()))
43         Записывает в Title значение FText::Format(LOCTEXT("BlendSpaceNodeGroupSubtitle", "{Title}\nSync group {SyncGroupName}"), Args)
46       Возвращает Title
49 Иначе
49   Если (BlendSpaceClass.Get())
51     Возвращает BlendSpaceClass.Get()->GetDisplayNameText()
53   Иначе
55     Возвращает LOCTEXT("EmptyBlendspaceListTitle", "Blendspace")
```

<a id="sym-997584"></a>

## UAnimGraphNode_BlendSpaceGraph::GetMenuActions

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraph.cpp, строка 59 · function

```
void UAnimGraphNode_BlendSpaceGraph::GetMenuActions(FBlueprintActionDatabaseRegistrar & InActionRegistrar) const
```

AST · строки 59–106

```
61 Вызывает UAnimGraphNode_AssetPlayerBase::GetMenuActionsHelper( InActionRegistrar, GetClass(), { UBlendSpace::StaticClass(), UBlendSpace1D::StaticClass() }, { UAimOffsetBlendSpace::StaticClass(), UAimOffsetBlendSpace1D::StaticClass() }, [](const FAssetData& InAssetData, UClass* InClass) { if(InAssetData.IsValid()) { return FText::Format(LOCTEXT("MenuDescFormat", "Blendspace '{0}'"), FText::FromName(InAssetData.AssetName)); } else if(InClass != nullptr) { return InClass->GetDisplayNameText(); } else { return LOCTEXT("MenuDesc", "Blendspace"); } }, [](const FAssetData& InAssetData, UClass* InClass) { if(InAssetData.IsValid()) { return FText::Format(LOCTEXT("MenuDescTooltipFormat", "Blendspace\n'{0}'"), FText::FromString(InAssetData.GetObjectPathString())); } else if(InClass != nullptr) { return InClass->GetDisplayNameText(); } else { return LOCTEXT("MenuDesc", "Blendspace"); } }, [](UEdGraphNode* InNewNode, bool bInIsTemplateNode, const FAssetData InAssetData) { UAnimGraphNode_BlendSpaceGraph* GraphNode = CastChecked<UAnimGraphNode_BlendSpaceGraph>(InNewNode); GraphNode->SetupFromAsset(InAssetData, bInIsTemplateNode); }, [](UEdGraphNode* InNewNode, bool bInIsTemplateNode, const TSubclassOf<UObject> InClass) { UAnimGraphNode_BlendSpaceGraph* GraphNode = CastChecked<UAnimGraphNode_BlendSpaceGraph>(InNewNode); GraphNode->SetupFromClass(InClass.Get(), bInIsTemplateNode); })
```

<a id="sym-997585"></a>

## UAnimGraphNode_BlendSpaceGraph::GetMenuActions::__anon4ab8069b0102

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraph.cpp, строка 67 · function

```
UAnimGraphNode_BlendSpaceGraph::GetMenuActions::__anon4ab8069b0102(const FAssetData& InAssetData, UClass* InClass)
```

Лямбда AST · строки 67–80

```
66 Захват лямбды — []
68 Если (InAssetData.IsValid())
70   Возвращает FText::Format(LOCTEXT("MenuDescFormat", "Blendspace '{0}'"), FText::FromName(InAssetData.AssetName))
72 Иначе
72   Если (InClass != nullptr)
74     Возвращает InClass->GetDisplayNameText()
76   Иначе
78     Возвращает LOCTEXT("MenuDesc", "Blendspace")
```

<a id="sym-997586"></a>

## UAnimGraphNode_BlendSpaceGraph::GetMenuActions::__anon4ab8069b0202

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraph.cpp, строка 82 · function

```
UAnimGraphNode_BlendSpaceGraph::GetMenuActions::__anon4ab8069b0202(const FAssetData& InAssetData, UClass* InClass)
```

Лямбда AST · строки 82–95

```
81 Захват лямбды — []
83 Если (InAssetData.IsValid())
85   Возвращает FText::Format(LOCTEXT("MenuDescTooltipFormat", "Blendspace\n'{0}'"), FText::FromString(InAssetData.GetObjectPathString()))
87 Иначе
87   Если (InClass != nullptr)
89     Возвращает InClass->GetDisplayNameText()
91   Иначе
93     Возвращает LOCTEXT("MenuDesc", "Blendspace")
```

<a id="sym-997587"></a>

## UAnimGraphNode_BlendSpaceGraph::GetMenuActions::__anon4ab8069b0302

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraph.cpp, строка 97 · function

```
UAnimGraphNode_BlendSpaceGraph::GetMenuActions::__anon4ab8069b0302(UEdGraphNode* InNewNode, bool bInIsTemplateNode, const FAssetData InAssetData)
```

Лямбда AST · строки 97–100

```
96 Захват лямбды — []
98 Объявляет — UAnimGraphNode_BlendSpaceGraph* GraphNode = CastChecked<UAnimGraphNode_BlendSpaceGraph>(InNewNode);
99 Вызывает GraphNode->SetupFromAsset(InAssetData, bInIsTemplateNode)
```

<a id="sym-997588"></a>

## UAnimGraphNode_BlendSpaceGraph::GetMenuActions::__anon4ab8069b0402

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraph.cpp, строка 102 · function

```
UAnimGraphNode_BlendSpaceGraph::GetMenuActions::__anon4ab8069b0402(UEdGraphNode* InNewNode, bool bInIsTemplateNode, const TSubclassOf<UObject> InClass)
```

Лямбда AST · строки 102–105

```
101 Захват лямбды — []
103 Объявляет — UAnimGraphNode_BlendSpaceGraph* GraphNode = CastChecked<UAnimGraphNode_BlendSpaceGraph>(InNewNode);
104 Вызывает GraphNode->SetupFromClass(InClass.Get(), bInIsTemplateNode)
```

<a id="sym-997589"></a>

## UAnimGraphNode_BlendSpaceGraph::BakeDataDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraph.cpp, строка 108 · function

```
void UAnimGraphNode_BlendSpaceGraph::BakeDataDuringCompilation(class FCompilerResultsLog & MessageLog)
```

AST · строки 108–112

```
110 Объявляет — UAnimBlueprint* AnimBlueprint = GetAnimBlueprint();
111 Вызывает AnimBlueprint->FindOrAddGroup(Node.GetGroupName())
```

<a id="sym-997590"></a>

## UAnimGraphNode_BlendSpaceGraphBase::UAnimGraphNode_BlendSpaceGraphBase

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraphBase.cpp, строка 40 · function

```
UAnimGraphNode_BlendSpaceGraphBase::UAnimGraphNode_BlendSpaceGraphBase()
```

Выполняет присваивание bCanRenameNode из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–43

```
42 Записывает в bCanRenameNode значение true
```

<a id="sym-997591"></a>

## UAnimGraphNode_BlendSpaceGraphBase::GetMenuCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraphBase.cpp, строка 45 · function

```
FText UAnimGraphNode_BlendSpaceGraphBase::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "BlendSpaceCategory_Label", "Animation|Blend Spaces". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает LOCTEXT("BlendSpaceCategory_Label", "Animation|Blend Spaces")
```

<a id="sym-997592"></a>

## UAnimGraphNode_BlendSpaceGraphBase::GetNodeTitleColor

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraphBase.cpp, строка 50 · function

```
FLinearColor UAnimGraphNode_BlendSpaceGraphBase::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.8f, 0.8f, 0.8f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает FLinearColor(0.8f, 0.8f, 0.8f)
```

<a id="sym-997593"></a>

## UAnimGraphNode_BlendSpaceGraphBase::GetIconAndTint

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraphBase.cpp, строка 55 · function

```
FSlateIcon UAnimGraphNode_BlendSpaceGraphBase::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 55–58

```
57 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.BlendSpace")
```

<a id="sym-997594"></a>

## UAnimGraphNode_BlendSpaceGraphBase::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraphBase.cpp, строка 60 · function

```
FText UAnimGraphNode_BlendSpaceGraphBase::GetTooltipText() const
```

AST · строки 60–71

```
62 Объявляет — bool const bIsTemplateNode = GetGraph() == nullptr || FBlueprintNodeTemplateCache::IsTemplateOuter(GetGraph());
63 Если (bIsTemplateNode)
65   Возвращает FText::GetEmpty()
67 Иначе
69   Возвращает GetNodeTitle(ENodeTitleType::ListView)
```

<a id="sym-997595"></a>

## UAnimGraphNode_BlendSpaceGraphBase::ExpandGraphAndProcessNodes

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraphBase.cpp, строка 73 · function

```
UAnimGraphNode_Base * UAnimGraphNode_BlendSpaceGraphBase::ExpandGraphAndProcessNodes(UEdGraph * SourceGraph,UAnimGraphNode_Base * SourceRootNode,IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 73–124

```
78 Объявляет — UEdGraph* ClonedGraph = FEdGraphUtilities::CloneGraph(SourceGraph, InCompilationContext.GetConsolidatedEventGraph(), &InCompilationContext.GetMessageLog(), true);
81 Объявляет — UAnimGraphNode_Base* TargetRootNode = nullptr;
82 Объявляет — TArray<UAnimGraphNode_Base*> AnimNodeList;
84 Цикл — for (auto NodeIt = ClonedGraph->Nodes.CreateIterator(); NodeIt; ++NodeIt)
86   Объявляет — UEdGraphNode* ClonedNode = *NodeIt;
88   Если (UAnimGraphNode_Base* TestNode = Cast<UAnimGraphNode_Base>(ClonedNode))
90     Вызывает AnimNodeList.Add(TestNode)
93     Если (InCompilationContext.GetMessageLog().FindSourceObject(TestNode) == InCompilationContext.GetMessageLog().FindSourceObject(SourceRootNode))
95       Записывает в TargetRootNode значение TestNode
99 Вызывает check(TargetRootNode)
102 Вызывает InCompilationContext.ExpansionStep(ClonedGraph, false)
105 Вызывает InCompilationContext.ValidateGraphIsWellFormed(ClonedGraph)
108 Объявляет — const bool bIsLoading = InCompilationContext.GetBlueprint()->bIsRegeneratingOnLoad || IsAsyncLoading();
109 Объявляет — const bool bIsCompiling = InCompilationContext.GetBlueprint()->bBeingCompiled;
110 Вызывает ClonedGraph->MoveNodesToAnotherGraph(InCompilationContext.GetConsolidatedEventGraph(), bIsLoading, bIsCompiling)
114 Объявляет — TArray<UAnimGraphNode_Base*> RootSet;
115 Вызывает RootSet.Add(TargetRootNode)
117 Вызывает InCompilationContext.PruneIsolatedAnimationNodes(RootSet, AnimNodeList)
119 Вызывает InCompilationContext.ProcessAnimationNodes(AnimNodeList)
123 Возвращает TargetRootNode
```

<a id="sym-997596"></a>

## UAnimGraphNode_BlendSpaceGraphBase::OnProcessDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraphBase.cpp, строка 126 · function

```
void UAnimGraphNode_BlendSpaceGraphBase::OnProcessDuringCompilation(IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 126–197

```
128 Объявляет — auto ProcessGraph = [this, &OutCompiledData](UEdGraph* Graph, TArray<UAnimGraphNode_AssetPlayerBase*> AssetPlayerNodes, TArray<UAnimGraphNode_RandomPlayer*> AssetRandomPlayerPlayerNodes) { FString FunctionGraphName = Graph->GetName(); // Also make sure we do not process any empty stub graphs if (!FunctionGraphName.Contains(ANIM_FUNC_DECORATOR)) { if (Graph->Nodes.ContainsByPredicate([this, &OutCompiledData](UEdGraphNode* Node) { return Node && Node->NodeGuid == NodeGuid; })) { for (UAnimGraphNode_AssetPlayerBase* Node : AssetPlayerNodes) { if (int32* IndexPtr = OutCompiledData.GetAnimBlueprintDebugData().NodeGuidToIndexMap.Find(Node->NodeGuid)) { FGraphAssetPlayerInformation& Info = OutCompiledData.GetGraphAssetPlayerInformation().FindOrAdd(FName(*FunctionGraphName)); Info.PlayerNodeIndices.AddUnique(*IndexPtr); } } for (UAnimGraphNode_RandomPlayer* Node : AssetRandomPlayerPlayerNodes) { if (int32* IndexPtr = OutCompiledData.GetAnimBlueprintDebugData().NodeGuidToIndexMap.Find(Node->NodeGuid)) { FGraphAssetPlayerInformation& Info = OutCompiledData.GetGraphAssetPlayerInformation().FindOrAdd(FName(*FunctionGraphName)); Info.PlayerNodeIndices.AddUnique(*IndexPtr); } } } } };
157 Объявляет — FStructProperty* NodeProperty = GetFNodeProperty();
158 Объявляет — FArrayProperty* PoseLinksProperty = CastFieldChecked<FArrayProperty>(NodeProperty->Struct->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FAnimNode_BlendSpaceGraphBase, SamplePoseLinks)));
161 Объявляет — FAnimNode_BlendSpaceGraphBase* AnimNode = NodeProperty->ContainerPtrToValuePtr<FAnimNode_BlendSpaceGraphBase>(this);
162 Вызывает AnimNode->SamplePoseLinks.SetNum(Graphs.Num())
164 Объявляет — TArray<UAnimGraphNode_AssetPlayerBase*> AssetPlayerNodes;
165 Объявляет — TArray<UAnimGraphNode_RandomPlayer*> AssetRandomPlayerPlayerNodes;
167 Цикл — for(int32 PoseIndex = 0; PoseIndex < Graphs.Num(); ++PoseIndex)
169   Объявляет — UAnimationBlendSpaceSampleGraph* SampleGraph = CastChecked<UAnimationBlendSpaceSampleGraph>(Graphs[PoseIndex]);
170   Объявляет — UAnimGraphNode_Base* RootNode = ExpandGraphAndProcessNodes(SampleGraph, SampleGraph->ResultNode, InCompilationContext, OutCompiledData);
172   Вызывает InCompilationContext.AddPoseLinkMappingRecord(FPoseLinkMappingRecord::MakeFromArrayEntry(this, RootNode, PoseLinksProperty, PoseIndex))
174   Вызывает SampleGraph->GetNodesOfClass(AssetPlayerNodes)
175   Вызывает SampleGraph->GetNodesOfClass(AssetRandomPlayerPlayerNodes)
179 Объявляет — UBlueprint* Blueprint = GetBlueprint();
180 Перебор — for (UEdGraph* FunctionGraph : Blueprint->FunctionGraphs)
182   Вызывает ProcessGraph(FunctionGraph, AssetPlayerNodes, AssetRandomPlayerPlayerNodes)
186 Перебор — for (FBPInterfaceDescription& InterfaceDesc : Blueprint->ImplementedInterfaces)
189   Если (InterfaceDesc.Interface->IsChildOf<UAnimLayerInterface>())
191     Перебор — for (UEdGraph* Graph : InterfaceDesc.Graphs)
193       Вызывает ProcessGraph(Graph, AssetPlayerNodes, AssetRandomPlayerPlayerNodes)
```

<a id="sym-997597"></a>

## UAnimGraphNode_BlendSpaceGraphBase::OnProcessDuringCompilation::__anon3fc35df60102

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraphBase.cpp, строка 129 · function

```
UAnimGraphNode_BlendSpaceGraphBase::OnProcessDuringCompilation::__anon3fc35df60102(UEdGraph* Graph, TArray<UAnimGraphNode_AssetPlayerBase*> AssetPlayerNodes, TArray<UAnimGraphNode_RandomPlayer*> AssetRandomPlayerPlayerNodes)
```

Лямбда AST · строки 129–155

```
128 Захват лямбды — [this, &OutCompiledData]
130 Объявляет — FString FunctionGraphName = Graph->GetName();
132 Если (!FunctionGraphName.Contains(ANIM_FUNC_DECORATOR))
134   Если (Graph->Nodes.ContainsByPredicate([this, &OutCompiledData](UEdGraphNode* Node) { return Node && Node->NodeGuid == NodeGuid; }))
136     Перебор — for (UAnimGraphNode_AssetPlayerBase* Node : AssetPlayerNodes)
138       Если (int32* IndexPtr = OutCompiledData.GetAnimBlueprintDebugData().NodeGuidToIndexMap.Find(Node->NodeGuid))
140         Объявляет — FGraphAssetPlayerInformation& Info = OutCompiledData.GetGraphAssetPlayerInformation().FindOrAdd(FName(*FunctionGraphName));
141         Вызывает Info.PlayerNodeIndices.AddUnique(*IndexPtr)
145     Перебор — for (UAnimGraphNode_RandomPlayer* Node : AssetRandomPlayerPlayerNodes)
147       Если (int32* IndexPtr = OutCompiledData.GetAnimBlueprintDebugData().NodeGuidToIndexMap.Find(Node->NodeGuid))
149         Объявляет — FGraphAssetPlayerInformation& Info = OutCompiledData.GetGraphAssetPlayerInformation().FindOrAdd(FName(*FunctionGraphName));
150         Вызывает Info.PlayerNodeIndices.AddUnique(*IndexPtr)
```

<a id="sym-997598"></a>

## UAnimGraphNode_BlendSpaceGraphBase::OnProcessDuringCompilation::__anon3fc35df60102::__anon3fc35df60202

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraphBase.cpp, строка 134 · function

```
UAnimGraphNode_BlendSpaceGraphBase::OnProcessDuringCompilation::__anon3fc35df60102::__anon3fc35df60202(UEdGraphNode* Node)
```

Лямбда AST · строки 134–134

```
134 Захват лямбды — [this, &OutCompiledData]
134 Возвращает Node && Node->NodeGuid == NodeGuid
```

<a id="sym-997599"></a>

## UAnimGraphNode_BlendSpaceGraphBase::OnCopyTermDefaultsToDefaultObject

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraphBase.cpp, строка 199 · function

```
void UAnimGraphNode_BlendSpaceGraphBase::OnCopyTermDefaultsToDefaultObject(IAnimBlueprintCopyTermDefaultsContext & InCompilationContext,IAnimBlueprintNodeCopyTermDefaultsContext & InPerNodeContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 199–204

```
201 Объявляет — FAnimNode_BlendSpaceGraphBase* DestinationNode = reinterpret_cast<FAnimNode_BlendSpaceGraphBase*>(InPerNodeContext.GetDestinationPtr());
202 Объявляет — UAnimBlueprintExtension_BlendSpaceGraph* Extension = UAnimBlueprintExtension::GetExtension<UAnimBlueprintExtension_BlendSpaceGraph>(GetAnimBlueprint());
203 Записывает в DestinationNode->BlendSpace значение Extension->AddBlendSpace(BlendSpace)
```

<a id="sym-997600"></a>

## UAnimGraphNode_BlendSpaceGraphBase::SetupFromAsset

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraphBase.cpp, строка 206 · function

```
void UAnimGraphNode_BlendSpaceGraphBase::SetupFromAsset(const FAssetData & InAssetData,bool bInIsTemplateNode)
```

AST · строки 206–255

```
208 Если (InAssetData.IsValid())
210   Вызывает InAssetData.GetTagValue("Skeleton", SkeletonName)
211   Если (SkeletonName == TEXT("None"))
213     Вызывает SkeletonName.Empty()
216   Если (!bInIsTemplateNode)
218     Объявляет — UBlendSpace* Asset = CastChecked<UBlendSpace>(InAssetData.GetAsset());
220     Объявляет — UAnimBlueprint* AnimBlueprint = GetAnimBlueprint();
221     Объявляет — const UAnimationGraphSchema* AnimationGraphSchema = GetDefault<UAnimationGraphSchema>();
223     Записывает в BlendSpaceGraph значение CastChecked<UBlendSpaceGraph>(FBlueprintEditorUtils::CreateNewGraph(this, Asset->GetFName(), UBlendSpaceGraph::StaticClass(), UEdGraphSchema::StaticClass()))
224     Записывает в BlendSpaceGraph->BlendSpace значение BlendSpace = DuplicateObject(Asset, BlendSpaceGraph)
225     Вызывает BlendSpaceGraph->BlendSpace->ClearFlags(RF_Public | RF_Standalone | RF_Transient)
226     Вызывает BlendSpaceGraph->BlendSpace->SetFlags(RF_Transactional)
227     Вызывает BlendSpaceGraph->BlendSpace->SetSkeleton(nullptr)
228     Вызывает BlendSpaceGraph->BlendSpace->EmptyMetaData()
229     Вызывает BlendSpaceGraph->BlendSpace->RemoveUserDataOfClass(UAssetUserData::StaticClass())
230     Записывает в BlendSpaceGraph->bAllowDeletion значение false
231     Записывает в BlendSpaceGraph->bAllowRenaming значение true
234     Объявляет — UEdGraph* ParentGraph = GetGraph();
236     Если (ParentGraph->SubGraphs.Find(BlendSpaceGraph) == INDEX_NONE)
238       Вызывает ParentGraph->Modify()
239       Вызывает ParentGraph->SubGraphs.Add(BlendSpaceGraph)
242     Цикл — for(int32 SampleIndex = 0; SampleIndex < BlendSpace->SampleData.Num(); ++SampleIndex)
244       Объявляет — FBlendSample& Sample = BlendSpace->SampleData[SampleIndex];
246       Объявляет — FName SampleName = Sample.Animation != nullptr ? Sample.Animation->GetFName() : FName("Sample", SampleIndex);
248       Объявляет — UAnimationBlendSpaceSampleGraph* SampleGraph = AddGraph(SampleName, Sample.Animation);
251       Записывает в Sample.Animation значение nullptr
```

<a id="sym-997601"></a>

## UAnimGraphNode_BlendSpaceGraphBase::SetupFromClass

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraphBase.cpp, строка 257 · function

```
void UAnimGraphNode_BlendSpaceGraphBase::SetupFromClass(TSubclassOf<UBlendSpace> InBlendSpaceClass,bool bInIsTemplateNode)
```

AST · строки 257–281

```
259 Если (bInIsTemplateNode)
261   Записывает в BlendSpaceClass значение InBlendSpaceClass
263 Иначе
265   Записывает в BlendSpaceGraph значение CastChecked<UBlendSpaceGraph>(FBlueprintEditorUtils::CreateNewGraph(this, InBlendSpaceClass.Get()->GetFName(), UBlendSpaceGraph::StaticClass(), UEdGraphSchema::StaticClass()))
266   Записывает в BlendSpaceGraph->BlendSpace значение BlendSpace = NewObject<UBlendSpace>(BlendSpaceGraph, InBlendSpaceClass.Get())
267   Вызывает BlendSpaceGraph->BlendSpace->ClearFlags(RF_Public | RF_Standalone | RF_Transient)
268   Вызывает BlendSpaceGraph->BlendSpace->SetFlags(RF_Transactional)
269   Записывает в BlendSpaceGraph->bAllowDeletion значение false
270   Записывает в BlendSpaceGraph->bAllowRenaming значение true
273   Объявляет — UEdGraph* ParentGraph = GetGraph();
275   Если (ParentGraph->SubGraphs.Find(BlendSpaceGraph) == INDEX_NONE)
277     Вызывает ParentGraph->Modify()
278     Вызывает ParentGraph->SubGraphs.Add(BlendSpaceGraph)
```

<a id="sym-997602"></a>

## UAnimGraphNode_BlendSpaceGraphBase::GetJumpTargetForDoubleClick

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraphBase.cpp, строка 283 · function

```
UObject * UAnimGraphNode_BlendSpaceGraphBase::GetJumpTargetForDoubleClick() const
```

AST · строки 283–286

```
285 Возвращает BlendSpaceGraph
```

<a id="sym-997603"></a>

## UAnimGraphNode_BlendSpaceGraphBase::JumpToDefinition

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraphBase.cpp, строка 288 · function

```
void UAnimGraphNode_BlendSpaceGraphBase::JumpToDefinition() const
```

AST · строки 288–295

```
290 Объявляет — TSharedPtr<IBlueprintEditor> BlueprintEditor = FKismetEditorUtilities::GetIBlueprintEditorForObject(BlendSpace, true);
291 Если (BlueprintEditor.IsValid())
293   Вызывает BlueprintEditor->JumpToHyperlink(BlendSpaceGraph, false)
```

<a id="sym-997604"></a>

## UAnimGraphNode_BlendSpaceGraphBase::CustomizeDetails

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraphBase.cpp, строка 297 · function

```
void UAnimGraphNode_BlendSpaceGraphBase::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 297–317

```
299 Если (BlendSpace)
301   Объявляет — IDetailCategoryBuilder& BlendSpaceCategory = InDetailBuilder.EditCategory("Blend Space");
302   Объявляет — IDetailPropertyRow* BlendSpaceRow = BlendSpaceCategory.AddExternalObjects( { BlendSpace } );
303   Вызывает BlendSpaceRow->ShouldAutoExpand(true)
305   Объявляет — TSharedRef<IPropertyHandle> XHandle = InDetailBuilder.GetProperty(TEXT("Node.X"), GetClass());
306   Вызывает XHandle->SetPropertyDisplayName(FText::FromString(BlendSpace->GetBlendParameter(0).DisplayName))
307   Объявляет — TSharedRef<IPropertyHandle> YHandle = InDetailBuilder.GetProperty(TEXT("Node.Y"), GetClass());
308   Если (BlendSpace->IsA<UBlendSpace1D>())
310     Вызывает InDetailBuilder.HideProperty(YHandle)
312   Иначе
314     Вызывает YHandle->SetPropertyDisplayName(FText::FromString(BlendSpace->GetBlendParameter(1).DisplayName))
```

<a id="sym-997605"></a>

## UAnimGraphNode_BlendSpaceGraphBase::GetSubGraphs

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraphBase.cpp, строка 319 · function

```
TArray<UEdGraph * > UAnimGraphNode_BlendSpaceGraphBase::GetSubGraphs() const
```

AST · строки 319–322

```
321 Возвращает TArray<UEdGraph*>( { BlendSpaceGraph } )
```

<a id="sym-997606"></a>

## UAnimGraphNode_BlendSpaceGraphBase::DestroyNode

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraphBase.cpp, строка 324 · function

```
void UAnimGraphNode_BlendSpaceGraphBase::DestroyNode()
```

AST · строки 324–344

```
326 Объявляет — UBlueprint* Blueprint = GetBlueprint();
327 Перебор — for (UEdGraph* SampleGraph : Graphs)
329   Вызывает SampleGraph->Modify()
330   Вызывает FBlueprintEditorUtils::RemoveGraph(Blueprint, SampleGraph)
333 Объявляет — UEdGraph* GraphToRemove = BlendSpaceGraph;
334 Записывает в BlendSpaceGraph значение nullptr
335 Вызывает Graphs.Empty()
337 Вызывает Super::DestroyNode()
339 Если (GraphToRemove)
341   Вызывает GraphToRemove->Modify()
342   Вызывает FBlueprintEditorUtils::RemoveGraph(Blueprint, GraphToRemove, EGraphRemoveFlags::Recompile)
```

<a id="sym-997607"></a>

## UAnimGraphNode_BlendSpaceGraphBase::PreloadRequiredAssets

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraphBase.cpp, строка 346 · function

```
void UAnimGraphNode_BlendSpaceGraphBase::PreloadRequiredAssets()
```

AST · строки 346–351

```
348 Вызывает PreloadObject(BlendSpace)
350 Вызывает Super::PreloadRequiredAssets()
```

<a id="sym-997608"></a>

## UAnimGraphNode_BlendSpaceGraphBase::MakeNameValidator

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraphBase.cpp, строка 353 · function

```
TSharedPtr<INameValidatorInterface> UAnimGraphNode_BlendSpaceGraphBase::MakeNameValidator() const
```

AST · строки 353–377

```
355 Операция — class FNameValidator : public FStringSetNameValidator { public: FNameValidator(const UAnimGraphNode_BlendSpaceGraphBase* InBlendSpaceGraphNode) : FStringSetNameValidator(FString()) { TArray<UAnimGraphNode_BlendSpaceGraphBase*> Nodes; UAnimationGraph* AnimGraph = CastChecked<UAnimationGraph>(InBlendSpaceGraphNode->GetOuter()); AnimGraph->GetNodesOfClass<UAnimGraphNode_BlendSpaceGraphBase>(Nodes); for (UAnimGraphNode_BlendSpaceGraphBase* Node : Nodes) { if (Node != InBlendSpaceGraphNode) { Names.Add(Node->GetBlendSpaceGraphName()); } } } }
376 Возвращает MakeShared<FNameValidator>(this)
```

<a id="sym-997609"></a>

## UAnimGraphNode_BlendSpaceGraphBase::MakeNameValidator::FNameValidator::FNameValidator

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraphBase.cpp, строка 358 · function

```
UAnimGraphNode_BlendSpaceGraphBase::MakeNameValidator::FNameValidator::FNameValidator(const UAnimGraphNode_BlendSpaceGraphBase * InBlendSpaceGraphNode)
```

AST · строки 358–373

```
359 Инициализирует — : FStringSetNameValidator(FString())
361 Объявляет — TArray<UAnimGraphNode_BlendSpaceGraphBase*> Nodes;
363 Объявляет — UAnimationGraph* AnimGraph = CastChecked<UAnimationGraph>(InBlendSpaceGraphNode->GetOuter());
364 Вызывает AnimGraph->GetNodesOfClass<UAnimGraphNode_BlendSpaceGraphBase>(Nodes)
366 Перебор — for (UAnimGraphNode_BlendSpaceGraphBase* Node : Nodes)
368   Если (Node != InBlendSpaceGraphNode)
370     Вызывает Names.Add(Node->GetBlendSpaceGraphName())
```

<a id="sym-997610"></a>

## UAnimGraphNode_BlendSpaceGraphBase::OnRenameNode

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraphBase.cpp, строка 379 · function

```
void UAnimGraphNode_BlendSpaceGraphBase::OnRenameNode(const FString & NewName)
```

Передаёт управление FBlueprintEditorUtils::RenameGraph с аргументами BlendSpaceGraph, NewName. Сам вызов записан как отдельная инструкция.

AST · строки 379–382

```
381 Вызывает FBlueprintEditorUtils::RenameGraph(BlendSpaceGraph, NewName)
```

<a id="sym-997611"></a>

## UAnimGraphNode_BlendSpaceGraphBase::GetBlendSpaceGraphName

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraphBase.cpp, строка 384 · function

```
FString UAnimGraphNode_BlendSpaceGraphBase::GetBlendSpaceGraphName() const
```

AST · строки 384–387

```
386 Возвращает (BlendSpaceGraph != nullptr) ? *(BlendSpaceGraph->GetName()) : TEXT("(null)")
```

<a id="sym-997612"></a>

## UAnimGraphNode_BlendSpaceGraphBase::GetBlendSpaceName

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraphBase.cpp, строка 389 · function

```
FString UAnimGraphNode_BlendSpaceGraphBase::GetBlendSpaceName() const
```

AST · строки 389–392

```
391 Возвращает (BlendSpace != nullptr) ? *(BlendSpace->GetName()) : TEXT("(null)")
```

<a id="sym-997613"></a>

## UAnimGraphNode_BlendSpaceGraphBase::PostPasteNode

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraphBase.cpp, строка 394 · function

```
void UAnimGraphNode_BlendSpaceGraphBase::PostPasteNode()
```

AST · строки 394–426

```
396 Вызывает Super::PostPasteNode()
398 Если (BlendSpaceGraph != nullptr)
401   Объявляет — UEdGraph* ParentGraph = GetGraph();
403   Если (ParentGraph->SubGraphs.Find(BlendSpaceGraph) == INDEX_NONE)
405     Вызывает ParentGraph->SubGraphs.Add(BlendSpaceGraph)
409   Перебор — for (UEdGraph* SampleGraph : Graphs)
411     Перебор — for(UEdGraphNode* GraphNode : SampleGraph->Nodes)
413       Вызывает GraphNode->CreateNewGuid()
414       Вызывает GraphNode->PostPasteNode()
415       Вызывает GraphNode->ReconstructNode()
420   Объявляет — TSharedPtr<INameValidatorInterface> NameValidator = FNameValidatorFactory::MakeValidator(this);
421   Вызывает FBlueprintEditorUtils::RenameGraphWithSuggestion(BlendSpaceGraph, NameValidator, BlendSpaceGraph->GetName())
424   Вызывает BlendSpaceGraph->SetFlags(RF_Transactional)
```

<a id="sym-997614"></a>

## UAnimGraphNode_BlendSpaceGraphBase::PostPlacedNewNode

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraphBase.cpp, строка 428 · function

```
void UAnimGraphNode_BlendSpaceGraphBase::PostPlacedNewNode()
```

AST · строки 428–453

```
430 Вызывает Super::PostPlacedNewNode()
433 Если (BlendSpaceGraph == nullptr)
435   Вызывает check(BlendSpace == nullptr)
437   Записывает в BlendSpaceGraph значение CastChecked<UBlendSpaceGraph>(FBlueprintEditorUtils::CreateNewGraph(this, NAME_None, UBlendSpaceGraph::StaticClass(), UEdGraphSchema::StaticClass()))
438   Записывает в BlendSpaceGraph->BlendSpace значение BlendSpace = NewObject<UBlendSpace>()
441   Объявляет — TSharedPtr<INameValidatorInterface> NameValidator = FNameValidatorFactory::MakeValidator(this);
442   Вызывает FBlueprintEditorUtils::RenameGraphWithSuggestion(BlendSpaceGraph, NameValidator, TEXT("New Blend Space"))
445   Объявляет — UEdGraph* ParentGraph = GetGraph();
447   Если (ParentGraph->SubGraphs.Find(BlendSpaceGraph) == INDEX_NONE)
449     Вызывает ParentGraph->Modify()
450     Вызывает ParentGraph->SubGraphs.Add(BlendSpaceGraph)
```

<a id="sym-997615"></a>

## UAnimGraphNode_BlendSpaceGraphBase::CustomizePinData

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraphBase.cpp, строка 455 · function

```
void UAnimGraphNode_BlendSpaceGraphBase::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

AST · строки 455–473

```
457 Если (BlendSpace != nullptr)
459   Если (SourcePropertyName == TEXT("X"))
461     Записывает в Pin->PinFriendlyName значение FText::FromString(BlendSpace->GetBlendParameter(0).DisplayName)
463   Иначе
463     Если (SourcePropertyName == TEXT("Y"))
465       Записывает в Pin->PinFriendlyName значение FText::FromString(BlendSpace->GetBlendParameter(1).DisplayName)
466       Записывает в Pin->bHidden значение BlendSpace->IsA<UBlendSpace1D>() ? 1 : 0
468     Иначе
468       Если (SourcePropertyName == TEXT("Z"))
470         Записывает в Pin->PinFriendlyName значение FText::FromString(BlendSpace->GetBlendParameter(2).DisplayName)
```

<a id="sym-997616"></a>

## UAnimGraphNode_BlendSpaceGraphBase::PostProcessPinName

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraphBase.cpp, строка 475 · function

```
void UAnimGraphNode_BlendSpaceGraphBase::PostProcessPinName(const UEdGraphPin * Pin,FString & DisplayName) const
```

AST · строки 475–497

```
477 Если (Pin->Direction == EGPD_Input)
479   Если (BlendSpace != nullptr)
481     Если (Pin->PinName == TEXT("X"))
483       Записывает в DisplayName значение BlendSpace->GetBlendParameter(0).DisplayName
485     Иначе
485       Если (Pin->PinName == TEXT("Y"))
487         Записывает в DisplayName значение BlendSpace->GetBlendParameter(1).DisplayName
489       Иначе
489         Если (Pin->PinName == TEXT("Z"))
491           Записывает в DisplayName значение BlendSpace->GetBlendParameter(2).DisplayName
496 Вызывает Super::PostProcessPinName(Pin, DisplayName)
```

<a id="sym-997617"></a>

## UAnimGraphNode_BlendSpaceGraphBase::GetSampleIndex

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraphBase.cpp, строка 499 · function

```
int32 UAnimGraphNode_BlendSpaceGraphBase::GetSampleIndex(const UEdGraph * Graph) const
```

AST · строки 499–509

```
501 Цикл — for (int32 Index = 0 ; Index != Graphs.Num() ; ++Index)
503   Если (Graphs[Index] == Graph)
505     Возвращает Index
508 Возвращает INDEX_NONE
```

<a id="sym-997618"></a>

## UAnimGraphNode_BlendSpaceGraphBase::AddGraph

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraphBase.cpp, строка 511 · function

```
UAnimationBlendSpaceSampleGraph * UAnimGraphNode_BlendSpaceGraphBase::AddGraph(FName InSampleName,UAnimSequence * InSequence)
```

AST · строки 511–518

```
513 Объявляет — UAnimationBlendSpaceSampleGraph* NewGraph = AddGraphInternal(InSampleName, InSequence);
515 Вызывает Graphs.Add(NewGraph)
517 Возвращает NewGraph
```

<a id="sym-997619"></a>

## UAnimGraphNode_BlendSpaceGraphBase::AddGraphInternal

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraphBase.cpp, строка 520 · function

```
UAnimationBlendSpaceSampleGraph * UAnimGraphNode_BlendSpaceGraphBase::AddGraphInternal(FName InSampleName,UAnimSequence * InSequence)
```

AST · строки 520–558

```
522 Объявляет — const UAnimationGraphSchema* AnimationGraphSchema = GetDefault<UAnimationGraphSchema>();
524 Вызывает Modify()
526 Объявляет — const FName NewGraphName = FBlueprintEditorUtils::GenerateUniqueGraphName(BlendSpaceGraph, InSampleName.ToString());
527 Объявляет — UAnimationBlendSpaceSampleGraph* SampleGraph = CastChecked<UAnimationBlendSpaceSampleGraph>(FBlueprintEditorUtils::CreateNewGraph(BlendSpaceGraph, NewGraphName, UAnimationBlendSpaceSampleGraph::StaticClass(), UAnimationGraphSchema::StaticClass()));
529 Объявляет — FGraphNodeCreator<UAnimGraphNode_BlendSpaceSampleResult> ResultNodeCreator(*SampleGraph);
530 Объявляет — UAnimGraphNode_BlendSpaceSampleResult* ResultSinkNode = ResultNodeCreator.CreateNode();
531 Вызывает ResultNodeCreator.Finalize()
532 Вызывает AnimationGraphSchema->SetNodeMetaData(ResultSinkNode, FNodeMetadata::DefaultGraphNode)
533 Записывает в SampleGraph->ResultNode значение ResultSinkNode
534 Записывает в SampleGraph->bAllowDeletion значение false
535 Записывает в SampleGraph->bAllowRenaming значение true
537 Если (InSequence != nullptr)
540   Объявляет — FGraphNodeCreator<UAnimGraphNode_SequencePlayer> SequencePlayerNodeCreator(*SampleGraph);
541   Объявляет — UAnimGraphNode_SequencePlayer* SequencePlayer = SequencePlayerNodeCreator.CreateNode();
542   Вызывает SequencePlayer->SetAnimationAsset(InSequence)
543   Вызывает SequencePlayer->Node.SetGroupMethod(EAnimSyncMethod::Graph)
544   Вызывает SequencePlayerNodeCreator.Finalize()
547   Записывает в SequencePlayer->NodePosX значение SampleGraph->ResultNode->NodePosX - 400
549   Объявляет — UEdGraphPin* OutputPin = SequencePlayer->FindPinChecked(TEXT("Pose"), EGPD_Output);
550   Объявляет — UEdGraphPin* InputPin = SampleGraph->ResultNode->FindPinChecked(TEXT("Result"), EGPD_Input);
551   Вызывает OutputPin->MakeLinkTo(InputPin)
554 Вызывает BlendSpaceGraph->Modify()
555 Вызывает BlendSpaceGraph->SubGraphs.Add(SampleGraph)
557 Возвращает SampleGraph
```

<a id="sym-997620"></a>

## UAnimGraphNode_BlendSpaceGraphBase::RemoveGraph

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraphBase.cpp, строка 560 · function

```
void UAnimGraphNode_BlendSpaceGraphBase::RemoveGraph(int32 InSampleIndex)
```

AST · строки 560–574

```
562 Вызывает Modify()
564 Вызывает check(Graphs.IsValidIndex(InSampleIndex))
565 Объявляет — UEdGraph* GraphToRemove = Graphs[InSampleIndex];
566 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditor = StaticCastSharedPtr<FBlueprintEditor>(FKismetEditorUtilities::GetIBlueprintEditorForObject(GraphToRemove, false));
567 Вызывает check(BlueprintEditor.IsValid())
570 Вызывает Graphs.RemoveAtSwap(InSampleIndex)
572 Вызывает FBlueprintEditorUtils::RemoveGraph(GetAnimBlueprint(), GraphToRemove)
573 Вызывает BlueprintEditor->CloseDocumentTab(GraphToRemove)
```

<a id="sym-997621"></a>

## UAnimGraphNode_BlendSpaceGraphBase::ReplaceGraph

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraphBase.cpp, строка 576 · function

```
void UAnimGraphNode_BlendSpaceGraphBase::ReplaceGraph(int32 InSampleIndex,UAnimSequence * InSequence)
```

AST · строки 576–590

```
578 Вызывает Modify()
580 Вызывает check(Graphs.IsValidIndex(InSampleIndex))
581 Объявляет — UEdGraph* GraphToRemove = Graphs[InSampleIndex];
582 Объявляет — FName GraphName = GraphToRemove->GetFName();
583 Объявляет — TSharedPtr<FBlueprintEditor> BlueprintEditor = StaticCastSharedPtr<FBlueprintEditor>(FKismetEditorUtilities::GetIBlueprintEditorForObject(GraphToRemove, false));
584 Вызывает check(BlueprintEditor.IsValid())
586 Вызывает FBlueprintEditorUtils::RemoveGraph(GetAnimBlueprint(), GraphToRemove)
587 Вызывает BlueprintEditor->CloseDocumentTab(GraphToRemove)
589 Записывает в Graphs[InSampleIndex] значение AddGraphInternal(GraphName, InSequence)
```

<a id="sym-997622"></a>

## UAnimGraphNode_BlendSpaceGraphBase::GetSyncGroupName

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraphBase.cpp, строка 592 · function

```
FName UAnimGraphNode_BlendSpaceGraphBase::GetSyncGroupName() const
```

AST · строки 592–598

```
594 Объявляет — FStructProperty* NodeProperty = GetFNodeProperty();
595 Объявляет — const FAnimNode_BlendSpaceGraphBase* AnimNode = NodeProperty->ContainerPtrToValuePtr<FAnimNode_BlendSpaceGraphBase>(this);
597 Возвращает AnimNode->GroupName
```

<a id="sym-997623"></a>

## UAnimGraphNode_BlendSpaceGraphBase::SetSyncGroupName

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraphBase.cpp, строка 600 · function

```
void UAnimGraphNode_BlendSpaceGraphBase::SetSyncGroupName(FName InName)
```

AST · строки 600–605

```
602 Объявляет — FStructProperty* NodeProperty = GetFNodeProperty();
603 Объявляет — FAnimNode_BlendSpaceGraphBase* AnimNode = NodeProperty->ContainerPtrToValuePtr<FAnimNode_BlendSpaceGraphBase>(this);
604 Записывает в AnimNode->GroupName значение InName
```

<a id="sym-997624"></a>

## UAnimGraphNode_BlendSpaceGraphBase::GetInputLinkAttributes

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraphBase.cpp, строка 607 · function

```
void UAnimGraphNode_BlendSpaceGraphBase::GetInputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

AST · строки 607–613

```
609 Если (GetSyncGroupName() != NAME_None)
611   Вызывает OutAttributes.Add(UE::Anim::FAnimSync::Attribute)
```

<a id="sym-997625"></a>

## UAnimGraphNode_BlendSpaceGraphBase::GetRequiredExtensions

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraphBase.cpp, строка 615 · function

```
void UAnimGraphNode_BlendSpaceGraphBase::GetRequiredExtensions(TArray<TSubclassOf<UAnimBlueprintExtension>> & OutExtensions) const
```

AST · строки 615–618

```
617 Вызывает OutExtensions.Add(UAnimBlueprintExtension_BlendSpaceGraph::StaticClass())
```

<a id="sym-997626"></a>

## UAnimGraphNode_BlendSpaceGraphBase::IsActionFilteredOut

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceGraphBase.cpp, строка 620 · function

```
bool UAnimGraphNode_BlendSpaceGraphBase::IsActionFilteredOut(class FBlueprintActionFilter const & Filter)
```

AST · строки 620–648

```
622 Объявляет — bool bIsFilteredOut = false;
624 Объявляет — FBlueprintActionContext const& FilterContext = Filter.Context;
626 Перебор — for (UBlueprint* Blueprint : FilterContext.Blueprints)
628   Если (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(Blueprint))
630     Если (!SkeletonName.IsEmpty())
632       Если (AnimBlueprint->TargetSkeleton == nullptr || !AnimBlueprint->TargetSkeleton->IsCompatibleForEditor(SkeletonName))
634         Записывает в bIsFilteredOut значение true
635         Выходит из ближайшего цикла или switch — break;
639   Иначе
642     Записывает в bIsFilteredOut значение true
643     Выходит из ближайшего цикла или switch — break;
647 Возвращает bIsFilteredOut
```

<a id="sym-997627"></a>

## UAnimGraphNode_BlendSpacePlayer::UAnimGraphNode_BlendSpacePlayer

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpacePlayer.cpp, строка 25 · function

```
UAnimGraphNode_BlendSpacePlayer::UAnimGraphNode_BlendSpacePlayer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 25–28

```
26 Инициализирует — : Super(ObjectInitializer)
27 Пустое тело функции.
```

<a id="sym-997628"></a>

## UAnimGraphNode_BlendSpacePlayer::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpacePlayer.cpp, строка 30 · function

```
FText UAnimGraphNode_BlendSpacePlayer::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 30–34

```
32 Объявляет — UEdGraphPin* BlendSpacePin = FindPin(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_BlendSpacePlayer, BlendSpace));
33 Возвращает GetNodeTitleHelper(TitleType, BlendSpacePin, LOCTEXT("PlayerDesc", "Blendspace Player"))
```

<a id="sym-997629"></a>

## UAnimGraphNode_BlendSpacePlayer::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpacePlayer.cpp, строка 36 · function

```
void UAnimGraphNode_BlendSpacePlayer::ValidateAnimNodeDuringCompilation(class USkeleton * ForSkeleton,class FCompilerResultsLog & MessageLog)
```

AST · строки 36–41

```
38 Вызывает Super::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
40 Вызывает ValidateAnimNodeDuringCompilationHelper(ForSkeleton, MessageLog, Node.GetBlendSpace(), UBlendSpace::StaticClass(), FindPin(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_BlendSpacePlayer, BlendSpace)), GET_MEMBER_NAME_CHECKED(FAnimNode_BlendSpacePlayer, BlendSpace))
```

<a id="sym-997630"></a>

## UAnimGraphNode_BlendSpacePlayer::BakeDataDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpacePlayer.cpp, строка 43 · function

```
void UAnimGraphNode_BlendSpacePlayer::BakeDataDuringCompilation(class FCompilerResultsLog & MessageLog)
```

AST · строки 43–47

```
45 Объявляет — UAnimBlueprint* AnimBlueprint = GetAnimBlueprint();
46 Вызывает AnimBlueprint->FindOrAddGroup(Node.GetGroupName())
```

<a id="sym-997631"></a>

## UAnimGraphNode_BlendSpacePlayer::GetNodeContextMenuActions

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpacePlayer.cpp, строка 49 · function

```
void UAnimGraphNode_BlendSpacePlayer::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 49–61

```
51 Если (!Context->bIsDebugging)
55   Объявляет — FToolMenuSection& Section = Menu->AddSection("AnimGraphNodeBlendSpaceEvaluator", LOCTEXT("BlendSpaceHeading", "Blend Space"));
56   Вызывает Section.AddMenuEntry(FAnimGraphCommands::Get().OpenRelatedAsset)
57   Вызывает Section.AddMenuEntry(FAnimGraphCommands::Get().ConvertToBSEvaluator)
58   Вызывает Section.AddMenuEntry(FAnimGraphCommands::Get().ConvertToBSGraph)
```

<a id="sym-997632"></a>

## UAnimGraphNode_BlendSpacePlayer::GetMenuActions

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpacePlayer.cpp, строка 63 · function

```
void UAnimGraphNode_BlendSpacePlayer::GetMenuActions(FBlueprintActionDatabaseRegistrar & InActionRegistrar) const
```

AST · строки 63–96

```
65 Вызывает GetMenuActionsHelper( InActionRegistrar, GetClass(), { UBlendSpace::StaticClass() }, { }, [](const FAssetData& InAssetData, UClass* InClass) { if(InAssetData.IsValid()) { return FText::Format(LOCTEXT("MenuDescFormat", "Blendspace Player '{0}'"), FText::FromName(InAssetData.AssetName)); } else { return LOCTEXT("MenuDesc", "Blendspace Player"); } }, [](const FAssetData& InAssetData, UClass* InClass) { if(InAssetData.IsValid()) { return FText::Format(LOCTEXT("MenuDescTooltipFormat", "Blendspace Player\n'{0}'"), FText::FromString(InAssetData.GetObjectPathString())); } else { return LOCTEXT("MenuDescTooltip", "Blendspace Player"); } }, [](UEdGraphNode* InNewNode, bool bInIsTemplateNode, const FAssetData InAssetData) { UAnimGraphNode_AssetPlayerBase::SetupNewNode(InNewNode, bInIsTemplateNode, InAssetData); })
```

<a id="sym-997633"></a>

## UAnimGraphNode_BlendSpacePlayer::GetMenuActions::__anonbdab32560102

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpacePlayer.cpp, строка 71 · function

```
UAnimGraphNode_BlendSpacePlayer::GetMenuActions::__anonbdab32560102(const FAssetData& InAssetData, UClass* InClass)
```

Лямбда AST · строки 71–80

```
70 Захват лямбды — []
72 Если (InAssetData.IsValid())
74   Возвращает FText::Format(LOCTEXT("MenuDescFormat", "Blendspace Player '{0}'"), FText::FromName(InAssetData.AssetName))
76 Иначе
78   Возвращает LOCTEXT("MenuDesc", "Blendspace Player")
```

<a id="sym-997634"></a>

## UAnimGraphNode_BlendSpacePlayer::GetMenuActions::__anonbdab32560202

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpacePlayer.cpp, строка 82 · function

```
UAnimGraphNode_BlendSpacePlayer::GetMenuActions::__anonbdab32560202(const FAssetData& InAssetData, UClass* InClass)
```

Лямбда AST · строки 82–91

```
81 Захват лямбды — []
83 Если (InAssetData.IsValid())
85   Возвращает FText::Format(LOCTEXT("MenuDescTooltipFormat", "Blendspace Player\n'{0}'"), FText::FromString(InAssetData.GetObjectPathString()))
87 Иначе
89   Возвращает LOCTEXT("MenuDescTooltip", "Blendspace Player")
```

<a id="sym-997635"></a>

## UAnimGraphNode_BlendSpacePlayer::GetMenuActions::__anonbdab32560302

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpacePlayer.cpp, строка 93 · function

```
UAnimGraphNode_BlendSpacePlayer::GetMenuActions::__anonbdab32560302(UEdGraphNode* InNewNode, bool bInIsTemplateNode, const FAssetData InAssetData)
```

Лямбда AST · строки 93–95

```
92 Захват лямбды — []
94 Вызывает UAnimGraphNode_AssetPlayerBase::SetupNewNode(InNewNode, bInIsTemplateNode, InAssetData)
```

<a id="sym-997636"></a>

## UAnimGraphNode_BlendSpacePlayer::GetSignature

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpacePlayer.cpp, строка 98 · function

```
FBlueprintNodeSignature UAnimGraphNode_BlendSpacePlayer::GetSignature() const
```

AST · строки 98–104

```
100 Объявляет — FBlueprintNodeSignature NodeSignature = Super::GetSignature();
101 Вызывает NodeSignature.AddSubObject(Node.GetBlendSpace())
103 Возвращает NodeSignature
```

<a id="sym-997637"></a>

## UAnimGraphNode_BlendSpacePlayer::SetAnimationAsset

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpacePlayer.cpp, строка 106 · function

```
void UAnimGraphNode_BlendSpacePlayer::SetAnimationAsset(UAnimationAsset * Asset)
```

AST · строки 106–112

```
108 Если (UBlendSpace* BlendSpace = Cast<UBlendSpace>(Asset))
110   Вызывает Node.SetBlendSpace(BlendSpace)
```

<a id="sym-997638"></a>

## UAnimGraphNode_BlendSpacePlayer::CopySettingsFromAnimationAsset

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpacePlayer.cpp, строка 114 · function

```
void UAnimGraphNode_BlendSpacePlayer::CopySettingsFromAnimationAsset(UAnimationAsset * Asset)
```

AST · строки 114–120

```
116 Если (UBlendSpace* BlendSpace = Cast<UBlendSpace>(Asset))
118   Вызывает Node.SetLoop(BlendSpace->bLoop)
```

<a id="sym-997639"></a>

## UAnimGraphNode_BlendSpacePlayer::OnOverrideAssets

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpacePlayer.cpp, строка 122 · function

```
void UAnimGraphNode_BlendSpacePlayer::OnOverrideAssets(IAnimBlueprintNodeOverrideAssetsContext & InContext) const
```

AST · строки 122–132

```
124 Если (InContext.GetAssets().Num() > 0)
126   Если (UBlendSpace* BlendSpace = Cast<UBlendSpace>(InContext.GetAssets()[0]))
128     Объявляет — FAnimNode_BlendSpacePlayer& AnimNode = InContext.GetAnimNode<FAnimNode_BlendSpacePlayer>();
129     Вызывает AnimNode.SetBlendSpace(BlendSpace)
```

<a id="sym-997640"></a>

## UAnimGraphNode_BlendSpacePlayer::GetAllAnimationSequencesReferred

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpacePlayer.cpp, строка 134 · function

```
void UAnimGraphNode_BlendSpacePlayer::GetAllAnimationSequencesReferred(TArray<UAnimationAsset * > & AnimationAssets) const
```

AST · строки 134–140

```
136 Если (Node.GetBlendSpace())
138   Вызывает HandleAnimReferenceCollection(Node.BlendSpace, AnimationAssets)
```

<a id="sym-997641"></a>

## UAnimGraphNode_BlendSpacePlayer::ReplaceReferredAnimations

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpacePlayer.cpp, строка 142 · function

```
void UAnimGraphNode_BlendSpacePlayer::ReplaceReferredAnimations(const TMap<UAnimationAsset *,UAnimationAsset * > & AnimAssetReplacementMap)
```

Передаёт управление HandleAnimReferenceReplacement с аргументами Node.BlendSpace, AnimAssetReplacementMap. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает HandleAnimReferenceReplacement(Node.BlendSpace, AnimAssetReplacementMap)
```

<a id="sym-997642"></a>

## UAnimGraphNode_BlendSpacePlayer::DoesSupportTimeForTransitionGetter

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpacePlayer.cpp, строка 147 · function

```
bool UAnimGraphNode_BlendSpacePlayer::DoesSupportTimeForTransitionGetter() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 147–150

```
149 Возвращает true
```

<a id="sym-997643"></a>

## UAnimGraphNode_BlendSpacePlayer::GetAnimationAsset

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpacePlayer.cpp, строка 152 · function

```
UAnimationAsset * UAnimGraphNode_BlendSpacePlayer::GetAnimationAsset() const
```

AST · строки 152–162

```
154 Объявляет — UBlendSpace* BlendSpace = Node.GetBlendSpace();
155 Объявляет — UEdGraphPin* BlendSpacePin = FindPin(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_BlendSpacePlayer, BlendSpace));
156 Если (BlendSpacePin != nullptr && BlendSpace == nullptr)
158   Записывает в BlendSpace значение Cast<UBlendSpace>(BlendSpacePin->DefaultObject)
161 Возвращает BlendSpace
```

<a id="sym-997644"></a>

## UAnimGraphNode_BlendSpacePlayer::GetTimePropertyName

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpacePlayer.cpp, строка 164 · function

```
const TCHAR * UAnimGraphNode_BlendSpacePlayer::GetTimePropertyName() const
```

Возвращает результат TEXT с аргументами "InternalTimeAccumulator". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает TEXT("InternalTimeAccumulator")
```

<a id="sym-997645"></a>

## UAnimGraphNode_BlendSpacePlayer::GetTimePropertyStruct

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpacePlayer.cpp, строка 169 · function

```
UScriptStruct * UAnimGraphNode_BlendSpacePlayer::GetTimePropertyStruct() const
```

Возвращает результат FAnimNode_BlendSpacePlayer::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает FAnimNode_BlendSpacePlayer::StaticStruct()
```

<a id="sym-997646"></a>

## UAnimGraphNode_BlendSpacePlayer::SupportsAssetClass

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpacePlayer.cpp, строка 174 · function

```
EAnimAssetHandlerType UAnimGraphNode_BlendSpacePlayer::SupportsAssetClass(const UClass * AssetClass) const
```

AST · строки 174–184

```
176 Если (AssetClass->IsChildOf(UBlendSpace::StaticClass()) && !IsAimOffsetBlendSpace(AssetClass))
178   Возвращает EAnimAssetHandlerType::PrimaryHandler
180 Иначе
182   Возвращает EAnimAssetHandlerType::NotSupported
```

<a id="sym-997647"></a>

## UAnimGraphNode_BlendSpaceSampleResult::GetNodeTitleColor

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceSampleResult.cpp, строка 14 · function

```
FLinearColor UAnimGraphNode_BlendSpaceSampleResult::GetNodeTitleColor() const
```

AST · строки 14–17

```
16 Возвращает GetDefault<UGraphEditorSettings>()->ResultNodeTitleColor
```

<a id="sym-997648"></a>

## UAnimGraphNode_BlendSpaceSampleResult::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceSampleResult.cpp, строка 19 · function

```
FText UAnimGraphNode_BlendSpaceSampleResult::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNodeStateResult_Title", "Output Animation Pose". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает LOCTEXT("AnimGraphNodeStateResult_Title", "Output Animation Pose")
```

<a id="sym-997649"></a>

## UAnimGraphNode_BlendSpaceSampleResult::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceSampleResult.cpp, строка 24 · function

```
FText UAnimGraphNode_BlendSpaceSampleResult::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNodeStateResult_Tooltip", "This is the output of this animation state". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает LOCTEXT("AnimGraphNodeStateResult_Tooltip", "This is the output of this animation state")
```

<a id="sym-997650"></a>

## UAnimGraphNode_BlendSpaceSampleResult::GetMenuActions

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceSampleResult.cpp, строка 29 · function

```
void UAnimGraphNode_BlendSpaceSampleResult::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 29–32

```
30 Пустое тело функции.
```

<a id="sym-997651"></a>

## UAnimGraphNode_BlendSpaceSampleResult::GetInputLinkAttributes

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceSampleResult.cpp, строка 34 · function

```
void UAnimGraphNode_BlendSpaceSampleResult::GetInputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

AST · строки 34–44

```
36 Объявляет — UAnimationBlendSpaceSampleGraph* SampleGraph = CastChecked<UAnimationBlendSpaceSampleGraph>(GetGraph());
37 Объявляет — UBlendSpaceGraph* BlendSpaceGraph = CastChecked<UBlendSpaceGraph>(SampleGraph->GetOuter());
38 Объявляет — UAnimGraphNode_BlendSpaceGraphBase* BlendSpaceGraphNode = CastChecked<UAnimGraphNode_BlendSpaceGraphBase>(BlendSpaceGraph->GetOuter());
40 Если (BlendSpaceGraphNode->GetSyncGroupName() != NAME_None)
42   Вызывает OutAttributes.Add(UE::Anim::FAnimSync::Attribute)
```

<a id="sym-997652"></a>

## UAnimGraphNode_BlendSpaceSampleResult::GetProxyNodeForAttributes

Source/Editor/AnimGraph/Private/AnimGraphNode_BlendSpaceSampleResult.cpp, строка 46 · function

```
UAnimGraphNode_Base * UAnimGraphNode_BlendSpaceSampleResult::GetProxyNodeForAttributes() const
```

AST · строки 46–52

```
48 Объявляет — UAnimationBlendSpaceSampleGraph* SampleGraph = CastChecked<UAnimationBlendSpaceSampleGraph>(GetGraph());
49 Объявляет — UBlendSpaceGraph* BlendSpaceGraph = CastChecked<UBlendSpaceGraph>(SampleGraph->GetOuter());
50 Объявляет — UAnimGraphNode_BlendSpaceGraphBase* BlendSpaceGraphNode = CastChecked<UAnimGraphNode_BlendSpaceGraphBase>(BlendSpaceGraph->GetOuter());
51 Возвращает BlendSpaceGraphNode
```

<a id="sym-997653"></a>

## UAnimGraphNode_BoneDrivenController::UAnimGraphNode_BoneDrivenController

Source/Editor/AnimGraph/Private/AnimGraphNode_BoneDrivenController.cpp, строка 19 · function

```
UAnimGraphNode_BoneDrivenController::UAnimGraphNode_BoneDrivenController(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–23

```
20 Инициализирует — :Super(ObjectInitializer)
21 Пустое тело функции.
```

<a id="sym-997654"></a>

## UAnimGraphNode_BoneDrivenController::Serialize

Source/Editor/AnimGraph/Private/AnimGraphNode_BoneDrivenController.cpp, строка 25 · function

```
void UAnimGraphNode_BoneDrivenController::Serialize(FArchive & Ar)
```

AST · строки 25–53

```
27 Вызывает Super::Serialize(Ar)
29 Вызывает Ar.UsingCustomVersion(FAnimationCustomVersion::GUID)
31 Объявляет — const int32 AnimVersion = Ar.CustomVer(FAnimationCustomVersion::GUID);
33 Если (AnimVersion < FAnimationCustomVersion::BoneDrivenControllerRemapping)
35   Если (AnimVersion < FAnimationCustomVersion::BoneDrivenControllerMatchingMaya)
38     Вызывает Node.ConvertTargetComponentToBits()
41     Если (Node.bUseRange && !FMath::IsNearlyZero(Node.Multiplier))
45       Обновляет Node.RangeMin операцией /= с Node.Multiplier
46       Обновляет Node.RangeMax операцией /= с Node.Multiplier
50   Записывает в Node.RemappedMin значение Node.RangeMin
51   Записывает в Node.RemappedMax значение Node.RangeMax
```

<a id="sym-997655"></a>

## UAnimGraphNode_BoneDrivenController::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_BoneDrivenController.cpp, строка 55 · function

```
FText UAnimGraphNode_BoneDrivenController::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "UAnimGraphNode_BoneDrivenController_ToolTip", "Drives the transform of a bone or morph target using the transform of another bone". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает LOCTEXT("UAnimGraphNode_BoneDrivenController_ToolTip", "Drives the transform of a bone or morph target using the transform of another bone")
```

<a id="sym-997656"></a>

## UAnimGraphNode_BoneDrivenController::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_BoneDrivenController.cpp, строка 60 · function

```
FText UAnimGraphNode_BoneDrivenController::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 60–156

```
62 Если ((Node.SourceBone.BoneName == NAME_None) && (Node.TargetBone.BoneName == NAME_None) && ((TitleType == ENodeTitleType::ListView) || (TitleType == ENodeTitleType::MenuTitle)))
64   Возвращает GetControllerDescription()
66 Иначе
69   Объявляет — FText FinalSourceExpression;
71   Объявляет — FFormatNamedArguments SourceArgs;
72   Вызывает SourceArgs.Add(TEXT("SourceBone"), FText::FromName(Node.SourceBone.BoneName))
73   Вызывает SourceArgs.Add(TEXT("SourceComponent"), ComponentTypeToText(Node.SourceComponent))
75   Если (Node.DrivingCurve != nullptr)
77     Записывает в FinalSourceExpression значение LOCTEXT("BoneDrivenByCurve", "curve({SourceBone}.{SourceComponent})")
79   Иначе
81     Если (Node.bUseRange)
83       Если (Node.Multiplier == 1.0f)
85         Записывает в FinalSourceExpression значение LOCTEXT("WithRangeBoneMultiplierIs1", "remap({SourceBone}.{SourceComponent})")
87       Иначе
89         Вызывает SourceArgs.Add(TEXT("Multiplier"), FText::AsNumber(Node.Multiplier))
90         Записывает в FinalSourceExpression значение LOCTEXT("WithRangeNonUnityMultiplier", "remap({SourceBone}.{SourceComponent}) * {Multiplier}")
93     Иначе
95       Если (Node.Multiplier == 1.0f)
97         Записывает в FinalSourceExpression значение LOCTEXT("BoneMultiplierIs1", "{SourceBone}.{SourceComponent}")
99       Иначе
101         Вызывает SourceArgs.Add(TEXT("Multiplier"), FText::AsNumber(Node.Multiplier))
102         Записывает в FinalSourceExpression значение LOCTEXT("NonUnityMultiplier", "{SourceBone}.{SourceComponent} * {Multiplier}")
107   Записывает в FinalSourceExpression значение FText::Format(FinalSourceExpression, SourceArgs)
110   Объявляет — FFormatNamedArguments Args;
111   Вызывает Args.Add(TEXT("ControllerDesc"), GetControllerDescription())
113   Вызывает Args.Add(TEXT("ParameterName"), FText::FromName(Node.ParameterName))
115   Вызывает Args.Add(TEXT("TargetBone"), FText::FromName(Node.TargetBone.BoneName))
118   Объявляет — int32 NumComponents = 0;
119   Объявляет — EComponentType::Type TargetComponent = EComponentType::None;
121   Операция — #define UE_CHECK_TARGET_COMPONENT(ComponentProperty, ComponentChoice) if (ComponentProperty) { ++NumComponents; TargetComponent = ComponentChoice; }
122   Вызывает UE_CHECK_TARGET_COMPONENT(Node.bAffectTargetTranslationX, EComponentType::TranslationX)
123   Вызывает UE_CHECK_TARGET_COMPONENT(Node.bAffectTargetTranslationY, EComponentType::TranslationY)
124   Вызывает UE_CHECK_TARGET_COMPONENT(Node.bAffectTargetTranslationZ, EComponentType::TranslationZ)
125   Вызывает UE_CHECK_TARGET_COMPONENT(Node.bAffectTargetRotationX, EComponentType::RotationX)
126   Вызывает UE_CHECK_TARGET_COMPONENT(Node.bAffectTargetRotationY, EComponentType::RotationY)
127   Вызывает UE_CHECK_TARGET_COMPONENT(Node.bAffectTargetRotationZ, EComponentType::RotationZ)
128   Вызывает UE_CHECK_TARGET_COMPONENT(Node.bAffectTargetScaleX, EComponentType::ScaleX)
129   Вызывает UE_CHECK_TARGET_COMPONENT(Node.bAffectTargetScaleY, EComponentType::ScaleY)
130   Вызывает UE_CHECK_TARGET_COMPONENT(Node.bAffectTargetScaleZ, EComponentType::ScaleZ)
131   Вызывает Args.Add(TEXT("TargetComponents"), (NumComponents <= 1) ? ComponentTypeToText(TargetComponent) : LOCTEXT("MultipleTargetComponents", "multiple"))
133   Если ((TitleType == ENodeTitleType::ListView) || (TitleType == ENodeTitleType::MenuTitle))
135     Вызывает Args.Add(TEXT("Delim"), FText::FromString(TEXT(" - ")))
137   Иначе
139     Вызывает Args.Add(TEXT("Delim"), FText::FromString(TEXT("\n")))
142   Вызывает Args.Add(TEXT("SourceExpression"), FinalSourceExpression)
144   Объявляет — FText FormattedText;
145   Если (Node.DestinationMode == EDrivenDestinationMode::Bone)
147     Записывает в FormattedText значение FText::Format(LOCTEXT("AnimGraphNode_BoneDrivenController_Title_Bone", "{TargetBone}.{TargetComponents} = {SourceExpression}{Delim}{ControllerDesc}"), Args)
149   Иначе
149     Если ( Node.DestinationMode == EDrivenDestinationMode::MorphTarget || Node.DestinationMode == EDrivenDestinationMode::MaterialParameter)
151       Записывает в FormattedText значение FText::Format(LOCTEXT("AnimGraphNode_BoneDrivenController_Title_Curve", "{ParameterName} = {SourceExpression}{Delim}{ControllerDesc}"), Args)
154   Возвращает FormattedText
```

<a id="sym-997657"></a>

## UAnimGraphNode_BoneDrivenController::GetControllerDescription

Source/Editor/AnimGraph/Private/AnimGraphNode_BoneDrivenController.cpp, строка 158 · function

```
FText UAnimGraphNode_BoneDrivenController::GetControllerDescription() const
```

Возвращает результат LOCTEXT с аргументами "BoneDrivenController", "Bone Driven Controller". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает LOCTEXT("BoneDrivenController", "Bone Driven Controller")
```

<a id="sym-997658"></a>

## UAnimGraphNode_BoneDrivenController::Draw

Source/Editor/AnimGraph/Private/AnimGraphNode_BoneDrivenController.cpp, строка 163 · function

```
void UAnimGraphNode_BoneDrivenController::Draw(FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * SkelMeshComp) const
```

AST · строки 163–192

```
165 Объявляет — static const float ArrowHeadWidth = 5.0f;
166 Объявляет — static const float ArrowHeadHeight = 8.0f;
168 Объявляет — const int32 SourceIdx = SkelMeshComp->GetBoneIndex(Node.SourceBone.BoneName);
169 Объявляет — const int32 TargetIdx = SkelMeshComp->GetBoneIndex(Node.TargetBone.BoneName);
171 Если ((SourceIdx != INDEX_NONE) && (TargetIdx != INDEX_NONE))
173   Объявляет — const FTransform SourceTM = SkelMeshComp->GetComponentSpaceTransforms()[SourceIdx] * SkelMeshComp->GetComponentTransform();
174   Объявляет — const FTransform TargetTM = SkelMeshComp->GetComponentSpaceTransforms()[TargetIdx] * SkelMeshComp->GetComponentTransform();
176   Вызывает PDI->DrawLine(TargetTM.GetLocation(), SourceTM.GetLocation(), FLinearColor(0.0f, 0.0f, 1.0f), SDPG_Foreground, 0.5f)
178   Объявляет — const FVector ToTarget = TargetTM.GetTranslation() - SourceTM.GetTranslation();
179   Объявляет — const FVector UnitToTarget = ToTarget.GetSafeNormal();
180   Объявляет — FVector Midpoint = SourceTM.GetTranslation() + 0.5f * ToTarget + 0.5f * UnitToTarget * ArrowHeadHeight;
182   Объявляет — FVector YAxis;
183   Объявляет — FVector ZAxis;
184   Вызывает UnitToTarget.FindBestAxisVectors(YAxis, ZAxis)
185   Объявляет — const FMatrix ArrowMatrix(UnitToTarget, YAxis, ZAxis, Midpoint);
187   Вызывает DrawConnectedArrow(PDI, ArrowMatrix, FLinearColor(0.0f, 1.0f, 0.0), ArrowHeadHeight, ArrowHeadWidth, SDPG_Foreground)
189   Вызывает PDI->DrawPoint(SourceTM.GetTranslation(), FLinearColor(0.8f, 0.8f, 0.2f), 5.0f, SDPG_Foreground)
190   Вызывает PDI->DrawPoint(SourceTM.GetTranslation() + ToTarget, FLinearColor(0.8f, 0.8f, 0.2f), 5.0f, SDPG_Foreground)
```

<a id="sym-997659"></a>

## UAnimGraphNode_BoneDrivenController::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_BoneDrivenController.cpp, строка 194 · function

```
void UAnimGraphNode_BoneDrivenController::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

AST · строки 194–224

```
196 Если (ForSkeleton->GetReferenceSkeleton().FindBoneIndex(Node.SourceBone.BoneName) == INDEX_NONE)
198   Вызывает MessageLog.Warning(*LOCTEXT("DriverJoint_NoSourceBone", "@@ - You must pick a source bone as the Driver joint").ToString(), this)
201 Если (Node.SourceComponent == EComponentType::None)
203   Вызывает MessageLog.Warning(*LOCTEXT("DriverJoint_NoSourceComponent", "@@ - You must pick a source component on the Driver joint").ToString(), this)
206 Если (Node.DestinationMode == EDrivenDestinationMode::Bone)
208   Если (ForSkeleton->GetReferenceSkeleton().FindBoneIndex(Node.TargetBone.BoneName) == INDEX_NONE)
210     Вызывает MessageLog.Warning(*LOCTEXT("DriverJoint_NoTargetBone", "@@ - You must pick a target bone as the Driven joint").ToString(), this)
213   Объявляет — const bool bAffectsTranslation = Node.bAffectTargetTranslationX || Node.bAffectTargetTranslationY || Node.bAffectTargetTranslationZ;
214   Объявляет — const bool bAffectsRotation = Node.bAffectTargetRotationX || Node.bAffectTargetRotationY || Node.bAffectTargetRotationZ;
215   Объявляет — const bool bAffectsScale = Node.bAffectTargetScaleX || Node.bAffectTargetScaleY || Node.bAffectTargetScaleZ;
217   Если (!bAffectsTranslation && !bAffectsRotation && !bAffectsScale)
219     Вызывает MessageLog.Warning(*LOCTEXT("DriverJoint_NoTargetComponent", "@@ - You must pick one or more target components on the Driven joint").ToString(), this)
223 Вызывает Super::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
```

<a id="sym-997660"></a>

## UAnimGraphNode_BoneDrivenController::AddTripletPropertyRow

Source/Editor/AnimGraph/Private/AnimGraphNode_BoneDrivenController.cpp, строка 227 · function

```
void UAnimGraphNode_BoneDrivenController::AddTripletPropertyRow(const FText & Name,const FText & Tooltip,IDetailCategoryBuilder & Category,TSharedRef<IPropertyHandle> PropertyHandle,const FName XPropertyName,const FName YPropertyName,const FName ZPropertyName,TAttribute<EVisibility> VisibilityAttribute)
```

AST · строки 227–303

```
229 Объявляет — const float XYZPadding = 5.0f;
231 Объявляет — TSharedPtr<IPropertyHandle> XProperty = PropertyHandle->GetChildHandle(XPropertyName);
232 Вызывает Category.GetParentLayout().HideProperty(XProperty)
234 Объявляет — TSharedPtr<IPropertyHandle> YProperty = PropertyHandle->GetChildHandle(YPropertyName);
235 Вызывает Category.GetParentLayout().HideProperty(YProperty)
237 Объявляет — TSharedPtr<IPropertyHandle> ZProperty = PropertyHandle->GetChildHandle(ZPropertyName);
238 Вызывает Category.GetParentLayout().HideProperty(ZProperty)
240 Операция — Category.AddCustomRow(Name) .Visibility(VisibilityAttribute) .NameContent() [ SNew(STextBlock) .Text(Name) .ToolTipText(Tooltip) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.f, 0.f, XYZPadding, 0.f) .AutoWidth() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ XProperty->CreatePropertyNameWidget() ] + SHorizontalBox::Slot() .AutoWidth() [ XProperty->CreatePropertyValueWidget() ] ] + SHorizontalBox::Slot() .Padding(0.f, 0.f, XYZPadding, 0.f) .AutoWidth() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ YProperty->CreatePropertyNameWidget() ] + SHorizontalBox::Slot() .AutoWidth() [ YProperty->CreatePropertyValueWidget() ] ] + SHorizontalBox::Slot() .Padding(0.f, 0.f, XYZPadding, 0.f) .AutoWidth() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ ZProperty->CreatePropertyNameWidget() ] + SHorizontalBox::Slot() .AutoWidth() [ ZProperty->CreatePropertyValueWidget() ] ] ]
```

<a id="sym-997661"></a>

## UAnimGraphNode_BoneDrivenController::AddRangePropertyRow

Source/Editor/AnimGraph/Private/AnimGraphNode_BoneDrivenController.cpp, строка 305 · function

```
void UAnimGraphNode_BoneDrivenController::AddRangePropertyRow(const FText & Name,const FText & Tooltip,IDetailCategoryBuilder & Category,TSharedRef<IPropertyHandle> PropertyHandle,const FName MinPropertyName,const FName MaxPropertyName,TAttribute<EVisibility> VisibilityAttribute)
```

AST · строки 305–354

```
307 Объявляет — const float MiddlePadding = 4.0f;
309 Объявляет — TSharedPtr<IPropertyHandle> MinProperty = PropertyHandle->GetChildHandle(MinPropertyName);
310 Вызывает Category.GetParentLayout().HideProperty(MinProperty)
312 Объявляет — TSharedPtr<IPropertyHandle> MaxProperty = PropertyHandle->GetChildHandle(MaxPropertyName);
313 Вызывает Category.GetParentLayout().HideProperty(MaxProperty)
315 Операция — Category.AddCustomRow(Name) .Visibility(VisibilityAttribute) .NameContent() [ SNew(STextBlock) .Text(Name) .ToolTipText(Tooltip) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MinDesiredWidth(100.0f * 2.0f) .MaxDesiredWidth(100.0f * 2.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1) .Padding(0.0f, 0.0f, MiddlePadding, 0.0f) .VAlign(VAlign_Center) [ MinProperty->CreatePropertyValueWidget() ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("MinMaxSpacer", "..")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] +SHorizontalBox::Slot() .FillWidth(1) .Padding(MiddlePadding, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ MaxProperty->CreatePropertyValueWidget() ] ]
```

<a id="sym-997662"></a>

## UAnimGraphNode_BoneDrivenController::CustomizeDetails

Source/Editor/AnimGraph/Private/AnimGraphNode_BoneDrivenController.cpp, строка 356 · function

```
void UAnimGraphNode_BoneDrivenController::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 356–460

```
358 Вызывает Super::CustomizeDetails(DetailBuilder)
360 Объявляет — TSharedRef<IPropertyHandle> NodeHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UAnimGraphNode_BoneDrivenController, Node), GetClass());
363 Если (!NodeHandle->IsValidHandle())
365   Завершает вызов без значения
368 Объявляет — TAttribute<EVisibility> NotUsingCurveVisibility = TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateStatic(&UAnimGraphNode_BoneDrivenController::AreNonCurveMappingValuesVisible, &DetailBuilder));
369 Объявляет — TAttribute<EVisibility> MapRangeVisiblity = TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateStatic(&UAnimGraphNode_BoneDrivenController::AreRemappingValuesVisible, &DetailBuilder));
372 Объявляет — IDetailCategoryBuilder& SourceCategory = DetailBuilder.EditCategory(TEXT("Source (Driver)"));
375 Объявляет — IDetailCategoryBuilder& MappingCategory = DetailBuilder.EditCategory(TEXT("Mapping"));
376 Вызывает MappingCategory.AddProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_BoneDrivenController, DrivingCurve)))
378 Вызывает MappingCategory.AddProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_BoneDrivenController, bUseRange))).Visibility(NotUsingCurveVisibility)
380 Вызывает AddRangePropertyRow( /*Name=*/ LOCTEXT("InputRangeLabel", "Source Range"), /*Tooltip=*/ LOCTEXT("InputRangeTooltip", "The range (relative to the reference pose) over which to limit the effect of the input component on the output component"), /*Category=*/ MappingCategory, /*PropertyHandle=*/ NodeHandle, /*X=*/ GET_MEMBER_NAME_CHECKED(FAnimNode_BoneDrivenController, RangeMin), /*Y=*/ GET_MEMBER_NAME_CHECKED(FAnimNode_BoneDrivenController, RangeMax), MapRangeVisiblity)
388 Вызывает AddRangePropertyRow( /*Name=*/ LOCTEXT("MappedRangeLabel", "Mapped Range"), /*Tooltip=*/ LOCTEXT("MappedRangeTooltip", "The range of mapped values that correspond to the input range"), /*Category=*/ MappingCategory, /*PropertyHandle=*/ NodeHandle, /*X=*/ GET_MEMBER_NAME_CHECKED(FAnimNode_BoneDrivenController, RemappedMin), /*Y=*/ GET_MEMBER_NAME_CHECKED(FAnimNode_BoneDrivenController, RemappedMax), MapRangeVisiblity)
397 Вызывает MappingCategory.AddProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_BoneDrivenController, Multiplier))).Visibility(NotUsingCurveVisibility)
400 Объявляет — TAttribute<EVisibility> BoneTargetVisibility = TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateStatic(&UAnimGraphNode_BoneDrivenController::AreTargetBonePropertiesVisible, &DetailBuilder));
401 Объявляет — TAttribute<EVisibility> CurveTargetVisibility = TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateStatic(&UAnimGraphNode_BoneDrivenController::AreTargetCurvePropertiesVisible, &DetailBuilder));
404 Объявляет — IDetailCategoryBuilder& TargetCategory = DetailBuilder.EditCategory(TEXT("Destination (Driven)"));
406 Вызывает TargetCategory.AddProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_BoneDrivenController, DestinationMode)))
408 Вызывает TargetCategory.AddProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_BoneDrivenController, ParameterName))).Visibility(CurveTargetVisibility)
411 Вызывает TargetCategory.AddProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_BoneDrivenController, TargetBone))).Visibility(BoneTargetVisibility)
413 Объявляет — const FText TargetBoneSpaceName = LOCTEXT("TargetComponentSpace", "Target Component Space");
414 Вызывает TargetCategory.AddCustomRow(TargetBoneSpaceName) .NameContent() [ SNew(STextBlock) .Text(TargetBoneSpaceName) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(STextBlock) .Text(LOCTEXT("TargetComponentSpaceIsAlwaysParentBoneSpace", "Parent Bone Space")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .Visibility(BoneTargetVisibility)
429 Вызывает AddTripletPropertyRow( /*Name=*/ LOCTEXT("DrivenTranslationLabel", "Translation"), /*Tooltip=*/ LOCTEXT("DrivenTranslationTooltip", "Should the source bone drive one or more translation components of the target bone?"), /*Category=*/ TargetCategory, /*PropertyHandle=*/ NodeHandle, /*X=*/ GET_MEMBER_NAME_CHECKED(FAnimNode_BoneDrivenController, bAffectTargetTranslationX), /*Y=*/ GET_MEMBER_NAME_CHECKED(FAnimNode_BoneDrivenController, bAffectTargetTranslationY), /*Z=*/ GET_MEMBER_NAME_CHECKED(FAnimNode_BoneDrivenController, bAffectTargetTranslationZ), BoneTargetVisibility)
439 Вызывает AddTripletPropertyRow( /*Name=*/ LOCTEXT("DrivenRotationLabel", "Rotation"), /*Tooltip=*/ LOCTEXT("DrivenRotationTooltip", "Should the source bone drive one or more rotation components of the target bone?"), /*Category=*/ TargetCategory, /*PropertyHandle=*/ NodeHandle, /*X=*/ GET_MEMBER_NAME_CHECKED(FAnimNode_BoneDrivenController, bAffectTargetRotationX), /*Y=*/ GET_MEMBER_NAME_CHECKED(FAnimNode_BoneDrivenController, bAffectTargetRotationY), /*Z=*/ GET_MEMBER_NAME_CHECKED(FAnimNode_BoneDrivenController, bAffectTargetRotationZ), BoneTargetVisibility)
449 Вызывает AddTripletPropertyRow( /*Name=*/ LOCTEXT("DrivenScaleLabel", "Scale"), /*Tooltip=*/ LOCTEXT("DrivenScaleTooltip", "Should the source bone drive one or more scale components of the target bone?"), /*Category=*/ TargetCategory, /*PropertyHandle=*/ NodeHandle, /*X=*/ GET_MEMBER_NAME_CHECKED(FAnimNode_BoneDrivenController, bAffectTargetScaleX), /*Y=*/ GET_MEMBER_NAME_CHECKED(FAnimNode_BoneDrivenController, bAffectTargetScaleY), /*Z=*/ GET_MEMBER_NAME_CHECKED(FAnimNode_BoneDrivenController, bAffectTargetScaleZ), BoneTargetVisibility)
459 Вызывает TargetCategory.AddProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_BoneDrivenController, ModificationMode))).Visibility(BoneTargetVisibility)
```

<a id="sym-997663"></a>

## UAnimGraphNode_BoneDrivenController::ComponentTypeToText

Source/Editor/AnimGraph/Private/AnimGraphNode_BoneDrivenController.cpp, строка 462 · function

```
FText UAnimGraphNode_BoneDrivenController::ComponentTypeToText(EComponentType::Type Component)
```

AST · строки 462–489

```
464 Выбор ветви — switch (Component)
466   Ветка EComponentType::TranslationX
467     Возвращает LOCTEXT("ComponentType_TranslationX", "translateX")
468   Ветка EComponentType::TranslationY
469     Возвращает LOCTEXT("ComponentType_TranslationY", "translateY")
470   Ветка EComponentType::TranslationZ
471     Возвращает LOCTEXT("ComponentType_TranslationZ", "translateZ")
472   Ветка EComponentType::RotationX
473     Возвращает LOCTEXT("ComponentType_RotationX", "rotateX")
474   Ветка EComponentType::RotationY
475     Возвращает LOCTEXT("ComponentType_RotationY", "rotateY")
476   Ветка EComponentType::RotationZ
477     Возвращает LOCTEXT("ComponentType_RotationZ", "rotateZ")
478   Ветка EComponentType::Scale
479     Возвращает LOCTEXT("ComponentType_ScaleMax", "scaleMax")
480   Ветка EComponentType::ScaleX
481     Возвращает LOCTEXT("ComponentType_ScaleX", "scaleX")
482   Ветка EComponentType::ScaleY
483     Возвращает LOCTEXT("ComponentType_ScaleY", "scaleY")
484   Ветка EComponentType::ScaleZ
485     Возвращает LOCTEXT("ComponentType_ScaleZ", "scaleZ")
486   Ветка default
487     Возвращает LOCTEXT("ComponentType_None", "(none)")
```

<a id="sym-997664"></a>

## UAnimGraphNode_BoneDrivenController::AreNonCurveMappingValuesVisible

Source/Editor/AnimGraph/Private/AnimGraphNode_BoneDrivenController.cpp, строка 491 · function

```
EVisibility UAnimGraphNode_BoneDrivenController::AreNonCurveMappingValuesVisible(IDetailLayoutBuilder * DetailLayoutBuilder)
```

AST · строки 491–506

```
493 Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjectsList = DetailLayoutBuilder->GetSelectedObjects();
494 Перебор — for(TWeakObjectPtr<UObject> Object : SelectedObjectsList)
496   Если (UAnimGraphNode_BoneDrivenController* BoneDrivenController = Cast<UAnimGraphNode_BoneDrivenController>(Object.Get()))
498     Если (BoneDrivenController->Node.DrivingCurve == nullptr)
500       Возвращает EVisibility::Visible
505 Возвращает EVisibility::Collapsed
```

<a id="sym-997665"></a>

## UAnimGraphNode_BoneDrivenController::AreRemappingValuesVisible

Source/Editor/AnimGraph/Private/AnimGraphNode_BoneDrivenController.cpp, строка 508 · function

```
EVisibility UAnimGraphNode_BoneDrivenController::AreRemappingValuesVisible(IDetailLayoutBuilder * DetailLayoutBuilder)
```

AST · строки 508–523

```
510 Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjectsList = DetailLayoutBuilder->GetSelectedObjects();
511 Перебор — for(TWeakObjectPtr<UObject> Object : SelectedObjectsList)
513   Если (UAnimGraphNode_BoneDrivenController* BoneDrivenController = Cast<UAnimGraphNode_BoneDrivenController>(Object.Get()))
515     Если ((BoneDrivenController->Node.DrivingCurve == nullptr) && BoneDrivenController->Node.bUseRange)
517       Возвращает EVisibility::Visible
522 Возвращает EVisibility::Collapsed
```

<a id="sym-997666"></a>

## UAnimGraphNode_BoneDrivenController::AreTargetBonePropertiesVisible

Source/Editor/AnimGraph/Private/AnimGraphNode_BoneDrivenController.cpp, строка 525 · function

```
EVisibility UAnimGraphNode_BoneDrivenController::AreTargetBonePropertiesVisible(IDetailLayoutBuilder * DetailLayoutBuilder)
```

AST · строки 525–540

```
527 Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjectsList = DetailLayoutBuilder->GetSelectedObjects();
528 Перебор — for(TWeakObjectPtr<UObject> Object : SelectedObjectsList)
530   Если (UAnimGraphNode_BoneDrivenController* BoneDrivenController = Cast<UAnimGraphNode_BoneDrivenController>(Object.Get()))
532     Если (BoneDrivenController->Node.DestinationMode == EDrivenDestinationMode::Bone)
534       Возвращает EVisibility::Visible
539 Возвращает EVisibility::Collapsed
```

<a id="sym-997667"></a>

## UAnimGraphNode_BoneDrivenController::AreTargetCurvePropertiesVisible

Source/Editor/AnimGraph/Private/AnimGraphNode_BoneDrivenController.cpp, строка 542 · function

```
EVisibility UAnimGraphNode_BoneDrivenController::AreTargetCurvePropertiesVisible(IDetailLayoutBuilder * DetailLayoutBuilder)
```

AST · строки 542–557

```
544 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjectsList = DetailLayoutBuilder->GetSelectedObjects();
545 Перебор — for(TWeakObjectPtr<UObject> Object : SelectedObjectsList)
547   Если (UAnimGraphNode_BoneDrivenController* BoneDrivenController = Cast<UAnimGraphNode_BoneDrivenController>(Object.Get()))
549     Если (BoneDrivenController->Node.DestinationMode == EDrivenDestinationMode::MorphTarget || BoneDrivenController->Node.DestinationMode == EDrivenDestinationMode::MaterialParameter)
551       Возвращает EVisibility::Visible
556 Возвращает EVisibility::Collapsed
```

<a id="sym-997668"></a>

## UAnimGraphNode_CCDIK::UAnimGraphNode_CCDIK

Source/Editor/AnimGraph/Private/AnimGraphNode_CCDIK.cpp, строка 14 · function

```
UAnimGraphNode_CCDIK::UAnimGraphNode_CCDIK(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–17

```
15 Инициализирует — : Super(ObjectInitializer)
16 Пустое тело функции.
```

<a id="sym-997669"></a>

## UAnimGraphNode_CCDIK::GetControllerDescription

Source/Editor/AnimGraph/Private/AnimGraphNode_CCDIK.cpp, строка 19 · function

```
FText UAnimGraphNode_CCDIK::GetControllerDescription() const
```

Возвращает результат LOCTEXT с аргументами "CCDIK", "CCDIK". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает LOCTEXT("CCDIK", "CCDIK")
```

<a id="sym-997670"></a>

## UAnimGraphNode_CCDIK::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_CCDIK.cpp, строка 24 · function

```
FText UAnimGraphNode_CCDIK::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 24–50

```
26 Если ((TitleType == ENodeTitleType::ListView || TitleType == ENodeTitleType::MenuTitle))
28   Возвращает GetControllerDescription()
32 Иначе
34   Объявляет — FFormatNamedArguments Args;
35   Вызывает Args.Add(TEXT("ControllerDescription"), GetControllerDescription())
36   Вызывает Args.Add(TEXT("RootBoneName"), FText::FromName(Node.RootBone.BoneName))
37   Вызывает Args.Add(TEXT("TipBoneName"), FText::FromName(Node.TipBone.BoneName))
40   Если (TitleType == ENodeTitleType::ListView || TitleType == ENodeTitleType::MenuTitle)
42     Вызывает CachedNodeTitles.SetCachedTitle(TitleType, FText::Format(LOCTEXT("AnimGraphNode_CCDIKBone_ListTitle", "{ControllerDescription} - Root: {RootBoneName}, Tip: {TipBoneName} "), Args), this)
44   Иначе
46     Вызывает CachedNodeTitles.SetCachedTitle(TitleType, FText::Format(LOCTEXT("AnimGraphNode_CCDIKBone_Title", "{ControllerDescription}\nRoot: {RootBoneName} - Tip: {TipBoneName} "), Args), this)
49 Возвращает CachedNodeTitles[TitleType]
```

<a id="sym-997671"></a>

## UAnimGraphNode_CCDIK::CopyNodeDataToPreviewNode

Source/Editor/AnimGraph/Private/AnimGraphNode_CCDIK.cpp, строка 52 · function

```
void UAnimGraphNode_CCDIK::CopyNodeDataToPreviewNode(FAnimNode_Base * InPreviewNode)
```

AST · строки 52–58

```
54 Объявляет — FAnimNode_CCDIK* CCDIK = static_cast<FAnimNode_CCDIK*>(InPreviewNode);
57 Записывает в CCDIK->EffectorLocation значение Node.EffectorLocation
```

<a id="sym-997672"></a>

## UAnimGraphNode_CCDIK::GetEditorMode

Source/Editor/AnimGraph/Private/AnimGraphNode_CCDIK.cpp, строка 60 · function

```
FEditorModeID UAnimGraphNode_CCDIK::GetEditorMode() const
```

AST · строки 60–63

```
62 Возвращает AnimNodeEditModes::CCDIK
```

<a id="sym-997673"></a>

## UAnimGraphNode_CCDIK::PostEditChangeProperty

Source/Editor/AnimGraph/Private/AnimGraphNode_CCDIK.cpp, строка 65 · function

```
void UAnimGraphNode_CCDIK::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 65–101

```
67 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
69 Объявляет — FName PropertyName = (PropertyChangedEvent.Property != NULL) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
70 Если (PropertyName == GET_MEMBER_NAME_CHECKED(FBoneReference, BoneName))
72   Объявляет — USkeleton* Skeleton = GetAnimBlueprint()->TargetSkeleton;
73   Если (Node.TipBone.BoneName != NAME_None && Node.RootBone.BoneName != NAME_None)
75     Объявляет — const FReferenceSkeleton& RefSkeleton = Skeleton->GetReferenceSkeleton();
76     Объявляет — const int32 TipBoneIndex = RefSkeleton.FindBoneIndex(Node.TipBone.BoneName);
77     Объявляет — const int32 RootBoneIndex = RefSkeleton.FindBoneIndex(Node.RootBone.BoneName);
79     Если (TipBoneIndex != INDEX_NONE && RootBoneIndex != INDEX_NONE)
81       Объявляет — const int32 Depth = RefSkeleton.GetDepthBetweenBones(TipBoneIndex, RootBoneIndex);
82       Если (Depth >= 0)
84         Вызывает Node.ResizeRotationLimitPerJoints(Depth + 1)
86       Иначе
88         Вызывает Node.ResizeRotationLimitPerJoints(0)
91     Иначе
93       Вызывает Node.ResizeRotationLimitPerJoints(0)
96   Иначе
98     Вызывает Node.ResizeRotationLimitPerJoints(0)
```

<a id="sym-997674"></a>

## UAnimGraphNode_CallFunction::PostLoad

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.cpp, строка 24 · function

```
void UAnimGraphNode_CallFunction::PostLoad()
```

AST · строки 24–29

```
26 Вызывает Super::PostLoad()
28 Вызывает BindDelegates()
```

<a id="sym-997675"></a>

## UAnimGraphNode_CallFunction::GetNodeTitleColor

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.cpp, строка 31 · function

```
FLinearColor UAnimGraphNode_CallFunction::GetNodeTitleColor() const
```

AST · строки 31–34

```
33 Возвращает CallFunctionPrototype ? CallFunctionPrototype->GetNodeTitleColor() : Super::GetNodeTitleColor()
```

<a id="sym-997676"></a>

## UAnimGraphNode_CallFunction::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.cpp, строка 36 · function

```
FText UAnimGraphNode_CallFunction::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 36–69

```
38 Объявляет — FText FunctionName;
39 Объявляет — UFunction* Function = CallFunctionPrototype ? CallFunctionPrototype->GetTargetFunction() : nullptr;
40 Если (Function)
42   Записывает в FunctionName значение ObjectTools::GetUserFacingFunctionName(Function)
44 Иначе
44   Если (CallFunctionPrototype)
46     Записывает в FunctionName значение FText::FromName(CallFunctionPrototype->FunctionReference.GetMemberName())
47     Если ((GEditor != nullptr) && (GetDefault<UEditorStyleSettings>()->bShowFriendlyNames))
49       Записывает в FunctionName значение FText::FromString(FName::NameToDisplayString(FunctionName.ToString(), false))
52   Иначе
54     Записывает в FunctionName значение LOCTEXT("Function", "Function")
57 Если (TitleType == ENodeTitleType::FullTitle)
59   Объявляет — FTextBuilder TextBuilder;
60   Вызывает TextBuilder.AppendLine(FunctionName)
61   Вызывает TextBuilder.AppendLine(UEnum::GetDisplayValueAsText(Node.CallSite))
63   Возвращает TextBuilder.ToText()
65 Иначе
67   Возвращает FunctionName
```

<a id="sym-997677"></a>

## UAnimGraphNode_CallFunction::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.cpp, строка 71 · function

```
FText UAnimGraphNode_CallFunction::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "A node that calls user-defined functions during animation graph execution". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает LOCTEXT("NodeTooltip", "A node that calls user-defined functions during animation graph execution")
```

<a id="sym-997678"></a>

## UAnimGraphNode_CallFunction::AllocateFunctionPins

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.cpp, строка 76 · function

```
void UAnimGraphNode_CallFunction::AllocateFunctionPins()
```

AST · строки 76–95

```
78 Если (CallFunctionPrototype)
80   Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
82   Перебор — for(UEdGraphPin* Pin : CallFunctionPrototype->Pins)
84     Если (!K2Schema->IsExecPin(*Pin) && Pin->PinName != UEdGraphSchema_K2::PN_Self && Pin->Direction == EGPD_Input)
87       Объявляет — UEdGraphPin* NewPin = CreatePin(EGPD_Input, Pin->PinType, Pin->PinName);
88       Записывает в NewPin->DefaultObject значение Pin->DefaultObject
89       Записывает в NewPin->DefaultValue значение Pin->DefaultValue
90       Записывает в NewPin->DefaultTextValue значение Pin->DefaultTextValue
91       Записывает в NewPin->AutogeneratedDefaultValue значение Pin->AutogeneratedDefaultValue
```

<a id="sym-997679"></a>

## UAnimGraphNode_CallFunction::ReallocatePinsDuringReconstruction

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.cpp, строка 97 · function

```
void UAnimGraphNode_CallFunction::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & InOldPins)
```

AST · строки 97–104

```
99 Вызывает Super::ReallocatePinsDuringReconstruction(InOldPins)
101 Вызывает AllocateFunctionPins()
103 Вызывает RestoreSplitPins(InOldPins)
```

<a id="sym-997680"></a>

## UAnimGraphNode_CallFunction::AllocateDefaultPins

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.cpp, строка 106 · function

```
void UAnimGraphNode_CallFunction::AllocateDefaultPins()
```

AST · строки 106–111

```
108 Вызывает Super::AllocateDefaultPins()
110 Вызывает AllocateFunctionPins()
```

<a id="sym-997681"></a>

## UAnimGraphNode_CallFunction::GetMenuCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.cpp, строка 113 · function

```
FText UAnimGraphNode_CallFunction::GetMenuCategory() const
```

AST · строки 113–123

```
115 Если (CallFunctionPrototype)
117   Если (UFunction* Function = CallFunctionPrototype->GetTargetFunction())
119     Возвращает UK2Node_CallFunction::GetDefaultCategoryForFunction(CallFunctionPrototype->GetTargetFunction(), LOCTEXT("BaseCategory_CallFunction", "Call Function"))
122 Возвращает FText::GetEmpty()
```

<a id="sym-997682"></a>

## UAnimGraphNode_CallFunction::ExpandNode

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.cpp, строка 125 · function

```
void UAnimGraphNode_CallFunction::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 125–168

```
129 Если (CallFunctionPrototype)
131   Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
133   Объявляет — UAnimBlueprintExtension_CallFunction* Extension = UAnimBlueprintExtension::GetExtension<UAnimBlueprintExtension_CallFunction>(GetAnimBlueprint());
135   Объявляет — const FName EventName = Extension->FindCustomEventName(this);
137   Если (EventName != NAME_None)
139     Объявляет — UK2Node_CustomEvent* CustomEventNode = CompilerContext.SpawnIntermediateNode<UK2Node_CustomEvent>(this, CompilerContext.ConsolidatedEventGraph);
140     Записывает в CustomEventNode->bInternalEvent значение true
141     Записывает в CustomEventNode->CustomFunctionName значение EventName
142     Вызывает CustomEventNode->AllocateDefaultPins()
144     Объявляет — UEdGraphPin* ExecChain = K2Schema->FindExecutionPin(*CustomEventNode, EGPD_Output);
147     Объявляет — UK2Node_CallFunction* NewCallFunctionNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, CompilerContext.ConsolidatedEventGraph);
148     Записывает в NewCallFunctionNode->FunctionReference значение CallFunctionPrototype->FunctionReference
149     Вызывает NewCallFunctionNode->AllocateDefaultPins()
152     Перебор — for(UEdGraphPin* Pin : CallFunctionPrototype->Pins)
154       Если (!K2Schema->IsExecPin(*Pin) && Pin->PinName != UEdGraphSchema_K2::PN_Self && Pin->Direction == EGPD_Input)
156         Объявляет — UEdGraphPin* AnimGraphPin = FindPinChecked(Pin->PinName);
157         Объявляет — UEdGraphPin* NewPin = NewCallFunctionNode->FindPinChecked(Pin->PinName);
159         Вызывает NewPin->CopyPersistentDataFromOldPin(*AnimGraphPin)
164     Объявляет — UEdGraphPin* ExecFunctionCall = K2Schema->FindExecutionPin(*NewCallFunctionNode, EGPD_Input);
165     Вызывает ExecChain->MakeLinkTo(ExecFunctionCall)
```

<a id="sym-997683"></a>

## UAnimGraphNode_CallFunction::SetupFromFunction

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.cpp, строка 170 · function

```
void UAnimGraphNode_CallFunction::SetupFromFunction(UFunction * InFunction)
```

AST · строки 170–192

```
172 Если (InFunction == nullptr)
174   Завершает вызов без значения
178 Записывает в InnerGraph значение FBlueprintEditorUtils::CreateNewGraph(this, NAME_None, UEdGraph::StaticClass(), UEdGraphSchema_K2::StaticClass())
180 Объявляет — bool bIsConsideredSelfContext = false;
181 Если (const UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(FBlueprintEditorUtils::FindBlueprintForNode(this)))
183   Записывает в bIsConsideredSelfContext значение InFunction->GetOwnerClass() == AnimBlueprint->GetAnimBlueprintGeneratedClass()
186 Объявляет — FGraphNodeCreator<UK2Node_CallFunction> NodeCreator(*InnerGraph);
187 Записывает в CallFunctionPrototype значение NodeCreator.CreateNode()
188 Вызывает CallFunctionPrototype->FunctionReference.SetFromField<UFunction>(InFunction, bIsConsideredSelfContext)
189 Вызывает NodeCreator.Finalize()
191 Вызывает BindDelegates()
```

<a id="sym-997684"></a>

## UAnimGraphNode_CallFunction::BindDelegates

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.cpp, строка 194 · function

```
void UAnimGraphNode_CallFunction::BindDelegates()
```

AST · строки 194–212

```
196 Если (!GraphChangedHandle.IsValid())
198   Записывает в GraphChangedHandle значение InnerGraph->AddOnGraphChangedHandler(FOnGraphChanged::FDelegate::CreateLambda([this](const FEdGraphEditAction& InAction) { // Reconstruct node when the inner graph changes (this catches changes to the function signature) ReconstructNode(); }))
205 Если (!PinRenamedHandle.IsValid())
207   Записывает в PinRenamedHandle значение CallFunctionPrototype->OnUserDefinedPinRenamed().AddLambda([this](UK2Node* InNode, FName InOldName, FName InNewName) { RenameUserDefinedPin(InOldName, InNewName); })
```

<a id="sym-997685"></a>

## UAnimGraphNode_CallFunction::BindDelegates::__anon63a5495a0102

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.cpp, строка 199 · function

```
UAnimGraphNode_CallFunction::BindDelegates::__anon63a5495a0102(const FEdGraphEditAction& InAction)
```

Лямбда AST · строки 199–202

```
198 Захват лямбды — [this]
201 Вызывает ReconstructNode()
```

<a id="sym-997686"></a>

## UAnimGraphNode_CallFunction::BindDelegates::__anon63a5495a0202

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.cpp, строка 208 · function

```
UAnimGraphNode_CallFunction::BindDelegates::__anon63a5495a0202(UK2Node* InNode, FName InOldName, FName InNewName)
```

Лямбда AST · строки 208–210

```
207 Захват лямбды — [this]
209 Вызывает RenameUserDefinedPin(InOldName, InNewName)
```

<a id="sym-997687"></a>

## UAnimGraphNode_CallFunction::IsFunctionDenied

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.cpp, строка 214 · function

```
bool UAnimGraphNode_CallFunction::IsFunctionDenied(const UFunction * InFunction) const
```

AST · строки 214–217

```
216 Возвращает InFunction->GetFName() == GET_FUNCTION_NAME_CHECKED(UAnimInstance, BlueprintThreadSafeUpdateAnimation)
```

<a id="sym-997688"></a>

## UAnimGraphNode_CallFunction::AreFunctionParamsValid

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.cpp, строка 219 · function

```
bool UAnimGraphNode_CallFunction::AreFunctionParamsValid(const UFunction * InFunction) const
```

AST · строки 219–233

```
221 Цикл — for(TFieldIterator<FProperty> It(InFunction); It; ++It)
223   Объявляет — const FProperty* Property = *It;
226   Если (Property->HasAnyPropertyFlags(CPF_ReturnParm))
228     Возвращает false
232 Возвращает true
```

<a id="sym-997689"></a>

## UAnimGraphNode_CallFunction::ValidateFunction

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.cpp, строка 235 · function

```
bool UAnimGraphNode_CallFunction::ValidateFunction(const UFunction * InFunction,FCompilerResultsLog * InMessageLog) const
```

AST · строки 235–274

```
237 Объявляет — bool bValid = true;
239 Объявляет — auto InvalidateMessage = [this, &bValid, InMessageLog](const FText& InMessage) { bValid = false; if(InMessageLog) { InMessageLog->Error(*InMessage.ToString(), this); } };
248 Если (InFunction->HasAnyFunctionFlags(FUNC_BlueprintPure))
250   Вызывает InvalidateMessage(LOCTEXT("PureFunctionError", "@@ cannot call a pure function"))
253 Если (!FBlueprintEditorUtils::HasFunctionBlueprintThreadSafeMetaData(InFunction))
255   Вызывает InvalidateMessage(LOCTEXT("ThreadSafetyError", "@@ call is not thread safe"))
258 Если (!AreFunctionParamsValid(InFunction))
260   Вызывает InvalidateMessage(LOCTEXT("FunctionParamsInvalidError", "@@ has invalid parameters. Return parameters are not allowed"))
263 Если (InFunction->HasMetaData(FBlueprintMetadata::MD_BlueprintInternalUseOnly))
265   Вызывает InvalidateMessage(LOCTEXT("FunctionInternalError", "@@ uses an internal-only function"))
268 Если (IsFunctionDenied(InFunction))
270   Вызывает InvalidateMessage(LOCTEXT("FunctionDenyListError", "@@ uses a denied function"))
273 Возвращает bValid
```

<a id="sym-997690"></a>

## UAnimGraphNode_CallFunction::ValidateFunction::__anon63a5495a0302

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.cpp, строка 240 · function

```
UAnimGraphNode_CallFunction::ValidateFunction::__anon63a5495a0302(const FText& InMessage)
```

Лямбда AST · строки 240–246

```
239 Захват лямбды — [this, &bValid, InMessageLog]
241 Записывает в bValid значение false
242 Если (InMessageLog)
244   Вызывает InMessageLog->Error(*InMessage.ToString(), this)
```

<a id="sym-997691"></a>

## UAnimGraphNode_CallFunction::GetMenuActions

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.cpp, строка 276 · function

```
void UAnimGraphNode_CallFunction::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 276–333

```
278 Объявляет — auto MakeFunctionActionsForClass = [this, &ActionRegistrar](const UClass* InClass) { auto MakeFunctionAction = [this, &ActionRegistrar, InClass](UFunction* InFunction) { if (UEdGraphSchema_K2::CanUserKismetCallFunction(InFunction) && ValidateFunction(InFunction)) { auto CustomizeNode = [Function = TWeakObjectPtr<UFunction>(InFunction)](UEdGraphNode* InNode, bool bIsTemplate) { UFunction* ResolvedFunction = Function.Get(); if(ResolvedFunction == nullptr) { return; } UAnimGraphNode_CallFunction* CallFunctionNode = CastChecked<UAnimGraphNode_CallFunction>(InNode); CallFunctionNode->SetupFromFunction(ResolvedFunction); }; UBlueprintNodeSpawner* Spawner = UBlueprintNodeSpawner::Create(UAnimGraphNode_CallFunction::StaticClass(), nullptr, UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateLambda(CustomizeNode)); FBlueprintActionUiSpec& MenuSignature = Spawner->DefaultMenuSignature; MenuSignature.MenuName = FText::Format(LOCTEXT("MenuNameFormat", "{0} (From Anim Graph)"), ObjectTools::GetUserFacingFunctionName(InFunction)); MenuSignature.Category = UK2Node_CallFunction::GetDefaultCategoryForFunction(InFunction, LOCTEXT("BaseCategory", "Call Function From Anim Graph")); MenuSignature.Tooltip = FText::FromString(ObjectTools::GetDefaultTooltipForFunction(InFunction)); MenuSignature.Keywords = UK2Node_CallFunction::GetKeywordsForFunction(InFunction); // add at least one character, so that PrimeDefaultUiSpec() doesn't attempt to query the template node if (MenuSignature.Keywords.IsEmpty()) { MenuSignature.Keywords = FText::FromString(TEXT(" ")); } ActionRegistrar.AddBlueprintAction(InClass, Spawner); } }; for (TFieldIterator<UFunction> It(InClass, EFieldIterationFlags::IncludeInterfaces); It; ++It) { MakeFunctionAction(*It); } };
320 Если (const UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(ActionRegistrar.GetActionKeyFilter()))
323   Вызывает MakeFunctionActionsForClass(AnimBlueprint->GetAnimBlueprintGeneratedClass())
325 Иначе
325   Если (ActionRegistrar.IsOpenForRegistration(GetClass()))
328     Цикл — for (TObjectIterator<UBlueprintFunctionLibrary> It(RF_NoFlags); It; ++It)
330       Вызывает MakeFunctionActionsForClass(It->GetClass())
```

<a id="sym-997692"></a>

## UAnimGraphNode_CallFunction::GetMenuActions::__anon63a5495a0402

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.cpp, строка 279 · function

```
UAnimGraphNode_CallFunction::GetMenuActions::__anon63a5495a0402(const UClass* InClass)
```

Лямбда AST · строки 279–318

```
278 Захват лямбды — [this, &ActionRegistrar]
280 Объявляет — auto MakeFunctionAction = [this, &ActionRegistrar, InClass](UFunction* InFunction) { if (UEdGraphSchema_K2::CanUserKismetCallFunction(InFunction) && ValidateFunction(InFunction)) { auto CustomizeNode = [Function = TWeakObjectPtr<UFunction>(InFunction)](UEdGraphNode* InNode, bool bIsTemplate) { UFunction* ResolvedFunction = Function.Get(); if(ResolvedFunction == nullptr) { return; } UAnimGraphNode_CallFunction* CallFunctionNode = CastChecked<UAnimGraphNode_CallFunction>(InNode); CallFunctionNode->SetupFromFunction(ResolvedFunction); }; UBlueprintNodeSpawner* Spawner = UBlueprintNodeSpawner::Create(UAnimGraphNode_CallFunction::StaticClass(), nullptr, UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateLambda(CustomizeNode)); FBlueprintActionUiSpec& MenuSignature = Spawner->DefaultMenuSignature; MenuSignature.MenuName = FText::Format(LOCTEXT("MenuNameFormat", "{0} (From Anim Graph)"), ObjectTools::GetUserFacingFunctionName(InFunction)); MenuSignature.Category = UK2Node_CallFunction::GetDefaultCategoryForFunction(InFunction, LOCTEXT("BaseCategory", "Call Function From Anim Graph")); MenuSignature.Tooltip = FText::FromString(ObjectTools::GetDefaultTooltipForFunction(InFunction)); MenuSignature.Keywords = UK2Node_CallFunction::GetKeywordsForFunction(InFunction); // add at least one character, so that PrimeDefaultUiSpec() doesn't attempt to query the template node if (MenuSignature.Keywords.IsEmpty()) { MenuSignature.Keywords = FText::FromString(TEXT(" ")); } ActionRegistrar.AddBlueprintAction(InClass, Spawner); } };
314 Цикл — for (TFieldIterator<UFunction> It(InClass, EFieldIterationFlags::IncludeInterfaces); It; ++It)
316   Вызывает MakeFunctionAction(*It)
```

<a id="sym-997693"></a>

## UAnimGraphNode_CallFunction::GetMenuActions::__anon63a5495a0402::__anon63a5495a0502

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.cpp, строка 281 · function

```
UAnimGraphNode_CallFunction::GetMenuActions::__anon63a5495a0402::__anon63a5495a0502(UFunction* InFunction)
```

Лямбда AST · строки 281–312

```
280 Захват лямбды — [this, &ActionRegistrar, InClass]
282 Если (UEdGraphSchema_K2::CanUserKismetCallFunction(InFunction) && ValidateFunction(InFunction))
284   Объявляет — auto CustomizeNode = [Function = TWeakObjectPtr<UFunction>(InFunction)](UEdGraphNode* InNode, bool bIsTemplate) { UFunction* ResolvedFunction = Function.Get(); if(ResolvedFunction == nullptr) { return; } UAnimGraphNode_CallFunction* CallFunctionNode = CastChecked<UAnimGraphNode_CallFunction>(InNode); CallFunctionNode->SetupFromFunction(ResolvedFunction); };
296   Объявляет — UBlueprintNodeSpawner* Spawner = UBlueprintNodeSpawner::Create(UAnimGraphNode_CallFunction::StaticClass(), nullptr, UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateLambda(CustomizeNode));
297   Объявляет — FBlueprintActionUiSpec& MenuSignature = Spawner->DefaultMenuSignature;
299   Записывает в MenuSignature.MenuName значение FText::Format(LOCTEXT("MenuNameFormat", "{0} (From Anim Graph)"), ObjectTools::GetUserFacingFunctionName(InFunction))
300   Записывает в MenuSignature.Category значение UK2Node_CallFunction::GetDefaultCategoryForFunction(InFunction, LOCTEXT("BaseCategory", "Call Function From Anim Graph"))
301   Записывает в MenuSignature.Tooltip значение FText::FromString(ObjectTools::GetDefaultTooltipForFunction(InFunction))
302   Записывает в MenuSignature.Keywords значение UK2Node_CallFunction::GetKeywordsForFunction(InFunction)
305   Если (MenuSignature.Keywords.IsEmpty())
307     Записывает в MenuSignature.Keywords значение FText::FromString(TEXT(" "))
310   Вызывает ActionRegistrar.AddBlueprintAction(InClass, Spawner)
```

<a id="sym-997694"></a>

## UAnimGraphNode_CallFunction::GetMenuActions::__anon63a5495a0402::__anon63a5495a0502::__anon63a5495a0602

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.cpp, строка 285 · function

```
UAnimGraphNode_CallFunction::GetMenuActions::__anon63a5495a0402::__anon63a5495a0502::__anon63a5495a0602(UEdGraphNode* InNode, bool bIsTemplate)
```

Лямбда AST · строки 285–294

```
284 Захват лямбды — [Function = TWeakObjectPtr<UFunction>(InFunction)]
286 Объявляет — UFunction* ResolvedFunction = Function.Get();
287 Если (ResolvedFunction == nullptr)
289   Завершает вызов без значения
292 Объявляет — UAnimGraphNode_CallFunction* CallFunctionNode = CastChecked<UAnimGraphNode_CallFunction>(InNode);
293 Вызывает CallFunctionNode->SetupFromFunction(ResolvedFunction)
```

<a id="sym-997695"></a>

## UAnimGraphNode_CallFunction::IsActionFilteredOut

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.cpp, строка 335 · function

```
bool UAnimGraphNode_CallFunction::IsActionFilteredOut(FBlueprintActionFilter const & Filter)
```

AST · строки 335–338

```
337 Возвращает CallFunctionPrototype == nullptr || InnerGraph == nullptr || CallFunctionPrototype->IsActionFilteredOut(Filter)
```

<a id="sym-997696"></a>

## UAnimGraphNode_CallFunction::GetRequiredExtensions

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.cpp, строка 340 · function

```
void UAnimGraphNode_CallFunction::GetRequiredExtensions(TArray<TSubclassOf<UAnimBlueprintExtension>> & OutExtensions) const
```

AST · строки 340–343

```
342 Вызывает OutExtensions.Add(UAnimBlueprintExtension_CallFunction::StaticClass())
```

<a id="sym-997697"></a>

## UAnimGraphNode_CallFunction::GetJumpTargetForDoubleClick

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.cpp, строка 345 · function

```
UObject * UAnimGraphNode_CallFunction::GetJumpTargetForDoubleClick() const
```

AST · строки 345–348

```
347 Возвращает CallFunctionPrototype ? CallFunctionPrototype->GetTargetFunction() : nullptr
```

<a id="sym-997698"></a>

## UAnimGraphNode_CallFunction::JumpToDefinition

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.cpp, строка 350 · function

```
void UAnimGraphNode_CallFunction::JumpToDefinition() const
```

AST · строки 350–361

```
352 Если (CallFunctionPrototype)
354   Объявляет — UFunction* Function = CallFunctionPrototype->GetTargetFunction();
355   Объявляет — TSharedPtr<IBlueprintEditor> BlueprintEditor = FKismetEditorUtilities::GetIBlueprintEditorForObject(Function, true);
356   Если (BlueprintEditor.IsValid())
358     Вызывает BlueprintEditor->JumpToHyperlink(Function, false)
```

<a id="sym-997699"></a>

## UAnimGraphNode_CallFunction::ValidateNodeDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.cpp, строка 363 · function

```
void UAnimGraphNode_CallFunction::ValidateNodeDuringCompilation(FCompilerResultsLog & MessageLog) const
```

AST · строки 363–380

```
365 Если (CallFunctionPrototype == nullptr || CallFunctionPrototype->GetTargetFunction() == nullptr)
367   Вызывает MessageLog.Error(*LOCTEXT("MissingFunctionPrototypeError", "Missing function, node @@ is invalid").ToString(), this)
370 Если (CallFunctionPrototype != nullptr)
372   Вызывает CallFunctionPrototype->ValidateNodeDuringCompilation(MessageLog)
374   Объявляет — UFunction* Function = CallFunctionPrototype->GetTargetFunction();
375   Если (Function)
377     Вызывает ValidateFunction(Function, &MessageLog)
```

<a id="sym-997700"></a>

## UAnimGraphNode_CallFunction::OnProcessDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.cpp, строка 382 · function

```
void UAnimGraphNode_CallFunction::OnProcessDuringCompilation(IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 382–388

```
384 Объявляет — UAnimBlueprintExtension_CallFunction* Extension = UAnimBlueprintExtension::GetExtension<UAnimBlueprintExtension_CallFunction>(GetAnimBlueprint());
386 Объявляет — const FName EventName = Extension->AddCustomEventName(this);
387 Вызывает Node.Function.SetFromFunctionName(EventName)
```

<a id="sym-997701"></a>

## UAnimGraphNode_CallFunction::PostLoad

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.h, строка 37 · prototype

```
void UAnimGraphNode_CallFunction::PostLoad()
```

[Разбор связанной реализации](symbols-0998.md#sym-997674)

Комментарий исходника

```
UObject interface
```

<a id="sym-997702"></a>

## UAnimGraphNode_CallFunction::GetNodeTitleColor

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.h, строка 40 · prototype

```
FLinearColor UAnimGraphNode_CallFunction::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997675)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-997703"></a>

## UAnimGraphNode_CallFunction::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.h, строка 41 · prototype

```
FText UAnimGraphNode_CallFunction::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997676)

<a id="sym-997704"></a>

## UAnimGraphNode_CallFunction::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.h, строка 42 · prototype

```
FText UAnimGraphNode_CallFunction::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997677)

<a id="sym-997705"></a>

## UAnimGraphNode_CallFunction::AllocateDefaultPins

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.h, строка 43 · prototype

```
void UAnimGraphNode_CallFunction::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0998.md#sym-997680)

<a id="sym-997706"></a>

## UAnimGraphNode_CallFunction::ReallocatePinsDuringReconstruction

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.h, строка 44 · prototype

```
void UAnimGraphNode_CallFunction::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & InOldPins)
```

[Разбор связанной реализации](symbols-0998.md#sym-997679)

<a id="sym-997707"></a>

## UAnimGraphNode_CallFunction::GetJumpTargetForDoubleClick

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.h, строка 45 · prototype

```
UObject * UAnimGraphNode_CallFunction::GetJumpTargetForDoubleClick() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997697)

<a id="sym-997708"></a>

## UAnimGraphNode_CallFunction::JumpToDefinition

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.h, строка 46 · prototype

```
void UAnimGraphNode_CallFunction::JumpToDefinition() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997698)

<a id="sym-997709"></a>

## UAnimGraphNode_CallFunction::ValidateNodeDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.h, строка 47 · prototype

```
void UAnimGraphNode_CallFunction::ValidateNodeDuringCompilation(FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997699)

<a id="sym-997710"></a>

## UAnimGraphNode_CallFunction::GetMenuCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.h, строка 50 · prototype

```
FText UAnimGraphNode_CallFunction::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0998.md#sym-997681)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-997711"></a>

## UAnimGraphNode_CallFunction::ExpandNode

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.h, строка 51 · prototype

```
void UAnimGraphNode_CallFunction::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0998.md#sym-997682)

<a id="sym-997712"></a>

## UAnimGraphNode_CallFunction::GetMenuActions

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.h, строка 52 · prototype

```
void UAnimGraphNode_CallFunction::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997691)

<a id="sym-997713"></a>

## UAnimGraphNode_CallFunction::IsActionFilteredOut

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.h, строка 53 · prototype

```
bool UAnimGraphNode_CallFunction::IsActionFilteredOut(class FBlueprintActionFilter const & Filter)
```

[Разбор связанной реализации](symbols-0998.md#sym-997695)

<a id="sym-997714"></a>

## UAnimGraphNode_CallFunction::GetRequiredExtensions

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.h, строка 56 · prototype

```
void UAnimGraphNode_CallFunction::GetRequiredExtensions(TArray<TSubclassOf<UAnimBlueprintExtension>> & OutExtensions) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997696)

Комментарий исходника

```
UAnimGraphNode_Base interface
```

<a id="sym-997715"></a>

## UAnimGraphNode_CallFunction::ShouldCreateStructEvalHandlers

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.h, строка 57 · function

```
bool UAnimGraphNode_CallFunction::ShouldCreateStructEvalHandlers() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 57–57

```
57 Возвращает false
```

<a id="sym-997716"></a>

## UAnimGraphNode_CallFunction::OnProcessDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.h, строка 58 · prototype

```
void UAnimGraphNode_CallFunction::OnProcessDuringCompilation(IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997700)

<a id="sym-997717"></a>

## UAnimGraphNode_CallFunction::AllocateFunctionPins

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.h, строка 61 · prototype

```
void UAnimGraphNode_CallFunction::AllocateFunctionPins()
```

[Разбор связанной реализации](symbols-0998.md#sym-997678)

<a id="sym-997718"></a>

## UAnimGraphNode_CallFunction::SetupFromFunction

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.h, строка 64 · prototype

```
void UAnimGraphNode_CallFunction::SetupFromFunction(UFunction * InFunction)
```

[Разбор связанной реализации](symbols-0998.md#sym-997683)

Комментарий исходника

```
Sets up node internals
```

<a id="sym-997719"></a>

## UAnimGraphNode_CallFunction::BindDelegates

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.h, строка 65 · prototype

```
void UAnimGraphNode_CallFunction::BindDelegates()
```

[Разбор связанной реализации](symbols-0998.md#sym-997684)

<a id="sym-997720"></a>

## UAnimGraphNode_CallFunction::IsFunctionDenied

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.h, строка 68 · prototype

```
bool UAnimGraphNode_CallFunction::IsFunctionDenied(const UFunction * InFunction) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997687)

Комментарий исходника

```
Checks to see if the passed-in function is disallowed in anim graphs.
```

<a id="sym-997721"></a>

## UAnimGraphNode_CallFunction::AreFunctionParamsValid

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.h, строка 71 · prototype

```
bool UAnimGraphNode_CallFunction::AreFunctionParamsValid(const UFunction * InFunction) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997688)

Комментарий исходника

```
Validate the function's parameters to check if it can be called in anim graphs
```

<a id="sym-997722"></a>

## UAnimGraphNode_CallFunction::ValidateFunction

Source/Editor/AnimGraph/Private/AnimGraphNode_CallFunction.h, строка 74 · prototype

```
bool UAnimGraphNode_CallFunction::ValidateFunction(const UFunction * InFunction,FCompilerResultsLog * InMessageLog=nullptr) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997689)

Комментарий исходника

```
Validates a function. Used for populating menu actions and verifying already-referenced functions
```

<a id="sym-997723"></a>

## UAnimGraphNode_ComponentToLocalSpace::UAnimGraphNode_ComponentToLocalSpace

Source/Editor/AnimGraph/Private/AnimGraphNode_ComponentToLocalSpace.cpp, строка 12 · function

```
UAnimGraphNode_ComponentToLocalSpace::UAnimGraphNode_ComponentToLocalSpace(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-997724"></a>

## UAnimGraphNode_ComponentToLocalSpace::GetNodeTitleColor

Source/Editor/AnimGraph/Private/AnimGraphNode_ComponentToLocalSpace.cpp, строка 17 · function

```
FLinearColor UAnimGraphNode_ComponentToLocalSpace::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.7f, 0.7f, 0.7f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает FLinearColor(0.7f, 0.7f, 0.7f)
```

<a id="sym-997725"></a>

## UAnimGraphNode_ComponentToLocalSpace::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_ComponentToLocalSpace.cpp, строка 22 · function

```
FText UAnimGraphNode_ComponentToLocalSpace::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_ComponentToLocalSpace_Tooltip", "Convert Component Space Pose to Local Pose". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает LOCTEXT("AnimGraphNode_ComponentToLocalSpace_Tooltip", "Convert Component Space Pose to Local Pose")
```

<a id="sym-997726"></a>

## UAnimGraphNode_ComponentToLocalSpace::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_ComponentToLocalSpace.cpp, строка 27 · function

```
FText UAnimGraphNode_ComponentToLocalSpace::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_ComponentToLocalSpace_Title", "Component To Local". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает LOCTEXT("AnimGraphNode_ComponentToLocalSpace_Title", "Component To Local")
```

<a id="sym-997727"></a>

## UAnimGraphNode_ComponentToLocalSpace::GetMenuCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_ComponentToLocalSpace.cpp, строка 32 · function

```
FText UAnimGraphNode_ComponentToLocalSpace::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_LocalToComponentSpace_Category", "Animation|Convert Spaces". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает LOCTEXT("AnimGraphNode_LocalToComponentSpace_Category", "Animation|Convert Spaces")
```

<a id="sym-997728"></a>

## UAnimGraphNode_ComponentToLocalSpace::PostProcessPinName

Source/Editor/AnimGraph/Private/AnimGraphNode_ComponentToLocalSpace.cpp, строка 37 · function

```
void UAnimGraphNode_ComponentToLocalSpace::PostProcessPinName(const UEdGraphPin * Pin,FString & DisplayName) const
```

AST · строки 37–40

```
39 Записывает в DisplayName значение TEXT("")
```

<a id="sym-997729"></a>

## GetTransformTypeString

Source/Editor/AnimGraph/Private/AnimGraphNode_Constraint.cpp, строка 18 · function

```
FString GetTransformTypeString(const ETransformConstraintType & TransformType,bool bSimple=false)
```

AST · строки 18–33

```
20 Выбор ветви — switch (TransformType)
22   Ветка ETransformConstraintType::Parent
23     Возвращает (bSimple) ? TEXT("P") : TEXT("Parent")
24   Ветка ETransformConstraintType::Translation
25     Возвращает (bSimple) ? TEXT("T") : TEXT("Translation")
26   Ветка ETransformConstraintType::Rotation
27     Возвращает (bSimple) ? TEXT("R") : TEXT("Rotation")
28   Ветка ETransformConstraintType::Scale
29     Возвращает (bSimple) ? TEXT("S") : TEXT("Scale")
32 Возвращает (bSimple) ? TEXT("U") : TEXT("Unknown")
```

<a id="sym-997730"></a>

## UAnimGraphNode_Constraint::UAnimGraphNode_Constraint

Source/Editor/AnimGraph/Private/AnimGraphNode_Constraint.cpp, строка 36 · function

```
UAnimGraphNode_Constraint::UAnimGraphNode_Constraint(const FObjectInitializer & ObjectInitializer)
```

AST · строки 36–39

```
37 Инициализирует — : Super(ObjectInitializer)
38 Пустое тело функции.
```

<a id="sym-997731"></a>

## UAnimGraphNode_Constraint::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_Constraint.cpp, строка 41 · function

```
void UAnimGraphNode_Constraint::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

AST · строки 41–74

```
43 Если (ForSkeleton && ForSkeleton->GetReferenceSkeleton().FindBoneIndex(Node.BoneToModify.BoneName) == INDEX_NONE)
45   Если (Node.BoneToModify.BoneName == NAME_None)
47     Вызывает MessageLog.Warning(*LOCTEXT("NoBoneSelectedToModify", "@@ - You must pick a bone to modify").ToString(), this)
49   Иначе
51     Объявляет — FFormatNamedArguments Args;
52     Вызывает Args.Add(TEXT("BoneName"), FText::FromName(Node.BoneToModify.BoneName))
54     Объявляет — FText Msg = FText::Format(LOCTEXT("NoBoneFoundToModify", "@@ - Bone {BoneName} not found in Skeleton"), Args);
56     Вызывает MessageLog.Warning(*Msg.ToString(), this)
60 Объявляет — float OverallWeight = 0.f;
61 Перебор — for (UEdGraphPin* Pin : Pins)
63   Если (Pin->GetName().StartsWith(TEXT("ConstraintWeights")))
65     Обновляет OverallWeight операцией += с FCString::Atof(*(Pin->DefaultValue))
68 Если (Node.ConstraintWeights.Num() > 0 && !FMath::IsNearlyEqual(OverallWeight, 1.f, ZERO_ANIMWEIGHT_THRESH * float(Node.ConstraintWeights.Num())))
70   Вызывает MessageLog.Note(*LOCTEXT("WeightsDontSumToOne", "@@ - The weights don't add up to 1.0").ToString(), this)
73 Вызывает Super::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
```

<a id="sym-997732"></a>

## UAnimGraphNode_Constraint::GetControllerDescription

Source/Editor/AnimGraph/Private/AnimGraphNode_Constraint.cpp, строка 76 · function

```
FText UAnimGraphNode_Constraint::GetControllerDescription() const
```

Возвращает результат LOCTEXT с аргументами "Constraint", "Constraint". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает LOCTEXT("Constraint", "Constraint")
```

<a id="sym-997733"></a>

## UAnimGraphNode_Constraint::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_Constraint.cpp, строка 81 · function

```
FText UAnimGraphNode_Constraint::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_Constraint_Tooltip", "Constraint to another joint per transform component". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает LOCTEXT("AnimGraphNode_Constraint_Tooltip", "Constraint to another joint per transform component")
```

<a id="sym-997734"></a>

## UAnimGraphNode_Constraint::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_Constraint.cpp, строка 86 · function

```
FText UAnimGraphNode_Constraint::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 86–114

```
89 Объявляет — auto GetSimpleTransformString = [this]() -> FString { FString Ret; for (const FConstraint& Constraint : Node.ConstraintSetup) { Ret += GetTransformTypeString(Constraint.TransformType, true); } return Ret; };
99 Если ((TitleType == ENodeTitleType::ListView || TitleType == ENodeTitleType::MenuTitle) && (Node.BoneToModify.BoneName == NAME_None))
101   Возвращает GetControllerDescription()
103 Иначе
105   Объявляет — FFormatNamedArguments Args;
106   Вызывает Args.Add(TEXT("ControllerDescription"), GetControllerDescription())
107   Вызывает Args.Add(TEXT("BoneName"), FText::FromName(Node.BoneToModify.BoneName))
108   Вызывает Args.Add(TEXT("TransformComponents"), FText::FromString(GetSimpleTransformString()))
111   Вызывает CachedNodeTitles.SetCachedTitle(TitleType, FText::Format(LOCTEXT("AnimGraphNode_Constraint_ListTitle", "{ControllerDescription} - {BoneName} ({TransformComponents})"), Args), this)
113 Возвращает CachedNodeTitles[TitleType]
```

<a id="sym-997735"></a>

## UAnimGraphNode_Constraint::GetNodeTitle::__anon4e7d357d0102

Source/Editor/AnimGraph/Private/AnimGraphNode_Constraint.cpp, строка 90 · function

```
FString UAnimGraphNode_Constraint::GetNodeTitle::__anon4e7d357d0102()
```

Лямбда AST · строки 90–97

```
89 Захват лямбды — [this]
91 Объявляет — FString Ret;
92 Перебор — for (const FConstraint& Constraint : Node.ConstraintSetup)
94   Обновляет Ret операцией += с GetTransformTypeString(Constraint.TransformType, true)
96 Возвращает Ret
```

<a id="sym-997736"></a>

## UAnimGraphNode_Constraint::Draw

Source/Editor/AnimGraph/Private/AnimGraphNode_Constraint.cpp, строка 116 · function

```
void UAnimGraphNode_Constraint::Draw(FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * SkelMeshComp) const
```

AST · строки 116–125

```
118 Если (SkelMeshComp)
120   Если (FAnimNode_Constraint* ActiveNode = GetActiveInstanceNode<FAnimNode_Constraint>(SkelMeshComp->GetAnimInstance()))
122     Вызывает ActiveNode->ConditionalDebugDraw(PDI, SkelMeshComp)
```

<a id="sym-997737"></a>

## UAnimGraphNode_Constraint::PostEditChangeProperty

Source/Editor/AnimGraph/Private/AnimGraphNode_Constraint.cpp, строка 127 · function

```
void UAnimGraphNode_Constraint::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 127–151

```
129 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
131 Если (PropertyChangedEvent.Property)
133   Объявляет — static const FName NAME_ConstraintSetup = GET_MEMBER_NAME_CHECKED(FAnimNode_Constraint, ConstraintSetup);
134   Объявляет — const FName PropName = PropertyChangedEvent.Property->GetFName();
136   Если (PropName == NAME_ConstraintSetup)
138     Объявляет — int32 CurrentNum = Node.ConstraintWeights.Num();
139     Вызывает Node.ConstraintWeights.SetNumZeroed(Node.ConstraintSetup.Num())
140     Объявляет — int32 NewNum = Node.ConstraintWeights.Num();
143     Цикл — for (int32 Index = CurrentNum; Index < NewNum; ++Index)
145       Записывает в Node.ConstraintWeights[Index] значение 1.f
148     Вызывает ReconstructNode()
```

<a id="sym-997738"></a>

## UAnimGraphNode_Constraint::PostProcessPinName

Source/Editor/AnimGraph/Private/AnimGraphNode_Constraint.cpp, строка 153 · function

```
void UAnimGraphNode_Constraint::PostProcessPinName(const UEdGraphPin * Pin,FString & DisplayName) const
```

AST · строки 153–175

```
155 Вызывает Super::PostProcessPinName(Pin, DisplayName)
157 Если (Pin->Direction == EGPD_Input)
159   Объявляет — const FString ConstraintWeightPrefix = TEXT("ConstraintWeights_");
160   Объявляет — const FString PinName = Pin->PinName.ToString();
161   Объявляет — FString IndexString;
162   Если (PinName.Split(ConstraintWeightPrefix, nullptr, &IndexString))
165     Объявляет — const int32 Index = FCString::Atoi(*IndexString);
166     Если (Node.ConstraintSetup.IsValidIndex(Index))
168       Объявляет — const FConstraint& Constraint = Node.ConstraintSetup[Index];
169       Записывает в DisplayName значение Constraint.TargetBone.BoneName.ToString()
170       Обновляет DisplayName операцией += с TEXT(" : ")
171       Обновляет DisplayName операцией += с GetTransformTypeString(Constraint.TransformType)
```

<a id="sym-997739"></a>

## UAnimGraphNode_CopyBone::UAnimGraphNode_CopyBone

Source/Editor/AnimGraph/Private/AnimGraphNode_CopyBone.cpp, строка 12 · function

```
UAnimGraphNode_CopyBone::UAnimGraphNode_CopyBone(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-997740"></a>

## UAnimGraphNode_CopyBone::GetControllerDescription

Source/Editor/AnimGraph/Private/AnimGraphNode_CopyBone.cpp, строка 17 · function

```
FText UAnimGraphNode_CopyBone::GetControllerDescription() const
```

Возвращает результат LOCTEXT с аргументами "CopyBone", "Copy Bone". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает LOCTEXT("CopyBone", "Copy Bone")
```

<a id="sym-997741"></a>

## UAnimGraphNode_CopyBone::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_CopyBone.cpp, строка 22 · function

```
FText UAnimGraphNode_CopyBone::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_CopyBone_Tooltip", "The Copy Bone control copies the Transform data or any component of it - i.e. Translation, Rotation, or Scale - from one bone to another.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает LOCTEXT("AnimGraphNode_CopyBone_Tooltip", "The Copy Bone control copies the Transform data or any component of it - i.e. Translation, Rotation, or Scale - from one bone to another.")
```

<a id="sym-997742"></a>

## UAnimGraphNode_CopyBone::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_CopyBone.cpp, строка 27 · function

```
FText UAnimGraphNode_CopyBone::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 27–52

```
29 Если ((TitleType == ENodeTitleType::ListView || TitleType == ENodeTitleType::MenuTitle) && (Node.TargetBone.BoneName == NAME_None) && (Node.SourceBone.BoneName == NAME_None))
31   Возвращает GetControllerDescription()
35 Иначе
37   Объявляет — FFormatNamedArguments Args;
38   Вызывает Args.Add(TEXT("ControllerDescription"), GetControllerDescription())
39   Вызывает Args.Add(TEXT("SourceBoneName"), FText::FromName(Node.SourceBone.BoneName))
40   Вызывает Args.Add(TEXT("TargetBoneName"), FText::FromName(Node.TargetBone.BoneName))
42   Если (TitleType == ENodeTitleType::ListView || TitleType == ENodeTitleType::MenuTitle)
44     Вызывает CachedNodeTitles.SetCachedTitle(TitleType, FText::Format(LOCTEXT("AnimGraphNode_CopyBone_ListTitle", "{ControllerDescription} - Source Bone: {SourceBoneName} - Target Bone: {TargetBoneName}"), Args), this)
46   Иначе
48     Вызывает CachedNodeTitles.SetCachedTitle(TitleType, FText::Format(LOCTEXT("AnimGraphNode_CopyBone_Title", "{ControllerDescription}\nSource Bone: {SourceBoneName}\nTarget Bone: {TargetBoneName}"), Args), this)
51 Возвращает CachedNodeTitles[TitleType]
```

<a id="sym-997743"></a>

## UAnimGraphNode_CopyBoneDelta::UAnimGraphNode_CopyBoneDelta

Source/Editor/AnimGraph/Private/AnimGraphNode_CopyBoneDelta.cpp, строка 9 · function

```
UAnimGraphNode_CopyBoneDelta::UAnimGraphNode_CopyBoneDelta(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–13

```
10 Инициализирует — : Super(ObjectInitializer)
11 Пустое тело функции.
```

<a id="sym-997744"></a>

## UAnimGraphNode_CopyBoneDelta::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_CopyBoneDelta.cpp, строка 15 · function

```
FText UAnimGraphNode_CopyBoneDelta::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "TooltipText", "This node accumulates or copies the transform of the source bone relative to it's ref pose position. Whereas the copy bone node will copy the absolute position". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает LOCTEXT("TooltipText", "This node accumulates or copies the transform of the source bone relative to it's ref pose position. Whereas the copy bone node will copy the absolute position")
```

<a id="sym-997745"></a>

## UAnimGraphNode_CopyBoneDelta::GetControllerDescription

Source/Editor/AnimGraph/Private/AnimGraphNode_CopyBoneDelta.cpp, строка 20 · function

```
FText UAnimGraphNode_CopyBoneDelta::GetControllerDescription() const
```

Возвращает результат LOCTEXT с аргументами "ControllerDescription", "Copy Bone Delta". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает LOCTEXT("ControllerDescription", "Copy Bone Delta")
```

<a id="sym-997746"></a>

## UAnimGraphNode_CopyBoneDelta::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_CopyBoneDelta.cpp, строка 25 · function

```
FText UAnimGraphNode_CopyBoneDelta::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 25–47

```
27 Если ((TitleType == ENodeTitleType::ListView || TitleType == ENodeTitleType::MenuTitle) && (Node.TargetBone.BoneName == NAME_None) && (Node.SourceBone.BoneName == NAME_None))
29   Возвращает GetControllerDescription()
31 Иначе
33   Объявляет — FFormatNamedArguments Args;
34   Вызывает Args.Add(TEXT("Description"), GetControllerDescription())
35   Вызывает Args.Add(TEXT("Source"), FText::FromName(Node.SourceBone.BoneName))
36   Вызывает Args.Add(TEXT("Target"), FText::FromName(Node.TargetBone.BoneName))
38   Если (TitleType == ENodeTitleType::ListView || TitleType == ENodeTitleType::MenuTitle)
40     Возвращает FText::Format(LOCTEXT("ListTitle", "{Description} - Source Bone: {Source} - Target Bone: {Target}"), Args)
42   Иначе
44     Возвращает FText::Format(LOCTEXT("Title", "{Description}\nSource Bone: {Source}\nTarget Bone: {Target}"), Args)
```

<a id="sym-997747"></a>

## UAnimGraphNode_CopyPoseFromMesh::UAnimGraphNode_CopyPoseFromMesh

Source/Editor/AnimGraph/Private/AnimGraphNode_CopyPoseFromMesh.cpp, строка 13 · function

```
UAnimGraphNode_CopyPoseFromMesh::UAnimGraphNode_CopyPoseFromMesh(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–16

```
14 Инициализирует — : Super(ObjectInitializer)
15 Пустое тело функции.
```

<a id="sym-997748"></a>

## UAnimGraphNode_CopyPoseFromMesh::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_CopyPoseFromMesh.cpp, строка 18 · function

```
FText UAnimGraphNode_CopyPoseFromMesh::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_CopyPoseFromMesh_Tooltip", "The Copy Pose From Mesh node copies the pose data from another component to this. Only works when name matches.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает LOCTEXT("AnimGraphNode_CopyPoseFromMesh_Tooltip", "The Copy Pose From Mesh node copies the pose data from another component to this. Only works when name matches.")
```

<a id="sym-997749"></a>

## UAnimGraphNode_CopyPoseFromMesh::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_CopyPoseFromMesh.cpp, строка 23 · function

```
FText UAnimGraphNode_CopyPoseFromMesh::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "CopyPoseFromMesh", "Copy Pose From Mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает LOCTEXT("CopyPoseFromMesh", "Copy Pose From Mesh")
```

<a id="sym-997750"></a>

## UAnimGraphNode_CopyPoseFromMesh::GetMenuCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_CopyPoseFromMesh.cpp, строка 28 · function

```
FText UAnimGraphNode_CopyPoseFromMesh::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_CopyPoseFromMesh_Category", "Animation|Misc.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает LOCTEXT("AnimGraphNode_CopyPoseFromMesh_Category", "Animation|Misc.")
```

<a id="sym-997751"></a>

## UAnimGraphNode_CopyPoseFromMesh::GetOutputLinkAttributes

Source/Editor/AnimGraph/Private/AnimGraphNode_CopyPoseFromMesh.cpp, строка 33 · function

```
void UAnimGraphNode_CopyPoseFromMesh::GetOutputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

AST · строки 33–37

```
35 Вызывает OutAttributes.Add(UE::Anim::FAttributes::Curves)
36 Вызывает OutAttributes.Add(UE::Anim::FAttributes::Attributes)
```

<a id="sym-997752"></a>

## UAnimGraphNode_CurveSource::GetNodeCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_CurveSource.cpp, строка 10 · function

```
FString UAnimGraphNode_CurveSource::GetNodeCategory() const
```

Возвращает результат TEXT с аргументами "Animation|Curves". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает TEXT("Animation|Curves")
```

<a id="sym-997753"></a>

## UAnimGraphNode_CurveSource::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_CurveSource.cpp, строка 15 · function

```
FText UAnimGraphNode_CurveSource::GetTooltipText() const
```

AST · строки 15–18

```
17 Возвращает LOCTEXT("CurveSourceDescription", "A programmatic source for curves.\nBinds by name to an object that implements ICurveSourceInterface.\nFirst we check the actor that owns this (if any), then we check each of its components to see if we should bind to the source that matches this name.")
```

<a id="sym-997754"></a>

## UAnimGraphNode_CurveSource::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_CurveSource.cpp, строка 20 · function

```
FText UAnimGraphNode_CurveSource::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 20–32

```
22 Если (TitleType != ENodeTitleType::MenuTitle)
24   Объявляет — UEdGraphPin* SourceBindingPin = FindPin(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_CurveSource, SourceBinding));
25   Если (SourceBindingPin == nullptr && Node.SourceBinding != NAME_None)
27     Возвращает FText::Format(LOCTEXT("AnimGraphNode_CurveSource_Title_Fmt", "Curve Source: {0}"), FText::FromName(Node.SourceBinding))
31 Возвращает LOCTEXT("AnimGraphNode_CurveSource_Title", "Curve Source")
```

<a id="sym-997755"></a>

## UAnimGraphNode_CurveSource::GetOutputLinkAttributes

Source/Editor/AnimGraph/Private/AnimGraphNode_CurveSource.cpp, строка 34 · function

```
void UAnimGraphNode_CurveSource::GetOutputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

Передаёт управление OutAttributes.Add с аргументами UE::Anim::FAttributes::Curves. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает OutAttributes.Add(UE::Anim::FAttributes::Curves)
```

<a id="sym-997756"></a>

## UAnimGraphNode_CustomProperty::Serialize

Source/Editor/AnimGraph/Private/AnimGraphNode_CustomProperty.cpp, строка 22 · function

```
void UAnimGraphNode_CustomProperty::Serialize(FArchive & Ar)
```

AST · строки 22–44

```
24 Вызывает Super::Serialize(Ar)
26 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
28 Если (Ar.IsLoading() && Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::CustomPropertyAnimGraphNodesUseOptionalPinManager)
31   Перебор — for(FName KnownExposablePropertyName : KnownExposableProperties_DEPRECATED)
33     Объявляет — FOptionalPinFromProperty OptionalPin;
34     Записывает в OptionalPin.PropertyName значение KnownExposablePropertyName
35     Записывает в OptionalPin.bCanToggleVisibility значение true
36     Записывает в OptionalPin.bShowPin значение ExposedPropertyNames_DEPRECATED.Contains(KnownExposablePropertyName)
38     Вызывает CustomPinProperties.Add(OptionalPin)
41   Вызывает KnownExposableProperties_DEPRECATED.Empty()
42   Вызывает ExposedPropertyNames_DEPRECATED.Empty()
```

<a id="sym-997757"></a>

## UAnimGraphNode_CustomProperty::PostEditChangeProperty

Source/Editor/AnimGraph/Private/AnimGraphNode_CustomProperty.cpp, строка 46 · function

```
void UAnimGraphNode_CustomProperty::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 46–58

```
48 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
50 Объявляет — FName PropertyName = (PropertyChangedEvent.Property != nullptr) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
51 Объявляет — FName MemberPropertyName = (PropertyChangedEvent.MemberProperty != nullptr) ? PropertyChangedEvent.MemberProperty->GetFName() : NAME_None;
53 Если (PropertyName == GET_MEMBER_NAME_CHECKED(FOptionalPinFromProperty, bShowPin) && MemberPropertyName == GET_MEMBER_NAME_CHECKED(UAnimGraphNode_Base, ShowPinForProperties))
55   Вызывает FOptionalPinManager::EvaluateOldShownPins(ShowPinForProperties, OldShownPins, this)
56   Вызывает ReconstructNode()
```

<a id="sym-997758"></a>

## UAnimGraphNode_CustomProperty::CreateClassVariablesFromBlueprint

Source/Editor/AnimGraph/Private/AnimGraphNode_CustomProperty.cpp, строка 60 · function

```
void UAnimGraphNode_CustomProperty::CreateClassVariablesFromBlueprint(IAnimBlueprintVariableCreationContext & InCreationContext)
```

AST · строки 60–83

```
62 Перебор — for (UEdGraphPin* Pin : Pins)
64   Если (!Pin->bOrphanedPin && !UAnimationGraphSchema::IsPosePin(Pin->PinType))
68     Если (FStructProperty* NodeProperty = CastField<FStructProperty>(GetClass()->FindPropertyByName(TEXT("Node"))))
70       Если (NodeProperty->Struct->FindPropertyByName(Pin->GetFName()))
72         Переходит к следующей итерации — continue;
77     Объявляет — FString PrefixedName = GetPinTargetVariableName(Pin);
80     Вызывает InCreationContext.CreateVariable(FName(*PrefixedName), Pin->PinType)
```

<a id="sym-997759"></a>

## UAnimGraphNode_CustomProperty::OnProcessDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_CustomProperty.cpp, строка 85 · function

```
void UAnimGraphNode_CustomProperty::OnProcessDuringCompilation(IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 85–115

```
87 Перебор — for (UEdGraphPin* Pin : Pins)
89   Если (!Pin->bOrphanedPin && !UAnimationGraphSchema::IsPosePin(Pin->PinType))
93     Если (FStructProperty* NodeProperty = CastField<FStructProperty>(GetClass()->FindPropertyByName(TEXT("Node"))))
95       Если (NodeProperty->Struct->FindPropertyByName(Pin->GetFName()))
97         Переходит к следующей итерации — continue;
101     Объявляет — FString PrefixedName = GetPinTargetVariableName(Pin);
104     Объявляет — UStruct* InstClass = GetTargetSkeletonStruct();
105     Если (FProperty* FoundProperty = FindFProperty<FProperty>(InstClass, Pin->PinName))
107       Вызывает AddSourceTargetProperties(*PrefixedName, FoundProperty->GetFName())
109     Иначе
111       Вызывает AddSourceTargetProperties(*PrefixedName, Pin->GetFName())
```

<a id="sym-997760"></a>

## UAnimGraphNode_CustomProperty::OnCopyTermDefaultsToDefaultObject

Source/Editor/AnimGraph/Private/AnimGraphNode_CustomProperty.cpp, строка 117 · function

```
void UAnimGraphNode_CustomProperty::OnCopyTermDefaultsToDefaultObject(IAnimBlueprintCopyTermDefaultsContext & InCompilationContext,IAnimBlueprintNodeCopyTermDefaultsContext & InPerNodeContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 117–135

```
120 Перебор — for (UEdGraphPin* Pin : Pins)
122   Если (!Pin->bOrphanedPin && Pin->LinkedTo.Num() == 0 && !UAnimationGraphSchema::IsPosePin(Pin->PinType))
124     Объявляет — FString PrefixedName = GetPinTargetVariableName(Pin);
126     Если (FProperty* GeneratedProperty = FindFProperty<FProperty>(InPerNodeContext.GetClassDefaultObject()->GetClass(), *PrefixedName))
128       Если (!FBlueprintEditorUtils::PropertyValueFromString(GeneratedProperty, Pin->GetDefaultAsString(), (uint8*)InPerNodeContext.GetClassDefaultObject(), InPerNodeContext.GetClassDefaultObject()))
130         Вызывает InCompilationContext.GetMessageLog().Warning(TEXT("Unable to push default value for pin @@ on @@"), Pin, this)
```

<a id="sym-997761"></a>

## UAnimGraphNode_CustomProperty::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_CustomProperty.cpp, строка 137 · function

```
void UAnimGraphNode_CustomProperty::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

AST · строки 137–154

```
139 Вызывает Super::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
141 Объявляет — UAnimBlueprint* AnimBP = CastChecked<UAnimBlueprint>(GetBlueprint());
143 Объявляет — UObject* OriginalNode = MessageLog.FindSourceObject(this);
145 Если (NeedsToSpecifyValidTargetClass())
148   Объявляет — const UStruct* TargetClass = GetTargetStruct();
149   Если (!TargetClass)
151     Вызывает MessageLog.Error(TEXT("Linked graph node @@ has no valid instance class to spawn."), this)
```

<a id="sym-997762"></a>

## UAnimGraphNode_CustomProperty::GetInstancePinProperty

Source/Editor/AnimGraph/Private/AnimGraphNode_CustomProperty.cpp, строка 156 · function

```
void UAnimGraphNode_CustomProperty::GetInstancePinProperty(const IAnimBlueprintCompilationContext & InCompilationContext,UEdGraphPin * InInputPin,FProperty * & OutProperty)
```

AST · строки 156–169

```
159 Объявляет — FString FullName = GetPinTargetVariableName(InInputPin);
161 Если (FProperty* Property = InCompilationContext.FindClassFProperty<FProperty>(*FullName))
163   Записывает в OutProperty значение Property
165 Иначе
167   Записывает в OutProperty значение nullptr
```

<a id="sym-997763"></a>

## UAnimGraphNode_CustomProperty::GetPinTargetVariableName

Source/Editor/AnimGraph/Private/AnimGraphNode_CustomProperty.cpp, строка 171 · function

```
FString UAnimGraphNode_CustomProperty::GetPinTargetVariableName(const UEdGraphPin * InPin) const
```

AST · строки 171–174

```
173 Возвращает GetPinTargetVariableName(InPin->GetFName())
```

<a id="sym-997764"></a>

## UAnimGraphNode_CustomProperty::GetPinTargetVariableName

Source/Editor/AnimGraph/Private/AnimGraphNode_CustomProperty.cpp, строка 176 · function

```
FString UAnimGraphNode_CustomProperty::GetPinTargetVariableName(FName InPinName) const
```

AST · строки 176–179

```
178 Возвращает GetPinTargetVariableNameBase(InPinName) + NodeGuid.ToString()
```

<a id="sym-997765"></a>

## UAnimGraphNode_CustomProperty::GetPinTargetVariableNameBase

Source/Editor/AnimGraph/Private/AnimGraphNode_CustomProperty.cpp, строка 181 · function

```
FString UAnimGraphNode_CustomProperty::GetPinTargetVariableNameBase(FName InPinName) const
```

AST · строки 181–184

```
183 Возвращает TEXT("__CustomProperty_") + InPinName.ToString() + TEXT("_")
```

<a id="sym-997766"></a>

## UAnimGraphNode_CustomProperty::GetPropertyTypeText

Source/Editor/AnimGraph/Private/AnimGraphNode_CustomProperty.cpp, строка 186 · function

```
FText UAnimGraphNode_CustomProperty::GetPropertyTypeText(FProperty * Property)
```

AST · строки 186–208

```
188 Объявляет — FText PropertyTypeText;
190 Если (FStructProperty* StructProperty = CastField<FStructProperty>(Property))
192   Записывает в PropertyTypeText значение StructProperty->Struct->GetDisplayNameText()
194 Иначе
194   Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
196     Записывает в PropertyTypeText значение ObjectProperty->PropertyClass->GetDisplayNameText()
198   Иначе
198     Если (FFieldClass* PropClass = Property->GetClass())
200       Записывает в PropertyTypeText значение PropClass->GetDisplayNameText()
202     Иначе
204       Записывает в PropertyTypeText значение LOCTEXT("PropertyTypeUnknown", "Unknown")
207 Возвращает PropertyTypeText
```

<a id="sym-997767"></a>

## UAnimGraphNode_CustomProperty::OnInstanceClassChanged

Source/Editor/AnimGraph/Private/AnimGraphNode_CustomProperty.cpp, строка 210 · function

```
void UAnimGraphNode_CustomProperty::OnInstanceClassChanged(IDetailLayoutBuilder * DetailBuilder)
```

AST · строки 210–216

```
212 Если (DetailBuilder)
214   Вызывает DetailBuilder->ForceRefreshDetails()
```

<a id="sym-997768"></a>

## UAnimGraphNode_CustomProperty::GetJumpTargetForDoubleClick

Source/Editor/AnimGraph/Private/AnimGraphNode_CustomProperty.cpp, строка 218 · function

```
UObject * UAnimGraphNode_CustomProperty::GetJumpTargetForDoubleClick() const
```

AST · строки 218–228

```
220 Объявляет — UClass* InstanceClass = GetTargetClass();
222 Если (InstanceClass)
224   Возвращает InstanceClass->ClassGeneratedBy
227 Возвращает nullptr
```

<a id="sym-997769"></a>

## UAnimGraphNode_CustomProperty::HasExternalDependencies

Source/Editor/AnimGraph/Private/AnimGraphNode_CustomProperty.cpp, строка 230 · function

```
bool UAnimGraphNode_CustomProperty::HasExternalDependencies(TArray<class UStruct * > * OptionalOutput) const
```

AST · строки 230–242

```
232 Объявляет — UStruct* InstanceClassToUse = GetTargetStruct();
235 Если (InstanceClassToUse && OptionalOutput)
237   Вызывает OptionalOutput->AddUnique(InstanceClassToUse)
240 Объявляет — bool bSuperResult = Super::HasExternalDependencies(OptionalOutput);
241 Возвращает InstanceClassToUse || bSuperResult
```

<a id="sym-997770"></a>

## UAnimGraphNode_CustomProperty::CustomizeDetails

Source/Editor/AnimGraph/Private/AnimGraphNode_CustomProperty.cpp, строка 244 · function

```
void UAnimGraphNode_CustomProperty::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 244–258

```
246 Вызывает Super::CustomizeDetails(DetailBuilder)
248 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(FName(TEXT("Settings")));
252 Объявляет — TSharedRef<IPropertyHandle> ClassHandle = DetailBuilder.GetProperty(TEXT("Node.InstanceClass"), GetClass());
253 Если (ClassHandle->IsValidHandle())
255   Вызывает ClassHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateUObject(this, &UAnimGraphNode_CustomProperty::OnStructuralPropertyChanged, &DetailBuilder))
```

<a id="sym-997771"></a>

## UAnimGraphNode_CustomProperty::CreateCustomPins

Source/Editor/AnimGraph/Private/AnimGraphNode_CustomProperty.cpp, строка 260 · function

```
void UAnimGraphNode_CustomProperty::CreateCustomPins(TArray<UEdGraphPin * > * OldPins)
```

AST · строки 260–267

```
262 Если (UStruct* TargetSkeletonClass = GetTargetSkeletonStruct())
264   Объявляет — FCustomPropertyOptionalPinManager OptionalPinManager(this, OldPins);
265   Вызывает OptionalPinManager.CreateCustomPins(TargetSkeletonClass)
```

<a id="sym-997772"></a>

## UAnimGraphNode_CustomProperty::GetPinProperty

Source/Editor/AnimGraph/Private/AnimGraphNode_CustomProperty.cpp, строка 269 · function

```
FProperty * UAnimGraphNode_CustomProperty::GetPinProperty(FName InPinName) const
```

AST · строки 269–280

```
271 Если (UStruct* TargetSkeletonClass = GetTargetSkeletonStruct())
273   Если (FProperty* Property = TargetSkeletonClass->FindPropertyByName(InPinName))
275     Возвращает Property
279 Возвращает Super::GetPinProperty(InPinName)
```

<a id="sym-997773"></a>

## UAnimGraphNode_CustomProperty::IsPinBindable

Source/Editor/AnimGraph/Private/AnimGraphNode_CustomProperty.cpp, строка 282 · function

```
bool UAnimGraphNode_CustomProperty::IsPinBindable(const UEdGraphPin * InPin) const
```

AST · строки 282–295

```
284 Если (const FProperty* PinProperty = GetPinProperty(InPin->GetFName()))
286   Объявляет — const int32 OptionalPinIndex = CustomPinProperties.IndexOfByPredicate([PinProperty](const FOptionalPinFromProperty& InOptionalPin) { return PinProperty->GetFName() == InOptionalPin.PropertyName; });
291   Возвращает OptionalPinIndex != INDEX_NONE
294 Возвращает Super::IsPinBindable(InPin)
```

<a id="sym-997774"></a>

## UAnimGraphNode_CustomProperty::IsPinBindable::__anon9a4884980102

Source/Editor/AnimGraph/Private/AnimGraphNode_CustomProperty.cpp, строка 287 · function

```
UAnimGraphNode_CustomProperty::IsPinBindable::__anon9a4884980102(const FOptionalPinFromProperty& InOptionalPin)
```

Лямбда AST · строки 287–289

```
286 Захват лямбды — [PinProperty]
288 Возвращает PinProperty->GetFName() == InOptionalPin.PropertyName
```

<a id="sym-997775"></a>

## UAnimGraphNode_CustomProperty::GetPinBindingInfo

Source/Editor/AnimGraph/Private/AnimGraphNode_CustomProperty.cpp, строка 297 · function

```
bool UAnimGraphNode_CustomProperty::GetPinBindingInfo(FName InPinName,FName & OutBindingName,FProperty * & OutPinProperty,int32 & OutOptionalPinIndex) const
```

AST · строки 297–315

```
299 Записывает в OutPinProperty значение GetPinProperty(InPinName)
300 Если (OutPinProperty)
302   Записывает в OutOptionalPinIndex значение CustomPinProperties.IndexOfByPredicate([OutPinProperty](const FOptionalPinFromProperty& InOptionalPin) { return OutPinProperty->GetFName() == InOptionalPin.PropertyName; })
307   Если (OutOptionalPinIndex != INDEX_NONE)
309     Записывает в OutBindingName значение *GetPinTargetVariableName(InPinName)
310     Возвращает true
314 Возвращает Super::GetPinBindingInfo(InPinName, OutBindingName, OutPinProperty, OutOptionalPinIndex)
```

<a id="sym-997776"></a>

## UAnimGraphNode_CustomProperty::GetPinBindingInfo::__anon9a4884980202

Source/Editor/AnimGraph/Private/AnimGraphNode_CustomProperty.cpp, строка 303 · function

```
UAnimGraphNode_CustomProperty::GetPinBindingInfo::__anon9a4884980202(const FOptionalPinFromProperty& InOptionalPin)
```

Лямбда AST · строки 303–305

```
302 Захват лямбды — [OutPinProperty]
304 Возвращает OutPinProperty->GetFName() == InOptionalPin.PropertyName
```

<a id="sym-997777"></a>

## UAnimGraphNode_CustomProperty::HasBinding

Source/Editor/AnimGraph/Private/AnimGraphNode_CustomProperty.cpp, строка 317 · function

```
bool UAnimGraphNode_CustomProperty::HasBinding(FName InBindingName) const
```

AST · строки 317–325

```
319 Если (GetBinding())
321   Возвращает GetBinding()->HasBinding(InBindingName, true)
324 Возвращает false
```

<a id="sym-997778"></a>

## UAnimGraphNode_CustomProperty::AddSourceTargetProperties

Source/Editor/AnimGraph/Private/AnimGraphNode_CustomProperty.cpp, строка 327 · function

```
void UAnimGraphNode_CustomProperty::AddSourceTargetProperties(const FName & InSourcePropertyName,const FName & InTargetPropertyName)
```

AST · строки 327–335

```
329 Объявляет — FAnimNode_CustomProperty* CustomPropAnimNode = GetCustomPropertyNode();
330 Если (CustomPropAnimNode)
332   Вызывает CustomPropAnimNode->SourcePropertyNames.Add(InSourcePropertyName)
333   Вызывает CustomPropAnimNode->DestPropertyNames.Add(InTargetPropertyName)
```

<a id="sym-997779"></a>

## UAnimGraphNode_CustomProperty::GetTargetClass

Source/Editor/AnimGraph/Private/AnimGraphNode_CustomProperty.cpp, строка 337 · function

```
UClass * UAnimGraphNode_CustomProperty::GetTargetClass() const
```

AST · строки 337–346

```
339 Объявляет — const FAnimNode_CustomProperty* CustomPropAnimNode = GetCustomPropertyNode();
340 Если (CustomPropAnimNode)
342   Возвращает CustomPropAnimNode->GetTargetClass()
345 Возвращает nullptr
```

<a id="sym-997780"></a>

## UAnimGraphNode_CustomProperty::GetTargetSkeletonClass

Source/Editor/AnimGraph/Private/AnimGraphNode_CustomProperty.cpp, строка 348 · function

```
UClass * UAnimGraphNode_CustomProperty::GetTargetSkeletonClass() const
```

AST · строки 348–363

```
350 Объявляет — UClass* TargetClass = GetTargetClass();
351 Если (TargetClass && TargetClass->ClassGeneratedBy)
353   Объявляет — UBlueprint* Blueprint = CastChecked<UBlueprint>(TargetClass->ClassGeneratedBy);
354   Если (Blueprint)
356     Если (Blueprint->SkeletonGeneratedClass)
358       Возвращает Blueprint->SkeletonGeneratedClass
362 Возвращает TargetClass
```

<a id="sym-997781"></a>

## UAnimGraphNode_CustomProperty::OnStructuralPropertyChanged

Source/Editor/AnimGraph/Private/AnimGraphNode_CustomProperty.cpp, строка 365 · function

```
void UAnimGraphNode_CustomProperty::OnStructuralPropertyChanged(IDetailLayoutBuilder * DetailBuilder)
```

AST · строки 365–371

```
367 Если (DetailBuilder)
369   Вызывает DetailBuilder->ForceRefreshDetails()
```

<a id="sym-997782"></a>

## UAnimGraphNode_CustomProperty::SetCustomPinVisibility

Source/Editor/AnimGraph/Private/AnimGraphNode_CustomProperty.cpp, строка 373 · function

```
void UAnimGraphNode_CustomProperty::SetCustomPinVisibility(bool bInVisible,int32 InOptionalPinIndex)
```

AST · строки 373–384

```
375 Если (CustomPinProperties[InOptionalPinIndex].bShowPin != bInVisible)
377   Вызывает FOptionalPinManager::CacheShownPins(CustomPinProperties, OldShownPins)
379   Записывает в CustomPinProperties[InOptionalPinIndex].bShowPin значение bInVisible
381   Вызывает FOptionalPinManager::EvaluateOldShownPins(CustomPinProperties, OldShownPins, this)
382   Вызывает ReconstructNode()
```

<a id="sym-997783"></a>

## UAnimGraphNode_CustomProperty::PinConnectionListChanged

Source/Editor/AnimGraph/Private/AnimGraphNode_CustomProperty.cpp, строка 386 · function

```
void UAnimGraphNode_CustomProperty::PinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 386–393

```
388 Если (Pin->LinkedTo.Num() > 0)
391   Вызывает RemoveBindings(*GetPinTargetVariableName(Pin))
```

<a id="sym-997784"></a>

## UAnimGraphNode_CustomProperty::PostDuplicate

Source/Editor/AnimGraph/Private/AnimGraphNode_CustomProperty.cpp, строка 395 · function

```
void UAnimGraphNode_CustomProperty::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 395–423

```
397 Вызывает Super::PostDuplicate(bDuplicateForPIE)
399 Если (GetBinding())
401   Объявляет — const FString NewGUID = NodeGuid.ToString();
403   Вызывает GetMutableBinding()->UpdateBindingNames([this, NewGUID](const FString& InOldBindingName) { // Check pins for (UEdGraphPin* Pin : Pins) { FString PinTargetVariableNameBase = GetPinTargetVariableNameBase(Pin->GetFName()); if (InOldBindingName.StartsWith(PinTargetVariableNameBase)) { // Replace GUID with this node's if it differs FString OldGUID = InOldBindingName.RightChop(PinTargetVariableNameBase.Len()); if (OldGUID != NewGUID) { return InOldBindingName.Replace(*OldGUID, *NewGUID); } } } return InOldBindingName; })
```

<a id="sym-997785"></a>

## UAnimGraphNode_CustomProperty::PostDuplicate::__anon9a4884980302

Source/Editor/AnimGraph/Private/AnimGraphNode_CustomProperty.cpp, строка 404 · function

```
UAnimGraphNode_CustomProperty::PostDuplicate::__anon9a4884980302(const FString& InOldBindingName)
```

Лямбда AST · строки 404–421

```
403 Захват лямбды — [this, NewGUID]
406 Перебор — for (UEdGraphPin* Pin : Pins)
408   Объявляет — FString PinTargetVariableNameBase = GetPinTargetVariableNameBase(Pin->GetFName());
409   Если (InOldBindingName.StartsWith(PinTargetVariableNameBase))
412     Объявляет — FString OldGUID = InOldBindingName.RightChop(PinTargetVariableNameBase.Len());
413     Если (OldGUID != NewGUID)
415       Возвращает InOldBindingName.Replace(*OldGUID, *NewGUID)
420 Возвращает InOldBindingName
```

<a id="sym-997786"></a>

## UAnimGraphNode_CustomTransitionResult::UAnimGraphNode_CustomTransitionResult

Source/Editor/AnimGraph/Private/AnimGraphNode_CustomTransitionResult.cpp, строка 14 · function

```
UAnimGraphNode_CustomTransitionResult::UAnimGraphNode_CustomTransitionResult(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–17

```
15 Инициализирует — : Super(ObjectInitializer)
16 Пустое тело функции.
```

<a id="sym-997787"></a>

## UAnimGraphNode_CustomTransitionResult::GetNodeTitleColor

Source/Editor/AnimGraph/Private/AnimGraphNode_CustomTransitionResult.cpp, строка 19 · function

```
FLinearColor UAnimGraphNode_CustomTransitionResult::GetNodeTitleColor() const
```

AST · строки 19–22

```
21 Возвращает GetDefault<UGraphEditorSettings>()->ResultNodeTitleColor
```

<a id="sym-997788"></a>

## UAnimGraphNode_CustomTransitionResult::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_CustomTransitionResult.cpp, строка 24 · function

```
FText UAnimGraphNode_CustomTransitionResult::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_CustomTransitionResult_Tooltip", "Result node for a custom transition blend graph". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает LOCTEXT("AnimGraphNode_CustomTransitionResult_Tooltip", "Result node for a custom transition blend graph")
```

<a id="sym-997789"></a>

## UAnimGraphNode_CustomTransitionResult::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_CustomTransitionResult.cpp, строка 29 · function

```
FText UAnimGraphNode_CustomTransitionResult::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_CustomTransitionResult_Title", "Custom Transition Blend Result". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает LOCTEXT("AnimGraphNode_CustomTransitionResult_Title", "Custom Transition Blend Result")
```

<a id="sym-997790"></a>

## UAnimGraphNode_DeadBlending::Serialize

Source/Editor/AnimGraph/Private/AnimGraphNode_DeadBlending.cpp, строка 13 · function

```
void UAnimGraphNode_DeadBlending::Serialize(FArchive & Ar)
```

AST · строки 13–29

```
16 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
17 Если (Ar.IsLoading())
19   Объявляет — const int32 CustomVersion = Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID);
20   Если (CustomVersion < FFortniteMainBranchObjectVersion::ChangeDefaultAlphaBlendType)
24     Записывает в Node.DefaultBlendMode значение EAlphaBlendOption::Linear
28 Вызывает Super::Serialize(Ar)
```

<a id="sym-997791"></a>

## UAnimGraphNode_DeadBlending::GetNodeTitleColor

Source/Editor/AnimGraph/Private/AnimGraphNode_DeadBlending.cpp, строка 31 · function

```
FLinearColor UAnimGraphNode_DeadBlending::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.0f, 0.1f, 0.2f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает FLinearColor(0.0f, 0.1f, 0.2f)
```

<a id="sym-997792"></a>

## UAnimGraphNode_DeadBlending::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_DeadBlending.cpp, строка 36 · function

```
FText UAnimGraphNode_DeadBlending::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeToolTip", "Performs inertialization using the Dead Blending algorithm.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает LOCTEXT("NodeToolTip", "Performs inertialization using the Dead Blending algorithm.")
```

<a id="sym-997793"></a>

## UAnimGraphNode_DeadBlending::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_DeadBlending.cpp, строка 41 · function

```
FText UAnimGraphNode_DeadBlending::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Dead Blending". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает LOCTEXT("NodeTitle", "Dead Blending")
```

<a id="sym-997794"></a>

## UAnimGraphNode_DeadBlending::GetMenuCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_DeadBlending.cpp, строка 46 · function

```
FText UAnimGraphNode_DeadBlending::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "NodeCategory", "Animation|Misc.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает LOCTEXT("NodeCategory", "Animation|Misc.")
```

<a id="sym-997795"></a>

## UAnimGraphNode_DeadBlending::GetInputLinkAttributes

Source/Editor/AnimGraph/Private/AnimGraphNode_DeadBlending.cpp, строка 51 · function

```
void UAnimGraphNode_DeadBlending::GetInputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

Передаёт управление OutAttributes.Add с аргументами UE::Anim::IInertializationRequester::Attribute. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает OutAttributes.Add(UE::Anim::IInertializationRequester::Attribute)
```

<a id="sym-997796"></a>

## UAnimGraphNode_DeadBlending::OnCopyTermDefaultsToDefaultObject

Source/Editor/AnimGraph/Private/AnimGraphNode_DeadBlending.cpp, строка 56 · function

```
void UAnimGraphNode_DeadBlending::OnCopyTermDefaultsToDefaultObject(IAnimBlueprintCopyTermDefaultsContext & InCompilationContext,IAnimBlueprintNodeCopyTermDefaultsContext & InPerNodeContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 56–62

```
58 Объявляет — UAnimGraphNode_DeadBlending* TrueNode = InCompilationContext.GetMessageLog().FindSourceObjectTypeChecked<UAnimGraphNode_DeadBlending>(this);
60 Объявляет — FAnimNode_DeadBlending* DestinationNode = reinterpret_cast<FAnimNode_DeadBlending*>(InPerNodeContext.GetDestinationPtr());
61 Вызывает DestinationNode->SetTag(TrueNode->GetTag())
```

<a id="sym-997797"></a>

## UAnimGraphNode_Fabrik::UAnimGraphNode_Fabrik

Source/Editor/AnimGraph/Private/AnimGraphNode_Fabrik.cpp, строка 16 · function

```
UAnimGraphNode_Fabrik::UAnimGraphNode_Fabrik(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–19

```
17 Инициализирует — : Super(ObjectInitializer)
18 Пустое тело функции.
```

<a id="sym-997798"></a>

## UAnimGraphNode_Fabrik::GetControllerDescription

Source/Editor/AnimGraph/Private/AnimGraphNode_Fabrik.cpp, строка 21 · function

```
FText UAnimGraphNode_Fabrik::GetControllerDescription() const
```

Возвращает результат LOCTEXT с аргументами "Fabrik", "FABRIK". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает LOCTEXT("Fabrik", "FABRIK")
```

<a id="sym-997799"></a>

## UAnimGraphNode_Fabrik::Draw

Source/Editor/AnimGraph/Private/AnimGraphNode_Fabrik.cpp, строка 26 · function

```
void UAnimGraphNode_Fabrik::Draw(FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * PreviewSkelMeshComp) const
```

AST · строки 26–35

```
28 Если (PreviewSkelMeshComp)
30   Если (FAnimNode_Fabrik* ActiveNode = GetActiveInstanceNode<FAnimNode_Fabrik>(PreviewSkelMeshComp->GetAnimInstance()))
32     Вызывает ActiveNode->ConditionalDebugDraw(PDI, PreviewSkelMeshComp)
```

<a id="sym-997800"></a>

## UAnimGraphNode_Fabrik::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_Fabrik.cpp, строка 37 · function

```
FText UAnimGraphNode_Fabrik::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат GetControllerDescription без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает GetControllerDescription()
```

<a id="sym-997801"></a>

## UAnimGraphNode_Fabrik::CopyNodeDataToPreviewNode

Source/Editor/AnimGraph/Private/AnimGraphNode_Fabrik.cpp, строка 42 · function

```
void UAnimGraphNode_Fabrik::CopyNodeDataToPreviewNode(FAnimNode_Base * InPreviewNode)
```

AST · строки 42–48

```
44 Объявляет — FAnimNode_Fabrik* Fabrik = static_cast<FAnimNode_Fabrik*>(InPreviewNode);
47 Записывает в Fabrik->EffectorTransform значение Node.EffectorTransform
```

<a id="sym-997802"></a>

## UAnimGraphNode_Fabrik::GetEditorMode

Source/Editor/AnimGraph/Private/AnimGraphNode_Fabrik.cpp, строка 50 · function

```
FEditorModeID UAnimGraphNode_Fabrik::GetEditorMode() const
```

AST · строки 50–53

```
52 Возвращает AnimNodeEditModes::Fabrik
```

<a id="sym-997803"></a>

## UAnimGraphNode_Fabrik::Serialize

Source/Editor/AnimGraph/Private/AnimGraphNode_Fabrik.cpp, строка 55 · function

```
void UAnimGraphNode_Fabrik::Serialize(FArchive & Ar)
```

AST · строки 55–70

```
57 Вызывает Super::Serialize(Ar)
59 Вызывает Ar.UsingCustomVersion(FAnimationCustomVersion::GUID)
61 Объявляет — const int32 CustomAnimVersion = Ar.CustomVer(FAnimationCustomVersion::GUID);
63 Если (CustomAnimVersion < FAnimationCustomVersion::ConvertIKToSupportBoneSocketTarget)
65   Если (Node.EffectorTransformBone_DEPRECATED.BoneName != NAME_None)
67     Записывает в Node.EffectorTarget значение FBoneSocketTarget(Node.EffectorTransformBone_DEPRECATED.BoneName)
```

<a id="sym-997804"></a>

## UAnimGraphNode_HandIKRetargeting::UAnimGraphNode_HandIKRetargeting

Source/Editor/AnimGraph/Private/AnimGraphNode_HandIKRetargeting.cpp, строка 12 · function

```
UAnimGraphNode_HandIKRetargeting::UAnimGraphNode_HandIKRetargeting(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-997805"></a>

## UAnimGraphNode_HandIKRetargeting::GetControllerDescription

Source/Editor/AnimGraph/Private/AnimGraphNode_HandIKRetargeting.cpp, строка 17 · function

```
FText UAnimGraphNode_HandIKRetargeting::GetControllerDescription() const
```

Возвращает результат LOCTEXT с аргументами "HandIKRetargeting", "Hand IK Retargeting". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает LOCTEXT("HandIKRetargeting", "Hand IK Retargeting")
```

<a id="sym-997806"></a>

## UAnimGraphNode_HandIKRetargeting::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_HandIKRetargeting.cpp, строка 22 · function

```
FText UAnimGraphNode_HandIKRetargeting::GetTooltipText() const
```

AST · строки 22–25

```
24 Возвращает LOCTEXT("AnimGraphNode_HandIKRetargeting_Tooltip", "Handle re-targeting of IK Bone chain. Moves IK bone chain to meet FK hand bones, based on HandFKWeight (to favor either side). (0 = favor left hand, 1 = favor right hand, 0.5 = equal weight).")
```

<a id="sym-997807"></a>

## UAnimGraphNode_HandIKRetargeting::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_HandIKRetargeting.cpp, строка 27 · function

```
FText UAnimGraphNode_HandIKRetargeting::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат GetControllerDescription без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает GetControllerDescription()
```

<a id="sym-997808"></a>

## UAnimGraphNode_IdentityPose::UAnimGraphNode_IdentityPose

Source/Editor/AnimGraph/Private/AnimGraphNode_IdentityPose.cpp, строка 12 · function

```
UAnimGraphNode_IdentityPose::UAnimGraphNode_IdentityPose(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–16

```
13 Инициализирует — : Super(ObjectInitializer)
15 Вызывает Node.SetRefPoseType(EIT_Additive)
```

<a id="sym-997809"></a>

## UAnimGraphNode_IdentityPose::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_IdentityPose.cpp, строка 18 · function

```
FText UAnimGraphNode_IdentityPose::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_IdentityPose_Tooltip", "Returns identity pose.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает LOCTEXT("AnimGraphNode_IdentityPose_Tooltip", "Returns identity pose.")
```

<a id="sym-997810"></a>

## UAnimGraphNode_IdentityPose::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_IdentityPose.cpp, строка 23 · function

```
FText UAnimGraphNode_IdentityPose::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_IdentityPose_Title", "Additive Identity Pose". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает LOCTEXT("AnimGraphNode_IdentityPose_Title", "Additive Identity Pose")
```

<a id="sym-997811"></a>

## UAnimGraphNode_Inertialization::GetNodeTitleColor

Source/Editor/AnimGraph/Private/AnimGraphNode_Inertialization.cpp, строка 12 · function

```
FLinearColor UAnimGraphNode_Inertialization::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.0f, 0.1f, 0.2f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает FLinearColor(0.0f, 0.1f, 0.2f)
```

<a id="sym-997812"></a>

## UAnimGraphNode_Inertialization::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_Inertialization.cpp, строка 17 · function

```
FText UAnimGraphNode_Inertialization::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeToolTip", "Inertialization". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает LOCTEXT("NodeToolTip", "Inertialization")
```

<a id="sym-997813"></a>

## UAnimGraphNode_Inertialization::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_Inertialization.cpp, строка 22 · function

```
FText UAnimGraphNode_Inertialization::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Inertialization". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает LOCTEXT("NodeTitle", "Inertialization")
```

<a id="sym-997814"></a>

## UAnimGraphNode_Inertialization::GetMenuCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_Inertialization.cpp, строка 27 · function

```
FText UAnimGraphNode_Inertialization::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "NodeCategory", "Animation|Misc.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает LOCTEXT("NodeCategory", "Animation|Misc.")
```

<a id="sym-997815"></a>

## UAnimGraphNode_Inertialization::GetInputLinkAttributes

Source/Editor/AnimGraph/Private/AnimGraphNode_Inertialization.cpp, строка 32 · function

```
void UAnimGraphNode_Inertialization::GetInputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

Передаёт управление OutAttributes.Add с аргументами UE::Anim::IInertializationRequester::Attribute. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает OutAttributes.Add(UE::Anim::IInertializationRequester::Attribute)
```

<a id="sym-997816"></a>

## UAnimGraphNode_Inertialization::OnCopyTermDefaultsToDefaultObject

Source/Editor/AnimGraph/Private/AnimGraphNode_Inertialization.cpp, строка 37 · function

```
void UAnimGraphNode_Inertialization::OnCopyTermDefaultsToDefaultObject(IAnimBlueprintCopyTermDefaultsContext & InCompilationContext,IAnimBlueprintNodeCopyTermDefaultsContext & InPerNodeContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 37–43

```
39 Объявляет — UAnimGraphNode_Inertialization* TrueNode = InCompilationContext.GetMessageLog().FindSourceObjectTypeChecked<UAnimGraphNode_Inertialization>(this);
41 Объявляет — FAnimNode_Inertialization* DestinationNode = reinterpret_cast<FAnimNode_Inertialization*>(InPerNodeContext.GetDestinationPtr());
42 Вызывает DestinationNode->SetTag(TrueNode->GetTag())
```

<a id="sym-997817"></a>

## UAnimGraphNode_LayeredBoneBlend::UAnimGraphNode_LayeredBoneBlend

Source/Editor/AnimGraph/Private/AnimGraphNode_LayeredBoneBlend.cpp, строка 21 · function

```
UAnimGraphNode_LayeredBoneBlend::UAnimGraphNode_LayeredBoneBlend(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–25

```
22 Инициализирует — : Super(ObjectInitializer)
24 Вызывает Node.AddFirstPose()
```

<a id="sym-997818"></a>

## UAnimGraphNode_LayeredBoneBlend::GetNodeTitleColor

Source/Editor/AnimGraph/Private/AnimGraphNode_LayeredBoneBlend.cpp, строка 27 · function

```
FLinearColor UAnimGraphNode_LayeredBoneBlend::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.2f, 0.8f, 0.2f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает FLinearColor(0.2f, 0.8f, 0.2f)
```

<a id="sym-997819"></a>

## UAnimGraphNode_LayeredBoneBlend::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_LayeredBoneBlend.cpp, строка 32 · function

```
FText UAnimGraphNode_LayeredBoneBlend::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_LayeredBoneBlend_Tooltip", "Layered blend per bone". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает LOCTEXT("AnimGraphNode_LayeredBoneBlend_Tooltip", "Layered blend per bone")
```

<a id="sym-997820"></a>

## UAnimGraphNode_LayeredBoneBlend::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_LayeredBoneBlend.cpp, строка 37 · function

```
FText UAnimGraphNode_LayeredBoneBlend::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_LayeredBoneBlend_Title", "Layered blend per bone". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает LOCTEXT("AnimGraphNode_LayeredBoneBlend_Title", "Layered blend per bone")
```

<a id="sym-997821"></a>

## UAnimGraphNode_LayeredBoneBlend::PostEditChangeProperty

Source/Editor/AnimGraph/Private/AnimGraphNode_LayeredBoneBlend.cpp, строка 42 · function

```
void UAnimGraphNode_LayeredBoneBlend::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 42–58

```
44 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : NAME_None);
47 Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_LayeredBoneBlend, BlendMode))
50   Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeBlendMode", "Change Blend Mode"));
51   Вызывает Modify()
52   Вызывает Node.SyncBlendMasksAndLayers()
54   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
57 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-997822"></a>

## UAnimGraphNode_LayeredBoneBlend::GetNodeCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_LayeredBoneBlend.cpp, строка 60 · function

```
FString UAnimGraphNode_LayeredBoneBlend::GetNodeCategory() const
```

Возвращает результат TEXT с аргументами "Animation|Blends". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает TEXT("Animation|Blends")
```

<a id="sym-997823"></a>

## UAnimGraphNode_LayeredBoneBlend::CustomizeDetails

Source/Editor/AnimGraph/Private/AnimGraphNode_LayeredBoneBlend.cpp, строка 65 · function

```
void UAnimGraphNode_LayeredBoneBlend::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 65–80

```
67 Объявляет — TSharedRef<IPropertyHandle> NodeHandle = DetailBuilder.GetProperty(FName(TEXT("Node")), GetClass());
69 Если (Node.BlendMode != ELayeredBoneBlendMode::BranchFilter)
71   Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_LayeredBoneBlend, LayerSetup)))
74 Если (Node.BlendMode != ELayeredBoneBlendMode::BlendMask)
76   Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_LayeredBoneBlend, BlendMasks)))
79 Вызывает Super::CustomizeDetails(DetailBuilder)
```

<a id="sym-997824"></a>

## UAnimGraphNode_LayeredBoneBlend::PreloadRequiredAssets

Source/Editor/AnimGraph/Private/AnimGraphNode_LayeredBoneBlend.cpp, строка 82 · function

```
void UAnimGraphNode_LayeredBoneBlend::PreloadRequiredAssets()
```

AST · строки 82–96

```
85 Если (Node.BlendMode == ELayeredBoneBlendMode::BlendMask)
87   Объявляет — int32 NumBlendMasks = Node.BlendMasks.Num();
88   Цикл — for (int32 MaskIndex = 0; MaskIndex < NumBlendMasks; ++MaskIndex)
90     Объявляет — UBlendProfile* BlendMask = Node.BlendMasks[MaskIndex];
91     Вызывает PreloadObject(BlendMask)
95 Вызывает Super::PreloadRequiredAssets()
```

<a id="sym-997825"></a>

## UAnimGraphNode_LayeredBoneBlend::AddPinToBlendByFilter

Source/Editor/AnimGraph/Private/AnimGraphNode_LayeredBoneBlend.cpp, строка 98 · function

```
void UAnimGraphNode_LayeredBoneBlend::AddPinToBlendByFilter()
```

AST · строки 98–106

```
100 Объявляет — FScopedTransaction Transaction( LOCTEXT("AddPinToBlend", "AddPinToBlendByFilter") );
101 Вызывает Modify()
103 Вызывает Node.AddPose()
104 Вызывает ReconstructNode()
105 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
```

<a id="sym-997826"></a>

## UAnimGraphNode_LayeredBoneBlend::RemovePinFromBlendByFilter

Source/Editor/AnimGraph/Private/AnimGraphNode_LayeredBoneBlend.cpp, строка 108 · function

```
void UAnimGraphNode_LayeredBoneBlend::RemovePinFromBlendByFilter(UEdGraphPin * Pin)
```

AST · строки 108–126

```
110 Объявляет — FScopedTransaction Transaction( LOCTEXT("RemovePinFromBlend", "RemovePinFromBlendByFilter") );
111 Вызывает Modify()
113 Объявляет — FProperty* AssociatedProperty;
114 Объявляет — int32 ArrayIndex;
115 Вызывает GetPinAssociatedProperty(GetFNodeType(), Pin, /*out*/ AssociatedProperty, /*out*/ ArrayIndex)
117 Если (ArrayIndex != INDEX_NONE)
121   Записывает в RemovedPinArrayIndex значение ArrayIndex
122   Вызывает Node.RemovePose(ArrayIndex)
123   Вызывает ReconstructNode()
124   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
```

<a id="sym-997827"></a>

## UAnimGraphNode_LayeredBoneBlend::GetNodeContextMenuActions

Source/Editor/AnimGraph/Private/AnimGraphNode_LayeredBoneBlend.cpp, строка 128 · function

```
void UAnimGraphNode_LayeredBoneBlend::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 128–149

```
130 Если (!Context->bIsDebugging)
133   Объявляет — FToolMenuSection& Section = Menu->AddSection("AnimGraphNodeLayeredBoneblend", LOCTEXT("LayeredBoneBlend", "Layered Bone Blend"));
134   Если (Context->Pin != NULL)
137     Если (Context->Pin->Direction == EGPD_Input)
140       Вызывает Section.AddMenuEntry(FAnimGraphCommands::Get().RemoveBlendListPin)
143   Иначе
145     Вызывает Section.AddMenuEntry(FAnimGraphCommands::Get().AddBlendListPin)
```

<a id="sym-997828"></a>

## UAnimGraphNode_LayeredBoneBlend::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_LayeredBoneBlend.cpp, строка 151 · function

```
void UAnimGraphNode_LayeredBoneBlend::ValidateAnimNodeDuringCompilation(class USkeleton * ForSkeleton,class FCompilerResultsLog & MessageLog)
```

AST · строки 151–188

```
153 Вызывает UAnimGraphNode_Base::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
155 Объявляет — bool bCompilationError = false;
157 Если (Node.BlendMode == ELayeredBoneBlendMode::BlendMask)
159   Объявляет — int32 NumBlendMasks = Node.BlendMasks.Num();
160   Цикл — for (int32 MaskIndex = 0; MaskIndex < NumBlendMasks; ++MaskIndex)
162     Объявляет — const UBlendProfile* BlendMask = Node.BlendMasks[MaskIndex];
163     Если (BlendMask == nullptr && !GetAnimBlueprint()->bIsTemplate)
165       Вызывает MessageLog.Error(*FText::Format(LOCTEXT("LayeredBlendNullMask", "@@ has null BlendMask for Blend Pose {0}. "), FText::AsNumber(MaskIndex)).ToString(), this, BlendMask)
166       Записывает в bCompilationError значение true
169     Если (BlendMask && BlendMask->Mode != EBlendProfileMode::BlendMask)
171       Вызывает MessageLog.Error(*FText::Format(LOCTEXT("LayeredBlendProfileModeError", "@@ is using a BlendProfile(@@) without a BlendMask mode for Blend Pose {0}. "), FText::AsNumber(MaskIndex)).ToString(), this, BlendMask)
172       Записывает в bCompilationError значение true
178 Если (bCompilationError)
180   Завершает вызов без значения
184 Если (!Node.ArePerBoneBlendWeightsValid(ForSkeleton))
186   Вызывает Node.RebuildPerBoneBlendWeights(ForSkeleton)
```

<a id="sym-997829"></a>

## UAnimGraphNode_LayeredBoneBlend::Serialize

Source/Editor/AnimGraph/Private/AnimGraphNode_LayeredBoneBlend.cpp, строка 190 · function

```
void UAnimGraphNode_LayeredBoneBlend::Serialize(FArchive & Ar)
```

AST · строки 190–200

```
192 Вызывает Super::Serialize(Ar)
194 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
196 Если (Ar.IsLoading() && Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::AnimLayeredBoneBlendMasksFix)
198   Вызывает Node.SyncBlendMasksAndLayers()
```

<a id="sym-997830"></a>

## UAnimGraphNode_LayeredBoneBlend::PostLoad

Source/Editor/AnimGraph/Private/AnimGraphNode_LayeredBoneBlend.cpp, строка 202 · function

```
void UAnimGraphNode_LayeredBoneBlend::PostLoad()
```

AST · строки 202–218

```
204 Вызывает Super::PostLoad()
207 Если (Node.BlendMode == ELayeredBoneBlendMode::BlendMask)
209   Объявляет — int32 NumBlendMasks = Node.BlendMasks.Num();
210   Цикл — for (int32 MaskIndex = 0; MaskIndex < NumBlendMasks; ++MaskIndex)
212     Если (UBlendProfile* BlendMask = Node.BlendMasks[MaskIndex])
214       Вызывает BlendMask->ConditionalPostLoad()
```

<a id="sym-997831"></a>

## UAnimGraphNode_LegIK::UAnimGraphNode_LegIK

Source/Editor/AnimGraph/Private/AnimGraphNode_LegIK.cpp, строка 13 · function

```
UAnimGraphNode_LegIK::UAnimGraphNode_LegIK(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–16

```
14 Инициализирует — : Super(ObjectInitializer)
15 Пустое тело функции.
```

<a id="sym-997832"></a>

## UAnimGraphNode_LegIK::GetControllerDescription

Source/Editor/AnimGraph/Private/AnimGraphNode_LegIK.cpp, строка 18 · function

```
FText UAnimGraphNode_LegIK::GetControllerDescription() const
```

Возвращает результат LOCTEXT с аргументами "LegIK", "Leg IK". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает LOCTEXT("LegIK", "Leg IK")
```

<a id="sym-997833"></a>

## UAnimGraphNode_LegIK::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_LegIK.cpp, строка 23 · function

```
FText UAnimGraphNode_LegIK::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_LegIK_Tooltip", "IK node for multi-bone legs.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает LOCTEXT("AnimGraphNode_LegIK_Tooltip", "IK node for multi-bone legs.")
```

<a id="sym-997834"></a>

## UAnimGraphNode_LegIK::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_LegIK.cpp, строка 28 · function

```
FText UAnimGraphNode_LegIK::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат GetControllerDescription без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает GetControllerDescription()
```

<a id="sym-997835"></a>

## UAnimGraphNode_LegIK::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_LegIK.cpp, строка 33 · function

```
void UAnimGraphNode_LegIK::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

AST · строки 33–54

```
35 Если (Node.LegsDefinition.IsEmpty())
37   Вызывает MessageLog.Warning(*LOCTEXT("MissingLegsDefinition", "@@ - Legs Definition is empty").ToString(), this)
39 Иначе
39   Если (ForSkeleton)
41     Перебор — for (const FAnimLegIKDefinition& LegDefinition : Node.LegsDefinition)
43       Если (ForSkeleton->GetReferenceSkeleton().FindBoneIndex(LegDefinition.FKFootBone.BoneName) == INDEX_NONE)
45         Вызывает MessageLog.Warning(*LOCTEXT("InvalidFKFootBone", "@@ - Invalid FKFoot Bone in Legs Definition").ToString(), this)
48       Если (ForSkeleton->GetReferenceSkeleton().FindBoneIndex(LegDefinition.IKFootBone.BoneName) == INDEX_NONE)
50         Вызывает MessageLog.Warning(*LOCTEXT("InvalidIKFootBone", "@@ - Invalid IKFoot Bone in Legs Definition").ToString(), this)
```

<a id="sym-997836"></a>

## UAnimGraphNode_LinkedAnimGraph::PostPasteNode

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraph.cpp, строка 20 · function

```
void UAnimGraphNode_LinkedAnimGraph::PostPasteNode()
```

AST · строки 20–38

```
22 Вызывает Super::PostPasteNode()
25 Если (UClass* InstanceClass = GetTargetClass())
27   Если (UAnimBlueprint* LinkedBlueprint = Cast<UAnimBlueprint>(UBlueprint::GetBlueprintFromClass(InstanceClass)))
29     Если (UAnimBlueprint* ThisBlueprint = GetAnimBlueprint())
31       Если (!LinkedBlueprint->bIsTemplate && !ThisBlueprint->bIsTemplate && LinkedBlueprint->TargetSkeleton != ThisBlueprint->TargetSkeleton)
33         Записывает в Node.InstanceClass значение nullptr
```

<a id="sym-997837"></a>

## UAnimGraphNode_LinkedAnimGraph::GetExternalGraphs

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraph.cpp, строка 40 · function

```
TArray<UEdGraph * > UAnimGraphNode_LinkedAnimGraph::GetExternalGraphs() const
```

AST · строки 40–57

```
42 Если (UClass* InstanceClass = GetTargetClass())
44   Если (UAnimBlueprint* LinkedBlueprint = Cast<UAnimBlueprint>(UBlueprint::GetBlueprintFromClass(InstanceClass)))
46     Перебор — for(UEdGraph* Graph : LinkedBlueprint->FunctionGraphs)
48       Если (Graph->GetFName() == UEdGraphSchema_K2::GN_AnimGraph)
50         Возвращает { Graph }
56 Возвращает TArray<UEdGraph*>()
```

<a id="sym-997838"></a>

## UAnimGraphNode_LinkedAnimGraph::SetupFromAsset

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraph.cpp, строка 59 · function

```
void UAnimGraphNode_LinkedAnimGraph::SetupFromAsset(const FAssetData & InAssetData,bool bInIsTemplateNode)
```

AST · строки 59–86

```
61 Если (InAssetData.IsValid())
63   Вызывает InAssetData.GetTagValue("TargetSkeleton", SkeletonName)
64   Если (SkeletonName == TEXT("None"))
66     Вызывает SkeletonName.Empty()
69   Объявляет — FString TagTemplateValue;
70   Вызывает InAssetData.GetTagValue("bIsTemplate", TagTemplateValue)
71   Записывает в bIsTemplateAnimBlueprint значение TagTemplateValue.Equals(TEXT("True"))
73   Объявляет — FString BlueprintTypeValue;
74   Вызывает InAssetData.GetTagValue("BlueprintType", BlueprintTypeValue)
75   Записывает в bIsInterfaceBlueprint значение BlueprintTypeValue.Equals(TEXT("BPTYPE_Interface"))
77   Если (!bInIsTemplateNode)
79     Объявляет — UAnimBlueprint* AnimBlueprint = CastChecked<UAnimBlueprint>(InAssetData.GetAsset());
80     Записывает в Node.InstanceClass значение AnimBlueprint->GeneratedClass.Get()
85 Вызывает FunctionReference.SetExternalMember(UEdGraphSchema_K2::GN_AnimGraph, GetTargetClass())
```

<a id="sym-997839"></a>

## UAnimGraphNode_LinkedAnimGraph::GetMenuActions

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraph.cpp, строка 88 · function

```
void UAnimGraphNode_LinkedAnimGraph::GetMenuActions(FBlueprintActionDatabaseRegistrar & InActionRegistrar) const
```

AST · строки 88–152

```
90 Вызывает UAnimGraphNode_AssetPlayerBase::GetMenuActionsHelper( InActionRegistrar, GetClass(), { UAnimBlueprint::StaticClass()}, { }, [](const FAssetData& InAssetData, UClass* InClass) { if(InAssetData.IsValid()) { FText DisplayName; InAssetData.GetTagValue(FBlueprintTags::BlueprintDisplayName, DisplayName); if(!DisplayName.IsEmpty()) { return DisplayName; } else { return FText::Format(LOCTEXT("MenuDescFormat", "{0} - Linked Anim Graph"), FText::FromName(InAssetData.AssetName)); } } return LOCTEXT("MenuDesc", "Linked Anim Graph"); }, [](const FAssetData& InAssetData, UClass* InClass) { if(InAssetData.IsValid()) { FText Description; InAssetData.GetTagValue(FBlueprintTags::BlueprintDescription, Description); if(!Description.IsEmpty()) { return Description; } else { return FText::Format(LOCTEXT("MenuDescTooltipFormat", "Linked Anim Graph - Runs a linked anim graph in another instance to process animation\n'{0}'"), FText::FromString(InAssetData.GetObjectPathString())); } } else { return LOCTEXT("MenuDescTooltip", "Linked Anim Graph"); } }, [](UEdGraphNode* InNewNode, bool bInIsTemplateNode, const FAssetData InAssetData) { UAnimGraphNode_LinkedAnimGraph* GraphNode = CastChecked<UAnimGraphNode_LinkedAnimGraph>(InNewNode); GraphNode->SetupFromAsset(InAssetData, bInIsTemplateNode); }, nullptr, [](const FAssetData& InAssetData) { if(InAssetData.IsValid()) { FText Category; InAssetData.GetTagValue(FBlueprintTags::BlueprintCategory, Category); return Category; } else { return FText::GetEmpty(); } })
```

<a id="sym-997840"></a>

## UAnimGraphNode_LinkedAnimGraph::GetMenuActions::__anon2afc28660102

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraph.cpp, строка 96 · function

```
UAnimGraphNode_LinkedAnimGraph::GetMenuActions::__anon2afc28660102(const FAssetData& InAssetData, UClass* InClass)
```

Лямбда AST · строки 96–112

```
95 Захват лямбды — []
97 Если (InAssetData.IsValid())
99   Объявляет — FText DisplayName;
100   Вызывает InAssetData.GetTagValue(FBlueprintTags::BlueprintDisplayName, DisplayName)
101   Если (!DisplayName.IsEmpty())
103     Возвращает DisplayName
105   Иначе
107     Возвращает FText::Format(LOCTEXT("MenuDescFormat", "{0} - Linked Anim Graph"), FText::FromName(InAssetData.AssetName))
111 Возвращает LOCTEXT("MenuDesc", "Linked Anim Graph")
```

<a id="sym-997841"></a>

## UAnimGraphNode_LinkedAnimGraph::GetMenuActions::__anon2afc28660202

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraph.cpp, строка 114 · function

```
UAnimGraphNode_LinkedAnimGraph::GetMenuActions::__anon2afc28660202(const FAssetData& InAssetData, UClass* InClass)
```

Лямбда AST · строки 114–132

```
113 Захват лямбды — []
115 Если (InAssetData.IsValid())
117   Объявляет — FText Description;
118   Вызывает InAssetData.GetTagValue(FBlueprintTags::BlueprintDescription, Description)
119   Если (!Description.IsEmpty())
121     Возвращает Description
123   Иначе
125     Возвращает FText::Format(LOCTEXT("MenuDescTooltipFormat", "Linked Anim Graph - Runs a linked anim graph in another instance to process animation\n'{0}'"), FText::FromString(InAssetData.GetObjectPathString()))
128 Иначе
130   Возвращает LOCTEXT("MenuDescTooltip", "Linked Anim Graph")
```

<a id="sym-997842"></a>

## UAnimGraphNode_LinkedAnimGraph::GetMenuActions::__anon2afc28660302

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraph.cpp, строка 134 · function

```
UAnimGraphNode_LinkedAnimGraph::GetMenuActions::__anon2afc28660302(UEdGraphNode* InNewNode, bool bInIsTemplateNode, const FAssetData InAssetData)
```

Лямбда AST · строки 134–137

```
133 Захват лямбды — []
135 Объявляет — UAnimGraphNode_LinkedAnimGraph* GraphNode = CastChecked<UAnimGraphNode_LinkedAnimGraph>(InNewNode);
136 Вызывает GraphNode->SetupFromAsset(InAssetData, bInIsTemplateNode)
```

<a id="sym-997843"></a>

## UAnimGraphNode_LinkedAnimGraph::GetMenuActions::__anon2afc28660402

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraph.cpp, строка 140 · function

```
UAnimGraphNode_LinkedAnimGraph::GetMenuActions::__anon2afc28660402(const FAssetData& InAssetData)
```

Лямбда AST · строки 140–151

```
139 Захват лямбды — []
141 Если (InAssetData.IsValid())
143   Объявляет — FText Category;
144   Вызывает InAssetData.GetTagValue(FBlueprintTags::BlueprintCategory, Category)
145   Возвращает Category
147 Иначе
149   Возвращает FText::GetEmpty()
```

<a id="sym-997844"></a>

## UAnimGraphNode_LinkedAnimGraph::IsActionFilteredOut

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraph.cpp, строка 154 · function

```
bool UAnimGraphNode_LinkedAnimGraph::IsActionFilteredOut(class FBlueprintActionFilter const & Filter)
```

AST · строки 154–185

```
156 Объявляет — bool bIsFilteredOut = false;
158 Если (bIsInterfaceBlueprint)
160   Записывает в bIsFilteredOut значение true
162 Иначе
162   Если (!SkeletonName.IsEmpty())
164     Объявляет — FBlueprintActionContext const& FilterContext = Filter.Context;
166     Перебор — for (UBlueprint* Blueprint : FilterContext.Blueprints)
168       Если (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(Blueprint))
170         Если (!AnimBlueprint->IsCompatibleByAssetString(SkeletonName, bIsTemplateAnimBlueprint, bIsInterfaceBlueprint))
172           Записывает в bIsFilteredOut значение true
173           Выходит из ближайшего цикла или switch — break;
176       Иначе
179         Записывает в bIsFilteredOut значение true
180         Выходит из ближайшего цикла или switch — break;
184 Возвращает bIsFilteredOut
```

<a id="sym-997845"></a>

## UAnimGraphNode_LinkedAnimGraph::Serialize

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraph.cpp, строка 187 · function

```
void UAnimGraphNode_LinkedAnimGraph::Serialize(FArchive & Ar)
```

AST · строки 187–198

```
189 Вызывает Super::Serialize(Ar)
191 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
193 Если (Ar.IsLoading() && Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::AnimGraphNodeTaggingAdded)
196   Вызывает SetTagInternal(Node.Tag_DEPRECATED)
```

<a id="sym-997846"></a>

## UAnimGraphNode_LinkedAnimGraph::GetCustomPropertyNode

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraph.cpp, строка 200 · function

```
FAnimNode_CustomProperty * UAnimGraphNode_LinkedAnimGraph::GetCustomPropertyNode()
```

AST · строки 200–204

```
202 Объявляет — FAnimNode_CustomProperty* const RuntimeCustomPropertyNode = GetDebuggedAnimNode<FAnimNode_CustomProperty>();
203 Возвращает RuntimeCustomPropertyNode ? RuntimeCustomPropertyNode : &Node
```

<a id="sym-997847"></a>

## UAnimGraphNode_LinkedAnimGraph::GetCustomPropertyNode

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraph.cpp, строка 206 · function

```
const FAnimNode_CustomProperty * UAnimGraphNode_LinkedAnimGraph::GetCustomPropertyNode() const
```

AST · строки 206–210

```
208 Объявляет — const FAnimNode_CustomProperty* const RuntimeCustomPropertyNode = GetDebuggedAnimNode<FAnimNode_CustomProperty>();
209 Возвращает RuntimeCustomPropertyNode ? RuntimeCustomPropertyNode : &Node
```

<a id="sym-997848"></a>

## UAnimGraphNode_LinkedAnimGraph::GetLinkedAnimGraphNode

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraph.cpp, строка 212 · function

```
FAnimNode_LinkedAnimGraph * UAnimGraphNode_LinkedAnimGraph::GetLinkedAnimGraphNode()
```

AST · строки 212–216

```
214 Объявляет — FAnimNode_LinkedAnimGraph* const RuntimeLinkedAnimGraphNode = GetDebuggedAnimNode<FAnimNode_LinkedAnimGraph>();
215 Возвращает RuntimeLinkedAnimGraphNode ? RuntimeLinkedAnimGraphNode : &Node
```

<a id="sym-997849"></a>

## UAnimGraphNode_LinkedAnimGraph::GetLinkedAnimGraphNode

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraph.cpp, строка 218 · function

```
const FAnimNode_LinkedAnimGraph * UAnimGraphNode_LinkedAnimGraph::GetLinkedAnimGraphNode() const
```

AST · строки 218–222

```
220 Объявляет — const FAnimNode_LinkedAnimGraph* const RuntimeLinkedAnimGraphNode = GetDebuggedAnimNode<FAnimNode_LinkedAnimGraph>();
221 Возвращает RuntimeLinkedAnimGraphNode ? RuntimeLinkedAnimGraphNode : &Node
```

<a id="sym-997850"></a>

## UAnimGraphNode_LinkedAnimGraphBase::Serialize

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraphBase.cpp, строка 36 · function

```
void UAnimGraphNode_LinkedAnimGraphBase::Serialize(FArchive & Ar)
```

AST · строки 36–62

```
38 Вызывает Super::Serialize(Ar)
40 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
42 Если (Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::LinkedAnimGraphMemberReference)
47   Объявляет — const FAnimNode_LinkedAnimGraph& RuntimeNode = *GetLinkedAnimGraphNode();
48   Объявляет — const FName FunctionName = RuntimeNode.GetDynamicLinkFunctionName();
49   Объявляет — UClass* TargetClass = GetTargetSkeletonClass();
50   Если (FunctionName != NAME_None)
52     Если (TargetClass != nullptr)
54       Вызывает FunctionReference.SetExternalMember(FunctionName, TargetClass)
56     Иначе
58       Вызывает FunctionReference.SetSelfMember(FunctionName)
```

<a id="sym-997851"></a>

## UAnimGraphNode_LinkedAnimGraphBase::AllocatePoseLinks

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraphBase.cpp, строка 64 · function

```
void UAnimGraphNode_LinkedAnimGraphBase::AllocatePoseLinks()
```

AST · строки 64–85

```
66 Объявляет — FAnimNode_LinkedAnimGraph& RuntimeNode = *GetLinkedAnimGraphNode();
68 Вызывает RuntimeNode.InputPoses.Empty()
69 Вызывает RuntimeNode.InputPoseNames.Empty()
71 Перебор — for(UEdGraphPin* Pin : Pins)
73   Если (!Pin->bOrphanedPin)
75     Если (UAnimationGraphSchema::IsPosePin(Pin->PinType))
77       Если (Pin->Direction == EGPD_Input)
79         Вызывает RuntimeNode.InputPoses.AddDefaulted()
80         Вызывает RuntimeNode.InputPoseNames.Add(Pin->GetFName())
```

<a id="sym-997852"></a>

## UAnimGraphNode_LinkedAnimGraphBase::GetNodeTitleColor

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraphBase.cpp, строка 87 · function

```
FLinearColor UAnimGraphNode_LinkedAnimGraphBase::GetNodeTitleColor() const
```

AST · строки 87–104

```
89 Объявляет — TOptional<FLinearColor> Color;
91 Объявляет — UClass* TargetClass = GetTargetClass();
92 Если (TargetClass && TargetClass->ImplementsInterface(UAnimGraphNodeCustomizationInterface::StaticClass()))
94   Объявляет — FEditorScriptExecutionGuard AllowScripts;
95   Записывает в Color значение IAnimGraphNodeCustomizationInterface::Execute_GetTitleColor(TargetClass->GetDefaultObject())
98 Если (!Color.IsSet())
100   Возвращает GetDefaultNodeTitleColor()
103 Возвращает Color.GetValue()
```

<a id="sym-997853"></a>

## UAnimGraphNode_LinkedAnimGraphBase::GetIconAndTint

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraphBase.cpp, строка 106 · function

```
FSlateIcon UAnimGraphNode_LinkedAnimGraphBase::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 106–109

```
108 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.AnimBlueprint")
```

<a id="sym-997854"></a>

## UAnimGraphNode_LinkedAnimGraphBase::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraphBase.cpp, строка 111 · function

```
FText UAnimGraphNode_LinkedAnimGraphBase::GetTooltipText() const
```

AST · строки 111–134

```
113 Объявляет — TOptional<FText> TooltipText;
114 Объявляет — UClass* TargetClass = GetTargetClass();
117 Если (TargetClass == nullptr && FBlueprintNodeTemplateCache::IsTemplateOuter(GetGraph()))
119   Возвращает FText::GetEmpty()
122 Объявляет — static const FName NAME_Tooltip(TEXT("Tooltip"));
123 Если (TargetClass && TargetClass->HasMetaData(NAME_Tooltip))
125   Записывает в TooltipText значение TargetClass->GetMetaDataText(NAME_Tooltip)
128 Если (!TooltipText.IsSet() || TooltipText.GetValue().IsEmpty())
130   Возвращает LOCTEXT("ToolTip", "Runs a linked anim graph in another instance to process animation")
133 Возвращает TooltipText.GetValue()
```

<a id="sym-997855"></a>

## UAnimGraphNode_LinkedAnimGraphBase::GetMenuCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraphBase.cpp, строка 136 · function

```
FText UAnimGraphNode_LinkedAnimGraphBase::GetMenuCategory() const
```

AST · строки 136–152

```
138 Объявляет — TOptional<FText> Category;
139 Объявляет — UClass* TargetClass = GetTargetClass();
140 Объявляет — static const FName NAME_Category(TEXT("Category"));
141 Если (TargetClass && TargetClass->HasMetaData(NAME_Category))
143   Записывает в Category значение TargetClass->GetMetaDataText(NAME_Category)
146 Если (!Category.IsSet() || Category.GetValue().IsEmpty())
148   Возвращает LOCTEXT("LinkedAnimGraphCategory", "Animation|Linked Anim Graphs")
151 Возвращает Category.GetValue()
```

<a id="sym-997856"></a>

## UAnimGraphNode_LinkedAnimGraphBase::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraphBase.cpp, строка 154 · function

```
FText UAnimGraphNode_LinkedAnimGraphBase::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 154–204

```
156 Объявляет — TOptional<FText> Title;
157 Объявляет — UClass* TargetClass = GetTargetClass();
158 Объявляет — static const FName NAME_DisplayName(TEXT("DisplayName"));
159 Если (TargetClass && TargetClass->HasMetaData(NAME_DisplayName))
161   Записывает в Title значение TargetClass->GetMetaDataText(NAME_DisplayName)
164 Если (!Title.IsSet() || Title.GetValue().IsEmpty())
166   Объявляет — UAnimBlueprint* TargetAnimBlueprint = TargetClass ? CastChecked<UAnimBlueprint>(TargetClass->ClassGeneratedBy) : nullptr;
167   Объявляет — const FName TargetAnimBlueprintName = TargetAnimBlueprint ? TargetAnimBlueprint->GetFName() : NAME_None;
169   Объявляет — const FAnimNode_LinkedAnimGraph& Node = *GetLinkedAnimGraphNode();
171   Объявляет — FFormatNamedArguments Args;
172   Вызывает Args.Add(TEXT("NodeType"), LOCTEXT("Title", "Linked Anim Graph"))
173   Вызывает Args.Add(TEXT("TargetClass"), FText::FromName(TargetAnimBlueprintName))
175   Если (TitleType == ENodeTitleType::MenuTitle)
177     Записывает в Title значение LOCTEXT("Title", "Linked Anim Graph")
179   Иначе
179     Если (TitleType == ENodeTitleType::ListView)
181       Если (TargetClass)
183         Записывает в Title значение FText::Format(LOCTEXT("TitleListFormat", "{TargetClass}"), Args)
185       Иначе
187         Записывает в Title значение LOCTEXT("Title", "Linked Anim Graph")
190     Иначе
192       Если (TargetClass)
194         Записывает в Title значение FText::Format(LOCTEXT("TitleFormat", "{TargetClass}\n{NodeType}"), Args)
196       Иначе
198         Записывает в Title значение LOCTEXT("Title", "Linked Anim Graph")
203 Возвращает Title.GetValue()
```

<a id="sym-997857"></a>

## UAnimGraphNode_LinkedAnimGraphBase::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraphBase.cpp, строка 206 · function

```
void UAnimGraphNode_LinkedAnimGraphBase::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

AST · строки 206–239

```
208 Вызывает Super::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
210 Объявляет — UAnimBlueprint* AnimBP = CastChecked<UAnimBlueprint>(GetBlueprint());
212 Объявляет — UObject* OriginalNode = MessageLog.FindSourceObject(this);
214 Если (HasInstanceLoop())
216   Вызывает MessageLog.Error(TEXT("Detected loop in linked instance chain starting at @@ inside class @@"), this, AnimBP->GetAnimBlueprintGeneratedClass())
220 Объявляет — TArray<UEdGraph*> Graphs;
221 Вызывает AnimBP->GetAllGraphs(Graphs)
223 Объявляет — const FAnimNode_LinkedAnimGraph& Node = *GetLinkedAnimGraphNode();
226 Если (GetTargetClass() == AnimBP->GetAnimBlueprintGeneratedClass())
228   Вызывает MessageLog.Error(TEXT("Linked instance node @@ targets instance class @@ which it is inside, this would cause a loop."), this, AnimBP->GetAnimBlueprintGeneratedClass())
232 Если (UAnimBlueprint* TargetAnimBP = Cast<UAnimBlueprint>(UBlueprint::GetBlueprintFromClass(GetTargetClass())))
234   Если (!AnimBP->IsCompatible(TargetAnimBP))
236     Вызывает MessageLog.Error(TEXT("Linked instance node @@ targets instance class @@ which is incompatible."), this, GetTargetClass())
```

<a id="sym-997858"></a>

## UAnimGraphNode_LinkedAnimGraphBase::CreateOutputPins

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraphBase.cpp, строка 241 · function

```
void UAnimGraphNode_LinkedAnimGraphBase::CreateOutputPins()
```

AST · строки 241–271

```
243 Вызывает Super::CreateOutputPins()
247 Если (UClass* TargetClass = GetTargetSkeletonClass())
249   Если (UFunction* Function = FunctionReference.ResolveMember<UFunction>(TargetClass))
252     Объявляет — const FAnimNode_LinkedAnimGraph& Node = *GetLinkedAnimGraphNode();
253     Если (Node.GetDynamicLinkFunctionName() != FunctionReference.GetMemberName())
255       Вызывает HandleFunctionReferenceChanged(FunctionReference.GetMemberName())
258     Записывает в Function значение FBlueprintEditorUtils::GetMostUpToDateFunction(Function)
260     Вызывает IterateFunctionParameters(Function, [this](FName InName, FEdGraphPinType InPinType) { if(UAnimationGraphSchema::IsPosePin(InPinType)) { UEdGraphPin* NewPin = CreatePin(EEdGraphPinDirection::EGPD_Input, UAnimationGraphSchema::MakeLocalSpacePosePin(), InName); NewPin->PinFriendlyName = FText::FromName(InName); CustomizePinData(NewPin, InName, INDEX_NONE); } })
```

<a id="sym-997859"></a>

## UAnimGraphNode_LinkedAnimGraphBase::CreateOutputPins::__anon05896d410102

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraphBase.cpp, строка 261 · function

```
UAnimGraphNode_LinkedAnimGraphBase::CreateOutputPins::__anon05896d410102(FName InName, FEdGraphPinType InPinType)
```

Лямбда AST · строки 261–268

```
260 Захват лямбды — [this]
262 Если (UAnimationGraphSchema::IsPosePin(InPinType))
264   Объявляет — UEdGraphPin* NewPin = CreatePin(EEdGraphPinDirection::EGPD_Input, UAnimationGraphSchema::MakeLocalSpacePosePin(), InName);
265   Записывает в NewPin->PinFriendlyName значение FText::FromName(InName)
266   Вызывает CustomizePinData(NewPin, InName, INDEX_NONE)
```

<a id="sym-997860"></a>

## UAnimGraphNode_LinkedAnimGraphBase::PostEditChangeProperty

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraphBase.cpp, строка 273 · function

```
void UAnimGraphNode_LinkedAnimGraphBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 273–314

```
275 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
277 Объявляет — bool bRequiresNodeReconstruct = false;
278 Объявляет — FProperty* ChangedProperty = PropertyChangedEvent.Property;
280 Если (ChangedProperty)
282   Если (IsStructuralProperty(ChangedProperty))
285     Объявляет — const FAnimNode_LinkedAnimGraph& Node = *GetLinkedAnimGraphNode();
286     Объявляет — UClass* TargetClass = GetTargetSkeletonClass();
287     Объявляет — FName FunctionName = Node.GetDynamicLinkFunctionName();
288     Если (FunctionName != NAME_None)
290       Если (TargetClass != nullptr)
292         Объявляет — FGuid FunctionGuid;
293         Вызывает FBlueprintEditorUtils::GetFunctionGuidFromClassByFieldName(FBlueprintEditorUtils::GetMostUpToDateClass(TargetClass), FunctionName, FunctionGuid)
294         Вызывает FunctionReference.SetExternalMember(FunctionName, TargetClass, FunctionGuid)
296       Иначе
298         Вызывает FunctionReference.SetSelfMember(FunctionName)
301     Иначе
303       Записывает в FunctionReference значение FMemberReference()
306     Записывает в bRequiresNodeReconstruct значение true
310 Если (bRequiresNodeReconstruct)
312   Вызывает ReconstructNode()
```

<a id="sym-997861"></a>

## UAnimGraphNode_LinkedAnimGraphBase::HasInstanceLoop

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraphBase.cpp, строка 316 · function

```
bool UAnimGraphNode_LinkedAnimGraphBase::HasInstanceLoop()
```

AST · строки 316–321

```
318 Объявляет — TArray<FGuid> VisitedList;
319 Объявляет — TArray<FGuid> CurrentStack;
320 Возвращает HasInstanceLoop_Recursive(this, VisitedList, CurrentStack)
```

<a id="sym-997862"></a>

## UAnimGraphNode_LinkedAnimGraphBase::HasInstanceLoop_Recursive

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraphBase.cpp, строка 323 · function

```
bool UAnimGraphNode_LinkedAnimGraphBase::HasInstanceLoop_Recursive(UAnimGraphNode_LinkedAnimGraphBase * CurrNode,TArray<FGuid> & VisitedNodes,TArray<FGuid> & NodeStack)
```

AST · строки 323–355

```
325 Если (!VisitedNodes.Contains(CurrNode->NodeGuid))
327   Вызывает VisitedNodes.Add(CurrNode->NodeGuid)
328   Вызывает NodeStack.Add(CurrNode->NodeGuid)
330   Если (UAnimBlueprint* AnimBP = Cast<UAnimBlueprint>(UBlueprint::GetBlueprintFromClass(CurrNode->GetTargetClass())))
333     Объявляет — TArray<UEdGraph*> Graphs;
334     Вызывает AnimBP->GetAllGraphs(Graphs)
336     Перебор — for(UEdGraph* Graph : Graphs)
338       Объявляет — TArray<UAnimGraphNode_LinkedAnimGraphBase*> LinkedInstanceNodes;
339       Вызывает Graph->GetNodesOfClass(LinkedInstanceNodes)
341       Перебор — for(UAnimGraphNode_LinkedAnimGraphBase* LinkedInstanceNode : LinkedInstanceNodes)
344         Если ((!VisitedNodes.Contains(LinkedInstanceNode->NodeGuid) && HasInstanceLoop_Recursive(LinkedInstanceNode, VisitedNodes, NodeStack)) || NodeStack.Contains(LinkedInstanceNode->NodeGuid))
346           Возвращает true
353 Вызывает NodeStack.Remove(CurrNode->NodeGuid)
354 Возвращает false
```

<a id="sym-997863"></a>

## UAnimGraphNode_LinkedAnimGraphBase::CustomizeDetails

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraphBase.cpp, строка 357 · function

```
void UAnimGraphNode_LinkedAnimGraphBase::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 357–386

```
359 Вызывает Super::CustomizeDetails(DetailBuilder)
361 Вызывает GenerateExposedPinsDetails(DetailBuilder)
363 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(FName(TEXT("Settings")));
367 Объявляет — TSharedRef<IPropertyHandle> ClassHandle = DetailBuilder.GetProperty(TEXT("Node.InstanceClass"), GetClass());
368 Вызывает ClassHandle->MarkHiddenByCustomization()
370 Объявляет — FDetailWidgetRow& ClassWidgetRow = CategoryBuilder.AddCustomRow(LOCTEXT("FilterStringInstanceClass", "Instance Class"));
371 Операция — ClassWidgetRow.NameContent() [ ClassHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(250.0f) [ SNew(SObjectPropertyEntryBox) .ObjectPath_UObject(this, &UAnimGraphNode_LinkedAnimGraphBase::GetCurrentInstanceBlueprintPath) .AllowedClass(UAnimBlueprint::StaticClass()) .NewAssetFactories(TArray<UFactory*>()) .OnShouldFilterAsset(FOnShouldFilterAsset::CreateUObject(this, &UAnimGraphNode_LinkedAnimGraphBase::OnShouldFilterInstanceBlueprint)) .OnObjectChanged(FOnSetObject::CreateUObject(this, &UAnimGraphNode_LinkedAnimGraphBase::OnSetInstanceBlueprint, &DetailBuilder)) ]
```

<a id="sym-997864"></a>

## UAnimGraphNode_LinkedAnimGraphBase::GenerateExposedPinsDetails

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraphBase.cpp, строка 388 · function

```
void UAnimGraphNode_LinkedAnimGraphBase::GenerateExposedPinsDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 388–450

```
391 Если (DetailBuilder.GetSelectedObjects().Num() > 1)
393   Вызывает DetailBuilder.HideCategory(TEXT("Settings"))
394   Завершает вызов без значения
397 Объявляет — const FStructProperty* NodeProperty = GetFNodeProperty();
398 Если (NodeProperty == nullptr)
400   Завершает вызов без значения
403 Если (CustomPinProperties.Num() > 0)
405   Объявляет — TSharedRef<IPropertyHandle> NodePropertyHandle = DetailBuilder.GetProperty(NodeProperty->GetFName(), GetClass());
407   Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(FName(TEXT("Exposable Properties")));
409   Цикл — for(int32 OptionalPinIndex = 0; OptionalPinIndex < CustomPinProperties.Num(); ++OptionalPinIndex)
411     Объявляет — const FOptionalPinFromProperty& OptionalProperty = CustomPinProperties[OptionalPinIndex];
414     Объявляет — FProperty* Property = GetPinProperty(OptionalProperty.PropertyName);
416     Если (Property == nullptr)
418       Переходит к следующей итерации — continue;
421     Объявляет — FDetailWidgetRow& PropertyWidgetRow = CategoryBuilder.AddCustomRow(FText::FromString(Property->GetName()));
423     Объявляет — FName PropertyName = Property->GetFName();
424     Объявляет — FText PropertyTypeText = GetPropertyTypeText(Property);
426     Объявляет — FFormatNamedArguments Args;
427     Вызывает Args.Add(TEXT("PropertyName"), FText::FromName(PropertyName))
428     Вызывает Args.Add(TEXT("PropertyType"), PropertyTypeText)
430     Объявляет — FText TooltipText = FText::Format(LOCTEXT("PropertyTooltipText", "{PropertyName}\nType: {PropertyType}"), Args);
432     Операция — PropertyWidgetRow.NameContent() [ SNew(STextBlock) .Text(FText::FromString(Property->GetName())) .ToolTipText(TooltipText) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
440     Объявляет — TSharedPtr<SWidget> BindingWidget = UAnimationGraphSchema::MakeBindingWidgetForPin({ this }, PropertyName, false, true);
441     Если (BindingWidget.IsValid())
443       Операция — PropertyWidgetRow.ExtensionContent() [ BindingWidget.ToSharedRef() ]
```

<a id="sym-997865"></a>

## UAnimGraphNode_LinkedAnimGraphBase::IsStructuralProperty

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraphBase.cpp, строка 452 · function

```
bool UAnimGraphNode_LinkedAnimGraphBase::IsStructuralProperty(FProperty * InProperty) const
```

AST · строки 452–455

```
454 Возвращает InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(FAnimNode_LinkedAnimGraph, InstanceClass)
```

<a id="sym-997866"></a>

## UAnimGraphNode_LinkedAnimGraphBase::GetCurrentInstanceBlueprintPath

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraphBase.cpp, строка 457 · function

```
FString UAnimGraphNode_LinkedAnimGraphBase::GetCurrentInstanceBlueprintPath() const
```

AST · строки 457–472

```
459 Объявляет — UClass* InstanceClass = GetTargetClass();
461 Если (InstanceClass)
463   Объявляет — UBlueprint* ActualBlueprint = UBlueprint::GetBlueprintFromClass(InstanceClass);
465   Если (ActualBlueprint)
467     Возвращает ActualBlueprint->GetPathName()
471 Возвращает FString()
```

<a id="sym-997867"></a>

## UAnimGraphNode_LinkedAnimGraphBase::OnShouldFilterInstanceBlueprint

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraphBase.cpp, строка 474 · function

```
bool UAnimGraphNode_LinkedAnimGraphBase::OnShouldFilterInstanceBlueprint(const FAssetData & AssetData) const
```

AST · строки 474–500

```
477 Если (AssetData.IsAssetLoaded() && Cast<UBlueprint>(AssetData.GetAsset()) == GetBlueprint())
479   Возвращает true
483 Объявляет — FAssetDataTagMapSharedView::FFindTagResult TargetSkeletonResult = AssetData.TagsAndValues.FindTag("TargetSkeleton");
484 Объявляет — FAssetDataTagMapSharedView::FFindTagResult IsTemplateResult = AssetData.TagsAndValues.FindTag("bIsTemplate");
485 Объявляет — FAssetDataTagMapSharedView::FFindTagResult BlueprintTypeResult = AssetData.TagsAndValues.FindTag("BlueprintType");
486 Если (TargetSkeletonResult.IsSet())
488   Объявляет — const bool bIsTemplate = IsTemplateResult.IsSet() && IsTemplateResult.Equals(TEXT("True"));
489   Объявляет — const bool bIsInterface = BlueprintTypeResult.IsSet() && BlueprintTypeResult.Equals(TEXT("BPTYPE_Interface"));
490   Если (UAnimBlueprint* CurrentBlueprint = Cast<UAnimBlueprint>(GetBlueprint()))
492     Если (!CurrentBlueprint->IsCompatibleByAssetString(TargetSkeletonResult.GetValue(), bIsTemplate, bIsInterface))
494       Возвращает true
499 Возвращает false
```

<a id="sym-997868"></a>

## UAnimGraphNode_LinkedAnimGraphBase::OnSetInstanceBlueprint

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraphBase.cpp, строка 502 · function

```
void UAnimGraphNode_LinkedAnimGraphBase::OnSetInstanceBlueprint(const FAssetData & AssetData,IDetailLayoutBuilder * InDetailBuilder)
```

AST · строки 502–517

```
504 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetInstanceBlueprint", "Set Linked Blueprint"));
506 Вызывает Modify()
508 Объявляет — TSharedRef<IPropertyHandle> ClassHandle = InDetailBuilder->GetProperty(TEXT("Node.InstanceClass"), GetClass());
509 Если (UAnimBlueprint* Blueprint = Cast<UAnimBlueprint>(AssetData.GetAsset()))
511   Вызывает ClassHandle->SetValue(Blueprint->GetAnimBlueprintGeneratedClass())
513 Иначе
515   Вызывает ClassHandle->SetValue((UObject*)nullptr)
```

<a id="sym-997869"></a>

## UAnimGraphNode_LinkedAnimGraphBase::GetDefaultNodeTitleColor

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraphBase.cpp, строка 519 · function

```
FLinearColor UAnimGraphNode_LinkedAnimGraphBase::GetDefaultNodeTitleColor() const
```

AST · строки 519–522

```
521 Возвращает LinkedAnimGraphGraphNodeConstants::TitleColor
```

<a id="sym-997870"></a>

## UAnimGraphNode_LinkedAnimGraphBase::GetLinkIDLocation

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraphBase.cpp, строка 524 · function

```
FPoseLinkMappingRecord UAnimGraphNode_LinkedAnimGraphBase::GetLinkIDLocation(const UScriptStruct * NodeType,UEdGraphPin * SourcePin)
```

AST · строки 524–551

```
526 Объявляет — FPoseLinkMappingRecord Record = Super::GetLinkIDLocation(NodeType, SourcePin);
527 Если (Record.IsValid())
529   Возвращает Record
531 Иначе
531   Если (SourcePin->LinkedTo.Num() > 0 && SourcePin->Direction == EGPD_Input)
533     Объявляет — const FAnimNode_LinkedAnimGraph& Node = *GetLinkedAnimGraphNode();
535     Вызывает check(Node.InputPoses.Num() == Node.InputPoseNames.Num())
538     Если (UAnimGraphNode_Base* LinkedNode = Cast<UAnimGraphNode_Base>(FBlueprintEditorUtils::FindFirstCompilerRelevantNode(SourcePin->LinkedTo[0])))
540       Объявляет — FArrayProperty* ArrayProperty = FindFieldChecked<FArrayProperty>(NodeType, GET_MEMBER_NAME_CHECKED(FAnimNode_LinkedAnimGraph, InputPoses));
541       Объявляет — int32 ArrayIndex = INDEX_NONE;
542       Если (Node.InputPoseNames.Find(SourcePin->GetFName(), ArrayIndex))
544         Вызывает check(Node.InputPoses.IsValidIndex(ArrayIndex))
545         Возвращает FPoseLinkMappingRecord::MakeFromArrayEntry(this, LinkedNode, ArrayProperty, ArrayIndex)
550 Возвращает FPoseLinkMappingRecord::MakeInvalid()
```

<a id="sym-997871"></a>

## UAnimGraphNode_LinkedAnimGraphBase::GetOutputLinkAttributes

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraphBase.cpp, строка 553 · function

```
void UAnimGraphNode_LinkedAnimGraphBase::GetOutputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

AST · строки 553–561

```
556 Объявляет — const UAnimGraphAttributes* AnimGraphAttributes = GetDefault<UAnimGraphAttributes>();
557 Вызывает AnimGraphAttributes->ForEachAttribute([&OutAttributes](const FAnimGraphAttributeDesc& InDesc) { OutAttributes.Add(InDesc.Name); })
```

<a id="sym-997872"></a>

## UAnimGraphNode_LinkedAnimGraphBase::GetOutputLinkAttributes::__anon05896d410202

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraphBase.cpp, строка 558 · function

```
UAnimGraphNode_LinkedAnimGraphBase::GetOutputLinkAttributes::__anon05896d410202(const FAnimGraphAttributeDesc& InDesc)
```

Лямбда AST · строки 558–560

```
557 Захват лямбды — [&OutAttributes]
559 Вызывает OutAttributes.Add(InDesc.Name)
```

<a id="sym-997873"></a>

## UAnimGraphNode_LinkedAnimGraphBase::OnCopyTermDefaultsToDefaultObject

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraphBase.cpp, строка 563 · function

```
void UAnimGraphNode_LinkedAnimGraphBase::OnCopyTermDefaultsToDefaultObject(IAnimBlueprintCopyTermDefaultsContext & InCompilationContext,IAnimBlueprintNodeCopyTermDefaultsContext & InPerNodeContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 563–571

```
565 Вызывает Super::OnCopyTermDefaultsToDefaultObject(InCompilationContext, InPerNodeContext, OutCompiledData)
567 Объявляет — UAnimGraphNode_LinkedAnimGraphBase* TrueNode = InCompilationContext.GetMessageLog().FindSourceObjectTypeChecked<UAnimGraphNode_LinkedAnimGraphBase>(this);
569 Объявляет — FAnimNode_LinkedAnimGraph* DestinationNode = reinterpret_cast<FAnimNode_LinkedAnimGraph*>(InPerNodeContext.GetDestinationPtr());
570 Записывает в DestinationNode->NodeIndex значение InPerNodeContext.GetNodePropertyIndex()
```

<a id="sym-997874"></a>

## UAnimGraphNode_LinkedAnimGraphBase::GetRequiredExtensions

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraphBase.cpp, строка 573 · function

```
void UAnimGraphNode_LinkedAnimGraphBase::GetRequiredExtensions(TArray<TSubclassOf<UAnimBlueprintExtension>> & OutExtensions) const
```

AST · строки 573–576

```
575 Вызывает OutExtensions.Add(UAnimBlueprintExtension_LinkedAnimGraph::StaticClass())
```

<a id="sym-997875"></a>

## UAnimGraphNode_LinkedAnimGraphBase::GetEventNodeAction

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraphBase.cpp, строка 578 · function

```
TSharedPtr<FEdGraphSchemaAction> UAnimGraphNode_LinkedAnimGraphBase::GetEventNodeAction(const FText & ActionCategory)
```

AST · строки 578–583

```
580 Объявляет — TSharedPtr<FEdGraphSchemaAction_K2Event> NodeAction = MakeShareable(new FEdGraphSchemaAction_K2Event(ActionCategory, GetNodeTitle(ENodeTitleType::ListView), GetTooltipText(), 0));
581 Записывает в NodeAction->NodeTemplate значение this
582 Возвращает NodeAction
```

<a id="sym-997876"></a>

## UAnimGraphNode_LinkedAnimGraphBase::IterateFunctionParameters

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraphBase.cpp, строка 586 · function

```
void UAnimGraphNode_LinkedAnimGraphBase::IterateFunctionParameters(UFunction * InFunction,TFunctionRef<void (const FName &,const FEdGraphPinType &)> InFunc) const
```

AST · строки 586–616

```
588 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
590 Объявляет — auto IterateParam = [K2Schema, &InFunc](FProperty* InParam, bool bInPoses) { const bool bIsFunctionInput = !InParam->HasAnyPropertyFlags(CPF_OutParm) || InParam->HasAnyPropertyFlags(CPF_ReferenceParm); if (bIsFunctionInput) { FEdGraphPinType PinType; if(K2Schema->ConvertPropertyToPinType(InParam, PinType)) { if(UAnimationGraphSchema::IsPosePin(PinType) == bInPoses) { InFunc(InParam->GetFName(), PinType); } } } };
607 Цикл — for (TFieldIterator<FProperty> PropIt(InFunction); PropIt && (PropIt->PropertyFlags & CPF_Parm); ++PropIt)
609   Вызывает IterateParam(*PropIt, true)
612 Цикл — for (TFieldIterator<FProperty> PropIt(InFunction); PropIt && (PropIt->PropertyFlags & CPF_Parm); ++PropIt)
614   Вызывает IterateParam(*PropIt, false)
```

<a id="sym-997877"></a>

## UAnimGraphNode_LinkedAnimGraphBase::IterateFunctionParameters::__anon05896d410302

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimGraphBase.cpp, строка 591 · function

```
UAnimGraphNode_LinkedAnimGraphBase::IterateFunctionParameters::__anon05896d410302(FProperty* InParam, bool bInPoses)
```

Лямбда AST · строки 591–604

```
590 Захват лямбды — [K2Schema, &InFunc]
592 Объявляет — const bool bIsFunctionInput = !InParam->HasAnyPropertyFlags(CPF_OutParm) || InParam->HasAnyPropertyFlags(CPF_ReferenceParm);
593 Если (bIsFunctionInput)
595   Объявляет — FEdGraphPinType PinType;
596   Если (K2Schema->ConvertPropertyToPinType(InParam, PinType))
598     Если (UAnimationGraphSchema::IsPosePin(PinType) == bInPoses)
600       Вызывает InFunc(InParam->GetFName(), PinType)
```

<a id="sym-997878"></a>

## UAnimGraphNode_LinkedAnimLayer::Serialize

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 39 · function

```
void UAnimGraphNode_LinkedAnimLayer::Serialize(FArchive & Ar)
```

AST · строки 39–55

```
41 Вызывает Super::Serialize(Ar)
43 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
45 Если (Ar.IsLoading())
47   Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::AnimLayerGuidConformation)
49     Если (!InterfaceGuid.IsValid())
51       Записывает в InterfaceGuid значение GetGuidForLayer()
```

<a id="sym-997879"></a>

## UAnimGraphNode_LinkedAnimLayer::ReconstructNode

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 57 · function

```
void UAnimGraphNode_LinkedAnimLayer::ReconstructNode()
```

AST · строки 57–67

```
59 Если (SetObjectBeingDebuggedHandle.IsValid())
61   Вызывает GetBlueprint()->OnSetObjectBeingDebugged().Remove(SetObjectBeingDebuggedHandle)
64 Записывает в SetObjectBeingDebuggedHandle значение GetBlueprint()->OnSetObjectBeingDebugged().AddUObject(this, &UAnimGraphNode_LinkedAnimLayer::HandleSetObjectBeingDebugged)
66 Вызывает Super::ReconstructNode()
```

<a id="sym-997880"></a>

## UAnimGraphNode_LinkedAnimLayer::GetIconAndTint

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 69 · function

```
FSlateIcon UAnimGraphNode_LinkedAnimLayer::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 69–72

```
71 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.AnimLayerInterface")
```

<a id="sym-997881"></a>

## UAnimGraphNode_LinkedAnimLayer::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 74 · function

```
FText UAnimGraphNode_LinkedAnimLayer::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "ToolTip", "Runs another linked animation layer graph to process animation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает LOCTEXT("ToolTip", "Runs another linked animation layer graph to process animation")
```

<a id="sym-997882"></a>

## UAnimGraphNode_LinkedAnimLayer::GetPreviewNode

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 79 · function

```
FAnimNode_LinkedAnimLayer * UAnimGraphNode_LinkedAnimLayer::GetPreviewNode() const
```

AST · строки 79–102

```
81 Объявляет — FAnimNode_LinkedAnimLayer* PreviewNode = nullptr;
82 Объявляет — USkeletalMeshComponent* Component = nullptr;
86 Объявляет — UObject* ObjectBeingDebugged = GetAnimBlueprint()->GetObjectBeingDebugged();
87 Если (ObjectBeingDebugged)
89   Объявляет — UAnimInstance* InstanceBeingDebugged = Cast<UAnimInstance>(ObjectBeingDebugged);
90   Если (InstanceBeingDebugged)
92     Записывает в Component значение InstanceBeingDebugged->GetSkelMeshComponent()
96 Если (Component != nullptr && Component->GetAnimInstance() != nullptr)
98   Записывает в PreviewNode значение static_cast<FAnimNode_LinkedAnimLayer*>(FindDebugAnimNode(Component))
101 Возвращает PreviewNode
```

<a id="sym-997883"></a>

## UAnimGraphNode_LinkedAnimLayer::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 104 · function

```
FText UAnimGraphNode_LinkedAnimLayer::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 104–158

```
106 Объявляет — UClass* TargetClass = *Node.Interface;
107 Объявляет — UAnimBlueprint* TargetAnimBlueprintInterface = TargetClass ? CastChecked<UAnimBlueprint>(TargetClass->ClassGeneratedBy) : nullptr;
109 Объявляет — const FText DefaultNodeTitle = LOCTEXT("NodeTitle", "Linked Anim Layer");
110 Если (TitleType == ENodeTitleType::MenuTitle)
112   Возвращает DefaultNodeTitle
114 Иначе
116   Объявляет — bool bIsSelf = TargetAnimBlueprintInterface == nullptr;
118   Объявляет — FFormatNamedArguments Args;
119   Вызывает Args.Add(TEXT("NodeType"), bIsSelf ? LOCTEXT("SelfLayerNodeTitle", "Anim Layer (self)") : DefaultNodeTitle)
120   Вызывает Args.Add(TEXT("TargetClass"), bIsSelf ? LOCTEXT("ClassSelf", "Self") : FText::FromString(TargetAnimBlueprintInterface->GetName()))
121   Вызывает Args.Add(TEXT("Layer"), (GetLayerName() == NAME_None) ? LOCTEXT("LayerNone", "None") : FText::FromName(GetLayerName()))
123   Если (TitleType == ENodeTitleType::ListView)
125     Если (bIsSelf)
127       Возвращает FText::Format(LOCTEXT("TitleListViewFormatSelf", "{Layer}"), Args)
129     Иначе
131       Возвращает FText::Format(LOCTEXT("TitleListViewFormat", "{TargetClass} - {Layer}"), Args)
134   Иначе
136     Если (FAnimNode_LinkedAnimLayer* PreviewNode = GetPreviewNode())
138       Если (UAnimInstance* PreviewAnimInstance = PreviewNode->GetTargetInstance<UAnimInstance>())
140         Если (UClass* PreviewTargetClass = PreviewAnimInstance->GetClass())
142           Записывает в bIsSelf значение PreviewTargetClass == GetAnimBlueprint()->GeneratedClass
143           Вызывает Args.Add(TEXT("TargetClass"), PreviewTargetClass == GetAnimBlueprint()->GeneratedClass ? LOCTEXT("ClassSelf", "Self") : FText::FromName(PreviewTargetClass->GetFName()))
148     Если (bIsSelf)
150       Возвращает FText::Format(LOCTEXT("TitleOtherFormatSelf", "{Layer}\n{NodeType}"), Args)
152     Иначе
154       Возвращает FText::Format(LOCTEXT("TitleOtherFormat", "{TargetClass} - {Layer}\n{NodeType}"), Args)
```

<a id="sym-997884"></a>

## UAnimGraphNode_LinkedAnimLayer::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 160 · function

```
void UAnimGraphNode_LinkedAnimLayer::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

AST · строки 160–315

```
162 Вызывает Super::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
164 Если (GetLayerName() == NAME_None)
166   Вызывает MessageLog.Error(*LOCTEXT("NoLayerError", "Linked anim layer node @@ does not specify a layer.").ToString(), this)
168 Иначе
170   Объявляет — UAnimBlueprint* CurrentBlueprint = Cast<UAnimBlueprint>(GetBlueprint());
173   Объявляет — UClass* TargetClass = *Node.Interface;
174   Если (TargetClass == nullptr)
177     Если (CurrentBlueprint)
179       Записывает в TargetClass значение *CurrentBlueprint->SkeletonGeneratedClass
182   Иначе
185     Объявляет — bool bImplementsInterface = false;
187     Если (CurrentBlueprint)
189       Перебор — for (FBPInterfaceDescription& InterfaceDesc : CurrentBlueprint->ImplementedInterfaces)
191         Если (InterfaceDesc.Interface.Get() == TargetClass)
193           Записывает в bImplementsInterface значение true
194           Выходит из ближайшего цикла или switch — break;
199     Если (!bImplementsInterface)
202       Если (GetInterfaceForLayer() == nullptr)
204         Записывает в Node.Interface значение nullptr
207         Если (CurrentBlueprint)
209           Записывает в TargetClass значение *CurrentBlueprint->SkeletonGeneratedClass
212       Иначе
214         Вызывает MessageLog.Error(*LOCTEXT("MissingInterfaceError", "Linked anim layer node @@ uses interface @@ that this blueprint does not implement.").ToString(), this, Node.Interface.Get())
219   Если (TargetClass)
221     Объявляет — bool bFoundFunction = false;
222     Объявляет — IAnimClassInterface* AnimClassInterface = IAnimClassInterface::GetFromClass(TargetClass);
223     Перебор — for(const FAnimBlueprintFunction& AnimBlueprintFunction : AnimClassInterface->GetAnimBlueprintFunctions())
225       Если (AnimBlueprintFunction.Name == GetLayerName())
227         Записывает в bFoundFunction значение true
231     Если (!bFoundFunction)
233       Вызывает MessageLog.Error(*FText::Format(LOCTEXT("MissingLayerError", "Linked anim layer node @@ uses invalid layer '{0}'."), FText::FromName(GetLayerName())).ToString(), this)
237   Если (CurrentBlueprint)
239     Объявляет — UAnimGraphNode_LinkedAnimLayer* OriginalThis = Cast<UAnimGraphNode_LinkedAnimLayer>(MessageLog.FindSourceObject(this));
241     Объявляет — TArray<UEdGraph*> Graphs;
242     Вызывает CurrentBlueprint->GetAllGraphs(Graphs)
244     Объявляет — auto ValidateOuterGraph = [this, OriginalThis, &MessageLog](const UEdGraph* InGraph) { static const FName DefaultAnimGraphName("AnimGraph"); if (!InGraph->IsA<UAnimationStateGraph>() && InGraph->GetFName() != DefaultAnimGraphName && InGraph->InterfaceGuid.IsValid() && OriginalThis->InterfaceGuid.IsValid()) { MessageLog.Error(*FText::Format(LOCTEXT("NestedLayer", "Linked anim layer node @@ is part of Animation Layer Graph '{0}', linked layers cannot be nested."), FText::FromName(InGraph->GetFName())).ToString(), this); } };
254     Объявляет — TArray<UAnimGraphNode_LinkedAnimLayer*> AllLayerNodes;
255     Перебор — for (const UEdGraph* Graph : Graphs)
257       Вызывает Graph->GetNodesOfClass(AllLayerNodes)
261     Перебор — for (const UAnimGraphNode_LinkedAnimLayer* LayerNode : AllLayerNodes)
263       Если (LayerNode != OriginalThis)
265         Если (LayerNode->GetLayerName() == GetLayerName())
267           Вызывает MessageLog.Error(*FText::Format(LOCTEXT("DuplicateLayerError", "Linked anim layer node @@ is also used by graph '{0}', layers can be used only once in an animation blueprint."), FText::FromName(LayerNode->GetGraph()->GetFName())).ToString(), this)
273     Перебор — for (const UEdGraph* Graph : Graphs)
275       Если (Graph->GetFName() == OriginalThis->Node.Layer)
277         Объявляет — TArray<const UEdGraph*> GraphStack;
278         Объявляет — bool bWithinLinkedAnimLayer = OriginalThis->InterfaceGuid.IsValid();
280         Объявляет — UEdGraph* OuterGraph = OriginalThis->GetGraph();
282         Если (OuterGraph->InterfaceGuid.IsValid())
284           Объявляет — bool bCheckOuter = false;
285           Перебор — for (const UAnimGraphNode_LinkedAnimLayer* LayerNode : AllLayerNodes)
287             Если (LayerNode->Node.Layer == OuterGraph->GetFName())
289               Записывает в bCheckOuter значение false
290               Выходит из ближайшего цикла или switch — break;
295           Если (bCheckOuter)
297             Объявляет — static const FName DefaultAnimGraphName("AnimGraph");
298             Если (OuterGraph->GetFName() != DefaultAnimGraphName)
300               Вызывает ValidateOuterGraph(OuterGraph)
303               Вызывает GraphStack.Add(OuterGraph)
305               Записывает в bWithinLinkedAnimLayer значение bWithinLinkedAnimLayer || OuterGraph->InterfaceGuid.IsValid()
310         Вызывает ValidateCircularRefAndNesting(Graph, Graphs, GraphStack, bWithinLinkedAnimLayer, MessageLog)
```

<a id="sym-997885"></a>

## UAnimGraphNode_LinkedAnimLayer::ValidateAnimNodeDuringCompilation::__anondf8d22b10102

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 245 · function

```
UAnimGraphNode_LinkedAnimLayer::ValidateAnimNodeDuringCompilation::__anondf8d22b10102(const UEdGraph* InGraph)
```

Лямбда AST · строки 245–251

```
244 Захват лямбды — [this, OriginalThis, &MessageLog]
246 Объявляет — static const FName DefaultAnimGraphName("AnimGraph");
247 Если (!InGraph->IsA<UAnimationStateGraph>() && InGraph->GetFName() != DefaultAnimGraphName && InGraph->InterfaceGuid.IsValid() && OriginalThis->InterfaceGuid.IsValid())
249   Вызывает MessageLog.Error(*FText::Format(LOCTEXT("NestedLayer", "Linked anim layer node @@ is part of Animation Layer Graph '{0}', linked layers cannot be nested."), FText::FromName(InGraph->GetFName())).ToString(), this)
```

<a id="sym-997886"></a>

## UAnimGraphNode_LinkedAnimLayer::ValidateCircularRefAndNesting

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 317 · function

```
void UAnimGraphNode_LinkedAnimLayer::ValidateCircularRefAndNesting(const UEdGraph * CurrentGraph,const TArray<UEdGraph * > & AllGraphs,TArray<const UEdGraph * > GraphStack,bool bWithinLinkedLayerGraph,FCompilerResultsLog & MessageLog)
```

AST · строки 317–373

```
320 Объявляет — auto BuildGraphChainString = [](const TArray<const UEdGraph*>& GraphStack) -> FString { TStringBuilder<1024> GraphChain; bool bFirst = true; for (const UEdGraph* Graph : GraphStack) { if (!bFirst) { GraphChain << TEXT("->"); } GraphChain << *Graph->GetName(); bFirst = false; } return FString(GraphChain); };
337 Если (GraphStack.Contains(CurrentGraph))
340   Вызывает GraphStack.Add(CurrentGraph)
341   Вызывает MessageLog.Error(*FText::Format(LOCTEXT("CircularLayerReference", "Anim layer node @@ in Graph '{0}' has a circular dependency '{1}'."), FText::FromName(Node.Layer), FText::FromString(BuildGraphChainString(GraphStack))).ToString(), this)
342   Завершает вызов без значения
345 Вызывает GraphStack.Add(CurrentGraph)
348 Объявляет — TArray<UAnimGraphNode_LinkedAnimLayer*> LayerNodes;
349 Вызывает CurrentGraph->GetNodesOfClass(LayerNodes)
350 Перебор — for (const UAnimGraphNode_LinkedAnimLayer* LayerNode : LayerNodes)
353   Если (bWithinLinkedLayerGraph && LayerNode->InterfaceGuid.IsValid())
355     Если (GraphStack.Num() == 1)
357       Вызывает MessageLog.Error(*FText::Format(LOCTEXT("NestedLayer", "Linked anim layer node @@ is part of Animation Layer Graph '{0}', linked layers cannot be nested."), FText::FromName(CurrentGraph->GetFName())).ToString(), LayerNode)
359     Иначе
361       Вызывает MessageLog.Error(*FText::Format(LOCTEXT("IndirectlyNestedLayer", "Linked anim layer node @@ is indirectly nested inside another Linked Anim Layer Graph '{0}', linked layers cannot be nested."), FText::FromString(BuildGraphChainString(GraphStack))).ToString(), LayerNode)
364   Перебор — for (const UEdGraph* Graph : AllGraphs)
366     Если (Graph->GetFName() == LayerNode->Node.Layer)
368       Вызывает ValidateCircularRefAndNesting(Graph, AllGraphs, GraphStack, bWithinLinkedLayerGraph || LayerNode->InterfaceGuid.IsValid(), MessageLog)
```

<a id="sym-997887"></a>

## UAnimGraphNode_LinkedAnimLayer::ValidateCircularRefAndNesting::__anondf8d22b10202

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 321 · function

```
FString UAnimGraphNode_LinkedAnimLayer::ValidateCircularRefAndNesting::__anondf8d22b10202(const TArray<const UEdGraph*>& GraphStack)
```

Лямбда AST · строки 321–334

```
320 Захват лямбды — []
322 Объявляет — TStringBuilder<1024> GraphChain;
323 Объявляет — bool bFirst = true;
324 Перебор — for (const UEdGraph* Graph : GraphStack)
326   Если (!bFirst)
328     Операция — GraphChain << TEXT("->")
330   Операция — GraphChain << *Graph->GetName()
331   Записывает в bFirst значение false
333 Возвращает FString(GraphChain)
```

<a id="sym-997888"></a>

## UAnimGraphNode_LinkedAnimLayer::GetLinkTarget

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 374 · function

```
void UAnimGraphNode_LinkedAnimLayer::GetLinkTarget(UObject * & OutTargetGraph,UBlueprint * & OutTargetBlueprint) const
```

AST · строки 374–433

```
376 Записывает в OutTargetGraph значение nullptr
377 Записывает в OutTargetBlueprint значение nullptr
379 Объявляет — auto JumpTargetFromClass = [this](UClass* InClass, UObject*& OutTargetGraph, UBlueprint*& OutTargetBlueprint) { UAnimBlueprint* TargetAnimBlueprint = InClass ? CastChecked<UAnimBlueprint>(InClass->ClassGeneratedBy) : nullptr; while (TargetAnimBlueprint != nullptr) { // jump to graph in other BP, going up the parent BP hierarchy until we find it TArray<UEdGraph*> Graphs; TargetAnimBlueprint->GetAllGraphs(Graphs); UEdGraph** FoundGraph = Graphs.FindByPredicate([this](UEdGraph* InGraph) { return InGraph->GetFName() == GetLayerName(); }); if (FoundGraph) { OutTargetBlueprint = TargetAnimBlueprint; OutTargetGraph = *FoundGraph; return; } else { TargetAnimBlueprint = UAnimBlueprint::GetParentAnimBlueprint(TargetAnimBlueprint); } } // jump to graph in self TArray<UEdGraph*> Graphs; GetBlueprint()->GetAllGraphs(Graphs); UEdGraph** FoundGraph = Graphs.FindByPredicate([this](UEdGraph* InGraph) { return InGraph->GetFName() == GetLayerName(); }); if (FoundGraph) { OutTargetBlueprint = nullptr; OutTargetGraph = *FoundGraph; return; } };
417 Объявляет — const FAnimNode_LinkedAnimGraph* RuntimeNode = GetLinkedAnimGraphNode();
419 Если (UObject* TargetInstance = RuntimeNode->GetTargetInstance<UObject>())
421   Вызывает JumpTargetFromClass(TargetInstance->GetClass(), OutTargetGraph, OutTargetBlueprint)
423 Если (OutTargetGraph == nullptr)
425   Вызывает JumpTargetFromClass(RuntimeNode->InstanceClass, OutTargetGraph, OutTargetBlueprint)
427 Если (OutTargetGraph == nullptr)
430   Вызывает JumpTargetFromClass(*Node.Interface, OutTargetGraph, OutTargetBlueprint)
```

<a id="sym-997889"></a>

## UAnimGraphNode_LinkedAnimLayer::GetLinkTarget::__anondf8d22b10302

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 380 · function

```
UAnimGraphNode_LinkedAnimLayer::GetLinkTarget::__anondf8d22b10302(UClass* InClass, UObject*& OutTargetGraph, UBlueprint*& OutTargetBlueprint)
```

Лямбда AST · строки 380–413

```
379 Захват лямбды — [this]
381 Объявляет — UAnimBlueprint* TargetAnimBlueprint = InClass ? CastChecked<UAnimBlueprint>(InClass->ClassGeneratedBy) : nullptr;
383 Цикл с условием — while (TargetAnimBlueprint != nullptr)
386   Объявляет — TArray<UEdGraph*> Graphs;
387   Вызывает TargetAnimBlueprint->GetAllGraphs(Graphs)
389   Объявляет — UEdGraph** FoundGraph = Graphs.FindByPredicate([this](UEdGraph* InGraph) { return InGraph->GetFName() == GetLayerName(); });
390   Если (FoundGraph)
392     Записывает в OutTargetBlueprint значение TargetAnimBlueprint
393     Записывает в OutTargetGraph значение *FoundGraph
394     Завершает вызов без значения
396   Иначе
398     Записывает в TargetAnimBlueprint значение UAnimBlueprint::GetParentAnimBlueprint(TargetAnimBlueprint)
403 Объявляет — TArray<UEdGraph*> Graphs;
404 Вызывает GetBlueprint()->GetAllGraphs(Graphs)
406 Объявляет — UEdGraph** FoundGraph = Graphs.FindByPredicate([this](UEdGraph* InGraph) { return InGraph->GetFName() == GetLayerName(); });
407 Если (FoundGraph)
409   Записывает в OutTargetBlueprint значение nullptr
410   Записывает в OutTargetGraph значение *FoundGraph
411   Завершает вызов без значения
```

<a id="sym-997890"></a>

## UAnimGraphNode_LinkedAnimLayer::GetLinkTarget::__anondf8d22b10302::__anondf8d22b10402

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 389 · function

```
UAnimGraphNode_LinkedAnimLayer::GetLinkTarget::__anondf8d22b10302::__anondf8d22b10402(UEdGraph* InGraph)
```

Лямбда AST · строки 389–389

```
389 Захват лямбды — [this]
389 Возвращает InGraph->GetFName() == GetLayerName()
```

<a id="sym-997891"></a>

## UAnimGraphNode_LinkedAnimLayer::GetLinkTarget::__anondf8d22b10302::__anondf8d22b10502

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 406 · function

```
UAnimGraphNode_LinkedAnimLayer::GetLinkTarget::__anondf8d22b10302::__anondf8d22b10502(UEdGraph* InGraph)
```

Лямбда AST · строки 406–406

```
406 Захват лямбды — [this]
406 Возвращает InGraph->GetFName() == GetLayerName()
```

<a id="sym-997892"></a>

## UAnimGraphNode_LinkedAnimLayer::GetJumpTargetForDoubleClick

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 436 · function

```
UObject * UAnimGraphNode_LinkedAnimLayer::GetJumpTargetForDoubleClick() const
```

AST · строки 436–443

```
438 Объявляет — UObject* TargetGraph;
439 Объявляет — UBlueprint* TargetBlueprint;
441 Вызывает GetLinkTarget(TargetGraph, TargetBlueprint)
442 Возвращает TargetGraph
```

<a id="sym-997893"></a>

## UAnimGraphNode_LinkedAnimLayer::JumpToDefinition

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 445 · function

```
void UAnimGraphNode_LinkedAnimLayer::JumpToDefinition() const
```

AST · строки 445–471

```
448 Объявляет — UObject* TargetGraph;
449 Объявляет — UBlueprint* TargetBlueprint;
451 Вызывает GetLinkTarget(TargetGraph, TargetBlueprint)
453 Если (UAnimationGraph* HyperlinkTarget = Cast<UAnimationGraph>(TargetGraph))
455   Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(HyperlinkTarget)
457   Если (TargetBlueprint != nullptr)
459     Объявляет — const FAnimNode_LinkedAnimGraph* RuntimeNode = GetLinkedAnimGraphNode();
461     Если (UObject* TargetInstance = RuntimeNode->GetTargetInstance<UObject>())
463       Вызывает TargetBlueprint->SetObjectBeingDebugged(TargetInstance)
467 Иначе
469   Вызывает Super::JumpToDefinition()
```

<a id="sym-997894"></a>

## UAnimGraphNode_LinkedAnimLayer::HasExternalDependencies

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 473 · function

```
bool UAnimGraphNode_LinkedAnimLayer::HasExternalDependencies(TArray<class UStruct * > * OptionalOutput) const
```

AST · строки 473–485

```
475 Объявляет — UClass* InterfaceClassToUse = *Node.Interface;
478 Если (InterfaceClassToUse && OptionalOutput)
480   Вызывает OptionalOutput->AddUnique(InterfaceClassToUse)
483 Объявляет — bool bSuperResult = Super::HasExternalDependencies(OptionalOutput);
484 Возвращает InterfaceClassToUse || bSuperResult
```

<a id="sym-997895"></a>

## UAnimGraphNode_LinkedAnimLayer::CustomizeDetails

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 487 · function

```
void UAnimGraphNode_LinkedAnimLayer::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 487–586

```
490 Если (DetailBuilder.GetSelectedObjects().Num() > 1)
492   Вызывает DetailBuilder.HideCategory(TEXT("Settings"))
493   Завершает вызов без значения
496 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(TEXT("Settings"));
499 Объявляет — TSharedRef<IPropertyHandle> TagHandle = DetailBuilder.GetProperty(TEXT("Node.Tag"), GetClass());
500 Вызывает TagHandle->MarkHiddenByCustomization()
504 Объявляет — TSharedRef<IPropertyHandle> LayerHandle = DetailBuilder.GetProperty(TEXT("Node.Layer"), GetClass());
505 Если (LayerHandle->IsValidHandle())
507   Вызывает LayerHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateUObject(this, &UAnimGraphNode_LinkedAnimLayer::OnLayerChanged, &DetailBuilder))
510 Вызывает LayerHandle->MarkHiddenByCustomization()
513 Объявляет — FDetailWidgetRow& LayerWidgetRow = CategoryBuilder.AddCustomRow(LOCTEXT("FilterStringLayer", "Layer"));
514 Операция — LayerWidgetRow.NameContent() [ LayerHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(150.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(SBox) .Visibility_Lambda([this](){ return HasAvailableLayers() ? EVisibility::Visible : EVisibility::Collapsed; }) [ PropertyCustomizationHelpers::MakePropertyComboBox( LayerHandle, FOnGetPropertyComboBoxStrings::CreateUObject(this, &UAnimGraphNode_LinkedAnimLayer::GetLayerNames), FOnGetPropertyComboBoxValue::CreateUObject(this, &UAnimGraphNode_LinkedAnimLayer::GetLayerNameString) ) ] ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Visibility_Lambda([this](){ return !HasAvailableLayers() ? EVisibility::Visible : EVisibility::Collapsed; }) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("NoLayersWarning", "No available layers.")) .ToolTipText(LOCTEXT("NoLayersWarningTooltip", "This Animation Blueprint has no layers to choose from.\nTo add some, either implement an Animation Layer Interface via the Class Settings, or add an animation layer in the My Blueprint tab.")) ] ]
547 Вызывает GenerateExposedPinsDetails(DetailBuilder)
548 Вызывает UAnimGraphNode_CustomProperty::CustomizeDetails(DetailBuilder)
552 Объявляет — TSharedRef<IPropertyHandle> ClassHandle = DetailBuilder.GetProperty(TEXT("Node.InstanceClass"), GetClass());
553 Вызывает ClassHandle->MarkHiddenByCustomization()
555 Объявляет — FDetailWidgetRow& ClassWidgetRow = CategoryBuilder.AddCustomRow(LOCTEXT("FilterStringInstanceClass", "Instance Class"));
556 Операция — ClassWidgetRow.NameContent() [ ClassHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(250.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(SObjectPropertyEntryBox) .Visibility_Lambda([this](){ return HasValidNonSelfLayer() ? EVisibility::Visible : EVisibility::Collapsed; }) .ObjectPath_UObject(this, &UAnimGraphNode_LinkedAnimLayer::GetCurrentInstanceBlueprintPath) .AllowedClass(UAnimBlueprint::StaticClass()) .NewAssetFactories(TArray<UFactory*>()) .OnShouldFilterAsset(FOnShouldFilterAsset::CreateUObject(this, &UAnimGraphNode_LinkedAnimLayer::OnShouldFilterInstanceBlueprint)) .OnObjectChanged(FOnSetObject::CreateUObject(this, &UAnimGraphNode_LinkedAnimLayer::OnSetInstanceBlueprint, &DetailBuilder)) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Visibility_Lambda([this](){ return !HasValidNonSelfLayer() ? EVisibility::Visible : EVisibility::Collapsed; }) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("SelfLayersWarning", "Uses layer in this Blueprint.")) .ToolTipText(LOCTEXT("SelfLayersWarningTooltip", "This linked anim layer node refers to a layer only in this blueprint, so cannot be overriden by an external blueprint implementation.\nChange to use a layer from an implemented interface to allow this override.")) ] ]
```

<a id="sym-997896"></a>

## UAnimGraphNode_LinkedAnimLayer::CustomizeDetails::__anondf8d22b10602

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 526 · function

```
UAnimGraphNode_LinkedAnimLayer::CustomizeDetails::__anondf8d22b10602()
```

Лямбда AST · строки 526–526

```
526 Захват лямбды — [this]
526 Возвращает HasAvailableLayers() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-997897"></a>

## UAnimGraphNode_LinkedAnimLayer::CustomizeDetails::__anondf8d22b10702

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 539 · function

```
UAnimGraphNode_LinkedAnimLayer::CustomizeDetails::__anondf8d22b10702()
```

Лямбда AST · строки 539–539

```
539 Захват лямбды — [this]
539 Возвращает !HasAvailableLayers() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-997898"></a>

## UAnimGraphNode_LinkedAnimLayer::CustomizeDetails::__anondf8d22b10802

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 568 · function

```
UAnimGraphNode_LinkedAnimLayer::CustomizeDetails::__anondf8d22b10802()
```

Лямбда AST · строки 568–568

```
568 Захват лямбды — [this]
568 Возвращает HasValidNonSelfLayer() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-997899"></a>

## UAnimGraphNode_LinkedAnimLayer::CustomizeDetails::__anondf8d22b10902

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 579 · function

```
UAnimGraphNode_LinkedAnimLayer::CustomizeDetails::__anondf8d22b10902()
```

Лямбда AST · строки 579–579

```
579 Захват лямбды — [this]
579 Возвращает !HasValidNonSelfLayer() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-997900"></a>

## UAnimGraphNode_LinkedAnimLayer::OnShouldFilterInstanceBlueprint

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 588 · function

```
bool UAnimGraphNode_LinkedAnimLayer::OnShouldFilterInstanceBlueprint(const FAssetData & InAssetData) const
```

AST · строки 588–657

```
590 Если (Super::OnShouldFilterInstanceBlueprint(InAssetData))
592   Возвращает true
595 Если (UAnimBlueprint* CurrentBlueprint = Cast<UAnimBlueprint>(GetBlueprint()))
597   Объявляет — TArray<TSubclassOf<UInterface>> AnimInterfaces;
598   Перебор — for(const FBPInterfaceDescription& InterfaceDesc : CurrentBlueprint->ImplementedInterfaces)
600     Если (InterfaceDesc.Interface && InterfaceDesc.Interface->IsChildOf<UAnimLayerInterface>())
602       Если (GetLayerName() == NAME_None || InterfaceDesc.Interface->FindFunctionByName(GetLayerName()))
604         Вызывает AnimInterfaces.Add(InterfaceDesc.Interface)
610   Если (AnimInterfaces.Num() > 0)
612     Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
613     Объявляет — FAssetData CurrentAssetData = InAssetData;
614     Объявляет — bool bMatchesInterface = false;
616     Тело цикла — do
618       Объявляет — TArray<FString> InterfacePaths;
619       Вызывает FEditorClassUtils::GetImplementedInterfaceClassPathsFromAsset(CurrentAssetData, InterfacePaths)
621       Перебор — for (const FString& InterfacePath : InterfacePaths)
623         Объявляет — FTopLevelAssetPath AssetPath(InterfacePath);
624         Объявляет — FCoreRedirectObjectName ResolvedInterfaceName = FCoreRedirects::GetRedirectedName(ECoreRedirectFlags::Type_Class, FCoreRedirectObjectName(AssetPath));
627         Перебор — for (TSubclassOf<UInterface> AnimInterface : AnimInterfaces)
629           Обновляет bMatchesInterface операцией |= с ResolvedInterfaceName.ObjectName == AnimInterface->GetFName()
634       Если (!bMatchesInterface)
636         Объявляет — const FString ParentClassFromData = CurrentAssetData.GetTagValueRef<FString>(FBlueprintTags::ParentClassPath);
637         Объявляет — const FString ClassObjectPath = FPackageName::ExportTextPathToObjectPath(ParentClassFromData);
638         Объявляет — const FString BlueprintPath = ClassObjectPath.LeftChop(2);
639         Записывает в CurrentAssetData значение AssetRegistryModule.Get().GetAssetByObjectPath(FSoftObjectPath(BlueprintPath))
616     Условие продолжения — (!bMatchesInterface && (CurrentAssetData.AssetClassPath == UAnimBlueprint::StaticClass()->GetClassPathName()))
644     Если (!bMatchesInterface)
646       Возвращает true
649   Иначе
652     Возвращает true
656 Возвращает false
```

<a id="sym-997901"></a>

## UAnimGraphNode_LinkedAnimLayer::GetCurrentInstanceBlueprintPath

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 659 · function

```
FString UAnimGraphNode_LinkedAnimLayer::GetCurrentInstanceBlueprintPath() const
```

AST · строки 659–674

```
661 Объявляет — UClass* InterfaceClass = *Node.InstanceClass;
663 Если (InterfaceClass)
665   Объявляет — UBlueprint* ActualBlueprint = UBlueprint::GetBlueprintFromClass(InterfaceClass);
667   Если (ActualBlueprint)
669     Возвращает ActualBlueprint->GetPathName()
673 Возвращает FString()
```

<a id="sym-997902"></a>

## UAnimGraphNode_LinkedAnimLayer::CreateCustomPins

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 676 · function

```
void UAnimGraphNode_LinkedAnimLayer::CreateCustomPins(TArray<UEdGraphPin * > * OldPins)
```

AST · строки 676–726

```
678 Если (UClass* TargetSkeletonClass = GetTargetSkeletonClass())
680   Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
682   Объявляет — TArray<FOptionalPinFromProperty> OldCustomPinProperties = CustomPinProperties;
683   Вызывает CustomPinProperties.Empty()
686   Объявляет — IAnimClassInterface* AnimClassInterface = IAnimClassInterface::GetFromClass(TargetSkeletonClass);
687   Перебор — for(const FAnimBlueprintFunction& AnimBlueprintFunction : AnimClassInterface->GetAnimBlueprintFunctions())
690     Если (AnimBlueprintFunction.Name == Node.GetDynamicLinkFunctionName())
692       Перебор — for(const FAnimBlueprintFunction::FInputPropertyData& PropertyData : AnimBlueprintFunction.InputPropertyData)
695         Если (FProperty* Property = PropertyData.FunctionProperty)
697           Объявляет — const FName PinName = Property->GetFName();
699           Объявляет — FOptionalPinFromProperty OptionalPin;
700           Записывает в OptionalPin.PropertyName значение PinName
701           Записывает в OptionalPin.PropertyFriendlyName значение UEditorEngine::GetFriendlyName(Property)
702           Записывает в OptionalPin.bShowPin значение OldCustomPinProperties.ContainsByPredicate([PinName](const FOptionalPinFromProperty& InOptionalPin){ return InOptionalPin.bShowPin && InOptionalPin.PropertyName == PinName; })
703           Записывает в OptionalPin.PropertyTooltip значение Property->GetToolTipText()
704           Записывает в OptionalPin.CategoryName значение FObjectEditorUtils::GetCategoryFName(Property)
705           Записывает в OptionalPin.bCanToggleVisibility значение true
706           Записывает в OptionalPin.bIsOverrideEnabled значение false
708           Вызывает CustomPinProperties.Add(OptionalPin)
710           Если (OptionalPin.bShowPin)
712             Объявляет — FEdGraphPinType PinType;
713             Если (K2Schema->ConvertPropertyToPinType(Property, /*out*/ PinType))
715               Объявляет — UEdGraphPin* NewPin = CreatePin(EGPD_Input, PinType, PinName);
716               Записывает в NewPin->PinFriendlyName значение FText::FromString(OptionalPin.PropertyFriendlyName.IsEmpty() ? PinName.ToString() : OptionalPin.PropertyFriendlyName)
717               Вызывает K2Schema->ConstructBasicPinTooltip(*NewPin, OptionalPin.PropertyTooltip, NewPin->PinToolTip)
718               Вызывает K2Schema->SetPinAutogeneratedDefaultValueBasedOnType(NewPin)
```

<a id="sym-997903"></a>

## UAnimGraphNode_LinkedAnimLayer::CreateCustomPins::__anondf8d22b10a02

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 702 · function

```
UAnimGraphNode_LinkedAnimLayer::CreateCustomPins::__anondf8d22b10a02(const FOptionalPinFromProperty& InOptionalPin)
```

Лямбда AST · строки 702–702

```
702 Захват лямбды — [PinName]
702 Возвращает InOptionalPin.bShowPin && InOptionalPin.PropertyName == PinName
```

<a id="sym-997904"></a>

## UAnimGraphNode_LinkedAnimLayer::GetPinProperty

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 728 · function

```
FProperty * UAnimGraphNode_LinkedAnimLayer::GetPinProperty(FName InPinName) const
```

AST · строки 728–752

```
730 Если (UClass* TargetSkeletonClass = GetTargetSkeletonClass())
733   Объявляет — IAnimClassInterface* AnimClassInterface = IAnimClassInterface::GetFromClass(TargetSkeletonClass);
734   Перебор — for(const FAnimBlueprintFunction& AnimBlueprintFunction : AnimClassInterface->GetAnimBlueprintFunctions())
737     Если (AnimBlueprintFunction.Name == Node.GetDynamicLinkFunctionName())
739       Перебор — for(const FAnimBlueprintFunction::FInputPropertyData& PropertyData : AnimBlueprintFunction.InputPropertyData)
741         Объявляет — FProperty* Property = PropertyData.FunctionProperty;
742         Если (Property && Property->GetFName() == InPinName)
744           Возвращает Property
751 Возвращает Super::GetPinProperty(InPinName)
```

<a id="sym-997905"></a>

## UAnimGraphNode_LinkedAnimLayer::GetLayerNames

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 754 · function

```
void UAnimGraphNode_LinkedAnimLayer::GetLayerNames(TArray<TSharedPtr<FString>> & OutStrings,TArray<TSharedPtr<SToolTip>> & OutToolTips,TArray<bool> & OutRestrictedItems)
```

AST · строки 754–774

```
757 Если (UAnimBlueprint* CurrentBlueprint = Cast<UAnimBlueprint>(GetBlueprint()))
759   Объявляет — UClass* TargetClass = *CurrentBlueprint->SkeletonGeneratedClass;
760   Если (TargetClass)
762     Объявляет — IAnimClassInterface* AnimClassInterface = IAnimClassInterface::GetFromClass(TargetClass);
763     Перебор — for(const FAnimBlueprintFunction& AnimBlueprintFunction : AnimClassInterface->GetAnimBlueprintFunctions())
765       Если (AnimBlueprintFunction.Name != UEdGraphSchema_K2::GN_AnimGraph)
767         Вызывает OutStrings.Add(MakeShared<FString>(AnimBlueprintFunction.Name.ToString()))
768         Вызывает OutToolTips.Add(nullptr)
769         Вызывает OutRestrictedItems.Add(false)
```

<a id="sym-997906"></a>

## UAnimGraphNode_LinkedAnimLayer::GetLayerNameString

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 776 · function

```
FString UAnimGraphNode_LinkedAnimLayer::GetLayerNameString() const
```

AST · строки 776–779

```
778 Возвращает FunctionReference.GetMemberName().ToString()
```

<a id="sym-997907"></a>

## UAnimGraphNode_LinkedAnimLayer::IsStructuralProperty

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 781 · function

```
bool UAnimGraphNode_LinkedAnimLayer::IsStructuralProperty(FProperty * InProperty) const
```

AST · строки 781–785

```
783 Возвращает Super::IsStructuralProperty(InProperty) || InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(FAnimNode_LinkedAnimLayer, Layer)
```

<a id="sym-997908"></a>

## UAnimGraphNode_LinkedAnimLayer::GetDefaultNodeTitleColor

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 787 · function

```
FLinearColor UAnimGraphNode_LinkedAnimLayer::GetDefaultNodeTitleColor() const
```

AST · строки 787–797

```
789 Если (HasValidNonSelfLayer())
791   Возвращает LinkedAnimLayerGraphNodeConstants::TitleColorLinkedLayer
793 Иначе
795   Возвращает LinkedAnimLayerGraphNodeConstants::TitleColorSelfLayer
```

<a id="sym-997909"></a>

## UAnimGraphNode_LinkedAnimLayer::GetTargetSkeletonClass

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 799 · function

```
UClass * UAnimGraphNode_LinkedAnimLayer::GetTargetSkeletonClass() const
```

AST · строки 799–811

```
801 Объявляет — UClass* SuperTargetSkeletonClass = Super::GetTargetSkeletonClass();
802 Если (SuperTargetSkeletonClass == nullptr)
805   Если (UAnimBlueprint* CurrentBlueprint = Cast<UAnimBlueprint>(GetBlueprint()))
807     Записывает в SuperTargetSkeletonClass значение *CurrentBlueprint->SkeletonGeneratedClass
810 Возвращает SuperTargetSkeletonClass
```

<a id="sym-997910"></a>

## UAnimGraphNode_LinkedAnimLayer::GetInterfaceForLayer

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 813 · function

```
TSubclassOf<UInterface> UAnimGraphNode_LinkedAnimLayer::GetInterfaceForLayer() const
```

AST · строки 813–831

```
815 Если (UAnimBlueprint* CurrentBlueprint = Cast<UAnimBlueprint>(GetBlueprint()))
818   Перебор — for(FBPInterfaceDescription& InterfaceDesc : CurrentBlueprint->ImplementedInterfaces)
820     Перебор — for(UEdGraph* InterfaceGraph : InterfaceDesc.Graphs)
822       Если (InterfaceGraph->GetFName() == GetLayerName())
824         Возвращает InterfaceDesc.Interface
830 Возвращает nullptr
```

<a id="sym-997911"></a>

## UAnimGraphNode_LinkedAnimLayer::UpdateGuidForLayer

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 833 · function

```
void UAnimGraphNode_LinkedAnimLayer::UpdateGuidForLayer()
```

AST · строки 833–839

```
835 Если (!InterfaceGuid.IsValid())
837   Записывает в InterfaceGuid значение GetGuidForLayer()
```

<a id="sym-997912"></a>

## UAnimGraphNode_LinkedAnimLayer::SetLayerName

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 841 · function

```
void UAnimGraphNode_LinkedAnimLayer::SetLayerName(FName InName)
```

AST · строки 841–855

```
843 Записывает в Node.Layer значение InName
845 Если (UClass* TargetClass = GetTargetClass())
847   Объявляет — FGuid FunctionGuid;
848   Вызывает FBlueprintEditorUtils::GetFunctionGuidFromClassByFieldName(FBlueprintEditorUtils::GetMostUpToDateClass(TargetClass), InName, FunctionGuid)
849   Вызывает FunctionReference.SetExternalMember(InName, TargetClass, FunctionGuid)
851 Иначе
853   Вызывает FunctionReference.SetSelfMember(InName)
```

<a id="sym-997913"></a>

## UAnimGraphNode_LinkedAnimLayer::GetLayerName

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 857 · function

```
FName UAnimGraphNode_LinkedAnimLayer::GetLayerName() const
```

AST · строки 857–861

```
859 Вызывает ensure(FunctionReference.GetMemberName() == Node.Layer)
860 Возвращает FunctionReference.GetMemberName()
```

<a id="sym-997914"></a>

## UAnimGraphNode_LinkedAnimLayer::GetGuidForLayer

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 863 · function

```
FGuid UAnimGraphNode_LinkedAnimLayer::GetGuidForLayer() const
```

AST · строки 863–881

```
865 Если (UAnimBlueprint* CurrentBlueprint = Cast<UAnimBlueprint>(GetBlueprint()))
868   Перебор — for (FBPInterfaceDescription& InterfaceDesc : CurrentBlueprint->ImplementedInterfaces)
870     Перебор — for (UEdGraph* InterfaceGraph : InterfaceDesc.Graphs)
872       Если (InterfaceGraph->GetFName() == GetLayerName())
874         Возвращает InterfaceGraph->InterfaceGuid
880 Возвращает FGuid()
```

<a id="sym-997915"></a>

## UAnimGraphNode_LinkedAnimLayer::OnLayerChanged

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 883 · function

```
void UAnimGraphNode_LinkedAnimLayer::OnLayerChanged(IDetailLayoutBuilder * DetailBuilder)
```

AST · строки 883–910

```
885 Вызывает OnStructuralPropertyChanged(DetailBuilder)
887 Объявляет — UClass* TargetClass = GetTargetClass();
888 Если (TargetClass)
890   Объявляет — FGuid FunctionGuid;
891   Вызывает FBlueprintEditorUtils::GetFunctionGuidFromClassByFieldName(FBlueprintEditorUtils::GetMostUpToDateClass(TargetClass), Node.Layer, FunctionGuid)
892   Вызывает FunctionReference.SetExternalMember(Node.Layer, TargetClass, FunctionGuid)
894 Иначе
896   Вызывает FunctionReference.SetSelfMember(Node.Layer)
900 Записывает в Node.Interface значение GetInterfaceForLayer()
903 Записывает в InterfaceGuid значение GetGuidForLayer()
905 Если (Node.Interface.Get() == nullptr)
908   Записывает в Node.InstanceClass значение nullptr
```

<a id="sym-997916"></a>

## UAnimGraphNode_LinkedAnimLayer::HasAvailableLayers

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 912 · function

```
bool UAnimGraphNode_LinkedAnimLayer::HasAvailableLayers() const
```

AST · строки 912–931

```
914 Если (UAnimBlueprint* CurrentBlueprint = Cast<UAnimBlueprint>(GetBlueprint()))
916   Объявляет — UClass* TargetClass = *CurrentBlueprint->SkeletonGeneratedClass;
917   Если (TargetClass)
919     Объявляет — IAnimClassInterface* AnimClassInterface = IAnimClassInterface::GetFromClass(TargetClass);
920     Перебор — for(const FAnimBlueprintFunction& AnimBlueprintFunction : AnimClassInterface->GetAnimBlueprintFunctions())
922       Если (AnimBlueprintFunction.Name != UEdGraphSchema_K2::GN_AnimGraph)
924         Возвращает true
930 Возвращает false
```

<a id="sym-997917"></a>

## UAnimGraphNode_LinkedAnimLayer::HasValidNonSelfLayer

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 933 · function

```
bool UAnimGraphNode_LinkedAnimLayer::HasValidNonSelfLayer() const
```

AST · строки 933–953

```
935 Если (UAnimBlueprint* CurrentBlueprint = Cast<UAnimBlueprint>(GetBlueprint()))
937   Если (Node.Interface.Get())
939     Перебор — for(const FBPInterfaceDescription& InterfaceDesc : CurrentBlueprint->ImplementedInterfaces)
941       Если (InterfaceDesc.Interface && InterfaceDesc.Interface->IsChildOf<UAnimLayerInterface>())
943         Если (InterfaceDesc.Interface->FindFunctionByName(GetLayerName()))
945           Возвращает true
952 Возвращает false
```

<a id="sym-997918"></a>

## UAnimGraphNode_LinkedAnimLayer::HandleSetObjectBeingDebugged

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 955 · function

```
void UAnimGraphNode_LinkedAnimLayer::HandleSetObjectBeingDebugged(UObject * InDebugObj)
```

AST · строки 955–967

```
957 Если (HasValidBlueprint())
959   Вызывает NodeTitleChangedEvent.Broadcast()
961   Объявляет — FAnimNode_LinkedAnimLayer* PreviewNode = GetPreviewNode();
962   Если (PreviewNode)
964     Вызывает PreviewNode->OnInstanceChanged().AddUObject(this, &UAnimGraphNode_LinkedAnimLayer::HandleInstanceChanged)
```

<a id="sym-997919"></a>

## UAnimGraphNode_LinkedAnimLayer::HandleInstanceChanged

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 969 · function

```
void UAnimGraphNode_LinkedAnimLayer::HandleInstanceChanged()
```

Передаёт управление NodeTitleChangedEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 969–972

```
971 Вызывает NodeTitleChangedEvent.Broadcast()
```

<a id="sym-997920"></a>

## UAnimGraphNode_LinkedAnimLayer::SetupFromLayerId

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 974 · function

```
void UAnimGraphNode_LinkedAnimLayer::SetupFromLayerId(FName InLayer)
```

AST · строки 974–1006

```
976 Записывает в Node.Layer значение InLayer
980 Вызывает FunctionReference.SetSelfMember(InLayer)
983 Записывает в Node.Interface значение GetInterfaceForLayer()
986 Записывает в InterfaceGuid значение GetGuidForLayer()
988 Если (Node.Interface.Get() == nullptr)
991   Записывает в Node.InstanceClass значение nullptr
995 Объявляет — UClass* TargetClass = GetTargetClass();
996 Если (TargetClass)
998   Объявляет — FGuid FunctionGuid;
999   Вызывает FBlueprintEditorUtils::GetFunctionGuidFromClassByFieldName(FBlueprintEditorUtils::GetMostUpToDateClass(TargetClass), InLayer, FunctionGuid)
1000   Вызывает FunctionReference.SetExternalMember(InLayer, TargetClass, FunctionGuid)
1002 Иначе
1004   Вызывает FunctionReference.SetSelfMember(InLayer)
```

<a id="sym-997921"></a>

## UAnimGraphNode_LinkedAnimLayer::GetMenuActions

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 1008 · function

```
void UAnimGraphNode_LinkedAnimLayer::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 1008–1094

```
1011 Вызывает UAnimGraphNode_Base::GetMenuActions(ActionRegistrar)
1013 Объявляет — auto MakeAnimBlueprintAction = [](TSubclassOf<UEdGraphNode> const NodeClass, const FName& InLayerId) { auto SetNodeLayerId = [](UEdGraphNode* NewNode, bool bIsTemplateNode, FName InLayerId) { UAnimGraphNode_LinkedAnimLayer* LinkedAnimGraphNode = CastChecked<UAnimGraphNode_LinkedAnimLayer>(NewNode); LinkedAnimGraphNode->SetupFromLayerId(InLayerId); }; UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(NodeClass); check(NodeSpawner != nullptr); NodeSpawner->CustomizeNodeDelegate = UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateStatic(SetNodeLayerId, InLayerId); NodeSpawner->DefaultMenuSignature.Category = LOCTEXT("LinkedAnimLayerCategory", "Linked Anim Layers"); NodeSpawner->DefaultMenuSignature.MenuName = NodeSpawner->DefaultMenuSignature.Tooltip = FText::Format(LOCTEXT("LinkedAnimGraphMenuFormat", "{0} - Linked Anim Layer"), FText::FromName(InLayerId)); return NodeSpawner; };
1029 Если (const UObject* RegistrarTarget = ActionRegistrar.GetActionKeyFilter())
1031   Если (const UAnimBlueprint* TargetAnimBlueprint = Cast<UAnimBlueprint>(RegistrarTarget))
1033     Объявляет — UClass* TargetClass = *TargetAnimBlueprint->SkeletonGeneratedClass;
1034     Если (TargetClass)
1037       Если (TargetAnimBlueprint->BlueprintType == BPTYPE_Interface)
1039         Объявляет — IAnimClassInterface* AnimClassInterface = IAnimClassInterface::GetFromClass(TargetClass);
1040         Перебор — for(const FAnimBlueprintFunction& AnimBlueprintFunction : AnimClassInterface->GetAnimBlueprintFunctions())
1042           Если (AnimBlueprintFunction.Name != UEdGraphSchema_K2::GN_AnimGraph)
1044             Если (UFunction* Function = TargetClass->FindFunctionByName(AnimBlueprintFunction.Name))
1046               Если (UBlueprintNodeSpawner* NodeSpawner = MakeAnimBlueprintAction(GetClass(), AnimBlueprintFunction.Name))
1048                 Вызывает ActionRegistrar.AddBlueprintAction(Function, NodeSpawner)
1054       Иначе
1057         Объявляет — IAnimClassInterface* AnimClassInterface = IAnimClassInterface::GetFromClass(TargetClass);
1058         Перебор — for(const FAnimBlueprintFunction& AnimBlueprintFunction : AnimClassInterface->GetAnimBlueprintFunctions())
1060           Если (AnimBlueprintFunction.Name != UEdGraphSchema_K2::GN_AnimGraph)
1062             Объявляет — const bool bIsSelfLayer = [TargetAnimBlueprint, &AnimBlueprintFunction]() { for(const FBPInterfaceDescription& InterfaceDesc : TargetAnimBlueprint->ImplementedInterfaces) { for(UEdGraph* InterfaceGraph : InterfaceDesc.Graphs) { if(InterfaceGraph->GetFName() == AnimBlueprintFunction.Name) { return false; } } } return true; }();
1078             Если (bIsSelfLayer)
1080               Если (UFunction* Function = TargetClass->FindFunctionByName(AnimBlueprintFunction.Name))
1082                 Если (UBlueprintNodeSpawner* NodeSpawner = MakeAnimBlueprintAction(GetClass(), AnimBlueprintFunction.Name))
1084                   Вызывает ActionRegistrar.AddBlueprintAction(Function, NodeSpawner)
```

<a id="sym-997922"></a>

## UAnimGraphNode_LinkedAnimLayer::GetMenuActions::__anondf8d22b10b02

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 1014 · function

```
UAnimGraphNode_LinkedAnimLayer::GetMenuActions::__anondf8d22b10b02(TSubclassOf<UEdGraphNode> const NodeClass, const FName& InLayerId)
```

Лямбда AST · строки 1014–1027

```
1013 Захват лямбды — []
1015 Объявляет — auto SetNodeLayerId = [](UEdGraphNode* NewNode, bool bIsTemplateNode, FName InLayerId) { UAnimGraphNode_LinkedAnimLayer* LinkedAnimGraphNode = CastChecked<UAnimGraphNode_LinkedAnimLayer>(NewNode); LinkedAnimGraphNode->SetupFromLayerId(InLayerId); };
1021 Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(NodeClass);
1022 Вызывает check(NodeSpawner != nullptr)
1023 Записывает в NodeSpawner->CustomizeNodeDelegate значение UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateStatic(SetNodeLayerId, InLayerId)
1024 Записывает в NodeSpawner->DefaultMenuSignature.Category значение LOCTEXT("LinkedAnimLayerCategory", "Linked Anim Layers")
1025 Записывает в NodeSpawner->DefaultMenuSignature.MenuName значение NodeSpawner->DefaultMenuSignature.Tooltip = FText::Format(LOCTEXT("LinkedAnimGraphMenuFormat", "{0} - Linked Anim Layer"), FText::FromName(InLayerId))
1026 Возвращает NodeSpawner
```

<a id="sym-997923"></a>

## UAnimGraphNode_LinkedAnimLayer::GetMenuActions::__anondf8d22b10b02::__anondf8d22b10c02

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 1016 · function

```
UAnimGraphNode_LinkedAnimLayer::GetMenuActions::__anondf8d22b10b02::__anondf8d22b10c02(UEdGraphNode* NewNode, bool bIsTemplateNode, FName InLayerId)
```

Лямбда AST · строки 1016–1019

```
1015 Захват лямбды — []
1017 Объявляет — UAnimGraphNode_LinkedAnimLayer* LinkedAnimGraphNode = CastChecked<UAnimGraphNode_LinkedAnimLayer>(NewNode);
1018 Вызывает LinkedAnimGraphNode->SetupFromLayerId(InLayerId)
```

<a id="sym-997924"></a>

## UAnimGraphNode_LinkedAnimLayer::GetMenuActions::__anondf8d22b10d02

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 1063 · function

```
UAnimGraphNode_LinkedAnimLayer::GetMenuActions::__anondf8d22b10d02()
```

Лямбда AST · строки 1063–1076

```
1062 Захват лямбды — [TargetAnimBlueprint, &AnimBlueprintFunction]
1064 Перебор — for(const FBPInterfaceDescription& InterfaceDesc : TargetAnimBlueprint->ImplementedInterfaces)
1066   Перебор — for(UEdGraph* InterfaceGraph : InterfaceDesc.Graphs)
1068     Если (InterfaceGraph->GetFName() == AnimBlueprintFunction.Name)
1070       Возвращает false
1075 Возвращает true
```

<a id="sym-997925"></a>

## UAnimGraphNode_LinkedAnimLayer::IsActionFilteredOut

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 1096 · function

```
bool UAnimGraphNode_LinkedAnimLayer::IsActionFilteredOut(class FBlueprintActionFilter const & Filter)
```

AST · строки 1096–1129

```
1098 Объявляет — bool bIsFilteredOut = false;
1100 Объявляет — FBlueprintActionContext const& FilterContext = Filter.Context;
1102 Перебор — for (UBlueprint* Blueprint : FilterContext.Blueprints)
1104   Если (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(Blueprint))
1106     Если (UClass* TargetClass = *AnimBlueprint->SkeletonGeneratedClass)
1109       Объявляет — bool bImplemented = false;
1110       Объявляет — IAnimClassInterface* AnimClassInterface = IAnimClassInterface::GetFromClass(TargetClass);
1111       Перебор — for(const FAnimBlueprintFunction& AnimBlueprintFunction : AnimClassInterface->GetAnimBlueprintFunctions())
1113         Если (GetLayerName() == AnimBlueprintFunction.Name)
1115           Записывает в bImplemented значение true
1116           Выходит из ближайшего цикла или switch — break;
1120       Если (!bImplemented)
1122         Записывает в bIsFilteredOut значение true
1128 Возвращает bIsFilteredOut
```

<a id="sym-997926"></a>

## UAnimGraphNode_LinkedAnimLayer::GetLinkedAnimGraphNode

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 1131 · function

```
FAnimNode_LinkedAnimGraph * UAnimGraphNode_LinkedAnimLayer::GetLinkedAnimGraphNode()
```

AST · строки 1131–1135

```
1133 Объявляет — FAnimNode_LinkedAnimLayer* const RuntimeLinkedAnimGraphNode = GetDebuggedAnimNode<FAnimNode_LinkedAnimLayer>();
1134 Возвращает RuntimeLinkedAnimGraphNode ? RuntimeLinkedAnimGraphNode : &Node
```

<a id="sym-997927"></a>

## UAnimGraphNode_LinkedAnimLayer::GetLinkedAnimGraphNode

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 1137 · function

```
const FAnimNode_LinkedAnimGraph * UAnimGraphNode_LinkedAnimLayer::GetLinkedAnimGraphNode() const
```

AST · строки 1137–1141

```
1139 Объявляет — const FAnimNode_LinkedAnimGraph* const RuntimeLinkedAnimGraphNode = GetDebuggedAnimNode<FAnimNode_LinkedAnimLayer>();
1140 Возвращает RuntimeLinkedAnimGraphNode ? RuntimeLinkedAnimGraphNode : &Node
```

<a id="sym-997928"></a>

## UAnimGraphNode_LinkedAnimLayer::HandleFunctionReferenceChanged

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedAnimLayer.cpp, строка 1143 · function

```
void UAnimGraphNode_LinkedAnimLayer::HandleFunctionReferenceChanged(FName InNewName)
```

AST · строки 1143–1147

```
1145 Записывает в Node.Layer значение InNewName
1146 Вызывает ensure(FunctionReference.GetMemberName() == Node.Layer)
```

<a id="sym-997929"></a>

## UAnimGraphNode_LinkedInputPose::UAnimGraphNode_LinkedInputPose

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 39 · function

```
UAnimGraphNode_LinkedInputPose::UAnimGraphNode_LinkedInputPose()
```

AST · строки 39–42

```
40 Инициализирует — : InputPoseIndex(INDEX_NONE)
41 Пустое тело функции.
```

<a id="sym-997930"></a>

## UAnimGraphNode_LinkedInputPose::CreateClassVariablesFromBlueprint

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 44 · function

```
void UAnimGraphNode_LinkedInputPose::CreateClassVariablesFromBlueprint(IAnimBlueprintVariableCreationContext & InCreationContext)
```

AST · строки 44–62

```
46 Вызывает IterateFunctionParameters([this, &InCreationContext](const FName& InName, FEdGraphPinType InPinType) { if(!UAnimationGraphSchema::IsPosePin(InPinType)) { UEdGraphPin* Pin = FindPin(InName, EGPD_Output); if(Pin && Pin->LinkedTo.Num() > 0) { // create properties for 'local' linked input pose pins FProperty* NewLinkedInputPoseProperty = InCreationContext.CreateVariable(InName, InPinType); if(NewLinkedInputPoseProperty) { NewLinkedInputPoseProperty->SetPropertyFlags(CPF_BlueprintReadOnly); } } } })
```

<a id="sym-997931"></a>

## UAnimGraphNode_LinkedInputPose::CreateClassVariablesFromBlueprint::__anonc16c0c760102

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 47 · function

```
UAnimGraphNode_LinkedInputPose::CreateClassVariablesFromBlueprint::__anonc16c0c760102(const FName& InName, FEdGraphPinType InPinType)
```

Лямбда AST · строки 47–61

```
46 Захват лямбды — [this, &InCreationContext]
48 Если (!UAnimationGraphSchema::IsPosePin(InPinType))
50   Объявляет — UEdGraphPin* Pin = FindPin(InName, EGPD_Output);
51   Если (Pin && Pin->LinkedTo.Num() > 0)
54     Объявляет — FProperty* NewLinkedInputPoseProperty = InCreationContext.CreateVariable(InName, InPinType);
55     Если (NewLinkedInputPoseProperty)
57       Вызывает NewLinkedInputPoseProperty->SetPropertyFlags(CPF_BlueprintReadOnly)
```

<a id="sym-997932"></a>

## UAnimGraphNode_LinkedInputPose::ExpandNode

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 64 · function

```
void UAnimGraphNode_LinkedInputPose::ExpandNode(class FKismetCompilerContext & InCompilerContext,UEdGraph * InSourceGraph)
```

AST · строки 64–111

```
66 Вызывает IterateFunctionParameters([this, &InCompilerContext](const FName& InName, FEdGraphPinType InPinType) { if(!UAnimationGraphSchema::IsPosePin(InPinType)) { if(InCompilerContext.bIsFullCompile) { // Find the property we created in CreateClassVariablesFromBlueprint() FProperty* LinkedInputPoseProperty = FindFProperty<FProperty>(InCompilerContext.NewClass, InName); if(LinkedInputPoseProperty) { UEdGraphPin* Pin = FindPin(InName, EGPD_Output); if(Pin && Pin->LinkedTo.Num() > 0) { // Create new node for property access UK2Node_VariableGet* VariableGetNode = InCompilerContext.SpawnIntermediateNode<UK2Node_VariableGet>(this, GetGraph()); VariableGetNode->SetFromProperty(LinkedInputPoseProperty, true, LinkedInputPoseProperty->GetOwnerClass()); VariableGetNode->AllocateDefaultPins(); // Add pin to generated variable association, used for pin watching UEdGraphPin* TrueSourcePin = InCompilerContext.MessageLog.FindSourcePin(Pin); if (TrueSourcePin) { InCompilerContext.NewClass->GetDebugData().RegisterClassPropertyAssociation(TrueSourcePin, LinkedInputPoseProperty); } // link up to new node - note that this is not a FindPinChecked because if an interface changes without the // implementing class being loaded, then its graphs will not be conformed until AFTER the skeleton class // has been compiled, so the variable cannot be created. This also doesnt matter, as there wont be anything connected // to the pin yet anyways. UEdGraphPin* VariablePin = VariableGetNode->FindPin(LinkedInputPoseProperty->GetFName()); if(VariablePin) { TArray<UEdGraphPin*> Links = Pin->LinkedTo; Pin->BreakAllPinLinks(); for(UEdGraphPin* LinkPin : Links) { VariablePin->MakeLinkTo(LinkPin); } } } } } } })
```

<a id="sym-997933"></a>

## UAnimGraphNode_LinkedInputPose::ExpandNode::__anonc16c0c760202

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 67 · function

```
UAnimGraphNode_LinkedInputPose::ExpandNode::__anonc16c0c760202(const FName& InName, FEdGraphPinType InPinType)
```

Лямбда AST · строки 67–110

```
66 Захват лямбды — [this, &InCompilerContext]
68 Если (!UAnimationGraphSchema::IsPosePin(InPinType))
70   Если (InCompilerContext.bIsFullCompile)
73     Объявляет — FProperty* LinkedInputPoseProperty = FindFProperty<FProperty>(InCompilerContext.NewClass, InName);
74     Если (LinkedInputPoseProperty)
76       Объявляет — UEdGraphPin* Pin = FindPin(InName, EGPD_Output);
77       Если (Pin && Pin->LinkedTo.Num() > 0)
80         Объявляет — UK2Node_VariableGet* VariableGetNode = InCompilerContext.SpawnIntermediateNode<UK2Node_VariableGet>(this, GetGraph());
81         Вызывает VariableGetNode->SetFromProperty(LinkedInputPoseProperty, true, LinkedInputPoseProperty->GetOwnerClass())
82         Вызывает VariableGetNode->AllocateDefaultPins()
85         Объявляет — UEdGraphPin* TrueSourcePin = InCompilerContext.MessageLog.FindSourcePin(Pin);
86         Если (TrueSourcePin)
88           Вызывает InCompilerContext.NewClass->GetDebugData().RegisterClassPropertyAssociation(TrueSourcePin, LinkedInputPoseProperty)
95         Объявляет — UEdGraphPin* VariablePin = VariableGetNode->FindPin(LinkedInputPoseProperty->GetFName());
96         Если (VariablePin)
98           Объявляет — TArray<UEdGraphPin*> Links = Pin->LinkedTo;
99           Вызывает Pin->BreakAllPinLinks()
101           Перебор — for(UEdGraphPin* LinkPin : Links)
103             Вызывает VariablePin->MakeLinkTo(LinkPin)
```

<a id="sym-997934"></a>

## UAnimGraphNode_LinkedInputPose::ReconstructLayerNodes

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 113 · function

```
void UAnimGraphNode_LinkedInputPose::ReconstructLayerNodes(UBlueprint * InBlueprint)
```

AST · строки 113–129

```
115 Если (InBlueprint)
117   Объявляет — TArray<UAnimGraphNode_LinkedAnimLayer*> LinkedAnimLayers;
118   Вызывает FBlueprintEditorUtils::GetAllNodesOfClass<UAnimGraphNode_LinkedAnimLayer>(InBlueprint, LinkedAnimLayers)
120   Перебор — for(UAnimGraphNode_LinkedAnimLayer* LinkedAnimLayer : LinkedAnimLayers)
123     Если (LinkedAnimLayer->Node.Interface.Get() == nullptr)
125       Вызывает LinkedAnimLayer->ReconstructNode()
```

<a id="sym-997935"></a>

## UAnimGraphNode_LinkedInputPose::PostEditChangeProperty

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 131 · function

```
void UAnimGraphNode_LinkedInputPose::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 131–149

```
133 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
135 Если (PropertyChangedEvent.Property)
137   Если ( PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UAnimGraphNode_LinkedInputPose, Inputs) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UAnimGraphNode_LinkedInputPose, Node.Name) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(FAnimBlueprintFunctionPinInfo, Name) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(FAnimBlueprintFunctionPinInfo, Type))
142     Вызывает HandleInputPinArrayChanged()
143     Вызывает ReconstructNode()
144     Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetAnimBlueprint())
145     Вызывает ReconstructNode()
146     Вызывает ReconstructLayerNodes(GetAnimBlueprint())
```

<a id="sym-997936"></a>

## UAnimGraphNode_LinkedInputPose::GetNodeTitleColor

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 151 · function

```
FLinearColor UAnimGraphNode_LinkedInputPose::GetNodeTitleColor() const
```

AST · строки 151–154

```
153 Возвращает GetDefault<UGraphEditorSettings>()->ResultNodeTitleColor
```

<a id="sym-997937"></a>

## UAnimGraphNode_LinkedInputPose::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 156 · function

```
FText UAnimGraphNode_LinkedInputPose::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "ToolTip", "Inputs to a sub-animation graph from a parent instance.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–159

```
158 Возвращает LOCTEXT("ToolTip", "Inputs to a sub-animation graph from a parent instance.")
```

<a id="sym-997938"></a>

## UAnimGraphNode_LinkedInputPose::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 161 · function

```
FText UAnimGraphNode_LinkedInputPose::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 161–183

```
163 Объявляет — FText DefaultTitle = LOCTEXT("Title", "Input Pose");
165 Если (TitleType != ENodeTitleType::FullTitle)
167   Возвращает DefaultTitle
169 Иначе
171   Если (Node.Name != NAME_None)
173     Объявляет — FFormatNamedArguments Args;
174     Вызывает Args.Add(TEXT("NodeTitle"), DefaultTitle)
175     Вызывает Args.Add(TEXT("Name"), FText::FromName(Node.Name))
176     Возвращает FText::Format(LOCTEXT("TitleListFormatTagged", "{NodeTitle}\n{Name}"), Args)
178   Иначе
180     Возвращает DefaultTitle
```

<a id="sym-997939"></a>

## UAnimGraphNode_LinkedInputPose::GetMenuCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 185 · function

```
FText UAnimGraphNode_LinkedInputPose::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "LinkedAnimGraphCategory", "Animation|Linked Anim Graphs". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает LOCTEXT("LinkedAnimGraphCategory", "Animation|Linked Anim Graphs")
```

<a id="sym-997940"></a>

## UAnimGraphNode_LinkedInputPose::CanUserDeleteNode

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 190 · function

```
bool UAnimGraphNode_LinkedInputPose::CanUserDeleteNode() const
```

AST · строки 190–195

```
194 Возвращает GetGraph()->bAllowDeletion || GetGraph()->GetFName() == UEdGraphSchema_K2::GN_AnimGraph
```

<a id="sym-997941"></a>

## UAnimGraphNode_LinkedInputPose::CanDuplicateNode

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 197 · function

```
bool UAnimGraphNode_LinkedInputPose::CanDuplicateNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 197–200

```
199 Возвращает false
```

<a id="sym-997942"></a>

## CreateUniqueName

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 203 · function

```
FName CreateUniqueName(const FName & InBaseName,Predicate IsUnique)
```

AST · строки 203–215

```
205 Объявляет — FName CurrentName = InBaseName;
206 Объявляет — int32 CurrentIndex = 0;
208 Цикл с условием — while (!IsUnique(CurrentName))
210   Объявляет — FString PossibleName = InBaseName.ToString() + TEXT("_") + FString::FromInt(CurrentIndex++);
211   Записывает в CurrentName значение FName(*PossibleName)
214 Возвращает CurrentName
```

<a id="sym-997943"></a>

## UAnimGraphNode_LinkedInputPose::HandleInputPinArrayChanged

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 217 · function

```
void UAnimGraphNode_LinkedInputPose::HandleInputPinArrayChanged()
```

AST · строки 217–266

```
219 Объявляет — TArray<UAnimGraphNode_LinkedInputPose*> LinkedInputPoseNodes;
220 Объявляет — UAnimBlueprint* AnimBlueprint = GetAnimBlueprint();
222 Перебор — for(UEdGraph* Graph : AnimBlueprint->FunctionGraphs)
224   Если (Graph->Schema->IsChildOf(UAnimationGraphSchema::StaticClass()))
227     Вызывает Graph->GetNodesOfClass(LinkedInputPoseNodes)
231 Перебор — for(FAnimBlueprintFunctionPinInfo& Input : Inputs)
234   Если (Input.Name == NAME_None)
236     Записывает в Input.Name значение CreateUniqueName(TEXT("InputParam"), [&LinkedInputPoseNodes](FName InName) { for(UAnimGraphNode_LinkedInputPose* LinkedInputPoseNode : LinkedInputPoseNodes) { for(const FAnimBlueprintFunctionPinInfo& Input : LinkedInputPoseNode->Inputs) { if(Input.Name == InName) { return false; } } } return true; })
251     Если (Input.Type.PinCategory == NAME_None)
253       Объявляет — IAssetEditorInstance* AssetEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(AnimBlueprint, false);
254       Вызывает check(AssetEditor->GetEditorName() == "AnimationBlueprintEditor")
255       Объявляет — IAnimationBlueprintEditor* AnimationBlueprintEditor = static_cast<IAnimationBlueprintEditor*>(AssetEditor);
256       Записывает в Input.Type значение AnimationBlueprintEditor->GetLastGraphPinTypeUsed()
261 Объявляет — bool bIsInterface = AnimBlueprint->BlueprintType == BPTYPE_Interface;
262 Если (bIsInterface)
264   Вызывает UAnimationGraphSchema::AutoArrangeInterfaceGraph(*GetGraph())
```

<a id="sym-997944"></a>

## UAnimGraphNode_LinkedInputPose::HandleInputPinArrayChanged::__anonc16c0c760302

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 237 · function

```
UAnimGraphNode_LinkedInputPose::HandleInputPinArrayChanged::__anonc16c0c760302(FName InName)
```

Лямбда AST · строки 237–249

```
236 Захват лямбды — [&LinkedInputPoseNodes]
238 Перебор — for(UAnimGraphNode_LinkedInputPose* LinkedInputPoseNode : LinkedInputPoseNodes)
240   Перебор — for(const FAnimBlueprintFunctionPinInfo& Input : LinkedInputPoseNode->Inputs)
242     Если (Input.Name == InName)
244       Возвращает false
248 Возвращает true
```

<a id="sym-997945"></a>

## UAnimGraphNode_LinkedInputPose::AllocatePinsInternal

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 268 · function

```
void UAnimGraphNode_LinkedInputPose::AllocatePinsInternal()
```

AST · строки 268–281

```
271 Если (UFunction* Function = FunctionReference.ResolveMember<UFunction>(GetBlueprintClassFromNode()))
273   Вызывает CreatePinsFromStubFunction(Function)
276 Если (IsEditable())
279   Вызывает CreateUserDefinedPins()
```

<a id="sym-997946"></a>

## UAnimGraphNode_LinkedInputPose::AllocateDefaultPins

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 283 · function

```
void UAnimGraphNode_LinkedInputPose::AllocateDefaultPins()
```

AST · строки 283–288

```
285 Вызывает Super::AllocateDefaultPins()
287 Вызывает AllocatePinsInternal()
```

<a id="sym-997947"></a>

## UAnimGraphNode_LinkedInputPose::ReallocatePinsDuringReconstruction

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 290 · function

```
void UAnimGraphNode_LinkedInputPose::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

AST · строки 290–297

```
292 Вызывает Super::ReallocatePinsDuringReconstruction(OldPins)
294 Вызывает AllocatePinsInternal()
296 Вызывает RestoreSplitPins(OldPins)
```

<a id="sym-997948"></a>

## UAnimGraphNode_LinkedInputPose::CreateUserDefinedPins

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 299 · function

```
void UAnimGraphNode_LinkedInputPose::CreateUserDefinedPins()
```

AST · строки 299–306

```
301 Перебор — for(FAnimBlueprintFunctionPinInfo& PinInfo : Inputs)
303   Объявляет — UEdGraphPin* NewPin = CreatePin(EEdGraphPinDirection::EGPD_Output, PinInfo.Type, PinInfo.Name);
304   Записывает в NewPin->PinFriendlyName значение FText::FromName(PinInfo.Name)
```

<a id="sym-997949"></a>

## UAnimGraphNode_LinkedInputPose::CreatePinsFromStubFunction

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 308 · function

```
void UAnimGraphNode_LinkedInputPose::CreatePinsFromStubFunction(const UFunction * Function)
```

AST · строки 308–322

```
310 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
312 Вызывает IterateFunctionParameters([this, K2Schema, Function](const FName& InName, const FEdGraphPinType& InPinType) { if(!UAnimationGraphSchema::IsPosePin(InPinType)) { UEdGraphPin* Pin = CreatePin(EGPD_Output, InPinType, InName); K2Schema->SetPinAutogeneratedDefaultValueBasedOnType(Pin); UK2Node_CallFunction::GeneratePinTooltipFromFunction(*Pin, Function); } })
```

<a id="sym-997950"></a>

## UAnimGraphNode_LinkedInputPose::CreatePinsFromStubFunction::__anonc16c0c760402

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 313 · function

```
UAnimGraphNode_LinkedInputPose::CreatePinsFromStubFunction::__anonc16c0c760402(const FName& InName, const FEdGraphPinType& InPinType)
```

Лямбда AST · строки 313–321

```
312 Захват лямбды — [this, K2Schema, Function]
314 Если (!UAnimationGraphSchema::IsPosePin(InPinType))
316   Объявляет — UEdGraphPin* Pin = CreatePin(EGPD_Output, InPinType, InName);
317   Вызывает K2Schema->SetPinAutogeneratedDefaultValueBasedOnType(Pin)
319   Вызывает UK2Node_CallFunction::GeneratePinTooltipFromFunction(*Pin, Function)
```

<a id="sym-997951"></a>

## UAnimGraphNode_LinkedInputPose::ConformInputPoseName

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 324 · function

```
void UAnimGraphNode_LinkedInputPose::ConformInputPoseName()
```

AST · строки 324–333

```
326 Вызывает IterateFunctionParameters([this](const FName& InName, const FEdGraphPinType& InPinType) { if(UAnimationGraphSchema::IsPosePin(InPinType)) { Node.Name = InName; } })
```

<a id="sym-997952"></a>

## UAnimGraphNode_LinkedInputPose::ConformInputPoseName::__anonc16c0c760502

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 327 · function

```
UAnimGraphNode_LinkedInputPose::ConformInputPoseName::__anonc16c0c760502(const FName& InName, const FEdGraphPinType& InPinType)
```

Лямбда AST · строки 327–332

```
326 Захват лямбды — [this]
328 Если (UAnimationGraphSchema::IsPosePin(InPinType))
330   Записывает в Node.Name значение InName
```

<a id="sym-997953"></a>

## UAnimGraphNode_LinkedInputPose::ValidateAgainstFunctionReference

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 335 · function

```
bool UAnimGraphNode_LinkedInputPose::ValidateAgainstFunctionReference() const
```

AST · строки 335–345

```
337 Объявляет — bool bValid = false;
339 Вызывает IterateFunctionParameters([this, &bValid](const FName& InName, const FEdGraphPinType& InPinType) { bValid = true; })
344 Возвращает bValid
```

<a id="sym-997954"></a>

## UAnimGraphNode_LinkedInputPose::ValidateAgainstFunctionReference::__anonc16c0c760602

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 340 · function

```
UAnimGraphNode_LinkedInputPose::ValidateAgainstFunctionReference::__anonc16c0c760602(const FName& InName, const FEdGraphPinType& InPinType)
```

Лямбда AST · строки 340–342

```
339 Захват лямбды — [this, &bValid]
341 Записывает в bValid значение true
```

<a id="sym-997955"></a>

## UAnimGraphNode_LinkedInputPose::PostPlacedNewNode

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 347 · function

```
void UAnimGraphNode_LinkedInputPose::PostPlacedNewNode()
```

AST · строки 347–391

```
349 Если (IsEditable())
351   Объявляет — TArray<UAnimGraphNode_LinkedInputPose*> LinkedInputPoseNodes;
352   Объявляет — UAnimBlueprint* AnimBlueprint = CastChecked<UAnimBlueprint>(GetGraph()->GetOuter());
353   Перебор — for(UEdGraph* Graph : AnimBlueprint->FunctionGraphs)
355     Если (Graph->Schema->IsChildOf(UAnimationGraphSchema::StaticClass()))
358       Вызывает Graph->GetNodesOfClass(LinkedInputPoseNodes)
362   Записывает в Node.Name значение CreateUniqueName(FAnimNode_LinkedInputPose::DefaultInputPoseName, [this, &LinkedInputPoseNodes](const FName& InNameToCheck) { for(UAnimGraphNode_LinkedInputPose* LinkedInputPoseNode : LinkedInputPoseNodes) { if(LinkedInputPoseNode != this && LinkedInputPoseNode->Node.Name == InNameToCheck) { return false; } } return true; })
375   Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([WeakThis = TWeakObjectPtr<UAnimGraphNode_LinkedInputPose>(this)](float InDeltaTime) { QUICK_SCOPE_CYCLE_COUNTER(STAT_UAnimGraphNode_LinkedInputPose_PostPlacedNewNode); if(UAnimGraphNode_LinkedInputPose* LinkedInputPoseNode = WeakThis.Get()) { // refresh the BP editor's details panel in case we are viewing the graph if(IAssetEditorInstance* AssetEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(LinkedInputPoseNode->GetAnimBlueprint(), false)) { check(AssetEditor->GetEditorName() == "AnimationBlueprintEditor"); IAnimationBlueprintEditor* AnimationBlueprintEditor = static_cast<IAnimationBlueprintEditor*>(AssetEditor); AnimationBlueprintEditor->RefreshInspector(); } } return false; }))
```

<a id="sym-997956"></a>

## UAnimGraphNode_LinkedInputPose::PostPlacedNewNode::__anonc16c0c760702

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 363 · function

```
UAnimGraphNode_LinkedInputPose::PostPlacedNewNode::__anonc16c0c760702(const FName& InNameToCheck)
```

Лямбда AST · строки 363–373

```
362 Захват лямбды — [this, &LinkedInputPoseNodes]
364 Перебор — for(UAnimGraphNode_LinkedInputPose* LinkedInputPoseNode : LinkedInputPoseNodes)
366   Если (LinkedInputPoseNode != this && LinkedInputPoseNode->Node.Name == InNameToCheck)
368     Возвращает false
372 Возвращает true
```

<a id="sym-997957"></a>

## UAnimGraphNode_LinkedInputPose::PostPlacedNewNode::__anonc16c0c760802

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 376 · function

```
UAnimGraphNode_LinkedInputPose::PostPlacedNewNode::__anonc16c0c760802(float InDeltaTime)
```

Лямбда AST · строки 376–389

```
375 Захват лямбды — [WeakThis = TWeakObjectPtr<UAnimGraphNode_LinkedInputPose>(this)]
377 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UAnimGraphNode_LinkedInputPose_PostPlacedNewNode)
378 Если (UAnimGraphNode_LinkedInputPose* LinkedInputPoseNode = WeakThis.Get())
381   Если (IAssetEditorInstance* AssetEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(LinkedInputPoseNode->GetAnimBlueprint(), false))
383     Вызывает check(AssetEditor->GetEditorName() == "AnimationBlueprintEditor")
384     Объявляет — IAnimationBlueprintEditor* AnimationBlueprintEditor = static_cast<IAnimationBlueprintEditor*>(AssetEditor);
385     Вызывает AnimationBlueprintEditor->RefreshInspector()
388 Возвращает false
```

<a id="sym-997958"></a>

## SLinkedInputPoseNodeLabelWidget::SLATE_BEGIN_ARGS

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 396 · function

```
SLinkedInputPoseNodeLabelWidget::SLATE_BEGIN_ARGS(SLinkedInputPoseNodeLabelWidget)
```

AST · строки 396–396

```
396 Пустое тело функции.
```

<a id="sym-997959"></a>

## SLinkedInputPoseNodeLabelWidget::SLATE_END_ARGS

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 397 · function

```
SLinkedInputPoseNodeLabelWidget::SLATE_END_ARGS()
```

Границы Ctags · строки 397–412

```
401 Записывает в NamePropertyHandle значение InNamePropertyHandle
402 Записывает в WeakLinkedInputPoseNode значение InLinkedInputPoseNode
404 Операция — ChildSlot [ SAssignNew(NameTextBox, SEditableTextBox) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &SLinkedInputPoseNodeLabelWidget::HandleGetNameText) .OnTextChanged(this, &SLinkedInputPoseNodeLabelWidget::HandleTextChanged) .OnTextCommitted(this, &SLinkedInputPoseNodeLabelWidget::HandleTextCommitted) ]
```

<a id="sym-997960"></a>

## SLinkedInputPoseNodeLabelWidget::HandleGetNameText

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 414 · function

```
FText SLinkedInputPoseNodeLabelWidget::HandleGetNameText() const
```

Возвращает результат FText::FromName с аргументами WeakLinkedInputPoseNode->Node.Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 414–417

```
416 Возвращает FText::FromName(WeakLinkedInputPoseNode->Node.Name)
```

<a id="sym-997961"></a>

## SLinkedInputPoseNodeLabelWidget::IsNameValid

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 419 · function

```
bool SLinkedInputPoseNodeLabelWidget::IsNameValid(const FString & InNewName,FText & OutReason)
```

AST · строки 419–454

```
421 Если (InNewName.Len() == 0)
423   Записывает в OutReason значение LOCTEXT("ZeroSizeLinkedInputPoseError", "A name must be specified.")
424   Возвращает false
426 Иначе
426   Если (InNewName.Equals(TEXT("None"), ESearchCase::IgnoreCase))
428     Записывает в OutReason значение LOCTEXT("LinkedInputPoseInvalidName", "This name is invalid.")
429     Возвращает false
431   Иначе
433     Объявляет — UAnimBlueprint* AnimBlueprint = CastChecked<UAnimBlueprint>(WeakLinkedInputPoseNode->GetGraph()->GetOuter());
434     Перебор — for(UEdGraph* Graph : AnimBlueprint->FunctionGraphs)
436       Если (Graph->Schema->IsChildOf(UAnimationGraphSchema::StaticClass()))
438         Объявляет — TArray<UAnimGraphNode_LinkedInputPose*> LinkedInputPoseNodes;
439         Вызывает Graph->GetNodesOfClass(LinkedInputPoseNodes)
441         Перебор — for(UAnimGraphNode_LinkedInputPose* LinkedInputPoseNode : LinkedInputPoseNodes)
443           Если (LinkedInputPoseNode != WeakLinkedInputPoseNode.Get() && LinkedInputPoseNode->Node.Name.ToString().Equals(InNewName, ESearchCase::IgnoreCase))
445             Записывает в OutReason значение LOCTEXT("DuplicateLinkedInputPoseError", "This linked input pose name already exists in this blueprint.")
446             Возвращает false
452     Возвращает true
```

<a id="sym-997962"></a>

## SLinkedInputPoseNodeLabelWidget::HandleTextChanged

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 456 · function

```
void SLinkedInputPoseNodeLabelWidget::HandleTextChanged(const FText & InNewText)
```

AST · строки 456–469

```
458 Объявляет — const FString NewTextAsString = InNewText.ToString();
460 Объявляет — FText Reason;
461 Если (!IsNameValid(NewTextAsString, Reason))
463   Вызывает NameTextBox->SetError(Reason)
465 Иначе
467   Вызывает NameTextBox->SetError(FText::GetEmpty())
```

<a id="sym-997963"></a>

## SLinkedInputPoseNodeLabelWidget::HandleTextCommitted

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 471 · function

```
void SLinkedInputPoseNodeLabelWidget::HandleTextCommitted(const FText & InNewText,ETextCommit::Type InCommitType)
```

AST · строки 471–482

```
473 Объявляет — const FString NewTextAsString = InNewText.ToString();
474 Объявляет — FText Reason;
475 Если (IsNameValid(NewTextAsString, Reason))
477   Объявляет — FName NewName = *InNewText.ToString();
478   Вызывает NamePropertyHandle->SetValue(NewName)
481 Вызывает NameTextBox->SetError(FText::GetEmpty())
```

<a id="sym-997964"></a>

## UAnimGraphNode_LinkedInputPose::CustomizeDetails

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 489 · function

```
void UAnimGraphNode_LinkedInputPose::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 489–545

```
491 Объявляет — IDetailCategoryBuilder& InputsCategoryBuilder = DetailBuilder.EditCategory("Inputs");
493 Объявляет — TArray<TWeakObjectPtr<UObject>> OuterObjects;
494 Вызывает DetailBuilder.GetObjectsBeingCustomized(OuterObjects)
495 Если (OuterObjects.Num() != 1)
497   Вызывает InputsCategoryBuilder.SetCategoryVisibility(false)
498   Завершает вызов без значения
502 Объявляет — UAnimGraphNode_LinkedInputPose* OuterNode = CastChecked<UAnimGraphNode_LinkedInputPose>(OuterObjects[0].Get());
503 Если (!OuterNode->CanUserDeleteNode())
505   Объявляет — FText ReadOnlyWarning = LOCTEXT("ReadOnlyWarning", "This input pose is read-only and cannot be edited");
507   Вызывает InputsCategoryBuilder.SetCategoryVisibility(false)
509   Объявляет — IDetailCategoryBuilder& WarningCategoryBuilder = DetailBuilder.EditCategory("InputPose", LOCTEXT("InputPoseCategory", "Input Pose"));
510   Операция — WarningCategoryBuilder.AddCustomRow(ReadOnlyWarning) .WholeRowContent() [ SNew(STextBlock) .Text(ReadOnlyWarning) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
518   Завершает вызов без значения
521 Объявляет — TSharedPtr<IPropertyHandle> NamePropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UAnimGraphNode_LinkedInputPose, Node.Name), GetClass());
522 Операция — InputsCategoryBuilder.AddProperty(NamePropertyHandle) .OverrideResetToDefault(FResetToDefaultOverride::Hide()) .CustomWidget() .NameContent() [ NamePropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ MakeNameWidget(DetailBuilder) ]
534 Объявляет — UEdGraph* Graph = GetGraph();
535 Если (Graph && Graph->GetFName() != UEdGraphSchema_K2::GN_AnimGraph)
537   Вызывает InputsCategoryBuilder.AddProperty(GET_MEMBER_NAME_CHECKED(UAnimGraphNode_LinkedInputPose, Inputs), GetClass()) .ShouldAutoExpand(true)
540 Иначе
542   Объявляет — TSharedPtr<IPropertyHandle> InputsPropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UAnimGraphNode_LinkedInputPose, Inputs), GetClass());
543   Вызывает InputsPropertyHandle->MarkHiddenByCustomization()
```

<a id="sym-997965"></a>

## UAnimGraphNode_LinkedInputPose::OnCopyTermDefaultsToDefaultObject

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 547 · function

```
void UAnimGraphNode_LinkedInputPose::OnCopyTermDefaultsToDefaultObject(IAnimBlueprintCopyTermDefaultsContext & InCompilationContext,IAnimBlueprintNodeCopyTermDefaultsContext & InPerNodeContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 547–553

```
549 Объявляет — UAnimGraphNode_LinkedInputPose* TrueNode = InCompilationContext.GetMessageLog().FindSourceObjectTypeChecked<UAnimGraphNode_LinkedInputPose>(this);
551 Объявляет — FAnimNode_LinkedInputPose* DestinationNode = reinterpret_cast<FAnimNode_LinkedInputPose*>(InPerNodeContext.GetDestinationPtr());
552 Записывает в DestinationNode->Graph значение TrueNode->GetGraph()->GetFName()
```

<a id="sym-997966"></a>

## UAnimGraphNode_LinkedInputPose::GetRequiredExtensions

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 555 · function

```
void UAnimGraphNode_LinkedInputPose::GetRequiredExtensions(TArray<TSubclassOf<UAnimBlueprintExtension>> & OutExtensions) const
```

AST · строки 555–559

```
557 Вызывает Super::GetRequiredExtensions(OutExtensions)
558 Вызывает OutExtensions.Add(UAnimBlueprintExtension_LinkedInputPose::StaticClass())
```

<a id="sym-997967"></a>

## UAnimGraphNode_LinkedInputPose::MakeNameWidget

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 561 · function

```
TSharedRef<SWidget> UAnimGraphNode_LinkedInputPose::MakeNameWidget(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 561–565

```
563 Объявляет — TSharedPtr<IPropertyHandle> NamePropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UAnimGraphNode_LinkedInputPose, Node.Name), GetClass());
564 Возвращает SNew(SLinkedInputPoseNodeLabelWidget, NamePropertyHandle, this)
```

<a id="sym-997968"></a>

## UAnimGraphNode_LinkedInputPose::HasExternalDependencies

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 567 · function

```
bool UAnimGraphNode_LinkedInputPose::HasExternalDependencies(TArray<UStruct * > * OptionalOutput) const
```

AST · строки 567–580

```
569 Объявляет — const UBlueprint* SourceBlueprint = GetBlueprint();
571 Объявляет — UClass* SourceClass = FunctionReference.GetMemberParentClass(GetBlueprintClassFromNode());
572 Объявляет — bool bResult = (SourceClass != nullptr) && (SourceClass->ClassGeneratedBy.Get() != SourceBlueprint);
573 Если (bResult && OptionalOutput)
575   Вызывает OptionalOutput->AddUnique(SourceClass)
578 Объявляет — const bool bSuperResult = Super::HasExternalDependencies(OptionalOutput);
579 Возвращает bSuperResult || bResult
```

<a id="sym-997969"></a>

## UAnimGraphNode_LinkedInputPose::GetNumInputs

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 582 · function

```
int32 UAnimGraphNode_LinkedInputPose::GetNumInputs() const
```

AST · строки 582–603

```
584 Если (UFunction* Function = FunctionReference.ResolveMember<UFunction>(GetBlueprintClassFromNode()))
587   Объявляет — int32 NumParameters = 0;
589   Вызывает IterateFunctionParameters([&NumParameters](const FName& InName, const FEdGraphPinType& InPinType) { if(!UAnimationGraphSchema::IsPosePin(InPinType)) { NumParameters++; } })
597   Возвращает NumParameters
599 Иначе
601   Возвращает Inputs.Num()
```

<a id="sym-997970"></a>

## UAnimGraphNode_LinkedInputPose::GetNumInputs::__anonc16c0c760902

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 590 · function

```
UAnimGraphNode_LinkedInputPose::GetNumInputs::__anonc16c0c760902(const FName& InName, const FEdGraphPinType& InPinType)
```

Лямбда AST · строки 590–595

```
589 Захват лямбды — [&NumParameters]
591 Если (!UAnimationGraphSchema::IsPosePin(InPinType))
593   Операция — NumParameters++
```

<a id="sym-997971"></a>

## UAnimGraphNode_LinkedInputPose::PromoteFromInterfaceOverride

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 605 · function

```
void UAnimGraphNode_LinkedInputPose::PromoteFromInterfaceOverride()
```

AST · строки 605–621

```
607 Если (UFunction* Function = FunctionReference.ResolveMember<UFunction>(GetBlueprintClassFromNode()))
609   Вызывает IterateFunctionParameters([this](const FName& InName, const FEdGraphPinType& InPinType) { if(!UAnimationGraphSchema::IsPosePin(InPinType)) { Inputs.Emplace(InName, InPinType); } })
618   Вызывает FunctionReference.SetSelfMember(FunctionReference.GetMemberName())
619   Записывает в InputPoseIndex значение INDEX_NONE
```

<a id="sym-997972"></a>

## UAnimGraphNode_LinkedInputPose::PromoteFromInterfaceOverride::__anonc16c0c760a02

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 610 · function

```
UAnimGraphNode_LinkedInputPose::PromoteFromInterfaceOverride::__anonc16c0c760a02(const FName& InName, const FEdGraphPinType& InPinType)
```

Лямбда AST · строки 610–615

```
609 Захват лямбды — [this]
611 Если (!UAnimationGraphSchema::IsPosePin(InPinType))
613   Вызывает Inputs.Emplace(InName, InPinType)
```

<a id="sym-997973"></a>

## UAnimGraphNode_LinkedInputPose::IterateFunctionParameters

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 623 · function

```
void UAnimGraphNode_LinkedInputPose::IterateFunctionParameters(TFunctionRef<void (const FName &,const FEdGraphPinType &)> InFunc) const
```

AST · строки 623–685

```
625 Если (UFunction* Function = FunctionReference.ResolveMember<UFunction>(GetBlueprintClassFromNode()))
627   Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
630   Записывает в Function значение FBlueprintEditorUtils::GetMostUpToDateFunction(Function)
633   Объявляет — int32 CurrentPoseIndex = 0;
634   Объявляет — FProperty* PoseParam = nullptr;
635   Цикл — for (TFieldIterator<FProperty> PropIt(Function); PropIt && (PropIt->PropertyFlags & CPF_Parm); ++PropIt)
637     Объявляет — FProperty* Param = *PropIt;
639     Объявляет — const bool bIsFunctionInput = !Param->HasAnyPropertyFlags(CPF_OutParm) || Param->HasAnyPropertyFlags(CPF_ReferenceParm);
641     Если (bIsFunctionInput)
643       Объявляет — FEdGraphPinType PinType;
644       Если (K2Schema->ConvertPropertyToPinType(Param, PinType))
646         Если (PoseParam == nullptr)
648           Если (UAnimationGraphSchema::IsPosePin(PinType))
650             Если (CurrentPoseIndex == InputPoseIndex)
652               Записывает в PoseParam значение Param
653               Вызывает InFunc(Param->GetFName(), PinType)
655             Операция — CurrentPoseIndex++
658         Иначе
660           Если (UAnimationGraphSchema::IsPosePin(PinType))
663             Выходит из ближайшего цикла или switch — break;
665           Иначе
667             Вызывает InFunc(Param->GetFName(), PinType)
674 Иначе
677   Вызывает InFunc(Node.Name, UAnimationGraphSchema::MakeLocalSpacePosePin())
680   Перебор — for(const FAnimBlueprintFunctionPinInfo& PinInfo : Inputs)
682     Вызывает InFunc(PinInfo.Name, PinInfo.Type)
```

<a id="sym-997974"></a>

## UAnimGraphNode_LinkedInputPose::IsCompatibleWithGraph

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 687 · function

```
bool UAnimGraphNode_LinkedInputPose::IsCompatibleWithGraph(UEdGraph const * Graph) const
```

AST · строки 687–690

```
689 Возвращает Graph->GetFName() == UEdGraphSchema_K2::GN_AnimGraph
```

<a id="sym-997975"></a>

## UAnimGraphNode_LinkedInputPose::GetOutputLinkAttributes

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 692 · function

```
void UAnimGraphNode_LinkedInputPose::GetOutputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

AST · строки 692–700

```
695 Объявляет — const UAnimGraphAttributes* AnimGraphAttributes = GetDefault<UAnimGraphAttributes>();
696 Вызывает AnimGraphAttributes->ForEachAttribute([&OutAttributes](const FAnimGraphAttributeDesc& InDesc) { OutAttributes.Add(InDesc.Name); })
```

<a id="sym-997976"></a>

## UAnimGraphNode_LinkedInputPose::GetOutputLinkAttributes::__anonc16c0c760b02

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 697 · function

```
UAnimGraphNode_LinkedInputPose::GetOutputLinkAttributes::__anonc16c0c760b02(const FAnimGraphAttributeDesc& InDesc)
```

Лямбда AST · строки 697–699

```
696 Захват лямбды — [&OutAttributes]
698 Вызывает OutAttributes.Add(InDesc.Name)
```

<a id="sym-997977"></a>

## UAnimGraphNode_LinkedInputPose::AnalyzeLinks

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 702 · function

```
void UAnimGraphNode_LinkedInputPose::AnalyzeLinks(TArrayView<UAnimGraphNode_Base * > InAnimNodes)
```

AST · строки 702–768

```
704 Записывает в Node.bIsOutputLinked значение false
707 Объявляет — TArray<UAnimGraphNode_Base*> RootSet;
708 Перебор — for (UAnimGraphNode_Base* InNode : InAnimNodes)
710   Если (InNode->IsNodeRootSet())
712     Вызывает RootSet.Add(InNode)
716 Операция — struct FNodeVisitorDownPoseWires { TSet<UEdGraphNode*> VisitedNodes; const UAnimationGraphSchema* Schema; FNodeVisitorDownPoseWires() { Schema = GetDefault<UAnimationGraphSchema>(); } // Traverse root set looking for this node bool TraverseNodes(UEdGraphNode* CurrentNode, UAnimGraphNode_LinkedInputPose* SearchedNode) { VisitedNodes.Add(CurrentNode); // Follow every exec output pin for (int32 i = 0; i < CurrentNode->Pins.Num(); ++i) { UEdGraphPin* MyPin = CurrentNode->Pins[i]; if ((MyPin->Direction == EGPD_Input) && (Schema->IsPosePin(MyPin->PinType))) { for (int32 j = 0; j < MyPin->LinkedTo.Num(); ++j) { UEdGraphPin* OtherPin = MyPin->LinkedTo[j]; UEdGraphNode* OtherNode = OtherPin->GetOwningNode(); if (!VisitedNodes.Contains(OtherNode)) { // Found ? if (OtherNode == SearchedNode || TraverseNodes(OtherNode, SearchedNode)) { return true; } } } } } return false; } }
757 Объявляет — FNodeVisitorDownPoseWires Visitor;
760 Перебор — for (UAnimGraphNode_Base* RootNode : RootSet)
762   Если (Visitor.TraverseNodes(RootNode, this))
764     Записывает в Node.bIsOutputLinked значение true
765     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-997978"></a>

## UAnimGraphNode_LinkedInputPose::AnalyzeLinks::FNodeVisitorDownPoseWires::FNodeVisitorDownPoseWires

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 721 · function

```
UAnimGraphNode_LinkedInputPose::AnalyzeLinks::FNodeVisitorDownPoseWires::FNodeVisitorDownPoseWires()
```

AST · строки 721–724

```
723 Записывает в Schema значение GetDefault<UAnimationGraphSchema>()
```

<a id="sym-997979"></a>

## UAnimGraphNode_LinkedInputPose::AnalyzeLinks::FNodeVisitorDownPoseWires::TraverseNodes

Source/Editor/AnimGraph/Private/AnimGraphNode_LinkedInputPose.cpp, строка 727 · function

```
bool UAnimGraphNode_LinkedInputPose::AnalyzeLinks::FNodeVisitorDownPoseWires::TraverseNodes(UEdGraphNode * CurrentNode,UAnimGraphNode_LinkedInputPose * SearchedNode)
```

AST · строки 727–754

```
729 Вызывает VisitedNodes.Add(CurrentNode)
732 Цикл — for (int32 i = 0; i < CurrentNode->Pins.Num(); ++i)
734   Объявляет — UEdGraphPin* MyPin = CurrentNode->Pins[i];
736   Если ((MyPin->Direction == EGPD_Input) && (Schema->IsPosePin(MyPin->PinType)))
738     Цикл — for (int32 j = 0; j < MyPin->LinkedTo.Num(); ++j)
740       Объявляет — UEdGraphPin* OtherPin = MyPin->LinkedTo[j];
741       Объявляет — UEdGraphNode* OtherNode = OtherPin->GetOwningNode();
742       Если (!VisitedNodes.Contains(OtherNode))
745         Если (OtherNode == SearchedNode || TraverseNodes(OtherNode, SearchedNode))
747           Возвращает true
753 Возвращает false
```

<a id="sym-997980"></a>

## UAnimGraphNode_LocalRefPose::UAnimGraphNode_LocalRefPose

Source/Editor/AnimGraph/Private/AnimGraphNode_LocalRefPose.cpp, строка 12 · function

```
UAnimGraphNode_LocalRefPose::UAnimGraphNode_LocalRefPose(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–16

```
13 Инициализирует — : Super(ObjectInitializer)
15 Вызывает Node.SetRefPoseType(EIT_LocalSpace)
```

<a id="sym-997981"></a>

## UAnimGraphNode_LocalRefPose::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_LocalRefPose.cpp, строка 18 · function

```
FText UAnimGraphNode_LocalRefPose::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "UAnimGraphNode_LocalRefPose_Tooltip", "Returns local space reference pose.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает LOCTEXT("UAnimGraphNode_LocalRefPose_Tooltip", "Returns local space reference pose.")
```

<a id="sym-997982"></a>

## UAnimGraphNode_LocalRefPose::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_LocalRefPose.cpp, строка 23 · function

```
FText UAnimGraphNode_LocalRefPose::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "UAnimGraphNode_LocalRefPose_Title", "Local Space Ref Pose". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает LOCTEXT("UAnimGraphNode_LocalRefPose_Title", "Local Space Ref Pose")
```

<a id="sym-997983"></a>

## UAnimGraphNode_LocalToComponentSpace::UAnimGraphNode_LocalToComponentSpace

Source/Editor/AnimGraph/Private/AnimGraphNode_LocalToComponentSpace.cpp, строка 13 · function

```
UAnimGraphNode_LocalToComponentSpace::UAnimGraphNode_LocalToComponentSpace(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–16

```
14 Инициализирует — : Super(ObjectInitializer)
15 Пустое тело функции.
```

<a id="sym-997984"></a>

## UAnimGraphNode_LocalToComponentSpace::GetNodeTitleColor

Source/Editor/AnimGraph/Private/AnimGraphNode_LocalToComponentSpace.cpp, строка 18 · function

```
FLinearColor UAnimGraphNode_LocalToComponentSpace::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.7f, 0.7f, 0.7f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает FLinearColor(0.7f, 0.7f, 0.7f)
```

<a id="sym-997985"></a>

## UAnimGraphNode_LocalToComponentSpace::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_LocalToComponentSpace.cpp, строка 23 · function

```
FText UAnimGraphNode_LocalToComponentSpace::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_LocalToComponentSpace_Tooltip", "Convert Local Pose to Component Space Pose". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает LOCTEXT("AnimGraphNode_LocalToComponentSpace_Tooltip", "Convert Local Pose to Component Space Pose")
```

<a id="sym-997986"></a>

## UAnimGraphNode_LocalToComponentSpace::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_LocalToComponentSpace.cpp, строка 28 · function

```
FText UAnimGraphNode_LocalToComponentSpace::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_LocalToComponentSpace_Title", "Local To Component". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает LOCTEXT("AnimGraphNode_LocalToComponentSpace_Title", "Local To Component")
```

<a id="sym-997987"></a>

## UAnimGraphNode_LocalToComponentSpace::GetMenuCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_LocalToComponentSpace.cpp, строка 33 · function

```
FText UAnimGraphNode_LocalToComponentSpace::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_LocalToComponentSpace_Category", "Animation|Convert Spaces". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает LOCTEXT("AnimGraphNode_LocalToComponentSpace_Category", "Animation|Convert Spaces")
```

<a id="sym-997988"></a>

## UAnimGraphNode_LocalToComponentSpace::CreateOutputPins

Source/Editor/AnimGraph/Private/AnimGraphNode_LocalToComponentSpace.cpp, строка 38 · function

```
void UAnimGraphNode_LocalToComponentSpace::CreateOutputPins()
```

AST · строки 38–41

```
40 Вызывает CreatePin(EGPD_Output, UAnimationGraphSchema::PC_Struct, FComponentSpacePoseLink::StaticStruct(), TEXT("ComponentPose"))
```

<a id="sym-997989"></a>

## UAnimGraphNode_LocalToComponentSpace::PostProcessPinName

Source/Editor/AnimGraph/Private/AnimGraphNode_LocalToComponentSpace.cpp, строка 43 · function

```
void UAnimGraphNode_LocalToComponentSpace::PostProcessPinName(const UEdGraphPin * Pin,FString & DisplayName) const
```

Передаёт управление DisplayName.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает DisplayName.Reset()
```

<a id="sym-997990"></a>

## UAnimGraphNode_LookAt::UAnimGraphNode_LookAt

Source/Editor/AnimGraph/Private/AnimGraphNode_LookAt.cpp, строка 16 · function

```
UAnimGraphNode_LookAt::UAnimGraphNode_LookAt(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–19

```
17 Инициализирует — : Super(ObjectInitializer)
18 Пустое тело функции.
```

<a id="sym-997991"></a>

## UAnimGraphNode_LookAt::GetControllerDescription

Source/Editor/AnimGraph/Private/AnimGraphNode_LookAt.cpp, строка 21 · function

```
FText UAnimGraphNode_LookAt::GetControllerDescription() const
```

Возвращает результат LOCTEXT с аргументами "LookAtNode", "Look At". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает LOCTEXT("LookAtNode", "Look At")
```

<a id="sym-997992"></a>

## UAnimGraphNode_LookAt::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_LookAt.cpp, строка 26 · function

```
FText UAnimGraphNode_LookAt::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_LookAt_Tooltip", "This node allow a bone to trace or follow another bone". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает LOCTEXT("AnimGraphNode_LookAt_Tooltip", "This node allow a bone to trace or follow another bone")
```

<a id="sym-997993"></a>

## UAnimGraphNode_LookAt::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_LookAt.cpp, строка 31 · function

```
FText UAnimGraphNode_LookAt::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 31–56

```
33 Если ((TitleType == ENodeTitleType::ListView || TitleType == ENodeTitleType::MenuTitle) && (Node.BoneToModify.BoneName == NAME_None))
35   Возвращает GetControllerDescription()
39 Иначе
41   Объявляет — FFormatNamedArguments Args;
42   Вызывает Args.Add(TEXT("ControllerDescription"), GetControllerDescription())
43   Вызывает Args.Add(TEXT("BoneName"), FText::FromName(Node.BoneToModify.BoneName))
46   Если (TitleType == ENodeTitleType::ListView || TitleType == ENodeTitleType::MenuTitle)
48     Вызывает CachedNodeTitles.SetCachedTitle(TitleType, FText::Format(LOCTEXT("AnimGraphNode_LookAt_ListTitle", "{ControllerDescription} - Bone: {BoneName}"), Args), this)
50   Иначе
52     Вызывает CachedNodeTitles.SetCachedTitle(TitleType, FText::Format(LOCTEXT("AnimGraphNode_LookAt_Title", "{ControllerDescription}\nBone: {BoneName}"), Args), this)
55 Возвращает CachedNodeTitles[TitleType]
```

<a id="sym-997994"></a>

## UAnimGraphNode_LookAt::Draw

Source/Editor/AnimGraph/Private/AnimGraphNode_LookAt.cpp, строка 58 · function

```
void UAnimGraphNode_LookAt::Draw(FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * SkelMeshComp) const
```

AST · строки 58–67

```
60 Если (SkelMeshComp)
62   Если (FAnimNode_LookAt* ActiveNode = GetActiveInstanceNode<FAnimNode_LookAt>(SkelMeshComp->GetAnimInstance()))
64     Вызывает ActiveNode->ConditionalDebugDraw(PDI, SkelMeshComp)
```

<a id="sym-997995"></a>

## UAnimGraphNode_LookAt::Serialize

Source/Editor/AnimGraph/Private/AnimGraphNode_LookAt.cpp, строка 70 · function

```
void UAnimGraphNode_LookAt::Serialize(FArchive & Ar)
```

AST · строки 70–120

```
72 Вызывает Super::Serialize(Ar)
74 Вызывает Ar.UsingCustomVersion(FAnimPhysObjectVersion::GUID)
76 Объявляет — auto GetAlignVector = [](EAxisOption::Type AxisOption, const FVector& CustomAxis) -> FVector { switch (AxisOption) { case EAxisOption::X: return FTransform::Identity.GetUnitAxis(EAxis::X); case EAxisOption::X_Neg: return -FTransform::Identity.GetUnitAxis(EAxis::X); case EAxisOption::Y: return FTransform::Identity.GetUnitAxis(EAxis::Y); case EAxisOption::Y_Neg: return -FTransform::Identity.GetUnitAxis(EAxis::Y); case EAxisOption::Z: return FTransform::Identity.GetUnitAxis(EAxis::Z); case EAxisOption::Z_Neg: return -FTransform::Identity.GetUnitAxis(EAxis::Z); case EAxisOption::Custom: return CustomAxis; } return FVector(1.f, 0.f, 0.f); };
99 Если (Ar.CustomVer(FAnimPhysObjectVersion::GUID)< FAnimPhysObjectVersion::ConvertAnimNodeLookAtAxis)
101   Записывает в Node.LookAt_Axis значение FAxis(GetAlignVector(Node.LookAtAxis_DEPRECATED, Node.CustomLookAtAxis_DEPRECATED))
102   Записывает в Node.LookUp_Axis значение FAxis(GetAlignVector(Node.LookUpAxis_DEPRECATED, Node.CustomLookUpAxis_DEPRECATED))
103   Если (Node.LookAtBone_DEPRECATED.BoneName != NAME_None || Node.LookAtSocket_DEPRECATED != NAME_None)
105     Записывает в Node.LookAtLocation значение FVector::ZeroVector
108 Если (Ar.CustomVer(FAnimPhysObjectVersion::GUID) < FAnimPhysObjectVersion::CreateTargetReference)
110   Если (Node.LookAtSocket_DEPRECATED != NAME_None)
112     Записывает в Node.LookAtTarget.bUseSocket значение true
113     Записывает в Node.LookAtTarget.SocketReference.SocketName значение Node.LookAtSocket_DEPRECATED
115   Иначе
115     Если (Node.LookAtBone_DEPRECATED.BoneName != NAME_None)
117       Записывает в Node.LookAtTarget.BoneReference.BoneName значение Node.LookAtBone_DEPRECATED.BoneName
```

<a id="sym-997996"></a>

## UAnimGraphNode_LookAt::Serialize::__anon342833620102

Source/Editor/AnimGraph/Private/AnimGraphNode_LookAt.cpp, строка 77 · function

```
FVector UAnimGraphNode_LookAt::Serialize::__anon342833620102(EAxisOption::Type AxisOption, const FVector& CustomAxis)
```

Лямбда AST · строки 77–97

```
76 Захват лямбды — []
78 Выбор ветви — switch (AxisOption)
80   Ветка EAxisOption::X
81     Возвращает FTransform::Identity.GetUnitAxis(EAxis::X)
82   Ветка EAxisOption::X_Neg
83     Возвращает -FTransform::Identity.GetUnitAxis(EAxis::X)
84   Ветка EAxisOption::Y
85     Возвращает FTransform::Identity.GetUnitAxis(EAxis::Y)
86   Ветка EAxisOption::Y_Neg
87     Возвращает -FTransform::Identity.GetUnitAxis(EAxis::Y)
88   Ветка EAxisOption::Z
89     Возвращает FTransform::Identity.GetUnitAxis(EAxis::Z)
90   Ветка EAxisOption::Z_Neg
91     Возвращает -FTransform::Identity.GetUnitAxis(EAxis::Z)
92   Ветка EAxisOption::Custom
93     Возвращает CustomAxis
96 Возвращает FVector(1.f, 0.f, 0.f)
```

<a id="sym-997997"></a>

## UAnimGraphNode_LookAt::GetOnScreenDebugInfo

Source/Editor/AnimGraph/Private/AnimGraphNode_LookAt.cpp, строка 122 · function

```
void UAnimGraphNode_LookAt::GetOnScreenDebugInfo(TArray<FText> & DebugInfo,FAnimNode_Base * RuntimeAnimNode,USkeletalMeshComponent * PreviewSkelMeshComp) const
```

AST · строки 122–140

```
124 Если (RuntimeAnimNode)
126   Объявляет — const FAnimNode_LookAt* LookatRuntimeNode = static_cast<FAnimNode_LookAt*>(RuntimeAnimNode);
127   Вызывает DebugInfo.Add(FText::Format(LOCTEXT("DebugOnScreenBoneName", "Anim Look At (Source:{0})"), FText::FromName(LookatRuntimeNode->BoneToModify.BoneName)))
129   Если (LookatRuntimeNode->LookAtTarget.HasValidSetup())
131     Вызывает DebugInfo.Add(FText::Format(LOCTEXT("DebugOnScreenLookAtTarget", "	Look At Target (Target:{0})"), FText::FromName(LookatRuntimeNode->LookAtTarget.GetTargetSetup())))
133   Иначе
135     Вызывает DebugInfo.Add(FText::Format(LOCTEXT("DebugOnScreenLookAtLocation", "	LookAtLocation: {0}"), FText::FromString(LookatRuntimeNode->LookAtLocation.ToString())))
138   Вызывает DebugInfo.Add(FText::Format(LOCTEXT("DebugOnScreenTargetLocation", "	TargetLocation: {0}"), FText::FromString(LookatRuntimeNode->GetCachedTargetLocation().ToString())))
```

<a id="sym-997998"></a>

## UAnimGraphNode_LookAt::GetEditorMode

Source/Editor/AnimGraph/Private/AnimGraphNode_LookAt.cpp, строка 142 · function

```
FEditorModeID UAnimGraphNode_LookAt::GetEditorMode() const
```

AST · строки 142–145

```
144 Возвращает AnimNodeEditModes::LookAt
```

<a id="sym-997999"></a>

## UAnimGraphNode_LookAt::CopyNodeDataToPreviewNode

Source/Editor/AnimGraph/Private/AnimGraphNode_LookAt.cpp, строка 147 · function

```
void UAnimGraphNode_LookAt::CopyNodeDataToPreviewNode(FAnimNode_Base * InPreviewNode)
```

AST · строки 147–153

```
149 Объявляет — FAnimNode_LookAt* LookAt = static_cast<FAnimNode_LookAt*>(InPreviewNode);
152 Записывает в LookAt->LookAtLocation значение Node.LookAtLocation
```

<a id="sym-998000"></a>

## UAnimGraphNode_LookAt::CopyPinDefaultsToNodeData

Source/Editor/AnimGraph/Private/AnimGraphNode_LookAt.cpp, строка 155 · function

```
void UAnimGraphNode_LookAt::CopyPinDefaultsToNodeData(UEdGraphPin * InPin)
```

AST · строки 155–161

```
157 Если (InPin->GetName() == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_LookAt, LookAtLocation))
159   Вызывает GetDefaultValue(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_LookAt, LookAtLocation), Node.LookAtLocation)
```

