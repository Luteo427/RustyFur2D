# Записи 58001–59000

[По модулям](README.md) · [Предыдущий том](symbols-0058.md) · [Следующий том](symbols-0060.md)

<a id="sym-58001"></a>

## UOptimusComponentSource::GetAllSources

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusComponentSource.cpp, строка 18 · function

```
TArray<const UOptimusComponentSource * > UOptimusComponentSource::GetAllSources()
```

AST · строки 18–37

```
20 Объявляет — TArray<const UOptimusComponentSource*> ComponentSources;
22 Цикл — for (TObjectIterator<UClass> It; It; ++It)
24   Объявляет — const UClass* Class = *It;
26   Если (!Class->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_Hidden) && Class->IsChildOf(StaticClass()) && Class->GetPackage() != GetTransientPackage())
30     Если (const UOptimusComponentSource* ComponentSource = Cast<const UOptimusComponentSource>(Class->GetDefaultObject()))
32       Вызывает ComponentSources.Add(ComponentSource)
36 Возвращает ComponentSources
```

<a id="sym-58002"></a>

## UOptimusComponentSource::GetAllExecutionDomains

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusComponentSource.cpp, строка 39 · function

```
TSet<FName> UOptimusComponentSource::GetAllExecutionDomains()
```

AST · строки 39–49

```
41 Объявляет — TSet<FName> Domains;
43 Перебор — for (const UOptimusComponentSource* Source : GetAllSources())
45   Вызывает Domains.Append(Source->GetExecutionDomains())
48 Возвращает Domains
```

<a id="sym-58003"></a>

## UOptimusComponentSource::GetSourceFromDataInterface

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusComponentSource.cpp, строка 51 · function

```
const UOptimusComponentSource * UOptimusComponentSource::GetSourceFromDataInterface(const UOptimusComputeDataInterface * InDataInterface)
```

AST · строки 51–65

```
56 Перебор — for (const UOptimusComponentSource* ComponentSource: GetAllSources())
58   Если (ComponentSource->GetComponentClass() == InDataInterface->GetRequiredComponentClass())
60     Возвращает ComponentSource
64 Возвращает nullptr
```

<a id="sym-58004"></a>

## UOptimusComponentSourceBinding::GetPrimaryBindingName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusComponentSource.cpp, строка 70 · function

```
FName UOptimusComponentSourceBinding::GetPrimaryBindingName()
```

AST · строки 70–73

```
72 Возвращает PrimaryBindingName
```

<a id="sym-58005"></a>

## UOptimusComponentSourceBinding::GetOwningDeformer

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusComponentSource.cpp, строка 75 · function

```
UOptimusDeformer * UOptimusComponentSourceBinding::GetOwningDeformer() const
```

AST · строки 75–79

```
77 Объявляет — const UOptimusComponentSourceBindingContainer* Container = CastChecked<UOptimusComponentSourceBindingContainer>(GetOuter());
78 Возвращает Container ? CastChecked<UOptimusDeformer>(Container->GetOuter()) : nullptr
```

<a id="sym-58006"></a>

## UOptimusComponentSourceBinding::GetIndex

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusComponentSource.cpp, строка 81 · function

```
int32 UOptimusComponentSourceBinding::GetIndex() const
```

AST · строки 81–85

```
83 Объявляет — const UOptimusComponentSourceBindingContainer* Container = CastChecked<UOptimusComponentSourceBindingContainer>(GetOuter());
84 Возвращает Container->Bindings.IndexOfByKey(this)
```

<a id="sym-58007"></a>

## UOptimusComponentSourceBinding::GetComponentSource

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusComponentSource.cpp, строка 87 · function

```
const UOptimusComponentSource * UOptimusComponentSourceBinding::GetComponentSource() const
```

AST · строки 87–95

```
89 Если (ComponentType)
91   Возвращает ComponentType->GetDefaultObject<UOptimusComponentSource>()
94 Возвращает nullptr
```

<a id="sym-58008"></a>

## UOptimusComponentSourceBinding::PostEditChangeProperty

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusComponentSource.cpp, строка 98 · function

```
void UOptimusComponentSourceBinding::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 98–131

```
100 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
102 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
104 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UOptimusComponentSourceBinding, BindingName))
106   Объявляет — UOptimusDeformer *Deformer = GetOwningDeformer();
107   Если (ensure(Deformer))
113     Записывает в BindingName значение Optimus::GetUniqueNameForScope(GetOuter(), BindingName)
114     Вызывает Rename(*BindingName.ToString(), nullptr)
116     Объявляет — constexpr bool bForceChange = true;
117     Вызывает Deformer->RenameComponentBinding(this, BindingName, bForceChange)
120 Иначе
120   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UOptimusComponentSourceBinding, ComponentType))
122     Объявляет — UOptimusDeformer *Deformer = GetOwningDeformer();
123     Если (ensure(Deformer))
127       Объявляет — constexpr bool bForceChange = true;
128       Вызывает Deformer->SetComponentBindingSource(this, ComponentType->GetDefaultObject<UOptimusComponentSource>(), bForceChange)
```

<a id="sym-58009"></a>

## UOptimusComponentSourceBinding::PreEditUndo

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusComponentSource.cpp, строка 133 · function

```
void UOptimusComponentSourceBinding::PreEditUndo()
```

AST · строки 133–138

```
135 Вызывает Super::PreEditUndo()
137 Записывает в BindingNameForUndo значение BindingName
```

<a id="sym-58010"></a>

## UOptimusComponentSourceBinding::PostEditUndo

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusComponentSource.cpp, строка 140 · function

```
void UOptimusComponentSourceBinding::PostEditUndo()
```

AST · строки 140–149

```
142 Вызывает Super::PostEditUndo()
144 Если (BindingNameForUndo != BindingName)
146   Объявляет — const UOptimusDeformer *Deformer = GetOwningDeformer();
147   Вызывает Deformer->Notify(EOptimusGlobalNotifyType::ComponentBindingRenamed, this)
```

<a id="sym-58011"></a>

## UOptimusComputeDataInterface::ExportState

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusComputeDataInterface.cpp, строка 20 · function

```
void UOptimusComputeDataInterface::ExportState(FArchive & Ar)
```

AST · строки 20–28

```
24 Объявляет — FObjectAndNameAsStringProxyArchive NodeProxyArchive( Ar, /* bInLoadIfFindFails=*/ false);
27 Вызывает SerializeScriptProperties(NodeProxyArchive)
```

<a id="sym-58012"></a>

## UOptimusComputeDataInterface::ImportState

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusComputeDataInterface.cpp, строка 30 · function

```
void UOptimusComputeDataInterface::ImportState(FArchive & Ar)
```

AST · строки 30–36

```
32 Объявляет — FObjectAndNameAsStringProxyArchive NodeProxyArchive( Ar, /* bInLoadIfFindFails=*/false);
35 Вызывает SerializeScriptProperties(NodeProxyArchive)
```

<a id="sym-58013"></a>

## UOptimusComputeDataInterface::GetUniqueNestedContexts

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusComputeDataInterface.cpp, строка 38 · function

```
TSet<TArray<FName>> UOptimusComputeDataInterface::GetUniqueNestedContexts() const
```

AST · строки 38–55

```
40 Объявляет — TSet<TArray<FName>> UniqueContextNames;
41 Перебор — for (const FOptimusCDIPinDefinition& PinDef: GetPinDefinitions())
43   Если (!PinDef.DataDimensions.IsEmpty())
45     Объявляет — TArray<FName> ContextNames;
46     Перебор — for (const FOptimusCDIPinDefinition::FDimensionInfo& ContextInfo: PinDef.DataDimensions)
48       Вызывает ContextNames.Add(ContextInfo.ContextName)
50     Вызывает UniqueContextNames.Add(ContextNames)
54 Возвращает UniqueContextNames
```

<a id="sym-58014"></a>

## UOptimusComputeDataInterface::GetAllComputeDataInterfaceClasses

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusComputeDataInterface.cpp, строка 58 · function

```
TArray<TSubclassOf<UOptimusComputeDataInterface>> UOptimusComputeDataInterface::GetAllComputeDataInterfaceClasses()
```

AST · строки 58–76

```
60 Объявляет — TArray<TSubclassOf<UOptimusComputeDataInterface>> DataInterfaceClasses;
62 Цикл — for (TObjectIterator<UClass> It; It; ++It)
64   Объявляет — UClass* Class = *It;
65   Если (!Class->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_Hidden) && Class->IsChildOf(StaticClass()))
68     Объявляет — UOptimusComputeDataInterface* DataInterface = Cast<UOptimusComputeDataInterface>(Class->GetDefaultObject());
69     Если (DataInterface && DataInterface->IsVisible())
71       Вызывает DataInterfaceClasses.Add(TSubclassOf<UOptimusComputeDataInterface>(Class))
75 Возвращает DataInterfaceClasses
```

<a id="sym-58015"></a>

## UOptimusComputeDataInterface::GetUniqueDomainDimensions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusComputeDataInterface.cpp, строка 79 · function

```
TSet<TArray<FName>> UOptimusComputeDataInterface::GetUniqueDomainDimensions()
```

AST · строки 79–91

```
81 Объявляет — TSet<TArray<FName>> UniqueNestedContextNames;
82 Перебор — for (const TSubclassOf<UOptimusComputeDataInterface>& DataInterfaceClass: GetAllComputeDataInterfaceClasses())
84   Объявляет — UOptimusComputeDataInterface* DataInterface = Cast<UOptimusComputeDataInterface>(DataInterfaceClass->GetDefaultObject());
85   Если (DataInterface)
87     Вызывает UniqueNestedContextNames.Append(DataInterface->GetUniqueNestedContexts())
90 Возвращает UniqueNestedContextNames
```

<a id="sym-58016"></a>

## UOptimusComputeDataInterface::RegisterAllTypes

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusComputeDataInterface.cpp, строка 93 · function

```
void UOptimusComputeDataInterface::RegisterAllTypes()
```

AST · строки 93–103

```
95 Перебор — for (const TSubclassOf<UOptimusComputeDataInterface>& DataInterfaceClass : GetAllComputeDataInterfaceClasses())
97   Объявляет — UOptimusComputeDataInterface* DataInterface = Cast<UOptimusComputeDataInterface>(DataInterfaceClass->GetDefaultObject());
98   Если (DataInterface != nullptr)
100     Вызывает DataInterface->RegisterTypes()
```

<a id="sym-58017"></a>

## UOptimusComputeGraph::Serialize

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusComputeGraph.cpp, строка 27 · function

```
void UOptimusComputeGraph::Serialize(FArchive & Ar)
```

AST · строки 27–31

```
29 Вызывает Super::Serialize(Ar)
30 Вызывает Ar.UsingCustomVersion(FOptimusObjectVersion::GUID)
```

<a id="sym-58018"></a>

## UOptimusComputeGraph::PostLoad

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusComputeGraph.cpp, строка 33 · function

```
void UOptimusComputeGraph::PostLoad()
```

AST · строки 33–43

```
35 Вызывает Super::PostLoad()
37 Если (GetLinkerCustomVersion(FOptimusObjectVersion::GUID) < FOptimusObjectVersion::AddBindingsToGraph)
40   Вызывает Bindings.Add(UMeshComponent::StaticClass())
41   Вызывает DataInterfaceToBinding.AddZeroed(DataInterfaces.Num())
```

<a id="sym-58019"></a>

## ProcessCompilationMessage

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusComputeGraph.cpp, строка 45 · function

```
EOptimusDiagnosticLevel ProcessCompilationMessage(UOptimusDeformer * InOwner,UOptimusNode const * InKernelNode,FString const & InKernelFriendlyName,FComputeKernelCompileMessage const & InMessage)
```

AST · строки 45–110

```
47 Объявляет — FOptimusCompilerDiagnostic Diagnostic;
49 Если (InMessage.Type == FComputeKernelCompileMessage::EMessageType::Error)
51   Записывает в Diagnostic.Level значение EOptimusDiagnosticLevel::Error
53 Иначе
53   Если (InMessage.Type == FComputeKernelCompileMessage::EMessageType::Warning)
55     Записывает в Diagnostic.Level значение EOptimusDiagnosticLevel::Warning
57   Иначе
57     Если (InMessage.Type == FComputeKernelCompileMessage::EMessageType::Info)
59       Записывает в Diagnostic.Level значение EOptimusDiagnosticLevel::Info
62 Записывает в Diagnostic.Line значение InMessage.Line
63 Записывает в Diagnostic.ColumnStart значение InMessage.ColumnStart
64 Записывает в Diagnostic.ColumnEnd значение InMessage.ColumnEnd
67 Объявляет — FString Path = InMessage.VirtualFilePath;
68 Если (Optimus::ConvertShaderFilePathToObjectPath(Path))
70   Записывает в Diagnostic.Object значение StaticFindObject(nullptr, nullptr, *Path, EFindObjectFlags::ExactClass)
71   Если (UObject const* ObjectPtr = Diagnostic.Object.Get())
74     Записывает в Path значение (ObjectPtr == InKernelNode) ? InKernelFriendlyName : ObjectPtr->GetName()
79 Если (!InMessage.RealFilePath.IsEmpty())
81   Записывает в Diagnostic.AbsoluteFilePath значение IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*InMessage.RealFilePath)
84 Объявляет — FString Message;
85 Если (!Path.IsEmpty())
87   Записывает в Message значение Path
88   Если (InMessage.Line != -1)
90     Если (InMessage.ColumnStart == InMessage.ColumnEnd)
92       Обновляет Message операцией += с FString::Printf(TEXT(" (%d,%d)"), InMessage.Line, InMessage.ColumnStart)
94     Иначе
96       Обновляет Message операцией += с FString::Printf(TEXT(" (%d,%d-%d)"), InMessage.Line, InMessage.ColumnStart, InMessage.ColumnEnd)
99   Обновляет Message операцией += с TEXT(": ")
101 Обновляет Message операцией += с InMessage.Text
102 Записывает в Diagnostic.Message значение FText::FromString(Message)
104 Если (InOwner)
106   Вызывает InOwner->GetCompileMessageDelegate().Broadcast(Diagnostic)
109 Возвращает Diagnostic.Level
```

<a id="sym-58020"></a>

## UOptimusComputeGraph::OnKernelCompilationComplete

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusComputeGraph.cpp, строка 112 · function

```
void UOptimusComputeGraph::OnKernelCompilationComplete(int32 InKernelIndex,FComputeKernelCompileResults const & InCompileResults)
```

AST · строки 112–137

```
115 Если (KernelToNode.IsValidIndex(InKernelIndex))
117   Объявляет — UOptimusDeformer* Owner = Cast<UOptimusDeformer>(GetOuter());
120   Если (UOptimusNode* Node = const_cast<UOptimusNode*>(KernelToNode[InKernelIndex].LoadSynchronous()))
122     Объявляет — FString FriendlyName = Owner->GetName() / GetFName().GetPlainNameString() / Node->GetDisplayName().ToString();
123     Объявляет — EOptimusDiagnosticLevel DiagnosticLevel = EOptimusDiagnosticLevel::None;
125     Перебор — for (FComputeKernelCompileMessage const& CompileOutputMessage : InCompileResults.Messages)
127       Объявляет — EOptimusDiagnosticLevel MessageDiagnosticLevel = ProcessCompilationMessage(Owner, Node, FriendlyName, CompileOutputMessage);
128       Если (MessageDiagnosticLevel > DiagnosticLevel)
130         Записывает в DiagnosticLevel значение MessageDiagnosticLevel
134     Вызывает Node->SetDiagnosticLevel(DiagnosticLevel)
```

<a id="sym-58021"></a>

## UOptimusComputeGraph::GetOutputBuffers

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusComputeGraph.cpp, строка 139 · function

```
EMeshDeformerOutputBuffer UOptimusComputeGraph::GetOutputBuffers() const
```

AST · строки 139–156

```
141 Объявляет — EMeshDeformerOutputBuffer Result = EMeshDeformerOutputBuffer::None;
143 Перебор — for (const FComputeGraphEdge& GraphEdge : GraphEdges)
145   Если (!GraphEdge.bKernelInput)
147     Объявляет — const UComputeDataInterface* DataInterface = DataInterfaces[GraphEdge.DataInterfaceIndex];
148     Если (const IOptimusOutputBufferWriter* BufferOverrider = Cast<const IOptimusOutputBufferWriter>(DataInterface))
150       Обновляет Result операцией |= с BufferOverrider->GetOutputBuffer(GraphEdge.DataInterfaceBindingIndex)
155 Возвращает Result
```

<a id="sym-58022"></a>

## UOptimusComputeGraph::GetGraphDataInterfaceForPostLoadFixUp

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusComputeGraph.cpp, строка 158 · function

```
UOptimusGraphDataInterface * UOptimusComputeGraph::GetGraphDataInterfaceForPostLoadFixUp()
```

AST · строки 158–169

```
160 Перебор — for (UComputeDataInterface* DataInterface : DataInterfaces)
162   Если (UOptimusGraphDataInterface* GraphDataInterface = Cast<UOptimusGraphDataInterface>(DataInterface))
165     Возвращает GraphDataInterface
168 Возвращает nullptr
```

<a id="sym-58023"></a>

## UOptimusComputeGraph::HasHalfEdgeDataInterface

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusComputeGraph.cpp, строка 171 · function

```
bool UOptimusComputeGraph::HasHalfEdgeDataInterface() const
```

AST · строки 171–182

```
173 Перебор — for (UComputeDataInterface* DataInterface : DataInterfaces)
175   Если (DataInterface->IsA<UOptimusHalfEdgeDataInterface>())
177     Возвращает true
181 Возвращает false
```

<a id="sym-58024"></a>

## UOptimusComputeGraph::Serialize

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusComputeGraph.h, строка 23 · prototype

```
void UOptimusComputeGraph::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0059.md#sym-58017)

Комментарий исходника

```
UObject overrides
```

<a id="sym-58025"></a>

## UOptimusComputeGraph::PostLoad

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusComputeGraph.h, строка 24 · prototype

```
void UOptimusComputeGraph::PostLoad()
```

[Разбор связанной реализации](symbols-0059.md#sym-58018)

<a id="sym-58026"></a>

## UOptimusComputeGraph::OnKernelCompilationComplete

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusComputeGraph.h, строка 27 · prototype

```
void UOptimusComputeGraph::OnKernelCompilationComplete(int32 InKernelIndex,FComputeKernelCompileResults const & InCompileResults)
```

[Разбор связанной реализации](symbols-0059.md#sym-58020)

Комментарий исходника

```
UComputeGraph overrides
```

<a id="sym-58027"></a>

## UOptimusComputeGraph::GetOutputBuffers

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusComputeGraph.h, строка 29 · prototype

```
EMeshDeformerOutputBuffer UOptimusComputeGraph::GetOutputBuffers() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58021)

<a id="sym-58028"></a>

## UOptimusComputeGraph::GetGraphDataInterfaceForPostLoadFixUp

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusComputeGraph.h, строка 35 · prototype

```
UOptimusGraphDataInterface * UOptimusComputeGraph::GetGraphDataInterfaceForPostLoadFixUp()
```

[Разбор связанной реализации](symbols-0059.md#sym-58022)

<a id="sym-58029"></a>

## UOptimusComputeGraph::HasHalfEdgeDataInterface

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusComputeGraph.h, строка 36 · prototype

```
bool UOptimusComputeGraph::HasHalfEdgeDataInterface() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58023)

<a id="sym-58030"></a>

## FOptimusConstantIdentifier::FOptimusConstantIdentifier

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusConstant.cpp, строка 10 · function

```
FOptimusConstantIdentifier::FOptimusConstantIdentifier(const UOptimusNode * InNode,const FName & InGroupName,const FName & InConstantName)
```

AST · строки 10–15

```
12 Записывает в NodePath значение *InNode->GetNodePath()
13 Записывает в GroupName значение InGroupName
14 Записывает в ConstantName значение InConstantName
```

<a id="sym-58031"></a>

## FOptimusKernelConstantContainer::AddToKernelContainer

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusConstant.cpp, строка 17 · function

```
void FOptimusKernelConstantContainer::AddToKernelContainer(const FOptimusConstant & InConstant)
```

AST · строки 17–26

```
19 Объявляет — TArray<FOptimusConstant>& Constants = InConstant.Type == EOptimusConstantType::Input ? InputConstants :OutputConstants;
23 Вызывает Constants.Add(InConstant)
25 Записывает в GroupNameToBindingIndex.FindOrAdd(InConstant.Identifier.GroupName) значение InConstant.ComponentBindingIndex
```

<a id="sym-58032"></a>

## FOptimusConstantContainer::AddContainerForKernel

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusConstant.cpp, строка 28 · function

```
FOptimusKernelConstantContainer & FOptimusConstantContainer::AddContainerForKernel()
```

Возвращает результат KernelContainers.AddDefaulted_GetRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 28–31

```
30 Возвращает KernelContainers.AddDefaulted_GetRef()
```

<a id="sym-58033"></a>

## FOptimusConstantContainer::Reset

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusConstant.cpp, строка 35 · function

```
void FOptimusConstantContainer::Reset()
```

Передаёт управление KernelContainers.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает KernelContainers.Reset()
```

<a id="sym-58034"></a>

## FOptimusConstantContainerInstance::Initialize

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusConstant.cpp, строка 41 · function

```
bool FOptimusConstantContainerInstance::Initialize(const FOptimusConstantContainer & InContainer,const TMap<int32,TMap<FName,TArray<float>>> & InBindingIndexToConstantValues)
```

AST · строки 41–158

```
44 Цикл — for (int32 KernelIndex = 0; KernelIndex < InContainer.KernelContainers.Num(); KernelIndex++)
46   Объявляет — const FOptimusKernelConstantContainer& KernelContainer = InContainer.KernelContainers[KernelIndex];
49   Перебор — for (const FOptimusConstant& InputConstant : KernelContainer.InputConstants)
52     Если (InputConstant.Definition.ReferencedConstant.IsValid())
54       Записывает в ConstantToValuePerInvocation.Add(InputConstant.Identifier) значение GetConstantValuePerInvocation(InputConstant.Definition.ReferencedConstant)
55       Переходит к следующей итерации — continue;
59     Если (ensure(!InputConstant.Definition.Expression.IsEmpty()))
61       Объявляет — TMap<FName, float> ValuePerDependentConstant;
62       Объявляет — TMap<FName, TArray<float>> ValuePerInvocationPerDependentConstant;
64       Если (!EvaluateAndSaveResult( InputConstant.Identifier, InputConstant.Definition.Expression, InBindingIndexToConstantValues[InputConstant.ComponentBindingIndex] ))
70         Возвращает false
78   Объявляет — TMap<FName, TArray<float>> BindingConstantsForOutput;
80   Перебор — for (const TPair<FName, int32>& Group : KernelContainer.GroupNameToBindingIndex)
82     Объявляет — const FName& GroupName = Group.Key;
83     Объявляет — const int32 GroupBinding = Group.Value;
85     Объявляет — const TMap<FName, TArray<float>>& BindingConstantValues = InBindingIndexToConstantValues[GroupBinding];
87     Перебор — for (const TPair<FName, TArray<float>>& BindingConstantValue : BindingConstantValues)
89       Объявляет — const FName& ConstantName = BindingConstantValue.Key;
91       Если (GroupName == NAME_None)
93         Вызывает BindingConstantsForOutput.Add(BindingConstantValue)
95       Иначе
97         Объявляет — FName LocalConstantName = *(GroupName.ToString() + TEXT(".") + ConstantName.ToString());
99         Объявляет — float Sum = 0;
100         Перебор — for ( const float& Value : BindingConstantValue.Value)
102           Обновляет Sum операцией += с Value
105         Записывает в BindingConstantsForOutput.Add(LocalConstantName) значение {Sum}
110   Перебор — for (const FOptimusConstant& OutputConstant : KernelContainer.OutputConstants)
113     Если (OutputConstant.Definition.ReferencedConstant.IsValid())
115       Записывает в ConstantToValuePerInvocation.Add(OutputConstant.Identifier) значение GetConstantValuePerInvocation(OutputConstant.Definition.ReferencedConstant)
116       Переходит к следующей итерации — continue;
120     Если (ensure(!OutputConstant.Definition.Expression.IsEmpty()))
122       Объявляет — TMap<FName, TArray<float>> ValuePerInvocationPerDependentConstant = BindingConstantsForOutput;
124       Перебор — for (const FOptimusConstant& InputConstant : KernelContainer.InputConstants)
126         Объявляет — const TArray<float>& InputValuePerInvocation = GetConstantValuePerInvocation(InputConstant.Identifier);
127         Объявляет — FName InputConstantLocalName = InputConstant.Identifier.GetLocalConstantName();
129         Если (InputConstant.Identifier.GroupName == OutputConstant.Identifier.GroupName)
131           Записывает в ValuePerInvocationPerDependentConstant.Add(InputConstantLocalName) значение InputValuePerInvocation
133         Иначе
135           Объявляет — float Sum = 0;
136           Перебор — for (const float& Value : InputValuePerInvocation)
138             Обновляет Sum операцией += с Value
141           Записывает в ValuePerInvocationPerDependentConstant.Add(InputConstantLocalName) значение {Sum}
145       Если (!EvaluateAndSaveResult( OutputConstant.Identifier, OutputConstant.Definition.Expression, ValuePerInvocationPerDependentConstant ))
151         Возвращает false
157 Возвращает true
```

<a id="sym-58035"></a>

## FOptimusConstantContainerInstance::GetConstantValuePerInvocation

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusConstant.cpp, строка 160 · function

```
TArray<float> FOptimusConstantContainerInstance::GetConstantValuePerInvocation(const FOptimusConstantIdentifier & InIdentifier) const
```

AST · строки 160–168

```
162 Если (const TArray<float>* Values = ConstantToValuePerInvocation.Find(InIdentifier))
164   Возвращает *Values
167 Возвращает {}
```

<a id="sym-58036"></a>

## FOptimusConstantContainerInstance::EvaluateAndSaveResult

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusConstant.cpp, строка 170 · function

```
bool FOptimusConstantContainerInstance::EvaluateAndSaveResult(const FOptimusConstantIdentifier InIdentifier,const FString & InExpression,const TMap<FName,TArray<float>> & InDependentConstants)
```

AST · строки 170–251

```
173 Объявляет — TMap<FName, float> DependentConstantToValue;
175 Объявляет — int32 NumInvocations = 1;
176 Перебор — for (const TPair<FName, TArray<float>>& DependentConstant : InDependentConstants)
178   Вызывает DependentConstantToValue.Add(DependentConstant.Key, 0)
180   Вызывает check(DependentConstant.Value.Num() != 0)
182   Если (DependentConstant.Value.Num() > 1)
184     Если (NumInvocations == 1)
186       Записывает в NumInvocations значение DependentConstant.Value.Num()
188     Иначе
188       Если (!ensure(NumInvocations == DependentConstant.Value.Num()))
190         Возвращает false
195 Объявляет — using namespace Optimus::Expression;
197 Объявляет — FEngine Engine;
198 Объявляет — TVariant<FExpressionObject, FParseError> ParseResult = Engine.Parse(InExpression, [DependentConstantToValue](FName InName)->TOptional<float> { if (const float* Value = DependentConstantToValue.Find(InName)) { return *Value; }; return {}; });
208 Если (ParseResult.IsType<FParseError>())
210   Возвращает false
213 Объявляет — TArray<float> ValuePerInvocation;
214 Вызывает ValuePerInvocation.Reset(NumInvocations)
216 Цикл — for (int32 Index = 0; Index < NumInvocations; Index++)
218   Перебор — for (TPair<FName, float>& DependentConstant: DependentConstantToValue)
220     Объявляет — const FName ConstantName = DependentConstant.Key;
221     Объявляет — float& Value = DependentConstant.Value;
223     Объявляет — const TArray<float>& Values = InDependentConstants[ConstantName];
224     Если (ensure(Values.Num() >= 1))
226       Записывает в Value значение Values.IsValidIndex(Index) ? Values[Index] : Values[0]
228     Иначе
230       Возвращает false
234   Объявляет — const float Result = Engine.Execute(ParseResult.Get<FExpressionObject>(), [DependentConstantToValue](FName InName)->TOptional<float> { if (const float* Value = DependentConstantToValue.Find(InName)) { return *Value; }; return {}; });
245   Вызывает ValuePerInvocation.Add(Result)
248 Записывает в ConstantToValuePerInvocation.Add(InIdentifier) значение ValuePerInvocation
250 Возвращает true
```

<a id="sym-58037"></a>

## FOptimusConstantContainerInstance::EvaluateAndSaveResult::__anon64cd60790102

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusConstant.cpp, строка 199 · function

```
TOptional<float> FOptimusConstantContainerInstance::EvaluateAndSaveResult::__anon64cd60790102(FName InName)
```

Лямбда AST · строки 199–206

```
198 Захват лямбды — [DependentConstantToValue]
200 Если (const float* Value = DependentConstantToValue.Find(InName))
202   Возвращает *Value
203 Операция — ;
205 Возвращает {}
```

<a id="sym-58038"></a>

## FOptimusConstantContainerInstance::EvaluateAndSaveResult::__anon64cd60790202

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusConstant.cpp, строка 236 · function

```
TOptional<float> FOptimusConstantContainerInstance::EvaluateAndSaveResult::__anon64cd60790202(FName InName)
```

Лямбда AST · строки 236–243

```
235 Захват лямбды — [DependentConstantToValue]
237 Если (const float* Value = DependentConstantToValue.Find(InName))
239   Возвращает *Value
240 Операция — ;
242 Возвращает {}
```

<a id="sym-58039"></a>

## FOptimusCoreModule::StartupModule

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusCoreModule.cpp, строка 24 · function

```
void FOptimusCoreModule::StartupModule()
```

AST · строки 24–41

```
26 Объявляет — FString PluginShaderDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("DeformerGraph"))->GetBaseDir(), TEXT("Shaders"));
27 Вызывает AddShaderSourceDirectoryMapping(TEXT("/Plugin/Optimus"), PluginShaderDir)
30 Вызывает FOptimusDataTypeRegistry::RegisterBuiltinTypes()
31 Вызывает FOptimusDataTypeRegistry::RegisterEngineCallbacks()
32 Вызывает UOptimusComputeDataInterface::RegisterAllTypes()
34 Объявляет — FRigVMRegistry& RigVMRegistry = FRigVMRegistry::Get();
35 Объявляет — static TPair<UClass*, FRigVMRegistry::ERegisterObjectOperation> const AllowedObjectTypes[] = { { UOptimusDeformer::StaticClass(), FRigVMRegistry::ERegisterObjectOperation::Class }, };
40 Вызывает RigVMRegistry.RegisterObjectTypes(AllowedObjectTypes)
```

<a id="sym-58040"></a>

## FOptimusCoreModule::ShutdownModule

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusCoreModule.cpp, строка 43 · function

```
void FOptimusCoreModule::ShutdownModule()
```

AST · строки 43–48

```
45 Вызывает FOptimusDataTypeRegistry::UnregisterEngineCallbacks()
46 Вызывает FOptimusDataTypeRegistry::UnregisterAllTypes()
```

<a id="sym-58041"></a>

## FOptimusCoreModule::RegisterDataInterfaceClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusCoreModule.cpp, строка 51 · function

```
bool FOptimusCoreModule::RegisterDataInterfaceClass(TSubclassOf<UOptimusComputeDataInterface> InDataInterfaceClass)
```

AST · строки 51–63

```
53 Если (InDataInterfaceClass)
55   Объявляет — UOptimusComputeDataInterface* DataInterface = Cast<UOptimusComputeDataInterface>(InDataInterfaceClass->GetDefaultObject());
56   Если (ensure(DataInterface))
58     Вызывает DataInterface->RegisterTypes()
59     Возвращает true
62 Возвращает false
```

<a id="sym-58042"></a>

## IMPLEMENT_MODULE

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusCoreModule.cpp, строка 66 · prototype

```
IMPLEMENT_MODULE(FOptimusCoreModule,OptimusCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-58043"></a>

## FOptimusCoreModule::StartupModule

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusCoreModule.h, строка 13 · prototype

```
void FOptimusCoreModule::StartupModule()
```

[Разбор связанной реализации](symbols-0059.md#sym-58039)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-58044"></a>

## FOptimusCoreModule::ShutdownModule

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusCoreModule.h, строка 14 · prototype

```
void FOptimusCoreModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0059.md#sym-58040)

<a id="sym-58045"></a>

## FOptimusCoreModule::RegisterDataInterfaceClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusCoreModule.h, строка 18 · prototype

```
bool FOptimusCoreModule::RegisterDataInterfaceClass(TSubclassOf<UOptimusComputeDataInterface> InDataInterfaceClass)
```

[Разбор связанной реализации](symbols-0059.md#sym-58041)

Комментарий исходника

```
IOptimusCoreModule implementation
```

<a id="sym-58046"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusCoreModule.h, строка 22 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogOptimusCore,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-58047"></a>

## Optimus::FormatDimensionNames

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataDomain.cpp, строка 23 · function

```
FString Optimus::FormatDimensionNames(const TArray<FName> & InNames)
```

AST · строки 23–31

```
25 Объявляет — TArray<FString> NameParts;
26 Перебор — for (FName Name: InNames)
28   Вызывает NameParts.Add(Name.ToString())
30 Возвращает FString::Join(NameParts, TEXT(" › "))
```

<a id="sym-58048"></a>

## FOptimusDataDomain::FOptimusDataDomain

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataDomain.cpp, строка 34 · function

```
FOptimusDataDomain::FOptimusDataDomain(const FOptimusExecutionDomain & InExecutionDomain)
```

AST · строки 34–50

```
36 Если (InExecutionDomain.Type == EOptimusExecutionDomainType::DomainName)
38   Записывает в Type значение EOptimusDataDomainType::Dimensional
39   Записывает в DimensionNames значение {InExecutionDomain.Name}
41 Иначе
41   Если (InExecutionDomain.Type == EOptimusExecutionDomainType::Expression)
43     Записывает в Type значение EOptimusDataDomainType::Expression
44     Записывает в Expression значение InExecutionDomain.Expression
46   Иначе
48     Вызывает checkNoEntry()
```

<a id="sym-58049"></a>

## FOptimusDataDomain::ToString

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataDomain.cpp, строка 52 · function

```
FString FOptimusDataDomain::ToString() const
```

AST · строки 52–80

```
54 Выбор ветви — switch(Type)
56   Ветка EOptimusDataDomainType::Dimensional
58     Если (DimensionNames.IsEmpty())
60       Возвращает TEXT("Empty")
62     Иначе
62       Если (DimensionNames.Num() == 1)
64         Объявляет — FString Result;
65         Перебор — for (FName Name: DimensionNames)
67           Обновляет Result операцией += с Name.ToString()
68           Обновляет Result операцией += с TEXT("/")
70         Обновляет Result операцией += с FString::FromInt(Multiplier)
71         Возвращает Result
74     Выходит из ближайшего цикла или switch — break;
75   Ветка EOptimusDataDomainType::Expression
76     Возвращает FString::Printf(TEXT("'%s'"), *Expression)
79 Возвращает {}
```

<a id="sym-58050"></a>

## FOptimusDataDomain::FromString

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataDomain.cpp, строка 83 · function

```
FOptimusDataDomain FOptimusDataDomain::FromString(const FString & InString)
```

AST · строки 83–107

```
87 Объявляет — FString String = InString.TrimStartAndEnd();
88 Если (String.StartsWith(TEXT("'")))
90   Возвращает FOptimusDataDomain(String.Mid(1, String.Len() - 2))
93 Объявляет — TArray<FStringView> Parts;
94 Вызывает UE::String::ParseTokens(InString, TEXT("/"), Parts)
95 Если (Parts.Num() < 2)
97   Возвращает {}
100 Объявляет — const int32 Multiplier = FCString::Atoi(*FString(Parts.Pop()));
101 Объявляет — TArray<FName> Names;
102 Перебор — for (FStringView Part: Parts)
104   Вызывает Names.Add(FName(Part))
106 Возвращает FOptimusDataDomain(Names, Multiplier)
```

<a id="sym-58051"></a>

## FOptimusDataDomain::operator ==

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataDomain.cpp, строка 110 · function

```
bool FOptimusDataDomain::operator ==(const FOptimusDataDomain & InOtherDomain) const
```

AST · строки 110–126

```
112 Если (Type != InOtherDomain.Type)
114   Возвращает false
117 Выбор ветви — switch(Type)
119   Ветка EOptimusDataDomainType::Dimensional
120     Возвращает DimensionNames == InOtherDomain.DimensionNames && Multiplier == InOtherDomain.Multiplier
121   Ветка EOptimusDataDomainType::Expression
122     Возвращает TStringView(Expression).TrimStartAndEnd().Compare(TStringView(InOtherDomain.Expression).TrimStartAndEnd()) == 0
125 Возвращает false
```

<a id="sym-58052"></a>

## FOptimusDataDomain::PostSerialize

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataDomain.cpp, строка 128 · function

```
void FOptimusDataDomain::PostSerialize(const FArchive & Ar)
```

AST · строки 128–135

```
130 Если (Ar.IsLoading() && Ar.CustomVer(FOptimusObjectVersion::GUID) < FOptimusObjectVersion::DataDomainExpansion)
133   Вызывает BackCompFixupLevels()
```

<a id="sym-58053"></a>

## FOptimusDataDomain::BackCompFixupLevels

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataDomain.cpp, строка 138 · function

```
void FOptimusDataDomain::BackCompFixupLevels()
```

AST · строки 138–145

```
140 Если (!LevelNames_DEPRECATED.IsEmpty())
142   Записывает в DimensionNames значение LevelNames_DEPRECATED
143   Вызывает LevelNames_DEPRECATED.Reset()
```

<a id="sym-58054"></a>

## FOptimusDataDomain::AsExpression

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataDomain.cpp, строка 147 · function

```
TOptional<FString> FOptimusDataDomain::AsExpression() const
```

AST · строки 147–175

```
149 Если (IsSingleton())
151   Возвращает {}
154 Если (IsMultiDimensional())
156   Возвращает {}
159 Если (Type == EOptimusDataDomainType::Dimensional)
161   Если (Multiplier > 1)
163     Возвращает FString::Printf(TEXT("%s * %d"), *DimensionNames[0].ToString(), Multiplier)
166   Возвращает DimensionNames[0].ToString()
169 Если (Type == EOptimusDataDomainType::Expression)
171   Возвращает Expression
174 Возвращает {}
```

<a id="sym-58055"></a>

## FOptimusDataDomain::GetUsedConstants

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataDomain.cpp, строка 177 · function

```
TSet<FName> FOptimusDataDomain::GetUsedConstants() const
```

AST · строки 177–194

```
179 Если (ensure(Type == EOptimusDataDomainType::Expression))
181   Объявляет — using namespace Optimus::Expression;
182   Объявляет — FEngine Engine;
183   Объявляет — TVariant<FExpressionObject, FParseError> ParseResult = Engine.Parse(Expression);
185   Если (ParseResult.IsType<FParseError>())
187     Возвращает {}
190   Возвращает ParseResult.Get<FExpressionObject>().GetUsedConstants()
193 Возвращает {}
```

<a id="sym-58056"></a>

## FOptimusDataDomain::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataDomain.cpp, строка 196 · function

```
FString FOptimusDataDomain::GetDisplayName() const
```

AST · строки 196–229

```
198 Выбор ветви — switch(Type)
200   Ветка EOptimusDataDomainType::Dimensional
202     Если (DimensionNames.IsEmpty())
204       Возвращает TEXT("Parameter")
206     Объявляет — TArray<FString> Names;
207     Перебор — for (FName DomainLevelName: DimensionNames)
209       Вызывает Names.Add(DomainLevelName.ToString())
211     Объявляет — FString DomainName = FString::Join(Names, *FString(UTF8TEXT(" › ")));
212     Если (Multiplier > 1)
214       Обновляет DomainName операцией += с FString::Printf(TEXT(" x %d"), Multiplier)
216     Возвращает DomainName
219   Ветка EOptimusDataDomainType::Expression
220     Если (Expression.IsEmpty())
222       Возвращает TEXT("Undefined")
224     Возвращает FString::Printf(TEXT("'%s'"), *Expression.TrimStartAndEnd())
227 Вызывает checkNoEntry()
228 Возвращает TEXT("")
```

<a id="sym-58057"></a>

## FOptimusDataDomain::AreCompatible

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataDomain.cpp, строка 231 · function

```
bool FOptimusDataDomain::AreCompatible(const FOptimusDataDomain & InOutput,const FOptimusDataDomain & InInput,FString * OutReason)
```

AST · строки 231–269

```
234 Если (!InOutput.IsFullyDefined() || !InInput.IsFullyDefined())
236   Если (OutReason)
238     Записывает в *OutReason значение TEXT("One of the pins has undefined datadomain")
240   Возвращает false
245 Если (!InOutput.IsSingleton() && InInput.IsSingleton())
247   Если (OutReason)
249     Записывает в *OutReason значение TEXT("Can't connect a resource output into a value input.")
251   Возвращает false
255 Если (!InOutput.IsSingleton() && !InInput.IsSingleton())
257   Если (InOutput != InInput)
259     Если (OutReason)
261       Записывает в *OutReason значение FString::Printf(TEXT("Can't connect resources with incompatible data domain types (%s vs %s)."), *InOutput.GetDisplayName(), *InInput.GetDisplayName())
264     Возвращает false
268 Возвращает true
```

<a id="sym-58058"></a>

## FOptimusDataTypeRef::FOptimusDataTypeRef

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataType.cpp, строка 12 · function

```
FOptimusDataTypeRef::FOptimusDataTypeRef(FOptimusDataTypeHandle InTypeHandle)
```

Передаёт управление Set с аргументами InTypeHandle. Сам вызов записан как отдельная инструкция.

AST · строки 12–17

```
16 Вызывает Set(InTypeHandle)
```

<a id="sym-58059"></a>

## FOptimusDataTypeRef::Set

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataType.cpp, строка 20 · function

```
void FOptimusDataTypeRef::Set(FOptimusDataTypeHandle InTypeHandle)
```

AST · строки 20–35

```
24 Если (InTypeHandle.IsValid())
26   Записывает в TypeName значение InTypeHandle->TypeName
27   Записывает в TypeObject значение InTypeHandle->TypeObject.Get()
28   Вызывает checkSlow(FOptimusDataTypeRegistry::Get().FindType(TypeName) != nullptr)
30 Иначе
32   Записывает в TypeName значение NAME_None
33   Вызывает TypeObject.Reset()
```

<a id="sym-58060"></a>

## FOptimusDataTypeRef::Resolve

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataType.cpp, строка 38 · function

```
FOptimusDataTypeHandle FOptimusDataTypeRef::Resolve() const
```

AST · строки 38–58

```
40 Объявляет — FOptimusDataTypeRegistry& Registry = FOptimusDataTypeRegistry::Get();
42 Объявляет — FOptimusDataTypeHandle TypeHandle = Registry.FindType(TypeName);
46 Если (!TypeHandle.IsValid())
48   Если (TypeObject.LoadSynchronous())
50     Если (Registry.RegisterStructType(Cast<UScriptStruct>(TypeObject.Get())))
52       Записывает в TypeHandle значение Registry.FindType(TypeName)
57 Возвращает TypeHandle
```

<a id="sym-58061"></a>

## FOptimusDataTypeRef::PostSerialize

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataType.cpp, строка 61 · function

```
void FOptimusDataTypeRef::PostSerialize(const FArchive & Ar)
```

AST · строки 61–72

```
64 Если (Ar.IsLoading())
66   Объявляет — const FOptimusDataTypeHandle TypeHandle = FOptimusDataTypeRegistry::Get().FindType(TypeName);
67   Если (TypeHandle.IsValid())
69     Записывает в TypeObject значение TypeHandle->TypeObject.Get()
```

<a id="sym-58062"></a>

## FOptimusDataType::CreateProperty

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataType.cpp, строка 75 · function

```
FProperty * FOptimusDataType::CreateProperty(UStruct * InScope,FName InName) const
```

AST · строки 75–91

```
80 Объявляет — const FOptimusDataTypeRegistry::PropertyCreateFuncT PropertyCreateFunc = FOptimusDataTypeRegistry::Get().FindPropertyCreateFunc(TypeName);
83 Если (PropertyCreateFunc)
85   Возвращает PropertyCreateFunc(InScope, InName)
87 Иначе
89   Возвращает nullptr
```

<a id="sym-58063"></a>

## FOptimusDataType::ConvertPropertyValueToShader

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataType.cpp, строка 94 · function

```
bool FOptimusDataType::ConvertPropertyValueToShader(TArrayView<const uint8> InValue,FShaderValueContainer & OutConvertedValue) const
```

AST · строки 94–109

```
99 Объявляет — const FOptimusDataTypeRegistry::PropertyValueConvertFuncT PropertyConversionFunc = FOptimusDataTypeRegistry::Get().FindPropertyValueConvertFunc(TypeName);
101 Если (PropertyConversionFunc)
103   Возвращает PropertyConversionFunc(InValue, OutConvertedValue)
105 Иначе
107   Возвращает false
```

<a id="sym-58064"></a>

## FOptimusDataType::MakeShaderValue

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataType.cpp, строка 111 · function

```
FShaderValueContainer FOptimusDataType::MakeShaderValue() const
```

AST · строки 111–114

```
113 Возвращает FShaderValueContainer(ShaderValueSize, GetNumArrays())
```

<a id="sym-58065"></a>

## FOptimusDataType::CanCreateProperty

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataType.cpp, строка 116 · function

```
bool FOptimusDataType::CanCreateProperty() const
```

AST · строки 116–119

```
118 Возвращает static_cast<bool>(FOptimusDataTypeRegistry::Get().FindPropertyCreateFunc(TypeName))
```

<a id="sym-58066"></a>

## FOptimusDataType::GetNumArrays

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataType.cpp, строка 121 · function

```
int32 FOptimusDataType::GetNumArrays() const
```

AST · строки 121–127

```
123 Объявляет — const TArray<FOptimusDataTypeRegistry::FArrayMetadata> ArrayMetadata = FOptimusDataTypeRegistry::Get().FindArrayMetadata(TypeName);
126 Возвращает ArrayMetadata.Num()
```

<a id="sym-58067"></a>

## FOptimusDataType::GetArrayShaderValueOffset

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataType.cpp, строка 129 · function

```
int32 FOptimusDataType::GetArrayShaderValueOffset(int32 InArrayIndex) const
```

AST · строки 129–140

```
131 Объявляет — const TArray<FOptimusDataTypeRegistry::FArrayMetadata> ArrayMetadata = FOptimusDataTypeRegistry::Get().FindArrayMetadata(TypeName);
134 Если (ensure(ArrayMetadata.IsValidIndex(InArrayIndex)))
136   Возвращает ArrayMetadata[InArrayIndex].ShaderValueOffset
139 Возвращает INDEX_NONE
```

<a id="sym-58068"></a>

## FOptimusDataType::GetArrayElementShaderValueSize

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataType.cpp, строка 142 · function

```
int32 FOptimusDataType::GetArrayElementShaderValueSize(int32 InArrayIndex) const
```

AST · строки 142–153

```
144 Объявляет — const TArray<FOptimusDataTypeRegistry::FArrayMetadata> ArrayMetadata = FOptimusDataTypeRegistry::Get().FindArrayMetadata(TypeName);
147 Если (ensure(ArrayMetadata.IsValidIndex(InArrayIndex)))
149   Возвращает ArrayMetadata[InArrayIndex].ElementShaderValueSize
152 Возвращает INDEX_NONE
```

<a id="sym-58069"></a>

## FOptimusDataType::IsArrayType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataType.cpp, строка 155 · function

```
bool FOptimusDataType::IsArrayType() const
```

AST · строки 155–158

```
157 Возвращает TypeName.ToString().StartsWith("TArray<")
```

<a id="sym-58070"></a>

## GetBuiltInAttributeTypes

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 23 · function

```
const TMap<FName,UScriptStruct * > & GetBuiltInAttributeTypes()
```

Границы Ctags · строки 23–35

```
25 Объявляет — static const TMap<FName, UScriptStruct*> BuiltInAttributeTypes = { {FFloatProperty::StaticClass()->GetFName(), FFloatAnimationAttribute::StaticStruct()}, {FIntProperty::StaticClass()->GetFName(), FIntegerAnimationAttribute::StaticStruct()}, {*TBaseStructure<FTransform>::Get()->GetStructCPPName(), FTransformAnimationAttribute::StaticStruct()}, {*TBaseStructure<FVector>::Get()->GetStructCPPName(), FVectorAnimationAttribute::StaticStruct()}, {*TBaseStructure<FQuat>::Get()->GetStructCPPName(), FQuaternionAnimationAttribute::StaticStruct()}, };
34 Возвращает BuiltInAttributeTypes
```

<a id="sym-58071"></a>

## IsStructHashable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 37 · function

```
bool IsStructHashable(const UScriptStruct * InStructType)
```

AST · строки 37–58

```
39 Если (InStructType->IsNative())
41   Возвращает InStructType->GetCppStructOps() && InStructType->GetCppStructOps()->HasGetTypeHash()
43 Иначе
45   Цикл — for (TFieldIterator<FProperty> It(InStructType); It; ++It)
47     Если (CastField<FBoolProperty>(*It))
49       Переходит к следующей итерации — continue;
51     Иначе
51       Если (!It->HasAllPropertyFlags(CPF_HasGetValueTypeHash))
53         Возвращает false
56   Возвращает true
```

<a id="sym-58072"></a>

## ConvertPropertyValuePOD

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 61 · function

```
bool ConvertPropertyValuePOD(TArrayView<const uint8> InRawValue,FShaderValueContainerView OutShaderValue)
```

AST · строки 61–72

```
65 Если (ensure(InRawValue.Num() == sizeof(SourceT)) && ensure(OutShaderValue.ShaderValue.Num() == sizeof(DestT)))
68   Записывает в *reinterpret_cast<DestT*>(OutShaderValue.ShaderValue.GetData()) значение static_cast<DestT>(*reinterpret_cast<const SourceT*>(InRawValue.GetData()))
69   Возвращает true
71 Возвращает false
```

<a id="sym-58073"></a>

## GetArrayElementDataTypeForStructuredBuffer

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 75 · function

```
FOptimusDataTypeHandle GetArrayElementDataTypeForStructuredBuffer(FOptimusDataTypeHandle InDataType)
```

AST · строки 75–89

```
77 Объявляет — FOptimusDataTypeHandle Result = InDataType;
78 Если (InDataType->ShaderValueType->Type != EShaderFundamentalType::Struct && InDataType->ShaderValueType->DimensionType == EShaderFundamentalDimensionType::Vector && InDataType->ShaderValueType->VectorElemCount == 3)
80   Записывает в Result значение FOptimusDataTypeRegistry::Get().FindType(FShaderValueType::Get(InDataType->ShaderValueType->Type, 4))
82   Если (!ensureMsgf(Result.IsValid(), TEXT("Cannot find element type for structured buffer: %s"), *(InDataType->TypeName.ToString())))
84     Возвращает InDataType
88 Возвращает Result
```

<a id="sym-58074"></a>

## FOptimusDataTypeRegistry::GetStructTypeUsageFlag

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 91 · function

```
EOptimusDataTypeUsageFlags FOptimusDataTypeRegistry::GetStructTypeUsageFlag(UScriptStruct * InStruct)
```

AST · строки 91–233

```
93 Операция — struct FTypeValidator { EOptimusDataTypeUsageFlags WalkStruct(UScriptStruct* InStruct) { // Rotator cannot be mapped to a shader struct member at the moment if (InStruct == TBaseStructure<FRotator>::Get()) { return EOptimusDataTypeUsageFlags::None; } FOptimusDataTypeHandle DataType = Get().FindType(InStruct); if (DataType.IsValid()) { PropertyValueConvertFuncT ConvertFunc = Get().FindPropertyValueConvertFunc(DataType->TypeName); if (!ConvertFunc) { return EOptimusDataTypeUsageFlags::None; } return ApplicableFlags & DataType->UsageFlags; } if (!InStruct->ChildProperties) { // Empty struct is not support return EOptimusDataTypeUsageFlags::None; } TSet<FName> PropertyNamesSeen; for (const FProperty* Property : TFieldRange<FProperty>(InStruct)) { if (UUserDefinedStruct* UserDefinedStruct = Cast<UUserDefinedStruct>(InStruct)) { FName ShaderMemberName = Optimus::GetMemberPropertyShaderName(UserDefinedStruct, Property); if (PropertyNamesSeen.Contains(ShaderMemberName)) { return EOptimusDataTypeUsageFlags::None; } PropertyNamesSeen.Add(ShaderMemberName); } if (const FStructProperty* StructProperty = CastField<FStructProperty>(Property)) { if (WalkStruct(StructProperty->Struct) == EOptimusDataTypeUsageFlags::None) { return EOptimusDataTypeUsageFlags::None; } } else if (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property)) { if (WalkArray(ArrayProperty) == EOptimusDataTypeUsageFlags::None) { return EOptimusDataTypeUsageFlags::None; } } else if (CheckLeaf(Property) == EOptimusDataTypeUsageFlags::None) { return EOptimusDataTypeUsageFlags::None; } } return ApplicableFlags; } EOptimusDataTypeUsageFlags WalkArray(const FArrayProperty* InArrayProperty) { EnumRemoveFlags(ApplicableFlags, EOptimusDataTypeUsageFlags::Resource); if (!bFoundArray) { TGuardValue<bool> NestedArrayGuard(bFoundArray, true); } else { // Nested array is not supported return EOptimusDataTypeUsageFlags::None; } FProperty* Inner = InArrayProperty->Inner; if (const FStructProperty* StructProperty = CastField<FStructProperty>(Inner)) { if (WalkStruct(StructProperty->Struct) == EOptimusDataTypeUsageFlags::None) { return EOptimusDataTypeUsageFlags::None; } } else if (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Inner)) { if (WalkArray(ArrayProperty) == EOptimusDataTypeUsageFlags::None) { return EOptimusDataTypeUsageFlags::None; } } else if (CheckLeaf(Inner) == EOptimusDataTypeUsageFlags::None) { return EOptimusDataTypeUsageFlags::None; } return ApplicableFlags; } EOptimusDataTypeUsageFlags CheckLeaf(const FProperty* InLeafProperty) const { FOptimusDataTypeHandle DataType = Get().FindType(*InLeafProperty); if (!DataType.IsValid()) { return EOptimusDataTypeUsageFlags::None; } // Check for special cases that we cannot handle for now if (DataType->TypeName == FBoolProperty::StaticClass()->GetFName()) { return EOptimusDataTypeUsageFlags::None; } PropertyValueConvertFuncT ConvertFunc = Get().FindPropertyValueConvertFunc(DataType->TypeName); if (!ConvertFunc) { return EOptimusDataTypeUsageFlags::None; } return ApplicableFlags & DataType->UsageFlags; } bool bFoundArray = false; EOptimusDataTypeUsageFlags ApplicableFlags = EOptimusDataTypeUsageFlags::Resource | EOptimusDataTypeUsageFlags::Variable | EOptimusDataTypeUsageFlags::AnimAttributes | EOptimusDataTypeUsageFlags::DataInterfaceOutput | EOptimusDataTypeUsageFlags::PinType; }
226 Если (FOptimusDataTypeHandle DataType = Get().FindType(InStruct))
228   Возвращает DataType->UsageFlags
231 Объявляет — FTypeValidator Validator;
232 Возвращает Validator.WalkStruct(InStruct)
```

<a id="sym-58075"></a>

## FOptimusDataTypeRegistry::GetStructTypeUsageFlag::FTypeValidator::WalkStruct

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 95 · function

```
EOptimusDataTypeUsageFlags FOptimusDataTypeRegistry::GetStructTypeUsageFlag::FTypeValidator::WalkStruct(UScriptStruct * InStruct)
```

AST · строки 95–157

```
98 Если (InStruct == TBaseStructure<FRotator>::Get())
100   Возвращает EOptimusDataTypeUsageFlags::None
103 Объявляет — FOptimusDataTypeHandle DataType = Get().FindType(InStruct);
104 Если (DataType.IsValid())
106   Объявляет — PropertyValueConvertFuncT ConvertFunc = Get().FindPropertyValueConvertFunc(DataType->TypeName);
107   Если (!ConvertFunc)
109     Возвращает EOptimusDataTypeUsageFlags::None
112   Возвращает ApplicableFlags & DataType->UsageFlags
115 Если (!InStruct->ChildProperties)
118   Возвращает EOptimusDataTypeUsageFlags::None
121 Объявляет — TSet<FName> PropertyNamesSeen;
123 Перебор — for (const FProperty* Property : TFieldRange<FProperty>(InStruct))
125   Если (UUserDefinedStruct* UserDefinedStruct = Cast<UUserDefinedStruct>(InStruct))
127     Объявляет — FName ShaderMemberName = Optimus::GetMemberPropertyShaderName(UserDefinedStruct, Property);
128     Если (PropertyNamesSeen.Contains(ShaderMemberName))
130       Возвращает EOptimusDataTypeUsageFlags::None
133     Вызывает PropertyNamesSeen.Add(ShaderMemberName)
136   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
138     Если (WalkStruct(StructProperty->Struct) == EOptimusDataTypeUsageFlags::None)
140       Возвращает EOptimusDataTypeUsageFlags::None
143   Иначе
143     Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
145       Если (WalkArray(ArrayProperty) == EOptimusDataTypeUsageFlags::None)
147         Возвращает EOptimusDataTypeUsageFlags::None
150     Иначе
150       Если (CheckLeaf(Property) == EOptimusDataTypeUsageFlags::None)
152         Возвращает EOptimusDataTypeUsageFlags::None
156 Возвращает ApplicableFlags
```

<a id="sym-58076"></a>

## FOptimusDataTypeRegistry::GetStructTypeUsageFlag::FTypeValidator::WalkArray

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 159 · function

```
EOptimusDataTypeUsageFlags FOptimusDataTypeRegistry::GetStructTypeUsageFlag::FTypeValidator::WalkArray(const FArrayProperty * InArrayProperty)
```

AST · строки 159–195

```
161 Вызывает EnumRemoveFlags(ApplicableFlags, EOptimusDataTypeUsageFlags::Resource)
163 Если (!bFoundArray)
165   Объявляет — TGuardValue<bool> NestedArrayGuard(bFoundArray, true);
167 Иначе
170   Возвращает EOptimusDataTypeUsageFlags::None
173 Объявляет — FProperty* Inner = InArrayProperty->Inner;
174 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Inner))
176   Если (WalkStruct(StructProperty->Struct) == EOptimusDataTypeUsageFlags::None)
178     Возвращает EOptimusDataTypeUsageFlags::None
181 Иначе
181   Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Inner))
183     Если (WalkArray(ArrayProperty) == EOptimusDataTypeUsageFlags::None)
185       Возвращает EOptimusDataTypeUsageFlags::None
189   Иначе
189     Если (CheckLeaf(Inner) == EOptimusDataTypeUsageFlags::None)
191       Возвращает EOptimusDataTypeUsageFlags::None
194 Возвращает ApplicableFlags
```

<a id="sym-58077"></a>

## FOptimusDataTypeRegistry::GetStructTypeUsageFlag::FTypeValidator::CheckLeaf

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 197 · function

```
EOptimusDataTypeUsageFlags FOptimusDataTypeRegistry::GetStructTypeUsageFlag::FTypeValidator::CheckLeaf(const FProperty * InLeafProperty) const
```

AST · строки 197–218

```
199 Объявляет — FOptimusDataTypeHandle DataType = Get().FindType(*InLeafProperty);
200 Если (!DataType.IsValid())
202   Возвращает EOptimusDataTypeUsageFlags::None
206 Если (DataType->TypeName == FBoolProperty::StaticClass()->GetFName())
208   Возвращает EOptimusDataTypeUsageFlags::None
211 Объявляет — PropertyValueConvertFuncT ConvertFunc = Get().FindPropertyValueConvertFunc(DataType->TypeName);
212 Если (!ConvertFunc)
214   Возвращает EOptimusDataTypeUsageFlags::None
217 Возвращает ApplicableFlags & DataType->UsageFlags
```

<a id="sym-58078"></a>

## FOptimusDataTypeRegistry::RegisterBuiltinTypes

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 236 · function

```
void FOptimusDataTypeRegistry::RegisterBuiltinTypes()
```

AST · строки 236–507

```
239 Объявляет — FOptimusDataTypeRegistry& Registry = FOptimusDataTypeRegistry::Get();
245 Объявляет — constexpr bool bShowElements = false;
246 Объявляет — constexpr bool bHideElements = false;
250 Вызывает Registry.RegisterType( *FBoolProperty::StaticClass(), FText::FromString(TEXT("Bool")), FShaderValueType::Get(EShaderFundamentalType::Bool), [](FFieldVariant InScope, FName InName) { FBoolProperty* Property = new FBoolProperty(InScope, InName); Property->SetBoolSize(sizeof(bool), true); return Property; }, ConvertPropertyValuePOD<bool, int32>, FName(TEXT("bool")), {}, EOptimusDataTypeUsageFlags::Resource | EOptimusDataTypeUsageFlags::Variable | EOptimusDataTypeUsageFlags::DataInterfaceOutput | EOptimusDataTypeUsageFlags::PinType)
264 Вызывает Registry.RegisterType( *FIntProperty::StaticClass(), FText::FromString(TEXT("Int")), FShaderValueType::Get(EShaderFundamentalType::Int), [](FFieldVariant InScope, FName InName) { FIntProperty* Property = new FIntProperty(InScope, InName); Property->SetPropertyFlags(CPF_HasGetValueTypeHash); return Property; }, ConvertPropertyValuePOD<int32, int32>, FName(TEXT("int")), {}, EOptimusDataTypeUsageFlags::Resource | EOptimusDataTypeUsageFlags::Variable | EOptimusDataTypeUsageFlags::AnimAttributes | EOptimusDataTypeUsageFlags::DataInterfaceOutput | EOptimusDataTypeUsageFlags::PinType | EOptimusDataTypeUsageFlags::PerBoneAnimAttribute)
278 Вызывает Registry.RegisterType( TBaseStructure<FIntPoint>::Get(), FText::FromString(TEXT("Int Vector 2")), FShaderValueType::Get(EShaderFundamentalType::Int, 2), {}, bShowElements, EOptimusDataTypeUsageFlags::Resource | EOptimusDataTypeUsageFlags::Variable | EOptimusDataTypeUsageFlags::DataInterfaceOutput | EOptimusDataTypeUsageFlags::PinType)
287 Вызывает Registry.RegisterType( TBaseStructure<FIntVector>::Get(), FText::FromString(TEXT("Int Vector 3")), FShaderValueType::Get(EShaderFundamentalType::Int, 3), {}, bShowElements, EOptimusDataTypeUsageFlags::Resource | EOptimusDataTypeUsageFlags::Variable | EOptimusDataTypeUsageFlags::DataInterfaceOutput | EOptimusDataTypeUsageFlags::PinType)
296 Вызывает Registry.RegisterType( TBaseStructure<FIntVector4>::Get(), FShaderValueType::Get(EShaderFundamentalType::Int, 4), {}, bShowElements, EOptimusDataTypeUsageFlags::Resource | EOptimusDataTypeUsageFlags::Variable | EOptimusDataTypeUsageFlags::DataInterfaceOutput | EOptimusDataTypeUsageFlags::PinType)
304 Вызывает Registry.RegisterType( *FUInt32Property::StaticClass(), FText::FromString(TEXT("UInt")), FShaderValueType::Get(EShaderFundamentalType::Uint), [](FFieldVariant InScope, FName InName) { FUInt32Property* Property = new FUInt32Property(InScope, InName); Property->SetPropertyFlags(CPF_HasGetValueTypeHash); return Property; }, ConvertPropertyValuePOD<uint32, uint32>, FName(TEXT("uint")), FLinearColor(0.0275f, 0.733f, 0.820f, 1.0f), EOptimusDataTypeUsageFlags::Resource | EOptimusDataTypeUsageFlags::Variable | EOptimusDataTypeUsageFlags::DataInterfaceOutput | EOptimusDataTypeUsageFlags::PinType)
346 Вызывает Registry.RegisterType( *FFloatProperty::StaticClass(), FText::FromString(TEXT("Float")), FShaderValueType::Get(EShaderFundamentalType::Float), [](FFieldVariant InScope, FName InName) { FFloatProperty* Property = new FFloatProperty(InScope, InName); Property->SetPropertyFlags(CPF_HasGetValueTypeHash); #if WITH_EDITOR Property->SetMetaData(TEXT("UIMin"), TEXT("0.0")); Property->SetMetaData(TEXT("UIMax"), TEXT("1.0")); Property->SetMetaData(TEXT("SupportDynamicSliderMinValue"), TEXT("true")); Property->SetMetaData(TEXT("SupportDynamicSliderMaxValue"), TEXT("true")); #endif return Property; }, ConvertPropertyValuePOD<float, float>, FName(TEXT("real")), {}, EOptimusDataTypeUsageFlags::Resource | EOptimusDataTypeUsageFlags::AnimAttributes | EOptimusDataTypeUsageFlags::DataInterfaceOutput | EOptimusDataTypeUsageFlags::PinType | EOptimusDataTypeUsageFlags::PerBoneAnimAttribute)
366 Вызывает Registry.RegisterType( *FDoubleProperty::StaticClass(), FText::FromString(TEXT("Float")), FShaderValueType::Get(EShaderFundamentalType::Float), [](FFieldVariant InScope, FName InName) { FDoubleProperty* Property = new FDoubleProperty(InScope, InName); Property->SetPropertyFlags(CPF_HasGetValueTypeHash); #if WITH_EDITOR Property->SetMetaData(TEXT("UIMin"), TEXT("0.0")); Property->SetMetaData(TEXT("UIMax"), TEXT("1.0")); Property->SetMetaData(TEXT("SupportDynamicSliderMinValue"), TEXT("true")); Property->SetMetaData(TEXT("SupportDynamicSliderMaxValue"), TEXT("true")); #endif return Property; }, ConvertPropertyValuePOD<double, float>, FName(TEXT("real")), {}, EOptimusDataTypeUsageFlags::Variable | EOptimusDataTypeUsageFlags::DataInterfaceOutput | EOptimusDataTypeUsageFlags::PinType)
386 Вызывает Registry.RegisterType( TBaseStructure<FVector2D>::Get(), FText::FromString(TEXT("Vector 2")), FShaderValueType::Get(EShaderFundamentalType::Float, 2), {}, bShowElements, EOptimusDataTypeUsageFlags::Resource | EOptimusDataTypeUsageFlags::Variable | EOptimusDataTypeUsageFlags::DataInterfaceOutput | EOptimusDataTypeUsageFlags::PinType)
395 Вызывает Registry.RegisterType( TBaseStructure<FVector>::Get(), FText::FromString(TEXT("Vector 3")), FShaderValueType::Get(EShaderFundamentalType::Float, 3), {}, bShowElements, EOptimusDataTypeUsageFlags::Resource | EOptimusDataTypeUsageFlags::Variable | EOptimusDataTypeUsageFlags::AnimAttributes | EOptimusDataTypeUsageFlags::DataInterfaceOutput | EOptimusDataTypeUsageFlags::PinType | EOptimusDataTypeUsageFlags::PerBoneAnimAttribute)
404 Вызывает Registry.RegisterType( TBaseStructure<FVector4>::Get(), FText::FromString(TEXT("Vector 4")), FShaderValueType::Get(EShaderFundamentalType::Float, 4), {}, bShowElements, EOptimusDataTypeUsageFlags::Resource | EOptimusDataTypeUsageFlags::Variable | EOptimusDataTypeUsageFlags::DataInterfaceOutput | EOptimusDataTypeUsageFlags::PinType)
413 Вызывает Registry.RegisterType( TBaseStructure<FLinearColor>::Get(), FShaderValueType::Get(EShaderFundamentalType::Float, 4), {}, bShowElements, EOptimusDataTypeUsageFlags::Resource | EOptimusDataTypeUsageFlags::Variable | EOptimusDataTypeUsageFlags::DataInterfaceOutput | EOptimusDataTypeUsageFlags::PinType)
421 Вызывает Registry.RegisterType( TBaseStructure<FQuat>::Get(), FShaderValueType::Get(EShaderFundamentalType::Float, 4), {}, bShowElements, EOptimusDataTypeUsageFlags::Resource | EOptimusDataTypeUsageFlags::Variable | EOptimusDataTypeUsageFlags::AnimAttributes | EOptimusDataTypeUsageFlags::DataInterfaceOutput | EOptimusDataTypeUsageFlags::PinType | EOptimusDataTypeUsageFlags::PerBoneAnimAttribute)
429 Вызывает Registry.RegisterType( TBaseStructure<FRotator>::Get(), FShaderValueType::Get(EShaderFundamentalType::Float, 3, 3), {}, bShowElements, EOptimusDataTypeUsageFlags::Resource | EOptimusDataTypeUsageFlags::Variable | EOptimusDataTypeUsageFlags::DataInterfaceOutput | EOptimusDataTypeUsageFlags::PinType)
437 Вызывает Registry.RegisterType( TBaseStructure<FTransform>::Get(), FShaderValueType::Get(EShaderFundamentalType::Float, 4, 4), []( TArrayView<const uint8> InRawValue, FShaderValueContainerView OutShaderValue) -> bool { if (ensure(InRawValue.Num() == TBaseStructure<FTransform>::Get()->GetCppStructOps()->GetSize()) && ensure(OutShaderValue.ShaderValue.Num() == FShaderValueType::Get(EShaderFundamentalType::Float, 4, 4)->GetResourceElementSize())) { uint8* ShaderValuePtr = OutShaderValue.ShaderValue.GetData(); *((FMatrix44f*)(ShaderValuePtr)) = Optimus::ConvertFTransformToFMatrix44f(*((FTransform*)InRawValue.GetData())); return true; } return false; }, {}, bHideElements, EOptimusDataTypeUsageFlags::Resource | EOptimusDataTypeUsageFlags::Variable | EOptimusDataTypeUsageFlags::AnimAttributes | EOptimusDataTypeUsageFlags::DataInterfaceOutput | EOptimusDataTypeUsageFlags::PinType | EOptimusDataTypeUsageFlags::PerBoneAnimAttribute)
459 Вызывает Registry.RegisterType( Matrix34TypeName, FText::FromString(TEXT("Matrix 3x4")), FShaderValueType::Get(EShaderFundamentalType::Float, 3, 4), FName("float3x4"), nullptr, FLinearColor(0.7f, 0.3f, 0.4f, 1.0f), EOptimusDataTypeUsageFlags::Resource | EOptimusDataTypeUsageFlags::DataInterfaceOutput | EOptimusDataTypeUsageFlags::PinType)
472 Вызывает Registry.RegisterType( UOptimusComponentSourceBinding::StaticClass(), FText::FromString("Component"), FLinearColor(0.3f, 0.3f, 0.4f, 1.0f), EOptimusDataTypeUsageFlags::PinType )
480 Вызывает Registry.RegisterType( *FNameProperty::StaticClass(), FText::FromString(TEXT("Name")), FShaderValueTypeHandle(), [](FFieldVariant InScope, FName InName) { FNameProperty* Property = new FNameProperty(InScope, InName); return Property; }, {}, FName(TEXT("name")), {}, EOptimusDataTypeUsageFlags::Property | EOptimusDataTypeUsageFlags::PinType)
492 Записывает в Registry.TypeWithAtomicSupport значение {FIntProperty::StaticClass()->GetFName()}
497 Объявляет — TMap<FName, FTypeInfo> AlreadyRegisteredTypes = Registry.RegisteredTypes;
499 Перебор — for (const TPair<FName, FTypeInfo>& Type : AlreadyRegisteredTypes)
502   Если (ensureMsgf(Type.Value.DataType.IsValid(), TEXT("Invalid data type for array type registration: %s"), *Type.Key.ToString()))
504     Вызывает Registry.RegisterArrayTypeIfApplicable(Type.Value.DataType)
```

<a id="sym-58079"></a>

## FOptimusDataTypeRegistry::RegisterBuiltinTypes::__anon431ad9440102

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 254 · function

```
FOptimusDataTypeRegistry::RegisterBuiltinTypes::__anon431ad9440102(FFieldVariant InScope, FName InName)
```

Лямбда AST · строки 254–258

```
254 Захват лямбды — []
255 Объявляет — FBoolProperty* Property = new FBoolProperty(InScope, InName);
256 Вызывает Property->SetBoolSize(sizeof(bool), true)
257 Возвращает Property
```

<a id="sym-58080"></a>

## FOptimusDataTypeRegistry::RegisterBuiltinTypes::__anon431ad9440202

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 260 · function

```
FOptimusDataTypeRegistry::RegisterBuiltinTypes::__anon431ad9440202(FFieldVariant InScope, FName InName)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-58080)

<a id="sym-58081"></a>

## FOptimusDataTypeRegistry::RegisterBuiltinTypes::__anon431ad9440302

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 268 · function

```
FOptimusDataTypeRegistry::RegisterBuiltinTypes::__anon431ad9440302(FFieldVariant InScope, FName InName)
```

Лямбда AST · строки 268–272

```
268 Захват лямбды — []
269 Объявляет — FIntProperty* Property = new FIntProperty(InScope, InName);
270 Вызывает Property->SetPropertyFlags(CPF_HasGetValueTypeHash)
271 Возвращает Property
```

<a id="sym-58082"></a>

## FOptimusDataTypeRegistry::RegisterBuiltinTypes::__anon431ad9440402

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 274 · function

```
FOptimusDataTypeRegistry::RegisterBuiltinTypes::__anon431ad9440402(FFieldVariant InScope, FName InName)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-58082)

<a id="sym-58083"></a>

## FOptimusDataTypeRegistry::RegisterBuiltinTypes::__anon431ad9440502

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 308 · function

```
FOptimusDataTypeRegistry::RegisterBuiltinTypes::__anon431ad9440502(FFieldVariant InScope, FName InName)
```

Лямбда AST · строки 308–312

```
308 Захват лямбды — []
309 Объявляет — FUInt32Property* Property = new FUInt32Property(InScope, InName);
310 Вызывает Property->SetPropertyFlags(CPF_HasGetValueTypeHash)
311 Возвращает Property
```

<a id="sym-58084"></a>

## FOptimusDataTypeRegistry::RegisterBuiltinTypes::__anon431ad9440602

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 350 · function

```
FOptimusDataTypeRegistry::RegisterBuiltinTypes::__anon431ad9440602(FFieldVariant InScope, FName InName)
```

Лямбда AST · строки 350–360

```
350 Захват лямбды — []
351 Объявляет — FFloatProperty* Property = new FFloatProperty(InScope, InName);
352 Вызывает Property->SetPropertyFlags(CPF_HasGetValueTypeHash)
353 Ветка препроцессора — #if WITH_EDITOR
354   Вызывает Property->SetMetaData(TEXT("UIMin"), TEXT("0.0"))
355   Вызывает Property->SetMetaData(TEXT("UIMax"), TEXT("1.0"))
356   Вызывает Property->SetMetaData(TEXT("SupportDynamicSliderMinValue"), TEXT("true"))
357   Вызывает Property->SetMetaData(TEXT("SupportDynamicSliderMaxValue"), TEXT("true"))
359 Возвращает Property
```

<a id="sym-58085"></a>

## FOptimusDataTypeRegistry::RegisterBuiltinTypes::__anon431ad9440702

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 362 · function

```
FOptimusDataTypeRegistry::RegisterBuiltinTypes::__anon431ad9440702(FFieldVariant InScope, FName InName)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-58085)

<a id="sym-58086"></a>

## FOptimusDataTypeRegistry::RegisterBuiltinTypes::__anon431ad9440802

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 370 · function

```
FOptimusDataTypeRegistry::RegisterBuiltinTypes::__anon431ad9440802(FFieldVariant InScope, FName InName)
```

Лямбда AST · строки 370–380

```
370 Захват лямбды — []
371 Объявляет — FDoubleProperty* Property = new FDoubleProperty(InScope, InName);
372 Вызывает Property->SetPropertyFlags(CPF_HasGetValueTypeHash)
373 Ветка препроцессора — #if WITH_EDITOR
374   Вызывает Property->SetMetaData(TEXT("UIMin"), TEXT("0.0"))
375   Вызывает Property->SetMetaData(TEXT("UIMax"), TEXT("1.0"))
376   Вызывает Property->SetMetaData(TEXT("SupportDynamicSliderMinValue"), TEXT("true"))
377   Вызывает Property->SetMetaData(TEXT("SupportDynamicSliderMaxValue"), TEXT("true"))
379 Возвращает Property
```

<a id="sym-58087"></a>

## FOptimusDataTypeRegistry::RegisterBuiltinTypes::__anon431ad9440902

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 382 · function

```
FOptimusDataTypeRegistry::RegisterBuiltinTypes::__anon431ad9440902(FFieldVariant InScope, FName InName)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-58087)

<a id="sym-58088"></a>

## FOptimusDataTypeRegistry::RegisterBuiltinTypes::__anon431ad9440a02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 443 · function

```
bool FOptimusDataTypeRegistry::RegisterBuiltinTypes::__anon431ad9440a02( TArrayView<const uint8> InRawValue, FShaderValueContainerView OutShaderValue)
```

Лямбда AST · строки 443–453

```
440 Захват лямбды — []
444 Если (ensure(InRawValue.Num() == TBaseStructure<FTransform>::Get()->GetCppStructOps()->GetSize()) && ensure(OutShaderValue.ShaderValue.Num() == FShaderValueType::Get(EShaderFundamentalType::Float, 4, 4)->GetResourceElementSize()))
447   Объявляет — uint8* ShaderValuePtr = OutShaderValue.ShaderValue.GetData();
449   Записывает в *((FMatrix44f*)(ShaderValuePtr)) значение Optimus::ConvertFTransformToFMatrix44f(*((FTransform*)InRawValue.GetData()))
450   Возвращает true
452 Возвращает false
```

<a id="sym-58089"></a>

## FOptimusDataTypeRegistry::RegisterBuiltinTypes::__anon431ad9440b02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 454 · function

```
bool{}, FOptimusDataTypeRegistry::RegisterBuiltinTypes::__anon431ad9440b02( TArrayView<const uint8> InRawValue, FShaderValueContainerView OutShaderValue)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-58089)

<a id="sym-58090"></a>

## FOptimusDataTypeRegistry::RegisterBuiltinTypes::__anon431ad9440c02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 484 · function

```
FOptimusDataTypeRegistry::RegisterBuiltinTypes::__anon431ad9440c02(FFieldVariant InScope, FName InName)
```

Лямбда AST · строки 484–487

```
484 Захват лямбды — []
485 Объявляет — FNameProperty* Property = new FNameProperty(InScope, InName);
486 Возвращает Property
```

<a id="sym-58091"></a>

## FOptimusDataTypeRegistry::RegisterBuiltinTypes::__anon431ad9440d02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 488 · function

```
FOptimusDataTypeRegistry::RegisterBuiltinTypes::__anon431ad9440d02(FFieldVariant InScope, FName InName)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-58091)

<a id="sym-58092"></a>

## FOptimusDataTypeRegistry::RegisterBuiltinTypes::__anon431ad9440e02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 489 · function

```
FOptimusDataTypeRegistry::RegisterBuiltinTypes::__anon431ad9440e02(FFieldVariant InScope, FName InName)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-58092)

<a id="sym-58093"></a>

## FOptimusDataTypeRegistry::~FOptimusDataTypeRegistry

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 510 · function

```
FOptimusDataTypeRegistry::~FOptimusDataTypeRegistry()
```

AST · строки 510–512

```
511 Пустое тело функции.
```

<a id="sym-58094"></a>

## FOptimusDataTypeRegistry::GetTypeName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 515 · function

```
FName FOptimusDataTypeRegistry::GetTypeName(const FFieldClass & InFieldClass)
```

Возвращает результат InFieldClass.GetFName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 515–518

```
517 Возвращает InFieldClass.GetFName()
```

<a id="sym-58095"></a>

## FOptimusDataTypeRegistry::GetTypeName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 520 · function

```
FName FOptimusDataTypeRegistry::GetTypeName(UScriptStruct * InStruct)
```

Возвращает результат Optimus::GetTypeName с аргументами InStruct, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 520–523

```
522 Возвращает Optimus::GetTypeName(InStruct, true)
```

<a id="sym-58096"></a>

## FOptimusDataTypeRegistry::GetTypeName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 525 · function

```
FName FOptimusDataTypeRegistry::GetTypeName(const FAssetData & InStructAsset)
```

Возвращает результат Optimus::GetTypeName с аргументами InStructAsset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 525–528

```
527 Возвращает Optimus::GetTypeName(InStructAsset)
```

<a id="sym-58097"></a>

## FOptimusDataTypeRegistry::GetArrayTypeName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 530 · function

```
FName FOptimusDataTypeRegistry::GetArrayTypeName(const FFieldClass & InFieldClass)
```

AST · строки 530–533

```
532 Возвращает GetArrayTypeName(GetTypeName(InFieldClass))
```

<a id="sym-58098"></a>

## FOptimusDataTypeRegistry::GetArrayTypeName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 535 · function

```
FName FOptimusDataTypeRegistry::GetArrayTypeName(UScriptStruct * InStruct)
```

AST · строки 535–538

```
537 Возвращает GetArrayTypeName(GetTypeName(InStruct))
```

<a id="sym-58099"></a>

## FOptimusDataTypeRegistry::GetArrayTypeName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 540 · function

```
FName FOptimusDataTypeRegistry::GetArrayTypeName(FName InElementTypeName)
```

AST · строки 540–543

```
542 Возвращает *(TEXT("TArray<") + InElementTypeName.ToString() + TEXT(">"))
```

<a id="sym-58100"></a>

## FOptimusDataTypeRegistry::Get

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 545 · function

```
FOptimusDataTypeRegistry & FOptimusDataTypeRegistry::Get()
```

Границы Ctags · строки 545–550

```
547 Объявляет — static FOptimusDataTypeRegistry Singleton;
549 Возвращает Singleton
```

<a id="sym-58101"></a>

## FOptimusDataTypeRegistry::RegisterType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 552 · function

```
bool FOptimusDataTypeRegistry::RegisterType(FName InTypeName,TFunction<void (FOptimusDataType &)> InFillFunc,PropertyCreateFuncT InPropertyCreateFunc,PropertyValueConvertFuncT InPropertyValueConvertFunc,TArray<FArrayMetadata> InArrayMetadata)
```

AST · строки 552–586

```
560 Если (InTypeName == NAME_None)
562   Вызывает UE_LOGF(LogOptimusCore, Error, "Invalid type name.")
563   Возвращает false
566 Если (RegisteredTypes.Contains(InTypeName))
568   Вызывает UE_LOGF(LogOptimusCore, Error, "Type '%ls' is already registered.", *InTypeName.ToString())
569   Возвращает false
572 Объявляет — TSharedRef<FOptimusDataType> DataType = MakeShared<FOptimusDataType>();
574 Объявляет — const FTypeInfo Info { DataType, InPropertyCreateFunc, InPropertyValueConvertFunc, InArrayMetadata };
582 Вызывает InFillFunc(*DataType)
583 Вызывает RegisteredTypes.Add(InTypeName, Info)
584 Вызывает RegistrationOrder.Add(InTypeName)
585 Возвращает true
```

<a id="sym-58102"></a>

## FOptimusDataTypeRegistry::RegisterStructType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 588 · function

```
bool FOptimusDataTypeRegistry::RegisterStructType(UScriptStruct * InStructType)
```

AST · строки 588–899

```
590 Если (!InStructType)
592   Возвращает false
595 Объявляет — EOptimusDataTypeUsageFlags UsageFlags = GetStructTypeUsageFlag(InStructType);
598 Обновляет UsageFlags операцией &= с ~EOptimusDataTypeUsageFlags::Variable
599 Обновляет UsageFlags операцией &= с ~EOptimusDataTypeUsageFlags::Resource
601 Объявляет — FText DisplayName = Optimus::GetTypeDisplayName(InStructType);
603 Объявляет — FName TypeName = GetTypeName(InStructType);
605 Объявляет — const bool bIsHashable = IsStructHashable(InStructType);
607 Объявляет — PropertyCreateFuncT PropertyCreateFunc;
608 Записывает в PropertyCreateFunc значение [bIsHashable, InStructType](FFieldVariant InScope, FName InName) -> FProperty * { auto Property = new FStructProperty(InScope, InName); Property->Struct = InStructType; Property->SetElementSize(InStructType->GetStructureSize()); if (bIsHashable) { Property->SetPropertyFlags(CPF_HasGetValueTypeHash); } return Property; }
620 Если (UsageFlags != EOptimusDataTypeUsageFlags::None)
622   Операция — struct FPropertyInfo { const FProperty* Property; FOptimusDataTypeHandle DataType; PropertyValueConvertFuncT ConvertFunc; }
629   Объявляет — int32 NumArrayProperties = 0;
631   Объявляет — TArray<FPropertyInfo> PropertyInfos;
633   Объявляет — TArray<FShaderValueType::FStructElement> StructMembers;
634   Перебор — for (const FProperty* Property : TFieldRange<FProperty>(InStructType))
636     Объявляет — const FProperty* PropertyForValidation = Property;
638     Объявляет — bool bIsArrayMember = false;
640     Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
642       Записывает в bIsArrayMember значение true
643       Операция — NumArrayProperties++
644       Записывает в PropertyForValidation значение ArrayProperty->Inner
647     Объявляет — FOptimusDataTypeHandle DataType = FindType(*PropertyForValidation);
649     Если (!DataType.IsValid())
651       Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(PropertyForValidation);
652       Если (ensure(StructProperty))
654         Вызывает RegisterStructType(StructProperty->Struct)
658     Записывает в DataType значение FindType(*PropertyForValidation)
661     Если (bIsArrayMember)
663       Записывает в DataType значение GetArrayElementDataTypeForStructuredBuffer(DataType)
666     Если (DataType->GetNumArrays() > 0)
668       Обновляет NumArrayProperties операцией += с DataType->GetNumArrays()
671     Объявляет — PropertyValueConvertFuncT ConvertFunc;
673     Записывает в ConvertFunc значение FindPropertyValueConvertFunc(DataType->TypeName)
675     Объявляет — FName PropertyShaderName = Optimus::GetMemberPropertyShaderName(InStructType, Property);
677     Объявляет — FShaderValueType::FStructElement StructElement(PropertyShaderName, DataType->ShaderValueType);
679     Если (bIsArrayMember)
681       Записывает в StructElement значение {PropertyShaderName, FShaderValueType::MakeDynamicArrayType(DataType->ShaderValueType)}
684     Вызывает StructMembers.Add(StructElement)
686     Объявляет — FPropertyInfo PropertyInfo;
687     Записывает в PropertyInfo.Property значение Property
688     Записывает в PropertyInfo.DataType значение DataType
689     Записывает в PropertyInfo.ConvertFunc значение ConvertFunc
690     Вызывает PropertyInfos.Add(PropertyInfo)
693   Объявляет — FShaderValueTypeHandle ShaderValueType = FShaderValueType::Get(TypeName, StructMembers);
696   Объявляет — PropertyValueConvertFuncT PropertyValueConvertFunc;
697   Объявляет — int32 ExpectedShaderValueSize = 0;
698   Объявляет — TArray<FArrayMetadata> ArrayMetadata;
701   Объявляет — ComputeFramework::FTypeMetaData TypeMetaData(ShaderValueType);
702   Записывает в ExpectedShaderValueSize значение TypeMetaData.Metadata->GetSize()
703   Объявляет — int32 ExpectedPropertySize = InStructType->GetCppStructOps() ? InStructType->GetCppStructOps()->GetSize() : InStructType->GetStructureSize();
709   Вызывает ArrayMetadata.Reserve(NumArrayProperties)
710   Цикл — for (int32 Index = 0; Index < PropertyInfos.Num(); Index++)
712     Объявляет — const FProperty* Property = PropertyInfos[Index].Property;
713     Объявляет — const FOptimusDataTypeHandle DataType = PropertyInfos[Index].DataType;
714     Объявляет — const FShaderParametersMetadata::FMember& ShaderStructMember = TypeMetaData.Metadata->GetMembers()[Index];
716     Если (CastField<FArrayProperty>(Property))
718       Объявляет — FArrayMetadata Metadata;
719       Записывает в Metadata.ElementShaderValueSize значение DataType->ShaderValueSize
720       Записывает в Metadata.ShaderValueOffset значение ShaderStructMember.GetOffset()
722       Вызывает ArrayMetadata.Add(Metadata)
724     Иначе
724       Если (DataType->GetNumArrays() > 0)
726         Цикл — for (int32 ArrayIndex = 0; ArrayIndex < DataType->GetNumArrays(); ArrayIndex++)
728           Объявляет — int32 ArrayOffset = DataType->GetArrayShaderValueOffset(ArrayIndex);
730           Объявляет — FArrayMetadata Metadata;
731           Записывает в Metadata.ElementShaderValueSize значение DataType->GetArrayElementShaderValueSize(ArrayIndex)
732           Записывает в Metadata.ShaderValueOffset значение ShaderStructMember.GetOffset() + ArrayOffset
734           Вызывает ArrayMetadata.Add(Metadata)
739   Операция — struct FPropertyConversionInfo { FPropertyInfo PropertyInfo; int32 ShaderValueOffset; int32 ShaderValueSize; int32 ShaderValueInlineSize; int32 ArrayIndex; }
748   Объявляет — TArray<FPropertyConversionInfo> ConversionEntries;
751   Объявляет — int32 ArrayIndex = 0;
752   Цикл — for (int32 Index = 0; Index < PropertyInfos.Num(); Index++)
754     Объявляет — const FProperty* Property = PropertyInfos[Index].Property;
755     Объявляет — const FOptimusDataTypeHandle DataType = PropertyInfos[Index].DataType;
756     Объявляет — const FShaderParametersMetadata::FMember& ShaderStructMember = TypeMetaData.Metadata->GetMembers()[Index];
758     Объявляет — FPropertyConversionInfo ConversionInfo;
759     Записывает в ConversionInfo.PropertyInfo значение PropertyInfos[Index]
760     Записывает в ConversionInfo.ShaderValueOffset значение ShaderStructMember.GetOffset()
761     Записывает в ConversionInfo.ShaderValueSize значение DataType->ShaderValueSize
762     Записывает в ConversionInfo.ArrayIndex значение ArrayIndex
764     Если (CastField<FArrayProperty>(Property))
766       Операция — ArrayIndex++
768     Иначе
768       Если (DataType->GetNumArrays() > 0)
770         Обновляет ArrayIndex операцией += с DataType->GetNumArrays()
773     Вызывает ConversionEntries.Add(ConversionInfo)
777   Цикл — for (int32 Index = 0; Index < ConversionEntries.Num(); Index++)
779     Объявляет — FPropertyConversionInfo& ConversionInfo = ConversionEntries[Index];
781     Если (Index + 1 < ConversionEntries.Num())
783       Объявляет — FPropertyConversionInfo& NextInfo = ConversionEntries[Index + 1];
784       Записывает в ConversionInfo.ShaderValueInlineSize значение NextInfo.ShaderValueOffset - ConversionInfo.ShaderValueOffset
786     Иначе
788       Записывает в ConversionInfo.ShaderValueInlineSize значение ExpectedShaderValueSize - ConversionInfo.ShaderValueOffset
792   Записывает в PropertyValueConvertFunc значение [ConversionEntries, ExpectedPropertySize, ExpectedShaderValueSize]( TArrayView<const uint8> InRawValue, FShaderValueContainerView OutShaderValue ) -> bool { if (ensure(InRawValue.Num() == ExpectedPropertySize) && ensure(OutShaderValue.ShaderValue.Num() == ExpectedShaderValueSize)) { for (const FPropertyConversionInfo& ConversionInfo: ConversionEntries) { const FProperty* Property = ConversionInfo.PropertyInfo.Property; const uint8* PropertyRawValue = Property->ContainerPtrToValuePtr<uint8>(InRawValue.GetData()); if (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property)) { check(ConversionInfo.ArrayIndex != INDEX_NONE); // Memzero the part in the shader struct where the buffer handle will be stored FMemory::Memzero( OutShaderValue.ShaderValue.GetData() + ConversionInfo.ShaderValueOffset, ConversionInfo.ShaderValueInlineSize); // Convert each element, store them in a separate buffer that is to be uploaded FScriptArrayHelper ArrayHelper(ArrayProperty, PropertyRawValue); TArray<uint8>& Buffer = OutShaderValue.ArrayList[ConversionInfo.ArrayIndex].ArrayOfValues; Buffer.AddZeroed(ConversionInfo.ShaderValueSize * ArrayHelper.Num()); for (int32 Index = 0; Index < ArrayHelper.Num(); Index++) { uint8* ElementPtr = ArrayHelper.GetRawPtr(Index); uint8* ShaderValuePtr = Buffer.GetData() + ConversionInfo.ShaderValueSize * Index; // Nested buffer is not possible TArray<FArrayShaderValue> DummyBufferList; if (!ConversionInfo.PropertyInfo.ConvertFunc( {ElementPtr, ArrayProperty->Inner->GetSize()}, { {ShaderValuePtr, ConversionInfo.ShaderValueSize}, DummyBufferList })) { return false; } } } else { const FOptimusDataTypeHandle DataType = ConversionInfo.PropertyInfo.DataType; check(ConversionInfo.ShaderValueSize <= ConversionInfo.ShaderValueInlineSize); if (!ConversionInfo.PropertyInfo.ConvertFunc( { PropertyRawValue, Property->GetSize() }, { { OutShaderValue.ShaderValue.GetData() + ConversionInfo.ShaderValueOffset, ConversionInfo.ShaderValueSize }, { OutShaderValue.ArrayList.GetData() + ConversionInfo.ArrayIndex, DataType->GetNumArrays() } })) { return false; } } } return true; } return false; }
867   Возвращает RegisterType(TypeName, [&](FOptimusDataType& InDataType) { InDataType.TypeName = TypeName; InDataType.DisplayName = DisplayName; InDataType.ShaderValueType = ShaderValueType; InDataType.ShaderValueSize = ExpectedShaderValueSize; InDataType.TypeCategory = FName(TEXT("struct")); InDataType.TypeObject = InStructType; InDataType.UsageFlags = UsageFlags; InDataType.TypeFlags |= EOptimusDataTypeFlags::IsStructType; }, PropertyCreateFunc, PropertyValueConvertFunc, ArrayMetadata)
884 Если (UUserDefinedStruct* Struct = Cast<UUserDefinedStruct>(InStructType))
886   Возвращает RegisterType(TypeName, [&](FOptimusDataType& InDataType) { InDataType.TypeName = TypeName; InDataType.DisplayName = DisplayName; InDataType.TypeCategory = FName(TEXT("struct")); InDataType.TypeObject = InStructType; InDataType.UsageFlags = UsageFlags; InDataType.TypeFlags |= EOptimusDataTypeFlags::IsStructType; }, PropertyCreateFunc )
898 Возвращает false
```

<a id="sym-58103"></a>

## FOptimusDataTypeRegistry::RegisterStructType::__anon431ad9440f02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 609 · function

```
FProperty * FOptimusDataTypeRegistry::RegisterStructType::__anon431ad9440f02(FFieldVariant InScope, FName InName)
```

Лямбда AST · строки 609–618

```
608 Захват лямбды — [bIsHashable, InStructType]
610 Объявляет — auto Property = new FStructProperty(InScope, InName);
611 Записывает в Property->Struct значение InStructType
612 Вызывает Property->SetElementSize(InStructType->GetStructureSize())
613 Если (bIsHashable)
615   Вызывает Property->SetPropertyFlags(CPF_HasGetValueTypeHash)
617 Возвращает Property
```

<a id="sym-58104"></a>

## FOptimusDataTypeRegistry::RegisterStructType::__anon431ad9441002

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 795 · function

```
bool FOptimusDataTypeRegistry::RegisterStructType::__anon431ad9441002( TArrayView<const uint8> InRawValue, FShaderValueContainerView OutShaderValue )
```

Лямбда AST · строки 795–865

```
792 Захват лямбды — [ConversionEntries, ExpectedPropertySize, ExpectedShaderValueSize]
796 Если (ensure(InRawValue.Num() == ExpectedPropertySize) && ensure(OutShaderValue.ShaderValue.Num() == ExpectedShaderValueSize))
799   Перебор — for (const FPropertyConversionInfo& ConversionInfo: ConversionEntries)
801     Объявляет — const FProperty* Property = ConversionInfo.PropertyInfo.Property;
802     Объявляет — const uint8* PropertyRawValue = Property->ContainerPtrToValuePtr<uint8>(InRawValue.GetData());
803     Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
805       Вызывает check(ConversionInfo.ArrayIndex != INDEX_NONE)
807       Вызывает FMemory::Memzero( OutShaderValue.ShaderValue.GetData() + ConversionInfo.ShaderValueOffset, ConversionInfo.ShaderValueInlineSize)
812       Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, PropertyRawValue);
813       Объявляет — TArray<uint8>& Buffer = OutShaderValue.ArrayList[ConversionInfo.ArrayIndex].ArrayOfValues;
814       Вызывает Buffer.AddZeroed(ConversionInfo.ShaderValueSize * ArrayHelper.Num())
816       Цикл — for (int32 Index = 0; Index < ArrayHelper.Num(); Index++)
818         Объявляет — uint8* ElementPtr = ArrayHelper.GetRawPtr(Index);
819         Объявляет — uint8* ShaderValuePtr = Buffer.GetData() + ConversionInfo.ShaderValueSize * Index;
822         Объявляет — TArray<FArrayShaderValue> DummyBufferList;
824         Если (!ConversionInfo.PropertyInfo.ConvertFunc( {ElementPtr, ArrayProperty->Inner->GetSize()}, { {ShaderValuePtr, ConversionInfo.ShaderValueSize}, DummyBufferList }))
831           Возвращает false
835     Иначе
838       Объявляет — const FOptimusDataTypeHandle DataType = ConversionInfo.PropertyInfo.DataType;
840       Вызывает check(ConversionInfo.ShaderValueSize <= ConversionInfo.ShaderValueInlineSize)
842       Если (!ConversionInfo.PropertyInfo.ConvertFunc( { PropertyRawValue, Property->GetSize() }, { { OutShaderValue.ShaderValue.GetData() + ConversionInfo.ShaderValueOffset, ConversionInfo.ShaderValueSize }, { OutShaderValue.ArrayList.GetData() + ConversionInfo.ArrayIndex, DataType->GetNumArrays() } }))
858         Возвращает false
862   Возвращает true
864 Возвращает false
```

<a id="sym-58105"></a>

## FOptimusDataTypeRegistry::RegisterStructType::__anon431ad9441102

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 867 · function

```
FOptimusDataTypeRegistry::RegisterStructType::__anon431ad9441102(FOptimusDataType& InDataType)
```

Лямбда AST · строки 867–876

```
867 Захват лямбды — [&]
868 Записывает в InDataType.TypeName значение TypeName
869 Записывает в InDataType.DisplayName значение DisplayName
870 Записывает в InDataType.ShaderValueType значение ShaderValueType
871 Записывает в InDataType.ShaderValueSize значение ExpectedShaderValueSize
872 Записывает в InDataType.TypeCategory значение FName(TEXT("struct"))
873 Записывает в InDataType.TypeObject значение InStructType
874 Записывает в InDataType.UsageFlags значение UsageFlags
875 Обновляет InDataType.TypeFlags операцией |= с EOptimusDataTypeFlags::IsStructType
```

<a id="sym-58106"></a>

## FOptimusDataTypeRegistry::RegisterStructType::__anon431ad9441202

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 886 · function

```
FOptimusDataTypeRegistry::RegisterStructType::__anon431ad9441202(FOptimusDataType& InDataType)
```

Лямбда AST · строки 886–893

```
886 Захват лямбды — [&]
887 Записывает в InDataType.TypeName значение TypeName
888 Записывает в InDataType.DisplayName значение DisplayName
889 Записывает в InDataType.TypeCategory значение FName(TEXT("struct"))
890 Записывает в InDataType.TypeObject значение InStructType
891 Записывает в InDataType.UsageFlags значение UsageFlags
892 Обновляет InDataType.TypeFlags операцией |= с EOptimusDataTypeFlags::IsStructType
```

<a id="sym-58107"></a>

## FOptimusDataTypeRegistry::RegisterArrayTypeIfApplicable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 901 · function

```
bool FOptimusDataTypeRegistry::RegisterArrayTypeIfApplicable(FOptimusDataTypeHandle InElementDataType)
```

AST · строки 901–1017

```
903 Вызывает check(InElementDataType.IsValid())
905 Если (!EnumHasAnyFlags(InElementDataType->UsageFlags, EOptimusDataTypeUsageFlags::Variable | EOptimusDataTypeUsageFlags::Property))
907   Возвращает false
911 Если (InElementDataType->GetNumArrays() != 0)
913   Возвращает false
916 Объявляет — PropertyCreateFuncT ElementPropertyCreateFunc = FindPropertyCreateFunc(InElementDataType->TypeName);
917 Объявляет — PropertyCreateFuncT ArrayPropertyCreateFunc = [ElementPropertyCreateFunc](FFieldVariant InScope, FName InName) -> FProperty* { FArrayProperty* ArrayProperty = new FArrayProperty(InScope, InName); ArrayProperty->Inner = ElementPropertyCreateFunc(ArrayProperty, TEXT("Inner")); return ArrayProperty; };
925 Объявляет — PropertyValueConvertFuncT ArrayPropertyValueConvertFunc;
926 Объявляет — TArray<FArrayMetadata> ArrayMetadata;
927 Объявляет — FShaderValueTypeHandle ArrayShaderType;
928 Если (InElementDataType->ShaderValueType.IsValid())
931   Объявляет — FOptimusDataTypeHandle InnerDataTypeForStructuredBuffer = GetArrayElementDataTypeForStructuredBuffer(InElementDataType);
933   Если (!ensureMsgf(InnerDataTypeForStructuredBuffer.IsValid(), TEXT("Cannot find matching element type for array type registration: %s"), *(InElementDataType->TypeName.ToString())))
935     Возвращает false
937   Вызывает check(InnerDataTypeForStructuredBuffer->ShaderValueSize >= InElementDataType->ShaderValueSize)
939   Записывает в ArrayShaderType значение FShaderValueType::MakeDynamicArrayType(InnerDataTypeForStructuredBuffer->ShaderValueType)
941   Объявляет — PropertyValueConvertFuncT ElementPropertyValueConvertFunc = FindPropertyValueConvertFunc(InnerDataTypeForStructuredBuffer->TypeName);
942   Вызывает check(ElementPropertyValueConvertFunc)
943   Объявляет — int32 ElementShaderValueSize = InnerDataTypeForStructuredBuffer->ShaderValueSize;
946   Вызывает check(InnerDataTypeForStructuredBuffer->GetNumArrays() == 0)
948   Записывает в ArrayPropertyValueConvertFunc значение [ ArrayPropertyCreateFunc, ElementShaderValueSize, ElementPropertyValueConvertFunc ] ( TArrayView<const uint8> InRawValue, FShaderValueContainerView OutShaderValue ) -> bool { const TUniquePtr<FArrayProperty> LocalArrayProperty(CastField<FArrayProperty>(ArrayPropertyCreateFunc(nullptr, NAME_None))); const FArrayProperty* ArrayProperty = LocalArrayProperty.Get(); // Convert each element, store them in a separate buffer that is to be uploaded FScriptArrayHelper ArrayHelper(ArrayProperty, InRawValue.GetData()); TArray<uint8>& Buffer = OutShaderValue.ArrayList[0].ArrayOfValues; Buffer.Reset(); Buffer.AddZeroed(ElementShaderValueSize * ArrayHelper.Num()); for (int32 Index = 0; Index < ArrayHelper.Num(); Index++) { uint8* ElementPtr = ArrayHelper.GetRawPtr(Index); uint8* ShaderValuePtr = Buffer.GetData() + ElementShaderValueSize * Index; // Nested buffer is not possible TArray<FArrayShaderValue> DummyBufferList; if (!ElementPropertyValueConvertFunc( {ElementPtr, ArrayProperty->Inner->GetSize()}, { {ShaderValuePtr, ElementShaderValueSize}, DummyBufferList })) { return false; } } return true; }
987   Записывает в ArrayMetadata значение {{ElementShaderValueSize, 0}}
991 Объявляет — TSharedRef<FOptimusDataType> ArrayDataType = MakeShared<FOptimusDataType>();
993 Объявляет — const FTypeInfo Info { ArrayDataType, ArrayPropertyCreateFunc, ArrayPropertyValueConvertFunc, ArrayMetadata };
1002 Записывает в *ArrayDataType значение *InElementDataType
1003 Записывает в ArrayDataType->TypeName значение GetArrayTypeName(InElementDataType->TypeName)
1004 Записывает в ArrayDataType->DisplayName значение FText::FromString(InElementDataType->DisplayName.ToString() + TEXT(" Array"))
1005 Записывает в ArrayDataType->ShaderValueType значение ArrayShaderType
1007 Вызывает EnumRemoveFlags(ArrayDataType->UsageFlags, EOptimusDataTypeUsageFlags::Resource | EOptimusDataTypeUsageFlags::AnimAttributes | EOptimusDataTypeUsageFlags::PerBoneAnimAttribute)
1010 Записывает в ArrayDataType->ShaderValueSize значение 0
1013 Вызывает RegisteredTypes.Add(ArrayDataType->TypeName, Info)
1014 Вызывает RegistrationOrder.Add(ArrayDataType->TypeName)
1016 Возвращает true
```

<a id="sym-58108"></a>

## FOptimusDataTypeRegistry::RegisterArrayTypeIfApplicable::__anon431ad9441302

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 918 · function

```
FProperty * FOptimusDataTypeRegistry::RegisterArrayTypeIfApplicable::__anon431ad9441302(FFieldVariant InScope, FName InName)
```

Лямбда AST · строки 918–923

```
917 Захват лямбды — [ElementPropertyCreateFunc]
919 Объявляет — FArrayProperty* ArrayProperty = new FArrayProperty(InScope, InName);
920 Записывает в ArrayProperty->Inner значение ElementPropertyCreateFunc(ArrayProperty, TEXT("Inner"))
922 Возвращает ArrayProperty
```

<a id="sym-58109"></a>

## FOptimusDataTypeRegistry::RegisterArrayTypeIfApplicable::__anon431ad9441402

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 956 · function

```
bool FOptimusDataTypeRegistry::RegisterArrayTypeIfApplicable::__anon431ad9441402( TArrayView<const uint8> InRawValue, FShaderValueContainerView OutShaderValue )
```

Лямбда AST · строки 956–985

```
948 Захват лямбды — [ ArrayPropertyCreateFunc, ElementShaderValueSize, ElementPropertyValueConvertFunc ]
957 Объявляет — const TUniquePtr<FArrayProperty> LocalArrayProperty(CastField<FArrayProperty>(ArrayPropertyCreateFunc(nullptr, NAME_None)));
959 Объявляет — const FArrayProperty* ArrayProperty = LocalArrayProperty.Get();
961 Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, InRawValue.GetData());
962 Объявляет — TArray<uint8>& Buffer = OutShaderValue.ArrayList[0].ArrayOfValues;
963 Вызывает Buffer.Reset()
964 Вызывает Buffer.AddZeroed(ElementShaderValueSize * ArrayHelper.Num())
966 Цикл — for (int32 Index = 0; Index < ArrayHelper.Num(); Index++)
968   Объявляет — uint8* ElementPtr = ArrayHelper.GetRawPtr(Index);
969   Объявляет — uint8* ShaderValuePtr = Buffer.GetData() + ElementShaderValueSize * Index;
972   Объявляет — TArray<FArrayShaderValue> DummyBufferList;
974   Если (!ElementPropertyValueConvertFunc( {ElementPtr, ArrayProperty->Inner->GetSize()}, { {ShaderValuePtr, ElementShaderValueSize}, DummyBufferList }))
981     Возвращает false
984 Возвращает true
```

<a id="sym-58110"></a>

## FOptimusDataTypeRegistry::RefreshStructType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1019 · function

```
void FOptimusDataTypeRegistry::RefreshStructType(UUserDefinedStruct * InStructType)
```

AST · строки 1019–1028

```
1021 Объявляет — FName TypeName = GetTypeName(InStructType);
1022 Если (RegisteredTypes.Contains(TypeName))
1024   Вызывает UnregisterType(TypeName)
1025   Вызывает RegisterStructType(InStructType)
1026   Вызывает OnDataTypeChanged.Broadcast(TypeName)
```

<a id="sym-58111"></a>

## FOptimusDataTypeRegistry::RegisterType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1030 · function

```
bool FOptimusDataTypeRegistry::RegisterType(const FFieldClass & InFieldType,const FText & InDisplayName,FShaderValueTypeHandle InShaderValueType,PropertyCreateFuncT InPropertyCreateFunc,PropertyValueConvertFuncT InPropertyValueConvertFunc,FName InPinCategory,TOptional<FLinearColor> InPinColor,EOptimusDataTypeUsageFlags InUsageFlags)
```

AST · строки 1030–1057

```
1041 Возвращает RegisterType(GetTypeName(InFieldType), [&](FOptimusDataType& InDataType) { InDataType.TypeName = GetTypeName(InFieldType); InDataType.DisplayName = InDisplayName; InDataType.ShaderValueType = InShaderValueType; InDataType.ShaderValueSize = InShaderValueType.IsValid() ? InShaderValueType->GetResourceElementSize() : 0; InDataType.TypeCategory = InPinCategory; if (InPinColor.IsSet()) { InDataType.bHasCustomPinColor = true; InDataType.CustomPinColor = *InPinColor; } InDataType.UsageFlags = InUsageFlags; }, InPropertyCreateFunc, InPropertyValueConvertFunc )
```

<a id="sym-58112"></a>

## FOptimusDataTypeRegistry::RegisterType::__anon431ad9441502

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1041 · function

```
FOptimusDataTypeRegistry::RegisterType::__anon431ad9441502(FOptimusDataType& InDataType)
```

Лямбда AST · строки 1041–1053

```
1041 Захват лямбды — [&]
1042 Записывает в InDataType.TypeName значение GetTypeName(InFieldType)
1043 Записывает в InDataType.DisplayName значение InDisplayName
1044 Записывает в InDataType.ShaderValueType значение InShaderValueType
1045 Записывает в InDataType.ShaderValueSize значение InShaderValueType.IsValid() ? InShaderValueType->GetResourceElementSize() : 0
1046 Записывает в InDataType.TypeCategory значение InPinCategory
1047 Если (InPinColor.IsSet())
1049   Записывает в InDataType.bHasCustomPinColor значение true
1050   Записывает в InDataType.CustomPinColor значение *InPinColor
1052 Записывает в InDataType.UsageFlags значение InUsageFlags
```

<a id="sym-58113"></a>

## FOptimusDataTypeRegistry::RegisterType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1059 · function

```
bool FOptimusDataTypeRegistry::RegisterType(UScriptStruct * InStructType,FShaderValueTypeHandle InShaderValueType,TOptional<FLinearColor> InPinColor,bool bInShowElements,EOptimusDataTypeUsageFlags InUsageFlags)
```

AST · строки 1059–1074

```
1067 Ветка препроцессора — #if WITH_EDITOR
1068   Объявляет — FText DisplayName = InStructType->GetDisplayNameText();
1069   Ветка препроцессора — #else
1070     Объявляет — FText DisplayName = FText::FromName(InStructType->GetFName());
1073 Возвращает RegisterType(InStructType, DisplayName, InShaderValueType, InPinColor, bInShowElements, InUsageFlags)
```

<a id="sym-58114"></a>

## FOptimusDataTypeRegistry::RegisterType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1076 · function

```
bool FOptimusDataTypeRegistry::RegisterType(UScriptStruct * InStructType,const FText & InDisplayName,FShaderValueTypeHandle InShaderValueType,TOptional<FLinearColor> InPinColor,bool bInShowElements,EOptimusDataTypeUsageFlags InUsageFlags)
```

AST · строки 1076–1218

```
1085 Если (ensure(InStructType))
1088   Если (bInShowElements)
1090     Перебор — for (const FProperty* Property : TFieldRange<FProperty>(InStructType))
1092       Если (FindType(*Property) == nullptr)
1094         Вызывает UE_LOGF(LogOptimusCore, Error, "Found un-registered sub-element '%ls' when registering '%ls'", *(Property->GetClass()->GetName()), *InStructType->GetName())
1096         Возвращает false
1101   Объявляет — const FName TypeName = GetTypeName(InStructType);
1103   Объявляет — PropertyCreateFuncT PropertyCreateFunc;
1104   Объявляет — PropertyValueConvertFuncT PropertyValueConvertFunc;
1105   Объявляет — int32 ExpectedShaderValueSize = 0;
1107   Если (EnumHasAnyFlags(InUsageFlags, EOptimusDataTypeUsageFlags::Variable))
1109     Объявляет — const bool bIsHashable = IsStructHashable(InStructType);
1111     Записывает в PropertyCreateFunc значение [bIsHashable, InStructType](FFieldVariant InScope, FName InName) -> FProperty * { auto Property = new FStructProperty(InScope, InName); Property->Struct = InStructType; Property->SetElementSize(InStructType->GetStructureSize()); if (bIsHashable) { Property->SetPropertyFlags(CPF_HasGetValueTypeHash); } return Property; }
1123     Операция — struct FPropertyConversionInfo { PropertyValueConvertFuncT ConversionFunc; int32 PropertyOffset; int32 PropertySize; int32 ShaderValueSize; }
1131     Объявляет — TArray<FPropertyConversionInfo> ConversionEntries;
1132     Объявляет — int32 ExpectedPropertySize = InStructType->GetCppStructOps()->GetSize();
1134     Перебор — for (const FProperty* Property : TFieldRange<FProperty>(InStructType))
1136       Объявляет — FOptimusDataTypeHandle TypeHandle = FindType(*Property);
1137       Если (!TypeHandle.IsValid())
1139         Вызывает UE_LOGF(LogOptimusCore, Error, "Found un-registered sub-element '%ls' when converting '%ls'", *(Property->GetClass()->GetName()), *InStructType->GetName())
1141         Возвращает false
1144       Объявляет — FPropertyConversionInfo ConversionInfo;
1146       Записывает в ConversionInfo.ConversionFunc значение FindPropertyValueConvertFunc(TypeHandle->TypeName)
1147       Если (!ConversionInfo.ConversionFunc)
1149         Вызывает UE_LOGF(LogOptimusCore, Error, "Sub-element '%ls' has no conversion when converting '%ls'", *(Property->GetClass()->GetName()), *InStructType->GetName())
1151         Возвращает false
1154       Записывает в ConversionInfo.PropertyOffset значение Property->GetOffset_ForInternal()
1155       Записывает в ConversionInfo.PropertySize значение Property->GetSize()
1156       Записывает в ConversionInfo.ShaderValueSize значение TypeHandle->ShaderValueSize
1158       Обновляет ExpectedShaderValueSize операцией += с ConversionInfo.ShaderValueSize
1160       Вызывает ConversionEntries.Add(ConversionInfo)
1163     Записывает в PropertyValueConvertFunc значение [ConversionEntries, ExpectedPropertySize, ExpectedShaderValueSize]( TArrayView<const uint8> InRawValue, FShaderValueContainerView OutShaderValue ) -> bool { // we can be copying a smaller property into a larger shader side array element // for example, FVector3 -> StructuredBuffer<float4>, see special logic in RegisterStructType if (ensure(InRawValue.Num() <= ExpectedPropertySize) && ensure(OutShaderValue.ShaderValue.Num() == ExpectedShaderValueSize)) { uint8* ShaderValuePtr = OutShaderValue.ShaderValue.GetData(); for (const FPropertyConversionInfo& ConversionInfo: ConversionEntries) { if (ConversionInfo.PropertyOffset + ConversionInfo.PropertySize <= InRawValue.Num()) { TArrayView<const uint8> PropertyData(InRawValue.GetData() + ConversionInfo.PropertyOffset, ConversionInfo.PropertySize); TArrayView<uint8> ShaderValueData(ShaderValuePtr, ConversionInfo.ShaderValueSize); if (!ConversionInfo.ConversionFunc(PropertyData, ShaderValueData)) { return false; } ShaderValuePtr += ConversionInfo.ShaderValueSize; } } return true; } return false; }
1194   Возвращает RegisterType(TypeName, [&](FOptimusDataType& InDataType) { InDataType.TypeName = TypeName; InDataType.DisplayName = InDisplayName; InDataType.ShaderValueType = InShaderValueType; InDataType.ShaderValueSize = ExpectedShaderValueSize; InDataType.TypeCategory = FName(TEXT("struct")); InDataType.TypeObject = InStructType; if (InPinColor.IsSet()) { InDataType.bHasCustomPinColor = true; InDataType.CustomPinColor = *InPinColor; } InDataType.UsageFlags = InUsageFlags; InDataType.TypeFlags |= EOptimusDataTypeFlags::IsStructType; if (bInShowElements) { InDataType.TypeFlags |= EOptimusDataTypeFlags::ShowElements; } }, PropertyCreateFunc, PropertyValueConvertFunc)
1214 Иначе
1216   Возвращает false
```

<a id="sym-58115"></a>

## FOptimusDataTypeRegistry::RegisterType::__anon431ad9441602

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1112 · function

```
FProperty * FOptimusDataTypeRegistry::RegisterType::__anon431ad9441602(FFieldVariant InScope, FName InName)
```

Лямбда AST · строки 1112–1121

```
1111 Захват лямбды — [bIsHashable, InStructType]
1113 Объявляет — auto Property = new FStructProperty(InScope, InName);
1114 Записывает в Property->Struct значение InStructType
1115 Вызывает Property->SetElementSize(InStructType->GetStructureSize())
1116 Если (bIsHashable)
1118   Вызывает Property->SetPropertyFlags(CPF_HasGetValueTypeHash)
1120 Возвращает Property
```

<a id="sym-58116"></a>

## FOptimusDataTypeRegistry::RegisterType::__anon431ad9441702

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1167 · function

```
bool FOptimusDataTypeRegistry::RegisterType::__anon431ad9441702( TArrayView<const uint8> InRawValue, FShaderValueContainerView OutShaderValue )
```

Лямбда AST · строки 1167–1191

```
1163 Захват лямбды — [ConversionEntries, ExpectedPropertySize, ExpectedShaderValueSize]
1170 Если (ensure(InRawValue.Num() <= ExpectedPropertySize) && ensure(OutShaderValue.ShaderValue.Num() == ExpectedShaderValueSize))
1173   Объявляет — uint8* ShaderValuePtr = OutShaderValue.ShaderValue.GetData();
1174   Перебор — for (const FPropertyConversionInfo& ConversionInfo: ConversionEntries)
1176     Если (ConversionInfo.PropertyOffset + ConversionInfo.PropertySize <= InRawValue.Num())
1178       Объявляет — TArrayView<const uint8> PropertyData(InRawValue.GetData() + ConversionInfo.PropertyOffset, ConversionInfo.PropertySize);
1179       Объявляет — TArrayView<uint8> ShaderValueData(ShaderValuePtr, ConversionInfo.ShaderValueSize);
1180       Если (!ConversionInfo.ConversionFunc(PropertyData, ShaderValueData))
1182         Возвращает false
1185       Обновляет ShaderValuePtr операцией += с ConversionInfo.ShaderValueSize
1188   Возвращает true
1190 Возвращает false
```

<a id="sym-58117"></a>

## FOptimusDataTypeRegistry::RegisterType::__anon431ad9441802

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1194 · function

```
FOptimusDataTypeRegistry::RegisterType::__anon431ad9441802(FOptimusDataType& InDataType)
```

Лямбда AST · строки 1194–1212

```
1194 Захват лямбды — [&]
1195 Записывает в InDataType.TypeName значение TypeName
1196 Записывает в InDataType.DisplayName значение InDisplayName
1197 Записывает в InDataType.ShaderValueType значение InShaderValueType
1198 Записывает в InDataType.ShaderValueSize значение ExpectedShaderValueSize
1199 Записывает в InDataType.TypeCategory значение FName(TEXT("struct"))
1200 Записывает в InDataType.TypeObject значение InStructType
1201 Если (InPinColor.IsSet())
1203   Записывает в InDataType.bHasCustomPinColor значение true
1204   Записывает в InDataType.CustomPinColor значение *InPinColor
1206 Записывает в InDataType.UsageFlags значение InUsageFlags
1207 Обновляет InDataType.TypeFlags операцией |= с EOptimusDataTypeFlags::IsStructType
1208 Если (bInShowElements)
1210   Обновляет InDataType.TypeFlags операцией |= с EOptimusDataTypeFlags::ShowElements
```

<a id="sym-58118"></a>

## FOptimusDataTypeRegistry::RegisterType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1220 · function

```
bool FOptimusDataTypeRegistry::RegisterType(UScriptStruct * InStructType,FShaderValueTypeHandle InShaderValueType,PropertyValueConvertFuncT InPropertyValueConvertFunc,TOptional<FLinearColor> InPinColor,bool bInShowElements,EOptimusDataTypeUsageFlags InUsageFlags)
```

AST · строки 1220–1235

```
1228 Ветка препроцессора — #if WITH_EDITOR
1229   Объявляет — FText DisplayName = InStructType->GetDisplayNameText();
1230   Ветка препроцессора — #else
1231     Объявляет — FText DisplayName = FText::FromName(InStructType->GetFName());
1234 Возвращает RegisterType(InStructType, DisplayName, InShaderValueType, InPropertyValueConvertFunc, InPinColor, bInShowElements, InUsageFlags)
```

<a id="sym-58119"></a>

## FOptimusDataTypeRegistry::RegisterType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1237 · function

```
bool FOptimusDataTypeRegistry::RegisterType(UScriptStruct * InStructType,const FText & InDisplayName,FShaderValueTypeHandle InShaderValueType,PropertyValueConvertFuncT InPropertyValueConvertFunc,TOptional<FLinearColor> InPinColor,bool bInShowElements,EOptimusDataTypeUsageFlags InUsageFlags)
```

AST · строки 1237–1308

```
1246 Если (ensure(InStructType))
1249   Если (bInShowElements)
1251     Перебор — for (const FProperty* Property : TFieldRange<FProperty>(InStructType))
1253       Если (FindType(*Property) == nullptr)
1255         Вызывает UE_LOGF(LogOptimusCore, Error, "Found un-registered sub-element '%ls' when registering '%ls'", *(Property->GetClass()->GetName()), *InStructType->GetName())
1257         Возвращает false
1262   Объявляет — const FName TypeName = GetTypeName(InStructType);
1264   Объявляет — PropertyCreateFuncT PropertyCreateFunc;
1265   Объявляет — const int32 ExpectedShaderValueSize = InShaderValueType->GetResourceElementSize();
1267   Если (EnumHasAnyFlags(InUsageFlags, EOptimusDataTypeUsageFlags::Variable))
1269     Объявляет — const bool bIsHashable = IsStructHashable(InStructType);
1271     Записывает в PropertyCreateFunc значение [bIsHashable, InStructType](FFieldVariant InScope, FName InName) -> FProperty * { FStructProperty* Property = new FStructProperty(InScope, InName); Property->Struct = InStructType; Property->SetElementSize(InStructType->GetStructureSize()); if (bIsHashable) { Property->SetPropertyFlags(CPF_HasGetValueTypeHash); } return Property; }
1284   Возвращает RegisterType(TypeName, [&](FOptimusDataType& InDataType) { InDataType.TypeName = TypeName; InDataType.DisplayName = InDisplayName; InDataType.ShaderValueType = InShaderValueType; InDataType.ShaderValueSize = ExpectedShaderValueSize; InDataType.TypeCategory = FName(TEXT("struct")); InDataType.TypeObject = InStructType; if (InPinColor.IsSet()) { InDataType.bHasCustomPinColor = true; InDataType.CustomPinColor = *InPinColor; } InDataType.UsageFlags = InUsageFlags; InDataType.TypeFlags |= EOptimusDataTypeFlags::IsStructType; if (bInShowElements) { InDataType.TypeFlags |= EOptimusDataTypeFlags::ShowElements; } }, PropertyCreateFunc, InPropertyValueConvertFunc)
1304 Иначе
1306   Возвращает false
```

<a id="sym-58120"></a>

## FOptimusDataTypeRegistry::RegisterType::__anon431ad9441902

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1272 · function

```
FProperty * FOptimusDataTypeRegistry::RegisterType::__anon431ad9441902(FFieldVariant InScope, FName InName)
```

Лямбда AST · строки 1272–1281

```
1271 Захват лямбды — [bIsHashable, InStructType]
1273 Объявляет — FStructProperty* Property = new FStructProperty(InScope, InName);
1274 Записывает в Property->Struct значение InStructType
1275 Вызывает Property->SetElementSize(InStructType->GetStructureSize())
1276 Если (bIsHashable)
1278   Вызывает Property->SetPropertyFlags(CPF_HasGetValueTypeHash)
1280 Возвращает Property
```

<a id="sym-58121"></a>

## FOptimusDataTypeRegistry::RegisterType::__anon431ad9441a02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1284 · function

```
FOptimusDataTypeRegistry::RegisterType::__anon431ad9441a02(FOptimusDataType& InDataType)
```

Лямбда AST · строки 1284–1302

```
1284 Захват лямбды — [&]
1285 Записывает в InDataType.TypeName значение TypeName
1286 Записывает в InDataType.DisplayName значение InDisplayName
1287 Записывает в InDataType.ShaderValueType значение InShaderValueType
1288 Записывает в InDataType.ShaderValueSize значение ExpectedShaderValueSize
1289 Записывает в InDataType.TypeCategory значение FName(TEXT("struct"))
1290 Записывает в InDataType.TypeObject значение InStructType
1291 Если (InPinColor.IsSet())
1293   Записывает в InDataType.bHasCustomPinColor значение true
1294   Записывает в InDataType.CustomPinColor значение *InPinColor
1296 Записывает в InDataType.UsageFlags значение InUsageFlags
1297 Обновляет InDataType.TypeFlags операцией |= с EOptimusDataTypeFlags::IsStructType
1298 Если (bInShowElements)
1300   Обновляет InDataType.TypeFlags операцией |= с EOptimusDataTypeFlags::ShowElements
```

<a id="sym-58122"></a>

## FOptimusDataTypeRegistry::RegisterType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1311 · function

```
bool FOptimusDataTypeRegistry::RegisterType(UScriptStruct * InStructType,const FText & InDisplayName,TOptional<FLinearColor> InPinColor,EOptimusDataTypeUsageFlags InUsageFlags)
```

AST · строки 1311–1357

```
1318 Если (ensure(InStructType))
1320   Объявляет — const FName TypeName = GetTypeName(InStructType);
1322   Объявляет — PropertyCreateFuncT PropertyCreateFunc;
1323   Если (EnumHasAnyFlags(InUsageFlags, EOptimusDataTypeUsageFlags::Variable))
1325     Объявляет — const bool bIsHashable = IsStructHashable(InStructType);
1327     Записывает в PropertyCreateFunc значение [bIsHashable, InStructType](FFieldVariant InScope, FName InName) -> FProperty* { FStructProperty* Property = new FStructProperty(InScope, InName); Property->Struct = InStructType; Property->SetElementSize(InStructType->GetStructureSize()); if (bIsHashable) { Property->SetPropertyFlags(CPF_HasGetValueTypeHash); } return Property; }
1339   Возвращает RegisterType(TypeName, [&](FOptimusDataType& InDataType) { InDataType.TypeName = TypeName; InDataType.DisplayName = InDisplayName; InDataType.TypeCategory = FName(TEXT("struct")); InDataType.TypeObject = InStructType; InDataType.bHasCustomPinColor = true; if (InPinColor.IsSet()) { InDataType.bHasCustomPinColor = true; InDataType.CustomPinColor = *InPinColor; } InDataType.UsageFlags = InUsageFlags; }, PropertyCreateFunc)
1353 Иначе
1355   Возвращает false
```

<a id="sym-58123"></a>

## FOptimusDataTypeRegistry::RegisterType::__anon431ad9441b02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1327 · function

```
FProperty * FOptimusDataTypeRegistry::RegisterType::__anon431ad9441b02(FFieldVariant InScope, FName InName)
```

Лямбда AST · строки 1327–1336

```
1327 Захват лямбды — [bIsHashable, InStructType]
1328 Объявляет — FStructProperty* Property = new FStructProperty(InScope, InName);
1329 Записывает в Property->Struct значение InStructType
1330 Вызывает Property->SetElementSize(InStructType->GetStructureSize())
1331 Если (bIsHashable)
1333   Вызывает Property->SetPropertyFlags(CPF_HasGetValueTypeHash)
1335 Возвращает Property
```

<a id="sym-58124"></a>

## FOptimusDataTypeRegistry::RegisterType::__anon431ad9441c02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1339 · function

```
FOptimusDataTypeRegistry::RegisterType::__anon431ad9441c02(FOptimusDataType& InDataType)
```

Лямбда AST · строки 1339–1351

```
1339 Захват лямбды — [&]
1340 Записывает в InDataType.TypeName значение TypeName
1341 Записывает в InDataType.DisplayName значение InDisplayName
1342 Записывает в InDataType.TypeCategory значение FName(TEXT("struct"))
1343 Записывает в InDataType.TypeObject значение InStructType
1344 Записывает в InDataType.bHasCustomPinColor значение true
1345 Если (InPinColor.IsSet())
1347   Записывает в InDataType.bHasCustomPinColor значение true
1348   Записывает в InDataType.CustomPinColor значение *InPinColor
1350 Записывает в InDataType.UsageFlags значение InUsageFlags
```

<a id="sym-58125"></a>

## FOptimusDataTypeRegistry::RegisterType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1360 · function

```
bool FOptimusDataTypeRegistry::RegisterType(UClass * InClassType,const FText & InDisplayName,TOptional<FLinearColor> InPinColor,EOptimusDataTypeUsageFlags InUsageFlags)
```

AST · строки 1360–1400

```
1367 Если (ensure(InClassType))
1369   Объявляет — const FName TypeName(*FString::Printf(TEXT("U%s"), *InClassType->GetName()));
1371   Объявляет — PropertyCreateFuncT PropertyCreateFunc;
1372   Если (EnumHasAnyFlags(InUsageFlags, EOptimusDataTypeUsageFlags::Variable))
1374     Записывает в PropertyCreateFunc значение [InClassType](FFieldVariant InScope, FName InName) -> FProperty* { FObjectProperty* Property = new FObjectProperty(InScope, InName); Property->SetPropertyClass(InClassType); Property->SetPropertyFlags(CPF_HasGetValueTypeHash); return Property; }
1382   Возвращает RegisterType(TypeName, [&](FOptimusDataType& InDataType) { InDataType.TypeName = TypeName; InDataType.DisplayName = InDisplayName; InDataType.TypeCategory = FName(TEXT("object")); InDataType.TypeObject = InClassType; InDataType.bHasCustomPinColor = true; if (InPinColor.IsSet()) { InDataType.bHasCustomPinColor = true; InDataType.CustomPinColor = *InPinColor; } InDataType.UsageFlags = InUsageFlags; }, PropertyCreateFunc)
1396 Иначе
1398   Возвращает false
```

<a id="sym-58126"></a>

## FOptimusDataTypeRegistry::RegisterType::__anon431ad9441d02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1374 · function

```
FProperty * FOptimusDataTypeRegistry::RegisterType::__anon431ad9441d02(FFieldVariant InScope, FName InName)
```

Лямбда AST · строки 1374–1379

```
1374 Захват лямбды — [InClassType]
1375 Объявляет — FObjectProperty* Property = new FObjectProperty(InScope, InName);
1376 Вызывает Property->SetPropertyClass(InClassType)
1377 Вызывает Property->SetPropertyFlags(CPF_HasGetValueTypeHash)
1378 Возвращает Property
```

<a id="sym-58127"></a>

## FOptimusDataTypeRegistry::RegisterType::__anon431ad9441e02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1382 · function

```
FOptimusDataTypeRegistry::RegisterType::__anon431ad9441e02(FOptimusDataType& InDataType)
```

Лямбда AST · строки 1382–1394

```
1382 Захват лямбды — [&]
1383 Записывает в InDataType.TypeName значение TypeName
1384 Записывает в InDataType.DisplayName значение InDisplayName
1385 Записывает в InDataType.TypeCategory значение FName(TEXT("object"))
1386 Записывает в InDataType.TypeObject значение InClassType
1387 Записывает в InDataType.bHasCustomPinColor значение true
1388 Если (InPinColor.IsSet())
1390   Записывает в InDataType.bHasCustomPinColor значение true
1391   Записывает в InDataType.CustomPinColor значение *InPinColor
1393 Записывает в InDataType.UsageFlags значение InUsageFlags
```

<a id="sym-58128"></a>

## FOptimusDataTypeRegistry::RegisterType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1403 · function

```
bool FOptimusDataTypeRegistry::RegisterType(FName InTypeName,const FText & InDisplayName,FShaderValueTypeHandle InShaderValueType,FName InPinCategory,UObject * InPinSubCategory,FLinearColor InPinColor,EOptimusDataTypeUsageFlags InUsageFlags)
```

AST · строки 1403–1430

```
1413 Если (EnumHasAnyFlags(InUsageFlags, EOptimusDataTypeUsageFlags::Variable))
1415   Вызывает UE_LOGF(LogOptimusCore, Error, "Can't register '%ls' for use in variables when there is no associated native type.", *InTypeName.ToString())
1416   Возвращает false
1419 Возвращает RegisterType(InTypeName, [&](FOptimusDataType& InDataType) { InDataType.TypeName = InTypeName; InDataType.DisplayName = InDisplayName; InDataType.ShaderValueType = InShaderValueType; InDataType.ShaderValueSize = InShaderValueType->GetResourceElementSize(); InDataType.TypeCategory = InPinCategory; InDataType.TypeObject = InPinSubCategory; InDataType.bHasCustomPinColor = true; InDataType.CustomPinColor = InPinColor; InDataType.UsageFlags = InUsageFlags; })
```

<a id="sym-58129"></a>

## FOptimusDataTypeRegistry::RegisterType::__anon431ad9441f02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1419 · function

```
FOptimusDataTypeRegistry::RegisterType::__anon431ad9441f02(FOptimusDataType& InDataType)
```

Лямбда AST · строки 1419–1429

```
1419 Захват лямбды — [&]
1420 Записывает в InDataType.TypeName значение InTypeName
1421 Записывает в InDataType.DisplayName значение InDisplayName
1422 Записывает в InDataType.ShaderValueType значение InShaderValueType
1423 Записывает в InDataType.ShaderValueSize значение InShaderValueType->GetResourceElementSize()
1424 Записывает в InDataType.TypeCategory значение InPinCategory
1425 Записывает в InDataType.TypeObject значение InPinSubCategory
1426 Записывает в InDataType.bHasCustomPinColor значение true
1427 Записывает в InDataType.CustomPinColor значение InPinColor
1428 Записывает в InDataType.UsageFlags значение InUsageFlags
```

<a id="sym-58130"></a>

## FOptimusDataTypeRegistry::GetAllTypes

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1433 · function

```
TArray<FOptimusDataTypeHandle> FOptimusDataTypeRegistry::GetAllTypes() const
```

AST · строки 1433–1441

```
1435 Объявляет — TArray<FOptimusDataTypeHandle> Result;
1436 Перебор — for (const FName& TypeName : RegistrationOrder)
1438   Вызывает Result.Add(RegisteredTypes[TypeName].DataType)
1440 Возвращает Result
```

<a id="sym-58131"></a>

## FOptimusDataTypeRegistry::FindType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1444 · function

```
FOptimusDataTypeHandle FOptimusDataTypeRegistry::FindType(const FProperty & InProperty) const
```

AST · строки 1444–1482

```
1446 Если (const FStructProperty* StructProperty = CastField<const FStructProperty>(&InProperty))
1448   Объявляет — const FName TypeName = GetTypeName(StructProperty->Struct);
1449   Возвращает FindType(TypeName)
1451 Иначе
1451   Если (const FObjectProperty* ObjectProperty = CastField<const FObjectProperty>(&InProperty))
1453     Объявляет — const FName TypeName(*FString::Printf(TEXT("U%s"), *ObjectProperty->PropertyClass->GetName()));
1454     Возвращает FindType(TypeName)
1456   Иначе
1456     Если (const FArrayProperty* ArrayProperty = CastField<const FArrayProperty>(&InProperty))
1458       Объявляет — const FProperty* PropertyForType = ArrayProperty->Inner;
1459       Возвращает FindArrayType(*PropertyForType)
1461     Иначе
1463       Возвращает FindType(*InProperty.GetClass())
1466 Ветка препроцессора — #if 0
1467   Объявляет — const FProperty* PropertyForType = &InProperty;
1468   Объявляет — const FArrayProperty* ArrayProperty = CastField<const FArrayProperty>(PropertyForType);
1469   Если (ArrayProperty)
1471     Записывает в PropertyForType значение ArrayProperty->Inner
1473   Иначе
1473     Если (const FEnumProperty* EnumProperty = CastField<const FEnumProperty>(PropertyForType))
1475       Записывает в TypeClass значение EnumProperty->GetEnum()->GetClass()
1477     Иначе
1477       Если (const FByteProperty* ByteProperty = CastField<const FByteProperty>(PropertyForType))
1479         Записывает в TypeClass значение ByteProperty->Enum->GetClass()
```

<a id="sym-58132"></a>

## FOptimusDataTypeRegistry::FindArrayType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1484 · function

```
FOptimusDataTypeHandle FOptimusDataTypeRegistry::FindArrayType(const FProperty & InProperty) const
```

AST · строки 1484–1492

```
1486 Если (FOptimusDataTypeHandle Type = FindType(InProperty))
1488   Возвращает FindType(GetArrayTypeName(Type->TypeName))
1491 Возвращает {}
```

<a id="sym-58133"></a>

## FOptimusDataTypeRegistry::FindType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1495 · function

```
FOptimusDataTypeHandle FOptimusDataTypeRegistry::FindType(const FFieldClass & InFieldType) const
```

AST · строки 1495–1498

```
1497 Возвращает FindType(InFieldType.GetFName())
```

<a id="sym-58134"></a>

## FOptimusDataTypeRegistry::FindArrayType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1500 · function

```
FOptimusDataTypeHandle FOptimusDataTypeRegistry::FindArrayType(const FFieldClass & InFieldType) const
```

AST · строки 1500–1508

```
1502 Если (FOptimusDataTypeHandle Type = FindType(InFieldType))
1504   Возвращает FindType(GetArrayTypeName(Type->TypeName))
1507 Возвращает {}
```

<a id="sym-58135"></a>

## FOptimusDataTypeRegistry::FindType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1511 · function

```
FOptimusDataTypeHandle FOptimusDataTypeRegistry::FindType(const UClass & InClassType) const
```

AST · строки 1511–1515

```
1513 Объявляет — const FName TypeName(*FString::Printf(TEXT("U%s"), *InClassType.GetName()));
1514 Возвращает FindType(TypeName)
```

<a id="sym-58136"></a>

## FOptimusDataTypeRegistry::FindArrayType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1517 · function

```
FOptimusDataTypeHandle FOptimusDataTypeRegistry::FindArrayType(const UClass & InClassType) const
```

AST · строки 1517–1525

```
1519 Если (FOptimusDataTypeHandle Type = FindType(InClassType))
1521   Возвращает FindType(GetArrayTypeName(Type->TypeName))
1524 Возвращает {}
```

<a id="sym-58137"></a>

## FOptimusDataTypeRegistry::FindType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1528 · function

```
FOptimusDataTypeHandle FOptimusDataTypeRegistry::FindType(FName InTypeName) const
```

AST · строки 1528–1532

```
1530 Объявляет — const FTypeInfo* InfoPtr = RegisteredTypes.Find(InTypeName);
1531 Возвращает InfoPtr ? InfoPtr->DataType : FOptimusDataTypeHandle()
```

<a id="sym-58138"></a>

## FOptimusDataTypeRegistry::FindArrayType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1534 · function

```
FOptimusDataTypeHandle FOptimusDataTypeRegistry::FindArrayType(FName InTypeName) const
```

AST · строки 1534–1537

```
1536 Возвращает FindType(GetArrayTypeName(InTypeName))
```

<a id="sym-58139"></a>

## FOptimusDataTypeRegistry::FindType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1539 · function

```
FOptimusDataTypeHandle FOptimusDataTypeRegistry::FindType(UScriptStruct * InStruct) const
```

AST · строки 1539–1542

```
1541 Возвращает FindType(GetTypeName(InStruct))
```

<a id="sym-58140"></a>

## FOptimusDataTypeRegistry::FindArrayType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1544 · function

```
FOptimusDataTypeHandle FOptimusDataTypeRegistry::FindArrayType(UScriptStruct * InStruct) const
```

AST · строки 1544–1547

```
1546 Возвращает FindArrayType(GetTypeName(InStruct))
```

<a id="sym-58141"></a>

## FOptimusDataTypeRegistry::FindType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1550 · function

```
FOptimusDataTypeHandle FOptimusDataTypeRegistry::FindType(FShaderValueTypeHandle InValueType) const
```

AST · строки 1550–1562

```
1552 Перебор — for (const FName& TypeName : RegistrationOrder)
1554   Объявляет — const FOptimusDataTypeHandle Handle = RegisteredTypes[TypeName].DataType;
1555   Если (Handle->ShaderValueType == InValueType)
1557     Возвращает Handle
1561 Возвращает {}
```

<a id="sym-58142"></a>

## FOptimusDataTypeRegistry::UnregisterAllTypes

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1565 · function

```
void FOptimusDataTypeRegistry::UnregisterAllTypes()
```

AST · строки 1565–1570

```
1567 Объявляет — FOptimusDataTypeRegistry& Registry = FOptimusDataTypeRegistry::Get();
1569 Вызывает Registry.RegisteredTypes.Reset()
```

<a id="sym-58143"></a>

## FOptimusDataTypeRegistry::RegisterEngineCallbacks

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1572 · function

```
void FOptimusDataTypeRegistry::RegisterEngineCallbacks()
```

AST · строки 1572–1582

```
1574 Если (FAssetRegistryModule* AssetRegistryModule = FModuleManager::GetModulePtr<FAssetRegistryModule>(TEXT("AssetRegistry")))
1576   Вызывает AssetRegistryModule->Get().OnFilesLoaded().AddRaw(&Get(), &FOptimusDataTypeRegistry::OnFilesLoaded)
1577   Вызывает AssetRegistryModule->Get().OnAssetRemoved().AddRaw(&Get(), &FOptimusDataTypeRegistry::OnAssetRemoved)
1578   Вызывает AssetRegistryModule->Get().OnAssetRenamed().AddRaw(&Get(), &FOptimusDataTypeRegistry::OnAssetRenamed)
1581 Вызывает UE::Anim::AttributeTypes::GetOnAttributeTypesChanged().AddRaw(&Get(), &FOptimusDataTypeRegistry::OnAnimationAttributeRegistryChanged)
```

<a id="sym-58144"></a>

## FOptimusDataTypeRegistry::UnregisterEngineCallbacks

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1584 · function

```
void FOptimusDataTypeRegistry::UnregisterEngineCallbacks()
```

AST · строки 1584–1594

```
1586 Если (FAssetRegistryModule* AssetRegistryModule = FModuleManager::GetModulePtr<FAssetRegistryModule>(TEXT("AssetRegistry")))
1588   Вызывает AssetRegistryModule->Get().OnFilesLoaded().RemoveAll(&Get())
1589   Вызывает AssetRegistryModule->Get().OnAssetRemoved().RemoveAll(&Get())
1590   Вызывает AssetRegistryModule->Get().OnAssetRenamed().RemoveAll(&Get())
1593 Вызывает UE::Anim::AttributeTypes::GetOnAttributeTypesChanged().RemoveAll(&Get())
```

<a id="sym-58145"></a>

## FOptimusDataTypeRegistry::FindPropertyCreateFunc

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1597 · function

```
FOptimusDataTypeRegistry::PropertyCreateFuncT FOptimusDataTypeRegistry::FindPropertyCreateFunc(FName InTypeName) const
```

AST · строки 1597–1609

```
1601 Объявляет — const FTypeInfo* InfoPtr = RegisteredTypes.Find(InTypeName);
1602 Если (!InfoPtr)
1604   Вызывает UE_LOGF(LogOptimusCore, Fatal, "CreateProperty: Invalid type name.")
1605   Возвращает nullptr
1608 Возвращает InfoPtr->PropertyCreateFunc
```

<a id="sym-58146"></a>

## FOptimusDataTypeRegistry::FOptimusDataTypeRegistry

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1611 · function

```
FOptimusDataTypeRegistry::FOptimusDataTypeRegistry()
```

AST · строки 1611–1613

```
1612 Пустое тело функции.
```

<a id="sym-58147"></a>

## FOptimusDataTypeRegistry::OnFilesLoaded

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1615 · function

```
void FOptimusDataTypeRegistry::OnFilesLoaded()
```

AST · строки 1615–1636

```
1617 Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> AttributeTypes = UE::Anim::AttributeTypes::GetRegisteredTypes();
1619 Перебор — for (TWeakObjectPtr<const UScriptStruct> Type : AttributeTypes)
1621   Объявляет — UScriptStruct* ScriptStruct = const_cast<UScriptStruct*>(Type.Get());
1623   Объявляет — TArray<UScriptStruct*> BuiltInAttributeTypeArray;
1624   Вызывает GetBuiltInAttributeTypes().GenerateValueArray(BuiltInAttributeTypeArray)
1626   Если (ScriptStruct && !BuiltInAttributeTypeArray.Contains(ScriptStruct))
1628     Объявляет — FOptimusDataTypeHandle DataType = FindType(ScriptStruct);
1630     Если (!DataType.IsValid())
1632       Вызывает RegisterStructType(ScriptStruct)
```

<a id="sym-58148"></a>

## FOptimusDataTypeRegistry::OnAssetRemoved

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1638 · function

```
void FOptimusDataTypeRegistry::OnAssetRemoved(const FAssetData & InAssetData)
```

AST · строки 1638–1645

```
1640 Если (InAssetData.AssetClassPath == UUserDefinedStruct::StaticClass()->GetClassPathName())
1643   Вызывает UnregisterType(GetTypeName(InAssetData))
```

<a id="sym-58149"></a>

## FOptimusDataTypeRegistry::OnAssetRenamed

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1647 · function

```
void FOptimusDataTypeRegistry::OnAssetRenamed(const FAssetData & InAssetData,const FString & InOldName)
```

AST · строки 1647–1661

```
1649 Если (UUserDefinedStruct* UserDefinedStruct = Cast<UUserDefinedStruct>(InAssetData.GetAsset()))
1651   Объявляет — FName TypeName = GetTypeName(UserDefinedStruct);
1653   Если (FOptimusDataTypeHandle DataTypeHandle = FindType(TypeName))
1655     Объявляет — FOptimusDataType* MutableDataType = const_cast<FOptimusDataType*>(DataTypeHandle.Get());
1656     Записывает в MutableDataType->DisplayName значение Optimus::GetTypeDisplayName(UserDefinedStruct)
1658     Вызывает OnDataTypeChanged.Broadcast(TypeName)
```

<a id="sym-58150"></a>

## FOptimusDataTypeRegistry::OnAnimationAttributeRegistryChanged

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1663 · function

```
void FOptimusDataTypeRegistry::OnAnimationAttributeRegistryChanged(const UScriptStruct * InScriptStruct,bool bIsAdded)
```

AST · строки 1663–1680

```
1666 Если (ensure(InScriptStruct) && ensure(InScriptStruct->IsA<UUserDefinedStruct>()))
1669   Объявляет — UScriptStruct* ScriptStruct = const_cast<UScriptStruct*>(InScriptStruct);
1670   Объявляет — FOptimusDataTypeHandle DataType = FindType(ScriptStruct);
1672   Если (bIsAdded)
1674     Если (!DataType.IsValid())
1676       Вызывает RegisterStructType(ScriptStruct)
```

<a id="sym-58151"></a>

## FOptimusDataTypeRegistry::FindPropertyValueConvertFunc

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1682 · function

```
FOptimusDataTypeRegistry::PropertyValueConvertFuncT FOptimusDataTypeRegistry::FindPropertyValueConvertFunc(FName InTypeName) const
```

AST · строки 1682–1694

```
1686 Объявляет — const FTypeInfo* InfoPtr = RegisteredTypes.Find(InTypeName);
1687 Если (!InfoPtr)
1689   Вызывает UE_LOGF(LogOptimusCore, Fatal, "CreateProperty: Invalid type name.")
1690   Возвращает nullptr
1693 Возвращает InfoPtr->PropertyValueConvertFunc
```

<a id="sym-58152"></a>

## FOptimusDataTypeRegistry::FindArrayMetadata

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1696 · function

```
TArray<FOptimusDataTypeRegistry::FArrayMetadata> FOptimusDataTypeRegistry::FindArrayMetadata(FName InTypeName) const
```

AST · строки 1696–1707

```
1699 Объявляет — const FTypeInfo* InfoPtr = RegisteredTypes.Find(InTypeName);
1700 Если (!InfoPtr)
1702   Вызывает UE_LOGF(LogOptimusCore, Fatal, "CreateProperty: Invalid type name.")
1703   Возвращает {}
1706 Возвращает InfoPtr->ArrayMetadata
```

<a id="sym-58153"></a>

## FOptimusDataTypeRegistry::FindAttributeType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1709 · function

```
UScriptStruct * FOptimusDataTypeRegistry::FindAttributeType(FName InTypeName) const
```

AST · строки 1709–1729

```
1711 Если (UScriptStruct* const* AttributeType = GetBuiltInAttributeTypes().Find(InTypeName))
1713   Возвращает *AttributeType
1716 Объявляет — const FTypeInfo* InfoPtr = RegisteredTypes.Find(InTypeName);
1717 Если (!InfoPtr)
1719   Вызывает UE_LOGF(LogOptimusCore, Fatal, "CreateProperty: Invalid type name.")
1720   Возвращает nullptr
1723 Если (ensure(EnumHasAnyFlags(InfoPtr->DataType->UsageFlags, EOptimusDataTypeUsageFlags::AnimAttributes)))
1725   Возвращает Cast<UScriptStruct>(InfoPtr->DataType->TypeObject)
1728 Возвращает nullptr
```

<a id="sym-58154"></a>

## FOptimusDataTypeRegistry::GetAllTypesWithAtomicSupport

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1731 · function

```
TArray<FOptimusDataTypeHandle> FOptimusDataTypeRegistry::GetAllTypesWithAtomicSupport() const
```

AST · строки 1731–1744

```
1733 Объявляет — TArray<FOptimusDataTypeHandle> Types;
1734 Перебор — for (FName TypeName : TypeWithAtomicSupport)
1736   Объявляет — FOptimusDataTypeHandle Type = FindType(TypeName);
1737   Если (Type.IsValid())
1739     Вызывает Types.Add(Type)
1743 Возвращает Types
```

<a id="sym-58155"></a>

## FOptimusDataTypeRegistry::DoesTypeSupportAtomic

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1746 · function

```
bool FOptimusDataTypeRegistry::DoesTypeSupportAtomic(FOptimusDataTypeHandle InType)
```

AST · строки 1746–1749

```
1748 Возвращает GetAllTypesWithAtomicSupport().Contains(InType)
```

<a id="sym-58156"></a>

## FOptimusDataTypeRegistry::GetOnDataTypeChanged

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1751 · function

```
FOptimusDataTypeRegistry::FOnDataTypeChanged & FOptimusDataTypeRegistry::GetOnDataTypeChanged()
```

Границы Ctags · строки 1751–1754

```
1753 Возвращает OnDataTypeChanged
```

<a id="sym-58157"></a>

## FOptimusDataTypeRegistry::AddReferencedObjects

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1756 · function

```
void FOptimusDataTypeRegistry::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 1756–1768

```
1758 Перебор — for (const TTuple<FName, FTypeInfo>& TypeItem: RegisteredTypes)
1760   Объявляет — TSharedPtr<FOptimusDataType> DataType = TypeItem.Value.DataType;
1762   Если (DataType->TypeObject.IsValid())
1764     Вызывает Collector.AddReferencedObject(DataType->TypeObject)
```

<a id="sym-58158"></a>

## FOptimusDataTypeRegistry::UnregisterType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDataTypeRegistry.cpp, строка 1770 · function

```
void FOptimusDataTypeRegistry::UnregisterType(FName InTypeName)
```

AST · строки 1770–1774

```
1772 Вызывает RegisteredTypes.Remove(InTypeName)
1773 Вызывает RegistrationOrder.Remove(InTypeName)
```

<a id="sym-58159"></a>

## UOptimusDeformer::UOptimusDeformer

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 78 · function

```
UOptimusDeformer::UOptimusDeformer()
```

AST · строки 78–91

```
80 Объявляет — UOptimusNodeGraph *UpdateGraph = CreateDefaultSubobject<UOptimusNodeGraph>(UOptimusNodeGraph::UpdateGraphName);
81 Вызывает UpdateGraph->SetGraphType(EOptimusNodeGraphType::Update)
82 Вызывает Graphs.Add(UpdateGraph)
84 Записывает в Bindings значение CreateDefaultSubobject<UOptimusComponentSourceBindingContainer>(TEXT("@Bindings"))
85 Записывает в Variables значение CreateDefaultSubobject<UOptimusVariableContainer>(TEXT("@Variables"))
86 Записывает в Resources значение CreateDefaultSubobject<UOptimusResourceContainer>(TEXT("@Resources"))
88 Ветка препроцессора — #if WITH_EDITOR
89   Вызывает FOptimusDataTypeRegistry::Get().GetOnDataTypeChanged().AddUObject(this, &UOptimusDeformer::OnDataTypeChanged)
```

<a id="sym-58160"></a>

## UOptimusDeformer::GetActionStack

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 94 · function

```
UOptimusActionStack * UOptimusDeformer::GetActionStack()
```

AST · строки 94–101

```
96 Если (ActionStack == nullptr)
98   Записывает в ActionStack значение NewObject<UOptimusActionStack>(this, TEXT("@ActionStack"))
100 Возвращает ActionStack
```

<a id="sym-58161"></a>

## UOptimusDeformer::AddSetupGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 104 · function

```
UOptimusNodeGraph * UOptimusDeformer::AddSetupGraph()
```

AST · строки 104–117

```
106 Объявляет — FOptimusNodeGraphAction_AddGraph* AddGraphAction = new FOptimusNodeGraphAction_AddGraph(GetCollectionPath(), EOptimusNodeGraphType::Setup, UOptimusNodeGraph::SetupGraphName, 0);
109 Если (GetActionStack()->RunAction(AddGraphAction))
111   Возвращает AddGraphAction->GetGraph(this)
113 Иначе
115   Возвращает nullptr
```

<a id="sym-58162"></a>

## UOptimusDeformer::AddTriggerGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 120 · function

```
UOptimusNodeGraph * UOptimusDeformer::AddTriggerGraph(const FString & InName)
```

AST · строки 120–138

```
122 Если (!UOptimusNodeGraph::IsValidUserGraphName(InName))
124   Возвращает nullptr
127 Объявляет — FOptimusNodeGraphAction_AddGraph* AddGraphAction = new FOptimusNodeGraphAction_AddGraph(GetCollectionPath(), EOptimusNodeGraphType::ExternalTrigger, *InName, INDEX_NONE);
130 Если (GetActionStack()->RunAction(AddGraphAction))
132   Возвращает AddGraphAction->GetGraph(this)
134 Иначе
136   Возвращает nullptr
```

<a id="sym-58163"></a>

## UOptimusDeformer::GetUpdateGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 141 · function

```
UOptimusNodeGraph * UOptimusDeformer::GetUpdateGraph() const
```

AST · строки 141–152

```
143 Перебор — for (UOptimusNodeGraph* Graph: Graphs)
145   Если (Graph->GetGraphType() == EOptimusNodeGraphType::Update)
147     Возвращает Graph
150 Вызывает UE_LOGF(LogOptimusCore, Fatal, "No upgrade graph on deformer (%ls).", *GetPathName())
151 Возвращает nullptr
```

<a id="sym-58164"></a>

## UOptimusDeformer::RemoveGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 155 · function

```
bool UOptimusDeformer::RemoveGraph(UOptimusNodeGraph * InGraph)
```

AST · строки 155–177

```
158 Если (InGraph->GetGraphType() == EOptimusNodeGraphType::SubGraph)
160   Объявляет — UOptimusNodeSubGraph* SubGraph = CastChecked<UOptimusNodeSubGraph>(InGraph);
161   Если (UOptimusNode* Node = GetSubGraphReferenceNode(SubGraph))
163     Объявляет — FOptimusActionScope ActionScope(*GetActionStack(), TEXT("Remove SubGraph"));
165     Вызывает Node->GetOwningGraph()->RemoveNode(Node)
166     Возвращает true
169   Возвращает false
172 Объявляет — FOptimusActionScope ActionScope(*GetActionStack(), TEXT("Remove Graph"));
173 Вызывает InGraph->RemoveNodes(InGraph->GetAllNodes())
174 Вызывает GetActionStack()->RunAction<FOptimusNodeGraphAction_RemoveGraph>(InGraph)
176 Возвращает true
```

<a id="sym-58165"></a>

## UOptimusDeformer::GetSubGraphReferenceNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 179 · function

```
UOptimusNode * UOptimusDeformer::GetSubGraphReferenceNode(const UOptimusNodeSubGraph * InSubGraph) const
```

AST · строки 179–194

```
181 Объявляет — UOptimusNode* UsedNode = nullptr;
183 Объявляет — TArray<UOptimusNode*> AllSubGraphNodes = GetAllNodesOfClass(UOptimusNode_SubGraphReference::StaticClass());
184 Перебор — for (UOptimusNode* Node: AllSubGraphNodes)
186   Объявляет — const UOptimusNode_SubGraphReference* SubGraphReference = Cast<UOptimusNode_SubGraphReference>(Node);
187   Если (SubGraphReference->GetReferencedSubGraph() == InSubGraph)
189     Записывает в UsedNode значение Node
190     Выходит из ближайшего цикла или switch — break;
193 Возвращает UsedNode
```

<a id="sym-58166"></a>

## UOptimusDeformer::GetFunctionGraphs

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 196 · function

```
TArray<UOptimusFunctionNodeGraph * > UOptimusDeformer::GetFunctionGraphs(FName InAccessSpecifier) const
```

AST · строки 196–215

```
198 Объявляет — TArray<UOptimusFunctionNodeGraph*> FunctionGraphs;
199 Перебор — for (UOptimusNodeGraph* Graph : Graphs)
201   Если (UOptimusFunctionNodeGraph* FunctionNodeGraph = Cast<UOptimusFunctionNodeGraph>(Graph))
203     Если (InAccessSpecifier.IsNone())
205       Вызывает FunctionGraphs.Add(FunctionNodeGraph)
207     Иначе
207       Если (FunctionNodeGraph->AccessSpecifier == InAccessSpecifier)
209         Вызывает FunctionGraphs.Add(FunctionNodeGraph)
214 Возвращает FunctionGraphs
```

<a id="sym-58167"></a>

## UOptimusDeformer::FindFunctionByGuid

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 217 · function

```
UOptimusFunctionNodeGraph * UOptimusDeformer::FindFunctionByGuid(FGuid InFunctionGraphGuid)
```

AST · строки 217–228

```
219 Перебор — for (UOptimusFunctionNodeGraph* FunctionNodeGraph : GetFunctionGraphs())
221   Если (FunctionNodeGraph->GetGuid() == InFunctionGraphGuid)
223     Возвращает FunctionNodeGraph
227 Возвращает nullptr
```

<a id="sym-58168"></a>

## UOptimusDeformer::AddVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 230 · function

```
UOptimusVariableDescription * UOptimusDeformer::AddVariable(FOptimusDataTypeRef InDataTypeRef,FName InName)
```

AST · строки 230–268

```
235 Если (InName.IsNone())
237   Записывает в InName значение DefaultVariableName
240 Если (!InDataTypeRef.IsValid())
243   Вызывает InDataTypeRef.Set(FOptimusDataTypeRegistry::Get().FindType(*FDoubleProperty::StaticClass()))
247 Объявляет — FOptimusDataTypeHandle DataType = InDataTypeRef.Resolve();
248 Если (!DataType.IsValid() || !EnumHasAnyFlags(DataType->UsageFlags, EOptimusDataTypeUsageFlags::Variable | EOptimusDataTypeUsageFlags::Property))
250   Вызывает UE_LOGF(LogOptimusCore, Error, "Invalid data type for variables.")
251   Возвращает nullptr
255 Записывает в InName значение Optimus::GetUniqueNameForScope(Variables, InName)
257 Объявляет — FOptimusVariableAction_AddVariable* AddVariabAction = new FOptimusVariableAction_AddVariable(InDataTypeRef, InName);
260 Если (GetActionStack()->RunAction(AddVariabAction))
262   Возвращает AddVariabAction->GetVariable(this)
264 Иначе
266   Возвращает nullptr
```

<a id="sym-58169"></a>

## UOptimusDeformer::RemoveVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 271 · function

```
bool UOptimusDeformer::RemoveVariable(UOptimusVariableDescription * InVariableDesc)
```

AST · строки 271–303

```
275 Если (!ensure(InVariableDesc))
277   Возвращает false
279 Если (InVariableDesc->GetOuter() != Variables)
281   Вызывает UE_LOGF(LogOptimusCore, Error, "Variable not owned by this deformer.")
282   Возвращает false
285 Объявляет — TMap<UOptimusNodeGraph*, TArray<UOptimusNode*>> NodesByGraph;
286 Перебор — for (UOptimusNode* Node: GetNodesUsingVariable(InVariableDesc))
288   Объявляет — UOptimusNode_GetVariable* VariableNode = Cast<UOptimusNode_GetVariable>(Node);
289   Вызывает NodesByGraph.FindOrAdd(VariableNode->GetOwningGraph()).Add(VariableNode)
292 Объявляет — FOptimusActionScope ActionScope(*GetActionStack(), TEXT("Remove Variable"));
294 Перебор — for (const TTuple<UOptimusNodeGraph*, TArray<UOptimusNode*>>& GraphNodes: NodesByGraph)
296   Объявляет — UOptimusNodeGraph* Graph = GraphNodes.Key;
297   Вызывает Graph->RemoveNodes(GraphNodes.Value)
300 Вызывает GetActionStack()->RunAction<FOptimusVariableAction_RemoveVariable>(InVariableDesc)
302 Возвращает true
```

<a id="sym-58170"></a>

## UOptimusDeformer::RenameVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 306 · function

```
bool UOptimusDeformer::RenameVariable(UOptimusVariableDescription * InVariableDesc,FName InNewName,bool bInForceChange)
```

AST · строки 306–358

```
312 Если (!ensure(InVariableDesc))
314   Возвращает false
316 Если (InVariableDesc->GetOuter() != Variables)
318   Вызывает UE_LOGF(LogOptimusCore, Error, "Variable not owned by this deformer.")
319   Возвращает false
321 Если (InNewName.IsNone())
323   Вызывает UE_LOGF(LogOptimusCore, Error, "Invalid resource name.")
324   Возвращает false
327 Если (!bInForceChange && InNewName == InVariableDesc->VariableName)
329   Возвращает true
333 Если (InNewName != InVariableDesc->VariableName)
335   Записывает в InNewName значение Optimus::GetUniqueNameForScope(Variables, InNewName)
338 Объявляет — FOptimusCompoundAction* Action = new FOptimusCompoundAction(TEXT("Rename Variable"));
340 Перебор — for (UOptimusNode* Node: GetNodesUsingVariable(InVariableDesc))
342   Объявляет — const UOptimusNode_GetVariable* VariableNode = Cast<UOptimusNode_GetVariable>(Node);
343   Если (ensure(VariableNode->GetPins().Num() == 1))
345     Вызывает Action->AddSubAction<FOptimusNodeAction_SetPinName>(VariableNode->GetPins()[0], InNewName)
349 Если (InNewName == InVariableDesc->VariableName)
351   Вызывает Notify(EOptimusGlobalNotifyType::VariableRenamed, InVariableDesc)
353 Иначе
355   Вызывает Action->AddSubAction<FOptimusVariableAction_RenameVariable>(InVariableDesc, InNewName)
357 Возвращает GetActionStack()->RunAction(Action)
```

<a id="sym-58171"></a>

## UOptimusDeformer::SetVariableDataType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 362 · function

```
bool UOptimusDeformer::SetVariableDataType(UOptimusVariableDescription * InVariableDesc,FOptimusDataTypeRef InDataType,bool bInForceChange)
```

AST · строки 362–441

```
368 Если (!ensure(InVariableDesc))
370   Возвращает false
372 Если (InVariableDesc->GetOuter() != Variables)
374   Вызывает UE_LOGF(LogOptimusCore, Error, "Resource not owned by this deformer.")
375   Возвращает false
378 Если (!InDataType.IsValid())
380   Вызывает UE_LOGF(LogOptimusCore, Error, "Invalid data type")
381   Возвращает false
384 Если (!bInForceChange && InDataType == InVariableDesc->DataType)
386   Возвращает true
389 Объявляет — FOptimusCompoundAction* Action = new FOptimusCompoundAction(TEXT("Set Variable Type"));
391 Объявляет — TSet<TTuple<UOptimusNodePin* /*OutputPin*/, UOptimusNodePin* /*InputPin*/>> Links;
393 Перебор — for (UOptimusNode* Node: GetNodesUsingVariable(InVariableDesc))
395   Объявляет — const UOptimusNode_GetVariable* VariableNode = CastChecked<UOptimusNode_GetVariable>(Node);
396   Если (ensure(VariableNode->GetPins().Num() == 1))
398     Объявляет — UOptimusNodePin* Pin = VariableNode->GetPins()[0];
401     Вызывает Action->AddSubAction<FOptimusNodeAction_SetPinType>(VariableNode->GetPins()[0], InDataType)
405     Объявляет — const UOptimusNodeGraph* Graph = Pin->GetOwningNode()->GetOwningGraph();
407     Перебор — for (UOptimusNodePin* ConnectedPin: Graph->GetConnectedPins(Pin))
409       Если (Pin->GetDirection() == EOptimusNodePinDirection::Output)
411         Вызывает Links.Add({Pin, ConnectedPin})
413       Иначе
415         Вызывает Links.Add({ConnectedPin, Pin})
421 Перебор — for (auto [OutputPin, InputPin]: Links)
423   Вызывает Action->AddSubAction<FOptimusNodeGraphAction_RemoveLink>(OutputPin, InputPin)
426 Если (InVariableDesc->DataType != InDataType)
428   Вызывает Action->AddSubAction<FOptimusVariableAction_SetDataType>(InVariableDesc, InDataType)
430 Иначе
432   Вызывает Notify(EOptimusGlobalNotifyType::VariableTypeChanged, InVariableDesc)
435 Если (!GetActionStack()->RunAction(Action))
437   Возвращает false
440 Возвращает true
```

<a id="sym-58172"></a>

## UOptimusDeformer::GetNodesUsingVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 443 · function

```
TArray<UOptimusNode * > UOptimusDeformer::GetNodesUsingVariable(const UOptimusVariableDescription * InVariableDesc) const
```

AST · строки 443–458

```
447 Объявляет — TArray<UOptimusNode*> UsedNodes;
448 Объявляет — TArray<UOptimusNode*> AllVariableNodes = GetAllNodesOfClass(UOptimusNode_GetVariable::StaticClass());
449 Перебор — for (UOptimusNode* Node: AllVariableNodes)
451   Объявляет — const UOptimusNode_GetVariable* VariableNode = Cast<UOptimusNode_GetVariable>(Node);
452   Если (VariableNode->GetVariableDescription() == InVariableDesc)
454     Вызывает UsedNodes.Add(Node)
457 Возвращает UsedNodes
```

<a id="sym-58173"></a>

## UOptimusDeformer::ResolveVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 461 · function

```
UOptimusVariableDescription * UOptimusDeformer::ResolveVariable(FName InVariableName) const
```

AST · строки 461–473

```
465 Перебор — for (UOptimusVariableDescription* Variable : GetVariables())
467   Если (Variable->GetFName() == InVariableName)
469     Возвращает Variable
472 Возвращает nullptr
```

<a id="sym-58174"></a>

## UOptimusDeformer::CreateVariableDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 476 · function

```
UOptimusVariableDescription * UOptimusDeformer::CreateVariableDirect(FName InName)
```

AST · строки 476–498

```
480 Если (!ensure(!InName.IsNone()))
482   Возвращает nullptr
485 Объявляет — UOptimusVariableDescription* Variable = NewObject<UOptimusVariableDescription>( Variables, UOptimusVariableDescription::StaticClass(), InName, RF_Transactional);
493 Записывает в Variable->Guid значение FGuid::NewGuid()
495 Операция — (void)MarkPackageDirty()
497 Возвращает Variable
```

<a id="sym-58175"></a>

## UOptimusDeformer::AddVariableDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 501 · function

```
bool UOptimusDeformer::AddVariableDirect(UOptimusVariableDescription * InVariableDesc,const int32 InIndex)
```

AST · строки 501–529

```
506 Если (!ensure(InVariableDesc))
508   Возвращает false
511 Если (!ensure(InVariableDesc->GetOuter() == Variables))
513   Возвращает false
516 Если (Variables->Descriptions.IsValidIndex(InIndex))
518   Вызывает Variables->Descriptions.Insert(InVariableDesc, InIndex)
520 Иначе
522   Вызывает Variables->Descriptions.Add(InVariableDesc)
526 Вызывает Notify(EOptimusGlobalNotifyType::VariableAdded, InVariableDesc)
528 Возвращает true
```

<a id="sym-58176"></a>

## UOptimusDeformer::RemoveVariableDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 532 · function

```
bool UOptimusDeformer::RemoveVariableDirect(UOptimusVariableDescription * InVariableDesc)
```

AST · строки 532–552

```
537 Объявляет — const int32 VariableIndex = Variables->Descriptions.IndexOfByKey(InVariableDesc);
538 Если (VariableIndex == INDEX_NONE)
540   Возвращает false
543 Вызывает Variables->Descriptions.RemoveAt(VariableIndex)
545 Вызывает Notify(EOptimusGlobalNotifyType::VariableRemoved, InVariableDesc)
547 Вызывает Optimus::RemoveObject(InVariableDesc)
549 Операция — (void)MarkPackageDirty()
551 Возвращает true
```

<a id="sym-58177"></a>

## UOptimusDeformer::RenameVariableDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 555 · function

```
bool UOptimusDeformer::RenameVariableDirect(UOptimusVariableDescription * InVariableDesc,FName InNewName)
```

AST · строки 555–576

```
561 Если (Variables->Descriptions.IndexOfByKey(InVariableDesc) == INDEX_NONE)
563   Возвращает false
567 Если (Optimus::RenameObject(InVariableDesc, *InNewName.ToString(), nullptr))
569   Записывает в InVariableDesc->VariableName значение InNewName
570   Вызывает Notify(EOptimusGlobalNotifyType::VariableRenamed, InVariableDesc)
571   Операция — (void)MarkPackageDirty()
572   Возвращает true
575 Возвращает false
```

<a id="sym-58178"></a>

## UOptimusDeformer::SetVariableDataTypeDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 579 · function

```
bool UOptimusDeformer::SetVariableDataTypeDirect(UOptimusVariableDescription * InVariableDesc,FOptimusDataTypeRef InDataType)
```

AST · строки 579–598

```
585 Если (Variables->Descriptions.IndexOfByKey(InVariableDesc) == INDEX_NONE)
587   Возвращает false
590 Если (InVariableDesc->DataType != InDataType)
592   Вызывает InVariableDesc->SetDataType(InDataType)
593   Вызывает Notify(EOptimusGlobalNotifyType::VariableTypeChanged, InVariableDesc)
594   Операция — (void)MarkPackageDirty()
597 Возвращает true
```

<a id="sym-58179"></a>

## UOptimusDeformer::AddResource

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 601 · function

```
UOptimusResourceDescription * UOptimusDeformer::AddResource(FOptimusDataTypeRef InDataTypeRef,FName InName)
```

AST · строки 601–639

```
606 Если (InName.IsNone())
608   Записывает в InName значение DefaultResourceName
611 Если (!InDataTypeRef.IsValid())
614   Вызывает InDataTypeRef.Set(FOptimusDataTypeRegistry::Get().FindType(*FFloatProperty::StaticClass()))
618 Объявляет — FOptimusDataTypeHandle DataType = InDataTypeRef.Resolve();
619 Если (!DataType.IsValid() || !EnumHasAnyFlags(DataType->UsageFlags, EOptimusDataTypeUsageFlags::Resource))
621   Вызывает UE_LOGF(LogOptimusCore, Error, "Invalid data type for resources.")
622   Возвращает nullptr
626 Записывает в InName значение Optimus::GetUniqueNameForScope(Resources, InName)
628 Объявляет — FOptimusResourceAction_AddResource *AddResourceAction = new FOptimusResourceAction_AddResource(InDataTypeRef, InName);
631 Если (GetActionStack()->RunAction(AddResourceAction))
633   Возвращает AddResourceAction->GetResource(this)
635 Иначе
637   Возвращает nullptr
```

<a id="sym-58180"></a>

## UOptimusDeformer::RemoveResource

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 642 · function

```
bool UOptimusDeformer::RemoveResource(UOptimusResourceDescription * InResourceDesc)
```

AST · строки 642–672

```
644 Если (!ensure(InResourceDesc))
646   Возвращает false
648 Если (InResourceDesc->GetOuter() != Resources)
650   Вызывает UE_LOGF(LogOptimusCore, Error, "Resource not owned by this deformer.")
651   Возвращает false
654 Объявляет — TMap<UOptimusNodeGraph*, TArray<UOptimusNode*>> NodesByGraph;
655 Перебор — for (UOptimusNode* Node: GetNodesUsingResource(InResourceDesc))
657   Объявляет — UOptimusNode_ResourceAccessorBase* ResourceNode = Cast<UOptimusNode_ResourceAccessorBase>(Node);
658   Вызывает NodesByGraph.FindOrAdd(ResourceNode->GetOwningGraph()).Add(ResourceNode)
661 Объявляет — FOptimusActionScope ActionScope(*GetActionStack(), TEXT("Remove Resource"));
663 Перебор — for (const TTuple<UOptimusNodeGraph*, TArray<UOptimusNode*>>& GraphNodes: NodesByGraph)
665   Объявляет — UOptimusNodeGraph* Graph = GraphNodes.Key;
666   Вызывает Graph->RemoveNodes(GraphNodes.Value)
669 Вызывает GetActionStack()->RunAction<FOptimusResourceAction_RemoveResource>(InResourceDesc)
671 Возвращает true
```

<a id="sym-58181"></a>

## UOptimusDeformer::RenameResource

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 675 · function

```
bool UOptimusDeformer::RenameResource(UOptimusResourceDescription * InResourceDesc,FName InNewName,bool bInForceChange)
```

AST · строки 675–729

```
681 Если (!ensure(InResourceDesc))
683   Возвращает false
685 Если (InResourceDesc->GetOuter() != Resources)
687   Вызывает UE_LOGF(LogOptimusCore, Error, "Resource not owned by this deformer.")
688   Возвращает false
691 Если (InNewName.IsNone())
693   Вызывает UE_LOGF(LogOptimusCore, Error, "Invalid resource name")
694   Возвращает false
697 Если (!bInForceChange && InNewName == InResourceDesc->ResourceName)
699   Возвращает true
703 Если (InNewName != InResourceDesc->ResourceName)
705   Записывает в InNewName значение Optimus::GetUniqueNameForScope(Resources, InNewName)
708 Объявляет — FOptimusCompoundAction* Action = new FOptimusCompoundAction(TEXT("Rename Resource"));
710 Перебор — for (UOptimusNode* Node: GetNodesUsingResource(InResourceDesc))
712   Объявляет — const UOptimusNode_ResourceAccessorBase* ResourceNode = CastChecked<UOptimusNode_ResourceAccessorBase>(Node);
713   Цикл — for (int32 PinIndex = 0; PinIndex < ResourceNode->GetPins().Num(); ++PinIndex)
715     Вызывает Action->AddSubAction<FOptimusNodeAction_SetPinName>(ResourceNode->GetPins()[PinIndex], ResourceNode->GetResourcePinName(PinIndex, InNewName))
719 Если (InNewName == InResourceDesc->ResourceName)
722   Вызывает Notify(EOptimusGlobalNotifyType::ResourceRenamed, InResourceDesc)
724 Иначе
726   Вызывает Action->AddSubAction<FOptimusResourceAction_RenameResource>(InResourceDesc, InNewName)
728 Возвращает GetActionStack()->RunAction(Action)
```

<a id="sym-58182"></a>

## UOptimusDeformer::SetResourceDataType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 732 · function

```
bool UOptimusDeformer::SetResourceDataType(UOptimusResourceDescription * InResourceDesc,FOptimusDataTypeRef InDataType,bool bInForceChange)
```

AST · строки 732–799

```
738 Если (!ensure(InResourceDesc))
740   Возвращает false
742 Если (InResourceDesc->GetOuter() != Resources)
744   Вызывает UE_LOGF(LogOptimusCore, Error, "Resource not owned by this deformer.")
745   Возвращает false
748 Если (!InDataType.IsValid())
750   Вызывает UE_LOGF(LogOptimusCore, Error, "Invalid data type")
751   Возвращает false
754 Если (!bInForceChange && InDataType == InResourceDesc->DataType)
756   Возвращает true
759 Объявляет — FOptimusCompoundAction* Action = new FOptimusCompoundAction(TEXT("Set Resource Data Type"));
761 Объявляет — TSet<TTuple<UOptimusNodePin* /*OutputPin*/, UOptimusNodePin* /*InputPin*/>> Links;
763 Перебор — for (UOptimusNode* Node: GetNodesUsingResource(InResourceDesc))
765   Объявляет — const UOptimusNode_ResourceAccessorBase* ResourceNode = CastChecked<UOptimusNode_ResourceAccessorBase>(Node);
766   Перебор — for (UOptimusNodePin* Pin : ResourceNode->GetPins())
769     Вызывает Action->AddSubAction<FOptimusNodeAction_SetPinType>(Pin, InDataType)
772     Объявляет — const UOptimusNodeGraph* Graph = Pin->GetOwningNode()->GetOwningGraph();
774     Перебор — for (UOptimusNodePin* ConnectedPin: Graph->GetConnectedPins(Pin))
776       Если (Pin->GetDirection() == EOptimusNodePinDirection::Output)
778         Вызывает Links.Add({Pin, ConnectedPin})
780       Иначе
782         Вызывает Links.Add({ConnectedPin, Pin})
788 Перебор — for (auto [OutputPin, InputPin]: Links)
790   Вызывает Action->AddSubAction<FOptimusNodeGraphAction_RemoveLink>(OutputPin, InputPin)
793 Если (InResourceDesc->DataType != InDataType)
795   Вызывает Action->AddSubAction<FOptimusResourceAction_SetDataType>(InResourceDesc, InDataType)
798 Возвращает GetActionStack()->RunAction(Action)
```

<a id="sym-58183"></a>

## UOptimusDeformer::SetResourceDataDomain

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 801 · function

```
bool UOptimusDeformer::SetResourceDataDomain(UOptimusResourceDescription * InResourceDesc,const FOptimusDataDomain & InDataDomain,bool bInForceChange)
```

AST · строки 801–863

```
807 Если (!ensure(InResourceDesc))
809   Возвращает false
811 Если (InResourceDesc->GetOuter() != Resources)
813   Вызывает UE_LOGF(LogOptimusCore, Error, "Resource not owned by this deformer.")
814   Возвращает false
817 Если (!bInForceChange && InDataDomain == InResourceDesc->DataDomain)
819   Возвращает true
822 Объявляет — FOptimusCompoundAction* Action = new FOptimusCompoundAction(TEXT("Set Resource Data Domain"));
824 Объявляет — TSet<TTuple<UOptimusNodePin* /*OutputPin*/, UOptimusNodePin* /*InputPin*/>> Links;
826 Перебор — for (UOptimusNode* Node: GetNodesUsingResource(InResourceDesc))
828   Объявляет — const UOptimusNode_ResourceAccessorBase* ResourceNode = CastChecked<UOptimusNode_ResourceAccessorBase>(Node);
829   Перебор — for (UOptimusNodePin* Pin : ResourceNode->GetPins())
832     Вызывает Action->AddSubAction<FOptimusNodeAction_SetPinDataDomain>(Pin, InDataDomain)
836     Объявляет — const UOptimusNodeGraph* Graph = Pin->GetOwningNode()->GetOwningGraph();
838     Перебор — for (UOptimusNodePin* ConnectedPin: Graph->GetConnectedPins(Pin))
840       Если (Pin->GetDirection() == EOptimusNodePinDirection::Output)
842         Вызывает Links.Add({Pin, ConnectedPin})
844       Иначе
846         Вызывает Links.Add({ConnectedPin, Pin})
852 Перебор — for (auto [OutputPin, InputPin]: Links)
854   Вызывает Action->AddSubAction<FOptimusNodeGraphAction_RemoveLink>(OutputPin, InputPin)
857 Если (InResourceDesc->DataDomain != InDataDomain)
859   Вызывает Action->AddSubAction<FOptimusResourceAction_SetDataDomain>(InResourceDesc, InDataDomain)
862 Возвращает GetActionStack()->RunAction(Action)
```

<a id="sym-58184"></a>

## UOptimusDeformer::GetNodesUsingResource

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 866 · function

```
TArray<UOptimusNode * > UOptimusDeformer::GetNodesUsingResource(const UOptimusResourceDescription * InResourceDesc) const
```

AST · строки 866–881

```
870 Объявляет — TArray<UOptimusNode*> UsedNodes;
871 Объявляет — TArray<UOptimusNode*> AllResourceNodes = GetAllNodesOfClass(UOptimusNode_ResourceAccessorBase::StaticClass());
872 Перебор — for (UOptimusNode* Node: AllResourceNodes)
874   Объявляет — const UOptimusNode_ResourceAccessorBase* ResourceNode = Cast<UOptimusNode_ResourceAccessorBase>(Node);
875   Если (ResourceNode->GetResourceDescription() == InResourceDesc)
877     Вызывает UsedNodes.Add(Node)
880 Возвращает UsedNodes
```

<a id="sym-58185"></a>

## UOptimusDeformer::ResolveResource

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 884 · function

```
UOptimusResourceDescription * UOptimusDeformer::ResolveResource(FName InResourceName) const
```

AST · строки 884–896

```
888 Перебор — for (UOptimusResourceDescription* Resource : GetResources())
890   Если (Resource->GetFName() == InResourceName)
892     Возвращает Resource
895 Возвращает nullptr
```

<a id="sym-58186"></a>

## UOptimusDeformer::CreateResourceDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 899 · function

```
UOptimusResourceDescription * UOptimusDeformer::CreateResourceDirect(FName InName)
```

AST · строки 899–917

```
903 Если (!ensure(!InName.IsNone()))
905   Возвращает nullptr
910 Объявляет — UOptimusResourceDescription* Resource = NewObject<UOptimusResourceDescription>( Resources, UOptimusResourceDescription::StaticClass(), InName, RF_Transactional);
916 Возвращает Resource
```

<a id="sym-58187"></a>

## UOptimusDeformer::AddResourceDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 920 · function

```
bool UOptimusDeformer::AddResourceDirect(UOptimusResourceDescription * InResourceDesc,const int32 InIndex)
```

AST · строки 920–948

```
925 Если (!ensure(InResourceDesc))
927   Возвращает false
930 Если (!ensure(InResourceDesc->GetOuter() == Resources))
932   Возвращает false
935 Если (Resources->Descriptions.IsValidIndex(InIndex))
937   Вызывает Resources->Descriptions.Insert(InResourceDesc, InIndex)
939 Иначе
941   Вызывает Resources->Descriptions.Add(InResourceDesc)
944 Вызывает Notify(EOptimusGlobalNotifyType::ResourceAdded, InResourceDesc)
945 Операция — (void)MarkPackageDirty()
947 Возвращает true
```

<a id="sym-58188"></a>

## UOptimusDeformer::RemoveResourceDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 951 · function

```
bool UOptimusDeformer::RemoveResourceDirect(UOptimusResourceDescription * InResourceDesc)
```

AST · строки 951–971

```
956 Объявляет — int32 ResourceIndex = Resources->Descriptions.IndexOfByKey(InResourceDesc);
957 Если (ResourceIndex == INDEX_NONE)
959   Возвращает false
962 Вызывает Resources->Descriptions.RemoveAt(ResourceIndex)
964 Вызывает Notify(EOptimusGlobalNotifyType::ResourceRemoved, InResourceDesc)
966 Вызывает Optimus::RemoveObject(InResourceDesc)
968 Операция — (void)MarkPackageDirty()
970 Возвращает true
```

<a id="sym-58189"></a>

## UOptimusDeformer::RenameResourceDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 974 · function

```
bool UOptimusDeformer::RenameResourceDirect(UOptimusResourceDescription * InResourceDesc,FName InNewName)
```

AST · строки 974–996

```
980 Объявляет — int32 ResourceIndex = Resources->Descriptions.IndexOfByKey(InResourceDesc);
981 Если (ResourceIndex == INDEX_NONE)
983   Возвращает false
987 Если (Optimus::RenameObject(InResourceDesc, *InNewName.ToString(), nullptr))
989   Записывает в InResourceDesc->ResourceName значение InNewName
990   Вызывает Notify(EOptimusGlobalNotifyType::ResourceRenamed, InResourceDesc)
991   Операция — (void)MarkPackageDirty()
992   Возвращает true
995 Возвращает false
```

<a id="sym-58190"></a>

## UOptimusDeformer::SetResourceDataTypeDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 999 · function

```
bool UOptimusDeformer::SetResourceDataTypeDirect(UOptimusResourceDescription * InResourceDesc,FOptimusDataTypeRef InDataType)
```

AST · строки 999–1019

```
1005 Объявляет — const int32 ResourceIndex = Resources->Descriptions.IndexOfByKey(InResourceDesc);
1006 Если (ResourceIndex == INDEX_NONE)
1008   Возвращает false
1011 Если (InResourceDesc->DataType != InDataType)
1013   Записывает в InResourceDesc->DataType значение InDataType
1014   Вызывает Notify(EOptimusGlobalNotifyType::ResourceTypeChanged, InResourceDesc)
1015   Операция — (void)MarkPackageDirty()
1018 Возвращает true
```

<a id="sym-58191"></a>

## UOptimusDeformer::SetResourceDataDomainDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 1022 · function

```
bool UOptimusDeformer::SetResourceDataDomainDirect(UOptimusResourceDescription * InResourceDesc,const FOptimusDataDomain & InDataDomain)
```

AST · строки 1022–1042

```
1028 Объявляет — const int32 ResourceIndex = Resources->Descriptions.IndexOfByKey(InResourceDesc);
1029 Если (ResourceIndex == INDEX_NONE)
1031   Возвращает false
1034 Если (InResourceDesc->DataDomain != InDataDomain)
1036   Записывает в InResourceDesc->DataDomain значение InDataDomain
1037   Вызывает Notify(EOptimusGlobalNotifyType::ResourceTypeChanged, InResourceDesc)
1038   Операция — (void)MarkPackageDirty()
1041 Возвращает true
```

<a id="sym-58192"></a>

## UOptimusDeformer::AddComponentBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 1046 · function

```
UOptimusComponentSourceBinding * UOptimusDeformer::AddComponentBinding(const UOptimusComponentSource * InComponentSource,FName InName)
```

AST · строки 1046–1072

```
1051 Если (!InComponentSource)
1053   Записывает в InComponentSource значение UOptimusSkeletalMeshComponentSource::StaticClass()->GetDefaultObject<UOptimusComponentSource>()
1056 Если (InName.IsNone())
1058   Записывает в InName значение InComponentSource->GetBindingName()
1061 Записывает в InName значение Optimus::GetUniqueNameForScope(Bindings, InName)
1063 Объявляет — FOptimusComponentBindingAction_AddBinding *AddComponentBindingAction = new FOptimusComponentBindingAction_AddBinding(InComponentSource, InName);
1066 Если (!GetActionStack()->RunAction(AddComponentBindingAction))
1068   Возвращает nullptr
1071 Возвращает AddComponentBindingAction->GetComponentBinding(this)
```

<a id="sym-58193"></a>

## UOptimusDeformer::CreateComponentBindingDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 1075 · function

```
UOptimusComponentSourceBinding * UOptimusDeformer::CreateComponentBindingDirect(const UOptimusComponentSource * InComponentSource,FName InName)
```

AST · строки 1075–1095

```
1080 Если (!ensure(InComponentSource) || !ensure(!InName.IsNone()))
1082   Возвращает nullptr
1085 Объявляет — UOptimusComponentSourceBinding* Binding = NewObject<UOptimusComponentSourceBinding>( Bindings, UOptimusComponentSourceBinding::StaticClass(), InName, RF_Transactional);
1091 Записывает в Binding->ComponentType значение InComponentSource->GetClass()
1092 Записывает в Binding->BindingName значение InName
1094 Возвращает Binding
```

<a id="sym-58194"></a>

## UOptimusDeformer::AddComponentBindingDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 1098 · function

```
bool UOptimusDeformer::AddComponentBindingDirect(UOptimusComponentSourceBinding * InComponentBinding,const int32 InIndex)
```

AST · строки 1098–1131

```
1103 Если (!ensure(InComponentBinding))
1105   Возвращает false
1107 Если (!ensure(InComponentBinding->GetOuter() == Bindings))
1109   Возвращает false
1112 Если (Bindings->Bindings.IsEmpty())
1114   Записывает в InComponentBinding->bIsPrimaryBinding значение true
1117 Если (Bindings->Bindings.IsValidIndex(InIndex))
1119   Вызывает Bindings->Bindings.Insert(InComponentBinding, InIndex)
1121 Иначе
1123   Вызывает Bindings->Bindings.Add(InComponentBinding)
1126 Вызывает Notify(EOptimusGlobalNotifyType::ComponentBindingAdded, InComponentBinding)
1128 Операция — (void)MarkPackageDirty()
1130 Возвращает true
```

<a id="sym-58195"></a>

## UOptimusDeformer::RemoveComponentBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 1134 · function

```
bool UOptimusDeformer::RemoveComponentBinding(UOptimusComponentSourceBinding * InBinding)
```

AST · строки 1134–1171

```
1138 Если (!ensure(InBinding))
1140   Возвращает false
1142 Если (InBinding->GetOuter() != Bindings)
1144   Вызывает UE_LOGF(LogOptimusCore, Error, "Component binding not owned by this deformer.")
1145   Возвращает false
1147 Если (InBinding->bIsPrimaryBinding)
1149   Вызывает UE_LOGF(LogOptimusCore, Error, "The primary binding cannot be removed.")
1150   Возвращает false
1153 Объявляет — TMap<UOptimusNodeGraph*, TArray<UOptimusNode*>> NodesByGraph;
1155 Перебор — for (UOptimusNode* Node: GetNodesUsingComponentBinding(InBinding))
1157   Вызывает NodesByGraph.FindOrAdd(Node->GetOwningGraph()).Add(Node)
1160 Объявляет — FOptimusActionScope ActionScope(*GetActionStack(), TEXT("Remove Binding"));
1162 Перебор — for (const TTuple<UOptimusNodeGraph*, TArray<UOptimusNode*>>& GraphNodes: NodesByGraph)
1164   Объявляет — UOptimusNodeGraph* Graph = GraphNodes.Key;
1165   Вызывает Graph->RemoveNodes(GraphNodes.Value)
1168 Вызывает GetActionStack()->RunAction<FOptimusComponentBindingAction_RemoveBinding>(InBinding)
1170 Возвращает true
```

<a id="sym-58196"></a>

## UOptimusDeformer::RemoveComponentBindingDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 1174 · function

```
bool UOptimusDeformer::RemoveComponentBindingDirect(UOptimusComponentSourceBinding * InBinding)
```

AST · строки 1174–1192

```
1177 Объявляет — const int32 BindingIndex = Bindings->Bindings.IndexOfByKey(InBinding);
1178 Если (BindingIndex == INDEX_NONE)
1180   Возвращает false
1183 Вызывает Bindings->Bindings.RemoveAt(BindingIndex)
1185 Вызывает Notify(EOptimusGlobalNotifyType::ComponentBindingRemoved, InBinding)
1187 Вызывает Optimus::RemoveObject(InBinding)
1189 Операция — (void)MarkPackageDirty()
1191 Возвращает true
```

<a id="sym-58197"></a>

## UOptimusDeformer::RenameComponentBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 1195 · function

```
bool UOptimusDeformer::RenameComponentBinding(UOptimusComponentSourceBinding * InBinding,FName InNewName,bool bInForceChange)
```

AST · строки 1195–1245

```
1201 Если (!ensure(InBinding))
1203   Возвращает false
1205 Если (InBinding->GetOuter() != Bindings)
1207   Вызывает UE_LOGF(LogOptimusCore, Error, "Binding not owned by this deformer.")
1208   Возвращает false
1211 Если (InNewName.IsNone())
1213   Вызывает UE_LOGF(LogOptimusCore, Error, "Invalid binding name")
1214   Возвращает false
1217 Если (!bInForceChange && InNewName == InBinding->BindingName)
1219   Возвращает true
1223 Если (InNewName != InBinding->BindingName)
1225   Записывает в InNewName значение Optimus::GetUniqueNameForScope(Resources, InNewName)
1228 Объявляет — FOptimusCompoundAction* Action = new FOptimusCompoundAction(TEXT("Rename Component Binding"));
1230 Перебор — for (UOptimusNode* Node: GetNodesUsingComponentBinding(InBinding))
1232   Вызывает Action->AddSubAction<FOptimusNodeAction_RenameNode>(Node, FText::FromName(InNewName))
1235 Если (InNewName == InBinding->BindingName)
1237   Вызывает Notify(EOptimusGlobalNotifyType::ComponentBindingRenamed, InBinding)
1239 Иначе
1241   Вызывает Action->AddSubAction<FOptimusComponentBindingAction_RenameBinding>(InBinding, InNewName)
1244 Возвращает GetActionStack()->RunAction(Action)
```

<a id="sym-58198"></a>

## UOptimusDeformer::RenameComponentBindingDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 1249 · function

```
bool UOptimusDeformer::RenameComponentBindingDirect(UOptimusComponentSourceBinding * InBinding,FName InNewName)
```

AST · строки 1249–1269

```
1255 Если (Bindings->Bindings.IndexOfByKey(InBinding) == INDEX_NONE)
1257   Возвращает false
1260 Если (Optimus::RenameObject(InBinding, *InNewName.ToString(), nullptr))
1262   Записывает в InBinding->BindingName значение InNewName
1263   Вызывает Notify(EOptimusGlobalNotifyType::ComponentBindingRenamed, InBinding)
1264   Операция — (void)MarkPackageDirty()
1265   Возвращает true
1268 Возвращает false
```

<a id="sym-58199"></a>

## UOptimusDeformer::SetComponentBindingSource

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 1272 · function

```
bool UOptimusDeformer::SetComponentBindingSource(UOptimusComponentSourceBinding * InBinding,const UOptimusComponentSource * InComponentSource,bool bInForceChange)
```

AST · строки 1272–1335

```
1278 Если (!ensure(InBinding))
1280   Возвращает false
1282 Если (InBinding->GetOuter() != Bindings)
1284   Вызывает UE_LOGF(LogOptimusCore, Error, "Binding not owned by this deformer.")
1285   Возвращает false
1288 Если (!InComponentSource)
1290   Вызывает UE_LOGF(LogOptimusCore, Error, "Invalid component source")
1291   Возвращает false
1294 Если (!bInForceChange && InBinding->ComponentType == InComponentSource->GetClass())
1296   Возвращает true
1299 Объявляет — FOptimusCompoundAction* Action = new FOptimusCompoundAction(TEXT("Set Component Binding Source"));
1300 Объявляет — TSet<TTuple<UOptimusNodePin* /*OutputPin*/, UOptimusNodePin* /*InputPin*/>> Links;
1301 Перебор — for (UOptimusNode* Node: GetNodesUsingComponentBinding(InBinding))
1303   Объявляет — const UOptimusNode_ComponentSource* ComponentSourceNode = CastChecked<UOptimusNode_ComponentSource>(Node);
1304   Объявляет — UOptimusNodePin* ComponentSourcePin = ComponentSourceNode->GetComponentPin();
1306   Объявляет — const UOptimusNodeGraph* Graph = ComponentSourceNode->GetOwningGraph();
1308   Перебор — for (UOptimusNodePin* ConnectedPin: Graph->GetConnectedPins(ComponentSourcePin))
1311     Если (const UOptimusNode_DataInterface* DataInterfaceNode = Cast<UOptimusNode_DataInterface>(ConnectedPin->GetOwningNode()))
1313       Если (!DataInterfaceNode->IsComponentSourceCompatible(InComponentSource))
1315         Вызывает Action->AddSubAction<FOptimusNodeGraphAction_RemoveLink>(ComponentSourcePin, ConnectedPin)
1322   Вызывает Action->AddSubAction<FOptimusNodeAction_SetPinName>(ComponentSourcePin, InComponentSource->GetBindingName())
1325 Если (InBinding->ComponentType != InComponentSource->GetClass())
1327   Вызывает Action->AddSubAction<FOptimusComponentBindingAction_SetComponentSource>(InBinding, InComponentSource)
1329 Иначе
1331   Вызывает Notify(EOptimusGlobalNotifyType::ComponentBindingSourceChanged, InBinding)
1334 Возвращает GetActionStack()->RunAction(Action)
```

<a id="sym-58200"></a>

## UOptimusDeformer::GetNodesUsingComponentBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 1338 · function

```
TArray<UOptimusNode * > UOptimusDeformer::GetNodesUsingComponentBinding(const UOptimusComponentSourceBinding * InBinding) const
```

AST · строки 1338–1353

```
1342 Объявляет — TArray<UOptimusNode*> UsedNodes;
1343 Объявляет — TArray<UOptimusNode*> AllComponentSourceNode = GetAllNodesOfClass(UOptimusNode_ComponentSource::StaticClass());
1344 Перебор — for (UOptimusNode* Node: AllComponentSourceNode)
1346   Объявляет — const UOptimusNode_ComponentSource* ComponentSourceNode = Cast<UOptimusNode_ComponentSource>(Node);
1347   Если (ComponentSourceNode->GetComponentBinding() == InBinding)
1349     Вызывает UsedNodes.Add(Node)
1352 Возвращает UsedNodes
```

<a id="sym-58201"></a>

## UOptimusDeformer::SetComponentBindingSourceDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 1356 · function

```
bool UOptimusDeformer::SetComponentBindingSourceDirect(UOptimusComponentSourceBinding * InBinding,const UOptimusComponentSource * InComponentSource)
```

AST · строки 1356–1375

```
1362 Если (Bindings->Bindings.IndexOfByKey(InBinding) == INDEX_NONE)
1364   Возвращает false
1367 Если (InBinding->ComponentType != InComponentSource->GetClass())
1369   Записывает в InBinding->ComponentType значение InComponentSource->GetClass()
1370   Вызывает Notify(EOptimusGlobalNotifyType::ComponentBindingSourceChanged, InBinding)
1371   Операция — (void)MarkPackageDirty()
1374 Возвращает true
```

<a id="sym-58202"></a>

## UOptimusDeformer::SetStatusFromDiagnostic

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 1377 · function

```
void UOptimusDeformer::SetStatusFromDiagnostic(EOptimusDiagnosticLevel InDiagnosticLevel)
```

AST · строки 1377–1387

```
1379 Если (InDiagnosticLevel == EOptimusDiagnosticLevel::Error)
1381   Записывает в Status значение EOptimusDeformerStatus::HasErrors
1383 Иначе
1383   Если (InDiagnosticLevel == EOptimusDiagnosticLevel::Warning && Status == EOptimusDeformerStatus::Compiled)
1385     Записывает в Status значение EOptimusDeformerStatus::CompiledWithWarnings
```

<a id="sym-58203"></a>

## UOptimusDeformer::GetPrimaryComponentBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 1390 · function

```
UOptimusComponentSourceBinding * UOptimusDeformer::GetPrimaryComponentBinding() const
```

AST · строки 1390–1400

```
1392 Перебор — for (UOptimusComponentSourceBinding* Binding : GetComponentBindings())
1394   Если (Binding->bIsPrimaryBinding)
1396     Возвращает Binding
1399 Возвращает nullptr
```

<a id="sym-58204"></a>

## UOptimusDeformer::ResolveComponentBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 1403 · function

```
UOptimusComponentSourceBinding * UOptimusDeformer::ResolveComponentBinding(FName InBindingName) const
```

AST · строки 1403–1415

```
1407 Перебор — for (UOptimusComponentSourceBinding* Binding : GetComponentBindings())
1409   Если (Binding->GetFName() == InBindingName)
1411     Возвращает Binding
1414 Возвращает nullptr
```

<a id="sym-58205"></a>

## CollectNodes

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 1420 · function

```
void CollectNodes(const TArray<const UOptimusNode * > & InSeedNodes,TArray<FOptimusRoutedConstNode> & OutCollectedNodes,TMap<FOptimusRoutedConstNode,TArray<FOptimusRoutedConstNode>> & OutNodeToInputNodes,TMap<FOptimusRoutedConstNode,TArray<FOptimusRoutedConstNode>> & OutNodeToOutputNodes)
```

AST · строки 1420–1495

```
1427 Объявляет — TSet<FOptimusRoutedConstNode> VisitedNodes;
1428 Объявляет — TSet<FOptimusRoutedConstNode> UniqueNeighborNodes;
1429 Объявляет — TQueue<FOptimusRoutedConstNode> WorkingSet;
1431 Перебор — for (const UOptimusNode* Node: InSeedNodes)
1433   Вызывает WorkingSet.Enqueue({Node, FOptimusPinTraversalContext{}})
1434   Вызывает VisitedNodes.Add({Node, FOptimusPinTraversalContext{}})
1435   Вызывает OutCollectedNodes.Add({Node, FOptimusPinTraversalContext{}})
1438 Объявляет — auto CollectFromInputPins = [&WorkingSet, &VisitedNodes, &UniqueNeighborNodes, &OutCollectedNodes, &OutNodeToInputNodes, &OutNodeToOutputNodes](const FOptimusRoutedConstNode& InWorkItem, const UOptimusNodePin* InPin) { for (const FOptimusRoutedNodePin& ConnectedPin: InPin->GetConnectedPinsWithRouting(InWorkItem.TraversalContext)) { if (ensure(ConnectedPin.NodePin != nullptr)) { const UOptimusNode *NextNode = ConnectedPin.NodePin->GetOwningNode(); FOptimusRoutedConstNode CollectedNode{NextNode, ConnectedPin.TraversalContext}; if (!UniqueNeighborNodes.Contains(CollectedNode)) { UniqueNeighborNodes.Add(CollectedNode); OutNodeToInputNodes.FindOrAdd(InWorkItem).Add(CollectedNode); OutNodeToOutputNodes.FindOrAdd(CollectedNode).Add(InWorkItem); WorkingSet.Enqueue(CollectedNode); if (!VisitedNodes.Contains(CollectedNode)) { VisitedNodes.Add(CollectedNode); OutCollectedNodes.Add(CollectedNode); } else { // Push the node to the back because to ensure that it is scheduled earlier then it's referencing node. OutCollectedNodes.RemoveSingle(CollectedNode); OutCollectedNodes.Add(CollectedNode); } } } } };
1471 Объявляет — FOptimusRoutedConstNode WorkItem;
1472 Цикл с условием — while (WorkingSet.Dequeue(WorkItem))
1474   Вызывает UniqueNeighborNodes.Reset()
1477   Перебор — for (const UOptimusNodePin* Pin: WorkItem.Node->GetPins())
1479     Если (Pin->GetDirection() == EOptimusNodePinDirection::Input)
1481       Если (Pin->IsGroupingPin())
1483         Перебор — for (const UOptimusNodePin* SubPin: Pin->GetSubPins())
1485           Вызывает CollectFromInputPins(WorkItem, SubPin)
1488       Иначе
1490         Вызывает CollectFromInputPins(WorkItem, Pin)
```

<a id="sym-58206"></a>

## CollectNodes::__anon1befece30102

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 1439 · function

```
CollectNodes::__anon1befece30102(const FOptimusRoutedConstNode& InWorkItem, const UOptimusNodePin* InPin)
```

Лямбда AST · строки 1439–1469

```
1438 Захват лямбды — [&WorkingSet, &VisitedNodes, &UniqueNeighborNodes, &OutCollectedNodes, &OutNodeToInputNodes, &OutNodeToOutputNodes]
1440 Перебор — for (const FOptimusRoutedNodePin& ConnectedPin: InPin->GetConnectedPinsWithRouting(InWorkItem.TraversalContext))
1442   Если (ensure(ConnectedPin.NodePin != nullptr))
1444     Объявляет — const UOptimusNode *NextNode = ConnectedPin.NodePin->GetOwningNode();
1445     Объявляет — FOptimusRoutedConstNode CollectedNode{NextNode, ConnectedPin.TraversalContext};
1446     Если (!UniqueNeighborNodes.Contains(CollectedNode))
1448       Вызывает UniqueNeighborNodes.Add(CollectedNode)
1450       Вызывает OutNodeToInputNodes.FindOrAdd(InWorkItem).Add(CollectedNode)
1451       Вызывает OutNodeToOutputNodes.FindOrAdd(CollectedNode).Add(InWorkItem)
1453       Вызывает WorkingSet.Enqueue(CollectedNode)
1455       Если (!VisitedNodes.Contains(CollectedNode))
1457         Вызывает VisitedNodes.Add(CollectedNode)
1458         Вызывает OutCollectedNodes.Add(CollectedNode)
1460       Иначе
1463         Вызывает OutCollectedNodes.RemoveSingle(CollectedNode)
1464         Вызывает OutCollectedNodes.Add(CollectedNode)
```

<a id="sym-58207"></a>

## UOptimusDeformer::Compile

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 1498 · function

```
bool UOptimusDeformer::Compile()
```

AST · строки 1498–1607

```
1500 Если (!GetUpdateGraph())
1502   Объявляет — FOptimusCompilerDiagnostic Diagnostic;
1503   Записывает в Diagnostic.Level значение EOptimusDiagnosticLevel::Error
1504   Записывает в Diagnostic.Message значение LOCTEXT("NoGraphFound", "No update graph found. Compilation aborted.")
1506   Вызывает CompileBeginDelegate.Broadcast(this)
1507   Вызывает CompileMessageDelegate.Broadcast(Diagnostic)
1508   Вызывает CompileEndDelegate.Broadcast(this)
1510   Записывает в Status значение EOptimusDeformerStatus::HasErrors
1512   Возвращает false
1515 Объявляет — auto ClearCompiledData = [&]() { for (FOptimusComputeGraphInfo& GraphInfo : ComputeGraphs ) { Optimus::RemoveObject(GraphInfo.ComputeGraph); } ComputeGraphs.Reset(); DataInterfacePropertyOverrideMap.Reset(); ValueMap.Reset(); };
1526 Вызывает ClearCompiledData()
1528 Вызывает CompileBeginDelegate.Broadcast(this)
1531 Вызывает FlushRenderingCommands()
1533 Записывает в Status значение EOptimusDeformerStatus::Compiled
1535 Объявляет — auto ErrorReporter = [this]( EOptimusDiagnosticLevel InDiagnosticLevel, FText InMessage, const UObject* InObject) { FOptimusCompilerDiagnostic Diagnostic; Diagnostic.Level = InDiagnosticLevel; Diagnostic.Message = InMessage; Diagnostic.Object = InObject; CompileMessageDelegate.Broadcast(Diagnostic); SetStatusFromDiagnostic(InDiagnosticLevel); };
1549 Перебор — for (const UOptimusNodeGraph* Graph: Graphs)
1551   Если (Graph->GetGraphType() != EOptimusNodeGraphType::Function)
1553     Объявляет — FOptimusNodeGraphCompilationResult Result = CompileNodeGraphToComputeGraphs(Graph, ErrorReporter);
1554     Вызывает ComputeGraphs.Append(Result.ComputeGraphInfos)
1556     Вызывает DataInterfacePropertyOverrideMap.Append(Result.DataInterfacePropertyOverrideMap)
1559     Перебор — for (const TPair<FOptimusValueIdentifier, FOptimusValueDescription>& Pair : Result.ValueMap)
1561       Объявляет — const FOptimusValueIdentifier& ValueId = Pair.Key;
1562       Объявляет — const FOptimusValueDescription& ValueDescription = Pair.Value;
1564       Если (FOptimusValueDescription* ExistingDescription = ValueMap.Find(ValueId))
1566         Если (EnumHasAnyFlags(ValueDescription.ValueUsage, EOptimusValueUsage::CPU) && (!EnumHasAnyFlags(ExistingDescription->ValueUsage, EOptimusValueUsage::CPU)))
1569           Обновляет ExistingDescription->ValueUsage операцией |= с EOptimusValueUsage::CPU
1570           Записывает в ExistingDescription->Value значение ValueDescription.Value
1572         Иначе
1572           Если (EnumHasAnyFlags(ValueDescription.ValueUsage, EOptimusValueUsage::GPU) && (!EnumHasAnyFlags(ExistingDescription->ValueUsage, EOptimusValueUsage::GPU)))
1575             Обновляет ExistingDescription->ValueUsage операцией |= с EOptimusValueUsage::GPU
1576             Записывает в ExistingDescription->ShaderValue значение ValueDescription.ShaderValue
1579       Иначе
1581         Вызывает ValueMap.Add(Pair)
1587 Вызывает CompileEndDelegate.Broadcast(this)
1589 Если (Status == EOptimusDeformerStatus::HasErrors)
1591   Вызывает ClearCompiledData()
1592   Возвращает false
1595 Ветка препроцессора — #if WITH_EDITOR
1598   Вызывает FlushShaderFileCache()
1601 Перебор — for (const FOptimusComputeGraphInfo& ComputeGraphInfo: ComputeGraphs)
1603   Вызывает ComputeGraphInfo.ComputeGraph->UpdateResources()
1606 Возвращает true
```

<a id="sym-58208"></a>

## UOptimusDeformer::Compile::__anon1befece30202

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 1516 · function

```
UOptimusDeformer::Compile::__anon1befece30202()
```

Лямбда AST · строки 1516–1524

```
1515 Захват лямбды — [&]
1517 Перебор — for (FOptimusComputeGraphInfo& GraphInfo : ComputeGraphs )
1519   Вызывает Optimus::RemoveObject(GraphInfo.ComputeGraph)
1521 Вызывает ComputeGraphs.Reset()
1522 Вызывает DataInterfacePropertyOverrideMap.Reset()
1523 Вызывает ValueMap.Reset()
```

<a id="sym-58209"></a>

## UOptimusDeformer::Compile::__anon1befece30302

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 1539 · function

```
UOptimusDeformer::Compile::__anon1befece30302( EOptimusDiagnosticLevel InDiagnosticLevel, FText InMessage, const UObject* InObject)
```

Лямбда AST · строки 1539–1547

```
1535 Захват лямбды — [this]
1540 Объявляет — FOptimusCompilerDiagnostic Diagnostic;
1541 Записывает в Diagnostic.Level значение InDiagnosticLevel
1542 Записывает в Diagnostic.Message значение InMessage
1543 Записывает в Diagnostic.Object значение InObject
1544 Вызывает CompileMessageDelegate.Broadcast(Diagnostic)
1546 Вызывает SetStatusFromDiagnostic(InDiagnosticLevel)
```

<a id="sym-58210"></a>

## UOptimusDeformer::GetAllNodesOfClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 1610 · function

```
TArray<UOptimusNode * > UOptimusDeformer::GetAllNodesOfClass(UClass * InNodeClass) const
```

AST · строки 1610–1636

```
1612 Если (!ensure(InNodeClass->IsChildOf<UOptimusNode>()))
1614   Возвращает {}
1617 Объявляет — TArray<UOptimusNodeGraph*> GraphsToSearch = Graphs;
1618 Объявляет — TArray<UOptimusNode*> NodesFound;
1620 Цикл с условием — while(!GraphsToSearch.IsEmpty())
1622   Объявляет — const UOptimusNodeGraph* CurrentGraph = GraphsToSearch.Pop(EAllowShrinking::No);
1624   Перебор — for (UOptimusNode* Node: CurrentGraph->GetAllNodes())
1626     Если (Node->GetClass()->IsChildOf(InNodeClass))
1628       Вызывает NodesFound.Add(Node)
1632   Вызывает GraphsToSearch.Append(CurrentGraph->GetGraphs())
1635 Возвращает NodesFound
```

<a id="sym-58211"></a>

## UOptimusDeformer::OnGraphRenamedOrRemoved

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 1638 · function

```
void UOptimusDeformer::OnGraphRenamedOrRemoved(UOptimusNodeGraph * InGraph) const
```

AST · строки 1638–1669

```
1640 Если (UOptimusFunctionNodeGraph* FunctionNodeGraph = Cast<UOptimusFunctionNodeGraph>(InGraph))
1642   Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
1643   Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
1645   Объявляет — TArray<FAssetIdentifier> Referencers;
1646   Объявляет — FAssetIdentifier Source(InGraph->GetPackage()->GetFName(), NAME_None);
1647   Вызывает AssetRegistry.GetReferencers(Source, Referencers)
1649   Вызывает Referencers.Add(Source)
1651   Перебор — for (const FAssetIdentifier& Referencer : Referencers)
1653     Объявляет — TArray<FAssetData> Assets;
1654     Вызывает AssetRegistry.GetAssetsByPackageName(Referencer.PackageName, Assets)
1656     Перебор — for (const FAssetData& Asset : Assets)
1658       Если (Asset.IsInstanceOf(UOptimusDeformer::StaticClass()))
1660         Объявляет — constexpr bool bLoad = false;
1661         Если (UOptimusDeformer* ReferencerDeformer = Cast<UOptimusDeformer>(Asset.FastGetAsset(bLoad)))
1663           Вызывает ReferencerDeformer->UpdateFunctionReferenceNodeDisplayName(FunctionNodeGraph->GetGraphIdentifier())
```

<a id="sym-58212"></a>

## UOptimusDeformer::UpdateFunctionReferenceNodeDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 1671 · function

```
void UOptimusDeformer::UpdateFunctionReferenceNodeDisplayName(const FOptimusFunctionGraphIdentifier & InRenamedFunction)
```

AST · строки 1671–1682

```
1673 Объявляет — TArray<UOptimusNode*> FunctionNodes = GetAllNodesOfClass(UOptimusNode_FunctionReference::StaticClass());
1674 Перебор — for (UOptimusNode* Node: FunctionNodes)
1676   Объявляет — UOptimusNode_FunctionReference* ReferenceNode = CastChecked<UOptimusNode_FunctionReference>(Node);
1677   Если (ReferenceNode->GetReferencedFunctionGraphIdentifier() == InRenamedFunction)
1679     Вызывает ReferenceNode->UpdateDisplayName()
```

<a id="sym-58213"></a>

## FOptimusInstancedNode::FOptimusInstancedNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 1689 · prototype

```
FOptimusInstancedNode::FOptimusInstancedNode()
```

Явное объявление · строки 1689–1689

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-58214"></a>

## FOptimusInstancedNode::FOptimusInstancedNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 1690 · function

```
FOptimusInstancedNode::FOptimusInstancedNode(const FOptimusRoutedConstNode & InRoutedNode,const int32 InLoopIndex)
```

AST · строки 1690–1693

```
1690 Инициализирует — : RoutedNode(InRoutedNode), LoopIndex(InLoopIndex)
1692 Пустое тело функции.
```

<a id="sym-58215"></a>

## GetTypeHash

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 1695 · function

```
uint32 GetTypeHash(const FOptimusInstancedNode & InNode)
```

AST · строки 1695–1698

```
1697 Возвращает HashCombineFast(GetTypeHash(InNode.RoutedNode), InNode.LoopIndex)
```

<a id="sym-58216"></a>

## FOptimusInstancedNode::operator ==

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 1700 · function

```
bool FOptimusInstancedNode::operator ==(const FOptimusInstancedNode & InOther) const
```

AST · строки 1700–1703

```
1702 Возвращает RoutedNode == InOther.RoutedNode && LoopIndex == InOther.LoopIndex
```

<a id="sym-58217"></a>

## GetTypeHash

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 1711 · function

```
uint32 GetTypeHash(const FOptimusInstancedPin & InPin)
```

AST · строки 1711–1714

```
1713 Возвращает HashCombineFast(GetTypeHash(InPin.InstancedNode), GetTypeHash(InPin.Pin))
```

<a id="sym-58218"></a>

## FOptimusInstancedPin::operator ==

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 1716 · function

```
bool FOptimusInstancedPin::operator ==(const FOptimusInstancedPin & InOther) const
```

AST · строки 1716–1719

```
1718 Возвращает InstancedNode == InOther.InstancedNode && Pin == InOther.Pin
```

<a id="sym-58219"></a>

## UOptimusDeformer::CompileNodeGraphToComputeGraphs

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 1723 · function

```
FOptimusNodeGraphCompilationResult UOptimusDeformer::CompileNodeGraphToComputeGraphs(const UOptimusNodeGraph * InNodeGraph,TFunction<void (EOptimusDiagnosticLevel,FText,const UObject *)> InErrorReporter)
```

AST · строки 1723–3212

```
1728 Объявляет — auto AddDiagnostic = [ErrorReporter=InErrorReporter]( EOptimusDiagnosticLevel InLevel, FText InMessage, const UOptimusNode* InNode = nullptr) { // Only raise the diagnostic level. if (InNode && InNode->GetDiagnosticLevel() < InLevel) { const_cast<UOptimusNode*>(InNode)->SetDiagnosticLevel(InLevel); } ErrorReporter(InLevel, InMessage, InNode); };
1743 Если (InNodeGraph->GetAllNodes().IsEmpty())
1745   Возвращает {}
1749 Перебор — for (UOptimusNode* Node: InNodeGraph->GetAllNodes())
1751   Вызывает Node->SetDiagnosticLevel(EOptimusDiagnosticLevel::None)
1756 Объявляет — TArray<const UOptimusNode*> TerminalNodes;
1758 Перебор — for (const UOptimusNode* Node: InNodeGraph->GetAllNodes())
1760   Объявляет — bool bConnectedInput = false;
1762   Объявляет — const IOptimusDataInterfaceProvider* DataInterfaceProviderNode = Cast<const IOptimusDataInterfaceProvider>(Node);
1764   Если (DataInterfaceProviderNode)
1766     Перебор — for (const UOptimusNodePin* Pin: Node->GetPins())
1769       Если (!ensure(!Pin->IsGroupingPin()))
1771         Переходит к следующей итерации — continue;
1774       Если (Pin->GetDirection() == EOptimusNodePinDirection::Input && Pin->GetConnectedPins().Num())
1776         Записывает в bConnectedInput значение true
1778       Если (Pin->GetDirection() == EOptimusNodePinDirection::Output)
1780         Записывает в DataInterfaceProviderNode значение nullptr
1781         Выходит из ближайшего цикла или switch — break;
1785   Если (DataInterfaceProviderNode && bConnectedInput)
1787     Вызывает TerminalNodes.Add(Node)
1791 Если (TerminalNodes.IsEmpty())
1793   Объявляет — FText WarnMessage = FText::Format(LOCTEXT("NoOutputDataInterfaceFound", "No connected output data interface nodes found. Compilation for Graph: {0} aborted."), FText::FromString(InNodeGraph->GetCollectionPath()));
1796   Вызывает AddDiagnostic(EOptimusDiagnosticLevel::Warning, WarnMessage)
1797   Возвращает {}
1800 Объявляет — TArray<FOptimusRoutedConstNode> ConnectedNodes;
1801 Объявляет — TMap<FOptimusRoutedConstNode, TArray<FOptimusRoutedConstNode>> NodeToInputNodes;
1802 Объявляет — TMap<FOptimusRoutedConstNode, TArray<FOptimusRoutedConstNode>> NodeToOutputNodes;
1803 Вызывает CollectNodes(TerminalNodes, ConnectedNodes, NodeToInputNodes, NodeToOutputNodes)
1807 Вызывает Algo::Reverse(ConnectedNodes.GetData(), ConnectedNodes.Num())
1810 Объявляет — bool bValidationFailed = false;
1811 Перебор — for (FOptimusRoutedConstNode ConnectedNode: ConnectedNodes)
1813   Объявляет — TOptional<FText> ErrorMessage = ConnectedNode.Node->ValidateForCompile(ConnectedNode.TraversalContext);
1814   Если (ErrorMessage.IsSet())
1816     Записывает в bValidationFailed значение true
1817     Вызывает AddDiagnostic(EOptimusDiagnosticLevel::Error, *ErrorMessage, ConnectedNode.Node)
1820 Если (bValidationFailed)
1822   Возвращает {}
1826 Объявляет — TSet<FOptimusRoutedConstNode> LoopTerminalToSkip;
1827 Перебор — for (const FOptimusRoutedConstNode& ConnectedNode : ConnectedNodes )
1829   Если (const UOptimusNode_LoopTerminal* LoopTerminal = Cast<const UOptimusNode_LoopTerminal>(ConnectedNode.Node); LoopTerminal && LoopTerminal->GetLoopCount() == 0)
1832     Вызывает LoopTerminalToSkip.Add(ConnectedNode)
1837 Объявляет — TMap<FOptimusRoutedConstNode, TArray<FOptimusRoutedConstNode>> LoopEntryToKernelNodes;
1838 Объявляет — TMap<FOptimusRoutedConstNode, FOptimusRoutedConstNode> KernelNodeToLoopEntry;
1839 Объявляет — TSet<FOptimusRoutedConstNode> KernelToSkip;
1841 Перебор — for (const FOptimusRoutedConstNode& ConnectedNode : ConnectedNodes )
1843   Если (Cast<const IOptimusComputeKernelProvider>(ConnectedNode.Node))
1845     Объявляет — TSet<FOptimusRoutedConstNode> LoopTerminals = ConnectedNode.Node->GetOwningGraph()->GetLoopEntryTerminalForNode(ConnectedNode.Node, ConnectedNode.TraversalContext);
1846     Если (LoopTerminals.Num() > 0)
1848       Объявляет — FOptimusRoutedConstNode LoopEntry= *LoopTerminals.CreateConstIterator();
1850       Вызывает LoopEntryToKernelNodes.FindOrAdd(LoopEntry).Add(ConnectedNode)
1851       Записывает в KernelNodeToLoopEntry.Add(ConnectedNode) значение LoopEntry
1853       Если (LoopTerminalToSkip.Contains(LoopEntry))
1855         Вызывает KernelToSkip.Add(ConnectedNode)
1862 Цикл — for (int32 Index = ConnectedNodes.Num() - 1; Index >= 0 ; Index-- )
1864   Объявляет — const FOptimusRoutedConstNode& ConnectedNode = ConnectedNodes[Index];
1866   Если (Cast<const IOptimusComputeKernelProvider>(ConnectedNode.Node))
1868     Объявляет — bool bShouldSkip = true;
1869     Перебор — for (const FOptimusRoutedConstNode& OutputNode : NodeToOutputNodes[ConnectedNode])
1872       Если (!KernelToSkip.Contains(OutputNode))
1874         Записывает в bShouldSkip значение false
1878     Если (bShouldSkip)
1880       Вызывает KernelToSkip.Add(ConnectedNode)
1885 Объявляет — TMap<FOptimusRoutedConstNodePin, FOptimusRoutedConstNodePin> LoopTerminalInputPinToSource;
1887 Перебор — for (FOptimusRoutedConstNode ConnectedNode : ConnectedNodes)
1889   Если (const UOptimusNode_LoopTerminal* LoopTerminal = Cast<const UOptimusNode_LoopTerminal>(ConnectedNode.Node))
1891     Если (LoopTerminal->GetTerminalType() == EOptimusTerminalType::Return && LoopTerminalToSkip.Contains(ConnectedNode))
1893       Переходит к следующей итерации — continue;
1896     Перебор — for (UOptimusNodePin* InputPin : LoopTerminal->GetPinsByDirection(EOptimusNodePinDirection::Input, true))
1898       Объявляет — FOptimusRoutedConstNodePin InputRoutedPin = {InputPin, ConnectedNode.TraversalContext};
1899       Объявляет — TOptional<FOptimusRoutedConstNodePin> SourcePin;
1901       Объявляет — FOptimusRoutedConstNodePin WorkPin = InputRoutedPin;
1902       Объявляет — TQueue<FOptimusRoutedConstNodePin> PinQueue;
1903       Объявляет — TSet<FOptimusRoutedConstNodePin> VisitedPin;
1904       Вызывает PinQueue.Enqueue(WorkPin)
1905       Цикл с условием — while(PinQueue.Dequeue(WorkPin))
1907         Если (!ensure(!VisitedPin.Contains(WorkPin)))
1910           Переходит к следующей итерации — continue;
1912         Вызывает VisitedPin.Add(WorkPin)
1914         Объявляет — TArray<FOptimusRoutedNodePin> NextRoutedPin = WorkPin.NodePin->GetConnectedPinsWithRouting(WorkPin.TraversalContext);
1916         Если (NextRoutedPin.Num() == 1)
1918           Объявляет — UOptimusNodePin* NextPin = NextRoutedPin[0].NodePin;
1919           Объявляет — FOptimusRoutedConstNode NextRoutedNode = {NextPin->GetOwningNode(), NextRoutedPin[0].TraversalContext};
1920           Если (const UOptimusNode_LoopTerminal* NextLoopTerminal = Cast<UOptimusNode_LoopTerminal>(NextRoutedNode.Node))
1923             Если (LoopTerminal->GetTerminalType() == EOptimusTerminalType::Entry)
1925               Если (ensure(NextLoopTerminal->GetTerminalType() == EOptimusTerminalType::Return))
1927                 Если (LoopTerminalToSkip.Contains(NextRoutedNode))
1929                   Записывает в NextPin значение NextLoopTerminal->GetPinCounterpart(NextPin, EOptimusTerminalType::Entry)
1931                 Иначе
1933                   Записывает в NextPin значение NextLoopTerminal->GetPinCounterpart(NextPin, EOptimusTerminalType::Return)
1938             Иначе
1940               Если (ensure(NextLoopTerminal->GetTerminalType() == EOptimusTerminalType::Entry))
1942                 Если (ensure(!LoopTerminalToSkip.Contains(NextRoutedNode)))
1944                   Записывает в NextPin значение NextLoopTerminal->GetPinCounterpart(NextPin, EOptimusTerminalType::Entry)
1949             Вызывает PinQueue.Enqueue({NextPin,NextRoutedPin[0].TraversalContext})
1951           Иначе
1953             Записывает в SourcePin значение {NextRoutedPin[0].NodePin,NextRoutedPin[0].TraversalContext}
1958       Если (SourcePin)
1960         Вызывает LoopTerminalInputPinToSource.Add(InputRoutedPin, *SourcePin)
1966 Объявляет — TSet<EOptimusNodeGraphType> GraphTypes;
1967 Объявляет — TMap<FOptimusRoutedConstNode, EOptimusNodeGraphType> KernelToGraphType;
1969 Перебор — for (FOptimusRoutedConstNode ConnectedNode : ConnectedNodes)
1971   Если (Cast<const IOptimusComputeKernelProvider>(ConnectedNode.Node))
1973     Если (InNodeGraph->GraphType != EOptimusNodeGraphType::Update)
1975       Записывает в KernelToGraphType.Add(ConnectedNode) значение InNodeGraph->GraphType
1976       Вызывает GraphTypes.Add(InNodeGraph->GraphType)
1978     Иначе
1980       Если (ConnectedNode.Node->GetOwningGraph()->DoesNodeHaveMutableInput(ConnectedNode.Node, ConnectedNode.TraversalContext))
1982         Записывает в KernelToGraphType.Add(ConnectedNode) значение EOptimusNodeGraphType::Update
1983         Вызывает GraphTypes.Add(EOptimusNodeGraphType::Update)
1985       Иначе
1987         Записывает в KernelToGraphType.Add(ConnectedNode) значение EOptimusNodeGraphType::Setup
1988         Вызывает GraphTypes.Add(EOptimusNodeGraphType::Setup)
1995 Объявляет — TArray<FOptimusInstancedNode> InstancedNodes;
1996 Объявляет — TMap<FOptimusRoutedConstNode, int32> NodeToMaxLoopIndex;
1998 Перебор — for (const FOptimusRoutedConstNode& ConnectedNode : ConnectedNodes)
2000   Если (KernelToSkip.Contains(ConnectedNode))
2002     Переходит к следующей итерации — continue;
2005   Если (const UOptimusNode_LoopTerminal* LoopTerminal = Cast<const UOptimusNode_LoopTerminal>(ConnectedNode.Node))
2007     Если (!LoopTerminalToSkip.Contains(ConnectedNode))
2009       Если (LoopTerminal->GetTerminalType() == EOptimusTerminalType::Return)
2011         Объявляет — FOptimusRoutedConstNode LoopEntry = {LoopTerminal->GetOtherTerminal(), ConnectedNode.TraversalContext};
2014         Если (const TArray<FOptimusRoutedConstNode>* LoopedKernelNodes = LoopEntryToKernelNodes.Find(LoopEntry))
2016           Цикл — for (int32 Index = 1; Index < LoopTerminal->GetLoopCount(); Index++)
2018             Перебор — for (const FOptimusRoutedConstNode& KernelNode : *LoopedKernelNodes)
2020               Вызывает InstancedNodes.Add({ KernelNode , Index })
2024           Перебор — for (const FOptimusRoutedConstNode& KernelNode : *LoopedKernelNodes)
2026             Записывает в NodeToMaxLoopIndex.FindOrAdd(KernelNode) значение LoopTerminal->GetLoopCount() - 1
2033   Вызывает InstancedNodes.Add({ConnectedNode, 0})
2034   Записывает в NodeToMaxLoopIndex.FindOrAdd(ConnectedNode) значение 0
2038 Объявляет — TMap<FOptimusInstancedPin, FOptimusInstancedPin> TargetPinToSourcePin;
2040 Перебор — for (const FOptimusInstancedNode& InstancedNode : InstancedNodes )
2042   Объявляет — const FOptimusRoutedConstNode& ThisRoutedNode = InstancedNode.RoutedNode;
2043   Объявляет — const UOptimusNode* ThisNode = ThisRoutedNode.Node;
2045   Если (Cast<const IOptimusComputeKernelProvider>(ThisNode) || Cast<const IOptimusDataInterfaceProvider>(ThisNode))
2047     Перебор — for (const UOptimusNodePin* Pin: ThisRoutedNode.Node->GetPinsByDirection(EOptimusNodePinDirection::Input, true))
2049       Если (Pin->IsGroupingPin())
2051         Переходит к следующей итерации — continue;
2054       Объявляет — FOptimusInstancedPin InstancedTargetPin = {InstancedNode, Pin};
2055       Объявляет — TArray<FOptimusRoutedNodePin> OtherPins = Pin->GetConnectedPinsWithRouting(ThisRoutedNode.TraversalContext);
2057       Если (OtherPins.Num() == 1)
2059         Объявляет — const UOptimusNodePin* OtherPin = OtherPins[0].NodePin;
2060         Объявляет — const UOptimusNode* OtherNode = OtherPin->GetOwningNode();
2062         Если (const UOptimusNode_LoopTerminal* LoopTerminal = Cast<const UOptimusNode_LoopTerminal>(OtherNode); LoopTerminal && !OtherPin->GetDataDomain().IsSingleton())
2067           Операция — enum class EAddType { LastInstance, PreviousInstance, AllButLastInstance, }
2074           Объявляет — auto AddConnections = [&LoopTerminalInputPinToSource, &NodeToMaxLoopIndex, &TargetPinToSourcePin, InstancedTargetPin, &TraversalContext = OtherPins[0].TraversalContext] (UOptimusNodePin* InLoopTerminalInputPin, EAddType InType) { if (const FOptimusRoutedConstNodePin* SourcePin = LoopTerminalInputPinToSource.Find({InLoopTerminalInputPin, TraversalContext})) { const FOptimusRoutedConstNode SourceRoutedNode = {SourcePin->NodePin->GetOwningNode(), SourcePin->TraversalContext}; if (InType != EAddType::AllButLastInstance) { int32 SourceLoopIndex = NodeToMaxLoopIndex[SourceRoutedNode]; if (InType == EAddType::LastInstance) { SourceLoopIndex = NodeToMaxLoopIndex[SourceRoutedNode]; } else if (InType == EAddType::PreviousInstance) { SourceLoopIndex = FMath::Clamp(InstancedTargetPin.InstancedNode.LoopIndex - 1, 0, NodeToMaxLoopIndex[SourceRoutedNode]); } const FOptimusInstancedPin InstancedSourcePin = {FOptimusInstancedNode(SourceRoutedNode, SourceLoopIndex), SourcePin->NodePin}; TargetPinToSourcePin.Add(InstancedTargetPin) = InstancedSourcePin; } else if (InType == EAddType::AllButLastInstance) { // The last Instance is excluded since something out of the loop links to it for (int32 SourceLoopIndex = 0; SourceLoopIndex < NodeToMaxLoopIndex[SourceRoutedNode]; SourceLoopIndex++) { const FOptimusInstancedPin InstancedSourcePin = {FOptimusInstancedNode(SourceRoutedNode, SourceLoopIndex), SourcePin->NodePin}; TargetPinToSourcePin.Add(InstancedTargetPin) = InstancedSourcePin; } } } };
2107           Объявляет — FOptimusRoutedConstNode OtherRoutedNode = {OtherNode, OtherPins[0].TraversalContext};
2109           Объявляет — UOptimusNodePin* EntryInputPin = LoopTerminal->GetPinCounterpart(OtherPin, EOptimusTerminalType::Entry);
2110           Объявляет — UOptimusNodePin* ReturnInputPin = LoopTerminal->GetPinCounterpart(OtherPin, EOptimusTerminalType::Return);
2112           Если (LoopTerminal->GetTerminalType() == EOptimusTerminalType::Entry)
2114             Если (!LoopTerminalToSkip.Contains(OtherRoutedNode))
2116               Если (Cast<const IOptimusDataInterfaceProvider>(ThisNode))
2118                 Вызывает AddConnections(EntryInputPin, EAddType::LastInstance)
2120                 Если (LoopTerminal->GetLoopCount() > 1)
2122                   Вызывает AddConnections(ReturnInputPin, EAddType::AllButLastInstance)
2126               Иначе
2126                 Если (Cast<const IOptimusComputeKernelProvider>(ThisNode))
2128                   Если (InstancedNode.LoopIndex == 0)
2130                     Вызывает AddConnections(EntryInputPin, EAddType::LastInstance)
2132                   Иначе
2134                     Вызывает AddConnections(ReturnInputPin, EAddType::PreviousInstance)
2139           Иначе
2143             Объявляет — UOptimusNodePin* LoopTerminalInputPin = nullptr;
2144             Если (LoopTerminalToSkip.Contains(OtherRoutedNode))
2146               Записывает в LoopTerminalInputPin значение EntryInputPin
2148             Иначе
2150               Записывает в LoopTerminalInputPin значение ReturnInputPin
2153             Вызывает AddConnections(LoopTerminalInputPin, EAddType::LastInstance)
2156         Иначе
2162           Объявляет — const FOptimusRoutedConstNode SourceRoutedNode = {OtherNode, OtherPins[0].TraversalContext};
2163           Объявляет — const int32 SourceLoopIndex = FMath::Clamp(InstancedNode.LoopIndex, 0, NodeToMaxLoopIndex[SourceRoutedNode]);
2165           Объявляет — const FOptimusInstancedPin InstancedSourcePin = {FOptimusInstancedNode(SourceRoutedNode, SourceLoopIndex), OtherPin};
2166           Записывает в TargetPinToSourcePin.Add(InstancedTargetPin) значение InstancedSourcePin
2173 Объявляет — TMap<FOptimusInstancedPin, TArray<FOptimusInstancedPin>> SourcePinToTargetPins;
2174 Перебор — for (TPair<FOptimusInstancedPin, FOptimusInstancedPin> LinkedPins : TargetPinToSourcePin)
2176   Вызывает SourcePinToTargetPins.FindOrAdd(LinkedPins.Value).Add(LinkedPins.Key)
2179 Объявляет — TMap<FOptimusInstancedPin, TArray<FOptimusInstancedPin>> LinksToInsertCopyKernel;
2180 Перебор — for (TPair<FOptimusInstancedPin, TArray<FOptimusInstancedPin>> OutputLink : SourcePinToTargetPins)
2182   Объявляет — const FOptimusInstancedPin& SourcePin = OutputLink.Key;
2183   Объявляет — const UOptimusNode* SourceNode = SourcePin.InstancedNode.RoutedNode.Node;
2185   Перебор — for (const FOptimusInstancedPin& TargetPin : OutputLink.Value)
2187     Объявляет — const UOptimusNode* TargetNode = TargetPin.InstancedNode.RoutedNode.Node;
2189     Если (Cast<const IOptimusDataInterfaceProvider>(TargetNode))
2191       Если (Cast<const IOptimusDataInterfaceProvider>(SourceNode))
2193         Вызывает LinksToInsertCopyKernel.FindOrAdd(SourcePin).Add(TargetPin)
2195       Иначе
2195         Если (Cast<const IOptimusValueProvider>(SourceNode))
2197           Если (const IOptimusPropertyPinProvider* PropertyPinProvider = Cast<const IOptimusPropertyPinProvider>(TargetNode))
2200             Если (PropertyPinProvider->GetPropertyPins().Contains(TargetPin.Pin))
2202               Переходит к следующей итерации — continue;
2206           Вызывает LinksToInsertCopyKernel.FindOrAdd(SourcePin).Add(TargetPin)
2213 Объявляет — TArray<const UOptimusNode *> ActiveValueNodes;
2214 Объявляет — TMap<const UOptimusNode*, EOptimusValueUsage> ValueNodeUsageMap;
2215 Объявляет — TMap<FOptimusRoutedConstNode, FOptimusRoutedConstNode> ConstantNodeOverrideMap;
2218 Цикл — for (int32 Index = ConnectedNodes.Num() - 1; Index >= 0; Index--)
2220   Объявляет — const FOptimusRoutedConstNode& ConnectedNode = ConnectedNodes[Index];
2221   Объявляет — const UOptimusNode* Node = ConnectedNode.Node;
2222   Если (Cast<IOptimusValueProvider>(Node))
2224     Объявляет — EOptimusValueUsage ValueUsage = EOptimusValueUsage::None;
2226     Если (Cast<UOptimusNode_ConstantValue>(Node))
2228       Объявляет — TArray<UOptimusNodePin*> InputPins = Node->GetPinsByDirection(EOptimusNodePinDirection::Input, true);
2229       Объявляет — TArray<FOptimusRoutedNodePin> SourcePins = InputPins[0]->GetConnectedPinsWithRouting(ConnectedNode.TraversalContext);
2230       Если (SourcePins.Num() == 0)
2233         Если (!ActiveValueNodes.Contains(Node))
2235           Вызывает ActiveValueNodes.Add(Node)
2238       Иначе
2241         Объявляет — FOptimusRoutedConstNode SourceNode = {SourcePins[0].NodePin->GetOwningNode(), SourcePins[0].TraversalContext};
2242         Вызывает ConstantNodeOverrideMap.Add(ConnectedNode, SourceNode)
2245     Иначе
2248       Если (!ActiveValueNodes.Contains(Node))
2250         Вызывает ActiveValueNodes.Add(Node)
2254     Объявляет — TArray<UOptimusNodePin*> OutputPins = Node->GetPinsByDirection(EOptimusNodePinDirection::Output, false);
2255     Вызывает check(OutputPins.Num() == 1)
2257     Объявляет — const UOptimusNodePin* OutputPin = OutputPins[0];
2258     Объявляет — TArray<FOptimusRoutedNodePin> OtherPins = OutputPin->GetConnectedPinsWithRouting(ConnectedNode.TraversalContext);
2260     Перебор — for (const FOptimusRoutedNodePin& RoutedOtherPin : OtherPins)
2262       Объявляет — const UOptimusNodePin* OtherPin = RoutedOtherPin.NodePin;
2263       Объявляет — const UOptimusNode* OtherNode = OtherPin->GetOwningNode();
2264       Если (const IOptimusPropertyPinProvider* PropertyPinProvider = Cast<const IOptimusPropertyPinProvider>(OtherNode))
2266         Если (PropertyPinProvider->GetPropertyPins().Contains(OtherPin))
2269           Обновляет ValueUsage операцией |= с EOptimusValueUsage::CPU
2270           Переходит к следующей итерации — continue;
2275       Если (Cast<IOptimusValueProvider>(OtherNode))
2277         Обновляет ValueUsage операцией |= с ValueNodeUsageMap[OtherNode]
2278         Переходит к следующей итерации — continue;
2282       Обновляет ValueUsage операцией |= с EOptimusValueUsage::GPU
2285     Объявляет — EOptimusValueUsage& ValueUsageRef = ValueNodeUsageMap.FindOrAdd(Node);
2286     Обновляет ValueUsageRef операцией |= с ValueUsage
2293 Объявляет — UOptimusComponentSourceBinding* GraphDataComponentBinding = Bindings->Bindings[0];
2295 Объявляет — TMap<const UComputeDataInterface*, int32> DataInterfaceToBindingIndexMap;
2298 Объявляет — TMap<FOptimusRoutedConstNode, UOptimusComputeDataInterface*> NodeDataInterfaceMap;
2300 Объявляет — TMap<FOptimusRoutedConstNode, TArray<UOptimusComputeDataInterface*>> LoopEntryToLoopDataInterfaces;
2302 Перебор — for (const FOptimusRoutedConstNode& ConnectedNode : ConnectedNodes)
2304   Если (const IOptimusDataInterfaceProvider* NodeDataInterfaceProvider = Cast<const IOptimusDataInterfaceProvider>(ConnectedNode.Node))
2307     Объявляет — UOptimusComputeDataInterface* DataInterface = NodeDataInterfaceProvider->GetDataInterface(this);
2308     Если (!DataInterface)
2310       Вызывает AddDiagnostic(EOptimusDiagnosticLevel::Error, LOCTEXT("NoDataInterfaceOnProvider", "No data interface object returned from node. Compilation aborted."))
2311       Возвращает {}
2314     Вызывает NodeDataInterfaceMap.Add(ConnectedNode, DataInterface)
2315     Записывает в DataInterfaceToBindingIndexMap.Add(DataInterface) значение NodeDataInterfaceProvider->GetComponentBinding(ConnectedNode.TraversalContext)->GetIndex()
2317   Иначе
2317     Если (const UOptimusNode_LoopTerminal* LoopTerminal = Cast<const UOptimusNode_LoopTerminal>(ConnectedNode.Node))
2319       Если (LoopTerminal->GetTerminalType() == EOptimusTerminalType::Entry)
2321         Объявляет — TArray<UOptimusComputeDataInterface*>& LoopDataInterfaces = LoopEntryToLoopDataInterfaces.Add(ConnectedNode);
2322         Цикл — for (int32 LoopIndex = 0; LoopIndex < LoopTerminal->GetLoopCount(); LoopIndex++)
2324           Объявляет — UOptimusLoopTerminalDataInterface* LoopDataInterface = NewObject<UOptimusLoopTerminalDataInterface>(this);
2325           Записывает в LoopDataInterface->Index значение LoopIndex
2326           Записывает в LoopDataInterface->Count значение LoopTerminal->GetLoopCount()
2327           Вызывает LoopDataInterfaces.Add(LoopDataInterface)
2329           Записывает в DataInterfaceToBindingIndexMap.Add(LoopDataInterface) значение GraphDataComponentBinding->GetIndex()
2335 Объявляет — TMap<FOptimusValueIdentifier, FOptimusValueDescription> NodeGraphValueMap;
2338 Объявляет — UOptimusGraphDataInterface* GraphDataInterface = NewObject<UOptimusGraphDataInterface>(this);
2339 Записывает в DataInterfaceToBindingIndexMap.Add(GraphDataInterface) значение GraphDataComponentBinding->GetIndex()
2341 Объявляет — TArray<FOptimusGraphVariableDescription> ValueNodeDescriptions;
2342 Вызывает ValueNodeDescriptions.Reserve(ActiveValueNodes.Num())
2344 Перебор — for (const UOptimusNode* ValueNode : ActiveValueNodes)
2346   Объявляет — const IOptimusValueProvider* ValueProvider = CastChecked<IOptimusValueProvider>(ValueNode);
2347   Объявляет — FOptimusValueIdentifier ValueId = ValueProvider->GetValueIdentifier();
2348   Объявляет — EOptimusValueUsage ValueUsage = ValueNodeUsageMap[ValueNode];
2350   Объявляет — FOptimusValueDescription& Description = NodeGraphValueMap.FindOrAdd(ValueId);
2351   Записывает в Description.DataType значение ValueProvider->GetValueDataType()
2352   Обновляет Description.ValueUsage операцией |= с ValueUsage
2354   Если (EnumHasAnyFlags(Description.ValueUsage, EOptimusValueUsage::CPU) && !Description.Value.IsInitialized())
2356     Записывает в Description.Value значение ValueProvider->GetValue()
2358   Если (EnumHasAnyFlags(Description.ValueUsage, EOptimusValueUsage::GPU) && !Description.ShaderValue.IsValid())
2360     Записывает в Description.ShaderValue значение ValueProvider->GetValue().GetShaderValue(ValueProvider->GetValueDataType())
2364     Объявляет — FOptimusGraphVariableDescription ValueNodeDescription;
2364     Операция — ;
2365     Записывает в ValueNodeDescription.ValueId значение ValueProvider->GetValueIdentifier()
2366     Записывает в ValueNodeDescription.Name значение ValueNodeDescription.ValueId.Name.ToString()
2367     Записывает в ValueNodeDescription.ValueType значение ValueProvider->GetValueDataType()->ShaderValueType
2369     Вызывает ValueNodeDescriptions.Add(MoveTemp(ValueNodeDescription))
2372 Вызывает GraphDataInterface->Init(ValueNodeDescriptions)
2375 Объявляет — TMap<FOptimusInstancedNode, UComputeDataInterface*> KernelDataInterfaceMap;
2376 Объявляет — TMap<FOptimusInstancedNode, FOptimus_KernelInputMap> KernelInputMap;
2377 Объявляет — TMap<FOptimusInstancedNode, FOptimus_KernelOutputMap> KernelOutputMap;
2382 Объявляет — TMap<FOptimusInstancedNode, TArray<FOptimusInstancedNode>> KernelToDirectlyWrittenDataInterfaceNodeMap;
2384 Объявляет — TMap<FOptimusInstancedPin, UOptimusComputeDataInterface*> KernelOutputDataInterfaceMap;
2386 Объявляет — TMap<TWeakObjectPtr<const UComputeDataInterface>, FOptimusDataInterfacePropertyOverrideInfo> NodeGraphDataInterfacePropertyOverrideMap;
2388 Объявляет — auto GetRootValueProviderPin = [&ConstantNodeOverrideMap](const FOptimusRoutedConstNode& InStartNode) { const FOptimusRoutedConstNode* WorkItem = &InStartNode; while(const FOptimusRoutedConstNode* NextWorkItem = ConstantNodeOverrideMap.Find(*WorkItem)) { WorkItem = NextWorkItem; } const TArray<UOptimusNodePin*> NewSourcePins = WorkItem->Node->GetPinsByDirection(EOptimusNodePinDirection::Output, false); check(NewSourcePins.Num() == 1); return FOptimusRoutedConstNodePin{NewSourcePins[0], WorkItem->TraversalContext}; };
2402 Перебор — for (const FOptimusInstancedNode& InstancedNode : InstancedNodes )
2404   Объявляет — const FOptimusRoutedConstNode& RoutedNode = InstancedNode.RoutedNode;
2405   Объявляет — const UOptimusNode* Node = RoutedNode.Node;
2407   Если (const IOptimusComputeKernelProvider* KernelProvider = Cast<const IOptimusComputeKernelProvider>(Node))
2409     Объявляет — UComputeDataInterface* KernelDataInterface = KernelProvider->MakeKernelDataInterface(this);
2410     Объявляет — TSet<UOptimusComponentSourceBinding*> KernelPrimaryBindings = KernelProvider->GetPrimaryGroupPin()->GetComponentSourceBindingsRecursively(RoutedNode.TraversalContext);
2412     Если (!ensure(KernelPrimaryBindings.Num() == 1))
2414       Вызывает AddDiagnostic(EOptimusDiagnosticLevel::Error, FText::Format(LOCTEXT("InvalidComponentBindingForKernel", "Missing or multiple component bindings found in primary group of a kernel ({0}). Compilation aborted."), Node->GetDisplayName()), Node)
2418       Возвращает {}
2421     Объявляет — UOptimusComponentSourceBinding* KernelPrimaryBinding = *KernelPrimaryBindings.CreateConstIterator();
2422     Объявляет — int32 PrimaryBindingIndex = KernelPrimaryBinding->GetIndex();
2424     Вызывает KernelDataInterfaceMap.Add(InstancedNode, KernelDataInterface)
2425     Записывает в DataInterfaceToBindingIndexMap.Add(KernelDataInterface) значение PrimaryBindingIndex
2427     Вызывает KernelInputMap.Add(InstancedNode)
2428     Вызывает KernelOutputMap.Add(InstancedNode)
2429     Вызывает KernelToDirectlyWrittenDataInterfaceNodeMap.Add(InstancedNode)
2431     Перебор — for (const UOptimusNodePin* Pin: Node->GetPinsByDirection(EOptimusNodePinDirection::Input, true))
2433       Если (Pin->IsGroupingPin())
2435         Переходит к следующей итерации — continue;
2438       Объявляет — FOptimusInstancedPin InstancedPin = {InstancedNode, Pin};
2439       Если (FOptimusInstancedPin* SourceInstancedPin = TargetPinToSourcePin.Find(InstancedPin))
2441         Объявляет — const UOptimusNodePin* SourcePin = SourceInstancedPin->Pin;
2442         Объявляет — const FOptimusRoutedConstNode& SourceRoutedNode = SourceInstancedPin->InstancedNode.RoutedNode;
2444         Если (Cast<const IOptimusValueProvider>(SourcePin->GetOwningNode()))
2446           Записывает в KernelInputMap[InstancedNode].Add(Pin) значение {GraphDataInterface, GetRootValueProviderPin(SourceRoutedNode).NodePin}
2448         Иначе
2448           Если (UOptimusComputeDataInterface** NodeDataInterface = NodeDataInterfaceMap.Find(SourceRoutedNode))
2450             Записывает в KernelInputMap[InstancedNode].Add(Pin) значение {*NodeDataInterface, SourcePin}
2452           Иначе
2452             Если (UOptimusComputeDataInterface** KernelOutputDataInterface = KernelOutputDataInterfaceMap.Find(*SourceInstancedPin))
2454               Записывает в KernelInputMap[InstancedNode].Add(Pin) значение {*KernelOutputDataInterface, SourcePin}
2456             Иначе
2456               Если (Cast<const UOptimusNode_LoopTerminal>(SourcePin->GetOwningNode()) && Pin->GetDataDomain().IsSingleton())
2458                 Записывает в KernelInputMap[InstancedNode].Add(Pin) значение {LoopEntryToLoopDataInterfaces[SourceRoutedNode][InstancedNode.LoopIndex] , SourcePin}
2463     Перебор — for (const UOptimusNodePin* Pin: Node->GetPinsByDirection(EOptimusNodePinDirection::Output, true))
2465       Если (ensure(!Pin->GetDataDomain().IsSingleton()))
2467         Объявляет — FOptimusInstancedPin InstancedPin = {InstancedNode, Pin};
2469         Объявляет — bool bShouldCreateRawBuffer = false;
2470         Объявляет — bool bShouldUseImplicitPersistentDI = false;
2471         Объявляет — bool bShouldCopyToDataInterface = false;
2473         Если (KernelProvider->DoesOutputPinSupportAtomic(Pin) || KernelProvider->DoesOutputPinSupportRead(Pin))
2475           Записывает в bShouldCreateRawBuffer значение true
2476           Записывает в bShouldCopyToDataInterface значение true
2479         Объявляет — TArray<FOptimusInstancedPin> TargetDataInterfacePins;
2481         Если (TArray<FOptimusInstancedPin>* TargetInstancedPins = SourcePinToTargetPins.Find(InstancedPin))
2483           Перебор — for (const FOptimusInstancedPin& TargetInstancedPin : *TargetInstancedPins)
2485             Объявляет — const FOptimusRoutedConstNode TargetRoutedNode = TargetInstancedPin.InstancedNode.RoutedNode;
2486             Объявляет — const UOptimusNode* TargetNode = TargetRoutedNode.Node;
2488             Если (Cast<const IOptimusDataInterfaceProvider>(TargetNode))
2490               Если (InNodeGraph->GetGraphType() == EOptimusNodeGraphType::Update && KernelToGraphType[RoutedNode] == EOptimusNodeGraphType::Setup)
2493                 Записывает в bShouldCreateRawBuffer значение true
2494                 Записывает в bShouldUseImplicitPersistentDI значение true
2495                 Записывает в bShouldCopyToDataInterface значение true
2498               Вызывает TargetDataInterfacePins.Add(TargetInstancedPin)
2500             Иначе
2500               Если (Cast<const IOptimusComputeKernelProvider>(TargetNode))
2502                 Записывает в bShouldCreateRawBuffer значение true
2503                 Если (KernelToGraphType[RoutedNode] != KernelToGraphType[TargetRoutedNode])
2505                   Записывает в bShouldUseImplicitPersistentDI значение true
2511         Если (bShouldCreateRawBuffer)
2513           Объявляет — UOptimusRawBufferDataInterface* RawBufferDI = nullptr;
2514           Если (bShouldUseImplicitPersistentDI)
2516             Записывает в RawBufferDI значение NewObject<UOptimusImplicitPersistentBufferDataInterface>(this)
2517             Если (KernelProvider->DoesOutputPinSupportAtomic(Pin))
2519               Записывает в CastChecked<UOptimusImplicitPersistentBufferDataInterface>(RawBufferDI)->bZeroInitForAtomicWrites значение true
2522           Иначе
2524             Записывает в RawBufferDI значение NewObject<UOptimusTransientBufferDataInterface>(this)
2525             Если (KernelProvider->DoesOutputPinSupportAtomic(Pin))
2527               Записывает в CastChecked<UOptimusTransientBufferDataInterface>(RawBufferDI)->bZeroInitForAtomicWrites значение true
2531           Записывает в RawBufferDI->ValueType значение Pin->GetDataType()->ShaderValueType
2532           Записывает в RawBufferDI->DataDomain значение Pin->GetDataDomain()
2533           Записывает в RawBufferDI->ComponentSourceBinding значение KernelPrimaryBinding
2535           Записывает в KernelOutputDataInterfaceMap.Add(InstancedPin) значение RawBufferDI
2536           Записывает в DataInterfaceToBindingIndexMap.Add(RawBufferDI) значение PrimaryBindingIndex
2539           Вызывает KernelOutputMap[InstancedNode].FindOrAdd(Pin).Add({RawBufferDI, nullptr})
2542         Перебор — for (const FOptimusInstancedPin& TargetInstancedPin : TargetDataInterfacePins)
2544           Объявляет — const FOptimusInstancedNode& TargetInstancedNode = TargetInstancedPin.InstancedNode;
2545           Объявляет — const FOptimusRoutedConstNode& TargetRoutedNode = TargetInstancedNode.RoutedNode;
2546           Объявляет — const UOptimusNodePin* TargetPin = TargetInstancedPin.Pin;
2548           Если (bShouldCopyToDataInterface)
2550             Вызывает check(bShouldCreateRawBuffer)
2551             Вызывает LinksToInsertCopyKernel.FindOrAdd(InstancedPin).Add(TargetInstancedPin)
2553           Иначе
2555             Если (UOptimusComputeDataInterface** NodeDataInterface = NodeDataInterfaceMap.Find(TargetRoutedNode))
2557               Вызывает KernelOutputMap[InstancedNode].FindOrAdd(Pin).Add({*NodeDataInterface, TargetPin})
2558               Вызывает KernelToDirectlyWrittenDataInterfaceNodeMap[InstancedNode].Add(TargetInstancedNode)
2566   Если (const IOptimusPropertyPinProvider* PropertyPinProvider = Cast<const IOptimusPropertyPinProvider>(Node))
2568     Объявляет — const UComputeDataInterface* ProviderDataInterface = nullptr;
2569     Если (Cast<const IOptimusDataInterfaceProvider>(Node))
2571       Записывает в ProviderDataInterface значение NodeDataInterfaceMap[RoutedNode]
2573     Иначе
2576       Вызывает check(false)
2579     Если (ensure(ProviderDataInterface))
2581       Перебор — for (UOptimusNodePin* Pin : PropertyPinProvider->GetPropertyPins())
2583         Объявляет — FOptimusInstancedPin InstancedPin = {InstancedNode, Pin};
2584         Если (FOptimusInstancedPin* SourceInstancedPin = TargetPinToSourcePin.Find(InstancedPin))
2586           Объявляет — const UOptimusNode* SourceNode = SourceInstancedPin->Pin->GetOwningNode();
2588           Если (Cast<IOptimusValueProvider>(SourceNode))
2590             Объявляет — FOptimusRoutedConstNodePin RootValueProviderPin = GetRootValueProviderPin(SourceInstancedPin->InstancedNode.RoutedNode);
2592             Объявляет — IOptimusValueProvider* RootValueProvider = CastChecked<IOptimusValueProvider>(RootValueProviderPin.NodePin->GetOwningNode());
2594             Вызывает NodeGraphDataInterfacePropertyOverrideMap.FindOrAdd(ProviderDataInterface) .PinNameToValueIdMap .Add(Pin->GetFName(), RootValueProvider->GetValueIdentifier())
2605 Если (!LinksToInsertCopyKernel.IsEmpty())
2607   Вызывает GraphTypes.Add(InNodeGraph->GetGraphType())
2610 Операция — struct FDataInterfaceFunctionBinding { UComputeDataInterface* DataInterface; int32 FunctionIndex; }
2616 Объявляет — TMap<FOptimusInstancedPin, UComputeDataInterface*> CopyKernelDataInterfaceMap;
2617 Объявляет — TMap<FOptimusInstancedPin, FDataInterfaceFunctionBinding> CopyFromDataInterfaceMap;
2618 Объявляет — TMap<FOptimusInstancedPin, FDataInterfaceFunctionBinding> CopyToDataInterfaceMap;
2620 Перебор — for (TPair<FOptimusInstancedPin, TArray<FOptimusInstancedPin>> OutputLink : LinksToInsertCopyKernel)
2622   Объявляет — const FOptimusInstancedPin& SourceInstancedPin = OutputLink.Key;
2623   Объявляет — const TArray<FOptimusInstancedPin>& TargetInstancedPins = OutputLink.Value;
2625   Объявляет — const UOptimusNode* SourceNode = SourceInstancedPin.Pin->GetOwningNode();
2626   Объявляет — const FOptimusRoutedConstNode& SourceRoutedNode = SourceInstancedPin.InstancedNode.RoutedNode;
2627   Если (const IOptimusDataInterfaceProvider* InterfaceProvider = Cast<const IOptimusDataInterfaceProvider>(SourceNode))
2629     Объявляет — FDataInterfaceFunctionBinding DataInterfaceBinding;
2630     Записывает в DataInterfaceBinding.DataInterface значение NodeDataInterfaceMap[SourceRoutedNode]
2631     Записывает в DataInterfaceBinding.FunctionIndex значение InterfaceProvider->GetDataFunctionIndexFromPin(SourceInstancedPin.Pin)
2632     Записывает в CopyFromDataInterfaceMap.Add(SourceInstancedPin) значение DataInterfaceBinding
2634   Иначе
2634     Если (const IOptimusValueProvider* ValueProvider = Cast<const IOptimusValueProvider>(SourceNode))
2636       Объявляет — FDataInterfaceFunctionBinding DataInterfaceBinding;
2637       Записывает в DataInterfaceBinding.DataInterface значение GraphDataInterface
2638       Записывает в DataInterfaceBinding.FunctionIndex значение GraphDataInterface->FindFunctionIndex(ValueProvider->GetValueIdentifier())
2639       Записывает в CopyFromDataInterfaceMap.Add(SourceInstancedPin) значение DataInterfaceBinding
2641     Иначе
2641       Если (Cast<const IOptimusComputeKernelProvider>(SourceNode))
2643         Объявляет — FDataInterfaceFunctionBinding DataInterfaceBinding;
2644         Записывает в DataInterfaceBinding.DataInterface значение KernelOutputDataInterfaceMap[SourceInstancedPin]
2645         Записывает в DataInterfaceBinding.FunctionIndex значение UOptimusRawBufferDataInterface::GetReadValueInputIndex(EOptimusBufferReadType::Default)
2647         Записывает в CopyFromDataInterfaceMap.Add(SourceInstancedPin) значение DataInterfaceBinding
2650   Объявляет — bool bIsCopyKernelDataInterfaceCreated = false;
2651   Перебор — for (const FOptimusInstancedPin& TargetInstancedPin : TargetInstancedPins)
2653     Объявляет — const UOptimusNode* TargetNode = TargetInstancedPin.Pin->GetOwningNode();
2654     Объявляет — const FOptimusRoutedConstNode& TargetRoutedNode = TargetInstancedPin.InstancedNode.RoutedNode;
2656     Если (const IOptimusDataInterfaceProvider* InterfaceProvider = Cast<const IOptimusDataInterfaceProvider>(TargetNode); ensure(InterfaceProvider))
2661       Если (!bIsCopyKernelDataInterfaceCreated)
2663         Записывает в bIsCopyKernelDataInterfaceCreated значение true
2665         Объявляет — UOptimusCopyKernelDataInterface* CopyKernelDataInterface = NewObject<UOptimusCopyKernelDataInterface>(this);
2666         Вызывает CopyKernelDataInterface->SetExecutionDomain(*TargetInstancedPin.Pin->GetDataDomain().AsExpression())
2668         Объявляет — UOptimusComponentSourceBinding* Binding = InterfaceProvider->GetComponentBinding(TargetInstancedPin.InstancedNode.RoutedNode.TraversalContext);
2669         Вызывает CopyKernelDataInterface->SetComponentBinding(Binding)
2670         Записывает в CopyKernelDataInterfaceMap.Add(SourceInstancedPin) значение CopyKernelDataInterface
2671         Записывает в DataInterfaceToBindingIndexMap.Add(CopyKernelDataInterface) значение Binding->GetIndex()
2675       Объявляет — FDataInterfaceFunctionBinding DataInterfaceBinding;
2676       Записывает в DataInterfaceBinding.DataInterface значение NodeDataInterfaceMap[TargetRoutedNode]
2677       Записывает в DataInterfaceBinding.FunctionIndex значение InterfaceProvider->GetDataFunctionIndexFromPin(TargetInstancedPin.Pin)
2678       Записывает в CopyToDataInterfaceMap.Add(TargetInstancedPin) значение DataInterfaceBinding
2683 Объявляет — FOptimusNodeGraphCompilationResult Result;
2684 Записывает в Result.DataInterfacePropertyOverrideMap значение NodeGraphDataInterfacePropertyOverrideMap
2685 Записывает в Result.ValueMap значение NodeGraphValueMap
2686 Объявляет — TArray<FOptimusComputeGraphInfo>& GraphInfos = Result.ComputeGraphInfos;
2687 Перебор — for (EOptimusNodeGraphType GraphType : GraphTypes)
2689   Объявляет — FString GraphName = InNodeGraph->GetName();
2690   Если (GraphType != InNodeGraph->GraphType)
2692     Вызывает check(GraphType == EOptimusNodeGraphType::Setup)
2694     Обновляет GraphName операцией += с TEXT("$Setup")
2697   Объявляет — FOptimusComputeGraphInfo GraphInfo;
2699   Записывает в GraphInfo.GraphName значение *GraphName
2700   Записывает в GraphInfo.GraphType значение GraphType
2702   Объявляет — FString ComputeGraphName = GraphName + TEXT("_ComputeGraph");
2703   Записывает в GraphInfo.ComputeGraph значение NewObject<UOptimusComputeGraph>(this, *ComputeGraphName)
2705   Если (GraphType != InNodeGraph->GraphType)
2708     Вызывает check(GraphType == EOptimusNodeGraphType::Setup)
2709     Вызывает GraphInfos.Insert(GraphInfo, 0)
2711   Иначе
2713     Вызывает GraphInfos.Add(GraphInfo)
2718 Цикл — for (int32 GraphIndex = 0 ; GraphIndex < GraphInfos.Num(); GraphIndex++)
2720   Объявляет — FOptimusComputeGraphInfo& GraphInfo = GraphInfos[GraphIndex];
2722   Объявляет — UOptimusComputeGraph* ComputeGraph = GraphInfo.ComputeGraph;
2725   Перебор — for (const UOptimusComponentSourceBinding* Binding: Bindings->Bindings)
2727     Вызывает ComputeGraph->Bindings.Add(Binding->GetComponentSource()->GetComponentClass())
2731   Перебор — for (const FOptimusInstancedNode& InstancedNode : InstancedNodes )
2733     Объявляет — const FOptimusRoutedConstNode& ConnectedNode = InstancedNode.RoutedNode;
2735     Если (Cast<const IOptimusComputeKernelProvider>(ConnectedNode.Node))
2737       Если (KernelToGraphType[ConnectedNode] != GraphInfo.GraphType)
2739         Переходит к следующей итерации — continue;
2742       Объявляет — const FOptimus_KernelInputMap& KernelInputs = KernelInputMap[InstancedNode];
2743       Объявляет — const FOptimus_KernelOutputMap& KernelOutputs = KernelOutputMap[InstancedNode];
2745       Перебор — for (const TPair<const UOptimusNodePin*, FOptimus_KernelConnection>& Item : KernelInputs)
2747         Объявляет — UComputeDataInterface* DataInterface = Item.Value.DataInterface;
2748         Если (!ComputeGraph->DataInterfaces.Contains(DataInterface))
2750           Вызывает ComputeGraph->DataInterfaces.Add(DataInterface)
2751           Вызывает ComputeGraph->DataInterfaceToBinding.Add(DataInterfaceToBindingIndexMap[DataInterface])
2755       Перебор — for (const TPair<const UOptimusNodePin*, TArray<FOptimus_KernelConnection>>& Item : KernelOutputs)
2757         Перебор — for (const FOptimus_KernelConnection& Connection : Item.Value)
2759           Объявляет — UComputeDataInterface* DataInterface = Connection.DataInterface;
2760           Если (!ComputeGraph->DataInterfaces.Contains(DataInterface))
2762             Вызывает ComputeGraph->DataInterfaces.Add(DataInterface)
2763             Вызывает ComputeGraph->DataInterfaceToBinding.Add(DataInterfaceToBindingIndexMap[DataInterface])
2768       Объявляет — UComputeDataInterface* KernelDataInterface = KernelDataInterfaceMap[InstancedNode];
2770       Вызывает ComputeGraph->DataInterfaces.Add(KernelDataInterface)
2771       Вызывает ComputeGraph->DataInterfaceToBinding.Add(DataInterfaceToBindingIndexMap[KernelDataInterface])
2775   Если (InNodeGraph->GetGraphType() == GraphInfo.GraphType)
2777     Перебор — for (TPair<FOptimusInstancedPin, TArray<FOptimusInstancedPin>> OutputLink : LinksToInsertCopyKernel)
2779       Объявляет — const FOptimusInstancedPin& SourceInstancedPin = OutputLink.Key;
2780       Объявляет — UComputeDataInterface* CopyKernelDataInterface = CopyKernelDataInterfaceMap[SourceInstancedPin];
2782       Если (!ComputeGraph->DataInterfaces.Contains(CopyKernelDataInterface))
2784         Вызывает ComputeGraph->DataInterfaces.Add(CopyKernelDataInterface)
2785         Вызывает ComputeGraph->DataInterfaceToBinding.Add(DataInterfaceToBindingIndexMap[CopyKernelDataInterface])
2788       Объявляет — const FDataInterfaceFunctionBinding& CopyFromBinding = CopyFromDataInterfaceMap[SourceInstancedPin];
2789       Если (!ComputeGraph->DataInterfaces.Contains(CopyFromBinding.DataInterface))
2791         Вызывает ComputeGraph->DataInterfaces.Add(CopyFromBinding.DataInterface)
2792         Вызывает ComputeGraph->DataInterfaceToBinding.Add(DataInterfaceToBindingIndexMap[CopyFromBinding.DataInterface])
2795       Цикл — for (int32 TargetIndex = 0 ; TargetIndex < OutputLink.Value.Num(); TargetIndex++)
2797         Объявляет — const FOptimusInstancedPin& TargetInstancedPin = OutputLink.Value[TargetIndex];
2798         Объявляет — const FDataInterfaceFunctionBinding& CopyToBinding = CopyToDataInterfaceMap[TargetInstancedPin];
2800         Если (!ComputeGraph->DataInterfaces.Contains(CopyToBinding.DataInterface))
2802           Вызывает ComputeGraph->DataInterfaces.Add(CopyToBinding.DataInterface)
2803           Вызывает ComputeGraph->DataInterfaceToBinding.Add(DataInterfaceToBindingIndexMap[CopyToBinding.DataInterface])
2810   Операция — struct FKernelWithDataBindings { UComputeKernel *Kernel; FOptimus_InterfaceBindingMap InputDataBindings; FOptimus_InterfaceBindingMap OutputDataBindings; }
2817   Объявляет — TArray<FKernelWithDataBindings> BoundKernels;
2821   Объявляет — TMap<FOptimusInstancedNode, UComputeKernel*> ReadableNodeToProducerComputeKernel;
2823   Перебор — for (const FOptimusInstancedNode& InstancedNode : InstancedNodes )
2825     Объявляет — const FOptimusRoutedConstNode& ConnectedNode = InstancedNode.RoutedNode;
2827     Если (const IOptimusComputeKernelProvider* KernelProvider = Cast<const IOptimusComputeKernelProvider>(ConnectedNode.Node))
2829       Если (KernelToGraphType[ConnectedNode] != GraphInfo.GraphType)
2831         Переходит к следующей итерации — continue;
2834       Объявляет — FKernelWithDataBindings BoundKernel;
2836       Записывает в BoundKernel.Kernel значение NewObject<UComputeKernel>(this)
2838       Объявляет — UComputeDataInterface* KernelDataInterface = KernelDataInterfaceMap[InstancedNode];
2840       Объявляет — const FOptimus_KernelInputMap& KernelInputs = KernelInputMap[InstancedNode];
2841       Объявляет — const FOptimus_KernelOutputMap& KernelOutputs = KernelOutputMap[InstancedNode];
2843       Объявляет — FOptimus_ComputeKernelResult KernelSourceResult = KernelProvider->CreateComputeKernel( BoundKernel.Kernel, ConnectedNode.TraversalContext, KernelInputs, KernelOutputs, KernelDataInterface, BoundKernel.InputDataBindings, BoundKernel.OutputDataBindings );
2850       Вызывает ReadableNodeToProducerComputeKernel.Add(InstancedNode, BoundKernel.Kernel)
2852       Объявляет — const TArray<FOptimusInstancedNode>& WrittenDataInterfaceNodes = KernelToDirectlyWrittenDataInterfaceNodeMap[InstancedNode];
2853       Перебор — for (const FOptimusInstancedNode& WrittenNode : WrittenDataInterfaceNodes)
2856         Если (Cast<UOptimusNode_Resource>(WrittenNode.RoutedNode.Node))
2858           Вызывает check(!ReadableNodeToProducerComputeKernel.Contains(WrittenNode))
2859           Вызывает ReadableNodeToProducerComputeKernel.Add(WrittenNode, BoundKernel.Kernel)
2863       Если (FText* ErrorMessage = KernelSourceResult.TryGet<FText>())
2865         Вызывает AddDiagnostic(EOptimusDiagnosticLevel::Error, FText::Format(LOCTEXT("CantCreateKernelWithError", "{0}. Compilation aborted."), *ErrorMessage), ConnectedNode.Node)
2868         Возвращает {}
2871       Если (BoundKernel.InputDataBindings.IsEmpty() || BoundKernel.OutputDataBindings.IsEmpty())
2873         Вызывает AddDiagnostic(EOptimusDiagnosticLevel::Error, LOCTEXT("KernelHasNoBindings", "Kernel has either no input or output bindings. Compilation aborted."), ConnectedNode.Node)
2876         Возвращает {}
2879       Объявляет — bool bHasExecution = false;
2880       Перебор — for (const TPair<int32, FOptimus_InterfaceBinding>& DataBinding: BoundKernel.InputDataBindings)
2882         Объявляет — const FOptimus_InterfaceBinding& InterfaceBinding = DataBinding.Value;
2883         Объявляет — const UComputeDataInterface* DataInterface = InterfaceBinding.DataInterface;
2884         Если (DataInterface->IsExecutionInterface())
2886           Записывает в bHasExecution значение true
2887           Выходит из ближайшего цикла или switch — break;
2891       Если (!bHasExecution)
2893         Вызывает AddDiagnostic(EOptimusDiagnosticLevel::Error, LOCTEXT("KernelHasNoExecutionDataInterface", "Kernel has no execution data interface connected. Compilation aborted."), ConnectedNode.Node)
2896         Возвращает {}
2899       Записывает в BoundKernel.Kernel->KernelSource значение KernelSourceResult.Get<UOptimusKernelSource*>()
2901       Вызывает BoundKernels.Add(BoundKernel)
2902       Вызывает ComputeGraph->KernelInvocations.Add(BoundKernel.Kernel)
2903       Вызывает ComputeGraph->KernelToNode.Add(ConnectedNode.Node)
2908   Если (InNodeGraph->GetGraphType() == GraphInfo.GraphType)
2910     Объявляет — TArray<FKernelWithDataBindings> BoundCopyKernels;
2912     Объявляет — bool bIsUnifiedDispatch = true;
2913     Перебор — for (TPair<FOptimusInstancedPin, TArray<FOptimusInstancedPin>> OutputLink : LinksToInsertCopyKernel)
2916       Объявляет — const FOptimusInstancedPin& SourceInstancedPin = OutputLink.Key;
2920       Объявляет — const FShaderValueTypeHandle ValueType = SourceInstancedPin.Pin->GetDataType()->ShaderValueType;
2922       Объявляет — FKernelWithDataBindings BoundCopyKernel;
2924       Записывает в BoundCopyKernel.Kernel значение NewObject<UComputeKernel>(this)
2926       Объявляет — FOptimus_InterfaceBindingMap& InputDataBindings = BoundCopyKernel.InputDataBindings;
2927       Объявляет — FOptimus_InterfaceBindingMap& OutputDataBindings = BoundCopyKernel.OutputDataBindings;
2929       Объявляет — UOptimusKernelSource* KernelSource = NewObject<UOptimusKernelSource>(BoundCopyKernel.Kernel);
2930       Объявляет — UComputeDataInterface* CopyKernelDataInterface = CopyKernelDataInterfaceMap[SourceInstancedPin];
2932       Объявляет — FString SourceText;
2933       Записывает в SourceText значение FString::Printf( TEXT("if (Index >= %s::%s().x) return;\n"), Optimus::GetKernelInternalNamespaceName(), CastChecked<IOptimusComputeKernelDataInterface>(CopyKernelDataInterface)->GetReadNumThreadsFunctionName())
2939       Объявляет — TArray<FShaderFunctionDefinition> Functions;
2940       Вызывает CopyKernelDataInterface->GetSupportedInputs(Functions)
2942       Цикл — for (int32 FuncIndex = 0; FuncIndex < Functions.Num(); FuncIndex++)
2944         Объявляет — FShaderFunctionDefinition FuncDef = Functions[FuncIndex];
2945         Перебор — for (FShaderParamTypeDefinition& ParamType : FuncDef.ParamTypes)
2948           Вызывает ParamType.ResetTypeDeclaration()
2951         Объявляет — FOptimus_InterfaceBinding InterfaceBinding;
2952         Записывает в InterfaceBinding.DataInterface значение CopyKernelDataInterface
2953         Записывает в InterfaceBinding.DataInterfaceBindingIndex значение FuncIndex
2954         Записывает в InterfaceBinding.BindingFunctionName значение FuncDef.Name
2955         Записывает в InterfaceBinding.BindingFunctionNamespace значение Optimus::GetKernelInternalNamespaceName()
2957         Вызывает InputDataBindings.Add(KernelSource->ExternalInputs.Num(), InterfaceBinding)
2959         Вызывает KernelSource->ExternalInputs.Emplace(FuncDef)
2965       Объявляет — const FDataInterfaceFunctionBinding& CopyFromBinding = CopyFromDataInterfaceMap[SourceInstancedPin];
2967       Если (!CopyFromBinding.DataInterface->CanSupportUnifiedDispatch())
2969         Записывает в bIsUnifiedDispatch значение false
2972       Объявляет — TArray<FShaderFunctionDefinition> Functions;
2973       Вызывает CopyFromBinding.DataInterface->GetSupportedInputs(Functions)
2974       Объявляет — FShaderFunctionDefinition FuncDef = Functions[CopyFromBinding.FunctionIndex];
2976       Перебор — for (FShaderParamTypeDefinition& ParamType : FuncDef.ParamTypes)
2978         Вызывает ParamType.ResetTypeDeclaration()
2981       Объявляет — FOptimus_InterfaceBinding InterfaceBinding;
2982       Записывает в InterfaceBinding.DataInterface значение CopyFromBinding.DataInterface
2983       Записывает в InterfaceBinding.DataInterfaceBindingIndex значение CopyFromBinding.FunctionIndex
2984       Записывает в InterfaceBinding.BindingFunctionName значение FString::Printf(TEXT("Read%s"), *SourceInstancedPin.Pin->GetName())
2985       Записывает в InterfaceBinding.BindingFunctionNamespace значение FString()
2987       Вызывает InputDataBindings.Add(KernelSource->ExternalInputs.Num(), InterfaceBinding)
2989       Вызывает KernelSource->ExternalInputs.Emplace(FuncDef)
2991       Объявляет — FString IndexString;
2992       Если (FuncDef.ParamTypes.Num() == 2)
2994         Записывает в IndexString значение TEXT("Index")
2996       Обновляет SourceText операцией += с FString::Printf(TEXT("%s Value = %s(%s);\n"), *ValueType->ToString(), *InterfaceBinding.BindingFunctionName, *IndexString)
2999       Цикл — for (int32 TargetIndex = 0 ; TargetIndex < OutputLink.Value.Num(); TargetIndex++)
3001         Объявляет — const FOptimusInstancedPin& TargetInstancedPin = OutputLink.Value[TargetIndex];
3004         Если (Cast<UOptimusNode_Resource>(TargetInstancedPin.Pin->GetOwningNode()))
3006           Вызывает check(!ReadableNodeToProducerComputeKernel.Contains(TargetInstancedPin.InstancedNode))
3007           Вызывает ReadableNodeToProducerComputeKernel.Add(TargetInstancedPin.InstancedNode, BoundCopyKernel.Kernel)
3010         Объявляет — const FDataInterfaceFunctionBinding& CopyToBinding = CopyToDataInterfaceMap[TargetInstancedPin];
3012         Если (!CopyToBinding.DataInterface->CanSupportUnifiedDispatch())
3014           Записывает в bIsUnifiedDispatch значение false
3017         Объявляет — TArray<FShaderFunctionDefinition> Functions;
3018         Вызывает CopyToBinding.DataInterface->GetSupportedOutputs(Functions)
3019         Объявляет — FShaderFunctionDefinition FuncDef = Functions[CopyToBinding.FunctionIndex];
3021         Перебор — for (FShaderParamTypeDefinition& ParamType : FuncDef.ParamTypes)
3023           Вызывает ParamType.ResetTypeDeclaration()
3026         Объявляет — FOptimus_InterfaceBinding InterfaceBinding;
3027         Записывает в InterfaceBinding.DataInterface значение CopyToBinding.DataInterface
3028         Записывает в InterfaceBinding.DataInterfaceBindingIndex значение CopyToBinding.FunctionIndex
3029         Записывает в InterfaceBinding.BindingFunctionName значение FString::Printf(TEXT("Write_%d_%s"), TargetIndex, *TargetInstancedPin.Pin->GetName())
3030         Записывает в InterfaceBinding.BindingFunctionNamespace значение FString()
3032         Вызывает OutputDataBindings.Add(KernelSource->ExternalOutputs.Num(), InterfaceBinding)
3034         Вызывает KernelSource->ExternalOutputs.Emplace(FuncDef)
3036         Обновляет SourceText операцией += с FString::Printf(TEXT("%s(Index, Value);\n"), *InterfaceBinding.BindingFunctionName)
3039       Объявляет — static const FString CopyKernelName = TEXT("CopyKernel");
3040       Объявляет — static const FIntVector GroupSize = FIntVector(64, 1, 1);
3041       Операция — using UKernelDI = UOptimusCopyKernelDataInterface;
3042       Объявляет — FString CookedSource = Optimus::GetCookedKernelSource( BoundCopyKernel.Kernel->GetPathName(), SourceText, CopyKernelName, GroupSize, UKernelDI::StaticClass()->GetDefaultObject<UKernelDI>()->GetReadNumThreadsPerInvocationFunctionName(), UKernelDI::StaticClass()->GetDefaultObject<UKernelDI>()->GetReadThreadIndexOffsetFunctionName(), bIsUnifiedDispatch );
3051       Вызывает KernelSource->SetSource(CookedSource)
3052       Записывает в KernelSource->EntryPoint значение CopyKernelName
3053       Записывает в KernelSource->GroupSize значение GroupSize
3054       Записывает в BoundCopyKernel.Kernel->KernelSource значение KernelSource
3056       Вызывает BoundCopyKernels.Add(BoundCopyKernel)
3060     Объявляет — TArray<UComputeKernel*> InsertAfterComputeKernelLookUpArray;
3061     Перебор — for (TPair<FOptimusInstancedPin, TArray<FOptimusInstancedPin>> OutputLink : LinksToInsertCopyKernel)
3063       Объявляет — const FOptimusInstancedPin& SourceInstancedPin = OutputLink.Key;
3067       Объявляет — UComputeKernel* InsertAfterComputeKernel = nullptr;
3068       Если (UComputeKernel** ComputeKnernel = ReadableNodeToProducerComputeKernel.Find(SourceInstancedPin.InstancedNode))
3070         Записывает в InsertAfterComputeKernel значение *ComputeKnernel
3072       Вызывает InsertAfterComputeKernelLookUpArray.Add(InsertAfterComputeKernel)
3075     Вызывает check(BoundCopyKernels.Num() == InsertAfterComputeKernelLookUpArray.Num())
3078     Объявляет — TOptional<int32> NumLastInserted;
3079     Объявляет — TSet<int32> InsertedCopyKernels;
3080     Цикл с условием — while(InsertedCopyKernels.Num() < BoundCopyKernels.Num())
3083       Если (NumLastInserted.IsSet() )
3085         Объявляет — bool bMadeProgress = (InsertedCopyKernels.Num() - *NumLastInserted) > 0;
3086         Если (!ensure(bMadeProgress))
3088           Возвращает {}
3091       Записывает в NumLastInserted значение InsertedCopyKernels.Num()
3093       Цикл — for (int32 Index = 0 ; Index < BoundCopyKernels.Num() ; Index++)
3095         Если (InsertedCopyKernels.Contains(Index))
3097           Переходит к следующей итерации — continue;
3100         Объявляет — const FKernelWithDataBindings& BoundCopyKernel = BoundCopyKernels[Index];
3101         Объявляет — UComputeKernel* InsertAfterComputeKernel = InsertAfterComputeKernelLookUpArray[Index];
3103         Объявляет — int32 InsertIndex = INDEX_NONE;
3104         Если (InsertAfterComputeKernel == nullptr)
3106           Записывает в InsertIndex значение 0
3108         Иначе
3110           Объявляет — int32 BoundKernelIndex = BoundKernels.IndexOfByPredicate([InsertAfterComputeKernel]( const FKernelWithDataBindings& InBoundKernel) { return InBoundKernel.Kernel == InsertAfterComputeKernel; });
3115           Если (BoundKernelIndex == INDEX_NONE)
3118             Переходит к следующей итерации — continue;
3122           Записывает в InsertIndex значение BoundKernelIndex + 1
3126         Если (ensure(InsertIndex >= 0) && ensure(InsertIndex <= BoundKernels.Num()))
3128           Вызывает BoundKernels.Insert(BoundCopyKernel, InsertIndex)
3129           Вызывает ComputeGraph->KernelInvocations.Insert(BoundCopyKernel.Kernel, InsertIndex)
3130           Вызывает ComputeGraph->KernelToNode.Insert(nullptr, InsertIndex)
3133         Вызывает InsertedCopyKernels.Add(Index)
3138   Вызывает check(ComputeGraph->KernelInvocations.Num() == BoundKernels.Num())
3141   Цикл — for (int32 KernelIndex = 0; KernelIndex < ComputeGraph->KernelInvocations.Num(); KernelIndex++)
3143     Объявляет — const FKernelWithDataBindings& BoundKernel = BoundKernels[KernelIndex];
3144     Объявляет — const TArray<FShaderFunctionDefinition>& KernelInputs = BoundKernel.Kernel->KernelSource->ExternalInputs;
3147     Перебор — for (const TPair<int32, FOptimus_InterfaceBinding>& DataBinding: BoundKernel.InputDataBindings)
3149       Объявляет — const int32 KernelBindingIndex = DataBinding.Key;
3150       Объявляет — const FOptimus_InterfaceBinding& InterfaceBinding = DataBinding.Value;
3151       Объявляет — const UComputeDataInterface* DataInterface = InterfaceBinding.DataInterface;
3152       Объявляет — const int32 DataInterfaceBindingIndex = InterfaceBinding.DataInterfaceBindingIndex;
3153       Объявляет — const FString BindingFunctionName = InterfaceBinding.BindingFunctionName;
3154       Объявляет — const FString BindingFunctionNamespace = InterfaceBinding.BindingFunctionNamespace;
3157       Объявляет — TArray<FShaderFunctionDefinition> DataInterfaceFunctions;
3158       Вызывает DataInterface->GetSupportedInputs(DataInterfaceFunctions)
3160       Если (ensure(KernelInputs.IsValidIndex(KernelBindingIndex)) && ensure(DataInterfaceFunctions.IsValidIndex(DataInterfaceBindingIndex)))
3163         Объявляет — FComputeGraphEdge GraphEdge;
3164         Записывает в GraphEdge.bKernelInput значение true
3165         Записывает в GraphEdge.KernelIndex значение KernelIndex
3166         Записывает в GraphEdge.KernelBindingIndex значение KernelBindingIndex
3167         Записывает в GraphEdge.DataInterfaceIndex значение ComputeGraph->DataInterfaces.IndexOfByKey(DataInterface)
3168         Записывает в GraphEdge.DataInterfaceBindingIndex значение DataInterfaceBindingIndex
3169         Записывает в GraphEdge.BindingFunctionNameOverride значение BindingFunctionName
3170         Записывает в GraphEdge.BindingFunctionNamespace значение BindingFunctionNamespace
3171         Вызывает ComputeGraph->GraphEdges.Add(GraphEdge)
3175     Объявляет — const TArray<FShaderFunctionDefinition>& KernelOutputs = BoundKernels[KernelIndex].Kernel->KernelSource->ExternalOutputs;
3176     Перебор — for (const TPair<int32, FOptimus_InterfaceBinding>& DataBinding: BoundKernel.OutputDataBindings)
3178       Объявляет — const int32 KernelBindingIndex = DataBinding.Key;
3179       Объявляет — const FOptimus_InterfaceBinding& InterfaceBinding = DataBinding.Value;
3180       Объявляет — const UComputeDataInterface* DataInterface = InterfaceBinding.DataInterface;
3181       Объявляет — const int32 DataInterfaceBindingIndex = InterfaceBinding.DataInterfaceBindingIndex;
3182       Объявляет — const FString BindingFunctionName = InterfaceBinding.BindingFunctionName;
3183       Объявляет — const FString BindingFunctionNamespace = InterfaceBinding.BindingFunctionNamespace;
3186       Объявляет — TArray<FShaderFunctionDefinition> DataInterfaceFunctions;
3187       Вызывает DataInterface->GetSupportedOutputs(DataInterfaceFunctions)
3189       Если (ensure(KernelOutputs.IsValidIndex(KernelBindingIndex)) && ensure(DataInterfaceFunctions.IsValidIndex(DataInterfaceBindingIndex)))
3192         Объявляет — FComputeGraphEdge GraphEdge;
3193         Записывает в GraphEdge.bKernelInput значение false
3194         Записывает в GraphEdge.KernelIndex значение KernelIndex
3195         Записывает в GraphEdge.KernelBindingIndex значение KernelBindingIndex
3196         Записывает в GraphEdge.DataInterfaceIndex значение ComputeGraph->DataInterfaces.IndexOfByKey(DataInterface)
3197         Записывает в GraphEdge.DataInterfaceBindingIndex значение DataInterfaceBindingIndex
3198         Записывает в GraphEdge.BindingFunctionNameOverride значение BindingFunctionName
3199         Записывает в GraphEdge.BindingFunctionNamespace значение BindingFunctionNamespace
3200         Вызывает ComputeGraph->GraphEdges.Add(GraphEdge)
3207 Ветка препроцессора — #if PRINT_COMPILED_OUTPUT
3211 Возвращает Result
```

<a id="sym-58220"></a>

## UOptimusDeformer::CompileNodeGraphToComputeGraphs::__anon1befece30402

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 1732 · function

```
UOptimusDeformer::CompileNodeGraphToComputeGraphs::__anon1befece30402( EOptimusDiagnosticLevel InLevel, FText InMessage, const UOptimusNode* InNode = nullptr)
```

Лямбда AST · строки 1732–1740

```
1728 Захват лямбды — [ErrorReporter=InErrorReporter]
1734 Если (InNode && InNode->GetDiagnosticLevel() < InLevel)
1736   Вызывает const_cast<UOptimusNode*>(InNode)->SetDiagnosticLevel(InLevel)
1739 Вызывает ErrorReporter(InLevel, InMessage, InNode)
```

<a id="sym-58221"></a>

## UOptimusDeformer::CompileNodeGraphToComputeGraphs::__anon1befece30502

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 2075 · function

```
UOptimusDeformer::CompileNodeGraphToComputeGraphs::__anon1befece30502(UOptimusNodePin* InLoopTerminalInputPin, EAddType InType)
```

Лямбда AST · строки 2075–2105

```
2074 Захват лямбды — [&LoopTerminalInputPinToSource, &NodeToMaxLoopIndex, &TargetPinToSourcePin, InstancedTargetPin, &TraversalContext = OtherPins[0].TraversalContext]
2076 Если (const FOptimusRoutedConstNodePin* SourcePin = LoopTerminalInputPinToSource.Find({InLoopTerminalInputPin, TraversalContext}))
2078   Объявляет — const FOptimusRoutedConstNode SourceRoutedNode = {SourcePin->NodePin->GetOwningNode(), SourcePin->TraversalContext};
2080   Если (InType != EAddType::AllButLastInstance)
2082     Объявляет — int32 SourceLoopIndex = NodeToMaxLoopIndex[SourceRoutedNode];
2083     Если (InType == EAddType::LastInstance)
2085       Записывает в SourceLoopIndex значение NodeToMaxLoopIndex[SourceRoutedNode]
2087     Иначе
2087       Если (InType == EAddType::PreviousInstance)
2089         Записывает в SourceLoopIndex значение FMath::Clamp(InstancedTargetPin.InstancedNode.LoopIndex - 1, 0, NodeToMaxLoopIndex[SourceRoutedNode])
2091     Объявляет — const FOptimusInstancedPin InstancedSourcePin = {FOptimusInstancedNode(SourceRoutedNode, SourceLoopIndex), SourcePin->NodePin};
2092     Записывает в TargetPinToSourcePin.Add(InstancedTargetPin) значение InstancedSourcePin
2094   Иначе
2094     Если (InType == EAddType::AllButLastInstance)
2097       Цикл — for (int32 SourceLoopIndex = 0; SourceLoopIndex < NodeToMaxLoopIndex[SourceRoutedNode]; SourceLoopIndex++)
2099         Объявляет — const FOptimusInstancedPin InstancedSourcePin = {FOptimusInstancedNode(SourceRoutedNode, SourceLoopIndex), SourcePin->NodePin};
2100         Записывает в TargetPinToSourcePin.Add(InstancedTargetPin) значение InstancedSourcePin
```

<a id="sym-58222"></a>

## UOptimusDeformer::CompileNodeGraphToComputeGraphs::__anon1befece30602

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 2389 · function

```
UOptimusDeformer::CompileNodeGraphToComputeGraphs::__anon1befece30602(const FOptimusRoutedConstNode& InStartNode)
```

Лямбда AST · строки 2389–2400

```
2388 Захват лямбды — [&ConstantNodeOverrideMap]
2390 Объявляет — const FOptimusRoutedConstNode* WorkItem = &InStartNode;
2391 Цикл с условием — while(const FOptimusRoutedConstNode* NextWorkItem = ConstantNodeOverrideMap.Find(*WorkItem))
2393   Записывает в WorkItem значение NextWorkItem
2396 Объявляет — const TArray<UOptimusNodePin*> NewSourcePins = WorkItem->Node->GetPinsByDirection(EOptimusNodePinDirection::Output, false);
2397 Вызывает check(NewSourcePins.Num() == 1)
2399 Возвращает FOptimusRoutedConstNodePin{NewSourcePins[0], WorkItem->TraversalContext}
```

<a id="sym-58223"></a>

## UOptimusDeformer::CompileNodeGraphToComputeGraphs::__anon1befece30702

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 3111 · function

```
UOptimusDeformer::CompileNodeGraphToComputeGraphs::__anon1befece30702( const FKernelWithDataBindings& InBoundKernel)
```

Лямбда AST · строки 3111–3113

```
3110 Захват лямбды — [InsertAfterComputeKernel]
3112 Возвращает InBoundKernel.Kernel == InsertAfterComputeKernel
```

<a id="sym-58224"></a>

## UOptimusDeformer::OnDataTypeChanged

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 3215 · function

```
void UOptimusDeformer::OnDataTypeChanged(FName InTypeName)
```

AST · строки 3215–3229

```
3217 Перебор — for (UOptimusNodeGraph* Graph : Graphs)
3219   Перебор — for (UOptimusNode* Node: Graph->Nodes)
3221     Вызывает Node->OnDataTypeChanged(InTypeName)
3228 Вызывает Notify(EOptimusGlobalNotifyType::DataTypeChanged, nullptr)
```

<a id="sym-58225"></a>

## StringViewSplit

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 3232 · function

```
void StringViewSplit(TArray<FStringView,Allocator> & OutResult,const FStringView InString,const TCHAR * InDelimiter,int32 InMaxSplit=INT32_MAX)
```

AST · строки 3232–3267

```
3239 Если (!InDelimiter)
3241   Вызывает OutResult.Add(InString)
3242   Завершает вызов без значения
3245 Объявляет — const int32 DelimiterLength = FCString::Strlen(InDelimiter);
3246 Если (DelimiterLength == 0)
3248   Вызывает OutResult.Add(InString)
3249   Завершает вызов без значения
3252 Записывает в InMaxSplit значение FMath::Max(0, InMaxSplit)
3254 Объявляет — int32 StartIndex = 0;
3255 Цикл — for (;;)
3257   Объявляет — const int32 FoundIndex = (InMaxSplit--) ? InString.Find(InDelimiter, StartIndex) : INDEX_NONE;
3258   Если (FoundIndex == INDEX_NONE)
3260     Вызывает OutResult.Add(InString.SubStr(StartIndex, INT32_MAX))
3261     Выходит из ближайшего цикла или switch — break;
3264   Вызывает OutResult.Add(InString.SubStr(StartIndex, FoundIndex - StartIndex))
3265   Записывает в StartIndex значение FoundIndex + DelimiterLength
```

<a id="sym-58226"></a>

## UOptimusDeformer::ResolveGraphPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 3270 · function

```
UOptimusNodeGraph * UOptimusDeformer::ResolveGraphPath(const FStringView InPath,FStringView & OutRemainingPath) const
```

AST · строки 3270–3332

```
3275 Объявляет — TArray<FStringView, TInlineAllocator<4>> Path;
3276 Вызывает StringViewSplit<TInlineAllocator<4>>(Path, InPath, TEXT("/"))
3278 Если (Path.Num() == 0)
3280   Возвращает nullptr
3282 Объявляет — int32 SubGraphStartIndex = 0;
3284 Объявляет — UOptimusNodeGraph* Graph = nullptr;
3286 Перебор — for (UOptimusNodeGraph* RootGraph : Graphs)
3288   Если (Path[0].Equals(RootGraph->GetName(), ESearchCase::IgnoreCase))
3290     Записывает в SubGraphStartIndex значение 1
3291     Записывает в Graph значение RootGraph
3292     Выходит из ближайшего цикла или switch — break;
3296 Если (!Graph)
3298   Возвращает nullptr
3302 Цикл — for (; SubGraphStartIndex < Path.Num(); SubGraphStartIndex++)
3304   Объявляет — bool bFoundSubGraph = false;
3305   Перебор — for (UOptimusNodeGraph* SubGraph: Graph->GetGraphs())
3307     Если (Path[SubGraphStartIndex].Equals(SubGraph->GetName(), ESearchCase::IgnoreCase))
3309       Записывает в Graph значение SubGraph
3310       Записывает в bFoundSubGraph значение true
3311       Выходит из ближайшего цикла или switch — break;
3314   Если (!bFoundSubGraph)
3316     Выходит из ближайшего цикла или switch — break;
3320 Если (SubGraphStartIndex < Path.Num())
3322   Записывает в OutRemainingPath значение FStringView( Path[SubGraphStartIndex].GetData(), static_cast<int32>(Path.Last().GetData() - Path[SubGraphStartIndex].GetData()) + Path.Last().Len())
3326 Иначе
3328   Вызывает OutRemainingPath.Reset()
3331 Возвращает Graph
```

<a id="sym-58227"></a>

## UOptimusDeformer::ResolveNodePath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 3335 · function

```
UOptimusNode * UOptimusDeformer::ResolveNodePath(const FStringView InPath,FStringView & OutRemainingPath) const
```

AST · строки 3335–3367

```
3340 Объявляет — FStringView NodePath;
3342 Объявляет — UOptimusNodeGraph* Graph = ResolveGraphPath(InPath, NodePath);
3343 Если (!Graph || NodePath.IsEmpty())
3345   Возвращает nullptr
3349 Объявляет — TArray<FStringView, TInlineAllocator<2>> Path;
3350 Вызывает StringViewSplit(Path, NodePath, TEXT("."), 1)
3351 Если (Path.IsEmpty())
3353   Возвращает nullptr
3356 Объявляет — const FStringView NodeName = Path[0];
3357 Перебор — for (UOptimusNode* Node : Graph->GetAllNodes())
3359   Если (Node != nullptr && NodeName.Equals(Node->GetName(), ESearchCase::IgnoreCase))
3361     Записывает в OutRemainingPath значение Path.Num() == 2 ? Path[1] : FStringView()
3362     Возвращает Node
3366 Возвращает nullptr
```

<a id="sym-58228"></a>

## UOptimusDeformer::Notify

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 3370 · function

```
void UOptimusDeformer::Notify(EOptimusGlobalNotifyType InNotifyType,UObject * InObject) const
```

AST · строки 3370–3430

```
3372 Выбор ветви — switch (InNotifyType)
3374   Ветка EOptimusGlobalNotifyType::GraphAdded
3375   Ветка EOptimusGlobalNotifyType::GraphIndexChanged
3376     Вызывает checkSlow(Cast<UOptimusNodeGraph>(InObject) != nullptr)
3377     Выходит из ближайшего цикла или switch — break;
3379   Ветка EOptimusGlobalNotifyType::GraphRemoved
3380   Ветка EOptimusGlobalNotifyType::GraphRenamed
3382     Объявляет — UOptimusNodeGraph* Graph = CastChecked<UOptimusNodeGraph>(InObject);
3383     Если (ensure(Graph))
3385       Вызывает OnGraphRenamedOrRemoved(Graph)
3388     Выходит из ближайшего цикла или switch — break;
3390   Ветка EOptimusGlobalNotifyType::ComponentBindingAdded
3391   Ветка EOptimusGlobalNotifyType::ComponentBindingRemoved
3392   Ветка EOptimusGlobalNotifyType::ComponentBindingIndexChanged
3393   Ветка EOptimusGlobalNotifyType::ComponentBindingRenamed
3394   Ветка EOptimusGlobalNotifyType::ComponentBindingSourceChanged
3395     Вызывает checkSlow(Cast<UOptimusComponentSourceBinding>(InObject) != nullptr)
3396     Выходит из ближайшего цикла или switch — break;
3398   Ветка EOptimusGlobalNotifyType::ResourceAdded
3399   Ветка EOptimusGlobalNotifyType::ResourceRemoved
3400   Ветка EOptimusGlobalNotifyType::ResourceIndexChanged
3401   Ветка EOptimusGlobalNotifyType::ResourceRenamed
3402   Ветка EOptimusGlobalNotifyType::ResourceTypeChanged
3403   Ветка EOptimusGlobalNotifyType::ResourceDomainChanged
3404     Вызывает checkSlow(Cast<UOptimusResourceDescription>(InObject) != nullptr)
3405     Выходит из ближайшего цикла или switch — break;
3407   Ветка EOptimusGlobalNotifyType::VariableAdded
3408   Ветка EOptimusGlobalNotifyType::VariableRemoved
3409   Ветка EOptimusGlobalNotifyType::VariableIndexChanged
3410   Ветка EOptimusGlobalNotifyType::VariableRenamed
3411   Ветка EOptimusGlobalNotifyType::VariableTypeChanged
3412     Вызывает checkSlow(Cast<UOptimusVariableDescription>(InObject) != nullptr)
3413     Выходит из ближайшего цикла или switch — break;
3415   Ветка EOptimusGlobalNotifyType::ConstantValueChanged
3416     Если (UOptimusNode_ConstantValue* ConstantValue = Cast<UOptimusNode_ConstantValue>(InObject))
3418       Вызывает ConstantValueUpdateDelegate.Broadcast(ConstantValue, ConstantValue->GetValue())
3421     Выходит из ближайшего цикла или switch — break;
3422   Ветка default
3423     Вызывает checkfSlow(false, TEXT("Unchecked EOptimusGlobalNotifyType!"))
3424     Выходит из ближайшего цикла или switch — break;
3427 Вызывает const_cast<UOptimusDeformer*>(this)->MarkModified()
3429 Вызывает GlobalNotifyDelegate.Broadcast(InNotifyType, InObject)
```

<a id="sym-58229"></a>

## UOptimusDeformer::MarkModified

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 3433 · function

```
void UOptimusDeformer::MarkModified()
```

AST · строки 3433–3439

```
3435 Если (Status != EOptimusDeformerStatus::HasErrors)
3437   Записывает в Status значение EOptimusDeformerStatus::Modified
```

<a id="sym-58230"></a>

## UOptimusDeformer::SetAllInstancesCanbeActive

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 3441 · function

```
void UOptimusDeformer::SetAllInstancesCanbeActive(bool bInCanBeActive) const
```

Передаёт управление SetAllInstancesCanbeActiveDelegate.Broadcast с аргументами bInCanBeActive. Сам вызов записан как отдельная инструкция.

AST · строки 3441–3444

```
3443 Вызывает SetAllInstancesCanbeActiveDelegate.Broadcast(bInCanBeActive)
```

<a id="sym-58231"></a>

## UOptimusDeformer::Serialize

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 3446 · function

```
void UOptimusDeformer::Serialize(FArchive & Ar)
```

AST · строки 3446–3470

```
3448 Вызывает Super::Serialize(Ar)
3452 Вызывает Ar.UsingCustomVersion(FOptimusObjectVersion::GUID)
3456 Если (Ar.CustomVer(FOptimusObjectVersion::GUID) < FOptimusObjectVersion::SwitchToMeshDeformerBase)
3458   Объявляет — int32 NumKernels = 0;
3459   Операция — Ar << NumKernels
3460   Цикл — for (int32 Index = 0; Index < NumKernels; Index++)
3462     Объявляет — int32 NumResources = 0;
3463     Операция — Ar << NumResources
3467     Вызывает check(NumResources == 0)
```

<a id="sym-58232"></a>

## UOptimusDeformer::PostLoad

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 3473 · function

```
void UOptimusDeformer::PostLoad()
```

AST · строки 3473–3628

```
3475 Вызывает Super::PostLoad()
3477 Перебор — for (UOptimusVariableDescription* VariableDescription : Variables->Descriptions)
3479   Вызывает VariableDescription->ConditionalPostLoad()
3484 Перебор — for (UOptimusNodeGraph* Graph: GetGraphs())
3486   Вызывает Graph->ConditionalPostLoad()
3489 Перебор — for (FOptimusComputeGraphInfo& Info : ComputeGraphs)
3491   Вызывает Info.ComputeGraph->ConditionalPostLoad()
3495 Вызывает Resources->Descriptions.RemoveAllSwap([](const TObjectPtr<UOptimusResourceDescription>& Value) { return Value == nullptr; })
3496 Вызывает Variables->Descriptions.RemoveAllSwap([](const TObjectPtr<UOptimusVariableDescription>& Value) { return Value == nullptr; })
3499 Объявляет — TArray<UObject*> Objects;
3500 Вызывает GetObjectsWithOuter(this, Objects, EGetObjectsFlags::None)
3502 Перебор — for (UObject* Object : Objects)
3504   Если (UClass* ClassObject = Cast<UClass>(Object))
3506     Вызывает Optimus::RenameObject(ClassObject, nullptr, GetPackage())
3510 Ветка препроцессора — #if WITH_EDITOR
3511   Объявляет — FOptimusObjectVersion::Type ObjectVersion = static_cast<FOptimusObjectVersion::Type>(GetLinkerCustomVersion(FOptimusObjectVersion::GUID));
3512   Если (ObjectVersion < FOptimusObjectVersion::ReparentResourcesAndVariables)
3518     Перебор — for (UObject* ResourceDescription: Resources->Descriptions)
3520       Если (ResourceDescription->GetOuter() != Resources)
3522         Вызывает Optimus::RenameObject(ResourceDescription, nullptr, Resources)
3525     Перебор — for (UObject* VariableDescription: Variables->Descriptions)
3527       Если (VariableDescription->GetOuter() != Variables)
3529         Вызывает Optimus::RenameObject(VariableDescription, nullptr, Variables)
3533   Если (ObjectVersion < FOptimusObjectVersion::ComponentProviderSupport)
3535     Если (ensure(Bindings->Bindings.IsEmpty()))
3538       Объявляет — UOptimusComponentSource* ComponentSource = UOptimusSkeletalMeshComponentSource::StaticClass()->GetDefaultObject<UOptimusComponentSource>();
3539       Объявляет — UOptimusComponentSourceBinding* Binding = CreateComponentBindingDirect(ComponentSource, ComponentSource->GetBindingName());
3540       Записывает в Binding->bIsPrimaryBinding значение true
3541       Вызывает Bindings->Bindings.Add(Binding)
3543       Операция — (void)MarkPackageDirty()
3547     Вызывает PostLoadFixupMissingComponentBindingsCompat()
3549   Если (ObjectVersion < FOptimusObjectVersion::SetPrimaryBindingName)
3551     Объявляет — FName PrimaryBindingName = UOptimusComponentSourceBinding::GetPrimaryBindingName();
3552     Перебор — for (UOptimusComponentSourceBinding* Binding : Bindings->Bindings)
3554       Если (Binding->bIsPrimaryBinding)
3556         Вызывает Optimus::RenameObject(Binding, *PrimaryBindingName.ToString(), nullptr)
3557         Записывает в Binding->BindingName значение PrimaryBindingName
3560     Объявляет — TArray<UOptimusNode*> AllComponentSourceNode = GetAllNodesOfClass(UOptimusNode_ComponentSource::StaticClass());
3561     Перебор — for (UOptimusNode* Node : AllComponentSourceNode)
3563       Если (UOptimusNode_ComponentSource* ComponentSourceNode = Cast<UOptimusNode_ComponentSource>(Node))
3565         Если (ComponentSourceNode->GetComponentBinding()->IsPrimaryBinding())
3567           Вызывает ComponentSourceNode->SetDisplayName(FText::FromName(PrimaryBindingName))
3574   Если (ObjectVersion < FOptimusObjectVersion::DataDomainExpansion)
3576     Вызывает PostLoadFixupMismatchedResourceDataDomains()
3579   Если (ObjectVersion < FOptimusObjectVersion::KernelDataInterface)
3581     Вызывает PostLoadRemoveDeprecatedExecutionNodes()
3584   Если (ObjectVersion < FOptimusObjectVersion::PropertyBagValueContainer)
3586     Вызывает PostLoadRemoveDeprecatedValueContainerGeneratorClass()
3589   Если (ObjectVersion < FOptimusObjectVersion::PropertyPinSupport)
3591     Вызывает PostLoadMoveValueFromGraphDataInterfaceToDeformerValueMap()
3595   Если (Status != EOptimusDeformerStatus::HasErrors && ObjectVersion < FOptimusObjectVersion::LatestVersion)
3598     Объявляет — bool bDelayCompile = false;
3599     Если (ObjectVersion < FOptimusObjectVersion::FunctionGraphUseGuid)
3601       Объявляет — TArray<UOptimusNode*> FunctionNodes = GetAllNodesOfClass(UOptimusNode_FunctionReference::StaticClass());
3602       Если (FunctionNodes.Num() > 0)
3604         Записывает в bDelayCompile значение true
3609         Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [WeakThis = TWeakObjectPtr(this)]() { if (WeakThis.IsValid()) { WeakThis->Compile(); } })
3618         Вызывает UE_LOGF(LogOptimusCore, Warning, "Deformer Graph should be recompiled and resaved to avoid issues in the packaged build, Asset: %ls", *GetPackage()->GetName())
3622     Если (!bDelayCompile)
3624       Вызывает Compile()
```

<a id="sym-58233"></a>

## UOptimusDeformer::PostLoad::__anon1befece30802

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 3495 · function

```
UOptimusDeformer::PostLoad::__anon1befece30802(const TObjectPtr<UOptimusResourceDescription>& Value)
```

Лямбда AST · строки 3495–3495

```
3495 Захват лямбды — []
3495 Возвращает Value == nullptr
```

<a id="sym-58234"></a>

## UOptimusDeformer::PostLoad::__anon1befece30902

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 3496 · function

```
UOptimusDeformer::PostLoad::__anon1befece30902(const TObjectPtr<UOptimusVariableDescription>& Value)
```

Лямбда AST · строки 3496–3496

```
3496 Захват лямбды — []
3496 Возвращает Value == nullptr
```

<a id="sym-58235"></a>

## UOptimusDeformer::PostLoad::__anon1befece30a02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 3611 · function

```
UOptimusDeformer::PostLoad::__anon1befece30a02()
```

Лямбда AST · строки 3611–3616

```
3610 Захват лямбды — [WeakThis = TWeakObjectPtr(this)]
3612 Если (WeakThis.IsValid())
3614   Вызывает WeakThis->Compile()
```

<a id="sym-58236"></a>

## UOptimusDeformer::PostLoadFixupMissingComponentBindingsCompat

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 3631 · function

```
void UOptimusDeformer::PostLoadFixupMissingComponentBindingsCompat()
```

AST · строки 3631–3713

```
3633 Перебор — for (UOptimusNodeGraph* Graph: GetGraphs())
3635   Если (!Optimus::IsExecutionGraphType(Graph->GetGraphType()))
3637     Переходит к следующей итерации — continue;
3640   Объявляет — FVector2D::FReal MinimumPosX = std::numeric_limits<FVector2D::FReal>::max(), AccumulatedPosY = 0;
3642   Объявляет — TMap<UOptimusNode_DataInterface*, UOptimusComponentSourceBinding*> InterfaceBindingMap;
3644   Перебор — for (UOptimusNode* Node: Graph->GetAllNodes())
3646     Записывает в MinimumPosX значение FMath::Min(MinimumPosX, Node->GetGraphPosition().X)
3647     Обновляет AccumulatedPosY операцией += с Node->GetGraphPosition().Y
3649     Если (UOptimusNode_DataInterface* DataInterfaceNode = Cast<UOptimusNode_DataInterface>(Node))
3652       Если (ensure(DataInterfaceNode->DataInterfaceClass))
3654         Объявляет — const UOptimusComputeDataInterface* DataInterface = DataInterfaceNode->DataInterfaceClass->GetDefaultObject<UOptimusComputeDataInterface>();
3655         Объявляет — UOptimusComponentSourceBinding* Binding = FindCompatibleBindingWithInterface(DataInterface);
3656         Если (!Binding)
3658           Если (const UOptimusComponentSource* ComponentSource = UOptimusComponentSource::GetSourceFromDataInterface(DataInterface))
3660             Записывает в Binding значение AddComponentBinding(ComponentSource)
3664         Если (Binding)
3666           Вызывает InterfaceBindingMap.Add(DataInterfaceNode, Binding)
3669           Вызывает DataInterfaceNode->ConditionalPostLoad()
3675   Если (!InterfaceBindingMap.IsEmpty())
3677     Объявляет — static const FVector2D NodeSize(160.0, 40.0);
3678     Объявляет — static const FVector2D NodeMargins(40.0, 20.0);
3681     Объявляет — TMap<UOptimusComponentSourceBinding*, UOptimusNode_ComponentSource*> BindingToNodeMap;
3682     Перебор — for (const TPair<UOptimusNode_DataInterface*, UOptimusComponentSourceBinding*>& Item: InterfaceBindingMap)
3684       Вызывает BindingToNodeMap.Add(Item.Value, nullptr)
3687     Обновляет MinimumPosX операцией -= с NodeSize.X + NodeMargins.X
3688     Обновляет AccumulatedPosY операцией /= с Graph->GetAllNodes().Num()
3689     Обновляет AccumulatedPosY операцией -= с NodeSize.Y * 0.5 + (BindingToNodeMap.Num() - 1) * (NodeSize.Y + NodeMargins.Y)
3691     Перебор — for (const TPair<UOptimusNode_DataInterface*, UOptimusComponentSourceBinding*>& Item: InterfaceBindingMap)
3693       Объявляет — UOptimusNode_ComponentSource*& ComponentSourceNodePtr = BindingToNodeMap.FindChecked(Item.Value);
3695       Если (ComponentSourceNodePtr == nullptr)
3697         Записывает в ComponentSourceNodePtr значение Cast<UOptimusNode_ComponentSource>(Graph->AddComponentBindingGetNode(Item.Value, FVector2D(MinimumPosX, AccumulatedPosY)))
3698         Обновляет AccumulatedPosY операцией += с NodeSize.Y + NodeMargins.Y
3701       Если (!ensure(ComponentSourceNodePtr))
3703         Переходит к следующей итерации — continue;
3706       Объявляет — UOptimusNodePin* ComponentSourcePin = ComponentSourceNodePtr->GetComponentPin();
3708       Вызывает Graph->AddLink(ComponentSourcePin, Item.Key->GetComponentPin())
3712 Операция — (void)MarkPackageDirty()
```

<a id="sym-58237"></a>

## UOptimusDeformer::PostLoadFixupMismatchedResourceDataDomains

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 3716 · function

```
void UOptimusDeformer::PostLoadFixupMismatchedResourceDataDomains()
```

AST · строки 3716–3730

```
3718 Ветка препроцессора — #if 0
3719   Объявляет — TArray<UOptimusNode*> AllResourceNodes = GetAllNodesOfClass(UOptimusNode_ResourceAccessorBase::StaticClass());
3721   Перебор — for (UOptimusResourceDescription* ResourceDescription: Resources->Descriptions)
3723     Если (ResourceDescription->IsValidComponentBinding() && ResourceDescription->DataDomain.IsSingleton())
```

<a id="sym-58238"></a>

## UOptimusDeformer::PostLoadRemoveDeprecatedExecutionNodes

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 3732 · function

```
void UOptimusDeformer::PostLoadRemoveDeprecatedExecutionNodes()
```

AST · строки 3732–3827

```
3734 Перебор — for (UOptimusNodeGraph* Graph: GetGraphs())
3737   Если (!ensure(Optimus::IsExecutionGraphType(Graph->GetGraphType())))
3739     Переходит к следующей итерации — continue;
3742   Объявляет — TArray<UOptimusNode*> DeprecatedExecutionDataInterfaceNodes;
3744   Перебор — for (UOptimusNode* Node: Graph->GetAllNodes())
3747     Если (UOptimusNode_CustomComputeKernel* KernelNode = Cast<UOptimusNode_CustomComputeKernel>(Node))
3750       Объявляет — const UOptimusNodePin* PrimaryGroupPin = KernelNode->GetPrimaryGroupPin();
3752       Объявляет — UOptimusNode_ComponentSource* ComponentSourceNode = nullptr;
3753       Объявляет — FOptimusDataTypeHandle IntVector3Type = FOptimusDataTypeRegistry::Get().FindType(TBaseStructure<FIntVector3>::Get());
3755       Перебор — for (const UOptimusNodePin* Pin : PrimaryGroupPin->GetSubPins())
3757         Если (Pin->GetDirection() == EOptimusNodePinDirection::Input && Pin->GetDataType() == IntVector3Type)
3759           Объявляет — TArray<FOptimusRoutedNodePin> ConnectedPins = Pin->GetConnectedPinsWithRouting();
3760           Если (ConnectedPins.Num() != 1)
3763             Переходит к следующей итерации — continue;
3766           Объявляет — const UOptimusNode_DataInterface* DataInterfaceNode = Cast<UOptimusNode_DataInterface>(ConnectedPins[0].NodePin->GetOwningNode());
3768           Объявляет — const IOptimusDeprecatedExecutionDataInterface* ExecDataInterface = Cast<IOptimusDeprecatedExecutionDataInterface>(DataInterfaceNode->GetDataInterface(GetTransientPackage()));
3771           Если (!ExecDataInterface)
3774             Переходит к следующей итерации — continue;
3777           Объявляет — UOptimusNodePin* ComponentPin = DataInterfaceNode->GetComponentPin();
3779           Объявляет — TArray<FOptimusRoutedNodePin> ConnectedComponentPins = ComponentPin->GetConnectedPinsWithRouting();
3781           Если (ConnectedComponentPins.Num() != 1)
3784             Переходит к следующей итерации — continue;
3787           Записывает в ComponentSourceNode значение Cast<UOptimusNode_ComponentSource>(ConnectedComponentPins[0].NodePin->GetOwningNode())
3789           Если (ComponentSourceNode)
3792             Выходит из ближайшего цикла или switch — break;
3798       Вызывает KernelNode->PostLoadRemoveDeprecatedNumThreadsPin()
3802       Если (PrimaryGroupPin->GetSubPins().Num() > 0)
3804         Переходит к следующей итерации — continue;
3807       Если (ComponentSourceNode)
3809         Вызывает Graph->AddLink(ComponentSourceNode->GetComponentPin(), KernelNode->GetPrimaryGroupPin_Internal())
3814     Если (const UOptimusNode_DataInterface* DataInterfaceNode = Cast<UOptimusNode_DataInterface>(Node))
3816       Если (Cast<IOptimusDeprecatedExecutionDataInterface>(DataInterfaceNode->GetDataInterface(GetTransientPackage())))
3818         Вызывает DeprecatedExecutionDataInterfaceNodes.Add(Node)
3823   Вызывает Graph->RemoveNodes(DeprecatedExecutionDataInterfaceNodes)
3826 Операция — (void)MarkPackageDirty()
```

<a id="sym-58239"></a>

## UOptimusDeformer::PostLoadRemoveDeprecatedValueContainerGeneratorClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 3829 · function

```
void UOptimusDeformer::PostLoadRemoveDeprecatedValueContainerGeneratorClass()
```

AST · строки 3829–3843

```
3832 Объявляет — TArray<UObject*> ObjectsInPackage;
3833 Вызывает GetObjectsWithOuter(GetPackage(), ObjectsInPackage, EGetObjectsFlags::None)
3835 Перебор — for (UObject* Object : ObjectsInPackage)
3837   Если (UOptimusValueContainerGeneratorClass* GeneratorClass = Cast<UOptimusValueContainerGeneratorClass>(Object))
3839     Вызывает Optimus::RemoveObject(GeneratorClass)
3840     Вызывает Optimus::RemoveObject(GeneratorClass->GetDefaultObject())
```

<a id="sym-58240"></a>

## UOptimusDeformer::PostLoadMoveValueFromGraphDataInterfaceToDeformerValueMap

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 3846 · function

```
void UOptimusDeformer::PostLoadMoveValueFromGraphDataInterfaceToDeformerValueMap()
```

AST с фрагментами · строки 3846–3909

```
3848 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS int ConstantUniqueSuffix = 0;
3850 Перебор — for (FOptimusComputeGraphInfo& Info : ComputeGraphs)
3852   Если (UOptimusGraphDataInterface* GraphDataInterface = Info.ComputeGraph->GetGraphDataInterfaceForPostLoadFixUp())
3854     Перебор — for (FOptimusGraphVariableDescription& OldDescription : GraphDataInterface->Variables)
3856       Если (OldDescription.ShaderValue_DEPRECATED.IsValid())
3858         Объявляет — FOptimusValueDescription NewDescription;
3859         Записывает в NewDescription.ValueUsage значение EOptimusValueUsage::GPU
3860         Записывает в NewDescription.DataType значение FOptimusDataTypeRegistry::Get().FindType(OldDescription.ValueType)
3861         Записывает в NewDescription.ShaderValue значение OldDescription.ShaderValue_DEPRECATED
3865         Объявляет — FOptimusValueIdentifier ValueId = {EOptimusValueType::Constant, *(OldDescription.Name + TEXT("_PostLoadFixUp_") + FString::FromInt(ConstantUniqueSuffix))};
3866         Операция — ConstantUniqueSuffix++
3867         Вызывает ValueMap.Add(ValueId, MoveTemp(NewDescription))
3869         Записывает в OldDescription.ValueId значение ValueId
3871       Иначе
3873         Объявляет — FName VariableName = NAME_None;
3876         Если (OldDescription.SourceObject_DEPRECATED.IsNull())
3878           Записывает в VariableName значение *OldDescription.Name
3880         Иначе
3882           Записывает в VariableName значение *(Optimus::ExtractSourceValueName(OldDescription.Name))
3885         Объявляет — FOptimusValueIdentifier ValueId = {EOptimusValueType::Variable, VariableName};
3886         Если (!ValueMap.Contains(ValueId))
3888           Перебор — for (UOptimusVariableDescription* VariableDescription : GetVariables())
3890             Если (VariableDescription->VariableName == VariableName)
3892               Объявляет — FOptimusValueDescription NewDescription;
3893               Записывает в NewDescription.ValueUsage значение EOptimusValueUsage::GPU
3894               Записывает в NewDescription.DataType значение FOptimusDataTypeRegistry::Get().FindType(OldDescription.ValueType)
3895               Записывает в NewDescription.ShaderValue значение VariableDescription->DefaultValueStruct.GetShaderValue(VariableDescription->DataType)
3896               Вызывает ValueMap.Add(ValueId, MoveTemp(NewDescription))
3897               Выходит из ближайшего цикла или switch — break;
3902         Записывает в OldDescription.ValueId значение ValueId
3908 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-58241"></a>

## UOptimusDeformer::FindCompatibleBindingWithInterface

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 3912 · function

```
UOptimusComponentSourceBinding * UOptimusDeformer::FindCompatibleBindingWithInterface(const UOptimusComputeDataInterface * InDataInterface) const
```

AST · строки 3912–3939

```
3915 Если (!ensure(InDataInterface))
3917   Возвращает nullptr
3920 Перебор — for (UOptimusComponentSourceBinding* Binding: GetComponentBindings())
3922   Если (!ensure(Binding->GetComponentSource()))
3924     Переходит к следующей итерации — continue;
3930   Объявляет — const UClass* BindingComponentClass = Binding->GetComponentSource()->GetComponentClass();
3931   Объявляет — const UClass* InterfaceComponentClass = InDataInterface->GetRequiredComponentClass();
3932   Если (BindingComponentClass->IsChildOf(InterfaceComponentClass))
3934     Возвращает Binding
3938 Возвращает nullptr
```

<a id="sym-58242"></a>

## UOptimusDeformer::BeginDestroy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 3941 · function

```
void UOptimusDeformer::BeginDestroy()
```

AST · строки 3941–3946

```
3943 Вызывает Super::BeginDestroy()
3945 Вызывает FOptimusDataTypeRegistry::Get().GetOnDataTypeChanged().RemoveAll(this)
```

<a id="sym-58243"></a>

## UOptimusDeformer::PostRename

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 3948 · function

```
void UOptimusDeformer::PostRename(UObject * OldOuter,const FName OldName)
```

AST · строки 3948–3961

```
3950 Вызывает Super::PostRename(OldOuter, OldName)
3955 Объявляет — TArray<UClass*> ClassObjects = Optimus::GetClassObjectsInPackage(OldOuter->GetPackage());
3957 Перебор — for (UClass* ClassObject : ClassObjects)
3959   Вызывает Optimus::RenameObject(ClassObject, nullptr, GetPackage())
```

<a id="sym-58244"></a>

## UOptimusDeformer::GetAssetRegistryTags

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 3963 · function

```
void UOptimusDeformer::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

AST · строки 3963–3968

```
3965 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
3966 Вызывает Super::GetAssetRegistryTags(OutTags)
3967 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-58245"></a>

## UOptimusDeformer::GetAssetRegistryTags

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 3970 · function

```
void UOptimusDeformer::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 3970–4016

```
3972 Вызывает Super::GetAssetRegistryTags(Context)
3974 Объявляет — UClass* BindingClass = nullptr;
3976 Если (Bindings != nullptr)
3978   Перебор — for (UOptimusComponentSourceBinding const* Binding : Bindings->Bindings)
3980     Если (Binding != nullptr && Binding->IsPrimaryBinding())
3982       Если (Binding->GetComponentSource() != nullptr)
3984         Записывает в BindingClass значение Binding->GetComponentSource()->GetComponentClass()
3985         Выходит из ближайшего цикла или switch — break;
3991 Если (BindingClass != nullptr)
3993   Объявляет — FSoftClassPath ClassPath(BindingClass);
3994   Вызывает Context.AddTag(FAssetRegistryTag(TEXT("PrimaryBindingClass"), *ClassPath.ToString(), FAssetRegistryTag::TT_Hidden))
3999 Объявляет — FOptimusFunctionNodeGraphHeaderWithGuidArray PublicFunctionHeadersArray;
4000 Перебор — for (const UOptimusFunctionNodeGraph* FunctionNodeGraph: GetFunctionGraphs(UOptimusFunctionNodeGraph::AccessSpecifierPublicName))
4002   Вызывает PublicFunctionHeadersArray.Headers.Add(FunctionNodeGraph->GetHeaderWithGuid())
4005 Объявляет — FString PublicFunctionString;
4007 Вызывает FOptimusFunctionNodeGraphHeaderWithGuidArray::StaticStruct()->ExportText(PublicFunctionString, &PublicFunctionHeadersArray, nullptr, nullptr, PPF_None, nullptr)
4009 Вызывает Context.AddTag(FAssetRegistryTag(PublicFunctionsWithGuidAssetTagName, *PublicFunctionString, FAssetRegistryTag::TT_Hidden))
4013 Объявляет — const FName& TagName = SkeletalMeshHalfEdgeBufferAccessor::GetHalfEdgeRequirementAssetTagName();
4014 Вызывает Context.AddTag(FAssetRegistryTag(TagName, IsSkeletalMeshHalfEdgeBufferRequired() ? TEXT("True") : TEXT("False"), FAssetRegistryTag::TT_Hidden))
```

<a id="sym-58246"></a>

## UOptimusDeformer::PostEditChangeProperty

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 4020 · function

```
void UOptimusDeformer::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 4020–4025

```
4022 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
4024 Вызывает MarkModified()
```

<a id="sym-58247"></a>

## UOptimusDeformer::CreateSettingsInstance

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 4029 · function

```
UMeshDeformerInstanceSettings * UOptimusDeformer::CreateSettingsInstance(UMeshComponent * InMeshComponent)
```

AST · строки 4029–4037

```
4031 Объявляет — FName SettingsName(GetName() + TEXT("_Settings"));
4032 Объявляет — const EObjectFlags CreateObjectFlags = InMeshComponent->HasAnyFlags(RF_ArchetypeObject) ? RF_Public : RF_NoFlags;
4033 Записывает в SettingsName значение MakeUniqueObjectName(InMeshComponent, UOptimusDeformerInstanceSettings::StaticClass(), SettingsName)
4034 Объявляет — UOptimusDeformerInstanceSettings *Settings = NewObject<UOptimusDeformerInstanceSettings>(InMeshComponent, SettingsName, CreateObjectFlags);
4035 Вызывает Settings->InitializeSettings(this, InMeshComponent)
4036 Возвращает Settings
```

<a id="sym-58248"></a>

## UOptimusDeformer::CreateInstance

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 4040 · function

```
UMeshDeformerInstance * UOptimusDeformer::CreateInstance(UMeshComponent * InMeshComponent,UMeshDeformerInstanceSettings * InSettings)
```

AST · строки 4040–4069

```
4045 Если (InMeshComponent == nullptr)
4047   Возвращает nullptr
4051 Объявляет — EShaderPlatform Platform = InMeshComponent->GetScene() != nullptr ? InMeshComponent->GetScene()->GetShaderPlatform() : GMaxRHIShaderPlatform;
4052 Если (!Optimus::IsEnabled() || !Optimus::IsSupported(Platform))
4054   Возвращает nullptr
4058 Объявляет — const UWorld* World = InMeshComponent->GetWorld();
4059 Если (World && World->IsNetMode(NM_DedicatedServer))
4061   Возвращает nullptr
4064 Объявляет — UOptimusDeformerDynamicInstanceManager* InstanceManager = NewObject<UOptimusDeformerDynamicInstanceManager>(InMeshComponent);
4066 Записывает в InstanceManager->DefaultInstance значение CreateOptimusInstance(InMeshComponent, InSettings)
4068 Возвращает InstanceManager
```

<a id="sym-58249"></a>

## UOptimusDeformer::CreateOptimusInstance

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 4071 · function

```
UOptimusDeformerInstance * UOptimusDeformer::CreateOptimusInstance(UMeshComponent * InMeshComponent,UMeshDeformerInstanceSettings * InSettings)
```

AST · строки 4071–4087

```
4073 Объявляет — const FName InstanceName = Optimus::GetUniqueNameForScope(InMeshComponent ,*(GetName() + TEXT("_Instance")));
4075 Объявляет — UOptimusDeformerInstance* Instance = NewObject<UOptimusDeformerInstance>(InMeshComponent, InstanceName);
4076 Вызывает Instance->SetMeshComponent(InMeshComponent)
4077 Вызывает Instance->SetInstanceSettings(Cast<UOptimusDeformerInstanceSettings>(InSettings))
4078 Вызывает Instance->SetupFromDeformer(this)
4080 Вызывает CompileEndDelegate.RemoveAll(Instance)
4082 Вызывает CompileEndDelegate.AddUObject(Instance, &UOptimusDeformerInstance::SetupFromDeformer)
4083 Вызывает ConstantValueUpdateDelegate.AddUObject(Instance, &UOptimusDeformerInstance::SetConstantValueDirect)
4084 Вызывает SetAllInstancesCanbeActiveDelegate.AddUObject(Instance, &UOptimusDeformerInstance::SetCanBeActive)
4086 Возвращает Instance
```

<a id="sym-58250"></a>

## UOptimusDeformer::IsSkeletalMeshHalfEdgeBufferRequired

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 4089 · function

```
bool UOptimusDeformer::IsSkeletalMeshHalfEdgeBufferRequired() const
```

AST · строки 4089–4100

```
4091 Перебор — for (const FOptimusComputeGraphInfo& Info : ComputeGraphs)
4093   Если (Info.ComputeGraph->HasHalfEdgeDataInterface())
4095     Возвращает true
4099 Возвращает false
```

<a id="sym-58251"></a>

## UOptimusDeformer::SetPreviewMesh

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 4103 · function

```
void UOptimusDeformer::SetPreviewMesh(USkeletalMesh * PreviewMesh,bool bMarkAsDirty)
```

AST · строки 4103–4112

```
4105 Если (bMarkAsDirty)
4107   Вызывает Modify()
4109 Записывает в Mesh значение PreviewMesh
```

<a id="sym-58252"></a>

## UOptimusDeformer::GetPreviewMesh

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 4115 · function

```
USkeletalMesh * UOptimusDeformer::GetPreviewMesh() const
```

AST · строки 4115–4118

```
4117 Возвращает Mesh
```

<a id="sym-58253"></a>

## UOptimusDeformer::ResolveCollectionPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 4121 · function

```
IOptimusNodeGraphCollectionOwner * UOptimusDeformer::ResolveCollectionPath(const FString & InPath)
```

AST · строки 4121–4129

```
4123 Если (InPath.IsEmpty())
4125   Возвращает this
4128 Возвращает Cast<IOptimusNodeGraphCollectionOwner>(ResolveGraphPath(InPath))
```

<a id="sym-58254"></a>

## UOptimusDeformer::ResolveGraphPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 4132 · function

```
UOptimusNodeGraph * UOptimusDeformer::ResolveGraphPath(const FString & InGraphPath)
```

AST · строки 4132–4140

```
4134 Объявляет — FStringView PathRemainder;
4136 Объявляет — UOptimusNodeGraph* Graph = ResolveGraphPath(InGraphPath, PathRemainder);
4139 Возвращает PathRemainder.IsEmpty() ? Graph : nullptr
```

<a id="sym-58255"></a>

## UOptimusDeformer::ResolveNodePath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 4143 · function

```
UOptimusNode * UOptimusDeformer::ResolveNodePath(const FString & InNodePath)
```

AST · строки 4143–4151

```
4145 Объявляет — FStringView PathRemainder;
4147 Объявляет — UOptimusNode* Node = ResolveNodePath(InNodePath, PathRemainder);
4150 Возвращает PathRemainder.IsEmpty() ? Node : nullptr
```

<a id="sym-58256"></a>

## UOptimusDeformer::ResolvePinPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 4154 · function

```
UOptimusNodePin * UOptimusDeformer::ResolvePinPath(const FString & InPinPath)
```

AST · строки 4154–4161

```
4156 Объявляет — FStringView PinPath;
4158 Объявляет — UOptimusNode* Node = ResolveNodePath(InPinPath, PinPath);
4160 Возвращает Node ? Node->FindPin(PinPath) : nullptr
```

<a id="sym-58257"></a>

## UOptimusDeformer::FindGraphByName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 4164 · function

```
UOptimusNodeGraph * UOptimusDeformer::FindGraphByName(FName InGraphName) const
```

AST · строки 4164–4175

```
4166 Перебор — for (UOptimusNodeGraph* Graph : GetGraphs())
4168   Если (Graph->GetFName() == InGraphName)
4170     Возвращает Graph
4174 Возвращает nullptr
```

<a id="sym-58258"></a>

## UOptimusDeformer::CreateGraphDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 4177 · function

```
UOptimusNodeGraph * UOptimusDeformer::CreateGraphDirect(EOptimusNodeGraphType InType,FName InName,TOptional<int32> InInsertBefore)
```

AST · строки 4177–4241

```
4185 Если (InType == EOptimusNodeGraphType::Update || InType == EOptimusNodeGraphType::Transient)
4188   Возвращает nullptr
4191 Объявляет — UClass* GraphClass = UOptimusNodeGraph::StaticClass();
4193 Если (InType == EOptimusNodeGraphType::Setup)
4196   Если (Graphs.Num() > 1 && Graphs[0]->GetGraphType() == EOptimusNodeGraphType::Setup)
4198     Возвращает nullptr
4202   Записывает в InName значение UOptimusNodeGraph::SetupGraphName
4204 Иначе
4204   Если (InType == EOptimusNodeGraphType::ExternalTrigger)
4206     Если (!UOptimusNodeGraph::IsValidUserGraphName(InName.ToString()))
4208       Возвращает nullptr
4212     Записывает в InName значение Optimus::GetUniqueNameForScope(this, InName)
4214   Иначе
4214     Если (InType == EOptimusNodeGraphType::Function)
4216       Если (!UOptimusNodeGraph::IsValidUserGraphName(InName.ToString()))
4218         Возвращает nullptr
4221       Записывает в GraphClass значение UOptimusFunctionNodeGraph::StaticClass()
4224       Записывает в InName значение Optimus::GetUniqueNameForScope(this, InName)
4227 Объявляет — UOptimusNodeGraph* Graph = NewObject<UOptimusNodeGraph>(this, GraphClass, InName, RF_Transactional);
4229 Вызывает Graph->SetGraphType(InType)
4231 Если (InInsertBefore.IsSet())
4233   Если (!AddGraphDirect(Graph, InInsertBefore.GetValue()))
4235     Вызывает Optimus::RemoveObject(Graph)
4236     Возвращает nullptr
4240 Возвращает Graph
```

<a id="sym-58259"></a>

## UOptimusDeformer::AddGraphDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 4244 · function

```
bool UOptimusDeformer::AddGraphDirect(UOptimusNodeGraph * InGraph,int32 InInsertBefore)
```

AST · строки 4244–4302

```
4249 Если (InGraph == nullptr || InGraph->GetOuter() != this)
4251   Возвращает false
4254 Объявляет — const bool bHaveSetupGraph = (Graphs.Num() > 1 && Graphs[0]->GetGraphType() == EOptimusNodeGraphType::Setup);
4257 Если (InInsertBefore == INDEX_NONE)
4259   Записывает в InInsertBefore значение Graphs.Num()
4262 Выбор ветви — switch (InGraph->GetGraphType())
4264   Ветка EOptimusNodeGraphType::Update
4266     Возвращает false
4268   Ветка EOptimusNodeGraphType::Setup
4270     Если (bHaveSetupGraph)
4272       Возвращает false
4275     Записывает в InInsertBefore значение 0
4276     Выходит из ближайшего цикла или switch — break;
4278   Ветка EOptimusNodeGraphType::ExternalTrigger
4280     Записывает в InInsertBefore значение FMath::Clamp(InInsertBefore, bHaveSetupGraph ? 1 : 0, GetUpdateGraphIndex())
4281     Выходит из ближайшего цикла или switch — break;
4283   Ветка EOptimusNodeGraphType::Function
4285     Записывает в InInsertBefore значение Graphs.Num()
4286     Выходит из ближайшего цикла или switch — break;
4288   Ветка EOptimusNodeGraphType::SubGraph
4290     Возвращает false
4292   Ветка EOptimusNodeGraphType::Transient
4293     Вызывает checkNoEntry()
4294     Возвращает false
4297 Вызывает Graphs.Insert(InGraph, InInsertBefore)
4299 Вызывает Notify(EOptimusGlobalNotifyType::GraphAdded, InGraph)
4301 Возвращает true
```

<a id="sym-58260"></a>

## UOptimusDeformer::RemoveGraphDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 4305 · function

```
bool UOptimusDeformer::RemoveGraphDirect(UOptimusNodeGraph * InGraph,bool bInDeleteGraph)
```

AST · строки 4305–4333

```
4311 Объявляет — const int32 GraphIndex = Graphs.IndexOfByKey(InGraph);
4312 Если (GraphIndex == INDEX_NONE)
4314   Возвращает false
4317 Если (InGraph->GetGraphType() == EOptimusNodeGraphType::Update)
4319   Возвращает false
4322 Вызывает Graphs.RemoveAt(GraphIndex)
4324 Вызывает Notify(EOptimusGlobalNotifyType::GraphRemoved, InGraph)
4326 Если (bInDeleteGraph)
4329   Вызывает Optimus::RemoveObject(InGraph)
4332 Возвращает true
```

<a id="sym-58261"></a>

## UOptimusDeformer::MoveGraphDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 4337 · function

```
bool UOptimusDeformer::MoveGraphDirect(UOptimusNodeGraph * InGraph,int32 InInsertBefore)
```

AST · строки 4337–4376

```
4342 Объявляет — const int32 GraphOldIndex = Graphs.IndexOfByKey(InGraph);
4343 Если (GraphOldIndex == INDEX_NONE)
4345   Возвращает false
4348 Если (InGraph->GetGraphType() != EOptimusNodeGraphType::ExternalTrigger)
4350   Возвращает false
4355 Если (InInsertBefore == INDEX_NONE)
4357   Записывает в InInsertBefore значение GetUpdateGraphIndex()
4359 Иначе
4361   Объявляет — const bool bHaveSetupGraph = (Graphs.Num() > 1 && Graphs[0]->GetGraphType() == EOptimusNodeGraphType::Setup);
4362   Записывает в InInsertBefore значение FMath::Clamp(InInsertBefore, bHaveSetupGraph ? 1 : 0, GetUpdateGraphIndex())
4365 Если (GraphOldIndex == InInsertBefore)
4367   Возвращает true
4370 Вызывает Graphs.RemoveAt(GraphOldIndex)
4371 Вызывает Graphs.Insert(InGraph, InInsertBefore)
4373 Вызывает Notify(EOptimusGlobalNotifyType::GraphIndexChanged, InGraph)
4375 Возвращает true
```

<a id="sym-58262"></a>

## UOptimusDeformer::RenameGraphDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 4378 · function

```
bool UOptimusDeformer::RenameGraphDirect(UOptimusNodeGraph * InGraph,const FString & InNewName)
```

AST · строки 4378–4387

```
4380 Если (Optimus::RenameObject(InGraph, *InNewName, nullptr))
4382   Вызывает Notify(EOptimusGlobalNotifyType::GraphRenamed, InGraph)
4383   Возвращает true
4386 Возвращает false
```

<a id="sym-58263"></a>

## UOptimusDeformer::RenameGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 4390 · function

```
bool UOptimusDeformer::RenameGraph(UOptimusNodeGraph * InGraph,const FString & InNewName)
```

AST · строки 4390–4412

```
4393 Объявляет — int32 GraphIndex = Graphs.IndexOfByKey(InGraph);
4394 Если (GraphIndex == INDEX_NONE)
4396   Возвращает false
4400 Если (InGraph->GetGraphType() == EOptimusNodeGraphType::Setup || InGraph->GetGraphType() == EOptimusNodeGraphType::Update)
4403   Возвращает false
4406 Если (!UOptimusNodeGraph::IsValidUserGraphName(InNewName))
4408   Возвращает false
4411 Возвращает GetActionStack()->RunAction<FOptimusNodeGraphAction_RenameGraph>(InGraph, FName(*InNewName))
```

<a id="sym-58264"></a>

## UOptimusDeformer::GetUpdateGraphIndex

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformer.cpp, строка 4415 · function

```
int32 UOptimusDeformer::GetUpdateGraphIndex() const
```

AST · строки 4415–4423

```
4417 Если (const UOptimusNodeGraph* UpdateGraph = GetUpdateGraph(); ensure(UpdateGraph != nullptr))
4419   Возвращает UpdateGraph->GetGraphIndex()
4422 Возвращает INDEX_NONE
```

<a id="sym-58265"></a>

## UOptimusDeformerDynamicInstanceManager::AllocateResources

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerDynamicInstanceManager.cpp, строка 17 · function

```
void UOptimusDeformerDynamicInstanceManager::AllocateResources()
```

AST · строки 17–27

```
21 Вызывает DefaultInstance->AllocateResources()
23 Перебор — for (TPair<FGuid, TObjectPtr<UOptimusDeformerInstance>>& GuidToInstance : GuidToInstanceMap)
25   Вызывает GuidToInstance.Value->AllocateResources()
```

<a id="sym-58266"></a>

## UOptimusDeformerDynamicInstanceManager::ReleaseResources

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerDynamicInstanceManager.cpp, строка 29 · function

```
void UOptimusDeformerDynamicInstanceManager::ReleaseResources()
```

AST · строки 29–44

```
33 Ветка препроцессора — #if WITH_EDITORONLY_DATA
35   Вызывает GeometryReadbackRequests.Reset()
38 Вызывает DefaultInstance->ReleaseResources()
40 Перебор — for (TPair<FGuid, TObjectPtr<UOptimusDeformerInstance>>& GuidToInstance : GuidToInstanceMap)
42   Вызывает GuidToInstance.Value->ReleaseResources()
```

<a id="sym-58267"></a>

## UOptimusDeformerDynamicInstanceManager::EnqueueWork

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerDynamicInstanceManager.cpp, строка 46 · function

```
void UOptimusDeformerDynamicInstanceManager::EnqueueWork(FEnqueueWorkDesc const & InDesc)
```

AST · строки 46–144

```
50 Перебор — for (FGuid Guid : GuidsPendingInit)
52   Если (TObjectPtr<UOptimusDeformerInstance>* InstancePtr = GuidToInstanceMap.Find(Guid))
55     Вызывает (*InstancePtr)->AllocateResources()
59 Вызывает GuidsPendingInit.Reset()
65 Объявляет — TArray<UOptimusDeformerInstance*> SortedInstances;
66 Вызывает SortedInstances.Reserve(GuidToInstanceMap.Num())
68 Объявляет — static const EOptimusDeformerExecutionPhase Phases[] = { EOptimusDeformerExecutionPhase::BeforeDefaultDeformer, EOptimusDeformerExecutionPhase::OverrideDefaultDeformer, EOptimusDeformerExecutionPhase::AfterDefaultDeformer, };
74 Перебор — for (EOptimusDeformerExecutionPhase Phase : Phases)
76   Если (TMap<int32, TArray<FGuid>>* ExecutionGroupQueueMapPtr = ExecutionQueueMap.Find(Phase))
78     Объявляет — TArray<int32> SortedExecutionGroups;
79     Вызывает ExecutionGroupQueueMapPtr->GenerateKeyArray(SortedExecutionGroups)
80     Вызывает SortedExecutionGroups.Sort()
82     Если (Phase == EOptimusDeformerExecutionPhase::OverrideDefaultDeformer)
85       Объявляет — int32 LastOverrideExecutionGroup = SortedExecutionGroups.Last();
86       Объявляет — FGuid LastOverrideInstanceGuid = (*ExecutionGroupQueueMapPtr)[LastOverrideExecutionGroup].Last();
88       Если (TObjectPtr<UOptimusDeformerInstance>* InstancePtr = GuidToInstanceMap.Find(LastOverrideInstanceGuid))
90         Вызывает SortedInstances.Add((*InstancePtr))
93     Иначе
95       Перебор — for (int32 ExecutionGroup : SortedExecutionGroups)
97         Перебор — for (FGuid Guid : (*ExecutionGroupQueueMapPtr)[ExecutionGroup])
99           Если (TObjectPtr<UOptimusDeformerInstance>* InstancePtr = GuidToInstanceMap.Find(Guid))
101             Вызывает SortedInstances.Add((*InstancePtr))
107   Иначе
107     Если (Phase == EOptimusDeformerExecutionPhase::OverrideDefaultDeformer)
110       Вызывает SortedInstances.Add(DefaultInstance)
115 Объявляет — uint8 NumComputeGraphsPossiblyEnqueued = 0;
117 Цикл — for (int32 Index = 0; Index < SortedInstances.Num(); Index++)
119   Объявляет — UOptimusDeformerInstance* Instance = SortedInstances[Index];
121   Записывает в Instance->GraphSortPriorityOffset значение NumComputeGraphsPossiblyEnqueued
122   Обновляет NumComputeGraphsPossiblyEnqueued операцией += с Instance->ComputeGraphExecInfos.Num()
124   Ветка препроцессора — #if WITH_EDITORONLY_DATA
126     Если (Index == SortedInstances.Num() - 1)
128       Перебор — for (TUniquePtr<FMeshDeformerGeometryReadbackRequest>& Request : GeometryReadbackRequests)
130         Вызывает Instance->RequestReadbackDeformerGeometry(MoveTemp(Request))
135   Вызывает Instance->EnqueueWork(InDesc)
139 Вызывает ExecutionQueueMap.Reset()
140 Ветка препроцессора — #if WITH_EDITORONLY_DATA
142   Вызывает GeometryReadbackRequests.Reset()
```

<a id="sym-58268"></a>

## UOptimusDeformerDynamicInstanceManager::GetOutputBuffers

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerDynamicInstanceManager.cpp, строка 146 · function

```
EMeshDeformerOutputBuffer UOptimusDeformerDynamicInstanceManager::GetOutputBuffers() const
```

AST · строки 146–152

```
149 Объявляет — EMeshDeformerOutputBuffer Result = EMeshDeformerOutputBuffer::SkinnedMeshPosition | EMeshDeformerOutputBuffer::SkinnedMeshTangents | EMeshDeformerOutputBuffer::SkinnedMeshVertexColor;
151 Возвращает Result
```

<a id="sym-58269"></a>

## UOptimusDeformerDynamicInstanceManager::RequestReadbackDeformerGeometry

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerDynamicInstanceManager.cpp, строка 155 · function

```
bool UOptimusDeformerDynamicInstanceManager::RequestReadbackDeformerGeometry(TUniquePtr<FMeshDeformerGeometryReadbackRequest> InRequest)
```

AST · строки 155–161

```
158 Вызывает GeometryReadbackRequests.Add(MoveTemp(InRequest))
160 Возвращает true
```

<a id="sym-58270"></a>

## UOptimusDeformerDynamicInstanceManager::GetInstanceForSourceDeformer

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerDynamicInstanceManager.cpp, строка 164 · function

```
UMeshDeformerInstance * UOptimusDeformerDynamicInstanceManager::GetInstanceForSourceDeformer()
```

AST · строки 164–167

```
166 Возвращает DefaultInstance
```

<a id="sym-58271"></a>

## UOptimusDeformerDynamicInstanceManager::OnObjectBeginDestroy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerDynamicInstanceManager.cpp, строка 169 · function

```
void UOptimusDeformerDynamicInstanceManager::OnObjectBeginDestroy(IMeshDeformerProducer * InObject)
```

AST · строки 169–192

```
171 Если (TArray<FGuid>* Instances = ProducerToGuidsMap.Find(Cast<UObject>(InObject)))
173   Объявляет — TArray<FGuid> InstancesToRemove = *Instances;
174   Перебор — for (FGuid Guid : InstancesToRemove)
176     Если (TObjectPtr<UOptimusDeformerInstance>* InstancePtr = GuidToInstanceMap.Find(Guid))
178       Если (*InstancePtr)
180         Вызывает (*InstancePtr)->ReleaseResources()
184     Вызывает GuidToInstanceMap.Remove(Guid)
188 Вызывает ProducerToGuidsMap.Remove(Cast<UObject>(InObject))
190 Вызывает InObject->OnBeginDestroy().RemoveAll(this)
```

<a id="sym-58272"></a>

## UOptimusDeformerDynamicInstanceManager::BeginDestroy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerDynamicInstanceManager.cpp, строка 194 · function

```
void UOptimusDeformerDynamicInstanceManager::BeginDestroy()
```

AST · строки 194–213

```
196 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
197 Вызывает ProducerToGuidsMap.GenerateKeyArray(Objects)
201 Перебор — for (TWeakObjectPtr<UObject>& Object : Objects)
203   Если (Object.IsValid())
205     Если (IMeshDeformerProducer* ManagedObject = Cast<IMeshDeformerProducer>(Object))
207       Вызывает ManagedObject->OnBeginDestroy().RemoveAll(this)
212 Вызывает Super::BeginDestroy()
```

<a id="sym-58273"></a>

## UOptimusDeformerDynamicInstanceManager::AddProducerDeformer

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerDynamicInstanceManager.cpp, строка 215 · function

```
void UOptimusDeformerDynamicInstanceManager::AddProducerDeformer(IMeshDeformerProducer * InProducer,FGuid InInstanceGuid,UOptimusDeformer * InDeformer)
```

AST · строки 215–242

```
217 Вызывает check(IsInGameThread())
219 Если (ensure(!GuidToInstanceMap.Contains(InInstanceGuid)))
221   Объявляет — UOptimusDeformerInstance* DeformerInstance = InDeformer->CreateOptimusInstance(CastChecked<UMeshComponent>(GetOuter()), nullptr);
222   Вызывает GuidToInstanceMap.Add(InInstanceGuid, DeformerInstance)
223   Вызывает GuidsPendingInit.Add(InInstanceGuid)
225   Если (TArray<FGuid>* GuidArray = ProducerToGuidsMap.Find(Cast<UObject>(InProducer)))
227     Вызывает GuidArray->Add(InInstanceGuid)
229   Иначе
231     Вызывает ProducerToGuidsMap.Add(Cast<UObject>(InProducer), {InInstanceGuid})
234     Вызывает check(!InProducer->OnBeginDestroy().IsBoundToObject(this))
237     Объявляет — UOptimusDeformerDynamicInstanceManager* DeformerInstanceManager = this;
238     Вызывает InProducer->OnBeginDestroy().AddUObject(this, &UOptimusDeformerDynamicInstanceManager::OnObjectBeginDestroy)
```

<a id="sym-58274"></a>

## UOptimusDeformerDynamicInstanceManager::GetDeformerInstance

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerDynamicInstanceManager.cpp, строка 244 · function

```
UOptimusDeformerInstance * UOptimusDeformerDynamicInstanceManager::GetDeformerInstance(FGuid InInstanceGuid)
```

AST · строки 244–254

```
246 Объявляет — TObjectPtr<UOptimusDeformerInstance>* InstancePtr = GuidToInstanceMap.Find(InInstanceGuid);
248 Если (InstancePtr)
250   Возвращает *InstancePtr
253 Возвращает nullptr
```

<a id="sym-58275"></a>

## UOptimusDeformerDynamicInstanceManager::EnqueueProducerDeformer

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerDynamicInstanceManager.cpp, строка 256 · function

```
void UOptimusDeformerDynamicInstanceManager::EnqueueProducerDeformer(FGuid InInstanceGuid,EOptimusDeformerExecutionPhase InExecutionPhase,int32 InExecutionGroup)
```

AST · строки 256–270

```
260 Объявляет — FScopeLock ScopeLock(&EnqueueCriticalSection);
261 Объявляет — TArray<FGuid>& InstanceQueueRef = ExecutionQueueMap.FindOrAdd(InExecutionPhase).FindOrAdd(InExecutionGroup);
265 Если (FGuid* BadInstance = InstanceQueueRef.FindByKey(InInstanceGuid))
267   Записывает в *BadInstance значение FGuid()
269 Вызывает InstanceQueueRef.Add(InInstanceGuid)
```

<a id="sym-58276"></a>

## FOptimusPersistentBufferPool::GetResourceBuffers

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 33 · function

```
void FOptimusPersistentBufferPool::GetResourceBuffers(FRDGBuilder & GraphBuilder,FName InResourceName,int32 InLODIndex,int32 InElementStride,int32 InRawStride,TArray<int32> const & InElementCounts,TArray<FRDGBufferRef> & OutBuffers,bool & bOutJustAllocated)
```

AST · строки 33–60

```
43 Вызывает OutBuffers.Reset()
44 Записывает в bOutJustAllocated значение false
46 Объявляет — TMap<int32, TArray<FOptimusPersistentStructuredBuffer>>& LODResources = ResourceBuffersMap.FindOrAdd(InResourceName);
47 Объявляет — TArray<FOptimusPersistentStructuredBuffer>* ResourceBuffersPtr = LODResources.Find(InLODIndex);
48 Если (ResourceBuffersPtr == nullptr)
51   Объявляет — TArray<FOptimusPersistentStructuredBuffer> ResourceBuffers;
52   Вызывает AllocateBuffers(GraphBuilder, InElementStride, InRawStride, InElementCounts, ResourceBuffers, OutBuffers)
53   Вызывает LODResources.Add(InLODIndex, MoveTemp(ResourceBuffers))
54   Записывает в bOutJustAllocated значение true
56 Иначе
58   Вызывает ValidateAndGetBuffers(GraphBuilder,InElementStride, InElementCounts, *ResourceBuffersPtr, OutBuffers)
```

<a id="sym-58277"></a>

## FOptimusPersistentBufferPool::GetImplicitPersistentBuffers

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 62 · function

```
void FOptimusPersistentBufferPool::GetImplicitPersistentBuffers(FRDGBuilder & GraphBuilder,FName DataInterfaceName,int32 InLODIndex,int32 InElementStride,int32 InRawStride,TArray<int32> const & InElementCounts,TArray<FRDGBuffer * > & OutBuffers,bool & bOutJustAllocated)
```

AST · строки 62–89

```
72 Вызывает OutBuffers.Reset()
73 Записывает в bOutJustAllocated значение false
75 Объявляет — TMap<int32, TArray<FOptimusPersistentStructuredBuffer>>& LODResources = ImplicitBuffersMap.FindOrAdd(DataInterfaceName);
76 Объявляет — TArray<FOptimusPersistentStructuredBuffer>* ResourceBuffersPtr = LODResources.Find(InLODIndex);
77 Если (ResourceBuffersPtr == nullptr)
80   Объявляет — TArray<FOptimusPersistentStructuredBuffer> ResourceBuffers;
81   Вызывает AllocateBuffers(GraphBuilder, InElementStride, InRawStride, InElementCounts, ResourceBuffers, OutBuffers)
82   Вызывает LODResources.Add(InLODIndex, MoveTemp(ResourceBuffers))
83   Записывает в bOutJustAllocated значение true
85 Иначе
87   Вызывает ValidateAndGetBuffers(GraphBuilder,InElementStride, InElementCounts, *ResourceBuffersPtr, OutBuffers)
```

<a id="sym-58278"></a>

## FOptimusPersistentBufferPool::AllocateBuffers

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 93 · function

```
void FOptimusPersistentBufferPool::AllocateBuffers(FRDGBuilder & GraphBuilder,int32 InElementStride,int32 InRawStride,TArray<int32> const & InElementCounts,TArray<FOptimusPersistentStructuredBuffer> & OutResourceBuffers,TArray<FRDGBuffer * > & OutBuffers)
```

AST · строки 93–120

```
102 Вызывает OutResourceBuffers.Reserve(InElementCounts.Num())
105 Вызывает check(InRawStride == 0 || InElementStride % InRawStride == 0)
106 Объявляет — const int32 Stride = InRawStride ? InRawStride : InElementStride;
107 Объявляет — const int32 ElementStrideMultiplier = InRawStride ? InElementStride / InRawStride : 1;
109 Цикл — for (int32 Index = 0; Index < InElementCounts.Num(); Index++)
111   Объявляет — FRDGBufferDesc BufferDesc = FRDGBufferDesc::CreateStructuredDesc(Stride, InElementCounts[Index] * ElementStrideMultiplier);
112   Объявляет — FRDGBufferRef Buffer = GraphBuilder.CreateBuffer(BufferDesc, TEXT("FOptimusPersistentBuffer"), ERDGBufferFlags::None);
113   Вызывает OutBuffers.Add(Buffer)
115   Объявляет — FOptimusPersistentStructuredBuffer& PersistentBuffer = OutResourceBuffers.AddDefaulted_GetRef();
116   Записывает в PersistentBuffer.ElementStride значение InElementStride
117   Записывает в PersistentBuffer.ElementCount значение InElementCounts[Index]
118   Записывает в PersistentBuffer.PooledBuffer значение GraphBuilder.ConvertToExternalBuffer(Buffer)
```

<a id="sym-58279"></a>

## FOptimusPersistentBufferPool::ValidateAndGetBuffers

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 122 · function

```
void FOptimusPersistentBufferPool::ValidateAndGetBuffers(FRDGBuilder & GraphBuilder,int32 InElementStride,TArray<int32> const & InElementCounts,const TArray<FOptimusPersistentStructuredBuffer> & InResourceBuffers,TArray<FRDGBuffer * > & OutBuffers) const
```

AST · строки 122–153

```
133 Если (!ensure(InResourceBuffers.Num() == InElementCounts.Num()))
135   Завершает вызов без значения
138 Цикл — for (int32 Index = 0; Index < InResourceBuffers.Num(); Index++)
140   Объявляет — const FOptimusPersistentStructuredBuffer& PersistentBuffer = InResourceBuffers[Index];
141   Если (!ensure(PersistentBuffer.PooledBuffer.IsValid()) || !ensure(PersistentBuffer.ElementStride == InElementStride) || !ensure(PersistentBuffer.ElementCount == InElementCounts[Index]))
145     Вызывает OutBuffers.Reset()
146     Завершает вызов без значения
150   Объявляет — FRDGBufferRef Buffer = GraphBuilder.RegisterExternalBuffer(PersistentBuffer.PooledBuffer);
151   Вызывает OutBuffers.Add(Buffer)
```

<a id="sym-58280"></a>

## FOptimusPersistentBufferPool::ReleaseResources

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 155 · function

```
void FOptimusPersistentBufferPool::ReleaseResources()
```

AST · строки 155–160

```
157 Вызывает check(IsInRenderingThread())
158 Вызывает ResourceBuffersMap.Reset()
159 Вызывает ImplicitBuffersMap.Reset()
```

<a id="sym-58281"></a>

## FOptimusDeformerInstanceExecInfo::FOptimusDeformerInstanceExecInfo

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 162 · function

```
FOptimusDeformerInstanceExecInfo::FOptimusDeformerInstanceExecInfo()
```

Выполняет присваивание GraphType из EOptimusNodeGraphType::Update. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 162–165

```
164 Записывает в GraphType значение EOptimusNodeGraphType::Update
```

<a id="sym-58282"></a>

## FOptimusDeformerInstanceComponentBinding::GetSanitizedComponentName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 168 · function

```
bool FOptimusDeformerInstanceComponentBinding::GetSanitizedComponentName(FString & InOutName)
```

AST · строки 168–172

```
171 Возвращает InOutName.RemoveFromEnd(TEXT("_GEN_VARIABLE"))
```

<a id="sym-58283"></a>

## FOptimusDeformerInstanceComponentBinding::GetSanitizedComponentName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 174 · function

```
FName FOptimusDeformerInstanceComponentBinding::GetSanitizedComponentName(FName InName)
```

AST · строки 174–183

```
176 Объявляет — FString Name = InName.ToString();
177 Если (GetSanitizedComponentName(Name))
179   Возвращает FName(Name)
182 Возвращает InName
```

<a id="sym-58284"></a>

## FOptimusDeformerInstanceComponentBinding::GetSanitizedComponentName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 185 · function

```
FName FOptimusDeformerInstanceComponentBinding::GetSanitizedComponentName(UActorComponent const * InComponent)
```

AST · строки 185–188

```
187 Возвращает InComponent ? GetSanitizedComponentName(InComponent->GetFName()) : FName()
```

<a id="sym-58285"></a>

## FOptimusDeformerInstanceComponentBinding::GetActorComponent

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 190 · function

```
TSoftObjectPtr<UActorComponent> FOptimusDeformerInstanceComponentBinding::GetActorComponent(AActor const * InActor,FString const & InName)
```

AST · строки 190–198

```
192 Если (InActor != nullptr && !InName.IsEmpty())
194   Объявляет — FString Path = InActor->GetPathName() + TEXT(".") + InName;
195   Возвращает TSoftObjectPtr<UActorComponent>(FSoftObjectPath(Path))
197 Возвращает {}
```

<a id="sym-58286"></a>

## FOptimusDeformerInstanceComponentBinding::GetActorComponent

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 200 · function

```
TSoftObjectPtr<UActorComponent> FOptimusDeformerInstanceComponentBinding::GetActorComponent(AActor const * InActor) const
```

AST · строки 200–203

```
202 Возвращает GetActorComponent(InActor, ComponentName.ToString())
```

<a id="sym-58287"></a>

## UOptimusDeformerInstanceSettings::InitializeSettings

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 206 · function

```
void UOptimusDeformerInstanceSettings::InitializeSettings(UOptimusDeformer * InDeformer,UMeshComponent * InPrimaryComponent)
```

AST · строки 206–220

```
208 Записывает в Deformer значение InDeformer
210 Объявляет — const TArray<UOptimusComponentSourceBinding*>& ComponentBindings = InDeformer->GetComponentBindings();
211 Вызывает Bindings.SetNum(ComponentBindings.Num())
212 Цикл — for (int32 BindingIndex = 0; BindingIndex < Bindings.Num(); ++BindingIndex)
214   Записывает в Bindings[BindingIndex].ProviderName значение ComponentBindings[BindingIndex]->BindingName
215   Если (BindingIndex == 0)
217     Записывает в Bindings[BindingIndex].ComponentName значение FOptimusDeformerInstanceComponentBinding::GetSanitizedComponentName(InPrimaryComponent)
```

<a id="sym-58288"></a>

## UOptimusDeformerInstanceSettings::GetComponentBindings

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 222 · function

```
void UOptimusDeformerInstanceSettings::GetComponentBindings(UOptimusDeformer * InDeformer,UMeshComponent * InPrimaryComponent,TArray<UActorComponent * > & OutComponents) const
```

AST · строки 222–333

```
227 Объявляет — AActor const* Actor = InPrimaryComponent != nullptr ? InPrimaryComponent->GetOwner() : nullptr;
230 Объявляет — TMap<FName, UActorComponent*> ExistingBindings;
232 Перебор — for (FOptimusDeformerInstanceComponentBinding const& Binding : Bindings)
234   Объявляет — TSoftObjectPtr<UActorComponent> ActorComponent = Binding.GetActorComponent(Actor);
235   Объявляет — UActorComponent* Component = ActorComponent.Get();
236   Вызывает ExistingBindings.Add(Binding.ProviderName, Component)
239 Объявляет — auto GetMatchingComponent = [](const AActor* Actor, const UOptimusComponentSourceBinding* Binding) -> UActorComponent* { if (Actor && Binding) { const TSubclassOf<UActorComponent>& BindingSourceClass = Binding->GetComponentSource()->GetComponentClass(); if (!Binding->ComponentTags.IsEmpty()) { TSet<UActorComponent*> TaggedComponents; for (FName Tag : Binding->ComponentTags) { TArray<UActorComponent*> Components = Actor->GetComponentsByTag(BindingSourceClass, Tag); for (UActorComponent* Component : Components) { TaggedComponents.Add(Component); } } if (!TaggedComponents.IsEmpty()) { TArray<UActorComponent*> RankedTaggedComponents = TaggedComponents.Array(); // Rank the components by the number of tags they match. RankedTaggedComponents.Sort( [Tags=TSet<FName>(Binding->ComponentTags)](const UActorComponent& InCompA, const UActorComponent& InCompB) { TSet<FName> TagsA(InCompA.ComponentTags); TSet<FName> TagsB(InCompB.ComponentTags); return Tags.Intersect(TagsA).Num() < Tags.Intersect(TagsB).Num(); }); if (!RankedTaggedComponents.IsEmpty()) { return RankedTaggedComponents[0]; } } } // Otherwise just use class matching on components owned by the actor. TArray<UActorComponent*> Components; Actor->GetComponents(BindingSourceClass, Components); if (!Components.IsEmpty()) { return Components[0]; } } return nullptr; };
289 Объявляет — TSet<UActorComponent*> ComponentsUsed;
290 Объявляет — const TArray<UOptimusComponentSourceBinding*>& ComponentBindings = InDeformer->GetComponentBindings();
291 Вызывает OutComponents.Reset(ComponentBindings.Num())
292 Перебор — for (const UOptimusComponentSourceBinding* Binding : ComponentBindings)
294   Объявляет — FName BindingName = Binding->BindingName;
295   Объявляет — UActorComponent* BoundComponent = nullptr;
298   Если (Binding->IsPrimaryBinding())
300     Записывает в BoundComponent значение InPrimaryComponent
302   Иначе
306     Если (ExistingBindings.Contains(BindingName))
308       Если (UActorComponent* Component = ExistingBindings[BindingName])
310         Если (Component->IsA(Binding->GetComponentSource()->GetComponentClass()))
312           Записывает в BoundComponent значение Component
318     Если (!BoundComponent && ComponentResolver.IsBound())
320       Записывает в BoundComponent значение ComponentResolver.Execute(BindingName)
324     Если (!BoundComponent && Actor != nullptr)
326       Записывает в BoundComponent значение GetMatchingComponent(Actor, Binding)
330   Вызывает OutComponents.Add(BoundComponent)
331   Вызывает ComponentsUsed.Add(BoundComponent)
```

<a id="sym-58289"></a>

## UOptimusDeformerInstanceSettings::GetComponentBindings::__anone6d14d180102

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 240 · function

```
UActorComponent * UOptimusDeformerInstanceSettings::GetComponentBindings::__anone6d14d180102(const AActor* Actor, const UOptimusComponentSourceBinding* Binding)
```

Лямбда AST · строки 240–286

```
239 Захват лямбды — []
241 Если (Actor && Binding)
243   Объявляет — const TSubclassOf<UActorComponent>& BindingSourceClass = Binding->GetComponentSource()->GetComponentClass();
244   Если (!Binding->ComponentTags.IsEmpty())
246     Объявляет — TSet<UActorComponent*> TaggedComponents;
247     Перебор — for (FName Tag : Binding->ComponentTags)
249       Объявляет — TArray<UActorComponent*> Components = Actor->GetComponentsByTag(BindingSourceClass, Tag);
250       Перебор — for (UActorComponent* Component : Components)
252         Вызывает TaggedComponents.Add(Component)
256     Если (!TaggedComponents.IsEmpty())
258       Объявляет — TArray<UActorComponent*> RankedTaggedComponents = TaggedComponents.Array();
261       Вызывает RankedTaggedComponents.Sort( [Tags=TSet<FName>(Binding->ComponentTags)](const UActorComponent& InCompA, const UActorComponent& InCompB) { TSet<FName> TagsA(InCompA.ComponentTags); TSet<FName> TagsB(InCompB.ComponentTags); return Tags.Intersect(TagsA).Num() < Tags.Intersect(TagsB).Num(); })
270       Если (!RankedTaggedComponents.IsEmpty())
272         Возвращает RankedTaggedComponents[0]
278   Объявляет — TArray<UActorComponent*> Components;
279   Вызывает Actor->GetComponents(BindingSourceClass, Components)
280   Если (!Components.IsEmpty())
282     Возвращает Components[0]
285 Возвращает nullptr
```

<a id="sym-58290"></a>

## UOptimusDeformerInstanceSettings::GetComponentBindings::__anone6d14d180102::__anone6d14d180202

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 263 · function

```
UOptimusDeformerInstanceSettings::GetComponentBindings::__anone6d14d180102::__anone6d14d180202(const UActorComponent& InCompA, const UActorComponent& InCompB)
```

Лямбда AST · строки 263–268

```
262 Захват лямбды — [Tags=TSet<FName>(Binding->ComponentTags)]
264 Объявляет — TSet<FName> TagsA(InCompA.ComponentTags);
265 Объявляет — TSet<FName> TagsB(InCompB.ComponentTags);
267 Возвращает Tags.Intersect(TagsA).Num() < Tags.Intersect(TagsB).Num()
```

<a id="sym-58291"></a>

## UOptimusDeformerInstanceSettings::GetComponentBindingByName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 335 · function

```
UOptimusComponentSourceBinding const * UOptimusDeformerInstanceSettings::GetComponentBindingByName(FName InBindingName) const
```

AST · строки 335–348

```
337 Если (const UOptimusDeformer* DeformerResolved = Deformer.Get())
339   Перебор — for (UOptimusComponentSourceBinding* Binding: DeformerResolved->GetComponentBindings())
341     Если (Binding->BindingName == InBindingName)
343       Возвращает Binding
347 Возвращает nullptr
```

<a id="sym-58292"></a>

## UOptimusDeformerInstance::SetMeshComponent

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 351 · function

```
void UOptimusDeformerInstance::SetMeshComponent(UMeshComponent * InMeshComponent)
```

AST · строки 351–356

```
353 Вызывает check(InMeshComponent)
354 Записывает в MeshComponent значение InMeshComponent
355 Записывает в Scene значение MeshComponent->GetScene()
```

<a id="sym-58293"></a>

## UOptimusDeformerInstance::SetInstanceSettings

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 358 · function

```
void UOptimusDeformerInstance::SetInstanceSettings(UOptimusDeformerInstanceSettings * InInstanceSettings)
```

Выполняет присваивание InstanceSettings из InInstanceSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 358–361

```
360 Записывает в InstanceSettings значение InInstanceSettings
```

<a id="sym-58294"></a>

## UOptimusDeformerInstance::SetupFromDeformer

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 364 · function

```
void UOptimusDeformerInstance::SetupFromDeformer(UOptimusDeformer * InDeformer)
```

AST · строки 364–486

```
366 Объявляет — const EMeshDeformerOutputBuffer PreviousOutputBuffer = GetOutputBuffers();
369 Вызывает ReleaseResources()
373 Объявляет — TArray<UActorComponent*> BoundComponents;
374 Объявляет — UOptimusDeformerInstanceSettings* InstanceSettingsPtr = InstanceSettings.Get();
375 Если (InstanceSettingsPtr == nullptr)
378   Записывает в InstanceSettingsPtr значение NewObject<UOptimusDeformerInstanceSettings>()
379   Вызывает InstanceSettingsPtr->InitializeSettings(InDeformer, MeshComponent.Get())
381 Вызывает InstanceSettingsPtr->GetComponentBindings(InDeformer, MeshComponent.Get(), BoundComponents)
383 Вызывает WeakBoundComponents.Reset()
384 Перебор — for (UActorComponent* Component : BoundComponents)
386   Вызывает WeakBoundComponents.Add(Component)
389 Вызывает WeakComponentSources.Reset()
390 Объявляет — const TArray<UOptimusComponentSourceBinding*>& ComponentBindings = InDeformer->GetComponentBindings();
391 Перебор — for (const UOptimusComponentSourceBinding* ComponentBinding : ComponentBindings)
393   Вызывает WeakComponentSources.Add(ComponentBinding->GetComponentSource())
397 Записывает в BufferPool значение MakeShared<FOptimusPersistentBufferPool>()
400 Записывает в ValueMap значение InDeformer->ValueMap
401 Записывает в DataInterfacePropertyOverrideMap значение InDeformer->DataInterfacePropertyOverrideMap
404 Вызывает ComputeGraphExecInfos.Reset()
405 Вызывает GraphsToRunOnNextTick.Reset()
407 Цикл — for (int32 GraphIndex = 0; GraphIndex < InDeformer->ComputeGraphs.Num(); ++GraphIndex)
409   Объявляет — FOptimusComputeGraphInfo const& ComputeGraphInfo = InDeformer->ComputeGraphs[GraphIndex];
410   Объявляет — FOptimusDeformerInstanceExecInfo& Info = ComputeGraphExecInfos.AddDefaulted_GetRef();
411   Записывает в Info.GraphName значение ComputeGraphInfo.GraphName
412   Записывает в Info.GraphType значение ComputeGraphInfo.GraphType
413   Записывает в Info.ComputeGraph значение ComputeGraphInfo.ComputeGraph
417   Вызывает Info.ComputeGraphInstance.SetGraphSortPriority(GraphIndex)
419   Если (BoundComponents.Num())
421     Объявляет — UMeshComponent* ActorComponent = MeshComponent.Get();
422     Объявляет — AActor const* Actor = ActorComponent ? ActorComponent->GetOwner() : nullptr;
423     Цикл — for (int32 Index = 0; Index < BoundComponents.Num(); Index++)
425       Вызывает Info.ComputeGraphInstance.CreateDataProviders(Info.ComputeGraph, Index, BoundComponents[Index])
428   Иначе
431     Цикл — for (int32 Index = 0; Index < InDeformer->GetComponentBindings().Num(); Index++)
433       Вызывает Info.ComputeGraphInstance.CreateDataProviders(Info.ComputeGraph, Index, MeshComponent.Get())
437   Перебор — for(TObjectPtr<UComputeDataProvider> DataProvider: Info.ComputeGraphInstance.GetDataProviders())
440     Если (IOptimusPersistentBufferProvider* PersistentBufferProvider = Cast<IOptimusPersistentBufferProvider>(DataProvider))
442       Вызывает PersistentBufferProvider->SetBufferPool(BufferPool)
446     Если (IOptimusDeformerInstanceAccessor* InstanceAccessor = Cast<IOptimusDeformerInstanceAccessor>(DataProvider))
448       Вызывает InstanceAccessor->SetDeformerInstance(this)
451     Если (IOptimusDeformerAssetPathAccessor* AssetPathAccessor = Cast<IOptimusDeformerAssetPathAccessor>(DataProvider))
453       Вызывает AssetPathAccessor->SetOptimusDeformerAssetPath(FTopLevelAssetPath(InDeformer))
456     Ветка препроцессора — #if WITH_EDITORONLY_DATA
457       Если (Info.GraphType == EOptimusNodeGraphType::Update)
459         Если (IOptimusDeformerGeometryReadbackProvider* GeometryReadbackProvider = Cast<IOptimusDeformerGeometryReadbackProvider>(DataProvider))
461           Записывает в WeakGeometryReadbackProvider значение GeometryReadbackProvider
468   Если (Info.GraphType == EOptimusNodeGraphType::Setup)
470     Вызывает GraphsToRunOnNextTick.Add(Info.GraphName)
475 Если (UMeshComponent* Ptr = MeshComponent.Get())
479   Объявляет — const EMeshDeformerOutputBuffer CurrentOutputBuffer = GetOutputBuffers();
480   Если (CurrentOutputBuffer != PreviousOutputBuffer)
482     Вызывает Ptr->MarkRenderStateDirty()
484   Вызывает Ptr->MarkRenderDynamicDataDirty()
```

<a id="sym-58295"></a>

## UOptimusDeformerInstance::SetCanBeActive

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 489 · function

```
void UOptimusDeformerInstance::SetCanBeActive(bool bInCanBeActive)
```

Выполняет присваивание bCanBeActive из bInCanBeActive. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 489–492

```
491 Записывает в bCanBeActive значение bInCanBeActive
```

<a id="sym-58296"></a>

## UOptimusDeformerInstance::GetDataInterfacePropertyOverride

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 494 · function

```
FOptimusValueContainerStruct UOptimusDeformerInstance::GetDataInterfacePropertyOverride(const UComputeDataInterface * DataInterface,FName PinName)
```

AST · строки 494–506

```
496 Если (const FOptimusDataInterfacePropertyOverrideInfo* OverrideInfoPtr = DataInterfacePropertyOverrideMap.Find(DataInterface))
498   Если (const FOptimusValueIdentifier* Overrider = OverrideInfoPtr->PinNameToValueIdMap.Find(PinName))
500     Возвращает ValueMap[*Overrider].Value
505 Возвращает {}
```

<a id="sym-58297"></a>

## UOptimusDeformerInstance::GetShaderValue

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 508 · function

```
const FShaderValueContainer & UOptimusDeformerInstance::GetShaderValue(const FOptimusValueIdentifier & InValueId) const
```

Границы Ctags · строки 508–513

```
512 Возвращает ValueMap[InValueId].ShaderValue
```

<a id="sym-58298"></a>

## UOptimusDeformerInstance::AllocateResources

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 515 · function

```
void UOptimusDeformerInstance::AllocateResources()
```

AST · строки 515–517

```
516 Пустое тело функции.
```

<a id="sym-58299"></a>

## UOptimusDeformerInstance::ReleaseResources

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 519 · function

```
void UOptimusDeformerInstance::ReleaseResources()
```

AST · строки 519–536

```
521 Если (Scene || BufferPool)
523   Вызывает ENQUEUE_RENDER_COMMAND(OptimusReleaseResources)([BufferPool=MoveTemp(BufferPool), Scene = Scene, OwnerPointer = this] (FRHICommandListImmediate& InCmdList) { if (Scene) { ComputeFramework::AbortWork(Scene, OwnerPointer); } if (BufferPool) { BufferPool->ReleaseResources(); } })
```

<a id="sym-58300"></a>

## UOptimusDeformerInstance::ReleaseResources::__anone6d14d180302

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 524 · function

```
UOptimusDeformerInstance::ReleaseResources::__anone6d14d180302(FRHICommandListImmediate& InCmdList)
```

Лямбда AST · строки 524–534

```
523 Захват лямбды — [BufferPool=MoveTemp(BufferPool), Scene = Scene, OwnerPointer = this]
525 Если (Scene)
527   Вызывает ComputeFramework::AbortWork(Scene, OwnerPointer)
530 Если (BufferPool)
532   Вызывает BufferPool->ReleaseResources()
```

<a id="sym-58301"></a>

## UOptimusDeformerInstance::EnqueueWork

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 538 · function

```
void UOptimusDeformerInstance::EnqueueWork(UMeshDeformerInstance::FEnqueueWorkDesc const & InDesc)
```

AST · строки 538–611

```
541 Объявляет — FName ExecutionGroupName;
542 Выбор ветви — switch (InDesc.ExecutionGroup)
544   Ветка UMeshDeformerInstance::ExecutionGroup_Immediate
545     Записывает в ExecutionGroupName значение ComputeTaskExecutionGroup::Immediate
546     Выходит из ближайшего цикла или switch — break;
547   Ветка UMeshDeformerInstance::ExecutionGroup_Default
548   Ветка UMeshDeformerInstance::ExecutionGroup_EndOfFrameUpdate
549     Записывает в ExecutionGroupName значение ComputeTaskExecutionGroup::EndOfFrameUpdate
550     Выходит из ближайшего цикла или switch — break;
551   Ветка UMeshDeformerInstance::ExecutionGroup_BeginInitViews
552     Записывает в ExecutionGroupName значение ComputeTaskExecutionGroup::BeginInitViews
553     Выходит из ближайшего цикла или switch — break;
554   Ветка default
555     Вызывает ensure(0)
556     Завершает вызов без значения
562 Записывает в CurrentExecutionGroupName значение ExecutionGroupName
565 Объявляет — bool bIsWorkEnqueued = false;
566 Если (bCanBeActive)
568   Объявляет — bool AreAllGraphsReady = true;
569   Перебор — for (FOptimusDeformerInstanceExecInfo& Info: ComputeGraphExecInfos)
571     Если (Info.ComputeGraph->HasKernelResourcesPendingShaderCompilation())
573       Записывает в AreAllGraphsReady значение false
574       Выходит из ближайшего цикла или switch — break;
578   Если (AreAllGraphsReady)
581     Объявляет — TSet<FName> GraphsToRun;
583     Объявляет — UE::TScopeLock<FCriticalSection> Lock(GraphsToRunOnNextTickLock);
584     Вызывает Swap(GraphsToRunOnNextTick, GraphsToRun)
587     Перебор — for (FOptimusDeformerInstanceExecInfo& Info: ComputeGraphExecInfos)
589       Если (Info.GraphType == EOptimusNodeGraphType::Update || GraphsToRun.Contains(Info.GraphName))
591         Обновляет bIsWorkEnqueued операцией |= с Info.ComputeGraphInstance.EnqueueWork(Info.ComputeGraph, InDesc.Scene, ExecutionGroupName, InDesc.OwnerName, InDesc.FallbackDelegate, this, GraphSortPriorityOffset)
597 Если (!bIsWorkEnqueued)
601   Вызывает ENQUEUE_RENDER_COMMAND(ComputeFrameworkEnqueueFallback)([FallbackDelegate = InDesc.FallbackDelegate](FRHICommandListImmediate& RHICmdList) { FallbackDelegate.ExecuteIfBound(); })
606 Иначе
606   Если (InDesc.ExecutionGroup == UMeshDeformerInstance::ExecutionGroup_Immediate)
609     Вызывает ComputeFramework::FlushWork(InDesc.Scene, ExecutionGroupName)
```

<a id="sym-58302"></a>

## UOptimusDeformerInstance::EnqueueWork::__anone6d14d180402

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 602 · function

```
UOptimusDeformerInstance::EnqueueWork::__anone6d14d180402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 602–604

```
601 Захват лямбды — [FallbackDelegate = InDesc.FallbackDelegate]
603 Вызывает FallbackDelegate.ExecuteIfBound()
```

<a id="sym-58303"></a>

## UOptimusDeformerInstance::GetOutputBuffers

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 613 · function

```
EMeshDeformerOutputBuffer UOptimusDeformerInstance::GetOutputBuffers() const
```

AST · строки 613–626

```
615 Объявляет — EMeshDeformerOutputBuffer Result = EMeshDeformerOutputBuffer::None;
617 Перебор — for (const FOptimusDeformerInstanceExecInfo& ExecInfo : ComputeGraphExecInfos)
619   Если (const UOptimusComputeGraph* ComputeGraph = Cast<UOptimusComputeGraph>(ExecInfo.ComputeGraph))
621     Обновляет Result операцией |= с ComputeGraph->GetOutputBuffers()
625 Возвращает Result
```

<a id="sym-58304"></a>

## UOptimusDeformerInstance::RequestReadbackDeformerGeometry

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 629 · function

```
bool UOptimusDeformerInstance::RequestReadbackDeformerGeometry(TUniquePtr<FMeshDeformerGeometryReadbackRequest> InRequest)
```

AST · строки 629–638

```
631 Если (WeakGeometryReadbackProvider.IsValid())
633   Вызывает WeakGeometryReadbackProvider->RequestReadbackDeformerGeometry(MoveTemp(InRequest))
634   Возвращает true
637 Возвращает false
```

<a id="sym-58305"></a>

## __anone6d14d180511::SetValue

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 644 · function

```
bool __anone6d14d180511::SetValue(TMap<FOptimusValueIdentifier,FOptimusValueDescription> & InValueMap,const FOptimusValueIdentifier & InValueId,FName InTypeName,T const & InValue)
```

AST · строки 644–673

```
646 Объявляет — FOptimusDataTypeHandle WantedType = FOptimusDataTypeRegistry::Get().FindType(InTypeName);
648 Если (FOptimusValueDescription* Description = InValueMap.Find(InValueId))
650   Если (Description->DataType == WantedType)
652     Объявляет — TUniquePtr<FProperty> Property(WantedType->CreateProperty(nullptr, NAME_None));
653     Если (ensure(Property->GetSize() == sizeof(T)))
655       Объявляет — const uint8* ValueBytes = reinterpret_cast<const uint8*>(&InValue);
656       Объявляет — TArrayView<const uint8> ValueView(ValueBytes, sizeof(T));
657       Если (Description->ValueUsage == EOptimusValueUsage::GPU)
659         Вызывает WantedType->ConvertPropertyValueToShader(ValueView, Description->ShaderValue)
662       Если (Description->ValueUsage == EOptimusValueUsage::CPU)
664         Вызывает Description->Value.SetValue(Description->DataType, ValueView)
668     Возвращает true
672 Возвращает false
```

<a id="sym-58306"></a>

## __anone6d14d180511::SetVariableValue

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 676 · function

```
bool __anone6d14d180511::SetVariableValue(TMap<FOptimusValueIdentifier,FOptimusValueDescription> & InValueMap,FName InVariableName,FName InTypeName,T const & InValue)
```

Возвращает результат SetValue с аргументами InValueMap, {EOptimusValueType::Variable, InVariableName}, InTypeName, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 676–679

```
678 Возвращает SetValue(InValueMap, {EOptimusValueType::Variable, InVariableName}, InTypeName, InValue)
```

<a id="sym-58307"></a>

## UOptimusDeformerInstance::SetBoolVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 683 · function

```
bool UOptimusDeformerInstance::SetBoolVariable(FName InVariableName,bool InValue)
```

AST · строки 683–686

```
685 Возвращает SetVariableValue(ValueMap, InVariableName, FOptimusDataTypeRegistry::GetTypeName(*FBoolProperty::StaticClass()), InValue)
```

<a id="sym-58308"></a>

## UOptimusDeformerInstance::SetBoolArrayVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 688 · function

```
bool UOptimusDeformerInstance::SetBoolArrayVariable(FName InVariableName,const TArray<bool> & InValue)
```

AST · строки 688–691

```
690 Возвращает SetVariableValue(ValueMap, InVariableName, FOptimusDataTypeRegistry::GetArrayTypeName(*FBoolProperty::StaticClass()), InValue)
```

<a id="sym-58309"></a>

## UOptimusDeformerInstance::SetIntVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 693 · function

```
bool UOptimusDeformerInstance::SetIntVariable(FName InVariableName,int32 InValue)
```

AST · строки 693–696

```
695 Возвращает SetVariableValue<int32>(ValueMap, InVariableName, FOptimusDataTypeRegistry::GetTypeName(*FIntProperty::StaticClass()), InValue)
```

<a id="sym-58310"></a>

## UOptimusDeformerInstance::SetIntArrayVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 698 · function

```
bool UOptimusDeformerInstance::SetIntArrayVariable(FName InVariableName,const TArray<int32> & InValue)
```

AST · строки 698–701

```
700 Возвращает SetVariableValue<TArray<int32>>(ValueMap, InVariableName, FOptimusDataTypeRegistry::GetArrayTypeName(*FIntProperty::StaticClass()), InValue)
```

<a id="sym-58311"></a>

## UOptimusDeformerInstance::SetInt2Variable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 703 · function

```
bool UOptimusDeformerInstance::SetInt2Variable(FName InVariableName,const FIntPoint & InValue)
```

AST · строки 703–706

```
705 Возвращает SetVariableValue<FIntPoint>(ValueMap, InVariableName, FOptimusDataTypeRegistry::GetTypeName(TBaseStructure<FIntPoint>::Get()), InValue)
```

<a id="sym-58312"></a>

## UOptimusDeformerInstance::SetInt2ArrayVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 708 · function

```
bool UOptimusDeformerInstance::SetInt2ArrayVariable(FName InVariableName,const TArray<FIntPoint> & InValue)
```

AST · строки 708–711

```
710 Возвращает SetVariableValue<TArray<FIntPoint>>(ValueMap, InVariableName, FOptimusDataTypeRegistry::GetArrayTypeName(TBaseStructure<FIntPoint>::Get()), InValue)
```

<a id="sym-58313"></a>

## UOptimusDeformerInstance::SetInt3Variable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 713 · function

```
bool UOptimusDeformerInstance::SetInt3Variable(FName InVariableName,const FIntVector & InValue)
```

AST · строки 713–716

```
715 Возвращает SetVariableValue<FIntVector>(ValueMap, InVariableName, FOptimusDataTypeRegistry::GetTypeName(TBaseStructure<FIntVector>::Get()), InValue)
```

<a id="sym-58314"></a>

## UOptimusDeformerInstance::SetInt3ArrayVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 718 · function

```
bool UOptimusDeformerInstance::SetInt3ArrayVariable(FName InVariableName,const TArray<FIntVector> & InValue)
```

AST · строки 718–721

```
720 Возвращает SetVariableValue<TArray<FIntVector>>(ValueMap, InVariableName, FOptimusDataTypeRegistry::GetArrayTypeName(TBaseStructure<FIntVector>::Get()), InValue)
```

<a id="sym-58315"></a>

## UOptimusDeformerInstance::SetInt4Variable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 723 · function

```
bool UOptimusDeformerInstance::SetInt4Variable(FName InVariableName,const FIntVector4 & InValue)
```

AST · строки 723–726

```
725 Возвращает SetVariableValue<FIntVector4>(ValueMap, InVariableName, FOptimusDataTypeRegistry::GetTypeName(TBaseStructure<FIntVector4>::Get()), InValue)
```

<a id="sym-58316"></a>

## UOptimusDeformerInstance::SetInt4ArrayVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 728 · function

```
bool UOptimusDeformerInstance::SetInt4ArrayVariable(FName InVariableName,const TArray<FIntVector4> & InValue)
```

AST · строки 728–731

```
730 Возвращает SetVariableValue<TArray<FIntVector4>>(ValueMap, InVariableName, FOptimusDataTypeRegistry::GetArrayTypeName(TBaseStructure<FIntVector4>::Get()), InValue)
```

<a id="sym-58317"></a>

## UOptimusDeformerInstance::SetFloatVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 734 · function

```
bool UOptimusDeformerInstance::SetFloatVariable(FName InVariableName,double InValue)
```

AST · строки 734–743

```
736 Если (SetVariableValue<double>(ValueMap, InVariableName, FDoubleProperty::StaticClass()->GetFName(), InValue))
738   Возвращает true
742 Возвращает SetVariableValue<float>(ValueMap, InVariableName, FFloatProperty::StaticClass()->GetFName(), static_cast<float>(InValue))
```

<a id="sym-58318"></a>

## UOptimusDeformerInstance::SetFloatArrayVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 745 · function

```
bool UOptimusDeformerInstance::SetFloatArrayVariable(FName InVariableName,const TArray<double> & InValue)
```

AST · строки 745–748

```
747 Возвращает SetVariableValue<TArray<double>>(ValueMap, InVariableName, FOptimusDataTypeRegistry::GetArrayTypeName(FDoubleProperty::StaticClass()->GetFName()), InValue)
```

<a id="sym-58319"></a>

## UOptimusDeformerInstance::SetVector2Variable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 750 · function

```
bool UOptimusDeformerInstance::SetVector2Variable(FName InVariableName,const FVector2D & InValue)
```

AST · строки 750–753

```
752 Возвращает SetVariableValue<FVector2D>(ValueMap, InVariableName, FOptimusDataTypeRegistry::GetTypeName(TBaseStructure<FVector2D>::Get()), InValue)
```

<a id="sym-58320"></a>

## UOptimusDeformerInstance::SetVector2ArrayVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 755 · function

```
bool UOptimusDeformerInstance::SetVector2ArrayVariable(FName InVariableName,const TArray<FVector2D> & InValue)
```

AST · строки 755–758

```
757 Возвращает SetVariableValue<TArray<FVector2D>>(ValueMap, InVariableName, FOptimusDataTypeRegistry::GetArrayTypeName(TBaseStructure<FVector2D>::Get()), InValue)
```

<a id="sym-58321"></a>

## UOptimusDeformerInstance::SetVectorVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 760 · function

```
bool UOptimusDeformerInstance::SetVectorVariable(FName InVariableName,const FVector & InValue)
```

AST · строки 760–763

```
762 Возвращает SetVariableValue<FVector>(ValueMap, InVariableName, FOptimusDataTypeRegistry::GetTypeName(TBaseStructure<FVector>::Get()), InValue)
```

<a id="sym-58322"></a>

## UOptimusDeformerInstance::SetVectorArrayVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 765 · function

```
bool UOptimusDeformerInstance::SetVectorArrayVariable(FName InVariableName,const TArray<FVector> & InValue)
```

AST · строки 765–768

```
767 Возвращает SetVariableValue<TArray<FVector>>(ValueMap, InVariableName, FOptimusDataTypeRegistry::GetArrayTypeName(TBaseStructure<FVector>::Get()), InValue)
```

<a id="sym-58323"></a>

## UOptimusDeformerInstance::SetVector4Variable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 770 · function

```
bool UOptimusDeformerInstance::SetVector4Variable(FName InVariableName,const FVector4 & InValue)
```

AST · строки 770–773

```
772 Возвращает SetVariableValue<FVector4>(ValueMap, InVariableName, FOptimusDataTypeRegistry::GetTypeName(TBaseStructure<FVector4>::Get()), InValue)
```

<a id="sym-58324"></a>

## UOptimusDeformerInstance::SetVector4ArrayVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 775 · function

```
bool UOptimusDeformerInstance::SetVector4ArrayVariable(FName InVariableName,const TArray<FVector4> & InValue)
```

AST · строки 775–778

```
777 Возвращает SetVariableValue<TArray<FVector4>>(ValueMap, InVariableName, FOptimusDataTypeRegistry::GetArrayTypeName(TBaseStructure<FVector4>::Get()), InValue)
```

<a id="sym-58325"></a>

## UOptimusDeformerInstance::SetLinearColorVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 780 · function

```
bool UOptimusDeformerInstance::SetLinearColorVariable(FName InVariableName,const FLinearColor & InValue)
```

AST · строки 780–783

```
782 Возвращает SetVariableValue<FLinearColor>(ValueMap, InVariableName, FOptimusDataTypeRegistry::GetTypeName(TBaseStructure<FLinearColor>::Get()), InValue)
```

<a id="sym-58326"></a>

## UOptimusDeformerInstance::SetLinearColorArrayVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 785 · function

```
bool UOptimusDeformerInstance::SetLinearColorArrayVariable(FName InVariableName,const TArray<FLinearColor> & InValue)
```

AST · строки 785–788

```
787 Возвращает SetVariableValue<TArray<FLinearColor>>(ValueMap, InVariableName, FOptimusDataTypeRegistry::GetArrayTypeName(TBaseStructure<FLinearColor>::Get()), InValue)
```

<a id="sym-58327"></a>

## UOptimusDeformerInstance::SetQuatVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 790 · function

```
bool UOptimusDeformerInstance::SetQuatVariable(FName InVariableName,const FQuat & InValue)
```

AST · строки 790–793

```
792 Возвращает SetVariableValue<FQuat>(ValueMap, InVariableName, FOptimusDataTypeRegistry::GetTypeName(TBaseStructure<FQuat>::Get()), InValue)
```

<a id="sym-58328"></a>

## UOptimusDeformerInstance::SetQuatArrayVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 795 · function

```
bool UOptimusDeformerInstance::SetQuatArrayVariable(FName InVariableName,const TArray<FQuat> & InValue)
```

AST · строки 795–798

```
797 Возвращает SetVariableValue<TArray<FQuat>>(ValueMap, InVariableName, FOptimusDataTypeRegistry::GetArrayTypeName(TBaseStructure<FQuat>::Get()), InValue)
```

<a id="sym-58329"></a>

## UOptimusDeformerInstance::SetRotatorVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 800 · function

```
bool UOptimusDeformerInstance::SetRotatorVariable(FName InVariableName,const FRotator & InValue)
```

AST · строки 800–803

```
802 Возвращает SetVariableValue<FRotator>(ValueMap, InVariableName, FOptimusDataTypeRegistry::GetTypeName(TBaseStructure<FRotator>::Get()), InValue)
```

<a id="sym-58330"></a>

## UOptimusDeformerInstance::SetRotatorArrayVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 805 · function

```
bool UOptimusDeformerInstance::SetRotatorArrayVariable(FName InVariableName,const TArray<FRotator> & InValue)
```

AST · строки 805–808

```
807 Возвращает SetVariableValue<TArray<FRotator>>(ValueMap, InVariableName, FOptimusDataTypeRegistry::GetArrayTypeName(TBaseStructure<FRotator>::Get()), InValue)
```

<a id="sym-58331"></a>

## UOptimusDeformerInstance::SetTransformVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 810 · function

```
bool UOptimusDeformerInstance::SetTransformVariable(FName InVariableName,const FTransform & InValue)
```

AST · строки 810–813

```
812 Возвращает SetVariableValue<FTransform>(ValueMap, InVariableName, FOptimusDataTypeRegistry::GetTypeName(TBaseStructure<FTransform>::Get()), InValue)
```

<a id="sym-58332"></a>

## UOptimusDeformerInstance::SetTransformArrayVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 815 · function

```
bool UOptimusDeformerInstance::SetTransformArrayVariable(FName InVariableName,const TArray<FTransform> & InValue)
```

AST · строки 815–818

```
817 Возвращает SetVariableValue<TArray<FTransform>>(ValueMap, InVariableName, FOptimusDataTypeRegistry::GetArrayTypeName(TBaseStructure<FTransform>::Get()), InValue)
```

<a id="sym-58333"></a>

## UOptimusDeformerInstance::SetNameVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 820 · function

```
bool UOptimusDeformerInstance::SetNameVariable(FName InVariableName,const FName & InValue)
```

AST · строки 820–823

```
822 Возвращает SetVariableValue<FName>(ValueMap, InVariableName, FOptimusDataTypeRegistry::GetTypeName(*FNameProperty::StaticClass()), InValue)
```

<a id="sym-58334"></a>

## UOptimusDeformerInstance::SetNameArrayVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 825 · function

```
bool UOptimusDeformerInstance::SetNameArrayVariable(FName InVariableName,const TArray<FName> & InValue)
```

AST · строки 825–828

```
827 Возвращает SetVariableValue<TArray<FName>>(ValueMap, InVariableName, FOptimusDataTypeRegistry::GetArrayTypeName(*FNameProperty::StaticClass()), InValue)
```

<a id="sym-58335"></a>

## UOptimusDeformerInstance::EnqueueTriggerGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 831 · function

```
bool UOptimusDeformerInstance::EnqueueTriggerGraph(FName InTriggerGraphName)
```

AST · строки 831–844

```
833 Перебор — for(FOptimusDeformerInstanceExecInfo& ExecInfo: ComputeGraphExecInfos)
835   Если (ExecInfo.GraphType == EOptimusNodeGraphType::ExternalTrigger && ExecInfo.GraphName == InTriggerGraphName)
837     Объявляет — UE::TScopeLock<FCriticalSection> Lock(GraphsToRunOnNextTickLock);
838     Вызывает GraphsToRunOnNextTick.Add(ExecInfo.GraphName)
839     Возвращает true
843 Возвращает false
```

<a id="sym-58336"></a>

## UOptimusDeformerInstance::SetConstantValueDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusDeformerInstance.cpp, строка 847 · function

```
void UOptimusDeformerInstance::SetConstantValueDirect(TSoftObjectPtr<UObject> InSourceObject,FOptimusValueContainerStruct const & InValue)
```

AST · строки 847–867

```
850 Если (IOptimusValueProvider* ValueProvider = Cast<IOptimusValueProvider>(InSourceObject.LoadSynchronous()))
852   Если (FOptimusValueDescription* Description = ValueMap.Find(ValueProvider->GetValueIdentifier()))
854     Вызывает check(Description->DataType == ValueProvider->GetValueDataType())
856     Если (Description->ValueUsage == EOptimusValueUsage::CPU)
858       Записывает в Description->Value значение InValue
861     Если (Description->ValueUsage == EOptimusValueUsage::GPU)
863       Записывает в Description->ShaderValue значение InValue.GetShaderValue(ValueProvider->GetValueDataType())
```

<a id="sym-58337"></a>

## FOptimusExecutionDomain::AsExpression

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusExecutionDomain.cpp, строка 7 · function

```
FString FOptimusExecutionDomain::AsExpression() const
```

AST · строки 7–15

```
9 Если (Type==EOptimusExecutionDomainType::DomainName)
11   Возвращает Name.ToString()
14 Возвращает Expression
```

<a id="sym-58338"></a>

## FOptimusExecutionDomain::IsDefined

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusExecutionDomain.cpp, строка 17 · function

```
bool FOptimusExecutionDomain::IsDefined() const
```

AST · строки 17–25

```
19 Если (Type == EOptimusExecutionDomainType::DomainName)
21   Возвращает !Name.IsNone()
24 Возвращает !Expression.TrimStartAndEnd().IsEmpty()
```

<a id="sym-58339"></a>

## Optimus::Expression::FBuiltinFunctions::FBuiltinFunctions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusExpressionEvaluator.cpp, строка 18 · function

```
Optimus::Expression::FBuiltinFunctions::FBuiltinFunctions()
```

AST с фрагментами · строки 18–64

```
21 Вызывает CE_EXPR(clamp, 3, FMath::Clamp(V[0], V[1], V[2]))
23 Вызывает CE_EXPR(min, 2, FMath::Min(V[0], V[1]))
25 Вызывает CE_EXPR(max, 2, FMath::Max(V[0], V[1]))
28 Вызывает CE_EXPR(abs, 1, FMath::Abs(V[0]))
30 Вызывает CE_EXPR(round, 1, FMath::RoundToFloat(V[0]))
32 Вызывает CE_EXPR(ceil, 1, FMath::CeilToFloat(V[0]))
34 Вызывает CE_EXPR(floor, 1, FMath::FloorToFloat(V[0]))
37 Вызывает CE_EXPR(sin, 1, FMath::Sin(V[0]))
39 Вызывает CE_EXPR(cos, 1, FMath::Cos(V[0]))
41 Вызывает CE_EXPR(tan, 1, FMath::Tan(V[0]))
43 Вызывает CE_EXPR(asin, 1, FMath::Asin(V[0]))
45 Вызывает CE_EXPR(acos, 1, FMath::Acos(V[0]))
47 Вызывает CE_EXPR(atan, 1, FMath::Atan(V[0]))
50 Вызывает CE_EXPR(sqrt, 1, FMath::Sqrt(V[0]))
52 Вызывает CE_EXPR(isqrt, 1, FMath::InvSqrt(V[0]))
55 Вызывает CE_EXPR(log, 1, FMath::Loge(V[0]))
57 Вызывает CE_EXPR(exp, 1, FMath::Exp(V[0]))
60 Вызывает CE_EXPR(pi, 0, UE_PI)
63 Вызывает CE_EXPR(e, 0, UE_EULERS_NUMBER)
```

<a id="sym-58340"></a>

## Optimus::Expression::FBuiltinFunctions::FindByName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusExpressionEvaluator.cpp, строка 66 · function

```
int32 Optimus::Expression::FBuiltinFunctions::FindByName(const FName InName) const
```

AST · строки 66–73

```
68 Если (const int32* Index = FunctionNameIndex.Find(InName))
70   Возвращает *Index
72 Возвращает INDEX_NONE
```

<a id="sym-58341"></a>

## Optimus::Expression::FBuiltinFunctions::IsValidFunctionIndex

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusExpressionEvaluator.cpp, строка 75 · function

```
bool Optimus::Expression::FBuiltinFunctions::IsValidFunctionIndex(const int32 InIndex) const
```

Возвращает результат Functions.IsValidIndex с аргументами InIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает Functions.IsValidIndex(InIndex)
```

<a id="sym-58342"></a>

## Optimus::Expression::FBuiltinFunctions::GetInfoByIndex

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusExpressionEvaluator.cpp, строка 80 · function

```
const FEngine::FFunctionInfo & Optimus::Expression::FBuiltinFunctions::GetInfoByIndex(const int32 InIndex) const
```

Возвращает результат индексирования Functions значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Functions.

Границы Ctags · строки 80–83

```
82 Возвращает Functions[InIndex]
```

<a id="sym-58343"></a>

## Optimus::Expression::FExpressionObject::ToString

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusExpressionEvaluator.cpp, строка 93 · function

```
FString Optimus::Expression::FExpressionObject::ToString() const
```

AST · строки 93–127

```
95 Объявляет — TArray<FString> Items;
96 Перебор — for (const OpElement& Element: Expression)
98   Если (const EOperator* Op = Element.TryGet<EOperator>())
100     Выбор ветви — switch(*Op)
102       Ветка EOperator::Negate
102         Вызывает Items.Add(TEXT("Op[Negate]"))
102         Выходит из ближайшего цикла или switch — break;
103       Ветка EOperator::Add
103         Вызывает Items.Add(TEXT("Op[Add]"))
103         Выходит из ближайшего цикла или switch — break;
104       Ветка EOperator::Subtract
104         Вызывает Items.Add(TEXT("Op[Subtract]"))
104         Выходит из ближайшего цикла или switch — break;
105       Ветка EOperator::Multiply
105         Вызывает Items.Add(TEXT("Op[Multiply]"))
105         Выходит из ближайшего цикла или switch — break;
106       Ветка EOperator::Divide
106         Вызывает Items.Add(TEXT("Op[Divide]"))
106         Выходит из ближайшего цикла или switch — break;
107       Ветка EOperator::Modulo
107         Вызывает Items.Add(TEXT("Op[Modulo]"))
107         Выходит из ближайшего цикла или switch — break;
108       Ветка EOperator::Power
108         Вызывает Items.Add(TEXT("Op[Power]"))
108         Выходит из ближайшего цикла или switch — break;
109       Ветка EOperator::FloorDivide
109         Вызывает Items.Add(TEXT("Op[FloorDivide]"))
109         Выходит из ближайшего цикла или switch — break;
112   Иначе
112     Если (const FName* Constant = Element.TryGet<FName>())
114       Вызывает Items.Add(FString::Printf(TEXT("C[%s]"), *Constant->ToString()))
116     Иначе
116       Если (const FFunctionRef *FuncRef = Element.TryGet<FFunctionRef>())
118         Вызывает Items.Add(FString::Printf(TEXT("F[%d]"), FuncRef->Index))
120       Иначе
120         Если (const float *Value = Element.TryGet<float>())
122           Вызывает Items.Add(FString::Printf(TEXT("V[%g]"), *Value))
126 Возвращает FString::Join(Items, TEXT("\n"))
```

<a id="sym-58344"></a>

## Optimus::Expression::FExpressionObject::GetUsedConstants

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusExpressionEvaluator.cpp, строка 130 · function

```
TSet<FName> Optimus::Expression::FExpressionObject::GetUsedConstants() const
```

AST · строки 130–141

```
132 Объявляет — TSet<FName> UsedConstants;
133 Цикл — for (int32 Index = 0; Index < Expression.Num(); Index++)
135   Если (const FName* ConstantName = Expression[Index].TryGet<FName>())
137     Вызывает UsedConstants.Add(*ConstantName)
140 Возвращает UsedConstants
```

<a id="sym-58345"></a>

## Optimus::Expression::FExpressionObject::GetAsSingleConstant

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusExpressionEvaluator.cpp, строка 143 · function

```
TOptional<FName> Optimus::Expression::FExpressionObject::GetAsSingleConstant() const
```

AST · строки 143–154

```
145 Если (Expression.Num() == 1)
147   Если (const FName* ConstantName = Expression[0].TryGet<FName>())
149     Возвращает TOptional<FName>(*ConstantName)
153 Возвращает {}
```

<a id="sym-58346"></a>

## Optimus::Expression::FExpressionObject::Load

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusExpressionEvaluator.cpp, строка 157 · function

```
void Optimus::Expression::FExpressionObject::Load(FArchive & Ar)
```

AST · строки 157–204

```
159 Объявляет — int32 OperandCount = 0;
160 Операция — Ar << OperandCount
162 Вызывает Expression.Reset(OperandCount)
164 Цикл — for (int32 OperandIndex = 0; OperandIndex < OperandCount; OperandIndex++)
166   Объявляет — int32 OperandType = INDEX_NONE;
167   Операция — Ar << OperandType
168   Выбор ветви — switch(OperandType)
170     Ветка OpElement::IndexOfType<EOperator>()
172       Объявляет — int32 OperatorType = 0;
173       Операция — Ar << OperatorType
174       Вызывает Expression.Add(OpElement(TInPlaceType<EOperator>(), static_cast<EOperator>(OperatorType)))
176       Выходит из ближайшего цикла или switch — break;
177     Ветка OpElement::IndexOfType<FName>()
179       Объявляет — FName ConstantName;
180       Операция — Ar << ConstantName
181       Вызывает Expression.Add(OpElement(TInPlaceType<FName>(), ConstantName))
183       Выходит из ближайшего цикла или switch — break;
184     Ветка OpElement::IndexOfType<FFunctionRef>()
186       Объявляет — int32 FunctionIndex;
187       Операция — Ar << FunctionIndex
188       Вызывает Expression.Add(OpElement(TInPlaceType<FFunctionRef>(), FFunctionRef(FunctionIndex)))
190       Выходит из ближайшего цикла или switch — break;
191     Ветка OpElement::IndexOfType<float>()
193       Объявляет — float Value;
194       Операция — Ar << Value
195       Вызывает Expression.Add(OpElement(TInPlaceType<float>(), Value))
197       Выходит из ближайшего цикла или switch — break;
198     Ветка default
199       Вызывает UE_LOGF(LogOptimusCore, Error, "Invalid element type found in serialized expression")
200       Вызывает Ar.SetError()
201       Завершает вызов без значения
```

<a id="sym-58347"></a>

## Optimus::Expression::FExpressionObject::Save

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusExpressionEvaluator.cpp, строка 207 · function

```
void Optimus::Expression::FExpressionObject::Save(FArchive & Ar) const
```

AST · строки 207–248

```
209 Объявляет — int32 OperandCount = Expression.Num();
210 Операция — Ar << OperandCount
212 Перебор — for (const OpElement& Operand: Expression)
214   Объявляет — int32 OperandType = Operand.GetIndex();
215   Операция — Ar << OperandType
217   Выбор ветви — switch(OperandType)
219     Ветка OpElement::IndexOfType<EOperator>()
221       Объявляет — int32 OperatorType = static_cast<int32>(Operand.Get<EOperator>());
222       Операция — Ar << OperatorType
224       Выходит из ближайшего цикла или switch — break;
225     Ветка OpElement::IndexOfType<FName>()
227       Объявляет — FName ConstantName = Operand.Get<FName>();
228       Операция — Ar << ConstantName
230       Выходит из ближайшего цикла или switch — break;
231     Ветка OpElement::IndexOfType<FFunctionRef>()
233       Объявляет — int32 FunctionIndex = Operand.Get<FFunctionRef>().Index;
234       Операция — Ar << FunctionIndex
236       Выходит из ближайшего цикла или switch — break;
237     Ветка OpElement::IndexOfType<float>()
239       Объявляет — float Value = Operand.Get<float>();
240       Операция — Ar << Value
242       Выходит из ближайшего цикла или switch — break;
243     Ветка default
244       Вызывает checkNoEntry()
245       Завершает вызов без значения
```

<a id="sym-58348"></a>

## Optimus::Expression::IsASCIIDigit

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusExpressionEvaluator.cpp, строка 253 · function

```
bool Optimus::Expression::IsASCIIDigit(const TCHAR InCh)
```

AST · строки 253–256

```
255 Возвращает InCh >= '0' && InCh <= '9'
```

<a id="sym-58349"></a>

## Optimus::Expression::FEngine::TokenToString

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusExpressionEvaluator.cpp, строка 259 · function

```
FString Optimus::Expression::FEngine::TokenToString(const FToken & InToken)
```

AST · строки 259–300

```
263 Объявляет — const TCHAR* TypeStr = TEXT("<unknown>");
264 Объявляет — FString ValueStr;
266 Если (const EOperatorToken* TokenKind = InToken.TryGet<EOperatorToken>())
268   Записывает в TypeStr значение TEXT("Token")
269   Выбор ветви — switch(*TokenKind)
271     Ветка EOperatorToken::Negate
271       Записывает в ValueStr значение TEXT("<->")
271       Выходит из ближайшего цикла или switch — break;
272     Ветка EOperatorToken::Add
272       Записывает в ValueStr значение TEXT("+")
272       Выходит из ближайшего цикла или switch — break;
273     Ветка EOperatorToken::Subtract
273       Записывает в ValueStr значение TEXT("-")
273       Выходит из ближайшего цикла или switch — break;
274     Ветка EOperatorToken::Multiply
274       Записывает в ValueStr значение TEXT("*")
274       Выходит из ближайшего цикла или switch — break;
275     Ветка EOperatorToken::Divide
275       Записывает в ValueStr значение TEXT("/")
275       Выходит из ближайшего цикла или switch — break;
276     Ветка EOperatorToken::Modulo
276       Записывает в ValueStr значение TEXT("%")
276       Выходит из ближайшего цикла или switch — break;
277     Ветка EOperatorToken::Power
277       Записывает в ValueStr значение TEXT("**")
277       Выходит из ближайшего цикла или switch — break;
278     Ветка EOperatorToken::FloorDivide
278       Записывает в ValueStr значение TEXT("//")
278       Выходит из ближайшего цикла или switch — break;
279     Ветка EOperatorToken::ParenOpen
279       Записывает в ValueStr значение TEXT("(")
279       Выходит из ближайшего цикла или switch — break;
280     Ветка EOperatorToken::ParenClose
280       Записывает в ValueStr значение TEXT(")")
280       Выходит из ближайшего цикла или switch — break;
281     Ветка EOperatorToken::Comma
281       Записывает в ValueStr значение TEXT(",")
281       Выходит из ближайшего цикла или switch — break;
283     Ветка EOperatorToken::Max
284       Вызывает checkNoEntry()
285       Выходит из ближайшего цикла или switch — break;
288 Иначе
288   Если (const FName* Identifier = InToken.TryGet<FName>())
290     Записывает в TypeStr значение TEXT("Identifier")
291     Записывает в ValueStr значение Identifier->ToString()
293   Иначе
293     Если (const float* Value = InToken.TryGet<float>())
295       Записывает в TypeStr значение TEXT("Value")
296       Записывает в ValueStr значение FString::Printf(TEXT("%g"), *Value)
299 Возвращает FString::Printf(TEXT("%s[%s]"), TypeStr, *ValueStr)
```

<a id="sym-58350"></a>

## Optimus::Expression::FEngine::ParseFloat

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusExpressionEvaluator.cpp, строка 303 · function

```
FTokenParseResult Optimus::Expression::FEngine::ParseFloat(FStringView & InOutParseRange,FStringView InExpression)
```

AST · строки 303–484

```
311 Объявляет — constexpr int32 MaxPrecision = 11;
315 Объявляет — int32 DecimalPointPos = -1;
316 Объявляет — int32 MantissaLen = 0;
317 Объявляет — int32 SignificantDigitStart = -1;
318 Цикл — for (; MantissaLen < InOutParseRange.Len(); MantissaLen++)
320   Объявляет — const TCHAR Ch = InOutParseRange[MantissaLen];
321   Если (!IsASCIIDigit(Ch))
325     Если (Ch != '.' || DecimalPointPos >= 0)
327       Выходит из ближайшего цикла или switch — break;
329     Записывает в DecimalPointPos значение MantissaLen
331   Иначе
331     Если (Ch != '0' && SignificantDigitStart < 0)
333       Записывает в SignificantDigitStart значение MantissaLen
338 Объявляет — int32 LastPos = MantissaLen;
339 Объявляет — int32 SignificantDigitCount = SignificantDigitStart >= 0 ? MantissaLen - SignificantDigitStart : 0;
343 Если (DecimalPointPos < 0)
345   Записывает в DecimalPointPos значение MantissaLen
347 Иначе
349   Операция — MantissaLen--
353   Если (SignificantDigitStart < DecimalPointPos)
355     Операция — SignificantDigitCount--
359 Если (MantissaLen == 0)
362   Возвращает FTokenParseResult(TEXT("Invalid floating point value"), InOutParseRange.Left(1), InExpression.GetData())
368 Объявляет — int32 FractionExponent;
369 Если (SignificantDigitCount > MaxPrecision)
371   Записывает в FractionExponent значение DecimalPointPos - MaxPrecision
372   Записывает в SignificantDigitCount значение MaxPrecision
374 Иначе
376   Записывает в FractionExponent значение DecimalPointPos - MantissaLen
380 Объявляет — uint64 IntegerValue = 0;
381 Объявляет — const TCHAR *Digits = InOutParseRange.GetData() + SignificantDigitStart;
382 Цикл — for (int32 DigitIndex = 0; DigitIndex < SignificantDigitCount; DigitIndex++)
384   Объявляет — TCHAR Ch = *Digits++;
385   Если (Ch == '.')
387     Записывает в Ch значение *Digits++
389   Записывает в IntegerValue значение 10 * IntegerValue + (Ch - '0')
391 Объявляет — double Fraction = static_cast<double>(IntegerValue);
394 Объявляет — int32 Exponent = 0;
395 Объявляет — bool IsExponentNegative = false;
398 Если ((LastPos + 1) < InOutParseRange.Len() && (InOutParseRange[LastPos] == 'e' || InOutParseRange[LastPos] == 'E'))
401   Объявляет — int32 ExponentPos = LastPos + 1;
402   Если (InOutParseRange[ExponentPos] == '+')
404     Операция — ExponentPos++
406   Иначе
406     Если (InOutParseRange[ExponentPos] == '-')
408       Записывает в IsExponentNegative значение true
409       Операция — ExponentPos++
412   Объявляет — int32 DigitCount = 0;
413   Цикл с условием — while(ExponentPos < InOutParseRange.Len() && IsASCIIDigit(InOutParseRange[ExponentPos]))
416     Если (DigitCount < 2)
418       Записывает в Exponent значение Exponent * 10 + (InOutParseRange[ExponentPos] - '0')
420     Операция — ExponentPos++
421     Операция — DigitCount++
426   Если (DigitCount > 0)
428     Записывает в LastPos значение ExponentPos
433 Если (IsExponentNegative)
435   Записывает в Exponent значение FractionExponent - Exponent
437 Иначе
439   Записывает в Exponent значение FractionExponent + Exponent
443 Если (Exponent < 0)
445   Записывает в IsExponentNegative значение true
446   Записывает в Exponent значение -Exponent
448 Иначе
450   Записывает в IsExponentNegative значение false
453 Записывает в Exponent значение FMath::Min(Exponent, std::numeric_limits<float>::max_exponent10)
454 Объявляет — double DoubleExponent = 1.0;
456 Перебор — for(const double PowerOf2Exp: {1.0e1, 1.0e2, 1.0e4, 1.0e8, 1.0e16, 1.0e32})
458   Если (Exponent == 0)
460     Выходит из ближайшего цикла или switch — break;
462   Если (Exponent & 1)
464     Обновляет DoubleExponent операцией *= с PowerOf2Exp
466   Обновляет Exponent операцией >>= с 1
469 Если (IsExponentNegative)
471   Обновляет Fraction операцией /= с DoubleExponent
473 Иначе
475   Обновляет Fraction операцией *= с DoubleExponent
478 Объявляет — const FStringView TokenParseRange(InOutParseRange.Left(LastPos));
481 Записывает в InOutParseRange значение InOutParseRange.Mid(LastPos)
483 Возвращает FTokenParseResult(FToken(TInPlaceType<float>(), Fraction), TokenParseRange, InExpression.GetData())
```

<a id="sym-58351"></a>

## Optimus::Expression::FEngine::ParseIdentifier

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusExpressionEvaluator.cpp, строка 487 · function

```
FTokenParseResult Optimus::Expression::FEngine::ParseIdentifier(FStringView & InOutParseRange,FStringView InExpression)
```

AST · строки 487–548

```
493 Объявляет — bool bStopAtSingleQuote = false;
494 Объявляет — int32 ParseIndex = 0;
495 Если (InOutParseRange[0] == '\'')
497   Записывает в bStopAtSingleQuote значение true
498   Операция — ParseIndex++
499   Если (ParseIndex >= InOutParseRange.Len())
501     Возвращает FTokenParseResult(TEXT("Missing end quote for constant"), InOutParseRange, InExpression.GetData())
505 Иначе
505   Если (!FChar::IsAlpha(InOutParseRange[0]) && InOutParseRange[0] != '_')
507     Возвращает FTokenParseResult(TEXT("Unexpected character"), InOutParseRange.Left(1), InExpression.GetData())
510 Объявляет — const int32 ConstantStart = ParseIndex;
511 Объявляет — int32 ConstantEnd;
513 Операция — ParseIndex++
515 Если (bStopAtSingleQuote)
517   Цикл с условием — while(ParseIndex < InOutParseRange.Len() && InOutParseRange[ParseIndex] != '\'')
519     Операция — ParseIndex++
522   Если (ParseIndex == InOutParseRange.Len())
524     Возвращает FTokenParseResult(TEXT("Missing end quote for constant"), InOutParseRange, InExpression.GetData())
527   Записывает в ConstantEnd значение ParseIndex
528   Операция — ParseIndex++
530 Иначе
532   Цикл с условием — while(ParseIndex < InOutParseRange.Len() && (FChar::IsAlnum(InOutParseRange[ParseIndex]) || InOutParseRange[ParseIndex] == '_'))
535     Операция — ParseIndex++
538   Записывает в ConstantEnd значение ParseIndex
541 Объявляет — const FStringView Identifier(InOutParseRange.SubStr(ConstantStart, ConstantEnd - ConstantStart));
542 Объявляет — const FName Name(Identifier.Len(), Identifier.GetData());
544 Объявляет — const FStringView TokenParseRange(InOutParseRange.Left(ParseIndex));
545 Записывает в InOutParseRange значение InOutParseRange.Mid(ParseIndex)
547 Возвращает FTokenParseResult(FToken(TInPlaceType<FName>(), Name), TokenParseRange, InExpression.GetData())
```

<a id="sym-58352"></a>

## Optimus::Expression::FEngine::ParseToken

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusExpressionEvaluator.cpp, строка 551 · function

```
FTokenParseResult Optimus::Expression::FEngine::ParseToken(FStringView & InOutParseRange,FStringView InExpression)
```

AST · строки 551–604

```
556 Объявляет — auto TokenResult = [&InOutParseRange, Expression=InExpression.GetData()](EOperatorToken InTokenKind, int32 InTokenLength) { const FStringView TokenRange(InOutParseRange.Left(InTokenLength)); InOutParseRange = InOutParseRange.Mid(InTokenLength); return FTokenParseResult(FToken(TInPlaceType<EOperatorToken>(), InTokenKind), TokenRange, Expression); };
563 Выбор ветви — switch(InOutParseRange[0])
565   Ветка '+'
566     Возвращает TokenResult(EOperatorToken::Add, 1)
568   Ветка '-'
569     Возвращает TokenResult(EOperatorToken::Subtract, 1)
571   Ветка '*'
572     Если (InOutParseRange.Len() >= 2 && InOutParseRange[1] == '*')
574       Возвращает TokenResult(EOperatorToken::Power, 2)
576     Возвращает TokenResult(EOperatorToken::Multiply, 1)
578   Ветка '/'
579     Если (InOutParseRange.Len() >= 2 && InOutParseRange[1] == '/')
581       Возвращает TokenResult(EOperatorToken::FloorDivide, 2)
583     Возвращает TokenResult(EOperatorToken::Divide, 1)
585   Ветка '%'
586     Возвращает TokenResult(EOperatorToken::Modulo, 1)
588   Ветка '('
589     Возвращает TokenResult(EOperatorToken::ParenOpen, 1)
591   Ветка ')'
592     Возвращает TokenResult(EOperatorToken::ParenClose, 1)
594   Ветка ','
595     Возвращает TokenResult(EOperatorToken::Comma, 1)
597   Ветка default
598     Если (IsASCIIDigit(InOutParseRange[0]) || InOutParseRange[0] == '.')
600       Возвращает ParseFloat(InOutParseRange, InExpression)
602     Возвращает ParseIdentifier(InOutParseRange, InExpression)
```

<a id="sym-58353"></a>

## Optimus::Expression::FEngine::ParseToken::__anonf4647a720102

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusExpressionEvaluator.cpp, строка 557 · function

```
Optimus::Expression::FEngine::ParseToken::__anonf4647a720102(EOperatorToken InTokenKind, int32 InTokenLength)
```

Лямбда AST · строки 557–561

```
556 Захват лямбды — [&InOutParseRange, Expression=InExpression.GetData()]
558 Объявляет — const FStringView TokenRange(InOutParseRange.Left(InTokenLength));
559 Записывает в InOutParseRange значение InOutParseRange.Mid(InTokenLength)
560 Возвращает FTokenParseResult(FToken(TInPlaceType<EOperatorToken>(), InTokenKind), TokenRange, Expression)
```

<a id="sym-58354"></a>

## Optimus::Expression::FEngine::Parse

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusExpressionEvaluator.cpp, строка 607 · function

```
TVariant<FExpressionObject,FParseError> Optimus::Expression::FEngine::Parse(FStringView InExpression,TFunction<TOptional<float> (FName InConstantName)> InConstantEvaluator) const
```

AST · строки 607–861

```
612 Операция — enum class EAssociativity { None, Left, Right }
618 Операция — struct FOperatorTokenInfo { EOperatorToken OperatorToken; int32 Precedence; EAssociativity Associativity; TOptional<FExpressionObject::EOperator> Operator; }
626 Объявляет — auto GetOperatorTokenInfo = [](EOperatorToken InOpToken) { static const FOperatorTokenInfo OperatorTokenInfo[] = { { EOperatorToken::Negate, 5, EAssociativity::Right, FExpressionObject::EOperator::Negate}, { EOperatorToken::Add, 1, EAssociativity::Left, FExpressionObject::EOperator::Add}, { EOperatorToken::Subtract, 1, EAssociativity::Left, FExpressionObject::EOperator::Subtract}, { EOperatorToken::Multiply, 2, EAssociativity::Left, FExpressionObject::EOperator::Multiply}, { EOperatorToken::Divide, 2, EAssociativity::Left, FExpressionObject::EOperator::Divide}, { EOperatorToken::Modulo, 3, EAssociativity::Left, FExpressionObject::EOperator::Modulo}, { EOperatorToken::Power, 4, EAssociativity::Right, FExpressionObject::EOperator::Power}, { EOperatorToken::FloorDivide, 3, EAssociativity::Left, FExpressionObject::EOperator::FloorDivide}, { EOperatorToken::ParenOpen, 0, EAssociativity::None}, { EOperatorToken::ParenClose, 0, EAssociativity::None}, { EOperatorToken::Comma, 0, EAssociativity::None}, }; static_assert(sizeof(OperatorTokenInfo) / sizeof(FOperatorTokenInfo) == (int32)EOperatorToken::Max); checkSlow(OperatorTokenInfo[static_cast<int32>(InOpToken)].OperatorToken == InOpToken); return OperatorTokenInfo[static_cast<int32>(InOpToken)]; };
646 Объявляет — static TVariant<FExpressionObject, FParseError> EmptyResult{TInPlaceType<FExpressionObject>()};
648 Объявляет — TStringView ParseRange = InExpression.TrimStartAndEnd();
649 Если (ParseRange.IsEmpty())
651   Возвращает EmptyResult
656 Объявляет — TArray<FExpressionObject::OpElement, TInlineAllocator<64>> Expression;
657 Объявляет — TArray<FParseLocation, TInlineAllocator<64>> Locations;
658 Объявляет — TArray<TTuple<EOperatorToken, FParseLocation>, TInlineAllocator<32>> OperatorStack;
660 Операция — struct FFunctionCallInfo { int32 FunctionIndex = INDEX_NONE; int32 CountedCommas = 0; int32 OpeningOpStackSize = 0; int32 ExpressionSize = 0; FParseLocation Location{}; }
668 Объявляет — TArray<FFunctionCallInfo, TInlineAllocator<32>> FunctionStack;
670 Объявляет — auto ParseError = [](FString&& InError, FParseLocation InLocation) { return TVariant<FExpressionObject, FParseError>(TInPlaceType<FParseError>(), MoveTemp(InError), InLocation); };
674 Объявляет — auto PushOperatorTokenToExpression = [GetOperatorTokenInfo, &Expression, &Locations](TTuple<EOperatorToken, FParseLocation> InTokenAndLocation) { Expression.Push(FExpressionObject::OpElement(TInPlaceType<FExpressionObject::EOperator>(), *GetOperatorTokenInfo(InTokenAndLocation.Get<0>()).Operator)); Locations.Push(InTokenAndLocation.Get<1>()); };
682 Объявляет — TOptional<FToken> LastToken;
684 Тело цикла — do
686   Объявляет — FTokenParseResult ParseResult = ParseToken(ParseRange, InExpression);
688   Если (ParseResult.IsError())
690     Возвращает TVariant<FExpressionObject, FParseError>(TInPlaceType<FParseError>(), ParseResult.GetParseError())
693   Объявляет — const FToken& Token = ParseResult.GetToken();
697   Если (const FName* Identifier = Token.TryGet<FName>())
699     Если (LastToken.IsSet() && (LastToken->IsType<FName>() || LastToken->IsType<float>()))
702       Возвращает ParseError(TEXT("Expected an operator"), ParseResult.Location)
704     Вызывает Expression.Push(FExpressionObject::OpElement(TInPlaceType<FName>(), *Identifier))
705     Вызывает Locations.Push(ParseResult.Location)
707   Иначе
707     Если (const float* Value = Token.TryGet<float>())
709       Если (LastToken.IsSet() && (LastToken->IsType<FName>() || LastToken->IsType<float>()))
712         Возвращает ParseError(TEXT("Expected an operator"), ParseResult.Location)
714       Вызывает Expression.Push(FExpressionObject::OpElement(TInPlaceType<float>(), *Value))
715       Вызывает Locations.Push(ParseResult.Location)
717     Иначе
719       Объявляет — EOperatorToken Op = Token.Get<EOperatorToken>();
720       Объявляет — const FOperatorTokenInfo& TokenInfo = GetOperatorTokenInfo(Op);
723       Если (LastToken.IsSet())
725         Если (const EOperatorToken* LastOp = LastToken->TryGet<EOperatorToken>())
727           Объявляет — const FOperatorTokenInfo& LastTokenInfo = GetOperatorTokenInfo(*LastOp);
728           Если (TokenInfo.Operator.IsSet() && LastTokenInfo.Operator.IsSet())
730             Возвращает ParseError(TEXT("Expected an expression"), ParseResult.Location)
732           Если (*LastOp == EOperatorToken::ParenClose && Op == EOperatorToken::ParenOpen)
734             Возвращает ParseError(TEXT("Expected an operator"), ParseResult.Location)
736           Если (*LastOp == EOperatorToken::ParenOpen && Op == EOperatorToken::ParenClose && (FunctionStack.IsEmpty() || FunctionStack.Top().OpeningOpStackSize != OperatorStack.Num()))
739             Возвращает ParseError(TEXT("Empty Parentheses"), ParseResult.Location)
745       Если (Op == EOperatorToken::Subtract && (!LastToken.IsSet() || (LastToken->IsType<EOperatorToken>() && LastToken->Get<EOperatorToken>() != EOperatorToken::ParenClose)))
748         Записывает в Op значение EOperatorToken::Negate
749         Вызывает OperatorStack.Push({Op, ParseResult.Location})
751       Иначе
751         Если (Op == EOperatorToken::ParenOpen)
753           Вызывает OperatorStack.Push({Op, ParseResult.Location})
757           Если (!Expression.IsEmpty() && Expression.Top().IsType<FName>())
759             Объявляет — FName ConstantName = Expression.Top().Get<FName>();
760             Объявляет — const int32 FunctionIndex = GBuiltinFunctions.FindByName(ConstantName);
761             Если (FunctionIndex == INDEX_NONE)
763               Возвращает ParseError(FString::Printf(TEXT("Unknown function '%s'"), *ConstantName.ToString()), Locations.Top())
766             Вызывает Expression.Pop()
767             Объявляет — const FParseLocation LastLocation = Locations.Pop();
768             Вызывает FunctionStack.Push({FunctionIndex, 0, OperatorStack.Num(), Expression.Num(), LastLocation})
771         Иначе
771           Если (Op == EOperatorToken::ParenClose)
773             Цикл с условием — while(OperatorStack.IsEmpty() || OperatorStack.Last().Key != EOperatorToken::ParenOpen)
775               Если (OperatorStack.IsEmpty())
777                 Возвращает ParseError(TEXT("Mismatched parentheses"), ParseResult.Location)
779               Вызывает PushOperatorTokenToExpression(OperatorStack.Pop(EAllowShrinking::No))
782             Если (!FunctionStack.IsEmpty() && FunctionStack.Top().OpeningOpStackSize == OperatorStack.Num())
785               Объявляет — const FFunctionCallInfo CallInfo = FunctionStack.Pop();
786               Объявляет — const FFunctionInfo& FunctionInfo = GBuiltinFunctions.GetInfoByIndex(CallInfo.FunctionIndex);
787               Объявляет — const int32 ArgumentCount = CallInfo.CountedCommas + (CallInfo.ExpressionSize != Expression.Num());
789               Если (ArgumentCount != FunctionInfo.ArgumentCount)
791                 Возвращает ParseError(FString::Printf(TEXT("Invalid argument count. Expected %d, got %d"), FunctionInfo.ArgumentCount, ArgumentCount), CallInfo.Location.Join(ParseResult.Location))
795               Вызывает Expression.Push(FExpressionObject::OpElement(TInPlaceType<FExpressionObject::FFunctionRef>(), CallInfo.FunctionIndex))
796               Вызывает Locations.Push(ParseResult.Location)
800             Вызывает OperatorStack.Pop(EAllowShrinking::No)
802           Иначе
802             Если (Op == EOperatorToken::Comma)
804               Если (FunctionStack.IsEmpty() || FunctionStack.Top().OpeningOpStackSize != OperatorStack.Num())
806                 Возвращает ParseError(TEXT("Unexpected comma"), ParseResult.Location)
808               Операция — FunctionStack.Top().CountedCommas++
810             Иначе
810               Если (GetOperatorTokenInfo(Op).Associativity == EAssociativity::Left)
813                 Цикл с условием — while (!OperatorStack.IsEmpty() && GetOperatorTokenInfo(OperatorStack.Last().Get<0>()).Precedence >= TokenInfo.Precedence)
815                   Вызывает PushOperatorTokenToExpression(OperatorStack.Pop(EAllowShrinking::No))
817                 Вызывает OperatorStack.Push({Op, ParseResult.Location})
819               Иначе
819                 Если (GetOperatorTokenInfo(Op).Associativity == EAssociativity::Right)
822                   Цикл с условием — while (!OperatorStack.IsEmpty() && GetOperatorTokenInfo(OperatorStack.Last().Get<0>()).Precedence > TokenInfo.Precedence)
824                     Вызывает PushOperatorTokenToExpression(OperatorStack.Pop(EAllowShrinking::No))
826                   Вызывает OperatorStack.Push({Op, ParseResult.Location})
830   Записывает в LastToken значение Token
831   Записывает в ParseRange значение ParseRange.TrimStart()
684 Условие продолжения — (!ParseRange.IsEmpty())
834 Цикл с условием — while (!OperatorStack.IsEmpty())
836   Если (!GetOperatorTokenInfo(OperatorStack.Last().Get<0>()).Operator.IsSet())
838     Возвращает ParseError(TEXT("Mismatched parentheses"), OperatorStack.Last().Get<1>())
840   Вызывает PushOperatorTokenToExpression(OperatorStack.Pop(EAllowShrinking::No))
844 Если (InConstantEvaluator)
846   Цикл — for (int32 Index = 0; Index < Expression.Num(); Index++)
848     Если (const FName* ConstantName = Expression[Index].TryGet<FName>())
850       Если (!InConstantEvaluator(*ConstantName).IsSet())
852         Возвращает ParseError(*FString::Printf(TEXT("Unknown identifier '%s'"), *ConstantName->ToString()), Locations[Index])
858 Объявляет — FExpressionObject S;
859 Записывает в S.Expression значение Expression
860 Возвращает TVariant<FExpressionObject, FParseError>(TInPlaceType<FExpressionObject>(), S)
```

<a id="sym-58355"></a>

## Optimus::Expression::FEngine::Parse::__anonf4647a720202

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusExpressionEvaluator.cpp, строка 627 · function

```
Optimus::Expression::FEngine::Parse::__anonf4647a720202(EOperatorToken InOpToken)
```

Лямбда AST · строки 627–644

```
626 Захват лямбды — []
628 Объявляет — static const FOperatorTokenInfo OperatorTokenInfo[] = { { EOperatorToken::Negate, 5, EAssociativity::Right, FExpressionObject::EOperator::Negate}, { EOperatorToken::Add, 1, EAssociativity::Left, FExpressionObject::EOperator::Add}, { EOperatorToken::Subtract, 1, EAssociativity::Left, FExpressionObject::EOperator::Subtract}, { EOperatorToken::Multiply, 2, EAssociativity::Left, FExpressionObject::EOperator::Multiply}, { EOperatorToken::Divide, 2, EAssociativity::Left, FExpressionObject::EOperator::Divide}, { EOperatorToken::Modulo, 3, EAssociativity::Left, FExpressionObject::EOperator::Modulo}, { EOperatorToken::Power, 4, EAssociativity::Right, FExpressionObject::EOperator::Power}, { EOperatorToken::FloorDivide, 3, EAssociativity::Left, FExpressionObject::EOperator::FloorDivide}, { EOperatorToken::ParenOpen, 0, EAssociativity::None}, { EOperatorToken::ParenClose, 0, EAssociativity::None}, { EOperatorToken::Comma, 0, EAssociativity::None}, };
641 Операция — static_assert(sizeof(OperatorTokenInfo) / sizeof(FOperatorTokenInfo) == (int32)EOperatorToken::Max);
642 Вызывает checkSlow(OperatorTokenInfo[static_cast<int32>(InOpToken)].OperatorToken == InOpToken)
643 Возвращает OperatorTokenInfo[static_cast<int32>(InOpToken)]
```

<a id="sym-58356"></a>

## Optimus::Expression::FEngine::Parse::__anonf4647a720302

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusExpressionEvaluator.cpp, строка 671 · function

```
Optimus::Expression::FEngine::Parse::__anonf4647a720302(FString&& InError, FParseLocation InLocation)
```

Лямбда AST · строки 671–673

```
670 Захват лямбды — []
672 Возвращает TVariant<FExpressionObject, FParseError>(TInPlaceType<FParseError>(), MoveTemp(InError), InLocation)
```

<a id="sym-58357"></a>

## Optimus::Expression::FEngine::Parse::__anonf4647a720402

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusExpressionEvaluator.cpp, строка 675 · function

```
Optimus::Expression::FEngine::Parse::__anonf4647a720402(TTuple<EOperatorToken, FParseLocation> InTokenAndLocation)
```

Лямбда AST · строки 675–679

```
674 Захват лямбды — [GetOperatorTokenInfo, &Expression, &Locations]
676 Вызывает Expression.Push(FExpressionObject::OpElement(TInPlaceType<FExpressionObject::EOperator>(), *GetOperatorTokenInfo(InTokenAndLocation.Get<0>()).Operator))
678 Вызывает Locations.Push(InTokenAndLocation.Get<1>())
```

<a id="sym-58358"></a>

## Optimus::Expression::FEngine::Execute

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusExpressionEvaluator.cpp, строка 864 · function

```
float Optimus::Expression::FEngine::Execute(const FExpressionObject & InExpressionObject,TFunctionRef<TOptional<float> (FName InConstantName)> InConstantEvaluator) const
```

AST · строки 864–993

```
870 Если (InExpressionObject.Expression.IsEmpty())
872   Возвращает 0.0f
877 Объявляет — TArray<float, TInlineAllocator<32>> ValueStack;
879 Перебор — for (const FExpressionObject::OpElement& Token: InExpressionObject.Expression)
881   Если (const float* Value = Token.TryGet<float>())
883     Вызывает ValueStack.Push(*Value)
885   Иначе
885     Если (const FName* ConstantName = Token.TryGet<FName>())
887       Объявляет — TOptional<float> ConstantValue = InConstantEvaluator(*ConstantName);
888       Вызывает ValueStack.Push(ConstantValue.IsSet() ? ConstantValue.GetValue() : 0.0f)
890     Иначе
890       Если (const FExpressionObject::EOperator* Operator = Token.TryGet<FExpressionObject::EOperator>())
892         Выбор ветви — switch(*Operator)
894           Ветка FExpressionObject::EOperator::Negate
896             Записывает в ValueStack.Last() значение -ValueStack.Last()
898             Выходит из ближайшего цикла или switch — break;
900           Ветка FExpressionObject::EOperator::Add
902             Объявляет — const float V = ValueStack.Pop(EAllowShrinking::No);
903             Обновляет ValueStack.Last() операцией += с V
905             Выходит из ближайшего цикла или switch — break;
906           Ветка FExpressionObject::EOperator::Subtract
908             Объявляет — const float V = ValueStack.Pop(EAllowShrinking::No);
909             Обновляет ValueStack.Last() операцией -= с V
911             Выходит из ближайшего цикла или switch — break;
912           Ветка FExpressionObject::EOperator::Multiply
914             Объявляет — const float V = ValueStack.Pop(EAllowShrinking::No);
915             Обновляет ValueStack.Last() операцией *= с V
917             Выходит из ближайшего цикла или switch — break;
918           Ветка FExpressionObject::EOperator::Divide
920             Объявляет — const float V = ValueStack.Pop(EAllowShrinking::No);
921             Если (FMath::IsNearlyZero(V))
923               Записывает в ValueStack.Last() значение 0.0f
925             Иначе
927               Обновляет ValueStack.Last() операцией /= с V
930             Выходит из ближайшего цикла или switch — break;
931           Ветка FExpressionObject::EOperator::Modulo
933             Объявляет — const float V = ValueStack.Pop(EAllowShrinking::No);
934             Если (FMath::IsNearlyZero(V))
936               Записывает в ValueStack.Last() значение 0.0f
938             Иначе
940               Записывает в ValueStack.Last() значение FMath::Fmod(ValueStack.Last(), V)
943             Выходит из ближайшего цикла или switch — break;
944           Ветка FExpressionObject::EOperator::Power
946             Объявляет — const float V = ValueStack.Pop(EAllowShrinking::No);
947             Записывает в ValueStack.Last() значение FMath::Pow(ValueStack.Last(), V)
948             Если (!FMath::IsFinite(ValueStack.Last()))
950               Записывает в ValueStack.Last() значение 0.0f
953             Выходит из ближайшего цикла или switch — break;
954           Ветка FExpressionObject::EOperator::FloorDivide
956             Объявляет — const float V = ValueStack.Pop(EAllowShrinking::No);
957             Если (FMath::IsNearlyZero(V))
959               Записывает в ValueStack.Last() значение 0.0f
961             Иначе
963               Обновляет ValueStack.Last() операцией /= с V
965             Записывает в ValueStack.Last() значение FMath::Floor(ValueStack.Last())
967             Выходит из ближайшего цикла или switch — break;
970       Иначе
970         Если (const FExpressionObject::FFunctionRef* FuncRef = Token.TryGet<FExpressionObject::FFunctionRef>())
974           Если (!GBuiltinFunctions.IsValidFunctionIndex(FuncRef->Index))
976             Возвращает 0.0f
979           Объявляет — const FFunctionInfo& FunctionInfo = GBuiltinFunctions.GetInfoByIndex(FuncRef->Index);
980           Вызывает check(FunctionInfo.ArgumentCount <= ValueStack.Num())
982           Объявляет — TArrayView<float> ValueView(ValueStack.GetData() + ValueStack.Num() - FunctionInfo.ArgumentCount, FunctionInfo.ArgumentCount);
983           Объявляет — const float FuncValue = FunctionInfo.FunctionPtr(ValueView);
984           Цикл — for (int32 Index = 0; Index < FunctionInfo.ArgumentCount; Index++)
986             Вызывает ValueStack.Pop(EAllowShrinking::No)
988           Вызывает ValueStack.Push(FuncValue)
992 Возвращает ValueStack.Last()
```

<a id="sym-58359"></a>

## Optimus::Expression::FEngine::Evaluate

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusExpressionEvaluator.cpp, строка 996 · function

```
TOptional<float> Optimus::Expression::FEngine::Evaluate(FStringView InExpression,TFunctionRef<TOptional<float> (FName InConstantName)> InConstantEvaluator) const
```

AST · строки 996–1008

```
1001 Объявляет — TVariant<FExpressionObject, FParseError> Result = Parse(InExpression);
1002 Если (const FExpressionObject* ExpressionObject = Result.TryGet<FExpressionObject>())
1004   Возвращает Execute(*ExpressionObject, InConstantEvaluator)
1007 Возвращает {}
```

<a id="sym-58360"></a>

## Optimus::Expression::FEngine::Verify

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusExpressionEvaluator.cpp, строка 1011 · function

```
TOptional<FParseError> Optimus::Expression::FEngine::Verify(FStringView InExpression,TFunction<TOptional<float> (FName InConstantName)> InConstantEvaluator) const
```

AST · строки 1011–1022

```
1016 Объявляет — TVariant<FExpressionObject, FParseError> Result = Parse(InExpression, InConstantEvaluator);
1017 Если (const FParseError* Error = Result.TryGet<FParseError>())
1019   Возвращает *Error
1021 Возвращает {}
```

<a id="sym-58361"></a>

## UOptimusFunctionNodeGraph::UOptimusFunctionNodeGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusFunctionNodeGraph.cpp, строка 14 · function

```
UOptimusFunctionNodeGraph::UOptimusFunctionNodeGraph()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-58362"></a>

## UOptimusFunctionNodeGraph::PostLoad

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusFunctionNodeGraph.cpp, строка 18 · function

```
void UOptimusFunctionNodeGraph::PostLoad()
```

AST · строки 18–30

```
20 Вызывает Super::PostLoad()
22 Объявляет — FOptimusObjectVersion::Type ObjectVersion = static_cast<FOptimusObjectVersion::Type>(GetLinkerCustomVersion(FOptimusObjectVersion::GUID));
23 Если (ObjectVersion < FOptimusObjectVersion::FunctionGraphUseGuid)
25   Вызывает check(!Guid.IsValid())
26   Записывает в Guid значение GetGuidForGraphWithoutGuid(TSoftObjectPtr<UOptimusFunctionNodeGraph>(this))
29 Вызывает check(Guid.IsValid())
```

<a id="sym-58363"></a>

## UOptimusFunctionNodeGraph::GetNodeName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusFunctionNodeGraph.cpp, строка 32 · function

```
FString UOptimusFunctionNodeGraph::GetNodeName() const
```

Возвращает результат GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает GetName()
```

<a id="sym-58364"></a>

## UOptimusFunctionNodeGraph::Init

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusFunctionNodeGraph.cpp, строка 37 · function

```
void UOptimusFunctionNodeGraph::Init()
```

AST · строки 37–40

```
39 Записывает в Guid значение FGuid::NewGuid()
```

<a id="sym-58365"></a>

## UOptimusFunctionNodeGraph::GetGraphIdentifier

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusFunctionNodeGraph.cpp, строка 42 · function

```
FOptimusFunctionGraphIdentifier UOptimusFunctionNodeGraph::GetGraphIdentifier() const
```

AST · строки 42–52

```
44 Объявляет — FOptimusFunctionGraphIdentifier GraphIdentifier;
45 Записывает в GraphIdentifier.Asset значение GetTypedOuter<UOptimusDeformer>()
47 Вызывает check(Guid.IsValid())
49 Записывает в GraphIdentifier.Guid значение Guid
51 Возвращает GraphIdentifier
```

<a id="sym-58366"></a>

## UOptimusFunctionNodeGraph::GetAccessSpecifierOptions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusFunctionNodeGraph.cpp, строка 54 · function

```
TArray<FName> UOptimusFunctionNodeGraph::GetAccessSpecifierOptions() const
```

AST · строки 54–57

```
56 Возвращает {AccessSpecifierPublicName, AccessSpecifierPrivateName}
```

<a id="sym-58367"></a>

## UOptimusFunctionNodeGraph::GetHeaderWithGuid

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusFunctionNodeGraph.cpp, строка 59 · function

```
FOptimusFunctionNodeGraphHeaderWithGuid UOptimusFunctionNodeGraph::GetHeaderWithGuid() const
```

AST · строки 59–68

```
61 Объявляет — FOptimusFunctionNodeGraphHeaderWithGuid Header;
63 Записывает в Header.FunctionGraphGuid значение Guid
64 Записывает в Header.FunctionName значение GetFName()
65 Записывает в Header.Category значение Category
67 Возвращает Header
```

<a id="sym-58368"></a>

## UOptimusFunctionNodeGraph::GetGuid

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusFunctionNodeGraph.cpp, строка 70 · function

```
FGuid UOptimusFunctionNodeGraph::GetGuid() const
```

AST · строки 70–73

```
72 Возвращает Guid
```

<a id="sym-58369"></a>

## UOptimusFunctionNodeGraph::GetGuidForGraphWithoutGuid

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusFunctionNodeGraph.cpp, строка 75 · function

```
FGuid UOptimusFunctionNodeGraph::GetGuidForGraphWithoutGuid(TSoftObjectPtr<UOptimusFunctionNodeGraph> InGraph)
```

AST · строки 75–78

```
77 Возвращает FGuid::NewDeterministicGuid(InGraph.ToString())
```

<a id="sym-58370"></a>

## UOptimusFunctionNodeGraph::CanEditChange

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusFunctionNodeGraph.cpp, строка 84 · function

```
bool UOptimusFunctionNodeGraph::CanEditChange(const FProperty * InProperty) const
```

AST · строки 84–96

```
86 Если (InProperty == StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UOptimusNodeSubGraph, InputBindings)))
88   Возвращает false
90 Иначе
90   Если (InProperty == StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UOptimusNodeSubGraph, OutputBindings)))
92     Возвращает false
95 Возвращает true
```

<a id="sym-58371"></a>

## FOptimusGeometryReadbackProcessor::Get

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusGeometryReadbackProcessor.cpp, строка 18 · function

```
FOptimusGeometryReadbackProcessor & FOptimusGeometryReadbackProcessor::Get()
```

Границы Ctags · строки 18–22

```
20 Объявляет — static FOptimusGeometryReadbackProcessor Instance;
21 Возвращает Instance
```

<a id="sym-58372"></a>

## FOptimusGeometryReadbackProcessor::Add

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusGeometryReadbackProcessor.cpp, строка 24 · function

```
void FOptimusGeometryReadbackProcessor::Add(TSharedPtr<FGeometryReadback> InReadback)
```

AST · строки 24–27

```
26 Вызывает Get().GeometryReadbacks.Enqueue(InReadback)
```

<a id="sym-58373"></a>

## FOptimusGeometryReadbackProcessor::ProcessCompletedGeometryReadback_RenderThread

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusGeometryReadbackProcessor.cpp, строка 29 · function

```
void FOptimusGeometryReadbackProcessor::ProcessCompletedGeometryReadback_RenderThread()
```

AST · строки 29–91

```
33 Цикл с условием — while (!GeometryReadbacks.IsEmpty())
35   Объявляет — TSharedPtr<FGeometryReadback> Readback = *GeometryReadbacks.Peek();
38   Если ((Readback->Position.bShouldReadback && Readback->Position.ReadbackData.Num() == 0) || (Readback->Tangent.bShouldReadback && Readback->Tangent.ReadbackData.Num() == 0) || (Readback->Color.bShouldReadback && Readback->Color.ReadbackData.Num() == 0))
42     Выходит из ближайшего цикла или switch — break;
46   Вызывает GeometryReadbacks.Dequeue()
48   Объявляет — auto ReadbackGeometryToMeshDescription = [Readback]() { const int32 LODIndex = Readback->LodIndex; const TArray<uint8>& Positions = Readback->Position.ReadbackData; const TArray<uint8>& NormalsTangents = Readback->Tangent.ReadbackData; const TArray<uint8>& Colors = Readback->Color.ReadbackData; const int32 NumVertPositions = Positions.Num() / SizeOfVertPosition; const int32 NumVertNormalsTangents= NormalsTangents.Num() / SizeOfVertTangents; const int32 NumVertColors = Colors.Num() / SizeOfVertColor; int32 NumVertices = 0; // Make sure sizes of all buffers make sense if (ensure(NumVertPositions == NumVertNormalsTangents || NumVertPositions == 0 || NumVertNormalsTangents == 0) && ensure(NumVertNormalsTangents == NumVertColors || NumVertNormalsTangents == 0 || NumVertColors == 0) && ensure(NumVertPositions == NumVertColors || NumVertPositions == 0 || NumVertColors == 0)) { NumVertices = NumVertPositions != 0 ? NumVertPositions : NumVertNormalsTangents != 0 ? NumVertNormalsTangents : NumVertColors != 0 ? NumVertColors : 0; } // Readback has no valid data, if (!ensure(NumVertices != 0)) { return; } ProcessReadbackRequestingMeshDescription(Readback,NumVertices); ProcessReadbackRequestingVertexDataArray(Readback,NumVertices); };
82   Если (LastReadbackProcessingTask_RenderThread)
84     Записывает в LastReadbackProcessingTask_RenderThread значение FFunctionGraphTask::CreateAndDispatchWhenReady(ReadbackGeometryToMeshDescription, TStatId(), LastReadbackProcessingTask_RenderThread, ENamedThreads::AnyBackgroundThreadNormalTask)
86   Иначе
88     Записывает в LastReadbackProcessingTask_RenderThread значение FFunctionGraphTask::CreateAndDispatchWhenReady(ReadbackGeometryToMeshDescription, TStatId(), NULL, ENamedThreads::AnyBackgroundThreadNormalTask)
```

<a id="sym-58374"></a>

## FOptimusGeometryReadbackProcessor::ProcessCompletedGeometryReadback_RenderThread::__anond4a0a0880102

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusGeometryReadbackProcessor.cpp, строка 49 · function

```
FOptimusGeometryReadbackProcessor::ProcessCompletedGeometryReadback_RenderThread::__anond4a0a0880102()
```

Лямбда AST · строки 49–79

```
48 Захват лямбды — [Readback]
50 Объявляет — const int32 LODIndex = Readback->LodIndex;
51 Объявляет — const TArray<uint8>& Positions = Readback->Position.ReadbackData;
52 Объявляет — const TArray<uint8>& NormalsTangents = Readback->Tangent.ReadbackData;
53 Объявляет — const TArray<uint8>& Colors = Readback->Color.ReadbackData;
55 Объявляет — const int32 NumVertPositions = Positions.Num() / SizeOfVertPosition;
56 Объявляет — const int32 NumVertNormalsTangents= NormalsTangents.Num() / SizeOfVertTangents;
57 Объявляет — const int32 NumVertColors = Colors.Num() / SizeOfVertColor;
59 Объявляет — int32 NumVertices = 0;
61 Если (ensure(NumVertPositions == NumVertNormalsTangents || NumVertPositions == 0 || NumVertNormalsTangents == 0) && ensure(NumVertNormalsTangents == NumVertColors || NumVertNormalsTangents == 0 || NumVertColors == 0) && ensure(NumVertPositions == NumVertColors || NumVertPositions == 0 || NumVertColors == 0))
65   Записывает в NumVertices значение NumVertPositions != 0 ? NumVertPositions : NumVertNormalsTangents != 0 ? NumVertNormalsTangents : NumVertColors != 0 ? NumVertColors : 0
72 Если (!ensure(NumVertices != 0))
74   Завершает вызов без значения
77 Вызывает ProcessReadbackRequestingMeshDescription(Readback,NumVertices)
78 Вызывает ProcessReadbackRequestingVertexDataArray(Readback,NumVertices)
```

<a id="sym-58375"></a>

## FOptimusGeometryReadbackProcessor::ProcessReadbackRequestingMeshDescription

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusGeometryReadbackProcessor.cpp, строка 93 · function

```
void FOptimusGeometryReadbackProcessor::ProcessReadbackRequestingMeshDescription(const TSharedPtr<FGeometryReadback> & Readback,int32 NumVertices)
```

AST · строки 93–248

```
95 Объявляет — bool bNeedMeshDescription = false;
96 Перебор — for (TUniquePtr<FMeshDeformerGeometryReadbackRequest>& Request : Readback->GeometryReadbackRequests)
98   Если (Request->MeshDescriptionCallback_AnyThread.IsSet())
100     Записывает в bNeedMeshDescription значение true
104 Если (!bNeedMeshDescription)
106   Завершает вызов без значения
109 Объявляет — const int32 LODIndex = Readback->LodIndex;
110 Объявляет — const TArray<uint8>& Positions = Readback->Position.ReadbackData;
111 Объявляет — const TArray<uint8>& NormalsTangents = Readback->Tangent.ReadbackData;
112 Объявляет — const TArray<uint8>& Colors = Readback->Color.ReadbackData;
114 Объявляет — const USkeletalMesh* SkeletalMesh = Readback->SkeletalMesh.Get();
116 Если (!SkeletalMesh)
118   Завершает вызов без значения
121 Объявляет — FMeshDescription MeshDescription;
122 Вызывает SkeletalMesh->CloneMeshDescription(LODIndex, MeshDescription)
125 Вызывает MeshDescription.BuildVertexIndexers()
127 Объявляет — TMeshAttributesRef<FVertexID, FVector3f> PositionAttribute = MeshDescription.VertexAttributes().GetAttributesRef<FVector3f>(MeshAttribute::Vertex::Position);
129 Объявляет — TMeshAttributesRef<FVertexInstanceID, FVector3f> NormalAttribute = MeshDescription.VertexInstanceAttributes().GetAttributesRef<FVector3f>(MeshAttribute::VertexInstance::Normal);
131 Объявляет — TMeshAttributesRef<FVertexInstanceID, FVector3f> TangentAttribute = MeshDescription.VertexInstanceAttributes().GetAttributesRef<FVector3f>(MeshAttribute::VertexInstance::Tangent);
133 Объявляет — TMeshAttributesRef<FVertexInstanceID, float> BinormalSignAttribute = MeshDescription.VertexInstanceAttributes().GetAttributesRef<float>(MeshAttribute::VertexInstance::BinormalSign);
135 Объявляет — TMeshAttributesRef<FVertexID, FVector4f> ColorAttribute = MeshDescription.VertexAttributes().GetAttributesRef<FVector4f>(MeshAttribute::VertexInstance::Color);
138 Объявляет — FSkeletalMeshLODModel& LODModel = SkeletalMesh->GetImportedModel()->LODModels[LODIndex];
140 Ветка препроцессора — #if USE_MESH_TO_IMPORT_VERTEX_MAP
141   Объявляет — const TArray<int32>& RenderToImportedMap = LODModel.MeshToImportVertexMap;
142   Объявляет — uint32 MaxImportVertex = LODModel.MaxImportVertex;
143   Ветка препроцессора — #else
144     Объявляет — const TArray<uint32>& RenderToImportedMap = LODModel.GetRawPointIndices();
145     Объявляет — uint32 MaxImportVertex = 0;
146     Перебор — for (uint32 Raw : RenderToImportedMap)
148       Записывает в MaxImportVertex значение FMath::Max(MaxImportVertex, Raw)
152 Объявляет — TArray<std::atomic<int32>> ImportedVertWriteCount;
153 Вызывает ImportedVertWriteCount.SetNum(MaxImportVertex+1)
154 Перебор — for(std::atomic<int32>& Counter : ImportedVertWriteCount)
156   Записывает в Counter значение 0
160 Вызывает ParallelFor(NumVertices, [ &Readback, &MeshDescription, &PositionAttribute, &NormalAttribute, &TangentAttribute, &BinormalSignAttribute, &ColorAttribute, NumVertices, &RenderToImportedMap, &Positions, &NormalsTangents, &Colors, &ImportedVertWriteCount ](int32 RenderVertIndex) { // int32 ImportedVertexIndex = RenderToImportedMap[RenderVertIndex]; uint32 ImportedVertexIndex = RenderToImportedMap[RenderVertIndex]; const FVertexID ImportedVertexID(ImportedVertexIndex); // Only write to each imported vert once if (++ImportedVertWriteCount[ImportedVertexIndex] > 1) { return; } // Positions if (Positions.Num() > 0 && PositionAttribute.IsValid() && PositionAttribute.GetNumElements() == Positions.Num()) { const float* Ptr = reinterpret_cast<const float*>(Positions.GetData()); const float PositionX = Ptr[RenderVertIndex*3 + 0]; const float PositionY = Ptr[RenderVertIndex*3 + 1]; const float PositionZ = Ptr[RenderVertIndex*3 + 2]; PositionAttribute[ImportedVertexID] = FVector3f(PositionX,PositionY,PositionZ); } // Normals Tangents const TArrayView<const FVertexInstanceID> VertexInstances = MeshDescription.GetVertexVertexInstanceIDs(ImportedVertexID); if (NormalsTangents.Num() > 0) { const FPackedRGBA16N* Ptr = reinterpret_cast<const FPackedRGBA16N*>(NormalsTangents.GetData()); const FVector3f Tangent = Ptr[RenderVertIndex*2 + 0].ToFVector3f(); const FVector4f Normal = Ptr[RenderVertIndex*2 + 1].ToFVector4f(); for (const FVertexInstanceID VertexInstanceID : VertexInstances) { if (ensure(NormalAttribute.IsValid())) { NormalAttribute[VertexInstanceID] = FVector3f(Normal); } if (ensure(TangentAttribute.IsValid())) { TangentAttribute[VertexInstanceID] = Tangent; } if (BinormalSignAttribute.IsValid()) { BinormalSignAttribute[VertexInstanceID] = Normal.W; } } } // Colors if (Colors.Num() > 0 && ColorAttribute.IsValid()) { check(sizeof(FColor) == 4); const FColor* Ptr = reinterpret_cast<const FColor*>(Colors.GetData()); for (const FVertexInstanceID VertexInstanceID : VertexInstances) { ColorAttribute[VertexInstanceID] = FVector4f(Ptr[RenderVertIndex]); } } })
240 Перебор — for (TUniquePtr<FMeshDeformerGeometryReadbackRequest>& Request : Readback->GeometryReadbackRequests)
242   Если (Request->MeshDescriptionCallback_AnyThread.IsSet())
244     Вызывает Request->MeshDescriptionCallback_AnyThread(MeshDescription)
245     Записывает в Request->bMeshDescriptionHandled значение true
```

<a id="sym-58376"></a>

## FOptimusGeometryReadbackProcessor::ProcessReadbackRequestingMeshDescription::__anond4a0a0880202

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusGeometryReadbackProcessor.cpp, строка 176 · function

```
FOptimusGeometryReadbackProcessor::ProcessReadbackRequestingMeshDescription::__anond4a0a0880202(int32 RenderVertIndex)
```

Лямбда AST · строки 176–238

```
161 Захват лямбды — [ &Readback, &MeshDescription, &PositionAttribute, &NormalAttribute, &TangentAttribute, &BinormalSignAttribute, &ColorAttribute, NumVertices, &RenderToImportedMap, &Positions, &NormalsTangents, &Colors, &ImportedVertWriteCount ]
178 Объявляет — uint32 ImportedVertexIndex = RenderToImportedMap[RenderVertIndex];
179 Объявляет — const FVertexID ImportedVertexID(ImportedVertexIndex);
182 Если (++ImportedVertWriteCount[ImportedVertexIndex] > 1)
184   Завершает вызов без значения
188 Если (Positions.Num() > 0 && PositionAttribute.IsValid() && PositionAttribute.GetNumElements() == Positions.Num())
190   Объявляет — const float* Ptr = reinterpret_cast<const float*>(Positions.GetData());
192   Объявляет — const float PositionX = Ptr[RenderVertIndex*3 + 0];
193   Объявляет — const float PositionY = Ptr[RenderVertIndex*3 + 1];
194   Объявляет — const float PositionZ = Ptr[RenderVertIndex*3 + 2];
196   Записывает в PositionAttribute[ImportedVertexID] значение FVector3f(PositionX,PositionY,PositionZ)
200 Объявляет — const TArrayView<const FVertexInstanceID> VertexInstances = MeshDescription.GetVertexVertexInstanceIDs(ImportedVertexID);
201 Если (NormalsTangents.Num() > 0)
203   Объявляет — const FPackedRGBA16N* Ptr = reinterpret_cast<const FPackedRGBA16N*>(NormalsTangents.GetData());
204   Объявляет — const FVector3f Tangent = Ptr[RenderVertIndex*2 + 0].ToFVector3f();
205   Объявляет — const FVector4f Normal = Ptr[RenderVertIndex*2 + 1].ToFVector4f();
207   Перебор — for (const FVertexInstanceID VertexInstanceID : VertexInstances)
209     Если (ensure(NormalAttribute.IsValid()))
211       Записывает в NormalAttribute[VertexInstanceID] значение FVector3f(Normal)
214     Если (ensure(TangentAttribute.IsValid()))
216       Записывает в TangentAttribute[VertexInstanceID] значение Tangent
219     Если (BinormalSignAttribute.IsValid())
221       Записывает в BinormalSignAttribute[VertexInstanceID] значение Normal.W
227 Если (Colors.Num() > 0 && ColorAttribute.IsValid())
229   Вызывает check(sizeof(FColor) == 4)
231   Объявляет — const FColor* Ptr = reinterpret_cast<const FColor*>(Colors.GetData());
233   Перебор — for (const FVertexInstanceID VertexInstanceID : VertexInstances)
235     Записывает в ColorAttribute[VertexInstanceID] значение FVector4f(Ptr[RenderVertIndex])
```

<a id="sym-58377"></a>

## FOptimusGeometryReadbackProcessor::ProcessReadbackRequestingVertexDataArray

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusGeometryReadbackProcessor.cpp, строка 250 · function

```
void FOptimusGeometryReadbackProcessor::ProcessReadbackRequestingVertexDataArray(const TSharedPtr<FGeometryReadback> & Readback,int32 NumVertices)
```

AST · строки 250–339

```
252 Объявляет — bool bNeedVertDataArrays= false;
253 Перебор — for (TUniquePtr<FMeshDeformerGeometryReadbackRequest>& Request : Readback->GeometryReadbackRequests)
255   Если (Request->VertexDataArraysCallback_AnyThread.IsSet())
257     Записывает в bNeedVertDataArrays значение true
261 Если (!bNeedVertDataArrays)
263   Завершает вызов без значения
266 Объявляет — const TArray<uint8>& Positions = Readback->Position.ReadbackData;
267 Объявляет — const TArray<uint8>& NormalsTangents = Readback->Tangent.ReadbackData;
268 Объявляет — const TArray<uint8>& Colors = Readback->Color.ReadbackData;
270 Объявляет — const USkeletalMesh* SkeletalMesh = Readback->SkeletalMesh.Get();
272 Если (!SkeletalMesh)
274   Завершает вызов без значения
277 Объявляет — FMeshDeformerGeometryReadbackVertexDataArrays VertexDataArrays;
279 Записывает в VertexDataArrays.LODIndex значение Readback->LodIndex
280 Вызывает VertexDataArrays.Positions.SetNum(NumVertices)
281 Вызывает VertexDataArrays.Normals.SetNum(NumVertices)
282 Вызывает VertexDataArrays.Tangents.SetNum(NumVertices)
283 Вызывает VertexDataArrays.Colors.SetNum(NumVertices)
286 Вызывает ParallelFor(NumVertices, [ &Readback, NumVertices, &Positions, &NormalsTangents, &Colors, &VertexDataArrays ](int32 RenderVertIndex) { // Positions if (Positions.Num() > 0) { const float* Ptr = reinterpret_cast<const float*>(Positions.GetData()); const float PositionX = Ptr[RenderVertIndex*3 + 0]; const float PositionY = Ptr[RenderVertIndex*3 + 1]; const float PositionZ = Ptr[RenderVertIndex*3 + 2]; VertexDataArrays.Positions[RenderVertIndex] = FVector3f(PositionX,PositionY,PositionZ); } // Normals Tangents if (NormalsTangents.Num() > 0) { const FPackedRGBA16N* Ptr = reinterpret_cast<const FPackedRGBA16N*>(NormalsTangents.GetData()); const FVector3f Tangent = Ptr[RenderVertIndex*2 + 0].ToFVector3f(); const FVector4f Normal = Ptr[RenderVertIndex*2 + 1].ToFVector4f(); VertexDataArrays.Normals[RenderVertIndex] = Normal; VertexDataArrays.Tangents[RenderVertIndex] = Tangent; } // Colors if (Colors.Num() > 0) { check(sizeof(FColor) == 4); const FColor* Ptr = reinterpret_cast<const FColor*>(Colors.GetData()); VertexDataArrays.Colors[RenderVertIndex] = FVector4f(Ptr[RenderVertIndex]); } })
330 Перебор — for (TUniquePtr<FMeshDeformerGeometryReadbackRequest>& Request : Readback->GeometryReadbackRequests)
332   Если (Request->VertexDataArraysCallback_AnyThread.IsSet())
334     Вызывает Request->VertexDataArraysCallback_AnyThread(VertexDataArrays)
335     Записывает в Request->bVertexDataArraysHandled значение true
```

<a id="sym-58378"></a>

## FOptimusGeometryReadbackProcessor::ProcessReadbackRequestingVertexDataArray::__anond4a0a0880302

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusGeometryReadbackProcessor.cpp, строка 295 · function

```
FOptimusGeometryReadbackProcessor::ProcessReadbackRequestingVertexDataArray::__anond4a0a0880302(int32 RenderVertIndex)
```

Лямбда AST · строки 295–328

```
287 Захват лямбды — [ &Readback, NumVertices, &Positions, &NormalsTangents, &Colors, &VertexDataArrays ]
298 Если (Positions.Num() > 0)
300   Объявляет — const float* Ptr = reinterpret_cast<const float*>(Positions.GetData());
302   Объявляет — const float PositionX = Ptr[RenderVertIndex*3 + 0];
303   Объявляет — const float PositionY = Ptr[RenderVertIndex*3 + 1];
304   Объявляет — const float PositionZ = Ptr[RenderVertIndex*3 + 2];
306   Записывает в VertexDataArrays.Positions[RenderVertIndex] значение FVector3f(PositionX,PositionY,PositionZ)
310 Если (NormalsTangents.Num() > 0)
312   Объявляет — const FPackedRGBA16N* Ptr = reinterpret_cast<const FPackedRGBA16N*>(NormalsTangents.GetData());
313   Объявляет — const FVector3f Tangent = Ptr[RenderVertIndex*2 + 0].ToFVector3f();
314   Объявляет — const FVector4f Normal = Ptr[RenderVertIndex*2 + 1].ToFVector4f();
316   Записывает в VertexDataArrays.Normals[RenderVertIndex] значение Normal
317   Записывает в VertexDataArrays.Tangents[RenderVertIndex] значение Tangent
321 Если (Colors.Num() > 0)
323   Вызывает check(sizeof(FColor) == 4)
325   Объявляет — const FColor* Ptr = reinterpret_cast<const FColor*>(Colors.GetData());
326   Записывает в VertexDataArrays.Colors[RenderVertIndex] значение FVector4f(Ptr[RenderVertIndex])
```

<a id="sym-58379"></a>

## FOptimusGeometryReadbackProcessor::Get

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusGeometryReadbackProcessor.h, строка 35 · prototype

```
FOptimusGeometryReadbackProcessor & FOptimusGeometryReadbackProcessor::Get()
```

[Разбор связанной реализации](symbols-0059.md#sym-58371)

<a id="sym-58380"></a>

## FOptimusGeometryReadbackProcessor::Add

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusGeometryReadbackProcessor.h, строка 36 · prototype

```
void FOptimusGeometryReadbackProcessor::Add(TSharedPtr<FGeometryReadback>)
```

[Разбор связанной реализации](symbols-0059.md#sym-58372)

<a id="sym-58381"></a>

## FOptimusGeometryReadbackProcessor::ProcessCompletedGeometryReadback_RenderThread

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusGeometryReadbackProcessor.h, строка 37 · prototype

```
void FOptimusGeometryReadbackProcessor::ProcessCompletedGeometryReadback_RenderThread()
```

[Разбор связанной реализации](symbols-0059.md#sym-58373)

<a id="sym-58382"></a>

## FOptimusGeometryReadbackProcessor::ProcessReadbackRequestingMeshDescription

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusGeometryReadbackProcessor.h, строка 41 · prototype

```
void FOptimusGeometryReadbackProcessor::ProcessReadbackRequestingMeshDescription(const TSharedPtr<FGeometryReadback> & Readback,int32 NumVertices)
```

[Разбор связанной реализации](symbols-0059.md#sym-58375)

<a id="sym-58383"></a>

## FOptimusGeometryReadbackProcessor::ProcessReadbackRequestingVertexDataArray

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusGeometryReadbackProcessor.h, строка 42 · prototype

```
void FOptimusGeometryReadbackProcessor::ProcessReadbackRequestingVertexDataArray(const TSharedPtr<FGeometryReadback> & Readback,int32 NumVertices)
```

[Разбор связанной реализации](symbols-0059.md#sym-58377)

<a id="sym-58384"></a>

## Optimus::GetUniqueNameForScope

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusHelpers.cpp, строка 20 · function

```
FName Optimus::GetUniqueNameForScope(UObject * InScopeObj,FName InName)
```

AST · строки 20–30

```
24 Если (StaticFindObjectFast(UObject::StaticClass(), InScopeObj, InName) != nullptr)
26   Записывает в InName значение MakeUniqueObjectName(InScopeObj, UObject::StaticClass(), InName)
29 Возвращает InName
```

<a id="sym-58385"></a>

## Optimus::FUniqueNameGenerator::FUniqueNameGenerator

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusHelpers.cpp, строка 32 · function

```
Optimus::FUniqueNameGenerator::FUniqueNameGenerator(UObject * InScopeObject)
```

Выполняет присваивание ScopeObject из InScopeObject. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 32–35

```
34 Записывает в ScopeObject значение InScopeObject
```

<a id="sym-58386"></a>

## Optimus::FUniqueNameGenerator::GetUniqueName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusHelpers.cpp, строка 37 · function

```
FName Optimus::FUniqueNameGenerator::GetUniqueName(FName InName)
```

Границы Ctags · строки 37–54

```
39 Объявляет — FName Result = Optimus::GetUniqueNameForScope(ScopeObject, InName);
40 Записывает в Result значение GenerateUniqueNameFromExistingNames(Result, GeneratedName)
44 Если (!ensure(StaticFindObjectFast(UObject::StaticClass(), ScopeObject, Result) == nullptr))
46   Тело цикла — do
48     Вызывает Result.SetNumber( Result.GetNumber() + 1)
46   Условие продолжения — (StaticFindObjectFast(UObject::StaticClass(), ScopeObject, Result) != nullptr || GeneratedName.Contains(Result))
52 Вызывает GeneratedName.Add(Result)
53 Возвращает Result
```

<a id="sym-58387"></a>

## Optimus::GetSanitizedNameForHlsl

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusHelpers.cpp, строка 56 · function

```
FName Optimus::GetSanitizedNameForHlsl(FName InName)
```

AST · строки 56–80

```
58 Объявляет — FString Name = InName.ToString();
61 Вызывает Name.ReplaceInline(TEXT(" "), TEXT(""))
64 Цикл — for (int32 i = 0; i < Name.Len(); ++i)
66   Объявляет — TCHAR& C = Name[i];
68   Объявляет — const bool bGoodChar = FChar::IsAlpha(C) || // Any letter (upper and lowercase) anytime (C == '_') || // _ ((i > 0) && FChar::IsDigit(C));
73   Если (!bGoodChar)
75     Записывает в C значение '_'
79 Возвращает *Name
```

<a id="sym-58388"></a>

## Optimus::ConvertFTransformToFMatrix3x4

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusHelpers.cpp, строка 82 · function

```
const void Optimus::ConvertFTransformToFMatrix3x4(const FTransform & InTransform,FShaderValueContainerView OutShaderValue)
```

AST · строки 82–110

```
85 Если (ensure(OutShaderValue.ShaderValue.Num() == FShaderValueType::Get(EShaderFundamentalType::Float, 3, 4)->GetResourceElementSize()))
87   Объявляет — uint8* ShaderValuePtr = OutShaderValue.ShaderValue.GetData();
89   Объявляет — FMatrix3x4& ShaderMat = *((FMatrix3x4*)(ShaderValuePtr));
90   Объявляет — const FMatrix44f& Matrix = ConvertFTransformToFMatrix44f(InTransform);
92   Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS
93     Объявляет — VectorRegister4Float InRow0 = VectorLoadAligned(&(Matrix.M[0][0]));
94     Объявляет — VectorRegister4Float InRow1 = VectorLoadAligned(&(Matrix.M[1][0]));
95     Объявляет — VectorRegister4Float InRow2 = VectorLoadAligned(&(Matrix.M[2][0]));
96     Объявляет — VectorRegister4Float InRow3 = VectorLoadAligned(&(Matrix.M[3][0]));
98     Объявляет — VectorRegister4Float Temp0 = VectorShuffle(InRow0, InRow1, 0, 1, 0, 1);
99     Объявляет — VectorRegister4Float Temp1 = VectorShuffle(InRow2, InRow3, 0, 1, 0, 1);
100     Объявляет — VectorRegister4Float Temp2 = VectorShuffle(InRow0, InRow1, 2, 3, 2, 3);
101     Объявляет — VectorRegister4Float Temp3 = VectorShuffle(InRow2, InRow3, 2, 3, 2, 3);
103     Вызывает VectorStoreAligned(VectorShuffle(Temp0, Temp1, 0, 2, 0, 2), &(ShaderMat.M[0][0]))
104     Вызывает VectorStoreAligned(VectorShuffle(Temp0, Temp1, 1, 3, 1, 3), &(ShaderMat.M[1][0]))
105     Вызывает VectorStoreAligned(VectorShuffle(Temp2, Temp3, 0, 2, 0, 2), &(ShaderMat.M[2][0]))
106     Ветка препроцессора — #else
107       Вызывает Matrix.To3x4MatrixTranspose((float*)ShaderMat.M)
```

<a id="sym-58389"></a>

## Optimus::RenameObject

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusHelpers.cpp, строка 112 · function

```
bool Optimus::RenameObject(UObject * InObjectToRename,const TCHAR * InNewName,UObject * InNewOuter)
```

Возвращает результат InObjectToRename->Rename с аргументами InNewName, InNewOuter, REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional | REN_AllowPackageLinkerMismatch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает InObjectToRename->Rename(InNewName, InNewOuter, REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional | REN_AllowPackageLinkerMismatch)
```

<a id="sym-58390"></a>

## Optimus::RemoveObject

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusHelpers.cpp, строка 117 · function

```
void Optimus::RemoveObject(UObject * InObjectToRemove)
```

AST · строки 117–121

```
119 Вызывает InObjectToRemove->Rename(nullptr, GetTransientPackage(), REN_AllowPackageLinkerMismatch | REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
120 Вызывает InObjectToRemove->MarkAsGarbage()
```

<a id="sym-58391"></a>

## Optimus::GetClassObjectsInPackage

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusHelpers.cpp, строка 123 · function

```
TArray<UClass * > Optimus::GetClassObjectsInPackage(UPackage * InPackage)
```

AST · строки 123–138

```
125 Объявляет — TArray<UObject*> Objects;
126 Вызывает GetObjectsWithOuter(InPackage, Objects, EGetObjectsFlags::None)
128 Объявляет — TArray<UClass*> ClassObjects;
129 Перебор — for (UObject* Object : Objects)
131   Если (UClass* Class = Cast<UClass>(Object))
133     Вызывает ClassObjects.Add(Class)
137 Возвращает ClassObjects
```

<a id="sym-58392"></a>

## Optimus::GetTypeDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusHelpers.cpp, строка 140 · function

```
FText Optimus::GetTypeDisplayName(UScriptStruct * InStructType)
```

AST · строки 140–149

```
142 Ветка препроцессора — #if WITH_EDITOR
143   Объявляет — FText DisplayName = InStructType->GetDisplayNameText();
144   Ветка препроцессора — #else
145     Объявляет — FText DisplayName = FText::FromName(InStructType->GetFName());
148 Возвращает DisplayName
```

<a id="sym-58393"></a>

## Optimus::GetMemberPropertyShaderName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusHelpers.cpp, строка 151 · function

```
FName Optimus::GetMemberPropertyShaderName(UScriptStruct * InStruct,const FProperty * InMemberProperty)
```

AST · строки 151–171

```
153 Если (UUserDefinedStruct* UserDefinedStruct = Cast<UUserDefinedStruct>(InStruct))
156   Объявляет — FString ShaderMemberName = InStruct->GetAuthoredNameForField(InMemberProperty).Replace(TEXT(" "), TEXT(""));
158   Если (ensure(!ShaderMemberName.IsEmpty()))
161     Если (!FChar::IsAlpha(ShaderMemberName[0]) && !FChar::IsUnderscore(ShaderMemberName[0]))
163       Записывает в ShaderMemberName значение FString(TEXT("_")) + ShaderMemberName
167   Возвращает *ShaderMemberName
170 Возвращает InMemberProperty->GetFName()
```

<a id="sym-58394"></a>

## Optimus::Private::GetTypeNameForGuid

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusHelpers.cpp, строка 175 · function

```
FName Optimus::Private::GetTypeNameForGuid(const FGuid & Guid)
```

AST · строки 175–178

```
177 Возвращает FName(*FString::Printf(TEXT("FUserDefinedStruct_%s"), *Guid.ToString()))
```

<a id="sym-58395"></a>

## Optimus::GetTypeName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusHelpers.cpp, строка 181 · function

```
FName Optimus::GetTypeName(UScriptStruct * InStructType,bool bInShouldGetUniqueNameForUserDefinedStruct)
```

AST · строки 181–192

```
183 Если (UUserDefinedStruct* UserDefinedStruct = Cast<UUserDefinedStruct>(InStructType))
185   Если (bInShouldGetUniqueNameForUserDefinedStruct)
187     Возвращает Optimus::Private::GetTypeNameForGuid(UserDefinedStruct->GetCustomGuid())
191 Возвращает FName(*InStructType->GetStructCPPName())
```

<a id="sym-58396"></a>

## Optimus::GetTypeName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusHelpers.cpp, строка 194 · function

```
FName Optimus::GetTypeName(const FAssetData & InStructAsset)
```

AST · строки 194–206

```
196 Вызывает check(InStructAsset.AssetClassPath == UUserDefinedStruct::StaticClass()->GetClassPathName())
198 Объявляет — FGuid Guid;
201 Объявляет — static const FName NAME_Guid = GET_MEMBER_NAME_CHECKED(UUserDefinedStruct, Guid);
203 Вызывает ensure(InStructAsset.GetTagValue(NAME_Guid, Guid))
205 Возвращает Optimus::Private::GetTypeNameForGuid(Guid)
```

<a id="sym-58397"></a>

## Optimus::ConvertObjectPathToShaderFilePath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusHelpers.cpp, строка 208 · function

```
void Optimus::ConvertObjectPathToShaderFilePath(FString & InOutPath)
```

AST · строки 208–215

```
212 Записывает в InOutPath значение FString::Printf(TEXT("/Engine/Generated/UObject%s.ush"), *InOutPath)
214 Вызывает InOutPath.ReplaceCharInline(TEXT(':'), TEXT('@'))
```

<a id="sym-58398"></a>

## Optimus::ConvertShaderFilePathToObjectPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusHelpers.cpp, строка 217 · function

```
bool Optimus::ConvertShaderFilePathToObjectPath(FString & InOutPath)
```

AST · строки 217–227

```
219 Если (!InOutPath.RemoveFromStart(TEXT("/Engine/Generated/UObject")))
221   Возвращает false
224 Вызывает InOutPath.ReplaceCharInline(TEXT('@'), TEXT(':'))
225 Вызывает InOutPath.RemoveFromEnd(TEXT(".ush"))
226 Возвращает true
```

<a id="sym-58399"></a>

## Optimus::GetCookedKernelSource

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusHelpers.cpp, строка 229 · function

```
FString Optimus::GetCookedKernelSource(const FString & InObjectPathName,const FString & InShaderSource,const FString & InKernelName,FIntVector InGroupSize,const TCHAR * InReadNumThreadsPerInvocationFunctionName,const TCHAR * InReadThreadIndexOffsetFunctionName,bool bInIsUnifiedDispatch)
```

AST · строки 229–315

```
241 Объявляет — FString Source = InShaderSource;
243 Ветка препроцессора — #if PLATFORM_WINDOWS
245   Вызывает Source.ReplaceInline(TEXT("\r"), TEXT(""))
248 Объявляет — FString ShaderPathName = InObjectPathName;
249 Вызывает Optimus::ConvertObjectPathToShaderFilePath(ShaderPathName)
251 Объявляет — const bool bHasKernelKeyword = Source.Contains(TEXT("KERNEL"), ESearchCase::CaseSensitive);
253 Объявляет — const FString ComputeShaderUtilsInclude = TEXT("#include \"/Engine/Private/ComputeShaderUtils.ush\"");
255 Объявляет — const FString KernelFunc = FString::Printf( TEXT("[numthreads(%d,%d,%d)]\nvoid %s(uint3 GroupId : SV_GroupID, uint GroupIndex : SV_GroupIndex)"), InGroupSize.X, InGroupSize.Y, InGroupSize.Z, *InKernelName);
259 Объявляет — const FString TheadIndexForInvocation = FString::Printf( TEXT("GetUnWrappedDispatchThreadId(GroupId, GroupIndex, %d)"), InGroupSize.X * InGroupSize.Y * InGroupSize.Z );
264 Объявляет — const FString ThreadIndexOffsetForKernel = FString::Printf(TEXT(""));
268 Объявляет — const FString IndexCheckAndApplyOffset= bInIsUnifiedDispatch ? FString::Printf( TEXT( "uint Index = %s;\n" ), *TheadIndexForInvocation ) : FString::Printf( TEXT( "uint IndexForInvocation = %s;\n" "if (IndexForInvocation >= %s::%s()) return;\n" "uint Index = IndexForInvocation + %s::%s();\n"), *TheadIndexForInvocation, GetKernelInternalNamespaceName(), InReadNumThreadsPerInvocationFunctionName, GetKernelInternalNamespaceName(), InReadThreadIndexOffsetFunctionName );
286 Если (bHasKernelKeyword)
288   Вызывает Source.ReplaceInline(TEXT("KERNEL"), TEXT("void __kernel_func(uint Index)"), ESearchCase::CaseSensitive)
290   Возвращает FString::Printf( TEXT( "#line 1 \"%s\"\n" "%s\n\n" "%s\n\n" "%s\n" "{\n" "%s\n" "__kernel_func(Index);\n" "}\n" ), *ShaderPathName, *Source, *ComputeShaderUtilsInclude,*KernelFunc, *IndexCheckAndApplyOffset)
302 Иначе
304   Возвращает FString::Printf( TEXT( "%s\n" "%s\n" "{\n" "%s\n" "#line 1 \"%s\"\n" "%s\n" "}\n" ), *ComputeShaderUtilsInclude,*KernelFunc, *IndexCheckAndApplyOffset, *ShaderPathName, *Source)
```

<a id="sym-58400"></a>

## Optimus::GetKernelInternalNamespaceName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusHelpers.cpp, строка 317 · function

```
const TCHAR * Optimus::GetKernelInternalNamespaceName()
```

AST · строки 317–321

```
319 Объявляет — static const TCHAR* KernelInternalNamespaceName = TEXT("KernelInternal");
320 Возвращает KernelInternalNamespaceName
```

<a id="sym-58401"></a>

## Optimus::ParseExecutionDomainExpression

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusHelpers.cpp, строка 324 · function

```
Optimus::Expression::FParseResult Optimus::ParseExecutionDomainExpression(const FString & InExpression,TWeakObjectPtr<const UOptimusComponentSource> InComponentSource)
```

AST · строки 324–346

```
329 Объявляет — TMap<FName, float> EngineConstants;
331 Перебор — for(FName ExecutionDomain: InComponentSource->GetExecutionDomains())
333   Вызывает EngineConstants.Add(ExecutionDomain, 0)
336 Объявляет — Expression::FEngine Engine;
337 Возвращает Engine.Parse(InExpression, [EngineConstants](FName InName)->TOptional<float> { if (const float* Value = EngineConstants.Find(InName)) { return *Value; }; return {}; })
```

<a id="sym-58402"></a>

## Optimus::ParseExecutionDomainExpression::__anone9079fc20102

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusHelpers.cpp, строка 338 · function

```
TOptional<float> Optimus::ParseExecutionDomainExpression::__anone9079fc20102(FName InName)
```

Лямбда AST · строки 338–345

```
337 Захват лямбды — [EngineConstants]
339 Если (const float* Value = EngineConstants.Find(InName))
341   Возвращает *Value
342 Операция — ;
344 Возвращает {}
```

<a id="sym-58403"></a>

## Optimus::IsExecutionDomainUnifiedDispatchOnly

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusHelpers.cpp, строка 348 · function

```
TVariant<bool,FText> Optimus::IsExecutionDomainUnifiedDispatchOnly(const FString & InExpression,TWeakObjectPtr<const UOptimusComponentSource> InComponentSource)
```

AST · строки 348–372

```
351 Объявляет — bool bUnifiedDispatchOnly = true;
353 Объявляет — using namespace Optimus::Expression;
354 Объявляет — FParseResult ParseResult = ParseExecutionDomainExpression(InExpression, InComponentSource);
355 Если (ParseResult.IsType<FParseError>())
357   Возвращает TVariant<bool, FText>(TInPlaceType<FText>(), FText::Format( LOCTEXT("ExecutionDomainParsingError", "Error while parsing Execution Domain: {0}"), FText::FromString(ParseResult.Get<FParseError>().Message)))
362 Объявляет — FExpressionObject ExpressionObject = ParseResult.Get<FExpressionObject>();
365 Если (TOptional<FName> FixedDomain = ExpressionObject.GetAsSingleConstant())
367   Записывает в bUnifiedDispatchOnly значение false
371 Возвращает TVariant<bool, FText>(TInPlaceType<bool>(), bUnifiedDispatchOnly)
```

<a id="sym-58404"></a>

## Optimus::EvaluateExecutionDomainExpressionParseResult

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusHelpers.cpp, строка 375 · function

```
bool Optimus::EvaluateExecutionDomainExpressionParseResult(const TVariant<Expression::FExpressionObject,Expression::FParseError> & InParseResult,TWeakObjectPtr<const UOptimusComponentSource> InComponentSource,TWeakObjectPtr<const UActorComponent> InWeakComponent,TArray<int32> & OutInvocationThreadCount)
```

AST · строки 375–463

```
382 Если (!InWeakComponent.IsValid() || !InComponentSource.IsValid())
384   Возвращает false
387 Объявляет — using namespace Expression;
388 Если (InParseResult.IsType<FParseError>())
390   Возвращает false
393 Объявляет — const UActorComponent* Component = InWeakComponent.Get();
394 Объявляет — int32 LodIndex = InComponentSource->GetLodIndex(Component);
395 Объявляет — int32 NumInvocations = InComponentSource->GetDefaultNumInvocations(Component, LodIndex);
400 Если (NumInvocations < 1)
402   Возвращает false
407 Если (TOptional<FName> FixedDomain = InParseResult.Get<FExpressionObject>().GetAsSingleConstant())
409   Вызывает InComponentSource->GetComponentElementCountsForExecutionDomain( *FixedDomain, Component, LodIndex, OutInvocationThreadCount)
415   Возвращает OutInvocationThreadCount.Num() > 0
419 Объявляет — TMap<FName, float> EngineConstants;
421 Перебор — for(FName ExecutionDomain: InComponentSource->GetExecutionDomains())
423   Объявляет — TArray<int32> ElementCounts;
424   Если (!InComponentSource->GetComponentElementCountsForExecutionDomain( ExecutionDomain, Component, LodIndex, ElementCounts))
430     Возвращает false
433   Если (!ensure(NumInvocations == ElementCounts.Num()))
436     Возвращает false
439   Объявляет — int32 TotalCount = 0;
440   Перебор — for (int32 Count : ElementCounts)
442     Обновляет TotalCount операцией += с Count
445   Вызывает EngineConstants.Add(ExecutionDomain, TotalCount)
448 Объявляет — FEngine Engine;
449 Объявляет — const int32 TotalElementCountForUnifiedDispatch = static_cast<int32>(Engine.Execute(InParseResult.Get<FExpressionObject>(), [&EngineConstants](FName InName)->TOptional<float> { if (const float* Value = EngineConstants.Find(InName)) { return *Value; }; return {}; }));
460 Вызывает OutInvocationThreadCount.Add(TotalElementCountForUnifiedDispatch)
462 Возвращает true
```

<a id="sym-58405"></a>

## Optimus::EvaluateExecutionDomainExpressionParseResult::__anone9079fc20202

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusHelpers.cpp, строка 451 · function

```
TOptional<float> Optimus::EvaluateExecutionDomainExpressionParseResult::__anone9079fc20202(FName InName)
```

Лямбда AST · строки 451–458

```
450 Захват лямбды — [&EngineConstants]
452 Если (const float* Value = EngineConstants.Find(InName))
454   Возвращает *Value
455 Операция — ;
457 Возвращает {}
```

<a id="sym-58406"></a>

## Optimus::FindMovedItemInNameArray

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusHelpers.cpp, строка 465 · function

```
bool Optimus::FindMovedItemInNameArray(const TArray<FName> & Old,const TArray<FName> & New,FName & OutSubjectName,FName & OutNextName)
```

AST с фрагментами · строки 465–512

```
467 Объявляет — FName NameToMove = NAME_None;
468 Объявляет — int32 DivergeIndex = INDEX_NONE;
470 Вызывает check(New.Num() == Old.Num())
472 Цикл — for (int32 Index = 0; Index < New.Num(); Index++)
474   Если (New[Index]!= Old[Index] && DivergeIndex == INDEX_NONE)
476     Записывает в DivergeIndex значение Index
477     Переходит к следующей итерации — continue;
480   Если (DivergeIndex != INDEX_NONE)
482     Если (New[DivergeIndex] == Old[Index])
484       Записывает в NameToMove значение Old[DivergeIndex]
486     Иначе
486       Если (ensure(New[Index] == Old[DivergeIndex]))
488         Записывает в NameToMove значение New[DivergeIndex]
490     Выходит из ближайшего цикла или switch — break;
494 Если (DivergeIndex != INDEX_NONE)
496   Записывает в OutSubjectName значение NameToMove
498   Объявляет — const int32 NameIndex = New.IndexOfByPredicate([NameToMove](const FName& InBinding) { return InBinding == NameToMove; });
503   Объявляет — const int32 NextNameIndex = NameIndex + 1;
504   Записывает в OutNextName значение New.IsValidIndex(NextNameIndex) ? FName(New[NextNameIndex]) : NAME_None
506   Возвращает true
509 Записывает в OutSubjectName значение NAME_None
510 Записывает в OutNextName значение NAME_None
511 Возвращает false
```

<a id="sym-58407"></a>

## Optimus::FindMovedItemInNameArray::__anone9079fc20302

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusHelpers.cpp, строка 499 · function

```
Optimus::FindMovedItemInNameArray::__anone9079fc20302(const FName& InBinding)
```

Лямбда AST · строки 499–501

```
498 Захват лямбды — [NameToMove]
500 Возвращает InBinding == NameToMove
```

<a id="sym-58408"></a>

## Optimus::GenerateUniqueNameFromExistingNames

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusHelpers.cpp, строка 514 · function

```
FName Optimus::GenerateUniqueNameFromExistingNames(FName InBaseName,const TArray<FName> & InExistingNames)
```

AST · строки 514–547

```
516 Объявляет — TMap<FName, int32> BaseNameToMaxNumber;
518 Перебор — for(const FName ExistingName : InExistingNames)
520   Объявляет — const int32 Number = ExistingName.GetNumber();
521   Объявляет — FName BaseName = ExistingName;
522   Вызывает BaseName.SetNumber(0)
524   Если (const int32* ExistingNumber = BaseNameToMaxNumber.Find(BaseName))
526     Записывает в BaseNameToMaxNumber[BaseName] значение FMath::Max(Number, *ExistingNumber)
528   Иначе
530     Записывает в BaseNameToMaxNumber.Add(BaseName) значение Number
534 Объявляет — FName NewName = InBaseName;
535 Объявляет — const int32 InputNumber = InBaseName.GetNumber();
536 Объявляет — FName InputBaseName = InBaseName;
537 Вызывает InputBaseName.SetNumber(0)
538 Если (const int32* ExistingNumber = BaseNameToMaxNumber.Find(InputBaseName))
540   Если (InputNumber <= *ExistingNumber)
542     Вызывает NewName.SetNumber(*ExistingNumber+1)
546 Возвращает NewName
```

<a id="sym-58409"></a>

## Optimus::MakeUniqueValueName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusHelpers.cpp, строка 549 · function

```
FString Optimus::MakeUniqueValueName(const FString & InValueName,int32 InUniqueIndex)
```

AST · строки 549–552

```
551 Возвращает InValueName + TEXT("_") + FString::FromInt(InUniqueIndex)
```

<a id="sym-58410"></a>

## Optimus::ExtractSourceValueName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusHelpers.cpp, строка 554 · function

```
FString Optimus::ExtractSourceValueName(const FString & InUniqueValueName)
```

AST · строки 554–564

```
556 Объявляет — int32 LastUnderscoreIndex;
557 Вызывает InUniqueValueName.FindLastChar(TEXT('_'), LastUnderscoreIndex)
558 Если (ensure(LastUnderscoreIndex != INDEX_NONE))
560   Возвращает InUniqueValueName.Left(LastUnderscoreIndex)
563 Возвращает InUniqueValueName
```

<a id="sym-58411"></a>

## Optimus::IsSkinWeightProfileAvailable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusHelpers.cpp, строка 566 · function

```
bool Optimus::IsSkinWeightProfileAvailable(const FSkeletalMeshLODRenderData & InLodRenderData,FName InSkinWeightProfile)
```

AST · строки 566–576

```
568 Если (InSkinWeightProfile.IsNone())
570   Возвращает true
573 Объявляет — const FSkinWeightProfileStack ProfileStack{InSkinWeightProfile};
574 Объявляет — FSkinWeightVertexBuffer* Buffer = InLodRenderData.SkinWeightProfilesData.GetOverrideBuffer(ProfileStack);
575 Возвращает Buffer != nullptr
```

<a id="sym-58412"></a>

## Optimus::RequestSkinWeightProfileForDeformer

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusHelpers.cpp, строка 578 · function

```
void Optimus::RequestSkinWeightProfileForDeformer(USkeletalMeshComponent * InSkeletalMeshComponent,FName InSkinWeightProfile,TOptional<int32> InLOD)
```

AST · строки 578–634

```
580 Если (!IsValid(InSkeletalMeshComponent))
582   Завершает вызов без значения
584 Объявляет — FSkeletalMeshObject* SkeletalMeshObject = InSkeletalMeshComponent->MeshObject;
585 Если (!SkeletalMeshObject)
587   Завершает вызов без значения
590 Объявляет — FSkeletalMeshRenderData const& SkeletalMeshRenderData = SkeletalMeshObject->GetSkeletalMeshRenderData();
592 Цикл — for (int32 LODIndex = 0; LODIndex < SkeletalMeshRenderData.NumInlinedLODs; LODIndex++)
594   Если (!InSkeletalMeshComponent->HasMeshDeformer(LODIndex))
596     Переходит к следующей итерации — continue;
599   Объявляет — FSkeletalMeshLODRenderData const& LodRenderData = SkeletalMeshRenderData.LODRenderData[LODIndex];
600   Если (!LodRenderData.SkinWeightProfilesData.ContainsProfile(InSkinWeightProfile))
602     Переходит к следующей итерации — continue;
605   Объявляет — bool bShouldRequest = false;
606   Если (InLOD)
608     Если (*InLOD == LODIndex)
610       Записывает в bShouldRequest значение true
613   Иначе
615     Записывает в bShouldRequest значение true
618   Если (!bShouldRequest)
620     Переходит к следующей итерации — continue;
623   Если (!IsSkinWeightProfileAvailable(LodRenderData, InSkinWeightProfile))
625     Объявляет — const FSkinWeightProfileStack ProfileStack{InSkinWeightProfile};
627     Если (FSkinWeightProfileManager* Manager = FSkinWeightProfileManager::Get(InSkeletalMeshComponent->GetWorld()))
629       Объявляет — FRequestFinished DummyCallback = [](TWeakObjectPtr<USkeletalMesh> WeakMesh, FSkinWeightProfileStack ProfileStack){};
630       Вызывает Manager->RequestSkinWeightProfileStack(ProfileStack, InSkeletalMeshComponent->GetSkinnedAsset(), InSkeletalMeshComponent, DummyCallback, LODIndex)
```

<a id="sym-58413"></a>

## Optimus::RequestSkinWeightProfileForDeformer::__anone9079fc20402

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusHelpers.cpp, строка 629 · function

```
Optimus::RequestSkinWeightProfileForDeformer::__anone9079fc20402(TWeakObjectPtr<USkeletalMesh> WeakMesh, FSkinWeightProfileStack ProfileStack)
```

Лямбда AST · строки 629–629

```
629 Захват лямбды — []
629 Пустое тело функции.
```

<a id="sym-58414"></a>

## UOptimusNode::UOptimusNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 43 · function

```
UOptimusNode::UOptimusNode()
```

AST · строки 43–46

```
44 Пустое тело функции.
```

<a id="sym-58415"></a>

## UOptimusNode::~UOptimusNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 48 · function

```
UOptimusNode::~UOptimusNode()
```

AST · строки 48–51

```
49 Пустое тело функции.
```

<a id="sym-58416"></a>

## UOptimusNode::GetNodeName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 54 · function

```
FName UOptimusNode::GetNodeName() const
```

AST · строки 54–57

```
56 Возвращает GetClass()->GetFName()
```

<a id="sym-58417"></a>

## UOptimusNode::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 60 · function

```
FText UOptimusNode::GetDisplayName() const
```

AST · строки 60–77

```
62 Если (DisplayName.IsEmpty())
64   Объявляет — FString Name = GetNodeName().ToString();
65   Объявляет — FString PackageName, NodeName;
67   Если (!Name.Split("_", &PackageName, &NodeName))
69     Записывает в NodeName значение Name
73   Возвращает FText::FromString(FName::NameToDisplayString(NodeName, false))
76 Возвращает DisplayName
```

<a id="sym-58418"></a>

## UOptimusNode::SetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 80 · function

```
bool UOptimusNode::SetDisplayName(FText InDisplayName)
```

AST · строки 80–92

```
82 Если (DisplayName.EqualTo(InDisplayName))
84   Возвращает false
87 Записывает в DisplayName значение InDisplayName
89 Вызывает Notify(EOptimusGraphNotifyType::NodeDisplayNameChanged)
91 Возвращает true
```

<a id="sym-58419"></a>

## UOptimusNode::GetTooltipText

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 94 · function

```
FText UOptimusNode::GetTooltipText() const
```

AST · строки 94–97

```
96 Возвращает {}
```

<a id="sym-58420"></a>

## UOptimusNode::SetGraphPosition

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 100 · function

```
bool UOptimusNode::SetGraphPosition(const FVector2D & InPosition)
```

AST · строки 100–103

```
102 Возвращает GetActionStack()->RunAction<FOptimusNodeAction_MoveNode>(this, InPosition)
```

<a id="sym-58421"></a>

## UOptimusNode::SetGraphPositionDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 106 · function

```
bool UOptimusNode::SetGraphPositionDirect(const FVector2D & InPosition)
```

AST · строки 106–121

```
110 Если (InPosition.ContainsNaN() || InPosition.Equals(GraphPosition))
112   Возвращает false
115 Записывает в GraphPosition значение InPosition
118 Вызывает Notify(EOptimusGraphNotifyType::NodePositionChanged)
120 Возвращает true
```

<a id="sym-58422"></a>

## UOptimusNode::GetNodePath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 124 · function

```
FString UOptimusNode::GetNodePath() const
```

AST · строки 124–134

```
126 Объявляет — UOptimusNodeGraph* Graph = GetOwningGraph();
127 Объявляет — FString GraphPath(TEXT("<Unknown>"));
128 Если (Graph)
130   Записывает в GraphPath значение Graph->GetCollectionPath()
133 Возвращает UOptimusNodeGraph::ConstructPath(GraphPath, GetName(), {})
```

<a id="sym-58423"></a>

## UOptimusNode::GetOwningGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 137 · function

```
UOptimusNodeGraph * UOptimusNode::GetOwningGraph() const
```

AST · строки 137–140

```
139 Возвращает Cast<UOptimusNodeGraph>(GetOuter())
```

<a id="sym-58424"></a>

## UOptimusNode::GetPinByName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 142 · function

```
UOptimusNodePin * UOptimusNode::GetPinByName(const FName & PinName) const
```

AST · строки 142–152

```
144 Перебор — for (UOptimusNodePin* Pin : Pins)
146   Если (Pin->GetName() == PinName)
148     Возвращает Pin
151 Возвращает nullptr
```

<a id="sym-58425"></a>

## UOptimusNode::GetPinsByDirection

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 154 · function

```
TArray<UOptimusNodePin * > UOptimusNode::GetPinsByDirection(EOptimusNodePinDirection InDirection,bool bInRecursive) const
```

AST · строки 154–175

```
157 Объявляет — TArray<UOptimusNodePin*> Results;
159 Перебор — for (UOptimusNodePin* Pin : Pins)
161   Если (Pin->GetDirection() == InDirection)
163     Если (bInRecursive)
165       Вызывает Results.Append(Pin->GetSubPinsRecursively(true))
167     Иначе
169       Вызывает Results.Add(Pin)
174 Возвращает Results
```

<a id="sym-58426"></a>

## UOptimusNode::CanConnectPinToPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 177 · function

```
bool UOptimusNode::CanConnectPinToPin(const UOptimusNodePin & InThisNodesPin,const UOptimusNodePin & InOtherNodesPin,FString * OutReason) const
```

AST · строки 177–201

```
183 Если (!CanConnectPinToNode(&InOtherNodesPin, InThisNodesPin.GetDirection(), OutReason))
185   Возвращает false
189 Если (!ValidateConnection(InThisNodesPin, InOtherNodesPin, OutReason))
191   Возвращает false
195 Если (!InOtherNodesPin.GetOwningNode()->ValidateConnection(InOtherNodesPin, InThisNodesPin, OutReason))
197   Возвращает false
200 Возвращает true
```

<a id="sym-58427"></a>

## UOptimusNode::CanConnectPinToNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 204 · function

```
bool UOptimusNode::CanConnectPinToNode(const UOptimusNodePin * InOtherPin,EOptimusNodePinDirection InConnectionDirection,FString * OutReason) const
```

AST · строки 204–265

```
209 Если (!ensure(InOtherPin))
211   Если (OutReason)
213     Записывает в *OutReason значение TEXT("No pin given.")
215   Возвращает false
218 Если (InConnectionDirection == InOtherPin->GetDirection())
220   Если (OutReason)
222     Объявляет — const FString DirectionText = InConnectionDirection == EOptimusNodePinDirection::Input ? TEXT("input") : TEXT("output");
225     Записывает в *OutReason значение FString::Printf(TEXT("Can't connect an %s pin to a %s") , *DirectionText , *DirectionText)
229   Возвращает false
233 Если (this == InOtherPin->GetOwningNode())
235   Если (OutReason)
237     Записывает в *OutReason значение TEXT("Can't connect pins on the same node.")
239   Возвращает false
242 Если (this->GetOwningGraph() != InOtherPin->GetOwningNode()->GetOwningGraph())
244   Если (OutReason)
246     Записывает в *OutReason значение TEXT("Pins belong to nodes from two different graphs.")
248   Возвращает false
252 Объявляет — const UOptimusNode* OutputNode = InConnectionDirection == EOptimusNodePinDirection::Output ? this : InOtherPin->GetOwningNode();
253 Объявляет — const UOptimusNode* InputNode = InConnectionDirection == EOptimusNodePinDirection::Input ? this : InOtherPin->GetOwningNode();
255 Если (GetOwningGraph()->DoesLinkFormCycle(OutputNode, InputNode))
257   Если (OutReason)
259     Записывает в *OutReason значение TEXT("Connection results in a cycle.")
261   Возвращает false
264 Возвращает true
```

<a id="sym-58428"></a>

## UOptimusNode::SetDiagnosticLevel

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 268 · function

```
void UOptimusNode::SetDiagnosticLevel(EOptimusDiagnosticLevel InDiagnosticLevel)
```

AST · строки 268–275

```
270 Если (DiagnosticLevel != InDiagnosticLevel)
272   Записывает в DiagnosticLevel значение InDiagnosticLevel
273   Вызывает Notify(EOptimusGraphNotifyType::NodeDiagnosticLevelChanged)
```

<a id="sym-58429"></a>

## UOptimusNode::FindPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 278 · function

```
UOptimusNodePin * UOptimusNode::FindPin(const FStringView InPinPath) const
```

AST · строки 278–287

```
280 Объявляет — TArray<FName> PinPath = UOptimusNodePin::GetPinNamePathFromString(InPinPath);
281 Если (PinPath.IsEmpty())
283   Возвращает nullptr
286 Возвращает FindPinFromPath(PinPath)
```

<a id="sym-58430"></a>

## UOptimusNode::FindPinFromPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 290 · function

```
UOptimusNodePin * UOptimusNode::FindPinFromPath(const TArray<FName> & InPinPath) const
```

AST · строки 290–327

```
292 Объявляет — UOptimusNodePin* const* PinPtrPtr = CachedPinLookup.Find(InPinPath);
293 Если (PinPtrPtr)
295   Возвращает *PinPtrPtr
298 Объявляет — TArrayView<const TObjectPtr<UOptimusNodePin>> CurrentPins = MakeArrayView(Pins);
299 Объявляет — UOptimusNodePin* FoundPin = nullptr;
301 Перебор — for (FName PinName : InPinPath)
303   Если (CurrentPins.IsEmpty())
305     Записывает в FoundPin значение nullptr
306     Выходит из ближайшего цикла или switch — break;
309   Объявляет — TObjectPtr<UOptimusNodePin> const* FoundPinPtr = CurrentPins.FindByPredicate( [&PinName](const UOptimusNodePin* Pin) { return Pin->GetFName() == PinName; });
314   Если (FoundPinPtr == nullptr)
316     Записывает в FoundPin значение nullptr
317     Выходит из ближайшего цикла или switch — break;
320   Записывает в FoundPin значение *FoundPinPtr
321   Записывает в CurrentPins значение FoundPin->GetSubPins()
324 Вызывает CachedPinLookup.Add(InPinPath, FoundPin)
326 Возвращает FoundPin
```

<a id="sym-58431"></a>

## UOptimusNode::FindPinFromPath::__anon9eff0d950102

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 310 · function

```
UOptimusNode::FindPinFromPath::__anon9eff0d950102(const UOptimusNodePin* Pin)
```

Лямбда AST · строки 310–312

```
310 Захват лямбды — [&PinName]
311 Возвращает Pin->GetFName() == PinName
```

<a id="sym-58432"></a>

## UOptimusNode::FindPinFromProperty

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 330 · function

```
UOptimusNodePin * UOptimusNode::FindPinFromProperty(const FProperty * InRootProperty,const FProperty * InSubProperty) const
```

AST · строки 330–373

```
335 Объявляет — TArray<FName> PinPath;
338 Если (InRootProperty == InSubProperty || InSubProperty == nullptr)
340   Вызывает PinPath.Add(InRootProperty->GetFName())
342 Иначе
342   Если (const FStructProperty* StructProp = CastField<const FStructProperty>(InRootProperty))
344     Объявляет — const UStruct *Struct = StructProp->Struct;
347     Цикл с условием — while (ensure(InSubProperty))
349       Вызывает PinPath.Add(InSubProperty->GetFName())
351       Если (const UStruct *OwnerStruct = InSubProperty->GetOwnerStruct())
353         Если (ensure(OwnerStruct == Struct))
355           Вызывает PinPath.Add(InRootProperty->GetFName())
356           Выходит из ближайшего цикла или switch — break;
358         Иначе
360           Возвращает nullptr
363       Иначе
365         Записывает в InSubProperty значение InSubProperty->GetOwner<const FProperty>()
369     Вызывает Algo::Reverse(PinPath)
372 Возвращает FindPinFromPath(PinPath)
```

<a id="sym-58433"></a>

## UOptimusNode::GetAllNodeClasses

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 376 · function

```
TArray<UClass * > UOptimusNode::GetAllNodeClasses()
```

AST · строки 376–392

```
378 Объявляет — TArray<UClass*> NodeClasses;
380 Цикл — for (TObjectIterator<UClass> It; It; ++It)
382   Объявляет — UClass* Class = *It;
384   Если (!Class->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_Hidden) && Class->IsChildOf(StaticClass()) && Class->GetPackage() != GetTransientPackage())
388     Вызывает NodeClasses.Add(Class)
391 Возвращает NodeClasses
```

<a id="sym-58434"></a>

## UOptimusNode::GetAvailablePinNameStable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 394 · function

```
FName UOptimusNode::GetAvailablePinNameStable(const UObject * InNodeOrPin,FName InName)
```

AST · строки 394–414

```
396 Объявляет — TArray<const UOptimusNodePin*> PinsToCompare;
397 Если (const UOptimusNode* Node = Cast<const UOptimusNode>(InNodeOrPin))
399   Вызывает PinsToCompare.Append(Node->GetPins())
401 Иначе
401   Если (const UOptimusNodePin* Pin = Cast<const UOptimusNodePin>(InNodeOrPin))
403     Вызывает PinsToCompare.Append(Pin->GetSubPins())
406 Объявляет — TArray<FName> PinNames;
408 Перебор — for(const UOptimusNodePin* Pin : PinsToCompare)
410   Вызывает PinNames.Add(Pin->GetFName())
413 Возвращает Optimus::GenerateUniqueNameFromExistingNames(InName, PinNames)
```

<a id="sym-58435"></a>

## UOptimusNode::PostCreateNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 417 · function

```
void UOptimusNode::PostCreateNode()
```

AST · строки 417–430

```
419 Объявляет — TGuardValue<bool> NodeConstructionGuard(bConstructingNode, true);
420 Вызывает InitializeTransientData()
422 Вызывает CachedPinLookup.Empty()
424 Вызывает Pins.Empty()
426 Вызывает ConstructNode()
429 Вызывает InitializePinsDisplayName()
```

<a id="sym-58436"></a>

## UOptimusNode::PostDeserializeNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 432 · function

```
void UOptimusNode::PostDeserializeNode()
```

AST · строки 432–437

```
434 Объявляет — TGuardValue<bool> NodeConstructionGuard(bConstructingNode, true);
435 Вызывает InitializeTransientData()
436 Вызывает InitializePinsDisplayName()
```

<a id="sym-58437"></a>

## UOptimusNode::Serialize

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 440 · function

```
void UOptimusNode::Serialize(FArchive & Ar)
```

AST · строки 440–445

```
442 Вызывает Super::Serialize(Ar)
444 Вызывает Ar.UsingCustomVersion(FOptimusObjectVersion::GUID)
```

<a id="sym-58438"></a>

## UOptimusNode::PostLoad

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 448 · function

```
void UOptimusNode::PostLoad()
```

AST · строки 448–457

```
450 Вызывает Super::PostLoad()
453 Вызывает PostLoadNodeSpecificData()
456 Вызывает PostDeserializeNode()
```

<a id="sym-58439"></a>

## UOptimusNode::PostLoadNodeSpecificData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 459 · function

```
void UOptimusNode::PostLoadNodeSpecificData()
```

AST · строки 459–468

```
462 Вызывает SetFlags(RF_Transactional)
464 Перебор — for (UOptimusNodePin* Pin : Pins)
466   Вызывает Pin->ConditionalPostLoad()
```

<a id="sym-58440"></a>

## UOptimusNode::PostEditChangeProperty

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 471 · function

```
void UOptimusNode::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 471–483

```
473 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
475 Если (const UOptimusNodeGraph *Graph = GetOwningGraph())
477   Если (UOptimusDeformer* Deformer = Cast<UOptimusDeformer>(Graph->GetCollectionRoot()))
479     Вызывает Deformer->MarkModified()
```

<a id="sym-58441"></a>

## UOptimusNode::Notify

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 486 · function

```
void UOptimusNode::Notify(EOptimusGraphNotifyType InNotifyType)
```

AST · строки 486–497

```
488 Если (CanNotify())
490   Объявляет — UOptimusNodeGraph *Graph = Cast<UOptimusNodeGraph>(GetOuter());
492   Если (Graph)
494     Вызывает Graph->Notify(InNotifyType, this)
```

<a id="sym-58442"></a>

## UOptimusNode::ConstructNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 501 · function

```
void UOptimusNode::ConstructNode()
```

AST · строки 501–504

```
503 Вызывает CreatePinsFromStructLayout(GetClass(), nullptr)
```

<a id="sym-58443"></a>

## UOptimusNode::InitializeTransientData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 506 · function

```
void UOptimusNode::InitializeTransientData()
```

AST · строки 506–512

```
507 Пустое тело функции.
```

<a id="sym-58444"></a>

## UOptimusNode::ExportState

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 515 · function

```
void UOptimusNode::ExportState(FArchive & Ar) const
```

AST · строки 515–525

```
521 Объявляет — FObjectAndNameAsStringProxyArchive NodeProxyArchive( Ar, /* bInLoadIfFindFails=*/false);
524 Вызывает SerializeScriptProperties(NodeProxyArchive)
```

<a id="sym-58445"></a>

## UOptimusNode::ImportState

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 527 · function

```
void UOptimusNode::ImportState(FArchive & Ar)
```

AST · строки 527–536

```
532 Объявляет — FObjectAndNameAsStringProxyArchive NodeProxyArchive( Ar, /* bInLoadIfFindFails=*/false);
535 Вызывает SerializeScriptProperties(NodeProxyArchive)
```

<a id="sym-58446"></a>

## UOptimusNode::EnableDynamicPins

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 538 · function

```
void UOptimusNode::EnableDynamicPins()
```

Выполняет присваивание bDynamicPins из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 538–541

```
540 Записывает в bDynamicPins значение true
```

<a id="sym-58447"></a>

## UOptimusNode::AddPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 544 · function

```
UOptimusNodePin * UOptimusNode::AddPin(FName InName,EOptimusNodePinDirection InDirection,const FOptimusDataDomain & InDataDomain,FOptimusDataTypeRef InDataType,UOptimusNodePin * InBeforePin,UOptimusNodePin * InGroupingPin)
```

AST · строки 544–595

```
553 Если (!bDynamicPins)
555   Вызывает UE_LOGF(LogOptimusCore, Error, "Attempting to add a pin to a non-dynamic node: %ls", *GetNodePath())
556   Возвращает nullptr
559 Если (InBeforePin)
561   Если (InBeforePin->GetOwningNode() != this)
563     Вызывает UE_LOGF(LogOptimusCore, Error, "Attempting to place a pin before one that does not belong to this node: %ls", *InBeforePin->GetPinPath())
564     Возвращает nullptr
566   Если (InBeforePin->GetParentPin() != nullptr || (InBeforePin->GetParentPin() && !InBeforePin->GetParentPin()->IsGroupingPin()))
568     Вызывает UE_LOGF(LogOptimusCore, Error, "Attempting to place a pin before one that is not a top-level pin or inside a grouping pin: %ls", *InBeforePin->GetPinPath())
569     Возвращает nullptr
572 Если (InGroupingPin)
574   Если (InGroupingPin->GetOwningNode() != this)
576     Вызывает UE_LOGF(LogOptimusCore, Error, "Attempting to place a pin under a group pin that does not belong to this node: %ls", *InGroupingPin->GetPinPath())
577     Возвращает nullptr
580   Если (InBeforePin && !InGroupingPin->GetSubPins().Contains(InBeforePin))
582     Вызывает UE_LOGF(LogOptimusCore, Error, "Before pin is not a part of the given group: %ls", *InBeforePin->GetPinPath())
583     Возвращает nullptr
587 Объявляет — FOptimusNodeAction_AddPin *AddPinAction = new FOptimusNodeAction_AddPin( this, InName, InDirection, InDataDomain, InDataType, InBeforePin, InGroupingPin);
589 Если (!GetActionStack()->RunAction(AddPinAction))
591   Возвращает nullptr
594 Возвращает AddPinAction->GetPin(GetActionStack()->GetGraphCollectionRoot())
```

<a id="sym-58448"></a>

## UOptimusNode::AddPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 597 · function

```
UOptimusNodePin * UOptimusNode::AddPin(const FOptimusParameterBinding & InBinding,EOptimusNodePinDirection InDirection,UOptimusNodePin * InBeforePin)
```

Возвращает результат AddPin с аргументами InBinding.Name, InDirection, InBinding.DataDomain, InBinding.DataType, InBeforePin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 597–600

```
599 Возвращает AddPin(InBinding.Name, InDirection, InBinding.DataDomain, InBinding.DataType, InBeforePin)
```

<a id="sym-58449"></a>

## UOptimusNode::AddPinDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 602 · function

```
UOptimusNodePin * UOptimusNode::AddPinDirect(FName InName,EOptimusNodePinDirection InDirection,const FOptimusDataDomain & InDataDomain,FOptimusDataTypeRef InDataType,UOptimusNodePin * InBeforePin,UOptimusNodePin * InParentPin)
```

AST · строки 602–629

```
611 Объявляет — UObject* PinParent = InParentPin ? Cast<UObject>(InParentPin) : this;
612 Объявляет — UOptimusNodePin* Pin = NewObject<UOptimusNodePin>(PinParent, InName);
614 Вызывает Pin->InitializeWithData(InDirection, InDataDomain, InDataType)
617 Если (InDataDomain.IsSingleton() && EnumHasAnyFlags(InDataType->TypeFlags, EOptimusDataTypeFlags::ShowElements))
620   Если (const UScriptStruct* Struct = Cast<const UScriptStruct>(InDataType->TypeObject))
622     Вызывает CreatePinsFromStructLayout(Struct, Pin)
626 Вызывает InsertPinIntoHierarchy(Pin, InParentPin, InBeforePin)
628 Возвращает Pin
```

<a id="sym-58450"></a>

## UOptimusNode::AddPinDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 632 · function

```
UOptimusNodePin * UOptimusNode::AddPinDirect(const FOptimusParameterBinding & InBinding,EOptimusNodePinDirection InDirection,UOptimusNodePin * InBeforePin)
```

Возвращает результат AddPinDirect с аргументами InBinding.Name, InDirection, InBinding.DataDomain, InBinding.DataType, InBeforePin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 632–639

```
638 Возвращает AddPinDirect(InBinding.Name, InDirection, InBinding.DataDomain, InBinding.DataType, InBeforePin)
```

<a id="sym-58451"></a>

## UOptimusNode::AddGroupingPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 642 · function

```
UOptimusNodePin * UOptimusNode::AddGroupingPin(FName InName,EOptimusNodePinDirection InDirection,UOptimusNodePin * InBeforePin)
```

AST · строки 642–675

```
648 Если (!bDynamicPins)
650   Вызывает UE_LOGF(LogOptimusCore, Error, "Attempting to add a pin to a non-dynamic node: %ls", *GetNodePath())
651   Возвращает nullptr
654 Если (InBeforePin)
656   Если (InBeforePin->GetOwningNode() != this)
658     Вызывает UE_LOGF(LogOptimusCore, Error, "Attempting to place a pin before one that does not belong to this node: %ls", *InBeforePin->GetPinPath())
659     Возвращает nullptr
661   Если (InBeforePin->GetParentPin() != nullptr)
663     Вызывает UE_LOGF(LogOptimusCore, Error, "Attempting to place a pin before one that is not a top-level pin: %ls", *InBeforePin->GetPinPath())
664     Возвращает nullptr
668 Объявляет — FOptimusNodeAction_AddGroupingPin *AddPinAction = new FOptimusNodeAction_AddGroupingPin(this, InName, InDirection, InBeforePin);
669 Если (!GetActionStack()->RunAction(AddPinAction))
671   Возвращает nullptr
674 Возвращает AddPinAction->GetPin(GetActionStack()->GetGraphCollectionRoot())
```

<a id="sym-58452"></a>

## UOptimusNode::AddGroupingPinDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 678 · function

```
UOptimusNodePin * UOptimusNode::AddGroupingPinDirect(FName InName,EOptimusNodePinDirection InDirection,UOptimusNodePin * InBeforePin)
```

AST · строки 678–691

```
684 Объявляет — UOptimusNodePin* Pin = NewObject<UOptimusNodePin>(this, InName);
686 Вызывает Pin->InitializeWithGrouping(InDirection)
688 Вызывает InsertPinIntoHierarchy(Pin, nullptr, InBeforePin)
690 Возвращает Pin
```

<a id="sym-58453"></a>

## UOptimusNode::InsertPinIntoHierarchy

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 693 · function

```
void UOptimusNode::InsertPinIntoHierarchy(UOptimusNodePin * InNewPin,UOptimusNodePin * InParentPin,UOptimusNodePin * InInsertBeforePin)
```

AST · строки 693–717

```
699 Если (InParentPin)
701   Вызывает InParentPin->AddSubPin(InNewPin, InInsertBeforePin)
703 Иначе
705   Объявляет — int32 Index = Pins.Num();
706   Если (InInsertBeforePin && ensure(Pins.IndexOfByKey(InInsertBeforePin) != INDEX_NONE))
708     Записывает в Index значение Pins.IndexOfByKey(InInsertBeforePin)
710   Вызывает Pins.Insert(InNewPin, Index)
713 Если (CanNotify())
715   Вызывает InNewPin->Notify(EOptimusGraphNotifyType::PinAdded)
```

<a id="sym-58454"></a>

## UOptimusNode::RemovePin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 720 · function

```
bool UOptimusNode::RemovePin(UOptimusNodePin * InPin)
```

AST · строки 720–764

```
722 Если (!bDynamicPins)
724   Вызывает UE_LOGF(LogOptimusCore, Error, "Attempting to remove a pin from a non-dynamic node: %ls", *GetNodePath())
725   Возвращает false
728 Если (InPin->GetParentPin() != nullptr && !InPin->GetParentPin()->IsGroupingPin())
730   Вызывает UE_LOGF(LogOptimusCore, Error, "Attempting to remove a non-root or non-group pin: %ls", *InPin->GetPinPath())
731   Возвращает false
734 Объявляет — FOptimusCompoundAction* Action = new FOptimusCompoundAction;
735 Вызывает Action->SetTitlef(TEXT("Remove Pin"))
737 Объявляет — TArray<UOptimusNodePin*> PinsToRemove = InPin->GetSubPinsRecursively();
738 Вызывает PinsToRemove.Add(InPin)
740 Объявляет — const UOptimusNodeGraph* Graph = GetOwningGraph();
743 Перебор — for (const UOptimusNodePin* Pin: PinsToRemove)
745   Перебор — for (const UOptimusNodeLink *Link: Graph->GetPinLinks(Pin))
747     Вызывает Action->AddSubAction<FOptimusNodeGraphAction_RemoveLink>(Link)
753 Если (InPin->IsGroupingPin())
755   Перебор — for (UOptimusNodePin* Pin: InPin->GetSubPins())
757     Вызывает Action->AddSubAction<FOptimusNodeAction_RemovePin>(Pin)
761 Вызывает Action->AddSubAction<FOptimusNodeAction_RemovePin>(InPin)
763 Возвращает GetActionStack()->RunAction(Action)
```

<a id="sym-58455"></a>

## UOptimusNode::RemovePinDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 767 · function

```
bool UOptimusNode::RemovePinDirect(UOptimusNodePin * InPin)
```

AST · строки 767–808

```
769 Объявляет — TArray<UOptimusNodePin*> PinsToRemove = InPin->GetSubPinsRecursively();
770 Вызывает PinsToRemove.Add(InPin)
773 Вызывает Algo::Reverse(PinsToRemove)
775 Объявляет — const UOptimusNodeGraph* Graph = GetOwningGraph();
778 Перебор — for (const UOptimusNodePin* Pin: PinsToRemove)
780   Если (!Graph->GetConnectedPins(Pin).IsEmpty())
782     Вызывает UE_LOGF(LogOptimusCore, Warning, "Attempting to remove a connected pin: %ls", *Pin->GetPinPath())
783     Возвращает false
788 Если (InPin->GetParentPin() == nullptr)
790   Вызывает Pins.Remove(InPin)
792 Иначе
794   Вызывает InPin->GetParentPin()->SubPins.Remove(InPin)
796 Вызывает InPin->Notify(EOptimusGraphNotifyType::PinRemoved)
798 Перебор — for (UOptimusNodePin* Pin: PinsToRemove)
800   Вызывает ExpandedPins.Remove(Pin->GetUniqueName())
802   Вызывает Optimus::RemoveObject(Pin)
805 Вызывает CachedPinLookup.Reset()
807 Возвращает true
```

<a id="sym-58456"></a>

## UOptimusNode::MovePin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 811 · function

```
bool UOptimusNode::MovePin(UOptimusNodePin * InPinToMove,const UOptimusNodePin * InPinBefore)
```

AST · строки 811–845

```
816 Если (!InPinToMove || InPinToMove == InPinBefore)
818   Возвращает false
820 Если (!InPinBefore)
823   Если (InPinToMove->GetParentPin() == nullptr)
825     Если (GetPins().Last() == InPinToMove)
827       Возвращает false
830   Иначе
830     Если (InPinToMove->GetParentPin())
832       Если (InPinToMove->GetParentPin()->GetSubPins().Last() == InPinToMove)
834         Возвращает false
838 Если (InPinBefore && InPinBefore->GetParentPin() != InPinToMove->GetParentPin())
840   Вызывает UE_LOGF(LogOptimusCore, Warning, "Attempting to move a pin before a non-sibling pin: %ls", *InPinToMove->GetPinPath())
841   Возвращает false
844 Возвращает GetActionStack()->RunAction<FOptimusNodeAction_MovePin>(InPinToMove, InPinBefore)
```

<a id="sym-58457"></a>

## UOptimusNode::MovePinDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 848 · function

```
bool UOptimusNode::MovePinDirect(UOptimusNodePin * InPinToMove,const UOptimusNodePin * InPinBefore)
```

AST · строки 848–879

```
853 Объявляет — decltype(Pins)* MovablePins;
854 Если (UOptimusNodePin* ParentPin = InPinToMove->GetParentPin())
856   Записывает в MovablePins значение &ParentPin->SubPins
858 Иначе
860   Записывает в MovablePins значение &Pins
863 Объявляет — const int32 PinIndex = MovablePins->IndexOfByKey(InPinToMove);
864 Если (InPinBefore)
866   Вызывает MovablePins->RemoveAt(PinIndex)
868   Объявляет — const int32 BeforeIndex = MovablePins->IndexOfByKey(InPinBefore);
869   Вызывает MovablePins->Insert(InPinToMove, BeforeIndex)
871 Иначе
873   Вызывает MovablePins->RemoveAt(PinIndex)
874   Вызывает MovablePins->Add(InPinToMove)
877 Вызывает InPinToMove->Notify(EOptimusGraphNotifyType::PinMoved)
878 Возвращает true
```

<a id="sym-58458"></a>

## UOptimusNode::MovePinToGroupPinDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 881 · function

```
bool UOptimusNode::MovePinToGroupPinDirect(UOptimusNodePin * InPinToMove,UOptimusNodePin * InGroupPin)
```

AST · строки 881–893

```
883 Объявляет — UOptimusNodePin* CurrentGroupPin = InPinToMove->GetParentPin();
884 Объявляет — TArray<TObjectPtr<UOptimusNodePin>>& PinGroup = CurrentGroupPin ? CurrentGroupPin->SubPins : Pins;
886 Вызывает PinGroup.Remove(InPinToMove)
888 Вызывает Optimus::RenameObject(InPinToMove, nullptr, InGroupPin)
890 Вызывает InsertPinIntoHierarchy(InPinToMove, InGroupPin, nullptr)
892 Возвращает true
```

<a id="sym-58459"></a>

## UOptimusNode::SetPinDataType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 896 · function

```
bool UOptimusNode::SetPinDataType(UOptimusNodePin * InPin,FOptimusDataTypeRef InDataType)
```

AST · строки 896–926

```
902 Если (!InPin || InPin->GetDataType() == InDataType.Resolve())
904   Возвращает false
907 Объявляет — FOptimusCompoundAction* Action = new FOptimusCompoundAction;
908 Вызывает Action->SetTitlef(TEXT("Set Pin Type"))
911 Перебор — for (UOptimusNodePin* ConnectedPin: InPin->GetConnectedPins())
913   Если (InPin->GetDirection() == EOptimusNodePinDirection::Input)
915     Вызывает Action->AddSubAction<FOptimusNodeGraphAction_RemoveLink>(ConnectedPin, InPin)
917   Иначе
919     Вызывает Action->AddSubAction<FOptimusNodeGraphAction_RemoveLink>(InPin, ConnectedPin)
923 Вызывает Action->AddSubAction<FOptimusNodeAction_SetPinType>(InPin, InDataType)
925 Возвращает GetActionStack()->RunAction(Action)
```

<a id="sym-58460"></a>

## UOptimusNode::SetPinDataTypeDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 929 · function

```
bool UOptimusNode::SetPinDataTypeDirect(UOptimusNodePin * InPin,FOptimusDataTypeRef InDataType)
```

AST · строки 929–973

```
935 Если (ensure(InPin) && ensure(InDataType.IsValid()) && ensure(InPin->GetPropertyFromPin() == nullptr))
938   Если (!InPin->SetDataType(InDataType))
940     Возвращает false
944   Если (InPin->GetDataDomain().IsSingleton())
947     Объявляет — TGuardValue<bool> SuppressNotifications(bSendNotifications, false);
950     Вызывает InPin->ClearSubPins()
953     Если (EnumHasAllFlags(InDataType->TypeFlags, EOptimusDataTypeFlags::ShowElements))
955       Если (const UScriptStruct* Struct = Cast<const UScriptStruct>(InDataType->TypeObject))
957         Вызывает CreatePinsFromStructLayout(Struct, InPin)
962   Если (CanNotify())
964     Вызывает InPin->Notify(EOptimusGraphNotifyType::PinTypeChanged)
967   Возвращает true
969 Иначе
971   Возвращает false
```

<a id="sym-58461"></a>

## UOptimusNode::SetPinName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 976 · function

```
bool UOptimusNode::SetPinName(UOptimusNodePin * InPin,FName InNewName)
```

AST · строки 976–988

```
981 Если (!InPin || InPin->GetFName() == InNewName)
983   Возвращает false
987 Возвращает GetActionStack()->RunAction<FOptimusNodeAction_SetPinName>(InPin, InNewName)
```

<a id="sym-58462"></a>

## UOptimusNode::SetPinNameDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 991 · function

```
bool UOptimusNode::SetPinNameDirect(UOptimusNodePin * InPin,FName InNewName)
```

AST · строки 991–1017

```
996 Если (ensure(InPin) && InNewName != NAME_None)
998   Объявляет — const FName OldName = InPin->GetFName();
999   Объявляет — const bool bIsExpanded = ExpandedPins.Contains(OldName);
1001   Если (InPin->SetName(InNewName))
1004     Вызывает CachedPinLookup.Reset()
1006     Если (bIsExpanded)
1008       Вызывает ExpandedPins.Remove(OldName)
1009       Вызывает ExpandedPins.Add(InNewName)
1011     Возвращает true
1016 Возвращает false
```

<a id="sym-58463"></a>

## UOptimusNode::SetPinDataDomain

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 1020 · function

```
bool UOptimusNode::SetPinDataDomain(UOptimusNodePin * InPin,const FOptimusDataDomain & InDataDomain)
```

AST · строки 1020–1064

```
1025 Если (!InPin || InPin->GetDataDomain() == InDataDomain)
1027   Возвращает false
1030 Объявляет — FOptimusCompoundAction* Action = new FOptimusCompoundAction;
1031 Вызывает Action->SetTitlef(TEXT("Set Pin Data Domain"))
1035 Если (InPin->GetDirection() == EOptimusNodePinDirection::Input || !InDataDomain.IsSingleton())
1038   Объявляет — constexpr bool bIncludeThisPin = true;
1039   Перебор — for (UOptimusNodePin* Pin: InPin->GetSubPinsRecursively(bIncludeThisPin))
1041     Перебор — for (UOptimusNodePin* ConnectedPin: Pin->GetConnectedPins())
1043       Если (Pin->GetDirection() == EOptimusNodePinDirection::Input)
1045         Если (!FOptimusDataDomain::AreCompatible(ConnectedPin->GetDataDomain(), InDataDomain, nullptr))
1047           Вызывает Action->AddSubAction<FOptimusNodeGraphAction_RemoveLink>(ConnectedPin, Pin)
1050       Иначе
1052         Если (!FOptimusDataDomain::AreCompatible(InDataDomain, ConnectedPin->GetDataDomain(), nullptr))
1054           Вызывает Action->AddSubAction<FOptimusNodeGraphAction_RemoveLink>(Pin, ConnectedPin)
1061 Вызывает Action->AddSubAction<FOptimusNodeAction_SetPinDataDomain>(InPin, InDataDomain)
1063 Возвращает GetActionStack()->RunAction(Action)
```

<a id="sym-58464"></a>

## UOptimusNode::SetPinDataDomainDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 1067 · function

```
bool UOptimusNode::SetPinDataDomainDirect(UOptimusNodePin * InPin,const FOptimusDataDomain & InDataDomain)
```

AST · строки 1067–1105

```
1072 Объявляет — const bool bWasSingleton = InPin->GetDataDomain().IsSingleton();
1073 Объявляет — const bool bIsSingleton = InDataDomain.IsSingleton();
1074 Записывает в InPin->DataDomain значение InDataDomain
1078 Если (bWasSingleton != bIsSingleton)
1081   Объявляет — TGuardValue<bool> SuppressNotifications(bSendNotifications, false);
1084   Вызывает InPin->ClearSubPins()
1086   Если (bIsSingleton)
1089     Если (EnumHasAllFlags(InPin->DataType->TypeFlags, EOptimusDataTypeFlags::ShowElements))
1091       Если (const UScriptStruct* Struct = Cast<const UScriptStruct>(InPin->DataType->TypeObject))
1093         Вызывает CreatePinsFromStructLayout(Struct, InPin)
1099 Если (CanNotify())
1101   Вызывает InPin->Notify(EOptimusGraphNotifyType::PinDataDomainChanged)
1104 Возвращает true
```

<a id="sym-58465"></a>

## UOptimusNode::SetPinExpanded

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 1108 · function

```
void UOptimusNode::SetPinExpanded(const UOptimusNodePin * InPin,bool bInExpanded)
```

AST · строки 1108–1127

```
1110 Объявляет — FName Name = InPin->GetUniqueName();
1111 Если (bInExpanded)
1113   Если (!ExpandedPins.Contains(Name))
1115     Вызывает ExpandedPins.Add(Name)
1116     Вызывает InPin->Notify(EOptimusGraphNotifyType::PinExpansionChanged)
1119 Иначе
1121   Если (ExpandedPins.Contains(Name))
1123     Вызывает ExpandedPins.Remove(Name)
1124     Вызывает InPin->Notify(EOptimusGraphNotifyType::PinExpansionChanged)
```

<a id="sym-58466"></a>

## UOptimusNode::GetPinExpanded

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 1130 · function

```
bool UOptimusNode::GetPinExpanded(const UOptimusNodePin * InPin) const
```

AST · строки 1130–1133

```
1132 Возвращает ExpandedPins.Contains(InPin->GetUniqueName())
```

<a id="sym-58467"></a>

## UOptimusNode::CreatePinsFromStructLayout

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 1136 · function

```
void UOptimusNode::CreatePinsFromStructLayout(const UStruct * InStruct,UOptimusNodePin * InParentPin)
```

AST с фрагментами · строки 1136–1165

```
1141 Перебор — for (const FProperty* Property : TFieldRange<FProperty>(InStruct))
1143   Если (InParentPin)
1146     Вызывает CreatePinFromProperty(InParentPin->GetDirection(), Property, InParentPin)
1148   Ветка препроцессора — #if WITH_EDITOR
1149     Объявляет — else if (Property->HasMetaData(PropertyMeta::Input))
1151     Если (Property->HasMetaData(PropertyMeta::Output))
1153       Вызывает UE_LOGF(LogOptimusCore, Error, "Pin on %ls.%ls marked both input and output. Ignoring it as output.", *GetName(), *Property->GetName())
1157     Вызывает CreatePinFromProperty(EOptimusNodePinDirection::Input, Property, InParentPin)
1159     Объявляет — else if (Property->HasMetaData(PropertyMeta::Output))
1161     Вызывает CreatePinFromProperty(EOptimusNodePinDirection::Output, Property, InParentPin)
```

<a id="sym-58468"></a>

## UOptimusNode::CreatePinFromProperty

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 1168 · function

```
UOptimusNodePin * UOptimusNode::CreatePinFromProperty(EOptimusNodePinDirection InDirection,const FProperty * InProperty,UOptimusNodePin * InParentPin)
```

AST · строки 1168–1191

```
1174 Если (!ensure(InProperty))
1176   Возвращает nullptr
1180 Объявляет — const FOptimusDataTypeRegistry& Registry = FOptimusDataTypeRegistry::Get();
1182 Объявляет — FOptimusDataTypeHandle DataType = Registry.FindType(*InProperty);
1184 Если (!DataType.IsValid())
1186   Вызывает UE_LOGF(LogOptimusCore, Error, "No registered type found for pin '%ls'.", *InProperty->GetName())
1187   Возвращает nullptr
1190 Возвращает AddPinDirect(InProperty->GetFName(), InDirection, {}, DataType, nullptr, InParentPin)
```

<a id="sym-58469"></a>

## UOptimusNode::GetActionStack

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode.cpp, строка 1194 · function

```
UOptimusActionStack * UOptimusNode::GetActionStack() const
```

AST · строки 1194–1208

```
1196 Объявляет — UOptimusNodeGraph *Graph = GetOwningGraph();
1197 Если (Graph == nullptr)
1199   Возвращает nullptr
1201 Объявляет — UOptimusDeformer* Deformer = Cast<UOptimusDeformer>(Graph->GetCollectionRoot());
1202 Если (!Deformer)
1204   Возвращает nullptr
1207 Возвращает Deformer->GetActionStack()
```

<a id="sym-58470"></a>

## UOptimusNodeGraph::GetFunctionGraphCollectionPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 62 · function

```
FString UOptimusNodeGraph::GetFunctionGraphCollectionPath(const FString & InFunctionName)
```

AST · строки 62–66

```
65 Возвращает InFunctionName
```

<a id="sym-58471"></a>

## UOptimusNodeGraph::PostDuplicate

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 68 · function

```
void UOptimusNodeGraph::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

AST · строки 68–156

```
70 Вызывает UObject::PostDuplicate(DuplicateMode)
77 Объявляет — TArray<UOptimusNode_ConstantValue*> ConstantNodesToRecreate;
79 Перебор — for (UOptimusNode* Node : Nodes)
81   Если (UOptimusNode_ConstantValue* ConstantNode = Cast<UOptimusNode_ConstantValue>(Node))
83     Если (ConstantNode->GetClass()->GetPackage() != GetPackage())
85       Вызывает ConstantNodesToRecreate.Add(ConstantNode)
90 Перебор — for (UOptimusNode_ConstantValue* ConstantNode : ConstantNodesToRecreate)
92   Объявляет — UOptimusNode_ConstantValueGeneratorClass* CurrentNodeClass = Cast<UOptimusNode_ConstantValueGeneratorClass>(ConstantNode->GetClass());
96   Объявляет — UClass* NewNodeClass = UOptimusNode_ConstantValueGeneratorClass::GetClassForType(GetPackage(), CurrentNodeClass->DataType);
100   Объявляет — TArray<uint8> NodeData;
102   Объявляет — FMemoryWriter NodeArchive(NodeData);
103   Объявляет — FObjectAndNameAsStringProxyArchive NodeProxyArchive( NodeArchive, /* bInLoadIfFindFails=*/ false);
105   Вызывает ConstantNode->SerializeScriptProperties(NodeProxyArchive)
109   Объявляет — TArrayView<UOptimusNodePin* const> Pins = ConstantNode->GetPins();
111   Объявляет — TMap<FName, TArray<UOptimusNodePin*>> ConnectedPinsMap;
113   Перебор — for (UOptimusNodePin* Pin : Pins)
115     Вызывает ConnectedPinsMap.Add(Pin->GetFName(), Pin->GetConnectedPins())
118   Объявляет — FName NodeName = ConstantNode->GetFName();
120   Вызывает RemoveNodeDirect(ConstantNode, false /* remove all links as well */)
122   Объявляет — auto BootstrapNodeFunc = [NodeData](UOptimusNode* InNode) -> bool { { FMemoryReader NodeArchive(NodeData); FObjectAndNameAsStringProxyArchive NodeProxyArchive( NodeArchive, /* bInLoadIfFindFails=*/true); InNode->SerializeScriptProperties(NodeProxyArchive); } return true; };
134   Объявляет — UOptimusNode* NewNode = CreateNodeDirect(NewNodeClass, NodeName, BootstrapNodeFunc);
137   Перебор — for (UOptimusNodePin* Pin : NewNode->GetPins())
139     Если (TArray<UOptimusNodePin*>* ConnectedPins = ConnectedPinsMap.Find(Pin->GetFName()))
141       Перебор — for (UOptimusNodePin* ConnectedPin : *ConnectedPins)
143         Если (Pin->GetDirection() == EOptimusNodePinDirection::Input)
145           Вызывает AddLinkDirect(ConnectedPin, Pin)
147         Иначе
147           Если (Pin->GetDirection() == EOptimusNodePinDirection::Output)
149             Вызывает AddLinkDirect(Pin, ConnectedPin)
```

<a id="sym-58472"></a>

## UOptimusNodeGraph::PostDuplicate::__anon41cda7870102

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 123 · function

```
bool UOptimusNodeGraph::PostDuplicate::__anon41cda7870102(UOptimusNode* InNode)
```

Лямбда AST · строки 123–132

```
122 Захват лямбды — [NodeData]
125 Объявляет — FMemoryReader NodeArchive(NodeData);
126 Объявляет — FObjectAndNameAsStringProxyArchive NodeProxyArchive( NodeArchive, /* bInLoadIfFindFails=*/true);
128 Вызывает InNode->SerializeScriptProperties(NodeProxyArchive)
131 Возвращает true
```

<a id="sym-58473"></a>

## UOptimusNodeGraph::PostLoad

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 158 · function

```
void UOptimusNodeGraph::PostLoad()
```

AST · строки 158–178

```
160 Вызывает Super::PostLoad()
162 Перебор — for (UOptimusNodeGraph* SubGraph: SubGraphs)
164   Вызывает SubGraph->ConditionalPostLoad()
167 Перебор — for (UOptimusNode* Node : Nodes)
169   Вызывает Node->ConditionalPostLoad()
172 Перебор — for (UOptimusNodeLink* Link : Links)
174   Вызывает Link->ConditionalPostLoad()
177 Вызывает PostLoadReplaceAnimAttributeDataInterfaceNodeWithGenericDataInterfaceNode()
```

<a id="sym-58474"></a>

## UOptimusNodeGraph::GetParentGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 180 · function

```
UOptimusNodeGraph * UOptimusNodeGraph::GetParentGraph() const
```

AST · строки 180–183

```
182 Возвращает Cast<UOptimusNodeGraph>(GetOuter())
```

<a id="sym-58475"></a>

## UOptimusNodeGraph::IsValidUserGraphName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 186 · function

```
bool UOptimusNodeGraph::IsValidUserGraphName(const FString & InGraphName,FText * OutFailureReason)
```

AST · строки 186–204

```
192 Если (InGraphName.Equals(SetupGraphName.ToString(), ESearchCase::IgnoreCase) || InGraphName.Equals(UpdateGraphName.ToString(), ESearchCase::IgnoreCase))
195   Если (OutFailureReason)
197     Записывает в *OutFailureReason значение FText::Format(LOCTEXT("ReservedName", "'{}' is a reserved name."), FText::FromString(InGraphName))
199   Возвращает false
203 Возвращает FName::IsValidXName(InGraphName, TEXT("./$"), OutFailureReason)
```

<a id="sym-58476"></a>

## UOptimusNodeGraph::ConstructPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 206 · function

```
FString UOptimusNodeGraph::ConstructPath(const FString & GraphPath,const FString & NodeName,const FString & PinPath)
```

AST · строки 206–225

```
208 Если (!ensure(!NodeName.IsEmpty()))
210   Возвращает {}
213 Объявляет — FString Result = NodeName;
214 Если (!GraphPath.IsEmpty())
216   Записывает в Result значение GraphPath + TEXT("/") + Result
219 Если (!PinPath.IsEmpty())
221   Записывает в Result значение Result + TEXT(".") + PinPath
224 Возвращает Result
```

<a id="sym-58477"></a>

## UOptimusNodeGraph::IsReadOnly

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 227 · function

```
bool UOptimusNodeGraph::IsReadOnly() const
```

AST · строки 227–240

```
229 Если (IsFunctionGraph())
231   Возвращает true
234 Если (UOptimusNodeGraph* GraphOwner = Cast<UOptimusNodeGraph>(GetCollectionOwner()))
236   Возвращает GraphOwner->IsReadOnly()
239 Возвращает false
```

<a id="sym-58478"></a>

## UOptimusNodeGraph::GetGraphIndex

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 242 · function

```
int32 UOptimusNodeGraph::GetGraphIndex() const
```

AST · строки 242–245

```
244 Возвращает GetCollectionOwner()->GetGraphs().IndexOfByKey(this)
```

<a id="sym-58479"></a>

## UOptimusNodeGraph::GetNotifyDelegate

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 248 · function

```
FOptimusGraphNotifyDelegate & UOptimusNodeGraph::GetNotifyDelegate()
```

Границы Ctags · строки 248–251

```
250 Возвращает GraphNotifyDelegate
```

<a id="sym-58480"></a>

## UOptimusNodeGraph::GetPathResolver

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 254 · function

```
IOptimusPathResolver * UOptimusNodeGraph::GetPathResolver() const
```

AST · строки 254–257

```
256 Возвращает Cast<IOptimusPathResolver>(GetCollectionRoot())
```

<a id="sym-58481"></a>

## UOptimusNodeGraph::AddNodeInternal

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 260 · function

```
UOptimusNode * UOptimusNodeGraph::AddNodeInternal(const TSubclassOf<UOptimusNode> InNodeClass,const FVector2D & InPosition,TFunction<void (UOptimusNode *)> InNodeConfigFunc)
```

AST · строки 260–283

```
267 Объявляет — FName NodeName = Optimus::GetUniqueNameForScope(this, InNodeClass->GetFName());
268 Объявляет — FOptimusNodeGraphAction_AddNode *AddNodeAction = new FOptimusNodeGraphAction_AddNode( GetCollectionPath(), InNodeClass, NodeName, [InNodeConfigFunc, InPosition](UOptimusNode *InNode) { if (InNodeConfigFunc) { InNodeConfigFunc(InNode); } return InNode->SetGraphPositionDirect(InPosition); });
277 Если (!GetActionStack()->RunAction(AddNodeAction))
279   Возвращает nullptr
282 Возвращает AddNodeAction->GetNode(GetActionStack()->GetGraphCollectionRoot())
```

<a id="sym-58482"></a>

## UOptimusNodeGraph::AddNodeInternal::__anon41cda7870202

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 270 · function

```
UOptimusNodeGraph::AddNodeInternal::__anon41cda7870202(UOptimusNode *InNode)
```

Лямбда AST · строки 270–276

```
270 Захват лямбды — [InNodeConfigFunc, InPosition]
271 Если (InNodeConfigFunc)
273   Вызывает InNodeConfigFunc(InNode)
275 Возвращает InNode->SetGraphPositionDirect(InPosition)
```

<a id="sym-58483"></a>

## UOptimusNodeGraph::AddNodePairInternal

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 285 · function

```
TArray<UOptimusNode * > UOptimusNodeGraph::AddNodePairInternal(const TSubclassOf<UOptimusNode> InNodeClass,const FVector2D & InPosition,TFunction<void (UOptimusNode *)> InFirstNodeConfigFunc,TFunction<void (UOptimusNode *)> InSecondNodeConfigFunc)
```

AST · строки 285–329

```
288 Объявляет — FName NodeName = Optimus::GetUniqueNameForScope(this, *(InNodeClass->GetName() + TEXT("_Entry")));
290 Объявляет — FOptimusCompoundAction *Action = new FOptimusCompoundAction(TEXT("Add Loop Nodes"));
292 Объявляет — FOptimusNodeGraphAction_AddNode *AddFirstNodeAction = new FOptimusNodeGraphAction_AddNode( GetCollectionPath(), InNodeClass, NodeName, [InFirstNodeConfigFunc, InPosition](UOptimusNode *InNode) { if (InFirstNodeConfigFunc) { InFirstNodeConfigFunc(InNode); } return InNode->SetGraphPositionDirect(InPosition); });
302 Вызывает Action->AddSubAction(AddFirstNodeAction)
304 Записывает в NodeName значение Optimus::GetUniqueNameForScope(this, *(InNodeClass->GetName() + TEXT("_Exit")))
306 Объявляет — FOptimusNodeGraphAction_AddNode *AddSecondNodeAction = new FOptimusNodeGraphAction_AddNode( GetCollectionPath(), InNodeClass, NodeName, [InSecondNodeConfigFunc, InPosition](UOptimusNode *InNode) { if (InSecondNodeConfigFunc) { InSecondNodeConfigFunc(InNode); } return InNode->SetGraphPositionDirect(InPosition + FVector2D(100, 0)); });
316 Вызывает Action->AddSubAction(AddSecondNodeAction)
318 Если (!GetActionStack()->RunAction(Action))
320   Возвращает {}
323 Объявляет — TArray<UOptimusNode*> AddedNodes;
325 Вызывает AddedNodes.Add(AddFirstNodeAction->GetNode(GetActionStack()->GetGraphCollectionRoot()))
326 Вызывает AddedNodes.Add(AddSecondNodeAction->GetNode(GetActionStack()->GetGraphCollectionRoot()))
328 Возвращает AddedNodes
```

<a id="sym-58484"></a>

## UOptimusNodeGraph::AddNodePairInternal::__anon41cda7870302

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 294 · function

```
UOptimusNodeGraph::AddNodePairInternal::__anon41cda7870302(UOptimusNode *InNode)
```

Лямбда AST · строки 294–300

```
294 Захват лямбды — [InFirstNodeConfigFunc, InPosition]
295 Если (InFirstNodeConfigFunc)
297   Вызывает InFirstNodeConfigFunc(InNode)
299 Возвращает InNode->SetGraphPositionDirect(InPosition)
```

<a id="sym-58485"></a>

## UOptimusNodeGraph::AddNodePairInternal::__anon41cda7870402

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 308 · function

```
UOptimusNodeGraph::AddNodePairInternal::__anon41cda7870402(UOptimusNode *InNode)
```

Лямбда AST · строки 308–314

```
308 Захват лямбды — [InSecondNodeConfigFunc, InPosition]
309 Если (InSecondNodeConfigFunc)
311   Вызывает InSecondNodeConfigFunc(InNode)
313 Возвращает InNode->SetGraphPositionDirect(InPosition + FVector2D(100, 0))
```

<a id="sym-58486"></a>

## UOptimusNodeGraph::GatherRelatedObjects

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 331 · function

```
void UOptimusNodeGraph::GatherRelatedObjects(const TArray<UOptimusNode * > & InNodes,TArray<UOptimusNode * > & OutNodes,TArray<UOptimusNodePair * > & OutNodePairs,TArray<UOptimusNodeSubGraph * > & OutSubGraphs)
```

AST · строки 331–355

```
338 Записывает в OutNodes значение InNodes
339 Перебор — for (UOptimusNode* Node : InNodes)
341   Если (Cast<IOptimusNodePairProvider>(Node))
343     Если (UOptimusNodePair* NodePair = Node->GetOwningGraph()->GetNodePair(Node); ensure(NodePair))
345       Вызывает OutNodes.AddUnique(NodePair->GetNodeCounterpart(Node))
346       Вызывает OutNodePairs.AddUnique(NodePair)
350   Если (UOptimusNode_SubGraphReference* SubGraphNode = Cast<UOptimusNode_SubGraphReference>(Node))
352     Вызывает OutSubGraphs.AddUnique(SubGraphNode->GetReferencedSubGraph())
```

<a id="sym-58487"></a>

## UOptimusNodeGraph::DuplicateSubGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 357 · function

```
bool UOptimusNodeGraph::DuplicateSubGraph(UOptimusActionStack * InActionStack,const FString & InGraphOwnerPath,UOptimusNodeSubGraph * InSourceSubGraph,FName InNewGraphName)
```

AST · строки 357–516

```
368 Объявляет — FName SubGraphName = InNewGraphName;
370 Объявляет — const FString SubGraphPath = ConstructSubGraphPath(InGraphOwnerPath, SubGraphName.ToString());
371 Объявляет — UOptimusNode_GraphTerminal* SourceSubGraphEntryNode = InSourceSubGraph->GetTerminalNode(EOptimusTerminalType::Entry);
372 Объявляет — UOptimusNode_GraphTerminal* SourceSubGraphReturnNode = InSourceSubGraph->GetTerminalNode(EOptimusTerminalType::Return);
373 Объявляет — const FVector2D EntryNodePosition = SourceSubGraphEntryNode->GetGraphPosition();
374 Объявляет — const FVector2D ReturnNodePosition = SourceSubGraphReturnNode->GetGraphPosition();
376 Объявляет — TMap<FString, TArray<FString>> InternalLinksToAdd;
378 Перебор — for (UOptimusNodeLink* Link : InSourceSubGraph->GetAllLinks())
380   Если (Link->GetNodeInputPin()->GetOwningNode() == SourceSubGraphReturnNode)
382     Объявляет — FString ReturnNodeInputPinPath = ConstructPath( SubGraphPath, UOptimusNode_GraphTerminal::ReturnNodeName.ToString(), Link->GetNodeInputPin()->GetUniqueName().ToString() );
388     Объявляет — FString InternalNodeOutputPinPath = ConstructPath( SubGraphPath, Link->GetNodeOutputPin()->GetOwningNode()->GetName(), Link->GetNodeOutputPin()->GetUniqueName().ToString() );
394     Вызывает InternalLinksToAdd.FindOrAdd(InternalNodeOutputPinPath).Add(ReturnNodeInputPinPath)
396   Иначе
396     Если (Link->GetNodeOutputPin()->GetOwningNode() == SourceSubGraphEntryNode)
398       Объявляет — FString EntryNodeOutputPinPath = ConstructPath( SubGraphPath, UOptimusNode_GraphTerminal::EntryNodeName.ToString(), Link->GetNodeOutputPin()->GetUniqueName().ToString() );
404       Объявляет — FString InternalNodeInputPinPath = ConstructPath( SubGraphPath, Link->GetNodeInputPin()->GetOwningNode()->GetName(), Link->GetNodeInputPin()->GetUniqueName().ToString() );
409       Вызывает InternalLinksToAdd.FindOrAdd(EntryNodeOutputPinPath).Add(InternalNodeInputPinPath)
411     Иначе
413       Объявляет — FString OutputPinPath = ConstructPath( SubGraphPath, Link->GetNodeOutputPin()->GetOwningNode()->GetName(), Link->GetNodeOutputPin()->GetUniqueName().ToString() );
419       Объявляет — FString InputPinPath = ConstructPath( SubGraphPath, Link->GetNodeInputPin()->GetOwningNode()->GetName(), Link->GetNodeInputPin()->GetUniqueName().ToString() );
425       Вызывает InternalLinksToAdd.FindOrAdd(OutputPinPath).Add(InputPinPath)
430 Объявляет — TArray<UOptimusNode*> SubGraphNodes = InSourceSubGraph->GetAllNodes();
432 Вызывает SubGraphNodes.RemoveAll([](UOptimusNode* InNode) { return Cast<UOptimusNode_GraphTerminal>(InNode) != nullptr; })
437 Объявляет — TArray<UOptimusNode*> NodesToDuplicate;
438 Объявляет — TArray<UOptimusNodePair*> NodePairsToDuplicate;
439 Объявляет — TArray<UOptimusNodeSubGraph*> SubGraphsToDuplicate;
440 Вызывает GatherRelatedObjects(SubGraphNodes, NodesToDuplicate, NodePairsToDuplicate, SubGraphsToDuplicate)
442 Объявляет — TArray<TPair<FString, FString>> NewNodePairs;
443 Перебор — for (const UOptimusNodePair* NodePair : NodePairsToDuplicate)
446   Объявляет — const UOptimusNode *FirstNode = NodePair->GetFirst();
447   Объявляет — const UOptimusNode *SecondNode = NodePair->GetSecond();
449   Объявляет — FString NewFirstNodePath = ConstructPath(SubGraphPath, FirstNode->GetName(), {});
450   Объявляет — FString NewSecondNodePath = ConstructPath(SubGraphPath, SecondNode->GetName(), {});
452   Вызывает NewNodePairs.Add({NewFirstNodePath, NewSecondNodePath})
456 Вызывает FOptimusActionScope(*InActionStack, TEXT("Duplicate SubGraph"))
457 Вызывает InActionStack->RunAction<FOptimusNodeGraphAction_AddGraph>(InGraphOwnerPath, EOptimusNodeGraphType::SubGraph, SubGraphName, INDEX_NONE, [InputBindings = InSourceSubGraph->InputBindings, OutputBindings = InSourceSubGraph->OutputBindings](UOptimusNodeGraph* InGraph) { UOptimusNodeSubGraph* SubGraph = CastChecked<UOptimusNodeSubGraph>(InGraph); SubGraph->InputBindings = InputBindings; SubGraph->OutputBindings = OutputBindings; return true; })
466 Вызывает InActionStack->RunAction<FOptimusNodeGraphAction_AddNode>( SubGraphPath, UOptimusNode_GraphTerminal::StaticClass(), UOptimusNode_GraphTerminal::EntryNodeName, [EntryNodePosition](UOptimusNode* InNode) { UOptimusNode_GraphTerminal* EntryNode = Cast<UOptimusNode_GraphTerminal>(InNode); EntryNode->TerminalType = EOptimusTerminalType::Entry; return EntryNode->SetGraphPositionDirect(EntryNodePosition); })
475 Вызывает InActionStack->RunAction<FOptimusNodeGraphAction_AddNode>( SubGraphPath, UOptimusNode_GraphTerminal::StaticClass(), UOptimusNode_GraphTerminal::ReturnNodeName, [ReturnNodePosition](UOptimusNode* InNode) { UOptimusNode_GraphTerminal* ReturnNode = Cast<UOptimusNode_GraphTerminal>(InNode); ReturnNode->TerminalType = EOptimusTerminalType::Return; return ReturnNode->SetGraphPositionDirect(ReturnNodePosition); })
484 Перебор — for (UOptimusNodeSubGraph* SubGraphToDuplicate : SubGraphsToDuplicate)
486   Вызывает DuplicateSubGraph(InActionStack, SubGraphPath, SubGraphToDuplicate, SubGraphToDuplicate->GetFName())
490 Перебор — for (UOptimusNode* Node: NodesToDuplicate)
492   Вызывает InActionStack->RunAction<FOptimusNodeGraphAction_DuplicateNode>( SubGraphPath, Node, Node->GetFName(), [](UOptimusNode*) { return true; })
499 Перебор — for (const TPair<FString, FString>& NewPair : NewNodePairs)
501   Вызывает InActionStack->RunAction<FOptimusNodeGraphAction_AddNodePair>(NewPair.Key, NewPair.Value)
505 Перебор — for (const TPair<FString, TArray<FString>>& InternalLinks : InternalLinksToAdd )
507   Объявляет — const FString& OutputPinPath = InternalLinks.Key;
508   Перебор — for (const FString& InputPinPath : InternalLinks.Value)
510     Вызывает InActionStack->RunAction<FOptimusNodeGraphAction_AddLink>(OutputPinPath, InputPinPath)
515 Возвращает true
```

<a id="sym-58488"></a>

## UOptimusNodeGraph::DuplicateSubGraph::__anon41cda7870502

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 433 · function

```
UOptimusNodeGraph::DuplicateSubGraph::__anon41cda7870502(UOptimusNode* InNode)
```

Лямбда AST · строки 433–435

```
432 Захват лямбды — []
434 Возвращает Cast<UOptimusNode_GraphTerminal>(InNode) != nullptr
```

<a id="sym-58489"></a>

## UOptimusNodeGraph::DuplicateSubGraph::__anon41cda7870602

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 459 · function

```
UOptimusNodeGraph::DuplicateSubGraph::__anon41cda7870602(UOptimusNodeGraph* InGraph)
```

Лямбда AST · строки 459–464

```
458 Захват лямбды — [InputBindings = InSourceSubGraph->InputBindings, OutputBindings = InSourceSubGraph->OutputBindings]
460 Объявляет — UOptimusNodeSubGraph* SubGraph = CastChecked<UOptimusNodeSubGraph>(InGraph);
461 Записывает в SubGraph->InputBindings значение InputBindings
462 Записывает в SubGraph->OutputBindings значение OutputBindings
463 Возвращает true
```

<a id="sym-58490"></a>

## UOptimusNodeGraph::DuplicateSubGraph::__anon41cda7870702

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 469 · function

```
UOptimusNodeGraph::DuplicateSubGraph::__anon41cda7870702(UOptimusNode* InNode)
```

Лямбда AST · строки 469–473

```
468 Захват лямбды — [EntryNodePosition]
470 Объявляет — UOptimusNode_GraphTerminal* EntryNode = Cast<UOptimusNode_GraphTerminal>(InNode);
471 Записывает в EntryNode->TerminalType значение EOptimusTerminalType::Entry
472 Возвращает EntryNode->SetGraphPositionDirect(EntryNodePosition)
```

<a id="sym-58491"></a>

## UOptimusNodeGraph::DuplicateSubGraph::__anon41cda7870802

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 478 · function

```
UOptimusNodeGraph::DuplicateSubGraph::__anon41cda7870802(UOptimusNode* InNode)
```

Лямбда AST · строки 478–482

```
477 Захват лямбды — [ReturnNodePosition]
479 Объявляет — UOptimusNode_GraphTerminal* ReturnNode = Cast<UOptimusNode_GraphTerminal>(InNode);
480 Записывает в ReturnNode->TerminalType значение EOptimusTerminalType::Return
481 Возвращает ReturnNode->SetGraphPositionDirect(ReturnNodePosition)
```

<a id="sym-58492"></a>

## UOptimusNodeGraph::DuplicateSubGraph::__anon41cda7870902

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 494 · function

```
UOptimusNodeGraph::DuplicateSubGraph::__anon41cda7870902(UOptimusNode*)
```

Лямбда AST · строки 494–496

```
493 Захват лямбды — []
495 Возвращает true
```

<a id="sym-58493"></a>

## UOptimusNodeGraph::AddNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 519 · function

```
UOptimusNode * UOptimusNodeGraph::AddNode(const TSubclassOf<UOptimusNode> InNodeClass,const FVector2D & InPosition)
```

Возвращает результат AddNodeInternal с аргументами InNodeClass, InPosition, /*InNodeConfigFunc*/{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 519–525

```
524 Возвращает AddNodeInternal(InNodeClass, InPosition, /*InNodeConfigFunc*/{})
```

<a id="sym-58494"></a>

## UOptimusNodeGraph::AddValueNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 528 · function

```
UOptimusNode * UOptimusNodeGraph::AddValueNode(FOptimusDataTypeRef InDataTypeRef,const FVector2D & InPosition)
```

AST · строки 528–535

```
533 Объявляет — UClass *ValueNodeClass = UOptimusNode_ConstantValueGeneratorClass::GetClassForType(GetPackage(), InDataTypeRef);
534 Возвращает AddNodeInternal(ValueNodeClass, InPosition, /*InNodeConfigFunc*/{})
```

<a id="sym-58495"></a>

## UOptimusNodeGraph::AddDataInterfaceNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 538 · function

```
UOptimusNode * UOptimusNodeGraph::AddDataInterfaceNode(const TSubclassOf<UOptimusComputeDataInterface> InDataInterfaceClass,const FVector2D & InPosition)
```

AST · строки 538–548

```
543 Возвращает AddNodeInternal(UOptimusNode_DataInterface::StaticClass(), InPosition, [InDataInterfaceClass](UOptimusNode *InNode) { Cast<UOptimusNode_DataInterface>(InNode)->SetDataInterfaceClass(InDataInterfaceClass); })
```

<a id="sym-58496"></a>

## UOptimusNodeGraph::AddDataInterfaceNode::__anon41cda7870a02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 545 · function

```
UOptimusNodeGraph::AddDataInterfaceNode::__anon41cda7870a02(UOptimusNode *InNode)
```

Лямбда AST · строки 545–547

```
544 Захват лямбды — [InDataInterfaceClass]
546 Вызывает Cast<UOptimusNode_DataInterface>(InNode)->SetDataInterfaceClass(InDataInterfaceClass)
```

<a id="sym-58497"></a>

## UOptimusNodeGraph::AddLoopTerminalNodes

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 550 · function

```
TArray<UOptimusNode * > UOptimusNodeGraph::AddLoopTerminalNodes(const FVector2D & InPosition)
```

AST · строки 550–592

```
552 Объявляет — FOptimusCompoundAction *Action = new FOptimusCompoundAction(TEXT("Add Loop Nodes"));
554 Объявляет — FName NodeName = Optimus::GetUniqueNameForScope(this, *(UOptimusNode_LoopTerminal::StaticClass()->GetName() + TEXT("_Entry")));
555 Объявляет — FOptimusNodeGraphAction_AddNode *AddEntryNodeAction = new FOptimusNodeGraphAction_AddNode( GetCollectionPath(), UOptimusNode_LoopTerminal::StaticClass(), NodeName, [InPosition](UOptimusNode *InNode) { UOptimusNode_LoopTerminal* Node = CastChecked<UOptimusNode_LoopTerminal>(InNode); Node->TerminalType = EOptimusTerminalType::Entry; return InNode->SetGraphPositionDirect(InPosition); });
563 Объявляет — TWeakPtr<FOptimusNodeGraphAction_AddNode> WeakAddEntryNodeAction = StaticCastWeakPtr<FOptimusNodeGraphAction_AddNode>(Action->AddSubAction(AddEntryNodeAction));
566 Записывает в NodeName значение Optimus::GetUniqueNameForScope(this, *(UOptimusNode_LoopTerminal::StaticClass()->GetName() + TEXT("_Return")))
568 Объявляет — FOptimusNodeGraphAction_AddNode *AddReturnNodeAction = new FOptimusNodeGraphAction_AddNode( GetCollectionPath(), UOptimusNode_LoopTerminal::StaticClass(), NodeName, [InPosition](UOptimusNode *InNode) { UOptimusNode_LoopTerminal* Return = CastChecked<UOptimusNode_LoopTerminal>(InNode); Return->TerminalType = EOptimusTerminalType::Return; return InNode->SetGraphPositionDirect(InPosition + FVector2d(300, 0)); });
576 Объявляет — TWeakPtr<FOptimusNodeGraphAction_AddNode> WeakAddReturnNodeAction = StaticCastWeakPtr<FOptimusNodeGraphAction_AddNode>(Action->AddSubAction(AddReturnNodeAction));
579 Вызывает Action->AddSubAction<FOptimusNodeGraphAction_AddNodePair>(WeakAddEntryNodeAction, WeakAddReturnNodeAction)
581 Если (!GetActionStack()->RunAction(Action))
583   Возвращает {}
586 Объявляет — TArray<UOptimusNode*> AddedNodes;
588 Вызывает AddedNodes.Add(AddEntryNodeAction->GetNode(GetActionStack()->GetGraphCollectionRoot()))
589 Вызывает AddedNodes.Add(AddReturnNodeAction->GetNode(GetActionStack()->GetGraphCollectionRoot()))
591 Возвращает AddedNodes
```

<a id="sym-58498"></a>

## UOptimusNodeGraph::AddLoopTerminalNodes::__anon41cda7870b02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 557 · function

```
UOptimusNodeGraph::AddLoopTerminalNodes::__anon41cda7870b02(UOptimusNode *InNode)
```

Лямбда AST · строки 557–561

```
557 Захват лямбды — [InPosition]
558 Объявляет — UOptimusNode_LoopTerminal* Node = CastChecked<UOptimusNode_LoopTerminal>(InNode);
559 Записывает в Node->TerminalType значение EOptimusTerminalType::Entry
560 Возвращает InNode->SetGraphPositionDirect(InPosition)
```

<a id="sym-58499"></a>

## UOptimusNodeGraph::AddLoopTerminalNodes::__anon41cda7870c02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 570 · function

```
UOptimusNodeGraph::AddLoopTerminalNodes::__anon41cda7870c02(UOptimusNode *InNode)
```

Лямбда AST · строки 570–574

```
570 Захват лямбды — [InPosition]
571 Объявляет — UOptimusNode_LoopTerminal* Return = CastChecked<UOptimusNode_LoopTerminal>(InNode);
572 Записывает в Return->TerminalType значение EOptimusTerminalType::Return
573 Возвращает InNode->SetGraphPositionDirect(InPosition + FVector2d(300, 0))
```

<a id="sym-58500"></a>

## UOptimusNodeGraph::AddCommentNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 594 · function

```
UOptimusNode * UOptimusNodeGraph::AddCommentNode(const FVector2D & InPosition,const FVector2D & InSize,const FLinearColor & InColor)
```

Возвращает результат AddCommentNode с аргументами InPosition, InSize, InColor, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 594–598

```
596 Возвращает AddCommentNode(InPosition, InSize, InColor, false)
```

<a id="sym-58501"></a>

## UOptimusNodeGraph::AddCommentNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 600 · function

```
UOptimusNode * UOptimusNodeGraph::AddCommentNode(const FVector2D & InPosition,const FVector2D & InSize,const FLinearColor & InColor,bool bCreatedFromUI)
```

AST · строки 600–615

```
603 Возвращает AddNodeInternal(UOptimusNode_Comment::StaticClass(), InPosition, [InColor, InSize, bCreatedFromUI](UOptimusNode *InNode) { UOptimusNode_Comment* CommentNode = CastChecked<UOptimusNode_Comment>(InNode); CommentNode->SetSizeDirect(UE::Slate::FDeprecateVector2DParameter(InSize)); CommentNode->CommentColor = InColor; CommentNode->FontSize = 18; CommentNode->Comment = TEXT("Comment"); #if WITH_EDITOR CommentNode->bCreatedFromUI = bCreatedFromUI; #endif })
```

<a id="sym-58502"></a>

## UOptimusNodeGraph::AddCommentNode::__anon41cda7870d02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 605 · function

```
UOptimusNodeGraph::AddCommentNode::__anon41cda7870d02(UOptimusNode *InNode)
```

Лямбда AST · строки 605–614

```
604 Захват лямбды — [InColor, InSize, bCreatedFromUI]
606 Объявляет — UOptimusNode_Comment* CommentNode = CastChecked<UOptimusNode_Comment>(InNode);
607 Вызывает CommentNode->SetSizeDirect(UE::Slate::FDeprecateVector2DParameter(InSize))
608 Записывает в CommentNode->CommentColor значение InColor
609 Записывает в CommentNode->FontSize значение 18
610 Записывает в CommentNode->Comment значение TEXT("Comment")
611 Ветка препроцессора — #if WITH_EDITOR
612   Записывает в CommentNode->bCreatedFromUI значение bCreatedFromUI
```

<a id="sym-58503"></a>

## UOptimusNodeGraph::AddFunctionReferenceNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 617 · function

```
UOptimusNode * UOptimusNodeGraph::AddFunctionReferenceNode(UOptimusFunctionNodeGraph * InFunctionGraph,const FVector2D & InPosition)
```

AST · строки 617–625

```
619 Возвращает AddNodeInternal(UOptimusNode_FunctionReference::StaticClass(), InPosition, [InFunctionGraph](UOptimusNode *InNode) { UOptimusNode_FunctionReference* FunctionNode = CastChecked<UOptimusNode_FunctionReference>(InNode); FunctionNode->SetReferencedFunctionGraph(InFunctionGraph->GetGraphIdentifier()); })
```

<a id="sym-58504"></a>

## UOptimusNodeGraph::AddFunctionReferenceNode::__anon41cda7870e02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 621 · function

```
UOptimusNodeGraph::AddFunctionReferenceNode::__anon41cda7870e02(UOptimusNode *InNode)
```

Лямбда AST · строки 621–624

```
620 Захват лямбды — [InFunctionGraph]
622 Объявляет — UOptimusNode_FunctionReference* FunctionNode = CastChecked<UOptimusNode_FunctionReference>(InNode);
623 Вызывает FunctionNode->SetReferencedFunctionGraph(InFunctionGraph->GetGraphIdentifier())
```

<a id="sym-58505"></a>

## UOptimusNodeGraph::AddResourceNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 627 · function

```
UOptimusNode * UOptimusNodeGraph::AddResourceNode(UOptimusResourceDescription * InResourceDesc,const FVector2D & InPosition)
```

AST · строки 627–637

```
632 Возвращает AddNodeInternal(UOptimusNode_Resource::StaticClass(), InPosition, [InResourceDesc](UOptimusNode* InNode) { Cast<UOptimusNode_Resource>(InNode)->SetResourceDescription(InResourceDesc); })
```

<a id="sym-58506"></a>

## UOptimusNodeGraph::AddResourceNode::__anon41cda7870f02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 634 · function

```
UOptimusNodeGraph::AddResourceNode::__anon41cda7870f02(UOptimusNode* InNode)
```

Лямбда AST · строки 634–636

```
633 Захват лямбды — [InResourceDesc]
635 Вызывает Cast<UOptimusNode_Resource>(InNode)->SetResourceDescription(InResourceDesc)
```

<a id="sym-58507"></a>

## UOptimusNodeGraph::AddResourceGetNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 640 · function

```
UOptimusNode * UOptimusNodeGraph::AddResourceGetNode(UOptimusResourceDescription * InResourceDesc,const FVector2D & InPosition)
```

AST · строки 640–650

```
645 Возвращает AddNodeInternal(UOptimusNode_GetResource::StaticClass(), InPosition, [InResourceDesc](UOptimusNode *InNode) { Cast<UOptimusNode_GetResource>(InNode)->SetResourceDescription(InResourceDesc); })
```

<a id="sym-58508"></a>

## UOptimusNodeGraph::AddResourceGetNode::__anon41cda7871002

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 647 · function

```
UOptimusNodeGraph::AddResourceGetNode::__anon41cda7871002(UOptimusNode *InNode)
```

Лямбда AST · строки 647–649

```
646 Захват лямбды — [InResourceDesc]
648 Вызывает Cast<UOptimusNode_GetResource>(InNode)->SetResourceDescription(InResourceDesc)
```

<a id="sym-58509"></a>

## UOptimusNodeGraph::AddResourceSetNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 653 · function

```
UOptimusNode * UOptimusNodeGraph::AddResourceSetNode(UOptimusResourceDescription * InResourceDesc,const FVector2D & InPosition)
```

AST · строки 653–663

```
658 Возвращает AddNodeInternal(UOptimusNode_SetResource::StaticClass(), InPosition, [InResourceDesc](UOptimusNode *InNode) { Cast<UOptimusNode_SetResource>(InNode)->SetResourceDescription(InResourceDesc); })
```

<a id="sym-58510"></a>

## UOptimusNodeGraph::AddResourceSetNode::__anon41cda7871102

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 660 · function

```
UOptimusNodeGraph::AddResourceSetNode::__anon41cda7871102(UOptimusNode *InNode)
```

Лямбда AST · строки 660–662

```
659 Захват лямбды — [InResourceDesc]
661 Вызывает Cast<UOptimusNode_SetResource>(InNode)->SetResourceDescription(InResourceDesc)
```

<a id="sym-58511"></a>

## UOptimusNodeGraph::AddVariableGetNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 666 · function

```
UOptimusNode * UOptimusNodeGraph::AddVariableGetNode(UOptimusVariableDescription * InVariableDesc,const FVector2D & InPosition)
```

AST · строки 666–676

```
671 Возвращает AddNodeInternal(UOptimusNode_GetVariable::StaticClass(), InPosition, [InVariableDesc](UOptimusNode *InNode) { Cast<UOptimusNode_GetVariable>(InNode)->SetVariableDescription(InVariableDesc); })
```

<a id="sym-58512"></a>

## UOptimusNodeGraph::AddVariableGetNode::__anon41cda7871202

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 673 · function

```
UOptimusNodeGraph::AddVariableGetNode::__anon41cda7871202(UOptimusNode *InNode)
```

Лямбда AST · строки 673–675

```
672 Захват лямбды — [InVariableDesc]
674 Вызывает Cast<UOptimusNode_GetVariable>(InNode)->SetVariableDescription(InVariableDesc)
```

<a id="sym-58513"></a>

## UOptimusNodeGraph::AddComponentBindingGetNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 679 · function

```
UOptimusNode * UOptimusNodeGraph::AddComponentBindingGetNode(UOptimusComponentSourceBinding * InComponentBinding,const FVector2D & InPosition)
```

AST · строки 679–689

```
684 Возвращает AddNodeInternal(UOptimusNode_ComponentSource::StaticClass(), InPosition, [InComponentBinding](UOptimusNode *InNode) { Cast<UOptimusNode_ComponentSource>(InNode)->SetComponentSourceBinding(InComponentBinding); })
```

<a id="sym-58514"></a>

## UOptimusNodeGraph::AddComponentBindingGetNode::__anon41cda7871302

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 686 · function

```
UOptimusNodeGraph::AddComponentBindingGetNode::__anon41cda7871302(UOptimusNode *InNode)
```

Лямбда AST · строки 686–688

```
685 Захват лямбды — [InComponentBinding]
687 Вызывает Cast<UOptimusNode_ComponentSource>(InNode)->SetComponentSourceBinding(InComponentBinding)
```

<a id="sym-58515"></a>

## UOptimusNodeGraph::RemoveNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 692 · function

```
bool UOptimusNodeGraph::RemoveNode(UOptimusNode * InNode)
```

AST · строки 692–700

```
694 Если (!InNode)
696   Возвращает false
699 Возвращает RemoveNodes({InNode})
```

<a id="sym-58516"></a>

## UOptimusNodeGraph::RemoveNodes

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 703 · function

```
bool UOptimusNodeGraph::RemoveNodes(const TArray<UOptimusNode * > & InNodes)
```

AST · строки 703–706

```
705 Возвращает RemoveNodesAndCount(InNodes) > 0
```

<a id="sym-58517"></a>

## UOptimusNodeGraph::RemoveNodesAndCount

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 709 · function

```
int32 UOptimusNodeGraph::RemoveNodesAndCount(const TArray<UOptimusNode * > & InNodes)
```

AST · строки 709–763

```
712 Если (InNodes.Num() == 0)
714   Возвращает 0
717 Объявляет — TArray<UOptimusNode*> NodesToRemove;
718 Объявляет — TArray<UOptimusNodePair*> NodePairsToRemove;
719 Объявляет — TArray<UOptimusNodeSubGraph*> SubGraphsToRemove;
720 Вызывает GatherRelatedObjects(InNodes, NodesToRemove, NodePairsToRemove, SubGraphsToRemove)
722 Перебор — for (UOptimusNode* Node : NodesToRemove)
724   Если (Node == nullptr || Node->GetOwningGraph() != this)
726     Возвращает 0
730 Объявляет — TSet<int32> AllLinkIndexes;
733 Перебор — for (const UOptimusNode* Node : NodesToRemove)
735   Вызывает AllLinkIndexes.Append(GetAllLinkIndexesToNode(Node))
738 Объявляет — const FString ActionTitle = NodesToRemove.Num() == 1 ? TEXT("Remove Node") : FString::Printf(TEXT("Remove %d Nodes"), NodesToRemove.Num()) ;
740 Объявляет — FOptimusActionScope ActionScope(*GetActionStack(), ActionTitle);
742 Перебор — for (const int32 LinkIndex : AllLinkIndexes)
744   Вызывает GetActionStack()->RunAction<FOptimusNodeGraphAction_RemoveLink>(Links[LinkIndex])
747 Перебор — for (const UOptimusNodePair* NodePair: NodePairsToRemove)
749   Вызывает GetActionStack()->RunAction<FOptimusNodeGraphAction_RemoveNodePair>(NodePair)
752 Перебор — for (UOptimusNode* Node : NodesToRemove)
754   Вызывает GetActionStack()->RunAction<FOptimusNodeGraphAction_RemoveNode>(Node)
757 Перебор — for (UOptimusNodeSubGraph* SubGraph : SubGraphsToRemove)
759   Вызывает RemoveGraph(SubGraph)
762 Возвращает NodesToRemove.Num()
```

<a id="sym-58518"></a>

## UOptimusNodeGraph::RemoveGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 765 · function

```
void UOptimusNodeGraph::RemoveGraph(UOptimusNodeGraph * InNodeGraph)
```

AST · строки 765–777

```
767 Если (!InNodeGraph)
769   Завершает вызов без значения
772 Объявляет — FOptimusActionScope ActionScope(*GetActionStack(), TEXT("Remove Graph"));
774 Вызывает InNodeGraph->RemoveNodes(InNodeGraph->GetAllNodes())
776 Вызывает GetActionStack()->RunAction<FOptimusNodeGraphAction_RemoveGraph>(InNodeGraph)
```

<a id="sym-58519"></a>

## UOptimusNodeGraph::DuplicateNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 779 · function

```
UOptimusNode * UOptimusNodeGraph::DuplicateNode(UOptimusNode * InNode,const FVector2D & InPosition)
```

AST · строки 779–809

```
784 Если (!InNode)
786   Возвращает nullptr
791 Если (!ensure(!Cast<UOptimusNode_LoopTerminal>(InNode)))
793   Возвращает nullptr
796 Объявляет — const FName NodeName = Optimus::GetUniqueNameForScope(this, InNode->GetFName());
798 Объявляет — FOptimusNodeGraphAction_DuplicateNode *DuplicateNodeAction = new FOptimusNodeGraphAction_DuplicateNode( GetCollectionPath(), InNode, NodeName, [InPosition](UOptimusNode *InNode) { return InNode->SetGraphPositionDirect(InPosition); });
803 Если (!GetActionStack()->RunAction(DuplicateNodeAction))
805   Возвращает nullptr
808 Возвращает DuplicateNodeAction->GetNode(GetActionStack()->GetGraphCollectionRoot())
```

<a id="sym-58520"></a>

## UOptimusNodeGraph::DuplicateNode::__anon41cda7871402

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 800 · function

```
UOptimusNodeGraph::DuplicateNode::__anon41cda7871402(UOptimusNode *InNode)
```

Лямбда AST · строки 800–802

```
800 Захват лямбды — [InPosition]
801 Возвращает InNode->SetGraphPositionDirect(InPosition)
```

<a id="sym-58521"></a>

## UOptimusNodeGraph::DuplicateNodes

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 812 · function

```
bool UOptimusNodeGraph::DuplicateNodes(const TArray<UOptimusNode * > & InNodes,const FVector2D & InPosition)
```

AST · строки 812–818

```
817 Возвращает DuplicateNodes(InNodes, InPosition, TEXT("Duplicate"))
```

<a id="sym-58522"></a>

## UOptimusNodeGraph::DuplicateNodes

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 820 · function

```
bool UOptimusNodeGraph::DuplicateNodes(const TArray<UOptimusNode * > & InNodes,const FVector2D & InPosition,const FString & InActionName)
```

AST · строки 820–974

```
827 Объявляет — UOptimusNodeGraph* SourceGraph = nullptr;
828 Перебор — for (const UOptimusNode* Node: InNodes)
830   Если (SourceGraph == nullptr)
832     Записывает в SourceGraph значение Node->GetOwningGraph()
834   Иначе
834     Если (SourceGraph != Node->GetOwningGraph())
836       Вызывает UE_LOGF(LogOptimusCore, Warning, "Nodes to duplicate have to all belong to the same graph.")
837       Возвращает false
842 Если (!ensure(SourceGraph != nullptr))
844   Возвращает false
848 Объявляет — TArray<UOptimusNode*> NodesToDuplicate;
849 Объявляет — TArray<UOptimusNodePair*> NodePairsToDuplicate;
850 Объявляет — TArray<UOptimusNodeSubGraph*> SubGraphsToDuplicate;
851 Вызывает GatherRelatedObjects(InNodes, NodesToDuplicate, NodePairsToDuplicate, SubGraphsToDuplicate)
854 Объявляет — Optimus::FUniqueNameGenerator UniqueNameGenerator(this);
856 Операция — using FloatType = decltype(FVector2D::X);
857 Объявляет — FVector2D TopLeft{std::numeric_limits<FloatType>::max()};
858 Объявляет — TMap<UOptimusNode*, FName> NewNodeNameMap;
859 Перебор — for (UOptimusNode* Node: NodesToDuplicate)
861   Записывает в TopLeft значение FVector2D::Min(TopLeft, Node->GraphPosition)
862   Вызывает NewNodeNameMap.Add(Node, UniqueNameGenerator.GetUniqueName(Node->GetFName()))
864 Объявляет — FVector2D NodeOffset = InPosition - TopLeft;
866 Объявляет — const FString GraphPath = GetCollectionPath();
868 Объявляет — TArray<TPair<FString, FString>> NewNodePairs;
869 Перебор — for (const UOptimusNodePair* NodePair : NodePairsToDuplicate)
872   Объявляет — const UOptimusNode *FirstNode = NodePair->GetFirst();
873   Объявляет — const UOptimusNode *SecondNode = NodePair->GetSecond();
875   Если (ensure(NewNodeNameMap.Contains(FirstNode) && NewNodeNameMap.Contains(SecondNode)))
877     Объявляет — FString NewFirstNodePath = ConstructPath(GraphPath, NewNodeNameMap[FirstNode].ToString(), {});
878     Объявляет — FString NewSecondNodePath = ConstructPath(GraphPath, NewNodeNameMap[SecondNode].ToString(), {});
880     Вызывает NewNodePairs.Add({NewFirstNodePath, NewSecondNodePath})
885 Объявляет — TMap<FName , FName> NewSubGraphNameMap;
886 Перебор — for (UOptimusNodeSubGraph* SubGraphToDuplicate : SubGraphsToDuplicate)
888   Вызывает NewSubGraphNameMap.Add(SubGraphToDuplicate->GetFName(), UniqueNameGenerator.GetUniqueName(SubGraphToDuplicate->GetFName()))
892 Объявляет — TArray<TPair<FString, FString>> NodeLinks;
894 Перебор — for (const UOptimusNodeLink* Link: SourceGraph->GetAllLinks())
896   Объявляет — const UOptimusNode *OutputNode = Link->GetNodeOutputPin()->GetOwningNode();
897   Объявляет — const UOptimusNode *InputNode = Link->GetNodeInputPin()->GetOwningNode();
899   Если (NewNodeNameMap.Contains(OutputNode) && NewNodeNameMap.Contains(InputNode))
903     Объявляет — FString NodeOutputPinPath = ConstructPath(GraphPath, NewNodeNameMap[OutputNode].ToString(), Link->GetNodeOutputPin()->GetUniqueName().ToString());
904     Объявляет — FString NodeInputPinPath = ConstructPath(GraphPath, NewNodeNameMap[InputNode].ToString(), Link->GetNodeInputPin()->GetUniqueName().ToString());
906     Вызывает NodeLinks.Add(MakeTuple(NodeOutputPinPath, NodeInputPinPath))
910 Объявляет — FString ActionTitle;
911 Если (NodesToDuplicate.Num() == 1)
913   Записывает в ActionTitle значение FString::Printf(TEXT("%s Node"), *InActionName)
915 Иначе
917   Записывает в ActionTitle значение FString::Printf(TEXT("%s %d Nodes"), *InActionName, NodesToDuplicate.Num())
921 Объявляет — FOptimusActionScope ActionScope(*GetActionStack(), ActionTitle);
923 Перебор — for (UOptimusNodeSubGraph* SubGraphToDuplicate: SubGraphsToDuplicate)
925   Вызывает DuplicateSubGraph(GetActionStack(), GetCollectionPath(), SubGraphToDuplicate, NewSubGraphNameMap[SubGraphToDuplicate->GetFName()])
929 Объявляет — FOptimusCompoundAction *PreDuplicateRequirementAction = new FOptimusCompoundAction;
932 Перебор — for (UOptimusNode* Node: NodesToDuplicate)
934   Вызывает Node->PreDuplicateRequirementActions(this, PreDuplicateRequirementAction)
936 Вызывает GetActionStack()->RunAction(PreDuplicateRequirementAction)
940 Перебор — for (UOptimusNode* Node: NodesToDuplicate)
942   Объявляет — FOptimusNodeGraphAction_DuplicateNode *DuplicateNodeAction = new FOptimusNodeGraphAction_DuplicateNode( GetCollectionPath(), Node, NewNodeNameMap[Node], [SourceNodeGraphPosition = Node->GraphPosition, NodeOffset, NewSubGraphNameMap](UOptimusNode *InNode) { if (UOptimusNode_SubGraphReference* SubGraphNode = Cast<UOptimusNode_SubGraphReference>(InNode)) { FName NewSubGraphName = NewSubGraphNameMap[SubGraphNode->GetSerializedSubGraphName()]; SubGraphNode->InitializeSerializedSubGraphName(NewSubGraphName); } return InNode->SetGraphPositionDirect(SourceNodeGraphPosition + NodeOffset); });
954   Вызывает GetActionStack()->RunAction(DuplicateNodeAction)
957 Перебор — for (const TPair<FString, FString>& NewPair : NewNodePairs)
959   Вызывает GetActionStack()->RunAction<FOptimusNodeGraphAction_AddNodePair>(NewPair.Key, NewPair.Value)
966 Перебор — for (const TTuple<FString, FString>& LinkInfo: NodeLinks)
968   Объявляет — constexpr bool bCanFail = true;
969   Вызывает GetActionStack()->RunAction<FOptimusNodeGraphAction_AddLink>(LinkInfo.Key, LinkInfo.Value, bCanFail)
973 Возвращает true
```

<a id="sym-58523"></a>

## UOptimusNodeGraph::DuplicateNodes::__anon41cda7871502

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 945 · function

```
UOptimusNodeGraph::DuplicateNodes::__anon41cda7871502(UOptimusNode *InNode)
```

Лямбда AST · строки 945–952

```
944 Захват лямбды — [SourceNodeGraphPosition = Node->GraphPosition, NodeOffset, NewSubGraphNameMap]
946 Если (UOptimusNode_SubGraphReference* SubGraphNode = Cast<UOptimusNode_SubGraphReference>(InNode))
948   Объявляет — FName NewSubGraphName = NewSubGraphNameMap[SubGraphNode->GetSerializedSubGraphName()];
949   Вызывает SubGraphNode->InitializeSerializedSubGraphName(NewSubGraphName)
951 Возвращает InNode->SetGraphPositionDirect(SourceNodeGraphPosition + NodeOffset)
```

<a id="sym-58524"></a>

## UOptimusNodeGraph::AddLink

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 977 · function

```
bool UOptimusNodeGraph::AddLink(UOptimusNodePin * InNodeOutputPin,UOptimusNodePin * InNodeInputPin)
```

AST · строки 977–1016

```
979 Если (!InNodeOutputPin || !InNodeInputPin)
981   Возвращает false
984 Если (!InNodeOutputPin->CanCannect(InNodeInputPin))
987   Возвращает false
991 Если (InNodeOutputPin->GetDirection() == EOptimusNodePinDirection::Input)
993   Вызывает Swap(InNodeOutputPin, InNodeInputPin)
998 Объявляет — TArray<int32> PinLinks = GetAllLinkIndexesToPin(InNodeInputPin);
1001 Вызывает checkSlow(PinLinks.Num() <= 1)
1003 Объявляет — FOptimusCompoundAction* Action = new FOptimusCompoundAction;
1005 Перебор — for (int32 LinkIndex : PinLinks)
1007   Вызывает Action->AddSubAction<FOptimusNodeGraphAction_RemoveLink>(Links[LinkIndex])
1010 Объявляет — FOptimusNodeGraphAction_AddLink *AddLinkAction = new FOptimusNodeGraphAction_AddLink(InNodeOutputPin, InNodeInputPin);
1012 Вызывает Action->SetTitle(AddLinkAction->GetTitle())
1013 Вызывает Action->AddSubAction(AddLinkAction)
1015 Возвращает GetActionStack()->RunAction(Action)
```

<a id="sym-58525"></a>

## UOptimusNodeGraph::RemoveLink

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 1019 · function

```
bool UOptimusNodeGraph::RemoveLink(UOptimusNodePin * InNodeOutputPin,UOptimusNodePin * InNodeInputPin)
```

AST · строки 1019–1047

```
1021 Если (!InNodeOutputPin || !InNodeInputPin)
1023   Возвращает false
1027 Если (!ensure(InNodeOutputPin->GetDirection() != InNodeInputPin->GetDirection()))
1029   Возвращает false
1033 Если (InNodeOutputPin->GetDirection() == EOptimusNodePinDirection::Input)
1035   Вызывает Swap(InNodeOutputPin, InNodeInputPin)
1038 Перебор — for (UOptimusNodeLink* Link: Links)
1040   Если (Link->GetNodeOutputPin() == InNodeOutputPin && Link->GetNodeInputPin() == InNodeInputPin)
1042     Возвращает GetActionStack()->RunAction<FOptimusNodeGraphAction_RemoveLink>(Link)
1046 Возвращает false
```

<a id="sym-58526"></a>

## UOptimusNodeGraph::RemoveAllLinks

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 1050 · function

```
bool UOptimusNodeGraph::RemoveAllLinks(UOptimusNodePin * InNodePin)
```

AST · строки 1050–1079

```
1052 Если (!InNodePin)
1054   Возвращает false
1057 Объявляет — TArray<int32> LinksToRemove = GetAllLinkIndexesToPin(InNodePin);
1058 Если (LinksToRemove.Num() == 0)
1060   Возвращает false
1063 Объявляет — FOptimusCompoundAction* Action = new FOptimusCompoundAction;
1064 Если (LinksToRemove.Num() == 1)
1066   Вызывает Action->SetTitlef(TEXT("Remove Link"))
1068 Иначе
1070   Вызывает Action->SetTitlef(TEXT("Remove %d Links"), LinksToRemove.Num())
1073 Перебор — for (int32 LinkIndex : LinksToRemove)
1075   Вызывает Action->AddSubAction<FOptimusNodeGraphAction_RemoveLink>(Links[LinkIndex])
1078 Возвращает GetActionStack()->RunAction(Action)
```

<a id="sym-58527"></a>

## UOptimusNodeGraph::ConnectAdderPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 1081 · function

```
bool UOptimusNodeGraph::ConnectAdderPin(IOptimusNodeAdderPinProvider * InTargetNode,const IOptimusNodeAdderPinProvider::FAdderPinAction & InSelectedAction,UOptimusNodePin * InSourcePin)
```

AST · строки 1081–1120

```
1087 Объявляет — IOptimusNodeAdderPinProvider *AdderPinProvider = Cast<IOptimusNodeAdderPinProvider>(InTargetNode);
1089 Если (!AdderPinProvider)
1091   Возвращает false
1094 Если (!InSourcePin)
1096   Возвращает false
1099 Если (InSourcePin->GetDirection() == EOptimusNodePinDirection::Unknown)
1101   Возвращает false
1105 Объявляет — IOptimusNodeAdderPinProvider::FAdderPinAction FinalAction = InSelectedAction;
1109 Если (InSourcePin->GetDirection() == EOptimusNodePinDirection::Input)
1112   Объявляет — TArray<int32> PinLinks = GetAllLinkIndexesToPin(InSourcePin);
1113   Если (PinLinks.Num() > 0)
1115     Записывает в FinalAction.bCanAutoLink значение false
1119 Возвращает GetActionStack()->RunAction<FOptimusNodeGraphAction_ConnectAdderPin>(AdderPinProvider, FinalAction, InSourcePin)
```

<a id="sym-58528"></a>

## UOptimusNodeGraph::ConvertCustomKernelToFunction

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 1122 · function

```
UOptimusNode * UOptimusNodeGraph::ConvertCustomKernelToFunction(UOptimusNode * InCustomKernel)
```

AST · строки 1122–1173

```
1124 Объявляет — UOptimusNode_CustomComputeKernel* CustomKernelNode = Cast<UOptimusNode_CustomComputeKernel>(InCustomKernel);
1125 Если (!CustomKernelNode)
1127   Вызывает UE_LOGF(LogOptimusCore, Error, "%ls: Not a custom kernel node.", *InCustomKernel->GetName())
1128   Возвращает nullptr
1132 Если (CustomKernelNode->InputBindingArray.IsEmpty() || CustomKernelNode->OutputBindingArray.IsEmpty())
1134   Вызывает UE_LOGF(LogOptimusCore, Error, "%ls: Need at least one input binding and one output binding.", *CustomKernelNode->GetName())
1135   Возвращает nullptr
1139 Если (CustomKernelNode->GetDiagnosticLevel() == EOptimusDiagnosticLevel::Error)
1141   Вызывает UE_LOGF(LogOptimusCore, Error, "%ls: Node has an error on it.", *CustomKernelNode->GetName())
1142   Возвращает nullptr
1145 Объявляет — FOptimusCompoundAction *Action = new FOptimusCompoundAction(TEXT("Create Kernel Function"));
1149 Объявляет — TArray<TPair<FString, FString>> LinkPaths;
1150 Перебор — for (const int32 LinkIndex : GetAllLinkIndexesToNode(CustomKernelNode))
1152   Объявляет — UOptimusNodeLink* Link = Links[LinkIndex];
1153   Вызывает LinkPaths.Emplace(Link->GetNodeOutputPin()->GetPinPath(), Links[LinkIndex]->GetNodeInputPin()->GetPinPath())
1154   Вызывает Action->AddSubAction<FOptimusNodeGraphAction_RemoveLink>(Link)
1157 Вызывает Action->AddSubAction<FOptimusNodeGraphAction_RemoveNode>(CustomKernelNode)
1159 Объявляет — FOptimusNodeGraphAction_PackageKernelFunction* PackageNodeAction = new FOptimusNodeGraphAction_PackageKernelFunction(CustomKernelNode, CustomKernelNode->GetFName());
1160 Вызывает Action->AddSubAction(PackageNodeAction)
1162 Перебор — for (const TPair<FString, FString>& LinkInfo: LinkPaths)
1164   Вызывает Action->AddSubAction<FOptimusNodeGraphAction_AddLink>(LinkInfo.Key, LinkInfo.Value)
1167 Если (!GetActionStack()->RunAction(Action))
1169   Возвращает nullptr
1172 Возвращает PackageNodeAction->GetNode(GetActionStack()->GetGraphCollectionRoot())
```

<a id="sym-58529"></a>

## UOptimusNodeGraph::ConvertFunctionToCustomKernel

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 1176 · function

```
UOptimusNode * UOptimusNodeGraph::ConvertFunctionToCustomKernel(UOptimusNode * InKernelFunction)
```

AST · строки 1176–1213

```
1178 Объявляет — UOptimusNode_ComputeKernelFunction* KernelFunctionNode = Cast<UOptimusNode_ComputeKernelFunction>(InKernelFunction);
1179 Если (!KernelFunctionNode)
1181   Вызывает UE_LOGF(LogOptimusCore, Error, "%ls: Not a kernel function node.", *InKernelFunction->GetName())
1182   Возвращает nullptr
1185 Объявляет — FOptimusCompoundAction *Action = new FOptimusCompoundAction(TEXT("Unpack Kernel Function"));
1189 Объявляет — TArray<TPair<FString, FString>> LinkPaths;
1190 Перебор — for (const int32 LinkIndex : GetAllLinkIndexesToNode(KernelFunctionNode))
1192   Объявляет — UOptimusNodeLink* Link = Links[LinkIndex];
1193   Вызывает LinkPaths.Emplace(Link->GetNodeOutputPin()->GetPinPath(), Links[LinkIndex]->GetNodeInputPin()->GetPinPath())
1194   Вызывает Action->AddSubAction<FOptimusNodeGraphAction_RemoveLink>(Link)
1197 Вызывает Action->AddSubAction<FOptimusNodeGraphAction_RemoveNode>(KernelFunctionNode)
1199 Объявляет — FOptimusNodeGraphAction_UnpackageKernelFunction* UnpackageNodeAction = new FOptimusNodeGraphAction_UnpackageKernelFunction(KernelFunctionNode, KernelFunctionNode->GetFName());
1200 Вызывает Action->AddSubAction(UnpackageNodeAction)
1202 Перебор — for (const TPair<FString, FString>& LinkInfo: LinkPaths)
1204   Вызывает Action->AddSubAction<FOptimusNodeGraphAction_AddLink>(LinkInfo.Key, LinkInfo.Value)
1207 Если (!GetActionStack()->RunAction(Action))
1209   Возвращает nullptr
1212 Возвращает UnpackageNodeAction->GetNode(GetActionStack()->GetGraphCollectionRoot())
```

<a id="sym-58530"></a>

## UOptimusNodeGraph::CollapseNodesToFunction

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 1216 · function

```
UOptimusNode * UOptimusNodeGraph::CollapseNodesToFunction(const TArray<UOptimusNode * > & InNodes)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1216–1221

```
1220 Возвращает nullptr
```

<a id="sym-58531"></a>

## UOptimusNodeGraph::CollapseNodesToSubGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 1224 · function

```
UOptimusNode * UOptimusNodeGraph::CollapseNodesToSubGraph(const TArray<UOptimusNode * > & InNodes)
```

AST · строки 1224–1474

```
1229 Объявляет — TArray<UOptimusNode*> NodesToCollapse;
1230 Перебор — for (UOptimusNode* Node : InNodes)
1232   Если (Cast<IOptimusNonCollapsibleNode>(Node))
1234     Переходит к следующей итерации — continue;
1237   Вызывает NodesToCollapse.Add(Node)
1240 Объявляет — TArray<UOptimusNode*> NodesToDuplicate;
1241 Объявляет — TArray<UOptimusNodePair*> NodePairsToDuplicate;
1242 Объявляет — TArray<UOptimusNodeSubGraph*> SubGraphsToDuplicate;
1243 Вызывает GatherRelatedObjects(NodesToCollapse, NodesToDuplicate, NodePairsToDuplicate, SubGraphsToDuplicate)
1245 Объявляет — const TSet<UOptimusNode*> NodeSet(NodesToDuplicate);
1249 Объявляет — TArray<const UOptimusNodeLink*> InternalLinks;
1250 Объявляет — TArray<const UOptimusNodeLink*> InputLinks;
1251 Объявляет — TMap<const UOptimusNodeLink*, FName> EntryNodePinNames;
1252 Объявляет — TArray<const UOptimusNodeLink*> OutputLinks;
1253 Объявляет — TMap<const UOptimusNodeLink*, FName> ReturnNodePinNames;
1254 Объявляет — TArray<FOptimusParameterBinding> InputBindings;
1255 Объявляет — TArray<FOptimusParameterBinding> OutputBindings;
1257 Объявляет — TSet<FName> BindingNames;
1258 Вызывает BindingNames.Add(UOptimusNodeSubGraph::GraphDefaultComponentPinName)
1259 Объявляет — auto GetUniqueBindingName = [&BindingNames](FName InName) { FName NewName = InName; while (BindingNames.Contains(NewName)) { NewName.SetNumber(NewName.GetNumber() + 1); } return NewName; };
1271 Перебор — for (const UOptimusNodeLink* Link: Links)
1273   Объявляет — const bool bInputNodeInSet = NodeSet.Contains(Link->GetNodeInputPin()->GetOwningNode());
1274   Объявляет — const bool bOutputNodeInSet = NodeSet.Contains(Link->GetNodeOutputPin()->GetOwningNode());
1276   Если (bInputNodeInSet && bOutputNodeInSet)
1278     Вызывает InternalLinks.Add(Link)
1280   Иначе
1280     Если (bInputNodeInSet)
1282       Вызывает InputLinks.Add(Link)
1286       Объявляет — const UOptimusNodePin* InputPin = Link->GetNodeInputPin();
1287       Объявляет — FOptimusParameterBinding Binding;
1288       Записывает в Binding.Name значение GetUniqueBindingName(InputPin->GetFName())
1289       Если (!InputPin->IsGroupingPin())
1291         Записывает в Binding.DataType значение InputPin->GetDataType()
1292         Записывает в Binding.DataDomain значение InputPin->GetDataDomain()
1294       Иначе
1297         Записывает в Binding.DataType значение Link->GetNodeOutputPin()->GetDataType()
1298         Записывает в Binding.DataDomain значение Link->GetNodeOutputPin()->GetDataDomain()
1300       Вызывает InputBindings.Add(Binding)
1301       Вызывает BindingNames.Add(Binding.Name)
1302       Записывает в EntryNodePinNames.Add(Link) значение Binding.Name
1304     Иначе
1304       Если (bOutputNodeInSet)
1306         Вызывает OutputLinks.Add(Link)
1308         Объявляет — const UOptimusNodePin* OutputPin = Link->GetNodeOutputPin();
1309         Объявляет — FOptimusParameterBinding Binding;
1310         Записывает в Binding.Name значение GetUniqueBindingName(OutputPin->GetFName())
1311         Записывает в Binding.DataType значение OutputPin->GetDataType()
1312         Записывает в Binding.DataDomain значение OutputPin->GetDataDomain()
1313         Вызывает OutputBindings.Add(Binding)
1314         Вызывает BindingNames.Add(Binding.Name)
1315         Записывает в ReturnNodePinNames.Add(Link) значение Binding.Name
1319 Объявляет — TWeakPtr<FOptimusNodeGraphAction_AddNode> WeakAddSubGraphRefNodeAction;
1323 Объявляет — FOptimusActionScope ActionScope(*GetActionStack(), TEXT("Collapse Nodes to Sub-graph"));
1325 Объявляет — FName SubGraphName = DefaultSubGraphName;
1326 Записывает в SubGraphName значение Optimus::GetUniqueNameForScope(this, SubGraphName)
1328 Объявляет — FOptimusNodeGraphAction_AddGraph* CreateGraph = new FOptimusNodeGraphAction_AddGraph( GetCollectionPath(), EOptimusNodeGraphType::SubGraph, SubGraphName, INDEX_NONE, [InputBindings, OutputBindings](UOptimusNodeGraph* InGraph) -> bool { UOptimusNodeSubGraph* SubGraph = Cast<UOptimusNodeSubGraph>(InGraph); SubGraph->InputBindings = InputBindings; SubGraph->OutputBindings = OutputBindings; return true; });
1337 Вызывает GetActionStack()->RunAction(CreateGraph)
1339 Объявляет — FString SubGraphPath = ConstructSubGraphPath(SubGraphName.ToString());
1342 Объявляет — FBox2D NodeBox(ForceInit);
1343 Перебор — for (const UOptimusNode* Node: NodesToDuplicate)
1345   Обновляет NodeBox операцией += с Node->GetGraphPosition()
1348 Вызывает GetActionStack()->RunAction<FOptimusNodeGraphAction_AddNode>( SubGraphPath, UOptimusNode_GraphTerminal::StaticClass(), UOptimusNode_GraphTerminal::EntryNodeName, [NodeBox](UOptimusNode* InNode) { UOptimusNode_GraphTerminal* EntryNode = Cast<UOptimusNode_GraphTerminal>(InNode); EntryNode->TerminalType = EOptimusTerminalType::Entry; return EntryNode->SetGraphPositionDirect({NodeBox.Min.X - 450.0f, NodeBox.GetCenter().Y}); })
1357 Вызывает GetActionStack()->RunAction<FOptimusNodeGraphAction_AddNode>( SubGraphPath, UOptimusNode_GraphTerminal::StaticClass(), UOptimusNode_GraphTerminal::ReturnNodeName, [NodeBox](UOptimusNode* InNode) { UOptimusNode_GraphTerminal* ReturnNode = Cast<UOptimusNode_GraphTerminal>(InNode); ReturnNode->TerminalType = EOptimusTerminalType::Return; return ReturnNode->SetGraphPositionDirect({NodeBox.Max.X + 750.0f, NodeBox.GetCenter().Y}); })
1366 Перебор — for (UOptimusNodeSubGraph* SubGraphToDuplicate: SubGraphsToDuplicate)
1368   Вызывает DuplicateSubGraph(GetActionStack(), SubGraphPath, SubGraphToDuplicate, SubGraphToDuplicate->GetFName())
1372 Перебор — for (UOptimusNode* Node: NodesToDuplicate)
1374   Вызывает GetActionStack()->RunAction<FOptimusNodeGraphAction_DuplicateNode>( SubGraphPath, Node, Node->GetFName(), [](UOptimusNode*) { return true; })
1381 Объявляет — TArray<TPair<FString, FString>> NewNodePairs;
1382 Перебор — for (const UOptimusNodePair* NodePair : NodePairsToDuplicate)
1385   Объявляет — const UOptimusNode *FirstNode = NodePair->GetFirst();
1386   Объявляет — const UOptimusNode *SecondNode = NodePair->GetSecond();
1388   Объявляет — FString NewFirstNodePath = ConstructPath(SubGraphPath, FirstNode->GetName(), {});
1389   Объявляет — FString NewSecondNodePath = ConstructPath(SubGraphPath, SecondNode->GetName(), {});
1391   Вызывает NewNodePairs.Add({NewFirstNodePath, NewSecondNodePath})
1394 Перебор — for (const TPair<FString, FString>& NewPair : NewNodePairs)
1396   Вызывает GetActionStack()->RunAction<FOptimusNodeGraphAction_AddNodePair>(NewPair.Key, NewPair.Value)
1400 Объявляет — FName GraphNodeRefName = DefaultSubGraphRefNodeName;
1401 Записывает в GraphNodeRefName значение Optimus::GetUniqueNameForScope(this, GraphNodeRefName)
1405 Объявляет — FOptimusCompoundAction* AddSubGraphRefNodeWrapperAction = new FOptimusCompoundAction;
1406 Записывает в WeakAddSubGraphRefNodeAction значение AddSubGraphRefNodeWrapperAction->AddSubAction<FOptimusNodeGraphAction_AddNode>( GetCollectionPath(), UOptimusNode_SubGraphReference::StaticClass(), GraphNodeRefName, [NodeBox, SubGraphName](UOptimusNode* InNode) { UOptimusNode_SubGraphReference* SubGraphNode = Cast<UOptimusNode_SubGraphReference>(InNode); SubGraphNode->InitializeSerializedSubGraphName(SubGraphName); return SubGraphNode->SetGraphPositionDirect(NodeBox.GetCenter()); })
1415 Вызывает GetActionStack()->RunAction(AddSubGraphRefNodeWrapperAction)
1421 Вызывает RemoveNodes(NodesToDuplicate)
1425 Перебор — for (const UOptimusNodeLink* Link: InternalLinks)
1427   Объявляет — FString NodeOutputPinPath = FString::Printf(TEXT("%s/%s.%s"), *SubGraphPath, *Link->NodeOutputPin->GetOwningNode()->GetName(), *Link->NodeOutputPin->GetUniqueName().ToString());
1429   Объявляет — FString NodeInputPinPath = FString::Printf(TEXT("%s/%s.%s"), *SubGraphPath, *Link->NodeInputPin->GetOwningNode()->GetName(), *Link->NodeInputPin->GetUniqueName().ToString());
1431   Вызывает GetActionStack()->RunAction<FOptimusNodeGraphAction_AddLink>(NodeOutputPinPath, NodeInputPinPath)
1433 Перебор — for (const UOptimusNodeLink* Link: InputLinks)
1435   Объявляет — FString EntryNodePinName = EntryNodePinNames[Link].ToString();
1437   Объявляет — FString NodeOutputPinPath = ConstructPath(SubGraphPath, UOptimusNode_GraphTerminal::EntryNodeName.ToString(), EntryNodePinName);
1438   Объявляет — FString NodeInputPinPath = FString::Printf(TEXT("%s/%s.%s"), *SubGraphPath, *Link->NodeInputPin->GetOwningNode()->GetName(), *Link->NodeInputPin->GetUniqueName().ToString());
1440   Вызывает GetActionStack()->RunAction<FOptimusNodeGraphAction_AddLink>(NodeOutputPinPath, NodeInputPinPath)
1442   Записывает в NodeOutputPinPath значение Link->NodeOutputPin->GetPinPath()
1443   Записывает в NodeInputPinPath значение FString::Printf(TEXT("%s/%s.%s"), *GetCollectionPath(), *GraphNodeRefName.ToString(), *EntryNodePinName)
1445   Вызывает GetActionStack()->RunAction<FOptimusNodeGraphAction_AddLink>(NodeOutputPinPath, NodeInputPinPath)
1447 Перебор — for (const UOptimusNodeLink* Link: OutputLinks)
1449   Объявляет — FString ReturnNodePinName = ReturnNodePinNames[Link].ToString();
1452   Объявляет — FString NodeOutputPinPath = FString::Printf(TEXT("%s/%s.%s"), *SubGraphPath, *Link->NodeOutputPin->GetOwningNode()->GetName(), *Link->NodeOutputPin->GetUniqueName().ToString());
1454   Объявляет — FString NodeInputPinPath = ConstructPath(SubGraphPath, UOptimusNode_GraphTerminal::ReturnNodeName.ToString(), ReturnNodePinName);
1456   Вызывает GetActionStack()->RunAction<FOptimusNodeGraphAction_AddLink>(NodeOutputPinPath, NodeInputPinPath)
1458   Записывает в NodeOutputPinPath значение FString::Printf(TEXT("%s/%s.%s"), *GetCollectionPath(), *GraphNodeRefName.ToString(), *ReturnNodePinName)
1460   Записывает в NodeInputPinPath значение Link->NodeInputPin->GetPinPath()
1461   Вызывает GetActionStack()->RunAction<FOptimusNodeGraphAction_AddLink>(NodeOutputPinPath, NodeInputPinPath)
1467 Если (WeakAddSubGraphRefNodeAction.IsValid())
1469   Объявляет — IOptimusPathResolver* PathResolver = GetPathResolver();
1470   Возвращает WeakAddSubGraphRefNodeAction.Pin()->GetNode(PathResolver)
1473 Возвращает nullptr
```

<a id="sym-58532"></a>

## UOptimusNodeGraph::CollapseNodesToSubGraph::__anon41cda7871602

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 1260 · function

```
UOptimusNodeGraph::CollapseNodesToSubGraph::__anon41cda7871602(FName InName)
```

Лямбда AST · строки 1260–1268

```
1259 Захват лямбды — [&BindingNames]
1261 Объявляет — FName NewName = InName;
1262 Цикл с условием — while (BindingNames.Contains(NewName))
1264   Вызывает NewName.SetNumber(NewName.GetNumber() + 1)
1267 Возвращает NewName
```

<a id="sym-58533"></a>

## UOptimusNodeGraph::CollapseNodesToSubGraph::__anon41cda7871702

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 1331 · function

```
bool UOptimusNodeGraph::CollapseNodesToSubGraph::__anon41cda7871702(UOptimusNodeGraph* InGraph)
```

Лямбда AST · строки 1331–1336

```
1330 Захват лямбды — [InputBindings, OutputBindings]
1332 Объявляет — UOptimusNodeSubGraph* SubGraph = Cast<UOptimusNodeSubGraph>(InGraph);
1333 Записывает в SubGraph->InputBindings значение InputBindings
1334 Записывает в SubGraph->OutputBindings значение OutputBindings
1335 Возвращает true
```

<a id="sym-58534"></a>

## UOptimusNodeGraph::CollapseNodesToSubGraph::__anon41cda7871802

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 1351 · function

```
UOptimusNodeGraph::CollapseNodesToSubGraph::__anon41cda7871802(UOptimusNode* InNode)
```

Лямбда AST · строки 1351–1355

```
1350 Захват лямбды — [NodeBox]
1352 Объявляет — UOptimusNode_GraphTerminal* EntryNode = Cast<UOptimusNode_GraphTerminal>(InNode);
1353 Записывает в EntryNode->TerminalType значение EOptimusTerminalType::Entry
1354 Возвращает EntryNode->SetGraphPositionDirect({NodeBox.Min.X - 450.0f, NodeBox.GetCenter().Y})
```

<a id="sym-58535"></a>

## UOptimusNodeGraph::CollapseNodesToSubGraph::__anon41cda7871902

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 1360 · function

```
UOptimusNodeGraph::CollapseNodesToSubGraph::__anon41cda7871902(UOptimusNode* InNode)
```

Лямбда AST · строки 1360–1364

```
1359 Захват лямбды — [NodeBox]
1361 Объявляет — UOptimusNode_GraphTerminal* ReturnNode = Cast<UOptimusNode_GraphTerminal>(InNode);
1362 Записывает в ReturnNode->TerminalType значение EOptimusTerminalType::Return
1363 Возвращает ReturnNode->SetGraphPositionDirect({NodeBox.Max.X + 750.0f, NodeBox.GetCenter().Y})
```

<a id="sym-58536"></a>

## UOptimusNodeGraph::CollapseNodesToSubGraph::__anon41cda7871a02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 1376 · function

```
UOptimusNodeGraph::CollapseNodesToSubGraph::__anon41cda7871a02(UOptimusNode*)
```

Лямбда AST · строки 1376–1378

```
1375 Захват лямбды — []
1377 Возвращает true
```

<a id="sym-58537"></a>

## UOptimusNodeGraph::CollapseNodesToSubGraph::__anon41cda7871b02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 1409 · function

```
UOptimusNodeGraph::CollapseNodesToSubGraph::__anon41cda7871b02(UOptimusNode* InNode)
```

Лямбда AST · строки 1409–1413

```
1408 Захват лямбды — [NodeBox, SubGraphName]
1410 Объявляет — UOptimusNode_SubGraphReference* SubGraphNode = Cast<UOptimusNode_SubGraphReference>(InNode);
1411 Вызывает SubGraphNode->InitializeSerializedSubGraphName(SubGraphName)
1412 Возвращает SubGraphNode->SetGraphPositionDirect(NodeBox.GetCenter())
```

<a id="sym-58538"></a>

## UOptimusNodeGraph::ExpandCollapsedNodes

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 1477 · function

```
TArray<UOptimusNode * > UOptimusNodeGraph::ExpandCollapsedNodes(UOptimusNode * InGraphReferenceNode)
```

AST · строки 1477–1713

```
1481 Объявляет — const bool bIsFunction = IsFunctionReference(InGraphReferenceNode);
1482 Объявляет — const bool bIsSubGraph = IsSubGraphReference(InGraphReferenceNode);
1483 Если (!bIsFunction && !bIsSubGraph)
1485   Возвращает {}
1488 Объявляет — TArray<UOptimusNodeLink*> ExternalLinks;
1490 Перебор — for (const int32 LinkIndex : GetAllLinkIndexesToNode(InGraphReferenceNode))
1492   Вызывает ExternalLinks.Add(Links[LinkIndex])
1498 Объявляет — FVector2D ExpandLocation = InGraphReferenceNode->GetGraphPosition();
1500 Объявляет — TArray<TPair<UOptimusNode*, FVector2D>> NodePositionInfos;
1501 Перебор — for (UOptimusNode* Node : Nodes)
1503   Если (Node == InGraphReferenceNode)
1505     Переходит к следующей итерации — continue;
1508   Вызывает NodePositionInfos.Add({Node, Node->GetGraphPosition() - InGraphReferenceNode->GetGraphPosition()})
1512 Объявляет — IOptimusNodeSubGraphReferencer* AsReferencerNode = Cast<IOptimusNodeSubGraphReferencer>(InGraphReferenceNode);
1513 Объявляет — IOptimusNodePinRouter* AsRouterNode = Cast<IOptimusNodePinRouter>(InGraphReferenceNode);
1515 Если (AsReferencerNode && AsRouterNode)
1517   Объявляет — UOptimusNodeSubGraph* SubGraph = AsReferencerNode->GetReferencedSubGraph();
1519   Объявляет — TArray<UOptimusNode*> NodesToConsider= SubGraph->Nodes;
1521   Вызывает NodesToConsider.RemoveAll([](const UOptimusNode* InNode) { return Cast<UOptimusNode_GraphTerminal>(InNode); })
1526   Объявляет — TArray<UOptimusNode*> NodesToDuplicate;
1527   Объявляет — TArray<UOptimusNodePair*> NodePairsToDuplicate;
1528   Объявляет — TArray<UOptimusNodeSubGraph*> SubGraphsToDuplicate;
1530   Вызывает GatherRelatedObjects(NodesToConsider, NodesToDuplicate, NodePairsToDuplicate, SubGraphsToDuplicate)
1533   Объявляет — Optimus::FUniqueNameGenerator UniqueNameGenerator(this);
1535   Операция — using FloatType = decltype(FVector2D::X);
1536   Объявляет — FVector2D TopLeft{std::numeric_limits<FloatType>::max()};
1537   Объявляет — FVector2D BotRight{std::numeric_limits<FloatType>::lowest()};
1538   Объявляет — FVector2D HalfBoundSize;
1539   Объявляет — FVector2D Center;
1540   Объявляет — TMap<UOptimusNode*, FName> NewNodeNameMap;
1541   Перебор — for (UOptimusNode* Node: NodesToDuplicate)
1543     Записывает в TopLeft значение FVector2D::Min(TopLeft, Node->GraphPosition)
1544     Записывает в BotRight значение FVector2D::Max(BotRight, Node->GraphPosition)
1545     Вызывает NewNodeNameMap.Add(Node, UniqueNameGenerator.GetUniqueName(Node->GetFName()))
1548   Записывает в HalfBoundSize значение (BotRight - TopLeft )/2 + FVector2D(100, 100)
1549   Записывает в Center значение (BotRight + TopLeft) / 2
1551   Объявляет — const FString CurrentGraphPath = GetCollectionPath();
1553   Объявляет — TArray<TPair<FString, FString>> NewNodePairs;
1554   Перебор — for (const UOptimusNodePair* NodePair : NodePairsToDuplicate)
1557     Объявляет — const UOptimusNode *FirstNode = NodePair->GetFirst();
1558     Объявляет — const UOptimusNode *SecondNode = NodePair->GetSecond();
1560     Если (ensure(NewNodeNameMap.Contains(FirstNode) && NewNodeNameMap.Contains(SecondNode)))
1562       Объявляет — FString NewFirstNodePath = ConstructPath(CurrentGraphPath, NewNodeNameMap[FirstNode].ToString(), {});
1563       Объявляет — FString NewSecondNodePath = ConstructPath(CurrentGraphPath, NewNodeNameMap[SecondNode].ToString(), {});
1565       Вызывает NewNodePairs.Add({NewFirstNodePath, NewSecondNodePath})
1570   Объявляет — TMap<FName , FName> NewSubGraphNameMap;
1571   Перебор — for (UOptimusNodeSubGraph* SubGraphToDuplicate : SubGraphsToDuplicate)
1573     Вызывает NewSubGraphNameMap.Add(SubGraphToDuplicate->GetFName(), UniqueNameGenerator.GetUniqueName(SubGraphToDuplicate->GetFName()))
1576   Объявляет — TArray<TPair<FString, FString>> LinksToAdd;
1579   Объявляет — auto CollectLink = [&LinksToAdd, CurrentGraphPath, AsRouterNode, NewNodeNameMap](UOptimusNodePin* InReferenceNodePin) { const FOptimusRoutedNodePin PinCounterpart = AsRouterNode->GetPinCounterpart(InReferenceNodePin, {}); for (const UOptimusNodePin* ExternalPin : InReferenceNodePin->GetConnectedPins()) { FString ExternalPinPath = ExternalPin->GetPinPath(); for (const UOptimusNodePin* InternalPin : PinCounterpart.NodePin->GetConnectedPins()) { const UOptimusNode* InternalNode = InternalPin->GetOwningNode(); FString InternalPinPath = ConstructPath(CurrentGraphPath, NewNodeNameMap[InternalNode].ToString(), InternalPin->GetUniqueName().ToString()); if (ExternalPin->GetDirection() == EOptimusNodePinDirection::Output) { LinksToAdd.Add({ExternalPinPath, InternalPinPath}); } else { LinksToAdd.Add({InternalPinPath, ExternalPinPath}); } } } };
1604   Перебор — for (UOptimusNodePin* Pin : InGraphReferenceNode->GetPins())
1606     Вызывает CollectLink(Pin)
1610   Объявляет — TArray<UOptimusNodePin*> ExternalComponentPins = AsReferencerNode->GetDefaultComponentBindingPin()->GetConnectedPins();
1611   Если (ExternalComponentPins.Num() > 0)
1613     Объявляет — UOptimusNodePin* ExternalComponentPin = ExternalComponentPins[0];
1614     Вызывает check(ExternalComponentPin->GetDirection() == EOptimusNodePinDirection::Output)
1616     Объявляет — FString ExternalPinPath = ExternalComponentPin->GetPinPath();
1618     Перебор — for (UOptimusNode* Node : SubGraph->Nodes)
1620       Если (IOptimusComponentBindingReceiver* ComponentReceiver = Cast<IOptimusComponentBindingReceiver>(Node))
1622         Объявляет — TArray<UOptimusNodePin*> UnconnectedComponentPin = ComponentReceiver->GetUnconnectedComponentPins();
1623         Перебор — for (const UOptimusNodePin* InternalPin : UnconnectedComponentPin)
1625           Вызывает check(InternalPin->GetDirection() ==EOptimusNodePinDirection::Input)
1627           Объявляет — FString InternalPinPath = ConstructPath(CurrentGraphPath, NewNodeNameMap[Node].ToString(), InternalPin->GetUniqueName().ToString());
1629           Вызывает LinksToAdd.Add({ExternalPinPath, InternalPinPath})
1635   Объявляет — TArray<UOptimusNodeLink*> InternalLinks = SubGraph->Links;
1636   Вызывает InternalLinks.RemoveAll([](const UOptimusNodeLink* InLink) { return (Cast<UOptimusNode_GraphTerminal>(InLink->NodeInputPin->GetOwningNode()) || Cast<UOptimusNode_GraphTerminal>(InLink->NodeOutputPin->GetOwningNode())); })
1642   Перебор — for (UOptimusNodeLink* InternalLink : InternalLinks)
1644     Объявляет — const UOptimusNodePin* OutputPin = InternalLink->GetNodeOutputPin();
1645     Объявляет — const UOptimusNode* OutputNode = OutputPin->GetOwningNode();
1646     Объявляет — const UOptimusNodePin* InputPin = InternalLink->GetNodeInputPin();
1647     Объявляет — const UOptimusNode* InputNode = InputPin->GetOwningNode();
1649     Вызывает LinksToAdd.Add({ ConstructPath(CurrentGraphPath, NewNodeNameMap[OutputNode].ToString(), OutputPin->GetUniqueName().ToString()), ConstructPath(CurrentGraphPath, NewNodeNameMap[InputNode].ToString(), InputPin->GetUniqueName().ToString()) })
1655   Объявляет — FOptimusActionScope ActionScope(*GetActionStack(), TEXT("Expand Collapsed Nodes"));
1657   Перебор — for (TPair<UOptimusNode*, FVector2D> NodePositionInfo: NodePositionInfos)
1659     Объявляет — FVector2D Offset = NodePositionInfo.Value.GetSignVector() * HalfBoundSize;
1661     Вызывает GetActionStack()->RunAction<FOptimusNodeAction_MoveNode>(NodePositionInfo.Key, NodePositionInfo.Key->GetGraphPosition() + Offset)
1664   Перебор — for (UOptimusNodeSubGraph* SubGraphToDuplicate : SubGraphsToDuplicate)
1666     Вызывает DuplicateSubGraph(GetActionStack(), CurrentGraphPath, SubGraphToDuplicate, NewSubGraphNameMap[SubGraphToDuplicate->GetFName()])
1671   Объявляет — FOptimusCompoundAction *PreDuplicateRequirementAction = new FOptimusCompoundAction;
1674   Перебор — for (UOptimusNode* Node: NodesToDuplicate)
1676     Вызывает Node->PreDuplicateRequirementActions(this, PreDuplicateRequirementAction)
1678   Вызывает GetActionStack()->RunAction(PreDuplicateRequirementAction)
1682   Перебор — for (UOptimusNode* Node: NodesToDuplicate)
1684     Вызывает GetActionStack()->RunAction<FOptimusNodeGraphAction_DuplicateNode>( GetCollectionPath(), Node, NewNodeNameMap[Node], [SourceNodeGraphPosition = Node->GraphPosition, Center, ExpandLocation, NewSubGraphNameMap](UOptimusNode *InNode) { if (UOptimusNode_SubGraphReference* SubGraphNode = Cast<UOptimusNode_SubGraphReference>(InNode)) { FName NewSubGraphName = NewSubGraphNameMap[SubGraphNode->GetSerializedSubGraphName()]; SubGraphNode->InitializeSerializedSubGraphName(NewSubGraphName); } InNode->SetGraphPositionDirect(SourceNodeGraphPosition - Center + ExpandLocation); return true; })
1699   Вызывает RemoveNode(InGraphReferenceNode)
1701   Перебор — for (const TPair<FString, FString>& NewPair : NewNodePairs)
1703     Вызывает GetActionStack()->RunAction<FOptimusNodeGraphAction_AddNodePair>(NewPair.Key, NewPair.Value)
1706   Перебор — for (const TPair<FString, FString>& NewLink : LinksToAdd)
1708     Вызывает GetActionStack()->RunAction<FOptimusNodeGraphAction_AddLink>(NewLink.Key, NewLink.Value)
1712 Возвращает {}
```

<a id="sym-58539"></a>

## UOptimusNodeGraph::ExpandCollapsedNodes::__anon41cda7871c02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 1522 · function

```
UOptimusNodeGraph::ExpandCollapsedNodes::__anon41cda7871c02(const UOptimusNode* InNode)
```

Лямбда AST · строки 1522–1524

```
1521 Захват лямбды — []
1523 Возвращает Cast<UOptimusNode_GraphTerminal>(InNode)
```

<a id="sym-58540"></a>

## UOptimusNodeGraph::ExpandCollapsedNodes::__anon41cda7871d02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 1580 · function

```
UOptimusNodeGraph::ExpandCollapsedNodes::__anon41cda7871d02(UOptimusNodePin* InReferenceNodePin)
```

Лямбда AST · строки 1580–1602

```
1579 Захват лямбды — [&LinksToAdd, CurrentGraphPath, AsRouterNode, NewNodeNameMap]
1581 Объявляет — const FOptimusRoutedNodePin PinCounterpart = AsRouterNode->GetPinCounterpart(InReferenceNodePin, {});
1583 Перебор — for (const UOptimusNodePin* ExternalPin : InReferenceNodePin->GetConnectedPins())
1585   Объявляет — FString ExternalPinPath = ExternalPin->GetPinPath();
1587   Перебор — for (const UOptimusNodePin* InternalPin : PinCounterpart.NodePin->GetConnectedPins())
1589     Объявляет — const UOptimusNode* InternalNode = InternalPin->GetOwningNode();
1590     Объявляет — FString InternalPinPath = ConstructPath(CurrentGraphPath, NewNodeNameMap[InternalNode].ToString(), InternalPin->GetUniqueName().ToString());
1592     Если (ExternalPin->GetDirection() == EOptimusNodePinDirection::Output)
1594       Вызывает LinksToAdd.Add({ExternalPinPath, InternalPinPath})
1596     Иначе
1598       Вызывает LinksToAdd.Add({InternalPinPath, ExternalPinPath})
```

<a id="sym-58541"></a>

## UOptimusNodeGraph::ExpandCollapsedNodes::__anon41cda7871e02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 1637 · function

```
UOptimusNodeGraph::ExpandCollapsedNodes::__anon41cda7871e02(const UOptimusNodeLink* InLink)
```

Лямбда AST · строки 1637–1640

```
1636 Захват лямбды — []
1638 Возвращает (Cast<UOptimusNode_GraphTerminal>(InLink->NodeInputPin->GetOwningNode()) || Cast<UOptimusNode_GraphTerminal>(InLink->NodeOutputPin->GetOwningNode()))
```

<a id="sym-58542"></a>

## UOptimusNodeGraph::ExpandCollapsedNodes::__anon41cda7871f02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 1687 · function

```
UOptimusNodeGraph::ExpandCollapsedNodes::__anon41cda7871f02(UOptimusNode *InNode)
```

Лямбда AST · строки 1687–1695

```
1686 Захват лямбды — [SourceNodeGraphPosition = Node->GraphPosition, Center, ExpandLocation, NewSubGraphNameMap]
1688 Если (UOptimusNode_SubGraphReference* SubGraphNode = Cast<UOptimusNode_SubGraphReference>(InNode))
1690   Объявляет — FName NewSubGraphName = NewSubGraphNameMap[SubGraphNode->GetSerializedSubGraphName()];
1691   Вызывает SubGraphNode->InitializeSerializedSubGraphName(NewSubGraphName)
1693 Вызывает InNode->SetGraphPositionDirect(SourceNodeGraphPosition - Center + ExpandLocation)
1694 Возвращает true
```

<a id="sym-58543"></a>

## UOptimusNodeGraph::ConvertToFunction

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 1715 · function

```
bool UOptimusNodeGraph::ConvertToFunction(UOptimusNode * InSubGraphNode)
```

AST · строки 1715–1946

```
1717 Объявляет — const bool bIsSubGraph = IsSubGraphReference(InSubGraphNode);
1718 Если (!bIsSubGraph)
1720   Возвращает false
1723 Объявляет — UOptimusNode_SubGraphReference* SubGraphNode = CastChecked<UOptimusNode_SubGraphReference>(InSubGraphNode);
1724 Объявляет — UOptimusNodeSubGraph* SubGraph = SubGraphNode->GetReferencedSubGraph();
1726 Объявляет — UOptimusDeformer* Deformer = Cast<UOptimusDeformer>(GetCollectionRoot());
1727 Если (!ensure(Deformer))
1729   Возвращает false
1732 Объявляет — IOptimusPathResolver* PathResolver = GetPathResolver();
1737 Объявляет — FName FunctionName = TEXT("NewFunction");
1738 Записывает в FunctionName значение Optimus::GetUniqueNameForScope(Deformer, FunctionName)
1740 Объявляет — const FString FunctionGraphPath = GetFunctionGraphCollectionPath(FunctionName.ToString());
1741 Объявляет — UOptimusNode_GraphTerminal* SubGraphEntryNode = SubGraph->GetTerminalNode(EOptimusTerminalType::Entry);
1742 Объявляет — UOptimusNode_GraphTerminal* SubGraphReturnNode = SubGraph->GetTerminalNode(EOptimusTerminalType::Return);
1743 Объявляет — const FVector2D EntryNodePosition = SubGraphEntryNode->GetGraphPosition();
1744 Объявляет — const FVector2D ReturnNodePosition = SubGraphReturnNode->GetGraphPosition();
1745 Объявляет — const FVector2D ReferenceNodePosition = SubGraphNode->GetGraphPosition();
1746 Объявляет — const FName FunctionNodeName = Optimus::GetUniqueNameForScope(this, TEXT("FunctionReferenceNode"));
1747 Объявляет — const FString FunctionNodeNameString = FunctionNodeName.ToString();
1748 Объявляет — const FString CurrentGraphPath = GetCollectionPath();
1750 Объявляет — TMap<FString, TArray<FString>> ExternalLinksToAdd;
1752 Перебор — for (UOptimusNodeLink* Link : GetAllLinks())
1754   Если (Link->GetNodeInputPin()->GetOwningNode() == SubGraphNode)
1756     Объявляет — FString FunctionNodeInputPinPath = ConstructPath( CurrentGraphPath, FunctionNodeNameString, Link->GetNodeInputPin()->GetUniqueName().ToString() );
1762     Объявляет — FString ExistingOutputPinPath = Link->GetNodeOutputPin()->GetPinPath();
1763     Вызывает ExternalLinksToAdd.FindOrAdd(ExistingOutputPinPath).Add(FunctionNodeInputPinPath)
1765   Иначе
1765     Если (Link->GetNodeOutputPin()->GetOwningNode() == SubGraphNode)
1767       Объявляет — FString FunctionNodeOutputPinPath = ConstructPath( CurrentGraphPath, FunctionNodeNameString, Link->GetNodeOutputPin()->GetUniqueName().ToString() );
1773       Объявляет — FString ExistingInputPinPath = Link->GetNodeInputPin()->GetPinPath();
1774       Вызывает ExternalLinksToAdd.FindOrAdd(FunctionNodeOutputPinPath).Add(ExistingInputPinPath)
1778 Объявляет — TMap<FString, TArray<FString>> InternalLinksToAdd;
1780 Перебор — for (UOptimusNodeLink* Link : SubGraph->GetAllLinks())
1782   Если (Link->GetNodeInputPin()->GetOwningNode() == SubGraphReturnNode)
1784     Объявляет — FString ReturnNodeInputPinPath = ConstructPath( FunctionGraphPath, UOptimusNode_GraphTerminal::ReturnNodeName.ToString(), Link->GetNodeInputPin()->GetUniqueName().ToString() );
1790     Объявляет — FString InternalNodeOutputPinPath = ConstructPath( FunctionGraphPath, Link->GetNodeOutputPin()->GetOwningNode()->GetName(), Link->GetNodeOutputPin()->GetUniqueName().ToString() );
1796     Вызывает InternalLinksToAdd.FindOrAdd(InternalNodeOutputPinPath).Add(ReturnNodeInputPinPath)
1798   Иначе
1798     Если (Link->GetNodeOutputPin()->GetOwningNode() == SubGraphEntryNode)
1800       Объявляет — FString EntryNodeOutputPinPath = ConstructPath( FunctionGraphPath, UOptimusNode_GraphTerminal::EntryNodeName.ToString(), Link->GetNodeOutputPin()->GetUniqueName().ToString() );
1806       Объявляет — FString InternalNodeInputPinPath = ConstructPath( FunctionGraphPath, Link->GetNodeInputPin()->GetOwningNode()->GetName(), Link->GetNodeInputPin()->GetUniqueName().ToString() );
1811       Вызывает InternalLinksToAdd.FindOrAdd(EntryNodeOutputPinPath).Add(InternalNodeInputPinPath)
1813     Иначе
1815       Объявляет — FString OutputPinPath = ConstructPath( FunctionGraphPath, Link->GetNodeOutputPin()->GetOwningNode()->GetName(), Link->GetNodeOutputPin()->GetUniqueName().ToString() );
1821       Объявляет — FString InputPinPath = ConstructPath( FunctionGraphPath, Link->GetNodeInputPin()->GetOwningNode()->GetName(), Link->GetNodeInputPin()->GetUniqueName().ToString() );
1827       Вызывает InternalLinksToAdd.FindOrAdd(OutputPinPath).Add(InputPinPath)
1832 Объявляет — TArray<UOptimusNode*> SubGraphNodes = SubGraph->GetAllNodes();
1834 Вызывает SubGraphNodes.RemoveAll([](UOptimusNode* InNode) { return Cast<UOptimusNode_GraphTerminal>(InNode) != nullptr; })
1839 Объявляет — TArray<UOptimusNode*> NodesToDuplicate;
1840 Объявляет — TArray<UOptimusNodePair*> NodePairsToDuplicate;
1841 Объявляет — TArray<UOptimusNodeSubGraph* > SubGraphsToDuplicate;
1842 Вызывает GatherRelatedObjects(SubGraphNodes, NodesToDuplicate, NodePairsToDuplicate, SubGraphsToDuplicate)
1844 Объявляет — TArray<TPair<FString, FString>> NewNodePairs;
1845 Перебор — for (const UOptimusNodePair* NodePair : NodePairsToDuplicate)
1848   Объявляет — const UOptimusNode *FirstNode = NodePair->GetFirst();
1849   Объявляет — const UOptimusNode *SecondNode = NodePair->GetSecond();
1851   Объявляет — FString NewFirstNodePath = ConstructPath(FunctionGraphPath, FirstNode->GetName(), {});
1852   Объявляет — FString NewSecondNodePath = ConstructPath(FunctionGraphPath, SecondNode->GetName(), {});
1854   Вызывает NewNodePairs.Add({NewFirstNodePath, NewSecondNodePath})
1858 Вызывает FOptimusActionScope(*GetActionStack(), TEXT("Convert To Function"))
1859 Вызывает GetActionStack()->RunAction<FOptimusNodeGraphAction_AddGraph>(Deformer->GetCollectionPath(), EOptimusNodeGraphType::Function, FunctionName, INDEX_NONE, [SubGraph](UOptimusNodeGraph* InGraph) { UOptimusFunctionNodeGraph* FunctionGraph = CastChecked<UOptimusFunctionNodeGraph>(InGraph); FunctionGraph->InputBindings = SubGraph->InputBindings; FunctionGraph->OutputBindings = SubGraph->OutputBindings; FunctionGraph->Init(); return true; })
1869 Вызывает GetActionStack()->RunAction<FOptimusNodeGraphAction_AddNode>( FunctionGraphPath, UOptimusNode_GraphTerminal::StaticClass(), UOptimusNode_GraphTerminal::EntryNodeName, [EntryNodePosition](UOptimusNode* InNode) { UOptimusNode_GraphTerminal* EntryNode = Cast<UOptimusNode_GraphTerminal>(InNode); EntryNode->TerminalType = EOptimusTerminalType::Entry; return EntryNode->SetGraphPositionDirect(EntryNodePosition); })
1879 Вызывает GetActionStack()->RunAction<FOptimusNodeGraphAction_AddNode>( FunctionGraphPath, UOptimusNode_GraphTerminal::StaticClass(), UOptimusNode_GraphTerminal::ReturnNodeName, [ReturnNodePosition](UOptimusNode* InNode) { UOptimusNode_GraphTerminal* ReturnNode = Cast<UOptimusNode_GraphTerminal>(InNode); ReturnNode->TerminalType = EOptimusTerminalType::Return; return ReturnNode->SetGraphPositionDirect(ReturnNodePosition); })
1888 Перебор — for (UOptimusNodeSubGraph* SubGraphToDuplicate : SubGraphsToDuplicate)
1890   Вызывает DuplicateSubGraph(GetActionStack(), FunctionGraphPath, SubGraphToDuplicate, SubGraphToDuplicate->GetFName())
1894 Перебор — for (UOptimusNode* Node: NodesToDuplicate)
1896   Вызывает GetActionStack()->RunAction<FOptimusNodeGraphAction_DuplicateNode>( FunctionGraphPath, Node, Node->GetFName(), [](UOptimusNode*) { return true; })
1903 Перебор — for (const TPair<FString, FString>& NewPair : NewNodePairs)
1905   Вызывает GetActionStack()->RunAction<FOptimusNodeGraphAction_AddNodePair>(NewPair.Key, NewPair.Value)
1909 Перебор — for (const TPair<FString, TArray<FString>>& InternalLinks : InternalLinksToAdd )
1911   Объявляет — const FString& OutputPinPath = InternalLinks.Key;
1912   Перебор — for (const FString& InputPinPath : InternalLinks.Value)
1914     Вызывает GetActionStack()->RunAction<FOptimusNodeGraphAction_AddLink>(OutputPinPath, InputPinPath)
1919 Вызывает GetActionStack()->RunAction<FOptimusNodeGraphAction_AddNode>( GetCollectionPath(), UOptimusNode_FunctionReference::StaticClass(), FunctionNodeName, [ReferenceNodePosition, FunctionGraphPath, PathResolver](UOptimusNode* InNode) { UOptimusNode_FunctionReference* FunctionNode = Cast<UOptimusNode_FunctionReference>(InNode); UOptimusFunctionNodeGraph* FunctionGraph = Cast<UOptimusFunctionNodeGraph>(PathResolver->ResolveGraphPath(FunctionGraphPath)); FunctionNode->SetReferencedFunctionGraph(FunctionGraph->GetGraphIdentifier()); return FunctionNode->SetGraphPositionDirect(ReferenceNodePosition); })
1931 Вызывает RemoveNode(SubGraphNode)
1934 Перебор — for (const TPair<FString, TArray<FString>>& ExternalLinks : ExternalLinksToAdd )
1936   Объявляет — const FString& OutputPinPath = ExternalLinks.Key;
1937   Перебор — for (const FString& InputPinPath : ExternalLinks.Value)
1939     Вызывает GetActionStack()->RunAction<FOptimusNodeGraphAction_AddLink>(OutputPinPath, InputPinPath)
1945 Возвращает true
```

<a id="sym-58544"></a>

## UOptimusNodeGraph::ConvertToFunction::__anon41cda7872002

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 1835 · function

```
UOptimusNodeGraph::ConvertToFunction::__anon41cda7872002(UOptimusNode* InNode)
```

Лямбда AST · строки 1835–1837

```
1834 Захват лямбды — []
1836 Возвращает Cast<UOptimusNode_GraphTerminal>(InNode) != nullptr
```

<a id="sym-58545"></a>

## UOptimusNodeGraph::ConvertToFunction::__anon41cda7872102

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 1861 · function

```
UOptimusNodeGraph::ConvertToFunction::__anon41cda7872102(UOptimusNodeGraph* InGraph)
```

Лямбда AST · строки 1861–1867

```
1860 Захват лямбды — [SubGraph]
1862 Объявляет — UOptimusFunctionNodeGraph* FunctionGraph = CastChecked<UOptimusFunctionNodeGraph>(InGraph);
1863 Записывает в FunctionGraph->InputBindings значение SubGraph->InputBindings
1864 Записывает в FunctionGraph->OutputBindings значение SubGraph->OutputBindings
1865 Вызывает FunctionGraph->Init()
1866 Возвращает true
```

<a id="sym-58546"></a>

## UOptimusNodeGraph::ConvertToFunction::__anon41cda7872202

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 1872 · function

```
UOptimusNodeGraph::ConvertToFunction::__anon41cda7872202(UOptimusNode* InNode)
```

Лямбда AST · строки 1872–1877

```
1871 Захват лямбды — [EntryNodePosition]
1873 Объявляет — UOptimusNode_GraphTerminal* EntryNode = Cast<UOptimusNode_GraphTerminal>(InNode);
1874 Записывает в EntryNode->TerminalType значение EOptimusTerminalType::Entry
1876 Возвращает EntryNode->SetGraphPositionDirect(EntryNodePosition)
```

<a id="sym-58547"></a>

## UOptimusNodeGraph::ConvertToFunction::__anon41cda7872302

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 1882 · function

```
UOptimusNodeGraph::ConvertToFunction::__anon41cda7872302(UOptimusNode* InNode)
```

Лямбда AST · строки 1882–1886

```
1881 Захват лямбды — [ReturnNodePosition]
1883 Объявляет — UOptimusNode_GraphTerminal* ReturnNode = Cast<UOptimusNode_GraphTerminal>(InNode);
1884 Записывает в ReturnNode->TerminalType значение EOptimusTerminalType::Return
1885 Возвращает ReturnNode->SetGraphPositionDirect(ReturnNodePosition)
```

<a id="sym-58548"></a>

## UOptimusNodeGraph::ConvertToFunction::__anon41cda7872402

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 1898 · function

```
UOptimusNodeGraph::ConvertToFunction::__anon41cda7872402(UOptimusNode*)
```

Лямбда AST · строки 1898–1900

```
1897 Захват лямбды — []
1899 Возвращает true
```

<a id="sym-58549"></a>

## UOptimusNodeGraph::ConvertToFunction::__anon41cda7872502

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 1922 · function

```
UOptimusNodeGraph::ConvertToFunction::__anon41cda7872502(UOptimusNode* InNode)
```

Лямбда AST · строки 1922–1928

```
1921 Захват лямбды — [ReferenceNodePosition, FunctionGraphPath, PathResolver]
1923 Объявляет — UOptimusNode_FunctionReference* FunctionNode = Cast<UOptimusNode_FunctionReference>(InNode);
1924 Объявляет — UOptimusFunctionNodeGraph* FunctionGraph = Cast<UOptimusFunctionNodeGraph>(PathResolver->ResolveGraphPath(FunctionGraphPath));
1925 Вызывает FunctionNode->SetReferencedFunctionGraph(FunctionGraph->GetGraphIdentifier())
1927 Возвращает FunctionNode->SetGraphPositionDirect(ReferenceNodePosition)
```

<a id="sym-58550"></a>

## UOptimusNodeGraph::ConvertToSubGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 1948 · function

```
bool UOptimusNodeGraph::ConvertToSubGraph(UOptimusNode * InFunctionNode)
```

AST · строки 1948–2174

```
1950 Объявляет — const bool bIsFunctionReference = IsFunctionReference(InFunctionNode);
1951 Если (!bIsFunctionReference)
1953   Возвращает false
1956 Объявляет — UOptimusNode_FunctionReference* FunctionNode = CastChecked<UOptimusNode_FunctionReference>(InFunctionNode);
1957 Объявляет — UOptimusFunctionNodeGraph* FunctionGraph = Cast<UOptimusFunctionNodeGraph>(FunctionNode->GetReferencedSubGraph());
1959 Если (!FunctionGraph)
1961   Возвращает false
1964 Объявляет — IOptimusPathResolver* PathResolver = GetPathResolver();
1969 Объявляет — FName SubGraphName = DefaultSubGraphName;
1970 Записывает в SubGraphName значение Optimus::GetUniqueNameForScope(this, SubGraphName)
1972 Объявляет — const FString SubGraphPath = ConstructSubGraphPath(SubGraphName.ToString());
1973 Объявляет — UOptimusNode_GraphTerminal* FunctionGraphEntryNode = FunctionGraph->GetTerminalNode(EOptimusTerminalType::Entry);
1974 Объявляет — UOptimusNode_GraphTerminal* FunctionGraphReturnNode = FunctionGraph->GetTerminalNode(EOptimusTerminalType::Return);
1975 Объявляет — const FVector2D EntryNodePosition = FunctionGraphEntryNode->GetGraphPosition();
1976 Объявляет — const FVector2D ReturnNodePosition = FunctionGraphReturnNode->GetGraphPosition();
1977 Объявляет — const FVector2D ReferenceNodePosition = FunctionNode->GetGraphPosition();
1978 Объявляет — const FName SubGraphNodeName = Optimus::GetUniqueNameForScope(this, DefaultSubGraphRefNodeName);
1979 Объявляет — const FString SubGraphNodeNameString = SubGraphNodeName.ToString();
1980 Объявляет — const FString CurrentGraphPath = GetCollectionPath();
1982 Объявляет — TMap<FString, TArray<FString>> ExternalLinksToAdd;
1984 Перебор — for (UOptimusNodeLink* Link : GetAllLinks())
1986   Если (Link->GetNodeInputPin()->GetOwningNode() == FunctionNode)
1988     Объявляет — FString FunctionNodeInputPinPath = ConstructPath( CurrentGraphPath, SubGraphNodeNameString, Link->GetNodeInputPin()->GetUniqueName().ToString() );
1994     Объявляет — FString ExistingOutputPinPath = Link->GetNodeOutputPin()->GetPinPath();
1995     Вызывает ExternalLinksToAdd.FindOrAdd(ExistingOutputPinPath).Add(FunctionNodeInputPinPath)
1997   Иначе
1997     Если (Link->GetNodeOutputPin()->GetOwningNode() == FunctionNode)
1999       Объявляет — FString FunctionNodeOutputPinPath = ConstructPath( CurrentGraphPath, SubGraphNodeNameString, Link->GetNodeOutputPin()->GetUniqueName().ToString() );
2005       Объявляет — FString ExistingInputPinPath = Link->GetNodeInputPin()->GetPinPath();
2006       Вызывает ExternalLinksToAdd.FindOrAdd(FunctionNodeOutputPinPath).Add(ExistingInputPinPath)
2010 Объявляет — TMap<FString, TArray<FString>> InternalLinksToAdd;
2012 Перебор — for (UOptimusNodeLink* Link : FunctionGraph->GetAllLinks())
2014   Если (Link->GetNodeInputPin()->GetOwningNode() == FunctionGraphReturnNode)
2016     Объявляет — FString ReturnNodeInputPinPath = ConstructPath( SubGraphPath, UOptimusNode_GraphTerminal::ReturnNodeName.ToString(), Link->GetNodeInputPin()->GetUniqueName().ToString() );
2022     Объявляет — FString InternalNodeOutputPinPath = ConstructPath( SubGraphPath, Link->GetNodeOutputPin()->GetOwningNode()->GetName(), Link->GetNodeOutputPin()->GetUniqueName().ToString() );
2028     Вызывает InternalLinksToAdd.FindOrAdd(InternalNodeOutputPinPath).Add(ReturnNodeInputPinPath)
2030   Иначе
2030     Если (Link->GetNodeOutputPin()->GetOwningNode() == FunctionGraphEntryNode)
2032       Объявляет — FString EntryNodeOutputPinPath = ConstructPath( SubGraphPath, UOptimusNode_GraphTerminal::EntryNodeName.ToString(), Link->GetNodeOutputPin()->GetUniqueName().ToString() );
2038       Объявляет — FString InternalNodeInputPinPath = ConstructPath( SubGraphPath, Link->GetNodeInputPin()->GetOwningNode()->GetName(), Link->GetNodeInputPin()->GetUniqueName().ToString() );
2043       Вызывает InternalLinksToAdd.FindOrAdd(EntryNodeOutputPinPath).Add(InternalNodeInputPinPath)
2045     Иначе
2047       Объявляет — FString OutputPinPath = ConstructPath( SubGraphPath, Link->GetNodeOutputPin()->GetOwningNode()->GetName(), Link->GetNodeOutputPin()->GetUniqueName().ToString() );
2053       Объявляет — FString InputPinPath = ConstructPath( SubGraphPath, Link->GetNodeInputPin()->GetOwningNode()->GetName(), Link->GetNodeInputPin()->GetUniqueName().ToString() );
2059       Вызывает InternalLinksToAdd.FindOrAdd(OutputPinPath).Add(InputPinPath)
2064 Объявляет — TArray<UOptimusNode*> SubGraphNodes = FunctionGraph->GetAllNodes();
2066 Вызывает SubGraphNodes.RemoveAll([](UOptimusNode* InNode) { return Cast<UOptimusNode_GraphTerminal>(InNode) != nullptr; })
2071 Объявляет — TArray<UOptimusNode*> NodesToDuplicate;
2072 Объявляет — TArray<UOptimusNodePair*> NodePairsToDuplicate;
2073 Объявляет — TArray<UOptimusNodeSubGraph*> SubGraphsToDuplicate;
2074 Вызывает GatherRelatedObjects(SubGraphNodes, NodesToDuplicate, NodePairsToDuplicate, SubGraphsToDuplicate)
2076 Объявляет — TArray<TPair<FString, FString>> NewNodePairs;
2077 Перебор — for (const UOptimusNodePair* NodePair : NodePairsToDuplicate)
2080   Объявляет — const UOptimusNode *FirstNode = NodePair->GetFirst();
2081   Объявляет — const UOptimusNode *SecondNode = NodePair->GetSecond();
2083   Объявляет — FString NewFirstNodePath = ConstructPath(SubGraphPath, FirstNode->GetName(), {});
2084   Объявляет — FString NewSecondNodePath = ConstructPath(SubGraphPath, SecondNode->GetName(), {});
2086   Вызывает NewNodePairs.Add({NewFirstNodePath, NewSecondNodePath})
2090 Вызывает FOptimusActionScope(*GetActionStack(), TEXT("Convert To SubGraph"))
2091 Вызывает GetActionStack()->RunAction<FOptimusNodeGraphAction_AddGraph>(GetCollectionPath(), EOptimusNodeGraphType::SubGraph, SubGraphName, INDEX_NONE, [FunctionGraph](UOptimusNodeGraph* InGraph) { UOptimusNodeSubGraph* SubGraph = CastChecked<UOptimusNodeSubGraph>(InGraph); SubGraph->InputBindings = FunctionGraph->InputBindings; SubGraph->OutputBindings = FunctionGraph->OutputBindings; return true; })
2100 Вызывает GetActionStack()->RunAction<FOptimusNodeGraphAction_AddNode>( SubGraphPath, UOptimusNode_GraphTerminal::StaticClass(), UOptimusNode_GraphTerminal::EntryNodeName, [EntryNodePosition](UOptimusNode* InNode) { UOptimusNode_GraphTerminal* EntryNode = Cast<UOptimusNode_GraphTerminal>(InNode); EntryNode->TerminalType = EOptimusTerminalType::Entry; return EntryNode->SetGraphPositionDirect(EntryNodePosition); })
2109 Вызывает GetActionStack()->RunAction<FOptimusNodeGraphAction_AddNode>( SubGraphPath, UOptimusNode_GraphTerminal::StaticClass(), UOptimusNode_GraphTerminal::ReturnNodeName, [ReturnNodePosition](UOptimusNode* InNode) { UOptimusNode_GraphTerminal* ReturnNode = Cast<UOptimusNode_GraphTerminal>(InNode); ReturnNode->TerminalType = EOptimusTerminalType::Return; return ReturnNode->SetGraphPositionDirect(ReturnNodePosition); })
2118 Перебор — for (UOptimusNodeSubGraph* SubGraphToDuplicate : SubGraphsToDuplicate)
2120   Вызывает DuplicateSubGraph(GetActionStack(), SubGraphPath , SubGraphToDuplicate, SubGraphToDuplicate->GetFName())
2124 Перебор — for (UOptimusNode* Node: NodesToDuplicate)
2126   Вызывает GetActionStack()->RunAction<FOptimusNodeGraphAction_DuplicateNode>( SubGraphPath, Node, Node->GetFName(), [](UOptimusNode*) { return true; })
2133 Перебор — for (const TPair<FString, FString>& NewPair : NewNodePairs)
2135   Вызывает GetActionStack()->RunAction<FOptimusNodeGraphAction_AddNodePair>(NewPair.Key, NewPair.Value)
2139 Перебор — for (const TPair<FString, TArray<FString>>& InternalLinks : InternalLinksToAdd )
2141   Объявляет — const FString& OutputPinPath = InternalLinks.Key;
2142   Перебор — for (const FString& InputPinPath : InternalLinks.Value)
2144     Вызывает GetActionStack()->RunAction<FOptimusNodeGraphAction_AddLink>(OutputPinPath, InputPinPath)
2149 Вызывает GetActionStack()->RunAction<FOptimusNodeGraphAction_AddNode>( GetCollectionPath(), UOptimusNode_SubGraphReference::StaticClass(), SubGraphNodeName, [ReferenceNodePosition, SubGraphName](UOptimusNode* InNode) { UOptimusNode_SubGraphReference* SubGraphNode = Cast<UOptimusNode_SubGraphReference>(InNode); SubGraphNode->InitializeSerializedSubGraphName(SubGraphName); return SubGraphNode->SetGraphPositionDirect(ReferenceNodePosition); })
2160 Вызывает RemoveNode(FunctionNode)
2163 Перебор — for (const TPair<FString, TArray<FString>>& ExternalLinks : ExternalLinksToAdd )
2165   Объявляет — const FString& OutputPinPath = ExternalLinks.Key;
2166   Перебор — for (const FString& InputPinPath : ExternalLinks.Value)
2168     Вызывает GetActionStack()->RunAction<FOptimusNodeGraphAction_AddLink>(OutputPinPath, InputPinPath)
2173 Возвращает true
```

<a id="sym-58551"></a>

## UOptimusNodeGraph::ConvertToSubGraph::__anon41cda7872602

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 2067 · function

```
UOptimusNodeGraph::ConvertToSubGraph::__anon41cda7872602(UOptimusNode* InNode)
```

Лямбда AST · строки 2067–2069

```
2066 Захват лямбды — []
2068 Возвращает Cast<UOptimusNode_GraphTerminal>(InNode) != nullptr
```

<a id="sym-58552"></a>

## UOptimusNodeGraph::ConvertToSubGraph::__anon41cda7872702

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 2093 · function

```
UOptimusNodeGraph::ConvertToSubGraph::__anon41cda7872702(UOptimusNodeGraph* InGraph)
```

Лямбда AST · строки 2093–2098

```
2092 Захват лямбды — [FunctionGraph]
2094 Объявляет — UOptimusNodeSubGraph* SubGraph = CastChecked<UOptimusNodeSubGraph>(InGraph);
2095 Записывает в SubGraph->InputBindings значение FunctionGraph->InputBindings
2096 Записывает в SubGraph->OutputBindings значение FunctionGraph->OutputBindings
2097 Возвращает true
```

<a id="sym-58553"></a>

## UOptimusNodeGraph::ConvertToSubGraph::__anon41cda7872802

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 2103 · function

```
UOptimusNodeGraph::ConvertToSubGraph::__anon41cda7872802(UOptimusNode* InNode)
```

Лямбда AST · строки 2103–2107

```
2102 Захват лямбды — [EntryNodePosition]
2104 Объявляет — UOptimusNode_GraphTerminal* EntryNode = Cast<UOptimusNode_GraphTerminal>(InNode);
2105 Записывает в EntryNode->TerminalType значение EOptimusTerminalType::Entry
2106 Возвращает EntryNode->SetGraphPositionDirect(EntryNodePosition)
```

<a id="sym-58554"></a>

## UOptimusNodeGraph::ConvertToSubGraph::__anon41cda7872902

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 2112 · function

```
UOptimusNodeGraph::ConvertToSubGraph::__anon41cda7872902(UOptimusNode* InNode)
```

Лямбда AST · строки 2112–2116

```
2111 Захват лямбды — [ReturnNodePosition]
2113 Объявляет — UOptimusNode_GraphTerminal* ReturnNode = Cast<UOptimusNode_GraphTerminal>(InNode);
2114 Записывает в ReturnNode->TerminalType значение EOptimusTerminalType::Return
2115 Возвращает ReturnNode->SetGraphPositionDirect(ReturnNodePosition)
```

<a id="sym-58555"></a>

## UOptimusNodeGraph::ConvertToSubGraph::__anon41cda7872a02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 2128 · function

```
UOptimusNodeGraph::ConvertToSubGraph::__anon41cda7872a02(UOptimusNode*)
```

Лямбда AST · строки 2128–2130

```
2127 Захват лямбды — []
2129 Возвращает true
```

<a id="sym-58556"></a>

## UOptimusNodeGraph::ConvertToSubGraph::__anon41cda7872b02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 2152 · function

```
UOptimusNodeGraph::ConvertToSubGraph::__anon41cda7872b02(UOptimusNode* InNode)
```

Лямбда AST · строки 2152–2157

```
2151 Захват лямбды — [ReferenceNodePosition, SubGraphName]
2153 Объявляет — UOptimusNode_SubGraphReference* SubGraphNode = Cast<UOptimusNode_SubGraphReference>(InNode);
2154 Вызывает SubGraphNode->InitializeSerializedSubGraphName(SubGraphName)
2156 Возвращает SubGraphNode->SetGraphPositionDirect(ReferenceNodePosition)
```

<a id="sym-58557"></a>

## UOptimusNodeGraph::IsCustomKernel

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 2177 · function

```
bool UOptimusNodeGraph::IsCustomKernel(UOptimusNode * InNode) const
```

AST · строки 2177–2180

```
2179 Возвращает Cast<UOptimusNode_CustomComputeKernel>(InNode) != nullptr
```

<a id="sym-58558"></a>

## UOptimusNodeGraph::IsKernelFunction

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 2183 · function

```
bool UOptimusNodeGraph::IsKernelFunction(UOptimusNode * InNode) const
```

AST · строки 2183–2186

```
2185 Возвращает Cast<UOptimusNode_ComputeKernelFunction>(InNode) != nullptr
```

<a id="sym-58559"></a>

## UOptimusNodeGraph::IsFunctionReference

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 2189 · function

```
bool UOptimusNodeGraph::IsFunctionReference(UOptimusNode * InNode) const
```

AST · строки 2189–2192

```
2191 Возвращает Cast<UOptimusNode_FunctionReference>(InNode) != nullptr
```

<a id="sym-58560"></a>

## UOptimusNodeGraph::IsSubGraphReference

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 2195 · function

```
bool UOptimusNodeGraph::IsSubGraphReference(UOptimusNode * InNode) const
```

AST · строки 2195–2198

```
2197 Возвращает Cast<UOptimusNode_SubGraphReference>(InNode) != nullptr
```

<a id="sym-58561"></a>

## UOptimusNodeGraph::GetNodePair

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 2200 · function

```
UOptimusNodePair * UOptimusNodeGraph::GetNodePair(const UOptimusNode * InNode) const
```

AST · строки 2200–2213

```
2202 Цикл — for (int32 Index = 0; Index < NodePairs.Num(); Index++)
2204   Объявляет — UOptimusNodePair* NodePair = NodePairs[Index];
2206   Если (NodePair->Contains(InNode))
2208     Возвращает NodePair
2212 Возвращает nullptr
```

<a id="sym-58562"></a>

## UOptimusNodeGraph::GetNodeCounterpart

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 2215 · function

```
UOptimusNode * UOptimusNodeGraph::GetNodeCounterpart(const UOptimusNode * InNode) const
```

AST · строки 2215–2223

```
2217 Если (UOptimusNodePair* NodePair = GetNodePair(InNode))
2219   Возвращает NodePair->GetNodeCounterpart(InNode)
2222 Возвращает nullptr
```

<a id="sym-58563"></a>

## UOptimusNodeGraph::CreateNodeDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 2225 · function

```
UOptimusNode * UOptimusNodeGraph::CreateNodeDirect(const UClass * InNodeClass,FName InName,TFunction<bool (UOptimusNode *)> InConfigureNodeFunc)
```

AST · строки 2225–2253

```
2231 Вызывает check(InNodeClass->IsChildOf(UOptimusNode::StaticClass()))
2233 Объявляет — UOptimusNode* NewNode = NewObject<UOptimusNode>(this, InNodeClass, InName, RF_Transactional);
2236 Если (InConfigureNodeFunc)
2239   Объявляет — TGuardValue<bool> SuppressNotifications(NewNode->bSendNotifications, false);
2241   Если (!InConfigureNodeFunc(NewNode))
2243     Вызывает Optimus::RemoveObject(NewNode)
2244     Возвращает nullptr
2248 Вызывает NewNode->PostCreateNode()
2250 Вызывает AddNodeDirect(NewNode)
2252 Возвращает NewNode
```

<a id="sym-58564"></a>

## UOptimusNodeGraph::AddNodeDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 2256 · function

```
bool UOptimusNodeGraph::AddNodeDirect(UOptimusNode * InNode)
```

AST · строки 2256–2284

```
2258 Если (InNode == nullptr)
2260   Возвращает false
2264 Если (InNode->GetOuter() != this)
2266   Объявляет — UOptimusNodeGraph* OtherGraph = Cast<UOptimusNodeGraph>(InNode->GetOuter());
2269   Если (OtherGraph && OtherGraph->GetAllLinkIndexesToNode(InNode).Num() != 0)
2271     Возвращает false
2274   Вызывает Optimus::RenameObject(InNode, nullptr, this)
2277 Вызывает Nodes.Add(InNode)
2279 Вызывает Notify(EOptimusGraphNotifyType::NodeAdded, InNode)
2281 Операция — (void)InNode->MarkPackageDirty()
2283 Возвращает true
```

<a id="sym-58565"></a>

## UOptimusNodeGraph::RemoveNodeDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 2287 · function

```
bool UOptimusNodeGraph::RemoveNodeDirect(UOptimusNode * InNode,bool bFailIfLinks)
```

AST · строки 2287–2323

```
2292 Объявляет — int32 NodeIndex = Nodes.IndexOfByKey(InNode);
2295 Вызывает check(NodeIndex != INDEX_NONE)
2296 Если (NodeIndex == INDEX_NONE)
2298   Возвращает false
2302 Если (bFailIfLinks)
2304   Объявляет — TArray<int32> LinkIndexes = GetAllLinkIndexesToNode(InNode);
2305   Если (LinkIndexes.Num() != 0)
2307     Возвращает false
2310 Иначе
2312   Вызывает RemoveAllLinksToNodeDirect(InNode)
2315 Вызывает Nodes.RemoveAt(NodeIndex)
2317 Вызывает Notify(EOptimusGraphNotifyType::NodeRemoved, InNode)
2320 Вызывает Optimus::RemoveObject(InNode)
2322 Возвращает true
```

<a id="sym-58566"></a>

## UOptimusNodeGraph::AddNodePairDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 2325 · function

```
bool UOptimusNodeGraph::AddNodePairDirect(UOptimusNode * InFirstNode,UOptimusNode * InSecondNode)
```

AST · строки 2325–2345

```
2327 Если (!ensure(Cast<IOptimusNodePairProvider>(InFirstNode) && Cast<IOptimusNodePairProvider>(InSecondNode)))
2329   Возвращает false
2332 Объявляет — UOptimusNodePair* NewPair = NewObject<UOptimusNodePair>(this);
2333 Записывает в NewPair->First значение InFirstNode
2334 Записывает в NewPair->Second значение InSecondNode
2336 Вызывает NodePairs.Add(NewPair)
2338 Объявляет — IOptimusNodePairProvider* FirstProvider = CastChecked<IOptimusNodePairProvider>(InFirstNode);
2339 Объявляет — IOptimusNodePairProvider* SecondProvider = CastChecked<IOptimusNodePairProvider>(InSecondNode);
2341 Вызывает FirstProvider->PairToCounterpartNode(SecondProvider)
2342 Вызывает SecondProvider->PairToCounterpartNode(FirstProvider)
2344 Возвращает true
```

<a id="sym-58567"></a>

## UOptimusNodeGraph::RemoveNodePairDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 2347 · function

```
bool UOptimusNodeGraph::RemoveNodePairDirect(UOptimusNode * InFirstNode,UOptimusNode * InSecondNode)
```

AST · строки 2347–2366

```
2349 Если (!ensure(Cast<IOptimusNodePairProvider>(InFirstNode) && Cast<IOptimusNodePairProvider>(InSecondNode)))
2351   Возвращает false
2354 Цикл — for (int32 Index = 0; Index < NodePairs.Num(); Index++)
2356   Объявляет — const UOptimusNodePair* NodePair = NodePairs[Index];
2358   Если (NodePair->Contains(InFirstNode, InSecondNode))
2360     Вызывает RemoveNodePairByIndex(Index)
2361     Возвращает true
2365 Возвращает false
```

<a id="sym-58568"></a>

## UOptimusNodeGraph::AddLinkDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 2369 · function

```
bool UOptimusNodeGraph::AddLinkDirect(UOptimusNodePin * NodeOutputPin,UOptimusNodePin * NodeInputPin)
```

AST · строки 2369–2407

```
2371 Если (!ensure(NodeOutputPin != nullptr && NodeInputPin != nullptr))
2373   Возвращает false
2376 Если (!ensure( NodeOutputPin->GetDirection() == EOptimusNodePinDirection::Output && NodeInputPin->GetDirection() == EOptimusNodePinDirection::Input))
2380   Возвращает false
2383 Если (NodeOutputPin == NodeInputPin || NodeOutputPin->GetOwningNode() == NodeInputPin->GetOwningNode())
2385   Возвращает false
2389 Перебор — for (const UOptimusNodeLink* Link : Links)
2391   Если (Link->GetNodeOutputPin() == NodeOutputPin && Link->GetNodeInputPin() == NodeInputPin)
2393     Возвращает false
2397 Объявляет — UOptimusNodeLink* NewLink = NewObject<UOptimusNodeLink>(this);
2398 Записывает в NewLink->NodeOutputPin значение NodeOutputPin
2399 Записывает в NewLink->NodeInputPin значение NodeInputPin
2400 Вызывает Links.Add(NewLink)
2402 Вызывает Notify(EOptimusGraphNotifyType::LinkAdded, NewLink)
2404 Вызывает NewLink->MarkPackageDirty()
2406 Возвращает true
```

<a id="sym-58569"></a>

## UOptimusNodeGraph::RemoveLinkDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 2410 · function

```
bool UOptimusNodeGraph::RemoveLinkDirect(UOptimusNodePin * InNodeOutputPin,UOptimusNodePin * InNodeInputPin)
```

AST · строки 2410–2438

```
2412 Если (!InNodeOutputPin || !InNodeInputPin)
2414   Возвращает false
2417 Вызывает check(InNodeOutputPin->GetDirection() == EOptimusNodePinDirection::Output)
2418 Вызывает check(InNodeInputPin->GetDirection() == EOptimusNodePinDirection::Input)
2420 Если (InNodeOutputPin->GetDirection() != EOptimusNodePinDirection::Output || InNodeInputPin->GetDirection() != EOptimusNodePinDirection::Input)
2423   Возвращает false
2426 Цикл — for (int32 LinkIndex = 0; LinkIndex < Links.Num(); LinkIndex++)
2428   Объявляет — const UOptimusNodeLink* Link = Links[LinkIndex];
2430   Если (Link->GetNodeOutputPin() == InNodeOutputPin && Link->GetNodeInputPin() == InNodeInputPin)
2432     Вызывает RemoveLinkByIndex(LinkIndex)
2433     Возвращает true
2437 Возвращает false
```

<a id="sym-58570"></a>

## UOptimusNodeGraph::RemoveAllLinksToPinDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 2441 · function

```
bool UOptimusNodeGraph::RemoveAllLinksToPinDirect(UOptimusNodePin * InNodePin)
```

AST · строки 2441–2462

```
2443 Если (!InNodePin)
2445   Возвращает false
2448 Объявляет — TArray<int32> LinksToRemove = GetAllLinkIndexesToPin(InNodePin);
2450 Если (LinksToRemove.Num() == 0)
2452   Возвращает false
2456 Цикл — for (int32 i = LinksToRemove.Num(); i-- > 0; /**/)
2458   Вызывает RemoveLinkByIndex(LinksToRemove[i])
2461 Возвращает true
```

<a id="sym-58571"></a>

## UOptimusNodeGraph::RemoveAllLinksToNodeDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 2465 · function

```
bool UOptimusNodeGraph::RemoveAllLinksToNodeDirect(UOptimusNode * InNode)
```

AST · строки 2465–2486

```
2467 Если (!InNode)
2469   Возвращает false
2472 Объявляет — TArray<int32> LinksToRemove = GetAllLinkIndexesToNode(InNode);
2474 Если (LinksToRemove.Num() == 0)
2476   Возвращает false
2480 Цикл — for (int32 i = LinksToRemove.Num(); i-- > 0; /**/)
2482   Вызывает RemoveLinkByIndex(LinksToRemove[i])
2485 Возвращает true
```

<a id="sym-58572"></a>

## UOptimusNodeGraph::GetConnectedPins

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 2489 · function

```
TArray<UOptimusNodePin * > UOptimusNodeGraph::GetConnectedPins(const UOptimusNodePin * InNodePin) const
```

AST · строки 2489–2508

```
2493 Объявляет — TArray<UOptimusNodePin*> ConnectedPins;
2494 Перебор — for (int32 Index: GetAllLinkIndexesToPin(InNodePin))
2496   Объявляет — const UOptimusNodeLink* Link = Links[Index];
2498   Если (Link->GetNodeInputPin() == InNodePin)
2500     Вызывает ConnectedPins.Add(Link->GetNodeOutputPin())
2502   Иначе
2502     Если (Link->GetNodeOutputPin() == InNodePin)
2504       Вызывает ConnectedPins.Add(Link->GetNodeInputPin())
2507 Возвращает ConnectedPins
```

<a id="sym-58573"></a>

## UOptimusNodeGraph::GetConnectedPinsWithRouting

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 2511 · function

```
TArray<FOptimusRoutedNodePin> UOptimusNodeGraph::GetConnectedPinsWithRouting(const UOptimusNodePin * InNodePin,const FOptimusPinTraversalContext & InContext) const
```

AST · строки 2511–2549

```
2516 Объявляет — TQueue<FOptimusRoutedNodePin> PinQueue;
2518 Вызывает PinQueue.Enqueue({const_cast<UOptimusNodePin*>(InNodePin), InContext})
2520 Объявляет — TArray<FOptimusRoutedNodePin> RoutedNodePins;
2521 Объявляет — FOptimusRoutedNodePin WorkingPin;
2522 Цикл с условием — while (PinQueue.Dequeue(WorkingPin))
2524   Перебор — for (UOptimusNodePin* ConnectedPin: WorkingPin.NodePin->GetConnectedPins())
2526     Если (ensure(ConnectedPin != nullptr))
2532       Если (const IOptimusNodePinRouter* RouterNode = Cast<IOptimusNodePinRouter>(ConnectedPin->GetOwningNode()))
2534         Объявляет — const FOptimusRoutedNodePin RoutedPin = RouterNode->GetPinCounterpart(ConnectedPin, WorkingPin.TraversalContext);
2535         Если (RoutedPin.NodePin != nullptr)
2537           Вызывает PinQueue.Enqueue(RoutedPin)
2540       Иначе
2542         Вызывает RoutedNodePins.Add({ConnectedPin, WorkingPin.TraversalContext})
2548 Возвращает RoutedNodePins
```

<a id="sym-58574"></a>

## UOptimusNodeGraph::GetConnectedPinsWithRouting

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 2551 · function

```
TArray<FOptimusRoutedNodePin> UOptimusNodeGraph::GetConnectedPinsWithRouting(const UOptimusNodePin * InNodePin,const FOptimusPinTraversalContext & InContext,EOptimusNodePinTraversalDirection Direction) const
```

AST · строки 2551–2606

```
2553 Если (Direction == EOptimusNodePinTraversalDirection::Default)
2555   Возвращает GetConnectedPinsWithRouting(InNodePin, InContext)
2558 Объявляет — const UOptimusNode* Node = InNodePin->GetOwningNode();
2559 Объявляет — UOptimusNodePin* NodePin = const_cast<UOptimusNodePin*>(InNodePin);
2561 Объявляет — FOptimusRoutedNodePin StartPin;
2563 Если (Direction == EOptimusNodePinTraversalDirection::Upstream)
2565   Если (InNodePin->GetDirection() == EOptimusNodePinDirection::Output)
2567     Если (const IOptimusNodePinRouter* RouterNode = Cast<const IOptimusNodePinRouter>(Node))
2569       Записывает в StartPin значение RouterNode->GetPinCounterpart(NodePin, InContext)
2571     Иначе
2573       Возвращает {{NodePin, InContext}}
2576   Иначе
2578     Записывает в StartPin значение {NodePin, InContext}
2581 Иначе
2583   Если (InNodePin->GetDirection() == EOptimusNodePinDirection::Input)
2585     Если (const IOptimusNodePinRouter* RouterNode = Cast<const IOptimusNodePinRouter>(Node))
2587       Записывает в StartPin значение RouterNode->GetPinCounterpart(NodePin, InContext)
2589     Иначе
2591       Возвращает {{NodePin, InContext}}
2594   Иначе
2596     Записывает в StartPin значение {NodePin, InContext}
2600 Если (StartPin.NodePin)
2602   Возвращает GetConnectedPinsWithRouting(StartPin.NodePin, StartPin.TraversalContext)
2605 Возвращает {}
```

<a id="sym-58575"></a>

## UOptimusNodeGraph::GetComponentSourceBindingsForPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 2609 · function

```
TSet<UOptimusComponentSourceBinding * > UOptimusNodeGraph::GetComponentSourceBindingsForPin(const UOptimusNodePin * InNodePin,const FOptimusPinTraversalContext & InContext) const
```

AST · строки 2609–2685

```
2614 Объявляет — TSet<FOptimusRoutedConstNode> VisitedNodes;
2615 Объявляет — TSet<UOptimusComponentSourceBinding*> Bindings;
2617 Объявляет — TQueue<FOptimusRoutedConstNode> WorkingSet;
2619 Объявляет — TArray<FOptimusRoutedNodePin> ConnectedPins = GetConnectedPinsWithRouting(InNodePin, InContext, EOptimusNodePinTraversalDirection::Upstream);
2620 Если (ConnectedPins.IsEmpty())
2622   Возвращает {}
2625 Вызывает check(ConnectedPins.Num() == 1)
2626 Объявляет — const UOptimusNode* StartNode = ConnectedPins[0].NodePin->GetOwningNode();
2627 Вызывает WorkingSet.Enqueue({StartNode, ConnectedPins[0].TraversalContext})
2629 Объявляет — FOptimusRoutedConstNode WorkItem;
2630 Цикл с условием — while (WorkingSet.Dequeue(WorkItem))
2632   Объявляет — TArray<const UOptimusNodePin*> InputPins;
2633   Объявляет — const UOptimusNode* Node = WorkItem.Node;
2635   Если (const IOptimusComponentBindingProvider* ComponentSourceBindingProvider = Cast<const IOptimusComponentBindingProvider>(Node))
2637     Если (UOptimusComponentSourceBinding* Binding = ComponentSourceBindingProvider->GetComponentBinding(WorkItem.TraversalContext))
2639       Вызывает Bindings.Add(Binding)
2641     Переходит к следующей итерации — continue;
2644   Если (const IOptimusComputeKernelProvider* KernelProvider = Cast<const IOptimusComputeKernelProvider>(Node))
2646     Объявляет — const UOptimusNodePin* PrimaryGroupPin = KernelProvider->GetPrimaryGroupPin();
2649     Вызывает InputPins.Add(PrimaryGroupPin)
2650     Вызывает InputPins.Append(PrimaryGroupPin->GetSubPins())
2652   Иначе
2655     Перебор — for (const UOptimusNodePin* Pin: Node->GetPins())
2657       Если (Pin->GetDirection() == EOptimusNodePinDirection::Input)
2659         Вызывает InputPins.Add(Pin)
2665   Перебор — for (const UOptimusNodePin* Pin: InputPins)
2667     Перебор — for (const FOptimusRoutedNodePin& ConnectedPin: Pin->GetConnectedPinsWithRouting(WorkItem.TraversalContext))
2669       Если (ensure(ConnectedPin.NodePin != nullptr))
2671         Объявляет — const UOptimusNode *NextNode = ConnectedPin.NodePin->GetOwningNode();
2672         Объявляет — FOptimusRoutedConstNode CollectedNode{NextNode, ConnectedPin.TraversalContext};
2674         Если (!VisitedNodes.Contains(CollectedNode))
2676           Вызывает VisitedNodes.Add(CollectedNode)
2677           Вызывает WorkingSet.Enqueue(CollectedNode)
2684 Возвращает Bindings
```

<a id="sym-58576"></a>

## UOptimusNodeGraph::IsPinMutable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 2688 · function

```
bool UOptimusNodeGraph::IsPinMutable(const UOptimusNodePin * InNodePin,const FOptimusPinTraversalContext & InContext) const
```

AST · строки 2688–2776

```
2690 Объявляет — TSet<FOptimusRoutedConstNodePin> VisitedPins;
2691 Объявляет — TQueue<FOptimusRoutedConstNodePin> WorkingSet;
2694 Объявляет — const UOptimusNodePin* StartNodePin;
2695 Объявляет — FOptimusPinTraversalContext StartContext;
2696 Если (InNodePin->GetDirection() == EOptimusNodePinDirection::Input)
2698   Объявляет — TArray<FOptimusRoutedNodePin> RoutedPins = GetConnectedPinsWithRouting(InNodePin, InContext);
2699   Если (RoutedPins.IsEmpty())
2702     Возвращает false
2705   Вызывает check(RoutedPins.Num() == 1)
2706   Записывает в StartNodePin значение RoutedPins[0].NodePin
2707   Записывает в StartContext значение RoutedPins[0].TraversalContext
2709 Иначе
2711   Записывает в StartNodePin значение InNodePin
2712   Записывает в StartContext значение InContext
2715 Вызывает WorkingSet.Enqueue({StartNodePin, StartContext})
2717 Объявляет — FOptimusRoutedConstNodePin WorkItem;
2718 Цикл с условием — while (WorkingSet.Dequeue(WorkItem))
2720   Объявляет — TArray<const UOptimusNodePin*> InputPins;
2721   Объявляет — const UOptimusNodePin* NodePin = WorkItem.NodePin;
2722   Объявляет — const UOptimusNode* Node = NodePin->GetOwningNode();
2724   Если (const IOptimusPinMutabilityDefiner* PinMutabilityDefiner = Cast<const IOptimusPinMutabilityDefiner>(Node))
2726     Объявляет — EOptimusPinMutability Mutability = PinMutabilityDefiner->GetOutputPinMutability(NodePin);
2727     Если (Mutability != EOptimusPinMutability::Undefined)
2729       Если (Mutability == EOptimusPinMutability::Mutable)
2731         Возвращает true
2735       Переходит к следующей итерации — continue;
2742   Перебор — for (const UOptimusNodePin* Pin: Node->GetPinsByDirection(EOptimusNodePinDirection::Input, true))
2744     Перебор — for (const FOptimusRoutedNodePin& ConnectedPin: Pin->GetConnectedPinsWithRouting(WorkItem.TraversalContext))
2746       Если (ensure(ConnectedPin.NodePin != nullptr))
2748         Объявляет — FOptimusRoutedConstNodePin CollectedNodePin{ConnectedPin.NodePin, ConnectedPin.TraversalContext};
2750         Если (!VisitedPins.Contains(CollectedNodePin))
2752           Вызывает VisitedPins.Add(CollectedNodePin)
2753           Вызывает WorkingSet.Enqueue(CollectedNodePin)
2759   Если (const UOptimusNode_LoopTerminal* LoopTerminal = Cast<const UOptimusNode_LoopTerminal>(Node))
2761     Если (LoopTerminal->GetTerminalType() == EOptimusTerminalType::Entry && ensure(!NodePin->GetDataDomain().IsSingleton()))
2763       Объявляет — const UOptimusNodePin* NextPin = LoopTerminal->GetPinCounterpart(NodePin, EOptimusTerminalType::Return, EOptimusNodePinDirection::Output);
2765       Объявляет — FOptimusRoutedConstNodePin CollectedNodePin{NextPin, WorkItem.TraversalContext};
2766       Если (!VisitedPins.Contains(CollectedNodePin))
2768         Вызывает VisitedPins.Add(CollectedNodePin)
2769         Вызывает WorkingSet.Enqueue({NextPin, WorkItem.TraversalContext})
2775 Возвращает false
```

<a id="sym-58577"></a>

## UOptimusNodeGraph::DoesNodeHaveMutableInput

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 2778 · function

```
bool UOptimusNodeGraph::DoesNodeHaveMutableInput(const UOptimusNode * InNode,const FOptimusPinTraversalContext & InContext) const
```

AST · строки 2778–2789

```
2780 Перебор — for (UOptimusNodePin* Pin : InNode->GetPinsByDirection(EOptimusNodePinDirection::Input, true))
2782   Если (IsPinMutable(Pin, InContext))
2784     Возвращает true
2788 Возвращает false
```

<a id="sym-58578"></a>

## UOptimusNodeGraph::GetLoopEntryTerminalForPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 2791 · function

```
TSet<FOptimusRoutedConstNode> UOptimusNodeGraph::GetLoopEntryTerminalForPin(const UOptimusNodePin * InNodePin,const FOptimusPinTraversalContext & InContext) const
```

AST · строки 2791–2877

```
2795 Объявляет — TSet<FOptimusRoutedConstNode> VisitedNodes;
2796 Объявляет — TSet<FOptimusRoutedConstNode> EntryTerminals;
2798 Объявляет — TQueue<FOptimusRoutedConstNode> WorkingSet;
2801 Объявляет — FOptimusRoutedConstNode StartNode;
2802 Если (InNodePin->GetDirection() == EOptimusNodePinDirection::Input)
2804   Объявляет — TArray<FOptimusRoutedNodePin> RoutedPins = GetConnectedPinsWithRouting(InNodePin, InContext);
2805   Если (RoutedPins.IsEmpty())
2810     Возвращает {}
2813   Вызывает check(RoutedPins.Num() == 1)
2814   Записывает в StartNode значение {RoutedPins[0].NodePin->GetOwningNode(), RoutedPins[0].TraversalContext}
2816 Иначе
2818   Записывает в StartNode значение {InNodePin->GetOwningNode(), InContext}
2821 Вызывает WorkingSet.Enqueue(StartNode)
2823 Объявляет — FOptimusRoutedConstNode WorkItem;
2824 Цикл с условием — while (WorkingSet.Dequeue(WorkItem))
2826   Объявляет — TArray<const UOptimusNodePin*> InputPins;
2827   Объявляет — const UOptimusNode* Node = WorkItem.Node;
2829   Если (const UOptimusNode_LoopTerminal* LoopTerminal = Cast<const UOptimusNode_LoopTerminal>(Node))
2831     Если (LoopTerminal->GetTerminalType() == EOptimusTerminalType::Entry)
2833       Вызывает EntryTerminals.Add(WorkItem)
2835     Переходит к следующей итерации — continue;
2838   Если (const IOptimusComputeKernelProvider* KernelProvider = Cast<const IOptimusComputeKernelProvider>(Node))
2840     Объявляет — const UOptimusNodePin* PrimaryGroupPin = KernelProvider->GetPrimaryGroupPin();
2842     Вызывает InputPins.Append(PrimaryGroupPin->GetSubPins())
2844   Иначе
2847     Перебор — for (const UOptimusNodePin* Pin: Node->GetPins())
2849       Если (Pin->GetDirection() == EOptimusNodePinDirection::Input)
2851         Вызывает InputPins.Add(Pin)
2857   Перебор — for (const UOptimusNodePin* Pin: InputPins)
2859     Перебор — for (const FOptimusRoutedNodePin& ConnectedPin: Pin->GetConnectedPinsWithRouting(WorkItem.TraversalContext))
2861       Если (ensure(ConnectedPin.NodePin != nullptr))
2863         Объявляет — UOptimusNode *NextNode = ConnectedPin.NodePin->GetOwningNode();
2864         Объявляет — FOptimusRoutedConstNode CollectedNode{NextNode, ConnectedPin.TraversalContext};
2866         Если (!VisitedNodes.Contains(CollectedNode))
2868           Вызывает VisitedNodes.Add(CollectedNode)
2869           Вызывает WorkingSet.Enqueue(CollectedNode)
2876 Возвращает EntryTerminals
```

<a id="sym-58579"></a>

## UOptimusNodeGraph::GetLoopEntryTerminalForNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 2879 · function

```
TSet<FOptimusRoutedConstNode> UOptimusNodeGraph::GetLoopEntryTerminalForNode(const UOptimusNode * InNode,const FOptimusPinTraversalContext & InContext) const
```

AST · строки 2879–2890

```
2883 Объявляет — TSet<FOptimusRoutedConstNode> ConnectedEntryTerminals;
2884 Перебор — for (UOptimusNodePin* Pin : InNode->GetPinsByDirection(EOptimusNodePinDirection::Input, true))
2886   Вызывает ConnectedEntryTerminals.Append(GetLoopEntryTerminalForPin(Pin, InContext))
2889 Возвращает ConnectedEntryTerminals
```

<a id="sym-58580"></a>

## UOptimusNodeGraph::GetPinLinks

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 2893 · function

```
TArray<const UOptimusNodeLink * > UOptimusNodeGraph::GetPinLinks(const UOptimusNodePin * InNodePin) const
```

AST · строки 2893–2912

```
2897 Объявляет — TArray<const UOptimusNodeLink*> PinLinks;
2898 Перебор — for (const int32 Index: GetAllLinkIndexesToPin(InNodePin))
2900   Объявляет — const UOptimusNodeLink* Link = Links[Index];
2902   Если (Link->GetNodeInputPin() == InNodePin)
2904     Вызывает PinLinks.Add(Link)
2906   Иначе
2906     Если (Link->GetNodeOutputPin() == InNodePin)
2908       Вызывает PinLinks.Add(Link)
2911 Возвращает PinLinks
```

<a id="sym-58581"></a>

## UOptimusNodeGraph::RemoveNodePairByIndex

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 2915 · function

```
void UOptimusNodeGraph::RemoveNodePairByIndex(int32 NodePairIndex)
```

AST · строки 2915–2922

```
2917 Объявляет — UOptimusNodePair* NodePair = NodePairs[NodePairIndex];
2919 Вызывает NodePairs.RemoveAt(NodePairIndex)
2921 Вызывает Optimus::RemoveObject(NodePair)
```

<a id="sym-58582"></a>

## UOptimusNodeGraph::RemoveLinkByIndex

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 2924 · function

```
void UOptimusNodeGraph::RemoveLinkByIndex(int32 LinkIndex)
```

AST · строки 2924–2934

```
2926 Объявляет — UOptimusNodeLink* Link = Links[LinkIndex];
2928 Вызывает Links.RemoveAt(LinkIndex)
2930 Вызывает Notify(EOptimusGraphNotifyType::LinkRemoved, Link)
2933 Вызывает Optimus::RemoveObject(Link)
```

<a id="sym-58583"></a>

## UOptimusNodeGraph::DoesLinkFormCycle

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 2936 · function

```
bool UOptimusNodeGraph::DoesLinkFormCycle(const UOptimusNode * InOutputNode,const UOptimusNode * InInputNode) const
```

AST · строки 2936–2992

```
2938 Если (!InOutputNode || !InInputNode)
2941   Возвращает false
2945 Если (InOutputNode == InInputNode)
2947   Возвращает true
2950 Объявляет — const UOptimusNode *CycleNode = InOutputNode;
2953 Объявляет — TSet<const UOptimusNode *> ProcessedNodes;
2954 Объявляет — TQueue<int32> QueuedLinks;
2956 Объявляет — auto EnqueueIndexes = [&QueuedLinks](TArray<int32> InArray) -> void { for (int32 Index : InArray) { QueuedLinks.Enqueue(Index); } };
2965 Вызывает EnqueueIndexes(GetAllLinkIndexesToNode(InInputNode, EOptimusNodePinDirection::Output))
2966 Вызывает ProcessedNodes.Add(InInputNode)
2968 Объявляет — int32 LinkIndex;
2969 Цикл с условием — while (QueuedLinks.Dequeue(LinkIndex))
2971   Объявляет — const UOptimusNodeLink *Link = Links[LinkIndex];
2973   Объявляет — const UOptimusNode *NextNode = Link->GetNodeInputPin()->GetOwningNode();
2975   Если (NextNode == CycleNode)
2978     Возвращает true
2983   Если (!ProcessedNodes.Contains(NextNode))
2985     Вызывает EnqueueIndexes(GetAllLinkIndexesToNode(NextNode, EOptimusNodePinDirection::Output))
2986     Вызывает ProcessedNodes.Add(NextNode)
2991 Возвращает false
```

<a id="sym-58584"></a>

## UOptimusNodeGraph::DoesLinkFormCycle::__anon41cda7872c02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 2957 · function

```
void UOptimusNodeGraph::DoesLinkFormCycle::__anon41cda7872c02(TArray<int32> InArray)
```

Лямбда AST · строки 2957–2962

```
2956 Захват лямбды — [&QueuedLinks]
2958 Перебор — for (int32 Index : InArray)
2960   Вызывает QueuedLinks.Enqueue(Index)
```

<a id="sym-58585"></a>

## UOptimusNodeGraph::Notify

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 2995 · function

```
void UOptimusNodeGraph::Notify(EOptimusGraphNotifyType InNotifyType,UObject * InSubject) const
```

AST · строки 2995–3015

```
2997 Если (InNotifyType == EOptimusGraphNotifyType::NodeDiagnosticLevelChanged)
2999   Если (UOptimusDeformer* Deformer = Cast<UOptimusDeformer>(GetCollectionRoot()))
3001     Вызывает Deformer->SetStatusFromDiagnostic(Cast<UOptimusNode>(InSubject)->GetDiagnosticLevel())
3004 Иначе
3004   Если (InNotifyType != EOptimusGraphNotifyType::NodePositionChanged && InNotifyType != EOptimusGraphNotifyType::PinExpansionChanged )
3008     Если (UOptimusDeformer* Deformer = Cast<UOptimusDeformer>(GetCollectionRoot()))
3010       Вызывает Deformer->MarkModified()
3014 Вызывает GraphNotifyDelegate.Broadcast(InNotifyType, const_cast<UOptimusNodeGraph*>(this), InSubject)
```

<a id="sym-58586"></a>

## UOptimusNodeGraph::GlobalNotify

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 3018 · function

```
void UOptimusNodeGraph::GlobalNotify(EOptimusGlobalNotifyType InNotifyType,UObject * InObject) const
```

AST · строки 3018–3026

```
3020 Объявляет — const UOptimusDeformer* Deformer = Cast<UOptimusDeformer>(GetCollectionRoot());
3021 Если (Deformer)
3023   Вызывает Deformer->Notify(InNotifyType, InObject)
```

<a id="sym-58587"></a>

## UOptimusNodeGraph::GetAllLinkIndexesToNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 3029 · function

```
TArray<int32> UOptimusNodeGraph::GetAllLinkIndexesToNode(const UOptimusNode * InNode,EOptimusNodePinDirection InDirection) const
```

AST · строки 3029–3049

```
3034 Объявляет — TArray<int32> LinkIndexes;
3035 Цикл — for (int32 LinkIndex = 0; LinkIndex < Links.Num(); LinkIndex++)
3037   Объявляет — const UOptimusNodeLink* Link = Links[LinkIndex];
3038   Если (ensure(Link != nullptr && Link->GetNodeOutputPin() != nullptr))
3040     Если ((Link->GetNodeOutputPin()->GetOwningNode() == InNode && InDirection != EOptimusNodePinDirection::Input) || (Link->GetNodeInputPin()->GetOwningNode() == InNode && InDirection != EOptimusNodePinDirection::Output))
3043       Вызывает LinkIndexes.Add(LinkIndex)
3048 Возвращает LinkIndexes
```

<a id="sym-58588"></a>

## UOptimusNodeGraph::GetAllLinkIndexesToNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 3052 · function

```
TArray<int32> UOptimusNodeGraph::GetAllLinkIndexesToNode(const UOptimusNode * InNode) const
```

Возвращает результат GetAllLinkIndexesToNode с аргументами InNode, EOptimusNodePinDirection::Unknown. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3052–3055

```
3054 Возвращает GetAllLinkIndexesToNode(InNode, EOptimusNodePinDirection::Unknown)
```

<a id="sym-58589"></a>

## UOptimusNodeGraph::GetAllLinkIndexesToPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 3058 · function

```
TArray<int32> UOptimusNodeGraph::GetAllLinkIndexesToPin(const UOptimusNodePin * InNodePin) const
```

AST · строки 3058–3077

```
3062 Объявляет — TArray<int32> LinkIndexes;
3063 Цикл — for (int32 LinkIndex = 0; LinkIndex < Links.Num(); LinkIndex++)
3065   Объявляет — const UOptimusNodeLink* Link = Links[LinkIndex];
3067   Если ((InNodePin->GetDirection() == EOptimusNodePinDirection::Input && Link->GetNodeInputPin() == InNodePin) || (InNodePin->GetDirection() == EOptimusNodePinDirection::Output && Link->GetNodeOutputPin() == InNodePin))
3072     Вызывает LinkIndexes.Add(LinkIndex)
3076 Возвращает LinkIndexes
```

<a id="sym-58590"></a>

## UOptimusNodeGraph::ConstructSubGraphPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 3079 · function

```
FString UOptimusNodeGraph::ConstructSubGraphPath(const FString & InSubGraphName) const
```

AST · строки 3079–3082

```
3081 Возвращает ConstructSubGraphPath(GetCollectionPath(), InSubGraphName)
```

<a id="sym-58591"></a>

## UOptimusNodeGraph::ConstructSubGraphPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 3084 · function

```
FString UOptimusNodeGraph::ConstructSubGraphPath(const FString & InGraphOwnerPath,const FString & InSubGraphName)
```

AST · строки 3084–3089

```
3086 Объявляет — FString SubGraphPath = InGraphOwnerPath + TEXT("/") + InSubGraphName;
3088 Возвращает SubGraphPath
```

<a id="sym-58592"></a>

## UOptimusNodeGraph::PostLoadReplaceAnimAttributeDataInterfaceNodeWithGenericDataInterfaceNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 3091 · function

```
void UOptimusNodeGraph::PostLoadReplaceAnimAttributeDataInterfaceNodeWithGenericDataInterfaceNode()
```

AST · строки 3091–3156

```
3093 Объявляет — TArray<UOptimusNode_AnimAttributeDataInterface*> DeprecatedAnimAtttributeNodes;
3095 Перебор — for (UOptimusNode* Node : Nodes)
3097   Если (UOptimusNode_AnimAttributeDataInterface* DeprecatedAnimAtttributeNode = Cast<UOptimusNode_AnimAttributeDataInterface>(Node))
3099     Вызывает DeprecatedAnimAtttributeNodes.Add(DeprecatedAnimAtttributeNode)
3103 Перебор — for (UOptimusNode_AnimAttributeDataInterface* Node : DeprecatedAnimAtttributeNodes)
3106   Объявляет — TArrayView<UOptimusNodePin* const> Pins = Node->GetPins();
3108   Объявляет — TMap<FName, TArray<UOptimusNodePin*>> ConnectedPinsMap;
3110   Перебор — for (UOptimusNodePin* Pin : Pins)
3112     Вызывает ConnectedPinsMap.Add(Pin->GetFName(), Pin->GetConnectedPins())
3115   Объявляет — FVector2D Position = Node->GetGraphPosition();
3117   Объявляет — UOptimusComputeDataInterface* NewDataInterfaceData = Node->GetDataInterface(this);
3119   Вызывает RemoveNodeDirect(Node, false /* remove all links as well */)
3121   Объявляет — auto BootstrapNodeFunc = [NewDataInterfaceData, Position](UOptimusNode* InNode) -> bool { UOptimusNode_DataInterface* DataInterfaceNode = Cast<UOptimusNode_DataInterface>(InNode); DataInterfaceNode->SetDataInterfaceClass(UOptimusAnimAttributeDataInterface::StaticClass()); // Replace the data interface Optimus::RenameObject(NewDataInterfaceData, nullptr, DataInterfaceNode); DataInterfaceNode->DataInterfaceData = NewDataInterfaceData; InNode->SetGraphPositionDirect(Position); return true; };
3134   Объявляет — FName NodeName = Optimus::GetUniqueNameForScope(this, UOptimusNode_DataInterface::StaticClass()->GetFName());
3135   Объявляет — UOptimusNode* NewNode = CreateNodeDirect(UOptimusNode_DataInterface::StaticClass(), NodeName, BootstrapNodeFunc);
3138   Перебор — for (UOptimusNodePin* Pin : NewNode->GetPins())
3140     Если (TArray<UOptimusNodePin*>* ConnectedPins = ConnectedPinsMap.Find(Pin->GetFName()))
3142       Перебор — for (UOptimusNodePin* ConnectedPin : *ConnectedPins)
3144         Если (Pin->GetDirection() == EOptimusNodePinDirection::Input)
3146           Вызывает AddLinkDirect(ConnectedPin, Pin)
3148         Иначе
3148           Если (Pin->GetDirection() == EOptimusNodePinDirection::Output)
3150             Вызывает AddLinkDirect(Pin, ConnectedPin)
```

<a id="sym-58593"></a>

## UOptimusNodeGraph::PostLoadReplaceAnimAttributeDataInterfaceNodeWithGenericDataInterfaceNode::__anon41cda7872d02

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 3122 · function

```
bool UOptimusNodeGraph::PostLoadReplaceAnimAttributeDataInterfaceNodeWithGenericDataInterfaceNode::__anon41cda7872d02(UOptimusNode* InNode)
```

Лямбда AST · строки 3122–3132

```
3121 Захват лямбды — [NewDataInterfaceData, Position]
3123 Объявляет — UOptimusNode_DataInterface* DataInterfaceNode = Cast<UOptimusNode_DataInterface>(InNode);
3124 Вызывает DataInterfaceNode->SetDataInterfaceClass(UOptimusAnimAttributeDataInterface::StaticClass())
3127 Вызывает Optimus::RenameObject(NewDataInterfaceData, nullptr, DataInterfaceNode)
3128 Записывает в DataInterfaceNode->DataInterfaceData значение NewDataInterfaceData
3130 Вызывает InNode->SetGraphPositionDirect(Position)
3131 Возвращает true
```

<a id="sym-58594"></a>

## UOptimusNodeGraph::GetActionStack

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 3159 · function

```
UOptimusActionStack * UOptimusNodeGraph::GetActionStack() const
```

AST · строки 3159–3168

```
3161 Объявляет — UOptimusDeformer *Deformer = Cast<UOptimusDeformer>(GetCollectionRoot());
3162 Если (!Deformer)
3164   Возвращает nullptr
3167 Возвращает Deformer->GetActionStack()
```

<a id="sym-58595"></a>

## UOptimusNodeGraph::GetCollectionOwner

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 3171 · function

```
IOptimusNodeGraphCollectionOwner * UOptimusNodeGraph::GetCollectionOwner() const
```

AST · строки 3171–3174

```
3173 Возвращает Cast<IOptimusNodeGraphCollectionOwner>(GetOuter())
```

<a id="sym-58596"></a>

## UOptimusNodeGraph::GetCollectionRoot

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 3177 · function

```
IOptimusNodeGraphCollectionOwner * UOptimusNodeGraph::GetCollectionRoot() const
```

AST · строки 3177–3185

```
3179 Если (GetCollectionOwner())
3181   Возвращает GetCollectionOwner()->GetCollectionRoot()
3184 Возвращает nullptr
```

<a id="sym-58597"></a>

## UOptimusNodeGraph::GetCollectionPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 3188 · function

```
FString UOptimusNodeGraph::GetCollectionPath() const
```

AST · строки 3188–3198

```
3190 Если (GetCollectionOwner())
3192   Если (const FString ParentPath = GetCollectionOwner()->GetCollectionPath(); !ParentPath.IsEmpty())
3194     Возвращает ParentPath + TEXT("/") + GetName()
3197 Возвращает GetName()
```

<a id="sym-58598"></a>

## UOptimusNodeGraph::FindGraphByName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 3201 · function

```
UOptimusNodeGraph * UOptimusNodeGraph::FindGraphByName(FName InGraphName) const
```

AST · строки 3201–3212

```
3203 Перебор — for (UOptimusNodeGraph* Graph : GetGraphs())
3205   Если (Graph->GetFName() == InGraphName)
3207     Возвращает Graph
3211 Возвращает nullptr
```

<a id="sym-58599"></a>

## UOptimusNodeGraph::CreateGraphDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 3214 · function

```
UOptimusNodeGraph * UOptimusNodeGraph::CreateGraphDirect(EOptimusNodeGraphType InType,FName InName,TOptional<int32> InInsertBefore)
```

AST · строки 3214–3242

```
3220 Если (InType != EOptimusNodeGraphType::SubGraph)
3222   Вызывает UE_LOGF(LogOptimusCore, Warning, "Only subgraphs can be added to other graphs")
3223   Возвращает nullptr
3226 Объявляет — UOptimusNodeSubGraph* Graph = NewObject<UOptimusNodeSubGraph>(this, UOptimusNodeSubGraph::StaticClass(), InName, RF_Transactional);
3228 Вызывает Graph->SetGraphType(EOptimusNodeGraphType::SubGraph)
3232 Если (InInsertBefore.IsSet())
3234   Если (!AddGraphDirect(Graph, InInsertBefore.GetValue()))
3236     Вызывает Optimus::RemoveObject(Graph)
3237     Возвращает nullptr
3241 Возвращает Graph
```

<a id="sym-58600"></a>

## UOptimusNodeGraph::AddGraphDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 3245 · function

```
bool UOptimusNodeGraph::AddGraphDirect(UOptimusNodeGraph * InGraph,int32 InInsertBefore)
```

AST · строки 3245–3270

```
3250 Если (InGraph == nullptr || InGraph->GetGraphType() != EOptimusNodeGraphType::SubGraph)
3252   Возвращает false
3256 Если (InInsertBefore == INDEX_NONE)
3258   Записывает в InInsertBefore значение SubGraphs.Num()
3260 Иначе
3262   Записывает в InInsertBefore значение FMath::Clamp(InInsertBefore, 0, SubGraphs.Num())
3265 Вызывает SubGraphs.Insert(InGraph, InInsertBefore)
3267 Вызывает GlobalNotify(EOptimusGlobalNotifyType::GraphAdded, InGraph)
3269 Возвращает true
```

<a id="sym-58601"></a>

## UOptimusNodeGraph::RemoveGraphDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 3273 · function

```
bool UOptimusNodeGraph::RemoveGraphDirect(UOptimusNodeGraph * InGraph,bool bInDeleteGraph)
```

AST · строки 3273–3301

```
3279 Объявляет — const int32 GraphIndex = SubGraphs.IndexOfByKey(InGraph);
3280 Если (GraphIndex == INDEX_NONE)
3282   Возвращает false
3285 Если (InGraph->GetGraphType() == EOptimusNodeGraphType::Update)
3287   Возвращает false
3290 Вызывает SubGraphs.RemoveAt(GraphIndex)
3292 Вызывает GlobalNotify(EOptimusGlobalNotifyType::GraphRemoved, InGraph)
3294 Если (bInDeleteGraph)
3297   Вызывает Optimus::RemoveObject(InGraph)
3300 Возвращает true
```

<a id="sym-58602"></a>

## UOptimusNodeGraph::MoveGraphDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 3304 · function

```
bool UOptimusNodeGraph::MoveGraphDirect(UOptimusNodeGraph * InGraph,int32 InInsertBefore)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3304–3310

```
3309 Возвращает false
```

<a id="sym-58603"></a>

## UOptimusNodeGraph::RenameGraphDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 3312 · function

```
bool UOptimusNodeGraph::RenameGraphDirect(UOptimusNodeGraph * InGraph,const FString & InNewName)
```

AST · строки 3312–3338

```
3314 Если (Optimus::RenameObject(InGraph, *InNewName, nullptr))
3316   Если (InGraph->GetGraphType() == EOptimusNodeGraphType::SubGraph)
3318     Перебор — for (UOptimusNode* Node : GetAllNodes())
3320       Если (UOptimusNode_SubGraphReference* SubGraphNode = Cast<UOptimusNode_SubGraphReference>(Node))
3322         Если (SubGraphNode->GetReferencedSubGraph() == InGraph)
3324           Вызывает SubGraphNode->RefreshSerializedSubGraphName()
3325           Вызывает Notify(EOptimusGraphNotifyType::NodeDisplayNameChanged, SubGraphNode)
3326           Выходит из ближайшего цикла или switch — break;
3332   Вызывает GlobalNotify(EOptimusGlobalNotifyType::GraphRenamed, InGraph)
3334   Возвращает true
3337 Возвращает false
```

<a id="sym-58604"></a>

## UOptimusNodeGraph::RenameGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 3341 · function

```
bool UOptimusNodeGraph::RenameGraph(UOptimusNodeGraph * InGraph,const FString & InNewName)
```

AST · строки 3341–3359

```
3347 Объявляет — const int32 GraphIndex = SubGraphs.IndexOfByKey(InGraph);
3348 Если (GraphIndex == INDEX_NONE)
3350   Возвращает false
3353 Если (!IsValidUserGraphName(InNewName))
3355   Возвращает false
3358 Возвращает GetActionStack()->RunAction<FOptimusNodeGraphAction_RenameGraph>(InGraph, FName(*InNewName))
3358 Операция — ;
```

<a id="sym-58605"></a>

## UOptimusNodeGraph::SetViewLocationAndZoom

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 3362 · function

```
void UOptimusNodeGraph::SetViewLocationAndZoom(const FVector2D & InViewLocation,float InViewZoom)
```

AST · строки 3362–3367

```
3364 Записывает в bViewLocationSet значение true
3365 Записывает в ViewLocation значение InViewLocation
3366 Записывает в ViewZoom значение InViewZoom
```

<a id="sym-58606"></a>

## UOptimusNodeGraph::GetViewLocationAndZoom

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeGraph.cpp, строка 3369 · function

```
bool UOptimusNodeGraph::GetViewLocationAndZoom(FVector2D & OutViewLocation,float & OutViewZoom) const
```

AST · строки 3369–3377

```
3371 Если (bViewLocationSet)
3373   Записывает в OutViewLocation значение ViewLocation
3374   Записывает в OutViewZoom значение ViewZoom
3376 Возвращает bViewLocationSet
```

<a id="sym-58607"></a>

## UOptimusNodePair::Contains

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePair.cpp, строка 11 · function

```
bool UOptimusNodePair::Contains(const UOptimusNode * InFirst,const UOptimusNode * InSecond) const
```

AST · строки 11–14

```
13 Возвращает (First == InFirst && Second == InSecond) || (First == InSecond && Second == InFirst)
```

<a id="sym-58608"></a>

## UOptimusNodePair::Contains

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePair.cpp, строка 16 · function

```
bool UOptimusNodePair::Contains(const UOptimusNode * InNode) const
```

AST · строки 16–19

```
18 Возвращает First == InNode || Second == InNode
```

<a id="sym-58609"></a>

## UOptimusNodePair::GetNodeCounterpart

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePair.cpp, строка 21 · function

```
UOptimusNode * UOptimusNodePair::GetNodeCounterpart(const UOptimusNode * InNode) const
```

AST · строки 21–34

```
23 Если (First == InNode)
25   Возвращает Second
28 Если (Second == InNode)
30   Возвращает First
33 Возвращает nullptr
```

<a id="sym-58610"></a>

## UOptimusNodePin::GetParentPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePin.cpp, строка 24 · function

```
UOptimusNodePin * UOptimusNodePin::GetParentPin()
```

AST · строки 24–27

```
26 Возвращает Cast<UOptimusNodePin>(GetOuter())
```

<a id="sym-58611"></a>

## UOptimusNodePin::GetParentPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePin.cpp, строка 29 · function

```
const UOptimusNodePin * UOptimusNodePin::GetParentPin() const
```

AST · строки 29–32

```
31 Возвращает Cast<const UOptimusNodePin>(GetOuter())
```

<a id="sym-58612"></a>

## UOptimusNodePin::GetNextPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePin.cpp, строка 34 · function

```
UOptimusNodePin * UOptimusNodePin::GetNextPin()
```

AST · строки 34–41

```
36 Объявляет — const TArrayView<UOptimusNodePin* const> Pins = GetParentPin() ? GetParentPin()->GetSubPins() : GetOwningNode()->GetPins();
37 Если (Pins.Last() == this)
38   Возвращает nullptr
40 Возвращает Pins[Pins.IndexOfByKey(this) + 1]
```

<a id="sym-58613"></a>

## UOptimusNodePin::GetNextPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePin.cpp, строка 43 · function

```
const UOptimusNodePin * UOptimusNodePin::GetNextPin() const
```

AST · строки 43–50

```
45 Объявляет — const TArrayView<UOptimusNodePin* const> Pins = GetParentPin() ? GetParentPin()->GetSubPins() : GetOwningNode()->GetPins();
46 Если (Pins.Last() == this)
47   Возвращает nullptr
49 Возвращает Pins[Pins.IndexOfByKey(this) + 1]
```

<a id="sym-58614"></a>

## UOptimusNodePin::GetRootPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePin.cpp, строка 53 · function

```
UOptimusNodePin * UOptimusNodePin::GetRootPin()
```

AST · строки 53–61

```
55 Объявляет — UOptimusNodePin* CurrentPin = this;
56 Цикл с условием — while (UOptimusNodePin* ParentPin = CurrentPin->GetParentPin())
58   Записывает в CurrentPin значение ParentPin
60 Возвращает CurrentPin
```

<a id="sym-58615"></a>

## UOptimusNodePin::GetRootPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePin.cpp, строка 63 · function

```
const UOptimusNodePin * UOptimusNodePin::GetRootPin() const
```

AST · строки 63–71

```
65 Объявляет — const UOptimusNodePin* CurrentPin = this;
66 Цикл с условием — while (const UOptimusNodePin* ParentPin = CurrentPin->GetParentPin())
68   Записывает в CurrentPin значение ParentPin
70 Возвращает CurrentPin
```

<a id="sym-58616"></a>

## UOptimusNodePin::GetOwningNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePin.cpp, строка 74 · function

```
UOptimusNode * UOptimusNodePin::GetOwningNode() const
```

AST · строки 74–78

```
76 Объявляет — const UOptimusNodePin* RootPin = GetRootPin();
77 Возвращает Cast<UOptimusNode>(RootPin->GetOuter())
```

<a id="sym-58617"></a>

## UOptimusNodePin::GetPinNamePath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePin.cpp, строка 81 · function

```
TArray<FName> UOptimusNodePin::GetPinNamePath() const
```

AST · строки 81–101

```
83 Объявляет — TArray<const UOptimusNodePin*> Pins;
84 Вызывает Pins.Reserve(4)
85 Объявляет — const UOptimusNodePin* CurrentPin = this;
86 Цикл с условием — while (CurrentPin)
88   Вызывает Pins.Add(CurrentPin)
89   Записывает в CurrentPin значение CurrentPin->GetParentPin()
92 Объявляет — TArray<FName> Path;
93 Вызывает Path.Reserve(Pins.Num())
95 Цикл — for (int32 i = Pins.Num(); i-- > 0; /**/)
97   Вызывает Path.Add(Pins[i]->GetFName())
100 Возвращает Path
```

<a id="sym-58618"></a>

## UOptimusNodePin::GetUniqueName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePin.cpp, строка 104 · function

```
FName UOptimusNodePin::GetUniqueName() const
```

AST · строки 104–107

```
106 Возвращает *FString::JoinBy(GetPinNamePath(), TEXT("."), [](const FName& N) { return N.ToString(); })
```

<a id="sym-58619"></a>

## UOptimusNodePin::GetUniqueName::__anon0105f8dc0102

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePin.cpp, строка 106 · function

```
UOptimusNodePin::GetUniqueName::__anon0105f8dc0102(const FName& N)
```

Лямбда AST · строки 106–106

```
106 Захват лямбды — []
106 Возвращает N.ToString()
```

<a id="sym-58620"></a>

## UOptimusNodePin::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePin.cpp, строка 110 · function

```
FText UOptimusNodePin::GetDisplayName() const
```

AST · строки 110–117

```
112 Объявляет — const FOptimusDataTypeHandle BoolType = FOptimusDataTypeRegistry::Get().FindType(*FBoolProperty::StaticClass());
113 Объявляет — const bool bIsBool = GetDataType() == BoolType;
115 Объявляет — const FString PinName = !DisplayName.IsNone() ? DisplayName.ToString() : GetName();
116 Возвращает FText::FromString(FName::NameToDisplayString(PinName, bIsBool))
```

<a id="sym-58621"></a>

## UOptimusNodePin::GetTooltipText

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePin.cpp, строка 120 · function

```
FText UOptimusNodePin::GetTooltipText() const
```

AST · строки 120–147

```
123 Если (bIsGroupingPin)
125   Возвращает FText::GetEmpty()
128 Если (DataDomain.IsSingleton())
130   Если (DataType->ShaderValueType.IsValid())
132     Возвращает FText::FormatOrdered(LOCTEXT("OptimusNodePin_Tooltip_ShaderValue", "Name:\t{0}\nType:\t{1} ({2})\nStorage:\tValue"), FText::FromString(GetName()), DataType->DisplayName, FText::FromString(DataType->ShaderValueType->ToString()) )
135   Иначе
137     Возвращает FText::FormatOrdered(LOCTEXT("OptimusNodePin_Tooltip_Value", "Name:\t{0}\nType:\t{1}\nStorage:\tValue"), FText::FromString(GetName()), DataType->DisplayName)
141 Иначе
143   Возвращает FText::FormatOrdered(LOCTEXT("OptimusNodePin_Tooltip_Resource", "Name:\t{0}\nType:\t{1} ({2})\nStorage:\tResource\nDomain:\t{3}"), FText::FromString(GetName()), DataType->DisplayName, FText::FromString(DataType->ShaderValueType->ToString()), FText::FromString(DataDomain.GetDisplayName()))
```

<a id="sym-58622"></a>

## UOptimusNodePin::GetPinPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePin.cpp, строка 150 · function

```
FString UOptimusNodePin::GetPinPath() const
```

AST · строки 150–156

```
152 Возвращает UOptimusNodeGraph::ConstructPath( GetOwningNode()->GetOwningGraph()->GetCollectionPath(), GetOwningNode()->GetName(), GetUniqueName().ToString())
```

<a id="sym-58623"></a>

## UOptimusNodePin::GetPinNamePathFromString

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePin.cpp, строка 159 · function

```
TArray<FName> UOptimusNodePin::GetPinNamePathFromString(const FStringView InPinPathString)
```

AST · строки 159–187

```
162 Объявляет — TArray<FStringView, TInlineAllocator<4>> PinPathParts;
163 Объявляет — FStringView PinPathView(InPinPathString);
165 Объявляет — int32 Index = INDEX_NONE;
166 Цикл с условием — while(PinPathView.FindChar(TCHAR('.'), Index))
168   Если (Index > 0)
170     Вызывает PinPathParts.Add(PinPathView.Mid(0, Index))
172   Записывает в PinPathView значение PinPathView.Mid(Index + 1)
174 Если (!PinPathView.IsEmpty())
176   Вызывает PinPathParts.Add(PinPathView)
179 Объявляет — TArray<FName> PinPath;
180 Вызывает PinPath.Reserve(PinPathParts.Num())
181 Перебор — for (FStringView PinPathPart : PinPathParts)
184   Вызывает PinPath.Emplace(PinPathPart, FNAME_Find)
186 Возвращает PinPath
```

<a id="sym-58624"></a>

## UOptimusNodePin::GetComponentSourceBindings

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePin.cpp, строка 190 · function

```
TSet<UOptimusComponentSourceBinding * > UOptimusNodePin::GetComponentSourceBindings(const FOptimusPinTraversalContext & InContext) const
```

AST · строки 190–193

```
192 Возвращает GetOwningNode()->GetOwningGraph()->GetComponentSourceBindingsForPin(this, InContext)
```

<a id="sym-58625"></a>

## UOptimusNodePin::GetComponentSourceBindingsRecursively

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePin.cpp, строка 195 · function

```
TSet<UOptimusComponentSourceBinding * > UOptimusNodePin::GetComponentSourceBindingsRecursively(const FOptimusPinTraversalContext & InContext) const
```

AST · строки 195–207

```
197 Объявляет — TArray<UOptimusNodePin*> PinsToConsider = GetSubPinsRecursively(true);
199 Объявляет — TSet<UOptimusComponentSourceBinding*> Bindings;
201 Перебор — for (const UOptimusNodePin* Pin : PinsToConsider)
203   Вызывает Bindings.Append(Pin->GetComponentSourceBindings(InContext))
206 Возвращает Bindings
```

<a id="sym-58626"></a>

## UOptimusNodePin::IsMutable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePin.cpp, строка 209 · function

```
bool UOptimusNodePin::IsMutable(const FOptimusPinTraversalContext & InContext) const
```

AST · строки 209–212

```
211 Возвращает GetOwningNode()->GetOwningGraph()->IsPinMutable(this, InContext)
```

<a id="sym-58627"></a>

## UOptimusNodePin::GetPropertyFromPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePin.cpp, строка 215 · function

```
FProperty * UOptimusNodePin::GetPropertyFromPin() const
```

AST · строки 215–244

```
217 Объявляет — UStruct *ScopeStruct = GetOwningNode()->GetClass();
218 Объявляет — TArray<FName> NamePath = GetPinNamePath();
220 Объявляет — FProperty* Property = nullptr;
221 Цикл — for (int32 Index = 0; Index < NamePath.Num(); Index++)
223   Записывает в Property значение ScopeStruct->FindPropertyByName(NamePath[Index])
224   Если (!Property)
226     Возвращает nullptr
229   Если (Index == (NamePath.Num() - 1))
231     Выходит из ближайшего цикла или switch — break;
234   Объявляет — FStructProperty *StructProperty = CastField<FStructProperty>(Property);
235   Если (!StructProperty)
237     Возвращает nullptr
240   Записывает в ScopeStruct значение StructProperty->Struct
243 Возвращает Property
```

<a id="sym-58628"></a>

## UOptimusNodePin::GetPropertyValuePtr

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePin.cpp, строка 248 · function

```
uint8 * UOptimusNodePin::GetPropertyValuePtr() const
```

AST · строки 248–281

```
251 Объявляет — TArray<const FProperty*> PropertyHierarchy;
252 Вызывает PropertyHierarchy.Reserve(4)
253 Объявляет — const UOptimusNodePin* CurrentPin = this;
254 Цикл с условием — while (CurrentPin)
256   Объявляет — const FProperty *Property = CurrentPin->GetPropertyFromPin();
257   Если (!Property)
259     Возвращает nullptr
262   Вызывает PropertyHierarchy.Add(Property)
263   Записывает в CurrentPin значение CurrentPin->GetParentPin()
266 Объявляет — UObject* NodeObject = GetOwningNode();
267 Объявляет — uint8 *NodeData = nullptr;
268 Цикл — for (int32 Index = PropertyHierarchy.Num(); Index-- > 0; /**/)
270   Объявляет — const FProperty* Property = PropertyHierarchy[Index];
271   Если (NodeData)
273     Записывает в NodeData значение Property->ContainerPtrToValuePtr<uint8>(NodeData)
275   Иначе
277     Записывает в NodeData значение Property->ContainerPtrToValuePtr<uint8>(NodeObject)
280 Возвращает NodeData
```

<a id="sym-58629"></a>

## UOptimusNodePin::GetValueAsString

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePin.cpp, строка 284 · function

```
FString UOptimusNodePin::GetValueAsString() const
```

AST · строки 284–298

```
286 Объявляет — FString ValueString;
290 Объявляет — const FProperty *Property = GetPropertyFromPin();
291 Объявляет — const uint8 *ValueData = GetPropertyValuePtr();
292 Если (Property && ValueData)
294   Вызывает Property->ExportTextItem_Direct(ValueString, ValueData, nullptr, GetOwningNode(), PPF_None)
297 Возвращает ValueString
```

<a id="sym-58630"></a>

## UOptimusNodePin::SetValueFromString

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePin.cpp, строка 302 · function

```
bool UOptimusNodePin::SetValueFromString(const FString & InStringValue)
```

AST · строки 302–305

```
304 Возвращает GetActionStack()->RunAction<FOptimusNodeAction_SetPinValue>(this, InStringValue)
```

<a id="sym-58631"></a>

## UOptimusNodePin::SetValueFromStringDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePin.cpp, строка 308 · function

```
bool UOptimusNodePin::SetValueFromStringDirect(const FString & InStringValue)
```

AST · строки 308–342

```
310 Объявляет — FProperty* Property = GetPropertyFromPin();
311 Объявляет — uint8* ValueData = GetPropertyValuePtr();
313 Объявляет — bool bSuccess = false;
315 Если (ensure(Property) && ValueData)
317   Объявляет — UOptimusNode* Node = GetOwningNode();
319   Ветка препроцессора — #if WITH_EDITOR
320     Объявляет — FEditPropertyChain PropertyChain;
321     Вызывает PropertyChain.AddHead(Property)
322     Вызывает Node->PreEditChange(PropertyChain)
327   Записывает в bSuccess значение Property->ImportText_Direct(*InStringValue, ValueData, Node, PPF_None) != nullptr
329   Ветка препроцессора — #if WITH_EDITOR
333     Объявляет — FPropertyChangedEvent ChangedEvent(GetRootPin()->GetPropertyFromPin(), EPropertyChangeType::ValueSet);
334     Объявляет — FPropertyChangedChainEvent ChangedChainEvent(PropertyChain, ChangedEvent);
335     Вызывает Node->PostEditChangeChainProperty(ChangedChainEvent)
338   Вызывает Notify(EOptimusGraphNotifyType::PinValueChanged)
341 Возвращает bSuccess
```

<a id="sym-58632"></a>

## UOptimusNodePin::VerifyValue

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePin.cpp, строка 344 · function

```
bool UOptimusNodePin::VerifyValue(const FString & InStringValue) const
```

AST · строки 344–385

```
346 Объявляет — const FProperty *Property = GetPropertyFromPin();
347 Если (!Property)
350   Возвращает false
353 Если (CastField<FBoolProperty>(Property))
356   Объявляет — const FCoreTexts& CoreTexts = FCoreTexts::Get();
357   Возвращает InStringValue == TEXT("1") || InStringValue == TEXT("True") || InStringValue == *CoreTexts.True.ToString() || InStringValue == TEXT("Yes") || InStringValue == *CoreTexts.Yes.ToString() || InStringValue == TEXT("0") || InStringValue == TEXT("False") || InStringValue == *CoreTexts.False.ToString() || InStringValue == TEXT("No") || InStringValue == *CoreTexts.No.ToString()
368 Иначе
368   Если (CastField<FIntProperty>(Property))
370     Возвращает FDefaultValueHelper::IsStringValidInteger(InStringValue)
372   Иначе
372     Если (CastField<FFloatProperty>(Property))
374       Возвращает FDefaultValueHelper::IsStringValidFloat(InStringValue)
376     Иначе
376       Если (CastField<FObjectProperty>(Property))
379         Возвращает true
381       Иначе
383         Возвращает false
```

<a id="sym-58633"></a>

## UOptimusNodePin::GetSubPinsRecursively

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePin.cpp, строка 388 · function

```
TArray<UOptimusNodePin * > UOptimusNodePin::GetSubPinsRecursively(bool bInIncludeThisPin) const
```

AST · строки 388–413

```
392 Объявляет — TArray<UOptimusNodePin*> CollectedPins;
393 Объявляет — TQueue<UOptimusNodePin*> PinQueue;
395 Вызывает PinQueue.Enqueue(const_cast<UOptimusNodePin*>(this))
396 Если (bInIncludeThisPin)
398   Вызывает CollectedPins.Add(const_cast<UOptimusNodePin*>(this))
400 Объявляет — UOptimusNodePin *WorkingPin = nullptr;
401 Цикл с условием — while (PinQueue.Dequeue(WorkingPin))
403   Перебор — for (UOptimusNodePin *SubPin: WorkingPin->SubPins)
405     Вызывает CollectedPins.Add(SubPin)
406     Если (!SubPin->SubPins.IsEmpty())
408       Вызывает PinQueue.Enqueue(SubPin)
412 Возвращает CollectedPins
```

<a id="sym-58634"></a>

## UOptimusNodePin::GetConnectedPins

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePin.cpp, строка 416 · function

```
TArray<UOptimusNodePin * > UOptimusNodePin::GetConnectedPins() const
```

AST · строки 416–424

```
418 Объявляет — UOptimusNodeGraph* Graph = GetOwningNode()->GetOwningGraph();
419 Если (ensure(Graph != nullptr))
421   Возвращает Graph->GetConnectedPins(this)
423 Возвращает {}
```

<a id="sym-58635"></a>

## UOptimusNodePin::GetConnectedPinsWithRouting

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePin.cpp, строка 427 · function

```
TArray<FOptimusRoutedNodePin> UOptimusNodePin::GetConnectedPinsWithRouting(const FOptimusPinTraversalContext & InContext) const
```

AST · строки 427–432

```
431 Возвращает GetOwningNode()->GetOwningGraph()->GetConnectedPinsWithRouting(this, InContext)
```

<a id="sym-58636"></a>

## UOptimusNodePin::CanCannect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePin.cpp, строка 435 · function

```
bool UOptimusNodePin::CanCannect(const UOptimusNodePin * InOtherPin,FString * OutReason) const
```

AST · строки 435–492

```
437 Если (!ensure(InOtherPin))
439   Если (OutReason)
441     Записывает в *OutReason значение TEXT("No pin given.")
443   Возвращает false
447 Если (!GetOwningNode()->CanConnectPinToPin(*this, *InOtherPin, OutReason))
449   Возвращает false
453 Если (!InOtherPin->GetOwningNode()->CanConnectPinToPin(*InOtherPin, *this, OutReason))
455   Возвращает false
458 Если (IsGroupingPin() || InOtherPin->IsGroupingPin())
461   Объявляет — FOptimusDataTypeHandle ComponentSourceType = FOptimusDataTypeRegistry::Get().FindType(*UOptimusComponentSourceBinding::StaticClass());
463   Если (DataType == ComponentSourceType || InOtherPin->DataType == ComponentSourceType)
465     Возвращает true
468   Возвращает false
471 Объявляет — const UOptimusNodePin *OutputPin = Direction == EOptimusNodePinDirection::Output ? this : InOtherPin;
472 Объявляет — const UOptimusNodePin* InputPin = Direction == EOptimusNodePinDirection::Input ? this : InOtherPin;
475 Если (!((DataType->ShaderValueType.IsValid() && InOtherPin->DataType->ShaderValueType.IsValid() && DataType->ShaderValueType == InOtherPin->DataType->ShaderValueType) || DataType == InOtherPin->DataType))
481   Если (OutReason)
483     Записывает в *OutReason значение FString::Printf(TEXT("Incompatible pin types (%s vs %s)."), *OutputPin->GetDataType()->DisplayName.ToString(), *InputPin->GetDataType()->DisplayName.ToString())
487   Возвращает false
491 Возвращает FOptimusDataDomain::AreCompatible(OutputPin->DataDomain, InputPin->DataDomain, OutReason)
```

<a id="sym-58637"></a>

## UOptimusNodePin::SetIsExpanded

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePin.cpp, строка 495 · function

```
void UOptimusNodePin::SetIsExpanded(bool bInIsExpanded)
```

AST · строки 495–500

```
499 Вызывает GetOwningNode()->SetPinExpanded(this, bInIsExpanded)
```

<a id="sym-58638"></a>

## UOptimusNodePin::GetIsExpanded

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePin.cpp, строка 503 · function

```
bool UOptimusNodePin::GetIsExpanded() const
```

AST · строки 503–506

```
505 Возвращает GetOwningNode()->GetPinExpanded(this)
```

<a id="sym-58639"></a>

## UOptimusNodePin::PostLoad

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePin.cpp, строка 509 · function

```
void UOptimusNodePin::PostLoad()
```

AST с фрагментами · строки 509–529

```
511 Вызывает UObject::PostLoad()
513 Перебор — for (UOptimusNodePin* SubPin : SubPins)
515   Вызывает SubPin->ConditionalPostLoad()
519 Если (GetLinkerCustomVersion(FOptimusObjectVersion::GUID) < FOptimusObjectVersion::DataDomainExpansion)
521   Вызывает DataDomain.BackCompFixupLevels()
522   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (StorageType_DEPRECATED == EOptimusNodePinStorageType::Value)
525   Записывает в DataDomain значение FOptimusDataDomain()
527   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-58640"></a>

## UOptimusNodePin::InitializeWithData

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePin.cpp, строка 532 · function

```
void UOptimusNodePin::InitializeWithData(EOptimusNodePinDirection InDirection,FOptimusDataDomain InDataDomain,FOptimusDataTypeRef InDataTypeRef)
```

AST · строки 532–541

```
538 Записывает в Direction значение InDirection
539 Записывает в DataDomain значение InDataDomain
540 Записывает в DataType значение InDataTypeRef
```

<a id="sym-58641"></a>

## UOptimusNodePin::InitializeWithGrouping

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePin.cpp, строка 544 · function

```
void UOptimusNodePin::InitializeWithGrouping(EOptimusNodePinDirection InDirection)
```

AST · строки 544–550

```
548 Записывает в Direction значение InDirection
549 Записывает в bIsGroupingPin значение true
```

<a id="sym-58642"></a>

## UOptimusNodePin::AddSubPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePin.cpp, строка 553 · function

```
void UOptimusNodePin::AddSubPin(UOptimusNodePin * InSubPin,UOptimusNodePin * InBeforePin)
```

AST · строки 553–564

```
558 Объявляет — int32 Index = SubPins.Num();
559 Если (InBeforePin && ensure(SubPins.IndexOfByKey(InBeforePin) != INDEX_NONE))
561   Записывает в Index значение SubPins.IndexOfByKey(InBeforePin)
563 Вызывает SubPins.Insert(InSubPin, Index)
```

<a id="sym-58643"></a>

## UOptimusNodePin::ClearSubPins

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePin.cpp, строка 567 · function

```
void UOptimusNodePin::ClearSubPins()
```

AST · строки 567–575

```
569 Перебор — for (UOptimusNodePin* Pin: SubPins)
572   Вызывает Optimus::RemoveObject(Pin)
574 Вызывает SubPins.Reset()
```

<a id="sym-58644"></a>

## UOptimusNodePin::SetDataType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePin.cpp, строка 578 · function

```
bool UOptimusNodePin::SetDataType(FOptimusDataTypeRef InDataType)
```

AST · строки 578–601

```
580 Объявляет — FOptimusDataTypeHandle DataTypeHandle = InDataType.Resolve();
581 Если (!DataTypeHandle)
583   Возвращает false
586 Если (DataTypeHandle == GetDataType())
588   Возвращает false
592 Если (!DataDomain.IsSingleton() && !EnumHasAllFlags(DataTypeHandle->UsageFlags, EOptimusDataTypeUsageFlags::Resource))
595   Возвращает false
598 Записывает в DataType значение InDataType
600 Возвращает true
```

<a id="sym-58645"></a>

## UOptimusNodePin::SetName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePin.cpp, строка 604 · function

```
bool UOptimusNodePin::SetName(FName InName)
```

AST · строки 604–616

```
606 Если (GetFName() == InName)
608   Возвращает false
611 Вызывает Rename(*InName.ToString(), nullptr)
613 Вызывает Notify(EOptimusGraphNotifyType::PinRenamed)
615 Возвращает true
```

<a id="sym-58646"></a>

## UOptimusNodePin::SetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePin.cpp, строка 618 · function

```
bool UOptimusNodePin::SetDisplayName(const FName & InDisplayName)
```

AST · строки 618–627

```
620 Если (DisplayName == InDisplayName)
622   Возвращает false
624 Записывает в DisplayName значение InDisplayName
626 Возвращает true
```

<a id="sym-58647"></a>

## UOptimusNodePin::Notify

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePin.cpp, строка 629 · function

```
void UOptimusNodePin::Notify(EOptimusGraphNotifyType InNotifyType) const
```

AST · строки 629–634

```
631 Объявляет — const UOptimusNodeGraph *Graph = GetOwningNode()->GetOwningGraph();
633 Вызывает Graph->Notify(InNotifyType, const_cast<UOptimusNodePin*>(this))
```

<a id="sym-58648"></a>

## UOptimusNodePin::GetActionStack

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodePin.cpp, строка 637 · function

```
UOptimusActionStack * UOptimusNodePin::GetActionStack() const
```

AST · строки 637–640

```
639 Возвращает GetOwningNode()->GetActionStack()
```

<a id="sym-58649"></a>

## UOptimusNodeSubGraph::UOptimusNodeSubGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeSubGraph.cpp, строка 17 · function

```
UOptimusNodeSubGraph::UOptimusNodeSubGraph()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-58650"></a>

## UOptimusNodeSubGraph::GetBindingDeclaration

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeSubGraph.cpp, строка 21 · function

```
FString UOptimusNodeSubGraph::GetBindingDeclaration(FName BindingName) const
```

AST · строки 21–24

```
23 Возвращает {}
```

<a id="sym-58651"></a>

## UOptimusNodeSubGraph::GetBindingSupportAtomicCheckBoxVisibility

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeSubGraph.cpp, строка 26 · function

```
bool UOptimusNodeSubGraph::GetBindingSupportAtomicCheckBoxVisibility(FName BindingName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–29

```
28 Возвращает false
```

<a id="sym-58652"></a>

## UOptimusNodeSubGraph::GetBindingSupportReadCheckBoxVisibility

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeSubGraph.cpp, строка 31 · function

```
bool UOptimusNodeSubGraph::GetBindingSupportReadCheckBoxVisibility(FName BindingName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–34

```
33 Возвращает false
```

<a id="sym-58653"></a>

## UOptimusNodeSubGraph::GetTypeUsageFlags

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeSubGraph.cpp, строка 36 · function

```
EOptimusDataTypeUsageFlags UOptimusNodeSubGraph::GetTypeUsageFlags(const FOptimusDataDomain & InDataDomain) const
```

AST · строки 36–44

```
38 Если (InDataDomain.IsSingleton())
40   Возвращает EOptimusDataTypeUsageFlags::PinType
43 Возвращает EOptimusDataTypeUsageFlags::Resource
```

<a id="sym-58654"></a>

## UOptimusNodeSubGraph::GetDefaultComponentBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeSubGraph.cpp, строка 46 · function

```
UOptimusComponentSourceBinding * UOptimusNodeSubGraph::GetDefaultComponentBinding(const FOptimusPinTraversalContext & InTraversalContext) const
```

AST · строки 46–55

```
48 Объявляет — UOptimusNode_GraphTerminal* EntryNode = GetTerminalNode(EOptimusTerminalType::Entry);
49 Если (!ensure(EntryNode))
51   Возвращает nullptr
54 Возвращает EntryNode->GetDefaultComponentBinding(InTraversalContext)
```

<a id="sym-58655"></a>

## UOptimusNodeSubGraph::GetTerminalNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeSubGraph.cpp, строка 57 · function

```
UOptimusNode_GraphTerminal * UOptimusNodeSubGraph::GetTerminalNode(EOptimusTerminalType InTerminalType) const
```

AST · строки 57–71

```
59 Перебор — for (UOptimusNode* Node : GetAllNodes())
61   Если (UOptimusNode_GraphTerminal* TerminalNode = Cast<UOptimusNode_GraphTerminal>(Node))
63     Если (TerminalNode->TerminalType == InTerminalType)
65       Возвращает TerminalNode
70 Возвращает nullptr
```

<a id="sym-58656"></a>

## UOptimusNodeSubGraph::PostEditChangeProperty

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeSubGraph.cpp, строка 74 · function

```
void UOptimusNodeSubGraph::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 74–107

```
76 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
78 Если (PropertyChangedEvent.ChangeType & EPropertyChangeType::ValueSet)
80   Если (CastField<FArrayProperty>(PropertyChangedEvent.Property) && PropertyChangedEvent.GetArrayIndex(PropertyChangedEvent.GetPropertyName().ToString()) == INDEX_NONE)
83     Вызывает PropertyArrayPasted(PropertyChangedEvent)
85   Иначе
87     Вызывает PropertyValueChanged(PropertyChangedEvent)
91 Иначе
91   Если (PropertyChangedEvent.ChangeType & EPropertyChangeType::ArrayAdd)
93     Вызывает PropertyArrayItemAdded(PropertyChangedEvent)
95   Иначе
95     Если (PropertyChangedEvent.ChangeType & EPropertyChangeType::ArrayRemove)
97       Вызывает PropertyArrayItemRemoved(PropertyChangedEvent)
99     Иначе
99       Если (PropertyChangedEvent.ChangeType & EPropertyChangeType::ArrayClear)
101         Вызывает PropertyArrayCleared(PropertyChangedEvent)
103       Иначе
103         Если (PropertyChangedEvent.ChangeType & EPropertyChangeType::ArrayMove)
105           Вызывает PropertyArrayItemMoved(PropertyChangedEvent)
```

<a id="sym-58657"></a>

## UOptimusNodeSubGraph::SanitizeBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeSubGraph.cpp, строка 111 · function

```
void UOptimusNodeSubGraph::SanitizeBinding(FOptimusParameterBinding & InOutBinding,FName InOldName,bool bInAllowParameter)
```

AST · строки 111–124

```
113 Записывает в InOutBinding.Name значение GetSanitizedBindingName(InOutBinding.Name, InOldName)
115 Если (!InOutBinding.DataType.IsValid())
117   Записывает в InOutBinding.DataType значение FOptimusDataTypeRegistry::Get().FindType(*FFloatProperty::StaticClass())
120 Если (!bInAllowParameter && InOutBinding.DataDomain.IsSingleton())
122   Записывает в InOutBinding.DataDomain значение FOptimusDataDomain(TArray<FName>({UOptimusSkeletalMeshComponentSource::Domains::Vertex}))
```

<a id="sym-58658"></a>

## UOptimusNodeSubGraph::GetSanitizedBindingName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeSubGraph.cpp, строка 126 · function

```
FName UOptimusNodeSubGraph::GetSanitizedBindingName(FName InNewName,FName InOldName)
```

AST · строки 126–147

```
128 Объявляет — FName Name = InNewName;
130 Если (Name == NAME_None)
132   Записывает в Name значение TEXT("EmptyName")
135 Записывает в Name значение Optimus::GetSanitizedNameForHlsl(Name)
137 Если (Name != InOldName)
139   Объявляет — const UOptimusNode_GraphTerminal* EntryNode = GetTerminalNode(EOptimusTerminalType::Entry);
140   Объявляет — const UOptimusNode_GraphTerminal* ReturnNode = GetTerminalNode(EOptimusTerminalType::Return);
142   Записывает в Name значение UOptimusNode::GetAvailablePinNameStable(EntryNode, Name)
143   Записывает в Name значение UOptimusNode::GetAvailablePinNameStable(ReturnNode, Name)
146 Возвращает Name
```

<a id="sym-58659"></a>

## UOptimusNodeSubGraph::PropertyArrayPasted

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeSubGraph.cpp, строка 150 · function

```
void UOptimusNodeSubGraph::PropertyArrayPasted(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 150–174

```
152 Объявляет — FOptimusParameterBindingArray* BindingArrayPtr = nullptr;
153 Объявляет — bool bAllowParameter = false;
154 Если (InPropertyChangedEvent.GetMemberPropertyName() == InputBindingsPropertyName)
156   Записывает в BindingArrayPtr значение &InputBindings
157   Записывает в bAllowParameter значение true
160 Иначе
160   Если (InPropertyChangedEvent.GetMemberPropertyName() == OutputBindingsPropertyName)
162     Записывает в BindingArrayPtr значение &OutputBindings
163     Записывает в bAllowParameter значение true
166 Если (BindingArrayPtr)
168   Перебор — for (FOptimusParameterBinding& Binding : *BindingArrayPtr)
170     Вызывает SanitizeBinding(Binding, NAME_None, bAllowParameter)
172   Вызывает OnBindingArrayPastedDelegate.Broadcast(InPropertyChangedEvent.GetMemberPropertyName())
```

<a id="sym-58660"></a>

## UOptimusNodeSubGraph::PropertyValueChanged

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeSubGraph.cpp, строка 176 · function

```
void UOptimusNodeSubGraph::PropertyValueChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 176–209

```
178 Объявляет — UOptimusNode_GraphTerminal* EntryNode = GetTerminalNode(EOptimusTerminalType::Entry);
179 Объявляет — UOptimusNode_GraphTerminal* ReturnNode = GetTerminalNode(EOptimusTerminalType::Return);
181 Объявляет — FOptimusParameterBindingArray* BindingArrayPtr = nullptr;
182 Объявляет — TArray<UOptimusNodePin*> BindingPins;
183 Объявляет — bool bAllowParameter = false;
184 Если (InPropertyChangedEvent.GetMemberPropertyName() == InputBindingsPropertyName)
186   Записывает в BindingArrayPtr значение &InputBindings
187   Записывает в bAllowParameter значение true
188   Записывает в BindingPins значение EntryNode->GetBindingPins()
190 Иначе
190   Если (InPropertyChangedEvent.GetMemberPropertyName() == OutputBindingsPropertyName)
192     Записывает в BindingArrayPtr значение &OutputBindings
193     Записывает в bAllowParameter значение false
194     Записывает в BindingPins значение ReturnNode->GetBindingPins()
197 Если (BindingArrayPtr)
199   Вызывает check(BindingArrayPtr->Num() == BindingPins.Num())
201   Цикл — for (int32 Index = 0; Index < BindingArrayPtr->Num(); Index++)
203     Объявляет — FOptimusParameterBinding& Binding = (*BindingArrayPtr)[Index];
204     Вызывает SanitizeBinding(Binding, BindingPins[Index]->GetFName(), bAllowParameter)
207   Вызывает OnBindingValueChangedDelegate.Broadcast(InPropertyChangedEvent.GetMemberPropertyName())
```

<a id="sym-58661"></a>

## UOptimusNodeSubGraph::PropertyArrayItemAdded

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeSubGraph.cpp, строка 211 · function

```
void UOptimusNodeSubGraph::PropertyArrayItemAdded(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 211–232

```
213 Объявляет — FOptimusParameterBindingArray* BindingArrayPtr = nullptr;
215 Объявляет — bool bAllowParameter = false;
216 Если (InPropertyChangedEvent.GetMemberPropertyName() == InputBindingsPropertyName)
218   Записывает в BindingArrayPtr значение &InputBindings
219   Записывает в bAllowParameter значение true
221 Иначе
221   Если (InPropertyChangedEvent.GetMemberPropertyName() == OutputBindingsPropertyName)
223     Записывает в BindingArrayPtr значение &OutputBindings
224     Записывает в bAllowParameter значение false
227 Если (BindingArrayPtr)
229   Вызывает SanitizeBinding(BindingArrayPtr->Last(), NAME_None, bAllowParameter)
230   Вызывает OnBindingArrayItemAddedDelegate.Broadcast(InPropertyChangedEvent.GetMemberPropertyName())
```

<a id="sym-58662"></a>

## UOptimusNodeSubGraph::PropertyArrayItemRemoved

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeSubGraph.cpp, строка 234 · function

```
void UOptimusNodeSubGraph::PropertyArrayItemRemoved(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 234–237

```
236 Вызывает OnBindingArrayItemRemovedDelegate.Broadcast(InPropertyChangedEvent.GetMemberPropertyName())
```

<a id="sym-58663"></a>

## UOptimusNodeSubGraph::PropertyArrayCleared

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeSubGraph.cpp, строка 239 · function

```
void UOptimusNodeSubGraph::PropertyArrayCleared(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 239–242

```
241 Вызывает OnBindingArrayClearedDelegate.Broadcast(InPropertyChangedEvent.GetMemberPropertyName())
```

<a id="sym-58664"></a>

## UOptimusNodeSubGraph::PropertyArrayItemMoved

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNodeSubGraph.cpp, строка 244 · function

```
void UOptimusNodeSubGraph::PropertyArrayItemMoved(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 244–247

```
246 Вызывает OnBindingArrayItemMovedDelegate.Broadcast(InPropertyChangedEvent.GetMemberPropertyName())
```

<a id="sym-58665"></a>

## UOptimusNode_Comment::PostEditChangeProperty

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode_Comment.cpp, строка 14 · function

```
void UOptimusNode_Comment::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 14–19

```
16 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
18 Вызывает OnPropertyChangedDelegate.ExecuteIfBound(this)
```

<a id="sym-58666"></a>

## UOptimusNode_Comment::SetSize

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode_Comment.cpp, строка 22 · function

```
bool UOptimusNode_Comment::SetSize(const UE::Slate::FDeprecateVector2DParameter & InSize)
```

AST · строки 22–25

```
24 Возвращает GetActionStack()->RunAction<FOptimusCommentNodeAction_ResizeNode>(this, FVector2D(InSize))
```

<a id="sym-58667"></a>

## UOptimusNode_Comment::SetSizeDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode_Comment.cpp, строка 27 · function

```
bool UOptimusNode_Comment::SetSizeDirect(const FVector2f & InNewSize)
```

AST · строки 27–39

```
29 Если (Size == InNewSize || InNewSize.ContainsNaN())
31   Возвращает false
34 Записывает в Size значение InNewSize
36 Вызывает OnPropertyChangedDelegate.ExecuteIfBound(this)
38 Возвращает true
```

<a id="sym-58668"></a>

## UOptimusNode_Comment::SetComment

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusNode_Comment.cpp, строка 41 · function

```
void UOptimusNode_Comment::SetComment(const FString & InNewComment)
```

AST · строки 41–50

```
44 Если (ensure(Comment != InNewComment))
46   Вызывает Modify()
47   Записывает в Comment значение InNewComment
48   Вызывает OnPropertyChangedDelegate.ExecuteIfBound(this)
```

<a id="sym-58669"></a>

## UOptimusResourceDescription::GetOwningDeformer

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusResourceDescription.cpp, строка 13 · function

```
UOptimusDeformer * UOptimusResourceDescription::GetOwningDeformer() const
```

AST · строки 13–17

```
15 Объявляет — const UOptimusResourceContainer* Container = CastChecked<UOptimusResourceContainer>(GetOuter());
16 Возвращает Container ? CastChecked<UOptimusDeformer>(Container->GetOuter()) : nullptr
```

<a id="sym-58670"></a>

## UOptimusResourceDescription::GetIndex

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusResourceDescription.cpp, строка 20 · function

```
int32 UOptimusResourceDescription::GetIndex() const
```

AST · строки 20–24

```
22 Объявляет — const UOptimusResourceContainer* Container = CastChecked<UOptimusResourceContainer>(GetOuter());
23 Возвращает Container->Descriptions.IndexOfByKey(this)
```

<a id="sym-58671"></a>

## UOptimusResourceDescription::PostLoad

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusResourceDescription.cpp, строка 27 · function

```
void UOptimusResourceDescription::PostLoad()
```

AST · строки 27–47

```
29 Вызывает Super::PostLoad()
31 Если (DataInterface)
34   Записывает в DataInterface->DataDomain значение DataDomain
35   Записывает в DataInterface->ComponentSourceBinding значение ComponentBinding
39 Объявляет — const FOptimusDataTypeHandle FloatDataType = FOptimusDataTypeRegistry::Get().FindType(*FFloatProperty::StaticClass());
40 Объявляет — const FOptimusDataTypeHandle DoubleDataType = FOptimusDataTypeRegistry::Get().FindType(*FDoubleProperty::StaticClass());
42 Если (DataType == DoubleDataType)
44   Записывает в DataType значение FloatDataType
45   Операция — (void)MarkPackageDirty()
```

<a id="sym-58672"></a>

## UOptimusResourceDescription::PostEditChangeProperty

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusResourceDescription.cpp, строка 51 · function

```
void UOptimusResourceDescription::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 51–131

```
55 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
57 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
59 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UOptimusResourceDescription, ResourceName))
61   Объявляет — UOptimusDeformer *Deformer = GetOwningDeformer();
62   Если (ensure(Deformer))
68     Записывает в ResourceName значение Optimus::GetUniqueNameForScope(GetOuter(), ResourceName)
69     Вызывает Rename(*ResourceName.ToString(), nullptr)
71     Объявляет — constexpr bool bForceChange = true;
72     Вызывает Deformer->RenameResource(this, ResourceName, bForceChange)
75 Иначе
75   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FOptimusDataTypeRef, TypeName))
77     Объявляет — UOptimusDeformer *Deformer = GetOwningDeformer();
78     Если (ensure(Deformer))
82       Объявляет — constexpr bool bForceChange = true;
83       Вызывает Deformer->SetResourceDataType(this, DataType, bForceChange)
84       Если (DataInterface)
87         Записывает в DataInterface->ValueType значение DataType->ShaderValueType
91   Иначе
91     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UOptimusResourceDescription, ComponentBinding))
93       Если (IsValidComponentBinding())
95         Объявляет — UOptimusDeformer *Deformer = GetOwningDeformer();
96         Если (ensure(Deformer))
99           Вызывает Deformer->SetResourceDataDomain(this, GetDataDomainFromComponentBinding())
101           Если (DataInterface)
104             Записывает в DataInterface->DataDomain значение DataDomain
105             Записывает в DataInterface->ComponentSourceBinding значение ComponentBinding
110     Иначе
110       Если ( PropertyName == GET_MEMBER_NAME_CHECKED(UOptimusResourceDescription, DataDomain) || PropertyName == GET_MEMBER_NAME_CHECKED(FOptimusDataDomain, Type) || PropertyName == GET_MEMBER_NAME_CHECKED(FOptimusDataDomain, DimensionNames) || PropertyName == GET_MEMBER_NAME_CHECKED(FOptimusDataDomain, Expression) )
116         Объявляет — UOptimusDeformer *Deformer = GetOwningDeformer();
117         Если (ensure(Deformer))
121           Объявляет — constexpr bool bForceChange = true;
122           Вызывает Deformer->SetResourceDataDomain(this, DataDomain, bForceChange)
124           Если (DataInterface)
127             Записывает в DataInterface->DataDomain значение DataDomain
```

<a id="sym-58673"></a>

## UOptimusResourceDescription::PreEditUndo

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusResourceDescription.cpp, строка 134 · function

```
void UOptimusResourceDescription::PreEditUndo()
```

AST · строки 134–139

```
136 Вызывает Super::PreEditUndo()
138 Записывает в ResourceNameForUndo значение ResourceName
```

<a id="sym-58674"></a>

## UOptimusResourceDescription::PostEditUndo

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusResourceDescription.cpp, строка 142 · function

```
void UOptimusResourceDescription::PostEditUndo()
```

AST · строки 142–151

```
144 Вызывает Super::PostEditUndo()
146 Если (ResourceNameForUndo != ResourceName)
148   Объявляет — const UOptimusDeformer *Deformer = GetOwningDeformer();
149   Вызывает Deformer->Notify(EOptimusGlobalNotifyType::ResourceRenamed, this)
```

<a id="sym-58675"></a>

## UOptimusResourceDescription::IsValidComponentBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusResourceDescription.cpp, строка 153 · function

```
bool UOptimusResourceDescription::IsValidComponentBinding() const
```

AST · строки 153–156

```
155 Возвращает ComponentBinding.IsValid() && !ComponentBinding->GetComponentSource()->GetExecutionDomains().IsEmpty()
```

<a id="sym-58676"></a>

## UOptimusResourceDescription::GetDataDomainFromComponentBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusResourceDescription.cpp, строка 158 · function

```
FOptimusDataDomain UOptimusResourceDescription::GetDataDomainFromComponentBinding() const
```

AST · строки 158–161

```
160 Возвращает FOptimusDataDomain(TArray<FName>{ComponentBinding->GetComponentSource()->GetExecutionDomains()[0]})
```

<a id="sym-58677"></a>

## IMPLEMENT_SCENE_EXTENSION

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusSkinnedMeshTrackingExtension.cpp, строка 11 · prototype

```
IMPLEMENT_SCENE_EXTENSION(FOptimusSkinnedMeshTrackingExtension)
```

[Одноимённые определения макроса](macros.md#macro-665)

<a id="sym-58678"></a>

## FOptimusSkinnedMeshTrackingExtension::FUpdater::DECLARE_SCENE_EXTENSION_UPDATER

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusSkinnedMeshTrackingExtension.cpp, строка 19 · prototype

```
FOptimusSkinnedMeshTrackingExtension::FUpdater::DECLARE_SCENE_EXTENSION_UPDATER(FUpdater,FOptimusSkinnedMeshTrackingExtension)
```

[Одноимённые определения макроса](macros.md#macro-362)

<a id="sym-58679"></a>

## FOptimusSkinnedMeshTrackingExtension::FUpdater::FUpdater

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusSkinnedMeshTrackingExtension.cpp, строка 22 · function

```
FOptimusSkinnedMeshTrackingExtension::FUpdater::FUpdater(FOptimusSkinnedMeshTrackingExtension & InExtension)
```

AST · строки 22–25

```
23 Инициализирует — : Extension(InExtension)
24 Пустое тело функции.
```

<a id="sym-58680"></a>

## FOptimusSkinnedMeshTrackingExtension::FUpdater::PreSceneUpdate

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusSkinnedMeshTrackingExtension.cpp, строка 27 · function

```
void FOptimusSkinnedMeshTrackingExtension::FUpdater::PreSceneUpdate(FRDGBuilder & GraphBuilder,const FScenePreUpdateChangeSet & ChangeSet)
```

AST · строки 27–35

```
31 Перебор — for (FPrimitiveSceneInfo* PrimitiveSceneInfo : ChangeSet.RemovedPrimitiveSceneInfos)
33   Вызывает Extension.ComponentDataMap.Remove(PrimitiveSceneInfo->PrimitiveComponentId)
```

<a id="sym-58681"></a>

## FOptimusSkinnedMeshTrackingExtension::CreateUpdater

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusSkinnedMeshTrackingExtension.cpp, строка 41 · function

```
ISceneExtensionUpdater * FOptimusSkinnedMeshTrackingExtension::CreateUpdater()
```

AST · строки 41–44

```
43 Возвращает new FUpdater(*this)
```

<a id="sym-58682"></a>

## FOptimusSkinnedMeshTrackingExtension::MarkDeformed

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusSkinnedMeshTrackingExtension.cpp, строка 50 · function

```
void FOptimusSkinnedMeshTrackingExtension::MarkDeformed(FRDGBuilder & GraphBuilder,FSceneInterface * SceneInterface,FPrimitiveComponentId ComponentId,FSkeletalMeshObject * MeshObject,EMeshDeformerOutputBuffer OutputBuffers,FName ExecutionGroup)
```

AST · строки 50–101

```
54 Если (!SceneInterface || !MeshObject || !ComponentId.IsValid())
56   Завершает вызов без значения
59 Объявляет — FOptimusSkinnedMeshTrackingExtension* Extension = Get(SceneInterface);
60 Если (!Extension)
62   Завершает вызов без значения
65 Объявляет — FComponentData& Data = Extension->ComponentDataMap.FindOrAdd(ComponentId);
68 Если (Data.DeformedFrame != GFrameNumberRenderThread)
70   Записывает в Data.DeformedFrame значение GFrameNumberRenderThread
72   Объявляет — const int32 LodIndex = MeshObject->GetLOD();
77   Объявляет — bool bInvalidatePreviousPosition = false;
78   Если (LodIndex != Data.LastLodIndex)
80     Записывает в Data.LastLodIndex значение LodIndex
81     Записывает в bInvalidatePreviousPosition значение true
85   Вызывает FSkeletalMeshDeformerHelpers::UpdateVertexFactoryBufferOverrides( GraphBuilder, MeshObject, LodIndex, bInvalidatePreviousPosition)
89   Записывает в Data.EndOfFrameUpdateOutputBuffers значение EMeshDeformerOutputBuffer::None
90   Записывает в Data.BeginInitViewsOutputBuffers значение EMeshDeformerOutputBuffer::None
93 Если (ExecutionGroup == ComputeTaskExecutionGroup::EndOfFrameUpdate)
95   Обновляет Data.EndOfFrameUpdateOutputBuffers операцией |= с OutputBuffers
97 Иначе
97   Если (ExecutionGroup == ComputeTaskExecutionGroup::BeginInitViews)
99     Обновляет Data.BeginInitViewsOutputBuffers операцией |= с OutputBuffers
```

<a id="sym-58683"></a>

## FOptimusSkinnedMeshTrackingExtension::GetReadableDeformedBuffers

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusSkinnedMeshTrackingExtension.cpp, строка 103 · function

```
EMeshDeformerOutputBuffer FOptimusSkinnedMeshTrackingExtension::GetReadableDeformedBuffers(FSceneInterface * SceneInterface,FPrimitiveComponentId ComponentId,FName ReaderExecutionGroup,bool bIsPrimaryComponent)
```

AST · строки 103–137

```
107 Объявляет — FOptimusSkinnedMeshTrackingExtension* Extension = Get(SceneInterface);
108 Если (!Extension)
110   Возвращает EMeshDeformerOutputBuffer::None
113 Объявляет — const FComponentData* Data = Extension->ComponentDataMap.Find(ComponentId);
114 Если (!Data || Data->DeformedFrame != GFrameNumberRenderThread)
117   Возвращает EMeshDeformerOutputBuffer::None
120 Объявляет — EMeshDeformerOutputBuffer Result = EMeshDeformerOutputBuffer::None;
122 Если (bIsPrimaryComponent)
125   Записывает в Result значение Data->EndOfFrameUpdateOutputBuffers | Data->BeginInitViewsOutputBuffers
127 Иначе
130   Если (ReaderExecutionGroup == ComputeTaskExecutionGroup::BeginInitViews)
132     Записывает в Result значение Data->EndOfFrameUpdateOutputBuffers
136 Возвращает Result
```

<a id="sym-58684"></a>

## FOptimusSkinnedMeshTrackingExtension::Get

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusSkinnedMeshTrackingExtension.cpp, строка 139 · function

```
FOptimusSkinnedMeshTrackingExtension * FOptimusSkinnedMeshTrackingExtension::Get(FSceneInterface * SceneInterface)
```

AST · строки 139–153

```
141 Если (!SceneInterface)
143   Возвращает nullptr
146 Объявляет — FScene* RenderScene = SceneInterface->GetRenderScene();
147 Если (!RenderScene)
149   Возвращает nullptr
152 Возвращает RenderScene->GetExtensionPtr<FOptimusSkinnedMeshTrackingExtension>()
```

<a id="sym-58685"></a>

## FOptimusSkinnedMeshTrackingExtension::CreateUpdater

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusSkinnedMeshTrackingExtension.h, строка 36 · prototype

```
ISceneExtensionUpdater * FOptimusSkinnedMeshTrackingExtension::CreateUpdater()
```

[Разбор связанной реализации](symbols-0059.md#sym-58681)

Комментарий исходника

```
~ ISceneExtension interface
```

<a id="sym-58686"></a>

## FOptimusSkinnedMeshTrackingExtension::MarkDeformed

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusSkinnedMeshTrackingExtension.h, строка 43 · prototype

```
void FOptimusSkinnedMeshTrackingExtension::MarkDeformed(FRDGBuilder & GraphBuilder,FSceneInterface * SceneInterface,FPrimitiveComponentId ComponentId,FSkeletalMeshObject * MeshObject,EMeshDeformerOutputBuffer OutputBuffers,FName ExecutionGroup)
```

[Разбор связанной реализации](symbols-0059.md#sym-58682)

Комментарий исходника

```
RT: Mark a component as deformed by Optimus. 
Adds a RDG pass to make sure the passthrough vertex factory bind to buffers allocated by Optimus.
Also keeps track of the deformer geometry buffers that Optimus writes to during the dispatch of each execution group
```

<a id="sym-58687"></a>

## FOptimusSkinnedMeshTrackingExtension::GetReadableDeformedBuffers

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusSkinnedMeshTrackingExtension.h, строка 60 · prototype

```
EMeshDeformerOutputBuffer FOptimusSkinnedMeshTrackingExtension::GetReadableDeformedBuffers(FSceneInterface * SceneInterface,FPrimitiveComponentId ComponentId,FName ReaderExecutionGroup,bool bIsPrimaryComponent)
```

[Разбор связанной реализации](symbols-0059.md#sym-58683)

Комментарий исходника

```
RT: Returns which deformer output buffers are safe to read for a given component.
For primary component reads (bIsPrimaryComponent=true), all recorded output buffers are returned
since deformer instances on the same component are dispatched sequentially.
For secondary component reads, only output buffers from execution groups that dispatched earlier
than the reader's execution group are returned — same-group cross-component reads are excluded
because their relative dispatch order is not guaranteed.
```

<a id="sym-58688"></a>

## FOptimusSkinnedMeshTrackingExtension::Get

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusSkinnedMeshTrackingExtension.h, строка 69 · prototype

```
FOptimusSkinnedMeshTrackingExtension * FOptimusSkinnedMeshTrackingExtension::Get(FSceneInterface * SceneInterface)
```

[Разбор связанной реализации](symbols-0059.md#sym-58684)

<a id="sym-58689"></a>

## UOptimusSource::SetSource

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusSource.cpp, строка 8 · function

```
void UOptimusSource::SetSource(const FString & InText)
```

AST · строки 8–13

```
10 Записывает в SourceText значение InText
12 Вызывает Modify()
```

<a id="sym-58690"></a>

## UOptimusSource::PostEditChangeProperty

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusSource.cpp, строка 17 · function

```
void UOptimusSource::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 17–24

```
19 Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UOptimusSource, AdditionalSources))
22   Вызывает AdditionalSources.Remove(this)
```

<a id="sym-58691"></a>

## UOptimusSource::GetVirtualPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusSource.cpp, строка 28 · function

```
FString UOptimusSource::GetVirtualPath() const
```

AST · строки 28–33

```
30 Объявляет — FString ShaderPathName = GetPathName();
31 Вызывает Optimus::ConvertObjectPathToShaderFilePath(ShaderPathName)
32 Возвращает ShaderPathName
```

<a id="sym-58692"></a>

## UOptimusSource::GetNameForShaderTextEditor

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusSource.cpp, строка 37 · function

```
FString UOptimusSource::GetNameForShaderTextEditor() const
```

AST · строки 37–40

```
39 Возвращает GetFName().ToString()
```

<a id="sym-58693"></a>

## UOptimusSource::IsShaderTextReadOnly

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusSource.cpp, строка 42 · function

```
bool UOptimusSource::IsShaderTextReadOnly() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–45

```
44 Возвращает false
```

<a id="sym-58694"></a>

## FOptimusValidatedName::IsValid

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusValidatedName.cpp, строка 7 · function

```
bool FOptimusValidatedName::IsValid(FString const & InName,FText * OutReason,FText const * InErrorCtx)
```

AST · строки 7–12

```
9 Объявляет — static const TCHAR* InvalidCharacters = TEXT("\"\\' ,.|&!~\n\r\t@#/(){}[]=;:^%$`");
11 Возвращает FName::IsValidXName(InName, InvalidCharacters, OutReason, InErrorCtx)
```

<a id="sym-58695"></a>

## FOptimusValidatedName::SerializeFromMismatchedTag

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusValidatedName.cpp, строка 14 · function

```
bool FOptimusValidatedName::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 14–30

```
16 Если (Tag.Type == NAME_NameProperty)
18   Операция — Slot << Name
19   Возвращает true
21 Если (Tag.Type == NAME_StrProperty)
23   Объявляет — FString InName;
24   Операция — Slot << InName
25   Записывает в Name значение FName(InName)
26   Возвращает true
29 Возвращает false
```

<a id="sym-58696"></a>

## UOptimusValueContainerGeneratorClass::Link

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusValueContainer.cpp, строка 11 · function

```
void UOptimusValueContainerGeneratorClass::Link(FArchive & Ar,bool bRelinkExistingProperties)
```

AST · строки 11–18

```
13 Вызывает Super::Link(Ar, bRelinkExistingProperties)
17 Вызывает AssembleReferenceTokenStream(/*bForce=*/true)
```

<a id="sym-58697"></a>

## UOptimusValueContainerGeneratorClass::GetClassForType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusValueContainer.cpp, строка 21 · function

```
UClass * UOptimusValueContainerGeneratorClass::GetClassForType(UPackage * InPackage,FOptimusDataTypeRef InDataType)
```

AST · строки 21–61

```
23 Объявляет — const FString ClassName = TEXT("OptimusValueContainer_") + InDataType.TypeName.ToString();
26 Объявляет — UOptimusValueContainerGeneratorClass *TypeClass = FindObject<UOptimusValueContainerGeneratorClass>(InPackage, *ClassName);
27 Если (!TypeClass)
29   Объявляет — UClass *ParentClass = UOptimusValueContainer::StaticClass();
31   Записывает в TypeClass значение NewObject<UOptimusValueContainerGeneratorClass>(InPackage, *ClassName)
32   Вызывает TypeClass->SetSuperStruct(ParentClass)
33   Записывает в TypeClass->PropertyLink значение ParentClass->PropertyLink
36   Обновляет TypeClass->ClassFlags операцией |= с CLASS_Hidden
39   Записывает в TypeClass->DataType значение InDataType
42   Объявляет — FProperty* DefaultValueProp = InDataType->CreateProperty(TypeClass, ValuePropertyName);
43   Обновляет DefaultValueProp->PropertyFlags операцией |= с CPF_Edit
45   Ветка препроцессора — #if WITH_EDITOR
46     Объявляет — const FName CategoryMetaName = TEXT("Category");
47     Вызывает DefaultValueProp->SetMetaData(CategoryMetaName, TEXT("Value"))
51   Вызывает TypeClass->AddCppProperty(DefaultValueProp)
54   Вызывает TypeClass->Bind()
55   Вызывает TypeClass->StaticLink(true)
58   Операция — (void)TypeClass->GetDefaultObject()
60 Возвращает TypeClass
```

<a id="sym-58698"></a>

## UOptimusValueContainerGeneratorClass::RefreshClassForType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusValueContainer.cpp, строка 63 · function

```
UClass * UOptimusValueContainerGeneratorClass::RefreshClassForType(UPackage * InPackage,FOptimusDataTypeRef InDataType)
```

AST · строки 63–79

```
65 Объявляет — const FString ClassName = TEXT("OptimusValueContainer_") + InDataType.TypeName.ToString();
68 Объявляет — UOptimusValueContainerGeneratorClass *TypeClass = FindObject<UOptimusValueContainerGeneratorClass>(InPackage, *ClassName);
70 Если (TypeClass)
72   Объявляет — const FString DeprecatedClassName = FString(TEXT("Deprecated_")) + ClassName + FGuid::NewGuid().ToString();
73   Вызывает TypeClass->Rename(*DeprecatedClassName, GetTransientPackage(), REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
75   Обновляет TypeClass->ClassFlags операцией |= с CLASS_NewerVersionExists
78 Возвращает GetClassForType(InPackage, InDataType)
```

<a id="sym-58699"></a>

## UOptimusValueContainer::PostLoad

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusValueContainer.cpp, строка 81 · function

```
void UOptimusValueContainer::PostLoad()
```

AST · строки 81–91

```
83 Вызывает Super::PostLoad()
85 Если (!GetClass()->GetOuter()->IsA<UPackage>())
89   Вызывает Optimus::RenameObject(GetClass(), nullptr, GetPackage())
```

<a id="sym-58700"></a>

## UOptimusValueContainer::MakeValueContainer

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusValueContainer.cpp, строка 93 · function

```
UOptimusValueContainer * UOptimusValueContainer::MakeValueContainer(UObject * InOwner,FOptimusDataTypeRef InDataTypeRef)
```

AST · строки 93–98

```
95 Объявляет — const UClass* Class = UOptimusValueContainerGeneratorClass::GetClassForType(InOwner->GetPackage(), InDataTypeRef);
97 Возвращает NewObject<UOptimusValueContainer>(InOwner, Class)
```

<a id="sym-58701"></a>

## UOptimusValueContainer::MakeValueContainerStruct

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusValueContainer.cpp, строка 100 · function

```
FOptimusValueContainerStruct UOptimusValueContainer::MakeValueContainerStruct()
```

AST · строки 100–117

```
102 Объявляет — FOptimusValueContainerStruct OtherContainer;
104 Объявляет — UOptimusValueContainerGeneratorClass* Class = Cast<UOptimusValueContainerGeneratorClass>(GetClass());
105 Объявляет — const FProperty* ValueProperty = Class->PropertyLink;
107 Объявляет — FOptimusDataTypeRef DataType = GetValueType();
108 Если (ensure(ValueProperty) && ensure(DataType.IsValid()))
110   Объявляет — TArrayView<const uint8> ValueData(ValueProperty->ContainerPtrToValuePtr<uint8>(this), ValueProperty->GetSize());
112   Вызывает OtherContainer.SetType(DataType.Resolve())
113   Вызывает OtherContainer.SetValue(DataType, ValueData)
116 Возвращает OtherContainer
```

<a id="sym-58702"></a>

## UOptimusValueContainer::GetValueType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusValueContainer.cpp, строка 119 · function

```
FOptimusDataTypeRef UOptimusValueContainer::GetValueType() const
```

AST · строки 119–127

```
121 Объявляет — UOptimusValueContainerGeneratorClass* Class = Cast<UOptimusValueContainerGeneratorClass>(GetClass());
122 Если (ensure(Class))
124   Возвращает Class->DataType
126 Возвращает {}
```

<a id="sym-58703"></a>

## UOptimusValueContainer::GetShaderValue

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusValueContainer.cpp, строка 129 · function

```
FShaderValueContainer UOptimusValueContainer::GetShaderValue() const
```

AST · строки 129–146

```
131 Объявляет — UOptimusValueContainerGeneratorClass* Class = Cast<UOptimusValueContainerGeneratorClass>(GetClass());
132 Объявляет — const FProperty* ValueProperty = Class->PropertyLink;
134 Объявляет — FOptimusDataTypeRef DataType = GetValueType();
135 Если (ensure(ValueProperty) && ensure(DataType.IsValid()))
137   Объявляет — TArrayView<const uint8> ValueData(ValueProperty->ContainerPtrToValuePtr<uint8>(this), ValueProperty->GetSize());
138   Объявляет — FShaderValueContainer ValueResult = DataType->MakeShaderValue();
139   Если (DataType->ConvertPropertyValueToShader(ValueData, ValueResult))
141     Возвращает ValueResult
145 Возвращает {}
```

<a id="sym-58704"></a>

## FOptimusValueContainerStruct::IsInitialized

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusValueContainerStruct.cpp, строка 9 · function

```
bool FOptimusValueContainerStruct::IsInitialized() const
```

AST · строки 9–12

```
11 Возвращает Value.GetNumPropertiesInBag() == 1
```

<a id="sym-58705"></a>

## FOptimusValueContainerStruct::SetType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusValueContainerStruct.cpp, строка 14 · function

```
void FOptimusValueContainerStruct::SetType(FOptimusDataTypeRef InDataType)
```

AST · строки 14–18

```
16 Вызывает Value.Reset()
17 Вызывает Value.AddProperty(ValuePropertyName, InDataType->CreateProperty(nullptr, ValuePropertyName))
```

<a id="sym-58706"></a>

## FOptimusValueContainerStruct::SetValue

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusValueContainerStruct.cpp, строка 20 · function

```
void FOptimusValueContainerStruct::SetValue(FOptimusDataTypeRef InDataType,TArrayView<const uint8> InValue)
```

AST · строки 20–28

```
22 Объявляет — const FProperty* Property = GetValueProperty();
24 Если (ensure(Property->SameType(InDataType->CreateProperty(nullptr, NAME_None))))
26   Вызывает Property->CopyCompleteValue(Value.GetMutableValue().GetMemory(), InValue.GetData())
```

<a id="sym-58707"></a>

## FOptimusValueContainerStruct::GetShaderValue

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusValueContainerStruct.cpp, строка 30 · function

```
FShaderValueContainer FOptimusValueContainerStruct::GetShaderValue(FOptimusDataTypeRef InDataType) const
```

AST · строки 30–45

```
32 Объявляет — const FProperty* Property = GetValueProperty();
34 Если (ensure(InDataType.IsValid()) && ensure(Property))
36   Объявляет — TArrayView<const uint8> ValueData(Property->ContainerPtrToValuePtr<uint8>(Value.GetValue().GetMemory()), Property->GetSize());
37   Объявляет — FShaderValueContainer ValueResult = InDataType->MakeShaderValue();
38   Если (InDataType->ConvertPropertyValueToShader(ValueData, ValueResult))
40     Возвращает ValueResult
44 Возвращает {}
```

<a id="sym-58708"></a>

## FOptimusValueContainerStruct::GetValueAsString

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusValueContainerStruct.cpp, строка 47 · function

```
FString FOptimusValueContainerStruct::GetValueAsString() const
```

AST · строки 47–58

```
49 Если (const FProperty* Property = GetValueProperty())
51   Объявляет — FString ValueStr;
52   Вызывает Property->ExportTextItem_InContainer(ValueStr, GetValueMemory(), nullptr, nullptr, PPF_None)
54   Возвращает ValueStr
57 Возвращает {}
```

<a id="sym-58709"></a>

## FOptimusValueContainerStruct::GetValueProperty

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusValueContainerStruct.cpp, строка 60 · function

```
const FProperty * FOptimusValueContainerStruct::GetValueProperty() const
```

AST · строки 60–70

```
62 Вызывает check(Value.GetNumPropertiesInBag() == 1)
64 Объявляет — const UPropertyBag* BagStruct = Value.GetPropertyBagStruct();
65 Объявляет — TConstArrayView<FPropertyBagPropertyDesc> Descs = BagStruct->GetPropertyDescs();
67 Объявляет — const FPropertyBagPropertyDesc& ValueDesc = Descs[0];
69 Возвращает ValueDesc.CachedProperty
```

<a id="sym-58710"></a>

## FOptimusValueContainerStruct::GetValueMemory

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusValueContainerStruct.cpp, строка 72 · function

```
const uint8 * FOptimusValueContainerStruct::GetValueMemory() const
```

AST · строки 72–75

```
74 Возвращает Value.GetValue().GetMemory()
```

<a id="sym-58711"></a>

## UOptimusVariableDescription::SetDataType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusVariableDescription.cpp, строка 14 · function

```
void UOptimusVariableDescription::SetDataType(FOptimusDataTypeRef InDataType)
```

AST · строки 14–28

```
16 Если (InDataType != DataType)
18   Записывает в DataType значение InDataType
19   Вызывает DefaultValueStruct.SetType(InDataType)
21 Иначе
23   Если (!DefaultValueStruct.IsInitialized())
25     Вызывает DefaultValueStruct.SetType(InDataType)
```

<a id="sym-58712"></a>

## UOptimusVariableDescription::GetOwningDeformer

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusVariableDescription.cpp, строка 31 · function

```
UOptimusDeformer * UOptimusVariableDescription::GetOwningDeformer() const
```

AST · строки 31–35

```
33 Объявляет — const UOptimusVariableContainer* Container = CastChecked<UOptimusVariableContainer>(GetOuter());
34 Возвращает Container ? CastChecked<UOptimusDeformer>(Container->GetOuter()) : nullptr
```

<a id="sym-58713"></a>

## UOptimusVariableDescription::GetIndex

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusVariableDescription.cpp, строка 38 · function

```
int32 UOptimusVariableDescription::GetIndex() const
```

AST · строки 38–42

```
40 Объявляет — const UOptimusVariableContainer* Container = CastChecked<UOptimusVariableContainer>(GetOuter());
41 Возвращает Container->Descriptions.IndexOfByKey(this)
```

<a id="sym-58714"></a>

## UOptimusVariableDescription::PostLoad

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusVariableDescription.cpp, строка 45 · function

```
void UOptimusVariableDescription::PostLoad()
```

AST с фрагментами · строки 45–81

```
47 Вызывает Super::PostLoad()
50 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (GetLinkerCustomVersion(FOptimusObjectVersion::GUID) < FOptimusObjectVersion::PropertyBagValueContainer)
54 Если (DefaultValue_DEPRECATED)
56   Вызывает DefaultValue_DEPRECATED->ConditionalPostLoad()
57   Записывает в DefaultValueStruct значение DefaultValue_DEPRECATED->MakeValueContainerStruct()
58   Записывает в DefaultValue_DEPRECATED значение nullptr
61 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // 32-bit float data type is not supported for variables although they were allowed before. Do an in-place upgrade here. const FOptimusDataTypeHandle FloatDataType = FOptimusDataTypeRegistry::Get().FindType(*FFloatProperty::StaticClass());
65 Объявляет — const FOptimusDataTypeHandle DoubleDataType = FOptimusDataTypeRegistry::Get().FindType(*FDoubleProperty::StaticClass());
67 Если (DataType == FloatDataType)
69   Объявляет — TValueOrError<float, EPropertyBagResult> SavedValue = DefaultValueStruct.Value.GetValueFloat(FOptimusValueContainerStruct::ValuePropertyName);
70   Вызывает SetDataType(DoubleDataType)
71   Если (SavedValue.HasValue())
73     Вызывает DefaultValueStruct.Value.SetValueDouble(FOptimusValueContainerStruct::ValuePropertyName, SavedValue.GetValue())
77 Если (!DefaultValueStruct.IsInitialized())
79   Вызывает SetDataType(DataType)
```

<a id="sym-58715"></a>

## UOptimusVariableDescription::PostEditChangeProperty

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusVariableDescription.cpp, строка 86 · function

```
void UOptimusVariableDescription::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 86–115

```
88 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
90 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UOptimusVariableDescription, VariableName))
92   Объявляет — UOptimusDeformer* Deformer = GetOwningDeformer();
93   Если (ensure(Deformer))
95     Записывает в VariableName значение Optimus::GetUniqueNameForScope(GetOuter(), VariableName)
96     Вызывает Rename(*VariableName.ToString(), nullptr)
98     Объявляет — constexpr bool bForceChange = true;
99     Вызывает Deformer->RenameVariable(this, VariableName, bForceChange)
102 Иначе
102   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FOptimusDataType, TypeName))
104     Объявляет — UOptimusDeformer* Deformer = GetOwningDeformer();
105     Если (ensure(Deformer))
108       Вызывает DefaultValueStruct.SetType(DataType)
111       Объявляет — constexpr bool bForceChange = true;
112       Вызывает Deformer->SetVariableDataType(this, DataType, bForceChange)
```

<a id="sym-58716"></a>

## UOptimusVariableDescription::PreEditUndo

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusVariableDescription.cpp, строка 118 · function

```
void UOptimusVariableDescription::PreEditUndo()
```

AST · строки 118–123

```
120 Вызывает UObject::PreEditUndo()
122 Записывает в VariableNameForUndo значение VariableName
```

<a id="sym-58717"></a>

## UOptimusVariableDescription::PostEditUndo

Plugins/Animation/DeformerGraph/Source/OptimusCore/Private/OptimusVariableDescription.cpp, строка 126 · function

```
void UOptimusVariableDescription::PostEditUndo()
```

AST · строки 126–135

```
128 Вызывает UObject::PostEditUndo()
130 Если (VariableNameForUndo != VariableName)
132   Объявляет — const UOptimusDeformer *Deformer = GetOwningDeformer();
133   Вызывает Deformer->Notify(EOptimusGlobalNotifyType::VariableRenamed, this)
```

<a id="sym-58718"></a>

## IOptimusAlternativeSelectedObjectProvider::GetObjectToShowWhenSelected

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusAlternativeSelectedObjectProvider.h, строка 23 · prototype

```
UObject * IOptimusAlternativeSelectedObjectProvider::GetObjectToShowWhenSelected() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58719"></a>

## IOptimusComponentBindingProvider::GetComponentBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusComponentBindingProvider.h, строка 30 · prototype

```
UOptimusComponentSourceBinding * IOptimusComponentBindingProvider::GetComponentBinding(const FOptimusPinTraversalContext & InContext) const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58720"></a>

## IOptimusComponentBindingReceiver::GetUnconnectedComponentPins

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusComponentBindingReceiver.h, строка 27 · prototype

```
TArray<UOptimusNodePin * > IOptimusComponentBindingReceiver::GetUnconnectedComponentPins() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58721"></a>

## IOptimusComputeKernelDataInterface::SetExecutionDomain

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusComputeKernelDataInterface.h, строка 26 · prototype

```
void IOptimusComputeKernelDataInterface::SetExecutionDomain(const FString & InExecutionDomain)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58722"></a>

## IOptimusComputeKernelDataInterface::SetComponentBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusComputeKernelDataInterface.h, строка 27 · prototype

```
void IOptimusComputeKernelDataInterface::SetComponentBinding(const UOptimusComponentSourceBinding * InBinding)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58723"></a>

## IOptimusComputeKernelDataInterface::GetExecutionDomain

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusComputeKernelDataInterface.h, строка 28 · prototype

```
const FString & IOptimusComputeKernelDataInterface::GetExecutionDomain() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58724"></a>

## IOptimusComputeKernelDataInterface::GetReadNumThreadsFunctionName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusComputeKernelDataInterface.h, строка 29 · prototype

```
const TCHAR * IOptimusComputeKernelDataInterface::GetReadNumThreadsFunctionName() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58725"></a>

## IOptimusComputeKernelDataInterface::GetReadNumThreadsPerInvocationFunctionName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusComputeKernelDataInterface.h, строка 30 · prototype

```
const TCHAR * IOptimusComputeKernelDataInterface::GetReadNumThreadsPerInvocationFunctionName() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58726"></a>

## IOptimusComputeKernelDataInterface::GetReadThreadIndexOffsetFunctionName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusComputeKernelDataInterface.h, строка 31 · prototype

```
const TCHAR * IOptimusComputeKernelDataInterface::GetReadThreadIndexOffsetFunctionName() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58727"></a>

## IOptimusComputeKernelProvider::CreateComputeKernel

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusComputeKernelProvider.h, строка 84 · prototype

```
FOptimus_ComputeKernelResult IOptimusComputeKernelProvider::CreateComputeKernel(UObject * InKernelSourceOuter,const FOptimusPinTraversalContext & InTraversalContext,const FOptimus_KernelInputMap & InKernelInputs,const FOptimus_KernelOutputMap & InKernelOutputs,UComputeDataInterface * InOutKernelDataInterface,FOptimus_InterfaceBindingMap & OutInputDataBindings,FOptimus_InterfaceBindingMap & OutOutputDataBindings) const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58728"></a>

## IOptimusComputeKernelProvider::GetExecutionDomain

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusComputeKernelProvider.h, строка 96 · prototype

```
FOptimusExecutionDomain IOptimusComputeKernelProvider::GetExecutionDomain() const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58729"></a>

## IOptimusComputeKernelProvider::GetPrimaryGroupPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusComputeKernelProvider.h, строка 99 · prototype

```
const UOptimusNodePin * IOptimusComputeKernelProvider::GetPrimaryGroupPin() const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58730"></a>

## IOptimusComputeKernelProvider::MakeKernelDataInterface

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusComputeKernelProvider.h, строка 102 · prototype

```
UComputeDataInterface * IOptimusComputeKernelProvider::MakeKernelDataInterface(UObject * InOuter) const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58731"></a>

## IOptimusComputeKernelProvider::DoesOutputPinSupportAtomic

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusComputeKernelProvider.h, строка 105 · prototype

```
bool IOptimusComputeKernelProvider::DoesOutputPinSupportAtomic(const UOptimusNodePin * InPin) const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58732"></a>

## IOptimusComputeKernelProvider::DoesOutputPinSupportRead

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusComputeKernelProvider.h, строка 108 · prototype

```
bool IOptimusComputeKernelProvider::DoesOutputPinSupportRead(const UOptimusNodePin * InPin) const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58733"></a>

## IOptimusCoreModule::Get

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusCoreModule.h, строка 19 · function

```
IOptimusCoreModule & IOptimusCoreModule::Get()
```

Границы Ctags · строки 19–22

```
21 Возвращает FModuleManager::LoadModuleChecked< IOptimusCoreModule >(TEXT("OptimusCore"))
```

<a id="sym-58734"></a>

## IOptimusCoreModule::RegisterDataInterfaceClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusCoreModule.h, строка 26 · function

```
bool IOptimusCoreModule::RegisterDataInterfaceClass()
```

AST · строки 26–29

```
28 Возвращает RegisterDataInterfaceClass(T::StaticClass())
```

<a id="sym-58735"></a>

## IOptimusCoreModule::RegisterDataInterfaceClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusCoreModule.h, строка 32 · prototype

```
bool IOptimusCoreModule::RegisterDataInterfaceClass(TSubclassOf<UOptimusComputeDataInterface> InDataInterfaceClass)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58736"></a>

## IOptimusDataInterfaceProvider::GetDataInterface

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusDataInterfaceProvider.h, строка 32 · prototype

```
UOptimusComputeDataInterface * IOptimusDataInterfaceProvider::GetDataInterface(UObject * InOuter) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58737"></a>

## IOptimusDataInterfaceProvider::GetDataFunctionIndexFromPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusDataInterfaceProvider.h, строка 43 · prototype

```
int32 IOptimusDataInterfaceProvider::GetDataFunctionIndexFromPin(const UOptimusNodePin * InPin) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58738"></a>

## IOptimusDataInterfaceProvider::GetComponentBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusDataInterfaceProvider.h, строка 46 · prototype

```
UOptimusComponentSourceBinding * IOptimusDataInterfaceProvider::GetComponentBinding(const FOptimusPinTraversalContext & InContext) const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58739"></a>

## IOptimusDeformerAssetPathAccessor::SetOptimusDeformerAssetPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusDeformerAssetPathAccessor.h, строка 26 · prototype

```
void IOptimusDeformerAssetPathAccessor::SetOptimusDeformerAssetPath(const FTopLevelAssetPath & InPath)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58740"></a>

## IOptimusDeformerGeometryReadbackProvider::RequestReadbackDeformerGeometry

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusDeformerGeometryReadbackProvider.h, строка 26 · prototype

```
bool IOptimusDeformerGeometryReadbackProvider::RequestReadbackDeformerGeometry(TUniquePtr<FMeshDeformerGeometryReadbackRequest> InRequest)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58741"></a>

## IOptimusDeformerInstanceAccessor::SetDeformerInstance

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusDeformerInstanceAccessor.h, строка 25 · prototype

```
void IOptimusDeformerInstanceAccessor::SetDeformerInstance(UOptimusDeformerInstance * InInstance)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58742"></a>

## IOptimusDeprecatedExecutionDataInterface::GetSelectedExecutionDomainName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusDeprecatedExecutionDataInterface.h, строка 27 · prototype

```
FName IOptimusDeprecatedExecutionDataInterface::GetSelectedExecutionDomainName() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58743"></a>

## IOptimusDeveloperModule::Get

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusDeveloperModule.h, строка 12 · function

```
IOptimusDeveloperModule & IOptimusDeveloperModule::Get()
```

Границы Ctags · строки 12–15

```
14 Возвращает FModuleManager::LoadModuleChecked<IOptimusDeveloperModule>(TEXT("OptimusDeveloper"))
```

<a id="sym-58744"></a>

## IOptimusExecutionDomainProvider::GetExecutionDomains

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusExecutionDomainProvider.h, строка 30 · prototype

```
TArray<FName> IOptimusExecutionDomainProvider::GetExecutionDomains() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58745"></a>

## IOptimusGeneratedClassDefiner::GetAssetPathForClassDefiner

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusGeneratedClassDefiner.h, строка 28 · prototype

```
FTopLevelAssetPath IOptimusGeneratedClassDefiner::GetAssetPathForClassDefiner() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58746"></a>

## IOptimusGeneratedClassDefiner::GetClassCreationString

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusGeneratedClassDefiner.h, строка 32 · prototype

```
FString IOptimusGeneratedClassDefiner::GetClassCreationString() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58747"></a>

## IOptimusGeneratedClassDefiner::GetClassFromCreationString

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusGeneratedClassDefiner.h, строка 36 · prototype

```
UClass * IOptimusGeneratedClassDefiner::GetClassFromCreationString(UPackage * InPackage,const TCHAR * InCreationString) const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58748"></a>

## IOptimusNodeAdderPinProvider::GetAvailableAdderPinActions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusNodeAdderPinProvider.h, строка 34 · prototype

```
TArray<FAdderPinAction> IOptimusNodeAdderPinProvider::GetAvailableAdderPinActions(const UOptimusNodePin * InSourcePin,EOptimusNodePinDirection InNewPinDirection,FString * OutReason=nullptr) const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58749"></a>

## IOptimusNodeAdderPinProvider::TryAddPinFromPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusNodeAdderPinProvider.h, строка 42 · prototype

```
TArray<UOptimusNodePin * > IOptimusNodeAdderPinProvider::TryAddPinFromPin(const FAdderPinAction & InSelectedAction,UOptimusNodePin * InSourcePin,FName InNameToUse)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58750"></a>

## IOptimusNodeAdderPinProvider::RemoveAddedPins

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusNodeAdderPinProvider.h, строка 48 · prototype

```
bool IOptimusNodeAdderPinProvider::RemoveAddedPins(TConstArrayView<UOptimusNodePin * > InAddedPinsToRemove)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58751"></a>

## IOptimusNodeGraphCollectionOwner::GetCollectionOwner

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusNodeGraphCollectionOwner.h, строка 38 · prototype

```
IOptimusNodeGraphCollectionOwner * IOptimusNodeGraphCollectionOwner::GetCollectionOwner() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58752"></a>

## IOptimusNodeGraphCollectionOwner::GetCollectionRoot

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusNodeGraphCollectionOwner.h, строка 42 · prototype

```
IOptimusNodeGraphCollectionOwner * IOptimusNodeGraphCollectionOwner::GetCollectionRoot() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58753"></a>

## IOptimusNodeGraphCollectionOwner::GetCollectionPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusNodeGraphCollectionOwner.h, строка 45 · prototype

```
FString IOptimusNodeGraphCollectionOwner::GetCollectionPath() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58754"></a>

## IOptimusNodeGraphCollectionOwner::GetGraphs

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusNodeGraphCollectionOwner.h, строка 48 · prototype

```
const TArray<UOptimusNodeGraph * > & IOptimusNodeGraphCollectionOwner::GetGraphs() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58755"></a>

## IOptimusNodeGraphCollectionOwner::FindGraphByName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusNodeGraphCollectionOwner.h, строка 50 · prototype

```
UOptimusNodeGraph * IOptimusNodeGraphCollectionOwner::FindGraphByName(FName InGraphName) const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58756"></a>

## IOptimusNodeGraphCollectionOwner::CreateGraphDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusNodeGraphCollectionOwner.h, строка 63 · prototype

```
UOptimusNodeGraph * IOptimusNodeGraphCollectionOwner::CreateGraphDirect(EOptimusNodeGraphType InType,FName InName=NAME_None,TOptional<int32> InInsertBefore=TOptional<int32> (INDEX_NONE))
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58757"></a>

## IOptimusNodeGraphCollectionOwner::AddGraphDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusNodeGraphCollectionOwner.h, строка 75 · prototype

```
bool IOptimusNodeGraphCollectionOwner::AddGraphDirect(UOptimusNodeGraph * InGraph,int32 InInsertBefore=INDEX_NONE)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58758"></a>

## IOptimusNodeGraphCollectionOwner::RemoveGraphDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusNodeGraphCollectionOwner.h, строка 84 · prototype

```
bool IOptimusNodeGraphCollectionOwner::RemoveGraphDirect(UOptimusNodeGraph * InGraph,bool bDeleteGraph=true)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58759"></a>

## IOptimusNodeGraphCollectionOwner::MoveGraphDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusNodeGraphCollectionOwner.h, строка 96 · prototype

```
bool IOptimusNodeGraphCollectionOwner::MoveGraphDirect(UOptimusNodeGraph * InGraph,int32 InInsertBefore)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58760"></a>

## IOptimusNodeGraphCollectionOwner::RenameGraphDirect

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusNodeGraphCollectionOwner.h, строка 104 · prototype

```
bool IOptimusNodeGraphCollectionOwner::RenameGraphDirect(UOptimusNodeGraph * InGraph,const FString & InNewName)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58761"></a>

## IOptimusNodeGraphCollectionOwner::RenameGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusNodeGraphCollectionOwner.h, строка 113 · prototype

```
bool IOptimusNodeGraphCollectionOwner::RenameGraph(UOptimusNodeGraph * InGraph,const FString & InNewName)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58762"></a>

## IOptimusNodeGraphProvider::GetNodeGraphToShow

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusNodeGraphProvider.h, строка 26 · prototype

```
UOptimusNodeGraph * IOptimusNodeGraphProvider::GetNodeGraphToShow()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58763"></a>

## IOptimusNodePairProvider::PairToCounterpartNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusNodePairProvider.h, строка 25 · prototype

```
void IOptimusNodePairProvider::PairToCounterpartNode(const IOptimusNodePairProvider * NodePairProvider)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58764"></a>

## FOptimusPinTraversalContext::operator ==

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusNodePinRouter.h, строка 24 · function

```
bool FOptimusPinTraversalContext::operator ==(FOptimusPinTraversalContext const & RHS) const
```

Результат определяет оператор == для левого операнда ReferenceNesting и правого операнда RHS.ReferenceNesting.

AST · строки 24–27

```
26 Возвращает ReferenceNesting == RHS.ReferenceNesting
```

<a id="sym-58765"></a>

## GetTypeHash

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusNodePinRouter.h, строка 29 · function

```
uint32 GetTypeHash(const FOptimusPinTraversalContext & InContext)
```

AST · строки 29–38

```
31 Объявляет — uint32 Hash = GetTypeHash(InContext.ReferenceNesting.Num());
33 Перебор — for (const IOptimusNodePinRouter* Referencer : InContext.ReferenceNesting)
35   Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Referencer))
37 Возвращает Hash
```

<a id="sym-58766"></a>

## FOptimusRoutedNode::operator ==

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusNodePinRouter.h, строка 47 · function

```
bool FOptimusRoutedNode::operator ==(FOptimusRoutedNode const & RHS) const
```

AST · строки 47–50

```
49 Возвращает Node == RHS.Node && TraversalContext == RHS.TraversalContext
```

<a id="sym-58767"></a>

## GetTypeHash

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusNodePinRouter.h, строка 52 · function

```
uint32 GetTypeHash(const FOptimusRoutedNode & InRoutedNode)
```

AST · строки 52–58

```
54 Объявляет — uint32 Hash = GetTypeHash(InRoutedNode.Node);
56 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(InRoutedNode.TraversalContext))
57 Возвращает Hash
```

<a id="sym-58768"></a>

## FOptimusRoutedConstNode::operator ==

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusNodePinRouter.h, строка 66 · function

```
bool FOptimusRoutedConstNode::operator ==(FOptimusRoutedConstNode const & RHS) const
```

AST · строки 66–69

```
68 Возвращает Node == RHS.Node && TraversalContext == RHS.TraversalContext
```

<a id="sym-58769"></a>

## GetTypeHash

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusNodePinRouter.h, строка 71 · function

```
uint32 GetTypeHash(const FOptimusRoutedConstNode & InRoutedNode)
```

AST · строки 71–77

```
73 Объявляет — uint32 Hash = GetTypeHash(InRoutedNode.Node);
75 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(InRoutedNode.TraversalContext))
76 Возвращает Hash
```

<a id="sym-58770"></a>

## FOptimusRoutedNodePin::operator ==

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusNodePinRouter.h, строка 91 · function

```
bool FOptimusRoutedNodePin::operator ==(FOptimusRoutedNodePin const & RHS) const
```

AST · строки 91–94

```
93 Возвращает NodePin == RHS.NodePin && TraversalContext == RHS.TraversalContext
```

<a id="sym-58771"></a>

## GetTypeHash

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusNodePinRouter.h, строка 96 · function

```
uint32 GetTypeHash(const FOptimusRoutedNodePin & InRoutedNodePin)
```

AST · строки 96–102

```
98 Объявляет — uint32 Hash = GetTypeHash(InRoutedNodePin.NodePin);
100 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(InRoutedNodePin.TraversalContext))
101 Возвращает Hash
```

<a id="sym-58772"></a>

## FOptimusRoutedConstNodePin::operator ==

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusNodePinRouter.h, строка 110 · function

```
bool FOptimusRoutedConstNodePin::operator ==(FOptimusRoutedConstNodePin const & RHS) const
```

AST · строки 110–113

```
112 Возвращает NodePin == RHS.NodePin && TraversalContext == RHS.TraversalContext
```

<a id="sym-58773"></a>

## GetTypeHash

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusNodePinRouter.h, строка 115 · function

```
uint32 GetTypeHash(const FOptimusRoutedConstNodePin & InRoutedNodePin)
```

AST · строки 115–121

```
117 Объявляет — uint32 Hash = GetTypeHash(InRoutedNodePin.NodePin);
119 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(InRoutedNodePin.TraversalContext))
120 Возвращает Hash
```

<a id="sym-58774"></a>

## IOptimusNodePinRouter::GetPinCounterpart

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusNodePinRouter.h, строка 151 · prototype

```
FOptimusRoutedNodePin IOptimusNodePinRouter::GetPinCounterpart(UOptimusNodePin * InNodePin,const FOptimusPinTraversalContext & InTraversalContext) const
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58775"></a>

## IOptimusNodeSubGraphReferencer::GetReferencedSubGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusNodeSubGraphReferencer.h, строка 30 · prototype

```
UOptimusNodeSubGraph * IOptimusNodeSubGraphReferencer::GetReferencedSubGraph() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58776"></a>

## IOptimusNodeSubGraphReferencer::GetDefaultComponentBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusNodeSubGraphReferencer.h, строка 31 · prototype

```
UOptimusComponentSourceBinding * IOptimusNodeSubGraphReferencer::GetDefaultComponentBinding(const FOptimusPinTraversalContext & InTraversalContext) const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58777"></a>

## IOptimusNodeSubGraphReferencer::GetDefaultComponentBindingPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusNodeSubGraphReferencer.h, строка 32 · prototype

```
UOptimusNodePin * IOptimusNodeSubGraphReferencer::GetDefaultComponentBindingPin() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58778"></a>

## IOptimusOutputBufferWriter::GetOutputBuffer

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusOutputBufferWriter.h, строка 30 · prototype

```
EMeshDeformerOutputBuffer IOptimusOutputBufferWriter::GetOutputBuffer(int32 InBoundOutputFunctionIndex) const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58779"></a>

## IOptimusParameterBindingProvider::GetBindingDeclaration

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusParameterBindingProvider.h, строка 25 · prototype

```
FString IOptimusParameterBindingProvider::GetBindingDeclaration(FName BindingName) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58780"></a>

## IOptimusParameterBindingProvider::GetBindingSupportAtomicCheckBoxVisibility

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusParameterBindingProvider.h, строка 26 · prototype

```
bool IOptimusParameterBindingProvider::GetBindingSupportAtomicCheckBoxVisibility(FName BindingName) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58781"></a>

## IOptimusParameterBindingProvider::GetBindingSupportReadCheckBoxVisibility

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusParameterBindingProvider.h, строка 27 · prototype

```
bool IOptimusParameterBindingProvider::GetBindingSupportReadCheckBoxVisibility(FName BindingName) const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58782"></a>

## IOptimusParameterBindingProvider::GetTypeUsageFlags

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusParameterBindingProvider.h, строка 28 · prototype

```
EOptimusDataTypeUsageFlags IOptimusParameterBindingProvider::GetTypeUsageFlags(const FOptimusDataDomain & InDataDomain) const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58783"></a>

## IOptimusPathResolver::ResolveCollectionPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusPathResolver.h, строка 34 · prototype

```
IOptimusNodeGraphCollectionOwner * IOptimusPathResolver::ResolveCollectionPath(const FString & InPath)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58784"></a>

## IOptimusPathResolver::ResolveGraphPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusPathResolver.h, строка 38 · prototype

```
UOptimusNodeGraph * IOptimusPathResolver::ResolveGraphPath(const FString & InPath)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58785"></a>

## IOptimusPathResolver::ResolveNodePath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusPathResolver.h, строка 42 · prototype

```
UOptimusNode * IOptimusPathResolver::ResolveNodePath(const FString & InPath)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58786"></a>

## IOptimusPathResolver::ResolvePinPath

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusPathResolver.h, строка 46 · prototype

```
UOptimusNodePin * IOptimusPathResolver::ResolvePinPath(const FString & InPinPath)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58787"></a>

## IOptimusPathResolver::ResolveResource

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusPathResolver.h, строка 48 · prototype

```
UOptimusResourceDescription * IOptimusPathResolver::ResolveResource(FName InResourceName) const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58788"></a>

## IOptimusPathResolver::ResolveVariable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusPathResolver.h, строка 50 · prototype

```
UOptimusVariableDescription * IOptimusPathResolver::ResolveVariable(FName InVariableName) const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58789"></a>

## IOptimusPathResolver::ResolveComponentBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusPathResolver.h, строка 52 · prototype

```
UOptimusComponentSourceBinding * IOptimusPathResolver::ResolveComponentBinding(FName InBindingName) const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58790"></a>

## IOptimusPersistentBufferProvider::SetBufferPool

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusPersistentBufferProvider.h, строка 25 · prototype

```
void IOptimusPersistentBufferProvider::SetBufferPool(TSharedPtr<FOptimusPersistentBufferPool> InBufferPool)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58791"></a>

## IOptimusPinMutabilityDefiner::GetOutputPinMutability

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusPinMutabilityDefiner.h, строка 32 · prototype

```
EOptimusPinMutability IOptimusPinMutabilityDefiner::GetOutputPinMutability(const UOptimusNodePin * InPin) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58792"></a>

## IOptimusPropertyPinProvider::GetPropertyPins

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusPropertyPinProvider.h, строка 26 · prototype

```
TArray<UOptimusNodePin * > IOptimusPropertyPinProvider::GetPropertyPins() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58793"></a>

## IOptimusShaderTextProvider::GetNameForShaderTextEditor

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusShaderTextProvider.h, строка 24 · prototype

```
FString IOptimusShaderTextProvider::GetNameForShaderTextEditor() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58794"></a>

## IOptimusShaderTextProvider::GetDeclarations

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusShaderTextProvider.h, строка 26 · prototype

```
FString IOptimusShaderTextProvider::GetDeclarations() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58795"></a>

## IOptimusShaderTextProvider::GetShaderText

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusShaderTextProvider.h, строка 28 · prototype

```
FString IOptimusShaderTextProvider::GetShaderText() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58796"></a>

## IOptimusShaderTextProvider::SetShaderText

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusShaderTextProvider.h, строка 30 · prototype

```
void IOptimusShaderTextProvider::SetShaderText(const FString & NewText)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58797"></a>

## IOptimusShaderTextProvider::IsShaderTextReadOnly

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusShaderTextProvider.h, строка 32 · prototype

```
bool IOptimusShaderTextProvider::IsShaderTextReadOnly() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58798"></a>

## IOptimusUnnamedNodePinProvider::IsPinNameHidden

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusUnnamedNodePinProvider.h, строка 26 · prototype

```
bool IOptimusUnnamedNodePinProvider::IsPinNameHidden(UOptimusNodePin * InPin) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58799"></a>

## IOptimusUnnamedNodePinProvider::GetNameForAdderPin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusUnnamedNodePinProvider.h, строка 27 · prototype

```
FName IOptimusUnnamedNodePinProvider::GetNameForAdderPin(UOptimusNodePin * InPin) const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58800"></a>

## IOptimusValueProvider::GetValueIdentifier

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusValueProvider.h, строка 30 · prototype

```
FOptimusValueIdentifier IOptimusValueProvider::GetValueIdentifier() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58801"></a>

## IOptimusValueProvider::GetValueDataType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusValueProvider.h, строка 32 · prototype

```
FOptimusDataTypeRef IOptimusValueProvider::GetValueDataType() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58802"></a>

## IOptimusValueProvider::GetValue

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/IOptimusValueProvider.h, строка 34 · prototype

```
FOptimusValueContainerStruct IOptimusValueProvider::GetValue() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-58803"></a>

## UOptimusActionStack::UOptimusActionStack

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusActionStack.h, строка 22 · prototype

```
UE_API UOptimusActionStack::UOptimusActionStack()
```

[Разбор связанной реализации](symbols-0058.md#sym-57987)

<a id="sym-58804"></a>

## UOptimusActionStack::RunAction

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusActionStack.h, строка 27 · prototype

```
UE_API bool UOptimusActionStack::RunAction(FOptimusAction * InAction)
```

[Разбор связанной реализации](symbols-0058.md#sym-57989)

Комментарий исходника

```
Run a heap-constructed action created with operator new.
The action stack takes ownership of the pointer. If the function fails the pointer is
no longer valid.
```

<a id="sym-58805"></a>

## UOptimusActionStack::RunAction

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusActionStack.h, строка 31 · function

```
TEnableIf<TPointerIsConvertibleFromTo<T,FOptimusAction>::Value,bool>::Type UOptimusActionStack::RunAction(ArgsType &&...Args)
```

AST · строки 31–34

```
33 Возвращает RunAction(MakeShared<T>(Forward<ArgsType>(Args)...))
```

<a id="sym-58806"></a>

## UOptimusActionStack::GetGraphCollectionRoot

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusActionStack.h, строка 36 · prototype

```
UE_API IOptimusPathResolver * UOptimusActionStack::GetGraphCollectionRoot() const
```

[Разбор связанной реализации](symbols-0058.md#sym-57995)

<a id="sym-58807"></a>

## UOptimusActionStack::SetTransactionScopeFunctions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusActionStack.h, строка 38 · prototype

```
UE_API void UOptimusActionStack::SetTransactionScopeFunctions(TFunction<int32 (UObject * TransactObject,const FString & Title)> InBeginScopeFunc,TFunction<void (int32 InTransactionId)> InEndScopeFunc)
```

Реализация для этой записи пока не установлена.

<a id="sym-58808"></a>

## UOptimusActionStack::Redo

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusActionStack.h, строка 43 · prototype

```
UE_API bool UOptimusActionStack::Redo()
```

[Разбор связанной реализации](symbols-0058.md#sym-57990)

<a id="sym-58809"></a>

## UOptimusActionStack::Undo

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusActionStack.h, строка 44 · prototype

```
UE_API bool UOptimusActionStack::Undo()
```

[Разбор связанной реализации](symbols-0058.md#sym-57991)

<a id="sym-58810"></a>

## UOptimusActionStack::PostTransacted

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusActionStack.h, строка 48 · prototype

```
UE_API void UOptimusActionStack::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0058.md#sym-57992)

<a id="sym-58811"></a>

## UOptimusActionStack::OpenActionScope

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusActionStack.h, строка 56 · prototype

```
UE_API void UOptimusActionStack::OpenActionScope(const FString & InTitle)
```

[Разбор связанной реализации](symbols-0058.md#sym-57993)

Комментарий исходника

```
Open a new action scope. All subsequent calls to RunAction will add actions to the scope
but they won't be run until the last action scope is closed.
```

<a id="sym-58812"></a>

## UOptimusActionStack::CloseActionScope

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusActionStack.h, строка 60 · prototype

```
UE_API bool UOptimusActionStack::CloseActionScope()
```

[Разбор связанной реализации](symbols-0058.md#sym-57994)

Комментарий исходника

```
Close the current action scope. Once all action scopes are closed, the collected actions
are finally run in the order they got added.
```

<a id="sym-58813"></a>

## UOptimusActionStack::RunAction

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusActionStack.h, строка 64 · prototype

```
UE_API bool UOptimusActionStack::RunAction(TSharedPtr<FOptimusAction> InAction)
```

[Разбор связанной реализации](symbols-0058.md#sym-57988)

<a id="sym-58814"></a>

## FOptimusActionScope::FOptimusActionScope

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusActionStack.h, строка 84 · prototype

```
UE_API FOptimusActionScope::FOptimusActionScope(UOptimusActionStack & InActionStack,const FString & InTitle)
```

[Разбор связанной реализации](symbols-0058.md#sym-57997)

<a id="sym-58815"></a>

## FOptimusActionScope::~FOptimusActionScope

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusActionStack.h, строка 86 · prototype

```
UE_API FOptimusActionScope::~FOptimusActionScope()
```

[Разбор связанной реализации](symbols-0058.md#sym-57998)

<a id="sym-58816"></a>

## FOptimusActionScope::SetTitle

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusActionStack.h, строка 88 · prototype

```
UE_API void FOptimusActionScope::SetTitle(const FString & InTitle)
```

[Разбор связанной реализации](symbols-0058.md#sym-57999)

<a id="sym-58817"></a>

## FOptimus_ShaderBinding::IsValid

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusBindingTypes.h, строка 22 · function

```
bool FOptimus_ShaderBinding::IsValid() const
```

AST · строки 22–25

```
24 Возвращает !Name.IsNone() && DataType.IsValid()
```

<a id="sym-58818"></a>

## FOptimusParameterBinding::IsValid

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusBindingTypes.h, строка 41 · function

```
bool FOptimusParameterBinding::IsValid() const
```

AST · строки 41–44

```
43 Возвращает !Name.Name.IsNone() && DataType.IsValid()
```

<a id="sym-58819"></a>

## FOptimusParameterBindingArray::FindByPredicate

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusBindingTypes.h, строка 68 · function

```
const FOptimusParameterBinding * FOptimusParameterBindingArray::FindByPredicate(Predicate Pred) const
```

Возвращает результат InnerArray.FindByPredicate с аргументами Pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает InnerArray.FindByPredicate(Pred)
```

<a id="sym-58820"></a>

## FOptimusParameterBindingArray::FindByPredicate

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusBindingTypes.h, строка 74 · function

```
FOptimusParameterBinding * FOptimusParameterBindingArray::FindByPredicate(Predicate Pred)
```

Возвращает результат InnerArray.FindByPredicate с аргументами Pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает InnerArray.FindByPredicate(Pred)
```

<a id="sym-58821"></a>

## FOptimusParameterBindingArray::IndexOfByPredicate

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusBindingTypes.h, строка 80 · function

```
int32 FOptimusParameterBindingArray::IndexOfByPredicate(Predicate Pred) const
```

Возвращает результат InnerArray.IndexOfByPredicate с аргументами Pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает InnerArray.IndexOfByPredicate(Pred)
```

<a id="sym-58822"></a>

## FOptimusParameterBindingArray::IndexOfByPredicate

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusBindingTypes.h, строка 86 · function

```
int32 FOptimusParameterBindingArray::IndexOfByPredicate(Predicate Pred)
```

Возвращает результат InnerArray.IndexOfByPredicate с аргументами Pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает InnerArray.IndexOfByPredicate(Pred)
```

<a id="sym-58823"></a>

## FOptimusParameterBindingArray::IsEmpty

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusBindingTypes.h, строка 91 · function

```
bool FOptimusParameterBindingArray::IsEmpty() const
```

Возвращает результат InnerArray.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает InnerArray.IsEmpty()
```

<a id="sym-58824"></a>

## FOptimusParameterBindingArray::Last

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusBindingTypes.h, строка 96 · function

```
FOptimusParameterBinding & FOptimusParameterBindingArray::Last(int32 IndexFromTheEnd=0)
```

Возвращает результат InnerArray.Last с аргументами IndexFromTheEnd. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 96–99

```
98 Возвращает InnerArray.Last(IndexFromTheEnd)
```

<a id="sym-58825"></a>

## FOptimusParameterBindingArray::Last

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusBindingTypes.h, строка 101 · function

```
const FOptimusParameterBinding & FOptimusParameterBindingArray::Last(int32 IndexFromTheEnd=0) const
```

Возвращает результат InnerArray.Last с аргументами IndexFromTheEnd. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 101–104

```
103 Возвращает InnerArray.Last(IndexFromTheEnd)
```

<a id="sym-58826"></a>

## FOptimusParameterBindingArray::operator =

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusBindingTypes.h, строка 106 · function

```
FOptimusParameterBindingArray & FOptimusParameterBindingArray::operator =(const TArray<FOptimusParameterBinding> & Rhs)
```

Границы Ctags · строки 106–110

```
108 Записывает в InnerArray значение Rhs
109 Возвращает *this
```

<a id="sym-58827"></a>

## FOptimusParameterBindingArray::Num

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusBindingTypes.h, строка 112 · function

```
int32 FOptimusParameterBindingArray::Num() const
```

Возвращает результат InnerArray.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает InnerArray.Num()
```

<a id="sym-58828"></a>

## FOptimusParameterBindingArray::IsValidIndex

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusBindingTypes.h, строка 113 · function

```
bool FOptimusParameterBindingArray::IsValidIndex(int32 Index) const
```

AST · строки 113–113

```
113 Возвращает Index < InnerArray.Num() && Index >= 0
```

<a id="sym-58829"></a>

## FOptimusParameterBindingArray::operator []

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusBindingTypes.h, строка 114 · function

```
const FOptimusParameterBinding & FOptimusParameterBindingArray::operator [](int32 InIndex) const
```

Возвращает результат индексирования InnerArray значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа InnerArray.

Границы Ctags · строки 114–114

```
114 Возвращает InnerArray[InIndex]
```

<a id="sym-58830"></a>

## FOptimusParameterBindingArray::operator []

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusBindingTypes.h, строка 115 · function

```
FOptimusParameterBinding & FOptimusParameterBindingArray::operator [](int32 InIndex)
```

Возвращает результат индексирования InnerArray значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа InnerArray.

Границы Ctags · строки 115–115

```
115 Возвращает InnerArray[InIndex]
```

<a id="sym-58831"></a>

## FOptimusParameterBindingArray::begin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusBindingTypes.h, строка 116 · function

```
TArray<FOptimusParameterBinding>::RangedForIteratorType FOptimusParameterBindingArray::begin()
```

Возвращает результат InnerArray.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает InnerArray.begin()
```

<a id="sym-58832"></a>

## FOptimusParameterBindingArray::begin

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusBindingTypes.h, строка 117 · function

```
TArray<FOptimusParameterBinding>::RangedForConstIteratorType FOptimusParameterBindingArray::begin() const
```

Возвращает результат InnerArray.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает InnerArray.begin()
```

<a id="sym-58833"></a>

## FOptimusParameterBindingArray::end

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusBindingTypes.h, строка 118 · function

```
TArray<FOptimusParameterBinding>::RangedForIteratorType FOptimusParameterBindingArray::end()
```

Возвращает результат InnerArray.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает InnerArray.end()
```

<a id="sym-58834"></a>

## FOptimusParameterBindingArray::end

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusBindingTypes.h, строка 119 · function

```
TArray<FOptimusParameterBinding>::RangedForConstIteratorType FOptimusParameterBindingArray::end() const
```

Возвращает результат InnerArray.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает InnerArray.end()
```

<a id="sym-58835"></a>

## UOptimusComponentSource::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComponentSource.h, строка 26 · prototype

```
FText UOptimusComponentSource::GetDisplayName() const
```

Явное объявление · строки 26–26

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-58836"></a>

## UOptimusComponentSource::GetBindingName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComponentSource.h, строка 30 · prototype

```
FName UOptimusComponentSource::GetBindingName() const
```

Явное объявление · строки 30–30

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-58837"></a>

## UOptimusComponentSource::GetComponentClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComponentSource.h, строка 34 · prototype

```
TSubclassOf<UActorComponent> UOptimusComponentSource::GetComponentClass() const
```

Явное объявление · строки 34–34

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-58838"></a>

## UOptimusComponentSource::GetExecutionDomains

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComponentSource.h, строка 39 · prototype

```
TArray<FName> UOptimusComponentSource::GetExecutionDomains() const
```

Явное объявление · строки 39–39

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-58839"></a>

## UOptimusComponentSource::GetLodIndex

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComponentSource.h, строка 43 · function

```
int32 UOptimusComponentSource::GetLodIndex(const UActorComponent * InComponent) const
```

AST · строки 43–46

```
45 Возвращает 0
```

<a id="sym-58840"></a>

## UOptimusComponentSource::GetDefaultNumInvocations

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComponentSource.h, строка 50 · function

```
uint32 UOptimusComponentSource::GetDefaultNumInvocations(const UActorComponent * InComponent,int32 InLod) const
```

AST · строки 50–53

```
52 Возвращает 0
```

<a id="sym-58841"></a>

## UOptimusComponentSource::GetComponentElementCountsForExecutionDomain

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComponentSource.h, строка 58 · function

```
bool UOptimusComponentSource::GetComponentElementCountsForExecutionDomain(FName InDomainName,const UActorComponent * InComponent,int32 InLodIndex,TArray<int32> & OutInvocationElementCounts) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–66

```
65 Возвращает false
```

<a id="sym-58842"></a>

## UOptimusComponentSource::IsUsableAsPrimarySource

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComponentSource.h, строка 69 · prototype

```
UE_API bool UOptimusComponentSource::IsUsableAsPrimarySource() const
```

[Разбор связанной реализации](symbols-0058.md#sym-58000)

Комментарий исходника

```
Returns true if the source can be used by primary bindings.
```

<a id="sym-58843"></a>

## UOptimusComponentSource::GetAllSources

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComponentSource.h, строка 74 · prototype

```
UE_API TArray<const UOptimusComponentSource * > UOptimusComponentSource::GetAllSources()
```

[Разбор связанной реализации](symbols-0059.md#sym-58001)

Комментарий исходника

```
Returns all registered component source objects
```

<a id="sym-58844"></a>

## UOptimusComponentSource::GetAllExecutionDomains

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComponentSource.h, строка 77 · prototype

```
UE_API TSet<FName> UOptimusComponentSource::GetAllExecutionDomains()
```

[Разбор связанной реализации](symbols-0059.md#sym-58002)

Комментарий исходника

```
Returns all execution domains from all available sources
```

<a id="sym-58845"></a>

## UOptimusComponentSource::GetSourceFromDataInterface

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComponentSource.h, строка 80 · prototype

```
UE_API const UOptimusComponentSource * UOptimusComponentSource::GetSourceFromDataInterface(const UOptimusComputeDataInterface * InDataInterface)
```

[Разбор связанной реализации](symbols-0059.md#sym-58003)

Комментарий исходника

```
Returns a component source that matches a data interface, or nullptr if nothing does
```

<a id="sym-58846"></a>

## UOptimusComponentSourceBinding::GetOwningDeformer

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComponentSource.h, строка 95 · prototype

```
UE_API UOptimusDeformer * UOptimusComponentSourceBinding::GetOwningDeformer() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58005)

Комментарий исходника

```
FIXME: Move to interface-based system.
```

<a id="sym-58847"></a>

## UOptimusComponentSourceBinding::GetIndex

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComponentSource.h, строка 98 · prototype

```
UE_API int32 UOptimusComponentSourceBinding::GetIndex() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58006)

Комментарий исходника

```
Get the index of this binding within its container
```

<a id="sym-58848"></a>

## UOptimusComponentSourceBinding::IsPrimaryBinding

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComponentSource.h, строка 112 · function

```
bool UOptimusComponentSourceBinding::IsPrimaryBinding() const
```

AST · строки 112–112

```
112 Возвращает bIsPrimaryBinding
```

<a id="sym-58849"></a>

## UOptimusComponentSourceBinding::GetPrimaryBindingName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComponentSource.h, строка 114 · prototype

```
UE_API FName UOptimusComponentSourceBinding::GetPrimaryBindingName()
```

[Разбор связанной реализации](symbols-0059.md#sym-58004)

<a id="sym-58850"></a>

## UOptimusComponentSourceBinding::GetComponentSource

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComponentSource.h, строка 116 · prototype

```
UE_API const UOptimusComponentSource * UOptimusComponentSourceBinding::GetComponentSource() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58007)

<a id="sym-58851"></a>

## UOptimusComponentSourceBinding::PostEditChangeProperty

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComponentSource.h, строка 119 · prototype

```
UE_API void UOptimusComponentSourceBinding::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0059.md#sym-58008)

<a id="sym-58852"></a>

## UOptimusComponentSourceBinding::PreEditUndo

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComponentSource.h, строка 120 · prototype

```
UE_API void UOptimusComponentSourceBinding::PreEditUndo()
```

[Разбор связанной реализации](symbols-0059.md#sym-58009)

<a id="sym-58853"></a>

## UOptimusComponentSourceBinding::PostEditUndo

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComponentSource.h, строка 121 · prototype

```
UE_API void UOptimusComponentSourceBinding::PostEditUndo()
```

[Разбор связанной реализации](symbols-0059.md#sym-58010)

<a id="sym-58854"></a>

## FOptimusCDIPinDefinition::FOptimusCDIPinDefinition

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComputeDataInterface.h, строка 23 · function

```
FOptimusCDIPinDefinition::FOptimusCDIPinDefinition(const FName InPinName,const FString InDataFunctionName,const bool bInMutable=true,const FName InDisplayName=NAME_None)
```

AST · строки 23–33

```
28 Инициализирует — : PinName(InPinName), DataFunctionName(InDataFunctionName), bMutable(bInMutable), DisplayName(InDisplayName)
33 Пустое тело функции.
```

<a id="sym-58855"></a>

## FOptimusCDIPinDefinition::FOptimusCDIPinDefinition

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComputeDataInterface.h, строка 36 · function

```
FOptimusCDIPinDefinition::FOptimusCDIPinDefinition(const FName InPinName,const FString InDataFunctionName,const FName InContextName,const FString InCountFunctionName,const bool bInMutable=true,const FName InDisplayName=NAME_None)
```

AST · строки 36–49

```
43 Инициализирует — : PinName(InPinName), DataFunctionName(InDataFunctionName), DataDimensions{{InContextName, InCountFunctionName}}, bMutable(bInMutable), DisplayName(InDisplayName)
49 Пустое тело функции.
```

<a id="sym-58856"></a>

## FOptimusCDIPinDefinition::FOptimusCDIPinDefinition

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComputeDataInterface.h, строка 51 · function

```
FOptimusCDIPinDefinition::FOptimusCDIPinDefinition(const FName InPinName,const FString InDataFunctionName,const FName InContextName,const int32 InMultiplier,const FString InCountFunctionName,const bool bInMutable=true,const FName InDisplayName=NAME_None)
```

AST · строки 51–66

```
59 Инициализирует — : PinName(InPinName), DataFunctionName(InDataFunctionName), DataDimensions{{InContextName, InCountFunctionName}}, DomainMultiplier(FMath::Max(1, InMultiplier)), bMutable(bInMutable), DisplayName(InDisplayName)
66 Пустое тело функции.
```

<a id="sym-58857"></a>

## FOptimusCDIPinDefinition::FOptimusCDIPinDefinition

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComputeDataInterface.h, строка 68 · function

```
FOptimusCDIPinDefinition::FOptimusCDIPinDefinition(const FName InPinName,const FString InDataFunctionName,const std::initializer_list<FDimensionInfo> InContexts,const bool bInMutable=true,const FName InDisplayName=NAME_None)
```

AST · строки 68–84

```
74 Инициализирует — : PinName(InPinName), DataFunctionName(InDataFunctionName), bMutable(bInMutable), DisplayName(InDisplayName)
80 Перебор — for (FDimensionInfo ContextInfo: InContexts)
82   Вызывает DataDimensions.Add(ContextInfo)
```

<a id="sym-58858"></a>

## UOptimusComputeDataInterface::DECLARE_DELEGATE_TwoParams

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComputeDataInterface.h, строка 152 · prototype

```
UOptimusComputeDataInterface::DECLARE_DELEGATE_TwoParams(FOnPinDefinitionRenamed,FName,FName)
```

Явное объявление · строки 152–152

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPinDefinitionRenamed,FName,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-58859"></a>

## UOptimusComputeDataInterface::DECLARE_DELEGATE

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComputeDataInterface.h, строка 153 · prototype

```
UOptimusComputeDataInterface::DECLARE_DELEGATE(FOnPinDefinitionChanged)
```

Явное объявление · строки 153–153

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPinDefinitionChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-58860"></a>

## UOptimusComputeDataInterface::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComputeDataInterface.h, строка 163 · function

```
FString UOptimusComputeDataInterface::GetDisplayName() const
```

Границы Ctags · строки 163–166

```
166 Возвращает CategoryName::DataInterfaces
```

<a id="sym-58861"></a>

## UOptimusComputeDataInterface::GetPinDefinitions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComputeDataInterface.h, строка 169 · function

```
TArray<FOptimusCDIPinDefinition> UOptimusComputeDataInterface::GetPinDefinitions() const
```

Границы Ctags · строки 169–172

```
172 Возвращает {}
```

<a id="sym-58862"></a>

## UOptimusComputeDataInterface::Initialize

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComputeDataInterface.h, строка 175 · function

```
void UOptimusComputeDataInterface::Initialize()
```

Границы Ctags · строки 175–175

```
175 Пустое тело функции.
```

<a id="sym-58863"></a>

## UOptimusComputeDataInterface::ExportState

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComputeDataInterface.h, строка 177 · prototype

```
UE_API void UOptimusComputeDataInterface::ExportState(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0059.md#sym-58011)

<a id="sym-58864"></a>

## UOptimusComputeDataInterface::ImportState

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComputeDataInterface.h, строка 178 · prototype

```
UE_API void UOptimusComputeDataInterface::ImportState(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0059.md#sym-58012)

<a id="sym-58865"></a>

## UOptimusComputeDataInterface::CanPinDefinitionChange

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComputeDataInterface.h, строка 181 · function

```
bool UOptimusComputeDataInterface::CanPinDefinitionChange()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 181–181

```
181 Возвращает false
```

<a id="sym-58866"></a>

## UOptimusComputeDataInterface::RegisterPropertyChangeDelegatesForOwningNode

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComputeDataInterface.h, строка 184 · function

```
void UOptimusComputeDataInterface::RegisterPropertyChangeDelegatesForOwningNode(UOptimusNode * InNode)
```

Границы Ctags · строки 184–184

```
184 Пустое тело функции.
```

<a id="sym-58867"></a>

## UOptimusComputeDataInterface::GetRequiredComponentClass

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComputeDataInterface.h, строка 189 · function

```
TSubclassOf<UActorComponent> UOptimusComputeDataInterface::GetRequiredComponentClass() const
```

Границы Ctags · строки 189–191

```
191 Пустое тело функции.
```

<a id="sym-58868"></a>

## UOptimusComputeDataInterface::RegisterTypes

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComputeDataInterface.h, строка 196 · function

```
void UOptimusComputeDataInterface::RegisterTypes()
```

AST · строки 196–196

```
196 Пустое тело функции.
```

<a id="sym-58869"></a>

## UOptimusComputeDataInterface::GetUniqueNestedContexts

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComputeDataInterface.h, строка 201 · prototype

```
UE_API TSet<TArray<FName>> UOptimusComputeDataInterface::GetUniqueNestedContexts() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58013)

Комментарий исходника

```
Returns the list of top-level contexts from this data interface. These can be used to
define driver contexts and resource contexts on a kernel. Each nested context will be
non-empty.
```

<a id="sym-58870"></a>

## UOptimusComputeDataInterface::IsVisible

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComputeDataInterface.h, строка 203 · function

```
bool UOptimusComputeDataInterface::IsVisible() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 203–206

```
205 Возвращает true
```

<a id="sym-58871"></a>

## UOptimusComputeDataInterface::ValidateForCompile

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComputeDataInterface.h, строка 208 · function

```
TOptional<FText> UOptimusComputeDataInterface::ValidateForCompile() const
```

AST · строки 208–208

```
208 Возвращает {}
```

<a id="sym-58872"></a>

## UOptimusComputeDataInterface::GetAllComputeDataInterfaceClasses

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComputeDataInterface.h, строка 211 · prototype

```
UE_API TArray<TSubclassOf<UOptimusComputeDataInterface>> UOptimusComputeDataInterface::GetAllComputeDataInterfaceClasses()
```

[Разбор связанной реализации](symbols-0059.md#sym-58014)

Комментарий исходника

```
Returns all known UOptimusComputeDataInterface-derived classes.
```

<a id="sym-58873"></a>

## UOptimusComputeDataInterface::GetUniqueDomainDimensions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComputeDataInterface.h, строка 215 · prototype

```
UE_API TSet<TArray<FName>> UOptimusComputeDataInterface::GetUniqueDomainDimensions()
```

[Разбор связанной реализации](symbols-0059.md#sym-58015)

Комментарий исходника

```
Returns the list of all nested contexts from all known data interfaces. These can be
used to define input/output pin contexts on a kernel.
```

<a id="sym-58874"></a>

## UOptimusComputeDataInterface::RegisterAllTypes

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusComputeDataInterface.h, строка 218 · prototype

```
UE_API void UOptimusComputeDataInterface::RegisterAllTypes()
```

[Разбор связанной реализации](symbols-0059.md#sym-58016)

Комментарий исходника

```
Registers types for all known data interfaces.
```

<a id="sym-58875"></a>

## FOptimusConstantIdentifier::FOptimusConstantIdentifier

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusConstant.h, строка 14 · prototype

```
FOptimusConstantIdentifier::FOptimusConstantIdentifier()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-58876"></a>

## FOptimusConstantIdentifier::FOptimusConstantIdentifier

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusConstant.h, строка 15 · prototype

```
FOptimusConstantIdentifier::FOptimusConstantIdentifier(const UOptimusNode * InNode,const FName & InGroupName,const FName & InConstantName)
```

[Разбор связанной реализации](symbols-0059.md#sym-58030)

<a id="sym-58877"></a>

## FOptimusConstantIdentifier::IsValid

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusConstant.h, строка 17 · function

```
bool FOptimusConstantIdentifier::IsValid() const
```

AST · строки 17–20

```
19 Возвращает NodePath != NAME_None && ConstantName != NAME_None
```

<a id="sym-58878"></a>

## FOptimusConstantIdentifier::GetLocalConstantName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusConstant.h, строка 22 · function

```
FName FOptimusConstantIdentifier::GetLocalConstantName() const
```

AST · строки 22–30

```
24 Если (GroupName == NAME_None)
26   Возвращает ConstantName
29 Возвращает *(GroupName.ToString() + TEXT(".") + ConstantName.ToString())
```

<a id="sym-58879"></a>

## GetTypeHash

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusConstant.h, строка 32 · function

```
uint32 GetTypeHash(const FOptimusConstantIdentifier & InIdentifier)
```

AST · строки 32–36

```
34 Возвращает HashCombineFast(GetTypeHash(InIdentifier.NodePath), HashCombineFast(GetTypeHash(InIdentifier.GroupName), GetTypeHash(InIdentifier.ConstantName)))
```

<a id="sym-58880"></a>

## FOptimusConstantIdentifier::operator ==

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusConstant.h, строка 38 · function

```
bool FOptimusConstantIdentifier::operator ==(FOptimusConstantIdentifier const & InOther) const
```

AST · строки 38–41

```
40 Возвращает NodePath == InOther.NodePath && GroupName == InOther.GroupName && ConstantName == InOther.ConstantName
```

<a id="sym-58881"></a>

## FOptimusConstantDefinition::FOptimusConstantDefinition

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusConstant.h, строка 58 · prototype

```
FOptimusConstantDefinition::FOptimusConstantDefinition()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-58882"></a>

## FOptimusConstantDefinition::FOptimusConstantDefinition

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusConstant.h, строка 59 · function

```
FOptimusConstantDefinition::FOptimusConstantDefinition(const FOptimusConstantIdentifier & InReferencedConstant)
```

AST · строки 59–59

```
59 Инициализирует — : ReferencedConstant(InReferencedConstant)
59 Пустое тело функции.
```

<a id="sym-58883"></a>

## FOptimusConstantDefinition::FOptimusConstantDefinition

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusConstant.h, строка 60 · function

```
FOptimusConstantDefinition::FOptimusConstantDefinition(const FString & InExpression)
```

AST · строки 60–60

```
60 Инициализирует — : Expression(InExpression)
60 Пустое тело функции.
```

<a id="sym-58884"></a>

## FOptimusConstant::FOptimusConstant

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusConstant.h, строка 81 · prototype

```
FOptimusConstant::FOptimusConstant()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-58885"></a>

## FOptimusConstant::FOptimusConstant

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusConstant.h, строка 82 · function

```
FOptimusConstant::FOptimusConstant(const FOptimusConstantIdentifier & InIdentifier,const FOptimusConstantDefinition & InDefinition,int32 InComponentBindingIndex,EOptimusConstantType InType)
```

AST · строки 82–92

```
87 Инициализирует — : Identifier(InIdentifier), Definition(InDefinition), ComponentBindingIndex(InComponentBindingIndex), Type(InType)
92 Пустое тело функции.
```

<a id="sym-58886"></a>

## FOptimusConstantIndex::IsValid

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusConstant.h, строка 122 · function

```
bool FOptimusConstantIndex::IsValid() const
```

AST · строки 122–125

```
124 Возвращает KernelIndex != INDEX_NONE && ConstantIndex != INDEX_NONE
```

<a id="sym-58887"></a>

## FOptimusKernelConstantContainer::AddToKernelContainer

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusConstant.h, строка 135 · prototype

```
void FOptimusKernelConstantContainer::AddToKernelContainer(const FOptimusConstant & InConstant)
```

[Разбор связанной реализации](symbols-0059.md#sym-58031)

<a id="sym-58888"></a>

## FOptimusConstantContainer::AddContainerForKernel

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusConstant.h, строка 153 · prototype

```
FOptimusKernelConstantContainer & FOptimusConstantContainer::AddContainerForKernel()
```

[Разбор связанной реализации](symbols-0059.md#sym-58032)

<a id="sym-58889"></a>

## FOptimusConstantContainer::Reset

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusConstant.h, строка 155 · prototype

```
void FOptimusConstantContainer::Reset()
```

[Разбор связанной реализации](symbols-0059.md#sym-58033)

<a id="sym-58890"></a>

## FOptimusConstantContainerInstance::Initialize

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusConstant.h, строка 167 · prototype

```
bool FOptimusConstantContainerInstance::Initialize(const FOptimusConstantContainer & InContainer,const TMap<int32,TMap<FName,TArray<float>>> & InBindingIndexToConstantValues)
```

[Разбор связанной реализации](symbols-0059.md#sym-58034)

<a id="sym-58891"></a>

## FOptimusConstantContainerInstance::GetConstantValuePerInvocation

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusConstant.h, строка 168 · prototype

```
TArray<float> FOptimusConstantContainerInstance::GetConstantValuePerInvocation(const FOptimusConstantIdentifier & InIdentifier) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58035)

<a id="sym-58892"></a>

## FOptimusConstantContainerInstance::EvaluateAndSaveResult

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusConstant.h, строка 173 · prototype

```
bool FOptimusConstantContainerInstance::EvaluateAndSaveResult(const FOptimusConstantIdentifier InIdentifier,const FString & InExpression,const TMap<FName,TArray<float>> & InDependentConstants)
```

[Разбор связанной реализации](symbols-0059.md#sym-58036)

<a id="sym-58893"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusCoreNotify.h, строка 47 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOptimusGlobalNotifyDelegate,EOptimusGlobalNotifyType,UObject *)
```

Явное объявление · строки 47–47

```
Объявляет многоадресный делегат. Аргументы объявления — (FOptimusGlobalNotifyDelegate,EOptimusGlobalNotifyType,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-58894"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusCoreNotify.h, строка 72 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOptimusGraphNotifyDelegate,EOptimusGraphNotifyType,UOptimusNodeGraph *,UObject *)
```

Явное объявление · строки 72–72

```
Объявляет многоадресный делегат. Аргументы объявления — (FOptimusGraphNotifyDelegate,EOptimusGraphNotifyType,UOptimusNodeGraph *,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-58895"></a>

## Optimus::FormatDimensionNames

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataDomain.h, строка 25 · prototype

```
FString Optimus::FormatDimensionNames(const TArray<FName> & InNames)
```

[Разбор связанной реализации](symbols-0059.md#sym-58047)

<a id="sym-58896"></a>

## FOptimusDataDomain::FOptimusDataDomain

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataDomain.h, строка 54 · prototype

```
FOptimusDataDomain::FOptimusDataDomain()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-58897"></a>

## FOptimusDataDomain::FOptimusDataDomain

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataDomain.h, строка 56 · function

```
FOptimusDataDomain::FOptimusDataDomain(TArray<FName> InDimensionNames)
```

AST · строки 56–58

```
56 Инициализирует — : DimensionNames(InDimensionNames)
58 Пустое тело функции.
```

<a id="sym-58898"></a>

## FOptimusDataDomain::FOptimusDataDomain

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataDomain.h, строка 60 · function

```
FOptimusDataDomain::FOptimusDataDomain(TArray<FName> InDimensionNames,int32 InMultiplier)
```

AST · строки 60–64

```
60 Инициализирует — : DimensionNames(InDimensionNames), Multiplier(DimensionNames.Num() == 1 ? FMath::Max(InMultiplier, 1) : 1)
63 Пустое тело функции.
```

<a id="sym-58899"></a>

## FOptimusDataDomain::FOptimusDataDomain

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataDomain.h, строка 66 · function

```
FOptimusDataDomain::FOptimusDataDomain(FString InExpression)
```

AST · строки 66–69

```
66 Инициализирует — : Type(EOptimusDataDomainType::Expression), Expression(MoveTemp(InExpression))
69 Пустое тело функции.
```

<a id="sym-58900"></a>

## FOptimusDataDomain::FOptimusDataDomain

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataDomain.h, строка 71 · prototype

```
UE_API FOptimusDataDomain::FOptimusDataDomain(const FOptimusExecutionDomain & InExecutionDomain)
```

[Разбор связанной реализации](symbols-0059.md#sym-58048)

<a id="sym-58901"></a>

## FOptimusDataDomain::IsSingleton

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataDomain.h, строка 88 · function

```
bool FOptimusDataDomain::IsSingleton() const
```

AST · строки 88–91

```
90 Возвращает Type == EOptimusDataDomainType::Dimensional && DimensionNames.IsEmpty()
```

<a id="sym-58902"></a>

## FOptimusDataDomain::IsMultiDimensional

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataDomain.h, строка 94 · function

```
bool FOptimusDataDomain::IsMultiDimensional() const
```

AST · строки 94–97

```
96 Возвращает Type == EOptimusDataDomainType::Dimensional && DimensionNames.Num() > 1
```

<a id="sym-58903"></a>

## FOptimusDataDomain::NumDimensions

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataDomain.h, строка 99 · function

```
int FOptimusDataDomain::NumDimensions() const
```

AST · строки 99–113

```
101 Если (Type == EOptimusDataDomainType::Dimensional)
103   Возвращает DimensionNames.Num()
106 Если (Type == EOptimusDataDomainType::Expression)
108   Возвращает 1
111 Вызывает checkNoEntry()
112 Возвращает 0
```

<a id="sym-58904"></a>

## FOptimusDataDomain::IsOneDimensional

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataDomain.h, строка 116 · function

```
bool FOptimusDataDomain::IsOneDimensional() const
```

AST · строки 116–120

```
118 Возвращает (Type == EOptimusDataDomainType::Dimensional && DimensionNames.Num() == 1 ) || (Type == EOptimusDataDomainType::Expression)
```

<a id="sym-58905"></a>

## FOptimusDataDomain::IsFullyDefined

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataDomain.h, строка 122 · function

```
bool FOptimusDataDomain::IsFullyDefined() const
```

AST · строки 122–130

```
124 Если (Type == EOptimusDataDomainType::Expression && Expression.IsEmpty())
126   Возвращает false
129 Возвращает true
```

<a id="sym-58906"></a>

## FOptimusDataDomain::ToString

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataDomain.h, строка 133 · prototype

```
UE_API FString FOptimusDataDomain::ToString() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58049)

Комментарий исходника

```
Convert the data domain to a text serializable string
```

<a id="sym-58907"></a>

## FOptimusDataDomain::FromString

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataDomain.h, строка 136 · prototype

```
UE_API FOptimusDataDomain FOptimusDataDomain::FromString(const FString & InString)
```

[Разбор связанной реализации](symbols-0059.md#sym-58050)

Комментарий исходника

```
Create a data domain object from a serializable string generated by the above function.
```

<a id="sym-58908"></a>

## FOptimusDataDomain::operator ==

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataDomain.h, строка 138 · prototype

```
UE_API bool FOptimusDataDomain::operator ==(const FOptimusDataDomain & InOtherDomain) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58051)

<a id="sym-58909"></a>

## FOptimusDataDomain::operator !=

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataDomain.h, строка 139 · function

```
bool FOptimusDataDomain::operator !=(const FOptimusDataDomain & InOtherDomain) const
```

AST · строки 139–139

```
139 Возвращает !operator==(InOtherDomain)
```

<a id="sym-58910"></a>

## FOptimusDataDomain::PostSerialize

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataDomain.h, строка 140 · prototype

```
UE_API void FOptimusDataDomain::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0059.md#sym-58052)

<a id="sym-58911"></a>

## FOptimusDataDomain::BackCompFixupLevels

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataDomain.h, строка 141 · prototype

```
UE_API void FOptimusDataDomain::BackCompFixupLevels()
```

[Разбор связанной реализации](symbols-0059.md#sym-58053)

<a id="sym-58912"></a>

## FOptimusDataDomain::AsExpression

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataDomain.h, строка 143 · prototype

```
UE_API TOptional<FString> FOptimusDataDomain::AsExpression() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58054)

<a id="sym-58913"></a>

## FOptimusDataDomain::GetUsedConstants

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataDomain.h, строка 145 · prototype

```
UE_API TSet<FName> FOptimusDataDomain::GetUsedConstants() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58055)

<a id="sym-58914"></a>

## FOptimusDataDomain::GetDisplayName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataDomain.h, строка 147 · prototype

```
UE_API FString FOptimusDataDomain::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58056)

<a id="sym-58915"></a>

## FOptimusDataDomain::AreCompatible

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataDomain.h, строка 149 · prototype

```
UE_API bool FOptimusDataDomain::AreCompatible(const FOptimusDataDomain & InOutput,const FOptimusDataDomain & InInput,FString * OutReason)
```

[Разбор связанной реализации](symbols-0059.md#sym-58057)

<a id="sym-58916"></a>

## FOptimusDataType::FOptimusDataType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataType.h, строка 50 · prototype

```
FOptimusDataType::FOptimusDataType()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-58917"></a>

## FOptimusDataType::CreateProperty

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataType.h, строка 54 · prototype

```
UE_API FProperty * FOptimusDataType::CreateProperty(UStruct * InScope,FName InName) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58062)

Комментарий исходника

```
Create an FProperty with the given scope and name, but only if the UsageFlags contains
EOptimusDataTypeUsageFLags::Variable. Otherwise it returns a nullptr.
```

<a id="sym-58918"></a>

## FOptimusDataType::ConvertPropertyValueToShader

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataType.h, строка 66 · prototype

```
UE_API bool FOptimusDataType::ConvertPropertyValueToShader(TArrayView<const uint8> InValue,FShaderValueContainer & OutConvertedValue) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58063)

Комментарий исходника

```
Convert an FProperty value to a value compatible with the shader parameter data layout.
The InValue parameter should point at the memory location governed by the FProperty for
this data type, and OutConvertedValue is an array to store the bytes for the converted
value. If the function failed, a nullptr is returned and the state of the OutConvertedValue
is undefined. Upon success, the return value is a pointer to the value following the
converted input value, and the converted output value array will have been grown to
accommodate the newly converted value.
```

<a id="sym-58919"></a>

## FOptimusDataType::MakeShaderValue

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataType.h, строка 72 · prototype

```
UE_API FShaderValueContainer FOptimusDataType::MakeShaderValue() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58064)

Комментарий исходника

```
Return a value struct that can hold raw shader value of this type
```

<a id="sym-58920"></a>

## FOptimusDataType::CanCreateProperty

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataType.h, строка 75 · prototype

```
UE_API bool FOptimusDataType::CanCreateProperty() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58065)

Комментарий исходника

```
Returns true if the data type can create a FProperty object to represent it.
```

<a id="sym-58921"></a>

## FOptimusDataType::GetNumArrays

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataType.h, строка 78 · prototype

```
UE_API int32 FOptimusDataType::GetNumArrays() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58066)

Комментарий исходника

```
Returns the total number of array members (recursive) in the shader type
```

<a id="sym-58922"></a>

## FOptimusDataType::GetArrayShaderValueOffset

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataType.h, строка 81 · prototype

```
UE_API int32 FOptimusDataType::GetArrayShaderValueOffset(int32 InArrayIndex) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58067)

Комментарий исходника

```
Returns the offset from the beginning of shader type of each array typed shader struct member
```

<a id="sym-58923"></a>

## FOptimusDataType::GetArrayElementShaderValueSize

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataType.h, строка 84 · prototype

```
UE_API int32 FOptimusDataType::GetArrayElementShaderValueSize(int32 InArrayIndex) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58068)

Комментарий исходника

```
Returns the element size of each array typed shader struct member
```

<a id="sym-58924"></a>

## FOptimusDataType::IsArrayType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataType.h, строка 86 · prototype

```
UE_API bool FOptimusDataType::IsArrayType() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58069)

<a id="sym-58925"></a>

## FOptimusDataTypeRef::FOptimusDataTypeRef

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataType.h, строка 132 · prototype

```
UE_API FOptimusDataTypeRef::FOptimusDataTypeRef(FOptimusDataTypeHandle InTypeHandle={})
```

[Разбор связанной реализации](symbols-0059.md#sym-58058)

<a id="sym-58926"></a>

## FOptimusDataTypeRef::IsValid

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataType.h, строка 134 · function

```
bool FOptimusDataTypeRef::IsValid() const
```

AST · строки 134–139

```
138 Возвращает Resolve().IsValid()
```

<a id="sym-58927"></a>

## FOptimusDataTypeRef::operator bool

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataType.h, строка 141 · function

```
FOptimusDataTypeRef::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 141–144

```
143 Возвращает IsValid()
```

<a id="sym-58928"></a>

## FOptimusDataTypeRef::Set

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataType.h, строка 146 · prototype

```
UE_API void FOptimusDataTypeRef::Set(FOptimusDataTypeHandle InTypeHandle)
```

[Разбор связанной реализации](symbols-0059.md#sym-58059)

<a id="sym-58929"></a>

## FOptimusDataTypeRef::Resolve

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataType.h, строка 148 · prototype

```
UE_API FOptimusDataTypeHandle FOptimusDataTypeRef::Resolve() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58060)

<a id="sym-58930"></a>

## FOptimusDataTypeRef::operator ->

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataType.h, строка 150 · function

```
const FOptimusDataType * FOptimusDataTypeRef::operator ->() const
```

AST · строки 150–153

```
152 Возвращает Resolve().Get()
```

<a id="sym-58931"></a>

## FOptimusDataTypeRef::operator *

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataType.h, строка 155 · function

```
const FOptimusDataType & FOptimusDataTypeRef::operator *() const
```

Границы Ctags · строки 155–158

```
157 Возвращает *Resolve().Get()
```

<a id="sym-58932"></a>

## FOptimusDataTypeRef::operator ==

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataType.h, строка 160 · function

```
bool FOptimusDataTypeRef::operator ==(const FOptimusDataTypeRef & InOther) const
```

AST · строки 160–163

```
162 Возвращает TypeName == InOther.TypeName && TypeObject == InOther.TypeObject
```

<a id="sym-58933"></a>

## FOptimusDataTypeRef::operator !=

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataType.h, строка 165 · function

```
bool FOptimusDataTypeRef::operator !=(const FOptimusDataTypeRef & InOther) const
```

AST · строки 165–168

```
167 Возвращает TypeName != InOther.TypeName || TypeObject != InOther.TypeObject
```

<a id="sym-58934"></a>

## FOptimusDataTypeRef::PostSerialize

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataType.h, строка 177 · prototype

```
UE_API void FOptimusDataTypeRef::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0059.md#sym-58061)

<a id="sym-58935"></a>

## FOptimusDataTypeRegistry::DECLARE_EVENT_OneParam

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 23 · prototype

```
FOptimusDataTypeRegistry::DECLARE_EVENT_OneParam(FOptimusDataTypeRegistry,FOnDataTypeChanged,FName)
```

Явное объявление · строки 23–23

```
Объявляет событие. Аргументы объявления — (FOptimusDataTypeRegistry,FOnDataTypeChanged,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-58936"></a>

## FOptimusDataTypeRegistry::GetTypeName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 45 · prototype

```
FName FOptimusDataTypeRegistry::GetTypeName(const FFieldClass & InFieldClass)
```

[Разбор связанной реализации](symbols-0059.md#sym-58094)

<a id="sym-58937"></a>

## FOptimusDataTypeRegistry::GetTypeName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 46 · prototype

```
FName FOptimusDataTypeRegistry::GetTypeName(UScriptStruct * InStruct)
```

[Разбор связанной реализации](symbols-0059.md#sym-58095)

<a id="sym-58938"></a>

## FOptimusDataTypeRegistry::GetTypeName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 47 · prototype

```
FName FOptimusDataTypeRegistry::GetTypeName(const FAssetData & InStructAsset)
```

[Разбор связанной реализации](symbols-0059.md#sym-58096)

<a id="sym-58939"></a>

## FOptimusDataTypeRegistry::GetArrayTypeName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 49 · prototype

```
FName FOptimusDataTypeRegistry::GetArrayTypeName(const FFieldClass & InFieldClass)
```

[Разбор связанной реализации](symbols-0059.md#sym-58097)

<a id="sym-58940"></a>

## FOptimusDataTypeRegistry::GetArrayTypeName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 50 · prototype

```
FName FOptimusDataTypeRegistry::GetArrayTypeName(UScriptStruct * InStruct)
```

[Разбор связанной реализации](symbols-0059.md#sym-58098)

<a id="sym-58941"></a>

## FOptimusDataTypeRegistry::GetArrayTypeName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 51 · prototype

```
FName FOptimusDataTypeRegistry::GetArrayTypeName(FName InElementTypeName)
```

[Разбор связанной реализации](symbols-0059.md#sym-58099)

<a id="sym-58942"></a>

## FOptimusDataTypeRegistry::Get

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 54 · prototype

```
FOptimusDataTypeRegistry & FOptimusDataTypeRegistry::Get()
```

[Разбор связанной реализации](symbols-0059.md#sym-58100)

Комментарий исходника

```
Get the singleton registry object
```

<a id="sym-58943"></a>

## FOptimusDataTypeRegistry::RegisterType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 57 · prototype

```
bool FOptimusDataTypeRegistry::RegisterType(const FFieldClass & InFieldType,const FText & InDisplayName,FShaderValueTypeHandle InShaderValueType,PropertyCreateFuncT InPropertyCreateFunc,PropertyValueConvertFuncT InPropertyValueConvertFunc,FName InPinCategory,TOptional<FLinearColor> InPinColor,EOptimusDataTypeUsageFlags InUsageFlags)
```

[Разбор связанной реализации](symbols-0059.md#sym-58111)

Комментарий исходника

```
Register a POD type that has corresponding types on both the UE and HLSL side.
```

<a id="sym-58944"></a>

## FOptimusDataTypeRegistry::RegisterType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 69 · prototype

```
bool FOptimusDataTypeRegistry::RegisterType(UScriptStruct * InStructType,FShaderValueTypeHandle InShaderValueType,TOptional<FLinearColor> InPinColor,bool bInShowElements,EOptimusDataTypeUsageFlags InUsageFlags)
```

[Разбор связанной реализации](symbols-0059.md#sym-58113)

Комментарий исходника

```
Register a complex type that has corresponding types on both the UE and HLSL side.
```

<a id="sym-58945"></a>

## FOptimusDataTypeRegistry::RegisterType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 77 · prototype

```
bool FOptimusDataTypeRegistry::RegisterType(UScriptStruct * InStructType,const FText & InDisplayName,FShaderValueTypeHandle InShaderValueType,TOptional<FLinearColor> InPinColor,bool bInShowElements,EOptimusDataTypeUsageFlags InUsageFlags)
```

[Разбор связанной реализации](symbols-0059.md#sym-58114)

<a id="sym-58946"></a>

## FOptimusDataTypeRegistry::RegisterType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 88 · prototype

```
bool FOptimusDataTypeRegistry::RegisterType(UScriptStruct * InStructType,FShaderValueTypeHandle InShaderValueType,PropertyValueConvertFuncT InPropertyValueConvertFunc,TOptional<FLinearColor> InPinColor,bool bInShowElements,EOptimusDataTypeUsageFlags InUsageFlags)
```

[Разбор связанной реализации](symbols-0059.md#sym-58118)

Комментарий исходника

```
Register a complex type that has corresponding types on both the UE and HLSL side
that requires a custom conversion function
```

<a id="sym-58947"></a>

## FOptimusDataTypeRegistry::RegisterType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 97 · prototype

```
bool FOptimusDataTypeRegistry::RegisterType(UScriptStruct * InStructType,const FText & InDisplayName,FShaderValueTypeHandle InShaderValueType,PropertyValueConvertFuncT InPropertyValueConvertFunc,TOptional<FLinearColor> InPinColor,bool bInShowElements,EOptimusDataTypeUsageFlags InUsageFlags)
```

[Разбор связанной реализации](symbols-0059.md#sym-58119)

<a id="sym-58948"></a>

## FOptimusDataTypeRegistry::RegisterType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 108 · prototype

```
bool FOptimusDataTypeRegistry::RegisterType(UScriptStruct * InStructType,const FText & InDisplayName,TOptional<FLinearColor> InPinColor,EOptimusDataTypeUsageFlags InUsageFlags)
```

[Разбор связанной реализации](symbols-0059.md#sym-58122)

Комментарий исходника

```
Register a complex type that has only has correspondence on the UE side.
```

<a id="sym-58949"></a>

## FOptimusDataTypeRegistry::RegisterType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 115 · prototype

```
bool FOptimusDataTypeRegistry::RegisterType(UClass * InClassType,const FText & InDisplayName,TOptional<FLinearColor> InPinColor,EOptimusDataTypeUsageFlags InUsageFlags)
```

[Разбор связанной реализации](symbols-0059.md#sym-58125)

<a id="sym-58950"></a>

## FOptimusDataTypeRegistry::RegisterType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 124 · prototype

```
bool FOptimusDataTypeRegistry::RegisterType(FName InTypeName,const FText & InDisplayName,FShaderValueTypeHandle InShaderValueType,FName InPinCategory,UObject * InPinSubCategory,FLinearColor InPinColor,EOptimusDataTypeUsageFlags InUsageFlags)
```

[Разбор связанной реализации](symbols-0059.md#sym-58128)

Комментарий исходника

```
Register a type that only has correspondence on the HLSL side.
Presence of the EOptimusDataTypeFlags::UseInVariable results in an error.
```

<a id="sym-58951"></a>

## FOptimusDataTypeRegistry::RegisterStructType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 135 · prototype

```
bool FOptimusDataTypeRegistry::RegisterStructType(UScriptStruct * InStructType)
```

[Разбор связанной реализации](symbols-0059.md#sym-58102)

Комментарий исходника

```
Register a complex type that has corresponding types on both the UE and HLSL side.
```

<a id="sym-58952"></a>

## FOptimusDataTypeRegistry::RegisterArrayTypeIfApplicable

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 140 · prototype

```
bool FOptimusDataTypeRegistry::RegisterArrayTypeIfApplicable(FOptimusDataTypeHandle InElementDataType)
```

[Разбор связанной реализации](symbols-0059.md#sym-58107)

Комментарий исходника

```
Register a array type that has corresponding types on both the UE and HLSL side.
```

<a id="sym-58953"></a>

## FOptimusDataTypeRegistry::RefreshStructType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 145 · prototype

```
void FOptimusDataTypeRegistry::RefreshStructType(UUserDefinedStruct * InStructType)
```

[Разбор связанной реализации](symbols-0059.md#sym-58110)

Комментарий исходника

```
Refresh struct type info in case a user defined struct is changed.
```

<a id="sym-58954"></a>

## FOptimusDataTypeRegistry::UnregisterType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 150 · prototype

```
void FOptimusDataTypeRegistry::UnregisterType(FName InTypeName)
```

[Разбор связанной реализации](symbols-0059.md#sym-58158)

Комментарий исходника

```
Unregister a type
```

<a id="sym-58955"></a>

## FOptimusDataTypeRegistry::GetAllTypes

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 153 · prototype

```
TArray<FOptimusDataTypeHandle> FOptimusDataTypeRegistry::GetAllTypes() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58130)

Комментарий исходника

```
Returns all registered types
```

<a id="sym-58956"></a>

## FOptimusDataTypeRegistry::FindType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 158 · prototype

```
FOptimusDataTypeHandle FOptimusDataTypeRegistry::FindType(const FProperty & InProperty) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58131)

Комментарий исходника

```
Find the registered type associated with the given property's type. Returns an invalid
handle if no registered type is associated.
```

<a id="sym-58957"></a>

## FOptimusDataTypeRegistry::FindArrayType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 163 · prototype

```
FOptimusDataTypeHandle FOptimusDataTypeRegistry::FindArrayType(const FProperty & InProperty) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58132)

Комментарий исходника

```
Find the registered array type associated with the given property's type. Returns an invalid
handle if no registered type is associated.
```

<a id="sym-58958"></a>

## FOptimusDataTypeRegistry::FindType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 168 · prototype

```
FOptimusDataTypeHandle FOptimusDataTypeRegistry::FindType(const FFieldClass & InFieldType) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58133)

Комментарий исходника

```
Find the registered type associated with the given field class. Returns an invalid
handle if no registered type is associated.
```

<a id="sym-58959"></a>

## FOptimusDataTypeRegistry::FindArrayType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 173 · prototype

```
FOptimusDataTypeHandle FOptimusDataTypeRegistry::FindArrayType(const FFieldClass & InFieldType) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58134)

Комментарий исходника

```
Find the registered array type associated with the given field class. Returns an invalid
handle if no registered array type is associated.
```

<a id="sym-58960"></a>

## FOptimusDataTypeRegistry::FindType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 178 · prototype

```
FOptimusDataTypeHandle FOptimusDataTypeRegistry::FindType(const UClass & InClassType) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58135)

Комментарий исходника

```
Find the registered type associated with the given object class. Returns an invalid
handle if no registered type is associated.
```

<a id="sym-58961"></a>

## FOptimusDataTypeRegistry::FindArrayType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 183 · prototype

```
FOptimusDataTypeHandle FOptimusDataTypeRegistry::FindArrayType(const UClass & InClassType) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58136)

Комментарий исходника

```
Find the registered array type associated with the given object class. Returns an invalid
handle if no registered array type is associated.
```

<a id="sym-58962"></a>

## FOptimusDataTypeRegistry::FindType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 188 · prototype

```
FOptimusDataTypeHandle FOptimusDataTypeRegistry::FindType(FName InTypeName) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58137)

Комментарий исходника

```
Find the registered type with the given name. Returns an invalid handle if no registered 
type with that name exists.
```

<a id="sym-58963"></a>

## FOptimusDataTypeRegistry::FindArrayType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 193 · prototype

```
FOptimusDataTypeHandle FOptimusDataTypeRegistry::FindArrayType(FName InTypeName) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58138)

Комментарий исходника

```
Find the registered array type with the given element type name. Returns an invalid handle if no registered
type with that name exists.
```

<a id="sym-58964"></a>

## FOptimusDataTypeRegistry::FindType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 198 · prototype

```
FOptimusDataTypeHandle FOptimusDataTypeRegistry::FindType(UScriptStruct * InStruct) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58139)

Комментарий исходника

```
Find the registered array type with the given struct. Returns an invalid handle if no registered 
type with that name exists.
```

<a id="sym-58965"></a>

## FOptimusDataTypeRegistry::FindArrayType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 203 · prototype

```
FOptimusDataTypeHandle FOptimusDataTypeRegistry::FindArrayType(UScriptStruct * InStruct) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58140)

Комментарий исходника

```
Find the registered arraytype with the given element type struct. Returns an invalid handle if no registered 
type with that name exists.
```

<a id="sym-58966"></a>

## FOptimusDataTypeRegistry::FindType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 210 · prototype

```
FOptimusDataTypeHandle FOptimusDataTypeRegistry::FindType(FShaderValueTypeHandle InValueType) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58141)

Комментарий исходника

```
FIXME: We should allow for some kind of type hinting from the HLSL side (e.g. vector4 a color or a vector of four independent scalars).
```

<a id="sym-58967"></a>

## FOptimusDataTypeRegistry::FindArrayType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 217 · prototype

```
FOptimusDataTypeHandle FOptimusDataTypeRegistry::FindArrayType(FShaderValueTypeHandle InValueType) const
```

Комментарий исходника

```
FIXME: We should allow for some kind of type hinting from the HLSL side (e.g. vector4 a color or a vector of four independent scalars).
```

<a id="sym-58968"></a>

## FOptimusDataTypeRegistry::FindPropertyValueConvertFunc

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 222 · prototype

```
PropertyValueConvertFuncT FOptimusDataTypeRegistry::FindPropertyValueConvertFunc(FName InTypeName) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58151)

Комментарий исходника

```
A helper function to return a property conversion function. The function can be unbound
and that should be checked prior to calling
```

<a id="sym-58969"></a>

## FOptimusDataTypeRegistry::FindArrayMetadata

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 225 · prototype

```
TArray<FArrayMetadata> FOptimusDataTypeRegistry::FindArrayMetadata(FName InTypeName) const
```

Комментарий исходника

```
A helper function to return the array metadata.
```

<a id="sym-58970"></a>

## FOptimusDataTypeRegistry::FindAttributeType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 228 · prototype

```
UScriptStruct * FOptimusDataTypeRegistry::FindAttributeType(FName InTypeName) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58153)

Комментарий исходника

```
A helper function to return the corresponding animation attribute type.
```

<a id="sym-58971"></a>

## FOptimusDataTypeRegistry::GetAllTypesWithAtomicSupport

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 230 · prototype

```
TArray<FOptimusDataTypeHandle> FOptimusDataTypeRegistry::GetAllTypesWithAtomicSupport() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58154)

<a id="sym-58972"></a>

## FOptimusDataTypeRegistry::DoesTypeSupportAtomic

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 232 · prototype

```
bool FOptimusDataTypeRegistry::DoesTypeSupportAtomic(FOptimusDataTypeHandle InType)
```

[Разбор связанной реализации](symbols-0059.md#sym-58155)

<a id="sym-58973"></a>

## FOptimusDataTypeRegistry::GetOnDataTypeChanged

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 234 · prototype

```
FOnDataTypeChanged & FOptimusDataTypeRegistry::GetOnDataTypeChanged()
```

[Разбор связанной реализации](symbols-0059.md#sym-58156)

<a id="sym-58974"></a>

## FOptimusDataTypeRegistry::GetReferencerName

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 237 · function

```
FString FOptimusDataTypeRegistry::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FOptimusDataTypeRegistry". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–237

```
237 Возвращает TEXT("FOptimusDataTypeRegistry")
```

<a id="sym-58975"></a>

## FOptimusDataTypeRegistry::AddReferencedObjects

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 238 · prototype

```
void FOptimusDataTypeRegistry::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0059.md#sym-58157)

<a id="sym-58976"></a>

## FOptimusDataTypeRegistry::RegisterBuiltinTypes

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 245 · prototype

```
void FOptimusDataTypeRegistry::RegisterBuiltinTypes()
```

[Разбор связанной реализации](symbols-0059.md#sym-58078)

Комментарий исходника

```
Call during module init to register all known built-in types
```

<a id="sym-58977"></a>

## FOptimusDataTypeRegistry::UnregisterAllTypes

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 248 · prototype

```
void FOptimusDataTypeRegistry::UnregisterAllTypes()
```

[Разбор связанной реализации](symbols-0059.md#sym-58142)

Комментарий исходника

```
Call during module shutdown to release memory
```

<a id="sym-58978"></a>

## FOptimusDataTypeRegistry::RegisterEngineCallbacks

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 251 · prototype

```
void FOptimusDataTypeRegistry::RegisterEngineCallbacks()
```

[Разбор связанной реализации](symbols-0059.md#sym-58143)

Комментарий исходника

```
Call during module init to register asset registry callbacks for struct type registration
```

<a id="sym-58979"></a>

## FOptimusDataTypeRegistry::UnregisterEngineCallbacks

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 254 · prototype

```
void FOptimusDataTypeRegistry::UnregisterEngineCallbacks()
```

[Разбор связанной реализации](symbols-0059.md#sym-58144)

Комментарий исходника

```
Call during module shutdown to unregister asset registry callbacks
```

<a id="sym-58980"></a>

## FOptimusDataTypeRegistry::FindPropertyCreateFunc

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 259 · prototype

```
PropertyCreateFuncT FOptimusDataTypeRegistry::FindPropertyCreateFunc(FName InTypeName) const
```

[Разбор связанной реализации](symbols-0059.md#sym-58145)

Комментарий исходника

```
A helper function to return a property create function. The function can be unbound
 and that should be checked prior to calling
```

<a id="sym-58981"></a>

## FOptimusDataTypeRegistry::FOptimusDataTypeRegistry

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 263 · prototype

```
FOptimusDataTypeRegistry::FOptimusDataTypeRegistry()
```

[Разбор связанной реализации](symbols-0059.md#sym-58146)

<a id="sym-58982"></a>

## FOptimusDataTypeRegistry::OnFilesLoaded

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 266 · prototype

```
void FOptimusDataTypeRegistry::OnFilesLoaded()
```

[Разбор связанной реализации](symbols-0059.md#sym-58147)

Комментарий исходника

```
Callbacks to update registry when user defined structs are loaded/removed/renamed
```

<a id="sym-58983"></a>

## FOptimusDataTypeRegistry::OnAssetRemoved

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 267 · prototype

```
void FOptimusDataTypeRegistry::OnAssetRemoved(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0059.md#sym-58148)

<a id="sym-58984"></a>

## FOptimusDataTypeRegistry::OnAssetRenamed

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 268 · prototype

```
void FOptimusDataTypeRegistry::OnAssetRenamed(const FAssetData & InAssetData,const FString & InOldName)
```

[Разбор связанной реализации](symbols-0059.md#sym-58149)

<a id="sym-58985"></a>

## FOptimusDataTypeRegistry::OnAnimationAttributeRegistryChanged

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 271 · prototype

```
void FOptimusDataTypeRegistry::OnAnimationAttributeRegistryChanged(const UScriptStruct * InScriptStruct,bool bIsAdded)
```

[Разбор связанной реализации](symbols-0059.md#sym-58150)

Комментарий исходника

```
Callbacks to update registry when list of user defined structs supported by the animation attribute system is changed
```

<a id="sym-58986"></a>

## FOptimusDataTypeRegistry::RegisterType

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 274 · prototype

```
bool FOptimusDataTypeRegistry::RegisterType(FName InTypeName,TFunction<void (FOptimusDataType &)> InFillFunc,PropertyCreateFuncT InPropertyCreateFunc={},PropertyValueConvertFuncT InPropertyValueConvertFunc={},TArray<FArrayMetadata> InArrayMetadata={} )
```

[Разбор связанной реализации](symbols-0059.md#sym-58101)

<a id="sym-58987"></a>

## FOptimusDataTypeRegistry::GetStructTypeUsageFlag

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDataTypeRegistry.h, строка 283 · prototype

```
EOptimusDataTypeUsageFlags FOptimusDataTypeRegistry::GetStructTypeUsageFlag(UScriptStruct * InStruct)
```

[Разбор связанной реализации](symbols-0059.md#sym-58074)

Комментарий исходника

```
Check if a type can be registered
```

<a id="sym-58988"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 43 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOptimusCompileBegin,UOptimusDeformer *)
```

Явное объявление · строки 43–43

```
Объявляет многоадресный делегат. Аргументы объявления — (FOptimusCompileBegin,UOptimusDeformer *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-58989"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 44 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOptimusCompileEnd,UOptimusDeformer *)
```

Явное объявление · строки 44–44

```
Объявляет многоадресный делегат. Аргументы объявления — (FOptimusCompileEnd,UOptimusDeformer *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-58990"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 45 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOptimusGraphCompileMessageDelegate,FOptimusCompilerDiagnostic const &)
```

Явное объявление · строки 45–45

```
Объявляет многоадресный делегат. Аргументы объявления — (FOptimusGraphCompileMessageDelegate,FOptimusCompilerDiagnostic const &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-58991"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 46 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOptimusConstantValueUpdate,TSoftObjectPtr<UObject>,FOptimusValueContainerStruct const &)
```

Явное объявление · строки 46–46

```
Объявляет многоадресный делегат. Аргументы объявления — (FOptimusConstantValueUpdate,TSoftObjectPtr<UObject>,FOptimusValueContainerStruct const &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-58992"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 47 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOptimusSetAllInstancesCanbeActive,bool)
```

Явное объявление · строки 47–47

```
Объявляет многоадресный делегат. Аргументы объявления — (FOptimusSetAllInstancesCanbeActive,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-58993"></a>

## UOptimusDeformer::UOptimusDeformer

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 148 · prototype

```
UE_API UOptimusDeformer::UOptimusDeformer()
```

[Разбор связанной реализации](symbols-0059.md#sym-58159)

<a id="sym-58994"></a>

## UOptimusDeformer::GetActionStack

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 151 · prototype

```
UE_API UOptimusActionStack * UOptimusDeformer::GetActionStack()
```

[Разбор связанной реализации](symbols-0059.md#sym-58160)

Комментарий исходника

```
Get the action stack for this deformer graph
```

<a id="sym-58995"></a>

## UOptimusDeformer::GetStatus

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 154 · function

```
EOptimusDeformerStatus UOptimusDeformer::GetStatus() const
```

AST · строки 154–157

```
156 Возвращает Status
```

<a id="sym-58996"></a>

## UOptimusDeformer::GetNotifyDelegate

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 162 · function

```
FOptimusGlobalNotifyDelegate & UOptimusDeformer::GetNotifyDelegate()
```

Границы Ctags · строки 162–162

```
162 Возвращает GlobalNotifyDelegate
```

<a id="sym-58997"></a>

## UOptimusDeformer::AddSetupGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 168 · prototype

```
UE_API UOptimusNodeGraph * UOptimusDeformer::AddSetupGraph()
```

[Разбор связанной реализации](symbols-0059.md#sym-58161)

Комментарий исходника

```
Add a setup graph. This graph is executed once when the deformer is first run from a
mesh component. If the graph already exists, this function does nothing and returns 
nullptr.
```

<a id="sym-58998"></a>

## UOptimusDeformer::AddTriggerGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 176 · prototype

```
UE_API UOptimusNodeGraph * UOptimusDeformer::AddTriggerGraph(const FString & InName)
```

[Разбор связанной реализации](symbols-0059.md#sym-58162)

Комментарий исходника

```
Add a trigger graph. This graph will be scheduled to execute on next tick, prior to the
update graph being executed, after being triggered from a blueprint.
@param InName The name to give the graph. The name "Setup" cannot be used, since it's a
 reserved name.
```

<a id="sym-58999"></a>

## UOptimusDeformer::GetUpdateGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 179 · prototype

```
UE_API UOptimusNodeGraph * UOptimusDeformer::GetUpdateGraph() const
```

[Разбор связанной реализации](symbols-0059.md#sym-58163)

Комментарий исходника

```
Returns the update graph. The update graph will always exist, and there is only one.
```

<a id="sym-59000"></a>

## UOptimusDeformer::RemoveGraph

Plugins/Animation/DeformerGraph/Source/OptimusCore/Public/OptimusDeformer.h, строка 181 · prototype

```
UE_API bool UOptimusDeformer::RemoveGraph(UOptimusNodeGraph * InGraph)
```

[Разбор связанной реализации](symbols-0059.md#sym-58164)

Комментарий исходника

```
Remove a graph and delete it.
```

