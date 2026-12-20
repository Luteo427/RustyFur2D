# Записи 134001–135000

[По модулям](README.md) · [Предыдущий том](symbols-0134.md) · [Следующий том](symbols-0136.md)

<a id="sym-134001"></a>

## FDataflowEditorCommandsImpl::GetToolDefaultObjectList

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorCommands.h, строка 52 · function

```
void FDataflowEditorCommandsImpl::GetToolDefaultObjectList(TArray<UInteractiveTool * > & ToolCDOs)
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-134002"></a>

## FDataflowEditorCommandsImpl::UpdateToolCommandBinding

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorCommands.h, строка 59 · prototype

```
void FDataflowEditorCommandsImpl::UpdateToolCommandBinding(UInteractiveTool * Tool,TSharedPtr<FUICommandList> UICommandList,bool bUnbind=false)
```

[Разбор связанной реализации](symbols-0132.md#sym-131138)

Комментарий исходника

```
Add or remove commands relevant to Tool to the given UICommandList.
Call this when the active tool changes (eg on ToolManager.OnToolStarted / OnToolEnded)
@param bUnbind if true, commands are removed, otherwise added
```

<a id="sym-134003"></a>

## FDataflowEditorCommands::Register

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorCommands.h, строка 115 · prototype

```
UE_API void FDataflowEditorCommands::Register()
```

[Разбор связанной реализации](symbols-0132.md#sym-131140)

<a id="sym-134004"></a>

## FDataflowEditorCommands::Unregister

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorCommands.h, строка 116 · prototype

```
UE_API void FDataflowEditorCommands::Unregister()
```

[Разбор связанной реализации](symbols-0132.md#sym-131141)

<a id="sym-134005"></a>

## FDataflowEditorCommands::IsRegistered

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorCommands.h, строка 117 · prototype

```
UE_API bool FDataflowEditorCommands::IsRegistered()
```

[Разбор связанной реализации](symbols-0132.md#sym-131142)

<a id="sym-134006"></a>

## FDataflowEditorCommands::Get

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorCommands.h, строка 119 · prototype

```
UE_API const FDataflowEditorCommandsImpl & FDataflowEditorCommands::Get()
```

[Разбор связанной реализации](symbols-0132.md#sym-131139)

<a id="sym-134007"></a>

## FDataflowEditorCommands::EvaluateNode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorCommands.h, строка 133 · prototype

```
UE_API const FDataflowNode * FDataflowEditorCommands::EvaluateNode(UE::Dataflow::FContext & Context,UE::Dataflow::FTimestamp & InOutLastNodeTimestamp,const UDataflow * Dataflow,const FDataflowNode * Node,const FDataflowOutput * Output=nullptr,const FString & NodeName=FString (),UObject * Asset=nullptr)
```

[Разбор связанной реализации](symbols-0132.md#sym-131143)

Комментарий исходника

```
Node evaluation utility function.

@param Context  The evaluation context.
@param InOutLastNodeTimestamp  The last evaluation time used to trigger the evaluation when the node's timestamp is more recent than this value. If the node is evaluated, the value also gets updated with the evaluated node's current timestamp.
@param Dataflow  The dataflow asset used to search for the NodeName when Node is nullptr.
@param Node  The node to evaluate. When null, a node with the given NodeName will be evaluated instead if it exists.
@param Output  The node's output to evaluate. When no output are specified, all outputs will be evaluated.
@param NodeName  When no node is specified, then the node will be searched instead within the Dataflow's graph using NodeName, otherwise NodeName is ignored.
@param Asset  When Asset is non null, if the node is a terminal node, and if the node timestamp is more recent than InOutLastNodeTimestamp. then the node SetAssetValue method will be called on this asset.
@return  The node that has been evaluated if any.
```

<a id="sym-134008"></a>

## FDataflowEditorCommands::EvaluateNode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorCommands.h, строка 137 · prototype

```
UE_API void FDataflowEditorCommands::EvaluateNode(UE::Dataflow::FContext & Context,const FDataflowNode & Node,const FDataflowOutput * Output,UObject * Asset,UE::Dataflow::FTimestamp & InOutLastNodeTimestamp,UE::Dataflow::FOnPostEvaluationFunction OnEvaluationCompleted)
```

[Разбор связанной реализации](symbols-0132.md#sym-131145)

<a id="sym-134009"></a>

## FDataflowEditorCommands::DeleteNodes

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorCommands.h, строка 142 · prototype

```
UE_API void FDataflowEditorCommands::DeleteNodes(UEdGraph * EdGraph,const FGraphPanelSelectionSet & SelectedNodes)
```

[Разбор связанной реализации](symbols-0132.md#sym-131155)

Комментарий исходника

```
DeleteNodes
```

<a id="sym-134010"></a>

## FDataflowEditorCommands::FreezeNodes

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorCommands.h, строка 147 · prototype

```
UE_API void FDataflowEditorCommands::FreezeNodes(UE::Dataflow::FContext & Context,const FGraphPanelSelectionSet & SelectedNodes)
```

[Разбор связанной реализации](symbols-0132.md#sym-131153)

Комментарий исходника

```
FreezeNodes
```

<a id="sym-134011"></a>

## FDataflowEditorCommands::UnfreezeNodes

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorCommands.h, строка 152 · prototype

```
UE_API void FDataflowEditorCommands::UnfreezeNodes(UE::Dataflow::FContext & Context,const FGraphPanelSelectionSet & SelectedNodes)
```

[Разбор связанной реализации](symbols-0132.md#sym-131154)

Комментарий исходника

```
UnfreezeNodes
```

<a id="sym-134012"></a>

## FDataflowEditorCommands::OnNodeVerifyTitleCommit

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorCommands.h, строка 157 · prototype

```
UE_API bool FDataflowEditorCommands::OnNodeVerifyTitleCommit(const FText & NewText,UEdGraphNode * GraphNode,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0132.md#sym-131147)

Комментарий исходника

```
OnNodeVerifyTitleCommit
```

<a id="sym-134013"></a>

## FDataflowEditorCommands::OnNodeTitleCommitted

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorCommands.h, строка 162 · prototype

```
UE_API void FDataflowEditorCommands::OnNodeTitleCommitted(const FText & InNewText,ETextCommit::Type InCommitType,UEdGraphNode * GraphNode)
```

[Разбор связанной реализации](symbols-0132.md#sym-131148)

Комментарий исходника

```
OnNodeTitleCommitted
```

<a id="sym-134014"></a>

## FDataflowEditorCommands::OnNotifyPropertyPreChange

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorCommands.h, строка 167 · prototype

```
UE_API void FDataflowEditorCommands::OnNotifyPropertyPreChange(TSharedPtr<IStructureDetailsView> PropertiesEditor,UDataflow * Graph,class FEditPropertyChain * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0132.md#sym-131149)

Комментарий исходника

```
OnNotifyPropertyPreChange
```

<a id="sym-134015"></a>

## FDataflowEditorCommands::OnPropertyValueChanged

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorCommands.h, строка 172 · prototype

```
UE_API void FDataflowEditorCommands::OnPropertyValueChanged(UDataflow * Graph,TSharedPtr<UE::Dataflow::FEngineContext> & Context,UE::Dataflow::FTimestamp & OutLastNodeTimestamp,const FPropertyChangedEvent & PropertyChangedEvent,const TSet<TObjectPtr<UDataflowEdNode>> & NewSelection={})
```

[Разбор связанной реализации](symbols-0132.md#sym-131151)

Комментарий исходника

```
OnPropertyValueChanged
```

<a id="sym-134016"></a>

## FDataflowEditorCommands::OnCommentPropertyValueChanged

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorCommands.h, строка 173 · prototype

```
UE_API void FDataflowEditorCommands::OnCommentPropertyValueChanged(const FPropertyChangedEvent & PropertyChangedEvent,const TSet<TObjectPtr<UEdGraphNode_Comment>> & CommentSelection={})
```

[Разбор связанной реализации](symbols-0132.md#sym-131152)

<a id="sym-134017"></a>

## FDataflowEditorCommands::OnAssetPropertyValueChanged

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorCommands.h, строка 174 · prototype

```
UE_API void FDataflowEditorCommands::OnAssetPropertyValueChanged(TObjectPtr<UDataflowBaseContent> Content,const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0132.md#sym-131150)

<a id="sym-134018"></a>

## FDataflowEditorCommands::OnSelectedNodesChanged

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorCommands.h, строка 179 · prototype

```
UE_API void FDataflowEditorCommands::OnSelectedNodesChanged(TSharedPtr<IStructureDetailsView> PropertiesEditor,UObject * Asset,UDataflow * Graph,const TSet<TObjectPtr<UObject>> & NewSelection)
```

[Разбор связанной реализации](symbols-0132.md#sym-131157)

Комментарий исходника

```
OnSelectedNodesChanged
```

<a id="sym-134019"></a>

## FDataflowEditorCommands::ToggleEnabledState

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorCommands.h, строка 184 · prototype

```
UE_API void FDataflowEditorCommands::ToggleEnabledState(UDataflow * Graph)
```

[Разбор связанной реализации](symbols-0132.md#sym-131160)

Комментарий исходника

```
ToggleEnabledState
```

<a id="sym-134020"></a>

## FDataflowEditorCommands::DuplicateNodes

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorCommands.h, строка 189 · prototype

```
UE_API void FDataflowEditorCommands::DuplicateNodes(UEdGraph * EdGraph,const TSharedPtr<SDataflowGraphEditor> & DataflowGraphEditor,const FGraphPanelSelectionSet & SelectedNodes)
```

[Разбор связанной реализации](symbols-0132.md#sym-131163)

Комментарий исходника

```
DuplicateNodes
```

<a id="sym-134021"></a>

## FDataflowEditorCommands::CopyNodes

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorCommands.h, строка 194 · prototype

```
UE_API void FDataflowEditorCommands::CopyNodes(UEdGraph * EdGraph,const TSharedPtr<SDataflowGraphEditor> & DataflowGraphEditor,const FGraphPanelSelectionSet & SelectedNodes)
```

[Разбор связанной реализации](symbols-0132.md#sym-131164)

Комментарий исходника

```
CopyNodes
```

<a id="sym-134022"></a>

## FDataflowEditorCommands::PasteNodes

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorCommands.h, строка 199 · prototype

```
UE_API void FDataflowEditorCommands::PasteNodes(UEdGraph * EdGraph,const TSharedPtr<SDataflowGraphEditor> & DataflowGraphEditor)
```

[Разбор связанной реализации](symbols-0132.md#sym-131165)

Комментарий исходника

```
PasteSelectedNodes
```

<a id="sym-134023"></a>

## FDataflowEditorCommands::RenameNode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorCommands.h, строка 204 · prototype

```
UE_API void FDataflowEditorCommands::RenameNode(const TSharedPtr<SDataflowGraphEditor> & DataflowGraphEditor,UEdGraphNode * EdNode)
```

[Разбор связанной реализации](symbols-0132.md#sym-131156)

Комментарий исходника

```
RenameNode
```

<a id="sym-134024"></a>

## UDataflowEditorUISubsystem::Initialize

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorModeUILayer.h, строка 17 · prototype

```
UE_API void UDataflowEditorUISubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0132.md#sym-131359)

<a id="sym-134025"></a>

## UDataflowEditorUISubsystem::Deinitialize

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorModeUILayer.h, строка 18 · prototype

```
UE_API void UDataflowEditorUISubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0132.md#sym-131360)

<a id="sym-134026"></a>

## UDataflowEditorUISubsystem::RegisterLayoutExtensions

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorModeUILayer.h, строка 19 · prototype

```
UE_API void UDataflowEditorUISubsystem::RegisterLayoutExtensions(FLayoutExtender & Extender)
```

[Разбор связанной реализации](symbols-0132.md#sym-131361)

<a id="sym-134027"></a>

## FDataflowEditorModeUILayer::FDataflowEditorModeUILayer

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorModeUILayer.h, строка 30 · function

```
FDataflowEditorModeUILayer::FDataflowEditorModeUILayer(const IToolkitHost * InToolkitHost)
```

AST · строки 30–30

```
30 Инициализирует — : FBaseCharacterFXEditorModeUILayer(InToolkitHost)
30 Пустое тело функции.
```

<a id="sym-134028"></a>

## FDataflowEditorModule::StartupModule

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorModule.h, строка 23 · prototype

```
UE_API void FDataflowEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0132.md#sym-131376)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-134029"></a>

## FDataflowEditorModule::ShutdownModule

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorModule.h, строка 24 · prototype

```
UE_API void FDataflowEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0132.md#sym-131378)

<a id="sym-134030"></a>

## FDataflowPreviewSceneBase::FDataflowPreviewSceneBase

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorPreviewSceneBase.h, строка 82 · prototype

```
UE_API FDataflowPreviewSceneBase::FDataflowPreviewSceneBase(FPreviewScene::ConstructionValues ConstructionValues,UDataflowEditor * Editor,const FName & InActorName)
```

[Разбор связанной реализации](symbols-0132.md#sym-131385)

<a id="sym-134031"></a>

## FDataflowPreviewSceneBase::~FDataflowPreviewSceneBase

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorPreviewSceneBase.h, строка 83 · prototype

```
UE_API FDataflowPreviewSceneBase::~FDataflowPreviewSceneBase()
```

[Разбор связанной реализации](symbols-0132.md#sym-131386)

<a id="sym-134032"></a>

## FDataflowPreviewSceneBase::AddReferencedObjects

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorPreviewSceneBase.h, строка 86 · prototype

```
UE_API void FDataflowPreviewSceneBase::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0132.md#sym-131391)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-134033"></a>

## FDataflowPreviewSceneBase::GetEditorContent

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorPreviewSceneBase.h, строка 89 · prototype

```
UE_API TObjectPtr<UDataflowBaseContent> & FDataflowPreviewSceneBase::GetEditorContent()
```

[Разбор связанной реализации](symbols-0132.md#sym-131387)

Комментарий исходника

```
Dataflow editor content accessors
```

<a id="sym-134034"></a>

## FDataflowPreviewSceneBase::GetEditorContent

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorPreviewSceneBase.h, строка 90 · prototype

```
UE_API const TObjectPtr<UDataflowBaseContent> & FDataflowPreviewSceneBase::GetEditorContent() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131388)

<a id="sym-134035"></a>

## FDataflowPreviewSceneBase::GetTerminalContents

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorPreviewSceneBase.h, строка 93 · prototype

```
UE_API TArray<TObjectPtr<UDataflowBaseContent>> & FDataflowPreviewSceneBase::GetTerminalContents()
```

[Разбор связанной реализации](symbols-0132.md#sym-131389)

Комментарий исходника

```
Dataflow terminal contents accessors
```

<a id="sym-134036"></a>

## FDataflowPreviewSceneBase::GetTerminalContents

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorPreviewSceneBase.h, строка 94 · prototype

```
UE_API const TArray<TObjectPtr<UDataflowBaseContent>> & FDataflowPreviewSceneBase::GetTerminalContents() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131390)

<a id="sym-134037"></a>

## FDataflowPreviewSceneBase::GetRootActor

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorPreviewSceneBase.h, строка 97 · function

```
TObjectPtr<AActor> FDataflowPreviewSceneBase::GetRootActor()
```

AST · строки 97–97

```
97 Возвращает RootSceneActor
```

<a id="sym-134038"></a>

## FDataflowPreviewSceneBase::GetRootActor

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorPreviewSceneBase.h, строка 98 · function

```
const TObjectPtr<AActor> FDataflowPreviewSceneBase::GetRootActor() const
```

AST · строки 98–98

```
98 Возвращает RootSceneActor
```

<a id="sym-134039"></a>

## FDataflowPreviewSceneBase::GetDataflowModeManager

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorPreviewSceneBase.h, строка 101 · function

```
TSharedPtr<FAssetEditorModeManager> & FDataflowPreviewSceneBase::GetDataflowModeManager()
```

Границы Ctags · строки 101–101

```
101 Возвращает DataflowModeManager
```

<a id="sym-134040"></a>

## FDataflowPreviewSceneBase::GetDataflowModeManager

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorPreviewSceneBase.h, строка 102 · function

```
const TSharedPtr<FAssetEditorModeManager> & FDataflowPreviewSceneBase::GetDataflowModeManager() const
```

Границы Ctags · строки 102–102

```
102 Возвращает DataflowModeManager
```

<a id="sym-134041"></a>

## FDataflowPreviewSceneBase::GetBoundingBox

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorPreviewSceneBase.h, строка 105 · prototype

```
UE_API FBox FDataflowPreviewSceneBase::GetBoundingBox() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131393)

Комментарий исходника

```
Build the scene bounding box
```

<a id="sym-134042"></a>

## FDataflowPreviewSceneBase::GetSceneElements

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorPreviewSceneBase.h, строка 108 · function

```
const IDataflowDebugDrawInterface::FDataflowElementsType & FDataflowPreviewSceneBase::GetSceneElements() const
```

Границы Ctags · строки 108–108

```
108 Возвращает SceneElements
```

<a id="sym-134043"></a>

## FDataflowPreviewSceneBase::ModifySceneElements

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorPreviewSceneBase.h, строка 111 · function

```
IDataflowDebugDrawInterface::FDataflowElementsType & FDataflowPreviewSceneBase::ModifySceneElements()
```

Границы Ctags · строки 111–111

```
111 Возвращает SceneElements
```

<a id="sym-134044"></a>

## FDataflowPreviewSceneBase::GetDebugDrawComponent

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorPreviewSceneBase.h, строка 114 · function

```
const TObjectPtr<class UDataflowDebugDrawComponent> & FDataflowPreviewSceneBase::GetDebugDrawComponent() const
```

Границы Ctags · строки 114–114

```
114 Возвращает DebugDrawComponent
```

<a id="sym-134045"></a>

## FDataflowPreviewSceneBase::ModifyDebugDrawComponent

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorPreviewSceneBase.h, строка 117 · function

```
TObjectPtr<class UDataflowDebugDrawComponent> & FDataflowPreviewSceneBase::ModifyDebugDrawComponent()
```

Границы Ctags · строки 117–117

```
117 Возвращает DebugDrawComponent
```

<a id="sym-134046"></a>

## FDataflowPreviewSceneBase::TickDataflowScene

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorPreviewSceneBase.h, строка 120 · function

```
void FDataflowPreviewSceneBase::TickDataflowScene(const float DeltaSeconds)
```

AST · строки 120–120

```
120 Пустое тело функции.
```

<a id="sym-134047"></a>

## FDataflowPreviewSceneBase::IsComponentSelected

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorPreviewSceneBase.h, строка 123 · prototype

```
UE_API bool FDataflowPreviewSceneBase::IsComponentSelected(const UPrimitiveComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131392)

Комментарий исходника

```
Check if a primitive component is selected
```

<a id="sym-134048"></a>

## FDataflowPreviewSceneBase::CanRunSimulation

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorPreviewSceneBase.h, строка 126 · function

```
bool FDataflowPreviewSceneBase::CanRunSimulation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 126–126

```
126 Возвращает false
```

<a id="sym-134049"></a>

## FDataflowPreviewSceneBase::SetCurrentProfileIndex

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorPreviewSceneBase.h, строка 129 · prototype

```
UE_API void FDataflowPreviewSceneBase::SetCurrentProfileIndex(int32 NewProfileIndex)
```

[Разбор связанной реализации](symbols-0132.md#sym-131396)

Комментарий исходника

```
Update the currently selected scene profile
```

<a id="sym-134050"></a>

## FDataflowPreviewSceneBase::IsSceneDirty

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorPreviewSceneBase.h, строка 132 · function

```
bool FDataflowPreviewSceneBase::IsSceneDirty() const
```

AST · строки 132–132

```
132 Возвращает bPreviewSceneDirty
```

<a id="sym-134051"></a>

## FDataflowPreviewSceneBase::SetDirtyFlag

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorPreviewSceneBase.h, строка 135 · function

```
void FDataflowPreviewSceneBase::SetDirtyFlag()
```

Выполняет присваивание bPreviewSceneDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 135–135

```
135 Записывает в bPreviewSceneDirty значение true
```

<a id="sym-134052"></a>

## FDataflowPreviewSceneBase::ResetDirtyFlag

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorPreviewSceneBase.h, строка 138 · function

```
void FDataflowPreviewSceneBase::ResetDirtyFlag()
```

Выполняет присваивание bPreviewSceneDirty из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–138

```
138 Записывает в bPreviewSceneDirty значение false
```

<a id="sym-134053"></a>

## FDataflowPreviewSceneBase::OnFocusRequest

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorPreviewSceneBase.h, строка 141 · function

```
FDataflowFocusRequestDelegate & FDataflowPreviewSceneBase::OnFocusRequest()
```

Границы Ctags · строки 141–141

```
141 Возвращает FocusRequestDelegate
```

<a id="sym-134054"></a>

## FDataflowPreviewSceneBase::RegisterSceneElements

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorPreviewSceneBase.h, строка 144 · prototype

```
UE_API void FDataflowPreviewSceneBase::RegisterSceneElements(const bool bIsConstruction)
```

[Разбор связанной реализации](symbols-0132.md#sym-131402)

Комментарий исходника

```
Register all the scene elements to TEDs
```

<a id="sym-134055"></a>

## FDataflowPreviewSceneBase::UnregisterSceneElements

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorPreviewSceneBase.h, строка 147 · prototype

```
UE_API void FDataflowPreviewSceneBase::UnregisterSceneElements()
```

[Разбор связанной реализации](symbols-0132.md#sym-131401)

Комментарий исходника

```
Unregister all the scene elements to TEDs
```

<a id="sym-134056"></a>

## FDataflowPreviewSceneBase::GetSelectedComponents

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorPreviewSceneBase.h, строка 150 · prototype

```
UE_API USelection * FDataflowPreviewSceneBase::GetSelectedComponents() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131403)

Комментарий исходника

```
Return the scene selected components
```

<a id="sym-134057"></a>

## FDataflowPreviewSceneBase::GetDataflowEditor

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorPreviewSceneBase.h, строка 153 · function

```
const UDataflowEditor * FDataflowPreviewSceneBase::GetDataflowEditor() const
```

AST · строки 153–153

```
153 Возвращает DataflowEditor
```

<a id="sym-134058"></a>

## FDataflowPreviewSceneBase::AddSceneObject

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorPreviewSceneBase.h, строка 158 · prototype

```
UE_API void FDataflowPreviewSceneBase::AddSceneObject(UObject * SceneObject,const bool bIsConstruction) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131397)

Комментарий исходника

```
Store Scene object into the TEDS database
```

<a id="sym-134059"></a>

## FDataflowPreviewSceneBase::AddSceneStruct

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorPreviewSceneBase.h, строка 161 · prototype

```
UE_API void FDataflowPreviewSceneBase::AddSceneStruct(void * SceneStruct,const TWeakObjectPtr<const UScriptStruct> TypeInfo,const bool bIsConstruction) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131398)

Комментарий исходника

```
Store Scene struct into the TEDS database
```

<a id="sym-134060"></a>

## FDataflowPreviewSceneBase::RemoveSceneObject

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorPreviewSceneBase.h, строка 164 · prototype

```
UE_API void FDataflowPreviewSceneBase::RemoveSceneObject(UObject * SceneObject) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131399)

Комментарий исходника

```
Remove Scene object from the TEDS database
```

<a id="sym-134061"></a>

## FDataflowPreviewSceneBase::RemoveSceneStruct

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorPreviewSceneBase.h, строка 167 · prototype

```
UE_API void FDataflowPreviewSceneBase::RemoveSceneStruct(void * SceneStruct) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131400)

Комментарий исходника

```
Remove Scene struct from the TEDS database
```

<a id="sym-134062"></a>

## FDataflowPreviewSceneBase::OnAssetViewerSettingsRefresh

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorPreviewSceneBase.h, строка 170 · prototype

```
UE_API void FDataflowPreviewSceneBase::OnAssetViewerSettingsRefresh(const FName & InPropertyName)
```

[Разбор связанной реализации](symbols-0132.md#sym-131395)

Комментарий исходника

```
Respond to changes in the scene profile settings
```

<a id="sym-134063"></a>

## UE::Dataflow::Private::FLogMessageStorage::Add

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 57 · prototype

```
void UE::Dataflow::Private::FLogMessageStorage::Add(const UE::Dataflow::FContext::FLogMessage & Message)
```

[Разбор связанной реализации](symbols-0132.md#sym-131436)

<a id="sym-134064"></a>

## UE::Dataflow::Private::FLogMessageStorage::RemoveForNode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 58 · prototype

```
void UE::Dataflow::Private::FLogMessageStorage::RemoveForNode(const FDataflowNode & Node,const FTimestamp & Timestamp=FTimestamp::Invalid)
```

[Разбор связанной реализации](symbols-0132.md#sym-131439)

<a id="sym-134065"></a>

## UE::Dataflow::Private::FLogMessageStorage::GetMessageForNode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 59 · prototype

```
void UE::Dataflow::Private::FLogMessageStorage::GetMessageForNode(const FDataflowNode & Node,TArray<UE::Dataflow::FContext::FLogMessage> & OutMessages) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131437)

<a id="sym-134066"></a>

## UE::Dataflow::Private::FLogMessageStorage::GetMaxSeverityForNode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 60 · prototype

```
EMessageSeverity::Type UE::Dataflow::Private::FLogMessageStorage::GetMaxSeverityForNode(const FDataflowNode & Node) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131438)

<a id="sym-134067"></a>

## UE::Dataflow::Private::FLogMessageStorage::Num

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 61 · function

```
int32 UE::Dataflow::Private::FLogMessageStorage::Num() const
```

Возвращает результат Entries.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает Entries.Num()
```

<a id="sym-134068"></a>

## UE::Dataflow::Private::FLogMessageStorage::GetMessage

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 62 · prototype

```
void UE::Dataflow::Private::FLogMessageStorage::GetMessage(int32 Index,UE::Dataflow::FContext::FLogMessage & OutMessage) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131435)

<a id="sym-134069"></a>

## UE::Dataflow::Private::FLogMessageStorage::GetMaxSeverity

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 63 · prototype

```
EMessageSeverity::Type UE::Dataflow::Private::FLogMessageStorage::GetMaxSeverity()
```

[Разбор связанной реализации](symbols-0132.md#sym-131440)

<a id="sym-134070"></a>

## FDataflowEditorToolkit::FDataflowEditorToolkit

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 95 · prototype

```
UE_API FDataflowEditorToolkit::FDataflowEditorToolkit(UAssetEditor * InOwningAssetEditor)
```

[Разбор связанной реализации](symbols-0132.md#sym-131441)

<a id="sym-134071"></a>

## FDataflowEditorToolkit::~FDataflowEditorToolkit

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 96 · prototype

```
UE_API FDataflowEditorToolkit::~FDataflowEditorToolkit()
```

[Разбор связанной реализации](symbols-0132.md#sym-131443)

<a id="sym-134072"></a>

## FDataflowEditorToolkit::CanOpenDataflowEditor

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 98 · prototype

```
UE_API bool FDataflowEditorToolkit::CanOpenDataflowEditor(UObject * ObjectToEdit)
```

[Разбор связанной реализации](symbols-0132.md#sym-131451)

<a id="sym-134073"></a>

## FDataflowEditorToolkit::HasDataflowAsset

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 99 · prototype

```
UE_API bool FDataflowEditorToolkit::HasDataflowAsset(UObject * ObjectToEdit)
```

[Разбор связанной реализации](symbols-0132.md#sym-131452)

<a id="sym-134074"></a>

## FDataflowEditorToolkit::GetDataflowAsset

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 100 · prototype

```
UE_API UDataflow * FDataflowEditorToolkit::GetDataflowAsset(UObject * ObjectToEdit)
```

[Разбор связанной реализации](symbols-0132.md#sym-131453)

<a id="sym-134075"></a>

## FDataflowEditorToolkit::GetDataflowAsset

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 101 · prototype

```
UE_API const UDataflow * FDataflowEditorToolkit::GetDataflowAsset(const UObject * ObjectToEdit)
```

[Разбор связанной реализации](symbols-0132.md#sym-131454)

<a id="sym-134076"></a>

## FDataflowEditorToolkit::IsSimulationDataflowAsset

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 102 · prototype

```
UE_API bool FDataflowEditorToolkit::IsSimulationDataflowAsset() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131455)

<a id="sym-134077"></a>

## FDataflowEditorToolkit::GetGraphLogName

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 103 · prototype

```
UE_API FName FDataflowEditorToolkit::GetGraphLogName() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131456)

<a id="sym-134078"></a>

## FDataflowEditorToolkit::LogMessage

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 104 · prototype

```
UE_API void FDataflowEditorToolkit::LogMessage(const EMessageSeverity::Type Severity,const FDataflowNode * Node,const FDataflowOutput * Output,const FString & Message) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131554)

<a id="sym-134079"></a>

## FDataflowEditorToolkit::LogMessage

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 105 · prototype

```
UE_API void FDataflowEditorToolkit::LogMessage(const EMessageSeverity::Type Severity,const FDataflowNode * Node,const FDataflowOutput * Output,const FText & Message) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131555)

<a id="sym-134080"></a>

## FDataflowEditorToolkit::GetEditorContent

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 108 · prototype

```
UE_API const TObjectPtr<UDataflowBaseContent> & FDataflowEditorToolkit::GetEditorContent() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131459)

Комментарий исходника

```
Editor dataflow content accessors
```

<a id="sym-134081"></a>

## FDataflowEditorToolkit::GetEditorContent

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 109 · prototype

```
UE_API TObjectPtr<UDataflowBaseContent> & FDataflowEditorToolkit::GetEditorContent()
```

[Разбор связанной реализации](symbols-0132.md#sym-131458)

<a id="sym-134082"></a>

## FDataflowEditorToolkit::GetTerminalContents

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 112 · prototype

```
UE_API const TArray<TObjectPtr<UDataflowBaseContent>> & FDataflowEditorToolkit::GetTerminalContents() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131461)

Комментарий исходника

```
Terminal dataflow contents accessors
```

<a id="sym-134083"></a>

## FDataflowEditorToolkit::GetTerminalContents

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 113 · prototype

```
UE_API TArray<TObjectPtr<UDataflowBaseContent>> & FDataflowEditorToolkit::GetTerminalContents()
```

[Разбор связанной реализации](symbols-0132.md#sym-131460)

<a id="sym-134084"></a>

## FDataflowEditorToolkit::GetDataflowGraphEditor

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 116 · function

```
const TSharedPtr<SDataflowGraphEditor> FDataflowEditorToolkit::GetDataflowGraphEditor() const
```

AST · строки 116–116

```
116 Возвращает GraphEditor
```

<a id="sym-134085"></a>

## FDataflowEditorToolkit::GetToolkitFName

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 119 · prototype

```
UE_API FName FDataflowEditorToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131604)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-134086"></a>

## FDataflowEditorToolkit::GetToolkitName

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 120 · prototype

```
UE_API FText FDataflowEditorToolkit::GetToolkitName() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131605)

<a id="sym-134087"></a>

## FDataflowEditorToolkit::GetBaseToolkitName

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 121 · prototype

```
UE_API FText FDataflowEditorToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131606)

<a id="sym-134088"></a>

## FDataflowEditorToolkit::GetToolkitToolTipText

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 122 · prototype

```
UE_API FText FDataflowEditorToolkit::GetToolkitToolTipText() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131607)

<a id="sym-134089"></a>

## FDataflowEditorToolkit::GetWorldCentricTabPrefix

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 123 · prototype

```
UE_API FString FDataflowEditorToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131608)

<a id="sym-134090"></a>

## FDataflowEditorToolkit::GetWorldCentricTabColorScale

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 124 · prototype

```
UE_API FLinearColor FDataflowEditorToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131609)

<a id="sym-134091"></a>

## FDataflowEditorToolkit::RegisterTabSpawners

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 125 · prototype

```
UE_API void FDataflowEditorToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0132.md#sym-131590)

<a id="sym-134092"></a>

## FDataflowEditorToolkit::UnregisterTabSpawners

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 126 · prototype

```
UE_API void FDataflowEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0132.md#sym-131591)

<a id="sym-134093"></a>

## FDataflowEditorToolkit::GetSimulationScene

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 129 · function

```
const TSharedPtr<FDataflowSimulationScene> & FDataflowEditorToolkit::GetSimulationScene() const
```

Границы Ctags · строки 129–129

```
129 Возвращает SimulationScene
```

<a id="sym-134094"></a>

## FDataflowEditorToolkit::GetConstructionScene

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 130 · function

```
const TSharedPtr<FDataflowConstructionScene> & FDataflowEditorToolkit::GetConstructionScene() const
```

Границы Ctags · строки 130–130

```
130 Возвращает ConstructionScene
```

<a id="sym-134095"></a>

## FDataflowEditorToolkit::GetSimulationSceneProfileIndexStorage

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 131 · function

```
const TSharedPtr<FDataflowSimulationSceneProfileIndexStorage> & FDataflowEditorToolkit::GetSimulationSceneProfileIndexStorage() const
```

Границы Ctags · строки 131–131

```
131 Возвращает SimulationSceneProfileIndexStorage
```

<a id="sym-134096"></a>

## FDataflowEditorToolkit::AddReferencedObjects

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 134 · prototype

```
UE_API void FDataflowEditorToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0132.md#sym-131610)

Комментарий исходника

```
FSerializableObject interface
```

<a id="sym-134097"></a>

## FDataflowEditorToolkit::GetReferencerName

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 135 · function

```
FString FDataflowEditorToolkit::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FDataflowEditorToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает TEXT("FDataflowEditorToolkit")
```

<a id="sym-134098"></a>

## FDataflowEditorToolkit::OpenSubGraphTab

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 141 · prototype

```
UE_API void FDataflowEditorToolkit::OpenSubGraphTab(FName SubGraphName)
```

[Разбор связанной реализации](symbols-0132.md#sym-131596)

<a id="sym-134099"></a>

## FDataflowEditorToolkit::OpenSubGraphTab

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 142 · prototype

```
UE_API void FDataflowEditorToolkit::OpenSubGraphTab(const UDataflowSubGraph * SubGraph)
```

[Разбор связанной реализации](symbols-0132.md#sym-131597)

<a id="sym-134100"></a>

## FDataflowEditorToolkit::CloseSubGraphTab

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 143 · prototype

```
UE_API void FDataflowEditorToolkit::CloseSubGraphTab(const UDataflowSubGraph * SubGraph)
```

[Разбор связанной реализации](symbols-0132.md#sym-131598)

<a id="sym-134101"></a>

## FDataflowEditorToolkit::ReOpenSubGraphTab

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 144 · prototype

```
UE_API void FDataflowEditorToolkit::ReOpenSubGraphTab(const UDataflowSubGraph * SubGraph)
```

[Разбор связанной реализации](symbols-0132.md#sym-131599)

<a id="sym-134102"></a>

## FDataflowEditorToolkit::SetSubGraphTabActiveState

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 145 · prototype

```
UE_API void FDataflowEditorToolkit::SetSubGraphTabActiveState(TSharedPtr<SDataflowGraphEditor> SubGraphEditor,bool bActive)
```

[Разбор связанной реализации](symbols-0132.md#sym-131593)

<a id="sym-134103"></a>

## FDataflowEditorToolkit::GetSubGraph

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 146 · prototype

```
UE_API UDataflowSubGraph * FDataflowEditorToolkit::GetSubGraph(const FGuid & SubGraphGuid) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131595)

<a id="sym-134104"></a>

## FDataflowEditorToolkit::GetSubGraph

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 147 · prototype

```
UE_API UDataflowSubGraph * FDataflowEditorToolkit::GetSubGraph(FName SubGraphName) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131594)

<a id="sym-134105"></a>

## FDataflowEditorToolkit::FocusOnNextVariableNode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 149 · prototype

```
UE_API FGuid FDataflowEditorToolkit::FocusOnNextVariableNode(FName VariableName,const FGuid & LastTimeNodeGuid)
```

[Разбор связанной реализации](symbols-0132.md#sym-131602)

<a id="sym-134106"></a>

## FDataflowEditorToolkit::FindAllVariableNodeInGraph

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 150 · prototype

```
void FDataflowEditorToolkit::FindAllVariableNodeInGraph(UEdGraph * EdGraph,FName VariableName,TArray<UDataflowEdNode * > & OutEdNodes)
```

[Разбор связанной реализации](symbols-0132.md#sym-131601)

<a id="sym-134107"></a>

## FDataflowEditorToolkit::GetDebugDrawOverlayString

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 152 · prototype

```
UE_API const FString & FDataflowEditorToolkit::GetDebugDrawOverlayString() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131611)

<a id="sym-134108"></a>

## FDataflowEditorToolkit::DrawPropertyGizmoLabels

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 155 · prototype

```
UE_API void FDataflowEditorToolkit::DrawPropertyGizmoLabels(FCanvas * Canvas,const FSceneView * SceneView) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131612)

Комментарий исходника

```
Draw property name labels at gizmo origins for the currently selected node. Call from viewport DrawCanvas.
```

<a id="sym-134109"></a>

## FDataflowEditorToolkit::OnConstructionViewModeChanged

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 157 · prototype

```
UE_API void FDataflowEditorToolkit::OnConstructionViewModeChanged(const UE::Dataflow::IDataflowConstructionViewMode * NewConstructionViewMode)
```

[Разбор связанной реализации](symbols-0132.md#sym-131613)

<a id="sym-134110"></a>

## FDataflowEditorToolkit::OnDataflowAssetChanged

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 159 · prototype

```
UE_API void FDataflowEditorToolkit::OnDataflowAssetChanged()
```

[Разбор связанной реализации](symbols-0132.md#sym-131523)

<a id="sym-134111"></a>

## FDataflowEditorToolkit::GetEvaluationMode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 162 · function

```
const EDataflowEditorEvaluationMode & FDataflowEditorToolkit::GetEvaluationMode() const
```

Границы Ctags · строки 162–162

```
162 Возвращает EvaluationMode
```

<a id="sym-134112"></a>

## FDataflowEditorToolkit::ResetDataflowSimulation

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 165 · prototype

```
UE_API void FDataflowEditorToolkit::ResetDataflowSimulation() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131536)

Комментарий исходника

```
Reset dataflow simulation
```

<a id="sym-134113"></a>

## FDataflowEditorToolkit::ToggleDataflowSimulation

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 168 · prototype

```
UE_API void FDataflowEditorToolkit::ToggleDataflowSimulation() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131537)

Комментарий исходника

```
Toggle dataflow simulation
```

<a id="sym-134114"></a>

## FDataflowEditorToolkit::StartDataflowSimulation

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 171 · prototype

```
UE_API void FDataflowEditorToolkit::StartDataflowSimulation() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131538)

Комментарий исходника

```
Start dataflow simulation
```

<a id="sym-134115"></a>

## FDataflowEditorToolkit::StopDataflowSimulation

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 174 · prototype

```
UE_API void FDataflowEditorToolkit::StopDataflowSimulation() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131541)

Комментарий исходника

```
Stop dataflow simulation
```

<a id="sym-134116"></a>

## FDataflowEditorToolkit::StepDataflowSimulation

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 177 · prototype

```
UE_API void FDataflowEditorToolkit::StepDataflowSimulation() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131539)

Комментарий исходника

```
Step dataflow simulation
```

<a id="sym-134117"></a>

## FDataflowEditorToolkit::PauseDataflowSimulation

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 180 · prototype

```
UE_API void FDataflowEditorToolkit::PauseDataflowSimulation() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131540)

Комментарий исходника

```
Pause dataflow simulation
```

<a id="sym-134118"></a>

## FDataflowEditorToolkit::HasSimulationManager

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 183 · prototype

```
bool FDataflowEditorToolkit::HasSimulationManager() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131544)

Комментарий исходника

```
Check if the simulation can be toggled or not
```

<a id="sym-134119"></a>

## FDataflowEditorToolkit::IsSimulationEnabled

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 186 · prototype

```
bool FDataflowEditorToolkit::IsSimulationEnabled() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131542)

Комментарий исходника

```
Check if the simulation is enabled or not
```

<a id="sym-134120"></a>

## FDataflowEditorToolkit::IsSimulationDisabled

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 189 · prototype

```
bool FDataflowEditorToolkit::IsSimulationDisabled() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131543)

Комментарий исходника

```
Check if the simulation is disabled or not
```

<a id="sym-134121"></a>

## FDataflowEditorToolkit::OnPropertyValueChanged

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 196 · prototype

```
UE_API void FDataflowEditorToolkit::OnPropertyValueChanged(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0132.md#sym-131522)

Комментарий исходника

```
List of dataflow actions callbacks
```

<a id="sym-134122"></a>

## FDataflowEditorToolkit::OnNodeVerifyTitleCommit

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 197 · prototype

```
UE_API bool FDataflowEditorToolkit::OnNodeVerifyTitleCommit(const FText & NewText,UEdGraphNode * GraphNode,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0132.md#sym-131526)

<a id="sym-134123"></a>

## FDataflowEditorToolkit::OnNodeTitleCommitted

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 198 · prototype

```
UE_API void FDataflowEditorToolkit::OnNodeTitleCommitted(const FText & InNewText,ETextCommit::Type InCommitType,UEdGraphNode * GraphNode)
```

[Разбор связанной реализации](symbols-0132.md#sym-131527)

<a id="sym-134124"></a>

## FDataflowEditorToolkit::OnNodeDoubleClicked

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 199 · prototype

```
UE_API void FDataflowEditorToolkit::OnNodeDoubleClicked(UEdGraphNode * ClickedNode)
```

[Разбор связанной реализации](symbols-0132.md#sym-131528)

<a id="sym-134125"></a>

## FDataflowEditorToolkit::OnNodeSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 200 · prototype

```
UE_API void FDataflowEditorToolkit::OnNodeSelectionChanged(const TSet<UObject * > & NewSelection)
```

[Разбор связанной реализации](symbols-0132.md#sym-131531)

<a id="sym-134126"></a>

## FDataflowEditorToolkit::OnNodeInvalidated

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 201 · prototype

```
UE_API void FDataflowEditorToolkit::OnNodeInvalidated(UDataflow & DataflowAsset,FDataflowNode & Node)
```

[Разбор связанной реализации](symbols-0132.md#sym-131546)

<a id="sym-134127"></a>

## FDataflowEditorToolkit::OnNodeDeleted

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 202 · prototype

```
UE_API void FDataflowEditorToolkit::OnNodeDeleted(const TSet<UObject * > & NewSelection)
```

[Разбор связанной реализации](symbols-0132.md#sym-131548)

<a id="sym-134128"></a>

## FDataflowEditorToolkit::OnAssetPropertyValueChanged

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 203 · prototype

```
UE_API void FDataflowEditorToolkit::OnAssetPropertyValueChanged(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0132.md#sym-131525)

<a id="sym-134129"></a>

## FDataflowEditorToolkit::OnConstructionViewSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 204 · prototype

```
UE_API void FDataflowEditorToolkit::OnConstructionViewSelectionChanged(const TArray<UPrimitiveComponent * > & SelectedComponents,const TArray<FDataflowBaseElement * > & SelectedElements)
```

[Разбор связанной реализации](symbols-0132.md#sym-131549)

<a id="sym-134130"></a>

## FDataflowEditorToolkit::OnSimulationViewSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 205 · prototype

```
UE_API void FDataflowEditorToolkit::OnSimulationViewSelectionChanged(const TArray<UPrimitiveComponent * > & SelectedComponents,const TArray<FDataflowBaseElement * > & SelectedElements)
```

[Разбор связанной реализации](symbols-0132.md#sym-131550)

<a id="sym-134131"></a>

## FDataflowEditorToolkit::OnTabClosed

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 207 · prototype

```
UE_API void FDataflowEditorToolkit::OnTabClosed(TSharedRef<SDockTab> Tab)
```

[Разбор связанной реализации](symbols-0132.md#sym-131592)

Комментарий исходника

```
Callback to remove the closed one from the listener views
```

<a id="sym-134132"></a>

## FDataflowEditorToolkit::EvaluateTerminalNode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 210 · prototype

```
UE_API void FDataflowEditorToolkit::EvaluateTerminalNode(const FDataflowTerminalNode & TerminalNode)
```

[Разбор связанной реализации](symbols-0132.md#sym-131563)

Комментарий исходника

```
Node evaluation
```

<a id="sym-134133"></a>

## FDataflowEditorToolkit::EvaluateNode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 211 · prototype

```
UE_API void FDataflowEditorToolkit::EvaluateNode(const FDataflowNode * Node,const FDataflowOutput * Output,UE::Dataflow::FTimestamp & InOutTimestamp)
```

[Разбор связанной реализации](symbols-0132.md#sym-131564)

<a id="sym-134134"></a>

## FDataflowEditorToolkit::EvaluateGraph

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 212 · prototype

```
UE_API void FDataflowEditorToolkit::EvaluateGraph()
```

[Разбор связанной реализации](symbols-0132.md#sym-131545)

<a id="sym-134135"></a>

## FDataflowEditorToolkit::RefreshViewsIfNeeded

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 213 · prototype

```
UE_API void FDataflowEditorToolkit::RefreshViewsIfNeeded(bool bForce=false)
```

[Разбор связанной реализации](symbols-0132.md#sym-131566)

<a id="sym-134136"></a>

## FDataflowEditorToolkit::OnNodeBeginEvaluate

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 214 · prototype

```
UE_API void FDataflowEditorToolkit::OnNodeBeginEvaluate(const FDataflowNode * Node,const FDataflowOutput * Output)
```

[Разбор связанной реализации](symbols-0132.md#sym-131551)

<a id="sym-134137"></a>

## FDataflowEditorToolkit::OnNodeFinishEvaluate

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 215 · prototype

```
UE_API void FDataflowEditorToolkit::OnNodeFinishEvaluate(const FDataflowNode * Node,const FDataflowOutput * Output)
```

[Разбор связанной реализации](symbols-0132.md#sym-131552)

<a id="sym-134138"></a>

## FDataflowEditorToolkit::OnOutputLogMessageTokenClicked

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 216 · prototype

```
UE_API void FDataflowEditorToolkit::OnOutputLogMessageTokenClicked(const FString TokenString)
```

[Разбор связанной реализации](symbols-0132.md#sym-131560)

<a id="sym-134139"></a>

## FDataflowEditorToolkit::OnContextLog

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 217 · prototype

```
UE_API void FDataflowEditorToolkit::OnContextLog(const UE::Dataflow::FContext::FLogMessage & InLogMessage)
```

[Разбор связанной реализации](symbols-0132.md#sym-131557)

<a id="sym-134140"></a>

## FDataflowEditorToolkit::RefreshLogMessageView

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 218 · prototype

```
UE_API void FDataflowEditorToolkit::RefreshLogMessageView()
```

[Разбор связанной реализации](symbols-0132.md#sym-131556)

<a id="sym-134141"></a>

## FDataflowEditorToolkit::SpawnTab_GraphCanvas

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 223 · prototype

```
UE_API TSharedRef<SDockTab> FDataflowEditorToolkit::SpawnTab_GraphCanvas(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0132.md#sym-131577)

Комментарий исходника

```
Spawning of all the additional tabs (viewport,details ones are coming from the base asset toolkit)
```

<a id="sym-134142"></a>

## FDataflowEditorToolkit::SpawnTab_SubGraphTab

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 224 · prototype

```
UE_API TSharedRef<SDockTab> FDataflowEditorToolkit::SpawnTab_SubGraphTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0132.md#sym-131578)

<a id="sym-134143"></a>

## FDataflowEditorToolkit::SpawnTab_NodeDetails

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 225 · prototype

```
UE_API TSharedRef<SDockTab> FDataflowEditorToolkit::SpawnTab_NodeDetails(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0132.md#sym-131579)

<a id="sym-134144"></a>

## FDataflowEditorToolkit::SpawnTab_SkeletonView

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 226 · prototype

```
UE_API TSharedRef<SDockTab> FDataflowEditorToolkit::SpawnTab_SkeletonView(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0132.md#sym-131580)

<a id="sym-134145"></a>

## FDataflowEditorToolkit::SpawnTab_OutlinerView

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 227 · prototype

```
UE_API TSharedRef<SDockTab> FDataflowEditorToolkit::SpawnTab_OutlinerView(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0132.md#sym-131581)

<a id="sym-134146"></a>

## FDataflowEditorToolkit::SpawnTab_SelectionView

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 228 · prototype

```
UE_API TSharedRef<SDockTab> FDataflowEditorToolkit::SpawnTab_SelectionView(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0132.md#sym-131582)

<a id="sym-134147"></a>

## FDataflowEditorToolkit::SpawnTab_CollectionSpreadSheet

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 229 · prototype

```
UE_API TSharedRef<SDockTab> FDataflowEditorToolkit::SpawnTab_CollectionSpreadSheet(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0132.md#sym-131583)

<a id="sym-134148"></a>

## FDataflowEditorToolkit::SpawnTab_AssetDetails

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 230 · prototype

```
UE_API TSharedRef<SDockTab> FDataflowEditorToolkit::SpawnTab_AssetDetails(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0132.md#sym-131574)

<a id="sym-134149"></a>

## FDataflowEditorToolkit::SpawnTab_SimulationViewport

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 231 · prototype

```
UE_API TSharedRef<SDockTab> FDataflowEditorToolkit::SpawnTab_SimulationViewport(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0132.md#sym-131575)

<a id="sym-134150"></a>

## FDataflowEditorToolkit::SpawnTab_PreviewScene

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 232 · prototype

```
UE_API TSharedRef<SDockTab> FDataflowEditorToolkit::SpawnTab_PreviewScene(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0132.md#sym-131576)

<a id="sym-134151"></a>

## FDataflowEditorToolkit::SpawnTab_SimulationVisualization

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 233 · prototype

```
UE_API TSharedRef<SDockTab> FDataflowEditorToolkit::SpawnTab_SimulationVisualization(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0132.md#sym-131586)

<a id="sym-134152"></a>

## FDataflowEditorToolkit::SpawnTab_MembersWidget

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 234 · prototype

```
UE_API TSharedRef<SDockTab> FDataflowEditorToolkit::SpawnTab_MembersWidget(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0132.md#sym-131588)

<a id="sym-134153"></a>

## FDataflowEditorToolkit::SpawnTab_OutputLog

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 235 · prototype

```
UE_API TSharedRef<SDockTab> FDataflowEditorToolkit::SpawnTab_OutputLog(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0132.md#sym-131589)

<a id="sym-134154"></a>

## FDataflowEditorToolkit::SpawnTab_SimulationTimeline

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 236 · prototype

```
UE_API TSharedRef<SDockTab> FDataflowEditorToolkit::SpawnTab_SimulationTimeline(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0132.md#sym-131585)

<a id="sym-134155"></a>

## FDataflowEditorToolkit::Tick

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 239 · prototype

```
UE_API void FDataflowEditorToolkit::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0132.md#sym-131561)

Комментарий исходника

```
FTickableEditorObject interface
```

<a id="sym-134156"></a>

## FDataflowEditorToolkit::IsTickable

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 240 · function

```
bool FDataflowEditorToolkit::IsTickable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 240–240

```
240 Возвращает true
```

<a id="sym-134157"></a>

## FDataflowEditorToolkit::GetStatId

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 241 · prototype

```
UE_API TStatId FDataflowEditorToolkit::GetStatId() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131562)

<a id="sym-134158"></a>

## FDataflowEditorToolkit::GetEditorModeId

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 244 · prototype

```
UE_API FEditorModeID FDataflowEditorToolkit::GetEditorModeId() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131457)

Комментарий исходника

```
FBaseCharacterFXEditorToolkit interface
```

<a id="sym-134159"></a>

## FDataflowEditorToolkit::InitializeEdMode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 245 · prototype

```
UE_API void FDataflowEditorToolkit::InitializeEdMode(UBaseCharacterFXEditorMode * EdMode)
```

[Разбор связанной реализации](symbols-0132.md#sym-131502)

<a id="sym-134160"></a>

## FDataflowEditorToolkit::CreateEditorModeUILayer

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 246 · prototype

```
UE_API void FDataflowEditorToolkit::CreateEditorModeUILayer()
```

[Разбор связанной реализации](symbols-0132.md#sym-131503)

<a id="sym-134161"></a>

## FDataflowEditorToolkit::OnRequestClose

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 249 · prototype

```
UE_API bool FDataflowEditorToolkit::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

[Разбор связанной реализации](symbols-0132.md#sym-131462)

Комментарий исходника

```
FAssetEditorToolkit interface
```

<a id="sym-134162"></a>

## FDataflowEditorToolkit::OnClose

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 250 · prototype

```
UE_API void FDataflowEditorToolkit::OnClose()
```

[Разбор связанной реализации](symbols-0132.md#sym-131463)

<a id="sym-134163"></a>

## FDataflowEditorToolkit::PostInitAssetEditor

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 251 · prototype

```
UE_API void FDataflowEditorToolkit::PostInitAssetEditor()
```

[Разбор связанной реализации](symbols-0132.md#sym-131464)

<a id="sym-134164"></a>

## FDataflowEditorToolkit::GetSaveableObjects

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 252 · prototype

```
UE_API void FDataflowEditorToolkit::GetSaveableObjects(TArray<UObject * > & OutObjects) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131504)

<a id="sym-134165"></a>

## FDataflowEditorToolkit::OnAssetsSavedAs

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 253 · prototype

```
UE_API void FDataflowEditorToolkit::OnAssetsSavedAs(const TArray<UObject * > & SavedObjects)
```

[Разбор связанной реализации](symbols-0132.md#sym-131505)

<a id="sym-134166"></a>

## FDataflowEditorToolkit::ShouldReopenEditorForSavedAsset

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 254 · prototype

```
UE_API bool FDataflowEditorToolkit::ShouldReopenEditorForSavedAsset(const UObject * Asset) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131506)

<a id="sym-134167"></a>

## FDataflowEditorToolkit::CreateWidgets

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 257 · prototype

```
UE_API void FDataflowEditorToolkit::CreateWidgets()
```

[Разбор связанной реализации](symbols-0132.md#sym-131514)

Комментарий исходника

```
FBaseAssetToolkit interface
```

<a id="sym-134168"></a>

## FDataflowEditorToolkit::GetViewportDelegate

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 258 · prototype

```
UE_API AssetEditorViewportFactoryFunction FDataflowEditorToolkit::GetViewportDelegate()
```

[Разбор связанной реализации](symbols-0132.md#sym-131515)

<a id="sym-134169"></a>

## FDataflowEditorToolkit::CreateEditorViewportClient

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 259 · prototype

```
UE_API TSharedPtr<FEditorViewportClient> FDataflowEditorToolkit::CreateEditorViewportClient() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131517)

<a id="sym-134170"></a>

## FDataflowEditorToolkit::CreateEditorModeManager

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 260 · prototype

```
UE_API void FDataflowEditorToolkit::CreateEditorModeManager()
```

[Разбор связанной реализации](symbols-0132.md#sym-131448)

<a id="sym-134171"></a>

## FDataflowEditorToolkit::UpdateGizmos

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 262 · prototype

```
UE_API void FDataflowEditorToolkit::UpdateGizmos()
```

[Разбор связанной реализации](symbols-0132.md#sym-131614)

<a id="sym-134172"></a>

## FDataflowEditorToolkit::NotifyPreChange

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 265 · prototype

```
UE_API void FDataflowEditorToolkit::NotifyPreChange(class FEditPropertyChain * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0132.md#sym-131450)

Комментарий исходника

```
FNotifyHook
```

<a id="sym-134173"></a>

## FDataflowEditorToolkit::CustomizePreviewSceneDescription

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 313 · prototype

```
UE_API TSharedRef<class IDetailCustomization> FDataflowEditorToolkit::CustomizePreviewSceneDescription() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131512)

Комментарий исходника

```
Customize preview scene with editor/terminal contents
```

<a id="sym-134174"></a>

## FDataflowEditorToolkit::CustomizeAssetViewer

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 315 · prototype

```
UE_API TSharedRef<class IDetailCustomization> FDataflowEditorToolkit::CustomizeAssetViewer() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131513)

<a id="sym-134175"></a>

## FDataflowEditorToolkit::CreateGraphEditorWidget

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 318 · prototype

```
UE_API TSharedRef<SDataflowGraphEditor> FDataflowEditorToolkit::CreateGraphEditorWidget(UEdGraph * GraphToEdit,TSharedPtr<IStructureDetailsView> PropertiesEditor)
```

[Разбор связанной реализации](symbols-0132.md#sym-131568)

Комментарий исходника

```
Utility factory functions to build the widgets
```

<a id="sym-134176"></a>

## FDataflowEditorToolkit::CreateAssetDetailsEditorWidget

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 319 · prototype

```
UE_API TSharedPtr<IDetailsView> FDataflowEditorToolkit::CreateAssetDetailsEditorWidget(const TArray<UObject * > & ObjectsToEdit)
```

[Разбор связанной реализации](symbols-0132.md#sym-131572)

<a id="sym-134177"></a>

## FDataflowEditorToolkit::CreateSimulationVisualizationWidget

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 320 · prototype

```
UE_API TSharedPtr<SWidget> FDataflowEditorToolkit::CreateSimulationVisualizationWidget()
```

[Разбор связанной реализации](symbols-0132.md#sym-131584)

<a id="sym-134178"></a>

## FDataflowEditorToolkit::CreateNodeDetailsEditorWidget

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 321 · prototype

```
UE_API TSharedPtr<IStructureDetailsView> FDataflowEditorToolkit::CreateNodeDetailsEditorWidget(UObject * ObjectToEdit)
```

[Разбор связанной реализации](symbols-0132.md#sym-131571)

<a id="sym-134179"></a>

## FDataflowEditorToolkit::CreateDataflowMembersWidget

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 322 · prototype

```
UE_API TSharedPtr<SDataflowMembersWidget> FDataflowEditorToolkit::CreateDataflowMembersWidget()
```

[Разбор связанной реализации](symbols-0132.md#sym-131573)

<a id="sym-134180"></a>

## FDataflowEditorToolkit::CreateSubGraphEditorWidget

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 323 · prototype

```
UE_API TSharedRef<SGraphEditor> FDataflowEditorToolkit::CreateSubGraphEditorWidget(TSharedRef<FTabInfo> InTabInfo,UDataflowSubGraph * InGraph)
```

[Разбор связанной реализации](symbols-0132.md#sym-131600)

<a id="sym-134181"></a>

## FDataflowEditorToolkit::AddEvaluationWidget

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 325 · prototype

```
UE_API void FDataflowEditorToolkit::AddEvaluationWidget(FToolMenuSection & Section)
```

[Разбор связанной реализации](symbols-0132.md#sym-131474)

<a id="sym-134182"></a>

## FDataflowEditorToolkit::GenerateEvaluationOptionsMenu

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 326 · prototype

```
UE_API TSharedRef<SWidget> FDataflowEditorToolkit::GenerateEvaluationOptionsMenu()
```

[Разбор связанной реализации](symbols-0132.md#sym-131480)

<a id="sym-134183"></a>

## FDataflowEditorToolkit::GetEvaluationStatusImage

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 327 · prototype

```
UE_API FSlateIcon FDataflowEditorToolkit::GetEvaluationStatusImage() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131473)

<a id="sym-134184"></a>

## FDataflowEditorToolkit::IsGraphDirty

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 328 · prototype

```
UE_API bool FDataflowEditorToolkit::IsGraphDirty() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131535)

<a id="sym-134185"></a>

## FDataflowEditorToolkit::IsEvaluateButtonEnabled

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 329 · prototype

```
UE_API bool FDataflowEditorToolkit::IsEvaluateButtonEnabled() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131481)

<a id="sym-134186"></a>

## FDataflowEditorToolkit::SetEvaluateGraphMode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 331 · prototype

```
UE_API void FDataflowEditorToolkit::SetEvaluateGraphMode(EDataflowEditorEvaluationMode Mode)
```

[Разбор связанной реализации](symbols-0132.md#sym-131466)

<a id="sym-134187"></a>

## FDataflowEditorToolkit::ClearGraphCache

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 332 · prototype

```
UE_API void FDataflowEditorToolkit::ClearGraphCache()
```

[Разбор связанной реализации](symbols-0132.md#sym-131471)

<a id="sym-134188"></a>

## FDataflowEditorToolkit::CanClearGraphCache

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 333 · prototype

```
UE_API bool FDataflowEditorToolkit::CanClearGraphCache() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131472)

<a id="sym-134189"></a>

## FDataflowEditorToolkit::TogglePerfData

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 334 · prototype

```
UE_API void FDataflowEditorToolkit::TogglePerfData()
```

[Разбор связанной реализации](symbols-0132.md#sym-131467)

<a id="sym-134190"></a>

## FDataflowEditorToolkit::IsPerfDataEnabled

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 335 · prototype

```
UE_API bool FDataflowEditorToolkit::IsPerfDataEnabled() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131468)

<a id="sym-134191"></a>

## FDataflowEditorToolkit::ToggleAsyncEvaluation

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 336 · prototype

```
UE_API void FDataflowEditorToolkit::ToggleAsyncEvaluation()
```

[Разбор связанной реализации](symbols-0132.md#sym-131469)

<a id="sym-134192"></a>

## FDataflowEditorToolkit::IsAsyncEvaluationEnabled

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 337 · prototype

```
UE_API bool FDataflowEditorToolkit::IsAsyncEvaluationEnabled() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131470)

<a id="sym-134193"></a>

## FDataflowEditorToolkit::CreateSimulationViewportClient

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 340 · prototype

```
UE_API void FDataflowEditorToolkit::CreateSimulationViewportClient()
```

[Разбор связанной реализации](symbols-0132.md#sym-131518)

Комментарий исходника

```
Create the simulation viewport client
```

<a id="sym-134194"></a>

## FDataflowEditorToolkit::SetDataflowPathFromNodeAndOutput

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 342 · prototype

```
UE_API void FDataflowEditorToolkit::SetDataflowPathFromNodeAndOutput(const FDataflowNode * Node,const FDataflowOutput * Output,FDataflowPath & OutPath) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131553)

<a id="sym-134195"></a>

## FDataflowEditorToolkit::RegisterContextHandlers

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 344 · prototype

```
UE_API void FDataflowEditorToolkit::RegisterContextHandlers()
```

[Разбор связанной реализации](symbols-0132.md#sym-131444)

<a id="sym-134196"></a>

## FDataflowEditorToolkit::UnregisterContextHandlers

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 345 · prototype

```
UE_API void FDataflowEditorToolkit::UnregisterContextHandlers()
```

[Разбор связанной реализации](symbols-0132.md#sym-131447)

<a id="sym-134197"></a>

## FDataflowEditorToolkit::UpdateDebugDraw

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 348 · prototype

```
UE_API void FDataflowEditorToolkit::UpdateDebugDraw()
```

[Разбор связанной реализации](symbols-0132.md#sym-131520)

Комментарий исходника

```
Update the debug draw based on a change of currently selected or pinned nodes
```

<a id="sym-134198"></a>

## FDataflowEditorToolkit::ResetEditor

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 351 · prototype

```
void FDataflowEditorToolkit::ResetEditor()
```

[Разбор связанной реализации](symbols-0132.md#sym-131524)

Комментарий исходника

```
reset the editor. Used when the dataflow graph as changed
```

<a id="sym-134199"></a>

## FDataflowEditorToolkit::AddDataflowActionWidget

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 354 · prototype

```
void FDataflowEditorToolkit::AddDataflowActionWidget(FToolMenuSection & Section)
```

[Разбор связанной реализации](symbols-0132.md#sym-131482)

Комментарий исходника

```
This adds the widget to switch from embdedded or external dataflow as well as read - only lock when applicable
```

<a id="sym-134200"></a>

## FDataflowEditorToolkit::IsEmbeddedDataflow

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 357 · prototype

```
bool FDataflowEditorToolkit::IsEmbeddedDataflow() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131492)

Комментарий исходника

```
return true if the Dataflow is not an asset and is an object embedded into the owner asset
```

<a id="sym-134201"></a>

## FDataflowEditorToolkit::IsExternalDataflow

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 360 · prototype

```
bool FDataflowEditorToolkit::IsExternalDataflow() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131493)

Комментарий исходника

```
return true if the Dataflow is a separate asset or no dataflow is assigned to the owner asset
```

<a id="sym-134202"></a>

## FDataflowEditorToolkit::IsReferenceAssetNullOrSameAsBoundAsset

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 363 · prototype

```
bool FDataflowEditorToolkit::IsReferenceAssetNullOrSameAsBoundAsset() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131495)

Комментарий исходника

```
return true if the bound asset is the reference asset or if the reference asset is null
```

<a id="sym-134203"></a>

## FDataflowEditorToolkit::GetReferenceAsset

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 366 · prototype

```
UObject * FDataflowEditorToolkit::GetReferenceAsset() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131494)

Комментарий исходника

```
Get Reference asset from the dataflow graph
```

<a id="sym-134204"></a>

## FDataflowEditorToolkit::AllowExternalDataflowEditing

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 369 · prototype

```
bool FDataflowEditorToolkit::AllowExternalDataflowEditing() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131496)

Комментарий исходника

```
return true the current dataflow can be edited - condition are must be External and match reference asset (if reference asset is defined)
```

<a id="sym-134205"></a>

## FDataflowEditorToolkit::IsEditingLockButtonVisible

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 372 · prototype

```
bool FDataflowEditorToolkit::IsEditingLockButtonVisible() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131498)

Комментарий исходника

```
whether the Lock/Unlock editing button is visible or not
```

<a id="sym-134206"></a>

## FDataflowEditorToolkit::IsEditable

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 374 · prototype

```
bool FDataflowEditorToolkit::IsEditable() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131497)

<a id="sym-134207"></a>

## FDataflowEditorToolkit::ConvertToEmbeddedDataflow

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 377 · prototype

```
void FDataflowEditorToolkit::ConvertToEmbeddedDataflow()
```

[Разбор связанной реализации](symbols-0132.md#sym-131499)

Комментарий исходника

```
Duplicate the current external dataflow and embed it into the owner asset
```

<a id="sym-134208"></a>

## FDataflowEditorToolkit::ConvertToExternalDataflow

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 383 · prototype

```
void FDataflowEditorToolkit::ConvertToExternalDataflow()
```

[Разбор связанной реализации](symbols-0132.md#sym-131500)

Комментарий исходника

```
Duplicate the embedded dataflow object and store it into a separate asset  
this methid is interactive and will prompt a dialog for the user to choose a path to save the duplicated Dataflow to
```

<a id="sym-134209"></a>

## FDataflowEditorToolkit::ToggleDataflowEditingLock

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 385 · prototype

```
void FDataflowEditorToolkit::ToggleDataflowEditingLock()
```

[Разбор связанной реализации](symbols-0132.md#sym-131501)

<a id="sym-134210"></a>

## FDataflowEditorToolkit::UpdateViewsFromNode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 387 · prototype

```
void FDataflowEditorToolkit::UpdateViewsFromNode(UDataflowEdNode * Node=nullptr)
```

[Разбор связанной реализации](symbols-0132.md#sym-131567)

<a id="sym-134211"></a>

## FDataflowEditorToolkit::FilterDataflowEdNodesFromSet

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 388 · prototype

```
TSet<TObjectPtr<UDataflowEdNode>> FDataflowEditorToolkit::FilterDataflowEdNodesFromSet(const TSet<UObject * > & Set)
```

[Разбор связанной реализации](symbols-0132.md#sym-131529)

<a id="sym-134212"></a>

## FDataflowEditorToolkit::GetOnlyFromSet

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorToolkit.h, строка 389 · prototype

```
const TObjectPtr<UDataflowEdNode> FDataflowEditorToolkit::GetOnlyFromSet(const TSet<TObjectPtr<UDataflowEdNode>> & Set)
```

[Разбор связанной реализации](symbols-0132.md#sym-131530)

<a id="sym-134213"></a>

## FDataflowEditorViewportClientBase::FDataflowEditorViewportClientBase

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorViewportClientBase.h, строка 20 · prototype

```
UE_API FDataflowEditorViewportClientBase::FDataflowEditorViewportClientBase(FEditorModeTools * InModeTools,TWeakPtr<FDataflowPreviewSceneBase> InPreviewScene,const bool bCouldTickScene,const TWeakPtr<SEditorViewport> InEditorViewportWidget=nullptr)
```

[Разбор связанной реализации](symbols-0132.md#sym-131651)

<a id="sym-134214"></a>

## FDataflowEditorViewportClientBase::~FDataflowEditorViewportClientBase

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorViewportClientBase.h, строка 22 · prototype

```
UE_API FDataflowEditorViewportClientBase::~FDataflowEditorViewportClientBase()
```

[Разбор связанной реализации](symbols-0132.md#sym-131655)

<a id="sym-134215"></a>

## FDataflowEditorViewportClientBase::OnViewportClicked

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorViewportClientBase.h, строка 26 · prototype

```
void FDataflowEditorViewportClientBase::OnViewportClicked(HHitProxy * HitProxy)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-134216"></a>

## FDataflowEditorViewportClientBase::AddReferencedObjects

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorViewportClientBase.h, строка 29 · prototype

```
UE_API void FDataflowEditorViewportClientBase::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0132.md#sym-131657)

Комментарий исходника

```
FGCObject
```

<a id="sym-134217"></a>

## FDataflowEditorViewportClientBase::Draw

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorViewportClientBase.h, строка 32 · prototype

```
UE_API void FDataflowEditorViewportClientBase::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0132.md#sym-131663)

Комментарий исходника

```
~ Begin FEditorViewportClient interface
```

<a id="sym-134218"></a>

## FDataflowEditorViewportClientBase::GetSelectedElements

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorViewportClientBase.h, строка 47 · prototype

```
UE_API void FDataflowEditorViewportClientBase::GetSelectedElements(HHitProxy * HitProxy,TArray<FDataflowBaseElement * > & SelectedElements) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131664)

Комментарий исходника

```
Get all the scene selected elements
```

<a id="sym-134219"></a>

## FDataflowEditorViewportClientBase::HandleFocusRequest

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorViewportClientBase.h, строка 51 · prototype

```
UE_API void FDataflowEditorViewportClientBase::HandleFocusRequest(const FBox & BoundingBox)
```

[Разбор связанной реализации](symbols-0132.md#sym-131662)

Комментарий исходника

```
Handle the focus request onto the bounding box
```

<a id="sym-134220"></a>

## FDataflowEditorViewportClientBase::GetInputBehaviors

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorViewportClientBase.h, строка 54 · prototype

```
UE_API const UInputBehaviorSet * FDataflowEditorViewportClientBase::GetInputBehaviors() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131656)

Комментарий исходника

```
IInputBehaviorSource
```

<a id="sym-134221"></a>

## FDataflowEditorViewportClientBase::RegisterDelegates

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorViewportClientBase.h, строка 57 · prototype

```
UE_API void FDataflowEditorViewportClientBase::RegisterDelegates()
```

[Разбор связанной реализации](symbols-0132.md#sym-131658)

Комментарий исходника

```
Called from constructor/destructor to manage callbacks when settings change
```

<a id="sym-134222"></a>

## FDataflowEditorViewportClientBase::DeregisterDelegates

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowEditorViewportClientBase.h, строка 58 · prototype

```
UE_API void FDataflowEditorViewportClientBase::DeregisterDelegates()
```

[Разбор связанной реализации](symbols-0132.md#sym-131661)

<a id="sym-134223"></a>

## FGeometryCollectionFacesTreeItem::~FGeometryCollectionFacesTreeItem

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 26 · prototype

```
FGeometryCollectionFacesTreeItem::~FGeometryCollectionFacesTreeItem()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-134224"></a>

## FGeometryCollectionFacesTreeItem::MakeTreeRowWidget

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 27 · prototype

```
TSharedRef<ITableRow> FGeometryCollectionFacesTreeItem::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,bool bIsPinned=false)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-134225"></a>

## FGeometryCollectionFacesTreeItem::GetChildren

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 28 · prototype

```
void FGeometryCollectionFacesTreeItem::GetChildren(FGeometryCollectionFacesTreeItemList & OutChildren)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-134226"></a>

## FGeometryCollectionFacesTreeItem::GetFaceIndex

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 30 · function

```
int32 FGeometryCollectionFacesTreeItem::GetFaceIndex() const
```

AST · строки 30–30

```
30 Возвращает INDEX_NONE
```

<a id="sym-134227"></a>

## FGeometryCollectionFacesTreeItem::GenerateContextMenu

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 32 · prototype

```
void FGeometryCollectionFacesTreeItem::GenerateContextMenu(UToolMenu * Menu,SFacesOutliner & Outliner)
```

[Разбор связанной реализации](symbols-0132.md#sym-131716)

<a id="sym-134228"></a>

## FGeometryCollectionFacesTreeItemGeometry::FGeometryCollectionFacesTreeItemGeometry

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 38 · function

```
FGeometryCollectionFacesTreeItemGeometry::FGeometryCollectionFacesTreeItemGeometry(TSharedPtr<const FManagedArrayCollection> InCollection,int32 InGeoemtryIdx,TSharedPtr<STreeView<FGeometryCollectionFacesTreeItemPtr>> InTreeView)
```

AST · строки 38–44

```
39 Инициализирует — : Collection(InCollection) , GeometryIdx(InGeoemtryIdx) , TreeView(InTreeView)
43 Вызывает RegenerateChildren()
```

<a id="sym-134229"></a>

## FGeometryCollectionFacesTreeItemGeometry::~FGeometryCollectionFacesTreeItemGeometry

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 46 · prototype

```
FGeometryCollectionFacesTreeItemGeometry::~FGeometryCollectionFacesTreeItemGeometry()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-134230"></a>

## FGeometryCollectionFacesTreeItemGeometry::MakeTreeRowWidget

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 49 · prototype

```
TSharedRef<ITableRow> FGeometryCollectionFacesTreeItemGeometry::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,bool bIsPinned=false)
```

[Разбор связанной реализации](symbols-0132.md#sym-131717)

Комментарий исходника

```
FGeometryCollectionFacesTreeItem interface
```

<a id="sym-134231"></a>

## FGeometryCollectionFacesTreeItemGeometry::GetChildren

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 50 · prototype

```
void FGeometryCollectionFacesTreeItemGeometry::GetChildren(FGeometryCollectionFacesTreeItemList & OutChildren)
```

[Разбор связанной реализации](symbols-0132.md#sym-131718)

<a id="sym-134232"></a>

## FGeometryCollectionFacesTreeItemGeometry::GetItemFromFaceIndex

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 52 · prototype

```
FGeometryCollectionFacesTreeItemPtr FGeometryCollectionFacesTreeItemGeometry::GetItemFromFaceIndex(int32 InFaceIndex) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131719)

<a id="sym-134233"></a>

## FGeometryCollectionFacesTreeItemGeometry::GetChildrenForFace

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 54 · prototype

```
void FGeometryCollectionFacesTreeItemGeometry::GetChildrenForFace(FGeometryCollectionFacesTreeItemFace & FaceItem,FGeometryCollectionFacesTreeItemList & OutChildren) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131720)

<a id="sym-134234"></a>

## FGeometryCollectionFacesTreeItemGeometry::HasChildrenForFace

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 55 · prototype

```
bool FGeometryCollectionFacesTreeItemGeometry::HasChildrenForFace(const FGeometryCollectionFacesTreeItemFace & FaceItem) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131721)

<a id="sym-134235"></a>

## FGeometryCollectionFacesTreeItemGeometry::ExpandAll

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 57 · prototype

```
void FGeometryCollectionFacesTreeItemGeometry::ExpandAll()
```

[Разбор связанной реализации](symbols-0132.md#sym-131722)

<a id="sym-134236"></a>

## FGeometryCollectionFacesTreeItemGeometry::RegenerateChildren

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 58 · prototype

```
void FGeometryCollectionFacesTreeItemGeometry::RegenerateChildren()
```

[Разбор связанной реализации](symbols-0132.md#sym-131723)

<a id="sym-134237"></a>

## FGeometryCollectionFacesTreeItemGeometry::RequestTreeRefresh

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 59 · prototype

```
void FGeometryCollectionFacesTreeItemGeometry::RequestTreeRefresh()
```

[Разбор связанной реализации](symbols-0132.md#sym-131724)

<a id="sym-134238"></a>

## FGeometryCollectionFacesTreeItemGeometry::GetCollection

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 61 · function

```
TSharedPtr<const FManagedArrayCollection> FGeometryCollectionFacesTreeItemGeometry::GetCollection()
```

AST · строки 61–61

```
61 Возвращает Collection
```

<a id="sym-134239"></a>

## FGeometryCollectionFacesTreeItemGeometry::IsValid

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 63 · prototype

```
bool FGeometryCollectionFacesTreeItemGeometry::IsValid() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131726)

<a id="sym-134240"></a>

## FGeometryCollectionFacesTreeItemGeometry::Invalidate

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 66 · function

```
void FGeometryCollectionFacesTreeItemGeometry::Invalidate()
```

Выполняет присваивание bInvalidated из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–69

```
68 Записывает в bInvalidated значение true
```

<a id="sym-134241"></a>

## FGeometryCollectionFacesTreeItemGeometry::FilterBoneIndex

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 72 · prototype

```
bool FGeometryCollectionFacesTreeItemGeometry::FilterBoneIndex(int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131725)

<a id="sym-134242"></a>

## FGeometryCollectionFacesTreeItemFace::FGeometryCollectionFacesTreeItemFace

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 91 · function

```
FGeometryCollectionFacesTreeItemFace::FGeometryCollectionFacesTreeItemFace(const int32 InFaceIndex,FGeometryCollectionFacesTreeItemGeometry * InParentCollectionItem)
```

AST · строки 91–95

```
92 Инициализирует — : FaceIndex(InFaceIndex) , ParentCollectionItem(InParentCollectionItem) , ItemColor(FSlateColor::UseForeground())
95 Пустое тело функции.
```

<a id="sym-134243"></a>

## FGeometryCollectionFacesTreeItemFace::MakeTreeRowWidget

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 98 · prototype

```
TSharedRef<ITableRow> FGeometryCollectionFacesTreeItemFace::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,bool bIsPinned=false)
```

[Разбор связанной реализации](symbols-0132.md#sym-131729)

Комментарий исходника

```
FGeometryCollectionFacesTreeItem interface
```

<a id="sym-134244"></a>

## FGeometryCollectionFacesTreeItemFace::MakeIndexColumnWidget

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 99 · prototype

```
TSharedRef<SWidget> FGeometryCollectionFacesTreeItemFace::MakeIndexColumnWidget() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131731)

<a id="sym-134245"></a>

## FGeometryCollectionFacesTreeItemFace::MakeEmptyColumnWidget

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 100 · prototype

```
TSharedRef<SWidget> FGeometryCollectionFacesTreeItemFace::MakeEmptyColumnWidget() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131732)

<a id="sym-134246"></a>

## FGeometryCollectionFacesTreeItemFace::GetChildren

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 102 · prototype

```
void FGeometryCollectionFacesTreeItemFace::GetChildren(FGeometryCollectionFacesTreeItemList & OutChildren)
```

[Разбор связанной реализации](symbols-0132.md#sym-131733)

<a id="sym-134247"></a>

## FGeometryCollectionFacesTreeItemFace::IsValidFace

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 103 · prototype

```
bool FGeometryCollectionFacesTreeItemFace::IsValidFace() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131730)

<a id="sym-134248"></a>

## FGeometryCollectionFacesTreeItemFace::GetFaceIndex

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 104 · function

```
int32 FGeometryCollectionFacesTreeItemFace::GetFaceIndex() const
```

AST · строки 104–104

```
104 Возвращает FaceIndex
```

<a id="sym-134249"></a>

## FGeometryCollectionFacesTreeItemFace::GetItemColor

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 105 · function

```
FSlateColor FGeometryCollectionFacesTreeItemFace::GetItemColor() const
```

AST · строки 105–105

```
105 Возвращает ItemColor
```

<a id="sym-134250"></a>

## FGeometryCollectionFacesTreeItemFace::HasChildren

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 106 · prototype

```
bool FGeometryCollectionFacesTreeItemFace::HasChildren() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131734)

<a id="sym-134251"></a>

## FGeometryCollectionFacesTreeItemFace::GetCollection

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 107 · prototype

```
TSharedPtr<const FManagedArrayCollection> FGeometryCollectionFacesTreeItemFace::GetCollection() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131727)

<a id="sym-134252"></a>

## FGeometryCollectionFacesTreeItemFace::UpdateItemColorFromCollection

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 112 · prototype

```
void FGeometryCollectionFacesTreeItemFace::UpdateItemColorFromCollection()
```

[Разбор связанной реализации](symbols-0132.md#sym-131728)

<a id="sym-134253"></a>

## SFacesOutlinerRow::SLATE_BEGIN_ARGS

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 125 · function

```
SFacesOutlinerRow::SLATE_BEGIN_ARGS(SFacesOutlinerRow)
```

AST · строки 125–125

```
125 Пустое тело функции.
```

<a id="sym-134254"></a>

## SFacesOutlinerRow::SLATE_END_ARGS

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 126 · prototype

```
SFacesOutlinerRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-134255"></a>

## SFacesOutlinerRow::Construct

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 130 · function

```
void SFacesOutlinerRow::Construct(const FArguments & InArgs,TSharedRef<STableViewBase> OwnerTableView,FGeometryCollectionFacesTreeItemFacePtr InItemToEdit)
```

AST · строки 130–137

```
132 Записывает в Item значение InItemToEdit
133 Вызывает SMultiColumnTableRow<FGeometryCollectionFacesTreeItemFacePtr>::Construct( FSuperRowType::FArguments() .Style(&FStarshipCoreStyle::GetCoreStyle().GetWidgetStyle<FTableRowStyle>("TableView.AlternatingRow")) , OwnerTableView)
```

<a id="sym-134256"></a>

## SFacesOutliner::SLATE_BEGIN_ARGS

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 142 · function

```
SFacesOutliner::SLATE_BEGIN_ARGS(SFacesOutliner)
```

AST · строки 142–142

```
142 Пустое тело функции.
```

<a id="sym-134257"></a>

## SFacesOutliner::Construct

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 147 · prototype

```
void SFacesOutliner::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0132.md#sym-131736)

<a id="sym-134258"></a>

## SFacesOutliner::RegenerateItems

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 149 · prototype

```
void SFacesOutliner::RegenerateItems()
```

[Разбор связанной реализации](symbols-0132.md#sym-131738)

<a id="sym-134259"></a>

## SFacesOutliner::RegenerateHeader

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 150 · prototype

```
void SFacesOutliner::RegenerateHeader()
```

[Разбор связанной реализации](symbols-0132.md#sym-131737)

<a id="sym-134260"></a>

## SFacesOutliner::MakeTreeRowWidget

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 152 · prototype

```
TSharedRef<ITableRow> SFacesOutliner::MakeTreeRowWidget(FGeometryCollectionFacesTreeItemPtr InInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0132.md#sym-131739)

<a id="sym-134261"></a>

## SFacesOutliner::OnGeneratePinnedRowWidget

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 153 · prototype

```
TSharedRef<ITableRow> SFacesOutliner::OnGeneratePinnedRowWidget(FGeometryCollectionFacesTreeItemPtr InItem,const TSharedRef<STableViewBase> & InOwnerTable,bool bPinned)
```

[Разбор связанной реализации](symbols-0132.md#sym-131740)

<a id="sym-134262"></a>

## SFacesOutliner::OnGetChildren

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 154 · prototype

```
void SFacesOutliner::OnGetChildren(TSharedPtr<FGeometryCollectionFacesTreeItem> InInfo,TArray<TSharedPtr<FGeometryCollectionFacesTreeItem>> & OutChildren)
```

Реализация для этой записи пока не установлена.

<a id="sym-134263"></a>

## SFacesOutliner::OnOpenContextMenu

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 155 · prototype

```
TSharedPtr<SWidget> SFacesOutliner::OnOpenContextMenu()
```

[Разбор связанной реализации](symbols-0132.md#sym-131742)

<a id="sym-134264"></a>

## SFacesOutliner::UpdateGeometryCollection

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 157 · prototype

```
void SFacesOutliner::UpdateGeometryCollection()
```

[Разбор связанной реализации](symbols-0132.md#sym-131743)

<a id="sym-134265"></a>

## SFacesOutliner::SetCollection

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 158 · prototype

```
void SFacesOutliner::SetCollection(const TSharedPtr<const FManagedArrayCollection> & InCollection)
```

[Разбор связанной реализации](symbols-0132.md#sym-131744)

<a id="sym-134266"></a>

## SFacesOutliner::GetBoneSelectionCount

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 159 · prototype

```
int32 SFacesOutliner::GetBoneSelectionCount() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131747)

<a id="sym-134267"></a>

## SFacesOutliner::ExpandAll

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 161 · prototype

```
void SFacesOutliner::ExpandAll()
```

[Разбор связанной реализации](symbols-0132.md#sym-131745)

<a id="sym-134268"></a>

## SFacesOutliner::ExpandRecursive

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 162 · prototype

```
void SFacesOutliner::ExpandRecursive(TSharedPtr<FGeometryCollectionFacesTreeItem> TreeItem,bool bInExpansionState) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131746)

<a id="sym-134269"></a>

## SFacesOutliner::OnSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowFacesOutlinerWidget.h, строка 165 · prototype

```
void SFacesOutliner::OnSelectionChanged(FGeometryCollectionFacesTreeItemPtr Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0132.md#sym-131748)

<a id="sym-134270"></a>

## SDataflowGraphEditor::SLATE_BEGIN_ARGS

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 53 · function

```
SDataflowGraphEditor::SLATE_BEGIN_ARGS(SDataflowGraphEditor)
```

AST · строки 53–56

```
54 Инициализирует — : _AdditionalCommands(static_cast<FUICommandList*>(nullptr)) , _GraphToEdit(nullptr)
56 Пустое тело функции.
```

<a id="sym-134271"></a>

## SDataflowGraphEditor::SLATE_ARGUMENT

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 58 · prototype

```
SDataflowGraphEditor::SLATE_ARGUMENT(TSharedPtr<FUICommandList>,AdditionalCommands)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-134272"></a>

## SDataflowGraphEditor::SLATE_ARGUMENT

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 61 · prototype

```
SDataflowGraphEditor::SLATE_ARGUMENT(FGraphEditorEvents,GraphEvents)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-134273"></a>

## SDataflowGraphEditor::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 71 · prototype

```
SLATE_END_ARGS () SDataflowGraphEditor::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSelectionChangedMulticast,const FGraphPanelSelectionSet &)
```

Явное объявление · строки 71–71

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSelectionChangedMulticast,const FGraphPanelSelectionSet &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-134274"></a>

## SDataflowGraphEditor::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 74 · prototype

```
SDataflowGraphEditor::DECLARE_MULTICAST_DELEGATE_OneParam(FOnNodeDeletedMulticast,const FGraphPanelSelectionSet &)
```

Явное объявление · строки 74–74

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNodeDeletedMulticast,const FGraphPanelSelectionSet &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-134275"></a>

## SDataflowGraphEditor::~SDataflowGraphEditor

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 77 · prototype

```
UE_API SDataflowGraphEditor::~SDataflowGraphEditor()
```

[Разбор связанной реализации](symbols-0132.md#sym-131786)

<a id="sym-134276"></a>

## SDataflowGraphEditor::OnKeyDown

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 80 · prototype

```
UE_API FReply SDataflowGraphEditor::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0132.md#sym-131809)

Комментарий исходника

```
SWidget overrides
```

<a id="sym-134277"></a>

## SDataflowGraphEditor::OnKeyUp

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 81 · prototype

```
UE_API FReply SDataflowGraphEditor::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0132.md#sym-131812)

<a id="sym-134278"></a>

## SDataflowGraphEditor::OnDragOver

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 82 · prototype

```
UE_API FReply SDataflowGraphEditor::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0132.md#sym-131813)

<a id="sym-134279"></a>

## SDataflowGraphEditor::OnDrop

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 83 · prototype

```
UE_API FReply SDataflowGraphEditor::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0132.md#sym-131814)

<a id="sym-134280"></a>

## SDataflowGraphEditor::IsControlDown

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 84 · prototype

```
UE_API bool SDataflowGraphEditor::IsControlDown() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131810)

<a id="sym-134281"></a>

## SDataflowGraphEditor::IsAltDown

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 85 · prototype

```
UE_API bool SDataflowGraphEditor::IsAltDown() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131811)

<a id="sym-134282"></a>

## SDataflowGraphEditor::Construct

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 91 · prototype

```
UE_API void SDataflowGraphEditor::Construct(const FArguments & InArgs,UObject * AssetOwner)
```

[Разбор связанной реализации](symbols-0132.md#sym-131783)

<a id="sym-134283"></a>

## SDataflowGraphEditor::IsEditable

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 94 · prototype

```
UE_API bool SDataflowGraphEditor::IsEditable() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131788)

Комментарий исходника

```
return whether or not the graph is editable
```

<a id="sym-134284"></a>

## SDataflowGraphEditor::EvaluateNode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 97 · prototype

```
UE_API void SDataflowGraphEditor::EvaluateNode()
```

[Разбор связанной реализации](symbols-0132.md#sym-131798)

<a id="sym-134285"></a>

## SDataflowGraphEditor::FreezeNodes

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 100 · prototype

```
UE_API void SDataflowGraphEditor::FreezeNodes()
```

[Разбор связанной реализации](symbols-0132.md#sym-131800)

<a id="sym-134286"></a>

## SDataflowGraphEditor::UnfreezeNodes

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 103 · prototype

```
UE_API void SDataflowGraphEditor::UnfreezeNodes()
```

[Разбор связанной реализации](symbols-0132.md#sym-131801)

<a id="sym-134287"></a>

## SDataflowGraphEditor::DeleteNode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 106 · prototype

```
UE_API void SDataflowGraphEditor::DeleteNode()
```

[Разбор связанной реализации](symbols-0132.md#sym-131802)

<a id="sym-134288"></a>

## SDataflowGraphEditor::OnSelectedNodesChanged

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 109 · prototype

```
UE_API void SDataflowGraphEditor::OnSelectedNodesChanged(const TSet<UObject * > & NewSelection)
```

[Разбор связанной реализации](symbols-0132.md#sym-131807)

<a id="sym-134289"></a>

## SDataflowGraphEditor::CreateComment

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 112 · prototype

```
UE_API void SDataflowGraphEditor::CreateComment()
```

[Разбор связанной реализации](symbols-0132.md#sym-131815)

<a id="sym-134290"></a>

## SDataflowGraphEditor::AlignTop

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 115 · prototype

```
UE_API void SDataflowGraphEditor::AlignTop()
```

[Разбор связанной реализации](symbols-0132.md#sym-131816)

<a id="sym-134291"></a>

## SDataflowGraphEditor::AlignMiddle

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 118 · prototype

```
UE_API void SDataflowGraphEditor::AlignMiddle()
```

[Разбор связанной реализации](symbols-0132.md#sym-131817)

<a id="sym-134292"></a>

## SDataflowGraphEditor::AlignBottom

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 121 · prototype

```
UE_API void SDataflowGraphEditor::AlignBottom()
```

[Разбор связанной реализации](symbols-0132.md#sym-131818)

<a id="sym-134293"></a>

## SDataflowGraphEditor::AlignLeft

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 124 · prototype

```
UE_API void SDataflowGraphEditor::AlignLeft()
```

[Разбор связанной реализации](symbols-0132.md#sym-131819)

<a id="sym-134294"></a>

## SDataflowGraphEditor::AlignCenter

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 127 · prototype

```
UE_API void SDataflowGraphEditor::AlignCenter()
```

[Разбор связанной реализации](symbols-0132.md#sym-131820)

<a id="sym-134295"></a>

## SDataflowGraphEditor::AlignRight

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 130 · prototype

```
UE_API void SDataflowGraphEditor::AlignRight()
```

[Разбор связанной реализации](symbols-0132.md#sym-131821)

<a id="sym-134296"></a>

## SDataflowGraphEditor::StraightenConnections

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 133 · prototype

```
UE_API void SDataflowGraphEditor::StraightenConnections()
```

[Разбор связанной реализации](symbols-0132.md#sym-131822)

<a id="sym-134297"></a>

## SDataflowGraphEditor::DistributeHorizontally

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 136 · prototype

```
UE_API void SDataflowGraphEditor::DistributeHorizontally()
```

[Разбор связанной реализации](symbols-0132.md#sym-131823)

<a id="sym-134298"></a>

## SDataflowGraphEditor::DistributeVertically

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 139 · prototype

```
UE_API void SDataflowGraphEditor::DistributeVertically()
```

[Разбор связанной реализации](symbols-0132.md#sym-131824)

<a id="sym-134299"></a>

## SDataflowGraphEditor::ToggleEnabledState

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 142 · prototype

```
UE_API void SDataflowGraphEditor::ToggleEnabledState()
```

[Разбор связанной реализации](symbols-0132.md#sym-131825)

<a id="sym-134300"></a>

## SDataflowGraphEditor::DuplicateSelectedNodes

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 145 · prototype

```
UE_API void SDataflowGraphEditor::DuplicateSelectedNodes()
```

[Разбор связанной реализации](symbols-0132.md#sym-131830)

<a id="sym-134301"></a>

## SDataflowGraphEditor::ZoomToFitGraph

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 148 · prototype

```
UE_API void SDataflowGraphEditor::ZoomToFitGraph()
```

[Разбор связанной реализации](symbols-0132.md#sym-131831)

<a id="sym-134302"></a>

## SDataflowGraphEditor::CopySelectedNodes

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 151 · prototype

```
UE_API void SDataflowGraphEditor::CopySelectedNodes()
```

[Разбор связанной реализации](symbols-0132.md#sym-131834)

<a id="sym-134303"></a>

## SDataflowGraphEditor::CutSelectedNodes

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 154 · prototype

```
UE_API void SDataflowGraphEditor::CutSelectedNodes()
```

[Разбор связанной реализации](symbols-0132.md#sym-131835)

<a id="sym-134304"></a>

## SDataflowGraphEditor::PasteSelectedNodes

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 157 · prototype

```
UE_API void SDataflowGraphEditor::PasteSelectedNodes()
```

[Разбор связанной реализации](symbols-0132.md#sym-131836)

<a id="sym-134305"></a>

## SDataflowGraphEditor::RenameNode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 160 · prototype

```
UE_API void SDataflowGraphEditor::RenameNode()
```

[Разбор связанной реализации](symbols-0132.md#sym-131803)

<a id="sym-134306"></a>

## SDataflowGraphEditor::CanRenameNode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 161 · prototype

```
UE_API bool SDataflowGraphEditor::CanRenameNode() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131804)

<a id="sym-134307"></a>

## SDataflowGraphEditor::AddNewVariable

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 164 · prototype

```
UE_API void SDataflowGraphEditor::AddNewVariable() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131805)

Комментарий исходника

```
Add a new variable for this dataflow graph
```

<a id="sym-134308"></a>

## SDataflowGraphEditor::AddNewSubGraph

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 167 · prototype

```
UE_API void SDataflowGraphEditor::AddNewSubGraph() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131806)

Комментарий исходника

```
Add a new SubGraph for this dataflow graph
```

<a id="sym-134309"></a>

## SDataflowGraphEditor::GetGraphEditor

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 169 · function

```
SGraphEditor * SDataflowGraphEditor::GetGraphEditor()
```

AST · строки 169–169

```
169 Возвращает (SGraphEditor*)this
```

<a id="sym-134310"></a>

## SDataflowGraphEditor::AddReferencedObjects

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 172 · prototype

```
UE_API void SDataflowGraphEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0132.md#sym-131833)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-134311"></a>

## SDataflowGraphEditor::GetReferencerName

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 173 · function

```
FString SDataflowGraphEditor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SDataflowGraphEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–173

```
173 Возвращает TEXT("SDataflowGraphEditor")
```

<a id="sym-134312"></a>

## SDataflowGraphEditor::GetDataflowContext

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 176 · prototype

```
UE_API TSharedPtr<UE::Dataflow::FContext> SDataflowGraphEditor::GetDataflowContext() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131793)

Комментарий исходника

```
~ Begin FDataflowSEditorInterface
```

<a id="sym-134313"></a>

## SDataflowGraphEditor::OnRenderToggleChanged

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 177 · prototype

```
UE_API void SDataflowGraphEditor::OnRenderToggleChanged(UDataflowEdNode * UpdatedEdNode) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131795)

<a id="sym-134314"></a>

## SDataflowGraphEditor::GetMessageText

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 178 · prototype

```
UE_API FText SDataflowGraphEditor::GetMessageText(const UDataflowEdNode & Node) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131796)

<a id="sym-134315"></a>

## SDataflowGraphEditor::GetMessageMaxSeverity

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 179 · prototype

```
UE_API EMessageSeverity::Type SDataflowGraphEditor::GetMessageMaxSeverity(const UDataflowEdNode & Node) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131797)

<a id="sym-134316"></a>

## SDataflowGraphEditor::GetCommands

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 182 · function

```
const TSharedPtr<FUICommandList> SDataflowGraphEditor::GetCommands() const
```

AST · строки 182–182

```
182 Возвращает GraphEditorCommands
```

<a id="sym-134317"></a>

## SDataflowGraphEditor::GetSelectedGraphEditor

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 185 · function

```
const TWeakPtr<SDataflowGraphEditor> & SDataflowGraphEditor::GetSelectedGraphEditor()
```

Границы Ctags · строки 185–185

```
185 Возвращает SelectedGraphEditor
```

<a id="sym-134318"></a>

## SDataflowGraphEditor::GetLastActionMenuGraphEditor

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 187 · function

```
const TWeakPtr<SDataflowGraphEditor> & SDataflowGraphEditor::GetLastActionMenuGraphEditor()
```

Границы Ctags · строки 187–187

```
187 Возвращает LastActionMenuGraphEditor
```

<a id="sym-134319"></a>

## SDataflowGraphEditor::GetFilterActionMenyByAssetType

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 189 · function

```
bool SDataflowGraphEditor::GetFilterActionMenyByAssetType() const
```

AST · строки 189–189

```
189 Возвращает bFilterActionMenyByAssetType
```

<a id="sym-134320"></a>

## SDataflowGraphEditor::SetLogMessageStorage

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 191 · prototype

```
void SDataflowGraphEditor::SetLogMessageStorage(TSharedPtr<UE::Dataflow::Private::FLogMessageStorage> InLogMessages)
```

[Разбор связанной реализации](symbols-0132.md#sym-131787)

<a id="sym-134321"></a>

## SDataflowGraphEditor::OnAddOptionPin

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 195 · prototype

```
UE_API void SDataflowGraphEditor::OnAddOptionPin()
```

[Разбор связанной реализации](symbols-0132.md#sym-131826)

Комментарий исходника

```
Add an additional option pin to all selected Dataflow nodes for those that overrides the AddPin function.
```

<a id="sym-134322"></a>

## SDataflowGraphEditor::CanAddOptionPin

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 197 · prototype

```
UE_API bool SDataflowGraphEditor::CanAddOptionPin() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131827)

Комментарий исходника

```
Return whether all currently selected Dataflow nodes can execute the AddPin function.
```

<a id="sym-134323"></a>

## SDataflowGraphEditor::OnRemoveOptionPin

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 200 · prototype

```
UE_API void SDataflowGraphEditor::OnRemoveOptionPin()
```

[Разбор связанной реализации](symbols-0132.md#sym-131828)

Комментарий исходника

```
Remove an option pin from all selected Dataflow nodes for those that overrides the RemovePin function.
```

<a id="sym-134324"></a>

## SDataflowGraphEditor::CanRemoveOptionPin

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 202 · prototype

```
UE_API bool SDataflowGraphEditor::CanRemoveOptionPin() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131829)

Комментарий исходника

```
Return whether all currently selected Dataflow nodes can execute the RemovePin function.
```

<a id="sym-134325"></a>

## SDataflowGraphEditor::OnStartWatchingPin

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 204 · prototype

```
UE_API void SDataflowGraphEditor::OnStartWatchingPin()
```

[Разбор связанной реализации](symbols-0132.md#sym-131837)

<a id="sym-134326"></a>

## SDataflowGraphEditor::CanStartWatchingPin

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 205 · prototype

```
UE_API bool SDataflowGraphEditor::CanStartWatchingPin() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131838)

<a id="sym-134327"></a>

## SDataflowGraphEditor::OnStopWatchingPin

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 206 · prototype

```
UE_API void SDataflowGraphEditor::OnStopWatchingPin()
```

[Разбор связанной реализации](symbols-0132.md#sym-131839)

<a id="sym-134328"></a>

## SDataflowGraphEditor::CanStopWatchingPin

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 207 · prototype

```
UE_API bool SDataflowGraphEditor::CanStopWatchingPin() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131840)

<a id="sym-134329"></a>

## SDataflowGraphEditor::OnPromoteToVariable

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 208 · prototype

```
UE_API void SDataflowGraphEditor::OnPromoteToVariable()
```

[Разбор связанной реализации](symbols-0132.md#sym-131841)

<a id="sym-134330"></a>

## SDataflowGraphEditor::CanPromoteToVariable

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 209 · prototype

```
UE_API bool SDataflowGraphEditor::CanPromoteToVariable() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131842)

<a id="sym-134331"></a>

## SDataflowGraphEditor::GetPinVisibility

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 211 · prototype

```
UE_API bool SDataflowGraphEditor::GetPinVisibility(SGraphEditor::EPinVisibility InVisibility) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131832)

<a id="sym-134332"></a>

## SDataflowGraphEditor::InitGraphEditorMessageBar

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 214 · prototype

```
UE_API void SDataflowGraphEditor::InitGraphEditorMessageBar()
```

[Разбор связанной реализации](symbols-0132.md#sym-131843)

Комментарий исходника

```
Create a widget to display an overlaid message in the graph editor panel
```

<a id="sym-134333"></a>

## SDataflowGraphEditor::InitEvaluationProgressBar

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 217 · prototype

```
UE_API void SDataflowGraphEditor::InitEvaluationProgressBar()
```

[Разбор связанной реализации](symbols-0132.md#sym-131846)

Комментарий исходника

```
Create a widget to display the progress of the evaluation of the graph
```

<a id="sym-134334"></a>

## SDataflowGraphEditor::GetGraphEditorOverlayText

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 220 · prototype

```
UE_API FText SDataflowGraphEditor::GetGraphEditorOverlayText() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131851)

Комментарий исходника

```
Text for overlay message in graph editor panel
```

<a id="sym-134335"></a>

## SDataflowGraphEditor::GetDataflowAsset

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 223 · prototype

```
UE_API UDataflow * SDataflowGraphEditor::GetDataflowAsset() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131794)

Комментарий исходника

```
get the dataflow asset from the edGraph being edited
```

<a id="sym-134336"></a>

## SDataflowGraphEditor::OnCreateActionMenu

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 229 · prototype

```
UE_API FActionMenuContent SDataflowGraphEditor::OnCreateActionMenu(UEdGraph * Graph,const FVector2f & Position,const TArray<UEdGraphPin * > & DraggedPins,bool bAutoExpandActionMenu,SGraphEditor::FActionMenuClosed OnClosed)
```

[Разбор связанной реализации](symbols-0132.md#sym-131789)

<a id="sym-134337"></a>

## SDataflowGraphEditor::OnActionMenuFilterByAssetTypeChanged

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 230 · prototype

```
UE_API void SDataflowGraphEditor::OnActionMenuFilterByAssetTypeChanged(ECheckBoxState NewState,const TWeakPtr<SGraphEditorActionMenu> WeakActionMenu)
```

[Разбор связанной реализации](symbols-0132.md#sym-131791)

<a id="sym-134338"></a>

## SDataflowGraphEditor::IsActionMenuFilterByAssetTypeChecked

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphEditor.h, строка 231 · prototype

```
UE_API ECheckBoxState SDataflowGraphEditor::IsActionMenuFilterByAssetTypeChecked() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131792)

<a id="sym-134339"></a>

## FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode::GENERATED_USTRUCT_BODY

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 40 · prototype

```
FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-134340"></a>

## FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode::FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 43 · function

```
FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode::FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode()
```

AST · строки 43–43

```
43 Инициализирует — : FEdGraphSchemaAction()
43 Пустое тело функции.
```

<a id="sym-134341"></a>

## FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode::FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 45 · prototype

```
FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode::FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode(const FName & InName,const FName & InType,FText InNodeCategory,FText InMenuDesc,FText InToolTip,FText InKeywords,FName InIconName)
```

[Разбор связанной реализации](symbols-0132.md#sym-131853)

<a id="sym-134342"></a>

## FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode::FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 46 · prototype

```
FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode::FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode(const FName & InName,const FName & InType,FText InNodeCategory,FText InMenuDesc,FText InToolTip,FText InKeywords,const FSlateIcon & InIcon)
```

[Разбор связанной реализации](symbols-0132.md#sym-131854)

<a id="sym-134343"></a>

## FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode::CreateAction

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 48 · prototype

```
UE_API TSharedPtr<FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode> FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode::CreateAction(const UEdGraph * ParentGraph,const FName & NodeTypeName,const FName & InOverrideNodeName=NAME_None)
```

[Разбор связанной реализации](symbols-0132.md#sym-131852)

<a id="sym-134344"></a>

## FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode::PerformAction

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 51 · prototype

```
UE_API UEdGraphNode * FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0132.md#sym-131855)

<a id="sym-134345"></a>

## FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode::GetPaletteIcon

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 53 · prototype

```
FSlateBrush const * FAssetSchemaAction_Dataflow_CreateNode_DataflowEdNode::GetPaletteIcon() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131856)

<a id="sym-134346"></a>

## FEdGraphSchemaAction_DataflowVariable::FEdGraphSchemaAction_DataflowVariable

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 70 · prototype

```
FEdGraphSchemaAction_DataflowVariable::FEdGraphSchemaAction_DataflowVariable()
```

[Разбор связанной реализации](symbols-0132.md#sym-131857)

<a id="sym-134347"></a>

## FEdGraphSchemaAction_DataflowVariable::FEdGraphSchemaAction_DataflowVariable

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 72 · prototype

```
FEdGraphSchemaAction_DataflowVariable::FEdGraphSchemaAction_DataflowVariable(UDataflow * InDataflowAsset,const FPropertyBagPropertyDesc & PropertyDesc)
```

[Разбор связанной реализации](symbols-0132.md#sym-131858)

<a id="sym-134348"></a>

## FEdGraphSchemaAction_DataflowVariable::StaticGetTypeId

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 75 · function

```
FName FEdGraphSchemaAction_DataflowVariable::StaticGetTypeId()
```

AST · строки 75–75

```
75 Объявляет — static FName Type("FEdGraphSchemaAction_DataflowVariable");
75 Возвращает Type
```

<a id="sym-134349"></a>

## FEdGraphSchemaAction_DataflowVariable::GetTypeId

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 76 · function

```
FName FEdGraphSchemaAction_DataflowVariable::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает StaticGetTypeId()
```

<a id="sym-134350"></a>

## FEdGraphSchemaAction_DataflowVariable::GetVariableName

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 78 · function

```
const FString & FEdGraphSchemaAction_DataflowVariable::GetVariableName() const
```

Границы Ctags · строки 78–81

```
80 Возвращает VariableName
```

<a id="sym-134351"></a>

## FEdGraphSchemaAction_DataflowVariable::GetFullVariableName

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 83 · function

```
FName FEdGraphSchemaAction_DataflowVariable::GetFullVariableName() const
```

AST · строки 83–86

```
85 Возвращает FullVariableName
```

<a id="sym-134352"></a>

## FEdGraphSchemaAction_DataflowVariable::GetVariableType

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 88 · function

```
const FEdGraphPinType & FEdGraphSchemaAction_DataflowVariable::GetVariableType() const
```

Границы Ctags · строки 88–91

```
90 Возвращает VariableType
```

<a id="sym-134353"></a>

## FEdGraphSchemaAction_DataflowVariable::IsAVariable

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 94 · function

```
bool FEdGraphSchemaAction_DataflowVariable::IsAVariable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 94–94

```
94 Возвращает true
```

<a id="sym-134354"></a>

## FEdGraphSchemaAction_DataflowVariable::PerformAction

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 95 · prototype

```
UEdGraphNode * FEdGraphSchemaAction_DataflowVariable::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0132.md#sym-131868)

<a id="sym-134355"></a>

## FEdGraphSchemaAction_DataflowVariable::CanRenameItem

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 98 · prototype

```
bool FEdGraphSchemaAction_DataflowVariable::CanRenameItem(FText NewName) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131861)

<a id="sym-134356"></a>

## FEdGraphSchemaAction_DataflowVariable::RenameItem

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 99 · prototype

```
void FEdGraphSchemaAction_DataflowVariable::RenameItem(FText NewName)
```

[Разбор связанной реализации](symbols-0132.md#sym-131862)

<a id="sym-134357"></a>

## FEdGraphSchemaAction_DataflowVariable::SetVariableType

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 100 · prototype

```
void FEdGraphSchemaAction_DataflowVariable::SetVariableType(const FEdGraphPinType & PinType)
```

[Разбор связанной реализации](symbols-0132.md#sym-131865)

<a id="sym-134358"></a>

## FEdGraphSchemaAction_DataflowVariable::CopyItemToClipboard

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 102 · prototype

```
void FEdGraphSchemaAction_DataflowVariable::CopyItemToClipboard()
```

[Разбор связанной реализации](symbols-0132.md#sym-131863)

<a id="sym-134359"></a>

## FEdGraphSchemaAction_DataflowVariable::PasteItemFromClipboard

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 103 · prototype

```
void FEdGraphSchemaAction_DataflowVariable::PasteItemFromClipboard()
```

[Разбор связанной реализации](symbols-0132.md#sym-131864)

<a id="sym-134360"></a>

## FEdGraphSchemaAction_DataflowVariable::DeleteItem

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 104 · prototype

```
void FEdGraphSchemaAction_DataflowVariable::DeleteItem()
```

[Разбор связанной реализации](symbols-0132.md#sym-131866)

<a id="sym-134361"></a>

## FEdGraphSchemaAction_DataflowVariable::DuplicateItem

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 105 · prototype

```
void FEdGraphSchemaAction_DataflowVariable::DuplicateItem()
```

[Разбор связанной реализации](symbols-0132.md#sym-131867)

<a id="sym-134362"></a>

## FEdGraphSchemaAction_DataflowVariable::CategoryFromFullName

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 108 · prototype

```
FString FEdGraphSchemaAction_DataflowVariable::CategoryFromFullName(FName FullName)
```

[Разбор связанной реализации](symbols-0132.md#sym-131859)

<a id="sym-134363"></a>

## FEdGraphSchemaAction_DataflowVariable::NameFromFullName

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 109 · prototype

```
FString FEdGraphSchemaAction_DataflowVariable::NameFromFullName(FName FullName)
```

[Разбор связанной реализации](symbols-0132.md#sym-131860)

<a id="sym-134364"></a>

## FGraphSchemaActionDragDropAction_DataflowVariable::DRAG_DROP_OPERATOR_TYPE

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 147 · prototype

```
FGraphSchemaActionDragDropAction_DataflowVariable::DRAG_DROP_OPERATOR_TYPE(FGraphSchemaActionDragDropAction_DataflowVariable,FGraphSchemaActionDragDropAction)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-134365"></a>

## FGraphSchemaActionDragDropAction_DataflowVariable::FGraphSchemaActionDragDropAction_DataflowVariable

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 152 · prototype

```
FGraphSchemaActionDragDropAction_DataflowVariable::FGraphSchemaActionDragDropAction_DataflowVariable()
```

[Разбор связанной реализации](symbols-0132.md#sym-131869)

<a id="sym-134366"></a>

## FEdGraphSchemaAction_DataflowSubGraph::FEdGraphSchemaAction_DataflowSubGraph

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 170 · prototype

```
FEdGraphSchemaAction_DataflowSubGraph::FEdGraphSchemaAction_DataflowSubGraph()
```

[Разбор связанной реализации](symbols-0132.md#sym-131871)

<a id="sym-134367"></a>

## FEdGraphSchemaAction_DataflowSubGraph::FEdGraphSchemaAction_DataflowSubGraph

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 172 · prototype

```
FEdGraphSchemaAction_DataflowSubGraph::FEdGraphSchemaAction_DataflowSubGraph(UDataflow * InDataflowAsset,const FGuid & InSubGraphGuid)
```

[Разбор связанной реализации](symbols-0132.md#sym-131872)

<a id="sym-134368"></a>

## FEdGraphSchemaAction_DataflowSubGraph::StaticGetTypeId

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 175 · function

```
FName FEdGraphSchemaAction_DataflowSubGraph::StaticGetTypeId()
```

AST · строки 175–175

```
175 Объявляет — static FName Type("FEdGraphSchemaAction_DataflowSubGraph");
175 Возвращает Type
```

<a id="sym-134369"></a>

## FEdGraphSchemaAction_DataflowSubGraph::GetTypeId

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 176 · function

```
FName FEdGraphSchemaAction_DataflowSubGraph::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–176

```
176 Возвращает StaticGetTypeId()
```

<a id="sym-134370"></a>

## FEdGraphSchemaAction_DataflowSubGraph::GetSubGraphName

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 178 · prototype

```
const FName FEdGraphSchemaAction_DataflowSubGraph::GetSubGraphName() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131873)

<a id="sym-134371"></a>

## FEdGraphSchemaAction_DataflowSubGraph::IsForEachSubGraph

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 179 · prototype

```
bool FEdGraphSchemaAction_DataflowSubGraph::IsForEachSubGraph() const
```

[Разбор связанной реализации](symbols-0132.md#sym-131874)

<a id="sym-134372"></a>

## FEdGraphSchemaAction_DataflowSubGraph::SetForEachSubGraph

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 180 · prototype

```
void FEdGraphSchemaAction_DataflowSubGraph::SetForEachSubGraph(bool bValue)
```

[Разбор связанной реализации](symbols-0132.md#sym-131875)

<a id="sym-134373"></a>

## FEdGraphSchemaAction_DataflowSubGraph::IsAVariable

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 183 · function

```
bool FEdGraphSchemaAction_DataflowSubGraph::IsAVariable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 183–183

```
183 Возвращает false
```

<a id="sym-134374"></a>

## FEdGraphSchemaAction_DataflowSubGraph::PerformAction

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 184 · prototype

```
UEdGraphNode * FEdGraphSchemaAction_DataflowSubGraph::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0132.md#sym-131876)

<a id="sym-134375"></a>

## FEdGraphSchemaAction_DataflowSubGraph::CanRenameItem

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 187 · prototype

```
bool FEdGraphSchemaAction_DataflowSubGraph::CanRenameItem(FText NewName) const
```

[Разбор связанной реализации](symbols-0132.md#sym-131877)

<a id="sym-134376"></a>

## FEdGraphSchemaAction_DataflowSubGraph::RenameItem

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 188 · prototype

```
void FEdGraphSchemaAction_DataflowSubGraph::RenameItem(FText NewName)
```

[Разбор связанной реализации](symbols-0132.md#sym-131878)

<a id="sym-134377"></a>

## FEdGraphSchemaAction_DataflowSubGraph::CopyItemToClipboard

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 190 · prototype

```
void FEdGraphSchemaAction_DataflowSubGraph::CopyItemToClipboard()
```

[Разбор связанной реализации](symbols-0132.md#sym-131879)

<a id="sym-134378"></a>

## FEdGraphSchemaAction_DataflowSubGraph::PasteItemFromClipboard

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 191 · prototype

```
void FEdGraphSchemaAction_DataflowSubGraph::PasteItemFromClipboard()
```

[Разбор связанной реализации](symbols-0132.md#sym-131880)

<a id="sym-134379"></a>

## FEdGraphSchemaAction_DataflowSubGraph::DeleteItem

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 192 · prototype

```
void FEdGraphSchemaAction_DataflowSubGraph::DeleteItem()
```

[Разбор связанной реализации](symbols-0132.md#sym-131881)

<a id="sym-134380"></a>

## FEdGraphSchemaAction_DataflowSubGraph::DuplicateItem

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 193 · prototype

```
void FEdGraphSchemaAction_DataflowSubGraph::DuplicateItem()
```

[Разбор связанной реализации](symbols-0132.md#sym-131882)

<a id="sym-134381"></a>

## FGraphSchemaActionDragDropAction_DataflowSubGraph::DRAG_DROP_OPERATOR_TYPE

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 212 · prototype

```
FGraphSchemaActionDragDropAction_DataflowSubGraph::DRAG_DROP_OPERATOR_TYPE(FGraphSchemaActionDragDropAction_DataflowSubGraph,FGraphSchemaActionDragDropAction)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-134382"></a>

## FGraphSchemaActionDragDropAction_DataflowSubGraph::FGraphSchemaActionDragDropAction_DataflowSubGraph

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowGraphSchemaAction.h, строка 217 · prototype

```
FGraphSchemaActionDragDropAction_DataflowSubGraph::FGraphSchemaActionDragDropAction_DataflowSubGraph()
```

[Разбор связанной реализации](symbols-0132.md#sym-131883)

<a id="sym-134383"></a>

## FDataflowVariableOverridesDetails::MakeInstance

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowInstanceDetails.h, строка 20 · prototype

```
TSharedRef<IPropertyTypeCustomization> FDataflowVariableOverridesDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0132.md#sym-131894)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-134384"></a>

## FDataflowVariableOverridesDetails::CustomizeHeader

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowInstanceDetails.h, строка 23 · prototype

```
void FDataflowVariableOverridesDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0132.md#sym-131895)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-134385"></a>

## FDataflowVariableOverridesDetails::CustomizeChildren

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowInstanceDetails.h, строка 24 · prototype

```
void FDataflowVariableOverridesDetails::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & InChildrenBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0132.md#sym-131896)

<a id="sym-134386"></a>

## FDataflowInstanceDetailCustomization::FDataflowInstanceDetailCustomization

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowInstanceDetails.h, строка 31 · prototype

```
FDataflowInstanceDetailCustomization::FDataflowInstanceDetailCustomization(bool bOnlyShowVariableOverrides)
```

[Разбор связанной реализации](symbols-0132.md#sym-131897)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-134387"></a>

## FDataflowInstanceDetailCustomization::CustomizeDetails

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowInstanceDetails.h, строка 34 · prototype

```
void FDataflowInstanceDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0132.md#sym-131898)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-134388"></a>

## UE::Dataflow::IDataflowNodeDetailExtension::~IDataflowNodeDetailExtension

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowNodeDetailExtension.h, строка 17 · prototype

```
UE::Dataflow::IDataflowNodeDetailExtension::~IDataflowNodeDetailExtension()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-134389"></a>

## UE::Dataflow::IDataflowNodeDetailExtension::GetName

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowNodeDetailExtension.h, строка 19 · prototype

```
FName UE::Dataflow::IDataflowNodeDetailExtension::GetName() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-134390"></a>

## UE::Dataflow::FDataflowNodeDetailExtensionRegistry::GetInstance

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowNodeDetailExtension.h, строка 31 · prototype

```
FDataflowNodeDetailExtensionRegistry & UE::Dataflow::FDataflowNodeDetailExtensionRegistry::GetInstance()
```

[Разбор связанной реализации](symbols-0133.md#sym-132044)

Комментарий исходника

```
FLazySingleton
```

<a id="sym-134391"></a>

## UE::Dataflow::FDataflowNodeDetailExtensionRegistry::TearDown

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowNodeDetailExtension.h, строка 32 · prototype

```
void UE::Dataflow::FDataflowNodeDetailExtensionRegistry::TearDown()
```

[Разбор связанной реализации](symbols-0133.md#sym-132045)

<a id="sym-134392"></a>

## UE::Dataflow::FDataflowNodeDetailExtensionRegistry::RegisterExtension

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowNodeDetailExtension.h, строка 34 · prototype

```
void UE::Dataflow::FDataflowNodeDetailExtensionRegistry::RegisterExtension(TUniquePtr<IDataflowNodeDetailExtension> && Extension)
```

[Разбор связанной реализации](symbols-0133.md#sym-132046)

<a id="sym-134393"></a>

## UE::Dataflow::FDataflowNodeDetailExtensionRegistry::DeregisterExtension

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowNodeDetailExtension.h, строка 35 · prototype

```
void UE::Dataflow::FDataflowNodeDetailExtensionRegistry::DeregisterExtension(const FName & ExtensionName)
```

[Разбор связанной реализации](symbols-0133.md#sym-132047)

<a id="sym-134394"></a>

## UE::Dataflow::FDataflowNodeDetailExtensionRegistry::IsPropertyExtendable

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowNodeDetailExtension.h, строка 38 · prototype

```
bool UE::Dataflow::FDataflowNodeDetailExtensionRegistry::IsPropertyExtendable(const UClass * InObjectClass,const IPropertyHandle & PropertyHandle) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132048)

Комментарий исходника

```
These methods aggregate calls on the registered extensions.
```

<a id="sym-134395"></a>

## UE::Dataflow::FDataflowNodeDetailExtensionRegistry::ExtendWidgetRow

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowNodeDetailExtension.h, строка 39 · prototype

```
void UE::Dataflow::FDataflowNodeDetailExtensionRegistry::ExtendWidgetRow(FDetailWidgetRow & InWidgetRow,const IDetailLayoutBuilder & InDetailBuilder,const UClass * InObjectClass,TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-0133.md#sym-132049)

<a id="sym-134396"></a>

## UE::Dataflow::FDataflowNodeDetailExtensionHandler::IsPropertyExtendable

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowNodeDetailExtension.h, строка 54 · prototype

```
bool UE::Dataflow::FDataflowNodeDetailExtensionHandler::IsPropertyExtendable(const UClass * InObjectClass,const IPropertyHandle & PropertyHandle) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132050)

Комментарий исходника

```
IDetailPropertyExtensionHandler
```

<a id="sym-134397"></a>

## UE::Dataflow::FDataflowNodeDetailExtensionHandler::ExtendWidgetRow

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowNodeDetailExtension.h, строка 55 · prototype

```
void UE::Dataflow::FDataflowNodeDetailExtensionHandler::ExtendWidgetRow(FDetailWidgetRow & InWidgetRow,const IDetailLayoutBuilder & InDetailBuilder,const UClass * InObjectClass,TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-0133.md#sym-132051)

<a id="sym-134398"></a>

## UE::Dataflow::FGraphRenderingState::FGraphRenderingState

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingFactory.h, строка 24 · function

```
UE::Dataflow::FGraphRenderingState::FGraphRenderingState(const FGuid InGuid,const FDataflowNode * InNode,const FRenderingParameter & InParameters,UE::Dataflow::FContext & InContext,const UE::Dataflow::IDataflowConstructionViewMode & ViewMode,const bool bInEvaluateOutputs=true)
```

AST · строки 24–34

```
26 Инициализирует — : NodeGuid(InGuid) , Node(InNode) , RenderName(InParameters.Name) , RenderType(InParameters.Type) , RenderOutputs(InParameters.Outputs) , Context(InContext) , ViewMode(ViewMode) , bEvaluateOutputs(bInEvaluateOutputs)
34 Пустое тело функции.
```

<a id="sym-134399"></a>

## UE::Dataflow::FGraphRenderingState::GetGuid

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingFactory.h, строка 36 · function

```
const FGuid & UE::Dataflow::FGraphRenderingState::GetGuid() const
```

Границы Ctags · строки 36–36

```
36 Возвращает NodeGuid
```

<a id="sym-134400"></a>

## UE::Dataflow::FGraphRenderingState::GetNodeName

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingFactory.h, строка 37 · function

```
FName UE::Dataflow::FGraphRenderingState::GetNodeName() const
```

AST · строки 37–37

```
37 Возвращает Node?Node->GetName():FName()
```

<a id="sym-134401"></a>

## UE::Dataflow::FGraphRenderingState::GetRenderKey

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingFactory.h, строка 38 · function

```
FRenderKey UE::Dataflow::FGraphRenderingState::GetRenderKey() const
```

AST · строки 38–38

```
38 Возвращает { RenderName,RenderType }
```

<a id="sym-134402"></a>

## UE::Dataflow::FGraphRenderingState::GetRenderOutputs

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingFactory.h, строка 39 · function

```
const TArray<FName> & UE::Dataflow::FGraphRenderingState::GetRenderOutputs() const
```

Границы Ctags · строки 39–39

```
39 Возвращает RenderOutputs
```

<a id="sym-134403"></a>

## UE::Dataflow::FGraphRenderingState::GetValue

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingFactory.h, строка 42 · function

```
const T & UE::Dataflow::FGraphRenderingState::GetValue(FName OutputName,const T & Default) const
```

Границы Ctags · строки 42–56

```
44 Если (Node)
46   Если (const FDataflowOutput* Output = Node->FindOutput(OutputName))
48     Если (Context.IsThreaded() || !bEvaluateOutputs)
50       Возвращает Output->ReadValue<T>(Context, Default)
52     Возвращает Output->GetValue<T>(Context, Default)
55 Возвращает Default
```

<a id="sym-134404"></a>

## UE::Dataflow::FGraphRenderingState::GetViewMode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingFactory.h, строка 58 · function

```
const UE::Dataflow::IDataflowConstructionViewMode & UE::Dataflow::FGraphRenderingState::GetViewMode() const
```

Границы Ctags · строки 58–58

```
58 Возвращает ViewMode
```

<a id="sym-134405"></a>

## UE::Dataflow::FRenderingFactory::ICallbackInterface::~ICallbackInterface

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingFactory.h, строка 84 · prototype

```
UE::Dataflow::FRenderingFactory::ICallbackInterface::~ICallbackInterface()
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-134406"></a>

## UE::Dataflow::FRenderingFactory::ICallbackInterface::GetRenderKey

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingFactory.h, строка 85 · prototype

```
FRenderKey UE::Dataflow::FRenderingFactory::ICallbackInterface::GetRenderKey() const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-134407"></a>

## UE::Dataflow::FRenderingFactory::ICallbackInterface::CanRender

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingFactory.h, строка 86 · prototype

```
bool UE::Dataflow::FRenderingFactory::ICallbackInterface::CanRender(const UE::Dataflow::IDataflowConstructionViewMode & ViewMode) const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-134408"></a>

## UE::Dataflow::FRenderingFactory::ICallbackInterface::CanRenderFromState

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingFactory.h, строка 87 · function

```
bool UE::Dataflow::FRenderingFactory::ICallbackInterface::CanRenderFromState(const FGraphRenderingState & State) const
```

AST · строки 87–87

```
87 Возвращает CanRender(State.GetViewMode())
```

<a id="sym-134409"></a>

## UE::Dataflow::FRenderingFactory::ICallbackInterface::Render

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingFactory.h, строка 88 · prototype

```
void UE::Dataflow::FRenderingFactory::ICallbackInterface::Render(GeometryCollection::Facades::FRenderingFacade & RenderingFacade,const FGraphRenderingState & State)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-134410"></a>

## UE::Dataflow::FRenderingFactory::~FRenderingFactory

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingFactory.h, строка 91 · function

```
UE::Dataflow::FRenderingFactory::~FRenderingFactory()
```

AST · строки 91–91

```
91 Операция — delete Instance
```

<a id="sym-134411"></a>

## UE::Dataflow::FRenderingFactory::GetInstance

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingFactory.h, строка 93 · prototype

```
FRenderingFactory * UE::Dataflow::FRenderingFactory::GetInstance()
```

[Разбор связанной реализации](symbols-0133.md#sym-132170)

<a id="sym-134412"></a>

## UE::Dataflow::FRenderingFactory::RegisterCallbacks

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingFactory.h, строка 95 · prototype

```
void UE::Dataflow::FRenderingFactory::RegisterCallbacks(TUniquePtr<ICallbackInterface> InCallbacks)
```

[Разбор связанной реализации](symbols-0133.md#sym-132171)

<a id="sym-134413"></a>

## UE::Dataflow::FRenderingFactory::DeregisterCallbacks

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingFactory.h, строка 96 · prototype

```
void UE::Dataflow::FRenderingFactory::DeregisterCallbacks(const FRenderKey & Key)
```

[Разбор связанной реализации](symbols-0133.md#sym-132172)

<a id="sym-134414"></a>

## UE::Dataflow::FRenderingFactory::Contains

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingFactory.h, строка 98 · function

```
bool UE::Dataflow::FRenderingFactory::Contains(const FRenderKey & InKey) const
```

Возвращает результат CallbackMap.Contains с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает CallbackMap.Contains(InKey)
```

<a id="sym-134415"></a>

## UE::Dataflow::FRenderingFactory::RenderNodeOutput

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingFactory.h, строка 99 · prototype

```
void UE::Dataflow::FRenderingFactory::RenderNodeOutput(GeometryCollection::Facades::FRenderingFacade & RenderingFacade,const FGraphRenderingState & State)
```

[Разбор связанной реализации](symbols-0133.md#sym-132168)

<a id="sym-134416"></a>

## UE::Dataflow::FRenderingFactory::CanRenderNodeOutput

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingFactory.h, строка 100 · prototype

```
bool UE::Dataflow::FRenderingFactory::CanRenderNodeOutput(const FGraphRenderingState & State) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132169)

<a id="sym-134417"></a>

## UE::Dataflow::FRenderingFactory::FRenderingFactory

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingFactory.h, строка 104 · function

```
UE::Dataflow::FRenderingFactory::FRenderingFactory()
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-134418"></a>

## UE::Dataflow::IDataflowConstructionViewMode::~IDataflowConstructionViewMode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingViewMode.h, строка 32 · prototype

```
UE::Dataflow::IDataflowConstructionViewMode::~IDataflowConstructionViewMode()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-134419"></a>

## UE::Dataflow::IDataflowConstructionViewMode::GetName

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingViewMode.h, строка 34 · prototype

```
FName UE::Dataflow::IDataflowConstructionViewMode::GetName() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-134420"></a>

## UE::Dataflow::IDataflowConstructionViewMode::GetButtonText

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingViewMode.h, строка 35 · prototype

```
FText UE::Dataflow::IDataflowConstructionViewMode::GetButtonText() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-134421"></a>

## UE::Dataflow::IDataflowConstructionViewMode::GetTooltipText

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingViewMode.h, строка 36 · prototype

```
FText UE::Dataflow::IDataflowConstructionViewMode::GetTooltipText() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-134422"></a>

## UE::Dataflow::IDataflowConstructionViewMode::GetViewportType

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingViewMode.h, строка 37 · prototype

```
ELevelViewportType UE::Dataflow::IDataflowConstructionViewMode::GetViewportType() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-134423"></a>

## UE::Dataflow::IDataflowConstructionViewMode::GetViewportOrientation

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingViewMode.h, строка 38 · function

```
FRotator UE::Dataflow::IDataflowConstructionViewMode::GetViewportOrientation() const
```

AST · строки 38–38

```
38 Возвращает FRotator::ZeroRotator
```

<a id="sym-134424"></a>

## UE::Dataflow::IDataflowConstructionViewMode::CanDisplayGizmo

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingViewMode.h, строка 39 · function

```
bool UE::Dataflow::IDataflowConstructionViewMode::CanDisplayGizmo() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 39–39

```
39 Возвращает false
```

<a id="sym-134425"></a>

## UE::Dataflow::IDataflowConstructionViewMode::IsPerspective

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingViewMode.h, строка 41 · prototype

```
bool UE::Dataflow::IDataflowConstructionViewMode::IsPerspective() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132173)

<a id="sym-134426"></a>

## UE::Dataflow::FDataflowConstruction2DViewModeBase::GetViewportType

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingViewMode.h, строка 49 · prototype

```
ELevelViewportType UE::Dataflow::FDataflowConstruction2DViewModeBase::GetViewportType() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132174)

<a id="sym-134427"></a>

## UE::Dataflow::FDataflowConstruction3DViewModeBase::GetViewportType

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingViewMode.h, строка 55 · prototype

```
ELevelViewportType UE::Dataflow::FDataflowConstruction3DViewModeBase::GetViewportType() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132175)

<a id="sym-134428"></a>

## UE::Dataflow::FDataflowConstruction2DViewMode::~FDataflowConstruction2DViewMode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingViewMode.h, строка 64 · prototype

```
UE::Dataflow::FDataflowConstruction2DViewMode::~FDataflowConstruction2DViewMode()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-134429"></a>

## UE::Dataflow::FDataflowConstruction2DViewMode::GetName

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingViewMode.h, строка 66 · prototype

```
FName UE::Dataflow::FDataflowConstruction2DViewMode::GetName() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132176)

<a id="sym-134430"></a>

## UE::Dataflow::FDataflowConstruction2DViewMode::GetButtonText

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingViewMode.h, строка 67 · prototype

```
FText UE::Dataflow::FDataflowConstruction2DViewMode::GetButtonText() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132177)

<a id="sym-134431"></a>

## UE::Dataflow::FDataflowConstruction2DViewMode::GetTooltipText

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingViewMode.h, строка 68 · prototype

```
FText UE::Dataflow::FDataflowConstruction2DViewMode::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132178)

<a id="sym-134432"></a>

## UE::Dataflow::FDataflowConstruction2DViewMode::GetViewportOrientation

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingViewMode.h, строка 69 · prototype

```
FRotator UE::Dataflow::FDataflowConstruction2DViewMode::GetViewportOrientation() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132179)

<a id="sym-134433"></a>

## UE::Dataflow::FDataflowConstruction3DViewMode::~FDataflowConstruction3DViewMode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingViewMode.h, строка 76 · prototype

```
UE::Dataflow::FDataflowConstruction3DViewMode::~FDataflowConstruction3DViewMode()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-134434"></a>

## UE::Dataflow::FDataflowConstruction3DViewMode::GetName

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingViewMode.h, строка 78 · prototype

```
FName UE::Dataflow::FDataflowConstruction3DViewMode::GetName() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132180)

<a id="sym-134435"></a>

## UE::Dataflow::FDataflowConstruction3DViewMode::GetButtonText

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingViewMode.h, строка 79 · prototype

```
FText UE::Dataflow::FDataflowConstruction3DViewMode::GetButtonText() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132181)

<a id="sym-134436"></a>

## UE::Dataflow::FDataflowConstruction3DViewMode::GetTooltipText

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingViewMode.h, строка 80 · prototype

```
FText UE::Dataflow::FDataflowConstruction3DViewMode::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132182)

<a id="sym-134437"></a>

## UE::Dataflow::FDataflowConstruction3DViewMode::GetViewportOrientation

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingViewMode.h, строка 81 · prototype

```
FRotator UE::Dataflow::FDataflowConstruction3DViewMode::GetViewportOrientation() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132183)

<a id="sym-134438"></a>

## UE::Dataflow::FDataflowConstruction3DViewMode::CanDisplayGizmo

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingViewMode.h, строка 82 · function

```
bool UE::Dataflow::FDataflowConstruction3DViewMode::CanDisplayGizmo() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 82–82

```
82 Возвращает true
```

<a id="sym-134439"></a>

## UE::Dataflow::FDataflowConstructionUVViewMode::~FDataflowConstructionUVViewMode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingViewMode.h, строка 90 · prototype

```
UE::Dataflow::FDataflowConstructionUVViewMode::~FDataflowConstructionUVViewMode()
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-134440"></a>

## UE::Dataflow::FDataflowConstructionUVViewMode::GetName

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingViewMode.h, строка 92 · prototype

```
FName UE::Dataflow::FDataflowConstructionUVViewMode::GetName() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132184)

<a id="sym-134441"></a>

## UE::Dataflow::FDataflowConstructionUVViewMode::GetButtonText

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingViewMode.h, строка 93 · prototype

```
FText UE::Dataflow::FDataflowConstructionUVViewMode::GetButtonText() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132185)

<a id="sym-134442"></a>

## UE::Dataflow::FDataflowConstructionUVViewMode::GetTooltipText

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingViewMode.h, строка 94 · prototype

```
FText UE::Dataflow::FDataflowConstructionUVViewMode::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132186)

<a id="sym-134443"></a>

## UE::Dataflow::FDataflowConstructionUVViewMode::GetViewportOrientation

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingViewMode.h, строка 95 · prototype

```
FRotator UE::Dataflow::FDataflowConstructionUVViewMode::GetViewportOrientation() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132187)

<a id="sym-134444"></a>

## UE::Dataflow::FDataflowConstructionMaterialViewMode::~FDataflowConstructionMaterialViewMode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingViewMode.h, строка 102 · prototype

```
UE::Dataflow::FDataflowConstructionMaterialViewMode::~FDataflowConstructionMaterialViewMode()
```

Явное объявление · строки 102–102

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-134445"></a>

## UE::Dataflow::FDataflowConstructionMaterialViewMode::GetName

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingViewMode.h, строка 104 · prototype

```
FName UE::Dataflow::FDataflowConstructionMaterialViewMode::GetName() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132188)

<a id="sym-134446"></a>

## UE::Dataflow::FDataflowConstructionMaterialViewMode::GetButtonText

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingViewMode.h, строка 105 · prototype

```
FText UE::Dataflow::FDataflowConstructionMaterialViewMode::GetButtonText() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132189)

<a id="sym-134447"></a>

## UE::Dataflow::FDataflowConstructionMaterialViewMode::GetTooltipText

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingViewMode.h, строка 106 · prototype

```
FText UE::Dataflow::FDataflowConstructionMaterialViewMode::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132190)

<a id="sym-134448"></a>

## UE::Dataflow::FRenderingViewModeFactory::FRenderingViewModeFactory

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingViewMode.h, строка 117 · prototype

```
UE::Dataflow::FRenderingViewModeFactory::FRenderingViewModeFactory()
```

[Разбор связанной реализации](symbols-0133.md#sym-132191)

<a id="sym-134449"></a>

## UE::Dataflow::FRenderingViewModeFactory::GetInstance

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingViewMode.h, строка 120 · prototype

```
FRenderingViewModeFactory & UE::Dataflow::FRenderingViewModeFactory::GetInstance()
```

[Разбор связанной реализации](symbols-0133.md#sym-132192)

Комментарий исходника

```
FLazySingleton
```

<a id="sym-134450"></a>

## UE::Dataflow::FRenderingViewModeFactory::TearDown

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingViewMode.h, строка 121 · prototype

```
void UE::Dataflow::FRenderingViewModeFactory::TearDown()
```

[Разбор связанной реализации](symbols-0133.md#sym-132193)

<a id="sym-134451"></a>

## UE::Dataflow::FRenderingViewModeFactory::RegisterViewMode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingViewMode.h, строка 123 · prototype

```
void UE::Dataflow::FRenderingViewModeFactory::RegisterViewMode(TUniquePtr<IDataflowConstructionViewMode> && ViewMode)
```

[Разбор связанной реализации](symbols-0133.md#sym-132194)

<a id="sym-134452"></a>

## UE::Dataflow::FRenderingViewModeFactory::DeregisterViewMode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingViewMode.h, строка 124 · prototype

```
void UE::Dataflow::FRenderingViewModeFactory::DeregisterViewMode(const FName & ViewModeName)
```

[Разбор связанной реализации](symbols-0133.md#sym-132195)

<a id="sym-134453"></a>

## UE::Dataflow::FRenderingViewModeFactory::GetViewMode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingViewMode.h, строка 126 · prototype

```
const IDataflowConstructionViewMode * UE::Dataflow::FRenderingViewModeFactory::GetViewMode(const FName & ViewModeName) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132196)

<a id="sym-134454"></a>

## UE::Dataflow::FRenderingViewModeFactory::GetViewModes

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowRenderingViewMode.h, строка 128 · prototype

```
const TMap<FName,TUniquePtr<IDataflowConstructionViewMode>> & UE::Dataflow::FRenderingViewModeFactory::GetViewModes() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132197)

<a id="sym-134455"></a>

## FDataflowSEditorInterface::GetDataflowContext

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSEditorInterface.h, строка 23 · prototype

```
TSharedPtr<UE::Dataflow::FContext> FDataflowSEditorInterface::GetDataflowContext() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-134456"></a>

## FDataflowSEditorInterface::NodesHaveToggleWidget

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSEditorInterface.h, строка 25 · function

```
bool FDataflowSEditorInterface::NodesHaveToggleWidget() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–28

```
27 Возвращает true
```

<a id="sym-134457"></a>

## FDataflowSEditorInterface::NodesHaveFreezeWidget

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSEditorInterface.h, строка 30 · function

```
bool FDataflowSEditorInterface::NodesHaveFreezeWidget() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–33

```
32 Возвращает true
```

<a id="sym-134458"></a>

## FDataflowSEditorInterface::OnRenderToggleChanged

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSEditorInterface.h, строка 35 · function

```
void FDataflowSEditorInterface::OnRenderToggleChanged(UDataflowEdNode * UpdatedEdNode) const
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-134459"></a>

## FDataflowSEditorInterface::GetMessageText

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSEditorInterface.h, строка 39 · function

```
FText FDataflowSEditorInterface::GetMessageText(const UDataflowEdNode & Node) const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает FText()
```

<a id="sym-134460"></a>

## FDataflowSEditorInterface::GetMessageMaxSeverity

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSEditorInterface.h, строка 44 · function

```
EMessageSeverity::Type FDataflowSEditorInterface::GetMessageMaxSeverity(const UDataflowEdNode & Node) const
```

AST · строки 44–47

```
46 Возвращает EMessageSeverity::Info
```

<a id="sym-134461"></a>

## FDataflowSEditorInterface::FDataflowSEditorInterface

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSEditorInterface.h, строка 50 · prototype

```
FDataflowSEditorInterface::FDataflowSEditorInterface()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-134462"></a>

## SDataflowEdNode::SLATE_BEGIN_ARGS

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSNode.h, строка 29 · function

```
SDataflowEdNode::SLATE_BEGIN_ARGS(SDataflowEdNode)
```

AST · строки 29–31

```
30 Инициализирует — : _GraphNodeObj(nullptr)
31 Пустое тело функции.
```

<a id="sym-134463"></a>

## SDataflowEdNode::SLATE_ARGUMENT

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSNode.h, строка 32 · prototype

```
SDataflowEdNode::SLATE_ARGUMENT(UDataflowEdNode *,GraphNodeObj)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-134464"></a>

## SDataflowEdNode::OnMouseButtonDoubleClick

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSNode.h, строка 39 · prototype

```
UE_API FReply SDataflowEdNode::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0133.md#sym-132221)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-134465"></a>

## SDataflowEdNode::GetOverlayWidgets

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSNode.h, строка 40 · prototype

```
UE_API TArray<FOverlayWidgetInfo> SDataflowEdNode::GetOverlayWidgets(bool bSelected,const FVector2f & WidgetSize) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132218)

<a id="sym-134466"></a>

## SDataflowEdNode::GetNodeTooltip

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSNode.h, строка 41 · prototype

```
UE_API FText SDataflowEdNode::GetNodeTooltip() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132220)

<a id="sym-134467"></a>

## SDataflowEdNode::UpdateErrorInfo

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSNode.h, строка 42 · prototype

```
UE_API void SDataflowEdNode::UpdateErrorInfo()
```

[Разбор связанной реализации](symbols-0133.md#sym-132219)

<a id="sym-134468"></a>

## SDataflowEdNode::RequestRenameOnSpawn

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSNode.h, строка 43 · function

```
void SDataflowEdNode::RequestRenameOnSpawn()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-134469"></a>

## SDataflowEdNode::CopyDataflowNodeSettings

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSNode.h, строка 45 · prototype

```
UE_API void SDataflowEdNode::CopyDataflowNodeSettings(TSharedPtr<FDataflowNode> SourceDataflowNode,TSharedPtr<FDataflowNode> TargetDataflowNode)
```

[Разбор связанной реализации](symbols-0133.md#sym-132228)

<a id="sym-134470"></a>

## SDataflowEdNode::AddReferencedObjects

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSNode.h, строка 48 · prototype

```
UE_API void SDataflowEdNode::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0133.md#sym-132222)

Комментарий исходника

```
~ Begin FGCObject interface
```

<a id="sym-134471"></a>

## SDataflowEdNode::GetReferencerName

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSNode.h, строка 49 · function

```
FString SDataflowEdNode::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SDataflowEdNode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает TEXT("SDataflowEdNode")
```

<a id="sym-134472"></a>

## SDataflowEdNode::CreateInputSideAddButton

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSNode.h, строка 59 · prototype

```
UE_API void SDataflowEdNode::CreateInputSideAddButton(TSharedPtr<SVerticalBox> InputBox)
```

[Разбор связанной реализации](symbols-0133.md#sym-132224)

Комментарий исходника

```
Override this to create a button to add pins on the input side of the node
```

<a id="sym-134473"></a>

## SDataflowEdNode::CreateOutputSideAddButton

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSNode.h, строка 61 · prototype

```
UE_API void SDataflowEdNode::CreateOutputSideAddButton(TSharedPtr<SVerticalBox> OutputBox)
```

[Разбор связанной реализации](symbols-0133.md#sym-132223)

Комментарий исходника

```
Override this to create a button to add pins on the output side of the node
```

<a id="sym-134474"></a>

## SDataflowEdNode::OnAddPin

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSNode.h, строка 63 · prototype

```
UE_API FReply SDataflowEdNode::OnAddPin()
```

[Разбор связанной реализации](symbols-0133.md#sym-132225)

Комментарий исходника

```
Callback function executed when Add pin button is clicked
```

<a id="sym-134475"></a>

## SDataflowEdNode::IsAddPinButtonVisible

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSNode.h, строка 65 · prototype

```
UE_API EVisibility SDataflowEdNode::IsAddPinButtonVisible() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132227)

Комментарий исходника

```
Checks whether Add pin button should currently be visible
```

<a id="sym-134476"></a>

## SDataflowEdNode::OnShowHideInputs

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSNode.h, строка 68 · prototype

```
UE_API FReply SDataflowEdNode::OnShowHideInputs()
```

[Разбор связанной реализации](symbols-0133.md#sym-132226)

Комментарий исходника

```
when clicking on the show/hide input pins button
```

<a id="sym-134477"></a>

## SDataflowEdNode::GetPinButtonImage

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSNode.h, строка 70 · prototype

```
UE_API const FSlateBrush * SDataflowEdNode::GetPinButtonImage() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132208)

<a id="sym-134478"></a>

## SDataflowEdNode::CreatePinWidget

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSNode.h, строка 72 · prototype

```
UE_API TSharedPtr<SGraphPin> SDataflowEdNode::CreatePinWidget(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132211)

<a id="sym-134479"></a>

## SDataflowEdNode::CreateTitleWidget

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSNode.h, строка 73 · prototype

```
UE_API TSharedRef<SWidget> SDataflowEdNode::CreateTitleWidget(TSharedPtr<SNodeTitle> NodeTitle)
```

[Разбор связанной реализации](symbols-0133.md#sym-132212)

<a id="sym-134480"></a>

## SDataflowEdNode::CreateTitleRightWidget

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSNode.h, строка 74 · prototype

```
UE_API TSharedRef<SWidget> SDataflowEdNode::CreateTitleRightWidget()
```

[Разбор связанной реализации](symbols-0133.md#sym-132214)

<a id="sym-134481"></a>

## FDataflowGraphNodeFactory::~FDataflowGraphNodeFactory

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSNodeFactories.h, строка 16 · prototype

```
FDataflowGraphNodeFactory::~FDataflowGraphNodeFactory()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-134482"></a>

## FDataflowGraphNodeFactory::FDataflowGraphNodeFactory

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSNodeFactories.h, строка 18 · function

```
FDataflowGraphNodeFactory::FDataflowGraphNodeFactory(FDataflowSEditorInterface * InDataflowInterface)
```

AST · строки 18–20

```
19 Инициализирует — : DataflowInterface(InDataflowInterface)
20 Пустое тело функции.
```

<a id="sym-134483"></a>

## FDataflowGraphNodeFactory::CreateNodeWidget

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSNodeFactories.h, строка 23 · prototype

```
TSharedPtr<SGraphNode> FDataflowGraphNodeFactory::CreateNodeWidget(UEdGraphNode * InNode)
```

[Разбор связанной реализации](symbols-0133.md#sym-132229)

Комментарий исходника

```
Create a widget for the supplied node
```

<a id="sym-134484"></a>

## UDataflowSchema::UDataflowSchema

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSchema.h, строка 25 · prototype

```
UE_API UDataflowSchema::UDataflowSchema()
```

[Разбор связанной реализации](symbols-0133.md#sym-132280)

<a id="sym-134485"></a>

## UDataflowSchema::CanCreateConnection

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSchema.h, строка 28 · prototype

```
UE_API const FPinConnectionResponse UDataflowSchema::CanCreateConnection(const UEdGraphPin * PinA,const UEdGraphPin * PinB) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132297)

Комментарий исходника

```
~ Begin UEdGraphSchema Interface
```

<a id="sym-134486"></a>

## UDataflowSchema::GetContextMenuActions

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSchema.h, строка 29 · prototype

```
UE_API void UDataflowSchema::GetContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132281)

<a id="sym-134487"></a>

## UDataflowSchema::GetGraphContextActions

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSchema.h, строка 30 · prototype

```
UE_API void UDataflowSchema::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132289)

<a id="sym-134488"></a>

## UDataflowSchema::GetPinTypeColor

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSchema.h, строка 32 · prototype

```
UE_API FLinearColor UDataflowSchema::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132306)

<a id="sym-134489"></a>

## UDataflowSchema::CreateConnectionDrawingPolicy

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSchema.h, строка 33 · prototype

```
UE_API FConnectionDrawingPolicy * UDataflowSchema::CreateConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,class FSlateWindowElementList & InDrawElements,class UEdGraph * InGraphObj) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132314)

<a id="sym-134490"></a>

## UDataflowSchema::OnPinConnectionDoubleCicked

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSchema.h, строка 34 · prototype

```
UE_API void UDataflowSchema::OnPinConnectionDoubleCicked(UEdGraphPin * PinA,UEdGraphPin * PinB,const FVector2f & GraphPosition) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132310)

<a id="sym-134491"></a>

## UDataflowSchema::BreakPinLinks

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSchema.h, строка 35 · prototype

```
UE_API void UDataflowSchema::BreakPinLinks(UEdGraphPin & TargetPin,bool bSendsNodeNotifcation) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132311)

<a id="sym-134492"></a>

## UDataflowSchema::TryCreateConnection

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSchema.h, строка 36 · prototype

```
UE_API bool UDataflowSchema::TryCreateConnection(UEdGraphPin * PinA,UEdGraphPin * PinB) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132312)

<a id="sym-134493"></a>

## UDataflowSchema::CreateAutomaticConversionNodeAndConnections

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSchema.h, строка 37 · prototype

```
UE_API bool UDataflowSchema::CreateAutomaticConversionNodeAndConnections(UEdGraphPin * InSourcePin,UEdGraphPin * InTargetPin) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132298)

<a id="sym-134494"></a>

## UDataflowSchema::GetAssetsGraphHoverMessage

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSchema.h, строка 39 · prototype

```
UE_API void UDataflowSchema::GetAssetsGraphHoverMessage(const TArray<FAssetData> & Assets,const UEdGraph * HoverGraph,FString & OutTooltipText,bool & OutOkIcon) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132300)

<a id="sym-134495"></a>

## UDataflowSchema::DroppedAssetsOnGraph

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSchema.h, строка 40 · prototype

```
UE_API void UDataflowSchema::DroppedAssetsOnGraph(const TArray<FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132301)

<a id="sym-134496"></a>

## UDataflowSchema::GetAssetsNodeHoverMessage

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSchema.h, строка 42 · prototype

```
UE_API void UDataflowSchema::GetAssetsNodeHoverMessage(const TArray<struct FAssetData> & Assets,const UEdGraphNode * HoverNode,FString & OutTooltipText,bool & OutOkIcon) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132302)

<a id="sym-134497"></a>

## UDataflowSchema::DroppedAssetsOnNode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSchema.h, строка 43 · prototype

```
UE_API void UDataflowSchema::DroppedAssetsOnNode(const TArray<struct FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraphNode * Node) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132303)

<a id="sym-134498"></a>

## UDataflowSchema::SetPinBeingDroppedOnNode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSchema.h, строка 45 · function

```
void UDataflowSchema::SetPinBeingDroppedOnNode(UEdGraphPin * InSourcePin) const
```

Выполняет присваивание PinBeingDropped из InSourcePin. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–45

```
45 Записывает в PinBeingDropped значение InSourcePin
```

<a id="sym-134499"></a>

## UDataflowSchema::SupportsDropPinOnNode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSchema.h, строка 46 · prototype

```
UE_API bool UDataflowSchema::SupportsDropPinOnNode(UEdGraphNode * InTargetNode,const FEdGraphPinType & InSourcePinType,EEdGraphPinDirection InSourcePinDirection,FText & OutMessage) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132304)

<a id="sym-134500"></a>

## UDataflowSchema::DropPinOnNode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSchema.h, строка 47 · prototype

```
UE_API UEdGraphPin * UDataflowSchema::DropPinOnNode(UEdGraphNode * InTargetNode,const FName & InSourcePinName,const FEdGraphPinType & InSourcePinType,EEdGraphPinDirection InSourcePinDirection) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132305)

<a id="sym-134501"></a>

## UDataflowSchema::GetTypeColor

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSchema.h, строка 50 · prototype

```
UE_API FLinearColor UDataflowSchema::GetTypeColor(const FName & Type)
```

[Разбор связанной реализации](symbols-0133.md#sym-132307)

<a id="sym-134502"></a>

## UDataflowSchema::GetPinTypeWireThickness

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSchema.h, строка 51 · prototype

```
UE_API float UDataflowSchema::GetPinTypeWireThickness(const FName & Type) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132308)

<a id="sym-134503"></a>

## UDataflowSchema::GetPinColorOverride

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSchema.h, строка 52 · prototype

```
UE_API TOptional<FLinearColor> UDataflowSchema::GetPinColorOverride(TSharedPtr<FDataflowNode> DataflowNode,UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132313)

<a id="sym-134504"></a>

## UDataflowSchema::CanPinBeConnectedToNode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSchema.h, строка 56 · prototype

```
UE_API bool UDataflowSchema::CanPinBeConnectedToNode(const UEdGraphPin * Pin,const UE::Dataflow::FFactoryParameters & NodeParameters)
```

[Разбор связанной реализации](symbols-0133.md#sym-132286)

<a id="sym-134505"></a>

## UDataflowSchema::CanConnectPins

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSchema.h, строка 57 · prototype

```
UE_API bool UDataflowSchema::CanConnectPins(const UEdGraphPin & OutputPin,const UEdGraphPin & InputPin)
```

[Разбор связанной реализации](symbols-0133.md#sym-132295)

<a id="sym-134506"></a>

## UDataflowSchema::CanConvertPins

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSchema.h, строка 58 · prototype

```
UE_API bool UDataflowSchema::CanConvertPins(const UEdGraphPin & OutputPin,const UEdGraphPin & InputPin)
```

[Разбор связанной реализации](symbols-0133.md#sym-132296)

<a id="sym-134507"></a>

## UDataflowSchema::IsCategorySupported

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSchema.h, строка 59 · prototype

```
UE_API bool UDataflowSchema::IsCategorySupported(FName NodeCategory,FName AssetType)
```

[Разбор связанной реализации](symbols-0133.md#sym-132288)

<a id="sym-134508"></a>

## UDataflowSchema::GetEditedAssetType

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSchema.h, строка 60 · prototype

```
UE_API FName UDataflowSchema::GetEditedAssetType()
```

[Разбор связанной реализации](symbols-0133.md#sym-132287)

<a id="sym-134509"></a>

## UDataflowSchema::GetDirectionFromPinDirection

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSchema.h, строка 61 · prototype

```
UE_API UE::Dataflow::FPin::EDirection UDataflowSchema::GetDirectionFromPinDirection(EEdGraphPinDirection InPinDirection)
```

[Разбор связанной реализации](symbols-0133.md#sym-132299)

<a id="sym-134510"></a>

## UDataflowSchema::GetDataflowGraphFromPin

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSchema.h, строка 63 · prototype

```
TSharedPtr<UE::Dataflow::FGraph> UDataflowSchema::GetDataflowGraphFromPin(const UEdGraphPin & Pin)
```

[Разбор связанной реализации](symbols-0133.md#sym-132291)

<a id="sym-134511"></a>

## UDataflowSchema::GetDataflowNodeFromPin

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSchema.h, строка 64 · prototype

```
TSharedPtr<const FDataflowNode> UDataflowSchema::GetDataflowNodeFromPin(const UEdGraphPin & Pin)
```

[Разбор связанной реализации](symbols-0133.md#sym-132292)

<a id="sym-134512"></a>

## UDataflowSchema::GetDataflowInputFromPin

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSchema.h, строка 65 · prototype

```
const FDataflowInput * UDataflowSchema::GetDataflowInputFromPin(const UEdGraphPin & Pin)
```

[Разбор связанной реализации](symbols-0133.md#sym-132293)

<a id="sym-134513"></a>

## UDataflowSchema::GetDataflowOutputFromPin

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSchema.h, строка 66 · prototype

```
const FDataflowOutput * UDataflowSchema::GetDataflowOutputFromPin(const UEdGraphPin & Pin)
```

[Разбор связанной реализации](symbols-0133.md#sym-132294)

<a id="sym-134514"></a>

## UDataflowSchema::IsCacheVisualizationOutOfDate

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSchema.h, строка 71 · prototype

```
UE_API bool UDataflowSchema::IsCacheVisualizationOutOfDate(int32 InVisualizationCacheID) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132315)

<a id="sym-134515"></a>

## UDataflowSchema::GetCurrentVisualizationCacheID

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSchema.h, строка 72 · prototype

```
UE_API int32 UDataflowSchema::GetCurrentVisualizationCacheID() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132316)

<a id="sym-134516"></a>

## UDataflowSchema::ForceVisualizationCacheClear

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSchema.h, строка 73 · prototype

```
UE_API void UDataflowSchema::ForceVisualizationCacheClear() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132317)

<a id="sym-134517"></a>

## FDataflowConnectionDrawingPolicy::FDataflowConnectionDrawingPolicy

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSchema.h, строка 80 · prototype

```
FDataflowConnectionDrawingPolicy::FDataflowConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-0133.md#sym-132318)

<a id="sym-134518"></a>

## FDataflowConnectionDrawingPolicy::DetermineWiringStyle

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSchema.h, строка 81 · prototype

```
void FDataflowConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FConnectionParams & Params)
```

[Разбор связанной реализации](symbols-0133.md#sym-132319)

<a id="sym-134519"></a>

## FDataflowConnectionDrawingPolicy::GetSchema

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSchema.h, строка 83 · function

```
const UDataflowSchema * FDataflowConnectionDrawingPolicy::GetSchema()
```

AST · строки 83–83

```
83 Возвращает Schema
```

<a id="sym-134520"></a>

## FDataflowConnectionDrawingPolicy::AddReferencedObjects

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSchema.h, строка 86 · prototype

```
void FDataflowConnectionDrawingPolicy::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0133.md#sym-132320)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-134521"></a>

## FDataflowConnectionDrawingPolicy::GetReferencerName

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSchema.h, строка 87 · function

```
FString FDataflowConnectionDrawingPolicy::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FDataflowConnectionDrawingPolicy". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает TEXT("FDataflowConnectionDrawingPolicy")
```

<a id="sym-134522"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationGenerator.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDataflowSimulationGenerator,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-134523"></a>

## UE::Dataflow::FDataflowSimulationTask::FDataflowSimulationTask

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationGenerator.h, строка 25 · function

```
UE::Dataflow::FDataflowSimulationTask::FDataflowSimulationTask()
```

AST · строки 25–26

```
26 Пустое тело функции.
```

<a id="sym-134524"></a>

## UE::Dataflow::FDataflowSimulationTask::DoWork

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationGenerator.h, строка 29 · prototype

```
void UE::Dataflow::FDataflowSimulationTask::DoWork()
```

[Разбор связанной реализации](symbols-0133.md#sym-132353)

Комментарий исходника

```
Run the simulation
```

<a id="sym-134525"></a>

## UE::Dataflow::FDataflowSimulationTask::CanAbandon

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationGenerator.h, строка 32 · function

```
bool UE::Dataflow::FDataflowSimulationTask::CanAbandon()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–35

```
34 Возвращает true
```

<a id="sym-134526"></a>

## UE::Dataflow::FDataflowSimulationTask::GetStatId

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationGenerator.h, строка 37 · function

```
TStatId UE::Dataflow::FDataflowSimulationTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами TTaskRunner, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(TTaskRunner, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-134527"></a>

## UE::Dataflow::FDataflowSimulationResource::IsCancelled

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationGenerator.h, строка 77 · function

```
bool UE::Dataflow::FDataflowSimulationResource::IsCancelled() const
```

AST · строки 77–80

```
79 Возвращает !bCancelled || bCancelled->load()
```

<a id="sym-134528"></a>

## UE::Dataflow::FDataflowSimulationResource::FinishFrame

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationGenerator.h, строка 83 · function

```
void UE::Dataflow::FDataflowSimulationResource::FinishFrame()
```

AST · строки 83–93

```
85 Если (NumSimulatedFrames)
87   Операция — ++(*NumSimulatedFrames)
89 Если (RecentDateTimeTicks)
91   Вызывает RecentDateTimeTicks->store(FDateTime::UtcNow().GetTicks())
```

<a id="sym-134529"></a>

## UE::Dataflow::FDataflowTaskManager::AllocateSimulationResource

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationGenerator.h, строка 118 · prototype

```
bool UE::Dataflow::FDataflowTaskManager::AllocateSimulationResource(const FVector2f & TimeRange,const int32 FrameRate,const TObjectPtr<UChaosCacheCollection> & CacheAsset,const TSubclassOf<AActor> & ActorClass,const TObjectPtr<UDataflowBaseContent> & DataflowContent,const FTransform & BlueprintTransform,const FInstancedPropertyBag & BlueprintVariables,const bool bSkeletalMeshVisibility,float DeltaTime)
```

[Разбор связанной реализации](symbols-0133.md#sym-132354)

Комментарий исходника

```
Allocate the simulation resource from the properties
```

<a id="sym-134530"></a>

## UE::Dataflow::FDataflowTaskManager::AllocateSimulationResource

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationGenerator.h, строка 124 · prototype

```
bool UE::Dataflow::FDataflowTaskManager::AllocateSimulationResource(const FVector2f & TimeRange,const int32 FrameRate,const TObjectPtr<UChaosCacheCollection> & CacheAsset,const TSubclassOf<AActor> & ActorClass,const TObjectPtr<UDataflowBaseContent> & DataflowContent,const FTransform & BlueprintTransform,const bool bSkeletalMeshVisibility,float DeltaTime)
```

[Разбор связанной реализации](symbols-0133.md#sym-132356)

<a id="sym-134531"></a>

## UE::Dataflow::FDataflowTaskManager::FreeSimulationResource

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationGenerator.h, строка 130 · prototype

```
void UE::Dataflow::FDataflowTaskManager::FreeSimulationResource()
```

[Разбор связанной реализации](symbols-0133.md#sym-132357)

Комментарий исходника

```
Free the simulation resource
```

<a id="sym-134532"></a>

## UE::Dataflow::FDataflowTaskManager::CancelSimulationGeneration

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationGenerator.h, строка 133 · prototype

```
void UE::Dataflow::FDataflowTaskManager::CancelSimulationGeneration()
```

[Разбор связанной реализации](symbols-0133.md#sym-132358)

Комментарий исходника

```
Cancel the simulation generation
```

<a id="sym-134533"></a>

## UE::Dataflow::FDataflowSimulationGenerator::FDataflowSimulationGenerator

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationGenerator.h, строка 166 · prototype

```
UE::Dataflow::FDataflowSimulationGenerator::FDataflowSimulationGenerator()
```

[Разбор связанной реализации](symbols-0133.md#sym-132359)

<a id="sym-134534"></a>

## UE::Dataflow::FDataflowSimulationGenerator::~FDataflowSimulationGenerator

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationGenerator.h, строка 167 · prototype

```
UE::Dataflow::FDataflowSimulationGenerator::~FDataflowSimulationGenerator()
```

[Разбор связанной реализации](symbols-0133.md#sym-132360)

<a id="sym-134535"></a>

## UE::Dataflow::FDataflowSimulationGenerator::Tick

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationGenerator.h, строка 170 · prototype

```
void UE::Dataflow::FDataflowSimulationGenerator::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0133.md#sym-132361)

Комментарий исходника

```
~ Begin FTickableEditorObject Interface
```

<a id="sym-134536"></a>

## UE::Dataflow::FDataflowSimulationGenerator::GetStatId

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationGenerator.h, строка 171 · prototype

```
TStatId UE::Dataflow::FDataflowSimulationGenerator::GetStatId() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132362)

<a id="sym-134537"></a>

## UE::Dataflow::FDataflowSimulationGenerator::GetTickableTickType

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationGenerator.h, строка 172 · function

```
ETickableTickType UE::Dataflow::FDataflowSimulationGenerator::GetTickableTickType() const
```

AST · строки 172–172

```
172 Возвращает ETickableTickType::Always
```

<a id="sym-134538"></a>

## UE::Dataflow::FDataflowSimulationGenerator::SetBlueprintClass

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationGenerator.h, строка 176 · prototype

```
void UE::Dataflow::FDataflowSimulationGenerator::SetBlueprintClass(const TSubclassOf<AActor> & InBlueprintClass)
```

[Разбор связанной реализации](symbols-0133.md#sym-132367)

Комментарий исходника

```
Set the blueprint class for cache recording
```

<a id="sym-134539"></a>

## UE::Dataflow::FDataflowSimulationGenerator::SetBlueprintTransform

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationGenerator.h, строка 179 · prototype

```
void UE::Dataflow::FDataflowSimulationGenerator::SetBlueprintTransform(const FTransform & InBlueprintTransform)
```

[Разбор связанной реализации](symbols-0133.md#sym-132368)

Комментарий исходника

```
Set the blueprint transform for cache recording
```

<a id="sym-134540"></a>

## UE::Dataflow::FDataflowSimulationGenerator::SetBlueprintVariables

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationGenerator.h, строка 182 · prototype

```
void UE::Dataflow::FDataflowSimulationGenerator::SetBlueprintVariables(const FInstancedPropertyBag & InBlueprintVariables)
```

[Разбор связанной реализации](symbols-0133.md#sym-132369)

Комментарий исходника

```
Set the blueprint variables' values used to customize the blueprint
```

<a id="sym-134541"></a>

## UE::Dataflow::FDataflowSimulationGenerator::SetCacheParams

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationGenerator.h, строка 185 · prototype

```
void UE::Dataflow::FDataflowSimulationGenerator::SetCacheParams(const FDataflowPreviewCacheParams & InCacheParams)
```

[Разбор связанной реализации](symbols-0133.md#sym-132365)

Комментарий исходника

```
Set the cache params for cache recording
```

<a id="sym-134542"></a>

## UE::Dataflow::FDataflowSimulationGenerator::SetCacheAsset

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationGenerator.h, строка 188 · prototype

```
void UE::Dataflow::FDataflowSimulationGenerator::SetCacheAsset(const TObjectPtr<UChaosCacheCollection> & InCacheAsset)
```

[Разбор связанной реализации](symbols-0133.md#sym-132366)

Комментарий исходника

```
Set the cache asset for cache recording
```

<a id="sym-134543"></a>

## UE::Dataflow::FDataflowSimulationGenerator::SetDataflowContent

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationGenerator.h, строка 191 · prototype

```
void UE::Dataflow::FDataflowSimulationGenerator::SetDataflowContent(const TObjectPtr<UDataflowBaseContent> & InDataflowContent)
```

[Разбор связанной реализации](symbols-0133.md#sym-132370)

Комментарий исходника

```
Set the dataflow content
```

<a id="sym-134544"></a>

## UE::Dataflow::FDataflowSimulationGenerator::SetSkeletalMeshVisibility

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationGenerator.h, строка 194 · prototype

```
void UE::Dataflow::FDataflowSimulationGenerator::SetSkeletalMeshVisibility(const bool bInSkeletalMeshVisibility)
```

[Разбор связанной реализации](symbols-0133.md#sym-132371)

Комментарий исходника

```
Set the skeletal mesh visibility
```

<a id="sym-134545"></a>

## UE::Dataflow::FDataflowSimulationGenerator::SetDeltaTime

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationGenerator.h, строка 197 · function

```
void UE::Dataflow::FDataflowSimulationGenerator::SetDeltaTime(float InDeltaTime)
```

Выполняет присваивание GeneratorDeltaTime из InDeltaTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 197–197

```
197 Записывает в GeneratorDeltaTime значение InDeltaTime
```

<a id="sym-134546"></a>

## UE::Dataflow::FDataflowSimulationGenerator::RequestGeneratorAction

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationGenerator.h, строка 200 · prototype

```
void UE::Dataflow::FDataflowSimulationGenerator::RequestGeneratorAction(EDataflowGeneratorActions Action)
```

[Разбор связанной реализации](symbols-0133.md#sym-132372)

Комментарий исходника

```
Enqueue a generator action to be processed on the async thread
```

<a id="sym-134547"></a>

## UE::Dataflow::FDataflowSimulationGenerator::IsSimulating

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationGenerator.h, строка 203 · function

```
bool UE::Dataflow::FDataflowSimulationGenerator::IsSimulating()
```

Результат определяет оператор != для левого операнда PendingAction и правого операнда EDataflowGeneratorActions::NoAction.

AST · строки 203–203

```
203 Возвращает PendingAction != EDataflowGeneratorActions::NoAction
```

<a id="sym-134548"></a>

## UE::Dataflow::FDataflowSimulationGenerator::StartGenerateSimulation

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationGenerator.h, строка 208 · prototype

```
void UE::Dataflow::FDataflowSimulationGenerator::StartGenerateSimulation()
```

[Разбор связанной реализации](symbols-0133.md#sym-132363)

Комментарий исходника

```
Start generating the simulation
```

<a id="sym-134549"></a>

## UE::Dataflow::FDataflowSimulationGenerator::TickGenerateSimulation

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationGenerator.h, строка 211 · prototype

```
void UE::Dataflow::FDataflowSimulationGenerator::TickGenerateSimulation()
```

[Разбор связанной реализации](symbols-0133.md#sym-132364)

Комментарий исходника

```
Tick the generated simulation
```

<a id="sym-134550"></a>

## UE::Dataflow::FDataflowSimulationGenerator::FreeTaskResource

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationGenerator.h, строка 214 · prototype

```
void UE::Dataflow::FDataflowSimulationGenerator::FreeTaskResource(bool bCancelled)
```

[Разбор связанной реализации](symbols-0133.md#sym-132373)

Комментарий исходника

```
Free the task resource used while generating the simulation
```

<a id="sym-134551"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationGeometryCache.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDataflowSimulationGeometryCache,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-134552"></a>

## UE::DataflowSimulationGeometryCache::SaveGeometryCache

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationGeometryCache.h, строка 18 · prototype

```
void UE::DataflowSimulationGeometryCache::SaveGeometryCache(UGeometryCache & GeometryCache,float FrameRate,const USkinnedAsset & Asset,TConstArrayView<uint32> ImportedVertexNumbers,TArrayView<TArray<FVector3f>> PositionsToMoveFrom)
```

[Разбор связанной реализации](symbols-0133.md#sym-132377)

Комментарий исходника

```
Saves skinned asset positions into the geometry cache
```

<a id="sym-134553"></a>

## UE::DataflowSimulationGeometryCache::SaveGeometryCache

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationGeometryCache.h, строка 21 · prototype

```
void UE::DataflowSimulationGeometryCache::SaveGeometryCache(UGeometryCache & GeometryCache,float FrameRate,const UStaticMesh & StaticMesh,TArrayView<TArray<FVector3f>> PositionsToMoveFrom)
```

[Разбор связанной реализации](symbols-0133.md#sym-132378)

Комментарий исходника

```
Saves static mesh positions into the geometry cache
```

<a id="sym-134554"></a>

## UE::DataflowSimulationGeometryCache::SavePackage

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationGeometryCache.h, строка 24 · prototype

```
void UE::DataflowSimulationGeometryCache::SavePackage(UObject & Object)
```

[Разбор связанной реализации](symbols-0133.md#sym-132379)

Комментарий исходника

```
Saves the geometry cache
```

<a id="sym-134555"></a>

## UDataflowSimulationSceneDescription::UDataflowSimulationSceneDescription

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 54 · function

```
UDataflowSimulationSceneDescription::UDataflowSimulationSceneDescription()
```

Передаёт управление SetFlags с аргументами RF_Transactional. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает SetFlags(RF_Transactional)
```

<a id="sym-134556"></a>

## UDataflowSimulationSceneDescription::SetSimulationScene

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 60 · prototype

```
UE_API void UDataflowSimulationSceneDescription::SetSimulationScene(class FDataflowSimulationScene * SimulationScene)
```

[Разбор связанной реализации](symbols-0133.md#sym-132464)

Комментарий исходника

```
Set the simulation scene
```

<a id="sym-134557"></a>

## UDataflowSimulationSceneDescription::SetBlueprintClass

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 63 · prototype

```
UE_API void UDataflowSimulationSceneDescription::SetBlueprintClass(TSubclassOf<AActor> InBlueprintClass)
```

[Разбор связанной реализации](symbols-0133.md#sym-132465)

Комментарий исходника

```
Set the Blueprint.
```

<a id="sym-134558"></a>

## UDataflowSimulationSceneDescription::GetBlueprintClass

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 66 · prototype

```
UE_API const TSubclassOf<AActor> & UDataflowSimulationSceneDescription::GetBlueprintClass() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132466)

Комментарий исходника

```
Return the Blueprint.
```

<a id="sym-134559"></a>

## UDataflowSimulationSceneDescription::GenerateGeometryCache

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 111 · prototype

```
UE_API void UDataflowSimulationSceneDescription::GenerateGeometryCache()
```

[Разбор связанной реализации](symbols-0133.md#sym-132460)

Комментарий исходника

```
Interpolates and saves geometry cache from Chaos cache
```

<a id="sym-134560"></a>

## UDataflowSimulationSceneDescription::NewGeometryCache

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 115 · prototype

```
UE_API void UDataflowSimulationSceneDescription::NewGeometryCache()
```

[Разбор связанной реализации](symbols-0133.md#sym-132463)

Комментарий исходника

```
Creates a new geometry cache file
```

<a id="sym-134561"></a>

## UDataflowSimulationSceneDescription::PreEditChange

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 123 · prototype

```
void UDataflowSimulationSceneDescription::PreEditChange(class FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0133.md#sym-132467)

Комментарий исходника

```
~ UObject Interface
```

<a id="sym-134562"></a>

## UDataflowSimulationSceneDescription::PostEditChangeProperty

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 124 · prototype

```
void UDataflowSimulationSceneDescription::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0133.md#sym-132468)

<a id="sym-134563"></a>

## UDataflowSimulationSceneDescription::PostTransacted

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 125 · prototype

```
void UDataflowSimulationSceneDescription::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0133.md#sym-132469)

<a id="sym-134564"></a>

## UDataflowSimulationSceneDescription::BeginDestroy

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 126 · prototype

```
void UDataflowSimulationSceneDescription::BeginDestroy()
```

[Разбор связанной реализации](symbols-0133.md#sym-132470)

<a id="sym-134565"></a>

## UDataflowSimulationSceneDescription::OnBlueprintClassPreChanged

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 128 · prototype

```
void UDataflowSimulationSceneDescription::OnBlueprintClassPreChanged()
```

[Разбор связанной реализации](symbols-0133.md#sym-132471)

<a id="sym-134566"></a>

## UDataflowSimulationSceneDescription::OnBlueprintClassPostChanged

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 129 · prototype

```
void UDataflowSimulationSceneDescription::OnBlueprintClassPostChanged()
```

[Разбор связанной реализации](symbols-0133.md#sym-132472)

<a id="sym-134567"></a>

## UDataflowSimulationSceneDescription::UpdateBlueprintVariables

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 130 · prototype

```
void UDataflowSimulationSceneDescription::UpdateBlueprintVariables(class UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0133.md#sym-132473)

<a id="sym-134568"></a>

## UDataflowSimulationSceneDescription::RegisterOnBlueprintCompiledDelegate

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 131 · prototype

```
void UDataflowSimulationSceneDescription::RegisterOnBlueprintCompiledDelegate()
```

[Разбор связанной реализации](symbols-0133.md#sym-132474)

<a id="sym-134569"></a>

## UDataflowSimulationSceneDescription::UnregisterOnBlueprintCompiledDelegate

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 132 · prototype

```
void UDataflowSimulationSceneDescription::UnregisterOnBlueprintCompiledDelegate()
```

[Разбор связанной реализации](symbols-0133.md#sym-132475)

<a id="sym-134570"></a>

## FDataflowSimulationScene::FDataflowSimulationScene

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 148 · prototype

```
UE_API FDataflowSimulationScene::FDataflowSimulationScene(FPreviewScene::ConstructionValues ConstructionValues,UDataflowEditor * Editor)
```

[Разбор связанной реализации](symbols-0133.md#sym-132426)

<a id="sym-134571"></a>

## FDataflowSimulationScene::AddReferencedObjects

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 151 · prototype

```
UE_API void FDataflowSimulationScene::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0133.md#sym-132456)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-134572"></a>

## FDataflowSimulationScene::~FDataflowSimulationScene

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 153 · prototype

```
UE_API FDataflowSimulationScene::~FDataflowSimulationScene()
```

[Разбор связанной реализации](symbols-0133.md#sym-132428)

<a id="sym-134573"></a>

## FDataflowSimulationScene::OnObjectsReinstanced

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 156 · prototype

```
UE_API void FDataflowSimulationScene::OnObjectsReinstanced(const TMap<UObject *,UObject * > & ObjectsMap)
```

[Разбор связанной реализации](symbols-0133.md#sym-132427)

Комментарий исходника

```
Functions that will be triggered when objects will be reinstanced (BP compilation)
```

<a id="sym-134574"></a>

## FDataflowSimulationScene::TickDataflowScene

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 159 · prototype

```
UE_API void FDataflowSimulationScene::TickDataflowScene(const float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0133.md#sym-132455)

Комментарий исходника

```
Tick data flow scene
```

<a id="sym-134575"></a>

## FDataflowSimulationScene::CanRunSimulation

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 162 · function

```
bool FDataflowSimulationScene::CanRunSimulation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 162–162

```
162 Возвращает true
```

<a id="sym-134576"></a>

## FDataflowSimulationScene::GetBoundingBox

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 165 · prototype

```
UE_API FBox FDataflowSimulationScene::GetBoundingBox() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132453)

Комментарий исходника

```
Get the bounding box for the selected components or the entire sim scene
```

<a id="sym-134577"></a>

## FDataflowSimulationScene::GetPreviewSceneDescription

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 168 · function

```
UDataflowSimulationSceneDescription * FDataflowSimulationScene::GetPreviewSceneDescription() const
```

AST · строки 168–168

```
168 Возвращает SceneDescription
```

<a id="sym-134578"></a>

## FDataflowSimulationScene::CreateSimulationScene

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 171 · prototype

```
UE_API void FDataflowSimulationScene::CreateSimulationScene()
```

[Разбор связанной реализации](symbols-0133.md#sym-132445)

Комментарий исходника

```
Create all the simulation world components and instances
```

<a id="sym-134579"></a>

## FDataflowSimulationScene::ResetSimulationScene

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 174 · prototype

```
UE_API void FDataflowSimulationScene::ResetSimulationScene()
```

[Разбор связанной реализации](symbols-0133.md#sym-132431)

Комментарий исходника

```
Reset all the simulation world components and instances
```

<a id="sym-134580"></a>

## FDataflowSimulationScene::PauseSimulationScene

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 177 · prototype

```
UE_API void FDataflowSimulationScene::PauseSimulationScene() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132434)

Комментарий исходника

```
Pause the simulation
```

<a id="sym-134581"></a>

## FDataflowSimulationScene::StartSimulationScene

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 180 · prototype

```
UE_API void FDataflowSimulationScene::StartSimulationScene() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132435)

Комментарий исходника

```
Start the simulation
```

<a id="sym-134582"></a>

## FDataflowSimulationScene::StepSimulationScene

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 183 · prototype

```
UE_API void FDataflowSimulationScene::StepSimulationScene() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132436)

Комментарий исходника

```
Step the simulation
```

<a id="sym-134583"></a>

## FDataflowSimulationScene::IsSimulationEnabled

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 186 · prototype

```
UE_API bool FDataflowSimulationScene::IsSimulationEnabled() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132438)

Комментарий исходника

```
Gets whether the simulation is running
```

<a id="sym-134584"></a>

## FDataflowSimulationScene::SetSimulationEnabled

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 189 · prototype

```
UE_API void FDataflowSimulationScene::SetSimulationEnabled(bool bEnable) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132439)

Комментарий исходника

```
Sets whether the simulation should be enabled or not
```

<a id="sym-134585"></a>

## FDataflowSimulationScene::HasCachingEnabled

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 192 · prototype

```
UE_API bool FDataflowSimulationScene::HasCachingEnabled() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132437)

Комментарий исходника

```
Check if caching is enabled or not
```

<a id="sym-134586"></a>

## FDataflowSimulationScene::RebuildSimulationScene

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 195 · prototype

```
UE_API void FDataflowSimulationScene::RebuildSimulationScene()
```

[Разбор связанной реализации](symbols-0133.md#sym-132440)

Комментарий исходника

```
Rebuild the simulation scene
```

<a id="sym-134587"></a>

## FDataflowSimulationScene::HasRenderableGeometry

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 198 · function

```
bool FDataflowSimulationScene::HasRenderableGeometry()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 198–198

```
198 Возвращает true
```

<a id="sym-134588"></a>

## FDataflowSimulationScene::SceneDescriptionPropertyChanged

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 201 · prototype

```
UE_API void FDataflowSimulationScene::SceneDescriptionPropertyChanged(const FName & PropertyName)
```

[Разбор связанной реализации](symbols-0133.md#sym-132457)

Комментарий исходника

```
Update Scene in response to the SceneDescription changing
```

<a id="sym-134589"></a>

## FDataflowSimulationScene::RecordSimulationCache

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 204 · prototype

```
UE_API void FDataflowSimulationScene::RecordSimulationCache()
```

[Разбор связанной реализации](symbols-0133.md#sym-132447)

Комментарий исходника

```
Record the simulation cache
```

<a id="sym-134590"></a>

## FDataflowSimulationScene::UpdateSimulationCache

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 207 · prototype

```
UE_API void FDataflowSimulationScene::UpdateSimulationCache()
```

[Разбор связанной реализации](symbols-0133.md#sym-132448)

Комментарий исходника

```
Update the simulation cache
```

<a id="sym-134591"></a>

## FDataflowSimulationScene::GetTimeRange

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 210 · function

```
const FVector2f & FDataflowSimulationScene::GetTimeRange() const
```

Границы Ctags · строки 210–210

```
210 Возвращает TimeRange
```

<a id="sym-134592"></a>

## FDataflowSimulationScene::SetTimeRange

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 213 · prototype

```
void FDataflowSimulationScene::SetTimeRange(const FVector2f & NewTimeRange)
```

[Разбор связанной реализации](symbols-0133.md#sym-132449)

Комментарий исходника

```
Set the simulation time range
```

<a id="sym-134593"></a>

## FDataflowSimulationScene::GetNumFrames

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 216 · function

```
const int32 & FDataflowSimulationScene::GetNumFrames() const
```

Границы Ctags · строки 216–216

```
216 Возвращает NumFrames
```

<a id="sym-134594"></a>

## FDataflowSimulationScene::GetFrameRate

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 219 · function

```
const int32 FDataflowSimulationScene::GetFrameRate() const
```

AST · строки 219–219

```
219 Возвращает SceneDescription->CacheParams.FrameRate
```

<a id="sym-134595"></a>

## FDataflowSimulationScene::GetSubframeRate

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 222 · function

```
const int32 FDataflowSimulationScene::GetSubframeRate() const
```

AST · строки 222–222

```
222 Возвращает SceneDescription->CacheParams.SubframeRate
```

<a id="sym-134596"></a>

## FDataflowSimulationScene::GetDeltaTime

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 225 · function

```
float FDataflowSimulationScene::GetDeltaTime() const
```

AST · строки 225–225

```
225 Возвращает DeltaTime
```

<a id="sym-134597"></a>

## FDataflowSimulationScene::GetPreviewActor

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 234 · function

```
TObjectPtr<AActor> FDataflowSimulationScene::GetPreviewActor()
```

AST · строки 234–234

```
234 Возвращает PreviewActor
```

<a id="sym-134598"></a>

## FDataflowSimulationScene::GetPreviewActor

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 235 · function

```
const TObjectPtr<AActor> FDataflowSimulationScene::GetPreviewActor() const
```

AST · строки 235–235

```
235 Возвращает PreviewActor
```

<a id="sym-134599"></a>

## FDataflowSimulationScene::SetPreviewLOD

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 238 · prototype

```
UE_API void FDataflowSimulationScene::SetPreviewLOD(int32 InLOD)
```

[Разбор связанной реализации](symbols-0133.md#sym-132450)

Комментарий исходника

```
LOD for preview actor components
```

<a id="sym-134600"></a>

## FDataflowSimulationScene::GetPreviewLOD

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 239 · prototype

```
UE_API int32 FDataflowSimulationScene::GetPreviewLOD() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132452)

<a id="sym-134601"></a>

## FDataflowSimulationScene::IsSimulationLocked

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 242 · function

```
bool FDataflowSimulationScene::IsSimulationLocked() const
```

AST · строки 242–242

```
242 Возвращает bIsSimulationLocked
```

<a id="sym-134602"></a>

## FDataflowSimulationScene::SetSimulationLocked

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 245 · prototype

```
void FDataflowSimulationScene::SetSimulationLocked(const bool bSimulationLocked,const bool bIsPlaying)
```

[Разбор связанной реализации](symbols-0133.md#sym-132433)

Комментарий исходника

```
Set the locked simulation flag
```

<a id="sym-134603"></a>

## FDataflowSimulationScene::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 247 · prototype

```
FDataflowSimulationScene::DECLARE_MULTICAST_DELEGATE_OneParam(FOnTimeRangeUpdated,const FDataflowSimulationScene &)
```

Явное объявление · строки 247–247

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTimeRangeUpdated,const FDataflowSimulationScene &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-134604"></a>

## FDataflowSimulationScene::BindSceneSelection

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 254 · prototype

```
UE_API void FDataflowSimulationScene::BindSceneSelection()
```

[Разбор связанной реализации](symbols-0133.md#sym-132441)

Комментарий исходника

```
Bind the scene selection to the components
```

<a id="sym-134605"></a>

## FDataflowSimulationScene::UnbindSceneSelection

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 257 · prototype

```
UE_API void FDataflowSimulationScene::UnbindSceneSelection()
```

[Разбор связанной реализации](symbols-0133.md#sym-132430)

Комментарий исходника

```
Unbind the scene selection from the components
```

<a id="sym-134606"></a>

## FDataflowSimulationScene::ReadPreviewPropertiesFromDataflowOwner

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 260 · prototype

```
void FDataflowSimulationScene::ReadPreviewPropertiesFromDataflowOwner()
```

[Разбор связанной реализации](symbols-0133.md#sym-132458)

Комментарий исходника

```
Sync the blueprint preview properties with the edited asset.
```

<a id="sym-134607"></a>

## FDataflowSimulationScene::WritePreviewPropertiesToDataflowOwner

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 263 · prototype

```
void FDataflowSimulationScene::WritePreviewPropertiesToDataflowOwner() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132459)

Комментарий исходника

```
Sync the blueprint preview properties with the edited asset.
```

<a id="sym-134608"></a>

## FDataflowSimulationScene::UpdateTimelinedataFromAnimations

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 265 · prototype

```
void FDataflowSimulationScene::UpdateTimelinedataFromAnimations()
```

[Разбор связанной реализации](symbols-0133.md#sym-132442)

<a id="sym-134609"></a>

## FDataflowSimulationScene::BroadcastTimeRangeUpdated

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 268 · prototype

```
void FDataflowSimulationScene::BroadcastTimeRangeUpdated()
```

[Разбор связанной реализации](symbols-0133.md#sym-132444)

Комментарий исходника

```
Recompute NumFrames from TimeRange and broadcast OnTimeRangeUpdated.
```

<a id="sym-134610"></a>

## FDataflowSimulationScene::OnEditorContentPropertyChanged

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationScene.h, строка 272 · prototype

```
void FDataflowSimulationScene::OnEditorContentPropertyChanged(UObject * Object,struct FPropertyChangedEvent & Event)
```

[Разбор связанной реализации](symbols-0133.md#sym-132429)

Комментарий исходника

```
Called when any UObject property changes - filters for animation changes on our editor content
```

<a id="sym-134611"></a>

## FDataflowSimulationViewportClient::FDataflowSimulationViewportClient

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationViewportClient.h, строка 22 · prototype

```
UE_API FDataflowSimulationViewportClient::FDataflowSimulationViewportClient(FEditorModeTools * InModeTools,TWeakPtr<FDataflowSimulationScene> InSimulationScene,const bool bCouldTickScene,const TWeakPtr<SEditorViewport> InEditorViewportWidget=nullptr)
```

[Разбор связанной реализации](symbols-0133.md#sym-132522)

<a id="sym-134612"></a>

## FDataflowSimulationViewportClient::~FDataflowSimulationViewportClient

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationViewportClient.h, строка 25 · prototype

```
UE_API FDataflowSimulationViewportClient::~FDataflowSimulationViewportClient()
```

[Разбор связанной реализации](symbols-0133.md#sym-132523)

<a id="sym-134613"></a>

## FDataflowSimulationViewportClient::SetDataflowEditorToolkit

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationViewportClient.h, строка 28 · prototype

```
UE_API void FDataflowSimulationViewportClient::SetDataflowEditorToolkit(TWeakPtr<FDataflowEditorToolkit> DataflowToolkit)
```

[Разбор связанной реализации](symbols-0133.md#sym-132524)

Комментарий исходника

```
Set the data flow toolkit used to create the client
```

<a id="sym-134614"></a>

## FDataflowSimulationViewportClient::GetDataflowEditorToolkit

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationViewportClient.h, строка 31 · function

```
const TWeakPtr<FDataflowEditorToolkit> & FDataflowSimulationViewportClient::GetDataflowEditorToolkit() const
```

Границы Ctags · строки 31–31

```
31 Возвращает DataflowEditorToolkitPtr
```

<a id="sym-134615"></a>

## FDataflowSimulationViewportClient::SetToolCommandList

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationViewportClient.h, строка 34 · prototype

```
UE_API void FDataflowSimulationViewportClient::SetToolCommandList(TWeakPtr<FUICommandList> ToolCommandList)
```

[Разбор связанной реализации](symbols-0133.md#sym-132525)

Комментарий исходника

```
Set the tool command list
```

<a id="sym-134616"></a>

## FDataflowSimulationViewportClient::GetReferencerName

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationViewportClient.h, строка 37 · function

```
FString FDataflowSimulationViewportClient::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FDataflowSimulationViewportClient". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает TEXT("FDataflowSimulationViewportClient")
```

<a id="sym-134617"></a>

## FDataflowSimulationViewportClient::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationViewportClient.h, строка 39 · prototype

```
FDataflowSimulationViewportClient::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnSelectionChangedMulticast,const TArray<UPrimitiveComponent * > &,const TArray<FDataflowBaseElement * > &)
```

Явное объявление · строки 39–39

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSelectionChangedMulticast,const TArray<UPrimitiveComponent * > &,const TArray<FDataflowBaseElement * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-134618"></a>

## FDataflowSimulationViewportClient::IsDataflowEditorTabActive

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationViewportClient.h, строка 43 · prototype

```
bool FDataflowSimulationViewportClient::IsDataflowEditorTabActive() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132526)

<a id="sym-134619"></a>

## FDataflowSimulationViewportClient::OnViewportClicked

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationViewportClient.h, строка 46 · prototype

```
UE_API void FDataflowSimulationViewportClient::OnViewportClicked(HHitProxy * HitProxy)
```

[Разбор связанной реализации](symbols-0133.md#sym-132529)

Комментарий исходника

```
FDataflowEditorViewportClientBase
```

<a id="sym-134620"></a>

## FDataflowSimulationViewportClient::Tick

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationViewportClient.h, строка 49 · prototype

```
UE_API void FDataflowSimulationViewportClient::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0133.md#sym-132527)

Комментарий исходника

```
FEditorViewportClient interface
```

<a id="sym-134621"></a>

## FDataflowSimulationViewportClient::ProcessClick

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationViewportClient.h, строка 50 · prototype

```
UE_API void FDataflowSimulationViewportClient::ProcessClick(FSceneView & View,HHitProxy * HitProxy,FKey Key,EInputEvent Event,uint32 HitX,uint32 HitY)
```

[Разбор связанной реализации](symbols-0133.md#sym-132528)

<a id="sym-134622"></a>

## FDataflowSimulationViewportClient::Draw

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationViewportClient.h, строка 51 · prototype

```
UE_API void FDataflowSimulationViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0133.md#sym-132530)

<a id="sym-134623"></a>

## FDataflowSimulationViewportClient::DrawCanvas

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationViewportClient.h, строка 52 · prototype

```
UE_API void FDataflowSimulationViewportClient::DrawCanvas(FViewport & InViewport,FSceneView & View,FCanvas & Canvas)
```

[Разбор связанной реализации](symbols-0133.md#sym-132531)

<a id="sym-134624"></a>

## UE::Dataflow::IDataflowSimulationVisualization::~IDataflowSimulationVisualization

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationVisualization.h, строка 22 · prototype

```
UE::Dataflow::IDataflowSimulationVisualization::~IDataflowSimulationVisualization()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-134625"></a>

## UE::Dataflow::IDataflowSimulationVisualization::GetName

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationVisualization.h, строка 24 · prototype

```
FName UE::Dataflow::IDataflowSimulationVisualization::GetName() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-134626"></a>

## UE::Dataflow::IDataflowSimulationVisualization::ExtendSimulationVisualizationMenu

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationVisualization.h, строка 25 · function

```
void UE::Dataflow::IDataflowSimulationVisualization::ExtendSimulationVisualizationMenu(const TSharedPtr<FDataflowSimulationViewportClient> & ViewportClient,FMenuBuilder & MenuBuilder)
```

Границы Ctags · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-134627"></a>

## UE::Dataflow::IDataflowSimulationVisualization::Draw

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationVisualization.h, строка 26 · function

```
void UE::Dataflow::IDataflowSimulationVisualization::Draw(const FDataflowSimulationScene * SimulationScene,FPrimitiveDrawInterface * PDI)
```

Границы Ctags · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-134628"></a>

## UE::Dataflow::IDataflowSimulationVisualization::DrawCanvas

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationVisualization.h, строка 27 · function

```
void UE::Dataflow::IDataflowSimulationVisualization::DrawCanvas(const FDataflowSimulationScene * SimulationScene,FCanvas * Canvas,const FSceneView * SceneView)
```

Границы Ctags · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-134629"></a>

## UE::Dataflow::IDataflowSimulationVisualization::GetDisplayString

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationVisualization.h, строка 28 · function

```
FText UE::Dataflow::IDataflowSimulationVisualization::GetDisplayString(const FDataflowSimulationScene * SimulationScene) const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает FText()
```

<a id="sym-134630"></a>

## UE::Dataflow::IDataflowSimulationVisualization::SimulationSceneUpdated

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationVisualization.h, строка 29 · function

```
void UE::Dataflow::IDataflowSimulationVisualization::SimulationSceneUpdated(const FDataflowSimulationScene * SimulationScene)
```

Границы Ctags · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-134631"></a>

## UE::Dataflow::FDataflowSimulationVisualizationRegistry::GetInstance

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationVisualization.h, строка 37 · prototype

```
FDataflowSimulationVisualizationRegistry & UE::Dataflow::FDataflowSimulationVisualizationRegistry::GetInstance()
```

[Разбор связанной реализации](symbols-0133.md#sym-132532)

Комментарий исходника

```
FLazySingleton
```

<a id="sym-134632"></a>

## UE::Dataflow::FDataflowSimulationVisualizationRegistry::TearDown

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationVisualization.h, строка 38 · prototype

```
void UE::Dataflow::FDataflowSimulationVisualizationRegistry::TearDown()
```

[Разбор связанной реализации](symbols-0133.md#sym-132533)

<a id="sym-134633"></a>

## UE::Dataflow::FDataflowSimulationVisualizationRegistry::RegisterVisualization

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationVisualization.h, строка 40 · prototype

```
void UE::Dataflow::FDataflowSimulationVisualizationRegistry::RegisterVisualization(TUniquePtr<IDataflowSimulationVisualization> && Visualization)
```

[Разбор связанной реализации](symbols-0133.md#sym-132534)

<a id="sym-134634"></a>

## UE::Dataflow::FDataflowSimulationVisualizationRegistry::DeregisterVisualization

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationVisualization.h, строка 41 · prototype

```
void UE::Dataflow::FDataflowSimulationVisualizationRegistry::DeregisterVisualization(const FName & VisualizationName)
```

[Разбор связанной реализации](symbols-0133.md#sym-132535)

<a id="sym-134635"></a>

## UE::Dataflow::FDataflowSimulationVisualizationRegistry::GetVisualizations

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationVisualization.h, строка 43 · prototype

```
const TMap<FName,TUniquePtr<IDataflowSimulationVisualization>> & UE::Dataflow::FDataflowSimulationVisualizationRegistry::GetVisualizations() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132536)

<a id="sym-134636"></a>

## UE::Dataflow::FDataflowSimulationVisualizationRegistry::GetVisualization

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowSimulationVisualization.h, строка 44 · prototype

```
const IDataflowSimulationVisualization * UE::Dataflow::FDataflowSimulationVisualizationRegistry::GetVisualization(const FName & VisualizationOption) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132537)

<a id="sym-134637"></a>

## FDataflowTemplateRegistry::Get

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTemplateRegistry.h, строка 83 · prototype

```
FDataflowTemplateRegistry & FDataflowTemplateRegistry::Get()
```

[Разбор связанной реализации](symbols-0133.md#sym-132570)

<a id="sym-134638"></a>

## FDataflowTemplateRegistry::RegisterTemplateAsset

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTemplateRegistry.h, строка 90 · prototype

```
void FDataflowTemplateRegistry::RegisterTemplateAsset(const UClass * AssetClass,FDataflowTemplateAssetRegistration Registration)
```

[Разбор связанной реализации](symbols-0133.md#sym-132571)

Комментарий исходника

```
Register a single UDataflow asset as a template for the given asset class.
Registrations are visible for subclasses of AssetClass.
Safe to call from any module's StartupModule (game thread only).
```

<a id="sym-134639"></a>

## FDataflowTemplateRegistry::RegisterTemplateFolder

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTemplateRegistry.h, строка 97 · prototype

```
void FDataflowTemplateRegistry::RegisterTemplateFolder(const UClass * AssetClass,FDataflowTemplateFolderRegistration Registration)
```

[Разбор связанной реализации](symbols-0133.md#sym-132572)

Комментарий исходника

```
Register a content folder to scan for UDataflow template assets for a given asset class.
Registrations are also visible when the picker is opened for any subclass of AssetClass.
Safe to call from any module's StartupModule (game thread only).
```

<a id="sym-134640"></a>

## FDataflowTemplateRegistry::GetTemplateOptions

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTemplateRegistry.h, строка 105 · prototype

```
TArray<FDataflowTemplateOption> FDataflowTemplateRegistry::GetTemplateOptions(const UClass * AssetClass,bool bAddDefaultBlankOption=true) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132573)

Комментарий исходника

```
Build template options for the given asset class by scanning all registered folders
(including those registered for parent classes, most-derived first).
A "Blank" option is always prepended.
Queries the asset registry synchronously — call from the game thread only.
```

<a id="sym-134641"></a>

## UE::Dataflow::FDataflowToolRegistry::IDataflowToolActionCommands::~IDataflowToolActionCommands

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowToolRegistry.h, строка 28 · prototype

```
UE::Dataflow::FDataflowToolRegistry::IDataflowToolActionCommands::~IDataflowToolActionCommands()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-134642"></a>

## UE::Dataflow::FDataflowToolRegistry::IDataflowToolActionCommands::UnbindActiveCommands

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowToolRegistry.h, строка 29 · prototype

```
void UE::Dataflow::FDataflowToolRegistry::IDataflowToolActionCommands::UnbindActiveCommands(const TSharedPtr<FUICommandList> & UICommandList) const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-134643"></a>

## UE::Dataflow::FDataflowToolRegistry::IDataflowToolActionCommands::BindCommandsForCurrentTool

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowToolRegistry.h, строка 30 · prototype

```
void UE::Dataflow::FDataflowToolRegistry::IDataflowToolActionCommands::BindCommandsForCurrentTool(const TSharedPtr<FUICommandList> & UICommandList,UInteractiveTool * Tool) const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-134644"></a>

## UE::Dataflow::FDataflowToolRegistry::Get

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowToolRegistry.h, строка 33 · prototype

```
UE_API FDataflowToolRegistry & UE::Dataflow::FDataflowToolRegistry::Get()
```

[Разбор связанной реализации](symbols-0133.md#sym-132577)

<a id="sym-134645"></a>

## UE::Dataflow::FDataflowToolRegistry::TearDown

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowToolRegistry.h, строка 34 · prototype

```
UE_API void UE::Dataflow::FDataflowToolRegistry::TearDown()
```

[Разбор связанной реализации](symbols-0133.md#sym-132578)

<a id="sym-134646"></a>

## UE::Dataflow::FDataflowToolRegistry::AddNodeToToolMapping

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowToolRegistry.h, строка 36 · prototype

```
UE_API void UE::Dataflow::FDataflowToolRegistry::AddNodeToToolMapping(const FName & NodeName,TObjectPtr<UInteractiveToolBuilder> ToolBuilder,const TSharedRef<const IDataflowToolActionCommands> & ToolActionCommands,const FSlateIcon & AddNodeButtonIcon,const FText & AddNodeButtonText,const FName & ToolCategory=FName ("General"),const FName & AddNodeConnectionType=FName ("FManagedArrayCollection"),const FName & AddNodeConnectionName=FName ("Collection"))
```

[Разбор связанной реализации](symbols-0133.md#sym-132579)

<a id="sym-134647"></a>

## UE::Dataflow::FDataflowToolRegistry::AddNodeToToolMapping

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowToolRegistry.h, строка 47 · function

```
void UE::Dataflow::FDataflowToolRegistry::AddNodeToToolMapping(const FName & NodeName,TObjectPtr<UInteractiveToolBuilder> ToolBuilder,const TSharedRef<const IDataflowToolActionCommands> & ToolActionCommands)
```

AST · строки 47–52

```
51 Вызывает AddNodeToToolMapping(NodeName, ToolBuilder, ToolActionCommands, FSlateIcon(), FText())
```

<a id="sym-134648"></a>

## UE::Dataflow::FDataflowToolRegistry::RemoveNodeToToolMapping

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowToolRegistry.h, строка 54 · prototype

```
UE_API void UE::Dataflow::FDataflowToolRegistry::RemoveNodeToToolMapping(const FName & NodeName)
```

[Разбор связанной реализации](symbols-0133.md#sym-132580)

<a id="sym-134649"></a>

## UE::Dataflow::FDataflowToolRegistry::GetNodeNames

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowToolRegistry.h, строка 56 · prototype

```
UE_API TArray<FName> UE::Dataflow::FDataflowToolRegistry::GetNodeNames() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132581)

<a id="sym-134650"></a>

## UE::Dataflow::FDataflowToolRegistry::HasToolInfoForNodeType

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowToolRegistry.h, строка 58 · function

```
bool UE::Dataflow::FDataflowToolRegistry::HasToolInfoForNodeType(const FName & NodeType) const
```

Возвращает результат NodeTypeToToolMap.Contains с аргументами NodeType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает NodeTypeToToolMap.Contains(NodeType)
```

<a id="sym-134651"></a>

## UE::Dataflow::FDataflowToolRegistry::GetAddNodeCommandForNode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowToolRegistry.h, строка 63 · prototype

```
UE_API TSharedPtr<FUICommandInfo> & UE::Dataflow::FDataflowToolRegistry::GetAddNodeCommandForNode(const FName & NodeType)
```

[Разбор связанной реализации](symbols-0133.md#sym-132582)

<a id="sym-134652"></a>

## UE::Dataflow::FDataflowToolRegistry::GetAddNodeButtonIcon

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowToolRegistry.h, строка 64 · prototype

```
UE_API const FSlateIcon & UE::Dataflow::FDataflowToolRegistry::GetAddNodeButtonIcon(const FName & NodeType) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132583)

<a id="sym-134653"></a>

## UE::Dataflow::FDataflowToolRegistry::GetAddNodeButtonText

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowToolRegistry.h, строка 65 · prototype

```
UE_API const FText & UE::Dataflow::FDataflowToolRegistry::GetAddNodeButtonText(const FName & NodeType) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132584)

<a id="sym-134654"></a>

## UE::Dataflow::FDataflowToolRegistry::GetAddNodeConnectionType

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowToolRegistry.h, строка 66 · prototype

```
UE_API const FName & UE::Dataflow::FDataflowToolRegistry::GetAddNodeConnectionType(const FName & NodeType) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132587)

<a id="sym-134655"></a>

## UE::Dataflow::FDataflowToolRegistry::GetAddNodeConnectionName

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowToolRegistry.h, строка 67 · prototype

```
UE_API const FName & UE::Dataflow::FDataflowToolRegistry::GetAddNodeConnectionName(const FName & NodeType) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132588)

<a id="sym-134656"></a>

## UE::Dataflow::FDataflowToolRegistry::GetToolCommandForNode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowToolRegistry.h, строка 69 · prototype

```
UE_API TSharedPtr<FUICommandInfo> & UE::Dataflow::FDataflowToolRegistry::GetToolCommandForNode(const FName & NodeName)
```

[Разбор связанной реализации](symbols-0133.md#sym-132585)

<a id="sym-134657"></a>

## UE::Dataflow::FDataflowToolRegistry::GetToolCategoryForNode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowToolRegistry.h, строка 72 · prototype

```
UE_API const FName & UE::Dataflow::FDataflowToolRegistry::GetToolCategoryForNode(const FName & NodeName) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132586)

Комментарий исходника

```
Return the category the tool has been registered in
```

<a id="sym-134658"></a>

## UE::Dataflow::FDataflowToolRegistry::GetToolBuilderForNode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowToolRegistry.h, строка 74 · prototype

```
UE_API UInteractiveToolBuilder * UE::Dataflow::FDataflowToolRegistry::GetToolBuilderForNode(const FName & NodeName)
```

[Разбор связанной реализации](symbols-0133.md#sym-132589)

<a id="sym-134659"></a>

## UE::Dataflow::FDataflowToolRegistry::GetToolBuilderForNode

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowToolRegistry.h, строка 75 · prototype

```
UE_API const UInteractiveToolBuilder * UE::Dataflow::FDataflowToolRegistry::GetToolBuilderForNode(const FName & NodeName) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132590)

<a id="sym-134660"></a>

## UE::Dataflow::FDataflowToolRegistry::UnbindActiveCommands

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowToolRegistry.h, строка 77 · prototype

```
UE_API void UE::Dataflow::FDataflowToolRegistry::UnbindActiveCommands(const TSharedPtr<FUICommandList> & UICommandList) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132591)

<a id="sym-134661"></a>

## UE::Dataflow::FDataflowToolRegistry::BindCommandsForCurrentTool

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowToolRegistry.h, строка 78 · prototype

```
UE_API void UE::Dataflow::FDataflowToolRegistry::BindCommandsForCurrentTool(const TSharedPtr<FUICommandList> & UICommandList,UInteractiveTool * Tool) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132592)

<a id="sym-134662"></a>

## FDataflowOutlinerTreeItem::~FDataflowOutlinerTreeItem

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 33 · prototype

```
FDataflowOutlinerTreeItem::~FDataflowOutlinerTreeItem()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-134663"></a>

## FDataflowOutlinerTreeItem::MakeTreeRowWidget

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 34 · prototype

```
TSharedRef<ITableRow> FDataflowOutlinerTreeItem::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,bool bIsPinned=false)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-134664"></a>

## FDataflowOutlinerTreeItem::GetChildren

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 35 · prototype

```
void FDataflowOutlinerTreeItem::GetChildren(FDataflowOutlinerTreeItemList & OutChildren)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-134665"></a>

## FDataflowOutlinerTreeItem::GetBoneIndex

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 37 · function

```
int32 FDataflowOutlinerTreeItem::GetBoneIndex() const
```

AST · строки 37–37

```
37 Возвращает INDEX_NONE
```

<a id="sym-134666"></a>

## FDataflowOutlinerTreeItem::GenerateContextMenu

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 39 · prototype

```
void FDataflowOutlinerTreeItem::GenerateContextMenu(UToolMenu * Menu,STransformOutliner & Outliner)
```

[Разбор связанной реализации](symbols-0133.md#sym-132621)

<a id="sym-134667"></a>

## FDataflowOutlinerTreeItemCollection::FDataflowOutlinerTreeItemCollection

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 45 · function

```
FDataflowOutlinerTreeItemCollection::FDataflowOutlinerTreeItemCollection(TSharedPtr<const FManagedArrayCollection> InCollection,FName InOutputName,TSharedPtr<STreeView<FDataflowOutlinerTreeItemPtr>> InTreeView)
```

AST · строки 45–51

```
46 Инициализирует — : Collection(InCollection) , OutputName(InOutputName) , TreeView(InTreeView)
50 Вызывает RegenerateChildren()
```

<a id="sym-134668"></a>

## FDataflowOutlinerTreeItemCollection::~FDataflowOutlinerTreeItemCollection

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 53 · prototype

```
FDataflowOutlinerTreeItemCollection::~FDataflowOutlinerTreeItemCollection()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-134669"></a>

## FDataflowOutlinerTreeItemCollection::MakeTreeRowWidget

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 56 · prototype

```
TSharedRef<ITableRow> FDataflowOutlinerTreeItemCollection::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,bool bIsPinned=false)
```

[Разбор связанной реализации](symbols-0133.md#sym-132623)

Комментарий исходника

```
FDataflowOutlinerTreeItem interface
```

<a id="sym-134670"></a>

## FDataflowOutlinerTreeItemCollection::GetChildren

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 57 · prototype

```
void FDataflowOutlinerTreeItemCollection::GetChildren(FDataflowOutlinerTreeItemList & OutChildren)
```

[Разбор связанной реализации](symbols-0133.md#sym-132624)

<a id="sym-134671"></a>

## FDataflowOutlinerTreeItemCollection::GetItemFromBoneIndex

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 59 · prototype

```
FDataflowOutlinerTreeItemPtr FDataflowOutlinerTreeItemCollection::GetItemFromBoneIndex(int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132625)

<a id="sym-134672"></a>

## FDataflowOutlinerTreeItemCollection::GetChildrenForBone

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 61 · prototype

```
void FDataflowOutlinerTreeItemCollection::GetChildrenForBone(FDataflowOutlinerTreeItemBone & BoneItem,FDataflowOutlinerTreeItemList & OutChildren) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132626)

<a id="sym-134673"></a>

## FDataflowOutlinerTreeItemCollection::HasChildrenForBone

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 62 · prototype

```
bool FDataflowOutlinerTreeItemCollection::HasChildrenForBone(const FDataflowOutlinerTreeItemBone & BoneItem) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132627)

<a id="sym-134674"></a>

## FDataflowOutlinerTreeItemCollection::ExpandAll

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 64 · prototype

```
void FDataflowOutlinerTreeItemCollection::ExpandAll()
```

[Разбор связанной реализации](symbols-0133.md#sym-132628)

<a id="sym-134675"></a>

## FDataflowOutlinerTreeItemCollection::RegenerateChildren

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 65 · prototype

```
void FDataflowOutlinerTreeItemCollection::RegenerateChildren()
```

[Разбор связанной реализации](symbols-0133.md#sym-132630)

<a id="sym-134676"></a>

## FDataflowOutlinerTreeItemCollection::RequestTreeRefresh

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 66 · prototype

```
void FDataflowOutlinerTreeItemCollection::RequestTreeRefresh()
```

[Разбор связанной реализации](symbols-0133.md#sym-132631)

<a id="sym-134677"></a>

## FDataflowOutlinerTreeItemCollection::ExpandByLevel

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 67 · prototype

```
void FDataflowOutlinerTreeItemCollection::ExpandByLevel(const int32 InLevel)
```

[Разбор связанной реализации](symbols-0133.md#sym-132629)

<a id="sym-134678"></a>

## FDataflowOutlinerTreeItemCollection::GetCollection

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 69 · function

```
TSharedPtr<const FManagedArrayCollection> FDataflowOutlinerTreeItemCollection::GetCollection()
```

AST · строки 69–69

```
69 Возвращает Collection
```

<a id="sym-134679"></a>

## FDataflowOutlinerTreeItemCollection::IsValid

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 71 · prototype

```
bool FDataflowOutlinerTreeItemCollection::IsValid() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132633)

<a id="sym-134680"></a>

## FDataflowOutlinerTreeItemCollection::Invalidate

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 74 · function

```
void FDataflowOutlinerTreeItemCollection::Invalidate()
```

Выполняет присваивание bInvalidated из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–77

```
76 Записывает в bInvalidated значение true
```

<a id="sym-134681"></a>

## FDataflowOutlinerTreeItemCollection::FilterBoneIndex

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 80 · prototype

```
bool FDataflowOutlinerTreeItemCollection::FilterBoneIndex(int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132632)

<a id="sym-134682"></a>

## FDataflowOutlinerTreeItemBone::FDataflowOutlinerTreeItemBone

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 99 · function

```
FDataflowOutlinerTreeItemBone::FDataflowOutlinerTreeItemBone(const int32 InBoneIndex,FDataflowOutlinerTreeItemCollection * InParentCollectionItem)
```

AST · строки 99–103

```
100 Инициализирует — : BoneIndex(InBoneIndex) , ParentCollectionItem(InParentCollectionItem) , ItemColor(FSlateColor::UseForeground())
103 Пустое тело функции.
```

<a id="sym-134683"></a>

## FDataflowOutlinerTreeItemBone::MakeTreeRowWidget

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 106 · prototype

```
TSharedRef<ITableRow> FDataflowOutlinerTreeItemBone::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,bool bIsPinned=false)
```

[Разбор связанной реализации](symbols-0133.md#sym-132636)

Комментарий исходника

```
FDataflowOutlinerTreeItem interface
```

<a id="sym-134684"></a>

## FDataflowOutlinerTreeItemBone::MakeIndexColumnWidget

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 107 · prototype

```
TSharedRef<SWidget> FDataflowOutlinerTreeItemBone::MakeIndexColumnWidget() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132638)

<a id="sym-134685"></a>

## FDataflowOutlinerTreeItemBone::MakeEmptyColumnWidget

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 109 · prototype

```
TSharedRef<SWidget> FDataflowOutlinerTreeItemBone::MakeEmptyColumnWidget() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132639)

Комментарий исходника

```
TSharedRef<SWidget> MakeSimulationTypeColumnWidget() const;
```

<a id="sym-134686"></a>

## FDataflowOutlinerTreeItemBone::GetChildren

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 111 · prototype

```
void FDataflowOutlinerTreeItemBone::GetChildren(FDataflowOutlinerTreeItemList & OutChildren)
```

[Разбор связанной реализации](symbols-0133.md#sym-132640)

<a id="sym-134687"></a>

## FDataflowOutlinerTreeItemBone::IsValidBone

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 112 · prototype

```
bool FDataflowOutlinerTreeItemBone::IsValidBone() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132637)

<a id="sym-134688"></a>

## FDataflowOutlinerTreeItemBone::GetBoneIndex

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 113 · function

```
int32 FDataflowOutlinerTreeItemBone::GetBoneIndex() const
```

AST · строки 113–113

```
113 Возвращает BoneIndex
```

<a id="sym-134689"></a>

## FDataflowOutlinerTreeItemBone::GetItemColor

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 114 · function

```
FSlateColor FDataflowOutlinerTreeItemBone::GetItemColor() const
```

AST · строки 114–114

```
114 Возвращает ItemColor
```

<a id="sym-134690"></a>

## FDataflowOutlinerTreeItemBone::HasChildren

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 115 · prototype

```
bool FDataflowOutlinerTreeItemBone::HasChildren() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132641)

<a id="sym-134691"></a>

## FDataflowOutlinerTreeItemBone::GetCollection

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 116 · prototype

```
TSharedPtr<const FManagedArrayCollection> FDataflowOutlinerTreeItemBone::GetCollection() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132634)

<a id="sym-134692"></a>

## FDataflowOutlinerTreeItemBone::UpdateItemColorFromCollection

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 121 · prototype

```
void FDataflowOutlinerTreeItemBone::UpdateItemColorFromCollection()
```

[Разбор связанной реализации](symbols-0133.md#sym-132635)

<a id="sym-134693"></a>

## STransformOutlinerRow::SLATE_BEGIN_ARGS

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 134 · function

```
STransformOutlinerRow::SLATE_BEGIN_ARGS(STransformOutlinerRow)
```

AST · строки 134–134

```
134 Пустое тело функции.
```

<a id="sym-134694"></a>

## STransformOutlinerRow::SLATE_END_ARGS

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 135 · prototype

```
STransformOutlinerRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-134695"></a>

## STransformOutlinerRow::Construct

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 139 · function

```
void STransformOutlinerRow::Construct(const FArguments & InArgs,TSharedRef<STableViewBase> OwnerTableView,FDataflowOutlinerTreeItemBonePtr InItemToEdit)
```

AST · строки 139–146

```
141 Записывает в Item значение InItemToEdit
142 Вызывает SMultiColumnTableRow<FDataflowOutlinerTreeItemBonePtr>::Construct( FSuperRowType::FArguments() .Style(&FStarshipCoreStyle::GetCoreStyle().GetWidgetStyle<FTableRowStyle>("TableView.AlternatingRow")) , OwnerTableView)
```

<a id="sym-134696"></a>

## STransformOutliner::SLATE_BEGIN_ARGS

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 151 · function

```
STransformOutliner::SLATE_BEGIN_ARGS(STransformOutliner)
```

AST · строки 151–151

```
151 Пустое тело функции.
```

<a id="sym-134697"></a>

## STransformOutliner::Construct

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 156 · prototype

```
void STransformOutliner::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0133.md#sym-132643)

<a id="sym-134698"></a>

## STransformOutliner::RegenerateItems

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 158 · prototype

```
void STransformOutliner::RegenerateItems()
```

[Разбор связанной реализации](symbols-0133.md#sym-132645)

<a id="sym-134699"></a>

## STransformOutliner::RegenerateHeader

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 159 · prototype

```
void STransformOutliner::RegenerateHeader()
```

[Разбор связанной реализации](symbols-0133.md#sym-132644)

<a id="sym-134700"></a>

## STransformOutliner::MakeTreeRowWidget

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 161 · prototype

```
TSharedRef<ITableRow> STransformOutliner::MakeTreeRowWidget(FDataflowOutlinerTreeItemPtr InInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0133.md#sym-132646)

<a id="sym-134701"></a>

## STransformOutliner::OnGeneratePinnedRowWidget

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 162 · prototype

```
TSharedRef<ITableRow> STransformOutliner::OnGeneratePinnedRowWidget(FDataflowOutlinerTreeItemPtr InItem,const TSharedRef<STableViewBase> & InOwnerTable,bool bPinned)
```

[Разбор связанной реализации](symbols-0133.md#sym-132647)

<a id="sym-134702"></a>

## STransformOutliner::OnGetChildren

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 163 · prototype

```
void STransformOutliner::OnGetChildren(TSharedPtr<FDataflowOutlinerTreeItem> InInfo,TArray<TSharedPtr<FDataflowOutlinerTreeItem>> & OutChildren)
```

Реализация для этой записи пока не установлена.

<a id="sym-134703"></a>

## STransformOutliner::OnOpenContextMenu

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 164 · prototype

```
TSharedPtr<SWidget> STransformOutliner::OnOpenContextMenu()
```

[Разбор связанной реализации](symbols-0133.md#sym-132649)

<a id="sym-134704"></a>

## STransformOutliner::UpdateGeometryCollection

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 166 · prototype

```
void STransformOutliner::UpdateGeometryCollection()
```

[Разбор связанной реализации](symbols-0133.md#sym-132650)

<a id="sym-134705"></a>

## STransformOutliner::SetCollection

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 167 · prototype

```
void STransformOutliner::SetCollection(const TSharedPtr<const FManagedArrayCollection> & InCollection,const FName InOutputName)
```

[Разбор связанной реализации](symbols-0133.md#sym-132651)

<a id="sym-134706"></a>

## STransformOutliner::GetBoneSelectionCount

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 168 · prototype

```
int32 STransformOutliner::GetBoneSelectionCount() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132655)

<a id="sym-134707"></a>

## STransformOutliner::ExpandAll

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 170 · prototype

```
void STransformOutliner::ExpandAll()
```

[Разбор связанной реализации](symbols-0133.md#sym-132652)

<a id="sym-134708"></a>

## STransformOutliner::ExpandRecursive

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 171 · prototype

```
void STransformOutliner::ExpandRecursive(TSharedPtr<FDataflowOutlinerTreeItem> TreeItem,bool bInExpansionState) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132654)

<a id="sym-134709"></a>

## STransformOutliner::ExpandByLevel

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 172 · prototype

```
void STransformOutliner::ExpandByLevel(const int32 InLevel)
```

[Разбор связанной реализации](symbols-0133.md#sym-132653)

<a id="sym-134710"></a>

## STransformOutliner::ContextMenuExpandAll

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 176 · prototype

```
void STransformOutliner::ContextMenuExpandAll()
```

[Разбор связанной реализации](symbols-0133.md#sym-132657)

<a id="sym-134711"></a>

## STransformOutliner::ContextMenuPreviousLevel

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 177 · prototype

```
void STransformOutliner::ContextMenuPreviousLevel()
```

[Разбор связанной реализации](symbols-0133.md#sym-132658)

<a id="sym-134712"></a>

## STransformOutliner::ContextMenuNextLevel

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 178 · prototype

```
void STransformOutliner::ContextMenuNextLevel()
```

[Разбор связанной реализации](symbols-0133.md#sym-132659)

<a id="sym-134713"></a>

## STransformOutliner::OnSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowTransformOutlinerWidget.h, строка 181 · prototype

```
void STransformOutliner::OnSelectionChanged(FDataflowOutlinerTreeItemPtr Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0133.md#sym-132656)

<a id="sym-134714"></a>

## FGeometryCollectionVerticesTreeItem::~FGeometryCollectionVerticesTreeItem

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 29 · prototype

```
FGeometryCollectionVerticesTreeItem::~FGeometryCollectionVerticesTreeItem()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-134715"></a>

## FGeometryCollectionVerticesTreeItem::MakeTreeRowWidget

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 30 · prototype

```
TSharedRef<ITableRow> FGeometryCollectionVerticesTreeItem::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,bool bIsPinned=false)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-134716"></a>

## FGeometryCollectionVerticesTreeItem::GetChildren

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 31 · prototype

```
void FGeometryCollectionVerticesTreeItem::GetChildren(FGeometryCollectionVerticesTreeItemList & OutChildren)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-134717"></a>

## FGeometryCollectionVerticesTreeItem::GetVertexIndex

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 33 · function

```
int32 FGeometryCollectionVerticesTreeItem::GetVertexIndex() const
```

AST · строки 33–33

```
33 Возвращает INDEX_NONE
```

<a id="sym-134718"></a>

## FGeometryCollectionVerticesTreeItem::GenerateContextMenu

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 35 · prototype

```
void FGeometryCollectionVerticesTreeItem::GenerateContextMenu(UToolMenu * Menu,SVerticesOutliner & Outliner)
```

[Разбор связанной реализации](symbols-0133.md#sym-132674)

<a id="sym-134719"></a>

## FGeometryCollectionVerticesTreeItemGeometry::FGeometryCollectionVerticesTreeItemGeometry

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 41 · function

```
FGeometryCollectionVerticesTreeItemGeometry::FGeometryCollectionVerticesTreeItemGeometry(TSharedPtr<const FManagedArrayCollection> InCollection,int32 InGeoemtryIdx,TSharedPtr<STreeView<FGeometryCollectionVerticesTreeItemPtr>> InTreeView)
```

AST · строки 41–47

```
42 Инициализирует — : Collection(InCollection) , GeometryIdx(InGeoemtryIdx) , TreeView(InTreeView)
46 Вызывает RegenerateChildren()
```

<a id="sym-134720"></a>

## FGeometryCollectionVerticesTreeItemGeometry::~FGeometryCollectionVerticesTreeItemGeometry

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 49 · prototype

```
FGeometryCollectionVerticesTreeItemGeometry::~FGeometryCollectionVerticesTreeItemGeometry()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-134721"></a>

## FGeometryCollectionVerticesTreeItemGeometry::MakeTreeRowWidget

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 52 · prototype

```
TSharedRef<ITableRow> FGeometryCollectionVerticesTreeItemGeometry::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,bool bIsPinned=false)
```

[Разбор связанной реализации](symbols-0133.md#sym-132675)

Комментарий исходника

```
FGeometryCollectionVerticesTreeItem interface
```

<a id="sym-134722"></a>

## FGeometryCollectionVerticesTreeItemGeometry::GetChildren

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 53 · prototype

```
void FGeometryCollectionVerticesTreeItemGeometry::GetChildren(FGeometryCollectionVerticesTreeItemList & OutChildren)
```

[Разбор связанной реализации](symbols-0133.md#sym-132676)

<a id="sym-134723"></a>

## FGeometryCollectionVerticesTreeItemGeometry::GetItemFromVertexIndex

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 55 · prototype

```
FGeometryCollectionVerticesTreeItemPtr FGeometryCollectionVerticesTreeItemGeometry::GetItemFromVertexIndex(int32 InVertexIndex) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132677)

<a id="sym-134724"></a>

## FGeometryCollectionVerticesTreeItemGeometry::GetChildrenForVertex

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 57 · prototype

```
void FGeometryCollectionVerticesTreeItemGeometry::GetChildrenForVertex(FGeometryCollectionVerticesTreeItemVertex & VertexItem,FGeometryCollectionVerticesTreeItemList & OutChildren) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132678)

<a id="sym-134725"></a>

## FGeometryCollectionVerticesTreeItemGeometry::HasChildrenForVertex

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 58 · prototype

```
bool FGeometryCollectionVerticesTreeItemGeometry::HasChildrenForVertex(const FGeometryCollectionVerticesTreeItemVertex & VertexItem) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132679)

<a id="sym-134726"></a>

## FGeometryCollectionVerticesTreeItemGeometry::ExpandAll

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 60 · prototype

```
void FGeometryCollectionVerticesTreeItemGeometry::ExpandAll()
```

[Разбор связанной реализации](symbols-0133.md#sym-132680)

<a id="sym-134727"></a>

## FGeometryCollectionVerticesTreeItemGeometry::RegenerateChildren

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 61 · prototype

```
void FGeometryCollectionVerticesTreeItemGeometry::RegenerateChildren()
```

[Разбор связанной реализации](symbols-0133.md#sym-132681)

<a id="sym-134728"></a>

## FGeometryCollectionVerticesTreeItemGeometry::RequestTreeRefresh

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 62 · prototype

```
void FGeometryCollectionVerticesTreeItemGeometry::RequestTreeRefresh()
```

[Разбор связанной реализации](symbols-0133.md#sym-132682)

<a id="sym-134729"></a>

## FGeometryCollectionVerticesTreeItemGeometry::GetCollection

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 64 · function

```
TSharedPtr<const FManagedArrayCollection> FGeometryCollectionVerticesTreeItemGeometry::GetCollection()
```

AST · строки 64–64

```
64 Возвращает Collection
```

<a id="sym-134730"></a>

## FGeometryCollectionVerticesTreeItemGeometry::IsValid

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 66 · prototype

```
bool FGeometryCollectionVerticesTreeItemGeometry::IsValid() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132684)

<a id="sym-134731"></a>

## FGeometryCollectionVerticesTreeItemGeometry::Invalidate

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 69 · function

```
void FGeometryCollectionVerticesTreeItemGeometry::Invalidate()
```

Выполняет присваивание bInvalidated из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–72

```
71 Записывает в bInvalidated значение true
```

<a id="sym-134732"></a>

## FGeometryCollectionVerticesTreeItemGeometry::FilterBoneIndex

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 75 · prototype

```
bool FGeometryCollectionVerticesTreeItemGeometry::FilterBoneIndex(int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132683)

<a id="sym-134733"></a>

## FGeometryCollectionVerticesTreeItemVertex::FGeometryCollectionVerticesTreeItemVertex

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 94 · function

```
FGeometryCollectionVerticesTreeItemVertex::FGeometryCollectionVerticesTreeItemVertex(const int32 InVertexIndex,FGeometryCollectionVerticesTreeItemGeometry * InParentCollectionItem)
```

AST · строки 94–98

```
95 Инициализирует — : VertexIndex(InVertexIndex) , ParentCollectionItem(InParentCollectionItem) , ItemColor(FSlateColor::UseForeground())
98 Пустое тело функции.
```

<a id="sym-134734"></a>

## FGeometryCollectionVerticesTreeItemVertex::MakeTreeRowWidget

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 101 · prototype

```
TSharedRef<ITableRow> FGeometryCollectionVerticesTreeItemVertex::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,bool bIsPinned=false)
```

[Разбор связанной реализации](symbols-0133.md#sym-132687)

Комментарий исходника

```
FGeometryCollectionVerticesTreeItem interface
```

<a id="sym-134735"></a>

## FGeometryCollectionVerticesTreeItemVertex::MakeIndexColumnWidget

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 102 · prototype

```
TSharedRef<SWidget> FGeometryCollectionVerticesTreeItemVertex::MakeIndexColumnWidget() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132689)

<a id="sym-134736"></a>

## FGeometryCollectionVerticesTreeItemVertex::MakeEmptyColumnWidget

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 103 · prototype

```
TSharedRef<SWidget> FGeometryCollectionVerticesTreeItemVertex::MakeEmptyColumnWidget() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132690)

<a id="sym-134737"></a>

## FGeometryCollectionVerticesTreeItemVertex::GetChildren

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 105 · prototype

```
void FGeometryCollectionVerticesTreeItemVertex::GetChildren(FGeometryCollectionVerticesTreeItemList & OutChildren)
```

[Разбор связанной реализации](symbols-0133.md#sym-132691)

<a id="sym-134738"></a>

## FGeometryCollectionVerticesTreeItemVertex::IsValidVertex

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 106 · prototype

```
bool FGeometryCollectionVerticesTreeItemVertex::IsValidVertex() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132688)

<a id="sym-134739"></a>

## FGeometryCollectionVerticesTreeItemVertex::GetVertexIndex

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 107 · function

```
int32 FGeometryCollectionVerticesTreeItemVertex::GetVertexIndex() const
```

AST · строки 107–107

```
107 Возвращает VertexIndex
```

<a id="sym-134740"></a>

## FGeometryCollectionVerticesTreeItemVertex::GetItemColor

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 108 · function

```
FSlateColor FGeometryCollectionVerticesTreeItemVertex::GetItemColor() const
```

AST · строки 108–108

```
108 Возвращает ItemColor
```

<a id="sym-134741"></a>

## FGeometryCollectionVerticesTreeItemVertex::HasChildren

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 109 · prototype

```
bool FGeometryCollectionVerticesTreeItemVertex::HasChildren() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132692)

<a id="sym-134742"></a>

## FGeometryCollectionVerticesTreeItemVertex::GetCollection

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 110 · prototype

```
TSharedPtr<const FManagedArrayCollection> FGeometryCollectionVerticesTreeItemVertex::GetCollection() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132685)

<a id="sym-134743"></a>

## FGeometryCollectionVerticesTreeItemVertex::UpdateItemColorFromCollection

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 115 · prototype

```
void FGeometryCollectionVerticesTreeItemVertex::UpdateItemColorFromCollection()
```

[Разбор связанной реализации](symbols-0133.md#sym-132686)

<a id="sym-134744"></a>

## SVerticesOutlinerRow::SLATE_BEGIN_ARGS

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 128 · function

```
SVerticesOutlinerRow::SLATE_BEGIN_ARGS(SVerticesOutlinerRow)
```

AST · строки 128–128

```
128 Пустое тело функции.
```

<a id="sym-134745"></a>

## SVerticesOutlinerRow::SLATE_END_ARGS

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 129 · prototype

```
SVerticesOutlinerRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-134746"></a>

## SVerticesOutlinerRow::Construct

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 133 · function

```
void SVerticesOutlinerRow::Construct(const FArguments & InArgs,TSharedRef<STableViewBase> OwnerTableView,FGeometryCollectionVerticesTreeItemVertexPtr InItemToEdit)
```

AST · строки 133–140

```
135 Записывает в Item значение InItemToEdit
136 Вызывает SMultiColumnTableRow<FGeometryCollectionVerticesTreeItemVertexPtr>::Construct( FSuperRowType::FArguments() .Style(&FStarshipCoreStyle::GetCoreStyle().GetWidgetStyle<FTableRowStyle>("TableView.AlternatingRow")) , OwnerTableView)
```

<a id="sym-134747"></a>

## SVerticesOutliner::SLATE_BEGIN_ARGS

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 145 · function

```
SVerticesOutliner::SLATE_BEGIN_ARGS(SVerticesOutliner)
```

AST · строки 145–145

```
145 Пустое тело функции.
```

<a id="sym-134748"></a>

## SVerticesOutliner::Construct

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 150 · prototype

```
void SVerticesOutliner::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0133.md#sym-132694)

<a id="sym-134749"></a>

## SVerticesOutliner::RegenerateItems

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 152 · prototype

```
void SVerticesOutliner::RegenerateItems()
```

[Разбор связанной реализации](symbols-0133.md#sym-132696)

<a id="sym-134750"></a>

## SVerticesOutliner::RegenerateHeader

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 153 · prototype

```
void SVerticesOutliner::RegenerateHeader()
```

[Разбор связанной реализации](symbols-0133.md#sym-132695)

<a id="sym-134751"></a>

## SVerticesOutliner::MakeTreeRowWidget

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 155 · prototype

```
TSharedRef<ITableRow> SVerticesOutliner::MakeTreeRowWidget(FGeometryCollectionVerticesTreeItemPtr InInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0133.md#sym-132697)

<a id="sym-134752"></a>

## SVerticesOutliner::OnGeneratePinnedRowWidget

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 156 · prototype

```
TSharedRef<ITableRow> SVerticesOutliner::OnGeneratePinnedRowWidget(FGeometryCollectionVerticesTreeItemPtr InItem,const TSharedRef<STableViewBase> & InOwnerTable,bool bPinned)
```

[Разбор связанной реализации](symbols-0133.md#sym-132698)

<a id="sym-134753"></a>

## SVerticesOutliner::OnGetChildren

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 157 · prototype

```
void SVerticesOutliner::OnGetChildren(TSharedPtr<FGeometryCollectionVerticesTreeItem> InInfo,TArray<TSharedPtr<FGeometryCollectionVerticesTreeItem>> & OutChildren)
```

Реализация для этой записи пока не установлена.

<a id="sym-134754"></a>

## SVerticesOutliner::OnOpenContextMenu

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 158 · prototype

```
TSharedPtr<SWidget> SVerticesOutliner::OnOpenContextMenu()
```

[Разбор связанной реализации](symbols-0133.md#sym-132700)

<a id="sym-134755"></a>

## SVerticesOutliner::UpdateGeometryCollection

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 160 · prototype

```
void SVerticesOutliner::UpdateGeometryCollection()
```

[Разбор связанной реализации](symbols-0133.md#sym-132701)

<a id="sym-134756"></a>

## SVerticesOutliner::SetCollection

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 161 · prototype

```
void SVerticesOutliner::SetCollection(const TSharedPtr<const FManagedArrayCollection> & InCollection)
```

[Разбор связанной реализации](symbols-0133.md#sym-132702)

<a id="sym-134757"></a>

## SVerticesOutliner::GetBoneSelectionCount

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 162 · prototype

```
int32 SVerticesOutliner::GetBoneSelectionCount() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132705)

<a id="sym-134758"></a>

## SVerticesOutliner::ExpandAll

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 164 · prototype

```
void SVerticesOutliner::ExpandAll()
```

[Разбор связанной реализации](symbols-0133.md#sym-132703)

<a id="sym-134759"></a>

## SVerticesOutliner::ExpandRecursive

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 165 · prototype

```
void SVerticesOutliner::ExpandRecursive(TSharedPtr<FGeometryCollectionVerticesTreeItem> TreeItem,bool bInExpansionState) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132704)

<a id="sym-134760"></a>

## SVerticesOutliner::OnSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/DataflowVerticesOutlinerWidget.h, строка 168 · prototype

```
void SVerticesOutliner::OnSelectionChanged(FGeometryCollectionVerticesTreeItemPtr Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0133.md#sym-132706)

<a id="sym-134761"></a>

## UE::Dataflow::FPropertyGroupCustomization::MakeInstance

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/PropertyGroupCustomization.h, строка 19 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::Dataflow::FPropertyGroupCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0133.md#sym-132754)

<a id="sym-134762"></a>

## UE::Dataflow::FPropertyGroupCustomization::FPropertyGroupCustomization

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/PropertyGroupCustomization.h, строка 21 · function

```
UE::Dataflow::FPropertyGroupCustomization::FPropertyGroupCustomization()
```

AST · строки 21–23

```
22 Инициализирует — : FPropertyListCustomization(FPropertyListCustomization::FOnGetListNames::CreateRaw(this, &FPropertyGroupCustomization::GetListNames))
23 Пустое тело функции.
```

<a id="sym-134763"></a>

## UE::Dataflow::FPropertyGroupCustomization::MakeGroupName

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/PropertyGroupCustomization.h, строка 35 · prototype

```
bool UE::Dataflow::FPropertyGroupCustomization::MakeGroupName(FString & InOutString)
```

[Разбор связанной реализации](symbols-0133.md#sym-132753)

Комментарий исходника

```
Turn a string into a valid collection group or attribute name.
The resulting name won't contains spaces and any other special characters as listed in
INVALID_OBJECTNAME_CHARACTERS (currently "',/.:|&!~\n\r\t@#(){}[]=;^%$`).
It will also have all leading underscore removed, as these names are reserved for internal use.
@param InOutString The string to turn into a valid collection name.
@return Whether the InOutString was already a valid collection name.
```

<a id="sym-134764"></a>

## UE::Dataflow::FPropertyGroupCustomization::GetTargetGroupNames

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/PropertyGroupCustomization.h, строка 38 · function

```
TArray<FName> UE::Dataflow::FPropertyGroupCustomization::GetTargetGroupNames(const FManagedArrayCollection & Collection) const
```

Возвращает результат Collection.GroupNames без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает Collection.GroupNames()
```

<a id="sym-134765"></a>

## UE::Dataflow::FPropertyGroupCustomization::MakeValidListName

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/PropertyGroupCustomization.h, строка 43 · prototype

```
UE_API bool UE::Dataflow::FPropertyGroupCustomization::MakeValidListName(FString & InOutString,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132755)

<a id="sym-134766"></a>

## UE::Dataflow::FPropertyGroupCustomization::GetListNames

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/PropertyGroupCustomization.h, строка 44 · prototype

```
UE_API TArray<FName> UE::Dataflow::FPropertyGroupCustomization::GetListNames(const FManagedArrayCollection & Collection) const
```

[Разбор связанной реализации](symbols-0133.md#sym-132756)

<a id="sym-134767"></a>

## UE::Dataflow::FPropertyListCustomization::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/PropertyListCustomization.h, строка 28 · prototype

```
UE::Dataflow::FPropertyListCustomization::DECLARE_DELEGATE_RetVal_OneParam(TArray<FName>,FOnGetListNames,const FManagedArrayCollection &)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (TArray<FName>,FOnGetListNames,const FManagedArrayCollection &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-134768"></a>

## UE::Dataflow::FPropertyListCustomization::FPropertyListCustomization

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/PropertyListCustomization.h, строка 30 · prototype

```
UE::Dataflow::FPropertyListCustomization::FPropertyListCustomization()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-134769"></a>

## UE::Dataflow::FPropertyListCustomization::FPropertyListCustomization

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/PropertyListCustomization.h, строка 32 · function

```
UE::Dataflow::FPropertyListCustomization::FPropertyListCustomization(FOnGetListNames && InOnGetListNames)
```

AST · строки 32–35

```
33 Инициализирует — : IPropertyTypeCustomization() , OnGetListNames(MoveTemp(InOnGetListNames))
35 Пустое тело функции.
```

<a id="sym-134770"></a>

## UE::Dataflow::FPropertyListCustomization::CustomizeHeader

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/PropertyListCustomization.h, строка 40 · prototype

```
void UE::Dataflow::FPropertyListCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0133.md#sym-132758)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization interface
```

<a id="sym-134771"></a>

## UE::Dataflow::FPropertyListCustomization::CustomizeChildren

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/PropertyListCustomization.h, строка 41 · function

```
void UE::Dataflow::FPropertyListCustomization::CustomizeChildren(TSharedRef<IPropertyHandle>,IDetailChildrenBuilder &,IPropertyTypeCustomizationUtils &)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-134772"></a>

## UE::Dataflow::FPropertyListCustomization::GetPropertyCollection

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/PropertyListCustomization.h, строка 51 · prototype

```
const FManagedArrayCollection & UE::Dataflow::FPropertyListCustomization::GetPropertyCollection(const TSharedPtr<UE::Dataflow::FContext> & Context,const TSharedPtr<IPropertyHandle> & ChildPropertyHandle,const FName CollectionPropertyName)
```

[Разбор связанной реализации](symbols-0133.md#sym-132757)

Комментарий исходника

```
Return the FManagedArrayCollection with the specified name from the property held by the top level struct owner of ChildPropertyHandle.
@param Context The current editor Dataflow context.
@param ChildPropertyHandle The handle of a customized property from which to find the owner struct.
@param CollectionPropertyName
@return The collection.
```

<a id="sym-134773"></a>

## UE::Dataflow::FPropertyListCustomization::MakeValidListName

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/PropertyListCustomization.h, строка 57 · function

```
bool UE::Dataflow::FPropertyListCustomization::MakeValidListName(FString & InOutString,FText & OutErrorMessage) const
```

AST · строки 57–61

```
59 Записывает в OutErrorMessage значение FText::GetEmpty()
60 Возвращает true
```

<a id="sym-134774"></a>

## UE::Dataflow::FPropertyListCustomization::GetCollectionPropertyName

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/PropertyListCustomization.h, строка 64 · function

```
FName UE::Dataflow::FPropertyListCustomization::GetCollectionPropertyName() const
```

AST · строки 64–67

```
66 Возвращает DefaultCollectionPropertyName
```

<a id="sym-134775"></a>

## UE::Dataflow::FPropertyListCustomization::GetText

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/PropertyListCustomization.h, строка 69 · prototype

```
FText UE::Dataflow::FPropertyListCustomization::GetText() const
```

[Разбор связанной реализации](symbols-0133.md#sym-132759)

<a id="sym-134776"></a>

## UE::Dataflow::FPropertyListCustomization::OnTextCommitted

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/PropertyListCustomization.h, строка 70 · prototype

```
void UE::Dataflow::FPropertyListCustomization::OnTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0133.md#sym-132760)

<a id="sym-134777"></a>

## UE::Dataflow::FPropertyListCustomization::OnSelectionChanged

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/PropertyListCustomization.h, строка 71 · prototype

```
void UE::Dataflow::FPropertyListCustomization::OnSelectionChanged(TSharedPtr<FText> ItemSelected,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0133.md#sym-132761)

<a id="sym-134778"></a>

## UE::Dataflow::FPropertyListCustomization::OnVerifyTextChanged

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/PropertyListCustomization.h, строка 72 · prototype

```
bool UE::Dataflow::FPropertyListCustomization::OnVerifyTextChanged(const FText & Text,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0133.md#sym-132762)

<a id="sym-134779"></a>

## UE::Dataflow::FPropertyListCustomization::MakeCategoryViewWidget

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/PropertyListCustomization.h, строка 73 · prototype

```
TSharedRef<ITableRow> UE::Dataflow::FPropertyListCustomization::MakeCategoryViewWidget(TSharedPtr<FText> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0133.md#sym-132763)

<a id="sym-134780"></a>

## UE::Dataflow::FPropertyListCustomization::OnGetMenuContent

Plugins/Dataflow/Source/DataflowEditor/Public/Dataflow/PropertyListCustomization.h, строка 74 · prototype

```
TSharedRef<SWidget> UE::Dataflow::FPropertyListCustomization::OnGetMenuContent()
```

[Разбор связанной реализации](symbols-0133.md#sym-132764)

<a id="sym-134781"></a>

## IDataflowEditorToolBuilder::GetSupportedConstructionViewModes

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowEditorTools/DataflowEditorToolBuilder.h, строка 31 · prototype

```
void IDataflowEditorToolBuilder::GetSupportedConstructionViewModes(const UDataflowContextObject & ContextObject,TArray<const UE::Dataflow::IDataflowConstructionViewMode * > & Modes) const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-134782"></a>

## IDataflowEditorToolBuilder::CanSetConstructionViewWireframeActive

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowEditorTools/DataflowEditorToolBuilder.h, строка 34 · function

```
bool IDataflowEditorToolBuilder::CanSetConstructionViewWireframeActive() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–34

```
34 Возвращает true
```

<a id="sym-134783"></a>

## IDataflowEditorToolBuilder::CanSceneStateChange

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowEditorTools/DataflowEditorToolBuilder.h, строка 37 · function

```
bool IDataflowEditorToolBuilder::CanSceneStateChange(const UInteractiveTool * ActiveTool,const FToolBuilderState & SceneState) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–37

```
37 Возвращает false
```

<a id="sym-134784"></a>

## IDataflowEditorToolBuilder::SceneStateChanged

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowEditorTools/DataflowEditorToolBuilder.h, строка 40 · function

```
void IDataflowEditorToolBuilder::SceneStateChanged(UInteractiveTool * ActiveTool,const FToolBuilderState & SceneState)
```

AST · строки 40–43

```
42 Вызывает checkf(CanSceneStateChange(ActiveTool, SceneState), TEXT("Current tool cannot handle changing scene state while running"))
```

<a id="sym-134785"></a>

## UDataflowEditorVertexAttributePaintToolBuilder::SetFallbackToolBuilder

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowEditorTools/DataflowEditorVertexAttributePaintTool.h, строка 50 · function

```
void UDataflowEditorVertexAttributePaintToolBuilder::SetFallbackToolBuilder(UMeshSurfacePointMeshEditingToolBuilder * InFallbackToolBuilder)
```

Выполняет присваивание FallbackToolBuilder из InFallbackToolBuilder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–50

```
50 Записывает в FallbackToolBuilder значение InFallbackToolBuilder
```

<a id="sym-134786"></a>

## UDataflowEditorVertexAttributePaintToolBuilder::SetEditorMode

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowEditorTools/DataflowEditorVertexAttributePaintTool.h, строка 51 · prototype

```
UE_API void UDataflowEditorVertexAttributePaintToolBuilder::SetEditorMode(UDataflowEditorMode * InMode)
```

[Разбор связанной реализации](symbols-0134.md#sym-133031)

<a id="sym-134787"></a>

## UDataflowEditorVertexAttributePaintToolBuilder::GetSupportedConstructionViewModes

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowEditorTools/DataflowEditorVertexAttributePaintTool.h, строка 54 · prototype

```
UE_API void UDataflowEditorVertexAttributePaintToolBuilder::GetSupportedConstructionViewModes(const UDataflowContextObject & ContextObject,TArray<const UE::Dataflow::IDataflowConstructionViewMode * > & Modes) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133029)

<a id="sym-134788"></a>

## UDataflowEditorVertexAttributePaintToolBuilder::CanBuildTool

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowEditorTools/DataflowEditorVertexAttributePaintTool.h, строка 55 · prototype

```
UE_API bool UDataflowEditorVertexAttributePaintToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133030)

<a id="sym-134789"></a>

## UDataflowEditorVertexAttributePaintToolBuilder::CreateNewTool

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowEditorTools/DataflowEditorVertexAttributePaintTool.h, строка 56 · prototype

```
UE_API UMeshSurfacePointTool * UDataflowEditorVertexAttributePaintToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133032)

<a id="sym-134790"></a>

## UDataflowEditorVertexAttributePaintToolBuilder::CanSetConstructionViewWireframeActive

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowEditorTools/DataflowEditorVertexAttributePaintTool.h, строка 57 · function

```
bool UDataflowEditorVertexAttributePaintToolBuilder::CanSetConstructionViewWireframeActive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 57–57

```
57 Возвращает false
```

<a id="sym-134791"></a>

## FDataflowEditorVertexAttributePaintToolDataAdapter::Setup

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowEditorTools/DataflowEditorVertexAttributePaintTool.h, строка 72 · prototype

```
void FDataflowEditorVertexAttributePaintToolDataAdapter::Setup(const FDynamicMesh3 & InMesh,UE::Geometry::FDynamicMeshWeightAttribute * InActiveWeightMap,FDataflowVertexAttributeEditableNode * InNodeToUpdate,TObjectPtr<UDataflowContextObject> InDataflowEditorContextObject)
```

[Разбор связанной реализации](symbols-0134.md#sym-133033)

<a id="sym-134792"></a>

## FDataflowEditorVertexAttributePaintToolDataAdapter::CommitToNode

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowEditorTools/DataflowEditorVertexAttributePaintTool.h, строка 79 · prototype

```
void FDataflowEditorVertexAttributePaintToolDataAdapter::CommitToNode(TObjectPtr<UDataflowContextObject> InDataflowEditorContextObject,IToolsContextTransactionsAPI * TransactionAPI)
```

[Разбор связанной реализации](symbols-0134.md#sym-133034)

<a id="sym-134793"></a>

## FDataflowEditorVertexAttributePaintToolDataAdapter::HaveDynamicMeshToWeightConversion

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowEditorTools/DataflowEditorVertexAttributePaintTool.h, строка 81 · function

```
bool FDataflowEditorVertexAttributePaintToolDataAdapter::HaveDynamicMeshToWeightConversion() const
```

AST · строки 81–81

```
81 Возвращает bHaveDynamicMeshToWeightConversion
```

<a id="sym-134794"></a>

## FDataflowEditorVertexAttributePaintToolDataAdapter::GetDynamicMeshToWeight

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowEditorTools/DataflowEditorVertexAttributePaintTool.h, строка 82 · function

```
const TArray<int32> & FDataflowEditorVertexAttributePaintToolDataAdapter::GetDynamicMeshToWeight() const
```

Границы Ctags · строки 82–82

```
82 Возвращает DynamicMeshToWeight
```

<a id="sym-134795"></a>

## FDataflowEditorVertexAttributePaintToolDataAdapter::GetWeightToDynamicMesh

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowEditorTools/DataflowEditorVertexAttributePaintTool.h, строка 83 · function

```
const TArray<TArray<int32>> & FDataflowEditorVertexAttributePaintToolDataAdapter::GetWeightToDynamicMesh() const
```

Границы Ctags · строки 83–83

```
83 Возвращает WeightToDynamicMesh
```

<a id="sym-134796"></a>

## UDataflowEditorVertexAttributePaintTool::SetupToolMesh

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowEditorTools/DataflowEditorVertexAttributePaintTool.h, строка 108 · prototype

```
UE_API bool UDataflowEditorVertexAttributePaintTool::SetupToolMesh(FDynamicMesh3 & InOutToolMesh,int32 & OutInitialAttributeIndex)
```

[Разбор связанной реализации](symbols-0134.md#sym-133035)

<a id="sym-134797"></a>

## UDataflowEditorVertexAttributePaintTool::CommitToolMesh

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowEditorTools/DataflowEditorVertexAttributePaintTool.h, строка 109 · prototype

```
UE_API void UDataflowEditorVertexAttributePaintTool::CommitToolMesh(FDynamicMesh3 & InToolMesh)
```

[Разбор связанной реализации](symbols-0134.md#sym-133036)

<a id="sym-134798"></a>

## UDataflowEditorVertexAttributePaintTool::Setup

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowEditorTools/DataflowEditorVertexAttributePaintTool.h, строка 113 · prototype

```
UE_API void UDataflowEditorVertexAttributePaintTool::Setup()
```

[Разбор связанной реализации](symbols-0134.md#sym-133037)

<a id="sym-134799"></a>

## UDataflowEditorVertexAttributePaintTool::SetDataflowEditorContextObject

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowEditorTools/DataflowEditorVertexAttributePaintTool.h, строка 115 · prototype

```
UE_API void UDataflowEditorVertexAttributePaintTool::SetDataflowEditorContextObject(TObjectPtr<UDataflowContextObject> InDataflowEditorContextObject)
```

[Разбор связанной реализации](symbols-0134.md#sym-133040)

<a id="sym-134800"></a>

## UDataflowEditorVertexAttributePaintTool::SetEditorMode

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowEditorTools/DataflowEditorVertexAttributePaintTool.h, строка 116 · function

```
void UDataflowEditorVertexAttributePaintTool::SetEditorMode(UDataflowEditorMode * InMode)
```

Выполняет присваивание Mode из InMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 116–116

```
116 Записывает в Mode значение InMode
```

<a id="sym-134801"></a>

## UDataflowEditorVertexAttributePaintTool::AddReferencedObjects

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowEditorTools/DataflowEditorVertexAttributePaintTool.h, строка 119 · prototype

```
UE_API void UDataflowEditorVertexAttributePaintTool::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0134.md#sym-133041)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-134802"></a>

## UDataflowEditorVertexAttributePaintTool::SetFocusInViewport

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowEditorTools/DataflowEditorVertexAttributePaintTool.h, строка 122 · prototype

```
UE_API void UDataflowEditorVertexAttributePaintTool::SetFocusInViewport() const
```

[Разбор связанной реализации](symbols-0134.md#sym-133039)

<a id="sym-134803"></a>

## UDataflowDebugMeshComponent::CreateDebugSceneProxy

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowDebugMeshComponent.h, строка 25 · prototype

```
FDebugRenderSceneProxy * UDataflowDebugMeshComponent::CreateDebugSceneProxy()
```

[Разбор связанной реализации](symbols-0134.md#sym-133380)

<a id="sym-134804"></a>

## UDataflowDebugMeshComponent::CalcBounds

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowDebugMeshComponent.h, строка 26 · prototype

```
FBoxSphereBounds UDataflowDebugMeshComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133381)

<a id="sym-134805"></a>

## UE::Dataflow::FRenderableComponents::FRenderableComponents

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableComponents.h, строка 20 · function

```
UE::Dataflow::FRenderableComponents::FRenderableComponents(AActor * InRootActor)
```

AST · строки 20–22

```
21 Инициализирует — : RootActor(InRootActor)
22 Пустое тело функции.
```

<a id="sym-134806"></a>

## UE::Dataflow::FRenderableComponents::AddNewComponent

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableComponents.h, строка 30 · function

```
T * UE::Dataflow::FRenderableComponents::AddNewComponent(FName ComponentName=NAME_None,UObject * ComponentParent=nullptr)
```

AST · строки 30–47

```
32 Объявляет — UObject* ParentObject = ComponentParent ? ComponentParent : RootActor;
34 Объявляет — const FName ObjectName = MakeUniqueObjectName(ParentObject, T::StaticClass(), FName(ComponentName));
37 Объявляет — T* NewComponent = NewObject<T>(ParentObject, ObjectName);
38 Если (NewComponent)
40   Если (USceneComponent* ParentObjectAsComp = Cast<USceneComponent>(ParentObject))
42     Вызывает NewComponent->SetupAttachment(ParentObjectAsComp)
44   Вызывает Components.Add(NewComponent)
46 Возвращает NewComponent
```

<a id="sym-134807"></a>

## UE::Dataflow::FRenderableComponents::MakeNewObject

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableComponents.h, строка 50 · function

```
T * UE::Dataflow::FRenderableComponents::MakeNewObject(FName ObjectName=NAME_None)
```

AST · строки 50–53

```
52 Возвращает NewObject<T>(RootActor)
```

<a id="sym-134808"></a>

## UE::Dataflow::FRenderableComponents::GetComponents

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableComponents.h, строка 55 · function

```
const TArray<UPrimitiveComponent * > & UE::Dataflow::FRenderableComponents::GetComponents() const
```

Границы Ctags · строки 55–55

```
55 Возвращает Components
```

<a id="sym-134809"></a>

## UE::Dataflow::IRenderableType::GetOutputType

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableType.h, строка 21 · prototype

```
FName UE::Dataflow::IRenderableType::GetOutputType() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-134810"></a>

## UE::Dataflow::IRenderableType::GetRenderGroup

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableType.h, строка 24 · function

```
FName UE::Dataflow::IRenderableType::GetRenderGroup() const
```

AST · строки 24–24

```
24 Возвращает NAME_None
```

<a id="sym-134811"></a>

## UE::Dataflow::IRenderableType::GetSettingsClasses

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableType.h, строка 27 · function

```
void UE::Dataflow::IRenderableType::GetSettingsClasses(TArray<const UClass * > & OutArray) const
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-134812"></a>

## UE::Dataflow::IRenderableType::IsViewModeSupported

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableType.h, строка 30 · prototype

```
bool UE::Dataflow::IRenderableType::IsViewModeSupported(const IDataflowConstructionViewMode & ViewMode) const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-134813"></a>

## UE::Dataflow::IRenderableType::CanRender

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableType.h, строка 33 · function

```
bool UE::Dataflow::IRenderableType::CanRender(const FRenderableTypeInstance & Instance) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-134814"></a>

## UE::Dataflow::IRenderableType::GetPrimitiveComponents

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableType.h, строка 36 · prototype

```
void UE::Dataflow::IRenderableType::GetPrimitiveComponents(const FRenderableTypeInstance & Instance,FRenderableComponents & OutComponents) const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-134815"></a>

## UE::Dataflow::FRenderableTypeInstance::GetRenderableInstancesForNode

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeInstance.h, строка 32 · prototype

```
void UE::Dataflow::FRenderableTypeInstance::GetRenderableInstancesForNode(FContext & Context,const IDataflowConstructionViewMode & ViewMode,const FDataflowNode & Node,bool bEvaluateOutputs,TArray<FRenderableTypeInstance> & OutRenderableInstances)
```

[Разбор связанной реализации](symbols-0134.md#sym-133517)

Комментарий исходника

```
find all renderable instances for a specific node and a specific view mode
```

<a id="sym-134816"></a>

## UE::Dataflow::FRenderableTypeInstance::CanRender

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeInstance.h, строка 35 · prototype

```
bool UE::Dataflow::FRenderableTypeInstance::CanRender() const
```

[Разбор связанной реализации](symbols-0134.md#sym-133518)

Комментарий исходника

```
Whether this instance can render
```

<a id="sym-134817"></a>

## UE::Dataflow::FRenderableTypeInstance::GetDisplayName

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeInstance.h, строка 38 · prototype

```
FString UE::Dataflow::FRenderableTypeInstance::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0134.md#sym-133519)

Комментарий исходника

```
Returns the display name of this instance
```

<a id="sym-134818"></a>

## UE::Dataflow::FRenderableTypeInstance::GetComponentName

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeInstance.h, строка 41 · prototype

```
UE_API FName UE::Dataflow::FRenderableTypeInstance::GetComponentName(const FName & InComponentName) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133520)

Комментарий исходника

```
Returns the display name of this instance
```

<a id="sym-134819"></a>

## UE::Dataflow::FRenderableTypeInstance::GetPrimitiveComponents

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeInstance.h, строка 44 · prototype

```
void UE::Dataflow::FRenderableTypeInstance::GetPrimitiveComponents(FRenderableComponents & OutComponents) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133521)

Комментарий исходника

```
Get the corresponding
```

<a id="sym-134820"></a>

## UE::Dataflow::FRenderableTypeInstance::GetOutputValue

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeInstance.h, строка 51 · function

```
const T & UE::Dataflow::FRenderableTypeInstance::GetOutputValue(const T & Default=T ()) const
```

Возвращает результат GetOutputValue с аргументами OutputName, Default. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 51–54

```
53 Возвращает GetOutputValue(OutputName, Default)
```

<a id="sym-134821"></a>

## UE::Dataflow::FRenderableTypeInstance::HasUptoDateCachedValue

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeInstance.h, строка 56 · function

```
bool UE::Dataflow::FRenderableTypeInstance::HasUptoDateCachedValue(FName CacheName=NAME_None) const
```

AST · строки 56–65

```
58 Если (Node)
60   Объявляет — FContextCacheKey Key = ComputeCacheKey();
61   Записывает в Key значение HashCombine(Key, GetTypeHash(CacheName))
62   Возвращает EvaluationContext.HasData(Key, Node->GetTimestamp())
64 Возвращает false
```

<a id="sym-134822"></a>

## UE::Dataflow::FRenderableTypeInstance::GetCachedValue

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeInstance.h, строка 68 · function

```
const T & UE::Dataflow::FRenderableTypeInstance::GetCachedValue(FName CacheName=NAME_None) const
```

Границы Ctags · строки 68–74

```
70 Объявляет — static const T StaticDefaultValue{};
71 Объявляет — FContextCacheKey Key = ComputeCacheKey();
72 Записывает в Key значение HashCombine(Key, GetTypeHash(CacheName))
73 Возвращает EvaluationContext.GetData<T>(Key, nullptr, StaticDefaultValue)
```

<a id="sym-134823"></a>

## UE::Dataflow::FRenderableTypeInstance::CacheValue

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeInstance.h, строка 77 · function

```
void UE::Dataflow::FRenderableTypeInstance::CacheValue(T && InValue,FName CacheName=NAME_None) const
```

AST · строки 77–85

```
79 Если (Node)
81   Объявляет — FContextCacheKey Key = ComputeCacheKey();
82   Записывает в Key значение HashCombine(Key, GetTypeHash(CacheName))
83   Вызывает EvaluationContext.SetData(Key, nullptr, Forward<T>(InValue), Node->GetGuid(), /*Node->GetValueHash()*/0, Node->GetTimestamp())
```

<a id="sym-134824"></a>

## UE::Dataflow::FRenderableTypeInstance::GetVertexAttributeToVisualize

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeInstance.h, строка 87 · prototype

```
UE_API const FDataflowNode::FAttributeKey UE::Dataflow::FRenderableTypeInstance::GetVertexAttributeToVisualize() const
```

[Разбор связанной реализации](symbols-0134.md#sym-133526)

<a id="sym-134825"></a>

## UE::Dataflow::FRenderableTypeInstance::GetSelectionToVisualize

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeInstance.h, строка 89 · prototype

```
const void UE::Dataflow::FRenderableTypeInstance::GetSelectionToVisualize(FDataflowSelection & OutSelection) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133527)

<a id="sym-134826"></a>

## UE::Dataflow::FRenderableTypeInstance::GetAllRenderSettings

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeInstance.h, строка 91 · prototype

```
UE_API TArray<UDataflowRenderableTypeSettings * > UE::Dataflow::FRenderableTypeInstance::GetAllRenderSettings() const
```

[Разбор связанной реализации](symbols-0134.md#sym-133524)

<a id="sym-134827"></a>

## UE::Dataflow::FRenderableTypeInstance::GetRenderSettings

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeInstance.h, строка 92 · prototype

```
UE_API UDataflowRenderableTypeSettings * UE::Dataflow::FRenderableTypeInstance::GetRenderSettings(const UClass * SettingsClass) const
```

[Разбор связанной реализации](symbols-0134.md#sym-133525)

<a id="sym-134828"></a>

## UE::Dataflow::FRenderableTypeInstance::GetTypedRenderSettings

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeInstance.h, строка 95 · function

```
const T * UE::Dataflow::FRenderableTypeInstance::GetTypedRenderSettings() const
```

AST · строки 95–98

```
97 Возвращает Cast<T>(GetRenderSettings(T::StaticClass()))
```

<a id="sym-134829"></a>

## UE::Dataflow::FRenderableTypeInstance::GetOutputValue

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeInstance.h, строка 101 · function

```
const T & UE::Dataflow::FRenderableTypeInstance::GetOutputValue(FName Name,const T & Default=T ()) const
```

Границы Ctags · строки 101–115

```
103 Если (Node)
105   Если (const FDataflowOutput* Output = Node->FindOutput(Name))
107     Если (EvaluationContext.IsThreaded() || !bEvaluateOutputs)
109       Возвращает Output->ReadValue<T>(EvaluationContext, Default)
111     Возвращает Output->GetValue<T>(EvaluationContext, Default)
114 Возвращает Default
```

<a id="sym-134830"></a>

## UE::Dataflow::FRenderableTypeInstance::GetOutputValueByType

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeInstance.h, строка 118 · function

```
const T & UE::Dataflow::FRenderableTypeInstance::GetOutputValueByType(const T & Default,FName Metadata=NAME_None) const
```

Границы Ctags · строки 118–134

```
120 Если (Node)
122   Перебор — for (const FDataflowOutput* Output : Node->GetOutputs())
124     Если (Output && Output->GetType() == TDataflowPolicyTypeName<T>::GetName())
126       Если (Metadata.IsNone() || HasMetadata(*Output, Metadata))
128         Возвращает GetOutputValue<T>(Output->GetName(), Default)
133 Возвращает Default
```

<a id="sym-134831"></a>

## UE::Dataflow::FRenderableTypeInstance::GetOutputValueByType

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeInstance.h, строка 138 · function

```
const typename T::FStorageType & UE::Dataflow::FRenderableTypeInstance::GetOutputValueByType(const typename T::FStorageType & Default,FName Metadata=NAME_None) const
```

Границы Ctags · строки 138–154

```
140 Если (Node)
142   Перебор — for (const FDataflowOutput* Output : Node->GetOutputs())
144     Если (Output && T::FPolicyType::SupportsTypeStatic(Output->GetType()))
146       Если (Metadata.IsNone() || HasMetadata(*Output, Metadata))
148         Возвращает GetOutputValue<typename T::FStorageType>(Output->GetName(), Default)
153 Возвращает Default
```

<a id="sym-134832"></a>

## UE::Dataflow::FRenderableTypeInstance::ComputeCacheKey

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeInstance.h, строка 157 · prototype

```
UE_API FContextCacheKey UE::Dataflow::FRenderableTypeInstance::ComputeCacheKey() const
```

[Разбор связанной реализации](symbols-0134.md#sym-133522)

<a id="sym-134833"></a>

## UE::Dataflow::FRenderableTypeInstance::HasMetadata

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeInstance.h, строка 159 · prototype

```
UE_API bool UE::Dataflow::FRenderableTypeInstance::HasMetadata(const FDataflowOutput & Output,FName Metadata)
```

[Разбор связанной реализации](symbols-0134.md#sym-133523)

<a id="sym-134834"></a>

## UE::Dataflow::FRenderableTypeInstance::FRenderableTypeInstance

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeInstance.h, строка 161 · function

```
UE::Dataflow::FRenderableTypeInstance::FRenderableTypeInstance(FContext & InContext,const TSharedPtr<const FDataflowNode> & InNode,const FName InOutputName,const IRenderableType * InRenderableType,bool bEvaluateOutputsIn)
```

AST · строки 161–167

```
162 Инициализирует — : EvaluationContext(InContext) , Node(InNode) , OutputName(InOutputName) , RenderableType(InRenderableType) , bEvaluateOutputs(bEvaluateOutputsIn)
167 Пустое тело функции.
```

<a id="sym-134835"></a>

## UE::Dataflow::FRenderableTypeRegistry::Register

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeRegistry.h, строка 22 · prototype

```
UE_API void UE::Dataflow::FRenderableTypeRegistry::Register(const IRenderableType * RenderableType)
```

[Разбор связанной реализации](symbols-0134.md#sym-133529)

Комментарий исходника

```
register a renderable type instance - use UE_DATAFLOW_REGISTER_RENDERABLE_TYPE instead of calling this directly for ease of use
```

<a id="sym-134836"></a>

## UE::Dataflow::FRenderableTypeRegistry::GetRenderableTypes

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeRegistry.h, строка 25 · prototype

```
UE_API const FRenderableTypes & UE::Dataflow::FRenderableTypeRegistry::GetRenderableTypes(FName PrimaryType) const
```

Комментарий исходника

```
Get all the available renderable types for a specific primary type
```

<a id="sym-134837"></a>

## UE::Dataflow::FRenderableTypeRegistry::GetInstance

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeRegistry.h, строка 28 · prototype

```
UE_API FRenderableTypeRegistry & UE::Dataflow::FRenderableTypeRegistry::GetInstance()
```

[Разбор связанной реализации](symbols-0134.md#sym-133528)

Комментарий исходника

```
get the one and only instance of this registry
```

<a id="sym-134838"></a>

## UE::Dataflow::FRenderableTypeRegistry::FRenderableTypeRegistry

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeRegistry.h, строка 31 · prototype

```
UE::Dataflow::FRenderableTypeRegistry::FRenderableTypeRegistry()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-134839"></a>

## UDataflowRenderableTypeSettings::RegisterSection

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeSettings.h, строка 14 · prototype

```
void UDataflowRenderableTypeSettings::RegisterSection(UClass * Class,FName Name,const FText & DisplayName,TConstArrayView<FName> Categories)
```

[Разбор связанной реализации](symbols-0134.md#sym-133531)

<a id="sym-134840"></a>

## UDataflowUVsRenderSettings::GetUVChannel

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeSettings.h, строка 26 · function

```
int32 UDataflowUVsRenderSettings::GetUVChannel(int32 DefaultChannel) const
```

Выбирает возвращаемое выражение по условию bOverrideUVchannel. При истинном условии вычисляется UVChannel, при ложном — DefaultChannel.

AST · строки 26–29

```
28 Возвращает bOverrideUVchannel ? UVChannel : DefaultChannel
```

<a id="sym-134841"></a>

## FDataflowColorCommonRenderSettings::FDataflowColorCommonRenderSettings

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeUtils.h, строка 59 · prototype

```
UE_API FDataflowColorCommonRenderSettings::FDataflowColorCommonRenderSettings()
```

[Разбор связанной реализации](symbols-0134.md#sym-133532)

<a id="sym-134842"></a>

## UE::Dataflow::Rendering::GetVertexMaterial

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeUtils.h, строка 108 · prototype

```
UE_API UMaterial * UE::Dataflow::Rendering::GetVertexMaterial()
```

[Разбор связанной реализации](symbols-0134.md#sym-133534)

Комментарий исходника

```
Get the default vertex material for dynamic meshes
```

<a id="sym-134843"></a>

## UE::Dataflow::Rendering::GenerateUvMesh

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeUtils.h, строка 111 · prototype

```
TSharedPtr<UE::Geometry::FDynamicMesh3> UE::Dataflow::Rendering::GenerateUvMesh(const FMeshDescription & MeshDescription,int32 UvChannel)
```

[Разбор связанной реализации](symbols-0134.md#sym-133535)

Комментарий исходника

```
Generate a dynamic mesh from a mesh description UV data
```

<a id="sym-134844"></a>

## UE::Dataflow::Rendering::GenerateUvMesh

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeUtils.h, строка 114 · prototype

```
TSharedPtr<UE::Geometry::FDynamicMesh3> UE::Dataflow::Rendering::GenerateUvMesh(const UStaticMesh & StaticMesh,int32 UvChannel)
```

[Разбор связанной реализации](symbols-0134.md#sym-133536)

Комментарий исходника

```
Generate a dynamic mesh from a static mesh UV data
```

<a id="sym-134845"></a>

## UE::Dataflow::Rendering::GenerateUvMesh

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeUtils.h, строка 117 · prototype

```
TSharedPtr<UE::Geometry::FDynamicMesh3> UE::Dataflow::Rendering::GenerateUvMesh(const USkeletalMesh & SkeletalMesh,int32 UvChannel)
```

[Разбор связанной реализации](symbols-0134.md#sym-133537)

Комментарий исходника

```
Generate a dynamic mesh from a skeletal mesh UV data
```

<a id="sym-134846"></a>

## UE::Dataflow::Rendering::GenerateUvMesh

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeUtils.h, строка 120 · prototype

```
TSharedPtr<UE::Geometry::FDynamicMesh3> UE::Dataflow::Rendering::GenerateUvMesh(const UE::Geometry::FDynamicMesh3 & DynamicMesh,int32 UvChannel)
```

[Разбор связанной реализации](symbols-0134.md#sym-133538)

Комментарий исходника

```
Generate a dynamic mesh from a dynamic mesh UV data
```

<a id="sym-134847"></a>

## UE::Dataflow::Rendering::GenerateUvMesh

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeUtils.h, строка 123 · prototype

```
TSharedPtr<UE::Geometry::FDynamicMesh3> UE::Dataflow::Rendering::GenerateUvMesh(const FManagedArrayCollection & Collection,int32 UvChannel)
```

[Разбор связанной реализации](symbols-0134.md#sym-133539)

Комментарий исходника

```
Generate a dynamic mesh from a managed array collection UV data
```

<a id="sym-134848"></a>

## UE::Dataflow::Rendering::AddDynamicMeshComponent

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeUtils.h, строка 126 · prototype

```
UDynamicMeshComponent * UE::Dataflow::Rendering::AddDynamicMeshComponent(UE::Geometry::FDynamicMesh3 && DynamicMesh,FRenderableComponents & OutComponents)
```

[Разбор связанной реализации](symbols-0134.md#sym-133541)

Комментарий исходника

```
Make a dynamic mesh component and add it to the OutComponents
```

<a id="sym-134849"></a>

## UE::Dataflow::Rendering::SetUvMaterial

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeUtils.h, строка 129 · prototype

```
void UE::Dataflow::Rendering::SetUvMaterial(UDynamicMeshComponent & Component,int32 MaterialIndex)
```

[Разбор связанной реализации](symbols-0134.md#sym-133540)

Комментарий исходника

```
set UV material on a primitive component
```

<a id="sym-134850"></a>

## UE::Dataflow::Rendering::AddUvDynamicMeshComponent

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeUtils.h, строка 133 · function

```
void UE::Dataflow::Rendering::AddUvDynamicMeshComponent(const T & Source,int32 UvIndex,FRenderableComponents & OutComponents)
```

AST · строки 133–142

```
135 Если (TSharedPtr<UE::Geometry::FDynamicMesh3> UvMesh = GenerateUvMesh(Source, UvIndex))
137   Если (UDynamicMeshComponent* Component = AddDynamicMeshComponent(MoveTemp(*UvMesh), OutComponents))
139     Вызывает SetUvMaterial(*Component, 0)
```

<a id="sym-134851"></a>

## UE::Dataflow::Rendering::GetUVChannelFromInstance

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeUtils.h, строка 144 · prototype

```
int32 UE::Dataflow::Rendering::GetUVChannelFromInstance(const FRenderableTypeInstance & Instance,int32 DefaultValue=0)
```

[Разбор связанной реализации](symbols-0134.md#sym-133542)

<a id="sym-134852"></a>

## UE::Dataflow::Rendering::GetColor

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeUtils.h, строка 146 · prototype

```
UE_API FLinearColor UE::Dataflow::Rendering::GetColor(const int32 InIdx,const FBox & InComponentBoundingBox,const FVector & InCenter,float InSize,const FDataflowColorCommonRenderSettings & InSettings)
```

[Разбор связанной реализации](symbols-0134.md#sym-133543)

<a id="sym-134853"></a>

## UE::Dataflow::RenderGeometry::BuildCapsuleMesh

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeUtils.h, строка 153 · prototype

```
UE_API UE::Geometry::FDynamicMesh3 UE::Dataflow::RenderGeometry::BuildCapsuleMesh(float Radius,float Length)
```

[Разбор связанной реализации](symbols-0134.md#sym-133544)

Комментарий исходника

```
Build a uniform capsule mesh centered at origin, aligned along +Z. Total height = Length + 2 * Radius.
```

<a id="sym-134854"></a>

## UE::Dataflow::RenderGeometry::BuildTaperedCapsuleMesh

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeUtils.h, строка 156 · prototype

```
UE_API UE::Geometry::FDynamicMesh3 UE::Dataflow::RenderGeometry::BuildTaperedCapsuleMesh(float Radius0,float Radius1,float Length,int32 ArcSteps=6,int32 CircleSteps=12)
```

[Разбор связанной реализации](symbols-0134.md#sym-133545)

Комментарий исходника

```
Build a tapered capsule mesh centered at origin, aligned along +Z.
```

<a id="sym-134855"></a>

## UE::Dataflow::RenderGeometry::BuildConvexMesh

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeUtils.h, строка 159 · prototype

```
UE_API UE::Geometry::FDynamicMesh3 UE::Dataflow::RenderGeometry::BuildConvexMesh(const FKConvexElem & Elem)
```

[Разбор связанной реализации](symbols-0134.md#sym-133546)

Комментарий исходника

```
Build a triangle mesh from a convex element's pre-computed vertex/index data. Returns an empty mesh if data is missing.
```

<a id="sym-134856"></a>

## UE::Dataflow::RenderGeometry::AddAggGeomComponents

Plugins/Dataflow/Source/DataflowEditor/Public/DataflowRendering/DataflowRenderableTypeUtils.h, строка 167 · prototype

```
UE_API void UE::Dataflow::RenderGeometry::AddAggGeomComponents(const FKAggregateGeom & AggGeom,const FTransform & BoneTransform,FName BoneName,FRenderableComponents & OutComponents,UObject * ComponentParent,UMaterialInstanceDynamic * MaterialInstance,int32 & InOutShapeCounter)
```

[Разбор связанной реализации](symbols-0134.md#sym-133547)

Комментарий исходника

```
Add UPrimitiveComponent instances for all shape elements in AggGeom to OutComponents.
BoneTransform: component-space transform of the owning bone (pass Identity for standalone geometry).
BoneName: used only for component naming (pass NAME_None for standalone geometry).
InOutShapeCounter: incremented once per shape added; share a single counter across calls for unique names.
```

<a id="sym-134857"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowActor.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(ADataflowLogging,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-134858"></a>

## ADataflowActor::ADataflowActor

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowActor.cpp, строка 13 · function

```
ADataflowActor::ADataflowActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–20

```
14 Инициализирует — : Super(ObjectInitializer)
17 Записывает в DataflowComponent значение CreateDefaultSubobject<UDataflowComponent>(TEXT("DataflowComponent0"))
18 Записывает в RootComponent значение DataflowComponent
19 Записывает в PrimaryActorTick.bCanEverTick значение true
```

<a id="sym-134859"></a>

## ADataflowActor::GetReferencedContentObjects

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowActor.cpp, строка 23 · function

```
bool ADataflowActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

Возвращает результат Super::GetReferencedContentObjects с аргументами Objects. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает Super::GetReferencedContentObjects(Objects)
```

<a id="sym-134860"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowComponent.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDataflowRenderComponentInternal,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-134861"></a>

## UDataflowComponent::UDataflowComponent

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowComponent.cpp, строка 17 · function

```
UDataflowComponent::UDataflowComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–22

```
18 Инициализирует — : Super(ObjectInitializer)
20 Записывает в PrimaryComponentTick.bCanEverTick значение true
21 Записывает в bTickInEditor значение true
```

<a id="sym-134862"></a>

## UDataflowComponent::~UDataflowComponent

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowComponent.cpp, строка 24 · function

```
UDataflowComponent::~UDataflowComponent()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-134863"></a>

## UDataflowComponent::Invalidate

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowComponent.cpp, строка 28 · function

```
void UDataflowComponent::Invalidate()
```

AST · строки 28–35

```
30 Записывает в bUpdateRender значение true
31 Записывает в bUpdateSelection значение true
32 Записывает в bBoundsNeedsUpdate значение true
33 Вызывает SelectionState.Vertices.Empty()
34 Записывает в RenderCollection значение FManagedArrayCollection()
```

<a id="sym-134864"></a>

## UDataflowComponent::ResetRenderTargets

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowComponent.cpp, строка 38 · function

```
void UDataflowComponent::ResetRenderTargets()
```

AST · строки 38–42

```
40 Вызывает RenderTargets.Reset()
41 Вызывает Invalidate()
```

<a id="sym-134865"></a>

## UDataflowComponent::AddRenderTarget

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowComponent.cpp, строка 44 · function

```
void UDataflowComponent::AddRenderTarget(const UDataflowEdNode * InTarget)
```

AST · строки 44–48

```
46 Вызывает RenderTargets.AddUnique(InTarget)
47 Вызывает Invalidate()
```

<a id="sym-134866"></a>

## UDataflowComponent::UpdateLocalBounds

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowComponent.cpp, строка 51 · function

```
void UDataflowComponent::UpdateLocalBounds()
```

AST · строки 51–65

```
53 Если (bBoundsNeedsUpdate)
55   Объявляет — GeometryCollection::Facades::FBoundsFacade BoundsFacade(RenderCollection);
56   Вызывает BoundsFacade.DefineSchema()
58   Вызывает BoundsFacade.UpdateBoundingBox()
59   Записывает в BoundingBox значение BoundsFacade.GetBoundingBoxInCollectionSpace()
61   Записывает в bBoundsNeedsUpdate значение false
63   Вызывает UpdateBounds()
```

<a id="sym-134867"></a>

## UDataflowComponent::CalcBounds

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowComponent.cpp, строка 67 · function

```
FBoxSphereBounds UDataflowComponent::CalcBounds(const FTransform & LocalToWorldIn) const
```

AST · строки 67–70

```
69 Возвращает BoundingBox.TransformBy(GetComponentTransform())
```

<a id="sym-134868"></a>

## UDataflowComponent::SetRenderingCollection

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowComponent.cpp, строка 72 · function

```
void UDataflowComponent::SetRenderingCollection(FManagedArrayCollection && InCollection)
```

AST · строки 72–76

```
74 Вызывает Invalidate()
75 Записывает в RenderCollection значение InCollection
```

<a id="sym-134869"></a>

## UDataflowComponent::GetRenderingCollection

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowComponent.cpp, строка 78 · function

```
const FManagedArrayCollection & UDataflowComponent::GetRenderingCollection() const
```

Границы Ctags · строки 78–81

```
80 Возвращает RenderCollection
```

<a id="sym-134870"></a>

## UDataflowComponent::ModifyRenderingCollection

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowComponent.cpp, строка 83 · function

```
FManagedArrayCollection & UDataflowComponent::ModifyRenderingCollection()
```

Границы Ctags · строки 83–86

```
85 Возвращает RenderCollection
```

<a id="sym-134871"></a>

## UDataflowComponent::GetMaterialRelevance

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowComponent.cpp, строка 89 · function

```
FMaterialRelevance UDataflowComponent::GetMaterialRelevance(ERHIFeatureLevel::Type InFeatureLevel) const
```

AST · строки 89–92

```
91 Возвращает GetMaterialRelevance(GetFeatureLevelShaderPlatform_Checked(InFeatureLevel))
```

<a id="sym-134872"></a>

## UDataflowComponent::GetMaterialRelevance

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowComponent.cpp, строка 94 · function

```
FMaterialRelevance UDataflowComponent::GetMaterialRelevance(EShaderPlatform InShaderPlatform) const
```

AST · строки 94–114

```
97 Объявляет — FMaterialRelevance Result;
98 Цикл — for (int32 ElementIndex = 0; ElementIndex < GetNumMaterials(); ElementIndex++)
100   Объявляет — UMaterialInterface const* MaterialInterface = GetMaterial(ElementIndex);
101   Если (!MaterialInterface)
103     Записывает в MaterialInterface значение UMaterial::GetDefaultMaterial(MD_Surface)
105   Обновляет Result операцией |= с MaterialInterface->GetRelevance_Concurrent(InShaderPlatform)
113 Возвращает Result
```

<a id="sym-134873"></a>

## UDataflowComponent::CreateSceneProxy

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowComponent.cpp, строка 116 · function

```
FPrimitiveSceneProxy * UDataflowComponent::CreateSceneProxy()
```

AST · строки 116–120

```
119 Возвращает GeometryCollection::Facades::FRenderingFacade(RenderCollection).CanRenderSurface() ? new FDataflowEngineSceneProxy(this) : nullptr
```

<a id="sym-134874"></a>

## UDataflowComponent::GetMaterial

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowComponent.cpp, строка 122 · function

```
UMaterialInterface * UDataflowComponent::GetMaterial(int32 Index) const
```

AST · строки 122–125

```
124 Возвращает Dataflow->Material ? Dataflow->Material : GetDefaultMaterial()
```

<a id="sym-134875"></a>

## UDataflowComponent::GetDefaultMaterial

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowComponent.cpp, строка 127 · function

```
UMaterialInterface * UDataflowComponent::GetDefaultMaterial() const
```

AST · строки 127–131

```
129 Объявляет — const TCHAR* Path = TEXT("/Engine/EditorMaterials/Dataflow/DataflowVertexMaterial.DataflowVertexMaterial");
130 Возвращает LoadObject<UMaterialInterface>(nullptr, Path, nullptr, LOAD_None, nullptr)
```

<a id="sym-134876"></a>

## FDataflowSelectionState::UpdateSelection

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowComponentSelectionState.cpp, строка 9 · function

```
void FDataflowSelectionState::UpdateSelection(UDataflowComponent * DataflowComponent)
```

AST · строки 9–73

```
11 Объявляет — using namespace GeometryCollection::Facades;
12 Объявляет — FRenderingFacade Facade(DataflowComponent->ModifyRenderingCollection());
13 Если (Facade.IsValid())
15   Объявляет — TManagedArray<int32>& ObjectSelectionArray = Facade.ModifySelectionState();
16   Объявляет — TManagedArray<int32>& VertexSelectionArray = Facade.ModifyVertexSelection();
18   Если (Mode == EMode::DSS_Dataflow_Object)
20     Если (Nodes.Num())
22       Объявляет — const TManagedArray<FString>& GeomNameArray = Facade.GetGeometryName();
24       Объявляет — TArray<bool> bVisited;
25       Вызывает bVisited.Init(false, Nodes.Num())
27       Цикл — for (int i = 0; i < ObjectSelectionArray.Num(); i++)
29         Объявляет — ObjectID ID(GeomNameArray[i], i);
30         Записывает в ObjectSelectionArray[i] значение false
31         Объявляет — int32 IndexOf = Nodes.IndexOfByKey(ID);
32         Если (IndexOf != INDEX_NONE)
34           Записывает в ObjectSelectionArray[i] значение true
35           Записывает в bVisited[IndexOf] значение true
40       Цикл — for (int32 Ndx = bVisited.Num() - 1; 0 <= Ndx; Ndx--)
42         Если (!bVisited[Ndx])
44           Вызывает Nodes.RemoveAt(Ndx)
48     Иначе
50       Вызывает ObjectSelectionArray.Fill(0)
53   Иначе
53     Если (Mode == EMode::DSS_Dataflow_Vertex)
55       Вызывает VertexSelectionArray.Fill(0)
57       Объявляет — int32 NumVertices = VertexSelectionArray.Num();
58       Перебор — for (int32 Index : Vertices)
60         Если (Index < NumVertices)
62           Записывает в VertexSelectionArray[Index] значение 1
66     Иначе
68       Вызывает VertexSelectionArray.Fill(0)
69       Вызывает ObjectSelectionArray.Fill(0)
```

<a id="sym-134877"></a>

## UE::Dataflow::RegisterEngineAnyTypes

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineAnyTypes.cpp, строка 11 · function

```
void UE::Dataflow::RegisterEngineAnyTypes()
```

Передаёт управление UE_DATAFLOW_REGISTER_ANYTYPE с аргументами FDataflowDynamicMeshArray. Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает UE_DATAFLOW_REGISTER_ANYTYPE(FDataflowDynamicMeshArray)
```

<a id="sym-134878"></a>

## FDataflowConverter::From

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineAnyTypes.h, строка 41 · function

```
void FDataflowConverter::From(const TFromType & From,TArray<TObjectPtr<UDynamicMesh>> & To)
```

AST · строки 41–51

```
43 Если (std::is_same_v<TFromType, TObjectPtr<UDynamicMesh>>)
45   Вызывает To.Init(From, 1)
47 Иначе
47   Если (std::is_same_v<TFromType, TArray<TObjectPtr<UDynamicMesh>>>)
49     Записывает в To значение From
```

<a id="sym-134879"></a>

## FDataflowConverter::To

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineAnyTypes.h, строка 54 · function

```
void FDataflowConverter::To(const TArray<TObjectPtr<UDynamicMesh>> & From,TToType & To)
```

AST · строки 54–66

```
56 Если (std::is_same_v<TToType, TObjectPtr<UDynamicMesh>>)
58   Записывает в To значение (From.Num()) ? From[0] : TObjectPtr<UDynamicMesh>()
60 Иначе
60   Если (std::is_same_v<TToType, TArray<TObjectPtr<UDynamicMesh>>>)
62     Записывает в To значение From
```

<a id="sym-134880"></a>

## UE::Dataflow::RegisterEngineAnyTypes

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineAnyTypes.h, строка 71 · prototype

```
void UE::Dataflow::RegisterEngineAnyTypes()
```

[Разбор связанной реализации](symbols-0135.md#sym-134877)

<a id="sym-134881"></a>

## UE::Dataflow::ContextCachingCallbacks

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineContextCaching.cpp, строка 12 · function

```
void UE::Dataflow::ContextCachingCallbacks()
```

AST · строки 12–50

```
14 Объявляет — using namespace UE::Dataflow;
22 Вызывает FContextCachingFactory::GetInstance()->RegisterSerializeFunction(FManagedArrayCollection::StaticType(), [](FArchive& Ar, FContextCacheElementBase* Element) { if (Ar.IsSaving()) { check(Element!=nullptr); // read from a explicit type and return a null element const FManagedArrayCollection EmptyCollection; // cache always return const data , because they are immutable, however the serialize method is not const and require a const_cast FManagedArrayCollection& Collection = const_cast<FManagedArrayCollection&>(FContextCachingFactory::GetTypedElement<FManagedArrayCollection>(Element, EmptyCollection)); Chaos::FChaosArchive ChaosAr(Ar); Collection.Serialize(ChaosAr); return (FContextCacheElementBase*)nullptr; } else if(Ar.IsLoading()) { check(Element == nullptr); // write into a explicit type and return a new element FManagedArrayCollection Collection; Chaos::FChaosArchive ChaosAr(Ar); Collection.Serialize(ChaosAr); return FContextCachingFactory::NewTypedElement<FManagedArrayCollection>(MoveTemp(Collection)); } return (FContextCacheElementBase*)nullptr; })
```

<a id="sym-134882"></a>

## UE::Dataflow::ContextCachingCallbacks::__anon6978a8d30102

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineContextCaching.cpp, строка 24 · function

```
UE::Dataflow::ContextCachingCallbacks::__anon6978a8d30102(FArchive& Ar, FContextCacheElementBase* Element)
```

Лямбда AST · строки 24–48

```
23 Захват лямбды — []
25 Если (Ar.IsSaving())
27   Вызывает check(Element!=nullptr)
29   Объявляет — const FManagedArrayCollection EmptyCollection;
31   Объявляет — FManagedArrayCollection& Collection = const_cast<FManagedArrayCollection&>(FContextCachingFactory::GetTypedElement<FManagedArrayCollection>(Element, EmptyCollection));
32   Объявляет — Chaos::FChaosArchive ChaosAr(Ar);
33   Вызывает Collection.Serialize(ChaosAr)
35   Возвращает (FContextCacheElementBase*)nullptr
37 Иначе
37   Если (Ar.IsLoading())
39     Вызывает check(Element == nullptr)
41     Объявляет — FManagedArrayCollection Collection;
42     Объявляет — Chaos::FChaosArchive ChaosAr(Ar);
43     Вызывает Collection.Serialize(ChaosAr)
45     Возвращает FContextCachingFactory::NewTypedElement<FManagedArrayCollection>(MoveTemp(Collection))
47 Возвращает (FContextCacheElementBase*)nullptr
```

<a id="sym-134883"></a>

## UE::Dataflow::ContextCachingCallbacks

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineContextCaching.h, строка 13 · prototype

```
void UE::Dataflow::ContextCachingCallbacks()
```

[Разбор связанной реализации](symbols-0135.md#sym-134881)

Комментарий исходника

```
Rendering callbacks for the Dataflow Rendering Factory
```

<a id="sym-134884"></a>

## FDataflowEnginePlugin::StartupModule

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEnginePlugin.cpp, строка 22 · prototype

```
void FDataflowEnginePlugin::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-134885"></a>

## FDataflowEnginePlugin::ShutdownModule

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEnginePlugin.cpp, строка 23 · prototype

```
void FDataflowEnginePlugin::ShutdownModule()
```

[Разбор связанной реализации](symbols-0135.md#sym-134887)

<a id="sym-134886"></a>

## IMPLEMENT_MODULE

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEnginePlugin.cpp, строка 26 · function

```
IMPLEMENT_MODULE(FDataflowEnginePlugin,DataflowEnginePlugin)
```

Границы Ctags · строки 26–36

```
32 Вызывает UE::Dataflow::ContextCachingCallbacks()
33 Вызывает UE::Dataflow::RegisterEngineAnyTypes()
34 Вызывает FModuleManager::Get().LoadModule("DataflowEngine")
35 Вызывает FModuleManager::Get().LoadModule("DataflowSimulation")
```

<a id="sym-134887"></a>

## FDataflowEnginePlugin::ShutdownModule

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEnginePlugin.cpp, строка 39 · function

```
void FDataflowEnginePlugin::ShutdownModule()
```

AST · строки 39–42

```
40 Пустое тело функции.
```

<a id="sym-134888"></a>

## IDataflowEnginePlugin::Get

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEnginePlugin.h, строка 29 · function

```
IDataflowEnginePlugin & IDataflowEnginePlugin::Get()
```

Границы Ctags · строки 29–32

```
31 Возвращает FModuleManager::LoadModuleChecked< IDataflowEnginePlugin >( "DataflowEnginePlugin" )
```

<a id="sym-134889"></a>

## IDataflowEnginePlugin::IsAvailable

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEnginePlugin.h, строка 39 · function

```
bool IDataflowEnginePlugin::IsAvailable()
```

AST · строки 39–42

```
41 Возвращает FModuleManager::Get().IsModuleLoaded( "DataflowEnginePlugin" )
```

<a id="sym-134890"></a>

## IMPLEMENT_HIT_PROXY

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneHitProxies.cpp, строка 6 · prototype

```
IMPLEMENT_HIT_PROXY(HDataflowDefault,HActor)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-134891"></a>

## IMPLEMENT_HIT_PROXY

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneHitProxies.cpp, строка 7 · prototype

```
IMPLEMENT_HIT_PROXY(HDataflowNode,HActor)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-134892"></a>

## IMPLEMENT_HIT_PROXY

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneHitProxies.cpp, строка 8 · prototype

```
IMPLEMENT_HIT_PROXY(HDataflowVertex,HActor)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-134893"></a>

## HDataflowDefault::HDataflowDefault

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneHitProxies.cpp, строка 10 · function

```
HDataflowDefault::HDataflowDefault(AActor * InActor,const UPrimitiveComponent * InPrimitiveComponent)
```

AST · строки 10–11

```
11 Инициализирует — : HActor(InActor, InPrimitiveComponent)
11 Пустое тело функции.
```

<a id="sym-134894"></a>

## HDataflowDefault::GetMouseCursor

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneHitProxies.cpp, строка 13 · function

```
EMouseCursor::Type HDataflowDefault::GetMouseCursor()
```

AST · строки 13–16

```
15 Возвращает EMouseCursor::Default
```

<a id="sym-134895"></a>

## HDataflowNode::HDataflowNode

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneHitProxies.cpp, строка 18 · function

```
HDataflowNode::HDataflowNode(AActor * InActor,const UPrimitiveComponent * InPrimitiveComponent,FString InNodeName,int32 InGeometryIndex)
```

AST · строки 18–24

```
19 Инициализирует — : HActor(InActor, InPrimitiveComponent)
21 Записывает в NodeName значение InNodeName
22 Записывает в GeometryIndex значение InGeometryIndex
23 Записывает в SectionIndex значение GeometryIndex
```

<a id="sym-134896"></a>

## HDataflowNode::GetMouseCursor

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneHitProxies.cpp, строка 26 · function

```
EMouseCursor::Type HDataflowNode::GetMouseCursor()
```

AST · строки 26–29

```
28 Возвращает EMouseCursor::Default
```

<a id="sym-134897"></a>

## HDataflowVertex::HDataflowVertex

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneHitProxies.cpp, строка 31 · function

```
HDataflowVertex::HDataflowVertex(AActor * InActor,const UPrimitiveComponent * InPrimitiveComponent,int32 InVertexIndex)
```

AST · строки 31–35

```
32 Инициализирует — : HActor(InActor, InPrimitiveComponent)
34 Записывает в SectionIndex значение InVertexIndex
```

<a id="sym-134898"></a>

## HDataflowVertex::GetMouseCursor

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneHitProxies.cpp, строка 37 · function

```
EMouseCursor::Type HDataflowVertex::GetMouseCursor()
```

AST · строки 37–40

```
39 Возвращает EMouseCursor::Crosshairs
```

<a id="sym-134899"></a>

## FDataflowEngineSceneProxy::FDataflowEngineSceneProxy

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneProxy.cpp, строка 29 · function

```
FDataflowEngineSceneProxy::FDataflowEngineSceneProxy(UDataflowComponent * Component)
```

AST · строки 29–39

```
30 Инициализирует — : FPrimitiveSceneProxy(Component) , DataflowComponent(Component) , ConstantData(Component->GetRenderingCollection().NewCopy()) , RenderMaterial(UMaterial::GetDefaultMaterial(MD_Surface)) , MaterialRelevance(Component->GetMaterialRelevance(GetScene().GetShaderPlatform())) , VertexFactory(GetScene().GetFeatureLevel(), "FDataflowEngineMeshVertexFactory") , BoxVertexFactory(GetScene().GetFeatureLevel(), "FDataflowEngineBoxInstanceVertexFactory")
38 Записывает в RenderMaterial значение GetRenderMaterial()
```

<a id="sym-134900"></a>

## FDataflowEngineSceneProxy::~FDataflowEngineSceneProxy

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneProxy.cpp, строка 41 · function

```
FDataflowEngineSceneProxy::~FDataflowEngineSceneProxy()
```

AST · строки 41–42

```
42 Пустое тело функции.
```

<a id="sym-134901"></a>

## FDataflowEngineSceneProxy::GetRenderMaterial

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneProxy.cpp, строка 44 · function

```
UMaterialInterface * FDataflowEngineSceneProxy::GetRenderMaterial() const
```

AST · строки 44–52

```
46 Объявляет — UMaterialInterface* RetRenderMaterial = DataflowComponent->GetMaterial(0);
47 Если (RetRenderMaterial == nullptr)
49   Записывает в RetRenderMaterial значение UMaterial::GetDefaultMaterial(MD_Surface)
51 Возвращает RetRenderMaterial
```

<a id="sym-134902"></a>

## FDataflowEngineSceneProxy::CreateRenderThreadResources

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneProxy.cpp, строка 54 · function

```
void FDataflowEngineSceneProxy::CreateRenderThreadResources(FRHICommandListBase & RHICmdList)
```

AST · строки 54–65

```
56 Вызывает check(ConstantData)
57 Вызывает check(RenderMaterial)
59 Ветка препроцессора — #if WITH_EDITOR
60   Вызывает SetUsedMaterialForVerification({RenderMaterial})
63 Вызывает CreateInstancedVertexRenderThreadResources(RHICmdList)
64 Вызывает CreateMeshRenderThreadResources(RHICmdList)
```

<a id="sym-134903"></a>

## FDataflowEngineSceneProxy::DestroyRenderThreadResources

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneProxy.cpp, строка 68 · function

```
void FDataflowEngineSceneProxy::DestroyRenderThreadResources()
```

AST · строки 68–75

```
70 Вызывает DestroyInstancedVertexRenderThreadResources()
71 Вызывает DestroyMeshRenderThreadResources()
73 Операция — delete ConstantData
74 Записывает в ConstantData значение nullptr
```

<a id="sym-134904"></a>

## FDataflowEngineSceneProxy::CreateHitProxies

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneProxy.cpp, строка 79 · function

```
HHitProxy * FDataflowEngineSceneProxy::CreateHitProxies(UPrimitiveComponent * Component,TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

AST · строки 79–117

```
81 Вызывает check(!IsInRenderingThread())
83 Объявляет — GeometryCollection::Facades::FRenderingFacade Facade(*ConstantData);
84 Если (Facade.NumTriangles() > 0)
86   Вызывает OutHitProxies.Add(new HDataflowDefault(Component->GetOwner(), Component))
87   Вызывает LocalHitProxies.Add(OutHitProxies.Last())
89   Объявляет — const FDataflowSelectionState& State = DataflowComponent->GetSelectionState();
90   Если (State.Mode == FDataflowSelectionState::EMode::DSS_Dataflow_Object)
92     Объявляет — const TManagedArray<FString>& NodeName = Facade.GetGeometryName();
93     Объявляет — TManagedArray<int32>& GeometryHitProxyIndex = Facade.ModifyGeometryHitProxyIndex();
95     Объявляет — int32 NumGeom = Facade.NumGeometry();
96     Цикл — for (int i = 0; i < NumGeom; i++)
98       Вызывает OutHitProxies.Add(new HDataflowNode(Component->GetOwner(), Component, NodeName[i], i))
99       Вызывает LocalHitProxies.Add(OutHitProxies.Last())
100       Записывает в GeometryHitProxyIndex[i] значение LocalHitProxies.Num() - 1
103   Иначе
103     Если (State.Mode == FDataflowSelectionState::EMode::DSS_Dataflow_Vertex)
105       Объявляет — TManagedArray<int32>& VertexHitProxyIndex = Facade.ModifyVertexHitProxyIndex();
107       Объявляет — int32 NumVerts = Facade.NumVertices();
108       Цикл — for (int i = 0; i < NumVerts; i++)
110         Вызывает OutHitProxies.Add(new HDataflowVertex(Component->GetOwner(), Component, i))
111         Вызывает LocalHitProxies.Add(OutHitProxies.Last())
112         Записывает в VertexHitProxyIndex[i] значение LocalHitProxies.Num() - 1
116 Возвращает FPrimitiveSceneProxy::CreateHitProxies(Component, OutHitProxies)
```

<a id="sym-134905"></a>

## FDataflowEngineSceneProxy::GetDynamicMeshElements

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneProxy.cpp, строка 121 · function

```
void FDataflowEngineSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 121–136

```
124 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_OverlaySceneProxy_GetDynamicMeshElements)
126 Вызывает check(RenderMaterial)
128 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
130   Если (VisibilityMap & (1 << ViewIndex))
132     Вызывает GetMeshDynamicMeshElements(ViewIndex, Collector)
133     Вызывает GetDynamicInstancedVertexMeshElements(ViewIndex, Collector)
```

<a id="sym-134906"></a>

## FDataflowEngineSceneProxy::CreateMeshRenderThreadResources

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneProxy.cpp, строка 142 · function

```
void FDataflowEngineSceneProxy::CreateMeshRenderThreadResources(FRHICommandListBase & RHICmdList)
```

AST · строки 142–244

```
144 Объявляет — GeometryCollection::Facades::FRenderingFacade Facade(*ConstantData);
145 Объявляет — const FDataflowSelectionState& State = DataflowComponent->GetSelectionState();
146 Вызывает check(Facade.CanRenderSurface())
148 Объявляет — const int32 NumTriangleVertices = Facade.NumTriangles();
149 Объявляет — const int32 NumTriangleIndices = Facade.NumTriangles();
150 Объявляет — const int32 TotalNumVertices = NumTriangleVertices * 3;
151 Объявляет — const int32 TotalNumIndices = NumTriangleIndices * 3;
152 Объявляет — constexpr int32 NumTextureCoordinates = 1;
154 Вызывает VertexBuffers.PositionVertexBuffer.Init(TotalNumVertices)
155 Вызывает VertexBuffers.StaticMeshVertexBuffer.Init(TotalNumVertices, NumTextureCoordinates)
156 Вызывает VertexBuffers.ColorVertexBuffer.Init(TotalNumVertices)
157 Вызывает IndexBuffer.Indices.SetNumUninitialized(TotalNumIndices)
164 Если (Facade.NumTriangles() > 0)
166   Объявляет — int32 NumGeom = Facade.NumGeometry();
167   Цикл — for (int i = 0; i < NumGeom; i++)
169     Если (Facade.GetIndicesCount()[i] != 0)
171       Вызывает MeshBatchDatas.Emplace()
172       Объявляет — FDataflowTriangleSetMeshBatchData& MeshBatchData = MeshBatchDatas.Last();
174       Записывает в MeshBatchData.MinVertexIndex значение Facade.GetIndicesStart()[i] * 3
175       Записывает в MeshBatchData.MaxVertexIndex значение MeshBatchData.MinVertexIndex + Facade.GetIndicesCount()[i] * 3 - 1
176       Записывает в MeshBatchData.FirstTriangleIndex значение Facade.GetIndicesStart()[i] * 3
177       Записывает в MeshBatchData.NumTriangles значение Facade.GetIndicesCount()[i]
178       Записывает в MeshBatchData.GeomIndex значение i
179       Записывает в MeshBatchData.MeshTransform значение Facade.GetGeometryTransform()[i]
184   Объявляет — const TManagedArray<FIntVector>& Indices = Facade.GetIndices();
185   Объявляет — const TManagedArray<FVector3f>& Vertex = Facade.GetVertices();
186   Объявляет — const TManagedArray<int32>& SelectionArray = Facade.GetSelectionState();
187   Объявляет — const TManagedArray<int32>& GeomIndex = Facade.GetVertexToGeometryIndex();
188   Объявляет — const TManagedArray<FLinearColor>& VertexColor = Facade.GetVertexColor();
195   Вызывает ParallelFor(Facade.NumTriangles(), [&](int32 i) { const int32 VertexBufferIndex = 3 * i; const int32 IndexBufferIndex = 3 * i; const auto& P1 = Vertex[Indices[i][0]]; const auto& P2 = Vertex[Indices[i][1]]; const auto& P3 = Vertex[Indices[i][2]]; VertexBuffers.PositionVertexBuffer.VertexPosition(VertexBufferIndex + 0) = P1; VertexBuffers.PositionVertexBuffer.VertexPosition(VertexBufferIndex + 1) = P2; VertexBuffers.PositionVertexBuffer.VertexPosition(VertexBufferIndex + 2) = P3; FVector3f Tangent1 = (P2 - P1).GetSafeNormal(); FVector3f Tangent2 = (P3 - P2).GetSafeNormal(); FVector3f Normal = (Tangent2 ^ Tangent1).GetSafeNormal(); VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(VertexBufferIndex + 0, FVector3f(1, 0, 0), FVector3f(0, 1, 0), Normal); VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(VertexBufferIndex + 1, FVector3f(1, 0, 0), FVector3f(0, 1, 0), Normal); VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(VertexBufferIndex + 2, FVector3f(1, 0, 0), FVector3f(0, 1, 0), Normal); VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(VertexBufferIndex + 0, 0, FVector2f(0, 0)); VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(VertexBufferIndex + 1, 0, FVector2f(0, 0)); VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(VertexBufferIndex + 2, 0, FVector2f(0, 0)); FColor SelectionColor = (State.Mode == FDataflowSelectionState::EMode::DSS_Dataflow_Object) ? IDataflowEnginePlugin::SelectionPrimaryColor : IDataflowEnginePlugin::SelectionLockedPrimaryColor; VertexBuffers.ColorVertexBuffer.VertexColor(VertexBufferIndex + 0) = SelectionArray[GeomIndex[Indices[i][0]]] ? SelectionColor : VertexColor[Indices[i][0]].ToFColor(true); VertexBuffers.ColorVertexBuffer.VertexColor(VertexBufferIndex + 1) = SelectionArray[GeomIndex[Indices[i][1]]] ? SelectionColor : VertexColor[Indices[i][1]].ToFColor(true); VertexBuffers.ColorVertexBuffer.VertexColor(VertexBufferIndex + 2) = SelectionArray[GeomIndex[Indices[i][2]]] ? SelectionColor : VertexColor[Indices[i][2]].ToFColor(true); IndexBuffer.Indices[IndexBufferIndex + 0] = VertexBufferIndex + 0; IndexBuffer.Indices[IndexBufferIndex + 1] = VertexBufferIndex + 1; IndexBuffer.Indices[IndexBufferIndex + 2] = VertexBufferIndex + 2; })
231 Вызывает VertexBuffers.PositionVertexBuffer.InitResource(RHICmdList)
232 Вызывает VertexBuffers.StaticMeshVertexBuffer.InitResource(RHICmdList)
233 Вызывает VertexBuffers.ColorVertexBuffer.InitResource(RHICmdList)
235 Объявляет — FLocalVertexFactory::FDataType Data;
236 Вызывает VertexBuffers.PositionVertexBuffer.BindPositionVertexBuffer(&VertexFactory, Data)
237 Вызывает VertexBuffers.StaticMeshVertexBuffer.BindTangentVertexBuffer(&VertexFactory, Data)
238 Вызывает VertexBuffers.StaticMeshVertexBuffer.BindTexCoordVertexBuffer(&VertexFactory, Data)
239 Вызывает VertexBuffers.ColorVertexBuffer.BindColorVertexBuffer(&VertexFactory, Data)
240 Вызывает VertexFactory.SetData(RHICmdList, Data)
242 Вызывает VertexFactory.InitResource(RHICmdList)
243 Вызывает IndexBuffer.InitResource(RHICmdList)
```

<a id="sym-134907"></a>

## FDataflowEngineSceneProxy::CreateMeshRenderThreadResources::__anon9d49f4110102

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneProxy.cpp, строка 196 · function

```
FDataflowEngineSceneProxy::CreateMeshRenderThreadResources::__anon9d49f4110102(int32 i)
```

Лямбда AST · строки 196–228

```
195 Захват лямбды — [&]
197 Объявляет — const int32 VertexBufferIndex = 3 * i;
198 Объявляет — const int32 IndexBufferIndex = 3 * i;
200 Объявляет — const auto& P1 = Vertex[Indices[i][0]];
201 Объявляет — const auto& P2 = Vertex[Indices[i][1]];
202 Объявляет — const auto& P3 = Vertex[Indices[i][2]];
204 Записывает в VertexBuffers.PositionVertexBuffer.VertexPosition(VertexBufferIndex + 0) значение P1
205 Записывает в VertexBuffers.PositionVertexBuffer.VertexPosition(VertexBufferIndex + 1) значение P2
206 Записывает в VertexBuffers.PositionVertexBuffer.VertexPosition(VertexBufferIndex + 2) значение P3
208 Объявляет — FVector3f Tangent1 = (P2 - P1).GetSafeNormal();
209 Объявляет — FVector3f Tangent2 = (P3 - P2).GetSafeNormal();
210 Объявляет — FVector3f Normal = (Tangent2 ^ Tangent1).GetSafeNormal();
212 Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(VertexBufferIndex + 0, FVector3f(1, 0, 0), FVector3f(0, 1, 0), Normal)
213 Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(VertexBufferIndex + 1, FVector3f(1, 0, 0), FVector3f(0, 1, 0), Normal)
214 Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(VertexBufferIndex + 2, FVector3f(1, 0, 0), FVector3f(0, 1, 0), Normal)
216 Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(VertexBufferIndex + 0, 0, FVector2f(0, 0))
217 Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(VertexBufferIndex + 1, 0, FVector2f(0, 0))
218 Вызывает VertexBuffers.StaticMeshVertexBuffer.SetVertexUV(VertexBufferIndex + 2, 0, FVector2f(0, 0))
220 Объявляет — FColor SelectionColor = (State.Mode == FDataflowSelectionState::EMode::DSS_Dataflow_Object) ? IDataflowEnginePlugin::SelectionPrimaryColor : IDataflowEnginePlugin::SelectionLockedPrimaryColor;
221 Записывает в VertexBuffers.ColorVertexBuffer.VertexColor(VertexBufferIndex + 0) значение SelectionArray[GeomIndex[Indices[i][0]]] ? SelectionColor : VertexColor[Indices[i][0]].ToFColor(true)
222 Записывает в VertexBuffers.ColorVertexBuffer.VertexColor(VertexBufferIndex + 1) значение SelectionArray[GeomIndex[Indices[i][1]]] ? SelectionColor : VertexColor[Indices[i][1]].ToFColor(true)
223 Записывает в VertexBuffers.ColorVertexBuffer.VertexColor(VertexBufferIndex + 2) значение SelectionArray[GeomIndex[Indices[i][2]]] ? SelectionColor : VertexColor[Indices[i][2]].ToFColor(true)
225 Записывает в IndexBuffer.Indices[IndexBufferIndex + 0] значение VertexBufferIndex + 0
226 Записывает в IndexBuffer.Indices[IndexBufferIndex + 1] значение VertexBufferIndex + 1
227 Записывает в IndexBuffer.Indices[IndexBufferIndex + 2] значение VertexBufferIndex + 2
```

<a id="sym-134908"></a>

## FDataflowEngineSceneProxy::DestroyMeshRenderThreadResources

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneProxy.cpp, строка 248 · function

```
void FDataflowEngineSceneProxy::DestroyMeshRenderThreadResources()
```

AST · строки 248–257

```
250 Вызывает check(IsInRenderingThread())
251 Вызывает VertexBuffers.PositionVertexBuffer.ReleaseResource()
252 Вызывает VertexBuffers.StaticMeshVertexBuffer.ReleaseResource()
253 Вызывает VertexBuffers.ColorVertexBuffer.ReleaseResource()
254 Вызывает IndexBuffer.ReleaseResource()
255 Вызывает VertexFactory.ReleaseResource()
```

<a id="sym-134909"></a>

## FDataflowEngineSceneProxy::GetMeshDynamicMeshElements

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneProxy.cpp, строка 259 · function

```
void FDataflowEngineSceneProxy::GetMeshDynamicMeshElements(int32 ViewIndex,FMeshElementCollector & Collector) const
```

AST · строки 259–301

```
261 Объявляет — const GeometryCollection::Facades::FRenderingFacade Facade(*ConstantData);
262 Объявляет — const TManagedArray<int32>& GeometryHitProxyIndex = Facade.GetGeometryHitProxyIndex();
263 Объявляет — const FDataflowSelectionState& State = DataflowComponent->GetSelectionState();
265 Перебор — for (const FDataflowTriangleSetMeshBatchData& MeshBatchData : MeshBatchDatas)
267   Объявляет — const FMatrix BatchTransform = GetLocalToWorld() * MeshBatchData.MeshTransform.ToMatrixWithScale();
269   Объявляет — FDynamicPrimitiveUniformBuffer& DynamicPrimitiveUniformBuffer = Collector.AllocateOneFrameResource<FDynamicPrimitiveUniformBuffer>();
270   Вызывает DynamicPrimitiveUniformBuffer.Set(Collector.GetRHICommandList(), BatchTransform, BatchTransform, GetBounds(), GetLocalBounds(), true, false, AlwaysHasVelocity())
272   Объявляет — FMeshBatch& Mesh = Collector.AllocateMesh();
273   Записывает в Mesh.bWireframe значение false
274   Записывает в Mesh.VertexFactory значение &VertexFactory
275   Записывает в Mesh.MaterialRenderProxy значение RenderMaterial->GetRenderProxy()
276   Записывает в Mesh.ReverseCulling значение IsLocalToWorldDeterminantNegative()
277   Записывает в Mesh.Type значение PT_TriangleList
278   Записывает в Mesh.DepthPriorityGroup значение SDPG_World
279   Записывает в Mesh.bCanApplyViewModeOverrides значение true
281   Объявляет — FMeshBatchElement& BatchElement = Mesh.Elements[0];
282   Записывает в BatchElement.IndexBuffer значение &IndexBuffer
283   Записывает в BatchElement.PrimitiveUniformBufferResource значение &DynamicPrimitiveUniformBuffer.UniformBuffer
284   Записывает в BatchElement.FirstIndex значение MeshBatchData.FirstTriangleIndex
285   Записывает в BatchElement.NumPrimitives значение MeshBatchData.NumTriangles
286   Записывает в BatchElement.MinVertexIndex значение MeshBatchData.MinVertexIndex
287   Записывает в BatchElement.MaxVertexIndex значение MeshBatchData.MaxVertexIndex
289   Ветка препроцессора — #if WITH_EDITOR
290     Если (State.Mode == FDataflowSelectionState::EMode::DSS_Dataflow_Object)
292       Записывает в Mesh.BatchHitProxyId значение LocalHitProxies[GeometryHitProxyIndex[MeshBatchData.GeomIndex]]->Id
294     Иначе
296       Записывает в Mesh.BatchHitProxyId значение LocalHitProxies[0]->Id
299   Вызывает Collector.AddMesh(ViewIndex, Mesh)
```

<a id="sym-134910"></a>

## FDataflowEngineSceneProxy::CreateInstancedVertexRenderThreadResources

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneProxy.cpp, строка 308 · function

```
void FDataflowEngineSceneProxy::CreateInstancedVertexRenderThreadResources(FRHICommandListBase & RHICmdList)
```

AST · строки 308–399

```
310 Объявляет — const FDataflowSelectionState& State = DataflowComponent->GetSelectionState();
311 Если (State.Mode == FDataflowSelectionState::EMode::DSS_Dataflow_Vertex)
313   Объявляет — const bool bCanUseGPUScene = UseGPUScene(GetScene().GetShaderPlatform());
314   Если (bCanUseGPUScene)
316     Объявляет — GeometryCollection::Facades::FRenderingFacade Facade(*ConstantData);
317     Объявляет — const TManagedArray<FVector3f>& Vertex = Facade.GetVertices();
318     Объявляет — const TManagedArray<int32>& VertexSelection = Facade.GetVertexSelection();
319     Объявляет — const TManagedArray<int32>& GeometrySelection = Facade.GetSelectionState();
320     Объявляет — const TManagedArray<int32>& VertexToGeometryMap = Facade.GetVertexToGeometryIndex();
322     Записывает в NumRenderedVerts значение Facade.NumVerticesOnSelectedGeometry()
323     Объявляет — const int32 NumElements = BoxIndicesArray.Num() * 3;
324     Объявляет — const int32 TotalNumElements = NumElements * NumRenderedVerts;
325     Объявляет — constexpr int32 NumTextureCoordinates = 1;
327     Если (NumRenderedVerts)
329       Вызывает BoxVertexBuffers.PositionVertexBuffer.Init(TotalNumElements)
330       Вызывает BoxVertexBuffers.StaticMeshVertexBuffer.Init(TotalNumElements, NumTextureCoordinates)
331       Вызывает BoxVertexBuffers.ColorVertexBuffer.Init(TotalNumElements)
332       Вызывает BoxIndexBuffer.Indices.SetNumUninitialized(TotalNumElements)
334       Вызывает VertexBatchDatas.SetNum(NumRenderedVerts)
335       Цикл — for (int32 VertIndex = 0, Vdx = 0; VertIndex < Facade.NumVertices(); VertIndex++)
337         Если (GeometrySelection[VertexToGeometryMap[VertIndex]])
339           Записывает в VertexBatchDatas[Vdx].FirstElementIndex значение Vdx * NumElements
340           Записывает в VertexBatchDatas[Vdx].NumElements значение BoxIndicesArray.Num()
341           Записывает в VertexBatchDatas[Vdx].MinVertexIndex значение Vdx * NumElements
342           Записывает в VertexBatchDatas[Vdx].MaxVertexIndex значение Vdx * NumElements + NumElements - 1
343           Записывает в VertexBatchDatas[Vdx].VertexIndex значение VertIndex
345           Цикл — for (int32 Idx = 0; Idx < BoxIndicesArray.Num(); Idx++)
347             Объявляет — const int32 BufferIndex = (Vdx * NumElements) + Idx * 3;
349             Объявляет — float Scale = 2.0;
350             Объявляет — const auto& P1 = BoxVertexArray[BoxIndicesArray[Idx][0]] * Scale + Vertex[VertIndex];
351             Объявляет — const auto& P2 = BoxVertexArray[BoxIndicesArray[Idx][1]] * Scale + Vertex[VertIndex];
352             Объявляет — const auto& P3 = BoxVertexArray[BoxIndicesArray[Idx][2]] * Scale + Vertex[VertIndex];
354             Записывает в BoxVertexBuffers.PositionVertexBuffer.VertexPosition(BufferIndex + 0) значение P1
355             Записывает в BoxVertexBuffers.PositionVertexBuffer.VertexPosition(BufferIndex + 1) значение P2
356             Записывает в BoxVertexBuffers.PositionVertexBuffer.VertexPosition(BufferIndex + 2) значение P3
358             Объявляет — FVector3f Tangent1 = (P2 - P1).GetSafeNormal();
359             Объявляет — FVector3f Tangent2 = (P3 - P2).GetSafeNormal();
360             Объявляет — FVector3f Normal = (Tangent2 ^ Tangent1).GetSafeNormal();
362             Вызывает BoxVertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(BufferIndex + 0, FVector3f(1, 0, 0), FVector3f(0, 1, 0), Normal)
363             Вызывает BoxVertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(BufferIndex + 1, FVector3f(1, 0, 0), FVector3f(0, 1, 0), Normal)
364             Вызывает BoxVertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(BufferIndex + 2, FVector3f(1, 0, 0), FVector3f(0, 1, 0), Normal)
366             Вызывает BoxVertexBuffers.StaticMeshVertexBuffer.SetVertexUV(BufferIndex + 0, 0, FVector2f(0, 0))
367             Вызывает BoxVertexBuffers.StaticMeshVertexBuffer.SetVertexUV(BufferIndex + 1, 0, FVector2f(0, 0))
368             Вызывает BoxVertexBuffers.StaticMeshVertexBuffer.SetVertexUV(BufferIndex + 2, 0, FVector2f(0, 0))
370             Объявляет — FColor FaceColor = VertexSelection[VertIndex] ? IDataflowEnginePlugin::SelectionPrimaryColor : IDataflowEnginePlugin::VertexColor;
371             Записывает в BoxVertexBuffers.ColorVertexBuffer.VertexColor(BufferIndex + 0) значение FaceColor
372             Записывает в BoxVertexBuffers.ColorVertexBuffer.VertexColor(BufferIndex + 1) значение FaceColor
373             Записывает в BoxVertexBuffers.ColorVertexBuffer.VertexColor(BufferIndex + 2) значение FaceColor
375             Записывает в BoxIndexBuffer.Indices[BufferIndex + 0] значение BufferIndex + 0
376             Записывает в BoxIndexBuffer.Indices[BufferIndex + 1] значение BufferIndex + 1
377             Записывает в BoxIndexBuffer.Indices[BufferIndex + 2] значение BufferIndex + 2
379           Операция — Vdx++
383       Вызывает BoxVertexBuffers.PositionVertexBuffer.InitResource(RHICmdList)
384       Вызывает BoxVertexBuffers.StaticMeshVertexBuffer.InitResource(RHICmdList)
385       Вызывает BoxVertexBuffers.ColorVertexBuffer.InitResource(RHICmdList)
387       Объявляет — FLocalVertexFactory::FDataType Data;
388       Вызывает BoxVertexBuffers.PositionVertexBuffer.BindPositionVertexBuffer(&VertexFactory, Data)
389       Вызывает BoxVertexBuffers.StaticMeshVertexBuffer.BindTangentVertexBuffer(&VertexFactory, Data)
390       Вызывает BoxVertexBuffers.StaticMeshVertexBuffer.BindTexCoordVertexBuffer(&VertexFactory, Data)
391       Вызывает BoxVertexBuffers.ColorVertexBuffer.BindColorVertexBuffer(&VertexFactory, Data)
392       Вызывает BoxVertexFactory.SetData(RHICmdList, Data)
394       Вызывает BoxVertexFactory.InitResource(RHICmdList)
395       Вызывает BoxIndexBuffer.InitResource(RHICmdList)
```

<a id="sym-134911"></a>

## FDataflowEngineSceneProxy::DestroyInstancedVertexRenderThreadResources

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneProxy.cpp, строка 401 · function

```
void FDataflowEngineSceneProxy::DestroyInstancedVertexRenderThreadResources()
```

AST · строки 401–411

```
403 Если (NumRenderedVerts)
405   Вызывает BoxVertexBuffers.PositionVertexBuffer.ReleaseResource()
406   Вызывает BoxVertexBuffers.StaticMeshVertexBuffer.ReleaseResource()
407   Вызывает BoxVertexBuffers.ColorVertexBuffer.ReleaseResource()
408   Вызывает BoxIndexBuffer.ReleaseResource()
409   Вызывает BoxVertexFactory.ReleaseResource()
```

<a id="sym-134912"></a>

## FDataflowEngineSceneProxy::GetDynamicInstancedVertexMeshElements

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneProxy.cpp, строка 413 · function

```
void FDataflowEngineSceneProxy::GetDynamicInstancedVertexMeshElements(int32 ViewIndex,FMeshElementCollector & Collector) const
```

AST · строки 413–455

```
415 Если (NumRenderedVerts)
417   Если (DataflowComponent->GetSelectionState().Mode == FDataflowSelectionState::EMode::DSS_Dataflow_Vertex)
419     Объявляет — GeometryCollection::Facades::FRenderingFacade Facade(*ConstantData);
420     Объявляет — const TManagedArray<FVector3f>& Vertex = Facade.GetVertices();
421     Объявляет — const TManagedArray<int32>& VertexHitProxyIndex = Facade.GetVertexHitProxyIndex();
422     Объявляет — const int32 NumVertices = Facade.NumVertices();
423     Объявляет — const int32 NumElements = BoxIndicesArray.Num() * 3;
425     Перебор — for (const FDataflowVertexBatchData& VertexBatchData : VertexBatchDatas)
427       Объявляет — FDynamicPrimitiveUniformBuffer& DynamicPrimitiveUniformBuffer = Collector.AllocateOneFrameResource<FDynamicPrimitiveUniformBuffer>();
428       Вызывает DynamicPrimitiveUniformBuffer.Set(Collector.GetRHICommandList(), GetLocalToWorld(), GetLocalToWorld(), GetBounds(), GetLocalBounds(), true, false, AlwaysHasVelocity())
430       Объявляет — FMeshBatch& Mesh = Collector.AllocateMesh();
431       Записывает в Mesh.CastShadow значение false
432       Записывает в Mesh.bUseAsOccluder значение false
433       Записывает в Mesh.VertexFactory значение &BoxVertexFactory
434       Записывает в Mesh.MaterialRenderProxy значение RenderMaterial->GetRenderProxy()
435       Записывает в Mesh.ReverseCulling значение IsLocalToWorldDeterminantNegative()
436       Записывает в Mesh.Type значение PT_TriangleList
437       Записывает в Mesh.DepthPriorityGroup значение SDPG_World
438       Записывает в Mesh.bCanApplyViewModeOverrides значение true
440       Объявляет — FMeshBatchElement& BatchElement = Mesh.Elements[0];
441       Записывает в BatchElement.IndexBuffer значение &BoxIndexBuffer
442       Записывает в BatchElement.PrimitiveUniformBufferResource значение &DynamicPrimitiveUniformBuffer.UniformBuffer
443       Записывает в BatchElement.FirstIndex значение VertexBatchData.FirstElementIndex
444       Записывает в BatchElement.NumPrimitives значение VertexBatchData.NumElements
445       Записывает в BatchElement.MinVertexIndex значение VertexBatchData.MinVertexIndex
446       Записывает в BatchElement.MaxVertexIndex значение VertexBatchData.MaxVertexIndex
448       Ветка препроцессора — #if WITH_EDITOR
449         Записывает в Mesh.BatchHitProxyId значение LocalHitProxies[VertexHitProxyIndex[VertexBatchData.VertexIndex]]->Id
451       Вызывает Collector.AddMesh(ViewIndex, Mesh)
```

<a id="sym-134913"></a>

## FDataflowEngineSceneProxy::CanBeOccluded

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneProxy.cpp, строка 460 · function

```
bool FDataflowEngineSceneProxy::CanBeOccluded() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 460–463

```
462 Возвращает false
```

<a id="sym-134914"></a>

## FDataflowEngineSceneProxy::GetViewRelevance

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneProxy.cpp, строка 465 · function

```
FPrimitiveViewRelevance FDataflowEngineSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 465–478

```
467 Объявляет — FPrimitiveViewRelevance Result;
468 Записывает в Result.bDrawRelevance значение IsShown(View)
469 Записывает в Result.bShadowRelevance значение IsShadowCast(View)
470 Записывает в Result.bDynamicRelevance значение true
471 Записывает в Result.bRenderInMainPass значение ShouldRenderInMainPass()
472 Записывает в Result.bUsesLightingChannels значение GetLightingChannelMask() != GetDefaultLightingChannelMask()
473 Записывает в Result.bRenderCustomDepth значение false
474 Записывает в Result.bTranslucentSelfShadow значение bCastVolumetricTranslucentShadow
475 Вызывает MaterialRelevance.SetPrimitiveViewRelevance(Result)
476 Записывает в Result.bVelocityRelevance значение false
477 Возвращает Result
```

<a id="sym-134915"></a>

## FDataflowEngineSceneProxy::GetTypeHash

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneProxy.cpp, строка 480 · function

```
SIZE_T FDataflowEngineSceneProxy::GetTypeHash() const
```

AST · строки 480–484

```
482 Объявляет — static SIZE_T UniquePointer;
483 Возвращает reinterpret_cast<SIZE_T>(&UniquePointer)
```

<a id="sym-134916"></a>

## FDataflowEngineSceneProxy::FDataflowEngineSceneProxy

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneProxy.h, строка 38 · prototype

```
FDataflowEngineSceneProxy::FDataflowEngineSceneProxy(UDataflowComponent * Component)
```

[Разбор связанной реализации](symbols-0135.md#sym-134899)

<a id="sym-134917"></a>

## FDataflowEngineSceneProxy::~FDataflowEngineSceneProxy

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneProxy.h, строка 39 · prototype

```
FDataflowEngineSceneProxy::~FDataflowEngineSceneProxy()
```

[Разбор связанной реализации](symbols-0135.md#sym-134900)

<a id="sym-134918"></a>

## FDataflowEngineSceneProxy::GetViewRelevance

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneProxy.h, строка 42 · prototype

```
FPrimitiveViewRelevance FDataflowEngineSceneProxy::GetViewRelevance(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-0135.md#sym-134914)

Комментарий исходника

```
~ FPrimitiveSceneProxy
```

<a id="sym-134919"></a>

## FDataflowEngineSceneProxy::CanBeOccluded

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneProxy.h, строка 43 · prototype

```
bool FDataflowEngineSceneProxy::CanBeOccluded() const
```

[Разбор связанной реализации](symbols-0135.md#sym-134913)

<a id="sym-134920"></a>

## FDataflowEngineSceneProxy::GetMemoryFootprint

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneProxy.h, строка 44 · function

```
uint32 FDataflowEngineSceneProxy::GetMemoryFootprint() const
```

AST · строки 44–44

```
44 Возвращает sizeof(*this) + GetAllocatedSize()
```

<a id="sym-134921"></a>

## FDataflowEngineSceneProxy::GetTypeHash

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneProxy.h, строка 45 · prototype

```
SIZE_T FDataflowEngineSceneProxy::GetTypeHash() const
```

[Разбор связанной реализации](symbols-0135.md#sym-134915)

<a id="sym-134922"></a>

## FDataflowEngineSceneProxy::CreateRenderThreadResources

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneProxy.h, строка 46 · prototype

```
void FDataflowEngineSceneProxy::CreateRenderThreadResources(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0135.md#sym-134902)

<a id="sym-134923"></a>

## FDataflowEngineSceneProxy::DestroyRenderThreadResources

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneProxy.h, строка 47 · prototype

```
void FDataflowEngineSceneProxy::DestroyRenderThreadResources()
```

[Разбор связанной реализации](symbols-0135.md#sym-134903)

<a id="sym-134924"></a>

## FDataflowEngineSceneProxy::GetDynamicMeshElements

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneProxy.h, строка 48 · prototype

```
void FDataflowEngineSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-0135.md#sym-134905)

<a id="sym-134925"></a>

## FDataflowEngineSceneProxy::CreateHitProxies

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneProxy.h, строка 50 · prototype

```
HHitProxy * FDataflowEngineSceneProxy::CreateHitProxies(UPrimitiveComponent * Component,TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

[Разбор связанной реализации](symbols-0135.md#sym-134904)

<a id="sym-134926"></a>

## FDataflowEngineSceneProxy::GetRenderMaterial

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneProxy.h, строка 62 · prototype

```
UMaterialInterface * FDataflowEngineSceneProxy::GetRenderMaterial() const
```

[Разбор связанной реализации](symbols-0135.md#sym-134901)

<a id="sym-134927"></a>

## FDataflowEngineSceneProxy::CreateMeshRenderThreadResources

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneProxy.h, строка 76 · prototype

```
void FDataflowEngineSceneProxy::CreateMeshRenderThreadResources(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0135.md#sym-134906)

Комментарий исходника

```
Create rendering resources for surface selection data.
```

<a id="sym-134928"></a>

## FDataflowEngineSceneProxy::DestroyMeshRenderThreadResources

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneProxy.h, строка 78 · prototype

```
void FDataflowEngineSceneProxy::DestroyMeshRenderThreadResources()
```

[Разбор связанной реализации](symbols-0135.md#sym-134908)

Комментарий исходника

```
Destroy rendering resources for surface selection data.
```

<a id="sym-134929"></a>

## FDataflowEngineSceneProxy::GetMeshDynamicMeshElements

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneProxy.h, строка 80 · prototype

```
void FDataflowEngineSceneProxy::GetMeshDynamicMeshElements(int32 ViewIndex,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-0135.md#sym-134909)

Комментарий исходника

```
Build MeshElements for rendering surface selection data.
```

<a id="sym-134930"></a>

## FDataflowEngineSceneProxy::CreateInstancedVertexRenderThreadResources

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneProxy.h, строка 94 · prototype

```
void FDataflowEngineSceneProxy::CreateInstancedVertexRenderThreadResources(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0135.md#sym-134910)

Комментарий исходника

```
Create rendering resources for vertex selection data.
```

<a id="sym-134931"></a>

## FDataflowEngineSceneProxy::DestroyInstancedVertexRenderThreadResources

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneProxy.h, строка 96 · prototype

```
void FDataflowEngineSceneProxy::DestroyInstancedVertexRenderThreadResources()
```

[Разбор связанной реализации](symbols-0135.md#sym-134911)

Комментарий исходника

```
Destroy rendering resources for vertex selection data.
```

<a id="sym-134932"></a>

## FDataflowEngineSceneProxy::GetDynamicInstancedVertexMeshElements

Plugins/Dataflow/Source/DataflowEnginePlugin/Private/Dataflow/DataflowEngineSceneProxy.h, строка 98 · prototype

```
void FDataflowEngineSceneProxy::GetDynamicInstancedVertexMeshElements(int32 ViewIndex,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-0135.md#sym-134912)

Комментарий исходника

```
Build MeshElements for rendering vertex selection data.
```

<a id="sym-134933"></a>

## ADataflowActor::GetDataflowComponent

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowActor.h, строка 26 · function

```
UDataflowComponent * ADataflowActor::GetDataflowComponent() const
```

AST · строки 26–26

```
26 Возвращает DataflowComponent
```

<a id="sym-134934"></a>

## ADataflowActor::GetReferencedContentObjects

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowActor.h, строка 30 · prototype

```
UE_API bool ADataflowActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

[Разбор связанной реализации](symbols-0135.md#sym-134859)

<a id="sym-134935"></a>

## UDataflowComponent::~UDataflowComponent

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowComponent.h, строка 27 · prototype

```
UE_API UDataflowComponent::~UDataflowComponent()
```

[Разбор связанной реализации](symbols-0135.md#sym-134862)

<a id="sym-134936"></a>

## UDataflowComponent::Invalidate

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowComponent.h, строка 29 · prototype

```
UE_API void UDataflowComponent::Invalidate()
```

[Разбор связанной реализации](symbols-0135.md#sym-134863)

<a id="sym-134937"></a>

## UDataflowComponent::UpdateLocalBounds

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowComponent.h, строка 30 · prototype

```
UE_API void UDataflowComponent::UpdateLocalBounds()
```

[Разбор связанной реализации](symbols-0135.md#sym-134866)

<a id="sym-134938"></a>

## UDataflowComponent::CalcBounds

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowComponent.h, строка 34 · prototype

```
UE_API FBoxSphereBounds UDataflowComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0135.md#sym-134867)

Комментарий исходника

```
~ USceneComponent Interface.
```

<a id="sym-134939"></a>

## UDataflowComponent::CreateSceneProxy

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowComponent.h, строка 37 · prototype

```
UE_API FPrimitiveSceneProxy * UDataflowComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0135.md#sym-134873)

Комментарий исходника

```
~ UPrimitiveComponent Interface.
```

<a id="sym-134940"></a>

## UDataflowComponent::GetMaterial

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowComponent.h, строка 38 · prototype

```
UE_API UMaterialInterface * UDataflowComponent::GetMaterial(int32 Index) const
```

[Разбор связанной реализации](symbols-0135.md#sym-134874)

<a id="sym-134941"></a>

## UDataflowComponent::GetMaterialRelevance

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowComponent.h, строка 42 · prototype

```
UE_API FMaterialRelevance UDataflowComponent::GetMaterialRelevance(ERHIFeatureLevel::Type InFeatureLevel) const
```

[Разбор связанной реализации](symbols-0135.md#sym-134871)

Комментарий исходника

```
Rendering Support
```

<a id="sym-134942"></a>

## UDataflowComponent::GetMaterialRelevance

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowComponent.h, строка 43 · prototype

```
UE_API FMaterialRelevance UDataflowComponent::GetMaterialRelevance(EShaderPlatform InShaderPlatform) const
```

[Разбор связанной реализации](symbols-0135.md#sym-134872)

<a id="sym-134943"></a>

## UDataflowComponent::GetDefaultMaterial

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowComponent.h, строка 44 · prototype

```
UE_API UMaterialInterface * UDataflowComponent::GetDefaultMaterial() const
```

[Разбор связанной реализации](symbols-0135.md#sym-134875)

<a id="sym-134944"></a>

## UDataflowComponent::ResetRenderTargets

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowComponent.h, строка 47 · prototype

```
UE_API void UDataflowComponent::ResetRenderTargets()
```

[Разбор связанной реализации](symbols-0135.md#sym-134864)

Комментарий исходника

```
Render Targets
```

<a id="sym-134945"></a>

## UDataflowComponent::AddRenderTarget

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowComponent.h, строка 48 · prototype

```
UE_API void UDataflowComponent::AddRenderTarget(const UDataflowEdNode * InTarget)
```

[Разбор связанной реализации](symbols-0135.md#sym-134865)

<a id="sym-134946"></a>

## UDataflowComponent::GetRenderTargets

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowComponent.h, строка 49 · function

```
const TArray<const UDataflowEdNode * > & UDataflowComponent::GetRenderTargets() const
```

Границы Ctags · строки 49–49

```
49 Возвращает RenderTargets
```

<a id="sym-134947"></a>

## UDataflowComponent::SetContext

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowComponent.h, строка 52 · function

```
void UDataflowComponent::SetContext(TSharedPtr<UE::Dataflow::FContext> InContext)
```

Выполняет присваивание Context из InContext. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–52

```
52 Записывает в Context значение InContext
```

<a id="sym-134948"></a>

## UDataflowComponent::SetRenderingCollection

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowComponent.h, строка 55 · prototype

```
UE_API void UDataflowComponent::SetRenderingCollection(FManagedArrayCollection && InCollection)
```

[Разбор связанной реализации](symbols-0135.md#sym-134868)

Комментарий исходника

```
RenderCollection
```

<a id="sym-134949"></a>

## UDataflowComponent::GetRenderingCollection

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowComponent.h, строка 56 · prototype

```
UE_API const FManagedArrayCollection & UDataflowComponent::GetRenderingCollection() const
```

[Разбор связанной реализации](symbols-0135.md#sym-134869)

<a id="sym-134950"></a>

## UDataflowComponent::ModifyRenderingCollection

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowComponent.h, строка 57 · prototype

```
UE_API FManagedArrayCollection & UDataflowComponent::ModifyRenderingCollection()
```

[Разбор связанной реализации](symbols-0135.md#sym-134870)

<a id="sym-134951"></a>

## UDataflowComponent::SetDataflow

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowComponent.h, строка 60 · function

```
void UDataflowComponent::SetDataflow(const UDataflow * InDataflow)
```

Выполняет присваивание Dataflow из InDataflow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–60

```
60 Записывает в Dataflow значение InDataflow
```

<a id="sym-134952"></a>

## UDataflowComponent::GetDataflow

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowComponent.h, строка 61 · function

```
const UDataflow * UDataflowComponent::GetDataflow() const
```

AST · строки 61–61

```
61 Возвращает Dataflow
```

<a id="sym-134953"></a>

## UDataflowComponent::GetSelectionState

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowComponent.h, строка 64 · function

```
const FDataflowSelectionState & UDataflowComponent::GetSelectionState() const
```

Границы Ctags · строки 64–64

```
64 Возвращает SelectionState
```

<a id="sym-134954"></a>

## UDataflowComponent::SetSelectionState

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowComponent.h, строка 65 · function

```
void UDataflowComponent::SetSelectionState(const FDataflowSelectionState & InState)
```

AST · строки 65–69

```
67 Записывает в bUpdateSelection значение true
68 Записывает в SelectionState значение InState
```

<a id="sym-134955"></a>

## UDataflowComponent::SetViewMode

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowComponent.h, строка 74 · function

```
void UDataflowComponent::SetViewMode(const UE::Dataflow::IDataflowConstructionViewMode * InViewMode)
```

Выполняет присваивание ViewMode из InViewMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–77

```
76 Записывает в ViewMode значение InViewMode
```

<a id="sym-134956"></a>

## FDataflowSelectionState::ObjectID::ObjectID

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowComponentSelectionState.h, строка 16 · function

```
FDataflowSelectionState::ObjectID::ObjectID(FString InName,int32 InID)
```

AST · строки 16–16

```
16 Инициализирует — : Name(InName), ID(InID)
16 Пустое тело функции.
```

<a id="sym-134957"></a>

## FDataflowSelectionState::ObjectID::operator ==

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowComponentSelectionState.h, строка 18 · function

```
bool FDataflowSelectionState::ObjectID::operator ==(const ObjectID & A) const
```

Возвращает результат A.Name.Equals с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–20

```
19 Возвращает A.Name.Equals(Name)
```

<a id="sym-134958"></a>

## FDataflowSelectionState::FDataflowSelectionState

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowComponentSelectionState.h, строка 35 · function

```
FDataflowSelectionState::FDataflowSelectionState(EMode InMode)
```

AST · строки 35–35

```
35 Инициализирует — : Mode(InMode)
35 Пустое тело функции.
```

<a id="sym-134959"></a>

## FDataflowSelectionState::FDataflowSelectionState

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowComponentSelectionState.h, строка 36 · function

```
FDataflowSelectionState::FDataflowSelectionState(const UDataflowComponent * DataflowComponent)
```

Передаёт управление check с аргументами DataflowComponent. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает check(DataflowComponent)
```

<a id="sym-134960"></a>

## FDataflowSelectionState::UpdateSelection

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowComponentSelectionState.h, строка 41 · prototype

```
UE_API void FDataflowSelectionState::UpdateSelection(UDataflowComponent * DataflowComponent)
```

[Разбор связанной реализации](symbols-0135.md#sym-134876)

<a id="sym-134961"></a>

## FDataflowSelectionState::IsEmpty

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowComponentSelectionState.h, строка 43 · function

```
bool FDataflowSelectionState::IsEmpty() const
```

AST · строки 43–47

```
45 Возвращает Nodes.Num() == 0 && Vertices.Num() == 0
```

<a id="sym-134962"></a>

## FDataflowSelectionState::operator ==

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowComponentSelectionState.h, строка 49 · function

```
bool FDataflowSelectionState::operator ==(const FDataflowSelectionState & A) const
```

AST · строки 49–51

```
50 Возвращает A.Nodes == Nodes && A.Vertices == Vertices
```

<a id="sym-134963"></a>

## FDataflowSelectionState::operator !=

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowComponentSelectionState.h, строка 52 · function

```
bool FDataflowSelectionState::operator !=(const FDataflowSelectionState & A) const
```

AST с фрагментами · строки 52–54

```
53 Возвращает !this->operator==(A)
```

<a id="sym-134964"></a>

## FCollectionAttributeKey::GENERATED_USTRUCT_BODY

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowConnectionTypes.h, строка 12 · function

```
FCollectionAttributeKey::GENERATED_USTRUCT_BODY()
```

Границы Ctags · строки 12–14

```
14 Пустое тело функции.
```

<a id="sym-134965"></a>

## FCollectionAttributeKey::FCollectionAttributeKey

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowConnectionTypes.h, строка 15 · function

```
FCollectionAttributeKey::FCollectionAttributeKey(FString InAttribute,FString InGroup)
```

AST · строки 15–16

```
16 Инициализирует — : Attribute(InAttribute), Group(InGroup)
16 Пустое тело функции.
```

<a id="sym-134966"></a>

## FCollectionAttributeKey::GetNamedKey

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowConnectionTypes.h, строка 17 · function

```
TPair<FName,FName> FCollectionAttributeKey::GetNamedKey()
```

AST · строки 17–17

```
17 Возвращает { FName(Attribute), FName(Group) }
```

<a id="sym-134967"></a>

## HDataflowDefault::HDataflowDefault

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowEngineSceneHitProxies.h, строка 19 · prototype

```
DECLARE_HIT_PROXY () HDataflowDefault::HDataflowDefault(AActor * InActor,const UPrimitiveComponent * InPrimitiveComponent)
```

Реализация для этой записи пока не установлена.

<a id="sym-134968"></a>

## HDataflowDefault::GetMouseCursor

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowEngineSceneHitProxies.h, строка 21 · prototype

```
EMouseCursor::Type HDataflowDefault::GetMouseCursor()
```

[Разбор связанной реализации](symbols-0135.md#sym-134894)

<a id="sym-134969"></a>

## HDataflowNode::DECLARE_HIT_PROXY

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowEngineSceneHitProxies.h, строка 29 · prototype

```
HDataflowNode::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-134970"></a>

## HDataflowNode::HDataflowNode

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowEngineSceneHitProxies.h, строка 34 · prototype

```
HDataflowNode::HDataflowNode(AActor * InActor,const UPrimitiveComponent * InPrimitiveComponent,FString InNodeName,int32 InGeometryIndex)
```

[Разбор связанной реализации](symbols-0135.md#sym-134895)

<a id="sym-134971"></a>

## HDataflowNode::GetMouseCursor

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowEngineSceneHitProxies.h, строка 36 · prototype

```
EMouseCursor::Type HDataflowNode::GetMouseCursor()
```

[Разбор связанной реализации](symbols-0135.md#sym-134896)

<a id="sym-134972"></a>

## HDataflowVertex::HDataflowVertex

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowEngineSceneHitProxies.h, строка 46 · prototype

```
DECLARE_HIT_PROXY () HDataflowVertex::HDataflowVertex(AActor * InActor,const UPrimitiveComponent * InPrimitiveComponent,int32 InVertexIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-134973"></a>

## HDataflowVertex::GetMouseCursor

Plugins/Dataflow/Source/DataflowEnginePlugin/Public/Dataflow/DataflowEngineSceneHitProxies.h, строка 48 · prototype

```
EMouseCursor::Type HDataflowVertex::GetMouseCursor()
```

[Разбор связанной реализации](symbols-0135.md#sym-134898)

<a id="sym-134974"></a>

## UE::Dataflow::Conversion::RenderingFacadeToDynamicMesh

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/CollectionRenderingPatternUtility.cpp, строка 18 · function

```
void UE::Dataflow::Conversion::RenderingFacadeToDynamicMesh(const GeometryCollection::Facades::FRenderingFacade & Facade,int32 InMeshIndex,FDynamicMesh3 & DynamicMesh,const bool bBuildRemapping)
```

AST · строки 18–177

```
20 Если (Facade.CanRenderSurface())
22   Объявляет — int32 StartTriangles = 0;
23   Объявляет — int32 StartVertices = 0;
24   Объявляет — int32 StartMaterials = 0;
25   Объявляет — int32 NumTriangles = Facade.NumTriangles();
26   Объявляет — int32 NumVertices = Facade.NumVertices();
27   Объявляет — int32 NumMaterials = Facade.NumMaterials();
29   Если (InMeshIndex != INDEX_NONE)
31     Если (ensure(0 <= InMeshIndex && InMeshIndex < Facade.NumGeometry()))
33       Записывает в StartTriangles значение Facade.GetIndicesStart()[InMeshIndex]
34       Записывает в StartVertices значение Facade.GetVertexStart()[InMeshIndex]
35       Записывает в StartMaterials значение Facade.GetMaterialStart()[InMeshIndex]
36       Записывает в NumTriangles значение Facade.GetIndicesCount()[InMeshIndex]
37       Записывает в NumVertices значение Facade.GetVertexCount()[InMeshIndex]
38       Записывает в NumMaterials значение Facade.GetMaterialCount()[InMeshIndex]
42   Объявляет — TArray<int32> Remapping;
43   Объявляет — const TManagedArray<FIntVector>& Indices = Facade.GetIndices();
44   Объявляет — const TManagedArray<FVector3f>& Positions = Facade.GetVertices();
45   Объявляет — const TManagedArray<FVector3f>& Normals = Facade.GetNormals();
46   Объявляет — const TManagedArray<FLinearColor>& Colors = Facade.GetVertexColor();
47   Объявляет — const TManagedArray<TArray<FVector2f>>& UVs = Facade.GetVertexUV();
48   Объявляет — const TManagedArray<int32>& FacadeMaterialID = Facade.GetMaterialID();
50   Объявляет — const int32 MeshStartVtxID = DynamicMesh.VertexCount();
52   Объявляет — int32 LastVertexIndex = StartVertices + NumVertices;
53   Цикл — for (int32 VertexIndex = StartVertices; VertexIndex < LastVertexIndex; ++VertexIndex)
55     Вызывает DynamicMesh.AppendVertex(FVertexInfo(FVector3d(Positions[VertexIndex]), Normals[VertexIndex], FVector3f(Colors[VertexIndex].R, Colors[VertexIndex].G, Colors[VertexIndex].B)))
57     Вызывает Remapping.Add(VertexIndex)
59   Объявляет — int32 LastTriangleIndex = StartTriangles + NumTriangles;
60   Цикл — for (int32 TriangleIndex = StartTriangles; TriangleIndex < LastTriangleIndex; ++TriangleIndex)
62     Вызывает DynamicMesh.AppendTriangle(FIndex3i( Indices[TriangleIndex].X - StartVertices, Indices[TriangleIndex].Y - StartVertices, Indices[TriangleIndex].Z - StartVertices) )
68   Вызывает DynamicMesh.EnableAttributes()
71   Если (bBuildRemapping && (Remapping.Num() < Facade.NumVertices()))
73     Вызывает UE::Geometry::FNonManifoldMappingSupport::AttachNonManifoldVertexMappingData(Remapping, DynamicMesh)
76   Объявляет — FDynamicMeshNormalOverlay* const NormalOverlay = DynamicMesh.Attributes()->PrimaryNormals();
77   Вызывает NormalOverlay->CreatePerVertex(0.f)
78   Объявляет — auto SetOverlayNormalsFromVertexNormals = [&](int TriangleID) { const FIndex3i Tri = DynamicMesh.GetTriangle(TriangleID); const FIndex3i NormalElementTri = NormalOverlay->GetTriangle(TriangleID); for (int TriVertIndex = 0; TriVertIndex < 3; ++TriVertIndex) { FVector3f Normal(Normals[Remapping[Tri[TriVertIndex]]]); NormalOverlay->SetElement(NormalElementTri[TriVertIndex], Normal); } };
88   Перебор — for (const int TriangleID : DynamicMesh.TriangleIndicesItr())
90     Вызывает SetOverlayNormalsFromVertexNormals(TriangleID)
93   Вызывает DynamicMesh.Attributes()->EnablePrimaryColors()
94   Вызывает DynamicMesh.Attributes()->PrimaryColors()->CreatePerVertex(0.f)
95   Вызывает DynamicMesh.EnableVertexColors(FVector3f::Zero())
96   Объявляет — FDynamicMeshColorOverlay* const ColorOverlay = DynamicMesh.Attributes()->PrimaryColors();
97   Объявляет — auto SetColorsFromWeights = [&](int TriangleID) { const FIndex3i Tri = DynamicMesh.GetTriangle(TriangleID); const FIndex3i ColorElementTri = ColorOverlay->GetTriangle(TriangleID); for (int TriVertIndex = 0; TriVertIndex < 3; ++TriVertIndex) { FVector4f Color(Colors[Remapping[Tri[TriVertIndex]]]); Color.W = 1.0f; ColorOverlay->SetElement(ColorElementTri[TriVertIndex], Color); } };
107   Перебор — for (const int TriangleID : DynamicMesh.TriangleIndicesItr())
109     Вызывает SetColorsFromWeights(TriangleID)
112   Вызывает DynamicMesh.Attributes()->EnableMaterialID()
113   Объявляет — FDynamicMeshMaterialAttribute* const MaterialIDAttrib = DynamicMesh.Attributes()->GetMaterialID();
114   Перебор — for (const int TriangleID : DynamicMesh.TriangleIndicesItr())
116     Вызывает MaterialIDAttrib->SetValue(TriangleID, FacadeMaterialID[TriangleID + StartTriangles] - StartMaterials)
119   Объявляет — const int32 NumUVLayers = Remapping.Num() > 0 ? UVs[Remapping[0]].Num() : 0;
121   Если (NumUVLayers > 0)
123     Цикл — for (int32 VertexIndex = StartVertices; VertexIndex < LastVertexIndex; ++VertexIndex)
125       Объявляет — const TArray<FVector2f>& VertexUVs = UVs[VertexIndex];
126       Вызывает check(NumUVLayers == VertexUVs.Num())
129     Вызывает DynamicMesh.Attributes()->SetNumUVLayers(NumUVLayers)
131     Цикл — for (int32 UVLayerIndex = 0; UVLayerIndex < NumUVLayers; ++UVLayerIndex)
133       Объявляет — FDynamicMeshUVOverlay* const UVLayer = DynamicMesh.Attributes()->GetUVLayer(UVLayerIndex);
134       Вызывает UVLayer->CreatePerVertex(0.f)
136       Перебор — for (const int TriangleID : DynamicMesh.TriangleIndicesItr())
138         Объявляет — const FIndex3i Tri = DynamicMesh.GetTriangle(TriangleID);
139         Объявляет — const FIndex3i UVElementTri = UVLayer->GetTriangle(TriangleID);
141         Цикл — for (int TriVertIndex = 0; TriVertIndex < 3; ++TriVertIndex)
143           Объявляет — const FVector2f UV(UVs[Remapping[Tri[TriVertIndex]]][UVLayerIndex]);
144           Вызывает UVLayer->SetElement(UVElementTri[TriVertIndex], UV)
150   Объявляет — const TManagedArray<TArray<float>>* BoneWeights = Facade.FindBoneWeights();
151   Объявляет — const TManagedArray<TArray<int32>>* BoneIndices = Facade.FindBoneIndices();
152   Если (BoneWeights && BoneIndices)
154     Объявляет — const FName DefaultProfileName("Default");
155     Объявляет — FDynamicMeshVertexSkinWeightsAttribute* Attribute = DynamicMesh.Attributes()->GetSkinWeightsAttribute(DefaultProfileName);
156     Если (Attribute == nullptr)
158       Записывает в Attribute значение new FDynamicMeshVertexSkinWeightsAttribute(&DynamicMesh)
159       Вызывает DynamicMesh.Attributes()->AttachSkinWeightsAttribute(DefaultProfileName, Attribute)
161     Цикл — for (int32 VertexIndex = StartVertices; VertexIndex < LastVertexIndex; ++VertexIndex)
163       Объявляет — const TArray<float>& VtxBoneWeights = (*BoneWeights)[VertexIndex];
164       Объявляет — const TArray<int32>& VtxBoneIndices = (*BoneIndices)[VertexIndex];
166       Объявляет — UE::AnimationCore::FBoneWeights Weights;
167       Объявляет — const int32 NumWeights = FMath::Min(VtxBoneWeights.Num(), VtxBoneIndices.Num());
168       Цикл — for (int32 WeightIndex = 0; WeightIndex < NumWeights; ++WeightIndex)
170         Вызывает Weights.SetBoneWeight(VtxBoneIndices[WeightIndex], VtxBoneWeights[WeightIndex])
172       Объявляет — const int32 VtxID = MeshStartVtxID + (VertexIndex - StartVertices);
173       Вызывает Attribute->SetValue(VtxID, Weights)
```

<a id="sym-134975"></a>

## UE::Dataflow::Conversion::RenderingFacadeToDynamicMesh::__anon2947db290102

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/CollectionRenderingPatternUtility.cpp, строка 79 · function

```
UE::Dataflow::Conversion::RenderingFacadeToDynamicMesh::__anon2947db290102(int TriangleID)
```

Лямбда AST · строки 79–87

```
78 Захват лямбды — [&]
80 Объявляет — const FIndex3i Tri = DynamicMesh.GetTriangle(TriangleID);
81 Объявляет — const FIndex3i NormalElementTri = NormalOverlay->GetTriangle(TriangleID);
82 Цикл — for (int TriVertIndex = 0; TriVertIndex < 3; ++TriVertIndex)
84   Объявляет — FVector3f Normal(Normals[Remapping[Tri[TriVertIndex]]]);
85   Вызывает NormalOverlay->SetElement(NormalElementTri[TriVertIndex], Normal)
```

<a id="sym-134976"></a>

## UE::Dataflow::Conversion::RenderingFacadeToDynamicMesh::__anon2947db290202

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/CollectionRenderingPatternUtility.cpp, строка 98 · function

```
UE::Dataflow::Conversion::RenderingFacadeToDynamicMesh::__anon2947db290202(int TriangleID)
```

Лямбда AST · строки 98–106

```
97 Захват лямбды — [&]
99 Объявляет — const FIndex3i Tri = DynamicMesh.GetTriangle(TriangleID);
100 Объявляет — const FIndex3i ColorElementTri = ColorOverlay->GetTriangle(TriangleID);
101 Цикл — for (int TriVertIndex = 0; TriVertIndex < 3; ++TriVertIndex)
103   Объявляет — FVector4f Color(Colors[Remapping[Tri[TriVertIndex]]]);
103   Записывает в Color.W значение 1.0f
104   Вызывает ColorOverlay->SetElement(ColorElementTri[TriVertIndex], Color)
```

<a id="sym-134977"></a>

## UE::Dataflow::Conversion::DynamicMeshToRenderingFacade

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/CollectionRenderingPatternUtility.cpp, строка 180 · function

```
void UE::Dataflow::Conversion::DynamicMeshToRenderingFacade(const FDynamicMesh3 & DynamicMesh,GeometryCollection::Facades::FRenderingFacade & Facade)
```

AST · строки 180–202

```
182 Если (Facade.CanRenderSurface())
184   Объявляет — const int32 NumTriangles = Facade.NumTriangles();
185   Объявляет — const int32 NumVertices = Facade.NumVertices();
188   Если ((NumTriangles == DynamicMesh.TriangleCount()) && (NumVertices == DynamicMesh.VertexCount()))
190     Объявляет — TManagedArray<FVector3f>& Positions = Facade.ModifyVertices();
191     Объявляет — TManagedArray<FVector3f>& Normals = Facade.ModifyNormals();
192     Объявляет — TManagedArray<FLinearColor>& Colors = Facade.ModifyVertexColor();
194     Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
196       Записывает в Positions[VertexIndex] значение FVector3f(DynamicMesh.GetVertex(VertexIndex))
197       Записывает в Normals[VertexIndex] значение DynamicMesh.GetVertexNormal(VertexIndex)
198       Записывает в Colors[VertexIndex] значение DynamicMesh.GetVertexColor(VertexIndex)
```

<a id="sym-134978"></a>

## FDataflowToolNodeSnapshotCustomization::MakeInstance

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.cpp, строка 32 · function

```
TSharedRef<IPropertyTypeCustomization> FDataflowToolNodeSnapshotCustomization::MakeInstance()
```

AST · строки 32–35

```
34 Возвращает MakeShareable(new FDataflowToolNodeSnapshotCustomization())
```

<a id="sym-134979"></a>

## FDataflowToolNodeSnapshotCustomization::CustomizeHeader

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.cpp, строка 38 · function

```
void FDataflowToolNodeSnapshotCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 38–48

```
43 Операция — HeaderRow .WholeRowContent() [ BuildWidget(PropertyHandle) ]
```

<a id="sym-134980"></a>

## FDataflowToolNodeSnapshotCustomization::BuildWidget

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.cpp, строка 50 · function

```
TSharedRef<SWidget> FDataflowToolNodeSnapshotCustomization::BuildWidget(TSharedRef<IPropertyHandle> SnapshotHandle)
```

AST · строки 50–179

```
53 Возвращает SNew(SHorizontalBox) .ToolTipText_Lambda([SnapshotHandle]() { FString Desc; if (TSharedPtr<IPropertyHandle> DescHandle = SnapshotHandle->GetChildHandle(FDataflowToolNodeSnapshotProperties::Private::DescPropertyName)) { DescHandle->GetValue(Desc); } return FText::FromString(Desc); }) // Lock toggle + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f, 0.f, 6.f, 0.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ContentPadding(2.f) .ToolTipText_Lambda([SnapshotHandle]() { bool bLocked = false; if (TSharedPtr<IPropertyHandle> LockedHandle = SnapshotHandle->GetChildHandle(FDataflowToolNodeSnapshotProperties::Private::LockedPropertyName)) { LockedHandle->GetValue(bLocked); } return bLocked ? LOCTEXT("UnlockAction", "Unlock — may be discarded during cleanup") : LOCTEXT("LockAction", "Lock — preserved during cleanup"); }) .OnClicked_Lambda([SnapshotHandle]() -> FReply { if (TSharedPtr<IPropertyHandle> LockedHandle = SnapshotHandle->GetChildHandle(FDataflowToolNodeSnapshotProperties::Private::LockedPropertyName)) { bool bLocked = false; LockedHandle->GetValue(bLocked); LockedHandle->SetValue(!bLocked); } return FReply::Handled(); }) [ SNew(SImage) .DesiredSizeOverride(FVector2D(16.f, 16.f)) .Image_Lambda([SnapshotHandle]() -> const FSlateBrush* { bool bLocked = false; if (TSharedPtr<IPropertyHandle> LockedHandle = SnapshotHandle->GetChildHandle(FDataflowToolNodeSnapshotProperties::Private::LockedPropertyName)) { LockedHandle->GetValue(bLocked); } return bLocked ? FAppStyle::GetBrush("PropertyWindow.Locked") : FAppStyle::GetBrush("PropertyWindow.Unlocked"); }) ] ] // Editable name + SHorizontalBox::Slot() .FillWidth(0.50f) .VAlign(VAlign_Center) .Padding(0.f, 0.f, 8.f, 0.f) [ SNew(SEditableTextBox) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .Text_Lambda([SnapshotHandle]() -> FText { FString Name; if (TSharedPtr<IPropertyHandle> NameHandle = SnapshotHandle->GetChildHandle(FDataflowToolNodeSnapshotProperties::Private::NamePropertyName)) { NameHandle->GetValue(Name); } return FText::FromString(Name); }) .OnTextCommitted_Lambda([SnapshotHandle](const FText& NewText, ETextCommit::Type) { if (TSharedPtr<IPropertyHandle> NameHandle = SnapshotHandle->GetChildHandle(FDataflowToolNodeSnapshotProperties::Private::NamePropertyName)) { NameHandle->SetValue(NewText.ToString()); } }) ] // ead-only description + SHorizontalBox::Slot() .FillWidth(0.50f) .VAlign(VAlign_Center) .Padding(0.f, 0.f, 8.f, 0.f) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .Text_Lambda([SnapshotHandle]() -> FText { FString Desc; if (TSharedPtr<IPropertyHandle> DescHandle = SnapshotHandle->GetChildHandle(FDataflowToolNodeSnapshotProperties::Private::DescPropertyName)) { DescHandle->GetValue(Desc); } return FText::FromString(Desc); }) ] // Date (read-only) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 4.f, 0.f) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text_Lambda([SnapshotHandle]() -> FText { if (TSharedPtr<IPropertyHandle> DateHandle = SnapshotHandle->GetChildHandle(FDataflowToolNodeSnapshotProperties::Private::DatePropertyName)) { TArray<void*> RawData; DateHandle->AccessRawData(RawData); if (!RawData.IsEmpty() && RawData[0]) { return FText::FromString(static_cast<FDateTime*>(RawData[0])->ToFormattedString(TEXT("%a, %b %e, %Y at %H:%M"))); } } return FText::GetEmpty(); }) ]
```

<a id="sym-134981"></a>

## FDataflowToolNodeSnapshotCustomization::BuildWidget::__anon25d6d8340102

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.cpp, строка 55 · function

```
FDataflowToolNodeSnapshotCustomization::BuildWidget::__anon25d6d8340102()
```

Лямбда AST · строки 55–62

```
54 Захват лямбды — [SnapshotHandle]
56 Объявляет — FString Desc;
57 Если (TSharedPtr<IPropertyHandle> DescHandle = SnapshotHandle->GetChildHandle(FDataflowToolNodeSnapshotProperties::Private::DescPropertyName))
59   Вызывает DescHandle->GetValue(Desc)
61 Возвращает FText::FromString(Desc)
```

<a id="sym-134982"></a>

## FDataflowToolNodeSnapshotCustomization::BuildWidget::__anon25d6d8340202

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.cpp, строка 74 · function

```
FDataflowToolNodeSnapshotCustomization::BuildWidget::__anon25d6d8340202()
```

Лямбда AST · строки 74–83

```
73 Захват лямбды — [SnapshotHandle]
75 Объявляет — bool bLocked = false;
76 Если (TSharedPtr<IPropertyHandle> LockedHandle = SnapshotHandle->GetChildHandle(FDataflowToolNodeSnapshotProperties::Private::LockedPropertyName))
78   Вызывает LockedHandle->GetValue(bLocked)
80 Возвращает bLocked ? LOCTEXT("UnlockAction", "Unlock — may be discarded during cleanup") : LOCTEXT("LockAction", "Lock — preserved during cleanup")
```

<a id="sym-134983"></a>

## FDataflowToolNodeSnapshotCustomization::BuildWidget::__anon25d6d8340302

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.cpp, строка 85 · function

```
FReply FDataflowToolNodeSnapshotCustomization::BuildWidget::__anon25d6d8340302()
```

Лямбда AST · строки 85–93

```
84 Захват лямбды — [SnapshotHandle]
86 Если (TSharedPtr<IPropertyHandle> LockedHandle = SnapshotHandle->GetChildHandle(FDataflowToolNodeSnapshotProperties::Private::LockedPropertyName))
88   Объявляет — bool bLocked = false;
89   Вызывает LockedHandle->GetValue(bLocked)
90   Вызывает LockedHandle->SetValue(!bLocked)
92 Возвращает FReply::Handled()
```

<a id="sym-134984"></a>

## FDataflowToolNodeSnapshotCustomization::BuildWidget::__anon25d6d8340402

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.cpp, строка 98 · function

```
const FSlateBrush * FDataflowToolNodeSnapshotCustomization::BuildWidget::__anon25d6d8340402()
```

Лямбда AST · строки 98–107

```
97 Захват лямбды — [SnapshotHandle]
99 Объявляет — bool bLocked = false;
100 Если (TSharedPtr<IPropertyHandle> LockedHandle = SnapshotHandle->GetChildHandle(FDataflowToolNodeSnapshotProperties::Private::LockedPropertyName))
102   Вызывает LockedHandle->GetValue(bLocked)
104 Возвращает bLocked ? FAppStyle::GetBrush("PropertyWindow.Locked") : FAppStyle::GetBrush("PropertyWindow.Unlocked")
```

<a id="sym-134985"></a>

## FDataflowToolNodeSnapshotCustomization::BuildWidget::__anon25d6d8340502

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.cpp, строка 120 · function

```
FText FDataflowToolNodeSnapshotCustomization::BuildWidget::__anon25d6d8340502()
```

Лямбда AST · строки 120–127

```
119 Захват лямбды — [SnapshotHandle]
121 Объявляет — FString Name;
122 Если (TSharedPtr<IPropertyHandle> NameHandle = SnapshotHandle->GetChildHandle(FDataflowToolNodeSnapshotProperties::Private::NamePropertyName))
124   Вызывает NameHandle->GetValue(Name)
126 Возвращает FText::FromString(Name)
```

<a id="sym-134986"></a>

## FDataflowToolNodeSnapshotCustomization::BuildWidget::__anon25d6d8340602

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.cpp, строка 129 · function

```
FDataflowToolNodeSnapshotCustomization::BuildWidget::__anon25d6d8340602(const FText& NewText, ETextCommit::Type)
```

Лямбда AST · строки 129–134

```
128 Захват лямбды — [SnapshotHandle]
130 Если (TSharedPtr<IPropertyHandle> NameHandle = SnapshotHandle->GetChildHandle(FDataflowToolNodeSnapshotProperties::Private::NamePropertyName))
132   Вызывает NameHandle->SetValue(NewText.ToString())
```

<a id="sym-134987"></a>

## FDataflowToolNodeSnapshotCustomization::BuildWidget::__anon25d6d8340702

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.cpp, строка 146 · function

```
FText FDataflowToolNodeSnapshotCustomization::BuildWidget::__anon25d6d8340702()
```

Лямбда AST · строки 146–153

```
145 Захват лямбды — [SnapshotHandle]
147 Объявляет — FString Desc;
148 Если (TSharedPtr<IPropertyHandle> DescHandle = SnapshotHandle->GetChildHandle(FDataflowToolNodeSnapshotProperties::Private::DescPropertyName))
150   Вызывает DescHandle->GetValue(Desc)
152 Возвращает FText::FromString(Desc)
```

<a id="sym-134988"></a>

## FDataflowToolNodeSnapshotCustomization::BuildWidget::__anon25d6d8340802

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.cpp, строка 166 · function

```
FText FDataflowToolNodeSnapshotCustomization::BuildWidget::__anon25d6d8340802()
```

Лямбда AST · строки 166–177

```
165 Захват лямбды — [SnapshotHandle]
167 Если (TSharedPtr<IPropertyHandle> DateHandle = SnapshotHandle->GetChildHandle(FDataflowToolNodeSnapshotProperties::Private::DatePropertyName))
169   Объявляет — TArray<void*> RawData;
170   Вызывает DateHandle->AccessRawData(RawData)
171   Если (!RawData.IsEmpty() && RawData[0])
173     Возвращает FText::FromString(static_cast<FDateTime*>(RawData[0])->ToFormattedString(TEXT("%a, %b %e, %Y at %H:%M")))
176 Возвращает FText::GetEmpty()
```

<a id="sym-134989"></a>

## FDataflowToolNodeSnapshotSetCustomization::MakeInstance

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.cpp, строка 184 · function

```
TSharedRef<IPropertyTypeCustomization> FDataflowToolNodeSnapshotSetCustomization::MakeInstance()
```

AST · строки 184–187

```
186 Возвращает MakeShareable(new FDataflowToolNodeSnapshotSetCustomization())
```

<a id="sym-134990"></a>

## FDataflowToolNodeSnapshotSetCustomization::CustomizeHeader

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.cpp, строка 189 · function

```
void FDataflowToolNodeSnapshotSetCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 189–230

```
195 Записывает в SnapshotSetHandle значение PropertyHandle
196 Записывает в ArrayHandle значение PropertyHandle->GetChildHandle(FName("Snapshots"))
197 Записывает в ActiveIndexHandle значение PropertyHandle->GetChildHandle(FName("ActiveSnapshot"))
199 Если (ArrayHandle.IsValid())
202   Вызывает ArrayHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([this]() { RefreshView(); }))
207   Вызывает ArrayHandle->AsArray()->SetOnNumElementsChanged( FSimpleDelegate::CreateLambda([this]() { RefreshView(); }))
214 Вызывает RefreshListItems()
216 Операция — HeaderRow .NameContent() [ SNew(STextBlock) .Text(PropertyHandle->GetPropertyDisplayName()) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] .ValueContent() [ SNew(STextBlock) .Text(this, &FDataflowToolNodeSnapshotSetCustomization::GetHeaderText) .Font(IDetailLayoutBuilder::GetDetailFont()) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ]
```

<a id="sym-134991"></a>

## FDataflowToolNodeSnapshotSetCustomization::CustomizeHeader::__anon25d6d8340902

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.cpp, строка 203 · function

```
FDataflowToolNodeSnapshotSetCustomization::CustomizeHeader::__anon25d6d8340902()
```

Лямбда AST · строки 203–205

```
202 Захват лямбды — [this]
204 Вызывает RefreshView()
```

<a id="sym-134992"></a>

## FDataflowToolNodeSnapshotSetCustomization::CustomizeHeader::__anon25d6d8340a02

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.cpp, строка 209 · function

```
FDataflowToolNodeSnapshotSetCustomization::CustomizeHeader::__anon25d6d8340a02()
```

Лямбда AST · строки 209–211

```
208 Захват лямбды — [this]
210 Вызывает RefreshView()
```

<a id="sym-134993"></a>

## FDataflowToolNodeSnapshotSetCustomization::CustomizeChildren

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.cpp, строка 232 · function

```
void FDataflowToolNodeSnapshotSetCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 232–261

```
237 Если (ArrayHandle.IsValid())
239   Операция — ChildBuilder.AddCustomRow(FText::GetEmpty()) .WholeRowContent() [ SNew(SBox) .MaxDesiredHeight(300.f) [ SAssignNew(ListView, SListView<FSnapshotItemPtr>) .ListItemsSource(&ListItems) .SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &FDataflowToolNodeSnapshotSetCustomization::OnGenerateRow) .OnSelectionChanged(this, &FDataflowToolNodeSnapshotSetCustomization::OnSelectionChanged) .OnContextMenuOpening(this, &FDataflowToolNodeSnapshotSetCustomization::OnContextMenuOpening) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column("Snapshot") .DefaultLabel(LOCTEXT("SnapshotHeader", "Snapshot")) .FillWidth(1.f) ) ] ]
```

<a id="sym-134994"></a>

## FDataflowToolNodeSnapshotSetCustomization::GetSnapshotIndex

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.cpp, строка 263 · function

```
int32 FDataflowToolNodeSnapshotSetCustomization::GetSnapshotIndex(const FSnapshotItemPtr & Item) const
```

AST · строки 263–271

```
265 Объявляет — const int32 SelectedItemIndex = ListItems.Find(Item);
266 Если (SelectedItemIndex != INDEX_NONE)
268   Возвращает (ListItems.Num() - 1 - SelectedItemIndex)
270 Возвращает INDEX_NONE
```

<a id="sym-134995"></a>

## FDataflowToolNodeSnapshotSetCustomization::IsActiveSnapshot

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.cpp, строка 273 · function

```
bool FDataflowToolNodeSnapshotSetCustomization::IsActiveSnapshot(const FSnapshotItemPtr & Item) const
```

AST · строки 273–283

```
275 Объявляет — const int32 SnapshotIndex = GetSnapshotIndex(Item);
277 Объявляет — int32 ActiveSnapshotIndex = INDEX_NONE;
278 Если (ActiveIndexHandle)
280   Вызывает ActiveIndexHandle->GetValue(ActiveSnapshotIndex)
282 Возвращает (ActiveSnapshotIndex == SnapshotIndex)
```

<a id="sym-134996"></a>

## FDataflowToolNodeSnapshotSetCustomization::OnContextMenuOpening

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.cpp, строка 285 · function

```
TSharedPtr<SWidget> FDataflowToolNodeSnapshotSetCustomization::OnContextMenuOpening()
```

AST · строки 285–351

```
287 Объявляет — TArray<FSnapshotItemPtr> SelectedItems = ListView->GetSelectedItems();
288 Если (SelectedItems.Num() == 0)
290   Возвращает nullptr
293 Объявляет — FSnapshotItemPtr Item = SelectedItems[0];
294 Объявляет — const bool bIsActiveSnapshot = IsActiveSnapshot(Item);
296 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
298 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ActivateSnapshot", "Activate snapshot"), LOCTEXT("ActivateSnapshotTooltip", "Make this snaphot the active one"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, Item]() { const int32 SnapshotIndex = GetSnapshotIndex(Item); if (SnapshotIndex != INDEX_NONE) { void* StructData = nullptr; if (SnapshotSetHandle->GetValueData(StructData)) { if (FDataflowToolNodeSnapshotSet* SnapshotSet = reinterpret_cast<FDataflowToolNodeSnapshotSet*>(StructData)) { SnapshotSet->SetActiveSnapshot(SnapshotIndex, /*bNotify*/true); RefreshView(); } } } }), FCanExecuteAction::CreateLambda([bIsActiveSnapshot]() { return !bIsActiveSnapshot; })) )
325 Вызывает MenuBuilder.AddMenuSeparator()
327 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DeleteSnapshot", "Delete snapshot"), LOCTEXT("DeleteSnapshotTooltip", "Delete this snapshot"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, Item]() { const int32 SnapshotIndex = GetSnapshotIndex(Item); if (SnapshotIndex != INDEX_NONE) { void* StructData = nullptr; if (SnapshotSetHandle->GetValueData(StructData)) { if (FDataflowToolNodeSnapshotSet* SnapshotSet = reinterpret_cast<FDataflowToolNodeSnapshotSet*>(StructData)) { SnapshotSet->RemoveSnapshot(SnapshotIndex, /*bNotify*/true); RefreshView(); } } } })) )
350 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-134997"></a>

## FDataflowToolNodeSnapshotSetCustomization::OnContextMenuOpening::__anon25d6d8340b02

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.cpp, строка 304 · function

```
FDataflowToolNodeSnapshotSetCustomization::OnContextMenuOpening::__anon25d6d8340b02()
```

Лямбда AST · строки 304–318

```
303 Захват лямбды — [this, Item]
305 Объявляет — const int32 SnapshotIndex = GetSnapshotIndex(Item);
306 Если (SnapshotIndex != INDEX_NONE)
308   Объявляет — void* StructData = nullptr;
309   Если (SnapshotSetHandle->GetValueData(StructData))
311     Если (FDataflowToolNodeSnapshotSet* SnapshotSet = reinterpret_cast<FDataflowToolNodeSnapshotSet*>(StructData))
313       Вызывает SnapshotSet->SetActiveSnapshot(SnapshotIndex, /*bNotify*/true)
314       Вызывает RefreshView()
```

<a id="sym-134998"></a>

## FDataflowToolNodeSnapshotSetCustomization::OnContextMenuOpening::__anon25d6d8340c02

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.cpp, строка 320 · function

```
FDataflowToolNodeSnapshotSetCustomization::OnContextMenuOpening::__anon25d6d8340c02()
```

Лямбда AST · строки 320–322

```
319 Захват лямбды — [bIsActiveSnapshot]
321 Возвращает !bIsActiveSnapshot
```

<a id="sym-134999"></a>

## FDataflowToolNodeSnapshotSetCustomization::OnContextMenuOpening::__anon25d6d8340d02

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.cpp, строка 333 · function

```
FDataflowToolNodeSnapshotSetCustomization::OnContextMenuOpening::__anon25d6d8340d02()
```

Лямбда AST · строки 333–347

```
332 Захват лямбды — [this, Item]
334 Объявляет — const int32 SnapshotIndex = GetSnapshotIndex(Item);
335 Если (SnapshotIndex != INDEX_NONE)
337   Объявляет — void* StructData = nullptr;
338   Если (SnapshotSetHandle->GetValueData(StructData))
340     Если (FDataflowToolNodeSnapshotSet* SnapshotSet = reinterpret_cast<FDataflowToolNodeSnapshotSet*>(StructData))
342       Вызывает SnapshotSet->RemoveSnapshot(SnapshotIndex, /*bNotify*/true)
343       Вызывает RefreshView()
```

<a id="sym-135000"></a>

## FDataflowToolNodeSnapshotSetCustomization::RefreshView

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.cpp, строка 353 · function

```
void FDataflowToolNodeSnapshotSetCustomization::RefreshView()
```

AST · строки 353–360

```
355 Вызывает RefreshListItems()
356 Если (ListView.IsValid())
358   Вызывает ListView->RequestListRefresh()
```

