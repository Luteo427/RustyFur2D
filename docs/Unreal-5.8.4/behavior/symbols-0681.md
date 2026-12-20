# Записи 680001–681000

[По модулям](README.md) · [Предыдущий том](symbols-0680.md) · [Следующий том](symbols-0682.md)

<a id="sym-680001"></a>

## Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::FConfigReflector

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 831 · function

```
Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::FConfigReflector(FMetasoundFrontendGraphLayer InLayer)
```

AST · строки 831–834

```
832 Инициализирует — : Layer(MoveTemp(InLayer))
833 Пустое тело функции.
```

<a id="sym-680002"></a>

## Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::Execute

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 836 · function

```
FString Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::Execute()
```

AST · строки 836–909

```
838 Объявляет — FString SetBuildPageCode;
840 Объявляет — const FName PageName = UMetaSoundSettings::GetPageName(Layer.Graph.PageID);
841 Если (PageName != Frontend::DefaultPageName)
843   Записывает в SetBuildPageCode значение FString::Printf(TEXT("\n// Page Setup\n.SetBuildPage(\"%s\")\n"), *PageName.ToString())
847 Вызывает CacheDependencies()
849 Ветка препроцессора — #if WITH_EDITORONLY_DATA
850   Вызывает CacheInputNodes()
854 Вызывает ReflectInterfaces()
857 Вызывает ReflectNodes()
859 Вызывает ReflectInputs()
860 Вызывает ReflectOutputs()
861 Вызывает ReflectVariables()
862 Вызывает ReflectEdges()
864 Вызывает ReflectNodeInputDefaults()
866 Объявляет — TStringBuilder<0> LayerCode;
867 Объявляет — auto AddSection = [&LayerCode](FStringBuilderBase& SectionCode, bool bNextLine = true) { FStringView SectionView = SectionCode.ToView(); if (!SectionView.IsEmpty()) { LayerCode.Append(SectionView); if (bNextLine) { LayerCode.AppendChar('\n'); } } SectionCode = { }; };
881 Вызывает LayerCode.Append(TEXT("using namespace Metasound::Frontend;\n"))
882 Вызывает LayerCode.Append(TEXT("using FDC = Metasound::Engine::FDocumentConfigurator;\n"))
883 Вызывает LayerCode.Append(TEXT("FDC Configurator(FDC::FArgs { .Builder = &OutBuilder });\n"))
884 Вызывает LayerCode.Append(TEXT("return Configurator\n"))
886 Если (!SetBuildPageCode.IsEmpty())
888   Вызывает LayerCode.Append(SetBuildPageCode)
891 Вызывает AddSection(InterfaceCode)
892 Вызывает AddSection(InputCode)
893 Вызывает AddSection(OutputCode)
895 Вызывает AddSection(VariableCode)
896 Вызывает AddSection(VariableSetNodeCode)
897 Вызывает AddSection(VariableGetNodeCode)
898 Вызывает AddSection(VariableGetDelayedNodeCode)
900 Вызывает AddSection(InputNodeCode)
901 Вызывает AddSection(NodeCode)
902 Вызывает AddSection(NodeInputDefaultsCode)
904 Вызывает AddSection(EdgesCode)
905 Вызывает AddSection(OutputEdgesCode)
907 Вызывает LayerCode.Append(TEXT(".Succeeded();\n"))
908 Возвращает FString(LayerCode)
```

<a id="sym-680003"></a>

## Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::Execute::__anona22ebad71402

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 868 · function

```
Metasound::Engine::ConfigCodeReflectorPrivate::FConfigReflector::Execute::__anona22ebad71402(FStringBuilderBase& SectionCode, bool bNextLine = true)
```

Лямбда AST · строки 868–879

```
867 Захват лямбды — [&LayerCode]
869 Объявляет — FStringView SectionView = SectionCode.ToView();
870 Если (!SectionView.IsEmpty())
872   Вызывает LayerCode.Append(SectionView)
873   Если (bNextLine)
875     Вызывает LayerCode.AppendChar('\n')
878 Записывает в SectionCode значение { }
```

<a id="sym-680004"></a>

## Metasound::Engine::FDocumentConfigurator::FDocumentConfigurator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 914 · function

```
Metasound::Engine::FDocumentConfigurator::FDocumentConfigurator(UMetaSoundBuilderBase & InBuilder)
```

Передаёт управление Builder.Reset с аргументами &InBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 914–917

```
916 Вызывает Builder.Reset(&InBuilder)
```

<a id="sym-680005"></a>

## Metasound::Engine::FDocumentConfigurator::FDocumentConfigurator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 920 · function

```
Metasound::Engine::FDocumentConfigurator::FDocumentConfigurator(const FDocumentConfigurator::FArgs & Args)
```

Границы Ctags · строки 920–936

```
925 Вызывает checkf(Args.Builder, TEXT("Builder must be supplied via document configurator arguments"))
927 Объявляет — UObject& MetaSoundObject = Args.Builder->CastDocumentObjectChecked<UObject>();
928 Вызывает Builder.Reset(&FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(MetaSoundObject))
930 Вызывает checkf(Args.Builder == &Builder->GetConstBuilder(), TEXT("Builder provided in arguments differs from that registered with the DocumentBuilderRegistry."))
932 Если (Args.bResetDoc)
934   Вызывает ResetDocument()
```

<a id="sym-680006"></a>

## Metasound::Engine::FDocumentConfigurator::~FDocumentConfigurator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 938 · function

```
Metasound::Engine::FDocumentConfigurator::~FDocumentConfigurator()
```

AST · строки 938–945

```
942 Объявляет — EMetaSoundBuilderResult InjectResult = EMetaSoundBuilderResult::Failed;
943 Объявляет — constexpr bool bForceNodeCreation = false;
944 Вызывает Builder->InjectInputTemplateNodes(bForceNodeCreation, InjectResult)
```

<a id="sym-680007"></a>

## Metasound::Engine::FDocumentConfigurator::Add

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 947 · function

```
FDocumentConfigurator & Metasound::Engine::FDocumentConfigurator::Add(FDocumentConfigurator::FInterface Interface)
```

Границы Ctags · строки 947–960

```
949 Объявляет — const bool bSucceeded = Builder->GetBuilder().ModifyInterfaces(Frontend::FModifyInterfaceOptions( { }, // None removed { Interface.Version } ));
954 Если (Result == EMetaSoundBuilderResult::Succeeded)
956   Записывает в Result значение bSucceeded ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
959 Возвращает *this
```

<a id="sym-680008"></a>

## Metasound::Engine::FDocumentConfigurator::Add

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 962 · function

```
FDocumentConfigurator & Metasound::Engine::FDocumentConfigurator::Add(FDocumentConfigurator::FInput Input)
```

Границы Ctags · строки 962–980

```
964 Объявляет — using namespace Frontend;
966 Объявляет — EMetaSoundBuilderResult StepResult = EMetaSoundBuilderResult::Failed;
968 Объявляет — FMetaSoundBuilderNodeOutputHandle OutputHandle = Builder->AddGraphInputNode(Input.Name, Input.DataType, MoveTemp(Input.DefaultValue), StepResult, Input.bIsConstructorInput);
969 Если (StepResult == EMetaSoundBuilderResult::Succeeded)
971   Вызывает Builder->SetNodeLocation(OutputHandle.NodeID, Input.Location + Offset, StepResult)
974 Если (Result == EMetaSoundBuilderResult::Succeeded)
976   Записывает в Result значение StepResult
979 Возвращает *this
```

<a id="sym-680009"></a>

## Metasound::Engine::FDocumentConfigurator::Add

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 983 · function

```
FDocumentConfigurator & Metasound::Engine::FDocumentConfigurator::Add(FDocumentConfigurator::FInputNode InputNode)
```

Границы Ctags · строки 983–1030

```
985 Объявляет — using namespace Frontend;
987 Объявляет — EMetaSoundBuilderResult StepResult = EMetaSoundBuilderResult::Failed;
989 Объявляет — FMetaSoundNodeHandle NodeHandle;
990 Если (NodeNameToHandle.Contains(InputNode.NodeName))
992   Вызывает UE_LOGF(LogMetaSound, Error, "Node with name '%ls' already exists. Failed to add node instance to MetaSound graph", *InputNode.InputName.ToString())
995   Записывает в StepResult значение EMetaSoundBuilderResult::Failed
997 Иначе
999   Если (const INodeTemplate* Template = INodeTemplateRegistry::Get().FindTemplate(FInputNodeTemplate::ClassName); ensure(Template))
1001     Если (const FMetasoundFrontendClassInput* Input = Builder->GetConstBuilder().FindGraphInput(InputNode.InputName))
1003       Объявляет — FNodeTemplateGenerateInterfaceParams Params { .InputsToConnect = { Input->TypeName }, .OutputsToConnect = { Input->TypeName } };
1004       Если (const FMetasoundFrontendNode* TemplateNode = Builder->GetBuilder().AddNodeByTemplate(*Template, MoveTemp(Params), FGuid::NewGuid()))
1006         Вызывает Builder->ConnectGraphInputToNode(InputNode.InputName, FMetaSoundNodeHandle(TemplateNode->GetID()), "Value", StepResult)
1007         Если (StepResult == EMetaSoundBuilderResult::Succeeded)
1009           Записывает в NodeHandle.NodeID значение TemplateNode->GetID()
1010           Вызывает NodeNameToHandle.Add(InputNode.NodeName, NodeHandle)
1011           Вызывает Builder->SetNodeLocation(NodeHandle, InputNode.Location + Offset, StepResult)
1015     Иначе
1017       Вызывает UE_LOGF(LogMetaSound, Error, "Input Node could not be added: Input '%ls' not found (must add input first)", *InputNode.InputName.ToString())
1024 Если (Result == EMetaSoundBuilderResult::Succeeded)
1026   Записывает в Result значение StepResult
1029 Возвращает *this
```

<a id="sym-680010"></a>

## Metasound::Engine::FDocumentConfigurator::Add

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 1033 · function

```
FDocumentConfigurator & Metasound::Engine::FDocumentConfigurator::Add(FDocumentConfigurator::FOutput Output)
```

Границы Ctags · строки 1033–1046

```
1035 Объявляет — using namespace Frontend;
1037 Объявляет — EMetaSoundBuilderResult StepResult = EMetaSoundBuilderResult::Failed;
1039 Вызывает Builder->AddGraphOutputNode(Output.Name, Output.DataType, MoveTemp(Output.DefaultValue), StepResult, Output.bIsConstructorOutput)
1040 Если (StepResult == EMetaSoundBuilderResult::Failed)
1042   Записывает в Result значение StepResult
1045 Возвращает *this
```

<a id="sym-680011"></a>

## Metasound::Engine::FDocumentConfigurator::Add

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 1048 · function

```
FDocumentConfigurator & Metasound::Engine::FDocumentConfigurator::Add(FDocumentConfigurator::FVariable Variable)
```

Границы Ctags · строки 1048–1058

```
1050 Объявляет — const FMetasoundFrontendVariable* NewVariable = Builder->GetBuilder().AddGraphVariable(Variable.Name, Variable.DataType, &Variable.DefaultValue);
1052 Если (!NewVariable)
1054   Записывает в Result значение EMetaSoundBuilderResult::Failed
1057 Возвращает *this
```

<a id="sym-680012"></a>

## Metasound::Engine::FDocumentConfigurator::Add

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 1060 · function

```
FDocumentConfigurator & Metasound::Engine::FDocumentConfigurator::Add(FDocumentConfigurator::FVariableSetNode Node)
```

Границы Ctags · строки 1060–1089

```
1062 Объявляет — EMetaSoundBuilderResult StepResult = EMetaSoundBuilderResult::Failed;
1064 Если (NodeNameToHandle.Contains(Node.Name))
1066   Вызывает UE_LOGF(LogMetaSound, Error, "Node with name '%ls' already exists. Failed to add variable set node to MetaSound graph", *Node.Name.ToString())
1068 Иначе
1070   Если (const FMetasoundFrontendNode* MutatorNode = Builder->GetBuilder().AddGraphVariableMutatorNode(Node.VariableName, FGuid::NewGuid()))
1072     Объявляет — FMetaSoundNodeHandle NodeHandle;
1073     Записывает в NodeHandle.NodeID значение MutatorNode->GetID()
1074     Вызывает NodeNameToHandle.Add(Node.Name, NodeHandle)
1075     Вызывает Builder->SetNodeLocation(NodeHandle, Node.Location + Offset, StepResult)
1077   Иначе
1079     Записывает в StepResult значение EMetaSoundBuilderResult::Failed
1083 Если (Result == EMetaSoundBuilderResult::Succeeded)
1085   Записывает в Result значение StepResult
1088 Возвращает *this
```

<a id="sym-680013"></a>

## Metasound::Engine::FDocumentConfigurator::Add

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 1091 · function

```
FDocumentConfigurator & Metasound::Engine::FDocumentConfigurator::Add(FDocumentConfigurator::FVariableGetNode Node)
```

Границы Ctags · строки 1091–1116

```
1093 Объявляет — EMetaSoundBuilderResult StepResult = EMetaSoundBuilderResult::Failed;
1095 Если (NodeNameToHandle.Contains(Node.Name))
1097   Вызывает UE_LOGF(LogMetaSound, Error, "Node with name '%ls' already exists. Failed to add variable get node to MetaSound graph", *Node.Name.ToString())
1099 Иначе
1101   Если (const FMetasoundFrontendNode* AccessorNode = Builder->GetBuilder().AddGraphVariableAccessorNode(Node.VariableName, FGuid::NewGuid()))
1103     Объявляет — FMetaSoundNodeHandle NodeHandle;
1104     Записывает в NodeHandle.NodeID значение AccessorNode->GetID()
1105     Вызывает NodeNameToHandle.Add(Node.Name, NodeHandle)
1106     Вызывает Builder->SetNodeLocation(NodeHandle, Node.Location + Offset, StepResult)
1110 Если (Result == EMetaSoundBuilderResult::Succeeded)
1112   Записывает в Result значение StepResult
1115 Возвращает *this
```

<a id="sym-680014"></a>

## Metasound::Engine::FDocumentConfigurator::Add

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 1118 · function

```
FDocumentConfigurator & Metasound::Engine::FDocumentConfigurator::Add(FDocumentConfigurator::FVariableGetDelayedNode Node)
```

Границы Ctags · строки 1118–1143

```
1120 Объявляет — EMetaSoundBuilderResult StepResult = EMetaSoundBuilderResult::Failed;
1122 Если (NodeNameToHandle.Contains(Node.Name))
1124   Вызывает UE_LOGF(LogMetaSound, Error, "Node with name '%ls' already exists. Failed to add variable get delayed node to MetaSound graph", *Node.Name.ToString())
1126 Иначе
1128   Если (const FMetasoundFrontendNode* AccessorNode = Builder->GetBuilder().AddGraphVariableDeferredAccessorNode(Node.VariableName, FGuid::NewGuid()))
1130     Объявляет — FMetaSoundNodeHandle NodeHandle;
1131     Записывает в NodeHandle.NodeID значение AccessorNode->GetID()
1132     Вызывает NodeNameToHandle.Add(Node.Name, NodeHandle)
1133     Вызывает Builder->SetNodeLocation(NodeHandle, Node.Location + Offset, StepResult)
1137 Если (Result == EMetaSoundBuilderResult::Succeeded)
1139   Записывает в Result значение StepResult
1142 Возвращает *this
```

<a id="sym-680015"></a>

## Metasound::Engine::FDocumentConfigurator::Add

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 1145 · function

```
FDocumentConfigurator & Metasound::Engine::FDocumentConfigurator::Add(FDocumentConfigurator::FNode Node)
```

Границы Ctags · строки 1145–1184

```
1147 Объявляет — EMetaSoundBuilderResult StepResult = EMetaSoundBuilderResult::Failed;
1149 Объявляет — FMetaSoundNodeHandle NodeHandle;
1150 Если (NodeNameToHandle.Contains(Node.Name))
1152   Вызывает UE_LOGF(LogMetaSound, Error, "Node with name '%ls' already exists. Failed to add node instance to MetaSound graph", *Node.Name.ToString())
1153   Записывает в Result значение EMetaSoundBuilderResult::Failed
1155 Иначе
1155   Если (Node.ClassName.IsValid())
1157     Если (const FMetasoundFrontendNode* NewNode = Builder->GetBuilder().AddNodeByClassName(Node.ClassName, 1, FGuid::NewGuid()))
1159       Записывает в NodeHandle.NodeID значение NewNode->GetID()
1160       Записывает в StepResult значение EMetaSoundBuilderResult::Succeeded
1163   Иначе
1163     Если (Node.AssetPath.IsValid())
1165       Объявляет — const FSoftObjectPath MetaSoundPath(Node.AssetPath);
1166       Если (TScriptInterface<IMetaSoundDocumentInterface> DocInterface = MetaSoundPath.TryLoad(); DocInterface.GetObject())
1168         Записывает в NodeHandle значение Builder->AddNode(DocInterface, StepResult)
1172 Если (StepResult == EMetaSoundBuilderResult::Succeeded)
1174   Вызывает NodeNameToHandle.Add(Node.Name, NodeHandle)
1175   Вызывает Builder->SetNodeLocation(NodeHandle, Node.Location + Offset, StepResult)
1178 Если (Result == EMetaSoundBuilderResult::Succeeded)
1180   Записывает в Result значение StepResult
1183 Возвращает *this
```

<a id="sym-680016"></a>

## Metasound::Engine::FDocumentConfigurator::Add

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 1186 · function

```
FDocumentConfigurator & Metasound::Engine::FDocumentConfigurator::Add(FDocumentConfigurator::FEdge Edge)
```

Границы Ctags · строки 1186–1220

```
1188 Объявляет — using namespace Frontend;
1190 Объявляет — EMetaSoundBuilderResult StepResult = EMetaSoundBuilderResult::Failed;
1192 Если (const FMetaSoundNodeHandle* OutputNodeHandle = NodeNameToHandle.Find(Edge.OutputNode))
1194   Если (const FMetaSoundNodeHandle* InputNodeHandle = NodeNameToHandle.Find(Edge.InputNode))
1196     Объявляет — TSet<FNamedEdge> Edges;
1197     Вызывает Edges.Add(FNamedEdge { OutputNodeHandle->NodeID, Edge.Output, InputNodeHandle->NodeID, Edge.Input })
1198     Записывает в StepResult значение Builder->GetBuilder().AddNamedEdges(Edges, nullptr, true) ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
1202   Иначе
1204     Вызывает UE_LOGF(LogMetaSound, Error, "Failed to find input node with name '%ls' to connect", *Edge.InputNode.ToString())
1205     Записывает в StepResult значение EMetaSoundBuilderResult::Failed
1208 Иначе
1210   Вызывает UE_LOGF(LogMetaSound, Error, "Failed to find output node with name '%ls' to connect", *Edge.OutputNode.ToString())
1211   Записывает в StepResult значение EMetaSoundBuilderResult::Failed
1214 Если (Result == EMetaSoundBuilderResult::Succeeded)
1216   Записывает в Result значение StepResult
1219 Возвращает *this
```

<a id="sym-680017"></a>

## Metasound::Engine::FDocumentConfigurator::Add

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 1222 · function

```
FDocumentConfigurator & Metasound::Engine::FDocumentConfigurator::Add(FDocumentConfigurator::FEdgeFromInput Edge)
```

Границы Ctags · строки 1222–1252

```
1224 Объявляет — EMetaSoundBuilderResult StepResult = EMetaSoundBuilderResult::Failed;
1226 Если (const FMetaSoundNodeHandle* DestNodeHandle = NodeNameToHandle.Find(Edge.Node))
1228   Объявляет — const FMetaSoundFrontendDocumentBuilder& ConstBuilder = Builder->GetConstBuilder();
1229   Если (const FMetasoundFrontendNode* GraphInputNode = ConstBuilder.FindGraphInputNode(Edge.GraphInput))
1231     Объявляет — using namespace Frontend;
1232     Объявляет — const FMetasoundFrontendVertex& OutputVertex = GraphInputNode->Interface.Outputs.Last();
1233     Объявляет — TSet<FNamedEdge> Edges;
1234     Вызывает Edges.Add(FNamedEdge { GraphInputNode->GetID(), OutputVertex.Name, DestNodeHandle->NodeID, Edge.NodeInput })
1235     Записывает в StepResult значение Builder->GetBuilder().AddNamedEdges(Edges, nullptr, true) ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
1240 Иначе
1242   Вызывает UE_LOGF(LogMetaSound, Error, "Failed to find node with name '%ls': Graph input to node input connection failed", *Edge.Node.ToString())
1243   Записывает в StepResult значение EMetaSoundBuilderResult::Failed
1246 Если (Result == EMetaSoundBuilderResult::Succeeded)
1248   Записывает в Result значение StepResult
1251 Возвращает *this
```

<a id="sym-680018"></a>

## Metasound::Engine::FDocumentConfigurator::Add

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 1254 · function

```
FDocumentConfigurator & Metasound::Engine::FDocumentConfigurator::Add(FDocumentConfigurator::FEdgeToOutput Edge)
```

Границы Ctags · строки 1254–1285

```
1256 Объявляет — using namespace Frontend;
1258 Объявляет — EMetaSoundBuilderResult StepResult = EMetaSoundBuilderResult::Failed;
1260 Если (const FMetaSoundNodeHandle* SourceNodeHandle = NodeNameToHandle.Find(Edge.Node))
1262   Объявляет — const FMetaSoundFrontendDocumentBuilder& ConstBuilder = Builder->GetConstBuilder();
1263   Если (const FMetasoundFrontendNode* GraphOutputNode = ConstBuilder.FindGraphOutputNode(Edge.GraphOutput))
1265     Объявляет — const FMetasoundFrontendVertex& InputVertex = GraphOutputNode->Interface.Inputs.Last();
1266     Объявляет — TSet<FNamedEdge> Edges;
1267     Вызывает Edges.Add(FNamedEdge { SourceNodeHandle->NodeID, Edge.NodeOutput, GraphOutputNode->GetID(), InputVertex.Name })
1268     Записывает в StepResult значение Builder->GetBuilder().AddNamedEdges(Edges, nullptr, true) ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
1273 Иначе
1275   Вызывает UE_LOGF(LogMetaSound, Error, "Failed to find node with name '%ls': Graph output to node input connection failed", *Edge.Node.ToString())
1276   Записывает в StepResult значение EMetaSoundBuilderResult::Failed
1279 Если (Result == EMetaSoundBuilderResult::Succeeded)
1281   Записывает в Result значение StepResult
1284 Возвращает *this
```

<a id="sym-680019"></a>

## Metasound::Engine::FDocumentConfigurator::AddInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 1287 · function

```
FDocumentConfigurator & Metasound::Engine::FDocumentConfigurator::AddInternal(TArray<FDocumentConfigurator::FInterface> Interfaces)
```

Границы Ctags · строки 1287–1302

```
1289 Объявляет — TArray<FMetasoundFrontendVersion> Versions;
1290 Вызывает Algo::Transform(Interfaces, Versions, [](const FInterface& Interface) { return Interface.Version; })
1291 Объявляет — const bool bSucceeded = Builder->GetBuilder().ModifyInterfaces(Frontend::FModifyInterfaceOptions( { }, // None removed { Versions } ));
1296 Если (!bSucceeded)
1298   Записывает в Result значение EMetaSoundBuilderResult::Failed
1301 Возвращает *this
```

<a id="sym-680020"></a>

## Metasound::Engine::FDocumentConfigurator::AddInternal::__anona22ebad71502

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 1290 · function

```
Metasound::Engine::FDocumentConfigurator::AddInternal::__anona22ebad71502(const FInterface& Interface)
```

Лямбда AST · строки 1290–1290

```
1290 Захват лямбды — []
1290 Возвращает Interface.Version
```

<a id="sym-680021"></a>

## Metasound::Engine::FDocumentConfigurator::GetBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 1304 · function

```
UMetaSoundBuilderBase & Metasound::Engine::FDocumentConfigurator::GetBuilder()
```

Границы Ctags · строки 1304–1307

```
1306 Возвращает *Builder.Get()
```

<a id="sym-680022"></a>

## Metasound::Engine::FDocumentConfigurator::Reflect

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 1310 · function

```
void Metasound::Engine::FDocumentConfigurator::Reflect(FMetasoundFrontendGraphLayer InLayer,FString & OutCode)
```

AST · строки 1310–1315

```
1312 Объявляет — using namespace ConfigCodeReflectorPrivate;
1313 Объявляет — FConfigReflector Reflector(MoveTemp(InLayer));
1314 Записывает в OutCode значение Reflector.Execute()
```

<a id="sym-680023"></a>

## Metasound::Engine::FDocumentConfigurator::ResetDocument

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 1318 · function

```
FDocumentConfigurator & Metasound::Engine::FDocumentConfigurator::ResetDocument()
```

Границы Ctags · строки 1318–1329

```
1320 Объявляет — using namespace Frontend;
1322 Объявляет — FMetaSoundFrontendDocumentBuilder& FrontendBuilder = Builder->GetBuilder();
1323 Объявляет — TSharedRef<FDocumentModifyDelegates> ModifyDelegates = MakeShared<FDocumentModifyDelegates>(FrontendBuilder.GetDocumentDelegates());
1324 Вызывает FrontendBuilder.ClearDocument(ModifyDelegates)
1326 Вызывает FrontendBuilder.SetIsGraphEditable(false)
1328 Возвращает *this
```

<a id="sym-680024"></a>

## Metasound::Engine::FDocumentConfigurator::SetBuildPage

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 1331 · function

```
FDocumentConfigurator & Metasound::Engine::FDocumentConfigurator::SetBuildPage(FName PageName)
```

Границы Ctags · строки 1331–1344

```
1333 Если (const FGuid* PageID = UMetaSoundSettings::GetPageID(PageName))
1335   Вызывает Builder->GetBuilder().SetBuildPageID(*PageID)
1337 Иначе
1339   Вызывает UE_LOGF(LogMetaSound, Error, "FDocumentConfigurator::SetBuildPage: Page '%ls' not found in MetaSound settings", *PageName.ToString())
1340   Записывает в Result значение EMetaSoundBuilderResult::Failed
1343 Возвращает *this
```

<a id="sym-680025"></a>

## Metasound::Engine::FDocumentConfigurator::Set

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 1346 · function

```
FDocumentConfigurator & Metasound::Engine::FDocumentConfigurator::Set(FDocumentConfigurator::FInputLocation Location)
```

Границы Ctags · строки 1346–1360

```
1348 Объявляет — EMetaSoundBuilderResult StepResult = EMetaSoundBuilderResult::Failed;
1349 Если (const FMetaSoundNodeHandle InputNode = Builder->FindGraphInputNode(Location.Name, StepResult); StepResult == EMetaSoundBuilderResult::Succeeded)
1351   Вызывает Builder->SetNodeLocation(InputNode, Location.Location + Offset, StepResult)
1354 Если (Result == EMetaSoundBuilderResult::Succeeded)
1356   Записывает в Result значение StepResult
1359 Возвращает *this
```

<a id="sym-680026"></a>

## Metasound::Engine::FDocumentConfigurator::Set

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 1362 · function

```
FDocumentConfigurator & Metasound::Engine::FDocumentConfigurator::Set(FDocumentConfigurator::FNodeInputDefault Input)
```

Границы Ctags · строки 1362–1380

```
1364 Объявляет — EMetaSoundBuilderResult StepResult = EMetaSoundBuilderResult::Failed;
1365 Если (const FMetaSoundNodeHandle* NodeHandle = NodeNameToHandle.Find(Input.Node))
1367   Объявляет — FMetaSoundBuilderNodeInputHandle InputHandle = Builder->FindNodeInputByName(*NodeHandle, Input.Input, StepResult);
1368   Если (StepResult == EMetaSoundBuilderResult::Succeeded)
1370     Вызывает Builder->SetNodeInputDefault(InputHandle, Input.Value, StepResult)
1374 Если (Result == EMetaSoundBuilderResult::Succeeded)
1376   Записывает в Result значение StepResult
1379 Возвращает *this
```

<a id="sym-680027"></a>

## Metasound::Engine::FDocumentConfigurator::Succeeded

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundDocumentConfigurator.cpp, строка 1382 · function

```
bool Metasound::Engine::FDocumentConfigurator::Succeeded() const
```

Результат определяет оператор == для левого операнда Result и правого операнда EMetaSoundBuilderResult::Succeeded.

AST · строки 1382–1385

```
1384 Возвращает Result == EMetaSoundBuilderResult::Succeeded
```

<a id="sym-680028"></a>

## Metasound::Engine::RandomizerPrivate::CreateWaveInput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundRandomizerTemplate.cpp, строка 29 · function

```
const FMetasoundFrontendNode * Metasound::Engine::RandomizerPrivate::CreateWaveInput(FMetaSoundFrontendDocumentBuilder & OutBuilder,const TArray<TObjectPtr<USoundWave>> & InSounds)
```

AST · строки 29–52

```
31 Объявляет — using namespace Frontend;
33 Объявляет — const FMetasoundFrontendDocument& Doc = OutBuilder.GetConstDocumentChecked();
35 Объявляет — FMetasoundFrontendClassInput WaveInput;
36 Записывает в WaveInput.Name значение "Sounds"
37 Записывает в WaveInput.TypeName значение GetMetasoundDataTypeName<TArray<FWaveAsset>>()
38 Записывает в WaveInput.NodeID значение FDocumentIDGenerator::Get().CreateNodeID(Doc)
39 Записывает в WaveInput.VertexID значение FDocumentIDGenerator::Get().CreateVertexID(Doc)
40 Записывает в WaveInput.AccessType значение EMetasoundFrontendVertexAccessType::Value
42 Объявляет — TArray<UObject*> SoundObjects;
43 Вызывает Algo::TransformIf(InSounds, SoundObjects, [](const TObjectPtr<USoundWave> Sound) { return Sound != nullptr; }, [](const TObjectPtr<USoundWave> Sound) { return Sound.Get(); })
47 Объявляет — FMetasoundFrontendLiteral DefaultValue;
48 Вызывает DefaultValue.Set(MoveTemp(SoundObjects))
49 Вызывает WaveInput.InitDefault(MoveTemp(DefaultValue))
51 Возвращает OutBuilder.AddGraphInput(MoveTemp(WaveInput))
```

<a id="sym-680029"></a>

## Metasound::Engine::RandomizerPrivate::CreateWaveInput::__anon76a3055c0102

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundRandomizerTemplate.cpp, строка 44 · function

```
Metasound::Engine::RandomizerPrivate::CreateWaveInput::__anon76a3055c0102(const TObjectPtr<USoundWave> Sound)
```

Лямбда AST · строки 44–44

```
44 Захват лямбды — []
44 Возвращает Sound != nullptr
```

<a id="sym-680030"></a>

## Metasound::Engine::RandomizerPrivate::CreateWaveInput::__anon76a3055c0202

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundRandomizerTemplate.cpp, строка 45 · function

```
Metasound::Engine::RandomizerPrivate::CreateWaveInput::__anon76a3055c0202(const TObjectPtr<USoundWave> Sound)
```

Лямбда AST · строки 45–45

```
45 Захват лямбды — []
45 Возвращает Sound.Get()
```

<a id="sym-680031"></a>

## Metasound::Engine::RandomizerPrivate::GetMaxChannels

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundRandomizerTemplate.cpp, строка 54 · function

```
int32 Metasound::Engine::RandomizerPrivate::GetMaxChannels(const TArray<TObjectPtr<USoundWave>> & InSounds)
```

AST · строки 54–72

```
56 Объявляет — auto GetNumChannels = [](const TObjectPtr<USoundWave>& Sound) { if (const USoundWave* SoundPtr = Sound.Get()) { return SoundPtr->NumChannels; } return 0; };
66 Если (const TObjectPtr<USoundWave>* MaxElement = Algo::MaxElementBy(InSounds, GetNumChannels))
68   Возвращает GetNumChannels(*MaxElement)
71 Возвращает 0
```

<a id="sym-680032"></a>

## Metasound::Engine::RandomizerPrivate::GetMaxChannels::__anon76a3055c0302

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundRandomizerTemplate.cpp, строка 57 · function

```
Metasound::Engine::RandomizerPrivate::GetMaxChannels::__anon76a3055c0302(const TObjectPtr<USoundWave>& Sound)
```

Лямбда AST · строки 57–64

```
56 Захват лямбды — []
58 Если (const USoundWave* SoundPtr = Sound.Get())
60   Возвращает SoundPtr->NumChannels
63 Возвращает 0
```

<a id="sym-680033"></a>

## Metasound::Engine::RandomizerPrivate::GetPlayerClassName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundRandomizerTemplate.cpp, строка 74 · function

```
FMetasoundFrontendClassName Metasound::Engine::RandomizerPrivate::GetPlayerClassName(int32 NumChannels)
```

AST · строки 74–103

```
76 Объявляет — FMetasoundFrontendClassName ClassName(EngineNodes::Namespace, "Wave Player");
77 Если (NumChannels == 2)
79   Записывает в ClassName.Variant значение EngineNodes::StereoVariant
81 Иначе
81   Если (NumChannels == 4)
83     Записывает в ClassName.Variant значение EngineNodes::QuadVariant
85   Иначе
85     Если (NumChannels == 6)
87       Записывает в ClassName.Variant значение EngineNodes::FiveDotOneVariant
89     Иначе
89       Если (NumChannels == 8)
91         Записывает в ClassName.Variant значение EngineNodes::SevenDotOneVariant
93       Иначе
95         Записывает в ClassName.Variant значение EngineNodes::MonoVariant
97         Если (NumChannels != 1)
99           Вызывает UE_LOGF(LogMetaSound, Warning, "SoundWave format with %i NumChannels not recognized: using Mono MetaSound WavePlayer", NumChannels)
102 Возвращает ClassName
```

<a id="sym-680034"></a>

## Metasound::Engine::RandomizerPrivate::GetOutputVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundRandomizerTemplate.cpp, строка 105 · function

```
FMetasoundFrontendVersion Metasound::Engine::RandomizerPrivate::GetOutputVersion(int32 NumChannels)
```

AST · строки 105–128

```
107 Если (NumChannels == 2)
109   Возвращает OutputFormatStereoInterface::GetVersion()
112 Если (NumChannels == 4)
114   Возвращает OutputFormatQuadInterface::GetVersion()
117 Если (NumChannels == 6)
119   Возвращает OutputFormatFiveDotOneInterface::GetVersion()
122 Если (NumChannels == 8)
124   Возвращает OutputFormatSevenDotOneInterface::GetVersion()
127 Возвращает OutputFormatMonoInterface::GetVersion()
```

<a id="sym-680035"></a>

## Metasound::Engine::RandomizerPrivate::GetAudioOutputEdges

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundRandomizerTemplate.cpp, строка 130 · function

```
TArray<FDocumentConfigurator::FEdgeToOutput> Metasound::Engine::RandomizerPrivate::GetAudioOutputEdges(int32 NumChannels)
```

AST · строки 130–191

```
132 Операция — using FDC = FDocumentConfigurator;
134 Если (NumChannels == 2)
136   Возвращает { FDC::FEdgeToOutput { .Node = "WavePlayer", .NodeOutput = "Out Left", .GraphOutput = OutputFormatStereoInterface::Outputs::LeftOut }, FDC::FEdgeToOutput { .Node = "WavePlayer", .NodeOutput = "Out Right", .GraphOutput = OutputFormatStereoInterface::Outputs::RightOut } }
143 Если (NumChannels == 4)
145   Возвращает { FDC::FEdgeToOutput { .Node = "WavePlayer", .NodeOutput = "Out Front Left", .GraphOutput = OutputFormatQuadInterface::Outputs::FrontLeftOut }, FDC::FEdgeToOutput { .Node = "WavePlayer", .NodeOutput = "Out Front Right", .GraphOutput = OutputFormatQuadInterface::Outputs::FrontRightOut }, FDC::FEdgeToOutput { .Node = "WavePlayer", .NodeOutput = "Out Side Left", .GraphOutput = OutputFormatQuadInterface::Outputs::SideLeftOut }, FDC::FEdgeToOutput { .Node = "WavePlayer", .NodeOutput = "Out Side Right", .GraphOutput = OutputFormatQuadInterface::Outputs::SideRightOut } }
154 Если (NumChannels == 6)
156   Возвращает { FDC::FEdgeToOutput { .Node = "WavePlayer", .NodeOutput = "Out Front Left", .GraphOutput = OutputFormatFiveDotOneInterface::Outputs::FrontLeftOut }, FDC::FEdgeToOutput { .Node = "WavePlayer", .NodeOutput = "Out Front Right", .GraphOutput = OutputFormatFiveDotOneInterface::Outputs::FrontRightOut }, FDC::FEdgeToOutput { .Node = "WavePlayer", .NodeOutput = "Out Front Center", .GraphOutput = OutputFormatFiveDotOneInterface::Outputs::FrontCenterOut }, FDC::FEdgeToOutput { .Node = "WavePlayer", .NodeOutput = "Out Low Frequency", .GraphOutput = OutputFormatFiveDotOneInterface::Outputs::LowFrequencyOut }, FDC::FEdgeToOutput { .Node = "WavePlayer", .NodeOutput = "Out Side Left", .GraphOutput = OutputFormatFiveDotOneInterface::Outputs::SideLeftOut }, FDC::FEdgeToOutput { .Node = "WavePlayer", .NodeOutput = "Out Side Right", .GraphOutput = OutputFormatFiveDotOneInterface::Outputs::SideRightOut } }
167 Если (NumChannels == 8)
169   Возвращает { FDC::FEdgeToOutput { .Node = "WavePlayer", .NodeOutput = "Out Front Left", .GraphOutput = OutputFormatSevenDotOneInterface::Outputs::FrontLeftOut }, FDC::FEdgeToOutput { .Node = "WavePlayer", .NodeOutput = "Out Front Right", .GraphOutput = OutputFormatSevenDotOneInterface::Outputs::FrontRightOut }, FDC::FEdgeToOutput { .Node = "WavePlayer", .NodeOutput = "Out Front Center", .GraphOutput = OutputFormatSevenDotOneInterface::Outputs::FrontCenterOut }, FDC::FEdgeToOutput { .Node = "WavePlayer", .NodeOutput = "Out Low Frequency", .GraphOutput = OutputFormatSevenDotOneInterface::Outputs::LowFrequencyOut }, FDC::FEdgeToOutput { .Node = "WavePlayer", .NodeOutput = "Out Side Left", .GraphOutput = OutputFormatSevenDotOneInterface::Outputs::SideLeftOut }, FDC::FEdgeToOutput { .Node = "WavePlayer", .NodeOutput = "Out Side Right", .GraphOutput = OutputFormatSevenDotOneInterface::Outputs::SideRightOut }, FDC::FEdgeToOutput { .Node = "WavePlayer", .NodeOutput = "Out Back Left", .GraphOutput = OutputFormatSevenDotOneInterface::Outputs::BackLeftOut }, FDC::FEdgeToOutput { .Node = "WavePlayer", .NodeOutput = "Out Back Right", .GraphOutput = OutputFormatSevenDotOneInterface::Outputs::BackRightOut } }
182 Если (NumChannels != 1)
184   Вызывает UE_LOGF(LogMetaSound, Warning, "SoundWave format with %i NumChannels not recognized: Connecting only first channel as mono.", NumChannels)
187 Возвращает { FDC::FEdgeToOutput { .Node = "WavePlayer", .NodeOutput = "Out Mono", .GraphOutput = OutputFormatMonoInterface::Outputs::MonoOut } }
```

<a id="sym-680036"></a>

## FMetaSoundRandomizerTemplate::ConfigureDocument

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundRandomizerTemplate.cpp, строка 196 · function

```
bool FMetaSoundRandomizerTemplate::ConfigureDocument(FMetaSoundFrontendDocumentBuilder & OutBuilder)
```

AST · строки 196–278

```
198 Объявляет — using namespace Metasound;
199 Объявляет — using namespace Metasound::Engine;
200 Объявляет — using namespace Metasound::Frontend;
202 Операция — using FDC = FDocumentConfigurator;
206 Объявляет — const int32 MaxNumChannels = RandomizerPrivate::GetMaxChannels(Sounds);
208 Объявляет — FDC Configurator(FDC::FArgs { .Builder = &OutBuilder });
211 Вызывает Configurator.Add<FDC::FInterface>( { { .Version = SourceInterface::GetVersion() }, { .Version = RandomizerPrivate::GetOutputVersion(MaxNumChannels) } })
217 Если (bIsOneShot)
219   Вызывает Configurator.Add(FDC::FInterface { .Version = SourceOneShotInterface::GetVersion() })
222 Если (MaxNumChannels <= 0)
224   Возвращает true
227 Объявляет — const FName WaveArrayTypeName = GetMetasoundDataTypeName<TArray<FWaveAsset>>();
228 Объявляет — const FMetasoundFrontendClassName PlayerClassName = RandomizerPrivate::GetPlayerClassName(MaxNumChannels);
229 Объявляет — const FMetasoundFrontendClassName RandomClassName = FMetasoundFrontendClassName("Array", "Random Get", WaveArrayTypeName);
231 Вызывает Configurator // Add Non-Interface Graph Inputs .Add(FDC::FInput { .Name = "Sounds", .DataType = WaveArrayTypeName, .DefaultValue = MakeFrontendLiteral<USoundWave>(Sounds), .Location = FVector2D(-500, 250) }) // Set Interface Graph Input locations .Set(FDC::FInputLocation { .Name = "UE.Source.OnPlay", .Location = FVector2D(-500, 0)}) // Add Nodes .Add<FDC::FNode>( { { .Name = "Pitch", .ClassName = FMetasoundFrontendClassName("UE", "RandomFloat"), .Location = FVector2D(250, 400) }, { .Name = "RandomWave", .ClassName = RandomClassName, .Location = FVector2D(0, 0) }, { .Name = "WavePlayer", .ClassName = PlayerClassName, .Location = FVector2D(500, 0) } }) .Set(FDC::FNodeInputDefault { .Node = "Pitch", .Input = "Min", .Value = MakeFrontendLiteral(FMath::Min(Pitch.X, Pitch.Y)) }) .Set(FDC::FNodeInputDefault { .Node = "Pitch", .Input = "Max", .Value = MakeFrontendLiteral(FMath::Max(Pitch.X, Pitch.Y)) }) // Connect Graph Inputs to Nodes .Add<FDC::FEdgeFromInput>( { { .GraphInput = "Sounds", .Node = "RandomWave", .NodeInput = "In Array" }, { .GraphInput = "UE.Source.OnPlay", .Node = "RandomWave", .NodeInput = "Next" } }) // Connect Nodes Together .Add<FDC::FEdge>( { { .OutputNode = "RandomWave", .Output = "On Next", .InputNode = "WavePlayer", .Input = "Play" }, { .OutputNode = "RandomWave", .Output = "Value", .InputNode = "WavePlayer", .Input = "Wave Asset" }, { .OutputNode = "Pitch", .Output = "Value", .InputNode = "WavePlayer", .Input = "Pitch Shift" }, }) // Connect Nodes to Graph Outputs .Add<FDC::FEdgeToOutput>(RandomizerPrivate::GetAudioOutputEdges(MaxNumChannels))
268 Если (bIsOneShot)
270   Вызывает Configurator.Add(FDC::FEdgeToOutput { .Node = "WavePlayer", .NodeOutput = "On Finished", .GraphOutput = SourceOneShotInterface::Outputs::OnFinished })
272 Иначе
274   Вызывает Configurator.Set(FDC::FNodeInputDefault { .Node = "WavePlayer", .Input = "Loop", .Value = MakeFrontendLiteral(true) })
277 Возвращает Configurator.Succeeded()
```

<a id="sym-680037"></a>

## FMetaSoundRandomizerTemplate::GetEditorOptions

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundRandomizerTemplate.cpp, строка 282 · function

```
const FMetaSoundFrontendDocumentTemplate::FEditorOptions & FMetaSoundRandomizerTemplate::GetEditorOptions() const
```

Границы Ctags · строки 282–290

```
284 Объявляет — static const FEditorOptions RandomizerOptions { .AssetActionClasses = { USoundWave::StaticClass() }, .bTemplatePropertiesVisible = true };
289 Возвращает RandomizerOptions
```

<a id="sym-680038"></a>

## FMetaSoundRandomizerTemplate::OnAssetInitialized

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundRandomizerTemplate.cpp, строка 292 · function

```
void FMetaSoundRandomizerTemplate::OnAssetInitialized(TArray<UObject * > SelectedObjects,FMetaSoundFrontendDocumentBuilder & OutBuilder)
```

AST · строки 292–298

```
294 Вызывает Sounds.Reset()
295 Вызывает Algo::TransformIf(SelectedObjects, Sounds, [](const UObject* Object) { return Object->GetClass() == USoundWave::StaticClass(); }, // Has to match type exactly so procedural sounds, SourceBuses, MetaSounds, etc. aren't used [](UObject* Object) { return TObjectPtr<USoundWave>(CastChecked<USoundWave>(Object)); })
```

<a id="sym-680039"></a>

## FMetaSoundRandomizerTemplate::OnAssetInitialized::__anon76a3055c0402

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundRandomizerTemplate.cpp, строка 296 · function

```
FMetaSoundRandomizerTemplate::OnAssetInitialized::__anon76a3055c0402(const UObject* Object)
```

Лямбда AST · строки 296–296

```
296 Захват лямбды — []
296 Возвращает Object->GetClass() == USoundWave::StaticClass()
```

<a id="sym-680040"></a>

## FMetaSoundRandomizerTemplate::OnAssetInitialized::__anon76a3055c0502

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundRandomizerTemplate.cpp, строка 297 · function

```
FMetaSoundRandomizerTemplate::OnAssetInitialized::__anon76a3055c0502(UObject* Object)
```

Лямбда AST · строки 297–297

```
297 Захват лямбды — []
297 Возвращает TObjectPtr<USoundWave>(CastChecked<USoundWave>(Object))
```

<a id="sym-680041"></a>

## FMetaSoundRandomizerTemplate::OnPropertyChanged

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundRandomizerTemplate.cpp, строка 300 · function

```
void FMetaSoundRandomizerTemplate::OnPropertyChanged(const FPropertyChangedEvent & InEvent,FMetaSoundFrontendDocumentBuilder & OutBuilder)
```

AST · строки 300–308

```
302 Если (InEvent.Property && InEvent.Property->GetName() == GET_MEMBER_NAME_CHECKED(FMetaSoundRandomizerTemplate, Sounds))
304   Вызывает RemoveInvalidSounds(OutBuilder, false /* bRemoveNullEntries */, Sounds)
307 Вызывает Super::OnPropertyChanged(InEvent, OutBuilder)
```

<a id="sym-680042"></a>

## FMetaSoundRandomizerTemplate::RemoveInvalidSounds

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundRandomizerTemplate.cpp, строка 310 · function

```
bool FMetaSoundRandomizerTemplate::RemoveInvalidSounds(const FMetaSoundFrontendDocumentBuilder & ParentBuilder,bool bRemoveNullEntries,TArray<TObjectPtr<USoundWave>> & OutSounds)
```

AST · строки 310–321

```
312 Возвращает OutSounds.RemoveAll([&bRemoveNullEntries](const TObjectPtr<USoundWave>& Wave) { if (bRemoveNullEntries && Wave == nullptr) { return true; } return Wave && Wave->GetClass() != USoundWave::StaticClass(); }) > 0
```

<a id="sym-680043"></a>

## FMetaSoundRandomizerTemplate::RemoveInvalidSounds::__anon76a3055c0602

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/DocumentTemplates/MetasoundRandomizerTemplate.cpp, строка 313 · function

```
FMetaSoundRandomizerTemplate::RemoveInvalidSounds::__anon76a3055c0602(const TObjectPtr<USoundWave>& Wave)
```

Лямбда AST · строки 313–320

```
312 Захват лямбды — [&bRemoveNullEntries]
314 Если (bRemoveNullEntries && Wave == nullptr)
316   Возвращает true
319 Возвращает Wave && Wave->GetClass() != USoundWave::StaticClass()
```

<a id="sym-680044"></a>

## Metasound::Engine::DeprecatedInterfacesPrivate::GetDeprecatedClassOptions

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.cpp, строка 25 · function

```
const TArray<FMetasoundFrontendInterfaceUClassOptions> & Metasound::Engine::DeprecatedInterfacesPrivate::GetDeprecatedClassOptions()
```

Границы Ctags · строки 25–37

```
27 Объявляет — auto GetOptions = []() { constexpr bool bIsModifiable = false; TArray<FMetasoundFrontendInterfaceUClassOptions> Options; Options.Add(FMetasoundFrontendInterfaceUClassOptions(UMetaSoundPatch::StaticClass()->GetClassPathName(), bIsModifiable)); Options.Add(FMetasoundFrontendInterfaceUClassOptions(UMetaSoundSource::StaticClass()->GetClassPathName(), bIsModifiable)); return Options; };
35 Объявляет — static const TArray<FMetasoundFrontendInterfaceUClassOptions> Options = GetOptions();
36 Возвращает Options
```

<a id="sym-680045"></a>

## Metasound::Engine::DeprecatedInterfacesPrivate::GetDeprecatedClassOptions::__anon560241900102

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.cpp, строка 28 · function

```
Metasound::Engine::DeprecatedInterfacesPrivate::GetDeprecatedClassOptions::__anon560241900102()
```

Лямбда AST · строки 28–34

```
27 Захват лямбды — []
29 Объявляет — constexpr bool bIsModifiable = false;
30 Объявляет — TArray<FMetasoundFrontendInterfaceUClassOptions> Options;
31 Вызывает Options.Add(FMetasoundFrontendInterfaceUClassOptions(UMetaSoundPatch::StaticClass()->GetClassPathName(), bIsModifiable))
32 Вызывает Options.Add(FMetasoundFrontendInterfaceUClassOptions(UMetaSoundSource::StaticClass()->GetClassPathName(), bIsModifiable))
33 Возвращает Options
```

<a id="sym-680046"></a>

## Metasound::Engine::DeprecatedInterfacesPrivate::__anon560241900202

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.cpp, строка 40 · function

```
Metasound::Engine::DeprecatedInterfacesPrivate::__anon560241900202(FName InNameA, FName InNameB)
```

Лямбда AST · строки 40–49

```
39 Захват лямбды — []
41 Объявляет — FName ParamA;
42 Объявляет — FName ParamB;
43 Объявляет — FName Namespace;
44 Вызывает Audio::FParameterPath::SplitName(InNameA, Namespace, ParamA)
45 Вызывает Audio::FParameterPath::SplitName(InNameB, Namespace, ParamB)
47 Объявляет — auto GetStringNoWhitespace = [](FName InName) { return InName.ToString().Replace(TEXT(" "), TEXT("")); };
48 Возвращает GetStringNoWhitespace(ParamA) == GetStringNoWhitespace(ParamB)
```

<a id="sym-680047"></a>

## Metasound::Engine::DeprecatedInterfacesPrivate::__anon560241900202::__anon560241900302

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.cpp, строка 47 · function

```
Metasound::Engine::DeprecatedInterfacesPrivate::__anon560241900202::__anon560241900302(FName InName)
```

Лямбда AST · строки 47–47

```
47 Захват лямбды — []
47 Возвращает InName.ToString().Replace(TEXT(" "), TEXT(""))
```

<a id="sym-680048"></a>

## Metasound::Engine::DeprecatedInterfacesPrivate::GetOnPlayInputName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.cpp, строка 51 · function

```
const FVertexName & Metasound::Engine::DeprecatedInterfacesPrivate::GetOnPlayInputName()
```

Границы Ctags · строки 51–55

```
53 Объявляет — static const FVertexName OnPlayInputName = "On Play";
54 Возвращает OnPlayInputName
```

<a id="sym-680049"></a>

## Metasound::Engine::DeprecatedInterfacesPrivate::GetIsFinishedOutputName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.cpp, строка 57 · function

```
const FVertexName & Metasound::Engine::DeprecatedInterfacesPrivate::GetIsFinishedOutputName()
```

Границы Ctags · строки 57–61

```
59 Объявляет — static const FVertexName OnFinishedOutputName = "On Finished";
60 Возвращает OnFinishedOutputName
```

<a id="sym-680050"></a>

## Metasound::Engine::DeprecatedInterfacesPrivate::GetAudioDeviceIDVariableName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.cpp, строка 63 · function

```
const FVertexName & Metasound::Engine::DeprecatedInterfacesPrivate::GetAudioDeviceIDVariableName()
```

Границы Ctags · строки 63–67

```
65 Объявляет — static const FVertexName AudioDeviceIDVarName = "AudioDeviceID";
66 Возвращает AudioDeviceIDVarName
```

<a id="sym-680051"></a>

## Metasound::Engine::DeprecatedInterfacesPrivate::GetGraphName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.cpp, строка 69 · function

```
const FVertexName & Metasound::Engine::DeprecatedInterfacesPrivate::GetGraphName()
```

Границы Ctags · строки 69–73

```
71 Объявляет — static const FVertexName SoundGraphName = "GraphName";
72 Возвращает SoundGraphName
```

<a id="sym-680052"></a>

## Metasound::Engine::MetasoundV1_0::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.cpp, строка 79 · function

```
const FMetasoundFrontendVersion & Metasound::Engine::MetasoundV1_0::GetVersion()
```

Границы Ctags · строки 79–83

```
81 Объявляет — static const FMetasoundFrontendVersion Version { "MetaSound", FMetasoundFrontendVersionNumber {1, 0} };
82 Возвращает Version
```

<a id="sym-680053"></a>

## Metasound::Engine::MetasoundV1_0::GetInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.cpp, строка 85 · function

```
FMetasoundFrontendInterface Metasound::Engine::MetasoundV1_0::GetInterface()
```

AST · строки 85–91

```
87 Объявляет — FMetasoundFrontendInterface Interface;
88 Записывает в Interface.Metadata.Version значение GetVersion()
89 Записывает в Interface.Metadata.UClassOptions значение DeprecatedInterfacesPrivate::GetDeprecatedClassOptions()
90 Возвращает Interface
```

<a id="sym-680054"></a>

## Metasound::Engine::MetasoundOutputFormatMonoV1_0::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.cpp, строка 96 · function

```
const FMetasoundFrontendVersion & Metasound::Engine::MetasoundOutputFormatMonoV1_0::GetVersion()
```

Границы Ctags · строки 96–100

```
98 Объявляет — static const FMetasoundFrontendVersion Version { "MonoSource", FMetasoundFrontendVersionNumber {1, 0} };
99 Возвращает Version
```

<a id="sym-680055"></a>

## Metasound::Engine::MetasoundOutputFormatMonoV1_0::GetAudioOutputName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.cpp, строка 102 · function

```
const FVertexName & Metasound::Engine::MetasoundOutputFormatMonoV1_0::GetAudioOutputName()
```

Границы Ctags · строки 102–106

```
104 Объявляет — static const FVertexName AudioOutputName = "Generated Audio";
105 Возвращает AudioOutputName
```

<a id="sym-680056"></a>

## Metasound::Engine::MetasoundOutputFormatMonoV1_0::GetInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.cpp, строка 108 · function

```
FMetasoundFrontendInterface Metasound::Engine::MetasoundOutputFormatMonoV1_0::GetInterface()
```

AST · строки 108–159

```
110 Объявляет — FMetasoundFrontendInterface Interface;
111 Записывает в Interface.Metadata.Version значение GetVersion()
112 Записывает в Interface.Metadata.UClassOptions значение DeprecatedInterfacesPrivate::GetDeprecatedClassOptions()
115 Объявляет — FMetasoundFrontendClassVertex OnPlayTrigger;
116 Записывает в OnPlayTrigger.Name значение DeprecatedInterfacesPrivate::GetOnPlayInputName()
117 Записывает в OnPlayTrigger.TypeName значение GetMetasoundDataTypeName<FTrigger>()
118 Записывает в OnPlayTrigger.VertexID значение FGuid::NewGuid()
120 Ветка препроцессора — #if WITH_EDITOR
121   Вызывает OnPlayTrigger.Metadata.SetDisplayName(LOCTEXT("OnPlay", "On Play"))
122   Вызывает OnPlayTrigger.Metadata.SetDescription(LOCTEXT("OnPlayTriggerToolTip", "Trigger executed when this source is played."))
125 Вызывает Interface.Inputs.Add(OnPlayTrigger)
128 Объявляет — FMetasoundFrontendClassVertex OnFinished;
129 Записывает в OnFinished.Name значение DeprecatedInterfacesPrivate::GetIsFinishedOutputName()
130 Записывает в OnFinished.TypeName значение GetMetasoundDataTypeName<FTrigger>()
131 Записывает в OnFinished.VertexID значение FGuid::NewGuid()
133 Ветка препроцессора — #if WITH_EDITOR
134   Вызывает OnFinished.Metadata.SetDisplayName(LOCTEXT("OnFinished", "On Finished"))
135   Вызывает OnFinished.Metadata.SetDescription(LOCTEXT("OnFinishedToolTip", "Trigger executed to initiate stopping the source."))
138 Вызывает Interface.Outputs.Add(OnFinished)
140 Объявляет — FMetasoundFrontendClassVertex GeneratedAudio;
141 Записывает в GeneratedAudio.Name значение GetAudioOutputName()
142 Записывает в GeneratedAudio.TypeName значение GetMetasoundDataTypeName<FMonoAudioFormat>()
143 Записывает в GeneratedAudio.VertexID значение FGuid::NewGuid()
145 Ветка препроцессора — #if WITH_EDITOR
146   Вызывает GeneratedAudio.Metadata.SetDisplayName(LOCTEXT("GeneratedMono", "Audio"))
147   Вызывает GeneratedAudio.Metadata.SetDescription(LOCTEXT("GeneratedAudioToolTip", "The resulting output audio from this source."))
150 Вызывает Interface.Outputs.Add(GeneratedAudio)
153 Объявляет — FMetasoundFrontendClassEnvironmentVariable AudioDeviceID;
154 Записывает в AudioDeviceID.Name значение DeprecatedInterfacesPrivate::GetAudioDeviceIDVariableName()
156 Вызывает Interface.Environment.Add(AudioDeviceID)
158 Возвращает Interface
```

<a id="sym-680057"></a>

## Metasound::Engine::MetasoundOutputFormatStereoV1_0::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.cpp, строка 164 · function

```
const FMetasoundFrontendVersion & Metasound::Engine::MetasoundOutputFormatStereoV1_0::GetVersion()
```

Границы Ctags · строки 164–168

```
166 Объявляет — static const FMetasoundFrontendVersion Version { "StereoSource", FMetasoundFrontendVersionNumber { 1, 0 } };
167 Возвращает Version
```

<a id="sym-680058"></a>

## Metasound::Engine::MetasoundOutputFormatStereoV1_0::GetAudioOutputName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.cpp, строка 170 · function

```
const FVertexName & Metasound::Engine::MetasoundOutputFormatStereoV1_0::GetAudioOutputName()
```

Границы Ctags · строки 170–174

```
172 Объявляет — static const FVertexName AudioOutputName = "Generated Audio";
173 Возвращает AudioOutputName
```

<a id="sym-680059"></a>

## Metasound::Engine::MetasoundOutputFormatStereoV1_0::GetInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.cpp, строка 176 · function

```
FMetasoundFrontendInterface Metasound::Engine::MetasoundOutputFormatStereoV1_0::GetInterface()
```

AST · строки 176–227

```
178 Объявляет — FMetasoundFrontendInterface Interface;
179 Записывает в Interface.Metadata.Version значение GetVersion()
180 Записывает в Interface.Metadata.UClassOptions значение DeprecatedInterfacesPrivate::GetDeprecatedClassOptions()
183 Объявляет — FMetasoundFrontendClassVertex OnPlayTrigger;
184 Записывает в OnPlayTrigger.Name значение DeprecatedInterfacesPrivate::GetOnPlayInputName()
185 Записывает в OnPlayTrigger.TypeName значение GetMetasoundDataTypeName<FTrigger>()
186 Записывает в OnPlayTrigger.VertexID значение FGuid::NewGuid()
188 Ветка препроцессора — #if WITH_EDITOR
189   Вызывает OnPlayTrigger.Metadata.SetDisplayName(LOCTEXT("OnPlay", "On Play"))
190   Вызывает OnPlayTrigger.Metadata.SetDescription(LOCTEXT("OnPlayTriggerToolTip", "Trigger executed when this source is played."))
193 Вызывает Interface.Inputs.Add(OnPlayTrigger)
196 Объявляет — FMetasoundFrontendClassVertex OnFinished;
197 Записывает в OnFinished.Name значение DeprecatedInterfacesPrivate::GetIsFinishedOutputName()
198 Записывает в OnFinished.TypeName значение GetMetasoundDataTypeName<FTrigger>()
199 Записывает в OnFinished.VertexID значение FGuid::NewGuid()
201 Ветка препроцессора — #if WITH_EDITOR
202   Вызывает OnFinished.Metadata.SetDisplayName(LOCTEXT("OnFinished", "On Finished"))
203   Вызывает OnFinished.Metadata.SetDescription(LOCTEXT("OnFinishedToolTip", "Trigger executed to initiate stopping the source."))
206 Вызывает Interface.Outputs.Add(OnFinished)
208 Объявляет — FMetasoundFrontendClassVertex GeneratedAudio;
209 Записывает в GeneratedAudio.Name значение GetAudioOutputName()
210 Записывает в GeneratedAudio.TypeName значение GetMetasoundDataTypeName<FStereoAudioFormat>()
211 Записывает в GeneratedAudio.VertexID значение FGuid::NewGuid()
213 Ветка препроцессора — #if WITH_EDITOR
214   Вызывает GeneratedAudio.Metadata.SetDisplayName(LOCTEXT("GeneratedStereo", "Audio"))
215   Вызывает GeneratedAudio.Metadata.SetDescription(LOCTEXT("GeneratedAudioToolTip", "The resulting output audio from this source."))
218 Вызывает Interface.Outputs.Add(GeneratedAudio)
221 Объявляет — FMetasoundFrontendClassEnvironmentVariable AudioDeviceID;
222 Записывает в AudioDeviceID.Name значение DeprecatedInterfacesPrivate::GetAudioDeviceIDVariableName()
224 Вызывает Interface.Environment.Add(AudioDeviceID)
226 Возвращает Interface
```

<a id="sym-680060"></a>

## Metasound::Engine::MetasoundOutputFormatMonoV1_1::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.cpp, строка 232 · function

```
const FMetasoundFrontendVersion & Metasound::Engine::MetasoundOutputFormatMonoV1_1::GetVersion()
```

Границы Ctags · строки 232–236

```
234 Объявляет — static const FMetasoundFrontendVersion Version { "MonoSource", FMetasoundFrontendVersionNumber { 1, 1} };
235 Возвращает Version
```

<a id="sym-680061"></a>

## Metasound::Engine::MetasoundOutputFormatMonoV1_1::GetAudioOutputName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.cpp, строка 238 · function

```
const FVertexName & Metasound::Engine::MetasoundOutputFormatMonoV1_1::GetAudioOutputName()
```

Границы Ctags · строки 238–242

```
240 Объявляет — static const FVertexName AudioOutputName = "Audio:0";
241 Возвращает AudioOutputName
```

<a id="sym-680062"></a>

## Metasound::Engine::MetasoundOutputFormatMonoV1_1::GetClassAudioOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.cpp, строка 244 · function

```
FMetasoundFrontendClassVertex Metasound::Engine::MetasoundOutputFormatMonoV1_1::GetClassAudioOutput()
```

AST · строки 244–257

```
246 Объявляет — FMetasoundFrontendClassVertex GeneratedAudio;
247 Записывает в GeneratedAudio.Name значение GetAudioOutputName()
248 Записывает в GeneratedAudio.TypeName значение GetMetasoundDataTypeName<FAudioBuffer>()
249 Записывает в GeneratedAudio.VertexID значение FGuid::NewGuid()
251 Ветка препроцессора — #if WITH_EDITOR
252   Вызывает GeneratedAudio.Metadata.SetDisplayName(LOCTEXT("GeneratedMono", "Audio"))
253   Вызывает GeneratedAudio.Metadata.SetDescription(LOCTEXT("GeneratedAudioToolTip", "The resulting output audio from this source."))
256 Возвращает GeneratedAudio
```

<a id="sym-680063"></a>

## Metasound::Engine::MetasoundOutputFormatMonoV1_1::GetInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.cpp, строка 259 · function

```
FMetasoundFrontendInterface Metasound::Engine::MetasoundOutputFormatMonoV1_1::GetInterface()
```

AST · строки 259–301

```
261 Объявляет — FMetasoundFrontendInterface Interface;
262 Записывает в Interface.Metadata.Version значение GetVersion()
263 Записывает в Interface.Metadata.UClassOptions значение DeprecatedInterfacesPrivate::GetDeprecatedClassOptions()
266 Объявляет — FMetasoundFrontendClassVertex OnPlayTrigger;
267 Записывает в OnPlayTrigger.Name значение DeprecatedInterfacesPrivate::GetOnPlayInputName()
268 Записывает в OnPlayTrigger.TypeName значение GetMetasoundDataTypeName<FTrigger>()
269 Записывает в OnPlayTrigger.VertexID значение FGuid::NewGuid()
271 Ветка препроцессора — #if WITH_EDITOR
272   Вызывает OnPlayTrigger.Metadata.SetDisplayName(LOCTEXT("OnPlay", "On Play"))
273   Вызывает OnPlayTrigger.Metadata.SetDescription(LOCTEXT("OnPlayTriggerToolTip", "Trigger executed when this source is played."))
276 Вызывает Interface.Inputs.Add(OnPlayTrigger)
279 Объявляет — FMetasoundFrontendClassVertex OnFinished;
280 Записывает в OnFinished.Name значение DeprecatedInterfacesPrivate::GetIsFinishedOutputName()
281 Записывает в OnFinished.TypeName значение GetMetasoundDataTypeName<FTrigger>()
282 Записывает в OnFinished.VertexID значение FGuid::NewGuid()
284 Ветка препроцессора — #if WITH_EDITOR
285   Вызывает OnFinished.Metadata.SetDisplayName(LOCTEXT("OnFinished", "On Finished"))
286   Вызывает OnFinished.Metadata.SetDescription(LOCTEXT("OnFinishedToolTip", "Trigger executed to initiate stopping the source."))
289 Вызывает Interface.Outputs.Add(OnFinished)
291 Объявляет — FMetasoundFrontendClassVertex GeneratedAudio = GetClassAudioOutput();
292 Вызывает Interface.Outputs.Add(GeneratedAudio)
295 Объявляет — FMetasoundFrontendClassEnvironmentVariable AudioDeviceID;
296 Записывает в AudioDeviceID.Name значение DeprecatedInterfacesPrivate::GetAudioDeviceIDVariableName()
298 Вызывает Interface.Environment.Add(AudioDeviceID)
300 Возвращает Interface
```

<a id="sym-680064"></a>

## Metasound::Engine::MetasoundOutputFormatMonoV1_1::FUpdateInterface::Transform

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.cpp, строка 303 · function

```
bool Metasound::Engine::MetasoundOutputFormatMonoV1_1::FUpdateInterface::Transform(Frontend::FDocumentHandle InDocument) const
```

AST · строки 303–365

```
306 Объявляет — using namespace Frontend;
308 Объявляет — FGraphHandle Graph = InDocument->GetRootGraph();
309 Если (!Graph->IsValid())
311   Возвращает false
314 Вызывает InDocument->RemoveInterfaceVersion(MetasoundOutputFormatMonoV1_0::GetInterface().Metadata.Version)
315 Вызывает InDocument->AddInterfaceVersion(MetasoundOutputFormatMonoV1_1::GetInterface().Metadata.Version)
317 Объявляет — FNodeHandle MonoFormatOutput = Graph->GetOutputNodeWithName(MetasoundOutputFormatMonoV1_0::GetAudioOutputName());
318 Ветка препроцессора — #if WITH_EDITOR
319   Объявляет — FVector2D MonoFormatLocation;
322 Объявляет — FOutputHandle OutputToReconnect = IOutputController::GetInvalidHandle();
323 Если (MonoFormatOutput->IsValid())
325   Ветка препроцессора — #if WITH_EDITOR
327     Перебор — for (auto Location : MonoFormatOutput->GetNodeStyle().Display.Locations)
329       Записывает в MonoFormatLocation значение Location.Value
334   Объявляет — TArray<FInputHandle> Inputs = MonoFormatOutput->GetInputs();
335   Если (ensure(Inputs.Num() == 1))
337     Записывает в OutputToReconnect значение Inputs[0]->GetConnectedOutput()
340   Вызывает Graph->RemoveOutputVertex(MetasoundOutputFormatMonoV1_0::GetAudioOutputName())
344 Объявляет — FNodeHandle BufferOutput = Graph->AddOutputVertex(GetClassAudioOutput());
345 Если (ensure(BufferOutput->IsValid()))
347   Ветка препроцессора — #if WITH_EDITOR
348     Объявляет — FMetasoundFrontendNodeStyle Style = BufferOutput->GetNodeStyle();
349     Вызывает Style.Display.Locations.Add(FGuid::NewGuid(), MonoFormatLocation)
350     Вызывает BufferOutput->SetNodeStyle(Style)
353   Если (OutputToReconnect->IsValid())
356     Объявляет — TArray<FInputHandle> Inputs = BufferOutput->GetInputs();
357     Если (ensure(Inputs.Num() == 1))
359       Вызывает ensure(OutputToReconnect->Connect(*Inputs[0]))
364 Возвращает true
```

<a id="sym-680065"></a>

## Metasound::Engine::MetasoundOutputFormatStereoV1_1::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.cpp, строка 370 · function

```
const FMetasoundFrontendVersion & Metasound::Engine::MetasoundOutputFormatStereoV1_1::GetVersion()
```

Границы Ctags · строки 370–374

```
372 Объявляет — static const FMetasoundFrontendVersion Version { "StereoSource", FMetasoundFrontendVersionNumber { 1, 1 } };
373 Возвращает Version
```

<a id="sym-680066"></a>

## Metasound::Engine::MetasoundOutputFormatStereoV1_1::GetOnPlayInputName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.cpp, строка 376 · function

```
const FVertexName & Metasound::Engine::MetasoundOutputFormatStereoV1_1::GetOnPlayInputName()
```

Границы Ctags · строки 376–380

```
378 Объявляет — static const FVertexName TriggerInputName = "On Play";
379 Возвращает TriggerInputName
```

<a id="sym-680067"></a>

## Metasound::Engine::MetasoundOutputFormatStereoV1_1::GetLeftAudioOutputName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.cpp, строка 382 · function

```
const FVertexName & Metasound::Engine::MetasoundOutputFormatStereoV1_1::GetLeftAudioOutputName()
```

Границы Ctags · строки 382–386

```
384 Объявляет — static const FVertexName AudioOutputName = "Audio:0";
385 Возвращает AudioOutputName
```

<a id="sym-680068"></a>

## Metasound::Engine::MetasoundOutputFormatStereoV1_1::GetRightAudioOutputName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.cpp, строка 388 · function

```
const FVertexName & Metasound::Engine::MetasoundOutputFormatStereoV1_1::GetRightAudioOutputName()
```

Границы Ctags · строки 388–392

```
390 Объявляет — static const FVertexName AudioOutputName = "Audio:1";
391 Возвращает AudioOutputName
```

<a id="sym-680069"></a>

## Metasound::Engine::MetasoundOutputFormatStereoV1_1::GetClassLeftAudioOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.cpp, строка 394 · function

```
FMetasoundFrontendClassVertex Metasound::Engine::MetasoundOutputFormatStereoV1_1::GetClassLeftAudioOutput()
```

AST · строки 394–407

```
396 Объявляет — FMetasoundFrontendClassVertex GeneratedLeftAudio;
397 Записывает в GeneratedLeftAudio.Name значение GetLeftAudioOutputName()
398 Записывает в GeneratedLeftAudio.TypeName значение GetMetasoundDataTypeName<FAudioBuffer>()
399 Записывает в GeneratedLeftAudio.VertexID значение FGuid::NewGuid()
401 Ветка препроцессора — #if WITH_EDITOR
402   Вызывает GeneratedLeftAudio.Metadata.SetDisplayName(LOCTEXT("GeneratedStereoLeft", "Left Audio"))
403   Вызывает GeneratedLeftAudio.Metadata.SetDescription(LOCTEXT("GeneratedLeftAudioToolTip", "The resulting output audio from this source."))
406 Возвращает GeneratedLeftAudio
```

<a id="sym-680070"></a>

## Metasound::Engine::MetasoundOutputFormatStereoV1_1::GetClassRightAudioOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.cpp, строка 409 · function

```
FMetasoundFrontendClassVertex Metasound::Engine::MetasoundOutputFormatStereoV1_1::GetClassRightAudioOutput()
```

AST · строки 409–423

```
411 Объявляет — FMetasoundFrontendClassVertex GeneratedRightAudio;
412 Записывает в GeneratedRightAudio.Name значение GetRightAudioOutputName()
413 Записывает в GeneratedRightAudio.TypeName значение GetMetasoundDataTypeName<FAudioBuffer>()
415 Ветка препроцессора — #if WITH_EDITOR
416   Вызывает GeneratedRightAudio.Metadata.SetDisplayName(LOCTEXT("GeneratedStereoRight", "Right Audio"))
417   Вызывает GeneratedRightAudio.Metadata.SetDescription(LOCTEXT("GeneratedRightAudioToolTip", "The resulting output audio from this source."))
420 Записывает в GeneratedRightAudio.VertexID значение FGuid::NewGuid()
422 Возвращает GeneratedRightAudio
```

<a id="sym-680071"></a>

## Metasound::Engine::MetasoundOutputFormatStereoV1_1::GetInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.cpp, строка 425 · function

```
FMetasoundFrontendInterface Metasound::Engine::MetasoundOutputFormatStereoV1_1::GetInterface()
```

AST · строки 425–472

```
427 Объявляет — FMetasoundFrontendInterface Interface;
428 Записывает в Interface.Metadata.Version значение GetVersion()
429 Записывает в Interface.Metadata.UClassOptions значение DeprecatedInterfacesPrivate::GetDeprecatedClassOptions()
432 Объявляет — FMetasoundFrontendClassVertex OnPlayTrigger;
433 Записывает в OnPlayTrigger.Name значение DeprecatedInterfacesPrivate::GetOnPlayInputName()
434 Записывает в OnPlayTrigger.TypeName значение GetMetasoundDataTypeName<FTrigger>()
436 Ветка препроцессора — #if WITH_EDITOR
437   Вызывает OnPlayTrigger.Metadata.SetDisplayName(LOCTEXT("OnPlay", "On Play"))
438   Вызывает OnPlayTrigger.Metadata.SetDescription(LOCTEXT("OnPlayTriggerToolTip", "Trigger executed when this source is played."))
441 Записывает в OnPlayTrigger.VertexID значение FGuid::NewGuid()
443 Вызывает Interface.Inputs.Add(OnPlayTrigger)
446 Объявляет — FMetasoundFrontendClassVertex OnFinished;
447 Записывает в OnFinished.Name значение DeprecatedInterfacesPrivate::GetIsFinishedOutputName()
449 Записывает в OnFinished.TypeName значение GetMetasoundDataTypeName<FTrigger>()
451 Ветка препроцессора — #if WITH_EDITOR
452   Вызывает OnFinished.Metadata.SetDisplayName(LOCTEXT("OnFinished", "On Finished"))
453   Вызывает OnFinished.Metadata.SetDescription(LOCTEXT("OnFinishedToolTip", "Trigger executed to initiate stopping the source."))
456 Записывает в OnFinished.VertexID значение FGuid::NewGuid()
458 Вызывает Interface.Outputs.Add(OnFinished)
460 Объявляет — FMetasoundFrontendClassVertex GeneratedLeftAudio = GetClassLeftAudioOutput();
461 Вызывает Interface.Outputs.Add(GeneratedLeftAudio)
463 Объявляет — FMetasoundFrontendClassVertex GeneratedRightAudio = GetClassRightAudioOutput();
464 Вызывает Interface.Outputs.Add(GeneratedRightAudio)
467 Объявляет — FMetasoundFrontendClassEnvironmentVariable AudioDeviceID;
468 Записывает в AudioDeviceID.Name значение DeprecatedInterfacesPrivate::GetAudioDeviceIDVariableName()
469 Вызывает Interface.Environment.Add(AudioDeviceID)
471 Возвращает Interface
```

<a id="sym-680072"></a>

## Metasound::Engine::MetasoundOutputFormatStereoV1_1::FUpdateInterface::Transform

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.cpp, строка 474 · function

```
bool Metasound::Engine::MetasoundOutputFormatStereoV1_1::FUpdateInterface::Transform(Frontend::FDocumentHandle InDocument) const
```

AST · строки 474–554

```
476 Объявляет — using namespace Frontend;
478 Объявляет — FGraphHandle Graph = InDocument->GetRootGraph();
480 Если (!Graph->IsValid())
482   Возвращает false
485 Вызывает InDocument->RemoveInterfaceVersion(MetasoundOutputFormatStereoV1_0::GetInterface().Metadata.Version)
486 Вызывает InDocument->AddInterfaceVersion(MetasoundOutputFormatStereoV1_1::GetInterface().Metadata.Version)
488 Объявляет — FNodeHandle StereoFormatOutput = Graph->GetOutputNodeWithName(MetasoundOutputFormatStereoV1_0::GetAudioOutputName());
489 Объявляет — FOutputHandle LeftOutputToReconnect = IOutputController::GetInvalidHandle();
490 Объявляет — FOutputHandle RightOutputToReconnect = IOutputController::GetInvalidHandle();
492 Ветка препроцессора — #if WITH_EDITOR
493   Объявляет — FVector2D StereoFormatLocation = FVector2D::ZeroVector;
496 Если (StereoFormatOutput->IsValid())
498   Ветка препроцессора — #if WITH_EDITOR
500     Перебор — for (auto Location : StereoFormatOutput->GetNodeStyle().Display.Locations)
502       Записывает в StereoFormatLocation значение Location.Value
506   Объявляет — FInputHandle LeftInput = StereoFormatOutput->GetInputWithVertexName("Left");
507   Записывает в LeftOutputToReconnect значение LeftInput->GetConnectedOutput()
509   Объявляет — FInputHandle RightInput = StereoFormatOutput->GetInputWithVertexName("Right");
510   Записывает в RightOutputToReconnect значение RightInput->GetConnectedOutput()
512   Вызывает Graph->RemoveOutputVertex(MetasoundOutputFormatStereoV1_0::GetAudioOutputName())
515 Объявляет — FNodeHandle LeftBufferOutput = Graph->AddOutputVertex(GetClassLeftAudioOutput());
516 Если (ensure(LeftBufferOutput->IsValid()))
518   Ветка препроцессора — #if WITH_EDITOR
519     Объявляет — FMetasoundFrontendNodeStyle Style = LeftBufferOutput->GetNodeStyle();
520     Вызывает Style.Display.Locations.Add(FGuid::NewGuid(), StereoFormatLocation)
521     Вызывает LeftBufferOutput->SetNodeStyle(Style)
524   Если (LeftOutputToReconnect->IsValid())
526     Объявляет — TArray<FInputHandle> Inputs = LeftBufferOutput->GetInputs();
527     Если (ensure(Inputs.Num() == 1))
529       Вызывает ensure(LeftOutputToReconnect->Connect(*Inputs[0]))
534 Объявляет — FNodeHandle RightBufferOutput = Graph->AddOutputVertex(GetClassRightAudioOutput());
535 Если (ensure(RightBufferOutput->IsValid()))
537   Если (RightOutputToReconnect->IsValid())
539     Ветка препроцессора — #if WITH_EDITOR
540       Объявляет — FMetasoundFrontendNodeStyle Style = RightBufferOutput->GetNodeStyle();
541       Вызывает Style.Display.Locations.Add(FGuid::NewGuid(), StereoFormatLocation + FVector2D{ 0, 100.f })
542       Вызывает RightBufferOutput->SetNodeStyle(Style)
545     Объявляет — TArray<FInputHandle> Inputs = RightBufferOutput->GetInputs();
546     Если (ensure(Inputs.Num() == 1))
548       Вызывает ensure(RightOutputToReconnect->Connect(*Inputs[0]))
553 Возвращает true
```

<a id="sym-680073"></a>

## Metasound::Engine::MetasoundOutputFormatMonoV1_2::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.cpp, строка 559 · function

```
const FMetasoundFrontendVersion & Metasound::Engine::MetasoundOutputFormatMonoV1_2::GetVersion()
```

Границы Ctags · строки 559–563

```
561 Объявляет — const static FMetasoundFrontendVersion Version = { "MonoSource", FMetasoundFrontendVersionNumber { 1, 2 } };
562 Возвращает Version
```

<a id="sym-680074"></a>

## Metasound::Engine::MetasoundOutputFormatMonoV1_2::GetInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.cpp, строка 565 · function

```
FMetasoundFrontendInterface Metasound::Engine::MetasoundOutputFormatMonoV1_2::GetInterface()
```

AST · строки 565–571

```
567 Объявляет — FMetasoundFrontendInterface Interface;
568 Записывает в Interface.Metadata.Version значение GetVersion()
569 Записывает в Interface.Metadata.UClassOptions значение DeprecatedInterfacesPrivate::GetDeprecatedClassOptions()
570 Возвращает Interface
```

<a id="sym-680075"></a>

## Metasound::Engine::MetasoundOutputFormatMonoV1_2::FUpdateInterface::Transform

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.cpp, строка 573 · function

```
bool Metasound::Engine::MetasoundOutputFormatMonoV1_2::FUpdateInterface::Transform(Frontend::FDocumentHandle InDocument) const
```

AST · строки 573–592

```
575 Объявляет — using namespace DeprecatedInterfacesPrivate;
576 Объявляет — using namespace Frontend;
578 Объявляет — const TArray<FMetasoundFrontendVersion> InterfacesToRemove { MetasoundOutputFormatMonoV1_1::GetVersion() };
583 Объявляет — const TArray<FMetasoundFrontendVersion> InterfacesToAdd { SourceInterfaceV1_0::GetVersion(), OutputFormatMonoInterface::GetVersion() };
589 Объявляет — FModifyRootGraphInterfaces InterfaceTransform(InterfacesToRemove, InterfacesToAdd);
590 Вызывает InterfaceTransform.SetNamePairingFunction(MatchMemberNamesIgnoreSpaces)
591 Возвращает InterfaceTransform.Transform(InDocument)
```

<a id="sym-680076"></a>

## Metasound::Engine::MetasoundOutputFormatStereoV1_2::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.cpp, строка 597 · function

```
const FMetasoundFrontendVersion & Metasound::Engine::MetasoundOutputFormatStereoV1_2::GetVersion()
```

Границы Ctags · строки 597–601

```
599 Объявляет — const static FMetasoundFrontendVersion Version = { "StereoSource", FMetasoundFrontendVersionNumber { 1, 2 } };
600 Возвращает Version
```

<a id="sym-680077"></a>

## Metasound::Engine::MetasoundOutputFormatStereoV1_2::GetInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.cpp, строка 603 · function

```
FMetasoundFrontendInterface Metasound::Engine::MetasoundOutputFormatStereoV1_2::GetInterface()
```

AST · строки 603–609

```
605 Объявляет — FMetasoundFrontendInterface Interface;
606 Записывает в Interface.Metadata.Version значение GetVersion()
607 Записывает в Interface.Metadata.UClassOptions значение DeprecatedInterfacesPrivate::GetDeprecatedClassOptions()
608 Возвращает Interface
```

<a id="sym-680078"></a>

## Metasound::Engine::MetasoundOutputFormatStereoV1_2::FUpdateInterface::Transform

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.cpp, строка 611 · function

```
bool Metasound::Engine::MetasoundOutputFormatStereoV1_2::FUpdateInterface::Transform(Frontend::FDocumentHandle InDocument) const
```

AST · строки 611–630

```
613 Объявляет — using namespace DeprecatedInterfacesPrivate;
614 Объявляет — using namespace Frontend;
616 Объявляет — const TArray<FMetasoundFrontendVersion> InterfacesToRemove { MetasoundOutputFormatStereoV1_1::GetVersion() };
621 Объявляет — const TArray<FMetasoundFrontendVersion> InterfacesToAdd { SourceInterfaceV1_0::GetVersion(), OutputFormatStereoInterface::GetVersion() };
627 Объявляет — FModifyRootGraphInterfaces InterfaceTransform(InterfacesToRemove, InterfacesToAdd);
628 Вызывает InterfaceTransform.SetNamePairingFunction(MatchMemberNamesIgnoreSpaces)
629 Возвращает InterfaceTransform.Transform(InDocument)
```

<a id="sym-680079"></a>

## Metasound::Engine::RegisterDeprecatedInterfaces

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.cpp, строка 633 · function

```
void Metasound::Engine::RegisterDeprecatedInterfaces()
```

AST · строки 633–658

```
635 Объявляет — using namespace Frontend;
637 Объявляет — constexpr bool bDeprecated = true;
638 Объявляет — const FName RouterName = IDataReference::RouterName;
639 Объявляет — IInterfaceRegistry& Reg = IInterfaceRegistry::Get();
641 Вызывает Reg.RegisterInterface(MakeUnique<FInterfaceRegistryEntry>(MetasoundV1_0::GetInterface(), RouterName, bDeprecated))
642 Вызывает Reg.RegisterInterface(MakeUnique<FInterfaceRegistryEntry>(SourceInterfaceV1_0::CreateInterface(*UMetaSoundSource::StaticClass()), RouterName, bDeprecated))
646 Объявляет — FMetasoundFrontendInterface DeprecatedInterface;
647 Записывает в DeprecatedInterface.Metadata.UClassOptions значение DeprecatedInterfacesPrivate::GetDeprecatedClassOptions()
648 Вызывает Reg.RegisterInterface(MakeUnique<FInterfaceRegistryEntry>(MoveTemp(DeprecatedInterface), RouterName, bDeprecated))
651 Вызывает Reg.RegisterInterface(MakeUnique<FInterfaceRegistryEntry>(MetasoundOutputFormatStereoV1_0::GetInterface(), RouterName, bDeprecated))
652 Вызывает Reg.RegisterInterface(MakeUnique<FInterfaceRegistryEntry>(MetasoundOutputFormatStereoV1_1::GetInterface(), MakeUnique<MetasoundOutputFormatStereoV1_1::FUpdateInterface>(), RouterName, bDeprecated))
653 Вызывает Reg.RegisterInterface(MakeUnique<FInterfaceRegistryEntry>(MetasoundOutputFormatStereoV1_2::GetInterface(), MakeUnique<MetasoundOutputFormatStereoV1_2::FUpdateInterface>(), RouterName, bDeprecated))
655 Вызывает Reg.RegisterInterface(MakeUnique<FInterfaceRegistryEntry>(MetasoundOutputFormatMonoV1_0::GetInterface(), RouterName, bDeprecated))
656 Вызывает Reg.RegisterInterface(MakeUnique<FInterfaceRegistryEntry>(MetasoundOutputFormatMonoV1_1::GetInterface(), MakeUnique<MetasoundOutputFormatMonoV1_1::FUpdateInterface>(), RouterName, bDeprecated))
657 Вызывает Reg.RegisterInterface(MakeUnique<FInterfaceRegistryEntry>(MetasoundOutputFormatMonoV1_2::GetInterface(), MakeUnique<MetasoundOutputFormatMonoV1_2::FUpdateInterface>(), RouterName, bDeprecated))
```

<a id="sym-680080"></a>

## Metasound::Engine::MetasoundV1_0::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.h, строка 25 · prototype

```
const FMetasoundFrontendVersion & Metasound::Engine::MetasoundV1_0::GetVersion()
```

[Разбор связанной реализации](symbols-0681.md#sym-680052)

<a id="sym-680081"></a>

## Metasound::Engine::MetasoundV1_0::GetInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.h, строка 26 · prototype

```
FMetasoundFrontendInterface Metasound::Engine::MetasoundV1_0::GetInterface()
```

[Разбор связанной реализации](symbols-0681.md#sym-680053)

<a id="sym-680082"></a>

## Metasound::Engine::MetasoundOutputFormatMonoV1_0::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.h, строка 32 · prototype

```
const FMetasoundFrontendVersion & Metasound::Engine::MetasoundOutputFormatMonoV1_0::GetVersion()
```

[Разбор связанной реализации](symbols-0681.md#sym-680054)

<a id="sym-680083"></a>

## Metasound::Engine::MetasoundOutputFormatMonoV1_0::GetAudioOutputName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.h, строка 33 · prototype

```
const FVertexName & Metasound::Engine::MetasoundOutputFormatMonoV1_0::GetAudioOutputName()
```

[Разбор связанной реализации](symbols-0681.md#sym-680055)

<a id="sym-680084"></a>

## Metasound::Engine::MetasoundOutputFormatMonoV1_0::GetInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.h, строка 34 · prototype

```
FMetasoundFrontendInterface Metasound::Engine::MetasoundOutputFormatMonoV1_0::GetInterface()
```

[Разбор связанной реализации](symbols-0681.md#sym-680056)

<a id="sym-680085"></a>

## Metasound::Engine::MetasoundOutputFormatStereoV1_0::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.h, строка 40 · prototype

```
const FMetasoundFrontendVersion & Metasound::Engine::MetasoundOutputFormatStereoV1_0::GetVersion()
```

[Разбор связанной реализации](symbols-0681.md#sym-680057)

<a id="sym-680086"></a>

## Metasound::Engine::MetasoundOutputFormatStereoV1_0::GetAudioOutputName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.h, строка 41 · prototype

```
const FVertexName & Metasound::Engine::MetasoundOutputFormatStereoV1_0::GetAudioOutputName()
```

[Разбор связанной реализации](symbols-0681.md#sym-680058)

<a id="sym-680087"></a>

## Metasound::Engine::MetasoundOutputFormatStereoV1_0::GetInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.h, строка 42 · prototype

```
FMetasoundFrontendInterface Metasound::Engine::MetasoundOutputFormatStereoV1_0::GetInterface()
```

[Разбор связанной реализации](symbols-0681.md#sym-680059)

<a id="sym-680088"></a>

## Metasound::Engine::MetasoundOutputFormatMonoV1_1::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.h, строка 48 · prototype

```
const FMetasoundFrontendVersion & Metasound::Engine::MetasoundOutputFormatMonoV1_1::GetVersion()
```

[Разбор связанной реализации](symbols-0681.md#sym-680060)

<a id="sym-680089"></a>

## Metasound::Engine::MetasoundOutputFormatMonoV1_1::GetAudioOutputName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.h, строка 49 · prototype

```
const FVertexName & Metasound::Engine::MetasoundOutputFormatMonoV1_1::GetAudioOutputName()
```

[Разбор связанной реализации](symbols-0681.md#sym-680061)

<a id="sym-680090"></a>

## Metasound::Engine::MetasoundOutputFormatMonoV1_1::GetInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.h, строка 50 · prototype

```
FMetasoundFrontendInterface Metasound::Engine::MetasoundOutputFormatMonoV1_1::GetInterface()
```

[Разбор связанной реализации](symbols-0681.md#sym-680063)

<a id="sym-680091"></a>

## Metasound::Engine::MetasoundOutputFormatMonoV1_1::FUpdateInterface::Transform

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.h, строка 55 · prototype

```
bool Metasound::Engine::MetasoundOutputFormatMonoV1_1::FUpdateInterface::Transform(Frontend::FDocumentHandle InDocument) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680064)

<a id="sym-680092"></a>

## Metasound::Engine::MetasoundOutputFormatMonoV1_2::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.h, строка 63 · prototype

```
const FMetasoundFrontendVersion & Metasound::Engine::MetasoundOutputFormatMonoV1_2::GetVersion()
```

[Разбор связанной реализации](symbols-0681.md#sym-680073)

<a id="sym-680093"></a>

## Metasound::Engine::MetasoundOutputFormatMonoV1_2::GetInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.h, строка 64 · prototype

```
FMetasoundFrontendInterface Metasound::Engine::MetasoundOutputFormatMonoV1_2::GetInterface()
```

[Разбор связанной реализации](symbols-0681.md#sym-680074)

<a id="sym-680094"></a>

## Metasound::Engine::MetasoundOutputFormatMonoV1_2::FUpdateInterface::Transform

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.h, строка 69 · prototype

```
bool Metasound::Engine::MetasoundOutputFormatMonoV1_2::FUpdateInterface::Transform(Frontend::FDocumentHandle InDocument) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680075)

<a id="sym-680095"></a>

## Metasound::Engine::MetasoundOutputFormatStereoV1_1::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.h, строка 76 · prototype

```
const FMetasoundFrontendVersion & Metasound::Engine::MetasoundOutputFormatStereoV1_1::GetVersion()
```

[Разбор связанной реализации](symbols-0681.md#sym-680065)

<a id="sym-680096"></a>

## Metasound::Engine::MetasoundOutputFormatStereoV1_1::GetLeftAudioOutputName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.h, строка 77 · prototype

```
const FVertexName & Metasound::Engine::MetasoundOutputFormatStereoV1_1::GetLeftAudioOutputName()
```

[Разбор связанной реализации](symbols-0681.md#sym-680067)

<a id="sym-680097"></a>

## Metasound::Engine::MetasoundOutputFormatStereoV1_1::GetRightAudioOutputName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.h, строка 78 · prototype

```
const FVertexName & Metasound::Engine::MetasoundOutputFormatStereoV1_1::GetRightAudioOutputName()
```

[Разбор связанной реализации](symbols-0681.md#sym-680068)

<a id="sym-680098"></a>

## Metasound::Engine::MetasoundOutputFormatStereoV1_1::GetInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.h, строка 79 · prototype

```
FMetasoundFrontendInterface Metasound::Engine::MetasoundOutputFormatStereoV1_1::GetInterface()
```

[Разбор связанной реализации](symbols-0681.md#sym-680071)

<a id="sym-680099"></a>

## Metasound::Engine::MetasoundOutputFormatStereoV1_1::FUpdateInterface::Transform

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.h, строка 84 · prototype

```
bool Metasound::Engine::MetasoundOutputFormatStereoV1_1::FUpdateInterface::Transform(Frontend::FDocumentHandle InDocument) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680072)

<a id="sym-680100"></a>

## Metasound::Engine::MetasoundOutputFormatStereoV1_2::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.h, строка 92 · prototype

```
const FMetasoundFrontendVersion & Metasound::Engine::MetasoundOutputFormatStereoV1_2::GetVersion()
```

[Разбор связанной реализации](symbols-0681.md#sym-680076)

<a id="sym-680101"></a>

## Metasound::Engine::MetasoundOutputFormatStereoV1_2::GetInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.h, строка 93 · prototype

```
FMetasoundFrontendInterface Metasound::Engine::MetasoundOutputFormatStereoV1_2::GetInterface()
```

[Разбор связанной реализации](symbols-0681.md#sym-680077)

<a id="sym-680102"></a>

## Metasound::Engine::MetasoundOutputFormatStereoV1_2::FUpdateInterface::Transform

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.h, строка 98 · prototype

```
bool Metasound::Engine::MetasoundOutputFormatStereoV1_2::FUpdateInterface::Transform(Frontend::FDocumentHandle InDocument) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680078)

<a id="sym-680103"></a>

## Metasound::Engine::RegisterDeprecatedInterfaces

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundDeprecatedInterfaces.h, строка 102 · prototype

```
void Metasound::Engine::RegisterDeprecatedInterfaces()
```

[Разбор связанной реализации](symbols-0681.md#sym-680079)

<a id="sym-680104"></a>

## Metasound::Engine::InputFormatPrivate::GetUClassOptions

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInputFormatInterfaces.cpp, строка 20 · function

```
TArray<Audio::FParameterInterface::FClassOptions> Metasound::Engine::InputFormatPrivate::GetUClassOptions()
```

AST · строки 20–27

```
22 Возвращает { { UMetaSoundPatch::StaticClass()->GetClassPathName(), true /* bIsModifiable */, false /* bIsDefault */ }, { UMetaSoundSource::StaticClass()->GetClassPathName(), false /* bIsModifiable */ , false /* bIsDefault */ } }
```

<a id="sym-680105"></a>

## Metasound::Engine::InputFormatMonoInterface::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInputFormatInterfaces.cpp, строка 33 · function

```
const FMetasoundFrontendVersion & Metasound::Engine::InputFormatMonoInterface::GetVersion()
```

Границы Ctags · строки 33–37

```
35 Объявляет — static const FMetasoundFrontendVersion Version = { AUDIO_PARAMETER_INTERFACE_NAMESPACE, { 1, 0 } };
36 Возвращает Version
```

<a id="sym-680106"></a>

## Metasound::Engine::InputFormatMonoInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInputFormatInterfaces.cpp, строка 44 · function

```
Audio::FParameterInterfacePtr Metasound::Engine::InputFormatMonoInterface::CreateInterface()
```

AST · строки 44–64

```
46 Операция — struct FInterface : public Audio::FParameterInterface { FInterface() : FParameterInterface(InputFormatMonoInterface::GetVersion().Name, InputFormatMonoInterface::GetVersion().Number.ToInterfaceVersion()) { UClassOptions = InputFormatPrivate::GetUClassOptions(); Inputs = { { LOCTEXT("InputFormatMonoInterfaceInputName", "In Mono"), LOCTEXT("OutputFormatStereoInterface_RightDescription", "Mono input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::MonoIn } }; } }
63 Возвращает MakeShared<FInterface>()
```

<a id="sym-680107"></a>

## Metasound::Engine::InputFormatMonoInterface::CreateInterface::FInterface::FInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInputFormatInterfaces.cpp, строка 48 · function

```
Metasound::Engine::InputFormatMonoInterface::CreateInterface::FInterface::FInterface()
```

AST · строки 48–61

```
49 Инициализирует — : FParameterInterface(InputFormatMonoInterface::GetVersion().Name, InputFormatMonoInterface::GetVersion().Number.ToInterfaceVersion())
51 Записывает в UClassOptions значение InputFormatPrivate::GetUClassOptions()
52 Записывает в Inputs значение { { LOCTEXT("InputFormatMonoInterfaceInputName", "In Mono"), LOCTEXT("OutputFormatStereoInterface_RightDescription", "Mono input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::MonoIn } }
```

<a id="sym-680108"></a>

## Metasound::Engine::InputFormatMonoInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInputFormatInterfaces.cpp, строка 66 · function

```
Audio::FParameterInterfacePtr Metasound::Engine::InputFormatMonoInterface::CreateInterface(const UClass & InClass)
```

Возвращает результат CreateInterface без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает CreateInterface()
```

<a id="sym-680109"></a>

## Metasound::Engine::InputFormatMonoInterface::CreateBindings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInputFormatInterfaces.cpp, строка 71 · function

```
TArray<FMetasoundFrontendInterfaceBinding> Metasound::Engine::InputFormatMonoInterface::CreateBindings()
```

AST · строки 71–126

```
73 Возвращает TArray<FMetasoundFrontendInterfaceBinding> { { OutputFormatMonoInterface::GetVersion(), InputFormatMonoInterface::GetVersion(), 0, // Mono-to-mono takes priority { { OutputFormatMonoInterface::Outputs::MonoOut, InputFormatMonoInterface::Inputs::MonoIn, } }, }, { OutputFormatStereoInterface::GetVersion(), InputFormatMonoInterface::GetVersion(), 10, { { OutputFormatStereoInterface::Outputs::LeftOut, InputFormatMonoInterface::Inputs::MonoIn, } } }, { OutputFormatQuadInterface::GetVersion(), InputFormatMonoInterface::GetVersion(), 20, { { OutputFormatQuadInterface::Outputs::FrontLeftOut, InputFormatMonoInterface::Inputs::MonoIn, } } }, { OutputFormatFiveDotOneInterface::GetVersion(), InputFormatMonoInterface::GetVersion(), 30, { { OutputFormatFiveDotOneInterface::Outputs::FrontLeftOut, InputFormatMonoInterface::Inputs::MonoIn, } } }, { OutputFormatSevenDotOneInterface::GetVersion(), InputFormatMonoInterface::GetVersion(), 40, { { OutputFormatSevenDotOneInterface::Outputs::FrontLeftOut, InputFormatMonoInterface::Inputs::MonoIn, } } } }
```

<a id="sym-680110"></a>

## Metasound::Engine::InputFormatStereoInterface::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInputFormatInterfaces.cpp, строка 133 · function

```
const FMetasoundFrontendVersion & Metasound::Engine::InputFormatStereoInterface::GetVersion()
```

Границы Ctags · строки 133–137

```
135 Объявляет — static const FMetasoundFrontendVersion Version = { AUDIO_PARAMETER_INTERFACE_NAMESPACE, { 1, 0 } };
136 Возвращает Version
```

<a id="sym-680111"></a>

## Metasound::Engine::InputFormatStereoInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInputFormatInterfaces.cpp, строка 145 · function

```
Audio::FParameterInterfacePtr Metasound::Engine::InputFormatStereoInterface::CreateInterface()
```

AST · строки 145–176

```
147 Операция — struct FInterface : public Audio::FParameterInterface { FInterface() : FParameterInterface(InputFormatStereoInterface::GetVersion().Name, InputFormatStereoInterface::GetVersion().Number.ToInterfaceVersion()) { UClassOptions = InputFormatPrivate::GetUClassOptions(); Inputs = { { LOCTEXT("InputFormatStereoInterfaceInputLeftName", "In Left"), LOCTEXT("StereoIn_Left_AudioDescription", "Left stereo input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::LeftIn, FText::GetEmpty(), // Required Text 100 }, { LOCTEXT("InputFormatStereoInterfaceInputRightName", "In Right"), LOCTEXT("StereoIn_Right_AudioDescription", "Right stereo input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::RightIn, FText::GetEmpty(), // Required Text 101 } }; } }
175 Возвращает MakeShared<FInterface>()
```

<a id="sym-680112"></a>

## Metasound::Engine::InputFormatStereoInterface::CreateInterface::FInterface::FInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInputFormatInterfaces.cpp, строка 149 · function

```
Metasound::Engine::InputFormatStereoInterface::CreateInterface::FInterface::FInterface()
```

AST · строки 149–172

```
150 Инициализирует — : FParameterInterface(InputFormatStereoInterface::GetVersion().Name, InputFormatStereoInterface::GetVersion().Number.ToInterfaceVersion())
152 Записывает в UClassOptions значение InputFormatPrivate::GetUClassOptions()
153 Записывает в Inputs значение { { LOCTEXT("InputFormatStereoInterfaceInputLeftName", "In Left"), LOCTEXT("StereoIn_Left_AudioDescription", "Left stereo input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::LeftIn, FText::GetEmpty(), // Required Text 100 }, { LOCTEXT("InputFormatStereoInterfaceInputRightName", "In Right"), LOCTEXT("StereoIn_Right_AudioDescription", "Right stereo input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::RightIn, FText::GetEmpty(), // Required Text 101 } }
```

<a id="sym-680113"></a>

## Metasound::Engine::InputFormatStereoInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInputFormatInterfaces.cpp, строка 178 · function

```
Audio::FParameterInterfacePtr Metasound::Engine::InputFormatStereoInterface::CreateInterface(const UClass & InClass)
```

Возвращает результат CreateInterface без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает CreateInterface()
```

<a id="sym-680114"></a>

## Metasound::Engine::InputFormatStereoInterface::CreateBindings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInputFormatInterfaces.cpp, строка 183 · function

```
TArray<FMetasoundFrontendInterfaceBinding> Metasound::Engine::InputFormatStereoInterface::CreateBindings()
```

AST · строки 183–250

```
185 Возвращает TArray<FMetasoundFrontendInterfaceBinding> { { OutputFormatMonoInterface::GetVersion(), InputFormatStereoInterface::GetVersion(), 10, { { OutputFormatMonoInterface::Outputs::MonoOut, InputFormatStereoInterface::Inputs::LeftIn } } }, { OutputFormatStereoInterface::GetVersion(), InputFormatStereoInterface::GetVersion(), 0, // Stereo to stereo takes priority { { OutputFormatStereoInterface::Outputs::LeftOut, InputFormatStereoInterface::Inputs::LeftIn, }, { OutputFormatStereoInterface::Outputs::RightOut, InputFormatStereoInterface::Inputs::RightIn } } }, { OutputFormatQuadInterface::GetVersion(), InputFormatStereoInterface::GetVersion(), 30, { { OutputFormatQuadInterface::Outputs::FrontLeftOut, InputFormatStereoInterface::Inputs::LeftIn, }, { OutputFormatQuadInterface::Outputs::FrontRightOut, InputFormatStereoInterface::Inputs::RightIn } } }, { OutputFormatFiveDotOneInterface::GetVersion(), InputFormatStereoInterface::GetVersion(), 40, { { OutputFormatFiveDotOneInterface::Outputs::FrontLeftOut, InputFormatStereoInterface::Inputs::LeftIn, }, { OutputFormatFiveDotOneInterface::Outputs::FrontRightOut, InputFormatStereoInterface::Inputs::RightIn } } }, { OutputFormatSevenDotOneInterface::GetVersion(), InputFormatStereoInterface::GetVersion(), 50, { { OutputFormatSevenDotOneInterface::Outputs::FrontLeftOut, InputFormatStereoInterface::Inputs::LeftIn, }, { OutputFormatSevenDotOneInterface::Outputs::FrontRightOut, InputFormatStereoInterface::Inputs::RightIn } } } }
```

<a id="sym-680115"></a>

## Metasound::Engine::InputFormatQuadInterface::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInputFormatInterfaces.cpp, строка 257 · function

```
const FMetasoundFrontendVersion & Metasound::Engine::InputFormatQuadInterface::GetVersion()
```

Границы Ctags · строки 257–261

```
259 Объявляет — static const FMetasoundFrontendVersion Version = { AUDIO_PARAMETER_INTERFACE_NAMESPACE, { 1, 0 } };
260 Возвращает Version
```

<a id="sym-680116"></a>

## Metasound::Engine::InputFormatQuadInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInputFormatInterfaces.cpp, строка 271 · function

```
Audio::FParameterInterfacePtr Metasound::Engine::InputFormatQuadInterface::CreateInterface()
```

AST · строки 271–318

```
273 Операция — struct FInterface : public Audio::FParameterInterface { FInterface() : FParameterInterface(InputFormatQuadInterface::GetVersion().Name, InputFormatQuadInterface::GetVersion().Number.ToInterfaceVersion()) { UClassOptions = InputFormatPrivate::GetUClassOptions(); Inputs = { { LOCTEXT("InputFormatQuadInterfaceInputFrontLeftName", "In Front Left"), LOCTEXT("QuadIn_FrontLeft_AudioDescription", "Front Left input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::FrontLeftIn, FText::GetEmpty(), // Required Text 100 }, { LOCTEXT("InputFormatQuadInterfaceInputFrontRightName", "In Front Right"), LOCTEXT("QuadIn_FrontRight_AudioDescription", "Front Right input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::FrontRightIn, FText::GetEmpty(), // Required Text 101 }, { LOCTEXT("InputFormatQuadInterfaceInputSideLeftName", "In Side Left"), LOCTEXT("QuadIn_SideLeft_AudioDescription", "Side Left input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::SideLeftIn, FText::GetEmpty(), // Required Text 104 }, { LOCTEXT("InputFormatQuadInterfaceInputSideRightName", "In Side Right"), LOCTEXT("QuadIn_SideRight_AudioDescription", "Side Right input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::SideRightIn, FText::GetEmpty(), // Required Text 105 }, }; } }
317 Возвращает MakeShared<FInterface>()
```

<a id="sym-680117"></a>

## Metasound::Engine::InputFormatQuadInterface::CreateInterface::FInterface::FInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInputFormatInterfaces.cpp, строка 275 · function

```
Metasound::Engine::InputFormatQuadInterface::CreateInterface::FInterface::FInterface()
```

AST · строки 275–314

```
276 Инициализирует — : FParameterInterface(InputFormatQuadInterface::GetVersion().Name, InputFormatQuadInterface::GetVersion().Number.ToInterfaceVersion())
278 Записывает в UClassOptions значение InputFormatPrivate::GetUClassOptions()
279 Записывает в Inputs значение { { LOCTEXT("InputFormatQuadInterfaceInputFrontLeftName", "In Front Left"), LOCTEXT("QuadIn_FrontLeft_AudioDescription", "Front Left input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::FrontLeftIn, FText::GetEmpty(), // Required Text 100 }, { LOCTEXT("InputFormatQuadInterfaceInputFrontRightName", "In Front Right"), LOCTEXT("QuadIn_FrontRight_AudioDescription", "Front Right input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::FrontRightIn, FText::GetEmpty(), // Required Text 101 }, { LOCTEXT("InputFormatQuadInterfaceInputSideLeftName", "In Side Left"), LOCTEXT("QuadIn_SideLeft_AudioDescription", "Side Left input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::SideLeftIn, FText::GetEmpty(), // Required Text 104 }, { LOCTEXT("InputFormatQuadInterfaceInputSideRightName", "In Side Right"), LOCTEXT("QuadIn_SideRight_AudioDescription", "Side Right input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::SideRightIn, FText::GetEmpty(), // Required Text 105 }, }
```

<a id="sym-680118"></a>

## Metasound::Engine::InputFormatQuadInterface::CreateBindings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInputFormatInterfaces.cpp, строка 320 · function

```
TArray<FMetasoundFrontendInterfaceBinding> Metasound::Engine::InputFormatQuadInterface::CreateBindings()
```

AST · строки 320–405

```
322 Возвращает TArray<FMetasoundFrontendInterfaceBinding> { { OutputFormatMonoInterface::GetVersion(), InputFormatQuadInterface::GetVersion(), 10, { { OutputFormatMonoInterface::Outputs::MonoOut, InputFormatQuadInterface::Inputs::FrontLeftIn } } }, { OutputFormatStereoInterface::GetVersion(), InputFormatQuadInterface::GetVersion(), 20, { { OutputFormatStereoInterface::Outputs::LeftOut, InputFormatQuadInterface::Inputs::FrontLeftIn, }, { OutputFormatStereoInterface::Outputs::RightOut, InputFormatQuadInterface::Inputs::FrontRightIn } } }, { OutputFormatQuadInterface::GetVersion(), InputFormatQuadInterface::GetVersion(), 0, // Quad to quad takes priority { { OutputFormatQuadInterface::Outputs::FrontLeftOut, InputFormatQuadInterface::Inputs::FrontLeftIn, }, { OutputFormatQuadInterface::Outputs::FrontRightOut, InputFormatQuadInterface::Inputs::FrontRightIn, }, { OutputFormatQuadInterface::Outputs::SideLeftOut, InputFormatQuadInterface::Inputs::SideLeftIn, }, { OutputFormatQuadInterface::Outputs::SideRightOut, InputFormatQuadInterface::Inputs::SideRightIn } } }, { OutputFormatFiveDotOneInterface::GetVersion(), InputFormatQuadInterface::GetVersion(), 40, { { OutputFormatFiveDotOneInterface::Outputs::FrontLeftOut, InputFormatQuadInterface::Inputs::FrontLeftIn, }, { OutputFormatFiveDotOneInterface::Outputs::FrontRightOut, InputFormatQuadInterface::Inputs::FrontRightIn, }, { OutputFormatFiveDotOneInterface::Outputs::SideLeftOut, InputFormatQuadInterface::Inputs::SideLeftIn, }, { OutputFormatFiveDotOneInterface::Outputs::SideRightOut, InputFormatQuadInterface::Inputs::SideRightIn } } }, { OutputFormatSevenDotOneInterface::GetVersion(), InputFormatQuadInterface::GetVersion(), 50, { { OutputFormatSevenDotOneInterface::Outputs::FrontLeftOut, InputFormatQuadInterface::Inputs::FrontLeftIn, }, { OutputFormatSevenDotOneInterface::Outputs::FrontRightOut, InputFormatQuadInterface::Inputs::FrontRightIn, }, { OutputFormatSevenDotOneInterface::Outputs::SideLeftOut, InputFormatQuadInterface::Inputs::SideLeftIn, }, { OutputFormatSevenDotOneInterface::Outputs::SideRightOut, InputFormatQuadInterface::Inputs::SideRightIn } } } }
```

<a id="sym-680119"></a>

## Metasound::Engine::InputFormatFiveDotOneInterface::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInputFormatInterfaces.cpp, строка 412 · function

```
const FMetasoundFrontendVersion & Metasound::Engine::InputFormatFiveDotOneInterface::GetVersion()
```

Границы Ctags · строки 412–416

```
414 Объявляет — static const FMetasoundFrontendVersion Version = { AUDIO_PARAMETER_INTERFACE_NAMESPACE, { 1, 0 } };
415 Возвращает Version
```

<a id="sym-680120"></a>

## Metasound::Engine::InputFormatFiveDotOneInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInputFormatInterfaces.cpp, строка 428 · function

```
Audio::FParameterInterfacePtr Metasound::Engine::InputFormatFiveDotOneInterface::CreateInterface()
```

AST · строки 428–491

```
430 Операция — struct FInterface : public Audio::FParameterInterface { FInterface() : FParameterInterface(InputFormatFiveDotOneInterface::GetVersion().Name, InputFormatFiveDotOneInterface::GetVersion().Number.ToInterfaceVersion()) { UClassOptions = InputFormatPrivate::GetUClassOptions(); Inputs = { { LOCTEXT("InputFormatFiveDotOneInterfaceInputFrontLeftName", "In Front Left"), LOCTEXT("FiveDotOneIn_FrontLeft_AudioDescription", "Front Left input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::FrontLeftIn, FText::GetEmpty(), // Required Text 100 }, { LOCTEXT("InputFormatFiveDotOneInterfaceInputFrontRightName", "In Front Right"), LOCTEXT("FiveDotOneIn_FrontRight_AudioDescription", "Front Right input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::FrontRightIn, FText::GetEmpty(), // Required Text 101 }, { LOCTEXT("InputFormatFiveDotOneInterfaceInputFrontCenterName", "In Front Center"), LOCTEXT("FiveDotOneIn_FrontCenter_AudioDescription", "Front Center input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::FrontCenterIn, FText::GetEmpty(), // Required Text 102 }, { LOCTEXT("InputFormatFiveDotOneInterfaceInputLowFrequencyName", "In Low Frequency"), LOCTEXT("FiveDotOneIn_LowFrequency_AudioDescription", "Low Frequency input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::LowFrequencyIn, FText::GetEmpty(), // Required Text 103 }, { LOCTEXT("InputFormatFiveDotOneInterfaceInputSideLeftName", "In Side Left"), LOCTEXT("FiveDotOneIn_SideLeft_AudioDescription", "Side Left input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::SideLeftIn, FText::GetEmpty(), // Required Text 104 }, { LOCTEXT("InputFormatFiveDotOneInterfaceInputSideRightName", "In Side Right"), LOCTEXT("FiveDotOneIn_SideRight_AudioDescription", "Side Right input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::SideRightIn, FText::GetEmpty(), // Required Text 105 }, }; } }
490 Возвращает MakeShared<FInterface>()
```

<a id="sym-680121"></a>

## Metasound::Engine::InputFormatFiveDotOneInterface::CreateInterface::FInterface::FInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInputFormatInterfaces.cpp, строка 432 · function

```
Metasound::Engine::InputFormatFiveDotOneInterface::CreateInterface::FInterface::FInterface()
```

AST · строки 432–487

```
433 Инициализирует — : FParameterInterface(InputFormatFiveDotOneInterface::GetVersion().Name, InputFormatFiveDotOneInterface::GetVersion().Number.ToInterfaceVersion())
435 Записывает в UClassOptions значение InputFormatPrivate::GetUClassOptions()
436 Записывает в Inputs значение { { LOCTEXT("InputFormatFiveDotOneInterfaceInputFrontLeftName", "In Front Left"), LOCTEXT("FiveDotOneIn_FrontLeft_AudioDescription", "Front Left input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::FrontLeftIn, FText::GetEmpty(), // Required Text 100 }, { LOCTEXT("InputFormatFiveDotOneInterfaceInputFrontRightName", "In Front Right"), LOCTEXT("FiveDotOneIn_FrontRight_AudioDescription", "Front Right input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::FrontRightIn, FText::GetEmpty(), // Required Text 101 }, { LOCTEXT("InputFormatFiveDotOneInterfaceInputFrontCenterName", "In Front Center"), LOCTEXT("FiveDotOneIn_FrontCenter_AudioDescription", "Front Center input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::FrontCenterIn, FText::GetEmpty(), // Required Text 102 }, { LOCTEXT("InputFormatFiveDotOneInterfaceInputLowFrequencyName", "In Low Frequency"), LOCTEXT("FiveDotOneIn_LowFrequency_AudioDescription", "Low Frequency input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::LowFrequencyIn, FText::GetEmpty(), // Required Text 103 }, { LOCTEXT("InputFormatFiveDotOneInterfaceInputSideLeftName", "In Side Left"), LOCTEXT("FiveDotOneIn_SideLeft_AudioDescription", "Side Left input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::SideLeftIn, FText::GetEmpty(), // Required Text 104 }, { LOCTEXT("InputFormatFiveDotOneInterfaceInputSideRightName", "In Side Right"), LOCTEXT("FiveDotOneIn_SideRight_AudioDescription", "Side Right input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::SideRightIn, FText::GetEmpty(), // Required Text 105 }, }
```

<a id="sym-680122"></a>

## Metasound::Engine::InputFormatFiveDotOneInterface::CreateBindings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInputFormatInterfaces.cpp, строка 493 · function

```
TArray<FMetasoundFrontendInterfaceBinding> Metasound::Engine::InputFormatFiveDotOneInterface::CreateBindings()
```

AST · строки 493–590

```
495 Возвращает TArray<FMetasoundFrontendInterfaceBinding> { { OutputFormatMonoInterface::GetVersion(), InputFormatFiveDotOneInterface::GetVersion(), 10, { { OutputFormatMonoInterface::Outputs::MonoOut, InputFormatFiveDotOneInterface::Inputs::FrontLeftIn } } }, { OutputFormatStereoInterface::GetVersion(), InputFormatFiveDotOneInterface::GetVersion(), 20, { { OutputFormatStereoInterface::Outputs::LeftOut, InputFormatFiveDotOneInterface::Inputs::FrontLeftIn, }, { OutputFormatStereoInterface::Outputs::RightOut, InputFormatFiveDotOneInterface::Inputs::FrontRightIn } } }, { OutputFormatQuadInterface::GetVersion(), InputFormatFiveDotOneInterface::GetVersion(), 30, { { OutputFormatQuadInterface::Outputs::FrontLeftOut, InputFormatFiveDotOneInterface::Inputs::FrontLeftIn, }, { OutputFormatQuadInterface::Outputs::FrontRightOut, InputFormatFiveDotOneInterface::Inputs::FrontRightIn, }, { OutputFormatQuadInterface::Outputs::SideLeftOut, InputFormatFiveDotOneInterface::Inputs::SideLeftIn, }, { OutputFormatQuadInterface::Outputs::SideRightOut, InputFormatFiveDotOneInterface::Inputs::SideRightIn } } }, { OutputFormatFiveDotOneInterface::GetVersion(), InputFormatFiveDotOneInterface::GetVersion(), 0, // 5.1 to 5.1 takes priority { { OutputFormatFiveDotOneInterface::Outputs::FrontLeftOut, InputFormatFiveDotOneInterface::Inputs::FrontLeftIn, }, { OutputFormatFiveDotOneInterface::Outputs::FrontRightOut, InputFormatFiveDotOneInterface::Inputs::FrontRightIn, }, { OutputFormatFiveDotOneInterface::Outputs::FrontCenterOut, InputFormatFiveDotOneInterface::Inputs::FrontCenterIn, }, { OutputFormatFiveDotOneInterface::Outputs::LowFrequencyOut, InputFormatFiveDotOneInterface::Inputs::LowFrequencyIn, }, { OutputFormatFiveDotOneInterface::Outputs::SideLeftOut, InputFormatFiveDotOneInterface::Inputs::SideLeftIn, }, { OutputFormatFiveDotOneInterface::Outputs::SideRightOut, InputFormatFiveDotOneInterface::Inputs::SideRightIn } } }, { OutputFormatSevenDotOneInterface::GetVersion(), InputFormatFiveDotOneInterface::GetVersion(), 50, { { OutputFormatSevenDotOneInterface::Outputs::FrontLeftOut, InputFormatFiveDotOneInterface::Inputs::FrontLeftIn, }, { OutputFormatSevenDotOneInterface::Outputs::FrontRightOut, InputFormatFiveDotOneInterface::Inputs::FrontRightIn, }, { OutputFormatSevenDotOneInterface::Outputs::FrontCenterOut, InputFormatFiveDotOneInterface::Inputs::FrontCenterIn, }, { OutputFormatSevenDotOneInterface::Outputs::LowFrequencyOut, InputFormatFiveDotOneInterface::Inputs::LowFrequencyIn, }, { OutputFormatSevenDotOneInterface::Outputs::SideLeftOut, InputFormatFiveDotOneInterface::Inputs::SideLeftIn, }, { OutputFormatSevenDotOneInterface::Outputs::SideRightOut, InputFormatFiveDotOneInterface::Inputs::SideRightIn } } } }
```

<a id="sym-680123"></a>

## Metasound::Engine::InputFormatSevenDotOneInterface::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInputFormatInterfaces.cpp, строка 597 · function

```
const FMetasoundFrontendVersion & Metasound::Engine::InputFormatSevenDotOneInterface::GetVersion()
```

Границы Ctags · строки 597–601

```
599 Объявляет — static const FMetasoundFrontendVersion Version = { AUDIO_PARAMETER_INTERFACE_NAMESPACE, { 1, 0 } };
600 Возвращает Version
```

<a id="sym-680124"></a>

## Metasound::Engine::InputFormatSevenDotOneInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInputFormatInterfaces.cpp, строка 615 · function

```
Audio::FParameterInterfacePtr Metasound::Engine::InputFormatSevenDotOneInterface::CreateInterface()
```

AST · строки 615–694

```
617 Операция — struct FInterface : public Audio::FParameterInterface { FInterface() : FParameterInterface(InputFormatSevenDotOneInterface::GetVersion().Name, InputFormatSevenDotOneInterface::GetVersion().Number.ToInterfaceVersion()) { UClassOptions = InputFormatPrivate::GetUClassOptions(); Inputs = { { LOCTEXT("InputFormatSevenDotOneInterfaceInputFrontLeftName", "In Front Left"), LOCTEXT("SevenDotOneIn_FrontLeft_AudioDescription", "Front Left input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::FrontLeftIn, FText::GetEmpty(), // Required Text 100 }, { LOCTEXT("InputFormatSevenDotOneInterfaceInputFrontRightName", "In Front Right"), LOCTEXT("SevenDotOneIn_FrontRight_AudioDescription", "Front Right input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::FrontRightIn, FText::GetEmpty(), // Required Text 101 }, { LOCTEXT("InputFormatSevenDotOneInterfaceInputFrontCenterName", "In Front Center"), LOCTEXT("SevenDotOneIn_FrontCenter_AudioDescription", "Front Center input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::FrontCenterIn, FText::GetEmpty(), // Required Text 102 }, { LOCTEXT("InputFormatSevenDotOneInterfaceInputLowFrequencyName", "In Low Frequency"), LOCTEXT("SevenDotOneIn_LowFrequency_AudioDescription", "Low Frequency input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::LowFrequencyIn, FText::GetEmpty(), // Required Text 103 }, { LOCTEXT("InputFormatSevenDotOneInterfaceInputSideLeftName", "In Side Left"), LOCTEXT("SevenDotOneIn_SideLeft_AudioDescription", "Side Left input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::SideLeftIn, FText::GetEmpty(), // Required Text 104 }, { LOCTEXT("InputFormatSevenDotOneInterfaceInputSideRightName", "In Side Right"), LOCTEXT("SevenDotOneIn_SideRight_AudioDescription", "Side Right input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::SideRightIn, FText::GetEmpty(), // Required Text 105 }, { LOCTEXT("InputFormatSevenDotOneInterfaceInputBackLeftName", "In Back Left"), LOCTEXT("SevenDotOneIn_BackLeft_AudioDescription", "Back Left input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::BackLeftIn, FText::GetEmpty(), // Required Text 106 }, { LOCTEXT("InputFormatSevenDotOneInterfaceInputBackRightName", "In Back Right"), LOCTEXT("SevenDotOneIn_BackRight_AudioDescription", "Back Right input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::BackRightIn, FText::GetEmpty(), // Required Text 107 }, }; } }
693 Возвращает MakeShared<FInterface>()
```

<a id="sym-680125"></a>

## Metasound::Engine::InputFormatSevenDotOneInterface::CreateInterface::FInterface::FInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInputFormatInterfaces.cpp, строка 619 · function

```
Metasound::Engine::InputFormatSevenDotOneInterface::CreateInterface::FInterface::FInterface()
```

AST · строки 619–690

```
620 Инициализирует — : FParameterInterface(InputFormatSevenDotOneInterface::GetVersion().Name, InputFormatSevenDotOneInterface::GetVersion().Number.ToInterfaceVersion())
622 Записывает в UClassOptions значение InputFormatPrivate::GetUClassOptions()
623 Записывает в Inputs значение { { LOCTEXT("InputFormatSevenDotOneInterfaceInputFrontLeftName", "In Front Left"), LOCTEXT("SevenDotOneIn_FrontLeft_AudioDescription", "Front Left input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::FrontLeftIn, FText::GetEmpty(), // Required Text 100 }, { LOCTEXT("InputFormatSevenDotOneInterfaceInputFrontRightName", "In Front Right"), LOCTEXT("SevenDotOneIn_FrontRight_AudioDescription", "Front Right input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::FrontRightIn, FText::GetEmpty(), // Required Text 101 }, { LOCTEXT("InputFormatSevenDotOneInterfaceInputFrontCenterName", "In Front Center"), LOCTEXT("SevenDotOneIn_FrontCenter_AudioDescription", "Front Center input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::FrontCenterIn, FText::GetEmpty(), // Required Text 102 }, { LOCTEXT("InputFormatSevenDotOneInterfaceInputLowFrequencyName", "In Low Frequency"), LOCTEXT("SevenDotOneIn_LowFrequency_AudioDescription", "Low Frequency input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::LowFrequencyIn, FText::GetEmpty(), // Required Text 103 }, { LOCTEXT("InputFormatSevenDotOneInterfaceInputSideLeftName", "In Side Left"), LOCTEXT("SevenDotOneIn_SideLeft_AudioDescription", "Side Left input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::SideLeftIn, FText::GetEmpty(), // Required Text 104 }, { LOCTEXT("InputFormatSevenDotOneInterfaceInputSideRightName", "In Side Right"), LOCTEXT("SevenDotOneIn_SideRight_AudioDescription", "Side Right input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::SideRightIn, FText::GetEmpty(), // Required Text 105 }, { LOCTEXT("InputFormatSevenDotOneInterfaceInputBackLeftName", "In Back Left"), LOCTEXT("SevenDotOneIn_BackLeft_AudioDescription", "Back Left input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::BackLeftIn, FText::GetEmpty(), // Required Text 106 }, { LOCTEXT("InputFormatSevenDotOneInterfaceInputBackRightName", "In Back Right"), LOCTEXT("SevenDotOneIn_BackRight_AudioDescription", "Back Right input audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Inputs::BackRightIn, FText::GetEmpty(), // Required Text 107 }, }
```

<a id="sym-680126"></a>

## Metasound::Engine::InputFormatSevenDotOneInterface::CreateBindings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInputFormatInterfaces.cpp, строка 696 · function

```
TArray<FMetasoundFrontendInterfaceBinding> Metasound::Engine::InputFormatSevenDotOneInterface::CreateBindings()
```

AST · строки 696–799

```
698 Возвращает TArray<FMetasoundFrontendInterfaceBinding> { { OutputFormatMonoInterface::GetVersion(), InputFormatSevenDotOneInterface::GetVersion(), 10, { { OutputFormatMonoInterface::Outputs::MonoOut, InputFormatSevenDotOneInterface::Inputs::FrontLeftIn } } }, { OutputFormatStereoInterface::GetVersion(), InputFormatSevenDotOneInterface::GetVersion(), 20, { { OutputFormatStereoInterface::Outputs::LeftOut, InputFormatSevenDotOneInterface::Inputs::FrontLeftIn, }, { OutputFormatStereoInterface::Outputs::RightOut, InputFormatSevenDotOneInterface::Inputs::FrontRightIn } } }, { OutputFormatQuadInterface::GetVersion(), InputFormatSevenDotOneInterface::GetVersion(), 30, { { OutputFormatQuadInterface::Outputs::FrontLeftOut, InputFormatSevenDotOneInterface::Inputs::FrontLeftIn, }, { OutputFormatQuadInterface::Outputs::FrontRightOut, InputFormatSevenDotOneInterface::Inputs::FrontRightIn, }, { OutputFormatQuadInterface::Outputs::SideLeftOut, InputFormatSevenDotOneInterface::Inputs::SideLeftIn, }, { OutputFormatQuadInterface::Outputs::SideRightOut, InputFormatSevenDotOneInterface::Inputs::SideRightIn } } }, { OutputFormatFiveDotOneInterface::GetVersion(), InputFormatSevenDotOneInterface::GetVersion(), 40, { { OutputFormatFiveDotOneInterface::Outputs::FrontLeftOut, InputFormatSevenDotOneInterface::Inputs::FrontLeftIn, }, { OutputFormatFiveDotOneInterface::Outputs::FrontRightOut, InputFormatSevenDotOneInterface::Inputs::FrontRightIn, }, { OutputFormatFiveDotOneInterface::Outputs::FrontCenterOut, InputFormatSevenDotOneInterface::Inputs::FrontCenterIn, }, { OutputFormatFiveDotOneInterface::Outputs::LowFrequencyOut, InputFormatSevenDotOneInterface::Inputs::LowFrequencyIn, }, { OutputFormatFiveDotOneInterface::Outputs::SideLeftOut, InputFormatSevenDotOneInterface::Inputs::SideLeftIn, }, { OutputFormatFiveDotOneInterface::Outputs::SideRightOut, InputFormatSevenDotOneInterface::Inputs::SideRightIn } } }, { OutputFormatSevenDotOneInterface::GetVersion(), InputFormatSevenDotOneInterface::GetVersion(), 0, // 7.1 to 7.1 takes priority { { OutputFormatSevenDotOneInterface::Outputs::FrontLeftOut, InputFormatSevenDotOneInterface::Inputs::FrontLeftIn, }, { OutputFormatSevenDotOneInterface::Outputs::FrontRightOut, InputFormatSevenDotOneInterface::Inputs::FrontRightIn, }, { OutputFormatSevenDotOneInterface::Outputs::FrontCenterOut, InputFormatSevenDotOneInterface::Inputs::FrontCenterIn, }, { OutputFormatSevenDotOneInterface::Outputs::LowFrequencyOut, InputFormatSevenDotOneInterface::Inputs::LowFrequencyIn, }, { OutputFormatSevenDotOneInterface::Outputs::SideLeftOut, InputFormatSevenDotOneInterface::Inputs::SideLeftIn, }, { OutputFormatSevenDotOneInterface::Outputs::SideRightOut, InputFormatSevenDotOneInterface::Inputs::SideRightIn }, { OutputFormatSevenDotOneInterface::Outputs::BackLeftOut, InputFormatSevenDotOneInterface::Inputs::BackLeftIn, }, { OutputFormatSevenDotOneInterface::Outputs::BackRightOut, InputFormatSevenDotOneInterface::Inputs::BackRightIn } } } }
```

<a id="sym-680127"></a>

## Metasound::Engine::InputFormatChannelAgnosticInterface::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInputFormatInterfaces.cpp, строка 807 · function

```
const FMetasoundFrontendVersion & Metasound::Engine::InputFormatChannelAgnosticInterface::GetVersion()
```

Границы Ctags · строки 807–811

```
809 Объявляет — static const FMetasoundFrontendVersion Version = { AUDIO_PARAMETER_INTERFACE_NAMESPACE, { 1, 0 } };
810 Возвращает Version
```

<a id="sym-680128"></a>

## Metasound::Engine::InputFormatChannelAgnosticInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInputFormatInterfaces.cpp, строка 818 · function

```
Audio::FParameterInterfacePtr Metasound::Engine::InputFormatChannelAgnosticInterface::CreateInterface()
```

AST · строки 818–841

```
820 Операция — struct FInterface : public Audio::FParameterInterface { FInterface() : FParameterInterface(InputFormatChannelAgnosticInterface::GetVersion().Name, InputFormatChannelAgnosticInterface::GetVersion().Number.ToInterfaceVersion()) { UClassOptions = InputFormatPrivate::GetUClassOptions(); Inputs = { { LOCTEXT("InputChannelAgnosticInterfaceInputCatName", "Channel Agnostic"), LOCTEXT("ChannelAgnostic_Cat_AudioDescription", "Channel Agnostic Input."), GetMetasoundDataTypeName<FChannelAgnosticType>(), Inputs::CatIn, FText::GetEmpty(), // Required Text 100 } }; } }
840 Возвращает MakeShared<FInterface>()
```

<a id="sym-680129"></a>

## Metasound::Engine::InputFormatChannelAgnosticInterface::CreateInterface::FInterface::FInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInputFormatInterfaces.cpp, строка 822 · function

```
Metasound::Engine::InputFormatChannelAgnosticInterface::CreateInterface::FInterface::FInterface()
```

AST · строки 822–837

```
823 Инициализирует — : FParameterInterface(InputFormatChannelAgnosticInterface::GetVersion().Name, InputFormatChannelAgnosticInterface::GetVersion().Number.ToInterfaceVersion())
825 Записывает в UClassOptions значение InputFormatPrivate::GetUClassOptions()
826 Записывает в Inputs значение { { LOCTEXT("InputChannelAgnosticInterfaceInputCatName", "Channel Agnostic"), LOCTEXT("ChannelAgnostic_Cat_AudioDescription", "Channel Agnostic Input."), GetMetasoundDataTypeName<FChannelAgnosticType>(), Inputs::CatIn, FText::GetEmpty(), // Required Text 100 } }
```

<a id="sym-680130"></a>

## Metasound::Engine::InputFormatChannelAgnosticInterface::CreateBindings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInputFormatInterfaces.cpp, строка 843 · function

```
TArray<FMetasoundFrontendInterfaceBinding> Metasound::Engine::InputFormatChannelAgnosticInterface::CreateBindings()
```

AST · строки 843–858

```
845 Возвращает TArray<FMetasoundFrontendInterfaceBinding> { { OutputFormatChannelAgnosticInterface::GetVersion(), GetVersion(), 10, { { OutputFormatChannelAgnosticInterface::Outputs::CatOut, Inputs::CatIn } } } }
```

<a id="sym-680131"></a>

## Metasound::Engine::InterfacePrivate::FDefaultTransform::FDefaultTransform

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInterface.cpp, строка 36 · function

```
Metasound::Engine::InterfacePrivate::FDefaultTransform::FDefaultTransform(FMetasoundFrontendVersion InVersion)
```

AST · строки 36–39

```
37 Инициализирует — : Version(InVersion)
38 Пустое тело функции.
```

<a id="sym-680132"></a>

## Metasound::Engine::InterfacePrivate::FDefaultTransform::~FDefaultTransform

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInterface.cpp, строка 41 · prototype

```
Metasound::Engine::InterfacePrivate::FDefaultTransform::~FDefaultTransform()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-680133"></a>

## Metasound::Engine::InterfacePrivate::FDefaultTransform::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInterface.cpp, строка 43 · function

```
const FMetasoundFrontendVersion & Metasound::Engine::InterfacePrivate::FDefaultTransform::GetVersion() const
```

Границы Ctags · строки 43–46

```
45 Возвращает Version
```

<a id="sym-680134"></a>

## Metasound::Engine::InterfacePrivate::FDefaultTransform::Transform

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInterface.cpp, строка 48 · function

```
bool Metasound::Engine::InterfacePrivate::FDefaultTransform::Transform(FMetaSoundFrontendDocumentBuilder & InOutBuilder) const
```

AST · строки 48–52

```
50 Вызывает InOutBuilder.AddInterface(Version.Name)
51 Возвращает true
```

<a id="sym-680135"></a>

## Metasound::Engine::FInterfaceRegistryEntry::FInterfaceRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInterface.cpp, строка 56 · function

```
Metasound::Engine::FInterfaceRegistryEntry::FInterfaceRegistryEntry(FMetasoundFrontendInterface && InInterface,FName InRouterName,bool bInIsDeprecated)
```

AST · строки 56–62

```
57 Инициализирует — : Interface(MoveTemp(InInterface)) , UpdateTransform(MakeShareable(new InterfacePrivate::FDefaultTransform(Interface.Metadata.Version))) , RouterName(InRouterName) , bIsDeprecated(bInIsDeprecated)
61 Пустое тело функции.
```

<a id="sym-680136"></a>

## Metasound::Engine::FInterfaceRegistryEntry::FInterfaceRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInterface.cpp, строка 64 · function

```
Metasound::Engine::FInterfaceRegistryEntry::FInterfaceRegistryEntry(const FMetasoundFrontendInterface & InInterface,FName InRouterName,bool bInIsDeprecated)
```

AST · строки 64–70

```
65 Инициализирует — : Interface(InInterface) , UpdateTransform(MakeShareable(new InterfacePrivate::FDefaultTransform(Interface.Metadata.Version))) , RouterName(InRouterName) , bIsDeprecated(bInIsDeprecated)
69 Пустое тело функции.
```

<a id="sym-680137"></a>

## Metasound::Engine::FInterfaceRegistryEntry::FInterfaceRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInterface.cpp, строка 72 · function

```
Metasound::Engine::FInterfaceRegistryEntry::FInterfaceRegistryEntry(FMetasoundFrontendInterface InInterface,TUniquePtr<Frontend::IBuilderVersionTransform> && InUpdateTransform,FName InRouterName,bool bInIsDeprecated)
```

AST · строки 72–79

```
73 Инициализирует — : Interface(MoveTemp(InInterface)) , UpdateTransform(MakeShareable(InUpdateTransform.Release())) , RouterName(InRouterName) , bIsDeprecated(bInIsDeprecated)
78 Вызывает check(UpdateTransform.IsValid())
```

<a id="sym-680138"></a>

## Metasound::Engine::FInterfaceRegistryEntry::FInterfaceRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInterface.cpp, строка 81 · function

```
Metasound::Engine::FInterfaceRegistryEntry::FInterfaceRegistryEntry(const FMetasoundFrontendInterface & InInterface,TUniquePtr<Frontend::IDocumentTransform> && InUpdateTransform,FName InRouterName,bool bInIsDeprecated)
```

AST · строки 81–113

```
82 Инициализирует — : Interface(InInterface) , RouterName(InRouterName) , bIsDeprecated(bInIsDeprecated)
86 Операция — using FDocTransform = TUniquePtr<Frontend::IDocumentTransform>;
88 Операция — struct FDefaultBuilderTransform : public Frontend::IBuilderVersionTransform { FDocTransform DocTransform; FMetasoundFrontendVersion Version; FDefaultBuilderTransform(const FMetasoundFrontendVersion& UpdateVersion, FDocTransform&& InTransform) : DocTransform(MoveTemp(InTransform)) , Version(UpdateVersion) { } virtual ~FDefaultBuilderTransform() = default; virtual const FMetasoundFrontendVersion& GetVersion() const { return Version; } virtual bool Transform(FMetaSoundFrontendDocumentBuilder& InOutBuilder) const override { DocTransform->Transform(InOutBuilder.GetMetasoundAsset().GetDocumentHandle()); return true; } }
112 Записывает в UpdateTransform значение MakeShareable(new FDefaultBuilderTransform(Interface.Metadata.Version, MoveTemp(InUpdateTransform)))
```

<a id="sym-680139"></a>

## Metasound::Engine::FInterfaceRegistryEntry::FInterfaceRegistryEntry::FDefaultBuilderTransform::FDefaultBuilderTransform

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInterface.cpp, строка 93 · function

```
Metasound::Engine::FInterfaceRegistryEntry::FInterfaceRegistryEntry::FDefaultBuilderTransform::FDefaultBuilderTransform(const FMetasoundFrontendVersion & UpdateVersion,FDocTransform && InTransform)
```

AST · строки 93–97

```
94 Инициализирует — : DocTransform(MoveTemp(InTransform)) , Version(UpdateVersion)
96 Пустое тело функции.
```

<a id="sym-680140"></a>

## Metasound::Engine::FInterfaceRegistryEntry::FInterfaceRegistryEntry::FDefaultBuilderTransform::~FDefaultBuilderTransform

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInterface.cpp, строка 99 · prototype

```
Metasound::Engine::FInterfaceRegistryEntry::FInterfaceRegistryEntry::FDefaultBuilderTransform::~FDefaultBuilderTransform()
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-680141"></a>

## Metasound::Engine::FInterfaceRegistryEntry::FInterfaceRegistryEntry::FDefaultBuilderTransform::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInterface.cpp, строка 101 · function

```
const FMetasoundFrontendVersion & Metasound::Engine::FInterfaceRegistryEntry::FInterfaceRegistryEntry::FDefaultBuilderTransform::GetVersion() const
```

Границы Ctags · строки 101–104

```
103 Возвращает Version
```

<a id="sym-680142"></a>

## Metasound::Engine::FInterfaceRegistryEntry::FInterfaceRegistryEntry::FDefaultBuilderTransform::Transform

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInterface.cpp, строка 106 · function

```
bool Metasound::Engine::FInterfaceRegistryEntry::FInterfaceRegistryEntry::FDefaultBuilderTransform::Transform(FMetaSoundFrontendDocumentBuilder & InOutBuilder) const
```

AST · строки 106–110

```
108 Вызывает DocTransform->Transform(InOutBuilder.GetMetasoundAsset().GetDocumentHandle())
109 Возвращает true
```

<a id="sym-680143"></a>

## Metasound::Engine::FInterfaceRegistryEntry::GetRouterName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInterface.cpp, строка 115 · function

```
FName Metasound::Engine::FInterfaceRegistryEntry::GetRouterName() const
```

AST · строки 115–118

```
117 Возвращает RouterName
```

<a id="sym-680144"></a>

## Metasound::Engine::FInterfaceRegistryEntry::GetInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInterface.cpp, строка 120 · function

```
const FMetasoundFrontendInterface & Metasound::Engine::FInterfaceRegistryEntry::GetInterface() const
```

Границы Ctags · строки 120–123

```
122 Возвращает Interface
```

<a id="sym-680145"></a>

## Metasound::Engine::FInterfaceRegistryEntry::IsDeprecated

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInterface.cpp, строка 125 · function

```
bool Metasound::Engine::FInterfaceRegistryEntry::IsDeprecated() const
```

AST · строки 125–128

```
127 Возвращает bIsDeprecated
```

<a id="sym-680146"></a>

## Metasound::Engine::FInterfaceRegistryEntry::UpdateRootGraphInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInterface.cpp, строка 130 · function

```
bool Metasound::Engine::FInterfaceRegistryEntry::UpdateRootGraphInterface(Frontend::FDocumentHandle InDocument) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 130–133

```
132 Возвращает false
```

<a id="sym-680147"></a>

## Metasound::Engine::FInterfaceRegistryEntry::UpdateRootGraphInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInterface.cpp, строка 135 · function

```
bool Metasound::Engine::FInterfaceRegistryEntry::UpdateRootGraphInterface(FMetaSoundFrontendDocumentBuilder & InDocumentBuilder) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 135–138

```
137 Возвращает false
```

<a id="sym-680148"></a>

## Metasound::Engine::FInterfaceRegistryEntry::GetUpdateTransform

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInterface.cpp, строка 140 · function

```
TSharedRef<Frontend::IBuilderVersionTransform> Metasound::Engine::FInterfaceRegistryEntry::GetUpdateTransform() const
```

Возвращает результат UpdateTransform.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает UpdateTransform.ToSharedRef()
```

<a id="sym-680149"></a>

## Metasound::Engine::RegisterAudioFormatInterfaces

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInterface.cpp, строка 145 · function

```
void Metasound::Engine::RegisterAudioFormatInterfaces()
```

AST · строки 145–176

```
147 Объявляет — using namespace Frontend;
149 Объявляет — IInterfaceRegistry& Reg = IInterfaceRegistry::Get();
153 Вызывает Reg.RegisterInterface(MakeUnique<FInterfaceRegistryEntry>(InputFormatMonoInterface::CreateInterface()))
154 Вызывает Reg.RegisterInterface(MakeUnique<FInterfaceRegistryEntry>(InputFormatStereoInterface::CreateInterface()))
155 Вызывает Reg.RegisterInterface(MakeUnique<FInterfaceRegistryEntry>(InputFormatQuadInterface::CreateInterface()))
156 Вызывает Reg.RegisterInterface(MakeUnique<FInterfaceRegistryEntry>(InputFormatFiveDotOneInterface::CreateInterface()))
157 Вызывает Reg.RegisterInterface(MakeUnique<FInterfaceRegistryEntry>(InputFormatSevenDotOneInterface::CreateInterface()))
162 Вызывает Reg.RegisterInterface(MakeUnique<FInterfaceRegistryEntry>(OutputFormatMonoInterface::CreateInterface()))
163 Вызывает Reg.RegisterInterface(MakeUnique<FInterfaceRegistryEntry>(OutputFormatStereoInterface::CreateInterface()))
164 Вызывает Reg.RegisterInterface(MakeUnique<FInterfaceRegistryEntry>(OutputFormatQuadInterface::CreateInterface()))
165 Вызывает Reg.RegisterInterface(MakeUnique<FInterfaceRegistryEntry>(OutputFormatFiveDotOneInterface::CreateInterface()))
166 Вызывает Reg.RegisterInterface(MakeUnique<FInterfaceRegistryEntry>(OutputFormatSevenDotOneInterface::CreateInterface()))
171 Если (IPluginManager::Get().FindEnabledPlugin(TEXT("MetasoundExperimental")))
173   Вызывает Reg.RegisterInterface(MakeUnique<FInterfaceRegistryEntry>(InputFormatChannelAgnosticInterface::CreateInterface()))
174   Вызывает Reg.RegisterInterface(MakeUnique<FInterfaceRegistryEntry>(OutputFormatChannelAgnosticInterface::CreateInterface()))
```

<a id="sym-680150"></a>

## Metasound::Engine::RegisterExternalInterfaces

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInterface.cpp, строка 178 · function

```
void Metasound::Engine::RegisterExternalInterfaces()
```

AST · строки 178–209

```
181 Объявляет — auto RegisterExternalInterface = [](Audio::FParameterInterfacePtr Interface) { using namespace Frontend; bool bSupportedInterface = false; IMetasoundUObjectRegistry::Get().IterateRegisteredUClasses([&bSupportedInterface, &Interface](UClass& InRegisteredClass) { const TArray<const UClass*> SupportedUClasses = Interface->FindSupportedUClasses(); bSupportedInterface |= SupportedUClasses.IsEmpty(); for (const UClass* SupportedUClass : SupportedUClasses) { check(SupportedUClass); bSupportedInterface |= SupportedUClass->IsChildOf(&InRegisteredClass); } }); if (bSupportedInterface) { IInterfaceRegistry::Get().RegisterInterface(MakeUnique<FInterfaceRegistryEntry>(FMetasoundFrontendInterface(Interface), Audio::IParameterTransmitter::RouterName)); } else { UE_LOGF(LogMetaSound, Warning, "Parameter interface '%ls' not supported by MetaSounds", *Interface->GetName().ToString()); } };
207 Вызывает Audio::IAudioParameterInterfaceRegistry::Get().IterateInterfaces(RegisterExternalInterface)
208 Вызывает Audio::IAudioParameterInterfaceRegistry::Get().OnRegistration(MoveTemp(RegisterExternalInterface))
```

<a id="sym-680151"></a>

## Metasound::Engine::RegisterExternalInterfaces::__anon09bc0a6c0102

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInterface.cpp, строка 182 · function

```
Metasound::Engine::RegisterExternalInterfaces::__anon09bc0a6c0102(Audio::FParameterInterfacePtr Interface)
```

Лямбда AST · строки 182–205

```
181 Захват лямбды — []
183 Объявляет — using namespace Frontend;
185 Объявляет — bool bSupportedInterface = false;
186 Вызывает IMetasoundUObjectRegistry::Get().IterateRegisteredUClasses([&bSupportedInterface, &Interface](UClass& InRegisteredClass) { const TArray<const UClass*> SupportedUClasses = Interface->FindSupportedUClasses(); bSupportedInterface |= SupportedUClasses.IsEmpty(); for (const UClass* SupportedUClass : SupportedUClasses) { check(SupportedUClass); bSupportedInterface |= SupportedUClass->IsChildOf(&InRegisteredClass); } })
197 Если (bSupportedInterface)
199   Вызывает IInterfaceRegistry::Get().RegisterInterface(MakeUnique<FInterfaceRegistryEntry>(FMetasoundFrontendInterface(Interface), Audio::IParameterTransmitter::RouterName))
201 Иначе
203   Вызывает UE_LOGF(LogMetaSound, Warning, "Parameter interface '%ls' not supported by MetaSounds", *Interface->GetName().ToString())
```

<a id="sym-680152"></a>

## Metasound::Engine::RegisterExternalInterfaces::__anon09bc0a6c0102::__anon09bc0a6c0202

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInterface.cpp, строка 187 · function

```
Metasound::Engine::RegisterExternalInterfaces::__anon09bc0a6c0102::__anon09bc0a6c0202(UClass& InRegisteredClass)
```

Лямбда AST · строки 187–195

```
186 Захват лямбды — [&bSupportedInterface, &Interface]
188 Объявляет — const TArray<const UClass*> SupportedUClasses = Interface->FindSupportedUClasses();
189 Обновляет bSupportedInterface операцией |= с SupportedUClasses.IsEmpty()
190 Перебор — for (const UClass* SupportedUClass : SupportedUClasses)
192   Вызывает check(SupportedUClass)
193   Обновляет bSupportedInterface операцией |= с SupportedUClass->IsChildOf(&InRegisteredClass)
```

<a id="sym-680153"></a>

## Metasound::Engine::RegisterInterfaces

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInterface.cpp, строка 211 · function

```
void Metasound::Engine::RegisterInterfaces()
```

AST · строки 211–226

```
213 Объявляет — using namespace Frontend;
215 Объявляет — IInterfaceRegistry& Reg = IInterfaceRegistry::Get();
219 Вызывает Reg.RegisterInterface(MakeUnique<FInterfaceRegistryEntry>(SourceInterface::CreateInterface(*UMetaSoundSource::StaticClass()), MakeUnique<SourceInterface::FUpdateInterface>()))
220 Вызывает Reg.RegisterInterface(MakeUnique<FInterfaceRegistryEntry>(SourceOneShotInterface::CreateInterface(*UMetaSoundSource::StaticClass())))
221 Вызывает Reg.RegisterInterface(MakeUnique<FInterfaceRegistryEntry>(SourceStartTimeInterface::CreateInterface(*UMetaSoundSource::StaticClass())))
224 Вызывает RegisterAudioFormatInterfaces()
225 Вызывает RegisterExternalInterfaces()
```

<a id="sym-680154"></a>

## Metasound::Engine::FInterfaceRegistryEntry::FInterfaceRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInterface.h, строка 17 · prototype

```
Metasound::Engine::FInterfaceRegistryEntry::FInterfaceRegistryEntry(FMetasoundFrontendInterface && InInterface,FName InRouterName=IDataReference::RouterName,bool bInIsDeprecated=false)
```

[Разбор связанной реализации](symbols-0681.md#sym-680135)

<a id="sym-680155"></a>

## Metasound::Engine::FInterfaceRegistryEntry::FInterfaceRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInterface.h, строка 18 · prototype

```
Metasound::Engine::FInterfaceRegistryEntry::FInterfaceRegistryEntry(const FMetasoundFrontendInterface & InInterface,FName InRouterName=IDataReference::RouterName,bool bInIsDeprecated=false)
```

[Разбор связанной реализации](symbols-0681.md#sym-680136)

<a id="sym-680156"></a>

## Metasound::Engine::FInterfaceRegistryEntry::FInterfaceRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInterface.h, строка 19 · prototype

```
Metasound::Engine::FInterfaceRegistryEntry::FInterfaceRegistryEntry(FMetasoundFrontendInterface InInterface,TUniquePtr<Frontend::IBuilderVersionTransform> && InUpdateTransform,FName InRouterName,bool bInIsDeprecated=false)
```

[Разбор связанной реализации](symbols-0681.md#sym-680137)

<a id="sym-680157"></a>

## Metasound::Engine::FInterfaceRegistryEntry::FInterfaceRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInterface.h, строка 22 · prototype

```
Metasound::Engine::FInterfaceRegistryEntry::FInterfaceRegistryEntry(const FMetasoundFrontendInterface & InInterface,TUniquePtr<Frontend::IDocumentTransform> && InUpdateTransform,FName InRouterName=IDataReference::RouterName,bool bInIsDeprecated=false)
```

[Разбор связанной реализации](symbols-0681.md#sym-680138)

Комментарий исходника

```
Ctor is here for back compat.  Future registry entries that provide update transforms should use overload providing builder version transform
```

<a id="sym-680158"></a>

## Metasound::Engine::FInterfaceRegistryEntry::GetRouterName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInterface.h, строка 24 · prototype

```
FName Metasound::Engine::FInterfaceRegistryEntry::GetRouterName() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680143)

<a id="sym-680159"></a>

## Metasound::Engine::FInterfaceRegistryEntry::GetInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInterface.h, строка 25 · prototype

```
const FMetasoundFrontendInterface & Metasound::Engine::FInterfaceRegistryEntry::GetInterface() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680144)

<a id="sym-680160"></a>

## Metasound::Engine::FInterfaceRegistryEntry::IsDeprecated

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInterface.h, строка 26 · prototype

```
bool Metasound::Engine::FInterfaceRegistryEntry::IsDeprecated() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680145)

<a id="sym-680161"></a>

## Metasound::Engine::FInterfaceRegistryEntry::UpdateRootGraphInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInterface.h, строка 27 · prototype

```
bool Metasound::Engine::FInterfaceRegistryEntry::UpdateRootGraphInterface(Frontend::FDocumentHandle InDocument) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680146)

<a id="sym-680162"></a>

## Metasound::Engine::FInterfaceRegistryEntry::UpdateRootGraphInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInterface.h, строка 28 · prototype

```
bool Metasound::Engine::FInterfaceRegistryEntry::UpdateRootGraphInterface(FMetaSoundFrontendDocumentBuilder & InDocumentBuilder) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680147)

<a id="sym-680163"></a>

## Metasound::Engine::FInterfaceRegistryEntry::GetUpdateTransform

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInterface.h, строка 29 · prototype

```
TSharedRef<Frontend::IBuilderVersionTransform> Metasound::Engine::FInterfaceRegistryEntry::GetUpdateTransform() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680148)

<a id="sym-680164"></a>

## Metasound::Engine::RegisterInterfaces

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInterface.h, строка 38 · prototype

```
void Metasound::Engine::RegisterInterfaces()
```

[Разбор связанной реализации](symbols-0681.md#sym-680153)

<a id="sym-680165"></a>

## Metasound::Engine::RegisterInternalInterfaceBindings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInterfaceBindings.cpp, строка 12 · function

```
void Metasound::Engine::RegisterInternalInterfaceBindings()
```

AST · строки 12–16

```
14 Вызывает RegisterInterfaceBindings(InputFormatMonoInterface::CreateBindings())
15 Вызывает RegisterInterfaceBindings(InputFormatStereoInterface::CreateBindings())
```

<a id="sym-680166"></a>

## Metasound::Engine::RegisterInterfaceBindings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInterfaceBindings.cpp, строка 18 · function

```
void Metasound::Engine::RegisterInterfaceBindings(const TArray<FMetasoundFrontendInterfaceBinding> & InBindings)
```

AST · строки 18–27

```
20 Объявляет — using namespace Metasound::Frontend;
22 Перебор — for (const FMetasoundFrontendInterfaceBinding& Binding : InBindings)
24   Объявляет — TUniquePtr<FInterfaceBindingRegistryEntry> Entry = MakeUnique<FInterfaceBindingRegistryEntry>(Binding);
25   Вызывает IInterfaceBindingRegistry::Get().RegisterInterfaceBinding(Binding.InputInterfaceVersion, MoveTemp(Entry))
```

<a id="sym-680167"></a>

## Metasound::Engine::UnregisterInterfaceBinding

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInterfaceBindings.cpp, строка 29 · function

```
bool Metasound::Engine::UnregisterInterfaceBinding(const FMetasoundFrontendVersion & InInputInterfaceVersion,const FMetasoundFrontendVersion & InOutputInterfaceVersion)
```

AST · строки 29–33

```
31 Объявляет — using namespace Metasound::Frontend;
32 Возвращает IInterfaceBindingRegistry::Get().UnregisterInterfaceBinding(InInputInterfaceVersion, InOutputInterfaceVersion)
```

<a id="sym-680168"></a>

## Metasound::Engine::UnregisterAllInterfaceBindings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInterfaceBindings.cpp, строка 35 · function

```
bool Metasound::Engine::UnregisterAllInterfaceBindings(const FMetasoundFrontendVersion & InInputInterfaceVersion)
```

AST · строки 35–39

```
37 Объявляет — using namespace Metasound::Frontend;
38 Возвращает IInterfaceBindingRegistry::Get().UnregisterAllInterfaceBindings(InInputInterfaceVersion)
```

<a id="sym-680169"></a>

## Metasound::Engine::RegisterInternalInterfaceBindings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundInterfaceBindingsPrivate.h, строка 7 · prototype

```
void Metasound::Engine::RegisterInternalInterfaceBindings()
```

[Разбор связанной реализации](symbols-0681.md#sym-680165)

<a id="sym-680170"></a>

## Metasound::Engine::OutputFormatPrivate::GetFrontLeftOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundOutputFormatInterfaces.cpp, строка 23 · function

```
Audio::FParameterInterface::FOutput Metasound::Engine::OutputFormatPrivate::GetFrontLeftOutput(const FName & InVertexName)
```

AST · строки 23–35

```
25 Возвращает { LOCTEXT("OutputFormatSurroundInterface_GeneratedFrontLeftDisplayName", "Out Front Left"), LOCTEXT("OutputFormatSurroundInterface_GeneratedFrontLeftDescription", "The resulting front left channel output audio."), GetMetasoundDataTypeName<FAudioBuffer>(), InVertexName, FText::GetEmpty(), // RequiredText EAudioParameterType::None, 100 // SortOrder }
```

<a id="sym-680171"></a>

## Metasound::Engine::OutputFormatPrivate::GetFrontRightOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundOutputFormatInterfaces.cpp, строка 37 · function

```
Audio::FParameterInterface::FOutput Metasound::Engine::OutputFormatPrivate::GetFrontRightOutput(const FName & InVertexName)
```

AST · строки 37–49

```
39 Возвращает { LOCTEXT("OutputFormatSurroundInterface_GeneratedFrontRightDisplayName", "Out Front Right"), LOCTEXT("OutputFormatSurroundInterface_GeneratedFrontRightDescription", "The resulting front right channel output audio."), GetMetasoundDataTypeName<FAudioBuffer>(), InVertexName, FText::GetEmpty(), // RequiredText EAudioParameterType::None, 101 }
```

<a id="sym-680172"></a>

## Metasound::Engine::OutputFormatPrivate::GetFrontCenterOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundOutputFormatInterfaces.cpp, строка 51 · function

```
Audio::FParameterInterface::FOutput Metasound::Engine::OutputFormatPrivate::GetFrontCenterOutput(const FName & InVertexName)
```

AST · строки 51–63

```
53 Возвращает { LOCTEXT("OutputFormatSurroundInterface_GeneratedCenterDisplayName", "Out Front Center"), LOCTEXT("OutputFormatSurroundInterface_GeneratedCenterDescription", "The resulting front center channel output audio."), GetMetasoundDataTypeName<FAudioBuffer>(), InVertexName, FText::GetEmpty(), // RequiredText EAudioParameterType::None, 102 }
```

<a id="sym-680173"></a>

## Metasound::Engine::OutputFormatPrivate::GetLowFrequencyOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundOutputFormatInterfaces.cpp, строка 65 · function

```
Audio::FParameterInterface::FOutput Metasound::Engine::OutputFormatPrivate::GetLowFrequencyOutput(const FName & InVertexName)
```

AST · строки 65–77

```
67 Возвращает { LOCTEXT("OutputFormatSurroundInterface_GeneratedLowFrequencyDisplayName", "Out Low Frequency"), LOCTEXT("OutputFormatSurroundInterface_GeneratedLowFrequencyDescription", "The resulting low frequency channel output audio."), GetMetasoundDataTypeName<FAudioBuffer>(), InVertexName, FText::GetEmpty(), // RequiredText EAudioParameterType::None, 103 }
```

<a id="sym-680174"></a>

## Metasound::Engine::OutputFormatPrivate::GetSideLeftOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundOutputFormatInterfaces.cpp, строка 79 · function

```
Audio::FParameterInterface::FOutput Metasound::Engine::OutputFormatPrivate::GetSideLeftOutput(const FName & InVertexName)
```

AST · строки 79–91

```
81 Возвращает { LOCTEXT("OutputFormatSurroundInterface_GeneratedSideLeftDisplayName", "Out Side Left"), LOCTEXT("OutputFormatSurroundInterface_GeneratedSideLeftDescription", "The resulting side left channel output audio."), GetMetasoundDataTypeName<FAudioBuffer>(), InVertexName, FText::GetEmpty(), // RequiredText EAudioParameterType::None, 104 }
```

<a id="sym-680175"></a>

## Metasound::Engine::OutputFormatPrivate::GetSideRightOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundOutputFormatInterfaces.cpp, строка 93 · function

```
Audio::FParameterInterface::FOutput Metasound::Engine::OutputFormatPrivate::GetSideRightOutput(const FName & InVertexName)
```

AST · строки 93–105

```
95 Возвращает { LOCTEXT("OutputFormatSurroundInterface_GeneratedSideRightDisplayName", "Out Side Right"), LOCTEXT("OutputFormatSurroundInterface_GeneratedSideRightDescription", "The resulting side right channel output audio."), GetMetasoundDataTypeName<FAudioBuffer>(), InVertexName, FText::GetEmpty(), // RequiredText EAudioParameterType::None, 105 }
```

<a id="sym-680176"></a>

## Metasound::Engine::OutputFormatPrivate::GetBackLeftOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundOutputFormatInterfaces.cpp, строка 107 · function

```
Audio::FParameterInterface::FOutput Metasound::Engine::OutputFormatPrivate::GetBackLeftOutput(const FName & InVertexName)
```

AST · строки 107–119

```
109 Возвращает { LOCTEXT("OutputFormatSurroundInterface_GeneratedBackLeftDisplayName", "Out Back Left"), LOCTEXT("OutputFormatSurroundInterface_GeneratedBackLeftDescription", "The resulting back left channel output audio."), GetMetasoundDataTypeName<FAudioBuffer>(), InVertexName, FText::GetEmpty(), // RequiredText EAudioParameterType::None, 106 }
```

<a id="sym-680177"></a>

## Metasound::Engine::OutputFormatPrivate::GetBackRightOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundOutputFormatInterfaces.cpp, строка 121 · function

```
Audio::FParameterInterface::FOutput Metasound::Engine::OutputFormatPrivate::GetBackRightOutput(const FName & InVertexName)
```

AST · строки 121–133

```
123 Возвращает { LOCTEXT("OutputFormatSurroundInterface_GeneratedBackRightDisplayName", "Out Back Right"), LOCTEXT("OutputFormatSurroundInterface_GeneratedBackRightDescription", "The resulting back right channel output audio."), GetMetasoundDataTypeName<FAudioBuffer>(), InVertexName, FText::GetEmpty(), // RequiredText EAudioParameterType::None, 107 }
```

<a id="sym-680178"></a>

## Metasound::Engine::OutputFormatPrivate::GetChannelAgnosticOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundOutputFormatInterfaces.cpp, строка 135 · function

```
Audio::FParameterInterface::FOutput Metasound::Engine::OutputFormatPrivate::GetChannelAgnosticOutput(const FName & InVertexName)
```

AST · строки 135–147

```
137 Возвращает { LOCTEXT("OutputFormatSurroundInterface_GeneratedChannelAgnosticDisplayName", "Out Channel Agnostic"), LOCTEXT("OutputFormatSurroundInterface_GeneratedChannelAgnosticDescription", "The resulting channel agnostic output audio."), GetMetasoundDataTypeName<FChannelAgnosticType>(), InVertexName, FText::GetEmpty(), // RequiredText EAudioParameterType::None, 107 }
```

<a id="sym-680179"></a>

## Metasound::Engine::OutputFormatPrivate::CreateUClassOptions

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundOutputFormatInterfaces.cpp, строка 149 · function

```
TArray<Audio::FParameterInterface::FClassOptions> Metasound::Engine::OutputFormatPrivate::CreateUClassOptions(bool bIsSourceDefault=false)
```

AST · строки 149–156

```
151 Возвращает { { UMetaSoundPatch::StaticClass()->GetClassPathName(), true /* bIsModifiable */, false /* bIsDefault */ }, { UMetaSoundSource::StaticClass()->GetClassPathName(), false /* bIsModifiable */, bIsSourceDefault } }
```

<a id="sym-680180"></a>

## Metasound::Engine::OutputFormatMonoInterface::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundOutputFormatInterfaces.cpp, строка 162 · function

```
const FMetasoundFrontendVersion & Metasound::Engine::OutputFormatMonoInterface::GetVersion()
```

Границы Ctags · строки 162–166

```
164 Объявляет — static const FMetasoundFrontendVersion Version = { AUDIO_PARAMETER_INTERFACE_NAMESPACE, { 1, 0 } };
165 Возвращает Version
```

<a id="sym-680181"></a>

## Metasound::Engine::OutputFormatMonoInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundOutputFormatInterfaces.cpp, строка 173 · function

```
Audio::FParameterInterfacePtr Metasound::Engine::OutputFormatMonoInterface::CreateInterface(const UClass & InClass)
```

Возвращает результат CreateInterface без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает CreateInterface()
```

<a id="sym-680182"></a>

## Metasound::Engine::OutputFormatMonoInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundOutputFormatInterfaces.cpp, строка 178 · function

```
Audio::FParameterInterfacePtr Metasound::Engine::OutputFormatMonoInterface::CreateInterface()
```

AST · строки 178–206

```
180 Операция — struct FInterface : public Audio::FParameterInterface { FInterface() : FParameterInterface(OutputFormatMonoInterface::GetVersion().Name, OutputFormatMonoInterface::GetVersion().Number.ToInterfaceVersion()) { using namespace OutputFormatPrivate; constexpr bool bIsSourceDefault = true; UClassOptions = CreateUClassOptions(bIsSourceDefault); Outputs = { { LOCTEXT("GeneratedAudioDisplayName", "Out Mono"), LOCTEXT("GeneratedAudioDescription", "The resulting mono output."), GetMetasoundDataTypeName<FAudioBuffer>(), Outputs::MonoOut, FText::GetEmpty(), // RequiredText EAudioParameterType::None, 100 } }; } }
205 Возвращает MakeShared<FInterface>()
```

<a id="sym-680183"></a>

## Metasound::Engine::OutputFormatMonoInterface::CreateInterface::FInterface::FInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundOutputFormatInterfaces.cpp, строка 182 · function

```
Metasound::Engine::OutputFormatMonoInterface::CreateInterface::FInterface::FInterface()
```

AST · строки 182–202

```
183 Инициализирует — : FParameterInterface(OutputFormatMonoInterface::GetVersion().Name, OutputFormatMonoInterface::GetVersion().Number.ToInterfaceVersion())
185 Объявляет — using namespace OutputFormatPrivate;
187 Объявляет — constexpr bool bIsSourceDefault = true;
188 Записывает в UClassOptions значение CreateUClassOptions(bIsSourceDefault)
190 Записывает в Outputs значение { { LOCTEXT("GeneratedAudioDisplayName", "Out Mono"), LOCTEXT("GeneratedAudioDescription", "The resulting mono output."), GetMetasoundDataTypeName<FAudioBuffer>(), Outputs::MonoOut, FText::GetEmpty(), // RequiredText EAudioParameterType::None, 100 } }
```

<a id="sym-680184"></a>

## Metasound::Engine::OutputFormatStereoInterface::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundOutputFormatInterfaces.cpp, строка 213 · function

```
const FMetasoundFrontendVersion & Metasound::Engine::OutputFormatStereoInterface::GetVersion()
```

Границы Ctags · строки 213–217

```
215 Объявляет — static const FMetasoundFrontendVersion Version = { AUDIO_PARAMETER_INTERFACE_NAMESPACE, { 1, 0 } };
216 Возвращает Version
```

<a id="sym-680185"></a>

## Metasound::Engine::OutputFormatStereoInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundOutputFormatInterfaces.cpp, строка 225 · function

```
Audio::FParameterInterfacePtr Metasound::Engine::OutputFormatStereoInterface::CreateInterface(const UClass & InClass)
```

Возвращает результат CreateInterface без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–228

```
227 Возвращает CreateInterface()
```

<a id="sym-680186"></a>

## Metasound::Engine::OutputFormatStereoInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundOutputFormatInterfaces.cpp, строка 230 · function

```
Audio::FParameterInterfacePtr Metasound::Engine::OutputFormatStereoInterface::CreateInterface()
```

AST · строки 230–266

```
232 Операция — struct FInterface : public Audio::FParameterInterface { FInterface() : FParameterInterface(OutputFormatStereoInterface::GetVersion().Name, OutputFormatStereoInterface::GetVersion().Number.ToInterfaceVersion()) { using namespace OutputFormatPrivate; UClassOptions = CreateUClassOptions(); Outputs = { { LOCTEXT("OutputFormatStereoInterface_GeneratedLeftDisplayName", "Out Left"), LOCTEXT("OutputFormatStereoInterface_GeneratedLeftDescription", "The resulting left channel output audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Outputs::LeftOut, FText::GetEmpty(), // RequiredText EAudioParameterType::None, 100 // Sort order }, { LOCTEXT("OutputFormatStereoInterface_GeneratedRightDisplayName", "Out Right"), LOCTEXT("OutputFormatStereoInterface_GeneratedRightDescription", "The resulting right channel output audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Outputs::RightOut, FText::GetEmpty(), // RequiredText EAudioParameterType::None, 101 // Sort order } }; } }
265 Возвращает MakeShared<FInterface>()
```

<a id="sym-680187"></a>

## Metasound::Engine::OutputFormatStereoInterface::CreateInterface::FInterface::FInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundOutputFormatInterfaces.cpp, строка 234 · function

```
Metasound::Engine::OutputFormatStereoInterface::CreateInterface::FInterface::FInterface()
```

AST · строки 234–262

```
235 Инициализирует — : FParameterInterface(OutputFormatStereoInterface::GetVersion().Name, OutputFormatStereoInterface::GetVersion().Number.ToInterfaceVersion())
237 Объявляет — using namespace OutputFormatPrivate;
239 Записывает в UClassOptions значение CreateUClassOptions()
241 Записывает в Outputs значение { { LOCTEXT("OutputFormatStereoInterface_GeneratedLeftDisplayName", "Out Left"), LOCTEXT("OutputFormatStereoInterface_GeneratedLeftDescription", "The resulting left channel output audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Outputs::LeftOut, FText::GetEmpty(), // RequiredText EAudioParameterType::None, 100 // Sort order }, { LOCTEXT("OutputFormatStereoInterface_GeneratedRightDisplayName", "Out Right"), LOCTEXT("OutputFormatStereoInterface_GeneratedRightDescription", "The resulting right channel output audio."), GetMetasoundDataTypeName<FAudioBuffer>(), Outputs::RightOut, FText::GetEmpty(), // RequiredText EAudioParameterType::None, 101 // Sort order } }
```

<a id="sym-680188"></a>

## Metasound::Engine::OutputFormatQuadInterface::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundOutputFormatInterfaces.cpp, строка 273 · function

```
const FMetasoundFrontendVersion & Metasound::Engine::OutputFormatQuadInterface::GetVersion()
```

Границы Ctags · строки 273–277

```
275 Объявляет — static const FMetasoundFrontendVersion Version = { AUDIO_PARAMETER_INTERFACE_NAMESPACE, { 1, 0 } };
276 Возвращает Version
```

<a id="sym-680189"></a>

## Metasound::Engine::OutputFormatQuadInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundOutputFormatInterfaces.cpp, строка 287 · function

```
Audio::FParameterInterfacePtr Metasound::Engine::OutputFormatQuadInterface::CreateInterface(const UClass & InClass)
```

Возвращает результат CreateInterface без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–290

```
289 Возвращает CreateInterface()
```

<a id="sym-680190"></a>

## Metasound::Engine::OutputFormatQuadInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundOutputFormatInterfaces.cpp, строка 292 · function

```
Audio::FParameterInterfacePtr Metasound::Engine::OutputFormatQuadInterface::CreateInterface()
```

AST · строки 292–314

```
294 Операция — struct FInterface : public Audio::FParameterInterface { FInterface() : FParameterInterface(OutputFormatQuadInterface::GetVersion().Name, OutputFormatQuadInterface::GetVersion().Number.ToInterfaceVersion()) { using namespace OutputFormatPrivate; UClassOptions = CreateUClassOptions(); Outputs = { GetFrontLeftOutput(Outputs::FrontLeftOut), GetFrontRightOutput(Outputs::FrontRightOut), GetSideLeftOutput(Outputs::SideLeftOut), GetSideRightOutput(Outputs::SideRightOut) }; } }
313 Возвращает MakeShared<FInterface>()
```

<a id="sym-680191"></a>

## Metasound::Engine::OutputFormatQuadInterface::CreateInterface::FInterface::FInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundOutputFormatInterfaces.cpp, строка 296 · function

```
Metasound::Engine::OutputFormatQuadInterface::CreateInterface::FInterface::FInterface()
```

AST · строки 296–310

```
297 Инициализирует — : FParameterInterface(OutputFormatQuadInterface::GetVersion().Name, OutputFormatQuadInterface::GetVersion().Number.ToInterfaceVersion())
299 Объявляет — using namespace OutputFormatPrivate;
301 Записывает в UClassOptions значение CreateUClassOptions()
303 Записывает в Outputs значение { GetFrontLeftOutput(Outputs::FrontLeftOut), GetFrontRightOutput(Outputs::FrontRightOut), GetSideLeftOutput(Outputs::SideLeftOut), GetSideRightOutput(Outputs::SideRightOut) }
```

<a id="sym-680192"></a>

## Metasound::Engine::OutputFormatFiveDotOneInterface::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundOutputFormatInterfaces.cpp, строка 321 · function

```
const FMetasoundFrontendVersion & Metasound::Engine::OutputFormatFiveDotOneInterface::GetVersion()
```

Границы Ctags · строки 321–325

```
323 Объявляет — static const FMetasoundFrontendVersion Version = { AUDIO_PARAMETER_INTERFACE_NAMESPACE, { 1, 0 } };
324 Возвращает Version
```

<a id="sym-680193"></a>

## Metasound::Engine::OutputFormatFiveDotOneInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundOutputFormatInterfaces.cpp, строка 337 · function

```
Audio::FParameterInterfacePtr Metasound::Engine::OutputFormatFiveDotOneInterface::CreateInterface(const UClass & InClass)
```

Возвращает результат CreateInterface без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–340

```
339 Возвращает CreateInterface()
```

<a id="sym-680194"></a>

## Metasound::Engine::OutputFormatFiveDotOneInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundOutputFormatInterfaces.cpp, строка 342 · function

```
Audio::FParameterInterfacePtr Metasound::Engine::OutputFormatFiveDotOneInterface::CreateInterface()
```

AST · строки 342–366

```
344 Операция — struct FInterface : public Audio::FParameterInterface { FInterface() : FParameterInterface(OutputFormatFiveDotOneInterface::GetVersion().Name, OutputFormatFiveDotOneInterface::GetVersion().Number.ToInterfaceVersion()) { using namespace OutputFormatPrivate; UClassOptions = CreateUClassOptions(); Outputs = { GetFrontLeftOutput(Outputs::FrontLeftOut), GetFrontRightOutput(Outputs::FrontRightOut), GetFrontCenterOutput(Outputs::FrontCenterOut), GetLowFrequencyOutput(Outputs::LowFrequencyOut), GetSideLeftOutput(Outputs::SideLeftOut), GetSideRightOutput(Outputs::SideRightOut) }; } }
365 Возвращает MakeShared<FInterface>()
```

<a id="sym-680195"></a>

## Metasound::Engine::OutputFormatFiveDotOneInterface::CreateInterface::FInterface::FInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundOutputFormatInterfaces.cpp, строка 346 · function

```
Metasound::Engine::OutputFormatFiveDotOneInterface::CreateInterface::FInterface::FInterface()
```

AST · строки 346–362

```
347 Инициализирует — : FParameterInterface(OutputFormatFiveDotOneInterface::GetVersion().Name, OutputFormatFiveDotOneInterface::GetVersion().Number.ToInterfaceVersion())
349 Объявляет — using namespace OutputFormatPrivate;
351 Записывает в UClassOptions значение CreateUClassOptions()
353 Записывает в Outputs значение { GetFrontLeftOutput(Outputs::FrontLeftOut), GetFrontRightOutput(Outputs::FrontRightOut), GetFrontCenterOutput(Outputs::FrontCenterOut), GetLowFrequencyOutput(Outputs::LowFrequencyOut), GetSideLeftOutput(Outputs::SideLeftOut), GetSideRightOutput(Outputs::SideRightOut) }
```

<a id="sym-680196"></a>

## Metasound::Engine::OutputFormatSevenDotOneInterface::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundOutputFormatInterfaces.cpp, строка 373 · function

```
const FMetasoundFrontendVersion & Metasound::Engine::OutputFormatSevenDotOneInterface::GetVersion()
```

Границы Ctags · строки 373–377

```
375 Объявляет — static const FMetasoundFrontendVersion Version = { AUDIO_PARAMETER_INTERFACE_NAMESPACE, { 1, 0 } };
376 Возвращает Version
```

<a id="sym-680197"></a>

## Metasound::Engine::OutputFormatSevenDotOneInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundOutputFormatInterfaces.cpp, строка 391 · function

```
Audio::FParameterInterfacePtr Metasound::Engine::OutputFormatSevenDotOneInterface::CreateInterface(const UClass & InClass)
```

Возвращает результат CreateInterface без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–394

```
393 Возвращает CreateInterface()
```

<a id="sym-680198"></a>

## Metasound::Engine::OutputFormatSevenDotOneInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundOutputFormatInterfaces.cpp, строка 396 · function

```
Audio::FParameterInterfacePtr Metasound::Engine::OutputFormatSevenDotOneInterface::CreateInterface()
```

AST · строки 396–422

```
398 Операция — struct FInterface : public Audio::FParameterInterface { FInterface() : FParameterInterface(OutputFormatSevenDotOneInterface::GetVersion().Name, OutputFormatSevenDotOneInterface::GetVersion().Number.ToInterfaceVersion()) { using namespace OutputFormatPrivate; UClassOptions = CreateUClassOptions(); Outputs = { GetFrontLeftOutput(Outputs::FrontLeftOut), GetFrontRightOutput(Outputs::FrontRightOut), GetFrontCenterOutput(Outputs::FrontCenterOut), GetLowFrequencyOutput(Outputs::LowFrequencyOut), GetSideLeftOutput(Outputs::SideLeftOut), GetSideRightOutput(Outputs::SideRightOut), GetBackLeftOutput(Outputs::BackLeftOut), GetBackRightOutput(Outputs::BackRightOut) }; } }
421 Возвращает MakeShared<FInterface>()
```

<a id="sym-680199"></a>

## Metasound::Engine::OutputFormatSevenDotOneInterface::CreateInterface::FInterface::FInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundOutputFormatInterfaces.cpp, строка 400 · function

```
Metasound::Engine::OutputFormatSevenDotOneInterface::CreateInterface::FInterface::FInterface()
```

AST · строки 400–418

```
401 Инициализирует — : FParameterInterface(OutputFormatSevenDotOneInterface::GetVersion().Name, OutputFormatSevenDotOneInterface::GetVersion().Number.ToInterfaceVersion())
403 Объявляет — using namespace OutputFormatPrivate;
405 Записывает в UClassOptions значение CreateUClassOptions()
407 Записывает в Outputs значение { GetFrontLeftOutput(Outputs::FrontLeftOut), GetFrontRightOutput(Outputs::FrontRightOut), GetFrontCenterOutput(Outputs::FrontCenterOut), GetLowFrequencyOutput(Outputs::LowFrequencyOut), GetSideLeftOutput(Outputs::SideLeftOut), GetSideRightOutput(Outputs::SideRightOut), GetBackLeftOutput(Outputs::BackLeftOut), GetBackRightOutput(Outputs::BackRightOut) }
```

<a id="sym-680200"></a>

## Metasound::Engine::OutputFormatChannelAgnosticInterface::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundOutputFormatInterfaces.cpp, строка 430 · function

```
const FMetasoundFrontendVersion & Metasound::Engine::OutputFormatChannelAgnosticInterface::GetVersion()
```

Границы Ctags · строки 430–434

```
432 Объявляет — static const FMetasoundFrontendVersion Version = { AUDIO_PARAMETER_INTERFACE_NAMESPACE, { 1, 0 } };
433 Возвращает Version
```

<a id="sym-680201"></a>

## Metasound::Engine::OutputFormatChannelAgnosticInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundOutputFormatInterfaces.cpp, строка 441 · function

```
Audio::FParameterInterfacePtr Metasound::Engine::OutputFormatChannelAgnosticInterface::CreateInterface()
```

AST · строки 441–460

```
443 Операция — struct FInterface : public Audio::FParameterInterface { FInterface() : FParameterInterface(OutputFormatChannelAgnosticInterface::GetVersion().Name, OutputFormatChannelAgnosticInterface::GetVersion().Number.ToInterfaceVersion()) { using namespace OutputFormatPrivate; UClassOptions = CreateUClassOptions(); Outputs = { GetChannelAgnosticOutput(Outputs::CatOut), }; } }
459 Возвращает MakeShared<FInterface>()
```

<a id="sym-680202"></a>

## Metasound::Engine::OutputFormatChannelAgnosticInterface::CreateInterface::FInterface::FInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundOutputFormatInterfaces.cpp, строка 445 · function

```
Metasound::Engine::OutputFormatChannelAgnosticInterface::CreateInterface::FInterface::FInterface()
```

AST · строки 445–456

```
446 Инициализирует — : FParameterInterface(OutputFormatChannelAgnosticInterface::GetVersion().Name, OutputFormatChannelAgnosticInterface::GetVersion().Number.ToInterfaceVersion())
448 Объявляет — using namespace OutputFormatPrivate;
450 Записывает в UClassOptions значение CreateUClassOptions()
452 Записывает в Outputs значение { GetChannelAgnosticOutput(Outputs::CatOut), }
```

<a id="sym-680203"></a>

## Metasound::Engine::GetOutputAudioFormatInfo

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundOutputFormatInterfaces.cpp, строка 464 · function

```
const FOutputAudioFormatInfoMap & Metasound::Engine::GetOutputAudioFormatInfo()
```

Границы Ctags · строки 464–550

```
466 Объявляет — auto CreateFormatInfoMap = []() { FOutputAudioFormatInfoMap Map { { EMetaSoundOutputAudioFormat::Mono, { OutputFormatMonoInterface::GetVersion(), { OutputFormatMonoInterface::Outputs::MonoOut } } }, { EMetaSoundOutputAudioFormat::Stereo, { OutputFormatStereoInterface::GetVersion(), { OutputFormatStereoInterface::Outputs::LeftOut, OutputFormatStereoInterface::Outputs::RightOut } } }, { EMetaSoundOutputAudioFormat::Quad, { OutputFormatQuadInterface::GetVersion(), { OutputFormatQuadInterface::Outputs::FrontLeftOut, OutputFormatQuadInterface::Outputs::FrontRightOut, OutputFormatQuadInterface::Outputs::SideLeftOut, OutputFormatQuadInterface::Outputs::SideRightOut } } }, { EMetaSoundOutputAudioFormat::FiveDotOne, { OutputFormatFiveDotOneInterface::GetVersion(), { OutputFormatFiveDotOneInterface::Outputs::FrontLeftOut, OutputFormatFiveDotOneInterface::Outputs::FrontRightOut, OutputFormatFiveDotOneInterface::Outputs::FrontCenterOut, OutputFormatFiveDotOneInterface::Outputs::LowFrequencyOut, OutputFormatFiveDotOneInterface::Outputs::SideLeftOut, OutputFormatFiveDotOneInterface::Outputs::SideRightOut } } }, { EMetaSoundOutputAudioFormat::SevenDotOne, { OutputFormatSevenDotOneInterface::GetVersion(), { OutputFormatSevenDotOneInterface::Outputs::FrontLeftOut, OutputFormatSevenDotOneInterface::Outputs::FrontRightOut, OutputFormatSevenDotOneInterface::Outputs::FrontCenterOut, OutputFormatSevenDotOneInterface::Outputs::LowFrequencyOut, OutputFormatSevenDotOneInterface::Outputs::SideLeftOut, OutputFormatSevenDotOneInterface::Outputs::SideRightOut, OutputFormatSevenDotOneInterface::Outputs::BackLeftOut, OutputFormatSevenDotOneInterface::Outputs::BackRightOut } } } }; // Only include CAT output format when MetasoundExperimental plugin is enabled. if (IPluginManager::Get().FindEnabledPlugin(TEXT("MetasoundExperimental"))) { Map.Add(EMetaSoundOutputAudioFormat::ChannelAgnostic, { OutputFormatChannelAgnosticInterface::GetVersion(), { OutputFormatChannelAgnosticInterface::Outputs::CatOut, } }); } return Map; };
548 Объявляет — static const FOutputAudioFormatInfoMap Map = CreateFormatInfoMap();
549 Возвращает Map
```

<a id="sym-680204"></a>

## Metasound::Engine::GetOutputAudioFormatInfo::__anon726109590102

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Interfaces/MetasoundOutputFormatInterfaces.cpp, строка 467 · function

```
Metasound::Engine::GetOutputAudioFormatInfo::__anon726109590102()
```

Лямбда AST · строки 467–546

```
466 Захват лямбды — []
468 Объявляет — FOutputAudioFormatInfoMap Map { { EMetaSoundOutputAudioFormat::Mono, { OutputFormatMonoInterface::GetVersion(), { OutputFormatMonoInterface::Outputs::MonoOut } } }, { EMetaSoundOutputAudioFormat::Stereo, { OutputFormatStereoInterface::GetVersion(), { OutputFormatStereoInterface::Outputs::LeftOut, OutputFormatStereoInterface::Outputs::RightOut } } }, { EMetaSoundOutputAudioFormat::Quad, { OutputFormatQuadInterface::GetVersion(), { OutputFormatQuadInterface::Outputs::FrontLeftOut, OutputFormatQuadInterface::Outputs::FrontRightOut, OutputFormatQuadInterface::Outputs::SideLeftOut, OutputFormatQuadInterface::Outputs::SideRightOut } } }, { EMetaSoundOutputAudioFormat::FiveDotOne, { OutputFormatFiveDotOneInterface::GetVersion(), { OutputFormatFiveDotOneInterface::Outputs::FrontLeftOut, OutputFormatFiveDotOneInterface::Outputs::FrontRightOut, OutputFormatFiveDotOneInterface::Outputs::FrontCenterOut, OutputFormatFiveDotOneInterface::Outputs::LowFrequencyOut, OutputFormatFiveDotOneInterface::Outputs::SideLeftOut, OutputFormatFiveDotOneInterface::Outputs::SideRightOut } } }, { EMetaSoundOutputAudioFormat::SevenDotOne, { OutputFormatSevenDotOneInterface::GetVersion(), { OutputFormatSevenDotOneInterface::Outputs::FrontLeftOut, OutputFormatSevenDotOneInterface::Outputs::FrontRightOut, OutputFormatSevenDotOneInterface::Outputs::FrontCenterOut, OutputFormatSevenDotOneInterface::Outputs::LowFrequencyOut, OutputFormatSevenDotOneInterface::Outputs::SideLeftOut, OutputFormatSevenDotOneInterface::Outputs::SideRightOut, OutputFormatSevenDotOneInterface::Outputs::BackLeftOut, OutputFormatSevenDotOneInterface::Outputs::BackRightOut } } } };
534 Если (IPluginManager::Get().FindEnabledPlugin(TEXT("MetasoundExperimental")))
536   Вызывает Map.Add(EMetaSoundOutputAudioFormat::ChannelAgnostic, { OutputFormatChannelAgnosticInterface::GetVersion(), { OutputFormatChannelAgnosticInterface::Outputs::CatOut, } })
545 Возвращает Map
```

<a id="sym-680205"></a>

## Metasound::MetasoundPrivate::GetInitRegistrationOptions

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Metasound.cpp, строка 51 · function

```
Frontend::FMetaSoundAssetRegistrationOptions Metasound::MetasoundPrivate::GetInitRegistrationOptions()
```

AST · строки 51–67

```
53 Объявляет — Frontend::FMetaSoundAssetRegistrationOptions RegOptions;
54 Записывает в RegOptions.bForceReregister значение false
55 Ветка препроцессора — #if !WITH_EDITOR
58   Записывает в RegOptions.bAutoUpdate значение false
60 Если (const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>())
62   Записывает в RegOptions.bAutoUpdateLogWarningOnDroppedConnection значение Settings->bAutoUpdateLogWarningOnDroppedConnection
63   Записывает в RegOptions.PageOrder значение Settings->GetPageOrder()
66 Возвращает RegOptions
```

<a id="sym-680206"></a>

## UMetasoundEditorGraphBase::GetHighestMessageSeverity

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Metasound.cpp, строка 70 · function

```
int32 UMetasoundEditorGraphBase::GetHighestMessageSeverity() const
```

AST · строки 70–84

```
72 Объявляет — int32 HighestMessageSeverity = EMessageSeverity::Info;
74 Перебор — for (const UEdGraphNode* Node : Nodes)
77   Если (Node->ErrorType < HighestMessageSeverity)
79     Записывает в HighestMessageSeverity значение Node->ErrorType
83 Возвращает HighestMessageSeverity
```

<a id="sym-680207"></a>

## UMetaSoundPatch::UMetaSoundPatch

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Metasound.cpp, строка 86 · function

```
UMetaSoundPatch::UMetaSoundPatch(const FObjectInitializer & ObjectInitializer)
```

AST · строки 86–95

```
87 Инициализирует — : Super(ObjectInitializer) , FMetasoundAssetBase()
94 Записывает в RootMetaSoundDocument.RootGraph.ID значение FGuid(0x4d657461, 0x536f756e, 0x64506174, 0x63680000)
```

<a id="sym-680208"></a>

## UMetaSoundPatch::GetDocumentAccessPtr

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Metasound.cpp, строка 97 · function

```
Metasound::Frontend::FDocumentAccessPtr UMetaSoundPatch::GetDocumentAccessPtr(bool bReloadBuilder)
```

AST · строки 97–114

```
99 Объявляет — using namespace Metasound::Frontend;
103 Если (bReloadBuilder)
105   Если (IDocumentBuilderRegistry* BuilderRegistry = IDocumentBuilderRegistry::Get())
107     Вызывает BuilderRegistry->ReloadBuilder(RootMetaSoundDocument.RootGraph.Metadata.GetClassName())
113 Возвращает MakeAccessPtr<FDocumentAccessPtr>(RootMetaSoundDocument.AccessPoint, RootMetaSoundDocument)
```

<a id="sym-680209"></a>

## UMetaSoundPatch::GetDocumentConstAccessPtr

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Metasound.cpp, строка 116 · function

```
Metasound::Frontend::FConstDocumentAccessPtr UMetaSoundPatch::GetDocumentConstAccessPtr() const
```

AST · строки 116–122

```
118 Объявляет — using namespace Metasound::Frontend;
121 Возвращает MakeAccessPtr<FConstDocumentAccessPtr>(RootMetaSoundDocument.AccessPoint, RootMetaSoundDocument)
```

<a id="sym-680210"></a>

## UMetaSoundPatch::GetBaseMetaSoundUClass

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Metasound.cpp, строка 124 · function

```
const UClass & UMetaSoundPatch::GetBaseMetaSoundUClass() const
```

Границы Ctags · строки 124–127

```
126 Возвращает *UMetaSoundPatch::StaticClass()
```

<a id="sym-680211"></a>

## UMetaSoundPatch::GetBuilderUClass

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Metasound.cpp, строка 129 · function

```
const UClass & UMetaSoundPatch::GetBuilderUClass() const
```

Границы Ctags · строки 129–132

```
131 Возвращает *UMetaSoundPatchBuilder::StaticClass()
```

<a id="sym-680212"></a>

## UMetaSoundPatch::GetConstDocument

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Metasound.cpp, строка 134 · function

```
const FMetasoundFrontendDocument & UMetaSoundPatch::GetConstDocument() const
```

Границы Ctags · строки 134–137

```
136 Возвращает RootMetaSoundDocument
```

<a id="sym-680213"></a>

## UMetaSoundPatch::GetDefaultAccessFlags

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Metasound.cpp, строка 139 · function

```
EMetasoundFrontendClassAccessFlags UMetaSoundPatch::GetDefaultAccessFlags() const
```

AST · строки 139–142

```
141 Возвращает EMetasoundFrontendClassAccessFlags::Referenceable
```

<a id="sym-680214"></a>

## UMetaSoundPatch::PreDuplicate

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Metasound.cpp, строка 145 · function

```
void UMetaSoundPatch::PreDuplicate(FObjectDuplicationParameters & DupParams)
```

AST · строки 145–149

```
147 Вызывает Super::PreDuplicate(DupParams)
148 Вызывает Metasound::Engine::FAssetHelper::PreDuplicate(this, DupParams)
```

<a id="sym-680215"></a>

## UMetaSoundPatch::PostDuplicate

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Metasound.cpp, строка 151 · function

```
void UMetaSoundPatch::PostDuplicate(EDuplicateMode::Type InDuplicateMode)
```

AST · строки 151–156

```
153 Вызывает Super::PostDuplicate(InDuplicateMode)
155 Вызывает Metasound::Engine::FAssetHelper::PostDuplicate(this, InDuplicateMode)
```

<a id="sym-680216"></a>

## UMetaSoundPatch::PostEditUndo

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Metasound.cpp, строка 158 · function

```
void UMetaSoundPatch::PostEditUndo()
```

AST · строки 158–164

```
160 Вызывает Super::PostEditUndo()
162 Объявляет — TScriptInterface<IMetaSoundDocumentInterface> DocInterface(this);
163 Вызывает Metasound::Engine::FAssetHelper::PostEditUndo(DocInterface)
```

<a id="sym-680217"></a>

## UMetaSoundPatch::IsDataValid

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Metasound.cpp, строка 166 · function

```
EDataValidationResult UMetaSoundPatch::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 166–170

```
168 Объявляет — const EDataValidationResult Result = Metasound::Engine::FAssetHelper::IsDataValid(*this, RootMetaSoundDocument, Context);
169 Возвращает CombineDataValidationResults(Result, Super::IsDataValid(Context))
```

<a id="sym-680218"></a>

## UMetaSoundPatch::BeginDestroy

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Metasound.cpp, строка 174 · function

```
void UMetaSoundPatch::BeginDestroy()
```

AST · строки 174–178

```
176 Вызывает OnNotifyBeginDestroy()
177 Вызывает Super::BeginDestroy()
```

<a id="sym-680219"></a>

## UMetaSoundPatch::PreSave

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Metasound.cpp, строка 180 · function

```
void UMetaSoundPatch::PreSave(FObjectPreSaveContext InSaveContext)
```

AST · строки 180–184

```
182 Вызывает Super::PreSave(InSaveContext)
183 Вызывает Metasound::Engine::FAssetHelper::PreSaveAsset(*this, InSaveContext)
```

<a id="sym-680220"></a>

## UMetaSoundPatch::Serialize

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Metasound.cpp, строка 186 · function

```
void UMetaSoundPatch::Serialize(FArchive & InArchive)
```

AST · строки 186–190

```
188 Вызывает Super::Serialize(InArchive)
189 Вызывает Metasound::Engine::FAssetHelper::SerializeToArchive(*this, InArchive)
```

<a id="sym-680221"></a>

## UMetaSoundPatch::MigrateEditorGraph

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Metasound.cpp, строка 193 · function

```
void UMetaSoundPatch::MigrateEditorGraph(FMetaSoundFrontendDocumentBuilder & OutBuilder)
```

AST с фрагментами · строки 193–202

```
195 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
201 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-680222"></a>

## UMetaSoundPatch::GetGraph

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Metasound.cpp, строка 204 · function

```
UEdGraph * UMetaSoundPatch::GetGraph() const
```

AST · строки 204–207

```
206 Возвращает EditorGraph
```

<a id="sym-680223"></a>

## UMetaSoundPatch::GetGraphChecked

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Metasound.cpp, строка 209 · function

```
UEdGraph & UMetaSoundPatch::GetGraphChecked() const
```

Границы Ctags · строки 209–213

```
211 Вызывает check(EditorGraph)
212 Возвращает *EditorGraph
```

<a id="sym-680224"></a>

## UMetaSoundPatch::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Metasound.cpp, строка 214 · function

```
FText UMetaSoundPatch::GetDisplayName() const
```

AST · строки 214–218

```
216 Объявляет — FString TypeName = UMetaSoundPatch::StaticClass()->GetName();
217 Возвращает FMetasoundAssetBase::GetDisplayName(MoveTemp(TypeName))
```

<a id="sym-680225"></a>

## UMetaSoundPatch::GetAssetRegistryTags

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Metasound.cpp, строка 221 · function

```
void UMetaSoundPatch::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 221–225

```
223 Вызывает Super::GetAssetRegistryTags(Context)
224 Вызывает Metasound::Engine::FAssetHelper::GetAssetRegistryTags(this, Context)
```

<a id="sym-680226"></a>

## UMetaSoundPatch::GetAssetPathChecked

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Metasound.cpp, строка 227 · function

```
FTopLevelAssetPath UMetaSoundPatch::GetAssetPathChecked() const
```

Возвращает результат Metasound::Engine::FAssetHelper::GetAssetPathChecked с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает Metasound::Engine::FAssetHelper::GetAssetPathChecked(*this)
```

<a id="sym-680227"></a>

## UMetaSoundPatch::PostLoad

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Metasound.cpp, строка 232 · function

```
void UMetaSoundPatch::PostLoad()
```

AST с фрагментами · строки 232–241

```
234 Вызывает Super::PostLoad()
236 Ветка препроцессора — #if WITH_EDITORONLY_DATA
237   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Metasound::Engine::FAssetHelper::PostLoad(*this, ReferenceAssetClassCache);
239   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-680228"></a>

## UMetaSoundPatch::SetReferencedAssets

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Metasound.cpp, строка 244 · function

```
void UMetaSoundPatch::SetReferencedAssets(TSet<Metasound::Frontend::IMetaSoundAssetManager::FAssetRef> && InAssetRefs)
```

AST · строки 244–247

```
246 Вызывает Metasound::Engine::FAssetHelper::SetReferencedAssets(*this, MoveTemp(InAssetRefs))
```

<a id="sym-680229"></a>

## UMetaSoundPatch::CreateProxyData

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Metasound.cpp, строка 250 · function

```
TSharedPtr<Audio::IProxyData> UMetaSoundPatch::CreateProxyData(const Audio::FProxyDataInitParams & InitParams)
```

AST · строки 250–259

```
252 Если (!IsRegistered())
255   Вызывает UpdateAndRegisterForExecution(Metasound::MetasoundPrivate::GetInitRegistrationOptions())
258 Возвращает FMetasoundAssetBase::CreateProxyData(InitParams)
```

<a id="sym-680230"></a>

## UMetaSoundPatch::GetReferencedAssets

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Metasound.cpp, строка 261 · function

```
TArray<FMetasoundAssetBase * > UMetaSoundPatch::GetReferencedAssets() const
```

Возвращает результат Metasound::Engine::FAssetHelper::GetReferencedAssets с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает Metasound::Engine::FAssetHelper::GetReferencedAssets(*this)
```

<a id="sym-680231"></a>

## UMetaSoundPatch::OnAsyncReferencedAssetsLoaded

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Metasound.cpp, строка 267 · function

```
void UMetaSoundPatch::OnAsyncReferencedAssetsLoaded(const TArray<FMetasoundAssetBase * > & InAsyncReferences)
```

Передаёт управление Metasound::Engine::FAssetHelper::OnAsyncReferencedAssetsLoaded с аргументами *this, InAsyncReferences. Сам вызов записан как отдельная инструкция.

AST · строки 267–270

```
269 Вызывает Metasound::Engine::FAssetHelper::OnAsyncReferencedAssetsLoaded(*this, InAsyncReferences)
```

<a id="sym-680232"></a>

## UMetaSoundPatch::IsActivelyBuilding

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Metasound.cpp, строка 273 · function

```
bool UMetaSoundPatch::IsActivelyBuilding() const
```

AST · строки 273–276

```
275 Возвращает bIsBuilderActive
```

<a id="sym-680233"></a>

## UMetaSoundPatch::OnBeginActiveBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Metasound.cpp, строка 278 · function

```
void UMetaSoundPatch::OnBeginActiveBuilder()
```

AST с фрагментами · строки 278–299

```
280 Объявляет — using namespace Metasound::Frontend;
282 Если (bIsBuilderActive)
284   Вызывает UE_LOGF(LogMetaSound, Error, "OnBeginActiveBuilder() call while prior builder is still active. This may indicate that multiple builders are attempting to modify the MetaSound %ls concurrently.", *GetOwningAssetName())
292 Объявляет — const FGraphRegistryKey GraphKey = GetGraphRegistryKey();
293 Если (GraphKey.IsValid())
295   Вызывает FMetasoundFrontendRegistryContainer::Get()->WaitForAsyncGraphRegistration(GraphKey)
298 Записывает в bIsBuilderActive значение true
```

<a id="sym-680234"></a>

## UMetaSoundPatch::OnFinishActiveBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/Metasound.cpp, строка 301 · function

```
void UMetaSoundPatch::OnFinishActiveBuilder()
```

Выполняет присваивание bIsBuilderActive из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 301–304

```
303 Записывает в bIsBuilderActive значение false
```

<a id="sym-680235"></a>

## Metasound::Engine::AssetSubsystemPrivate::RemoveClassInfo

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 40 · function

```
bool Metasound::Engine::AssetSubsystemPrivate::RemoveClassInfo(Frontend::IMetaSoundAssetTransactor & Transactor,FCriticalSection & MapCritSec,FAssetClassInfoMap & Map,const FMetaSoundAssetKey & AssetKey,const FTopLevelAssetPath & InAssetPath)
```

AST · строки 40–80

```
42 Объявляет — using namespace Frontend;
44 Объявляет — FScopeLock Lock(&MapCritSec);
45 Если (TArray<FMetaSoundAssetClassInfo>* AssetInfoArray = Map.Find(AssetKey))
47   Объявляет — auto ComparePaths = [&InAssetPath](const FMetaSoundAssetClassInfo& ClassInfo) { // Compare full paths if valid if (ClassInfo.AssetPath.IsValid() && InAssetPath.IsValid()) { return ClassInfo.AssetPath == InAssetPath; } // Package names are stripped on destruction, so only asset name is reliable return ClassInfo.AssetPath.GetAssetName() == InAssetPath.GetAssetName(); };
58   Объявляет — const int32 NumRemoved = AssetInfoArray->RemoveAllSwap(ComparePaths, EAllowShrinking::No);
59   Если (NumRemoved > 0)
61     Если (NumRemoved > 1 && InAssetPath.GetPackageName().IsNone())
63       Вызывает UE_LOGF(LogMetaSound, Display, "MetaSoundAssetManager: Multiple assets registered with key '%ls' and is removing all asset class info with provided asset path missing package.  " "Likely caused by diff and request for removal is currently amidst diff object distruction.", *AssetKey.ToString())
69     Если (AssetInfoArray->IsEmpty())
72       Вызывает Transactor.UnregisterAsset(AssetKey)
73       Вызывает Map.Remove(AssetKey)
75     Возвращает true
79 Возвращает false
```

<a id="sym-680236"></a>

## Metasound::Engine::AssetSubsystemPrivate::RemoveClassInfo::__anond4cd9bd70102

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 48 · function

```
Metasound::Engine::AssetSubsystemPrivate::RemoveClassInfo::__anond4cd9bd70102(const FMetaSoundAssetClassInfo& ClassInfo)
```

Лямбда AST · строки 48–56

```
47 Захват лямбды — [&InAssetPath]
50 Если (ClassInfo.AssetPath.IsValid() && InAssetPath.IsValid())
52   Возвращает ClassInfo.AssetPath == InAssetPath
55 Возвращает ClassInfo.AssetPath.GetAssetName() == InAssetPath.GetAssetName()
```

<a id="sym-680237"></a>

## Metasound::Engine::AssetSubsystemPrivate::AddClassInfo

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 82 · function

```
FMetaSoundAssetKey Metasound::Engine::AssetSubsystemPrivate::AddClassInfo(Frontend::IMetaSoundAssetTransactor & Transactor,FCriticalSection & MapCritSec,FAssetClassInfoMap & Map,Frontend::FMetaSoundAssetClassInfo && ClassInfo)
```

AST · строки 82–120

```
84 Объявляет — using namespace Frontend;
86 Объявляет — const FMetaSoundAssetKey AssetKey(ClassInfo.ClassName, ClassInfo.Version);
87 Если (!AssetKey.IsValid())
89   Возвращает AssetKey
92 Объявляет — FScopeLock Lock(&MapCritSec);
93 Объявляет — TArray<FMetaSoundAssetClassInfo>& TagDatas = Map.FindOrAdd(AssetKey);
94 Если (TagDatas.IsEmpty())
97   Вызывает Transactor.RegisterAsset(AssetKey)
99 Иначе
101   Объявляет — auto IsTagData = [&ClassInfo](const FMetaSoundAssetClassInfo& Iter) { return Iter.AssetPath == ClassInfo.AssetPath; };
102   Вызывает TagDatas.RemoveAllSwap(IsTagData)
105 Вызывает TagDatas.Add(MoveTemp(ClassInfo))
107 Ветка препроцессора — #if !NO_LOGGING
108   Если (TagDatas.Num() > 1)
110     Объявляет — TArray<FString> PathStrings;
111     Вызывает Algo::Transform(TagDatas, PathStrings, [](const FMetaSoundAssetClassInfo& WarnInfo) { return WarnInfo.AssetPath.ToString(); })
112     Вызывает UE_LOGF(LogMetaSound, Warning, "MetaSoundAssetManager has registered multiple assets with key '%ls':\n%ls\n. Reassign the class name of colliding assets by using the Reassign Asset Class Guid asset action in the right click -> Asset Actions menu of the MetaSound.", *AssetKey.ToString(), *FString::Join(PathStrings, TEXT("\n")))
119 Возвращает AssetKey
```

<a id="sym-680238"></a>

## Metasound::Engine::AssetSubsystemPrivate::AddClassInfo::__anond4cd9bd70202

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 101 · function

```
Metasound::Engine::AssetSubsystemPrivate::AddClassInfo::__anond4cd9bd70202(const FMetaSoundAssetClassInfo& Iter)
```

Лямбда AST · строки 101–101

```
101 Захват лямбды — [&ClassInfo]
101 Возвращает Iter.AssetPath == ClassInfo.AssetPath
```

<a id="sym-680239"></a>

## Metasound::Engine::AssetSubsystemPrivate::AddClassInfo::__anond4cd9bd70302

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 111 · function

```
Metasound::Engine::AssetSubsystemPrivate::AddClassInfo::__anond4cd9bd70302(const FMetaSoundAssetClassInfo& WarnInfo)
```

Лямбда AST · строки 111–111

```
111 Захват лямбды — []
111 Возвращает WarnInfo.AssetPath.ToString()
```

<a id="sym-680240"></a>

## Metasound::Engine::AssetSubsystemPrivate::TryGetClassInfoFromLoadedAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 122 · function

```
TOptional<Frontend::FMetaSoundAssetClassInfo> Metasound::Engine::AssetSubsystemPrivate::TryGetClassInfoFromLoadedAsset(const FTopLevelAssetPath & InAssetPath)
```

AST · строки 122–137

```
124 Объявляет — using namespace Frontend;
126 Объявляет — const FSoftObjectPath ObjectPath(InAssetPath);
127 Если (const UObject* Object = ObjectPath.ResolveObject())
129   Объявляет — TScriptInterface<const IMetaSoundDocumentInterface> DocInterface(Object);
130   Если (DocInterface.GetObject())
132     Возвращает FMetaSoundAssetClassInfo(*DocInterface.GetInterface())
136 Возвращает { }
```

<a id="sym-680241"></a>

## Metasound::Engine::FMetaSoundAssetManager::~FMetaSoundAssetManager

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 140 · function

```
Metasound::Engine::FMetaSoundAssetManager::~FMetaSoundAssetManager()
```

AST · строки 140–168

```
142 Ветка препроцессора — #if !NO_LOGGING
143   Объявляет — using namespace Frontend;
145   Если (bLogActiveAssetsOnShutdown)
147     Объявляет — TMap<FMetaSoundAssetKey, TArray<FMetaSoundAssetClassInfo>> InfoOnShutdown;
149     Объявляет — FScopeLock Lock(&TagDataMapCriticalSection);
150     Записывает в InfoOnShutdown значение MoveTemp(ClassInfoMap)
151     Вызывает ClassInfoMap.Reset()
154     Если (!InfoOnShutdown.IsEmpty())
156       Вызывает UE_LOGF(LogMetaSound, Display, "AssetManager is shutting down with the following %i assets active:", InfoOnShutdown.Num())
157       Перебор — for (const TPair<FMetaSoundAssetKey, TArray<FMetaSoundAssetClassInfo>>& Pair : InfoOnShutdown)
159         Перебор — for (const FMetaSoundAssetClassInfo& ClassInfo : Pair.Value)
161           Вызывает UE_LOGF(LogMetaSound, Display, "- %ls", *ClassInfo.AssetPath.ToString())
```

<a id="sym-680242"></a>

## Metasound::Engine::FMetaSoundAssetManager::AddReferencedObjects

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 170 · function

```
void Metasound::Engine::FMetaSoundAssetManager::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 170–178

```
172 Ветка препроцессора — #if WITH_EDITORONLY_DATA
173   Перебор — for (FMetaSoundAsyncAssetDependencies& Dependencies : LoadingDependencies)
175     Вызывает Collector.AddReferencedObject(Dependencies.MetaSound)
```

<a id="sym-680243"></a>

## Metasound::Engine::FMetaSoundAssetManager::AddAssetReferences

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 181 · function

```
bool Metasound::Engine::FMetaSoundAssetManager::AddAssetReferences(FMetasoundAssetBase & InAssetBase)
```

AST · строки 181–250

```
183 Объявляет — using namespace Frontend;
186 Объявляет — TScriptInterface<const IMetaSoundDocumentInterface> DocInterface = InAssetBase.GetOwningAsset();
187 Вызывает check(DocInterface.GetObject())
188 Объявляет — const FMetasoundFrontendDocument& Document = DocInterface->GetConstDocument();
189 Объявляет — const FMetaSoundAssetKey AssetKey(Document.RootGraph.Metadata);
190 Если (!ContainsKey(AssetKey))
192   Если (AddOrUpdateFromObject(*InAssetBase.GetOwningAsset()).IsValid())
194     Вызывает UE_LOGF(LogMetaSound, Verbose, "Adding asset '%ls' to MetaSoundAsset registry.", *InAssetBase.GetOwningAssetName())
199 Объявляет — bool bAddFromReferencedAssets = false;
200 Объявляет — const TSet<FString>& ReferencedAssetClassKeys = InAssetBase.GetReferencedAssetClassKeys();
201 Перебор — for (const FString& KeyString : ReferencedAssetClassKeys)
203   Объявляет — FNodeRegistryKey RegistryKey;
204   Объявляет — const bool bIsKey = FNodeRegistryKey::Parse(KeyString, RegistryKey);
205   Если (!bIsKey || !ContainsKey(FMetaSoundAssetKey(RegistryKey)))
207     Вызывает UE_LOGF(LogMetaSound, Verbose, "Missing referenced class '%ls' asset entry.", *KeyString)
208     Записывает в bAddFromReferencedAssets значение true
213 Если (!bAddFromReferencedAssets)
215   Возвращает false
218 Вызывает UE_LOGF(LogMetaSound, Verbose, "Attempting preemptive reference load...")
220 Объявляет — TArray<FMetasoundAssetBase*> ReferencedAssets = InAssetBase.GetReferencedAssets();
221 Перебор — for (FMetasoundAssetBase* Asset : ReferencedAssets)
223   Если (Asset)
225     Объявляет — TScriptInterface<const IMetaSoundDocumentInterface> DocInterface = Asset->GetOwningAsset();
226     Вызывает check(DocInterface.GetObject())
227     Объявляет — const FMetasoundFrontendDocument& RefDocument = DocInterface->GetConstDocument();
228     Объявляет — const FMetaSoundAssetKey ClassKey(RefDocument.RootGraph);
229     Если (!ContainsKey(ClassKey))
231       Вызывает UE_LOGF(LogMetaSound, Verbose, "Preemptive load of class '%ls' due to early " "registration request (asset scan likely not complete).", *ClassKey.ToString())
236       Объявляет — UObject* MetaSoundObject = Asset->GetOwningAsset();
237       Если (ensureAlways(MetaSoundObject))
239         Вызывает AddOrUpdateFromObject(*MetaSoundObject)
243   Иначе
245     Вызывает UE_LOGF(LogMetaSound, Warning, "Null referenced dependent asset in %ls. Resaving asset in editor may fix the issue", *InAssetBase.GetOwningAssetName())
249 Возвращает true
```

<a id="sym-680244"></a>

## Metasound::Engine::FMetaSoundAssetManager::AddOrUpdateFromObject

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 253 · function

```
FMetaSoundAssetKey Metasound::Engine::FMetaSoundAssetManager::AddOrUpdateFromObject(const UObject & InObject)
```

AST · строки 253–262

```
256 Если (const UPackage* Package = InObject.GetPackage(); !Package || Package->HasAnyPackageFlags(PKG_ForDiffing))
258   Возвращает FMetaSoundAssetKey::GetInvalid()
261 Возвращает AddOrUpdateFromObjectInternal(InObject)
```

<a id="sym-680245"></a>

## Metasound::Engine::FMetaSoundAssetManager::GetRegistrationOptions

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 264 · function

```
Frontend::FMetaSoundAssetRegistrationOptions Metasound::Engine::FMetaSoundAssetManager::GetRegistrationOptions() const
```

AST · строки 264–276

```
266 Объявляет — Frontend::FMetaSoundAssetRegistrationOptions RegOptions;
268 Если (const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>())
270   Записывает в RegOptions.bAutoUpdateLogWarningOnDroppedConnection значение Settings->bAutoUpdateLogWarningOnDroppedConnection
271   Записывает в RegOptions.PageOrder значение Settings->GetPageOrder()
275 Возвращает RegOptions
```

<a id="sym-680246"></a>

## Metasound::Engine::FMetaSoundAssetManager::AddOrUpdateFromObjectInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 278 · function

```
FMetaSoundAssetKey Metasound::Engine::FMetaSoundAssetManager::AddOrUpdateFromObjectInternal(const UObject & InObject)
```

AST · строки 278–300

```
280 Объявляет — using namespace AssetSubsystemPrivate;
281 Объявляет — using namespace Frontend;
283 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(FMetaSoundAssetManager::AddOrUpdateFromObjectInternal)
286 Если (UPackage* Package = InObject.GetPackage(); !Package || Package->HasAnyPackageFlags(PKG_ForDiffing))
288   Возвращает FMetaSoundAssetKey::GetInvalid()
291 Ветка препроцессора — #if WITH_EDITORONLY_DATA
293   Вызывает FVersioningManager::Get().WaitUntilVersioningComplete(InObject)
296 Объявляет — TScriptInterface<const IMetaSoundDocumentInterface> ScriptInterface(&InObject);
297 Вызывает check(ScriptInterface.GetObject() != nullptr)
298 Объявляет — const IMetaSoundDocumentInterface& DocInterface = *ScriptInterface;
299 Возвращает AssetSubsystemPrivate::AddClassInfo(GetTransactor(), TagDataMapCriticalSection, ClassInfoMap, FMetaSoundAssetClassInfo(DocInterface))
```

<a id="sym-680247"></a>

## Metasound::Engine::FMetaSoundAssetManager::AddOrLoadAndUpdateFromObjectAsync

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 302 · function

```
void Metasound::Engine::FMetaSoundAssetManager::AddOrLoadAndUpdateFromObjectAsync(const FAssetData & InAssetData,Frontend::IMetaSoundAssetManager::FOnUpdatedAssetLoaded && OnUpdatedAssetLoaded)
```

AST · строки 302–341

```
304 Объявляет — using namespace Frontend;
306 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(UMetaSoundAssetSubsystem::AddOrLoadAndUpdateFromObjectAsync)
309 Если (InAssetData.HasAnyPackageFlags(PKG_ForDiffing))
311   Вызывает OnUpdatedAssetLoaded.Reset()
312   Завершает вызов без значения
315 Объявляет — const FSoftObjectPath Path = InAssetData.ToSoftObjectPath();
316 Если (UObject* Object = Path.ResolveObject())
318   Вызывает UE_LOGF(LogMetaSound, VeryVerbose, "FMetaSoundAssetManager::AddOrLoadAndUpdateFromObjectAsync called, but object ''%ls' already loaded. Updating entry using in-memory object definition.", *Path.ToString())
319   Объявляет — const FMetaSoundAssetKey AssetKey = AddOrUpdateFromObjectInternal(*Object);
320   Вызывает OnUpdatedAssetLoaded(AssetKey, *Object)
321   Вызывает OnUpdatedAssetLoaded.Reset()
322   Завершает вызов без значения
325 Ветка препроцессора — #if WITH_EDITORONLY_DATA
326   Операция — ActiveAsyncAssetLoadRequests++
329 Вызывает UE_LOGF(LogMetaSound, VeryVerbose, "MetaSoundAssetManager requested aync loading asset '%ls'...", *InAssetData.GetSoftObjectPath().ToString())
331 Вызывает LoadPackageAsync(Path.GetLongPackageName(), FLoadPackageAsyncDelegate::CreateLambda([OnAssetLoaded = MoveTemp(OnUpdatedAssetLoaded)](const FName& PackageName, UPackage* Package, EAsyncLoadingResult::Type Result) mutable { FMetaSoundAssetManager::OnPackageLoaded(FPackageLoadedArgs { .PackageName = PackageName, .Package = Package, .Result = Result, .OnUpdatedAssetLoaded = MoveTemp(OnAssetLoaded) }); }))
```

<a id="sym-680248"></a>

## Metasound::Engine::FMetaSoundAssetManager::AddOrLoadAndUpdateFromObjectAsync::__anond4cd9bd70402

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 332 · function

```
Metasound::Engine::FMetaSoundAssetManager::AddOrLoadAndUpdateFromObjectAsync::__anond4cd9bd70402(const FName& PackageName, UPackage* Package, EAsyncLoadingResult::Type Result)
```

Лямбда AST · строки 332–340

```
331 Захват лямбды — [OnAssetLoaded = MoveTemp(OnUpdatedAssetLoaded)]
333 Вызывает FMetaSoundAssetManager::OnPackageLoaded(FPackageLoadedArgs { .PackageName = PackageName, .Package = Package, .Result = Result, .OnUpdatedAssetLoaded = MoveTemp(OnAssetLoaded) })
```

<a id="sym-680249"></a>

## Metasound::Engine::FMetaSoundAssetManager::AddOrUpdateFromAssetData

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 343 · function

```
void Metasound::Engine::FMetaSoundAssetManager::AddOrUpdateFromAssetData(const FAssetData & InAssetData)
```

AST · строки 343–385

```
345 Объявляет — using namespace Frontend;
347 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(UMetaSoundAssetSubsystem::AddOrUpdateAsset_AssetData)
350 Если (InAssetData.HasAnyPackageFlags(PKG_ForDiffing))
352   Завершает вызов без значения
356 Объявляет — const FSoftObjectPath Path = InAssetData.ToSoftObjectPath();
357 Если (UObject* Object = Path.ResolveObject())
359   Вызывает UE_LOGF(LogMetaSound, VeryVerbose, "AddOrUpdateFromAssetData called, but object '%ls' already loaded. Updating entry using in-memory object definition.", *Path.ToString())
360   Вызывает AddOrUpdateFromObjectInternal(*Object)
362 Иначе
366   Объявляет — FMetaSoundAssetClassInfo ClassInfo(InAssetData);
367   Если (ClassInfo.bIsValid)
369     Вызывает AssetSubsystemPrivate::AddClassInfo(GetTransactor(), TagDataMapCriticalSection, ClassInfoMap, MoveTemp(ClassInfo))
371   Иначе
373     Ветка препроцессора — #if WITH_EDITORONLY_DATA
374       Операция — ActiveAsyncAssetLoadRequests++
377     Вызывает UE_LOGF(LogMetaSound, Verbose, "MetaSound tags require updating: MetaSoundAssetManager aync loading asset '%ls' to access tags/update entry...", *InAssetData.GetSoftObjectPath().ToString())
379     Вызывает LoadPackageAsync(Path.GetLongPackageName(), FLoadPackageAsyncDelegate::CreateLambda([](const FName& PackageName, UPackage* Package, EAsyncLoadingResult::Type Result) { FMetaSoundAssetManager::OnPackageLoaded(FPackageLoadedArgs { .PackageName = PackageName, .Package = Package, .Result = Result }); }))
```

<a id="sym-680250"></a>

## Metasound::Engine::FMetaSoundAssetManager::AddOrUpdateFromAssetData::__anond4cd9bd70502

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 380 · function

```
Metasound::Engine::FMetaSoundAssetManager::AddOrUpdateFromAssetData::__anond4cd9bd70502(const FName& PackageName, UPackage* Package, EAsyncLoadingResult::Type Result)
```

Лямбда AST · строки 380–382

```
379 Захват лямбды — []
381 Вызывает FMetaSoundAssetManager::OnPackageLoaded(FPackageLoadedArgs { .PackageName = PackageName, .Package = Package, .Result = Result })
```

<a id="sym-680251"></a>

## Metasound::Engine::FMetaSoundAssetManager::ContainsKey

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 387 · function

```
bool Metasound::Engine::FMetaSoundAssetManager::ContainsKey(const FMetaSoundAssetKey & InKey) const
```

AST · строки 387–391

```
389 Объявляет — FScopeLock Lock(&TagDataMapCriticalSection);
390 Возвращает ClassInfoMap.Contains(InKey)
```

<a id="sym-680252"></a>

## Metasound::Engine::FMetaSoundAssetManager::ContainsKey

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 393 · function

```
bool Metasound::Engine::FMetaSoundAssetManager::ContainsKey(const Frontend::FNodeRegistryKey & InRegistryKey) const
```

AST · строки 393–401

```
395 Если (FMetaSoundAssetKey::IsValidType(InRegistryKey.Type))
397   Возвращает ContainsKey(FMetaSoundAssetKey(InRegistryKey))
400 Возвращает false
```

<a id="sym-680253"></a>

## Metasound::Engine::FMetaSoundAssetManager::DepthFirstVisit_AssetKey

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 403 · function

```
void Metasound::Engine::FMetaSoundAssetManager::DepthFirstVisit_AssetKey(const FMetaSoundAssetKey & InKey,TFunctionRef<TSet<FMetaSoundAssetKey> (const FMetaSoundAssetKey &)> VisitFunction)
```

AST · строки 403–419

```
406 Объявляет — TArray<FMetaSoundAssetKey> Stack({ InKey });
407 Объявляет — TSet<FMetaSoundAssetKey> Visited;
409 Цикл с условием — while (!Stack.IsEmpty())
411   Объявляет — const FMetaSoundAssetKey CurrentKey = Stack.Pop();
412   Если (!Visited.Contains(CurrentKey))
414     Объявляет — TArray<FMetaSoundAssetKey> Children = VisitFunction(CurrentKey).Array();
415     Вызывает Stack.Append(MoveTemp(Children))
416     Вызывает Visited.Add(CurrentKey)
```

<a id="sym-680254"></a>

## Metasound::Engine::FMetaSoundAssetManager::FindLoadingDependencies

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 422 · function

```
FMetaSoundAsyncAssetDependencies * Metasound::Engine::FMetaSoundAssetManager::FindLoadingDependencies(const UObject * InParentAsset)
```

AST · строки 422–430

```
424 Объявляет — auto IsEqualMetaSoundUObject = [InParentAsset](const FMetaSoundAsyncAssetDependencies& InDependencies) -> bool { return (InDependencies.MetaSound == InParentAsset); };
429 Возвращает LoadingDependencies.FindByPredicate(IsEqualMetaSoundUObject)
```

<a id="sym-680255"></a>

## Metasound::Engine::FMetaSoundAssetManager::FindLoadingDependencies::__anond4cd9bd70602

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 425 · function

```
bool Metasound::Engine::FMetaSoundAssetManager::FindLoadingDependencies::__anond4cd9bd70602(const FMetaSoundAsyncAssetDependencies& InDependencies)
```

Лямбда AST · строки 425–427

```
424 Захват лямбды — [InParentAsset]
426 Возвращает (InDependencies.MetaSound == InParentAsset)
```

<a id="sym-680256"></a>

## Metasound::Engine::FMetaSoundAssetManager::FindLoadingDependencies

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 432 · function

```
FMetaSoundAsyncAssetDependencies * Metasound::Engine::FMetaSoundAssetManager::FindLoadingDependencies(int32 InLoadID)
```

AST · строки 432–440

```
434 Объявляет — auto IsEqualID = [InLoadID](const FMetaSoundAsyncAssetDependencies& InDependencies) -> bool { return (InDependencies.LoadID == InLoadID); };
439 Возвращает LoadingDependencies.FindByPredicate(IsEqualID)
```

<a id="sym-680257"></a>

## Metasound::Engine::FMetaSoundAssetManager::FindLoadingDependencies::__anond4cd9bd70702

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 435 · function

```
bool Metasound::Engine::FMetaSoundAssetManager::FindLoadingDependencies::__anond4cd9bd70702(const FMetaSoundAsyncAssetDependencies& InDependencies)
```

Лямбда AST · строки 435–437

```
434 Захват лямбды — [InLoadID]
436 Возвращает (InDependencies.LoadID == InLoadID)
```

<a id="sym-680258"></a>

## Metasound::Engine::FMetaSoundAssetManager::FindAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 443 · function

```
FMetasoundAssetBase * Metasound::Engine::FMetaSoundAssetManager::FindAsset(const FMetaSoundAssetKey & InKey) const
```

AST · строки 443–455

```
445 Объявляет — FTopLevelAssetPath AssetPath = FindAssetPath(InKey);
446 Если (AssetPath.IsValid())
448   Если (UObject* Object = FSoftObjectPath(AssetPath, { }).ResolveObject())
450     Возвращает GetAsAsset(*Object)
454 Возвращает nullptr
```

<a id="sym-680259"></a>

## Metasound::Engine::FMetaSoundAssetManager::FindAssetClassInfo

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 457 · function

```
Frontend::FMetaSoundAssetClassInfo Metasound::Engine::FMetaSoundAssetManager::FindAssetClassInfo(const FTopLevelAssetPath & InPath) const
```

AST · строки 457–486

```
459 Объявляет — using namespace Frontend;
461 Объявляет — TOptional<FMetaSoundAssetClassInfo> ClassInfo = AssetSubsystemPrivate::TryGetClassInfoFromLoadedAsset(InPath);
462 Если (ClassInfo.IsSet())
464   Возвращает *ClassInfo
467 Объявляет — FAssetData AssetData;
468 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry");
469 Объявляет — UE::AssetRegistry::EExists Exists = AssetRegistryModule.TryGetAssetByObjectPath(FSoftObjectPath(InPath), AssetData);
470 Если (Exists == UE::AssetRegistry::EExists::Exists)
472   Объявляет — FMetaSoundAssetKey AssetKey;
473   Если (FMetaSoundAssetClassInfo::TryGetAssetKey(AssetData, AssetKey))
475     Объявляет — const TArray<Frontend::FMetaSoundAssetClassInfo> CachedClassInfo = FindAssetClassInfoInternal(AssetKey);
476     Если (CachedClassInfo.Num() == 1)
478       Возвращает CachedClassInfo.Last()
482   Возвращает FMetaSoundAssetClassInfo(AssetData)
485 Возвращает { }
```

<a id="sym-680260"></a>

## Metasound::Engine::FMetaSoundAssetManager::FindRegisteredClassInfo

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 488 · function

```
TArray<Frontend::FMetaSoundClassInfo> Metasound::Engine::FMetaSoundAssetManager::FindRegisteredClassInfo(const FMetaSoundAssetKey & InKey) const
```

AST · строки 488–505

```
490 Объявляет — using namespace Frontend;
492 Объявляет — TArray<FMetaSoundAssetClassInfo> AssetClassInfo = FindAssetClassInfoInternal(InKey);
493 Объявляет — TArray<FMetaSoundClassInfo> ClassInfo;
494 Вызывает Algo::Transform(AssetClassInfo, ClassInfo, [](const FMetaSoundAssetClassInfo& AssetInfo) { // If loaded, use that as its potentially "fresher" than the cached info in the AssetManager (provided at last load/save) TOptional<FMetaSoundAssetClassInfo> LoadedInfo = AssetSubsystemPrivate::TryGetClassInfoFromLoadedAsset(AssetInfo.AssetPath); if (LoadedInfo.IsSet()) { return *LoadedInfo; } return AssetInfo; })
504 Возвращает ClassInfo
```

<a id="sym-680261"></a>

## Metasound::Engine::FMetaSoundAssetManager::FindRegisteredClassInfo::__anond4cd9bd70802

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 495 · function

```
Metasound::Engine::FMetaSoundAssetManager::FindRegisteredClassInfo::__anond4cd9bd70802(const FMetaSoundAssetClassInfo& AssetInfo)
```

Лямбда AST · строки 495–503

```
494 Захват лямбды — []
497 Объявляет — TOptional<FMetaSoundAssetClassInfo> LoadedInfo = AssetSubsystemPrivate::TryGetClassInfoFromLoadedAsset(AssetInfo.AssetPath);
498 Если (LoadedInfo.IsSet())
500   Возвращает *LoadedInfo
502 Возвращает AssetInfo
```

<a id="sym-680262"></a>

## Metasound::Engine::FMetaSoundAssetManager::FindAssetClassInfoInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 507 · function

```
TArray<Frontend::FMetaSoundAssetClassInfo> Metasound::Engine::FMetaSoundAssetManager::FindAssetClassInfoInternal(const FMetaSoundAssetKey & InKey) const
```

AST · строки 507–511

```
509 Объявляет — FScopeLock Lock(&TagDataMapCriticalSection);
510 Возвращает ClassInfoMap.FindRef(InKey)
```

<a id="sym-680263"></a>

## Metasound::Engine::FMetaSoundAssetManager::FindAssetAsDocumentInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 513 · function

```
TScriptInterface<IMetaSoundDocumentInterface> Metasound::Engine::FMetaSoundAssetManager::FindAssetAsDocumentInterface(const FMetaSoundAssetKey & InKey) const
```

AST · строки 513–525

```
515 Объявляет — const FTopLevelAssetPath AssetPath = FindAssetPath(InKey);
516 Если (AssetPath.IsValid())
518   Если (UObject* Object = FSoftObjectPath(AssetPath, { }).ResolveObject())
520     Возвращает TScriptInterface<IMetaSoundDocumentInterface>(Object)
524 Возвращает nullptr
```

<a id="sym-680264"></a>

## Metasound::Engine::FMetaSoundAssetManager::FindAssetPath

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 527 · function

```
FTopLevelAssetPath Metasound::Engine::FMetaSoundAssetManager::FindAssetPath(const FMetaSoundAssetKey & InKey) const
```

AST · строки 527–541

```
529 Объявляет — using namespace Frontend;
531 Объявляет — FScopeLock Lock(&TagDataMapCriticalSection);
532 Если (const TArray<FMetaSoundAssetClassInfo>* TagDatas = ClassInfoMap.Find(InKey))
534   Если (!TagDatas->IsEmpty())
536     Возвращает TagDatas->Last().AssetPath
540 Возвращает nullptr
```

<a id="sym-680265"></a>

## Metasound::Engine::FMetaSoundAssetManager::FindAssetPaths

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 543 · function

```
TArray<FTopLevelAssetPath> Metasound::Engine::FMetaSoundAssetManager::FindAssetPaths(const FMetaSoundAssetKey & InKey) const
```

AST · строки 543–556

```
545 Объявляет — using namespace Frontend;
547 Объявляет — FScopeLock Lock(&TagDataMapCriticalSection);
548 Если (const TArray<FMetaSoundAssetClassInfo>* TagDatas = ClassInfoMap.Find(InKey))
550   Объявляет — TArray<FTopLevelAssetPath> Paths;
551   Вызывает Algo::Transform(*TagDatas, Paths, [](const FMetaSoundAssetClassInfo& ClassInfo) { return ClassInfo.AssetPath; })
552   Возвращает Paths
555 Возвращает { }
```

<a id="sym-680266"></a>

## Metasound::Engine::FMetaSoundAssetManager::FindAssetPaths::__anond4cd9bd70902

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 551 · function

```
Metasound::Engine::FMetaSoundAssetManager::FindAssetPaths::__anond4cd9bd70902(const FMetaSoundAssetClassInfo& ClassInfo)
```

Лямбда AST · строки 551–551

```
551 Захват лямбды — []
551 Возвращает ClassInfo.AssetPath
```

<a id="sym-680267"></a>

## Metasound::Engine::FMetaSoundAssetManager::GetActiveAsyncLoadRequestCount

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 559 · function

```
int32 Metasound::Engine::FMetaSoundAssetManager::GetActiveAsyncLoadRequestCount() const
```

AST · строки 559–562

```
561 Возвращает ActiveAsyncAssetLoadRequests
```

<a id="sym-680268"></a>

## Metasound::Engine::FMetaSoundAssetManager::GetAsAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 565 · function

```
FMetasoundAssetBase * Metasound::Engine::FMetaSoundAssetManager::GetAsAsset(UObject & InObject) const
```

AST · строки 565–568

```
567 Возвращает IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(&InObject)
```

<a id="sym-680269"></a>

## Metasound::Engine::FMetaSoundAssetManager::GetAsAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 570 · function

```
const FMetasoundAssetBase * Metasound::Engine::FMetaSoundAssetManager::GetAsAsset(const UObject & InObject) const
```

AST · строки 570–573

```
572 Возвращает IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(&InObject)
```

<a id="sym-680270"></a>

## Metasound::Engine::FMetaSoundAssetManager::GetAssetKey

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 575 · function

```
FMetaSoundAssetKey Metasound::Engine::FMetaSoundAssetManager::GetAssetKey(const FSoftObjectPath & InObjectPath) const
```

AST · строки 575–592

```
577 Объявляет — using namespace Frontend;
579 Объявляет — FAssetData AssetData;
580 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry");
581 Объявляет — UE::AssetRegistry::EExists Exists = AssetRegistryModule.TryGetAssetByObjectPath(InObjectPath, AssetData);
582 Если (Exists == UE::AssetRegistry::EExists::Exists)
584   Объявляет — FMetaSoundAssetKey AssetKey;
585   Если (FMetaSoundAssetClassInfo::TryGetAssetKey(AssetData, AssetKey))
587     Возвращает AssetKey
591 Возвращает { }
```

<a id="sym-680271"></a>

## Metasound::Engine::FMetaSoundAssetManager::IsInitialAssetScanComplete

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 594 · function

```
bool Metasound::Engine::FMetaSoundAssetManager::IsInitialAssetScanComplete() const
```

AST · строки 594–597

```
596 Возвращает AssetSubsystemPrivate::InitialAssetScanComplete
```

<a id="sym-680272"></a>

## Metasound::Engine::FMetaSoundAssetManager::OnReferencedAssetsLoaded

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 600 · function

```
void Metasound::Engine::FMetaSoundAssetManager::OnReferencedAssetsLoaded(int32 InLoadID)
```

AST с фрагментами · строки 600–642

```
602 Объявляет — FMetaSoundAsyncAssetDependencies* LoadedDependencies = FindLoadingDependencies(InLoadID);
603 Если (ensureMsgf(LoadedDependencies, TEXT("Call to async asset load complete with invalid IDs %d"), InLoadID))
605   Если (LoadedDependencies->StreamableHandle.IsValid())
607     Если (LoadedDependencies->MetaSound)
609       Объявляет — Metasound::IMetasoundUObjectRegistry& UObjectRegistry = Metasound::IMetasoundUObjectRegistry::Get();
610       Объявляет — FMetasoundAssetBase* ParentAssetBase = UObjectRegistry.GetObjectAsAssetBase(LoadedDependencies->MetaSound);
611       Если (ensureMsgf(ParentAssetBase, TEXT("UClass of Parent MetaSound asset %s is not registered in metasound UObject Registery"), *LoadedDependencies->MetaSound->GetPathName()))
614         Объявляет — TArray<UObject*> LoadedAssets;
615         Вызывает LoadedDependencies->StreamableHandle->GetLoadedAssets(LoadedAssets)
618         Объявляет — TArray<FMetasoundAssetBase*> LoadedAssetBases;
619         Перебор — for (UObject* AssetDependency : LoadedAssets)
621           Если (AssetDependency)
623             Объявляет — FMetasoundAssetBase* AssetDependencyBase = UObjectRegistry.GetObjectAsAssetBase(AssetDependency);
624             Если (ensure(AssetDependencyBase))
626               Вызывает LoadedAssetBases.Add(AssetDependencyBase)
631         Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Update parent asset with loaded assets. ParentAssetBase->OnAsyncReferencedAssetsLoaded(LoadedAssetBases);
634         Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
640   Вызывает RemoveLoadingDependencies(InLoadID)
```

<a id="sym-680273"></a>

## Metasound::Engine::FMetaSoundAssetManager::OnPackageLoaded

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 645 · function

```
void Metasound::Engine::FMetaSoundAssetManager::OnPackageLoaded(const FPackageLoadedArgs & PackageLoadedArgs)
```

AST · строки 645–705

```
647 Объявляет — FMetaSoundAssetManager* AssetManager = FMetaSoundAssetManager::Get();
648 Если (!AssetManager)
650   Завершает вызов без значения
653 Ветка препроцессора — #if WITH_EDITOR
654   Операция — AssetManager->ActiveAsyncAssetLoadRequests--
656   Если (AssetManager->bNotifyTagDataScanComplete)
658     Если (AssetManager->IsInitialAssetScanComplete() && AssetManager->ActiveAsyncAssetLoadRequests == 0)
660       Записывает в AssetManager->bNotifyTagDataScanComplete значение false
661       Вызывает UE_LOGF(LogMetaSound, Display, "Async MetaSound Load/Asset Tag Prime Complete")
666 Выбор ветви — switch (PackageLoadedArgs.Result)
668   Ветка EAsyncLoadingResult::Succeeded
670     Вызывает check(PackageLoadedArgs.Package)
671     Если (UObject* MetaSoundObj = PackageLoadedArgs.Package->FindAssetInPackage())
676       Ветка препроцессора — #if WITH_EDITORONLY_DATA
677         Если (FMetasoundAssetBase* AssetBase = AssetManager->GetAsAsset(*MetaSoundObj))
679           Вызывает AssetBase->SetVersionedOnLoad()
683       Объявляет — const FMetaSoundAssetKey AssetKey = AssetManager->AddOrUpdateFromObject(*MetaSoundObj);
684       Если (AssetKey.IsValid() && PackageLoadedArgs.OnUpdatedAssetLoaded)
686         Вызывает PackageLoadedArgs.OnUpdatedAssetLoaded(AssetKey, *MetaSoundObj)
690     Выходит из ближайшего цикла или switch — break;
693   Ветка EAsyncLoadingResult::Canceled
695     Вызывает UE_LOGF(LogMetaSound, VeryVerbose, "MetaSoundAssetManager request to aync load asset '%ls' canceled", *PackageLoadedArgs.PackageName.ToString())
696     Выходит из ближайшего цикла или switch — break;
699   Ветка default
701     Вызывает UE_LOGF(LogMetaSound, Warning, "MetaSoundAssetManager request to aync load asset '%ls' failed", *PackageLoadedArgs.PackageName.ToString())
702     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-680274"></a>

## Metasound::Engine::FMetaSoundAssetManager::GetReferencedAssets

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 708 · function

```
TSet<Frontend::IMetaSoundAssetManager::FAssetRef> Metasound::Engine::FMetaSoundAssetManager::GetReferencedAssets(const FMetasoundAssetBase & InAssetBase) const
```

AST · строки 708–772

```
710 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(FMetaSoundAssetManager::GetReferencedAssets)
711 Объявляет — using namespace Frontend;
713 Операция — using FAssetRef = IMetaSoundAssetManager::FAssetRef;
715 Объявляет — TSet<FAssetRef> OutAssetRefs;
717 Объявляет — TScriptInterface<const IMetaSoundDocumentInterface> DocInterface = InAssetBase.GetOwningAsset();
718 Вызывает check(DocInterface.GetObject())
719 Объявляет — const FMetasoundFrontendDocument& Document = DocInterface->GetConstDocument();
720 Перебор — for (const FMetasoundFrontendClass& Class : Document.Dependencies)
722   Если (Class.Metadata.GetType() != EMetasoundFrontendClassType::External)
724     Переходит к следующей итерации — continue;
727   Объявляет — const FMetaSoundAssetKey AssetKey(Class.Metadata);
728   Объявляет — FTopLevelAssetPath ObjectPath = FindAssetPath(AssetKey);
729   Если (ObjectPath.IsValid())
731     Объявляет — FAssetRef AssetRef { FMetaSoundAssetKey(Class.Metadata), ObjectPath };
732     Вызывает OutAssetRefs.Add(MoveTemp(AssetRef))
734   Иначе
736     Объявляет — const FNodeRegistryKey RegistryKey(Class.Metadata);
737     Объявляет — const FMetasoundFrontendRegistryContainer* Registry = FMetasoundFrontendRegistryContainer::Get();
738     Вызывает check(Registry)
740     Объявляет — const bool bIsRegistered = Registry->IsNodeRegistered(RegistryKey);
741     Если (!bIsRegistered)
744       Объявляет — FMetaSoundClassInfo ClassInfo;
745       Объявляет — const bool bDidFindClassWithName = ISearchEngine::Get().FindClassWithHighestVersion(AssetKey.ClassName.ToNodeClassName(), ClassInfo);
746       Объявляет — bool bEligibleForAutoUpdate = ClassInfo.bIsValid && AssetKey.Version.Major == ClassInfo.Version.Major && AssetKey.Version.Minor < ClassInfo.Version.Minor;
749       Если (!bEligibleForAutoUpdate)
751         Если (const TSharedPtr<const FBaseNodeUpdateTransform> MajorCustomUpdateTransform = INodeClassRegistry::Get()->FindCustomNodeUpdateTransform(AssetKey.ClassName, AssetKey.Version.Major))
753           Записывает в bEligibleForAutoUpdate значение MajorCustomUpdateTransform->ShouldAutoApply()
757       Если (!bDidFindClassWithName && !bEligibleForAutoUpdate)
759         Если (IsInitialAssetScanComplete())
761           Вызывает UE_LOGF(LogMetaSound, Warning, "MetaSound Node Class with registry key '%ls' not registered when gathering referenced asset classes from '%ls': Retrieving all asset classes may not be comprehensive.", *AssetKey.ToString(), *InAssetBase.GetOwningAssetName())
763         Иначе
765           Вызывает UE_LOGF(LogMetaSound, Warning, "Attempt to get registered dependent asset with key '%ls' from MetaSound asset '%ls' before asset scan has completed: Asset class cannot be provided", *AssetKey.ToString(), *InAssetBase.GetOwningAssetName())
771 Возвращает MoveTemp(OutAssetRefs)
```

<a id="sym-680275"></a>

## Metasound::Engine::FMetaSoundAssetManager::GetReferencedPresetHierarchy

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 774 · function

```
bool Metasound::Engine::FMetaSoundAssetManager::GetReferencedPresetHierarchy(FMetasoundAssetBase & InAsset,TArray<FMetasoundAssetBase * > & OutReferencedAssets) const
```

AST · строки 774–796

```
776 Объявляет — using namespace Frontend;
778 Вызывает OutReferencedAssets.Reset()
780 Объявляет — TScriptInterface<const IMetaSoundDocumentInterface> DocInterface = InAsset.GetOwningAsset();
781 Вызывает check(DocInterface.GetObject())
783 Объявляет — const UStruct* Struct = DocInterface->GetConstDocument().Template.GetScriptStruct();
784 Если (!Struct || !Struct->IsChildOf(FPresetTemplate::StaticStruct()))
786   Возвращает false
789 Объявляет — const bool bSuccess = GetReferencedPresetHierarchyInternal(InAsset, OutReferencedAssets);
791 Если (OutReferencedAssets.Num() > 0)
793   Вызывает OutReferencedAssets.RemoveAtSwap(0)
795 Возвращает bSuccess
```

<a id="sym-680276"></a>

## Metasound::Engine::FMetaSoundAssetManager::GetReferencedPresetHierarchyInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 798 · function

```
bool Metasound::Engine::FMetaSoundAssetManager::GetReferencedPresetHierarchyInternal(FMetasoundAssetBase & InAsset,TArray<FMetasoundAssetBase * > & OutReferencedAssets) const
```

AST · строки 798–827

```
800 Объявляет — using namespace Frontend;
802 Вызывает OutReferencedAssets.Add(&InAsset)
804 Объявляет — TScriptInterface<const IMetaSoundDocumentInterface> DocInterface = InAsset.GetOwningAsset();
807 Объявляет — const UStruct* Struct = DocInterface->GetConstDocument().Template.GetScriptStruct();
808 Если (!Struct || !Struct->IsChildOf(FPresetTemplate::StaticStruct()))
810   Возвращает true
814 Объявляет — FMetasoundAssetBase* ReferencedAsset = nullptr;
815 Если (InAsset.GetReferencedAssets().Num() == 1)
817   Записывает в ReferencedAsset значение InAsset.GetReferencedAssets().Last()
820 Если (!ReferencedAsset)
822   Вызывает UE_LOGF(LogMetaSound, Display, "MetaSound preset '%ls' does not provide valid parent asset. Ending referenced preset iteration.", *InAsset.GetOwningAssetName())
823   Возвращает false
826 Возвращает GetReferencedPresetHierarchyInternal(*ReferencedAsset, OutReferencedAssets)
```

<a id="sym-680277"></a>

## Metasound::Engine::FMetaSoundAssetManager::ReassignClassName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 829 · function

```
bool Metasound::Engine::FMetaSoundAssetManager::ReassignClassName(TScriptInterface<IMetaSoundDocumentInterface> DocInterface)
```

AST · строки 829–870

```
831 Объявляет — using namespace Frontend;
833 Ветка препроцессора — #if WITH_EDITORONLY_DATA
834   Объявляет — UObject* MetaSoundObject = DocInterface.GetObject();
835   Если (!MetaSoundObject)
837     Возвращает false
840   Объявляет — FMetasoundAssetBase* AssetBase = GetAsAsset(*MetaSoundObject);
841   Если (!AssetBase)
843     Возвращает false
846   Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(DocInterface);
848   Объявляет — const FMetasoundFrontendClassMetadata& ClassMetadata = Builder.GetConstDocumentChecked().RootGraph.Metadata;
849   Объявляет — const FTopLevelAssetPath Path(MetaSoundObject);
851   Вызывает AssetBase->UnregisterGraphWithFrontend()
854   Объявляет — const FMetaSoundAssetKey OldAssetKey(ClassMetadata.GetClassName(), ClassMetadata.GetVersion());
855   Вызывает AssetSubsystemPrivate::RemoveClassInfo(GetTransactor(), TagDataMapCriticalSection, ClassInfoMap, OldAssetKey, Path)
858   Вызывает Builder.GenerateNewClassName()
861   Вызывает AssetSubsystemPrivate::AddClassInfo(GetTransactor(), TagDataMapCriticalSection, ClassInfoMap, FMetaSoundAssetClassInfo(*DocInterface))
864   Вызывает AssetBase->UpdateAndRegisterForExecution(GetRegistrationOptions())
865   Возвращает true
867   Ветка препроцессора — #else // !WITH_EDITORONLY_DATA
868     Возвращает false
```

<a id="sym-680278"></a>

## Metasound::Engine::FMetaSoundAssetManager::IsAssetClass

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 873 · function

```
bool Metasound::Engine::FMetaSoundAssetManager::IsAssetClass(const FMetasoundFrontendClassMetadata & ClassMetadata) const
```

AST · строки 873–882

```
875 Объявляет — const EMetasoundFrontendClassType& ClassType = ClassMetadata.GetType();
876 Если (ClassType != EMetasoundFrontendClassType::External && ClassType != EMetasoundFrontendClassType::Graph)
878   Возвращает false
881 Возвращает ContainsKey(FMetaSoundAssetKey(ClassMetadata))
```

<a id="sym-680279"></a>

## Metasound::Engine::FMetaSoundAssetManager::IterateAssetTagData

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 885 · function

```
void Metasound::Engine::FMetaSoundAssetManager::IterateAssetTagData(TFunctionRef<void (Frontend::FMetaSoundAssetClassInfo)> Iter,bool bIterateDuplicates) const
```

AST · строки 885–915

```
887 Объявляет — using namespace Frontend;
889 Объявляет — TArray<TArray<FMetaSoundAssetClassInfo>> TagDataMatrix;
891 Объявляет — FScopeLock Lock(&TagDataMapCriticalSection);
892 Вызывает ClassInfoMap.GenerateValueArray(TagDataMatrix)
895 Если (bIterateDuplicates)
897   Перебор — for (TArray<FMetaSoundAssetClassInfo>& TagDataArray : TagDataMatrix)
899     Перебор — for (FMetaSoundAssetClassInfo& ClassInfo : TagDataArray)
901       Вызывает Iter(MoveTemp(ClassInfo))
905 Иначе
907   Перебор — for (TArray<FMetaSoundAssetClassInfo>& TagDataArray : TagDataMatrix)
909     Если (!TagDataArray.IsEmpty())
911       Вызывает Iter(MoveTemp(TagDataArray.Last()))
```

<a id="sym-680280"></a>

## Metasound::Engine::FMetaSoundAssetManager::IterateReferences

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 917 · function

```
void Metasound::Engine::FMetaSoundAssetManager::IterateReferences(const FMetaSoundAssetKey & InKey,TFunctionRef<void (const FMetaSoundAssetKey &)> VisitFunction) const
```

AST · строки 917–976

```
919 Вызывает DepthFirstVisit_AssetKey(InKey, [&](const FMetaSoundAssetKey& ReferencedKey) { using namespace Frontend; TArray<FMetaSoundAssetClassInfo> TagDatas; { FScopeLock Lock(&TagDataMapCriticalSection); if (const TArray<FMetaSoundAssetClassInfo>* TagDataArray = ClassInfoMap.Find(ReferencedKey)) { TagDatas = *TagDataArray; } } TSet<FMetaSoundAssetKey> Children; for (FMetaSoundAssetClassInfo& ClassInfo : TagDatas) { // If loaded, this is the "freshest" reference list, so use that. if (const FMetasoundAssetBase* LoadedAsset = FindAsset(ReferencedKey)) { TScriptInterface<const IMetaSoundDocumentInterface> LoadedAssetDocInterface = LoadedAsset->GetOwningAsset(); const FMetasoundFrontendDocument& Document = LoadedAssetDocInterface->GetConstDocument(); for (const FMetasoundFrontendClass& Class : Document.Dependencies) { if (Class.Metadata.GetType() == EMetasoundFrontendClassType::External) { bool bIsAsset = false; { FScopeLock Lock(&TagDataMapCriticalSection); bIsAsset = ClassInfoMap.Contains(Class.Metadata); } if (bIsAsset) { const FMetaSoundAssetKey RefKey(Class.Metadata); VisitFunction(RefKey); Children.Add(RefKey); } } } } // Otherwise, use provided reference list from the asset tag data else { for (const FMetaSoundAssetKey& RefKey : ClassInfo.DocInfo.ReferencedAssetKeys) { VisitFunction(RefKey); } Children.Append(MoveTemp(ClassInfo.DocInfo.ReferencedAssetKeys)); } } VisitFunction(ReferencedKey); Children.Add(ReferencedKey); return Children; })
```

<a id="sym-680281"></a>

## Metasound::Engine::FMetaSoundAssetManager::IterateReferences::__anond4cd9bd70a02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 920 · function

```
Metasound::Engine::FMetaSoundAssetManager::IterateReferences::__anond4cd9bd70a02(const FMetaSoundAssetKey& ReferencedKey)
```

Лямбда AST · строки 920–975

```
919 Захват лямбды — [&]
921 Объявляет — using namespace Frontend;
923 Объявляет — TArray<FMetaSoundAssetClassInfo> TagDatas;
925 Объявляет — FScopeLock Lock(&TagDataMapCriticalSection);
926 Если (const TArray<FMetaSoundAssetClassInfo>* TagDataArray = ClassInfoMap.Find(ReferencedKey))
928   Записывает в TagDatas значение *TagDataArray
932 Объявляет — TSet<FMetaSoundAssetKey> Children;
933 Перебор — for (FMetaSoundAssetClassInfo& ClassInfo : TagDatas)
936   Если (const FMetasoundAssetBase* LoadedAsset = FindAsset(ReferencedKey))
938     Объявляет — TScriptInterface<const IMetaSoundDocumentInterface> LoadedAssetDocInterface = LoadedAsset->GetOwningAsset();
939     Объявляет — const FMetasoundFrontendDocument& Document = LoadedAssetDocInterface->GetConstDocument();
940     Перебор — for (const FMetasoundFrontendClass& Class : Document.Dependencies)
942       Если (Class.Metadata.GetType() == EMetasoundFrontendClassType::External)
944         Объявляет — bool bIsAsset = false;
947         Объявляет — FScopeLock Lock(&TagDataMapCriticalSection);
948         Записывает в bIsAsset значение ClassInfoMap.Contains(Class.Metadata)
951         Если (bIsAsset)
953           Объявляет — const FMetaSoundAssetKey RefKey(Class.Metadata);
954           Вызывает VisitFunction(RefKey)
955           Вызывает Children.Add(RefKey)
962   Иначе
964     Перебор — for (const FMetaSoundAssetKey& RefKey : ClassInfo.DocInfo.ReferencedAssetKeys)
966       Вызывает VisitFunction(RefKey)
968     Вызывает Children.Append(MoveTemp(ClassInfo.DocInfo.ReferencedAssetKeys))
972 Вызывает VisitFunction(ReferencedKey)
973 Вызывает Children.Add(ReferencedKey)
974 Возвращает Children
```

<a id="sym-680282"></a>

## Metasound::Engine::FMetaSoundAssetManager::RebuildDenyListCache

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 979 · function

```
void Metasound::Engine::FMetaSoundAssetManager::RebuildDenyListCache(const UAssetManager & InAssetManager)
```

AST · строки 979–981

```
980 Пустое тело функции.
```

<a id="sym-680283"></a>

## Metasound::Engine::FMetaSoundAssetManager::RegisterAssetClassesInDirectories

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 983 · function

```
void Metasound::Engine::FMetaSoundAssetManager::RegisterAssetClassesInDirectories(const TArray<FMetaSoundAssetDirectory> & InDirectories)
```

AST · строки 983–999

```
985 Объявляет — TArray<FDirectoryPath> Directories;
986 Вызывает Algo::Transform(InDirectories, Directories, [](const FMetaSoundAssetDirectory& AssetDir) { return AssetDir.Directory; })
988 Объявляет — Frontend::FMetaSoundAssetRegistrationOptions RegOptions = GetRegistrationOptions();
990 Вызывает SearchAndIterateDirectoryAssets(Directories, [this, RegOptions](const FAssetData& AssetData) { AddOrLoadAndUpdateFromObjectAsync(AssetData, [RegOptions](FMetaSoundAssetKey, UObject& AssetObject) { FMetasoundAssetBase* MetaSoundAsset = Metasound::IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(&AssetObject); check(MetaSoundAsset); MetaSoundAsset->UpdateAndRegisterForExecution(RegOptions); }); })
```

<a id="sym-680284"></a>

## Metasound::Engine::FMetaSoundAssetManager::RegisterAssetClassesInDirectories::__anond4cd9bd70b02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 986 · function

```
Metasound::Engine::FMetaSoundAssetManager::RegisterAssetClassesInDirectories::__anond4cd9bd70b02(const FMetaSoundAssetDirectory& AssetDir)
```

Лямбда AST · строки 986–986

```
986 Захват лямбды — []
986 Возвращает AssetDir.Directory
```

<a id="sym-680285"></a>

## Metasound::Engine::FMetaSoundAssetManager::RegisterAssetClassesInDirectories::__anond4cd9bd70c02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 991 · function

```
Metasound::Engine::FMetaSoundAssetManager::RegisterAssetClassesInDirectories::__anond4cd9bd70c02(const FAssetData& AssetData)
```

Лямбда AST · строки 991–998

```
990 Захват лямбды — [this, RegOptions]
992 Вызывает AddOrLoadAndUpdateFromObjectAsync(AssetData, [RegOptions](FMetaSoundAssetKey, UObject& AssetObject) { FMetasoundAssetBase* MetaSoundAsset = Metasound::IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(&AssetObject); check(MetaSoundAsset); MetaSoundAsset->UpdateAndRegisterForExecution(RegOptions); })
```

<a id="sym-680286"></a>

## Metasound::Engine::FMetaSoundAssetManager::RegisterAssetClassesInDirectories::__anond4cd9bd70c02::__anond4cd9bd70d02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 993 · function

```
Metasound::Engine::FMetaSoundAssetManager::RegisterAssetClassesInDirectories::__anond4cd9bd70c02::__anond4cd9bd70d02(FMetaSoundAssetKey, UObject& AssetObject)
```

Лямбда AST · строки 993–997

```
992 Захват лямбды — [RegOptions]
994 Объявляет — FMetasoundAssetBase* MetaSoundAsset = Metasound::IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(&AssetObject);
995 Вызывает check(MetaSoundAsset)
996 Вызывает MetaSoundAsset->UpdateAndRegisterForExecution(RegOptions)
```

<a id="sym-680287"></a>

## Metasound::Engine::FMetaSoundAssetManager::RemoveAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1001 · function

```
void Metasound::Engine::FMetaSoundAssetManager::RemoveAsset(const UObject & InObject)
```

AST · строки 1001–1019

```
1003 Объявляет — using namespace Frontend;
1006 Если (UPackage* Package = InObject.GetPackage(); Package && Package->HasAnyPackageFlags(PKG_ForDiffing))
1008   Завершает вызов без значения
1011 Объявляет — TScriptInterface<const IMetaSoundDocumentInterface> DocInterface(&InObject);
1012 Вызывает check(DocInterface.GetObject())
1013 Объявляет — const FMetasoundFrontendDocument& Document = DocInterface->GetConstDocument();
1014 Объявляет — const FMetasoundFrontendClassMetadata& Metadata = Document.RootGraph.Metadata;
1016 Объявляет — const FTopLevelAssetPath AssetPath(&InObject);
1017 Объявляет — const FMetaSoundAssetKey AssetKey(Metadata.GetClassName(), Metadata.GetVersion());
1018 Вызывает AssetSubsystemPrivate::RemoveClassInfo(GetTransactor(), TagDataMapCriticalSection, ClassInfoMap, AssetKey, AssetPath)
```

<a id="sym-680288"></a>

## Metasound::Engine::FMetaSoundAssetManager::RemoveAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1021 · function

```
void Metasound::Engine::FMetaSoundAssetManager::RemoveAsset(const FAssetData & InAssetData)
```

AST · строки 1021–1037

```
1023 Объявляет — using namespace Frontend;
1025 Объявляет — const FMetaSoundAssetClassInfo ClassInfo(InAssetData);
1026 Если (ClassInfo.bIsValid)
1028   Если (IDocumentBuilderRegistry* BuilderRegistry = IDocumentBuilderRegistry::Get())
1030     Объявляет — constexpr bool bForceUnregister = true;
1031     Вызывает BuilderRegistry->FinishBuilding(ClassInfo.ClassName, ClassInfo.AssetPath, bForceUnregister)
1034   Объявляет — const FMetaSoundAssetKey AssetKey(ClassInfo.ClassName, ClassInfo.Version);
1035   Вызывает AssetSubsystemPrivate::RemoveClassInfo(GetTransactor(), TagDataMapCriticalSection, ClassInfoMap, AssetKey, ClassInfo.AssetPath)
```

<a id="sym-680289"></a>

## Metasound::Engine::FMetaSoundAssetManager::RemoveLoadingDependencies

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1040 · function

```
void Metasound::Engine::FMetaSoundAssetManager::RemoveLoadingDependencies(int32 InLoadID)
```

AST · строки 1040–1047

```
1042 Объявляет — auto IsEqualID = [InLoadID](const FMetaSoundAsyncAssetDependencies& InDependencies) -> bool { return (InDependencies.LoadID == InLoadID); };
1046 Вызывает LoadingDependencies.RemoveAllSwap(IsEqualID)
```

<a id="sym-680290"></a>

## Metasound::Engine::FMetaSoundAssetManager::RemoveLoadingDependencies::__anond4cd9bd70e02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1043 · function

```
bool Metasound::Engine::FMetaSoundAssetManager::RemoveLoadingDependencies::__anond4cd9bd70e02(const FMetaSoundAsyncAssetDependencies& InDependencies)
```

Лямбда AST · строки 1043–1045

```
1042 Захват лямбды — [InLoadID]
1044 Возвращает (InDependencies.LoadID == InLoadID)
```

<a id="sym-680291"></a>

## Metasound::Engine::FMetaSoundAssetManager::RenameAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1050 · function

```
void Metasound::Engine::FMetaSoundAssetManager::RenameAsset(const FAssetData & InAssetData,const FString & InOldObjectPath)
```

AST · строки 1050–1065

```
1052 Объявляет — using namespace Frontend;
1054 Объявляет — FMetasoundAssetBase* MetaSoundAsset = GetAsAsset(*InAssetData.GetAsset());
1055 Вызывает check(MetaSoundAsset)
1057 Объявляет — FMetaSoundAssetClassInfo ClassInfo(InAssetData);
1058 Если (ensureAlways(ClassInfo.bIsValid))
1060   Объявляет — const FMetaSoundAssetKey AssetKey(ClassInfo.ClassName, ClassInfo.Version);
1061   Объявляет — const FTopLevelAssetPath OldPath(InOldObjectPath);
1062   Вызывает AssetSubsystemPrivate::RemoveClassInfo(GetTransactor(), TagDataMapCriticalSection, ClassInfoMap, AssetKey, OldPath)
1063   Вызывает AssetSubsystemPrivate::AddClassInfo(GetTransactor(), TagDataMapCriticalSection, ClassInfoMap, MoveTemp(ClassInfo))
```

<a id="sym-680292"></a>

## Metasound::Engine::FMetaSoundAssetManager::ReplaceReferencesInAssetInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1068 · function

```
bool Metasound::Engine::FMetaSoundAssetManager::ReplaceReferencesInAssetInternal(UObject * MetaSoundObject,const TMap<FNodeRegistryKey,FNodeRegistryKey> & InOldToNewReferenceKeys) const
```

AST · строки 1068–1083

```
1070 Вызывает MetaSoundObject->Modify()
1071 Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(MetaSoundObject);
1072 Объявляет — const bool bDependencyUpdated = Builder.UpdateDependencyRegistryData(InOldToNewReferenceKeys);
1073 Если (bDependencyUpdated)
1075   Вызывает Builder.RemoveUnusedDependencies()
1076   Если (FMetasoundAssetBase* AssetBase = GetAsAsset(*MetaSoundObject); ensure(AssetBase))
1078     Вызывает AssetBase->RebuildReferencedAssetClasses()
1080   Возвращает true
1082 Возвращает false
```

<a id="sym-680293"></a>

## Metasound::Engine::FMetaSoundAssetManager::ReplaceReferencesInAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1085 · function

```
bool Metasound::Engine::FMetaSoundAssetManager::ReplaceReferencesInAsset(TScriptInterface<IMetaSoundDocumentInterface> InMetaSound,const Frontend::FNodeRegistryKey & OldClassKey,const Frontend::FNodeRegistryKey & NewClassKey) const
```

AST · строки 1085–1114

```
1087 Объявляет — using namespace Frontend;
1089 Объявляет — bool bReferencesReplaced = false;
1091 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1092   Если (!NewClassKey.IsValid())
1094     Возвращает bReferencesReplaced
1097   Если (UObject* MetaSoundObject = InMetaSound.GetObject())
1099     Объявляет — FMetaSoundClassInfo ClassInfo;
1100     Объявляет — const bool bNewClassExists = ISearchEngine::Get().FindClassWithHighestVersion(NewClassKey.ClassName, ClassInfo);
1101     Если (bNewClassExists)
1103       Объявляет — TMap<FNodeRegistryKey, FNodeRegistryKey> OldToNewReferenceKeys = { { OldClassKey, NewClassKey } };
1104       Записывает в bReferencesReplaced значение ReplaceReferencesInAssetInternal(MetaSoundObject, OldToNewReferenceKeys)
1106     Иначе
1108       Вызывает UE_LOGF(LogMetaSound, Display, "Cannot replace references in MetaSound asset '%ls': NewClass '%ls' does not exist", *InMetaSound.GetObject()->GetFullName(), *NewClassKey.ToString())
1113 Возвращает bReferencesReplaced
```

<a id="sym-680294"></a>

## Metasound::Engine::FMetaSoundAssetManager::ReplaceReferencesInDirectory

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1116 · function

```
bool Metasound::Engine::FMetaSoundAssetManager::ReplaceReferencesInDirectory(const TArray<FMetaSoundAssetDirectory> & InDirectories,const Frontend::FNodeRegistryKey & OldClassKey,const Frontend::FNodeRegistryKey & NewClassKey) const
```

AST · строки 1116–1151

```
1118 Объявляет — using namespace Frontend;
1120 Объявляет — bool bReferencesReplaced = false;
1122 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1123   Если (!NewClassKey.IsValid())
1125     Возвращает bReferencesReplaced
1128   Объявляет — FMetaSoundClassInfo ClassInfo;
1129   Объявляет — const bool bNewClassExists = ISearchEngine::Get().FindClassWithHighestVersion(NewClassKey.ClassName, ClassInfo);
1130   Если (bNewClassExists)
1132     Объявляет — TArray<FDirectoryPath> Directories;
1133     Вызывает Algo::Transform(InDirectories, Directories, [](const FMetaSoundAssetDirectory& AssetDir) { return AssetDir.Directory; })
1135     Объявляет — TMap<FNodeRegistryKey, FNodeRegistryKey> OldToNewReferenceKeys = { { OldClassKey, NewClassKey } };
1136     Вызывает SearchAndIterateDirectoryAssets(Directories, [this, &bReferencesReplaced, &OldToNewReferenceKeys](const FAssetData& AssetData) { if (UObject* MetaSoundObject = AssetData.GetAsset()) { bReferencesReplaced |= ReplaceReferencesInAssetInternal(MetaSoundObject, OldToNewReferenceKeys); } })
1144   Иначе
1146     Вызывает UE_LOGF(LogMetaSound, Display, "Cannot replace references in MetaSound assets found in given directory/directories: NewClass '%ls' does not exist", *NewClassKey.ToString())
1150 Возвращает bReferencesReplaced
```

<a id="sym-680295"></a>

## Metasound::Engine::FMetaSoundAssetManager::ReplaceReferencesInDirectory::__anond4cd9bd70f02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1133 · function

```
Metasound::Engine::FMetaSoundAssetManager::ReplaceReferencesInDirectory::__anond4cd9bd70f02(const FMetaSoundAssetDirectory& AssetDir)
```

Лямбда AST · строки 1133–1133

```
1133 Захват лямбды — []
1133 Возвращает AssetDir.Directory
```

<a id="sym-680296"></a>

## Metasound::Engine::FMetaSoundAssetManager::ReplaceReferencesInDirectory::__anond4cd9bd71002

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1137 · function

```
Metasound::Engine::FMetaSoundAssetManager::ReplaceReferencesInDirectory::__anond4cd9bd71002(const FAssetData& AssetData)
```

Лямбда AST · строки 1137–1142

```
1136 Захват лямбды — [this, &bReferencesReplaced, &OldToNewReferenceKeys]
1138 Если (UObject* MetaSoundObject = AssetData.GetAsset())
1140   Обновляет bReferencesReplaced операцией |= с ReplaceReferencesInAssetInternal(MetaSoundObject, OldToNewReferenceKeys)
```

<a id="sym-680297"></a>

## Metasound::Engine::FMetaSoundAssetManager::RequestAsyncLoadReferencedAssets

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1155 · function

```
void Metasound::Engine::FMetaSoundAssetManager::RequestAsyncLoadReferencedAssets(FMetasoundAssetBase & InAssetBase,const TSet<FSoftObjectPath> * Paths)
```

AST · строки 1155–1197

```
1157 Если (Paths && !Paths->IsEmpty())
1159   Если (UObject* OwningAsset = InAssetBase.GetOwningAsset())
1161     Объявляет — TArray<FSoftObjectPath> PathsToLoad = Paths->Array();
1164     Если (FMetaSoundAsyncAssetDependencies* ExistingAsyncLoad = FindLoadingDependencies(OwningAsset))
1166       Если (ExistingAsyncLoad->Dependencies == PathsToLoad)
1169         Завершает вызов без значения
1173     Объявляет — int32 AsyncLoadID = AsyncLoadIDCounter++;
1175     Объявляет — auto AssetsLoadedDelegate = [AsyncLoadID]() { if (FMetaSoundAssetManager* ThisManager = FMetaSoundAssetManager::Get()) { ThisManager->OnReferencedAssetsLoaded(AsyncLoadID); } };
1184     Объявляет — FMetaSoundAsyncAssetDependencies& AsyncDependencies = LoadingDependencies.AddDefaulted_GetRef();
1186     Записывает в AsyncDependencies.LoadID значение AsyncLoadID
1187     Записывает в AsyncDependencies.MetaSound значение OwningAsset
1188     Записывает в AsyncDependencies.Dependencies значение PathsToLoad
1189     Записывает в AsyncDependencies.StreamableHandle значение StreamableManager.RequestAsyncLoad(PathsToLoad, AssetsLoadedDelegate)
1191   Иначе
1193     Вызывает UE_LOGF(LogMetaSound, Error, "Cannot load async asset as FMetasoundAssetBase null owning UObject")
```

<a id="sym-680298"></a>

## Metasound::Engine::FMetaSoundAssetManager::RequestAsyncLoadReferencedAssets::__anond4cd9bd71102

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1176 · function

```
Metasound::Engine::FMetaSoundAssetManager::RequestAsyncLoadReferencedAssets::__anond4cd9bd71102()
```

Лямбда AST · строки 1176–1181

```
1175 Захват лямбды — [AsyncLoadID]
1177 Если (FMetaSoundAssetManager* ThisManager = FMetaSoundAssetManager::Get())
1179   Вызывает ThisManager->OnReferencedAssetsLoaded(AsyncLoadID)
```

<a id="sym-680299"></a>

## Metasound::Engine::FMetaSoundAssetManager::ReregisterLoadedAssets

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1200 · function

```
void Metasound::Engine::FMetaSoundAssetManager::ReregisterLoadedAssets() const
```

AST · строки 1200–1234

```
1202 Объявляет — using namespace Frontend;
1204 Объявляет — IMetasoundUObjectRegistry& ObjectRegistry = IMetasoundUObjectRegistry::Get();
1205 Объявляет — TSet<FMetasoundAssetBase*> ToReregister;
1208 Объявляет — FScopeLock Lock(&TagDataMapCriticalSection);
1210 Перебор — for (const TPair<FMetaSoundAssetKey, TArray<FMetaSoundAssetClassInfo>>& KeyInfoPair : ClassInfoMap)
1212   Если (!KeyInfoPair.Value.IsEmpty())
1214     Объявляет — const FMetaSoundAssetClassInfo& ClassInfo = KeyInfoPair.Value.Last();
1215     Если (UObject* Object = FSoftObjectPath(ClassInfo.AssetPath, { }).ResolveObject())
1217       Если (FMetasoundAssetBase* Asset = ObjectRegistry.GetObjectAsAssetBase(Object); Asset && Asset->IsRegistered())
1219         Вызывает ToReregister.Add(Asset)
1227 Объявляет — const Frontend::FMetaSoundAssetRegistrationOptions RegOptions = GetRegistrationOptions();
1228 Перебор — for (FMetasoundAssetBase* AssetToReregister : ToReregister)
1230   Вызывает check(AssetToReregister)
1231   Вызывает AssetToReregister->UnregisterGraphWithFrontend()
1232   Вызывает AssetToReregister->UpdateAndRegisterForExecution(RegOptions)
```

<a id="sym-680300"></a>

## Metasound::Engine::FMetaSoundAssetManager::SearchAndIterateDirectoryAssets

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1236 · function

```
void Metasound::Engine::FMetaSoundAssetManager::SearchAndIterateDirectoryAssets(const TArray<FDirectoryPath> & InDirectories,TFunctionRef<void (const FAssetData &)> InFunction) const
```

AST · строки 1236–1261

```
1238 Если (InDirectories.IsEmpty())
1240   Завершает вызов без значения
1243 Объявляет — UAssetManager& AssetManager = UAssetManager::Get();
1245 Объявляет — FAssetManagerSearchRules Rules;
1246 Перебор — for (const FDirectoryPath& Path : InDirectories)
1248   Вызывает Rules.AssetScanPaths.Add(*Path.Path)
1251 Вызывает Metasound::IMetasoundUObjectRegistry::Get().IterateRegisteredUClasses([&](UClass& RegisteredClass) { Rules.AssetBaseClass = &RegisteredClass; TArray<FAssetData> MetaSoundAssets; AssetManager.SearchAssetRegistryPaths(MetaSoundAssets, Rules); for (const FAssetData& AssetData : MetaSoundAssets) { InFunction(AssetData); } })
```

<a id="sym-680301"></a>

## Metasound::Engine::FMetaSoundAssetManager::SearchAndIterateDirectoryAssets::__anond4cd9bd71202

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1252 · function

```
Metasound::Engine::FMetaSoundAssetManager::SearchAndIterateDirectoryAssets::__anond4cd9bd71202(UClass& RegisteredClass)
```

Лямбда AST · строки 1252–1260

```
1251 Захват лямбды — [&]
1253 Записывает в Rules.AssetBaseClass значение &RegisteredClass
1254 Объявляет — TArray<FAssetData> MetaSoundAssets;
1255 Вызывает AssetManager.SearchAssetRegistryPaths(MetaSoundAssets, Rules)
1256 Перебор — for (const FAssetData& AssetData : MetaSoundAssets)
1258   Вызывает InFunction(AssetData)
```

<a id="sym-680302"></a>

## Metasound::Engine::FMetaSoundAssetManager::SetCanNotifyAssetTagScanComplete

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1264 · function

```
void Metasound::Engine::FMetaSoundAssetManager::SetCanNotifyAssetTagScanComplete()
```

Выполняет присваивание bNotifyTagDataScanComplete из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1264–1267

```
1266 Записывает в bNotifyTagDataScanComplete значение true
```

<a id="sym-680303"></a>

## Metasound::Engine::FMetaSoundAssetManager::SetLogActiveAssetsOnShutdown

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1270 · function

```
void Metasound::Engine::FMetaSoundAssetManager::SetLogActiveAssetsOnShutdown(bool bInLogActiveAssetsOnShutdown)
```

Выполняет присваивание bLogActiveAssetsOnShutdown из bInLogActiveAssetsOnShutdown. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1270–1273

```
1272 Записывает в bLogActiveAssetsOnShutdown значение bInLogActiveAssetsOnShutdown
```

<a id="sym-680304"></a>

## Metasound::Engine::FMetaSoundAssetManager::TryLoadAssetFromKey

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1275 · function

```
FMetasoundAssetBase * Metasound::Engine::FMetaSoundAssetManager::TryLoadAssetFromKey(const FMetaSoundAssetKey & InAssetKey) const
```

AST · строки 1275–1285

```
1277 Объявляет — FTopLevelAssetPath ObjectPath = FindAssetPath(InAssetKey);
1278 Если (ObjectPath.IsValid())
1280   Объявляет — const FSoftObjectPath SoftPath(ObjectPath);
1281   Возвращает TryLoadAsset(SoftPath)
1284 Возвращает nullptr
```

<a id="sym-680305"></a>

## Metasound::Engine::FMetaSoundAssetManager::TryGetAssetIDFromClassName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1287 · function

```
bool Metasound::Engine::FMetaSoundAssetManager::TryGetAssetIDFromClassName(const FMetasoundFrontendClassName & InClassName,FGuid & OutGuid) const
```

AST · строки 1287–1290

```
1289 Возвращает FGuid::Parse(InClassName.Name.ToString(), OutGuid)
```

<a id="sym-680306"></a>

## Metasound::Engine::FMetaSoundAssetManager::TryLoadAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1292 · function

```
FMetasoundAssetBase * Metasound::Engine::FMetaSoundAssetManager::TryLoadAsset(const FSoftObjectPath & InObjectPath) const
```

AST · строки 1292–1300

```
1294 Объявляет — UObject* MetaSoundObject = InObjectPath.ResolveObject();
1295 Если (!MetaSoundObject)
1297   Записывает в MetaSoundObject значение InObjectPath.TryLoad()
1299 Возвращает Metasound::IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(MetaSoundObject)
```

<a id="sym-680307"></a>

## Metasound::Engine::FMetaSoundAssetManager::TryLoadReferencedAssets

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1302 · function

```
bool Metasound::Engine::FMetaSoundAssetManager::TryLoadReferencedAssets(const FMetasoundAssetBase & InAssetBase,TArray<FMetasoundAssetBase * > & OutReferencedAssets) const
```

AST · строки 1302–1327

```
1304 Объявляет — using namespace Frontend;
1306 Объявляет — bool bSucceeded = true;
1307 Вызывает OutReferencedAssets.Reset()
1309 Объявляет — TArray<FMetasoundAssetBase*> ReferencedAssets;
1310 Объявляет — const TSet<FString>& AssetClassKeys = InAssetBase.GetReferencedAssetClassKeys();
1311 Перебор — for (const FString& KeyString : AssetClassKeys)
1313   Объявляет — FNodeRegistryKey Key;
1314   Вызывает FNodeRegistryKey::Parse(KeyString, Key)
1315   Если (FMetasoundAssetBase* MetaSound = TryLoadAssetFromKey(Key))
1317     Вызывает OutReferencedAssets.Add(MetaSound)
1319   Иначе
1321     Вызывает UE_LOGF(LogMetaSound, Error, "Failed to find or load referenced MetaSound asset with key '%ls'", *KeyString)
1322     Записывает в bSucceeded значение false
1326 Возвращает bSucceeded
```

<a id="sym-680308"></a>

## Metasound::Engine::FMetaSoundAssetManager::UnregisterAssetClassesInDirectories

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1329 · function

```
void Metasound::Engine::FMetaSoundAssetManager::UnregisterAssetClassesInDirectories(const TArray<FMetaSoundAssetDirectory> & InDirectories)
```

AST · строки 1329–1363

```
1331 Объявляет — TArray<FDirectoryPath> Directories;
1332 Вызывает Algo::Transform(InDirectories, Directories, [](const FMetaSoundAssetDirectory& AssetDir) { return AssetDir.Directory; })
1334 Вызывает SearchAndIterateDirectoryAssets(Directories, [this](const FAssetData& AssetData) { using namespace Frontend; if (AssetData.IsAssetLoaded()) { FMetasoundAssetBase* MetaSoundAsset = Metasound::IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(AssetData.GetAsset()); check(MetaSoundAsset); MetaSoundAsset->UnregisterGraphWithFrontend(); RemoveAsset(AssetData); } else { const FMetaSoundAssetClassInfo ClassInfo(AssetData); if (ensureAlways(ClassInfo.bIsValid)) { const FMetaSoundAssetKey AssetKey(ClassInfo.ClassName, ClassInfo.Version); const FNodeRegistryKey RegistryKey = FNodeRegistryKey(AssetKey); const bool bIsRegistered = FMetasoundFrontendRegistryContainer::Get()->IsNodeRegistered(RegistryKey); if (bIsRegistered) { FMetasoundFrontendRegistryContainer::Get()->UnregisterNode(RegistryKey); const FTopLevelAssetPath AssetPath(AssetData.PackageName, AssetData.AssetName); AssetSubsystemPrivate::RemoveClassInfo(GetTransactor(), TagDataMapCriticalSection, ClassInfoMap, AssetKey, AssetPath); } } } })
```

<a id="sym-680309"></a>

## Metasound::Engine::FMetaSoundAssetManager::UnregisterAssetClassesInDirectories::__anond4cd9bd71302

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1332 · function

```
Metasound::Engine::FMetaSoundAssetManager::UnregisterAssetClassesInDirectories::__anond4cd9bd71302(const FMetaSoundAssetDirectory& AssetDir)
```

Лямбда AST · строки 1332–1332

```
1332 Захват лямбды — []
1332 Возвращает AssetDir.Directory
```

<a id="sym-680310"></a>

## Metasound::Engine::FMetaSoundAssetManager::UnregisterAssetClassesInDirectories::__anond4cd9bd71402

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1335 · function

```
Metasound::Engine::FMetaSoundAssetManager::UnregisterAssetClassesInDirectories::__anond4cd9bd71402(const FAssetData& AssetData)
```

Лямбда AST · строки 1335–1362

```
1334 Захват лямбды — [this]
1336 Объявляет — using namespace Frontend;
1338 Если (AssetData.IsAssetLoaded())
1340   Объявляет — FMetasoundAssetBase* MetaSoundAsset = Metasound::IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(AssetData.GetAsset());
1341   Вызывает check(MetaSoundAsset)
1342   Вызывает MetaSoundAsset->UnregisterGraphWithFrontend()
1344   Вызывает RemoveAsset(AssetData)
1346 Иначе
1348   Объявляет — const FMetaSoundAssetClassInfo ClassInfo(AssetData);
1349   Если (ensureAlways(ClassInfo.bIsValid))
1351     Объявляет — const FMetaSoundAssetKey AssetKey(ClassInfo.ClassName, ClassInfo.Version);
1352     Объявляет — const FNodeRegistryKey RegistryKey = FNodeRegistryKey(AssetKey);
1353     Объявляет — const bool bIsRegistered = FMetasoundFrontendRegistryContainer::Get()->IsNodeRegistered(RegistryKey);
1354     Если (bIsRegistered)
1356       Вызывает FMetasoundFrontendRegistryContainer::Get()->UnregisterNode(RegistryKey)
1357       Объявляет — const FTopLevelAssetPath AssetPath(AssetData.PackageName, AssetData.AssetName);
1358       Вызывает AssetSubsystemPrivate::RemoveClassInfo(GetTransactor(), TagDataMapCriticalSection, ClassInfoMap, AssetKey, AssetPath)
```

<a id="sym-680311"></a>

## Metasound::Engine::FMetaSoundAssetManager::SetAccessFlagsOnAssetsInFolders

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1366 · function

```
FMetaSoundAssetManager::FVersionAssetResults Metasound::Engine::FMetaSoundAssetManager::SetAccessFlagsOnAssetsInFolders(const TArray<FString> & FolderPaths,EMetasoundFrontendClassAccessFlags Flags,bool bRecursePaths) const
```

AST · строки 1366–1427

```
1368 Объявляет — TArray<FTopLevelAssetPath> ClassNames;
1369 Вызывает IMetasoundUObjectRegistry::Get().IterateRegisteredUClasses([&ClassNames](UClass& InClass) { ClassNames.Add(InClass.GetClassPathName()); })
1374 Объявляет — FARFilter Filter;
1375 Записывает в Filter.ClassPaths значение ClassNames
1376 Записывает в Filter.bRecursivePaths значение bRecursePaths
1377 Записывает в Filter.bRecursiveClasses значение true
1378 Вызывает Algo::Transform(FolderPaths, Filter.PackagePaths, [](const FString& PackagePath) { return FName(*PackagePath); })
1383 Объявляет — FVersionAssetResults Results;
1384 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
1386 Если (AssetRegistryModule.Get().IsGathering())
1388   Вызывает UE_LOGF(LogMetaSound, Error, "Asset Registry is still scanning, wait to update MetaSound AccessFlags in given folder(s) until initial scan is complete.")
1389   Возвращает Results
1392 Вызывает AssetRegistryModule.Get().EnumerateAssets(Filter, [&Flags, &Results](const FAssetData& AssetData) { using namespace Frontend; const FTopLevelAssetPath PackagePath(AssetData.PackageName, AssetData.AssetName); const FMetaSoundAssetClassInfo ClassInfo(AssetData); if (ClassInfo.bIsValid) { if (ClassInfo.AccessFlags == Flags) { Results.PackagesUpToDate.Add(PackagePath); UE_LOGF(LogMetaSound, Display, "MetaSound '%ls' already has given flag(s), skipping update.", *AssetData.GetFullName()); return true; } } UObject* MetaSoundObject = AssetData.GetAsset(); FMetasoundAssetBase* MetaSound = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(MetaSoundObject); if (MetaSound) { FMetaSoundFrontendDocumentBuilder& DocBuilder = FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(MetaSoundObject); constexpr bool bAlwaysMarkDirty = true; MetaSoundObject->Modify(bAlwaysMarkDirty); Results.PackagesToReserialize.Add(AssetData.GetPackage()); DocBuilder.SetAccessFlags(Flags); UE_LOGF(LogMetaSound, Display, "MetaSound '%ls' access flags updated.", *AssetData.GetFullName()); return true; } Results.FailedPackages.Add(PackagePath); UE_LOGF(LogMetaSound, Error, "MetaSound asset '%ls' failed to load: asset AccessFlags not updated.", *AssetData.GetFullName()); return true; })
1426 Возвращает Results
```

<a id="sym-680312"></a>

## Metasound::Engine::FMetaSoundAssetManager::SetAccessFlagsOnAssetsInFolders::__anond4cd9bd71502

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1370 · function

```
Metasound::Engine::FMetaSoundAssetManager::SetAccessFlagsOnAssetsInFolders::__anond4cd9bd71502(UClass& InClass)
```

Лямбда AST · строки 1370–1372

```
1369 Захват лямбды — [&ClassNames]
1371 Вызывает ClassNames.Add(InClass.GetClassPathName())
```

<a id="sym-680313"></a>

## Metasound::Engine::FMetaSoundAssetManager::SetAccessFlagsOnAssetsInFolders::__anond4cd9bd71602

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1379 · function

```
Metasound::Engine::FMetaSoundAssetManager::SetAccessFlagsOnAssetsInFolders::__anond4cd9bd71602(const FString& PackagePath)
```

Лямбда AST · строки 1379–1381

```
1378 Захват лямбды — []
1380 Возвращает FName(*PackagePath)
```

<a id="sym-680314"></a>

## Metasound::Engine::FMetaSoundAssetManager::SetAccessFlagsOnAssetsInFolders::__anond4cd9bd71702

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1393 · function

```
Metasound::Engine::FMetaSoundAssetManager::SetAccessFlagsOnAssetsInFolders::__anond4cd9bd71702(const FAssetData& AssetData)
```

Лямбда AST · строки 1393–1424

```
1392 Захват лямбды — [&Flags, &Results]
1394 Объявляет — using namespace Frontend;
1396 Объявляет — const FTopLevelAssetPath PackagePath(AssetData.PackageName, AssetData.AssetName);
1397 Объявляет — const FMetaSoundAssetClassInfo ClassInfo(AssetData);
1398 Если (ClassInfo.bIsValid)
1400   Если (ClassInfo.AccessFlags == Flags)
1402     Вызывает Results.PackagesUpToDate.Add(PackagePath)
1403     Вызывает UE_LOGF(LogMetaSound, Display, "MetaSound '%ls' already has given flag(s), skipping update.", *AssetData.GetFullName())
1404     Возвращает true
1408 Объявляет — UObject* MetaSoundObject = AssetData.GetAsset();
1409 Объявляет — FMetasoundAssetBase* MetaSound = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(MetaSoundObject);
1410 Если (MetaSound)
1412   Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(MetaSoundObject);
1413   Объявляет — constexpr bool bAlwaysMarkDirty = true;
1414   Вызывает MetaSoundObject->Modify(bAlwaysMarkDirty)
1415   Вызывает Results.PackagesToReserialize.Add(AssetData.GetPackage())
1416   Вызывает DocBuilder.SetAccessFlags(Flags)
1417   Вызывает UE_LOGF(LogMetaSound, Display, "MetaSound '%ls' access flags updated.", *AssetData.GetFullName())
1418   Возвращает true
1421 Вызывает Results.FailedPackages.Add(PackagePath)
1422 Вызывает UE_LOGF(LogMetaSound, Error, "MetaSound asset '%ls' failed to load: asset AccessFlags not updated.", *AssetData.GetFullName())
1423 Возвращает true
```

<a id="sym-680315"></a>

## Metasound::Engine::FMetaSoundAssetManager::VersionAssetsInFolders

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1429 · function

```
FMetaSoundAssetManager::FVersionAssetResults Metasound::Engine::FMetaSoundAssetManager::VersionAssetsInFolders(const TArray<FString> & FolderPaths,bool bRecursePaths) const
```

AST · строки 1429–1517

```
1431 Объявляет — TArray<FTopLevelAssetPath> ClassNames;
1432 Вызывает IMetasoundUObjectRegistry::Get().IterateRegisteredUClasses([&ClassNames](UClass& InClass) { ClassNames.Add(InClass.GetClassPathName()); })
1437 Объявляет — FARFilter Filter;
1438 Записывает в Filter.ClassPaths значение ClassNames
1439 Записывает в Filter.bRecursivePaths значение bRecursePaths
1440 Записывает в Filter.bRecursiveClasses значение true
1441 Вызывает Algo::Transform(FolderPaths, Filter.PackagePaths, [](const FString& PackagePath) { return FName(*PackagePath); })
1446 Объявляет — FVersionAssetResults Results;
1447 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
1449 Если (AssetRegistryModule.Get().IsGathering())
1451   Вызывает UE_LOGF(LogMetaSound, Error, "Asset Registry is still scanning, wait to version MetaSound assets in given folder(s) until initial scan is complete.")
1452   Возвращает Results
1455 Вызывает AssetRegistryModule.Get().EnumerateAssets(Filter, [&Results](const FAssetData& AssetData) { using namespace Frontend; const FTopLevelAssetPath PackagePath(AssetData.PackageName, AssetData.AssetName); const FMetaSoundAssetClassInfo ClassInfo(AssetData); // Loaded assets will have likely versioned already, so data is already likely correct. const bool bWasLoaded = AssetData.IsAssetLoaded(); if (!bWasLoaded && ClassInfo.bIsValid) { if (ClassInfo.DocInfo.DocumentVersion >= FVersioningManager::GetMaxDocumentVersion()) { Results.PackagesUpToDate.Add(PackagePath); UE_LOGF(LogMetaSound, Display, "MetaSound '%ls' already versioned & contains valid asset tags. Skipping reserialization.", *AssetData.GetFullName()); return true; } } UObject* MetaSoundObject = AssetData.GetAsset(); FMetasoundAssetBase* MetaSound = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(MetaSoundObject); if (MetaSound) { FVersioningManager::Get().WaitUntilVersioningComplete(*MetaSoundObject); bool bVersioned = MetaSound->GetVersionedOnLoad(); TScriptInterface<IMetaSoundDocumentInterface> DocInterface(MetaSoundObject); const FMetasoundFrontendDocumentMetadata& DocMetadata = DocInterface->GetConstDocument().Metadata; FString DocVersion; if (bVersioned) { DocVersion = DocMetadata.Version.Number.ToString(); } else { FVersioningManager::Get().VersionAssetAsync(*MetaSoundObject, false /* bIsDeterministic */); FVersioningManager::Get().WaitUntilVersioningComplete(*MetaSoundObject); bVersioned = MetaSound->GetVersionedOnLoad(); } constexpr bool bAlwaysMarkDirty = true; MetaSoundObject->Modify(bAlwaysMarkDirty); if (bVersioned) { UE_LOGF(LogMetaSound, Display, "MetaSound '%ls' document versioned to %ls", *AssetData.GetFullName(), *DocVersion); Results.PackagesToReserialize.Add(AssetData.GetPackage()); return true; } else { Results.PackagesToReserialize.Add(AssetData.GetPackage()); UE_LOGF(LogMetaSound, Display, "MetaSound '%ls' already opened but not versioned. Reserializing to ensure tags updated.", *AssetData.GetFullName()); return true; } } Results.FailedPackages.Add(PackagePath); UE_LOGF(LogMetaSound, Error, "MetaSound asset '%ls' failed to load: asset document not versioned/tags updated.", *AssetData.GetFullName()); return true; })
1516 Возвращает Results
```

<a id="sym-680316"></a>

## Metasound::Engine::FMetaSoundAssetManager::VersionAssetsInFolders::__anond4cd9bd71802

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1433 · function

```
Metasound::Engine::FMetaSoundAssetManager::VersionAssetsInFolders::__anond4cd9bd71802(UClass& InClass)
```

Лямбда AST · строки 1433–1435

```
1432 Захват лямбды — [&ClassNames]
1434 Вызывает ClassNames.Add(InClass.GetClassPathName())
```

<a id="sym-680317"></a>

## Metasound::Engine::FMetaSoundAssetManager::VersionAssetsInFolders::__anond4cd9bd71902

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1442 · function

```
Metasound::Engine::FMetaSoundAssetManager::VersionAssetsInFolders::__anond4cd9bd71902(const FString& PackagePath)
```

Лямбда AST · строки 1442–1444

```
1441 Захват лямбды — []
1443 Возвращает FName(*PackagePath)
```

<a id="sym-680318"></a>

## Metasound::Engine::FMetaSoundAssetManager::VersionAssetsInFolders::__anond4cd9bd71a02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1456 · function

```
Metasound::Engine::FMetaSoundAssetManager::VersionAssetsInFolders::__anond4cd9bd71a02(const FAssetData& AssetData)
```

Лямбда AST · строки 1456–1514

```
1455 Захват лямбды — [&Results]
1457 Объявляет — using namespace Frontend;
1459 Объявляет — const FTopLevelAssetPath PackagePath(AssetData.PackageName, AssetData.AssetName);
1460 Объявляет — const FMetaSoundAssetClassInfo ClassInfo(AssetData);
1463 Объявляет — const bool bWasLoaded = AssetData.IsAssetLoaded();
1464 Если (!bWasLoaded && ClassInfo.bIsValid)
1466   Если (ClassInfo.DocInfo.DocumentVersion >= FVersioningManager::GetMaxDocumentVersion())
1468     Вызывает Results.PackagesUpToDate.Add(PackagePath)
1469     Вызывает UE_LOGF(LogMetaSound, Display, "MetaSound '%ls' already versioned & contains valid asset tags. Skipping reserialization.", *AssetData.GetFullName())
1470     Возвращает true
1474 Объявляет — UObject* MetaSoundObject = AssetData.GetAsset();
1475 Объявляет — FMetasoundAssetBase* MetaSound = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(MetaSoundObject);
1476 Если (MetaSound)
1478   Вызывает FVersioningManager::Get().WaitUntilVersioningComplete(*MetaSoundObject)
1479   Объявляет — bool bVersioned = MetaSound->GetVersionedOnLoad();
1480   Объявляет — TScriptInterface<IMetaSoundDocumentInterface> DocInterface(MetaSoundObject);
1481   Объявляет — const FMetasoundFrontendDocumentMetadata& DocMetadata = DocInterface->GetConstDocument().Metadata;
1482   Объявляет — FString DocVersion;
1483   Если (bVersioned)
1485     Записывает в DocVersion значение DocMetadata.Version.Number.ToString()
1487   Иначе
1489     Вызывает FVersioningManager::Get().VersionAssetAsync(*MetaSoundObject, false /* bIsDeterministic */)
1490     Вызывает FVersioningManager::Get().WaitUntilVersioningComplete(*MetaSoundObject)
1491     Записывает в bVersioned значение MetaSound->GetVersionedOnLoad()
1494   Объявляет — constexpr bool bAlwaysMarkDirty = true;
1495   Вызывает MetaSoundObject->Modify(bAlwaysMarkDirty)
1497   Если (bVersioned)
1499     Вызывает UE_LOGF(LogMetaSound, Display, "MetaSound '%ls' document versioned to %ls", *AssetData.GetFullName(), *DocVersion)
1500     Вызывает Results.PackagesToReserialize.Add(AssetData.GetPackage())
1501     Возвращает true
1503   Иначе
1505     Вызывает Results.PackagesToReserialize.Add(AssetData.GetPackage())
1506     Вызывает UE_LOGF(LogMetaSound, Display, "MetaSound '%ls' already opened but not versioned. Reserializing to ensure tags updated.", *AssetData.GetFullName())
1507     Возвращает true
1511 Вызывает Results.FailedPackages.Add(PackagePath)
1512 Вызывает UE_LOGF(LogMetaSound, Error, "MetaSound asset '%ls' failed to load: asset document not versioned/tags updated.", *AssetData.GetFullName())
1513 Возвращает true
```

<a id="sym-680319"></a>

## Metasound::Engine::FMetaSoundAssetManager::WaitUntilAsyncLoadReferencedAssetsComplete

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1521 · function

```
void Metasound::Engine::FMetaSoundAssetManager::WaitUntilAsyncLoadReferencedAssetsComplete(const FMetasoundAssetBase & InAssetBase)
```

AST · строки 1521–1571

```
1523 Объявляет — TSet<const FMetasoundAssetBase*> TransitiveReferences;
1524 Объявляет — TArray<const FMetasoundAssetBase*> TransitiveReferencesQueue;
1525 Вызывает TransitiveReferences.Add(&InAssetBase)
1526 Вызывает TransitiveReferencesQueue.Add(&InAssetBase)
1527 Цикл с условием — while (!TransitiveReferencesQueue.IsEmpty())
1529   Объявляет — const FMetasoundAssetBase* Reference = TransitiveReferencesQueue.Pop();
1530   Объявляет — const UObject* OwningAsset = Reference->GetOwningAsset();
1531   Если (!OwningAsset)
1533     Переходит к следующей итерации — continue;
1535   Цикл с условием — while (FMetaSoundAsyncAssetDependencies* LoadingDependency = FindLoadingDependencies(OwningAsset))
1538     Объявляет — TSharedPtr<FStreamableHandle> StreamableHandle = LoadingDependency->StreamableHandle;
1539     Если (StreamableHandle.IsValid())
1541       Вызывает UE_LOGF(LogMetaSound, Verbose, "Waiting on async load (id: %d) from asset %ls", LoadingDependency->LoadID, *InAssetBase.GetOwningAssetName())
1543       Объявляет — EAsyncPackageState::Type LoadState = StreamableHandle->WaitUntilComplete();
1544       Если (EAsyncPackageState::Complete != LoadState)
1546         Вызывает UE_LOGF(LogMetaSound, Error, "Failed to complete loading of async dependent assets from parent asset %ls", *InAssetBase.GetOwningAssetName())
1547         Вызывает RemoveLoadingDependencies(LoadingDependency->LoadID)
1549       Иначе
1552         Вызывает OnReferencedAssetsLoaded(LoadingDependency->LoadID)
1557       Вызывает StreamableHandle->CancelHandle()
1561   Перебор — for (const FMetasoundAssetBase* NextReference : Reference->GetReferencedAssets())
1563     Объявляет — bool bAlreadyInSet;
1564     Вызывает TransitiveReferences.Add(NextReference, &bAlreadyInSet)
1565     Если (!bAlreadyInSet)
1567       Вызывает TransitiveReferencesQueue.Add(NextReference)
```

<a id="sym-680320"></a>

## Metasound::Engine::DeinitializeAssetManager

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1574 · function

```
void Metasound::Engine::DeinitializeAssetManager()
```

Передаёт управление Frontend::IMetaSoundAssetManager::Deinitialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1574–1577

```
1576 Вызывает Frontend::IMetaSoundAssetManager::Deinitialize()
```

<a id="sym-680321"></a>

## Metasound::Engine::InitializeAssetManager

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1579 · function

```
void Metasound::Engine::InitializeAssetManager()
```

AST · строки 1579–1582

```
1581 Вызывает Frontend::IMetaSoundAssetManager::Initialize(MakeUnique<FMetaSoundAssetManager>())
```

<a id="sym-680322"></a>

## UMetaSoundAssetSubsystem::Initialize

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1585 · function

```
void UMetaSoundAssetSubsystem::Initialize(FSubsystemCollectionBase & InCollection)
```

AST · строки 1585–1588

```
1587 Вызывает FCoreDelegates::GetOnPostEngineInit().AddUObject(this, &UMetaSoundAssetSubsystem::PostEngineInitInternal)
```

<a id="sym-680323"></a>

## UMetaSoundAssetSubsystem::PostEngineInitInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1590 · function

```
void UMetaSoundAssetSubsystem::PostEngineInitInternal()
```

AST · строки 1590–1597

```
1592 Объявляет — using namespace Metasound::Engine;
1594 Вызывает check(UAssetManager::IsInitialized())
1595 Объявляет — UAssetManager& AssetManager = UAssetManager::Get();
1596 Вызывает AssetManager.CallOrRegister_OnCompletedInitialScan(FSimpleMulticastDelegate::FDelegate::CreateUObject(this, &UMetaSoundAssetSubsystem::PostInitAssetScanInternal))
```

<a id="sym-680324"></a>

## UMetaSoundAssetSubsystem::PostInitAssetScanInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1599 · function

```
void UMetaSoundAssetSubsystem::PostInitAssetScanInternal()
```

AST · строки 1599–1628

```
1601 Объявляет — using namespace Metasound::Engine;
1602 Объявляет — using namespace Metasound::Frontend;
1604 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(UMetaSoundAssetSubsystem::PostInitAssetScanInternal)
1606 Если (!IsRunningCookCommandlet())
1608   Объявляет — const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>();
1609   Если (ensureAlways(Settings))
1611     Объявляет — FMetaSoundAssetManager& Manager = FMetaSoundAssetManager::GetChecked();
1612     Объявляет — FMetaSoundAssetRegistrationOptions RegOptions = Manager.GetRegistrationOptions();
1613     Вызывает Manager.SearchAndIterateDirectoryAssets(Settings->DirectoriesToRegister, [&Manager, &RegOptions](const FAssetData& AssetData) { using namespace Metasound; Manager.AddOrLoadAndUpdateFromObjectAsync(AssetData, [RegOptions](FMetaSoundAssetKey, UObject& AssetObject) { FMetasoundAssetBase* MetaSoundAsset = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(&AssetObject); check(MetaSoundAsset); MetaSoundAsset->UpdateAndRegisterForExecution(RegOptions); }); })
1627 Вызывает AssetSubsystemPrivate::InitialAssetScanComplete.store(true)
```

<a id="sym-680325"></a>

## UMetaSoundAssetSubsystem::PostInitAssetScanInternal::__anond4cd9bd71b02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1614 · function

```
UMetaSoundAssetSubsystem::PostInitAssetScanInternal::__anond4cd9bd71b02(const FAssetData& AssetData)
```

Лямбда AST · строки 1614–1623

```
1613 Захват лямбды — [&Manager, &RegOptions]
1615 Объявляет — using namespace Metasound;
1617 Вызывает Manager.AddOrLoadAndUpdateFromObjectAsync(AssetData, [RegOptions](FMetaSoundAssetKey, UObject& AssetObject) { FMetasoundAssetBase* MetaSoundAsset = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(&AssetObject); check(MetaSoundAsset); MetaSoundAsset->UpdateAndRegisterForExecution(RegOptions); })
```

<a id="sym-680326"></a>

## UMetaSoundAssetSubsystem::PostInitAssetScanInternal::__anond4cd9bd71b02::__anond4cd9bd71c02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1618 · function

```
UMetaSoundAssetSubsystem::PostInitAssetScanInternal::__anond4cd9bd71b02::__anond4cd9bd71c02(FMetaSoundAssetKey, UObject& AssetObject)
```

Лямбда AST · строки 1618–1622

```
1617 Захват лямбды — [RegOptions]
1619 Объявляет — FMetasoundAssetBase* MetaSoundAsset = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(&AssetObject);
1620 Вызывает check(MetaSoundAsset)
1621 Вызывает MetaSoundAsset->UpdateAndRegisterForExecution(RegOptions)
```

<a id="sym-680327"></a>

## UMetaSoundAssetSubsystem::FindAssetClassInfo

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1631 · function

```
bool UMetaSoundAssetSubsystem::FindAssetClassInfo(const FTopLevelAssetPath & InPath,FMetaSoundDocumentInfo & OutDocInfo,FMetaSoundClassInterfaceInfo & OutInterfaceInfo,bool bForceLoad) const
```

AST · строки 1631–1666

```
1633 Объявляет — using namespace Metasound;
1635 Объявляет — const FSoftObjectPath ObjectPath(InPath);
1636 Объявляет — const bool bWasLoaded = ObjectPath.ResolveObject() != nullptr;
1638 Объявляет — auto FindInternal = [](const FTopLevelAssetPath& Path, FMetaSoundDocumentInfo& DocInfo, FMetaSoundClassInterfaceInfo& InterfaceInfo) { Frontend::FMetaSoundAssetClassInfo FoundInfo = Engine::FMetaSoundAssetManager::GetChecked().FindAssetClassInfo(Path); if (FoundInfo.bIsValid) { DocInfo = MoveTemp(FoundInfo.DocInfo); InterfaceInfo = MoveTemp(FoundInfo.InterfaceInfo); return true; } return false; };
1651 Если (FindInternal(InPath, OutDocInfo, OutInterfaceInfo))
1653   Возвращает true
1657 Если (!bWasLoaded && bForceLoad)
1659   Если (ObjectPath.TryLoad())
1661     Возвращает FindInternal(InPath, OutDocInfo, OutInterfaceInfo)
1665 Возвращает false
```

<a id="sym-680328"></a>

## UMetaSoundAssetSubsystem::FindAssetClassInfo::__anond4cd9bd71d02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1639 · function

```
UMetaSoundAssetSubsystem::FindAssetClassInfo::__anond4cd9bd71d02(const FTopLevelAssetPath& Path, FMetaSoundDocumentInfo& DocInfo, FMetaSoundClassInterfaceInfo& InterfaceInfo)
```

Лямбда AST · строки 1639–1649

```
1638 Захват лямбды — []
1640 Объявляет — Frontend::FMetaSoundAssetClassInfo FoundInfo = Engine::FMetaSoundAssetManager::GetChecked().FindAssetClassInfo(Path);
1641 Если (FoundInfo.bIsValid)
1643   Записывает в DocInfo значение MoveTemp(FoundInfo.DocInfo)
1644   Записывает в InterfaceInfo значение MoveTemp(FoundInfo.InterfaceInfo)
1645   Возвращает true
1648 Возвращает false
```

<a id="sym-680329"></a>

## UMetaSoundAssetSubsystem::FindReferencingAssetClassInfo

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1668 · function

```
bool UMetaSoundAssetSubsystem::FindReferencingAssetClassInfo(TScriptInterface<IMetaSoundDocumentInterface> MetaSound,TArray<FTopLevelAssetPath> & OutPaths,TArray<FMetaSoundDocumentInfo> & OutDocInfo,TArray<FMetaSoundClassInterfaceInfo> & OutInterfaceInfo,bool bOnlyPresets,bool bForceLoad) const
```

AST · строки 1668–1739

```
1670 Объявляет — using namespace Metasound;
1671 Объявляет — using namespace Metasound::Engine;
1672 Объявляет — using namespace Metasound::Frontend;
1674 Объявляет — IMetasoundUObjectRegistry& ObjectRegistry = IMetasoundUObjectRegistry::Get();
1676 Объявляет — const IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
1678 Объявляет — const FTopLevelAssetPath MetaSoundPath(MetaSound.GetObject());
1679 Объявляет — TArray<FName> OnDiskReferencers;
1680 Вызывает AssetRegistry.GetReferencers(MetaSoundPath.GetPackageName(), OnDiskReferencers)
1682 Объявляет — bool bSuccess = true;
1684 Вызывает OutDocInfo.Empty()
1685 Вызывает OutInterfaceInfo.Empty()
1686 Вызывает OutPaths.Empty()
1688 Перебор — for (const FName& OnDiskReferencer : OnDiskReferencers)
1690   Объявляет — FAssetData RefAssetData;
1692   Объявляет — FString AssetName = *OnDiskReferencer.ToString();
1694   Объявляет — int32 Index = INDEX_NONE;
1695   Если (AssetName.FindLastChar('/', Index))
1697     Вызывает AssetName.RightChopInline(Index + 1)
1700   Объявляет — const FTopLevelAssetPath RefAssetPath(FName(*OnDiskReferencer.ToString()), FName(*AssetName));
1701   Объявляет — UE::AssetRegistry::EExists RefExists = AssetRegistry.TryGetAssetByObjectPath(FSoftObjectPath(RefAssetPath), RefAssetData);
1702   Если (RefExists != UE::AssetRegistry::EExists::Exists)
1704     Записывает в bSuccess значение false
1705     Переходит к следующей итерации — continue;
1708   Объявляет — const UClass* AssetClass = RefAssetData.GetClass();
1709   Если (!AssetClass)
1711     Записывает в bSuccess значение false
1712     Переходит к следующей итерации — continue;
1715   Если (!ObjectRegistry.IsRegisteredClass(*AssetClass))
1719     Переходит к следующей итерации — continue;
1722   Объявляет — FMetaSoundDocumentInfo DocInfo;
1723   Объявляет — FMetaSoundClassInterfaceInfo InterfaceInfo;
1725   Объявляет — const bool bRefFound = FindAssetClassInfo(RefAssetPath, DocInfo, InterfaceInfo, bForceLoad);
1726   Обновляет bSuccess операцией &= с bRefFound
1727   Если (bRefFound)
1729     Если (!bOnlyPresets || (bOnlyPresets && DocInfo.bIsPreset != 0))
1731       Вызывает OutPaths.Add(RefAssetPath)
1732       Вызывает OutDocInfo.Add(MoveTemp(DocInfo))
1733       Вызывает OutInterfaceInfo.Add(MoveTemp(InterfaceInfo))
1738 Возвращает bSuccess
```

<a id="sym-680330"></a>

## UMetaSoundAssetSubsystem::ReassignClassName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1743 · function

```
bool UMetaSoundAssetSubsystem::ReassignClassName(TScriptInterface<IMetaSoundDocumentInterface> DocInterface)
```

AST · строки 1743–1747

```
1745 Объявляет — using namespace Metasound::Engine;
1746 Возвращает FMetaSoundAssetManager::GetChecked().ReassignClassName(DocInterface)
```

<a id="sym-680331"></a>

## UMetaSoundAssetSubsystem::RegisterAssetClassesInDirectories

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1750 · function

```
void UMetaSoundAssetSubsystem::RegisterAssetClassesInDirectories(const TArray<FMetaSoundAssetDirectory> & InDirectories)
```

AST · строки 1750–1754

```
1752 Объявляет — using namespace Metasound::Engine;
1753 Вызывает FMetaSoundAssetManager::GetChecked().RegisterAssetClassesInDirectories(InDirectories)
```

<a id="sym-680332"></a>

## UMetaSoundAssetSubsystem::ReplaceReferencesInDirectory

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1757 · function

```
bool UMetaSoundAssetSubsystem::ReplaceReferencesInDirectory(const TArray<FMetaSoundAssetDirectory> & InDirectories,const FMetasoundFrontendClassName & OldClassName,const FMetasoundFrontendClassName & NewClassName,const FMetasoundFrontendVersionNumber OldVersion,const FMetasoundFrontendVersionNumber NewVersion)
```

AST · строки 1757–1772

```
1764 Объявляет — using namespace Metasound::Engine;
1765 Объявляет — using namespace Metasound::Frontend;
1767 Возвращает FMetaSoundAssetManager::GetChecked().ReplaceReferencesInDirectory( InDirectories, FNodeRegistryKey(EMetasoundFrontendClassType::External, OldClassName, OldVersion), FNodeRegistryKey(EMetasoundFrontendClassType::External, NewClassName, NewVersion) )
```

<a id="sym-680333"></a>

## UMetaSoundAssetSubsystem::UnregisterAssetClassesInDirectories

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAssetSubsystem.cpp, строка 1775 · function

```
void UMetaSoundAssetSubsystem::UnregisterAssetClassesInDirectories(const TArray<FMetaSoundAssetDirectory> & InDirectories)
```

AST · строки 1775–1779

```
1777 Объявляет — using namespace Metasound::Engine;
1778 Вызывает FMetaSoundAssetManager::GetChecked().UnregisterAssetClassesInDirectories(InDirectories)
```

<a id="sym-680334"></a>

## Metasound::FAudioBusAsset::FAudioBusAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAudioBus.cpp, строка 9 · function

```
Metasound::FAudioBusAsset::FAudioBusAsset(const TSharedPtr<Audio::IProxyData> & InInitData)
```

AST · строки 9–18

```
11 Если (InInitData.IsValid())
13   Если (InInitData->CheckTypeCast<FAudioBusProxy>())
15     Записывает в AudioBusProxy значение MakeShared<FAudioBusProxy, ESPMode::ThreadSafe>(InInitData->GetAs<FAudioBusProxy>())
```

<a id="sym-680335"></a>

## Metasound::AudioBusPrivate::FResampledPatchOutput::FResampledPatchOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAudioBusPrivate.cpp, строка 21 · function

```
Metasound::AudioBusPrivate::FResampledPatchOutput::FResampledPatchOutput(int32 InNumChannels,float InAudioBusSampleRate,float InMetaSoundSampleRate,int32 InMetaSoundBlockSize,TSharedRef<Audio::FPatchOutput> InPatchOutput)
```

AST · строки 21–47

```
22 Инициализирует — : NumChannels(InNumChannels) , Resampler(InNumChannels) , PatchOutput(MoveTemp(InPatchOutput))
26 Вызывает check(InNumChannels > 0)
27 Вызывает check(InAudioBusSampleRate > 0.f)
28 Вызывает check(InMetaSoundSampleRate> 0.f)
29 Вызывает check(InMetaSoundBlockSize > 0)
36 Объявляет — const float SampleRateRatio = InAudioBusSampleRate / InMetaSoundSampleRate;
38 Вызывает Resampler.SetFrameRatio(SampleRateRatio)
44 Объявляет — const int32 NumFramesNeededFromAudioBus = Resampler.GetNumInputFramesNeededToProduceOutputFrames(InMetaSoundBlockSize) + FMath::CeilToInt(SampleRateRatio);
45 Вызывает ScratchBuffer.AddUninitialized(NumFramesNeededFromAudioBus * NumChannels)
```

<a id="sym-680336"></a>

## Metasound::AudioBusPrivate::FResampledPatchOutput::PopAudio

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAudioBusPrivate.cpp, строка 49 · function

```
int32 Metasound::AudioBusPrivate::FResampledPatchOutput::PopAudio(float * OutAudio,int32 InNumSamplesToPop,bool bInUseLatestAudio)
```

AST · строки 49–75

```
51 Объявляет — const int32 NumFramesNeededFromAudioBus = Resampler.GetNumInputFramesNeededToProduceOutputFrames(InNumSamplesToPop / NumChannels);
52 Объявляет — const int32 NumSamplesNeededFromAudioBus = NumFramesNeededFromAudioBus * NumChannels;
55 Если (!ensureMsgf(NumSamplesNeededFromAudioBus <= ScratchBuffer.Num(), TEXT("More initial slack is needed in allocation of AudioBuBuffer. Allocated %d, Requested: %d"), ScratchBuffer.Num(), NumSamplesNeededFromAudioBus))
57   Вызывает ScratchBuffer.Reset()
58   Вызывает ScratchBuffer.AddUninitialized(NumSamplesNeededFromAudioBus)
61 Объявляет — int32 NumSamplesPopped = PatchOutput->PopAudio(ScratchBuffer.GetData(), NumSamplesNeededFromAudioBus, bInUseLatestAudio);
63 Объявляет — int32 NumFramesConsumed = -1;
64 Объявляет — int32 NumFramesProduced = -1;
66 Вызывает Resampler.ProcessInterleaved(TArrayView<const float>{ScratchBuffer.GetData(), NumSamplesPopped}, TArrayView<float>{OutAudio, InNumSamplesToPop}, NumFramesConsumed, NumFramesProduced)
70 Если ((NumChannels * NumFramesConsumed) < NumSamplesPopped)
72   Вызывает UE_LOGF(LogMetaSound, Warning, "Dropping %d samples", NumSamplesPopped - (NumChannels * NumFramesConsumed))
74 Возвращает NumFramesProduced * NumChannels
```

<a id="sym-680337"></a>

## Metasound::AudioBusPrivate::FResampledPatchInput::FResampledPatchInput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAudioBusPrivate.cpp, строка 78 · function

```
Metasound::AudioBusPrivate::FResampledPatchInput::FResampledPatchInput(int32 InNumChannels,float InAudioBusSampleRate,float InMetaSoundSampleRate,int32 InMetaSoundBlockSize,Audio::FPatchInput InPatchInput)
```

AST · строки 78–99

```
79 Инициализирует — : NumChannels(InNumChannels) , Resampler(InNumChannels) , PatchInput(MoveTemp(InPatchInput))
83 Вызывает check(InNumChannels > 0)
84 Вызывает check(InAudioBusSampleRate > 0.f)
85 Вызывает check(InMetaSoundSampleRate> 0.f)
86 Вызывает check(InMetaSoundBlockSize > 0)
93 Объявляет — const float SampleRateRatio = InMetaSoundSampleRate / InAudioBusSampleRate;
95 Вызывает Resampler.SetFrameRatio(SampleRateRatio)
97 Объявляет — const int32 MaxOutputBufferNumFrames = Resampler.GetNumOutputFramesProducedByInputFrames(InMetaSoundBlockSize + 1) + FMath::CeilToInt(SampleRateRatio);
98 Вызывает ScratchBuffer.AddUninitialized(MaxOutputBufferNumFrames * NumChannels)
```

<a id="sym-680338"></a>

## Metasound::AudioBusPrivate::FResampledPatchInput::PushAudio

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAudioBusPrivate.cpp, строка 101 · function

```
int32 Metasound::AudioBusPrivate::FResampledPatchInput::PushAudio(float const * InAudio,int32 InNumSamplesToPush)
```

AST · строки 101–127

```
103 Объявляет — const int32 NumResampledFramesToPush = Resampler.GetNumOutputFramesProducedByInputFrames(InNumSamplesToPush / NumChannels);
104 Объявляет — const int32 NumResampledSamplesToPush = NumResampledFramesToPush * NumChannels;
107 Если (!ensureMsgf(NumResampledSamplesToPush <= ScratchBuffer.Num(), TEXT("More initial slack is needed in allocation of AudioBuBuffer. Allocated %d, Requested: %d"), ScratchBuffer.Num(), NumResampledSamplesToPush))
109   Вызывает ScratchBuffer.Reset()
110   Вызывает ScratchBuffer.AddUninitialized(NumResampledSamplesToPush)
113 Объявляет — int32 NumFramesConsumed = -1;
114 Объявляет — int32 NumFramesProduced = -1;
115 Вызывает Resampler.ProcessInterleaved(TArrayView<const float>{InAudio, InNumSamplesToPush}, TArrayView<float>{ScratchBuffer.GetData(), NumResampledSamplesToPush}, NumFramesConsumed, NumFramesProduced)
119 Если ((NumChannels * NumFramesConsumed) < InNumSamplesToPush)
121   Вызывает UE_LOGF(LogMetaSound, Warning, "Dropping %d samples", InNumSamplesToPush - (NumChannels * NumFramesConsumed))
124 Объявляет — int32 NumSamplesPushed = PatchInput.PushAudio(ScratchBuffer.GetData(), NumFramesProduced * NumChannels);
126 Возвращает NumFramesConsumed * NumChannels
```

<a id="sym-680339"></a>

## Metasound::AudioBusPrivate::FResampledPatchOutput::FResampledPatchOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAudioBusPrivate.h, строка 20 · prototype

```
Metasound::AudioBusPrivate::FResampledPatchOutput::FResampledPatchOutput(int32 InNumChannels,float InAudioBusSampleRate,float InMetaSoundSampleRate,int32 InMetaSoundBlockSize,TSharedRef<Audio::FPatchOutput> InPatchOutput)
```

[Разбор связанной реализации](symbols-0681.md#sym-680335)

<a id="sym-680340"></a>

## Metasound::AudioBusPrivate::FResampledPatchOutput::PopAudio

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAudioBusPrivate.h, строка 22 · prototype

```
int32 Metasound::AudioBusPrivate::FResampledPatchOutput::PopAudio(float * OutAudio,int32 InNumSamplesToPop,bool bInUseLatestAudio)
```

[Разбор связанной реализации](symbols-0681.md#sym-680336)

<a id="sym-680341"></a>

## Metasound::AudioBusPrivate::FResampledPatchInput::FResampledPatchInput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAudioBusPrivate.h, строка 36 · prototype

```
Metasound::AudioBusPrivate::FResampledPatchInput::FResampledPatchInput(int32 InNumChannels,float InAudioBusSampleRate,float InMetaSoundSampleRate,int32 InMetaSoundBlockSize,Audio::FPatchInput InPatchInput)
```

[Разбор связанной реализации](symbols-0681.md#sym-680337)

<a id="sym-680342"></a>

## Metasound::AudioBusPrivate::FResampledPatchInput::PushAudio

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAudioBusPrivate.h, строка 38 · prototype

```
int32 Metasound::AudioBusPrivate::FResampledPatchInput::PushAudio(float const * InAudio,int32 InNumSamplesToPush)
```

[Разбор связанной реализации](symbols-0681.md#sym-680338)

<a id="sym-680343"></a>

## Metasound::AudioBusReaderNodeInitialNumBlocks

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAudioBusReaderNode.cpp, строка 39 · function

```
int32 Metasound::AudioBusReaderNodeInitialNumBlocks(int32 BlockSizeFrames,int32 AudioMixerOutputFrames)
```

AST · строки 39–60

```
42 Объявляет — int32 ExtraBlocks = 1;
45 Объявляет — int32 WholeBlocks = FMath::DivideAndRoundDown(AudioMixerOutputFrames, BlockSizeFrames);
48 Объявляет — int32 FramesRemainder = AudioMixerOutputFrames % BlockSizeFrames;
49 Если (FramesRemainder > 0)
52   Объявляет — int32 ExtraFrames = FMath::DivideAndRoundUp(BlockSizeFrames, FramesRemainder) * FramesRemainder;
55   Обновляет ExtraBlocks операцией += с FMath::DivideAndRoundUp(ExtraFrames, BlockSizeFrames)
59 Возвращает WholeBlocks + ExtraBlocks
```

<a id="sym-680344"></a>

## Metasound::TAudioBusReaderOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAudioBusReaderNode.cpp, строка 67 · function

```
const FNodeClassMetadata & Metasound::TAudioBusReaderOperator::GetNodeInfo()
```

Границы Ctags · строки 67–90

```
69 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FName OperatorName = *FString::Printf(TEXT("Audio Bus Reader (%d)"), NumChannels); FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("AudioBusReaderDisplayNamePattern", "Audio Bus Reader ({0})", NumChannels); FNodeClassMetadata Info; Info.ClassName = { EngineNodes::Namespace, OperatorName, TEXT("") }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = NodeDisplayName; Info.Description = METASOUND_LOCTEXT("AudioBusReader_Description", "Outputs audio data from the audio bus asset."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Io); return Info; };
87 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
89 Возвращает Info
```

<a id="sym-680345"></a>

## Metasound::TAudioBusReaderOperator::GetNodeInfo::__anon0782b49d0102

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAudioBusReaderNode.cpp, строка 70 · function

```
FNodeClassMetadata Metasound::TAudioBusReaderOperator::GetNodeInfo::__anon0782b49d0102()
```

Лямбда AST · строки 70–85

```
69 Захват лямбды — []
71 Объявляет — FName OperatorName = *FString::Printf(TEXT("Audio Bus Reader (%d)"), NumChannels);
72 Объявляет — FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("AudioBusReaderDisplayNamePattern", "Audio Bus Reader ({0})", NumChannels);
74 Объявляет — FNodeClassMetadata Info;
75 Записывает в Info.ClassName значение { EngineNodes::Namespace, OperatorName, TEXT("") }
76 Записывает в Info.MajorVersion значение 1
77 Записывает в Info.MinorVersion значение 0
78 Записывает в Info.DisplayName значение NodeDisplayName
79 Записывает в Info.Description значение METASOUND_LOCTEXT("AudioBusReader_Description", "Outputs audio data from the audio bus asset.")
80 Записывает в Info.Author значение PluginAuthor
81 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
82 Записывает в Info.DefaultInterface значение GetVertexInterface()
83 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Io)
84 Возвращает Info
```

<a id="sym-680346"></a>

## Metasound::TAudioBusReaderOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAudioBusReaderNode.cpp, строка 92 · function

```
const FVertexInterface & Metasound::TAudioBusReaderOperator::GetVertexInterface()
```

Границы Ctags · строки 92–112

```
94 Объявляет — using namespace AudioBusReaderNode;
96 Объявляет — auto CreateVertexInterface = []() -> FVertexInterface { FInputVertexInterface InputInterface; InputInterface.Add(TInputDataVertex<FAudioBusAsset>(METASOUND_GET_PARAM_NAME_AND_METADATA(InParamAudioBusInput))); FOutputVertexInterface OutputInterface; for (uint32 i = 0; i < NumChannels; ++i) { OutputInterface.Add(TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_WITH_INDEX_AND_METADATA(OutParamAudio, i))); } return FVertexInterface(InputInterface, OutputInterface); };
110 Объявляет — static const FVertexInterface Interface = CreateVertexInterface();
111 Возвращает Interface
```

<a id="sym-680347"></a>

## Metasound::TAudioBusReaderOperator::GetVertexInterface::__anon0782b49d0202

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAudioBusReaderNode.cpp, строка 97 · function

```
FVertexInterface Metasound::TAudioBusReaderOperator::GetVertexInterface::__anon0782b49d0202()
```

Лямбда AST · строки 97–108

```
96 Захват лямбды — []
98 Объявляет — FInputVertexInterface InputInterface;
99 Вызывает InputInterface.Add(TInputDataVertex<FAudioBusAsset>(METASOUND_GET_PARAM_NAME_AND_METADATA(InParamAudioBusInput)))
101 Объявляет — FOutputVertexInterface OutputInterface;
102 Цикл — for (uint32 i = 0; i < NumChannels; ++i)
104   Вызывает OutputInterface.Add(TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_WITH_INDEX_AND_METADATA(OutParamAudio, i)))
107 Возвращает FVertexInterface(InputInterface, OutputInterface)
```

<a id="sym-680348"></a>

## Metasound::TAudioBusReaderOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAudioBusReaderNode.cpp, строка 114 · function

```
TUniquePtr<IOperator> Metasound::TAudioBusReaderOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 114–137

```
116 Объявляет — using namespace Frontend;
118 Объявляет — using namespace AudioBusReaderNode;
119 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
121 Объявляет — bool bHasEnvironmentVars = InParams.Environment.Contains<Audio::FDeviceId>(SourceInterface::Environment::DeviceID);
122 Обновляет bHasEnvironmentVars операцией &= с InParams.Environment.Contains<int32>(SourceInterface::Environment::AudioMixerNumOutputFrames)
123 Обновляет bHasEnvironmentVars операцией &= с InParams.Environment.Contains<uint64>(SourceInterface::Environment::TransmitterID)
125 Если (bHasEnvironmentVars)
127   Объявляет — FAudioBusAssetReadRef AudioBusIn = InputData.GetOrCreateDefaultDataReadReference<FAudioBusAsset>(METASOUND_GET_PARAM_NAME(InParamAudioBusInput), InParams.OperatorSettings);
128   Возвращает MakeUnique<TAudioBusReaderOperator<NumChannels>>(InParams, AudioBusIn)
130 Иначе
132   Вызывает UE_LOGF(LogMetaSound, Warning, "Audio bus reader node requires audio device ID '%ls' and audio mixer num output frames '%ls' environment variables" , *SourceInterface::Environment::DeviceID.ToString(), *SourceInterface::Environment::AudioMixerNumOutputFrames.ToString())
134   Возвращает nullptr
```

<a id="sym-680349"></a>

## Metasound::TAudioBusReaderOperator::TAudioBusReaderOperator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAudioBusReaderNode.cpp, строка 139 · function

```
Metasound::TAudioBusReaderOperator::TAudioBusReaderOperator(const FBuildOperatorParams & InParams,const FAudioBusAssetReadRef & InAudioBusAsset)
```

AST · строки 139–147

```
139 Инициализирует — : AudioBusAsset(InAudioBusAsset)
141 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex)
143   Вызывает AudioOutputs.Add(FAudioBufferWriteRef::CreateNew(InParams.OperatorSettings))
146 Вызывает Reset(InParams)
```

<a id="sym-680350"></a>

## Metasound::TAudioBusReaderOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAudioBusReaderNode.cpp, строка 149 · function

```
void Metasound::TAudioBusReaderOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 149–153

```
151 Объявляет — using namespace AudioBusReaderNode;
152 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InParamAudioBusInput), AudioBusAsset)
```

<a id="sym-680351"></a>

## Metasound::TAudioBusReaderOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAudioBusReaderNode.cpp, строка 155 · function

```
void Metasound::TAudioBusReaderOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 155–162

```
157 Объявляет — using namespace AudioBusReaderNode;
158 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex)
160   Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME_WITH_INDEX(OutParamAudio, ChannelIndex), AudioOutputs[ChannelIndex])
```

<a id="sym-680352"></a>

## Metasound::TAudioBusReaderOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAudioBusReaderNode.cpp, строка 164 · function

```
void Metasound::TAudioBusReaderOperator::Execute()
```

AST с фрагментами · строки 164–282

```
166 Объявляет — const FAudioBusProxyPtr& BusProxy = AudioBusAsset->GetAudioBusProxy();
167 Если (!BusProxy.IsValid() || BusProxy->NumChannels <= 0)
170   Завершает вызов без значения
173 Если (BusProxy->AudioBusId != AudioBusId)
175   Вызывает InterleavedBuffer.Reset()
178 Если (InterleavedBuffer.IsEmpty())
181   Если (SampleRate > 0.f && BusProxy.IsValid())
183     Вызывает CreatePatchOutput()
188 Если (InterleavedBuffer.IsEmpty())
190   Цикл — for (uint32 ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex)
192     Вызывает AudioOutputs[ChannelIndex]->Zero()
194   Завершает вызов без значения
198 Объявляет — int32 FramesToPop = BlockSizeFrames;
199 Объявляет — int32 NumSamplesToPop = FramesToPop * AudioBusChannels;
200 Объявляет — int32 SamplesPopped = -1;
202 Если (InterleavedBuffer.Num() < NumSamplesToPop)
204   Вызывает InterleavedBuffer.SetNumUninitialized(NumSamplesToPop)
207 Если (ResampledPatchOutput.IsValid())
209   Записывает в SamplesPopped значение ResampledPatchOutput->PopAudio(InterleavedBuffer.GetData(), NumSamplesToPop, false)
211 Иначе
213   Записывает в SamplesPopped значение AudioBusPatchOutput->PopAudio(InterleavedBuffer.GetData(), NumSamplesToPop, false)
216 Объявляет — const uint32 MinChannels = FMath::Min(NumChannels, AudioBusChannels);
217 Записывает в SamplesPopped значение FMath::Max(SamplesPopped, 0)
220 Объявляет — int32 FramesPopped = FMath::Clamp(SamplesPopped / AudioBusChannels, 0, FramesToPop);
221 Если (FramesPopped > 0)
223   Цикл — for (uint32 ChannelIndex = 0; ChannelIndex < MinChannels; ++ChannelIndex)
225     Объявляет — float* RESTRICT AudioOutputBufferPtr = AudioOutputs[ChannelIndex]->GetData();
226     Цикл — for (int32 FrameIndex = 0; FrameIndex < FramesPopped; ++FrameIndex)
228       Объявляет — const int32 InterleavedIdx = FrameIndex * AudioBusChannels + (int32)ChannelIndex;
229       Записывает в AudioOutputBufferPtr[FrameIndex] значение InterleavedBuffer[InterleavedIdx]
235 Если (SamplesPopped < NumSamplesToPop)
237   Если (!bWasUnderrunReported)
239     Вызывает UE_LOGF(LogMetaSound, Warning, "Underrun detected in audio bus reader node. Check to see if bus was stopped.")
240     Записывает в bWasUnderrunReported значение true
244   Если (FramesPopped > 0)
246     Объявляет — const int32 NumFramesToZero = FramesToPop - FramesPopped;
247     Цикл — for (uint32 ChannelIndex = 0; ChannelIndex < MinChannels; ++ChannelIndex)
249       Объявляет — float* RESTRICT AudioOutputBufferPtr = AudioOutputs[ChannelIndex]->GetData();
250       Объявляет — TArrayView<float> FadeView(AudioOutputBufferPtr, FramesPopped);
251       Вызывает Audio::ArrayFade(FadeView, 1.0f, 0.0f)
254       Если (NumFramesToZero > 0)
256         Вызывает FMemory::Memzero(AudioOutputBufferPtr + FramesPopped, sizeof(float) * NumFramesToZero)
261   Иначе
263     Цикл — for (uint32 ChannelIndex = 0; ChannelIndex < MinChannels; ++ChannelIndex)
265       Вызывает AudioOutputs[ChannelIndex]->Zero()
269 Иначе
271   Записывает в bWasUnderrunReported значение false
275 Если (NumChannels > MinChannels)
277   Цикл — for (uint32 ChannelIndex = MinChannels; ChannelIndex < NumChannels; ++ChannelIndex)
279     Вызывает AudioOutputs[ChannelIndex]->Zero()
```

<a id="sym-680353"></a>

## Metasound::TAudioBusReaderOperator::CreatePatchOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAudioBusReaderNode.cpp, строка 284 · function

```
void Metasound::TAudioBusReaderOperator::CreatePatchOutput()
```

AST · строки 284–344

```
286 Объявляет — using namespace AudioBusPrivate;
288 Объявляет — const FAudioBusProxyPtr& AudioBusProxy = AudioBusAsset->GetAudioBusProxy();
289 Если (AudioBusProxy.IsValid())
291   Если (AudioBusProxy->NumChannels <= 0)
293     Вызывает UE_LOGF(LogMetaSound, Warning, "AudioBusProxy is invalid (NumChannels = %i).", AudioBusProxy->NumChannels)
294     Завершает вызов без значения
297   Объявляет — UAudioBusSubsystem* AudioBusSubsystem = nullptr;
298   Если (FAudioDeviceManager* ADM = FAudioDeviceManager::Get())
300     Если (FAudioDevice* AudioDevice = ADM->GetAudioDeviceRaw(AudioDeviceId))
302       Записывает в AudioBusSubsystem значение AudioDevice->GetSubsystem<UAudioBusSubsystem>()
303       Вызывает check(AudioBusSubsystem)
306   Если (!AudioBusSubsystem)
308     Завершает вызов без значения
311   Записывает в AudioBusChannels значение uint32(FMath::Min(AudioBusProxy->NumChannels, int32(EAudioBusChannels::MaxChannelCount)))
312   Записывает в AudioBusId значение AudioBusProxy->AudioBusId
314   Объявляет — Audio::FAudioBusKey AudioBusKey(AudioBusId);
316   Объявляет — const FString AudioBusReaderNodeBusName = FString::Format(TEXT("_AudioBusReaderNode_AudioBusId_{0}"), { AudioBusId });
317   Вызывает AudioBusSubsystem->StartAudioBus(AudioBusKey, AudioBusReaderNodeBusName, AudioBusChannels, false)
319   Записывает в AudioBusPatchOutput значение AudioBusSubsystem->AddPatchOutputForSoundAndAudioBus(InstanceID, AudioBusKey, BlockSizeFrames, int32(AudioBusChannels))
320   Записывает в PatchInput значение AudioBusPatchOutput
324   Если (EnableResampledAudioBus && (AudioMixerSampleRate != SampleRate) && (AudioMixerSampleRate > 0.f) && (SampleRate > 0.f) && AudioBusPatchOutput.IsValid())
326     Вызывает UE_LOGF(LogMetaSound, Warning, "Using a audio bus reader node is inefficient if the MetaSound sample rate %f does not match the AudioMixer sample rate %f. Please update MetaSound SampleRate to match the AudioMixer's SampleRate", SampleRate, AudioMixerSampleRate)
328     Записывает в ResampledPatchOutput значение MakeUnique<FResampledPatchOutput>(AudioBusChannels, AudioMixerSampleRate, SampleRate, BlockSizeFrames, AudioBusPatchOutput.ToSharedRef())
333     Вызывает PatchInput.PushAudio(nullptr, NumBlocksToNumSamples(InitialNumBlocks(), AudioMixerSampleRate / SampleRate))
335   Иначе
338     Вызывает PatchInput.PushAudio(nullptr, NumBlocksToNumSamples(InitialNumBlocks()))
341   Вызывает InterleavedBuffer.Reset()
342   Вызывает InterleavedBuffer.AddUninitialized(NumBlocksToNumSamples(1))
```

<a id="sym-680354"></a>

## Metasound::TAudioBusReaderOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAudioBusReaderNode.cpp, строка 346 · function

```
void Metasound::TAudioBusReaderOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 346–400

```
348 Объявляет — using namespace Frontend;
349 Объявляет — using namespace AudioBusReaderNode;
351 Вызывает InterleavedBuffer.Reset()
352 Вызывает ResampledPatchOutput.Reset()
353 Записывает в AudioMixerOutputFrames значение INDEX_NONE
354 Записывает в AudioMixerSampleRate значение 1.f
355 Записывает в AudioDeviceId значение INDEX_NONE
356 Записывает в InstanceID значение 0
357 Записывает в AudioBusId значение 0
358 Записывает в SampleRate значение 0.0f
359 Вызывает AudioBusPatchOutput.Reset()
360 Вызывает PatchInput.Reset()
361 Записывает в AudioBusChannels значение INDEX_NONE
362 Записывает в SampleRate значение InParams.OperatorSettings.GetSampleRate()
363 Записывает в BlockSizeFrames значение InParams.OperatorSettings.GetNumFramesPerBlock()
364 Записывает в bWasUnderrunReported значение false
366 Объявляет — bool bHasEnvironmentVars = InParams.Environment.Contains<Audio::FDeviceId>(SourceInterface::Environment::DeviceID);
367 Обновляет bHasEnvironmentVars операцией &= с InParams.Environment.Contains<int32>(SourceInterface::Environment::AudioMixerNumOutputFrames)
368 Обновляет bHasEnvironmentVars операцией &= с InParams.Environment.Contains<uint64>(SourceInterface::Environment::TransmitterID)
370 Если (bHasEnvironmentVars)
372   Записывает в AudioDeviceId значение InParams.Environment.GetValue<Audio::FDeviceId>(SourceInterface::Environment::DeviceID)
373   Записывает в AudioMixerOutputFrames значение InParams.Environment.GetValue<int32>(SourceInterface::Environment::AudioMixerNumOutputFrames)
374   Записывает в InstanceID значение InParams.Environment.GetValue<uint64>(SourceInterface::Environment::TransmitterID)
376 Иначе
378   Вызывает UE_LOGF(LogMetaSound, Warning, "Audio bus reader node requires audio device ID '%ls', audio mixer num output frames '%ls' and transmitter id '%ls' environment variables" , *SourceInterface::Environment::DeviceID.ToString(), *SourceInterface::Environment::AudioMixerNumOutputFrames.ToString(), *SourceInterface::Environment::TransmitterID.ToString())
384 Если (InParams.Environment.Contains<float>(SourceInterface::Environment::AudioMixerSampleRate))
386   Записывает в AudioMixerSampleRate значение InParams.Environment.GetValue<float>(SourceInterface::Environment::AudioMixerSampleRate)
388 Иначе
390   Вызывает UE_LOGF(LogMetaSound, Warning, "Audio bus reader node may not render correctly without the audio mixer sample rate '%ls' environment variable", *SourceInterface::Environment::AudioMixerSampleRate.ToString())
392   Записывает в AudioMixerSampleRate значение SampleRate
395 Перебор — for(const FAudioBufferWriteRef& Buffer : AudioOutputs)
397   Вызывает Buffer->Zero()
```

<a id="sym-680355"></a>

## Metasound::TAudioBusReaderOperator::InitialNumBlocks

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAudioBusReaderNode.cpp, строка 403 · function

```
int32 Metasound::TAudioBusReaderOperator::InitialNumBlocks() const
```

Возвращает результат AudioBusReaderNodeInitialNumBlocks с аргументами BlockSizeFrames, AudioMixerOutputFrames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–406

```
405 Возвращает AudioBusReaderNodeInitialNumBlocks(BlockSizeFrames, AudioMixerOutputFrames)
```

<a id="sym-680356"></a>

## Metasound::TAudioBusReaderOperator::NumBlocksToNumSamples

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAudioBusReaderNode.cpp, строка 408 · function

```
int32 Metasound::TAudioBusReaderOperator::NumBlocksToNumSamples(int32 NumBlocks,float InSampleRateRatio=-1.f) const
```

AST · строки 408–418

```
410 Если (InSampleRateRatio > 0.f)
412   Возвращает FMath::CeilToInt(NumBlocks * BlockSizeFrames * InSampleRateRatio) * AudioBusChannels
414 Иначе
416   Возвращает NumBlocks * BlockSizeFrames * AudioBusChannels
```

<a id="sym-680357"></a>

## Metasound::AudioBusWriterNode::GetCurrentMajorVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAudioBusWriterNode.cpp, строка 31 · function

```
int32 Metasound::AudioBusWriterNode::GetCurrentMajorVersion()
```

AST · строки 31–34

```
33 Возвращает 1
```

<a id="sym-680358"></a>

## Metasound::AudioBusWriterNodeInitialNumBlocks

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAudioBusWriterNode.cpp, строка 37 · function

```
int32 Metasound::AudioBusWriterNodeInitialNumBlocks(int32 BlockSizeFrames,int32 AudioMixerOutputFrames)
```

AST · строки 37–42

```
40 Объявляет — int32 MaxSizeFrames = FMath::Max(AudioMixerOutputFrames, BlockSizeFrames), MinSizeFrames = FMath::Min(AudioMixerOutputFrames, BlockSizeFrames);
41 Возвращает FMath::DivideAndRoundUp(MaxSizeFrames, MinSizeFrames) - 1
```

<a id="sym-680359"></a>

## Metasound::TAudioBusWriterOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAudioBusWriterNode.cpp, строка 48 · function

```
const FNodeClassMetadata & Metasound::TAudioBusWriterOperator::GetNodeInfo()
```

Границы Ctags · строки 48–70

```
50 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("AudioBusWriterDisplayNamePattern", "Audio Bus Writer ({0})", NumChannels); FNodeClassMetadata Info; Info.ClassName = AudioBusWriterNode::GetClassName<NumChannels>(); Info.MajorVersion = AudioBusWriterNode::GetCurrentMajorVersion(); Info.MinorVersion = 0; Info.DisplayName = NodeDisplayName; Info.Description = METASOUND_LOCTEXT("AudioBusWriter_Description", "Sends audio data to the audio bus asset."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Io); return Info; };
67 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
69 Возвращает Info
```

<a id="sym-680360"></a>

## Metasound::TAudioBusWriterOperator::GetNodeInfo::__anon14fd8f670102

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAudioBusWriterNode.cpp, строка 51 · function

```
FNodeClassMetadata Metasound::TAudioBusWriterOperator::GetNodeInfo::__anon14fd8f670102()
```

Лямбда AST · строки 51–65

```
50 Захват лямбды — []
52 Объявляет — FText NodeDisplayName = METASOUND_LOCTEXT_FORMAT("AudioBusWriterDisplayNamePattern", "Audio Bus Writer ({0})", NumChannels);
54 Объявляет — FNodeClassMetadata Info;
55 Записывает в Info.ClassName значение AudioBusWriterNode::GetClassName<NumChannels>()
56 Записывает в Info.MajorVersion значение AudioBusWriterNode::GetCurrentMajorVersion()
57 Записывает в Info.MinorVersion значение 0
58 Записывает в Info.DisplayName значение NodeDisplayName
59 Записывает в Info.Description значение METASOUND_LOCTEXT("AudioBusWriter_Description", "Sends audio data to the audio bus asset.")
60 Записывает в Info.Author значение PluginAuthor
61 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
62 Записывает в Info.DefaultInterface значение GetVertexInterface()
63 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Io)
64 Возвращает Info
```

<a id="sym-680361"></a>

## Metasound::TAudioBusWriterOperator::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAudioBusWriterNode.cpp, строка 72 · function

```
const FVertexInterface & Metasound::TAudioBusWriterOperator::GetVertexInterface()
```

Границы Ctags · строки 72–92

```
74 Объявляет — using namespace AudioBusWriterNode;
76 Объявляет — auto CreateVertexInterface = []() -> FVertexInterface { FInputVertexInterface InputInterface; InputInterface.Add(TInputDataVertex<FAudioBusAsset>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::AudioBus))); for (uint32 i = 0; i < NumChannels; ++i) { InputInterface.Add(TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_WITH_INDEX_AND_METADATA(Inputs::Audio, i))); } FOutputVertexInterface OutputInterface; return FVertexInterface(InputInterface, OutputInterface); };
90 Объявляет — static const FVertexInterface Interface = CreateVertexInterface();
91 Возвращает Interface
```

<a id="sym-680362"></a>

## Metasound::TAudioBusWriterOperator::GetVertexInterface::__anon14fd8f670202

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAudioBusWriterNode.cpp, строка 77 · function

```
FVertexInterface Metasound::TAudioBusWriterOperator::GetVertexInterface::__anon14fd8f670202()
```

Лямбда AST · строки 77–88

```
76 Захват лямбды — []
78 Объявляет — FInputVertexInterface InputInterface;
79 Вызывает InputInterface.Add(TInputDataVertex<FAudioBusAsset>(METASOUND_GET_PARAM_NAME_AND_METADATA(Inputs::AudioBus)))
80 Цикл — for (uint32 i = 0; i < NumChannels; ++i)
82   Вызывает InputInterface.Add(TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_WITH_INDEX_AND_METADATA(Inputs::Audio, i)))
85 Объявляет — FOutputVertexInterface OutputInterface;
87 Возвращает FVertexInterface(InputInterface, OutputInterface)
```

<a id="sym-680363"></a>

## Metasound::TAudioBusWriterOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAudioBusWriterNode.cpp, строка 94 · function

```
TUniquePtr<IOperator> Metasound::TAudioBusWriterOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 94–133

```
96 Объявляет — using namespace Frontend;
97 Объявляет — using namespace AudioBusWriterNode;
99 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
101 Объявляет — bool bHasEnvironmentVars = InParams.Environment.Contains<Audio::FDeviceId>(SourceInterface::Environment::DeviceID);
102 Обновляет bHasEnvironmentVars операцией &= с InParams.Environment.Contains<int32>(SourceInterface::Environment::AudioMixerNumOutputFrames)
103 Обновляет bHasEnvironmentVars операцией &= с InParams.Environment.Contains<uint64>(SourceInterface::Environment::TransmitterID)
105 Если (bHasEnvironmentVars)
107   Объявляет — FAudioBusAssetReadRef AudioBusIn = InputData.GetOrCreateDefaultDataReadReference<FAudioBusAsset>(METASOUND_GET_PARAM_NAME(Inputs::AudioBus), InParams.OperatorSettings);
109   Объявляет — TArray<FAudioBufferReadRef> AudioInputs;
110   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex)
112     Вызывает AudioInputs.Add(InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME_WITH_INDEX(Inputs::Audio, ChannelIndex), InParams.OperatorSettings))
115   Объявляет — FString GraphName;
116   Если (InParams.Environment.Contains<FString>(SourceInterface::Environment::GraphName))
118     Записывает в GraphName значение InParams.Environment.GetValue<FString>(SourceInterface::Environment::GraphName)
120   Иначе
122     Записывает в GraphName значение TEXT("<Unknown>")
125   Возвращает MakeUnique<TAudioBusWriterOperator<NumChannels>>(InParams, MoveTemp(AudioBusIn), MoveTemp(AudioInputs), MoveTemp(GraphName))
127 Иначе
129   Вызывает UE_LOGF(LogMetaSound, Warning, "Audio bus writer node requires audio device ID '%ls', audio mixer num output frames '%ls' and transmitter id '%ls' environment variables" , *SourceInterface::Environment::DeviceID.ToString(), *SourceInterface::Environment::AudioMixerNumOutputFrames.ToString(), *SourceInterface::Environment::TransmitterID.ToString())
131   Возвращает nullptr
```

<a id="sym-680364"></a>

## Metasound::TAudioBusWriterOperator::TAudioBusWriterOperator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAudioBusWriterNode.cpp, строка 135 · function

```
Metasound::TAudioBusWriterOperator::TAudioBusWriterOperator(const FBuildOperatorParams & InParams,FAudioBusAssetReadRef InAudioBusAsset,TArray<FAudioBufferReadRef> InAudioInputs,FString InGraphName)
```

AST · строки 135–140

```
136 Инициализирует — : AudioBusAsset(MoveTemp(InAudioBusAsset)) , AudioInputs(MoveTemp(InAudioInputs))
139 Вызывает Reset(InParams)
```

<a id="sym-680365"></a>

## Metasound::TAudioBusWriterOperator::CreatePatchInput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAudioBusWriterNode.cpp, строка 142 · function

```
void Metasound::TAudioBusWriterOperator::CreatePatchInput()
```

AST · строки 142–207

```
144 Объявляет — using namespace AudioBusPrivate;
146 Объявляет — const FAudioBusProxyPtr& AudioBusProxy = AudioBusAsset->GetAudioBusProxy();
147 Если (AudioBusProxy.IsValid())
149   Если (AudioBusProxy->NumChannels <= 0)
151     Вызывает UE_LOGF(LogMetaSound, Warning, "AudioBusProxy is invalid (NumChannels = %i).", AudioBusProxy->NumChannels)
152     Завершает вызов без значения
155   Объявляет — UAudioBusSubsystem* AudioBusSubsystem = nullptr;
156   Если (FAudioDeviceManager* ADM = FAudioDeviceManager::Get())
158     Если (FAudioDevice* AudioDevice = ADM->GetAudioDeviceRaw(AudioDeviceId))
160       Записывает в AudioBusSubsystem значение AudioDevice->GetSubsystem<UAudioBusSubsystem>()
161       Вызывает check(AudioBusSubsystem)
164   Если (!AudioBusSubsystem)
166     Завершает вызов без значения
169   Записывает в AudioBusChannels значение FMath::Min(uint32(AudioBusProxy->NumChannels), uint32(EAudioBusChannels::MaxChannelCount))
170   Записывает в AudioBusId значение AudioBusProxy->AudioBusId
172   Объявляет — Audio::FAudioBusKey AudioBusKey(AudioBusId);
174   Объявляет — const FString AudioBusWriterNodeBusName = FString::Format(TEXT("_AudioBusWriterNode_AudioBusId_{0}"), { AudioBusId });
175   Вызывает AudioBusSubsystem->StartAudioBus(AudioBusKey, AudioBusWriterNodeBusName, AudioBusChannels, false)
177   Записывает в AudioBusPatchInput значение AudioBusSubsystem->AddPatchInputForSoundAndAudioBus(InstanceID, AudioBusKey, BlockSizeFrames, int32(AudioBusChannels))
178   Объявляет — int32 NumBlocksToPush = InitialNumBlocks();
182   Если (EnableResampledAudioBus && (AudioMixerSampleRate != SampleRate) && (AudioMixerSampleRate > 0.f) && (SampleRate > 0.f))
184     Вызывает UE_LOGF(LogMetaSound, Warning, "Using a audio bus writer node is inefficient if the MetaSound sample rate %f does not match the AudioMixer sample rate %f. Please update MetaSound SampleRate to match the AudioMixer's SampleRate", SampleRate, AudioMixerSampleRate)
186     Если (NumBlocksToPush)
191       Вызывает AudioBusPatchInput.PushAudio(nullptr, NumBlocksToNumSamples(NumBlocksToPush, SampleRate / AudioMixerSampleRate))
194     Записывает в ResampledPatchInput значение MakeUnique<FResampledPatchInput>(AudioBusChannels, AudioMixerSampleRate, SampleRate, BlockSizeFrames, AudioBusPatchInput)
196   Иначе
196     Если (NumBlocksToPush > 0)
199       Вызывает AudioBusPatchInput.PushAudio(nullptr, NumBlocksToNumSamples(NumBlocksToPush))
204   Вызывает InterleavedBuffer.Reset()
205   Вызывает InterleavedBuffer.AddZeroed(NumBlocksToNumSamples(1))
```

<a id="sym-680366"></a>

## Metasound::TAudioBusWriterOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAudioBusWriterNode.cpp, строка 209 · function

```
void Metasound::TAudioBusWriterOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 209–256

```
211 Объявляет — using namespace Frontend;
212 Объявляет — using namespace AudioBusWriterNode;
214 Вызывает InterleavedBuffer.Reset()
215 Записывает в AudioMixerOutputFrames значение INDEX_NONE
216 Записывает в AudioMixerSampleRate значение -1.f
217 Записывает в AudioDeviceId значение INDEX_NONE
218 Записывает в SampleRate значение InParams.OperatorSettings.GetSampleRate()
219 Вызывает AudioBusPatchInput.Reset()
220 Вызывает ResampledPatchInput.Reset()
221 Записывает в AudioBusChannels значение INDEX_NONE
222 Записывает в AudioBusId значение 0
223 Записывает в InstanceID значение 0
224 Записывает в SampleRate значение InParams.OperatorSettings.GetSampleRate()
225 Записывает в BlockSizeFrames значение InParams.OperatorSettings.GetNumFramesPerBlock()
226 Записывает в bWasUnderrunReported значение false
228 Объявляет — bool bHasEnvironmentVars = InParams.Environment.Contains<Audio::FDeviceId>(SourceInterface::Environment::DeviceID);
229 Обновляет bHasEnvironmentVars операцией &= с InParams.Environment.Contains<int32>(SourceInterface::Environment::AudioMixerNumOutputFrames)
230 Обновляет bHasEnvironmentVars операцией &= с InParams.Environment.Contains<uint64>(SourceInterface::Environment::TransmitterID)
232 Если (bHasEnvironmentVars)
234   Записывает в AudioDeviceId значение InParams.Environment.GetValue<Audio::FDeviceId>(SourceInterface::Environment::DeviceID)
235   Записывает в AudioMixerOutputFrames значение InParams.Environment.GetValue<int32>(SourceInterface::Environment::AudioMixerNumOutputFrames)
236   Записывает в InstanceID значение InParams.Environment.GetValue<uint64>(SourceInterface::Environment::TransmitterID)
238 Иначе
240   Вызывает UE_LOGF(LogMetaSound, Warning, "Audio bus writer node requires audio device ID '%ls', audio mixer num output frames '%ls' and transmitter id '%ls' environment variables" , *SourceInterface::Environment::DeviceID.ToString(), *SourceInterface::Environment::AudioMixerNumOutputFrames.ToString(), *SourceInterface::Environment::TransmitterID.ToString())
246 Если (InParams.Environment.Contains<float>(SourceInterface::Environment::AudioMixerSampleRate))
248   Записывает в AudioMixerSampleRate значение InParams.Environment.GetValue<float>(SourceInterface::Environment::AudioMixerSampleRate)
250 Иначе
252   Вызывает UE_LOGF(LogMetaSound, Warning, "Audio bus writer node may not render correctly without the audio mixer sample rate '%ls' environment variable", *SourceInterface::Environment::AudioMixerSampleRate.ToString())
254   Записывает в AudioMixerSampleRate значение SampleRate
```

<a id="sym-680367"></a>

## Metasound::TAudioBusWriterOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAudioBusWriterNode.cpp, строка 259 · function

```
void Metasound::TAudioBusWriterOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 259–269

```
261 Объявляет — using namespace AudioBusWriterNode;
263 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(Inputs::AudioBus), AudioBusAsset)
265 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex)
267   Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME_WITH_INDEX(Inputs::Audio, ChannelIndex), AudioInputs[ChannelIndex])
```

<a id="sym-680368"></a>

## Metasound::TAudioBusWriterOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAudioBusWriterNode.cpp, строка 271 · function

```
void Metasound::TAudioBusWriterOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 271–273

```
272 Пустое тело функции.
```

<a id="sym-680369"></a>

## Metasound::TAudioBusWriterOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAudioBusWriterNode.cpp, строка 275 · function

```
void Metasound::TAudioBusWriterOperator::Execute()
```

AST · строки 275–349

```
277 Объявляет — const FAudioBusProxyPtr& BusProxy = AudioBusAsset->GetAudioBusProxy();
278 Если (BusProxy.IsValid() && BusProxy->AudioBusId != AudioBusId)
280   Вызывает InterleavedBuffer.Reset()
283 Если (InterleavedBuffer.IsEmpty())
286   Если (SampleRate > 0.f && BusProxy.IsValid())
288     Вызывает CreatePatchInput()
292 Если (InterleavedBuffer.IsEmpty())
294   Завершает вызов без значения
298 Объявляет — const float* AudioInputBufferPtrs[NumChannels];
299 Цикл — for (uint32 ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex)
301   Записывает в AudioInputBufferPtrs[ChannelIndex] значение AudioInputs[ChannelIndex]->GetData()
303 Объявляет — float* InterleavedBufferPtr = InterleavedBuffer.GetData();
305 Если (AudioBusChannels == 1)
307   Вызывает FMemory::Memcpy(InterleavedBufferPtr, AudioInputBufferPtrs[0], BlockSizeFrames * sizeof(float))
309 Иначе
316   Объявляет — uint32 MinChannels = FMath::Min(AudioBusChannels, NumChannels);
317   Цикл — for (int32 FrameIndex = 0; FrameIndex < BlockSizeFrames; ++FrameIndex)
321     Цикл — for (uint32 ChannelIndex = 0; ChannelIndex < MinChannels; ++ChannelIndex)
323       Записывает в InterleavedBufferPtr[ChannelIndex] значение *AudioInputBufferPtrs[ChannelIndex]++
327     Обновляет InterleavedBufferPtr операцией += с AudioBusChannels
331 Объявляет — int32 SamplesPushed = -1;
332 Если (ResampledPatchInput.IsValid())
336   Записывает в SamplesPushed значение ResampledPatchInput->PushAudio(InterleavedBuffer.GetData(), InterleavedBuffer.Num())
338 Иначе
341   Записывает в SamplesPushed значение AudioBusPatchInput.PushAudio(InterleavedBuffer.GetData(), InterleavedBuffer.Num())
344 Если (SamplesPushed < InterleavedBuffer.Num() && !bWasUnderrunReported)
346   Вызывает UE_LOGF(LogMetaSound, Warning, "Underrun detected in audio bus writer node.")
347   Записывает в bWasUnderrunReported значение true
```

<a id="sym-680370"></a>

## Metasound::TAudioBusWriterOperator::InitialNumBlocks

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAudioBusWriterNode.cpp, строка 352 · function

```
int32 Metasound::TAudioBusWriterOperator::InitialNumBlocks() const
```

Возвращает результат AudioBusWriterNodeInitialNumBlocks с аргументами BlockSizeFrames, AudioMixerOutputFrames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 352–355

```
354 Возвращает AudioBusWriterNodeInitialNumBlocks(BlockSizeFrames, AudioMixerOutputFrames)
```

<a id="sym-680371"></a>

## Metasound::TAudioBusWriterOperator::NumBlocksToNumSamples

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundAudioBusWriterNode.cpp, строка 357 · function

```
int32 Metasound::TAudioBusWriterOperator::NumBlocksToNumSamples(int32 NumBlocks,float InSampleRateRatio=-1.f) const
```

AST · строки 357–367

```
359 Если (InSampleRateRatio > 0.f)
361   Возвращает FMath::CeilToInt(NumBlocks * BlockSizeFrames * InSampleRateRatio) * AudioBusChannels
363 Иначе
365   Возвращает NumBlocks * BlockSizeFrames * AudioBusChannels
```

<a id="sym-680372"></a>

## UMetaSoundBuilderBase::BeginDestroy

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 39 · function

```
void UMetaSoundBuilderBase::BeginDestroy()
```

AST · строки 39–61

```
41 Объявляет — using namespace Metasound::Frontend;
48 Если (Builder.IsValid())
50   Если (IDocumentBuilderRegistry* BuilderRegistry = IDocumentBuilderRegistry::Get())
52     Объявляет — const FMetasoundFrontendClassName& MetaSoundClassName = Builder.GetConstDocumentChecked().RootGraph.Metadata.GetClassName();
53     Вызывает BuilderRegistry->FinishBuilding(MetaSoundClassName, Builder.GetHintPath())
58   Вызывает Builder.FinishBuilding()
60 Вызывает Super::BeginDestroy()
```

<a id="sym-680373"></a>

## UMetaSoundBuilderBase::AddGraphInputNode

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 63 · function

```
FMetaSoundBuilderNodeOutputHandle UMetaSoundBuilderBase::AddGraphInputNode(FName Name,FName DataType,FMetasoundFrontendLiteral DefaultValue,EMetaSoundBuilderResult & OutResult,bool bIsConstructorInput)
```

AST · строки 63–109

```
65 Объявляет — using namespace Metasound;
67 Объявляет — FMetaSoundBuilderNodeOutputHandle NewHandle;
69 Если (Frontend::IDataTypeRegistry::Get().FindDataTypeRegistryEntry(DataType) == nullptr)
71   Вызывает UE_LOGF(LogMetaSound, Error, "AddGraphInputNode Failed on builder '%ls' when attempting to add '%ls': '%ls' is not a registered DataType", *GetName(), *Name.ToString(), *DataType.ToString())
73 Иначе
75   Объявляет — const FMetasoundFrontendNode* Node = Builder.FindGraphInputNode(Name);
76   Если (Node)
78     Вызывает UE_LOGF(LogMetaSound, Warning, "AddGraphInputNode Failed: Input Node already exists with name '%ls'; returning handle to existing node which may or may not match requested DataType '%ls'", *Name.ToString(), *DataType.ToString())
80   Иначе
82     Объявляет — Frontend::FDocumentIDGenerator& IDGenerator = Frontend::FDocumentIDGenerator::Get();
83     Объявляет — const FMetasoundFrontendDocument& Doc = GetConstBuilder().GetConstDocumentChecked();
85     Объявляет — FMetasoundFrontendClassInput Description;
86     Записывает в Description.Name значение Name
87     Записывает в Description.TypeName значение DataType
88     Записывает в Description.NodeID значение IDGenerator.CreateNodeID(Doc)
89     Записывает в Description.VertexID значение IDGenerator.CreateVertexID(Doc)
90     Записывает в Description.AccessType значение bIsConstructorInput ? EMetasoundFrontendVertexAccessType::Value : EMetasoundFrontendVertexAccessType::Reference
92     Вызывает Description.InitDefault(MoveTemp(DefaultValue))
94     Записывает в Node значение Builder.AddGraphInput(MoveTemp(Description))
97   Если (Node)
99     Объявляет — const TArray<FMetasoundFrontendVertex>& Outputs = Node->Interface.Outputs;
100     Вызывает checkf(!Outputs.IsEmpty(), TEXT("Node should be initialized and have one output."))
102     Записывает в NewHandle.NodeID значение Node->GetID()
103     Записывает в NewHandle.VertexID значение Outputs.Last().VertexID
107 Записывает в OutResult значение NewHandle.IsSet() ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
108 Возвращает NewHandle
```

<a id="sym-680374"></a>

## UMetaSoundBuilderBase::AddGraphOutputNode

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 111 · function

```
FMetaSoundBuilderNodeInputHandle UMetaSoundBuilderBase::AddGraphOutputNode(FName Name,FName DataType,FMetasoundFrontendLiteral DefaultValue,EMetaSoundBuilderResult & OutResult,bool bIsConstructorOutput)
```

AST · строки 111–158

```
113 Объявляет — using namespace Metasound::Frontend;
115 Объявляет — FMetaSoundBuilderNodeInputHandle NewHandle;
117 Если (IDataTypeRegistry::Get().FindDataTypeRegistryEntry(DataType) == nullptr)
119   Вызывает UE_LOGF(LogMetaSound, Error, "AddGraphOutputNode Failed on builder '%ls' when attempting to add '%ls': '%ls' is not a registered DataType", *GetName(), *Name.ToString(), *DataType.ToString())
121 Иначе
123   Объявляет — const FMetasoundFrontendNode* Node = Builder.FindGraphOutputNode(Name);
124   Если (Node)
126     Вызывает UE_LOGF(LogMetaSound, Warning, "AddGraphOutputNode Failed: Output Node already exists with name '%ls'; returning handle to existing node which may or may not match requested DataType '%ls'", *Name.ToString(), *DataType.ToString())
128   Иначе
130     Объявляет — FDocumentIDGenerator& IDGenerator = FDocumentIDGenerator::Get();
131     Объявляет — const FMetasoundFrontendDocument& Doc = GetConstBuilder().GetConstDocumentChecked();
133     Объявляет — FMetasoundFrontendClassOutput Description;
134     Записывает в Description.Name значение Name
135     Записывает в Description.TypeName значение DataType
136     Записывает в Description.NodeID значение IDGenerator.CreateNodeID(Doc)
137     Записывает в Description.VertexID значение IDGenerator.CreateVertexID(Doc)
138     Записывает в Description.AccessType значение bIsConstructorOutput ? EMetasoundFrontendVertexAccessType::Value : EMetasoundFrontendVertexAccessType::Reference
139     Записывает в Node значение Builder.AddGraphOutput(MoveTemp(Description))
142   Если (Node)
144     Объявляет — const TArray<FMetasoundFrontendVertex>& Inputs = Node->Interface.Inputs;
145     Вызывает checkf(!Inputs.IsEmpty(), TEXT("Node should be initialized and have one input."))
147     Объявляет — const FGuid& VertexID = Inputs.Last().VertexID;
148     Если (Builder.SetNodeInputDefault(Node->GetID(), VertexID, DefaultValue))
150       Записывает в NewHandle.NodeID значение Node->GetID()
151       Записывает в NewHandle.VertexID значение VertexID
156 Записывает в OutResult значение NewHandle.IsSet() ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
157 Возвращает NewHandle
```

<a id="sym-680375"></a>

## UMetaSoundBuilderBase::AddGraphPage

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 161 · function

```
void UMetaSoundBuilderBase::AddGraphPage(FName PageName,bool bDuplicateLastGraph,bool bSetAsBuildGraph,EMetaSoundBuilderResult & OutResult)
```

AST · строки 161–177

```
163 Если (const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>())
165   Если (const FMetaSoundPageSettings* PageSettings = Settings->FindPageSettings(PageName))
167     Если (Builder.FindGraphPageIndex(PageSettings->UniqueId) == INDEX_NONE)
169       Вызывает Builder.AddGraphPage(PageSettings->UniqueId, bDuplicateLastGraph, bSetAsBuildGraph)
170       Записывает в OutResult значение EMetaSoundBuilderResult::Succeeded
171       Завершает вызов без значения
176 Записывает в OutResult значение EMetaSoundBuilderResult::Failed
```

<a id="sym-680376"></a>

## UMetaSoundBuilderBase::AddGraphVariable

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 180 · function

```
void UMetaSoundBuilderBase::AddGraphVariable(FName Name,FName DataType,FMetasoundFrontendLiteral DefaultValue,EMetaSoundBuilderResult & OutResult)
```

AST · строки 180–184

```
182 Объявляет — const FMetasoundFrontendVariable* Variable = Builder.AddGraphVariable(Name, DataType, &DefaultValue);
183 Записывает в OutResult значение Variable ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
```

<a id="sym-680377"></a>

## UMetaSoundBuilderBase::AddGraphVariableGetNode

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 186 · function

```
FMetaSoundNodeHandle UMetaSoundBuilderBase::AddGraphVariableGetNode(FName Name,EMetaSoundBuilderResult & OutResult)
```

AST · строки 186–197

```
188 Записывает в OutResult значение EMetaSoundBuilderResult::Failed
189 Объявляет — FMetaSoundNodeHandle NodeHandle;
190 Если (const FMetasoundFrontendNode* AccessorNode = Builder.AddGraphVariableAccessorNode(Name))
192   Записывает в NodeHandle.NodeID значение AccessorNode->GetID()
193   Записывает в OutResult значение EMetaSoundBuilderResult::Succeeded
196 Возвращает NodeHandle
```

<a id="sym-680378"></a>

## UMetaSoundBuilderBase::AddGraphVariableGetDelayedNode

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 199 · function

```
FMetaSoundNodeHandle UMetaSoundBuilderBase::AddGraphVariableGetDelayedNode(FName Name,EMetaSoundBuilderResult & OutResult)
```

AST · строки 199–212

```
201 Объявляет — using namespace Metasound;
203 Записывает в OutResult значение EMetaSoundBuilderResult::Failed
204 Объявляет — FMetaSoundNodeHandle NodeHandle;
205 Если (const FMetasoundFrontendNode* AccessorNode = Builder.AddGraphVariableDeferredAccessorNode(Name))
207   Записывает в NodeHandle.NodeID значение AccessorNode->GetID()
208   Записывает в OutResult значение EMetaSoundBuilderResult::Succeeded
211 Возвращает NodeHandle
```

<a id="sym-680379"></a>

## UMetaSoundBuilderBase::AddGraphVariableSetNode

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 214 · function

```
FMetaSoundNodeHandle UMetaSoundBuilderBase::AddGraphVariableSetNode(FName Name,EMetaSoundBuilderResult & OutResult)
```

AST · строки 214–227

```
216 Объявляет — using namespace Metasound;
218 Записывает в OutResult значение EMetaSoundBuilderResult::Failed
219 Объявляет — FMetaSoundNodeHandle NodeHandle;
220 Если (const FMetasoundFrontendNode* MutatorNode = Builder.AddGraphVariableMutatorNode(Name))
222   Записывает в NodeHandle.NodeID значение MutatorNode->GetID()
223   Записывает в OutResult значение EMetaSoundBuilderResult::Succeeded
226 Возвращает NodeHandle
```

<a id="sym-680380"></a>

## UMetaSoundBuilderBase::AddInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 229 · function

```
void UMetaSoundBuilderBase::AddInterface(FName InterfaceName,EMetaSoundBuilderResult & OutResult)
```

AST · строки 229–233

```
231 Объявляет — const bool bInterfaceAdded = Builder.AddInterface(InterfaceName);
232 Записывает в OutResult значение bInterfaceAdded ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
```

<a id="sym-680381"></a>

## UMetaSoundBuilderBase::AddTransactionListener

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 235 · function

```
FDelegateHandle UMetaSoundBuilderBase::AddTransactionListener(TSharedRef<Metasound::Frontend::IDocumentBuilderTransactionListener> BuilderListener)
```

AST · строки 235–239

```
237 Вызывает BuilderListener->OnBuilderReloaded(GetBuilderDelegates())
238 Возвращает BuilderReloadDelegate.AddSP(BuilderListener, &Metasound::Frontend::IDocumentBuilderTransactionListener::OnBuilderReloaded)
```

<a id="sym-680382"></a>

## UMetaSoundBuilderBase::AddNode

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 241 · function

```
FMetaSoundNodeHandle UMetaSoundBuilderBase::AddNode(const TScriptInterface<IMetaSoundDocumentInterface> & NodeClass,EMetaSoundBuilderResult & OutResult)
```

AST · строки 241–294

```
243 Объявляет — using namespace Metasound;
244 Объявляет — using namespace Metasound::Frontend;
246 Объявляет — FMetaSoundNodeHandle NewHandle;
248 Если (NodeClass)
250   Объявляет — UObject* NodeClassObject = NodeClass.GetObject();
251   Вызывает check(NodeClassObject)
253   Ветка препроцессора — #if WITH_EDITOR
255     Объявляет — const bool bIsInvalidReference = !NodeClassObject->IsAsset() && Builder.CastDocumentObjectChecked<UObject>().IsAsset();
256     Ветка препроцессора — #else
257       Объявляет — constexpr bool bIsInvalidReference = false;
260   Если (bIsInvalidReference)
262     Объявляет — UObject& ThisBuildersObject = Builder.CastDocumentObjectChecked<UObject>();
263     Вызывает UE_LOGF(LogMetaSound, Warning, "Failed to add node of transient asset '%ls' to serialized asset '%ls': " "Transient object node class cannot be referenced from asset node class.", *NodeClassObject->GetPathName(), *ThisBuildersObject.GetPathName())
269   Иначе
271     Вызывает RegisterGraphIfOutstandingTransactions(*NodeClassObject)
273     Объявляет — const FMetasoundFrontendDocument& NodeClassDoc = NodeClass->GetConstDocument();
274     Объявляет — const FMetasoundFrontendGraphClass& NodeClassGraph = NodeClassDoc.RootGraph;
276     Объявляет — const EMetasoundFrontendClassAccessFlags AccessFlags = NodeClassGraph.Metadata.GetAccessFlags();
277     Если (!EnumHasAnyFlags(AccessFlags, EMetasoundFrontendClassAccessFlags::Referenceable))
279       Вызывает UE_LOGF(LogMetaSound, Warning, "Failed to add new node of graph class '%ls': Class access flag '%ls' not set.", *NodeClassGraph.Metadata.GetClassName().ToString(), *LexToString(EMetasoundFrontendClassAccessFlags::Referenceable))
282       Записывает в OutResult значение EMetaSoundBuilderResult::Failed
283       Возвращает NewHandle
285     Если (const FMetasoundFrontendNode* NewNode = Builder.AddGraphNode(NodeClassGraph))
287       Записывает в NewHandle.NodeID значение NewNode->GetID()
292 Записывает в OutResult значение NewHandle.IsSet() ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
293 Возвращает NewHandle
```

<a id="sym-680383"></a>

## UMetaSoundBuilderBase::AddNodeByClassName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 296 · function

```
FMetaSoundNodeHandle UMetaSoundBuilderBase::AddNodeByClassName(const FMetasoundFrontendClassName & InClassName,int32 MajorVersion,EMetaSoundBuilderResult & OutResult)
```

Возвращает результат AddNodeByClassName с аргументами InClassName, OutResult, MajorVersion. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–299

```
298 Возвращает AddNodeByClassName(InClassName, OutResult, MajorVersion)
```

<a id="sym-680384"></a>

## UMetaSoundBuilderBase::AddNodeByClassName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 301 · function

```
FMetaSoundNodeHandle UMetaSoundBuilderBase::AddNodeByClassName(const FMetasoundFrontendClassName & InClassName,EMetaSoundBuilderResult & OutResult,int32 MajorVersion)
```

AST · строки 301–331

```
303 Объявляет — using namespace Metasound;
304 Объявляет — using namespace Metasound::Frontend;
306 Объявляет — FMetaSoundNodeHandle NewHandle;
307 Объявляет — FMetaSoundClassInfo ClassInfo;
308 Если (!ISearchEngine::Get().FindRegisteredClass(InClassName, MajorVersion, ClassInfo))
310   Вызывает UE_LOGF(LogMetaSound, Error, "Failed to add new node by class name '%ls' and major version '%d': Class not found", *InClassName.ToString(), MajorVersion)
311   Записывает в OutResult значение EMetaSoundBuilderResult::Failed
312   Возвращает NewHandle
315 Если (!EnumHasAnyFlags(ClassInfo.AccessFlags, EMetasoundFrontendClassAccessFlags::Referenceable))
317   Вызывает UE_LOGF(LogMetaSound, Warning, "Failed to add new node by name of class '%ls': Class access flag '%ls' not set.", *InClassName.ToString(), *LexToString(EMetasoundFrontendClassAccessFlags::Referenceable))
320   Записывает в OutResult значение EMetaSoundBuilderResult::Failed
321   Возвращает NewHandle
324 Если (const FMetasoundFrontendNode* NewNode = Builder.AddNodeByClassName(InClassName, MajorVersion))
326   Записывает в NewHandle.NodeID значение NewNode->GetID()
329 Записывает в OutResult значение NewHandle.IsSet() ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
330 Возвращает NewHandle
```

<a id="sym-680385"></a>

## UMetaSoundBuilderBase::Build

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 334 · function

```
TScriptInterface<IMetaSoundDocumentInterface> UMetaSoundBuilderBase::Build(const FMetaSoundBuilderOptions & Options) const
```

AST · строки 334–343

```
336 Если (Options.ExistingMetaSound)
338   Вызывает BuildAndOverwriteMetaSoundInternal(Options.ExistingMetaSound, Options.bForceUniqueClassName)
339   Возвращает Options.ExistingMetaSound
342 Возвращает BuildNewMetaSound(Options.Name)
```

<a id="sym-680386"></a>

## UMetaSoundBuilderBase::BuildAndOverwriteMetaSound

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 346 · function

```
void UMetaSoundBuilderBase::BuildAndOverwriteMetaSound(TScriptInterface<IMetaSoundDocumentInterface> ExistingMetaSound,bool bForceUniqueClassName)
```

AST · строки 346–364

```
348 Объявляет — UObject* MetaSoundPtr = ExistingMetaSound.GetObject();
349 Если (!MetaSoundPtr)
351   Вызывает UE_LOGF(LogMetaSound, Error, "Failed to build and overwrite MetaSound: No existing MetaSound supplied.")
352   Завершает вызов без значения
355 Если (MetaSoundPtr->IsAsset())
357   Вызывает UE_LOGF(LogMetaSound, Error, "Failed to build and overwrite MetaSound: Cannot overwrite serialized asset " "(use 'BuildNewMetaSound' to create a new, transient MetaSound. Overwriting serialized asset is only " "supported at edit-time via UMetaSoundEditorSubsystem::BuildToAsset.")
360   Завершает вызов без значения
363 Вызывает BuildAndOverwriteMetaSoundInternal(ExistingMetaSound, bForceUniqueClassName)
```

<a id="sym-680387"></a>

## UMetaSoundBuilderBase::BuildInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 366 · function

```
void UMetaSoundBuilderBase::BuildInternal(TScriptInterface<IMetaSoundDocumentInterface> NewMetaSound,const FMetasoundFrontendClassName * InDocClassName) const
```

AST · строки 366–382

```
368 Объявляет — using namespace Metasound::Engine;
372 Если (InDocClassName)
374   Вызывает FDocumentBuilderRegistry::GetChecked().FinishBuilding(*InDocClassName)
377 Объявляет — FMetaSoundFrontendDocumentBuilder NewDocBuilder(NewMetaSound);
379 Объявляет — constexpr bool bResetVersion = false;
380 Вызывает NewDocBuilder.InitDocument(&GetConstBuilder().GetConstDocumentChecked(), InDocClassName, bResetVersion)
381 Вызывает NewMetaSound->ConformObjectToDocument()
```

<a id="sym-680388"></a>

## UMetaSoundBuilderBase::ClearMemberMetadata

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 385 · function

```
bool UMetaSoundBuilderBase::ClearMemberMetadata(const FGuid & InMemberID)
```

Возвращает результат Builder.ClearMemberMetadata с аргументами InMemberID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–388

```
387 Возвращает Builder.ClearMemberMetadata(InMemberID)
```

<a id="sym-680389"></a>

## UMetaSoundBuilderBase::ConformObjectToDocument

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 391 · function

```
bool UMetaSoundBuilderBase::ConformObjectToDocument()
```

Возвращает результат Builder.ConformObjectToDocument без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–394

```
393 Возвращает Builder.ConformObjectToDocument()
```

<a id="sym-680390"></a>

## UMetaSoundBuilderBase::ContainsNode

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 396 · function

```
bool UMetaSoundBuilderBase::ContainsNode(const FMetaSoundNodeHandle & NodeHandle) const
```

Возвращает результат Builder.ContainsNode с аргументами NodeHandle.NodeID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–399

```
398 Возвращает Builder.ContainsNode(NodeHandle.NodeID)
```

<a id="sym-680391"></a>

## UMetaSoundBuilderBase::ContainsNodeInput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 401 · function

```
bool UMetaSoundBuilderBase::ContainsNodeInput(const FMetaSoundBuilderNodeInputHandle & InputHandle) const
```

AST · строки 401–404

```
403 Возвращает Builder.FindNodeInput(InputHandle.NodeID, InputHandle.VertexID) != nullptr
```

<a id="sym-680392"></a>

## UMetaSoundBuilderBase::ContainsNodeOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 406 · function

```
bool UMetaSoundBuilderBase::ContainsNodeOutput(const FMetaSoundBuilderNodeOutputHandle & OutputHandle) const
```

AST · строки 406–409

```
408 Возвращает Builder.FindNodeOutput(OutputHandle.NodeID, OutputHandle.VertexID) != nullptr
```

<a id="sym-680393"></a>

## UMetaSoundBuilderBase::ConnectNodes

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 411 · function

```
void UMetaSoundBuilderBase::ConnectNodes(const FMetaSoundBuilderNodeOutputHandle & NodeOutputHandle,const FMetaSoundBuilderNodeInputHandle & NodeInputHandle,EMetaSoundBuilderResult & OutResult)
```

AST · строки 411–468

```
413 Объявляет — using namespace Metasound::Frontend;
415 Записывает в OutResult значение EMetaSoundBuilderResult::Failed
417 Объявляет — FMetasoundFrontendEdge NewEdge { NodeOutputHandle.NodeID, NodeOutputHandle.VertexID, NodeInputHandle.NodeID, NodeInputHandle.VertexID };
418 Объявляет — const EInvalidEdgeReason InvalidEdgeReason = Builder.IsValidEdge(NewEdge);
420 Если (InvalidEdgeReason == Metasound::Frontend::EInvalidEdgeReason::None)
422   Ветка препроцессора — #if !NO_LOGGING
423     Объявляет — const FMetasoundFrontendNode* OldOutputNode = nullptr;
424     Объявляет — const FMetasoundFrontendVertex* OldOutputVertex = nullptr;
425     Если (Builder.IsNodeInputConnected(NodeInputHandle.NodeID, NodeInputHandle.VertexID))
427       Записывает в OldOutputVertex значение Builder.FindNodeOutputConnectedToNodeInput(NodeInputHandle.NodeID, NodeInputHandle.VertexID, &OldOutputNode)
431   Объявляет — const bool bRemovedEdge = Builder.RemoveEdgeToNodeInput(NodeInputHandle.NodeID, NodeInputHandle.VertexID);
432   Вызывает Builder.AddEdge(MoveTemp(NewEdge))
434   Ветка препроцессора — #if !NO_LOGGING
435     Если (bRemovedEdge)
437       Вызывает checkf(OldOutputNode, TEXT("MetaSound edge was removed from output but output node not found."))
438       Вызывает checkf(OldOutputVertex, TEXT("MetaSound edge was removed from output but output vertex not found."))
440       Объявляет — const FMetasoundFrontendNode* InputNode = Builder.FindNode(NodeInputHandle.NodeID);
441       Вызывает checkf(InputNode, TEXT("Edge was deemed valid but input parent node is missing"))
443       Объявляет — const FMetasoundFrontendVertex* InputVertex = Builder.FindNodeInput(NodeInputHandle.NodeID, NodeInputHandle.VertexID);
444       Вызывает checkf(InputVertex, TEXT("Edge was deemed valid but input is missing"))
446       Объявляет — const FMetasoundFrontendNode* OutputNode = Builder.FindNode(NodeOutputHandle.NodeID);
447       Вызывает checkf(OutputNode, TEXT("Edge was deemed valid but output parent node is missing"))
449       Объявляет — const FMetasoundFrontendVertex* OutputVertex = Builder.FindNodeOutput(NodeOutputHandle.NodeID, NodeOutputHandle.VertexID);
450       Вызывает checkf(OutputVertex, TEXT("Edge was deemed valid but output is missing"))
452       Вызывает UE_LOGF(LogMetaSound, Verbose, "Removed connection from node output '%ls:%ls' to node '%ls:%ls' in order to connect to node output '%ls:%ls'", *OldOutputNode->Name.ToString(), *OldOutputVertex->Name.ToString(), *InputNode->Name.ToString(), *InputVertex->Name.ToString(), *OutputNode->Name.ToString(), *OutputVertex->Name.ToString())
462   Записывает в OutResult значение EMetaSoundBuilderResult::Succeeded
464 Иначе
466   Вызывает UE_LOGF(LogMetaSound, Warning, "Builder '%ls' 'ConnectNodes' failed: '%ls'", *GetName(), *LexToString(InvalidEdgeReason))
```

<a id="sym-680394"></a>

## UMetaSoundBuilderBase::ConnectNodes

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 470 · function

```
void UMetaSoundBuilderBase::ConnectNodes(const FMetaSoundNodeHandle & SourceNode,const FName & OutputName,const FMetaSoundNodeHandle & DestinationNode,const FName & InputName,EMetaSoundBuilderResult & OutResult)
```

AST · строки 470–477

```
472 Объявляет — FMetaSoundBuilderNodeOutputHandle Out = FindNodeOutputByName(SourceNode, OutputName, OutResult);
473 Если (OutResult == EMetaSoundBuilderResult::Failed)
473   Завершает вызов без значения
474 Объявляет — FMetaSoundBuilderNodeInputHandle In = FindNodeInputByName(DestinationNode, InputName, OutResult);
475 Если (OutResult == EMetaSoundBuilderResult::Failed)
475   Завершает вызов без значения
476 Вызывает ConnectNodes(Out, In, OutResult)
```

<a id="sym-680395"></a>

## UMetaSoundBuilderBase::ConnectNodesByInterfaceBindings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 479 · function

```
void UMetaSoundBuilderBase::ConnectNodesByInterfaceBindings(const FMetaSoundNodeHandle & FromNodeHandle,const FMetaSoundNodeHandle & ToNodeHandle,EMetaSoundBuilderResult & OutResult)
```

AST · строки 479–483

```
481 Объявляет — const bool bEdgesAdded = Builder.AddEdgesByNodeClassInterfaceBindings(FromNodeHandle.NodeID, ToNodeHandle.NodeID);
482 Записывает в OutResult значение bEdgesAdded ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
```

<a id="sym-680396"></a>

## UMetaSoundBuilderBase::ConnectNodeOutputsToMatchingGraphInterfaceOutputs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 485 · function

```
TArray<FMetaSoundBuilderNodeInputHandle> UMetaSoundBuilderBase::ConnectNodeOutputsToMatchingGraphInterfaceOutputs(const FMetaSoundNodeHandle & NodeHandle,EMetaSoundBuilderResult & OutResult)
```

AST · строки 485–506

```
487 Объявляет — TArray<const FMetasoundFrontendEdge*> NewEdges;
488 Объявляет — const bool bEdgesAdded = Builder.AddEdgesFromMatchingInterfaceNodeOutputsToGraphOutputs(NodeHandle.NodeID, NewEdges);
489 Записывает в OutResult значение bEdgesAdded ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
491 Объявляет — TArray<FMetaSoundBuilderNodeInputHandle> ConnectedVertices;
492 Вызывает Algo::Transform(NewEdges, ConnectedVertices, [this](const FMetasoundFrontendEdge* NewEdge) { #if DO_CHECK { check(NewEdge); const FMetasoundFrontendVertex* Vertex = Builder.FindNodeInput(NewEdge->ToNodeID, NewEdge->ToVertexID); checkf(Vertex, TEXT("Edge node output to interface output connection reported success but vertex not found.")); } #endif // DO_CHECK return FMetaSoundBuilderNodeInputHandle(NewEdge->ToNodeID, NewEdge->ToVertexID); })
505 Возвращает ConnectedVertices
```

<a id="sym-680397"></a>

## UMetaSoundBuilderBase::ConnectNodeOutputsToMatchingGraphInterfaceOutputs::__anon18edde4a0102

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 493 · function

```
UMetaSoundBuilderBase::ConnectNodeOutputsToMatchingGraphInterfaceOutputs::__anon18edde4a0102(const FMetasoundFrontendEdge* NewEdge)
```

Лямбда AST · строки 493–503

```
492 Захват лямбды — [this]
494 Ветка препроцессора — #if DO_CHECK
496   Вызывает check(NewEdge)
497   Объявляет — const FMetasoundFrontendVertex* Vertex = Builder.FindNodeInput(NewEdge->ToNodeID, NewEdge->ToVertexID);
498   Вызывает checkf(Vertex, TEXT("Edge node output to interface output connection reported success but vertex not found."))
502 Возвращает FMetaSoundBuilderNodeInputHandle(NewEdge->ToNodeID, NewEdge->ToVertexID)
```

<a id="sym-680398"></a>

## UMetaSoundBuilderBase::ConnectNodeInputsToMatchingGraphInterfaceInputs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 508 · function

```
TArray<FMetaSoundBuilderNodeOutputHandle> UMetaSoundBuilderBase::ConnectNodeInputsToMatchingGraphInterfaceInputs(const FMetaSoundNodeHandle & NodeHandle,EMetaSoundBuilderResult & OutResult)
```

AST · строки 508–529

```
510 Объявляет — TArray<const FMetasoundFrontendEdge*> NewEdges;
511 Объявляет — const bool bEdgesAdded = Builder.AddEdgesFromMatchingInterfaceNodeInputsToGraphInputs(NodeHandle.NodeID, NewEdges);
512 Записывает в OutResult значение bEdgesAdded ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
514 Объявляет — TArray<FMetaSoundBuilderNodeOutputHandle> ConnectedVertices;
515 Вызывает Algo::Transform(NewEdges, ConnectedVertices, [this](const FMetasoundFrontendEdge* NewEdge) { #if DO_CHECK { check(NewEdge); const FMetasoundFrontendVertex* Vertex = Builder.FindNodeOutput(NewEdge->FromNodeID, NewEdge->FromVertexID); checkf(Vertex, TEXT("Edge node input to interface input connection reported success but vertex not found.")); } #endif // DO_CHECK return FMetaSoundBuilderNodeOutputHandle(NewEdge->FromNodeID, NewEdge->FromVertexID); })
528 Возвращает ConnectedVertices
```

<a id="sym-680399"></a>

## UMetaSoundBuilderBase::ConnectNodeInputsToMatchingGraphInterfaceInputs::__anon18edde4a0202

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 516 · function

```
UMetaSoundBuilderBase::ConnectNodeInputsToMatchingGraphInterfaceInputs::__anon18edde4a0202(const FMetasoundFrontendEdge* NewEdge)
```

Лямбда AST · строки 516–526

```
515 Захват лямбды — [this]
517 Ветка препроцессора — #if DO_CHECK
519   Вызывает check(NewEdge)
520   Объявляет — const FMetasoundFrontendVertex* Vertex = Builder.FindNodeOutput(NewEdge->FromNodeID, NewEdge->FromVertexID);
521   Вызывает checkf(Vertex, TEXT("Edge node input to interface input connection reported success but vertex not found."))
525 Возвращает FMetaSoundBuilderNodeOutputHandle(NewEdge->FromNodeID, NewEdge->FromVertexID)
```

<a id="sym-680400"></a>

## UMetaSoundBuilderBase::ConnectNodeOutputToGraphOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 531 · function

```
void UMetaSoundBuilderBase::ConnectNodeOutputToGraphOutput(FName GraphOutputName,const FMetaSoundBuilderNodeOutputHandle & NodeOutputHandle,EMetaSoundBuilderResult & OutResult)
```

AST · строки 531–553

```
533 Объявляет — using namespace Metasound::Frontend;
535 Записывает в OutResult значение EMetaSoundBuilderResult::Failed
537 Если (const FMetasoundFrontendNode* GraphOutputNode = Builder.FindGraphOutputNode(GraphOutputName))
539   Объявляет — const FMetasoundFrontendVertex& InputVertex = GraphOutputNode->Interface.Inputs.Last();
540   Объявляет — FMetasoundFrontendEdge NewEdge { NodeOutputHandle.NodeID, NodeOutputHandle.VertexID, GraphOutputNode->GetID(), InputVertex.VertexID };
541   Объявляет — const EInvalidEdgeReason InvalidEdgeReason = Builder.IsValidEdge(NewEdge);
542   Если (InvalidEdgeReason == EInvalidEdgeReason::None)
544     Вызывает Builder.RemoveEdgeToNodeInput(GraphOutputNode->GetID(), InputVertex.VertexID)
545     Вызывает Builder.AddEdge(MoveTemp(NewEdge))
546     Записывает в OutResult значение EMetaSoundBuilderResult::Succeeded
548   Иначе
550     Вызывает UE_LOGF(LogMetaSound, Warning, "Builder '%ls' 'ConnectNodeOutputToGraphOutput' failed: '%ls'", *GetName(), *LexToString(InvalidEdgeReason))
```

<a id="sym-680401"></a>

## UMetaSoundBuilderBase::ConnectNodeToGraphOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 555 · function

```
void UMetaSoundBuilderBase::ConnectNodeToGraphOutput(const FMetaSoundNodeHandle & SourceNode,const FName & NodeOutputName,const FName & GraphOutputName,EMetaSoundBuilderResult & OutResult)
```

AST · строки 555–563

```
557 Объявляет — FMetaSoundBuilderNodeOutputHandle NodeOut = UMetaSoundBuilderBase::FindNodeOutputByName(SourceNode, NodeOutputName, OutResult);
558 Если (OutResult != EMetaSoundBuilderResult::Succeeded)
560   Завершает вызов без значения
562 Вызывает ConnectNodeOutputToGraphOutput(GraphOutputName, NodeOut, OutResult)
```

<a id="sym-680402"></a>

## UMetaSoundBuilderBase::ConnectNodeToGraphOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 565 · function

```
void UMetaSoundBuilderBase::ConnectNodeToGraphOutput(const FMetaSoundNodeHandle & SourceNode,const FName & NodeOutputName,const FMetaSoundBuilderNodeInputHandle & GraphOutput,EMetaSoundBuilderResult & OutResult)
```

AST · строки 565–573

```
567 Объявляет — FMetaSoundBuilderNodeOutputHandle NodeOut = UMetaSoundBuilderBase::FindNodeOutputByName(SourceNode, NodeOutputName, OutResult);
568 Если (OutResult != EMetaSoundBuilderResult::Succeeded)
570   Завершает вызов без значения
572 Вызывает ConnectNodes(NodeOut, GraphOutput, OutResult)
```

<a id="sym-680403"></a>

## UMetaSoundBuilderBase::ConnectNodeInputToGraphInput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 575 · function

```
void UMetaSoundBuilderBase::ConnectNodeInputToGraphInput(FName GraphInputName,const FMetaSoundBuilderNodeInputHandle & NodeInputHandle,EMetaSoundBuilderResult & OutResult)
```

AST · строки 575–597

```
577 Объявляет — using namespace Metasound::Frontend;
579 Записывает в OutResult значение EMetaSoundBuilderResult::Failed
581 Если (const FMetasoundFrontendNode* GraphInputNode = Builder.FindGraphInputNode(GraphInputName))
583   Объявляет — const FMetasoundFrontendVertex& OutputVertex = GraphInputNode->Interface.Outputs.Last();
584   Объявляет — FMetasoundFrontendEdge NewEdge { GraphInputNode->GetID(), OutputVertex.VertexID, NodeInputHandle.NodeID, NodeInputHandle.VertexID };
585   Объявляет — const EInvalidEdgeReason InvalidEdgeReason = Builder.IsValidEdge(NewEdge);
586   Если (InvalidEdgeReason == EInvalidEdgeReason::None)
588     Вызывает Builder.RemoveEdgeToNodeInput(NodeInputHandle.NodeID, NodeInputHandle.VertexID)
589     Вызывает Builder.AddEdge(MoveTemp(NewEdge))
590     Записывает в OutResult значение EMetaSoundBuilderResult::Succeeded
592   Иначе
594     Вызывает UE_LOGF(LogMetaSound, Warning, "Builder '%ls' 'ConnectNodeInputToGraphInput' failed: '%ls'", *GetName(), *LexToString(InvalidEdgeReason))
```

<a id="sym-680404"></a>

## UMetaSoundBuilderBase::ConnectGraphInputToNode

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 599 · function

```
void UMetaSoundBuilderBase::ConnectGraphInputToNode(const FName & GraphInputName,const FMetaSoundNodeHandle & DestinationNode,const FName & InputName,EMetaSoundBuilderResult & OutResult)
```

AST · строки 599–607

```
601 Объявляет — FMetaSoundBuilderNodeInputHandle In = FindNodeInputByName(DestinationNode, InputName, OutResult);
602 Если (OutResult == EMetaSoundBuilderResult::Failed)
604   Завершает вызов без значения
606 Вызывает ConnectNodeInputToGraphInput(GraphInputName, In, OutResult)
```

<a id="sym-680405"></a>

## UMetaSoundBuilderBase::ConvertFromPreset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 609 · function

```
void UMetaSoundBuilderBase::ConvertFromPreset(EMetaSoundBuilderResult & OutResult)
```

AST · строки 609–626

```
611 Объявляет — using namespace Metasound::Frontend;
612 Если (Builder.IsDocumentConfiguredBy<FPresetTemplate>())
614   Вызывает Builder.SetTemplate({ })
615   Вызывает Builder.ConfigureDocument()
617   Ветка препроцессора — #if WITH_EDITORONLY_DATA
618     Вызывает Builder.SetIsGraphEditable(true)
621   Записывает в OutResult значение EMetaSoundBuilderResult::Succeeded
622   Завершает вызов без значения
625 Записывает в OutResult значение EMetaSoundBuilderResult::Failed
```

<a id="sym-680406"></a>

## UMetaSoundBuilderBase::ConvertToPreset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 628 · function

```
void UMetaSoundBuilderBase::ConvertToPreset(const TScriptInterface<IMetaSoundDocumentInterface> & ParentNodeClass,EMetaSoundBuilderResult & OutResult)
```

AST · строки 628–673

```
630 Объявляет — using namespace Metasound::Frontend;
632 Объявляет — const IMetaSoundDocumentInterface* ParentInterface = ParentNodeClass.GetInterface();
633 Если (!ParentInterface)
635   Записывает в OutResult значение EMetaSoundBuilderResult::Failed
636   Завершает вызов без значения
640 Если (Cast<UMetaSoundBuilderDocument>(ParentInterface))
642   Вызывает UE_LOGF(LogMetaSound, Warning, "Transient document builders cannot be referenced when converting builder '%ls' to a preset. Build the parent node class as an asset first or use an existing asset instead", *GetName())
643   Записывает в OutResult значение EMetaSoundBuilderResult::Failed
644   Завершает вызов без значения
648 Объявляет — const UClass& BaseMetaSoundClass = ParentInterface->GetBaseMetaSoundUClass();
649 Объявляет — UObject* ParentObject = ParentNodeClass.GetObject();
650 Если (!ParentObject || (ParentObject && !ParentObject->IsA(&BaseMetaSoundClass)))
652   Вызывает UE_LOGF(LogMetaSound, Warning, "The referenced node type must match the base MetaSound class when converting builder '%ls' to a preset (ex. source preset must reference another source)", *GetName())
653   Записывает в OutResult значение EMetaSoundBuilderResult::Failed
654   Завершает вызов без значения
658 Если (FMetasoundAssetBase* ParentMetaSoundAsset = Metasound::IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(ParentObject))
660   Объявляет — Metasound::Frontend::FMetaSoundAssetRegistrationOptions RegOptions;
661   Записывает в RegOptions.PageOrder значение UMetaSoundSettings::GetPageOrder()
662   Вызывает ParentMetaSoundAsset->UpdateAndRegisterForExecution(RegOptions)
665 Объявляет — TSharedRef<FDocumentModifyDelegates> DocumentDelegates = MakeShared<FDocumentModifyDelegates>(ParentInterface->GetConstDocument());
666 Вызывает InitDelegates(*DocumentDelegates)
668 Объявляет — TInstancedStruct<FMetaSoundFrontendPresetTemplate> NewPresetConfig = TInstancedStruct<FMetaSoundFrontendPresetTemplate>::Make();
669 Записывает в NewPresetConfig.GetMutable().Parent значение ParentObject
671 Вызывает Builder.SetTemplate(MoveTemp(NewPresetConfig))
672 Записывает в OutResult значение Builder.ConfigureDocument() ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
```

<a id="sym-680407"></a>

## UMetaSoundBuilderBase::DisconnectNodes

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 675 · function

```
void UMetaSoundBuilderBase::DisconnectNodes(const FMetaSoundBuilderNodeOutputHandle & NodeOutputHandle,const FMetaSoundBuilderNodeInputHandle & NodeInputHandle,EMetaSoundBuilderResult & OutResult)
```

AST · строки 675–685

```
677 Объявляет — const bool bEdgeRemoved = Builder.RemoveEdge(FMetasoundFrontendEdge { NodeOutputHandle.NodeID, NodeOutputHandle.VertexID, NodeInputHandle.NodeID, NodeInputHandle.VertexID, });
684 Записывает в OutResult значение bEdgeRemoved ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
```

<a id="sym-680408"></a>

## UMetaSoundBuilderBase::DisconnectNodeInput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 687 · function

```
void UMetaSoundBuilderBase::DisconnectNodeInput(const FMetaSoundBuilderNodeInputHandle & NodeInputHandle,EMetaSoundBuilderResult & OutResult)
```

AST · строки 687–691

```
689 Объявляет — const bool bEdgeRemoved = Builder.RemoveEdgeToNodeInput(NodeInputHandle.NodeID, NodeInputHandle.VertexID);
690 Записывает в OutResult значение bEdgeRemoved ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
```

<a id="sym-680409"></a>

## UMetaSoundBuilderBase::DisconnectNodeOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 693 · function

```
void UMetaSoundBuilderBase::DisconnectNodeOutput(const FMetaSoundBuilderNodeOutputHandle & NodeOutputHandle,EMetaSoundBuilderResult & OutResult)
```

AST · строки 693–697

```
695 Объявляет — const bool bEdgeRemoved = Builder.RemoveEdgesFromNodeOutput(NodeOutputHandle.NodeID, NodeOutputHandle.VertexID);
696 Записывает в OutResult значение bEdgeRemoved ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
```

<a id="sym-680410"></a>

## UMetaSoundBuilderBase::DisconnectNodesByInterfaceBindings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 699 · function

```
void UMetaSoundBuilderBase::DisconnectNodesByInterfaceBindings(const FMetaSoundNodeHandle & FromNodeHandle,const FMetaSoundNodeHandle & ToNodeHandle,EMetaSoundBuilderResult & OutResult)
```

AST · строки 699–703

```
701 Объявляет — const bool bEdgesRemoved = Builder.RemoveEdgesByNodeClassInterfaceBindings(FromNodeHandle.NodeID, ToNodeHandle.NodeID);
702 Записывает в OutResult значение bEdgesRemoved ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
```

<a id="sym-680411"></a>

## UMetaSoundBuilderBase::FindNodeInputByName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 705 · function

```
FMetaSoundBuilderNodeInputHandle UMetaSoundBuilderBase::FindNodeInputByName(const FMetaSoundNodeHandle & NodeHandle,FName InputName,EMetaSoundBuilderResult & OutResult)
```

AST · строки 705–734

```
707 Если (const FMetasoundFrontendNode* Node = Builder.FindNode(NodeHandle.NodeID))
709   Объявляет — const TArray<FMetasoundFrontendVertex>& InputVertices = Node->Interface.Inputs;
711   Объявляет — auto FindByNamePredicate = [&InputName](const FMetasoundFrontendVertex& Vertex) { return Vertex.Name == InputName; };
712   Если (const FMetasoundFrontendVertex* Input = InputVertices.FindByPredicate(FindByNamePredicate))
714     Записывает в OutResult значение EMetaSoundBuilderResult::Succeeded
715     Возвращает FMetaSoundBuilderNodeInputHandle(Node->GetID(), Input->VertexID)
718   Объявляет — FString NodeClassName = TEXT("N/A");
719   Если (const FMetasoundFrontendClass* Class = Builder.FindDependency(Node->ClassID))
721     Записывает в NodeClassName значение Class->Metadata.GetClassName().ToString()
724   Вызывает UE_LOGF(LogMetaSound, Display, "Builder '%ls' failed to find node input '%ls': Node class '%ls' contains no such input", *GetName(), *InputName.ToString(), *NodeClassName)
726 Иначе
728   Вызывает UE_LOGF(LogMetaSound, Display, "Builder '%ls' failed to find node input '%ls': Node with ID '%ls' not found", *GetName(), *InputName.ToString(), *NodeHandle.NodeID.ToString())
732 Записывает в OutResult значение EMetaSoundBuilderResult::Failed
733 Возвращает { }
```

<a id="sym-680412"></a>

## UMetaSoundBuilderBase::FindNodeInputByName::__anon18edde4a0302

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 711 · function

```
UMetaSoundBuilderBase::FindNodeInputByName::__anon18edde4a0302(const FMetasoundFrontendVertex& Vertex)
```

Лямбда AST · строки 711–711

```
711 Захват лямбды — [&InputName]
711 Возвращает Vertex.Name == InputName
```

<a id="sym-680413"></a>

## UMetaSoundBuilderBase::FindNodeInputs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 736 · function

```
TArray<FMetaSoundBuilderNodeInputHandle> UMetaSoundBuilderBase::FindNodeInputs(const FMetaSoundNodeHandle & NodeHandle,EMetaSoundBuilderResult & OutResult)
```

Возвращает результат FindNodeInputsByDataType с аргументами NodeHandle, OutResult, { }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 736–739

```
738 Возвращает FindNodeInputsByDataType(NodeHandle, OutResult, { })
```

<a id="sym-680414"></a>

## UMetaSoundBuilderBase::FindNodeInputsByDataType

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 741 · function

```
TArray<FMetaSoundBuilderNodeInputHandle> UMetaSoundBuilderBase::FindNodeInputsByDataType(const FMetaSoundNodeHandle & NodeHandle,EMetaSoundBuilderResult & OutResult,FName DataType)
```

AST · строки 741–760

```
743 Объявляет — TArray<FMetaSoundBuilderNodeInputHandle> FoundVertices;
744 Если (Builder.ContainsNode(NodeHandle.NodeID))
746   Объявляет — TArray<const FMetasoundFrontendVertex*> Vertices = Builder.FindNodeInputs(NodeHandle.NodeID, DataType);
747   Вызывает Algo::Transform(Vertices, FoundVertices, [&NodeHandle](const FMetasoundFrontendVertex* Vertex) { return FMetaSoundBuilderNodeInputHandle(NodeHandle.NodeID, Vertex->VertexID); })
751   Записывает в OutResult значение EMetaSoundBuilderResult::Succeeded
753 Иначе
755   Вызывает UE_LOGF(LogMetaSound, Display, "Failed to find node inputs by data type with builder '%ls'. Node of with ID '%ls' not found", *GetName(), *NodeHandle.NodeID.ToString())
756   Записывает в OutResult значение EMetaSoundBuilderResult::Failed
759 Возвращает FoundVertices
```

<a id="sym-680415"></a>

## UMetaSoundBuilderBase::FindNodeInputsByDataType::__anon18edde4a0402

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 748 · function

```
UMetaSoundBuilderBase::FindNodeInputsByDataType::__anon18edde4a0402(const FMetasoundFrontendVertex* Vertex)
```

Лямбда AST · строки 748–750

```
747 Захват лямбды — [&NodeHandle]
749 Возвращает FMetaSoundBuilderNodeInputHandle(NodeHandle.NodeID, Vertex->VertexID)
```

<a id="sym-680416"></a>

## UMetaSoundBuilderBase::FindNodeOutputByName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 762 · function

```
FMetaSoundBuilderNodeOutputHandle UMetaSoundBuilderBase::FindNodeOutputByName(const FMetaSoundNodeHandle & NodeHandle,FName OutputName,EMetaSoundBuilderResult & OutResult)
```

AST · строки 762–790

```
764 Если (const FMetasoundFrontendNode* Node = Builder.FindNode(NodeHandle.NodeID))
766   Объявляет — const TArray<FMetasoundFrontendVertex>& OutputVertices = Node->Interface.Outputs;
768   Объявляет — auto FindByNamePredicate = [&OutputName](const FMetasoundFrontendVertex& Vertex) { return Vertex.Name == OutputName; };
769   Если (const FMetasoundFrontendVertex* Output = OutputVertices.FindByPredicate(FindByNamePredicate))
771     Записывает в OutResult значение EMetaSoundBuilderResult::Succeeded
772     Возвращает FMetaSoundBuilderNodeOutputHandle(Node->GetID(), Output->VertexID)
775   Объявляет — FString NodeClassName = TEXT("N/A");
776   Если (const FMetasoundFrontendClass* Class = Builder.FindDependency(Node->ClassID))
778     Записывает в NodeClassName значение Class->Metadata.GetClassName().ToString()
781   Вызывает UE_LOGF(LogMetaSound, Display, "Builder '%ls' failed to find node output '%ls': Node class '%ls' contains no such output", *GetName(), *OutputName.ToString(), *NodeClassName)
783 Иначе
785   Вызывает UE_LOGF(LogMetaSound, Display, "Builder '%ls' failed to find node output '%ls': Node with ID '%ls' not found", *GetName(), *OutputName.ToString(), *NodeHandle.NodeID.ToString())
788 Записывает в OutResult значение EMetaSoundBuilderResult::Failed
789 Возвращает { }
```

<a id="sym-680417"></a>

## UMetaSoundBuilderBase::FindNodeOutputByName::__anon18edde4a0502

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 768 · function

```
UMetaSoundBuilderBase::FindNodeOutputByName::__anon18edde4a0502(const FMetasoundFrontendVertex& Vertex)
```

Лямбда AST · строки 768–768

```
768 Захват лямбды — [&OutputName]
768 Возвращает Vertex.Name == OutputName
```

<a id="sym-680418"></a>

## UMetaSoundBuilderBase::FindNodeOutputs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 792 · function

```
TArray<FMetaSoundBuilderNodeOutputHandle> UMetaSoundBuilderBase::FindNodeOutputs(const FMetaSoundNodeHandle & NodeHandle,EMetaSoundBuilderResult & OutResult)
```

Возвращает результат FindNodeOutputsByDataType с аргументами NodeHandle, OutResult, { }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 792–795

```
794 Возвращает FindNodeOutputsByDataType(NodeHandle, OutResult, { })
```

<a id="sym-680419"></a>

## UMetaSoundBuilderBase::FindNodeOutputsByDataType

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 797 · function

```
TArray<FMetaSoundBuilderNodeOutputHandle> UMetaSoundBuilderBase::FindNodeOutputsByDataType(const FMetaSoundNodeHandle & NodeHandle,EMetaSoundBuilderResult & OutResult,FName DataType)
```

AST · строки 797–816

```
799 Объявляет — TArray<FMetaSoundBuilderNodeOutputHandle> FoundVertices;
800 Если (Builder.ContainsNode(NodeHandle.NodeID))
802   Объявляет — TArray<const FMetasoundFrontendVertex*> Vertices = Builder.FindNodeOutputs(NodeHandle.NodeID, DataType);
803   Вызывает Algo::Transform(Vertices, FoundVertices, [&NodeHandle](const FMetasoundFrontendVertex* Vertex) { return FMetaSoundBuilderNodeOutputHandle(NodeHandle.NodeID, Vertex->VertexID); })
807   Записывает в OutResult значение EMetaSoundBuilderResult::Succeeded
809 Иначе
811   Вызывает UE_LOGF(LogMetaSound, Display, "Failed to find node outputs by data type with builder '%ls'. Node of with ID '%ls' not found", *GetName(), *NodeHandle.NodeID.ToString())
812   Записывает в OutResult значение EMetaSoundBuilderResult::Failed
815 Возвращает FoundVertices
```

<a id="sym-680420"></a>

## UMetaSoundBuilderBase::FindNodeOutputsByDataType::__anon18edde4a0602

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 804 · function

```
UMetaSoundBuilderBase::FindNodeOutputsByDataType::__anon18edde4a0602(const FMetasoundFrontendVertex* Vertex)
```

Лямбда AST · строки 804–806

```
803 Захват лямбды — [&NodeHandle]
805 Возвращает FMetaSoundBuilderNodeOutputHandle(NodeHandle.NodeID, Vertex->VertexID)
```

<a id="sym-680421"></a>

## UMetaSoundBuilderBase::FindGraphComment

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 819 · function

```
const FMetaSoundFrontendGraphComment * UMetaSoundBuilderBase::FindGraphComment(const FGuid & InCommentID) const
```

Возвращает результат Builder.FindGraphComment с аргументами InCommentID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 819–822

```
821 Возвращает Builder.FindGraphComment(InCommentID)
```

<a id="sym-680422"></a>

## UMetaSoundBuilderBase::FindGraphComment

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 824 · function

```
FMetaSoundFrontendGraphComment * UMetaSoundBuilderBase::FindGraphComment(const FGuid & InCommentID)
```

Возвращает результат Builder.FindGraphComment с аргументами InCommentID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 824–827

```
826 Возвращает Builder.FindGraphComment(InCommentID)
```

<a id="sym-680423"></a>

## UMetaSoundBuilderBase::FindOrAddGraphComment

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 829 · function

```
FMetaSoundFrontendGraphComment & UMetaSoundBuilderBase::FindOrAddGraphComment(const FGuid & InCommentID)
```

Возвращает результат Builder.FindOrAddGraphComment с аргументами InCommentID. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 829–832

```
831 Возвращает Builder.FindOrAddGraphComment(InCommentID)
```

<a id="sym-680424"></a>

## UMetaSoundBuilderBase::FindInterfaceInputNodes

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 835 · function

```
TArray<FMetaSoundNodeHandle> UMetaSoundBuilderBase::FindInterfaceInputNodes(FName InterfaceName,EMetaSoundBuilderResult & OutResult)
```

AST · строки 835–856

```
837 Объявляет — TArray<FMetaSoundNodeHandle> NodeHandles;
839 Объявляет — TArray<const FMetasoundFrontendNode*> Nodes;
840 Если (Builder.FindInterfaceInputNodes(InterfaceName, Nodes))
842   Вызывает Algo::Transform(Nodes, NodeHandles, [this](const FMetasoundFrontendNode* Node) { check(Node); return FMetaSoundNodeHandle { Node->GetID() }; })
847   Записывает в OutResult значение EMetaSoundBuilderResult::Succeeded
849 Иначе
851   Вызывает UE_LOGF(LogMetaSound, Display, "'%ls' interface not found on builder '%ls'. No input nodes returned", *InterfaceName.ToString(), *GetName())
852   Записывает в OutResult значение EMetaSoundBuilderResult::Failed
855 Возвращает NodeHandles
```

<a id="sym-680425"></a>

## UMetaSoundBuilderBase::FindInterfaceInputNodes::__anon18edde4a0702

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 843 · function

```
UMetaSoundBuilderBase::FindInterfaceInputNodes::__anon18edde4a0702(const FMetasoundFrontendNode* Node)
```

Лямбда AST · строки 843–846

```
842 Захват лямбды — [this]
844 Вызывает check(Node)
845 Возвращает FMetaSoundNodeHandle { Node->GetID() }
```

<a id="sym-680426"></a>

## UMetaSoundBuilderBase::FindInterfaceOutputNodes

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 858 · function

```
TArray<FMetaSoundNodeHandle> UMetaSoundBuilderBase::FindInterfaceOutputNodes(FName InterfaceName,EMetaSoundBuilderResult & OutResult)
```

AST · строки 858–878

```
860 Объявляет — TArray<FMetaSoundNodeHandle> NodeHandles;
862 Объявляет — TArray<const FMetasoundFrontendNode*> Nodes;
863 Если (Builder.FindInterfaceOutputNodes(InterfaceName, Nodes))
865   Вызывает Algo::Transform(Nodes, NodeHandles, [this](const FMetasoundFrontendNode* Node) { check(Node); return FMetaSoundNodeHandle { Node->GetID() }; })
870   Записывает в OutResult значение EMetaSoundBuilderResult::Succeeded
872 Иначе
874   Записывает в OutResult значение EMetaSoundBuilderResult::Failed
877 Возвращает NodeHandles
```

<a id="sym-680427"></a>

## UMetaSoundBuilderBase::FindInterfaceOutputNodes::__anon18edde4a0802

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 866 · function

```
UMetaSoundBuilderBase::FindInterfaceOutputNodes::__anon18edde4a0802(const FMetasoundFrontendNode* Node)
```

Лямбда AST · строки 866–869

```
865 Захват лямбды — [this]
867 Вызывает check(Node)
868 Возвращает FMetaSoundNodeHandle { Node->GetID() }
```

<a id="sym-680428"></a>

## UMetaSoundBuilderBase::FindGraphInputNode

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 880 · function

```
FMetaSoundNodeHandle UMetaSoundBuilderBase::FindGraphInputNode(FName InputName,EMetaSoundBuilderResult & OutResult)
```

AST · строки 880–885

```
882 Объявляет — FMetaSoundBuilderNodeOutputHandle NodeOutputHandle;
883 Объявляет — FName DataTypeName;
884 Возвращает FindGraphInputNode(InputName, DataTypeName, NodeOutputHandle, OutResult)
```

<a id="sym-680429"></a>

## UMetaSoundBuilderBase::FindGraphInputNode

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 887 · function

```
FMetaSoundNodeHandle UMetaSoundBuilderBase::FindGraphInputNode(FName InputName,FName & DataTypeName,FMetaSoundBuilderNodeOutputHandle & NodeOutputHandle,EMetaSoundBuilderResult & OutResult)
```

AST с фрагментами · строки 887–908

```
889 Объявляет — const FMetasoundFrontendNode* GraphInputNode = Builder.FindGraphInputNode(InputName);
890 Объявляет — const FMetasoundFrontendClassInput* ClassInput = Builder.FindGraphInput(InputName);
892 Если (GraphInputNode && ClassInput)
894   Записывает в OutResult значение EMetaSoundBuilderResult::Succeeded
895   Записывает в DataTypeName значение ClassInput->TypeName
897   Вызывает check(!GraphInputNode->Interface.Outputs.IsEmpty())
898   Объявляет — const FMetasoundFrontendVertex& OutputVertex = GraphInputNode->Interface.Outputs[0];
899   Объявляет — const FGuid NodeID = GraphInputNode->GetID();
900   Записывает в NodeOutputHandle.NodeID значение NodeID
901   Записывает в NodeOutputHandle.VertexID значение OutputVertex.VertexID
902   Возвращает FMetaSoundNodeHandle { NodeID }
905 Вызывает UE_LOGF(LogMetaSound, Display, "Failed to find graph input by name '%ls' with builder '%ls'", *InputName.ToString(), *GetName())
906 Записывает в OutResult значение EMetaSoundBuilderResult::Failed
907 Возвращает { }
```

<a id="sym-680430"></a>

## UMetaSoundBuilderBase::FindGraphOutputNode

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 910 · function

```
FMetaSoundNodeHandle UMetaSoundBuilderBase::FindGraphOutputNode(FName OutputName,FName & DataTypeName,FMetaSoundBuilderNodeInputHandle & NodeInputHandle,EMetaSoundBuilderResult & OutResult)
```

AST с фрагментами · строки 910–931

```
912 Объявляет — const FMetasoundFrontendNode* GraphOutputNode = Builder.FindGraphOutputNode(OutputName);
913 Объявляет — const FMetasoundFrontendClassOutput* ClassOutput = Builder.FindGraphOutput(OutputName);
914 Если (GraphOutputNode && ClassOutput)
916   Записывает в OutResult значение EMetaSoundBuilderResult::Succeeded
917   Записывает в DataTypeName значение ClassOutput->TypeName
919   Вызывает check(!GraphOutputNode->Interface.Inputs.IsEmpty())
920   Объявляет — const FMetasoundFrontendVertex& InputVertex = GraphOutputNode->Interface.Inputs[0];
921   Объявляет — const FGuid NodeID = GraphOutputNode->GetID();
922   Записывает в NodeInputHandle.NodeID значение NodeID
923   Записывает в NodeInputHandle.VertexID значение InputVertex.VertexID
925   Возвращает FMetaSoundNodeHandle{ NodeID }
928 Вызывает UE_LOGF(LogMetaSound, Display, "Failed to find graph output by name '%ls' with builder '%ls'", *OutputName.ToString(), *GetName())
929 Записывает в OutResult значение EMetaSoundBuilderResult::Failed
930 Возвращает { }
```

<a id="sym-680431"></a>

## UMetaSoundBuilderBase::FindGraphOutputNode

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 933 · function

```
FMetaSoundNodeHandle UMetaSoundBuilderBase::FindGraphOutputNode(FName OutputName,EMetaSoundBuilderResult & OutResult)
```

AST · строки 933–938

```
935 Объявляет — FMetaSoundBuilderNodeInputHandle NodeInputHandle;
936 Объявляет — FName DataTypeName;
937 Возвращает FindGraphOutputNode(OutputName, DataTypeName, NodeInputHandle, OutResult)
```

<a id="sym-680432"></a>

## UMetaSoundBuilderBase::FindMemberMetadata

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 941 · function

```
UMetaSoundFrontendMemberMetadata * UMetaSoundBuilderBase::FindMemberMetadata(const FGuid & InMemberID)
```

Возвращает результат Builder.FindMemberMetadata с аргументами InMemberID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 941–944

```
943 Возвращает Builder.FindMemberMetadata(InMemberID)
```

<a id="sym-680433"></a>

## UMetaSoundBuilderBase::GetBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 947 · function

```
FMetaSoundFrontendDocumentBuilder & UMetaSoundBuilderBase::GetBuilder()
```

Границы Ctags · строки 947–950

```
949 Возвращает Builder
```

<a id="sym-680434"></a>

## UMetaSoundBuilderBase::GetBuilderDelegates

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 952 · function

```
Metasound::Frontend::FDocumentModifyDelegates & UMetaSoundBuilderBase::GetBuilderDelegates()
```

Возвращает результат Builder.GetDocumentDelegates без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 952–955

```
954 Возвращает Builder.GetDocumentDelegates()
```

<a id="sym-680435"></a>

## UMetaSoundBuilderBase::GetConstBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 957 · function

```
const FMetaSoundFrontendDocumentBuilder & UMetaSoundBuilderBase::GetConstBuilder() const
```

Границы Ctags · строки 957–960

```
959 Возвращает Builder
```

<a id="sym-680436"></a>

## UMetaSoundBuilderBase::GetGraphInputDefault

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 962 · function

```
FMetasoundFrontendLiteral UMetaSoundBuilderBase::GetGraphInputDefault(FName InputName,EMetaSoundBuilderResult & OutResult,FName PageName) const
```

AST · строки 962–972

```
964 Объявляет — const FGuid* PageID = UMetaSoundSettings::GetPageID(PageName);
965 Если (const FMetasoundFrontendLiteral* Default = Builder.GetGraphInputDefault(InputName, PageID))
967   Записывает в OutResult значение EMetaSoundBuilderResult::Succeeded
968   Возвращает *Default
970 Записывает в OutResult значение EMetaSoundBuilderResult::Failed
971 Возвращает { }
```

<a id="sym-680437"></a>

## UMetaSoundBuilderBase::GetGraphVariableDefault

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 974 · function

```
FMetasoundFrontendLiteral UMetaSoundBuilderBase::GetGraphVariableDefault(FName VariableName,EMetaSoundBuilderResult & OutResult) const
```

AST · строки 974–984

```
976 Если (const FMetasoundFrontendLiteral* Default = Builder.GetGraphVariableDefault(VariableName))
978   Записывает в OutResult значение EMetaSoundBuilderResult::Succeeded
979   Возвращает *Default
982 Записывает в OutResult значение EMetaSoundBuilderResult::Failed
983 Возвращает { }
```

<a id="sym-680438"></a>

## UMetaSoundBuilderBase::GetGraphInputNames

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 986 · function

```
TArray<FName> UMetaSoundBuilderBase::GetGraphInputNames(EMetaSoundBuilderResult & OutResult) const
```

AST · строки 986–997

```
988 Объявляет — TArray<FName> GraphInputNames;
989 Объявляет — const FMetasoundFrontendGraphClass& RootGraph = Builder.GetConstDocumentChecked().RootGraph;
990 Перебор — for (const FMetasoundFrontendClassInput& Input : RootGraph.GetDefaultInterface().Inputs)
992   Вызывает GraphInputNames.Emplace(Input.Name)
995 Записывает в OutResult значение EMetaSoundBuilderResult::Succeeded
996 Возвращает GraphInputNames
```

<a id="sym-680439"></a>

## UMetaSoundBuilderBase::GetGraphOutputNames

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 999 · function

```
TArray<FName> UMetaSoundBuilderBase::GetGraphOutputNames(EMetaSoundBuilderResult & OutResult) const
```

AST · строки 999–1010

```
1001 Объявляет — TArray<FName> GraphOutputNames;
1002 Объявляет — const FMetasoundFrontendGraphClass& RootGraph = Builder.GetConstDocumentChecked().RootGraph;
1003 Перебор — for (const FMetasoundFrontendClassOutput& Output : RootGraph.GetDefaultInterface().Outputs)
1005   Вызывает GraphOutputNames.Emplace(Output.Name)
1008 Записывает в OutResult значение EMetaSoundBuilderResult::Succeeded
1009 Возвращает GraphOutputNames
```

<a id="sym-680440"></a>

## UMetaSoundBuilderBase::GetLastTransactionRegistered

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1012 · function

```
int32 UMetaSoundBuilderBase::GetLastTransactionRegistered() const
```

AST · строки 1012–1015

```
1014 Возвращает LastTransactionRegistered
```

<a id="sym-680441"></a>

## UMetaSoundBuilderBase::GetReferencedPresetAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1017 · function

```
UObject * UMetaSoundBuilderBase::GetReferencedPresetAsset() const
```

AST · строки 1017–1028

```
1019 Объявляет — using namespace Metasound::Frontend;
1020 Объявляет — const FPresetTemplate* PresetTemplate = GetConstBuilder() .GetConstTemplateAs<FPresetTemplate>();
1022 Если (PresetTemplate)
1024   Возвращает PresetTemplate->Parent.GetObject()
1027 Возвращает nullptr
```

<a id="sym-680442"></a>

## UMetaSoundBuilderBase::Initialize

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1030 · function

```
void UMetaSoundBuilderBase::Initialize()
```

AST · строки 1030–1040

```
1032 Объявляет — using namespace Metasound::Frontend;
1034 Объявляет — const EObjectFlags NewObjectFlags = RF_Public | RF_Transient;
1035 Объявляет — TScriptInterface<IMetaSoundDocumentInterface> DocObject = NewObject<UObject>(GetTransientPackage(), &GetBaseMetaSoundUClass(), { }, NewObjectFlags);
1036 Объявляет — TSharedRef<FDocumentModifyDelegates> DocumentDelegates = MakeShared<FDocumentModifyDelegates>(DocObject->GetConstDocument());
1037 Записывает в Builder значение FMetaSoundFrontendDocumentBuilder(DocObject, DocumentDelegates)
1038 Вызывает Builder.InitDocument()
1039 Вызывает InitDelegates(*DocumentDelegates)
```

<a id="sym-680443"></a>

## UMetaSoundBuilderBase::Initialize

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1042 · function

```
void UMetaSoundBuilderBase::Initialize(TScriptInterface<IMetaSoundDocumentInterface> & DocInterface)
```

AST · строки 1042–1056

```
1044 Объявляет — using namespace Metasound::Frontend;
1046 Объявляет — TSharedRef<FDocumentModifyDelegates> DocumentDelegates = MakeShared<FDocumentModifyDelegates>(DocInterface->GetConstDocument());
1047 Записывает в Builder значение FMetaSoundFrontendDocumentBuilder(DocInterface, DocumentDelegates)
1048 Объявляет — const FMetasoundFrontendDocument& Document = DocInterface->GetConstDocument();
1049 Объявляет — const FMetasoundFrontendClassName& DocClassName = Document.RootGraph.Metadata.GetClassName();
1050 Если (!DocClassName.IsValid())
1052   Вызывает Builder.InitDocument()
1055 Вызывает InitDelegates(*DocumentDelegates)
```

<a id="sym-680444"></a>

## UMetaSoundBuilderBase::InitNodeLocations

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1058 · function

```
void UMetaSoundBuilderBase::InitNodeLocations()
```

Передаёт управление Builder.InitNodeLocations без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1058–1061

```
1060 Вызывает Builder.InitNodeLocations()
```

<a id="sym-680445"></a>

## UMetaSoundBuilderBase::InjectInputTemplateNodes

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1064 · function

```
void UMetaSoundBuilderBase::InjectInputTemplateNodes(bool bForceNodeCreation,EMetaSoundBuilderResult & OutResult)
```

AST · строки 1064–1069

```
1066 Объявляет — using namespace Metasound::Frontend;
1067 Объявляет — const bool bTemplateNodesInjected = FInputNodeTemplate::GetChecked().Inject(Builder, bForceNodeCreation);
1068 Записывает в OutResult значение bTemplateNodesInjected ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
```

<a id="sym-680446"></a>

## UMetaSoundBuilderBase::InterfaceIsDeclared

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1072 · function

```
bool UMetaSoundBuilderBase::InterfaceIsDeclared(FName InterfaceName) const
```

Возвращает результат Builder.IsInterfaceDeclared с аргументами InterfaceName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1072–1075

```
1074 Возвращает Builder.IsInterfaceDeclared(InterfaceName)
```

<a id="sym-680447"></a>

## UMetaSoundBuilderBase::IsPreset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1077 · function

```
bool UMetaSoundBuilderBase::IsPreset() const
```

AST · строки 1077–1080

```
1079 Возвращает Builder.IsDocumentConfiguredBy<FMetaSoundFrontendPresetTemplate>()
```

<a id="sym-680448"></a>

## UMetaSoundBuilderBase::NodesAreConnected

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1082 · function

```
bool UMetaSoundBuilderBase::NodesAreConnected(const FMetaSoundBuilderNodeOutputHandle & OutputHandle,const FMetaSoundBuilderNodeInputHandle & InputHandle) const
```

AST · строки 1082–1086

```
1084 Объявляет — const FMetasoundFrontendEdge Edge = { OutputHandle.NodeID, OutputHandle.VertexID, InputHandle.NodeID, InputHandle.VertexID };
1085 Возвращает Builder.ContainsEdge(Edge)
```

<a id="sym-680449"></a>

## UMetaSoundBuilderBase::NodeInputIsConnected

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1088 · function

```
bool UMetaSoundBuilderBase::NodeInputIsConnected(const FMetaSoundBuilderNodeInputHandle & InputHandle) const
```

Возвращает результат Builder.IsNodeInputConnected с аргументами InputHandle.NodeID, InputHandle.VertexID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1088–1091

```
1090 Возвращает Builder.IsNodeInputConnected(InputHandle.NodeID, InputHandle.VertexID)
```

<a id="sym-680450"></a>

## UMetaSoundBuilderBase::NodeOutputIsConnected

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1093 · function

```
bool UMetaSoundBuilderBase::NodeOutputIsConnected(const FMetaSoundBuilderNodeOutputHandle & OutputHandle) const
```

Возвращает результат Builder.IsNodeOutputConnected с аргументами OutputHandle.NodeID, OutputHandle.VertexID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1093–1096

```
1095 Возвращает Builder.IsNodeOutputConnected(OutputHandle.NodeID, OutputHandle.VertexID)
```

<a id="sym-680451"></a>

## UMetaSoundBuilderBase::InitDelegates

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1098 · function

```
void UMetaSoundBuilderBase::InitDelegates(Metasound::Frontend::FDocumentModifyDelegates & OutDocumentDelegates)
```

AST · строки 1098–1103

```
1100 Вызывает BuilderReloadDelegate.Broadcast(OutDocumentDelegates)
1101 Вызывает OutDocumentDelegates.OnDependencyAdded.AddUObject(this, &UMetaSoundBuilderBase::OnDependencyAdded)
1102 Вызывает OutDocumentDelegates.OnRemoveSwappingDependency.AddUObject(this, &UMetaSoundBuilderBase::OnRemoveSwappingDependency)
```

<a id="sym-680452"></a>

## UMetaSoundBuilderBase::OnDependencyAdded

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1105 · function

```
void UMetaSoundBuilderBase::OnDependencyAdded(int32 Index)
```

AST · строки 1105–1119

```
1107 Объявляет — using namespace Metasound;
1108 Объявляет — using namespace Metasound::Frontend;
1110 Объявляет — const FMetasoundFrontendClass& NewDependency = Builder.GetConstDocumentChecked().Dependencies[Index];
1111 Если (NewDependency.Metadata.GetType() == EMetasoundFrontendClassType::External)
1113   Объявляет — const FMetaSoundAssetKey AssetKey(NewDependency.Metadata);
1114   Если (TScriptInterface<IMetaSoundDocumentInterface> DocInterface = IMetaSoundAssetManager::GetChecked().FindAssetAsDocumentInterface(AssetKey))
1116     Вызывает OnAssetReferenceAdded(DocInterface)
```

<a id="sym-680453"></a>

## UMetaSoundBuilderBase::OnRemoveSwappingDependency

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1121 · function

```
void UMetaSoundBuilderBase::OnRemoveSwappingDependency(int32 Index,int32 LastIndex)
```

AST · строки 1121–1135

```
1123 Объявляет — using namespace Metasound;
1124 Объявляет — using namespace Metasound::Frontend;
1126 Объявляет — const FMetasoundFrontendClass& NewDependency = Builder.GetConstDocumentChecked().Dependencies[Index];
1127 Если (NewDependency.Metadata.GetType() == EMetasoundFrontendClassType::External)
1129   Объявляет — const FMetaSoundAssetKey AssetKey(NewDependency.Metadata);
1130   Если (TScriptInterface<IMetaSoundDocumentInterface> DocInterface = IMetaSoundAssetManager::GetChecked().FindAssetAsDocumentInterface(AssetKey))
1132     Вызывает OnRemovingAssetReference(DocInterface)
```

<a id="sym-680454"></a>

## UMetaSoundBuilderBase::RegisterGraphIfOutstandingTransactions

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1137 · function

```
void UMetaSoundBuilderBase::RegisterGraphIfOutstandingTransactions(UObject & InMetaSound)
```

AST · строки 1137–1171

```
1139 Объявляет — using namespace Metasound;
1140 Объявляет — using namespace Metasound::Engine;
1141 Объявляет — using namespace Metasound::Frontend;
1143 Объявляет — IMetaSoundAssetManager& AssetManager = IMetaSoundAssetManager::GetChecked();
1144 Объявляет — FMetasoundAssetBase* MetaSoundAsset = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(&InMetaSound);
1145 Вызывает check(MetaSoundAsset)
1147 Объявляет — FMetaSoundAssetRegistrationOptions Options;
1148 Записывает в Options.bForceReregister значение false
1149 Записывает в Options.bRegisterDependencies значение false
1150 Записывает в Options.PageOrder значение UMetaSoundSettings::GetPageOrder()
1152 Объявляет — TArray<FMetasoundAssetBase*> References = MetaSoundAsset->GetReferencedAssets();
1153 Перебор — for (FMetasoundAssetBase* Reference : References)
1155   Объявляет — UObject* RefMetaSound = Reference->GetOwningAsset();
1156   Вызывает check(RefMetaSound)
1157   Вызывает AssetManager.AddOrUpdateFromObject(*RefMetaSound)
1158   Вызывает RegisterGraphIfOutstandingTransactions(*RefMetaSound)
1161 Если (UMetaSoundBuilderBase* Builder = FDocumentBuilderRegistry::GetChecked().FindBuilderObject(&InMetaSound))
1163   Объявляет — const int32 TransactionCount = Builder->GetConstBuilder().GetTransactionCount();
1166   Записывает в Options.bForceReregister значение Builder->LastTransactionRegistered != TransactionCount
1167   Записывает в Builder->LastTransactionRegistered значение TransactionCount
1170 Вызывает MetaSoundAsset->UpdateAndRegisterForExecution(Options)
```

<a id="sym-680455"></a>

## UMetaSoundBuilderBase::Reload

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1173 · function

```
void UMetaSoundBuilderBase::Reload(TScriptInterface<IMetaSoundDocumentInterface> NewMetaSound,bool bPrimeCache)
```

AST · строки 1173–1180

```
1175 Объявляет — using namespace Metasound::Frontend;
1177 Объявляет — TSharedRef<FDocumentModifyDelegates> DocumentDelegates = MakeShared<FDocumentModifyDelegates>(GetConstBuilder().GetConstDocumentChecked());
1178 Вызывает InitDelegates(*DocumentDelegates)
1179 Вызывает Builder.Reload(DocumentDelegates, bPrimeCache)
```

<a id="sym-680456"></a>

## UMetaSoundBuilderBase::ReloadCache

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1182 · function

```
void UMetaSoundBuilderBase::ReloadCache(bool bPrimeCache)
```

Передаёт управление Reload с аргументами { }, bPrimeCache. Сам вызов записан как отдельная инструкция.

AST · строки 1182–1185

```
1184 Вызывает Reload({ }, bPrimeCache)
```

<a id="sym-680457"></a>

## UMetaSoundBuilderBase::ResetGraphInputDefaults

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1187 · function

```
void UMetaSoundBuilderBase::ResetGraphInputDefaults(FName Name,EMetaSoundBuilderResult & OutResult)
```

AST · строки 1187–1191

```
1189 Объявляет — const bool bReset = Builder.ResetGraphInputDefault(Name);
1190 Записывает в OutResult значение bReset ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
```

<a id="sym-680458"></a>

## UMetaSoundBuilderBase::ResetGraphPages

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1194 · function

```
void UMetaSoundBuilderBase::ResetGraphPages(bool bClearDefaultGraph)
```

AST · строки 1194–1198

```
1196 Вызывает Builder.ResetGraphPages(bClearDefaultGraph)
1197 Вызывает Builder.RemoveUnusedDependencies()
```

<a id="sym-680459"></a>

## UMetaSoundBuilderBase::RemoveGraphComment

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1202 · function

```
bool UMetaSoundBuilderBase::RemoveGraphComment(const FGuid & InCommentID)
```

Возвращает результат Builder.RemoveGraphComment с аргументами InCommentID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1202–1205

```
1204 Возвращает Builder.RemoveGraphComment(InCommentID)
```

<a id="sym-680460"></a>

## UMetaSoundBuilderBase::RemoveGraphInput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1208 · function

```
void UMetaSoundBuilderBase::RemoveGraphInput(FName Name,EMetaSoundBuilderResult & OutResult)
```

AST · строки 1208–1212

```
1210 Объявляет — const bool bRemoved = Builder.RemoveGraphInput(Name);
1211 Записывает в OutResult значение bRemoved ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
```

<a id="sym-680461"></a>

## UMetaSoundBuilderBase::RemoveGraphInputDefault

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1214 · function

```
void UMetaSoundBuilderBase::RemoveGraphInputDefault(FName Name,EMetaSoundBuilderResult & OutResult,FName PageName)
```

AST · строки 1214–1219

```
1216 Объявляет — const FGuid* PageID = UMetaSoundSettings::GetPageID(PageName);
1217 Объявляет — const bool bRemoved = Builder.RemoveGraphInputDefault(Name, PageID ? *PageID : Builder.GetBuildPageID());
1218 Записывает в OutResult значение bRemoved ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
```

<a id="sym-680462"></a>

## UMetaSoundBuilderBase::RemoveGraphOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1221 · function

```
void UMetaSoundBuilderBase::RemoveGraphOutput(FName Name,EMetaSoundBuilderResult & OutResult)
```

AST · строки 1221–1225

```
1223 Объявляет — const bool bRemoved = Builder.RemoveGraphOutput(Name);
1224 Записывает в OutResult значение bRemoved ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
```

<a id="sym-680463"></a>

## UMetaSoundBuilderBase::RemoveGraphPage

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1228 · function

```
void UMetaSoundBuilderBase::RemoveGraphPage(FName Name,EMetaSoundBuilderResult & OutResult)
```

AST · строки 1228–1241

```
1230 Объявляет — const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>();
1231 Вызывает check(Settings)
1233 Если (const FMetaSoundPageSettings* PageSettings = Settings->FindPageSettings(Name))
1235   Вызывает Builder.RemoveGraphPage(PageSettings->UniqueId)
1236   Записывает в OutResult значение EMetaSoundBuilderResult::Succeeded
1237   Завершает вызов без значения
1240 Записывает в OutResult значение EMetaSoundBuilderResult::Failed
```

<a id="sym-680464"></a>

## UMetaSoundBuilderBase::RemoveGraphVariable

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1244 · function

```
void UMetaSoundBuilderBase::RemoveGraphVariable(FName Name,EMetaSoundBuilderResult & OutResult)
```

AST · строки 1244–1258

```
1246 Объявляет — using namespace Metasound;
1248 Если (const FMetasoundFrontendVariable* Variable = Builder.FindGraphVariable(Name))
1250   Объявляет — const bool bVariableRemoved = Builder.RemoveGraphVariable(Name);
1251   Записывает в OutResult значение bVariableRemoved ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
1253 Иначе
1255   Вызывает UE_LOGF(LogMetaSound, Warning, "RemoveGraphVariable Failed: Variable not found with name '%ls'", *Name.ToString())
1256   Записывает в OutResult значение EMetaSoundBuilderResult::Failed
```

<a id="sym-680465"></a>

## UMetaSoundBuilderBase::RemoveInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1260 · function

```
void UMetaSoundBuilderBase::RemoveInterface(FName InterfaceName,EMetaSoundBuilderResult & OutResult)
```

AST · строки 1260–1264

```
1262 Объявляет — const bool bInterfaceRemoved = Builder.RemoveInterface(InterfaceName);
1263 Записывает в OutResult значение bInterfaceRemoved ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
```

<a id="sym-680466"></a>

## UMetaSoundBuilderBase::RemoveNode

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1266 · function

```
void UMetaSoundBuilderBase::RemoveNode(const FMetaSoundNodeHandle & NodeHandle,EMetaSoundBuilderResult & OutResult,bool bRemoveUnusedDependencies)
```

AST · строки 1266–1295

```
1268 Объявляет — bool bRemoved = false;
1269 Если (const FMetasoundFrontendNode* Node = Builder.FindNode(NodeHandle.NodeID))
1271   Если (const FMetasoundFrontendClass* Class = Builder.FindDependency(Node->ClassID))
1273     Объявляет — const EMetasoundFrontendClassType ClassType = Class->Metadata.GetType();
1275     Если (ClassType == EMetasoundFrontendClassType::Input)
1277       Записывает в bRemoved значение Builder.RemoveGraphInput(Node->Name)
1279     Иначе
1279       Если (ClassType == EMetasoundFrontendClassType::Output)
1281         Записывает в bRemoved значение Builder.RemoveGraphOutput(Node->Name)
1283       Иначе
1285         Записывает в bRemoved значение Builder.RemoveNode(NodeHandle.NodeID)
1290 Если (bRemoved && bRemoveUnusedDependencies)
1292   Вызывает Builder.RemoveUnusedDependencies()
1294 Записывает в OutResult значение bRemoved ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
```

<a id="sym-680467"></a>

## UMetaSoundBuilderBase::RemoveNodeInputDefault

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1297 · function

```
void UMetaSoundBuilderBase::RemoveNodeInputDefault(const FMetaSoundBuilderNodeInputHandle & InputHandle,EMetaSoundBuilderResult & OutResult)
```

AST · строки 1297–1301

```
1299 Объявляет — const bool bInputDefaultRemoved = Builder.RemoveNodeInputDefault(InputHandle.NodeID, InputHandle.VertexID);
1300 Записывает в OutResult значение bInputDefaultRemoved ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
```

<a id="sym-680468"></a>

## UMetaSoundBuilderBase::RemoveTransactionListener

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1303 · function

```
void UMetaSoundBuilderBase::RemoveTransactionListener(FDelegateHandle BuilderListenerDelegateHandle)
```

Передаёт управление BuilderReloadDelegate.Remove с аргументами BuilderListenerDelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 1303–1306

```
1305 Вызывает BuilderReloadDelegate.Remove(BuilderListenerDelegateHandle)
```

<a id="sym-680469"></a>

## UMetaSoundBuilderBase::RemoveUnusedDependencies

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1308 · function

```
void UMetaSoundBuilderBase::RemoveUnusedDependencies()
```

Передаёт управление Builder.RemoveUnusedDependencies без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1308–1311

```
1310 Вызывает Builder.RemoveUnusedDependencies()
```

<a id="sym-680470"></a>

## UMetaSoundBuilderBase::RenameRootGraphClass

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1313 · function

```
void UMetaSoundBuilderBase::RenameRootGraphClass(const FMetasoundFrontendClassName & InName)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1313–1316

```
1315 Вызывает checkNoEntry()
```

<a id="sym-680471"></a>

## UMetaSoundBuilderBase::SetAuthor

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1319 · function

```
void UMetaSoundBuilderBase::SetAuthor(const FString & InAuthor)
```

Передаёт управление Builder.SetAuthor с аргументами InAuthor. Сам вызов записан как отдельная инструкция.

AST · строки 1319–1322

```
1321 Вызывает Builder.SetAuthor(InAuthor)
```

<a id="sym-680472"></a>

## UMetaSoundBuilderBase::SetGraphInputAccessType

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1325 · function

```
void UMetaSoundBuilderBase::SetGraphInputAccessType(FName InputName,EMetasoundFrontendVertexAccessType AccessType,EMetaSoundBuilderResult & OutResult)
```

AST · строки 1325–1329

```
1327 Объявляет — const bool bSet = Builder.SetGraphInputAccessType(InputName, AccessType);
1328 Записывает в OutResult значение bSet ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
```

<a id="sym-680473"></a>

## UMetaSoundBuilderBase::SetGraphInputDataType

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1331 · function

```
void UMetaSoundBuilderBase::SetGraphInputDataType(FName InputName,FName DataType,EMetaSoundBuilderResult & OutResult)
```

AST · строки 1331–1335

```
1333 Объявляет — const bool bSet = Builder.SetGraphInputDataType(InputName, DataType);
1334 Записывает в OutResult значение bSet ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
```

<a id="sym-680474"></a>

## UMetaSoundBuilderBase::SetGraphInputDefault

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1337 · function

```
void UMetaSoundBuilderBase::SetGraphInputDefault(FName InputName,const FMetasoundFrontendLiteral & Literal,EMetaSoundBuilderResult & OutResult,FName PageName)
```

AST · строки 1337–1343

```
1339 Объявляет — using namespace Metasound::Frontend;
1340 Объявляет — const FGuid* PageID = UMetaSoundSettings::GetPageID(PageName);
1341 Объявляет — const bool bSet = Builder.SetGraphInputDefault(InputName, Literal, PageID);
1342 Записывает в OutResult значение bSet ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
```

<a id="sym-680475"></a>

## UMetaSoundBuilderBase::SetGraphInputName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1345 · function

```
void UMetaSoundBuilderBase::SetGraphInputName(FName InputName,FName NewName,EMetaSoundBuilderResult & OutResult)
```

AST · строки 1345–1349

```
1347 Объявляет — const bool bSet = Builder.SetGraphInputName(InputName, NewName);
1348 Записывает в OutResult значение bSet ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
```

<a id="sym-680476"></a>

## UMetaSoundBuilderBase::SetGraphOutputAccessType

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1351 · function

```
void UMetaSoundBuilderBase::SetGraphOutputAccessType(FName OutputName,EMetasoundFrontendVertexAccessType AccessType,EMetaSoundBuilderResult & OutResult)
```

AST · строки 1351–1355

```
1353 Объявляет — const bool bSet = Builder.SetGraphOutputAccessType(OutputName, AccessType);
1354 Записывает в OutResult значение bSet ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
```

<a id="sym-680477"></a>

## UMetaSoundBuilderBase::SetGraphOutputDataType

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1357 · function

```
void UMetaSoundBuilderBase::SetGraphOutputDataType(FName OutputName,FName DataType,EMetaSoundBuilderResult & OutResult)
```

AST · строки 1357–1361

```
1359 Объявляет — const bool bSet = Builder.SetGraphOutputDataType(OutputName, DataType);
1360 Записывает в OutResult значение bSet ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
```

<a id="sym-680478"></a>

## UMetaSoundBuilderBase::SetGraphOutputName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1363 · function

```
void UMetaSoundBuilderBase::SetGraphOutputName(FName OutputName,FName NewName,EMetaSoundBuilderResult & OutResult)
```

AST · строки 1363–1367

```
1365 Объявляет — const bool bSet = Builder.SetGraphOutputName(OutputName, NewName);
1366 Записывает в OutResult значение bSet ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
```

<a id="sym-680479"></a>

## UMetaSoundBuilderBase::SetMemberMetadata

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1370 · function

```
void UMetaSoundBuilderBase::SetMemberMetadata(UMetaSoundFrontendMemberMetadata & NewMetadata)
```

Передаёт управление Builder.SetMemberMetadata с аргументами NewMetadata. Сам вызов записан как отдельная инструкция.

AST · строки 1370–1373

```
1372 Вызывает Builder.SetMemberMetadata(NewMetadata)
```

<a id="sym-680480"></a>

## UMetaSoundBuilderBase::SetTemplate

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1376 · function

```
void UMetaSoundBuilderBase::SetTemplate(TInstancedStruct<FMetaSoundFrontendDocumentTemplate> Configuration)
```

AST с фрагментами · строки 1376–1383

```
1378 Вызывает Builder.SetTemplate(MoveTemp(Configuration))
1380 Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS Builder.ConfigureDocument();
1382 Операция — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS
```

<a id="sym-680481"></a>

## UMetaSoundBuilderBase::SetTemplateProperties

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1385 · function

```
void UMetaSoundBuilderBase::SetTemplateProperties(TFunctionRef<void (TStructView<FMetaSoundFrontendDocumentTemplate>)> SetPropertyFunction)
```

AST с фрагментами · строки 1385–1392

```
1387 Вызывает Builder.SetTemplateProperties(SetPropertyFunction)
1389 Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS Builder.ConfigureDocument();
1391 Операция — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS
```

<a id="sym-680482"></a>

## UMetaSoundBuilderBase::SetNodeInputDefault

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1394 · function

```
void UMetaSoundBuilderBase::SetNodeInputDefault(const FMetaSoundBuilderNodeInputHandle & InputHandle,const FMetasoundFrontendLiteral & Literal,EMetaSoundBuilderResult & OutResult)
```

AST · строки 1394–1398

```
1396 Объявляет — const bool bInputDefaultSet = Builder.SetNodeInputDefault(InputHandle.NodeID, InputHandle.VertexID, Literal);
1397 Записывает в OutResult значение bInputDefaultSet ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
```

<a id="sym-680483"></a>

## UMetaSoundBuilderBase::SetNodeComment

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1401 · function

```
void UMetaSoundBuilderBase::SetNodeComment(const FMetaSoundNodeHandle & InNodeHandle,const FString & InNewComment,EMetaSoundBuilderResult & OutResult)
```

AST · строки 1401–1406

```
1403 Объявляет — FString NewComment = InNewComment;
1404 Объявляет — const bool bCommentSet = Builder.SetNodeComment(InNodeHandle.NodeID, MoveTemp(NewComment));
1405 Записывает в OutResult значение bCommentSet ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
```

<a id="sym-680484"></a>

## UMetaSoundBuilderBase::SetNodeCommentVisible

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1408 · function

```
void UMetaSoundBuilderBase::SetNodeCommentVisible(const FMetaSoundNodeHandle & InNodeHandle,bool bIsVisible,EMetaSoundBuilderResult & OutResult)
```

AST · строки 1408–1412

```
1410 Объявляет — const bool bCommentSet = Builder.SetNodeCommentVisible(InNodeHandle.NodeID, bIsVisible);
1411 Записывает в OutResult значение bCommentSet ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
```

<a id="sym-680485"></a>

## UMetaSoundBuilderBase::SetNodeLocation

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1414 · function

```
void UMetaSoundBuilderBase::SetNodeLocation(const FMetaSoundNodeHandle & InNodeHandle,const FVector2D & InLocation,EMetaSoundBuilderResult & OutResult)
```

AST · строки 1414–1418

```
1416 Объявляет — const bool bLocationSet = Builder.SetNodeLocation(InNodeHandle.NodeID, InLocation);
1417 Записывает в OutResult значение bLocationSet ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
```

<a id="sym-680486"></a>

## UMetaSoundBuilderBase::SetNodeLocation

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1420 · function

```
void UMetaSoundBuilderBase::SetNodeLocation(const FMetaSoundNodeHandle & InNodeHandle,const FVector2D & InLocation,const FGuid & InLocationGuid,EMetaSoundBuilderResult & OutResult)
```

AST · строки 1420–1424

```
1422 Объявляет — const bool bLocationSet = Builder.SetNodeLocation(InNodeHandle.NodeID, InLocation, &InLocationGuid);
1423 Записывает в OutResult значение bLocationSet ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
```

<a id="sym-680487"></a>

## UMetaSoundBuilderBase::FindNodeInputParent

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1427 · function

```
FMetaSoundNodeHandle UMetaSoundBuilderBase::FindNodeInputParent(const FMetaSoundBuilderNodeInputHandle & InputHandle,EMetaSoundBuilderResult & OutResult)
```

AST · строки 1427–1437

```
1429 Если (Builder.ContainsNode(InputHandle.NodeID))
1431   Записывает в OutResult значение EMetaSoundBuilderResult::Succeeded
1432   Возвращает FMetaSoundNodeHandle { InputHandle.NodeID }
1435 Записывает в OutResult значение EMetaSoundBuilderResult::Failed
1436 Возвращает { }
```

<a id="sym-680488"></a>

## UMetaSoundBuilderBase::FindNodeOutputParent

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1439 · function

```
FMetaSoundNodeHandle UMetaSoundBuilderBase::FindNodeOutputParent(const FMetaSoundBuilderNodeOutputHandle & OutputHandle,EMetaSoundBuilderResult & OutResult)
```

AST · строки 1439–1449

```
1441 Если (Builder.ContainsNode(OutputHandle.NodeID))
1443   Записывает в OutResult значение EMetaSoundBuilderResult::Succeeded
1444   Возвращает FMetaSoundNodeHandle{ OutputHandle.NodeID }
1447 Записывает в OutResult значение EMetaSoundBuilderResult::Failed
1448 Возвращает { }
```

<a id="sym-680489"></a>

## UMetaSoundBuilderBase::FindNodeClassVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1451 · function

```
FMetasoundFrontendVersion UMetaSoundBuilderBase::FindNodeClassVersion(const FMetaSoundNodeHandle & NodeHandle,EMetaSoundBuilderResult & OutResult)
```

AST · строки 1451–1464

```
1453 Если (const FMetasoundFrontendNode* Node = Builder.FindNode(NodeHandle.NodeID))
1455   Если (const FMetasoundFrontendClass* Class = Builder.FindDependency(Node->ClassID))
1457     Записывает в OutResult значение EMetaSoundBuilderResult::Succeeded
1458     Возвращает FMetasoundFrontendVersion { Class->Metadata.GetClassName().GetFullName(), Class->Metadata.GetVersion() }
1462 Записывает в OutResult значение EMetaSoundBuilderResult::Failed
1463 Возвращает FMetasoundFrontendVersion::GetInvalid()
```

<a id="sym-680490"></a>

## UMetaSoundBuilderBase::GetDocumentTemplate

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1466 · function

```
TInstancedStruct<FMetaSoundFrontendDocumentTemplate> UMetaSoundBuilderBase::GetDocumentTemplate(EMetaSoundBuilderResult & OutResult) const
```

AST · строки 1466–1483

```
1468 Объявляет — using namespace Metasound::Frontend;
1470 Записывает в OutResult значение EMetaSoundBuilderResult::Failed
1471 Объявляет — TInstancedStruct<FMetaSoundFrontendDocumentTemplate> NewInstance;
1473 Если (TConstStructView<FMetaSoundTemplate> DocTemplate = Builder.GetConstDocumentTemplate(); DocTemplate.IsValid())
1475   Объявляет — const UScriptStruct* ScriptStruct = DocTemplate.GetScriptStruct();
1476   Вызывает check(ScriptStruct)
1478   Вызывает NewInstance.InitializeAsScriptStruct(ScriptStruct, DocTemplate.GetMemory())
1479   Записывает в OutResult значение EMetaSoundBuilderResult::Succeeded
1482 Возвращает NewInstance
```

<a id="sym-680491"></a>

## UMetaSoundBuilderBase::GetRootGraphClassName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1485 · function

```
FMetasoundFrontendClassName UMetaSoundBuilderBase::GetRootGraphClassName() const
```

AST · строки 1485–1488

```
1487 Возвращает Builder.GetConstDocumentChecked().RootGraph.Metadata.GetClassName()
```

<a id="sym-680492"></a>

## UMetaSoundBuilderBase::GetMetaSound

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1490 · function

```
TScriptInterface<IMetaSoundDocumentInterface> UMetaSoundBuilderBase::GetMetaSound() const
```

AST · строки 1490–1493

```
1492 Возвращает TScriptInterface<IMetaSoundDocumentInterface>(&Builder.CastDocumentObjectChecked<UObject>())
```

<a id="sym-680493"></a>

## UMetaSoundBuilderBase::GetNodeInputData

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1495 · function

```
void UMetaSoundBuilderBase::GetNodeInputData(const FMetaSoundBuilderNodeInputHandle & InputHandle,FName & Name,FName & DataType,EMetaSoundBuilderResult & OutResult)
```

AST · строки 1495–1509

```
1497 Если (const FMetasoundFrontendVertex* Vertex = Builder.FindNodeInput(InputHandle.NodeID, InputHandle.VertexID))
1499   Записывает в Name значение Vertex->Name
1500   Записывает в DataType значение Vertex->TypeName
1501   Записывает в OutResult значение EMetaSoundBuilderResult::Succeeded
1503 Иначе
1505   Записывает в Name значение { }
1506   Записывает в DataType значение { }
1507   Записывает в OutResult значение EMetaSoundBuilderResult::Failed
```

<a id="sym-680494"></a>

## UMetaSoundBuilderBase::GetNodeInputDefault

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1511 · function

```
FMetasoundFrontendLiteral UMetaSoundBuilderBase::GetNodeInputDefault(const FMetaSoundBuilderNodeInputHandle & InputHandle,EMetaSoundBuilderResult & OutResult)
```

AST · строки 1511–1521

```
1513 Если (const FMetasoundFrontendVertexLiteral* VertexLiteral = Builder.FindNodeInputDefault(InputHandle.NodeID, InputHandle.VertexID))
1515   Записывает в OutResult значение EMetaSoundBuilderResult::Succeeded
1516   Возвращает VertexLiteral->Value
1519 Записывает в OutResult значение EMetaSoundBuilderResult::Failed
1520 Возвращает { }
```

<a id="sym-680495"></a>

## UMetaSoundBuilderBase::GetNodeInputClassDefault

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1523 · function

```
FMetasoundFrontendLiteral UMetaSoundBuilderBase::GetNodeInputClassDefault(const FMetaSoundBuilderNodeInputHandle & InputHandle,EMetaSoundBuilderResult & OutResult)
```

AST · строки 1523–1541

```
1525 Объявляет — using namespace Metasound::Engine;
1527 Если (const FMetasoundFrontendVertex* Vertex = Builder.FindNodeInput(InputHandle.NodeID, InputHandle.VertexID))
1529   Если (const TArray<FMetasoundFrontendClassInputDefault>* ClassDefaults = Builder.FindNodeClassInputDefaults(InputHandle.NodeID, Vertex->Name))
1531     Если (const FMetasoundFrontendClassInputDefault* Default = Metasound::Engine::FindPreferredPage_ThreadSafe(*ClassDefaults))
1533       Записывает в OutResult значение EMetaSoundBuilderResult::Succeeded
1534       Возвращает Default->Literal
1539 Записывает в OutResult значение EMetaSoundBuilderResult::Failed
1540 Возвращает { }
```

<a id="sym-680496"></a>

## UMetaSoundBuilderBase::GetNodeInputIsConstructorPin

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1543 · function

```
bool UMetaSoundBuilderBase::GetNodeInputIsConstructorPin(const FMetaSoundBuilderNodeInputHandle & InputHandle) const
```

AST · строки 1543–1547

```
1545 Объявляет — const EMetasoundFrontendVertexAccessType AccessType = Builder.GetNodeInputAccessType(InputHandle.NodeID, InputHandle.VertexID);
1546 Возвращает AccessType == EMetasoundFrontendVertexAccessType::Value
```

<a id="sym-680497"></a>

## UMetaSoundBuilderBase::GetNodeOutputData

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1549 · function

```
void UMetaSoundBuilderBase::GetNodeOutputData(const FMetaSoundBuilderNodeOutputHandle & OutputHandle,FName & Name,FName & DataType,EMetaSoundBuilderResult & OutResult)
```

AST · строки 1549–1563

```
1551 Если (const FMetasoundFrontendVertex* Vertex = Builder.FindNodeOutput(OutputHandle.NodeID, OutputHandle.VertexID))
1553   Записывает в Name значение Vertex->Name
1554   Записывает в DataType значение Vertex->TypeName
1555   Записывает в OutResult значение EMetaSoundBuilderResult::Succeeded
1557 Иначе
1559   Записывает в Name значение { }
1560   Записывает в DataType значение { }
1561   Записывает в OutResult значение EMetaSoundBuilderResult::Failed
```

<a id="sym-680498"></a>

## UMetaSoundBuilderBase::GetNodeOutputIsConstructorPin

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderBase.cpp, строка 1565 · function

```
bool UMetaSoundBuilderBase::GetNodeOutputIsConstructorPin(const FMetaSoundBuilderNodeOutputHandle & OutputHandle) const
```

AST · строки 1565–1569

```
1567 Объявляет — const EMetasoundFrontendVertexAccessType AccessType = Builder.GetNodeOutputAccessType(OutputHandle.NodeID, OutputHandle.VertexID);
1568 Возвращает AccessType == EMetasoundFrontendVertexAccessType::Value
```

<a id="sym-680499"></a>

## Metasound::Engine::FindPreferredPage_ThreadSafe

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderPrivate.h, строка 15 · function

```
const ElementType * Metasound::Engine::FindPreferredPage_ThreadSafe(const TArray<ElementType> & InElements)
```

AST · строки 15–30

```
17 Если (IsInGameThread() || IsInAudioThread())
19   Возвращает Frontend::FindPreferredPage(InElements, UMetaSoundSettings::GetPageOrder())
21 Иначе
23   Объявляет — TArray<FGuid> PageOrder;
24   Если (const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>())
26     Записывает в PageOrder значение Settings->GeneratePageOrder()
28   Возвращает Frontend::FindPreferredPage(InElements, PageOrder)
```

<a id="sym-680500"></a>

## Metasound::Engine::__anonb74729fe0102

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 51 · function

```
Metasound::Engine::__anonb74729fe0102(const TArray<FString>& Args)
```

Лямбда AST · строки 51–59

```
50 Захват лямбды — []
52 Если (!Args.IsEmpty())
54   Если (UMetaSoundBuilderSubsystem* Subsystem = GEngine->GetEngineSubsystem<UMetaSoundBuilderSubsystem>())
56     Вызывает Subsystem->SetTargetPage(FName { *Args.Last() })
```

<a id="sym-680501"></a>

## Metasound::Engine::BuilderSubsystemPrivate::CreatePODMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 65 · function

```
FMetasoundFrontendLiteral Metasound::Engine::BuilderSubsystemPrivate::CreatePODMetaSoundLiteral(const TLiteralType & Value,FName & OutDataType)
```

AST · строки 65–72

```
67 Записывает в OutDataType значение GetMetasoundDataTypeName<TLiteralType>()
69 Объявляет — FMetasoundFrontendLiteral Literal;
70 Вызывает Literal.Set(Value)
71 Возвращает Literal
```

<a id="sym-680502"></a>

## Metasound::Engine::BuilderSubsystemPrivate::TryResolveNodeInputDefault

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 74 · function

```
const FMetasoundFrontendLiteral * Metasound::Engine::BuilderSubsystemPrivate::TryResolveNodeInputDefault(const FMetaSoundFrontendDocumentBuilder & Builder,const FGuid & InNodeID,FName VertexName)
```

AST · строки 74–89

```
76 Если (const FMetasoundFrontendVertexLiteral* InputDefault = Builder.FindNodeInputDefault(InNodeID, VertexName))
78   Возвращает &InputDefault->Value
80 Иначе
80   Если (const TArray<FMetasoundFrontendClassInputDefault>* ClassDefaults = Builder.FindNodeClassInputDefaults(InNodeID, VertexName))
82     Если (const FMetasoundFrontendClassInputDefault* ClassDefault = FindPreferredPage_ThreadSafe(*ClassDefaults))
84       Возвращает &ClassDefault->Literal
88 Возвращает nullptr
```

<a id="sym-680503"></a>

## UMetaSoundPatchBuilder::BuildAndOverwriteMetaSoundInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 93 · function

```
void UMetaSoundPatchBuilder::BuildAndOverwriteMetaSoundInternal(TScriptInterface<IMetaSoundDocumentInterface> ExistingMetaSound,bool bForceUniqueClassName) const
```

AST · строки 93–103

```
95 Вызывает checkf(ExistingMetaSound.GetObject(), TEXT("ExistingMetaSound interface must point to valid MetaSound object"))
97 Объявляет — FMetaSoundBuilderOptions Options;
98 Записывает в Options.ExistingMetaSound значение ExistingMetaSound
99 Записывает в Options.bForceUniqueClassName значение bForceUniqueClassName
100 Объявляет — constexpr UObject* Parent = nullptr;
102 Вызывает BuildInternal<UMetaSoundPatch>(Parent, Options)
```

<a id="sym-680504"></a>

## UMetaSoundPatchBuilder::BuildNewMetaSound

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 105 · function

```
TScriptInterface<IMetaSoundDocumentInterface> UMetaSoundPatchBuilder::BuildNewMetaSound(FName NameBase) const
```

AST · строки 105–112

```
107 Объявляет — FMetaSoundBuilderOptions Options;
108 Записывает в Options.Name значение NameBase
109 Объявляет — constexpr UObject* Parent = nullptr;
111 Возвращает &BuildInternal<UMetaSoundPatch>(Parent, Options)
```

<a id="sym-680505"></a>

## UMetaSoundPatchBuilder::GetBaseMetaSoundUClass

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 114 · function

```
const UClass & UMetaSoundPatchBuilder::GetBaseMetaSoundUClass() const
```

Границы Ctags · строки 114–117

```
116 Возвращает *UMetaSoundPatch::StaticClass()
```

<a id="sym-680506"></a>

## UMetaSoundPatchBuilder::OnAssetReferenceAdded

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 119 · function

```
void UMetaSoundPatchBuilder::OnAssetReferenceAdded(TScriptInterface<IMetaSoundDocumentInterface> DocInterface)
```

AST · строки 119–129

```
121 Объявляет — using namespace Metasound::Frontend;
123 Вызывает check(DocInterface.GetObject())
124 Объявляет — UMetaSoundPatch& Patch = Builder.CastDocumentObjectChecked<UMetaSoundPatch>();
125 Вызывает Patch.ReferencedAssetClassObjects.Add(DocInterface.GetObject())
127 Объявляет — const FNodeRegistryKey RegistryKey(DocInterface->GetConstDocument().RootGraph);
128 Вызывает Patch.ReferencedAssetClassKeys.Add(RegistryKey.ToString())
```

<a id="sym-680507"></a>

## UMetaSoundPatchBuilder::OnRemovingAssetReference

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 131 · function

```
void UMetaSoundPatchBuilder::OnRemovingAssetReference(TScriptInterface<IMetaSoundDocumentInterface> DocInterface)
```

AST · строки 131–141

```
133 Объявляет — using namespace Metasound::Frontend;
135 Вызывает check(DocInterface.GetObject())
136 Объявляет — UMetaSoundPatch& Patch = Builder.CastDocumentObjectChecked<UMetaSoundPatch>();
137 Вызывает Patch.ReferencedAssetClassObjects.Remove(DocInterface.GetObject())
139 Объявляет — const FNodeRegistryKey RegistryKey(DocInterface->GetConstDocument().RootGraph);
140 Вызывает Patch.ReferencedAssetClassKeys.Remove(RegistryKey.ToString())
```

<a id="sym-680508"></a>

## UMetaSoundSourceBuilder::Audition

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 143 · function

```
void UMetaSoundSourceBuilder::Audition(UObject * Parent,UAudioComponent * AudioComponent,FOnCreateAuditionGeneratorHandleDelegate CreateGenerator,bool bLiveUpdatesEnabled)
```

AST · строки 143–181

```
145 Объявляет — using namespace Metasound;
146 Объявляет — using namespace Metasound::DynamicGraph;
147 Объявляет — using namespace Metasound::Engine;
148 Объявляет — using namespace Metasound::Frontend;
150 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(UMetaSoundSourceBuilder::Audition)
152 Если (!AudioComponent)
154   Вызывает UE_LOGF(LogMetaSound, Error, "Failed to audition MetaSoundBuilder '%ls': No AudioComponent supplied", *GetFullName())
155   Завершает вызов без значения
158 Объявляет — UMetaSoundSource& MetaSoundSource = GetMetaSoundSource();
159 Вызывает RegisterGraphIfOutstandingTransactions(MetaSoundSource)
162 Вызывает MetaSoundSource.SetDynamicGeneratorEnabled(bLiveUpdatesEnabled)
163 Вызывает MetaSoundSource.ConformObjectToDocument()
165 Вызывает AudioComponent->SetSound(&MetaSoundSource)
167 Если (CreateGenerator.IsBound())
169   Объявляет — UMetasoundGeneratorHandle* NewHandle = UMetasoundGeneratorHandle::CreateMetaSoundGeneratorHandle(AudioComponent);
170   Вызывает checkf(NewHandle, TEXT("BindToGeneratorDelegate Failed when attempting to audition MetaSoundSource builder '%s'"), *GetName())
171   Вызывает CreateGenerator.Execute(NewHandle)
174 Если (bLiveUpdatesEnabled)
176   Вызывает LiveComponentIDs.Add(AudioComponent->GetAudioComponentID())
177   Записывает в LiveComponentHandle значение AudioComponent->OnAudioFinishedNative.AddUObject(this, &UMetaSoundSourceBuilder::OnLiveComponentFinished)
180 Вызывает AudioComponent->Play()
```

<a id="sym-680509"></a>

## UMetaSoundSourceBuilder::OnLiveComponentFinished

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 183 · function

```
void UMetaSoundSourceBuilder::OnLiveComponentFinished(UAudioComponent * AudioComponent)
```

AST · строки 183–199

```
185 Вызывает LiveComponentIDs.RemoveSwap(AudioComponent->GetAudioComponentID(), EAllowShrinking::No)
186 Если (LiveComponentIDs.IsEmpty())
188   Вызывает AudioComponent->OnAudioFinishedNative.Remove(LiveComponentHandle)
189   Если (UMetaSoundSource* Source = Cast<UMetaSoundSource>(AudioComponent->Sound))
193     Если (Builder.IsValid() && &Builder.CastDocumentObjectChecked<UObject>() == Source)
195       Вызывает Source->SetDynamicGeneratorEnabled(false)
```

<a id="sym-680510"></a>

## UMetaSoundSourceBuilder::AddEdgeToTransactor

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 201 · function

```
bool UMetaSoundSourceBuilder::AddEdgeToTransactor(const FMetasoundFrontendEdge & NewEdge,Metasound::DynamicGraph::FDynamicOperatorTransactor & Transactor) const
```

AST · строки 201–258

```
203 Объявляет — using namespace Metasound::Frontend;
205 Объявляет — const FMetaSoundFrontendDocumentBuilder& DocBuilder = GetConstBuilder();
207 Объявляет — const FMetasoundFrontendVertex* FromNodeOutput = DocBuilder.FindNodeOutput(NewEdge.FromNodeID, NewEdge.FromVertexID);
208 Объявляет — const FMetasoundFrontendVertex* ToNodeInput = DocBuilder.FindNodeInput(NewEdge.ToNodeID, NewEdge.ToVertexID);
209 Если (FromNodeOutput && ToNodeInput)
211   Ветка препроцессора — #if WITH_EDITOR
212     Объявляет — const FMetasoundFrontendNode* ToNode = DocBuilder.FindNode(NewEdge.ToNodeID);
213     Объявляет — const FMetasoundFrontendNode* FromNode = DocBuilder.FindNode(NewEdge.FromNodeID);
214     Если (ToNode && FromNode)
216       Объявляет — const FMetasoundFrontendClass* ToNodeClass = DocBuilder.FindDependency(ToNode->ClassID);
217       Объявляет — const FMetasoundFrontendClass* FromNodeClass = DocBuilder.FindDependency(FromNode->ClassID);
220       Если (FromNodeClass->Metadata.GetType() == EMetasoundFrontendClassType::Template)
222         Объявляет — bool bHandled = false;
223         Объявляет — const FTemplateNodeEdgeTransactionContext TransactionContext { .Builder = DocBuilder, .PageID = DocBuilder.GetBuildPageID(), .FromNode = FromNode, .FromOutput = FromNodeOutput, .ToNode = ToNode, .ToInput = ToNodeInput };
233         Объявляет — const FMetasoundFrontendClassName& FromClassName = FromNodeClass->Metadata.GetClassName();
234         Если (const INodeTemplate* Template = INodeTemplateRegistry::Get().FindTemplate(FromClassName))
236           Записывает в bHandled значение Template->OnEdgeAdded(TransactionContext, Transactor)
239         Если (bHandled)
241           Возвращает true
246       Если (ToNodeClass->Metadata.GetType() == EMetasoundFrontendClassType::Template)
248         Возвращает true
253   Вызывает Transactor.AddDataEdge(NewEdge.FromNodeID, FromNodeOutput->Name, NewEdge.ToNodeID, ToNodeInput->Name)
254   Возвращает true
257 Возвращает false
```

<a id="sym-680511"></a>

## UMetaSoundSourceBuilder::AddNodeInputLiteralToTransactor

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 260 · function

```
bool UMetaSoundSourceBuilder::AddNodeInputLiteralToTransactor(const FMetasoundFrontendNode & Node,const FMetasoundFrontendVertex & Input,const FMetasoundFrontendLiteral & InputDefault,Metasound::DynamicGraph::FDynamicOperatorTransactor & Transactor) const
```

AST · строки 260–271

```
266 Объявляет — using namespace Metasound;
267 Объявляет — using namespace Metasound::Engine;
269 Вызывает Transactor.SetValue(Node.GetID(), Input.Name, InputDefault.ToLiteral(Input.TypeName), &FMetaSoundFrontendDocumentBuilder::CreateDataReference)
270 Возвращает true
```

<a id="sym-680512"></a>

## UMetaSoundSourceBuilder::ExecuteAuditionableTransaction

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 273 · function

```
bool UMetaSoundSourceBuilder::ExecuteAuditionableTransaction(FAuditionableTransaction Transaction) const
```

AST с фрагментами · строки 273–292

```
275 Объявляет — using namespace Metasound::Engine::BuilderSubsystemPrivate;
276 Объявляет — using namespace Metasound::DynamicGraph;
278 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(UMetaSoundSourceBuilder::ExecuteAuditionableTransaction)
280 Вызывает checkf(!IsRunningCookCommandlet(), TEXT("ExecuteAuditionableTransaction cannot be called while running cook. ") TEXT("Requires resolved graph which should not be relied on while cooking as it can mutate depending on cook's ") TEXT("target platform, which is independent of targetable page(s)"))
285 Объявляет — TSharedPtr<FDynamicOperatorTransactor> Transactor = GetMetaSoundSource().GetDynamicGeneratorTransactor();
286 Если (Transactor.IsValid())
288   Возвращает Transaction(*Transactor)
291 Возвращает false
```

<a id="sym-680513"></a>

## UMetaSoundSourceBuilder::BuildAndOverwriteMetaSoundInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 294 · function

```
void UMetaSoundSourceBuilder::BuildAndOverwriteMetaSoundInternal(TScriptInterface<IMetaSoundDocumentInterface> ExistingMetaSound,bool bForceUniqueClassName) const
```

AST · строки 294–304

```
296 Вызывает checkf(ExistingMetaSound.GetObject(), TEXT("ExistingMetaSound interface must point to valid MetaSound object"))
298 Объявляет — FMetaSoundBuilderOptions Options;
299 Записывает в Options.ExistingMetaSound значение ExistingMetaSound
300 Записывает в Options.bForceUniqueClassName значение bForceUniqueClassName
301 Объявляет — constexpr UObject* Parent = nullptr;
303 Вызывает BuildInternal<UMetaSoundSource>(Parent, Options)
```

<a id="sym-680514"></a>

## UMetaSoundSourceBuilder::BuildNewMetaSound

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 306 · function

```
TScriptInterface<IMetaSoundDocumentInterface> UMetaSoundSourceBuilder::BuildNewMetaSound(FName NameBase) const
```

AST · строки 306–313

```
308 Объявляет — FMetaSoundBuilderOptions Options;
309 Записывает в Options.Name значение NameBase
310 Объявляет — constexpr UObject* Parent = nullptr;
312 Возвращает &BuildInternal<UMetaSoundSource>(Parent, Options)
```

<a id="sym-680515"></a>

## UMetaSoundSourceBuilder::FindOutputAudioFormatInfo

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 315 · function

```
const Metasound::Engine::FOutputAudioFormatInfoPair * UMetaSoundSourceBuilder::FindOutputAudioFormatInfo() const
```

AST · строки 315–328

```
317 Объявляет — using namespace Metasound::Engine;
319 Объявляет — const FOutputAudioFormatInfoMap& FormatInfo = GetOutputAudioFormatInfo();
321 Объявляет — auto Predicate = [this](const FOutputAudioFormatInfoPair& Pair) { const FMetasoundFrontendDocument& Document = Builder.GetConstDocumentChecked(); return Document.Interfaces.Contains(Pair.Value.InterfaceVersion); };
327 Возвращает Algo::FindByPredicate(FormatInfo, Predicate)
```

<a id="sym-680516"></a>

## UMetaSoundSourceBuilder::FindOutputAudioFormatInfo::__anonb74729fe0202

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 322 · function

```
UMetaSoundSourceBuilder::FindOutputAudioFormatInfo::__anonb74729fe0202(const FOutputAudioFormatInfoPair& Pair)
```

Лямбда AST · строки 322–325

```
321 Захват лямбды — [this]
323 Объявляет — const FMetasoundFrontendDocument& Document = Builder.GetConstDocumentChecked();
324 Возвращает Document.Interfaces.Contains(Pair.Value.InterfaceVersion)
```

<a id="sym-680517"></a>

## UMetaSoundSourceBuilder::GetBaseMetaSoundUClass

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 330 · function

```
const UClass & UMetaSoundSourceBuilder::GetBaseMetaSoundUClass() const
```

Границы Ctags · строки 330–333

```
332 Возвращает *UMetaSoundSource::StaticClass()
```

<a id="sym-680518"></a>

## UMetaSoundSourceBuilder::GetLiveUpdatesEnabled

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 335 · function

```
bool UMetaSoundSourceBuilder::GetLiveUpdatesEnabled() const
```

AST · строки 335–338

```
337 Возвращает GetMetaSoundSource().GetDynamicGeneratorTransactor().IsValid()
```

<a id="sym-680519"></a>

## UMetaSoundSourceBuilder::GetConstTargetPageGraphChecked

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 340 · function

```
const FMetasoundFrontendGraph & UMetaSoundSourceBuilder::GetConstTargetPageGraphChecked() const
```

Границы Ctags · строки 340–344

```
342 Объявляет — const FMetasoundFrontendGraphClass& RootGraph = Builder.GetConstDocumentChecked().RootGraph;
343 Возвращает RootGraph.FindConstGraphChecked(TargetPageID)
```

<a id="sym-680520"></a>

## UMetaSoundSourceBuilder::GetMetaSoundSource

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 346 · function

```
UMetaSoundSource & UMetaSoundSourceBuilder::GetMetaSoundSource() const
```

Границы Ctags · строки 346–349

```
348 Возвращает GetConstBuilder().CastDocumentObjectChecked<UMetaSoundSource>()
```

<a id="sym-680521"></a>

## UMetaSoundSourceBuilder::InitDelegates

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 351 · function

```
void UMetaSoundSourceBuilder::InitDelegates(Metasound::Frontend::FDocumentModifyDelegates & OutDocumentDelegates)
```

AST · строки 351–372

```
353 Вызывает Super::InitDelegates(OutDocumentDelegates)
355 Если (!IsRunningCookCommandlet())
357   Вызывает OutDocumentDelegates.OnDocumentTemplateChanged.AddUObject(this, &UMetaSoundSourceBuilder::OnDocumentTemplateChanged)
359   Вызывает OutDocumentDelegates.PageDelegates.OnPageAdded.AddUObject(this, &UMetaSoundSourceBuilder::OnPageAdded)
360   Вызывает OutDocumentDelegates.PageDelegates.OnRemovingPage.AddUObject(this, &UMetaSoundSourceBuilder::OnRemovingPage)
362   Вызывает OutDocumentDelegates.InterfaceDelegates.OnInputAdded.AddUObject(this, &UMetaSoundSourceBuilder::OnInputAdded)
363   Вызывает OutDocumentDelegates.InterfaceDelegates.OnInputDataTypeChanged.AddUObject(this, &UMetaSoundSourceBuilder::OnInputDataTypeChanged)
364   Вызывает OutDocumentDelegates.InterfaceDelegates.OnInputDefaultChanged.AddUObject(this, &UMetaSoundSourceBuilder::OnInputDefaultChanged)
365   Вызывает OutDocumentDelegates.InterfaceDelegates.OnInputNameChanged.AddUObject(this, &UMetaSoundSourceBuilder::OnInputNameChanged)
366   Вызывает OutDocumentDelegates.InterfaceDelegates.OnOutputAdded.AddUObject(this, &UMetaSoundSourceBuilder::OnOutputAdded)
367   Вызывает OutDocumentDelegates.InterfaceDelegates.OnRemovingInput.AddUObject(this, &UMetaSoundSourceBuilder::OnRemovingInput)
368   Вызывает OutDocumentDelegates.InterfaceDelegates.OnRemovingOutput.AddUObject(this, &UMetaSoundSourceBuilder::OnRemovingOutput)
370   Вызывает InitTargetPageDelegates(OutDocumentDelegates)
```

<a id="sym-680522"></a>

## UMetaSoundSourceBuilder::InitTargetPageDelegates

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 374 · function

```
void UMetaSoundSourceBuilder::InitTargetPageDelegates(Metasound::Frontend::FDocumentModifyDelegates & OutDocumentDelegates)
```

AST · строки 374–427

```
376 Объявляет — using namespace Metasound::DynamicGraph;
377 Объявляет — using namespace Metasound::Engine;
378 Объявляет — using namespace Metasound::Frontend;
382 Вызывает ExecuteAuditionableTransaction([this](FDynamicOperatorTransactor& Transactor) { bool bComponentsStopped = false; for (uint64 AudioComponentID : LiveComponentIDs) { if (UAudioComponent* AudioComponent = UAudioComponent::GetAudioComponentFromID(AudioComponentID)) { AudioComponent->Stop(); bComponentsStopped = true; } } return bComponentsStopped; })
396 Вызывает OutDocumentDelegates.IterateGraphDelegates([this](FGraphModifyDelegates& GraphDelegates) { GraphDelegates.NodeDelegates.OnNodeAdded.RemoveAll(this); GraphDelegates.NodeDelegates.OnNodeConfigurationUpdated.RemoveAll(this); GraphDelegates.NodeDelegates.OnNodeInputLiteralSet.RemoveAll(this); GraphDelegates.NodeDelegates.OnRemoveSwappingNode.RemoveAll(this); GraphDelegates.NodeDelegates.OnRemovingNodeInputLiteral.RemoveAll(this); GraphDelegates.EdgeDelegates.OnEdgeAdded.RemoveAll(this); GraphDelegates.EdgeDelegates.OnRemoveSwappingEdge.RemoveAll(this); })
408 Объявляет — const IMetaSoundDocumentInterface& DocInterface = GetConstBuilder().GetConstDocumentInterfaceChecked();
411 Записывает в TargetPageID значение Metasound::Frontend::DefaultPageID
412 Если (const FMetasoundFrontendGraph* GraphPage = Metasound::Engine::FindPreferredPage_ThreadSafe(DocInterface.GetConstDocument().RootGraph.GetConstGraphPages()))
414   Записывает в TargetPageID значение GraphPage->PageID
417 Объявляет — FGraphModifyDelegates& GraphDelegates = OutDocumentDelegates.FindGraphDelegatesChecked(TargetPageID);
419 Вызывает GraphDelegates.EdgeDelegates.OnEdgeAdded.AddUObject(this, &UMetaSoundSourceBuilder::OnEdgeAdded)
420 Вызывает GraphDelegates.EdgeDelegates.OnRemoveSwappingEdge.AddUObject(this, &UMetaSoundSourceBuilder::OnRemoveSwappingEdge)
422 Вызывает GraphDelegates.NodeDelegates.OnNodeAdded.AddUObject(this, &UMetaSoundSourceBuilder::OnNodeAdded)
423 Вызывает GraphDelegates.NodeDelegates.OnNodeConfigurationUpdated.AddUObject(this, &UMetaSoundSourceBuilder::OnNodeConfigurationUpdated)
424 Вызывает GraphDelegates.NodeDelegates.OnNodeInputLiteralSet.AddUObject(this, &UMetaSoundSourceBuilder::OnNodeInputLiteralSet)
425 Вызывает GraphDelegates.NodeDelegates.OnRemoveSwappingNode.AddUObject(this, &UMetaSoundSourceBuilder::OnRemoveSwappingNode)
426 Вызывает GraphDelegates.NodeDelegates.OnRemovingNodeInputLiteral.AddUObject(this, &UMetaSoundSourceBuilder::OnRemovingNodeInputLiteral)
```

<a id="sym-680523"></a>

## UMetaSoundSourceBuilder::InitTargetPageDelegates::__anonb74729fe0302

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 383 · function

```
UMetaSoundSourceBuilder::InitTargetPageDelegates::__anonb74729fe0302(FDynamicOperatorTransactor& Transactor)
```

Лямбда AST · строки 383–394

```
382 Захват лямбды — [this]
384 Объявляет — bool bComponentsStopped = false;
385 Перебор — for (uint64 AudioComponentID : LiveComponentIDs)
387   Если (UAudioComponent* AudioComponent = UAudioComponent::GetAudioComponentFromID(AudioComponentID))
389     Вызывает AudioComponent->Stop()
390     Записывает в bComponentsStopped значение true
393 Возвращает bComponentsStopped
```

<a id="sym-680524"></a>

## UMetaSoundSourceBuilder::InitTargetPageDelegates::__anonb74729fe0402

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 397 · function

```
UMetaSoundSourceBuilder::InitTargetPageDelegates::__anonb74729fe0402(FGraphModifyDelegates& GraphDelegates)
```

Лямбда AST · строки 397–406

```
396 Захват лямбды — [this]
398 Вызывает GraphDelegates.NodeDelegates.OnNodeAdded.RemoveAll(this)
399 Вызывает GraphDelegates.NodeDelegates.OnNodeConfigurationUpdated.RemoveAll(this)
400 Вызывает GraphDelegates.NodeDelegates.OnNodeInputLiteralSet.RemoveAll(this)
401 Вызывает GraphDelegates.NodeDelegates.OnRemoveSwappingNode.RemoveAll(this)
402 Вызывает GraphDelegates.NodeDelegates.OnRemovingNodeInputLiteral.RemoveAll(this)
404 Вызывает GraphDelegates.EdgeDelegates.OnEdgeAdded.RemoveAll(this)
405 Вызывает GraphDelegates.EdgeDelegates.OnRemoveSwappingEdge.RemoveAll(this)
```

<a id="sym-680525"></a>

## UMetaSoundSourceBuilder::OnAssetReferenceAdded

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 429 · function

```
void UMetaSoundSourceBuilder::OnAssetReferenceAdded(TScriptInterface<IMetaSoundDocumentInterface> DocInterface)
```

AST · строки 429–439

```
431 Объявляет — using namespace Metasound::Frontend;
433 Вызывает check(DocInterface.GetObject())
434 Объявляет — UMetaSoundSource& Source = GetMetaSoundSource();
435 Вызывает Source.ReferencedAssetClassObjects.Add(DocInterface.GetObject())
437 Объявляет — const FNodeRegistryKey RegistryKey(DocInterface->GetConstDocument().RootGraph);
438 Вызывает Source.ReferencedAssetClassKeys.Add(RegistryKey.ToString())
```

<a id="sym-680526"></a>

## UMetaSoundSourceBuilder::OnDocumentTemplateChanged

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 441 · function

```
void UMetaSoundSourceBuilder::OnDocumentTemplateChanged(const Metasound::Frontend::FDocumentTemplateChangedArgs &) const
```

AST · строки 441–446

```
443 Объявляет — using namespace Metasound::Frontend;
445 Вызывает GetMetaSoundSource().InvalidateCachedRuntimeInputData()
```

<a id="sym-680527"></a>

## UMetaSoundSourceBuilder::OnEdgeAdded

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 448 · function

```
void UMetaSoundSourceBuilder::OnEdgeAdded(int32 EdgeIndex) const
```

AST · строки 448–457

```
450 Объявляет — using namespace Metasound::DynamicGraph;
452 Объявляет — const FMetasoundFrontendEdge& NewEdge = GetConstTargetPageGraphChecked().Edges[EdgeIndex];
453 Вызывает ExecuteAuditionableTransaction([this, &NewEdge](Metasound::DynamicGraph::FDynamicOperatorTransactor& Transactor) { return AddEdgeToTransactor(NewEdge, Transactor); })
```

<a id="sym-680528"></a>

## UMetaSoundSourceBuilder::OnEdgeAdded::__anonb74729fe0502

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 454 · function

```
UMetaSoundSourceBuilder::OnEdgeAdded::__anonb74729fe0502(Metasound::DynamicGraph::FDynamicOperatorTransactor& Transactor)
```

Лямбда AST · строки 454–456

```
453 Захват лямбды — [this, &NewEdge]
455 Возвращает AddEdgeToTransactor(NewEdge, Transactor)
```

<a id="sym-680529"></a>

## UMetaSoundSourceBuilder::OnInputAdded

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 459 · function

```
void UMetaSoundSourceBuilder::OnInputAdded(int32 InputIndex)
```

AST · строки 459–499

```
461 Объявляет — using namespace Metasound::DynamicGraph;
462 Объявляет — using namespace Metasound::Frontend;
464 Объявляет — const FMetasoundFrontendDocument& Doc = Builder.GetConstDocumentChecked();
465 Объявляет — const FMetasoundFrontendGraphClass& GraphClass = Doc.RootGraph;
466 Объявляет — const FMetasoundFrontendClassInput& NewInput = GraphClass.GetDefaultInterface().Inputs[InputIndex];
468 Объявляет — constexpr bool bCreateUObjectProxies = true;
469 Объявляет — UMetaSoundSource& Source = GetMetaSoundSource();
470 Вызывает Source.RuntimeInputData.InputMap.Add(NewInput.Name, UMetaSoundSource::CreateRuntimeInput(IDataTypeRegistry::Get(), NewInput, bCreateUObjectProxies, UMetaSoundSettings::GetPageOrder()))
472 Вызывает ExecuteAuditionableTransaction([this, InputIndex, &NewInput](FDynamicOperatorTransactor& Transactor) { using namespace Metasound; using namespace Metasound::Frontend; for (uint64 AudioComponentID : LiveComponentIDs) { if (UAudioComponent* AudioComponent = UAudioComponent::GetAudioComponentFromID(AudioComponentID)) { if (FAudioDevice* AudioDevice = AudioComponent->GetAudioDevice()) { AudioDevice->SendCommandToActiveSounds(AudioComponentID, [NewInputName = NewInput.Name](FActiveSound& ActiveSound) { if (FMetaSoundParameterTransmitter* Transmitter = static_cast<FMetaSoundParameterTransmitter*>(ActiveSound.GetTransmitter())) { Transmitter->AddAvailableParameter(NewInputName); } }); } } } const FLiteral NewInputLiteral = NewInput.FindConstDefaultChecked(Frontend::DefaultPageID).ToLiteral(NewInput.TypeName); Transactor.AddInputDataDestination(NewInput.NodeID, NewInput.Name, NewInputLiteral, &FMetaSoundFrontendDocumentBuilder::CreateDataReference); return true; })
```

<a id="sym-680530"></a>

## UMetaSoundSourceBuilder::OnInputAdded::__anonb74729fe0602

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 473 · function

```
UMetaSoundSourceBuilder::OnInputAdded::__anonb74729fe0602(FDynamicOperatorTransactor& Transactor)
```

Лямбда AST · строки 473–498

```
472 Захват лямбды — [this, InputIndex, &NewInput]
474 Объявляет — using namespace Metasound;
475 Объявляет — using namespace Metasound::Frontend;
478 Перебор — for (uint64 AudioComponentID : LiveComponentIDs)
480   Если (UAudioComponent* AudioComponent = UAudioComponent::GetAudioComponentFromID(AudioComponentID))
482     Если (FAudioDevice* AudioDevice = AudioComponent->GetAudioDevice())
484       Вызывает AudioDevice->SendCommandToActiveSounds(AudioComponentID, [NewInputName = NewInput.Name](FActiveSound& ActiveSound) { if (FMetaSoundParameterTransmitter* Transmitter = static_cast<FMetaSoundParameterTransmitter*>(ActiveSound.GetTransmitter())) { Transmitter->AddAvailableParameter(NewInputName); } })
495 Объявляет — const FLiteral NewInputLiteral = NewInput.FindConstDefaultChecked(Frontend::DefaultPageID).ToLiteral(NewInput.TypeName);
496 Вызывает Transactor.AddInputDataDestination(NewInput.NodeID, NewInput.Name, NewInputLiteral, &FMetaSoundFrontendDocumentBuilder::CreateDataReference)
497 Возвращает true
```

<a id="sym-680531"></a>

## UMetaSoundSourceBuilder::OnInputAdded::__anonb74729fe0602::__anonb74729fe0702

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 485 · function

```
UMetaSoundSourceBuilder::OnInputAdded::__anonb74729fe0602::__anonb74729fe0702(FActiveSound& ActiveSound)
```

Лямбда AST · строки 485–490

```
484 Захват лямбды — [NewInputName = NewInput.Name]
486 Если (FMetaSoundParameterTransmitter* Transmitter = static_cast<FMetaSoundParameterTransmitter*>(ActiveSound.GetTransmitter()))
488   Вызывает Transmitter->AddAvailableParameter(NewInputName)
```

<a id="sym-680532"></a>

## UMetaSoundSourceBuilder::OnInputDataTypeChanged

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 501 · function

```
void UMetaSoundSourceBuilder::OnInputDataTypeChanged(int32 InputIndex)
```

AST · строки 501–505

```
503 Вызывает OnRemovingInput(InputIndex)
504 Вызывает OnInputAdded(InputIndex)
```

<a id="sym-680533"></a>

## UMetaSoundSourceBuilder::OnInputDefaultChanged

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 507 · function

```
void UMetaSoundSourceBuilder::OnInputDefaultChanged(const Metasound::Frontend::FDocumentArrayPagedInputArgs & Args) const
```

AST · строки 507–526

```
509 Объявляет — using namespace Metasound::DynamicGraph;
510 Объявляет — using namespace Metasound::Frontend;
512 Объявляет — const FMetasoundFrontendDocument& Doc = Builder.GetConstDocumentChecked();
513 Объявляет — const FMetasoundFrontendGraphClass& GraphClass = Doc.RootGraph;
514 Объявляет — const FMetasoundFrontendClassInput& InputWithNewDefault = GraphClass.GetDefaultInterface().Inputs[Args.Index];
516 Объявляет — UMetaSoundSource& Source = GetMetaSoundSource();
517 Вызывает Source.RuntimeInputData.InputMap.Remove(InputWithNewDefault.Name)
519 Если (const FMetasoundFrontendClassInput* Input = GetConstBuilder().FindGraphInput(InputWithNewDefault.Name))
521   Объявляет — constexpr bool bCreateUObjectProxies = true;
522   Вызывает Source.RuntimeInputData.InputMap.Add(Input->Name, UMetaSoundSource::CreateRuntimeInput(IDataTypeRegistry::Get(), *Input, bCreateUObjectProxies, UMetaSoundSettings::GetPageOrder()))
```

<a id="sym-680534"></a>

## UMetaSoundSourceBuilder::OnInputNameChanged

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 528 · function

```
void UMetaSoundSourceBuilder::OnInputNameChanged(FName OldName,FName NewName)
```

AST · строки 528–569

```
530 Объявляет — using namespace Metasound::DynamicGraph;
531 Объявляет — using namespace Metasound::Frontend;
533 Объявляет — UMetaSoundSource& Source = GetMetaSoundSource();
534 Вызывает Source.RuntimeInputData.InputMap.Remove(OldName)
536 Если (const FMetasoundFrontendClassInput* Input = GetConstBuilder().FindGraphInput(NewName))
538   Объявляет — constexpr bool bCreateUObjectProxies = true;
539   Вызывает Source.RuntimeInputData.InputMap.Add(Input->Name, UMetaSoundSource::CreateRuntimeInput(IDataTypeRegistry::Get(), *Input, bCreateUObjectProxies, UMetaSoundSettings::GetPageOrder()))
541   Вызывает ExecuteAuditionableTransaction([this, OldName, &Input](FDynamicOperatorTransactor& Transactor) { using namespace Metasound; using namespace Metasound::Frontend; for (const uint64& AudioComponentID : LiveComponentIDs) { if (UAudioComponent* AudioComponent = UAudioComponent::GetAudioComponentFromID(AudioComponentID)) { if (FAudioDevice* AudioDevice = AudioComponent->GetAudioDevice()) { AudioDevice->SendCommandToActiveSounds(AudioComponentID, [OldName, NewInputName = Input->Name](FActiveSound& ActiveSound) { if (FMetaSoundParameterTransmitter* Transmitter = static_cast<FMetaSoundParameterTransmitter*>(ActiveSound.GetTransmitter())) { Transmitter->RemoveAvailableParameter(OldName); Transmitter->AddAvailableParameter(NewInputName); } }); } } } Transactor.RemoveInputDataDestination(OldName); const FLiteral NewInputLiteral = Input->FindConstDefaultChecked(Frontend::DefaultPageID).ToLiteral(Input->TypeName); Transactor.AddInputDataDestination(Input->NodeID, Input->Name, NewInputLiteral, &FMetaSoundFrontendDocumentBuilder::CreateDataReference); return true; })
```

<a id="sym-680535"></a>

## UMetaSoundSourceBuilder::OnInputNameChanged::__anonb74729fe0802

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 542 · function

```
UMetaSoundSourceBuilder::OnInputNameChanged::__anonb74729fe0802(FDynamicOperatorTransactor& Transactor)
```

Лямбда AST · строки 542–567

```
541 Захват лямбды — [this, OldName, &Input]
543 Объявляет — using namespace Metasound;
544 Объявляет — using namespace Metasound::Frontend;
546 Перебор — for (const uint64& AudioComponentID : LiveComponentIDs)
548   Если (UAudioComponent* AudioComponent = UAudioComponent::GetAudioComponentFromID(AudioComponentID))
550     Если (FAudioDevice* AudioDevice = AudioComponent->GetAudioDevice())
552       Вызывает AudioDevice->SendCommandToActiveSounds(AudioComponentID, [OldName, NewInputName = Input->Name](FActiveSound& ActiveSound) { if (FMetaSoundParameterTransmitter* Transmitter = static_cast<FMetaSoundParameterTransmitter*>(ActiveSound.GetTransmitter())) { Transmitter->RemoveAvailableParameter(OldName); Transmitter->AddAvailableParameter(NewInputName); } })
563 Вызывает Transactor.RemoveInputDataDestination(OldName)
564 Объявляет — const FLiteral NewInputLiteral = Input->FindConstDefaultChecked(Frontend::DefaultPageID).ToLiteral(Input->TypeName);
565 Вызывает Transactor.AddInputDataDestination(Input->NodeID, Input->Name, NewInputLiteral, &FMetaSoundFrontendDocumentBuilder::CreateDataReference)
566 Возвращает true
```

<a id="sym-680536"></a>

## UMetaSoundSourceBuilder::OnInputNameChanged::__anonb74729fe0802::__anonb74729fe0902

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 553 · function

```
UMetaSoundSourceBuilder::OnInputNameChanged::__anonb74729fe0802::__anonb74729fe0902(FActiveSound& ActiveSound)
```

Лямбда AST · строки 553–559

```
552 Захват лямбды — [OldName, NewInputName = Input->Name]
554 Если (FMetaSoundParameterTransmitter* Transmitter = static_cast<FMetaSoundParameterTransmitter*>(ActiveSound.GetTransmitter()))
556   Вызывает Transmitter->RemoveAvailableParameter(OldName)
557   Вызывает Transmitter->AddAvailableParameter(NewInputName)
```

<a id="sym-680537"></a>

## UMetaSoundSourceBuilder::OnNodeAdded

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 571 · function

```
void UMetaSoundSourceBuilder::OnNodeAdded(int32 NodeIndex) const
```

AST · строки 571–622

```
573 Объявляет — using namespace Metasound::DynamicGraph;
575 Вызывает ExecuteAuditionableTransaction([this, NodeIndex](FDynamicOperatorTransactor& Transactor) { using namespace Metasound; using namespace Metasound::Frontend; const IMetaSoundDocumentInterface& DocInterface = Builder.GetConstDocumentInterfaceChecked(); const FMetasoundFrontendGraphClass& OwningGraphClass = DocInterface.GetConstDocument().RootGraph; const FMetasoundFrontendGraph& OwningGraph = GetConstTargetPageGraphChecked(); const FMetasoundFrontendNode& AddedNode = OwningGraph.Nodes[NodeIndex]; const FMetasoundFrontendClass* NodeClass = Builder.FindDependency(AddedNode.ClassID); checkf(NodeClass, TEXT("Node successfully added to graph but document is missing associated dependency")); #if WITH_EDITOR if (NodeClass->Metadata.GetType() == EMetasoundFrontendClassType::Template) { const FMetasoundFrontendClassName& AddedClassName = NodeClass->Metadata.GetClassName(); if (const INodeTemplate* Template = INodeTemplateRegistry::Get().FindTemplate(AddedClassName)) { const FTemplateNodeTransactionContext TransactionContext { Builder, Builder.GetBuildPageID(), &AddedNode }; const bool bHandled = Template->OnNodeAdded(TransactionContext, Transactor); if (bHandled) { return true; } } } #endif // WITH_EDITOR FGraphBuilder::FCreateNodeParams CreateNodeParams { .FrontendNode = AddedNode, .FrontendNodeClass = *NodeClass, .OwningFrontendGraph = OwningGraph, .OwningFrontendGraphClass = OwningGraphClass, .OwningAssetPath = DocInterface.GetAssetPathChecked() }; TUniquePtr<INode> NewNode = FGraphBuilder::CreateNode(CreateNodeParams); if (!NewNode.IsValid()) { UE_LOGF(LogMetaSound, Error, "Builder '%ls' failed to create and forward added node '%ls' to live update transactor.", *Builder.GetDebugName(), *AddedNode.Name.ToString()); return false; } Transactor.AddNode(AddedNode.GetID(), MoveTemp(NewNode)); return true; })
```

<a id="sym-680538"></a>

## UMetaSoundSourceBuilder::OnNodeAdded::__anonb74729fe0a02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 576 · function

```
UMetaSoundSourceBuilder::OnNodeAdded::__anonb74729fe0a02(FDynamicOperatorTransactor& Transactor)
```

Лямбда AST · строки 576–621

```
575 Захват лямбды — [this, NodeIndex]
577 Объявляет — using namespace Metasound;
578 Объявляет — using namespace Metasound::Frontend;
580 Объявляет — const IMetaSoundDocumentInterface& DocInterface = Builder.GetConstDocumentInterfaceChecked();
581 Объявляет — const FMetasoundFrontendGraphClass& OwningGraphClass = DocInterface.GetConstDocument().RootGraph;
582 Объявляет — const FMetasoundFrontendGraph& OwningGraph = GetConstTargetPageGraphChecked();
583 Объявляет — const FMetasoundFrontendNode& AddedNode = OwningGraph.Nodes[NodeIndex];
584 Объявляет — const FMetasoundFrontendClass* NodeClass = Builder.FindDependency(AddedNode.ClassID);
585 Вызывает checkf(NodeClass, TEXT("Node successfully added to graph but document is missing associated dependency"))
587 Ветка препроцессора — #if WITH_EDITOR
588   Если (NodeClass->Metadata.GetType() == EMetasoundFrontendClassType::Template)
590     Объявляет — const FMetasoundFrontendClassName& AddedClassName = NodeClass->Metadata.GetClassName();
591     Если (const INodeTemplate* Template = INodeTemplateRegistry::Get().FindTemplate(AddedClassName))
593       Объявляет — const FTemplateNodeTransactionContext TransactionContext { Builder, Builder.GetBuildPageID(), &AddedNode };
594       Объявляет — const bool bHandled = Template->OnNodeAdded(TransactionContext, Transactor);
595       Если (bHandled)
597         Возвращает true
603 Объявляет — FGraphBuilder::FCreateNodeParams CreateNodeParams { .FrontendNode = AddedNode, .FrontendNodeClass = *NodeClass, .OwningFrontendGraph = OwningGraph, .OwningFrontendGraphClass = OwningGraphClass, .OwningAssetPath = DocInterface.GetAssetPathChecked() };
611 Объявляет — TUniquePtr<INode> NewNode = FGraphBuilder::CreateNode(CreateNodeParams);
613 Если (!NewNode.IsValid())
615   Вызывает UE_LOGF(LogMetaSound, Error, "Builder '%ls' failed to create and forward added node '%ls' to live update transactor.", *Builder.GetDebugName(), *AddedNode.Name.ToString())
616   Возвращает false
619 Вызывает Transactor.AddNode(AddedNode.GetID(), MoveTemp(NewNode))
620 Возвращает true
```

<a id="sym-680539"></a>

## UMetaSoundSourceBuilder::OnNodeConfigurationUpdated

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 624 · function

```
void UMetaSoundSourceBuilder::OnNodeConfigurationUpdated(int32 NodeIndex) const
```

AST · строки 624–724

```
626 Объявляет — using namespace Metasound::DynamicGraph;
628 Вызывает ExecuteAuditionableTransaction([this, NodeIndex](FDynamicOperatorTransactor& Transactor) { using namespace Metasound; using namespace Metasound::Frontend; const IMetaSoundDocumentInterface& DocInterface = Builder.GetConstDocumentInterfaceChecked(); const FMetasoundFrontendGraphClass& OwningGraphClass = DocInterface.GetConstDocument().RootGraph; const FMetasoundFrontendGraph& OwningGraph = GetConstTargetPageGraphChecked(); const FMetasoundFrontendNode& FrontendConfigNode = OwningGraph.Nodes[NodeIndex]; const FMetasoundFrontendClass* NodeClass = Builder.FindDependency(FrontendConfigNode.ClassID); checkf(NodeClass, TEXT("Node successfully configured on graph but document is missing associated dependency")); #if WITH_EDITOR if (NodeClass->Metadata.GetType() == EMetasoundFrontendClassType::Template) { const FMetasoundFrontendClassName& AddedClassName = NodeClass->Metadata.GetClassName(); if (const INodeTemplate* Template = INodeTemplateRegistry::Get().FindTemplate(AddedClassName)) { const FTemplateNodeTransactionContext TransactionContext { Builder, Builder.GetBuildPageID(), &FrontendConfigNode }; const bool bHandled = Template->OnNodeConfigurationUpdated(TransactionContext, Transactor); if (bHandled) { return true; } } } #endif // WITH_EDITOR FGraphBuilder::FCreateNodeParams ReplacementNodeParams { .FrontendNode = FrontendConfigNode, .FrontendNodeClass = *NodeClass, .OwningFrontendGraph = OwningGraph, .OwningFrontendGraphClass = OwningGraphClass, .OwningAssetPath = DocInterface.GetAssetPathChecked() }; TUniquePtr<INode> ConfiguredNode = FGraphBuilder::CreateNode(ReplacementNodeParams); if (!ConfiguredNode.IsValid()) { UE_LOGF(LogMetaSound, Error, "Builder '%ls' failed to create and forward reconfigured node '%ls' to live update transactor.", *Builder.GetDebugName(), *FrontendConfigNode.Name.ToString()); return false; } const bool bRemovedNode = Transactor.RemoveNode(FrontendConfigNode.GetID()); if (!bRemovedNode) { return false; } const bool bAddedNode = Transactor.AddNode(FrontendConfigNode.GetID(), MoveTemp(ConfiguredNode)); if (!bAddedNode) { return false; } // Removal and then readding the given node via the transactor indirectly: // a. Removes edges to the node, so they must be readded bool bEdgesAdded = true; { auto AddConnectedEdges = [&](const TArray<FMetasoundFrontendVertex>& InVertices) { for (const FMetasoundFrontendVertex& Input : InVertices) { TArray<const FMetasoundFrontendEdge*> Edges = Builder.FindEdges(FrontendConfigNode.GetID(), Input.VertexID); for (const FMetasoundFrontendEdge* Edge : Edges) { check(Edge); bEdgesAdded &= AddEdgeToTransactor(*Edge, Transactor); } } }; AddConnectedEdges(FrontendConfigNode.Interface.Inputs); AddConnectedEdges(FrontendConfigNode.Interface.Outputs); } // b. Removes literals, so they must be readded bool bLiteralsSet = true; for (const FMetasoundFrontendVertexLiteral& VertexLiteral : FrontendConfigNode.InputLiterals) { if (const FMetasoundFrontendVertex* Input = Builder.FindNodeInput(FrontendConfigNode.GetID(), VertexLiteral.VertexID)) { bLiteralsSet &= AddNodeInputLiteralToTransactor(FrontendConfigNode, *Input, VertexLiteral.Value, Transactor); } else { bLiteralsSet = false; } } return bEdgesAdded && bLiteralsSet; })
```

<a id="sym-680540"></a>

## UMetaSoundSourceBuilder::OnNodeConfigurationUpdated::__anonb74729fe0b02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 629 · function

```
UMetaSoundSourceBuilder::OnNodeConfigurationUpdated::__anonb74729fe0b02(FDynamicOperatorTransactor& Transactor)
```

Лямбда AST · строки 629–723

```
628 Захват лямбды — [this, NodeIndex]
630 Объявляет — using namespace Metasound;
631 Объявляет — using namespace Metasound::Frontend;
633 Объявляет — const IMetaSoundDocumentInterface& DocInterface = Builder.GetConstDocumentInterfaceChecked();
634 Объявляет — const FMetasoundFrontendGraphClass& OwningGraphClass = DocInterface.GetConstDocument().RootGraph;
635 Объявляет — const FMetasoundFrontendGraph& OwningGraph = GetConstTargetPageGraphChecked();
636 Объявляет — const FMetasoundFrontendNode& FrontendConfigNode = OwningGraph.Nodes[NodeIndex];
637 Объявляет — const FMetasoundFrontendClass* NodeClass = Builder.FindDependency(FrontendConfigNode.ClassID);
638 Вызывает checkf(NodeClass, TEXT("Node successfully configured on graph but document is missing associated dependency"))
640 Ветка препроцессора — #if WITH_EDITOR
641   Если (NodeClass->Metadata.GetType() == EMetasoundFrontendClassType::Template)
643     Объявляет — const FMetasoundFrontendClassName& AddedClassName = NodeClass->Metadata.GetClassName();
644     Если (const INodeTemplate* Template = INodeTemplateRegistry::Get().FindTemplate(AddedClassName))
646       Объявляет — const FTemplateNodeTransactionContext TransactionContext { Builder, Builder.GetBuildPageID(), &FrontendConfigNode };
647       Объявляет — const bool bHandled = Template->OnNodeConfigurationUpdated(TransactionContext, Transactor);
648       Если (bHandled)
650         Возвращает true
656 Объявляет — FGraphBuilder::FCreateNodeParams ReplacementNodeParams { .FrontendNode = FrontendConfigNode, .FrontendNodeClass = *NodeClass, .OwningFrontendGraph = OwningGraph, .OwningFrontendGraphClass = OwningGraphClass, .OwningAssetPath = DocInterface.GetAssetPathChecked() };
665 Объявляет — TUniquePtr<INode> ConfiguredNode = FGraphBuilder::CreateNode(ReplacementNodeParams);
666 Если (!ConfiguredNode.IsValid())
668   Вызывает UE_LOGF(LogMetaSound, Error, "Builder '%ls' failed to create and forward reconfigured node '%ls' to live update transactor.", *Builder.GetDebugName(), *FrontendConfigNode.Name.ToString())
672   Возвращает false
675 Объявляет — const bool bRemovedNode = Transactor.RemoveNode(FrontendConfigNode.GetID());
676 Если (!bRemovedNode)
678   Возвращает false
681 Объявляет — const bool bAddedNode = Transactor.AddNode(FrontendConfigNode.GetID(), MoveTemp(ConfiguredNode));
682 Если (!bAddedNode)
684   Возвращает false
689 Объявляет — bool bEdgesAdded = true;
691 Объявляет — auto AddConnectedEdges = [&](const TArray<FMetasoundFrontendVertex>& InVertices) { for (const FMetasoundFrontendVertex& Input : InVertices) { TArray<const FMetasoundFrontendEdge*> Edges = Builder.FindEdges(FrontendConfigNode.GetID(), Input.VertexID); for (const FMetasoundFrontendEdge* Edge : Edges) { check(Edge); bEdgesAdded &= AddEdgeToTransactor(*Edge, Transactor); } } };
704 Вызывает AddConnectedEdges(FrontendConfigNode.Interface.Inputs)
705 Вызывает AddConnectedEdges(FrontendConfigNode.Interface.Outputs)
709 Объявляет — bool bLiteralsSet = true;
710 Перебор — for (const FMetasoundFrontendVertexLiteral& VertexLiteral : FrontendConfigNode.InputLiterals)
712   Если (const FMetasoundFrontendVertex* Input = Builder.FindNodeInput(FrontendConfigNode.GetID(), VertexLiteral.VertexID))
714     Обновляет bLiteralsSet операцией &= с AddNodeInputLiteralToTransactor(FrontendConfigNode, *Input, VertexLiteral.Value, Transactor)
716   Иначе
718     Записывает в bLiteralsSet значение false
722 Возвращает bEdgesAdded && bLiteralsSet
```

<a id="sym-680541"></a>

## UMetaSoundSourceBuilder::OnNodeConfigurationUpdated::__anonb74729fe0b02::__anonb74729fe0c02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 692 · function

```
UMetaSoundSourceBuilder::OnNodeConfigurationUpdated::__anonb74729fe0b02::__anonb74729fe0c02(const TArray<FMetasoundFrontendVertex>& InVertices)
```

Лямбда AST · строки 692–702

```
691 Захват лямбды — [&]
693 Перебор — for (const FMetasoundFrontendVertex& Input : InVertices)
695   Объявляет — TArray<const FMetasoundFrontendEdge*> Edges = Builder.FindEdges(FrontendConfigNode.GetID(), Input.VertexID);
696   Перебор — for (const FMetasoundFrontendEdge* Edge : Edges)
698     Вызывает check(Edge)
699     Обновляет bEdgesAdded операцией &= с AddEdgeToTransactor(*Edge, Transactor)
```

<a id="sym-680542"></a>

## UMetaSoundSourceBuilder::OnNodeInputLiteralSet

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 726 · function

```
void UMetaSoundSourceBuilder::OnNodeInputLiteralSet(int32 NodeIndex,int32 VertexIndex,int32 LiteralIndex) const
```

AST · строки 726–743

```
728 Объявляет — using namespace Metasound::DynamicGraph;
730 Объявляет — const FMetasoundFrontendNode& Node = GetConstTargetPageGraphChecked().Nodes[NodeIndex];
731 Объявляет — const FMetasoundFrontendVertex& Input = Node.Interface.Inputs[VertexIndex];
735 Если (!Builder.IsNodeInputConnected(Node.GetID(), Input.VertexID))
737   Вызывает ExecuteAuditionableTransaction([this, &Node, &Input, &LiteralIndex](FDynamicOperatorTransactor& Transactor) { const FMetasoundFrontendLiteral& InputDefault = Node.InputLiterals[LiteralIndex].Value; return AddNodeInputLiteralToTransactor(Node, Input, InputDefault, Transactor); })
```

<a id="sym-680543"></a>

## UMetaSoundSourceBuilder::OnNodeInputLiteralSet::__anonb74729fe0d02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 738 · function

```
UMetaSoundSourceBuilder::OnNodeInputLiteralSet::__anonb74729fe0d02(FDynamicOperatorTransactor& Transactor)
```

Лямбда AST · строки 738–741

```
737 Захват лямбды — [this, &Node, &Input, &LiteralIndex]
739 Объявляет — const FMetasoundFrontendLiteral& InputDefault = Node.InputLiterals[LiteralIndex].Value;
740 Возвращает AddNodeInputLiteralToTransactor(Node, Input, InputDefault, Transactor)
```

<a id="sym-680544"></a>

## UMetaSoundSourceBuilder::OnOutputAdded

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 745 · function

```
void UMetaSoundSourceBuilder::OnOutputAdded(int32 OutputIndex) const
```

AST · строки 745–760

```
747 Объявляет — using namespace Metasound::DynamicGraph;
749 Вызывает ExecuteAuditionableTransaction([this, OutputIndex](FDynamicOperatorTransactor& Transactor) { using namespace Metasound::Frontend; const FMetasoundFrontendDocument& Doc = Builder.GetConstDocumentChecked(); const FMetasoundFrontendGraphClass& GraphClass = Doc.RootGraph; const FMetasoundFrontendClassOutput& NewOutput = GraphClass.GetDefaultInterface().Outputs[OutputIndex]; Transactor.AddOutputDataSource(NewOutput.NodeID, NewOutput.Name); return true; })
```

<a id="sym-680545"></a>

## UMetaSoundSourceBuilder::OnOutputAdded::__anonb74729fe0e02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 750 · function

```
UMetaSoundSourceBuilder::OnOutputAdded::__anonb74729fe0e02(FDynamicOperatorTransactor& Transactor)
```

Лямбда AST · строки 750–759

```
749 Захват лямбды — [this, OutputIndex]
751 Объявляет — using namespace Metasound::Frontend;
753 Объявляет — const FMetasoundFrontendDocument& Doc = Builder.GetConstDocumentChecked();
754 Объявляет — const FMetasoundFrontendGraphClass& GraphClass = Doc.RootGraph;
755 Объявляет — const FMetasoundFrontendClassOutput& NewOutput = GraphClass.GetDefaultInterface().Outputs[OutputIndex];
757 Вызывает Transactor.AddOutputDataSource(NewOutput.NodeID, NewOutput.Name)
758 Возвращает true
```

<a id="sym-680546"></a>

## UMetaSoundSourceBuilder::OnPageAdded

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 762 · function

```
void UMetaSoundSourceBuilder::OnPageAdded(const Metasound::Frontend::FDocumentMutatePageArgs & InArgs)
```

AST · строки 762–768

```
764 Объявляет — using namespace Metasound::Frontend;
766 Объявляет — FDocumentModifyDelegates& DocDelegates = Builder.GetDocumentDelegates();
767 Вызывает InitTargetPageDelegates(DocDelegates)
```

<a id="sym-680547"></a>

## UMetaSoundSourceBuilder::OnRemovingPage

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 770 · function

```
void UMetaSoundSourceBuilder::OnRemovingPage(const Metasound::Frontend::FDocumentMutatePageArgs & InArgs)
```

AST · строки 770–776

```
772 Объявляет — using namespace Metasound::Frontend;
774 Объявляет — FDocumentModifyDelegates& DocDelegates = Builder.GetDocumentDelegates();
775 Вызывает InitTargetPageDelegates(DocDelegates)
```

<a id="sym-680548"></a>

## UMetaSoundSourceBuilder::OnRemoveSwappingEdge

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 778 · function

```
void UMetaSoundSourceBuilder::OnRemoveSwappingEdge(int32 SwapIndex,int32 LastIndex) const
```

AST · строки 778–859

```
780 Объявляет — using namespace Metasound::DynamicGraph;
782 Объявляет — const FMetasoundFrontendEdge& EdgeBeingRemoved = GetConstTargetPageGraphChecked().Edges[SwapIndex];
783 Вызывает ExecuteAuditionableTransaction([this, EdgeBeingRemoved](FDynamicOperatorTransactor& Transactor) { using namespace Metasound; using namespace Metasound::Engine; using namespace Metasound::Frontend; const FMetaSoundFrontendDocumentBuilder& DocBuilder = GetConstBuilder(); const FMetasoundFrontendVertex* FromNodeOutput = DocBuilder.FindNodeOutput(EdgeBeingRemoved.FromNodeID, EdgeBeingRemoved.FromVertexID); const FMetasoundFrontendVertex* ToNodeInput = DocBuilder.FindNodeInput(EdgeBeingRemoved.ToNodeID, EdgeBeingRemoved.ToVertexID); if (FromNodeOutput && ToNodeInput) { #if WITH_EDITOR const FMetasoundFrontendNode* ToNode = DocBuilder.FindNode(EdgeBeingRemoved.ToNodeID); const FMetasoundFrontendNode* FromNode = DocBuilder.FindNode(EdgeBeingRemoved.FromNodeID); if (ToNode && FromNode) { const FMetasoundFrontendClass* ToNodeClass = DocBuilder.FindDependency(ToNode->ClassID); const FMetasoundFrontendClass* FromNodeClass = DocBuilder.FindDependency(FromNode->ClassID); // Adding edge to a template node can be safely ignored as template nodes are processed out. // Once template node is connected as a source however, then the given edge can be processed accordingly. if (ToNodeClass->Metadata.GetType() == EMetasoundFrontendClassType::Template) { return true; } if (FromNodeClass->Metadata.GetType() == EMetasoundFrontendClassType::Template) { auto FindNodeInputDefault = [this](const FGuid& InToNodeID, const FName InputName) { return BuilderSubsystemPrivate::TryResolveNodeInputDefault(Builder, InToNodeID, InputName); }; const FTemplateNodeEdgeRemoveTransactionContext TransactionContext { FTemplateNodeEdgeTransactionContext { .Builder = DocBuilder, .PageID = DocBuilder.GetBuildPageID(), .FromNode = FromNode, .FromOutput = FromNodeOutput, .ToNode = ToNode, .ToInput = ToNodeInput, }, FindNodeInputDefault }; const FMetasoundFrontendClassName& FromClassName = FromNodeClass->Metadata.GetClassName(); if (const INodeTemplate* Template = INodeTemplateRegistry::Get().FindTemplate(FromClassName)) { const bool bHandled = Template->OnRemoveSwappingEdge(TransactionContext, Transactor); if (bHandled) { return true; } } } } #endif // WITH_EDITOR const FMetasoundFrontendLiteral* InputDefault = BuilderSubsystemPrivate::TryResolveNodeInputDefault(Builder, EdgeBeingRemoved.ToNodeID, ToNodeInput->Name); if (ensureAlwaysMsgf(InputDefault, TEXT("Could not dynamically assign default literal upon removing edge: literal should be assigned by either the frontend document's input or the class definition"))) { Transactor.RemoveDataEdge( EdgeBeingRemoved.FromNodeID, FromNodeOutput->Name, EdgeBeingRemoved.ToNodeID, ToNodeInput->Name, InputDefault->ToLiteral(ToNodeInput->TypeName), &FMetaSoundFrontendDocumentBuilder::CreateDataReference); return true; } } return false; })
```

<a id="sym-680549"></a>

## UMetaSoundSourceBuilder::OnRemoveSwappingEdge::__anonb74729fe0f02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 784 · function

```
UMetaSoundSourceBuilder::OnRemoveSwappingEdge::__anonb74729fe0f02(FDynamicOperatorTransactor& Transactor)
```

Лямбда AST · строки 784–858

```
783 Захват лямбды — [this, EdgeBeingRemoved]
785 Объявляет — using namespace Metasound;
786 Объявляет — using namespace Metasound::Engine;
787 Объявляет — using namespace Metasound::Frontend;
789 Объявляет — const FMetaSoundFrontendDocumentBuilder& DocBuilder = GetConstBuilder();
790 Объявляет — const FMetasoundFrontendVertex* FromNodeOutput = DocBuilder.FindNodeOutput(EdgeBeingRemoved.FromNodeID, EdgeBeingRemoved.FromVertexID);
791 Объявляет — const FMetasoundFrontendVertex* ToNodeInput = DocBuilder.FindNodeInput(EdgeBeingRemoved.ToNodeID, EdgeBeingRemoved.ToVertexID);
792 Если (FromNodeOutput && ToNodeInput)
794   Ветка препроцессора — #if WITH_EDITOR
795     Объявляет — const FMetasoundFrontendNode* ToNode = DocBuilder.FindNode(EdgeBeingRemoved.ToNodeID);
796     Объявляет — const FMetasoundFrontendNode* FromNode = DocBuilder.FindNode(EdgeBeingRemoved.FromNodeID);
797     Если (ToNode && FromNode)
799       Объявляет — const FMetasoundFrontendClass* ToNodeClass = DocBuilder.FindDependency(ToNode->ClassID);
800       Объявляет — const FMetasoundFrontendClass* FromNodeClass = DocBuilder.FindDependency(FromNode->ClassID);
804       Если (ToNodeClass->Metadata.GetType() == EMetasoundFrontendClassType::Template)
806         Возвращает true
809       Если (FromNodeClass->Metadata.GetType() == EMetasoundFrontendClassType::Template)
811         Объявляет — auto FindNodeInputDefault = [this](const FGuid& InToNodeID, const FName InputName) { return BuilderSubsystemPrivate::TryResolveNodeInputDefault(Builder, InToNodeID, InputName); };
816         Объявляет — const FTemplateNodeEdgeRemoveTransactionContext TransactionContext { FTemplateNodeEdgeTransactionContext { .Builder = DocBuilder, .PageID = DocBuilder.GetBuildPageID(), .FromNode = FromNode, .FromOutput = FromNodeOutput, .ToNode = ToNode, .ToInput = ToNodeInput, }, FindNodeInputDefault };
830         Объявляет — const FMetasoundFrontendClassName& FromClassName = FromNodeClass->Metadata.GetClassName();
831         Если (const INodeTemplate* Template = INodeTemplateRegistry::Get().FindTemplate(FromClassName))
833           Объявляет — const bool bHandled = Template->OnRemoveSwappingEdge(TransactionContext, Transactor);
834           Если (bHandled)
836             Возвращает true
843   Объявляет — const FMetasoundFrontendLiteral* InputDefault = BuilderSubsystemPrivate::TryResolveNodeInputDefault(Builder, EdgeBeingRemoved.ToNodeID, ToNodeInput->Name);
844   Если (ensureAlwaysMsgf(InputDefault, TEXT("Could not dynamically assign default literal upon removing edge: literal should be assigned by either the frontend document's input or the class definition")))
846     Вызывает Transactor.RemoveDataEdge( EdgeBeingRemoved.FromNodeID, FromNodeOutput->Name, EdgeBeingRemoved.ToNodeID, ToNodeInput->Name, InputDefault->ToLiteral(ToNodeInput->TypeName), &FMetaSoundFrontendDocumentBuilder::CreateDataReference)
853     Возвращает true
857 Возвращает false
```

<a id="sym-680550"></a>

## UMetaSoundSourceBuilder::OnRemoveSwappingEdge::__anonb74729fe0f02::__anonb74729fe1002

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 812 · function

```
UMetaSoundSourceBuilder::OnRemoveSwappingEdge::__anonb74729fe0f02::__anonb74729fe1002(const FGuid& InToNodeID, const FName InputName)
```

Лямбда AST · строки 812–814

```
811 Захват лямбды — [this]
813 Возвращает BuilderSubsystemPrivate::TryResolveNodeInputDefault(Builder, InToNodeID, InputName)
```

<a id="sym-680551"></a>

## UMetaSoundSourceBuilder::OnRemovingAssetReference

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 861 · function

```
void UMetaSoundSourceBuilder::OnRemovingAssetReference(TScriptInterface<IMetaSoundDocumentInterface> DocInterface)
```

AST · строки 861–871

```
863 Объявляет — using namespace Metasound::Frontend;
865 Вызывает check(DocInterface.GetObject())
866 Объявляет — UMetaSoundSource& Source = GetMetaSoundSource();
867 Вызывает Source.ReferencedAssetClassObjects.Remove(DocInterface.GetObject())
869 Объявляет — const FNodeRegistryKey RegistryKey(DocInterface->GetConstDocument().RootGraph);
870 Вызывает Source.ReferencedAssetClassKeys.Remove(RegistryKey.ToString())
```

<a id="sym-680552"></a>

## UMetaSoundSourceBuilder::OnRemovingInput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 873 · function

```
void UMetaSoundSourceBuilder::OnRemovingInput(int32 InputIndex)
```

AST · строки 873–910

```
875 Объявляет — using namespace Metasound::DynamicGraph;
877 Объявляет — const FMetasoundFrontendDocument& Doc = Builder.GetConstDocumentChecked();
878 Объявляет — const FMetasoundFrontendGraphClass& GraphClass = Doc.RootGraph;
879 Объявляет — const FMetasoundFrontendClassInput& InputBeingRemoved = GraphClass.GetDefaultInterface().Inputs[InputIndex];
881 Объявляет — UMetaSoundSource& Source = GetMetaSoundSource();
882 Вызывает Source.RuntimeInputData.InputMap.Remove(InputBeingRemoved.Name)
884 Вызывает ExecuteAuditionableTransaction([this, InputIndex, &InputBeingRemoved](FDynamicOperatorTransactor& Transactor) { using namespace Metasound; using namespace Metasound::Frontend; Transactor.RemoveInputDataDestination(InputBeingRemoved.Name); for (uint64 AudioComponentID : LiveComponentIDs) { if (UAudioComponent* AudioComponent = UAudioComponent::GetAudioComponentFromID(AudioComponentID)) { if (FAudioDevice* AudioDevice = AudioComponent->GetAudioDevice()) { AudioDevice->SendCommandToActiveSounds(AudioComponentID, [InputRemoved = InputBeingRemoved.Name](FActiveSound& ActiveSound) { if (FMetaSoundParameterTransmitter* Transmitter = static_cast<FMetaSoundParameterTransmitter*>(ActiveSound.GetTransmitter())) { Transmitter->RemoveAvailableParameter(InputRemoved); } }); } } } return true; })
```

<a id="sym-680553"></a>

## UMetaSoundSourceBuilder::OnRemovingInput::__anonb74729fe1102

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 885 · function

```
UMetaSoundSourceBuilder::OnRemovingInput::__anonb74729fe1102(FDynamicOperatorTransactor& Transactor)
```

Лямбда AST · строки 885–909

```
884 Захват лямбды — [this, InputIndex, &InputBeingRemoved]
886 Объявляет — using namespace Metasound;
887 Объявляет — using namespace Metasound::Frontend;
889 Вызывает Transactor.RemoveInputDataDestination(InputBeingRemoved.Name)
891 Перебор — for (uint64 AudioComponentID : LiveComponentIDs)
893   Если (UAudioComponent* AudioComponent = UAudioComponent::GetAudioComponentFromID(AudioComponentID))
895     Если (FAudioDevice* AudioDevice = AudioComponent->GetAudioDevice())
897       Вызывает AudioDevice->SendCommandToActiveSounds(AudioComponentID, [InputRemoved = InputBeingRemoved.Name](FActiveSound& ActiveSound) { if (FMetaSoundParameterTransmitter* Transmitter = static_cast<FMetaSoundParameterTransmitter*>(ActiveSound.GetTransmitter())) { Transmitter->RemoveAvailableParameter(InputRemoved); } })
908 Возвращает true
```

<a id="sym-680554"></a>

## UMetaSoundSourceBuilder::OnRemovingInput::__anonb74729fe1102::__anonb74729fe1202

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 898 · function

```
UMetaSoundSourceBuilder::OnRemovingInput::__anonb74729fe1102::__anonb74729fe1202(FActiveSound& ActiveSound)
```

Лямбда AST · строки 898–903

```
897 Захват лямбды — [InputRemoved = InputBeingRemoved.Name]
899 Если (FMetaSoundParameterTransmitter* Transmitter = static_cast<FMetaSoundParameterTransmitter*>(ActiveSound.GetTransmitter()))
901   Вызывает Transmitter->RemoveAvailableParameter(InputRemoved)
```

<a id="sym-680555"></a>

## UMetaSoundSourceBuilder::OnRemoveSwappingNode

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 912 · function

```
void UMetaSoundSourceBuilder::OnRemoveSwappingNode(int32 SwapIndex,int32 LastIndex) const
```

AST · строки 912–948

```
914 Объявляет — using namespace Metasound::DynamicGraph;
919 Вызывает ExecuteAuditionableTransaction([this, SwapIndex](FDynamicOperatorTransactor& Transactor) { using namespace Metasound::Frontend; const FMetasoundFrontendNode& NodeBeingRemoved = GetConstTargetPageGraphChecked().Nodes[SwapIndex]; #if WITH_EDITOR const FMetasoundFrontendClass* RemovingNodeClass = Builder.FindDependency(NodeBeingRemoved.ClassID); checkf(RemovingNodeClass, TEXT("Node to be removed from frontend graph is missing associated dependency")); if (RemovingNodeClass->Metadata.GetType() == EMetasoundFrontendClassType::Template) { const FMetasoundFrontendClassName& RemovingClassName = RemovingNodeClass->Metadata.GetClassName(); if (const INodeTemplate* Template = INodeTemplateRegistry::Get().FindTemplate(RemovingClassName)) { const FMetaSoundFrontendDocumentBuilder& DocBuilder = GetConstBuilder(); const FTemplateNodeTransactionContext TransactionContext { DocBuilder, DocBuilder.GetBuildPageID(), &NodeBeingRemoved }; const bool bHandled = Template->OnRemoveSwappingNode(TransactionContext, Transactor); if (bHandled) { return true; } } } #endif // WITH_EDITOR const FGuid& NodeID = NodeBeingRemoved.GetID(); Transactor.RemoveNode(NodeID); return true; })
```

<a id="sym-680556"></a>

## UMetaSoundSourceBuilder::OnRemoveSwappingNode::__anonb74729fe1302

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 920 · function

```
UMetaSoundSourceBuilder::OnRemoveSwappingNode::__anonb74729fe1302(FDynamicOperatorTransactor& Transactor)
```

Лямбда AST · строки 920–947

```
919 Захват лямбды — [this, SwapIndex]
921 Объявляет — using namespace Metasound::Frontend;
923 Объявляет — const FMetasoundFrontendNode& NodeBeingRemoved = GetConstTargetPageGraphChecked().Nodes[SwapIndex];
925 Ветка препроцессора — #if WITH_EDITOR
926   Объявляет — const FMetasoundFrontendClass* RemovingNodeClass = Builder.FindDependency(NodeBeingRemoved.ClassID);
927   Вызывает checkf(RemovingNodeClass, TEXT("Node to be removed from frontend graph is missing associated dependency"))
928   Если (RemovingNodeClass->Metadata.GetType() == EMetasoundFrontendClassType::Template)
930     Объявляет — const FMetasoundFrontendClassName& RemovingClassName = RemovingNodeClass->Metadata.GetClassName();
931     Если (const INodeTemplate* Template = INodeTemplateRegistry::Get().FindTemplate(RemovingClassName))
933       Объявляет — const FMetaSoundFrontendDocumentBuilder& DocBuilder = GetConstBuilder();
934       Объявляет — const FTemplateNodeTransactionContext TransactionContext { DocBuilder, DocBuilder.GetBuildPageID(), &NodeBeingRemoved };
935       Объявляет — const bool bHandled = Template->OnRemoveSwappingNode(TransactionContext, Transactor);
936       Если (bHandled)
938         Возвращает true
944 Объявляет — const FGuid& NodeID = NodeBeingRemoved.GetID();
945 Вызывает Transactor.RemoveNode(NodeID)
946 Возвращает true
```

<a id="sym-680557"></a>

## UMetaSoundSourceBuilder::OnRemovingNodeInputLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 950 · function

```
void UMetaSoundSourceBuilder::OnRemovingNodeInputLiteral(int32 NodeIndex,int32 VertexIndex,int32 LiteralIndex) const
```

AST · строки 950–980

```
952 Объявляет — using namespace Metasound::DynamicGraph;
954 Объявляет — const TArray<FMetasoundFrontendNode>& Nodes = GetConstTargetPageGraphChecked().Nodes;
955 Объявляет — const FMetasoundFrontendNode& Node = Nodes[NodeIndex];
956 Объявляет — const FMetasoundFrontendVertex& Input = Node.Interface.Inputs[VertexIndex];
959 Если (!Builder.IsNodeInputConnected(Node.GetID(), Input.VertexID))
961   Вызывает ExecuteAuditionableTransaction([this, &Node, &Input, &NodeIndex, &VertexIndex, &LiteralIndex](FDynamicOperatorTransactor& Transactor) { using namespace Metasound; using namespace Metasound::Engine; using namespace Metasound::Frontend; const FMetasoundFrontendLiteral* InputDefault = BuilderSubsystemPrivate::TryResolveNodeInputDefault(Builder, Node.GetID(), Input.Name); if (ensureAlwaysMsgf(InputDefault, TEXT("Could not dynamically assign default literal from class definition upon removing input '%s' literal: " "document's dependency entry invalid and has no default assigned"), *Input.Name.ToString())) { Transactor.SetValue(Node.GetID(), Input.Name, InputDefault->ToLiteral(Input.TypeName), &FMetaSoundFrontendDocumentBuilder::CreateDataReference); return true; } return false; })
```

<a id="sym-680558"></a>

## UMetaSoundSourceBuilder::OnRemovingNodeInputLiteral::__anonb74729fe1402

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 962 · function

```
UMetaSoundSourceBuilder::OnRemovingNodeInputLiteral::__anonb74729fe1402(FDynamicOperatorTransactor& Transactor)
```

Лямбда AST · строки 962–978

```
961 Захват лямбды — [this, &Node, &Input, &NodeIndex, &VertexIndex, &LiteralIndex]
963 Объявляет — using namespace Metasound;
964 Объявляет — using namespace Metasound::Engine;
965 Объявляет — using namespace Metasound::Frontend;
967 Объявляет — const FMetasoundFrontendLiteral* InputDefault = BuilderSubsystemPrivate::TryResolveNodeInputDefault(Builder, Node.GetID(), Input.Name);
968 Если (ensureAlwaysMsgf(InputDefault, TEXT("Could not dynamically assign default literal from class definition upon removing input '%s' literal: " "document's dependency entry invalid and has no default assigned"), *Input.Name.ToString()))
973   Вызывает Transactor.SetValue(Node.GetID(), Input.Name, InputDefault->ToLiteral(Input.TypeName), &FMetaSoundFrontendDocumentBuilder::CreateDataReference)
974   Возвращает true
977 Возвращает false
```

<a id="sym-680559"></a>

## UMetaSoundSourceBuilder::OnRemovingOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 982 · function

```
void UMetaSoundSourceBuilder::OnRemovingOutput(int32 OutputIndex) const
```

AST · строки 982–997

```
984 Объявляет — using namespace Metasound::DynamicGraph;
986 Вызывает ExecuteAuditionableTransaction([this, OutputIndex](FDynamicOperatorTransactor& Transactor) { using namespace Metasound::Frontend; const FMetasoundFrontendDocument& Doc = Builder.GetConstDocumentChecked(); const FMetasoundFrontendGraphClass& GraphClass = Doc.RootGraph; const FMetasoundFrontendClassOutput& OutputBeingRemoved = GraphClass.GetDefaultInterface().Outputs[OutputIndex]; Transactor.RemoveOutputDataSource(OutputBeingRemoved.Name); return true; })
```

<a id="sym-680560"></a>

## UMetaSoundSourceBuilder::OnRemovingOutput::__anonb74729fe1502

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 987 · function

```
UMetaSoundSourceBuilder::OnRemovingOutput::__anonb74729fe1502(FDynamicOperatorTransactor& Transactor)
```

Лямбда AST · строки 987–996

```
986 Захват лямбды — [this, OutputIndex]
988 Объявляет — using namespace Metasound::Frontend;
990 Объявляет — const FMetasoundFrontendDocument& Doc = Builder.GetConstDocumentChecked();
991 Объявляет — const FMetasoundFrontendGraphClass& GraphClass = Doc.RootGraph;
992 Объявляет — const FMetasoundFrontendClassOutput& OutputBeingRemoved = GraphClass.GetDefaultInterface().Outputs[OutputIndex];
994 Вызывает Transactor.RemoveOutputDataSource(OutputBeingRemoved.Name)
995 Возвращает true
```

<a id="sym-680561"></a>

## UMetaSoundSourceBuilder::SetBlockRateOverride

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 999 · function

```
void UMetaSoundSourceBuilder::SetBlockRateOverride(float BlockRate)
```

AST · строки 999–1004

```
1001 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1002   Записывает в GetMetaSoundSource().BlockRateOverride.Default значение BlockRate
```

<a id="sym-680562"></a>

## UMetaSoundSourceBuilder::SetFormat

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 1006 · function

```
void UMetaSoundSourceBuilder::SetFormat(EMetaSoundOutputAudioFormat OutputFormat,EMetaSoundBuilderResult & OutResult)
```

AST · строки 1006–1048

```
1008 Объявляет — using namespace Metasound::Engine;
1009 Объявляет — using namespace Metasound::Frontend;
1012 Вызывает Builder.SetTemplate({ })
1013 Вызывает Builder.ConfigureDocument()
1015 Объявляет — const FOutputAudioFormatInfoMap& FormatMap = GetOutputAudioFormatInfo();
1019 Объявляет — TArray<FMetasoundFrontendVersion> OutputFormatsToAdd;
1020 Если (const FOutputAudioFormatInfo* FormatInfo = FormatMap.Find(OutputFormat))
1022   Вызывает OutputFormatsToAdd.Add(FormatInfo->InterfaceVersion)
1025 Объявляет — TArray<FMetasoundFrontendVersion> OutputFormatsToRemove;
1027 Объявляет — const FMetasoundFrontendDocument& Document = GetConstBuilder().GetConstDocumentChecked();
1028 Перебор — for (const FOutputAudioFormatInfoPair& Pair : FormatMap)
1030   Объявляет — const FMetasoundFrontendVersion& FormatVersion = Pair.Value.InterfaceVersion;
1031   Если (Document.Interfaces.Contains(FormatVersion))
1033     Если (!OutputFormatsToAdd.Contains(FormatVersion))
1035       Вызывает OutputFormatsToRemove.Add(FormatVersion)
1040 Объявляет — FModifyInterfaceOptions Options(OutputFormatsToRemove, OutputFormatsToAdd);
1042 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1043   Записывает в Options.bSetDefaultNodeLocations значение true
1046 Объявляет — const bool bSuccess = Builder.ModifyInterfaces(MoveTemp(Options));
1047 Записывает в OutResult значение bSuccess ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
```

<a id="sym-680563"></a>

## UMetaSoundSourceBuilder::SetPlatformBlockRateOverride

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 1051 · function

```
void UMetaSoundSourceBuilder::SetPlatformBlockRateOverride(const FPerPlatformFloat & PlatformBlockRate)
```

AST · строки 1051–1054

```
1053 Записывает в GetMetaSoundSource().BlockRateOverride значение PlatformBlockRate
```

<a id="sym-680564"></a>

## UMetaSoundSourceBuilder::SetPlatformSampleRateOverride

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 1056 · function

```
void UMetaSoundSourceBuilder::SetPlatformSampleRateOverride(const FPerPlatformInt & PlatformSampleRate)
```

AST · строки 1056–1059

```
1058 Записывает в GetMetaSoundSource().SampleRateOverride значение PlatformSampleRate
```

<a id="sym-680565"></a>

## UMetaSoundSourceBuilder::SetQuality

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 1062 · function

```
void UMetaSoundSourceBuilder::SetQuality(FName Quality)
```

AST · строки 1062–1067

```
1064 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1065   Записывает в GetMetaSoundSource().QualitySetting значение Quality
```

<a id="sym-680566"></a>

## UMetaSoundSourceBuilder::SetSampleRateOverride

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 1069 · function

```
void UMetaSoundSourceBuilder::SetSampleRateOverride(int32 SampleRate)
```

AST · строки 1069–1074

```
1071 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1072   Записывает в GetMetaSoundSource().SampleRateOverride.Default значение SampleRate
```

<a id="sym-680567"></a>

## UMetaSoundBuilderSubsystem::CreatePatchBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 1076 · function

```
UMetaSoundPatchBuilder * UMetaSoundBuilderSubsystem::CreatePatchBuilder(FName BuilderName,EMetaSoundBuilderResult & OutResult)
```

AST · строки 1076–1083

```
1078 Объявляет — using namespace Metasound::Engine;
1080 Записывает в OutResult значение EMetaSoundBuilderResult::Succeeded
1081 Объявляет — UMetaSoundPatchBuilder& NewBuilder = FDocumentBuilderRegistry::GetChecked().CreateTransientBuilder<UMetaSoundPatchBuilder>(BuilderName);
1082 Возвращает &NewBuilder
```

<a id="sym-680568"></a>

## UMetaSoundBuilderSubsystem::CreateSourceBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 1085 · function

```
UMetaSoundSourceBuilder * UMetaSoundBuilderSubsystem::CreateSourceBuilder(FName BuilderName,FMetaSoundBuilderNodeOutputHandle & OnPlayNodeOutput,FMetaSoundBuilderNodeInputHandle & OnFinishedNodeInput,TArray<FMetaSoundBuilderNodeInputHandle> & AudioOutNodeInputs,EMetaSoundBuilderResult & OutResult,EMetaSoundOutputAudioFormat OutputFormat,bool bIsOneShot)
```

AST · строки 1085–1191

```
1094 Объявляет — using namespace Metasound::Engine;
1095 Объявляет — using namespace Metasound::Engine::BuilderSubsystemPrivate;
1096 Объявляет — using namespace Metasound::Frontend;
1098 Записывает в OnPlayNodeOutput значение { }
1099 Записывает в OnFinishedNodeInput значение { }
1100 Вызывает AudioOutNodeInputs.Reset()
1102 Объявляет — UMetaSoundSourceBuilder& NewBuilder = FDocumentBuilderRegistry::GetChecked().CreateTransientBuilder<UMetaSoundSourceBuilder>(BuilderName);
1103 Записывает в OutResult значение EMetaSoundBuilderResult::Succeeded
1104 Если (OutputFormat != EMetaSoundOutputAudioFormat::Mono)
1106   Вызывает NewBuilder.SetFormat(OutputFormat, OutResult)
1109 Если (OutResult == EMetaSoundBuilderResult::Succeeded)
1111   Объявляет — TArray<FMetaSoundNodeHandle> AudioOutputNodes;
1112   Если (const Metasound::Engine::FOutputAudioFormatInfoPair* FormatInfo = NewBuilder.FindOutputAudioFormatInfo())
1114     Записывает в AudioOutputNodes значение NewBuilder.FindInterfaceOutputNodes(FormatInfo->Value.InterfaceVersion.Name, OutResult)
1116   Иначе
1118     Записывает в OutResult значение EMetaSoundBuilderResult::Failed
1121   Если (OutResult == EMetaSoundBuilderResult::Succeeded)
1123     Вызывает Algo::Transform(AudioOutputNodes, AudioOutNodeInputs, [&NewBuilder, &BuilderName](const FMetaSoundNodeHandle& AudioOutputNode) -> FMetaSoundBuilderNodeInputHandle { EMetaSoundBuilderResult Result; TArray<FMetaSoundBuilderNodeInputHandle> Inputs = NewBuilder.FindNodeInputs(AudioOutputNode, Result); if (!Inputs.IsEmpty()) { return Inputs.Last(); } UE_LOGF(LogMetaSound, Error, "Builder '%ls' Creation Error: Failed to find expected audio output node input vertex. Returned vertices set may be incomplete.", *BuilderName.ToString()); return { }; })
1136   Иначе
1138     Вызывает UE_LOGF(LogMetaSound, Error, "Builder '%ls' Creation Error: Failed to find expected audio output format and/or associated output nodes.", *BuilderName.ToString())
1139     Возвращает nullptr
1142 Иначе
1144   Вызывает UE_LOGF(LogMetaSound, Error, "Builder '%ls' Creation Error: Failed to set output format when initializing.", *BuilderName.ToString())
1145   Возвращает nullptr
1149 Объявляет — FMetaSoundNodeHandle OnPlayNode = NewBuilder.FindGraphInputNode(SourceInterface::Inputs::OnPlay, OutResult);
1150 Если (OutResult == EMetaSoundBuilderResult::Failed)
1152   Вызывает UE_LOGF(LogMetaSound, Error, "Builder '%ls' Creation Error: Failed to add required interface '%ls' when attempting to create MetaSound Source Builder", *BuilderName.ToString(), * SourceInterface::GetVersion().ToString())
1153   Возвращает nullptr
1156 Объявляет — TArray<FMetaSoundBuilderNodeOutputHandle> Outputs = NewBuilder.FindNodeOutputs(OnPlayNode, OutResult);
1157 Если (OutResult == EMetaSoundBuilderResult::Failed)
1159   Вызывает UE_LOGF(LogMetaSound, Error, "Builder '%ls' Creation Error: Failed to find output vertex for 'OnPlay' input node when attempting to create MetaSound Source Builder", *BuilderName.ToString())
1160   Возвращает nullptr
1163 Вызывает check(!Outputs.IsEmpty())
1164 Записывает в OnPlayNodeOutput значение Outputs.Last()
1167 Если (bIsOneShot)
1169   Объявляет — FMetaSoundNodeHandle OnFinishedNode = NewBuilder.FindGraphOutputNode(SourceOneShotInterface::Outputs::OnFinished, OutResult);
1170   Если (OutResult == EMetaSoundBuilderResult::Failed)
1172     Вызывает UE_LOGF(LogMetaSound, Error, "Builder '%ls' Creation Error: Failed to add '%ls' interface; interface definition may not be registered.", *BuilderName.ToString(), *SourceOneShotInterface::GetVersion().ToString())
1175   Объявляет — TArray<FMetaSoundBuilderNodeInputHandle> Inputs = NewBuilder.FindNodeInputs(OnFinishedNode, OutResult);
1176   Если (OutResult == EMetaSoundBuilderResult::Failed)
1178     Вызывает UE_LOGF(LogMetaSound, Error, "Builder '%ls' Creation Error: Failed to find input vertex for 'OnFinished' output node when attempting to create MetaSound Source Builder", *BuilderName.ToString())
1179     Возвращает nullptr
1182   Вызывает check(!Inputs.IsEmpty())
1183   Записывает в OnFinishedNodeInput значение Inputs.Last()
1185 Иначе
1187   Вызывает NewBuilder.RemoveInterface(SourceOneShotInterface::GetVersion().Name, OutResult)
1190 Возвращает &NewBuilder
```

<a id="sym-680569"></a>

## UMetaSoundBuilderSubsystem::CreateSourceBuilder::__anonb74729fe1602

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 1124 · function

```
FMetaSoundBuilderNodeInputHandle UMetaSoundBuilderSubsystem::CreateSourceBuilder::__anonb74729fe1602(const FMetaSoundNodeHandle& AudioOutputNode)
```

Лямбда AST · строки 1124–1134

```
1123 Захват лямбды — [&NewBuilder, &BuilderName]
1125 Объявляет — EMetaSoundBuilderResult Result;
1126 Объявляет — TArray<FMetaSoundBuilderNodeInputHandle> Inputs = NewBuilder.FindNodeInputs(AudioOutputNode, Result);
1127 Если (!Inputs.IsEmpty())
1129   Возвращает Inputs.Last()
1132 Вызывает UE_LOGF(LogMetaSound, Error, "Builder '%ls' Creation Error: Failed to find expected audio output node input vertex. Returned vertices set may be incomplete.", *BuilderName.ToString())
1133 Возвращает { }
```

<a id="sym-680570"></a>

## UMetaSoundBuilderSubsystem::CreatePatchPresetBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 1193 · function

```
UMetaSoundPatchBuilder * UMetaSoundBuilderSubsystem::CreatePatchPresetBuilder(FName BuilderName,const TScriptInterface<IMetaSoundDocumentInterface> & ReferencedNodeClass,EMetaSoundBuilderResult & OutResult)
```

AST · строки 1193–1206

```
1195 Объявляет — using namespace Metasound::Engine;
1197 Если (ReferencedNodeClass)
1199   Объявляет — UMetaSoundPatchBuilder& Builder = FDocumentBuilderRegistry::GetChecked().CreateTransientBuilder<UMetaSoundPatchBuilder>(BuilderName);
1200   Вызывает Builder.ConvertToPreset(ReferencedNodeClass, OutResult)
1201   Возвращает &Builder
1204 Записывает в OutResult значение EMetaSoundBuilderResult::Failed
1205 Возвращает nullptr
```

<a id="sym-680571"></a>

## UMetaSoundBuilderSubsystem::CreatePresetBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 1208 · function

```
UMetaSoundBuilderBase & UMetaSoundBuilderSubsystem::CreatePresetBuilder(FName BuilderName,const TScriptInterface<IMetaSoundDocumentInterface> & ReferencedMetaSound,EMetaSoundBuilderResult & OutResult)
```

Границы Ctags · строки 1208–1228

```
1210 Вызывает check(ReferencedMetaSound.GetObject())
1212 Объявляет — const UClass& Class = ReferencedMetaSound->GetBaseMetaSoundUClass();
1213 Если (&Class == UMetaSoundSource::StaticClass())
1215   Объявляет — UMetaSoundSource* Source = CastChecked<UMetaSoundSource>(ReferencedMetaSound.GetObject());
1216   Возвращает *CreateSourcePresetBuilder(BuilderName, Source, OutResult)
1218 Иначе
1218   Если (&Class == UMetaSoundPatch::StaticClass())
1220     Объявляет — UMetaSoundPatch* Patch = CastChecked<UMetaSoundPatch>(ReferencedMetaSound.GetObject());
1221     Возвращает *CreatePatchPresetBuilder(BuilderName, Patch, OutResult)
1223   Иначе
1225     Вызывает checkf(false, TEXT("UClass '%s' cannot be built to a MetaSound preset"), *Class.GetFullName())
1226     Возвращает *NewObject<UMetaSoundPatchBuilder>()
```

<a id="sym-680572"></a>

## UMetaSoundBuilderSubsystem::CreateSourcePresetBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 1230 · function

```
UMetaSoundSourceBuilder * UMetaSoundBuilderSubsystem::CreateSourcePresetBuilder(FName BuilderName,const TScriptInterface<IMetaSoundDocumentInterface> & ReferencedNodeClass,EMetaSoundBuilderResult & OutResult)
```

AST · строки 1230–1243

```
1232 Объявляет — using namespace Metasound::Engine;
1234 Если (ReferencedNodeClass)
1236   Объявляет — UMetaSoundSourceBuilder& Builder = FDocumentBuilderRegistry::GetChecked().CreateTransientBuilder<UMetaSoundSourceBuilder>();
1237   Вызывает Builder.ConvertToPreset(ReferencedNodeClass, OutResult)
1238   Возвращает &Builder
1241 Записывает в OutResult значение EMetaSoundBuilderResult::Failed
1242 Возвращает nullptr
```

<a id="sym-680573"></a>

## UMetaSoundBuilderSubsystem::Get

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 1245 · function

```
UMetaSoundBuilderSubsystem * UMetaSoundBuilderSubsystem::Get()
```

AST · строки 1245–1256

```
1247 Если (GEngine)
1249   Если (UMetaSoundBuilderSubsystem* BuilderSubsystem = GEngine->GetEngineSubsystem<UMetaSoundBuilderSubsystem>())
1251     Возвращает BuilderSubsystem
1255 Возвращает nullptr
```

<a id="sym-680574"></a>

## UMetaSoundBuilderSubsystem::GetChecked

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 1258 · function

```
UMetaSoundBuilderSubsystem & UMetaSoundBuilderSubsystem::GetChecked()
```

Границы Ctags · строки 1258–1264

```
1260 Вызывает checkf(GEngine, TEXT("Cannot access UMetaSoundBuilderSubsystem without engine loaded"))
1261 Объявляет — UMetaSoundBuilderSubsystem* BuilderSubsystem = GEngine->GetEngineSubsystem<UMetaSoundBuilderSubsystem>();
1262 Вызывает checkf(BuilderSubsystem, TEXT("Failed to find initialized 'UMetaSoundBuilderSubsystem"))
1263 Возвращает *BuilderSubsystem
```

<a id="sym-680575"></a>

## UMetaSoundBuilderSubsystem::GetConst

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 1266 · function

```
const UMetaSoundBuilderSubsystem * UMetaSoundBuilderSubsystem::GetConst()
```

AST · строки 1266–1277

```
1268 Если (GEngine)
1270   Если (const UMetaSoundBuilderSubsystem* BuilderSubsystem = GEngine->GetEngineSubsystem<const UMetaSoundBuilderSubsystem>())
1272     Возвращает BuilderSubsystem
1276 Возвращает nullptr
```

<a id="sym-680576"></a>

## UMetaSoundBuilderSubsystem::GetConstChecked

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 1279 · function

```
const UMetaSoundBuilderSubsystem & UMetaSoundBuilderSubsystem::GetConstChecked()
```

Границы Ctags · строки 1279–1285

```
1281 Вызывает checkf(GEngine, TEXT("Cannot access UMetaSoundBuilderSubsystem without engine loaded"))
1282 Объявляет — UMetaSoundBuilderSubsystem* BuilderSubsystem = GEngine->GetEngineSubsystem<UMetaSoundBuilderSubsystem>();
1283 Вызывает checkf(BuilderSubsystem, TEXT("Failed to find initialized 'UMetaSoundBuilderSubsystem"))
1284 Возвращает *BuilderSubsystem
```

<a id="sym-680577"></a>

## UMetaSoundBuilderSubsystem::CreateBoolMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 1287 · function

```
FMetasoundFrontendLiteral UMetaSoundBuilderSubsystem::CreateBoolMetaSoundLiteral(bool Value,FName & OutDataType)
```

Возвращает результат Metasound::Engine::BuilderSubsystemPrivate::CreatePODMetaSoundLiteral с аргументами Value, OutDataType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1287–1290

```
1289 Возвращает Metasound::Engine::BuilderSubsystemPrivate::CreatePODMetaSoundLiteral(Value, OutDataType)
```

<a id="sym-680578"></a>

## UMetaSoundBuilderSubsystem::CreateBoolArrayMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 1292 · function

```
FMetasoundFrontendLiteral UMetaSoundBuilderSubsystem::CreateBoolArrayMetaSoundLiteral(const TArray<bool> & Value,FName & OutDataType)
```

Возвращает результат Metasound::Engine::BuilderSubsystemPrivate::CreatePODMetaSoundLiteral с аргументами Value, OutDataType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1292–1295

```
1294 Возвращает Metasound::Engine::BuilderSubsystemPrivate::CreatePODMetaSoundLiteral(Value, OutDataType)
```

<a id="sym-680579"></a>

## UMetaSoundBuilderSubsystem::CreateFloatMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 1297 · function

```
FMetasoundFrontendLiteral UMetaSoundBuilderSubsystem::CreateFloatMetaSoundLiteral(float Value,FName & OutDataType)
```

Возвращает результат Metasound::Engine::BuilderSubsystemPrivate::CreatePODMetaSoundLiteral с аргументами Value, OutDataType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1297–1300

```
1299 Возвращает Metasound::Engine::BuilderSubsystemPrivate::CreatePODMetaSoundLiteral(Value, OutDataType)
```

<a id="sym-680580"></a>

## UMetaSoundBuilderSubsystem::CreateFloatArrayMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 1302 · function

```
FMetasoundFrontendLiteral UMetaSoundBuilderSubsystem::CreateFloatArrayMetaSoundLiteral(const TArray<float> & Value,FName & OutDataType)
```

Возвращает результат Metasound::Engine::BuilderSubsystemPrivate::CreatePODMetaSoundLiteral с аргументами Value, OutDataType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1302–1305

```
1304 Возвращает Metasound::Engine::BuilderSubsystemPrivate::CreatePODMetaSoundLiteral(Value, OutDataType)
```

<a id="sym-680581"></a>

## UMetaSoundBuilderSubsystem::CreateIntMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 1307 · function

```
FMetasoundFrontendLiteral UMetaSoundBuilderSubsystem::CreateIntMetaSoundLiteral(int32 Value,FName & OutDataType)
```

Возвращает результат Metasound::Engine::BuilderSubsystemPrivate::CreatePODMetaSoundLiteral с аргументами Value, OutDataType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1307–1310

```
1309 Возвращает Metasound::Engine::BuilderSubsystemPrivate::CreatePODMetaSoundLiteral(Value, OutDataType)
```

<a id="sym-680582"></a>

## UMetaSoundBuilderSubsystem::CreateIntArrayMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 1312 · function

```
FMetasoundFrontendLiteral UMetaSoundBuilderSubsystem::CreateIntArrayMetaSoundLiteral(const TArray<int32> & Value,FName & OutDataType)
```

Возвращает результат Metasound::Engine::BuilderSubsystemPrivate::CreatePODMetaSoundLiteral с аргументами Value, OutDataType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1312–1315

```
1314 Возвращает Metasound::Engine::BuilderSubsystemPrivate::CreatePODMetaSoundLiteral(Value, OutDataType)
```

<a id="sym-680583"></a>

## UMetaSoundBuilderSubsystem::CreateStringMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 1317 · function

```
FMetasoundFrontendLiteral UMetaSoundBuilderSubsystem::CreateStringMetaSoundLiteral(const FString & Value,FName & OutDataType)
```

Возвращает результат Metasound::Engine::BuilderSubsystemPrivate::CreatePODMetaSoundLiteral с аргументами Value, OutDataType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1317–1320

```
1319 Возвращает Metasound::Engine::BuilderSubsystemPrivate::CreatePODMetaSoundLiteral(Value, OutDataType)
```

<a id="sym-680584"></a>

## UMetaSoundBuilderSubsystem::CreateStringArrayMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 1322 · function

```
FMetasoundFrontendLiteral UMetaSoundBuilderSubsystem::CreateStringArrayMetaSoundLiteral(const TArray<FString> & Value,FName & OutDataType)
```

Возвращает результат Metasound::Engine::BuilderSubsystemPrivate::CreatePODMetaSoundLiteral с аргументами Value, OutDataType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1322–1325

```
1324 Возвращает Metasound::Engine::BuilderSubsystemPrivate::CreatePODMetaSoundLiteral(Value, OutDataType)
```

<a id="sym-680585"></a>

## UMetaSoundBuilderSubsystem::CreateObjectMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 1327 · function

```
FMetasoundFrontendLiteral UMetaSoundBuilderSubsystem::CreateObjectMetaSoundLiteral(UObject * Value)
```

AST · строки 1327–1332

```
1329 Объявляет — FMetasoundFrontendLiteral Literal;
1330 Вызывает Literal.Set(Value)
1331 Возвращает Literal
```

<a id="sym-680586"></a>

## UMetaSoundBuilderSubsystem::CreateObjectArrayMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 1334 · function

```
FMetasoundFrontendLiteral UMetaSoundBuilderSubsystem::CreateObjectArrayMetaSoundLiteral(const TArray<UObject * > & Value)
```

AST · строки 1334–1339

```
1336 Объявляет — FMetasoundFrontendLiteral Literal;
1337 Вызывает Literal.Set(Value)
1338 Возвращает Literal
```

<a id="sym-680587"></a>

## UMetaSoundBuilderSubsystem::CreateMetaSoundLiteralFromParam

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 1341 · function

```
FMetasoundFrontendLiteral UMetaSoundBuilderSubsystem::CreateMetaSoundLiteralFromParam(const FAudioParameter & Param)
```

AST · строки 1341–1344

```
1343 Возвращает FMetasoundFrontendLiteral { Param }
```

<a id="sym-680588"></a>

## UMetaSoundBuilderSubsystem::FindBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 1346 · function

```
UMetaSoundBuilderBase * UMetaSoundBuilderSubsystem::FindBuilder(FName BuilderName)
```

Возвращает результат NamedBuilders.FindRef с аргументами BuilderName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1346–1349

```
1348 Возвращает NamedBuilders.FindRef(BuilderName)
```

<a id="sym-680589"></a>

## UMetaSoundBuilderSubsystem::FindBuilderOfDocument

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 1351 · function

```
UMetaSoundBuilderBase * UMetaSoundBuilderSubsystem::FindBuilderOfDocument(TScriptInterface<const IMetaSoundDocumentInterface> InMetaSound) const
```

AST · строки 1351–1356

```
1353 Объявляет — using namespace Metasound::Engine;
1355 Возвращает FDocumentBuilderRegistry::GetChecked().FindBuilderObject(InMetaSound)
```

<a id="sym-680590"></a>

## UMetaSoundBuilderSubsystem::FindParentBuilderOfPreset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 1358 · function

```
UMetaSoundBuilderBase * UMetaSoundBuilderSubsystem::FindParentBuilderOfPreset(const TScriptInterface<const IMetaSoundDocumentInterface> InMetaSoundPreset,const bool bFollowPresetChain)
```

AST · строки 1358–1428

```
1360 Объявляет — using namespace Metasound::Engine;
1361 Объявляет — using namespace Metasound::Frontend;
1363 Если (!InMetaSoundPreset.GetObject() || !InMetaSoundPreset.GetObject()->Implements<UMetaSoundDocumentInterface>())
1365   Вызывает UE_LOGF(LogMetaSound, Error, "FindParentBuilderOfPreset called with object that is not a MetaSound asset")
1366   Возвращает nullptr
1370 Объявляет — const FDocumentBuilderRegistry& Registry = FDocumentBuilderRegistry::GetChecked();
1371 Объявляет — const UMetaSoundBuilderBase* Builder = Registry.FindBuilderObject(InMetaSoundPreset);
1372 Если (!Builder)
1374   Вызывает UE_LOGF(LogMetaSound, Error, "Could not find builder for MetaSound '%ls'.", *GetNameSafe(InMetaSoundPreset.GetObject()))
1375   Возвращает nullptr
1378 Объявляет — const FMetaSoundFrontendPresetTemplate* PresetTemplate = Builder->GetConstBuilder().GetConstTemplateAs<FMetaSoundFrontendPresetTemplate>();
1379 Если (!PresetTemplate)
1381   Вызывает UE_LOGF(LogMetaSound, Error, "MetaSound '%ls' is not a preset.", *GetNameSafe(InMetaSoundPreset.GetObject()))
1382   Возвращает nullptr
1385 Объявляет — TScriptInterface<IMetaSoundDocumentInterface> ParentAsset = PresetTemplate->Parent;
1386 Если (!ParentAsset)
1388   Вызывает UE_LOGF(LogMetaSound, Error, "MetaSound preset '%ls' contains null reference.", *GetNameSafe(InMetaSoundPreset.GetObject()))
1389   Возвращает nullptr
1392 Объявляет — UMetaSoundBuilderBase* ParentBuilder = Registry.FindBuilderObject(ParentAsset);
1393 Если (!bFollowPresetChain)
1395   Возвращает ParentBuilder
1399 Объявляет — TSet<const UObject*> CheckedAssets;
1400 Объявляет — bool bIsCircular = false;
1401 Цикл с условием — while (ParentBuilder)
1404   Вызывает CheckedAssets.Add(ParentAsset.GetObject(), &bIsCircular)
1405   Если (bIsCircular)
1407     Вызывает UE_LOGF(LogMetaSound, Error, "MetaSound preset '%ls' contains circular reference.", *GetNameSafe(ParentAsset.GetObject()))
1408     Возвращает nullptr
1411   Записывает в PresetTemplate значение ParentBuilder->GetConstBuilder().GetConstTemplateAs<FMetaSoundFrontendPresetTemplate>()
1412   Если (!PresetTemplate)
1414     Выходит из ближайшего цикла или switch — break;
1417   Записывает в ParentAsset значение PresetTemplate->Parent
1418   Если (!ParentAsset)
1420     Вызывает UE_LOGF(LogMetaSound, Warning, "MetaSound preset '%ls' contains null reference.", *GetNameSafe(ParentAsset.GetObject()))
1421     Возвращает nullptr
1424   Записывает в ParentBuilder значение Registry.FindBuilderObject(ParentAsset.GetObject())
1427 Возвращает ParentBuilder
```

<a id="sym-680591"></a>

## UMetaSoundBuilderSubsystem::FindPatchBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 1430 · function

```
UMetaSoundPatchBuilder * UMetaSoundBuilderSubsystem::FindPatchBuilder(FName BuilderName)
```

AST · строки 1430–1438

```
1432 Если (UMetaSoundBuilderBase* Builder = FindBuilder(BuilderName))
1434   Возвращает Cast<UMetaSoundPatchBuilder>(Builder)
1437 Возвращает nullptr
```

<a id="sym-680592"></a>

## UMetaSoundBuilderSubsystem::FindSourceBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 1440 · function

```
UMetaSoundSourceBuilder * UMetaSoundBuilderSubsystem::FindSourceBuilder(FName BuilderName)
```

AST · строки 1440–1448

```
1442 Если (UMetaSoundBuilderBase* Builder = FindBuilder(BuilderName))
1444   Возвращает Cast<UMetaSoundSourceBuilder>(Builder)
1447 Возвращает nullptr
```

<a id="sym-680593"></a>

## UMetaSoundBuilderSubsystem::IsInterfaceRegistered

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 1450 · function

```
bool UMetaSoundBuilderSubsystem::IsInterfaceRegistered(FName InInterfaceName) const
```

AST · строки 1450–1456

```
1452 Объявляет — using namespace Metasound::Frontend;
1454 Объявляет — FMetasoundFrontendVersion InterfaceVersion;
1455 Возвращает ISearchEngine::Get().FindHighestInterfaceVersion(InInterfaceName, InterfaceVersion)
```

<a id="sym-680594"></a>

## UMetaSoundBuilderSubsystem::RegisterBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 1458 · function

```
void UMetaSoundBuilderSubsystem::RegisterBuilder(FName BuilderName,UMetaSoundBuilderBase * Builder)
```

AST · строки 1458–1464

```
1460 Если (Builder)
1462   Записывает в NamedBuilders.FindOrAdd(BuilderName) значение Builder
```

<a id="sym-680595"></a>

## UMetaSoundBuilderSubsystem::RegisterPatchBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 1466 · function

```
void UMetaSoundBuilderSubsystem::RegisterPatchBuilder(FName BuilderName,UMetaSoundPatchBuilder * Builder)
```

AST · строки 1466–1472

```
1468 Если (Builder)
1470   Записывает в NamedBuilders.FindOrAdd(BuilderName) значение Builder
```

<a id="sym-680596"></a>

## UMetaSoundBuilderSubsystem::RegisterSourceBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 1474 · function

```
void UMetaSoundBuilderSubsystem::RegisterSourceBuilder(FName BuilderName,UMetaSoundSourceBuilder * Builder)
```

AST · строки 1474–1480

```
1476 Если (Builder)
1478   Записывает в NamedBuilders.FindOrAdd(BuilderName) значение Builder
```

<a id="sym-680597"></a>

## UMetaSoundBuilderSubsystem::SetTargetPage

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 1482 · function

```
bool UMetaSoundBuilderSubsystem::SetTargetPage(FName PageName)
```

AST · строки 1482–1497

```
1484 Объявляет — using namespace Metasound::Frontend;
1486 Если (UMetaSoundSettings* Settings = GetMutableDefault<UMetaSoundSettings>())
1488   Объявляет — const bool bTargetChanged = Settings->SetTargetPage(PageName);
1489   Если (bTargetChanged)
1491     Вызывает IMetaSoundAssetManager::GetChecked().ReregisterLoadedAssets()
1493   Возвращает bTargetChanged
1496 Возвращает false
```

<a id="sym-680598"></a>

## UMetaSoundBuilderSubsystem::UnregisterBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 1499 · function

```
bool UMetaSoundBuilderSubsystem::UnregisterBuilder(FName BuilderName)
```

AST · строки 1499–1502

```
1501 Возвращает NamedBuilders.Remove(BuilderName) > 0
```

<a id="sym-680599"></a>

## UMetaSoundBuilderSubsystem::UnregisterPatchBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 1504 · function

```
bool UMetaSoundBuilderSubsystem::UnregisterPatchBuilder(FName BuilderName)
```

AST · строки 1504–1507

```
1506 Возвращает NamedBuilders.Remove(BuilderName) > 0
```

<a id="sym-680600"></a>

## UMetaSoundBuilderSubsystem::UnregisterSourceBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundBuilderSubsystem.cpp, строка 1509 · function

```
bool UMetaSoundBuilderSubsystem::UnregisterSourceBuilder(FName BuilderName)
```

AST · строки 1509–1512

```
1511 Возвращает NamedBuilders.Remove(BuilderName) > 0
```

<a id="sym-680601"></a>

## Metasound::FChannelAgnosticAutoFormatHelper::ComputeAutoChannelCountFromProxies

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundChannelAgnosticAutoFormat.cpp, строка 14 · function

```
int32 Metasound::FChannelAgnosticAutoFormatHelper::ComputeAutoChannelCountFromProxies(const TArray<FSoundWaveProxyPtr> & InProxies)
```

AST · строки 14–27

```
17 Если (const TSharedPtr<FSoundWaveProxy>* Greatest = Algo::MaxElementBy(InProxies, [](const TSharedPtr<FSoundWaveProxy>& j) -> int32 { return j->GetSoundWaveDataRef()->GetNumChannels(); }))
22   Возвращает (*Greatest)->GetSoundWaveDataRef()->GetNumChannels()
26 Возвращает INDEX_NONE
```

<a id="sym-680602"></a>

## Metasound::FChannelAgnosticAutoFormatHelper::ComputeAutoChannelCountFromProxies::__anon581d27db0102

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundChannelAgnosticAutoFormat.cpp, строка 18 · function

```
int32 Metasound::FChannelAgnosticAutoFormatHelper::ComputeAutoChannelCountFromProxies::__anon581d27db0102(const TSharedPtr<FSoundWaveProxy>& j)
```

Лямбда AST · строки 18–20

```
17 Захват лямбды — []
19 Возвращает j->GetSoundWaveDataRef()->GetNumChannels()
```

<a id="sym-680603"></a>

## Metasound::FChannelAgnosticAutoFormatHelper::ComputeAutoFormatFromWaveContainer

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundChannelAgnosticAutoFormat.cpp, строка 29 · function

```
TSharedPtr<const Audio::FChannelTypeFamily> Metasound::FChannelAgnosticAutoFormatHelper::ComputeAutoFormatFromWaveContainer(const TSharedPtr<const Audio::IProxyData> & InData)
```

AST · строки 29–46

```
32 Объявляет — using namespace Audio;
33 Если (const ISoundWaveContainer* WaveContainer = Audio::QueryInterface<ISoundWaveContainer>(InData.Get()))
35   Если (const int32 ChannelCount = ComputeAutoChannelCountFromProxies(WaveContainer->GetContainedWaveProxies()); ChannelCount != INDEX_NONE)
37     Если (const TSharedPtr<const Audio::FDiscreteChannelTypeFamily> Format = NumChannelsToFormat(ChannelCount); Format.IsValid())
39       Возвращает Format
45 Возвращает {}
```

<a id="sym-680604"></a>

## Metasound::FChannelAgnosticAutoFormatHelper::ComputeNodeOutputFormat

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundChannelAgnosticAutoFormat.cpp, строка 48 · function

```
FName Metasound::FChannelAgnosticAutoFormatHelper::ComputeNodeOutputFormat(const EMetasoundChannelAgnosticNodeFormatChooser InMethod,const FName InCustomFormat,const TSharedPtr<const Audio::IProxyData> & InContent,const FMetasoundEnvironment & InEnvironment)
```

AST · строки 48–81

```
54 Выбор ветви — switch (InMethod)
56   Ветка EMetasoundChannelAgnosticNodeFormatChooser::Custom
58     Возвращает InCustomFormat
60   Ветка EMetasoundChannelAgnosticNodeFormatChooser::Source
62     Объявляет — static const FName SourceFormatName = TEXT("SourceFormatName");
63     Если (InEnvironment.Contains<FName>(SourceFormatName))
65       Возвращает InEnvironment.GetValue<FName>(SourceFormatName)
69   Ветка EMetasoundChannelAgnosticNodeFormatChooser::Auto
71     Если (const TSharedPtr<const Audio::FChannelTypeFamily> Format = ComputeAutoFormatFromWaveContainer(InContent); Format.IsValid())
73       Возвращает Format->GetName()
75     Выходит из ближайшего цикла или switch — break;
80 Возвращает FDiscreteChannelAgnosticType::GetDefaultCatFormat()
```

<a id="sym-680605"></a>

## Metasound::FChannelAgnosticAutoFormatHelper::NumChannelsToFormat

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundChannelAgnosticAutoFormat.cpp, строка 84 · function

```
TSharedPtr<const Audio::FDiscreteChannelTypeFamily> Metasound::FChannelAgnosticAutoFormatHelper::NumChannelsToFormat(const int32 NumChannels)
```

Возвращает результат Audio::FChannelAgnosticUtils::FindDiscreteFormatFromNumChannels с аргументами NumChannels. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает Audio::FChannelAgnosticUtils::FindDiscreteFormatFromNumChannels(NumChannels)
```

<a id="sym-680606"></a>

## Metasound::Engine::FDocumentBuilderRegistry::~FDocumentBuilderRegistry

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 18 · function

```
Metasound::Engine::FDocumentBuilderRegistry::~FDocumentBuilderRegistry()
```

AST · строки 18–44

```
20 Объявляет — TMultiMap<FMetasoundFrontendClassName, TWeakObjectPtr<UMetaSoundBuilderBase>> BuildersToFinish;
21 Объявляет — FScopeLock Lock(&BuildersCriticalSection);
23 Записывает в BuildersToFinish значение MoveTemp(Builders)
24 Вызывает Builders.Reset()
27 Вызывает UE_CLOGF(!BuildersToFinish.IsEmpty(), LogMetaSound, Display, "BuilderRegistry is shutting down with the following %i active builder entries. Forcefully shutting down:", BuildersToFinish.Num())
28 Объявляет — int32 NumStale = 0;
29 Перебор — for (const TPair<FMetasoundFrontendClassName, TWeakObjectPtr<UMetaSoundBuilderBase>>& Pair : BuildersToFinish)
31   Объявляет — const bool bIsValid = Pair.Value.IsValid();
32   Если (bIsValid)
34     Вызывает UE_CLOGF(bIsValid, LogMetaSound, Display, "- %ls", *Pair.Value->GetFullName())
35     Объявляет — constexpr bool bForceUnregister = true;
36     Вызывает FinishBuildingInternal(*Pair.Value.Get(), bForceUnregister)
38   Иначе
40     Операция — ++NumStale
43 Вызывает UE_CLOGF(NumStale > 0, LogMetaSound, Display, "BuilderRegistry is shutting down with %i stale entries", NumStale)
```

<a id="sym-680607"></a>

## Metasound::Engine::FDocumentBuilderRegistry::WaitUntilVersioningComplete

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 47 · function

```
void Metasound::Engine::FDocumentBuilderRegistry::WaitUntilVersioningComplete(UObject & InMetaSoundObject) const
```

AST · строки 47–51

```
49 Объявляет — using namespace Frontend;
50 Вызывает FVersioningManager::Get().WaitUntilVersioningComplete(InMetaSoundObject)
```

<a id="sym-680608"></a>

## Metasound::Engine::FDocumentBuilderRegistry::AddBuilderInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 54 · function

```
void Metasound::Engine::FDocumentBuilderRegistry::AddBuilderInternal(const FMetasoundFrontendClassName & InClassName,UMetaSoundBuilderBase * NewBuilder) const
```

AST · строки 54–93

```
56 Объявляет — FScopeLock Lock(&BuildersCriticalSection);
66 Вызывает Builders.Add(InClassName, NewBuilder)
```

<a id="sym-680609"></a>

## Metasound::Engine::FDocumentBuilderRegistry::CanPostEventLog

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 95 · function

```
bool Metasound::Engine::FDocumentBuilderRegistry::CanPostEventLog(ELogEvent Event,ELogVerbosity::Type Verbosity) const
```

AST · строки 95–108

```
97 Ветка препроцессора — #if NO_LOGGING
98   Возвращает false
99   Ветка препроцессора — #else // !NO_LOGGING
101     Если (const ELogVerbosity::Type* SetVerbosity = EventLogVerbosity.Find(Event))
103       Возвращает *SetVerbosity >= Verbosity
106     Возвращает true
```

<a id="sym-680610"></a>

## Metasound::Engine::FDocumentBuilderRegistry::CookPages

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 111 · function

```
bool Metasound::Engine::FDocumentBuilderRegistry::CookPages(FName PlatformName,FMetaSoundFrontendDocumentBuilder & Builder) const
```

AST · строки 111–218

```
113 Операция — METASOUND_LLM_SCOPE
114 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(FDocumentBuilderRegistry::CookPages)
116 Объявляет — bool bModified = false;
118 Объявляет — const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>();
119 Вызывает check(Settings)
120 Объявляет — const TArray<FGuid> PlatformTargetPageIDs = Settings->GetCookedTargetPageIDs(PlatformName);
121 Вызывает checkf(!PlatformTargetPageIDs.IsEmpty(), TEXT("Must have at least one targeted page ID to cook MetaSound."))
123 Объявляет — const FString DebugName = Builder.GetDebugName();
125 Объявляет — auto StripPageEntries = [&]( TArray<FGuid>& PageIdsToResolve, TSet<FGuid>& ResolveTargetScratch, TFunctionRef<bool(const FGuid&)> RemovePageItem, const FName& ItemName, const FString& ItemType) { ResolveTargetScratch.Reset(); for (const FGuid& TargetPage : PlatformTargetPageIDs) { const FGuid PageID = ResolveTargetPageIDInternal(*Settings, PageIdsToResolve, TargetPage, PlatformName); ResolveTargetScratch.Add(PageID); } auto IsResolvedTarget = [&ResolveTargetScratch](const FGuid& PageID) { return ResolveTargetScratch.Contains(PageID); }; checkf(!ResolveTargetScratch.IsEmpty(), TEXT("Failed to resolve any valid target IDs, which will leave serialized page array in invalid state.")); PageIdsToResolve.RemoveAllSwap(IsResolvedTarget, EAllowShrinking::No); for (const FGuid& PageID : PageIdsToResolve) { const bool bRemovedPageItem = RemovePageItem(PageID); if (bRemovedPageItem) { UE_LOGF(LogMetaSound, Display, "%ls: Removed %ls %ls w/PageID '%ls'", *DebugName, ItemName.IsNone() ? TEXT("paged") : *ItemName.ToString(), *ItemType, *PageID.ToString()); } bModified |= bRemovedPageItem; } };
158 Объявляет — const FMetasoundFrontendDocument& Document = Builder.GetConstDocumentChecked();
160 Объявляет — TArray<FGuid> ResolvePageIDs;
161 Объявляет — TSet<FGuid> ResolvedTargetScratchIDs;
163 Объявляет — auto AddPageID = [&ResolvePageIDs](const FMetasoundFrontendGraph& Graph) { ResolvePageIDs.Add(Graph.PageID); };
164 Вызывает Document.RootGraph.IterateGraphPages(AddPageID)
166 Объявляет — auto RemoveGraphPage = [&Builder](const FGuid& InPageID) { return Builder.RemoveGraphPage(InPageID); };
171 Объявляет — const int32 NumInitGraphs = Document.RootGraph.GetConstGraphPages().Num();
172 Вызывает StripPageEntries(ResolvePageIDs, ResolvedTargetScratchIDs, RemoveGraphPage, FName(), TEXT("graph"))
174 Объявляет — const int32 NumRemainingGraphs = Document.RootGraph.GetConstGraphPages().Num();
176 Вызывает UE_CLOGFMT(NumRemainingGraphs <= 0, LogMetaSound, Warning, "Document in MetaSound asset '{AssetPath}' had all default values " "cooked away leaving it in an invalid state. " "Graph must always have at least one implementation.", Builder.GetDebugName())
182 Если (NumInitGraphs > NumRemainingGraphs)
184   Вызывает UE_LOGF(LogMetaSound, Display, "Cook removed %i graph page(s) from '%ls'", NumInitGraphs - NumRemainingGraphs, *Builder.GetDebugName())
189 Перебор — for (const FMetasoundFrontendClassInput& GraphInput : Document.RootGraph.GetDefaultInterface().Inputs)
191   Вызывает ResolvePageIDs.Reset()
192   Объявляет — auto AddPageID = [&ResolvePageIDs](const FGuid& PageID, const FMetasoundFrontendLiteral&) { ResolvePageIDs.Add(PageID); };
193   Вызывает GraphInput.IterateDefaults(AddPageID)
195   Объявляет — auto RemoveDefault = [&Builder, &GraphInput](const FGuid& InPageID) { return Builder.StripGraphInputDefault(GraphInput.Name, InPageID); };
200   Объявляет — const int32 NumInitDefaults = GraphInput.GetDefaults().Num();
201   Вызывает StripPageEntries(ResolvePageIDs, ResolvedTargetScratchIDs, RemoveDefault, GraphInput.Name, TEXT("input default"))
203   Объявляет — const int32 NumRemainingDefaults = GraphInput.GetDefaults().Num();
205   Вызывает checkf(NumRemainingDefaults > 0, TEXT("Input '%s' had all default values stripped leaving it in an invalid state. " "Input must always have at least one default value"), *GraphInput.Name.ToString())
210   Если (NumInitDefaults > NumRemainingDefaults)
212     Вызывает UE_LOGF(LogMetaSound, Display, "Cook removed %i default input page value(s) from input '%ls'", NumInitDefaults - NumRemainingDefaults, *GraphInput.Name.ToString())
217 Возвращает bModified
```

<a id="sym-680611"></a>

## Metasound::Engine::FDocumentBuilderRegistry::CookPages::__anon5fdf18670102

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 131 · function

```
Metasound::Engine::FDocumentBuilderRegistry::CookPages::__anon5fdf18670102( TArray<FGuid>& PageIdsToResolve, TSet<FGuid>& ResolveTargetScratch, TFunctionRef<bool(const FGuid&)> RemovePageItem, const FName& ItemName, const FString& ItemType)
```

Лямбда AST · строки 131–156

```
125 Захват лямбды — [&]
132 Вызывает ResolveTargetScratch.Reset()
133 Перебор — for (const FGuid& TargetPage : PlatformTargetPageIDs)
135   Объявляет — const FGuid PageID = ResolveTargetPageIDInternal(*Settings, PageIdsToResolve, TargetPage, PlatformName);
136   Вызывает ResolveTargetScratch.Add(PageID)
139 Объявляет — auto IsResolvedTarget = [&ResolveTargetScratch](const FGuid& PageID) { return ResolveTargetScratch.Contains(PageID); };
140 Вызывает checkf(!ResolveTargetScratch.IsEmpty(), TEXT("Failed to resolve any valid target IDs, which will leave serialized page array in invalid state."))
141 Вызывает PageIdsToResolve.RemoveAllSwap(IsResolvedTarget, EAllowShrinking::No)
143 Перебор — for (const FGuid& PageID : PageIdsToResolve)
145   Объявляет — const bool bRemovedPageItem = RemovePageItem(PageID);
146   Если (bRemovedPageItem)
148     Вызывает UE_LOGF(LogMetaSound, Display, "%ls: Removed %ls %ls w/PageID '%ls'", *DebugName, ItemName.IsNone() ? TEXT("paged") : *ItemName.ToString(), *ItemType, *PageID.ToString())
154   Обновляет bModified операцией |= с bRemovedPageItem
```

<a id="sym-680612"></a>

## Metasound::Engine::FDocumentBuilderRegistry::CookPages::__anon5fdf18670102::__anon5fdf18670202

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 139 · function

```
Metasound::Engine::FDocumentBuilderRegistry::CookPages::__anon5fdf18670102::__anon5fdf18670202(const FGuid& PageID)
```

Лямбда AST · строки 139–139

```
139 Захват лямбды — [&ResolveTargetScratch]
139 Возвращает ResolveTargetScratch.Contains(PageID)
```

<a id="sym-680613"></a>

## Metasound::Engine::FDocumentBuilderRegistry::CookPages::__anon5fdf18670302

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 163 · function

```
Metasound::Engine::FDocumentBuilderRegistry::CookPages::__anon5fdf18670302(const FMetasoundFrontendGraph& Graph)
```

Лямбда AST · строки 163–163

```
163 Захват лямбды — [&ResolvePageIDs]
163 Вызывает ResolvePageIDs.Add(Graph.PageID)
```

<a id="sym-680614"></a>

## Metasound::Engine::FDocumentBuilderRegistry::CookPages::__anon5fdf18670402

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 167 · function

```
Metasound::Engine::FDocumentBuilderRegistry::CookPages::__anon5fdf18670402(const FGuid& InPageID)
```

Лямбда AST · строки 167–169

```
166 Захват лямбды — [&Builder]
168 Возвращает Builder.RemoveGraphPage(InPageID)
```

<a id="sym-680615"></a>

## Metasound::Engine::FDocumentBuilderRegistry::CookPages::__anon5fdf18670502

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 192 · function

```
Metasound::Engine::FDocumentBuilderRegistry::CookPages::__anon5fdf18670502(const FGuid& PageID, const FMetasoundFrontendLiteral&)
```

Лямбда AST · строки 192–192

```
192 Захват лямбды — [&ResolvePageIDs]
192 Вызывает ResolvePageIDs.Add(PageID)
```

<a id="sym-680616"></a>

## Metasound::Engine::FDocumentBuilderRegistry::CookPages::__anon5fdf18670602

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 196 · function

```
Metasound::Engine::FDocumentBuilderRegistry::CookPages::__anon5fdf18670602(const FGuid& InPageID)
```

Лямбда AST · строки 196–198

```
195 Захват лямбды — [&Builder, &GraphInput]
197 Возвращает Builder.StripGraphInputDefault(GraphInput.Name, InPageID)
```

<a id="sym-680617"></a>

## Metasound::Engine::FDocumentBuilderRegistry::FindOrBeginBuilding

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 220 · function

```
FMetaSoundFrontendDocumentBuilder & Metasound::Engine::FDocumentBuilderRegistry::FindOrBeginBuilding(TScriptInterface<IMetaSoundDocumentInterface> MetaSound)
```

Границы Ctags · строки 220–226

```
222 Объявляет — UObject* Object = MetaSound.GetObject();
223 Вызывает check(Object)
225 Возвращает FindOrBeginBuilding(*Object).GetBuilder()
```

<a id="sym-680618"></a>

## Metasound::Engine::FDocumentBuilderRegistry::FindBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 229 · function

```
FMetaSoundFrontendDocumentBuilder * Metasound::Engine::FDocumentBuilderRegistry::FindBuilder(TScriptInterface<IMetaSoundDocumentInterface> MetaSound) const
```

AST · строки 229–237

```
231 Если (UMetaSoundBuilderBase* Builder = FindBuilderObject(MetaSound))
233   Возвращает &Builder->GetBuilder()
236 Возвращает nullptr
```

<a id="sym-680619"></a>

## Metasound::Engine::FDocumentBuilderRegistry::FindBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 239 · function

```
FMetaSoundFrontendDocumentBuilder * Metasound::Engine::FDocumentBuilderRegistry::FindBuilder(const FMetasoundFrontendClassName & InClassName,const FTopLevelAssetPath & AssetPath) const
```

AST · строки 239–247

```
241 Если (UMetaSoundBuilderBase* Builder = FindBuilderObject(InClassName, AssetPath))
243   Возвращает &Builder->GetBuilder()
246 Возвращает nullptr
```

<a id="sym-680620"></a>

## Metasound::Engine::FDocumentBuilderRegistry::FindBuilders

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 249 · function

```
TArray<FMetaSoundFrontendDocumentBuilder * > Metasound::Engine::FDocumentBuilderRegistry::FindBuilders(const FMetasoundFrontendClassName & ClassName) const
```

AST · строки 249–270

```
251 Объявляет — TArray<TWeakObjectPtr<UMetaSoundBuilderBase>> Entries;
254 Объявляет — FScopeLock Lock(&BuildersCriticalSection);
255 Вызывает Builders.MultiFind(ClassName, Entries)
258 Объявляет — TArray<FMetaSoundFrontendDocumentBuilder*> ToReturn;
259 Вызывает Algo::TransformIf(Entries, ToReturn, [](const TWeakObjectPtr<UMetaSoundBuilderBase>& WeakBuilder) { return WeakBuilder.IsValid(); }, [](const TWeakObjectPtr<UMetaSoundBuilderBase>& WeakBuilder) { return &WeakBuilder.Get()->GetBuilder(); })
269 Возвращает ToReturn
```

<a id="sym-680621"></a>

## Metasound::Engine::FDocumentBuilderRegistry::FindBuilders::__anon5fdf18670702

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 261 · function

```
Metasound::Engine::FDocumentBuilderRegistry::FindBuilders::__anon5fdf18670702(const TWeakObjectPtr<UMetaSoundBuilderBase>& WeakBuilder)
```

Лямбда AST · строки 261–263

```
260 Захват лямбды — []
262 Возвращает WeakBuilder.IsValid()
```

<a id="sym-680622"></a>

## Metasound::Engine::FDocumentBuilderRegistry::FindBuilders::__anon5fdf18670802

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 265 · function

```
Metasound::Engine::FDocumentBuilderRegistry::FindBuilders::__anon5fdf18670802(const TWeakObjectPtr<UMetaSoundBuilderBase>& WeakBuilder)
```

Лямбда AST · строки 265–267

```
264 Захват лямбды — []
266 Возвращает &WeakBuilder.Get()->GetBuilder()
```

<a id="sym-680623"></a>

## Metasound::Engine::FDocumentBuilderRegistry::FindBuilderObject

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 272 · function

```
UMetaSoundBuilderBase * Metasound::Engine::FDocumentBuilderRegistry::FindBuilderObject(TScriptInterface<const IMetaSoundDocumentInterface> MetaSound) const
```

AST · строки 272–312

```
274 Объявляет — UMetaSoundBuilderBase* FoundEntry = nullptr;
275 Если (const UObject* MetaSoundObject = MetaSound.GetObject())
277   Объявляет — const FMetasoundFrontendDocument& Document = MetaSound->GetConstDocument();
278   Объявляет — const FMetasoundFrontendClassName& ClassName = Document.RootGraph.Metadata.GetClassName();
279   Объявляет — TArray<TWeakObjectPtr<UMetaSoundBuilderBase>> Entries;
282   Объявляет — FScopeLock Lock(&BuildersCriticalSection);
283   Вызывает Builders.MultiFind(ClassName, Entries)
286   Перебор — for (const TWeakObjectPtr<UMetaSoundBuilderBase>& BuilderPtr : Entries)
288     Если (UMetaSoundBuilderBase* Builder = BuilderPtr.Get())
293       Объявляет — const FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetConstBuilder();
294       Если (DocBuilder.IsValid())
296         Объявляет — UObject& TestMetaSound = BuilderPtr->GetConstBuilder().CastDocumentObjectChecked<UObject>();
297         Если (&TestMetaSound == MetaSoundObject)
299           Записывает в FoundEntry значение Builder
300           Выходит из ближайшего цикла или switch — break;
303       Иначе
305         Записывает в FoundEntry значение Builder
311 Возвращает FoundEntry
```

<a id="sym-680624"></a>

## Metasound::Engine::FDocumentBuilderRegistry::FindBuilderObject

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 314 · function

```
UMetaSoundBuilderBase * Metasound::Engine::FDocumentBuilderRegistry::FindBuilderObject(const FMetasoundFrontendClassName & InClassName,const FTopLevelAssetPath & AssetPath) const
```

AST · строки 314–357

```
316 Объявляет — TArray<TWeakObjectPtr<UMetaSoundBuilderBase>> Entries;
318 Объявляет — FScopeLock Lock(&BuildersCriticalSection);
319 Вызывает Builders.MultiFind(InClassName, Entries)
322 Объявляет — UMetaSoundBuilderBase* FoundEntry = nullptr;
323 Перебор — for (const TWeakObjectPtr<UMetaSoundBuilderBase>& BuilderPtr : Entries)
325   Если (UMetaSoundBuilderBase* Builder = BuilderPtr.Get())
327     Объявляет — const FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetConstBuilder();
332     Если (DocBuilder.IsValid())
334       Объявляет — const UObject& DocObject = DocBuilder.CastDocumentObjectChecked<UObject>();
335       Объявляет — FTopLevelAssetPath ObjectPath;
336       Если (ObjectPath.TrySetPath(&DocObject))
338         Если (AssetPath.IsNull() || AssetPath == ObjectPath)
340           Записывает в FoundEntry значение Builder
341           Выходит из ближайшего цикла или switch — break;
344       Иначе
346         Записывает в FoundEntry значение Builder
349     Иначе
351       Записывает в FoundEntry значение Builder
356 Возвращает FoundEntry
```

<a id="sym-680625"></a>

## Metasound::Engine::FDocumentBuilderRegistry::FindBuilderObjects

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 359 · function

```
TArray<UMetaSoundBuilderBase * > Metasound::Engine::FDocumentBuilderRegistry::FindBuilderObjects(const FMetasoundFrontendClassName & InClassName) const
```

AST · строки 359–378

```
361 Объявляет — TArray<UMetaSoundBuilderBase*> FoundBuilders;
362 Объявляет — TArray<TWeakObjectPtr<UMetaSoundBuilderBase>> Entries;
365 Объявляет — FScopeLock Lock(&BuildersCriticalSection);
366 Вызывает Builders.MultiFind(InClassName, Entries)
369 Если (!Entries.IsEmpty())
371   Вызывает Algo::TransformIf(Entries, FoundBuilders, [](const TWeakObjectPtr<UMetaSoundBuilderBase>& BuilderPtr) { return BuilderPtr.IsValid(); }, [](const TWeakObjectPtr<UMetaSoundBuilderBase>& BuilderPtr) { return BuilderPtr.Get(); } )
377 Возвращает FoundBuilders
```

<a id="sym-680626"></a>

## Metasound::Engine::FDocumentBuilderRegistry::FindBuilderObjects::__anon5fdf18670902

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 372 · function

```
Metasound::Engine::FDocumentBuilderRegistry::FindBuilderObjects::__anon5fdf18670902(const TWeakObjectPtr<UMetaSoundBuilderBase>& BuilderPtr)
```

Лямбда AST · строки 372–372

```
372 Захват лямбды — []
372 Возвращает BuilderPtr.IsValid()
```

<a id="sym-680627"></a>

## Metasound::Engine::FDocumentBuilderRegistry::FindBuilderObjects::__anon5fdf18670a02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 373 · function

```
Metasound::Engine::FDocumentBuilderRegistry::FindBuilderObjects::__anon5fdf18670a02(const TWeakObjectPtr<UMetaSoundBuilderBase>& BuilderPtr)
```

Лямбда AST · строки 373–373

```
373 Захват лямбды — []
373 Возвращает BuilderPtr.Get()
```

<a id="sym-680628"></a>

## Metasound::Engine::FDocumentBuilderRegistry::FindOutermostBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 380 · function

```
FMetaSoundFrontendDocumentBuilder * Metasound::Engine::FDocumentBuilderRegistry::FindOutermostBuilder(const UObject & InSubObject) const
```

AST · строки 380–386

```
382 Объявляет — using namespace Metasound::Frontend;
383 Объявляет — TScriptInterface<IMetaSoundDocumentInterface> DocumentInterface = InSubObject.GetOutermostObject();
384 Вызывает check(DocumentInterface.GetObject())
385 Возвращает FindBuilder(DocumentInterface)
```

<a id="sym-680629"></a>

## Metasound::Engine::FDocumentBuilderRegistry::FinishBuilding

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 388 · function

```
bool Metasound::Engine::FDocumentBuilderRegistry::FinishBuilding(const FMetasoundFrontendClassName & InClassName,bool bForceUnregisterNodeClass) const
```

AST · строки 388–402

```
390 Объявляет — using namespace Metasound;
391 Объявляет — using namespace Metasound::Engine;
393 Объявляет — TArray<UMetaSoundBuilderBase*> FoundBuilders = FindBuilderObjects(InClassName);
394 Перебор — for (UMetaSoundBuilderBase* Builder : FoundBuilders)
396   Вызывает FinishBuildingInternal(*Builder, bForceUnregisterNodeClass)
400 Объявляет — FScopeLock Lock(&BuildersCriticalSection);
401 Возвращает Builders.Remove(InClassName) > 0
```

<a id="sym-680630"></a>

## Metasound::Engine::FDocumentBuilderRegistry::FinishBuilding

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 404 · function

```
bool Metasound::Engine::FDocumentBuilderRegistry::FinishBuilding(const FMetasoundFrontendClassName & InClassName,const FTopLevelAssetPath & AssetPath,bool bForceUnregisterNodeClass) const
```

AST · строки 404–418

```
406 Объявляет — using namespace Metasound;
407 Объявляет — using namespace Metasound::Engine;
409 Объявляет — TWeakObjectPtr<UMetaSoundBuilderBase> BuilderPtr;
410 Если (UMetaSoundBuilderBase* Builder = FindBuilderObject(InClassName, AssetPath))
412   Вызывает FinishBuildingInternal(*Builder, bForceUnregisterNodeClass)
413   Записывает в BuilderPtr значение TWeakObjectPtr<UMetaSoundBuilderBase>(Builder)
416 Объявляет — FScopeLock Lock(&BuildersCriticalSection);
417 Возвращает Builders.RemoveSingle(InClassName, BuilderPtr) > 0
```

<a id="sym-680631"></a>

## Metasound::Engine::FDocumentBuilderRegistry::FinishBuildingInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 420 · function

```
void Metasound::Engine::FDocumentBuilderRegistry::FinishBuildingInternal(UMetaSoundBuilderBase & Builder,bool bForceUnregisterNodeClass) const
```

AST · строки 420–448

```
422 Объявляет — using namespace Metasound;
423 Объявляет — using namespace Metasound::Frontend;
430 Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder.GetBuilder();
431 Если (DocBuilder.IsValid())
433   Если (Metasound::CanEverExecuteGraph())
435     Объявляет — const int32 TransactionCount = DocBuilder.GetTransactionCount();
436     Объявляет — const int32 LastTransactionRegistered = Builder.GetLastTransactionRegistered();
437     Если (bForceUnregisterNodeClass || LastTransactionRegistered != TransactionCount)
439       Объявляет — UObject& MetaSound = DocBuilder.CastDocumentObjectChecked<UObject>();
440       Если (FMetasoundAssetBase* MetaSoundAsset = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(&MetaSound))
442         Вызывает MetaSoundAsset->UnregisterGraphWithFrontend()
446   Вызывает DocBuilder.FinishBuilding()
```

<a id="sym-680632"></a>

## Metasound::Engine::FDocumentBuilderRegistry::GetOnResolveAuditionPageDelegate

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 452 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FOnResolveEditorPage & Metasound::Engine::FDocumentBuilderRegistry::GetOnResolveAuditionPageDelegate()
```

Границы Ctags · строки 452–455

```
454 Возвращает OnResolveAuditionPage
```

<a id="sym-680633"></a>

## Metasound::Engine::FDocumentBuilderRegistry::GetOnResolveProjectPageOverrideDelegate

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 460 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS FOnResolvePage & Metasound::Engine::FDocumentBuilderRegistry::GetOnResolveProjectPageOverrideDelegate()
```

Границы Ctags · строки 460–463

```
462 Возвращает OnResolveProjectPage
```

<a id="sym-680634"></a>

## Metasound::Engine::FDocumentBuilderRegistry::ReloadBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 466 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool Metasound::Engine::FDocumentBuilderRegistry::ReloadBuilder(const FMetasoundFrontendClassName & InClassName) const
```

AST · строки 466–477

```
468 Объявляет — bool bReloaded = false;
469 Объявляет — TArray<UMetaSoundBuilderBase*> ClassBuilders = FindBuilderObjects(InClassName);
470 Перебор — for (UMetaSoundBuilderBase* Builder : ClassBuilders)
472   Вызывает Builder->Reload()
473   Записывает в bReloaded значение true
476 Возвращает bReloaded
```

<a id="sym-680635"></a>

## Metasound::Engine::FDocumentBuilderRegistry::ResolveTargetPageID

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 479 · function

```
FGuid Metasound::Engine::FDocumentBuilderRegistry::ResolveTargetPageID(const FMetasoundFrontendGraphClass & InGraphClass) const
```

AST с фрагментами · строки 479–506

```
481 Операция — METASOUND_LLM_SCOPE
482 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(FDocumentBuilderRegistry::ResolveTargetPageID_GraphClass)
484 Ветка препроцессора — #if !WITH_EDITORONLY_DATA
489   Объявляет — const TArray<FMetasoundFrontendGraph>& GraphPages = InGraphClass.GetConstGraphPages();
490   Если (GraphPages.Num() == 1)
492     Возвращает GraphPages.Last().PageID
496 Объявляет — FScopeLock Lock(&TargetPageResolveScratchCritSec);
497 Вызывает TargetPageResolveScratch.Reset()
498 Вызывает InGraphClass.IterateGraphPages([this](const FMetasoundFrontendGraph& PageGraph) { TargetPageResolveScratch.Add(PageGraph.PageID); })
503 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return ResolveTargetPageID(TargetPageResolveScratch);
505 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-680636"></a>

## Metasound::Engine::FDocumentBuilderRegistry::ResolveTargetPageID::__anon5fdf18670b02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 499 · function

```
Metasound::Engine::FDocumentBuilderRegistry::ResolveTargetPageID::__anon5fdf18670b02(const FMetasoundFrontendGraph& PageGraph)
```

Лямбда AST · строки 499–501

```
498 Захват лямбды — [this]
500 Вызывает TargetPageResolveScratch.Add(PageGraph.PageID)
```

<a id="sym-680637"></a>

## Metasound::Engine::FDocumentBuilderRegistry::ResolveTargetPageID

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 508 · function

```
FGuid Metasound::Engine::FDocumentBuilderRegistry::ResolveTargetPageID(const FMetasoundFrontendClassInput & InClassInput) const
```

AST с фрагментами · строки 508–535

```
510 Операция — METASOUND_LLM_SCOPE
511 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(FDocumentBuilderRegistry::ResolveTargetPageID_ClassInput)
513 Ветка препроцессора — #if !WITH_EDITORONLY_DATA
518   Объявляет — const TArray<FMetasoundFrontendClassInputDefault>& ClassDefaults = InClassInput.GetDefaults();
519   Если (ClassDefaults.Num() == 1)
521     Возвращает ClassDefaults.Last().PageID
525 Объявляет — FScopeLock Lock(&TargetPageResolveScratchCritSec);
526 Вызывает TargetPageResolveScratch.Reset()
527 Вызывает InClassInput.IterateDefaults([this](const FGuid& PageID, const FMetasoundFrontendLiteral&) { TargetPageResolveScratch.Add(PageID); })
532 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return ResolveTargetPageID(TargetPageResolveScratch);
534 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-680638"></a>

## Metasound::Engine::FDocumentBuilderRegistry::ResolveTargetPageID::__anon5fdf18670c02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 528 · function

```
Metasound::Engine::FDocumentBuilderRegistry::ResolveTargetPageID::__anon5fdf18670c02(const FGuid& PageID, const FMetasoundFrontendLiteral&)
```

Лямбда AST · строки 528–530

```
527 Захват лямбды — [this]
529 Вызывает TargetPageResolveScratch.Add(PageID)
```

<a id="sym-680639"></a>

## Metasound::Engine::FDocumentBuilderRegistry::ResolveTargetPageID

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 537 · function

```
FGuid Metasound::Engine::FDocumentBuilderRegistry::ResolveTargetPageID(const TArray<FMetasoundFrontendClassInputDefault> & InClassDefaults) const
```

AST с фрагментами · строки 537–559

```
539 Операция — METASOUND_LLM_SCOPE
540 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(FDocumentBuilderRegistry::ResolveTargetPageID_ClassDefaults)
542 Ветка препроцессора — #if !WITH_EDITORONLY_DATA
547   Если (InClassDefaults.Num() == 1)
549     Возвращает InClassDefaults.Last().PageID
553 Объявляет — FScopeLock Lock(&TargetPageResolveScratchCritSec);
554 Вызывает TargetPageResolveScratch.Reset()
555 Вызывает Algo::Transform(InClassDefaults, TargetPageResolveScratch, [](const FMetasoundFrontendClassInputDefault& ClassDefault) { return ClassDefault.PageID; })
556 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return ResolveTargetPageID(TargetPageResolveScratch);
558 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-680640"></a>

## Metasound::Engine::FDocumentBuilderRegistry::ResolveTargetPageID::__anon5fdf18670d02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 555 · function

```
Metasound::Engine::FDocumentBuilderRegistry::ResolveTargetPageID::__anon5fdf18670d02(const FMetasoundFrontendClassInputDefault& ClassDefault)
```

Лямбда AST · строки 555–555

```
555 Захват лямбды — []
555 Возвращает ClassDefault.PageID
```

<a id="sym-680641"></a>

## Metasound::Engine::FDocumentBuilderRegistry::ResolveTargetPageID

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 561 · function

```
FGuid Metasound::Engine::FDocumentBuilderRegistry::ResolveTargetPageID(const TArray<FGuid> & InPageIDsToResolve) const
```

AST с фрагментами · строки 561–596

```
563 Объявляет — FName PlatformName = FPlatformProperties::IniPlatformName();
565 Ветка препроцессора — #if WITH_EDITOR
566   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (OnResolveAuditionPage.IsBound())
569   Объявляет — FPageResolutionEditorResults PreviewInfo = OnResolveAuditionPage.Execute(InPageIDsToResolve);
570   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (PreviewInfo.PageID.IsSet())
573   Возвращает PreviewInfo.PageID.GetValue()
576   Записывает в PlatformName значение PreviewInfo.PlatformName
580 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (OnResolveProjectPage.IsBound())
583 Объявляет — const FGuid ResolvedPageID = OnResolveProjectPage.Execute(InPageIDsToResolve);
584 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS check (InPageIDsToResolve.Contains(ResolvedPageID));
586 Возвращает ResolvedPageID
589 Если (const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>())
591   Объявляет — const FGuid& TargetPageID = Settings->GetTargetPageSettings().UniqueId;
592   Возвращает ResolveTargetPageIDInternal(*Settings, InPageIDsToResolve, TargetPageID, PlatformName)
595 Возвращает Frontend::DefaultPageID
```

<a id="sym-680642"></a>

## Metasound::Engine::FDocumentBuilderRegistry::GetPageOrder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 601 · function

```
TArrayView<const FGuid> Metasound::Engine::FDocumentBuilderRegistry::GetPageOrder() const
```

Возвращает результат UMetaSoundSettings::GetPageOrder без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 601–604

```
603 Возвращает UMetaSoundSettings::GetPageOrder()
```

<a id="sym-680643"></a>

## Metasound::Engine::FDocumentBuilderRegistry::GetCookedTargetPages

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 607 · function

```
TArray<FGuid> Metasound::Engine::FDocumentBuilderRegistry::GetCookedTargetPages(FName InPlatformName) const
```

AST · строки 607–614

```
609 Если (const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>(); ensure(Settings))
611   Возвращает Settings->GetCookedTargetPageIDs(InPlatformName)
613 Возвращает TArray<FGuid>{Frontend::DefaultPageID}
```

<a id="sym-680644"></a>

## Metasound::Engine::FDocumentBuilderRegistry::GetCookedPageOrder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 616 · function

```
TArray<FGuid> Metasound::Engine::FDocumentBuilderRegistry::GetCookedPageOrder(FName InPlatformName) const
```

AST · строки 616–623

```
618 Если (const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>(); ensure(Settings))
620   Возвращает Settings->GetCookedPageOrder(InPlatformName)
622 Возвращает TArray<FGuid>{Frontend::DefaultPageID}
```

<a id="sym-680645"></a>

## Metasound::Engine::FDocumentBuilderRegistry::ResolveTargetPageIDInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 626 · function

```
FGuid Metasound::Engine::FDocumentBuilderRegistry::ResolveTargetPageIDInternal(const UMetaSoundSettings & Settings,const TArray<FGuid> & InPageIDsToResolve,const FGuid & TargetPageID,FName PlatformName) const
```

AST · строки 626–676

```
628 Объявляет — bool bResolved = false;
629 Объявляет — FGuid ResolvedPageID = Frontend::DefaultPageID;
630 Объявляет — constexpr bool bReverse = true;
631 Объявляет — bool bFoundTarget = false;
632 Вызывает Settings.IteratePageSettings([&](const FMetaSoundPageSettings& PageSettings) { bFoundTarget |= PageSettings.UniqueId == TargetPageID; if (bFoundTarget && !bResolved) { const bool bAssetImplementsPage = InPageIDsToResolve.Contains(PageSettings.UniqueId); if (bAssetImplementsPage) { #if WITH_EDITOR const bool bIsCooked = !PageSettings.GetExcludeFromCook(PlatformName); if (bIsCooked) { bResolved = true; ResolvedPageID = PageSettings.UniqueId; } #else // !WITH_EDITOR bResolved = true; ResolvedPageID = PageSettings.UniqueId; #endif // !WITH_EDITOR } } }, bReverse)
655 Если (!bResolved)
657   Объявляет — const FGuid& AnyPageID = InPageIDsToResolve.Last();
658   Ветка препроцессора — #if !NO_LOGGING
659     Объявляет — auto GetDisplayPageString = [&Settings](const FGuid& InPageID) { if (const FMetaSoundPageSettings* DisplayPage = Settings.FindPageSettings(InPageID)) { return DisplayPage->Name.ToString(); } return InPageID.ToString(); };
667     Вызывает UE_LOGF(LogMetaSound, Error, "Failed to resolve PageID for Target '%ls': Setting to arbitrary Page '%ls' (Target likely overridden by page not set as 'CanTarget/Targetable' for the current platform)", *GetDisplayPageString(TargetPageID), *GetDisplayPageString(AnyPageID))
672   Записывает в ResolvedPageID значение AnyPageID
675 Возвращает ResolvedPageID
```

<a id="sym-680646"></a>

## Metasound::Engine::FDocumentBuilderRegistry::ResolveTargetPageIDInternal::__anon5fdf18670e02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 633 · function

```
Metasound::Engine::FDocumentBuilderRegistry::ResolveTargetPageIDInternal::__anon5fdf18670e02(const FMetaSoundPageSettings& PageSettings)
```

Лямбда AST · строки 633–653

```
632 Захват лямбды — [&]
634 Обновляет bFoundTarget операцией |= с PageSettings.UniqueId == TargetPageID
635 Если (bFoundTarget && !bResolved)
637   Объявляет — const bool bAssetImplementsPage = InPageIDsToResolve.Contains(PageSettings.UniqueId);
638   Если (bAssetImplementsPage)
640     Ветка препроцессора — #if WITH_EDITOR
641       Объявляет — const bool bIsCooked = !PageSettings.GetExcludeFromCook(PlatformName);
642       Если (bIsCooked)
644         Записывает в bResolved значение true
645         Записывает в ResolvedPageID значение PageSettings.UniqueId
647       Ветка препроцессора — #else // !WITH_EDITOR
648         Записывает в bResolved значение true
649         Записывает в ResolvedPageID значение PageSettings.UniqueId
```

<a id="sym-680647"></a>

## Metasound::Engine::FDocumentBuilderRegistry::ResolveTargetPageIDInternal::__anon5fdf18670f02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 660 · function

```
Metasound::Engine::FDocumentBuilderRegistry::ResolveTargetPageIDInternal::__anon5fdf18670f02(const FGuid& InPageID)
```

Лямбда AST · строки 660–666

```
659 Захват лямбды — [&Settings]
661 Если (const FMetaSoundPageSettings* DisplayPage = Settings.FindPageSettings(InPageID))
663   Возвращает DisplayPage->Name.ToString()
665 Возвращает InPageID.ToString()
```

<a id="sym-680648"></a>

## Metasound::Engine::FDocumentBuilderRegistry::SetEventLogVerbosity

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundDocumentBuilderRegistry.cpp, строка 678 · function

```
void Metasound::Engine::FDocumentBuilderRegistry::SetEventLogVerbosity(ELogEvent Event,ELogVerbosity::Type Verbosity)
```

AST · строки 678–681

```
680 Записывает в EventLogVerbosity.FindOrAdd(Event) значение Verbosity
```

<a id="sym-680649"></a>

## Metasound::Engine::FAssetHelper::PreDuplicate

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineAsset.h, строка 48 · function

```
void Metasound::Engine::FAssetHelper::PreDuplicate(TScriptInterface<IMetaSoundDocumentInterface> MetaSound,FObjectDuplicationParameters & DupParams)
```

AST · строки 48–51

```
50 Вызывает FDocumentBuilderRegistry::GetChecked().SetEventLogVerbosity(FDocumentBuilderRegistry::ELogEvent::DuplicateEntries, ELogVerbosity::NoLogging)
```

<a id="sym-680650"></a>

## Metasound::Engine::FAssetHelper::PostDuplicate

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineAsset.h, строка 53 · function

```
void Metasound::Engine::FAssetHelper::PostDuplicate(TScriptInterface<IMetaSoundDocumentInterface> MetaSound,EDuplicateMode::Type InDuplicateMode)
```

AST · строки 53–74

```
55 Объявляет — using namespace Engine;
56 Объявляет — using namespace Frontend;
58 Если (InDuplicateMode == EDuplicateMode::Normal)
60   Объявляет — UObject* MetaSoundObject = MetaSound.GetObject();
61   Вызывает check(MetaSoundObject)
63   Объявляет — FDocumentBuilderRegistry& BuilderRegistry = FDocumentBuilderRegistry::GetChecked();
64   Объявляет — UMetaSoundBuilderBase& DuplicateBuilder = BuilderRegistry.FindOrBeginBuilding(*MetaSoundObject);
66   Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = DuplicateBuilder.GetBuilder();
67   Объявляет — const FMetasoundFrontendClassName DuplicateName = DocBuilder.GetConstDocumentChecked().RootGraph.Metadata.GetClassName();
68   Вызывает DocBuilder.GenerateNewClassName()
70   Объявляет — constexpr bool bForceUnregisterNodeClass = true;
71   Вызывает BuilderRegistry.FinishBuilding(DuplicateName, MetaSound->GetAssetPathChecked(), bForceUnregisterNodeClass)
72   Вызывает BuilderRegistry.SetEventLogVerbosity(FDocumentBuilderRegistry::ELogEvent::DuplicateEntries, ELogVerbosity::All)
```

<a id="sym-680651"></a>

## Metasound::Engine::FAssetHelper::PostEditUndo

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineAsset.h, строка 76 · function

```
void Metasound::Engine::FAssetHelper::PostEditUndo(TScriptInterface<IMetaSoundDocumentInterface> & InDocInterface)
```

AST · строки 76–98

```
78 Объявляет — using namespace Frontend;
80 Вызывает InDocInterface->GetConstDocument().Metadata.ModifyContext.SetForceRefreshViews()
82 Объявляет — const FMetasoundFrontendClassName& ClassName = InDocInterface->GetConstDocument().RootGraph.Metadata.GetClassName();
83 Объявляет — IDocumentBuilderRegistry& BuilderRegistry = IDocumentBuilderRegistry::GetChecked();
85 Вызывает BuilderRegistry.ReloadBuilder(ClassName)
87 Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = BuilderRegistry.FindOrBeginBuilding(InDocInterface);
89 Ветка препроцессора — #if WITH_EDITORONLY_DATA
90   Вызывает Builder.GetDocumentDelegates().OnDocumentTemplateChanged.Broadcast({ EDocumentTemplateChangeType::UndoRedo })
91   Вызывает Builder.ConfigureDocument()
94 Если (UMetasoundEditorGraphBase* Graph = Cast<UMetasoundEditorGraphBase>(Builder.GetMetasoundAsset().GetGraph()))
96   Вызывает Graph->RegisterGraphWithFrontend()
```

<a id="sym-680652"></a>

## Metasound::Engine::FAssetHelper::SetReferencedAssets

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineAsset.h, строка 101 · function

```
void Metasound::Engine::FAssetHelper::SetReferencedAssets(TMetaSoundObject & InMetaSound,TSet<Frontend::IMetaSoundAssetManager::FAssetRef> && InAssetRefs)
```

AST · строки 101–121

```
103 Объявляет — using namespace Frontend;
105 Вызывает InMetaSound.ReferencedAssetClassKeys.Reset()
106 Вызывает InMetaSound.ReferencedAssetClassObjects.Reset()
108 Перебор — for (const IMetaSoundAssetManager::FAssetRef& AssetRef : InAssetRefs)
111   Вызывает InMetaSound.ReferencedAssetClassKeys.Add(FNodeClassRegistryKey(AssetRef.Key).ToString())
112   Если (UObject* Object = FSoftObjectPath(AssetRef.Path).TryLoad())
114     Вызывает InMetaSound.ReferencedAssetClassObjects.Add(Object)
116   Иначе
118     Вызывает UE_LOGF(LogMetaSound, Error, "Failed to load referenced asset %ls from asset %ls", *AssetRef.Path.ToString(), *InMetaSound.GetPathName())
```

<a id="sym-680653"></a>

## Metasound::Engine::FAssetHelper::IsClassNameUnique

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineAsset.h, строка 123 · function

```
EDataValidationResult Metasound::Engine::FAssetHelper::IsClassNameUnique(const FMetasoundFrontendDocument & Document,FDataValidationContext & InOutContext)
```

AST · строки 123–153

```
125 Объявляет — using namespace Metasound::Frontend;
126 Объявляет — using namespace Metasound::Engine;
128 Объявляет — EDataValidationResult Result = EDataValidationResult::Valid;
129 Объявляет — IMetaSoundAssetManager& AssetManager = IMetaSoundAssetManager::GetChecked();
133 Вызывает AssetManager.SetLogActiveAssetsOnShutdown(false)
136 Объявляет — const FMetaSoundAssetKey Key(Document.RootGraph.Metadata);
137 Объявляет — const TArray<FTopLevelAssetPath> AssetPaths = AssetManager.FindAssetPaths(Key);
138 Если (AssetPaths.Num() > 1)
140   Записывает в Result значение EDataValidationResult::Invalid
142   Объявляет — TArray<FText> PathStrings;
143   Вызывает Algo::Transform(AssetPaths, PathStrings, [](const FTopLevelAssetPath& Path) { return FText::FromString(Path.ToString()); })
144   Вызывает InOutContext.AddError(FText::Format(LOCTEXT("UniqueClassNameValidation", "Multiple assets use the same class name which may result in unintended behavior. This may happen when an asset is moved, " "then the move is reverted in revision control without removing the newly created asset. Please remove the offending asset " "or duplicate it to automatically generate a new class name." \ "\nConflicting Asset Paths:\n{0}"), FText::Join(FText::FromString(TEXT("\n")), PathStrings)))
152 Возвращает Result
```

<a id="sym-680654"></a>

## Metasound::Engine::FAssetHelper::IsClassNameUnique::__anon829d39630102

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineAsset.h, строка 143 · function

```
Metasound::Engine::FAssetHelper::IsClassNameUnique::__anon829d39630102(const FTopLevelAssetPath& Path)
```

Лямбда AST · строки 143–143

```
143 Захват лямбды — []
143 Возвращает FText::FromString(Path.ToString())
```

<a id="sym-680655"></a>

## Metasound::Engine::FAssetHelper::IsDataValid

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineAsset.h, строка 155 · function

```
EDataValidationResult Metasound::Engine::FAssetHelper::IsDataValid(const UObject & MetaSound,const FMetasoundFrontendDocument & Document,FDataValidationContext & InOutContext)
```

AST · строки 155–217

```
157 Объявляет — using namespace Metasound;
159 Объявляет — EDataValidationResult Result = EDataValidationResult::Valid;
160 Если (Engine::GetEditorAssetValidationEnabled())
165   Если (!IsRunningCookCommandlet())
167     Записывает в Result значение IsClassNameUnique(Document, InOutContext)
171 Объявляет — const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>();
172 Вызывает check(Settings)
174 Объявляет — TSet<FGuid> ValidPageIDs;
175 Объявляет — auto ErrorIfMissing = [&](const FGuid& PageID, const FText& DataDescriptor) { if (!ValidPageIDs.Contains(PageID)) { if (const FMetaSoundPageSettings* PageSettings = Settings->FindPageSettings(PageID)) { ValidPageIDs.Add(PageSettings->UniqueId); } else { Result = EDataValidationResult::Invalid; InOutContext.AddMessage(FAssetData(&MetaSound), EMessageSeverity::Error, FText::Format( LOCTEXT("InvalidPageDataFormat", "MetaSound contains invalid {0} with page ID '{1}': page not found in Project 'MetaSound' Settings. Remove page data or migrate to existing page identifier."), DataDescriptor, FText::FromString(PageID.ToString()))); } } };
194 Объявляет — const TArray<FMetasoundFrontendGraph>& Graphs = Document.RootGraph.GetConstGraphPages();
195 Перебор — for (const FMetasoundFrontendGraph& Graph : Graphs)
197   Вызывает ErrorIfMissing(Graph.PageID, LOCTEXT("GraphPageDescriptor", "graph"))
200 Перебор — for (const FMetasoundFrontendClassInput& ClassInput : Document.RootGraph.GetDefaultInterface().Inputs)
202   Вызывает ClassInput.IterateDefaults([&](const FGuid& PageID, const FMetasoundFrontendLiteral&) { ErrorIfMissing(PageID, FText::Format(LOCTEXT("InputPageDefaultDescriptorFormat", "input '{0}' default value"), FText::FromName(ClassInput.Name))); })
208 Если (const FMetaSoundFrontendDocumentTemplate* DocTemplate = Document.Template.GetPtr())
210   Объявляет — FDocumentBuilderRegistry& BuilderRegistry = FDocumentBuilderRegistry::GetChecked();
211   Объявляет — UObject* MetaSoundObject = FAssetData(&MetaSound).GetAsset();
212   Вызывает check(MetaSoundObject)
213   Объявляет — const UMetaSoundBuilderBase& Builder = BuilderRegistry.FindOrBeginBuilding(*MetaSoundObject);
214   Вызывает CombineDataValidationResults(Result, DocTemplate->IsDataValid(Builder.GetConstBuilder(), InOutContext))
216 Возвращает Result
```

<a id="sym-680656"></a>

## Metasound::Engine::FAssetHelper::IsDataValid::__anon829d39630202

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineAsset.h, строка 176 · function

```
Metasound::Engine::FAssetHelper::IsDataValid::__anon829d39630202(const FGuid& PageID, const FText& DataDescriptor)
```

Лямбда AST · строки 176–192

```
175 Захват лямбды — [&]
177 Если (!ValidPageIDs.Contains(PageID))
179   Если (const FMetaSoundPageSettings* PageSettings = Settings->FindPageSettings(PageID))
181     Вызывает ValidPageIDs.Add(PageSettings->UniqueId)
183   Иначе
185     Записывает в Result значение EDataValidationResult::Invalid
186     Вызывает InOutContext.AddMessage(FAssetData(&MetaSound), EMessageSeverity::Error, FText::Format( LOCTEXT("InvalidPageDataFormat", "MetaSound contains invalid {0} with page ID '{1}': page not found in Project 'MetaSound' Settings. Remove page data or migrate to existing page identifier."), DataDescriptor, FText::FromString(PageID.ToString())))
```

<a id="sym-680657"></a>

## Metasound::Engine::FAssetHelper::IsDataValid::__anon829d39630302

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineAsset.h, строка 203 · function

```
Metasound::Engine::FAssetHelper::IsDataValid::__anon829d39630302(const FGuid& PageID, const FMetasoundFrontendLiteral&)
```

Лямбда AST · строки 203–205

```
202 Захват лямбды — [&]
204 Вызывает ErrorIfMissing(PageID, FText::Format(LOCTEXT("InputPageDefaultDescriptorFormat", "input '{0}' default value"), FText::FromName(ClassInput.Name)))
```

<a id="sym-680658"></a>

## Metasound::Engine::FAssetHelper::GetAssetRegistryTags

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineAsset.h, строка 221 · function

```
void Metasound::Engine::FAssetHelper::GetAssetRegistryTags(TScriptInterface<const IMetaSoundDocumentInterface> DocInterface,FAssetRegistryTagsContext & Context)
```

AST · строки 221–239

```
223 Объявляет — using namespace Frontend;
225 Объявляет — const UObject* MetaSound = DocInterface.GetObject();
226 Вызывает check(MetaSound)
228 Ветка препроцессора — #if WITH_EDITORONLY_DATA
229   Вызывает FVersioningManager::Get().WaitUntilVersioningComplete(*MetaSound)
232 Если (MetaSound->GetFlags() & (RF_Transient | RF_ClassDefaultObject))
234   Завершает вызов без значения
237 Объявляет — const FMetaSoundAssetClassInfo ClassInfo(*DocInterface);
238 Вызывает ClassInfo.ExportToContext(Context)
```

<a id="sym-680659"></a>

## Metasound::Engine::FAssetHelper::GetAssetPathChecked

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineAsset.h, строка 242 · function

```
FTopLevelAssetPath Metasound::Engine::FAssetHelper::GetAssetPathChecked(TMetaSoundObject & InMetaSound)
```

AST · строки 242–248

```
244 Объявляет — FTopLevelAssetPath Path;
245 Вызывает ensureAlwaysMsgf(Path.TrySetPath(&InMetaSound), TEXT("Failed to set TopLevelAssetPath from MetaSound '%s'. MetaSound must be highest level object in package."), *InMetaSound.GetPathName())
246 Вызывает ensureAlwaysMsgf(Path.IsValid(), TEXT("Failed to set TopLevelAssetPath from MetaSound '%s'. This may be caused by calling this function when the asset is being destroyed."), *InMetaSound.GetPathName())
247 Возвращает Path
```

<a id="sym-680660"></a>

## Metasound::Engine::FAssetHelper::GetReferencedAssets

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineAsset.h, строка 251 · function

```
TArray<FMetasoundAssetBase * > Metasound::Engine::FAssetHelper::GetReferencedAssets(const TMetaSoundObject & InMetaSound)
```

AST · строки 251–272

```
253 Объявляет — TArray<FMetasoundAssetBase*> ReferencedAssets;
255 Объявляет — IMetasoundUObjectRegistry& UObjectRegistry = IMetasoundUObjectRegistry::Get();
257 Перебор — for (const TObjectPtr<UObject>& Object : InMetaSound.ReferencedAssetClassObjects)
259   Если (Object.Get() != nullptr)
261     Если (FMetasoundAssetBase* Asset = UObjectRegistry.GetObjectAsAssetBase(Object))
263       Вызывает ReferencedAssets.Add(Asset)
264       Переходит к следующей итерации — continue;
267     Вызывает UE_LOGF(LogMetaSound, Error, "Referenced asset \"%ls\", referenced from \"%ls\", is not convertible to FMetasoundAssetBase", *Object->GetPathName(), *InMetaSound.GetPathName())
271 Возвращает ReferencedAssets
```

<a id="sym-680661"></a>

## Metasound::Engine::FAssetHelper::PreSaveAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineAsset.h, строка 274 · function

```
void Metasound::Engine::FAssetHelper::PreSaveAsset(FMetasoundAssetBase & InMetaSound,FObjectPreSaveContext InSaveContext)
```

AST с фрагментами · строки 274–330

```
276 Ветка препроцессора — #if WITH_EDITORONLY_DATA
277   Объявляет — using namespace Frontend;
279   Объявляет — const bool bIsCooking = InSaveContext.IsCooking();
280   Объявляет — const bool bCanEverExecute = Metasound::CanEverExecuteGraph(bIsCooking);
281   Если (!bCanEverExecute)
283     Объявляет — FName PlatformName;
284     Если (const ITargetPlatform* TargetPlatform = InSaveContext.GetTargetPlatform())
286       Записывает в PlatformName значение *TargetPlatform->IniPlatformName()
289     Объявляет — const bool bIsDeterministic = bIsCooking || IsRunningCookCommandlet();
290     Объявляет — FDocumentIDGenerator::FScopeDeterminism DeterminismScope(bIsDeterministic);
292     Объявляет — FMetaSoundAssetCookOptions CookOptions;
293     Если (const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>(); ensure(Settings))
295       Записывает в CookOptions.bStripUnusedPages значение true
296       Записывает в CookOptions.PagesToTarget значение Settings->GetCookedTargetPageIDs(PlatformName)
297       Записывает в CookOptions.PageOrder значение Settings->GetCookedPageOrder(PlatformName)
300     Вызывает InMetaSound.UpdateAndRegisterForSerialization(CookOptions)
302   Иначе
302     Если (FApp::CanEverRenderAudio())
304       Если (UMetasoundEditorGraphBase* MetaSoundGraph = Cast<UMetasoundEditorGraphBase>(InMetaSound.GetGraph()))
309         Вложенное определение — FMetaSoundAssetRegistrationOptions RegOptions
316         Операция — ;
318         Вызывает MetaSoundGraph->RegisterGraphWithFrontend(&RegOptions)
321         Вызывает InMetaSound.GetModifyContext().SetForceRefreshViews()
324     Иначе
326       Вызывает UE_LOGF(LogMetaSound, Warning, "PreSaveAsset for MetaSound: (%ls) is doing nothing because InSaveContext.IsCooking, IsRunningCommandlet, and FApp::CanEverRenderAudio were all false" , *InMetaSound.GetOwningAssetName())
```

<a id="sym-680662"></a>

## Metasound::Engine::FAssetHelper::SerializeToArchive

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineAsset.h, строка 332 · function

```
void Metasound::Engine::FAssetHelper::SerializeToArchive(FMetasoundAssetBase & InMetaSound,FArchive & InArchive)
```

AST · строки 332–334

```
333 Пустое тело функции.
```

<a id="sym-680663"></a>

## Metasound::Engine::FAssetHelper::PostLoad

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineAsset.h, строка 337 · function

```
void Metasound::Engine::FAssetHelper::PostLoad(FMetasoundAssetBase & InMetaSound,TSet<FSoftObjectPath> & ReferenceAssetClassCache)
```

AST с фрагментами · строки 337–374

```
339 Объявляет — using namespace Frontend;
341 Объявляет — UObject* OwningObject = InMetaSound.GetOwningAsset();
342 Вызывает check(OwningObject)
346 Объявляет — const bool bIsCDO = OwningObject->HasAnyFlags(RF_ClassDefaultObject);
347 Если (!bIsCDO)
349   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (ReferenceAssetClassCache.IsEmpty())
352   Объявляет — const bool bIsDeterministic = IsRunningCookCommandlet();
353   Вызывает FVersioningManager::Get().VersionAssetAsync(*OwningObject, bIsDeterministic)
355   Операция — else { // Versioning asset is applied after async load of soft object // references to ensure document properties are ready for versioning. UE_LOGF(LogMetaSound, Display, "Delaying asset versioning due to need to async load soft references for MetaSound %ls", *InMetaSound.GetOwningAssetName())
360   Вызывает IMetaSoundAssetManager::GetChecked().RequestAsyncLoadReferencedAssets(InMetaSound, &ReferenceAssetClassCache)
367 Если (IsRunningCommandlet())
369   Объявляет — using namespace Frontend;
370   Вызывает FVersioningManager::Get().WaitUntilVersioningComplete(*OwningObject)
```

<a id="sym-680664"></a>

## Metasound::Engine::FAssetHelper::OnAsyncReferencedAssetsLoaded

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineAsset.h, строка 377 · function

```
void Metasound::Engine::FAssetHelper::OnAsyncReferencedAssetsLoaded(TMetaSoundObject & InMetaSound,const TArray<FMetasoundAssetBase * > & InAsyncReferences)
```

AST с фрагментами · строки 377–403

```
379 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const bool bVersioningDeferred = !InMetaSound.ReferenceAssetClassCache.IsEmpty();
381 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS for (FMetasoundAssetBase* AssetBase : InAsyncReferences)
385 Если (AssetBase)
387   Если (UObject* OwningAsset = AssetBase->GetOwningAsset())
389     Вызывает InMetaSound.ReferencedAssetClassObjects.Add(OwningAsset)
391     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS InMetaSound.ReferenceAssetClassCache.Remove(FSoftObjectPath(OwningAsset));
393     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
398 Если (bVersioningDeferred)
400   Объявляет — const bool bIsDeterministic = IsRunningCookCommandlet();
401   Вызывает Frontend::FVersioningManager::Get().VersionAssetAsync(InMetaSound, bIsDeterministic)
```

<a id="sym-680665"></a>

## Metasound::Engine::GetEditorAssetValidationEnabled

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineModule.cpp, строка 78 · function

```
bool Metasound::Engine::GetEditorAssetValidationEnabled()
```

Результат определяет оператор != для левого операнда ModulePrivate::EnableMetaSoundEditorAssetValidation и правого операнда 0.

AST · строки 78–81

```
80 Возвращает ModulePrivate::EnableMetaSoundEditorAssetValidation != 0
```

<a id="sym-680666"></a>

## Metasound::Engine::FModule::FModule::StartupModule

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineModule.cpp, строка 84 · function

```
void Metasound::Engine::FModule::FModule::StartupModule()
```

Границы Ctags с фрагментами · строки 84–170

```
86 Объявляет — using namespace Frontend;
88 Операция — METASOUND_LLM_SCOPE
89 Вызывает FModuleManager::Get().LoadModuleChecked("MetasoundGraphCore")
90 Вызывает FModuleManager::Get().LoadModuleChecked("MetasoundFrontend")
91 Вызывает FModuleManager::Get().LoadModuleChecked("MetasoundStandardNodes")
92 Вызывает FModuleManager::Get().LoadModuleChecked("MetasoundGenerator")
93 Вызывает FModuleManager::Get().LoadModuleChecked("WaveTable")
95 Вызывает InitializeAssetManager()
96 Вызывает IDocumentBuilderRegistry::Initialize(MakeUnique<FDocumentBuilderRegistry>())
101 Вызывает FMetasoundFrontendRegistryContainer::Get()->SetObjectReferencer(MakeUnique<FObjectReferencer>())
104 Объявляет — METASOUND_REGISTER_ITEMS_IN_MODULE // Register engine-level parameter interfaces if not done already. // (Potentially not already called if plugin is loaded while cooking.) UAudioSettings* AudioSettings = GetMutableDefault<UAudioSettings>();
109 Вызывает check(AudioSettings)
110 Вызывает AudioSettings->RegisterParameterInterfaces()
112 Вызывает IMetasoundUObjectRegistry::Get().RegisterUClass(MakeUnique<TMetasoundUObjectRegistryEntry<UMetaSoundBuilderDocument>>())
113 Вызывает IMetasoundUObjectRegistry::Get().RegisterUClass(MakeUnique<TMetasoundUObjectRegistryEntry<UMetaSoundPatch>>())
114 Вызывает IMetasoundUObjectRegistry::Get().RegisterUClass(MakeUnique<TMetasoundUObjectRegistryEntry<UMetaSoundSource>>())
116 Вызывает RegisterDeprecatedInterfaces()
117 Вызывает RegisterInterfaces()
118 Вызывает RegisterInternalInterfaceBindings()
122 Вызывает METASOUND_REGISTER_VERTEX_ANALYZER_FACTORY(Frontend::FVertexAnalyzerAudioBuffer)
123 Вызывает METASOUND_REGISTER_VERTEX_ANALYZER_FACTORY(Frontend::FVertexAnalyzerEnvelopeFollower)
124 Вызывает METASOUND_REGISTER_VERTEX_ANALYZER_FACTORY(Frontend::FVertexAnalyzerForwardBool)
125 Вызывает METASOUND_REGISTER_VERTEX_ANALYZER_FACTORY(Frontend::FVertexAnalyzerForwardFloat)
126 Вызывает METASOUND_REGISTER_VERTEX_ANALYZER_FACTORY(Frontend::FVertexAnalyzerForwardInt)
127 Вызывает METASOUND_REGISTER_VERTEX_ANALYZER_FACTORY(Frontend::FVertexAnalyzerForwardTime)
128 Вызывает METASOUND_REGISTER_VERTEX_ANALYZER_FACTORY(Frontend::FVertexAnalyzerForwardString)
129 Вызывает METASOUND_REGISTER_VERTEX_ANALYZER_FACTORY(Frontend::FVertexAnalyzerTriggerDensity)
130 Вызывает METASOUND_REGISTER_VERTEX_ANALYZER_FACTORY(Frontend::FVertexAnalyzerTriggerToTime)
131 Вызывает METASOUND_REGISTER_VERTEX_ANALYZER_FACTORY(Engine::FVertexAnalyzerAudioBusWriter)
134 Вызывает UMetasoundGeneratorHandle::RegisterPassthroughAnalyzerForType( GetMetasoundDataTypeName<float>(), Frontend::FVertexAnalyzerForwardFloat::GetAnalyzerName(), Frontend::FVertexAnalyzerForwardFloat::FOutputs::GetValue().Name)
138 Вызывает UMetasoundGeneratorHandle::RegisterPassthroughAnalyzerForType( GetMetasoundDataTypeName<int32>(), Frontend::FVertexAnalyzerForwardInt::GetAnalyzerName(), Frontend::FVertexAnalyzerForwardInt::FOutputs::GetValue().Name)
142 Вызывает UMetasoundGeneratorHandle::RegisterPassthroughAnalyzerForType( GetMetasoundDataTypeName<bool>(), Frontend::FVertexAnalyzerForwardBool::GetAnalyzerName(), Frontend::FVertexAnalyzerForwardBool::FOutputs::GetValue().Name)
146 Вызывает UMetasoundGeneratorHandle::RegisterPassthroughAnalyzerForType( GetMetasoundDataTypeName<FString>(), Frontend::FVertexAnalyzerForwardString::GetAnalyzerName(), Frontend::FVertexAnalyzerForwardString::FOutputs::GetValue().Name)
150 Вызывает UMetasoundGeneratorHandle::RegisterPassthroughAnalyzerForType( GetMetasoundDataTypeName<FTime>(), Frontend::FVertexAnalyzerForwardTime::GetAnalyzerName(), Frontend::FVertexAnalyzerForwardTime::FOutputs::GetValue().Name)
154 Вызывает UMetasoundGeneratorHandle::RegisterPassthroughAnalyzerForType( GetMetasoundDataTypeName<FTrigger>(), Frontend::FVertexAnalyzerTriggerToTime::GetAnalyzerName(), Frontend::FVertexAnalyzerTriggerToTime::FOutputs::GetValue().Name)
158 Ветка препроцессора — #if WITH_EDITOR
159   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
160   Если (AssetRegistryModule.Get().IsLoadingAssets())
162     Вызывает AssetRegistryModule.Get().OnFilesLoaded().AddRaw(this, &FModule::OnAssetScanFinished)
164   Иначе
169 Вызывает UE_LOGF(LogMetaSound, Log, "MetaSound Engine Initialized")
```

<a id="sym-680667"></a>

## Metasound::Engine::FModule::FModule::ShutdownModule

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineModule.cpp, строка 172 · function

```
void Metasound::Engine::FModule::FModule::ShutdownModule()
```

Границы Ctags с фрагментами · строки 172–180

```
174 Операция — METASOUND_UNREGISTER_ITEMS_IN_MODULE
175 Ветка препроцессора — #if WITH_EDITOR
176   Вызывает ShutdownAssetClassRegistry()
178 Вызывает DeinitializeAssetManager()
179 Вызывает Frontend::IDocumentBuilderRegistry::Deinitialize()
```

<a id="sym-680668"></a>

## Metasound::Engine::FModule::AddClassRegistryAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineModule.cpp, строка 183 · function

```
void Metasound::Engine::FModule::AddClassRegistryAsset(const FAssetData & InAssetData)
```

AST · строки 183–223

```
185 Объявляет — using namespace Frontend;
188 Если (InAssetData.HasAnyPackageFlags(PKG_ForDiffing))
190   Завершает вызов без значения
196 Объявляет — const UClass* AssetClass = InAssetData.GetClass();
197 Если (!AssetClass || !IMetasoundUObjectRegistry::Get().IsRegisteredClass(*AssetClass))
199   Завершает вызов без значения
204 Объявляет — const FMetaSoundAssetClassInfo ClassInfo(InAssetData);
205 Если (!EnumHasAnyFlags(ClassInfo.AccessFlags, EMetasoundFrontendClassAccessFlags::Referenceable))
207   Завершает вызов без значения
210 Если (ModulePrivate::EnableMetaSoundEditorAssetAutoLoadAndRegister)
212   Вызывает IMetaSoundAssetManager::GetChecked().AddOrLoadAndUpdateFromObjectAsync(InAssetData, [](FMetaSoundAssetKey, UObject& AssetObject) { FModule& ThisModule = FModuleManager::GetModuleChecked<Metasound::Engine::FModule>("MetaSoundEngine"); ThisModule.GetOnGraphRegisteredDelegate().ExecuteIfBound(AssetObject, ERegistrationAssetContext::None); })
219 Иначе
221   Вызывает IMetaSoundAssetManager::GetChecked().AddOrUpdateFromAssetData(InAssetData)
```

<a id="sym-680669"></a>

## Metasound::Engine::FModule::AddClassRegistryAsset::__anonc06623a40102

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineModule.cpp, строка 214 · function

```
Metasound::Engine::FModule::AddClassRegistryAsset::__anonc06623a40102(FMetaSoundAssetKey, UObject& AssetObject)
```

Лямбда AST · строки 214–217

```
213 Захват лямбды — []
215 Объявляет — FModule& ThisModule = FModuleManager::GetModuleChecked<Metasound::Engine::FModule>("MetaSoundEngine");
216 Вызывает ThisModule.GetOnGraphRegisteredDelegate().ExecuteIfBound(AssetObject, ERegistrationAssetContext::None)
```

<a id="sym-680670"></a>

## Metasound::Engine::FModule::UpdateClassRegistryAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineModule.cpp, строка 225 · function

```
void Metasound::Engine::FModule::UpdateClassRegistryAsset(const FAssetData & InAssetData)
```

AST · строки 225–257

```
227 Объявляет — using namespace Frontend;
232 Если (const UClass* AssetClass = InAssetData.GetClass())
234   Объявляет — const bool bIsRegisteredClass = IMetasoundUObjectRegistry::Get().IsRegisteredClass(*AssetClass);
235   Если (bIsRegisteredClass)
237     Если (ModulePrivate::EnableMetaSoundEditorAssetAutoLoadAndRegister)
239       Вызывает IMetaSoundAssetManager::GetChecked().AddOrLoadAndUpdateFromObjectAsync(InAssetData, [](FMetaSoundAssetKey AssetKey, UObject& AssetObject) { // Have to re-register to avoid registry desync. const bool bIsRegistered = FMetasoundFrontendRegistryContainer::Get()->IsNodeRegistered(FNodeRegistryKey(AssetKey)); if (bIsRegistered || ModulePrivate::EnableMetaSoundEditorAssetAutoLoadAndRegister) { FModule& ThisModule = FModuleManager::GetModuleChecked<Metasound::Engine::FModule>("MetaSoundEngine"); ThisModule.GetOnGraphRegisteredDelegate().ExecuteIfBound(AssetObject, ERegistrationAssetContext::None); } })
251     Иначе
253       Вызывает IMetaSoundAssetManager::GetChecked().AddOrUpdateFromAssetData(InAssetData)
```

<a id="sym-680671"></a>

## Metasound::Engine::FModule::UpdateClassRegistryAsset::__anonc06623a40202

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineModule.cpp, строка 241 · function

```
Metasound::Engine::FModule::UpdateClassRegistryAsset::__anonc06623a40202(FMetaSoundAssetKey AssetKey, UObject& AssetObject)
```

Лямбда AST · строки 241–249

```
240 Захват лямбды — []
243 Объявляет — const bool bIsRegistered = FMetasoundFrontendRegistryContainer::Get()->IsNodeRegistered(FNodeRegistryKey(AssetKey));
244 Если (bIsRegistered || ModulePrivate::EnableMetaSoundEditorAssetAutoLoadAndRegister)
246   Объявляет — FModule& ThisModule = FModuleManager::GetModuleChecked<Metasound::Engine::FModule>("MetaSoundEngine");
247   Вызывает ThisModule.GetOnGraphRegisteredDelegate().ExecuteIfBound(AssetObject, ERegistrationAssetContext::None)
```

<a id="sym-680672"></a>

## Metasound::Engine::FModule::OnPackageReloaded

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineModule.cpp, строка 259 · function

```
void Metasound::Engine::FModule::OnPackageReloaded(const EPackageReloadPhase InPackageReloadPhase,FPackageReloadedEvent * InPackageReloadedEvent)
```

AST · строки 259–305

```
261 Объявляет — using namespace Metasound;
262 Объявляет — using namespace Metasound::Frontend;
264 Если (!InPackageReloadedEvent)
266   Завершает вызов без значения
269 Если (InPackageReloadPhase != EPackageReloadPhase::OnPackageFixup)
271   Завершает вызов без значения
274 Объявляет — auto IsAssetMetaSound = [](const UObject* Obj) { check(Obj); if (const UClass* AssetClass = Obj->GetClass()) { return IMetasoundUObjectRegistry::Get().IsRegisteredClass(*AssetClass); } return false; };
285 Перебор — for (const TPair<UObject*, UObject*>& Pair : InPackageReloadedEvent->GetRepointedObjects())
287   Если (UObject* Obj = Pair.Key)
289     Если (IsAssetMetaSound(Obj))
291       Вызывает OnGraphUnregister.ExecuteIfBound(*Obj, ERegistrationAssetContext::Reloading)
292       Вызывает IMetaSoundAssetManager::GetChecked().RemoveAsset(*Pair.Key)
296   Если (UObject* Obj = Pair.Value)
298     Если (IsAssetMetaSound(Obj))
300       Вызывает IMetaSoundAssetManager::GetChecked().AddOrUpdateFromObject(*Pair.Value)
301       Вызывает OnGraphRegister.ExecuteIfBound(*Obj, ERegistrationAssetContext::Reloading)
```

<a id="sym-680673"></a>

## Metasound::Engine::FModule::OnPackageReloaded::__anonc06623a40302

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineModule.cpp, строка 275 · function

```
Metasound::Engine::FModule::OnPackageReloaded::__anonc06623a40302(const UObject* Obj)
```

Лямбда AST · строки 275–283

```
274 Захват лямбды — []
276 Вызывает check(Obj)
277 Если (const UClass* AssetClass = Obj->GetClass())
279   Возвращает IMetasoundUObjectRegistry::Get().IsRegisteredClass(*AssetClass)
282 Возвращает false
```

<a id="sym-680674"></a>

## Metasound::Engine::FModule::PrimeAssetManager

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineModule.cpp, строка 307 · function

```
void Metasound::Engine::FModule::PrimeAssetManager()
```

AST · строки 307–319

```
309 Если (!FMetaSoundAssetManager::GetChecked().IsInitialAssetScanComplete())
311   Записывает в AssetTagPrimeStatus значение EAssetTagPrimeRequestStatus::Requested
312   Завершает вызов без значения
315 Если (AssetTagPrimeStatus < EAssetTagPrimeRequestStatus::Complete)
317   Вызывает PrimeAssetManagerInternal()
```

<a id="sym-680675"></a>

## Metasound::Engine::FModule::PrimeAssetManagerInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineModule.cpp, строка 321 · function

```
void Metasound::Engine::FModule::PrimeAssetManagerInternal()
```

AST · строки 321–341

```
323 Объявляет — TArray<FTopLevelAssetPath> ClassNames;
324 Вызывает IMetasoundUObjectRegistry::Get().IterateRegisteredUClasses([&ClassNames](UClass& InClass) { ClassNames.Add(InClass.GetClassPathName()); })
329 Объявляет — FARFilter Filter;
330 Записывает в Filter.ClassPaths значение ClassNames
332 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
333 Вызывает AssetRegistryModule.Get().EnumerateAssets(Filter, [this](const FAssetData& AssetData) { AddClassRegistryAsset(AssetData); return true; })
339 Записывает в AssetTagPrimeStatus значение EAssetTagPrimeRequestStatus::Complete
340 Вызывает FMetaSoundAssetManager::GetChecked().SetCanNotifyAssetTagScanComplete()
```

<a id="sym-680676"></a>

## Metasound::Engine::FModule::PrimeAssetManagerInternal::__anonc06623a40402

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineModule.cpp, строка 325 · function

```
Metasound::Engine::FModule::PrimeAssetManagerInternal::__anonc06623a40402(UClass& InClass)
```

Лямбда AST · строки 325–327

```
324 Захват лямбды — [&ClassNames]
326 Вызывает ClassNames.Add(InClass.GetClassPathName())
```

<a id="sym-680677"></a>

## Metasound::Engine::FModule::PrimeAssetManagerInternal::__anonc06623a40502

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineModule.cpp, строка 334 · function

```
Metasound::Engine::FModule::PrimeAssetManagerInternal::__anonc06623a40502(const FAssetData& AssetData)
```

Лямбда AST · строки 334–337

```
333 Захват лямбды — [this]
335 Вызывает AddClassRegistryAsset(AssetData)
336 Возвращает true
```

<a id="sym-680678"></a>

## Metasound::Engine::FModule::OnAssetScanFinished

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineModule.cpp, строка 343 · function

```
void Metasound::Engine::FModule::OnAssetScanFinished()
```

AST · строки 343–364

```
345 Если (IsRunningCookCommandlet())
347   Завершает вызов без значения
350 Если (AssetTagPrimeStatus == EAssetTagPrimeRequestStatus::Requested)
352   Вызывает PrimeAssetManagerInternal()
355 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
356 Вызывает AssetRegistryModule.Get().OnAssetAdded().AddRaw(this, &FModule::AddClassRegistryAsset)
357 Вызывает AssetRegistryModule.Get().OnAssetUpdated().AddRaw(this, &FModule::UpdateClassRegistryAsset)
358 Вызывает AssetRegistryModule.Get().OnAssetRemoved().AddRaw(this, &FModule::RemoveAssetFromClassRegistry)
359 Вызывает AssetRegistryModule.Get().OnAssetRenamed().AddRaw(this, &FModule::RenameAssetInClassRegistry)
361 Вызывает AssetRegistryModule.Get().OnFilesLoaded().RemoveAll(this)
363 Вызывает FCoreUObjectDelegates::OnPackageReloaded.AddRaw(this, &FModule::OnPackageReloaded)
```

<a id="sym-680679"></a>

## Metasound::Engine::FModule::RemoveAssetFromClassRegistry

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineModule.cpp, строка 366 · function

```
void Metasound::Engine::FModule::RemoveAssetFromClassRegistry(const FAssetData & InAssetData)
```

AST · строки 366–386

```
368 Объявляет — using namespace Frontend;
369 Если (const UClass* AssetClass = InAssetData.GetClass())
371   Объявляет — const bool bIsRegisteredClass = IMetasoundUObjectRegistry::Get().IsRegisteredClass(*AssetClass);
372   Если (bIsRegisteredClass)
378     Если (UObject* AssetObject = InAssetData.GetSoftObjectPath().ResolveObject())
380       Вызывает OnGraphUnregister.ExecuteIfBound(*AssetObject, ERegistrationAssetContext::Removing)
383     Вызывает IMetaSoundAssetManager::GetChecked().RemoveAsset(InAssetData)
```

<a id="sym-680680"></a>

## Metasound::Engine::FModule::RenameAssetInClassRegistry

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineModule.cpp, строка 388 · function

```
void Metasound::Engine::FModule::RenameAssetInClassRegistry(const FAssetData & InAssetData,const FString & InOldObjectPath)
```

AST · строки 388–421

```
390 Объявляет — using namespace Frontend;
392 Если (const UClass* AssetClass = InAssetData.GetClass())
394   Объявляет — const bool bIsRegisteredClass = IMetasoundUObjectRegistry::Get().IsRegisteredClass(*AssetClass);
395   Если (bIsRegisteredClass)
397     Объявляет — IMetaSoundAssetManager& AssetManager = IMetaSoundAssetManager::GetChecked();
402     Объявляет — UObject* AssetObject = InAssetData.GetAsset();
403     Вызывает check(AssetObject)
405     Объявляет — FMetasoundAssetBase* AssetBase = AssetManager.GetAsAsset(*AssetObject);
406     Вызывает check(AssetBase)
407     Объявляет — bool bIsRegistered = AssetBase->IsRegistered();
408     Если (bIsRegistered)
410       Вызывает OnGraphUnregister.ExecuteIfBound(*AssetObject, ERegistrationAssetContext::Renaming)
413     Вызывает IMetaSoundAssetManager::GetChecked().RenameAsset(InAssetData, InOldObjectPath)
415     Если (bIsRegistered)
417       Вызывает OnGraphRegister.ExecuteIfBound(*AssetObject, ERegistrationAssetContext::Renaming)
```

<a id="sym-680681"></a>

## Metasound::Engine::FModule::ShutdownAssetClassRegistry

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineModule.cpp, строка 423 · function

```
void Metasound::Engine::FModule::ShutdownAssetClassRegistry()
```

AST · строки 423–435

```
425 Если (FAssetRegistryModule* AssetRegistryModule = static_cast<FAssetRegistryModule*>(FModuleManager::Get().GetModule("AssetRegistry")))
427   Вызывает AssetRegistryModule->Get().OnAssetAdded().RemoveAll(this)
428   Вызывает AssetRegistryModule->Get().OnAssetUpdated().RemoveAll(this)
429   Вызывает AssetRegistryModule->Get().OnAssetRemoved().RemoveAll(this)
430   Вызывает AssetRegistryModule->Get().OnAssetRenamed().RemoveAll(this)
431   Вызывает AssetRegistryModule->Get().OnFilesLoaded().RemoveAll(this)
433   Вызывает FCoreUObjectDelegates::OnPackageReloaded.RemoveAll(this)
```

<a id="sym-680682"></a>

## Metasound::Engine::FModule::GetOnGraphRegisteredDelegate

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineModule.cpp, строка 437 · function

```
FOnMetasoundGraphRegister & Metasound::Engine::FModule::GetOnGraphRegisteredDelegate()
```

Границы Ctags · строки 437–440

```
439 Возвращает OnGraphRegister
```

<a id="sym-680683"></a>

## Metasound::Engine::FModule::GetOnGraphUnregisteredDelegate

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineModule.cpp, строка 442 · function

```
FOnMetasoundGraphUnregister & Metasound::Engine::FModule::GetOnGraphUnregisteredDelegate()
```

Границы Ctags · строки 442–445

```
444 Возвращает OnGraphUnregister
```

<a id="sym-680684"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineModule.cpp, строка 450 · prototype

```
METASOUND_IMPLEMENT_MODULE_REGISTRATION_LIST IMPLEMENT_MODULE(Metasound::Engine::FModule,MetasoundEngine)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-680685"></a>

## Metasound::Engine::GetEditorAssetValidationEnabled

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineModule.h, строка 23 · prototype

```
bool Metasound::Engine::GetEditorAssetValidationEnabled()
```

[Разбор связанной реализации](symbols-0681.md#sym-680665)

<a id="sym-680686"></a>

## Metasound::Engine::FModule::FObjectReferencer::AddObject

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineModule.h, строка 35 · function

```
void Metasound::Engine::FModule::FObjectReferencer::AddObject(UObject * InObject)
```

AST · строки 35–39

```
37 Объявляет — FScopeLock LockObjectArray(&ObjectArrayCriticalSection);
38 Вызывает ObjectArray.Add(InObject)
```

<a id="sym-680687"></a>

## Metasound::Engine::FModule::FObjectReferencer::RemoveObject

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineModule.h, строка 41 · function

```
void Metasound::Engine::FModule::FObjectReferencer::RemoveObject(UObject * InObject)
```

AST · строки 41–45

```
43 Объявляет — FScopeLock LockObjectArray(&ObjectArrayCriticalSection);
44 Вызывает ObjectArray.Remove(InObject)
```

<a id="sym-680688"></a>

## Metasound::Engine::FModule::FObjectReferencer::AddReferencedObjects

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineModule.h, строка 47 · function

```
void Metasound::Engine::FModule::FObjectReferencer::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 47–51

```
49 Объявляет — FScopeLock LockObjectArray(&ObjectArrayCriticalSection);
50 Вызывает Collector.AddReferencedObjects(ObjectArray)
```

<a id="sym-680689"></a>

## Metasound::Engine::FModule::FObjectReferencer::GetReferencerName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineModule.h, строка 53 · function

```
FString Metasound::Engine::FModule::FObjectReferencer::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FMetasoundEngineModule::FObjectReferencer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает TEXT("FMetasoundEngineModule::FObjectReferencer")
```

<a id="sym-680690"></a>

## Metasound::Engine::FModule::StartupModule

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineModule.h, строка 64 · prototype

```
void Metasound::Engine::FModule::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-680691"></a>

## Metasound::Engine::FModule::ShutdownModule

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineModule.h, строка 65 · prototype

```
void Metasound::Engine::FModule::ShutdownModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-680692"></a>

## Metasound::Engine::FModule::PrimeAssetManager

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineModule.h, строка 68 · prototype

```
void Metasound::Engine::FModule::PrimeAssetManager()
```

[Разбор связанной реализации](symbols-0681.md#sym-680674)

<a id="sym-680693"></a>

## Metasound::Engine::FModule::GetOnGraphRegisteredDelegate

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineModule.h, строка 69 · prototype

```
FOnMetasoundGraphRegister & Metasound::Engine::FModule::GetOnGraphRegisteredDelegate()
```

[Разбор связанной реализации](symbols-0681.md#sym-680682)

<a id="sym-680694"></a>

## Metasound::Engine::FModule::GetOnGraphUnregisteredDelegate

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineModule.h, строка 70 · prototype

```
FOnMetasoundGraphUnregister & Metasound::Engine::FModule::GetOnGraphUnregisteredDelegate()
```

[Разбор связанной реализации](symbols-0681.md#sym-680683)

<a id="sym-680695"></a>

## Metasound::Engine::FModule::AddClassRegistryAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineModule.h, строка 75 · prototype

```
void Metasound::Engine::FModule::AddClassRegistryAsset(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0681.md#sym-680668)

<a id="sym-680696"></a>

## Metasound::Engine::FModule::UpdateClassRegistryAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineModule.h, строка 76 · prototype

```
void Metasound::Engine::FModule::UpdateClassRegistryAsset(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0681.md#sym-680670)

<a id="sym-680697"></a>

## Metasound::Engine::FModule::RemoveAssetFromClassRegistry

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineModule.h, строка 77 · prototype

```
void Metasound::Engine::FModule::RemoveAssetFromClassRegistry(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0681.md#sym-680679)

<a id="sym-680698"></a>

## Metasound::Engine::FModule::RenameAssetInClassRegistry

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineModule.h, строка 78 · prototype

```
void Metasound::Engine::FModule::RenameAssetInClassRegistry(const FAssetData & InAssetData,const FString & InOldObjectPath)
```

[Разбор связанной реализации](symbols-0681.md#sym-680680)

<a id="sym-680699"></a>

## Metasound::Engine::FModule::ShutdownAssetClassRegistry

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineModule.h, строка 79 · prototype

```
void Metasound::Engine::FModule::ShutdownAssetClassRegistry()
```

[Разбор связанной реализации](symbols-0681.md#sym-680681)

<a id="sym-680700"></a>

## Metasound::Engine::FModule::OnPackageReloaded

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineModule.h, строка 81 · prototype

```
void Metasound::Engine::FModule::OnPackageReloaded(const EPackageReloadPhase InPackageReloadPhase,FPackageReloadedEvent * InPackageReloadedEvent)
```

[Разбор связанной реализации](symbols-0681.md#sym-680672)

<a id="sym-680701"></a>

## Metasound::Engine::FModule::OnAssetScanFinished

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineModule.h, строка 82 · prototype

```
void Metasound::Engine::FModule::OnAssetScanFinished()
```

[Разбор связанной реализации](symbols-0681.md#sym-680678)

<a id="sym-680702"></a>

## Metasound::Engine::FModule::PrimeAssetManagerInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundEngineModule.h, строка 84 · prototype

```
void Metasound::Engine::FModule::PrimeAssetManagerInternal()
```

[Разбор связанной реализации](symbols-0681.md#sym-680675)

<a id="sym-680703"></a>

## MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 13 · function

```
FMetasoundFrontendLiteral MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral(const TLiteralType & Value)
```

AST · строки 13–18

```
15 Объявляет — FMetasoundFrontendLiteral Literal;
16 Вызывает Literal.Set(Value)
17 Возвращает Literal
```

<a id="sym-680704"></a>

## MetasoundFrontendLiteralBlueprintAccessPrivate::GetPODValueFromMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 21 · function

```
TLiteralType MetasoundFrontendLiteralBlueprintAccessPrivate::GetPODValueFromMetaSoundLiteral(const FMetasoundFrontendLiteral & Literal,EMetaSoundBuilderResult & OutResult)
```

AST · строки 21–26

```
23 Объявляет — TLiteralType Value;
24 Записывает в OutResult значение Literal.TryGet(Value) ? EMetaSoundBuilderResult::Succeeded : EMetaSoundBuilderResult::Failed
25 Возвращает Value
```

<a id="sym-680705"></a>

## MetasoundFrontendLiteralBlueprintAccessPrivate::GetPODValueFromMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 29 · function

```
TLiteralType MetasoundFrontendLiteralBlueprintAccessPrivate::GetPODValueFromMetaSoundLiteral(const FMetasoundFrontendLiteral & Literal,const EMetasoundFrontendLiteralType ExpectedType,const TLiteralType & DefaultValue)
```

AST · строки 29–49

```
31 Если (Literal.GetType() != ExpectedType)
33   Вызывает UE_LOGFMT(LogMetaSound, Warning, "Tried to get literal as type {expected}, but literal was of type {actual}." , *UEnum::GetValueAsString(ExpectedType) , *UEnum::GetValueAsString(Literal.GetType()))
36   Возвращает DefaultValue
39 Объявляет — EMetaSoundBuilderResult Result;
40 Объявляет — TLiteralType Value = GetPODValueFromMetaSoundLiteral<TLiteralType>(Literal, Result);
42 Если (Result != EMetaSoundBuilderResult::Succeeded)
44   Вызывает UE_LOGFMT(LogMetaSound, Warning, "Failed to get {ExpectedType} value from InLiteral.", *UEnum::GetValueAsString(ExpectedType))
45   Возвращает DefaultValue
48 Возвращает Value
```

<a id="sym-680706"></a>

## UMetasoundFrontendLiteralBlueprintAccess::Conv_MetaSoundLiteralToString

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 52 · function

```
FString UMetasoundFrontendLiteralBlueprintAccess::Conv_MetaSoundLiteralToString(const FMetasoundFrontendLiteral & Literal)
```

Возвращает результат Literal.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает Literal.ToString()
```

<a id="sym-680707"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetType

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 57 · function

```
EMetasoundFrontendLiteralType UMetasoundFrontendLiteralBlueprintAccess::GetType(const FMetasoundFrontendLiteral & Literal)
```

Возвращает результат Literal.GetType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает Literal.GetType()
```

<a id="sym-680708"></a>

## UMetasoundFrontendLiteralBlueprintAccess::EqualEqual_MetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 62 · function

```
bool UMetasoundFrontendLiteralBlueprintAccess::EqualEqual_MetaSoundLiteral(const FMetasoundFrontendLiteral & LiteralA,const FMetasoundFrontendLiteral & LiteralB)
```

Возвращает результат LiteralA.IsEqual с аргументами LiteralB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает LiteralA.IsEqual(LiteralB)
```

<a id="sym-680709"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateBoolMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 67 · function

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateBoolMetaSoundLiteral(bool Value)
```

Возвращает результат MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral(Value)
```

<a id="sym-680710"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateBoolArrayMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 72 · function

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateBoolArrayMetaSoundLiteral(const TArray<bool> & Value)
```

Возвращает результат MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–76

```
75 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral(Value)
```

<a id="sym-680711"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateFloatMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 78 · function

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateFloatMetaSoundLiteral(float Value)
```

Возвращает результат MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral(Value)
```

<a id="sym-680712"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateFloatArrayMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 83 · function

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateFloatArrayMetaSoundLiteral(const TArray<float> & Value)
```

Возвращает результат MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–87

```
86 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral(Value)
```

<a id="sym-680713"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateIntMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 89 · function

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateIntMetaSoundLiteral(int32 Value)
```

Возвращает результат MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral(Value)
```

<a id="sym-680714"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateIntArrayMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 94 · function

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateIntArrayMetaSoundLiteral(const TArray<int32> & Value)
```

Возвращает результат MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–98

```
97 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral(Value)
```

<a id="sym-680715"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateObjectMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 100 · function

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateObjectMetaSoundLiteral(UObject * Value)
```

Возвращает результат MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral(Value)
```

<a id="sym-680716"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateObjectArrayMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 105 · function

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateObjectArrayMetaSoundLiteral(const TArray<UObject * > & Value)
```

Возвращает результат MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–109

```
108 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral(Value)
```

<a id="sym-680717"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateStringMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 111 · function

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateStringMetaSoundLiteral(const FString & Value)
```

Возвращает результат MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral(Value)
```

<a id="sym-680718"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateStringArrayMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 116 · function

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateStringArrayMetaSoundLiteral(const TArray<FString> & Value)
```

Возвращает результат MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–120

```
119 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral(Value)
```

<a id="sym-680719"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromParam

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 122 · function

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromParam(const FAudioParameter & Param)
```

AST · строки 122–126

```
125 Возвращает FMetasoundFrontendLiteral{ Param }
```

<a id="sym-680720"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromBoolean

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 128 · function

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromBoolean(const bool InBoolean)
```

Возвращает результат MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral с аргументами InBoolean. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral(InBoolean)
```

<a id="sym-680721"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromBooleanArray

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 133 · function

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromBooleanArray(const TArray<bool> & InBooleanArray)
```

Возвращает результат MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral с аргументами InBooleanArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral(InBooleanArray)
```

<a id="sym-680722"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromFloat

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 138 · function

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromFloat(const float InFloat)
```

Возвращает результат MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral с аргументами InFloat. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral(InFloat)
```

<a id="sym-680723"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromFloatArray

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 143 · function

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromFloatArray(const TArray<float> & InFloatArray)
```

Возвращает результат MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral с аргументами InFloatArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral(InFloatArray)
```

<a id="sym-680724"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromInteger

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 148 · function

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromInteger(const int32 InInteger)
```

Возвращает результат MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral с аргументами InInteger. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral(InInteger)
```

<a id="sym-680725"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromIntegerArray

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 153 · function

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromIntegerArray(const TArray<int32> & InIntegerArray)
```

Возвращает результат MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral с аргументами InIntegerArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral(InIntegerArray)
```

<a id="sym-680726"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromObject

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 158 · function

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromObject(UObject * InObject)
```

Возвращает результат MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral с аргументами InObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral(InObject)
```

<a id="sym-680727"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromObjectArray

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 163 · function

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromObjectArray(const TArray<UObject * > & InObjectArray)
```

Возвращает результат MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral с аргументами InObjectArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral(InObjectArray)
```

<a id="sym-680728"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromString

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 168 · function

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromString(const FString & InString)
```

Возвращает результат MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral с аргументами InString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral(InString)
```

<a id="sym-680729"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromStringArray

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 173 · function

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromStringArray(const TArray<FString> & InStringArray)
```

Возвращает результат MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral с аргументами InStringArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::CreatePODMetaSoundLiteral(InStringArray)
```

<a id="sym-680730"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromAudioParameter

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 178 · function

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromAudioParameter(const FAudioParameter & InAudioParameter)
```

AST · строки 178–181

```
180 Возвращает FMetasoundFrontendLiteral{ InAudioParameter }
```

<a id="sym-680731"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetBoolValueFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 183 · function

```
bool UMetasoundFrontendLiteralBlueprintAccess::GetBoolValueFromLiteral(const FMetasoundFrontendLiteral & Literal,EMetaSoundBuilderResult & OutResult)
```

AST · строки 183–186

```
185 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::GetPODValueFromMetaSoundLiteral<bool>(Literal, OutResult)
```

<a id="sym-680732"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetBoolArrayValueFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 188 · function

```
TArray<bool> UMetasoundFrontendLiteralBlueprintAccess::GetBoolArrayValueFromLiteral(const FMetasoundFrontendLiteral & Literal,EMetaSoundBuilderResult & OutResult)
```

AST · строки 188–191

```
190 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::GetPODValueFromMetaSoundLiteral<TArray<bool>>(Literal, OutResult)
```

<a id="sym-680733"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetFloatValueFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 193 · function

```
float UMetasoundFrontendLiteralBlueprintAccess::GetFloatValueFromLiteral(const FMetasoundFrontendLiteral & Literal,EMetaSoundBuilderResult & OutResult)
```

AST · строки 193–196

```
195 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::GetPODValueFromMetaSoundLiteral<float>(Literal, OutResult)
```

<a id="sym-680734"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetFloatArrayValueFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 198 · function

```
TArray<float> UMetasoundFrontendLiteralBlueprintAccess::GetFloatArrayValueFromLiteral(const FMetasoundFrontendLiteral & Literal,EMetaSoundBuilderResult & OutResult)
```

AST · строки 198–201

```
200 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::GetPODValueFromMetaSoundLiteral<TArray<float>>(Literal, OutResult)
```

<a id="sym-680735"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetIntValueFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 203 · function

```
int32 UMetasoundFrontendLiteralBlueprintAccess::GetIntValueFromLiteral(const FMetasoundFrontendLiteral & Literal,EMetaSoundBuilderResult & OutResult)
```

AST · строки 203–206

```
205 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::GetPODValueFromMetaSoundLiteral<int32>(Literal, OutResult)
```

<a id="sym-680736"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetIntArrayValueFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 208 · function

```
TArray<int32> UMetasoundFrontendLiteralBlueprintAccess::GetIntArrayValueFromLiteral(const FMetasoundFrontendLiteral & Literal,EMetaSoundBuilderResult & OutResult)
```

AST · строки 208–211

```
210 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::GetPODValueFromMetaSoundLiteral<TArray<int32>>(Literal, OutResult)
```

<a id="sym-680737"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetObjectValueFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 213 · function

```
UObject * UMetasoundFrontendLiteralBlueprintAccess::GetObjectValueFromLiteral(const FMetasoundFrontendLiteral & Literal,EMetaSoundBuilderResult & OutResult)
```

AST · строки 213–216

```
215 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::GetPODValueFromMetaSoundLiteral<UObject*>(Literal, OutResult)
```

<a id="sym-680738"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetObjectArrayValueFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 218 · function

```
TArray<UObject * > UMetasoundFrontendLiteralBlueprintAccess::GetObjectArrayValueFromLiteral(const FMetasoundFrontendLiteral & Literal,EMetaSoundBuilderResult & OutResult)
```

AST · строки 218–221

```
220 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::GetPODValueFromMetaSoundLiteral<TArray<UObject*>>(Literal, OutResult)
```

<a id="sym-680739"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetStringValueFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 223 · function

```
FString UMetasoundFrontendLiteralBlueprintAccess::GetStringValueFromLiteral(const FMetasoundFrontendLiteral & Literal,EMetaSoundBuilderResult & OutResult)
```

AST · строки 223–226

```
225 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::GetPODValueFromMetaSoundLiteral<FString>(Literal, OutResult)
```

<a id="sym-680740"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetStringArrayValueFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 228 · function

```
TArray<FString> UMetasoundFrontendLiteralBlueprintAccess::GetStringArrayValueFromLiteral(const FMetasoundFrontendLiteral & Literal,EMetaSoundBuilderResult & OutResult)
```

AST · строки 228–231

```
230 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::GetPODValueFromMetaSoundLiteral<TArray<FString>>(Literal, OutResult)
```

<a id="sym-680741"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsBool

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 233 · function

```
bool UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsBool(const FMetasoundFrontendLiteral & InLiteral)
```

AST · строки 233–236

```
235 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::GetPODValueFromMetaSoundLiteral<bool>(InLiteral, EMetasoundFrontendLiteralType::Boolean, false)
```

<a id="sym-680742"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsBoolArray

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 238 · function

```
TArray<bool> UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsBoolArray(const FMetasoundFrontendLiteral & InLiteral)
```

AST · строки 238–241

```
240 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::GetPODValueFromMetaSoundLiteral<TArray<bool>>(InLiteral, EMetasoundFrontendLiteralType::BooleanArray, TArray<bool>())
```

<a id="sym-680743"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsFloat

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 243 · function

```
float UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsFloat(const FMetasoundFrontendLiteral & InLiteral)
```

AST · строки 243–246

```
245 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::GetPODValueFromMetaSoundLiteral<float>(InLiteral, EMetasoundFrontendLiteralType::Float, 0.f)
```

<a id="sym-680744"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsFloatArray

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 248 · function

```
TArray<float> UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsFloatArray(const FMetasoundFrontendLiteral & InLiteral)
```

AST · строки 248–251

```
250 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::GetPODValueFromMetaSoundLiteral<TArray<float>>(InLiteral, EMetasoundFrontendLiteralType::FloatArray, TArray<float>())
```

<a id="sym-680745"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsInteger

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 253 · function

```
int32 UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsInteger(const FMetasoundFrontendLiteral & InLiteral)
```

AST · строки 253–256

```
255 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::GetPODValueFromMetaSoundLiteral<int32>(InLiteral, EMetasoundFrontendLiteralType::Integer, 0)
```

<a id="sym-680746"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsIntegerArray

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 258 · function

```
TArray<int32> UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsIntegerArray(const FMetasoundFrontendLiteral & InLiteral)
```

AST · строки 258–261

```
260 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::GetPODValueFromMetaSoundLiteral<TArray<int32>>(InLiteral, EMetasoundFrontendLiteralType::IntegerArray, TArray<int32>())
```

<a id="sym-680747"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsObject

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 263 · function

```
UObject * UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsObject(const FMetasoundFrontendLiteral & InLiteral)
```

AST · строки 263–266

```
265 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::GetPODValueFromMetaSoundLiteral<UObject*>(InLiteral, EMetasoundFrontendLiteralType::UObject, nullptr)
```

<a id="sym-680748"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsObjectArray

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 268 · function

```
TArray<UObject * > UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsObjectArray(const FMetasoundFrontendLiteral & InLiteral)
```

AST · строки 268–271

```
270 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::GetPODValueFromMetaSoundLiteral<TArray<UObject*>>(InLiteral, EMetasoundFrontendLiteralType::UObjectArray, TArray<UObject*>())
```

<a id="sym-680749"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsString

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 273 · function

```
FString UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsString(const FMetasoundFrontendLiteral & InLiteral)
```

AST · строки 273–276

```
275 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::GetPODValueFromMetaSoundLiteral<FString>(InLiteral, EMetasoundFrontendLiteralType::String, FString())
```

<a id="sym-680750"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsStringArray

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundFrontendLiteralBlueprintAccess.cpp, строка 278 · function

```
TArray<FString> UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsStringArray(const FMetasoundFrontendLiteral & InLiteral)
```

AST · строки 278–281

```
280 Возвращает MetasoundFrontendLiteralBlueprintAccessPrivate::GetPODValueFromMetaSoundLiteral<TArray<FString>>(InLiteral, EMetasoundFrontendLiteralType::StringArray, TArray<FString>())
```

<a id="sym-680751"></a>

## Metasound::FMetasoundGeneratorHandle::FMetasoundGeneratorHandle

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 22 · function

```
Metasound::FMetasoundGeneratorHandle::FMetasoundGeneratorHandle(FPrivateToken,TWeakObjectPtr<UAudioComponent> && InAudioComponent)
```

AST с фрагментами · строки 22–43

```
24 Инициализирует — : AudioComponent(MoveTemp(InAudioComponent)) , AudioComponentId(AudioComponent.IsValid() ? AudioComponent->GetAudioComponentID() : INDEX_NONE)
27 Операция — METASOUND_LLM_SCOPE
28 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(FMetasoundGeneratorHandle::FMetasoundGeneratorHandle)
30 Если (!AudioComponent.IsValid())
32   Вызывает UE_LOGF(LogMetaSound, Error, "Created a FMetaSoundGeneratorHandle with an invalid UAudioComponent.")
33   Завершает вызов без значения
36 Если (AudioComponent->bCanPlayMultipleInstances)
38   Вызывает UE_LOGF( LogMetaSound, Warning, "Created a FMetaSoundGeneratorHandle for a UAudioComponent that is allowed to play multiple instances. This may not work as expected.")
```

<a id="sym-680752"></a>

## Metasound::FMetasoundGeneratorHandle::Create

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 45 · function

```
TSharedPtr<FMetasoundGeneratorHandle> Metasound::FMetasoundGeneratorHandle::Create(TWeakObjectPtr<UAudioComponent> && InAudioComponent)
```

AST · строки 45–85

```
48 Объявляет — TSharedRef<FMetasoundGeneratorHandle> Handle = MakeShared<FMetasoundGeneratorHandle>( FPrivateToken{}, MoveTemp(InAudioComponent));
52 Если (Handle->IsValid())
54   Объявляет — const TWeakObjectPtr<UMetaSoundSource> Source = Handle->GetMetaSoundSource();
56   Если (!Source.IsValid())
58     Вызывает UE_LOGF(LogMetaSound, Error, "FMetaSoundGeneratorHandle missing source: %ls.", *Handle->ToString())
59     Возвращает nullptr
62   Объявляет — const uint64 AudioComponentId = Handle->GetAudioComponentId();
63   Объявляет — TWeakPtr<FMetasoundGenerator> GeneratorForComponent = Source->GetGeneratorForAudioComponent(AudioComponentId);
66   Если (GeneratorForComponent.IsValid())
68     Вызывает Handle->SetGenerator(MoveTemp(GeneratorForComponent))
72   Записывает в Handle->GeneratorCreatedDelegateHandle значение Source->OnGeneratorInstanceInfoCreated.AddSP( Handle, &FMetasoundGeneratorHandle::HandleGeneratorCreated)
77   Записывает в Handle->GeneratorDestroyedDelegateHandle значение Source->OnGeneratorInstanceInfoDestroyed.AddSP( Handle, &FMetasoundGeneratorHandle::HandleGeneratorDestroyed)
81   Возвращает Handle
84 Возвращает nullptr
```

<a id="sym-680753"></a>

## Metasound::FMetasoundGeneratorHandle::~FMetasoundGeneratorHandle

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 90 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS Metasound::FMetasoundGeneratorHandle::~FMetasoundGeneratorHandle()
```

AST · строки 90–107

```
92 Вызывает check(IsInGameThread())
96 Объявляет — const TWeakObjectPtr<UMetaSoundSource> Source = GetMetaSoundSource();
98 Если (Source.IsValid())
100   Вызывает Source->OnGeneratorInstanceCreated.Remove(GeneratorCreatedDelegateHandle)
101   Вызывает Source->OnGeneratorInstanceDestroyed.Remove(GeneratorDestroyedDelegateHandle)
106 Вызывает SetGenerator(nullptr)
```

<a id="sym-680754"></a>

## Metasound::FMetasoundGeneratorHandle::IsValid

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 110 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool Metasound::FMetasoundGeneratorHandle::IsValid() const
```

Возвращает результат AudioComponent.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает AudioComponent.IsValid()
```

<a id="sym-680755"></a>

## Metasound::FMetasoundGeneratorHandle::GetAudioComponentId

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 115 · function

```
uint64 Metasound::FMetasoundGeneratorHandle::GetAudioComponentId() const
```

AST · строки 115–118

```
117 Возвращает AudioComponentId
```

<a id="sym-680756"></a>

## Metasound::FMetasoundGeneratorHandle::GetGenerator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 120 · function

```
TSharedPtr<FMetasoundGenerator> Metasound::FMetasoundGeneratorHandle::GetGenerator() const
```

Возвращает результат Generator.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает Generator.Pin()
```

<a id="sym-680757"></a>

## Metasound::FMetasoundGeneratorHandle::UpdateParameters

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 125 · function

```
void Metasound::FMetasoundGeneratorHandle::UpdateParameters(const UMetasoundParameterPack & ParameterPack)
```

AST · строки 125–135

```
127 Операция — METASOUND_LLM_SCOPE
128 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(FMetasoundGeneratorHandle::UpdateParameters)
131 Записывает в LatestParameterState значение ParameterPack.GetCopyOfParameterStorage()
134 Вызывает SendParametersToGenerator()
```

<a id="sym-680758"></a>

## Metasound::FMetasoundGeneratorHandle::WatchOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 137 · function

```
bool Metasound::FMetasoundGeneratorHandle::WatchOutput(const FName OutputName,const FOnMetasoundOutputValueChanged & OnOutputValueChanged,const FName AnalyzerName,const FName AnalyzerOutputName)
```

AST · строки 137–144

```
143 Возвращает WatchOutputInternal(OutputName, FWatchOutputUnifiedDelegate(OnOutputValueChanged), AnalyzerName, AnalyzerOutputName)
```

<a id="sym-680759"></a>

## Metasound::FMetasoundGeneratorHandle::WatchOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 146 · function

```
bool Metasound::FMetasoundGeneratorHandle::WatchOutput(const FName OutputName,const FOnMetasoundOutputValueChangedNative & OnOutputValueChanged,const FName AnalyzerName,const FName AnalyzerOutputName)
```

AST · строки 146–153

```
152 Возвращает WatchOutputInternal(OutputName, FWatchOutputUnifiedDelegate(OnOutputValueChanged), AnalyzerName, AnalyzerOutputName)
```

<a id="sym-680760"></a>

## Metasound::FMetasoundGeneratorHandle::UnwatchOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 155 · function

```
bool Metasound::FMetasoundGeneratorHandle::UnwatchOutput(FName OutputName,const FOnMetasoundOutputValueChanged & OnOutputValueChanged,FName AnalyzerName,FName AnalyzerOutputName)
```

AST · строки 155–162

```
161 Возвращает UnwatchOutputInternal(OutputName, FWatchOutputUnifiedDelegate(OnOutputValueChanged), AnalyzerName, AnalyzerOutputName)
```

<a id="sym-680761"></a>

## Metasound::FMetasoundGeneratorHandle::UnwatchOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 164 · function

```
bool Metasound::FMetasoundGeneratorHandle::UnwatchOutput(FName OutputName,const FOnMetasoundOutputValueChangedNative & OnOutputValueChanged,FName AnalyzerName,FName AnalyzerOutputName)
```

AST · строки 164–171

```
170 Возвращает UnwatchOutputInternal(OutputName, FWatchOutputUnifiedDelegate(OnOutputValueChanged), AnalyzerName, AnalyzerOutputName)
```

<a id="sym-680762"></a>

## Metasound::FMetasoundGeneratorHandle::UnwatchOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 173 · function

```
bool Metasound::FMetasoundGeneratorHandle::UnwatchOutput(FName OutputName,const FDelegateHandle & OnOutputValueChanged,FName AnalyzerName,FName AnalyzerOutputName)
```

AST · строки 173–180

```
179 Возвращает UnwatchOutputInternal(OutputName, FWatchOutputUnifiedDelegate(OnOutputValueChanged), AnalyzerName, AnalyzerOutputName)
```

<a id="sym-680763"></a>

## Metasound::FMetasoundGeneratorHandle::RegisterPassthroughAnalyzerForType

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 182 · function

```
void Metasound::FMetasoundGeneratorHandle::RegisterPassthroughAnalyzerForType(const FName TypeName,const FName AnalyzerName,const FName OutputName)
```

AST · строки 182–189

```
187 Вызывает check(!PassthroughAnalyzers.Contains(TypeName))
188 Вызывает PassthroughAnalyzers.Add(TypeName, { AnalyzerName, OutputName })
```

<a id="sym-680764"></a>

## Metasound::FMetasoundGeneratorHandle::EnableRuntimeRenderTiming

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 191 · function

```
void Metasound::FMetasoundGeneratorHandle::EnableRuntimeRenderTiming(bool Enable)
```

AST · строки 191–199

```
193 Записывает в bRuntimeRenderTimingShouldBeEnabled значение Enable
195 Если (const TSharedPtr<FMetasoundGenerator> PinnedGenerator = Generator.Pin())
197   Вызывает PinnedGenerator->EnableRuntimeRenderTiming(bRuntimeRenderTimingShouldBeEnabled)
```

<a id="sym-680765"></a>

## Metasound::FMetasoundGeneratorHandle::GetCPUCoreUtilization

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 201 · function

```
double Metasound::FMetasoundGeneratorHandle::GetCPUCoreUtilization() const
```

AST · строки 201–209

```
203 Если (const TSharedPtr<FMetasoundGenerator> PinnedGenerator = Generator.Pin())
205   Возвращает PinnedGenerator->GetCPUCoreUtilization()
208 Возвращает 0
```

<a id="sym-680766"></a>

## Metasound::FMetasoundGeneratorHandle::ToString

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 211 · function

```
FString Metasound::FMetasoundGeneratorHandle::ToString() const
```

AST · строки 211–220

```
213 Если (!IsValid())
215   Возвращает FString::Printf(TEXT("Invalid Handle"))
218 Вызывает check(AudioComponent.IsValid())
219 Возвращает FString::Printf(TEXT("%s [Id:%lld] with owner %s"), *GetNameSafe(AudioComponent.Get()), AudioComponentId, *GetNameSafe(AudioComponent->GetOwner()))
```

<a id="sym-680767"></a>

## Metasound::FMetasoundGeneratorHandle::SetGenerator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 222 · function

```
void Metasound::FMetasoundGeneratorHandle::SetGenerator(TWeakPtr<FMetasoundGenerator> && InGenerator)
```

AST · строки 222–281

```
224 Операция — METASOUND_LLM_SCOPE
225 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(FMetasoundGeneratorHandle::SetGenerator)
227 Вызывает check(IsInGameThread())
230 Если (!Generator.IsValid() && !InGenerator.IsValid())
235   Если (Generator.GetWeakPtrTypeHash() != 0 && OnGeneratorSet.IsBound())
237     Вызывает OnGeneratorSet.Execute(TWeakPtr<FMetasoundGenerator>(InGenerator))
241   Вызывает Generator.Reset()
242   Завершает вызов без значения
245 Если (const TSharedPtr<FMetasoundGenerator> PinnedGenerator = Generator.Pin())
248   Если (InGenerator.HasSameObject(PinnedGenerator.Get()))
250     Завершает вызов без значения
254   Вызывает UnregisterGeneratorEvents()
258 Записывает в Generator значение MoveTemp(InGenerator)
261 Если (OnGeneratorSet.IsBound())
263   Вызывает OnGeneratorSet.Execute(TWeakPtr<FMetasoundGenerator>(Generator))
267 Если (const TSharedPtr<FMetasoundGenerator> PinnedGenerator = Generator.Pin())
270   Вызывает RegisterGeneratorEvents()
273   Вызывает SendParametersToGenerator()
276   Вызывает FixUpOutputWatchers()
279   Вызывает PinnedGenerator->EnableRuntimeRenderTiming(bRuntimeRenderTimingShouldBeEnabled)
```

<a id="sym-680768"></a>

## Metasound::FMetasoundGeneratorHandle::RegisterGeneratorEvents

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 283 · function

```
void Metasound::FMetasoundGeneratorHandle::RegisterGeneratorEvents()
```

AST · строки 283–309

```
285 Операция — METASOUND_LLM_SCOPE
286 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(FMetasoundGeneratorHandle::RegisterGeneratorEvents)
288 Вызывает check(IsInGameThread())
290 Если (const TSharedPtr<FMetasoundGenerator> PinnedGenerator = Generator.Pin())
293   Записывает в GeneratorOutputChangedDelegateHandle значение PinnedGenerator->OnOutputChanged.AddSP( AsShared(), &FMetasoundGeneratorHandle::HandleOutputChanged)
299   Объявляет — FOnSetGraph::FDelegate GraphSetDelegate;
300   Вызывает GraphSetDelegate.BindSP(AsShared(), &FMetasoundGeneratorHandle::HandleGeneratorGraphSet)
301   Записывает в GeneratorGraphSetDelegateHandle значение PinnedGenerator->AddGraphSetCallback(MoveTemp(GraphSetDelegate))
305   Записывает в GeneratorVertexInterfaceChangedDelegateHandle значение PinnedGenerator->OnVertexInterfaceDataUpdatedWithChanges.AddSP( AsShared(), &FMetasoundGeneratorHandle::HandleGeneratorVertexInterfaceChanged)
```

<a id="sym-680769"></a>

## Metasound::FMetasoundGeneratorHandle::UnregisterGeneratorEvents

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 311 · function

```
void Metasound::FMetasoundGeneratorHandle::UnregisterGeneratorEvents() const
```

AST · строки 311–324

```
313 Операция — METASOUND_LLM_SCOPE
314 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(FMetasoundGeneratorHandle::UnregisterGeneratorEvents)
316 Вызывает check(IsInGameThread())
318 Если (const TSharedPtr<FMetasoundGenerator> PinnedGenerator = Generator.Pin())
320   Вызывает PinnedGenerator->OnOutputChanged.Remove(GeneratorOutputChangedDelegateHandle)
321   Вызывает PinnedGenerator->RemoveGraphSetCallback(GeneratorGraphSetDelegateHandle)
322   Вызывает PinnedGenerator->OnVertexInterfaceDataUpdatedWithChanges.Remove(GeneratorVertexInterfaceChangedDelegateHandle)
```

<a id="sym-680770"></a>

## Metasound::FMetasoundGeneratorHandle::GetMetaSoundSource

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 326 · function

```
TWeakObjectPtr<UMetaSoundSource> Metasound::FMetasoundGeneratorHandle::GetMetaSoundSource() const
```

AST · строки 326–339

```
328 Операция — METASOUND_LLM_SCOPE
329 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(FMetasoundGeneratorHandle::GetMetaSoundSource)
331 Вызывает check(IsInGameThread())
333 Если (!IsValid())
335   Возвращает nullptr
338 Возвращает Cast<UMetaSoundSource>(AudioComponent->GetSound())
```

<a id="sym-680771"></a>

## Metasound::FMetasoundGeneratorHandle::SendParametersToGenerator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 341 · function

```
void Metasound::FMetasoundGeneratorHandle::SendParametersToGenerator() const
```

AST · строки 341–356

```
343 Операция — METASOUND_LLM_SCOPE
344 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(FMetasoundGeneratorHandle::SendParametersToGenerator)
346 Если (!LatestParameterState.IsValid())
348   Завершает вызов без значения
352 Если (const TSharedPtr<FMetasoundGenerator> PinnedGenerator = Generator.Pin())
354   Вызывает PinnedGenerator->QueueParameterPack(LatestParameterState)
```

<a id="sym-680772"></a>

## Metasound::FMetasoundGeneratorHandle::WatchOutputInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 358 · function

```
bool Metasound::FMetasoundGeneratorHandle::WatchOutputInternal(const FName OutputName,const FWatchOutputUnifiedDelegate & OnOutputValueChanged,const FName AnalyzerName,const FName AnalyzerOutputName)
```

AST · строки 358–387

```
364 Операция — METASOUND_LLM_SCOPE
365 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(FMetasoundGeneratorHandle::WatchOutputInternal)
367 Вызывает check(IsInGameThread())
369 Если (!IsValid())
371   Возвращает false
374 Объявляет — Frontend::FAnalyzerAddress AnalyzerAddress;
375 Если (!TryCreateAnalyzerAddress(OutputName, AnalyzerName, AnalyzerOutputName, AnalyzerAddress))
377   Возвращает false
381 Вызывает CreateOutputWatcher(AnalyzerAddress, OnOutputValueChanged)
384 Вызывает FixUpOutputWatchers()
386 Возвращает true
```

<a id="sym-680773"></a>

## Metasound::FMetasoundGeneratorHandle::UnwatchOutputInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 389 · function

```
bool Metasound::FMetasoundGeneratorHandle::UnwatchOutputInternal(const FName OutputName,const FWatchOutputUnifiedDelegate & OnOutputValueChanged,const FName AnalyzerName,const FName AnalyzerOutputName)
```

AST · строки 389–418

```
395 Операция — METASOUND_LLM_SCOPE
396 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(FMetasoundGeneratorHandle::UnwatchOutputInternal)
398 Вызывает check(IsInGameThread())
400 Если (!IsValid())
402   Возвращает false
405 Объявляет — Frontend::FAnalyzerAddress AnalyzerAddress;
406 Если (!TryCreateAnalyzerAddress(OutputName, AnalyzerName, AnalyzerOutputName, AnalyzerAddress))
408   Возвращает false
412 Вызывает RemoveOutputWatcher(AnalyzerAddress, OnOutputValueChanged)
415 Вызывает FixUpOutputWatchers()
417 Возвращает true
```

<a id="sym-680774"></a>

## Metasound::FMetasoundGeneratorHandle::UpdateOutputWatchersInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 420 · function

```
void Metasound::FMetasoundGeneratorHandle::UpdateOutputWatchersInternal()
```

AST · строки 420–450

```
422 Операция — METASOUND_LLM_SCOPE
423 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(FMetasoundGeneratorHandle::UpdateOutputWatchersInternal)
425 Вызывает check(IsInGameThread())
428 Вызывает OutputWatcherUpdateScheduled.clear()
430 Объявляет — int32 NumDequeued = 0;
432 Цикл с условием — while (TOptional<FOutputPayload> ChangedOutput = ChangedOutputs.Dequeue())
434   Объявляет — const FOutputWatcherKey WatcherKey { ChangedOutput->OutputName, ChangedOutput->AnalyzerName, ChangedOutput->OutputValue.Name };
441   Если (const FOutputWatcher* Watcher = OutputWatchers.Find(WatcherKey))
443     Вызывает Watcher->OnOutputValueChanged.Broadcast(ChangedOutput->OutputName, ChangedOutput->OutputValue)
446   Операция — ++NumDequeued
449 Вызывает ChangedOutputsQueueCount.store(FMath::Max(0, ChangedOutputsQueueCount.load() - NumDequeued))
```

<a id="sym-680775"></a>

## Metasound::FMetasoundGeneratorHandle::TryCreateAnalyzerAddress

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 452 · function

```
bool Metasound::FMetasoundGeneratorHandle::TryCreateAnalyzerAddress(const FName OutputName,const FName AnalyzerName,const FName AnalyzerOutputName,Frontend::FAnalyzerAddress & OutAnalyzerAddress)
```

AST · строки 452–519

```
459 Объявляет — Frontend::FAnalyzerAddress AnalyzerAddress;
460 Записывает в AnalyzerAddress.InstanceID значение GetAudioComponentId()
461 Записывает в AnalyzerAddress.OutputName значение OutputName
462 Записывает в AnalyzerAddress.AnalyzerName значение AnalyzerName
463 Записывает в AnalyzerAddress.AnalyzerMemberName значение AnalyzerOutputName
464 Записывает в AnalyzerAddress.AnalyzerInstanceID значение FGuid::NewGuid()
468 Объявляет — const TWeakObjectPtr<UMetaSoundSource> Source = GetMetaSoundSource();
470 Если (!Source.IsValid())
472   Вызывает UE_LOGF(LogMetaSound, Warning, "Couldn't find the MetaSound Source")
473   Возвращает false
477 Объявляет — const FMetasoundFrontendClassOutput* OutputPtr = Source->GetConstDocument().RootGraph.GetDefaultInterface().Outputs.FindByPredicate( [&AnalyzerAddress](const FMetasoundFrontendClassOutput& Output) { return Output.Name == AnalyzerAddress.OutputName; });
484 Если (nullptr == OutputPtr)
486   Возвращает false
489 Записывает в AnalyzerAddress.NodeID значение OutputPtr->NodeID
490 Записывает в AnalyzerAddress.DataType значение OutputPtr->TypeName
494 Если (AnalyzerAddress.AnalyzerName.IsNone())
496   Если (!PassthroughAnalyzers.Contains(AnalyzerAddress.DataType))
498     Возвращает false
501   Записывает в AnalyzerAddress.AnalyzerName значение PassthroughAnalyzers[AnalyzerAddress.DataType].AnalyzerName
502   Записывает в AnalyzerAddress.AnalyzerMemberName значение PassthroughAnalyzers[AnalyzerAddress.DataType].OutputName
507 Объявляет — using namespace Metasound::Frontend;
508 Объявляет — const IVertexAnalyzerFactory* Factory = IVertexAnalyzerRegistry::Get().FindAnalyzerFactory(AnalyzerAddress.AnalyzerName);
511 Если (nullptr == Factory)
513   Возвращает false
517 Записывает в OutAnalyzerAddress значение AnalyzerAddress
518 Возвращает true
```

<a id="sym-680776"></a>

## Metasound::FMetasoundGeneratorHandle::TryCreateAnalyzerAddress::__anon82e25f9b0102

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 480 · function

```
Metasound::FMetasoundGeneratorHandle::TryCreateAnalyzerAddress::__anon82e25f9b0102(const FMetasoundFrontendClassOutput& Output)
```

Лямбда AST · строки 480–482

```
479 Захват лямбды — [&AnalyzerAddress]
481 Возвращает Output.Name == AnalyzerAddress.OutputName
```

<a id="sym-680777"></a>

## Metasound::FMetasoundGeneratorHandle::FixUpOutputWatchers

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 521 · function

```
void Metasound::FMetasoundGeneratorHandle::FixUpOutputWatchers()
```

AST · строки 521–550

```
523 Операция — METASOUND_LLM_SCOPE
524 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(FMetasoundGeneratorHandle::FixUpOutputWatchers)
526 Вызывает check(IsInGameThread())
528 Если (!IsValid())
530   Завершает вызов без значения
533 Если (const TSharedPtr<FMetasoundGenerator> PinnedGenerator = Generator.Pin())
538   Перебор — for (const auto& Watcher : OutputWatchers)
540     Если (Watcher.Value.OnOutputValueChanged.IsBound())
542       Вызывает PinnedGenerator->AddOutputVertexAnalyzer(Watcher.Value.AnalyzerAddress)
544     Иначе
546       Вызывает PinnedGenerator->RemoveOutputVertexAnalyzer(Watcher.Value.AnalyzerAddress)
```

<a id="sym-680778"></a>

## Metasound::FMetasoundGeneratorHandle::CreateOutputWatcher

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 552 · function

```
void Metasound::FMetasoundGeneratorHandle::CreateOutputWatcher(const Frontend::FAnalyzerAddress & AnalyzerAddress,const FWatchOutputUnifiedDelegate & OnOutputValueChanged)
```

AST · строки 552–578

```
556 Операция — METASOUND_LLM_SCOPE
557 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(FMetasoundGeneratorHandle::CreateOutputWatcher)
559 Вызывает check(IsInGameThread())
562 Объявляет — const FOutputWatcherKey WatcherKey { AnalyzerAddress.OutputName, AnalyzerAddress.AnalyzerName, AnalyzerAddress.AnalyzerMemberName };
569 Если (FOutputWatcher* Watcher = OutputWatchers.Find(WatcherKey))
571   Вызывает Watcher->OnOutputValueChanged.Add(OnOutputValueChanged)
574 Иначе
576   Вызывает OutputWatchers.Emplace(WatcherKey, { AnalyzerAddress, OnOutputValueChanged })
```

<a id="sym-680779"></a>

## Metasound::FMetasoundGeneratorHandle::RemoveOutputWatcher

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 580 · function

```
void Metasound::FMetasoundGeneratorHandle::RemoveOutputWatcher(const Frontend::FAnalyzerAddress & AnalyzerAddress,const FWatchOutputUnifiedDelegate & OnOutputValueChanged)
```

AST · строки 580–601

```
584 Операция — METASOUND_LLM_SCOPE
585 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(FMetasoundGeneratorHandle::RemoveOutputWatcher)
587 Вызывает check(IsInGameThread())
590 Объявляет — const FOutputWatcherKey WatcherKey { AnalyzerAddress.OutputName, AnalyzerAddress.AnalyzerName, AnalyzerAddress.AnalyzerMemberName };
597 Если (FOutputWatcher* Watcher = OutputWatchers.Find(WatcherKey))
599   Вызывает Watcher->OnOutputValueChanged.Remove(OnOutputValueChanged)
```

<a id="sym-680780"></a>

## Metasound::FMetasoundGeneratorHandle::HandleGeneratorCreated

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 603 · function

```
void Metasound::FMetasoundGeneratorHandle::HandleGeneratorCreated(const FGeneratorInstanceInfo & GeneratorInfo)
```

AST · строки 603–621

```
605 Операция — METASOUND_LLM_SCOPE
606 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(FMetasoundGeneratorHandle::HandleGeneratorCreated)
608 Если (GeneratorInfo.AudioComponentID == GetAudioComponentId())
610   Записывает в CurrentGeneratorInstanceID значение GeneratorInfo.InstanceID
613   Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [WeakThis = AsWeak(), WeakGenerator = GeneratorInfo.Generator]() { if (const TSharedPtr<FMetasoundGeneratorHandle> PinnedThis = WeakThis.Pin()) { PinnedThis->SetGenerator(TWeakPtr<FMetasoundGenerator>(WeakGenerator)); } })
```

<a id="sym-680781"></a>

## Metasound::FMetasoundGeneratorHandle::HandleGeneratorCreated::__anon82e25f9b0202

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 614 · function

```
Metasound::FMetasoundGeneratorHandle::HandleGeneratorCreated::__anon82e25f9b0202()
```

Лямбда AST · строки 614–619

```
613 Захват лямбды — [WeakThis = AsWeak(), WeakGenerator = GeneratorInfo.Generator]
615 Если (const TSharedPtr<FMetasoundGeneratorHandle> PinnedThis = WeakThis.Pin())
617   Вызывает PinnedThis->SetGenerator(TWeakPtr<FMetasoundGenerator>(WeakGenerator))
```

<a id="sym-680782"></a>

## Metasound::FMetasoundGeneratorHandle::HandleGeneratorDestroyed

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 623 · function

```
void Metasound::FMetasoundGeneratorHandle::HandleGeneratorDestroyed(const FGeneratorInstanceInfo & GeneratorInfo)
```

AST · строки 623–639

```
625 Операция — METASOUND_LLM_SCOPE
626 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(FMetasoundGeneratorHandle::HandleGeneratorDestroyed)
628 Если (GeneratorInfo.AudioComponentID == GetAudioComponentId() && GeneratorInfo.InstanceID == CurrentGeneratorInstanceID)
631   Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [WeakThis = AsWeak()]() { if (const TSharedPtr<FMetasoundGeneratorHandle> PinnedThis = WeakThis.Pin()) { PinnedThis->SetGenerator(nullptr); } })
```

<a id="sym-680783"></a>

## Metasound::FMetasoundGeneratorHandle::HandleGeneratorDestroyed::__anon82e25f9b0302

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 632 · function

```
Metasound::FMetasoundGeneratorHandle::HandleGeneratorDestroyed::__anon82e25f9b0302()
```

Лямбда AST · строки 632–637

```
631 Захват лямбды — [WeakThis = AsWeak()]
633 Если (const TSharedPtr<FMetasoundGeneratorHandle> PinnedThis = WeakThis.Pin())
635   Вызывает PinnedThis->SetGenerator(nullptr)
```

<a id="sym-680784"></a>

## Metasound::FMetasoundGeneratorHandle::HandleGeneratorGraphSet

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 641 · function

```
void Metasound::FMetasoundGeneratorHandle::HandleGeneratorGraphSet()
```

AST · строки 641–660

```
643 Операция — METASOUND_LLM_SCOPE
644 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(FMetasoundGeneratorHandle::HandleGeneratorGraphSet)
647 Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [WeakThis = AsWeak()]() { if (const TSharedPtr<FMetasoundGeneratorHandle> PinnedThis = WeakThis.Pin()) { PinnedThis->SendParametersToGenerator(); PinnedThis->FixUpOutputWatchers(); if (PinnedThis->OnGraphUpdated.IsBound()) { PinnedThis->OnGraphUpdated.Execute(); } } })
```

<a id="sym-680785"></a>

## Metasound::FMetasoundGeneratorHandle::HandleGeneratorGraphSet::__anon82e25f9b0402

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 648 · function

```
Metasound::FMetasoundGeneratorHandle::HandleGeneratorGraphSet::__anon82e25f9b0402()
```

Лямбда AST · строки 648–659

```
647 Захват лямбды — [WeakThis = AsWeak()]
649 Если (const TSharedPtr<FMetasoundGeneratorHandle> PinnedThis = WeakThis.Pin())
651   Вызывает PinnedThis->SendParametersToGenerator()
652   Вызывает PinnedThis->FixUpOutputWatchers()
654   Если (PinnedThis->OnGraphUpdated.IsBound())
656     Вызывает PinnedThis->OnGraphUpdated.Execute()
```

<a id="sym-680786"></a>

## Metasound::FMetasoundGeneratorHandle::HandleGeneratorVertexInterfaceChanged

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 662 · function

```
void Metasound::FMetasoundGeneratorHandle::HandleGeneratorVertexInterfaceChanged(const TArray<FVertexInterfaceChange> & VertexInterfaceChanges)
```

AST с фрагментами · строки 662–688

```
664 Операция — METASOUND_LLM_SCOPE
665 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(FMetasoundGeneratorHandle::HandleGeneratorVertexInterfaceChanged)
668 Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [WeakThis = AsWeak(), VertexInterfaceChanges]() { if (const TSharedPtr<FMetasoundGeneratorHandle> PinnedThis = WeakThis.Pin()) { PinnedThis->SendParametersToGenerator(); PinnedThis->FixUpOutputWatchers(); PRAGMA_DISABLE_DEPRECATION_WARNINGS if (PinnedThis->OnGeneratorIOUpdated.IsBound()) { PinnedThis->OnGeneratorIOUpdated.Execute(); } PRAGMA_ENABLE_DEPRECATION_WARNINGS if (PinnedThis->OnGeneratorIOUpdatedWithChanges.IsBound()) { PinnedThis->OnGeneratorIOUpdatedWithChanges.Execute(VertexInterfaceChanges); } } })
```

<a id="sym-680787"></a>

## Metasound::FMetasoundGeneratorHandle::HandleGeneratorVertexInterfaceChanged::__anon82e25f9b0502

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 669 · function

```
Metasound::FMetasoundGeneratorHandle::HandleGeneratorVertexInterfaceChanged::__anon82e25f9b0502()
```

Лямбда AST с фрагментами · строки 669–687

```
668 Захват лямбды — [WeakThis = AsWeak(), VertexInterfaceChanges]
670 Если (const TSharedPtr<FMetasoundGeneratorHandle> PinnedThis = WeakThis.Pin())
672   Вызывает PinnedThis->SendParametersToGenerator()
673   Вызывает PinnedThis->FixUpOutputWatchers()
675   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (PinnedThis->OnGeneratorIOUpdated.IsBound())
678   Вызывает PinnedThis->OnGeneratorIOUpdated.Execute()
680   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (PinnedThis->OnGeneratorIOUpdatedWithChanges.IsBound())
684   Вызывает PinnedThis->OnGeneratorIOUpdatedWithChanges.Execute(VertexInterfaceChanges)
```

<a id="sym-680788"></a>

## Metasound::FMetasoundGeneratorHandle::HandleOutputChanged

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 690 · function

```
void Metasound::FMetasoundGeneratorHandle::HandleOutputChanged(FName AnalyzerName,FName OutputName,FName AnalyzerOutputName,TSharedPtr<IOutputStorage> OutputData)
```

AST · строки 690–726

```
696 Операция — METASOUND_LLM_SCOPE
697 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(FMetasoundGeneratorHandle::HandleOutputChanged)
699 Если (ChangedOutputsQueueCount >= ChangedOutputsQueueMax)
702   Если (ChangedOutputsQueueShouldLogIfFull.load())
704     Вызывает UE_LOGF(LogMetaSound, Warning, "UMetasoundGeneratorHandle output queue is full.")
705     Вызывает ChangedOutputsQueueShouldLogIfFull.store(false)
708   Завершает вызов без значения
711 Вызывает ChangedOutputs.Enqueue(AnalyzerName, OutputName, AnalyzerOutputName, OutputData)
712 Вызывает ChangedOutputsQueueCount.fetch_add(1)
715 Если (!OutputWatcherUpdateScheduled.test_and_set())
718   Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [WeakThis = AsWeak()]() { if (const TSharedPtr<FMetasoundGeneratorHandle> PinnedThis = WeakThis.Pin()) { PinnedThis->UpdateOutputWatchersInternal(); } })
```

<a id="sym-680789"></a>

## Metasound::FMetasoundGeneratorHandle::HandleOutputChanged::__anon82e25f9b0602

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 719 · function

```
Metasound::FMetasoundGeneratorHandle::HandleOutputChanged::__anon82e25f9b0602()
```

Лямбда AST · строки 719–724

```
718 Захват лямбды — [WeakThis = AsWeak()]
720 Если (const TSharedPtr<FMetasoundGeneratorHandle> PinnedThis = WeakThis.Pin())
722   Вызывает PinnedThis->UpdateOutputWatchersInternal()
```

<a id="sym-680790"></a>

## UMetasoundGeneratorHandle::CreateMetaSoundGeneratorHandle

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 729 · function

```
UMetasoundGeneratorHandle * UMetasoundGeneratorHandle::CreateMetaSoundGeneratorHandle(UAudioComponent * OnComponent)
```

AST · строки 729–741

```
731 Операция — METASOUND_LLM_SCOPE
732 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(UMetasoundGeneratorHandle::CreateMetaSoundGeneratorHandle)
734 Если (!OnComponent)
736   Возвращает nullptr
739 Объявляет — UMetasoundGeneratorHandle* Handle = NewObject<UMetasoundGeneratorHandle>();
740 Возвращает Handle->InitGeneratorHandle(OnComponent) ? Handle : nullptr
```

<a id="sym-680791"></a>

## UMetasoundGeneratorHandle::BeginDestroy

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 743 · function

```
void UMetasoundGeneratorHandle::BeginDestroy()
```

AST · строки 743–748

```
745 Вызывает Super::BeginDestroy()
747 Вызывает GeneratorHandle.Reset()
```

<a id="sym-680792"></a>

## UMetasoundGeneratorHandle::IsValid

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 750 · function

```
bool UMetasoundGeneratorHandle::IsValid() const
```

AST · строки 750–753

```
752 Возвращает GeneratorHandle.IsValid() && GeneratorHandle->IsValid()
```

<a id="sym-680793"></a>

## UMetasoundGeneratorHandle::GetAudioComponentId

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 755 · function

```
uint64 UMetasoundGeneratorHandle::GetAudioComponentId() const
```

AST · строки 755–758

```
757 Возвращает IsValid() ? GeneratorHandle->GetAudioComponentId() : INDEX_NONE
```

<a id="sym-680794"></a>

## UMetasoundGeneratorHandle::ApplyParameterPack

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 760 · function

```
bool UMetasoundGeneratorHandle::ApplyParameterPack(UMetasoundParameterPack * Pack)
```

AST · строки 760–777

```
762 Операция — METASOUND_LLM_SCOPE
763 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(UMetasoundGeneratorHandle::ApplyParameterPack)
765 Если (nullptr == Pack)
767   Возвращает false
770 Если (IsValid())
772   Вызывает GeneratorHandle->UpdateParameters(*Pack)
773   Возвращает true
776 Возвращает false
```

<a id="sym-680795"></a>

## UMetasoundGeneratorHandle::GetGenerator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 779 · function

```
TSharedPtr<Metasound::FMetasoundGenerator> UMetasoundGeneratorHandle::GetGenerator() const
```

AST · строки 779–782

```
781 Возвращает IsValid() ? GeneratorHandle->GetGenerator() : nullptr
```

<a id="sym-680796"></a>

## UMetasoundGeneratorHandle::AddGraphSetCallback

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 784 · function

```
FDelegateHandle UMetasoundGeneratorHandle::AddGraphSetCallback(FOnSetGraph::FDelegate && Delegate)
```

AST · строки 784–787

```
786 Возвращает OnGeneratorsGraphChanged.Add(MoveTemp(Delegate))
```

<a id="sym-680797"></a>

## UMetasoundGeneratorHandle::RemoveGraphSetCallback

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 789 · function

```
bool UMetasoundGeneratorHandle::RemoveGraphSetCallback(const FDelegateHandle & Handle)
```

Возвращает результат OnGeneratorsGraphChanged.Remove с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 789–792

```
791 Возвращает OnGeneratorsGraphChanged.Remove(Handle)
```

<a id="sym-680798"></a>

## UMetasoundGeneratorHandle::TryCreateAnalyzerAddress

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 794 · function

```
bool UMetasoundGeneratorHandle::TryCreateAnalyzerAddress(const FName OutputName,const FName AnalyzerName,const FName AnalyzerOutputName,Metasound::Frontend::FAnalyzerAddress & OutAnalyzerAddress)
```

AST · строки 794–805

```
796 Операция — METASOUND_LLM_SCOPE
797 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(UMetasoundGeneratorHandle::WatchOutput)
799 Если (!IsValid())
801   Возвращает false
804 Возвращает GeneratorHandle->TryCreateAnalyzerAddress(OutputName, AnalyzerName, AnalyzerOutputName, OutAnalyzerAddress)
```

<a id="sym-680799"></a>

## UMetasoundGeneratorHandle::WatchOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 807 · function

```
bool UMetasoundGeneratorHandle::WatchOutput(const FName OutputName,const FOnMetasoundOutputValueChanged & OnOutputValueChanged,const FName AnalyzerName,const FName AnalyzerOutputName)
```

AST · строки 807–822

```
813 Операция — METASOUND_LLM_SCOPE
814 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(UMetasoundGeneratorHandle::WatchOutput)
816 Если (!IsValid())
818   Возвращает false
821 Возвращает GeneratorHandle->WatchOutput(OutputName, OnOutputValueChanged, AnalyzerName, AnalyzerOutputName)
```

<a id="sym-680800"></a>

## UMetasoundGeneratorHandle::WatchOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 824 · function

```
bool UMetasoundGeneratorHandle::WatchOutput(const FName OutputName,const FOnMetasoundOutputValueChangedNative & OnOutputValueChanged,const FName AnalyzerName,const FName AnalyzerOutputName)
```

AST · строки 824–839

```
830 Операция — METASOUND_LLM_SCOPE
831 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(UMetasoundGeneratorHandle::WatchOutput)
833 Если (!IsValid())
835   Возвращает false
838 Возвращает GeneratorHandle->WatchOutput(OutputName, OnOutputValueChanged, AnalyzerName, AnalyzerOutputName)
```

<a id="sym-680801"></a>

## UMetasoundGeneratorHandle::RegisterPassthroughAnalyzerForType

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 841 · function

```
void UMetasoundGeneratorHandle::RegisterPassthroughAnalyzerForType(const FName TypeName,const FName AnalyzerName,const FName OutputName)
```

Передаёт управление Metasound::FMetasoundGeneratorHandle::RegisterPassthroughAnalyzerForType с аргументами TypeName, AnalyzerName, OutputName. Сам вызов записан как отдельная инструкция.

AST · строки 841–847

```
846 Вызывает Metasound::FMetasoundGeneratorHandle::RegisterPassthroughAnalyzerForType(TypeName, AnalyzerName, OutputName)
```

<a id="sym-680802"></a>

## UMetasoundGeneratorHandle::UpdateWatchers

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 849 · function

```
void UMetasoundGeneratorHandle::UpdateWatchers() const
```

AST · строки 849–852

```
850 Пустое тело функции.
```

<a id="sym-680803"></a>

## UMetasoundGeneratorHandle::EnableRuntimeRenderTiming

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 854 · function

```
void UMetasoundGeneratorHandle::EnableRuntimeRenderTiming(const bool Enable) const
```

AST · строки 854–860

```
856 Если (IsValid())
858   Вызывает GeneratorHandle->EnableRuntimeRenderTiming(Enable)
```

<a id="sym-680804"></a>

## UMetasoundGeneratorHandle::GetCPUCoreUtilization

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 862 · function

```
double UMetasoundGeneratorHandle::GetCPUCoreUtilization() const
```

AST · строки 862–870

```
864 Если (IsValid())
866   Возвращает GeneratorHandle->GetCPUCoreUtilization()
869 Возвращает 0
```

<a id="sym-680805"></a>

## UMetasoundGeneratorHandle::InitGeneratorHandle

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 872 · function

```
bool UMetasoundGeneratorHandle::InitGeneratorHandle(TWeakObjectPtr<UAudioComponent> && AudioComponent)
```

AST с фрагментами · строки 872–915

```
874 Записывает в GeneratorHandle значение Metasound::FMetasoundGeneratorHandle::Create(MoveTemp(AudioComponent))
876 Если (!GeneratorHandle.IsValid())
878   Возвращает false
885 Вызывает GeneratorHandle->OnGeneratorSet.BindLambda([this](TWeakPtr<Metasound::FMetasoundGenerator>&& Generator) { if (Generator.IsValid()) { OnGeneratorHandleAttached.Broadcast(); } else { OnGeneratorHandleDetached.Broadcast(); } })
897 Вызывает GeneratorHandle->OnGraphUpdated.BindLambda([this]() { OnGeneratorsGraphChanged.Broadcast(); })
902 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS GeneratorHandle->OnGeneratorIOUpdated.BindLambda([this]() { OnIOUpdated.Broadcast(); });
907 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS GeneratorHandle->OnGeneratorIOUpdatedWithChanges.BindLambda([this](const TArray<Metasound::FVertexInterfaceChange>& VertexInterfaceChanges) { OnIOUpdatedWithChanges.Broadcast(VertexInterfaceChanges); });
914 Возвращает true
```

<a id="sym-680806"></a>

## UMetasoundGeneratorHandle::InitGeneratorHandle::__anon82e25f9b0702

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 886 · function

```
UMetasoundGeneratorHandle::InitGeneratorHandle::__anon82e25f9b0702(TWeakPtr<Metasound::FMetasoundGenerator>&& Generator)
```

Лямбда AST · строки 886–895

```
885 Захват лямбды — [this]
887 Если (Generator.IsValid())
889   Вызывает OnGeneratorHandleAttached.Broadcast()
891 Иначе
893   Вызывает OnGeneratorHandleDetached.Broadcast()
```

<a id="sym-680807"></a>

## UMetasoundGeneratorHandle::InitGeneratorHandle::__anon82e25f9b0802

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 898 · function

```
UMetasoundGeneratorHandle::InitGeneratorHandle::__anon82e25f9b0802()
```

Лямбда AST · строки 898–900

```
897 Захват лямбды — [this]
899 Вызывает OnGeneratorsGraphChanged.Broadcast()
```

<a id="sym-680808"></a>

## UMetasoundGeneratorHandle::InitGeneratorHandle::__anon82e25f9b0902

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 904 · function

```
UMetasoundGeneratorHandle::InitGeneratorHandle::__anon82e25f9b0902()
```

Лямбда AST · строки 904–906

```
903 Захват лямбды — [this]
905 Вызывает OnIOUpdated.Broadcast()
```

<a id="sym-680809"></a>

## UMetasoundGeneratorHandle::InitGeneratorHandle::__anon82e25f9b0a02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundGeneratorHandle.cpp, строка 910 · function

```
UMetasoundGeneratorHandle::InitGeneratorHandle::__anon82e25f9b0a02(const TArray<Metasound::FVertexInterfaceChange>& VertexInterfaceChanges)
```

Лямбда AST · строки 910–912

```
909 Захват лямбды — [this]
911 Вызывает OnIOUpdatedWithChanges.Broadcast(VertexInterfaceChanges)
```

<a id="sym-680810"></a>

## Metasound::OperatorCachePrivate::CreateInitParams

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundOperatorCacheSubsystem.cpp, строка 23 · function

```
TOptional<FGeneratorInitParams> Metasound::OperatorCachePrivate::CreateInitParams(UMetaSoundSource & InMetaSound,const FSoundGeneratorInitParams & InParams)
```

AST · строки 23–61

```
25 Объявляет — using namespace Metasound::Frontend;
26 Объявляет — using namespace Metasound::Engine;
27 Объявляет — using namespace Metasound::SourcePrivate;
30 Если (InMetaSound.IsDynamic())
32   Возвращает { }
35 Объявляет — FOperatorSettings InSettings = InMetaSound.GetOperatorSettings(static_cast<FSampleRate>(InParams.SampleRate));
36 Объявляет — FMetasoundEnvironment Environment = InMetaSound.CreateEnvironment(InParams);
38 Объявляет — FOperatorBuilderSettings BuilderSettings = FOperatorBuilderSettings::GetDefaultSettings();
40 Записывает в BuilderSettings.bPopulateInternalDataReferences значение InParams.bIsPreviewSound
44 Объявляет — const UMetaSoundSource::FResolvedSourceFormat ResolvedFormat = InMetaSound.ResolveSourceFormatAndNumChannels(InParams, {}, Environment);
45 Если (ResolvedFormat.NumChannels == INDEX_NONE)
47   Возвращает {}
50 Возвращает FGeneratorInitParams { .OperatorSettings = InSettings, .BuilderSettings = MoveTemp(BuilderSettings), .Graph = { }, // Will be retrieved from the FrontEnd Registry in FOperatorPool::BuildAndAddOperator() .Environment = Environment, .AudioOutputNames = InMetaSound.GetOutputAudioChannelOrder(), .bBuildSynchronous = true, .AssetPath = FTopLevelAssetPath(&InMetaSound), .SourceFormatName = ResolvedFormat.SourceFormatName, }
```

<a id="sym-680811"></a>

## UMetaSoundCacheSubsystem::ShouldCreateSubsystem

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundOperatorCacheSubsystem.cpp, строка 64 · function

```
bool UMetaSoundCacheSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

AST · строки 64–67

```
66 Возвращает !IsRunningDedicatedServer()
```

<a id="sym-680812"></a>

## UMetaSoundCacheSubsystem::Initialize

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundOperatorCacheSubsystem.cpp, строка 69 · function

```
void UMetaSoundCacheSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 69–85

```
71 Объявляет — using namespace Audio;
72 Объявляет — using namespace Metasound;
74 Объявляет — const FMixerDevice* MixerDevice = GetMixerDevice();
76 Если (ensure(MixerDevice))
78   Записывает в BuildParams.AudioDeviceID значение GetAudioDeviceHandle().GetDeviceID()
79   Записывает в BuildParams.SampleRate значение MixerDevice->GetSampleRate()
80   Записывает в BuildParams.AudioMixerNumOutputFrames значение MixerDevice->GetNumOutputFrames()
81   Записывает в BuildParams.NumChannels значение MixerDevice->GetNumDeviceChannels()
82   Записывает в BuildParams.NumFramesPerCallback значение 0
83   Записывает в BuildParams.InstanceID значение 0
```

<a id="sym-680813"></a>

## UMetaSoundCacheSubsystem::Update

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundOperatorCacheSubsystem.cpp, строка 87 · function

```
void UMetaSoundCacheSubsystem::Update()
```

AST · строки 87–96

```
89 Ветка препроцессора — #if METASOUND_OPERATORCACHEPROFILER_ENABLED
90   Объявляет — using namespace Metasound;
91   Если (TSharedPtr<FOperatorPool> OperatorPool = FModuleManager::GetModuleChecked<IMetasoundGeneratorModule>("MetasoundGenerator").GetOperatorPool())
93     Вызывает OperatorPool->UpdateHitRateTracker()
```

<a id="sym-680814"></a>

## UMetaSoundCacheSubsystem::PrecacheMetaSoundInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundOperatorCacheSubsystem.cpp, строка 98 · function

```
void UMetaSoundCacheSubsystem::PrecacheMetaSoundInternal(UMetaSoundSource * InMetaSound,int32 InNumInstances,bool bTouchExisting)
```

AST · строки 98–164

```
100 Объявляет — using namespace Audio;
101 Объявляет — using namespace Metasound;
102 Объявляет — using namespace Metasound::Frontend;
104 Если (!OperatorCachePrivate::bOperatorPrecacheEnabled)
106   Вызывает UE_LOGF(LogMetaSound, Log, "Ignoring PrecacheMetaSound request since au.MetaSound.OperatorCache.EnablePrecache is false.")
107   Завершает вызов без значения
110 Объявляет — IMetasoundGeneratorModule* Module = FModuleManager::GetModulePtr<IMetasoundGeneratorModule>("MetasoundGenerator");
111 Если (!ensure(Module))
113   Завершает вызов без значения
116 Объявляет — TSharedPtr<FOperatorPool> OperatorPool = Module->GetOperatorPool();
117 Если (!ensure(OperatorPool))
119   Завершает вызов без значения
122 Если (!InMetaSound)
124   Вызывает UE_LOGF(LogMetaSound, Error, "PrecacheMetaSound called without being provided a MetaSound, ignoring request")
125   Завершает вызов без значения
128 Если (InNumInstances < 1)
130   Вызывает UE_LOGF(LogMetaSound, Error, "PrecacheMetaSound called with invalid NumInstances %i, ignoring request", InNumInstances)
131   Завершает вызов без значения
134 Вызывает InMetaSound->InitResources()
136 Записывает в BuildParams.GraphName значение InMetaSound->GetOwningAssetName()
137 Объявляет — TOptional<FGeneratorInitParams> InitParams = OperatorCachePrivate::CreateInitParams(*InMetaSound, BuildParams);
138 Если (!InitParams.IsSet())
140   Завершает вызов без значения
145 Объявляет — const UMetaSoundSource& NoninflatableSource = InMetaSound->FindFirstNoninflatableSource(InitParams->Environment, [](const UMetaSoundSource&){});
147 Объявляет — FGuid AssetID;
148 Объявляет — const FMetasoundFrontendClassName& ClassName = InMetaSound->GetConstDocument().RootGraph.Metadata.GetClassName();
149 Если (!IMetaSoundAssetManager::GetChecked().TryGetAssetIDFromClassName(ClassName, AssetID))
151   Вызывает UE_LOGF(LogMetaSound, Warning, "Failed to retrieve MetaSoundClassName when precaching operator for MetaSound '%ls'", *InMetaSound->GetPathName())
152   Завершает вызов без значения
155 Объявляет — TUniquePtr<FOperatorBuildData> Data = MakeUnique<FOperatorBuildData>( MoveTemp(InitParams.GetValue()) , NoninflatableSource.GetGraphRegistryKey() , AssetID , InNumInstances , bTouchExisting );
163 Вызывает OperatorPool->BuildAndAddOperator(MoveTemp(Data))
```

<a id="sym-680815"></a>

## UMetaSoundCacheSubsystem::PrecacheMetaSoundInternal::__anon63054c970102

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundOperatorCacheSubsystem.cpp, строка 145 · function

```
UMetaSoundCacheSubsystem::PrecacheMetaSoundInternal::__anon63054c970102(const UMetaSoundSource&)
```

Лямбда AST · строки 145–145

```
145 Захват лямбды — []
145 Пустое тело функции.
```

<a id="sym-680816"></a>

## UMetaSoundCacheSubsystem::PrecacheMetaSound

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundOperatorCacheSubsystem.cpp, строка 166 · function

```
void UMetaSoundCacheSubsystem::PrecacheMetaSound(UMetaSoundSource * InMetaSound,int32 InNumInstances)
```

AST · строки 166–170

```
168 Объявляет — constexpr bool bTouchExisting = false;
169 Вызывает PrecacheMetaSoundInternal(InMetaSound, InNumInstances, bTouchExisting)
```

<a id="sym-680817"></a>

## UMetaSoundCacheSubsystem::TouchOrPrecacheMetaSound

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundOperatorCacheSubsystem.cpp, строка 172 · function

```
void UMetaSoundCacheSubsystem::TouchOrPrecacheMetaSound(UMetaSoundSource * InMetaSound,int32 InNumInstances)
```

AST · строки 172–176

```
174 Объявляет — constexpr bool bTouchExisting = true;
175 Вызывает PrecacheMetaSoundInternal(InMetaSound, InNumInstances, bTouchExisting)
```

<a id="sym-680818"></a>

## UMetaSoundCacheSubsystem::RemoveCachedOperatorsForMetaSound

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundOperatorCacheSubsystem.cpp, строка 178 · function

```
void UMetaSoundCacheSubsystem::RemoveCachedOperatorsForMetaSound(UMetaSoundSource * InMetaSound)
```

AST · строки 178–211

```
180 Объявляет — using namespace Metasound;
181 Объявляет — using namespace Metasound::Frontend;
186 Если (!InMetaSound)
188   Вызывает UE_LOGF(LogMetaSound, Warning, "Remove Cached Operators called without being provided a MetaSound, ignoring request")
189   Завершает вызов без значения
192 Объявляет — IMetasoundGeneratorModule* Module = FModuleManager::GetModulePtr<IMetasoundGeneratorModule>("MetasoundGenerator");
193 Если (!ensure(Module))
195   Завершает вызов без значения
198 Если (TSharedPtr<FOperatorPool> OperatorPool = Module->GetOperatorPool())
200   Объявляет — FGuid AssetID;
201   Объявляет — const FMetasoundFrontendClassName& ClassName = InMetaSound->GetConstDocument().RootGraph.Metadata.GetClassName();
202   Если (IMetaSoundAssetManager::GetChecked().TryGetAssetIDFromClassName(ClassName, AssetID))
204     Вызывает OperatorPool->RemoveOperatorsWithAssetClassID(AssetID)
206   Иначе
208     Вызывает UE_LOGF(LogMetaSound, Warning, "Failed to retrieve MetaSoundClassName when removing cached operator for MetaSound '%ls'", *InMetaSound->GetPathName())
```

<a id="sym-680819"></a>

## FMetaSoundOutput::FMetaSoundOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundOutput.cpp, строка 10 · function

```
FMetaSoundOutput::FMetaSoundOutput(const FMetaSoundOutput & Other)
```

AST · строки 10–18

```
12 Записывает в Name значение Other.Name
14 Если (Other.IsValid())
16   Записывает в Data значение Other.Data->Clone()
```

<a id="sym-680820"></a>

## FMetaSoundOutput::operator =

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundOutput.cpp, строка 20 · function

```
FMetaSoundOutput & FMetaSoundOutput::operator =(const FMetaSoundOutput & Other)
```

Границы Ctags · строки 20–33

```
22 Если (this != &Other)
24   Записывает в this->Name значение Other.Name
26   Если (Other.IsValid())
28     Записывает в Data значение Other.Data->Clone()
32 Возвращает *this
```

<a id="sym-680821"></a>

## FMetaSoundOutput::FMetaSoundOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundOutput.cpp, строка 35 · function

```
FMetaSoundOutput::FMetaSoundOutput(FMetaSoundOutput && Other)
```

AST · строки 35–39

```
37 Записывает в Name значение MoveTemp(Other.Name)
38 Записывает в Data значение MoveTemp(Other.Data)
```

<a id="sym-680822"></a>

## FMetaSoundOutput::operator =

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundOutput.cpp, строка 41 · function

```
FMetaSoundOutput & FMetaSoundOutput::operator =(FMetaSoundOutput && Other)
```

Границы Ctags · строки 41–50

```
43 Если (this != &Other)
45   Записывает в Name значение MoveTemp(Other.Name)
46   Записывает в Data значение MoveTemp(Other.Data)
49 Возвращает *this
```

<a id="sym-680823"></a>

## FMetaSoundOutput::FMetaSoundOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundOutput.cpp, строка 52 · function

```
FMetaSoundOutput::FMetaSoundOutput(FName InName,const TSharedPtr<Metasound::IOutputStorage> & InData)
```

AST · строки 52–59

```
54 Записывает в Name значение MoveTemp(InName)
55 Если (InData.IsValid())
57   Записывает в Data значение InData->Clone()
```

<a id="sym-680824"></a>

## FMetaSoundOutput::IsValid

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundOutput.cpp, строка 61 · function

```
bool FMetaSoundOutput::IsValid() const
```

Результат определяет оператор != для левого операнда nullptr и правого операнда Data.

AST · строки 61–64

```
63 Возвращает nullptr != Data
```

<a id="sym-680825"></a>

## FMetaSoundOutput::GetDataTypeName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundOutput.cpp, строка 66 · function

```
FName FMetaSoundOutput::GetDataTypeName() const
```

AST · строки 66–69

```
68 Возвращает IsValid() ? Data->GetDataTypeName() : FName()
```

<a id="sym-680826"></a>

## UMetasoundOutputBlueprintAccess::IsFloat

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundOutput.cpp, строка 71 · function

```
bool UMetasoundOutputBlueprintAccess::IsFloat(const FMetaSoundOutput & Output)
```

AST · строки 71–74

```
73 Возвращает Output.IsType<float>()
```

<a id="sym-680827"></a>

## UMetasoundOutputBlueprintAccess::GetFloat

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundOutput.cpp, строка 76 · function

```
float UMetasoundOutputBlueprintAccess::GetFloat(const FMetaSoundOutput & Output,bool & Success)
```

AST · строки 76–81

```
78 Объявляет — float Value = 0;
79 Записывает в Success значение Output.Get(Value)
80 Возвращает Value
```

<a id="sym-680828"></a>

## UMetasoundOutputBlueprintAccess::IsInt32

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundOutput.cpp, строка 83 · function

```
bool UMetasoundOutputBlueprintAccess::IsInt32(const FMetaSoundOutput & Output)
```

AST · строки 83–86

```
85 Возвращает Output.IsType<int32>()
```

<a id="sym-680829"></a>

## UMetasoundOutputBlueprintAccess::GetInt32

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundOutput.cpp, строка 88 · function

```
int32 UMetasoundOutputBlueprintAccess::GetInt32(const FMetaSoundOutput & Output,bool & Success)
```

AST · строки 88–93

```
90 Объявляет — int32 Value = 0;
91 Записывает в Success значение Output.Get(Value)
92 Возвращает Value
```

<a id="sym-680830"></a>

## UMetasoundOutputBlueprintAccess::IsBool

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundOutput.cpp, строка 95 · function

```
bool UMetasoundOutputBlueprintAccess::IsBool(const FMetaSoundOutput & Output)
```

AST · строки 95–98

```
97 Возвращает Output.IsType<bool>()
```

<a id="sym-680831"></a>

## UMetasoundOutputBlueprintAccess::GetBool

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundOutput.cpp, строка 100 · function

```
bool UMetasoundOutputBlueprintAccess::GetBool(const FMetaSoundOutput & Output,bool & Success)
```

AST · строки 100–105

```
102 Объявляет — bool Value = false;
103 Записывает в Success значение Output.Get(Value)
104 Возвращает Value
```

<a id="sym-680832"></a>

## UMetasoundOutputBlueprintAccess::IsString

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundOutput.cpp, строка 107 · function

```
bool UMetasoundOutputBlueprintAccess::IsString(const FMetaSoundOutput & Output)
```

AST · строки 107–110

```
109 Возвращает Output.IsType<FString>()
```

<a id="sym-680833"></a>

## UMetasoundOutputBlueprintAccess::GetString

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundOutput.cpp, строка 112 · function

```
FString UMetasoundOutputBlueprintAccess::GetString(const FMetaSoundOutput & Output,bool & Success)
```

AST · строки 112–117

```
114 Объявляет — FString Value;
115 Записывает в Success значение Output.Get(Value)
116 Возвращает Value
```

<a id="sym-680834"></a>

## UMetasoundOutputBlueprintAccess::IsTime

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundOutput.cpp, строка 119 · function

```
bool UMetasoundOutputBlueprintAccess::IsTime(const FMetaSoundOutput & Output)
```

AST · строки 119–122

```
121 Возвращает Output.IsType<Metasound::FTime>()
```

<a id="sym-680835"></a>

## UMetasoundOutputBlueprintAccess::GetTimeSeconds

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundOutput.cpp, строка 124 · function

```
double UMetasoundOutputBlueprintAccess::GetTimeSeconds(const FMetaSoundOutput & Output,bool & Success)
```

AST · строки 124–129

```
126 Объявляет — Metasound::FTime TimeValue;
127 Записывает в Success значение Output.Get(TimeValue)
128 Возвращает TimeValue.GetSeconds()
```

<a id="sym-680836"></a>

## HandleIsValid

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundOutputSubsystem.cpp, строка 10 · function

```
bool HandleIsValid(const TSharedPtr<Metasound::FMetasoundGeneratorHandle> & Handle)
```

AST · строки 10–13

```
12 Возвращает Handle.IsValid() && Handle->IsValid()
```

<a id="sym-680837"></a>

## UMetaSoundOutputSubsystem::WatchOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundOutputSubsystem.cpp, строка 15 · function

```
bool UMetaSoundOutputSubsystem::WatchOutput(UAudioComponent * AudioComponent,const FName OutputName,const FOnMetasoundOutputValueChanged & OnOutputValueChanged,const FName AnalyzerName,const FName AnalyzerOutputName)
```

AST · строки 15–32

```
22 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(UMetasoundOutputSubsystem::WatchOutput_Dynamic)
24 Объявляет — const TSharedPtr<Metasound::FMetasoundGeneratorHandle> Handle = GetOrCreateGeneratorHandle(AudioComponent);
26 Если (!HandleIsValid(Handle))
28   Возвращает false
31 Возвращает Handle->WatchOutput(OutputName, OnOutputValueChanged, AnalyzerName, AnalyzerOutputName)
```

<a id="sym-680838"></a>

## UMetaSoundOutputSubsystem::WatchOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundOutputSubsystem.cpp, строка 34 · function

```
bool UMetaSoundOutputSubsystem::WatchOutput(UAudioComponent * AudioComponent,const FName OutputName,const FOnMetasoundOutputValueChangedNative & OnOutputValueChanged,const FName AnalyzerName,const FName AnalyzerOutputName)
```

AST · строки 34–51

```
41 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(UMetasoundOutputSubsystem::WatchOutput_Native)
43 Объявляет — const TSharedPtr<Metasound::FMetasoundGeneratorHandle> Handle = GetOrCreateGeneratorHandle(AudioComponent);
45 Если (!HandleIsValid(Handle))
47   Возвращает false
50 Возвращает Handle->WatchOutput(OutputName, OnOutputValueChanged, AnalyzerName, AnalyzerOutputName)
```

<a id="sym-680839"></a>

## UMetaSoundOutputSubsystem::UnwatchOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundOutputSubsystem.cpp, строка 53 · function

```
bool UMetaSoundOutputSubsystem::UnwatchOutput(UAudioComponent * AudioComponent,const FName OutputName,const FOnMetasoundOutputValueChanged & OnOutputValueChanged,const FName AnalyzerName,const FName AnalyzerOutputName)
```

AST · строки 53–70

```
60 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(UMetasoundOutputSubsystem::UnwatchOutput_Dynamic)
62 Объявляет — const TSharedPtr<Metasound::FMetasoundGeneratorHandle> Handle = GetOrCreateGeneratorHandle(AudioComponent);
64 Если (!HandleIsValid(Handle))
66   Возвращает false
69 Возвращает Handle->UnwatchOutput(OutputName, OnOutputValueChanged, AnalyzerName, AnalyzerOutputName)
```

<a id="sym-680840"></a>

## UMetaSoundOutputSubsystem::UnwatchOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundOutputSubsystem.cpp, строка 72 · function

```
bool UMetaSoundOutputSubsystem::UnwatchOutput(UAudioComponent * AudioComponent,const FName OutputName,const FOnMetasoundOutputValueChangedNative & OnOutputValueChanged,const FName AnalyzerName,const FName AnalyzerOutputName)
```

AST · строки 72–89

```
79 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(UMetasoundOutputSubsystem::UnwatchOutput_Native)
81 Объявляет — const TSharedPtr<Metasound::FMetasoundGeneratorHandle> Handle = GetOrCreateGeneratorHandle(AudioComponent);
83 Если (!HandleIsValid(Handle))
85   Возвращает false
88 Возвращает Handle->UnwatchOutput(OutputName, OnOutputValueChanged, AnalyzerName, AnalyzerOutputName)
```

<a id="sym-680841"></a>

## UMetaSoundOutputSubsystem::GetOrCreateGeneratorHandle

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundOutputSubsystem.cpp, строка 91 · function

```
TSharedPtr<Metasound::FMetasoundGeneratorHandle> UMetaSoundOutputSubsystem::GetOrCreateGeneratorHandle(UAudioComponent * AudioComponent)
```

AST · строки 91–128

```
93 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(UMetasoundOutputSubsystem::GetOrCreateGeneratorHandle)
95 Вызывает check(IsInGameThread())
97 Вызывает CleanUpInvalidGeneratorHandles()
99 Если (nullptr == AudioComponent)
101   Возвращает nullptr
105 Объявляет — const uint64 AudioComponentId = AudioComponent->GetAudioComponentID();
107 Если (const TSharedPtr<Metasound::FMetasoundGeneratorHandle>* FoundHandle = TrackedGenerators.FindByPredicate( [AudioComponentId](const TSharedPtr<Metasound::FMetasoundGeneratorHandle>& ExistingHandle) { return HandleIsValid(ExistingHandle) && ExistingHandle->GetAudioComponentId() == AudioComponentId; }))
113   Возвращает *FoundHandle
118 Объявляет — const TSharedPtr<Metasound::FMetasoundGeneratorHandle> Handle = Metasound::FMetasoundGeneratorHandle::Create(AudioComponent);
120 Если (HandleIsValid(Handle))
122   Вызывает TrackedGenerators.Add(Handle)
123   Возвращает Handle
127 Возвращает nullptr
```

<a id="sym-680842"></a>

## UMetaSoundOutputSubsystem::GetOrCreateGeneratorHandle::__anonbd5967e80102

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundOutputSubsystem.cpp, строка 109 · function

```
UMetaSoundOutputSubsystem::GetOrCreateGeneratorHandle::__anonbd5967e80102(const TSharedPtr<Metasound::FMetasoundGeneratorHandle>& ExistingHandle)
```

Лямбда AST · строки 109–111

```
108 Захват лямбды — [AudioComponentId]
110 Возвращает HandleIsValid(ExistingHandle) && ExistingHandle->GetAudioComponentId() == AudioComponentId
```

<a id="sym-680843"></a>

## UMetaSoundOutputSubsystem::CleanUpInvalidGeneratorHandles

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundOutputSubsystem.cpp, строка 130 · function

```
void UMetaSoundOutputSubsystem::CleanUpInvalidGeneratorHandles()
```

AST · строки 130–138

```
132 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(UMetasoundOutputSubsystem::CleanUpInvalidGeneratorHandles)
134 Вызывает TrackedGenerators.RemoveAll([](const TSharedPtr<Metasound::FMetasoundGeneratorHandle>& Handle) { return !HandleIsValid(Handle); })
```

<a id="sym-680844"></a>

## UMetaSoundOutputSubsystem::CleanUpInvalidGeneratorHandles::__anonbd5967e80202

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundOutputSubsystem.cpp, строка 135 · function

```
UMetaSoundOutputSubsystem::CleanUpInvalidGeneratorHandles::__anonbd5967e80202(const TSharedPtr<Metasound::FMetasoundGeneratorHandle>& Handle)
```

Лямбда AST · строки 135–137

```
134 Захват лямбды — []
136 Возвращает !HandleIsValid(Handle)
```

<a id="sym-680845"></a>

## Metasound::SettingsPrivate::GetStructNames

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 19 · function

```
TSet<FName> Metasound::SettingsPrivate::GetStructNames(const TArray<SettingsStructType> & InSettings,int32 IgnoreIndex=INDEX_NONE)
```

AST · строки 19–30

```
21 Объявляет — TSet<FName> Names;
22 Цикл — for (int32 Index = 0; Index < InSettings.Num(); ++Index)
24   Если (Index != IgnoreIndex)
26     Вызывает Names.Add(InSettings[Index].Name)
29 Возвращает Names
```

<a id="sym-680846"></a>

## Metasound::SettingsPrivate::GenerateUniqueName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 33 · function

```
FName Metasound::SettingsPrivate::GenerateUniqueName(const TSet<FName> & Names,const TCHAR * InBaseName)
```

AST · строки 33–41

```
35 Объявляет — FString NewName = InBaseName;
36 Цикл — for (int32 Postfix = 1; Names.Contains(*NewName); ++Postfix)
38   Записывает в NewName значение FString::Format(TEXT("{0}_{1}"), { InBaseName, Postfix })
40 Возвращает FName(*NewName)
```

<a id="sym-680847"></a>

## Metasound::SettingsPrivate::OnCreateNewSettingsStruct

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 44 · function

```
void Metasound::SettingsPrivate::OnCreateNewSettingsStruct(const TArray<SettingsStructType> & InSettings,const FString & InBaseName,SettingsStructType & OutNewItem)
```

AST · строки 44–49

```
46 Объявляет — const TSet<FName> Names = GetStructNames(InSettings);
47 Записывает в OutNewItem.Name значение GenerateUniqueName(Names, *InBaseName)
48 Записывает в OutNewItem.UniqueId значение FGuid::NewGuid()
```

<a id="sym-680848"></a>

## Metasound::SettingsPrivate::OnRenameSettingsStruct

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 52 · function

```
void Metasound::SettingsPrivate::OnRenameSettingsStruct(const TArray<SettingsStructType> & InSettings,int32 Index,const FString & InBaseName,SettingsStructType & OutRenamed)
```

AST · строки 52–67

```
54 Если (OutRenamed.Name.IsNone())
56   Объявляет — const TSet<FName> Names = GetStructNames(InSettings);
57   Записывает в OutRenamed.Name значение GenerateUniqueName(Names, *InBaseName)
59 Иначе
61   Объявляет — const TSet<FName> Names = GetStructNames(InSettings, Index);
62   Если (Names.Contains(OutRenamed.Name))
64     Записывает в OutRenamed.Name значение GenerateUniqueName(Names, *OutRenamed.Name.ToString())
```

<a id="sym-680849"></a>

## Metasound::SettingsPrivate::FindSettingsStruct

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 71 · function

```
const SettingsStructType * Metasound::SettingsPrivate::FindSettingsStruct(const TArray<SettingsStructType> & Settings,const FGuid & InUniqueID)
```

AST · строки 71–75

```
73 Объявляет — auto MatchesIDPredicate = [&InUniqueID](const SettingsStructType& Struct) { return Struct.UniqueId == InUniqueID; };
74 Возвращает Settings.FindByPredicate(MatchesIDPredicate)
```

<a id="sym-680850"></a>

## Metasound::SettingsPrivate::FindSettingsStruct::__anon03fc9eb90102

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 73 · function

```
Metasound::SettingsPrivate::FindSettingsStruct::__anon03fc9eb90102(const SettingsStructType& Struct)
```

Лямбда AST · строки 73–73

```
73 Захват лямбды — [&InUniqueID]
73 Возвращает Struct.UniqueId == InUniqueID
```

<a id="sym-680851"></a>

## Metasound::SettingsPrivate::FindSettingsStruct

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 78 · function

```
const SettingsStructType * Metasound::SettingsPrivate::FindSettingsStruct(const TArray<SettingsStructType> & Settings,FName Name)
```

AST · строки 78–82

```
80 Объявляет — auto MatchesNamePredicate = [Name](const SettingsStructType& Struct) { return Struct.Name == Name; };
81 Возвращает Settings.FindByPredicate(MatchesNamePredicate)
```

<a id="sym-680852"></a>

## Metasound::SettingsPrivate::FindSettingsStruct::__anon03fc9eb90202

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 80 · function

```
Metasound::SettingsPrivate::FindSettingsStruct::__anon03fc9eb90202(const SettingsStructType& Struct)
```

Лямбда AST · строки 80–80

```
80 Захват лямбды — [Name]
80 Возвращает Struct.Name == Name
```

<a id="sym-680853"></a>

## Metasound::SettingsPrivate::PostEditChainChangedStructMember

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 86 · function

```
void Metasound::SettingsPrivate::PostEditChainChangedStructMember(FPropertyChangedChainEvent & PostEditChangeChainProperty,TArray<SettingsStructType> & StructSettings,FName PropertyName,const FString & NewItemName)
```

AST · строки 86–132

```
88 Объявляет — const int32 ItemIndex = PostEditChangeChainProperty.GetArrayIndex(PropertyName.ToString());
90 Если (TDoubleLinkedList<FProperty*>::TDoubleLinkedListNode* HeadNode = PostEditChangeChainProperty.PropertyChain.GetHead())
92   Объявляет — const FProperty* Prop = HeadNode->GetValue();
93   Если (Prop->GetName() != PropertyName)
95     Завершает вызов без значения
100 Если (ItemIndex != INDEX_NONE && StructSettings.IsValidIndex(ItemIndex))
102   Объявляет — SettingsStructType& Item = StructSettings[ItemIndex];
103   Если (PostEditChangeChainProperty.GetPropertyName() == "Name")
105     Вызывает OnRenameSettingsStruct<SettingsStructType>(StructSettings, ItemIndex, NewItemName, Item)
107   Иначе
107     Если (PostEditChangeChainProperty.GetPropertyName() == PropertyName)
110       Если (PostEditChangeChainProperty.ChangeType == EPropertyChangeType::ArrayAdd || PostEditChangeChainProperty.ChangeType == EPropertyChangeType::Duplicate)
113         Вызывает OnCreateNewSettingsStruct<SettingsStructType>(StructSettings, NewItemName, Item)
119 Если (PostEditChangeChainProperty.GetPropertyName() == PropertyName)
122   Если (PostEditChangeChainProperty.ChangeType == EPropertyChangeType::ValueSet)
124     Объявляет — const int32 IndexOfPastedItem = ItemIndex != INDEX_NONE ? ItemIndex : 0;
125     Если (StructSettings.IsValidIndex(IndexOfPastedItem))
127       Объявляет — SettingsStructType& Item = StructSettings[IndexOfPastedItem];
128       Вызывает OnCreateNewSettingsStruct<SettingsStructType>(StructSettings, NewItemName, Item)
```

<a id="sym-680854"></a>

## FMetaSoundPageSettings::GetExcludeFromCook

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 137 · function

```
bool FMetaSoundPageSettings::GetExcludeFromCook(FName PlatformName) const
```

AST · строки 137–145

```
139 Если (PlatformCanTargetPage(PlatformName))
141   Возвращает false
144 Возвращает ExcludeFromCook.GetValueForPlatform(PlatformName)
```

<a id="sym-680855"></a>

## FMetaSoundPageSettings::GetTargetPlatforms

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 147 · function

```
TArray<FName> FMetaSoundPageSettings::GetTargetPlatforms() const
```

AST · строки 147–154

```
149 Объявляет — TArray<FName> PlatformNames;
150 Вызывает Algo::TransformIf(CanTarget.PerPlatform, PlatformNames, [](const TPair<FName, bool>& Pair) { return Pair.Value; }, [](const TPair<FName, bool>& Pair) { return Pair.Key; })
153 Возвращает PlatformNames
```

<a id="sym-680856"></a>

## FMetaSoundPageSettings::GetTargetPlatforms::__anon03fc9eb90302

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 151 · function

```
FMetaSoundPageSettings::GetTargetPlatforms::__anon03fc9eb90302(const TPair<FName, bool>& Pair)
```

Лямбда AST · строки 151–151

```
151 Захват лямбды — []
151 Возвращает Pair.Value
```

<a id="sym-680857"></a>

## FMetaSoundPageSettings::GetTargetPlatforms::__anon03fc9eb90402

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 152 · function

```
FMetaSoundPageSettings::GetTargetPlatforms::__anon03fc9eb90402(const TPair<FName, bool>& Pair)
```

Лямбда AST · строки 152–152

```
152 Захват лямбды — []
152 Возвращает Pair.Key
```

<a id="sym-680858"></a>

## FMetaSoundPageSettings::PlatformCanTargetPage

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 156 · function

```
bool FMetaSoundPageSettings::PlatformCanTargetPage(FName PlatformName) const
```

AST · строки 156–160

```
158 Объявляет — const bool bIsTargeted = CanTarget.GetValueForPlatform(PlatformName);
159 Возвращает bIsTargeted
```

<a id="sym-680859"></a>

## UMetaSoundSettings::ConformPageSettings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 162 · function

```
void UMetaSoundSettings::ConformPageSettings(bool bNotifyDefaultRenamed)
```

AST · строки 162–237

```
164 Объявляет — using namespace Metasound;
166 Записывает в DefaultPageSettings.UniqueId значение Metasound::Frontend::DefaultPageID
167 Записывает в DefaultPageSettings.Name значение Metasound::Frontend::DefaultPageName
168 Записывает в DefaultPageSettings.bIsDefaultPage значение true
169 Записывает в DefaultPageSettings.ExcludeFromCook значение false
171 Объявляет — bool bInvalidDefaultRenamed = false;
172 Объявляет — TMap<FName, bool> PlatformHasTarget;
173 Объявляет — auto GatherPlatformTargets = [&PlatformHasTarget](const FMetaSoundPageSettings& Page) { PlatformHasTarget.FindOrAdd({ }) |= Page.CanTarget.Default; for (const TPair<FName, bool>& Pair : Page.CanTarget.PerPlatform) { PlatformHasTarget.FindOrAdd(Pair.Key) |= Pair.Value; } };
182 Вызывает GatherPlatformTargets(DefaultPageSettings)
183 Перебор — for (FMetaSoundPageSettings& Page : PageSettings)
185   Объявляет — const bool bIsDefaultName = Page.Name == Frontend::DefaultPageName;
186   Если (bIsDefaultName)
188     Объявляет — const TSet<FName> PageNames(GetPageNames());
189     Записывает в Page.Name значение SettingsPrivate::GenerateUniqueName(PageNames, *Page.Name.ToString())
190     Записывает в bInvalidDefaultRenamed значение true
193   Вызывает GatherPlatformTargets(Page)
195   Записывает в Page.bIsDefaultPage значение false
199 Перебор — for (const TPair<FName, bool>& Pair : PlatformHasTarget)
201   Если (!Pair.Value)
203     Если (Pair.Key.IsNone())
205       Записывает в DefaultPageSettings.CanTarget.Default значение true
207     Иначе
209       Записывает в DefaultPageSettings.CanTarget.PerPlatform.FindOrAdd(Pair.Key) значение true
214 Ветка препроцессора — #if WITH_EDITORONLY_DATA
216   Объявляет — FScopeLock Lock(&CookPlatformTargetCritSec);
217   Вызывает CookPlatformTargetPageIDs.Reset()
218   Записывает в CookPlatformTargetPage значение { }
222 Вызывает TargetPageNameOverride.Reset()
224 Цикл — for (int32 Index = PageSettings.Num() - 1; Index >= 0; --Index)
226   Объявляет — FMetaSoundPageSettings& PageSetting = PageSettings[Index];
227   Если (PageSetting.UniqueId == Metasound::Frontend::DefaultPageID || PageSetting.Name == Metasound::Frontend::DefaultPageName)
229     Вызывает PageSettings.RemoveAt(Index)
233 Если (bNotifyDefaultRenamed && bInvalidDefaultRenamed)
235   Вызывает OnDefaultRenamed.Broadcast()
```

<a id="sym-680860"></a>

## UMetaSoundSettings::ConformPageSettings::__anon03fc9eb90502

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 174 · function

```
UMetaSoundSettings::ConformPageSettings::__anon03fc9eb90502(const FMetaSoundPageSettings& Page)
```

Лямбда AST · строки 174–180

```
173 Захват лямбды — [&PlatformHasTarget]
175 Обновляет PlatformHasTarget.FindOrAdd({ }) операцией |= с Page.CanTarget.Default
176 Перебор — for (const TPair<FName, bool>& Pair : Page.CanTarget.PerPlatform)
178   Обновляет PlatformHasTarget.FindOrAdd(Pair.Key) операцией |= с Pair.Value
```

<a id="sym-680861"></a>

## UMetaSoundSettings::FindPageSettings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 241 · function

```
const FMetaSoundPageSettings * UMetaSoundSettings::FindPageSettings(FName Name) const
```

AST · строки 241–248

```
243 Если (Name == Metasound::Frontend::DefaultPageName)
245   Возвращает &GetDefaultPageSettings()
247 Возвращает Metasound::SettingsPrivate::FindSettingsStruct(PageSettings, Name)
```

<a id="sym-680862"></a>

## UMetaSoundSettings::FindPageSettings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 250 · function

```
const FMetaSoundPageSettings * UMetaSoundSettings::FindPageSettings(const FGuid & InPageID) const
```

AST · строки 250–257

```
252 Если (InPageID == Metasound::Frontend::DefaultPageID)
254   Возвращает &GetDefaultPageSettings()
256 Возвращает Metasound::SettingsPrivate::FindSettingsStruct(PageSettings, InPageID)
```

<a id="sym-680863"></a>

## UMetaSoundSettings::FindQualitySettings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 259 · function

```
const FMetaSoundQualitySettings * UMetaSoundSettings::FindQualitySettings(FName Name) const
```

Возвращает результат Metasound::SettingsPrivate::FindSettingsStruct с аргументами QualitySettings, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–262

```
261 Возвращает Metasound::SettingsPrivate::FindSettingsStruct(QualitySettings, Name)
```

<a id="sym-680864"></a>

## UMetaSoundSettings::FindQualitySettings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 264 · function

```
const FMetaSoundQualitySettings * UMetaSoundSettings::FindQualitySettings(const FGuid & InQualityID) const
```

Возвращает результат Metasound::SettingsPrivate::FindSettingsStruct с аргументами QualitySettings, InQualityID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–267

```
266 Возвращает Metasound::SettingsPrivate::FindSettingsStruct(QualitySettings, InQualityID)
```

<a id="sym-680865"></a>

## UMetaSoundSettings::GetDefaultPageSettings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 269 · function

```
const FMetaSoundPageSettings & UMetaSoundSettings::GetDefaultPageSettings() const
```

Границы Ctags · строки 269–272

```
271 Возвращает DefaultPageSettings
```

<a id="sym-680866"></a>

## UMetaSoundSettings::GetAllPlatformNamesImplementingTargets

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 275 · function

```
TArray<FName> UMetaSoundSettings::GetAllPlatformNamesImplementingTargets() const
```

AST · строки 275–284

```
277 Объявляет — TSet<FName> PlatformNames;
278 Вызывает IteratePageSettings([&](const FMetaSoundPageSettings& InPageSetting) { TArray<FName> PagePlatforms = InPageSetting.GetTargetPlatforms(); PlatformNames.Append(MoveTemp(PagePlatforms)); })
283 Возвращает PlatformNames.Array()
```

<a id="sym-680867"></a>

## UMetaSoundSettings::GetAllPlatformNamesImplementingTargets::__anon03fc9eb90602

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 279 · function

```
UMetaSoundSettings::GetAllPlatformNamesImplementingTargets::__anon03fc9eb90602(const FMetaSoundPageSettings& InPageSetting)
```

Лямбда AST · строки 279–282

```
278 Захват лямбды — [&]
280 Объявляет — TArray<FName> PagePlatforms = InPageSetting.GetTargetPlatforms();
281 Вызывает PlatformNames.Append(MoveTemp(PagePlatforms))
```

<a id="sym-680868"></a>

## UMetaSoundSettings::GetCookedTargetPageIDs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 288 · function

```
TArray<FGuid> UMetaSoundSettings::GetCookedTargetPageIDs(FName PlatformName) const
```

AST · строки 288–293

```
290 Объявляет — FScopeLock Lock(&CookPlatformTargetCritSec);
291 Вызывает CacheCookedPageIDs(PlatformName)
292 Возвращает CookPlatformTargetPageIDs
```

<a id="sym-680869"></a>

## UMetaSoundSettings::GetCookedPageOrder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 295 · function

```
TArray<FGuid> UMetaSoundSettings::GetCookedPageOrder(FName PlatformName) const
```

AST · строки 295–300

```
297 Объявляет — FScopeLock Lock(&CookPlatformTargetCritSec);
298 Вызывает CacheCookedPageIDs(PlatformName)
299 Возвращает CookPlatformPageOrder
```

<a id="sym-680870"></a>

## UMetaSoundSettings::CacheCookedPageIDs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 302 · function

```
void UMetaSoundSettings::CacheCookedPageIDs(FName PlatformName) const
```

AST · строки 302–405

```
307 Если ((PlatformName != CookPlatformTargetPage) || (PlatformName.IsNone() && CookPlatformTargetPageIDs.IsEmpty() && CookPlatformPageOrder.IsEmpty()))
309   Записывает в CookPlatformTargetPage значение PlatformName
310   Вызывает CookPlatformTargetPageIDs.Reset()
311   Вызывает CookPlatformPageOrder.Reset()
315   Объявляет — auto CanTargetPage = [&PlatformName](const FMetaSoundPageSettings& PageSetting) { #if WITH_EDITOR return PageSetting.PlatformCanTargetPage(PlatformName); #else // !WITH_EDITOR return true; #endif // !WITH_EDITOR };
324   Объявляет — auto GetID = [](const FMetaSoundPageSettings& PageSetting) { return PageSetting.UniqueId; };
329   Если (CanTargetPage(DefaultPageSettings))
331     Вызывает CookPlatformTargetPageIDs.Add(DefaultPageSettings.UniqueId)
334   Вызывает Algo::TransformIf(PageSettings, CookPlatformTargetPageIDs, CanTargetPage, GetID)
337   Если (CookPlatformTargetPageIDs.IsEmpty())
339     Ветка препроцессора — #if WITH_EDITOR
343       Объявляет — const bool bCanTargetDefault = PlatformName.IsNone() || DefaultPageSettings.CanTarget.GetValueForPlatform(PlatformName);
344       Ветка препроцессора — #else // !WITH_EDITOR
345         Объявляет — const bool bCanTargetDefault = DefaultPageSettings.CanTarget.GetValue();
348     Если (!PageSettings.IsEmpty() && !bCanTargetDefault)
350       Вызывает UE_LOGF(LogMetaSound, Warning, "No pages set to be targeted for platform '%ls', forcing 'Default' page as target", *PlatformName.ToString())
353     Вызывает CookPlatformTargetPageIDs.Add(Metasound::Frontend::DefaultPageID)
360   Объявляет — constexpr bool bReverse = true;
361   Объявляет — bool bFoundAnyTargetPage = false;
362   Вызывает IteratePageSettings([&](const FMetaSoundPageSettings& InPageSettings) { #if WITH_EDITOR // Skip this page if it explicitly excluded from cooking. if (InPageSettings.GetExcludeFromCook(PlatformName)) { return; } #endif // !WITH_EDITOR // Skip any pages that occur before the any of the target pages. if (!bFoundAnyTargetPage) { // Sets flag to true if any of the CookPlatformTargetPageIDs equal PageSettings.PageID bFoundAnyTargetPage = Algo::AnyOf(CookPlatformTargetPageIDs, [&InPageSettings](const FGuid& InTargetPageID) { return InTargetPageID == InPageSettings.UniqueId; }); } if (bFoundAnyTargetPage) { CookPlatformPageOrder.Add(InPageSettings.UniqueId); } }, bReverse)
386   Если (CookPlatformPageOrder.IsEmpty())
388     Ветка препроцессора — #if WITH_EDITOR
392       Объявляет — const bool bCanCookDefault = PlatformName.IsNone() || !DefaultPageSettings.ExcludeFromCook.GetValueForPlatform(PlatformName);
393       Ветка препроцессора — #else // !WITH_EDITOR
394         Объявляет — const bool bCanCookDefault = !DefaultPageSettings.ExcludeFromCook.GetValue();
397     Если (!PageSettings.IsEmpty() && !bCanCookDefault)
399       Вызывает UE_LOGF(LogMetaSound, Warning, "No pages set to be cook for platform '%ls', forcing 'Default' page as only cooked page", *PlatformName.ToString())
402     Вызывает CookPlatformPageOrder.Add(Metasound::Frontend::DefaultPageID)
```

<a id="sym-680871"></a>

## UMetaSoundSettings::CacheCookedPageIDs::__anon03fc9eb90702

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 316 · function

```
UMetaSoundSettings::CacheCookedPageIDs::__anon03fc9eb90702(const FMetaSoundPageSettings& PageSetting)
```

Лямбда AST · строки 316–322

```
315 Захват лямбды — [&PlatformName]
317 Ветка препроцессора — #if WITH_EDITOR
318   Возвращает PageSetting.PlatformCanTargetPage(PlatformName)
319   Ветка препроцессора — #else // !WITH_EDITOR
320     Возвращает true
```

<a id="sym-680872"></a>

## UMetaSoundSettings::CacheCookedPageIDs::__anon03fc9eb90802

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 325 · function

```
UMetaSoundSettings::CacheCookedPageIDs::__anon03fc9eb90802(const FMetaSoundPageSettings& PageSetting)
```

Лямбда AST · строки 325–327

```
324 Захват лямбды — []
326 Возвращает PageSetting.UniqueId
```

<a id="sym-680873"></a>

## UMetaSoundSettings::CacheCookedPageIDs::__anon03fc9eb90902

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 363 · function

```
UMetaSoundSettings::CacheCookedPageIDs::__anon03fc9eb90902(const FMetaSoundPageSettings& InPageSettings)
```

Лямбда AST · строки 363–384

```
362 Захват лямбды — [&]
364 Ветка препроцессора — #if WITH_EDITOR
366   Если (InPageSettings.GetExcludeFromCook(PlatformName))
368     Завершает вызов без значения
373 Если (!bFoundAnyTargetPage)
376   Записывает в bFoundAnyTargetPage значение Algo::AnyOf(CookPlatformTargetPageIDs, [&InPageSettings](const FGuid& InTargetPageID) { return InTargetPageID == InPageSettings.UniqueId; })
379 Если (bFoundAnyTargetPage)
381   Вызывает CookPlatformPageOrder.Add(InPageSettings.UniqueId)
```

<a id="sym-680874"></a>

## UMetaSoundSettings::CacheCookedPageIDs::__anon03fc9eb90902::__anon03fc9eb90a02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 376 · function

```
UMetaSoundSettings::CacheCookedPageIDs::__anon03fc9eb90902::__anon03fc9eb90a02(const FGuid& InTargetPageID)
```

Лямбда AST · строки 376–376

```
376 Захват лямбды — [&InPageSettings]
376 Возвращает InTargetPageID == InPageSettings.UniqueId
```

<a id="sym-680875"></a>

## UMetaSoundSettings::IterateCookedTargetPageIDs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 407 · function

```
void UMetaSoundSettings::IterateCookedTargetPageIDs(FName PlatformName,TFunctionRef<void (const FGuid &)> Iter) const
```

AST · строки 407–416

```
409 Объявляет — FScopeLock Lock(&CookPlatformTargetCritSec);
410 Вызывает CacheCookedPageIDs(PlatformName)
412 Перебор — for (const FGuid& CookPlatform : CookPlatformTargetPageIDs)
414   Вызывает Iter(CookPlatform)
```

<a id="sym-680876"></a>

## UMetaSoundSettings::GeneratePageOrder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 419 · function

```
TArray<FGuid> UMetaSoundSettings::GeneratePageOrder() const
```

AST · строки 419–431

```
421 Ветка препроцессора — #if WITH_EDITOR
422   Если (PageOverrideData.IsSet())
424     Возвращает GeneratePageOrderFromOverride()
428 Объявляет — FName PlatformName = FPlatformProperties::IniPlatformName();
430 Возвращает GeneratePageOrderInternal(PlatformName, GetTargetPageSettings().UniqueId)
```

<a id="sym-680877"></a>

## UMetaSoundSettings::GetPageID

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 433 · function

```
const FGuid * UMetaSoundSettings::GetPageID(FName PageName)
```

AST · строки 433–446

```
435 Если (!PageName.IsNone())
437   Объявляет — const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>();
438   Вызывает check(Settings)
440   Если (const FMetaSoundPageSettings* PageSettings = Settings->FindPageSettings(PageName))
442     Возвращает &PageSettings->UniqueId
445 Возвращает nullptr
```

<a id="sym-680878"></a>

## UMetaSoundSettings::GetPageName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 448 · function

```
FName UMetaSoundSettings::GetPageName(FGuid PageID)
```

AST · строки 448–458

```
450 Объявляет — FName PageName = Metasound::Frontend::DefaultPageName;
451 Объявляет — const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>();
452 Вызывает check(Settings)
453 Если (const FMetaSoundPageSettings* PageSettings = Settings->FindPageSettings(PageID))
455   Записывает в PageName значение PageSettings->Name
457 Возвращает PageName
```

<a id="sym-680879"></a>

## UMetaSoundSettings::GetPageOrder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 460 · function

```
TArrayView<const FGuid> UMetaSoundSettings::GetPageOrder()
```

AST · строки 460–484

```
475 Ветка препроцессора — #if WITH_EDITOR
476   Вызывает check(IsInGameThread() || IsInAudioThread())
478 Если (const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>())
480   Вызывает checkf(Settings->bIsPageOrderCached, TEXT("Attempt to get PageOrder before UMetaSoundSettings have finished initializing"))
481   Возвращает Settings->CachedPageOrder
483 Возвращает {}
```

<a id="sym-680880"></a>

## UMetaSoundSettings::GetTargetPageSettings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 486 · function

```
const FMetaSoundPageSettings & UMetaSoundSettings::GetTargetPageSettings() const
```

Границы Ctags · строки 486–525

```
488 Объявляет — auto WarnIfUninitialized = [this](const FMetaSoundPageSettings& SettingsSet) { #if !NO_LOGGING if (bWarnAccessBeforeInit) { UE_LOGF(LogMetaSound, Display, "Target Page Settings accessed prior to 'PostInitProperties' being called.  Uninitialized PageSettings '%ls' being returned.", *SettingsSet.Name.ToString()); bWarnAccessBeforeInit = false; } #endif // !NO_LOGGING };
499 Объявляет — const FName TargetPage = TargetPageNameOverride.IsSet() ? *TargetPageNameOverride : TargetPageName;
501 Ветка препроцессора — #if WITH_EDITOR
502   Если (const FMetaSoundPageSettings* TargetSettings = GetTargetPageSettingsFromOverride(TargetPage))
504     Вызывает WarnIfUninitialized(*TargetSettings)
505     Возвращает *TargetSettings
509 Если (const FMetaSoundPageSettings* TargetSettings = FindPageSettings(TargetPage))
511   Вызывает WarnIfUninitialized(*TargetSettings)
512   Возвращает *TargetSettings
517 Если (PageSettings.Num() > 0)
519   Вызывает WarnIfUninitialized(PageSettings[0])
520   Возвращает PageSettings[0]
523 Вызывает WarnIfUninitialized(DefaultPageSettings)
524 Возвращает DefaultPageSettings
```

<a id="sym-680881"></a>

## UMetaSoundSettings::GetTargetPageSettings::__anon03fc9eb90b02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 489 · function

```
UMetaSoundSettings::GetTargetPageSettings::__anon03fc9eb90b02(const FMetaSoundPageSettings& SettingsSet)
```

Лямбда AST · строки 489–497

```
488 Захват лямбды — [this]
490 Ветка препроцессора — #if !NO_LOGGING
491   Если (bWarnAccessBeforeInit)
493     Вызывает UE_LOGF(LogMetaSound, Display, "Target Page Settings accessed prior to 'PostInitProperties' being called.  Uninitialized PageSettings '%ls' being returned.", *SettingsSet.Name.ToString())
494     Записывает в bWarnAccessBeforeInit значение false
```

<a id="sym-680882"></a>

## UMetaSoundSettings::PostEditChangeChainProperty

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 528 · function

```
void UMetaSoundSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PostEditChangeChainProperty)
```

AST · строки 528–539

```
530 Объявляет — using namespace Metasound::SettingsPrivate;
532 Вызывает PostEditChainChangedStructMember(PostEditChangeChainProperty, PageSettings, GetPageSettingPropertyName(), TEXT("New Page"))
533 Вызывает PostEditChainChangedStructMember(PostEditChangeChainProperty, QualitySettings, GetQualitySettingPropertyName(), TEXT("New Quality"))
535 Объявляет — constexpr bool bNotifyDefaultRenamed = true;
536 Вызывает ConformPageSettings(bNotifyDefaultRenamed)
538 Вызывает Super::PostEditChangeChainProperty(PostEditChangeChainProperty)
```

<a id="sym-680883"></a>

## UMetaSoundSettings::PostEditChangeProperty

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 541 · function

```
void UMetaSoundSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 541–553

```
543 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
545 Объявляет — constexpr bool bNotifyDefaultRenamed = true;
546 Вызывает ConformPageSettings(bNotifyDefaultRenamed)
548 Если (PropertyChangedEvent.MemberProperty->GetName() == GetPageSettingPropertyName())
550   Вызывает OnPageSettingsUpdated.Broadcast()
552 Вызывает UpdateCachedPageOrder()
```

<a id="sym-680884"></a>

## UMetaSoundSettings::GetTargetPageSettingsFromOverride

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 555 · function

```
const FMetaSoundPageSettings * UMetaSoundSettings::GetTargetPageSettingsFromOverride(const FName InTargetPage) const
```

AST · строки 555–594

```
557 Объявляет — const FMetaSoundPageSettings* TargetSettings = nullptr;
559 Если (PageOverrideData.IsSet())
563   Если (PageOverrideData->PageID.IsSet())
565     Записывает в TargetSettings значение FindPageSettings(*PageOverrideData->PageID)
566     Если (TargetSettings)
568       Возвращает TargetSettings
574   Объявляет — constexpr bool bReverse = true;
575   Объявляет — bool bFoundTargetPage = false;
576   Объявляет — bool bFoundPageSupportedByPlatform = false;
578   Вызывает IteratePageSettings([&](const FMetaSoundPageSettings& InPageSettings) { bFoundTargetPage |= InPageSettings.Name == InTargetPage; if (bFoundTargetPage && !bFoundPageSupportedByPlatform) { const bool bIsCooked = !InPageSettings.GetExcludeFromCook(PageOverrideData->PlatformName); if (bIsCooked) { bFoundPageSupportedByPlatform = true; TargetSettings = &InPageSettings; } } }, bReverse)
593 Возвращает TargetSettings
```

<a id="sym-680885"></a>

## UMetaSoundSettings::GetTargetPageSettingsFromOverride::__anon03fc9eb90c02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 579 · function

```
UMetaSoundSettings::GetTargetPageSettingsFromOverride::__anon03fc9eb90c02(const FMetaSoundPageSettings& InPageSettings)
```

Лямбда AST · строки 579–590

```
578 Захват лямбды — [&]
580 Обновляет bFoundTargetPage операцией |= с InPageSettings.Name == InTargetPage
581 Если (bFoundTargetPage && !bFoundPageSupportedByPlatform)
583   Объявляет — const bool bIsCooked = !InPageSettings.GetExcludeFromCook(PageOverrideData->PlatformName);
584   Если (bIsCooked)
586     Записывает в bFoundPageSupportedByPlatform значение true
587     Записывает в TargetSettings значение &InPageSettings
```

<a id="sym-680886"></a>

## UMetaSoundSettings::GeneratePageOrderFromOverride

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 596 · function

```
TArray<FGuid> UMetaSoundSettings::GeneratePageOrderFromOverride() const
```

AST · строки 596–611

```
598 Вызывает check(PageOverrideData.IsSet())
599 Объявляет — FGuid TargetPageID;
601 Если (PageOverrideData->PageID.IsSet())
603   Записывает в TargetPageID значение *PageOverrideData->PageID
605 Иначе
607   Записывает в TargetPageID значение GetTargetPageSettings().UniqueId
610 Возвращает GeneratePageOrderInternal(PageOverrideData->PlatformName, TargetPageID)
```

<a id="sym-680887"></a>

## UMetaSoundSettings::PostInitProperties

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 614 · function

```
void UMetaSoundSettings::PostInitProperties()
```

AST · строки 614–649

```
616 Вызывает Super::PostInitProperties()
618 Ветка препроцессора — #if WITH_EDITOR
619   Объявляет — constexpr bool bNotifyDefaultRenamed = false;
620   Вызывает ConformPageSettings(bNotifyDefaultRenamed)
623 Ветка препроцессора — #if !NO_LOGGING
624   Записывает в bWarnAccessBeforeInit значение false
627 Если (const FMetaSoundPageSettings* Page = FindPageSettings(TargetPageName))
629   Вызывает UE_LOGF(LogMetaSound, Display, "MetaSound Page Target Initialized to '%ls'", *GetTargetPageSettings().Name.ToString())
631 Иначе
633   Вызывает UE_LOGF(LogMetaSound, Warning, "TargetPageName '%ls' at time of 'UMetaSoundSettings::PostInitProperties' did not correspond to a valid page.", *TargetPageName.ToString())
634   Если (PageSettings.IsEmpty())
636     Вызывает UE_LOGF(LogMetaSound, Warning, "Setting target to '%ls' page settings.", *DefaultPageSettings.Name.ToString())
637     Записывает в TargetPageName значение DefaultPageSettings.Name
639   Иначе
641     Вызывает UE_LOGF(LogMetaSound, Warning, "Setting target to highest project page settings '%ls'.", *PageSettings.Last().Name.ToString())
642     Записывает в TargetPageName значение PageSettings.Last().Name
647 Записывает в CachedPageOrder значение GeneratePageOrder()
648 Записывает в bIsPageOrderCached значение true
```

<a id="sym-680888"></a>

## UMetaSoundSettings::SetTargetPage

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 651 · function

```
bool UMetaSoundSettings::SetTargetPage(FName PageName)
```

AST · строки 651–670

```
653 Ветка препроцессора — #if WITH_EDITOR
654   Если (const FMetaSoundPageSettings* PageSetting = FindPageSettings(PageName))
656     Объявляет — const FName TargetPage = TargetPageNameOverride.IsSet() ? *TargetPageNameOverride : TargetPageName;
657     Если (TargetPage != PageSetting->Name)
659       Записывает в TargetPageNameOverride значение PageSetting->Name
660       Вызывает UE_LOGF(LogMetaSound, Display, "Target page override set to '%ls'.", *PageSetting->Name.ToString())
661       Вызывает UpdateCachedPageOrder()
662       Возвращает true
665   Ветка препроцессора — #else // !WITH_EDITOR
666     Вызывает UE_LOGF(LogMetaSound, Display, "Target page override cannot be set to '%ls'. (Target ID not mutable in runtime builds)", *PageName.ToString())
669 Возвращает false
```

<a id="sym-680889"></a>

## UMetaSoundSettings::GetOnDefaultRenamedDelegate

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 673 · function

```
Metasound::Engine::FOnSettingsDefaultConformed & UMetaSoundSettings::GetOnDefaultRenamedDelegate()
```

Границы Ctags · строки 673–676

```
675 Возвращает OnDefaultRenamed
```

<a id="sym-680890"></a>

## UMetaSoundSettings::GetOnPageSettingsUpdatedDelegate

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 678 · function

```
Metasound::Engine::FOnPageSettingsUpdated & UMetaSoundSettings::GetOnPageSettingsUpdatedDelegate()
```

Границы Ctags · строки 678–681

```
680 Возвращает OnPageSettingsUpdated
```

<a id="sym-680891"></a>

## UMetaSoundSettings::GetPageSettingPropertyName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 683 · function

```
FName UMetaSoundSettings::GetPageSettingPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMetaSoundSettings, PageSettings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 683–686

```
685 Возвращает GET_MEMBER_NAME_CHECKED(UMetaSoundSettings, PageSettings)
```

<a id="sym-680892"></a>

## UMetaSoundSettings::GetQualitySettingPropertyName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 688 · function

```
FName UMetaSoundSettings::GetQualitySettingPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMetaSoundSettings, QualitySettings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 688–691

```
690 Возвращает GET_MEMBER_NAME_CHECKED(UMetaSoundSettings, QualitySettings)
```

<a id="sym-680893"></a>

## UMetaSoundSettings::OverrideTargetPageSettings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 696 · function

```
void UMetaSoundSettings::OverrideTargetPageSettings(TOptional<Metasound::Engine::FTargetPageOverride> InOverride)
```

AST · строки 696–700

```
698 Записывает в PageOverrideData значение MoveTemp(InOverride)
699 Вызывает UpdateCachedPageOrder()
```

<a id="sym-680894"></a>

## UMetaSoundSettings::GetPageNames

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 702 · function

```
TArray<FName> UMetaSoundSettings::GetPageNames()
```

AST · строки 702–715

```
704 Если (const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>())
706   Объявляет — TArray<FName> Names;
707   Вызывает Settings->IteratePageSettings([&Names](const FMetaSoundPageSettings& InPageSetting) { Names.Add(InPageSetting.Name); })
711   Возвращает Names
714 Возвращает { }
```

<a id="sym-680895"></a>

## UMetaSoundSettings::GetPageNames::__anon03fc9eb90d02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 708 · function

```
UMetaSoundSettings::GetPageNames::__anon03fc9eb90d02(const FMetaSoundPageSettings& InPageSetting)
```

Лямбда AST · строки 708–710

```
707 Захват лямбды — [&Names]
709 Вызывает Names.Add(InPageSetting.Name)
```

<a id="sym-680896"></a>

## UMetaSoundSettings::GetQualityNames

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 717 · function

```
TArray<FName> UMetaSoundSettings::GetQualityNames()
```

AST · строки 717–728

```
719 Если (const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>())
721   Объявляет — TArray<FName> Names;
722   Объявляет — auto GetName = [](const FMetaSoundQualitySettings& Quality) { return Quality.Name; };
723   Вызывает Algo::Transform(Settings->GetQualitySettings(), Names, GetName)
724   Возвращает Names
727 Возвращает { }
```

<a id="sym-680897"></a>

## UMetaSoundSettings::GetQualityNames::__anon03fc9eb90e02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 722 · function

```
UMetaSoundSettings::GetQualityNames::__anon03fc9eb90e02(const FMetaSoundQualitySettings& Quality)
```

Лямбда AST · строки 722–722

```
722 Захват лямбды — []
722 Возвращает Quality.Name
```

<a id="sym-680898"></a>

## UMetaSoundSettings::UpdateCachedPageOrder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 732 · function

```
void UMetaSoundSettings::UpdateCachedPageOrder()
```

AST · строки 732–737

```
735 Вызывает check(IsInGameThread())
736 Записывает в CachedPageOrder значение GeneratePageOrder()
```

<a id="sym-680899"></a>

## UMetaSoundSettings::GetCategoryName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 739 · function

```
FName UMetaSoundSettings::GetCategoryName() const
```

Возвращает результат FName с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 739–742

```
741 Возвращает FName("Plugins")
```

<a id="sym-680900"></a>

## UMetaSoundSettings::GeneratePageOrderInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 744 · function

```
TArray<FGuid> UMetaSoundSettings::GeneratePageOrderInternal(const FName & InPlatformName,const FGuid & InTargetPageID) const
```

AST · строки 744–778

```
749 Объявляет — TArray<FGuid> PageOrder;
751 Объявляет — constexpr bool bReverse = true;
752 Объявляет — bool bFoundTargetPage = false;
754 Вызывает IteratePageSettings([&](const FMetaSoundPageSettings& InPageSettings) { bFoundTargetPage |= InPageSettings.UniqueId == InTargetPageID; if (bFoundTargetPage) { #if WITH_EDITOR const bool bIsCooked = !InPageSettings.GetExcludeFromCook(InPlatformName); if (bIsCooked) { PageOrder.Add(InPageSettings.UniqueId); } #else PageOrder.Add(InPageSettings.UniqueId); #endif // WITH_EDITOR } }, bReverse)
771 Если (PageOrder.Num() < 1)
773   Вызывает PageOrder.Add(Metasound::Frontend::DefaultPageID)
777 Возвращает PageOrder
```

<a id="sym-680901"></a>

## UMetaSoundSettings::GeneratePageOrderInternal::__anon03fc9eb90f02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 755 · function

```
UMetaSoundSettings::GeneratePageOrderInternal::__anon03fc9eb90f02(const FMetaSoundPageSettings& InPageSettings)
```

Лямбда AST · строки 755–769

```
754 Захват лямбды — [&]
756 Обновляет bFoundTargetPage операцией |= с InPageSettings.UniqueId == InTargetPageID
757 Если (bFoundTargetPage)
759   Ветка препроцессора — #if WITH_EDITOR
760     Объявляет — const bool bIsCooked = !InPageSettings.GetExcludeFromCook(InPlatformName);
761     Если (bIsCooked)
763       Вызывает PageOrder.Add(InPageSettings.UniqueId)
765     Ветка препроцессора — #else
766       Вызывает PageOrder.Add(InPageSettings.UniqueId)
```

<a id="sym-680902"></a>

## UMetaSoundSettings::IteratePageSettings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSettings.cpp, строка 780 · function

```
void UMetaSoundSettings::IteratePageSettings(TFunctionRef<void (const FMetaSoundPageSettings &)> Iter,bool bReverse) const
```

AST · строки 780–798

```
782 Если (bReverse)
784   Цикл — for (int32 Index = PageSettings.Num() - 1; Index >= 0; --Index)
786     Вызывает Iter(PageSettings[Index])
788   Вызывает Iter(GetDefaultPageSettings())
790 Иначе
792   Вызывает Iter(GetDefaultPageSettings())
793   Перебор — for (const FMetaSoundPageSettings& Setting : PageSettings)
795     Вызывает Iter(Setting)
```

<a id="sym-680903"></a>

## ClampToMixerChannelCount

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 75 · function

```
int32 ClampToMixerChannelCount(int32 InChannels)
```

AST · строки 75–82

```
77 Если (InChannels <= 1)
77   Возвращает 1
78 Если (InChannels <= 2)
78   Возвращает 2
79 Если (InChannels <= 4)
79   Возвращает 4
80 Если (InChannels <= 6)
80   Возвращает 6
81 Возвращает 8
```

<a id="sym-680904"></a>

## Metasound::SourcePrivate::IsCookedForEditor

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 96 · function

```
bool Metasound::SourcePrivate::IsCookedForEditor(const FArchive & InArchive,const UObject * InObj)
```

AST · строки 96–103

```
98 Ветка препроцессора — #if WITH_EDITORONLY_DATA
99   Возвращает ((InArchive.GetPortFlags() & PPF_Duplicate) == 0) && InObj->GetPackage()->HasAnyPackageFlags(PKG_Cooked)
100   Ветка препроцессора — #else //WITH_EDITORONLY_DATA
101     Возвращает false
```

<a id="sym-680905"></a>

## Metasound::SourcePrivate::HasNotBeenLoggedForThisObject

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 109 · function

```
bool Metasound::SourcePrivate::HasNotBeenLoggedForThisObject(const UMetaSoundSource & InMetaSound,uint32 InLogLineNumber)
```

AST · строки 109–119

```
111 Операция — using FObjectAddressAndLineNum = TTuple<const void*, uint32>;
113 Объявляет — static TSet<FObjectAddressAndLineNum> LoggedSet;
115 Объявляет — bool bIsAlreadyInSet = false;
116 Вызывает LoggedSet.Add(FObjectAddressAndLineNum(&InMetaSound, InLogLineNumber), &bIsAlreadyInSet)
118 Возвращает !bIsAlreadyInSet
```

<a id="sym-680906"></a>

## Metasound::SourcePrivate::GetInitRegistrationOptions

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 121 · function

```
Frontend::FMetaSoundAssetRegistrationOptions Metasound::SourcePrivate::GetInitRegistrationOptions()
```

AST · строки 121–137

```
123 Объявляет — Frontend::FMetaSoundAssetRegistrationOptions RegOptions;
124 Записывает в RegOptions.bForceReregister значение false
125 Ветка препроцессора — #if !WITH_EDITOR
128   Записывает в RegOptions.bAutoUpdate значение false
130 Если (const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>())
132   Записывает в RegOptions.bAutoUpdateLogWarningOnDroppedConnection значение Settings->bAutoUpdateLogWarningOnDroppedConnection
133   Записывает в RegOptions.PageOrder значение Settings->GetPageOrder()
136 Возвращает RegOptions
```

<a id="sym-680907"></a>

## Metasound::SourcePrivate::FParameterRouter::FindOrCreateDataChannelForReader

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 151 · function

```
TSharedPtr<TSpscQueue<FMetaSoundParameterTransmitter::FParameter>> Metasound::SourcePrivate::FParameterRouter::FindOrCreateDataChannelForReader(Audio::DeviceID InDeviceID,uint64 InstanceID)
```

AST · строки 151–155

```
153 Объявляет — constexpr bool bIsForWriter = false;
154 Возвращает FindOrCreateDataChannel(InDeviceID, InstanceID, bIsForWriter)
```

<a id="sym-680908"></a>

## Metasound::SourcePrivate::FParameterRouter::FindOrCreateDataChannelForWriter

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 157 · function

```
TSharedPtr<TSpscQueue<FMetaSoundParameterTransmitter::FParameter>> Metasound::SourcePrivate::FParameterRouter::FindOrCreateDataChannelForWriter(Audio::DeviceID InDeviceID,uint64 InstanceID)
```

AST · строки 157–161

```
159 Объявляет — constexpr bool bIsForWriter = true;
160 Возвращает FindOrCreateDataChannel(InDeviceID, InstanceID, bIsForWriter)
```

<a id="sym-680909"></a>

## Metasound::SourcePrivate::FParameterRouter::FindOrCreateDataChannel

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 165 · function

```
TSharedPtr<TSpscQueue<FMetaSoundParameterTransmitter::FParameter>> Metasound::SourcePrivate::FParameterRouter::FindOrCreateDataChannel(Audio::DeviceID InDeviceID,uint64 InstanceID,bool bIsForWriter)
```

AST · строки 165–202

```
167 Объявляет — FScopeLock Lock(&DataChannelMapCS);
169 Объявляет — FAudioDeviceIDAndInstanceID Key = {InDeviceID, InstanceID};
170 Объявляет — const bool bIsForReader = !bIsForWriter;
172 Если (FQueueState* State = DataChannels.Find(Key))
176   Объявляет — const bool bIsAvailable = bIsForReader || (State->bWriterAvailable && bIsForWriter);
177   Если (bIsAvailable)
179     Объявляет — TSharedPtr<TSpscQueue<FMetaSoundParameterTransmitter::FParameter>> Channel = State->DataChannel.Pin();
180     Если (Channel.IsValid())
182       Если (bIsForWriter)
184         Записывает в State->bWriterAvailable значение false
186       Возвращает Channel
191 Объявляет — TSharedPtr<TSpscQueue<FMetaSoundParameterTransmitter::FParameter>> NewChannel = MakeShared<TSpscQueue<FMetaSoundParameterTransmitter::FParameter>>();
193 Объявляет — FQueueState NewState;
194 Записывает в NewState.DataChannel значение NewChannel
195 Если (bIsForWriter)
197   Записывает в NewState.bWriterAvailable значение false
200 Вызывает DataChannels.Add(Key, NewState)
201 Возвращает NewChannel
```

<a id="sym-680910"></a>

## Metasound::SourcePrivate::CreateUObjectProxies

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 208 · function

```
void Metasound::SourcePrivate::CreateUObjectProxies(const Frontend::IDataTypeRegistry & InRegistry,FName InVertexTypeName,bool bClearUObjectPointers,FAudioParameter & InOutParamToInit)
```

AST · строки 208–245

```
210 Объявляет — using namespace Metasound;
212 Выбор ветви — switch (InOutParamToInit.ParamType)
214   Ветка EAudioParameterType::Object
216     Объявляет — TSharedPtr<Audio::IProxyData> ProxyPtr = InRegistry.CreateProxyFromUObject(InVertexTypeName, InOutParamToInit.ObjectParam);
217     Вызывает InOutParamToInit.ObjectProxies.Emplace(MoveTemp(ProxyPtr))
219     Если (bClearUObjectPointers)
221       Записывает в InOutParamToInit.ObjectParam значение nullptr
224     Выходит из ближайшего цикла или switch — break;
226   Ветка EAudioParameterType::ObjectArray
228     Объявляет — const FName ElementTypeName = CreateElementTypeNameFromArrayTypeName(InVertexTypeName);
229     Перебор — for (TObjectPtr<UObject>& Object : InOutParamToInit.ArrayObjectParam)
231       Объявляет — TSharedPtr<Audio::IProxyData> ProxyPtr = InRegistry.CreateProxyFromUObject(ElementTypeName, Object);
232       Вызывает InOutParamToInit.ObjectProxies.Emplace(MoveTemp(ProxyPtr))
235     Если (bClearUObjectPointers)
237       Вызывает InOutParamToInit.ArrayObjectParam.Reset()
240     Выходит из ближайшего цикла или switch — break;
242   Ветка default
243     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-680911"></a>

## Metasound::SourcePrivate::MakeAudioParameter

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 247 · function

```
FAudioParameter Metasound::SourcePrivate::MakeAudioParameter(const Frontend::IDataTypeRegistry & InRegistry,FName InParamName,FName InTypeName,const FMetasoundFrontendLiteral & InLiteral,bool bCreateUObjectProxies)
```

AST · строки 247–354

```
249 Объявляет — constexpr bool bClearUObjectPointers = false;
251 Объявляет — FAudioParameter Params;
252 Записывает в Params.ParamName значение InParamName
253 Записывает в Params.TypeName значение InTypeName
254 Объявляет — const EMetasoundFrontendLiteralType InLiteralType = InLiteral.GetType();
256 Если (Params.TypeName == TriggerName)
258   Записывает в Params.ParamType значение EAudioParameterType::Trigger
259   Вызывает check(InLiteralType == EMetasoundFrontendLiteralType::Boolean || InLiteralType == EMetasoundFrontendLiteralType::None)
263 Выбор ветви — switch (InLiteralType)
265   Ветка EMetasoundFrontendLiteralType::Boolean
267     Если (Params.TypeName != TriggerName)
269       Записывает в Params.ParamType значение EAudioParameterType::Boolean
272     Вызывает ensure(InLiteral.TryGet(Params.BoolParam))
274     Выходит из ближайшего цикла или switch — break;
276   Ветка EMetasoundFrontendLiteralType::BooleanArray
278     Записывает в Params.ParamType значение EAudioParameterType::BooleanArray
279     Вызывает ensure(InLiteral.TryGet(Params.ArrayBoolParam))
281     Выходит из ближайшего цикла или switch — break;
283   Ветка EMetasoundFrontendLiteralType::Integer
285     Записывает в Params.ParamType значение EAudioParameterType::Integer
286     Вызывает ensure(InLiteral.TryGet(Params.IntParam))
288     Выходит из ближайшего цикла или switch — break;
290   Ветка EMetasoundFrontendLiteralType::IntegerArray
292     Записывает в Params.ParamType значение EAudioParameterType::IntegerArray
293     Вызывает ensure(InLiteral.TryGet(Params.ArrayIntParam))
295     Выходит из ближайшего цикла или switch — break;
297   Ветка EMetasoundFrontendLiteralType::Float
299     Записывает в Params.ParamType значение EAudioParameterType::Float
300     Вызывает ensure(InLiteral.TryGet(Params.FloatParam))
302     Выходит из ближайшего цикла или switch — break;
304   Ветка EMetasoundFrontendLiteralType::FloatArray
306     Записывает в Params.ParamType значение EAudioParameterType::FloatArray
307     Вызывает ensure(InLiteral.TryGet(Params.ArrayFloatParam))
309     Выходит из ближайшего цикла или switch — break;
311   Ветка EMetasoundFrontendLiteralType::String
313     Записывает в Params.ParamType значение EAudioParameterType::String
314     Вызывает ensure(InLiteral.TryGet(Params.StringParam))
316     Выходит из ближайшего цикла или switch — break;
318   Ветка EMetasoundFrontendLiteralType::StringArray
320     Записывает в Params.ParamType значение EAudioParameterType::StringArray
321     Вызывает ensure(InLiteral.TryGet(Params.ArrayStringParam))
323     Выходит из ближайшего цикла или switch — break;
325   Ветка EMetasoundFrontendLiteralType::UObject
327     Записывает в Params.ParamType значение EAudioParameterType::Object
328     Объявляет — UObject* Object = nullptr;
329     Вызывает ensure(InLiteral.TryGet(Object))
330     Записывает в Params.ObjectParam значение Object
331     Если (bCreateUObjectProxies)
333       Вызывает CreateUObjectProxies(InRegistry, InTypeName, bClearUObjectPointers, Params)
336     Выходит из ближайшего цикла или switch — break;
338   Ветка EMetasoundFrontendLiteralType::UObjectArray
340     Записывает в Params.ParamType значение EAudioParameterType::ObjectArray
341     Вызывает ensure(InLiteral.TryGet(MutableView(Params.ArrayObjectParam)))
342     Если (bCreateUObjectProxies)
344       Вызывает CreateUObjectProxies(InRegistry, InTypeName, bClearUObjectPointers, Params)
347     Выходит из ближайшего цикла или switch — break;
349   Ветка default
350     Выходит из ближайшего цикла или switch — break;
353 Возвращает Params
```

<a id="sym-680912"></a>

## Metasound::FGeneratorInstanceInfo::FGeneratorInstanceInfo

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 358 · function

```
Metasound::FGeneratorInstanceInfo::FGeneratorInstanceInfo(uint64 InAudioComponentID,uint64 InInstanceID,TWeakPtr<FMetasoundGenerator> InGenerator)
```

AST · строки 358–361

```
358 Инициализирует — : AudioComponentID(InAudioComponentID), InstanceID(InInstanceID), Generator(InGenerator)
360 Пустое тело функции.
```

<a id="sym-680913"></a>

## UMetaSoundSource::FAudioParameterCollector::FSortPredicate::operator ()

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 380 · function

```
bool UMetaSoundSource::FAudioParameterCollector::FSortPredicate::operator ()(const FAudioParameter & InLHS,const FAudioParameter & InRHS) const
```

Возвращает результат InLHS.ParamName.FastLess с аргументами InRHS.ParamName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–383

```
382 Возвращает InLHS.ParamName.FastLess(InRHS.ParamName)
```

<a id="sym-680914"></a>

## UMetaSoundSource::FAudioParameterCollector::FProjection::operator ()

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 389 · function

```
FName UMetaSoundSource::FAudioParameterCollector::FProjection::operator ()(const FAudioParameter & InParam) const
```

AST · строки 389–392

```
391 Возвращает InParam.ParamName
```

<a id="sym-680915"></a>

## UMetaSoundSource::FAudioParameterCollector::FAudioParameterCollector

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 400 · function

```
UMetaSoundSource::FAudioParameterCollector::FAudioParameterCollector(TArray<FAudioParameter> & InOutParameters)
```

AST · строки 400–404

```
401 Инициализирует — : Parameters(InOutParameters)
403 Вызывает Algo::Sort(Parameters, FSortPredicate())
```

<a id="sym-680916"></a>

## UMetaSoundSource::FAudioParameterCollector::FAudioParameterCollector

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 408 · prototype

```
UMetaSoundSource::FAudioParameterCollector::FAudioParameterCollector(const FAudioParameterCollector &)
```

Явное объявление · строки 408–408

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-680917"></a>

## UMetaSoundSource::FAudioParameterCollector::FAudioParameterCollector

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 409 · prototype

```
UMetaSoundSource::FAudioParameterCollector::FAudioParameterCollector(FAudioParameterCollector &&)
```

Явное объявление · строки 409–409

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-680918"></a>

## UMetaSoundSource::FAudioParameterCollector::operator =

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 410 · prototype

```
FAudioParameterCollector & UMetaSoundSource::FAudioParameterCollector::operator =(const FAudioParameterCollector &)
```

Явное объявление · строки 410–410

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-680919"></a>

## UMetaSoundSource::FAudioParameterCollector::operator =

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 411 · prototype

```
FAudioParameterCollector & UMetaSoundSource::FAudioParameterCollector::operator =(FAudioParameterCollector &&)
```

Явное объявление · строки 411–411

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-680920"></a>

## UMetaSoundSource::FAudioParameterCollector::CollectPresetOverrides

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 414 · function

```
void UMetaSoundSource::FAudioParameterCollector::CollectPresetOverrides(const FMetasoundFrontendDocument & Document,const Metasound::TSortedVertexNameMap<FRuntimeInput> & InInputMap)
```

AST · строки 414–458

```
416 Объявляет — using namespace Metasound;
417 Объявляет — using namespace Metasound::Frontend;
419 Объявляет — const FPresetTemplate* PresetTemplate = Document.Template.GetPtr<FPresetTemplate>();
420 Если (!PresetTemplate)
422   Завершает вызов без значения
425 Если (InInputMap.IsEmpty())
427   Завершает вызов без значения
430 Объявляет — TArray<const FMetasoundFrontendClassInput*> ClassInputs;
431 Вызывает Algo::Transform(Document.RootGraph.GetDefaultInterface().Inputs, ClassInputs, [](const FMetasoundFrontendClassInput& Input) { return &Input; })
433 Перебор — for (const TPair<FVertexName, FRuntimeInput>& Pair : InInputMap)
436   Объявляет — int32 InsertPos = Algo::LowerBoundBy(Parameters, Pair.Key, FProjection(), FSortPredicate());
438   Объявляет — const bool bDoesNotAlreadyExist = (InsertPos >= Parameters.Num()) || (Pair.Key != Parameters[InsertPos].ParamName);
439   Если (bDoesNotAlreadyExist)
441     Объявляет — auto IsInput = [&Pair](const FMetasoundFrontendClassInput* Input) { return Input->Name == Pair.Key; };
442     Объявляет — const int32 ClassIndex = ClassInputs.IndexOfByPredicate(IsInput);
443     Если (ClassIndex != INDEX_NONE)
446       Объявляет — const FGuid& NodeID = ClassInputs[ClassIndex]->NodeID;
447       Если (const FPresetVertexMetadata* VertexMetadata = PresetTemplate->FindConstVertexMetadata<FPresetVertexMetadata>(NodeID))
449         Если (VertexMetadata->bOverrideInheritedDefault)
451           Вызывает Parameters.Insert(Pair.Value.DefaultParameter, InsertPos)
454       Вызывает ClassInputs.RemoveAtSwap(ClassIndex, EAllowShrinking::No)
```

<a id="sym-680921"></a>

## UMetaSoundSource::FAudioParameterCollector::CollectPresetOverrides::__anon141d3d990102

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 431 · function

```
UMetaSoundSource::FAudioParameterCollector::CollectPresetOverrides::__anon141d3d990102(const FMetasoundFrontendClassInput& Input)
```

Лямбда AST · строки 431–431

```
431 Захват лямбды — []
431 Возвращает &Input
```

<a id="sym-680922"></a>

## UMetaSoundSource::FAudioParameterCollector::CollectPresetOverrides::__anon141d3d990202

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 441 · function

```
UMetaSoundSource::FAudioParameterCollector::CollectPresetOverrides::__anon141d3d990202(const FMetasoundFrontendClassInput* Input)
```

Лямбда AST · строки 441–441

```
441 Захват лямбды — [&Pair]
441 Возвращает Input->Name == Pair.Key
```

<a id="sym-680923"></a>

## UMetaSoundSource::UMetaSoundSource

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 465 · function

```
UMetaSoundSource::UMetaSoundSource(const FObjectInitializer & ObjectInitializer)
```

AST · строки 465–483

```
466 Инициализирует — : Super(ObjectInitializer) , FMetasoundAssetBase()
473 Записывает в RootMetasoundDocument.RootGraph.ID значение FGuid(0x4D657461, 0x536F756E, 0x64536F75, 0x72636500)
475 Записывает в bProcedural значение true
476 Записывает в bRequiresStopFade значение true
477 Записывает в NumChannels значение 1
481 Объявляет — static const FName DefaultDiscreteFormat(TEXT("Cat:Mono1Dot0"));
482 Записывает в ChannelAgnosticCustomFormat значение DefaultDiscreteFormat
```

<a id="sym-680924"></a>

## UMetaSoundSource::GetBaseMetaSoundUClass

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 485 · function

```
const UClass & UMetaSoundSource::GetBaseMetaSoundUClass() const
```

Границы Ctags · строки 485–488

```
487 Возвращает *UMetaSoundSource::StaticClass()
```

<a id="sym-680925"></a>

## UMetaSoundSource::GetBuilderUClass

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 490 · function

```
const UClass & UMetaSoundSource::GetBuilderUClass() const
```

Границы Ctags · строки 490–493

```
492 Возвращает *UMetaSoundSourceBuilder::StaticClass()
```

<a id="sym-680926"></a>

## UMetaSoundSource::GetDefaultAccessFlags

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 495 · function

```
EMetasoundFrontendClassAccessFlags UMetaSoundSource::GetDefaultAccessFlags() const
```

AST · строки 495–498

```
497 Возвращает EMetasoundFrontendClassAccessFlags::None
```

<a id="sym-680927"></a>

## UMetaSoundSource::GetConstDocument

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 500 · function

```
const FMetasoundFrontendDocument & UMetaSoundSource::GetConstDocument() const
```

Границы Ctags · строки 500–503

```
502 Возвращает RootMetasoundDocument
```

<a id="sym-680928"></a>

## UMetaSoundSource::PostEditUndo

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 506 · function

```
void UMetaSoundSource::PostEditUndo()
```

AST · строки 506–512

```
508 Вызывает Super::PostEditUndo()
510 Объявляет — TScriptInterface<IMetaSoundDocumentInterface> DocInterface(this);
511 Вызывает Metasound::Engine::FAssetHelper::PostEditUndo(DocInterface)
```

<a id="sym-680929"></a>

## UMetaSoundSource::PreDuplicate

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 514 · function

```
void UMetaSoundSource::PreDuplicate(FObjectDuplicationParameters & DupParams)
```

AST · строки 514–518

```
516 Вызывает Super::PreDuplicate(DupParams)
517 Вызывает Metasound::Engine::FAssetHelper::PreDuplicate(this, DupParams)
```

<a id="sym-680930"></a>

## UMetaSoundSource::PostDuplicate

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 520 · function

```
void UMetaSoundSource::PostDuplicate(EDuplicateMode::Type InDuplicateMode)
```

AST · строки 520–524

```
522 Вызывает Super::PostDuplicate(InDuplicateMode)
523 Вызывает Metasound::Engine::FAssetHelper::PostDuplicate(this, InDuplicateMode)
```

<a id="sym-680931"></a>

## UMetaSoundSource::PostEditChangeProperty

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 526 · function

```
void UMetaSoundSource::PostEditChangeProperty(FPropertyChangedEvent & InEvent)
```

AST с фрагментами · строки 526–559

```
528 Вызывает Super::PostEditChangeProperty(InEvent)
530 Если (InEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UMetaSoundSource, OutputFormat))
532   Вызывает PostEditChangeOutputFormat()
538 Если (InEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UMetaSoundSource, ChannelAgnosticCustomFormat) || InEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UMetaSoundSource, ChannelAgnosticFormatChooser))
541   Если (OutputFormat == EMetaSoundOutputAudioFormat::ChannelAgnostic && ChannelAgnosticFormatChooser == EMetasoundChannelAgnosticSourceFormatChooser::Custom && !ChannelAgnosticCustomFormat.IsNone())
545     Вложенное определение — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS
550     Операция — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS
553 Если (InEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UMetaSoundSource, SampleRateOverride) || InEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UMetaSoundSource, BlockRateOverride) || InEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UMetaSoundSource, QualitySetting) )
557   Вызывает PostEditChangeQualitySettings()
```

<a id="sym-680932"></a>

## UMetaSoundSource::CanEditChange

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 561 · function

```
bool UMetaSoundSource::CanEditChange(const FProperty * InProperty) const
```

AST · строки 561–594

```
563 Если (!Super::CanEditChange(InProperty))
565   Возвращает false
569 Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UMetaSoundSource, QualitySetting))
571   Объявляет — const TArray<FName> Platforms = FDataDrivenPlatformInfoRegistry::GetSortedPlatformNames(EPlatformInfoType::AllPlatformInfos);
572   Объявляет — const int32 DefaultBlockRate = BlockRateOverride.GetDefault();
573   Объявляет — const float DefaultSampleRate = SampleRateOverride.GetDefault();
575   Если (DefaultBlockRate > 0 && DefaultSampleRate > 0)
577     Возвращает false
580   Перебор — for (const FName Platform : Platforms)
582     Если (BlockRateOverride.GetValueForPlatform(Platform) != DefaultBlockRate )
584       Возвращает false
586     Если (!FMath::IsNearlyEqual(SampleRateOverride.GetValueForPlatform(Platform), DefaultSampleRate))
588       Возвращает false
593 Возвращает true
```

<a id="sym-680933"></a>

## UMetaSoundSource::IsDataValid

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 596 · function

```
EDataValidationResult UMetaSoundSource::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 596–600

```
598 Объявляет — const EDataValidationResult Result = Metasound::Engine::FAssetHelper::IsDataValid(*this, RootMetasoundDocument, Context);
599 Возвращает CombineDataValidationResults(Result, Super::IsDataValid(Context))
```

<a id="sym-680934"></a>

## UMetaSoundSource::PostEditChangeOutputFormat

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 602 · function

```
void UMetaSoundSource::PostEditChangeOutputFormat()
```

AST · строки 602–623

```
604 Объявляет — using namespace Metasound::Engine;
606 Объявляет — EMetaSoundBuilderResult Result = EMetaSoundBuilderResult::Failed;
607 Объявляет — UMetaSoundSourceBuilder& SourceBuilder = FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding<UMetaSoundSourceBuilder>(*this);
608 Вызывает SourceBuilder.SetFormat(OutputFormat, Result)
610 Если (Result == EMetaSoundBuilderResult::Succeeded)
613   Вызывает ConformObjectToDocument()
617   Если (EditorGraph)
619     Вызывает EditorGraph->RegisterGraphWithFrontend()
621   Вызывает MarkPackageDirty()
```

<a id="sym-680935"></a>

## UMetaSoundSource::PostEditChangeQualitySettings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 625 · function

```
void UMetaSoundSource::PostEditChangeQualitySettings()
```

AST · строки 625–639

```
628 Записывает в SampleRate значение GetOperatorSettings(CachedAudioDeviceSampleRate).GetSampleRate()
631 Если (const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>())
633   Объявляет — auto FindByName = [&Name = QualitySetting](const FMetaSoundQualitySettings& Q) -> bool { return Q.Name == Name; };
634   Если (const FMetaSoundQualitySettings* Found = Settings->GetQualitySettings().FindByPredicate(FindByName))
636     Записывает в QualitySettingGuid значение Found->UniqueId
```

<a id="sym-680936"></a>

## UMetaSoundSource::PostEditChangeQualitySettings::__anon141d3d990302

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 633 · function

```
bool UMetaSoundSource::PostEditChangeQualitySettings::__anon141d3d990302(const FMetaSoundQualitySettings& Q)
```

Лямбда AST · строки 633–633

```
633 Захват лямбды — [&Name = QualitySetting]
633 Возвращает Q.Name == Name
```

<a id="sym-680937"></a>

## UMetaSoundSource::ConformObjectToDocument

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 643 · function

```
bool UMetaSoundSource::ConformObjectToDocument()
```

AST с фрагментами · строки 643–695

```
645 Объявляет — using namespace Metasound::Engine;
646 Объявляет — using namespace Metasound::Frontend;
648 Объявляет — bool bDidAlterObjectData = false;
652 Объявляет — const FOutputAudioFormatInfoMap& FormatInfo = GetOutputAudioFormatInfo();
653 Перебор — for (const FOutputAudioFormatInfoPair& Pair : FormatInfo)
655   Если (RootMetasoundDocument.Interfaces.Contains(Pair.Value.InterfaceVersion))
660     Если (Pair.Key == EMetaSoundOutputAudioFormat::ChannelAgnostic)
664       Объявляет — int32 ResolvedChannels = 1;
665       Если (ChannelAgnosticFormatChooser == EMetasoundChannelAgnosticSourceFormatChooser::Custom && !ChannelAgnosticCustomFormat.IsNone())
667         Вложенное определение — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS
672         Операция — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS
676       Если (OutputFormat != Pair.Key || NumChannels != ResolvedChannels)
678         Записывает в OutputFormat значение Pair.Key
679         Записывает в NumChannels значение ResolvedChannels
680         Записывает в bDidAlterObjectData значение true
683     Иначе
683       Если ((OutputFormat != Pair.Key) || (NumChannels != Pair.Value.OutputVertexChannelOrder.Num()))
685         Записывает в OutputFormat значение Pair.Key
686         Записывает в NumChannels значение Pair.Value.OutputVertexChannelOrder.Num()
687         Записывает в bDidAlterObjectData значение true
690     Выходит из ближайшего цикла или switch — break;
694 Возвращает bDidAlterObjectData
```

<a id="sym-680938"></a>

## UMetaSoundSource::GetAssetPathChecked

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 697 · function

```
FTopLevelAssetPath UMetaSoundSource::GetAssetPathChecked() const
```

Возвращает результат Metasound::Engine::FAssetHelper::GetAssetPathChecked с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 697–700

```
699 Возвращает Metasound::Engine::FAssetHelper::GetAssetPathChecked(*this)
```

<a id="sym-680939"></a>

## UMetaSoundSource::BeginDestroy

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 702 · function

```
void UMetaSoundSource::BeginDestroy()
```

AST · строки 702–706

```
704 Вызывает OnNotifyBeginDestroy()
705 Вызывает Super::BeginDestroy()
```

<a id="sym-680940"></a>

## UMetaSoundSource::PreSave

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 708 · function

```
void UMetaSoundSource::PreSave(FObjectPreSaveContext InSaveContext)
```

AST · строки 708–712

```
710 Вызывает Super::PreSave(InSaveContext)
711 Вызывает Metasound::Engine::FAssetHelper::PreSaveAsset(*this, InSaveContext)
```

<a id="sym-680941"></a>

## UMetaSoundSource::Serialize

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 714 · function

```
void UMetaSoundSource::Serialize(FArchive & InArchive)
```

AST · строки 714–727

```
716 Объявляет — using namespace Metasound::SourcePrivate;
718 Вызывает Super::Serialize(InArchive)
719 Вызывает Metasound::Engine::FAssetHelper::SerializeToArchive(*this, InArchive)
722 Если (InArchive.IsCooking() || (FPlatformProperties::RequiresCookedData() && InArchive.IsLoading()) || IsCookedForEditor(InArchive, this))
724   Объявляет — const FName PlatformName = InArchive.CookingTarget() ? *InArchive.CookingTarget()->IniPlatformName() : FName(FPlatformProperties::IniPlatformName());
725   Вызывает SerializeCookedQualitySettings(PlatformName, InArchive)
```

<a id="sym-680942"></a>

## UMetaSoundSource::GetQualitySettings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 729 · function

```
bool UMetaSoundSource::GetQualitySettings(const FName InPlatformName,Metasound::SourcePrivate::FCookedQualitySettings & OutQualitySettings) const
```

AST · строки 729–796

```
732 Ветка препроцессора — #if WITH_EDITORONLY_DATA
735   Если (const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>())
737     Если (const FMetaSoundQualitySettings* Found = Settings->GetQualitySettings().FindByPredicate([&QT = QualitySetting](const FMetaSoundQualitySettings& Q) -> bool { return Q.Name == QT; }))
740       Если (const float Value = Found->BlockRate.GetValueForPlatform(InPlatformName); Value > 0.f)
742         Вызывает UE_LOGF(LogMetaSound, VeryVerbose, "Metasound [%ls] using Quality '%ls', BlockRate=%3.3f", *GetName(), *QualitySetting.ToString(), Value)
743         Записывает в OutQualitySettings.BlockRate значение Value
745       Если (const int32 Value = Found->SampleRate.GetValueForPlatform(InPlatformName); Value > 0)
747         Вызывает UE_LOGF(LogMetaSound, VeryVerbose, "Metasound [%ls] using Quality '%ls', SampleRate=%d", *GetName(), *QualitySetting.ToString(), Value)
748         Записывает в OutQualitySettings.SampleRate значение Value
754   Если (const float SerializedBlockRate = BlockRateOverride.GetValueForPlatform(InPlatformName); SerializedBlockRate > 0.0f)
756     Вызывает UE_LOGF(LogMetaSound, VeryVerbose, "Metasound [%ls] BlockRate Override: %3.3f", *GetName(), SerializedBlockRate)
757     Записывает в OutQualitySettings.BlockRate значение SerializedBlockRate
759   Если (const int32 SerializedSampleRate = SampleRateOverride.GetValueForPlatform(InPlatformName); SerializedSampleRate > 0)
761     Вызывает UE_LOGF(LogMetaSound, VeryVerbose, "Metasound [%ls] SampleRate Override: %d", *GetName(), SerializedSampleRate)
762     Записывает в OutQualitySettings.SampleRate значение SerializedSampleRate
766   Вызывает UE_LOGF(LogMetaSound, Verbose, "Metasound [%ls] using SampleRate=%d, BlockRate=%2.3f (not-cooked)", *GetName(), OutQualitySettings.SampleRate.GetValue(), OutQualitySettings.BlockRate.GetValue())
769   Возвращает true
771   Ветка препроцессора — #else //WITH_EDITORONLY_DATA
774     Если (CookedQualitySettings)
776       Если (const float SerializedBlockRate = CookedQualitySettings->BlockRate.GetValue(); SerializedBlockRate > 0.0f)
778         Вызывает UE_LOGF(LogMetaSound, VeryVerbose, "Metasound [%ls] BlockRate: %3.3f", *GetName(), SerializedBlockRate)
779         Записывает в OutQualitySettings.BlockRate значение SerializedBlockRate
781       Если (const int32 SerializedSampleRate = CookedQualitySettings->SampleRate.GetValue(); SerializedSampleRate > 0)
783         Вызывает UE_LOGF(LogMetaSound, VeryVerbose, "Metasound [%ls] SampleRate: %d", *GetName(), SerializedSampleRate)
784         Записывает в OutQualitySettings.SampleRate значение SerializedSampleRate
787       Вызывает UE_LOGF(LogMetaSound, Verbose, "Metasound [%ls] using SampleRate=%d, BlockRate=%2.3f (cooked)", *GetName(), OutQualitySettings.SampleRate.GetValue(), OutQualitySettings.BlockRate.GetValue())
789       Возвращает true
793     Возвращает false
```

<a id="sym-680943"></a>

## UMetaSoundSource::GetQualitySettings::__anon141d3d990402

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 737 · function

```
bool UMetaSoundSource::GetQualitySettings::__anon141d3d990402(const FMetaSoundQualitySettings& Q)
```

Лямбда AST · строки 737–737

```
737 Захват лямбды — [&QT = QualitySetting]
737 Возвращает Q.Name == QT
```

<a id="sym-680944"></a>

## UMetaSoundSource::SerializeCookedQualitySettings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 797 · function

```
void UMetaSoundSource::SerializeCookedQualitySettings(const FName PlatformName,FArchive & Ar)
```

AST · строки 797–811

```
799 Объявляет — Metasound::SourcePrivate::FCookedQualitySettings Settings;
800 Если (Ar.IsSaving())
802   Вызывает GetQualitySettings(PlatformName, Settings)
805 Вызывает FMetaSoundQualitySettings::StaticStruct()->SerializeItem(Ar,&Settings,nullptr)
807 Если (Ar.IsLoading())
809   Записывает в CookedQualitySettings значение MakePimpl<Metasound::SourcePrivate::FCookedQualitySettings>(Settings)
```

<a id="sym-680945"></a>

## NumChannelsToFormat

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 813 · function

```
TSharedPtr<const Audio::FDiscreteChannelTypeFamily> NumChannelsToFormat(const int32 NumChannels)
```

Возвращает результат Audio::FChannelAgnosticUtils::FindDiscreteFormatFromNumChannels с аргументами NumChannels. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 813–816

```
815 Возвращает Audio::FChannelAgnosticUtils::FindDiscreteFormatFromNumChannels(NumChannels)
```

<a id="sym-680946"></a>

## UMetaSoundSource::CalculateAutoSourceFormat

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 818 · function

```
TSharedPtr<const Audio::FChannelTypeFamily> UMetaSoundSource::CalculateAutoSourceFormat(const TArray<FAudioParameter> & InParams) const
```

AST · строки 818–876

```
820 Объявляет — using namespace Audio;
823 Если (OutputFormat == EMetaSoundOutputAudioFormat::ChannelAgnostic)
828   Объявляет — int32 GreatestNumChannels = 1;
830   Вызывает checkf(RuntimeInputData.bIsValid.load(), TEXT("RuntimeInputData must be cached before calling CalculateAutoSourceFormat"))
833   Перебор — for (const auto& Pair : RuntimeInputData.InputMap)
835     Объявляет — const FRuntimeInput& RuntimeInput = Pair.Value;
836     Объявляет — const FAudioParameter* Parameter = &RuntimeInput.DefaultParameter;
838     Если (const FAudioParameter* Found = InParams.FindByPredicate([&RuntimeInput](const FAudioParameter& Param) -> bool { return Param.ParamName == RuntimeInput.Name; }))
840       Записывает в Parameter значение Found
844     Если ((EAudioParameterType::Object == Parameter->ParamType) || (EAudioParameterType::ObjectArray == Parameter->ParamType))
846       Перебор — for (const TSharedPtr<IProxyData>& ObjProxy : Parameter->ObjectProxies)
848         Если (const ISoundWaveContainer* Container = QueryInterface<ISoundWaveContainer>(ObjProxy.Get()))
850           Перебор — for (const FSoundWaveProxyPtr& SoundProxyPtr : Container->GetContainedWaveProxies())
852             Если (SoundProxyPtr.IsValid())
854               Записывает в GreatestNumChannels значение FMath::Max(GreatestNumChannels, (int32)SoundProxyPtr->GetSoundWaveDataRef()->GetNumChannels())
859         Иначе
859           Если (const FSoundWaveProxy* SoundProxy = QueryInterface<FSoundWaveProxy>(ObjProxy.Get()))
861             Записывает в GreatestNumChannels значение FMath::Max(GreatestNumChannels, (int32)SoundProxy->GetSoundWaveDataRef()->GetNumChannels())
870   Если (const TSharedPtr<const Audio::FDiscreteChannelTypeFamily> SP = NumChannelsToFormat(GreatestNumChannels))
872     Возвращает SP
875 Возвращает nullptr
```

<a id="sym-680947"></a>

## UMetaSoundSource::CalculateAutoSourceFormat::__anon141d3d990502

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 838 · function

```
bool UMetaSoundSource::CalculateAutoSourceFormat::__anon141d3d990502(const FAudioParameter& Param)
```

Лямбда AST · строки 838–838

```
838 Захват лямбды — [&RuntimeInput]
838 Возвращает Param.ParamName == RuntimeInput.Name
```

<a id="sym-680948"></a>

## UMetaSoundSource::SetReferencedAssets

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 879 · function

```
void UMetaSoundSource::SetReferencedAssets(TSet<Metasound::Frontend::IMetaSoundAssetManager::FAssetRef> && InAssetRefs)
```

AST · строки 879–882

```
881 Вызывает Metasound::Engine::FAssetHelper::SetReferencedAssets(*this, MoveTemp(InAssetRefs))
```

<a id="sym-680949"></a>

## UMetaSoundSource::GetReferencedAssets

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 885 · function

```
TArray<FMetasoundAssetBase * > UMetaSoundSource::GetReferencedAssets() const
```

Возвращает результат Metasound::Engine::FAssetHelper::GetReferencedAssets с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 885–888

```
887 Возвращает Metasound::Engine::FAssetHelper::GetReferencedAssets(*this)
```

<a id="sym-680950"></a>

## UMetaSoundSource::OnAsyncReferencedAssetsLoaded

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 891 · function

```
void UMetaSoundSource::OnAsyncReferencedAssetsLoaded(const TArray<FMetasoundAssetBase * > & InAsyncReferences)
```

Передаёт управление Metasound::Engine::FAssetHelper::OnAsyncReferencedAssetsLoaded с аргументами *this, InAsyncReferences. Сам вызов записан как отдельная инструкция.

AST · строки 891–894

```
893 Вызывает Metasound::Engine::FAssetHelper::OnAsyncReferencedAssetsLoaded(*this, InAsyncReferences)
```

<a id="sym-680951"></a>

## UMetaSoundSource::MigrateEditorGraph

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 896 · function

```
void UMetaSoundSource::MigrateEditorGraph(FMetaSoundFrontendDocumentBuilder & OutBuilder)
```

AST с фрагментами · строки 896–905

```
898 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
904 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-680952"></a>

## UMetaSoundSource::GetGraph

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 907 · function

```
UEdGraph * UMetaSoundSource::GetGraph() const
```

AST · строки 907–910

```
909 Возвращает EditorGraph
```

<a id="sym-680953"></a>

## UMetaSoundSource::GetGraphChecked

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 912 · function

```
UEdGraph & UMetaSoundSource::GetGraphChecked() const
```

Границы Ctags · строки 912–916

```
914 Вызывает check(EditorGraph)
915 Возвращает *EditorGraph
```

<a id="sym-680954"></a>

## UMetaSoundSource::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 918 · function

```
FText UMetaSoundSource::GetDisplayName() const
```

AST · строки 918–922

```
920 Объявляет — FString TypeName = UMetaSoundSource::StaticClass()->GetName();
921 Возвращает FMetasoundAssetBase::GetDisplayName(MoveTemp(TypeName))
```

<a id="sym-680955"></a>

## UMetaSoundSource::PostLoad

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 925 · function

```
void UMetaSoundSource::PostLoad()
```

AST с фрагментами · строки 925–939

```
927 Вызывает Super::PostLoad()
929 Ветка препроцессора — #if WITH_EDITORONLY_DATA
930   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Metasound::Engine::FAssetHelper::PostLoad(*this, ReferenceAssetClassCache);
932   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
935 Записывает в Duration значение GetDuration()
936 Записывает в bLooping значение IsLooping()
938 Вызывает PostLoadQualitySettings()
```

<a id="sym-680956"></a>

## UMetaSoundSource::PostLoadQualitySettings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 941 · function

```
void UMetaSoundSource::PostLoadQualitySettings()
```

AST · строки 941–978

```
943 Ветка препроцессора — #if WITH_EDITORONLY_DATA
946   Если (UMetaSoundSettings* Settings = GetMutableDefault<UMetaSoundSettings>())
948     Вызывает ResolveQualitySettings(Settings)
951     Вызывает Settings->OnSettingChanged().AddWeakLambda(this, [WeakSource = MakeWeakObjectPtr(this)](UObject* InObj, struct FPropertyChangedEvent& InEvent) { if ( WeakSource.IsValid() && InEvent.GetMemberPropertyName() == UMetaSoundSettings::GetQualitySettingPropertyName() ) { WeakSource->ResolveQualitySettings(CastChecked<UMetaSoundSettings>(InObj)); } })
964     Объявляет — auto ResetOperatorSettings = [WeakSource = MakeWeakObjectPtr(this)](IConsoleVariable* Var) { if (WeakSource.IsValid()) { WeakSource->ResolveQualitySettings(GetMutableDefault<UMetaSoundSettings>()); // Override SampleRate with the Operator settings version which uses our Quality settings. WeakSource->SampleRate = WeakSource->GetOperatorSettings(WeakSource->CachedAudioDeviceSampleRate).GetSampleRate(); } };
974     Вызывает Metasound::Frontend::GetBlockRateOverrideChangedDelegate().AddWeakLambda(this, ResetOperatorSettings)
975     Вызывает Metasound::Frontend::GetSampleRateOverrideChangedDelegate().AddWeakLambda(this, ResetOperatorSettings)
```

<a id="sym-680957"></a>

## UMetaSoundSource::PostLoadQualitySettings::__anon141d3d990602

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 952 · function

```
UMetaSoundSource::PostLoadQualitySettings::__anon141d3d990602(UObject* InObj, struct FPropertyChangedEvent& InEvent)
```

Лямбда AST · строки 952–960

```
951 Захват лямбды — [WeakSource = MakeWeakObjectPtr(this)]
953 Если ( WeakSource.IsValid() && InEvent.GetMemberPropertyName() == UMetaSoundSettings::GetQualitySettingPropertyName() )
958   Вызывает WeakSource->ResolveQualitySettings(CastChecked<UMetaSoundSettings>(InObj))
```

<a id="sym-680958"></a>

## UMetaSoundSource::PostLoadQualitySettings::__anon141d3d990702

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 965 · function

```
UMetaSoundSource::PostLoadQualitySettings::__anon141d3d990702(IConsoleVariable* Var)
```

Лямбда AST · строки 965–973

```
964 Захват лямбды — [WeakSource = MakeWeakObjectPtr(this)]
966 Если (WeakSource.IsValid())
968   Вызывает WeakSource->ResolveQualitySettings(GetMutableDefault<UMetaSoundSettings>())
971   Записывает в WeakSource->SampleRate значение WeakSource->GetOperatorSettings(WeakSource->CachedAudioDeviceSampleRate).GetSampleRate()
```

<a id="sym-680959"></a>

## UMetaSoundSource::ResolveQualitySettings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 980 · function

```
void UMetaSoundSource::ResolveQualitySettings(const UMetaSoundSettings * Settings)
```

AST · строки 980–1021

```
982 Ветка препроцессора — #if WITH_EDITORONLY_DATA
984   Объявляет — const FMetaSoundQualitySettings* Resolved = nullptr;
987   Объявляет — auto FindByName = [&Name = QualitySetting](const FMetaSoundQualitySettings& Q) -> bool { return Q.Name == Name; };
988   Записывает в Resolved значение Settings->GetQualitySettings().FindByPredicate(FindByName)
991   Если (!Resolved && QualitySettingGuid.IsValid())
993     Объявляет — auto FindByGuid = [&Guid = QualitySettingGuid](const FMetaSoundQualitySettings& Q) -> bool { return Q.UniqueId == Guid; };
994     Записывает в Resolved значение Settings->GetQualitySettings().FindByPredicate(FindByGuid)
998   Если (!Resolved)
1004     Записывает в QualitySetting значение GetDefault<UMetaSoundSource>()->QualitySetting
1005     Записывает в QualitySettingGuid значение GetDefault<UMetaSoundSource>()->QualitySettingGuid
1006     Если (!Settings->GetQualitySettings().FindByPredicate(FindByName) && !Settings->GetQualitySettings().IsEmpty())
1009       Записывает в QualitySetting значение Settings->GetQualitySettings()[0].Name
1010       Записывает в QualitySettingGuid значение Settings->GetQualitySettings()[0].UniqueId
1015   Если (Resolved)
1017     Записывает в QualitySetting значение Resolved->Name
1018     Записывает в QualitySettingGuid значение Resolved->UniqueId
```

<a id="sym-680960"></a>

## UMetaSoundSource::ResolveQualitySettings::__anon141d3d990802

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 987 · function

```
bool UMetaSoundSource::ResolveQualitySettings::__anon141d3d990802(const FMetaSoundQualitySettings& Q)
```

Лямбда AST · строки 987–987

```
987 Захват лямбды — [&Name = QualitySetting]
987 Возвращает Q.Name == Name
```

<a id="sym-680961"></a>

## UMetaSoundSource::ResolveQualitySettings::__anon141d3d990902

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 993 · function

```
bool UMetaSoundSource::ResolveQualitySettings::__anon141d3d990902(const FMetaSoundQualitySettings& Q)
```

Лямбда AST · строки 993–993

```
993 Захват лямбды — [&Guid = QualitySettingGuid]
993 Возвращает Q.UniqueId == Guid
```

<a id="sym-680962"></a>

## UMetaSoundSource::InitParameters

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1023 · function

```
void UMetaSoundSource::InitParameters(TArray<FAudioParameter> & ParametersToInit,FName InFeatureName)
```

AST · строки 1023–1062

```
1025 Объявляет — using namespace Metasound::SourcePrivate;
1027 Операция — METASOUND_LLM_SCOPE
1028 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(UMetaSoundSource::InitParameters)
1031 Если (bIsBuilderActive)
1036   Объявляет — constexpr bool bCreateUObjectProxiesInRuntimeInputMap = false;
1037   Вызывает InitParametersInternal(CreateRuntimeInputMap(bCreateUObjectProxiesInRuntimeInputMap, UMetaSoundSettings::GetPageOrder()), ParametersToInit, InFeatureName)
1039 Иначе
1041   Объявляет — const bool bIsRuntimeInputDataValid = RuntimeInputData.bIsValid.load();
1042   Если (bIsRuntimeInputDataValid)
1044     Вызывает InitParametersInternal(RuntimeInputData.InputMap, ParametersToInit, InFeatureName)
1046   Иначе
1053     Вызывает UE_CLOGF(HasNotBeenLoggedForThisObject(*this, __LINE__), LogMetaSound, Warning, "Initializing parameters on uninitialized UMetaSoundSource %ls will result in slower performance. UMetaSoundSource::InitResources should finish executing on the game thread before attempting to call UMetaSoundSource::InitParameters(...)", *GetOwningAssetName())
1058     Объявляет — constexpr bool bCreateUObjectProxiesInRuntimeInputMap = false;
1059     Вызывает InitParametersInternal(CreateRuntimeInputMap(bCreateUObjectProxiesInRuntimeInputMap, UMetaSoundSettings::GetPageOrder()), ParametersToInit, InFeatureName)
```

<a id="sym-680963"></a>

## UMetaSoundSource::InitResources

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1064 · function

```
void UMetaSoundSource::InitResources()
```

AST · строки 1064–1098

```
1066 Объявляет — using namespace Metasound;
1067 Объявляет — using namespace Metasound::Engine;
1068 Объявляет — using namespace Metasound::Frontend;
1069 Объявляет — using namespace Metasound::SourcePrivate;
1071 Операция — METASOUND_LLM_SCOPE
1072 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(UMetaSoundSource::InitResources)
1073 Вызывает ensureMsgf(Metasound::CanEverExecuteGraph(), TEXT("UMetaSoundSource::InitResources can only be called in applications where MetaSounds can execute."))
1075 Если (IsInGameThread())
1077   Вызывает UpdateAndRegisterForExecution(GetInitRegistrationOptions())
1079 Иначе
1081   Объявляет — const bool bIsInGCSafeThread = IsInAudioThread() || IsInAsyncLoadingThread();
1082   Если (!bIsInGCSafeThread)
1084     Вызывает UE_LOGF(LogMetaSound, Warning, "Attempt to call UMetaSoundSource::InitResources() on %ls from thread which may not provide garbage collection safety of the UMetaSoundSource", *GetOwningAssetName())
1087   Вызывает ExecuteOnGameThread( UE_SOURCE_LOCATION, [MetaSoundSourcePtr=TWeakObjectPtr<UMetaSoundSource>(this)]() { if (UMetaSoundSource* Source = MetaSoundSourcePtr.Get()) { Source->InitResources(); } } )
```

<a id="sym-680964"></a>

## UMetaSoundSource::InitResources::__anon141d3d990a02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1090 · function

```
UMetaSoundSource::InitResources::__anon141d3d990a02()
```

Лямбда AST · строки 1090–1095

```
1089 Захват лямбды — [MetaSoundSourcePtr=TWeakObjectPtr<UMetaSoundSource>(this)]
1091 Если (UMetaSoundSource* Source = MetaSoundSourcePtr.Get())
1093   Вызывает Source->InitResources()
```

<a id="sym-680965"></a>

## UMetaSoundSource::CreateProxyData

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1100 · function

```
TSharedPtr<Audio::IProxyData> UMetaSoundSource::CreateProxyData(const Audio::FProxyDataInitParams & InitParams)
```

AST · строки 1100–1116

```
1102 Если (!IsRegistered())
1105   Вызывает InitResources()
1108 Если (IsRegistered())
1110   Возвращает FMetasoundAssetBase::CreateProxyData(InitParams)
1112 Иначе
1114   Возвращает nullptr
```

<a id="sym-680966"></a>

## UMetaSoundSource::UpdateAndRegisterForExecution

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1118 · function

```
void UMetaSoundSource::UpdateAndRegisterForExecution(const Metasound::Frontend::FMetaSoundAssetRegistrationOptions & InRegistrationOptions)
```

AST · строки 1118–1132

```
1120 Объявляет — using namespace Metasound;
1121 Объявляет — using namespace Metasound::Frontend;
1123 Вызывает check(IsInGameThread())
1125 Вызывает FMetasoundAssetBase::UpdateAndRegisterForExecution(InRegistrationOptions)
1126 Объявляет — const bool bIsRuntimeInputDataValid = RuntimeInputData.bIsValid.load();
1128 Если (!bIsRuntimeInputDataValid && Metasound::CanEverExecuteGraph())
1130   Вызывает CacheRuntimeInputData(InRegistrationOptions.PageOrder)
```

<a id="sym-680967"></a>

## UMetaSoundSource::IsPlayable

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1134 · function

```
bool UMetaSoundSource::IsPlayable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1134–1137

```
1136 Возвращает true
```

<a id="sym-680968"></a>

## UMetaSoundSource::GetAssetRegistryTags

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1139 · function

```
void UMetaSoundSource::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 1139–1143

```
1141 Вызывает Super::GetAssetRegistryTags(Context)
1142 Вызывает Metasound::Engine::FAssetHelper::GetAssetRegistryTags(this, Context)
```

<a id="sym-680969"></a>

## UMetaSoundSource::GetDuration

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1145 · function

```
float UMetaSoundSource::GetDuration() const
```

AST · строки 1145–1153

```
1152 Возвращает IsOneShot() ? INDEFINITELY_LOOPING_DURATION - 1.0f : INDEFINITELY_LOOPING_DURATION
```

<a id="sym-680970"></a>

## UMetaSoundSource::GetDocumentAccessPtr

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1155 · function

```
Metasound::Frontend::FDocumentAccessPtr UMetaSoundSource::GetDocumentAccessPtr(bool bReloadBuilder)
```

AST · строки 1155–1172

```
1157 Объявляет — using namespace Metasound::Frontend;
1161 Если (bReloadBuilder)
1163   Если (IDocumentBuilderRegistry* BuilderRegistry = IDocumentBuilderRegistry::Get())
1165     Вызывает BuilderRegistry->ReloadBuilder(RootMetasoundDocument.RootGraph.Metadata.GetClassName())
1171 Возвращает MakeAccessPtr<FDocumentAccessPtr>(RootMetasoundDocument.AccessPoint, RootMetasoundDocument)
```

<a id="sym-680971"></a>

## UMetaSoundSource::GetDocumentConstAccessPtr

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1174 · function

```
Metasound::Frontend::FConstDocumentAccessPtr UMetaSoundSource::GetDocumentConstAccessPtr() const
```

AST · строки 1174–1181

```
1176 Объявляет — using namespace Metasound::Frontend;
1180 Возвращает MakeAccessPtr<FConstDocumentAccessPtr>(RootMetasoundDocument.AccessPoint, RootMetasoundDocument)
```

<a id="sym-680972"></a>

## UMetaSoundSource::ImplementsParameterInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1183 · function

```
bool UMetaSoundSource::ImplementsParameterInterface(Audio::FParameterInterfacePtr InInterface) const
```

AST · строки 1183–1187

```
1185 Объявляет — const FMetasoundFrontendVersion Version { InInterface->GetName(), { InInterface->GetVersion().Major, InInterface->GetVersion().Minor } };
1186 Возвращает GetConstDocument().Interfaces.Contains(Version)
```

<a id="sym-680973"></a>

## UMetaSoundSource::ResolveSourceFormatAndNumChannels

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1189 · function

```
UMetaSoundSource::FResolvedSourceFormat UMetaSoundSource::ResolveSourceFormatAndNumChannels(const FSoundGeneratorInitParams & InParams,const TArray<FAudioParameter> & InDefaultParameters,Metasound::FMetasoundEnvironment & InOutEnvironment)
```

AST · строки 1189–1231

```
1191 Объявляет — using namespace Metasound::Frontend;
1193 Объявляет — FResolvedSourceFormat Result;
1194 Если (OutputFormat == EMetaSoundOutputAudioFormat::ChannelAgnostic)
1198   Если (ChannelAgnosticFormatChooser == EMetasoundChannelAgnosticSourceFormatChooser::Custom && !ChannelAgnosticCustomFormat.IsNone())
1200     Вложенное определение — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS
1207     Вложенное определение — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS
1214   Иначе
1214     Если (TSharedPtr<const Audio::FChannelTypeFamily> SP = CalculateAutoSourceFormat(InDefaultParameters); SP.IsValid())
1216       Записывает в Result.SourceFormatName значение SP->GetName()
1217       Вызывает InOutEnvironment.SetValue<FName>(SourceInterface::Environment::SourceFormatName, Result.SourceFormatName)
1218       Записывает в Result.NumChannels значение ClampToMixerChannelCount(SP->NumChannels())
1220     Иначе
1222       Вызывает UE_LOGF(LogMetaSound, Error, "Failed to determine concrete format for ChannelAgnotistic output on source \"%ls\"", *GetName())
1225 Иначе
1227   Записывает в Result.NumChannels значение GetOutputAudioChannelOrder().Num()
1230 Возвращает Result
```

<a id="sym-680974"></a>

## UMetaSoundSource::CreateSoundGenerator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1233 · function

```
ISoundGeneratorPtr UMetaSoundSource::CreateSoundGenerator(const FSoundGeneratorInitParams & InParams,TArray<FAudioParameter> && InDefaultParameters)
```

AST · строки 1233–1370

```
1235 Объявляет — using namespace Metasound;
1236 Объявляет — using namespace Metasound::Frontend;
1237 Объявляет — using namespace Metasound::Engine;
1238 Объявляет — using namespace Metasound::SourcePrivate;
1240 Операция — METASOUND_LLM_SCOPE
1241 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(UMetaSoundSource::CreateSoundGenerator)
1243 Объявляет — FOperatorSettings InSettings = GetOperatorSettings(static_cast<FSampleRate>(InParams.SampleRate));
1245 Записывает в SampleRate значение InSettings.GetSampleRate()
1247 Объявляет — FMetasoundEnvironment Environment = CreateEnvironment(InParams);
1248 Объявляет — const UMetaSoundSource::FResolvedSourceFormat ResolvedFormat = ResolveSourceFormatAndNumChannels(InParams, InDefaultParameters, Environment);
1249 Если (ResolvedFormat.NumChannels == INDEX_NONE)
1253   Возвращает nullptr
1255 Записывает в NumChannels значение ResolvedFormat.NumChannels
1257 Объявляет — FParameterRouter& Router = UMetaSoundSource::GetParameterRouter();
1258 Объявляет — TSharedPtr<TSpscQueue<FMetaSoundParameterTransmitter::FParameter>> DataChannel = Router.FindOrCreateDataChannelForReader(InParams.AudioDeviceID, InParams.InstanceID);
1260 Если (InParams.StartTime > 0.0f)
1262   Если (IsInterfaceDeclared(SourceStartTimeInterface::GetVersion()))
1264     Вызывает InDefaultParameters.Add({ SourceStartTimeInterface::Inputs::StartTime, InParams.StartTime })
1266   Иначе
1266     Если (!bHasWarnedAboutStartTime)
1268       Объявляет — const FString AssetName = GetName();
1269       Вызывает UE_LOGF(LogMetaSound, Warning, "A non-zero StartTime (%.2f) was used in asset '%ls' that doesn't implement the Start Time interface. StartTime will be ignored.", InParams.StartTime, *AssetName)
1270       Записывает в bHasWarnedAboutStartTime значение true
1274 Объявляет — FOperatorBuilderSettings BuilderSettings = FOperatorBuilderSettings::GetDefaultSettings();
1276 Записывает в BuilderSettings.bPopulateInternalDataReferences значение InParams.bIsPreviewSound
1278 Объявляет — constexpr bool bBuildSynchronous = false;
1280 Объявляет — const bool bIsDynamic = DynamicTransactor.IsValid();
1281 Объявляет — TSharedPtr<FMetasoundGenerator> Generator;
1283 Если (bIsDynamic)
1298   Записывает в BuilderSettings.bEnableOperatorRebind значение true
1300   Объявляет — TSharedRef<FGraphRenderCost> GraphRenderCost = FGraphRenderCost::MakeGraphRenderCost();
1301   Объявляет — FMetasoundDynamicGraphGeneratorInitParams InitParams { FGeneratorInitParams { .OperatorSettings = InSettings, .BuilderSettings = MoveTemp(BuilderSettings), .Graph = MakeShared<FGraph>(DynamicTransactor->GetGraph()), // Make a copy of the graph. .Environment = Environment, .AudioOutputNames = GetOutputAudioChannelOrder(), .DefaultParameters = MoveTemp(InDefaultParameters), .bBuildSynchronous = bBuildSynchronous, .DataChannel = DataChannel, .GraphRenderCost = GraphRenderCost, .ClassName = GetClass()->GetFName(), .AssetPath = GetAssetPathChecked(), .SourceFormatName = ResolvedFormat.SourceFormatName }, DynamicTransactor->CreateTransformQueue(InSettings, Environment, GraphRenderCost) // Create transaction queue };
1320   Объявляет — TSharedPtr<FMetasoundDynamicGraphGenerator> DynamicGenerator = MakeShared<FMetasoundDynamicGraphGenerator>(InSettings);
1321   Вызывает DynamicGenerator->Init(MoveTemp(InitParams))
1323   Записывает в Generator значение MoveTemp(DynamicGenerator)
1325 Иначе
1339   Объявляет — FAudioParameterCollector AudioParameterCollector(InDefaultParameters);
1340   Объявляет — TSharedPtr<const IGraph> MetasoundGraph = FindFirstNoninflatableGraph(AudioParameterCollector, Environment);
1342   Если (MetasoundGraph.IsValid())
1345     Объявляет — FGeneratorInitParams InitParams { .OperatorSettings = InSettings, .BuilderSettings = MoveTemp(BuilderSettings), .Graph = MetasoundGraph, .Environment = Environment, .AudioOutputNames = GetOutputAudioChannelOrder(), .DefaultParameters = MoveTemp(InDefaultParameters), .bBuildSynchronous = bBuildSynchronous, .DataChannel = DataChannel, .ClassName = GetClass()->GetFName(), .SourceFormatName = ResolvedFormat.SourceFormatName };
1358     Записывает в InitParams.AssetPath значение GetAssetPathChecked()
1359     Записывает в Generator значение MakeShared<FMetasoundConstGraphGenerator>(MoveTemp(InitParams))
1363 Если (Generator.IsValid())
1365   Объявляет — FGeneratorInstanceInfo Info = FGeneratorInstanceInfo(InParams.AudioComponentId, InParams.InstanceID, Generator);
1366   Вызывает TrackGenerator(MoveTemp(Info))
1369 Возвращает ISoundGeneratorPtr(Generator)
```

<a id="sym-680975"></a>

## UMetaSoundSource::OnEndGenerate

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1372 · function

```
void UMetaSoundSource::OnEndGenerate(ISoundGeneratorPtr Generator)
```

AST · строки 1372–1376

```
1374 Объявляет — using namespace Metasound;
1375 Вызывает ForgetGenerator(Generator)
```

<a id="sym-680976"></a>

## UMetaSoundSource::GatherVerseParameters

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1378 · function

```
TArray<UMetaSoundSource::FRuntimeInput> UMetaSoundSource::GatherVerseParameters() const
```

AST · строки 1378–1395

```
1380 Объявляет — using namespace Metasound;
1381 Объявляет — using namespace Metasound::Frontend;
1382 Объявляет — using namespace Metasound::Engine;
1384 Объявляет — constexpr bool bCreateUObjectProxies = false;
1385 Объявляет — TSortedVertexNameMap<FRuntimeInput> InputMap = CreateRuntimeInputMap(bCreateUObjectProxies, UMetaSoundSettings::GetPageOrder());
1387 Объявляет — TArray<FRuntimeInput> OutParameters;
1388 Вызывает OutParameters.Reserve(InputMap.Num())
1389 Перебор — for(const TPair<FVertexName, FRuntimeInput>& Pair : InputMap)
1391   Вызывает OutParameters.Add(Pair.Value)
1394 Возвращает OutParameters
```

<a id="sym-680977"></a>

## UMetaSoundSource::GetAllDefaultParameters

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1397 · function

```
bool UMetaSoundSource::GetAllDefaultParameters(TArray<FAudioParameter> & OutParameters) const
```

AST · строки 1397–1433

```
1399 Объявляет — using namespace Metasound;
1400 Объявляет — using namespace Metasound::Frontend;
1401 Объявляет — using namespace Metasound::Engine;
1403 Если (Metasound::CanEverExecuteGraph())
1407   Если (!RuntimeInputData.bIsValid.load())
1409     Вызывает UE_CLOGF(SourcePrivate::HasNotBeenLoggedForThisObject(*this, __LINE__), LogMetaSound, Warning, "Default parameters will be ommitted. Accessing invalid runtime data on MetaSound %ls. Ensure that UMetaSoundSource::InitResources() is executed on the game thread before calling UMetaSoundSource::GetAllDefaultParameters(...)", *GetOwningAssetName())
1410     Возвращает false
1413   Перебор — for(const TPair<FVertexName, FRuntimeInput>& Pair : RuntimeInputData.InputMap)
1415     Вызывает OutParameters.Add(Pair.Value.DefaultParameter)
1417   Возвращает true
1419 Иначе
1423   Объявляет — constexpr bool bCreateUObjectProxies = false;
1424   Объявляет — TSortedVertexNameMap<FRuntimeInput> InputMap = CreateRuntimeInputMap(bCreateUObjectProxies, UMetaSoundSettings::GetPageOrder());
1426   Перебор — for(const TPair<FVertexName, FRuntimeInput>& Pair : InputMap)
1428     Вызывает OutParameters.Add(Pair.Value.DefaultParameter)
1431   Возвращает true
```

<a id="sym-680978"></a>

## UMetaSoundSource::InitParametersInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1435 · function

```
void UMetaSoundSource::InitParametersInternal(const Metasound::TSortedVertexNameMap<FRuntimeInput> & InInputMap,TArray<FAudioParameter> & ParametersToInit,FName InFeatureName) const
```

AST · строки 1435–1568

```
1437 Объявляет — using namespace Metasound;
1438 Объявляет — using namespace Metasound::Frontend;
1440 Операция — METASOUND_LLM_SCOPE
1441 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(UMetaSoundSource::InitParametersInternal)
1443 Вызывает checkf(IsInGameThread() || IsInAudioThread(), TEXT("Parameter initialization must happen on the GameThread or AudioThread to allow for safe creation of UObject proxies"))
1445 Объявляет — IDataTypeRegistry& DataTypeRegistry = IDataTypeRegistry::Get();
1448 Объявляет — auto Sanitize = [](FAudioParameter& Parameter) { switch (Parameter.ParamType) { case EAudioParameterType::Trigger: { Parameter = FAudioParameter(Parameter.ParamName, EAudioParameterType::Trigger); } break; case EAudioParameterType::Boolean: { Parameter = FAudioParameter(Parameter.ParamName, Parameter.BoolParam); } break; case EAudioParameterType::BooleanArray: { TArray<bool> TempArray = Parameter.ArrayBoolParam; Parameter = FAudioParameter(Parameter.ParamName, MoveTemp(TempArray)); } break; case EAudioParameterType::Float: { Parameter = FAudioParameter(Parameter.ParamName, Parameter.FloatParam); } break; case EAudioParameterType::FloatArray: { TArray<float> TempArray = Parameter.ArrayFloatParam; Parameter = FAudioParameter(Parameter.ParamName, MoveTemp(TempArray)); } break; case EAudioParameterType::Integer: { Parameter = FAudioParameter(Parameter.ParamName, Parameter.IntParam); } break; case EAudioParameterType::IntegerArray: { TArray<int32> TempArray = Parameter.ArrayIntParam; Parameter = FAudioParameter(Parameter.ParamName, MoveTemp(TempArray)); } break; case EAudioParameterType::Object: { Parameter = FAudioParameter(Parameter.ParamName, Parameter.ObjectParam); } break; case EAudioParameterType::ObjectArray: { TArray<UObject*> TempArray = Parameter.ArrayObjectParam; Parameter = FAudioParameter(Parameter.ParamName, MoveTemp(TempArray)); } break; case EAudioParameterType::String: { Parameter = FAudioParameter(Parameter.ParamName, Parameter.StringParam); } break; case EAudioParameterType::StringArray: { TArray<FString> TempArray = Parameter.ArrayStringParam; Parameter = FAudioParameter(Parameter.ParamName, MoveTemp(TempArray)); } break; case EAudioParameterType::None: default: break; } };
1530 Цикл — for (int32 i = ParametersToInit.Num() - 1; i >= 0; --i)
1532   Объявляет — bool bIsParameterValid = false;
1534   Объявляет — FAudioParameter& Parameter = ParametersToInit[i];
1535   Если (const FRuntimeInput* Input = InInputMap.Find(Parameter.ParamName))
1537     Если (IsParameterValidInternal(Parameter, Input->TypeName, DataTypeRegistry))
1539       Записывает в bIsParameterValid значение true
1546       Если (Parameter.ObjectProxies.IsEmpty())
1548         Вызывает Sanitize(Parameter)
1549         Объявляет — constexpr bool bClearUObjectPointers = true;
1550         Вызывает SourcePrivate::CreateUObjectProxies(DataTypeRegistry, Input->TypeName, bClearUObjectPointers, Parameter)
1555   Если (!bIsParameterValid)
1557     Вызывает ParametersToInit.RemoveAtSwap(i, EAllowShrinking::No)
1559     Ветка препроцессора — #if !NO_LOGGING
1560       Если (::Metasound::MetaSoundParameterEnableWarningOnIgnoredParameterCVar)
1562         Объявляет — const FString AssetName = GetName();
1563         Вызывает UE_LOGF(LogMetaSound, Warning, "Failed to set parameter '%ls' in asset '%ls': No name specified, no transmittable input found, or type mismatch.", *Parameter.ParamName.ToString(), *AssetName)
```

<a id="sym-680979"></a>

## UMetaSoundSource::InitParametersInternal::__anon141d3d990b02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1449 · function

```
UMetaSoundSource::InitParametersInternal::__anon141d3d990b02(FAudioParameter& Parameter)
```

Лямбда AST · строки 1449–1528

```
1448 Захват лямбды — []
1450 Выбор ветви — switch (Parameter.ParamType)
1452   Ветка EAudioParameterType::Trigger
1454     Записывает в Parameter значение FAudioParameter(Parameter.ParamName, EAudioParameterType::Trigger)
1456     Выходит из ближайшего цикла или switch — break;
1458   Ветка EAudioParameterType::Boolean
1460     Записывает в Parameter значение FAudioParameter(Parameter.ParamName, Parameter.BoolParam)
1462     Выходит из ближайшего цикла или switch — break;
1464   Ветка EAudioParameterType::BooleanArray
1466     Объявляет — TArray<bool> TempArray = Parameter.ArrayBoolParam;
1467     Записывает в Parameter значение FAudioParameter(Parameter.ParamName, MoveTemp(TempArray))
1469     Выходит из ближайшего цикла или switch — break;
1471   Ветка EAudioParameterType::Float
1473     Записывает в Parameter значение FAudioParameter(Parameter.ParamName, Parameter.FloatParam)
1475     Выходит из ближайшего цикла или switch — break;
1477   Ветка EAudioParameterType::FloatArray
1479     Объявляет — TArray<float> TempArray = Parameter.ArrayFloatParam;
1480     Записывает в Parameter значение FAudioParameter(Parameter.ParamName, MoveTemp(TempArray))
1482     Выходит из ближайшего цикла или switch — break;
1484   Ветка EAudioParameterType::Integer
1486     Записывает в Parameter значение FAudioParameter(Parameter.ParamName, Parameter.IntParam)
1488     Выходит из ближайшего цикла или switch — break;
1490   Ветка EAudioParameterType::IntegerArray
1492     Объявляет — TArray<int32> TempArray = Parameter.ArrayIntParam;
1493     Записывает в Parameter значение FAudioParameter(Parameter.ParamName, MoveTemp(TempArray))
1495     Выходит из ближайшего цикла или switch — break;
1497   Ветка EAudioParameterType::Object
1499     Записывает в Parameter значение FAudioParameter(Parameter.ParamName, Parameter.ObjectParam)
1501     Выходит из ближайшего цикла или switch — break;
1503   Ветка EAudioParameterType::ObjectArray
1505     Объявляет — TArray<UObject*> TempArray = Parameter.ArrayObjectParam;
1506     Записывает в Parameter значение FAudioParameter(Parameter.ParamName, MoveTemp(TempArray))
1508     Выходит из ближайшего цикла или switch — break;
1511   Ветка EAudioParameterType::String
1513     Записывает в Parameter значение FAudioParameter(Parameter.ParamName, Parameter.StringParam)
1515     Выходит из ближайшего цикла или switch — break;
1517   Ветка EAudioParameterType::StringArray
1519     Объявляет — TArray<FString> TempArray = Parameter.ArrayStringParam;
1520     Записывает в Parameter значение FAudioParameter(Parameter.ParamName, MoveTemp(TempArray))
1522     Выходит из ближайшего цикла или switch — break;
1524   Ветка EAudioParameterType::None
1525   Ветка default
1526     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-680980"></a>

## UMetaSoundSource::IsParameterValid

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1570 · function

```
bool UMetaSoundSource::IsParameterValid(const FAudioParameter & InParameter) const
```

AST · строки 1570–1586

```
1572 Объявляет — const TArray<FMetasoundFrontendClassInput>& Inputs = GetConstDocument().RootGraph.GetDefaultInterface().Inputs;
1573 Объявляет — const FMetasoundFrontendVertex* Vertex = Algo::FindByPredicate(Inputs, [&InParameter] (const FMetasoundFrontendClassInput& Input) { return Input.Name == InParameter.ParamName; });
1578 Если (Vertex)
1580   Возвращает IsParameterValidInternal(InParameter, Vertex->TypeName, Metasound::Frontend::IDataTypeRegistry::Get())
1582 Иначе
1584   Возвращает false
```

<a id="sym-680981"></a>

## UMetaSoundSource::IsParameterValid::__anon141d3d990c02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1574 · function

```
UMetaSoundSource::IsParameterValid::__anon141d3d990c02(const FMetasoundFrontendClassInput& Input)
```

Лямбда AST · строки 1574–1576

```
1573 Захват лямбды — [&InParameter]
1575 Возвращает Input.Name == InParameter.ParamName
```

<a id="sym-680982"></a>

## UMetaSoundSource::IsParameterValidInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1588 · function

```
bool UMetaSoundSource::IsParameterValidInternal(const FAudioParameter & InParameter,const FName & InTypeName,Metasound::Frontend::IDataTypeRegistry & InDataTypeRegistry) const
```

AST · строки 1588–1696

```
1590 Объявляет — using namespace Metasound;
1591 Объявляет — using namespace Metasound::Frontend;
1593 Если (InParameter.ParamName.IsNone())
1596   Возвращает false
1599 Если (!InParameter.TypeName.IsNone() && InParameter.TypeName != InTypeName)
1602   Возвращает false
1606 Если (InParameter.ParamType == EAudioParameterType::Object)
1608   Возвращает InDataTypeRegistry.IsValidUObjectForDataType(InTypeName, InParameter.ObjectParam)
1610 Иначе
1610   Если (InParameter.ParamType == EAudioParameterType::ObjectArray)
1612     Объявляет — bool bIsValid = true;
1614     Объявляет — const FName ElementTypeName = CreateElementTypeNameFromArrayTypeName(InTypeName);
1615     Перебор — for (const UObject* Object : InParameter.ArrayObjectParam)
1617       Записывает в bIsValid значение InDataTypeRegistry.IsValidUObjectForDataType(ElementTypeName, Object)
1618       Если (!bIsValid)
1620         Выходит из ближайшего цикла или switch — break;
1623     Возвращает bIsValid
1626 Объявляет — const IDataTypeRegistryEntry* RegistryEntry = InDataTypeRegistry.FindDataTypeRegistryEntry(InTypeName);
1627 Если (!RegistryEntry)
1630   Возвращает false
1633 Выбор ветви — switch (InParameter.ParamType)
1635   Ветка EAudioParameterType::Trigger
1636   Ветка EAudioParameterType::Boolean
1638     Возвращает RegistryEntry->GetDataTypeInfo().bIsBoolParsable
1641   Ветка EAudioParameterType::BooleanArray
1643     Возвращает RegistryEntry->GetDataTypeInfo().bIsBoolArrayParsable
1646   Ветка EAudioParameterType::Float
1648     Возвращает RegistryEntry->GetDataTypeInfo().bIsFloatParsable
1651   Ветка EAudioParameterType::FloatArray
1653     Возвращает RegistryEntry->GetDataTypeInfo().bIsFloatArrayParsable
1656   Ветка EAudioParameterType::Integer
1658     Возвращает RegistryEntry->GetDataTypeInfo().bIsIntParsable
1661   Ветка EAudioParameterType::IntegerArray
1663     Возвращает RegistryEntry->GetDataTypeInfo().bIsIntArrayParsable
1666   Ветка EAudioParameterType::String
1668     Возвращает RegistryEntry->GetDataTypeInfo().bIsStringParsable
1671   Ветка EAudioParameterType::StringArray
1673     Возвращает RegistryEntry->GetDataTypeInfo().bIsStringArrayParsable
1676   Ветка EAudioParameterType::NoneArray
1678     Возвращает RegistryEntry->GetDataTypeInfo().bIsDefaultArrayParsable
1681   Ветка EAudioParameterType::None
1683     Возвращает RegistryEntry->GetDataTypeInfo().bIsDefaultParsable
1686   Ветка default
1689     Операция — static_assert(static_cast<uint8>(EAudioParameterType::COUNT) == 13, "Possible unhandled EAudioParameterType");
1690     Вызывает checkNoEntry()
1692     Возвращает false
```

<a id="sym-680983"></a>

## UMetaSoundSource::IsLooping

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1698 · function

```
bool UMetaSoundSource::IsLooping() const
```

AST · строки 1698–1701

```
1700 Возвращает !IsOneShot()
```

<a id="sym-680984"></a>

## UMetaSoundSource::IsOneShot

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1703 · function

```
bool UMetaSoundSource::IsOneShot() const
```

AST · строки 1703–1709

```
1705 Объявляет — using namespace Metasound::Frontend;
1708 Возвращает IsInterfaceDeclared(SourceOneShotInterface::GetVersion())
```

<a id="sym-680985"></a>

## UMetaSoundSource::CreateParameterTransmitter

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1711 · function

```
TSharedPtr<Audio::IParameterTransmitter> UMetaSoundSource::CreateParameterTransmitter(Audio::FParameterTransmitterInitParams && InParams) const
```

AST · строки 1711–1768

```
1713 Объявляет — using namespace Metasound;
1714 Объявляет — using namespace Metasound::SourcePrivate;
1716 Операция — METASOUND_LLM_SCOPE
1718 Объявляет — auto CreateParameterTransmitterInternal = [this](const TSortedVertexNameMap<FRuntimeInput>& InInputMap, Audio::FParameterTransmitterInitParams& InParams) { // Build list of parameters that can be set at runtime. TArray<FName> ValidParameters; for (const TPair<FVertexName, FRuntimeInput>& Pair : InInputMap) { if (Pair.Value.bIsTransmittable && (Pair.Value.AccessType == EMetasoundFrontendVertexAccessType::Reference)) { ValidParameters.Add(Pair.Value.Name); } } FParameterRouter& Router = UMetaSoundSource::GetParameterRouter(); TSharedPtr<TSpscQueue<FMetaSoundParameterTransmitter::FParameter>> DataChannel = Router.FindOrCreateDataChannelForWriter(InParams.AudioDeviceID, InParams.InstanceID); Metasound::FMetaSoundParameterTransmitter::FInitParams InitParams ( GetOperatorSettings(InParams.SampleRate), InParams.InstanceID, MoveTemp(InParams.DefaultParams), MoveTemp(ValidParameters), DataChannel ); InitParams.DebugMetaSoundName = this->GetFName(); return MakeShared<Metasound::FMetaSoundParameterTransmitter>(MoveTemp(InitParams)); };
1747 Объявляет — const bool bIsRuntimeInputDataValid = RuntimeInputData.bIsValid.load();
1748 Объявляет — const bool bCreateInputMapOnTheFly = bIsBuilderActive || !bIsRuntimeInputDataValid;
1750 Если (bCreateInputMapOnTheFly)
1752   Если (!bIsBuilderActive)
1755     Вызывает UE_LOGF(LogMetaSound, Warning, "Creating a Parameter Transmiiter on uninitialized UMetaSoundSource %ls will result in slower performance. UMetaSoundSource::InitResources should finish executing on the game thread before attempting to call UMetaSoundSource::CreateParameterTransmitter(...)", *GetOwningAssetName())
1761   Объявляет — constexpr bool bCreateUObjectProxiesInRuntimeInputMap = false;
1762   Возвращает CreateParameterTransmitterInternal(CreateRuntimeInputMap(bCreateUObjectProxiesInRuntimeInputMap, UMetaSoundSettings::GetPageOrder()), InParams)
1764 Иначе
1766   Возвращает CreateParameterTransmitterInternal(RuntimeInputData.InputMap, InParams)
```

<a id="sym-680986"></a>

## UMetaSoundSource::CreateParameterTransmitter::__anon141d3d990d02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1719 · function

```
UMetaSoundSource::CreateParameterTransmitter::__anon141d3d990d02(const TSortedVertexNameMap<FRuntimeInput>& InInputMap, Audio::FParameterTransmitterInitParams& InParams)
```

Лямбда AST · строки 1719–1745

```
1718 Захват лямбды — [this]
1721 Объявляет — TArray<FName> ValidParameters;
1722 Перебор — for (const TPair<FVertexName, FRuntimeInput>& Pair : InInputMap)
1724   Если (Pair.Value.bIsTransmittable && (Pair.Value.AccessType == EMetasoundFrontendVertexAccessType::Reference))
1726     Вызывает ValidParameters.Add(Pair.Value.Name)
1730 Объявляет — FParameterRouter& Router = UMetaSoundSource::GetParameterRouter();
1731 Объявляет — TSharedPtr<TSpscQueue<FMetaSoundParameterTransmitter::FParameter>> DataChannel = Router.FindOrCreateDataChannelForWriter(InParams.AudioDeviceID, InParams.InstanceID);
1733 Объявляет — Metasound::FMetaSoundParameterTransmitter::FInitParams InitParams ( GetOperatorSettings(InParams.SampleRate), InParams.InstanceID, MoveTemp(InParams.DefaultParams), MoveTemp(ValidParameters), DataChannel );
1742 Записывает в InitParams.DebugMetaSoundName значение this->GetFName()
1744 Возвращает MakeShared<Metasound::FMetaSoundParameterTransmitter>(MoveTemp(InitParams))
```

<a id="sym-680987"></a>

## UMetaSoundSource::GetOperatorSettings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1770 · function

```
Metasound::FOperatorSettings UMetaSoundSource::GetOperatorSettings(Metasound::FSampleRate InDeviceSampleRate) const
```

AST · строки 1770–1811

```
1772 Объявляет — using namespace Metasound;
1773 Объявляет — using namespace Metasound::SourcePrivate;
1776 Объявляет — FCookedQualitySettings Settings;
1777 Записывает в Settings.BlockRate значение DefaultBlockRateConstant
1778 Записывает в Settings.SampleRate значение InDeviceSampleRate > 0 ? InDeviceSampleRate : DefaultSampleRateConstant
1782 Объявляет — const bool bFoundQualitySettings = GetQualitySettings(FPlatformProperties::IniPlatformName(), Settings);
1783 Вызывает UE_CLOGF(!bFoundQualitySettings && IsAsset(), LogMetaSound, Error, "Could not retrieve quality settings for asset %ls", *GetOwningAssetName())
1786 Объявляет — using namespace Metasound::Frontend;
1787 Объявляет — const float BlockRateCVar = GetBlockRateOverride();
1788 Объявляет — const int32 SampleRateCvar = GetSampleRateOverride();
1790 Если (SampleRateCvar > 0)
1792   Записывает в Settings.SampleRate значение SampleRateCvar
1794 Если (BlockRateCVar > 0)
1796   Записывает в Settings.BlockRate значение BlockRateCVar
1800 Объявляет — const TRange<float> BlockRange = GetBlockRateClampRange();
1801 Объявляет — const TRange<int32> RateRange = GetSampleRateClampRange();
1802 Записывает в Settings.BlockRate значение FMath::Clamp(Settings.BlockRate.GetValue(), BlockRange.GetLowerBoundValue(), BlockRange.GetUpperBoundValue())
1803 Записывает в Settings.SampleRate значение FMath::Clamp(Settings.SampleRate.GetValue(), RateRange.GetLowerBoundValue(), RateRange.GetUpperBoundValue())
1805 Вызывает UE_LOGF(LogMetaSound, Verbose, "Metasound [%ls] GetOperatorSettings: SampleRate: %d, BlockRate: %3.3f", *GetName(), Settings.SampleRate.GetValue(), Settings.BlockRate.GetValue())
1808 Возвращает Metasound::FOperatorSettings( /* SampleRate */ Settings.SampleRate.GetValue(), /* BlockRate */ Settings.BlockRate.GetValue())
```

<a id="sym-680988"></a>

## UMetaSoundSource::CreateEnvironment

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1813 · function

```
Metasound::FMetasoundEnvironment UMetaSoundSource::CreateEnvironment() const
```

AST · строки 1813–1822

```
1815 Объявляет — using namespace Metasound;
1816 Объявляет — using namespace Metasound::Frontend;
1818 Объявляет — FMetasoundEnvironment Environment;
1819 Вызывает Environment.SetValue<uint32>(SourceInterface::Environment::SoundUniqueID, GetUniqueID())
1821 Возвращает Environment
```

<a id="sym-680989"></a>

## UMetaSoundSource::CreateEnvironment

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1824 · function

```
Metasound::FMetasoundEnvironment UMetaSoundSource::CreateEnvironment(const FSoundGeneratorInitParams & InParams) const
```

AST · строки 1824–1843

```
1826 Объявляет — using namespace Metasound;
1827 Объявляет — using namespace Metasound::Engine;
1828 Объявляет — using namespace Metasound::Frontend;
1830 Объявляет — FMetasoundEnvironment Environment = CreateEnvironment();
1831 Вызывает Environment.SetValue<bool>(SourceInterface::Environment::IsPreview, InParams.bIsPreviewSound)
1832 Вызывает Environment.SetValue<uint64>(CoreInterface::Environment::InstanceID, InParams.InstanceID)
1833 Вызывает Environment.SetValue<uint64>(SourceInterface::Environment::TransmitterID, InParams.InstanceID)
1834 Вызывает Environment.SetValue<Audio::FDeviceId>(SourceInterface::Environment::DeviceID, InParams.AudioDeviceID)
1835 Вызывает Environment.SetValue<int32>(SourceInterface::Environment::AudioMixerNumOutputFrames, InParams.AudioMixerNumOutputFrames)
1836 Вызывает Environment.SetValue<float>(SourceInterface::Environment::AudioMixerSampleRate, InParams.SampleRate)
1838 Ветка препроцессора — #if WITH_METASOUND_DEBUG_ENVIRONMENT
1839   Вызывает Environment.SetValue<FString>(SourceInterface::Environment::GraphName, GetFullName())
1842 Возвращает Environment
```

<a id="sym-680990"></a>

## UMetaSoundSource::CreateEnvironment

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1845 · function

```
Metasound::FMetasoundEnvironment UMetaSoundSource::CreateEnvironment(const Audio::FParameterTransmitterInitParams & InParams) const
```

AST · строки 1845–1855

```
1847 Объявляет — using namespace Metasound;
1848 Объявляет — using namespace Metasound::Engine;
1849 Объявляет — using namespace Metasound::Frontend;
1851 Объявляет — FMetasoundEnvironment Environment = CreateEnvironment();
1852 Вызывает Environment.SetValue<uint64>(CoreInterface::Environment::InstanceID, InParams.InstanceID)
1854 Возвращает Environment
```

<a id="sym-680991"></a>

## UMetaSoundSource::GetOutputAudioChannelOrder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1857 · function

```
const TArray<Metasound::FVertexName> & UMetaSoundSource::GetOutputAudioChannelOrder() const
```

Границы Ctags · строки 1857–1873

```
1859 Объявляет — using namespace Metasound::Engine;
1860 Объявляет — using namespace Metasound::Frontend;
1862 Если (const FOutputAudioFormatInfo* FormatInfo = GetOutputAudioFormatInfo().Find(OutputFormat))
1864   Возвращает FormatInfo->OutputVertexChannelOrder
1866 Иначе
1869   Вызывает checkNoEntry()
1870   Объявляет — static const TArray<Metasound::FVertexName> Empty;
1871   Возвращает Empty
```

<a id="sym-680992"></a>

## UMetaSoundSource::TrackGenerator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1875 · function

```
void UMetaSoundSource::TrackGenerator(Metasound::FGeneratorInstanceInfo && GeneratorInfo)
```

AST с фрагментами · строки 1875–1883

```
1877 Объявляет — FScopeLock GeneratorMapLock(&GeneratorMapCriticalSection);
1878 Вызывает Generators.Add(MoveTemp(GeneratorInfo))
1879 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OnGeneratorInstanceCreated.Broadcast(Generators.Last().AudioComponentID, Generators.Last().Generator.Pin());
1881 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS OnGeneratorInstanceInfoCreated.Broadcast(Generators.Last());
```

<a id="sym-680993"></a>

## UMetaSoundSource::ForgetGenerator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1885 · function

```
void UMetaSoundSource::ForgetGenerator(ISoundGeneratorPtr Generator)
```

AST с фрагментами · строки 1885–1902

```
1887 Объявляет — using namespace Metasound;
1888 Объявляет — FMetasoundGenerator* AsMetasoundGenerator = static_cast<FMetasoundGenerator*>(Generator.Get());
1889 Объявляет — FScopeLock GeneratorMapLock(&GeneratorMapCriticalSection);
1890 Объявляет — const uint32 Index = Generators.IndexOfByPredicate([AsMetasoundGenerator](const FGeneratorInstanceInfo& GeneratorInfo) { return GeneratorInfo.Generator.HasSameObject(AsMetasoundGenerator); });
1894 Если (Index != INDEX_NONE)
1896   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OnGeneratorInstanceDestroyed.Broadcast(Generators[Index].AudioComponentID, Generators[Index].Generator.Pin());
1898   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS OnGeneratorInstanceInfoDestroyed.Broadcast(Generators[Index]);
1900   Вызывает Generators.RemoveAtSwap(Index)
```

<a id="sym-680994"></a>

## UMetaSoundSource::ForgetGenerator::__anon141d3d990e02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1891 · function

```
UMetaSoundSource::ForgetGenerator::__anon141d3d990e02(const FGeneratorInstanceInfo& GeneratorInfo)
```

Лямбда AST · строки 1891–1893

```
1890 Захват лямбды — [AsMetasoundGenerator]
1892 Возвращает GeneratorInfo.Generator.HasSameObject(AsMetasoundGenerator)
```

<a id="sym-680995"></a>

## UMetaSoundSource::GetGeneratorForAudioComponent

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1904 · function

```
TWeakPtr<Metasound::FMetasoundGenerator> UMetaSoundSource::GetGeneratorForAudioComponent(uint64 ComponentId) const
```

AST с фрагментами · строки 1904–1918

```
1906 Объявляет — using namespace Metasound;
1907 Вызывает check(ComponentId != INDEX_NONE)
1908 Объявляет — FScopeLock GeneratorMapLock(&GeneratorMapCriticalSection);
1909 Объявляет — const FGeneratorInstanceInfo* GeneratorInfo = Generators.FindByPredicate([ComponentId](const FGeneratorInstanceInfo& Info) { return Info.AudioComponentID == ComponentId; });
1913 Если (GeneratorInfo != nullptr)
1915   Возвращает GeneratorInfo->Generator
1917 Возвращает TWeakPtr<FMetasoundGenerator>(nullptr)
```

<a id="sym-680996"></a>

## UMetaSoundSource::GetGeneratorForAudioComponent::__anon141d3d990f02

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1910 · function

```
UMetaSoundSource::GetGeneratorForAudioComponent::__anon141d3d990f02(const FGeneratorInstanceInfo& Info)
```

Лямбда AST · строки 1910–1912

```
1909 Захват лямбды — [ComponentId]
1911 Возвращает Info.AudioComponentID == ComponentId
```

<a id="sym-680997"></a>

## UMetaSoundSource::GetGeneratorForInstanceID

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1920 · function

```
TWeakPtr<Metasound::FMetasoundGenerator> UMetaSoundSource::GetGeneratorForInstanceID(uint64 InstanceId) const
```

AST · строки 1920–1933

```
1922 Объявляет — using namespace Metasound;
1923 Объявляет — FScopeLock GeneratorMapLock(&GeneratorMapCriticalSection);
1924 Объявляет — const FGeneratorInstanceInfo* GeneratorInfo = Generators.FindByPredicate([InstanceId](const FGeneratorInstanceInfo& Info) { return Info.InstanceID == InstanceId; });
1928 Если (GeneratorInfo != nullptr)
1930   Возвращает GeneratorInfo->Generator
1932 Возвращает TWeakPtr<FMetasoundGenerator>(nullptr)
```

<a id="sym-680998"></a>

## UMetaSoundSource::GetGeneratorForInstanceID::__anon141d3d991002

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1925 · function

```
UMetaSoundSource::GetGeneratorForInstanceID::__anon141d3d991002(const FGeneratorInstanceInfo& Info)
```

Лямбда AST · строки 1925–1927

```
1924 Захват лямбды — [InstanceId]
1926 Возвращает Info.InstanceID == InstanceId
```

<a id="sym-680999"></a>

## UMetaSoundSource::IsDynamic

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1935 · function

```
bool UMetaSoundSource::IsDynamic() const
```

Возвращает результат DynamicTransactor.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1935–1938

```
1937 Возвращает DynamicTransactor.IsValid()
```

<a id="sym-681000"></a>

## UMetaSoundSource::GetParameterRouter

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1940 · function

```
Metasound::SourcePrivate::FParameterRouter & UMetaSoundSource::GetParameterRouter()
```

Границы Ctags · строки 1940–1946

```
1942 Объявляет — using namespace Metasound::SourcePrivate;
1944 Объявляет — static FParameterRouter Router;
1945 Возвращает Router
```

