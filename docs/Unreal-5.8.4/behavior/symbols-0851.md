# Записи 850001–851000

[По модулям](README.md) · [Предыдущий том](symbols-0850.md) · [Следующий том](symbols-0852.md)

<a id="sym-850001"></a>

## FAvaTransitionEditorViewModel::OnIdentifierChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.cpp, строка 284 · function

```
void FAvaTransitionEditorViewModel::OnIdentifierChanged(const UStateTree & InStateTree)
```

AST · строки 284–290

```
286 Если (&InStateTree == GetTransitionTree())
288   Вызывает UpdateTree()
```

<a id="sym-850002"></a>

## FAvaTransitionEditorViewModel::OnSchemaChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.cpp, строка 292 · function

```
void FAvaTransitionEditorViewModel::OnSchemaChanged(const UStateTree & InStateTree)
```

AST · строки 292–298

```
294 Если (&InStateTree == GetTransitionTree())
296   Вызывает UpdateTree()
```

<a id="sym-850003"></a>

## FAvaTransitionEditorViewModel::OnCompileFailed

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.cpp, строка 300 · function

```
void FAvaTransitionEditorViewModel::OnCompileFailed()
```

AST · строки 300–309

```
302 Если (TSharedPtr<FAvaTransitionEditor> Editor = GetEditor())
304   Если (TSharedPtr<FTabManager> TabManager = Editor->GetTabManager())
306     Вызывает TabManager->TryInvokeTab(FAvaTransitionCompilerResultsTabFactory::TabId)
```

<a id="sym-850004"></a>

## FAvaTransitionEditorViewModel::OnMessageTokenClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.cpp, строка 311 · function

```
void FAvaTransitionEditorViewModel::OnMessageTokenClicked(const TSharedRef<IMessageToken> & InMessageToken)
```

AST · строки 311–327

```
313 Если (InMessageToken->GetType() != EMessageToken::Object)
315   Завершает вызов без значения
318 Объявляет — TSharedRef<FAvaTransitionViewModelSharedData> ViewModelSharedData = GetSharedData();
320 Если (UStateTreeState* State = Cast<UStateTreeState>(StaticCastSharedRef<FUObjectToken>(InMessageToken)->GetObject().Get()))
322   Если (TSharedPtr<FAvaTransitionViewModel> FoundViewModel = ViewModelSharedData->GetRegistryCollection()->FindViewModel(State))
324     Вызывает ViewModelSharedData->GetSelection()->SetSelectedItems({ FoundViewModel })
```

<a id="sym-850005"></a>

## FAvaTransitionEditorViewModel::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.h, строка 31 · prototype

```
FAvaTransitionEditorViewModel::UE_AVA_INHERITS(FAvaTransitionEditorViewModel,FAvaTransitionViewModel,IAvaTransitionObjectExtension)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-850006"></a>

## FAvaTransitionEditorViewModel::GetOnPostRefresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.h, строка 34 · function

```
FOnPostRefresh::RegistrationType & FAvaTransitionEditorViewModel::GetOnPostRefresh() const
```

Границы Ctags · строки 34–37

```
36 Возвращает OnPostRefreshDelegate
```

<a id="sym-850007"></a>

## FAvaTransitionEditorViewModel::FAvaTransitionEditorViewModel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.h, строка 39 · prototype

```
FAvaTransitionEditorViewModel::FAvaTransitionEditorViewModel(UAvaTransitionTree * InTransitionTree,const TSharedPtr<FAvaTransitionEditor> & InEditor)
```

[Разбор связанной реализации](symbols-0850.md#sym-849978)

<a id="sym-850008"></a>

## FAvaTransitionEditorViewModel::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.h, строка 43 · prototype

```
void FAvaTransitionEditorViewModel::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0850.md#sym-849980)

<a id="sym-850009"></a>

## FAvaTransitionEditorViewModel::GetCommandList

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.h, строка 45 · function

```
TSharedRef<FUICommandList> FAvaTransitionEditorViewModel::GetCommandList() const
```

AST · строки 45–48

```
47 Возвращает CommandList
```

<a id="sym-850010"></a>

## FAvaTransitionEditorViewModel::GetCompiler

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.h, строка 50 · prototype

```
const FAvaTransitionCompiler & FAvaTransitionEditorViewModel::GetCompiler() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849981)

<a id="sym-850011"></a>

## FAvaTransitionEditorViewModel::CanCompile

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.h, строка 52 · prototype

```
bool FAvaTransitionEditorViewModel::CanCompile() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849982)

<a id="sym-850012"></a>

## FAvaTransitionEditorViewModel::Compile

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.h, строка 54 · prototype

```
void FAvaTransitionEditorViewModel::Compile()
```

[Разбор связанной реализации](symbols-0850.md#sym-849983)

<a id="sym-850013"></a>

## FAvaTransitionEditorViewModel::GetTransitionTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.h, строка 56 · prototype

```
UAvaTransitionTree * FAvaTransitionEditorViewModel::GetTransitionTree() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849984)

<a id="sym-850014"></a>

## FAvaTransitionEditorViewModel::GetEditorData

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.h, строка 58 · prototype

```
UAvaTransitionTreeEditorData * FAvaTransitionEditorViewModel::GetEditorData() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849985)

<a id="sym-850015"></a>

## FAvaTransitionEditorViewModel::UpdateEditorData

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.h, строка 60 · prototype

```
bool FAvaTransitionEditorViewModel::UpdateEditorData(bool bInCreateIfNotFound=false)
```

[Разбор связанной реализации](symbols-0850.md#sym-849986)

<a id="sym-850016"></a>

## FAvaTransitionEditorViewModel::UpdateTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.h, строка 62 · prototype

```
void FAvaTransitionEditorViewModel::UpdateTree()
```

[Разбор связанной реализации](symbols-0850.md#sym-849987)

<a id="sym-850017"></a>

## FAvaTransitionEditorViewModel::RefreshTreeView

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.h, строка 64 · prototype

```
void FAvaTransitionEditorViewModel::RefreshTreeView()
```

[Разбор связанной реализации](symbols-0850.md#sym-849993)

<a id="sym-850018"></a>

## FAvaTransitionEditorViewModel::GetEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.h, строка 66 · prototype

```
TSharedPtr<FAvaTransitionEditor> FAvaTransitionEditorViewModel::GetEditor() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849988)

<a id="sym-850019"></a>

## FAvaTransitionEditorViewModel::GetSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.h, строка 68 · prototype

```
TSharedRef<FAvaTransitionSelection> FAvaTransitionEditorViewModel::GetSelection() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849989)

<a id="sym-850020"></a>

## FAvaTransitionEditorViewModel::GetToolbar

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.h, строка 70 · function

```
TSharedRef<FAvaTransitionToolbar> FAvaTransitionEditorViewModel::GetToolbar() const
```

AST · строки 70–73

```
72 Возвращает Toolbar
```

<a id="sym-850021"></a>

## FAvaTransitionEditorViewModel::GetContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.h, строка 75 · function

```
TSharedRef<FAvaTransitionTreeContextMenu> FAvaTransitionEditorViewModel::GetContextMenu() const
```

AST · строки 75–78

```
77 Возвращает ContextMenu
```

<a id="sym-850022"></a>

## FAvaTransitionEditorViewModel::GetTreeWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.h, строка 80 · prototype

```
TSharedRef<SWidget> FAvaTransitionEditorViewModel::GetTreeWidget()
```

[Разбор связанной реализации](symbols-0850.md#sym-849990)

<a id="sym-850023"></a>

## FAvaTransitionEditorViewModel::OnInitialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.h, строка 83 · prototype

```
void FAvaTransitionEditorViewModel::OnInitialize()
```

[Разбор связанной реализации](symbols-0850.md#sym-849991)

Комментарий исходника

```
~ Begin FAvaTransitionViewModel
```

<a id="sym-850024"></a>

## FAvaTransitionEditorViewModel::PostRefresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.h, строка 84 · prototype

```
void FAvaTransitionEditorViewModel::PostRefresh()
```

[Разбор связанной реализации](symbols-0850.md#sym-849992)

<a id="sym-850025"></a>

## FAvaTransitionEditorViewModel::GatherChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.h, строка 85 · prototype

```
void FAvaTransitionEditorViewModel::GatherChildren(FAvaTransitionViewModelChildren & OutChildren)
```

[Разбор связанной реализации](symbols-0850.md#sym-849994)

<a id="sym-850026"></a>

## FAvaTransitionEditorViewModel::PostRedo

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.h, строка 89 · prototype

```
void FAvaTransitionEditorViewModel::PostRedo(bool bInSuccess)
```

[Разбор связанной реализации](symbols-0850.md#sym-849995)

Комментарий исходника

```
~ Begin FEditorUndoClient
```

<a id="sym-850027"></a>

## FAvaTransitionEditorViewModel::PostUndo

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.h, строка 90 · prototype

```
void FAvaTransitionEditorViewModel::PostUndo(bool bInSuccess)
```

[Разбор связанной реализации](symbols-0850.md#sym-849996)

<a id="sym-850028"></a>

## FAvaTransitionEditorViewModel::GetObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.h, строка 94 · prototype

```
UObject * FAvaTransitionEditorViewModel::GetObject() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849997)

Комментарий исходника

```
~ Begin IAvaTransitionObjectExtension
```

<a id="sym-850029"></a>

## FAvaTransitionEditorViewModel::OnPropertiesChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.h, строка 95 · function

```
void FAvaTransitionEditorViewModel::OnPropertiesChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-850030"></a>

## FAvaTransitionEditorViewModel::BindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.h, строка 99 · prototype

```
void FAvaTransitionEditorViewModel::BindDelegates()
```

[Разбор связанной реализации](symbols-0850.md#sym-849998)

<a id="sym-850031"></a>

## FAvaTransitionEditorViewModel::UnbindDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.h, строка 101 · prototype

```
void FAvaTransitionEditorViewModel::UnbindDelegates()
```

[Разбор связанной реализации](symbols-0850.md#sym-849999)

<a id="sym-850032"></a>

## FAvaTransitionEditorViewModel::OnPostCompile

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.h, строка 103 · prototype

```
void FAvaTransitionEditorViewModel::OnPostCompile(const UStateTree & InStateTree)
```

[Разбор связанной реализации](symbols-0850.md#sym-850000)

<a id="sym-850033"></a>

## FAvaTransitionEditorViewModel::OnIdentifierChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.h, строка 105 · prototype

```
void FAvaTransitionEditorViewModel::OnIdentifierChanged(const UStateTree & InStateTree)
```

[Разбор связанной реализации](symbols-0851.md#sym-850001)

<a id="sym-850034"></a>

## FAvaTransitionEditorViewModel::OnSchemaChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.h, строка 107 · prototype

```
void FAvaTransitionEditorViewModel::OnSchemaChanged(const UStateTree & InStateTree)
```

[Разбор связанной реализации](symbols-0851.md#sym-850002)

<a id="sym-850035"></a>

## FAvaTransitionEditorViewModel::OnCompileFailed

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.h, строка 109 · prototype

```
void FAvaTransitionEditorViewModel::OnCompileFailed()
```

[Разбор связанной реализации](symbols-0851.md#sym-850003)

<a id="sym-850036"></a>

## FAvaTransitionEditorViewModel::OnMessageTokenClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionEditorViewModel.h, строка 111 · prototype

```
void FAvaTransitionEditorViewModel::OnMessageTokenClicked(const TSharedRef<IMessageToken> & InMessageToken)
```

[Разбор связанной реализации](symbols-0851.md#sym-850004)

<a id="sym-850037"></a>

## FAvaTransitionNodeViewModel::FAvaTransitionNodeViewModel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionNodeViewModel.cpp, строка 13 · function

```
FAvaTransitionNodeViewModel::FAvaTransitionNodeViewModel(const FStateTreeEditorNode & InEditorNode)
```

AST · строки 13–16

```
14 Инициализирует — : NodeId(InEditorNode.ID)
15 Пустое тело функции.
```

<a id="sym-850038"></a>

## FAvaTransitionNodeViewModel::GetState

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionNodeViewModel.cpp, строка 18 · function

```
UStateTreeState * FAvaTransitionNodeViewModel::GetState() const
```

AST · строки 18–25

```
20 Если (TSharedPtr<FAvaTransitionStateViewModel> StateViewModel = UE::AvaTransitionEditor::FindAncestorOfType<FAvaTransitionStateViewModel>(*this))
22   Возвращает StateViewModel->GetState()
24 Возвращает nullptr
```

<a id="sym-850039"></a>

## FAvaTransitionNodeViewModel::GetStateColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionNodeViewModel.cpp, строка 27 · function

```
FSlateColor FAvaTransitionNodeViewModel::GetStateColor() const
```

AST · строки 27–34

```
29 Если (TSharedPtr<FAvaTransitionStateViewModel> StateViewModel = UE::AvaTransitionEditor::FindAncestorOfType<FAvaTransitionStateViewModel>(*this))
31   Возвращает StateViewModel->GetStateColor()
33 Возвращает FAvaTransitionStateViewModel::GetDefaultStateColor()
```

<a id="sym-850040"></a>

## FAvaTransitionNodeViewModel::GetEditorData

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionNodeViewModel.cpp, строка 36 · function

```
UAvaTransitionTreeEditorData * FAvaTransitionNodeViewModel::GetEditorData() const
```

AST · строки 36–43

```
38 Если (TSharedPtr<FAvaTransitionEditorViewModel> EditorViewModel = GetSharedData()->GetEditorViewModel())
40   Возвращает EditorViewModel->GetEditorData()
42 Возвращает nullptr
```

<a id="sym-850041"></a>

## FAvaTransitionNodeViewModel::GetEditorNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionNodeViewModel.cpp, строка 45 · function

```
FStateTreeEditorNode * FAvaTransitionNodeViewModel::GetEditorNode() const
```

AST · строки 45–56

```
47 Если (UStateTreeState* State = GetState())
49   Объявляет — TArrayView<FStateTreeEditorNode> Nodes = GetNodes(*State);
50   Возвращает Nodes.FindByPredicate([this](const FStateTreeEditorNode& InNode) { return NodeId == InNode.ID; })
55 Возвращает nullptr
```

<a id="sym-850042"></a>

## FAvaTransitionNodeViewModel::GetEditorNode::__anon8fd1eca70102

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionNodeViewModel.cpp, строка 51 · function

```
FAvaTransitionNodeViewModel::GetEditorNode::__anon8fd1eca70102(const FStateTreeEditorNode& InNode)
```

Лямбда AST · строки 51–53

```
50 Захват лямбды — [this]
52 Возвращает NodeId == InNode.ID
```

<a id="sym-850043"></a>

## FAvaTransitionNodeViewModel::GetNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionNodeViewModel.cpp, строка 58 · function

```
const FInstancedStruct * FAvaTransitionNodeViewModel::GetNode() const
```

AST · строки 58–65

```
60 Если (const FStateTreeEditorNode* EditorNode = GetEditorNode())
62   Возвращает &EditorNode->Node
64 Возвращает nullptr
```

<a id="sym-850044"></a>

## FAvaTransitionNodeViewModel::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionNodeViewModel.cpp, строка 67 · function

```
bool FAvaTransitionNodeViewModel::IsValid() const
```

AST · строки 67–75

```
69 Если (NodeId.IsValid())
71   Объявляет — const FInstancedStruct* Node = GetNode();
72   Возвращает Node && Node->IsValid()
74 Возвращает false
```

<a id="sym-850045"></a>

## FAvaTransitionNodeViewModel::GetGuid

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionNodeViewModel.cpp, строка 77 · function

```
const FGuid & FAvaTransitionNodeViewModel::GetGuid() const
```

Границы Ctags · строки 77–80

```
79 Возвращает NodeId
```

<a id="sym-850046"></a>

## FAvaTransitionNodeViewModel::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionNodeViewModel.h, строка 20 · prototype

```
FAvaTransitionNodeViewModel::UE_AVA_INHERITS(FAvaTransitionNodeViewModel,FAvaTransitionViewModel,IAvaTransitionGuidExtension)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-850047"></a>

## FAvaTransitionNodeViewModel::GetState

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionNodeViewModel.h, строка 24 · prototype

```
UStateTreeState * FAvaTransitionNodeViewModel::GetState() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850038)

<a id="sym-850048"></a>

## FAvaTransitionNodeViewModel::GetStateColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionNodeViewModel.h, строка 26 · prototype

```
FSlateColor FAvaTransitionNodeViewModel::GetStateColor() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850039)

<a id="sym-850049"></a>

## FAvaTransitionNodeViewModel::GetEditorData

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionNodeViewModel.h, строка 28 · prototype

```
UAvaTransitionTreeEditorData * FAvaTransitionNodeViewModel::GetEditorData() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850040)

<a id="sym-850050"></a>

## FAvaTransitionNodeViewModel::GetEditorNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionNodeViewModel.h, строка 30 · prototype

```
FStateTreeEditorNode * FAvaTransitionNodeViewModel::GetEditorNode() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850041)

<a id="sym-850051"></a>

## FAvaTransitionNodeViewModel::GetNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionNodeViewModel.h, строка 32 · prototype

```
const FInstancedStruct * FAvaTransitionNodeViewModel::GetNode() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850043)

<a id="sym-850052"></a>

## FAvaTransitionNodeViewModel::GetTypedNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionNodeViewModel.h, строка 35 · function

```
const T * FAvaTransitionNodeViewModel::GetTypedNode() const
```

AST · строки 35–42

```
37 Если (const FInstancedStruct* Node = GetNode())
39   Возвращает Node->GetPtr<T>()
41 Возвращает nullptr
```

<a id="sym-850053"></a>

## FAvaTransitionNodeViewModel::GetNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionNodeViewModel.h, строка 45 · prototype

```
TArrayView<FStateTreeEditorNode> FAvaTransitionNodeViewModel::GetNodes(UStateTreeState & InState) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-850054"></a>

## FAvaTransitionNodeViewModel::GetNodeId

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionNodeViewModel.h, строка 47 · function

```
const FGuid & FAvaTransitionNodeViewModel::GetNodeId() const
```

Границы Ctags · строки 47–50

```
49 Возвращает NodeId
```

<a id="sym-850055"></a>

## FAvaTransitionNodeViewModel::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionNodeViewModel.h, строка 53 · prototype

```
bool FAvaTransitionNodeViewModel::IsValid() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850044)

Комментарий исходника

```
~ Begin FAvaTransitionViewModel
```

<a id="sym-850056"></a>

## FAvaTransitionNodeViewModel::GetGuid

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionNodeViewModel.h, строка 57 · prototype

```
const FGuid & FAvaTransitionNodeViewModel::GetGuid() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850045)

Комментарий исходника

```
~ Begin IAvaTransitionGuidExtension
```

<a id="sym-850057"></a>

## FAvaTransitionViewModel::FAvaTransitionViewModel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModel.cpp, строка 9 · function

```
FAvaTransitionViewModel::FAvaTransitionViewModel()
```

AST · строки 9–12

```
10 Инициализирует — : Children(/*Parent*/*this)
11 Пустое тело функции.
```

<a id="sym-850058"></a>

## FAvaTransitionViewModel::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModel.cpp, строка 14 · function

```
void FAvaTransitionViewModel::Initialize(const TSharedPtr<FAvaTransitionViewModel> & InParent)
```

AST · строки 14–40

```
17 Вызывает checkfSlow(!SharedData.IsValid(), TEXT("FAvaTransitionViewModel::Initialize called twice for the same instance"))
19 Записывает в ParentWeak значение InParent
22 Если (InParent.IsValid())
24   Записывает в SharedData значение InParent->GetSharedData()
25   Вызывает ensureMsgf(SharedData.IsValid(), TEXT("Parent View Model found, but does not have a valid shared data instance."))
29 Если (!SharedData.IsValid())
31   Записывает в SharedData значение MakeShared<FAvaTransitionViewModelSharedData>()
34 Вызывает OnInitialize()
37 Вызывает SharedData->GetRegistryCollection()->RegisterViewModel(SharedThis(this))
39 Вызывает Refresh()
```

<a id="sym-850059"></a>

## FAvaTransitionViewModel::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModel.cpp, строка 42 · function

```
void FAvaTransitionViewModel::Refresh()
```

AST · строки 42–67

```
44 Объявляет — TArray<TSharedRef<FAvaTransitionViewModel>> ViewModels = { SharedThis(this) };
47 Цикл с условием — while (!ViewModels.IsEmpty())
49   Объявляет — TSharedRef<FAvaTransitionViewModel> ViewModel = ViewModels.Pop();
51   Вызывает ViewModel->Children.Reset()
52   Вызывает ViewModel->GatherChildren(ViewModel->Children)
54   Вызывает ViewModels.Append(ViewModel->GetChildren())
57 Вызывает SharedData->Refresh()
59 Вызывает PostRefresh()
61 Вызывает UE::AvaTransitionEditor::ForEachChild(*this, [](const TSharedRef<FAvaTransitionViewModel>& InViewModel, EAvaTransitionIterationResult&) { InViewModel->PostRefresh(); } , /*bInRecursive*/true)
```

<a id="sym-850060"></a>

## FAvaTransitionViewModel::Refresh::__anon19bc15e10102

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModel.cpp, строка 63 · function

```
FAvaTransitionViewModel::Refresh::__anon19bc15e10102(const TSharedRef<FAvaTransitionViewModel>& InViewModel, EAvaTransitionIterationResult&)
```

Лямбда AST · строки 63–65

```
62 Захват лямбды — []
64 Вызывает InViewModel->PostRefresh()
```

<a id="sym-850061"></a>

## FAvaTransitionViewModel::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModel.h, строка 16 · prototype

```
FAvaTransitionViewModel::UE_AVA_INHERITS(FAvaTransitionViewModel,IAvaTypeCastable)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-850062"></a>

## FAvaTransitionViewModel::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModel.h, строка 20 · prototype

```
void FAvaTransitionViewModel::Initialize(const TSharedPtr<FAvaTransitionViewModel> & InParent)
```

[Разбор связанной реализации](symbols-0851.md#sym-850058)

<a id="sym-850063"></a>

## FAvaTransitionViewModel::OnInitialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModel.h, строка 22 · function

```
void FAvaTransitionViewModel::OnInitialize()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-850064"></a>

## FAvaTransitionViewModel::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModel.h, строка 27 · function

```
bool FAvaTransitionViewModel::IsValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–30

```
29 Возвращает true
```

<a id="sym-850065"></a>

## FAvaTransitionViewModel::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModel.h, строка 33 · prototype

```
void FAvaTransitionViewModel::Refresh()
```

[Разбор связанной реализации](symbols-0851.md#sym-850059)

Комментарий исходника

```
Resets and gathers all the children for this View Model and all its descendants iteratively
```

<a id="sym-850066"></a>

## FAvaTransitionViewModel::PostRefresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModel.h, строка 36 · function

```
void FAvaTransitionViewModel::PostRefresh()
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-850067"></a>

## FAvaTransitionViewModel::GetSharedData

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModel.h, строка 40 · function

```
TSharedRef<FAvaTransitionViewModelSharedData> FAvaTransitionViewModel::GetSharedData() const
```

Возвращает результат SharedData.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает SharedData.ToSharedRef()
```

<a id="sym-850068"></a>

## FAvaTransitionViewModel::GetParent

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModel.h, строка 45 · function

```
TSharedPtr<FAvaTransitionViewModel> FAvaTransitionViewModel::GetParent() const
```

Возвращает результат ParentWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает ParentWeak.Pin()
```

<a id="sym-850069"></a>

## FAvaTransitionViewModel::GetChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModel.h, строка 50 · function

```
TConstArrayView<TSharedRef<FAvaTransitionViewModel>> FAvaTransitionViewModel::GetChildren() const
```

Возвращает результат Children.GetViewModels без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает Children.GetViewModels()
```

<a id="sym-850070"></a>

## FAvaTransitionViewModel::GatherChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModel.h, строка 56 · function

```
void FAvaTransitionViewModel::GatherChildren(FAvaTransitionViewModelChildren & OutChildren)
```

AST · строки 56–58

```
57 Пустое тело функции.
```

<a id="sym-850071"></a>

## FAvaTransitionViewModelChildren::FAvaTransitionViewModelChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModelChildren.cpp, строка 6 · function

```
FAvaTransitionViewModelChildren::FAvaTransitionViewModelChildren(FAvaTransitionViewModel & InParent)
```

AST · строки 6–9

```
7 Инициализирует — : Parent(InParent)
8 Пустое тело функции.
```

<a id="sym-850072"></a>

## FAvaTransitionViewModelChildren::Reserve

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModelChildren.cpp, строка 11 · function

```
void FAvaTransitionViewModelChildren::Reserve(int32 InExpectedCount)
```

Передаёт управление ViewModels.Reserve с аргументами InExpectedCount. Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает ViewModels.Reserve(InExpectedCount)
```

<a id="sym-850073"></a>

## FAvaTransitionViewModelChildren::Reset

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModelChildren.cpp, строка 16 · function

```
void FAvaTransitionViewModelChildren::Reset()
```

Передаёт управление ViewModels.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает ViewModels.Reset()
```

<a id="sym-850074"></a>

## FAvaTransitionViewModelChildren::AddImpl

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModelChildren.cpp, строка 21 · function

```
bool FAvaTransitionViewModelChildren::AddImpl(const TSharedRef<FAvaTransitionViewModel> & InViewModel)
```

AST · строки 21–32

```
23 Вызывает InViewModel->Initialize(Parent.AsShared())
25 Если (InViewModel->IsValid())
27   Вызывает ViewModels.Add(InViewModel)
28   Возвращает true
31 Возвращает false
```

<a id="sym-850075"></a>

## FAvaTransitionViewModelChildren::FAvaTransitionViewModelChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModelChildren.h, строка 19 · prototype

```
FAvaTransitionViewModelChildren::FAvaTransitionViewModelChildren(FAvaTransitionViewModel & InParent)
```

[Разбор связанной реализации](symbols-0851.md#sym-850071)

<a id="sym-850076"></a>

## FAvaTransitionViewModelChildren::GetViewModels

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModelChildren.h, строка 21 · function

```
TConstArrayView<TSharedRef<FAvaTransitionViewModel>> FAvaTransitionViewModelChildren::GetViewModels() const
```

AST · строки 21–24

```
23 Возвращает ViewModels
```

<a id="sym-850077"></a>

## FAvaTransitionViewModelChildren::Reserve

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModelChildren.h, строка 26 · prototype

```
void FAvaTransitionViewModelChildren::Reserve(int32 InExpectedCount)
```

[Разбор связанной реализации](symbols-0851.md#sym-850072)

<a id="sym-850078"></a>

## FAvaTransitionViewModelChildren::Reset

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModelChildren.h, строка 28 · prototype

```
void FAvaTransitionViewModelChildren::Reset()
```

[Разбор связанной реализации](symbols-0851.md#sym-850073)

<a id="sym-850079"></a>

## FAvaTransitionViewModelChildren::Add

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModelChildren.h, строка 31 · function

```
TSharedPtr<T> FAvaTransitionViewModelChildren::Add(InArgTypes &&...InArgs)
```

AST · строки 31–39

```
33 Объявляет — TSharedRef<T> ViewModel = ::MakeShared<T>(Forward<InArgTypes>(InArgs)...);
34 Если (this->AddImpl(ViewModel))
36   Возвращает ViewModel
38 Возвращает nullptr
```

<a id="sym-850080"></a>

## FAvaTransitionViewModelChildren::AddImpl

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModelChildren.h, строка 42 · prototype

```
bool FAvaTransitionViewModelChildren::AddImpl(const TSharedRef<FAvaTransitionViewModel> & InViewModel)
```

[Разбор связанной реализации](symbols-0851.md#sym-850074)

<a id="sym-850081"></a>

## FAvaTransitionViewModelSharedData::FAvaTransitionViewModelSharedData

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModelSharedData.cpp, строка 8 · function

```
FAvaTransitionViewModelSharedData::FAvaTransitionViewModelSharedData()
```

AST · строки 8–15

```
9 Инициализирует — : RegistryCollection(MakeShared<FAvaTransitionViewModelRegistryCollection>()) , Selection(MakeShared<FAvaTransitionSelection>()) #if UE_AVA_WITH_TRANSITION_DEBUG , Debugger(MakeShared<FAvaTransitionDebugger>())
14 Пустое тело функции.
```

<a id="sym-850082"></a>

## FAvaTransitionViewModelSharedData::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModelSharedData.cpp, строка 17 · function

```
void FAvaTransitionViewModelSharedData::Initialize(const TSharedRef<FAvaTransitionEditorViewModel> & InEditorViewModel)
```

AST · строки 17–24

```
19 Записывает в EditorViewModelWeak значение InEditorViewModel
21 Ветка препроцессора — #if UE_AVA_WITH_TRANSITION_DEBUG
22   Вызывает Debugger->Initialize(InEditorViewModel)
```

<a id="sym-850083"></a>

## FAvaTransitionViewModelSharedData::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModelSharedData.cpp, строка 26 · function

```
void FAvaTransitionViewModelSharedData::Refresh()
```

Передаёт управление RegistryCollection->Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает RegistryCollection->Refresh()
```

<a id="sym-850084"></a>

## FAvaTransitionViewModelSharedData::FAvaTransitionViewModelSharedData

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModelSharedData.h, строка 25 · prototype

```
FAvaTransitionViewModelSharedData::FAvaTransitionViewModelSharedData()
```

[Разбор связанной реализации](symbols-0851.md#sym-850081)

<a id="sym-850085"></a>

## FAvaTransitionViewModelSharedData::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModelSharedData.h, строка 27 · prototype

```
void FAvaTransitionViewModelSharedData::Initialize(const TSharedRef<FAvaTransitionEditorViewModel> & InEditorViewModel)
```

[Разбор связанной реализации](symbols-0851.md#sym-850082)

<a id="sym-850086"></a>

## FAvaTransitionViewModelSharedData::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModelSharedData.h, строка 29 · prototype

```
void FAvaTransitionViewModelSharedData::Refresh()
```

[Разбор связанной реализации](symbols-0851.md#sym-850083)

<a id="sym-850087"></a>

## FAvaTransitionViewModelSharedData::GetEditorViewModel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModelSharedData.h, строка 31 · function

```
TSharedPtr<FAvaTransitionEditorViewModel> FAvaTransitionViewModelSharedData::GetEditorViewModel() const
```

Возвращает результат EditorViewModelWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает EditorViewModelWeak.Pin()
```

<a id="sym-850088"></a>

## FAvaTransitionViewModelSharedData::GetRegistryCollection

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModelSharedData.h, строка 36 · function

```
TSharedRef<FAvaTransitionViewModelRegistryCollection> FAvaTransitionViewModelSharedData::GetRegistryCollection() const
```

AST · строки 36–39

```
38 Возвращает RegistryCollection
```

<a id="sym-850089"></a>

## FAvaTransitionViewModelSharedData::GetSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModelSharedData.h, строка 41 · function

```
TSharedRef<FAvaTransitionSelection> FAvaTransitionViewModelSharedData::GetSelection() const
```

AST · строки 41–44

```
43 Возвращает Selection
```

<a id="sym-850090"></a>

## FAvaTransitionViewModelSharedData::GetDebugger

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModelSharedData.h, строка 47 · function

```
TSharedRef<FAvaTransitionDebugger> FAvaTransitionViewModelSharedData::GetDebugger() const
```

AST · строки 47–50

```
49 Возвращает Debugger
```

<a id="sym-850091"></a>

## FAvaTransitionViewModelSharedData::GetEditorMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModelSharedData.h, строка 53 · function

```
EAvaTransitionEditorMode FAvaTransitionViewModelSharedData::GetEditorMode() const
```

AST · строки 53–56

```
55 Возвращает EditorMode
```

<a id="sym-850092"></a>

## FAvaTransitionViewModelSharedData::SetEditorMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModelSharedData.h, строка 58 · function

```
void FAvaTransitionViewModelSharedData::SetEditorMode(EAvaTransitionEditorMode InEditorMode)
```

Выполняет присваивание EditorMode из InEditorMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–61

```
60 Записывает в EditorMode значение InEditorMode
```

<a id="sym-850093"></a>

## FAvaTransitionViewModelSharedData::IsReadOnly

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModelSharedData.h, строка 63 · function

```
bool FAvaTransitionViewModelSharedData::IsReadOnly() const
```

AST · строки 63–66

```
65 Возвращает bReadOnly
```

<a id="sym-850094"></a>

## FAvaTransitionViewModelSharedData::SetReadOnly

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModelSharedData.h, строка 68 · function

```
void FAvaTransitionViewModelSharedData::SetReadOnly(bool bInReadOnly)
```

Выполняет присваивание bReadOnly из bInReadOnly. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 68–71

```
70 Записывает в bReadOnly значение bInReadOnly
```

<a id="sym-850095"></a>

## UE::AvaTransitionEditor::IsDescendantOf

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModelUtils.cpp, строка 9 · function

```
bool UE::AvaTransitionEditor::IsDescendantOf(const TSharedRef<FAvaTransitionViewModel> & InViewModel,const TSharedRef<FAvaTransitionViewModel> & InParentViewModel)
```

AST · строки 9–22

```
11 Объявляет — TArray<TSharedRef<FAvaTransitionViewModel>> ViewModels = { InParentViewModel };
12 Цикл с условием — while (!ViewModels.IsEmpty())
14   Объявляет — TSharedRef<FAvaTransitionViewModel> CurrentViewModel = ViewModels.Pop(EAllowShrinking::No);
15   Если (CurrentViewModel == InViewModel)
17     Возвращает true
19   Вызывает ViewModels.Append(CurrentViewModel->GetChildren())
21 Возвращает false
```

<a id="sym-850096"></a>

## UE::AvaTransitionEditor::ForEachViewModel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModelUtils.cpp, строка 24 · function

```
EAvaTransitionIterationResult UE::AvaTransitionEditor::ForEachViewModel(TConstArrayView<TSharedRef<FAvaTransitionViewModel>> InViewModels,TFunctionRef<void (const TSharedRef<FAvaTransitionViewModel> &,EAvaTransitionIterationResult &)> InCallable,bool bInRecursive)
```

AST · строки 24–45

```
26 Объявляет — EAvaTransitionIterationResult IterationResult = EAvaTransitionIterationResult::Continue;
27 Перебор — for (const TSharedRef<FAvaTransitionViewModel>& ViewModel : InViewModels)
29   Вызывает InCallable(ViewModel, IterationResult)
30   Если (IterationResult == EAvaTransitionIterationResult::Break)
32     Выходит из ближайшего цикла или switch — break;
35   Если (bInRecursive)
37     Записывает в IterationResult значение ForEachViewModel(ViewModel->GetChildren(), InCallable, bInRecursive)
38     Если (IterationResult == EAvaTransitionIterationResult::Break)
40       Выходит из ближайшего цикла или switch — break;
44 Возвращает IterationResult
```

<a id="sym-850097"></a>

## UE::AvaTransitionEditor::ForEachChild

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModelUtils.cpp, строка 47 · function

```
EAvaTransitionIterationResult UE::AvaTransitionEditor::ForEachChild(const FAvaTransitionViewModel & InViewModel,TFunctionRef<void (const TSharedRef<FAvaTransitionViewModel> &,EAvaTransitionIterationResult &)> InCallable,bool bInRecursive)
```

AST · строки 47–50

```
49 Возвращает UE::AvaTransitionEditor::ForEachViewModel(InViewModel.GetChildren(), InCallable, bInRecursive)
```

<a id="sym-850098"></a>

## UE::AvaTransitionEditor::RemoveNestedViewModels

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModelUtils.cpp, строка 52 · function

```
void UE::AvaTransitionEditor::RemoveNestedViewModels(TArray<TSharedRef<FAvaTransitionViewModel>> & InViewModels)
```

AST · строки 52–72

```
54 Объявляет — const TSet<TSharedRef<FAvaTransitionViewModel>> UniqueViewModels(InViewModels);
56 Цикл — for (TArray<TSharedRef<FAvaTransitionViewModel>>::TIterator ViewModelIterator(InViewModels); ViewModelIterator; ++ViewModelIterator)
58   Объявляет — const TSharedRef<FAvaTransitionViewModel>& ViewModel = *ViewModelIterator;
61   Объявляет — TSharedPtr<FAvaTransitionViewModel> ParentViewModel = ViewModel->GetParent();
62   Цикл с условием — while (ParentViewModel.IsValid())
64     Если (UniqueViewModels.Contains(ParentViewModel.ToSharedRef()))
66       Вызывает ViewModelIterator.RemoveCurrent()
67       Выходит из ближайшего цикла или switch — break;
69     Записывает в ParentViewModel значение ParentViewModel->GetParent()
```

<a id="sym-850099"></a>

## UE::AvaTransitionEditor::IsDescendantOf

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModelUtils.h, строка 15 · prototype

```
bool UE::AvaTransitionEditor::IsDescendantOf(const TSharedRef<FAvaTransitionViewModel> & InViewModel,const TSharedRef<FAvaTransitionViewModel> & InParentViewModel)
```

[Разбор связанной реализации](symbols-0851.md#sym-850095)

<a id="sym-850100"></a>

## UE::AvaTransitionEditor::ForEachViewModel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModelUtils.h, строка 24 · prototype

```
EAvaTransitionIterationResult UE::AvaTransitionEditor::ForEachViewModel(TConstArrayView<TSharedRef<FAvaTransitionViewModel>> InViewModels,TFunctionRef<void (const TSharedRef<FAvaTransitionViewModel> &,EAvaTransitionIterationResult &)> InCallable,bool bInRecursive=false)
```

[Разбор связанной реализации](symbols-0851.md#sym-850096)

Комментарий исходника

```
Iterates each view model with option to recurse through all descendants and/or break iteration
@param InViewModels the view models to iterate
@param InCallable the function to call for every view model
@param bInRecursive true to recurse all the descendants of each view model
@return the result of the for each flow (e.g. to query whether it was stopped)
```

<a id="sym-850101"></a>

## UE::AvaTransitionEditor::ForEachViewModelOfType

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModelUtils.h, строка 34 · function

```
EAvaTransitionIterationResult UE::AvaTransitionEditor::ForEachViewModelOfType(TConstArrayView<TSharedRef<FAvaTransitionViewModel>> InViewModels,TFunctionRef<void (const TAvaTransitionCastedViewModel<T> &,EAvaTransitionIterationResult &)> InCallable,bool bInRecursive)
```

AST · строки 34–59

```
36 Объявляет — EAvaTransitionIterationResult IterationResult = EAvaTransitionIterationResult::Continue;
37 Перебор — for (const TSharedRef<FAvaTransitionViewModel>& ViewModel : InViewModels)
39   Если (TSharedPtr<T> CastedInstance = UE::AvaCore::CastSharedPtr<T>(ViewModel))
41     Вызывает InCallable({ViewModel, CastedInstance.ToSharedRef()}, IterationResult)
43     Если (IterationResult == EAvaTransitionIterationResult::Break)
45       Выходит из ближайшего цикла или switch — break;
48   Если (bInRecursive)
50     Записывает в IterationResult значение ForEachViewModelOfType<T>(ViewModel->GetChildren(), InCallable, bInRecursive)
52     Если (IterationResult == EAvaTransitionIterationResult::Break)
54       Выходит из ближайшего цикла или switch — break;
58 Возвращает IterationResult
```

<a id="sym-850102"></a>

## UE::AvaTransitionEditor::ForEachChild

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModelUtils.h, строка 68 · prototype

```
EAvaTransitionIterationResult UE::AvaTransitionEditor::ForEachChild(const FAvaTransitionViewModel & InViewModel,TFunctionRef<void (const TSharedRef<FAvaTransitionViewModel> &,EAvaTransitionIterationResult &)> InCallable,bool bInRecursive=false)
```

[Разбор связанной реализации](symbols-0851.md#sym-850097)

Комментарий исходника

```
Iterates each child with options to recurse through all descendants and/or break iteration
@param InViewModel the view model whose children will be iterated
@param InCallable the function to call for every child
@param bInRecursive true to recurse all the descendants, false to only iterate through the immediate children
@return the result of the for each flow (e.g. to query whether it was stopped)
```

<a id="sym-850103"></a>

## UE::AvaTransitionEditor::ForEachChildOfType

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModelUtils.h, строка 78 · function

```
EAvaTransitionIterationResult UE::AvaTransitionEditor::ForEachChildOfType(const FAvaTransitionViewModel & InViewModel,TFunctionRef<void (const TAvaTransitionCastedViewModel<T> &,EAvaTransitionIterationResult &)> InCallable,bool bInRecursive=false)
```

AST · строки 78–81

```
80 Возвращает UE::AvaTransitionEditor::ForEachViewModelOfType<T>(InViewModel.GetChildren(), InCallable, bInRecursive)
```

<a id="sym-850104"></a>

## UE::AvaTransitionEditor::GetViewModelsOfType

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModelUtils.h, строка 90 · function

```
TArray<TSharedRef<T>> UE::AvaTransitionEditor::GetViewModelsOfType(TConstArrayView<TSharedRef<FAvaTransitionViewModel>> InViewModels,bool bInRecursive=false)
```

AST · строки 90–103

```
92 Объявляет — TArray<TSharedRef<T>> CastedViewModels;
93 Вызывает CastedViewModels.Reserve(InViewModels.Num())
95 Вызывает ForEachViewModelOfType<T>(InViewModels, [&CastedViewModels](const TAvaTransitionCastedViewModel<T>& InCastedViewModel, EAvaTransitionIterationResult&) { CastedViewModels.Add(InCastedViewModel.Casted); } , bInRecursive)
102 Возвращает CastedViewModels
```

<a id="sym-850105"></a>

## UE::AvaTransitionEditor::GetViewModelsOfType::__anon7d835cd70102

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModelUtils.h, строка 97 · function

```
UE::AvaTransitionEditor::GetViewModelsOfType::__anon7d835cd70102(const TAvaTransitionCastedViewModel<T>& InCastedViewModel, EAvaTransitionIterationResult&)
```

Лямбда AST · строки 97–99

```
96 Захват лямбды — [&CastedViewModels]
98 Вызывает CastedViewModels.Add(InCastedViewModel.Casted)
```

<a id="sym-850106"></a>

## UE::AvaTransitionEditor::GetChildrenOfType

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModelUtils.h, строка 112 · function

```
TArray<TSharedRef<T>> UE::AvaTransitionEditor::GetChildrenOfType(const FAvaTransitionViewModel & InViewModel,bool bInRecursive=false)
```

AST · строки 112–115

```
114 Возвращает UE::AvaTransitionEditor::GetViewModelsOfType<T>(InViewModel.GetChildren(), bInRecursive)
```

<a id="sym-850107"></a>

## UE::AvaTransitionEditor::FindAncestorOfType

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModelUtils.h, строка 124 · function

```
TSharedPtr<T> UE::AvaTransitionEditor::FindAncestorOfType(const FAvaTransitionViewModel & InViewModel,bool bIncludeSelf=false)
```

AST · строки 124–141

```
126 Объявляет — TSharedPtr<FAvaTransitionViewModel> Ancestor = InViewModel.GetParent();
127 Если (bIncludeSelf)
129   Записывает в Ancestor значение ConstCastSharedRef<FAvaTransitionViewModel>(InViewModel.AsShared())
132 Цикл с условием — while (Ancestor.IsValid())
134   Если (TSharedPtr<T> CastedAncestor = UE::AvaCore::CastSharedPtr<T>(Ancestor))
136     Возвращает CastedAncestor
138   Записывает в Ancestor значение Ancestor->GetParent()
140 Возвращает nullptr
```

<a id="sym-850108"></a>

## UE::AvaTransitionEditor::RemoveNestedViewModels

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/AvaTransitionViewModelUtils.h, строка 144 · prototype

```
void UE::AvaTransitionEditor::RemoveNestedViewModels(TArray<TSharedRef<FAvaTransitionViewModel>> & InViewModels)
```

[Разбор связанной реализации](symbols-0851.md#sym-850098)

Комментарий исходника

```
Removes any view model whose ancestor is in the provided array
```

<a id="sym-850109"></a>

## UE::AvaTransitionEditor::Private::GetOperandText

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Condition/AvaTransitionConditionContainerViewModel.cpp, строка 17 · function

```
FText UE::AvaTransitionEditor::Private::GetOperandText(int32 InConditionIndex,const FStateTreeEditorNode & InEditorNode)
```

AST · строки 17–35

```
20 Если (InConditionIndex > 0)
22   Выбор ветви — switch (InEditorNode.ExpressionOperand)
24     Ветка EStateTreeExpressionOperand::Copy
25       Выходит из ближайшего цикла или switch — break;
27     Ветка EStateTreeExpressionOperand::And
28       Возвращает INVTEXT("<op color=\"Colors.AccentPink\">AND</> ")
30     Ветка EStateTreeExpressionOperand::Or
31       Возвращает INVTEXT("<op color=\"Colors.AccentBlue\">OR</> ")
34 Возвращает FText::GetEmpty()
```

<a id="sym-850110"></a>

## UE::AvaTransitionEditor::Private::GetParenthesisText

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Condition/AvaTransitionConditionContainerViewModel.cpp, строка 37 · function

```
FText UE::AvaTransitionEditor::Private::GetParenthesisText(int8 InDeltaIndent)
```

AST · строки 37–54

```
39 Если (int8 IndentAmount = FMath::Abs(InDeltaIndent))
41   Объявляет — TArray<FText> Parenthesis;
42   Вызывает Parenthesis.Reserve(IndentAmount)
44   Объявляет — FText ParenthesisType = InDeltaIndent > 0 ? INVTEXT("( ") : INVTEXT(" )");
46   Цикл — for (int8 IndentCount = 0; IndentCount < IndentAmount; ++IndentCount)
48     Вызывает Parenthesis.Add(ParenthesisType)
51   Возвращает FText::Join(FText::GetEmpty(), Parenthesis)
53 Возвращает FText::GetEmpty()
```

<a id="sym-850111"></a>

## FAvaTransitionConditionContainerViewModel::FAvaTransitionConditionContainerViewModel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Condition/AvaTransitionConditionContainerViewModel.cpp, строка 57 · function

```
FAvaTransitionConditionContainerViewModel::FAvaTransitionConditionContainerViewModel(UStateTreeState * InState)
```

AST · строки 57–60

```
58 Инициализирует — : FAvaTransitionContainerViewModel(InState)
59 Пустое тело функции.
```

<a id="sym-850112"></a>

## FAvaTransitionConditionContainerViewModel::OnConditionsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Condition/AvaTransitionConditionContainerViewModel.cpp, строка 62 · function

```
void FAvaTransitionConditionContainerViewModel::OnConditionsChanged()
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает Refresh()
```

<a id="sym-850113"></a>

## FAvaTransitionConditionContainerViewModel::GetVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Condition/AvaTransitionConditionContainerViewModel.cpp, строка 67 · function

```
EVisibility FAvaTransitionConditionContainerViewModel::GetVisibility() const
```

AST · строки 67–74

```
69 Если (GetChildren().IsEmpty())
71   Возвращает EVisibility::Collapsed
73 Возвращает EVisibility::Visible
```

<a id="sym-850114"></a>

## FAvaTransitionConditionContainerViewModel::UpdateStateDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Condition/AvaTransitionConditionContainerViewModel.cpp, строка 76 · function

```
FText FAvaTransitionConditionContainerViewModel::UpdateStateDescription() const
```

AST · строки 76–128

```
78 Объявляет — TArray<TSharedRef<FAvaTransitionConditionViewModel>> ConditionViewModels = UE::AvaTransitionEditor::GetChildrenOfType<FAvaTransitionConditionViewModel>(*this);
79 Если (ConditionViewModels.IsEmpty())
81   Возвращает FText::GetEmpty()
84 Объявляет — const UAvaTransitionTreeEditorData* EditorData = GetEditorData();
85 Если (!EditorData)
87   Возвращает FText::GetEmpty()
90 Объявляет — TArray<FText> ConditionDescriptions;
91 Цикл — for (int32 ConditionIndex = 0; ConditionIndex < ConditionViewModels.Num(); ++ConditionIndex)
93   Объявляет — const TSharedRef<FAvaTransitionConditionViewModel>& ConditionViewModel = ConditionViewModels[ConditionIndex];
94   Объявляет — const FStateTreeEditorNode* EditorNode = ConditionViewModel->GetEditorNode();
95   Если (!EditorNode)
97     Переходит к следующей итерации — continue;
100   Объявляет — int8 DeltaIndent = -EditorNode->ExpressionIndent;
101   Если (ConditionViewModels.IsValidIndex(ConditionIndex + 1))
103     Если (const FStateTreeEditorNode* NextEditorNode = ConditionViewModels[ConditionIndex + 1]->GetEditorNode())
105       Обновляет DeltaIndent операцией += с NextEditorNode->ExpressionIndent
109   Объявляет — using namespace UE::AvaTransitionEditor;
111   Объявляет — FTextFormat TextFormat = DeltaIndent > 0 ? LOCTEXT("ConditionFormatOpening", "{Operand}{Parenthesis}{Description}") : LOCTEXT("ConditionFormatClosing", "{Operand}{Description}{Parenthesis}");
117   Объявляет — constexpr EStateTreeNodeFormatting Formatting = EStateTreeNodeFormatting::Text;
119   Объявляет — FFormatNamedArguments TextArguments;
120   Вызывает TextArguments.Add(TEXT("Operand"), Private::GetOperandText(ConditionIndex, *EditorNode))
121   Вызывает TextArguments.Add(TEXT("Description"), EditorData->GetNodeDescription(*EditorNode, Formatting))
122   Вызывает TextArguments.Add(TEXT("Parenthesis"), Private::GetParenthesisText(DeltaIndent))
124   Вызывает ConditionDescriptions.Add(FText::Format(TextFormat, TextArguments))
127 Возвращает FText::Format(LOCTEXT("ConditionFormat", "If {0}"), FText::Join(INVTEXT(" "), ConditionDescriptions))
```

<a id="sym-850115"></a>

## FAvaTransitionConditionContainerViewModel::GatherChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Condition/AvaTransitionConditionContainerViewModel.cpp, строка 130 · function

```
void FAvaTransitionConditionContainerViewModel::GatherChildren(FAvaTransitionViewModelChildren & OutChildren)
```

AST · строки 130–143

```
132 Объявляет — UStateTreeState* State = GetState();
133 Если (!State)
135   Завершает вызов без значения
138 Вызывает OutChildren.Reserve(State->EnterConditions.Num())
139 Перебор — for (const FStateTreeEditorNode& Condition : State->EnterConditions)
141   Вызывает OutChildren.Add<FAvaTransitionConditionViewModel>(Condition)
```

<a id="sym-850116"></a>

## FAvaTransitionConditionContainerViewModel::CreateWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Condition/AvaTransitionConditionContainerViewModel.cpp, строка 145 · function

```
TSharedRef<SWidget> FAvaTransitionConditionContainerViewModel::CreateWidget()
```

AST · строки 145–156

```
147 Возвращает SNew(SBox) .Padding(FMargin(0.f, 0.f, 4.f, 0.f)) .Visibility(this, &FAvaTransitionConditionContainerViewModel::GetVisibility) [ SNew(SImage) .ColorAndOpacity(FLinearColor(1, 1, 1, 0.5f)) .Image(FAvaTransitionEditorStyle::Get().GetBrush("StateTreeEditor.StateConditions")) .ToolTipText(LOCTEXT("StateHasEnterConditions", "State selection is guarded with enter conditions.")) ]
```

<a id="sym-850117"></a>

## FAvaTransitionConditionContainerViewModel::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Condition/AvaTransitionConditionContainerViewModel.h, строка 15 · prototype

```
FAvaTransitionConditionContainerViewModel::UE_AVA_INHERITS(FAvaTransitionConditionContainerViewModel,FAvaTransitionContainerViewModel,IAvaTransitionWidgetExtension)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-850118"></a>

## FAvaTransitionConditionContainerViewModel::OnConditionsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Condition/AvaTransitionConditionContainerViewModel.h, строка 19 · prototype

```
void FAvaTransitionConditionContainerViewModel::OnConditionsChanged()
```

[Разбор связанной реализации](symbols-0851.md#sym-850112)

<a id="sym-850119"></a>

## FAvaTransitionConditionContainerViewModel::GetVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Condition/AvaTransitionConditionContainerViewModel.h, строка 21 · prototype

```
EVisibility FAvaTransitionConditionContainerViewModel::GetVisibility() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850113)

<a id="sym-850120"></a>

## FAvaTransitionConditionContainerViewModel::UpdateStateDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Condition/AvaTransitionConditionContainerViewModel.h, строка 23 · prototype

```
FText FAvaTransitionConditionContainerViewModel::UpdateStateDescription() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850114)

<a id="sym-850121"></a>

## FAvaTransitionConditionContainerViewModel::GatherChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Condition/AvaTransitionConditionContainerViewModel.h, строка 26 · prototype

```
void FAvaTransitionConditionContainerViewModel::GatherChildren(FAvaTransitionViewModelChildren & OutChildren)
```

[Разбор связанной реализации](symbols-0851.md#sym-850115)

Комментарий исходника

```
~ Begin FAvaTransitionViewModel
```

<a id="sym-850122"></a>

## FAvaTransitionConditionContainerViewModel::CreateWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Condition/AvaTransitionConditionContainerViewModel.h, строка 30 · prototype

```
TSharedRef<SWidget> FAvaTransitionConditionContainerViewModel::CreateWidget()
```

[Разбор связанной реализации](symbols-0851.md#sym-850116)

Комментарий исходника

```
~ Begin IAvaTransitionWidgetExtension
```

<a id="sym-850123"></a>

## FAvaTransitionConditionViewModel::FAvaTransitionConditionViewModel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Condition/AvaTransitionConditionViewModel.cpp, строка 6 · function

```
FAvaTransitionConditionViewModel::FAvaTransitionConditionViewModel(const FStateTreeEditorNode & InEditorNode)
```

AST · строки 6–9

```
7 Инициализирует — : FAvaTransitionNodeViewModel(InEditorNode)
8 Пустое тело функции.
```

<a id="sym-850124"></a>

## FAvaTransitionConditionViewModel::GetNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Condition/AvaTransitionConditionViewModel.cpp, строка 11 · function

```
TArrayView<FStateTreeEditorNode> FAvaTransitionConditionViewModel::GetNodes(UStateTreeState & InState) const
```

AST · строки 11–14

```
13 Возвращает InState.EnterConditions
```

<a id="sym-850125"></a>

## FAvaTransitionConditionViewModel::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Condition/AvaTransitionConditionViewModel.h, строка 15 · prototype

```
FAvaTransitionConditionViewModel::UE_AVA_INHERITS(FAvaTransitionConditionViewModel,FAvaTransitionNodeViewModel)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-850126"></a>

## FAvaTransitionConditionViewModel::GetNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Condition/AvaTransitionConditionViewModel.h, строка 20 · prototype

```
TArrayView<FStateTreeEditorNode> FAvaTransitionConditionViewModel::GetNodes(UStateTreeState & InState) const
```

[Разбор связанной реализации](symbols-0851.md#sym-850124)

Комментарий исходника

```
~ Begin FAvaTransitionNodeViewModel
```

<a id="sym-850127"></a>

## TAvaTransitionViewModelRegistryKey::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Registry/AvaTransitionGuidViewModelRegistry.cpp, строка 7 · function

```
bool TAvaTransitionViewModelRegistryKey::IsValid(const FGuid & InKey)
```

Возвращает результат InKey.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает InKey.IsValid()
```

<a id="sym-850128"></a>

## TAvaTransitionViewModelRegistryKey::TryGetKey

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Registry/AvaTransitionGuidViewModelRegistry.cpp, строка 12 · function

```
bool TAvaTransitionViewModelRegistryKey::TryGetKey(const TSharedRef<FAvaTransitionViewModel> & InViewModel,FGuid & OutKey)
```

AST · строки 12–20

```
14 Если (IAvaTransitionGuidExtension* GuidExtension = InViewModel->CastTo<IAvaTransitionGuidExtension>())
16   Записывает в OutKey значение GuidExtension->GetGuid()
17   Возвращает true
19 Возвращает false
```

<a id="sym-850129"></a>

## TAvaTransitionViewModelRegistryKey::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Registry/AvaTransitionGuidViewModelRegistry.h, строка 13 · prototype

```
bool TAvaTransitionViewModelRegistryKey::IsValid(const FGuid & InKey)
```

[Разбор связанной реализации](symbols-0851.md#sym-850127)

<a id="sym-850130"></a>

## TAvaTransitionViewModelRegistryKey::TryGetKey

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Registry/AvaTransitionGuidViewModelRegistry.h, строка 15 · prototype

```
bool TAvaTransitionViewModelRegistryKey::TryGetKey(const TSharedRef<FAvaTransitionViewModel> & InViewModel,FGuid & OutKey)
```

[Разбор связанной реализации](symbols-0851.md#sym-850128)

<a id="sym-850131"></a>

## TAvaTransitionKeyableViewModelRegistry::FindViewModel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Registry/AvaTransitionKeyableViewModelRegistry.h, строка 16 · prototype

```
TSharedPtr<FAvaTransitionViewModel> TAvaTransitionKeyableViewModelRegistry::FindViewModel(const InKeyType & InKey) const
```

[Разбор связанной реализации](symbols-0851.md#sym-850134)

<a id="sym-850132"></a>

## TAvaTransitionKeyableViewModelRegistry::RegisterViewModel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Registry/AvaTransitionKeyableViewModelRegistry.h, строка 19 · prototype

```
void TAvaTransitionKeyableViewModelRegistry::RegisterViewModel(const TSharedRef<FAvaTransitionViewModel> & InViewModel)
```

[Разбор связанной реализации](symbols-0851.md#sym-850135)

Комментарий исходника

```
~ Begin IAvaTransitionViewModelRegistry
```

<a id="sym-850133"></a>

## TAvaTransitionKeyableViewModelRegistry::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Registry/AvaTransitionKeyableViewModelRegistry.h, строка 20 · prototype

```
void TAvaTransitionKeyableViewModelRegistry::Refresh()
```

[Разбор связанной реализации](symbols-0851.md#sym-850136)

<a id="sym-850134"></a>

## TAvaTransitionKeyableViewModelRegistry::FindViewModel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Registry/AvaTransitionKeyableViewModelRegistry.h, строка 28 · function

```
TSharedPtr<FAvaTransitionViewModel> TAvaTransitionKeyableViewModelRegistry::FindViewModel(const InKeyType & InKey) const
```

AST · строки 28–39

```
30 Если (!FRegistryKey::IsValid(InKey))
32   Возвращает nullptr
34 Если (const TWeakPtr<FAvaTransitionViewModel>* FoundViewModel = ViewModels.Find(InKey))
36   Возвращает FoundViewModel->Pin()
38 Возвращает nullptr
```

<a id="sym-850135"></a>

## TAvaTransitionKeyableViewModelRegistry::RegisterViewModel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Registry/AvaTransitionKeyableViewModelRegistry.h, строка 42 · function

```
void TAvaTransitionKeyableViewModelRegistry::RegisterViewModel(const TSharedRef<FAvaTransitionViewModel> & InViewModel)
```

AST · строки 42–49

```
44 Объявляет — InKeyType Key;
45 Если (FRegistryKey::TryGetKey(InViewModel, Key))
47   Вызывает ViewModels.Add(Key, InViewModel)
```

<a id="sym-850136"></a>

## TAvaTransitionKeyableViewModelRegistry::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Registry/AvaTransitionKeyableViewModelRegistry.h, строка 52 · function

```
void TAvaTransitionKeyableViewModelRegistry::Refresh()
```

AST · строки 52–62

```
55 Цикл — for (typename TMap<InKeyType, TWeakPtr<FAvaTransitionViewModel>>::TIterator Iter(ViewModels); Iter; ++Iter)
57   Если (!Iter->Value.IsValid())
59     Вызывает Iter.RemoveCurrent()
```

<a id="sym-850137"></a>

## TAvaTransitionViewModelRegistryKey::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Registry/AvaTransitionObjectViewModelRegistry.cpp, строка 7 · function

```
bool TAvaTransitionViewModelRegistryKey::IsValid(const FObjectKey & InKey)
```

AST · строки 7–10

```
9 Возвращает InKey != FObjectKey()
```

<a id="sym-850138"></a>

## TAvaTransitionViewModelRegistryKey::TryGetKey

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Registry/AvaTransitionObjectViewModelRegistry.cpp, строка 12 · function

```
bool TAvaTransitionViewModelRegistryKey::TryGetKey(const TSharedRef<FAvaTransitionViewModel> & InViewModel,FObjectKey & OutKey)
```

AST · строки 12–23

```
14 Если (IAvaTransitionObjectExtension* ObjectExtension = InViewModel->CastTo<IAvaTransitionObjectExtension>())
16   Если (UObject* Object = ObjectExtension->GetObject())
18     Записывает в OutKey значение Object
19     Возвращает true
22 Возвращает false
```

<a id="sym-850139"></a>

## TAvaTransitionViewModelRegistryKey::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Registry/AvaTransitionObjectViewModelRegistry.h, строка 13 · prototype

```
bool TAvaTransitionViewModelRegistryKey::IsValid(const FObjectKey & InKey)
```

[Разбор связанной реализации](symbols-0851.md#sym-850137)

<a id="sym-850140"></a>

## TAvaTransitionViewModelRegistryKey::TryGetKey

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Registry/AvaTransitionObjectViewModelRegistry.h, строка 15 · prototype

```
bool TAvaTransitionViewModelRegistryKey::TryGetKey(const TSharedRef<FAvaTransitionViewModel> & InViewModel,FObjectKey & OutKey)
```

[Разбор связанной реализации](symbols-0851.md#sym-850138)

<a id="sym-850141"></a>

## FAvaTransitionTickableViewModelRegistry::RegisterViewModel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Registry/AvaTransitionTickableViewModelRegistry.cpp, строка 8 · function

```
void FAvaTransitionTickableViewModelRegistry::RegisterViewModel(const TSharedRef<FAvaTransitionViewModel> & InViewModel)
```

AST · строки 8–14

```
10 Если (TSharedPtr<IAvaTransitionTickableExtension> Tickable = UE::AvaCore::CastSharedPtr<IAvaTransitionTickableExtension>(InViewModel))
12   Вызывает TickablesWeak.Add(Tickable)
```

<a id="sym-850142"></a>

## FAvaTransitionTickableViewModelRegistry::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Registry/AvaTransitionTickableViewModelRegistry.cpp, строка 16 · function

```
void FAvaTransitionTickableViewModelRegistry::Refresh()
```

AST · строки 16–23

```
18 Вызывает TickablesWeak.RemoveAll( [](const TWeakPtr<IAvaTransitionTickableExtension>& InTickable) { return !InTickable.IsValid(); })
```

<a id="sym-850143"></a>

## FAvaTransitionTickableViewModelRegistry::Refresh::__anon99bfbf810102

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Registry/AvaTransitionTickableViewModelRegistry.cpp, строка 20 · function

```
FAvaTransitionTickableViewModelRegistry::Refresh::__anon99bfbf810102(const TWeakPtr<IAvaTransitionTickableExtension>& InTickable)
```

Лямбда AST · строки 20–22

```
19 Захват лямбды — []
21 Возвращает !InTickable.IsValid()
```

<a id="sym-850144"></a>

## FAvaTransitionTickableViewModelRegistry::GetStatId

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Registry/AvaTransitionTickableViewModelRegistry.cpp, строка 25 · function

```
TStatId FAvaTransitionTickableViewModelRegistry::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FAvaTransitionTickableViewModelRegistry, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAvaTransitionTickableViewModelRegistry, STATGROUP_Tickables)
```

<a id="sym-850145"></a>

## FAvaTransitionTickableViewModelRegistry::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Registry/AvaTransitionTickableViewModelRegistry.cpp, строка 30 · function

```
void FAvaTransitionTickableViewModelRegistry::Tick(float InDeltaTime)
```

AST · строки 30–39

```
32 Перебор — for (const TWeakPtr<IAvaTransitionTickableExtension>& TickableWeak : TickablesWeak)
34   Если (TSharedPtr<IAvaTransitionTickableExtension> Tickable = TickableWeak.Pin())
36     Вызывает Tickable->Tick(InDeltaTime)
```

<a id="sym-850146"></a>

## FAvaTransitionTickableViewModelRegistry::RegisterViewModel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Registry/AvaTransitionTickableViewModelRegistry.h, строка 16 · prototype

```
void FAvaTransitionTickableViewModelRegistry::RegisterViewModel(const TSharedRef<FAvaTransitionViewModel> & InViewModel)
```

[Разбор связанной реализации](symbols-0851.md#sym-850141)

Комментарий исходника

```
~ Begin IAvaTransitionViewModelRegistry
```

<a id="sym-850147"></a>

## FAvaTransitionTickableViewModelRegistry::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Registry/AvaTransitionTickableViewModelRegistry.h, строка 17 · prototype

```
void FAvaTransitionTickableViewModelRegistry::Refresh()
```

[Разбор связанной реализации](symbols-0851.md#sym-850142)

<a id="sym-850148"></a>

## FAvaTransitionTickableViewModelRegistry::GetStatId

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Registry/AvaTransitionTickableViewModelRegistry.h, строка 21 · prototype

```
TStatId FAvaTransitionTickableViewModelRegistry::GetStatId() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850144)

Комментарий исходника

```
~ Begin FTickableEditorObject
```

<a id="sym-850149"></a>

## FAvaTransitionTickableViewModelRegistry::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Registry/AvaTransitionTickableViewModelRegistry.h, строка 22 · prototype

```
void FAvaTransitionTickableViewModelRegistry::Tick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0851.md#sym-850145)

<a id="sym-850150"></a>

## UE::AvaTransitionEditor::Private::CreateKeyableRegistry

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Registry/AvaTransitionViewModelRegistryCollection.cpp, строка 9 · function

```
TPair<int32,TSharedRef<IAvaTransitionViewModelRegistry>> UE::AvaTransitionEditor::Private::CreateKeyableRegistry()
```

AST · строки 9–12

```
11 Возвращает { TAvaTransitionViewModelRegistryKey<InKeyType>::Id, MakeShared<TAvaTransitionKeyableViewModelRegistry<InKeyType>>() }
```

<a id="sym-850151"></a>

## FAvaTransitionViewModelRegistryCollection::FAvaTransitionViewModelRegistryCollection

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Registry/AvaTransitionViewModelRegistryCollection.cpp, строка 15 · function

```
FAvaTransitionViewModelRegistryCollection::FAvaTransitionViewModelRegistryCollection()
```

AST · строки 15–24

```
16 Инициализирует — : KeyableRegistries({ UE::AvaTransitionEditor::Private::CreateKeyableRegistry<FObjectKey>(), UE::AvaTransitionEditor::Private::CreateKeyableRegistry<FGuid>(), }) , PrivateRegistries({ MakeShared<FAvaTransitionTickableViewModelRegistry>(), })
23 Пустое тело функции.
```

<a id="sym-850152"></a>

## FAvaTransitionViewModelRegistryCollection::RegisterViewModel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Registry/AvaTransitionViewModelRegistryCollection.cpp, строка 26 · function

```
void FAvaTransitionViewModelRegistryCollection::RegisterViewModel(const TSharedRef<FAvaTransitionViewModel> & InViewModel)
```

AST · строки 26–37

```
28 Перебор — for (const TPair<int32, TSharedRef<IAvaTransitionViewModelRegistry>>& Pair : KeyableRegistries)
30   Вызывает Pair.Value->RegisterViewModel(InViewModel)
33 Перебор — for (const TSharedRef<IAvaTransitionViewModelRegistry>& Registry : PrivateRegistries)
35   Вызывает Registry->RegisterViewModel(InViewModel)
```

<a id="sym-850153"></a>

## FAvaTransitionViewModelRegistryCollection::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Registry/AvaTransitionViewModelRegistryCollection.cpp, строка 39 · function

```
void FAvaTransitionViewModelRegistryCollection::Refresh()
```

AST · строки 39–50

```
41 Перебор — for (const TPair<int32, TSharedRef<IAvaTransitionViewModelRegistry>>& Pair : KeyableRegistries)
43   Вызывает Pair.Value->Refresh()
46 Перебор — for (const TSharedRef<IAvaTransitionViewModelRegistry>& Registry : PrivateRegistries)
48   Вызывает Registry->Refresh()
```

<a id="sym-850154"></a>

## FAvaTransitionViewModelRegistryCollection::FAvaTransitionViewModelRegistryCollection

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Registry/AvaTransitionViewModelRegistryCollection.h, строка 18 · prototype

```
FAvaTransitionViewModelRegistryCollection::FAvaTransitionViewModelRegistryCollection()
```

[Разбор связанной реализации](symbols-0851.md#sym-850151)

<a id="sym-850155"></a>

## FAvaTransitionViewModelRegistryCollection::RegisterViewModel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Registry/AvaTransitionViewModelRegistryCollection.h, строка 20 · prototype

```
void FAvaTransitionViewModelRegistryCollection::RegisterViewModel(const TSharedRef<FAvaTransitionViewModel> & InViewModel)
```

[Разбор связанной реализации](symbols-0851.md#sym-850152)

<a id="sym-850156"></a>

## FAvaTransitionViewModelRegistryCollection::FindViewModel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Registry/AvaTransitionViewModelRegistryCollection.h, строка 23 · function

```
TSharedPtr<FAvaTransitionViewModel> FAvaTransitionViewModelRegistryCollection::FindViewModel(const InKeyType & InKey) const
```

AST · строки 23–27

```
25 Объявляет — constexpr int32 Id = TAvaTransitionViewModelRegistryKey<InKeyType>::Id;
26 Возвращает StaticCastSharedRef<TAvaTransitionKeyableViewModelRegistry<InKeyType>>(KeyableRegistries[Id])->FindViewModel(InKey)
```

<a id="sym-850157"></a>

## FAvaTransitionViewModelRegistryCollection::FindViewModel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Registry/AvaTransitionViewModelRegistryCollection.h, строка 29 · function

```
TSharedPtr<FAvaTransitionViewModel> FAvaTransitionViewModelRegistryCollection::FindViewModel(const UObject * InObject) const
```

AST · строки 29–32

```
31 Возвращает FindViewModel(FObjectKey(InObject))
```

<a id="sym-850158"></a>

## FAvaTransitionViewModelRegistryCollection::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Registry/AvaTransitionViewModelRegistryCollection.h, строка 34 · prototype

```
void FAvaTransitionViewModelRegistryCollection::Refresh()
```

[Разбор связанной реализации](symbols-0851.md#sym-850153)

<a id="sym-850159"></a>

## TAvaTransitionViewModelRegistryKey::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Registry/AvaTransitionViewModelRegistryKey.h, строка 18 · prototype

```
bool TAvaTransitionViewModelRegistryKey::IsValid(const InKeyType & InKey)
```

Комментарий исходника

```
Determines whether the provided Key is valid or not
```

<a id="sym-850160"></a>

## TAvaTransitionViewModelRegistryKey::TryGetKey

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Registry/AvaTransitionViewModelRegistryKey.h, строка 24 · prototype

```
bool TAvaTransitionViewModelRegistryKey::TryGetKey(const TSharedRef<FAvaTransitionViewModel> & InViewModel,InKeyType & OutKey)
```

Комментарий исходника

```
Attempts to get a key of the given type from the provided view model
@return true if succeeded in getting the key, false otherwise
```

<a id="sym-850161"></a>

## IAvaTransitionViewModelRegistry::~IAvaTransitionViewModelRegistry

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Registry/IAvaTransitionViewModelRegistry.h, строка 15 · prototype

```
IAvaTransitionViewModelRegistry::~IAvaTransitionViewModelRegistry()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-850162"></a>

## IAvaTransitionViewModelRegistry::RegisterViewModel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Registry/IAvaTransitionViewModelRegistry.h, строка 17 · prototype

```
void IAvaTransitionViewModelRegistry::RegisterViewModel(const TSharedRef<FAvaTransitionViewModel> & InViewModel)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-850163"></a>

## IAvaTransitionViewModelRegistry::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Registry/IAvaTransitionViewModelRegistry.h, строка 19 · prototype

```
void IAvaTransitionViewModelRegistry::Refresh()
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-850164"></a>

## FAvaTransitionStateViewModel::FAvaTransitionStateViewModel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.cpp, строка 26 · function

```
FAvaTransitionStateViewModel::FAvaTransitionStateViewModel(UStateTreeState * InState)
```

AST · строки 26–30

```
27 Инициализирует — : StateId(InState ? InState->ID : FGuid()) , StateWeak(InState)
29 Пустое тело функции.
```

<a id="sym-850165"></a>

## FAvaTransitionStateViewModel::IsStateEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.cpp, строка 32 · function

```
bool FAvaTransitionStateViewModel::IsStateEnabled() const
```

AST · строки 32–36

```
34 Объявляет — UStateTreeState* State = GetState();
35 Возвращает State && State->bEnabled
```

<a id="sym-850166"></a>

## FAvaTransitionStateViewModel::SetStateEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.cpp, строка 38 · function

```
void FAvaTransitionStateViewModel::SetStateEnabled(bool bInEnabled)
```

AST · строки 38–46

```
40 Объявляет — UStateTreeState* State = GetState();
41 Если (State && State->bEnabled != bInEnabled)
43   Вызывает State->Modify()
44   Записывает в State->bEnabled значение bInEnabled
```

<a id="sym-850167"></a>

## FAvaTransitionStateViewModel::GetState

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.cpp, строка 48 · function

```
UStateTreeState * FAvaTransitionStateViewModel::GetState() const
```

Возвращает результат StateWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает StateWeak.Get()
```

<a id="sym-850168"></a>

## FAvaTransitionStateViewModel::GetParentState

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.cpp, строка 53 · function

```
UStateTreeState * FAvaTransitionStateViewModel::GetParentState() const
```

AST · строки 53–60

```
55 Если (TSharedPtr<FAvaTransitionStateViewModel> StateParent = UE::AvaCore::CastSharedPtr<FAvaTransitionStateViewModel>(GetParent()))
57   Возвращает StateParent->GetState()
59 Возвращает nullptr
```

<a id="sym-850169"></a>

## FAvaTransitionStateViewModel::GetEditorData

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.cpp, строка 62 · function

```
UAvaTransitionTreeEditorData * FAvaTransitionStateViewModel::GetEditorData() const
```

AST · строки 62–69

```
64 Если (TSharedPtr<FAvaTransitionEditorViewModel> EditorViewModel = GetSharedData()->GetEditorViewModel())
66   Возвращает EditorViewModel->GetEditorData()
68 Возвращает nullptr
```

<a id="sym-850170"></a>

## FAvaTransitionStateViewModel::GetStateColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.cpp, строка 71 · function

```
FSlateColor FAvaTransitionStateViewModel::GetStateColor() const
```

AST · строки 71–91

```
73 Объявляет — UStateTreeState* State = GetState();
74 Объявляет — UAvaTransitionTreeEditorData* EditorData = GetEditorData();
76 Если (State && EditorData)
78   Если (const FStateTreeEditorColor* FoundColor = EditorData->FindColor(State->ColorRef))
81     Объявляет — const bool bIsRootState = !State->Parent;
82     Если (bIsRootState || State->Type == EStateTreeStateType::Subtree)
84       Возвращает FAvaTransitionEditorStyle::LerpColorSRGB(FoundColor->Color, FColor::Black, 0.25f)
86     Возвращает FoundColor->Color
90 Возвращает FAvaTransitionStateViewModel::GetDefaultStateColor()
```

<a id="sym-850171"></a>

## FAvaTransitionStateViewModel::TryGetSelectionBehavior

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.cpp, строка 93 · function

```
bool FAvaTransitionStateViewModel::TryGetSelectionBehavior(EStateTreeStateSelectionBehavior & OutRuntimeBehavior,EStateTreeStateSelectionBehavior & OutStoredBehavior) const
```

AST · строки 93–121

```
95 Объявляет — UStateTreeState* State = GetState();
96 Если (!State)
98   Возвращает false
101 Записывает в OutStoredBehavior значение OutRuntimeBehavior = State->SelectionBehavior
103 Выбор ветви — switch(State->SelectionBehavior)
105   Ветка EStateTreeStateSelectionBehavior::None
106   Ветка EStateTreeStateSelectionBehavior::TryFollowTransitions
107   Ветка EStateTreeStateSelectionBehavior::TryEnterState
108     Возвращает true
110   Ветка EStateTreeStateSelectionBehavior::TrySelectChildrenInOrder
111     Если (State->Children.IsEmpty())
114       Записывает в OutRuntimeBehavior значение EStateTreeStateSelectionBehavior::TryEnterState
116     Возвращает true
119 Вызывает checkNoEntry()
120 Возвращает false
```

<a id="sym-850172"></a>

## FAvaTransitionStateViewModel::GetStateDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.cpp, строка 123 · function

```
FText FAvaTransitionStateViewModel::GetStateDescription() const
```

AST · строки 123–126

```
125 Возвращает StateDescription
```

<a id="sym-850173"></a>

## FAvaTransitionStateViewModel::GetStateTooltip

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.cpp, строка 128 · function

```
FText FAvaTransitionStateViewModel::GetStateTooltip() const
```

AST · строки 128–138

```
130 Если (const UStateTreeState* State = GetState())
132   Объявляет — const UEnum* Enum = StaticEnum<EStateTreeStateType>();
133   Вызывает check(Enum)
134   Объявляет — const int32 Index = Enum->GetIndexByValue(static_cast<int64>(State->Type));
135   Возвращает Enum->GetToolTipTextByIndex(Index)
137 Возвращает FText::GetEmpty()
```

<a id="sym-850174"></a>

## FAvaTransitionStateViewModel::GetComment

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.cpp, строка 140 · function

```
FStringView FAvaTransitionStateViewModel::GetComment() const
```

AST · строки 140–150

```
142 Если (UAvaTransitionTreeEditorData* EditorData = GetEditorData())
144   Если (const FAvaTransitionStateMetadata* Metadata = EditorData->FindStateMetadata(StateId))
146     Возвращает Metadata->Comment
149 Возвращает FStringView()
```

<a id="sym-850175"></a>

## FAvaTransitionStateViewModel::SetComment

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.cpp, строка 152 · function

```
void FAvaTransitionStateViewModel::SetComment(const FString & InComment)
```

AST · строки 152–171

```
154 Объявляет — UAvaTransitionTreeEditorData* EditorData = GetEditorData();
155 Если (!EditorData)
157   Завершает вызов без значения
161 Объявляет — const FAvaTransitionStateMetadata* ExistingMetadata = EditorData->FindStateMetadata(StateId);
162 Если (ExistingMetadata && ExistingMetadata->Comment == InComment)
164   Завершает вызов без значения
167 Вызывает EditorData->Modify()
169 Объявляет — FAvaTransitionStateMetadata& Metadata = EditorData->FindOrAddStateMetadata(StateId);
170 Записывает в Metadata.Comment значение InComment
```

<a id="sym-850176"></a>

## FAvaTransitionStateViewModel::HasAnyBreakpoint

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.cpp, строка 173 · function

```
bool FAvaTransitionStateViewModel::HasAnyBreakpoint() const
```

AST · строки 173–182

```
175 Ветка препроцессора — #if UE_AVA_WITH_TRANSITION_DEBUG
176   Объявляет — const UStateTreeState* State = GetState();
177   Объявляет — const UStateTreeEditorData* EditorData = GetEditorData();
178   Возвращает State && EditorData && EditorData->HasAnyBreakpoint(State->ID)
179   Ветка препроцессора — #else
180     Возвращает false
```

<a id="sym-850177"></a>

## FAvaTransitionStateViewModel::GetBreakpointTooltip

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.cpp, строка 184 · function

```
FText FAvaTransitionStateViewModel::GetBreakpointTooltip() const
```

AST · строки 184–204

```
186 Ветка препроцессора — #if UE_AVA_WITH_TRANSITION_DEBUG
187   Объявляет — const UStateTreeState* State = GetState();
188   Объявляет — const UStateTreeEditorData* EditorData = GetEditorData();
189   Если (State && EditorData)
191     Объявляет — int32 BreakpointType = 0;
192     Обновляет BreakpointType операцией |= с EditorData->HasBreakpoint(State->ID, EStateTreeBreakpointType::OnEnter) << 0
193     Обновляет BreakpointType операцией |= с EditorData->HasBreakpoint(State->ID, EStateTreeBreakpointType::OnExit) << 1
195     Выбор ветви — switch (BreakpointType)
197       Ветка 1
197         Возвращает LOCTEXT("BreakpointOnEnterTooltip", "Break when entering state")
198       Ветка 2
198         Возвращает LOCTEXT("BreakpointOnExitTooltip", "Break when exiting state")
199       Ветка 3
199         Возвращает LOCTEXT("BreakpointOnEnterAndExitTooltip", "Break when entering or exiting state")
203 Возвращает FText::GetEmpty()
```

<a id="sym-850178"></a>

## FAvaTransitionStateViewModel::UpdateStateDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.cpp, строка 206 · function

```
void FAvaTransitionStateViewModel::UpdateStateDescription(bool bInSetStateName)
```

AST · строки 206–241

```
208 Записывает в StateDescription значение FText::GetEmpty()
210 Объявляет — UStateTreeState* State = GetState();
211 Если (!State)
213   Завершает вызов без значения
217 Если (State->Name != NAME_None && GetSharedData()->GetEditorMode() == EAvaTransitionEditorMode::Advanced)
219   Записывает в StateDescription значение FText::FromName(State->Name)
220   Завершает вызов без значения
223 Если (ConditionContainer.IsValid())
225   Записывает в StateDescription значение ConditionContainer->UpdateStateDescription()
228 Если (StateDescription.IsEmpty() && !State->Parent)
230   Записывает в StateDescription значение LOCTEXT("RootState", "Root")
233 Если (bInSetStateName)
235   Если (GUndo)
237     Вызывает State->Modify()
239   Записывает в State->Name значение *StateDescription.ToString()
```

<a id="sym-850179"></a>

## FAvaTransitionStateViewModel::GetOrCreateDebugIndicatorWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.cpp, строка 244 · function

```
TSharedRef<SWidget> FAvaTransitionStateViewModel::GetOrCreateDebugIndicatorWidget()
```

AST · строки 244–251

```
246 Если (!DebugIndicatorWidget.IsValid())
248   Записывает в DebugIndicatorWidget значение SNew(SAvaTransitionStateDebugInstanceContainer, SharedThis(this))
250 Возвращает DebugIndicatorWidget.ToSharedRef()
```

<a id="sym-850180"></a>

## FAvaTransitionStateViewModel::FindDebugInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.cpp, строка 253 · function

```
const FAvaTransitionStateDebugInstance * FAvaTransitionStateViewModel::FindDebugInstance(const FStateTreeInstanceDebugId & InId) const
```

Возвращает результат DebugInstances.FindByKey с аргументами InId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–256

```
255 Возвращает DebugInstances.FindByKey(InId)
```

<a id="sym-850181"></a>

## FAvaTransitionStateViewModel::GatherChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.cpp, строка 259 · function

```
void FAvaTransitionStateViewModel::GatherChildren(FAvaTransitionViewModelChildren & OutChildren)
```

AST · строки 259–277

```
261 Объявляет — UStateTreeState* State = GetState();
262 Если (!State)
264   Завершает вызов без значения
267 Вызывает OutChildren.Reserve(State->Children.Num() + 3)
269 Перебор — for (UStateTreeState* ChildState : State->Children)
271   Вызывает OutChildren.Add<FAvaTransitionStateViewModel>(ChildState)
274 Записывает в ConditionContainer значение OutChildren.Add<FAvaTransitionConditionContainerViewModel>(State)
275 Записывает в TaskContainer значение OutChildren.Add<FAvaTransitionTaskContainerViewModel>(State)
276 Записывает в TransitionContainer значение OutChildren.Add<FAvaTransitionTransitionContainerViewModel>(State)
```

<a id="sym-850182"></a>

## FAvaTransitionStateViewModel::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.cpp, строка 279 · function

```
bool FAvaTransitionStateViewModel::IsValid() const
```

Возвращает результат StateWeak.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–282

```
281 Возвращает StateWeak.IsValid()
```

<a id="sym-850183"></a>

## FAvaTransitionStateViewModel::SetSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.cpp, строка 284 · function

```
void FAvaTransitionStateViewModel::SetSelected(bool bInIsSelected)
```

Выполняет присваивание bIsSelected из bInIsSelected. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 284–287

```
286 Записывает в bIsSelected значение bInIsSelected
```

<a id="sym-850184"></a>

## FAvaTransitionStateViewModel::CanGenerateRow

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.cpp, строка 289 · function

```
bool FAvaTransitionStateViewModel::CanGenerateRow() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–292

```
291 Возвращает IsValid()
```

<a id="sym-850185"></a>

## FAvaTransitionStateViewModel::GenerateRow

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.cpp, строка 294 · function

```
TSharedRef<ITableRow> FAvaTransitionStateViewModel::GenerateRow(const TSharedRef<STableViewBase> & InOwningTableView)
```

AST · строки 294–298

```
296 Вызывает UpdateStateDescription(/*bSetStateName*/false)
297 Возвращает SNew(SAvaTransitionStateRow, InOwningTableView, SharedThis(this))
```

<a id="sym-850186"></a>

## FAvaTransitionStateViewModel::IsExpanded

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.cpp, строка 300 · function

```
bool FAvaTransitionStateViewModel::IsExpanded() const
```

AST · строки 300–304

```
302 Объявляет — UStateTreeState* State = GetState();
303 Возвращает State && State->bExpanded
```

<a id="sym-850187"></a>

## FAvaTransitionStateViewModel::SetExpanded

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.cpp, строка 306 · function

```
void FAvaTransitionStateViewModel::SetExpanded(bool bInIsExpanded)
```

AST · строки 306–318

```
308 Объявляет — UStateTreeState* State = GetState();
310 Если (State && State->bExpanded != bInIsExpanded)
312   Если (GUndo)
314     Вызывает State->Modify()
316   Записывает в State->bExpanded значение bInIsExpanded
```

<a id="sym-850188"></a>

## FAvaTransitionStateViewModel::GetObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.cpp, строка 320 · function

```
UObject * FAvaTransitionStateViewModel::GetObject() const
```

Возвращает результат GetState без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–323

```
322 Возвращает GetState()
```

<a id="sym-850189"></a>

## FAvaTransitionStateViewModel::OnPropertiesChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.cpp, строка 325 · function

```
void FAvaTransitionStateViewModel::OnPropertiesChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 325–346

```
330 Если (ConditionContainer)
332   Вызывает ConditionContainer->OnConditionsChanged()
335 Если (TaskContainer.IsValid())
337   Вызывает TaskContainer->OnTasksChanged()
340 Если (TransitionContainer.IsValid())
342   Вызывает TransitionContainer->OnTransitionsChanged()
345 Вызывает UpdateStateDescription(/*bSetStateName*/false)
```

<a id="sym-850190"></a>

## FAvaTransitionStateViewModel::OnCanAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.cpp, строка 348 · function

```
TOptional<EItemDropZone> FAvaTransitionStateViewModel::OnCanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone)
```

AST · строки 348–358

```
350 Если (TSharedPtr<FAvaTransitionStateDragDropOp> StateDragDropOp = InDragDropEvent.GetOperationAs<FAvaTransitionStateDragDropOp>())
352   Если (FAvaTransitionStateActions::CanAddStatesFromDrop(SharedThis(this), *StateDragDropOp))
354     Возвращает InDropZone
357 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-850191"></a>

## FAvaTransitionStateViewModel::OnAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.cpp, строка 360 · function

```
FReply FAvaTransitionStateViewModel::OnAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone)
```

AST · строки 360–370

```
362 Если (TSharedPtr<FAvaTransitionStateDragDropOp> StateDragDropOp = InDragDropEvent.GetOperationAs<FAvaTransitionStateDragDropOp>())
364   Если (FAvaTransitionStateActions::AddStatesFromDrop(SharedThis(this), InDropZone, *StateDragDropOp))
366     Возвращает FReply::Handled()
369 Возвращает FReply::Unhandled()
```

<a id="sym-850192"></a>

## FAvaTransitionStateViewModel::OnDragDetected

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.cpp, строка 372 · function

```
FReply FAvaTransitionStateViewModel::OnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 372–379

```
374 Если (InMouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
376   Возвращает FReply::Handled().BeginDragDrop(FAvaTransitionStateDragDropOp::New(SharedThis(this), InMouseEvent.IsAltDown()))
378 Возвращает FReply::Unhandled()
```

<a id="sym-850193"></a>

## FAvaTransitionStateViewModel::GetGuid

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.cpp, строка 381 · function

```
const FGuid & FAvaTransitionStateViewModel::GetGuid() const
```

Границы Ctags · строки 381–384

```
383 Возвращает StateId
```

<a id="sym-850194"></a>

## FAvaTransitionStateViewModel::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.cpp, строка 386 · function

```
void FAvaTransitionStateViewModel::Tick(float InDeltaTime)
```

AST · строки 386–406

```
388 Ветка препроцессора — #if UE_AVA_WITH_TRANSITION_DEBUG
389   Перебор — for (FAvaTransitionStateDebugInstance& StateDebugInstance : DebugInstances)
391     Вызывает StateDebugInstance.Tick(InDeltaTime)
395   Объявляет — int32 RemoveCount = DebugInstances.RemoveAll( [](const FAvaTransitionStateDebugInstance& InStateDebugInstance) { return InStateDebugInstance.GetDebugStatus() == EAvaTransitionStateDebugStatus::Exited; });
401   Если (RemoveCount > 0 && DebugIndicatorWidget.IsValid())
403     Вызывает DebugIndicatorWidget->Refresh()
```

<a id="sym-850195"></a>

## FAvaTransitionStateViewModel::Tick::__anonb35534920102

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.cpp, строка 397 · function

```
FAvaTransitionStateViewModel::Tick::__anonb35534920102(const FAvaTransitionStateDebugInstance& InStateDebugInstance)
```

Лямбда AST · строки 397–399

```
396 Захват лямбды — []
398 Возвращает InStateDebugInstance.GetDebugStatus() == EAvaTransitionStateDebugStatus::Exited
```

<a id="sym-850196"></a>

## FAvaTransitionStateViewModel::DebugEnter

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.cpp, строка 409 · function

```
void FAvaTransitionStateViewModel::DebugEnter(const FAvaTransitionDebugInfo & InDebugInfo)
```

AST · строки 409–424

```
411 Объявляет — FAvaTransitionStateDebugInstance* DebugInstance = DebugInstances.FindByKey(InDebugInfo.Id);
412 Если (!DebugInstance)
414   Записывает в DebugInstance значение &DebugInstances.Emplace_GetRef(InDebugInfo)
416   Если (DebugIndicatorWidget.IsValid())
418     Вызывает DebugIndicatorWidget->Refresh()
422 Вызывает check(DebugInstance)
423 Вызывает DebugInstance->Enter()
```

<a id="sym-850197"></a>

## FAvaTransitionStateViewModel::DebugExit

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.cpp, строка 426 · function

```
void FAvaTransitionStateViewModel::DebugExit(const FAvaTransitionDebugInfo & InDebugInfo)
```

AST · строки 426–432

```
428 Если (FAvaTransitionStateDebugInstance* DebugInstance = DebugInstances.FindByKey(InDebugInfo.Id))
430   Вызывает DebugInstance->Exit()
```

<a id="sym-850198"></a>

## FAvaTransitionStateViewModel::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 48 · prototype

```
FAvaTransitionStateViewModel::UE_AVA_INHERITS(FAvaTransitionStateViewModel,FAvaTransitionViewModel,IAvaTransitionSelectableExtension,IAvaTransitionTreeRowExtension,IAvaTransitionObjectExtension,IAvaTransitionDragDropExtension,IAvaTransitionGuidExtension,IAvaTransitionTickableExtension,IAvaTransitionDebuggableExtension)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-850199"></a>

## FAvaTransitionStateViewModel::IsStateEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 61 · prototype

```
bool FAvaTransitionStateViewModel::IsStateEnabled() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850165)

<a id="sym-850200"></a>

## FAvaTransitionStateViewModel::SetStateEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 63 · prototype

```
void FAvaTransitionStateViewModel::SetStateEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0851.md#sym-850166)

<a id="sym-850201"></a>

## FAvaTransitionStateViewModel::GetStateId

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 65 · function

```
const FGuid & FAvaTransitionStateViewModel::GetStateId() const
```

Границы Ctags · строки 65–68

```
67 Возвращает StateId
```

<a id="sym-850202"></a>

## FAvaTransitionStateViewModel::GetState

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 70 · prototype

```
UStateTreeState * FAvaTransitionStateViewModel::GetState() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850167)

<a id="sym-850203"></a>

## FAvaTransitionStateViewModel::GetParentState

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 72 · prototype

```
UStateTreeState * FAvaTransitionStateViewModel::GetParentState() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850168)

<a id="sym-850204"></a>

## FAvaTransitionStateViewModel::GetEditorData

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 74 · prototype

```
UAvaTransitionTreeEditorData * FAvaTransitionStateViewModel::GetEditorData() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850169)

<a id="sym-850205"></a>

## FAvaTransitionStateViewModel::GetDefaultStateColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 77 · function

```
FSlateColor FAvaTransitionStateViewModel::GetDefaultStateColor()
```

AST · строки 77–80

```
79 Возвращает FLinearColor(FColor(31, 151, 167))
```

<a id="sym-850206"></a>

## FAvaTransitionStateViewModel::GetStateColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 83 · prototype

```
FSlateColor FAvaTransitionStateViewModel::GetStateColor() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850170)

Комментарий исходника

```
Gets the color for the State, assigned by the Editor Data
```

<a id="sym-850207"></a>

## FAvaTransitionStateViewModel::TryGetSelectionBehavior

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 89 · prototype

```
bool FAvaTransitionStateViewModel::TryGetSelectionBehavior(EStateTreeStateSelectionBehavior & OutRuntimeBehavior,EStateTreeStateSelectionBehavior & OutStoredBehavior) const
```

[Разбор связанной реализации](symbols-0851.md#sym-850171)

Комментарий исходника

```
Returns both the Stored Selection Behavior and the one that will run for a given State.
These two will typically be the same all the conditions to have such behavior are met
```

<a id="sym-850208"></a>

## FAvaTransitionStateViewModel::GetStateDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 91 · prototype

```
FText FAvaTransitionStateViewModel::GetStateDescription() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850172)

<a id="sym-850209"></a>

## FAvaTransitionStateViewModel::GetStateTooltip

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 93 · prototype

```
FText FAvaTransitionStateViewModel::GetStateTooltip() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850173)

<a id="sym-850210"></a>

## FAvaTransitionStateViewModel::GetComment

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 95 · prototype

```
FStringView FAvaTransitionStateViewModel::GetComment() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850174)

<a id="sym-850211"></a>

## FAvaTransitionStateViewModel::SetComment

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 97 · prototype

```
void FAvaTransitionStateViewModel::SetComment(const FString & InComment)
```

[Разбор связанной реализации](symbols-0851.md#sym-850175)

<a id="sym-850212"></a>

## FAvaTransitionStateViewModel::HasAnyBreakpoint

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 99 · prototype

```
bool FAvaTransitionStateViewModel::HasAnyBreakpoint() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850176)

<a id="sym-850213"></a>

## FAvaTransitionStateViewModel::GetBreakpointTooltip

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 101 · prototype

```
FText FAvaTransitionStateViewModel::GetBreakpointTooltip() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850177)

<a id="sym-850214"></a>

## FAvaTransitionStateViewModel::UpdateStateDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 103 · prototype

```
void FAvaTransitionStateViewModel::UpdateStateDescription(bool bInSetStateName)
```

[Разбор связанной реализации](symbols-0851.md#sym-850178)

<a id="sym-850215"></a>

## FAvaTransitionStateViewModel::GetConditionContainer

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 105 · function

```
TSharedPtr<FAvaTransitionConditionContainerViewModel> FAvaTransitionStateViewModel::GetConditionContainer() const
```

AST · строки 105–108

```
107 Возвращает ConditionContainer
```

<a id="sym-850216"></a>

## FAvaTransitionStateViewModel::GetTaskContainer

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 110 · function

```
TSharedPtr<FAvaTransitionTaskContainerViewModel> FAvaTransitionStateViewModel::GetTaskContainer() const
```

AST · строки 110–113

```
112 Возвращает TaskContainer
```

<a id="sym-850217"></a>

## FAvaTransitionStateViewModel::GetTransitionContainer

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 115 · function

```
TSharedPtr<FAvaTransitionTransitionContainerViewModel> FAvaTransitionStateViewModel::GetTransitionContainer() const
```

AST · строки 115–118

```
117 Возвращает TransitionContainer
```

<a id="sym-850218"></a>

## FAvaTransitionStateViewModel::GetDebugInstances

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 121 · function

```
TConstArrayView<FAvaTransitionStateDebugInstance> FAvaTransitionStateViewModel::GetDebugInstances() const
```

AST · строки 121–124

```
123 Возвращает DebugInstances
```

<a id="sym-850219"></a>

## FAvaTransitionStateViewModel::GetOrCreateDebugIndicatorWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 126 · prototype

```
TSharedRef<SWidget> FAvaTransitionStateViewModel::GetOrCreateDebugIndicatorWidget()
```

[Разбор связанной реализации](symbols-0851.md#sym-850179)

<a id="sym-850220"></a>

## FAvaTransitionStateViewModel::FindDebugInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 128 · prototype

```
const FAvaTransitionStateDebugInstance * FAvaTransitionStateViewModel::FindDebugInstance(const FStateTreeInstanceDebugId & InId) const
```

[Разбор связанной реализации](symbols-0851.md#sym-850180)

<a id="sym-850221"></a>

## FAvaTransitionStateViewModel::GatherChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 132 · prototype

```
void FAvaTransitionStateViewModel::GatherChildren(FAvaTransitionViewModelChildren & OutChildren)
```

[Разбор связанной реализации](symbols-0851.md#sym-850181)

Комментарий исходника

```
~ Begin FAvaTransitionViewModel
```

<a id="sym-850222"></a>

## FAvaTransitionStateViewModel::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 133 · prototype

```
bool FAvaTransitionStateViewModel::IsValid() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850182)

<a id="sym-850223"></a>

## FAvaTransitionStateViewModel::SetSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 137 · prototype

```
void FAvaTransitionStateViewModel::SetSelected(bool bInIsSelected)
```

[Разбор связанной реализации](symbols-0851.md#sym-850183)

Комментарий исходника

```
~ Begin IAvaTransitionSelectableExtension
```

<a id="sym-850224"></a>

## FAvaTransitionStateViewModel::IsSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 138 · function

```
bool FAvaTransitionStateViewModel::IsSelected() const
```

AST · строки 138–138

```
138 Возвращает bIsSelected
```

<a id="sym-850225"></a>

## FAvaTransitionStateViewModel::CanGenerateRow

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 142 · prototype

```
bool FAvaTransitionStateViewModel::CanGenerateRow() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850184)

Комментарий исходника

```
~ Begin IAvaTransitionTreeRowExtension
```

<a id="sym-850226"></a>

## FAvaTransitionStateViewModel::GenerateRow

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 143 · prototype

```
TSharedRef<ITableRow> FAvaTransitionStateViewModel::GenerateRow(const TSharedRef<STableViewBase> & InOwningTableView)
```

[Разбор связанной реализации](symbols-0851.md#sym-850185)

<a id="sym-850227"></a>

## FAvaTransitionStateViewModel::IsExpanded

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 144 · prototype

```
bool FAvaTransitionStateViewModel::IsExpanded() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850186)

<a id="sym-850228"></a>

## FAvaTransitionStateViewModel::SetExpanded

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 145 · prototype

```
void FAvaTransitionStateViewModel::SetExpanded(bool bInIsExpanded)
```

[Разбор связанной реализации](symbols-0851.md#sym-850187)

<a id="sym-850229"></a>

## FAvaTransitionStateViewModel::GetObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 149 · prototype

```
UObject * FAvaTransitionStateViewModel::GetObject() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850188)

Комментарий исходника

```
~ Begin IAvaTransitionObjectExtension
```

<a id="sym-850230"></a>

## FAvaTransitionStateViewModel::OnPropertiesChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 150 · prototype

```
void FAvaTransitionStateViewModel::OnPropertiesChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0851.md#sym-850189)

<a id="sym-850231"></a>

## FAvaTransitionStateViewModel::OnCanAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 154 · prototype

```
TOptional<EItemDropZone> FAvaTransitionStateViewModel::OnCanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone)
```

[Разбор связанной реализации](symbols-0851.md#sym-850190)

Комментарий исходника

```
~ Begin IAvaTransitionDragDropExtension
```

<a id="sym-850232"></a>

## FAvaTransitionStateViewModel::OnAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 155 · prototype

```
FReply FAvaTransitionStateViewModel::OnAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone)
```

[Разбор связанной реализации](symbols-0851.md#sym-850191)

<a id="sym-850233"></a>

## FAvaTransitionStateViewModel::OnDragDetected

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 156 · prototype

```
FReply FAvaTransitionStateViewModel::OnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0851.md#sym-850192)

<a id="sym-850234"></a>

## FAvaTransitionStateViewModel::GetGuid

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 160 · prototype

```
const FGuid & FAvaTransitionStateViewModel::GetGuid() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850193)

Комментарий исходника

```
~ Begin IAvaTransitionGuidExtension
```

<a id="sym-850235"></a>

## FAvaTransitionStateViewModel::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 164 · prototype

```
void FAvaTransitionStateViewModel::Tick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0851.md#sym-850194)

Комментарий исходника

```
~ Begin IAvaTransitionTickableExtension
```

<a id="sym-850236"></a>

## FAvaTransitionStateViewModel::DebugEnter

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 169 · prototype

```
void FAvaTransitionStateViewModel::DebugEnter(const FAvaTransitionDebugInfo & InDebugInfo)
```

[Разбор связанной реализации](symbols-0851.md#sym-850196)

Комментарий исходника

```
~ Begin IAvaTransitionDebuggableExtension
```

<a id="sym-850237"></a>

## FAvaTransitionStateViewModel::DebugExit

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/State/AvaTransitionStateViewModel.h, строка 170 · prototype

```
void FAvaTransitionStateViewModel::DebugExit(const FAvaTransitionDebugInfo & InDebugInfo)
```

[Разбор связанной реализации](symbols-0851.md#sym-850197)

<a id="sym-850238"></a>

## FAvaTransitionTaskContainerViewModel::FAvaTransitionTaskContainerViewModel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Task/AvaTransitionTaskContainerViewModel.cpp, строка 11 · function

```
FAvaTransitionTaskContainerViewModel::FAvaTransitionTaskContainerViewModel(UStateTreeState * InState)
```

AST · строки 11–15

```
12 Инициализирует — : FAvaTransitionContainerViewModel(InState) , TaskBox(SNew(SHorizontalBox))
14 Пустое тело функции.
```

<a id="sym-850239"></a>

## FAvaTransitionTaskContainerViewModel::RefreshTaskBox

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Task/AvaTransitionTaskContainerViewModel.cpp, строка 17 · function

```
void FAvaTransitionTaskContainerViewModel::RefreshTaskBox()
```

AST · строки 17–33

```
19 Вызывает TaskBox->ClearChildren()
21 Вызывает UE::AvaTransitionEditor::ForEachChildOfType<IAvaTransitionWidgetExtension>(*this, [this](const TAvaTransitionCastedViewModel<IAvaTransitionWidgetExtension>& InViewModel, EAvaTransitionIterationResult&) { TaskBox->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Fill) .Padding(0) .AutoWidth() [ InViewModel.Casted->CreateWidget() ]; })
```

<a id="sym-850240"></a>

## FAvaTransitionTaskContainerViewModel::RefreshTaskBox::__anond40e70990102

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Task/AvaTransitionTaskContainerViewModel.cpp, строка 23 · function

```
FAvaTransitionTaskContainerViewModel::RefreshTaskBox::__anond40e70990102(const TAvaTransitionCastedViewModel<IAvaTransitionWidgetExtension>& InViewModel, EAvaTransitionIterationResult&)
```

Лямбда AST · строки 23–32

```
22 Захват лямбды — [this]
24 Операция — TaskBox->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Fill) .Padding(0) .AutoWidth() [ InViewModel.Casted->CreateWidget() ]
```

<a id="sym-850241"></a>

## FAvaTransitionTaskContainerViewModel::OnTasksChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Task/AvaTransitionTaskContainerViewModel.cpp, строка 35 · function

```
void FAvaTransitionTaskContainerViewModel::OnTasksChanged()
```

AST · строки 35–39

```
37 Вызывает Refresh()
38 Вызывает RefreshTaskBox()
```

<a id="sym-850242"></a>

## FAvaTransitionTaskContainerViewModel::GatherChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Task/AvaTransitionTaskContainerViewModel.cpp, строка 41 · function

```
void FAvaTransitionTaskContainerViewModel::GatherChildren(FAvaTransitionViewModelChildren & OutChildren)
```

AST · строки 41–56

```
43 Объявляет — UStateTreeState* State = GetState();
44 Если (!State)
46   Завершает вызов без значения
49 Вызывает OutChildren.Reserve(State->Tasks.Num())
52 Перебор — for (const FStateTreeEditorNode& Task : State->Tasks)
54   Вызывает OutChildren.Add<FAvaTransitionTaskViewModel>(Task)
```

<a id="sym-850243"></a>

## FAvaTransitionTaskContainerViewModel::CreateWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Task/AvaTransitionTaskContainerViewModel.cpp, строка 58 · function

```
TSharedRef<SWidget> FAvaTransitionTaskContainerViewModel::CreateWidget()
```

AST · строки 58–62

```
60 Вызывает RefreshTaskBox()
61 Возвращает TaskBox
```

<a id="sym-850244"></a>

## FAvaTransitionTaskContainerViewModel::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Task/AvaTransitionTaskContainerViewModel.h, строка 15 · prototype

```
FAvaTransitionTaskContainerViewModel::UE_AVA_INHERITS(FAvaTransitionTaskContainerViewModel,FAvaTransitionContainerViewModel,IAvaTransitionWidgetExtension)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-850245"></a>

## FAvaTransitionTaskContainerViewModel::RefreshTaskBox

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Task/AvaTransitionTaskContainerViewModel.h, строка 19 · prototype

```
void FAvaTransitionTaskContainerViewModel::RefreshTaskBox()
```

[Разбор связанной реализации](symbols-0851.md#sym-850239)

<a id="sym-850246"></a>

## FAvaTransitionTaskContainerViewModel::OnTasksChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Task/AvaTransitionTaskContainerViewModel.h, строка 21 · prototype

```
void FAvaTransitionTaskContainerViewModel::OnTasksChanged()
```

[Разбор связанной реализации](symbols-0851.md#sym-850241)

<a id="sym-850247"></a>

## FAvaTransitionTaskContainerViewModel::GatherChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Task/AvaTransitionTaskContainerViewModel.h, строка 24 · prototype

```
void FAvaTransitionTaskContainerViewModel::GatherChildren(FAvaTransitionViewModelChildren & OutChildren)
```

[Разбор связанной реализации](symbols-0851.md#sym-850242)

Комментарий исходника

```
~ Begin FAvaTransitionViewModel
```

<a id="sym-850248"></a>

## FAvaTransitionTaskContainerViewModel::CreateWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Task/AvaTransitionTaskContainerViewModel.h, строка 28 · prototype

```
TSharedRef<SWidget> FAvaTransitionTaskContainerViewModel::CreateWidget()
```

[Разбор связанной реализации](symbols-0851.md#sym-850243)

Комментарий исходника

```
~ Begin IAvaTransitionWidgetExtension
```

<a id="sym-850249"></a>

## FAvaTransitionTaskViewModel::FAvaTransitionTaskViewModel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Task/AvaTransitionTaskViewModel.cpp, строка 22 · function

```
FAvaTransitionTaskViewModel::FAvaTransitionTaskViewModel(const FStateTreeEditorNode & InEditorNode)
```

AST · строки 22–25

```
23 Инициализирует — : FAvaTransitionNodeViewModel(InEditorNode)
24 Пустое тело функции.
```

<a id="sym-850250"></a>

## FAvaTransitionTaskViewModel::GetTaskDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Task/AvaTransitionTaskViewModel.cpp, строка 27 · function

```
FText FAvaTransitionTaskViewModel::GetTaskDescription() const
```

AST · строки 27–30

```
29 Возвращает TaskDescription
```

<a id="sym-850251"></a>

## FAvaTransitionTaskViewModel::GetTaskColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Task/AvaTransitionTaskViewModel.cpp, строка 32 · function

```
FSlateColor FAvaTransitionTaskViewModel::GetTaskColor() const
```

AST · строки 32–36

```
34 Объявляет — FLinearColor TaskColor = FAvaTransitionEditorStyle::LerpColorSRGB(GetStateColor().GetSpecifiedColor(), FColor::White, 0.25f);
35 Возвращает TaskColor.CopyWithNewOpacity(0.25f)
```

<a id="sym-850252"></a>

## FAvaTransitionTaskViewModel::GetTaskIconVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Task/AvaTransitionTaskViewModel.cpp, строка 38 · function

```
EVisibility FAvaTransitionTaskViewModel::GetTaskIconVisibility() const
```

AST · строки 38–48

```
40 Если (const FStateTreeNodeBase* Node = GetTypedNode<>())
42   Если (!Node->GetIconName().IsNone())
44     Возвращает EVisibility::SelfHitTestInvisible
47 Возвращает EVisibility::Collapsed
```

<a id="sym-850253"></a>

## FAvaTransitionTaskViewModel::GetTaskIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Task/AvaTransitionTaskViewModel.cpp, строка 50 · function

```
const FSlateBrush * FAvaTransitionTaskViewModel::GetTaskIcon() const
```

AST · строки 50–57

```
52 Если (const FStateTreeNodeBase* Node = GetTypedNode<>())
54   Возвращает FAvaTransitionEditorStyle::ParseIcon(Node->GetIconName()).GetIcon()
56 Возвращает nullptr
```

<a id="sym-850254"></a>

## FAvaTransitionTaskViewModel::GetTaskIconColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Task/AvaTransitionTaskViewModel.cpp, строка 59 · function

```
FSlateColor FAvaTransitionTaskViewModel::GetTaskIconColor() const
```

AST · строки 59–66

```
61 Если (const FStateTreeNodeBase* Node = GetTypedNode<>())
63   Возвращает FLinearColor(Node->GetIconColor())
65 Возвращает FSlateColor::UseForeground()
```

<a id="sym-850255"></a>

## FAvaTransitionTaskViewModel::UpdateTaskDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Task/AvaTransitionTaskViewModel.cpp, строка 68 · function

```
void FAvaTransitionTaskViewModel::UpdateTaskDescription()
```

AST · строки 68–81

```
70 Объявляет — const UAvaTransitionTreeEditorData* EditorData = GetEditorData();
71 Объявляет — const FStateTreeEditorNode* EditorNode = GetEditorNode();
73 Если (EditorData && EditorNode)
75   Записывает в TaskDescription значение EditorData->GetNodeDescription(*EditorNode, EStateTreeNodeFormatting::RichText)
77 Иначе
79   Записывает в TaskDescription значение FText::GetEmpty()
```

<a id="sym-850256"></a>

## FAvaTransitionTaskViewModel::IsEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Task/AvaTransitionTaskViewModel.cpp, строка 83 · function

```
bool FAvaTransitionTaskViewModel::IsEnabled() const
```

AST · строки 83–87

```
85 Объявляет — const FStateTreeTaskBase* Task = GetTypedNode<FStateTreeTaskBase>();
86 Возвращает Task && Task->bTaskEnabled
```

<a id="sym-850257"></a>

## FAvaTransitionTaskViewModel::GetBreakpointVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Task/AvaTransitionTaskViewModel.cpp, строка 89 · function

```
EVisibility FAvaTransitionTaskViewModel::GetBreakpointVisibility() const
```

AST · строки 89–99

```
91 Ветка препроцессора — #if UE_AVA_WITH_TRANSITION_DEBUG
92   Объявляет — const UAvaTransitionTreeEditorData* EditorData = GetEditorData();
93   Если (EditorData && EditorData->HasAnyBreakpoint(GetNodeId()))
95     Возвращает EVisibility::Visible
98 Возвращает EVisibility::Hidden
```

<a id="sym-850258"></a>

## FAvaTransitionTaskViewModel::GetBreakpointTooltip

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Task/AvaTransitionTaskViewModel.cpp, строка 101 · function

```
FText FAvaTransitionTaskViewModel::GetBreakpointTooltip() const
```

AST · строки 101–126

```
103 Ветка препроцессора — #if UE_AVA_WITH_TRANSITION_DEBUG
104   Если (const UAvaTransitionTreeEditorData* EditorData = GetEditorData())
106     Объявляет — const bool bHasBreakpointOnEnter = EditorData->HasBreakpoint(GetNodeId(), EStateTreeBreakpointType::OnEnter);
107     Объявляет — const bool bHasBreakpointOnExit = EditorData->HasBreakpoint(GetNodeId(), EStateTreeBreakpointType::OnExit);
108     Если (bHasBreakpointOnEnter && bHasBreakpointOnExit)
110       Возвращает LOCTEXT("BreakpointOnEnterAndOnExitTooltip","Break when entering or exiting task")
113     Если (bHasBreakpointOnEnter)
115       Возвращает LOCTEXT("BreakpointOnEnterTooltip","Break when entering task")
118     Если (bHasBreakpointOnExit)
120       Возвращает LOCTEXT("BreakpointOnExitTooltip","Break when exiting task")
125 Возвращает FText::GetEmpty()
```

<a id="sym-850259"></a>

## FAvaTransitionTaskViewModel::GetNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Task/AvaTransitionTaskViewModel.cpp, строка 128 · function

```
TArrayView<FStateTreeEditorNode> FAvaTransitionTaskViewModel::GetNodes(UStateTreeState & InState) const
```

AST · строки 128–135

```
130 Если (InState.Tasks.IsEmpty())
132   Возвращает MakeArrayView(&InState.SingleTask, 1)
134 Возвращает InState.Tasks
```

<a id="sym-850260"></a>

## FAvaTransitionTaskViewModel::CreateWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Task/AvaTransitionTaskViewModel.cpp, строка 137 · function

```
TSharedRef<SWidget> FAvaTransitionTaskViewModel::CreateWidget()
```

AST · строки 137–205

```
139 Вызывает UpdateTaskDescription()
141 Возвращает SNew(SBorder) .VAlign(VAlign_Fill) .Padding(0) .IsEnabled(this, &FAvaTransitionTaskViewModel::IsEnabled) .BorderBackgroundColor(this, &FAvaTransitionTaskViewModel::GetTaskColor) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) [ SNew(SOverlay) // Task Description + SOverlay::Slot() .Padding(6.f, 0.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SBox) .Padding(FMargin(0.f, 0.f, 2.f, 0.f)) .Visibility(this, &FAvaTransitionTaskViewModel::GetTaskIconVisibility) [ SNew(SImage) .Image(this, &FAvaTransitionTaskViewModel::GetTaskIcon) .ColorAndOpacity(this, &FAvaTransitionTaskViewModel::GetTaskIconColor) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(SRichTextBlock) .Margin(FMargin(4.f, 0.f)) .Text(this, &FAvaTransitionTaskViewModel::GetTaskDescription) .ToolTipText(this, &FAvaTransitionTaskViewModel::GetTaskDescription) .TextStyle(&FAvaTransitionEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("StateTree.Task.Title")) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) +SRichTextBlock::Decorator(FAvaTransitionTextStyleDecorator::Create(TEXT(""), FAvaTransitionEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("StateTree.Task.Title"))) +SRichTextBlock::Decorator(FAvaTransitionTextStyleDecorator::Create(TEXT("b"), FAvaTransitionEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("StateTree.Task.Title.Bold"))) +SRichTextBlock::Decorator(FAvaTransitionTextStyleDecorator::Create(TEXT("s"), FAvaTransitionEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("StateTree.Task.Title.Subdued"))) ] ] // Task Breakpoint + SOverlay::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Top) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SBox) .Padding(FMargin(0.0f, -10.0f, 0.0f, 0.0f)) [ SNew(SImage) .DesiredSizeOverride(FVector2D(10.f, 10.f)) .Image(FAvaTransitionEditorStyle::Get().GetBrush("StateTreeEditor.Debugger.Breakpoint.EnabledAndValid")) .Visibility(this, &FAvaTransitionTaskViewModel::GetBreakpointVisibility) .ToolTipText(this, &FAvaTransitionTaskViewModel::GetBreakpointTooltip) ] ] ] ]
```

<a id="sym-850261"></a>

## FAvaTransitionTaskViewModel::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Task/AvaTransitionTaskViewModel.h, строка 17 · prototype

```
FAvaTransitionTaskViewModel::UE_AVA_INHERITS(FAvaTransitionTaskViewModel,FAvaTransitionNodeViewModel,IAvaTransitionWidgetExtension)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-850262"></a>

## FAvaTransitionTaskViewModel::GetTaskDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Task/AvaTransitionTaskViewModel.h, строка 21 · prototype

```
FText FAvaTransitionTaskViewModel::GetTaskDescription() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850250)

<a id="sym-850263"></a>

## FAvaTransitionTaskViewModel::GetTaskColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Task/AvaTransitionTaskViewModel.h, строка 23 · prototype

```
FSlateColor FAvaTransitionTaskViewModel::GetTaskColor() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850251)

<a id="sym-850264"></a>

## FAvaTransitionTaskViewModel::GetTaskIconVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Task/AvaTransitionTaskViewModel.h, строка 25 · prototype

```
EVisibility FAvaTransitionTaskViewModel::GetTaskIconVisibility() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850252)

<a id="sym-850265"></a>

## FAvaTransitionTaskViewModel::GetTaskIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Task/AvaTransitionTaskViewModel.h, строка 27 · prototype

```
const FSlateBrush * FAvaTransitionTaskViewModel::GetTaskIcon() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850253)

<a id="sym-850266"></a>

## FAvaTransitionTaskViewModel::GetTaskIconColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Task/AvaTransitionTaskViewModel.h, строка 29 · prototype

```
FSlateColor FAvaTransitionTaskViewModel::GetTaskIconColor() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850254)

<a id="sym-850267"></a>

## FAvaTransitionTaskViewModel::IsEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Task/AvaTransitionTaskViewModel.h, строка 31 · prototype

```
bool FAvaTransitionTaskViewModel::IsEnabled() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850256)

<a id="sym-850268"></a>

## FAvaTransitionTaskViewModel::GetBreakpointVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Task/AvaTransitionTaskViewModel.h, строка 33 · prototype

```
EVisibility FAvaTransitionTaskViewModel::GetBreakpointVisibility() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850257)

<a id="sym-850269"></a>

## FAvaTransitionTaskViewModel::GetBreakpointTooltip

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Task/AvaTransitionTaskViewModel.h, строка 35 · prototype

```
FText FAvaTransitionTaskViewModel::GetBreakpointTooltip() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850258)

<a id="sym-850270"></a>

## FAvaTransitionTaskViewModel::UpdateTaskDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Task/AvaTransitionTaskViewModel.h, строка 37 · prototype

```
void FAvaTransitionTaskViewModel::UpdateTaskDescription()
```

[Разбор связанной реализации](symbols-0851.md#sym-850255)

<a id="sym-850271"></a>

## FAvaTransitionTaskViewModel::GetNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Task/AvaTransitionTaskViewModel.h, строка 40 · prototype

```
TArrayView<FStateTreeEditorNode> FAvaTransitionTaskViewModel::GetNodes(UStateTreeState & InState) const
```

[Разбор связанной реализации](symbols-0851.md#sym-850259)

Комментарий исходника

```
~ Begin FAvaTransitionNodeViewModel
```

<a id="sym-850272"></a>

## FAvaTransitionTaskViewModel::CreateWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Task/AvaTransitionTaskViewModel.h, строка 44 · prototype

```
TSharedRef<SWidget> FAvaTransitionTaskViewModel::CreateWidget()
```

[Разбор связанной реализации](symbols-0851.md#sym-850260)

Комментарий исходника

```
~ Begin IAvaTransitionWidgetExtension
```

<a id="sym-850273"></a>

## FAvaTransitionTransitionContainerViewModel::FAvaTransitionTransitionContainerViewModel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Transition/AvaTransitionTransitionContainerViewModel.cpp, строка 9 · function

```
FAvaTransitionTransitionContainerViewModel::FAvaTransitionTransitionContainerViewModel(UStateTreeState * InState)
```

AST · строки 9–13

```
10 Инициализирует — : FAvaTransitionContainerViewModel(InState) , TransitionBox(SNew(SHorizontalBox))
12 Пустое тело функции.
```

<a id="sym-850274"></a>

## FAvaTransitionTransitionContainerViewModel::RefreshTransitionBox

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Transition/AvaTransitionTransitionContainerViewModel.cpp, строка 15 · function

```
void FAvaTransitionTransitionContainerViewModel::RefreshTransitionBox()
```

AST · строки 15–32

```
17 Вызывает TransitionBox->ClearChildren()
19 Вызывает UE::AvaTransitionEditor::ForEachChildOfType<IAvaTransitionWidgetExtension>(*this, [this](const TAvaTransitionCastedViewModel<IAvaTransitionWidgetExtension>& InViewModel, EAvaTransitionIterationResult&) { TransitionBox->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Fill) .Padding(0) .AutoWidth() .MaxWidth(200.f) [ InViewModel.Casted->CreateWidget() ]; })
```

<a id="sym-850275"></a>

## FAvaTransitionTransitionContainerViewModel::RefreshTransitionBox::__anona269ae890102

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Transition/AvaTransitionTransitionContainerViewModel.cpp, строка 21 · function

```
FAvaTransitionTransitionContainerViewModel::RefreshTransitionBox::__anona269ae890102(const TAvaTransitionCastedViewModel<IAvaTransitionWidgetExtension>& InViewModel, EAvaTransitionIterationResult&)
```

Лямбда AST · строки 21–31

```
20 Захват лямбды — [this]
22 Операция — TransitionBox->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Fill) .Padding(0) .AutoWidth() .MaxWidth(200.f) [ InViewModel.Casted->CreateWidget() ]
```

<a id="sym-850276"></a>

## FAvaTransitionTransitionContainerViewModel::OnTransitionsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Transition/AvaTransitionTransitionContainerViewModel.cpp, строка 34 · function

```
void FAvaTransitionTransitionContainerViewModel::OnTransitionsChanged()
```

AST · строки 34–38

```
36 Вызывает Refresh()
37 Вызывает RefreshTransitionBox()
```

<a id="sym-850277"></a>

## FAvaTransitionTransitionContainerViewModel::GatherChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Transition/AvaTransitionTransitionContainerViewModel.cpp, строка 40 · function

```
void FAvaTransitionTransitionContainerViewModel::GatherChildren(FAvaTransitionViewModelChildren & OutChildren)
```

AST · строки 40–54

```
42 Объявляет — UStateTreeState* State = GetState();
43 Если (!State)
45   Завершает вызов без значения
48 Вызывает OutChildren.Reserve(State->Transitions.Num())
50 Перебор — for (const FStateTreeTransition& Transition : State->Transitions)
52   Вызывает OutChildren.Add<FAvaTransitionTransitionViewModel>(Transition)
```

<a id="sym-850278"></a>

## FAvaTransitionTransitionContainerViewModel::CreateWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Transition/AvaTransitionTransitionContainerViewModel.cpp, строка 56 · function

```
TSharedRef<SWidget> FAvaTransitionTransitionContainerViewModel::CreateWidget()
```

AST · строки 56–60

```
58 Вызывает RefreshTransitionBox()
59 Возвращает TransitionBox
```

<a id="sym-850279"></a>

## FAvaTransitionTransitionContainerViewModel::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Transition/AvaTransitionTransitionContainerViewModel.h, строка 15 · prototype

```
FAvaTransitionTransitionContainerViewModel::UE_AVA_INHERITS(FAvaTransitionTransitionContainerViewModel,FAvaTransitionContainerViewModel,IAvaTransitionWidgetExtension)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-850280"></a>

## FAvaTransitionTransitionContainerViewModel::RefreshTransitionBox

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Transition/AvaTransitionTransitionContainerViewModel.h, строка 19 · prototype

```
void FAvaTransitionTransitionContainerViewModel::RefreshTransitionBox()
```

[Разбор связанной реализации](symbols-0851.md#sym-850274)

<a id="sym-850281"></a>

## FAvaTransitionTransitionContainerViewModel::OnTransitionsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Transition/AvaTransitionTransitionContainerViewModel.h, строка 21 · prototype

```
void FAvaTransitionTransitionContainerViewModel::OnTransitionsChanged()
```

[Разбор связанной реализации](symbols-0851.md#sym-850276)

<a id="sym-850282"></a>

## FAvaTransitionTransitionContainerViewModel::GatherChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Transition/AvaTransitionTransitionContainerViewModel.h, строка 24 · prototype

```
void FAvaTransitionTransitionContainerViewModel::GatherChildren(FAvaTransitionViewModelChildren & OutChildren)
```

[Разбор связанной реализации](symbols-0851.md#sym-850277)

Комментарий исходника

```
~ Begin FAvaTransitionViewModel
```

<a id="sym-850283"></a>

## FAvaTransitionTransitionContainerViewModel::CreateWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Transition/AvaTransitionTransitionContainerViewModel.h, строка 28 · prototype

```
TSharedRef<SWidget> FAvaTransitionTransitionContainerViewModel::CreateWidget()
```

[Разбор связанной реализации](symbols-0851.md#sym-850278)

Комментарий исходника

```
~ Begin IAvaTransitionWidgetExtension
```

<a id="sym-850284"></a>

## FAvaTransitionTransitionViewModel::FAvaTransitionTransitionViewModel

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Transition/AvaTransitionTransitionViewModel.cpp, строка 21 · function

```
FAvaTransitionTransitionViewModel::FAvaTransitionTransitionViewModel(const FStateTreeTransition & InTransition)
```

AST · строки 21–24

```
22 Инициализирует — : TransitionId(InTransition.ID)
23 Пустое тело функции.
```

<a id="sym-850285"></a>

## FAvaTransitionTransitionViewModel::GetEditorData

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Transition/AvaTransitionTransitionViewModel.cpp, строка 26 · function

```
UAvaTransitionTreeEditorData * FAvaTransitionTransitionViewModel::GetEditorData() const
```

AST · строки 26–33

```
28 Если (TSharedPtr<FAvaTransitionEditorViewModel> EditorViewModel = GetSharedData()->GetEditorViewModel())
30   Возвращает EditorViewModel->GetEditorData()
32 Возвращает nullptr
```

<a id="sym-850286"></a>

## FAvaTransitionTransitionViewModel::GetState

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Transition/AvaTransitionTransitionViewModel.cpp, строка 35 · function

```
UStateTreeState * FAvaTransitionTransitionViewModel::GetState() const
```

AST · строки 35–42

```
37 Если (TSharedPtr<FAvaTransitionStateViewModel> StateViewModel = UE::AvaTransitionEditor::FindAncestorOfType<FAvaTransitionStateViewModel>(*this))
39   Возвращает StateViewModel->GetState()
41 Возвращает nullptr
```

<a id="sym-850287"></a>

## FAvaTransitionTransitionViewModel::GetTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Transition/AvaTransitionTransitionViewModel.cpp, строка 44 · function

```
FStateTreeTransition * FAvaTransitionTransitionViewModel::GetTransition() const
```

AST · строки 44–54

```
46 Если (UStateTreeState* State = GetState())
48   Возвращает State->Transitions.FindByPredicate([this](const FStateTreeTransition& InTransition) { return TransitionId == InTransition.ID; })
53 Возвращает nullptr
```

<a id="sym-850288"></a>

## FAvaTransitionTransitionViewModel::GetTransition::__anon46e2ccc60102

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Transition/AvaTransitionTransitionViewModel.cpp, строка 49 · function

```
FAvaTransitionTransitionViewModel::GetTransition::__anon46e2ccc60102(const FStateTreeTransition& InTransition)
```

Лямбда AST · строки 49–51

```
48 Захват лямбды — [this]
50 Возвращает TransitionId == InTransition.ID
```

<a id="sym-850289"></a>

## FAvaTransitionTransitionViewModel::GetIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Transition/AvaTransitionTransitionViewModel.cpp, строка 56 · function

```
const FSlateBrush * FAvaTransitionTransitionViewModel::GetIcon() const
```

AST · строки 56–91

```
58 Объявляет — const FStateTreeTransition* Transition = GetTransition();
59 Если (!Transition)
61   Возвращает nullptr
64 Выбор ветви — switch (Transition->State.LinkType)
66   Ветка EStateTreeTransitionType::None
68     Объявляет — const UStateTreeState* State = GetState();
69     Если (State && State->Children.IsEmpty() && State->Type == EStateTreeStateType::State && EnumHasAnyFlags(Transition->Trigger, EStateTreeTransitionTrigger::OnStateCompleted))
71       Возвращает FAvaTransitionEditorStyle::Get().GetBrush("StateTreeEditor.Transition.Parent")
76   Ветка EStateTreeTransitionType::Succeeded
77   Ветка EStateTreeTransitionType::Failed
78   Ветка EStateTreeTransitionType::GotoState
79     Возвращает FAvaTransitionEditorStyle::Get().GetBrush("StateTreeEditor.Transition.Goto")
81   Ветка EStateTreeTransitionType::NextState
82   Ветка EStateTreeTransitionType::NextSelectableState
83     Возвращает FAvaTransitionEditorStyle::Get().GetBrush("StateTreeEditor.Transition.Next")
85   Ветка default
86     Вызывает ensureMsgf(false, TEXT("Unhandled transition type."))
87     Выходит из ближайшего цикла или switch — break;
90 Возвращает nullptr
```

<a id="sym-850290"></a>

## FAvaTransitionTransitionViewModel::GetDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Transition/AvaTransitionTransitionViewModel.cpp, строка 93 · function

```
FText FAvaTransitionTransitionViewModel::GetDescription() const
```

AST · строки 93–127

```
95 Объявляет — FStateTreeTransition* Transition = GetTransition();
96 Если (!Transition)
98   Возвращает FText::GetEmpty()
101 Выбор ветви — switch (Transition->State.LinkType)
103   Ветка EStateTreeTransitionType::None
104     Возвращает LOCTEXT("TransitionNone", "None")
106   Ветка EStateTreeTransitionType::Succeeded
107     Возвращает LOCTEXT("TransitionSucceed", "Succeed")
109   Ветка EStateTreeTransitionType::Failed
110     Возвращает LOCTEXT("TransitionFail", "Fail")
112   Ветка EStateTreeTransitionType::NextState
113     Возвращает LOCTEXT("TransitionNext", "Next")
115   Ветка EStateTreeTransitionType::NextSelectableState
116     Возвращает LOCTEXT("TransitionNextSelectable", "Next Selectable")
118   Ветка EStateTreeTransitionType::GotoState
119     Возвращает FText::FromName(Transition->State.Name)
121   Ветка default
122     Вызывает ensureMsgf(false, TEXT("Unhandled transition type."))
123     Выходит из ближайшего цикла или switch — break;
126 Возвращает FText::GetEmpty()
```

<a id="sym-850291"></a>

## FAvaTransitionTransitionViewModel::GetBreakpointVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Transition/AvaTransitionTransitionViewModel.cpp, строка 129 · function

```
EVisibility FAvaTransitionTransitionViewModel::GetBreakpointVisibility() const
```

AST · строки 129–139

```
131 Ветка препроцессора — #if UE_AVA_WITH_TRANSITION_DEBUG
132   Объявляет — const UAvaTransitionTreeEditorData* EditorData = GetEditorData();
133   Если (EditorData && EditorData->HasBreakpoint(TransitionId, EStateTreeBreakpointType::OnTransition))
135     Возвращает EVisibility::Visible
138 Возвращает EVisibility::Collapsed
```

<a id="sym-850292"></a>

## FAvaTransitionTransitionViewModel::GatherChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Transition/AvaTransitionTransitionViewModel.cpp, строка 141 · function

```
void FAvaTransitionTransitionViewModel::GatherChildren(FAvaTransitionViewModelChildren & OutChildren)
```

AST · строки 141–151

```
143 Если (FStateTreeTransition* Transition = GetTransition())
145   Вызывает OutChildren.Reserve(Transition->Conditions.Num())
146   Перебор — for (const FStateTreeEditorNode& Condition : Transition->Conditions)
148     Вызывает OutChildren.Add<FAvaTransitionConditionViewModel>(Condition)
```

<a id="sym-850293"></a>

## FAvaTransitionTransitionViewModel::CreateWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Transition/AvaTransitionTransitionViewModel.cpp, строка 153 · function

```
TSharedRef<SWidget> FAvaTransitionTransitionViewModel::CreateWidget()
```

AST · строки 153–189

```
155 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(8, 0, 0, 0)) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage) .Image(this, &FAvaTransitionTransitionViewModel::GetIcon) .ColorAndOpacity(FLinearColor(1, 1, 1, 0.5f)) ] // Breakpoint box + SOverlay::Slot() .VAlign(VAlign_Top) .HAlign(HAlign_Left) .Padding(FMargin(0, -10, 0, 0)) [ SNew(SImage) .DesiredSizeOverride(FVector2D(10, 10)) .Image(FAvaTransitionEditorStyle::Get().GetBrush(TEXT("StateTreeEditor.Debugger.Breakpoint.EnabledAndValid"))) .Visibility(this, &FAvaTransitionTransitionViewModel::GetBreakpointVisibility) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(4, 0, 0, 0)) [ SNew(STextBlock) .Text(this, &FAvaTransitionTransitionViewModel::GetDescription) .TextStyle(FAvaTransitionEditorStyle::Get(), "StateTree.Details") ]
```

<a id="sym-850294"></a>

## FAvaTransitionTransitionViewModel::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Transition/AvaTransitionTransitionViewModel.h, строка 19 · prototype

```
FAvaTransitionTransitionViewModel::UE_AVA_INHERITS(FAvaTransitionTransitionViewModel,FAvaTransitionViewModel,IAvaTransitionWidgetExtension)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-850295"></a>

## FAvaTransitionTransitionViewModel::GetEditorData

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Transition/AvaTransitionTransitionViewModel.h, строка 23 · prototype

```
UAvaTransitionTreeEditorData * FAvaTransitionTransitionViewModel::GetEditorData() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850285)

<a id="sym-850296"></a>

## FAvaTransitionTransitionViewModel::GetState

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Transition/AvaTransitionTransitionViewModel.h, строка 25 · prototype

```
UStateTreeState * FAvaTransitionTransitionViewModel::GetState() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850286)

<a id="sym-850297"></a>

## FAvaTransitionTransitionViewModel::GetTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Transition/AvaTransitionTransitionViewModel.h, строка 27 · prototype

```
FStateTreeTransition * FAvaTransitionTransitionViewModel::GetTransition() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850287)

<a id="sym-850298"></a>

## FAvaTransitionTransitionViewModel::GetIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Transition/AvaTransitionTransitionViewModel.h, строка 29 · prototype

```
const FSlateBrush * FAvaTransitionTransitionViewModel::GetIcon() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850289)

<a id="sym-850299"></a>

## FAvaTransitionTransitionViewModel::GetDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Transition/AvaTransitionTransitionViewModel.h, строка 31 · prototype

```
FText FAvaTransitionTransitionViewModel::GetDescription() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850290)

<a id="sym-850300"></a>

## FAvaTransitionTransitionViewModel::GetBreakpointVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Transition/AvaTransitionTransitionViewModel.h, строка 33 · prototype

```
EVisibility FAvaTransitionTransitionViewModel::GetBreakpointVisibility() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850291)

<a id="sym-850301"></a>

## FAvaTransitionTransitionViewModel::GatherChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Transition/AvaTransitionTransitionViewModel.h, строка 36 · prototype

```
void FAvaTransitionTransitionViewModel::GatherChildren(FAvaTransitionViewModelChildren & OutChildren)
```

[Разбор связанной реализации](symbols-0851.md#sym-850292)

Комментарий исходника

```
~ Begin FAvaTransitionViewModel
```

<a id="sym-850302"></a>

## FAvaTransitionTransitionViewModel::CreateWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/ViewModels/Transition/AvaTransitionTransitionViewModel.h, строка 40 · prototype

```
TSharedRef<SWidget> FAvaTransitionTransitionViewModel::CreateWidget()
```

[Разбор связанной реализации](symbols-0851.md#sym-850293)

Комментарий исходника

```
~ Begin IAvaTransitionWidgetExtension
```

<a id="sym-850303"></a>

## SAvaTransitionStateDebugInstance::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/Debugger/SAvaTransitionStateDebugInstance.cpp, строка 17 · function

```
void SAvaTransitionStateDebugInstance::Construct(const FArguments & InArgs,const TSharedPtr<FAvaTransitionStateViewModel> & InStateViewModel,const FAvaTransitionStateDebugInstance & InDebugInstance)
```

AST · строки 17–76

```
19 Записывает в StateViewModelWeak значение InStateViewModel
21 Записывает в InstanceDebugId значение InDebugInstance.GetDebugInfo().Id
23 Вызывает SetRenderOpacity(0.f)
25 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAvaTransitionEditorStyle::Get().GetBrush("DebugIndicatorBorder")) .BorderBackgroundColor(InDebugInstance.GetDebugInfo().Color) .Padding(FMargin(5.f, 2.f, 5.f, 3.f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SBox) .HeightOverride(16.f) .WidthOverride(16.f) [ SNew(SWidgetSwitcher) .WidgetIndex(this, &SAvaTransitionStateDebugInstance::GetWidgetIndex) + SWidgetSwitcher::Slot() .Padding(0) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SCircularThrobber) .PieceImage(FAvaTransitionEditorStyle::Get().GetBrush("Throbber.CircleChunk")) .NumPieces(6) .Radius(6.f) .Period(1.0f) ] + SWidgetSwitcher::Slot() .Padding(0) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Success")) ] ] ] + SHorizontalBox::Slot() .Padding(5.f, 0.f, 5.f, 0.f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(FText::FromStringView(InDebugInstance.GetDebugInfo().Name)) ] ] ]
```

<a id="sym-850304"></a>

## SAvaTransitionStateDebugInstance::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/Debugger/SAvaTransitionStateDebugInstance.cpp, строка 78 · function

```
void SAvaTransitionStateDebugInstance::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 78–85

```
80 Если (const FAvaTransitionStateDebugInstance* DebugInstance = FindDebugInstance())
82   Объявляет — float Progress = DebugInstance->GetStatusProgress();
83   Вызывает SetRenderOpacity(Progress)
```

<a id="sym-850305"></a>

## SAvaTransitionStateDebugInstance::FindDebugInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/Debugger/SAvaTransitionStateDebugInstance.cpp, строка 87 · function

```
const FAvaTransitionStateDebugInstance * SAvaTransitionStateDebugInstance::FindDebugInstance() const
```

AST · строки 87–94

```
89 Если (TSharedPtr<FAvaTransitionStateViewModel> StateViewModel = StateViewModelWeak.Pin())
91   Возвращает StateViewModel->FindDebugInstance(InstanceDebugId)
93 Возвращает nullptr
```

<a id="sym-850306"></a>

## SAvaTransitionStateDebugInstance::GetWidgetIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/Debugger/SAvaTransitionStateDebugInstance.cpp, строка 96 · function

```
int32 SAvaTransitionStateDebugInstance::GetWidgetIndex() const
```

AST · строки 96–118

```
98 Объявляет — const FAvaTransitionStateDebugInstance* DebugInstance = FindDebugInstance();
99 Если (!DebugInstance)
101   Возвращает 0
104 Выбор ветви — switch (DebugInstance->GetDebugStatus())
106   Ветка EAvaTransitionStateDebugStatus::Entering
107   Ветка EAvaTransitionStateDebugStatus::Entered
108     Возвращает 0
110   Ветка EAvaTransitionStateDebugStatus::ExitingGrace
111   Ветка EAvaTransitionStateDebugStatus::Exiting
112   Ветка EAvaTransitionStateDebugStatus::Exited
113     Возвращает 1
116 Вызывает checkNoEntry()
117 Возвращает 0
```

<a id="sym-850307"></a>

## SAvaTransitionStateDebugInstance::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/Debugger/SAvaTransitionStateDebugInstance.h, строка 18 · function

```
SAvaTransitionStateDebugInstance::SLATE_BEGIN_ARGS(SAvaTransitionStateDebugInstance)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-850308"></a>

## SAvaTransitionStateDebugInstance::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/Debugger/SAvaTransitionStateDebugInstance.h, строка 19 · prototype

```
SAvaTransitionStateDebugInstance::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-850309"></a>

## SAvaTransitionStateDebugInstance::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/Debugger/SAvaTransitionStateDebugInstance.h, строка 24 · prototype

```
void SAvaTransitionStateDebugInstance::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0851.md#sym-850304)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-850310"></a>

## SAvaTransitionStateDebugInstance::FindDebugInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/Debugger/SAvaTransitionStateDebugInstance.h, строка 28 · prototype

```
const FAvaTransitionStateDebugInstance * SAvaTransitionStateDebugInstance::FindDebugInstance() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850305)

<a id="sym-850311"></a>

## SAvaTransitionStateDebugInstance::GetWidgetIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/Debugger/SAvaTransitionStateDebugInstance.h, строка 30 · prototype

```
int32 SAvaTransitionStateDebugInstance::GetWidgetIndex() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850306)

<a id="sym-850312"></a>

## SAvaTransitionStateDebugInstanceContainer::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/Debugger/SAvaTransitionStateDebugInstanceContainer.cpp, строка 14 · function

```
void SAvaTransitionStateDebugInstanceContainer::Construct(const FArguments & InArgs,const TSharedRef<FAvaTransitionStateViewModel> & InStateViewModel)
```

AST · строки 14–26

```
16 Записывает в StateViewModelWeak значение InStateViewModel
18 Вызывает SetVisibility(TAttribute<EVisibility>::CreateSP(this, &SAvaTransitionStateDebugInstanceContainer::GetDebuggerVisibility))
20 Операция — ChildSlot [ SAssignNew(DebugInstanceContainer, SHorizontalBox) ]
25 Вызывает Refresh()
```

<a id="sym-850313"></a>

## SAvaTransitionStateDebugInstanceContainer::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/Debugger/SAvaTransitionStateDebugInstanceContainer.cpp, строка 28 · function

```
void SAvaTransitionStateDebugInstanceContainer::Refresh()
```

AST · строки 28–48

```
30 Объявляет — TSharedPtr<FAvaTransitionStateViewModel> StateViewModel = StateViewModelWeak.Pin();
31 Если (!StateViewModel.IsValid())
33   Завершает вызов без значения
36 Вызывает DebugInstanceContainer->ClearChildren()
38 Перебор — for (const FAvaTransitionStateDebugInstance& DebugInstance : StateViewModel->GetDebugInstances())
40   Операция — DebugInstanceContainer->AddSlot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SAvaTransitionStateDebugInstance, StateViewModel, DebugInstance) ]
```

<a id="sym-850314"></a>

## SAvaTransitionStateDebugInstanceContainer::GetDebuggerVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/Debugger/SAvaTransitionStateDebugInstanceContainer.cpp, строка 50 · function

```
EVisibility SAvaTransitionStateDebugInstanceContainer::GetDebuggerVisibility() const
```

AST · строки 50–61

```
52 Если (TSharedPtr<FAvaTransitionStateViewModel> StateViewModel = StateViewModelWeak.Pin())
54   Объявляет — TSharedRef<FAvaTransitionDebugger> Debugger = StateViewModel->GetSharedData()->GetDebugger();
55   Если (Debugger->IsActive())
57     Возвращает EVisibility::Visible
60 Возвращает EVisibility::Collapsed
```

<a id="sym-850315"></a>

## SAvaTransitionStateDebugInstanceContainer::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/Debugger/SAvaTransitionStateDebugInstanceContainer.h, строка 20 · function

```
SAvaTransitionStateDebugInstanceContainer::SLATE_BEGIN_ARGS(SAvaTransitionStateDebugInstanceContainer)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-850316"></a>

## SAvaTransitionStateDebugInstanceContainer::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/Debugger/SAvaTransitionStateDebugInstanceContainer.h, строка 21 · prototype

```
SAvaTransitionStateDebugInstanceContainer::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-850317"></a>

## SAvaTransitionStateDebugInstanceContainer::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/Debugger/SAvaTransitionStateDebugInstanceContainer.h, строка 25 · prototype

```
void SAvaTransitionStateDebugInstanceContainer::Refresh()
```

[Разбор связанной реализации](symbols-0851.md#sym-850313)

<a id="sym-850318"></a>

## SAvaTransitionStateDebugInstanceContainer::GetDebuggerVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/Debugger/SAvaTransitionStateDebugInstanceContainer.h, строка 28 · prototype

```
EVisibility SAvaTransitionStateDebugInstanceContainer::GetDebuggerVisibility() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850314)

<a id="sym-850319"></a>

## SAvaTransitionParameterDetails::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionParameterDetails.cpp, строка 6 · function

```
void SAvaTransitionParameterDetails::Construct(const FArguments & InArgs,const TSharedRef<FAvaTransitionEditorViewModel> & InEditorViewModel)
```

AST · строки 6–12

```
8 Операция — ChildSlot [ SNew(SAvaTransitionTreeDetails, InEditorViewModel) ]
```

<a id="sym-850320"></a>

## SAvaTransitionParameterDetails::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionParameterDetails.h, строка 12 · function

```
SAvaTransitionParameterDetails::SLATE_BEGIN_ARGS(SAvaTransitionParameterDetails)
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-850321"></a>

## SAvaTransitionParameterDetails::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionParameterDetails.h, строка 13 · prototype

```
SAvaTransitionParameterDetails::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-850322"></a>

## SAvaTransitionSelectionDetails::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionSelectionDetails.cpp, строка 15 · function

```
void SAvaTransitionSelectionDetails::Construct(const FArguments & InArgs,const TSharedRef<FAvaTransitionSelection> & InSelection)
```

AST · строки 15–52

```
17 Записывает в SelectionWeak значение InSelection
19 Объявляет — FDetailsViewArgs DetailsViewArgs;
20 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
22 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
23 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
24 Вызывает DetailsView->SetObject(nullptr)
25 Вызывает DetailsView->OnFinishedChangingProperties().AddSP(this, &SAvaTransitionSelectionDetails::OnFinishedChangingProperties)
28 Если (!InArgs._AdvancedView)
30   Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UStateTreeState::StaticClass() , FOnGetDetailCustomizationInstance::CreateStatic(&FAvaStateTreeStateCustomization::MakeInstance))
33   Вызывает DetailsView->SetIsPropertyVisibleDelegate(FIsPropertyVisible::CreateStatic(&FAvaStateTreeStateCustomization::IsPropertyVisible))
37 Если (InArgs._ReadOnly)
39   Вызывает DetailsView->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateLambda([]{ return false; }))
42 Вызывает FStateTreeEditorModule::SetDetailPropertyHandlers(*DetailsView)
43 Вызывает OnSelectionChanged(InSelection->GetSelectedItems())
45 Записывает в OnParametersChangedHandle значение UE::StateTree::Delegates::OnParametersChanged.AddSP(this, &SAvaTransitionSelectionDetails::Refresh)
46 Записывает в OnSelectionChangedHandle значение InSelection->OnSelectionChanged().AddSP(this, &SAvaTransitionSelectionDetails::OnSelectionChanged)
48 Операция — ChildSlot [ DetailsView.ToSharedRef() ]
```

<a id="sym-850323"></a>

## SAvaTransitionSelectionDetails::Construct::__anon138346830102

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionSelectionDetails.cpp, строка 39 · function

```
SAvaTransitionSelectionDetails::Construct::__anon138346830102
```

Лямбда AST · строки 39–39

```
39 Захват лямбды — []
39 Возвращает false
```

<a id="sym-850324"></a>

## SAvaTransitionSelectionDetails::~SAvaTransitionSelectionDetails

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionSelectionDetails.cpp, строка 54 · function

```
SAvaTransitionSelectionDetails::~SAvaTransitionSelectionDetails()
```

AST · строки 54–64

```
56 Вызывает UE::StateTree::Delegates::OnParametersChanged.Remove(OnParametersChangedHandle)
57 Вызывает OnParametersChangedHandle.Reset()
59 Если (TSharedPtr<FAvaTransitionSelection> Selection = SelectionWeak.Pin())
61   Вызывает Selection->OnSelectionChanged().Remove(OnSelectionChangedHandle)
62   Вызывает OnSelectionChangedHandle.Reset()
```

<a id="sym-850325"></a>

## SAvaTransitionSelectionDetails::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionSelectionDetails.cpp, строка 66 · function

```
void SAvaTransitionSelectionDetails::Refresh(const UStateTree & InStateTree)
```

AST · строки 66–72

```
68 Если (DetailsView.IsValid())
70   Вызывает DetailsView->ForceRefresh()
```

<a id="sym-850326"></a>

## SAvaTransitionSelectionDetails::OnSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionSelectionDetails.cpp, строка 74 · function

```
void SAvaTransitionSelectionDetails::OnSelectionChanged(TConstArrayView<TSharedRef<FAvaTransitionViewModel>> InSelectedItems)
```

AST · строки 74–95

```
76 Если (!DetailsView.IsValid())
78   Завершает вызов без значения
81 Объявляет — TArray<UObject*> ObjectsToView;
83 Перебор — for (const TSharedRef<FAvaTransitionViewModel>& Item : InSelectedItems)
85   Если (IAvaTransitionObjectExtension* ObjectExtension = Item->CastTo<IAvaTransitionObjectExtension>())
87     Если (UObject* Object = ObjectExtension->GetObject())
89       Вызывает ObjectsToView.Add(Object)
94 Вызывает DetailsView->SetObjects(ObjectsToView)
```

<a id="sym-850327"></a>

## SAvaTransitionSelectionDetails::OnFinishedChangingProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionSelectionDetails.cpp, строка 97 · function

```
void SAvaTransitionSelectionDetails::OnFinishedChangingProperties(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 97–112

```
99 Объявляет — TSharedPtr<FAvaTransitionSelection> Selection = SelectionWeak.Pin();
100 Если (!Selection.IsValid())
102   Завершает вызов без значения
105 Перебор — for (const TSharedRef<FAvaTransitionViewModel>& Item : Selection->GetSelectedItems())
107   Если (IAvaTransitionObjectExtension* ObjectExtension = Item->CastTo<IAvaTransitionObjectExtension>())
109     Вызывает ObjectExtension->OnPropertiesChanged(InPropertyChangedEvent)
```

<a id="sym-850328"></a>

## SAvaTransitionSelectionDetails::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionSelectionDetails.h, строка 19 · function

```
SAvaTransitionSelectionDetails::SLATE_BEGIN_ARGS(SAvaTransitionSelectionDetails)
```

AST · строки 19–23

```
20 Инициализирует — : _AdvancedView(false) , _ReadOnly(false)
22 Пустое тело функции.
```

<a id="sym-850329"></a>

## SAvaTransitionSelectionDetails::SLATE_ARGUMENT

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionSelectionDetails.h, строка 24 · prototype

```
SAvaTransitionSelectionDetails::SLATE_ARGUMENT(bool,AdvancedView)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-850330"></a>

## SAvaTransitionSelectionDetails::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionSelectionDetails.h, строка 33 · prototype

```
void SAvaTransitionSelectionDetails::Refresh(const UStateTree & InStateTree)
```

[Разбор связанной реализации](symbols-0851.md#sym-850325)

<a id="sym-850331"></a>

## SAvaTransitionSelectionDetails::OnSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionSelectionDetails.h, строка 35 · prototype

```
void SAvaTransitionSelectionDetails::OnSelectionChanged(TConstArrayView<TSharedRef<FAvaTransitionViewModel>> InSelectedItems)
```

[Разбор связанной реализации](symbols-0851.md#sym-850326)

<a id="sym-850332"></a>

## SAvaTransitionSelectionDetails::OnFinishedChangingProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionSelectionDetails.h, строка 37 · prototype

```
void SAvaTransitionSelectionDetails::OnFinishedChangingProperties(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0851.md#sym-850327)

<a id="sym-850333"></a>

## SAvaTransitionStateMetadata::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionStateMetadata.cpp, строка 17 · function

```
void SAvaTransitionStateMetadata::Construct(const FArguments & InArgs,const TSharedRef<FAvaTransitionStateViewModel> & InStateViewModel)
```

AST · строки 17–62

```
19 Записывает в StateViewModelWeak значение InStateViewModel
21 Объявляет — const bool bIsReadOnly = InStateViewModel->GetSharedData()->IsReadOnly();
23 Операция — ChildSlot .HAlign(HAlign_Left) .VAlign(VAlign_Fill) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) .BorderBackgroundColor(InStateViewModel, &FAvaTransitionStateViewModel::GetStateColor) .IsEnabled(InStateViewModel, &FAvaTransitionStateViewModel::IsStateEnabled) .Padding(0) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .IsEnabled(!bIsReadOnly) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(this, &SAvaTransitionStateMetadata::GetCommentText) .Visibility(this, &SAvaTransitionStateMetadata::GetCommentVisibility) .OnClicked(this, &SAvaTransitionStateMetadata::OnCommentButtonClicked) .ContentPadding(1) [ SNew(SImage) .ColorAndOpacity(FLinearColor(1, 1, 1, 0.5f)) .Image(FAppStyle::GetBrush("Icons.Comment")) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(CommentEditableTextBox, SEditableTextBox) .Visibility(EVisibility::Collapsed) // set as initially collapsed .OnTextCommitted(this, &SAvaTransitionStateMetadata::OnCommentTextCommitted) .SelectAllTextWhenFocused(true) ] ] ]
```

<a id="sym-850334"></a>

## SAvaTransitionStateMetadata::GetCommentVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionStateMetadata.cpp, строка 64 · function

```
EVisibility SAvaTransitionStateMetadata::GetCommentVisibility() const
```

AST · строки 64–71

```
66 Объявляет — TSharedPtr<FAvaTransitionStateViewModel> StateViewModel = StateViewModelWeak.Pin();
68 Возвращает StateViewModel.IsValid() && !StateViewModel->GetComment().IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-850335"></a>

## SAvaTransitionStateMetadata::GetCommentText

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionStateMetadata.cpp, строка 73 · function

```
FText SAvaTransitionStateMetadata::GetCommentText() const
```

AST · строки 73–80

```
75 Если (TSharedPtr<FAvaTransitionStateViewModel> StateViewModel = StateViewModelWeak.Pin())
77   Возвращает FText::FromStringView(StateViewModel->GetComment())
79 Возвращает FText::GetEmpty()
```

<a id="sym-850336"></a>

## SAvaTransitionStateMetadata::OnCommentButtonClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionStateMetadata.cpp, строка 82 · function

```
FReply SAvaTransitionStateMetadata::OnCommentButtonClicked()
```

AST · строки 82–95

```
84 Если (!bEditingComment && CommentEditableTextBox.IsValid())
86   Записывает в bEditingComment значение true
88   Вызывает CommentEditableTextBox->SetText(GetCommentText())
89   Вызывает CommentEditableTextBox->SetVisibility(EVisibility::Visible)
91   Возвращает FReply::Handled() .SetUserFocus(CommentEditableTextBox.ToSharedRef(), EFocusCause::SetDirectly)
94 Возвращает FReply::Handled()
```

<a id="sym-850337"></a>

## SAvaTransitionStateMetadata::OnCommentTextCommitted

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionStateMetadata.cpp, строка 97 · function

```
void SAvaTransitionStateMetadata::OnCommentTextCommitted(const FText & InCommentText,ETextCommit::Type InCommitType)
```

AST · строки 97–112

```
99 Записывает в bEditingComment значение false
101 Если (CommentEditableTextBox.IsValid())
103   Вызывает CommentEditableTextBox->SetVisibility(EVisibility::Collapsed)
106 Объявляет — FScopedTransaction Transaction(LOCTEXT("EditStateComment", "Edit State Comment"));
108 Если (TSharedPtr<FAvaTransitionStateViewModel> StateViewModel = StateViewModelWeak.Pin())
110   Вызывает StateViewModel->SetComment(InCommentText.ToString())
```

<a id="sym-850338"></a>

## SAvaTransitionStateMetadata::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionStateMetadata.h, строка 13 · function

```
SAvaTransitionStateMetadata::SLATE_BEGIN_ARGS(SAvaTransitionStateMetadata)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-850339"></a>

## SAvaTransitionStateMetadata::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionStateMetadata.h, строка 14 · prototype

```
SAvaTransitionStateMetadata::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-850340"></a>

## SAvaTransitionStateMetadata::GetCommentVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionStateMetadata.h, строка 19 · prototype

```
EVisibility SAvaTransitionStateMetadata::GetCommentVisibility() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850334)

<a id="sym-850341"></a>

## SAvaTransitionStateMetadata::GetCommentText

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionStateMetadata.h, строка 21 · prototype

```
FText SAvaTransitionStateMetadata::GetCommentText() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850335)

<a id="sym-850342"></a>

## SAvaTransitionStateMetadata::OnCommentButtonClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionStateMetadata.h, строка 23 · prototype

```
FReply SAvaTransitionStateMetadata::OnCommentButtonClicked()
```

[Разбор связанной реализации](symbols-0851.md#sym-850336)

<a id="sym-850343"></a>

## SAvaTransitionStateMetadata::OnCommentTextCommitted

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionStateMetadata.h, строка 25 · prototype

```
void SAvaTransitionStateMetadata::OnCommentTextCommitted(const FText & InCommentText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0851.md#sym-850337)

<a id="sym-850344"></a>

## SAvaTransitionStateRow::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionStateRow.cpp, строка 13 · function

```
void SAvaTransitionStateRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,const TSharedRef<FAvaTransitionStateViewModel> & InStateViewModel)
```

AST · строки 13–32

```
15 Объявляет — STableRow::FArguments TableRowArgs = STableRow::FArguments() .Style(&FAvaTransitionEditorStyle::Get().GetWidgetStyle<FTableRowStyle>("StateTree.Selection")) .Content() [ SNew(SAvaTransitionStateView, InStateViewModel) ];
22 Если (!InStateViewModel->GetSharedData()->IsReadOnly())
24   Вызывает TableRowArgs .OnCanAcceptDrop(this, &SAvaTransitionStateRow::OnCanAcceptDrop) .OnAcceptDrop(this, &SAvaTransitionStateRow::OnAcceptDrop) .OnDragDetected(InStateViewModel, &IAvaTransitionDragDropExtension::OnDragDetected)
30 Вызывает ConstructInternal(TableRowArgs, InOwnerTableView)
31 Вызывает ConstructChildren(InOwnerTableView->TableViewMode, TableRowArgs._Padding, TableRowArgs._Content.Widget)
```

<a id="sym-850345"></a>

## SAvaTransitionStateRow::ConstructChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionStateRow.cpp, строка 34 · function

```
void SAvaTransitionStateRow::ConstructChildren(ETableViewMode::Type InOwnerTableMode,const TAttribute<FMargin> & InPadding,const TSharedRef<SWidget> & InContent)
```

AST · строки 34–63

```
36 Объявляет — SHorizontalBox::FSlot* ContentSlot = nullptr;
38 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Left) .AutoWidth() [ SAssignNew(ExpanderArrowWidget, SExpanderArrow, SharedThis(this)) .StyleSet(ExpanderStyleSet) .ShouldDrawWires(false) .IndentAmount(32) .BaseIndentLevel(0) ] + SHorizontalBox::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Left) .Expose(ContentSlot) .AutoWidth() [ InContent ] ]
62 Записывает в InnerContentSlot значение ContentSlot
```

<a id="sym-850346"></a>

## SAvaTransitionStateRow::OnCanAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionStateRow.cpp, строка 65 · function

```
TOptional<EItemDropZone> SAvaTransitionStateRow::OnCanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,TSharedPtr<FAvaTransitionViewModel> InItem)
```

AST · строки 65–72

```
67 Если (TSharedPtr<IAvaTransitionDragDropExtension> DragDropExtension = UE::AvaCore::CastSharedPtr<IAvaTransitionDragDropExtension>(InItem))
69   Возвращает DragDropExtension->OnCanAcceptDrop(InDragDropEvent, InDropZone)
71 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-850347"></a>

## SAvaTransitionStateRow::OnAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionStateRow.cpp, строка 74 · function

```
FReply SAvaTransitionStateRow::OnAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,TSharedPtr<FAvaTransitionViewModel> InItem)
```

AST · строки 74–81

```
76 Если (TSharedPtr<IAvaTransitionDragDropExtension> DragDropExtension = UE::AvaCore::CastSharedPtr<IAvaTransitionDragDropExtension>(InItem))
78   Возвращает DragDropExtension->OnAcceptDrop(InDragDropEvent, InDropZone)
80 Возвращает FReply::Unhandled()
```

<a id="sym-850348"></a>

## SAvaTransitionStateRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionStateRow.h, строка 19 · function

```
SAvaTransitionStateRow::SLATE_BEGIN_ARGS(SAvaTransitionStateRow)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-850349"></a>

## SAvaTransitionStateRow::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionStateRow.h, строка 20 · prototype

```
SAvaTransitionStateRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-850350"></a>

## SAvaTransitionStateRow::ConstructChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionStateRow.h, строка 26 · prototype

```
void SAvaTransitionStateRow::ConstructChildren(ETableViewMode::Type InOwnerTableMode,const TAttribute<FMargin> & InPadding,const TSharedRef<SWidget> & InContent)
```

[Разбор связанной реализации](symbols-0851.md#sym-850345)

Комментарий исходника

```
~ Begin STableRow
```

<a id="sym-850351"></a>

## SAvaTransitionStateRow::OnCanAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionStateRow.h, строка 29 · prototype

```
TOptional<EItemDropZone> SAvaTransitionStateRow::OnCanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,TSharedPtr<FAvaTransitionViewModel> InItem)
```

[Разбор связанной реализации](symbols-0851.md#sym-850346)

<a id="sym-850352"></a>

## SAvaTransitionStateRow::OnAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionStateRow.h, строка 31 · prototype

```
FReply SAvaTransitionStateRow::OnAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,TSharedPtr<FAvaTransitionViewModel> InItem)
```

[Разбор связанной реализации](symbols-0851.md#sym-850347)

<a id="sym-850353"></a>

## SAvaTransitionStateView::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionStateView.cpp, строка 22 · function

```
void SAvaTransitionStateView::Construct(const FArguments & InArgs,const TSharedRef<FAvaTransitionStateViewModel> & InStateViewModel)
```

AST · строки 22–113

```
24 Записывает в StateViewModelWeak значение InStateViewModel
27 Объявляет — TSharedRef<SHorizontalBox> InnerStateBox = SNew(SHorizontalBox);
30 Если (TSharedPtr<FAvaTransitionConditionContainerViewModel> ConditionContainer = InStateViewModel->GetConditionContainer())
32   Операция — InnerStateBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() [ ConditionContainer->CreateWidget() ]
41 Объявляет — TSharedRef<SHorizontalBox> OuterStateBox = SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0) [ CreateStateSlotWidget(InnerStateBox, InStateViewModel) ];
49 Если (TSharedPtr<FAvaTransitionTaskContainerViewModel> TaskContainer = InStateViewModel->GetTaskContainer())
51   Операция — OuterStateBox->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Fill) .Padding(0) .AutoWidth() [ TaskContainer->CreateWidget() ]
62 Операция — OuterStateBox->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Fill) .Padding(0) .AutoWidth() [ SNew(SAvaTransitionStateMetadata, InStateViewModel) ]
71 Объявляет — TSharedRef<SHorizontalBox> RowContent = SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.f, 4.f) [ SNew(SBorder) .BorderImage(FAvaTransitionEditorStyle::Get().GetBrush("StateTree.State.Border")) .BorderBackgroundColor(this, &SAvaTransitionStateView::GetActiveStateColor) [ OuterStateBox ] ];
83 Если (TSharedPtr<FAvaTransitionTransitionContainerViewModel> TransitionContainer = InStateViewModel->GetTransitionContainer())
85   Операция — RowContent->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Fill) .Padding(0) .AutoWidth() [ TransitionContainer->CreateWidget() ]
95 Ветка препроцессора — #if UE_AVA_WITH_TRANSITION_DEBUG
97   Операция — RowContent->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(12.f, 0.f, 0.f, 0.f) .AutoWidth() [ InStateViewModel->GetOrCreateDebugIndicatorWidget() ]
107 Операция — ChildSlot .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ RowContent ]
```

<a id="sym-850354"></a>

## SAvaTransitionStateView::CreateStateSlotWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionStateView.cpp, строка 115 · function

```
TSharedRef<SWidget> SAvaTransitionStateView::CreateStateSlotWidget(const TSharedRef<SHorizontalBox> & InStateBox,const TSharedRef<FAvaTransitionStateViewModel> & InStateViewModel)
```

AST · строки 115–176

```
118 Операция — InStateBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SBox) .Padding(FMargin(0.0f, 0.0f, 4.0f, 0.0f)) [ SNew(SImage) .Image(this, &SAvaTransitionStateView::GetSelectorIcon) .ColorAndOpacity(FLinearColor(1, 1, 1, 0.5f)) .ToolTipText(this, &SAvaTransitionStateView::GetSelectorTooltip) ] ]
132 Объявляет — TSharedRef<SAvaTransitionStateView> This = SharedThis(this);
135 Операция — InStateBox->AddSlot() .VAlign(VAlign_Center) .FillWidth(1.f) [ SNew(SRichTextBlock) .Text(InStateViewModel, &FAvaTransitionStateViewModel::GetStateDescription) .ToolTipText(InStateViewModel, &FAvaTransitionStateViewModel::GetStateTooltip) .TextStyle(&FAvaTransitionEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("StateTree.State.Title")) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) +SRichTextBlock::WidgetDecorator(TEXT("op"), FWidgetDecorator::FCreateWidget::CreateStatic(&FAvaTransitionWidgetStyling::CreateOperandWidget)) ]
147 Возвращает SNew(SBox) .VAlign(VAlign_Fill) .HeightOverride(24.f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) .BorderBackgroundColor(InStateViewModel, &FAvaTransitionStateViewModel::GetStateColor) .IsEnabled(InStateViewModel, &FAvaTransitionStateViewModel::IsStateEnabled) .Padding(0) [ SNew(SOverlay) + SOverlay::Slot() .Padding(FMargin(4.f, 2.f, 12.f, 2.f)) [ InStateBox ] + SOverlay::Slot() .VAlign(VAlign_Top) .HAlign(HAlign_Left) .Padding(FMargin(-8.f, -8.f, 0.f, 0.f)) [ SNew(SImage) .DesiredSizeOverride(FVector2D(12.f, 12.f)) .Image(FAvaTransitionEditorStyle::Get().GetBrush(TEXT("StateTreeEditor.Debugger.Breakpoint.EnabledAndValid"))) .Visibility(this, &SAvaTransitionStateView::GetStateBreakpointVisibility) .ToolTipText(InStateViewModel, &FAvaTransitionStateViewModel::GetBreakpointTooltip) ] ] ]
```

<a id="sym-850355"></a>

## SAvaTransitionStateView::GetSelectorIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionStateView.cpp, строка 178 · function

```
const FSlateBrush * SAvaTransitionStateView::GetSelectorIcon() const
```

AST · строки 178–205

```
180 Объявляет — TSharedPtr<FAvaTransitionStateViewModel> StateViewModel = StateViewModelWeak.Pin();
182 Объявляет — EStateTreeStateSelectionBehavior RuntimeBehavior, StoredBehavior;
183 Если (!StateViewModel.IsValid() || !StateViewModel->TryGetSelectionBehavior(RuntimeBehavior, StoredBehavior))
185   Возвращает nullptr
188 Выбор ветви — switch(RuntimeBehavior)
190   Ветка EStateTreeStateSelectionBehavior::None
191     Возвращает FAvaTransitionEditorStyle::Get().GetBrush("StateTreeEditor.SelectNone")
193   Ветка EStateTreeStateSelectionBehavior::TryEnterState
194     Возвращает FAvaTransitionEditorStyle::Get().GetBrush("StateTreeEditor.TryEnterState")
196   Ветка EStateTreeStateSelectionBehavior::TrySelectChildrenInOrder
197     Возвращает FAvaTransitionEditorStyle::Get().GetBrush("StateTreeEditor.TrySelectChildrenInOrder")
199   Ветка EStateTreeStateSelectionBehavior::TryFollowTransitions
200     Возвращает FAvaTransitionEditorStyle::Get().GetBrush("StateTreeEditor.TryFollowTransitions")
203 Вызывает checkNoEntry()
204 Возвращает nullptr
```

<a id="sym-850356"></a>

## SAvaTransitionStateView::GetSelectorTooltip

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionStateView.cpp, строка 207 · function

```
FText SAvaTransitionStateView::GetSelectorTooltip() const
```

AST · строки 207–229

```
209 Объявляет — TSharedPtr<FAvaTransitionStateViewModel> StateViewModel = StateViewModelWeak.Pin();
211 Объявляет — EStateTreeStateSelectionBehavior RuntimeBehavior, StoredBehavior;
212 Если (!StateViewModel.IsValid() || !StateViewModel->TryGetSelectionBehavior(RuntimeBehavior, StoredBehavior))
214   Возвращает FText::GetEmpty()
217 Объявляет — const UEnum* Enum = StaticEnum<EStateTreeStateSelectionBehavior>();
218 Вызывает check(Enum)
219 Объявляет — const int32 Index = Enum->GetIndexByValue(static_cast<int64>(RuntimeBehavior));
221 Если (RuntimeBehavior != StoredBehavior)
223   Возвращает FText::Format(LOCTEXT("ConvertedToState", "{0}\nAutomatically converted from '{1}' because the State did not satisfy the selection behavior requirements.") , Enum->GetToolTipTextByIndex(Index) , UEnum::GetDisplayValueAsText(StoredBehavior))
228 Возвращает Enum->GetToolTipTextByIndex(Index)
```

<a id="sym-850357"></a>

## SAvaTransitionStateView::GetActiveStateColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionStateView.cpp, строка 231 · function

```
FSlateColor SAvaTransitionStateView::GetActiveStateColor() const
```

AST · строки 231–241

```
233 Объявляет — TSharedPtr<FAvaTransitionStateViewModel> StateViewModel = StateViewModelWeak.Pin();
235 Если (StateViewModel.IsValid() && StateViewModel->IsSelected())
237   Возвращает FLinearColor(FColor(236, 134, 39))
240 Возвращает FLinearColor::Transparent
```

<a id="sym-850358"></a>

## SAvaTransitionStateView::GetStateBreakpointVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionStateView.cpp, строка 243 · function

```
EVisibility SAvaTransitionStateView::GetStateBreakpointVisibility() const
```

AST · строки 243–251

```
245 Объявляет — TSharedPtr<FAvaTransitionStateViewModel> StateViewModel = StateViewModelWeak.Pin();
246 Если (StateViewModel.IsValid() && StateViewModel->HasAnyBreakpoint())
248   Возвращает EVisibility::Visible
250 Возвращает EVisibility::Hidden
```

<a id="sym-850359"></a>

## SAvaTransitionStateView::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionStateView.h, строка 15 · function

```
SAvaTransitionStateView::SLATE_BEGIN_ARGS(SAvaTransitionStateView)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-850360"></a>

## SAvaTransitionStateView::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionStateView.h, строка 16 · prototype

```
SAvaTransitionStateView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-850361"></a>

## SAvaTransitionStateView::CreateStateSlotWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionStateView.h, строка 21 · prototype

```
TSharedRef<SWidget> SAvaTransitionStateView::CreateStateSlotWidget(const TSharedRef<SHorizontalBox> & InStateBox,const TSharedRef<FAvaTransitionStateViewModel> & InStateViewModel)
```

[Разбор связанной реализации](symbols-0851.md#sym-850354)

<a id="sym-850362"></a>

## SAvaTransitionStateView::GetSelectorIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionStateView.h, строка 23 · prototype

```
const FSlateBrush * SAvaTransitionStateView::GetSelectorIcon() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850355)

<a id="sym-850363"></a>

## SAvaTransitionStateView::GetSelectorTooltip

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionStateView.h, строка 25 · prototype

```
FText SAvaTransitionStateView::GetSelectorTooltip() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850356)

<a id="sym-850364"></a>

## SAvaTransitionStateView::GetActiveStateColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionStateView.h, строка 27 · prototype

```
FSlateColor SAvaTransitionStateView::GetActiveStateColor() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850357)

<a id="sym-850365"></a>

## SAvaTransitionStateView::GetStateBreakpointVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionStateView.h, строка 29 · prototype

```
EVisibility SAvaTransitionStateView::GetStateBreakpointVisibility() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850358)

<a id="sym-850366"></a>

## SAvaTransitionTreeDetails::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionTreeDetails.cpp, строка 12 · function

```
void SAvaTransitionTreeDetails::Construct(const FArguments & InArgs,const TSharedRef<FAvaTransitionEditorViewModel> & InEditorViewModel)
```

AST · строки 12–42

```
14 Записывает в EditorViewModelWeak значение InEditorViewModel
16 Объявляет — TSharedRef<FAvaTransitionViewModelSharedData> SharedData = InEditorViewModel->GetSharedData();
18 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
20 Объявляет — FDetailsViewArgs DetailsViewArgs;
21 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
23 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
25 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UStateTreeEditorData::StaticClass() , FOnGetDetailCustomizationInstance::CreateStatic(&FAvaTransitionTreeEditorDataCustomization::MakeInstance, SharedData->AsWeak()))
29 Если (SharedData->IsReadOnly())
31   Вызывает DetailsView->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateLambda([]{ return false; }))
34 Операция — ChildSlot [ DetailsView.ToSharedRef() ]
39 Вызывает Refresh()
41 Записывает в OnRefreshHandle значение InEditorViewModel->GetOnPostRefresh().AddSP(this, &SAvaTransitionTreeDetails::Refresh)
```

<a id="sym-850367"></a>

## SAvaTransitionTreeDetails::Construct::__anon7037aa6d0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionTreeDetails.cpp, строка 31 · function

```
SAvaTransitionTreeDetails::Construct::__anon7037aa6d0102
```

Лямбда AST · строки 31–31

```
31 Захват лямбды — []
31 Возвращает false
```

<a id="sym-850368"></a>

## SAvaTransitionTreeDetails::~SAvaTransitionTreeDetails

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionTreeDetails.cpp, строка 44 · function

```
SAvaTransitionTreeDetails::~SAvaTransitionTreeDetails()
```

AST · строки 44–51

```
46 Если (TSharedPtr<FAvaTransitionEditorViewModel> EditorViewModel = EditorViewModelWeak.Pin())
48   Вызывает EditorViewModel->GetOnPostRefresh().Remove(OnRefreshHandle)
49   Вызывает OnRefreshHandle.Reset()
```

<a id="sym-850369"></a>

## SAvaTransitionTreeDetails::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionTreeDetails.cpp, строка 53 · function

```
void SAvaTransitionTreeDetails::Refresh()
```

AST · строки 53–69

```
55 Объявляет — TSharedPtr<FAvaTransitionEditorViewModel> EditorViewModel = EditorViewModelWeak.Pin();
56 Если (!EditorViewModel.IsValid())
58   Завершает вызов без значения
61 Объявляет — UAvaTransitionTreeEditorData* EditorData = EditorViewModel->GetEditorData();
62 Если (!EditorData)
64   Завершает вызов без значения
67 Вызывает check(DetailsView.IsValid())
68 Вызывает DetailsView->SetObject(EditorData, /*bForceRefresh*/true)
```

<a id="sym-850370"></a>

## SAvaTransitionTreeDetails::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionTreeDetails.h, строка 13 · function

```
SAvaTransitionTreeDetails::SLATE_BEGIN_ARGS(SAvaTransitionTreeDetails)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-850371"></a>

## SAvaTransitionTreeDetails::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionTreeDetails.h, строка 14 · prototype

```
SAvaTransitionTreeDetails::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-850372"></a>

## SAvaTransitionTreeDetails::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionTreeDetails.h, строка 21 · prototype

```
void SAvaTransitionTreeDetails::Refresh()
```

[Разбор связанной реализации](symbols-0851.md#sym-850369)

<a id="sym-850373"></a>

## SAvaTransitionTreeView::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionTreeView.cpp, строка 13 · function

```
void SAvaTransitionTreeView::Construct(const FArguments & InArgs,const TSharedRef<FAvaTransitionEditorViewModel> & InEditorViewModel)
```

AST · строки 13–37

```
15 Записывает в EditorViewModelWeak значение InEditorViewModel
17 Записывает в VerticalScrollbar значение SNew(SScrollBar) .Orientation(Orient_Vertical) .PreventThrottling(true)
21 Операция — ChildSlot [ SAssignNew(TreeView, STreeView<TSharedPtr<FAvaTransitionViewModel>>) .TreeItemsSource(&TopLevelItems) .OnGetChildren(this, &SAvaTransitionTreeView::OnGetChildren) .OnGenerateRow(this, &SAvaTransitionTreeView::OnGenerateRow) .OnSelectionChanged(this, &SAvaTransitionTreeView::OnSelectionChanged) .OnExpansionChanged(this, &SAvaTransitionTreeView::OnExpansionChanged) .OnSetExpansionRecursive(this, &SAvaTransitionTreeView::OnSetExpansionRecursive) .OnContextMenuOpening(this, &SAvaTransitionTreeView::OnContextMenuOpening) .SelectionMode(ESelectionMode::Multi) .ExternalScrollbar(VerticalScrollbar) ]
35 Вызывает InEditorViewModel->GetSelection()->OnSelectionChanged().AddSP(this, &SAvaTransitionTreeView::SetSelectedItems)
36 Вызывает Refresh()
```

<a id="sym-850374"></a>

## SAvaTransitionTreeView::~SAvaTransitionTreeView

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionTreeView.cpp, строка 39 · function

```
SAvaTransitionTreeView::~SAvaTransitionTreeView()
```

AST · строки 39–45

```
41 Если (TSharedPtr<FAvaTransitionEditorViewModel> EditorViewModel = EditorViewModelWeak.Pin())
43   Вызывает EditorViewModel->GetSelection()->OnSelectionChanged().RemoveAll(this)
```

<a id="sym-850375"></a>

## SAvaTransitionTreeView::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionTreeView.cpp, строка 47 · function

```
void SAvaTransitionTreeView::Refresh()
```

AST · строки 47–70

```
49 Объявляет — TSharedPtr<FAvaTransitionEditorViewModel> EditorViewModel = EditorViewModelWeak.Pin();
50 Если (!EditorViewModel.IsValid())
52   Завершает вызов без значения
55 Вызывает OnGetChildren(EditorViewModel, TopLevelItems)
57 Вызывает SetSelectedItems(EditorViewModel->GetSelection()->GetSelectedItems())
59 Вызывает UE::AvaTransitionEditor::ForEachChildOfType<IAvaTransitionTreeRowExtension>(*EditorViewModel, [this](const TAvaTransitionCastedViewModel<IAvaTransitionTreeRowExtension>& InViewModel, EAvaTransitionIterationResult&) { TreeView->SetItemExpansion(InViewModel.Base, InViewModel.Casted->IsExpanded()); } , /*bInRecurse*/true)
66 Если (TreeView.IsValid())
68   Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-850376"></a>

## SAvaTransitionTreeView::Refresh::__anone95ba2620102

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionTreeView.cpp, строка 61 · function

```
SAvaTransitionTreeView::Refresh::__anone95ba2620102(const TAvaTransitionCastedViewModel<IAvaTransitionTreeRowExtension>& InViewModel, EAvaTransitionIterationResult&)
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — [this]
62 Вызывает TreeView->SetItemExpansion(InViewModel.Base, InViewModel.Casted->IsExpanded())
```

<a id="sym-850377"></a>

## SAvaTransitionTreeView::SetSelectedItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionTreeView.cpp, строка 72 · function

```
void SAvaTransitionTreeView::SetSelectedItems(TConstArrayView<TSharedRef<FAvaTransitionViewModel>> InSelectedItems)
```

AST · строки 72–85

```
74 Если (bSyncingSelection)
76   Завершает вызов без значения
79 Если (TreeView.IsValid())
81   Объявляет — TArray<TSharedPtr<FAvaTransitionViewModel>> SelectedItems;
82   Вызывает SelectedItems.Append(InSelectedItems)
83   Вызывает TreeView->SetItemSelection(SelectedItems, /*bSelected*/true)
```

<a id="sym-850378"></a>

## SAvaTransitionTreeView::OnGetChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionTreeView.cpp, строка 87 · function

```
void SAvaTransitionTreeView::OnGetChildren(TSharedPtr<FAvaTransitionViewModel> InItem,TArray<TSharedPtr<FAvaTransitionViewModel>> & OutChildren)
```

AST · строки 87–106

```
89 Если (!InItem.IsValid())
91   Вызывает OutChildren.Reset()
92   Завершает вызов без значения
95 Вызывает OutChildren.Reset(InItem->GetChildren().Num())
98 Вызывает UE::AvaTransitionEditor::ForEachChildOfType<IAvaTransitionTreeRowExtension>(*InItem, [&OutChildren](const TAvaTransitionCastedViewModel<IAvaTransitionTreeRowExtension>& InViewModel, EAvaTransitionIterationResult&) { if (InViewModel.Casted->CanGenerateRow()) { OutChildren.Add(InViewModel.Base); } })
```

<a id="sym-850379"></a>

## SAvaTransitionTreeView::OnGetChildren::__anone95ba2620202

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionTreeView.cpp, строка 100 · function

```
SAvaTransitionTreeView::OnGetChildren::__anone95ba2620202(const TAvaTransitionCastedViewModel<IAvaTransitionTreeRowExtension>& InViewModel, EAvaTransitionIterationResult&)
```

Лямбда AST · строки 100–105

```
99 Захват лямбды — [&OutChildren]
101 Если (InViewModel.Casted->CanGenerateRow())
103   Вызывает OutChildren.Add(InViewModel.Base)
```

<a id="sym-850380"></a>

## SAvaTransitionTreeView::OnGenerateRow

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionTreeView.cpp, строка 108 · function

```
TSharedRef<ITableRow> SAvaTransitionTreeView::OnGenerateRow(TSharedPtr<FAvaTransitionViewModel> InItem,const TSharedRef<STableViewBase> & InOwningTableView)
```

AST · строки 108–115

```
111 Вызывает check(InItem.IsValid())
112 Объявляет — IAvaTransitionTreeRowExtension* TreeRowExtension = InItem->CastTo<IAvaTransitionTreeRowExtension>();
113 Вызывает check(TreeRowExtension)
114 Возвращает TreeRowExtension->GenerateRow(InOwningTableView)
```

<a id="sym-850381"></a>

## SAvaTransitionTreeView::OnSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionTreeView.cpp, строка 117 · function

```
void SAvaTransitionTreeView::OnSelectionChanged(TSharedPtr<FAvaTransitionViewModel> InItem,ESelectInfo::Type InSelectInfo)
```

AST · строки 117–130

```
119 Объявляет — TSharedPtr<FAvaTransitionEditorViewModel> EditorViewModel = EditorViewModelWeak.Pin();
120 Если (!EditorViewModel)
122   Завершает вызов без значения
125 Вызывает check(TreeView.IsValid())
126 Объявляет — TArray<TSharedPtr<FAvaTransitionViewModel>> SelectedItems = TreeView->GetSelectedItems();
128 Объявляет — TGuardValue<bool> SyncSelectionGuard(bSyncingSelection, true);
129 Вызывает EditorViewModel->GetSelection()->SetSelectedItems(SelectedItems)
```

<a id="sym-850382"></a>

## SAvaTransitionTreeView::OnExpansionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionTreeView.cpp, строка 132 · function

```
void SAvaTransitionTreeView::OnExpansionChanged(TSharedPtr<FAvaTransitionViewModel> InItem,bool bIsExpanded)
```

AST · строки 132–140

```
134 Если (InItem.IsValid())
136   Объявляет — IAvaTransitionTreeRowExtension* TreeRowExtension = InItem->CastTo<IAvaTransitionTreeRowExtension>();
137   Вызывает check(TreeRowExtension)
138   Вызывает TreeRowExtension->SetExpanded(bIsExpanded)
```

<a id="sym-850383"></a>

## SAvaTransitionTreeView::OnSetExpansionRecursive

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionTreeView.cpp, строка 142 · function

```
void SAvaTransitionTreeView::OnSetExpansionRecursive(TSharedPtr<FAvaTransitionViewModel> InItem,bool bInShouldExpand)
```

AST · строки 142–159

```
144 Если (!InItem.IsValid())
146   Завершает вызов без значения
149 Объявляет — IAvaTransitionTreeRowExtension* TreeRowExtension = InItem->CastTo<IAvaTransitionTreeRowExtension>();
150 Вызывает check(TreeRowExtension)
151 Вызывает TreeRowExtension->SetExpanded(bInShouldExpand)
154 Вызывает UE::AvaTransitionEditor::ForEachChildOfType<IAvaTransitionTreeRowExtension>(*InItem, [bInShouldExpand](const TAvaTransitionCastedViewModel<IAvaTransitionTreeRowExtension>& InViewModel, EAvaTransitionIterationResult&) { InViewModel.Casted->SetExpanded(bInShouldExpand); })
```

<a id="sym-850384"></a>

## SAvaTransitionTreeView::OnSetExpansionRecursive::__anone95ba2620302

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionTreeView.cpp, строка 156 · function

```
SAvaTransitionTreeView::OnSetExpansionRecursive::__anone95ba2620302(const TAvaTransitionCastedViewModel<IAvaTransitionTreeRowExtension>& InViewModel, EAvaTransitionIterationResult&)
```

Лямбда AST · строки 156–158

```
155 Захват лямбды — [bInShouldExpand]
157 Вызывает InViewModel.Casted->SetExpanded(bInShouldExpand)
```

<a id="sym-850385"></a>

## SAvaTransitionTreeView::OnContextMenuOpening

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionTreeView.cpp, строка 161 · function

```
TSharedPtr<SWidget> SAvaTransitionTreeView::OnContextMenuOpening()
```

AST · строки 161–168

```
163 Если (TSharedPtr<FAvaTransitionEditorViewModel> EditorViewModel = EditorViewModelWeak.Pin())
165   Возвращает EditorViewModel->GetContextMenu()->GenerateTreeContextMenuWidget()
167 Возвращает nullptr
```

<a id="sym-850386"></a>

## SAvaTransitionTreeView::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionTreeView.h, строка 18 · function

```
SAvaTransitionTreeView::SLATE_BEGIN_ARGS(SAvaTransitionTreeView)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-850387"></a>

## SAvaTransitionTreeView::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionTreeView.h, строка 19 · prototype

```
SAvaTransitionTreeView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-850388"></a>

## SAvaTransitionTreeView::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionTreeView.h, строка 25 · prototype

```
void SAvaTransitionTreeView::Refresh()
```

[Разбор связанной реализации](symbols-0851.md#sym-850375)

<a id="sym-850389"></a>

## SAvaTransitionTreeView::SetSelectedItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionTreeView.h, строка 27 · prototype

```
void SAvaTransitionTreeView::SetSelectedItems(TConstArrayView<TSharedRef<FAvaTransitionViewModel>> InSelectedItems)
```

[Разбор связанной реализации](symbols-0851.md#sym-850377)

<a id="sym-850390"></a>

## SAvaTransitionTreeView::GetVerticalScrollbar

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionTreeView.h, строка 29 · function

```
TSharedRef<SScrollBar> SAvaTransitionTreeView::GetVerticalScrollbar() const
```

Возвращает результат VerticalScrollbar.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает VerticalScrollbar.ToSharedRef()
```

<a id="sym-850391"></a>

## SAvaTransitionTreeView::OnGetChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionTreeView.h, строка 35 · prototype

```
void SAvaTransitionTreeView::OnGetChildren(TSharedPtr<FAvaTransitionViewModel> InItem,TArray<TSharedPtr<FAvaTransitionViewModel>> & OutChildren)
```

[Разбор связанной реализации](symbols-0851.md#sym-850378)

<a id="sym-850392"></a>

## SAvaTransitionTreeView::OnGenerateRow

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionTreeView.h, строка 37 · prototype

```
TSharedRef<ITableRow> SAvaTransitionTreeView::OnGenerateRow(TSharedPtr<FAvaTransitionViewModel> InItem,const TSharedRef<STableViewBase> & InOwningTableView)
```

[Разбор связанной реализации](symbols-0851.md#sym-850380)

<a id="sym-850393"></a>

## SAvaTransitionTreeView::OnSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionTreeView.h, строка 39 · prototype

```
void SAvaTransitionTreeView::OnSelectionChanged(TSharedPtr<FAvaTransitionViewModel> InItem,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0851.md#sym-850381)

<a id="sym-850394"></a>

## SAvaTransitionTreeView::OnExpansionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionTreeView.h, строка 41 · prototype

```
void SAvaTransitionTreeView::OnExpansionChanged(TSharedPtr<FAvaTransitionViewModel> InItem,bool bIsExpanded)
```

[Разбор связанной реализации](symbols-0851.md#sym-850382)

<a id="sym-850395"></a>

## SAvaTransitionTreeView::OnSetExpansionRecursive

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionTreeView.h, строка 43 · prototype

```
void SAvaTransitionTreeView::OnSetExpansionRecursive(TSharedPtr<FAvaTransitionViewModel> InItem,bool bInShouldExpand)
```

[Разбор связанной реализации](symbols-0851.md#sym-850383)

<a id="sym-850396"></a>

## SAvaTransitionTreeView::OnContextMenuOpening

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Private/Views/SAvaTransitionTreeView.h, строка 45 · prototype

```
TSharedPtr<SWidget> SAvaTransitionTreeView::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-0851.md#sym-850385)

<a id="sym-850397"></a>

## UAvaTransitionTreeEditorData::UAvaTransitionTreeEditorData

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Public/AvaTransitionTreeEditorData.h, строка 30 · prototype

```
UAvaTransitionTreeEditorData::UAvaTransitionTreeEditorData()
```

[Разбор связанной реализации](symbols-0850.md#sym-849699)

<a id="sym-850398"></a>

## UAvaTransitionTreeEditorData::CreateState

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Public/AvaTransitionTreeEditorData.h, строка 32 · prototype

```
UE_API UStateTreeState & UAvaTransitionTreeEditorData::CreateState(const UStateTreeState & InSiblingState,bool bInAfter)
```

[Разбор связанной реализации](symbols-0850.md#sym-849700)

<a id="sym-850399"></a>

## UAvaTransitionTreeEditorData::Compare

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Public/AvaTransitionTreeEditorData.h, строка 35 · prototype

```
UE_API bool UAvaTransitionTreeEditorData::Compare(const UAvaTransitionTreeEditorData * InEditorData) const
```

[Разбор связанной реализации](symbols-0850.md#sym-849701)

Комментарий исходника

```
Returns true if this has the same data as the given editor data
```

<a id="sym-850400"></a>

## UAvaTransitionTreeEditorData::GetTransitionLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Public/AvaTransitionTreeEditorData.h, строка 38 · prototype

```
UE_API FAvaTagHandle UAvaTransitionTreeEditorData::GetTransitionLayer() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849702)

<a id="sym-850401"></a>

## UAvaTransitionTreeEditorData::SetTransitionLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Public/AvaTransitionTreeEditorData.h, строка 41 · prototype

```
UE_API void UAvaTransitionTreeEditorData::SetTransitionLayer(const FAvaTagHandle & InTransitionLayer)
```

[Разбор связанной реализации](symbols-0850.md#sym-849703)

<a id="sym-850402"></a>

## UAvaTransitionTreeEditorData::GetTransitionLayerPropertyName

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Public/AvaTransitionTreeEditorData.h, строка 44 · prototype

```
UE_API FName UAvaTransitionTreeEditorData::GetTransitionLayerPropertyName()
```

[Разбор связанной реализации](symbols-0850.md#sym-849704)

<a id="sym-850403"></a>

## UAvaTransitionTreeEditorData::FindStateMetadata

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Public/AvaTransitionTreeEditorData.h, строка 46 · function

```
const FAvaTransitionStateMetadata * UAvaTransitionTreeEditorData::FindStateMetadata(const FGuid & InStateId) const
```

Возвращает результат StateMetadata.Find с аргументами InStateId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает StateMetadata.Find(InStateId)
```

<a id="sym-850404"></a>

## UAvaTransitionTreeEditorData::FindOrAddStateMetadata

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Public/AvaTransitionTreeEditorData.h, строка 51 · function

```
FAvaTransitionStateMetadata & UAvaTransitionTreeEditorData::FindOrAddStateMetadata(const FGuid & InStateId)
```

Возвращает результат StateMetadata.FindOrAdd с аргументами InStateId. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 51–54

```
53 Возвращает StateMetadata.FindOrAdd(InStateId)
```

<a id="sym-850405"></a>

## UAvaTransitionTreeEditorData::GetOnTreeRequestRefresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Public/AvaTransitionTreeEditorData.h, строка 56 · function

```
FSimpleMulticastDelegate & UAvaTransitionTreeEditorData::GetOnTreeRequestRefresh()
```

Границы Ctags · строки 56–59

```
58 Возвращает OnTreeRequestRefresh
```

<a id="sym-850406"></a>

## IAvaTransitionEditorModule::IsLoaded

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Public/IAvaTransitionEditorModule.h, строка 18 · function

```
bool IAvaTransitionEditorModule::IsLoaded()
```

AST · строки 18–21

```
20 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-850407"></a>

## IAvaTransitionEditorModule::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Public/IAvaTransitionEditorModule.h, строка 23 · function

```
IAvaTransitionEditorModule & IAvaTransitionEditorModule::Get()
```

Границы Ctags · строки 23–26

```
25 Возвращает FModuleManager::Get().LoadModuleChecked<IAvaTransitionEditorModule>(ModuleName)
```

<a id="sym-850408"></a>

## IAvaTransitionEditorModule::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Public/IAvaTransitionEditorModule.h, строка 28 · prototype

```
IAvaTransitionEditorModule::DECLARE_DELEGATE_OneParam(FOnBuildDefaultTransitionTree,UAvaTransitionTreeEditorData &)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBuildDefaultTransitionTree,UAvaTransitionTreeEditorData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-850409"></a>

## IAvaTransitionEditorModule::GetOnBuildDefaultTransitionTree

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Public/IAvaTransitionEditorModule.h, строка 30 · prototype

```
FOnBuildDefaultTransitionTree & IAvaTransitionEditorModule::GetOnBuildDefaultTransitionTree()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-850410"></a>

## IAvaTransitionEditorModule::GenerateTransitionTreeOptionsMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Public/IAvaTransitionEditorModule.h, строка 32 · prototype

```
void IAvaTransitionEditorModule::GenerateTransitionTreeOptionsMenu(UToolMenu * InMenu,IAvaTransitionBehavior * InTransitionBehavior)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-850411"></a>

## UAvaTransitionEditorSettings::UAvaTransitionEditorSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Public/Settings/AvaTransitionEditorSettings.h, строка 20 · prototype

```
UAvaTransitionEditorSettings::UAvaTransitionEditorSettings()
```

[Разбор связанной реализации](symbols-0850.md#sym-849925)

<a id="sym-850412"></a>

## UAvaTransitionEditorSettings::LoadDefaultTemplateEditorData

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Public/Settings/AvaTransitionEditorSettings.h, строка 22 · prototype

```
UAvaTransitionTreeEditorData * UAvaTransitionEditorSettings::LoadDefaultTemplateEditorData() const
```

[Разбор связанной реализации](symbols-0850.md#sym-849926)

<a id="sym-850413"></a>

## UAvaTransitionEditorSettings::ShouldCreateTransitionLogicDefaultScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Public/Settings/AvaTransitionEditorSettings.h, строка 24 · function

```
bool UAvaTransitionEditorSettings::ShouldCreateTransitionLogicDefaultScene() const
```

AST · строки 24–27

```
26 Возвращает bCreateTransitionLogicDefaultScene
```

<a id="sym-850414"></a>

## UAvaTransitionEditorSettings::ToggleCreateTransitionLogicDefaultScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheTransitionEditor/Public/Settings/AvaTransitionEditorSettings.h, строка 29 · prototype

```
UE_API void UAvaTransitionEditorSettings::ToggleCreateTransitionLogicDefaultScene()
```

[Разбор связанной реализации](symbols-0850.md#sym-849927)

<a id="sym-850415"></a>

## UE::AvaEditor::Private::GetActorLocalBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaScreenAlignmentActorInfo.cpp, строка 15 · function

```
FBox UE::AvaEditor::Private::GetActorLocalBounds(AActor & InActor,EAvaAlignmentSizeMode InActorSizeMode)
```

AST · строки 15–82

```
17 Если (UWorld* World = InActor.GetWorld())
19   Если (UAvaBoundsProviderSubsystem* BoundsSubsystem = World->GetSubsystem<UAvaBoundsProviderSubsystem>())
21     Выбор ветви — switch (InActorSizeMode)
23       Ветка EAvaAlignmentSizeMode::Self
24         Возвращает BoundsSubsystem->GetActorLocalBounds(&InActor)
26       Ветка EAvaAlignmentSizeMode::SelfAndChildren
27         Возвращает BoundsSubsystem->GetActorAndChildrenLocalBounds(&InActor)
32 Объявляет — constexpr bool bIncludeActorsFromChildren = false;
33 Объявляет — constexpr bool bMustBeRegistered = false;
35 Объявляет — FBox ActorBounds = FAvaActorUtils::GetActorLocalBoundingBox( &InActor, bIncludeActorsFromChildren, bMustBeRegistered );
41 Если (ActorBounds.IsValid)
43   Если (InActorSizeMode == EAvaAlignmentSizeMode::SelfAndChildren)
45     Объявляет — const FTransform WorldToActor = InActor.GetActorTransform().Inverse();
47     Объявляет — FVector Vertices[8];
49     Объявляет — TArray<AActor*> ChildActors;
50     Вызывает InActor.GetAttachedActors(ChildActors, false, true)
52     Перебор — for (AActor* ChildActor : ChildActors)
54       Объявляет — const FBox ChildBounds = FAvaActorUtils::GetActorLocalBoundingBox( ChildActor, bIncludeActorsFromChildren, bMustBeRegistered );
60       Если (!ChildBounds.IsValid)
62         Переходит к следующей итерации — continue;
65       Объявляет — const FTransform ChildActorToWorld = ChildActor->GetActorTransform();
66       Объявляет — const FOrientedBox ChildOrientedBounds = FAvaActorUtils::MakeOrientedBox(ChildBounds, ChildActorToWorld);
68       Вызывает ChildOrientedBounds.CalcVertices(Vertices)
70       Цикл — for (int32 Index = 0; Index < 8; ++Index)
72         Объявляет — const FVector ChildActorWorldVertex = ChildActorToWorld.TransformPosition(Vertices[Index]);
73         Объявляет — const FVector LocalActorVertex = WorldToActor.TransformPosition(ChildActorWorldVertex);
75         Обновляет ActorBounds операцией += с LocalActorVertex
81 Возвращает ActorBounds
```

<a id="sym-850416"></a>

## FAvaScreenAlignmentActorInfo::Create

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaScreenAlignmentActorInfo.cpp, строка 85 · function

```
FAvaScreenAlignmentActorInfo FAvaScreenAlignmentActorInfo::Create(const TSharedRef<IAvaViewportWorldCoordinateConverter> & InCoordinateConverter,AActor & InActor,EAvaAlignmentSizeMode InActorSizeMode)
```

AST · строки 85–252

```
88 Объявляет — struct { TBounds<double, FCoordinateSpace::World> ActorLocal; TBounds<double, FCoordinateSpace::World> World; TBounds<double, FCoordinateSpace::World> CameraLocal; TBounds<float, FCoordinateSpace::Screen> Screen; } Values;
96 Объявляет — auto CreateInfo = [&Values, InActorPtr = &InActor]() -> FAvaScreenAlignmentActorInfo { return { InActorPtr, Values.ActorLocal, Values.World, Values.CameraLocal, Values.Screen }; };
107 Объявляет — const USceneComponent* ActorRoot = InActor.GetRootComponent();
109 Если (!ActorRoot)
111   Возвращает CreateInfo()
114 Объявляет — const FBox ActorLocalBoundingBox = UE::AvaEditor::Private::GetActorLocalBounds(InActor, InActorSizeMode);
116 Если (!ActorLocalBoundingBox.IsValid)
118   Возвращает CreateInfo()
122 Объявляет — const bool bIs3D = !FMath::IsNearlyEqual(ActorLocalBoundingBox.Min.X, ActorLocalBoundingBox.Max.X);
123 Объявляет — const int32 VertexCount = bIs3D ? 8 : 4;
125 Записывает в Values.ActorLocal.ToWorld значение ActorRoot->GetComponentTransform()
126 Записывает в Values.ActorLocal.FromWorld значение Values.ActorLocal.ToWorld.Inverse()
127 Записывает в Values.ActorLocal.Location значение FVector::ZeroVector
129 Вызывает Values.ActorLocal.Vertices.Reserve(bIs3D ? 8 : 4)
131 Вызывает Values.ActorLocal.Vertices.Add({ActorLocalBoundingBox.Min.X, ActorLocalBoundingBox.Min.Y, ActorLocalBoundingBox.Min.Z})
132 Вызывает Values.ActorLocal.Vertices.Add({ActorLocalBoundingBox.Min.X, ActorLocalBoundingBox.Min.Y, ActorLocalBoundingBox.Max.Z})
133 Вызывает Values.ActorLocal.Vertices.Add({ActorLocalBoundingBox.Min.X, ActorLocalBoundingBox.Max.Y, ActorLocalBoundingBox.Min.Z})
134 Вызывает Values.ActorLocal.Vertices.Add({ActorLocalBoundingBox.Min.X, ActorLocalBoundingBox.Max.Y, ActorLocalBoundingBox.Max.Z})
136 Если (bIs3D)
138   Вызывает Values.ActorLocal.Vertices.Add({ActorLocalBoundingBox.Max.X, ActorLocalBoundingBox.Min.Y, ActorLocalBoundingBox.Min.Z})
139   Вызывает Values.ActorLocal.Vertices.Add({ActorLocalBoundingBox.Max.X, ActorLocalBoundingBox.Min.Y, ActorLocalBoundingBox.Max.Z})
140   Вызывает Values.ActorLocal.Vertices.Add({ActorLocalBoundingBox.Max.X, ActorLocalBoundingBox.Max.Y, ActorLocalBoundingBox.Min.Z})
141   Вызывает Values.ActorLocal.Vertices.Add({ActorLocalBoundingBox.Max.X, ActorLocalBoundingBox.Max.Y, ActorLocalBoundingBox.Max.Z})
144 Объявляет — FVector MinD = Values.ActorLocal.Vertices[0];
145 Объявляет — FVector MaxD = Values.ActorLocal.Vertices[0];
147 Цикл — for (int32 Index = 1; Index < VertexCount; ++Index)
149   Записывает в MinD.X значение FMath::Min(MinD.X, Values.ActorLocal.Vertices[Index].X)
150   Записывает в MinD.Y значение FMath::Min(MinD.Y, Values.ActorLocal.Vertices[Index].Y)
151   Записывает в MinD.Z значение FMath::Min(MinD.Z, Values.ActorLocal.Vertices[Index].Z)
152   Записывает в MaxD.X значение FMath::Max(MaxD.X, Values.ActorLocal.Vertices[Index].X)
153   Записывает в MaxD.Y значение FMath::Max(MaxD.Y, Values.ActorLocal.Vertices[Index].Y)
154   Записывает в MaxD.Z значение FMath::Max(MaxD.Z, Values.ActorLocal.Vertices[Index].Z)
157 Записывает в Values.ActorLocal.Center значение FVector::ZeroVector
158 Записывает в Values.ActorLocal.Extent значение (MaxD * 0.5) - (MinD * 0.5)
161 Записывает в Values.World.ToWorld значение FTransform::Identity
162 Записывает в Values.World.FromWorld значение FTransform::Identity
163 Записывает в Values.World.Location значение Values.ActorLocal.ToWorld.GetLocation()
164 Записывает в Values.World.Extent значение Values.ActorLocal.Extent * Values.ActorLocal.ToWorld.GetScale3D()
166 Вызывает Values.World.Vertices.Reserve(VertexCount)
168 Перебор — for (const FVector& Vertex : Values.ActorLocal.Vertices)
170   Вызывает Values.World.Vertices.Add(Values.ActorLocal.ToWorld.TransformPosition(Vertex))
173 Записывает в MinD значение Values.World.Vertices[0]
174 Записывает в MaxD значение Values.World.Vertices[0]
176 Цикл — for (int32 Index = 1; Index < VertexCount; ++Index)
178   Записывает в MinD.X значение FMath::Min(MinD.X, Values.World.Vertices[Index].X)
179   Записывает в MinD.Y значение FMath::Min(MinD.Y, Values.World.Vertices[Index].Y)
180   Записывает в MinD.Z значение FMath::Min(MinD.Z, Values.World.Vertices[Index].Z)
181   Записывает в MaxD.X значение FMath::Max(MaxD.X, Values.World.Vertices[Index].X)
182   Записывает в MaxD.Y значение FMath::Max(MaxD.Y, Values.World.Vertices[Index].Y)
183   Записывает в MaxD.Z значение FMath::Max(MaxD.Z, Values.World.Vertices[Index].Z)
186 Записывает в Values.World.Center значение (MaxD * 0.5) + (MinD * 0.5)
189 Записывает в Values.CameraLocal.ToWorld значение InCoordinateConverter->GetViewportViewTransform()
190 Записывает в Values.CameraLocal.FromWorld значение Values.CameraLocal.ToWorld.Inverse()
191 Записывает в Values.CameraLocal.Location значение Values.CameraLocal.FromWorld.TransformPosition(Values.World.Location)
193 Вызывает Values.CameraLocal.Vertices.Reserve(VertexCount)
195 Перебор — for (const FVector& Vertex : Values.World.Vertices)
197   Вызывает Values.CameraLocal.Vertices.Add(Values.CameraLocal.FromWorld.TransformPositionNoScale(Vertex))
200 Записывает в MinD значение Values.CameraLocal.Vertices[0]
201 Записывает в MaxD значение Values.CameraLocal.Vertices[0]
203 Цикл — for (int32 Index = 1; Index < VertexCount; ++Index)
205   Записывает в MinD.X значение FMath::Min(MinD.X, Values.CameraLocal.Vertices[Index].X)
206   Записывает в MinD.Y значение FMath::Min(MinD.Y, Values.CameraLocal.Vertices[Index].Y)
207   Записывает в MinD.Z значение FMath::Min(MinD.Z, Values.CameraLocal.Vertices[Index].Z)
208   Записывает в MaxD.X значение FMath::Max(MaxD.X, Values.CameraLocal.Vertices[Index].X)
209   Записывает в MaxD.Y значение FMath::Max(MaxD.Y, Values.CameraLocal.Vertices[Index].Y)
210   Записывает в MaxD.Z значение FMath::Max(MaxD.Z, Values.CameraLocal.Vertices[Index].Z)
213 Записывает в Values.CameraLocal.Center значение (MaxD * 0.5) + (MinD * 0.5)
214 Записывает в Values.CameraLocal.Extent значение Values.World.Extent
217 Записывает в Values.Screen.ToWorld значение static_cast<UE::Math::TTransform<float>>(Values.CameraLocal.ToWorld)
218 Записывает в Values.Screen.FromWorld значение static_cast<UE::Math::TTransform<float>>(Values.CameraLocal.FromWorld)
220 Объявляет — FVector2f ScreenCoordinate = FVector2f::ZeroVector;
221 Объявляет — double Distance = 0;
223 Вызывает InCoordinateConverter->WorldPositionToViewportPosition(Values.World.Location, ScreenCoordinate, Distance)
225 Записывает в Values.Screen.Location значение {ScreenCoordinate.X, ScreenCoordinate.Y, static_cast<float>(Distance)}
227 Вызывает Values.Screen.Vertices.Reserve(VertexCount)
229 Перебор — for (const FVector& Vertex : Values.World.Vertices)
231   Вызывает InCoordinateConverter->WorldPositionToViewportPosition(Vertex, ScreenCoordinate, Distance)
232   Вызывает Values.Screen.Vertices.Add({ScreenCoordinate.X, ScreenCoordinate.Y, static_cast<float>(Distance)})
235 Объявляет — FVector3f MinF = Values.Screen.Vertices[0];
236 Объявляет — FVector3f MaxF = Values.Screen.Vertices[0];
238 Цикл — for (int32 Index = 1; Index < VertexCount; ++Index)
240   Записывает в MinF.X значение FMath::Min(MinF.X, Values.Screen.Vertices[Index].X)
241   Записывает в MinF.Y значение FMath::Min(MinF.Y, Values.Screen.Vertices[Index].Y)
242   Записывает в MinF.Z значение FMath::Min(MinF.Z, Values.Screen.Vertices[Index].Z)
243   Записывает в MaxF.X значение FMath::Max(MaxF.X, Values.Screen.Vertices[Index].X)
244   Записывает в MaxF.Y значение FMath::Max(MaxF.Y, Values.Screen.Vertices[Index].Y)
245   Записывает в MaxF.Z значение FMath::Max(MaxF.Z, Values.Screen.Vertices[Index].Z)
248 Записывает в Values.Screen.Center значение (MaxF * 0.5f) + (MinF * 0.5f)
249 Записывает в Values.Screen.Extent значение Values.Screen.Center - MinF
251 Возвращает CreateInfo()
```

<a id="sym-850417"></a>

## FAvaScreenAlignmentActorInfo::Create::__anonecb2eb0e0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaScreenAlignmentActorInfo.cpp, строка 97 · function

```
FAvaScreenAlignmentActorInfo FAvaScreenAlignmentActorInfo::Create::__anonecb2eb0e0202()
```

Лямбда AST · строки 97–105

```
96 Захват лямбды — [&Values, InActorPtr = &InActor]
98 Возвращает { InActorPtr, Values.ActorLocal, Values.World, Values.CameraLocal, Values.Screen }
```

<a id="sym-850418"></a>

## FAvaScreenAlignmentActorInfo::GetWorldSpace

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaScreenAlignmentActorInfo.cpp, строка 254 · function

```
const FAvaScreenAlignmentActorInfo::TBounds<double,0> & FAvaScreenAlignmentActorInfo::GetWorldSpace(ESpace InSpace) const
```

Границы Ctags · строки 254–268

```
256 Выбор ветви — switch (InSpace)
258   Ветка ESpace::Actor
259     Возвращает ActorLocal
261   Ветка ESpace::World
262   Ветка default
263     Возвращает World
265   Ветка ESpace::Camera
266     Возвращает CameraLocal
```

<a id="sym-850419"></a>

## FAvaScreenAlignmentActorInfo::TBounds::GetComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaScreenAlignmentActorInfo.h, строка 57 · prototype

```
FRealType FAvaScreenAlignmentActorInfo::TBounds::GetComponent(EAvaHorizontalAlignment InHorizontalAlignment) const
```

[Разбор связанной реализации](symbols-0851.md#sym-850425)

<a id="sym-850420"></a>

## FAvaScreenAlignmentActorInfo::TBounds::GetComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaScreenAlignmentActorInfo.h, строка 59 · prototype

```
FRealType FAvaScreenAlignmentActorInfo::TBounds::GetComponent(EAvaVerticalAlignment InVerticalAlignment) const
```

[Разбор связанной реализации](symbols-0851.md#sym-850426)

<a id="sym-850421"></a>

## FAvaScreenAlignmentActorInfo::TBounds::GetComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaScreenAlignmentActorInfo.h, строка 61 · prototype

```
FRealType FAvaScreenAlignmentActorInfo::TBounds::GetComponent(EAvaDepthAlignment InDepthAlignment) const
```

[Разбор связанной реализации](symbols-0851.md#sym-850427)

<a id="sym-850422"></a>

## FAvaScreenAlignmentActorInfo::TBounds::GetCoordinate

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaScreenAlignmentActorInfo.h, строка 63 · prototype

```
FVectorType FAvaScreenAlignmentActorInfo::TBounds::GetCoordinate(EAvaHorizontalAlignment InHorizontalAlignment,EAvaVerticalAlignment InVerticalAlignment,EAvaDepthAlignment InDepthAlignment) const
```

[Разбор связанной реализации](symbols-0851.md#sym-850428)

<a id="sym-850423"></a>

## FAvaScreenAlignmentActorInfo::Create

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaScreenAlignmentActorInfo.h, строка 67 · prototype

```
FAvaScreenAlignmentActorInfo FAvaScreenAlignmentActorInfo::Create(const TSharedRef<IAvaViewportWorldCoordinateConverter> & InCoordinateConverter,AActor & InActor,EAvaAlignmentSizeMode InActorSizeMode)
```

[Разбор связанной реализации](symbols-0851.md#sym-850416)

<a id="sym-850424"></a>

## FAvaScreenAlignmentActorInfo::GetWorldSpace

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaScreenAlignmentActorInfo.h, строка 81 · prototype

```
const TBounds<double,FCoordinateSpace::World> & FAvaScreenAlignmentActorInfo::GetWorldSpace(ESpace InSpace) const
```

Реализация для этой записи пока не установлена.

<a id="sym-850425"></a>

## FAvaScreenAlignmentActorInfo::TBounds::GetComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaScreenAlignmentActorInfo.h, строка 87 · function

```
FAvaScreenAlignmentActorInfo::TBounds<InRealType,InCoordinateSpace>::FRealType FAvaScreenAlignmentActorInfo::TBounds::GetComponent(EAvaHorizontalAlignment InHorizontalAlignment) const
```

AST · строки 87–121

```
89 Если (CoordinateSpace == FCoordinateSpace::World)
91   Выбор ветви — switch (InHorizontalAlignment)
93     Ветка EAvaHorizontalAlignment::Left
94       Возвращает Center.Y - Extent.Y
96     Ветка EAvaHorizontalAlignment::Right
97       Возвращает Center.Y + Extent.Y
99     Ветка default
100       Возвращает Center.Y
103 Иначе
103   Если (CoordinateSpace == FCoordinateSpace::Screen)
105     Выбор ветви — switch (InHorizontalAlignment)
107       Ветка EAvaHorizontalAlignment::Left
108         Возвращает Center.X - Extent.X
110       Ветка EAvaHorizontalAlignment::Right
111         Возвращает Center.X + Extent.X
113       Ветка default
114         Возвращает Center.X
117   Иначе
119     Возвращает 0
```

<a id="sym-850426"></a>

## FAvaScreenAlignmentActorInfo::TBounds::GetComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaScreenAlignmentActorInfo.h, строка 126 · function

```
FAvaScreenAlignmentActorInfo::TBounds<InRealType,InCoordinateSpace>::FRealType FAvaScreenAlignmentActorInfo::TBounds::GetComponent(EAvaVerticalAlignment InVerticalAlignment) const
```

AST · строки 126–160

```
128 Если (CoordinateSpace == FCoordinateSpace::World)
130   Выбор ветви — switch (InVerticalAlignment)
132     Ветка EAvaVerticalAlignment::Top
133       Возвращает Center.Z + Extent.Z
135     Ветка EAvaVerticalAlignment::Bottom
136       Возвращает Center.Z - Extent.Z
138     Ветка default
139       Возвращает Center.Y
142 Иначе
142   Если (CoordinateSpace == FCoordinateSpace::Screen)
144     Выбор ветви — switch (InVerticalAlignment)
146       Ветка EAvaVerticalAlignment::Top
147         Возвращает Center.Y - Extent.Y
149       Ветка EAvaVerticalAlignment::Bottom
150         Возвращает Center.Y + Extent.Y
152       Ветка default
153         Возвращает Center.Y
156   Иначе
158     Возвращает 0
```

<a id="sym-850427"></a>

## FAvaScreenAlignmentActorInfo::TBounds::GetComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaScreenAlignmentActorInfo.h, строка 165 · function

```
FAvaScreenAlignmentActorInfo::TBounds<InRealType,InCoordinateSpace>::FRealType FAvaScreenAlignmentActorInfo::TBounds::GetComponent(EAvaDepthAlignment InDepthAlignment) const
```

AST · строки 165–199

```
167 Если (CoordinateSpace == FCoordinateSpace::World)
169   Выбор ветви — switch (InDepthAlignment)
171     Ветка EAvaDepthAlignment::Front
172       Возвращает Center.X - Extent.X
174     Ветка EAvaDepthAlignment::Back
175       Возвращает Center.X + Extent.X
177     Ветка default
178       Возвращает Center.X
181 Иначе
181   Если (CoordinateSpace == FCoordinateSpace::Screen)
183     Выбор ветви — switch (InDepthAlignment)
185       Ветка EAvaDepthAlignment::Front
186         Возвращает Center.Z - Extent.Z
188       Ветка EAvaDepthAlignment::Back
189         Возвращает Center.Z + Extent.Z
191       Ветка default
192         Возвращает Center.Z
195   Иначе
197     Возвращает 0
```

<a id="sym-850428"></a>

## FAvaScreenAlignmentActorInfo::TBounds::GetCoordinate

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaScreenAlignmentActorInfo.h, строка 204 · function

```
FAvaScreenAlignmentActorInfo::TBounds<InRealType,InCoordinateSpace>::FVectorType FAvaScreenAlignmentActorInfo::TBounds::GetCoordinate(EAvaHorizontalAlignment InHorizontalAlignment,EAvaVerticalAlignment InVerticalAlignment,EAvaDepthAlignment InDepthAlignment) const
```

AST · строки 204–212

```
207 Возвращает { GetComponent(InHorizontalAlignment), GetComponent(InVerticalAlignment), GetComponent(InDepthAlignment) }
```

<a id="sym-850429"></a>

## UE::AvaViewport::Private::FAvaAxisDetails::FAvaAxisDetails

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaScreenAlignmentUtils.cpp, строка 27 · function

```
UE::AvaViewport::Private::FAvaAxisDetails::FAvaAxisDetails(int32 InIndex,EAxis::Type InAxis,bool bInPositive=true)
```

AST · строки 27–32

```
28 Инициализирует — : Index(InIndex) , Axis(InAxis) , bCodirectional(bInPositive)
31 Пустое тело функции.
```

<a id="sym-850430"></a>

## UE::AvaViewport::Private::FAvaAxisDetails::FAvaAxisDetails

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaScreenAlignmentUtils.cpp, строка 34 · function

```
UE::AvaViewport::Private::FAvaAxisDetails::FAvaAxisDetails(const FAvaViewportAxisMap & InViewportAxisMap,int32 InAxisIndex)
```

AST · строки 34–71

```
36 Выбор ветви — switch (InAxisIndex)
38   Ветка FAvaViewportAxisUtils::WorldAxisIndexList.Horizontal.Index
39     Записывает в Index значение FAvaViewportAxisUtils::WorldAxisIndexList.Horizontal.Index
40     Записывает в Axis значение EAxis::Y
41     Выходит из ближайшего цикла или switch — break;
43   Ветка FAvaViewportAxisUtils::WorldAxisIndexList.Vertical.Index
44     Записывает в Index значение FAvaViewportAxisUtils::WorldAxisIndexList.Vertical.Index
45     Записывает в Axis значение EAxis::Z
46     Выходит из ближайшего цикла или switch — break;
48   Ветка FAvaViewportAxisUtils::WorldAxisIndexList.Depth.Index
49     Записывает в Index значение FAvaViewportAxisUtils::WorldAxisIndexList.Depth.Index
50     Записывает в Axis значение EAxis::X
51     Выходит из ближайшего цикла или switch — break;
53   Ветка default
54     Записывает в Index значение 0
55     Записывает в Axis значение EAxis::None
56     Выходит из ближайшего цикла или switch — break;
59 Если (InAxisIndex == InViewportAxisMap.Horizontal.Index)
61   Записывает в bCodirectional значение InViewportAxisMap.Horizontal.bCodirectional
63 Иначе
63   Если (InAxisIndex == InViewportAxisMap.Vertical.Index)
65     Записывает в bCodirectional значение InViewportAxisMap.Vertical.bCodirectional
67   Иначе
69     Записывает в bCodirectional значение InViewportAxisMap.Depth.bCodirectional
```

<a id="sym-850431"></a>

## UE::AvaViewport::Private::SizeActorToScreen

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaScreenAlignmentUtils.cpp, строка 74 · function

```
void UE::AvaViewport::Private::SizeActorToScreen(const TSharedRef<IAvaViewportWorldCoordinateConverter> & InCoordinateConverter,const FAvaScreenAlignmentActorInfo & InActorInfo,bool bInStretchToFit)
```

AST · строки 74–160

```
77 Если (!IsValid(InActorInfo.Actor))
79   Завершает вызов без значения
82 Объявляет — const FAvaViewportAxisMap ViewportAxisMap = FAvaViewportAxisUtils::CreateViewportAxisMap( InActorInfo.CameraLocal.FromWorld, *InActorInfo.Actor );
87 Объявляет — const FVector ActorScale = InActorInfo.Actor->GetActorScale3D();
89 Если (FMath::IsNearlyZero(ActorScale[ViewportAxisMap.Horizontal.Index]) || FMath::IsNearlyZero(ActorScale[ViewportAxisMap.Vertical.Index]))
92   Завершает вызов без значения
95 Объявляет — const FVector2D CurrentSize = { InActorInfo.CameraLocal.Extent[ViewportAxisMap.Horizontal.Index] * 2.0, InActorInfo.CameraLocal.Extent[ViewportAxisMap.Vertical.Index] * 2.0 };
100 Объявляет — FVector2D TargetSize = InCoordinateConverter->GetFrustumSizeAtDistance(InActorInfo.Screen.Location.Z - InActorInfo.CameraLocal.Extent.X);
102 Если (TargetSize.IsNearlyZero() || TargetSize.Equals(CurrentSize))
104   Завершает вызов без значения
107 Если (CurrentSize.IsNearlyZero() && bInStretchToFit)
110   Записывает в bInStretchToFit значение false
113 Если (!bInStretchToFit)
115   Объявляет — const double CurrentAspectRatio = CurrentSize.X / CurrentSize.Y;
116   Объявляет — const double TargetAspectRatio = TargetSize.X / TargetSize.Y;
118   Если (!FMath::IsNearlyEqual(CurrentAspectRatio, TargetAspectRatio))
120     Если (CurrentAspectRatio > TargetAspectRatio)
122       Записывает в TargetSize.Y значение TargetSize.X / CurrentAspectRatio
124     Иначе
126       Записывает в TargetSize.X значение TargetSize.Y * CurrentAspectRatio
131 Если (AAvaShapeActor* ShapeActor = Cast<AAvaShapeActor>(InActorInfo.Actor))
133   Если (UAvaShapeDynamicMeshBase* DynMesh = ShapeActor->GetDynamicMesh())
135     Если (GUndo)
137       Вызывает DynMesh->Modify()
140     Обновляет TargetSize.X операцией /= с ActorScale[ViewportAxisMap.Horizontal.Index]
141     Обновляет TargetSize.Y операцией /= с ActorScale[ViewportAxisMap.Vertical.Index]
143     Объявляет — FVector MeshSize = DynMesh->GetSize3D();
144     Записывает в MeshSize[ViewportAxisMap.Horizontal.Index] значение TargetSize.X
145     Записывает в MeshSize[ViewportAxisMap.Vertical.Index] значение TargetSize.Y
147     Вызывает DynMesh->SetSize3D(MeshSize)
150 Иначе
152   Объявляет — const FVector LocalSize = InActorInfo.ActorLocal.Extent * 2.0;
154   Объявляет — FVector NewScale = ActorScale;
155   Записывает в NewScale[ViewportAxisMap.Horizontal.Index] значение TargetSize.X / LocalSize[ViewportAxisMap.Horizontal.Index]
156   Записывает в NewScale[ViewportAxisMap.Vertical.Index] значение TargetSize.Y / LocalSize[ViewportAxisMap.Vertical.Index]
158   Вызывает InActorInfo.Actor->SetActorScale3D(NewScale)
```

<a id="sym-850432"></a>

## UE::AvaViewport::Private::ScreenVertexToActorLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaScreenAlignmentUtils.cpp, строка 166 · function

```
FVector UE::AvaViewport::Private::ScreenVertexToActorLocation(const TSharedRef<IAvaViewportWorldCoordinateConverter> & InCoordinateConverter,const FAvaScreenAlignmentActorInfo & InActorInfo,int32 InVertexIndex,const FVector3f & InScreenCoordinate,FAvaScreenAlignmentActorInfo::ESpace InSpace)
```

AST · строки 166–192

```
170 Если (!InActorInfo.CameraLocal.Vertices.IsValidIndex(InVertexIndex))
172   Возвращает FVector::ZeroVector
175 Объявляет — const FVector& CurrentWorldPosition = InActorInfo.World.Vertices[InVertexIndex];
177 Объявляет — const FVector NewWorldPosition = InCoordinateConverter->ViewportPositionToWorldPosition( {InScreenCoordinate.X, InScreenCoordinate.Y}, InScreenCoordinate.Z );
182 Объявляет — const FVector WorldOffset = NewWorldPosition - CurrentWorldPosition;
184 Если (InSpace == FAvaScreenAlignmentActorInfo::ESpace::World)
186   Возвращает InActorInfo.World.Location + WorldOffset
189 Объявляет — const FVector TransformedOffset = InActorInfo.GetWorldSpace(InSpace).FromWorld.TransformVector(WorldOffset);
189 Операция — ;
191 Возвращает InActorInfo.GetWorldSpace(InSpace).Location + TransformedOffset
```

<a id="sym-850433"></a>

## UE::AvaViewport::Private::GetScreenAxis

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaScreenAlignmentUtils.cpp, строка 194 · function

```
float UE::AvaViewport::Private::GetScreenAxis(EAvaScreenAxis InAxis,const FVector2f & InScreenCoordinate,const double & InDistance)
```

AST · строки 194–211

```
196 Выбор ветви — switch (InAxis)
198   Ветка EAvaScreenAxis::Horizontal
199     Возвращает InScreenCoordinate.X
201   Ветка EAvaScreenAxis::Vertical
202     Возвращает InScreenCoordinate.Y
204   Ветка EAvaScreenAxis::Depth
205     Возвращает static_cast<float>(InDistance)
207   Ветка default
208     Вызывает checkNoEntry()
209     Возвращает 0.f
```

<a id="sym-850434"></a>

## UE::AvaViewport::Private::SetScreenAxis

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaScreenAlignmentUtils.cpp, строка 213 · function

```
void UE::AvaViewport::Private::SetScreenAxis(EAvaScreenAxis InAxis,FVector2f & InScreenCoordinate,double & InDistance,float InValue)
```

AST · строки 213–233

```
215 Выбор ветви — switch (InAxis)
217   Ветка EAvaScreenAxis::Horizontal
218     Записывает в InScreenCoordinate.X значение InValue
219     Выходит из ближайшего цикла или switch — break;
221   Ветка EAvaScreenAxis::Vertical
222     Записывает в InScreenCoordinate.Y значение InValue
223     Выходит из ближайшего цикла или switch — break;
225   Ветка EAvaScreenAxis::Depth
226     Записывает в InDistance значение InValue
227     Выходит из ближайшего цикла или switch — break;
229   Ветка default
230     Вызывает checkNoEntry()
231     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-850435"></a>

## UE::AvaViewport::Private::AddToScreenAxis

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaScreenAlignmentUtils.cpp, строка 235 · function

```
void UE::AvaViewport::Private::AddToScreenAxis(EAvaScreenAxis InAxis,FVector2f & InScreenCoordinate,double & InDistance,float InValue)
```

AST · строки 235–255

```
237 Выбор ветви — switch (InAxis)
239   Ветка EAvaScreenAxis::Horizontal
240     Обновляет InScreenCoordinate.X операцией += с InValue
241     Выходит из ближайшего цикла или switch — break;
243   Ветка EAvaScreenAxis::Vertical
244     Обновляет InScreenCoordinate.Y операцией += с InValue
245     Выходит из ближайшего цикла или switch — break;
247   Ветка EAvaScreenAxis::Depth
248     Обновляет InDistance операцией += с InValue
249     Выходит из ближайшего цикла или switch — break;
251   Ветка default
252     Вызывает checkNoEntry()
253     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-850436"></a>

## UE::AvaViewport::Private::AlignActorCenter

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaScreenAlignmentUtils.cpp, строка 262 · function

```
FVector UE::AvaViewport::Private::AlignActorCenter(const TSharedRef<IAvaViewportWorldCoordinateConverter> & InCoordinateConverter,const FAvaScreenAlignmentActorInfo & InActorInfo,EAvaScreenAxis InAxis,float InCoordinate)
```

AST · строки 262–351

```
265 Если (FMath::IsNearlyEqual(InActorInfo.Screen.Center[static_cast<uint8>(InAxis)], InCoordinate, ValueTolerance))
267   Возвращает InActorInfo.CameraLocal.Location
272 Объявляет — const int32 NumVertices = InActorInfo.World.Vertices.Num();
274 Если (NumVertices == 0)
276   Возвращает InActorInfo.CameraLocal.Location
279 Объявляет — const FVector ActorCenterLocationOffset = InActorInfo.World.Center - InActorInfo.World.Location;
281 Объявляет — TArray<FVector3f> ActorVertices;
282 Вызывает ActorVertices.SetNumUninitialized(NumVertices)
284 Объявляет — FTransform ActorWorldTransform = InActorInfo.ActorLocal.ToWorld;
286 Объявляет — FVector2f ScreenCoordinate = {InActorInfo.Screen.Center.X, InActorInfo.Screen.Center.Y};
287 Объявляет — double Distance = InActorInfo.Screen.Center.Z;
289 Вызывает SetScreenAxis(InAxis, ScreenCoordinate, Distance, InCoordinate)
291 Объявляет — FVector NewWorldCenter = InCoordinateConverter->ViewportPositionToWorldPosition(ScreenCoordinate, Distance);
293 Объявляет — float ScreenCenterCoordinate;
295 Объявляет — constexpr uint8 MaxIterations = 100;
296 Объявляет — uint8 Iterations = 0;
297 Тело цикла — do
299   Вызывает ActorWorldTransform.SetLocation(NewWorldCenter - ActorCenterLocationOffset)
301   Объявляет — FVector2f VertexScreenCoordinate;
302   Объявляет — double VertexDistance;
304   Цикл — for (int32 Index = 0; Index < NumVertices; ++Index)
306     Объявляет — FVector NewLocationActorVertex = ActorWorldTransform.TransformPosition(InActorInfo.ActorLocal.Vertices[Index]);
307     Вызывает InCoordinateConverter->WorldPositionToViewportPosition(NewLocationActorVertex, VertexScreenCoordinate, VertexDistance)
308     Записывает в ActorVertices[Index] значение {VertexScreenCoordinate.X, VertexScreenCoordinate.Y, static_cast<float>(VertexDistance)}
311   Объявляет — float Min = ActorVertices[0][static_cast<uint8>(InAxis)];
312   Объявляет — float Max = ActorVertices[0][static_cast<uint8>(InAxis)];
314   Цикл — for (int32 Index = 1; Index < NumVertices; ++Index)
316     Записывает в Min значение FMath::Min(Min, ActorVertices[Index][static_cast<uint8>(InAxis)])
317     Записывает в Max значение FMath::Max(Max, ActorVertices[Index][static_cast<uint8>(InAxis)])
320   Записывает в ScreenCenterCoordinate значение (Min * 0.5) + (Max * 0.5)
322   Объявляет — const float DistanceFromTarget = InCoordinate - ScreenCenterCoordinate;
324   Вызывает AddToScreenAxis(InAxis, ScreenCoordinate, Distance, DistanceFromTarget)
326   Записывает в NewWorldCenter значение InCoordinateConverter->ViewportPositionToWorldPosition(ScreenCoordinate, Distance)
327   Операция — ++Iterations
297 Условие продолжения — (!FMath::IsNearlyEqual(ScreenCenterCoordinate, InCoordinate, ValueTolerance) && Iterations < MaxIterations)
331 Объявляет — const FVector WorldCenterOffset = NewWorldCenter - InActorInfo.World.Center;
333 Объявляет — FVector CameraLocalOffset = InActorInfo.CameraLocal.FromWorld.TransformVectorNoScale(WorldCenterOffset);
335 Если (InAxis != EAvaScreenAxis::Horizontal)
337   Записывает в CameraLocalOffset[static_cast<uint8>(EAvaWorldAxis::Horizontal)] значение 0
340 Если (InAxis != EAvaScreenAxis::Vertical)
342   Записывает в CameraLocalOffset[static_cast<uint8>(EAvaWorldAxis::Vertical)] значение 0
345 Если (InAxis != EAvaScreenAxis::Depth)
347   Записывает в CameraLocalOffset[static_cast<uint8>(EAvaWorldAxis::Depth)] значение 0
350 Возвращает InActorInfo.CameraLocal.Location + CameraLocalOffset
```

<a id="sym-850437"></a>

## UE::AvaViewport::Private::AlignActorSide

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaScreenAlignmentUtils.cpp, строка 358 · function

```
FVector UE::AvaViewport::Private::AlignActorSide(const TSharedRef<IAvaViewportWorldCoordinateConverter> & InCoordinateConverter,const FAvaScreenAlignmentActorInfo & InActorInfo,bool bInIsMinSide,EAvaScreenAxis InAxis,float InCoordinate)
```

AST · строки 358–483

```
361 Объявляет — const int32 NumVertices = InActorInfo.World.Vertices.Num();
363 Объявляет — TArray<FVector> CameraSpaceActorPositions;
364 Вызывает CameraSpaceActorPositions.Reserve(NumVertices)
366 Цикл — for (int32 Index = 0; Index < NumVertices; ++Index)
368   Объявляет — FVector3f Coord = InActorInfo.Screen.Vertices[Index];
369   Записывает в Coord[static_cast<uint8>(InAxis)] значение InCoordinate
371   Вызывает CameraSpaceActorPositions.Add(ScreenVertexToActorLocation( InCoordinateConverter, InActorInfo, Index, Coord, FAvaScreenAlignmentActorInfo::ESpace::Camera ))
380 Объявляет — int32 BestIndex = INDEX_NONE;
381 Объявляет — float BestDistance = 0.f;
383 Объявляет — FTransform ActorToWorld = InActorInfo.ActorLocal.ToWorld;
385 Объявляет — FVector2f ScreenCoordinate;
386 Объявляет — double Distance;
388 Перебор — for (const FVector& CameraSpaceActorPosition : CameraSpaceActorPositions)
390   Объявляет — const FVector WorldSpaceActorPosition = InActorInfo.CameraLocal.ToWorld.TransformPosition(CameraSpaceActorPosition);
391   Вызывает ActorToWorld.SetLocation(WorldSpaceActorPosition)
393   Объявляет — bool bHasGoneOverLine = false;
394   Объявляет — int32 LoopBestIndex = INDEX_NONE;
395   Объявляет — float LoopBestDistance = 0.f;
397   Цикл — for (int32 Index = 0; Index < NumVertices; ++Index)
399     Объявляет — const FVector WorldVertexPosition = ActorToWorld.TransformPosition(InActorInfo.ActorLocal.Vertices[Index]);
401     Вызывает InCoordinateConverter->WorldPositionToViewportPosition(WorldVertexPosition, ScreenCoordinate, Distance)
403     Объявляет — const float ScreenAxisValue = GetScreenAxis(InAxis, ScreenCoordinate, Distance);
404     Объявляет — bool bValidValue;
406     Если (FMath::IsNearlyEqual(ScreenAxisValue, InCoordinate, ValueTolerance))
408       Записывает в bValidValue значение true
410     Иначе
410       Если (bInIsMinSide)
412         Записывает в bValidValue значение ScreenAxisValue > InCoordinate
414       Иначе
416         Записывает в bValidValue значение ScreenAxisValue < InCoordinate
419     Если (bValidValue)
423       Объявляет — const float DistanceFromLine = FMath::Abs(ScreenAxisValue - InCoordinate);
425       Если (LoopBestIndex == INDEX_NONE || DistanceFromLine < LoopBestDistance)
427         Записывает в LoopBestIndex значение Index
428         Записывает в LoopBestDistance значение DistanceFromLine
431     Иначе
433       Записывает в bHasGoneOverLine значение true
434       Выходит из ближайшего цикла или switch — break;
438   Если (bHasGoneOverLine)
440     Переходит к следующей итерации — continue;
443   Если (BestIndex == INDEX_NONE || LoopBestDistance < BestDistance)
445     Записывает в BestIndex значение LoopBestIndex
446     Записывает в BestDistance значение LoopBestDistance
448     Если (FMath::IsNearlyEqual(BestDistance, InCoordinate, ExactValueTolerance))
450       Выходит из ближайшего цикла или switch — break;
456 Если (BestIndex == INDEX_NONE)
458   Возвращает InActorInfo.CameraLocal.Location
461 Объявляет — FVector NewCameraSpacePosition = CameraSpaceActorPositions[BestIndex];
464 Если (InAxis != EAvaScreenAxis::Horizontal)
466   Записывает в NewCameraSpacePosition[static_cast<uint8>(EAvaWorldAxis::Horizontal)] значение InActorInfo.CameraLocal.Location[static_cast<uint8>(EAvaWorldAxis::Horizontal)]
470 Если (InAxis != EAvaScreenAxis::Vertical)
472   Записывает в NewCameraSpacePosition[static_cast<uint8>(EAvaWorldAxis::Vertical)] значение InActorInfo.CameraLocal.Location[static_cast<uint8>(EAvaWorldAxis::Vertical)]
476 Если (InAxis != EAvaScreenAxis::Depth)
478   Записывает в NewCameraSpacePosition[static_cast<uint8>(EAvaWorldAxis::Depth)] значение InActorInfo.CameraLocal.Location[static_cast<uint8>(EAvaWorldAxis::Depth)]
482 Возвращает NewCameraSpacePosition
```

<a id="sym-850438"></a>

## UE::AvaViewport::Private::AlignActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaScreenAlignmentUtils.cpp, строка 531 · function

```
void UE::AvaViewport::Private::AlignActors(const TSharedRef<IAvaViewportWorldCoordinateConverter> & InCoordinateConverter,const TArray<AActor * > & InActors,InAlignmentType InAlignment,EAvaAlignmentSizeMode InActorSizeMode,EAvaAlignmentContext InContextType)
```

AST · строки 531–633

```
534 Объявляет — TArray<FAvaScreenAlignmentActorInfo> ActorInfos;
535 Вызывает ActorInfos.Reserve(InActors.Num())
537 Перебор — for (AActor* Actor : InActors)
539   Если (IsValid(Actor))
541     Вызывает ActorInfos.Add(FAvaScreenAlignmentActorInfo::Create(InCoordinateConverter, *Actor, InActorSizeMode))
545 Выбор ветви — switch (InContextType)
547   Ветка EAvaAlignmentContext::SelectedActors
548     Если (ActorInfos.Num() < 2)
550       Завершает вызов без значения
552     Выходит из ближайшего цикла или switch — break;
554   Ветка EAvaAlignmentContext::Screen
555     Если (ActorInfos.Num() < 1)
557       Завершает вызов без значения
559     Выходит из ближайшего цикла или switch — break;
562 Объявляет — const int32 NumActors = ActorInfos.Num();
564 Объявляет — float Min, Max;
566 Если (InContextType == EAvaAlignmentContext::Screen && TAvaAlignment<InAlignmentType>::ViewportCoordinate >= 0)
568   Объявляет — const FVector2f ViewportSize = InCoordinateConverter->GetViewportSize();
569   Записывает в Min значение 0
570   Записывает в Max значение ViewportSize[TAvaAlignment<InAlignmentType>::ViewportCoordinate]
572 Иначе
574   Записывает в Min значение ActorInfos[0].Screen.GetComponent(TAvaAlignment<InAlignmentType>::Min)
575   Записывает в Max значение ActorInfos[0].Screen.GetComponent(TAvaAlignment<InAlignmentType>::Max)
577   Цикл — for (int32 Index = 1; Index < NumActors; ++Index)
579     Записывает в Min значение FMath::Min(Min, ActorInfos[Index].Screen.GetComponent(TAvaAlignment<InAlignmentType>::Min))
580     Записывает в Max значение FMath::Max(Max, ActorInfos[Index].Screen.GetComponent(TAvaAlignment<InAlignmentType>::Max))
584 Объявляет — float Target;
586 Выбор ветви — switch (InAlignment)
588   Ветка TAvaAlignment<InAlignmentType>::Min
589     Записывает в Target значение Min
590     Выходит из ближайшего цикла или switch — break;
592   Ветка TAvaAlignment<InAlignmentType>::Center
593     Записывает в Target значение (Min * 0.5) + (Max * 0.5)
594     Выходит из ближайшего цикла или switch — break;
596   Ветка TAvaAlignment<InAlignmentType>::Max
597     Записывает в Target значение Max
598     Выходит из ближайшего цикла или switch — break;
600   Ветка default
601     Вызывает checkNoEntry()
602     Завершает вызов без значения
605 Перебор — for (const FAvaScreenAlignmentActorInfo& ActorInfo : ActorInfos)
607   Объявляет — FVector NewCameraSpacePosition;
609   Если (InAlignment == TAvaAlignment<InAlignmentType>::Center)
611     Записывает в NewCameraSpacePosition значение AlignActorCenter( InCoordinateConverter, ActorInfo, TAvaAlignment<InAlignmentType>::ScreenAxis, Target )
618   Иначе
620     Записывает в NewCameraSpacePosition значение AlignActorSide( InCoordinateConverter, ActorInfo, (InAlignment == TAvaAlignment<InAlignmentType>::Min), TAvaAlignment<InAlignmentType>::ScreenAxis, Target )
629   Вызывает ActorInfo.Actor->SetActorLocation( ActorInfo.CameraLocal.ToWorld.TransformPosition(NewCameraSpacePosition) )
```

<a id="sym-850439"></a>

## UE::AvaViewport::Private::DistributeActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaScreenAlignmentUtils.cpp, строка 637 · function

```
void UE::AvaViewport::Private::DistributeActors(const TSharedRef<IAvaViewportWorldCoordinateConverter> & InCoordinateConverter,const TArray<AActor * > & InActors,EAvaAlignmentSizeMode InActorSizeMode,EAvaActorDistributionMode InDistributionMode,EAvaAlignmentContext InContextType)
```

AST · строки 637–771

```
640 Объявляет — TArray<FAvaScreenAlignmentActorInfo> ActorInfos;
641 Вызывает ActorInfos.Reserve(InActors.Num())
643 Перебор — for (AActor* Actor : InActors)
645   Если (IsValid(Actor))
647     Вызывает ActorInfos.Add(FAvaScreenAlignmentActorInfo::Create(InCoordinateConverter, *Actor, InActorSizeMode))
651 Выбор ветви — switch (InContextType)
653   Ветка EAvaAlignmentContext::SelectedActors
654     Если (ActorInfos.Num() < 3)
656       Завершает вызов без значения
658     Выходит из ближайшего цикла или switch — break;
660   Ветка EAvaAlignmentContext::Screen
661     Если (ActorInfos.Num() < 2)
663       Завершает вызов без значения
665     Выходит из ближайшего цикла или switch — break;
668 Объявляет — const int32 NumActors = ActorInfos.Num();
670 Объявляет — float LoopMin = ActorInfos[0].Screen.GetComponent(TAvaAlignment<InAlignmentType>::Min);
671 Объявляет — float LoopMax = ActorInfos[0].Screen.GetComponent(TAvaAlignment<InAlignmentType>::Max);
672 Объявляет — float TotalSize = LoopMax - LoopMin;
673 Объявляет — float Min = LoopMin;
674 Объявляет — float Max = LoopMax;
676 Цикл — for (int32 Index = 1; Index < NumActors; ++Index)
678   Записывает в LoopMin значение ActorInfos[Index].Screen.GetComponent(TAvaAlignment<InAlignmentType>::Min)
679   Записывает в LoopMax значение ActorInfos[Index].Screen.GetComponent(TAvaAlignment<InAlignmentType>::Max)
680   Обновляет TotalSize операцией += с LoopMax - LoopMin
681   Записывает в Min значение FMath::Min(Min, LoopMin)
682   Записывает в Max значение FMath::Max(Max, LoopMax)
685 Вызывает ActorInfos.Sort( [](const FAvaScreenAlignmentActorInfo& InA, const FAvaScreenAlignmentActorInfo& InB) { const float AMin = InA.Screen.GetComponent(TAvaAlignment<InAlignmentType>::Min); const float AMax = InA.Screen.GetComponent(TAvaAlignment<InAlignmentType>::Max); const float AMid = (AMin * 0.5f) + (AMax * 0.5f); const float BMin = InB.Screen.GetComponent(TAvaAlignment<InAlignmentType>::Min); const float BMax = InB.Screen.GetComponent(TAvaAlignment<InAlignmentType>::Max); const float BMid = (BMin * 0.5f) + (BMax * 0.5f); return AMid < BMid; } )
700 Объявляет — float SpacePerItem;
702 Если (InContextType == EAvaAlignmentContext::Screen && TAvaAlignment<InAlignmentType>::ViewportCoordinate >= 0)
704   Объявляет — const FVector2f ViewportSize = InCoordinateConverter->GetViewportSize();
705   Записывает в Min значение 0.f
706   Записывает в Max значение ViewportSize[TAvaAlignment<InAlignmentType>::ViewportCoordinate]
709 Выбор ветви — switch (InDistributionMode)
711   Ветка EAvaActorDistributionMode::CenterDistance
712     Записывает в SpacePerItem значение (Max - Min) / static_cast<float>(NumActors - 1)
713     Выходит из ближайшего цикла или switch — break;
715   Ветка EAvaActorDistributionMode::EdgeDistance
716     Записывает в SpacePerItem значение (Max - Min - TotalSize) / static_cast<float>(NumActors - 1)
717     Выходит из ближайшего цикла или switch — break;
719   Ветка default
720     Завершает вызов без значения
723 Объявляет — float Offset = 0.f;
725 Цикл — for (int32 Index = 0; Index < ActorInfos.Num(); ++Index)
727   Объявляет — const FAvaScreenAlignmentActorInfo& ActorInfo = ActorInfos[Index];
729   Записывает в LoopMin значение ActorInfo.Screen.GetComponent(TAvaAlignment<InAlignmentType>::Min)
730   Записывает в LoopMax значение ActorInfo.Screen.GetComponent(TAvaAlignment<InAlignmentType>::Max)
732   Объявляет — const float Width = LoopMax - LoopMin;
734   Объявляет — const bool bIsEdgeActor = ActorInfo.Actor == ActorInfos[0].Actor || ActorInfo.Actor == ActorInfos.Last().Actor;
736   Объявляет — float NewCoordinate = 0.f;
738   Выбор ветви — switch (InDistributionMode)
740     Ветка EAvaActorDistributionMode::CenterDistance
742       Объявляет — const float Progress = static_cast<float>(Index) / static_cast<float>(ActorInfos.Num() - 1);
743       Записывает в NewCoordinate значение Min + Offset + ((0.5f - Progress) * Width)
744       Обновляет Offset операцией += с SpacePerItem
745       Выходит из ближайшего цикла или switch — break;
748     Ветка EAvaActorDistributionMode::EdgeDistance
750       Записывает в NewCoordinate значение Min + Offset + (Width * 0.5f)
751       Обновляет Offset операцией += с Width + SpacePerItem
752       Выходит из ближайшего цикла или switch — break;
757   Если (!bIsEdgeActor || InContextType == EAvaAlignmentContext::Screen)
759     Объявляет — const FVector NewCameraSpaceActorLocation = AlignActorCenter( InCoordinateConverter, ActorInfo, TAvaAlignment<InAlignmentType>::ScreenAxis, NewCoordinate );
766     Вызывает ActorInfo.Actor->SetActorLocation( ActorInfo.CameraLocal.ToWorld.TransformPosition(NewCameraSpaceActorLocation) )
```

<a id="sym-850440"></a>

## UE::AvaViewport::Private::DistributeActors::__anon03e2b4ba0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaScreenAlignmentUtils.cpp, строка 687 · function

```
UE::AvaViewport::Private::DistributeActors::__anon03e2b4ba0102(const FAvaScreenAlignmentActorInfo& InA, const FAvaScreenAlignmentActorInfo& InB)
```

Лямбда AST · строки 687–697

```
686 Захват лямбды — []
688 Объявляет — const float AMin = InA.Screen.GetComponent(TAvaAlignment<InAlignmentType>::Min);
689 Объявляет — const float AMax = InA.Screen.GetComponent(TAvaAlignment<InAlignmentType>::Max);
690 Объявляет — const float AMid = (AMin * 0.5f) + (AMax * 0.5f);
692 Объявляет — const float BMin = InB.Screen.GetComponent(TAvaAlignment<InAlignmentType>::Min);
693 Объявляет — const float BMax = InB.Screen.GetComponent(TAvaAlignment<InAlignmentType>::Max);
694 Объявляет — const float BMid = (BMin * 0.5f) + (BMax * 0.5f);
696 Возвращает AMid < BMid
```

<a id="sym-850441"></a>

## FAvaScreenAlignmentUtils::SizeActorToScreen

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaScreenAlignmentUtils.cpp, строка 774 · function

```
void FAvaScreenAlignmentUtils::SizeActorToScreen(const TSharedRef<IAvaViewportWorldCoordinateConverter> & InCoordinateConverter,AActor & InActor,bool bInStretchToFit)
```

AST · строки 774–781

```
777 Объявляет — const FAvaScreenAlignmentActorInfo ActorInfo = FAvaScreenAlignmentActorInfo::Create(InCoordinateConverter, InActor, EAvaAlignmentSizeMode::Self);
780 Вызывает UE::AvaViewport::Private::SizeActorToScreen(InCoordinateConverter, ActorInfo, bInStretchToFit)
```

<a id="sym-850442"></a>

## FAvaScreenAlignmentUtils::FitActorToScreen

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaScreenAlignmentUtils.cpp, строка 783 · function

```
void FAvaScreenAlignmentUtils::FitActorToScreen(const TSharedRef<IAvaViewportWorldCoordinateConverter> & InCoordinateConverter,AActor & InActor,bool bInStretchToFit,bool bInAlignToNearestAxis)
```

AST · строки 783–816

```
786 Объявляет — const FTransform CameraTransform = InCoordinateConverter->GetViewportViewTransform();
787 Объявляет — const FVector CameraForward = CameraTransform.TransformVectorNoScale(FVector::ForwardVector);
788 Объявляет — const FVector CameraLocation = CameraTransform.GetLocation();
789 Объявляет — const FVector ActorLocation = InActor.GetActorLocation();
791 Объявляет — const double Distance = (ActorLocation - CameraLocation).Size();
793 Вызывает InActor.SetActorLocation(CameraLocation + (CameraForward * Distance))
795 Вызывает AlignActorsCameraRotationAxis(InCoordinateConverter, {&InActor}, EAvaRotationAxis::All, bInAlignToNearestAxis, /* Backwards */ false)
797 Если (UAvaBoundsProviderSubsystem* BoundsSubsystem = UAvaBoundsProviderSubsystem::Get(&InActor))
799   Цикл — for (int32 Pass = 0; Pass < 2; ++Pass)
801     Объявляет — const FAvaScreenAlignmentActorInfo ActorInfo = FAvaScreenAlignmentActorInfo::Create(InCoordinateConverter, InActor, EAvaAlignmentSizeMode::Self);
804     Вызывает UE::AvaViewport::Private::SizeActorToScreen(InCoordinateConverter, ActorInfo, bInStretchToFit)
806     Объявляет — const FTransform ActorTransform = InActor.GetActorTransform();
807     Объявляет — const FBox ActorLocalBounds = BoundsSubsystem->GetActorLocalBounds(&InActor);
808     Объявляет — const FVector ActorLocalOrigin = ActorLocalBounds.GetCenter();
810     Если (!ActorLocalOrigin.IsNearlyZero())
812       Вызывает InActor.SetActorLocation(ActorTransform.GetLocation() - ActorTransform.TransformVector(ActorLocalOrigin) * 0.5)
```

<a id="sym-850443"></a>

## FAvaScreenAlignmentUtils::AlignActorRotationAxis

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaScreenAlignmentUtils.cpp, строка 818 · function

```
void FAvaScreenAlignmentUtils::AlignActorRotationAxis(const TSharedRef<IAvaViewportWorldCoordinateConverter> & InCoordinateConverter,AActor & InActor,EAvaRotationAxis InAxis,const FRotator & InAlignToRotation,bool bInAlignToNearestAxis,bool bInBackwards)
```

AST · строки 818–908

```
821 Объявляет — FAvaViewportAxisMap ActorViewportAxisMap(FAvaViewportAxisUtils::WorldAxisIndexList);
823 Если (bInAlignToNearestAxis)
825   Записывает в ActorViewportAxisMap значение FAvaViewportAxisUtils::CreateViewportAxisMap( InCoordinateConverter->GetViewportViewTransform(), InActor )
831 Объявляет — using namespace UE::AvaViewport::Private;
833 Объявляет — bool bMadeChange = false;
834 Объявляет — UE::Math::TMatrix<double> ActorRotationMatrix = UE::Math::TRotationMatrix<double>(InActor.GetActorRotation());
835 Объявляет — const UE::Math::TMatrix<double> AlignToRotationMatrix = UE::Math::TRotationMatrix<double>(InAlignToRotation);
838 Объявляет — auto AlignActorOnAxis = [&ActorRotationMatrix, &AlignToRotationMatrix, &bInBackwards](const FAvaAxisDetails& InActorAxisDetailsRotationAxis, EAxis::Type InAlignToAxisOne, const FAvaAxisDetails& InActorAxisDetailsOne, EAxis::Type InAlignToAxisTwo, const FAvaAxisDetails& InActorAxisDetailsTwo) { const FPlane Plane = FPlane(FVector::ZeroVector, ActorRotationMatrix.GetUnitAxis(InActorAxisDetailsRotationAxis.Axis)); auto AlignAxisOnPlane = [&ActorRotationMatrix, &AlignToRotationMatrix, &bInBackwards, &Plane] (EAxis::Type InAlignToAxis, const FAvaAxisDetails& InActorAxisDetails) { FVector Axis = AlignToRotationMatrix.GetUnitAxis(InAlignToAxis) * (bInBackwards ? -1.0 : 1.0) * (InActorAxisDetails.bCodirectional ? 1.0 : -1.0); Axis = UE::Math::TPlane<double>::PointPlaneProject(Axis, Plane); Axis.Normalize(); ActorRotationMatrix.SetAxis(InActorAxisDetails.Index, Axis); }; AlignAxisOnPlane(InAlignToAxisOne, InActorAxisDetailsOne); AlignAxisOnPlane(InAlignToAxisTwo, InActorAxisDetailsTwo); };
856 Объявляет — const TAvaAxisList<FAvaAxisDetails> AxisDetails = { FAvaAxisDetails(ActorViewportAxisMap, ActorViewportAxisMap.Horizontal.Index), FAvaAxisDetails(ActorViewportAxisMap, ActorViewportAxisMap.Vertical.Index), FAvaAxisDetails(ActorViewportAxisMap, ActorViewportAxisMap.Depth.Index) };
862 Если (AxisDetails.Horizontal.Axis != EAxis::None && AxisDetails.Vertical.Axis != EAxis::None && AxisDetails.Depth.Axis != EAxis::None)
864   Если (EnumHasAnyFlags(InAxis, EAvaRotationAxis::Yaw))
866     Вызывает AlignActorOnAxis( AxisDetails.Vertical, FAvaViewportAxisUtils::GetRotationAxisForVectorComponent(FAvaViewportAxisUtils::WorldAxisIndexList.Horizontal.Index), AxisDetails.Horizontal, FAvaViewportAxisUtils::GetRotationAxisForVectorComponent(FAvaViewportAxisUtils::WorldAxisIndexList.Depth.Index), AxisDetails.Depth )
874     Записывает в bMadeChange значение true
877   Если (EnumHasAnyFlags(InAxis, EAvaRotationAxis::Pitch))
879     Вызывает AlignActorOnAxis( AxisDetails.Horizontal, FAvaViewportAxisUtils::GetRotationAxisForVectorComponent(FAvaViewportAxisUtils::WorldAxisIndexList.Vertical.Index), AxisDetails.Vertical, FAvaViewportAxisUtils::GetRotationAxisForVectorComponent(FAvaViewportAxisUtils::WorldAxisIndexList.Depth.Index), AxisDetails.Depth )
887     Записывает в bMadeChange значение true
890   Если (EnumHasAnyFlags(InAxis, EAvaRotationAxis::Roll))
892     Вызывает AlignActorOnAxis( AxisDetails.Depth, FAvaViewportAxisUtils::GetRotationAxisForVectorComponent(FAvaViewportAxisUtils::WorldAxisIndexList.Horizontal.Index), AxisDetails.Horizontal, FAvaViewportAxisUtils::GetRotationAxisForVectorComponent(FAvaViewportAxisUtils::WorldAxisIndexList.Vertical.Index), AxisDetails.Vertical )
900     Записывает в bMadeChange значение true
904 Если (bMadeChange)
906   Вызывает InActor.SetActorRotation(ActorRotationMatrix.Rotator())
```

<a id="sym-850444"></a>

## FAvaScreenAlignmentUtils::AlignActorRotationAxis::__anon03e2b4ba0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaScreenAlignmentUtils.cpp, строка 840 · function

```
FAvaScreenAlignmentUtils::AlignActorRotationAxis::__anon03e2b4ba0202(const FAvaAxisDetails& InActorAxisDetailsRotationAxis, EAxis::Type InAlignToAxisOne, const FAvaAxisDetails& InActorAxisDetailsOne, EAxis::Type InAlignToAxisTwo, const FAvaAxisDetails& InActorAxisDetailsTwo)
```

Лямбда AST · строки 840–854

```
838 Захват лямбды — [&ActorRotationMatrix, &AlignToRotationMatrix, &bInBackwards]
841 Объявляет — const FPlane Plane = FPlane(FVector::ZeroVector, ActorRotationMatrix.GetUnitAxis(InActorAxisDetailsRotationAxis.Axis));
843 Объявляет — auto AlignAxisOnPlane = [&ActorRotationMatrix, &AlignToRotationMatrix, &bInBackwards, &Plane] (EAxis::Type InAlignToAxis, const FAvaAxisDetails& InActorAxisDetails) { FVector Axis = AlignToRotationMatrix.GetUnitAxis(InAlignToAxis) * (bInBackwards ? -1.0 : 1.0) * (InActorAxisDetails.bCodirectional ? 1.0 : -1.0); Axis = UE::Math::TPlane<double>::PointPlaneProject(Axis, Plane); Axis.Normalize(); ActorRotationMatrix.SetAxis(InActorAxisDetails.Index, Axis); };
852 Вызывает AlignAxisOnPlane(InAlignToAxisOne, InActorAxisDetailsOne)
853 Вызывает AlignAxisOnPlane(InAlignToAxisTwo, InActorAxisDetailsTwo)
```

<a id="sym-850445"></a>

## FAvaScreenAlignmentUtils::AlignActorRotationAxis::__anon03e2b4ba0202::__anon03e2b4ba0302

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaScreenAlignmentUtils.cpp, строка 845 · function

```
FAvaScreenAlignmentUtils::AlignActorRotationAxis::__anon03e2b4ba0202::__anon03e2b4ba0302(EAxis::Type InAlignToAxis, const FAvaAxisDetails& InActorAxisDetails)
```

Лямбда AST · строки 845–850

```
843 Захват лямбды — [&ActorRotationMatrix, &AlignToRotationMatrix, &bInBackwards, &Plane]
846 Объявляет — FVector Axis = AlignToRotationMatrix.GetUnitAxis(InAlignToAxis) * (bInBackwards ? -1.0 : 1.0) * (InActorAxisDetails.bCodirectional ? 1.0 : -1.0);
847 Записывает в Axis значение UE::Math::TPlane<double>::PointPlaneProject(Axis, Plane)
848 Вызывает Axis.Normalize()
849 Вызывает ActorRotationMatrix.SetAxis(InActorAxisDetails.Index, Axis)
```

<a id="sym-850446"></a>

## FAvaScreenAlignmentUtils::AlignActorsCameraRotationAxis

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaScreenAlignmentUtils.cpp, строка 910 · function

```
void FAvaScreenAlignmentUtils::AlignActorsCameraRotationAxis(const TSharedRef<IAvaViewportWorldCoordinateConverter> & InCoordinateConverter,const TArray<AActor * > & InActors,EAvaRotationAxis InAxis,bool bInAlignToNearestAxis,bool bInBackwards)
```

AST · строки 910–923

```
913 Объявляет — const FTransform CameraTransform = InCoordinateConverter->GetViewportViewTransform();
914 Объявляет — const FRotator CameraRotation = CameraTransform.Rotator();
916 Перебор — for (AActor* Actor : InActors)
918   Если (IsValid(Actor))
920     Вызывает AlignActorRotationAxis(InCoordinateConverter , *Actor, InAxis, CameraRotation, bInAlignToNearestAxis, bInBackwards)
```

<a id="sym-850447"></a>

## FAvaScreenAlignmentUtils::AlignActorsHorizontal

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaScreenAlignmentUtils.cpp, строка 925 · function

```
void FAvaScreenAlignmentUtils::AlignActorsHorizontal(const TSharedRef<IAvaViewportWorldCoordinateConverter> & InCoordinateConverter,const TArray<AActor * > & InActors,EAvaHorizontalAlignment InHorizontalAlignment,EAvaAlignmentSizeMode InActorSizeMode,EAvaAlignmentContext InContextType)
```

AST · строки 925–936

```
929 Вызывает UE::AvaViewport::Private::AlignActors<EAvaHorizontalAlignment>( InCoordinateConverter, InActors, InHorizontalAlignment, InActorSizeMode, InContextType )
```

<a id="sym-850448"></a>

## FAvaScreenAlignmentUtils::AlignActorsVertical

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaScreenAlignmentUtils.cpp, строка 938 · function

```
void FAvaScreenAlignmentUtils::AlignActorsVertical(const TSharedRef<IAvaViewportWorldCoordinateConverter> & InCoordinateConverter,const TArray<AActor * > & InActors,EAvaVerticalAlignment InVerticalAlignment,EAvaAlignmentSizeMode InActorSizeMode,EAvaAlignmentContext InContextType)
```

AST · строки 938–949

```
942 Вызывает UE::AvaViewport::Private::AlignActors<EAvaVerticalAlignment>( InCoordinateConverter, InActors, InVerticalAlignment, InActorSizeMode, InContextType )
```

<a id="sym-850449"></a>

## FAvaScreenAlignmentUtils::AlignActorsDepth

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaScreenAlignmentUtils.cpp, строка 951 · function

```
void FAvaScreenAlignmentUtils::AlignActorsDepth(const TSharedRef<IAvaViewportWorldCoordinateConverter> & InCoordinateConverter,const TArray<AActor * > & InActors,EAvaDepthAlignment InDepthAlignment,EAvaAlignmentSizeMode InActorSizeMode)
```

AST · строки 951–961

```
954 Вызывает UE::AvaViewport::Private::AlignActors<EAvaDepthAlignment>( InCoordinateConverter, InActors, InDepthAlignment, InActorSizeMode, EAvaAlignmentContext::SelectedActors )
```

<a id="sym-850450"></a>

## FAvaScreenAlignmentUtils::DistributeActorsHorizontal

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaScreenAlignmentUtils.cpp, строка 963 · function

```
void FAvaScreenAlignmentUtils::DistributeActorsHorizontal(const TSharedRef<IAvaViewportWorldCoordinateConverter> & InCoordinateConverter,const TArray<AActor * > & InActors,EAvaAlignmentSizeMode InActorSizeMode,EAvaActorDistributionMode InDistributionMode,EAvaAlignmentContext InContextType)
```

AST · строки 963–974

```
967 Вызывает UE::AvaViewport::Private::DistributeActors<EAvaHorizontalAlignment>( InCoordinateConverter, InActors, InActorSizeMode, InDistributionMode, InContextType )
```

<a id="sym-850451"></a>

## FAvaScreenAlignmentUtils::DistributeActorsVertical

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaScreenAlignmentUtils.cpp, строка 976 · function

```
void FAvaScreenAlignmentUtils::DistributeActorsVertical(const TSharedRef<IAvaViewportWorldCoordinateConverter> & InCoordinateConverter,const TArray<AActor * > & InActors,EAvaAlignmentSizeMode InActorSizeMode,EAvaActorDistributionMode InDistributionMode,EAvaAlignmentContext InContextType)
```

AST · строки 976–987

```
980 Вызывает UE::AvaViewport::Private::DistributeActors<EAvaVerticalAlignment>( InCoordinateConverter, InActors, InActorSizeMode, InDistributionMode, InContextType )
```

<a id="sym-850452"></a>

## FAvaScreenAlignmentUtils::DistributeActorsDepth

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaScreenAlignmentUtils.cpp, строка 989 · function

```
void FAvaScreenAlignmentUtils::DistributeActorsDepth(const TSharedRef<IAvaViewportWorldCoordinateConverter> & InCoordinateConverter,const TArray<AActor * > & InActors,EAvaAlignmentSizeMode InActorSizeMode,EAvaActorDistributionMode InDistributionMode)
```

AST · строки 989–999

```
992 Вызывает UE::AvaViewport::Private::DistributeActors<EAvaDepthAlignment>( InCoordinateConverter, InActors, InActorSizeMode, InDistributionMode, EAvaAlignmentContext::SelectedActors )
```

<a id="sym-850453"></a>

## FAvaViewportAxisUtils::CreateViewportAxisMap

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportAxisUtils.cpp, строка 6 · function

```
FAvaViewportAxisMap FAvaViewportAxisUtils::CreateViewportAxisMap(const FTransform & InViewportCameraTransform,const AActor & InActor)
```

AST · строки 6–30

```
8 Объявляет — FAvaViewportAxisMap ViewportAxisMap(WorldAxisIndexList);
10 Если (!IsValid(&InActor))
12   Возвращает ViewportAxisMap
15 Объявляет — const TAvaAxisList<FVector> CameraAxisVectors = { InViewportCameraTransform.TransformVectorNoScale(FVector::RightVector), InViewportCameraTransform.TransformVectorNoScale(FVector::UpVector), InViewportCameraTransform.TransformVectorNoScale(FVector::ForwardVector) };
22 Объявляет — const TAvaAxisList<FVector> ActorAxisVectors = { InActor.GetActorRightVector(), InActor.GetActorUpVector(), InActor.GetActorForwardVector() };
29 Возвращает CreateViewportAxisMap(CameraAxisVectors, ActorAxisVectors)
```

<a id="sym-850454"></a>

## FAvaViewportAxisUtils::CreateViewportAxisMap

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportAxisUtils.cpp, строка 32 · function

```
FAvaViewportAxisMap FAvaViewportAxisUtils::CreateViewportAxisMap(const FTransform & InViewportCameraTransform)
```

AST · строки 32–48

```
34 Объявляет — static const TAvaAxisList<FVector> WorldAxisVectors = { FVector::RightVector, FVector::UpVector, FVector::ForwardVector };
40 Объявляет — const TAvaAxisList<FVector> AxisVectors = { InViewportCameraTransform.TransformVectorNoScale(FVector::RightVector), InViewportCameraTransform.TransformVectorNoScale(FVector::UpVector), InViewportCameraTransform.TransformVectorNoScale(FVector::ForwardVector) };
47 Возвращает CreateViewportAxisMap(WorldAxisVectors, AxisVectors)
```

<a id="sym-850455"></a>

## FAvaViewportAxisUtils::CreateViewportAxisMap

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportAxisUtils.cpp, строка 50 · function

```
FAvaViewportAxisMap FAvaViewportAxisUtils::CreateViewportAxisMap(const TAvaAxisList<FVector> & InReferenceVectors,const TAvaAxisList<FVector> & InAxisVectors)
```

AST · строки 50–146

```
53 Объявляет — FAvaViewportAxisMap ViewportAxisMap(WorldAxisIndexList);
55 Объявляет — TAvaAxisList<bool> bAxisAssigned = {false, false, false};
58 Объявляет — const TAvaAxisList<double> HorizontalDots = { InReferenceVectors.Horizontal.Dot(InAxisVectors.Horizontal), InReferenceVectors.Horizontal.Dot(InAxisVectors.Vertical), InReferenceVectors.Horizontal.Dot(InAxisVectors.Depth) };
64 Объявляет — const TAvaAxisList<double> HorizontalAlignment = { FMath::Abs<double>(HorizontalDots.Horizontal), FMath::Abs<double>(HorizontalDots.Vertical), FMath::Abs<double>(HorizontalDots.Depth) };
71 Если (HorizontalAlignment.Horizontal >= HorizontalAlignment.Vertical && HorizontalAlignment.Horizontal >= HorizontalAlignment.Depth)
74   Записывает в bAxisAssigned.Horizontal значение true
75   Записывает в ViewportAxisMap.Horizontal.Index значение WorldAxisIndexList.Horizontal.Index
76   Записывает в ViewportAxisMap.Horizontal.bCodirectional значение HorizontalDots.Horizontal > 0
78 Иначе
78   Если (HorizontalAlignment.Vertical >= HorizontalAlignment.Horizontal && HorizontalAlignment.Vertical >= HorizontalAlignment.Depth)
81     Записывает в bAxisAssigned.Vertical значение true
82     Записывает в ViewportAxisMap.Horizontal.Index значение WorldAxisIndexList.Vertical.Index
83     Записывает в ViewportAxisMap.Horizontal.bCodirectional значение HorizontalDots.Vertical > 0
85   Иначе
87     Записывает в bAxisAssigned.Depth значение true
88     Записывает в ViewportAxisMap.Horizontal.Index значение WorldAxisIndexList.Depth.Index
89     Записывает в ViewportAxisMap.Horizontal.bCodirectional значение HorizontalDots.Depth > 0
93 Объявляет — const TAvaAxisList<double> VerticalDots = { bAxisAssigned.Horizontal ? 0.0 : InReferenceVectors.Vertical.Dot(InAxisVectors.Horizontal), bAxisAssigned.Vertical ? 0.0 : InReferenceVectors.Vertical.Dot(InAxisVectors.Vertical), bAxisAssigned.Depth ? 0.0 : InReferenceVectors.Vertical.Dot(InAxisVectors.Depth) };
99 Объявляет — const TAvaAxisList<double> VerticalAlignment = { bAxisAssigned.Horizontal ? 0.0 : FMath::Abs(VerticalDots.Horizontal), bAxisAssigned.Vertical ? 0.0 : FMath::Abs(VerticalDots.Vertical), bAxisAssigned.Depth ? 0.0 : FMath::Abs(VerticalDots.Depth) };
105 Если (!bAxisAssigned.Horizontal && (VerticalAlignment.Horizontal >= VerticalAlignment.Vertical && VerticalAlignment.Horizontal >= VerticalAlignment.Depth))
109   Записывает в bAxisAssigned.Horizontal значение true
110   Записывает в ViewportAxisMap.Vertical.Index значение WorldAxisIndexList.Horizontal.Index
111   Записывает в ViewportAxisMap.Vertical.bCodirectional значение VerticalDots.Horizontal > 0
113 Иначе
113   Если (!bAxisAssigned.Vertical && (VerticalAlignment.Vertical >= VerticalAlignment.Horizontal && VerticalAlignment.Vertical >= VerticalAlignment.Depth))
117     Записывает в bAxisAssigned.Vertical значение true
118     Записывает в ViewportAxisMap.Vertical.Index значение WorldAxisIndexList.Vertical.Index
119     Записывает в ViewportAxisMap.Vertical.bCodirectional значение VerticalDots.Vertical > 0
121   Иначе
123     Записывает в bAxisAssigned.Depth значение true
124     Записывает в ViewportAxisMap.Vertical.Index значение WorldAxisIndexList.Depth.Index
125     Записывает в ViewportAxisMap.Vertical.bCodirectional значение VerticalDots.Depth > 0
129 Если (!bAxisAssigned.Horizontal)
131   Записывает в ViewportAxisMap.Depth.Index значение WorldAxisIndexList.Horizontal.Index
132   Записывает в ViewportAxisMap.Depth.bCodirectional значение InReferenceVectors.Depth.Dot(InAxisVectors.Horizontal) > 0
134 Иначе
134   Если (!bAxisAssigned.Vertical)
136     Записывает в ViewportAxisMap.Depth.Index значение WorldAxisIndexList.Vertical.Index
137     Записывает в ViewportAxisMap.Depth.bCodirectional значение InReferenceVectors.Depth.Dot(InAxisVectors.Vertical) > 0
139   Иначе
141     Записывает в ViewportAxisMap.Depth.Index значение WorldAxisIndexList.Depth.Index
142     Записывает в ViewportAxisMap.Depth.bCodirectional значение InReferenceVectors.Depth.Dot(InAxisVectors.Depth) > 0
145 Возвращает ViewportAxisMap
```

<a id="sym-850456"></a>

## FAvaViewportAxisUtils::GetRotationAxisForVectorComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportAxisUtils.cpp, строка 148 · function

```
EAxis::Type FAvaViewportAxisUtils::GetRotationAxisForVectorComponent(int32 InComponent)
```

AST · строки 148–164

```
150 Выбор ветви — switch (InComponent)
152   Ветка WorldAxisIndexList.Depth.Index
153     Возвращает EAxis::X
155   Ветка WorldAxisIndexList.Horizontal.Index
156     Возвращает EAxis::Y
158   Ветка WorldAxisIndexList.Vertical.Index
159     Возвращает EAxis::Z
161   Ветка default
162     Возвращает EAxis::None
```

<a id="sym-850457"></a>

## FAvaViewportAxisUtils::CreateViewportAxisMap

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportAxisUtils.h, строка 36 · prototype

```
FAvaViewportAxisMap FAvaViewportAxisUtils::CreateViewportAxisMap(const FTransform & InViewportCameraTransform,const AActor & InActor)
```

[Разбор связанной реализации](symbols-0851.md#sym-850453)

Комментарий исходника

```
Takes a viewport and actor's rotation and uses it to determine which of the actor's axes most closely match the camera's.
```

<a id="sym-850458"></a>

## FAvaViewportAxisUtils::CreateViewportAxisMap

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportAxisUtils.h, строка 38 · prototype

```
FAvaViewportAxisMap FAvaViewportAxisUtils::CreateViewportAxisMap(const FTransform & InViewportCameraTransform)
```

[Разбор связанной реализации](symbols-0851.md#sym-850454)

<a id="sym-850459"></a>

## FAvaViewportAxisUtils::CreateViewportAxisMap

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportAxisUtils.h, строка 40 · prototype

```
FAvaViewportAxisMap FAvaViewportAxisUtils::CreateViewportAxisMap(const TAvaAxisList<FVector> & InReferenceVectors,const TAvaAxisList<FVector> & InAxisVectors)
```

[Разбор связанной реализации](symbols-0851.md#sym-850455)

<a id="sym-850460"></a>

## FAvaViewportAxisUtils::GetRotationAxisForVectorComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportAxisUtils.h, строка 42 · prototype

```
EAxis::Type FAvaViewportAxisUtils::GetRotationAxisForVectorComponent(int32 InComponent)
```

[Разбор связанной реализации](symbols-0851.md#sym-850456)

<a id="sym-850461"></a>

## AAvaViewportDataActor::AAvaViewportDataActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportDataActor.cpp, строка 5 · function

```
AAvaViewportDataActor::AAvaViewportDataActor()
```

AST · строки 5–11

```
7 Записывает в ViewportData.PostProcessInfo.Type значение EAvaViewportPostProcessType::None
8 Записывает в ViewportData.PostProcessInfo.Opacity значение 1.f
9 Записывает в ViewportData.VirtualSize значение FIntPoint::ZeroValue
10 Записывает в ViewportData.VirtualSizeAspectRatioState значение EAvaViewportVirtualSizeAspectRatioState::LockedToCamera
```

<a id="sym-850462"></a>

## AAvaViewportDataActor::AAvaViewportDataActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportDataActor.h, строка 21 · prototype

```
AAvaViewportDataActor::AAvaViewportDataActor()
```

[Разбор связанной реализации](symbols-0851.md#sym-850461)

<a id="sym-850463"></a>

## AAvaViewportDataActor::~AAvaViewportDataActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportDataActor.h, строка 23 · prototype

```
AAvaViewportDataActor::~AAvaViewportDataActor()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-850464"></a>

## AAvaViewportDataActor::IsLevelBoundsRelevant

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportDataActor.h, строка 26 · function

```
bool AAvaViewportDataActor::IsLevelBoundsRelevant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-850465"></a>

## AAvaViewportDataActor::CanChangeIsSpatiallyLoadedFlag

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportDataActor.h, строка 28 · function

```
bool AAvaViewportDataActor::CanChangeIsSpatiallyLoadedFlag() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–28

```
28 Возвращает false
```

<a id="sym-850466"></a>

## AAvaViewportDataActor::ActorTypeSupportsDataLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportDataActor.h, строка 34 · function

```
bool AAvaViewportDataActor::ActorTypeSupportsDataLayer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-850467"></a>

## UAvaViewportDataSubsystem::GetData

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportDataSubsystem.cpp, строка 7 · function

```
FAvaViewportData * UAvaViewportDataSubsystem::GetData()
```

AST · строки 7–17

```
9 Если (AAvaViewportDataActor* DataActor = GetDataActor())
11   Возвращает &DataActor->ViewportData
14 Вызывает ensureMsgf(false, TEXT("Failed to find or create data actor."))
16 Возвращает nullptr
```

<a id="sym-850468"></a>

## UAvaViewportDataSubsystem::ModifyDataSource

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportDataSubsystem.cpp, строка 19 · function

```
void UAvaViewportDataSubsystem::ModifyDataSource()
```

AST · строки 19–28

```
21 Если (AAvaViewportDataActor* DataActor = GetDataActor())
23   Вызывает DataActor->Modify()
24   Завершает вызов без значения
27 Вызывает ensureMsgf(false, TEXT("Failed to find or create data actor."))
```

<a id="sym-850469"></a>

## UAvaViewportDataSubsystem::GetGuidePresetProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportDataSubsystem.cpp, строка 30 · function

```
FAvaViewportGuidePresetProvider & UAvaViewportDataSubsystem::GetGuidePresetProvider()
```

Границы Ctags · строки 30–33

```
32 Возвращает GuidePresetProvider
```

<a id="sym-850470"></a>

## UAvaViewportDataSubsystem::GetDataActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportDataSubsystem.cpp, строка 35 · function

```
AAvaViewportDataActor * UAvaViewportDataSubsystem::GetDataActor()
```

AST · строки 35–65

```
37 Объявляет — AAvaViewportDataActor* DataActor = DataActorWeak.Get();
39 Если (!IsValid(DataActor))
41   Вызывает DataActorWeak.Reset()
43   Если (auto It = TActorIterator<AAvaViewportDataActor>(GetWorld()); It)
45     Записывает в DataActor значение *It
48   Если (!DataActor)
50     Объявляет — FActorSpawnParameters Params;
51     Записывает в Params.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
52     Записывает в Params.bHideFromSceneOutliner значение true
53     Записывает в Params.bNoFail значение true
55     Записывает в DataActor значение GetWorld()->SpawnActor<AAvaViewportDataActor>(Params)
58   Если (DataActor)
60     Записывает в DataActorWeak значение DataActor
64 Возвращает DataActor
```

<a id="sym-850471"></a>

## UAvaViewportDataSubsystem::DoesSupportWorldType

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportDataSubsystem.cpp, строка 67 · function

```
bool UAvaViewportDataSubsystem::DoesSupportWorldType(const EWorldType::Type InWorldType) const
```

AST · строки 67–72

```
69 Возвращает InWorldType == EWorldType::Editor || InWorldType == EWorldType::Inactive || InWorldType == EWorldType::PIE
```

<a id="sym-850472"></a>

## FAvaViewportGuideInfo::DeserializeJson

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportGuideInfo.cpp, строка 15 · function

```
bool FAvaViewportGuideInfo::DeserializeJson(const TSharedRef<FJsonObject> & InJsonObject,FAvaViewportGuideInfo & OutGuideInfo,const FVector2f & InViewportSize)
```

AST · строки 15–57

```
17 Объявляет — using namespace UE::AvaViewport::Private;
19 Объявляет — bool bValid = false;
21 Если (InJsonObject->HasField(IsHorizontalFieldName))
23   Записывает в OutGuideInfo.Orientation значение InJsonObject->GetBoolField(IsHorizontalFieldName) ? EOrientation::Orient_Horizontal : EOrientation::Orient_Vertical
27   Записывает в bValid значение true
30 Если (InJsonObject->HasField(OffsetFieldName))
32   Объявляет — const bool bIsHorizontal = OutGuideInfo.Orientation == EOrientation::Orient_Horizontal;
34   Записывает в OutGuideInfo.OffsetFraction значение InJsonObject->GetNumberField(OffsetFieldName) / (bIsHorizontal ? InViewportSize.Y : InViewportSize.X)
37   Записывает в bValid значение true
40 Если (InJsonObject->HasField(EnabledFieldName))
42   Записывает в OutGuideInfo.State значение InJsonObject->GetBoolField(EnabledFieldName) ? EAvaViewportGuideState::Enabled : EAvaViewportGuideState::Disabled
46   Записывает в bValid значение true
49 Если (InJsonObject->HasField(LockedFieldName))
51   Записывает в OutGuideInfo.bLocked значение InJsonObject->GetBoolField(LockedFieldName)
52   Записывает в bValid значение true
56 Возвращает bValid
```

<a id="sym-850473"></a>

## FAvaViewportGuideInfo::SerializeJson

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportGuideInfo.cpp, строка 59 · function

```
bool FAvaViewportGuideInfo::SerializeJson(const TSharedRef<FJsonObject> & InJsonObject,const FVector2f & InViewportSize) const
```

AST · строки 59–71

```
61 Объявляет — using namespace UE::AvaViewport::Private;
63 Объявляет — const bool bIsHorziontal = Orientation == EOrientation::Orient_Horizontal;
65 Вызывает InJsonObject->SetBoolField(IsHorizontalFieldName, bIsHorziontal)
66 Вызывает InJsonObject->SetNumberField(OffsetFieldName, FMath::RoundToInt(OffsetFraction * (bIsHorziontal ? InViewportSize.Y : InViewportSize.X)))
67 Вызывает InJsonObject->SetBoolField(EnabledFieldName, IsEnabled())
68 Вызывает InJsonObject->SetBoolField(LockedFieldName, bLocked)
70 Возвращает true
```

<a id="sym-850474"></a>

## UE::AvaViewport::Private::GetGuideConfigPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportGuidePresetProvider.cpp, строка 21 · function

```
FString UE::AvaViewport::Private::GetGuideConfigPath(bool bAllowCreate=true)
```

AST · строки 21–59

```
23 Объявляет — const FString& BasePath = GetDefault<UAvaViewportSettings>()->GuideConfigPath;
25 Если (FPaths::DirectoryExists(BasePath))
27   Возвращает BasePath
30 Объявляет — const FString ProjectPath = FPaths::ProjectDir() / BasePath;
32 Если (FPaths::DirectoryExists(ProjectPath))
34   Возвращает ProjectPath
37 Если (TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME))
39   Объявляет — const FString PluginPath = Plugin->GetBaseDir() / BasePath;
41   Если (FPaths::DirectoryExists(PluginPath))
43     Возвращает PluginPath
47 Если (bAllowCreate)
49   Объявляет — static const FString ConfigFolderStart = (FString(TEXT(".")) / FString(TEXT("Config")) / FString(TEXT("."))).RightChop(1).LeftChop(1);
51   Если (BasePath.StartsWith(ConfigFolderStart))
53     Вызывает IFileManager::Get().MakeDirectory(*ProjectPath, /* Create tree */ true)
54     Возвращает ProjectPath
58 Возвращает ""
```

<a id="sym-850475"></a>

## UE::AvaViewport::Private::GetPresetPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportGuidePresetProvider.cpp, строка 61 · function

```
FString UE::AvaViewport::Private::GetPresetPath(const FString & InPresetName)
```

AST · строки 61–64

```
63 Возвращает GetGuideConfigPath() / InPresetName / TEXT(".json")
```

<a id="sym-850476"></a>

## UE::AvaViewport::Private::LoadPreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportGuidePresetProvider.cpp, строка 66 · function

```
bool UE::AvaViewport::Private::LoadPreset(const FString & InPath,TArray<FAvaViewportGuideInfo> & OutGuides,const FVector2f InViewportSize)
```

AST · строки 66–119

```
68 Объявляет — FString FileJsonString;
70 Если (!FFileHelper::LoadFileToString(FileJsonString, *InPath))
72   Вызывает UE_LOGF(AvaViewportLog, Warning, "Motion Design Viewport Guide: LoadPreset() - Unable to load Json file: %ls", *InPath)
73   Возвращает false
76 Объявляет — const TSharedPtr<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(FileJsonString);
77 Объявляет — TSharedPtr<FJsonObject> RootObject;
79 Если (!FJsonSerializer::Deserialize(JsonReader.ToSharedRef(), RootObject))
81   Вызывает UE_LOGF(AvaViewportLog, Warning, "Motion Design Viewport Guide: LoadPreset() - Unable to parse file [%ls]. Json=[%ls]", *InPath, *FileJsonString)
82   Возвращает false
85 Если (!RootObject->HasTypedField<EJson::Array>(GuideListFieldName))
87   Вызывает UE_LOGF(AvaViewportLog, Warning, "Motion Design Viewport Guide: LoadPreset() - Malformed data in json [%ls]. Json=[%ls]", *InPath, *FileJsonString)
88   Возвращает false
91 Объявляет — TArray<TSharedPtr<FJsonValue>> JsonGuides = RootObject->GetArrayField(GuideListFieldName);
92 Объявляет — TArray<FAvaViewportGuideInfo> Guides = {};
94 Перебор — for (const TSharedPtr<FJsonValue>& JsonGuide : JsonGuides)
96   Если (TSharedPtr<FJsonObject> JsonGuideObject = JsonGuide->AsObject())
98     Объявляет — FAvaViewportGuideInfo GuideInfo;
100     Если (FAvaViewportGuideInfo::DeserializeJson(JsonGuideObject.ToSharedRef(), GuideInfo, InViewportSize))
102       Вызывает Guides.Add(MoveTemp(GuideInfo))
104     Иначе
106       Вызывает UE_LOGF(AvaViewportLog, Warning, "Motion Design Viewport Guide: LoadPreset() - Malformed data in guide json [%ls]. Json=[%ls]", *InPath, *FileJsonString)
107       Возвращает false
110   Иначе
112     Вызывает UE_LOGF(AvaViewportLog, Warning, "Motion Design Viewport Guide: LoadPreset() - Malformed data in json [%ls]. Json=[%ls]", *InPath, *FileJsonString)
113     Возвращает false
117 Записывает в OutGuides значение MoveTemp(Guides)
118 Возвращает true
```

<a id="sym-850477"></a>

## UE::AvaViewport::Private::SavePreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportGuidePresetProvider.cpp, строка 121 · function

```
bool UE::AvaViewport::Private::SavePreset(const FString & InPath,const TArray<FAvaViewportGuideInfo> & InGuides,const FVector2f InViewportSize)
```

AST · строки 121–159

```
123 Объявляет — TArray<TSharedPtr<FJsonValue>> JsonGuides;
124 Вызывает JsonGuides.Reserve(InGuides.Num())
126 Перебор — for (const FAvaViewportGuideInfo& Guide : InGuides)
128   Объявляет — TSharedRef<FJsonObject> JsonGuide = MakeShared<FJsonObject>();
130   Если (Guide.SerializeJson(JsonGuide, InViewportSize))
132     Вызывает JsonGuides.Add(MakeShared<FJsonValueObject>(JsonGuide))
134   Иначе
136     Вызывает UE_LOGF(AvaViewportLog, Warning, "Motion Design Viewport Guide: SavePreset() - Unable to create guide json [%ls]", *InPath)
140 Объявляет — TSharedRef<FJsonObject> RootObject = MakeShared<FJsonObject>();
141 Вызывает RootObject->SetArrayField(GuideListFieldName, JsonGuides)
143 Объявляет — FString FileJsonString;
144 Объявляет — const TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&FileJsonString);
146 Если (!FJsonSerializer::Serialize(RootObject, Writer))
148   Вызывает UE_LOGF(AvaViewportLog, Warning, "Motion Design Viewport Guide: SavePreset() - Unable to serialize [%ls]. Json=[%ls]", *InPath, *FileJsonString)
149   Возвращает false
152 Если (!FFileHelper::SaveStringToFile(FileJsonString, *InPath))
154   Вызывает UE_LOGF(AvaViewportLog, Warning, "Motion Design Viewport Guide: SavePreset() - Unable to save Json file: %ls", *InPath)
155   Возвращает false
158 Возвращает true
```

<a id="sym-850478"></a>

## FAvaViewportGuidePresetProvider::SaveGuidePreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportGuidePresetProvider.cpp, строка 162 · function

```
bool FAvaViewportGuidePresetProvider::SaveGuidePreset(const FString & InPresetName,const TArray<FAvaViewportGuideInfo> & InGuides,const FVector2f InViewportSize)
```

AST · строки 162–185

```
165 Объявляет — using namespace UE::AvaViewport::Private;
167 Объявляет — const FString Path = GetGuideConfigPath();
169 Если (Path.IsEmpty() || !FPaths::DirectoryExists(Path))
171   Возвращает false
174 Объявляет — const FString PresetFile = Path / InPresetName + TEXT(".json");
176 Если (!SavePreset(PresetFile, InGuides, InViewportSize))
178   Вызывает UE_LOGF(AvaViewportLog, Warning, "Motion Design Viewport Guide: SaveGuidePreset() - Failed [%ls]", *InPresetName)
179   Возвращает false
182 Записывает в LastAccessedGuidePresetName значение InPresetName
183 Вызывает UE_LOGF(AvaViewportLog, Log, "Motion Design Viewport Guide: SaveGuidePreset() - Success [%ls]", *InPresetName)
184 Возвращает true
```

<a id="sym-850479"></a>

## FAvaViewportGuidePresetProvider::LoadGuidePreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportGuidePresetProvider.cpp, строка 187 · function

```
bool FAvaViewportGuidePresetProvider::LoadGuidePreset(const FString & InPresetName,TArray<FAvaViewportGuideInfo> & OutGuides,const FVector2f InViewportSize)
```

AST · строки 187–213

```
190 Объявляет — using namespace UE::AvaViewport::Private;
192 Объявляет — const FString Path = GetGuideConfigPath();
194 Если (Path.IsEmpty() || !FPaths::DirectoryExists(Path))
196   Возвращает false
199 Объявляет — const FString PresetFile = Path / InPresetName + TEXT(".json");
201 Объявляет — TArray<FAvaViewportGuideInfo> LoadedGuides;
203 Если (!LoadPreset(PresetFile, LoadedGuides, InViewportSize))
205   Вызывает UE_LOGF(AvaViewportLog, Warning, "Motion Design Viewport Guide: LoadGuidePreset() - Failed [%ls]", *InPresetName)
206   Возвращает false
209 Записывает в OutGuides значение MoveTemp(LoadedGuides)
210 Записывает в LastAccessedGuidePresetName значение InPresetName
211 Вызывает UE_LOGF(AvaViewportLog, Log, "Motion Design Viewport Guide: LoadGuidePreset() - Success [%ls]", *InPresetName)
212 Возвращает true
```

<a id="sym-850480"></a>

## FAvaViewportGuidePresetProvider::RemoveGuidePreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportGuidePresetProvider.cpp, строка 215 · function

```
bool FAvaViewportGuidePresetProvider::RemoveGuidePreset(const FString & InPresetName)
```

AST · строки 215–234

```
217 Объявляет — using namespace UE::AvaViewport::Private;
219 Объявляет — const FString Path = GetGuideConfigPath(/* Allow Create */ false);
221 Если (Path.IsEmpty() || !FPaths::DirectoryExists(Path))
223   Возвращает false
226 Объявляет — const FString PresetFile = Path / InPresetName + TEXT(".json");
228 Если (!FPaths::FileExists(PresetFile))
230   Возвращает false
233 Возвращает IFileManager::Get().Delete(*PresetFile)
```

<a id="sym-850481"></a>

## FAvaViewportGuidePresetProvider::GetGuidePresetNames

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportGuidePresetProvider.cpp, строка 236 · function

```
TArray<FString> FAvaViewportGuidePresetProvider::GetGuidePresetNames()
```

AST · строки 236–271

```
238 Объявляет — using namespace UE::AvaViewport::Private;
240 Объявляет — const FString Path = GetGuideConfigPath();
242 Если (Path.IsEmpty() || !FPaths::DirectoryExists(Path))
244   Возвращает {}
247 Объявляет — static const FVector2f One = FVector2f(1.f, 1.f);
249 Объявляет — TArray<FString> JsonFiles;
250 Вызывает IFileManager::Get().FindFiles(JsonFiles, *Path, TEXT(".json"))
252 Объявляет — TArray<FString> PresetNames;
254 Перебор — for (const FString& JsonFile : JsonFiles)
256   Объявляет — const FString JsonFilePath = Path / JsonFile;
257   Объявляет — const FString PresetName = FPaths::GetBaseFilename(JsonFilePath, /* Remove Path */ true);
259   Объявляет — TArray<FAvaViewportGuideInfo> PresetGuides;
262   Если (!LoadPreset(JsonFilePath, PresetGuides, One))
264     Переходит к следующей итерации — continue;
267   Вызывает PresetNames.Add(PresetName)
270 Возвращает PresetNames
```

<a id="sym-850482"></a>

## FAvaViewportGuidePresetProvider::GetLastAccessedGuidePresetName

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportGuidePresetProvider.cpp, строка 273 · function

```
FString FAvaViewportGuidePresetProvider::GetLastAccessedGuidePresetName() const
```

AST · строки 273–276

```
275 Возвращает LastAccessedGuidePresetName
```

<a id="sym-850483"></a>

## FAvaViewportPostProcessManager::FAvaViewportPostProcessManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportPostProcessManager.cpp, строка 13 · function

```
FAvaViewportPostProcessManager::FAvaViewportPostProcessManager(TSharedRef<IAvaViewportClient> InAvaViewportClient)
```

AST · строки 13–23

```
15 Записывает в AvaViewportClientWeak значение InAvaViewportClient
17 Вызывает Visualizers.Emplace(EAvaViewportPostProcessType::Background, MakeShared<FAvaViewportBackgroundVisualizer>(InAvaViewportClient))
18 Вызывает Visualizers.Emplace(EAvaViewportPostProcessType::RedChannel, MakeShared<FAvaViewportChannelVisualizer>(InAvaViewportClient, EAvaViewportPostProcessType::RedChannel))
19 Вызывает Visualizers.Emplace(EAvaViewportPostProcessType::GreenChannel, MakeShared<FAvaViewportChannelVisualizer>(InAvaViewportClient, EAvaViewportPostProcessType::GreenChannel))
20 Вызывает Visualizers.Emplace(EAvaViewportPostProcessType::BlueChannel, MakeShared<FAvaViewportChannelVisualizer>(InAvaViewportClient, EAvaViewportPostProcessType::BlueChannel))
21 Вызывает Visualizers.Emplace(EAvaViewportPostProcessType::AlphaChannel, MakeShared<FAvaViewportChannelVisualizer>(InAvaViewportClient, EAvaViewportPostProcessType::AlphaChannel))
22 Вызывает Visualizers.Emplace(EAvaViewportPostProcessType::Checkerboard, MakeShared<FAvaViewportCheckerboardVisualizer>(InAvaViewportClient))
```

<a id="sym-850484"></a>

## FAvaViewportPostProcessManager::GetPostProcessInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportPostProcessManager.cpp, строка 25 · function

```
FAvaViewportPostProcessInfo * FAvaViewportPostProcessManager::GetPostProcessInfo() const
```

AST · строки 25–50

```
27 Объявляет — TSharedPtr<IAvaViewportClient> AvaViewportClient = AvaViewportClientWeak.Pin();
29 Если (!AvaViewportClient.IsValid())
31   Вызывает UE_LOGF(AvaViewportLog, Warning, "FAvaViewportPostProcessManager::GetPostProcessInfo: Invalid viewport client.")
32   Возвращает nullptr
35 Объявляет — UAvaViewportDataSubsystem* DataSubsystem = UAvaViewportDataSubsystem::Get(AvaViewportClient->GetViewportWorld());
37 Если (!DataSubsystem)
39   Вызывает UE_LOGF(AvaViewportLog, Warning, "FAvaViewportPostProcessManager::GetPostProcessInfo: Failed to find data subsystem.")
40   Возвращает nullptr
43 Если (FAvaViewportData* Data = DataSubsystem->GetData())
45   Возвращает &Data->PostProcessInfo
48 Вызывает UE_LOGF(AvaViewportLog, Warning, "FAvaViewportPostProcessManager::GetPostProcessInfo: Missing viewport data.")
49 Возвращает nullptr
```

<a id="sym-850485"></a>

## FAvaViewportPostProcessManager::UpdateSceneView

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportPostProcessManager.cpp, строка 52 · function

```
void FAvaViewportPostProcessManager::UpdateSceneView(FSceneView * InSceneView)
```

AST · строки 52–83

```
54 Объявляет — TSharedPtr<IAvaViewportClient> AvaViewportClient = AvaViewportClientWeak.Pin();
56 Если (!AvaViewportClient.IsValid())
58   Завершает вызов без значения
61 Объявляет — TSharedPtr<FAvaViewportPostProcessVisualizer> Visualizer = UE::AvaCore::CastSharedPtr<FAvaViewportPostProcessVisualizer>(GetActiveVisualizer());
63 Если (!Visualizer.IsValid())
65   Завершает вызов без значения
68 Объявляет — FVector2f PanOffset = FVector2f::ZeroVector;
70 Если (TSharedPtr<FAvaCameraZoomController> ZoomController = AvaViewportClient->GetZoomController())
72   Записывает в PanOffset значение ZoomController->GetPanOffsetFraction() * AvaViewportClient->GetViewportSize() * -1.f
75 Вызывает Visualizer->UpdateForViewport( AvaViewportClient->GetZoomedVisibleArea(), AvaViewportClient->GetViewportOffset(), AvaViewportClient->GetViewportWidgetSize(), PanOffset )
82 Вызывает Visualizer->ApplyToSceneView(InSceneView)
```

<a id="sym-850486"></a>

## FAvaViewportPostProcessManager::LoadPostProcessInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportPostProcessManager.cpp, строка 85 · function

```
void FAvaViewportPostProcessManager::LoadPostProcessInfo()
```

AST · строки 85–96

```
87 Объявляет — TSharedPtr<FAvaViewportPostProcessVisualizer> Visualizer = UE::AvaCore::CastSharedPtr<FAvaViewportPostProcessVisualizer>(GetActiveVisualizer());
89 Если (!Visualizer.IsValid())
91   Вызывает UE_LOGF(AvaViewportLog, Warning, "FAvaViewportPostProcessManager::LoadPostProcessInfo: Invalid visualizer.")
92   Завершает вызов без значения
95 Вызывает Visualizer->LoadPostProcessInfo()
```

<a id="sym-850487"></a>

## FAvaViewportPostProcessManager::GetType

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportPostProcessManager.cpp, строка 98 · function

```
EAvaViewportPostProcessType FAvaViewportPostProcessManager::GetType() const
```

AST · строки 98–106

```
100 Если (FAvaViewportPostProcessInfo* PostProcessInfo = GetPostProcessInfo())
102   Возвращает PostProcessInfo->Type
105 Возвращает EAvaViewportPostProcessType::None
```

<a id="sym-850488"></a>

## FAvaViewportPostProcessManager::SetType

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportPostProcessManager.cpp, строка 108 · function

```
void FAvaViewportPostProcessManager::SetType(EAvaViewportPostProcessType InType)
```

AST · строки 108–143

```
110 Объявляет — FAvaViewportPostProcessInfo* PostProcessInfo = GetPostProcessInfo();
112 Если (!PostProcessInfo)
114   Вызывает UE_LOGF(AvaViewportLog, Warning, "AvaViewportPostProcessManager::SetType: Invalid post process info.")
115   Завершает вызов без значения
118 Если (PostProcessInfo->Type == InType)
120   Завершает вызов без значения
123 Объявляет — TSharedPtr<FAvaViewportPostProcessVisualizer> NewVisualizer = UE::AvaCore::CastSharedPtr<FAvaViewportPostProcessVisualizer>(GetVisualizer(InType));
125 Если (NewVisualizer.IsValid() && !NewVisualizer->CanActivate(/* bInSilent */ false))
127   Вызывает UE_LOGF(AvaViewportLog, Warning, "AvaViewportPostProcessManager::SetType: Cannot activate new visualizer.")
128   Завершает вызов без значения
131 Если (TSharedPtr<FAvaViewportPostProcessVisualizer> CurrentVisualizer = UE::AvaCore::CastSharedPtr<FAvaViewportPostProcessVisualizer>(GetActiveVisualizer()))
133   Вызывает CurrentVisualizer->OnDeactivate()
136 Вызывает ModifyDataSource()
137 Записывает в PostProcessInfo->Type значение InType
139 Если (NewVisualizer.IsValid())
141   Вызывает NewVisualizer->OnActivate()
```

<a id="sym-850489"></a>

## FAvaViewportPostProcessManager::GetOpacity

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportPostProcessManager.cpp, строка 145 · function

```
float FAvaViewportPostProcessManager::GetOpacity()
```

AST · строки 145–154

```
147 Если (FAvaViewportPostProcessInfo* PostProcessInfo = GetPostProcessInfo())
149   Возвращает PostProcessInfo->Opacity
152 Вызывает UE_LOGF(AvaViewportLog, Warning, "FAvaViewportPostProcessManager::GetOpacity: Missing post process info.")
153 Возвращает 1.f
```

<a id="sym-850490"></a>

## FAvaViewportPostProcessManager::SetOpacity

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportPostProcessManager.cpp, строка 156 · function

```
void FAvaViewportPostProcessManager::SetOpacity(float InOpacity)
```

AST · строки 156–168

```
158 Если (FAvaViewportPostProcessInfo* PostProcessInfo = GetPostProcessInfo())
160   Вызывает ModifyDataSource()
161   Записывает в PostProcessInfo->Opacity значение InOpacity
162   Вызывает LoadPostProcessInfo()
164 Иначе
166   Вызывает UE_LOGF(AvaViewportLog, Warning, "FAvaViewportPostProcessManager::SetOpacity: Missing post process info.")
```

<a id="sym-850491"></a>

## FAvaViewportPostProcessManager::ModifyDataSource

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportPostProcessManager.cpp, строка 170 · function

```
void FAvaViewportPostProcessManager::ModifyDataSource()
```

AST · строки 170–189

```
172 Объявляет — TSharedPtr<IAvaViewportClient> AvaViewportClient = AvaViewportClientWeak.Pin();
174 Если (!AvaViewportClient.IsValid())
176   Вызывает UE_LOGF(AvaViewportLog, Warning, "FAvaViewportPostProcessManager::ModifyDataSource: Invalid viewport client.")
177   Завершает вызов без значения
180 Объявляет — UAvaViewportDataSubsystem* DataSubsystem = UAvaViewportDataSubsystem::Get(AvaViewportClient->GetViewportWorld());
182 Если (!DataSubsystem)
184   Вызывает UE_LOGF(AvaViewportLog, Warning, "FAvaViewportPostProcessManager::ModifyDataSource: Failed to find data subsystem.")
185   Завершает вызов без значения
188 Вызывает DataSubsystem->ModifyDataSource()
```

<a id="sym-850492"></a>

## FAvaViewportPostProcessManager::GetVisualizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportPostProcessManager.cpp, строка 191 · function

```
TSharedPtr<IAvaViewportPostProcessVisualizer> FAvaViewportPostProcessManager::GetVisualizer(EAvaViewportPostProcessType InType) const
```

AST · строки 191–204

```
193 Если (const TSharedPtr<IAvaViewportPostProcessVisualizer>* VisualizerPtr = Visualizers.Find(InType))
195   Возвращает *VisualizerPtr
198 Если (InType != EAvaViewportPostProcessType::None)
200   Вызывает UE_LOGF(AvaViewportLog, Warning, "FAvaViewportPostProcessManager::GetVisualizer: Missing visualizer.")
203 Возвращает nullptr
```

<a id="sym-850493"></a>

## FAvaViewportPostProcessManager::GetActiveVisualizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportPostProcessManager.cpp, строка 206 · function

```
TSharedPtr<IAvaViewportPostProcessVisualizer> FAvaViewportPostProcessManager::GetActiveVisualizer() const
```

AST · строки 206–214

```
208 Если (FAvaViewportPostProcessInfo* PostProcessInfo = GetPostProcessInfo())
210   Возвращает GetVisualizer(PostProcessInfo->Type)
213 Возвращает nullptr
```

<a id="sym-850494"></a>

## UAvaViewportSettings::UAvaViewportSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportSettings.cpp, строка 5 · function

```
UAvaViewportSettings::UAvaViewportSettings()
```

AST · строки 5–59

```
7 Записывает в CategoryName значение TEXT("Motion Design")
8 Записывает в SectionName значение TEXT("Viewport")
10 Записывает в bEnableViewportOverlay значение true
11 Записывает в bEnableBoundingBoxes значение true
12 Записывает в ViewportBackgroundMaterial значение TSoftObjectPtr<UMaterial>(FSoftObjectPath(TEXT("/Script/Engine.Material'/Avalanche/EditorResources/M_Backplate.M_Backplate'")))
13 Записывает в ViewportCheckerboardMaterial значение TSoftObjectPtr<UMaterial>(FSoftObjectPath(TEXT("/Script/Engine.Material'/Avalanche/EditorResources/M_Checkerboard.M_Checkerboard'")))
14 Записывает в ViewportCheckerboardColor0 значение FLinearColor(FVector3f(0.048172f))
15 Записывает в ViewportCheckerboardColor1 значение FLinearColor(FVector3f(0.177888f))
16 Записывает в ViewportCheckerboardSize значение 8.0f
18 Записывает в bGridEnabled значение false
19 Записывает в bGridAlwaysVisible значение false
20 Записывает в GridSize значение 50
21 Записывает в GridColor значение FLinearColor(0.6f, 0.0f, 0.0f, 0.4f)
22 Записывает в GridThickness значение 1.f
24 Записывает в bPixelGridEnabled значение true
25 Записывает в PixelGridColor значение FLinearColor(0.5f, 0.5f, 0.5f, 0.4f)
27 Записывает в SnapState значение static_cast<int32>(EAvaViewportSnapState::Off)
28 Записывает в bSnapIndicatorsEnabled значение true
29 Записывает в SnapIndicatorColor значение FLinearColor::Red
30 Записывает в SnapIndicatorThickness значение 2.f
32 Записывает в bGuidesEnabled значение true
33 Записывает в GuideConfigPath значение (FString(TEXT(".")) / FString(TEXT("Config")) / FString(TEXT("Guides"))).RightChop(1)
34 Записывает в EnabledGuideColor значение FLinearColor(0.f, 1.f, 1.f, 1.f)
35 Записывает в EnabledLockedGuideColor значение FLinearColor(0.f, 0.5f, 0.5f, 1.f)
36 Записывает в DisabledGuideColor значение FLinearColor(1.f, 0.f, 0.f, 1.f)
37 Записывает в DisabledLockedGuideColor значение FLinearColor(0.5f, 0.f, 0.f, 1.f)
38 Записывает в DraggedGuideColor значение FLinearColor(1.f, 1.f, 0.f, 1.f)
39 Записывает в SnappedToGuideColor значение FLinearColor(0.f, 1.f, 0.f, 1.f)
40 Записывает в GuideThickness значение 1.f
42 Записывает в bSafeFramesEnabled значение false
44 Записывает в bEnableShapesEditorOverlay значение false
45 Записывает в ShapeEditorOverlayType значение EAvaShapeEditorOverlayType::ComponentVisualizerOnly
47 Вызывает SafeFrames.SetNum(2)
48 Записывает в SafeFrames[0].ScreenPercentage значение 80
49 Записывает в SafeFrames[0].Color значение FLinearColor::Green
50 Записывает в SafeFrames[0].Color.A значение 0.6f
51 Записывает в SafeFrames[0].Thickness значение 1.f
53 Записывает в SafeFrames[1].ScreenPercentage значение 90
54 Записывает в SafeFrames[1].Color значение FLinearColor::Green
55 Записывает в SafeFrames[1].Color.A значение 0.6f
56 Записывает в SafeFrames[1].Thickness значение 1.f
58 Записывает в CameraBoundsShadeColor значение FLinearColor(0.0f, 0.0f, 0.0f, 0.8f)
```

<a id="sym-850495"></a>

## UAvaViewportSettings::GetSnapState

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportSettings.cpp, строка 61 · function

```
EAvaViewportSnapState UAvaViewportSettings::GetSnapState() const
```

AST · строки 61–64

```
63 Возвращает static_cast<EAvaViewportSnapState>(SnapState)
```

<a id="sym-850496"></a>

## UAvaViewportSettings::HasSnapState

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportSettings.cpp, строка 66 · function

```
bool UAvaViewportSettings::HasSnapState(EAvaViewportSnapState InSnapState)
```

AST · строки 66–69

```
68 Возвращает (static_cast<int32>(InSnapState) & SnapState) > 0
```

<a id="sym-850497"></a>

## UAvaViewportSettings::SetSnapState

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportSettings.cpp, строка 71 · function

```
void UAvaViewportSettings::SetSnapState(EAvaViewportSnapState InSnapState)
```

AST · строки 71–74

```
73 Записывает в SnapState значение static_cast<int32>(InSnapState)
```

<a id="sym-850498"></a>

## UAvaViewportSettings::BroadcastSettingChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportSettings.cpp, строка 76 · function

```
void UAvaViewportSettings::BroadcastSettingChanged(FName InSettingName)
```

Передаёт управление OnChange.Broadcast с аргументами this, InSettingName. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает OnChange.Broadcast(this, InSettingName)
```

<a id="sym-850499"></a>

## UAvaViewportSettings::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportSettings.cpp, строка 81 · function

```
void UAvaViewportSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 81–91

```
83 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
85 Объявляет — const FName MemberName = PropertyChangedEvent.GetMemberPropertyName();
87 Если (MemberName != NAME_None)
89   Вызывает BroadcastSettingChanged(MemberName)
```

<a id="sym-850500"></a>

## FAvaViewportUtils::RegisterViewportClientCaster

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportUtils.cpp, строка 19 · function

```
FDelegateHandle FAvaViewportUtils::RegisterViewportClientCaster(FAvaViewportClientCastDelegate::TFuncType InFunction)
```

AST · строки 19–27

```
21 Объявляет — using namespace UE::AvaViewport::Private;
23 Объявляет — FAvaViewportClientCastDelegate& NewDelegate = ViewportClientCasterRegistry.AddDefaulted_GetRef();
24 Вызывает NewDelegate.BindStatic(InFunction)
26 Возвращает NewDelegate.GetHandle()
```

<a id="sym-850501"></a>

## FAvaViewportUtils::UnregisterViewportClientCaster

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportUtils.cpp, строка 29 · function

```
void FAvaViewportUtils::UnregisterViewportClientCaster(FDelegateHandle InDelegateHandle)
```

AST · строки 29–38

```
31 Объявляет — using namespace UE::AvaViewport::Private;
33 Вызывает ViewportClientCasterRegistry.RemoveAll( [InDelegateHandle](const FAvaViewportClientCastDelegate& InElement) { return InElement.GetHandle() == InDelegateHandle; })
```

<a id="sym-850502"></a>

## FAvaViewportUtils::UnregisterViewportClientCaster::__anon01764e7b0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportUtils.cpp, строка 35 · function

```
FAvaViewportUtils::UnregisterViewportClientCaster::__anon01764e7b0102(const FAvaViewportClientCastDelegate& InElement)
```

Лямбда AST · строки 35–37

```
34 Захват лямбды — [InDelegateHandle]
36 Возвращает InElement.GetHandle() == InDelegateHandle
```

<a id="sym-850503"></a>

## FAvaViewportUtils::RegisterViewportCaster

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportUtils.cpp, строка 40 · function

```
FDelegateHandle FAvaViewportUtils::RegisterViewportCaster(FAvaViewportCastDelegate::TFuncType InFunction)
```

AST · строки 40–48

```
42 Объявляет — using namespace UE::AvaViewport::Private;
44 Объявляет — FAvaViewportCastDelegate& NewDelegate = ViewportCasterRegistry.AddDefaulted_GetRef();
45 Вызывает NewDelegate.BindStatic(InFunction)
47 Возвращает NewDelegate.GetHandle()
```

<a id="sym-850504"></a>

## FAvaViewportUtils::UnregisterViewportCaster

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportUtils.cpp, строка 50 · function

```
void FAvaViewportUtils::UnregisterViewportCaster(FDelegateHandle InDelegateHandle)
```

AST · строки 50–59

```
52 Объявляет — using namespace UE::AvaViewport::Private;
54 Вызывает ViewportCasterRegistry.RemoveAll( [InDelegateHandle](const FAvaViewportCastDelegate& InElement) { return InElement.GetHandle() == InDelegateHandle; })
```

<a id="sym-850505"></a>

## FAvaViewportUtils::UnregisterViewportCaster::__anon01764e7b0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportUtils.cpp, строка 56 · function

```
FAvaViewportUtils::UnregisterViewportCaster::__anon01764e7b0202(const FAvaViewportCastDelegate& InElement)
```

Лямбда AST · строки 56–58

```
55 Захват лямбды — [InDelegateHandle]
57 Возвращает InElement.GetHandle() == InDelegateHandle
```

<a id="sym-850506"></a>

## FAvaViewportUtils::GetAsAvaViewportClient

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportUtils.cpp, строка 61 · function

```
TSharedPtr<IAvaViewportClient> FAvaViewportUtils::GetAsAvaViewportClient(FEditorViewportClient * InViewportClient)
```

AST · строки 61–93

```
63 Если (!InViewportClient)
65   Возвращает nullptr
68 Объявляет — using namespace UE::AvaViewport::Private;
70 Перебор — for (const FAvaViewportClientCastDelegate& CastDelegate : ViewportClientCasterRegistry)
72   Если (CastDelegate.IsBound())
74     Если (TSharedPtr<IAvaViewportClient> AvaViewportClient = CastDelegate.Execute(InViewportClient))
76       Возвращает AvaViewportClient
81 Если (FEditorViewportClientUtilityWrapper::IsValidLevelEditorViewportClient(InViewportClient))
83   Если (TSharedPtr<SEditorViewport> ViewportWidget = InViewportClient->GetEditorViewportWidget())
85     Если (TSharedPtr<FEditorViewportClient> ViewportClientShared = ViewportWidget->GetViewportClient())
87       Возвращает MakeShared<FEditorViewportClientUtilityWrapper>(ViewportClientShared)
92 Возвращает nullptr
```

<a id="sym-850507"></a>

## FAvaViewportUtils::GetAsEditorViewportClient

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportUtils.cpp, строка 95 · function

```
FEditorViewportClient * FAvaViewportUtils::GetAsEditorViewportClient(FViewport * InViewport)
```

AST · строки 95–116

```
97 Если (!InViewport)
99   Возвращает nullptr
102 Объявляет — using namespace UE::AvaViewport::Private;
104 Перебор — for (const FAvaViewportCastDelegate& CastDelegate : ViewportCasterRegistry)
106   Если (CastDelegate.IsBound())
108     Если (FEditorViewportClient* EditorViewportClient = CastDelegate.Execute(InViewport))
110       Возвращает EditorViewportClient
115 Возвращает FEditorViewportClientUtilityWrapper::GetValidLevelEditorViewportClient(InViewport)
```

<a id="sym-850508"></a>

## FAvaViewportUtils::GetAvaViewportClient

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportUtils.cpp, строка 118 · function

```
TSharedPtr<IAvaViewportClient> FAvaViewportUtils::GetAvaViewportClient(FViewport * InViewport)
```

AST · строки 118–126

```
120 Если (FEditorViewportClient* EditorViewportClient = GetAsEditorViewportClient(InViewport))
122   Возвращает GetAsAvaViewportClient(EditorViewportClient)
125 Возвращает nullptr
```

<a id="sym-850509"></a>

## FAvaViewportUtils::IsValidViewportSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportUtils.cpp, строка 128 · function

```
bool FAvaViewportUtils::IsValidViewportSize(const FVector2f & InViewportSize)
```

AST с фрагментами · строки 128–136

```
130 Возвращает InViewportSize.X > 0 && InViewportSize.Y > 0 && !FMath::IsNearlyZero(InViewportSize.X) && !FMath::IsNearlyZero(InViewportSize.Y)
132 Ветка препроцессора — #if ENABLE_NAN_DIAGNOSTIC
133   Фрагмент с неоднозначным синтаксисом — && !FMath::IsNaN(InViewportSize.X) && !FMath::IsNaN(InViewportSize.Y)
135 Операция — ;
```

<a id="sym-850510"></a>

## FAvaViewportUtils::IsValidViewportSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportUtils.cpp, строка 138 · function

```
bool FAvaViewportUtils::IsValidViewportSize(const FIntPoint & InViewportSize)
```

AST · строки 138–141

```
140 Возвращает InViewportSize.X > 0 && InViewportSize.Y > 0
```

<a id="sym-850511"></a>

## FAvaViewportUtils::CalcFOV

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportUtils.cpp, строка 143 · function

```
float FAvaViewportUtils::CalcFOV(float InViewportDimension,float InDistance)
```

AST · строки 143–151

```
145 Если (InViewportDimension < 0 || FMath::IsNearlyZero(InViewportDimension))
147   Возвращает 0.f
150 Возвращает FMath::RadiansToDegrees(2.f * FMath::Atan(InViewportDimension * 0.5f / InDistance))
```

<a id="sym-850512"></a>

## FAvaViewportUtils::GetViewportViewTransform

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportUtils.cpp, строка 153 · function

```
FTransform FAvaViewportUtils::GetViewportViewTransform(FEditorViewportClient * InViewportClient)
```

AST · строки 153–176

```
155 Если (!InViewportClient)
157   Возвращает FTransform::Identity
160 Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues(InViewportClient->Viewport, InViewportClient->GetScene(), InViewportClient->EngineShowFlags) .SetRealtimeUpdate(InViewportClient->IsRealtime()));
164 Объявляет — FSceneView* const View = InViewportClient->CalcSceneView(&ViewFamily);
166 Если (!View)
168   Возвращает FTransform::Identity
171 Возвращает FTransform( View->ViewRotation, View->ViewLocation, FVector::OneVector )
```

<a id="sym-850513"></a>

## FAvaViewportUtils::GetFrustumSizeAtDistance

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportUtils.cpp, строка 178 · function

```
FVector2D FAvaViewportUtils::GetFrustumSizeAtDistance(float InHorizontalFoVDegrees,float InAspectRatio,double InDistance)
```

AST · строки 178–185

```
180 Объявляет — const double HozHalfAngleInRadians = FMath::DegreesToRadians(static_cast<double>(InHorizontalFoVDegrees) * 0.5);
181 Объявляет — const double Width = InDistance * FMath::Tan(HozHalfAngleInRadians) * 2.0;
182 Объявляет — const double Height = Width / static_cast<double>(InAspectRatio);
184 Возвращает {Width, Height}
```

<a id="sym-850514"></a>

## FAvaViewportUtils::ViewportPositionToWorldPositionPerspective

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportUtils.cpp, строка 187 · function

```
FVector FAvaViewportUtils::ViewportPositionToWorldPositionPerspective(const FVector2f & InViewportSize,const FVector2f & InViewportPosition,const FVector & InViewLocation,const FRotator & InViewRotation,float InHorizontalFoVDegrees,double InDistance)
```

AST · строки 187–209

```
191 Объявляет — const FVector2D FrustrumSize = FAvaViewportUtils::GetFrustumSizeAtDistance(InHorizontalFoVDegrees, InViewportSize.X / InViewportSize.Y, InDistance);
193 Объявляет — const FVector WorldOffset = { InDistance, FMath::GetMappedRangeValueUnclamped<double>( FVector2D(0, InViewportSize.X), {FrustrumSize.X * -0.5, FrustrumSize.X * 0.5}, InViewportPosition.X ), // Vertical axis is up in the world, but down in the viewport FMath::GetMappedRangeValueUnclamped<double>( FVector2D(0, InViewportSize.Y), {FrustrumSize.Y * 0.5, FrustrumSize.Y * -0.5}, InViewportPosition.Y ) };
208 Возвращает InViewLocation + InViewRotation.RotateVector(WorldOffset)
```

<a id="sym-850515"></a>

## FAvaViewportUtils::ViewportPositionToWorldPositionOrthographic

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportUtils.cpp, строка 211 · function

```
FVector FAvaViewportUtils::ViewportPositionToWorldPositionOrthographic(const FVector2f & InViewportSize,const FVector2f & InViewportPosition,const FVector & InViewLocation,const FRotator & InViewRotation,float InOrthoWidth,double InDistance)
```

AST · строки 211–233

```
215 Объявляет — const FVector2f OrthoSize = FVector2f(InOrthoWidth, InOrthoWidth * InViewportSize.Y / InViewportSize.X);
217 Объявляет — const FVector WorldOffset = { InDistance, FMath::GetMappedRangeValueUnclamped<double>( FVector2D(0, InViewportSize.X), {OrthoSize.X * -0.5, OrthoSize.X * 0.5}, InViewportPosition.X ), // Vertical axis is up in the world, but down in the viewport FMath::GetMappedRangeValueUnclamped<double>( FVector2D(0, InViewportSize.Y), {OrthoSize.Y * 0.5, OrthoSize.Y * -0.5}, InViewportPosition.Y ) };
232 Возвращает InViewLocation + InViewRotation.RotateVector(WorldOffset)
```

<a id="sym-850516"></a>

## FAvaViewportUtils::WorldPositionToViewportPositionPerspective

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportUtils.cpp, строка 235 · function

```
void FAvaViewportUtils::WorldPositionToViewportPositionPerspective(const FVector2f & InViewportSize,const FVector & InWorldPosition,const FVector & InViewLocation,const FRotator & InViewRotation,float InHorizontalFoVDegrees,FVector2f & OutViewportPosition,double & OutDistance)
```

AST · строки 235–256

```
239 Объявляет — const FTransform ViewTransform(InViewRotation, InViewLocation);
240 Объявляет — const FVector TransformedPosition = ViewTransform.InverseTransformPositionNoScale(InWorldPosition);
241 Объявляет — const FVector2D FrustumSize = FAvaViewportUtils::GetFrustumSizeAtDistance(InHorizontalFoVDegrees, InViewportSize.X / InViewportSize.Y, TransformedPosition.X);
243 Записывает в OutViewportPosition.X значение FMath::GetMappedRangeValueUnclamped<float>( FVector2f(-FrustumSize.X * 0.5, FrustumSize.X * 0.5), {0.f, InViewportSize.X}, TransformedPosition.Y )
249 Записывает в OutViewportPosition.Y значение FMath::GetMappedRangeValueUnclamped<float>( FVector2f(FrustumSize.Y * 0.5, -FrustumSize.Y * 0.5), {0.f, InViewportSize.Y}, TransformedPosition.Z )
255 Записывает в OutDistance значение TransformedPosition.X
```

<a id="sym-850517"></a>

## FAvaViewportUtils::WorldPositionToViewportPositionOrthographic

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaViewportUtils.cpp, строка 258 · function

```
void FAvaViewportUtils::WorldPositionToViewportPositionOrthographic(const FVector2f & InViewportSize,const FVector & InWorldPosition,const FVector & InViewLocation,const FRotator & InViewRotation,float InOrthoWidth,FVector2f & OutViewportPosition,double & OutDistance)
```

AST · строки 258–279

```
262 Объявляет — const FTransform ViewTransform(InViewRotation, InViewLocation);
263 Объявляет — const FVector TransformedPosition = ViewTransform.InverseTransformPositionNoScale(InWorldPosition);
264 Объявляет — const FVector2f OrthoSize = {InOrthoWidth, InOrthoWidth / InViewportSize.X * InViewportSize.Y};
266 Записывает в OutViewportPosition.X значение FMath::GetMappedRangeValueUnclamped<float>( FVector2f(-OrthoSize.X * 0.5, OrthoSize.X * 0.5), {0.f, InViewportSize.X}, TransformedPosition.Y )
272 Записывает в OutViewportPosition.Y значение FMath::GetMappedRangeValueUnclamped<float>( FVector2f(OrthoSize.Y * 0.5, -OrthoSize.Y * 0.5), {0.f, InViewportSize.Y}, TransformedPosition.Z )
278 Записывает в OutDistance значение TransformedPosition.X
```

<a id="sym-850518"></a>

## FAvaVisibleArea::FAvaVisibleArea

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaVisibleArea.cpp, строка 6 · function

```
FAvaVisibleArea::FAvaVisibleArea()
```

AST · строки 6–9

```
7 Инициализирует — : FAvaVisibleArea(FVector2f::ZeroVector, FVector2f::ZeroVector, FVector2f::ZeroVector, 1.f)
8 Пустое тело функции.
```

<a id="sym-850519"></a>

## FAvaVisibleArea::FAvaVisibleArea

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaVisibleArea.cpp, строка 11 · function

```
FAvaVisibleArea::FAvaVisibleArea(const FVector2f & InAbsoluteSize)
```

AST · строки 11–14

```
12 Инициализирует — : FAvaVisibleArea(FVector2f::ZeroVector, InAbsoluteSize, InAbsoluteSize, 1.f)
13 Пустое тело функции.
```

<a id="sym-850520"></a>

## FAvaVisibleArea::FAvaVisibleArea

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaVisibleArea.cpp, строка 16 · function

```
FAvaVisibleArea::FAvaVisibleArea(const FVector2f & InAbsoluteSize,float InDPIScale)
```

AST · строки 16–19

```
17 Инициализирует — : FAvaVisibleArea(FVector2f::ZeroVector, InAbsoluteSize, InAbsoluteSize, InDPIScale)
18 Пустое тело функции.
```

<a id="sym-850521"></a>

## FAvaVisibleArea::FAvaVisibleArea

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaVisibleArea.cpp, строка 21 · function

```
FAvaVisibleArea::FAvaVisibleArea(const FVector2f & InOffset,const FVector2f & InVisibleSize,const FVector2f & InAbsoluteSize,float InDPIScale)
```

AST · строки 21–27

```
22 Инициализирует — : Offset(InOffset) , VisibleSize(InVisibleSize) , AbsoluteSize(InAbsoluteSize) , DPIScale(InDPIScale)
26 Пустое тело функции.
```

<a id="sym-850522"></a>

## FAvaVisibleArea::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaVisibleArea.cpp, строка 29 · function

```
bool FAvaVisibleArea::IsValid() const
```

AST с фрагментами · строки 29–41

```
31 Возвращает FAvaViewportUtils::IsValidViewportSize(AbsoluteSize) && FAvaViewportUtils::IsValidViewportSize(VisibleSize) #if ENABLE_NAN_DIAGNOSTIC && !FMath::IsNaN(Offset.X) && !FMath::IsNaN(Offset.Y) #endif && DPIScale > 0 && !FMath::IsNearlyZero(DPIScale)
37 Ветка препроцессора — #if ENABLE_NAN_DIAGNOSTIC
38   Фрагмент с неоднозначным синтаксисом — && !FMath::IsNaN(DPIScale)
40 Операция — ;
```

<a id="sym-850523"></a>

## FAvaVisibleArea::IsAbsoluteView

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaVisibleArea.cpp, строка 43 · function

```
bool FAvaVisibleArea::IsAbsoluteView() const
```

AST · строки 43–46

```
45 Возвращает IsAbsoluteSize() && IsCentered()
```

<a id="sym-850524"></a>

## FAvaVisibleArea::IsModifiedView

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaVisibleArea.cpp, строка 48 · function

```
bool FAvaVisibleArea::IsModifiedView() const
```

AST · строки 48–51

```
50 Возвращает !IsAbsoluteView()
```

<a id="sym-850525"></a>

## FAvaVisibleArea::IsAbsoluteSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaVisibleArea.cpp, строка 53 · function

```
bool FAvaVisibleArea::IsAbsoluteSize() const
```

AST · строки 53–57

```
55 Возвращает FMath::IsNearlyEqual(VisibleSize.X, AbsoluteSize.X) && FMath::IsNearlyEqual(VisibleSize.Y, AbsoluteSize.Y)
```

<a id="sym-850526"></a>

## FAvaVisibleArea::IsZoomedView

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaVisibleArea.cpp, строка 59 · function

```
bool FAvaVisibleArea::IsZoomedView() const
```

AST · строки 59–62

```
61 Возвращает !IsAbsoluteSize()
```

<a id="sym-850527"></a>

## FAvaVisibleArea::IsCentered

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaVisibleArea.cpp, строка 64 · function

```
bool FAvaVisibleArea::IsCentered() const
```

AST · строки 64–68

```
66 Возвращает FMath::IsNearlyZero(Offset.X) && FMath::IsNearlyZero(Offset.Y)
```

<a id="sym-850528"></a>

## FAvaVisibleArea::IsOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaVisibleArea.cpp, строка 70 · function

```
bool FAvaVisibleArea::IsOffset() const
```

AST · строки 70–73

```
72 Возвращает !IsCentered()
```

<a id="sym-850529"></a>

## FAvaVisibleArea::GetVisibleAreaFraction

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaVisibleArea.cpp, строка 75 · function

```
float FAvaVisibleArea::GetVisibleAreaFraction() const
```

AST · строки 75–83

```
77 Если (FMath::IsNearlyZero(AbsoluteSize.X))
79   Возвращает 1.f
82 Возвращает VisibleSize.X / AbsoluteSize.X
```

<a id="sym-850530"></a>

## FAvaVisibleArea::GetInvisibleAreaFraction

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaVisibleArea.cpp, строка 85 · function

```
float FAvaVisibleArea::GetInvisibleAreaFraction() const
```

AST · строки 85–93

```
87 Если (FMath::IsNearlyZero(AbsoluteSize.X))
89   Возвращает 0.f
92 Возвращает 1.f - (VisibleSize.X / AbsoluteSize.X)
```

<a id="sym-850531"></a>

## FAvaVisibleArea::GetVisiblePosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaVisibleArea.cpp, строка 95 · function

```
FVector2f FAvaVisibleArea::GetVisiblePosition(const FVector2f & AbsolutePosition) const
```

AST · строки 95–107

```
97 Если (IsAbsoluteView())
99   Возвращает AbsolutePosition
102 Объявляет — FVector2f VisiblePosition = AbsolutePosition;
103 Обновляет VisiblePosition операцией -= с Offset
104 Обновляет VisiblePosition операцией /= с GetVisibleAreaFraction()
106 Возвращает VisiblePosition
```

<a id="sym-850532"></a>

## FAvaVisibleArea::GetDPIScaledVisiblePosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaVisibleArea.cpp, строка 109 · function

```
FVector2f FAvaVisibleArea::GetDPIScaledVisiblePosition(const FVector2f & AbsolutePosition) const
```

AST · строки 109–121

```
111 Если (IsAbsoluteView())
113   Возвращает AbsolutePosition * DPIScale
116 Объявляет — FVector2f VisiblePosition = AbsolutePosition;
117 Обновляет VisiblePosition операцией -= с Offset / DPIScale
118 Обновляет VisiblePosition операцией /= с GetVisibleAreaFraction()
120 Возвращает VisiblePosition * DPIScale
```

<a id="sym-850533"></a>

## FAvaVisibleArea::GetAbsolutePosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaVisibleArea.cpp, строка 123 · function

```
FVector2f FAvaVisibleArea::GetAbsolutePosition(const FVector2f & VisiblePosition) const
```

AST · строки 123–135

```
125 Если (IsAbsoluteView())
127   Возвращает VisiblePosition
130 Объявляет — FVector2f AbsolutePosition = VisiblePosition;
131 Обновляет AbsolutePosition операцией *= с GetVisibleAreaFraction()
132 Обновляет AbsolutePosition операцией += с Offset
134 Возвращает AbsolutePosition
```

<a id="sym-850534"></a>

## FAvaVisibleArea::GetDPIScaledAbsolutePosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaVisibleArea.cpp, строка 137 · function

```
FVector2f FAvaVisibleArea::GetDPIScaledAbsolutePosition(const FVector2f & VisiblePosition) const
```

AST · строки 137–149

```
139 Если (IsAbsoluteView())
141   Возвращает VisiblePosition / DPIScale
144 Объявляет — FVector2f AbsolutePosition = VisiblePosition;
145 Обновляет AbsolutePosition операцией *= с GetVisibleAreaFraction()
146 Обновляет AbsolutePosition операцией += с Offset * DPIScale
148 Возвращает AbsolutePosition / DPIScale
```

<a id="sym-850535"></a>

## FAvaVisibleArea::GetVisibleAreaCenter

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaVisibleArea.cpp, строка 151 · function

```
FVector2f FAvaVisibleArea::GetVisibleAreaCenter() const
```

AST · строки 151–154

```
153 Возвращает VisibleSize * 0.5f
```

<a id="sym-850536"></a>

## FAvaVisibleArea::GetAbsoluteVisibleAreaCenter

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaVisibleArea.cpp, строка 156 · function

```
FVector2f FAvaVisibleArea::GetAbsoluteVisibleAreaCenter() const
```

AST · строки 156–159

```
158 Возвращает Offset + VisibleSize * 0.5f
```

<a id="sym-850537"></a>

## FAvaVisibleArea::GetAbsoluteAreaCenter

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaVisibleArea.cpp, строка 161 · function

```
FVector2f FAvaVisibleArea::GetAbsoluteAreaCenter() const
```

AST · строки 161–164

```
163 Возвращает AbsoluteSize * 0.5f
```

<a id="sym-850538"></a>

## FAvaVisibleArea::GetInvisibleSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvaVisibleArea.cpp, строка 166 · function

```
FVector2f FAvaVisibleArea::GetInvisibleSize() const
```

AST · строки 166–169

```
168 Возвращает AbsoluteSize - VisibleSize
```

<a id="sym-850539"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvalancheViewportModule.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(AvaViewportLog)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-850540"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/AvalancheViewportModule.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(AvaViewportLog,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-850541"></a>

## UE::AvaViewport::Private::GetFOVForZoomLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaCameraZoomController.cpp, строка 42 · function

```
float UE::AvaViewport::Private::GetFOVForZoomLevel(float InDefaultFOV,uint8 InZoomLevel)
```

AST · строки 42–47

```
44 Возвращает 2.f * FMath::RadiansToDegrees(FMath::Atan( FMath::Tan(FMath::DegreesToRadians(InDefaultFOV * 0.5f)) / ZoomLevels[InZoomLevel] ))
```

<a id="sym-850542"></a>

## UE::AvaViewport::Private::GetZoomLevelForFOV

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaCameraZoomController.cpp, строка 53 · function

```
uint8 UE::AvaViewport::Private::GetZoomLevelForFOV(float InDefaultFOV,float InFOV)
```

AST · строки 53–66

```
55 Цикл — for (uint8 ZoomLevel = 1; ZoomLevel < ZoomLevels.Num(); ++ZoomLevel)
57   Объявляет — const float ZoomFOV = GetFOVForZoomLevel(InDefaultFOV, ZoomLevel);
59   Если (ZoomFOV < InFOV)
61     Возвращает ZoomLevel - 1
65 Возвращает ZoomLevels.Num() - 1
```

<a id="sym-850543"></a>

## FAvaCameraZoomController::IsCameraZoomPossible

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaCameraZoomController.cpp, строка 69 · function

```
bool FAvaCameraZoomController::IsCameraZoomPossible()
```

Возвращает результат применения оператора ! к GEditor->PlayWorld.

AST · строки 69–72

```
71 Возвращает !GEditor->PlayWorld
```

<a id="sym-850544"></a>

## FAvaCameraZoomController::FAvaCameraZoomController

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaCameraZoomController.cpp, строка 74 · function

```
FAvaCameraZoomController::FAvaCameraZoomController(TSharedRef<IAvaViewportClient> InAvaViewportClient,float InFallbackFOV)
```

AST · строки 74–82

```
75 Инициализирует — : FallbackFOV(InFallbackFOV)
77 Записывает в AvaViewportClientWeak значение InAvaViewportClient
78 Записывает в bIsPanning значение false
79 Записывает в CachedVisibleArea значение FAvaVisibleArea()
80 Записывает в CachedZoomedVisibleArea значение FAvaVisibleArea()
81 Вызывает Reset()
```

<a id="sym-850545"></a>

## FAvaCameraZoomController::CanZoom

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaCameraZoomController.cpp, строка 84 · function

```
bool FAvaCameraZoomController::CanZoom() const
```

Возвращает результат IsCameraZoomPossible без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает IsCameraZoomPossible()
```

<a id="sym-850546"></a>

## FAvaCameraZoomController::SetZoomLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaCameraZoomController.cpp, строка 89 · function

```
void FAvaCameraZoomController::SetZoomLevel(uint8 InZoomLevel)
```

AST · строки 89–95

```
91 Записывает в ZoomLevel значение FMath::Clamp(InZoomLevel, 0, UE::AvaViewport::Private::ZoomLevels.Num() - 1)
93 Вызывает UpdateVisibleAreas()
94 Вызывает InvalidateViewport()
```

<a id="sym-850547"></a>

## FAvaCameraZoomController::IsZoomed

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaCameraZoomController.cpp, строка 97 · function

```
bool FAvaCameraZoomController::IsZoomed() const
```

Результат определяет оператор != для левого операнда ZoomLevel и правого операнда UE::AvaViewport::Private::DefaultZoomLevel.

AST · строки 97–100

```
99 Возвращает ZoomLevel != UE::AvaViewport::Private::DefaultZoomLevel
```

<a id="sym-850548"></a>

## FAvaCameraZoomController::ZoomIn

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaCameraZoomController.cpp, строка 102 · function

```
void FAvaCameraZoomController::ZoomIn()
```

AST · строки 102–110

```
104 Если (!CachedZoomedVisibleArea.IsValid())
106   Завершает вызов без значения
109 Вызывает ZoomInAroundPoint(CachedZoomedVisibleArea.GetAbsoluteVisibleAreaCenter())
```

<a id="sym-850549"></a>

## FAvaCameraZoomController::ZoomInCursor

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaCameraZoomController.cpp, строка 112 · function

```
void FAvaCameraZoomController::ZoomInCursor()
```

AST · строки 112–122

```
114 Объявляет — TSharedPtr<IAvaViewportClient> AvaViewportClient = AvaViewportClientWeak.Pin();
116 Если (!AvaViewportClient.IsValid())
118   Завершает вызов без значения
121 Вызывает ZoomInRelativePoint(AvaViewportClient->GetConstrainedViewportMousePosition())
```

<a id="sym-850550"></a>

## FAvaCameraZoomController::ZoomInAroundPoint

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaCameraZoomController.cpp, строка 124 · function

```
void FAvaCameraZoomController::ZoomInAroundPoint(const FVector2f & InScreenPosition)
```

AST · строки 124–128

```
126 Вызывает ZoomIn_Internal()
127 Вызывает CenterOnPoint(InScreenPosition)
```

<a id="sym-850551"></a>

## FAvaCameraZoomController::ZoomInRelativePoint

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaCameraZoomController.cpp, строка 130 · function

```
void FAvaCameraZoomController::ZoomInRelativePoint(const FVector2f & InViewportPosition)
```

AST · строки 130–156

```
132 Если (!CachedZoomedVisibleArea.IsValid())
134   Завершает вызов без значения
138 Объявляет — const FAvaVisibleArea OldVisibleArea = CachedZoomedVisibleArea;
140 Если (!OldVisibleArea.IsValid())
142   Вызывает ZoomInAroundPoint(OldVisibleArea.AbsoluteSize / 2.f)
143   Завершает вызов без значения
146 Объявляет — const FVector2f OriginalAbsoluteViewportPosition = OldVisibleArea.GetDPIScaledAbsolutePosition(InViewportPosition);
148 Вызывает ZoomIn_Internal()
150 Объявляет — const FAvaVisibleArea NewVisibleArea = CachedZoomedVisibleArea;
151 Объявляет — const FVector2f NewAbsoluteViewportPosition = NewVisibleArea.GetDPIScaledAbsolutePosition(InViewportPosition);
153 Объявляет — const FVector2f OffsetChange = (OriginalAbsoluteViewportPosition - NewAbsoluteViewportPosition) / NewVisibleArea.AbsoluteSize;
155 Вызывает SetPanOffsetFraction(PanOffsetFraction + OffsetChange)
```

<a id="sym-850552"></a>

## FAvaCameraZoomController::ZoomOut

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaCameraZoomController.cpp, строка 158 · function

```
void FAvaCameraZoomController::ZoomOut()
```

AST · строки 158–166

```
160 Если (!CachedZoomedVisibleArea.IsValid())
162   Завершает вызов без значения
165 Вызывает ZoomOutAroundPoint(CachedZoomedVisibleArea.GetAbsoluteVisibleAreaCenter())
```

<a id="sym-850553"></a>

## FAvaCameraZoomController::ZoomOutCursor

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaCameraZoomController.cpp, строка 168 · function

```
void FAvaCameraZoomController::ZoomOutCursor()
```

AST · строки 168–178

```
170 Объявляет — TSharedPtr<IAvaViewportClient> AvaViewportClient = AvaViewportClientWeak.Pin();
172 Если (!AvaViewportClient.IsValid())
174   Завершает вызов без значения
177 Вызывает ZoomOutRelativePoint(AvaViewportClient->GetConstrainedViewportMousePosition())
```

<a id="sym-850554"></a>

## FAvaCameraZoomController::ZoomOutAroundPoint

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaCameraZoomController.cpp, строка 180 · function

```
void FAvaCameraZoomController::ZoomOutAroundPoint(const FVector2f & InScreenPosition)
```

AST · строки 180–184

```
182 Вызывает ZoomOut_Internal()
183 Вызывает CenterOnPoint(InScreenPosition)
```

<a id="sym-850555"></a>

## FAvaCameraZoomController::ZoomOutRelativePoint

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaCameraZoomController.cpp, строка 186 · function

```
void FAvaCameraZoomController::ZoomOutRelativePoint(const FVector2f & InViewportPosition)
```

AST · строки 186–212

```
188 Если (!CachedZoomedVisibleArea.IsValid())
190   Завершает вызов без значения
194 Объявляет — const FAvaVisibleArea OldVisibleArea = CachedZoomedVisibleArea;
196 Если (!OldVisibleArea.IsValid())
198   Вызывает ZoomOutAroundPoint(OldVisibleArea.AbsoluteSize / 2.f)
199   Завершает вызов без значения
202 Объявляет — const FVector2f OriginalAbsoluteViewportPosition = OldVisibleArea.GetDPIScaledAbsolutePosition(InViewportPosition);
204 Вызывает ZoomOut_Internal()
206 Объявляет — const FAvaVisibleArea NewVisibleArea = CachedZoomedVisibleArea;
207 Объявляет — const FVector2f NewAbsoluteViewportPosition = NewVisibleArea.GetDPIScaledAbsolutePosition(InViewportPosition);
209 Объявляет — const FVector2f OffsetChange = (OriginalAbsoluteViewportPosition - NewAbsoluteViewportPosition) / NewVisibleArea.AbsoluteSize;
211 Вызывает SetPanOffsetFraction(PanOffsetFraction + OffsetChange)
```

<a id="sym-850556"></a>

## FAvaCameraZoomController::PanLeft

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaCameraZoomController.cpp, строка 214 · function

```
void FAvaCameraZoomController::PanLeft()
```

AST · строки 214–217

```
216 Вызывает PanAdjustZoomed(FVector2f(-0.1f, 0.f))
```

<a id="sym-850557"></a>

## FAvaCameraZoomController::PanRight

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaCameraZoomController.cpp, строка 219 · function

```
void FAvaCameraZoomController::PanRight()
```

AST · строки 219–222

```
221 Вызывает PanAdjustZoomed(FVector2f(0.1f, 0.f))
```

<a id="sym-850558"></a>

## FAvaCameraZoomController::PanUp

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaCameraZoomController.cpp, строка 224 · function

```
void FAvaCameraZoomController::PanUp()
```

AST · строки 224–227

```
226 Вызывает PanAdjustZoomed(FVector2f(0.f, -0.1f))
```

<a id="sym-850559"></a>

## FAvaCameraZoomController::PanDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaCameraZoomController.cpp, строка 229 · function

```
void FAvaCameraZoomController::PanDown()
```

AST · строки 229–232

```
231 Вызывает PanAdjustZoomed(FVector2f(0.f, 0.1f))
```

<a id="sym-850560"></a>

## FAvaCameraZoomController::FrameActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaCameraZoomController.cpp, строка 234 · function

```
void FAvaCameraZoomController::FrameActor()
```

AST · строки 234–237

```
235 Пустое тело функции.
```

<a id="sym-850561"></a>

## FAvaCameraZoomController::Reset

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaCameraZoomController.cpp, строка 239 · function

```
void FAvaCameraZoomController::Reset()
```

AST · строки 239–245

```
241 Записывает в ZoomLevel значение UE::AvaViewport::Private::DefaultZoomLevel
242 Записывает в PanOffsetFraction значение FVector2f::ZeroVector
244 Вызывает InvalidateViewport()
```

<a id="sym-850562"></a>

## FAvaCameraZoomController::SetPanOffsetFraction

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaCameraZoomController.cpp, строка 247 · function

```
void FAvaCameraZoomController::SetPanOffsetFraction(const FVector2f & InOffsetFraction)
```

AST · строки 247–254

```
249 Записывает в PanOffsetFraction.X значение FMath::Clamp(InOffsetFraction.X, -1.f, 1.f)
250 Записывает в PanOffsetFraction.Y значение FMath::Clamp(InOffsetFraction.Y, -1.f, 1.f)
252 Вызывает UpdateVisibleAreas()
253 Вызывает InvalidateViewport()
```

<a id="sym-850563"></a>

## FAvaCameraZoomController::PanAdjust

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaCameraZoomController.cpp, строка 256 · function

```
void FAvaCameraZoomController::PanAdjust(const FVector2f & InDirection)
```

Передаёт управление SetPanOffsetFraction с аргументами PanOffsetFraction + InDirection. Сам вызов записан как отдельная инструкция.

AST · строки 256–259

```
258 Вызывает SetPanOffsetFraction(PanOffsetFraction + InDirection)
```

<a id="sym-850564"></a>

## FAvaCameraZoomController::PanAdjustZoomed

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaCameraZoomController.cpp, строка 261 · function

```
void FAvaCameraZoomController::PanAdjustZoomed(const FVector2f & InZoomedDirection)
```

AST · строки 261–269

```
263 Если (!CachedZoomedVisibleArea.IsValid())
265   Завершает вызов без значения
268 Вызывает PanAdjust(InZoomedDirection / CachedZoomedVisibleArea.AbsoluteSize * CachedZoomedVisibleArea.GetVisibleAreaFraction())
```

<a id="sym-850565"></a>

## FAvaCameraZoomController::CenterOnPoint

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaCameraZoomController.cpp, строка 271 · function

```
void FAvaCameraZoomController::CenterOnPoint(const FVector2f & InPoint)
```

AST · строки 271–288

```
273 Если (!CachedZoomedVisibleArea.IsValid())
275   Завершает вызов без значения
278 Объявляет — const FVector2f OffsetFractionSize = CachedZoomedVisibleArea.AbsoluteSize;
280 Если (FMath::IsNearlyZero(OffsetFractionSize.X) || FMath::IsNearlyZero(OffsetFractionSize.Y))
282   Завершает вызов без значения
285 Объявляет — const FVector2f VisibleAreaPosition = InPoint - OffsetFractionSize / 2.f;
287 Вызывает SetPanOffsetFraction(VisibleAreaPosition / OffsetFractionSize)
```

<a id="sym-850566"></a>

## FAvaCameraZoomController::CenterOnBox

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaCameraZoomController.cpp, строка 290 · function

```
void FAvaCameraZoomController::CenterOnBox(const FBox & InBoundingBox,const FTransform & InBoxTransform)
```

AST · строки 290–365

```
293 Ветка препроцессора — #if 0
295   Объявляет — TSharedPtr<IAvaViewportClient> AvaViewportClient = AvaViewportClientWeak.Pin();
297   Если (!AvaViewportClient.IsValid())
299     Завершает вызов без значения
302   Объявляет — FAvaVisibleArea VisibleArea = AvaViewportClient->GetZoomedVisibleArea();
304   Если (!VisibleArea.IsValid())
306     Завершает вызов без значения
309   Объявляет — const float AspectRatio = VisibleArea.AbsoluteSize.X / VisibleArea.AbsoluteSize.Y;
311   Объявляет — const FOrientedBox OrientedBounds = FAvaActorUtils::MakeOrientedBox(InBoundingBox, InBoxTransform);
313   Объявляет — FVector BoundsVertices[8];
314   Вызывает OrientedBounds.CalcVertices(BoundsVertices)
316   Объявляет — double CameraDistance = TNumericLimits<float>::Max();
317   Объявляет — TArray<FVector2f> ScreenPoints;
318   Вызывает ScreenPoints.SetNum(8)
319   Объявляет — double Distance;
321   Цикл — for (int32 PointIdx = 0; PointIdx < 8; ++PointIdx)
323     Вызывает AvaViewportClient->WorldPositionToViewportPosition(BoundsVertices[PointIdx], ScreenPoints[PointIdx], Distance)
324     Записывает в CameraDistance значение FMath::Min(CameraDistance, Distance)
327   Объявляет — const FVector2f& CachedViewportSize = AvaViewportClient->GetViewportSize();
329   Объявляет — FBox2f ScreenBoundingBox = FBox2f(ScreenPoints);
330   Записывает в ScreenBoundingBox.Min.X значение FMath::Clamp(ScreenBoundingBox.Min.X - 50.f, 0.0, CachedViewportSize.X)
331   Записывает в ScreenBoundingBox.Min.Y значение FMath::Clamp(ScreenBoundingBox.Min.Y - 50.f, 0.0, CachedViewportSize.Y)
332   Записывает в ScreenBoundingBox.Max.X значение FMath::Clamp(ScreenBoundingBox.Max.X + 50.f, 0.0, CachedViewportSize.X)
333   Записывает в ScreenBoundingBox.Max.Y значение FMath::Clamp(ScreenBoundingBox.Max.Y + 50.f, 0.0, CachedViewportSize.Y)
335   Объявляет — FVector2f ScreenBoundsSize = ScreenBoundingBox.GetSize();
336   Объявляет — const FVector2f ScreenBoundsCenter = ScreenBoundingBox.GetCenter();
339   Объявляет — const FVector2D DistanceFrustumSize = FAvaViewportUtils::GetFrustumSizeAtDistance(GetFOV(), AspectRatio, CameraDistance);
340   Обновляет ScreenBoundsSize операцией *= с DistanceFrustumSize.X / CachedViewportSize.X
342   Объявляет — const double DefaultFOV = GetDefaultFOV();
343   Объявляет — double RequiredHorizontalFOV = FAvaViewportUtils::CalcFOV(ScreenBoundsSize.X, CameraDistance);
344   Объявляет — double RequiredVerticalFOV = FAvaViewportUtils::CalcFOV(ScreenBoundsSize.Y, CameraDistance);
347   Записывает в RequiredVerticalFOV значение FMath::RadiansToDegrees(2.f * FMath::Atan(FMath::Tan(FMath::DegreesToRadians(RequiredVerticalFOV) / 2.f) * AspectRatio))
349   Объявляет — const uint8 RequiredZoomLevel = UE::AvaViewport::Private::GetZoomLevelForFOV( DefaultFOV, FMath::Max(RequiredHorizontalFOV, RequiredVerticalFOV) );
354   Если (RequiredZoomLevel == UE::AvaViewport::Private::DefaultZoomLevel)
356     Вызывает Reset()
357     Завершает вызов без значения
361   Вызывает SetZoomLevel(FMath::Max<uint8>(RequiredZoomLevel, 1) - 1)
362   Вызывает ZoomIn()
363   Вызывает CenterOnPoint(ScreenBoundsCenter)
```

<a id="sym-850567"></a>

## FAvaCameraZoomController::StartPanning

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaCameraZoomController.cpp, строка 367 · function

```
void FAvaCameraZoomController::StartPanning()
```

Выполняет присваивание bIsPanning из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 367–370

```
369 Записывает в bIsPanning значение true
```

<a id="sym-850568"></a>

## FAvaCameraZoomController::EndPanning

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaCameraZoomController.cpp, строка 372 · function

```
void FAvaCameraZoomController::EndPanning()
```

Выполняет присваивание bIsPanning из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 372–375

```
374 Записывает в bIsPanning значение false
```

<a id="sym-850569"></a>

## FAvaCameraZoomController::ZoomIn_Internal

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaCameraZoomController.cpp, строка 377 · function

```
void FAvaCameraZoomController::ZoomIn_Internal()
```

AST · строки 377–385

```
379 Если (ZoomLevel >= (UE::AvaViewport::Private::ZoomLevels.Num() - 1))
381   Завершает вызов без значения
384 Вызывает SetZoomLevel(ZoomLevel + 1)
```

<a id="sym-850570"></a>

## FAvaCameraZoomController::ZoomOut_Internal

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaCameraZoomController.cpp, строка 387 · function

```
void FAvaCameraZoomController::ZoomOut_Internal()
```

AST · строки 387–395

```
389 Если (ZoomLevel <= 0)
391   Завершает вызов без значения
394 Вызывает SetZoomLevel(ZoomLevel - 1)
```

<a id="sym-850571"></a>

## FAvaCameraZoomController::InvalidateViewport

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaCameraZoomController.cpp, строка 397 · function

```
void FAvaCameraZoomController::InvalidateViewport()
```

AST · строки 397–414

```
399 Объявляет — TSharedPtr<IAvaViewportClient> AvaViewportClient = AvaViewportClientWeak.Pin();
401 Если (!AvaViewportClient.IsValid())
403   Завершает вызов без значения
406 Объявляет — const FEditorViewportClient* EditorViewportClient = AvaViewportClient->AsEditorViewportClient();
408 Если (!EditorViewportClient)
410   Завершает вызов без значения
413 Вызывает const_cast<FEditorViewportClient*>(EditorViewportClient)->Invalidate()
```

<a id="sym-850572"></a>

## FAvaCameraZoomController::GetDefaultFOV

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaCameraZoomController.cpp, строка 416 · function

```
float FAvaCameraZoomController::GetDefaultFOV() const
```

AST · строки 416–432

```
418 Если (TSharedPtr<IAvaViewportClient> AvaViewportClient = AvaViewportClientWeak.Pin())
420   Если (UCameraComponent* CameraComponent = AvaViewportClient->GetCameraComponentViewTarget())
422     Возвращает CameraComponent->FieldOfView
425   Если (const FEditorViewportClient* ViewportClient = AvaViewportClient->AsEditorViewportClient())
427     Возвращает ViewportClient->FOVAngle
431 Возвращает FallbackFOV
```

<a id="sym-850573"></a>

## FAvaCameraZoomController::GetFOV

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaCameraZoomController.cpp, строка 434 · function

```
float FAvaCameraZoomController::GetFOV() const
```

AST · строки 434–449

```
436 Объявляет — const float DefaultFOV = GetDefaultFOV();
438 Если (!CanZoom())
440   Возвращает DefaultFOV
443 Если (ZoomLevel == UE::AvaViewport::Private::DefaultZoomLevel)
445   Возвращает DefaultFOV
448 Возвращает UE::AvaViewport::Private::GetFOVForZoomLevel(DefaultFOV, ZoomLevel)
```

<a id="sym-850574"></a>

## FAvaCameraZoomController::GetCameraProjectionOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaCameraZoomController.cpp, строка 451 · function

```
FVector2f FAvaCameraZoomController::GetCameraProjectionOffset() const
```

AST · строки 451–472

```
453 Если (!CachedZoomedVisibleArea.IsValid() || !CanZoom())
455   Возвращает FVector2f::ZeroVector
458 Объявляет — TSharedPtr<IAvaViewportClient> AvaViewportClient = AvaViewportClientWeak.Pin();
460 Если (!AvaViewportClient.IsValid())
462   Возвращает FVector2f::ZeroVector
465 Объявляет — FVector2f CameraPanUVLocal = PanOffsetFraction;
466 Обновляет CameraPanUVLocal.Y операцией *= с -1.0
468 Возвращает CameraPanUVLocal * 2.f * CachedZoomedVisibleArea.AbsoluteSize / AvaViewportClient->GetViewportWidgetSize() / CachedZoomedVisibleArea.GetVisibleAreaFraction()
```

<a id="sym-850575"></a>

## FAvaCameraZoomController::GetCachedVisibleArea

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaCameraZoomController.cpp, строка 474 · function

```
const FAvaVisibleArea & FAvaCameraZoomController::GetCachedVisibleArea() const
```

Границы Ctags · строки 474–477

```
476 Возвращает CachedVisibleArea
```

<a id="sym-850576"></a>

## FAvaCameraZoomController::GetCachedZoomedVisibleArea

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaCameraZoomController.cpp, строка 479 · function

```
const FAvaVisibleArea & FAvaCameraZoomController::GetCachedZoomedVisibleArea() const
```

Границы Ctags · строки 479–487

```
481 Если (!CanZoom())
483   Возвращает CachedVisibleArea
486 Возвращает CachedZoomedVisibleArea
```

<a id="sym-850577"></a>

## FAvaCameraZoomController::UpdateVisibleAreas

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaCameraZoomController.cpp, строка 489 · function

```
void FAvaCameraZoomController::UpdateVisibleAreas()
```

AST · строки 489–520

```
491 Объявляет — TSharedPtr<IAvaViewportClient> AvaViewportClient = AvaViewportClientWeak.Pin();
493 Если (!AvaViewportClient.IsValid())
495   Завершает вызов без значения
498 Объявляет — const FVector2f CachedViewportSize = AvaViewportClient->GetViewportSize();
500 Если (FMath::IsNearlyZero(CachedViewportSize.X) || FMath::IsNearlyZero(CachedViewportSize.Y))
502   Записывает в CachedVisibleArea значение FAvaVisibleArea(CachedViewportSize)
503   Записывает в CachedZoomedVisibleArea значение CachedVisibleArea
506 Записывает в CachedVisibleArea.VisibleSize значение CachedViewportSize
507 Записывает в CachedVisibleArea.AbsoluteSize значение CachedViewportSize
508 Записывает в CachedVisibleArea.DPIScale значение AvaViewportClient->GetViewportDPIScale()
510 Объявляет — const float VisibleScale = FMath::Tan(FMath::DegreesToRadians(GetFOV() / 2.0)) / FMath::Tan(FMath::DegreesToRadians(GetDefaultFOV() / 2.0));
513 Объявляет — const FVector2f VisibleSize = CachedViewportSize * VisibleScale;
515 Записывает в CachedZoomedVisibleArea значение CachedVisibleArea
516 Записывает в CachedZoomedVisibleArea.VisibleSize значение VisibleSize
518 Объявляет — const FVector2f Center = CachedVisibleArea.AbsoluteSize * (FVector2f(0.5f, 0.5f) + PanOffsetFraction);
519 Записывает в CachedZoomedVisibleArea.Offset значение Center - (VisibleSize * 0.5f)
```

<a id="sym-850578"></a>

## FAvaChildTransformLockOperation::FAvaChildTransformLockOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaChildTransformLockOperation.cpp, строка 12 · function

```
FAvaChildTransformLockOperation::FAvaChildTransformLockOperation(TSharedRef<IAvaViewportClient> InAvaViewportClient)
```

AST · строки 12–17

```
14 Записывает в AvaViewportClientWeak значение InAvaViewportClient
15 Записывает в bAllowModify значение true
16 Вызывает Save()
```

<a id="sym-850579"></a>

## FAvaChildTransformLockOperation::Save

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaChildTransformLockOperation.cpp, строка 19 · function

```
void FAvaChildTransformLockOperation::Save()
```

AST · строки 19–80

```
21 Объявляет — TSharedPtr<IAvaViewportClient> AvaViewportClient = AvaViewportClientWeak.Pin();
23 Если (!ensureMsgf(AvaViewportClient.IsValid(), TEXT("Invalid ava viewport client.")))
25   Завершает вызов без значения
28 Объявляет — const FEditorViewportClient* EditorViewportClient = AvaViewportClient->AsEditorViewportClient();
30 Если (!ensureMsgf(EditorViewportClient, TEXT("Invalid editor viewport client.")))
32   Завершает вызов без значения
35 Объявляет — UAvaSelectionProviderSubsystem* SelectionProvider = UAvaSelectionProviderSubsystem::Get(EditorViewportClient, /* bInGenerateErrors */ true);
37 Если (!SelectionProvider)
39   Завершает вызов без значения
42 Объявляет — TConstArrayView<TWeakObjectPtr<AActor>> CachedSelectedActors = SelectionProvider->GetSelectedActors();
43 Вызывает ChildActorTransforms.Reserve(CachedSelectedActors.Num())
45 Объявляет — TSet<AActor*> InvalidChildren;
46 Вызывает InvalidChildren.Reserve(CachedSelectedActors.Num())
48 Перебор — for (const TWeakObjectPtr<AActor>& ActorWeak : CachedSelectedActors)
50   Если (AActor* Actor = ActorWeak.Get())
52     Вызывает InvalidChildren.Add(Actor)
56 Перебор — for (const TWeakObjectPtr<AActor>& ActorWeak : CachedSelectedActors)
58   Если (AActor* Actor = ActorWeak.Get())
60     Объявляет — TConstArrayView<TWeakObjectPtr<AActor>> ChildActors = SelectionProvider->GetAttachedActors(Actor, /* Recursive */ false);
62     Перебор — for (const TWeakObjectPtr<AActor> ChildActorWeak : ChildActors)
64       Если (AActor* ChildActor = ChildActorWeak.Get())
66         Если (USceneComponent* RootComponent = ChildActor->GetRootComponent())
68           Если (!InvalidChildren.Contains(ChildActor))
70             Вызывает ChildActorTransforms.Emplace(ChildActor, RootComponent->GetComponentTransform())
79 Вызывает AttemptModifyOnLockedActors()
```

<a id="sym-850580"></a>

## FAvaChildTransformLockOperation::Restore

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaChildTransformLockOperation.cpp, строка 82 · function

```
void FAvaChildTransformLockOperation::Restore()
```

AST · строки 82–97

```
84 Перебор — for (const TPair<TWeakObjectPtr<AActor>, FTransform>& Pair : ChildActorTransforms)
86   Если (AActor* Actor = Pair.Key.Get())
88     Если (USceneComponent* RootComponent = Actor->GetRootComponent())
90       Вызывает RootComponent->SetWorldTransform(Pair.Value)
96 Вызывает AttemptModifyOnLockedActors()
```

<a id="sym-850581"></a>

## FAvaChildTransformLockOperation::AttemptModifyOnLockedActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaChildTransformLockOperation.cpp, строка 99 · function

```
void FAvaChildTransformLockOperation::AttemptModifyOnLockedActors()
```

AST · строки 99–122

```
101 Если (bAllowModify && GUndo)
103   Перебор — for (const TPair<TWeakObjectPtr<AActor>, FTransform>& Pair : ChildActorTransforms)
105     Если (AActor* Actor = Pair.Key.Get())
107       Вызывает Actor->Modify()
109       Если (USceneComponent* RootComponent = Actor->GetRootComponent())
111         Вызывает RootComponent->Modify()
117   Если (!GEditor->IsDeltaModificationEnabled())
119     Записывает в bAllowModify значение false
```

<a id="sym-850582"></a>

## FAvaDragOperation::FAvaDragOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaDragOperation.cpp, строка 12 · function

```
FAvaDragOperation::FAvaDragOperation(TSharedRef<IAvaViewportClient> InAvaViewportClient,bool bInAllowSnapToChildren)
```

AST · строки 12–17

```
14 Записывает в AvaViewportClientWeak значение InAvaViewportClient
15 Записывает в bValid значение false
16 Вызывает Init(bInAllowSnapToChildren)
```

<a id="sym-850583"></a>

## FAvaDragOperation::~FAvaDragOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaDragOperation.cpp, строка 19 · function

```
FAvaDragOperation::~FAvaDragOperation()
```

Передаёт управление Cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает Cleanup()
```

<a id="sym-850584"></a>

## FAvaDragOperation::Init

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaDragOperation.cpp, строка 24 · function

```
void FAvaDragOperation::Init(bool bInAllowSnapToChildren)
```

AST · строки 24–110

```
26 Объявляет — TSharedPtr<IAvaViewportClient> AvaViewportClient = AvaViewportClientWeak.Pin();
28 Если (!ensureMsgf(AvaViewportClient.IsValid(), TEXT("Invalid ava viewport client.")))
30   Завершает вызов без значения
33 Объявляет — const FEditorViewportClient* EditorViewportClient = AvaViewportClient->AsEditorViewportClient();
35 Если (!ensureMsgf(EditorViewportClient, TEXT("Invalid editor viewport client.")))
37   Завершает вызов без значения
40 Объявляет — UAvaSelectionProviderSubsystem* SelectionProvider = UAvaSelectionProviderSubsystem::Get(EditorViewportClient, /* bInGenerateErrors */ true);
42 Если (!SelectionProvider)
44   Завершает вызов без значения
47 Объявляет — TConstArrayView<TWeakObjectPtr<AActor>> SelectedActors = SelectionProvider->GetSelectedActors();
48 Объявляет — TConstArrayView<TWeakObjectPtr<UActorComponent>> SelectedComponents = SelectionProvider->GetSelectedComponents();
50 Объявляет — TArray<UPrimitiveComponent*> SelectedPrimitiveComponents;
51 Вызывает SelectedPrimitiveComponents.Reserve(SelectedComponents.Num())
53 Перебор — for (const TWeakObjectPtr<UActorComponent>& SelectedComponentWeak : SelectedComponents)
55   Если (UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(SelectedComponentWeak.Get()))
57     Вызывает SelectedPrimitiveComponents.Add(PrimitiveComponent)
61 Если (SelectedActors.IsEmpty() && SelectedPrimitiveComponents.IsEmpty())
63   Завершает вызов без значения
66 Записывает в SnapOperation значение AvaViewportClient->StartSnapOperation()
68 Если (!ensureMsgf(SnapOperation.IsValid(), TEXT("Unable to create snap operation.")))
70   Завершает вызов без значения
74 Если (!SelectedComponents.IsEmpty())
76   Перебор — for (UPrimitiveComponent* PrimitiveComponent : SelectedPrimitiveComponents)
79     Вызывает FAvaSnapOperation::GenerateLocalSnapPoints(PrimitiveComponent, DraggedObjectSnapPoints)
80     Вызывает DraggedObjectStartLocations.Emplace(PrimitiveComponent, PrimitiveComponent->GetComponentLocation())
83 Иначе
83   Если (!SelectedActors.IsEmpty())
85     Объявляет — TArray<TWeakObjectPtr<AActor>> SelectedWeakActorChildren;
87     Перебор — for (const TWeakObjectPtr<AActor>& ActorWeak : SelectedActors)
89       Если (AActor* Actor = ActorWeak.Get())
92         Вызывает FAvaSnapOperation::GenerateLocalSnapPoints(Actor, DraggedObjectSnapPoints)
93         Вызывает DraggedObjectStartLocations.Emplace(const_cast<AActor*>(Actor), Actor->GetActorLocation())
95         Если (!bInAllowSnapToChildren)
98           Объявляет — TConstArrayView<TWeakObjectPtr<AActor>> ChildActors = SelectionProvider->GetAttachedActors(Actor, /* Recursive */ true);
99           Вызывает SelectedWeakActorChildren.Append(ChildActors)
104     Вызывает SnapOperation->GenerateActorSnapPoints(SelectedActors, SelectedWeakActorChildren)
107 Вызывает SnapOperation->FinaliseSnapPoints()
109 Записывает в bValid значение true
```

<a id="sym-850585"></a>

## FAvaDragOperation::PreMouseUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaDragOperation.cpp, строка 112 · function

```
void FAvaDragOperation::PreMouseUpdate()
```

AST · строки 112–140

```
114 Если (!bValid)
116   Завершает вызов без значения
119 Если (!ensureMsgf(SnapOperation.IsValid(), TEXT("Invalid snap operation.")))
121   Завершает вызов без значения
124 Объявляет — const FVector DragOffset = SnapOperation->GetDragOffset();
126 Перебор — for (const TPair<TWeakObjectPtr<UObject>, FVector>& Pair : DraggedObjectStartLocations)
128   Если (UObject* Object = Pair.Key.Get())
130     Если (AActor* Actor = Cast<AActor>(Object))
132       Вызывает Actor->SetActorLocation(Pair.Value + DragOffset)
134     Иначе
134       Если (USceneComponent* SceneComponent = Cast<USceneComponent>(Object))
136         Вызывает SceneComponent->SetWorldLocation(Pair.Value + DragOffset)
```

<a id="sym-850586"></a>

## FAvaDragOperation::PostMouseUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaDragOperation.cpp, строка 142 · function

```
void FAvaDragOperation::PostMouseUpdate()
```

AST · строки 142–180

```
144 Если (!bValid)
146   Завершает вызов без значения
149 Если (!ensureMsgf(SnapOperation.IsValid(), TEXT("Invalid snap operation.")))
151   Завершает вызов без значения
154 Объявляет — const FVector DragOffset = SnapOperation->GetDragOffset();
156 Объявляет — FVector SnapOffset = FVector::ZeroVector;
157 Вызывает SnapOperation->SnapDragLocation(DraggedObjectSnapPoints, SnapOffset)
159 Если (!SnapOperation->WasSnappedTo())
161   Завершает вызов без значения
164 Объявляет — const FVector TotalOffset = DragOffset + SnapOffset;
166 Перебор — for (const TPair<TWeakObjectPtr<UObject>, FVector>& Pair : DraggedObjectStartLocations)
168   Если (UObject* Object = Pair.Key.Get())
170     Если (AActor* Actor = Cast<AActor>(Object))
172       Вызывает Actor->SetActorLocation(Pair.Value + TotalOffset)
174     Иначе
174       Если (USceneComponent* SceneComponent = Cast<USceneComponent>(Object))
176         Вызывает SceneComponent->SetWorldLocation(Pair.Value + TotalOffset)
```

<a id="sym-850587"></a>

## FAvaDragOperation::Cleanup

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaDragOperation.cpp, строка 182 · function

```
void FAvaDragOperation::Cleanup()
```

AST · строки 182–235

```
184 Если (!bValid)
186   Завершает вызов без значения
189 Объявляет — TSharedPtr<IAvaViewportClient> AvaViewportClient = AvaViewportClientWeak.Pin();
191 Если (!ensureMsgf(AvaViewportClient.IsValid(), TEXT("Invalid ava viewport client.")))
193   Завершает вызов без значения
196 Если (SnapOperation.IsValid())
198   Вызывает AvaViewportClient->EndSnapOperation(SnapOperation.Get())
201 Если (DraggedObjectStartLocations.Num() != 1)
203   Завершает вызов без значения
206 Объявляет — const FEditorViewportClient* EditorViewportClient = AvaViewportClient->AsEditorViewportClient();
208 Если (!ensureMsgf(EditorViewportClient, TEXT("Invalid editor viewport client.")))
210   Завершает вызов без значения
213 Объявляет — FEditorModeTools* ModeTools = EditorViewportClient->GetModeTools();
215 Если (!ensureMsgf(ModeTools, TEXT("Invalid editor mode tools.")))
217   Завершает вызов без значения
221 Перебор — for (const TPair<TWeakObjectPtr<UObject>, FVector>& Pair : DraggedObjectStartLocations)
223   Если (UObject* Object = Pair.Key.Get())
225     Если (AActor* Actor = Cast<AActor>(Object))
227       Записывает в ModeTools->PivotLocation значение Actor->GetActorLocation()
229     Иначе
229       Если (USceneComponent* SceneComponent = Cast<USceneComponent>(Object))
231         Записывает в ModeTools->PivotLocation значение SceneComponent->GetComponentLocation()
```

<a id="sym-850588"></a>

## FAvaIsolateActorsOperation::FAvaIsolateActorsOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaIsolateActorsOperation.cpp, строка 25 · function

```
FAvaIsolateActorsOperation::FAvaIsolateActorsOperation(TSharedRef<IAvaViewportClient> InAvaViewportClient)
```

Выполняет присваивание AvaViewportClientWeak из InAvaViewportClient. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–28

```
27 Записывает в AvaViewportClientWeak значение InAvaViewportClient
```

<a id="sym-850589"></a>

## FAvaIsolateActorsOperation::AddIsolatedActorPrimitives

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaIsolateActorsOperation.cpp, строка 30 · function

```
void FAvaIsolateActorsOperation::AddIsolatedActorPrimitives(FSceneView * InSceneView)
```

AST · строки 30–55

```
32 Если (!InSceneView || IsolatedActors.IsEmpty())
34   Завершает вызов без значения
37 Объявляет — TSet<FPrimitiveComponentId> PrimitivesToShow;
38 Вызывает PrimitivesToShow.Reserve(IsolatedActors.Num() * 2)
40 Перебор — for (const TWeakObjectPtr<AActor>& ActorWeak : IsolatedActors)
42   Если (AActor* Actor = ActorWeak.Get())
44     Вызывает Actor->ForEachComponent<UPrimitiveComponent>( /* bIncludeFromChildActors */ false, [&PrimitivesToShow](const UPrimitiveComponent* InPrimitiveComponent) { PrimitivesToShow.Add(InPrimitiveComponent->GetPrimitiveSceneId()); } )
54 Вызывает InSceneView->ShowOnlyPrimitives.Emplace(PrimitivesToShow)
```

<a id="sym-850590"></a>

## FAvaIsolateActorsOperation::AddIsolatedActorPrimitives::__anon21ed3be70102

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaIsolateActorsOperation.cpp, строка 47 · function

```
FAvaIsolateActorsOperation::AddIsolatedActorPrimitives::__anon21ed3be70102(const UPrimitiveComponent* InPrimitiveComponent)
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — [&PrimitivesToShow]
48 Вызывает PrimitivesToShow.Add(InPrimitiveComponent->GetPrimitiveSceneId())
```

<a id="sym-850591"></a>

## FAvaIsolateActorsOperation::CanToggleIsolateActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaIsolateActorsOperation.cpp, строка 57 · function

```
bool FAvaIsolateActorsOperation::CanToggleIsolateActors() const
```

AST · строки 57–91

```
59 Если (!IsolatedActors.IsEmpty())
61   Возвращает true
64 Объявляет — TSharedPtr<IAvaViewportClient> AvaViewportClient = AvaViewportClientWeak.Pin();
66 Если (!ensureMsgf(AvaViewportClient.IsValid(), TEXT("Invalid ava viewport client.")))
68   Возвращает false
71 Объявляет — const FEditorViewportClient* EditorViewportClient = AvaViewportClient->AsEditorViewportClient();
73 Если (!EditorViewportClient)
75   Возвращает false
78 Если (!UAvaSelectionProviderSubsystem::SupportsWorldType(EditorViewportClient))
80   Возвращает false
83 Объявляет — UAvaSelectionProviderSubsystem* SelectionProvider = UAvaSelectionProviderSubsystem::Get(EditorViewportClient, true);
85 Если (!SelectionProvider)
87   Возвращает false
90 Возвращает !SelectionProvider->GetSelectedActors().IsEmpty()
```

<a id="sym-850592"></a>

## FAvaIsolateActorsOperation::ToggleIsolateActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaIsolateActorsOperation.cpp, строка 93 · function

```
void FAvaIsolateActorsOperation::ToggleIsolateActors()
```

AST · строки 93–103

```
95 Если (IsIsolatingActors())
97   Вызывает UnisolateActors()
99 Иначе
101   Вызывает IsolateActors()
```

<a id="sym-850593"></a>

## FAvaIsolateActorsOperation::IsolateActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaIsolateActorsOperation.cpp, строка 105 · function

```
void FAvaIsolateActorsOperation::IsolateActors()
```

AST · строки 105–182

```
107 Объявляет — TSharedPtr<IAvaViewportClient> AvaViewportClient = AvaViewportClientWeak.Pin();
109 Если (!ensureMsgf(AvaViewportClient.IsValid(), TEXT("Invalid ava viewport client.")))
111   Завершает вызов без значения
114 Объявляет — const FEditorViewportClient* EditorViewportClient = AvaViewportClient->AsEditorViewportClient();
116 Если (!EditorViewportClient)
118   Завершает вызов без значения
121 Объявляет — UAvaSelectionProviderSubsystem* SelectionProvider = UAvaSelectionProviderSubsystem::Get(EditorViewportClient, true);
123 Если (!SelectionProvider)
125   Завершает вызов без значения
128 Объявляет — TConstArrayView<TWeakObjectPtr<AActor>> SelectedActors = SelectionProvider->GetSelectedActors();
130 Если (SelectedActors.IsEmpty())
132   Завершает вызов без значения
135 Вызывает IsolatedActors.Empty()
136 Вызывает IsolatedActors.Reserve(SelectedActors.Num())
138 Объявляет — using namespace UE::AvaViewport::Private;
140 Перебор — for (const TWeakObjectPtr<AActor>& ActorWeak : SelectedActors)
142   Если (AActor* Actor = ActorWeak.Get())
144     Объявляет — bool bValidActor = true;
145     Объявляет — UClass* ActorClass = Actor->GetClass();
148     Перебор — for (UClass* ActorClassFromList : PersistentActorClasses)
150       Если (ActorClass->IsChildOf(ActorClassFromList))
152         Записывает в bValidActor значение false
153         Выходит из ближайшего цикла или switch — break;
157     Если (bValidActor)
159       Вызывает IsolatedActors.Add(ActorWeak)
165 Если (IsolatedActors.IsEmpty())
167   Вызывает IsolatedActors.Empty()
168   Вызывает UE_LOGF(AvaViewportLog, Log, "No isolateable actors selected.")
169   Завершает вызов без значения
172 Если (UWorld* World = EditorViewportClient->GetWorld())
174   Перебор — for (UClass* ActorClass : PersistentActorClasses)
176     Перебор — for (AActor* Actor : TActorRange<AActor>(World, ActorClass))
178       Вызывает IsolatedActors.Add(Actor)
```

<a id="sym-850594"></a>

## FAvaIsolateActorsOperation::UnisolateActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaIsolateActorsOperation.cpp, строка 184 · function

```
void FAvaIsolateActorsOperation::UnisolateActors()
```

Передаёт управление IsolatedActors.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 184–187

```
186 Вызывает IsolatedActors.Empty()
```

<a id="sym-850595"></a>

## UE::AvaViewport::Private::GetSnapState

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaSnapOperation.cpp, строка 31 · function

```
EAvaViewportSnapState UE::AvaViewport::Private::GetSnapState()
```

AST · строки 31–39

```
33 Если (UAvaViewportSettings const* AvaViewportSettings = GetDefault<UAvaViewportSettings>())
35   Возвращает AvaViewportSettings->GetSnapState()
38 Возвращает EAvaViewportSnapState::Off
```

<a id="sym-850596"></a>

## UE::AvaViewport::Private::IsAnySnapEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaSnapOperation.cpp, строка 41 · function

```
bool UE::AvaViewport::Private::IsAnySnapEnabled()
```

AST · строки 41–54

```
43 Если (UAvaViewportSettings const* AvaViewportSettings = GetDefault<UAvaViewportSettings>())
45   Если (!EnumHasAnyFlags(AvaViewportSettings->GetSnapState(), EAvaViewportSnapState::Global))
47     Возвращает false
50   Возвращает EnumHasAnyFlags(AvaViewportSettings->GetSnapState(), EAvaViewportSnapState::All)
53 Возвращает false
```

<a id="sym-850597"></a>

## UE::AvaViewport::Private::GetGridSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaSnapOperation.cpp, строка 56 · function

```
float UE::AvaViewport::Private::GetGridSize()
```

AST · строки 56–65

```
58 Если (UAvaViewportSettings const* AvaViewportSettings = GetDefault<UAvaViewportSettings>())
60   Возвращает AvaViewportSettings->GridSize
64 Возвращает -1.f
```

<a id="sym-850598"></a>

## UE::AvaViewport::Private::IsActorEligibleForSnapping

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaSnapOperation.cpp, строка 73 · function

```
bool UE::AvaViewport::Private::IsActorEligibleForSnapping(const AActor * InActor)
```

AST · строки 73–97

```
75 Если (InActor->IsTemporarilyHiddenInEditor(true))
77   Возвращает false
80 Если (InActor->IsA<AWorldSettings>() || InActor->IsA<ABrush>() || InActor->IsA<AVolume>() || InActor->IsA<ACameraActor>() || InActor->IsA<ALight>() || DisallowedClassNames.Contains(InActor->GetClass()->GetName()))
83   Возвращает false
86 Если (!InActor->GetRootComponent() || InActor->GetRootComponent()->IsVisualizationComponent())
88   Возвращает false
91 Если (InActor->GetActorLabel() == "Default Scene")
93   Возвращает false
96 Возвращает true
```

<a id="sym-850599"></a>

## UE::AvaViewport::Private::UnfilteredDragSnap

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaSnapOperation.cpp, строка 99 · function

```
void UE::AvaViewport::Private::UnfilteredDragSnap(const FTransform & InViewTransform,const TSharedRef<IAvaViewportClient> & InViewportClient,const FVector2f InViewportSize,const float InVisibleAreaFraction,FVector & OutSnapOffset,FVector2f & OutSnappedToLocation,const FVector & InWorldSpaceSnapLocation,const FVector2f & InOriginalScreenSpaceSnapLocation,const FVector2f & InSnappedScreenSpaceSnapLocation,int32 InScreenSpaceComponent,int32 InWorldSpaceCoordinate,double InOffsetMultiplier)
```

AST · строки 99–116

```
104 Объявляет — const FVector ScreenWorldSpaceSnapLocation = InViewTransform.InverseTransformPosition(InWorldSpaceSnapLocation);
105 Объявляет — const FVector2D FrustumSize = InViewportClient->GetZoomedFrustumSizeAtDistance(ScreenWorldSpaceSnapLocation.X);
108 Записывает в OutSnapOffset[InWorldSpaceCoordinate] значение InSnappedScreenSpaceSnapLocation[InScreenSpaceComponent] - InOriginalScreenSpaceSnapLocation[InScreenSpaceComponent]
111 Обновляет OutSnapOffset[InWorldSpaceCoordinate] операцией *= с FrustumSize[InScreenSpaceComponent] / InViewportSize[InScreenSpaceComponent] / InVisibleAreaFraction
112 Обновляет OutSnapOffset[InWorldSpaceCoordinate] операцией *= с InOffsetMultiplier
115 Записывает в OutSnappedToLocation[InScreenSpaceComponent] значение InSnappedScreenSpaceSnapLocation[InScreenSpaceComponent]
```

<a id="sym-850600"></a>

## UE::AvaViewport::Private::SingleAxisDragSnap

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaSnapOperation.cpp, строка 118 · function

```
void UE::AvaViewport::Private::SingleAxisDragSnap(const TSharedRef<IAvaViewportClient> & InViewportClient,const FVector2f & InSnappedScreenSpaceSnapLocation,const FVector2f & InAxisOffset,const FVector & InWorldSpaceSnapLocation,bool & bOutSnappedToAxis,const FVector & InDragDirection,FVector & OutSnapOffset)
```

AST · строки 118–162

```
123 Объявляет — const FVector ScreenWorldSpaceSnapLocation = InViewportClient->ViewportPositionToWorldPosition( InSnappedScreenSpaceSnapLocation, 100.f );
128 Объявляет — const FVector CloserScreenWorldSpaceSnapLocation = InViewportClient->ViewportPositionToWorldPosition( InSnappedScreenSpaceSnapLocation, 10.f );
133 Объявляет — const FVector OffsetScreenWorldSpaceLocation = InViewportClient->ViewportPositionToWorldPosition( InSnappedScreenSpaceSnapLocation + (InAxisOffset * 100.f), 100.f );
139 Объявляет — const FPlane SnapPlane = FPlane( ScreenWorldSpaceSnapLocation, CloserScreenWorldSpaceSnapLocation, OffsetScreenWorldSpaceLocation );
146 Объявляет — const FVector& SnapStartLocation = InWorldSpaceSnapLocation;
148 Записывает в bOutSnappedToAxis значение false
151 Если (!FMath::IsNearlyZero(InDragDirection.Dot(SnapPlane.GetNormal())))
154   Объявляет — FVector IntersectPoint = FMath::RayPlaneIntersection(SnapStartLocation, InDragDirection, SnapPlane);
156   Если (!IntersectPoint.ContainsNaN())
158     Записывает в OutSnapOffset значение IntersectPoint - SnapStartLocation
159     Записывает в bOutSnappedToAxis значение true
```

<a id="sym-850601"></a>

## UE::AvaViewport::Private::DoubleAxisDragSnap

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaSnapOperation.cpp, строка 164 · function

```
void UE::AvaViewport::Private::DoubleAxisDragSnap(const TSharedRef<IAvaViewportClient> & InViewportClient,const FVector2f & InSnappedScreenSpaceSnapLocation,const FVector2f & InAxisOffset,const FVector & InWorldSpaceSnapLocation,bool & bOutSnappedToAxis,const FVector & InDragWorldSpaceOffset1,const FVector & InDragWorldSpaceOffset2,FVector & OutSnapOffset)
```

AST · строки 164–222

```
169 Объявляет — const FVector ScreenWorldSpaceSnapLocation = InViewportClient->ViewportPositionToWorldPosition( InSnappedScreenSpaceSnapLocation, 100.f );
174 Объявляет — const FVector CloserScreenWorldSpaceSnapLocation = InViewportClient->ViewportPositionToWorldPosition( InSnappedScreenSpaceSnapLocation, 10.f );
179 Объявляет — const FVector OffsetScreenWorldSpaceLocation = InViewportClient->ViewportPositionToWorldPosition( InSnappedScreenSpaceSnapLocation + (InAxisOffset * 100.f), 100.f );
185 Объявляет — const FPlane SnapPlane = FPlane( ScreenWorldSpaceSnapLocation, CloserScreenWorldSpaceSnapLocation, OffsetScreenWorldSpaceLocation );
192 Объявляет — const FVector& SnapStartLocation = InWorldSpaceSnapLocation;
194 Объявляет — const FVector& DragWorldSpaceStart = SnapStartLocation;
196 Объявляет — const FPlane DragPlane = FPlane( DragWorldSpaceStart, DragWorldSpaceStart + InDragWorldSpaceOffset1, DragWorldSpaceStart + InDragWorldSpaceOffset2 );
202 Записывает в bOutSnappedToAxis значение false
205 Объявляет — FVector IntersectPoint;
206 Объявляет — FVector IntersectDirection;
208 Если (FMath::IntersectPlanes2(IntersectPoint, IntersectDirection, SnapPlane, DragPlane))
210   Объявляет — FVector ClosestPoint = FMath::ClosestPointOnInfiniteLine( IntersectPoint - IntersectDirection * 100000.0, IntersectPoint + IntersectDirection * 100000.0, SnapStartLocation );
216   Если (!ClosestPoint.ContainsNaN())
218     Записывает в OutSnapOffset значение ClosestPoint - SnapStartLocation
219     Записывает в bOutSnappedToAxis значение true
```

<a id="sym-850602"></a>

## FAvaSnapOperation::FAvaSnapOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaSnapOperation.cpp, строка 225 · function

```
FAvaSnapOperation::FAvaSnapOperation(FEditorViewportClient * InEditorViewportClient)
```

AST · строки 225–249

```
227 Записывает в EditorViewportClient значение InEditorViewportClient
229 Записывает в ClosestSnapPointLinkIdxX значение INDEX_NONE
230 Записывает в ClosestSnapPointLinkIdxY значение INDEX_NONE
231 Записывает в bSnappedToLinkX значение false
232 Записывает в bSnappedToLinkY значение false
233 Записывает в SnapDistances значение FVector2f::ZeroVector
235 Вызывает GenerateScreenSnapPoints()
237 Если (InEditorViewportClient && InEditorViewportClient->Viewport)
239   Записывает в CachedSceneViewFamily значение MakeShared<FSceneViewFamilyContext>(FSceneViewFamily::ConstructionValues( InEditorViewportClient->Viewport , InEditorViewportClient->GetScene() , InEditorViewportClient->EngineShowFlags) .SetRealtimeUpdate(InEditorViewportClient->IsRealtime()))
245   Записывает в CachedSceneView значение InEditorViewportClient->CalcSceneView(CachedSceneViewFamily.Get())
247   Записывает в SelectionStartLocation значение GetSelectionLocation()
```

<a id="sym-850603"></a>

## FAvaSnapOperation::~FAvaSnapOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaSnapOperation.cpp, строка 251 · function

```
FAvaSnapOperation::~FAvaSnapOperation()
```

AST · строки 251–257

```
253 Если (TSharedPtr<IAvaViewportClient> AvaViewportClient = FAvaViewportUtils::GetAsAvaViewportClient(EditorViewportClient))
255   Вызывает AvaViewportClient->EndSnapOperation(this)
```

<a id="sym-850604"></a>

## FAvaSnapOperation::GenerateLocalSnapPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaSnapOperation.cpp, строка 259 · function

```
void FAvaSnapOperation::GenerateLocalSnapPoints(AActor * InActor,TArray<FAvaSnapPoint> & InOutSnapPoints)
```

AST · строки 259–283

```
261 Объявляет — using namespace UE::AvaViewport::Private;
263 Если (!InActor || !IsActorEligibleForSnapping(InActor))
265   Завершает вызов без значения
268 Если (const IAvaSnapPointGenerator* SnapPointGenerator = Cast<IAvaSnapPointGenerator>(InActor))
270   Вызывает InOutSnapPoints.Append(SnapPointGenerator->GetLocalSnapPoints())
274 Если (UAvaBoundsProviderSubsystem* BoundsProvider = UAvaBoundsProviderSubsystem::Get(InActor, /* bInGenerateErrors */ true))
276   Объявляет — const FBox LocalBounds = BoundsProvider->GetActorLocalBounds(InActor);
278   Если (LocalBounds.IsValid)
280     Вызывает GenerateLocalSnapPoints(InActor, LocalBounds.GetCenter(), LocalBounds.GetExtent(), InOutSnapPoints)
```

<a id="sym-850605"></a>

## FAvaSnapOperation::GenerateLocalSnapPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaSnapOperation.cpp, строка 285 · function

```
void FAvaSnapOperation::GenerateLocalSnapPoints(AActor * InActor,const FVector & InOrigin,const FVector & InBoxExtent,TArray<FAvaSnapPoint> & InOutSnapPoints)
```

AST · строки 285–320

```
288 Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateActorSnapPoint(InActor, EAvaAnchors::TopLeft, InOrigin + FVector(-InBoxExtent.X, -InBoxExtent.Y, InBoxExtent.Z), EAvaDepthAlignment::Front))
289 Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateActorSnapPoint(InActor, EAvaAnchors::Top, InOrigin + FVector(-InBoxExtent.X, 0, InBoxExtent.Z), EAvaDepthAlignment::Front))
290 Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateActorSnapPoint(InActor, EAvaAnchors::TopRight, InOrigin + FVector(-InBoxExtent.X, InBoxExtent.Y, InBoxExtent.Z), EAvaDepthAlignment::Front))
291 Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateActorSnapPoint(InActor, EAvaAnchors::Left, InOrigin + FVector(-InBoxExtent.X, -InBoxExtent.Y, 0), EAvaDepthAlignment::Front))
292 Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateActorSnapPoint(InActor, EAvaAnchors::Center, InOrigin + FVector(-InBoxExtent.X, 0, 0), EAvaDepthAlignment::Front))
293 Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateActorSnapPoint(InActor, EAvaAnchors::Right, InOrigin + FVector(-InBoxExtent.X, InBoxExtent.Y, 0), EAvaDepthAlignment::Front))
294 Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateActorSnapPoint(InActor, EAvaAnchors::BottomLeft, InOrigin + FVector(-InBoxExtent.X, -InBoxExtent.Y, -InBoxExtent.Z), EAvaDepthAlignment::Front))
295 Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateActorSnapPoint(InActor, EAvaAnchors::Bottom, InOrigin + FVector(-InBoxExtent.X, 0, -InBoxExtent.Z), EAvaDepthAlignment::Front))
296 Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateActorSnapPoint(InActor, EAvaAnchors::BottomRight, InOrigin + FVector(-InBoxExtent.X, InBoxExtent.Y, -InBoxExtent.Z), EAvaDepthAlignment::Front))
298 Если (InBoxExtent.X > 0)
300   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateActorSnapPoint(InActor, EAvaAnchors::TopLeft, InOrigin + FVector(0.f, -InBoxExtent.Y, InBoxExtent.Z), EAvaDepthAlignment::Center))
301   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateActorSnapPoint(InActor, EAvaAnchors::Top, InOrigin + FVector(0.f, 0, InBoxExtent.Z), EAvaDepthAlignment::Center))
302   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateActorSnapPoint(InActor, EAvaAnchors::TopRight, InOrigin + FVector(0.f, InBoxExtent.Y, InBoxExtent.Z), EAvaDepthAlignment::Center))
303   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateActorSnapPoint(InActor, EAvaAnchors::Left, InOrigin + FVector(0.f, -InBoxExtent.Y, 0), EAvaDepthAlignment::Center))
304   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateActorSnapPoint(InActor, EAvaAnchors::Center, InOrigin + FVector(0.f, 0, 0), EAvaDepthAlignment::Center))
305   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateActorSnapPoint(InActor, EAvaAnchors::Right, InOrigin + FVector(0.f, InBoxExtent.Y, 0), EAvaDepthAlignment::Center))
306   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateActorSnapPoint(InActor, EAvaAnchors::BottomLeft, InOrigin + FVector(0.f, -InBoxExtent.Y, -InBoxExtent.Z), EAvaDepthAlignment::Center))
307   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateActorSnapPoint(InActor, EAvaAnchors::Bottom, InOrigin + FVector(0.f, 0, -InBoxExtent.Z), EAvaDepthAlignment::Center))
308   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateActorSnapPoint(InActor, EAvaAnchors::BottomRight, InOrigin + FVector(0.f, InBoxExtent.Y, -InBoxExtent.Z), EAvaDepthAlignment::Center))
310   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateActorSnapPoint(InActor, EAvaAnchors::TopLeft, InOrigin + FVector(InBoxExtent.X, -InBoxExtent.Y, InBoxExtent.Z), EAvaDepthAlignment::Back))
311   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateActorSnapPoint(InActor, EAvaAnchors::Top, InOrigin + FVector(InBoxExtent.X, 0, InBoxExtent.Z), EAvaDepthAlignment::Back))
312   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateActorSnapPoint(InActor, EAvaAnchors::TopRight, InOrigin + FVector(InBoxExtent.X, InBoxExtent.Y, InBoxExtent.Z), EAvaDepthAlignment::Back))
313   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateActorSnapPoint(InActor, EAvaAnchors::Left, InOrigin + FVector(InBoxExtent.X, -InBoxExtent.Y, 0), EAvaDepthAlignment::Back))
314   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateActorSnapPoint(InActor, EAvaAnchors::Center, InOrigin + FVector(InBoxExtent.X, 0, 0), EAvaDepthAlignment::Back))
315   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateActorSnapPoint(InActor, EAvaAnchors::Right, InOrigin + FVector(InBoxExtent.X, InBoxExtent.Y, 0), EAvaDepthAlignment::Back))
316   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateActorSnapPoint(InActor, EAvaAnchors::BottomLeft, InOrigin + FVector(InBoxExtent.X, -InBoxExtent.Y, -InBoxExtent.Z), EAvaDepthAlignment::Back))
317   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateActorSnapPoint(InActor, EAvaAnchors::Bottom, InOrigin + FVector(InBoxExtent.X, 0, -InBoxExtent.Z), EAvaDepthAlignment::Back))
318   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateActorSnapPoint(InActor, EAvaAnchors::BottomRight, InOrigin + FVector(InBoxExtent.X, InBoxExtent.Y, -InBoxExtent.Z), EAvaDepthAlignment::Back))
```

<a id="sym-850606"></a>

## FAvaSnapOperation::GenerateLocalSnapPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaSnapOperation.cpp, строка 322 · function

```
void FAvaSnapOperation::GenerateLocalSnapPoints(UPrimitiveComponent * InComponent,TArray<FAvaSnapPoint> & InOutSnapPoints)
```

AST · строки 322–339

```
324 Если (!InComponent)
326   Завершает вызов без значения
330 Если (UAvaBoundsProviderSubsystem* BoundsProvider = UAvaBoundsProviderSubsystem::Get(InComponent, /* bInGenerateErrors */ true))
332   Объявляет — const FBox LocalBounds = BoundsProvider->GetComponentLocalBounds(InComponent);
334   Если (LocalBounds.IsValid)
336     Вызывает GenerateLocalSnapPoints(InComponent, LocalBounds.GetCenter(), LocalBounds.GetExtent(), InOutSnapPoints)
```

<a id="sym-850607"></a>

## FAvaSnapOperation::GenerateLocalSnapPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaSnapOperation.cpp, строка 341 · function

```
void FAvaSnapOperation::GenerateLocalSnapPoints(UPrimitiveComponent * InComponent,const FVector & InOrigin,const FVector & InBoxExtent,TArray<FAvaSnapPoint> & InOutSnapPoints)
```

AST · строки 341–376

```
344 Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateComponentSnapPoint(InComponent, EAvaAnchors::TopLeft, InOrigin + FVector(-InBoxExtent.X, -InBoxExtent.Y, InBoxExtent.Z), EAvaDepthAlignment::Front))
345 Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateComponentSnapPoint(InComponent, EAvaAnchors::Top, InOrigin + FVector(-InBoxExtent.X, 0, InBoxExtent.Z), EAvaDepthAlignment::Front))
346 Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateComponentSnapPoint(InComponent, EAvaAnchors::TopRight, InOrigin + FVector(-InBoxExtent.X, InBoxExtent.Y, InBoxExtent.Z), EAvaDepthAlignment::Front))
347 Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateComponentSnapPoint(InComponent, EAvaAnchors::Left, InOrigin + FVector(-InBoxExtent.X, -InBoxExtent.Y, 0), EAvaDepthAlignment::Front))
348 Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateComponentSnapPoint(InComponent, EAvaAnchors::Center, InOrigin + FVector(-InBoxExtent.X, 0, 0), EAvaDepthAlignment::Front))
349 Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateComponentSnapPoint(InComponent, EAvaAnchors::Right, InOrigin + FVector(-InBoxExtent.X, InBoxExtent.Y, 0), EAvaDepthAlignment::Front))
350 Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateComponentSnapPoint(InComponent, EAvaAnchors::BottomLeft, InOrigin + FVector(-InBoxExtent.X, -InBoxExtent.Y, -InBoxExtent.Z), EAvaDepthAlignment::Front))
351 Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateComponentSnapPoint(InComponent, EAvaAnchors::Bottom, InOrigin + FVector(-InBoxExtent.X, 0, -InBoxExtent.Z), EAvaDepthAlignment::Front))
352 Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateComponentSnapPoint(InComponent, EAvaAnchors::BottomRight, InOrigin + FVector(-InBoxExtent.X, InBoxExtent.Y, -InBoxExtent.Z), EAvaDepthAlignment::Front))
354 Если (InBoxExtent.X > 0)
356   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateComponentSnapPoint(InComponent, EAvaAnchors::TopLeft, InOrigin + FVector(0.f, -InBoxExtent.Y, InBoxExtent.Z), EAvaDepthAlignment::Center))
357   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateComponentSnapPoint(InComponent, EAvaAnchors::Top, InOrigin + FVector(0.f, 0, InBoxExtent.Z), EAvaDepthAlignment::Center))
358   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateComponentSnapPoint(InComponent, EAvaAnchors::TopRight, InOrigin + FVector(0.f, InBoxExtent.Y, InBoxExtent.Z), EAvaDepthAlignment::Center))
359   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateComponentSnapPoint(InComponent, EAvaAnchors::Left, InOrigin + FVector(0.f, -InBoxExtent.Y, 0), EAvaDepthAlignment::Center))
360   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateComponentSnapPoint(InComponent, EAvaAnchors::Center, InOrigin + FVector(0.f, 0, 0), EAvaDepthAlignment::Center))
361   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateComponentSnapPoint(InComponent, EAvaAnchors::Right, InOrigin + FVector(0.f, InBoxExtent.Y, 0), EAvaDepthAlignment::Center))
362   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateComponentSnapPoint(InComponent, EAvaAnchors::BottomLeft, InOrigin + FVector(0.f, -InBoxExtent.Y, -InBoxExtent.Z), EAvaDepthAlignment::Center))
363   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateComponentSnapPoint(InComponent, EAvaAnchors::Bottom, InOrigin + FVector(0.f, 0, -InBoxExtent.Z), EAvaDepthAlignment::Center))
364   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateComponentSnapPoint(InComponent, EAvaAnchors::BottomRight, InOrigin + FVector(0.f, InBoxExtent.Y, -InBoxExtent.Z), EAvaDepthAlignment::Center))
366   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateComponentSnapPoint(InComponent, EAvaAnchors::TopLeft, InOrigin + FVector(InBoxExtent.X, -InBoxExtent.Y, InBoxExtent.Z), EAvaDepthAlignment::Back))
367   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateComponentSnapPoint(InComponent, EAvaAnchors::Top, InOrigin + FVector(InBoxExtent.X, 0, InBoxExtent.Z), EAvaDepthAlignment::Back))
368   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateComponentSnapPoint(InComponent, EAvaAnchors::TopRight, InOrigin + FVector(InBoxExtent.X, InBoxExtent.Y, InBoxExtent.Z), EAvaDepthAlignment::Back))
369   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateComponentSnapPoint(InComponent, EAvaAnchors::Left, InOrigin + FVector(InBoxExtent.X, -InBoxExtent.Y, 0), EAvaDepthAlignment::Back))
370   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateComponentSnapPoint(InComponent, EAvaAnchors::Center, InOrigin + FVector(InBoxExtent.X, 0, 0), EAvaDepthAlignment::Back))
371   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateComponentSnapPoint(InComponent, EAvaAnchors::Right, InOrigin + FVector(InBoxExtent.X, InBoxExtent.Y, 0), EAvaDepthAlignment::Back))
372   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateComponentSnapPoint(InComponent, EAvaAnchors::BottomLeft, InOrigin + FVector(InBoxExtent.X, -InBoxExtent.Y, -InBoxExtent.Z), EAvaDepthAlignment::Back))
373   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateComponentSnapPoint(InComponent, EAvaAnchors::Bottom, InOrigin + FVector(InBoxExtent.X, 0, -InBoxExtent.Z), EAvaDepthAlignment::Back))
374   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateComponentSnapPoint(InComponent, EAvaAnchors::BottomRight, InOrigin + FVector(InBoxExtent.X, InBoxExtent.Y, -InBoxExtent.Z), EAvaDepthAlignment::Back))
```

<a id="sym-850608"></a>

## FAvaSnapOperation::GenerateBoundsSnapPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaSnapOperation.cpp, строка 378 · function

```
void FAvaSnapOperation::GenerateBoundsSnapPoints(const FVector & InOrigin,const FVector & InBoxExtent,TArray<FAvaSnapPoint> & InOutSnapPoints)
```

AST · строки 378–413

```
381 Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateBoundsSnapPoint(EAvaAnchors::TopLeft, InOrigin + FVector(-InBoxExtent.X, -InBoxExtent.Y, InBoxExtent.Z), EAvaDepthAlignment::Front))
382 Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateBoundsSnapPoint(EAvaAnchors::Top, InOrigin + FVector(-InBoxExtent.X, 0, InBoxExtent.Z), EAvaDepthAlignment::Front))
383 Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateBoundsSnapPoint(EAvaAnchors::TopRight, InOrigin + FVector(-InBoxExtent.X, InBoxExtent.Y, InBoxExtent.Z), EAvaDepthAlignment::Front))
384 Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateBoundsSnapPoint(EAvaAnchors::Left, InOrigin + FVector(-InBoxExtent.X, -InBoxExtent.Y, 0), EAvaDepthAlignment::Front))
385 Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateBoundsSnapPoint(EAvaAnchors::Center, InOrigin + FVector(-InBoxExtent.X, 0, 0), EAvaDepthAlignment::Front))
386 Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateBoundsSnapPoint(EAvaAnchors::Right, InOrigin + FVector(-InBoxExtent.X, InBoxExtent.Y, 0), EAvaDepthAlignment::Front))
387 Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateBoundsSnapPoint(EAvaAnchors::BottomLeft, InOrigin + FVector(-InBoxExtent.X, -InBoxExtent.Y, -InBoxExtent.Z), EAvaDepthAlignment::Front))
388 Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateBoundsSnapPoint(EAvaAnchors::Bottom, InOrigin + FVector(-InBoxExtent.X, 0, -InBoxExtent.Z), EAvaDepthAlignment::Front))
389 Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateBoundsSnapPoint(EAvaAnchors::BottomRight, InOrigin + FVector(-InBoxExtent.X, InBoxExtent.Y, -InBoxExtent.Z), EAvaDepthAlignment::Front))
391 Если (InBoxExtent.X > 0)
393   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateBoundsSnapPoint(EAvaAnchors::TopLeft, InOrigin + FVector(0.f, -InBoxExtent.Y, InBoxExtent.Z), EAvaDepthAlignment::Center))
394   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateBoundsSnapPoint(EAvaAnchors::Top, InOrigin + FVector(0.f, 0, InBoxExtent.Z), EAvaDepthAlignment::Center))
395   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateBoundsSnapPoint(EAvaAnchors::TopRight, InOrigin + FVector(0.f, InBoxExtent.Y, InBoxExtent.Z), EAvaDepthAlignment::Center))
396   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateBoundsSnapPoint(EAvaAnchors::Left, InOrigin + FVector(0.f, -InBoxExtent.Y, 0), EAvaDepthAlignment::Center))
397   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateBoundsSnapPoint(EAvaAnchors::Center, InOrigin + FVector(0.f, 0, 0), EAvaDepthAlignment::Center))
398   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateBoundsSnapPoint(EAvaAnchors::Right, InOrigin + FVector(0.f, InBoxExtent.Y, 0), EAvaDepthAlignment::Center))
399   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateBoundsSnapPoint(EAvaAnchors::BottomLeft, InOrigin + FVector(0.f, -InBoxExtent.Y, -InBoxExtent.Z), EAvaDepthAlignment::Center))
400   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateBoundsSnapPoint(EAvaAnchors::Bottom, InOrigin + FVector(0.f, 0, -InBoxExtent.Z), EAvaDepthAlignment::Center))
401   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateBoundsSnapPoint(EAvaAnchors::BottomRight, InOrigin + FVector(0.f, InBoxExtent.Y, -InBoxExtent.Z), EAvaDepthAlignment::Center))
403   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateBoundsSnapPoint(EAvaAnchors::TopLeft, InOrigin + FVector(InBoxExtent.X, -InBoxExtent.Y, InBoxExtent.Z), EAvaDepthAlignment::Back))
404   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateBoundsSnapPoint(EAvaAnchors::Top, InOrigin + FVector(InBoxExtent.X, 0, InBoxExtent.Z), EAvaDepthAlignment::Back))
405   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateBoundsSnapPoint(EAvaAnchors::TopRight, InOrigin + FVector(InBoxExtent.X, InBoxExtent.Y, InBoxExtent.Z), EAvaDepthAlignment::Back))
406   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateBoundsSnapPoint(EAvaAnchors::Left, InOrigin + FVector(InBoxExtent.X, -InBoxExtent.Y, 0), EAvaDepthAlignment::Back))
407   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateBoundsSnapPoint(EAvaAnchors::Center, InOrigin + FVector(InBoxExtent.X, 0, 0), EAvaDepthAlignment::Back))
408   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateBoundsSnapPoint(EAvaAnchors::Right, InOrigin + FVector(InBoxExtent.X, InBoxExtent.Y, 0), EAvaDepthAlignment::Back))
409   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateBoundsSnapPoint(EAvaAnchors::BottomLeft, InOrigin + FVector(InBoxExtent.X, -InBoxExtent.Y, -InBoxExtent.Z), EAvaDepthAlignment::Back))
410   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateBoundsSnapPoint(EAvaAnchors::Bottom, InOrigin + FVector(InBoxExtent.X, 0, -InBoxExtent.Z), EAvaDepthAlignment::Back))
411   Вызывает InOutSnapPoints.Add(FAvaSnapPoint::CreateBoundsSnapPoint(EAvaAnchors::BottomRight, InOrigin + FVector(InBoxExtent.X, InBoxExtent.Y, -InBoxExtent.Z), EAvaDepthAlignment::Back))
```

<a id="sym-850609"></a>

## FAvaSnapOperation::GenerateScreenSnapPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaSnapOperation.cpp, строка 415 · function

```
void FAvaSnapOperation::GenerateScreenSnapPoints()
```

AST · строки 415–474

```
417 Объявляет — using namespace UE::AvaViewport::Private;
419 Если (!EnumHasAnyFlags(GetSnapState(), EAvaViewportSnapState::Screen))
421   Завершает вызов без значения
424 Объявляет — TSharedPtr<IAvaViewportClient> AvaViewportClient = FAvaViewportUtils::GetAsAvaViewportClient(EditorViewportClient);
426 Если (!AvaViewportClient.IsValid())
428   Завершает вызов без значения
431 Объявляет — const FVector2f ViewportSize = AvaViewportClient->GetViewportSize();
433 Если (!FAvaViewportUtils::IsValidViewportSize(ViewportSize))
435   Завершает вызов без значения
438 Вызывает ScreenSnapPoints.Empty()
441 Вызывает ScreenSnapPoints.Add(FAvaSnapPoint::CreateScreenSnapPoint(EAvaAnchors::TopLeft, FVector2f(0.f, 0.f)))
442 Вызывает ScreenSnapPoints.Add(FAvaSnapPoint::CreateScreenSnapPoint(EAvaAnchors::Top, FVector2f(ViewportSize.X / 2.f, 0.f)))
443 Вызывает ScreenSnapPoints.Add(FAvaSnapPoint::CreateScreenSnapPoint(EAvaAnchors::TopRight, FVector2f(ViewportSize.X, 0.f)))
444 Вызывает ScreenSnapPoints.Add(FAvaSnapPoint::CreateScreenSnapPoint(EAvaAnchors::Left, FVector2f(0.f, ViewportSize.Y / 2.f)))
445 Вызывает ScreenSnapPoints.Add(FAvaSnapPoint::CreateScreenSnapPoint(EAvaAnchors::Center, FVector2f(ViewportSize.X / 2.f, ViewportSize.Y / 2.f)))
446 Вызывает ScreenSnapPoints.Add(FAvaSnapPoint::CreateScreenSnapPoint(EAvaAnchors::Right, FVector2f(ViewportSize.X, ViewportSize.Y / 2.f)))
447 Вызывает ScreenSnapPoints.Add(FAvaSnapPoint::CreateScreenSnapPoint(EAvaAnchors::BottomLeft, FVector2f(0.f, ViewportSize.Y)))
448 Вызывает ScreenSnapPoints.Add(FAvaSnapPoint::CreateScreenSnapPoint(EAvaAnchors::Bottom, FVector2f(ViewportSize.X / 2.f, ViewportSize.Y)))
449 Вызывает ScreenSnapPoints.Add(FAvaSnapPoint::CreateScreenSnapPoint(EAvaAnchors::BottomRight, FVector2f(ViewportSize.X, ViewportSize.Y)))
452 Если (UAvaViewportDataSubsystem* DataSubsystem = UAvaViewportDataSubsystem::Get(AvaViewportClient->GetViewportWorld()))
454   Если (FAvaViewportData* Data = DataSubsystem->GetData())
456     Перебор — for (const FAvaViewportGuideInfo& GuideInfo : Data->GuideData)
458       Если (GuideInfo.IsEnabled())
460         Выбор ветви — switch (GuideInfo.Orientation)
462           Ветка EOrientation::Orient_Horizontal
463             Вызывает ScreenSnapPoints.Add(FAvaSnapPoint::CreateGuideSnapPoint(GuideInfo.OffsetFraction * ViewportSize.Y, GuideInfo.Orientation))
464             Выходит из ближайшего цикла или switch — break;
466           Ветка EOrientation::Orient_Vertical
467             Вызывает ScreenSnapPoints.Add(FAvaSnapPoint::CreateGuideSnapPoint(GuideInfo.OffsetFraction * ViewportSize.X, GuideInfo.Orientation))
468             Выходит из ближайшего цикла или switch — break;
```

<a id="sym-850610"></a>

## FAvaSnapOperation::GenerateComponentSnapPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaSnapOperation.cpp, строка 476 · function

```
void FAvaSnapOperation::GenerateComponentSnapPoints(const UActorComponent * InComponent)
```

AST · строки 476–510

```
478 Объявляет — using namespace UE::AvaViewport::Private;
480 Если (!EnumHasAnyFlags(GetSnapState(), EAvaViewportSnapState::Actor))
482   Завершает вызов без значения
485 Если (!InComponent->GetOwner())
487   Завершает вызов без значения
490 Объявляет — AActor* Owner = InComponent->GetOwner();
492 Если (!Owner)
494   Завершает вызов без значения
497 Объявляет — UAvaSelectionProviderSubsystem* SelectionProvider = UAvaSelectionProviderSubsystem::Get(InComponent, /* bInGenerateErrors */ true);
499 Если (!SelectionProvider)
501   Завершает вызов без значения
504 Объявляет — TArray<TWeakObjectPtr<AActor>> ActorArray;
505 Вызывает ActorArray.Add(Owner)
507 Объявляет — TConstArrayView<TWeakObjectPtr<AActor>> ChildActors = SelectionProvider->GetAttachedActors(Owner, /* Recursive */ true);
509 Вызывает GenerateActorSnapPoints(ActorArray, ChildActors)
```

<a id="sym-850611"></a>

## FAvaSnapOperation::GenerateActorSnapPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaSnapOperation.cpp, строка 512 · function

```
void FAvaSnapOperation::GenerateActorSnapPoints(const TConstArrayView<TWeakObjectPtr<AActor>> & InSelectedActors,const TConstArrayView<TWeakObjectPtr<AActor>> & InExcludedActors)
```

AST · строки 512–596

```
515 Объявляет — using namespace UE::AvaViewport::Private;
517 Объявляет — TSharedPtr<IAvaViewportClient> AvaViewportClient = FAvaViewportUtils::GetAsAvaViewportClient(EditorViewportClient);
519 Если (!AvaViewportClient.IsValid())
521   Завершает вызов без значения
524 Вызывает ActorSnapPoints.Empty()
526 Если (!EnumHasAnyFlags(GetSnapState(), EAvaViewportSnapState::Actor))
528   Завершает вызов без значения
531 Объявляет — UWorld* World = nullptr;
533 Если (EditorViewportClient)
535   Записывает в World значение EditorViewportClient->GetWorld()
538 Если (!World)
540   Перебор — for (const TWeakObjectPtr<AActor>& SelectedActorWeak : InSelectedActors)
542     Если (AActor* SelectedActor = SelectedActorWeak.Get())
544       Записывает в World значение SelectedActor->GetWorld()
546       Если (World)
548         Выходит из ближайшего цикла или switch — break;
554 Если (!World)
556   Перебор — for (const TWeakObjectPtr<AActor>& ExcludedActorWeak : InExcludedActors)
558     Если (AActor* ExcludedActor = ExcludedActorWeak.Get())
560       Записывает в World значение ExcludedActor->GetWorld()
562       Если (World)
564         Выходит из ближайшего цикла или switch — break;
570 Если (World)
572   Объявляет — TArray<TWeakObjectPtr<AActor>> IsolatedActors;
576   Перебор — for (AActor* Actor : TActorRange<AActor>(World))
578     Если (Actor == nullptr || !IsActorEligibleForSnapping(Actor))
580       Переходит к следующей итерации — continue;
583     Если (InSelectedActors.Contains(Actor) || InExcludedActors.Contains(Actor))
585       Переходит к следующей итерации — continue;
588     Если (IsolatedActors.Num() > 0 && !IsolatedActors.Contains(Actor))
590       Переходит к следующей итерации — continue;
593     Вызывает GenerateLocalSnapPoints(Actor, ActorSnapPoints)
```

<a id="sym-850612"></a>

## FAvaSnapOperation::FinaliseSnapPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaSnapOperation.cpp, строка 598 · function

```
void FAvaSnapOperation::FinaliseSnapPoints()
```

AST · строки 598–672

```
600 Вызывает SnapPointLinksX.Empty()
601 Вызывает SnapPointLinksY.Empty()
603 Цикл — for (int32 SnapPointIdx = 0; SnapPointIdx < ScreenSnapPoints.Num(); ++SnapPointIdx)
605   Если (ScreenSnapPoints[SnapPointIdx].Anchor != EAvaAnchors::Custom && ScreenSnapPoints[SnapPointIdx].Anchor != EAvaAnchors::None)
609     Вызывает SnapPointLinksX.Add({static_cast<float>(ScreenSnapPoints[SnapPointIdx].Location.Y), SnapPointIdx})
610     Вызывает SnapPointLinksY.Add({static_cast<float>(ScreenSnapPoints[SnapPointIdx].Location.Z), SnapPointIdx})
612   Иначе
612     Если (ScreenSnapPoints[SnapPointIdx].Anchor == EAvaAnchors::Custom)
615       Если (ScreenSnapPoints[SnapPointIdx].Location.Y > 0)
617         Вызывает SnapPointLinksX.Add({static_cast<float>(ScreenSnapPoints[SnapPointIdx].Location.Y), SnapPointIdx})
620       Иначе
620         Если (ScreenSnapPoints[SnapPointIdx].Location.Z > 0)
622           Вызывает SnapPointLinksY.Add({static_cast<float>(ScreenSnapPoints[SnapPointIdx].Location.Z), SnapPointIdx})
627 Объявляет — TSharedPtr<IAvaViewportClient> AvaViewportClient = FAvaViewportUtils::GetAsAvaViewportClient(EditorViewportClient);
629 Если (AvaViewportClient.IsValid())
631   Объявляет — const FTransform ViewTransform = FTransform(EditorViewportClient->GetViewRotation(), EditorViewportClient->GetViewLocation(), FVector::OneVector);
632   Объявляет — FVector2f ScreenSize = AvaViewportClient->GetViewportSize();
634   Цикл — for (int32 SnapPointIdx = 0; SnapPointIdx < ActorSnapPoints.Num(); ++SnapPointIdx)
636     Объявляет — FAvaSnapPoint& ActorSnapPoint = ActorSnapPoints[SnapPointIdx];
638     Если (ActorSnapPoint.Outer.IsValid())
640       Если (ActorSnapPoint.Outer->IsA<AActor>())
642         Записывает в ActorSnapPoint.Location значение Cast<const AActor>(ActorSnapPoint.Outer)->GetRootComponent()->GetComponentTransform().TransformPositionNoScale( ActorSnapPoint.Location)
645       Иначе
645         Если (ActorSnapPoint.Outer->IsA<UPrimitiveComponent>())
647           Записывает в ActorSnapPoint.Location значение Cast<const UPrimitiveComponent>(ActorSnapPoint.Outer)->GetComponentTransform().TransformPositionNoScale( ActorSnapPoint.Location)
650         Иначе
652           Вызывает checkNoEntry()
656     Объявляет — double Distance;
657     Объявляет — FVector2f ScreenLocation;
658     Вызывает AvaViewportClient->WorldPositionToViewportPosition(ActorSnapPoint.Location, ScreenLocation, Distance)
660     Если (Distance < 0)
662       Переходит к следующей итерации — continue;
665     Вызывает SnapPointLinksX.Add({ScreenLocation.X, SnapPointIdx + ScreenSnapPoints.Num()})
666     Вызывает SnapPointLinksY.Add({ScreenLocation.Y, SnapPointIdx + ScreenSnapPoints.Num()})
670 Вызывает SnapPointLinksX.Sort()
671 Вызывает SnapPointLinksY.Sort()
```

<a id="sym-850613"></a>

## FAvaSnapOperation::AddActorSnapPoint

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaSnapOperation.cpp, строка 674 · function

```
void FAvaSnapOperation::AddActorSnapPoint(const FAvaSnapPoint & InSnapPoint)
```

AST · строки 674–692

```
676 Объявляет — TSharedPtr<IAvaViewportClient> AvaViewportClient = FAvaViewportUtils::GetAsAvaViewportClient(EditorViewportClient);
678 Если (!AvaViewportClient.IsValid())
680   Завершает вызов без значения
683 Объявляет — const int32 SnapPointIdx = ActorSnapPoints.Add(InSnapPoint);
685 Объявляет — FVector2f ScreenPosition;
686 Объявляет — double Distance;
688 Вызывает AvaViewportClient->WorldPositionToViewportPosition(InSnapPoint.Location, ScreenPosition, Distance)
690 Вызывает SnapPointLinksX.Add({ScreenPosition.X, SnapPointIdx + ScreenSnapPoints.Num()})
691 Вызывает SnapPointLinksY.Add({ScreenPosition.Y, SnapPointIdx + ScreenSnapPoints.Num()})
```

<a id="sym-850614"></a>

## FAvaSnapOperation::SnapX

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaSnapOperation.cpp, строка 694 · function

```
bool FAvaSnapOperation::SnapX(float & InOutComponent,float InViewportSize,int32 & OutClosestSnapPointIdx,float & OutDistanceFromSnap)
```

AST · строки 694–704

```
696 Объявляет — const bool bWasSnappedTo = SnapVectorComponent(InOutComponent, SnapPointLinksX, InViewportSize, ScreenSnapPoints.Num(), OutClosestSnapPointIdx, OutDistanceFromSnap);
698 Если (bWasSnappedTo)
700   Записывает в SnappedToLocation.X значение InOutComponent
703 Возвращает bWasSnappedTo
```

<a id="sym-850615"></a>

## FAvaSnapOperation::SnapY

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaSnapOperation.cpp, строка 706 · function

```
bool FAvaSnapOperation::SnapY(float & InOutComponent,float InViewportSize,int32 & OutClosestSnapPointIdx,float & OutDistanceFromSnap)
```

AST · строки 706–716

```
708 Объявляет — const bool bWasSnappedTo = SnapVectorComponent(InOutComponent, SnapPointLinksY, InViewportSize, ScreenSnapPoints.Num(), OutClosestSnapPointIdx, OutDistanceFromSnap);
710 Если (bWasSnappedTo)
712   Записывает в SnappedToLocation.Y значение InOutComponent
715 Возвращает bWasSnappedTo
```

<a id="sym-850616"></a>

## FAvaSnapOperation::SnapVectorComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaSnapOperation.cpp, строка 718 · function

```
bool FAvaSnapOperation::SnapVectorComponent(float & InOutComponent,const TArray<FAvaSnapPointLink> & InSnapPointLinks,float InViewportSize,int32 InScreenSnapPointCount,int32 & OutClosestSnapPointIdx,float & OutDistanceFromSnap)
```

AST · строки 718–829

```
721 Объявляет — using namespace UE::AvaViewport::Private;
723 Записывает в OutDistanceFromSnap значение -1
725 Если (InSnapPointLinks.Num() > 0 && EnumHasAnyFlags(GetSnapState(), EAvaViewportSnapState::Screen | EAvaViewportSnapState::Actor))
727   Если (!InSnapPointLinks.IsValidIndex(OutClosestSnapPointIdx))
729     Записывает в OutClosestSnapPointIdx значение INDEX_NONE
731   Иначе
733     Записывает в OutDistanceFromSnap значение FMath::Abs(InOutComponent - InSnapPointLinks[OutClosestSnapPointIdx].Position)
736   Если (OutClosestSnapPointIdx > 0)
739     Цикл — for (int32 SnapPointIterIdx = OutClosestSnapPointIdx - 1; SnapPointIterIdx >= 0; --SnapPointIterIdx)
741       Объявляет — const float NewDistance = FMath::Abs(InOutComponent - InSnapPointLinks[SnapPointIterIdx].Position);
744       Если (OutDistanceFromSnap < 0)
746         Записывает в OutDistanceFromSnap значение NewDistance
747         Записывает в OutClosestSnapPointIdx значение SnapPointIterIdx
748         Переходит к следующей итерации — continue;
752       Если (NewDistance <= OutDistanceFromSnap)
754         Записывает в OutDistanceFromSnap значение NewDistance
755         Записывает в OutClosestSnapPointIdx значение SnapPointIterIdx
756         Переходит к следующей итерации — continue;
759       Если (OutClosestSnapPointIdx != INDEX_NONE)
761         Выходит из ближайшего цикла или switch — break;
766   Если (OutClosestSnapPointIdx < (InSnapPointLinks.Num() - 1))
769     Цикл — for (int32 SnapPointIterIdx = OutClosestSnapPointIdx + 1; SnapPointIterIdx < InSnapPointLinks.Num(); ++SnapPointIterIdx)
771       Объявляет — const float NewDistance = FMath::Abs(InOutComponent - InSnapPointLinks[SnapPointIterIdx].Position);
773       Если (OutDistanceFromSnap < 0)
775         Записывает в OutDistanceFromSnap значение NewDistance
776         Записывает в OutClosestSnapPointIdx значение SnapPointIterIdx
777         Переходит к следующей итерации — continue;
781       Если (NewDistance < OutDistanceFromSnap)
783         Записывает в OutDistanceFromSnap значение NewDistance
784         Записывает в OutClosestSnapPointIdx значение SnapPointIterIdx
785         Переходит к следующей итерации — continue;
788       Если (NewDistance == OutDistanceFromSnap)
790         Переходит к следующей итерации — continue;
793       Если (OutClosestSnapPointIdx != INDEX_NONE)
795         Выходит из ближайшего цикла или switch — break;
801 Если (EnumHasAnyFlags(GetSnapState(), EAvaViewportSnapState::Grid))
803   Объявляет — const double GridSize = GetGridSize();
806   Если (GridSize > 0)
808     Объявляет — const double GridPosition = FMath::RoundToDouble((InOutComponent - InViewportSize / 2.f) / GridSize) * GridSize + InViewportSize / 2.f;
809     Объявляет — const double GridLineDistance = FMath::Abs(GridPosition - InOutComponent);
811     Если (GridLineDistance <= MaximumSnapDistance && (OutDistanceFromSnap < 0 || GridLineDistance < OutDistanceFromSnap))
813       Записывает в InOutComponent значение GridPosition
814       Записывает в OutDistanceFromSnap значение GridLineDistance
815       Возвращает true
820 Если (InSnapPointLinks.IsValidIndex(OutClosestSnapPointIdx) && FMath::Abs(InOutComponent - InSnapPointLinks[OutClosestSnapPointIdx].Position) < MaximumSnapDistance)
823   Записывает в InOutComponent значение InSnapPointLinks[OutClosestSnapPointIdx].Position
824   Возвращает true
827 Записывает в OutDistanceFromSnap значение -1
828 Возвращает false
```

<a id="sym-850617"></a>

## FAvaSnapOperation::SnapScreenLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaSnapOperation.cpp, строка 831 · function

```
void FAvaSnapOperation::SnapScreenLocation(FVector2f & InOutScreenLocation,bool bInSnapX,bool bInSnapY)
```

AST · строки 831–870

```
833 Объявляет — using namespace UE::AvaViewport::Private;
835 Записывает в bSnappedToLinkX значение false
836 Записывает в bSnappedToLinkY значение false
837 Записывает в ClosestSnapPointLinkIdxX значение INDEX_NONE
838 Записывает в ClosestSnapPointLinkIdxY значение INDEX_NONE
840 Если (!IsAnySnapEnabled())
842   Завершает вызов без значения
845 Объявляет — TSharedPtr<IAvaViewportClient> AvaViewportClient = FAvaViewportUtils::GetAsAvaViewportClient(EditorViewportClient);
847 Если (!AvaViewportClient.IsValid())
849   Завершает вызов без значения
852 Объявляет — const FVector2f ViewportSize = AvaViewportClient->GetViewportSize();
854 Если (!FAvaViewportUtils::IsValidViewportSize(ViewportSize))
856   Завершает вызов без значения
859 Объявляет — const EAxisList::Type CurrentAxis = EditorViewportClient->GetCurrentWidgetAxis();
861 Если (bInSnapX && (CurrentAxis & EAxisList::Y || CurrentAxis & EAxisList::Screen))
863   Записывает в bSnappedToLinkX значение SnapX(InOutScreenLocation.X, ViewportSize.X, ClosestSnapPointLinkIdxX, SnapDistances.X)
866 Если (bInSnapY && (CurrentAxis & EAxisList::Z || CurrentAxis & EAxisList::Screen))
868   Записывает в bSnappedToLinkY значение SnapY(InOutScreenLocation.Y, ViewportSize.Y, ClosestSnapPointLinkIdxY, SnapDistances.Y)
```

<a id="sym-850618"></a>

## FAvaSnapOperation::SnapScreenLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaSnapOperation.cpp, строка 872 · function

```
void FAvaSnapOperation::SnapScreenLocation(FVector2f & InOutScreenLocation)
```

Передаёт управление SnapScreenLocation с аргументами InOutScreenLocation, true, true. Сам вызов записан как отдельная инструкция.

AST · строки 872–875

```
874 Вызывает SnapScreenLocation(InOutScreenLocation, true, true)
```

<a id="sym-850619"></a>

## FAvaSnapOperation::SnapScreenLocationX

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaSnapOperation.cpp, строка 877 · function

```
void FAvaSnapOperation::SnapScreenLocationX(float & InOutScreenLocation)
```

AST · строки 877–884

```
879 Объявляет — FVector2f ScreenLocation = FVector2f(InOutScreenLocation, 0.f);
880 Вызывает SnapScreenLocation(ScreenLocation, true, false)
881 Записывает в InOutScreenLocation значение ScreenLocation.X
882 Записывает в bSnappedToLinkY значение false
883 Записывает в SnappedToLocation.X значение ScreenLocation.X
```

<a id="sym-850620"></a>

## FAvaSnapOperation::SnapScreenLocationY

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaSnapOperation.cpp, строка 886 · function

```
void FAvaSnapOperation::SnapScreenLocationY(float & InOutScreenLocation)
```

AST · строки 886–893

```
888 Объявляет — FVector2f ScreenLocation = FVector2f(0.f, InOutScreenLocation);
889 Вызывает SnapScreenLocation(ScreenLocation, false, true)
890 Записывает в InOutScreenLocation значение ScreenLocation.Y
891 Записывает в bSnappedToLinkX значение false
892 Записывает в SnappedToLocation.Y значение ScreenLocation.Y
```

<a id="sym-850621"></a>

## FAvaSnapOperation::SnapLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaSnapOperation.cpp, строка 895 · function

```
bool FAvaSnapOperation::SnapLocation(FVector & Location)
```

AST · строки 895–983

```
897 Объявляет — using namespace UE::AvaViewport::Private;
899 Записывает в bSnappedToLinkX значение false
900 Записывает в bSnappedToLinkY значение false
902 Если (!IsAnySnapEnabled())
904   Возвращает false
907 Объявляет — TSharedPtr<IAvaViewportClient> AvaViewportClient = FAvaViewportUtils::GetAsAvaViewportClient(EditorViewportClient);
909 Если (!AvaViewportClient.IsValid())
911   Возвращает false
915 Объявляет — FVector2f ScreenLocation;
916 Объявляет — double Distance;
917 Вызывает AvaViewportClient->WorldPositionToViewportPosition(Location, ScreenLocation, Distance)
919 Объявляет — const FVector2f ViewportSize = AvaViewportClient->GetViewportSize();
920 Объявляет — FVector2f SnappedScreenLocation = ScreenLocation;
923 Операция — struct SnapPointDistance { int32 ClosestSnapPointIdx; bool bSnappedToPoint; float SnapDistance; }
930 Объявляет — float SnapDistanceX;
931 Объявляет — float SnapDistanceY;
932 Объявляет — int32 AnchorClosestSnappedToPointIdxXLocal;
933 Объявляет — int32 AnchorClosestSnappedToPointIdxYLocal;
935 Вызывает SnapX(SnappedScreenLocation.X, ViewportSize.X, AnchorClosestSnappedToPointIdxXLocal, SnapDistanceX)
936 Вызывает SnapY(SnappedScreenLocation.Y, ViewportSize.Y, AnchorClosestSnappedToPointIdxYLocal, SnapDistanceY)
938 Записывает в bSnappedToLinkX значение (AnchorClosestSnappedToPointIdxXLocal != INDEX_NONE && SnapDistanceX >= 0.f && SnapDistanceX <= FAvaSnapOperation::MaximumSnapDistance)
939 Записывает в bSnappedToLinkY значение (AnchorClosestSnappedToPointIdxYLocal != INDEX_NONE && SnapDistanceY >= 0.f && SnapDistanceY <= FAvaSnapOperation::MaximumSnapDistance)
942 Объявляет — FVector Offset = FVector::ZeroVector;
944 Если (bSnappedToLinkX || bSnappedToLinkY)
946   Объявляет — const FTransform ViewTransform = FTransform(CachedSceneView->ViewRotation, CachedSceneView->ViewLocation, FVector::OneVector);
947   Объявляет — const FAvaVisibleArea VisibleArea = AvaViewportClient->GetZoomedVisibleArea();
948   Объявляет — const float VisibleAreaFraction = VisibleArea.GetVisibleAreaFraction();
949   Объявляет — const FVector ScreenWorldSpaceSnapLocation = ViewTransform.InverseTransformPosition(Location);
950   Объявляет — const FVector2D FrustumSize = AvaViewportClient->GetZoomedFrustumSizeAtDistance(ScreenWorldSpaceSnapLocation.X);
952   Если (bSnappedToLinkX)
955     Записывает в Offset.Y значение SnappedScreenLocation.X - ScreenLocation.X
958     Обновляет Offset.Y операцией *= с FrustumSize.X / ViewportSize.X / VisibleAreaFraction
961     Записывает в SnappedToLocation.X значение SnappedScreenLocation.X
964   Если (bSnappedToLinkY)
967     Записывает в Offset.Z значение SnappedScreenLocation.Y - ScreenLocation.Y
970     Обновляет Offset.Z операцией *= с FrustumSize.Y / ViewportSize.Y / VisibleAreaFraction
971     Обновляет Offset.Z операцией *= с -1.f
974     Записывает в SnappedToLocation.Y значение SnappedScreenLocation.Y
978   Записывает в Offset значение ViewTransform.TransformVector(Offset)
979   Обновляет Location операцией += с Offset
982 Возвращает true
```

<a id="sym-850622"></a>

## FAvaSnapOperation::SnapDragLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaSnapOperation.cpp, строка 985 · function

```
bool FAvaSnapOperation::SnapDragLocation(const TArray<FAvaSnapPoint> & InDraggedActorSnapPoints,FVector & OutSnapOffset)
```

AST · строки 985–1377

```
997 Объявляет — using namespace UE::AvaViewport::Private;
999 Записывает в bSnappedToLinkX значение false
1000 Записывает в bSnappedToLinkY значение false
1001 Записывает в OutSnapOffset значение FVector::ZeroVector
1003 Объявляет — TSharedPtr<IAvaViewportClient> AvaViewportClient = FAvaViewportUtils::GetAsAvaViewportClient(EditorViewportClient);
1005 Если (!AvaViewportClient.IsValid())
1007   Возвращает false
1010 Объявляет — const EAxisList::Type WidgetAxes = EditorViewportClient->GetCurrentWidgetAxis();
1011 Объявляет — const FMatrix WidgetTransform = EditorViewportClient->GetWidgetCoordSystem();
1012 Объявляет — const bool bScreenSpace = WidgetAxes & EAxisList::Screen;
1013 Объявляет — const bool bIsDraggingX = WidgetAxes & EAxisList::X;
1014 Объявляет — const bool bIsDraggingY = WidgetAxes & EAxisList::Y;
1015 Объявляет — const bool bIsDraggingZ = WidgetAxes & EAxisList::Z;
1016 Объявляет — const bool bIsFilteredMove = !bIsDraggingX || !bIsDraggingY || !bIsDraggingZ;
1017 Объявляет — bool bSnapX = true;
1018 Объявляет — bool bSnapY = true;
1020 Если (!bScreenSpace)
1022   Если (bIsFilteredMove)
1024     Объявляет — const FTransform& CameraTransform = AvaViewportClient->GetViewportViewTransform();
1026     Объявляет — const FVector CameraYInWorldSpace = CameraTransform.TransformPositionNoScale(FVector::RightVector);
1027     Объявляет — const FVector CameraZInWorldSpace = CameraTransform.TransformPositionNoScale(FVector::UpVector);
1029     Если (bIsDraggingX)
1031       Объявляет — const FVector WidgetXInWorldSpace = WidgetTransform.TransformVector(FVector::ForwardVector);
1033       Если (!FMath::IsNearlyZero(WidgetXInWorldSpace.Dot(CameraYInWorldSpace)))
1035         Записывает в bSnapX значение true
1038       Если (!FMath::IsNearlyZero(WidgetXInWorldSpace.Dot(CameraZInWorldSpace)))
1040         Записывает в bSnapY значение true
1044     Если (bIsDraggingY && (!bSnapX || !bSnapY))
1046       Объявляет — const FVector WidgetYInWorldSpace = WidgetTransform.TransformVector(FVector::RightVector);
1048       Если (!FMath::IsNearlyZero(WidgetYInWorldSpace.Dot(CameraYInWorldSpace)))
1050         Записывает в bSnapX значение true
1053       Если (!FMath::IsNearlyZero(WidgetYInWorldSpace.Dot(CameraZInWorldSpace)))
1055         Записывает в bSnapY значение true
1059     Если (bIsDraggingZ && (!bSnapX || !bSnapY))
1061       Объявляет — const FVector WidgetZInWorldSpace = WidgetTransform.TransformVector(FVector::UpVector);
1063       Если (!FMath::IsNearlyZero(WidgetZInWorldSpace.Dot(CameraYInWorldSpace)))
1065         Записывает в bSnapX значение true
1068       Если (!FMath::IsNearlyZero(WidgetZInWorldSpace.Dot(CameraZInWorldSpace)))
1070         Записывает в bSnapY значение true
1076 Если (!bSnapX && !bSnapY)
1078   Возвращает false
1081 Если (!IsAnySnapEnabled())
1083   Возвращает false
1087 Если (InDraggedActorSnapPoints.Num() == 0)
1089   Возвращает false
1092 Объявляет — const FVector2f ViewportSize = AvaViewportClient->GetViewportSize();
1093 Объявляет — const FVector DragOffset = GetDragOffset();
1095 Объявляет — TArray<FVector> DraggedActorsWorldSpaceSnapLocations;
1096 Вызывает DraggedActorsWorldSpaceSnapLocations.Reserve(InDraggedActorSnapPoints.Num())
1099 Перебор — for (const FAvaSnapPoint& SnapPoint : InDraggedActorSnapPoints)
1101   Объявляет — FVector DraggedActorsWorldSpaceSnapLocation = SnapPoint.Location;
1104   Если (SnapPoint.Outer.IsExplicitlyNull())
1106     Обновляет DraggedActorsWorldSpaceSnapLocation операцией += с DragOffset
1108   Иначе
1108     Если (SnapPoint.Outer.IsValid())
1110       Если (SnapPoint.Outer->IsA<AActor>())
1112         Записывает в DraggedActorsWorldSpaceSnapLocation значение Cast<const AActor>(SnapPoint.Outer)->GetRootComponent()->GetComponentTransform().TransformPositionNoScale( DraggedActorsWorldSpaceSnapLocation)
1115       Иначе
1115         Если (SnapPoint.Outer->IsA<UPrimitiveComponent>())
1117           Записывает в DraggedActorsWorldSpaceSnapLocation значение Cast<const UPrimitiveComponent>(SnapPoint.Outer)->GetComponentTransform().TransformPositionNoScale( DraggedActorsWorldSpaceSnapLocation)
1120         Иначе
1122           Вызывает checkNoEntry()
1125     Иначе
1127       Переходит к следующей итерации — continue;
1131   Вызывает DraggedActorsWorldSpaceSnapLocations.Add(DraggedActorsWorldSpaceSnapLocation)
1134 Объявляет — TArray<FVector2f> DraggedActorsScreenSpaceSnapLocations_Current;
1135 Вызывает DraggedActorsScreenSpaceSnapLocations_Current.Reserve(InDraggedActorSnapPoints.Num())
1138 Перебор — for (FVector& WorldSnapLocation : DraggedActorsWorldSpaceSnapLocations)
1140   Объявляет — double Distance;
1141   Объявляет — FVector2f ScreenLocation;
1142   Вызывает AvaViewportClient->WorldPositionToViewportPosition(WorldSnapLocation, ScreenLocation, Distance)
1144   Вызывает DraggedActorsScreenSpaceSnapLocations_Current.Add(ScreenLocation)
1147 Объявляет — TArray<FVector2f> DraggedActorsScreenSpaceSnapLocations_Snapped(DraggedActorsScreenSpaceSnapLocations_Current);
1150 Операция — struct SnapPointDistance { int32 ClosestSnapPointIdx; bool bSnappedToPoint; double SnapDistance; }
1157 Объявляет — int32 ClosestActorScreenSnapPointIdxX = INDEX_NONE;
1158 Объявляет — int32 ClosestActorScreenSnapPointIdxY = INDEX_NONE;
1159 Объявляет — float ClosestActorScreenSnapPointDistanceX = -1;
1160 Объявляет — float ClosestActorScreenSnapPointDistanceY = -1;
1161 Объявляет — float SnapDistance;
1162 Объявляет — TArray<bool> bWasAnchorSnappedX;
1163 Объявляет — TArray<bool> bWasAnchorSnappedY;
1164 Объявляет — TArray<int32> AnchorClosestSnappedToPointIdxX;
1165 Объявляет — TArray<int32> AnchorClosestSnappedToPointIdxY;
1167 Вызывает bWasAnchorSnappedX.SetNum(InDraggedActorSnapPoints.Num())
1168 Вызывает bWasAnchorSnappedY.SetNum(InDraggedActorSnapPoints.Num())
1169 Вызывает AnchorClosestSnappedToPointIdxX.SetNum(InDraggedActorSnapPoints.Num())
1170 Вызывает AnchorClosestSnappedToPointIdxY.SetNum(InDraggedActorSnapPoints.Num())
1173 Цикл — for (int32 ActorScreenSnapPointIdx = 0; ActorScreenSnapPointIdx < DraggedActorsScreenSpaceSnapLocations_Snapped.Num(); ++ActorScreenSnapPointIdx)
1175   Если (bSnapX)
1177     Записывает в bWasAnchorSnappedX[ActorScreenSnapPointIdx] значение SnapX(DraggedActorsScreenSpaceSnapLocations_Snapped[ActorScreenSnapPointIdx].X, ViewportSize.X, AnchorClosestSnappedToPointIdxX[ActorScreenSnapPointIdx], SnapDistance)
1180     Если (SnapDistance >= 0 && (ClosestActorScreenSnapPointDistanceX < 0 || SnapDistance < ClosestActorScreenSnapPointDistanceX))
1182       Записывает в ClosestActorScreenSnapPointIdxX значение ActorScreenSnapPointIdx
1183       Записывает в ClosestActorScreenSnapPointDistanceX значение SnapDistance
1187   Если (bSnapY)
1189     Записывает в bWasAnchorSnappedY[ActorScreenSnapPointIdx] значение SnapY(DraggedActorsScreenSpaceSnapLocations_Snapped[ActorScreenSnapPointIdx].Y, ViewportSize.Y, AnchorClosestSnappedToPointIdxY[ActorScreenSnapPointIdx], SnapDistance)
1192     Если (SnapDistance >= 0 && (ClosestActorScreenSnapPointDistanceY < 0 || SnapDistance < ClosestActorScreenSnapPointDistanceY))
1194       Записывает в ClosestActorScreenSnapPointIdxY значение ActorScreenSnapPointIdx
1195       Записывает в ClosestActorScreenSnapPointDistanceY значение SnapDistance
1200 Записывает в bSnappedToLinkX значение (ClosestActorScreenSnapPointIdxX != INDEX_NONE && ClosestActorScreenSnapPointDistanceX >= 0 && ClosestActorScreenSnapPointDistanceX <= FAvaSnapOperation::MaximumSnapDistance)
1201 Записывает в bSnappedToLinkY значение (ClosestActorScreenSnapPointIdxY != INDEX_NONE && ClosestActorScreenSnapPointDistanceY >= 0 && ClosestActorScreenSnapPointDistanceY <= FAvaSnapOperation::MaximumSnapDistance)
1204 Если (bSnappedToLinkX || bSnappedToLinkY)
1206   Объявляет — const FTransform ViewTransform = FTransform(CachedSceneView->ViewRotation, CachedSceneView->ViewLocation, FVector::OneVector);
1207   Объявляет — FAvaVisibleArea VisibleArea = AvaViewportClient->GetZoomedVisibleArea();
1208   Объявляет — const float VisibleAreaFraction = VisibleArea.GetVisibleAreaFraction();
1211   Если (bScreenSpace || !bIsFilteredMove)
1213     Если (bSnappedToLinkX)
1215       Вызывает UnfilteredDragSnap(ViewTransform, AvaViewportClient.ToSharedRef(), ViewportSize, VisibleAreaFraction, OutSnapOffset, SnappedToLocation, DraggedActorsWorldSpaceSnapLocations[ClosestActorScreenSnapPointIdxX], DraggedActorsScreenSpaceSnapLocations_Current[ClosestActorScreenSnapPointIdxX], DraggedActorsScreenSpaceSnapLocations_Snapped[ClosestActorScreenSnapPointIdxX], 0, 1, 1.0 )
1223     Если (bSnappedToLinkY)
1225       Вызывает UnfilteredDragSnap(ViewTransform, AvaViewportClient.ToSharedRef(), ViewportSize, VisibleAreaFraction, OutSnapOffset, SnappedToLocation, DraggedActorsWorldSpaceSnapLocations[ClosestActorScreenSnapPointIdxY], DraggedActorsScreenSpaceSnapLocations_Current[ClosestActorScreenSnapPointIdxY], DraggedActorsScreenSpaceSnapLocations_Snapped[ClosestActorScreenSnapPointIdxY], 1, 2, -1.0 )
1234     Записывает в OutSnapOffset значение ViewTransform.TransformVector(OutSnapOffset)
1237   Иначе
1239     Объявляет — const int32 DraggedAxisCount = (bIsDraggingX * 1) + (bIsDraggingY * 1) + (bIsDraggingZ * 1);
1241     Объявляет — FVector DragWorldSpaceOffset1;
1242     Объявляет — FVector DragWorldSpaceOffset2;
1244     Объявляет — FVector SnapOffsetX = FVector::ZeroVector;
1245     Объявляет — FVector SnapOffsetY = FVector::ZeroVector;
1248     Если (DraggedAxisCount == 1)
1250       Объявляет — FVector DragDirection = FVector::ZeroVector;
1252       Если (bIsDraggingX)
1254         Записывает в DragDirection значение WidgetTransform.TransformVector(FVector::ForwardVector)
1256       Иначе
1256         Если (bIsDraggingY)
1258           Записывает в DragDirection значение WidgetTransform.TransformVector(FVector::RightVector)
1260         Иначе
1260           Если (bIsDraggingZ)
1262             Записывает в DragDirection значение WidgetTransform.TransformVector(FVector::UpVector)
1265       Записывает в DragWorldSpaceOffset1 значение DragWorldSpaceOffset2 = DragDirection
1267       Если (bSnappedToLinkX)
1269         Вызывает SingleAxisDragSnap(AvaViewportClient.ToSharedRef(), DraggedActorsScreenSpaceSnapLocations_Snapped[ClosestActorScreenSnapPointIdxX], FVector2f(0.f, 1.f), DraggedActorsWorldSpaceSnapLocations[ClosestActorScreenSnapPointIdxX], bSnappedToLinkX, DragDirection, SnapOffsetX)
1276       Если (bSnappedToLinkY)
1278         Вызывает SingleAxisDragSnap(AvaViewportClient.ToSharedRef(), DraggedActorsScreenSpaceSnapLocations_Snapped[ClosestActorScreenSnapPointIdxY], FVector2f(1.f, 0.f), DraggedActorsWorldSpaceSnapLocations[ClosestActorScreenSnapPointIdxY], bSnappedToLinkY, DragDirection, SnapOffsetY)
1286     Иначе
1286       Если (DraggedAxisCount == 2)
1288         Если (!bIsDraggingX)
1290           Записывает в DragWorldSpaceOffset1 значение WidgetTransform.TransformVector(FVector::RightVector)
1291           Записывает в DragWorldSpaceOffset2 значение WidgetTransform.TransformVector(FVector::UpVector)
1293         Иначе
1293           Если (!bIsDraggingY)
1295             Записывает в DragWorldSpaceOffset1 значение WidgetTransform.TransformVector(FVector::ForwardVector)
1296             Записывает в DragWorldSpaceOffset2 значение WidgetTransform.TransformVector(FVector::UpVector)
1298           Иначе
1300             Записывает в DragWorldSpaceOffset1 значение WidgetTransform.TransformVector(FVector::RightVector)
1301             Записывает в DragWorldSpaceOffset2 значение WidgetTransform.TransformVector(FVector::ForwardVector)
1304         Если (bSnappedToLinkX)
1306           Вызывает DoubleAxisDragSnap(AvaViewportClient.ToSharedRef(), DraggedActorsScreenSpaceSnapLocations_Snapped[ClosestActorScreenSnapPointIdxX], FVector2f(0.f, 1.f), DraggedActorsWorldSpaceSnapLocations[ClosestActorScreenSnapPointIdxX], bSnappedToLinkX, DragWorldSpaceOffset1, DragWorldSpaceOffset2, SnapOffsetX)
1313         Если (bSnappedToLinkY)
1315           Вызывает DoubleAxisDragSnap(AvaViewportClient.ToSharedRef(), DraggedActorsScreenSpaceSnapLocations_Snapped[ClosestActorScreenSnapPointIdxY], FVector2f(1.f, 0.f), DraggedActorsWorldSpaceSnapLocations[ClosestActorScreenSnapPointIdxY], bSnappedToLinkY, DragWorldSpaceOffset1, DragWorldSpaceOffset2, SnapOffsetY)
1323     Если (bSnappedToLinkX && bSnappedToLinkY)
1327       Объявляет — const double SnapDistanceX = SnapOffsetX.SizeSquared();
1328       Объявляет — const double SnapDistanceY = SnapOffsetY.SizeSquared();
1330       Объявляет — const FVector CameraUp = ViewTransform.TransformVectorNoScale(FVector::UpVector);
1331       Объявляет — const FVector CameraRight = ViewTransform.TransformVectorNoScale(FVector::RightVector);
1333       Объявляет — const float CameraUpDotDragOffset1 = CameraUp.Dot(DragWorldSpaceOffset1);
1334       Объявляет — const float CameraUpDotDragOffset2 = CameraUp.Dot(DragWorldSpaceOffset2);
1335       Объявляет — const float CameraRightDotDragOffset1 = CameraRight.Dot(DragWorldSpaceOffset1);
1336       Объявляет — const float CameraRightDotDragOffset2 = CameraRight.Dot(DragWorldSpaceOffset2);
1338       Объявляет — const bool bCameraUpHasAlignedAxis = FMath::IsNearlyEqual(FMath::Abs(CameraUpDotDragOffset1), 1.0) || FMath::IsNearlyEqual(FMath::Abs(CameraUpDotDragOffset2), 1.0);
1341       Объявляет — const bool bCameraRightHasAlignedAxis = FMath::IsNearlyEqual(FMath::Abs(CameraRightDotDragOffset1), 1.0) || FMath::IsNearlyEqual(FMath::Abs(CameraRightDotDragOffset2), 1.0);
1344       Если (bCameraUpHasAlignedAxis && bCameraRightHasAlignedAxis)
1346         Записывает в OutSnapOffset значение SnapOffsetX + SnapOffsetY
1347         Записывает в SnappedToLocation.X значение DraggedActorsScreenSpaceSnapLocations_Snapped[ClosestActorScreenSnapPointIdxX].X
1348         Записывает в SnappedToLocation.Y значение DraggedActorsScreenSpaceSnapLocations_Snapped[ClosestActorScreenSnapPointIdxY].Y
1350       Иначе
1350         Если (SnapDistanceX <= SnapDistanceY)
1352           Записывает в OutSnapOffset значение SnapOffsetX
1353           Записывает в SnappedToLocation.X значение DraggedActorsScreenSpaceSnapLocations_Snapped[ClosestActorScreenSnapPointIdxX].X
1354           Записывает в bSnappedToLinkY значение false
1356         Иначе
1358           Записывает в OutSnapOffset значение SnapOffsetY
1359           Записывает в SnappedToLocation.Y значение DraggedActorsScreenSpaceSnapLocations_Snapped[ClosestActorScreenSnapPointIdxY].Y
1360           Записывает в bSnappedToLinkX значение false
1363     Иначе
1363       Если (bSnappedToLinkX)
1365         Записывает в OutSnapOffset значение SnapOffsetX
1366         Записывает в SnappedToLocation.X значение DraggedActorsScreenSpaceSnapLocations_Snapped[ClosestActorScreenSnapPointIdxX].X
1368       Иначе
1368         Если (bSnappedToLinkY)
1370           Записывает в OutSnapOffset значение SnapOffsetY
1371           Записывает в SnappedToLocation.Y значение DraggedActorsScreenSpaceSnapLocations_Snapped[ClosestActorScreenSnapPointIdxY].Y
1376 Возвращает true
```

<a id="sym-850623"></a>

## FAvaSnapOperation::GetScreenSnapPoint

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaSnapOperation.cpp, строка 1379 · function

```
const FAvaSnapPoint * const FAvaSnapOperation::GetScreenSnapPoint(int32 InScreenSnapPointIdx) const
```

AST · строки 1379–1387

```
1381 Если (ScreenSnapPoints.IsValidIndex(InScreenSnapPointIdx))
1383   Возвращает &ScreenSnapPoints[InScreenSnapPointIdx]
1386 Возвращает nullptr
```

<a id="sym-850624"></a>

## FAvaSnapOperation::GetActorSnapPoint

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaSnapOperation.cpp, строка 1389 · function

```
const FAvaSnapPoint * const FAvaSnapOperation::GetActorSnapPoint(int32 InActorSnapPointIdx) const
```

AST · строки 1389–1397

```
1391 Если (ActorSnapPoints.IsValidIndex(InActorSnapPointIdx))
1393   Возвращает &ActorSnapPoints[InActorSnapPointIdx]
1396 Возвращает nullptr
```

<a id="sym-850625"></a>

## FAvaSnapOperation::GetSnapPointByLink

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaSnapOperation.cpp, строка 1399 · function

```
const FAvaSnapPoint * const FAvaSnapOperation::GetSnapPointByLink(int32 InSnapPointLinkIdx) const
```

AST · строки 1399–1407

```
1401 Если (InSnapPointLinkIdx < ScreenSnapPoints.Num())
1403   Возвращает GetScreenSnapPoint(InSnapPointLinkIdx)
1406 Возвращает GetActorSnapPoint(InSnapPointLinkIdx - ScreenSnapPoints.Num())
```

<a id="sym-850626"></a>

## FAvaSnapOperation::SetSnappedToX

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaSnapOperation.cpp, строка 1409 · function

```
void FAvaSnapOperation::SetSnappedToX(bool bInSnappedTo)
```

Выполняет присваивание bSnappedToLinkX из bInSnappedTo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1409–1412

```
1411 Записывает в bSnappedToLinkX значение bInSnappedTo
```

<a id="sym-850627"></a>

## FAvaSnapOperation::SetSnappedToY

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaSnapOperation.cpp, строка 1414 · function

```
void FAvaSnapOperation::SetSnappedToY(bool bInSnappedTo)
```

Выполняет присваивание bSnappedToLinkY из bInSnappedTo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1414–1417

```
1416 Записывает в bSnappedToLinkY значение bInSnappedTo
```

<a id="sym-850628"></a>

## FAvaSnapOperation::GetSelectionLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaSnapOperation.cpp, строка 1419 · function

```
FVector FAvaSnapOperation::GetSelectionLocation() const
```

AST · строки 1419–1430

```
1421 Если (TSharedPtr<IAvaViewportClient> AvaViewportClient = FAvaViewportUtils::GetAsAvaViewportClient(EditorViewportClient))
1423   Если (FEditorModeTools* ModeTools = EditorViewportClient->GetModeTools())
1425     Возвращает ModeTools->PivotLocation
1429 Возвращает FVector::ZeroVector
```

<a id="sym-850629"></a>

## FAvaSnapOperation::GetDragOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Interaction/AvaSnapOperation.cpp, строка 1432 · function

```
FVector FAvaSnapOperation::GetDragOffset() const
```

AST · строки 1432–1435

```
1434 Возвращает GetSelectionLocation() - SelectionStartLocation
```

<a id="sym-850630"></a>

## FAvaViewportWorldCoordinateConverterProvider::FAvaViewportWorldCoordinateConverterProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Test/AvaViewportWorldCoordinateConverterProvider.cpp, строка 8 · function

```
FAvaViewportWorldCoordinateConverterProvider::FAvaViewportWorldCoordinateConverterProvider(const FTransform & InViewTransform,const FVector2f & InViewportSize)
```

AST · строки 8–13

```
10 Инициализирует — : ViewTransform(InViewTransform) , ViewportSize(InViewportSize)
12 Пустое тело функции.
```

<a id="sym-850631"></a>

## FAvaViewportWorldCoordinateConverterProviderPerspective::FAvaViewportWorldCoordinateConverterProviderPerspective

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Test/AvaViewportWorldCoordinateConverterProvider.cpp, строка 15 · function

```
FAvaViewportWorldCoordinateConverterProviderPerspective::FAvaViewportWorldCoordinateConverterProviderPerspective(FVector InLocation,FRotator InRotation,FVector2f InViewportSize,float InFieldOfView)
```

AST · строки 15–20

```
17 Инициализирует — : FAvaViewportWorldCoordinateConverterProvider(FTransform(InRotation, InLocation, FVector::OneVector), InViewportSize) , FieldOfView(InFieldOfView)
19 Пустое тело функции.
```

<a id="sym-850632"></a>

## FAvaViewportWorldCoordinateConverterProviderPerspective::GetFrustumSizeAtDistance

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Test/AvaViewportWorldCoordinateConverterProvider.cpp, строка 22 · function

```
FVector2D FAvaViewportWorldCoordinateConverterProviderPerspective::GetFrustumSizeAtDistance(double InDistance) const
```

AST · строки 22–34

```
24 Если (!FAvaViewportUtils::IsValidViewportSize(ViewportSize))
26   Возвращает FVector2D::ZeroVector
29 Возвращает FAvaViewportUtils::GetFrustumSizeAtDistance( FieldOfView, ViewportSize.X / ViewportSize.Y, InDistance )
```

<a id="sym-850633"></a>

## FAvaViewportWorldCoordinateConverterProviderPerspective::ViewportPositionToWorldPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Test/AvaViewportWorldCoordinateConverterProvider.cpp, строка 36 · function

```
FVector FAvaViewportWorldCoordinateConverterProviderPerspective::ViewportPositionToWorldPosition(const FVector2f & InViewportPosition,double InDistance) const
```

AST · строки 36–52

```
39 Если (!FAvaViewportUtils::IsValidViewportSize(ViewportSize))
41   Возвращает FVector::ZeroVector
44 Возвращает FAvaViewportUtils::ViewportPositionToWorldPositionPerspective( ViewportSize, InViewportPosition, ViewTransform.GetLocation(), ViewTransform.GetRotation().Rotator(), FieldOfView, InDistance )
```

<a id="sym-850634"></a>

## FAvaViewportWorldCoordinateConverterProviderPerspective::WorldPositionToViewportPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Test/AvaViewportWorldCoordinateConverterProvider.cpp, строка 54 · function

```
void FAvaViewportWorldCoordinateConverterProviderPerspective::WorldPositionToViewportPosition(const FVector & InWorldPosition,FVector2f & OutViewportPosition,double & OutDistance) const
```

AST · строки 54–74

```
57 Если (!FAvaViewportUtils::IsValidViewportSize(ViewportSize))
59   Завершает вызов без значения
62 Записывает в OutViewportPosition значение FVector2f::ZeroVector
63 Записывает в OutDistance значение 0
65 Возвращает FAvaViewportUtils::WorldPositionToViewportPositionPerspective( ViewportSize, InWorldPosition, ViewTransform.GetLocation(), ViewTransform.GetRotation().Rotator(), FieldOfView, OutViewportPosition, OutDistance )
```

<a id="sym-850635"></a>

## FAvaViewportWorldCoordinateConverterProviderOrthographic::FAvaViewportWorldCoordinateConverterProviderOrthographic

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Test/AvaViewportWorldCoordinateConverterProvider.cpp, строка 76 · function

```
FAvaViewportWorldCoordinateConverterProviderOrthographic::FAvaViewportWorldCoordinateConverterProviderOrthographic(FVector InLocation,FRotator InRotation,FVector2f InViewportSize,float InOrthographicWidth)
```

AST · строки 76–81

```
78 Инициализирует — : FAvaViewportWorldCoordinateConverterProvider(FTransform(InRotation, InLocation, FVector::OneVector), InViewportSize) , OrthographicWidth(InOrthographicWidth)
80 Пустое тело функции.
```

<a id="sym-850636"></a>

## FAvaViewportWorldCoordinateConverterProviderOrthographic::GetFrustumSizeAtDistance

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Test/AvaViewportWorldCoordinateConverterProvider.cpp, строка 83 · function

```
FVector2D FAvaViewportWorldCoordinateConverterProviderOrthographic::GetFrustumSizeAtDistance(double InDistance) const
```

AST · строки 83–96

```
85 Если (!FAvaViewportUtils::IsValidViewportSize(ViewportSize))
87   Возвращает FVector2D::ZeroVector
90 Объявляет — const float InverseAspectRatio = ViewportSize.Y / ViewportSize.X;
92 Возвращает { OrthographicWidth, OrthographicWidth * InverseAspectRatio }
```

<a id="sym-850637"></a>

## FAvaViewportWorldCoordinateConverterProviderOrthographic::ViewportPositionToWorldPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Test/AvaViewportWorldCoordinateConverterProvider.cpp, строка 98 · function

```
FVector FAvaViewportWorldCoordinateConverterProviderOrthographic::ViewportPositionToWorldPosition(const FVector2f & InViewportPosition,double InDistance) const
```

AST · строки 98–114

```
101 Если (!FAvaViewportUtils::IsValidViewportSize(ViewportSize))
103   Возвращает FVector::ZeroVector
106 Возвращает FAvaViewportUtils::ViewportPositionToWorldPositionOrthographic( ViewportSize, InViewportPosition, ViewTransform.GetLocation(), ViewTransform.GetRotation().Rotator(), OrthographicWidth, InDistance )
```

<a id="sym-850638"></a>

## FAvaViewportWorldCoordinateConverterProviderOrthographic::WorldPositionToViewportPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Test/AvaViewportWorldCoordinateConverterProvider.cpp, строка 116 · function

```
void FAvaViewportWorldCoordinateConverterProviderOrthographic::WorldPositionToViewportPosition(const FVector & InWorldPosition,FVector2f & OutViewportPosition,double & OutDistance) const
```

AST · строки 116–136

```
119 Если (!FAvaViewportUtils::IsValidViewportSize(ViewportSize))
121   Завершает вызов без значения
124 Записывает в OutViewportPosition значение FVector2f::ZeroVector
125 Записывает в OutDistance значение 0
127 Возвращает FAvaViewportUtils::WorldPositionToViewportPositionOrthographic( ViewportSize, InWorldPosition, ViewTransform.GetLocation(), ViewTransform.GetRotation().Rotator(), OrthographicWidth, OutViewportPosition, OutDistance )
```

<a id="sym-850639"></a>

## FAvaViewportClientUtilityProvider::GetViewportWidgetSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/AvaViewportClientUtilityProvider.cpp, строка 13 · function

```
FVector2f FAvaViewportClientUtilityProvider::GetViewportWidgetSize() const
```

AST · строки 13–16

```
15 Возвращает GetViewportSize() + 2.f * GetViewportOffset()
```

<a id="sym-850640"></a>

## FAvaViewportClientUtilityProvider::GetVirtualViewportScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/AvaViewportClientUtilityProvider.cpp, строка 18 · function

```
FVector2f FAvaViewportClientUtilityProvider::GetVirtualViewportScale() const
```

AST · строки 18–38

```
20 Объявляет — const FVector2f ViewportSize = GetViewportSize();
22 Если (!FAvaViewportUtils::IsValidViewportSize(ViewportSize))
24   Возвращает FVector2f(1.f, 1.f)
27 Объявляет — const FIntPoint VirtualViewportSize = GetVirtualViewportSize();
29 Если (!FAvaViewportUtils::IsValidViewportSize(VirtualViewportSize))
31   Возвращает FVector2f(1.f, 1.f)
34 Возвращает { static_cast<float>(VirtualViewportSize.X) / ViewportSize.X, static_cast<float>(VirtualViewportSize.Y) / ViewportSize.Y }
```

<a id="sym-850641"></a>

## FAvaViewportClientUtilityProvider::GetAverageVirtualViewportScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/AvaViewportClientUtilityProvider.cpp, строка 40 · function

```
float FAvaViewportClientUtilityProvider::GetAverageVirtualViewportScale() const
```

AST · строки 40–45

```
42 Объявляет — const FVector2f VirtualScale = GetVirtualViewportScale();
44 Возвращает VirtualScale.X * 0.5f + VirtualScale.Y * 0.5f
```

<a id="sym-850642"></a>

## FAvaViewportClientUtilityProvider::GetFrustumSizeAtDistance

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/AvaViewportClientUtilityProvider.cpp, строка 47 · function

```
FVector2D FAvaViewportClientUtilityProvider::GetFrustumSizeAtDistance(double InDistance) const
```

AST · строки 47–61

```
49 Объявляет — const FVector2f ViewportSize = GetViewportWidgetSize() - (GetViewportOffset() * 2.f);
51 Если (!FAvaViewportUtils::IsValidViewportSize(ViewportSize))
53   Возвращает FVector2D::ZeroVector
56 Возвращает FAvaViewportUtils::GetFrustumSizeAtDistance( GetUnZoomedFOV(), ViewportSize.X / ViewportSize.Y, InDistance )
```

<a id="sym-850643"></a>

## FAvaViewportClientUtilityProvider::GetZoomedFrustumSizeAtDistance

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/AvaViewportClientUtilityProvider.cpp, строка 63 · function

```
FVector2D FAvaViewportClientUtilityProvider::GetZoomedFrustumSizeAtDistance(double InDistance) const
```

AST · строки 63–77

```
65 Объявляет — const FVector2f ViewportSize = GetViewportSize() - (GetViewportOffset() * 2.f);
67 Если (!FAvaViewportUtils::IsValidViewportSize(ViewportSize))
69   Возвращает FVector2D::ZeroVector
72 Возвращает FAvaViewportUtils::GetFrustumSizeAtDistance( GetZoomedFOV(), ViewportSize.X / ViewportSize.Y, InDistance )
```

<a id="sym-850644"></a>

## FAvaViewportClientUtilityProvider::ViewportPositionToWorldPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/AvaViewportClientUtilityProvider.cpp, строка 79 · function

```
FVector FAvaViewportClientUtilityProvider::ViewportPositionToWorldPosition(const FVector2f & InViewportPosition,double InDistance) const
```

AST · строки 79–129

```
81 Объявляет — const FEditorViewportClient* ViewportClient = AsEditorViewportClient();
83 Если (!ViewportClient)
85   Возвращает FVector::ZeroVector
88 Если (ViewportClient->IsOrtho())
90   Если (!ViewportClient->Viewport)
92     Возвращает FVector::ZeroVector
95   Объявляет — const FVector2f ViewportSize = GetViewportWidgetSize();
97   Если (!FAvaViewportUtils::IsValidViewportSize(ViewportSize))
99     Возвращает FVector::ZeroVector
102   Возвращает FAvaViewportUtils::ViewportPositionToWorldPositionOrthographic( ViewportSize, InViewportPosition, ViewportClient->GetViewLocation(), ViewportClient->GetViewRotation(), ViewportSize.X * ViewportClient->GetOrthoUnitsPerPixel(ViewportClient->Viewport), InDistance )
111 Иначе
113   Объявляет — const FVector2f ViewportSize = GetViewportSize();
115   Если (!FAvaViewportUtils::IsValidViewportSize(ViewportSize))
117     Возвращает FVector::ZeroVector
120   Возвращает FAvaViewportUtils::ViewportPositionToWorldPositionPerspective( ViewportSize, InViewportPosition, ViewportClient->GetViewLocation(), ViewportClient->GetViewRotation(), GetUnZoomedFOV(), InDistance )
```

<a id="sym-850645"></a>

## FAvaViewportClientUtilityProvider::WorldPositionToViewportPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/AvaViewportClientUtilityProvider.cpp, строка 131 · function

```
void FAvaViewportClientUtilityProvider::WorldPositionToViewportPosition(const FVector & InWorldPosition,FVector2f & OutViewportPosition,double & OutDistance) const
```

AST · строки 131–186

```
133 Записывает в OutViewportPosition значение FVector2f::ZeroVector
134 Записывает в OutDistance значение 0
136 Объявляет — const FEditorViewportClient* ViewportClient = AsEditorViewportClient();
138 Если (!ViewportClient)
140   Завершает вызов без значения
143 Если (ViewportClient->IsOrtho())
145   Если (!ViewportClient->Viewport)
147     Завершает вызов без значения
150   Объявляет — const FVector2f ViewportSize = GetViewportWidgetSize();
152   Если (!FAvaViewportUtils::IsValidViewportSize(ViewportSize))
154     Завершает вызов без значения
157   Возвращает FAvaViewportUtils::WorldPositionToViewportPositionOrthographic( ViewportSize, InWorldPosition, ViewportClient->GetViewLocation(), ViewportClient->GetViewRotation(), ViewportSize.X * ViewportClient->GetOrthoUnitsPerPixel(ViewportClient->Viewport), OutViewportPosition, OutDistance )
167 Иначе
169   Объявляет — const FVector2f ViewportSize = GetViewportSize();
171   Если (!FAvaViewportUtils::IsValidViewportSize(ViewportSize))
173     Завершает вызов без значения
176   Возвращает FAvaViewportUtils::WorldPositionToViewportPositionPerspective( ViewportSize, InWorldPosition, ViewportClient->GetViewLocation(), ViewportClient->GetViewRotation(), GetUnZoomedFOV(), OutViewportPosition, OutDistance )
```

<a id="sym-850646"></a>

## FAvaViewportClientUtilityProvider::OnCameraCut

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/AvaViewportClientUtilityProvider.cpp, строка 188 · function

```
void FAvaViewportClientUtilityProvider::OnCameraCut(AActor * InTarget,bool bInJumpCut)
```

AST · строки 188–201

```
190 Если (!IsValid(InTarget))
192   Завершает вызов без значения
195 Вызывает SetViewTarget(InTarget)
197 Если (bInJumpCut)
199   Вызывает NotifyJumpCut(InTarget)
```

<a id="sym-850647"></a>

## FAvaViewportClientUtilityProvider::NotifyJumpCut

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/AvaViewportClientUtilityProvider.cpp, строка 203 · function

```
void FAvaViewportClientUtilityProvider::NotifyJumpCut(AActor * InViewTarget)
```

AST · строки 203–220

```
205 Если (!IsValid(InViewTarget))
207   Завершает вызов без значения
210 Объявляет — TArray<UCameraComponent*> CameraComponents;
211 Вызывает InViewTarget->GetComponents<UCameraComponent>(CameraComponents)
213 Перебор — for (UCameraComponent* CameraComponent : CameraComponents)
215   Если (IsValid(CameraComponent))
217     Вызывает CameraComponent->NotifyCameraCut()
```

<a id="sym-850648"></a>

## FEditorViewportClientUtilityWrapper::FEditorViewportClientUtilityWrapper

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.cpp, строка 13 · function

```
FEditorViewportClientUtilityWrapper::FEditorViewportClientUtilityWrapper(TSharedPtr<const FEditorViewportClient> InEditorViewportClient)
```

AST · строки 13–18

```
15 Вызывает check(InEditorViewportClient.IsValid())
17 Записывает в EditorViewportClientWeak значение InEditorViewportClient
```

<a id="sym-850649"></a>

## FEditorViewportClientUtilityWrapper::GetUnZoomedFOV

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.cpp, строка 20 · function

```
float FEditorViewportClientUtilityWrapper::GetUnZoomedFOV() const
```

AST · строки 20–30

```
22 Объявляет — const FEditorViewportClient* ViewportClient = AsEditorViewportClient();
24 Если (!ViewportClient)
26   Возвращает 0.f
29 Возвращает ViewportClient->ViewFOV
```

<a id="sym-850650"></a>

## FEditorViewportClientUtilityWrapper::GetZoomedFOV

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.cpp, строка 32 · function

```
float FEditorViewportClientUtilityWrapper::GetZoomedFOV() const
```

Возвращает результат GetUnZoomedFOV без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает GetUnZoomedFOV()
```

<a id="sym-850651"></a>

## FEditorViewportClientUtilityWrapper::GetViewportSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.cpp, строка 37 · function

```
FVector2f FEditorViewportClientUtilityWrapper::GetViewportSize() const
```

AST · строки 37–59

```
39 Объявляет — const FEditorViewportClient* ViewportClient = AsEditorViewportClient();
41 Если (!ViewportClient)
43   Возвращает FVector2f::ZeroVector
46 Объявляет — FIntPoint ViewportSize = ViewportClient->Viewport->GetSizeXY();
48 Если (ViewportSize.X <= 0 || ViewportSize.Y <= 0)
50   Если (TSharedPtr<SEditorViewport> EditorWidget = ViewportClient->GetEditorViewportWidget())
52     Объявляет — const FVector2f SizeF = EditorWidget->GetTickSpaceGeometry().GetAbsoluteSize();
53     Записывает в ViewportSize.X значение SizeF.X
54     Записывает в ViewportSize.Y значение SizeF.Y
58 Возвращает {static_cast<float>(ViewportSize.X), static_cast<float>(ViewportSize.Y)}
```

<a id="sym-850652"></a>

## FEditorViewportClientUtilityWrapper::GetViewportOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.cpp, строка 61 · function

```
FVector2f FEditorViewportClientUtilityWrapper::GetViewportOffset() const
```

AST · строки 61–64

```
63 Возвращает FVector2f::ZeroVector
```

<a id="sym-850653"></a>

## FEditorViewportClientUtilityWrapper::GetVisibleArea

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.cpp, строка 66 · function

```
FAvaVisibleArea FEditorViewportClientUtilityWrapper::GetVisibleArea() const
```

AST · строки 66–69

```
68 Возвращает FAvaVisibleArea(GetViewportSize())
```

<a id="sym-850654"></a>

## FEditorViewportClientUtilityWrapper::GetViewportViewTransform

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.cpp, строка 71 · function

```
FTransform FEditorViewportClientUtilityWrapper::GetViewportViewTransform() const
```

AST · строки 71–75

```
74 Возвращает FAvaViewportUtils::GetViewportViewTransform(const_cast<FEditorViewportClient*>(AsEditorViewportClient()))
```

<a id="sym-850655"></a>

## FEditorViewportClientUtilityWrapper::GetVirtualViewportSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.cpp, строка 77 · function

```
FIntPoint FEditorViewportClientUtilityWrapper::GetVirtualViewportSize() const
```

AST · строки 77–81

```
79 Объявляет — FVector2f ViewportSize = GetViewportSize();
80 Возвращает {FMath::RoundToInt(ViewportSize.X), FMath::RoundToInt(ViewportSize.Y)}
```

<a id="sym-850656"></a>

## FEditorViewportClientUtilityWrapper::GetViewportWidgetSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.cpp, строка 83 · function

```
FVector2f FEditorViewportClientUtilityWrapper::GetViewportWidgetSize() const
```

Возвращает результат GetViewportSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает GetViewportSize()
```

<a id="sym-850657"></a>

## FEditorViewportClientUtilityWrapper::GetViewportDPIScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.cpp, строка 88 · function

```
float FEditorViewportClientUtilityWrapper::GetViewportDPIScale() const
```

AST · строки 88–92

```
91 Возвращает 1.f
```

<a id="sym-850658"></a>

## FEditorViewportClientUtilityWrapper::GetVirtualVisibleArea

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.cpp, строка 94 · function

```
FAvaVisibleArea FEditorViewportClientUtilityWrapper::GetVirtualVisibleArea() const
```

Возвращает результат GetVisibleArea без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает GetVisibleArea()
```

<a id="sym-850659"></a>

## FEditorViewportClientUtilityWrapper::GetZoomedVisibleArea

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.cpp, строка 99 · function

```
FAvaVisibleArea FEditorViewportClientUtilityWrapper::GetZoomedVisibleArea() const
```

Возвращает результат GetVisibleArea без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает GetVisibleArea()
```

<a id="sym-850660"></a>

## FEditorViewportClientUtilityWrapper::GetVirtualZoomedVisibleArea

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.cpp, строка 104 · function

```
FAvaVisibleArea FEditorViewportClientUtilityWrapper::GetVirtualZoomedVisibleArea() const
```

Возвращает результат GetVisibleArea без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает GetVisibleArea()
```

<a id="sym-850661"></a>

## FEditorViewportClientUtilityWrapper::GetUnconstrainedViewportMousePosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.cpp, строка 109 · function

```
FVector2f FEditorViewportClientUtilityWrapper::GetUnconstrainedViewportMousePosition() const
```

AST · строки 109–130

```
111 Объявляет — const FEditorViewportClient* ViewportClient = AsEditorViewportClient();
113 Если (!ViewportClient)
115   Возвращает FVector2f::ZeroVector
118 Если (ViewportClient->Viewport)
120   Возвращает { static_cast<float>(ViewportClient->Viewport->GetMouseX()), static_cast<float>(ViewportClient->Viewport->GetMouseY()) }
126 Возвращает { static_cast<float>(ViewportClient->GetCachedMouseX()), static_cast<float>(ViewportClient->GetCachedMouseY()) }
```

<a id="sym-850662"></a>

## FEditorViewportClientUtilityWrapper::GetConstrainedViewportMousePosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.cpp, строка 132 · function

```
FVector2f FEditorViewportClientUtilityWrapper::GetConstrainedViewportMousePosition() const
```

Возвращает результат GetUnconstrainedViewportMousePosition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает GetUnconstrainedViewportMousePosition()
```

<a id="sym-850663"></a>

## FEditorViewportClientUtilityWrapper::GetUnconstrainedZoomedViewportMousePosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.cpp, строка 137 · function

```
FVector2f FEditorViewportClientUtilityWrapper::GetUnconstrainedZoomedViewportMousePosition() const
```

Возвращает результат GetUnconstrainedViewportMousePosition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает GetUnconstrainedViewportMousePosition()
```

<a id="sym-850664"></a>

## FEditorViewportClientUtilityWrapper::GetConstrainedZoomedViewportMousePosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.cpp, строка 142 · function

```
FVector2f FEditorViewportClientUtilityWrapper::GetConstrainedZoomedViewportMousePosition() const
```

Возвращает результат GetUnconstrainedViewportMousePosition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает GetUnconstrainedViewportMousePosition()
```

<a id="sym-850665"></a>

## FEditorViewportClientUtilityWrapper::GetViewportWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.cpp, строка 147 · function

```
UWorld * FEditorViewportClientUtilityWrapper::GetViewportWorld() const
```

AST · строки 147–155

```
149 Если (const FEditorViewportClient* ViewportClient = AsEditorViewportClient())
151   Возвращает ViewportClient->GetWorld()
154 Возвращает nullptr
```

<a id="sym-850666"></a>

## FEditorViewportClientUtilityWrapper::AsEditorViewportClient

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.cpp, строка 157 · function

```
const FEditorViewportClient * FEditorViewportClientUtilityWrapper::AsEditorViewportClient() const
```

AST · строки 157–160

```
159 Возвращает EditorViewportClientWeak.Pin().Get()
```

<a id="sym-850667"></a>

## FEditorViewportClientUtilityWrapper::IsValidLevelEditorViewportClient

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.cpp, строка 162 · function

```
bool FEditorViewportClientUtilityWrapper::IsValidLevelEditorViewportClient(const FViewportClient * InViewportClient)
```

AST · строки 162–196

```
164 Если (!InViewportClient)
166   Возвращает false
169 Объявляет — FLevelEditorModule* LevelEditorModule = FAvaLevelEditorUtils::GetLevelEditorModule();
170 Если (!LevelEditorModule)
172   Возвращает false
175 Объявляет — TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule->GetFirstLevelEditor();
176 Если (!LevelEditor.IsValid())
178   Возвращает false
181 Объявляет — FEditorViewportClient* FocusedClient = LevelEditor->GetEditorModeManager().GetFocusedViewportClient();
182 Объявляет — TArray<TSharedPtr<SLevelViewport>> Viewports = LevelEditor->GetViewports();
184 Перебор — for (const TSharedPtr<SLevelViewport>& Viewport : Viewports)
186   Если (Viewport.IsValid())
188     Если (Viewport->GetViewportClient().Get() == InViewportClient)
190       Возвращает true
195 Возвращает false
```

<a id="sym-850668"></a>

## FEditorViewportClientUtilityWrapper::GetValidLevelEditorViewportClient

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.cpp, строка 198 · function

```
FEditorViewportClient * FEditorViewportClientUtilityWrapper::GetValidLevelEditorViewportClient(const FViewport * InViewport)
```

AST · строки 198–235

```
200 Если (!InViewport)
202   Возвращает nullptr
205 Объявляет — FLevelEditorModule* LevelEditorModule = FAvaLevelEditorUtils::GetLevelEditorModule();
206 Если (!LevelEditorModule)
208   Возвращает nullptr
211 Объявляет — TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule->GetFirstLevelEditor();
212 Если (!LevelEditor.IsValid())
214   Возвращает nullptr
217 Объявляет — FEditorViewportClient* FocusedClient = LevelEditor->GetEditorModeManager().GetFocusedViewportClient();
218 Объявляет — TArray<TSharedPtr<SLevelViewport>> Viewports = LevelEditor->GetViewports();
220 Перебор — for (const TSharedPtr<SLevelViewport>& Viewport : Viewports)
222   Если (Viewport.IsValid())
224     Если (TSharedPtr<FEditorViewportClient> ViewportClient = Viewport->GetViewportClient())
226       Если (ViewportClient->Viewport == InViewport)
228         Возвращает ViewportClient.Get()
234 Возвращает nullptr
```

<a id="sym-850669"></a>

## FEditorViewportClientUtilityWrapper::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.h, строка 14 · prototype

```
FEditorViewportClientUtilityWrapper::UE_AVA_INHERITS_WITH_SUPER(FEditorViewportClientUtilityWrapper,FAvaViewportClientUtilityProvider)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-850670"></a>

## FEditorViewportClientUtilityWrapper::GetValidLevelEditorViewportClient

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.h, строка 17 · prototype

```
FEditorViewportClient * FEditorViewportClientUtilityWrapper::GetValidLevelEditorViewportClient(const FViewport * InViewport)
```

[Разбор связанной реализации](symbols-0851.md#sym-850668)

<a id="sym-850671"></a>

## FEditorViewportClientUtilityWrapper::FEditorViewportClientUtilityWrapper

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.h, строка 19 · prototype

```
FEditorViewportClientUtilityWrapper::FEditorViewportClientUtilityWrapper(TSharedPtr<const FEditorViewportClient> InEditorViewportClient)
```

[Разбор связанной реализации](symbols-0851.md#sym-850648)

<a id="sym-850672"></a>

## FEditorViewportClientUtilityWrapper::GetViewportSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.h, строка 24 · prototype

```
FVector2f FEditorViewportClientUtilityWrapper::GetViewportSize() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850651)

Комментарий исходника

```
~ Begin IAvaViewportWorldCoordinateConverter
```

<a id="sym-850673"></a>

## FEditorViewportClientUtilityWrapper::GetViewportViewTransform

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.h, строка 25 · prototype

```
FTransform FEditorViewportClientUtilityWrapper::GetViewportViewTransform() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850654)

<a id="sym-850674"></a>

## FEditorViewportClientUtilityWrapper::IsMotionDesignViewport

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.h, строка 29 · function

```
bool FEditorViewportClientUtilityWrapper::IsMotionDesignViewport() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–29

```
29 Возвращает false
```

<a id="sym-850675"></a>

## FEditorViewportClientUtilityWrapper::AsEditorViewportClient

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.h, строка 30 · prototype

```
const FEditorViewportClient * FEditorViewportClientUtilityWrapper::AsEditorViewportClient() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850666)

<a id="sym-850676"></a>

## FEditorViewportClientUtilityWrapper::SupportsZoom

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.h, строка 31 · function

```
bool FEditorViewportClientUtilityWrapper::SupportsZoom() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-850677"></a>

## FEditorViewportClientUtilityWrapper::GetUnZoomedFOV

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.h, строка 32 · prototype

```
float FEditorViewportClientUtilityWrapper::GetUnZoomedFOV() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850649)

<a id="sym-850678"></a>

## FEditorViewportClientUtilityWrapper::GetZoomedFOV

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.h, строка 33 · prototype

```
float FEditorViewportClientUtilityWrapper::GetZoomedFOV() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850650)

<a id="sym-850679"></a>

## FEditorViewportClientUtilityWrapper::GetViewportOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.h, строка 34 · prototype

```
FVector2f FEditorViewportClientUtilityWrapper::GetViewportOffset() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850652)

<a id="sym-850680"></a>

## FEditorViewportClientUtilityWrapper::GetVirtualViewportSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.h, строка 35 · prototype

```
FIntPoint FEditorViewportClientUtilityWrapper::GetVirtualViewportSize() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850655)

<a id="sym-850681"></a>

## FEditorViewportClientUtilityWrapper::GetViewportWidgetSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.h, строка 36 · prototype

```
FVector2f FEditorViewportClientUtilityWrapper::GetViewportWidgetSize() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850656)

<a id="sym-850682"></a>

## FEditorViewportClientUtilityWrapper::GetViewportDPIScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.h, строка 37 · prototype

```
float FEditorViewportClientUtilityWrapper::GetViewportDPIScale() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850657)

<a id="sym-850683"></a>

## FEditorViewportClientUtilityWrapper::GetVirtualVisibleArea

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.h, строка 38 · prototype

```
FAvaVisibleArea FEditorViewportClientUtilityWrapper::GetVirtualVisibleArea() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850658)

<a id="sym-850684"></a>

## FEditorViewportClientUtilityWrapper::GetZoomedVisibleArea

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.h, строка 39 · prototype

```
FAvaVisibleArea FEditorViewportClientUtilityWrapper::GetZoomedVisibleArea() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850659)

<a id="sym-850685"></a>

## FEditorViewportClientUtilityWrapper::GetVirtualZoomedVisibleArea

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.h, строка 40 · prototype

```
FAvaVisibleArea FEditorViewportClientUtilityWrapper::GetVirtualZoomedVisibleArea() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850660)

<a id="sym-850686"></a>

## FEditorViewportClientUtilityWrapper::GetVisibleArea

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.h, строка 41 · prototype

```
FAvaVisibleArea FEditorViewportClientUtilityWrapper::GetVisibleArea() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850653)

<a id="sym-850687"></a>

## FEditorViewportClientUtilityWrapper::GetUnconstrainedViewportMousePosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.h, строка 42 · prototype

```
FVector2f FEditorViewportClientUtilityWrapper::GetUnconstrainedViewportMousePosition() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850661)

<a id="sym-850688"></a>

## FEditorViewportClientUtilityWrapper::GetConstrainedViewportMousePosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.h, строка 43 · prototype

```
FVector2f FEditorViewportClientUtilityWrapper::GetConstrainedViewportMousePosition() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850662)

<a id="sym-850689"></a>

## FEditorViewportClientUtilityWrapper::GetUnconstrainedZoomedViewportMousePosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.h, строка 44 · prototype

```
FVector2f FEditorViewportClientUtilityWrapper::GetUnconstrainedZoomedViewportMousePosition() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850663)

<a id="sym-850690"></a>

## FEditorViewportClientUtilityWrapper::GetConstrainedZoomedViewportMousePosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.h, строка 45 · prototype

```
FVector2f FEditorViewportClientUtilityWrapper::GetConstrainedZoomedViewportMousePosition() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850664)

<a id="sym-850691"></a>

## FEditorViewportClientUtilityWrapper::GetSnapOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.h, строка 46 · function

```
TSharedPtr<FAvaSnapOperation> FEditorViewportClientUtilityWrapper::GetSnapOperation() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 46–46

```
46 Возвращает nullptr
```

<a id="sym-850692"></a>

## FEditorViewportClientUtilityWrapper::StartSnapOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.h, строка 47 · function

```
TSharedPtr<FAvaSnapOperation> FEditorViewportClientUtilityWrapper::StartSnapOperation()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 47–47

```
47 Возвращает nullptr
```

<a id="sym-850693"></a>

## FEditorViewportClientUtilityWrapper::EndSnapOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.h, строка 48 · function

```
bool FEditorViewportClientUtilityWrapper::EndSnapOperation(FAvaSnapOperation * InSnapOperation)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–48

```
48 Возвращает false
```

<a id="sym-850694"></a>

## FEditorViewportClientUtilityWrapper::OnActorSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.h, строка 49 · function

```
void FEditorViewportClientUtilityWrapper::OnActorSelectionChanged()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-850695"></a>

## FEditorViewportClientUtilityWrapper::GetZoomController

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.h, строка 50 · function

```
TSharedPtr<FAvaCameraZoomController> FEditorViewportClientUtilityWrapper::GetZoomController() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 50–50

```
50 Возвращает nullptr
```

<a id="sym-850696"></a>

## FEditorViewportClientUtilityWrapper::GetCameraComponentViewTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.h, строка 51 · function

```
UCameraComponent * FEditorViewportClientUtilityWrapper::GetCameraComponentViewTarget() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 51–51

```
51 Возвращает nullptr
```

<a id="sym-850697"></a>

## FEditorViewportClientUtilityWrapper::GetViewTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.h, строка 52 · function

```
AActor * FEditorViewportClientUtilityWrapper::GetViewTarget() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 52–52

```
52 Возвращает nullptr
```

<a id="sym-850698"></a>

## FEditorViewportClientUtilityWrapper::SetViewTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.h, строка 53 · function

```
void FEditorViewportClientUtilityWrapper::SetViewTarget(TWeakObjectPtr<AActor> InViewTarget)
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-850699"></a>

## FEditorViewportClientUtilityWrapper::GetViewportWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.h, строка 54 · prototype

```
UWorld * FEditorViewportClientUtilityWrapper::GetViewportWorld() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850665)

<a id="sym-850700"></a>

## FEditorViewportClientUtilityWrapper::GetPostProcessManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/ViewportClient/EditorViewportClientUtilityWrapper.h, строка 55 · function

```
TSharedPtr<FAvaViewportPostProcessManager> FEditorViewportClientUtilityWrapper::GetPostProcessManager() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 55–55

```
55 Возвращает nullptr
```

<a id="sym-850701"></a>

## FAvaViewportBackgroundVisualizer::FAvaViewportBackgroundVisualizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBackgroundVisualizer.cpp, строка 25 · function

```
FAvaViewportBackgroundVisualizer::FAvaViewportBackgroundVisualizer(TSharedRef<IAvaViewportClient> InAvaViewportClient)
```

AST · строки 25–51

```
26 Инициализирует — : FAvaViewportPostProcessVisualizer(InAvaViewportClient)
28 Записывает в bRequiresTonemapperSetting значение true
30 Записывает в TextureOffset значение FVector::ZeroVector
31 Записывает в TextureScale значение FVector::ZeroVector
33 Объявляет — const UAvaViewportSettings* ViewportSettings = GetDefault<UAvaViewportSettings>();
35 Если (!ViewportSettings)
37   Вызывает UE_LOGF(AvaViewportLog, Warning, "FAvaViewportBackgroundVisualizer::FAvaViewportBackgroundVisualizer: Unable to find viewport settings.")
38   Завершает вызов без значения
41 Объявляет — UMaterial* BackgroundMaterial = ViewportSettings->ViewportBackgroundMaterial.LoadSynchronous();
43 Если (!BackgroundMaterial)
45   Вызывает UE_LOGF(AvaViewportLog, Warning, "FAvaViewportBackgroundVisualizer::FAvaViewportBackgroundVisualizer: Unable to find background material.")
46   Завершает вызов без значения
49 Записывает в PostProcessBaseMaterial значение BackgroundMaterial
50 Записывает в PostProcessMaterial значение UMaterialInstanceDynamic::Create(BackgroundMaterial, GetTransientPackage())
```

<a id="sym-850702"></a>

## FAvaViewportBackgroundVisualizer::GetTexture

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBackgroundVisualizer.cpp, строка 53 · function

```
UTexture * FAvaViewportBackgroundVisualizer::GetTexture() const
```

AST · строки 53–56

```
55 Возвращает Texture
```

<a id="sym-850703"></a>

## FAvaViewportBackgroundVisualizer::SetTexture

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBackgroundVisualizer.cpp, строка 58 · function

```
void FAvaViewportBackgroundVisualizer::SetTexture(UTexture * InTexture)
```

AST · строки 58–69

```
60 Если (Texture == InTexture)
62   Завершает вызов без значения
65 Вызывает SetTextureInternal(InTexture)
67 Вызывает UpdatePostProcessInfo()
68 Вызывает UpdatePostProcessMaterial()
```

<a id="sym-850704"></a>

## FAvaViewportBackgroundVisualizer::AddReferencedObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBackgroundVisualizer.cpp, строка 71 · function

```
void FAvaViewportBackgroundVisualizer::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 71–79

```
73 Вызывает Super::AddReferencedObjects(InCollector)
75 Если (Texture)
77   Вызывает InCollector.AddReferencedObject(Texture)
```

<a id="sym-850705"></a>

## FAvaViewportBackgroundVisualizer::GetReferencerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBackgroundVisualizer.cpp, строка 81 · function

```
FString FAvaViewportBackgroundVisualizer::GetReferencerName() const
```

AST · строки 81–84

```
83 Возвращает UE::AvaViewport::Private::BackgroundReferencerName
```

<a id="sym-850706"></a>

## FAvaViewportBackgroundVisualizer::UpdateForViewport

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBackgroundVisualizer.cpp, строка 86 · function

```
void FAvaViewportBackgroundVisualizer::UpdateForViewport(const FAvaVisibleArea & InVisibleArea,const FVector2f & InVisibleAreaOffset,const FVector2f & InWidgetSize,const FVector2f & InCameraOffset)
```

AST · строки 86–136

```
89 Если (FMath::IsNearlyZero(PostProcessOpacity) || !Texture || !PostProcessMaterial)
91   Завершает вызов без значения
94 Если (!InVisibleArea.IsValid())
96   Завершает вызов без значения
99 Если (!FAvaViewportUtils::IsValidViewportSize(InWidgetSize))
101   Завершает вызов без значения
104 Объявляет — const FVector2f ImageSize = {Texture->GetSurfaceWidth(), Texture->GetSurfaceHeight()};
106 Если (!FAvaViewportUtils::IsValidViewportSize(ImageSize))
108   Завершает вызов без значения
111 Объявляет — using namespace UE::AvaViewport::Private;
113 Объявляет — const FVector2f WidgetBasedScale = InVisibleArea.AbsoluteSize / InWidgetSize;
114 Объявляет — const float VisibleAreaFraction = InVisibleArea.GetVisibleAreaFraction();
115 Объявляет — const FVector2f Scale = WidgetBasedScale / VisibleAreaFraction;
117 Если (!FMath::IsNearlyEqual(TextureScale.X, Scale.X) || !FMath::IsNearlyEqual(TextureScale.Y, Scale.Y))
120   Записывает в TextureScale.X значение Scale.X
121   Записывает в TextureScale.Y значение Scale.Y
122   Записывает в TextureOffset.Z значение 0.f
123   Вызывает PostProcessMaterial->SetVectorParameterValue(TextureScaleName, TextureScale)
126 Объявляет — const FVector2f TopLeft = (InVisibleArea.GetVisiblePosition(FVector2f::ZeroVector) + InVisibleAreaOffset) * InVisibleArea.DPIScale;
128 Если (!FMath::IsNearlyEqual(TextureOffset.X, TopLeft.X) || !FMath::IsNearlyEqual(TextureOffset.Y, TopLeft.Y))
131   Записывает в TextureOffset.X значение TopLeft.X
132   Записывает в TextureOffset.Y значение TopLeft.Y
133   Записывает в TextureOffset.Z значение 0.f
134   Вызывает PostProcessMaterial->SetVectorParameterValue(TextureOffsetName, TextureOffset)
```

<a id="sym-850707"></a>

## FAvaViewportBackgroundVisualizer::LoadPostProcessInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBackgroundVisualizer.cpp, строка 138 · function

```
void FAvaViewportBackgroundVisualizer::LoadPostProcessInfo(const FAvaViewportPostProcessInfo & InPostProcessInfo)
```

AST · строки 138–143

```
140 Вызывает Super::LoadPostProcessInfo(InPostProcessInfo)
142 Вызывает SetTextureInternal(InPostProcessInfo.Texture.LoadSynchronous())
```

<a id="sym-850708"></a>

## FAvaViewportBackgroundVisualizer::UpdatePostProcessInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBackgroundVisualizer.cpp, строка 145 · function

```
void FAvaViewportBackgroundVisualizer::UpdatePostProcessInfo(FAvaViewportPostProcessInfo & InPostProcessInfo) const
```

AST · строки 145–150

```
147 Вызывает Super::UpdatePostProcessInfo(InPostProcessInfo)
149 Записывает в InPostProcessInfo.Texture значение Texture
```

<a id="sym-850709"></a>

## FAvaViewportBackgroundVisualizer::UpdatePostProcessMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBackgroundVisualizer.cpp, строка 152 · function

```
void FAvaViewportBackgroundVisualizer::UpdatePostProcessMaterial()
```

AST · строки 152–165

```
154 Если (!PostProcessMaterial)
156   Вызывает UE_LOGF(AvaViewportLog, Warning, "FAvaViewportBackgroundVisualizer::UpdatePostProcessMaterial: Invalid post process material.")
157   Завершает вызов без значения
160 Вызывает Super::UpdatePostProcessMaterial()
162 Объявляет — using namespace UE::AvaViewport::Private;
164 Вызывает PostProcessMaterial->SetTextureParameterValue(TextureObjectName, Texture)
```

<a id="sym-850710"></a>

## FAvaViewportBackgroundVisualizer::SetupPostProcessSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBackgroundVisualizer.cpp, строка 167 · function

```
bool FAvaViewportBackgroundVisualizer::SetupPostProcessSettings(FPostProcessSettings & InPostProcessSettings) const
```

AST · строки 167–175

```
169 Если (!IsValid(Texture))
171   Возвращает false
174 Возвращает FAvaViewportPostProcessVisualizer::SetupPostProcessSettings(InPostProcessSettings)
```

<a id="sym-850711"></a>

## FAvaViewportBackgroundVisualizer::SetTextureInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBackgroundVisualizer.cpp, строка 177 · function

```
void FAvaViewportBackgroundVisualizer::SetTextureInternal(UTexture * InTexture)
```

AST · строки 177–187

```
179 Если (!IsValid(InTexture))
181   Записывает в Texture значение nullptr
183 Иначе
185   Записывает в Texture значение InTexture
```

<a id="sym-850712"></a>

## FAvaViewportBackgroundVisualizer::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBackgroundVisualizer.h, строка 14 · prototype

```
FAvaViewportBackgroundVisualizer::UE_AVA_INHERITS_WITH_SUPER(FAvaViewportBackgroundVisualizer,FAvaViewportPostProcessVisualizer)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-850713"></a>

## FAvaViewportBackgroundVisualizer::~FAvaViewportBackgroundVisualizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBackgroundVisualizer.h, строка 17 · prototype

```
FAvaViewportBackgroundVisualizer::~FAvaViewportBackgroundVisualizer()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-850714"></a>

## FAvaViewportBackgroundVisualizer::GetTexture

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBackgroundVisualizer.h, строка 19 · prototype

```
UTexture * FAvaViewportBackgroundVisualizer::GetTexture() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850702)

<a id="sym-850715"></a>

## FAvaViewportBackgroundVisualizer::SetTexture

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBackgroundVisualizer.h, строка 20 · prototype

```
void FAvaViewportBackgroundVisualizer::SetTexture(UTexture * InTexture)
```

[Разбор связанной реализации](symbols-0851.md#sym-850703)

<a id="sym-850716"></a>

## FAvaViewportBackgroundVisualizer::UpdateForViewport

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBackgroundVisualizer.h, строка 23 · prototype

```
void FAvaViewportBackgroundVisualizer::UpdateForViewport(const FAvaVisibleArea & InVisibleArea,const FVector2f & InVisibleAreaOffset,const FVector2f & InWidgetSize,const FVector2f & InCameraOffset)
```

[Разбор связанной реализации](symbols-0851.md#sym-850706)

Комментарий исходника

```
~ Begin FAvaViewportPostProcessVisualizer
```

<a id="sym-850717"></a>

## FAvaViewportBackgroundVisualizer::AddReferencedObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBackgroundVisualizer.h, строка 28 · prototype

```
void FAvaViewportBackgroundVisualizer::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0851.md#sym-850704)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-850718"></a>

## FAvaViewportBackgroundVisualizer::GetReferencerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBackgroundVisualizer.h, строка 29 · prototype

```
FString FAvaViewportBackgroundVisualizer::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850705)

<a id="sym-850719"></a>

## FAvaViewportBackgroundVisualizer::SetTextureInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBackgroundVisualizer.h, строка 43 · prototype

```
void FAvaViewportBackgroundVisualizer::SetTextureInternal(UTexture * InTexture)
```

[Разбор связанной реализации](symbols-0851.md#sym-850711)

<a id="sym-850720"></a>

## FAvaViewportBackgroundVisualizer::LoadPostProcessInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBackgroundVisualizer.h, строка 46 · prototype

```
void FAvaViewportBackgroundVisualizer::LoadPostProcessInfo(const FAvaViewportPostProcessInfo & InPostProcessInfo)
```

[Разбор связанной реализации](symbols-0851.md#sym-850707)

Комментарий исходника

```
~ Begin FAvaViewportPostProcessVisualizer
```

<a id="sym-850721"></a>

## FAvaViewportBackgroundVisualizer::UpdatePostProcessInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBackgroundVisualizer.h, строка 47 · prototype

```
void FAvaViewportBackgroundVisualizer::UpdatePostProcessInfo(FAvaViewportPostProcessInfo & InPostProcessInfo) const
```

[Разбор связанной реализации](symbols-0851.md#sym-850708)

<a id="sym-850722"></a>

## FAvaViewportBackgroundVisualizer::UpdatePostProcessMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBackgroundVisualizer.h, строка 48 · prototype

```
void FAvaViewportBackgroundVisualizer::UpdatePostProcessMaterial()
```

[Разбор связанной реализации](symbols-0851.md#sym-850709)

<a id="sym-850723"></a>

## FAvaViewportBackgroundVisualizer::SetupPostProcessSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBackgroundVisualizer.h, строка 49 · prototype

```
bool FAvaViewportBackgroundVisualizer::SetupPostProcessSettings(FPostProcessSettings & InPostProcessSettings) const
```

[Разбор связанной реализации](symbols-0851.md#sym-850710)

<a id="sym-850724"></a>

## FAvaViewportBoundingBoxVisualizerProvider::CreateVisualizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBoundingBoxVisualizer.cpp, строка 20 · function

```
TSharedRef<IAvaViewportBoundingBoxVisualizer> FAvaViewportBoundingBoxVisualizerProvider::CreateVisualizer()
```

AST · строки 20–23

```
22 Возвращает MakeShared<FAvaLevelViewportBoundingBoxVisualizer>()
```

<a id="sym-850725"></a>

## UE::AvaLevelViewport::Private::FAvaTaskTimer::FAvaTaskTimer

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBoundingBoxVisualizer.cpp, строка 29 · function

```
UE::AvaLevelViewport::Private::FAvaTaskTimer::FAvaTaskTimer()
```

AST · строки 29–32

```
31 Записывает в StartTime значение FPlatformTime::Seconds()
```

<a id="sym-850726"></a>

## UE::AvaLevelViewport::Private::FAvaTaskTimer::GetTaskLength

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBoundingBoxVisualizer.cpp, строка 34 · function

```
double UE::AvaLevelViewport::Private::FAvaTaskTimer::GetTaskLength() const
```

AST · строки 34–37

```
36 Возвращает FPlatformTime::Seconds() - StartTime
```

<a id="sym-850727"></a>

## UE::AvaLevelViewport::Private::DrawOrientedBox

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBoundingBoxVisualizer.cpp, строка 63 · function

```
void UE::AvaLevelViewport::Private::DrawOrientedBox(FPrimitiveDrawInterface & InPDI,const FOrientedBox & InOrientedBox,const FLinearColor & InColor)
```

AST · строки 63–108

```
65 Объявляет — const bool FlatAxes[3] = { FMath::IsNearlyZero(InOrientedBox.ExtentX), FMath::IsNearlyZero(InOrientedBox.ExtentY), FMath::IsNearlyZero(InOrientedBox.ExtentZ) };
71 Объявляет — const uint8 FlatAxisCount = (FlatAxes[AxisX] * 1) + (FlatAxes[AxisY] * 1) + (FlatAxes[AxisZ] * 1);
76 Если (FlatAxisCount > 1)
78   Завершает вызов без значения
81 Объявляет — using namespace UE::AvaViewport::Private;
83 Объявляет — FVector Vertices[8];
84 Вызывает InOrientedBox.CalcVertices(Vertices)
86 Объявляет — constexpr bool bScreenSpace = true;
87 Объявляет — constexpr uint8 DepthBias = 0;
89 Если (FlatAxisCount == 0)
91   Цикл — for (int32 Index = 0; Index < 12; ++Index)
93     Вызывает InPDI.DrawLine(Vertices[CubeLines[Index][0]], Vertices[CubeLines[Index][1]], InColor, SDPG_World, BoundingBoxLineThickness, DepthBias, bScreenSpace)
96 Иначе
99   Объявляет — const int32 VertListIndex = (FlatAxes[AxisX] * AxisX) + (FlatAxes[AxisY] * AxisY) + (FlatAxes[AxisZ] * AxisZ);
103   Цикл — for (int32 Index = 0; Index < 4; ++Index)
105     Вызывает InPDI.DrawLine(Vertices[PlaneLines[VertListIndex][Index][0]], Vertices[PlaneLines[VertListIndex][Index][1]], InColor, SDPG_World, BoundingBoxLineThickness, DepthBias, bScreenSpace)
```

<a id="sym-850728"></a>

## FAvaLevelViewportBoundingBoxVisualizer::FAvaLevelViewportBoundingBoxVisualizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBoundingBoxVisualizer.cpp, строка 111 · function

```
FAvaLevelViewportBoundingBoxVisualizer::FAvaLevelViewportBoundingBoxVisualizer()
```

AST · строки 111–114

```
112 Инициализирует — : OptimizationState(EAvaViewportBoundingBoxOptimizationState::RenderSelectionBounds)
113 Пустое тело функции.
```

<a id="sym-850729"></a>

## FAvaLevelViewportBoundingBoxVisualizer::ResetOptimizationState

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBoundingBoxVisualizer.cpp, строка 116 · function

```
void FAvaLevelViewportBoundingBoxVisualizer::ResetOptimizationState()
```

Передаёт управление SetOptimizationRenderSelectionBounds без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает SetOptimizationRenderSelectionBounds()
```

<a id="sym-850730"></a>

## FAvaLevelViewportBoundingBoxVisualizer::Draw

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBoundingBoxVisualizer.cpp, строка 121 · function

```
void FAvaLevelViewportBoundingBoxVisualizer::Draw(UAvaSelectionProviderSubsystem & InSelectionProvider,UAvaBoundsProviderSubsystem & InBoundsProvider,FPrimitiveDrawInterface & InPDI)
```

AST · строки 121–232

```
123 Если (OptimizationState < EAvaViewportBoundingBoxOptimizationState::RenderSelectedActors)
125   Завершает вызов без значения
128 Если (const UAvaViewportSettings* ViewportSettings = GetDefault<UAvaViewportSettings>())
130   Если (!ViewportSettings->bEnableBoundingBoxes)
132     Завершает вызов без значения
136 Объявляет — TConstArrayView<TWeakObjectPtr<AActor>> SelectedActors = InSelectionProvider.GetSelectedActors();
138 Если (SelectedActors.IsEmpty())
140   Завершает вызов без значения
143 Объявляет — using namespace UE::AvaLevelViewport::Private;
145 Объявляет — constexpr double MaxTime = 0.003;
146 Объявляет — constexpr double HalfMaxTime = MaxTime * 0.5;
149 Объявляет — const FAvaTaskTimer TaskTimer;
151 Перебор — for (const TWeakObjectPtr<AActor>& ActorWeak : SelectedActors)
153   Если (AActor* Actor = ActorWeak.Get())
155     Объявляет — FOrientedBox OrientedBox;
157     Если (InBoundsProvider.GetActorOrientedBounds(Actor, OrientedBox))
159       Вызывает DrawOrientedBox(InPDI, MoveTemp(OrientedBox), ActorBoundsColor)
164 Объявляет — const double TaskTime = TaskTimer.GetTaskLength();
166 Если (TaskTime >= MaxTime)
168   Вызывает SetOptimizationRenderNothing(TaskTime)
169   Завершает вызов без значения
172 Если (TaskTime >= HalfMaxTime)
174   Вызывает SetOptimizationRenderSelectedActors(TaskTime)
175   Завершает вызов без значения
179 Если (OptimizationState < EAvaViewportBoundingBoxOptimizationState::RenderSelectedActorsAndChildren)
181   Завершает вызов без значения
185 Объявляет — const FAvaTaskTimer TaskTimer;
187 Перебор — for (const TWeakObjectPtr<AActor>& ActorWeak : SelectedActors)
189   Если (AActor* Actor = ActorWeak.Get())
191     Если (!InSelectionProvider.GetAttachedActors(Actor, true).IsEmpty())
193       Объявляет — FOrientedBox OrientedBox;
195       Если (InBoundsProvider.GetActorAndChildrenOrientedBounds(Actor, OrientedBox))
197         Вызывает DrawOrientedBox(InPDI, MoveTemp(OrientedBox), ActorAndChildrenBoundsColor)
203 Объявляет — const double TaskTime = TaskTimer.GetTaskLength();
205 Если (TaskTime >= MaxTime)
207   Вызывает SetOptimizationRenderSelectedActors(TaskTime)
211 Если (SelectedActors.Num() < 2 || OptimizationState < EAvaViewportBoundingBoxOptimizationState::RenderSelectionBounds)
213   Завершает вызов без значения
217 Объявляет — const FAvaTaskTimer TaskTimer;
218 Объявляет — FOrientedBox SelectionBounds;
220 Если (InBoundsProvider.GetSelectionOrientedBounds(true, SelectionBounds))
222   Вызывает DrawOrientedBox(InPDI, MoveTemp(SelectionBounds), SelectionBoundsColor)
225 Объявляет — const double TaskTime = TaskTimer.GetTaskLength();
227 Если (TaskTime >= MaxTime)
229   Вызывает SetOptimizationRenderSelectedActorsAndChildren(TaskTime)
```

<a id="sym-850731"></a>

## FAvaLevelViewportBoundingBoxVisualizer::SetOptimizationRenderNothing

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBoundingBoxVisualizer.cpp, строка 234 · function

```
void FAvaLevelViewportBoundingBoxVisualizer::SetOptimizationRenderNothing(double InTaskTimeTaken)
```

AST · строки 234–246

```
236 Если (OptimizationState != EAvaViewportBoundingBoxOptimizationState::RenderSelectedActors)
238   Записывает в OptimizationState значение EAvaViewportBoundingBoxOptimizationState::RenderNothing
240   Объявляет — const int32 TaskTimeInMicroseconds = FMath::RoundToInt(InTaskTimeTaken * 1000000.0);
242   Вызывает UE_LOGF(AvaViewportLog, Warning, "Bounding boxes are taking a critical amount of time to calculate (%iÎ¼s) - automatically hidden all bounding boxes.", TaskTimeInMicroseconds)
```

<a id="sym-850732"></a>

## FAvaLevelViewportBoundingBoxVisualizer::SetOptimizationRenderSelectedActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBoundingBoxVisualizer.cpp, строка 248 · function

```
void FAvaLevelViewportBoundingBoxVisualizer::SetOptimizationRenderSelectedActors(double InTaskTimeTaken)
```

AST · строки 248–260

```
250 Если (OptimizationState != EAvaViewportBoundingBoxOptimizationState::RenderSelectedActors)
252   Записывает в OptimizationState значение EAvaViewportBoundingBoxOptimizationState::RenderSelectedActors
254   Объявляет — const int32 TaskTimeInMicroseconds = FMath::RoundToInt(InTaskTimeTaken * 1000000.0);
256   Вызывает UE_LOGF(AvaViewportLog, Warning, "Bounding boxes are taking a large amount of time to calculate (%iÎ¼s) - automatically hidden child actor and selection bounding boxes.", TaskTimeInMicroseconds)
```

<a id="sym-850733"></a>

## FAvaLevelViewportBoundingBoxVisualizer::SetOptimizationRenderSelectedActorsAndChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBoundingBoxVisualizer.cpp, строка 262 · function

```
void FAvaLevelViewportBoundingBoxVisualizer::SetOptimizationRenderSelectedActorsAndChildren(double InTaskTimeTaken)
```

AST · строки 262–274

```
264 Если (OptimizationState != EAvaViewportBoundingBoxOptimizationState::RenderSelectedActorsAndChildren)
266   Записывает в OptimizationState значение EAvaViewportBoundingBoxOptimizationState::RenderSelectedActorsAndChildren
268   Объявляет — const int32 TaskTimeInMicroseconds = FMath::RoundToInt(InTaskTimeTaken * 1000000.0);
270   Вызывает UE_LOGF(AvaViewportLog, Warning, "Bounding boxes are taking a significant amount of time to calculate (%iÎ¼s) - automatically hidden selection bounding boxes.", TaskTimeInMicroseconds)
```

<a id="sym-850734"></a>

## FAvaLevelViewportBoundingBoxVisualizer::SetOptimizationRenderSelectionBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBoundingBoxVisualizer.cpp, строка 276 · function

```
void FAvaLevelViewportBoundingBoxVisualizer::SetOptimizationRenderSelectionBounds()
```

AST · строки 276–285

```
278 Если (OptimizationState != EAvaViewportBoundingBoxOptimizationState::RenderSelectionBounds)
280   Записывает в OptimizationState значение EAvaViewportBoundingBoxOptimizationState::RenderSelectionBounds
282   Вызывает UE_LOGF(AvaViewportLog, Log, "All bounding boxes visible.")
```

<a id="sym-850735"></a>

## FAvaLevelViewportBoundingBoxVisualizer::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBoundingBoxVisualizer.h, строка 13 · prototype

```
FAvaLevelViewportBoundingBoxVisualizer::UE_AVA_INHERITS(FAvaLevelViewportBoundingBoxVisualizer,IAvaViewportBoundingBoxVisualizer)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-850736"></a>

## FAvaLevelViewportBoundingBoxVisualizer::~FAvaLevelViewportBoundingBoxVisualizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBoundingBoxVisualizer.h, строка 16 · prototype

```
FAvaLevelViewportBoundingBoxVisualizer::~FAvaLevelViewportBoundingBoxVisualizer()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-850737"></a>

## FAvaLevelViewportBoundingBoxVisualizer::Draw

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBoundingBoxVisualizer.h, строка 19 · prototype

```
void FAvaLevelViewportBoundingBoxVisualizer::Draw(UAvaSelectionProviderSubsystem & InSelectionProvider,UAvaBoundsProviderSubsystem & InBoundsProvider,FPrimitiveDrawInterface & InPDI)
```

[Разбор связанной реализации](symbols-0851.md#sym-850730)

Комментарий исходника

```
~ Begin IAvaViewportBoundingBoxVisualizer
```

<a id="sym-850738"></a>

## FAvaLevelViewportBoundingBoxVisualizer::GetOptimizationState

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBoundingBoxVisualizer.h, строка 20 · function

```
EAvaViewportBoundingBoxOptimizationState FAvaLevelViewportBoundingBoxVisualizer::GetOptimizationState() const
```

AST · строки 20–20

```
20 Возвращает OptimizationState
```

<a id="sym-850739"></a>

## FAvaLevelViewportBoundingBoxVisualizer::ResetOptimizationState

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBoundingBoxVisualizer.h, строка 21 · prototype

```
void FAvaLevelViewportBoundingBoxVisualizer::ResetOptimizationState()
```

[Разбор связанной реализации](symbols-0851.md#sym-850729)

<a id="sym-850740"></a>

## FAvaLevelViewportBoundingBoxVisualizer::SetOptimizationRenderNothing

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBoundingBoxVisualizer.h, строка 27 · prototype

```
void FAvaLevelViewportBoundingBoxVisualizer::SetOptimizationRenderNothing(double InTaskTimeTaken)
```

[Разбор связанной реализации](symbols-0851.md#sym-850731)

<a id="sym-850741"></a>

## FAvaLevelViewportBoundingBoxVisualizer::SetOptimizationRenderSelectedActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBoundingBoxVisualizer.h, строка 28 · prototype

```
void FAvaLevelViewportBoundingBoxVisualizer::SetOptimizationRenderSelectedActors(double InTaskTimeTaken)
```

[Разбор связанной реализации](symbols-0851.md#sym-850732)

<a id="sym-850742"></a>

## FAvaLevelViewportBoundingBoxVisualizer::SetOptimizationRenderSelectedActorsAndChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBoundingBoxVisualizer.h, строка 29 · prototype

```
void FAvaLevelViewportBoundingBoxVisualizer::SetOptimizationRenderSelectedActorsAndChildren(double InTaskTimeTaken)
```

[Разбор связанной реализации](symbols-0851.md#sym-850733)

<a id="sym-850743"></a>

## FAvaLevelViewportBoundingBoxVisualizer::SetOptimizationRenderSelectionBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportBoundingBoxVisualizer.h, строка 30 · prototype

```
void FAvaLevelViewportBoundingBoxVisualizer::SetOptimizationRenderSelectionBounds()
```

[Разбор связанной реализации](symbols-0851.md#sym-850734)

<a id="sym-850744"></a>

## FAvaViewportChannelVisualizer::FAvaViewportChannelVisualizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportChannelVisualizer.cpp, строка 24 · function

```
FAvaViewportChannelVisualizer::FAvaViewportChannelVisualizer(TSharedRef<IAvaViewportClient> InAvaViewportClient,EAvaViewportPostProcessType InChannel)
```

AST · строки 24–39

```
25 Инициализирует — : FAvaViewportPostProcessVisualizer(InAvaViewportClient)
27 Записывает в bRequiresTonemapperSetting значение (InChannel == EAvaViewportPostProcessType::AlphaChannel)
29 Объявляет — using namespace UE::AvaViewport::Private;
31 Если (const TSoftObjectPtr<UMaterial>* BaseMaterialPtr = ChannelAssets.Find(InChannel))
33   Если (UMaterial* BaseMaterial = BaseMaterialPtr->LoadSynchronous())
35     Записывает в PostProcessBaseMaterial значение BaseMaterial
36     Записывает в PostProcessMaterial значение UMaterialInstanceDynamic::Create(BaseMaterial, GetTransientPackage())
```

<a id="sym-850745"></a>

## FAvaViewportChannelVisualizer::GetReferencerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportChannelVisualizer.cpp, строка 41 · function

```
FString FAvaViewportChannelVisualizer::GetReferencerName() const
```

AST · строки 41–44

```
43 Возвращает UE::AvaViewport::Private::ChannelReferencerName
```

<a id="sym-850746"></a>

## FAvaViewportChannelVisualizer::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportChannelVisualizer.h, строка 13 · prototype

```
FAvaViewportChannelVisualizer::UE_AVA_INHERITS_WITH_SUPER(FAvaViewportChannelVisualizer,FAvaViewportPostProcessVisualizer)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-850747"></a>

## FAvaViewportChannelVisualizer::~FAvaViewportChannelVisualizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportChannelVisualizer.h, строка 16 · prototype

```
FAvaViewportChannelVisualizer::~FAvaViewportChannelVisualizer()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-850748"></a>

## FAvaViewportChannelVisualizer::GetReferencerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportChannelVisualizer.h, строка 19 · prototype

```
FString FAvaViewportChannelVisualizer::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850745)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-850749"></a>

## FAvaViewportCheckerboardVisualizer::FAvaViewportCheckerboardVisualizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportCheckerboardVisualizer.cpp, строка 20 · function

```
FAvaViewportCheckerboardVisualizer::FAvaViewportCheckerboardVisualizer(TSharedRef<IAvaViewportClient> InAvaViewportClient)
```

AST · строки 20–38

```
21 Инициализирует — : FAvaViewportPostProcessVisualizer(InAvaViewportClient)
23 Записывает в bRequiresTonemapperSetting значение true
25 Если (!UpdateFromViewportSettings())
27   Записывает в CheckerboardColor0 значение FVector(0.048172)
28   Записывает в CheckerboardColor1 значение FVector(0.177888)
29   Записывает в CheckerboardSize значение FVector(8.0)
32 Если (UAvaViewportSettings* ViewportSettings = GetMutableDefault<UAvaViewportSettings>())
34   Вызывает ViewportSettings->OnSettingChanged().AddRaw(this, &FAvaViewportCheckerboardVisualizer::OnSettingChanged)
37 Вызывает InitPostProcessMaterial()
```

<a id="sym-850750"></a>

## FAvaViewportCheckerboardVisualizer::~FAvaViewportCheckerboardVisualizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportCheckerboardVisualizer.cpp, строка 40 · function

```
FAvaViewportCheckerboardVisualizer::~FAvaViewportCheckerboardVisualizer()
```

AST · строки 40–46

```
42 Если (UAvaViewportSettings* ViewportSettings = GetMutableDefault<UAvaViewportSettings>())
44   Вызывает ViewportSettings->OnSettingChanged().RemoveAll(this)
```

<a id="sym-850751"></a>

## FAvaViewportCheckerboardVisualizer::UpdatePostProcessMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportCheckerboardVisualizer.cpp, строка 48 · function

```
void FAvaViewportCheckerboardVisualizer::UpdatePostProcessMaterial()
```

AST · строки 48–63

```
50 Вызывает FAvaViewportPostProcessVisualizer::UpdatePostProcessMaterial()
52 Если (PostProcessMaterial)
54   Объявляет — using namespace UE::AvaViewport::Private;
55   Вызывает PostProcessMaterial->SetVectorParameterValue(CheckerboardColor0Name, CheckerboardColor0)
56   Вызывает PostProcessMaterial->SetVectorParameterValue(CheckerboardColor1Name, CheckerboardColor1)
57   Вызывает PostProcessMaterial->SetVectorParameterValue(CheckerboardSizeName, CheckerboardSize)
59 Иначе
61   Вызывает UE_LOGF(AvaViewportLog, Warning, "FAvaViewportCheckerboardVisualizer::UpdatePostProcessMaterial: Missing post process material.")
```

<a id="sym-850752"></a>

## FAvaViewportCheckerboardVisualizer::GetReferencerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportCheckerboardVisualizer.cpp, строка 65 · function

```
FString FAvaViewportCheckerboardVisualizer::GetReferencerName() const
```

AST · строки 65–68

```
67 Возвращает UE::AvaViewport::Private::CheckerboardReferencerName
```

<a id="sym-850753"></a>

## FAvaViewportCheckerboardVisualizer::OnSettingChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportCheckerboardVisualizer.cpp, строка 70 · function

```
void FAvaViewportCheckerboardVisualizer::OnSettingChanged(UObject * InSettings,FPropertyChangedEvent & InPropertyChangeEvent)
```

AST · строки 70–94

```
72 Объявляет — static const FName ViewportCheckerboardMaterialName = GET_MEMBER_NAME_CHECKED(UAvaViewportSettings, ViewportCheckerboardMaterial);
73 Объявляет — static const FName ViewportCheckerboardColor0Name = GET_MEMBER_NAME_CHECKED(UAvaViewportSettings, ViewportCheckerboardColor0);
74 Объявляет — static const FName ViewportCheckerboardColor1Name = GET_MEMBER_NAME_CHECKED(UAvaViewportSettings, ViewportCheckerboardColor1);
75 Объявляет — static const FName ViewportCheckerboardSizeName = GET_MEMBER_NAME_CHECKED(UAvaViewportSettings, ViewportCheckerboardSize);
77 Объявляет — bool bShouldUpdatePostProcessMaterial = false;
79 Если (InPropertyChangeEvent.GetPropertyName() == ViewportCheckerboardColor0Name || InPropertyChangeEvent.GetPropertyName() == ViewportCheckerboardColor1Name || InPropertyChangeEvent.GetPropertyName() == ViewportCheckerboardSizeName)
83   Записывает в bShouldUpdatePostProcessMaterial значение UpdateFromViewportSettings()
85 Иначе
85   Если (InPropertyChangeEvent.GetPropertyName() == ViewportCheckerboardMaterialName)
87     Записывает в bShouldUpdatePostProcessMaterial значение InitPostProcessMaterial()
90 Если (bShouldUpdatePostProcessMaterial)
92   Вызывает UpdatePostProcessMaterial()
```

<a id="sym-850754"></a>

## FAvaViewportCheckerboardVisualizer::InitPostProcessMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportCheckerboardVisualizer.cpp, строка 96 · function

```
bool FAvaViewportCheckerboardVisualizer::InitPostProcessMaterial()
```

AST · строки 96–110

```
98 Если (const UAvaViewportSettings* ViewportSettings = GetDefault<UAvaViewportSettings>())
100   Если (UMaterial* CheckerboardMaterial = ViewportSettings->ViewportCheckerboardMaterial.LoadSynchronous())
102     Записывает в PostProcessBaseMaterial значение CheckerboardMaterial
103     Записывает в PostProcessMaterial значение UMaterialInstanceDynamic::Create(CheckerboardMaterial, GetTransientPackage())
104     Возвращает true
108 Вызывает UE_LOGF(AvaViewportLog, Warning, "FAvaViewportCheckerboardVisualizer::InitPostProcessMaterial: Failed to init post process material.")
109 Возвращает false
```

<a id="sym-850755"></a>

## FAvaViewportCheckerboardVisualizer::UpdateFromViewportSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportCheckerboardVisualizer.cpp, строка 112 · function

```
bool FAvaViewportCheckerboardVisualizer::UpdateFromViewportSettings()
```

AST · строки 112–124

```
114 Если (const UAvaViewportSettings* ViewportSettings = GetDefault<UAvaViewportSettings>())
116   Записывает в CheckerboardColor0 значение FVector(ViewportSettings->ViewportCheckerboardColor0)
117   Записывает в CheckerboardColor1 значение FVector(ViewportSettings->ViewportCheckerboardColor1)
118   Записывает в CheckerboardSize значение FVector(ViewportSettings->ViewportCheckerboardSize)
119   Возвращает true
122 Вызывает UE_LOGF(AvaViewportLog, Warning, "FAvaViewportCheckerboardVisualizer::UpdateFromViewportSettings: Failed to update from viewport settings.")
123 Возвращает false
```

<a id="sym-850756"></a>

## FAvaViewportCheckerboardVisualizer::UE_AVA_INHERITS_WITH_SUPER

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportCheckerboardVisualizer.h, строка 13 · prototype

```
FAvaViewportCheckerboardVisualizer::UE_AVA_INHERITS_WITH_SUPER(FAvaViewportCheckerboardVisualizer,FAvaViewportPostProcessVisualizer)
```

[Одноимённые определения макроса](macros.md#macro-1899)

<a id="sym-850757"></a>

## FAvaViewportCheckerboardVisualizer::UpdatePostProcessMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportCheckerboardVisualizer.h, строка 19 · prototype

```
void FAvaViewportCheckerboardVisualizer::UpdatePostProcessMaterial()
```

[Разбор связанной реализации](symbols-0851.md#sym-850751)

Комментарий исходника

```
~ Begin FAvaViewportPostProcessVisualizer
```

<a id="sym-850758"></a>

## FAvaViewportCheckerboardVisualizer::GetReferencerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportCheckerboardVisualizer.h, строка 23 · prototype

```
FString FAvaViewportCheckerboardVisualizer::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850752)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-850759"></a>

## FAvaViewportCheckerboardVisualizer::OnSettingChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportCheckerboardVisualizer.h, строка 26 · prototype

```
void FAvaViewportCheckerboardVisualizer::OnSettingChanged(UObject * InSettings,struct FPropertyChangedEvent & InPropertyChangeEvent)
```

[Разбор связанной реализации](symbols-0851.md#sym-850753)

<a id="sym-850760"></a>

## FAvaViewportCheckerboardVisualizer::InitPostProcessMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportCheckerboardVisualizer.h, строка 28 · prototype

```
bool FAvaViewportCheckerboardVisualizer::InitPostProcessMaterial()
```

[Разбор связанной реализации](symbols-0851.md#sym-850754)

<a id="sym-850761"></a>

## FAvaViewportCheckerboardVisualizer::UpdateFromViewportSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportCheckerboardVisualizer.h, строка 29 · prototype

```
bool FAvaViewportCheckerboardVisualizer::UpdateFromViewportSettings()
```

[Разбор связанной реализации](symbols-0851.md#sym-850755)

<a id="sym-850762"></a>

## FAvaViewportPostProcessVisualizer::FAvaViewportPostProcessVisualizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.cpp, строка 24 · function

```
FAvaViewportPostProcessVisualizer::FAvaViewportPostProcessVisualizer(TSharedRef<IAvaViewportClient> InAvaViewportClient)
```

AST · строки 24–34

```
26 Записывает в AvaViewportClientWeak значение InAvaViewportClient
27 Записывает в PostProcessOpacity значение 1.f
28 Записывает в bRequiresTonemapperSetting значение false
30 Если (GEditor)
32   Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-850763"></a>

## FAvaViewportPostProcessVisualizer::~FAvaViewportPostProcessVisualizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.cpp, строка 36 · function

```
FAvaViewportPostProcessVisualizer::~FAvaViewportPostProcessVisualizer()
```

AST · строки 36–42

```
38 Если (GEditor)
40   Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-850764"></a>

## FAvaViewportPostProcessVisualizer::GetAvaViewportClient

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.cpp, строка 44 · function

```
TSharedPtr<IAvaViewportClient> FAvaViewportPostProcessVisualizer::GetAvaViewportClient() const
```

Возвращает результат AvaViewportClientWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает AvaViewportClientWeak.Pin()
```

<a id="sym-850765"></a>

## FAvaViewportPostProcessVisualizer::SetPostProcessOpacity

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.cpp, строка 49 · function

```
void FAvaViewportPostProcessVisualizer::SetPostProcessOpacity(float InOpacity)
```

AST · строки 49–60

```
51 Если (FMath::IsNearlyEqual(PostProcessOpacity, InOpacity))
53   Завершает вызов без значения
56 Вызывает SetPostProcessOpacityInternal(InOpacity)
58 Вызывает UpdatePostProcessInfo()
59 Вызывает UpdatePostProcessMaterial()
```

<a id="sym-850766"></a>

## FAvaViewportPostProcessVisualizer::CanActivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.cpp, строка 62 · function

```
bool FAvaViewportPostProcessVisualizer::CanActivate(bool bInSilent) const
```

AST · строки 62–115

```
64 Если (!bRequiresTonemapperSetting || bInSilent)
66   Возвращает true
69 Объявляет — URendererSettings* RendererSettings = GetMutableDefault<URendererSettings>();
70 Вызывает check(RendererSettings)
72 Если (RendererSettings->bEnableAlphaChannelInPostProcessing)
74   Возвращает true
77 Объявляет — const EAppReturnType::Type Response = FMessageDialog::Open( EAppMsgType::YesNoCancel, LOCTEXT("AlphaChannelInPostProcessingRequiredMessage", "This Post Process effect will not work without enabling Alpha Output via Project Settings > Engine > Rendering > Default Settings > 'Alpha Ouput'. Warning: update can add renderer performance costs.\n\nEnable this setting in DefaultEngine.ini now?"), LOCTEXT("AlphaChannelInPostProcessingRequiredTitle", "Project Setting Required") );
83 Выбор ветви — switch (Response)
85   Ветка EAppReturnType::Yes
87     Записывает в RendererSettings->bEnableAlphaChannelInPostProcessing значение true
89     Если (IConsoleVariable* PropagateAlphaCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.PostProcessing.PropagateAlpha")))
91       Вызывает PropagateAlphaCVar->Set(true)
94     Объявляет — FProperty* Property = RendererSettings->GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(URendererSettings, bEnableAlphaChannelInPostProcessing));
96     Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property, EPropertyChangeType::ValueSet, {RendererSettings});
97     Вызывает RendererSettings->PostEditChangeProperty(PropertyChangedEvent)
99     Вызывает RendererSettings->UpdateSinglePropertyInConfigFile(Property, RendererSettings->GetDefaultConfigFilename())
101     Вызывает FModuleManager::GetModuleChecked<ISettingsEditorModule>("SettingsEditor").OnApplicationRestartRequired()
102     Выходит из ближайшего цикла или switch — break;
105   Ветка EAppReturnType::No
107     Выходит из ближайшего цикла или switch — break;
109   Ветка default
111     Возвращает false
114 Возвращает true
```

<a id="sym-850767"></a>

## FAvaViewportPostProcessVisualizer::OnActivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.cpp, строка 117 · function

```
void FAvaViewportPostProcessVisualizer::OnActivate()
```

Передаёт управление LoadPostProcessInfo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает LoadPostProcessInfo()
```

<a id="sym-850768"></a>

## FAvaViewportPostProcessVisualizer::OnDeactivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.cpp, строка 122 · function

```
void FAvaViewportPostProcessVisualizer::OnDeactivate()
```

AST · строки 122–124

```
123 Пустое тело функции.
```

<a id="sym-850769"></a>

## FAvaViewportPostProcessVisualizer::UpdateForViewport

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.cpp, строка 126 · function

```
void FAvaViewportPostProcessVisualizer::UpdateForViewport(const FAvaVisibleArea & InVisibleArea,const FVector2f & InVisibleAreaOffset,const FVector2f & InWidgetSize,const FVector2f & InCameraOffset)
```

AST · строки 126–129

```
128 Пустое тело функции.
```

<a id="sym-850770"></a>

## FAvaViewportPostProcessVisualizer::ApplyToSceneView

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.cpp, строка 131 · function

```
void FAvaViewportPostProcessVisualizer::ApplyToSceneView(FSceneView * InSceneView) const
```

AST · строки 131–146

```
133 Если (!InSceneView || FMath::IsNearlyZero(PostProcessOpacity) || !PostProcessMaterial)
135   Завершает вызов без значения
138 Объявляет — FPostProcessSettings PostProcessSettings;
140 Если (!SetupPostProcessSettings(PostProcessSettings))
142   Завершает вызов без значения
145 Вызывает InSceneView->OverridePostProcessSettings(PostProcessSettings, 1.f)
```

<a id="sym-850771"></a>

## FAvaViewportPostProcessVisualizer::AddReferencedObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.cpp, строка 148 · function

```
void FAvaViewportPostProcessVisualizer::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 148–159

```
150 Если (PostProcessBaseMaterial)
152   Вызывает InCollector.AddReferencedObject(PostProcessBaseMaterial)
155 Если (PostProcessMaterial)
157   Вызывает InCollector.AddReferencedObject(PostProcessMaterial)
```

<a id="sym-850772"></a>

## FAvaViewportPostProcessVisualizer::PostUndo

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.cpp, строка 161 · function

```
void FAvaViewportPostProcessVisualizer::PostUndo(bool bSuccess)
```

AST · строки 161–166

```
163 Вызывает FEditorUndoClient::PostUndo(bSuccess)
165 Вызывает LoadPostProcessInfo()
```

<a id="sym-850773"></a>

## FAvaViewportPostProcessVisualizer::PostRedo

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.cpp, строка 168 · function

```
void FAvaViewportPostProcessVisualizer::PostRedo(bool bSuccess)
```

AST · строки 168–173

```
170 Вызывает FEditorUndoClient::PostRedo(bSuccess)
172 Вызывает LoadPostProcessInfo()
```

<a id="sym-850774"></a>

## FAvaViewportPostProcessVisualizer::GetPostProcessInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.cpp, строка 175 · function

```
FAvaViewportPostProcessInfo * FAvaViewportPostProcessVisualizer::GetPostProcessInfo() const
```

AST · строки 175–200

```
177 Объявляет — TSharedPtr<IAvaViewportClient> AvaViewportClient = AvaViewportClientWeak.Pin();
179 Если (!AvaViewportClient.IsValid())
181   Вызывает UE_LOGF(AvaViewportLog, Warning, "FAvaViewportPostProcessVisualizer::GetPostProcessInfo: Invalid viewport.")
182   Возвращает nullptr
185 Объявляет — UAvaViewportDataSubsystem* DataSubsystem = UAvaViewportDataSubsystem::Get(AvaViewportClient->GetViewportWorld());
187 Если (!DataSubsystem)
189   Вызывает UE_LOGF(AvaViewportLog, Warning, "FAvaViewportPostProcessVisualizer::GetPostProcessInfo: Missing data subsystem.")
190   Возвращает nullptr
193 Если (FAvaViewportData* Data = DataSubsystem->GetData())
195   Возвращает &Data->PostProcessInfo
198 Вызывает UE_LOGF(AvaViewportLog, Warning, "FAvaViewportPostProcessVisualizer::GetPostProcessInfo: Missing viewport data.")
199 Возвращает nullptr
```

<a id="sym-850775"></a>

## FAvaViewportPostProcessVisualizer::LoadPostProcessInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.cpp, строка 202 · function

```
void FAvaViewportPostProcessVisualizer::LoadPostProcessInfo()
```

AST · строки 202–209

```
204 Если (FAvaViewportPostProcessInfo* PostProcessInfo = GetPostProcessInfo())
206   Вызывает LoadPostProcessInfo(*PostProcessInfo)
207   Вызывает UpdatePostProcessMaterial()
```

<a id="sym-850776"></a>

## FAvaViewportPostProcessVisualizer::UpdatePostProcessInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.cpp, строка 211 · function

```
void FAvaViewportPostProcessVisualizer::UpdatePostProcessInfo()
```

AST · строки 211–236

```
213 Объявляет — TSharedPtr<IAvaViewportClient> AvaViewportClient = AvaViewportClientWeak.Pin();
215 Если (!AvaViewportClient.IsValid())
217   Вызывает UE_LOGF(AvaViewportLog, Warning, "FAvaViewportPostProcessVisualizer::UpdatePostProcessInfoL Invalid viewport.")
218   Завершает вызов без значения
221 Объявляет — UAvaViewportDataSubsystem* DataSubsystem = UAvaViewportDataSubsystem::Get(AvaViewportClient->GetViewportWorld());
223 Если (!DataSubsystem)
225   Вызывает UE_LOGF(AvaViewportLog, Warning, "FAvaViewportPostProcessVisualizer::UpdatePostProcessInfo: Missing data subsystem.")
226   Завершает вызов без значения
229 Если (FAvaViewportData* Data = DataSubsystem->GetData())
231   Вызывает DataSubsystem->ModifyDataSource()
232   Возвращает UpdatePostProcessInfo(Data->PostProcessInfo)
235 Вызывает UE_LOGF(AvaViewportLog, Warning, "FAvaViewportPostProcessVisualizer::UpdatePostProcessInfo: Missing viewport data.")
```

<a id="sym-850777"></a>

## FAvaViewportPostProcessVisualizer::UpdatePostProcessMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.cpp, строка 238 · function

```
void FAvaViewportPostProcessVisualizer::UpdatePostProcessMaterial()
```

AST · строки 238–249

```
240 Если (!PostProcessMaterial)
242   Вызывает UE_LOGF(AvaViewportLog, Warning, "FAvaViewportPostProcessVisualizer::UpdatePostProcessMaterial: Missing post process material.")
243   Завершает вызов без значения
246 Объявляет — using namespace UE::AvaViewport::Private;
248 Вызывает PostProcessMaterial->SetScalarParameterValue(OpacityName, PostProcessOpacity)
```

<a id="sym-850778"></a>

## FAvaViewportPostProcessVisualizer::SetPostProcessOpacityInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.cpp, строка 251 · function

```
void FAvaViewportPostProcessVisualizer::SetPostProcessOpacityInternal(float InOpacity)
```

Выполняет присваивание PostProcessOpacity из InOpacity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 251–254

```
253 Записывает в PostProcessOpacity значение InOpacity
```

<a id="sym-850779"></a>

## FAvaViewportPostProcessVisualizer::LoadPostProcessInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.cpp, строка 256 · function

```
void FAvaViewportPostProcessVisualizer::LoadPostProcessInfo(const FAvaViewportPostProcessInfo & InPostProcessInfo)
```

Передаёт управление SetPostProcessOpacityInternal с аргументами InPostProcessInfo.Opacity. Сам вызов записан как отдельная инструкция.

AST · строки 256–259

```
258 Вызывает SetPostProcessOpacityInternal(InPostProcessInfo.Opacity)
```

<a id="sym-850780"></a>

## FAvaViewportPostProcessVisualizer::UpdatePostProcessInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.cpp, строка 261 · function

```
void FAvaViewportPostProcessVisualizer::UpdatePostProcessInfo(FAvaViewportPostProcessInfo & InPostProcessInfo) const
```

Выполняет присваивание InPostProcessInfo.Opacity из PostProcessOpacity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 261–264

```
263 Записывает в InPostProcessInfo.Opacity значение PostProcessOpacity
```

<a id="sym-850781"></a>

## FAvaViewportPostProcessVisualizer::SetupPostProcessSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.cpp, строка 266 · function

```
bool FAvaViewportPostProcessVisualizer::SetupPostProcessSettings(FPostProcessSettings & InPostProcessSettings) const
```

AST · строки 266–271

```
268 Вызывает InPostProcessSettings.AddBlendable(PostProcessMaterial, 1.f)
270 Возвращает true
```

<a id="sym-850782"></a>

## FAvaViewportPostProcessVisualizer::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.h, строка 23 · prototype

```
FAvaViewportPostProcessVisualizer::UE_AVA_INHERITS(FAvaViewportPostProcessVisualizer,IAvaViewportPostProcessVisualizer)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-850783"></a>

## FAvaViewportPostProcessVisualizer::GetAvaViewportClient

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.h, строка 29 · prototype

```
TSharedPtr<IAvaViewportClient> FAvaViewportPostProcessVisualizer::GetAvaViewportClient() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850764)

<a id="sym-850784"></a>

## FAvaViewportPostProcessVisualizer::GetPostProcessOpacity

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.h, строка 31 · function

```
float FAvaViewportPostProcessVisualizer::GetPostProcessOpacity() const
```

AST · строки 31–31

```
31 Возвращает PostProcessOpacity
```

<a id="sym-850785"></a>

## FAvaViewportPostProcessVisualizer::SetPostProcessOpacity

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.h, строка 32 · prototype

```
void FAvaViewportPostProcessVisualizer::SetPostProcessOpacity(float InOpacity)
```

[Разбор связанной реализации](symbols-0851.md#sym-850765)

<a id="sym-850786"></a>

## FAvaViewportPostProcessVisualizer::GetPostProcessInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.h, строка 34 · prototype

```
FAvaViewportPostProcessInfo * FAvaViewportPostProcessVisualizer::GetPostProcessInfo() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850774)

<a id="sym-850787"></a>

## FAvaViewportPostProcessVisualizer::LoadPostProcessInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.h, строка 36 · prototype

```
void FAvaViewportPostProcessVisualizer::LoadPostProcessInfo()
```

[Разбор связанной реализации](symbols-0851.md#sym-850775)

<a id="sym-850788"></a>

## FAvaViewportPostProcessVisualizer::CanActivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.h, строка 39 · prototype

```
bool FAvaViewportPostProcessVisualizer::CanActivate(bool bInSilent) const
```

[Разбор связанной реализации](symbols-0851.md#sym-850766)

Комментарий исходника

```
~ Begin IAvaViewportPostProcessVisualizer
```

<a id="sym-850789"></a>

## FAvaViewportPostProcessVisualizer::OnActivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.h, строка 42 · prototype

```
void FAvaViewportPostProcessVisualizer::OnActivate()
```

[Разбор связанной реализации](symbols-0851.md#sym-850767)

<a id="sym-850790"></a>

## FAvaViewportPostProcessVisualizer::OnDeactivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.h, строка 43 · prototype

```
void FAvaViewportPostProcessVisualizer::OnDeactivate()
```

[Разбор связанной реализации](symbols-0851.md#sym-850768)

<a id="sym-850791"></a>

## FAvaViewportPostProcessVisualizer::UpdateForViewport

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.h, строка 45 · prototype

```
void FAvaViewportPostProcessVisualizer::UpdateForViewport(const FAvaVisibleArea & InVisibleArea,const FVector2f & InVisibleAreaOffset,const FVector2f & InWidgetSize,const FVector2f & InCameraOffset)
```

[Разбор связанной реализации](symbols-0851.md#sym-850769)

<a id="sym-850792"></a>

## FAvaViewportPostProcessVisualizer::ApplyToSceneView

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.h, строка 48 · prototype

```
void FAvaViewportPostProcessVisualizer::ApplyToSceneView(FSceneView * InSceneView) const
```

[Разбор связанной реализации](symbols-0851.md#sym-850770)

<a id="sym-850793"></a>

## FAvaViewportPostProcessVisualizer::AddReferencedObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.h, строка 52 · prototype

```
void FAvaViewportPostProcessVisualizer::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0851.md#sym-850771)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-850794"></a>

## FAvaViewportPostProcessVisualizer::PostUndo

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.h, строка 56 · prototype

```
void FAvaViewportPostProcessVisualizer::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0851.md#sym-850772)

Комментарий исходника

```
FEditorUndoClient Interface
```

<a id="sym-850795"></a>

## FAvaViewportPostProcessVisualizer::PostRedo

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.h, строка 57 · prototype

```
void FAvaViewportPostProcessVisualizer::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0851.md#sym-850773)

<a id="sym-850796"></a>

## FAvaViewportPostProcessVisualizer::SetPostProcessOpacityInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.h, строка 70 · prototype

```
void FAvaViewportPostProcessVisualizer::SetPostProcessOpacityInternal(float InOpacity)
```

[Разбор связанной реализации](symbols-0851.md#sym-850778)

<a id="sym-850797"></a>

## FAvaViewportPostProcessVisualizer::UpdatePostProcessInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.h, строка 72 · prototype

```
void FAvaViewportPostProcessVisualizer::UpdatePostProcessInfo()
```

[Разбор связанной реализации](symbols-0851.md#sym-850776)

<a id="sym-850798"></a>

## FAvaViewportPostProcessVisualizer::LoadPostProcessInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.h, строка 74 · prototype

```
void FAvaViewportPostProcessVisualizer::LoadPostProcessInfo(const FAvaViewportPostProcessInfo & InPostProcessInfo)
```

[Разбор связанной реализации](symbols-0851.md#sym-850779)

<a id="sym-850799"></a>

## FAvaViewportPostProcessVisualizer::UpdatePostProcessInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.h, строка 75 · prototype

```
void FAvaViewportPostProcessVisualizer::UpdatePostProcessInfo(FAvaViewportPostProcessInfo & InPostProcessInfo) const
```

[Разбор связанной реализации](symbols-0851.md#sym-850780)

<a id="sym-850800"></a>

## FAvaViewportPostProcessVisualizer::UpdatePostProcessMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.h, строка 77 · prototype

```
void FAvaViewportPostProcessVisualizer::UpdatePostProcessMaterial()
```

[Разбор связанной реализации](symbols-0851.md#sym-850777)

<a id="sym-850801"></a>

## FAvaViewportPostProcessVisualizer::SetupPostProcessSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Visualizers/AvaViewportPostProcessVisualizer.h, строка 79 · prototype

```
bool FAvaViewportPostProcessVisualizer::SetupPostProcessSettings(FPostProcessSettings & InPostProcessSettings) const
```

[Разбор связанной реализации](symbols-0851.md#sym-850781)

<a id="sym-850802"></a>

## FAvaDraggableBoxUIDragOperation::FAvaDraggableBoxUIDragOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Widgets/SAvaDraggableBox.cpp, строка 19 · function

```
FAvaDraggableBoxUIDragOperation::FAvaDraggableBoxUIDragOperation(const TSharedRef<SAvaDraggableBox> InDraggableBox,const SAvaDraggableBox::FDragInfo & InDragInfo)
```

AST · строки 19–24

```
21 Инициализирует — : DraggableBoxWeak(InDraggableBox) , DragInfo(InDragInfo)
23 Пустое тело функции.
```

<a id="sym-850803"></a>

## FAvaDraggableBoxUIDragOperation::~FAvaDraggableBoxUIDragOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Widgets/SAvaDraggableBox.cpp, строка 26 · prototype

```
FAvaDraggableBoxUIDragOperation::~FAvaDraggableBoxUIDragOperation()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-850804"></a>

## FAvaDraggableBoxUIDragOperation::OnDragged

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Widgets/SAvaDraggableBox.cpp, строка 29 · function

```
void FAvaDraggableBoxUIDragOperation::OnDragged(const FDragDropEvent & InDragDropEvent)
```

AST · строки 29–35

```
31 Если (TSharedPtr<SAvaDraggableBox> DraggableBox = DraggableBoxWeak.Pin())
33   Вызывает DraggableBox->OnDragUpdate(InDragDropEvent, DragInfo, /* Dropped */ false)
```

<a id="sym-850805"></a>

## FAvaDraggableBoxUIDragOperation::OnDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Widgets/SAvaDraggableBox.cpp, строка 37 · function

```
void FAvaDraggableBoxUIDragOperation::OnDrop(bool bDropWasHandled,const FPointerEvent & InMouseEvent)
```

AST · строки 37–43

```
39 Если (TSharedPtr<SAvaDraggableBox> DraggableBox = DraggableBoxWeak.Pin())
41   Вызывает DraggableBox->OnDragUpdate(InMouseEvent, DragInfo, /* Dropped */ true)
```

<a id="sym-850806"></a>

## SAvaDraggableBox::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Widgets/SAvaDraggableBox.cpp, строка 51 · function

```
void SAvaDraggableBox::Construct(const FArguments & InArgs,const TSharedRef<SAvaDraggableBoxOverlay> & InDraggableOverlay)
```

AST · строки 51–60

```
53 Записывает в DraggableOverlayWeak значение InDraggableOverlay
54 Записывает в InnerWidget значение InArgs._Content.Widget
56 Операция — ChildSlot [ InArgs._Content.Widget ]
```

<a id="sym-850807"></a>

## SAvaDraggableBox::OnDragUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Widgets/SAvaDraggableBox.cpp, строка 62 · function

```
void SAvaDraggableBox::OnDragUpdate(const FPointerEvent & InMouseEvent,const FDragInfo & InDragInfo,bool bInDropped)
```

AST · строки 62–116

```
64 Объявляет — TSharedPtr<SAvaDraggableBoxOverlay> DraggableOverlay = DraggableOverlayWeak.Pin();
66 Если (!DraggableOverlay.IsValid())
68   Завершает вызов без значения
71 Объявляет — const FGeometry& MyGeometry = DraggableOverlay->GetTickSpaceGeometry();
73 Объявляет — const FVector2f MouseOffset = (InMouseEvent.GetScreenSpacePosition() - InDragInfo.OriginalMousePosition) * (MyGeometry.GetLocalSize() / MyGeometry.GetAbsoluteSize());
76 Объявляет — FVector2f NewAlignmentOffset = InDragInfo.OriginalWidgetPosition.AlignmentOffset;
78 Выбор ветви — switch (InDragInfo.OriginalWidgetPosition.HorizontalAlignment)
80   Ветка EHorizontalAlignment::HAlign_Left
81     Обновляет NewAlignmentOffset.X операцией += с MouseOffset.X
82     Выходит из ближайшего цикла или switch — break;
84   Ветка EHorizontalAlignment::HAlign_Right
85     Обновляет NewAlignmentOffset.X операцией -= с MouseOffset.X
86     Выходит из ближайшего цикла или switch — break;
88   Ветка default
90     Выходит из ближайшего цикла или switch — break;
93 Выбор ветви — switch (InDragInfo.OriginalWidgetPosition.VerticalAlignment)
95   Ветка EVerticalAlignment::VAlign_Top
96     Обновляет NewAlignmentOffset.Y операцией += с MouseOffset.Y
97     Выходит из ближайшего цикла или switch — break;
99   Ветка EVerticalAlignment::VAlign_Bottom
100     Обновляет NewAlignmentOffset.Y операцией -= с MouseOffset.Y
101     Выходит из ближайшего цикла или switch — break;
103   Ветка default
105     Выходит из ближайшего цикла или switch — break;
108 Вызывает DraggableOverlay->SetBoxHorizontalAlignment(InDragInfo.OriginalWidgetPosition.HorizontalAlignment)
109 Вызывает DraggableOverlay->SetBoxVerticalAlignment(InDragInfo.OriginalWidgetPosition.VerticalAlignment)
110 Вызывает DraggableOverlay->SetBoxAlignmentOffset(NewAlignmentOffset)
112 Если (bInDropped)
114   Вызывает DraggableOverlay->SavePosition()
```

<a id="sym-850808"></a>

## SAvaDraggableBox::OnMouseButtonDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Widgets/SAvaDraggableBox.cpp, строка 118 · function

```
FReply SAvaDraggableBox::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 118–121

```
120 Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
```

<a id="sym-850809"></a>

## SAvaDraggableBox::OnDragDetected

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Widgets/SAvaDraggableBox.cpp, строка 123 · function

```
FReply SAvaDraggableBox::OnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 123–139

```
125 Если (const UAvaViewportSettings* ViewportSettings = GetDefault<UAvaViewportSettings>())
127   Объявляет — TSharedRef<FAvaDraggableBoxUIDragOperation> DragDropOperation = MakeShared<FAvaDraggableBoxUIDragOperation>( SharedThis(this), SAvaDraggableBox::FDragInfo{ ViewportSettings->ShapeEditorViewportControlPosition, InMouseEvent.GetScreenSpacePosition() } );
135   Возвращает FReply::Handled().BeginDragDrop(DragDropOperation)
138 Возвращает FReply::Handled()
```

<a id="sym-850810"></a>

## SAvaDraggableBox::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Widgets/SAvaDraggableBox.h, строка 25 · function

```
SAvaDraggableBox::SLATE_BEGIN_ARGS(SAvaDraggableBox)
```

AST · строки 25–26

```
26 Пустое тело функции.
```

<a id="sym-850811"></a>

## SAvaDraggableBox::SLATE_DEFAULT_SLOT

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Widgets/SAvaDraggableBox.h, строка 27 · prototype

```
SAvaDraggableBox::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-850812"></a>

## SAvaDraggableBox::OnDragUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Widgets/SAvaDraggableBox.h, строка 38 · prototype

```
void SAvaDraggableBox::OnDragUpdate(const FPointerEvent & InMouseEvent,const FDragInfo & InDragInfo,bool bInDropped)
```

[Разбор связанной реализации](symbols-0851.md#sym-850807)

<a id="sym-850813"></a>

## SAvaDraggableBox::OnMouseButtonDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Widgets/SAvaDraggableBox.h, строка 41 · prototype

```
FReply SAvaDraggableBox::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0851.md#sym-850808)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-850814"></a>

## SAvaDraggableBox::OnDragDetected

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Widgets/SAvaDraggableBox.h, строка 42 · prototype

```
FReply SAvaDraggableBox::OnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0851.md#sym-850809)

<a id="sym-850815"></a>

## SAvaDraggableBoxOverlay::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Widgets/SAvaDraggableBoxOverlay.cpp, строка 24 · function

```
void SAvaDraggableBoxOverlay::Construct(const FArguments & InArgs)
```

AST · строки 24–50

```
26 Записывает в HorizontalAlignment значение UE::AvaEditor::Private::DefaultPosition.HorizontalAlignment
27 Записывает в VerticalAlignment значение UE::AvaEditor::Private::DefaultPosition.VerticalAlignment
29 Операция — ChildSlot [ SAssignNew(Container, SBox) .Visibility(EVisibility::SelfHitTestInvisible) .HAlign(HorizontalAlignment) .VAlign(VerticalAlignment) [ // The draggable box itself SAssignNew(DraggableBox, SAvaDraggableBox, SharedThis(this)) [ InArgs._Content.Widget ] ] ]
44 Если (const UAvaViewportSettings* ViewportSettings = GetDefault<UAvaViewportSettings>())
46   Вызывает SetBoxHorizontalAlignment(ViewportSettings->ShapeEditorViewportControlPosition.HorizontalAlignment)
47   Вызывает SetBoxVerticalAlignment(ViewportSettings->ShapeEditorViewportControlPosition.VerticalAlignment)
48   Вызывает SetBoxAlignmentOffset(ViewportSettings->ShapeEditorViewportControlPosition.AlignmentOffset, /* Normalise */ true)
```

<a id="sym-850816"></a>

## SAvaDraggableBoxOverlay::GetBoxAlignmentOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Widgets/SAvaDraggableBoxOverlay.cpp, строка 52 · function

```
FVector2f SAvaDraggableBoxOverlay::GetBoxAlignmentOffset() const
```

AST · строки 52–90

```
54 Объявляет — FVector2f AlignmentOffset = FVector2f::ZeroVector;
56 Если (Container.IsValid())
58   Выбор ветви — switch (HorizontalAlignment)
60     Ветка EHorizontalAlignment::HAlign_Left
61       Записывает в AlignmentOffset.X значение Padding.Left
62       Выходит из ближайшего цикла или switch — break;
64     Ветка EHorizontalAlignment::HAlign_Right
65       Записывает в AlignmentOffset.X значение Padding.Right
66       Выходит из ближайшего цикла или switch — break;
68     Ветка default
70       Выходит из ближайшего цикла или switch — break;
73   Выбор ветви — switch (VerticalAlignment)
75     Ветка EVerticalAlignment::VAlign_Top
76       Записывает в AlignmentOffset.Y значение Padding.Top
77       Выходит из ближайшего цикла или switch — break;
79     Ветка EVerticalAlignment::VAlign_Bottom
80       Записывает в AlignmentOffset.Y значение Padding.Bottom
81       Выходит из ближайшего цикла или switch — break;
83     Ветка default
85       Выходит из ближайшего цикла или switch — break;
89 Возвращает AlignmentOffset
```

<a id="sym-850817"></a>

## SAvaDraggableBoxOverlay::SetBoxAlignmentOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Widgets/SAvaDraggableBoxOverlay.cpp, строка 92 · function

```
void SAvaDraggableBoxOverlay::SetBoxAlignmentOffset(const FVector2f & InOffset,bool bInNormalisePosition)
```

AST · строки 92–204

```
94 Если (!Container.IsValid() || !DraggableBox.IsValid())
96   Завершает вызов без значения
99 Объявляет — using namespace UE::AvaEditor::Private;
101 Объявляет — FVector2f ConstrainedOffset = { FMath::Max(InOffset.X, DraggableBorder), FMath::Max(InOffset.Y, DraggableBorder) };
106 Если (bInNormalisePosition)
108   Объявляет — const FGeometry& MyGeometry = GetTickSpaceGeometry();
110   Объявляет — const FVector2f AvailableSpace = (MyGeometry.GetAbsoluteSize() - DraggableBox->GetTickSpaceGeometry().GetAbsoluteSize()) * (MyGeometry.GetLocalSize() / MyGeometry.GetAbsoluteSize());
113   Если (ConstrainedOffset.X > AvailableSpace.X)
115     Записывает в ConstrainedOffset.X значение AvailableSpace.X
118   Если (ConstrainedOffset.Y > AvailableSpace.Y)
120     Записывает в ConstrainedOffset.Y значение AvailableSpace.Y
123   Объявляет — const FVector2f MidPoint = AvailableSpace * 0.5f;
125   Если (ConstrainedOffset.X > MidPoint.X)
127     Записывает в ConstrainedOffset.X значение FMath::Max(AvailableSpace.X - ConstrainedOffset.X, DraggableBorder)
129     Выбор ветви — switch (HorizontalAlignment)
131       Ветка EHorizontalAlignment::HAlign_Left
132         Вызывает SetBoxHorizontalAlignment(EHorizontalAlignment::HAlign_Right)
133         Выходит из ближайшего цикла или switch — break;
135       Ветка EHorizontalAlignment::HAlign_Right
136         Вызывает SetBoxHorizontalAlignment(EHorizontalAlignment::HAlign_Left)
137         Выходит из ближайшего цикла или switch — break;
139       Ветка default
141         Выходит из ближайшего цикла или switch — break;
145   Если (ConstrainedOffset.Y > MidPoint.Y)
147     Записывает в ConstrainedOffset.Y значение FMath::Max(AvailableSpace.Y - ConstrainedOffset.Y, DraggableBorder)
149     Выбор ветви — switch (VerticalAlignment)
151       Ветка EVerticalAlignment::VAlign_Top
152         Вызывает SetBoxVerticalAlignment(EVerticalAlignment::VAlign_Bottom)
153         Выходит из ближайшего цикла или switch — break;
155       Ветка EVerticalAlignment::VAlign_Bottom
156         Вызывает SetBoxVerticalAlignment(EVerticalAlignment::VAlign_Top)
157         Выходит из ближайшего цикла или switch — break;
159       Ветка default
161         Выходит из ближайшего цикла или switch — break;
166 Выбор ветви — switch (HorizontalAlignment)
168   Ветка EHorizontalAlignment::HAlign_Left
169     Записывает в Padding.Left значение ConstrainedOffset.X
170     Записывает в Padding.Right значение 0.f
171     Выходит из ближайшего цикла или switch — break;
173   Ветка EHorizontalAlignment::HAlign_Right
174     Записывает в Padding.Left значение 0.f
175     Записывает в Padding.Right значение ConstrainedOffset.X
176     Выходит из ближайшего цикла или switch — break;
178   Ветка default
180     Выходит из ближайшего цикла или switch — break;
183 Выбор ветви — switch (VerticalAlignment)
185   Ветка EVerticalAlignment::VAlign_Top
186     Записывает в Padding.Top значение ConstrainedOffset.Y
187     Записывает в Padding.Bottom значение 0.f
188     Выходит из ближайшего цикла или switch — break;
190   Ветка EVerticalAlignment::VAlign_Bottom
191     Записывает в Padding.Top значение 0.f
192     Записывает в Padding.Bottom значение ConstrainedOffset.Y
193     Выходит из ближайшего цикла или switch — break;
195   Ветка default
197     Выходит из ближайшего цикла или switch — break;
200 Если (Container.IsValid())
202   Вызывает Container->SetPadding(Padding)
```

<a id="sym-850818"></a>

## SAvaDraggableBoxOverlay::GetBoxHorizontalAlignment

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Widgets/SAvaDraggableBoxOverlay.cpp, строка 206 · function

```
EHorizontalAlignment SAvaDraggableBoxOverlay::GetBoxHorizontalAlignment() const
```

AST · строки 206–209

```
208 Возвращает HorizontalAlignment
```

<a id="sym-850819"></a>

## SAvaDraggableBoxOverlay::SetBoxHorizontalAlignment

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Widgets/SAvaDraggableBoxOverlay.cpp, строка 211 · function

```
void SAvaDraggableBoxOverlay::SetBoxHorizontalAlignment(EHorizontalAlignment InAlignment)
```

AST · строки 211–219

```
213 Записывает в HorizontalAlignment значение InAlignment
215 Если (Container.IsValid())
217   Вызывает Container->SetHAlign(InAlignment)
```

<a id="sym-850820"></a>

## SAvaDraggableBoxOverlay::GetBoxVerticalAlignment

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Widgets/SAvaDraggableBoxOverlay.cpp, строка 221 · function

```
EVerticalAlignment SAvaDraggableBoxOverlay::GetBoxVerticalAlignment() const
```

AST · строки 221–224

```
223 Возвращает VerticalAlignment
```

<a id="sym-850821"></a>

## SAvaDraggableBoxOverlay::SetBoxVerticalAlignment

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Widgets/SAvaDraggableBoxOverlay.cpp, строка 226 · function

```
void SAvaDraggableBoxOverlay::SetBoxVerticalAlignment(EVerticalAlignment InAlignment)
```

AST · строки 226–234

```
228 Записывает в VerticalAlignment значение InAlignment
230 Если (Container.IsValid())
232   Вызывает Container->SetVAlign(InAlignment)
```

<a id="sym-850822"></a>

## SAvaDraggableBoxOverlay::SavePosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Widgets/SAvaDraggableBoxOverlay.cpp, строка 236 · function

```
void SAvaDraggableBoxOverlay::SavePosition()
```

AST · строки 236–245

```
238 Если (UAvaViewportSettings* ViewportSettings = GetMutableDefault<UAvaViewportSettings>())
240   Записывает в ViewportSettings->ShapeEditorViewportControlPosition.HorizontalAlignment значение HorizontalAlignment
241   Записывает в ViewportSettings->ShapeEditorViewportControlPosition.VerticalAlignment значение VerticalAlignment
242   Записывает в ViewportSettings->ShapeEditorViewportControlPosition.AlignmentOffset значение GetBoxAlignmentOffset()
243   Вызывает ViewportSettings->SaveConfig()
```

<a id="sym-850823"></a>

## SAvaDraggableBoxOverlay::GetPadding

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Private/Widgets/SAvaDraggableBoxOverlay.cpp, строка 247 · function

```
FMargin SAvaDraggableBoxOverlay::GetPadding() const
```

AST · строки 247–250

```
249 Возвращает Padding
```

<a id="sym-850824"></a>

## FAvaScreenAlignmentUtils::SizeActorToScreen

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaScreenAlignmentUtils.h, строка 25 · prototype

```
void FAvaScreenAlignmentUtils::SizeActorToScreen(const TSharedRef<IAvaViewportWorldCoordinateConverter> & InCoordinateConverter,AActor & InActor,bool bInStretchToFit)
```

[Разбор связанной реализации](symbols-0851.md#sym-850441)

Комментарий исходника

```
Resizes the actor to the same size as the screen at its current depth.
```

<a id="sym-850825"></a>

## FAvaScreenAlignmentUtils::FitActorToScreen

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaScreenAlignmentUtils.h, строка 31 · prototype

```
void FAvaScreenAlignmentUtils::FitActorToScreen(const TSharedRef<IAvaViewportWorldCoordinateConverter> & InCoordinateConverter,AActor & InActor,bool bInStretchToFit,bool bInAlignToNearestAxis)
```

[Разбор связанной реализации](symbols-0851.md#sym-850442)

Комментарий исходника

```
Resizes the actor to teh same size as the screen at its current depth and moves it to the center.
```

<a id="sym-850826"></a>

## FAvaScreenAlignmentUtils::AlignActorRotationAxis

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaScreenAlignmentUtils.h, строка 37 · prototype

```
void FAvaScreenAlignmentUtils::AlignActorRotationAxis(const TSharedRef<IAvaViewportWorldCoordinateConverter> & InCoordinateConverter,AActor & InActor,EAvaRotationAxis InAxis,const FRotator & InAlignToRotation,bool bInAlignToNearestAxis,bool bInBackwards)
```

[Разбор связанной реализации](symbols-0851.md#sym-850443)

Комментарий исходника

```
Aligns the given actor to the given rotation/axis.
```

<a id="sym-850827"></a>

## FAvaScreenAlignmentUtils::AlignActorsCameraRotationAxis

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaScreenAlignmentUtils.h, строка 43 · prototype

```
void FAvaScreenAlignmentUtils::AlignActorsCameraRotationAxis(const TSharedRef<IAvaViewportWorldCoordinateConverter> & InCoordinateConverter,const TArray<AActor * > & InActors,EAvaRotationAxis InAxis,bool bInAlignToNearestAxis,bool bInBackwards)
```

[Разбор связанной реализации](symbols-0851.md#sym-850446)

Комментарий исходника

```
Aligns the given actor to the given axis of the camera's rotation (looking at the camera).
```

<a id="sym-850828"></a>

## FAvaScreenAlignmentUtils::AlignActorsHorizontal

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaScreenAlignmentUtils.h, строка 50 · prototype

```
void FAvaScreenAlignmentUtils::AlignActorsHorizontal(const TSharedRef<IAvaViewportWorldCoordinateConverter> & InCoordinateConverter,const TArray<AActor * > & InActors,EAvaHorizontalAlignment InHorizontalAlignment,EAvaAlignmentSizeMode InActorSizeMode,EAvaAlignmentContext InContextType)
```

[Разбор связанной реализации](symbols-0851.md#sym-850447)

Комментарий исходника

```
Takes in a list of actors and aligns them hozitontally (their screen X coordinates will match)
```

<a id="sym-850829"></a>

## FAvaScreenAlignmentUtils::AlignActorsVertical

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaScreenAlignmentUtils.h, строка 56 · prototype

```
void FAvaScreenAlignmentUtils::AlignActorsVertical(const TSharedRef<IAvaViewportWorldCoordinateConverter> & InCoordinateConverter,const TArray<AActor * > & InActors,EAvaVerticalAlignment InVerticalAlignment,EAvaAlignmentSizeMode InActorSizeMode,EAvaAlignmentContext InContextType)
```

[Разбор связанной реализации](symbols-0851.md#sym-850448)

Комментарий исходника

```
Takes in a list of actors and aligns them vertically (their screen Y coordinates will match)
```

<a id="sym-850830"></a>

## FAvaScreenAlignmentUtils::AlignActorsDepth

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaScreenAlignmentUtils.h, строка 62 · prototype

```
void FAvaScreenAlignmentUtils::AlignActorsDepth(const TSharedRef<IAvaViewportWorldCoordinateConverter> & InCoordinateConverter,const TArray<AActor * > & InActors,EAvaDepthAlignment InDepthAlignment,EAvaAlignmentSizeMode InActorSizeMode)
```

[Разбор связанной реализации](symbols-0851.md#sym-850449)

Комментарий исходника

```
Takes in a list of actors and aligns them front to back (their screen z coordinates will match)
```

<a id="sym-850831"></a>

## FAvaScreenAlignmentUtils::DistributeActorsHorizontal

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaScreenAlignmentUtils.h, строка 68 · prototype

```
void FAvaScreenAlignmentUtils::DistributeActorsHorizontal(const TSharedRef<IAvaViewportWorldCoordinateConverter> & InCoordinateConverter,const TArray<AActor * > & InActors,EAvaAlignmentSizeMode InActorSizeMode,EAvaActorDistributionMode InDistributionMode,EAvaAlignmentContext InContextType)
```

[Разбор связанной реализации](symbols-0851.md#sym-850450)

Комментарий исходника

```
Takes in a list of actors and distributes them hozitontally (their screen X coordinates will spread evenly)
```

<a id="sym-850832"></a>

## FAvaScreenAlignmentUtils::DistributeActorsVertical

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaScreenAlignmentUtils.h, строка 74 · prototype

```
void FAvaScreenAlignmentUtils::DistributeActorsVertical(const TSharedRef<IAvaViewportWorldCoordinateConverter> & InCoordinateConverter,const TArray<AActor * > & InActors,EAvaAlignmentSizeMode InActorSizeMode,EAvaActorDistributionMode InDistributionMode,EAvaAlignmentContext InContextType)
```

[Разбор связанной реализации](symbols-0851.md#sym-850451)

Комментарий исходника

```
Takes in a list of actors and distributes them vertically (their screen Y coordinates will spread evenly)
```

<a id="sym-850833"></a>

## FAvaScreenAlignmentUtils::DistributeActorsDepth

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaScreenAlignmentUtils.h, строка 80 · prototype

```
void FAvaScreenAlignmentUtils::DistributeActorsDepth(const TSharedRef<IAvaViewportWorldCoordinateConverter> & InCoordinateConverter,const TArray<AActor * > & InActors,EAvaAlignmentSizeMode InActorSizeMode,EAvaActorDistributionMode InDistributionMode)
```

[Разбор связанной реализации](symbols-0851.md#sym-850452)

Комментарий исходника

```
Takes in a list of actors and distributes them front to back (their screen Z coordinates will spread evenly)
```

<a id="sym-850834"></a>

## UAvaViewportDataSubsystem::~UAvaViewportDataSubsystem

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportDataSubsystem.h, строка 43 · prototype

```
UAvaViewportDataSubsystem::~UAvaViewportDataSubsystem()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-850835"></a>

## UAvaViewportDataSubsystem::GetData

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportDataSubsystem.h, строка 45 · prototype

```
FAvaViewportData * UAvaViewportDataSubsystem::GetData()
```

[Разбор связанной реализации](symbols-0851.md#sym-850467)

<a id="sym-850836"></a>

## UAvaViewportDataSubsystem::ModifyDataSource

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportDataSubsystem.h, строка 47 · prototype

```
void UAvaViewportDataSubsystem::ModifyDataSource()
```

[Разбор связанной реализации](symbols-0851.md#sym-850468)

<a id="sym-850837"></a>

## UAvaViewportDataSubsystem::GetGuidePresetProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportDataSubsystem.h, строка 49 · prototype

```
FAvaViewportGuidePresetProvider & UAvaViewportDataSubsystem::GetGuidePresetProvider()
```

[Разбор связанной реализации](symbols-0851.md#sym-850469)

<a id="sym-850838"></a>

## UAvaViewportDataSubsystem::GetDataActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportDataSubsystem.h, строка 56 · prototype

```
AAvaViewportDataActor * UAvaViewportDataSubsystem::GetDataActor()
```

[Разбор связанной реализации](symbols-0851.md#sym-850470)

<a id="sym-850839"></a>

## UAvaViewportDataSubsystem::DoesSupportWorldType

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportDataSubsystem.h, строка 59 · prototype

```
bool UAvaViewportDataSubsystem::DoesSupportWorldType(const EWorldType::Type InWorldType) const
```

[Разбор связанной реализации](symbols-0851.md#sym-850471)

Комментарий исходника

```
~ Begin UWorldSubsystem
```

<a id="sym-850840"></a>

## FAvaViewportGuideInfo::DeserializeJson

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportGuideInfo.h, строка 25 · prototype

```
bool FAvaViewportGuideInfo::DeserializeJson(const TSharedRef<FJsonObject> & InJsonObject,FAvaViewportGuideInfo & OutGuideInfo,const FVector2f & InViewportSize)
```

[Разбор связанной реализации](symbols-0851.md#sym-850472)

<a id="sym-850841"></a>

## FAvaViewportGuideInfo::SerializeJson

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportGuideInfo.h, строка 27 · prototype

```
bool FAvaViewportGuideInfo::SerializeJson(const TSharedRef<FJsonObject> & InJsonObject,const FVector2f & InViewportSize) const
```

[Разбор связанной реализации](symbols-0851.md#sym-850473)

<a id="sym-850842"></a>

## FAvaViewportGuideInfo::IsEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportGuideInfo.h, строка 41 · function

```
bool FAvaViewportGuideInfo::IsEnabled() const
```

Результат определяет оператор != для левого операнда State и правого операнда EAvaViewportGuideState::Disabled.

AST · строки 41–41

```
41 Возвращает State != EAvaViewportGuideState::Disabled
```

<a id="sym-850843"></a>

## FAvaViewportGuidePresetProvider::SaveGuidePreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportGuidePresetProvider.h, строка 17 · prototype

```
bool FAvaViewportGuidePresetProvider::SaveGuidePreset(const FString & InPresetName,const TArray<FAvaViewportGuideInfo> & InGuides,const FVector2f InViewportSize)
```

[Разбор связанной реализации](symbols-0851.md#sym-850478)

<a id="sym-850844"></a>

## FAvaViewportGuidePresetProvider::LoadGuidePreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportGuidePresetProvider.h, строка 19 · prototype

```
bool FAvaViewportGuidePresetProvider::LoadGuidePreset(const FString & InPresetName,TArray<FAvaViewportGuideInfo> & OutGuides,const FVector2f InViewportSize)
```

[Разбор связанной реализации](symbols-0851.md#sym-850479)

<a id="sym-850845"></a>

## FAvaViewportGuidePresetProvider::RemoveGuidePreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportGuidePresetProvider.h, строка 21 · prototype

```
bool FAvaViewportGuidePresetProvider::RemoveGuidePreset(const FString & InPresetName)
```

[Разбор связанной реализации](symbols-0851.md#sym-850480)

<a id="sym-850846"></a>

## FAvaViewportGuidePresetProvider::GetGuidePresetNames

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportGuidePresetProvider.h, строка 23 · prototype

```
TArray<FString> FAvaViewportGuidePresetProvider::GetGuidePresetNames()
```

[Разбор связанной реализации](symbols-0851.md#sym-850481)

<a id="sym-850847"></a>

## FAvaViewportGuidePresetProvider::GetLastAccessedGuidePresetName

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportGuidePresetProvider.h, строка 25 · prototype

```
FString FAvaViewportGuidePresetProvider::GetLastAccessedGuidePresetName() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850482)

<a id="sym-850848"></a>

## FAvaViewportPostProcessManager::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportPostProcessManager.h, строка 46 · prototype

```
FAvaViewportPostProcessManager::UE_AVA_INHERITS(FAvaViewportPostProcessManager,IAvaTypeCastable)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-850849"></a>

## FAvaViewportPostProcessManager::~FAvaViewportPostProcessManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportPostProcessManager.h, строка 49 · prototype

```
FAvaViewportPostProcessManager::~FAvaViewportPostProcessManager()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-850850"></a>

## FAvaViewportPostProcessManager::GetAvaViewportClient

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportPostProcessManager.h, строка 51 · function

```
TSharedPtr<IAvaViewportClient> FAvaViewportPostProcessManager::GetAvaViewportClient() const
```

Возвращает результат AvaViewportClientWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает AvaViewportClientWeak.Pin()
```

<a id="sym-850851"></a>

## FAvaViewportPostProcessManager::GetVisualizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportPostProcessManager.h, строка 53 · prototype

```
TSharedPtr<IAvaViewportPostProcessVisualizer> FAvaViewportPostProcessManager::GetVisualizer(EAvaViewportPostProcessType InType) const
```

[Разбор связанной реализации](symbols-0851.md#sym-850492)

<a id="sym-850852"></a>

## FAvaViewportPostProcessManager::GetActiveVisualizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportPostProcessManager.h, строка 55 · prototype

```
TSharedPtr<IAvaViewportPostProcessVisualizer> FAvaViewportPostProcessManager::GetActiveVisualizer() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850493)

<a id="sym-850853"></a>

## FAvaViewportPostProcessManager::GetPostProcessInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportPostProcessManager.h, строка 57 · prototype

```
FAvaViewportPostProcessInfo * FAvaViewportPostProcessManager::GetPostProcessInfo() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850484)

<a id="sym-850854"></a>

## FAvaViewportPostProcessManager::UpdateSceneView

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportPostProcessManager.h, строка 59 · prototype

```
void FAvaViewportPostProcessManager::UpdateSceneView(FSceneView * InSceneView)
```

[Разбор связанной реализации](symbols-0851.md#sym-850485)

<a id="sym-850855"></a>

## FAvaViewportPostProcessManager::LoadPostProcessInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportPostProcessManager.h, строка 61 · prototype

```
void FAvaViewportPostProcessManager::LoadPostProcessInfo()
```

[Разбор связанной реализации](symbols-0851.md#sym-850486)

<a id="sym-850856"></a>

## FAvaViewportPostProcessManager::GetType

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportPostProcessManager.h, строка 63 · prototype

```
EAvaViewportPostProcessType FAvaViewportPostProcessManager::GetType() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850487)

<a id="sym-850857"></a>

## FAvaViewportPostProcessManager::SetType

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportPostProcessManager.h, строка 64 · prototype

```
void FAvaViewportPostProcessManager::SetType(EAvaViewportPostProcessType InType)
```

[Разбор связанной реализации](symbols-0851.md#sym-850488)

<a id="sym-850858"></a>

## FAvaViewportPostProcessManager::GetOpacity

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportPostProcessManager.h, строка 66 · prototype

```
float FAvaViewportPostProcessManager::GetOpacity()
```

[Разбор связанной реализации](symbols-0851.md#sym-850489)

<a id="sym-850859"></a>

## FAvaViewportPostProcessManager::SetOpacity

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportPostProcessManager.h, строка 67 · prototype

```
void FAvaViewportPostProcessManager::SetOpacity(float InOpacity)
```

[Разбор связанной реализации](symbols-0851.md#sym-850490)

<a id="sym-850860"></a>

## FAvaViewportPostProcessManager::ModifyDataSource

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportPostProcessManager.h, строка 74 · prototype

```
void FAvaViewportPostProcessManager::ModifyDataSource()
```

[Разбор связанной реализации](symbols-0851.md#sym-850491)

<a id="sym-850861"></a>

## UAvaViewportSettings::UAvaViewportSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportSettings.h, строка 58 · prototype

```
UAvaViewportSettings::UAvaViewportSettings()
```

[Разбор связанной реализации](symbols-0851.md#sym-850494)

<a id="sym-850862"></a>

## UAvaViewportSettings::GetSnapState

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportSettings.h, строка 186 · prototype

```
EAvaViewportSnapState UAvaViewportSettings::GetSnapState() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850495)

<a id="sym-850863"></a>

## UAvaViewportSettings::HasSnapState

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportSettings.h, строка 189 · prototype

```
bool UAvaViewportSettings::HasSnapState(EAvaViewportSnapState InSnapState)
```

[Разбор связанной реализации](symbols-0851.md#sym-850496)

<a id="sym-850864"></a>

## UAvaViewportSettings::SetSnapState

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportSettings.h, строка 192 · prototype

```
void UAvaViewportSettings::SetSnapState(EAvaViewportSnapState InSnapState)
```

[Разбор связанной реализации](symbols-0851.md#sym-850497)

<a id="sym-850865"></a>

## UAvaViewportSettings::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportSettings.h, строка 194 · prototype

```
UAvaViewportSettings::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnAvaViewportSettingsChanged,const UAvaViewportSettings *,FName)
```

Явное объявление · строки 194–194

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAvaViewportSettingsChanged,const UAvaViewportSettings *,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-850866"></a>

## UAvaViewportSettings::BroadcastSettingChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportSettings.h, строка 197 · prototype

```
void UAvaViewportSettings::BroadcastSettingChanged(FName InSettingName)
```

[Разбор связанной реализации](symbols-0851.md#sym-850498)

<a id="sym-850867"></a>

## UAvaViewportSettings::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportSettings.h, строка 199 · prototype

```
void UAvaViewportSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0851.md#sym-850499)

<a id="sym-850868"></a>

## FAvaViewportUtils::RegisterViewportClientCaster

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportUtils.h, строка 20 · prototype

```
FDelegateHandle FAvaViewportUtils::RegisterViewportClientCaster(FAvaViewportClientCastDelegate::TFuncType InFunction)
```

[Разбор связанной реализации](symbols-0851.md#sym-850500)

<a id="sym-850869"></a>

## FAvaViewportUtils::UnregisterViewportClientCaster

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportUtils.h, строка 21 · prototype

```
void FAvaViewportUtils::UnregisterViewportClientCaster(FDelegateHandle InDelegateHandle)
```

[Разбор связанной реализации](symbols-0851.md#sym-850501)

<a id="sym-850870"></a>

## FAvaViewportUtils::RegisterViewportCaster

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportUtils.h, строка 23 · prototype

```
FDelegateHandle FAvaViewportUtils::RegisterViewportCaster(FAvaViewportCastDelegate::TFuncType InFunction)
```

[Разбор связанной реализации](symbols-0851.md#sym-850503)

<a id="sym-850871"></a>

## FAvaViewportUtils::UnregisterViewportCaster

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportUtils.h, строка 24 · prototype

```
void FAvaViewportUtils::UnregisterViewportCaster(FDelegateHandle InDelegateHandle)
```

[Разбор связанной реализации](symbols-0851.md#sym-850504)

<a id="sym-850872"></a>

## FAvaViewportUtils::GetAsAvaViewportClient

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportUtils.h, строка 30 · prototype

```
TSharedPtr<IAvaViewportClient> FAvaViewportUtils::GetAsAvaViewportClient(FEditorViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-0851.md#sym-850506)

Комментарий исходника

```
Uses the viewport client casters to attempt to create an IAvaViewportClient. Failing that, it will create
backup wrapper for FEditorViewportClient if it's a valid Level Editor viewport.
```

<a id="sym-850873"></a>

## FAvaViewportUtils::GetAsEditorViewportClient

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportUtils.h, строка 36 · prototype

```
FEditorViewportClient * FAvaViewportUtils::GetAsEditorViewportClient(FViewport * InViewport)
```

[Разбор связанной реализации](symbols-0851.md#sym-850507)

Комментарий исходника

```
Uses the viewport caster  to attempt to get an FEditorViewportClient*.
The level editor does not properly clean up its viewports so dangling pointers remain making this check necessary.
```

<a id="sym-850874"></a>

## FAvaViewportUtils::GetAvaViewportClient

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportUtils.h, строка 42 · prototype

```
TSharedPtr<IAvaViewportClient> FAvaViewportUtils::GetAvaViewportClient(FViewport * InViewport)
```

[Разбор связанной реализации](symbols-0851.md#sym-850508)

Комментарий исходника

```
Uses the viewport caster  to attempt to get an FEditorViewportClient*.
The level editor does not properly clean up its viewports so dangling pointers remain making this check necessary.
```

<a id="sym-850875"></a>

## FAvaViewportUtils::IsValidViewportSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportUtils.h, строка 44 · prototype

```
bool FAvaViewportUtils::IsValidViewportSize(const FVector2f & InViewportSize)
```

[Разбор связанной реализации](symbols-0851.md#sym-850509)

<a id="sym-850876"></a>

## FAvaViewportUtils::IsValidViewportSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportUtils.h, строка 45 · prototype

```
bool FAvaViewportUtils::IsValidViewportSize(const FIntPoint & InViewportSize)
```

[Разбор связанной реализации](symbols-0851.md#sym-850510)

<a id="sym-850877"></a>

## FAvaViewportUtils::CalcFOV

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportUtils.h, строка 47 · prototype

```
float FAvaViewportUtils::CalcFOV(float InViewportDimension,float InDistance)
```

[Разбор связанной реализации](symbols-0851.md#sym-850511)

<a id="sym-850878"></a>

## FAvaViewportUtils::GetViewportViewTransform

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportUtils.h, строка 50 · prototype

```
FTransform FAvaViewportUtils::GetViewportViewTransform(FEditorViewportClient * InViewportClient)
```

[Разбор связанной реализации](symbols-0851.md#sym-850512)

Комментарий исходника

```
Calcs a viewport client's scene view and returns a transform of its rotation and location.
```

<a id="sym-850879"></a>

## FAvaViewportUtils::GetFrustumSizeAtDistance

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportUtils.h, строка 53 · prototype

```
FVector2D FAvaViewportUtils::GetFrustumSizeAtDistance(float InHorizontalFoVDegrees,float InAspectRatio,double InDistance)
```

[Разбор связанной реализации](symbols-0851.md#sym-850513)

Комментарий исходника

```
Calculates the size of the frustum plane parallel to the camera's near clip plane at the given distance.
```

<a id="sym-850880"></a>

## FAvaViewportUtils::ViewportPositionToWorldPositionPerspective

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportUtils.h, строка 59 · prototype

```
FVector FAvaViewportUtils::ViewportPositionToWorldPositionPerspective(const FVector2f & InViewportSize,const FVector2f & InViewportPosition,const FVector & InViewLocation,const FRotator & InViewRotation,float InHorizontalFoVDegrees,double InDistance)
```

[Разбор связанной реализации](symbols-0851.md#sym-850514)

Комментарий исходника

```
Translates the viewport position to the corresponding position on the frustum plane parallel to the camera's
near clip plane at the given distance for perspective views.
```

<a id="sym-850881"></a>

## FAvaViewportUtils::ViewportPositionToWorldPositionOrthographic

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportUtils.h, строка 66 · prototype

```
FVector FAvaViewportUtils::ViewportPositionToWorldPositionOrthographic(const FVector2f & InViewportSize,const FVector2f & InViewportPosition,const FVector & InViewLocation,const FRotator & InViewRotation,float InOrthoWidth,double InDistance)
```

[Разбор связанной реализации](symbols-0851.md#sym-850515)

Комментарий исходника

```
Translates the viewport position to the corresponding position on the frustum plane parallel to the camera's
near clip plane at the given distance for orthographic views.
```

<a id="sym-850882"></a>

## FAvaViewportUtils::WorldPositionToViewportPositionPerspective

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportUtils.h, строка 73 · prototype

```
void FAvaViewportUtils::WorldPositionToViewportPositionPerspective(const FVector2f & InViewportSize,const FVector & InWorldPosition,const FVector & InViewLocation,const FRotator & InViewRotation,float InHorizontalFoVDegrees,FVector2f & OutViewportPosition,double & OutDistance)
```

[Разбор связанной реализации](symbols-0851.md#sym-850516)

Комментарий исходника

```
Translates the position on the frustum plane parallel to the camera's near clip plane to the corresponding viewport position
for perspective views.
```

<a id="sym-850883"></a>

## FAvaViewportUtils::WorldPositionToViewportPositionOrthographic

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaViewportUtils.h, строка 80 · prototype

```
void FAvaViewportUtils::WorldPositionToViewportPositionOrthographic(const FVector2f & InViewportSize,const FVector & InWorldPosition,const FVector & InViewLocation,const FRotator & InViewRotation,float InOrthoWidth,FVector2f & OutViewportPosition,double & OutDistance)
```

[Разбор связанной реализации](symbols-0851.md#sym-850517)

Комментарий исходника

```
Translates the position on the frustum plane parallel to the camera's near clip plane to the corresponding viewport position
for orthographic views.
```

<a id="sym-850884"></a>

## FAvaVisibleArea::FAvaVisibleArea

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaVisibleArea.h, строка 14 · prototype

```
FAvaVisibleArea::FAvaVisibleArea()
```

[Разбор связанной реализации](symbols-0851.md#sym-850518)

<a id="sym-850885"></a>

## FAvaVisibleArea::FAvaVisibleArea

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaVisibleArea.h, строка 15 · prototype

```
FAvaVisibleArea::FAvaVisibleArea(const FVector2f & InAbsoluteSize)
```

[Разбор связанной реализации](symbols-0851.md#sym-850519)

<a id="sym-850886"></a>

## FAvaVisibleArea::FAvaVisibleArea

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaVisibleArea.h, строка 16 · prototype

```
FAvaVisibleArea::FAvaVisibleArea(const FVector2f & InAbsoluteSize,float InDPIScale)
```

[Разбор связанной реализации](symbols-0851.md#sym-850520)

<a id="sym-850887"></a>

## FAvaVisibleArea::FAvaVisibleArea

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaVisibleArea.h, строка 17 · prototype

```
FAvaVisibleArea::FAvaVisibleArea(const FVector2f & InOffset,const FVector2f & InVisibleSize,const FVector2f & InAbsoluteSize,float InDPIScale)
```

[Разбор связанной реализации](symbols-0851.md#sym-850521)

<a id="sym-850888"></a>

## FAvaVisibleArea::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaVisibleArea.h, строка 19 · prototype

```
bool FAvaVisibleArea::IsValid() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850522)

<a id="sym-850889"></a>

## FAvaVisibleArea::IsAbsoluteView

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaVisibleArea.h, строка 21 · prototype

```
bool FAvaVisibleArea::IsAbsoluteView() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850523)

<a id="sym-850890"></a>

## FAvaVisibleArea::IsModifiedView

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaVisibleArea.h, строка 22 · prototype

```
bool FAvaVisibleArea::IsModifiedView() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850524)

<a id="sym-850891"></a>

## FAvaVisibleArea::IsAbsoluteSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaVisibleArea.h, строка 23 · prototype

```
bool FAvaVisibleArea::IsAbsoluteSize() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850525)

<a id="sym-850892"></a>

## FAvaVisibleArea::IsZoomedView

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaVisibleArea.h, строка 24 · prototype

```
bool FAvaVisibleArea::IsZoomedView() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850526)

<a id="sym-850893"></a>

## FAvaVisibleArea::IsCentered

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaVisibleArea.h, строка 25 · prototype

```
bool FAvaVisibleArea::IsCentered() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850527)

<a id="sym-850894"></a>

## FAvaVisibleArea::IsOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaVisibleArea.h, строка 26 · prototype

```
bool FAvaVisibleArea::IsOffset() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850528)

<a id="sym-850895"></a>

## FAvaVisibleArea::GetVisibleAreaFraction

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaVisibleArea.h, строка 28 · prototype

```
float FAvaVisibleArea::GetVisibleAreaFraction() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850529)

<a id="sym-850896"></a>

## FAvaVisibleArea::GetInvisibleAreaFraction

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaVisibleArea.h, строка 29 · prototype

```
float FAvaVisibleArea::GetInvisibleAreaFraction() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850530)

<a id="sym-850897"></a>

## FAvaVisibleArea::GetVisiblePosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaVisibleArea.h, строка 31 · prototype

```
FVector2f FAvaVisibleArea::GetVisiblePosition(const FVector2f & AbsolutePosition) const
```

[Разбор связанной реализации](symbols-0851.md#sym-850531)

<a id="sym-850898"></a>

## FAvaVisibleArea::GetDPIScaledVisiblePosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaVisibleArea.h, строка 32 · prototype

```
FVector2f FAvaVisibleArea::GetDPIScaledVisiblePosition(const FVector2f & AbsolutePosition) const
```

[Разбор связанной реализации](symbols-0851.md#sym-850532)

<a id="sym-850899"></a>

## FAvaVisibleArea::GetAbsolutePosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaVisibleArea.h, строка 33 · prototype

```
FVector2f FAvaVisibleArea::GetAbsolutePosition(const FVector2f & VisiblePosition) const
```

[Разбор связанной реализации](symbols-0851.md#sym-850533)

<a id="sym-850900"></a>

## FAvaVisibleArea::GetDPIScaledAbsolutePosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaVisibleArea.h, строка 34 · prototype

```
FVector2f FAvaVisibleArea::GetDPIScaledAbsolutePosition(const FVector2f & VisiblePosition) const
```

[Разбор связанной реализации](symbols-0851.md#sym-850534)

<a id="sym-850901"></a>

## FAvaVisibleArea::GetVisibleAreaCenter

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaVisibleArea.h, строка 35 · prototype

```
FVector2f FAvaVisibleArea::GetVisibleAreaCenter() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850535)

<a id="sym-850902"></a>

## FAvaVisibleArea::GetAbsoluteVisibleAreaCenter

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaVisibleArea.h, строка 36 · prototype

```
FVector2f FAvaVisibleArea::GetAbsoluteVisibleAreaCenter() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850536)

<a id="sym-850903"></a>

## FAvaVisibleArea::GetAbsoluteAreaCenter

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaVisibleArea.h, строка 37 · prototype

```
FVector2f FAvaVisibleArea::GetAbsoluteAreaCenter() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850537)

<a id="sym-850904"></a>

## FAvaVisibleArea::GetInvisibleSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/AvaVisibleArea.h, строка 38 · prototype

```
FVector2f FAvaVisibleArea::GetInvisibleSize() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850538)

<a id="sym-850905"></a>

## FAvaCameraZoomController::IsCameraZoomPossible

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 15 · prototype

```
bool FAvaCameraZoomController::IsCameraZoomPossible()
```

[Разбор связанной реализации](symbols-0851.md#sym-850543)

<a id="sym-850906"></a>

## FAvaCameraZoomController::FAvaCameraZoomController

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 17 · prototype

```
FAvaCameraZoomController::FAvaCameraZoomController(TSharedRef<IAvaViewportClient> InAvaViewportClient,float InFallbackFOV)
```

[Разбор связанной реализации](symbols-0851.md#sym-850544)

<a id="sym-850907"></a>

## FAvaCameraZoomController::GetViewportClient

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 19 · function

```
TSharedPtr<IAvaViewportClient> FAvaCameraZoomController::GetViewportClient() const
```

Возвращает результат AvaViewportClientWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает AvaViewportClientWeak.Pin()
```

<a id="sym-850908"></a>

## FAvaCameraZoomController::CanZoom

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 24 · prototype

```
bool FAvaCameraZoomController::CanZoom() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850545)

<a id="sym-850909"></a>

## FAvaCameraZoomController::GetZoomLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 26 · function

```
uint8 FAvaCameraZoomController::GetZoomLevel() const
```

AST · строки 26–29

```
28 Возвращает ZoomLevel
```

<a id="sym-850910"></a>

## FAvaCameraZoomController::SetZoomLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 31 · prototype

```
void FAvaCameraZoomController::SetZoomLevel(uint8 InZoomLevel)
```

[Разбор связанной реализации](symbols-0851.md#sym-850546)

<a id="sym-850911"></a>

## FAvaCameraZoomController::IsZoomed

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 32 · prototype

```
bool FAvaCameraZoomController::IsZoomed() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850547)

<a id="sym-850912"></a>

## FAvaCameraZoomController::ZoomIn

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 34 · prototype

```
void FAvaCameraZoomController::ZoomIn()
```

[Разбор связанной реализации](symbols-0851.md#sym-850548)

<a id="sym-850913"></a>

## FAvaCameraZoomController::ZoomInCursor

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 35 · prototype

```
void FAvaCameraZoomController::ZoomInCursor()
```

[Разбор связанной реализации](symbols-0851.md#sym-850549)

<a id="sym-850914"></a>

## FAvaCameraZoomController::ZoomInAroundPoint

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 38 · prototype

```
void FAvaCameraZoomController::ZoomInAroundPoint(const FVector2f & InScreenPosition)
```

[Разбор связанной реализации](symbols-0851.md#sym-850550)

Комментарий исходника

```
Zooms in maintaining the current PanOffsetFraction. Uses the absolute screen position.
```

<a id="sym-850915"></a>

## FAvaCameraZoomController::ZoomInRelativePoint

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 41 · prototype

```
void FAvaCameraZoomController::ZoomInRelativePoint(const FVector2f & InViewportPosition)
```

[Разбор связанной реализации](symbols-0851.md#sym-850551)

Комментарий исходника

```
Zooms in maintaining the position of the given viewport position. Uses the absolute screen position.
```

<a id="sym-850916"></a>

## FAvaCameraZoomController::ZoomOut

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 43 · prototype

```
void FAvaCameraZoomController::ZoomOut()
```

[Разбор связанной реализации](symbols-0851.md#sym-850552)

<a id="sym-850917"></a>

## FAvaCameraZoomController::ZoomOutCursor

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 44 · prototype

```
void FAvaCameraZoomController::ZoomOutCursor()
```

[Разбор связанной реализации](symbols-0851.md#sym-850553)

<a id="sym-850918"></a>

## FAvaCameraZoomController::ZoomOutAroundPoint

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 47 · prototype

```
void FAvaCameraZoomController::ZoomOutAroundPoint(const FVector2f & OutScreenPosition)
```

[Разбор связанной реализации](symbols-0851.md#sym-850554)

Комментарий исходника

```
Zooms out maintaining the current PanOffsetFraction. Uses the absolute screen position.
```

<a id="sym-850919"></a>

## FAvaCameraZoomController::ZoomOutRelativePoint

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 50 · prototype

```
void FAvaCameraZoomController::ZoomOutRelativePoint(const FVector2f & OutViewportPosition)
```

[Разбор связанной реализации](symbols-0851.md#sym-850555)

Комментарий исходника

```
Zooms out maintaining the position of the given viewport position. Uses the absolute screen position.
```

<a id="sym-850920"></a>

## FAvaCameraZoomController::PanLeft

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 52 · prototype

```
void FAvaCameraZoomController::PanLeft()
```

[Разбор связанной реализации](symbols-0851.md#sym-850556)

<a id="sym-850921"></a>

## FAvaCameraZoomController::PanRight

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 53 · prototype

```
void FAvaCameraZoomController::PanRight()
```

[Разбор связанной реализации](symbols-0851.md#sym-850557)

<a id="sym-850922"></a>

## FAvaCameraZoomController::PanUp

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 54 · prototype

```
void FAvaCameraZoomController::PanUp()
```

[Разбор связанной реализации](symbols-0851.md#sym-850558)

<a id="sym-850923"></a>

## FAvaCameraZoomController::PanDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 55 · prototype

```
void FAvaCameraZoomController::PanDown()
```

[Разбор связанной реализации](symbols-0851.md#sym-850559)

<a id="sym-850924"></a>

## FAvaCameraZoomController::FrameActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 57 · prototype

```
void FAvaCameraZoomController::FrameActor()
```

[Разбор связанной реализации](symbols-0851.md#sym-850560)

<a id="sym-850925"></a>

## FAvaCameraZoomController::Reset

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 59 · prototype

```
void FAvaCameraZoomController::Reset()
```

[Разбор связанной реализации](symbols-0851.md#sym-850561)

<a id="sym-850926"></a>

## FAvaCameraZoomController::GetPanOffsetFraction

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 61 · function

```
const FVector2f & FAvaCameraZoomController::GetPanOffsetFraction() const
```

Границы Ctags · строки 61–64

```
63 Возвращает PanOffsetFraction
```

<a id="sym-850927"></a>

## FAvaCameraZoomController::SetPanOffsetFraction

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 66 · prototype

```
void FAvaCameraZoomController::SetPanOffsetFraction(const FVector2f & InOffsetFraction)
```

[Разбор связанной реализации](symbols-0851.md#sym-850562)

<a id="sym-850928"></a>

## FAvaCameraZoomController::PanAdjust

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 67 · prototype

```
void FAvaCameraZoomController::PanAdjust(const FVector2f & InDirection)
```

[Разбор связанной реализации](symbols-0851.md#sym-850563)

<a id="sym-850929"></a>

## FAvaCameraZoomController::PanAdjustZoomed

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 70 · prototype

```
void FAvaCameraZoomController::PanAdjustZoomed(const FVector2f & InZoomedDirection)
```

[Разбор связанной реализации](symbols-0851.md#sym-850564)

Комментарий исходника

```
Adjusts zoom pan based on current zoom settings.
```

<a id="sym-850930"></a>

## FAvaCameraZoomController::CenterOnPoint

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 72 · prototype

```
void FAvaCameraZoomController::CenterOnPoint(const FVector2f & InPoint)
```

[Разбор связанной реализации](symbols-0851.md#sym-850565)

<a id="sym-850931"></a>

## FAvaCameraZoomController::CenterOnBox

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 73 · prototype

```
void FAvaCameraZoomController::CenterOnBox(const FBox & InBoundingBox,const FTransform & InBoxTransform)
```

[Разбор связанной реализации](symbols-0851.md#sym-850566)

<a id="sym-850932"></a>

## FAvaCameraZoomController::IsPanning

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 75 · function

```
bool FAvaCameraZoomController::IsPanning() const
```

AST · строки 75–78

```
77 Возвращает bIsPanning
```

<a id="sym-850933"></a>

## FAvaCameraZoomController::StartPanning

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 80 · prototype

```
void FAvaCameraZoomController::StartPanning()
```

[Разбор связанной реализации](symbols-0851.md#sym-850567)

<a id="sym-850934"></a>

## FAvaCameraZoomController::EndPanning

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 81 · prototype

```
void FAvaCameraZoomController::EndPanning()
```

[Разбор связанной реализации](symbols-0851.md#sym-850568)

<a id="sym-850935"></a>

## FAvaCameraZoomController::GetFallbackFOV

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 83 · function

```
float FAvaCameraZoomController::GetFallbackFOV() const
```

AST · строки 83–86

```
85 Возвращает FallbackFOV
```

<a id="sym-850936"></a>

## FAvaCameraZoomController::GetDefaultFOV

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 88 · prototype

```
float FAvaCameraZoomController::GetDefaultFOV() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850572)

<a id="sym-850937"></a>

## FAvaCameraZoomController::GetFOV

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 89 · prototype

```
float FAvaCameraZoomController::GetFOV() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850573)

<a id="sym-850938"></a>

## FAvaCameraZoomController::GetCameraProjectionOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 90 · prototype

```
FVector2f FAvaCameraZoomController::GetCameraProjectionOffset() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850574)

<a id="sym-850939"></a>

## FAvaCameraZoomController::GetCachedVisibleArea

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 92 · prototype

```
const FAvaVisibleArea & FAvaCameraZoomController::GetCachedVisibleArea() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850575)

<a id="sym-850940"></a>

## FAvaCameraZoomController::GetCachedZoomedVisibleArea

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 93 · prototype

```
const FAvaVisibleArea & FAvaCameraZoomController::GetCachedZoomedVisibleArea() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850576)

<a id="sym-850941"></a>

## FAvaCameraZoomController::UpdateVisibleAreas

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 95 · prototype

```
void FAvaCameraZoomController::UpdateVisibleAreas()
```

[Разбор связанной реализации](symbols-0851.md#sym-850577)

<a id="sym-850942"></a>

## FAvaCameraZoomController::ZoomIn_Internal

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 112 · prototype

```
void FAvaCameraZoomController::ZoomIn_Internal()
```

[Разбор связанной реализации](symbols-0851.md#sym-850569)

<a id="sym-850943"></a>

## FAvaCameraZoomController::ZoomOut_Internal

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 113 · prototype

```
void FAvaCameraZoomController::ZoomOut_Internal()
```

[Разбор связанной реализации](symbols-0851.md#sym-850570)

<a id="sym-850944"></a>

## FAvaCameraZoomController::InvalidateViewport

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaCameraZoomController.h, строка 115 · prototype

```
void FAvaCameraZoomController::InvalidateViewport()
```

[Разбор связанной реализации](symbols-0851.md#sym-850571)

<a id="sym-850945"></a>

## FAvaChildTransformLockOperation::FAvaChildTransformLockOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaChildTransformLockOperation.h, строка 24 · prototype

```
FAvaChildTransformLockOperation::FAvaChildTransformLockOperation(TSharedRef<IAvaViewportClient> InAvaViewportClient)
```

[Разбор связанной реализации](symbols-0851.md#sym-850578)

<a id="sym-850946"></a>

## FAvaChildTransformLockOperation::Save

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaChildTransformLockOperation.h, строка 26 · prototype

```
void FAvaChildTransformLockOperation::Save()
```

[Разбор связанной реализации](symbols-0851.md#sym-850579)

<a id="sym-850947"></a>

## FAvaChildTransformLockOperation::Restore

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaChildTransformLockOperation.h, строка 28 · prototype

```
void FAvaChildTransformLockOperation::Restore()
```

[Разбор связанной реализации](symbols-0851.md#sym-850580)

<a id="sym-850948"></a>

## FAvaChildTransformLockOperation::AttemptModifyOnLockedActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaChildTransformLockOperation.h, строка 37 · prototype

```
void FAvaChildTransformLockOperation::AttemptModifyOnLockedActors()
```

[Разбор связанной реализации](symbols-0851.md#sym-850581)

<a id="sym-850949"></a>

## FAvaDragOperation::FAvaDragOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaDragOperation.h, строка 18 · prototype

```
FAvaDragOperation::FAvaDragOperation(TSharedRef<IAvaViewportClient> InAvaViewportClient,bool bInAllowSnapToChildren)
```

[Разбор связанной реализации](symbols-0851.md#sym-850582)

<a id="sym-850950"></a>

## FAvaDragOperation::~FAvaDragOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaDragOperation.h, строка 19 · prototype

```
FAvaDragOperation::~FAvaDragOperation()
```

[Разбор связанной реализации](symbols-0851.md#sym-850583)

<a id="sym-850951"></a>

## FAvaDragOperation::PreMouseUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaDragOperation.h, строка 22 · prototype

```
void FAvaDragOperation::PreMouseUpdate()
```

[Разбор связанной реализации](symbols-0851.md#sym-850585)

Комментарий исходника

```
Restore position of actors so they can be accurately dragged.
```

<a id="sym-850952"></a>

## FAvaDragOperation::PostMouseUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaDragOperation.h, строка 25 · prototype

```
void FAvaDragOperation::PostMouseUpdate()
```

[Разбор связанной реализации](symbols-0851.md#sym-850586)

Комментарий исходника

```
Snap actors in their post-drag position.
```

<a id="sym-850953"></a>

## FAvaDragOperation::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaDragOperation.h, строка 27 · function

```
bool FAvaDragOperation::IsValid() const
```

AST · строки 27–30

```
29 Возвращает bValid
```

<a id="sym-850954"></a>

## FAvaDragOperation::Init

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaDragOperation.h, строка 47 · prototype

```
void FAvaDragOperation::Init(bool bInAllowSnapToChildren)
```

[Разбор связанной реализации](symbols-0851.md#sym-850584)

<a id="sym-850955"></a>

## FAvaDragOperation::Cleanup

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaDragOperation.h, строка 48 · prototype

```
void FAvaDragOperation::Cleanup()
```

[Разбор связанной реализации](symbols-0851.md#sym-850587)

<a id="sym-850956"></a>

## FAvaIsolateActorsOperation::FAvaIsolateActorsOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaIsolateActorsOperation.h, строка 16 · prototype

```
FAvaIsolateActorsOperation::FAvaIsolateActorsOperation(TSharedRef<IAvaViewportClient> InAvaViewportClient)
```

[Разбор связанной реализации](symbols-0851.md#sym-850588)

<a id="sym-850957"></a>

## FAvaIsolateActorsOperation::GetIsolatedActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaIsolateActorsOperation.h, строка 18 · function

```
TConstArrayView<TWeakObjectPtr<AActor>> FAvaIsolateActorsOperation::GetIsolatedActors() const
```

AST · строки 18–18

```
18 Возвращает IsolatedActors
```

<a id="sym-850958"></a>

## FAvaIsolateActorsOperation::IsIsolatingActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaIsolateActorsOperation.h, строка 20 · function

```
bool FAvaIsolateActorsOperation::IsIsolatingActors() const
```

AST · строки 20–20

```
20 Возвращает !IsolatedActors.IsEmpty()
```

<a id="sym-850959"></a>

## FAvaIsolateActorsOperation::CanToggleIsolateActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaIsolateActorsOperation.h, строка 22 · prototype

```
bool FAvaIsolateActorsOperation::CanToggleIsolateActors() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850591)

<a id="sym-850960"></a>

## FAvaIsolateActorsOperation::ToggleIsolateActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaIsolateActorsOperation.h, строка 24 · prototype

```
void FAvaIsolateActorsOperation::ToggleIsolateActors()
```

[Разбор связанной реализации](symbols-0851.md#sym-850592)

<a id="sym-850961"></a>

## FAvaIsolateActorsOperation::IsolateActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaIsolateActorsOperation.h, строка 26 · prototype

```
void FAvaIsolateActorsOperation::IsolateActors()
```

[Разбор связанной реализации](symbols-0851.md#sym-850593)

<a id="sym-850962"></a>

## FAvaIsolateActorsOperation::UnisolateActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaIsolateActorsOperation.h, строка 28 · prototype

```
void FAvaIsolateActorsOperation::UnisolateActors()
```

[Разбор связанной реализации](symbols-0851.md#sym-850594)

<a id="sym-850963"></a>

## FAvaIsolateActorsOperation::AddIsolatedActorPrimitives

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaIsolateActorsOperation.h, строка 30 · prototype

```
void FAvaIsolateActorsOperation::AddIsolatedActorPrimitives(FSceneView * InSceneView)
```

[Разбор связанной реализации](symbols-0851.md#sym-850589)

<a id="sym-850964"></a>

## ENUM_CLASS_FLAGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaSnapDefs.h, строка 18 · prototype

```
ENUM_CLASS_FLAGS(EAvaViewportSnapState)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-850965"></a>

## FAvaSnapPointLink::FAvaSnapPointLink

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaSnapOperation.h, строка 26 · function

```
FAvaSnapPointLink::FAvaSnapPointLink(float InPosition,int32 InSnapIdx)
```

AST · строки 26–30

```
27 Инициализирует — : Position(InPosition) , SnapIdx(InSnapIdx)
29 Пустое тело функции.
```

<a id="sym-850966"></a>

## FAvaSnapPointLink::operator <

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaSnapOperation.h, строка 32 · function

```
bool FAvaSnapPointLink::operator <(const FAvaSnapPointLink & InOther) const
```

AST · строки 32–40

```
34 Если (FMath::IsNearlyEqual(Position, InOther.Position))
36   Возвращает SnapIdx < InOther.SnapIdx
39 Возвращает Position < InOther.Position
```

<a id="sym-850967"></a>

## FAvaSnapOperation::GenerateLocalSnapPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaSnapOperation.h, строка 49 · prototype

```
void FAvaSnapOperation::GenerateLocalSnapPoints(AActor * InActor,TArray<FAvaSnapPoint> & InOutSnapPoints)
```

[Разбор связанной реализации](symbols-0851.md#sym-850604)

Комментарий исходника

```
Generates snap points for the given actor
```

<a id="sym-850968"></a>

## FAvaSnapOperation::GenerateLocalSnapPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaSnapOperation.h, строка 52 · prototype

```
void FAvaSnapOperation::GenerateLocalSnapPoints(AActor * InActor,const FVector & InOrigin,const FVector & InBoxExtent,TArray<FAvaSnapPoint> & InOutSnapPoints)
```

[Разбор связанной реализации](symbols-0851.md#sym-850605)

Комментарий исходника

```
Generates snap points based on a box extent
```

<a id="sym-850969"></a>

## FAvaSnapOperation::GenerateLocalSnapPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaSnapOperation.h, строка 56 · prototype

```
void FAvaSnapOperation::GenerateLocalSnapPoints(UPrimitiveComponent * InComponent,TArray<FAvaSnapPoint> & InOutSnapPoints)
```

[Разбор связанной реализации](symbols-0851.md#sym-850606)

Комментарий исходника

```
Generates snap points for the given component
```

<a id="sym-850970"></a>

## FAvaSnapOperation::GenerateLocalSnapPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaSnapOperation.h, строка 59 · prototype

```
void FAvaSnapOperation::GenerateLocalSnapPoints(UPrimitiveComponent * InComponent,const FVector & InOrigin,const FVector & InBoxExtent,TArray<FAvaSnapPoint> & InOutSnapPoints)
```

[Разбор связанной реализации](symbols-0851.md#sym-850607)

Комментарий исходника

```
Generates snap points based on a box extent
```

<a id="sym-850971"></a>

## FAvaSnapOperation::GenerateBoundsSnapPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaSnapOperation.h, строка 63 · prototype

```
void FAvaSnapOperation::GenerateBoundsSnapPoints(const FVector & InOrigin,const FVector & InBoxExtent,TArray<FAvaSnapPoint> & InOutSnapPoints)
```

[Разбор связанной реализации](symbols-0851.md#sym-850608)

Комментарий исходника

```
Generates snap points based on a box extent with no actor reference
```

<a id="sym-850972"></a>

## FAvaSnapOperation::FAvaSnapOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaSnapOperation.h, строка 65 · prototype

```
FAvaSnapOperation::FAvaSnapOperation(FEditorViewportClient * InEditorViewportClient)
```

[Разбор связанной реализации](symbols-0851.md#sym-850602)

<a id="sym-850973"></a>

## FAvaSnapOperation::~FAvaSnapOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaSnapOperation.h, строка 66 · prototype

```
FAvaSnapOperation::~FAvaSnapOperation()
```

[Разбор связанной реализации](symbols-0851.md#sym-850603)

<a id="sym-850974"></a>

## FAvaSnapOperation::GetScreenSnapPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaSnapOperation.h, строка 68 · function

```
const TArray<FAvaSnapPoint> & FAvaSnapOperation::GetScreenSnapPoints() const
```

Границы Ctags · строки 68–71

```
70 Возвращает ScreenSnapPoints
```

<a id="sym-850975"></a>

## FAvaSnapOperation::SetScreenSnapPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaSnapOperation.h, строка 73 · function

```
void FAvaSnapOperation::SetScreenSnapPoints(const TArray<FAvaSnapPoint> & InSnapPoints)
```

Выполняет присваивание ScreenSnapPoints из InSnapPoints. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 73–76

```
75 Записывает в ScreenSnapPoints значение InSnapPoints
```

<a id="sym-850976"></a>

## FAvaSnapOperation::GetActorSnapPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaSnapOperation.h, строка 78 · function

```
const TArray<FAvaSnapPoint> & FAvaSnapOperation::GetActorSnapPoints() const
```

Границы Ctags · строки 78–81

```
80 Возвращает ActorSnapPoints
```

<a id="sym-850977"></a>

## FAvaSnapOperation::GenerateScreenSnapPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaSnapOperation.h, строка 84 · prototype

```
void FAvaSnapOperation::GenerateScreenSnapPoints()
```

[Разбор связанной реализации](symbols-0851.md#sym-850609)

Комментарий исходника

```
Adds screen- and guide-based snap points
```

<a id="sym-850978"></a>

## FAvaSnapOperation::GenerateComponentSnapPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaSnapOperation.h, строка 87 · prototype

```
void FAvaSnapOperation::GenerateComponentSnapPoints(const UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0851.md#sym-850610)

Комментарий исходника

```
Generates snap points, excluding the actor for the given Dynamic Mesh
```

<a id="sym-850979"></a>

## FAvaSnapOperation::GenerateActorSnapPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaSnapOperation.h, строка 90 · prototype

```
void FAvaSnapOperation::GenerateActorSnapPoints(const TConstArrayView<TWeakObjectPtr<AActor>> & InSelectedActors,const TConstArrayView<TWeakObjectPtr<AActor>> & InExcludedActors)
```

[Разбор связанной реализации](symbols-0851.md#sym-850611)

Комментарий исходника

```
Generates snap points, excluding the list of actors
```

<a id="sym-850980"></a>

## FAvaSnapOperation::AddActorSnapPoint

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaSnapOperation.h, строка 94 · prototype

```
void FAvaSnapOperation::AddActorSnapPoint(const FAvaSnapPoint & InSnapPoint)
```

[Разбор связанной реализации](symbols-0851.md#sym-850613)

Комментарий исходника

```
Adds a snap point for a shape to the list of shape snap points
```

<a id="sym-850981"></a>

## FAvaSnapOperation::FinaliseSnapPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaSnapOperation.h, строка 97 · prototype

```
void FAvaSnapOperation::FinaliseSnapPoints()
```

[Разбор связанной реализации](symbols-0851.md#sym-850612)

Комментарий исходника

```
Sorts snap point links
```

<a id="sym-850982"></a>

## FAvaSnapOperation::GetSelectionLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaSnapOperation.h, строка 99 · prototype

```
FVector FAvaSnapOperation::GetSelectionLocation() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850628)

<a id="sym-850983"></a>

## FAvaSnapOperation::GetDragOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaSnapOperation.h, строка 100 · prototype

```
FVector FAvaSnapOperation::GetDragOffset() const
```

[Разбор связанной реализации](symbols-0851.md#sym-850629)

<a id="sym-850984"></a>

## FAvaSnapOperation::GetScreenSnapPoint

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaSnapOperation.h, строка 102 · prototype

```
const FAvaSnapPoint * const FAvaSnapOperation::GetScreenSnapPoint(int32 InScreenSnapPointIdx) const
```

[Разбор связанной реализации](symbols-0851.md#sym-850623)

<a id="sym-850985"></a>

## FAvaSnapOperation::GetActorSnapPoint

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaSnapOperation.h, строка 103 · prototype

```
const FAvaSnapPoint * const FAvaSnapOperation::GetActorSnapPoint(int32 InActorSnapPointIdx) const
```

[Разбор связанной реализации](symbols-0851.md#sym-850624)

<a id="sym-850986"></a>

## FAvaSnapOperation::GetSnapPointByLink

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaSnapOperation.h, строка 104 · prototype

```
const FAvaSnapPoint * const FAvaSnapOperation::GetSnapPointByLink(int32 InSnapPointLinkIdx) const
```

[Разбор связанной реализации](symbols-0851.md#sym-850625)

<a id="sym-850987"></a>

## FAvaSnapOperation::SnapVectorComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaSnapOperation.h, строка 107 · prototype

```
bool FAvaSnapOperation::SnapVectorComponent(float & InOutComponent,const TArray<FAvaSnapPointLink> & InSnapPointLinks,float InViewportSize,int32 InScreenSnapPointCount,int32 & OutClosestSnapPointIdx,float & OutDistanceFromSnap)
```

[Разбор связанной реализации](symbols-0851.md#sym-850616)

Комментарий исходника

```
Returns true if we're snapped to a point. We may snap to the grid and not to a point. This returns false.
```

<a id="sym-850988"></a>

## FAvaSnapOperation::SnapX

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaSnapOperation.h, строка 110 · prototype

```
bool FAvaSnapOperation::SnapX(float & InOutComponent,float InViewportSize,int32 & OutClosestSnapPointIdx,float & OutDistanceFromSnap)
```

[Разбор связанной реализации](symbols-0851.md#sym-850614)

<a id="sym-850989"></a>

## FAvaSnapOperation::SnapY

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaSnapOperation.h, строка 111 · prototype

```
bool FAvaSnapOperation::SnapY(float & InOutComponent,float InViewportSize,int32 & OutClosestSnapPointIdx,float & OutDistanceFromSnap)
```

[Разбор связанной реализации](symbols-0851.md#sym-850615)

<a id="sym-850990"></a>

## FAvaSnapOperation::SnapScreenLocationX

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaSnapOperation.h, строка 113 · prototype

```
void FAvaSnapOperation::SnapScreenLocationX(float & InOutScreenLocation)
```

[Разбор связанной реализации](symbols-0851.md#sym-850619)

<a id="sym-850991"></a>

## FAvaSnapOperation::SnapScreenLocationY

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaSnapOperation.h, строка 114 · prototype

```
void FAvaSnapOperation::SnapScreenLocationY(float & InOutScreenLocation)
```

[Разбор связанной реализации](symbols-0851.md#sym-850620)

<a id="sym-850992"></a>

## FAvaSnapOperation::SnapDragLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaSnapOperation.h, строка 115 · prototype

```
bool FAvaSnapOperation::SnapDragLocation(const TArray<FAvaSnapPoint> & InDraggedActorSnapPoints,FVector & OutSnapOffset)
```

[Разбор связанной реализации](symbols-0851.md#sym-850622)

<a id="sym-850993"></a>

## FAvaSnapOperation::SnapScreenLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaSnapOperation.h, строка 117 · prototype

```
void FAvaSnapOperation::SnapScreenLocation(FVector2f & InOutScreenLocation)
```

[Разбор связанной реализации](symbols-0851.md#sym-850618)

<a id="sym-850994"></a>

## FAvaSnapOperation::SnapScreenLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaSnapOperation.h, строка 118 · prototype

```
void FAvaSnapOperation::SnapScreenLocation(FVector2f & InOutScreenLocation,bool bInSnapX,bool bInSnapY)
```

[Разбор связанной реализации](symbols-0851.md#sym-850617)

<a id="sym-850995"></a>

## FAvaSnapOperation::SnapLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaSnapOperation.h, строка 119 · prototype

```
bool FAvaSnapOperation::SnapLocation(FVector & Location)
```

[Разбор связанной реализации](symbols-0851.md#sym-850621)

<a id="sym-850996"></a>

## FAvaSnapOperation::WasSnappedToX

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaSnapOperation.h, строка 121 · function

```
bool FAvaSnapOperation::WasSnappedToX() const
```

AST · строки 121–124

```
123 Возвращает bSnappedToLinkX
```

<a id="sym-850997"></a>

## FAvaSnapOperation::SetSnappedToX

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaSnapOperation.h, строка 125 · prototype

```
void FAvaSnapOperation::SetSnappedToX(bool bInSnappedTo)
```

[Разбор связанной реализации](symbols-0851.md#sym-850626)

<a id="sym-850998"></a>

## FAvaSnapOperation::WasSnappedToY

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaSnapOperation.h, строка 127 · function

```
bool FAvaSnapOperation::WasSnappedToY() const
```

AST · строки 127–130

```
129 Возвращает bSnappedToLinkY
```

<a id="sym-850999"></a>

## FAvaSnapOperation::SetSnappedToY

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaSnapOperation.h, строка 131 · prototype

```
void FAvaSnapOperation::SetSnappedToY(bool bInSnappedTo)
```

[Разбор связанной реализации](symbols-0851.md#sym-850627)

<a id="sym-851000"></a>

## FAvaSnapOperation::WasSnappedTo

Plugins/VirtualProduction/Avalanche/Source/AvalancheViewport/Public/Interaction/AvaSnapOperation.h, строка 133 · function

```
bool FAvaSnapOperation::WasSnappedTo() const
```

AST · строки 133–136

```
135 Возвращает bSnappedToLinkX || bSnappedToLinkY
```

