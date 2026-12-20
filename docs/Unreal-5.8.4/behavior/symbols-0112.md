# Записи 111001–112000

[По модулям](README.md) · [Предыдущий том](symbols-0111.md) · [Следующий том](symbols-0113.md)

<a id="sym-111001"></a>

## SObjectTreeGraphEditor::FindGraphEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 23 · prototype

```
TSharedPtr<SObjectTreeGraphEditor> SObjectTreeGraphEditor::FindGraphEditor(UObjectTreeGraph * InGraph)
```

[Разбор связанной реализации](symbols-0110.md#sym-109754)

<a id="sym-111002"></a>

## SObjectTreeGraphEditor::OnBeginEditingGraph

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 24 · prototype

```
void SObjectTreeGraphEditor::OnBeginEditingGraph(UObjectTreeGraph * InGraph,TSharedRef<SObjectTreeGraphEditor> InGraphEditor)
```

[Разбор связанной реализации](symbols-0110.md#sym-109755)

<a id="sym-111003"></a>

## SObjectTreeGraphEditor::OnEndEditingGraph

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 25 · prototype

```
void SObjectTreeGraphEditor::OnEndEditingGraph(UObjectTreeGraph * InGraph,TSharedRef<SObjectTreeGraphEditor> InGraphEditor)
```

[Разбор связанной реализации](symbols-0110.md#sym-109756)

<a id="sym-111004"></a>

## SObjectTreeGraphEditor::SLATE_BEGIN_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 33 · function

```
SObjectTreeGraphEditor::SLATE_BEGIN_ARGS(SObjectTreeGraphEditor)
```

AST · строки 33–34

```
34 Пустое тело функции.
```

<a id="sym-111005"></a>

## SObjectTreeGraphEditor::SLATE_ARGUMENT

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 36 · prototype

```
SObjectTreeGraphEditor::SLATE_ARGUMENT(TSharedPtr<FUICommandList>,AdditionalCommands)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Any additional command mappings to use in the graph editor.
```

<a id="sym-111006"></a>

## SObjectTreeGraphEditor::~SObjectTreeGraphEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 52 · prototype

```
SObjectTreeGraphEditor::~SObjectTreeGraphEditor()
```

[Разбор связанной реализации](symbols-0110.md#sym-109758)

<a id="sym-111007"></a>

## SObjectTreeGraphEditor::RegisterEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 54 · prototype

```
void SObjectTreeGraphEditor::RegisterEditor()
```

[Разбор связанной реализации](symbols-0110.md#sym-109759)

<a id="sym-111008"></a>

## SObjectTreeGraphEditor::UnregisterEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 55 · prototype

```
void SObjectTreeGraphEditor::UnregisterEditor()
```

[Разбор связанной реализации](symbols-0110.md#sym-109760)

<a id="sym-111009"></a>

## SObjectTreeGraphEditor::JumpToNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 57 · prototype

```
void SObjectTreeGraphEditor::JumpToNode(UEdGraphNode * InNode,FName InPinName=NAME_None)
```

[Разбор связанной реализации](symbols-0110.md#sym-109762)

<a id="sym-111010"></a>

## SObjectTreeGraphEditor::FindAndJumpToObjectNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 58 · prototype

```
bool SObjectTreeGraphEditor::FindAndJumpToObjectNode(UObject * InObject,FName InPropertyName=NAME_None)
```

[Разбор связанной реализации](symbols-0110.md#sym-109763)

<a id="sym-111011"></a>

## SObjectTreeGraphEditor::ResyncDetailsView

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 60 · prototype

```
void SObjectTreeGraphEditor::ResyncDetailsView()
```

[Разбор связанной реализации](symbols-0110.md#sym-109764)

<a id="sym-111012"></a>

## SObjectTreeGraphEditor::GetGraphEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 62 · function

```
TSharedPtr<SGraphEditor> SObjectTreeGraphEditor::GetGraphEditor()
```

AST · строки 62–62

```
62 Возвращает GraphEditor
```

<a id="sym-111013"></a>

## SObjectTreeGraphEditor::OnDragOver

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 67 · prototype

```
FReply SObjectTreeGraphEditor::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0110.md#sym-109765)

Комментарий исходника

```
SWidget interface.
```

<a id="sym-111014"></a>

## SObjectTreeGraphEditor::OnDrop

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 68 · prototype

```
FReply SObjectTreeGraphEditor::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0110.md#sym-109766)

<a id="sym-111015"></a>

## SObjectTreeGraphEditor::PostUndo

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 71 · prototype

```
void SObjectTreeGraphEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0110.md#sym-109767)

Комментарий исходника

```
FEditorUndoClient interface.
```

<a id="sym-111016"></a>

## SObjectTreeGraphEditor::PostRedo

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 72 · prototype

```
void SObjectTreeGraphEditor::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0110.md#sym-109768)

<a id="sym-111017"></a>

## SObjectTreeGraphEditor::InitializeBuiltInCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 76 · prototype

```
void SObjectTreeGraphEditor::InitializeBuiltInCommands()
```

[Разбор связанной реализации](symbols-0110.md#sym-109761)

<a id="sym-111018"></a>

## SObjectTreeGraphEditor::OnGraphSelectionChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 78 · prototype

```
void SObjectTreeGraphEditor::OnGraphSelectionChanged(const FGraphPanelSelectionSet & SelectionSet)
```

[Разбор связанной реализации](symbols-0110.md#sym-109769)

<a id="sym-111019"></a>

## SObjectTreeGraphEditor::OnNodeTextCommitted

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 79 · prototype

```
void SObjectTreeGraphEditor::OnNodeTextCommitted(const FText & InText,ETextCommit::Type InCommitType,UEdGraphNode * InEditedNode)
```

[Разбор связанной реализации](symbols-0110.md#sym-109770)

<a id="sym-111020"></a>

## SObjectTreeGraphEditor::OnNodeDoubleClicked

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 80 · prototype

```
void SObjectTreeGraphEditor::OnNodeDoubleClicked(UEdGraphNode * InClickedNode)
```

[Разбор связанной реализации](symbols-0110.md#sym-109771)

<a id="sym-111021"></a>

## SObjectTreeGraphEditor::OnDoubleClicked

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 81 · prototype

```
void SObjectTreeGraphEditor::OnDoubleClicked()
```

[Разбор связанной реализации](symbols-0110.md#sym-109772)

<a id="sym-111022"></a>

## SObjectTreeGraphEditor::ExportNodesToText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 83 · prototype

```
FString SObjectTreeGraphEditor::ExportNodesToText(const FGraphPanelSelectionSet & Nodes,bool bOnlyCanDuplicateNodes,bool bOnlyCanDeleteNodes)
```

[Разбор связанной реализации](symbols-0110.md#sym-109773)

<a id="sym-111023"></a>

## SObjectTreeGraphEditor::ImportNodesFromText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 84 · prototype

```
void SObjectTreeGraphEditor::ImportNodesFromText(const FSlateCompatVector2f & Location,const FString & TextToImport)
```

[Разбор связанной реализации](symbols-0110.md#sym-109774)

<a id="sym-111024"></a>

## SObjectTreeGraphEditor::CanImportNodesFromText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 85 · prototype

```
bool SObjectTreeGraphEditor::CanImportNodesFromText(const FString & TextToImport)
```

[Разбор связанной реализации](symbols-0110.md#sym-109775)

<a id="sym-111025"></a>

## SObjectTreeGraphEditor::DeleteNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 86 · prototype

```
void SObjectTreeGraphEditor::DeleteNodes(TArrayView<UEdGraphNode * > NodesToDelete)
```

[Разбор связанной реализации](symbols-0110.md#sym-109776)

<a id="sym-111026"></a>

## SObjectTreeGraphEditor::SelectAllNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 88 · prototype

```
void SObjectTreeGraphEditor::SelectAllNodes()
```

[Разбор связанной реализации](symbols-0110.md#sym-109777)

<a id="sym-111027"></a>

## SObjectTreeGraphEditor::CanSelectAllNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 89 · prototype

```
bool SObjectTreeGraphEditor::CanSelectAllNodes()
```

[Разбор связанной реализации](symbols-0110.md#sym-109778)

<a id="sym-111028"></a>

## SObjectTreeGraphEditor::DeleteSelectedNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 91 · prototype

```
void SObjectTreeGraphEditor::DeleteSelectedNodes()
```

[Разбор связанной реализации](symbols-0110.md#sym-109779)

<a id="sym-111029"></a>

## SObjectTreeGraphEditor::CanDeleteSelectedNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 92 · prototype

```
bool SObjectTreeGraphEditor::CanDeleteSelectedNodes()
```

[Разбор связанной реализации](symbols-0110.md#sym-109780)

<a id="sym-111030"></a>

## SObjectTreeGraphEditor::CopySelectedNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 94 · prototype

```
void SObjectTreeGraphEditor::CopySelectedNodes()
```

[Разбор связанной реализации](symbols-0110.md#sym-109781)

<a id="sym-111031"></a>

## SObjectTreeGraphEditor::CanCopySelectedNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 95 · prototype

```
bool SObjectTreeGraphEditor::CanCopySelectedNodes()
```

[Разбор связанной реализации](symbols-0110.md#sym-109782)

<a id="sym-111032"></a>

## SObjectTreeGraphEditor::CutSelectedNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 97 · prototype

```
void SObjectTreeGraphEditor::CutSelectedNodes()
```

[Разбор связанной реализации](symbols-0110.md#sym-109783)

<a id="sym-111033"></a>

## SObjectTreeGraphEditor::CanCutSelectedNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 98 · prototype

```
bool SObjectTreeGraphEditor::CanCutSelectedNodes()
```

[Разбор связанной реализации](symbols-0110.md#sym-109784)

<a id="sym-111034"></a>

## SObjectTreeGraphEditor::PasteNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 100 · prototype

```
void SObjectTreeGraphEditor::PasteNodes()
```

[Разбор связанной реализации](symbols-0110.md#sym-109785)

<a id="sym-111035"></a>

## SObjectTreeGraphEditor::CanPasteNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 101 · prototype

```
bool SObjectTreeGraphEditor::CanPasteNodes()
```

[Разбор связанной реализации](symbols-0110.md#sym-109786)

<a id="sym-111036"></a>

## SObjectTreeGraphEditor::DuplicateNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 103 · prototype

```
void SObjectTreeGraphEditor::DuplicateNodes()
```

[Разбор связанной реализации](symbols-0110.md#sym-109787)

<a id="sym-111037"></a>

## SObjectTreeGraphEditor::CanDuplicateNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 104 · prototype

```
bool SObjectTreeGraphEditor::CanDuplicateNodes()
```

[Разбор связанной реализации](symbols-0110.md#sym-109788)

<a id="sym-111038"></a>

## SObjectTreeGraphEditor::OnRenameNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 106 · prototype

```
void SObjectTreeGraphEditor::OnRenameNode()
```

[Разбор связанной реализации](symbols-0110.md#sym-109789)

<a id="sym-111039"></a>

## SObjectTreeGraphEditor::CanRenameNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 107 · prototype

```
bool SObjectTreeGraphEditor::CanRenameNode()
```

[Разбор связанной реализации](symbols-0110.md#sym-109790)

<a id="sym-111040"></a>

## SObjectTreeGraphEditor::OnAlignTop

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 109 · prototype

```
void SObjectTreeGraphEditor::OnAlignTop()
```

[Разбор связанной реализации](symbols-0110.md#sym-109791)

<a id="sym-111041"></a>

## SObjectTreeGraphEditor::OnAlignMiddle

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 110 · prototype

```
void SObjectTreeGraphEditor::OnAlignMiddle()
```

[Разбор связанной реализации](symbols-0110.md#sym-109792)

<a id="sym-111042"></a>

## SObjectTreeGraphEditor::OnAlignBottom

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 111 · prototype

```
void SObjectTreeGraphEditor::OnAlignBottom()
```

[Разбор связанной реализации](symbols-0110.md#sym-109793)

<a id="sym-111043"></a>

## SObjectTreeGraphEditor::OnAlignLeft

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 112 · prototype

```
void SObjectTreeGraphEditor::OnAlignLeft()
```

[Разбор связанной реализации](symbols-0110.md#sym-109794)

<a id="sym-111044"></a>

## SObjectTreeGraphEditor::OnAlignCenter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 113 · prototype

```
void SObjectTreeGraphEditor::OnAlignCenter()
```

[Разбор связанной реализации](symbols-0110.md#sym-109795)

<a id="sym-111045"></a>

## SObjectTreeGraphEditor::OnAlignRight

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 114 · prototype

```
void SObjectTreeGraphEditor::OnAlignRight()
```

[Разбор связанной реализации](symbols-0110.md#sym-109796)

<a id="sym-111046"></a>

## SObjectTreeGraphEditor::OnStraightenConnections

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 116 · prototype

```
void SObjectTreeGraphEditor::OnStraightenConnections()
```

[Разбор связанной реализации](symbols-0110.md#sym-109797)

<a id="sym-111047"></a>

## SObjectTreeGraphEditor::OnDistributeNodesHorizontally

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 117 · prototype

```
void SObjectTreeGraphEditor::OnDistributeNodesHorizontally()
```

[Разбор связанной реализации](symbols-0110.md#sym-109798)

<a id="sym-111048"></a>

## SObjectTreeGraphEditor::OnDistributeNodesVertically

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 118 · prototype

```
void SObjectTreeGraphEditor::OnDistributeNodesVertically()
```

[Разбор связанной реализации](symbols-0110.md#sym-109799)

<a id="sym-111049"></a>

## SObjectTreeGraphEditor::OnInsertArrayItemPinBefore

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 120 · prototype

```
void SObjectTreeGraphEditor::OnInsertArrayItemPinBefore()
```

[Разбор связанной реализации](symbols-0110.md#sym-109800)

<a id="sym-111050"></a>

## SObjectTreeGraphEditor::OnInsertArrayItemPinAfter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 121 · prototype

```
void SObjectTreeGraphEditor::OnInsertArrayItemPinAfter()
```

[Разбор связанной реализации](symbols-0110.md#sym-109801)

<a id="sym-111051"></a>

## SObjectTreeGraphEditor::OnRemoveArrayItemPin

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphEditor.h, строка 122 · prototype

```
void SObjectTreeGraphEditor::OnRemoveArrayItemPin()
```

[Разбор связанной реализации](symbols-0110.md#sym-109802)

<a id="sym-111052"></a>

## SObjectTreeGraphNode::SLATE_BEGIN_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphNode.h, строка 19 · function

```
SObjectTreeGraphNode::SLATE_BEGIN_ARGS(SObjectTreeGraphNode)
```

AST · строки 19–21

```
20 Инициализирует — : _GraphNode(nullptr)
21 Пустое тело функции.
```

<a id="sym-111053"></a>

## SObjectTreeGraphNode::SLATE_ARGUMENT

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphNode.h, строка 22 · prototype

```
SObjectTreeGraphNode::SLATE_ARGUMENT(UObjectTreeGraphNode *,GraphNode)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-111054"></a>

## SObjectTreeGraphNode::GetObjectGraphNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphNode.h, строка 27 · function

```
UObjectTreeGraphNode * SObjectTreeGraphNode::GetObjectGraphNode() const
```

AST · строки 27–27

```
27 Возвращает ObjectGraphNode
```

<a id="sym-111055"></a>

## SObjectTreeGraphNode::GetShadowBrush

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphNode.h, строка 32 · prototype

```
const FSlateBrush * SObjectTreeGraphNode::GetShadowBrush(bool bSelected) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109805)

Комментарий исходника

```
SGraphNode interface.
```

<a id="sym-111056"></a>

## SObjectTreeGraphNode::CreateInputSideAddButton

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphNode.h, строка 33 · prototype

```
void SObjectTreeGraphNode::CreateInputSideAddButton(TSharedPtr<SVerticalBox> InputBox)
```

[Разбор связанной реализации](symbols-0110.md#sym-109806)

<a id="sym-111057"></a>

## SObjectTreeGraphNode::CreateOutputSideAddButton

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphNode.h, строка 34 · prototype

```
void SObjectTreeGraphNode::CreateOutputSideAddButton(TSharedPtr<SVerticalBox> OutputBox)
```

[Разбор связанной реализации](symbols-0110.md#sym-109807)

<a id="sym-111058"></a>

## SObjectTreeGraphNode::CreatePinWidget

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphNode.h, строка 35 · prototype

```
TSharedPtr<SGraphPin> SObjectTreeGraphNode::CreatePinWidget(UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0110.md#sym-109808)

<a id="sym-111059"></a>

## SObjectTreeGraphNode::AddPin

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphNode.h, строка 36 · prototype

```
void SObjectTreeGraphNode::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

[Разбор связанной реализации](symbols-0110.md#sym-109809)

<a id="sym-111060"></a>

## SObjectTreeGraphNode::SetDefaultTitleAreaWidget

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphNode.h, строка 37 · prototype

```
void SObjectTreeGraphNode::SetDefaultTitleAreaWidget(TSharedRef<SOverlay> DefaultTitleAreaWidget)
```

[Разбор связанной реализации](symbols-0110.md#sym-109810)

<a id="sym-111061"></a>

## SObjectTreeGraphNode::GetNodeBodyBrush

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphNode.h, строка 38 · prototype

```
const FSlateBrush * SObjectTreeGraphNode::GetNodeBodyBrush() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109811)

<a id="sym-111062"></a>

## SObjectTreeGraphNode::MoveTo

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphNode.h, строка 41 · prototype

```
void SObjectTreeGraphNode::MoveTo(const FSlateCompatVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty=true)
```

[Разбор связанной реализации](symbols-0110.md#sym-109804)

Комментарий исходника

```
SNodePanel::SNode interface.
```

<a id="sym-111063"></a>

## SObjectTreeGraphNode::MakeAllAddArrayPropertyPinButtons

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphNode.h, строка 45 · prototype

```
void SObjectTreeGraphNode::MakeAllAddArrayPropertyPinButtons(TSharedPtr<SVerticalBox> Box,EEdGraphPinDirection Direction)
```

[Разбор связанной реализации](symbols-0110.md#sym-109812)

<a id="sym-111064"></a>

## SObjectTreeGraphNode::MakeAddArrayPropertyPinButton

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphNode.h, строка 46 · prototype

```
TSharedRef<SWidget> SObjectTreeGraphNode::MakeAddArrayPropertyPinButton(FArrayProperty * ArrayProperty)
```

[Разбор связанной реализации](symbols-0110.md#sym-109813)

<a id="sym-111065"></a>

## SObjectTreeGraphNode::OnAddArrayPropertyPin

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphNode.h, строка 48 · prototype

```
FReply SObjectTreeGraphNode::OnAddArrayPropertyPin(FArrayProperty * ArrayProperty)
```

[Разбор связанной реализации](symbols-0110.md#sym-109814)

<a id="sym-111066"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphTitleBar.h, строка 17 · prototype

```
DECLARE_DELEGATE_OneParam(FObjectTreeGraphEvent,UEdGraph *)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FObjectTreeGraphEvent,UEdGraph *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-111067"></a>

## SObjectTreeGraphTitleBar::SLATE_BEGIN_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphTitleBar.h, строка 30 · function

```
SObjectTreeGraphTitleBar::SLATE_BEGIN_ARGS(SObjectTreeGraphTitleBar)
```

AST · строки 30–32

```
31 Инициализирует — : _Graph(nullptr)
32 Пустое тело функции.
```

<a id="sym-111068"></a>

## SObjectTreeGraphTitleBar::SLATE_ATTRIBUTE

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphTitleBar.h, строка 33 · prototype

```
SObjectTreeGraphTitleBar::SLATE_ATTRIBUTE(FText,TitleText)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-111069"></a>

## SObjectTreeGraphTitleBar::GenerateGraphInfoRow

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphTitleBar.h, строка 44 · prototype

```
TSharedRef<ITableRow> SObjectTreeGraphTitleBar::GenerateGraphInfoRow(TSharedPtr<FObjectTreeGraphInfo> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0110.md#sym-109816)

<a id="sym-111070"></a>

## SObjectTreeGraphTitleBar::OnBreadcrumbClickedImpl

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphTitleBar.h, строка 46 · prototype

```
void SObjectTreeGraphTitleBar::OnBreadcrumbClickedImpl(UEdGraph * const & Item)
```

[Разбор связанной реализации](symbols-0110.md#sym-109817)

<a id="sym-111071"></a>

## SObjectTreeGraphTitleBar::RebuildBreadcrumbTrail

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphTitleBar.h, строка 47 · prototype

```
void SObjectTreeGraphTitleBar::RebuildBreadcrumbTrail()
```

[Разбор связанной реализации](symbols-0110.md#sym-109818)

<a id="sym-111072"></a>

## SObjectTreeGraphTitleBar::GetTitleForOneCrumb

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphTitleBar.h, строка 48 · prototype

```
FText SObjectTreeGraphTitleBar::GetTitleForOneCrumb(const UEdGraph * BaseGraph,const UEdGraph * CurGraph)
```

[Разбор связанной реализации](symbols-0110.md#sym-109819)

<a id="sym-111073"></a>

## SObjectTreeGraphToolboxEntry::SLATE_BEGIN_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphToolbox.h, строка 25 · function

```
SObjectTreeGraphToolboxEntry::SLATE_BEGIN_ARGS(SObjectTreeGraphToolboxEntry)
```

AST · строки 25–28

```
26 Инициализирует — : _ObjectClass(nullptr) , _GraphConfig(nullptr)
28 Пустое тело функции.
```

<a id="sym-111074"></a>

## SObjectTreeGraphToolboxEntry::SLATE_ARGUMENT

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphToolbox.h, строка 30 · prototype

```
SObjectTreeGraphToolboxEntry::SLATE_ARGUMENT(UClass *,ObjectClass)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The object class represented by this entry.
```

<a id="sym-111075"></a>

## SObjectTreeGraphToolboxEntry::GetObjectClass

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphToolbox.h, строка 39 · function

```
UClass * SObjectTreeGraphToolboxEntry::GetObjectClass() const
```

AST · строки 39–39

```
39 Возвращает ObjectClass
```

<a id="sym-111076"></a>

## SObjectTreeGraphToolboxEntry::OnMouseButtonDown

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphToolbox.h, строка 43 · prototype

```
FReply SObjectTreeGraphToolboxEntry::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0110.md#sym-109821)

<a id="sym-111077"></a>

## SObjectTreeGraphToolboxEntry::OnMouseButtonUp

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphToolbox.h, строка 44 · prototype

```
FReply SObjectTreeGraphToolboxEntry::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0110.md#sym-109822)

<a id="sym-111078"></a>

## SObjectTreeGraphToolboxEntry::OnDragDetected

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphToolbox.h, строка 45 · prototype

```
FReply SObjectTreeGraphToolboxEntry::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0110.md#sym-109823)

<a id="sym-111079"></a>

## SObjectTreeGraphToolboxEntry::GetBorder

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphToolbox.h, строка 47 · prototype

```
const FSlateBrush * SObjectTreeGraphToolboxEntry::GetBorder() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109824)

<a id="sym-111080"></a>

## SObjectTreeGraphToolbox::SLATE_BEGIN_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphToolbox.h, строка 69 · function

```
SObjectTreeGraphToolbox::SLATE_BEGIN_ARGS(SObjectTreeGraphToolbox)
```

AST · строки 69–70

```
70 Пустое тело функции.
```

<a id="sym-111081"></a>

## SObjectTreeGraphToolbox::SLATE_ARGUMENT

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphToolbox.h, строка 71 · prototype

```
SObjectTreeGraphToolbox::SLATE_ARGUMENT(FObjectTreeGraphConfig,GraphConfig)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-111082"></a>

## SObjectTreeGraphToolbox::SetGraphConfig

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphToolbox.h, строка 80 · prototype

```
void SObjectTreeGraphToolbox::SetGraphConfig(const FObjectTreeGraphConfig & InGraphConfig)
```

[Разбор связанной реализации](symbols-0110.md#sym-109827)

Комментарий исходника

```
Updates the toolbox to reflect the list of instantiable objects for
the given graph configuration.
```

<a id="sym-111083"></a>

## SObjectTreeGraphToolbox::Tick

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphToolbox.h, строка 85 · prototype

```
void SObjectTreeGraphToolbox::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0110.md#sym-109828)

Комментарий исходника

```
SWidget interface
```

<a id="sym-111084"></a>

## SObjectTreeGraphToolbox::GetEntryStrings

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphToolbox.h, строка 89 · prototype

```
void SObjectTreeGraphToolbox::GetEntryStrings(const UClass * InItem,TArray<FString> & OutStrings)
```

[Разбор связанной реализации](symbols-0110.md#sym-109826)

<a id="sym-111085"></a>

## SObjectTreeGraphToolbox::UpdateItemSource

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphToolbox.h, строка 91 · prototype

```
void SObjectTreeGraphToolbox::UpdateItemSource()
```

[Разбор связанной реализации](symbols-0110.md#sym-109829)

<a id="sym-111086"></a>

## SObjectTreeGraphToolbox::UpdateFilteredItemSource

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphToolbox.h, строка 92 · prototype

```
void SObjectTreeGraphToolbox::UpdateFilteredItemSource()
```

[Разбор связанной реализации](symbols-0110.md#sym-109831)

<a id="sym-111087"></a>

## SObjectTreeGraphToolbox::OnGenerateItemRow

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphToolbox.h, строка 94 · prototype

```
TSharedRef<ITableRow> SObjectTreeGraphToolbox::OnGenerateItemRow(UClass * Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0110.md#sym-109832)

<a id="sym-111088"></a>

## SObjectTreeGraphToolbox::OnSearchTextChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphToolbox.h, строка 96 · prototype

```
void SObjectTreeGraphToolbox::OnSearchTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0110.md#sym-109833)

<a id="sym-111089"></a>

## SObjectTreeGraphToolbox::OnSearchTextCommitted

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphToolbox.h, строка 97 · prototype

```
void SObjectTreeGraphToolbox::OnSearchTextCommitted(const FText & InFilterText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0110.md#sym-109834)

<a id="sym-111090"></a>

## SObjectTreeGraphToolbox::GetHighlightText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Editors/SObjectTreeGraphToolbox.h, строка 98 · prototype

```
FText SObjectTreeGraphToolbox::GetHighlightText() const
```

[Разбор связанной реализации](symbols-0110.md#sym-109835)

<a id="sym-111091"></a>

## UGameplayCamerasEditorSettings::UGameplayCamerasEditorSettings

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/GameplayCamerasEditorSettings.h, строка 21 · prototype

```
UGameplayCamerasEditorSettings::UGameplayCamerasEditorSettings(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0110.md#sym-109981)

<a id="sym-111092"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/IGameplayCamerasEditorModule.h, строка 40 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TSharedPtr<UE::Cameras::FCameraDirectorAssetEditorMode>,FOnCreateCameraDirectorAssetEditorMode,UCameraAsset *)
```

Явное объявление · строки 40–40

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<UE::Cameras::FCameraDirectorAssetEditorMode>,FOnCreateCameraDirectorAssetEditorMode,UCameraAsset *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-111093"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/IGameplayCamerasEditorModule.h, строка 41 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<SWidget>,FOnCreateDebugCategoryPanel,const FString &)
```

Явное объявление · строки 41–41

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FOnCreateDebugCategoryPanel,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-111094"></a>

## IGameplayCamerasEditorModule::Get

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/IGameplayCamerasEditorModule.h, строка 53 · prototype

```
IGameplayCamerasEditorModule & IGameplayCamerasEditorModule::Get()
```

[Разбор связанной реализации](symbols-0110.md#sym-109930)

<a id="sym-111095"></a>

## IGameplayCamerasEditorModule::~IGameplayCamerasEditorModule

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/IGameplayCamerasEditorModule.h, строка 55 · prototype

```
IGameplayCamerasEditorModule::~IGameplayCamerasEditorModule()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-111096"></a>

## IGameplayCamerasEditorModule::CreateCameraAssetEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/IGameplayCamerasEditorModule.h, строка 62 · prototype

```
UCameraAssetEditor * IGameplayCamerasEditorModule::CreateCameraAssetEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UCameraAsset * CameraAsset)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-111097"></a>

## IGameplayCamerasEditorModule::CreateCameraRigEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/IGameplayCamerasEditorModule.h, строка 65 · prototype

```
UCameraRigAssetEditor * IGameplayCamerasEditorModule::CreateCameraRigEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UCameraRigAsset * CameraRig)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-111098"></a>

## IGameplayCamerasEditorModule::CreateCameraRigProxyEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/IGameplayCamerasEditorModule.h, строка 68 · prototype

```
UCameraRigProxyAssetEditor * IGameplayCamerasEditorModule::CreateCameraRigProxyEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UCameraRigProxyAsset * CameraRigProxy)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-111099"></a>

## IGameplayCamerasEditorModule::CreateCameraShakeEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/IGameplayCamerasEditorModule.h, строка 71 · prototype

```
UCameraShakeAssetEditor * IGameplayCamerasEditorModule::CreateCameraShakeEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UCameraShakeAsset * CameraShake)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-111100"></a>

## IGameplayCamerasEditorModule::CreateCameraVariableCollectionEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/IGameplayCamerasEditorModule.h, строка 74 · prototype

```
UCameraVariableCollectionEditor * IGameplayCamerasEditorModule::CreateCameraVariableCollectionEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UCameraVariableCollection * VariableCollection)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-111101"></a>

## IGameplayCamerasEditorModule::CreateCameraVariablePicker

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/IGameplayCamerasEditorModule.h, строка 77 · prototype

```
TSharedRef<SWidget> IGameplayCamerasEditorModule::CreateCameraVariablePicker(const FCameraVariablePickerConfig & InPickerConfig)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-111102"></a>

## IGameplayCamerasEditorModule::RegisterCameraDirectorEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/IGameplayCamerasEditorModule.h, строка 82 · prototype

```
FDelegateHandle IGameplayCamerasEditorModule::RegisterCameraDirectorEditor(FOnCreateCameraDirectorAssetEditorMode InOnCreateEditor)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-111103"></a>

## IGameplayCamerasEditorModule::GetCameraDirectorEditorCreators

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/IGameplayCamerasEditorModule.h, строка 84 · prototype

```
TArrayView<const FOnCreateCameraDirectorAssetEditorMode> IGameplayCamerasEditorModule::GetCameraDirectorEditorCreators() const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-111104"></a>

## IGameplayCamerasEditorModule::UnregisterCameraDirectorEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/IGameplayCamerasEditorModule.h, строка 86 · prototype

```
void IGameplayCamerasEditorModule::UnregisterCameraDirectorEditor(FDelegateHandle InHandle)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-111105"></a>

## IGameplayCamerasEditorModule::RegisterDebugCategory

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/IGameplayCamerasEditorModule.h, строка 93 · prototype

```
void IGameplayCamerasEditorModule::RegisterDebugCategory(const UE::Cameras::FCameraDebugCategoryInfo & InCategoryInfo)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-111106"></a>

## IGameplayCamerasEditorModule::GetRegisteredDebugCategories

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/IGameplayCamerasEditorModule.h, строка 95 · prototype

```
void IGameplayCamerasEditorModule::GetRegisteredDebugCategories(TArray<UE::Cameras::FCameraDebugCategoryInfo> & OutCategoryInfos)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-111107"></a>

## IGameplayCamerasEditorModule::UnregisterDebugCategory

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/IGameplayCamerasEditorModule.h, строка 97 · prototype

```
void IGameplayCamerasEditorModule::UnregisterDebugCategory(const FString & InCategoryName)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-111108"></a>

## IGameplayCamerasEditorModule::RegisterDebugCategoryPanel

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/IGameplayCamerasEditorModule.h, строка 100 · prototype

```
void IGameplayCamerasEditorModule::RegisterDebugCategoryPanel(const FString & InCategoryName,FOnCreateDebugCategoryPanel OnCreatePanel)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-111109"></a>

## IGameplayCamerasEditorModule::CreateDebugCategoryPanel

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/IGameplayCamerasEditorModule.h, строка 102 · prototype

```
TSharedPtr<SWidget> IGameplayCamerasEditorModule::CreateDebugCategoryPanel(const FString & InCategoryName)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-111110"></a>

## IGameplayCamerasEditorModule::UnregisterDebugCategoryPanel

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/IGameplayCamerasEditorModule.h, строка 104 · prototype

```
void IGameplayCamerasEditorModule::UnregisterDebugCategoryPanel(const FString & InCategoryName)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-111111"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/IGameplayCamerasEditorModule.h, строка 107 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCameraSystemEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-111112"></a>

## UE::Cameras::IGameplayCamerasFamily::~IGameplayCamerasFamily

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/IGameplayCamerasFamily.h, строка 18 · prototype

```
UE::Cameras::IGameplayCamerasFamily::~IGameplayCamerasFamily()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-111113"></a>

## UE::Cameras::IGameplayCamerasFamily::GetRootAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/IGameplayCamerasFamily.h, строка 20 · prototype

```
UObject * UE::Cameras::IGameplayCamerasFamily::GetRootAsset() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-111114"></a>

## UE::Cameras::IGameplayCamerasFamily::GetAssetTypes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/IGameplayCamerasFamily.h, строка 22 · prototype

```
void UE::Cameras::IGameplayCamerasFamily::GetAssetTypes(TArray<UClass * > & OutAssetTypes) const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-111115"></a>

## UE::Cameras::IGameplayCamerasFamily::FindAssetsOfType

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/IGameplayCamerasFamily.h, строка 24 · prototype

```
void UE::Cameras::IGameplayCamerasFamily::FindAssetsOfType(UClass * InAssetType,TArray<FAssetData> & OutAssets) const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-111116"></a>

## UE::Cameras::IGameplayCamerasFamily::GetAssetTypeTooltip

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/IGameplayCamerasFamily.h, строка 26 · prototype

```
FText UE::Cameras::IGameplayCamerasFamily::GetAssetTypeTooltip(UClass * InAssetType) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-111117"></a>

## UE::Cameras::IGameplayCamerasFamily::GetAssetIcon

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/IGameplayCamerasFamily.h, строка 28 · prototype

```
const FSlateBrush * UE::Cameras::IGameplayCamerasFamily::GetAssetIcon(UClass * InAssetType) const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-111118"></a>

## UE::Cameras::IGameplayCamerasFamily::GetAssetTint

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/IGameplayCamerasFamily.h, строка 30 · prototype

```
FSlateColor UE::Cameras::IGameplayCamerasFamily::GetAssetTint(UClass * InAssetType) const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-111119"></a>

## UE::Cameras::IGameplayCamerasFamily::CreateFamily

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/IGameplayCamerasFamily.h, строка 34 · prototype

```
TSharedPtr<IGameplayCamerasFamily> UE::Cameras::IGameplayCamerasFamily::CreateFamily(UObject * InAsset)
```

[Разбор связанной реализации](symbols-0111.md#sym-110028)

<a id="sym-111120"></a>

## UE::Cameras::FAssetEditorMode::FAssetEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/AssetEditorMode.h, строка 49 · prototype

```
UE::Cameras::FAssetEditorMode::FAssetEditorMode()
```

[Разбор связанной реализации](symbols-0111.md#sym-110097)

<a id="sym-111121"></a>

## UE::Cameras::FAssetEditorMode::FAssetEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/AssetEditorMode.h, строка 50 · prototype

```
UE::Cameras::FAssetEditorMode::FAssetEditorMode(FName InModeName)
```

[Разбор связанной реализации](symbols-0111.md#sym-110098)

<a id="sym-111122"></a>

## UE::Cameras::FAssetEditorMode::~FAssetEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/AssetEditorMode.h, строка 51 · prototype

```
UE::Cameras::FAssetEditorMode::~FAssetEditorMode()
```

[Разбор связанной реализации](symbols-0111.md#sym-110099)

<a id="sym-111123"></a>

## UE::Cameras::FAssetEditorMode::ActivateMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/AssetEditorMode.h, строка 53 · prototype

```
void UE::Cameras::FAssetEditorMode::ActivateMode(const FAssetEditorModeActivateParams & InParams)
```

[Разбор связанной реализации](symbols-0111.md#sym-110100)

<a id="sym-111124"></a>

## UE::Cameras::FAssetEditorMode::DeactivateMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/AssetEditorMode.h, строка 54 · prototype

```
void UE::Cameras::FAssetEditorMode::DeactivateMode(const FAssetEditorModeDeactivateParams & InParams)
```

[Разбор связанной реализации](symbols-0111.md#sym-110102)

<a id="sym-111125"></a>

## UE::Cameras::FAssetEditorMode::GetModeName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/AssetEditorMode.h, строка 56 · function

```
FName UE::Cameras::FAssetEditorMode::GetModeName() const
```

AST · строки 56–56

```
56 Возвращает ModeName
```

<a id="sym-111126"></a>

## UE::Cameras::FAssetEditorMode::GetDefaultLayout

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/AssetEditorMode.h, строка 57 · function

```
TSharedPtr<FTabManager::FLayout> UE::Cameras::FAssetEditorMode::GetDefaultLayout() const
```

AST · строки 57–57

```
57 Возвращает DefaultLayout
```

<a id="sym-111127"></a>

## UE::Cameras::FAssetEditorMode::GetToolbarExtender

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/AssetEditorMode.h, строка 58 · function

```
TSharedPtr<FExtender> UE::Cameras::FAssetEditorMode::GetToolbarExtender() const
```

AST · строки 58–58

```
58 Возвращает ToolbarExtender
```

<a id="sym-111128"></a>

## UE::Cameras::FAssetEditorMode::GetLayoutExtender

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/AssetEditorMode.h, строка 59 · function

```
TSharedPtr<FLayoutExtender> UE::Cameras::FAssetEditorMode::GetLayoutExtender() const
```

AST · строки 59–59

```
59 Возвращает LayoutExtender
```

<a id="sym-111129"></a>

## UE::Cameras::FAssetEditorMode::InitToolMenuContext

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/AssetEditorMode.h, строка 61 · prototype

```
void UE::Cameras::FAssetEditorMode::InitToolMenuContext(FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-0111.md#sym-110101)

<a id="sym-111130"></a>

## UE::Cameras::FAssetEditorMode::OnActivateMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/AssetEditorMode.h, строка 65 · function

```
void UE::Cameras::FAssetEditorMode::OnActivateMode(const FAssetEditorModeActivateParams & InParams)
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-111131"></a>

## UE::Cameras::FAssetEditorMode::OnInitToolMenuContext

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/AssetEditorMode.h, строка 66 · function

```
void UE::Cameras::FAssetEditorMode::OnInitToolMenuContext(FToolMenuContext & MenuContext)
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-111132"></a>

## UE::Cameras::FAssetEditorMode::OnDeactivateMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/AssetEditorMode.h, строка 67 · function

```
void UE::Cameras::FAssetEditorMode::OnDeactivateMode(const FAssetEditorModeDeactivateParams & InParams)
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-111133"></a>

## UE::Cameras::FAssetEditorModeManagerToolkit::FAssetEditorModeManagerToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/AssetEditorModeManagerToolkit.h, строка 27 · prototype

```
UE::Cameras::FAssetEditorModeManagerToolkit::FAssetEditorModeManagerToolkit(UAssetEditor * InOwningAssetEditor)
```

[Разбор связанной реализации](symbols-0111.md#sym-110103)

<a id="sym-111134"></a>

## UE::Cameras::FAssetEditorModeManagerToolkit::~FAssetEditorModeManagerToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/AssetEditorModeManagerToolkit.h, строка 28 · prototype

```
UE::Cameras::FAssetEditorModeManagerToolkit::~FAssetEditorModeManagerToolkit()
```

[Разбор связанной реализации](symbols-0111.md#sym-110104)

<a id="sym-111135"></a>

## UE::Cameras::FAssetEditorModeManagerToolkit::InitToolMenuContext

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/AssetEditorModeManagerToolkit.h, строка 33 · prototype

```
void UE::Cameras::FAssetEditorModeManagerToolkit::InitToolMenuContext(FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-0111.md#sym-110105)

Комментарий исходника

```
FBaseAssetToolkit interface
```

<a id="sym-111136"></a>

## UE::Cameras::FAssetEditorModeManagerToolkit::OnEditorToolkitModeActivated

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/AssetEditorModeManagerToolkit.h, строка 36 · function

```
void UE::Cameras::FAssetEditorModeManagerToolkit::OnEditorToolkitModeActivated()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-111137"></a>

## UE::Cameras::FAssetEditorModeManagerToolkit::AddEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/AssetEditorModeManagerToolkit.h, строка 40 · prototype

```
void UE::Cameras::FAssetEditorModeManagerToolkit::AddEditorMode(TSharedRef<FAssetEditorMode> InMode)
```

[Разбор связанной реализации](symbols-0111.md#sym-110106)

<a id="sym-111138"></a>

## UE::Cameras::FAssetEditorModeManagerToolkit::RemoveEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/AssetEditorModeManagerToolkit.h, строка 41 · prototype

```
void UE::Cameras::FAssetEditorModeManagerToolkit::RemoveEditorMode(TSharedRef<FAssetEditorMode> InMode)
```

[Разбор связанной реализации](symbols-0111.md#sym-110107)

<a id="sym-111139"></a>

## UE::Cameras::FAssetEditorModeManagerToolkit::RemoveEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/AssetEditorModeManagerToolkit.h, строка 42 · prototype

```
void UE::Cameras::FAssetEditorModeManagerToolkit::RemoveEditorMode(FName InModeName)
```

[Разбор связанной реализации](symbols-0111.md#sym-110108)

<a id="sym-111140"></a>

## UE::Cameras::FAssetEditorModeManagerToolkit::GetEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/AssetEditorModeManagerToolkit.h, строка 44 · prototype

```
TSharedPtr<FAssetEditorMode> UE::Cameras::FAssetEditorModeManagerToolkit::GetEditorMode(FName InModeName) const
```

[Разбор связанной реализации](symbols-0111.md#sym-110110)

<a id="sym-111141"></a>

## UE::Cameras::FAssetEditorModeManagerToolkit::GetEditorModes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/AssetEditorModeManagerToolkit.h, строка 45 · prototype

```
void UE::Cameras::FAssetEditorModeManagerToolkit::GetEditorModes(TArray<TSharedPtr<FAssetEditorMode>> & OutModes) const
```

[Разбор связанной реализации](symbols-0111.md#sym-110109)

<a id="sym-111142"></a>

## UE::Cameras::FAssetEditorModeManagerToolkit::SetEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/AssetEditorModeManagerToolkit.h, строка 47 · prototype

```
void UE::Cameras::FAssetEditorModeManagerToolkit::SetEditorMode(FName InModeName)
```

[Разбор связанной реализации](symbols-0111.md#sym-110111)

<a id="sym-111143"></a>

## UE::Cameras::FAssetEditorModeManagerToolkit::CanSetEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/AssetEditorModeManagerToolkit.h, строка 48 · prototype

```
bool UE::Cameras::FAssetEditorModeManagerToolkit::CanSetEditorMode(FName InModeName) const
```

[Разбор связанной реализации](symbols-0111.md#sym-110112)

<a id="sym-111144"></a>

## UE::Cameras::FAssetEditorModeManagerToolkit::IsEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/AssetEditorModeManagerToolkit.h, строка 49 · prototype

```
bool UE::Cameras::FAssetEditorModeManagerToolkit::IsEditorMode(FName InModeName) const
```

[Разбор связанной реализации](symbols-0111.md#sym-110113)

<a id="sym-111145"></a>

## UE::Cameras::FAssetEditorModeManagerToolkit::GetCurrentEditorModeName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/AssetEditorModeManagerToolkit.h, строка 50 · prototype

```
FName UE::Cameras::FAssetEditorModeManagerToolkit::GetCurrentEditorModeName() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110114)

<a id="sym-111146"></a>

## UE::Cameras::FAssetEditorModeManagerToolkit::GetTypedEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/AssetEditorModeManagerToolkit.h, строка 53 · function

```
TSharedPtr<EditorModeClass> UE::Cameras::FAssetEditorModeManagerToolkit::GetTypedEditorMode(FName InModeName) const
```

AST · строки 53–56

```
55 Возвращает StaticCastSharedPtr<EditorModeClass>(GetEditorMode(InModeName))
```

<a id="sym-111147"></a>

## UE::Cameras::FBlueprintCameraDirectorAssetEditorMode::CreateInstance

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/BlueprintCameraDirectorAssetEditorMode.h, строка 17 · prototype

```
TSharedPtr<FCameraDirectorAssetEditorMode> UE::Cameras::FBlueprintCameraDirectorAssetEditorMode::CreateInstance(UCameraAsset * InCameraAsset)
```

[Разбор связанной реализации](symbols-0111.md#sym-110115)

<a id="sym-111148"></a>

## UE::Cameras::FBlueprintCameraDirectorAssetEditorMode::FBlueprintCameraDirectorAssetEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/BlueprintCameraDirectorAssetEditorMode.h, строка 19 · prototype

```
UE::Cameras::FBlueprintCameraDirectorAssetEditorMode::FBlueprintCameraDirectorAssetEditorMode(UCameraAsset * InCameraAsset)
```

[Разбор связанной реализации](symbols-0111.md#sym-110116)

<a id="sym-111149"></a>

## UE::Cameras::FBuildButtonToolkit::FBuildButtonToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/BuildButtonToolkit.h, строка 25 · prototype

```
UE::Cameras::FBuildButtonToolkit::FBuildButtonToolkit()
```

[Разбор связанной реализации](symbols-0111.md#sym-110117)

<a id="sym-111150"></a>

## UE::Cameras::FBuildButtonToolkit::FBuildButtonToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/BuildButtonToolkit.h, строка 26 · prototype

```
UE::Cameras::FBuildButtonToolkit::FBuildButtonToolkit(TScriptInterface<IHasCameraBuildStatus> InTarget)
```

[Разбор связанной реализации](symbols-0111.md#sym-110118)

<a id="sym-111151"></a>

## UE::Cameras::FBuildButtonToolkit::SetTarget

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/BuildButtonToolkit.h, строка 28 · prototype

```
void UE::Cameras::FBuildButtonToolkit::SetTarget(TScriptInterface<IHasCameraBuildStatus> InTarget)
```

[Разбор связанной реализации](symbols-0111.md#sym-110119)

<a id="sym-111152"></a>

## UE::Cameras::FBuildButtonToolkit::MakeToolbarButton

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/BuildButtonToolkit.h, строка 30 · prototype

```
FToolMenuEntry UE::Cameras::FBuildButtonToolkit::MakeToolbarButton(TSharedPtr<FUICommandInfo> InCommand)
```

[Разбор связанной реализации](symbols-0111.md#sym-110120)

<a id="sym-111153"></a>

## UE::Cameras::FBuildButtonToolkit::GetBuildButtonIcon

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/BuildButtonToolkit.h, строка 34 · prototype

```
FSlateIcon UE::Cameras::FBuildButtonToolkit::GetBuildButtonIcon() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110121)

<a id="sym-111154"></a>

## UE::Cameras::FBuildButtonToolkit::GetBuildButtonTooltip

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/BuildButtonToolkit.h, строка 35 · prototype

```
FText UE::Cameras::FBuildButtonToolkit::GetBuildButtonTooltip() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110122)

<a id="sym-111155"></a>

## UE::Cameras::FCameraAssetEditorToolkit::FCameraAssetEditorToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraAssetEditorToolkit.h, строка 41 · prototype

```
UE::Cameras::FCameraAssetEditorToolkit::FCameraAssetEditorToolkit(UCameraAssetEditor * InOwningAssetEditor)
```

[Разбор связанной реализации](symbols-0111.md#sym-110123)

<a id="sym-111156"></a>

## UE::Cameras::FCameraAssetEditorToolkit::~FCameraAssetEditorToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraAssetEditorToolkit.h, строка 42 · prototype

```
UE::Cameras::FCameraAssetEditorToolkit::~FCameraAssetEditorToolkit()
```

[Разбор связанной реализации](symbols-0111.md#sym-110124)

<a id="sym-111157"></a>

## UE::Cameras::FCameraAssetEditorToolkit::GetCameraAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraAssetEditorToolkit.h, строка 44 · function

```
UCameraAsset * UE::Cameras::FCameraAssetEditorToolkit::GetCameraAsset() const
```

AST · строки 44–44

```
44 Возвращает CameraAsset
```

<a id="sym-111158"></a>

## UE::Cameras::FCameraAssetEditorToolkit::RegisterTabSpawners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraAssetEditorToolkit.h, строка 49 · prototype

```
void UE::Cameras::FCameraAssetEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0111.md#sym-110127)

Комментарий исходника

```
FBaseAssetToolkit interface
```

<a id="sym-111159"></a>

## UE::Cameras::FCameraAssetEditorToolkit::UnregisterTabSpawners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraAssetEditorToolkit.h, строка 50 · prototype

```
void UE::Cameras::FCameraAssetEditorToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0111.md#sym-110131)

<a id="sym-111160"></a>

## UE::Cameras::FCameraAssetEditorToolkit::CreateWidgets

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraAssetEditorToolkit.h, строка 51 · prototype

```
void UE::Cameras::FCameraAssetEditorToolkit::CreateWidgets()
```

[Разбор связанной реализации](symbols-0111.md#sym-110132)

<a id="sym-111161"></a>

## UE::Cameras::FCameraAssetEditorToolkit::RegisterToolbar

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraAssetEditorToolkit.h, строка 52 · prototype

```
void UE::Cameras::FCameraAssetEditorToolkit::RegisterToolbar()
```

[Разбор связанной реализации](symbols-0111.md#sym-110133)

<a id="sym-111162"></a>

## UE::Cameras::FCameraAssetEditorToolkit::InitToolMenuContext

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraAssetEditorToolkit.h, строка 53 · prototype

```
void UE::Cameras::FCameraAssetEditorToolkit::InitToolMenuContext(FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-0111.md#sym-110136)

<a id="sym-111163"></a>

## UE::Cameras::FCameraAssetEditorToolkit::PostInitAssetEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraAssetEditorToolkit.h, строка 54 · prototype

```
void UE::Cameras::FCameraAssetEditorToolkit::PostInitAssetEditor()
```

[Разбор связанной реализации](symbols-0111.md#sym-110137)

<a id="sym-111164"></a>

## UE::Cameras::FCameraAssetEditorToolkit::PostRegenerateMenusAndToolbars

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraAssetEditorToolkit.h, строка 55 · prototype

```
void UE::Cameras::FCameraAssetEditorToolkit::PostRegenerateMenusAndToolbars()
```

[Разбор связанной реализации](symbols-0111.md#sym-110142)

<a id="sym-111165"></a>

## UE::Cameras::FCameraAssetEditorToolkit::GetBaseToolkitName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraAssetEditorToolkit.h, строка 58 · prototype

```
FText UE::Cameras::FCameraAssetEditorToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110155)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-111166"></a>

## UE::Cameras::FCameraAssetEditorToolkit::GetToolkitFName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraAssetEditorToolkit.h, строка 59 · prototype

```
FName UE::Cameras::FCameraAssetEditorToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110156)

<a id="sym-111167"></a>

## UE::Cameras::FCameraAssetEditorToolkit::GetWorldCentricTabPrefix

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraAssetEditorToolkit.h, строка 60 · prototype

```
FString UE::Cameras::FCameraAssetEditorToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110157)

<a id="sym-111168"></a>

## UE::Cameras::FCameraAssetEditorToolkit::GetWorldCentricTabColorScale

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraAssetEditorToolkit.h, строка 61 · prototype

```
FLinearColor UE::Cameras::FCameraAssetEditorToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110158)

<a id="sym-111169"></a>

## UE::Cameras::FCameraAssetEditorToolkit::PostUndo

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraAssetEditorToolkit.h, строка 64 · prototype

```
void UE::Cameras::FCameraAssetEditorToolkit::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0111.md#sym-110153)

Комментарий исходника

```
FEditorUndoClient interface
```

<a id="sym-111170"></a>

## UE::Cameras::FCameraAssetEditorToolkit::PostRedo

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraAssetEditorToolkit.h, строка 65 · prototype

```
void UE::Cameras::FCameraAssetEditorToolkit::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0111.md#sym-110154)

<a id="sym-111171"></a>

## UE::Cameras::FCameraAssetEditorToolkit::AddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraAssetEditorToolkit.h, строка 68 · prototype

```
void UE::Cameras::FCameraAssetEditorToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0111.md#sym-110125)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-111172"></a>

## UE::Cameras::FCameraAssetEditorToolkit::GetReferencerName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraAssetEditorToolkit.h, строка 69 · prototype

```
FString UE::Cameras::FCameraAssetEditorToolkit::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110126)

<a id="sym-111173"></a>

## UE::Cameras::FCameraAssetEditorToolkit::OnEditorToolkitModeActivated

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraAssetEditorToolkit.h, строка 72 · prototype

```
void UE::Cameras::FCameraAssetEditorToolkit::OnEditorToolkitModeActivated()
```

[Разбор связанной реализации](symbols-0111.md#sym-110143)

Комментарий исходника

```
FAssetEditorModeManagerToolkit interface
```

<a id="sym-111174"></a>

## UE::Cameras::FCameraAssetEditorToolkit::OnCameraDirectorChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraAssetEditorToolkit.h, строка 75 · prototype

```
void UE::Cameras::FCameraAssetEditorToolkit::OnCameraDirectorChanged(UCameraAsset * InCameraAsset,const TCameraPropertyChangedEvent<UCameraDirector * > & Event)
```

[Разбор связанной реализации](symbols-0111.md#sym-110144)

Комментарий исходника

```
ICameraAssetEventHandler interface
```

<a id="sym-111175"></a>

## UE::Cameras::FCameraAssetEditorToolkit::SpawnTab_Search

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraAssetEditorToolkit.h, строка 79 · prototype

```
TSharedRef<SDockTab> UE::Cameras::FCameraAssetEditorToolkit::SpawnTab_Search(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0111.md#sym-110128)

<a id="sym-111176"></a>

## UE::Cameras::FCameraAssetEditorToolkit::SpawnTab_Messages

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraAssetEditorToolkit.h, строка 80 · prototype

```
TSharedRef<SDockTab> UE::Cameras::FCameraAssetEditorToolkit::SpawnTab_Messages(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0111.md#sym-110129)

<a id="sym-111177"></a>

## UE::Cameras::FCameraAssetEditorToolkit::SpawnTab_InterfaceParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraAssetEditorToolkit.h, строка 81 · prototype

```
TSharedRef<SDockTab> UE::Cameras::FCameraAssetEditorToolkit::SpawnTab_InterfaceParameters(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0111.md#sym-110130)

<a id="sym-111178"></a>

## UE::Cameras::FCameraAssetEditorToolkit::FillCameraMenu

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraAssetEditorToolkit.h, строка 83 · prototype

```
void UE::Cameras::FCameraAssetEditorToolkit::FillCameraMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0111.md#sym-110141)

<a id="sym-111179"></a>

## UE::Cameras::FCameraAssetEditorToolkit::CreateCameraDirectorAssetEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraAssetEditorToolkit.h, строка 85 · prototype

```
TSharedPtr<FAssetEditorMode> UE::Cameras::FCameraAssetEditorToolkit::CreateCameraDirectorAssetEditorMode()
```

[Разбор связанной реализации](symbols-0111.md#sym-110140)

<a id="sym-111180"></a>

## UE::Cameras::FCameraAssetEditorToolkit::OnChangeCameraDirector

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraAssetEditorToolkit.h, строка 87 · prototype

```
void UE::Cameras::FCameraAssetEditorToolkit::OnChangeCameraDirector()
```

[Разбор связанной реализации](symbols-0111.md#sym-110145)

<a id="sym-111181"></a>

## UE::Cameras::FCameraAssetEditorToolkit::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraAssetEditorToolkit.h, строка 88 · prototype

```
void UE::Cameras::FCameraAssetEditorToolkit::OnBuild()
```

[Разбор связанной реализации](symbols-0111.md#sym-110146)

<a id="sym-111182"></a>

## UE::Cameras::FCameraAssetEditorToolkit::OnFindInCamera

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraAssetEditorToolkit.h, строка 89 · prototype

```
void UE::Cameras::FCameraAssetEditorToolkit::OnFindInCamera()
```

[Разбор связанной реализации](symbols-0111.md#sym-110147)

<a id="sym-111183"></a>

## UE::Cameras::FCameraAssetEditorToolkit::OnGetGraphsToSearch

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraAssetEditorToolkit.h, строка 91 · prototype

```
void UE::Cameras::FCameraAssetEditorToolkit::OnGetGraphsToSearch(TArray<FFindInObjectTreeGraphSource> & OutSources)
```

[Разбор связанной реализации](symbols-0111.md#sym-110148)

<a id="sym-111184"></a>

## UE::Cameras::FCameraAssetEditorToolkit::OnJumpToNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraAssetEditorToolkit.h, строка 92 · prototype

```
void UE::Cameras::FCameraAssetEditorToolkit::OnJumpToNode(UEdGraphNode * Node,FName PinName=NAME_None)
```

[Разбор связанной реализации](symbols-0111.md#sym-110149)

<a id="sym-111185"></a>

## UE::Cameras::FCameraAssetEditorToolkit::OnJumpToObject

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraAssetEditorToolkit.h, строка 94 · prototype

```
void UE::Cameras::FCameraAssetEditorToolkit::OnJumpToObject(UObject * Object)
```

[Разбор связанной реализации](symbols-0111.md#sym-110150)

<a id="sym-111186"></a>

## UE::Cameras::FCameraAssetEditorToolkit::OnJumpToObject

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraAssetEditorToolkit.h, строка 95 · prototype

```
void UE::Cameras::FCameraAssetEditorToolkit::OnJumpToObject(UObject * Object,FName PropertyName)
```

[Разбор связанной реализации](symbols-0111.md#sym-110151)

<a id="sym-111187"></a>

## UE::Cameras::FCameraAssetEditorToolkit::OnInterfaceParameterSelected

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraAssetEditorToolkit.h, строка 97 · prototype

```
void UE::Cameras::FCameraAssetEditorToolkit::OnInterfaceParameterSelected(UCameraAssetInterfaceParameter * InterfaceParameter)
```

[Разбор связанной реализации](symbols-0111.md#sym-110152)

<a id="sym-111188"></a>

## UE::Cameras::FCameraAssetEditorToolkit::UpgradeLegacyCameraAssets

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraAssetEditorToolkit.h, строка 99 · prototype

```
void UE::Cameras::FCameraAssetEditorToolkit::UpgradeLegacyCameraAssets()
```

[Разбор связанной реализации](symbols-0111.md#sym-110159)

<a id="sym-111189"></a>

## UE::Cameras::DECLARE_DELEGATE_OneParam

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraBuildLogToolkit.h, строка 19 · prototype

```
UE::Cameras::DECLARE_DELEGATE_OneParam(FRequestJumpToObject,UObject *)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FRequestJumpToObject,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-111190"></a>

## UE::Cameras::FCameraBuildLogToolkit::FCameraBuildLogToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraBuildLogToolkit.h, строка 29 · prototype

```
UE::Cameras::FCameraBuildLogToolkit::FCameraBuildLogToolkit()
```

[Разбор связанной реализации](symbols-0111.md#sym-110160)

<a id="sym-111191"></a>

## UE::Cameras::FCameraBuildLogToolkit::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraBuildLogToolkit.h, строка 31 · prototype

```
void UE::Cameras::FCameraBuildLogToolkit::Initialize(FName InLogName)
```

[Разбор связанной реализации](symbols-0111.md#sym-110161)

<a id="sym-111192"></a>

## UE::Cameras::FCameraBuildLogToolkit::GetMessageListing

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraBuildLogToolkit.h, строка 33 · function

```
TSharedPtr<IMessageLogListing> UE::Cameras::FCameraBuildLogToolkit::GetMessageListing() const
```

AST · строки 33–33

```
33 Возвращает MessageListing
```

<a id="sym-111193"></a>

## UE::Cameras::FCameraBuildLogToolkit::GetMessagesWidget

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraBuildLogToolkit.h, строка 34 · function

```
TSharedPtr<SWidget> UE::Cameras::FCameraBuildLogToolkit::GetMessagesWidget() const
```

AST · строки 34–34

```
34 Возвращает MessagesWidget
```

<a id="sym-111194"></a>

## UE::Cameras::FCameraBuildLogToolkit::OnRequestJumpToObject

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraBuildLogToolkit.h, строка 36 · function

```
FRequestJumpToObject & UE::Cameras::FCameraBuildLogToolkit::OnRequestJumpToObject()
```

Границы Ctags · строки 36–36

```
36 Возвращает RequestJumpToObject
```

<a id="sym-111195"></a>

## UE::Cameras::FCameraBuildLogToolkit::PopulateMessageListing

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraBuildLogToolkit.h, строка 38 · prototype

```
void UE::Cameras::FCameraBuildLogToolkit::PopulateMessageListing(FCameraBuildLog & InBuildLog)
```

[Разбор связанной реализации](symbols-0111.md#sym-110162)

<a id="sym-111196"></a>

## UE::Cameras::FCameraBuildLogToolkit::OnMessageTokenClicked

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraBuildLogToolkit.h, строка 42 · prototype

```
void UE::Cameras::FCameraBuildLogToolkit::OnMessageTokenClicked(const TSharedRef<IMessageToken> & InMessageToken)
```

[Разбор связанной реализации](symbols-0111.md#sym-110164)

<a id="sym-111197"></a>

## UE::Cameras::FCameraDirectorAssetEditorMode::FCameraDirectorAssetEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraDirectorAssetEditorMode.h, строка 26 · prototype

```
UE::Cameras::FCameraDirectorAssetEditorMode::FCameraDirectorAssetEditorMode(UCameraAsset * InCameraAsset)
```

[Разбор связанной реализации](symbols-0111.md#sym-110165)

<a id="sym-111198"></a>

## UE::Cameras::FCameraDirectorAssetEditorMode::JumpToObject

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraDirectorAssetEditorMode.h, строка 28 · prototype

```
bool UE::Cameras::FCameraDirectorAssetEditorMode::JumpToObject(UObject * InObject,FName InPropertyName)
```

[Разбор связанной реализации](symbols-0111.md#sym-110170)

<a id="sym-111199"></a>

## UE::Cameras::FCameraDirectorAssetEditorMode::OnActivateMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraDirectorAssetEditorMode.h, строка 33 · prototype

```
void UE::Cameras::FCameraDirectorAssetEditorMode::OnActivateMode(const FAssetEditorModeActivateParams & InParams)
```

[Разбор связанной реализации](symbols-0111.md#sym-110166)

Комментарий исходника

```
FAssetEditorMode interface.
```

<a id="sym-111200"></a>

## UE::Cameras::FCameraDirectorAssetEditorMode::OnDeactivateMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraDirectorAssetEditorMode.h, строка 34 · prototype

```
void UE::Cameras::FCameraDirectorAssetEditorMode::OnDeactivateMode(const FAssetEditorModeDeactivateParams & InParams)
```

[Разбор связанной реализации](symbols-0111.md#sym-110168)

<a id="sym-111201"></a>

## UE::Cameras::FCameraDirectorAssetEditorMode::NotifyPostChange

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraDirectorAssetEditorMode.h, строка 37 · prototype

```
void UE::Cameras::FCameraDirectorAssetEditorMode::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0111.md#sym-110169)

Комментарий исходника

```
FNotifyHook interface.
```

<a id="sym-111202"></a>

## UE::Cameras::FCameraDirectorAssetEditorMode::SpawnTab_DirectorEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraDirectorAssetEditorMode.h, строка 41 · prototype

```
TSharedRef<SDockTab> UE::Cameras::FCameraDirectorAssetEditorMode::SpawnTab_DirectorEditor(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0111.md#sym-110167)

<a id="sym-111203"></a>

## UE::Cameras::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraObjectInterfaceParametersToolkit.h, строка 21 · prototype

```
UE::Cameras::DECLARE_MULTICAST_DELEGATE_OneParam(FOnCameraObjectInterfaceParameterEvent,UCameraObjectInterfaceParameterBase *)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCameraObjectInterfaceParameterEvent,UCameraObjectInterfaceParameterBase *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-111204"></a>

## UE::Cameras::FCameraObjectInterfaceParametersToolkit::FCameraObjectInterfaceParametersToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraObjectInterfaceParametersToolkit.h, строка 32 · prototype

```
UE::Cameras::FCameraObjectInterfaceParametersToolkit::FCameraObjectInterfaceParametersToolkit()
```

[Разбор связанной реализации](symbols-0111.md#sym-110171)

<a id="sym-111205"></a>

## UE::Cameras::FCameraObjectInterfaceParametersToolkit::~FCameraObjectInterfaceParametersToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraObjectInterfaceParametersToolkit.h, строка 33 · prototype

```
UE::Cameras::FCameraObjectInterfaceParametersToolkit::~FCameraObjectInterfaceParametersToolkit()
```

[Разбор связанной реализации](symbols-0111.md#sym-110172)

<a id="sym-111206"></a>

## UE::Cameras::FCameraObjectInterfaceParametersToolkit::GetCameraObject

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraObjectInterfaceParametersToolkit.h, строка 36 · function

```
UBaseCameraObject * UE::Cameras::FCameraObjectInterfaceParametersToolkit::GetCameraObject() const
```

AST · строки 36–36

```
36 Возвращает CameraObject
```

<a id="sym-111207"></a>

## UE::Cameras::FCameraObjectInterfaceParametersToolkit::SetCameraObject

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraObjectInterfaceParametersToolkit.h, строка 38 · prototype

```
void UE::Cameras::FCameraObjectInterfaceParametersToolkit::SetCameraObject(UBaseCameraObject * InCameraObject)
```

[Разбор связанной реализации](symbols-0111.md#sym-110173)

Комментарий исходника

```
Sets the camera object to edit. This re-creates the panel widget.
```

<a id="sym-111208"></a>

## UE::Cameras::FCameraObjectInterfaceParametersToolkit::GetInterfaceParametersPanel

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraObjectInterfaceParametersToolkit.h, строка 41 · prototype

```
TSharedPtr<SWidget> UE::Cameras::FCameraObjectInterfaceParametersToolkit::GetInterfaceParametersPanel() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110174)

Комментарий исходника

```
Gets the panel widget.
```

<a id="sym-111209"></a>

## UE::Cameras::FCameraObjectInterfaceParametersToolkit::RenameSelectedParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraObjectInterfaceParametersToolkit.h, строка 46 · prototype

```
void UE::Cameras::FCameraObjectInterfaceParametersToolkit::RenameSelectedParameter()
```

[Разбор связанной реализации](symbols-0111.md#sym-110177)

Комментарий исходника

```
Rename the selected parameter in the focused panel.
```

<a id="sym-111210"></a>

## UE::Cameras::FCameraObjectInterfaceParametersToolkit::DeleteSelectedParameter

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraObjectInterfaceParametersToolkit.h, строка 49 · prototype

```
void UE::Cameras::FCameraObjectInterfaceParametersToolkit::DeleteSelectedParameter()
```

[Разбор связанной реализации](symbols-0111.md#sym-110178)

Комментарий исходника

```
Delete the selected parameter in the focused panel.
```

<a id="sym-111211"></a>

## UE::Cameras::FCameraObjectInterfaceParametersToolkit::OnInterfaceParameterSelected

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraObjectInterfaceParametersToolkit.h, строка 54 · function

```
FOnCameraObjectInterfaceParameterEvent & UE::Cameras::FCameraObjectInterfaceParametersToolkit::OnInterfaceParameterSelected()
```

Границы Ctags · строки 54–54

```
54 Возвращает OnInterfaceParameterSelectedDelegate
```

<a id="sym-111212"></a>

## UE::Cameras::FCameraObjectInterfaceParametersToolkit::OnSearchInterfaceParameterNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraObjectInterfaceParametersToolkit.h, строка 57 · function

```
FOnCameraObjectInterfaceParameterEvent & UE::Cameras::FCameraObjectInterfaceParametersToolkit::OnSearchInterfaceParameterNodes()
```

Границы Ctags · строки 57–57

```
57 Возвращает OnSearchInterfaceParameterNodesDelegate
```

<a id="sym-111213"></a>

## UE::Cameras::FCameraObjectInterfaceParametersToolkit::PostUndo

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraObjectInterfaceParametersToolkit.h, строка 62 · prototype

```
void UE::Cameras::FCameraObjectInterfaceParametersToolkit::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0111.md#sym-110175)

Комментарий исходника

```
FEditorUndoClient interface
```

<a id="sym-111214"></a>

## UE::Cameras::FCameraObjectInterfaceParametersToolkit::PostRedo

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraObjectInterfaceParametersToolkit.h, строка 63 · prototype

```
void UE::Cameras::FCameraObjectInterfaceParametersToolkit::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0111.md#sym-110176)

<a id="sym-111215"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::FCameraRigAssetEditorToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkit.h, строка 33 · prototype

```
UE::Cameras::FCameraRigAssetEditorToolkit::FCameraRigAssetEditorToolkit(UAssetEditor * InOwningAssetEditor)
```

[Разбор связанной реализации](symbols-0111.md#sym-110179)

<a id="sym-111216"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::~FCameraRigAssetEditorToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkit.h, строка 34 · prototype

```
UE::Cameras::FCameraRigAssetEditorToolkit::~FCameraRigAssetEditorToolkit()
```

[Разбор связанной реализации](symbols-0111.md#sym-110180)

<a id="sym-111217"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::SetCameraRigAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkit.h, строка 36 · prototype

```
void UE::Cameras::FCameraRigAssetEditorToolkit::SetCameraRigAsset(UCameraRigAsset * InCameraRig)
```

[Разбор связанной реализации](symbols-0111.md#sym-110181)

<a id="sym-111218"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::RegisterTabSpawners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkit.h, строка 41 · prototype

```
void UE::Cameras::FCameraRigAssetEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0111.md#sym-110182)

Комментарий исходника

```
FBaseAssetToolkit interface
```

<a id="sym-111219"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::UnregisterTabSpawners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkit.h, строка 42 · prototype

```
void UE::Cameras::FCameraRigAssetEditorToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0111.md#sym-110188)

<a id="sym-111220"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::CreateWidgets

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkit.h, строка 43 · prototype

```
void UE::Cameras::FCameraRigAssetEditorToolkit::CreateWidgets()
```

[Разбор связанной реализации](symbols-0111.md#sym-110189)

<a id="sym-111221"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::RegisterToolbar

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkit.h, строка 44 · prototype

```
void UE::Cameras::FCameraRigAssetEditorToolkit::RegisterToolbar()
```

[Разбор связанной реализации](symbols-0111.md#sym-110190)

<a id="sym-111222"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::InitToolMenuContext

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkit.h, строка 45 · prototype

```
void UE::Cameras::FCameraRigAssetEditorToolkit::InitToolMenuContext(FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-0111.md#sym-110193)

<a id="sym-111223"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::PostInitAssetEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkit.h, строка 46 · prototype

```
void UE::Cameras::FCameraRigAssetEditorToolkit::PostInitAssetEditor()
```

[Разбор связанной реализации](symbols-0111.md#sym-110194)

<a id="sym-111224"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::PostRegenerateMenusAndToolbars

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkit.h, строка 47 · prototype

```
void UE::Cameras::FCameraRigAssetEditorToolkit::PostRegenerateMenusAndToolbars()
```

[Разбор связанной реализации](symbols-0111.md#sym-110198)

<a id="sym-111225"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::GetBaseToolkitName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkit.h, строка 50 · prototype

```
FText UE::Cameras::FCameraRigAssetEditorToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110208)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-111226"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::GetToolkitFName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkit.h, строка 51 · prototype

```
FName UE::Cameras::FCameraRigAssetEditorToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110209)

<a id="sym-111227"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::GetWorldCentricTabPrefix

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkit.h, строка 52 · prototype

```
FString UE::Cameras::FCameraRigAssetEditorToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110210)

<a id="sym-111228"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::GetWorldCentricTabColorScale

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkit.h, строка 53 · prototype

```
FLinearColor UE::Cameras::FCameraRigAssetEditorToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110211)

<a id="sym-111229"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::OnObjectAddedToGraph

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkit.h, строка 56 · prototype

```
void UE::Cameras::FCameraRigAssetEditorToolkit::OnObjectAddedToGraph(const FName GraphName,UObject * Object)
```

[Разбор связанной реализации](symbols-0111.md#sym-110206)

Комментарий исходника

```
ICameraRigAssetEventHandler interface
```

<a id="sym-111230"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::OnObjectRemovedFromGraph

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkit.h, строка 57 · prototype

```
void UE::Cameras::FCameraRigAssetEditorToolkit::OnObjectRemovedFromGraph(const FName GraphName,UObject * Object)
```

[Разбор связанной реализации](symbols-0111.md#sym-110207)

<a id="sym-111231"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::SpawnTab_Search

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkit.h, строка 61 · prototype

```
TSharedRef<SDockTab> UE::Cameras::FCameraRigAssetEditorToolkit::SpawnTab_Search(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0111.md#sym-110183)

<a id="sym-111232"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::SpawnTab_Messages

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkit.h, строка 62 · prototype

```
TSharedRef<SDockTab> UE::Cameras::FCameraRigAssetEditorToolkit::SpawnTab_Messages(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0111.md#sym-110184)

<a id="sym-111233"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::SpawnTab_Curves

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkit.h, строка 63 · prototype

```
TSharedRef<SDockTab> UE::Cameras::FCameraRigAssetEditorToolkit::SpawnTab_Curves(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0111.md#sym-110185)

<a id="sym-111234"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::SpawnTab_InterfaceParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkit.h, строка 64 · prototype

```
TSharedRef<SDockTab> UE::Cameras::FCameraRigAssetEditorToolkit::SpawnTab_InterfaceParameters(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0111.md#sym-110186)

<a id="sym-111235"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::OnCurvesTabClosed

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkit.h, строка 66 · prototype

```
void UE::Cameras::FCameraRigAssetEditorToolkit::OnCurvesTabClosed(TSharedRef<SDockTab> InTab)
```

[Разбор связанной реализации](symbols-0111.md#sym-110187)

<a id="sym-111236"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::OnCameraObjectInterfaceParameterSelected

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkit.h, строка 68 · prototype

```
void UE::Cameras::FCameraRigAssetEditorToolkit::OnCameraObjectInterfaceParameterSelected(UCameraObjectInterfaceParameterBase * Object)
```

[Разбор связанной реализации](symbols-0111.md#sym-110199)

<a id="sym-111237"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::OnSearchCameraObjectInterfaceParameterNodes

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkit.h, строка 69 · prototype

```
void UE::Cameras::FCameraRigAssetEditorToolkit::OnSearchCameraObjectInterfaceParameterNodes(UCameraObjectInterfaceParameterBase * Object)
```

[Разбор связанной реализации](symbols-0111.md#sym-110200)

<a id="sym-111238"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkit.h, строка 71 · prototype

```
void UE::Cameras::FCameraRigAssetEditorToolkit::OnBuild()
```

[Разбор связанной реализации](symbols-0111.md#sym-110201)

<a id="sym-111239"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::OnFindInCameraRig

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkit.h, строка 72 · prototype

```
void UE::Cameras::FCameraRigAssetEditorToolkit::OnFindInCameraRig()
```

[Разбор связанной реализации](symbols-0111.md#sym-110202)

<a id="sym-111240"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::OnGetGraphsToSearch

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkit.h, строка 74 · prototype

```
void UE::Cameras::FCameraRigAssetEditorToolkit::OnGetGraphsToSearch(TArray<FFindInObjectTreeGraphSource> & OutSources)
```

[Разбор связанной реализации](symbols-0111.md#sym-110203)

<a id="sym-111241"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::OnJumpToNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkit.h, строка 75 · prototype

```
void UE::Cameras::FCameraRigAssetEditorToolkit::OnJumpToNode(UEdGraphNode * Node,FName PinName)
```

[Разбор связанной реализации](symbols-0111.md#sym-110204)

<a id="sym-111242"></a>

## UE::Cameras::FCameraRigAssetEditorToolkit::OnInvokeCurveEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkit.h, строка 77 · prototype

```
void UE::Cameras::FCameraRigAssetEditorToolkit::OnInvokeCurveEditor(UObject * Object,FName PropertyName)
```

[Разбор связанной реализации](symbols-0111.md#sym-110205)

<a id="sym-111243"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::FCameraRigAssetEditorToolkitBase

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkitBase.h, строка 37 · prototype

```
UE::Cameras::FCameraRigAssetEditorToolkitBase::FCameraRigAssetEditorToolkitBase(FName InLayoutName)
```

[Разбор связанной реализации](symbols-0111.md#sym-110212)

<a id="sym-111244"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::~FCameraRigAssetEditorToolkitBase

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkitBase.h, строка 38 · prototype

```
UE::Cameras::FCameraRigAssetEditorToolkitBase::~FCameraRigAssetEditorToolkitBase()
```

[Разбор связанной реализации](symbols-0111.md#sym-110213)

<a id="sym-111245"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::GetCameraRigAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkitBase.h, строка 40 · function

```
UCameraRigAsset * UE::Cameras::FCameraRigAssetEditorToolkitBase::GetCameraRigAsset() const
```

AST · строки 40–40

```
40 Возвращает CameraRigAsset
```

<a id="sym-111246"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::SetCameraRigAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkitBase.h, строка 41 · prototype

```
void UE::Cameras::FCameraRigAssetEditorToolkitBase::SetCameraRigAsset(UCameraRigAsset * InCameraRig)
```

[Разбор связанной реализации](symbols-0111.md#sym-110216)

<a id="sym-111247"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::GetStandardLayout

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkitBase.h, строка 43 · function

```
TSharedPtr<FStandardToolkitLayout> UE::Cameras::FCameraRigAssetEditorToolkitBase::GetStandardLayout() const
```

AST · строки 43–43

```
43 Возвращает StandardLayout
```

<a id="sym-111248"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::GetDetailsView

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkitBase.h, строка 44 · function

```
TSharedPtr<IDetailsView> UE::Cameras::FCameraRigAssetEditorToolkitBase::GetDetailsView() const
```

AST · строки 44–44

```
44 Возвращает DetailsView
```

<a id="sym-111249"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::GetCameraRigAssetEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkitBase.h, строка 45 · function

```
TSharedPtr<SCameraRigAssetEditor> UE::Cameras::FCameraRigAssetEditorToolkitBase::GetCameraRigAssetEditor() const
```

AST · строки 45–45

```
45 Возвращает CameraRigEditorWidget
```

<a id="sym-111250"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::RegisterTabSpawners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkitBase.h, строка 47 · prototype

```
void UE::Cameras::FCameraRigAssetEditorToolkitBase::RegisterTabSpawners(TSharedRef<FTabManager> InTabManager,TSharedPtr<FWorkspaceItem> InAssetEditorTabsCategory)
```

[Разбор связанной реализации](symbols-0111.md#sym-110217)

<a id="sym-111251"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::UnregisterTabSpawners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkitBase.h, строка 48 · prototype

```
void UE::Cameras::FCameraRigAssetEditorToolkitBase::UnregisterTabSpawners(TSharedRef<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-0111.md#sym-110221)

<a id="sym-111252"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::CreateWidgets

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkitBase.h, строка 49 · prototype

```
void UE::Cameras::FCameraRigAssetEditorToolkitBase::CreateWidgets()
```

[Разбор связанной реализации](symbols-0111.md#sym-110222)

<a id="sym-111253"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::BuildToolbarMenu

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkitBase.h, строка 50 · prototype

```
void UE::Cameras::FCameraRigAssetEditorToolkitBase::BuildToolbarMenu(UToolMenu * ToolbarMenu)
```

[Разбор связанной реализации](symbols-0111.md#sym-110223)

<a id="sym-111254"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::BindCommands

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkitBase.h, строка 51 · prototype

```
void UE::Cameras::FCameraRigAssetEditorToolkitBase::BindCommands(TSharedRef<FUICommandList> CommandList)
```

[Разбор связанной реализации](symbols-0111.md#sym-110224)

<a id="sym-111255"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::SetLiveEditManager

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkitBase.h, строка 53 · prototype

```
void UE::Cameras::FCameraRigAssetEditorToolkitBase::SetLiveEditManager(TSharedPtr<IGameplayCamerasLiveEditManager> InLiveEditManager)
```

[Разбор связанной реализации](symbols-0111.md#sym-110230)

<a id="sym-111256"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::GetCameraRigEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkitBase.h, строка 55 · prototype

```
ECameraRigAssetEditorMode UE::Cameras::FCameraRigAssetEditorToolkitBase::GetCameraRigEditorMode() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110228)

<a id="sym-111257"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::IsCameraRigEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkitBase.h, строка 56 · prototype

```
bool UE::Cameras::FCameraRigAssetEditorToolkitBase::IsCameraRigEditorMode(ECameraRigAssetEditorMode InEditorMode) const
```

[Разбор связанной реализации](symbols-0111.md#sym-110227)

<a id="sym-111258"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::AddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkitBase.h, строка 61 · prototype

```
void UE::Cameras::FCameraRigAssetEditorToolkitBase::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0111.md#sym-110214)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-111259"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::GetReferencerName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkitBase.h, строка 62 · prototype

```
FString UE::Cameras::FCameraRigAssetEditorToolkitBase::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110215)

<a id="sym-111260"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::NotifyPostChange

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkitBase.h, строка 65 · prototype

```
void UE::Cameras::FCameraRigAssetEditorToolkitBase::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0111.md#sym-110225)

Комментарий исходника

```
FNotifyHook interface
```

<a id="sym-111261"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::SetCameraRigEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkitBase.h, строка 69 · prototype

```
void UE::Cameras::FCameraRigAssetEditorToolkitBase::SetCameraRigEditorMode(ECameraRigAssetEditorMode InEditorMode)
```

[Разбор связанной реализации](symbols-0111.md#sym-110226)

<a id="sym-111262"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::SpawnTab_Toolbox

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkitBase.h, строка 73 · prototype

```
TSharedRef<SDockTab> UE::Cameras::FCameraRigAssetEditorToolkitBase::SpawnTab_Toolbox(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0111.md#sym-110218)

<a id="sym-111263"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::SpawnTab_CameraRigEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkitBase.h, строка 74 · prototype

```
TSharedRef<SDockTab> UE::Cameras::FCameraRigAssetEditorToolkitBase::SpawnTab_CameraRigEditor(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0111.md#sym-110219)

<a id="sym-111264"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::SpawnTab_Details

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkitBase.h, строка 75 · prototype

```
TSharedRef<SDockTab> UE::Cameras::FCameraRigAssetEditorToolkitBase::SpawnTab_Details(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0111.md#sym-110220)

<a id="sym-111265"></a>

## UE::Cameras::FCameraRigAssetEditorToolkitBase::OnAnyGraphChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigAssetEditorToolkitBase.h, строка 77 · prototype

```
void UE::Cameras::FCameraRigAssetEditorToolkitBase::OnAnyGraphChanged(const FEdGraphEditAction & InEditAction)
```

[Разбор связанной реализации](symbols-0111.md#sym-110229)

<a id="sym-111266"></a>

## UE::Cameras::FCameraRigProxyAssetEditorToolkit::FCameraRigProxyAssetEditorToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigProxyAssetEditorToolkit.h, строка 26 · prototype

```
UE::Cameras::FCameraRigProxyAssetEditorToolkit::FCameraRigProxyAssetEditorToolkit(UCameraRigProxyAssetEditor * InOwningAssetEditor)
```

[Разбор связанной реализации](symbols-0111.md#sym-110231)

<a id="sym-111267"></a>

## UE::Cameras::FCameraRigProxyAssetEditorToolkit::~FCameraRigProxyAssetEditorToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigProxyAssetEditorToolkit.h, строка 27 · prototype

```
UE::Cameras::FCameraRigProxyAssetEditorToolkit::~FCameraRigProxyAssetEditorToolkit()
```

[Разбор связанной реализации](symbols-0111.md#sym-110232)

<a id="sym-111268"></a>

## UE::Cameras::FCameraRigProxyAssetEditorToolkit::SetCameraRigProxyAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigProxyAssetEditorToolkit.h, строка 29 · prototype

```
void UE::Cameras::FCameraRigProxyAssetEditorToolkit::SetCameraRigProxyAsset(UCameraRigProxyAsset * InCameraRigProxyAsset)
```

[Разбор связанной реализации](symbols-0111.md#sym-110233)

<a id="sym-111269"></a>

## UE::Cameras::FCameraRigProxyAssetEditorToolkit::RegisterTabSpawners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigProxyAssetEditorToolkit.h, строка 34 · prototype

```
void UE::Cameras::FCameraRigProxyAssetEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0111.md#sym-110236)

Комментарий исходника

```
FBaseAssetToolkit interface
```

<a id="sym-111270"></a>

## UE::Cameras::FCameraRigProxyAssetEditorToolkit::UnregisterTabSpawners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigProxyAssetEditorToolkit.h, строка 35 · prototype

```
void UE::Cameras::FCameraRigProxyAssetEditorToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0111.md#sym-110237)

<a id="sym-111271"></a>

## UE::Cameras::FCameraRigProxyAssetEditorToolkit::CreateWidgets

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigProxyAssetEditorToolkit.h, строка 36 · prototype

```
void UE::Cameras::FCameraRigProxyAssetEditorToolkit::CreateWidgets()
```

[Разбор связанной реализации](symbols-0111.md#sym-110238)

<a id="sym-111272"></a>

## UE::Cameras::FCameraRigProxyAssetEditorToolkit::RegisterToolbar

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigProxyAssetEditorToolkit.h, строка 37 · prototype

```
void UE::Cameras::FCameraRigProxyAssetEditorToolkit::RegisterToolbar()
```

[Разбор связанной реализации](symbols-0111.md#sym-110239)

<a id="sym-111273"></a>

## UE::Cameras::FCameraRigProxyAssetEditorToolkit::PostInitAssetEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigProxyAssetEditorToolkit.h, строка 38 · prototype

```
void UE::Cameras::FCameraRigProxyAssetEditorToolkit::PostInitAssetEditor()
```

[Разбор связанной реализации](symbols-0111.md#sym-110241)

<a id="sym-111274"></a>

## UE::Cameras::FCameraRigProxyAssetEditorToolkit::PostRegenerateMenusAndToolbars

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigProxyAssetEditorToolkit.h, строка 39 · prototype

```
void UE::Cameras::FCameraRigProxyAssetEditorToolkit::PostRegenerateMenusAndToolbars()
```

[Разбор связанной реализации](symbols-0111.md#sym-110242)

<a id="sym-111275"></a>

## UE::Cameras::FCameraRigProxyAssetEditorToolkit::GetBaseToolkitName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigProxyAssetEditorToolkit.h, строка 42 · prototype

```
FText UE::Cameras::FCameraRigProxyAssetEditorToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110243)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-111276"></a>

## UE::Cameras::FCameraRigProxyAssetEditorToolkit::GetToolkitFName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigProxyAssetEditorToolkit.h, строка 43 · prototype

```
FName UE::Cameras::FCameraRigProxyAssetEditorToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110244)

<a id="sym-111277"></a>

## UE::Cameras::FCameraRigProxyAssetEditorToolkit::GetWorldCentricTabPrefix

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigProxyAssetEditorToolkit.h, строка 44 · prototype

```
FString UE::Cameras::FCameraRigProxyAssetEditorToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110245)

<a id="sym-111278"></a>

## UE::Cameras::FCameraRigProxyAssetEditorToolkit::GetWorldCentricTabColorScale

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigProxyAssetEditorToolkit.h, строка 45 · prototype

```
FLinearColor UE::Cameras::FCameraRigProxyAssetEditorToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110246)

<a id="sym-111279"></a>

## UE::Cameras::FCameraRigProxyAssetEditorToolkit::AddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigProxyAssetEditorToolkit.h, строка 48 · prototype

```
void UE::Cameras::FCameraRigProxyAssetEditorToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0111.md#sym-110234)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-111280"></a>

## UE::Cameras::FCameraRigProxyAssetEditorToolkit::GetReferencerName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigProxyAssetEditorToolkit.h, строка 49 · prototype

```
FString UE::Cameras::FCameraRigProxyAssetEditorToolkit::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110235)

<a id="sym-111281"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkit::FCameraRigTransitionEditorToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigTransitionEditorToolkit.h, строка 25 · prototype

```
UE::Cameras::FCameraRigTransitionEditorToolkit::FCameraRigTransitionEditorToolkit(UAssetEditor * InOwningAssetEditor)
```

[Разбор связанной реализации](symbols-0111.md#sym-110248)

<a id="sym-111282"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkit::SetTransitionOwner

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigTransitionEditorToolkit.h, строка 27 · prototype

```
void UE::Cameras::FCameraRigTransitionEditorToolkit::SetTransitionOwner(UObject * InTransitionOwner)
```

[Разбор связанной реализации](symbols-0111.md#sym-110249)

<a id="sym-111283"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkit::RegisterTabSpawners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigTransitionEditorToolkit.h, строка 32 · prototype

```
void UE::Cameras::FCameraRigTransitionEditorToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0111.md#sym-110250)

Комментарий исходника

```
FBaseAssetToolkit interface
```

<a id="sym-111284"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkit::UnregisterTabSpawners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigTransitionEditorToolkit.h, строка 33 · prototype

```
void UE::Cameras::FCameraRigTransitionEditorToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0111.md#sym-110251)

<a id="sym-111285"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkit::CreateWidgets

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigTransitionEditorToolkit.h, строка 34 · prototype

```
void UE::Cameras::FCameraRigTransitionEditorToolkit::CreateWidgets()
```

[Разбор связанной реализации](symbols-0111.md#sym-110252)

<a id="sym-111286"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkit::RegisterToolbar

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigTransitionEditorToolkit.h, строка 35 · prototype

```
void UE::Cameras::FCameraRigTransitionEditorToolkit::RegisterToolbar()
```

[Разбор связанной реализации](symbols-0111.md#sym-110253)

<a id="sym-111287"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkit::GetBaseToolkitName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigTransitionEditorToolkit.h, строка 38 · prototype

```
FText UE::Cameras::FCameraRigTransitionEditorToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110254)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-111288"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkit::GetToolkitFName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigTransitionEditorToolkit.h, строка 39 · prototype

```
FName UE::Cameras::FCameraRigTransitionEditorToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110255)

<a id="sym-111289"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkit::GetWorldCentricTabPrefix

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigTransitionEditorToolkit.h, строка 40 · prototype

```
FString UE::Cameras::FCameraRigTransitionEditorToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110256)

<a id="sym-111290"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkit::GetWorldCentricTabColorScale

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigTransitionEditorToolkit.h, строка 41 · prototype

```
FLinearColor UE::Cameras::FCameraRigTransitionEditorToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110257)

<a id="sym-111291"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkitBase::FCameraRigTransitionEditorToolkitBase

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigTransitionEditorToolkitBase.h, строка 33 · prototype

```
UE::Cameras::FCameraRigTransitionEditorToolkitBase::FCameraRigTransitionEditorToolkitBase(FName InLayoutName)
```

[Разбор связанной реализации](symbols-0111.md#sym-110258)

<a id="sym-111292"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkitBase::~FCameraRigTransitionEditorToolkitBase

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigTransitionEditorToolkitBase.h, строка 34 · prototype

```
UE::Cameras::FCameraRigTransitionEditorToolkitBase::~FCameraRigTransitionEditorToolkitBase()
```

[Разбор связанной реализации](symbols-0111.md#sym-110259)

<a id="sym-111293"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkitBase::GetTransitionOwner

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigTransitionEditorToolkitBase.h, строка 36 · function

```
UObject * UE::Cameras::FCameraRigTransitionEditorToolkitBase::GetTransitionOwner() const
```

AST · строки 36–36

```
36 Возвращает TransitionOwner
```

<a id="sym-111294"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkitBase::SetTransitionOwner

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigTransitionEditorToolkitBase.h, строка 37 · prototype

```
void UE::Cameras::FCameraRigTransitionEditorToolkitBase::SetTransitionOwner(UObject * InTransitionOwner)
```

[Разбор связанной реализации](symbols-0111.md#sym-110262)

<a id="sym-111295"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkitBase::GetStandardLayout

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigTransitionEditorToolkitBase.h, строка 39 · function

```
TSharedPtr<FStandardToolkitLayout> UE::Cameras::FCameraRigTransitionEditorToolkitBase::GetStandardLayout() const
```

AST · строки 39–39

```
39 Возвращает StandardLayout
```

<a id="sym-111296"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkitBase::GetCameraRigTransitionEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigTransitionEditorToolkitBase.h, строка 40 · function

```
TSharedPtr<SCameraRigTransitionEditor> UE::Cameras::FCameraRigTransitionEditorToolkitBase::GetCameraRigTransitionEditor() const
```

AST · строки 40–40

```
40 Возвращает TransitionEditorWidget
```

<a id="sym-111297"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkitBase::RegisterTabSpawners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigTransitionEditorToolkitBase.h, строка 42 · prototype

```
void UE::Cameras::FCameraRigTransitionEditorToolkitBase::RegisterTabSpawners(TSharedRef<FTabManager> InTabManager,TSharedPtr<FWorkspaceItem> InAssetEditorTabsCategory)
```

[Разбор связанной реализации](symbols-0111.md#sym-110263)

<a id="sym-111298"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkitBase::UnregisterTabSpawners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigTransitionEditorToolkitBase.h, строка 43 · prototype

```
void UE::Cameras::FCameraRigTransitionEditorToolkitBase::UnregisterTabSpawners(TSharedRef<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-0111.md#sym-110267)

<a id="sym-111299"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkitBase::CreateWidgets

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigTransitionEditorToolkitBase.h, строка 44 · prototype

```
void UE::Cameras::FCameraRigTransitionEditorToolkitBase::CreateWidgets()
```

[Разбор связанной реализации](symbols-0111.md#sym-110268)

<a id="sym-111300"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkitBase::BuildToolbarMenu

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigTransitionEditorToolkitBase.h, строка 45 · prototype

```
void UE::Cameras::FCameraRigTransitionEditorToolkitBase::BuildToolbarMenu(UToolMenu * ToolbarMenu)
```

[Разбор связанной реализации](symbols-0111.md#sym-110270)

<a id="sym-111301"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkitBase::AddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigTransitionEditorToolkitBase.h, строка 50 · prototype

```
void UE::Cameras::FCameraRigTransitionEditorToolkitBase::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0111.md#sym-110260)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-111302"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkitBase::GetReferencerName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigTransitionEditorToolkitBase.h, строка 51 · prototype

```
FString UE::Cameras::FCameraRigTransitionEditorToolkitBase::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110261)

<a id="sym-111303"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkitBase::NotifyPostChange

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigTransitionEditorToolkitBase.h, строка 54 · prototype

```
void UE::Cameras::FCameraRigTransitionEditorToolkitBase::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0111.md#sym-110271)

Комментарий исходника

```
FNotifyHook interface
```

<a id="sym-111304"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkitBase::GetTransitionGraphSchemaClass

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigTransitionEditorToolkitBase.h, строка 57 · prototype

```
TSubclassOf<UCameraRigTransitionGraphSchemaBase> UE::Cameras::FCameraRigTransitionEditorToolkitBase::GetTransitionGraphSchemaClass()
```

[Разбор связанной реализации](symbols-0111.md#sym-110269)

Комментарий исходника

```
FCameraRigTransitionEditorToolkitBase interface
```

<a id="sym-111305"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkitBase::GetTransitionGraphAppearanceInfo

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigTransitionEditorToolkitBase.h, строка 58 · function

```
void UE::Cameras::FCameraRigTransitionEditorToolkitBase::GetTransitionGraphAppearanceInfo(FGraphAppearanceInfo & OutGraphAppearanceInfo)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-111306"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkitBase::SpawnTab_Toolbox

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigTransitionEditorToolkitBase.h, строка 62 · prototype

```
TSharedRef<SDockTab> UE::Cameras::FCameraRigTransitionEditorToolkitBase::SpawnTab_Toolbox(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0111.md#sym-110264)

<a id="sym-111307"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkitBase::SpawnTab_TransitionEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigTransitionEditorToolkitBase.h, строка 63 · prototype

```
TSharedRef<SDockTab> UE::Cameras::FCameraRigTransitionEditorToolkitBase::SpawnTab_TransitionEditor(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0111.md#sym-110265)

<a id="sym-111308"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkitBase::SpawnTab_Details

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigTransitionEditorToolkitBase.h, строка 64 · prototype

```
TSharedRef<SDockTab> UE::Cameras::FCameraRigTransitionEditorToolkitBase::SpawnTab_Details(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0111.md#sym-110266)

<a id="sym-111309"></a>

## UE::Cameras::FCameraRigTransitionEditorToolkitBase::OnTransitionGraphChanged

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraRigTransitionEditorToolkitBase.h, строка 66 · prototype

```
void UE::Cameras::FCameraRigTransitionEditorToolkitBase::OnTransitionGraphChanged(const FEdGraphEditAction & InEditAction)
```

[Разбор связанной реализации](symbols-0111.md#sym-110272)

<a id="sym-111310"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::FCameraShakeAssetEditorToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraShakeAssetEditorToolkit.h, строка 37 · prototype

```
UE::Cameras::FCameraShakeAssetEditorToolkit::FCameraShakeAssetEditorToolkit(UAssetEditor * InOwningAssetEditor)
```

[Разбор связанной реализации](symbols-0111.md#sym-110273)

<a id="sym-111311"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::~FCameraShakeAssetEditorToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraShakeAssetEditorToolkit.h, строка 38 · prototype

```
UE::Cameras::FCameraShakeAssetEditorToolkit::~FCameraShakeAssetEditorToolkit()
```

[Разбор связанной реализации](symbols-0111.md#sym-110274)

<a id="sym-111312"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::SetCameraShakeAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraShakeAssetEditorToolkit.h, строка 40 · prototype

```
void UE::Cameras::FCameraShakeAssetEditorToolkit::SetCameraShakeAsset(UCameraShakeAsset * InCameraShake)
```

[Разбор связанной реализации](symbols-0111.md#sym-110277)

<a id="sym-111313"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::RegisterTabSpawners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraShakeAssetEditorToolkit.h, строка 45 · prototype

```
void UE::Cameras::FCameraShakeAssetEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0111.md#sym-110280)

Комментарий исходника

```
FBaseAssetToolkit interface
```

<a id="sym-111314"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::UnregisterTabSpawners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraShakeAssetEditorToolkit.h, строка 46 · prototype

```
void UE::Cameras::FCameraShakeAssetEditorToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0111.md#sym-110287)

<a id="sym-111315"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::CreateWidgets

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraShakeAssetEditorToolkit.h, строка 47 · prototype

```
void UE::Cameras::FCameraShakeAssetEditorToolkit::CreateWidgets()
```

[Разбор связанной реализации](symbols-0111.md#sym-110288)

<a id="sym-111316"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::RegisterToolbar

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraShakeAssetEditorToolkit.h, строка 48 · prototype

```
void UE::Cameras::FCameraShakeAssetEditorToolkit::RegisterToolbar()
```

[Разбор связанной реализации](symbols-0111.md#sym-110291)

<a id="sym-111317"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::InitToolMenuContext

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraShakeAssetEditorToolkit.h, строка 49 · prototype

```
void UE::Cameras::FCameraShakeAssetEditorToolkit::InitToolMenuContext(FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-0111.md#sym-110293)

<a id="sym-111318"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::PostInitAssetEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraShakeAssetEditorToolkit.h, строка 50 · prototype

```
void UE::Cameras::FCameraShakeAssetEditorToolkit::PostInitAssetEditor()
```

[Разбор связанной реализации](symbols-0111.md#sym-110294)

<a id="sym-111319"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::PostRegenerateMenusAndToolbars

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraShakeAssetEditorToolkit.h, строка 51 · prototype

```
void UE::Cameras::FCameraShakeAssetEditorToolkit::PostRegenerateMenusAndToolbars()
```

[Разбор связанной реализации](symbols-0111.md#sym-110298)

<a id="sym-111320"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::GetBaseToolkitName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraShakeAssetEditorToolkit.h, строка 54 · prototype

```
FText UE::Cameras::FCameraShakeAssetEditorToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110307)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-111321"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::GetToolkitFName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraShakeAssetEditorToolkit.h, строка 55 · prototype

```
FName UE::Cameras::FCameraShakeAssetEditorToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110308)

<a id="sym-111322"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::GetWorldCentricTabPrefix

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraShakeAssetEditorToolkit.h, строка 56 · prototype

```
FString UE::Cameras::FCameraShakeAssetEditorToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110309)

<a id="sym-111323"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::GetWorldCentricTabColorScale

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraShakeAssetEditorToolkit.h, строка 57 · prototype

```
FLinearColor UE::Cameras::FCameraShakeAssetEditorToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110310)

<a id="sym-111324"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::AddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraShakeAssetEditorToolkit.h, строка 60 · prototype

```
void UE::Cameras::FCameraShakeAssetEditorToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0111.md#sym-110275)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-111325"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::GetReferencerName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraShakeAssetEditorToolkit.h, строка 61 · prototype

```
FString UE::Cameras::FCameraShakeAssetEditorToolkit::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110276)

<a id="sym-111326"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::NotifyPostChange

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraShakeAssetEditorToolkit.h, строка 64 · prototype

```
void UE::Cameras::FCameraShakeAssetEditorToolkit::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0111.md#sym-110299)

Комментарий исходника

```
FNotifyHook interface
```

<a id="sym-111327"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::SpawnTab_CameraShakeEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraShakeAssetEditorToolkit.h, строка 68 · prototype

```
TSharedRef<SDockTab> UE::Cameras::FCameraShakeAssetEditorToolkit::SpawnTab_CameraShakeEditor(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0111.md#sym-110281)

<a id="sym-111328"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::SpawnTab_Details

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraShakeAssetEditorToolkit.h, строка 69 · prototype

```
TSharedRef<SDockTab> UE::Cameras::FCameraShakeAssetEditorToolkit::SpawnTab_Details(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0111.md#sym-110282)

<a id="sym-111329"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::SpawnTab_Search

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraShakeAssetEditorToolkit.h, строка 70 · prototype

```
TSharedRef<SDockTab> UE::Cameras::FCameraShakeAssetEditorToolkit::SpawnTab_Search(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0111.md#sym-110283)

<a id="sym-111330"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::SpawnTab_Messages

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraShakeAssetEditorToolkit.h, строка 71 · prototype

```
TSharedRef<SDockTab> UE::Cameras::FCameraShakeAssetEditorToolkit::SpawnTab_Messages(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0111.md#sym-110284)

<a id="sym-111331"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::SpawnTab_Toolbox

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraShakeAssetEditorToolkit.h, строка 72 · prototype

```
TSharedRef<SDockTab> UE::Cameras::FCameraShakeAssetEditorToolkit::SpawnTab_Toolbox(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0111.md#sym-110285)

<a id="sym-111332"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::SpawnTab_InterfaceParameters

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraShakeAssetEditorToolkit.h, строка 73 · prototype

```
TSharedRef<SDockTab> UE::Cameras::FCameraShakeAssetEditorToolkit::SpawnTab_InterfaceParameters(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0111.md#sym-110286)

<a id="sym-111333"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::CreateNodeGraphEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraShakeAssetEditorToolkit.h, строка 75 · prototype

```
void UE::Cameras::FCameraShakeAssetEditorToolkit::CreateNodeGraphEditor()
```

[Разбор связанной реализации](symbols-0111.md#sym-110289)

<a id="sym-111334"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::DiscardNodeGraphEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraShakeAssetEditorToolkit.h, строка 76 · prototype

```
void UE::Cameras::FCameraShakeAssetEditorToolkit::DiscardNodeGraphEditor()
```

[Разбор связанной реализации](symbols-0111.md#sym-110290)

<a id="sym-111335"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::GetCameraShakeAssetName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraShakeAssetEditorToolkit.h, строка 78 · prototype

```
FText UE::Cameras::FCameraShakeAssetEditorToolkit::GetCameraShakeAssetName() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110278)

<a id="sym-111336"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::IsGraphEditorEnabled

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraShakeAssetEditorToolkit.h, строка 79 · prototype

```
bool UE::Cameras::FCameraShakeAssetEditorToolkit::IsGraphEditorEnabled() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110279)

<a id="sym-111337"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::OnCameraObjectInterfaceParameterSelected

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraShakeAssetEditorToolkit.h, строка 81 · prototype

```
void UE::Cameras::FCameraShakeAssetEditorToolkit::OnCameraObjectInterfaceParameterSelected(UCameraObjectInterfaceParameterBase * Object)
```

[Разбор связанной реализации](symbols-0111.md#sym-110300)

<a id="sym-111338"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::OnBuild

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraShakeAssetEditorToolkit.h, строка 83 · prototype

```
void UE::Cameras::FCameraShakeAssetEditorToolkit::OnBuild()
```

[Разбор связанной реализации](symbols-0111.md#sym-110301)

<a id="sym-111339"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::OnFindInCameraShake

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraShakeAssetEditorToolkit.h, строка 84 · prototype

```
void UE::Cameras::FCameraShakeAssetEditorToolkit::OnFindInCameraShake()
```

[Разбор связанной реализации](symbols-0111.md#sym-110302)

<a id="sym-111340"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::OnGetGraphsToSearch

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraShakeAssetEditorToolkit.h, строка 86 · prototype

```
void UE::Cameras::FCameraShakeAssetEditorToolkit::OnGetGraphsToSearch(TArray<FFindInObjectTreeGraphSource> & OutSources)
```

[Разбор связанной реализации](symbols-0111.md#sym-110303)

<a id="sym-111341"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::OnJumpToNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraShakeAssetEditorToolkit.h, строка 87 · prototype

```
void UE::Cameras::FCameraShakeAssetEditorToolkit::OnJumpToNode(UEdGraphNode * Node,FName PinName)
```

[Разбор связанной реализации](symbols-0111.md#sym-110304)

<a id="sym-111342"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::OnJumpToObject

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraShakeAssetEditorToolkit.h, строка 89 · prototype

```
void UE::Cameras::FCameraShakeAssetEditorToolkit::OnJumpToObject(UObject * Object,FName PropertyName)
```

[Разбор связанной реализации](symbols-0111.md#sym-110305)

<a id="sym-111343"></a>

## UE::Cameras::FCameraShakeAssetEditorToolkit::OnFocusHome

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraShakeAssetEditorToolkit.h, строка 90 · prototype

```
void UE::Cameras::FCameraShakeAssetEditorToolkit::OnFocusHome()
```

[Разбор связанной реализации](symbols-0111.md#sym-110306)

<a id="sym-111344"></a>

## UE::Cameras::FCameraSharedTransitionsAssetEditorMode::FCameraSharedTransitionsAssetEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraSharedTransitionsAssetEditorMode.h, строка 25 · prototype

```
UE::Cameras::FCameraSharedTransitionsAssetEditorMode::FCameraSharedTransitionsAssetEditorMode(UCameraAsset * InCameraAsset)
```

[Разбор связанной реализации](symbols-0111.md#sym-110314)

<a id="sym-111345"></a>

## UE::Cameras::FCameraSharedTransitionsAssetEditorMode::OnGetGraphsToSearch

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraSharedTransitionsAssetEditorMode.h, строка 27 · prototype

```
void UE::Cameras::FCameraSharedTransitionsAssetEditorMode::OnGetGraphsToSearch(TArray<FFindInObjectTreeGraphSource> & OutSources)
```

[Разбор связанной реализации](symbols-0111.md#sym-110317)

<a id="sym-111346"></a>

## UE::Cameras::FCameraSharedTransitionsAssetEditorMode::JumpToNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraSharedTransitionsAssetEditorMode.h, строка 28 · prototype

```
void UE::Cameras::FCameraSharedTransitionsAssetEditorMode::JumpToNode(UEdGraphNode * InNode,FName InPinName)
```

[Разбор связанной реализации](symbols-0111.md#sym-110318)

<a id="sym-111347"></a>

## UE::Cameras::FCameraSharedTransitionsAssetEditorMode::JumpToObject

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraSharedTransitionsAssetEditorMode.h, строка 29 · prototype

```
bool UE::Cameras::FCameraSharedTransitionsAssetEditorMode::JumpToObject(UObject * InObject,FName InPropertyName)
```

[Разбор связанной реализации](symbols-0111.md#sym-110319)

<a id="sym-111348"></a>

## UE::Cameras::FCameraSharedTransitionsAssetEditorMode::OnActivateMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraSharedTransitionsAssetEditorMode.h, строка 33 · prototype

```
void UE::Cameras::FCameraSharedTransitionsAssetEditorMode::OnActivateMode(const FAssetEditorModeActivateParams & InParams)
```

[Разбор связанной реализации](symbols-0111.md#sym-110315)

<a id="sym-111349"></a>

## UE::Cameras::FCameraSharedTransitionsAssetEditorMode::OnDeactivateMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraSharedTransitionsAssetEditorMode.h, строка 34 · prototype

```
void UE::Cameras::FCameraSharedTransitionsAssetEditorMode::OnDeactivateMode(const FAssetEditorModeDeactivateParams & InParams)
```

[Разбор связанной реализации](symbols-0111.md#sym-110316)

<a id="sym-111350"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::FCameraVariableCollectionEditorToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraVariableCollectionEditorToolkit.h, строка 31 · prototype

```
UE::Cameras::FCameraVariableCollectionEditorToolkit::FCameraVariableCollectionEditorToolkit(UCameraVariableCollectionEditor * InOwningAssetEditor)
```

[Разбор связанной реализации](symbols-0111.md#sym-110320)

<a id="sym-111351"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::~FCameraVariableCollectionEditorToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraVariableCollectionEditorToolkit.h, строка 32 · prototype

```
UE::Cameras::FCameraVariableCollectionEditorToolkit::~FCameraVariableCollectionEditorToolkit()
```

[Разбор связанной реализации](symbols-0111.md#sym-110321)

<a id="sym-111352"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::FocusWindow

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraVariableCollectionEditorToolkit.h, строка 35 · prototype

```
void UE::Cameras::FCameraVariableCollectionEditorToolkit::FocusWindow(UObject * ObjectToFocusOn=nullptr)
```

[Разбор связанной реализации](symbols-0111.md#sym-110342)

Комментарий исходника

```
IAssetEditorInstance interface
```

<a id="sym-111353"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::RegisterTabSpawners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraVariableCollectionEditorToolkit.h, строка 40 · prototype

```
void UE::Cameras::FCameraVariableCollectionEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0111.md#sym-110322)

Комментарий исходника

```
FBaseAssetToolkit interface
```

<a id="sym-111354"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::UnregisterTabSpawners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraVariableCollectionEditorToolkit.h, строка 41 · prototype

```
void UE::Cameras::FCameraVariableCollectionEditorToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0111.md#sym-110324)

<a id="sym-111355"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::CreateWidgets

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraVariableCollectionEditorToolkit.h, строка 42 · prototype

```
void UE::Cameras::FCameraVariableCollectionEditorToolkit::CreateWidgets()
```

[Разбор связанной реализации](symbols-0111.md#sym-110325)

<a id="sym-111356"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::RegisterToolbar

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraVariableCollectionEditorToolkit.h, строка 43 · prototype

```
void UE::Cameras::FCameraVariableCollectionEditorToolkit::RegisterToolbar()
```

[Разбор связанной реализации](symbols-0111.md#sym-110326)

<a id="sym-111357"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::InitToolMenuContext

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraVariableCollectionEditorToolkit.h, строка 44 · prototype

```
void UE::Cameras::FCameraVariableCollectionEditorToolkit::InitToolMenuContext(FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-0111.md#sym-110328)

<a id="sym-111358"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::PostInitAssetEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraVariableCollectionEditorToolkit.h, строка 45 · prototype

```
void UE::Cameras::FCameraVariableCollectionEditorToolkit::PostInitAssetEditor()
```

[Разбор связанной реализации](symbols-0111.md#sym-110329)

<a id="sym-111359"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::PostRegenerateMenusAndToolbars

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraVariableCollectionEditorToolkit.h, строка 46 · prototype

```
void UE::Cameras::FCameraVariableCollectionEditorToolkit::PostRegenerateMenusAndToolbars()
```

[Разбор связанной реализации](symbols-0111.md#sym-110330)

<a id="sym-111360"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::GetBaseToolkitName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraVariableCollectionEditorToolkit.h, строка 49 · prototype

```
FText UE::Cameras::FCameraVariableCollectionEditorToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110331)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-111361"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::GetToolkitFName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraVariableCollectionEditorToolkit.h, строка 50 · prototype

```
FName UE::Cameras::FCameraVariableCollectionEditorToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110332)

<a id="sym-111362"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::GetWorldCentricTabPrefix

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraVariableCollectionEditorToolkit.h, строка 51 · prototype

```
FString UE::Cameras::FCameraVariableCollectionEditorToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110333)

<a id="sym-111363"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::GetWorldCentricTabColorScale

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraVariableCollectionEditorToolkit.h, строка 52 · prototype

```
FLinearColor UE::Cameras::FCameraVariableCollectionEditorToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110334)

<a id="sym-111364"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::PostUndo

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraVariableCollectionEditorToolkit.h, строка 55 · prototype

```
void UE::Cameras::FCameraVariableCollectionEditorToolkit::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0111.md#sym-110343)

Комментарий исходника

```
FEditorUndoClient interface
```

<a id="sym-111365"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::PostRedo

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraVariableCollectionEditorToolkit.h, строка 56 · prototype

```
void UE::Cameras::FCameraVariableCollectionEditorToolkit::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0111.md#sym-110344)

<a id="sym-111366"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::AddReferencedObjects

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraVariableCollectionEditorToolkit.h, строка 59 · prototype

```
void UE::Cameras::FCameraVariableCollectionEditorToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0111.md#sym-110345)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-111367"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::GetReferencerName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraVariableCollectionEditorToolkit.h, строка 60 · prototype

```
FString UE::Cameras::FCameraVariableCollectionEditorToolkit::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110346)

<a id="sym-111368"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::SpawnTab_VariableCollectionEditor

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraVariableCollectionEditorToolkit.h, строка 64 · prototype

```
TSharedRef<SDockTab> UE::Cameras::FCameraVariableCollectionEditorToolkit::SpawnTab_VariableCollectionEditor(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0111.md#sym-110323)

<a id="sym-111369"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::GenerateAddNewVariableMenu

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraVariableCollectionEditorToolkit.h, строка 66 · prototype

```
void UE::Cameras::FCameraVariableCollectionEditorToolkit::GenerateAddNewVariableMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0111.md#sym-110327)

<a id="sym-111370"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::OnCreateVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraVariableCollectionEditorToolkit.h, строка 68 · prototype

```
void UE::Cameras::FCameraVariableCollectionEditorToolkit::OnCreateVariable(TSubclassOf<UCameraVariableAsset> InVariableClass)
```

[Разбор связанной реализации](symbols-0111.md#sym-110335)

<a id="sym-111371"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::OnRenameVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraVariableCollectionEditorToolkit.h, строка 70 · prototype

```
void UE::Cameras::FCameraVariableCollectionEditorToolkit::OnRenameVariable()
```

[Разбор связанной реализации](symbols-0111.md#sym-110337)

<a id="sym-111372"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::CanRenameVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraVariableCollectionEditorToolkit.h, строка 71 · prototype

```
bool UE::Cameras::FCameraVariableCollectionEditorToolkit::CanRenameVariable()
```

[Разбор связанной реализации](symbols-0111.md#sym-110338)

<a id="sym-111373"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::OnDeleteVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraVariableCollectionEditorToolkit.h, строка 73 · prototype

```
void UE::Cameras::FCameraVariableCollectionEditorToolkit::OnDeleteVariable()
```

[Разбор связанной реализации](symbols-0111.md#sym-110339)

<a id="sym-111374"></a>

## UE::Cameras::FCameraVariableCollectionEditorToolkit::CanDeleteVariable

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CameraVariableCollectionEditorToolkit.h, строка 74 · prototype

```
bool UE::Cameras::FCameraVariableCollectionEditorToolkit::CanDeleteVariable()
```

[Разбор связанной реализации](symbols-0111.md#sym-110341)

<a id="sym-111375"></a>

## UE::Cameras::FCurveEditorToolkit::FCurveEditorToolkit

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CurveEditorToolkit.h, строка 33 · prototype

```
UE::Cameras::FCurveEditorToolkit::FCurveEditorToolkit()
```

[Разбор связанной реализации](symbols-0111.md#sym-110347)

<a id="sym-111376"></a>

## UE::Cameras::FCurveEditorToolkit::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CurveEditorToolkit.h, строка 36 · prototype

```
void UE::Cameras::FCurveEditorToolkit::Initialize()
```

[Разбор связанной реализации](symbols-0111.md#sym-110348)

Комментарий исходника

```
Initializes the toolkit and creates the curve editor.
```

<a id="sym-111377"></a>

## UE::Cameras::FCurveEditorToolkit::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CurveEditorToolkit.h, строка 38 · prototype

```
void UE::Cameras::FCurveEditorToolkit::Initialize(TArrayView<UObject * > InCurveOwners)
```

[Разбор связанной реализации](symbols-0111.md#sym-110349)

Комментарий исходника

```
Initializes the toolkit and creates the curve editor, plus adds curves from the given objects.
```

<a id="sym-111378"></a>

## UE::Cameras::FCurveEditorToolkit::IsInitialized

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CurveEditorToolkit.h, строка 41 · function

```
bool UE::Cameras::FCurveEditorToolkit::IsInitialized() const
```

Возвращает результат CurveEditor.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает CurveEditor.IsValid()
```

<a id="sym-111379"></a>

## UE::Cameras::FCurveEditorToolkit::Shutdown

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CurveEditorToolkit.h, строка 44 · prototype

```
void UE::Cameras::FCurveEditorToolkit::Shutdown()
```

[Разбор связанной реализации](symbols-0111.md#sym-110350)

Комментарий исходника

```
Removes all curves and destroys the curve editor.
```

<a id="sym-111380"></a>

## UE::Cameras::FCurveEditorToolkit::AddCurveOwner

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CurveEditorToolkit.h, строка 50 · prototype

```
void UE::Cameras::FCurveEditorToolkit::AddCurveOwner(UObject * InCurveOwner)
```

[Разбор связанной реализации](symbols-0111.md#sym-110351)

Комментарий исходника

```
Adds curves for any curve property on the given object. If the object doesn't have any recognizable
curve properties, nothing happens.
```

<a id="sym-111381"></a>

## UE::Cameras::FCurveEditorToolkit::AddCurveOwners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CurveEditorToolkit.h, строка 55 · prototype

```
void UE::Cameras::FCurveEditorToolkit::AddCurveOwners(TArrayView<UObject * > InCurveOwners)
```

[Разбор связанной реализации](symbols-0111.md#sym-110352)

Комментарий исходника

```
Adds curves for any curve property on the given objects. If the object doesn't have any recognizable
curve properties, nothing happens.
```

<a id="sym-111382"></a>

## UE::Cameras::FCurveEditorToolkit::RemoveCurveOwner

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CurveEditorToolkit.h, строка 59 · prototype

```
void UE::Cameras::FCurveEditorToolkit::RemoveCurveOwner(UObject * InCurveOwner)
```

[Разбор связанной реализации](symbols-0111.md#sym-110353)

Комментарий исходника

```
Removes any existing curves belonging to the given object.
```

<a id="sym-111383"></a>

## UE::Cameras::FCurveEditorToolkit::RemoveAllCurveOwners

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CurveEditorToolkit.h, строка 62 · prototype

```
void UE::Cameras::FCurveEditorToolkit::RemoveAllCurveOwners()
```

[Разбор связанной реализации](symbols-0111.md#sym-110354)

Комментарий исходника

```
Removes all curves from all curve owners.
```

<a id="sym-111384"></a>

## UE::Cameras::FCurveEditorToolkit::SelectCurves

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CurveEditorToolkit.h, строка 65 · prototype

```
void UE::Cameras::FCurveEditorToolkit::SelectCurves(UObject * InCurveOwner,FName InPropertyName)
```

[Разбор связанной реализации](symbols-0111.md#sym-110355)

Комментарий исходника

```
Selects the curves associated with the given object and property name.
```

<a id="sym-111385"></a>

## UE::Cameras::FCurveEditorToolkit::GetCurveEditorWidget

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CurveEditorToolkit.h, строка 68 · function

```
TSharedPtr<SWidget> UE::Cameras::FCurveEditorToolkit::GetCurveEditorWidget() const
```

AST · строки 68–68

```
68 Возвращает CurveEditorWidget
```

<a id="sym-111386"></a>

## UE::Cameras::FCurveEditorToolkit::AddCurves

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CurveEditorToolkit.h, строка 72 · prototype

```
void UE::Cameras::FCurveEditorToolkit::AddCurves(UObject * InObject)
```

[Разбор связанной реализации](symbols-0111.md#sym-110356)

<a id="sym-111387"></a>

## UE::Cameras::FCurveEditorToolkit::AddTreeItem

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/CurveEditorToolkit.h, строка 73 · prototype

```
FCurveEditorTreeItem * UE::Cameras::FCurveEditorToolkit::AddTreeItem(FCurveEditorTreeItemID ParentID,FCurvePropertyInfo && CurveInfo)
```

[Разбор связанной реализации](symbols-0111.md#sym-110358)

<a id="sym-111388"></a>

## UE::Cameras::FSingleCameraDirectorAssetEditorMode::CreateInstance

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/SingleCameraDirectorAssetEditorMode.h, строка 17 · prototype

```
TSharedPtr<FCameraDirectorAssetEditorMode> UE::Cameras::FSingleCameraDirectorAssetEditorMode::CreateInstance(UCameraAsset * InCameraAsset)
```

[Разбор связанной реализации](symbols-0111.md#sym-110359)

<a id="sym-111389"></a>

## UE::Cameras::FSingleCameraDirectorAssetEditorMode::FSingleCameraDirectorAssetEditorMode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/SingleCameraDirectorAssetEditorMode.h, строка 19 · prototype

```
UE::Cameras::FSingleCameraDirectorAssetEditorMode::FSingleCameraDirectorAssetEditorMode(UCameraAsset * InCameraAsset)
```

[Разбор связанной реализации](symbols-0111.md#sym-110360)

<a id="sym-111390"></a>

## UE::Cameras::FStandardToolkitLayout::FStandardToolkitLayout

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/StandardToolkitLayout.h, строка 24 · prototype

```
UE::Cameras::FStandardToolkitLayout::FStandardToolkitLayout(FName LayoutName)
```

[Разбор связанной реализации](symbols-0111.md#sym-110361)

<a id="sym-111391"></a>

## UE::Cameras::FStandardToolkitLayout::GetLayout

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/StandardToolkitLayout.h, строка 26 · prototype

```
TSharedPtr<FTabManager::FLayout> UE::Cameras::FStandardToolkitLayout::GetLayout() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110362)

<a id="sym-111392"></a>

## UE::Cameras::FStandardToolkitLayout::AddLeftTab

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/StandardToolkitLayout.h, строка 28 · prototype

```
void UE::Cameras::FStandardToolkitLayout::AddLeftTab(FName InTabId,ETabState::Type InTabState=ETabState::OpenedTab)
```

[Разбор связанной реализации](symbols-0111.md#sym-110364)

<a id="sym-111393"></a>

## UE::Cameras::FStandardToolkitLayout::AddRightTab

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/StandardToolkitLayout.h, строка 29 · prototype

```
void UE::Cameras::FStandardToolkitLayout::AddRightTab(FName InTabId,ETabState::Type InTabState=ETabState::OpenedTab)
```

[Разбор связанной реализации](symbols-0111.md#sym-110365)

<a id="sym-111394"></a>

## UE::Cameras::FStandardToolkitLayout::AddBottomTab

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/StandardToolkitLayout.h, строка 30 · prototype

```
void UE::Cameras::FStandardToolkitLayout::AddBottomTab(FName InTabId,ETabState::Type InTabState=ETabState::OpenedTab)
```

[Разбор связанной реализации](symbols-0111.md#sym-110366)

<a id="sym-111395"></a>

## UE::Cameras::FStandardToolkitLayout::AddCenterTab

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/StandardToolkitLayout.h, строка 31 · prototype

```
void UE::Cameras::FStandardToolkitLayout::AddCenterTab(FName InTabId,ETabState::Type InTabState=ETabState::OpenedTab)
```

[Разбор связанной реализации](symbols-0111.md#sym-110367)

<a id="sym-111396"></a>

## UE::Cameras::FStandardToolkitLayout::BuildLayout

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Toolkits/StandardToolkitLayout.h, строка 35 · prototype

```
void UE::Cameras::FStandardToolkitLayout::BuildLayout()
```

[Разбор связанной реализации](symbols-0111.md#sym-110363)

<a id="sym-111397"></a>

## UE::Cameras::SCameraFamilyShortcutBar::SLATE_BEGIN_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Widgets/SCameraFamilyShortcutBar.h, строка 20 · function

```
UE::Cameras::SCameraFamilyShortcutBar::SLATE_BEGIN_ARGS(SCameraFamilyShortcutBar)
```

AST · строки 20–21

```
21 Пустое тело функции.
```

<a id="sym-111398"></a>

## UE::Cameras::SCameraFamilyShortcutBar::SLATE_END_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Widgets/SCameraFamilyShortcutBar.h, строка 22 · prototype

```
UE::Cameras::SCameraFamilyShortcutBar::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-111399"></a>

## UE::Cameras::SCameraFamilyShortcutBar::BuildShortcuts

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Widgets/SCameraFamilyShortcutBar.h, строка 28 · prototype

```
void UE::Cameras::SCameraFamilyShortcutBar::BuildShortcuts()
```

[Разбор связанной реализации](symbols-0111.md#sym-110474)

<a id="sym-111400"></a>

## UE::Cameras::DECLARE_DELEGATE_OneParam

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Widgets/SDeleteCameraObjectDialog.h, строка 13 · prototype

```
UE::Cameras::DECLARE_DELEGATE_OneParam(FOnDeletedObject,UObject *)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDeletedObject,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-111401"></a>

## UE::Cameras::SDeleteCameraObjectDialog::SLATE_BEGIN_ARGS

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Widgets/SDeleteCameraObjectDialog.h, строка 22 · function

```
UE::Cameras::SDeleteCameraObjectDialog::SLATE_BEGIN_ARGS(SDeleteCameraObjectDialog)
```

AST · строки 22–24

```
23 Инициализирует — : _RenameObjectsAsTrash(false)
24 Пустое тело функции.
```

<a id="sym-111402"></a>

## UE::Cameras::SDeleteCameraObjectDialog::SLATE_ARGUMENT

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Widgets/SDeleteCameraObjectDialog.h, строка 26 · prototype

```
UE::Cameras::SDeleteCameraObjectDialog::SLATE_ARGUMENT(TWeakPtr<SWindow>,ParentWindow)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The modal window containing this dialog.
```

<a id="sym-111403"></a>

## UE::Cameras::SDeleteCameraObjectDialog::ShouldPerformDelete

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Widgets/SDeleteCameraObjectDialog.h, строка 37 · prototype

```
bool UE::Cameras::SDeleteCameraObjectDialog::ShouldPerformDelete() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110476)

<a id="sym-111404"></a>

## UE::Cameras::SDeleteCameraObjectDialog::PerformReferenceReplacement

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Widgets/SDeleteCameraObjectDialog.h, строка 38 · prototype

```
void UE::Cameras::SDeleteCameraObjectDialog::PerformReferenceReplacement()
```

[Разбор связанной реализации](symbols-0111.md#sym-110477)

<a id="sym-111405"></a>

## UE::Cameras::SDeleteCameraObjectDialog::RenameObjectAsTrash

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Widgets/SDeleteCameraObjectDialog.h, строка 42 · prototype

```
void UE::Cameras::SDeleteCameraObjectDialog::RenameObjectAsTrash(FString & InOutName)
```

[Разбор связанной реализации](symbols-0111.md#sym-110495)

<a id="sym-111406"></a>

## UE::Cameras::SDeleteCameraObjectDialog::MakeTrashName

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Widgets/SDeleteCameraObjectDialog.h, строка 43 · prototype

```
FString UE::Cameras::SDeleteCameraObjectDialog::MakeTrashName(const FString & InName)
```

[Разбор связанной реализации](symbols-0111.md#sym-110496)

<a id="sym-111407"></a>

## UE::Cameras::SDeleteCameraObjectDialog::Tick

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Widgets/SDeleteCameraObjectDialog.h, строка 48 · prototype

```
void UE::Cameras::SDeleteCameraObjectDialog::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0111.md#sym-110478)

Комментарий исходника

```
SCompoundWidget interface.
```

<a id="sym-111408"></a>

## UE::Cameras::SDeleteCameraObjectDialog::OnKeyDown

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Widgets/SDeleteCameraObjectDialog.h, строка 49 · prototype

```
FReply UE::Cameras::SDeleteCameraObjectDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0111.md#sym-110479)

<a id="sym-111409"></a>

## UE::Cameras::SDeleteCameraObjectDialog::StartScanning

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Widgets/SDeleteCameraObjectDialog.h, строка 53 · prototype

```
void UE::Cameras::SDeleteCameraObjectDialog::StartScanning()
```

[Разбор связанной реализации](symbols-0111.md#sym-110480)

<a id="sym-111410"></a>

## UE::Cameras::SDeleteCameraObjectDialog::ScanNextObject

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Widgets/SDeleteCameraObjectDialog.h, строка 54 · prototype

```
void UE::Cameras::SDeleteCameraObjectDialog::ScanNextObject(IAssetRegistry & AssetRegistry)
```

[Разбор связанной реализации](symbols-0111.md#sym-110481)

<a id="sym-111411"></a>

## UE::Cameras::SDeleteCameraObjectDialog::ScanNextReferencingPackage

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Widgets/SDeleteCameraObjectDialog.h, строка 55 · prototype

```
void UE::Cameras::SDeleteCameraObjectDialog::ScanNextReferencingPackage()
```

[Разбор связанной реализации](symbols-0111.md#sym-110482)

<a id="sym-111412"></a>

## UE::Cameras::SDeleteCameraObjectDialog::FinishScanning

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Widgets/SDeleteCameraObjectDialog.h, строка 56 · prototype

```
void UE::Cameras::SDeleteCameraObjectDialog::FinishScanning()
```

[Разбор связанной реализации](symbols-0111.md#sym-110483)

<a id="sym-111413"></a>

## UE::Cameras::SDeleteCameraObjectDialog::GetProgressBarPercent

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Widgets/SDeleteCameraObjectDialog.h, строка 58 · prototype

```
TOptional<float> UE::Cameras::SDeleteCameraObjectDialog::GetProgressBarPercent() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110484)

<a id="sym-111414"></a>

## UE::Cameras::SDeleteCameraObjectDialog::BuildReferencerAssetPicker

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Widgets/SDeleteCameraObjectDialog.h, строка 60 · prototype

```
TSharedRef<SWidget> UE::Cameras::SDeleteCameraObjectDialog::BuildReferencerAssetPicker()
```

[Разбор связанной реализации](symbols-0111.md#sym-110488)

<a id="sym-111415"></a>

## UE::Cameras::SDeleteCameraObjectDialog::OnShouldFilterReferencerAsset

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Widgets/SDeleteCameraObjectDialog.h, строка 61 · prototype

```
bool UE::Cameras::SDeleteCameraObjectDialog::OnShouldFilterReferencerAsset(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0111.md#sym-110489)

<a id="sym-111416"></a>

## UE::Cameras::SDeleteCameraObjectDialog::GetNoReferencesVisibility

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Widgets/SDeleteCameraObjectDialog.h, строка 63 · prototype

```
EVisibility UE::Cameras::SDeleteCameraObjectDialog::GetNoReferencesVisibility() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110485)

<a id="sym-111417"></a>

## UE::Cameras::SDeleteCameraObjectDialog::GetReferencesVisiblity

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Widgets/SDeleteCameraObjectDialog.h, строка 64 · prototype

```
EVisibility UE::Cameras::SDeleteCameraObjectDialog::GetReferencesVisiblity() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110486)

<a id="sym-111418"></a>

## UE::Cameras::SDeleteCameraObjectDialog::GetProgressBarVisibility

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Widgets/SDeleteCameraObjectDialog.h, строка 65 · prototype

```
EVisibility UE::Cameras::SDeleteCameraObjectDialog::GetProgressBarVisibility() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110487)

<a id="sym-111419"></a>

## UE::Cameras::SDeleteCameraObjectDialog::OnAssetsActivated

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Widgets/SDeleteCameraObjectDialog.h, строка 67 · prototype

```
void UE::Cameras::SDeleteCameraObjectDialog::OnAssetsActivated(const TArray<FAssetData> & ActivatedAssets,EAssetTypeActivationMethod::Type ActivationMethod)
```

[Разбор связанной реализации](symbols-0111.md#sym-110490)

<a id="sym-111420"></a>

## UE::Cameras::SDeleteCameraObjectDialog::IsDeleteEnabled

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Widgets/SDeleteCameraObjectDialog.h, строка 68 · prototype

```
bool UE::Cameras::SDeleteCameraObjectDialog::IsDeleteEnabled() const
```

[Разбор связанной реализации](symbols-0111.md#sym-110491)

<a id="sym-111421"></a>

## UE::Cameras::SDeleteCameraObjectDialog::OnDeleteClicked

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Widgets/SDeleteCameraObjectDialog.h, строка 69 · prototype

```
FReply UE::Cameras::SDeleteCameraObjectDialog::OnDeleteClicked()
```

[Разбор связанной реализации](symbols-0111.md#sym-110492)

<a id="sym-111422"></a>

## UE::Cameras::SDeleteCameraObjectDialog::OnCancelClicked

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Widgets/SDeleteCameraObjectDialog.h, строка 70 · prototype

```
FReply UE::Cameras::SDeleteCameraObjectDialog::OnCancelClicked()
```

[Разбор связанной реализации](symbols-0111.md#sym-110493)

<a id="sym-111423"></a>

## UE::Cameras::SDeleteCameraObjectDialog::CloseWindow

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasEditor/Public/Widgets/SDeleteCameraObjectDialog.h, строка 72 · prototype

```
void UE::Cameras::SDeleteCameraObjectDialog::CloseWindow()
```

[Разбор связанной реализации](symbols-0111.md#sym-110494)

<a id="sym-111424"></a>

## UK2Node_CameraRigBase::UK2Node_CameraRigBase

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_CameraRigBase.cpp, строка 30 · function

```
UK2Node_CameraRigBase::UK2Node_CameraRigBase(const FObjectInitializer & ObjectInit)
```

AST · строки 30–36

```
31 Инициализирует — : Super(ObjectInit)
33 Объявляет — using namespace UE::Cameras;
35 Вызывает FGameplayCamerasDelegates::OnCameraRigAssetBuilt().AddUObject(this, &UK2Node_CameraRigBase::OnCameraRigAssetBuilt)
```

<a id="sym-111425"></a>

## UK2Node_CameraRigBase::BeginDestroy

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_CameraRigBase.cpp, строка 38 · function

```
void UK2Node_CameraRigBase::BeginDestroy()
```

AST · строки 38–45

```
40 Объявляет — using namespace UE::Cameras;
42 Вызывает FGameplayCamerasDelegates::OnCameraRigAssetBuilt().RemoveAll(this)
44 Вызывает Super::BeginDestroy()
```

<a id="sym-111426"></a>

## UK2Node_CameraRigBase::AllocateDefaultPins

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_CameraRigBase.cpp, строка 47 · function

```
void UK2Node_CameraRigBase::AllocateDefaultPins()
```

AST · строки 47–62

```
49 Объявляет — using namespace UE::Cameras;
51 Если (!IsNodePure())
54   Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Execute)
55   Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Then)
59 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Struct, FBlueprintCameraEvaluationDataRef::StaticStruct(), CameraNodeEvaluationResultPinName)
61 Вызывает Super::AllocateDefaultPins()
```

<a id="sym-111427"></a>

## UK2Node_CameraRigBase::ValidateNodeDuringCompilation

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_CameraRigBase.cpp, строка 64 · function

```
void UK2Node_CameraRigBase::ValidateNodeDuringCompilation(FCompilerResultsLog & MessageLog) const
```

AST · строки 64–73

```
66 Вызывает Super::ValidateNodeDuringCompilation(MessageLog)
68 Если (!CameraRig)
70   Объявляет — const FText MessageText = LOCTEXT("MissingCameraRig", "Invalid camera rig reference inside node @@");
71   Вызывает MessageLog.Error(*MessageText.ToString(), this)
```

<a id="sym-111428"></a>

## UK2Node_CameraRigBase::CanJumpToDefinition

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_CameraRigBase.cpp, строка 75 · function

```
bool UK2Node_CameraRigBase::CanJumpToDefinition() const
```

Результат определяет оператор != для левого операнда CameraRig и правого операнда nullptr.

AST · строки 75–78

```
77 Возвращает CameraRig != nullptr
```

<a id="sym-111429"></a>

## UK2Node_CameraRigBase::JumpToDefinition

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_CameraRigBase.cpp, строка 80 · function

```
void UK2Node_CameraRigBase::JumpToDefinition() const
```

AST · строки 80–86

```
82 Если (CameraRig)
84   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(CameraRig)
```

<a id="sym-111430"></a>

## UK2Node_CameraRigBase::GetMenuCategory

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_CameraRigBase.cpp, строка 88 · function

```
FText UK2Node_CameraRigBase::GetMenuCategory() const
```

AST · строки 88–94

```
90 Объявляет — const FText BaseCategoryString = FEditorCategoryUtils::BuildCategoryString( FCommonEditorCategory::Gameplay, LOCTEXT("CameraRigAssetsEditorCategory", "Camera Rigs"));
93 Возвращает BaseCategoryString
```

<a id="sym-111431"></a>

## UK2Node_CameraRigBase::GetMenuActions

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_CameraRigBase.cpp, строка 96 · function

```
void UK2Node_CameraRigBase::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 96–118

```
98 Объявляет — UClass* ActionKey = GetClass();
99 Если (ActionRegistrar.IsOpenForRegistration(ActionKey))
101   Объявляет — FARFilter Filter;
102   Вызывает Filter.ClassPaths.Add(UCameraRigAsset::StaticClass()->GetClassPathName())
104   Объявляет — TArray<FAssetData> CameraRigAssetDatas;
105   Объявляет — IAssetRegistry& AssetRegistry = FAssetRegistryModule::GetRegistry();
106   Вызывает AssetRegistry.GetAssets(Filter, CameraRigAssetDatas)
108   Перебор — for (const FAssetData& CameraRigAssetData : CameraRigAssetDatas)
110     Вызывает GetMenuActions(ActionRegistrar, CameraRigAssetData)
113 Иначе
113   Если (const UCameraRigAsset* CameraRigKeyFilter = Cast<const UCameraRigAsset>(ActionRegistrar.GetActionKeyFilter()))
115     Объявляет — const FAssetData CameraRigAssetData(CameraRigKeyFilter);
116     Вызывает GetMenuActions(ActionRegistrar, CameraRigAssetData)
```

<a id="sym-111432"></a>

## UK2Node_CameraRigBase::GetCameraNodeEvaluationResultPin

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_CameraRigBase.cpp, строка 120 · function

```
UEdGraphPin * UK2Node_CameraRigBase::GetCameraNodeEvaluationResultPin() const
```

Возвращает результат FindPinChecked с аргументами CameraNodeEvaluationResultPinName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает FindPinChecked(CameraNodeEvaluationResultPinName)
```

<a id="sym-111433"></a>

## UK2Node_CameraRigBase::ValidateCameraRigBeforeExpandNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_CameraRigBase.cpp, строка 125 · function

```
bool UK2Node_CameraRigBase::ValidateCameraRigBeforeExpandNode(FKismetCompilerContext & CompilerContext) const
```

AST · строки 125–133

```
127 Если (!CameraRig)
129   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("ErrorMissingCameraRig", "SetCameraRigParameter node @@ doesn't have a valid camera rig set.").ToString(), this)
130   Возвращает false
132 Возвращает true
```

<a id="sym-111434"></a>

## UK2Node_CameraRigBase::OnCameraRigAssetBuilt

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_CameraRigBase.cpp, строка 135 · function

```
void UK2Node_CameraRigBase::OnCameraRigAssetBuilt(const UCameraRigAsset * InBuiltCameraRig)
```

AST · строки 135–141

```
137 Если (CameraRig && CameraRig == InBuiltCameraRig)
139   Вызывает ReconstructNode()
```

<a id="sym-111435"></a>

## UK2Node_CameraRigBase::MakeBlendableParameterPinType

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_CameraRigBase.cpp, строка 143 · function

```
FEdGraphPinType UK2Node_CameraRigBase::MakeBlendableParameterPinType(const UCameraObjectInterfaceBlendableParameter * BlendableParameter)
```

Возвращает результат MakeBlendableParameterPinType с аргументами BlendableParameter->VariableType, BlendableParameter->BlendableStructType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает MakeBlendableParameterPinType(BlendableParameter->VariableType, BlendableParameter->BlendableStructType)
```

<a id="sym-111436"></a>

## UK2Node_CameraRigBase::MakeBlendableParameterPinType

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_CameraRigBase.cpp, строка 148 · function

```
FEdGraphPinType UK2Node_CameraRigBase::MakeBlendableParameterPinType(ECameraVariableType CameraVariableType,const UScriptStruct * BlendableStructType)
```

Возвращает результат UE::Cameras::FCameraVariablePinTypeHelper::GetPinType с аргументами CameraVariableType, BlendableStructType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает UE::Cameras::FCameraVariablePinTypeHelper::GetPinType(CameraVariableType, BlendableStructType)
```

<a id="sym-111437"></a>

## UK2Node_CameraRigBase::MakeDataParameterPinType

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_CameraRigBase.cpp, строка 153 · function

```
FEdGraphPinType UK2Node_CameraRigBase::MakeDataParameterPinType(const UCameraObjectInterfaceDataParameter * DataParameter)
```

Возвращает результат MakeDataParameterPinType с аргументами DataParameter->DataType, DataParameter->DataContainerType, DataParameter->DataTypeObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает MakeDataParameterPinType(DataParameter->DataType, DataParameter->DataContainerType, DataParameter->DataTypeObject)
```

<a id="sym-111438"></a>

## UK2Node_CameraRigBase::MakeDataParameterPinType

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_CameraRigBase.cpp, строка 158 · function

```
FEdGraphPinType UK2Node_CameraRigBase::MakeDataParameterPinType(ECameraContextDataType CameraContextDataType,ECameraContextDataContainerType CameraContextDataContainerType,const UObject * CameraContextDataTypeObject)
```

Возвращает результат UE::Cameras::FCameraContextDataPinTypeHelper::GetPinType с аргументами CameraContextDataType, CameraContextDataContainerType, CameraContextDataTypeObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает UE::Cameras::FCameraContextDataPinTypeHelper::GetPinType(CameraContextDataType, CameraContextDataContainerType, CameraContextDataTypeObject)
```

<a id="sym-111439"></a>

## UK2Node_CameraRigBase::CreateMakeLiteralNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_CameraRigBase.cpp, строка 163 · function

```
UK2Node_CallFunction * UK2Node_CameraRigBase::CreateMakeLiteralNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph,UK2Node * SourceNode,UClass * FunctionLibraryClass,const TCHAR * FunctionName,UEdGraphPin * SourceValuePin)
```

AST · строки 163–177

```
165 Объявляет — UK2Node_CallFunction* MakeLiteralNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(SourceNode, SourceGraph);
166 Вызывает MakeLiteralNode->FunctionReference.SetExternalMember(FunctionName, FunctionLibraryClass)
167 Вызывает MakeLiteralNode->AllocateDefaultPins()
168 Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(MakeLiteralNode, SourceNode)
170 Объявляет — UEdGraphPin* LiteralValuePin = MakeLiteralNode->FindPinChecked(TEXT("Value"));
171 Записывает в LiteralValuePin->DefaultValue значение SourceValuePin->DefaultValue
172 Записывает в LiteralValuePin->DefaultTextValue значение SourceValuePin->DefaultTextValue
173 Записывает в LiteralValuePin->AutogeneratedDefaultValue значение SourceValuePin->AutogeneratedDefaultValue
174 Записывает в LiteralValuePin->DefaultObject значение SourceValuePin->DefaultObject
176 Возвращает MakeLiteralNode
```

<a id="sym-111440"></a>

## UK2Node_CameraRigBase::MakeLiteralValueForPin

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_CameraRigBase.cpp, строка 179 · function

```
UK2Node * UK2Node_CameraRigBase::MakeLiteralValueForPin(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph,UK2Node * SourceNode,UEdGraphPin * SourceValuePin)
```

AST с фрагментами · строки 179–259

```
181 Операция — #define UE_NEW_MAKE_LITERAL_NODE(FunctionLibraryClassName, MakeLiteralFunctionName)\ CreateMakeLiteralNode(\ CompilerContext, SourceGraph, SourceNode,\ FunctionLibraryClassName::StaticClass(), TEXT(#MakeLiteralFunctionName),\ SourceValuePin);
187 Операция — #define UE_CREATE_MAKE_LITERAL_NODE_IF_PIN_CATEGORY(PinCategoryName, MakeLiteralFunctionName)\ if (SourceValuePin->PinType.PinCategory == UEdGraphSchema_K2::PinCategoryName)\ {\ return UE_NEW_MAKE_LITERAL_NODE(UKismetSystemLibrary, MakeLiteralFunctionName);\ }
193 Операция — #define UE_CREATE_MAKE_LITERAL_NODE_IF_PIN_SUB_CATEGORY_OBJECT(SubCategoryObject, MakeLiteralFunctionName)\ if (SourceValuePin->PinType.PinSubCategoryObject == SubCategoryObject)\ {\ return UE_NEW_MAKE_LITERAL_NODE(UCameraRigParameterInteropLibrary, MakeLiteralFunctionName);\ }
201 Вызывает UE_CREATE_MAKE_LITERAL_NODE_IF_PIN_CATEGORY(PC_Boolean, MakeLiteralBool)
202 Вызывает UE_CREATE_MAKE_LITERAL_NODE_IF_PIN_CATEGORY(PC_Text, MakeLiteralText)
203 Вызывает UE_CREATE_MAKE_LITERAL_NODE_IF_PIN_CATEGORY(PC_Int, MakeLiteralInt)
204 Вызывает UE_CREATE_MAKE_LITERAL_NODE_IF_PIN_CATEGORY(PC_Int64, MakeLiteralInt64)
205 Вызывает UE_CREATE_MAKE_LITERAL_NODE_IF_PIN_CATEGORY(PC_Name, MakeLiteralName)
206 Вызывает UE_CREATE_MAKE_LITERAL_NODE_IF_PIN_CATEGORY(PC_String, MakeLiteralString)
207 Вызывает UE_CREATE_MAKE_LITERAL_NODE_IF_PIN_CATEGORY(PC_Text, MakeLiteralText)
209 Вызывает UE_CREATE_MAKE_LITERAL_NODE_IF_PIN_CATEGORY(PC_Float, MakeLiteralFloat)
210 Вызывает UE_CREATE_MAKE_LITERAL_NODE_IF_PIN_CATEGORY(PC_Double, MakeLiteralDouble)
211 Если (SourceValuePin->PinType.PinCategory == UEdGraphSchema_K2::PC_Real && SourceValuePin->PinType.PinSubCategory == UEdGraphSchema_K2::PC_Float)
214   Возвращает UE_NEW_MAKE_LITERAL_NODE(UKismetSystemLibrary, MakeLiteralFloat)
216 Если (SourceValuePin->PinType.PinCategory == UEdGraphSchema_K2::PC_Real && SourceValuePin->PinType.PinSubCategory == UEdGraphSchema_K2::PC_Double)
219   Возвращает UE_NEW_MAKE_LITERAL_NODE(UKismetSystemLibrary, MakeLiteralDouble)
222 Если (SourceValuePin->PinType.PinCategory == UEdGraphSchema_K2::PC_Byte)
224   Если (UEnum* EnumType = Cast<UEnum>(SourceValuePin->PinType.PinSubCategoryObject))
226     Объявляет — UK2Node_EnumLiteral* EnumLiteralNode = CompilerContext.SpawnIntermediateNode<UK2Node_EnumLiteral>(SourceNode, SourceGraph);
227     Записывает в EnumLiteralNode->Enum значение EnumType
228     Вызывает EnumLiteralNode->AllocateDefaultPins()
229     Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(EnumLiteralNode, SourceNode)
231     Объявляет — UEdGraphPin* EnumLiteralValuePin = EnumLiteralNode->FindPinChecked(UK2Node_EnumLiteral::GetEnumInputPinName());
232     Записывает в EnumLiteralValuePin->DefaultValue значение SourceValuePin->DefaultValue
233     Записывает в EnumLiteralValuePin->DefaultTextValue значение SourceValuePin->DefaultTextValue
234     Записывает в EnumLiteralValuePin->AutogeneratedDefaultValue значение SourceValuePin->AutogeneratedDefaultValue
235     Записывает в EnumLiteralValuePin->DefaultObject значение SourceValuePin->DefaultObject
237     Возвращает EnumLiteralNode
239   Иначе
241     Возвращает UE_NEW_MAKE_LITERAL_NODE(UKismetSystemLibrary, MakeLiteralByte)
245 Если (SourceValuePin->PinType.PinCategory == UEdGraphSchema_K2::PC_Struct)
247   Вызывает UE_CREATE_MAKE_LITERAL_NODE_IF_PIN_SUB_CATEGORY_OBJECT(TBaseStructure<FLinearColor>::Get(), MakeLiteralLinearColor)
248   Вызывает UE_CREATE_MAKE_LITERAL_NODE_IF_PIN_SUB_CATEGORY_OBJECT(TBaseStructure<FVector>::Get(), MakeLiteralVector)
249   Вызывает UE_CREATE_MAKE_LITERAL_NODE_IF_PIN_SUB_CATEGORY_OBJECT(TVariantStructure<FVector3f>::Get(), MakeLiteralVector3f)
250   Вызывает UE_CREATE_MAKE_LITERAL_NODE_IF_PIN_SUB_CATEGORY_OBJECT(TBaseStructure<FVector2D>::Get(), MakeLiteralVector2D)
251   Вызывает UE_CREATE_MAKE_LITERAL_NODE_IF_PIN_SUB_CATEGORY_OBJECT(TBaseStructure<FRotator>::Get(), MakeLiteralRotator)
254 Возвращает nullptr
256 Операция — #undef UE_NEW_MAKE_LITERAL_NODE
257 Операция — #undef UE_CREATE_MAKE_LITERAL_NODE_IF_PIN_CATEGORY
258 Операция — #undef UE_CREATE_MAKE_LITERAL_NODE_IF_PIN_SUB_CATEGORY_OBJECT
```

<a id="sym-111441"></a>

## UK2Node_CameraRigBase::UK2Node_CameraRigBase

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_CameraRigBase.h, строка 29 · prototype

```
UK2Node_CameraRigBase::UK2Node_CameraRigBase(const FObjectInitializer & ObjectInit)
```

[Разбор связанной реализации](symbols-0112.md#sym-111424)

<a id="sym-111442"></a>

## UK2Node_CameraRigBase::BeginDestroy

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_CameraRigBase.h, строка 34 · prototype

```
void UK2Node_CameraRigBase::BeginDestroy()
```

[Разбор связанной реализации](symbols-0112.md#sym-111425)

Комментарий исходника

```
UObject interface.
```

<a id="sym-111443"></a>

## UK2Node_CameraRigBase::AllocateDefaultPins

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_CameraRigBase.h, строка 37 · prototype

```
void UK2Node_CameraRigBase::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0112.md#sym-111426)

Комментарий исходника

```
UEdGraphNode interface.
```

<a id="sym-111444"></a>

## UK2Node_CameraRigBase::ValidateNodeDuringCompilation

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_CameraRigBase.h, строка 38 · prototype

```
void UK2Node_CameraRigBase::ValidateNodeDuringCompilation(FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111427)

<a id="sym-111445"></a>

## UK2Node_CameraRigBase::CanJumpToDefinition

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_CameraRigBase.h, строка 39 · prototype

```
bool UK2Node_CameraRigBase::CanJumpToDefinition() const
```

[Разбор связанной реализации](symbols-0112.md#sym-111428)

<a id="sym-111446"></a>

## UK2Node_CameraRigBase::JumpToDefinition

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_CameraRigBase.h, строка 40 · prototype

```
void UK2Node_CameraRigBase::JumpToDefinition() const
```

[Разбор связанной реализации](symbols-0112.md#sym-111429)

<a id="sym-111447"></a>

## UK2Node_CameraRigBase::GetMenuCategory

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_CameraRigBase.h, строка 43 · prototype

```
FText UK2Node_CameraRigBase::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0112.md#sym-111430)

Комментарий исходника

```
UK2Node interface.
```

<a id="sym-111448"></a>

## UK2Node_CameraRigBase::GetMenuActions

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_CameraRigBase.h, строка 44 · prototype

```
void UK2Node_CameraRigBase::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111431)

<a id="sym-111449"></a>

## UK2Node_CameraRigBase::MakeBlendableParameterPinType

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_CameraRigBase.h, строка 48 · prototype

```
FEdGraphPinType UK2Node_CameraRigBase::MakeBlendableParameterPinType(const UCameraObjectInterfaceBlendableParameter * BlendableParameter)
```

[Разбор связанной реализации](symbols-0112.md#sym-111435)

<a id="sym-111450"></a>

## UK2Node_CameraRigBase::MakeBlendableParameterPinType

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_CameraRigBase.h, строка 49 · prototype

```
FEdGraphPinType UK2Node_CameraRigBase::MakeBlendableParameterPinType(ECameraVariableType CameraVariableType,const UScriptStruct * BlendableStructType)
```

[Разбор связанной реализации](symbols-0112.md#sym-111436)

<a id="sym-111451"></a>

## UK2Node_CameraRigBase::MakeDataParameterPinType

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_CameraRigBase.h, строка 50 · prototype

```
FEdGraphPinType UK2Node_CameraRigBase::MakeDataParameterPinType(const UCameraObjectInterfaceDataParameter * DataParameter)
```

[Разбор связанной реализации](symbols-0112.md#sym-111437)

<a id="sym-111452"></a>

## UK2Node_CameraRigBase::MakeDataParameterPinType

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_CameraRigBase.h, строка 51 · prototype

```
FEdGraphPinType UK2Node_CameraRigBase::MakeDataParameterPinType(ECameraContextDataType CameraContextDataType,ECameraContextDataContainerType CameraContextDataContainerType,const UObject * CameraContextDataTypeObject)
```

[Разбор связанной реализации](symbols-0112.md#sym-111438)

<a id="sym-111453"></a>

## UK2Node_CameraRigBase::GetMenuActions

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_CameraRigBase.h, строка 56 · function

```
void UK2Node_CameraRigBase::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar,const FAssetData & CameraRigAssetData) const
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-111454"></a>

## UK2Node_CameraRigBase::GetCameraNodeEvaluationResultPin

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_CameraRigBase.h, строка 62 · prototype

```
UEdGraphPin * UK2Node_CameraRigBase::GetCameraNodeEvaluationResultPin() const
```

[Разбор связанной реализации](symbols-0112.md#sym-111432)

<a id="sym-111455"></a>

## UK2Node_CameraRigBase::ValidateCameraRigBeforeExpandNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_CameraRigBase.h, строка 63 · prototype

```
bool UK2Node_CameraRigBase::ValidateCameraRigBeforeExpandNode(FKismetCompilerContext & CompilerContext) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111433)

<a id="sym-111456"></a>

## UK2Node_CameraRigBase::OnCameraRigAssetBuilt

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_CameraRigBase.h, строка 65 · prototype

```
void UK2Node_CameraRigBase::OnCameraRigAssetBuilt(const UCameraRigAsset * InBuiltCameraRig)
```

[Разбор связанной реализации](symbols-0112.md#sym-111434)

<a id="sym-111457"></a>

## UK2Node_CameraRigBase::CreateMakeLiteralNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_CameraRigBase.h, строка 69 · prototype

```
UK2Node_CallFunction * UK2Node_CameraRigBase::CreateMakeLiteralNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph,UK2Node * SourceNode,UClass * FunctionLibraryClass,const TCHAR * FunctionName,UEdGraphPin * SourceValuePin)
```

[Разбор связанной реализации](symbols-0112.md#sym-111439)

<a id="sym-111458"></a>

## UK2Node_CameraRigBase::MakeLiteralValueForPin

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_CameraRigBase.h, строка 71 · prototype

```
UK2Node * UK2Node_CameraRigBase::MakeLiteralValueForPin(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph,UK2Node * SourceNode,UEdGraphPin * InValuePin)
```

[Разбор связанной реализации](symbols-0112.md#sym-111440)

<a id="sym-111459"></a>

## UK2Node_GetCameraRigParameter::AllocateDefaultPins

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_GetCameraRigParameter.cpp, строка 18 · function

```
void UK2Node_GetCameraRigParameter::AllocateDefaultPins()
```

AST · строки 18–25

```
20 Вызывает Super::AllocateDefaultPins()
23 Объявляет — FEdGraphPinType PinType = GetParameterPinType();
24 Вызывает CreatePin(EGPD_Output, PinType, FName(CameraParameterName))
```

<a id="sym-111460"></a>

## UK2Node_GetCameraRigParameter::GetNodeTitle

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_GetCameraRigParameter.cpp, строка 27 · function

```
FText UK2Node_GetCameraRigParameter::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 27–30

```
29 Возвращает FText::Format(LOCTEXT("BaseNodeTitle", "GET on {0}"), FText::FromString(GetNameSafe(CameraRig)))
```

<a id="sym-111461"></a>

## UK2Node_GetCameraRigParameter::GetTooltipText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_GetCameraRigParameter.cpp, строка 32 · function

```
FText UK2Node_GetCameraRigParameter::GetTooltipText() const
```

AST · строки 32–38

```
34 Возвращает FText::Format( LOCTEXT("NodeTooltip", "Gets the value of camera rig {0}'s parameter {1} on the given evaluation data."), FText::FromString(GetNameSafe(CameraRig)), FText::FromString(CameraParameterName))
```

<a id="sym-111462"></a>

## UK2Node_GetCameraRigParameter::GetMenuActions

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_GetCameraRigParameter.cpp, строка 40 · function

```
void UK2Node_GetCameraRigParameter::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar,const FAssetData & CameraRigAssetData) const
```

AST · строки 40–63

```
42 Объявляет — const FText BaseCategoryString = GetMenuCategory();
44 Перебор — for (TPair<FName, FAssetTagValueRef> It : CameraRigAssetData.TagsAndValues)
46   Объявляет — const FName ParameterName = It.Key;
48   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
49   Записывает в NodeSpawner->DefaultMenuSignature.Category значение FText::Join( FText::FromString(TEXT("|")), BaseCategoryString, FText::FromName(CameraRigAssetData.AssetName))
51   Записывает в NodeSpawner->DefaultMenuSignature.MenuName значение FText::Format( LOCTEXT("GetCameraRigParameterActionMenuName", "Get {0}"), FText::FromName(ParameterName))
54   Записывает в NodeSpawner->CustomizeNodeDelegate значение UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateLambda( [ParameterName, CameraRigAssetData](UEdGraphNode* NewNode, bool bIsTemplateNode) { UK2Node_GetCameraRigParameter* NewSetter = CastChecked<UK2Node_GetCameraRigParameter>(NewNode); NewSetter->Initialize(CameraRigAssetData, ParameterName.ToString(), bIsTemplateNode); })
61   Вызывает ActionRegistrar.AddBlueprintAction(CameraRigAssetData, NodeSpawner)
```

<a id="sym-111463"></a>

## UK2Node_GetCameraRigParameter::GetMenuActions::__anonf6bef8900102

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_GetCameraRigParameter.cpp, строка 56 · function

```
UK2Node_GetCameraRigParameter::GetMenuActions::__anonf6bef8900102(UEdGraphNode* NewNode, bool bIsTemplateNode)
```

Лямбда AST · строки 56–59

```
55 Захват лямбды — [ParameterName, CameraRigAssetData]
57 Объявляет — UK2Node_GetCameraRigParameter* NewSetter = CastChecked<UK2Node_GetCameraRigParameter>(NewNode);
58 Вызывает NewSetter->Initialize(CameraRigAssetData, ParameterName.ToString(), bIsTemplateNode)
```

<a id="sym-111464"></a>

## UK2Node_GetCameraRigParameter::ExpandNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_GetCameraRigParameter.cpp, строка 65 · function

```
void UK2Node_GetCameraRigParameter::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 65–112

```
67 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
69 Если (!ValidateCameraRigBeforeExpandNode(CompilerContext))
71   Вызывает BreakAllNodeLinks()
72   Завершает вызов без значения
75 Если (CameraParameterName.IsEmpty())
77   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("ErrorMissingCameraParameterName", "GetCameraRigParameter node @@ doesn't have a valid camera parameter name set.").ToString(), this)
78   Вызывает BreakAllNodeLinks()
79   Завершает вызов без значения
82 Объявляет — UEdGraphPin* const CameraNodeEvaluationResultPin = GetCameraNodeEvaluationResultPin();
83 Объявляет — UEdGraphPin* const CameraParameterValuePin = FindPinChecked(CameraParameterName);
86 Объявляет — UK2Node_CallFunction* CallGetParameter = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
87 Вызывает CallGetParameter->FunctionReference.SetExternalMember(TEXT("GetCameraParameter"), UCameraRigParameterInterop::StaticClass())
88 Вызывает CallGetParameter->AllocateDefaultPins()
89 Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(CallGetParameter, this)
92 Объявляет — UEdGraphPin* CallGetParameterResultPin = CallGetParameter->FindPinChecked(TEXT("CameraData"));
93 Вызывает CompilerContext.CopyPinLinksToIntermediate(*CameraNodeEvaluationResultPin, *CallGetParameterResultPin)
96 Объявляет — UEdGraphPin* CallGetParameterCameraRigPin = CallGetParameter->FindPinChecked(TEXT("CameraRig"));
97 Записывает в CallGetParameterCameraRigPin->DefaultObject значение CameraRig
100 Объявляет — UEdGraphPin* CallGetParameterNamePin = CallGetParameter->FindPinChecked(TEXT("ParameterName"));
101 Записывает в CallGetParameterNamePin->DefaultValue значение CameraParameterName
104 Объявляет — UEdGraphPin* CallGetParameterValuePin = CallGetParameter->FindPinChecked(TEXT("ReturnValue"));
105 Записывает в CallGetParameterValuePin->PinType значение CameraParameterValuePin->PinType
106 Если (CameraParameterValuePin->LinkedTo.Num() > 0)
108   Вызывает CompilerContext.MovePinLinksToIntermediate(*CameraParameterValuePin, *CallGetParameterValuePin)
111 Вызывает BreakAllNodeLinks()
```

<a id="sym-111465"></a>

## UK2Node_GetCameraRigParameter::AllocateDefaultPins

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_GetCameraRigParameter.h, строка 24 · prototype

```
void UK2Node_GetCameraRigParameter::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0112.md#sym-111459)

Комментарий исходника

```
UEdGraphNode interface.
```

<a id="sym-111466"></a>

## UK2Node_GetCameraRigParameter::GetNodeTitle

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_GetCameraRigParameter.h, строка 25 · prototype

```
FText UK2Node_GetCameraRigParameter::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111460)

<a id="sym-111467"></a>

## UK2Node_GetCameraRigParameter::GetTooltipText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_GetCameraRigParameter.h, строка 26 · prototype

```
FText UK2Node_GetCameraRigParameter::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0112.md#sym-111461)

<a id="sym-111468"></a>

## UK2Node_GetCameraRigParameter::IsNodePure

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_GetCameraRigParameter.h, строка 28 · function

```
bool UK2Node_GetCameraRigParameter::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–28

```
28 Возвращает true
```

<a id="sym-111469"></a>

## UK2Node_GetCameraRigParameter::ExpandNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_GetCameraRigParameter.h, строка 29 · prototype

```
void UK2Node_GetCameraRigParameter::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0112.md#sym-111464)

<a id="sym-111470"></a>

## UK2Node_GetCameraRigParameter::GetMenuActions

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_GetCameraRigParameter.h, строка 34 · prototype

```
void UK2Node_GetCameraRigParameter::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar,const FAssetData & CameraRigAssetData) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111462)

Комментарий исходника

```
UK2Node_CameraRigBase interface.
```

<a id="sym-111471"></a>

## UK2Node_GetCameraRigParameters::AllocateDefaultPins

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_GetCameraRigParameters.cpp, строка 18 · function

```
void UK2Node_GetCameraRigParameters::AllocateDefaultPins()
```

AST · строки 18–23

```
20 Вызывает Super::AllocateDefaultPins()
22 Вызывает CreateParameterPins(EGPD_Output)
```

<a id="sym-111472"></a>

## UK2Node_GetCameraRigParameters::GetNodeTitle

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_GetCameraRigParameters.cpp, строка 25 · function

```
FText UK2Node_GetCameraRigParameters::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 25–30

```
27 Возвращает FText::Format( LOCTEXT("BaseNodeTitle", "GET on {0}"), FText::FromString(GetNameSafe(CameraRig)))
```

<a id="sym-111473"></a>

## UK2Node_GetCameraRigParameters::GetTooltipText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_GetCameraRigParameters.cpp, строка 32 · function

```
FText UK2Node_GetCameraRigParameters::GetTooltipText() const
```

AST · строки 32–37

```
34 Возвращает FText::Format( LOCTEXT("NodeTooltip", "Gets the values of all camera rig parameters on {0} on the given evaluation data."), FText::FromString(GetNameSafe(CameraRig)))
```

<a id="sym-111474"></a>

## UK2Node_GetCameraRigParameters::GetMenuActions

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_GetCameraRigParameters.cpp, строка 39 · function

```
void UK2Node_GetCameraRigParameters::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar,const FAssetData & CameraRigAssetData) const
```

AST · строки 39–56

```
41 Объявляет — const FText BaseCategoryString = GetMenuCategory();
43 Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
44 Записывает в NodeSpawner->DefaultMenuSignature.Category значение BaseCategoryString
45 Записывает в NodeSpawner->DefaultMenuSignature.MenuName значение FText::Format( LOCTEXT("GetCameraRigParameterActionMenuName", "Get all parameters on {0}"), FText::FromName(CameraRigAssetData.AssetName))
48 Записывает в NodeSpawner->CustomizeNodeDelegate значение UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateLambda( [CameraRigAssetData](UEdGraphNode* NewNode, bool bIsTemplateNode) { UK2Node_GetCameraRigParameters* NewGetter = CastChecked<UK2Node_GetCameraRigParameters>(NewNode); NewGetter->Initialize(CameraRigAssetData, bIsTemplateNode); })
55 Вызывает ActionRegistrar.AddBlueprintAction(CameraRigAssetData, NodeSpawner)
```

<a id="sym-111475"></a>

## UK2Node_GetCameraRigParameters::GetMenuActions::__anond3615e630102

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_GetCameraRigParameters.cpp, строка 50 · function

```
UK2Node_GetCameraRigParameters::GetMenuActions::__anond3615e630102(UEdGraphNode* NewNode, bool bIsTemplateNode)
```

Лямбда AST · строки 50–53

```
49 Захват лямбды — [CameraRigAssetData]
51 Объявляет — UK2Node_GetCameraRigParameters* NewGetter = CastChecked<UK2Node_GetCameraRigParameters>(NewNode);
52 Вызывает NewGetter->Initialize(CameraRigAssetData, bIsTemplateNode)
```

<a id="sym-111476"></a>

## UK2Node_GetCameraRigParameters::ExpandNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_GetCameraRigParameters.cpp, строка 58 · function

```
void UK2Node_GetCameraRigParameters::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 58–164

```
60 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
62 Если (!ValidateCameraRigBeforeExpandNode(CompilerContext))
64   Вызывает BreakAllNodeLinks()
65   Завершает вызов без значения
68 Объявляет — UEdGraphPin* const CameraNodeEvaluationResultPin = GetCameraNodeEvaluationResultPin();
75 Объявляет — TArray<UEdGraphPin*> BlendableParameterPins;
76 Вызывает FindBlendableParameterPins(BlendableParameterPins)
77 Перебор — for (UEdGraphPin* RigParameterPin : BlendableParameterPins)
79   Объявляет — const UCameraObjectInterfaceBlendableParameter* BlendableParameter = CameraRig->Interface.FindBlendableParameterByName(RigParameterPin->GetName());
80   Если (!BlendableParameter)
82     Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("ErrorMissingParameter", "GetCameraRigParameters node @@ is trying to set parameter @@ but camera rig @@ has no such parameter.").ToString(), this, *RigParameterPin->GetName(), CameraRig)
83     Переходит к следующей итерации — continue;
86   Если (!BlendableParameter->PrivateVariableID)
88     Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("ErrorMissingParameterVariable", "GetCameraRigParameters node @@ needs camera rig @@ to be built.").ToString(), this, CameraRig)
89     Переходит к следующей итерации — continue;
93   Объявляет — UK2Node_CallFunction* CallGetParameter = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
94   Вызывает CallGetParameter->FunctionReference.SetExternalMember(TEXT("GetCameraParameter"), UCameraRigParameterInterop::StaticClass())
95   Вызывает CallGetParameter->AllocateDefaultPins()
96   Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(CallGetParameter, this)
99   Объявляет — UEdGraphPin* CallGetParameterResultPin = CallGetParameter->FindPinChecked(TEXT("CameraData"));
100   Вызывает CompilerContext.CopyPinLinksToIntermediate(*CameraNodeEvaluationResultPin, *CallGetParameterResultPin)
103   Объявляет — UEdGraphPin* CallGetParameterCameraRigPin = CallGetParameter->FindPinChecked(TEXT("CameraRig"));
104   Записывает в CallGetParameterCameraRigPin->DefaultObject значение CameraRig
107   Объявляет — UEdGraphPin* CallGetParameterNamePin = CallGetParameter->FindPinChecked(TEXT("ParameterName"));
108   Записывает в CallGetParameterNamePin->DefaultValue значение BlendableParameter->InterfaceParameterName
111   Объявляет — UEdGraphPin* CallGetParameterValuePin = CallGetParameter->FindPinChecked(TEXT("ReturnValue"));
112   Записывает в CallGetParameterValuePin->PinType значение RigParameterPin->PinType
113   Если (RigParameterPin->LinkedTo.Num() > 0)
115     Вызывает CompilerContext.MovePinLinksToIntermediate(*RigParameterPin, *CallGetParameterValuePin)
119 Объявляет — TArray<UEdGraphPin*> DataParameterPins;
120 Вызывает FindDataParameterPins(DataParameterPins)
121 Перебор — for (UEdGraphPin* RigParameterPin : DataParameterPins)
123   Объявляет — const UCameraObjectInterfaceDataParameter* DataParameter = CameraRig->Interface.FindDataParameterByName(RigParameterPin->GetName());
124   Если (!DataParameter)
126     Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("ErrorMissingParameter", "GetCameraRigParameters node @@ is trying to set parameter @@ but camera rig @@ has no such parameter.").ToString(), this, *RigParameterPin->GetName(), CameraRig)
127     Переходит к следующей итерации — continue;
130   Если (!DataParameter->PrivateDataID.IsValid())
132     Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("ErrorMissingParameterVariable", "GetCameraRigParameters node @@ needs camera rig @@ to be built.").ToString(), this, CameraRig)
133     Переходит к следующей итерации — continue;
137   Объявляет — UK2Node_CallFunction* CallGetParameter = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
138   Вызывает CallGetParameter->FunctionReference.SetExternalMember(TEXT("GetCameraParameter"), UCameraRigParameterInterop::StaticClass())
139   Вызывает CallGetParameter->AllocateDefaultPins()
140   Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(CallGetParameter, this)
143   Объявляет — UEdGraphPin* CallGetParameterResultPin = CallGetParameter->FindPinChecked(TEXT("CameraData"));
144   Вызывает CompilerContext.CopyPinLinksToIntermediate(*CameraNodeEvaluationResultPin, *CallGetParameterResultPin)
147   Объявляет — UEdGraphPin* CallGetParameterCameraRigPin = CallGetParameter->FindPinChecked(TEXT("CameraRig"));
148   Записывает в CallGetParameterCameraRigPin->DefaultObject значение CameraRig
151   Объявляет — UEdGraphPin* CallGetParameterNamePin = CallGetParameter->FindPinChecked(TEXT("ParameterName"));
152   Записывает в CallGetParameterNamePin->DefaultValue значение DataParameter->InterfaceParameterName
155   Объявляет — UEdGraphPin* CallGetParameterValuePin = CallGetParameter->FindPinChecked(TEXT("ReturnValue"));
156   Записывает в CallGetParameterValuePin->PinType значение RigParameterPin->PinType
157   Если (RigParameterPin->LinkedTo.Num() > 0)
159     Вызывает CompilerContext.MovePinLinksToIntermediate(*RigParameterPin, *CallGetParameterValuePin)
163 Вызывает BreakAllNodeLinks()
```

<a id="sym-111477"></a>

## UK2Node_GetCameraRigParameters::AllocateDefaultPins

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_GetCameraRigParameters.h, строка 23 · prototype

```
void UK2Node_GetCameraRigParameters::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0112.md#sym-111471)

Комментарий исходника

```
UEdGraphNode interface.
```

<a id="sym-111478"></a>

## UK2Node_GetCameraRigParameters::GetNodeTitle

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_GetCameraRigParameters.h, строка 24 · prototype

```
FText UK2Node_GetCameraRigParameters::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111472)

<a id="sym-111479"></a>

## UK2Node_GetCameraRigParameters::GetTooltipText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_GetCameraRigParameters.h, строка 25 · prototype

```
FText UK2Node_GetCameraRigParameters::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0112.md#sym-111473)

<a id="sym-111480"></a>

## UK2Node_GetCameraRigParameters::IsNodePure

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_GetCameraRigParameters.h, строка 27 · function

```
bool UK2Node_GetCameraRigParameters::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-111481"></a>

## UK2Node_GetCameraRigParameters::ExpandNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_GetCameraRigParameters.h, строка 28 · prototype

```
void UK2Node_GetCameraRigParameters::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0112.md#sym-111476)

<a id="sym-111482"></a>

## UK2Node_GetCameraRigParameters::GetMenuActions

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_GetCameraRigParameters.h, строка 33 · prototype

```
void UK2Node_GetCameraRigParameters::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar,const FAssetData & CameraRigAssetData) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111474)

Комментарий исходника

```
UK2Node_CameraRigBase interface.
```

<a id="sym-111483"></a>

## UK2Node_MultiCameraRigParametersBase::UK2Node_MultiCameraRigParametersBase

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_MultiCameraRigParametersBase.cpp, строка 19 · function

```
UK2Node_MultiCameraRigParametersBase::UK2Node_MultiCameraRigParametersBase(const FObjectInitializer & ObjectInit)
```

AST · строки 19–22

```
20 Инициализирует — : Super(ObjectInit)
21 Пустое тело функции.
```

<a id="sym-111484"></a>

## UK2Node_MultiCameraRigParametersBase::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_MultiCameraRigParametersBase.cpp, строка 24 · function

```
void UK2Node_MultiCameraRigParametersBase::Initialize(const FAssetData & UnloadedCameraRig,bool bIsTemplateNode)
```

AST · строки 24–30

```
26 Если (!bIsTemplateNode)
28   Записывает в CameraRig значение Cast<UCameraRigAsset>(UnloadedCameraRig.GetAsset())
```

<a id="sym-111485"></a>

## UK2Node_MultiCameraRigParametersBase::ReallocatePinsDuringReconstruction

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_MultiCameraRigParametersBase.cpp, строка 32 · function

```
void UK2Node_MultiCameraRigParametersBase::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

AST · строки 32–42

```
36 Вызывает EnsureCameraRigAssetLoaded()
40 Вызывает AllocateDefaultPins()
41 Вызывает RestoreSplitPins(OldPins)
```

<a id="sym-111486"></a>

## UK2Node_MultiCameraRigParametersBase::EnsureCameraRigAssetLoaded

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_MultiCameraRigParametersBase.cpp, строка 44 · function

```
void UK2Node_MultiCameraRigParametersBase::EnsureCameraRigAssetLoaded()
```

AST · строки 44–66

```
46 Если (CameraRig)
48   Вызывает PreloadObject(CameraRig)
49   Перебор — for (UCameraObjectInterfaceBlendableParameter* BlendableParameter : CameraRig->Interface.BlendableParameters)
51     Вызывает PreloadObject(BlendableParameter)
52     Если (BlendableParameter)
54       Вызывает PreloadObject(const_cast<UScriptStruct*>(BlendableParameter->BlendableStructType.Get()))
57   Перебор — for (UCameraObjectInterfaceDataParameter* DataParameter : CameraRig->Interface.DataParameters)
59     Вызывает PreloadObject(DataParameter)
60     Если (DataParameter)
62       Вызывает PreloadObject(const_cast<UObject*>(DataParameter->DataTypeObject.Get()))
```

<a id="sym-111487"></a>

## UK2Node_MultiCameraRigParametersBase::CreateParameterPins

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_MultiCameraRigParametersBase.cpp, строка 68 · function

```
void UK2Node_MultiCameraRigParametersBase::CreateParameterPins(EEdGraphPinDirection PinDirection)
```

AST · строки 68–125

```
70 Вызывает BlendableParameterPinNames.Reset()
71 Вызывает DataParameterPinNames.Reset()
73 Если (!CameraRig)
75   Завершает вызов без значения
78 Перебор — for (const UCameraObjectInterfaceBlendableParameter* BlendableParameter : CameraRig->Interface.BlendableParameters)
80   Если (!ensure(BlendableParameter))
82     Переходит к следующей итерации — continue;
85   Если (!BlendableParameter->PrivateVariableID)
88     Переходит к следующей итерации — continue;
91   Объявляет — FEdGraphPinType PinType = MakeBlendableParameterPinType(BlendableParameter);
92   Если (PinType.PinCategory.IsNone())
95     Переходит к следующей итерации — continue;
98   Объявляет — UEdGraphPin* NewPin = CreatePin(PinDirection, PinType, FName(BlendableParameter->InterfaceParameterName));
99   Вызывает BlendableParameterPinNames.Add(NewPin->PinName)
102 Перебор — for (const UCameraObjectInterfaceDataParameter* DataParameter : CameraRig->Interface.DataParameters)
104   Если (!ensure(DataParameter))
106     Переходит к следующей итерации — continue;
109   Если (!DataParameter->PrivateDataID.IsValid())
112     Переходит к следующей итерации — continue;
115   Объявляет — FEdGraphPinType PinType = MakeDataParameterPinType(DataParameter);
116   Если (PinType.PinCategory.IsNone())
119     Переходит к следующей итерации — continue;
122   Объявляет — UEdGraphPin* NewPin = CreatePin(PinDirection, PinType, FName(DataParameter->InterfaceParameterName));
123   Вызывает DataParameterPinNames.Add(NewPin->PinName)
```

<a id="sym-111488"></a>

## UK2Node_MultiCameraRigParametersBase::FindBlendableParameterPins

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_MultiCameraRigParametersBase.cpp, строка 127 · function

```
void UK2Node_MultiCameraRigParametersBase::FindBlendableParameterPins(TArray<UEdGraphPin * > & OutPins) const
```

AST · строки 127–137

```
129 Перебор — for (const FName& PinName : BlendableParameterPinNames)
131   Объявляет — UEdGraphPin* Pin = FindPin(PinName);
132   Если (ensure(Pin))
134     Вызывает OutPins.Add(Pin)
```

<a id="sym-111489"></a>

## UK2Node_MultiCameraRigParametersBase::FindDataParameterPins

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_MultiCameraRigParametersBase.cpp, строка 139 · function

```
void UK2Node_MultiCameraRigParametersBase::FindDataParameterPins(TArray<UEdGraphPin * > & OutPins) const
```

AST · строки 139–149

```
141 Перебор — for (const FName& PinName : DataParameterPinNames)
143   Объявляет — UEdGraphPin* Pin = FindPin(PinName);
144   Если (ensure(Pin))
146     Вызывает OutPins.Add(Pin)
```

<a id="sym-111490"></a>

## UK2Node_MultiCameraRigParametersBase::UK2Node_MultiCameraRigParametersBase

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_MultiCameraRigParametersBase.h, строка 21 · prototype

```
UK2Node_MultiCameraRigParametersBase::UK2Node_MultiCameraRigParametersBase(const FObjectInitializer & ObjectInit)
```

[Разбор связанной реализации](symbols-0112.md#sym-111483)

<a id="sym-111491"></a>

## UK2Node_MultiCameraRigParametersBase::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_MultiCameraRigParametersBase.h, строка 23 · prototype

```
void UK2Node_MultiCameraRigParametersBase::Initialize(const FAssetData & UnloadedCameraRig,bool bIsTemplateNode)
```

[Разбор связанной реализации](symbols-0112.md#sym-111484)

<a id="sym-111492"></a>

## UK2Node_MultiCameraRigParametersBase::ReallocatePinsDuringReconstruction

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_MultiCameraRigParametersBase.h, строка 28 · prototype

```
void UK2Node_MultiCameraRigParametersBase::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

[Разбор связанной реализации](symbols-0112.md#sym-111485)

Комментарий исходника

```
UK2Node interface.
```

<a id="sym-111493"></a>

## UK2Node_MultiCameraRigParametersBase::EnsureCameraRigAssetLoaded

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_MultiCameraRigParametersBase.h, строка 32 · prototype

```
void UK2Node_MultiCameraRigParametersBase::EnsureCameraRigAssetLoaded()
```

[Разбор связанной реализации](symbols-0112.md#sym-111486)

<a id="sym-111494"></a>

## UK2Node_MultiCameraRigParametersBase::CreateParameterPins

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_MultiCameraRigParametersBase.h, строка 33 · prototype

```
void UK2Node_MultiCameraRigParametersBase::CreateParameterPins(EEdGraphPinDirection PinDirection)
```

[Разбор связанной реализации](symbols-0112.md#sym-111487)

<a id="sym-111495"></a>

## UK2Node_MultiCameraRigParametersBase::FindBlendableParameterPins

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_MultiCameraRigParametersBase.h, строка 34 · prototype

```
void UK2Node_MultiCameraRigParametersBase::FindBlendableParameterPins(TArray<UEdGraphPin * > & OutPins) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111488)

<a id="sym-111496"></a>

## UK2Node_MultiCameraRigParametersBase::FindDataParameterPins

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_MultiCameraRigParametersBase.h, строка 35 · prototype

```
void UK2Node_MultiCameraRigParametersBase::FindDataParameterPins(TArray<UEdGraphPin * > & OutPins) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111489)

<a id="sym-111497"></a>

## UK2Node_SetCameraRigParameter::AllocateDefaultPins

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_SetCameraRigParameter.cpp, строка 18 · function

```
void UK2Node_SetCameraRigParameter::AllocateDefaultPins()
```

AST · строки 18–27

```
20 Вызывает Super::AllocateDefaultPins()
23 Объявляет — FEdGraphPinType PinType = GetParameterPinType();
24 Вызывает CreatePin(EGPD_Input, PinType, FName(CameraParameterName))
25 Объявляет — UEdGraphPin* ReturnPin = CreatePin(EGPD_Output, PinType, UEdGraphSchema_K2::PN_ReturnValue);
26 Записывает в ReturnPin->PinFriendlyName значение FText::GetEmpty()
```

<a id="sym-111498"></a>

## UK2Node_SetCameraRigParameter::GetNodeTitle

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_SetCameraRigParameter.cpp, строка 29 · function

```
FText UK2Node_SetCameraRigParameter::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 29–32

```
31 Возвращает FText::Format(LOCTEXT("BaseNodeTitle", "SET on {0}"), FText::FromString(GetNameSafe(CameraRig)))
```

<a id="sym-111499"></a>

## UK2Node_SetCameraRigParameter::GetTooltipText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_SetCameraRigParameter.cpp, строка 34 · function

```
FText UK2Node_SetCameraRigParameter::GetTooltipText() const
```

AST · строки 34–40

```
36 Возвращает FText::Format( LOCTEXT("NodeTooltip", "Sets the value of camera rig {0}'s parameter {1} on the given evaluation data."), FText::FromString(GetNameSafe(CameraRig)), FText::FromString(CameraParameterName))
```

<a id="sym-111500"></a>

## UK2Node_SetCameraRigParameter::GetMenuActions

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_SetCameraRigParameter.cpp, строка 42 · function

```
void UK2Node_SetCameraRigParameter::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar,const FAssetData & CameraRigAssetData) const
```

AST · строки 42–65

```
44 Объявляет — const FText BaseCategoryString = GetMenuCategory();
46 Перебор — for (TPair<FName, FAssetTagValueRef> It : CameraRigAssetData.TagsAndValues)
48   Объявляет — const FName ParameterName = It.Key;
50   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
51   Записывает в NodeSpawner->DefaultMenuSignature.Category значение FText::Join( FText::FromString(TEXT("|")), BaseCategoryString, FText::FromName(CameraRigAssetData.AssetName))
53   Записывает в NodeSpawner->DefaultMenuSignature.MenuName значение FText::Format( LOCTEXT("SetCameraRigParameterActionMenuName", "Set {0}"), FText::FromName(ParameterName))
56   Записывает в NodeSpawner->CustomizeNodeDelegate значение UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateLambda( [ParameterName, CameraRigAssetData](UEdGraphNode* NewNode, bool bIsTemplateNode) { UK2Node_SetCameraRigParameter* NewSetter = CastChecked<UK2Node_SetCameraRigParameter>(NewNode); NewSetter->Initialize(CameraRigAssetData, ParameterName.ToString(), bIsTemplateNode); })
63   Вызывает ActionRegistrar.AddBlueprintAction(CameraRigAssetData, NodeSpawner)
```

<a id="sym-111501"></a>

## UK2Node_SetCameraRigParameter::GetMenuActions::__anon07e2dc9c0102

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_SetCameraRigParameter.cpp, строка 58 · function

```
UK2Node_SetCameraRigParameter::GetMenuActions::__anon07e2dc9c0102(UEdGraphNode* NewNode, bool bIsTemplateNode)
```

Лямбда AST · строки 58–61

```
57 Захват лямбды — [ParameterName, CameraRigAssetData]
59 Объявляет — UK2Node_SetCameraRigParameter* NewSetter = CastChecked<UK2Node_SetCameraRigParameter>(NewNode);
60 Вызывает NewSetter->Initialize(CameraRigAssetData, ParameterName.ToString(), bIsTemplateNode)
```

<a id="sym-111502"></a>

## UK2Node_SetCameraRigParameter::ExpandNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_SetCameraRigParameter.cpp, строка 67 · function

```
void UK2Node_SetCameraRigParameter::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 67–149

```
69 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
71 Если (!ValidateCameraRigBeforeExpandNode(CompilerContext))
73   Вызывает BreakAllNodeLinks()
74   Завершает вызов без значения
77 Если (CameraParameterName.IsEmpty())
79   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("ErrorMissingCameraParameterName", "SetCameraRigParameter node @@ doesn't have a valid camera parameter name set.").ToString(), this)
80   Вызывает BreakAllNodeLinks()
81   Завершает вызов без значения
84 Объявляет — UEdGraphPin* const CameraNodeEvaluationResultPin = GetCameraNodeEvaluationResultPin();
85 Объявляет — UEdGraphPin* const CameraParameterValuePin = FindPinChecked(CameraParameterName);
86 Объявляет — UEdGraphPin* const ReturnValuePin = FindPinChecked(UEdGraphSchema_K2::PN_ReturnValue);
89 Объявляет — UK2Node_CallFunction* CallSetParameter = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
90 Вызывает CallSetParameter->FunctionReference.SetExternalMember(TEXT("SetCameraParameter"), UCameraRigParameterInterop::StaticClass())
91 Вызывает CallSetParameter->AllocateDefaultPins()
92 Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(CallSetParameter, this)
93 Объявляет — UEdGraphPin* FirstExecPin = CallSetParameter->GetExecPin();
96 Объявляет — UEdGraphPin* CallSetParameterResultPin = CallSetParameter->FindPinChecked(TEXT("CameraData"));
97 Вызывает CompilerContext.CopyPinLinksToIntermediate(*CameraNodeEvaluationResultPin, *CallSetParameterResultPin)
100 Объявляет — UEdGraphPin* CallSetParameterCameraRigPin = CallSetParameter->FindPinChecked(TEXT("CameraRig"));
101 Записывает в CallSetParameterCameraRigPin->DefaultObject значение CameraRig
104 Объявляет — UEdGraphPin* CallSetParameterNamePin = CallSetParameter->FindPinChecked(TEXT("ParameterName"));
105 Записывает в CallSetParameterNamePin->DefaultValue значение CameraParameterName
109 Объявляет — UEdGraphPin* CallSetParameterValuePin = CallSetParameter->FindPinChecked(TEXT("NewValue"));
110 Записывает в CallSetParameterValuePin->PinType значение CameraParameterValuePin->PinType
111 Если (CameraParameterValuePin->LinkedTo.Num() > 0)
113   Вызывает CompilerContext.MovePinLinksToIntermediate(*CameraParameterValuePin, *CallSetParameterValuePin)
115 Иначе
115   Если (UK2Node* MakeLiteral = MakeLiteralValueForPin(CompilerContext, SourceGraph, this, CameraParameterValuePin))
117     Объявляет — UEdGraphPin* LiteralValuePin = MakeLiteral->FindPinChecked(UEdGraphSchema_K2::PN_ReturnValue);
118     Вызывает LiteralValuePin->MakeLinkTo(CallSetParameterValuePin)
120   Иначе
122     Объявляет — FText MissingParameterConnectionMsg = FText::Format( LOCTEXT( "ErrorRequiresLiteral", "SetCameraRigParameter node @@ parameter value '{0}' must have an input connected into it " "(try connecting a MakeStruct, EnumLiteral, or appropriate node)."), FText::FromString(CameraParameterName));
128     Вызывает CompilerContext.MessageLog.Error(*MissingParameterConnectionMsg.ToString(), this)
132 Перебор — for (UEdGraphPin* InValuePin : CallSetParameterValuePin->LinkedTo)
134   Перебор — for (UEdGraphPin* OutValuePin : ReturnValuePin->LinkedTo)
136     Вызывает InValuePin->MakeLinkTo(OutValuePin)
141 Объявляет — UEdGraphPin* ThisExecPin = GetExecPin();
142 Вызывает CompilerContext.MovePinLinksToIntermediate(*ThisExecPin, *FirstExecPin)
144 Объявляет — UEdGraphPin* ThisThenPin = GetThenPin();
145 Объявляет — UEdGraphPin* CallSetParameterThenPin = CallSetParameter->GetThenPin();
146 Вызывает CompilerContext.MovePinLinksToIntermediate(*ThisThenPin, *CallSetParameterThenPin)
148 Вызывает BreakAllNodeLinks()
```

<a id="sym-111503"></a>

## UK2Node_SetCameraRigParameter::AllocateDefaultPins

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_SetCameraRigParameter.h, строка 24 · prototype

```
void UK2Node_SetCameraRigParameter::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0112.md#sym-111497)

Комментарий исходника

```
UEdGraphNode interface.
```

<a id="sym-111504"></a>

## UK2Node_SetCameraRigParameter::GetNodeTitle

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_SetCameraRigParameter.h, строка 25 · prototype

```
FText UK2Node_SetCameraRigParameter::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111498)

<a id="sym-111505"></a>

## UK2Node_SetCameraRigParameter::GetTooltipText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_SetCameraRigParameter.h, строка 26 · prototype

```
FText UK2Node_SetCameraRigParameter::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0112.md#sym-111499)

<a id="sym-111506"></a>

## UK2Node_SetCameraRigParameter::ExpandNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_SetCameraRigParameter.h, строка 27 · prototype

```
void UK2Node_SetCameraRigParameter::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0112.md#sym-111502)

<a id="sym-111507"></a>

## UK2Node_SetCameraRigParameter::GetMenuActions

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_SetCameraRigParameter.h, строка 32 · prototype

```
void UK2Node_SetCameraRigParameter::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar,const FAssetData & CameraRigAssetData) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111500)

Комментарий исходника

```
UK2Node_CameraRigBase interface.
```

<a id="sym-111508"></a>

## UK2Node_SetCameraRigParameters::AllocateDefaultPins

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_SetCameraRigParameters.cpp, строка 19 · function

```
void UK2Node_SetCameraRigParameters::AllocateDefaultPins()
```

AST · строки 19–24

```
21 Вызывает Super::AllocateDefaultPins()
23 Вызывает CreateParameterPins(EGPD_Input)
```

<a id="sym-111509"></a>

## UK2Node_SetCameraRigParameters::ReallocatePinsDuringReconstruction

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_SetCameraRigParameters.cpp, строка 26 · function

```
void UK2Node_SetCameraRigParameters::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

AST · строки 26–61

```
30 Объявляет — const FName OldCameraRigPinName = TEXT("CameraRig");
31 Объявляет — UEdGraphPin** OldCameraRigPin = OldPins.FindByPredicate([&OldCameraRigPinName](UEdGraphPin* OldPin) { return OldPin->PinName == OldCameraRigPinName; });
35 Если (OldCameraRigPin)
37   Записывает в CameraRig значение Cast<UCameraRigAsset>((*OldCameraRigPin)->DefaultObject)
38   Записывает в (*OldCameraRigPin)->DefaultObject значение nullptr
39   Вызывает (*OldCameraRigPin)->DefaultValue.Reset()
43 Вызывает EnsureCameraRigAssetLoaded()
45 Вызывает AllocateDefaultPins()
48 Объявляет — const FName OldResultPinName = TEXT("CameraEvaluationResult");
49 Объявляет — UEdGraphPin** OldResultPin = OldPins.FindByPredicate([&OldResultPinName](UEdGraphPin* OldPin) { return OldPin->PinName == OldResultPinName; });
53 Если (OldResultPin)
55   Объявляет — UEdGraphPin* NewResultPin = FindPin(CameraNodeEvaluationResultPinName);
56   Вызывает check(NewResultPin)
57   Вызывает NewResultPin->MovePersistentDataFromOldPin(**OldResultPin)
60 Вызывает RestoreSplitPins(OldPins)
```

<a id="sym-111510"></a>

## UK2Node_SetCameraRigParameters::ReallocatePinsDuringReconstruction::__anon0901c3ef0102

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_SetCameraRigParameters.cpp, строка 32 · function

```
UK2Node_SetCameraRigParameters::ReallocatePinsDuringReconstruction::__anon0901c3ef0102(UEdGraphPin* OldPin)
```

Лямбда AST · строки 32–34

```
31 Захват лямбды — [&OldCameraRigPinName]
33 Возвращает OldPin->PinName == OldCameraRigPinName
```

<a id="sym-111511"></a>

## UK2Node_SetCameraRigParameters::ReallocatePinsDuringReconstruction::__anon0901c3ef0202

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_SetCameraRigParameters.cpp, строка 50 · function

```
UK2Node_SetCameraRigParameters::ReallocatePinsDuringReconstruction::__anon0901c3ef0202(UEdGraphPin* OldPin)
```

Лямбда AST · строки 50–52

```
49 Захват лямбды — [&OldResultPinName]
51 Возвращает OldPin->PinName == OldResultPinName
```

<a id="sym-111512"></a>

## UK2Node_SetCameraRigParameters::GetNodeTitle

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_SetCameraRigParameters.cpp, строка 63 · function

```
FText UK2Node_SetCameraRigParameters::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 63–68

```
65 Возвращает FText::Format( LOCTEXT("BaseNodeTitle", "SET on {0}"), FText::FromString(GetNameSafe(CameraRig)))
```

<a id="sym-111513"></a>

## UK2Node_SetCameraRigParameters::GetTooltipText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_SetCameraRigParameters.cpp, строка 70 · function

```
FText UK2Node_SetCameraRigParameters::GetTooltipText() const
```

AST · строки 70–75

```
72 Возвращает FText::Format( LOCTEXT("NodeTooltip", "Sets the values of all camera rig parameters on {0} on the given evaluation data."), FText::FromString(GetNameSafe(CameraRig)))
```

<a id="sym-111514"></a>

## UK2Node_SetCameraRigParameters::GetMenuActions

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_SetCameraRigParameters.cpp, строка 77 · function

```
void UK2Node_SetCameraRigParameters::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar,const FAssetData & CameraRigAssetData) const
```

AST · строки 77–94

```
79 Объявляет — const FText BaseCategoryString = GetMenuCategory();
81 Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
82 Записывает в NodeSpawner->DefaultMenuSignature.Category значение BaseCategoryString
83 Записывает в NodeSpawner->DefaultMenuSignature.MenuName значение FText::Format( LOCTEXT("SetCameraRigParameterActionMenuName", "Set all parameters on {0}"), FText::FromName(CameraRigAssetData.AssetName))
86 Записывает в NodeSpawner->CustomizeNodeDelegate значение UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateLambda( [CameraRigAssetData](UEdGraphNode* NewNode, bool bIsTemplateNode) { UK2Node_SetCameraRigParameters* NewSetter = CastChecked<UK2Node_SetCameraRigParameters>(NewNode); NewSetter->Initialize(CameraRigAssetData, bIsTemplateNode); })
93 Вызывает ActionRegistrar.AddBlueprintAction(CameraRigAssetData, NodeSpawner)
```

<a id="sym-111515"></a>

## UK2Node_SetCameraRigParameters::GetMenuActions::__anon0901c3ef0302

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_SetCameraRigParameters.cpp, строка 88 · function

```
UK2Node_SetCameraRigParameters::GetMenuActions::__anon0901c3ef0302(UEdGraphNode* NewNode, bool bIsTemplateNode)
```

Лямбда AST · строки 88–91

```
87 Захват лямбды — [CameraRigAssetData]
89 Объявляет — UK2Node_SetCameraRigParameters* NewSetter = CastChecked<UK2Node_SetCameraRigParameters>(NewNode);
90 Вызывает NewSetter->Initialize(CameraRigAssetData, bIsTemplateNode)
```

<a id="sym-111516"></a>

## UK2Node_SetCameraRigParameters::ExpandNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_SetCameraRigParameters.cpp, строка 96 · function

```
void UK2Node_SetCameraRigParameters::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 96–272

```
98 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
100 Если (!ValidateCameraRigBeforeExpandNode(CompilerContext))
102   Вызывает BreakAllNodeLinks()
103   Завершает вызов без значения
106 Объявляет — UEdGraphPin* const CameraNodeEvaluationResultPin = GetCameraNodeEvaluationResultPin();
108 Объявляет — UEdGraphPin* OriginalThenPin = GetThenPin();
109 Объявляет — UEdGraphPin* PreviousThenPin = nullptr;
116 Объявляет — TArray<UEdGraphPin*> BlendableParameterPins;
117 Вызывает FindBlendableParameterPins(BlendableParameterPins)
118 Перебор — for (UEdGraphPin* RigParameterPin : BlendableParameterPins)
120   Объявляет — const UCameraObjectInterfaceBlendableParameter* BlendableParameter = CameraRig->Interface.FindBlendableParameterByName(RigParameterPin->GetName());
121   Если (!BlendableParameter)
123     Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("ErrorMissingParameter", "SetCameraRigParameters node @@ is trying to set parameter @@ but camera rig @@ has no such parameter.").ToString(), this, *RigParameterPin->GetName(), CameraRig)
124     Переходит к следующей итерации — continue;
127   Если (!BlendableParameter->PrivateVariableID)
129     Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("ErrorMissingParameterVariable", "SetCameraRigParameters node @@ needs camera rig @@ to be built.").ToString(), this, CameraRig)
130     Переходит к следующей итерации — continue;
134   Объявляет — UK2Node_CallFunction* CallSetParameter = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
135   Вызывает CallSetParameter->FunctionReference.SetExternalMember(TEXT("SetCameraParameter"), UCameraRigParameterInterop::StaticClass())
136   Вызывает CallSetParameter->AllocateDefaultPins()
137   Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(CallSetParameter, this)
140   Объявляет — UEdGraphPin* CallSetParameterResultPin = CallSetParameter->FindPinChecked(TEXT("CameraData"));
141   Вызывает CompilerContext.CopyPinLinksToIntermediate(*CameraNodeEvaluationResultPin, *CallSetParameterResultPin)
144   Объявляет — UEdGraphPin* CallSetParameterCameraRigPin = CallSetParameter->FindPinChecked(TEXT("CameraRig"));
145   Записывает в CallSetParameterCameraRigPin->DefaultObject значение CameraRig
148   Объявляет — UEdGraphPin* CallSetParameterNamePin = CallSetParameter->FindPinChecked(TEXT("ParameterName"));
149   Записывает в CallSetParameterNamePin->DefaultValue значение BlendableParameter->InterfaceParameterName
153   Объявляет — UEdGraphPin* CallSetParameterValuePin = CallSetParameter->FindPinChecked(TEXT("NewValue"));
154   Записывает в CallSetParameterValuePin->PinType значение RigParameterPin->PinType
155   Если (RigParameterPin->LinkedTo.Num() > 0)
157     Вызывает CompilerContext.MovePinLinksToIntermediate(*RigParameterPin, *CallSetParameterValuePin)
159   Иначе
159     Если (UK2Node* MakeLiteral = MakeLiteralValueForPin(CompilerContext, SourceGraph, this, RigParameterPin))
161       Объявляет — UEdGraphPin* ReturnValuePin = MakeLiteral->FindPinChecked(UEdGraphSchema_K2::PN_ReturnValue);
162       Вызывает ReturnValuePin->MakeLinkTo(CallSetParameterValuePin)
164     Иначе
166       Объявляет — FText MissingParameterConnectionMsg = FText::Format( LOCTEXT( "ErrorRequiresLiteral", "SetCameraRigParameter node @@ parameter value '{0}' must have an input connected into it " "(try connecting a MakeStruct, EnumLiteral, or appropriate node)."), FText::FromString(BlendableParameter->InterfaceParameterName));
172       Вызывает CompilerContext.MessageLog.Error(*MissingParameterConnectionMsg.ToString(), this)
176   Объявляет — UEdGraphPin* CallSetParameterExecPin = CallSetParameter->GetExecPin();
177   Если (PreviousThenPin)
179     Вызывает PreviousThenPin->MakeLinkTo(CallSetParameterExecPin)
181   Иначе
183     Объявляет — UEdGraphPin* ThisExecPin = GetExecPin();
184     Вызывает CompilerContext.MovePinLinksToIntermediate(*ThisExecPin, *CallSetParameterExecPin)
187   Записывает в PreviousThenPin значение CallSetParameter->GetThenPin()
190 Объявляет — TArray<UEdGraphPin*> DataParameterPins;
191 Вызывает FindDataParameterPins(DataParameterPins)
192 Перебор — for (UEdGraphPin* RigParameterPin : DataParameterPins)
194   Объявляет — const UCameraObjectInterfaceDataParameter* DataParameter = CameraRig->Interface.FindDataParameterByName(RigParameterPin->GetName());
195   Если (!DataParameter)
197     Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("ErrorMissingParameter", "SetCameraRigParameters node @@ is trying to set parameter @@ but camera rig @@ has no such parameter.").ToString(), this, *RigParameterPin->GetName(), CameraRig)
198     Переходит к следующей итерации — continue;
201   Если (!DataParameter->PrivateDataID.IsValid())
203     Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("ErrorMissingParameterVariable", "SetCameraRigParameters node @@ needs camera rig @@ to be built.").ToString(), this, CameraRig)
204     Переходит к следующей итерации — continue;
208   Объявляет — UK2Node_CallFunction* CallSetParameter = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
209   Вызывает CallSetParameter->FunctionReference.SetExternalMember(TEXT("SetCameraParameter"), UCameraRigParameterInterop::StaticClass())
210   Вызывает CallSetParameter->AllocateDefaultPins()
211   Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(CallSetParameter, this)
213   Объявляет — UEdGraphPin* CurExecPin = CallSetParameter->GetExecPin();
216   Объявляет — UEdGraphPin* CallSetParameterResultPin = CallSetParameter->FindPinChecked(TEXT("CameraData"));
217   Вызывает CompilerContext.CopyPinLinksToIntermediate(*CameraNodeEvaluationResultPin, *CallSetParameterResultPin)
220   Объявляет — UEdGraphPin* CallSetParameterCameraRigPin = CallSetParameter->FindPinChecked(TEXT("CameraRig"));
221   Записывает в CallSetParameterCameraRigPin->DefaultObject значение CameraRig
224   Объявляет — UEdGraphPin* CallSetParameterNamePin = CallSetParameter->FindPinChecked(TEXT("ParameterName"));
225   Записывает в CallSetParameterNamePin->DefaultValue значение DataParameter->InterfaceParameterName
229   Объявляет — UEdGraphPin* CallSetParameterValuePin = CallSetParameter->FindPinChecked(TEXT("NewValue"));
230   Записывает в CallSetParameterValuePin->PinType значение RigParameterPin->PinType
231   Если (RigParameterPin->LinkedTo.Num() > 0)
233     Вызывает CompilerContext.MovePinLinksToIntermediate(*RigParameterPin, *CallSetParameterValuePin)
235   Иначе
235     Если (UK2Node* MakeLiteral = MakeLiteralValueForPin(CompilerContext, SourceGraph, this, RigParameterPin))
237       Объявляет — UEdGraphPin* ReturnValuePin = MakeLiteral->FindPinChecked(UEdGraphSchema_K2::PN_ReturnValue);
238       Вызывает ReturnValuePin->MakeLinkTo(CallSetParameterValuePin)
240     Иначе
242       Объявляет — FText MissingParameterConnectionMsg = FText::Format( LOCTEXT( "ErrorRequiresLiteral", "SetCameraRigParameter node @@ parameter value '{0}' must have an input connected into it " "(try connecting a MakeStruct, EnumLiteral, or appropriate node)."), FText::FromString(DataParameter->InterfaceParameterName));
248       Вызывает CompilerContext.MessageLog.Error(*MissingParameterConnectionMsg.ToString(), this)
252   Если (PreviousThenPin)
254     Вызывает PreviousThenPin->MakeLinkTo(CurExecPin)
256   Иначе
258     Объявляет — UEdGraphPin* ThisExecPin = GetExecPin();
259     Вызывает CompilerContext.MovePinLinksToIntermediate(*ThisExecPin, *CurExecPin)
262   Записывает в PreviousThenPin значение CallSetParameter->GetThenPin()
266 Если (OriginalThenPin && PreviousThenPin && OriginalThenPin->LinkedTo.Num() > 0)
268   Вызывает CompilerContext.MovePinLinksToIntermediate(*OriginalThenPin, *PreviousThenPin)
271 Вызывает BreakAllNodeLinks()
```

<a id="sym-111517"></a>

## UK2Node_SetCameraRigParameters::AllocateDefaultPins

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_SetCameraRigParameters.h, строка 24 · prototype

```
void UK2Node_SetCameraRigParameters::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0112.md#sym-111508)

Комментарий исходника

```
UEdGraphNode interface.
```

<a id="sym-111518"></a>

## UK2Node_SetCameraRigParameters::GetNodeTitle

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_SetCameraRigParameters.h, строка 25 · prototype

```
FText UK2Node_SetCameraRigParameters::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111512)

<a id="sym-111519"></a>

## UK2Node_SetCameraRigParameters::GetTooltipText

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_SetCameraRigParameters.h, строка 26 · prototype

```
FText UK2Node_SetCameraRigParameters::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0112.md#sym-111513)

<a id="sym-111520"></a>

## UK2Node_SetCameraRigParameters::ExpandNode

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_SetCameraRigParameters.h, строка 27 · prototype

```
void UK2Node_SetCameraRigParameters::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0112.md#sym-111516)

<a id="sym-111521"></a>

## UK2Node_SetCameraRigParameters::ReallocatePinsDuringReconstruction

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_SetCameraRigParameters.h, строка 30 · prototype

```
void UK2Node_SetCameraRigParameters::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

[Разбор связанной реализации](symbols-0112.md#sym-111509)

Комментарий исходника

```
UK2Node interface.
```

<a id="sym-111522"></a>

## UK2Node_SetCameraRigParameters::GetMenuActions

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_SetCameraRigParameters.h, строка 35 · prototype

```
void UK2Node_SetCameraRigParameters::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar,const FAssetData & CameraRigAssetData) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111514)

Комментарий исходника

```
UK2Node_CameraRigBase interface.
```

<a id="sym-111523"></a>

## UK2Node_SingleCameraRigParameterBase::UK2Node_SingleCameraRigParameterBase

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_SingleCameraRigParameterBase.cpp, строка 22 · function

```
UK2Node_SingleCameraRigParameterBase::UK2Node_SingleCameraRigParameterBase(const FObjectInitializer & ObjectInit)
```

AST · строки 22–25

```
23 Инициализирует — : Super(ObjectInit)
24 Пустое тело функции.
```

<a id="sym-111524"></a>

## UK2Node_SingleCameraRigParameterBase::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_SingleCameraRigParameterBase.cpp, строка 27 · function

```
void UK2Node_SingleCameraRigParameterBase::Initialize(const FAssetData & UnloadedCameraRig,const FString & InCameraParameterName,bool bIsTemplateNode)
```

AST · строки 27–45

```
29 Если (!bIsTemplateNode)
31   Объявляет — UCameraRigAsset* LoadedCameraRig = Cast<UCameraRigAsset>(UnloadedCameraRig.GetAsset());
32   Если (ensure(LoadedCameraRig))
34     Если (const UCameraObjectInterfaceBlendableParameter* BlendableParameter = LoadedCameraRig->Interface.FindBlendableParameterByName(InCameraParameterName))
36       Вызывает Initialize(LoadedCameraRig, InCameraParameterName, BlendableParameter->VariableType, BlendableParameter->BlendableStructType)
38     Иначе
38       Если (const UCameraObjectInterfaceDataParameter* DataParameter = LoadedCameraRig->Interface.FindDataParameterByName(InCameraParameterName))
40         Вызывает Initialize(LoadedCameraRig, InCameraParameterName, DataParameter->DataType, DataParameter->DataContainerType, DataParameter->DataTypeObject)
```

<a id="sym-111525"></a>

## UK2Node_SingleCameraRigParameterBase::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_SingleCameraRigParameterBase.cpp, строка 47 · function

```
void UK2Node_SingleCameraRigParameterBase::Initialize(UCameraRigAsset * InCameraRig,const FString & InCameraParameterName,ECameraVariableType InCameraVariableType,const UScriptStruct * InBlendableStructType)
```

AST · строки 47–54

```
49 Записывает в CameraRig значение InCameraRig
50 Записывает в CameraParameterName значение InCameraParameterName
51 Записывает в CameraParameterType значение EK2Node_CameraParameterType::Blendable
52 Записывает в BlendableCameraParameterType значение InCameraVariableType
53 Записывает в BlendableStructType значение InBlendableStructType
```

<a id="sym-111526"></a>

## UK2Node_SingleCameraRigParameterBase::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_SingleCameraRigParameterBase.cpp, строка 56 · function

```
void UK2Node_SingleCameraRigParameterBase::Initialize(UCameraRigAsset * InCameraRig,const FString & InCameraParameterName,ECameraContextDataType InCameraContextDataType,ECameraContextDataContainerType InCameraContextDataContainerType,const UObject * InCameraContextDataTypeObject)
```

AST · строки 56–64

```
58 Записывает в CameraRig значение InCameraRig
59 Записывает в CameraParameterName значение InCameraParameterName
60 Записывает в CameraParameterType значение EK2Node_CameraParameterType::Data
61 Записывает в DataCameraParameterType значение InCameraContextDataType
62 Записывает в DataCameraParameterContainerType значение InCameraContextDataContainerType
63 Записывает в DataCameraParameterTypeObject значение const_cast<UObject*>(InCameraContextDataTypeObject)
```

<a id="sym-111527"></a>

## UK2Node_SingleCameraRigParameterBase::GetIconAndTint

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_SingleCameraRigParameterBase.cpp, строка 66 · function

```
FSlateIcon UK2Node_SingleCameraRigParameterBase::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 66–83

```
68 Объявляет — UEdGraphPin* ParameterValuePin = FindPin(CameraParameterName);
69 Если (ParameterValuePin)
71   Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
72   Записывает в OutColor значение K2Schema->GetPinTypeColor(ParameterValuePin->PinType)
74   Ветка препроцессора — #if UE_VERSION_NEWER_THAN_OR_EQUAL(5,6,0)
75     Если (UStruct* Struct = Cast<UStruct>(ParameterValuePin->PinType.PinSubCategoryObject.Get()))
77       Возвращает FSlateIconFinder::FindIconForClass(Struct)
82 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.AllClasses.VariableIcon")
```

<a id="sym-111528"></a>

## UK2Node_SingleCameraRigParameterBase::GetParameterPinType

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_SingleCameraRigParameterBase.cpp, строка 85 · function

```
FEdGraphPinType UK2Node_SingleCameraRigParameterBase::GetParameterPinType() const
```

AST · строки 85–101

```
87 Объявляет — FEdGraphPinType PinType;
88 Выбор ветви — switch (CameraParameterType)
90   Ветка EK2Node_CameraParameterType::Blendable
91     Записывает в PinType значение UK2Node_CameraRigBase::MakeBlendableParameterPinType(BlendableCameraParameterType, BlendableStructType)
92     Выходит из ближайшего цикла или switch — break;
93   Ветка EK2Node_CameraParameterType::Data
94     Записывает в PinType значение UK2Node_CameraRigBase::MakeDataParameterPinType(DataCameraParameterType, DataCameraParameterContainerType, DataCameraParameterTypeObject)
95     Выходит из ближайшего цикла или switch — break;
96   Ветка default
97     Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Wildcard
98     Выходит из ближайшего цикла или switch — break;
100 Возвращает PinType
```

<a id="sym-111529"></a>

## UK2Node_SingleCameraRigParameterBase::UK2Node_SingleCameraRigParameterBase

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_SingleCameraRigParameterBase.h, строка 30 · prototype

```
UK2Node_SingleCameraRigParameterBase::UK2Node_SingleCameraRigParameterBase(const FObjectInitializer & ObjectInit)
```

[Разбор связанной реализации](symbols-0112.md#sym-111523)

<a id="sym-111530"></a>

## UK2Node_SingleCameraRigParameterBase::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_SingleCameraRigParameterBase.h, строка 32 · prototype

```
void UK2Node_SingleCameraRigParameterBase::Initialize(const FAssetData & UnloadedCameraRig,const FString & InCameraParameterName,bool bIsTemplateNode)
```

[Разбор связанной реализации](symbols-0112.md#sym-111524)

<a id="sym-111531"></a>

## UK2Node_SingleCameraRigParameterBase::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_SingleCameraRigParameterBase.h, строка 33 · prototype

```
void UK2Node_SingleCameraRigParameterBase::Initialize(UCameraRigAsset * InCameraRig,const FString & InCameraParameterName,ECameraVariableType InCameraVariableType,const UScriptStruct * InBlendableStructType)
```

[Разбор связанной реализации](symbols-0112.md#sym-111525)

<a id="sym-111532"></a>

## UK2Node_SingleCameraRigParameterBase::Initialize

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_SingleCameraRigParameterBase.h, строка 34 · prototype

```
void UK2Node_SingleCameraRigParameterBase::Initialize(UCameraRigAsset * InCameraRig,const FString & InCameraParameterName,ECameraContextDataType InCameraContextDataType,ECameraContextDataContainerType InCameraContextDataContainerType,const UObject * InCameraContextDataTypeObject)
```

[Разбор связанной реализации](symbols-0112.md#sym-111526)

<a id="sym-111533"></a>

## UK2Node_SingleCameraRigParameterBase::GetIconAndTint

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_SingleCameraRigParameterBase.h, строка 39 · prototype

```
FSlateIcon UK2Node_SingleCameraRigParameterBase::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111527)

Комментарий исходника

```
UEdGraphNode interface.
```

<a id="sym-111534"></a>

## UK2Node_SingleCameraRigParameterBase::GetParameterPinType

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/BlueprintGraph/K2Node_SingleCameraRigParameterBase.h, строка 43 · prototype

```
FEdGraphPinType UK2Node_SingleCameraRigParameterBase::GetParameterPinType() const
```

[Разбор связанной реализации](symbols-0112.md#sym-111528)

<a id="sym-111535"></a>

## FGameplayCamerasUncookedOnlyModule::StartupModule

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/GameplayCamerasUncookedOnlyModule.cpp, строка 10 · function

```
void FGameplayCamerasUncookedOnlyModule::StartupModule()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-111536"></a>

## FGameplayCamerasUncookedOnlyModule::ShutdownModule

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/GameplayCamerasUncookedOnlyModule.cpp, строка 14 · function

```
void FGameplayCamerasUncookedOnlyModule::ShutdownModule()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-111537"></a>

## IMPLEMENT_MODULE

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/GameplayCamerasUncookedOnlyModule.cpp, строка 19 · prototype

```
IMPLEMENT_MODULE(FGameplayCamerasUncookedOnlyModule,GameplayCamerasUncookedOnly)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-111538"></a>

## UE::Cameras::FCameraContextDataPinTypeHelper::GetPinType

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/Helpers/CameraContextDataPinTypeHelper.cpp, строка 10 · function

```
FEdGraphPinType UE::Cameras::FCameraContextDataPinTypeHelper::GetPinType(ECameraContextDataType DataType,ECameraContextDataContainerType DataContainerType,const UObject * DataTypeObject)
```

AST · строки 10–50

```
12 Объявляет — FName PinCategory = UEdGraphSchema_K2::PC_Name;
13 Объявляет — UObject* PinSubCategoryObject = const_cast<UObject*>(DataTypeObject);
14 Выбор ветви — switch (DataType)
16   Ветка ECameraContextDataType::Name
17     Записывает в PinCategory значение UEdGraphSchema_K2::PC_Name
18     Выходит из ближайшего цикла или switch — break;
19   Ветка ECameraContextDataType::String
20     Записывает в PinCategory значение UEdGraphSchema_K2::PC_String
21     Выходит из ближайшего цикла или switch — break;
22   Ветка ECameraContextDataType::Enum
23     Записывает в PinCategory значение UEdGraphSchema_K2::PC_Byte
24     Выходит из ближайшего цикла или switch — break;
25   Ветка ECameraContextDataType::Struct
26     Записывает в PinCategory значение UEdGraphSchema_K2::PC_Struct
27     Выходит из ближайшего цикла или switch — break;
28   Ветка ECameraContextDataType::Object
29     Записывает в PinCategory значение UEdGraphSchema_K2::PC_Object
30     Выходит из ближайшего цикла или switch — break;
31   Ветка ECameraContextDataType::Class
32     Записывает в PinCategory значение UEdGraphSchema_K2::PC_Class
33     Выходит из ближайшего цикла или switch — break;
36 Объявляет — EPinContainerType PinContainerType = EPinContainerType::None;
37 Выбор ветви — switch (DataContainerType)
39   Ветка ECameraContextDataContainerType::Array
40     Записывает в PinContainerType значение EPinContainerType::Array
41   Ветка default
42     Выходит из ближайшего цикла или switch — break;
45 Объявляет — FEdGraphPinType PinType;
46 Записывает в PinType.PinCategory значение PinCategory
47 Записывает в PinType.PinSubCategoryObject значение PinSubCategoryObject
48 Записывает в PinType.ContainerType значение PinContainerType
49 Возвращает PinType
```

<a id="sym-111539"></a>

## UE::Cameras::FCameraVariablePinTypeHelper::GetPinType

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Private/Helpers/CameraVariablePinTypeHelper.cpp, строка 10 · function

```
FEdGraphPinType UE::Cameras::FCameraVariablePinTypeHelper::GetPinType(ECameraVariableType VariableType,const UScriptStruct * BlendableStructType)
```

AST · строки 10–83

```
12 Объявляет — FName PinCategory;
13 Объявляет — FName PinSubCategory;
14 Объявляет — UObject* PinSubCategoryObject = nullptr;
15 Выбор ветви — switch (VariableType)
17   Ветка ECameraVariableType::Boolean
18     Записывает в PinCategory значение UEdGraphSchema_K2::PC_Boolean
19     Выходит из ближайшего цикла или switch — break;
20   Ветка ECameraVariableType::Integer32
21     Записывает в PinCategory значение UEdGraphSchema_K2::PC_Int
22     Выходит из ближайшего цикла или switch — break;
23   Ветка ECameraVariableType::Float
25     Записывает в PinCategory значение UEdGraphSchema_K2::PC_Real
26     Записывает в PinSubCategory значение UEdGraphSchema_K2::PC_Float
27     Выходит из ближайшего цикла или switch — break;
28   Ветка ECameraVariableType::Double
29     Записывает в PinCategory значение UEdGraphSchema_K2::PC_Real
30     Записывает в PinSubCategory значение UEdGraphSchema_K2::PC_Double
31     Выходит из ближайшего цикла или switch — break;
32   Ветка ECameraVariableType::Vector2f
33     Записывает в PinCategory значение UEdGraphSchema_K2::PC_Struct
34     Записывает в PinSubCategoryObject значение TVariantStructure<FVector2f>::Get()
35     Выходит из ближайшего цикла или switch — break;
36   Ветка ECameraVariableType::Vector2d
37     Записывает в PinCategory значение UEdGraphSchema_K2::PC_Struct
38     Записывает в PinSubCategoryObject значение TBaseStructure<FVector2D>::Get()
39     Выходит из ближайшего цикла или switch — break;
40   Ветка ECameraVariableType::Vector3f
41     Записывает в PinCategory значение UEdGraphSchema_K2::PC_Struct
42     Записывает в PinSubCategoryObject значение TVariantStructure<FVector3f>::Get()
43     Выходит из ближайшего цикла или switch — break;
44   Ветка ECameraVariableType::Vector3d
45     Записывает в PinCategory значение UEdGraphSchema_K2::PC_Struct
46     Записывает в PinSubCategoryObject значение TBaseStructure<FVector>::Get()
47     Выходит из ближайшего цикла или switch — break;
48   Ветка ECameraVariableType::Vector4f
49     Записывает в PinCategory значение UEdGraphSchema_K2::PC_Struct
50     Записывает в PinSubCategoryObject значение TVariantStructure<FVector4f>::Get()
51     Выходит из ближайшего цикла или switch — break;
52   Ветка ECameraVariableType::Vector4d
53     Записывает в PinCategory значение UEdGraphSchema_K2::PC_Struct
54     Записывает в PinSubCategoryObject значение TBaseStructure<FVector4>::Get()
55     Выходит из ближайшего цикла или switch — break;
56   Ветка ECameraVariableType::Rotator3f
57     Записывает в PinCategory значение UEdGraphSchema_K2::PC_Struct
58     Записывает в PinSubCategoryObject значение TVariantStructure<FRotator3f>::Get()
59     Выходит из ближайшего цикла или switch — break;
60   Ветка ECameraVariableType::Rotator3d
61     Записывает в PinCategory значение UEdGraphSchema_K2::PC_Struct
62     Записывает в PinSubCategoryObject значение TBaseStructure<FRotator>::Get()
63     Выходит из ближайшего цикла или switch — break;
64   Ветка ECameraVariableType::Transform3f
65     Записывает в PinCategory значение UEdGraphSchema_K2::PC_Struct
66     Записывает в PinSubCategoryObject значение TVariantStructure<FTransform3f>::Get()
67     Выходит из ближайшего цикла или switch — break;
68   Ветка ECameraVariableType::Transform3d
69     Записывает в PinCategory значение UEdGraphSchema_K2::PC_Struct
70     Записывает в PinSubCategoryObject значение TBaseStructure<FTransform>::Get()
71     Выходит из ближайшего цикла или switch — break;
72   Ветка ECameraVariableType::BlendableStruct
73     Записывает в PinCategory значение UEdGraphSchema_K2::PC_Struct
74     Записывает в PinSubCategoryObject значение const_cast<UScriptStruct*>(BlendableStructType)
75     Выходит из ближайшего цикла или switch — break;
78 Объявляет — FEdGraphPinType PinType;
79 Записывает в PinType.PinCategory значение PinCategory
80 Записывает в PinType.PinSubCategory значение PinSubCategory
81 Записывает в PinType.PinSubCategoryObject значение PinSubCategoryObject
82 Возвращает PinType
```

<a id="sym-111540"></a>

## UE::Cameras::FCameraContextDataPinTypeHelper::GetPinType

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Public/Helpers/CameraContextDataPinTypeHelper.h, строка 17 · prototype

```
UE_API FEdGraphPinType UE::Cameras::FCameraContextDataPinTypeHelper::GetPinType(ECameraContextDataType DataType,ECameraContextDataContainerType DataContainerType,const UObject * DataTypeObject)
```

[Разбор связанной реализации](symbols-0112.md#sym-111538)

<a id="sym-111541"></a>

## UE::Cameras::FCameraVariablePinTypeHelper::GetPinType

Plugins/Cameras/GameplayCameras/Source/GameplayCamerasUncookedOnly/Public/Helpers/CameraVariablePinTypeHelper.h, строка 17 · prototype

```
UE_API FEdGraphPinType UE::Cameras::FCameraVariablePinTypeHelper::GetPinType(ECameraVariableType VariableType,const UScriptStruct * BlendableStructType)
```

[Разбор связанной реализации](symbols-0112.md#sym-111539)

<a id="sym-111542"></a>

## Chaos::FClothComplexColliders::FClothComplexColliders

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothComplexColliders.cpp, строка 13 · function

```
Chaos::FClothComplexColliders::FClothComplexColliders(Softs::FEvolution * InEvolution,int32 InCollisionRangeId)
```

AST · строки 13–19

```
16 Инициализирует — : Evolution(InEvolution) , CollisionRangeId(InCollisionRangeId)
18 Пустое тело функции.
```

<a id="sym-111543"></a>

## Chaos::FClothComplexColliders::Reset

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothComplexColliders.cpp, строка 21 · function

```
void Chaos::FClothComplexColliders::Reset()
```

AST · строки 21–27

```
23 Вызывает CollisionSubBones.Reset()
24 Вызывает SkinnedLevelSets.Reset()
25 Вызывает MLLevelSets.Reset()
26 Вызывает SkinnedTriangleMeshes.Reset()
```

<a id="sym-111544"></a>

## Chaos::FClothComplexColliders::AddSubBoneIndices

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothComplexColliders.cpp, строка 29 · function

```
void Chaos::FClothComplexColliders::AddSubBoneIndices(const TArray<int32> & InSubBoneIndices)
```

AST · строки 29–39

```
31 Объявляет — const int32 Offset = CollisionSubBones.Size();
32 Вызывает CollisionSubBones.AddSubBones(InSubBoneIndices.Num())
34 Цикл — for (int32 Index = 0; Index < InSubBoneIndices.Num(); ++Index)
36   Записывает в CollisionSubBones.BoneIndices[Index + Offset] значение InSubBoneIndices[Index]
37   Записывает в CollisionSubBones.BaseTransforms[Index + Offset] значение Softs::FSolverRigidTransform3::Identity
```

<a id="sym-111545"></a>

## Chaos::FClothComplexColliders::AddSkinnedLevelSet

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothComplexColliders.cpp, строка 41 · function

```
void Chaos::FClothComplexColliders::AddSkinnedLevelSet(int32 Index,const TArray<int32> & MappedSubBones,const FImplicitObjectPtr & SkinnedLevelSet)
```

AST · строки 41–47

```
43 Объявляет — FSkinnedLevelSetData& NewData = SkinnedLevelSets.AddDefaulted_GetRef();
44 Записывает в NewData.Index значение Index
45 Записывает в NewData.MappedSubBones значение MappedSubBones
46 Записывает в NewData.SkinnedLevelSet значение SkinnedLevelSet
```

<a id="sym-111546"></a>

## Chaos::FClothComplexColliders::AddMLLevelSet

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothComplexColliders.cpp, строка 49 · function

```
void Chaos::FClothComplexColliders::AddMLLevelSet(int32 Index,const TArray<int32> & MappedSubBones,const FImplicitObjectPtr & MLLevelSet)
```

AST · строки 49–55

```
51 Объявляет — FMLLevelSetData& NewData = MLLevelSets.AddDefaulted_GetRef();
52 Записывает в NewData.Index значение Index
53 Записывает в NewData.MappedSubBones значение MappedSubBones
54 Записывает в NewData.MLLevelSet значение MLLevelSet
```

<a id="sym-111547"></a>

## Chaos::FClothComplexColliders::AddSkinnedTriangleMesh

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothComplexColliders.cpp, строка 57 · function

```
void Chaos::FClothComplexColliders::AddSkinnedTriangleMesh(int32 Index,const TArray<int32> & MappedSubBones,const FImplicitObjectPtr & SkinnedTriangleMesh)
```

AST · строки 57–65

```
59 Объявляет — FSkinnedTriangleMeshData& NewData = SkinnedTriangleMeshes.AddDefaulted_GetRef();
60 Записывает в NewData.Index значение Index
61 Записывает в NewData.MappedSubBones значение MappedSubBones
62 Записывает в NewData.SkinnedTriangleMesh значение SkinnedTriangleMesh
63 Объявляет — const FSkinnedTriangleMesh& TriMesh = SkinnedTriangleMesh->GetObjectChecked<FSkinnedTriangleMesh>();
64 Вызывает NewData.SkinnedPositions.SetNum(TriMesh.GetBoneData().Num())
```

<a id="sym-111548"></a>

## Chaos::FClothComplexColliders::Update

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothComplexColliders.cpp, строка 67 · function

```
void Chaos::FClothComplexColliders::Update(const Softs::FSolverTransform3 & ComponentToLocalSpace,const TArray<FTransform> & BoneTransforms,const TConstArrayView<Softs::FSolverRigidTransform3> & CollisionRangeTransforms)
```

AST · строки 67–92

```
69 Цикл — for (uint32 Index = 0; Index < CollisionSubBones.Size(); ++Index)
71   Объявляет — const int32 BoneIndex = CollisionSubBones.BoneIndices[Index];
72   Записывает в CollisionSubBones.Transforms[Index] значение BoneTransforms.IsValidIndex(BoneIndex) ? CollisionSubBones.BaseTransforms[Index] * Softs::FSolverTransform3(BoneTransforms[BoneIndex]) * ComponentToLocalSpace : CollisionSubBones.BaseTransforms[Index] * ComponentToLocalSpace
77 Перебор — for (FSkinnedTriangleMeshData& Data : SkinnedTriangleMeshes)
80   Объявляет — FTransform RootTransform(CollisionRangeTransforms[Data.Index]);
81   Вызывает RootTransform.SetScale3D(FVector::OneVector)
82   Объявляет — const FTransform RootTransformInv = RootTransform.Inverse();
83   Объявляет — TArray<FTransform> SubBoneTransforms;
84   Вызывает SubBoneTransforms.Reserve(Data.MappedSubBones.Num())
85   Перебор — for (int32 SubBoneIndex : Data.MappedSubBones)
87     Вызывает SubBoneTransforms.Emplace(FTransform(CollisionSubBones.Transforms[SubBoneIndex]) * RootTransformInv)
89   Объявляет — FSkinnedTriangleMesh& SkinnedTriangleMesh = Data.SkinnedTriangleMesh->GetObjectChecked<FSkinnedTriangleMesh>();
90   Вызывает SkinnedTriangleMesh.SkinPositions(SubBoneTransforms, TArrayView<Softs::FSolverVec3>(Data.SkinnedPositions.Positions))
```

<a id="sym-111549"></a>

## Chaos::FClothComplexColliders::ResetStartPose

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothComplexColliders.cpp, строка 94 · function

```
void Chaos::FClothComplexColliders::ResetStartPose()
```

AST · строки 94–111

```
96 Цикл — for (uint32 Index = 0; Index < CollisionSubBones.Size(); ++Index)
98   Записывает в CollisionSubBones.OldTransforms[Index] значение CollisionSubBones.Transforms[Index]
99   Записывает в CollisionSubBones.X[Index] значение CollisionSubBones.Transforms[Index].GetTranslation()
100   Записывает в CollisionSubBones.R[Index] значение CollisionSubBones.Transforms[Index].GetRotation()
101   Записывает в CollisionSubBones.V[Index] значение CollisionSubBones.W[Index] = Softs::FSolverVec3(0.f)
103 Перебор — for (FSkinnedTriangleMeshData& Data : SkinnedTriangleMeshes)
105   Цикл — for (int32 VtxIndex = 0; VtxIndex < Data.SkinnedPositions.Positions.Num(); ++VtxIndex)
107     Записывает в Data.SkinnedPositions.OldPositions[VtxIndex] значение Data.SkinnedPositions.Positions[VtxIndex]
108     Записывает в Data.SkinnedPositions.SolverSpaceVelocities[VtxIndex] значение Softs::FSolverVec3(0.f)
```

<a id="sym-111550"></a>

## Chaos::FClothComplexColliders::SwapBuffersForFrameFlip

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothComplexColliders.cpp, строка 113 · function

```
void Chaos::FClothComplexColliders::SwapBuffersForFrameFlip()
```

AST · строки 113–120

```
115 Вызывает Swap(CollisionSubBones.OldTransforms, CollisionSubBones.Transforms)
116 Перебор — for (FSkinnedTriangleMeshData& TriMeshData : SkinnedTriangleMeshes)
118   Вызывает Swap(TriMeshData.SkinnedPositions.OldPositions, TriMeshData.SkinnedPositions.Positions)
```

<a id="sym-111551"></a>

## Chaos::FClothComplexColliders::KinematicUpdate

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothComplexColliders.cpp, строка 122 · function

```
void Chaos::FClothComplexColliders::KinematicUpdate(const Softs::FSolverCollisionParticlesRange & Particles,const Softs::FSolverReal Dt,const Softs::FSolverReal Alpha)
```

AST · строки 122–195

```
124 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FClothComplexColliders_KinematicUpdate)
125 Вызывает check(Particles.GetRangeId() == CollisionRangeId)
127 Объявляет — const Softs::FSolverReal OneMinusAlpha = (Softs::FSolverReal)1.f - Alpha;
128 Цикл — for (uint32 Index = 0; Index < CollisionSubBones.Size(); ++Index)
130   Объявляет — const Softs::FSolverVec3 NewX = Alpha * CollisionSubBones.Transforms[Index].GetTranslation() + OneMinusAlpha * CollisionSubBones.OldTransforms[Index].GetTranslation();
131   Записывает в CollisionSubBones.V[Index] значение (NewX - CollisionSubBones.X[Index]) / Dt
132   Записывает в CollisionSubBones.X[Index] значение NewX
133   Объявляет — const Softs::FSolverRotation3 NewR = Softs::FSolverRotation3::Slerp(CollisionSubBones.OldTransforms[Index].GetRotation(), CollisionSubBones.Transforms[Index].GetRotation(), Alpha);
134   Объявляет — const Softs::FSolverRotation3 Delta = NewR * CollisionSubBones.R[Index].Inverse();
135   Объявляет — const Softs::FSolverReal Angle = Delta.GetAngle();
136   Объявляет — const Softs::FSolverVec3 Axis = Delta.GetRotationAxis();
137   Записывает в CollisionSubBones.W[Index] значение Axis * Angle / Dt
138   Записывает в CollisionSubBones.R[Index] значение NewR
142 Перебор — for (FSkinnedLevelSetData& Data : SkinnedLevelSets)
144   Вызывает check(Particles.IsValidIndex(Data.Index))
145   Вызывает check(Particles.GetGeometry(Data.Index) == Data.SkinnedLevelSet)
146   Объявляет — TWeightedLatticeImplicitObject<FLevelSet>& SkinnedLevelSet = Data.SkinnedLevelSet->GetObjectChecked<TWeightedLatticeImplicitObject<FLevelSet>>();
148   Объявляет — const FTransform RootTransformInv = TRigidTransform<FReal, 3>(Particles.X(Data.Index), Particles.R(Data.Index)).Inverse();
149   Объявляет — TArray<FTransform> SubBoneTransforms;
150   Вызывает SubBoneTransforms.Reserve(Data.MappedSubBones.Num())
151   Перебор — for (int32 SubBoneIndex : Data.MappedSubBones)
153     Вызывает SubBoneTransforms.Emplace(TRigidTransform<FReal, 3>(CollisionSubBones.X[SubBoneIndex], CollisionSubBones.R[SubBoneIndex]) * RootTransformInv)
155   Вызывает SkinnedLevelSet.DeformPoints(SubBoneTransforms)
156   Вызывает SkinnedLevelSet.UpdateSpatialHierarchy(MinLODSize)
160 Перебор — for (FMLLevelSetData& Data : MLLevelSets)
162   Вызывает check(Particles.IsValidIndex(Data.Index))
163   Вызывает check(Particles.GetGeometry(Data.Index) == Data.MLLevelSet)
164   Объявляет — FMLLevelSet& MLLevelSet = Data.MLLevelSet->GetObjectChecked<FMLLevelSet>();
166   Объявляет — const FTransform RootTransformInv = TRigidTransform<FReal, 3>(Particles.X(Data.Index), Particles.R(Data.Index)).Inverse();
167   Объявляет — TArray<FTransform> SubBoneTransforms;
168   Вызывает SubBoneTransforms.Reserve(Data.MappedSubBones.Num())
169   Перебор — for (int32 SubBoneIndex : Data.MappedSubBones)
171     Вызывает SubBoneTransforms.Emplace(TRigidTransform<FReal, 3>(CollisionSubBones.X[SubBoneIndex], CollisionSubBones.R[SubBoneIndex]) * RootTransformInv)
173   Вызывает MLLevelSet.UpdateActiveBonesRelativeTransforms(SubBoneTransforms)
177 Если (!bSkipSkinnedTriangleMeshKinematicUpdate)
179   Перебор — for (FSkinnedTriangleMeshData& Data : SkinnedTriangleMeshes)
181     Вызывает check(Particles.IsValidIndex(Data.Index))
182     Вызывает check(Particles.GetGeometry(Data.Index) == Data.SkinnedTriangleMesh)
183     Объявляет — FSkinnedTriangleMesh& SkinnedTriangleMesh = Data.SkinnedTriangleMesh->GetObjectChecked<FSkinnedTriangleMesh>();
184     Объявляет — TArrayView<Softs::FSolverVec3> InterpolatedPositions = SkinnedTriangleMesh.GetLocalPositions();
185     Объявляет — const Softs::FSolverRigidTransform3 Frame(Particles.X(Data.Index), Particles.R(Data.Index));
186     Цикл — for (int32 VtxIndex = 0; VtxIndex < InterpolatedPositions.Num(); ++VtxIndex)
189       Записывает в InterpolatedPositions[VtxIndex] значение Frame.TransformPositionNoScale(Alpha * Data.SkinnedPositions.Positions[VtxIndex] + OneMinusAlpha * Data.SkinnedPositions.OldPositions[VtxIndex])
191     Вызывает SkinnedTriangleMesh.UpdateLocalBoundingBox()
192     Вызывает SkinnedTriangleMesh.UpdateSpatialHierarchy(MinLODSize)
```

<a id="sym-111552"></a>

## Chaos::FClothComplexColliders::ApplyPreSimulationTransforms

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothComplexColliders.cpp, строка 197 · function

```
void Chaos::FClothComplexColliders::ApplyPreSimulationTransforms(const Softs::FSolverRigidTransform3 & PreSimulationTransform,const Softs::FSolverVec3 & DeltaLocalSpaceLocation,const TConstArrayView<Softs::FSolverRigidTransform3> & OldParticleTransforms,const TConstArrayView<Softs::FSolverRigidTransform3> & ParticleTransforms,const Softs::FSolverReal Dt)
```

AST · строки 197–220

```
200 Цикл — for (uint32 Index = 0; Index < CollisionSubBones.Size(); ++Index)
203   Записывает в CollisionSubBones.OldTransforms[Index] значение CollisionSubBones.OldTransforms[Index] * PreSimulationTransform
204   Вызывает CollisionSubBones.OldTransforms[Index].AddToTranslation(-DeltaLocalSpaceLocation)
205   Записывает в CollisionSubBones.X[Index] значение CollisionSubBones.OldTransforms[Index].GetTranslation()
206   Записывает в CollisionSubBones.R[Index] значение CollisionSubBones.OldTransforms[Index].GetRotation()
208 Перебор — for (FSkinnedTriangleMeshData& Data : SkinnedTriangleMeshes)
211   Объявляет — const Softs::FSolverRigidTransform3& OldFrame = OldParticleTransforms[Data.Index];
212   Объявляет — const Softs::FSolverRigidTransform3& Frame = ParticleTransforms[Data.Index];
213   Цикл — for (int32 VtxIndex = 0; VtxIndex < Data.SkinnedPositions.Positions.Num(); ++VtxIndex)
215     Объявляет — const Softs::FSolverVec3 OldPosition = OldFrame.TransformPositionNoScale(Data.SkinnedPositions.OldPositions[VtxIndex]);
216     Объявляет — const Softs::FSolverVec3 Position = Frame.TransformPositionNoScale(Data.SkinnedPositions.Positions[VtxIndex]);
217     Записывает в Data.SkinnedPositions.SolverSpaceVelocities[VtxIndex] значение (Position - OldPosition) / Dt
```

<a id="sym-111553"></a>

## Chaos::FClothComplexColliders::ExtractComplexColliderBoneData

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothComplexColliders.cpp, строка 223 · function

```
void Chaos::FClothComplexColliders::ExtractComplexColliderBoneData(TMap<Softs::FParticleRangeIndex,Softs::FPBDComplexColliderBoneData> & BoneData) const
```

AST · строки 223–236

```
225 Перебор — for (const FSkinnedLevelSetData& Data : SkinnedLevelSets)
227   Объявляет — Softs::FPBDComplexColliderBoneData NewBoneData;
228   Записывает в NewBoneData.MappedBoneIndices значение TConstArrayView<int32>(Data.MappedSubBones)
229   Записывает в NewBoneData.X значение TConstArrayView<Softs::FSolverVec3>(CollisionSubBones.X)
230   Записывает в NewBoneData.V значение TConstArrayView<Softs::FSolverVec3>(CollisionSubBones.V)
231   Записывает в NewBoneData.R значение TConstArrayView<Softs::FSolverRotation3>(CollisionSubBones.R)
232   Записывает в NewBoneData.W значение TConstArrayView<Softs::FSolverVec3>(CollisionSubBones.W)
234   Вызывает BoneData.Emplace(Softs::FParticleRangeIndex(CollisionRangeId, Data.Index), MoveTemp(NewBoneData))
```

<a id="sym-111554"></a>

## UChaosClothConfig::UChaosClothConfig

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConfig.cpp, строка 18 · function

```
UChaosClothConfig::UChaosClothConfig()
```

AST · строки 18–19

```
19 Пустое тело функции.
```

<a id="sym-111555"></a>

## UChaosClothConfig::~UChaosClothConfig

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConfig.cpp, строка 21 · function

```
UChaosClothConfig::~UChaosClothConfig()
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-111556"></a>

## UChaosClothConfig::MigrateFrom

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConfig.cpp, строка 24 · function

```
void UChaosClothConfig::MigrateFrom(const FClothConfig_Legacy & ClothConfig)
```

AST · строки 24–96

```
26 Ветка препроцессора — #if WITH_EDITORONLY_DATA
42   Объявляет — const float VerticalStiffness = ClothConfig.VerticalConstraintConfig.Stiffness;
44   Объявляет — const float HorizontalStiffness = ClothConfig.HorizontalConstraintConfig.Stiffness;
46   Записывает в EdgeStiffnessWeighted.Low значение EdgeStiffnessWeighted.High = FMath::Clamp((VerticalStiffness + HorizontalStiffness) * 0.5f + 0.5f, 0.f, 1.f)
48   Записывает в BendingStiffnessWeighted.Low значение BendingStiffnessWeighted.High = FMath::Clamp( ClothConfig.BendConstraintConfig.Stiffness + 0.5f, 0.f, 1.f)
51   Записывает в AreaStiffnessWeighted.Low значение AreaStiffnessWeighted.High = FMath::Clamp( ClothConfig.ShearConstraintConfig.Stiffness + 0.5f, 0.f, 1.f)
54   Записывает в AnimDriveStiffness.Low значение 0.f
55   Записывает в AnimDriveStiffness.High значение FMath::Clamp(ClothConfig.AnimDriveSpringStiffness + 0.5f, 0.f, 1.f)
57   Записывает в AnimDriveDamping.Low значение 0.f
58   Записывает в AnimDriveDamping.High значение FMath::Clamp(ClothConfig.AnimDriveDamperStiffness, 0.f, 1.f)
60   Записывает в FrictionCoefficient значение FMath::Clamp(ClothConfig.Friction, 0.f, 10.f)
62   Записывает в bUseBendingElements значение false
63   Записывает в bUseSelfCollisions значение (ClothConfig.SelfCollisionRadius > 0.f && ClothConfig.SelfCollisionStiffness > 0.f)
65   Записывает в TetherStiffness.Low значение FMath::Clamp(ClothConfig.TetherStiffness + 0.5f, 0.f, 1.f)
66   Записывает в TetherStiffness.High значение 1.f
67   Записывает в TetherScale.Low значение TetherScale.High = FMath::Clamp(ClothConfig.TetherLimit, 0.01f, 10.f)
68   Записывает в ShapeTargetStiffness значение 0.f
70   Записывает в bUsePointBasedWindModel значение (ClothConfig.WindMethod == EClothingWindMethod_Legacy::Legacy)
71   Записывает в Drag.Low значение Drag.High = bUsePointBasedWindModel ? 0.07f : ClothConfig.WindDragCoefficient
72   Записывает в Lift.Low значение Lift.High = bUsePointBasedWindModel ? 0.035f : ClothConfig.WindLiftCoefficient
75   Объявляет — constexpr float DampStiffnesssFreq = 10.0f;
76   Объявляет — constexpr float PrecalcLog2 = 0.69314718f;
77   Объявляет — const float Damping = (ClothConfig.Damping.X + ClothConfig.Damping.Y + ClothConfig.Damping.Z) / 3.f;
78   Объявляет — const float DampStiffFreqRatio = DampStiffnesssFreq / ClothConfig.StiffnessFrequency;
79   Объявляет — const float ExpDamp = DampStiffFreqRatio * FMath::Log2(1.0f - Damping);
80   Объявляет — const float AdjustedDamping = 1.0f - FMath::Exp(ExpDamp * PrecalcLog2);
81   Записывает в DampingCoefficient значение FMath::Clamp(AdjustedDamping, 0.f, 1.f)
83   Записывает в CollisionThickness значение FMath::Clamp(ClothConfig.CollisionThickness, 0.f, 1000.f)
84   Записывает в SelfCollisionThickness значение FMath::Clamp(ClothConfig.SelfCollisionRadius, 0.f, 1000.f)
86   Записывает в LinearVelocityScale значение ClothConfig.LinearInertiaScale * 0.75f
87   Объявляет — const FVector AngularInertiaScale = ClothConfig.AngularInertiaScale * ClothConfig.CentrifugalInertiaScale * 0.75f;
88   Записывает в AngularVelocityScale значение (AngularInertiaScale.X + AngularInertiaScale.Y + AngularInertiaScale.Z) / 3.f
90   Записывает в bUseGravityOverride значение ClothConfig.bUseGravityOverride
91   Записывает в GravityScale значение ClothConfig.GravityScale
92   Записывает в Gravity значение ClothConfig.GravityOverride
94   Записывает в bUseLegacyBackstop значение true
```

<a id="sym-111557"></a>

## UChaosClothConfig::MigrateFrom

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConfig.cpp, строка 98 · function

```
void UChaosClothConfig::MigrateFrom(const UClothSharedConfigCommon * ClothSharedConfig)
```

AST · строки 98–128

```
100 Ветка препроцессора — #if WITH_EDITORONLY_DATA
101   Если (const UChaosClothSharedSimConfig* const ChaosClothSharedSimConfig = Cast<UChaosClothSharedSimConfig>(ClothSharedConfig))
103     Объявляет — const int32 ChaosClothConfigCustomVersion = GetLinkerCustomVersion(FChaosClothConfigCustomVersion::GUID);
105     Если (ChaosClothConfigCustomVersion < FChaosClothConfigCustomVersion::AddDampingThicknessMigration)
107       Если (ChaosClothSharedSimConfig->bUseDampingOverride_DEPRECATED)
109         Записывает в DampingCoefficient значение ChaosClothSharedSimConfig->Damping_DEPRECATED
111       Записывает в CollisionThickness значение ChaosClothSharedSimConfig->CollisionThickness_DEPRECATED
113     Если (ChaosClothConfigCustomVersion < FChaosClothConfigCustomVersion::AddGravitySelfCollisionMigration)
115       Записывает в SelfCollisionThickness значение ChaosClothSharedSimConfig->SelfCollisionThickness_DEPRECATED
116       Записывает в bUseGravityOverride значение ChaosClothSharedSimConfig->bUseGravityOverride_DEPRECATED
117       Записывает в GravityScale значение ChaosClothSharedSimConfig->GravityScale_DEPRECATED
118       Записывает в Gravity значение ChaosClothSharedSimConfig->Gravity_DEPRECATED
120     Объявляет — const int32 UE5ReleaseStreamObjectVersion = GetLinkerCustomVersion(FUE5ReleaseStreamObjectVersion::GUID);
121     Если (UE5ReleaseStreamObjectVersion < FUE5ReleaseStreamObjectVersion::ChaosClothFictitiousAngularVelocitySubframeFix)
123       Записывает в FictitiousAngularScale значение FMath::Clamp(FictitiousAngularScale * (float)ChaosClothSharedSimConfig->SubdivisionCount, 0.f, 2.f)
```

<a id="sym-111558"></a>

## UChaosClothConfig::Serialize

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConfig.cpp, строка 130 · function

```
void UChaosClothConfig::Serialize(FArchive & Ar)
```

AST · строки 130–138

```
132 Вызывает Super::Serialize(Ar)
133 Вызывает Ar.UsingCustomVersion(FChaosClothConfigCustomVersion::GUID)
134 Вызывает Ar.UsingCustomVersion(FPhysicsObjectVersion::GUID)
135 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
136 Вызывает Ar.UsingCustomVersion(FFortniteReleaseBranchCustomObjectVersion::GUID)
137 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
```

<a id="sym-111559"></a>

## UChaosClothConfig::PostLoad

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConfig.cpp, строка 140 · function

```
void UChaosClothConfig::PostLoad()
```

AST · строки 140–229

```
142 Вызывает Super::PostLoad()
144 Ветка препроцессора — #if WITH_EDITORONLY_DATA
145   Объявляет — const int32 ChaosClothConfigCustomVersion = GetLinkerCustomVersion(FChaosClothConfigCustomVersion::GUID);
146   Объявляет — const int32 PhysicsObjectVersion = GetLinkerCustomVersion(FPhysicsObjectVersion::GUID);
147   Объявляет — const int32 FortniteMainBranchObjectVersion = GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID);
148   Объявляет — const int32 UE5ReleaseStreamObjectVersion = GetLinkerCustomVersion(FUE5ReleaseStreamObjectVersion::GUID);
149   Объявляет — const int32 FortniteReleaseBranchCustomObjectVersion = GetLinkerCustomVersion(FFortniteReleaseBranchCustomObjectVersion::GUID);
151   Если (ChaosClothConfigCustomVersion < FChaosClothConfigCustomVersion::UpdateDragDefault)
153     Записывает в DragCoefficient_DEPRECATED значение 0.07f
156   Если (ChaosClothConfigCustomVersion < FChaosClothConfigCustomVersion::RemoveInternalConfigParameters)
158     Записывает в MinPerParticleMass значение 0.0001f
161   Если (ChaosClothConfigCustomVersion < FChaosClothConfigCustomVersion::AddLegacyBackstopParameter)
163     Записывает в bUseLegacyBackstop значение true
166   Если (PhysicsObjectVersion < FPhysicsObjectVersion::ChaosClothAddWeightedValue && FortniteMainBranchObjectVersion < FFortniteMainBranchObjectVersion::ChaosClothAddWeightedValue)
169     Записывает в AnimDriveStiffness.Low значение 0.f
170     Записывает в AnimDriveStiffness.High значение FMath::Clamp(FMath::Loge(AnimDriveSpringStiffness_DEPRECATED) / FMath::Loge(1.e3f) + 1.f, 0.f, 1.f)
173   Если (TetherMode_DEPRECATED != EChaosClothTetherMode::MaxChaosClothTetherMode)
176     Записывает в bUseGeodesicDistance значение (TetherMode_DEPRECATED != EChaosClothTetherMode::FastTetherFastLength)
177     Записывает в TetherMode_DEPRECATED значение EChaosClothTetherMode::MaxChaosClothTetherMode
180   Если (FortniteMainBranchObjectVersion < FFortniteMainBranchObjectVersion::ChaosClothAddfictitiousforces)
182     Записывает в FictitiousAngularScale значение 0.f
185   Если (PhysicsObjectVersion < FPhysicsObjectVersion::ChaosClothAddTetherStiffnessWeightMap && FortniteMainBranchObjectVersion < FFortniteMainBranchObjectVersion::ChaosClothAddTetherStiffnessWeightMap)
189     Записывает в TetherStiffness.Low значение FMath::Clamp(FMath::Loge(StrainLimitingStiffness_DEPRECATED) / FMath::Loge(1.e3f) + 1.f, 0.f, 1.f)
190     Записывает в TetherStiffness.High значение 1.f
193   Если (FortniteMainBranchObjectVersion < FFortniteMainBranchObjectVersion::ChaosClothAddTetherScaleAndDragLiftWeightMaps)
195     Записывает в TetherScale.Low значение TetherScale.High = LimitScale_DEPRECATED
196     Записывает в Drag.Low значение Drag.High = DragCoefficient_DEPRECATED
197     Записывает в Lift.Low значение Lift.High = LiftCoefficient_DEPRECATED
200   Если (FortniteMainBranchObjectVersion < FFortniteMainBranchObjectVersion::ChaosClothAddMaterialWeightMaps)
202     Записывает в EdgeStiffnessWeighted.Low значение EdgeStiffnessWeighted.High = EdgeStiffness_DEPRECATED
203     Записывает в BendingStiffnessWeighted.Low значение BendingStiffnessWeighted.High = BendingStiffness_DEPRECATED
204     Записывает в AreaStiffnessWeighted.Low значение AreaStiffnessWeighted.High = AreaStiffness_DEPRECATED
207   Если (FortniteMainBranchObjectVersion < FFortniteMainBranchObjectVersion::ChaosClothFasterDamping && UE5ReleaseStreamObjectVersion < FUE5ReleaseStreamObjectVersion::ChaosClothFasterDamping)
211     Записывает в LocalDampingCoefficient значение DampingCoefficient
212     Записывает в DampingCoefficient значение 0.f
215   Если (FortniteMainBranchObjectVersion < FFortniteMainBranchObjectVersion::ChaosClothAllowZeroBucklingStiffness)
218     Если (BucklingStiffnessWeighted.Low <= 0 && BucklingStiffnessWeighted.High <= 0)
220       Записывает в BucklingStiffnessWeighted.Low значение BucklingStiffnessWeighted.High = 1.f
224   Если (FortniteReleaseBranchCustomObjectVersion < FFortniteReleaseBranchCustomObjectVersion::ChaosClothAddNewFictitiousForcesModes)
226     Записывает в FictitiousForcesModel значение EChaosClothingSimulationSolverFictitiousForcesModel::Legacy
```

<a id="sym-111560"></a>

## UChaosClothConfig::GetMassValue

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConfig.cpp, строка 231 · function

```
float UChaosClothConfig::GetMassValue() const
```

AST · строки 231–240

```
233 Выбор ветви — switch (MassMode)
235   Ветка default
236   Ветка EClothMassMode::Density
236     Возвращает Density
237   Ветка EClothMassMode::TotalMass
237     Возвращает TotalMass
238   Ветка EClothMassMode::UniformMass
238     Возвращает UniformMass
```

<a id="sym-111561"></a>

## UChaosClothSharedSimConfig::UChaosClothSharedSimConfig

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConfig.cpp, строка 242 · function

```
UChaosClothSharedSimConfig::UChaosClothSharedSimConfig()
```

AST · строки 242–243

```
243 Пустое тело функции.
```

<a id="sym-111562"></a>

## UChaosClothSharedSimConfig::~UChaosClothSharedSimConfig

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConfig.cpp, строка 245 · function

```
UChaosClothSharedSimConfig::~UChaosClothSharedSimConfig()
```

AST · строки 245–246

```
246 Пустое тело функции.
```

<a id="sym-111563"></a>

## UChaosClothSharedSimConfig::MigrateFrom

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConfig.cpp, строка 248 · function

```
void UChaosClothSharedSimConfig::MigrateFrom(const FClothConfig_Legacy & ClothConfig)
```

AST · строки 248–256

```
250 Ветка препроцессора — #if WITH_EDITORONLY_DATA
251   Записывает в IterationCount значение FMath::Clamp(int32(ClothConfig.SolverFrequency / 120.f), 1, 100)
252   Записывает в MaxIterationCount значение FMath::Clamp(int32(ClothConfig.SolverFrequency / 30.f), 1, 100)
254   Записывает в bUseDampingOverride_DEPRECATED значение false
```

<a id="sym-111564"></a>

## UChaosClothSharedSimConfig::Serialize

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConfig.cpp, строка 258 · function

```
void UChaosClothSharedSimConfig::Serialize(FArchive & Ar)
```

AST · строки 258–262

```
260 Вызывает Super::Serialize(Ar)
261 Вызывает Ar.UsingCustomVersion(FChaosClothSharedConfigCustomVersion::GUID)
```

<a id="sym-111565"></a>

## UChaosClothSharedSimConfig::PostLoad

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConfig.cpp, строка 264 · function

```
void UChaosClothSharedSimConfig::PostLoad()
```

AST · строки 264–276

```
266 Вызывает Super::PostLoad()
268 Ветка препроцессора — #if WITH_EDITORONLY_DATA
269   Объявляет — const int32 ChaosClothSharedConfigCustomVersion = GetLinkerCustomVersion(FChaosClothSharedConfigCustomVersion::GUID);
271   Если (ChaosClothSharedConfigCustomVersion < FChaosClothSharedConfigCustomVersion::AddGravityOverride)
273     Записывает в bUseGravityOverride_DEPRECATED значение true
```

<a id="sym-111566"></a>

## UChaosClothSharedSimConfig::PostEditChangeChainProperty

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConfig.cpp, строка 279 · function

```
void UChaosClothSharedSimConfig::PostEditChangeChainProperty(FPropertyChangedChainEvent & ChainEvent)
```

AST · строки 279–291

```
281 Вызывает Super::PostEditChangeChainProperty(ChainEvent)
283 Если (ChainEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UChaosClothSharedSimConfig, MaxIterationCount))
285   Записывает в IterationCount значение FMath::Min(IterationCount, MaxIterationCount)
287 Иначе
287   Если (ChainEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UChaosClothSharedSimConfig, IterationCount))
289     Записывает в MaxIterationCount значение FMath::Max(MaxIterationCount, IterationCount)
```

<a id="sym-111567"></a>

## FChaosClothConfigCustomVersion::FChaosClothConfigCustomVersion

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConfigCustomVersion.h, строка 35 · function

```
FChaosClothConfigCustomVersion::FChaosClothConfigCustomVersion()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-111568"></a>

## Chaos::FClothConstraints::FRuleCreator::FRuleCreator

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 68 · function

```
Chaos::FClothConstraints::FRuleCreator::FRuleCreator(FClothConstraints * InConstraints)
```

AST · строки 68–93

```
69 Инициализирует — : Constraints(InConstraints)
71 Вызывает check(Constraints)
72 Вызывает Constraints->Evolution->AllocatePreSubstepParallelInitRange(Constraints->ParticleRangeId, Constraints->NumPreSubstepInits)
73 Вызывает Constraints->Evolution->AllocatePBDExternalForceRulesRange(Constraints->ParticleRangeId, Constraints->NumExternalForceRules)
74 Вызывает Constraints->Evolution->AllocatePostInitialGuessParallelInitRange(Constraints->ParticleRangeId, Constraints->NumConstraintInits)
75 Вызывает Constraints->Evolution->AllocatePreSubstepConstraintRulesRange(Constraints->ParticleRangeId, Constraints->NumPreSubstepConstraintRules)
76 Вызывает Constraints->Evolution->AllocatePerIterationPBDConstraintRulesRange(Constraints->ParticleRangeId, Constraints->NumConstraintRules)
77 Вызывает Constraints->Evolution->AllocatePerIterationCollisionPBDConstraintRulesRange(Constraints->ParticleRangeId, Constraints->NumCollisionConstraintRules)
78 Вызывает Constraints->Evolution->AllocatePerIterationPostCollisionsPBDConstraintRulesRange(Constraints->ParticleRangeId, Constraints->NumPostCollisionConstraintRules)
79 Вызывает Constraints->Evolution->AllocateUpdateLinearSystemRulesRange(Constraints->ParticleRangeId, Constraints->NumUpdateLinearSystemRules)
80 Вызывает Constraints->Evolution->AllocateUpdateLinearSystemCollisionsRulesRange(Constraints->ParticleRangeId, Constraints->NumUpdateLinearSystemCollisionsRules)
81 Вызывает Constraints->Evolution->AllocatePostSubstepConstraintRulesRange(Constraints->ParticleRangeId, Constraints->NumPostprocessingConstraintRules)
83 Записывает в PreSubstepParallelInits значение Constraints->Evolution->GetPreSubstepParallelInitRange(Constraints->ParticleRangeId)
84 Записывает в ExternalForceRules значение Constraints->Evolution->GetPBDExternalForceRulesRange(Constraints->ParticleRangeId)
85 Записывает в PostInitialGuessParallelInits значение Constraints->Evolution->GetPostInitialGuessParallelInitRange(Constraints->ParticleRangeId)
86 Записывает в PreSubstepConstraintRules значение Constraints->Evolution->GetPreSubstepConstraintRulesRange(Constraints->ParticleRangeId)
87 Записывает в PerIterationConstraintRules значение Constraints->Evolution->GetPerIterationPBDConstraintRulesRange(Constraints->ParticleRangeId)
88 Записывает в PerIterationCollisionConstraintRules значение Constraints->Evolution->GetPerIterationCollisionPBDConstraintRulesRange(Constraints->ParticleRangeId)
89 Записывает в PerIterationPostCollisionsConstraintRules значение Constraints->Evolution->GetPerIterationPostCollisionsPBDConstraintRulesRange(Constraints->ParticleRangeId)
90 Записывает в UpdateLinearSystemRules значение Constraints->Evolution->GetUpdateLinearSystemRulesRange(Constraints->ParticleRangeId)
91 Записывает в UpdateLinearSystemCollisionsRules значение Constraints->Evolution->GetUpdateLinearSystemCollisionsRulesRange(Constraints->ParticleRangeId)
92 Записывает в PostSubstepConstraintRules значение Constraints->Evolution->GetPostSubstepConstraintRulesRange(Constraints->ParticleRangeId)
```

<a id="sym-111569"></a>

## Chaos::FClothConstraints::FRuleCreator::~FRuleCreator

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 95 · function

```
Chaos::FClothConstraints::FRuleCreator::~FRuleCreator()
```

AST · строки 95–110

```
97 Если (Constraints)
99   Вызывает check(PreSubstepInitsIndex == Constraints->NumPreSubstepInits)
100   Вызывает check(ExternalForceRulesIndex == Constraints->NumExternalForceRules)
101   Вызывает check(PostInitialGuessInitsIndex == Constraints->NumConstraintInits)
102   Вызывает check(PreSubstepConstraintRulesIndex == Constraints->NumPreSubstepConstraintRules)
103   Вызывает check(ConstraintRuleIndex == Constraints->NumConstraintRules)
104   Вызывает check(CollisionConstraintRulesIndex == Constraints->NumCollisionConstraintRules)
105   Вызывает check(PostCollisionConstraintRulesIndex == Constraints->NumPostCollisionConstraintRules)
106   Вызывает check(UpdateLinearSystemRulesIndex == Constraints->NumUpdateLinearSystemRules)
107   Вызывает check(UpdateLinearSystemCollisionsRulesIndex == Constraints->NumUpdateLinearSystemCollisionsRules)
108   Вызывает check(PostSubstepConstraintRulesIndex == Constraints->NumPostprocessingConstraintRules)
```

<a id="sym-111570"></a>

## Chaos::FClothConstraints::FRuleCreator::PreSubstepParallelInitRule

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 112 · function

```
void Chaos::FClothConstraints::FRuleCreator::PreSubstepParallelInitRule(Softs::FEvolution::ParallelInitFunc && Rule)
```

AST · строки 112–115

```
114 Записывает в PreSubstepParallelInits[PreSubstepInitsIndex++] значение MoveTemp(Rule)
```

<a id="sym-111571"></a>

## Chaos::FClothConstraints::FRuleCreator::AddExternalForceRule

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 117 · function

```
void Chaos::FClothConstraints::FRuleCreator::AddExternalForceRule(Softs::FEvolution::PBDConstraintRuleFunc && Rule)
```

AST · строки 117–120

```
119 Записывает в ExternalForceRules[ExternalForceRulesIndex++] значение MoveTemp(Rule)
```

<a id="sym-111572"></a>

## Chaos::FClothConstraints::FRuleCreator::AddPostInitialGuessParallelInitRule

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 122 · function

```
void Chaos::FClothConstraints::FRuleCreator::AddPostInitialGuessParallelInitRule(Softs::FEvolution::ParallelInitFunc && Rule)
```

AST · строки 122–125

```
124 Записывает в PostInitialGuessParallelInits[PostInitialGuessInitsIndex++] значение MoveTemp(Rule)
```

<a id="sym-111573"></a>

## Chaos::FClothConstraints::FRuleCreator::AddPreSubstepConstraintRule

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 127 · function

```
void Chaos::FClothConstraints::FRuleCreator::AddPreSubstepConstraintRule(Softs::FEvolution::ConstraintRuleFunc && Rule)
```

AST · строки 127–130

```
129 Записывает в PreSubstepConstraintRules[PreSubstepConstraintRulesIndex++] значение MoveTemp(Rule)
```

<a id="sym-111574"></a>

## Chaos::FClothConstraints::FRuleCreator::AddPerIterationPBDConstraintRule

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 132 · function

```
void Chaos::FClothConstraints::FRuleCreator::AddPerIterationPBDConstraintRule(Softs::FEvolution::PBDConstraintRuleFunc && Rule)
```

AST · строки 132–135

```
134 Записывает в PerIterationConstraintRules[ConstraintRuleIndex++] значение MoveTemp(Rule)
```

<a id="sym-111575"></a>

## Chaos::FClothConstraints::FRuleCreator::AddPerIterationCollisionPBDConstraintRule

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 137 · function

```
void Chaos::FClothConstraints::FRuleCreator::AddPerIterationCollisionPBDConstraintRule(Softs::FEvolution::PBDCollisionConstraintRuleFunc && Rule)
```

AST · строки 137–140

```
139 Записывает в PerIterationCollisionConstraintRules[CollisionConstraintRulesIndex++] значение MoveTemp(Rule)
```

<a id="sym-111576"></a>

## Chaos::FClothConstraints::FRuleCreator::AddPerIterationPostCollisionsPBDConstraintRule

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 142 · function

```
void Chaos::FClothConstraints::FRuleCreator::AddPerIterationPostCollisionsPBDConstraintRule(Softs::FEvolution::PBDConstraintRuleFunc && Rule)
```

AST · строки 142–145

```
144 Записывает в PerIterationPostCollisionsConstraintRules[PostCollisionConstraintRulesIndex++] значение MoveTemp(Rule)
```

<a id="sym-111577"></a>

## Chaos::FClothConstraints::FRuleCreator::AddUpdateLinearSystemRule

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 147 · function

```
void Chaos::FClothConstraints::FRuleCreator::AddUpdateLinearSystemRule(Softs::FEvolution::UpdateLinearSystemFunc && Rule)
```

AST · строки 147–150

```
149 Записывает в UpdateLinearSystemRules[UpdateLinearSystemRulesIndex++] значение MoveTemp(Rule)
```

<a id="sym-111578"></a>

## Chaos::FClothConstraints::FRuleCreator::AddUpdateLinearSystemCollisionsRule

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 152 · function

```
void Chaos::FClothConstraints::FRuleCreator::AddUpdateLinearSystemCollisionsRule(Softs::FEvolution::UpdateLinearSystemCollisionsFunc && Rule)
```

AST · строки 152–155

```
154 Записывает в UpdateLinearSystemCollisionsRules[UpdateLinearSystemCollisionsRulesIndex++] значение MoveTemp(Rule)
```

<a id="sym-111579"></a>

## Chaos::FClothConstraints::FRuleCreator::AddPostSubstepConstraintRule

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 157 · function

```
void Chaos::FClothConstraints::FRuleCreator::AddPostSubstepConstraintRule(Softs::FEvolution::ConstraintRuleFunc && Rule)
```

AST · строки 157–160

```
159 Записывает в PostSubstepConstraintRules[PostSubstepConstraintRulesIndex++] значение MoveTemp(Rule)
```

<a id="sym-111580"></a>

## Chaos::FClothConstraints::FRuleCreator::AddExternalForceRule_Apply

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 163 · function

```
void Chaos::FClothConstraints::FRuleCreator::AddExternalForceRule_Apply(ConstraintType * const Constraint)
```

AST · строки 163–170

```
165 Вызывает AddExternalForceRule( [Constraint](Softs::FSolverParticlesRange& Particles, const Softs::FSolverReal Dt) { Constraint->Apply(Particles, Dt); })
```

<a id="sym-111581"></a>

## Chaos::FClothConstraints::FRuleCreator::AddExternalForceRule_Apply::__anond60530760102

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 167 · function

```
Chaos::FClothConstraints::FRuleCreator::AddExternalForceRule_Apply::__anond60530760102(Softs::FSolverParticlesRange& Particles, const Softs::FSolverReal Dt)
```

Лямбда AST · строки 167–169

```
166 Захват лямбды — [Constraint]
168 Вызывает Constraint->Apply(Particles, Dt)
```

<a id="sym-111582"></a>

## Chaos::FClothConstraints::FRuleCreator::AddUpdateLinearSystemRule_UpdateLinearSystem

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 173 · function

```
void Chaos::FClothConstraints::FRuleCreator::AddUpdateLinearSystemRule_UpdateLinearSystem(ConstraintType * const Constraint)
```

AST · строки 173–179

```
175 Вызывает AddUpdateLinearSystemRule([Constraint](const Softs::FSolverParticlesRange& Particles, const FSolverReal Dt, Softs::FEvolutionLinearSystem& LinearSystem) { Constraint->UpdateLinearSystem(Particles, Dt, LinearSystem); })
```

<a id="sym-111583"></a>

## Chaos::FClothConstraints::FRuleCreator::AddUpdateLinearSystemRule_UpdateLinearSystem::__anond60530760202

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 176 · function

```
Chaos::FClothConstraints::FRuleCreator::AddUpdateLinearSystemRule_UpdateLinearSystem::__anond60530760202(const Softs::FSolverParticlesRange& Particles, const FSolverReal Dt, Softs::FEvolutionLinearSystem& LinearSystem)
```

Лямбда AST · строки 176–178

```
175 Захват лямбды — [Constraint]
177 Вызывает Constraint->UpdateLinearSystem(Particles, Dt, LinearSystem)
```

<a id="sym-111584"></a>

## Chaos::FClothConstraints::FRuleCreator::AddXPBDParallelInitRule

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 182 · function

```
void Chaos::FClothConstraints::FRuleCreator::AddXPBDParallelInitRule(ConstraintType * const Constraint)
```

AST · строки 182–208

```
184 Если (bInitParticles)
186   Вызывает AddPostInitialGuessParallelInitRule( [Constraint, Evolution = Constraints->Evolution](const Softs::FSolverParticlesRange& Particles, const Softs::FSolverReal Dt, const Softs::ESolverMode SolverMode) { Constraint->ApplyProperties(Dt, Evolution->GetIterations()); if ((SolverMode & Softs::ESolverMode::PBD) != Softs::ESolverMode::None)\ { Constraint->Init(Particles); } })
196 Иначе
198   Вызывает AddPostInitialGuessParallelInitRule( [Constraint, Evolution = Constraints->Evolution](const Softs::FSolverParticlesRange& Particles, const Softs::FSolverReal Dt, const Softs::ESolverMode SolverMode) { Constraint->ApplyProperties(Dt, Evolution->GetIterations()); if ((SolverMode & Softs::ESolverMode::PBD) != Softs::ESolverMode::None)\ { Constraint->Init(); } })
```

<a id="sym-111585"></a>

## Chaos::FClothConstraints::FRuleCreator::AddXPBDParallelInitRule::__anond60530760302

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 188 · function

```
Chaos::FClothConstraints::FRuleCreator::AddXPBDParallelInitRule::__anond60530760302(const Softs::FSolverParticlesRange& Particles, const Softs::FSolverReal Dt, const Softs::ESolverMode SolverMode)
```

Лямбда AST · строки 188–194

```
187 Захват лямбды — [Constraint, Evolution = Constraints->Evolution]
189 Вызывает Constraint->ApplyProperties(Dt, Evolution->GetIterations())
190 Если ((SolverMode & Softs::ESolverMode::PBD) != Softs::ESolverMode::None)
192   Вызывает Constraint->Init(Particles)
```

<a id="sym-111586"></a>

## Chaos::FClothConstraints::FRuleCreator::AddXPBDParallelInitRule::__anond60530760402

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 200 · function

```
Chaos::FClothConstraints::FRuleCreator::AddXPBDParallelInitRule::__anond60530760402(const Softs::FSolverParticlesRange& Particles, const Softs::FSolverReal Dt, const Softs::ESolverMode SolverMode)
```

Лямбда AST · строки 200–206

```
199 Захват лямбды — [Constraint, Evolution = Constraints->Evolution]
201 Вызывает Constraint->ApplyProperties(Dt, Evolution->GetIterations())
202 Если ((SolverMode & Softs::ESolverMode::PBD) != Softs::ESolverMode::None)
204   Вызывает Constraint->Init()
```

<a id="sym-111587"></a>

## Chaos::FClothConstraints::FRuleCreator::AddPBDParallelInitRule

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 211 · function

```
void Chaos::FClothConstraints::FRuleCreator::AddPBDParallelInitRule(ConstraintType * const Constraint)
```

AST · строки 211–221

```
213 Вызывает AddPostInitialGuessParallelInitRule( [Constraint, Evolution = Constraints->Evolution](const Softs::FSolverParticlesRange& Particles, const Softs::FSolverReal Dt, const Softs::ESolverMode SolverMode) { if ((SolverMode & Softs::ESolverMode::PBD) != Softs::ESolverMode::None) { Constraint->ApplyProperties(Dt, Evolution->GetIterations()); } })
```

<a id="sym-111588"></a>

## Chaos::FClothConstraints::FRuleCreator::AddPBDParallelInitRule::__anond60530760502

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 215 · function

```
Chaos::FClothConstraints::FRuleCreator::AddPBDParallelInitRule::__anond60530760502(const Softs::FSolverParticlesRange& Particles, const Softs::FSolverReal Dt, const Softs::ESolverMode SolverMode)
```

Лямбда AST · строки 215–220

```
214 Захват лямбды — [Constraint, Evolution = Constraints->Evolution]
216 Если ((SolverMode & Softs::ESolverMode::PBD) != Softs::ESolverMode::None)
218   Вызывает Constraint->ApplyProperties(Dt, Evolution->GetIterations())
```

<a id="sym-111589"></a>

## Chaos::FClothConstraints::FRuleCreator::AddPerIterationPBDConstraintRule_Apply

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 224 · function

```
void Chaos::FClothConstraints::FRuleCreator::AddPerIterationPBDConstraintRule_Apply(ConstraintType * const Constraint)
```

AST · строки 224–242

```
226 Если (bPostCollisions)
228   Вызывает AddPerIterationPostCollisionsPBDConstraintRule( [Constraint](Softs::FSolverParticlesRange& Particles, const Softs::FSolverReal Dt) { Constraint->Apply(Particles, Dt); })
234 Иначе
236   Вызывает AddPerIterationPBDConstraintRule( [Constraint](Softs::FSolverParticlesRange& Particles, const Softs::FSolverReal Dt) { Constraint->Apply(Particles, Dt); })
```

<a id="sym-111590"></a>

## Chaos::FClothConstraints::FRuleCreator::AddPerIterationPBDConstraintRule_Apply::__anond60530760602

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 230 · function

```
Chaos::FClothConstraints::FRuleCreator::AddPerIterationPBDConstraintRule_Apply::__anond60530760602(Softs::FSolverParticlesRange& Particles, const Softs::FSolverReal Dt)
```

Лямбда AST · строки 230–232

```
229 Захват лямбды — [Constraint]
231 Вызывает Constraint->Apply(Particles, Dt)
```

<a id="sym-111591"></a>

## Chaos::FClothConstraints::FRuleCreator::AddPerIterationPBDConstraintRule_Apply::__anond60530760702

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 238 · function

```
Chaos::FClothConstraints::FRuleCreator::AddPerIterationPBDConstraintRule_Apply::__anond60530760702(Softs::FSolverParticlesRange& Particles, const Softs::FSolverReal Dt)
```

Лямбда AST · строки 238–240

```
237 Захват лямбды — [Constraint]
239 Вызывает Constraint->Apply(Particles, Dt)
```

<a id="sym-111592"></a>

## Chaos::FClothConstraints::FRuleCreator::AddPerIterationCollisionPBDConstraintRule_Apply

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 245 · function

```
void Chaos::FClothConstraints::FRuleCreator::AddPerIterationCollisionPBDConstraintRule_Apply(ConstraintType * const Constraint)
```

AST · строки 245–253

```
247 Вызывает AddPerIterationCollisionPBDConstraintRule( [Constraint](Softs::FSolverParticlesRange& Particles, const Softs::FSolverReal Dt, const TArray<Softs::FSolverCollisionParticlesRange>& CollisionParticles) { Constraint->Apply(Particles, Dt, CollisionParticles); } )
```

<a id="sym-111593"></a>

## Chaos::FClothConstraints::FRuleCreator::AddPerIterationCollisionPBDConstraintRule_Apply::__anond60530760802

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 249 · function

```
Chaos::FClothConstraints::FRuleCreator::AddPerIterationCollisionPBDConstraintRule_Apply::__anond60530760802(Softs::FSolverParticlesRange& Particles, const Softs::FSolverReal Dt, const TArray<Softs::FSolverCollisionParticlesRange>& CollisionParticles)
```

Лямбда AST · строки 249–251

```
248 Захват лямбды — [Constraint]
250 Вызывает Constraint->Apply(Particles, Dt, CollisionParticles)
```

<a id="sym-111594"></a>

## Chaos::FClothConstraints::FRuleCreator::AddUpdateLinearSystemCollisionsRule_UpdateLinearSystem

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 256 · function

```
void Chaos::FClothConstraints::FRuleCreator::AddUpdateLinearSystemCollisionsRule_UpdateLinearSystem(ConstraintType * const Constraint)
```

AST · строки 256–264

```
258 Вызывает AddUpdateLinearSystemCollisionsRule( [Constraint](const Softs::FSolverParticlesRange& Particles, const Softs::FSolverReal Dt, const TArray<Softs::FSolverCollisionParticlesRange>& CollisionParticles, Softs::FEvolutionLinearSystem& LinearSystem) { Constraint->UpdateLinearSystem(Particles, Dt, CollisionParticles, LinearSystem); } )
```

<a id="sym-111595"></a>

## Chaos::FClothConstraints::FRuleCreator::AddUpdateLinearSystemCollisionsRule_UpdateLinearSystem::__anond60530760902

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 260 · function

```
Chaos::FClothConstraints::FRuleCreator::AddUpdateLinearSystemCollisionsRule_UpdateLinearSystem::__anond60530760902(const Softs::FSolverParticlesRange& Particles, const Softs::FSolverReal Dt, const TArray<Softs::FSolverCollisionParticlesRange>& CollisionParticles, Softs::FEvolutionLinearSystem& LinearSystem)
```

Лямбда AST · строки 260–262

```
259 Захват лямбды — [Constraint]
261 Вызывает Constraint->UpdateLinearSystem(Particles, Dt, CollisionParticles, LinearSystem)
```

<a id="sym-111596"></a>

## Chaos::FClothConstraints::FClothConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 292 · function

```
Chaos::FClothConstraints::FClothConstraints()
```

AST · строки 292–324

```
293 Инициализирует — : Evolution(nullptr), PBDEvolution(nullptr) , AnimationPositions(nullptr) , AnimationNormals(nullptr) , AnimationVelocities(nullptr) , ParticleOffset(0) , ParticleRangeId(0) , NumParticles(0) , NumConstraintInits(0) , NumConstraintRules(0) , NumPostCollisionConstraintRules(0) , NumPostprocessingConstraintRules(0) , PerSolverField(nullptr) , Normals(nullptr) , LastSubframeCollisionTransformsCCD(nullptr) , CollisionParticleCollided(nullptr) , CollisionContacts(nullptr) , CollisionNormals(nullptr) , CollisionPhis(nullptr) , NumPreSubstepInits(0) , NumExternalForceRules(0) , NumPreSubstepConstraintRules(0) , NumCollisionConstraintRules(0) , NumUpdateLinearSystemRules(0) , NumUpdateLinearSystemCollisionsRules(0) , ConstraintInitOffset(INDEX_NONE) , ConstraintRuleOffset(INDEX_NONE) , PostCollisionConstraintRuleOffset(INDEX_NONE) , PostprocessingConstraintRuleOffset(INDEX_NONE)
323 Пустое тело функции.
```

<a id="sym-111597"></a>

## Chaos::FClothConstraints::~FClothConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 327 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS Chaos::FClothConstraints::~FClothConstraints()
```

AST · строки 327–329

```
328 Пустое тело функции.
```

<a id="sym-111598"></a>

## Chaos::FClothConstraints::Initialize

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 332 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void Chaos::FClothConstraints::Initialize(Softs::FEvolution * InEvolution,FPerSolverFieldSystem * InPerSolverField,const TArray<Softs::FSolverVec3> & InInterpolatedAnimationPositions,const TArray<Softs::FSolverVec3> & InInterpolatedAnimationNormals,const TArray<Softs::FSolverVec3> & InAnimationVelocities,const TArray<Softs::FSolverVec3> & InNormals,const TArray<Softs::FSolverRigidTransform3> & InLastSubframeCollisionTransformsCCD,TArray<bool> & InCollisionParticleCollided,TArray<Softs::FSolverVec3> & InCollisionContacts,TArray<Softs::FSolverVec3> & InCollisionNormals,TArray<Softs::FSolverReal> & InCollisionPhis,int32 InParticleRangeId)
```

AST · строки 332–361

```
346 Записывает в PBDEvolution значение nullptr
347 Записывает в Evolution значение InEvolution
348 Записывает в PerSolverField значение InPerSolverField
349 Записывает в AnimationPositions значение &InInterpolatedAnimationPositions
350 Записывает в AnimationNormals значение &InInterpolatedAnimationNormals
351 Записывает в AnimationVelocities значение &InAnimationVelocities
352 Записывает в Normals значение &InNormals
353 Записывает в LastSubframeCollisionTransformsCCD значение &InLastSubframeCollisionTransformsCCD
354 Записывает в CollisionParticleCollided значение &InCollisionParticleCollided
355 Записывает в CollisionContacts значение &InCollisionContacts
356 Записывает в CollisionNormals значение &InCollisionNormals
357 Записывает в CollisionPhis значение &InCollisionPhis
358 Записывает в ParticleOffset значение 0
359 Записывает в ParticleRangeId значение InParticleRangeId
360 Записывает в NumParticles значение Evolution->GetSoftBodyParticleNum(ParticleRangeId)
```

<a id="sym-111599"></a>

## Chaos::FClothConstraints::Initialize

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 363 · function

```
void Chaos::FClothConstraints::Initialize(Softs::FPBDEvolution * InEvolution,const TArray<Softs::FSolverVec3> & InInterpolatedAnimationPositions,const TArray<Softs::FSolverVec3> &,const TArray<Softs::FSolverVec3> & InInterpolatedAnimationNormals,const TArray<Softs::FSolverVec3> & InAnimationVelocities,int32 InParticleOffset,int32 InNumParticles)
```

AST · строки 363–380

```
372 Записывает в Evolution значение nullptr
373 Записывает в PBDEvolution значение InEvolution
374 Записывает в AnimationPositions значение &InInterpolatedAnimationPositions
375 Записывает в AnimationNormals значение &InInterpolatedAnimationNormals
376 Записывает в AnimationVelocities значение &InAnimationVelocities
377 Записывает в ParticleOffset значение InParticleOffset
378 Записывает в ParticleRangeId значение InParticleOffset
379 Записывает в NumParticles значение InNumParticles
```

<a id="sym-111600"></a>

## Chaos::FClothConstraints::Enable

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 382 · function

```
void Chaos::FClothConstraints::Enable(bool bEnable)
```

AST · строки 382–404

```
384 Если (ConstraintInitOffset != INDEX_NONE)
386   Вызывает check(PBDEvolution)
387   Вызывает PBDEvolution->ActivateConstraintInitRange(ConstraintInitOffset, bEnable)
389 Если (ConstraintRuleOffset != INDEX_NONE)
391   Вызывает check(PBDEvolution)
392   Вызывает PBDEvolution->ActivateConstraintRuleRange(ConstraintRuleOffset, bEnable)
394 Если (PostCollisionConstraintRuleOffset != INDEX_NONE)
396   Вызывает check(PBDEvolution)
397   Вызывает PBDEvolution->ActivatePostCollisionConstraintRuleRange(PostCollisionConstraintRuleOffset, bEnable)
399 Если (PostprocessingConstraintRuleOffset != INDEX_NONE)
401   Вызывает check(PBDEvolution)
402   Вызывает PBDEvolution->ActivateConstraintPostprocessingsRange(PostprocessingConstraintRuleOffset, bEnable)
```

<a id="sym-111601"></a>

## Chaos::FClothConstraints::OnCollisionRangeRemoved

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 406 · function

```
void Chaos::FClothConstraints::OnCollisionRangeRemoved(int32 CollisionRangeId)
```

AST · строки 406–416

```
408 Если (CollisionConstraint)
410   Вызывает CollisionConstraint->OnCollisionRangeRemoved(CollisionRangeId)
412 Если (SkinnedTriangleCollisionsConstraint)
414   Вызывает SkinnedTriangleCollisionsConstraint->OnCollisionRangeRemoved(CollisionRangeId)
```

<a id="sym-111602"></a>

## Chaos::FClothConstraints::AddRules

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 418 · function

```
void Chaos::FClothConstraints::AddRules(const Softs::FCollectionPropertyConstFacade & ConfigProperties,const FTriangleMesh & TriangleMesh,const FClothingPatternData * PatternData,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const TMap<FString,const TSet<int32> * > & VertexSets,const TMap<FString,const TSet<int32> * > & FaceSets,const TMap<FString,TConstArrayView<int32>> & FaceIntMaps,const TArray<TConstArrayView<TTuple<int32,int32,FRealSingle>>> & Tethers,Softs::FSolverReal MeshScale,bool bEnabled,const TArray<const FClothComplexColliders * > & ComplexColliders,const TSharedPtr<const FManagedArrayCollection> & ManagedArrayCollection,const TMap<FName,FClothingAccessoryMeshData> * AccessoryMeshes)
```

AST · строки 418–503

```
433 Вызывает CreateSelfCollisionConstraints(ConfigProperties, WeightMaps, VertexSets, FaceSets, FaceIntMaps, TriangleMesh)
436 Вызывает CreateStretchConstraints(ConfigProperties, WeightMaps, TriangleMesh, PatternData, ManagedArrayCollection, MeshScale)
439 Вызывает CreateBendingConstraints(ConfigProperties, WeightMaps, TriangleMesh, PatternData)
442 Вызывает CreateExtremeDeformationConstraints(ConfigProperties, WeightMaps, VertexSets, TriangleMesh, PatternData)
445 Вызывает CreateAreaConstraints(ConfigProperties, WeightMaps, TriangleMesh, PatternData)
448 Вызывает CreateLongRangeConstraints(ConfigProperties, WeightMaps, Tethers, MeshScale)
451 Вызывает CreateMaxDistanceConstraints(ConfigProperties, WeightMaps, MeshScale)
454 Вызывает CreateBackstopConstraints(ConfigProperties, WeightMaps, MeshScale, AccessoryMeshes)
457 Вызывает CreateAnimDriveConstraints(ConfigProperties, WeightMaps)
459 Если (Evolution)
462   Вызывает CreateExternalForces(ConfigProperties, WeightMaps)
464   Если (!ClothConstraints::Private::bEnableBuoyancy)
467     Вызывает CreateVelocityAndPressureField(ConfigProperties, WeightMaps, TriangleMesh)
469   Иначе
472     Вызывает CreateVelocityPressureAndBuoyancyField(ConfigProperties, WeightMaps, TriangleMesh)
476   Если (PerSolverField)
478     Операция — ++NumExternalForceRules
482   Вызывает CreateCollisionConstraint(ConfigProperties, MeshScale, WeightMaps, ComplexColliders)
485   Вызывает CreateClothClothConstraints(ConfigProperties, ManagedArrayCollection)
489 Если (Evolution)
491   Вызывает CreateForceBasedRules()
493 Иначе
495   Вызывает CreatePBDRules()
498 Если (PBDEvolution)
501   Вызывает Enable(bEnabled)
```

<a id="sym-111603"></a>

## Chaos::FClothConstraints::CreateSelfCollisionConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 505 · function

```
void Chaos::FClothConstraints::CreateSelfCollisionConstraints(const Softs::FCollectionPropertyConstFacade & ConfigProperties,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const TMap<FString,const TSet<int32> * > & VertexSets,const TMap<FString,const TSet<int32> * > & FaceSets,const TMap<FString,TConstArrayView<int32>> & FaceIntMaps,const FTriangleMesh & TriangleMesh)
```

AST · строки 505–557

```
511 Если (Softs::FPBDCollisionSpringConstraints::IsEnabled(ConfigProperties))
513   Записывает в SelfCollisionInit значение MakeShared<Softs::FPBDTriangleMeshCollisions>( ParticleOffset, NumParticles, FaceSets, TriangleMesh, ConfigProperties)
519   Операция — ++NumConstraintInits
521   Записывает в SelfCollisionConstraints значение MakeShared<Softs::FPBDCollisionSpringConstraints>( ParticleOffset, NumParticles, TriangleMesh, AnimationPositions, WeightMaps, FaceIntMaps, ConfigProperties)
529   Операция — ++NumPostCollisionConstraintRules
531   Записывает в SelfIntersectionConstraints значение MakeShared<Softs::FPBDTriangleMeshIntersections>( ParticleOffset, NumParticles, TriangleMesh)
535   Операция — ++NumPostprocessingConstraintRules
537   Если (Evolution)
539     Операция — ++NumPreSubstepConstraintRules
540     Операция — ++NumUpdateLinearSystemRules
542   Иначе
544     Операция — ++NumConstraintInits
547 Иначе
547   Если (Softs::FPBDSelfCollisionSphereConstraints::IsEnabled(ConfigProperties))
549     Записывает в SelfCollisionSphereConstraints значение MakeShared<Softs::FPBDSelfCollisionSphereConstraints>( ParticleOffset, NumParticles, VertexSets, ConfigProperties)
554     Операция — ++NumConstraintInits
555     Операция — ++NumPostCollisionConstraintRules
```

<a id="sym-111604"></a>

## Chaos::FClothConstraints::CreateStretchConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 559 · function

```
void Chaos::FClothConstraints::CreateStretchConstraints(const Softs::FCollectionPropertyConstFacade & ConfigProperties,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FTriangleMesh & TriangleMesh,const FClothingPatternData * PatternData,const TSharedPtr<const FManagedArrayCollection> & ManagedArrayCollection,Softs::FSolverReal MeshScale)
```

AST · строки 559–703

```
567 Если (PatternData && PatternData->PatternPositions.Num() && Softs::FXPBDStretchBiasElementConstraints::IsEnabled(ConfigProperties))
569   Если (Evolution)
571     Записывает в XStretchBiasConstraints значение MakeShared<Softs::FXPBDStretchBiasElementConstraints>( Evolution->GetSoftBodyParticles(ParticleRangeId), TriangleMesh, PatternData->WeldedFaceVertexPatternPositions, WeightMaps, ConfigProperties, /*bTrimKinematicConstraints =*/ true)
579   Иначе
581     Записывает в XStretchBiasConstraints значение MakeShared<Softs::FXPBDStretchBiasElementConstraints>( PBDEvolution->Particles(), ParticleOffset, NumParticles, TriangleMesh, PatternData->WeldedFaceVertexPatternPositions, WeightMaps, ConfigProperties, /*bTrimKinematicConstraints =*/ true)
592   Операция — ++NumConstraintInits
593   Операция — ++NumConstraintRules
595 Иначе
595   Если (Softs::FXPBDEdgeSpringConstraints::IsEnabled(ConfigProperties))
597     Если (Evolution)
599       Записывает в XEdgeConstraints значение MakeShared<Softs::FXPBDEdgeSpringConstraints>( Evolution->GetSoftBodyParticles(ParticleRangeId), TriangleMesh.GetSurfaceElements(), WeightMaps, ConfigProperties)
604       Операция — ++NumUpdateLinearSystemRules
606     Иначе
608       Записывает в XEdgeConstraints значение MakeShared<Softs::FXPBDEdgeSpringConstraints>( PBDEvolution->Particles(), ParticleOffset, NumParticles, TriangleMesh.GetSurfaceElements(), WeightMaps, ConfigProperties)
617     Операция — ++NumConstraintInits
618     Операция — ++NumConstraintRules
620   Иначе
620     Если (Softs::FPBDEdgeSpringConstraints::IsEnabled(ConfigProperties))
622       Если (Evolution)
624         Если (PatternData && PatternData->PatternPositions.Num())
626           Записывает в EdgeConstraints значение MakeShared<Softs::FPBDEdgeSpringConstraints>( Evolution->GetSoftBodyParticles(ParticleRangeId), TriangleMesh, PatternData->WeldedFaceVertexPatternPositions, WeightMaps, ConfigProperties, /*bTrimKinematicConstraints =*/ true)
635         Иначе
637           Записывает в EdgeConstraints значение MakeShared<Softs::FPBDEdgeSpringConstraints>( Evolution->GetSoftBodyParticles(ParticleRangeId), TriangleMesh.GetSurfaceElements(), WeightMaps, ConfigProperties, /*bTrimKinematicConstraints =*/ true)
645       Иначе
647         Записывает в EdgeConstraints значение MakeShared<Softs::FPBDEdgeSpringConstraints>( PBDEvolution->Particles(), ParticleOffset, NumParticles, TriangleMesh.GetSurfaceElements(), WeightMaps, ConfigProperties, /*bTrimKinematicConstraints =*/ true)
657       Операция — ++NumConstraintInits
658       Операция — ++NumConstraintRules
660 Если (PatternData && PatternData->PatternPositions.Num() && Softs::FXPBDAnisotropicSpringConstraints::IsEnabled(ConfigProperties))
662   Объявляет — TArray<FVector3f> PreResizedPositions;
663   Если (ManagedArrayCollection)
665     Если (const TManagedArray<FVector3f>* PreResizedAttr = ManagedArrayCollection->FindAttributeTyped<FVector3f>( TEXT("PreResizedSimPosition3D"), TEXT("SimVertices3D")))
670       Записывает в PreResizedPositions значение PreResizedAttr->GetConstArray()
673   Если (Evolution)
675     Записывает в XAnisoSpringConstraints значение MakeShared<Softs::FXPBDAnisotropicSpringConstraints>( Evolution->GetSoftBodyParticles(ParticleRangeId), TriangleMesh, PatternData->WeldedFaceVertexPatternPositions, WeightMaps, ConfigProperties, PreResizedPositions, MeshScale)
683     Операция — ++NumUpdateLinearSystemRules
685   Иначе
687     Записывает в XAnisoSpringConstraints значение MakeShared<Softs::FXPBDAnisotropicSpringConstraints>( PBDEvolution->Particles(), ParticleOffset, NumParticles, TriangleMesh, PatternData->WeldedFaceVertexPatternPositions, WeightMaps, ConfigProperties, PreResizedPositions, MeshScale)
699   Операция — ++NumConstraintInits
700   Операция — ++NumConstraintRules
701   Операция — ++NumConstraintRules
```

<a id="sym-111605"></a>

## Chaos::FClothConstraints::CreateBendingConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 705 · function

```
void Chaos::FClothConstraints::CreateBendingConstraints(const Softs::FCollectionPropertyConstFacade & ConfigProperties,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FTriangleMesh & TriangleMesh,const FClothingPatternData * PatternData)
```

AST · строки 705–842

```
711 Если (PatternData && PatternData->PatternPositions.Num() && Softs::FXPBDAnisotropicBendingConstraints::IsEnabled(ConfigProperties))
713   Если (Evolution)
715     Записывает в XAnisoBendingElementConstraints значение MakeShared<Softs::FXPBDAnisotropicBendingConstraints>( Evolution->GetSoftBodyParticles(ParticleRangeId), TriangleMesh, PatternData->WeldedFaceVertexPatternPositions, WeightMaps, ConfigProperties)
722   Иначе
724     Записывает в XAnisoBendingElementConstraints значение MakeShared<Softs::FXPBDAnisotropicBendingConstraints>( PBDEvolution->Particles(), ParticleOffset, NumParticles, TriangleMesh, PatternData->WeldedFaceVertexPatternPositions, WeightMaps, ConfigProperties)
733   Операция — ++NumConstraintInits
734   Операция — ++NumConstraintRules
736 Иначе
736   Если (Softs::FXPBDBendingConstraints::IsEnabled(ConfigProperties))
738     Объявляет — TArray<Chaos::TVec4<int32>> BendingElements = TriangleMesh.GetUniqueAdjacentElements();
740     Если (Evolution)
742       Записывает в XBendingElementConstraints значение MakeShared<Softs::FXPBDBendingConstraints>( Evolution->GetSoftBodyParticles(ParticleRangeId), MoveTemp(BendingElements), WeightMaps, ConfigProperties)
748     Иначе
750       Записывает в XBendingElementConstraints значение MakeShared<Softs::FXPBDBendingConstraints>( PBDEvolution->Particles(), ParticleOffset, NumParticles, MoveTemp(BendingElements), WeightMaps, ConfigProperties)
758     Операция — ++NumConstraintInits
759     Операция — ++NumConstraintRules
761   Иначе
761     Если (Softs::FPBDBendingConstraints::IsEnabled(ConfigProperties))
763       Объявляет — TArray<Chaos::TVec4<int32>> BendingElements = TriangleMesh.GetUniqueAdjacentElements();
765       Если (Evolution)
767         Записывает в BendingElementConstraints значение MakeShared<Softs::FPBDBendingConstraints>( Evolution->GetSoftBodyParticles(ParticleRangeId), MoveTemp(BendingElements), WeightMaps, ConfigProperties, /*bTrimKinematicConstraints =*/ true)
774       Иначе
776         Записывает в BendingElementConstraints значение MakeShared<Softs::FPBDBendingConstraints>( PBDEvolution->Particles(), ParticleOffset, NumParticles, MoveTemp(BendingElements), WeightMaps, ConfigProperties, /*bTrimKinematicConstraints =*/ true)
785       Операция — ++NumConstraintInits
786       Операция — ++NumConstraintRules
788     Иначе
788       Если (Softs::FXPBDBendingSpringConstraints::IsEnabled(ConfigProperties))
790         Объявляет — const TArray<Chaos::TVec2<int32>> CrossEdges = TriangleMesh.GetUniqueAdjacentPoints();
792         Если (Evolution)
794           Записывает в XBendingConstraints значение MakeShared<Softs::FXPBDBendingSpringConstraints>( Evolution->GetSoftBodyParticles(ParticleRangeId), CrossEdges, WeightMaps, ConfigProperties)
799           Операция — ++NumUpdateLinearSystemRules
801         Иначе
803           Записывает в XBendingConstraints значение MakeShared<Softs::FXPBDBendingSpringConstraints>( PBDEvolution->Particles(), ParticleOffset, NumParticles, CrossEdges, WeightMaps, ConfigProperties)
811         Операция — ++NumConstraintInits
812         Операция — ++NumConstraintRules
814       Иначе
814         Если (Softs::FPBDBendingSpringConstraints::IsEnabled(ConfigProperties))
816           Объявляет — const TArray<Chaos::TVec2<int32>> CrossEdges = TriangleMesh.GetUniqueAdjacentPoints();
818           Если (Evolution)
820             Записывает в BendingConstraints значение MakeShared<Softs::FPBDBendingSpringConstraints>( Evolution->GetSoftBodyParticles(ParticleRangeId), CrossEdges, WeightMaps, ConfigProperties, /*bTrimKinematicConstraints =*/ true)
827           Иначе
829             Записывает в BendingConstraints значение MakeShared<Softs::FPBDBendingSpringConstraints>( PBDEvolution->Particles(), ParticleOffset, NumParticles, CrossEdges, WeightMaps, ConfigProperties, /*bTrimKinematicConstraints =*/ true)
839           Операция — ++NumConstraintInits
840           Операция — ++NumConstraintRules
```

<a id="sym-111606"></a>

## Chaos::FClothConstraints::CreateExtremeDeformationConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 844 · function

```
void Chaos::FClothConstraints::CreateExtremeDeformationConstraints(const Softs::FCollectionPropertyConstFacade & ConfigProperties,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const TMap<FString,const TSet<int32> * > & VertexSets,const FTriangleMesh & TriangleMesh,const FClothingPatternData * PatternData)
```

AST · строки 844–879

```
851 Если (Softs::FPBDExtremeDeformationConstraints::IsEnabled(ConfigProperties))
853   Объявляет — const TArray<Chaos::TVec2<int32>> CrossEdges = TriangleMesh.GetUniqueAdjacentPoints();
855   Если (Evolution)
857     Записывает в ExtremeDeformationConstraints значение MakeShared<Softs::FPBDExtremeDeformationConstraints>( Evolution->GetSoftBodyParticles(ParticleRangeId), CrossEdges, WeightMaps, VertexSets, ConfigProperties, /*bTrimKinematicConstraints =*/ true)
865   Иначе
867     Записывает в ExtremeDeformationConstraints значение MakeShared<Softs::FPBDExtremeDeformationConstraints>( PBDEvolution->Particles(), ParticleOffset, NumParticles, CrossEdges, WeightMaps, VertexSets, ConfigProperties, /*bTrimKinematicConstraints =*/ true)
```

<a id="sym-111607"></a>

## Chaos::FClothConstraints::CreateAreaConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 881 · function

```
void Chaos::FClothConstraints::CreateAreaConstraints(const Softs::FCollectionPropertyConstFacade & ConfigProperties,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FTriangleMesh & TriangleMesh,const FClothingPatternData * PatternData)
```

AST · строки 881–953

```
887 Если (Softs::FXPBDAreaSpringConstraints::IsEnabled(ConfigProperties))
889   Если (Evolution)
891     Записывает в XAreaConstraints значение MakeShared<Softs::FXPBDAreaSpringConstraints>( Evolution->GetSoftBodyParticles(ParticleRangeId), TriangleMesh.GetSurfaceElements(), WeightMaps, ConfigProperties, /*bTrimKinematicConstraints =*/ true)
898   Иначе
900     Записывает в XAreaConstraints значение MakeShared<Softs::FXPBDAreaSpringConstraints>( PBDEvolution->Particles(), ParticleOffset, NumParticles, TriangleMesh.GetSurfaceElements(), WeightMaps, ConfigProperties, /*bTrimKinematicConstraints =*/ true)
910   Операция — ++NumConstraintInits
911   Операция — ++NumConstraintRules
913 Иначе
913   Если (Softs::FPBDAreaSpringConstraints::IsEnabled(ConfigProperties))
915     Если (Evolution)
917       Если (PatternData && PatternData->PatternPositions.Num())
919         Записывает в AreaConstraints значение MakeShared<Softs::FPBDAreaSpringConstraints>( Evolution->GetSoftBodyParticles(ParticleRangeId), TriangleMesh, PatternData->WeldedFaceVertexPatternPositions, WeightMaps, ConfigProperties, /*bTrimKinematicConstraints =*/ true)
928       Иначе
930         Записывает в AreaConstraints значение MakeShared<Softs::FPBDAreaSpringConstraints>( Evolution->GetSoftBodyParticles(ParticleRangeId), TriangleMesh.GetSurfaceElements(), WeightMaps, ConfigProperties, /*bTrimKinematicConstraints =*/ true)
938     Иначе
940       Записывает в AreaConstraints значение MakeShared<Softs::FPBDAreaSpringConstraints>( PBDEvolution->Particles(), ParticleOffset, NumParticles, TriangleMesh.GetSurfaceElements(), WeightMaps, ConfigProperties, /*bTrimKinematicConstraints =*/ true)
950     Операция — ++NumConstraintInits
951     Операция — ++NumConstraintRules
```

<a id="sym-111608"></a>

## Chaos::FClothConstraints::CreateLongRangeConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 955 · function

```
void Chaos::FClothConstraints::CreateLongRangeConstraints(const Softs::FCollectionPropertyConstFacade & ConfigProperties,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const TArray<TConstArrayView<TTuple<int32,int32,FRealSingle>>> & Tethers,Softs::FSolverReal MeshScale)
```

AST · строки 955–987

```
961 Если (Softs::FPBDLongRangeConstraints::IsEnabled(ConfigProperties))
963   Если (Evolution)
966     Записывает в LongRangeConstraints значение MakeShared<Softs::FPBDLongRangeConstraints>( Evolution->GetSoftBodyParticles(ParticleRangeId), Tethers, WeightMaps, ConfigProperties, MeshScale)
972     Операция — ++NumPreSubstepConstraintRules
974   Иначе
976     Записывает в LongRangeConstraints значение MakeShared<Softs::FPBDLongRangeConstraints>( PBDEvolution->Particles(), ParticleOffset, NumParticles, Tethers, WeightMaps, ConfigProperties, MeshScale)
984     Операция — ++NumConstraintInits
```

<a id="sym-111609"></a>

## Chaos::FClothConstraints::CreateMaxDistanceConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 989 · function

```
void Chaos::FClothConstraints::CreateMaxDistanceConstraints(const Softs::FCollectionPropertyConstFacade & ConfigProperties,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,Softs::FSolverReal MeshScale)
```

AST · строки 989–1017

```
994 Если (ConfigProperties.GetValue(FClothingSimulationConfig::UseLegacyConfigName, false))
996   Объявляет — FString MaxDistanceString = TEXT("MaxDistance");
997   Записывает в MaxDistanceString значение Softs::FPBDSphericalConstraint::GetMaxDistanceString(ConfigProperties, MaxDistanceString)
998   Объявляет — const TConstArrayView<FRealSingle> MaxDistances = WeightMaps.FindRef(MaxDistanceString);
999   Если (MaxDistances.Num() != NumParticles)
1001     Завершает вызов без значения
1005 Если (Softs::FPBDSphericalConstraint::IsEnabled(ConfigProperties))
1007   Записывает в MaximumDistanceConstraints значение MakeShared<Softs::FPBDSphericalConstraint>( ParticleOffset, NumParticles, *AnimationPositions, WeightMaps, ConfigProperties, MeshScale)
1015   Операция — ++NumConstraintRules
```

<a id="sym-111610"></a>

## Chaos::FClothConstraints::CreateBackstopConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1019 · function

```
void Chaos::FClothConstraints::CreateBackstopConstraints(const Softs::FCollectionPropertyConstFacade & ConfigProperties,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,Softs::FSolverReal MeshScale,const TMap<FName,FClothingAccessoryMeshData> * AccessoryMeshes)
```

AST · строки 1019–1074

```
1025 Если (ConfigProperties.GetValue(FClothingSimulationConfig::UseLegacyConfigName, false))
1027   Объявляет — FString BackstopRadiusString = TEXT("BackstopRadius");
1028   Объявляет — FString BackstopDistanceString = TEXT("BackstopDistance");
1029   Записывает в BackstopRadiusString значение Softs::FPBDSphericalBackstopConstraint::GetBackstopRadiusString(ConfigProperties, BackstopRadiusString)
1030   Записывает в BackstopDistanceString значение Softs::FPBDSphericalBackstopConstraint::GetBackstopDistanceString(ConfigProperties, BackstopDistanceString)
1031   Объявляет — const TConstArrayView<FRealSingle> BackstopRadiuses = WeightMaps.FindRef(BackstopRadiusString);
1032   Объявляет — const TConstArrayView<FRealSingle> BackstopDistances = WeightMaps.FindRef(BackstopDistanceString);
1034   Если (BackstopRadiuses.Num() != NumParticles || BackstopDistances.Num() != NumParticles)
1036     Завершает вызов без значения
1040 Если (Softs::FPBDSphericalBackstopConstraint::IsEnabled(ConfigProperties))
1043   Объявляет — const TArray<Softs::FSolverVec3>* BackstopPositions = AnimationPositions;
1044   Объявляет — const TArray<Softs::FSolverVec3>* BackstopNormals = AnimationNormals;
1045   Объявляет — bool bUseGlobalIndexation = true;
1047   Если (AccessoryMeshes)
1049     Объявляет — const FName BackstopMeshName = FName(Softs::FPBDSphericalBackstopConstraint::GetBackstopMeshNameString(ConfigProperties, TEXT("")));
1050     Если (const FClothingAccessoryMeshData* const BackstopMeshData = AccessoryMeshes->Find(BackstopMeshName))
1052       Если (BackstopMeshData->GetInterpolatedAnimationPositions().Num() == NumParticles && BackstopMeshData->GetInterpolatedAnimationNormals().Num() == NumParticles)
1054         Записывает в BackstopPositions значение &BackstopMeshData->GetInterpolatedAnimationPositions()
1055         Записывает в BackstopNormals значение &BackstopMeshData->GetInterpolatedAnimationNormals()
1056         Записывает в bUseGlobalIndexation значение false
1062   Записывает в BackstopConstraints значение MakeShared<Softs::FPBDSphericalBackstopConstraint>( ParticleOffset, NumParticles, *BackstopPositions, *BackstopNormals, WeightMaps, ConfigProperties, MeshScale, bUseGlobalIndexation)
1072   Операция — ++NumConstraintRules
```

<a id="sym-111611"></a>

## Chaos::FClothConstraints::CreateAnimDriveConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1076 · function

```
void Chaos::FClothConstraints::CreateAnimDriveConstraints(const Softs::FCollectionPropertyConstFacade & ConfigProperties,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps)
```

AST · строки 1076–1095

```
1080 Если (Softs::FPBDAnimDriveConstraint::IsEnabled(ConfigProperties))
1082   Вызывает check(AnimationVelocities)
1084   Записывает в AnimDriveConstraints значение MakeShared<Softs::FPBDAnimDriveConstraint>( ParticleOffset, NumParticles, *AnimationPositions, *AnimationVelocities, WeightMaps, ConfigProperties)
1092   Операция — ++NumConstraintInits
1093   Операция — ++NumConstraintRules
```

<a id="sym-111612"></a>

## Chaos::FClothConstraints::CreateVelocityAndPressureField

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1097 · function

```
void Chaos::FClothConstraints::CreateVelocityAndPressureField(const Softs::FCollectionPropertyConstFacade & ConfigProperties,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FTriangleMesh & TriangleMesh)
```

AST · строки 1097–1115

```
1102 Если (Evolution)
1105   Объявляет — constexpr Softs::FSolverReal WorldScale = (Softs::FSolverReal)100.;
1106   Записывает в VelocityAndPressureField значение MakeShared<Softs::FVelocityAndPressureField>( Evolution->GetSoftBodyParticles(ParticleRangeId), &TriangleMesh, ConfigProperties, WeightMaps, WorldScale )
1113   Операция — ++NumExternalForceRules
```

<a id="sym-111613"></a>

## Chaos::FClothConstraints::CreateVelocityPressureAndBuoyancyField

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1117 · function

```
void Chaos::FClothConstraints::CreateVelocityPressureAndBuoyancyField(const Softs::FCollectionPropertyConstFacade & ConfigProperties,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FTriangleMesh & TriangleMesh)
```

AST · строки 1117–1136

```
1122 Если (Evolution)
1125   Объявляет — constexpr Softs::FSolverReal WorldScale = (Softs::FSolverReal)100.;
1126   Записывает в VelocityPressureAndBuoyancyField значение MakeShared<Buoyancy::FBuoyancyField>( Evolution->GetSoftBodyParticles(ParticleRangeId), &TriangleMesh, ConfigProperties, WeightMaps, WorldScale, ExternalForces )
1134   Операция — ++NumExternalForceRules
```

<a id="sym-111614"></a>

## Chaos::FClothConstraints::CreateExternalForces

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1138 · function

```
void Chaos::FClothConstraints::CreateExternalForces(const Softs::FCollectionPropertyConstFacade & ConfigProperties,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps)
```

AST · строки 1138–1156

```
1142 Если (Evolution)
1145   Вызывает check(Normals)
1146   Записывает в ExternalForces значение MakeShared<Softs::FExternalForces>( Evolution->GetSoftBodyParticles(ParticleRangeId), *Normals, WeightMaps, ConfigProperties )
1153   Операция — ++NumExternalForceRules
1154   Операция — ++NumUpdateLinearSystemRules
```

<a id="sym-111615"></a>

## Chaos::FClothConstraints::CreateCollisionConstraint

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1158 · function

```
void Chaos::FClothConstraints::CreateCollisionConstraint(const Softs::FCollectionPropertyConstFacade & ConfigProperties,Softs::FSolverReal MeshScale,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const TArray<const FClothComplexColliders * > & ComplexColliders)
```

AST · строки 1158–1215

```
1164 Если (Evolution)
1167   Вызывает check(LastSubframeCollisionTransformsCCD)
1169   Объявляет — TMap<Softs::FParticleRangeIndex, Softs::FPBDComplexColliderBoneData> ComplexBoneData;
1170   Перебор — for (const FClothComplexColliders* Colliders : ComplexColliders)
1172     Если (Colliders)
1174       Вызывает Colliders->ExtractComplexColliderBoneData(ComplexBoneData)
1178   Записывает в CollisionConstraint значение MakeShared<Softs::FPBDSoftBodyCollisionConstraint>( *LastSubframeCollisionTransformsCCD, ConfigProperties, MeshScale, CollisionParticleCollided, CollisionContacts, CollisionNormals, CollisionPhis, ComplexBoneData, WeightMaps )
1189   Операция — ++NumCollisionConstraintRules
1190   Операция — ++NumUpdateLinearSystemCollisionsRules
1192   Записывает в SkinnedTriangleCollisionsConstraint значение MakeShared<Softs::FPBDSkinnedTriangleMeshCollisionConstraints>( NumParticles, WeightMaps, ConfigProperties )
1198   Перебор — for (const FClothComplexColliders* Colliders : ComplexColliders)
1200     Если (Colliders)
1202       Объявляет — const int32 NumMeshes = Colliders->GetNumSkinnedTriangleMeshes();
1203       Цикл — for (int32 MeshIndex = 0; MeshIndex < NumMeshes; ++MeshIndex)
1205         Вызывает SkinnedTriangleCollisionsConstraint->AddSkinnedTriangleMesh( Softs::FParticleRangeIndex(Colliders->GetCollisionRangeId(), Colliders->GetSkinnedTriangleMeshIndex(MeshIndex)), FSkinnedTriangleMeshPtr(Colliders->GetSkinnedTriangleMesh(MeshIndex)), Colliders->GetSkinnedTriangleMeshVelocities(MeshIndex))
1212   Операция — ++NumConstraintInits
1213   Операция — ++NumPostCollisionConstraintRules
```

<a id="sym-111616"></a>

## Chaos::FClothConstraints::CreateClothClothConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1217 · function

```
void Chaos::FClothConstraints::CreateClothClothConstraints(const Softs::FCollectionPropertyConstFacade & ConfigProperties,const TSharedPtr<const FManagedArrayCollection> & ManagedArrayCollection)
```

AST · строки 1217–1309

```
1221 Если (ManagedArrayCollection)
1223   Объявляет — const Softs::FEmbeddedSpringFacade SpringFacade(*ManagedArrayCollection, FName(TEXT("SimVertices3D")));
1224   Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < SpringFacade.GetNumSpringConstraints(); ++ConstraintIndex)
1226     Объявляет — const Softs::FEmbeddedSpringConstraintFacade SpringConstraintFacade = SpringFacade.GetSpringConstraintConst(ConstraintIndex);
1227     Если (SpringConstraintFacade.IsValid())
1229       Объявляет — const FUintVector2 EndPoints = SpringConstraintFacade.GetConstraintEndPointNumIndices();
1230       Объявляет — const FString& ConstraintName = SpringConstraintFacade.GetConstraintName();
1231       Если (EndPoints == FUintVector2(1, 1))
1233         Если (ConstraintName == TEXT("VertexSpringConstraint"))
1235           Если (Softs::FXPBDVertexConstraints::IsEnabled(ConfigProperties))
1237             Если (ensure(!ClothVertexSpringConstraints))
1240               Записывает в ClothVertexSpringConstraints значение MakeShared<Softs::FXPBDVertexConstraints>( Evolution->GetSoftBodyParticles(ParticleRangeId), ConfigProperties, SpringConstraintFacade )
1245               Операция — ++NumConstraintInits
1246               Операция — ++NumConstraintRules
1251       Иначе
1251         Если (EndPoints == FUintVector2(1, 3))
1253           Если (ConstraintName == TEXT("VertexFaceSpringConstraint"))
1255             Если (Softs::FXPBDVertexFaceConstraints::IsEnabled(ConfigProperties))
1257               Если (ensure(!ClothVertexFaceSpringConstraints))
1260                 Записывает в ClothVertexFaceSpringConstraints значение MakeShared<Softs::FXPBDVertexFaceConstraints>( Evolution->GetSoftBodyParticles(ParticleRangeId), ConfigProperties, SpringConstraintFacade )
1265                 Операция — ++NumConstraintInits
1266                 Операция — ++NumConstraintRules
1270           Иначе
1270             Если (ConstraintName == TEXT("VertexFaceRepulsionConstraint"))
1272               Если (Softs::FPBDVertexFaceRepulsionConstraints::IsEnabled(ConfigProperties))
1274                 Если (ensure(!RepulsionConstraints))
1276                   Записывает в RepulsionConstraints значение MakeShared<Softs::FPBDVertexFaceRepulsionConstraints>( Evolution->GetSoftBodyParticles(ParticleRangeId), ConfigProperties, SpringConstraintFacade )
1281                   Операция — ++NumPostCollisionConstraintRules
1286         Иначе
1286           Если (EndPoints == FUintVector2(3, 3))
1288             Если (ConstraintName == TEXT("FaceSpringConstraint"))
1290               Если (Softs::FXPBDFaceConstraints::IsEnabled(ConfigProperties))
1292                 Если (ensure(!ClothFaceSpringConstraints))
1295                   Записывает в ClothFaceSpringConstraints значение MakeShared<Softs::FXPBDFaceConstraints>( Evolution->GetSoftBodyParticles(ParticleRangeId), ConfigProperties, SpringConstraintFacade )
1300                   Операция — ++NumConstraintInits
1301                   Операция — ++NumConstraintRules
```

<a id="sym-111617"></a>

## Chaos::FClothConstraints::CreateForceBasedRules

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1311 · function

```
void Chaos::FClothConstraints::CreateForceBasedRules()
```

AST · строки 1311–1620

```
1313 Объявляет — FRuleCreator RuleCreator(this);
1315 Если (ExternalForces)
1317   Вызывает RuleCreator.AddExternalForceRule_Apply(ExternalForces.Get())
1318   Вызывает RuleCreator.AddUpdateLinearSystemRule_UpdateLinearSystem(ExternalForces.Get())
1320 Если (VelocityAndPressureField)
1322   Вызывает RuleCreator.AddExternalForceRule_Apply(VelocityAndPressureField.Get())
1327 Если (VelocityPressureAndBuoyancyField)
1329   Вызывает RuleCreator.AddExternalForceRule_Apply(VelocityPressureAndBuoyancyField.Get())
1332 Если (PerSolverField)
1334   Вызывает RuleCreator.AddExternalForceRule( [this](Softs::FSolverParticlesRange& Particles, const Softs::FSolverReal Dt) { TRACE_CPUPROFILER_EVENT_SCOPE(PerSolverField); const TArray<FVector>& LinearVelocities = PerSolverField->GetOutputResults(EFieldCommandOutputType::LinearVelocity); const TArray<FVector>& LinearForces = PerSolverField->GetOutputResults(EFieldCommandOutputType::LinearForce); const FVector* const LinearVelocitiesView = LinearVelocities.IsEmpty() ? nullptr : Particles.GetConstArrayView(LinearVelocities).GetData(); const FVector* const LinearForcesView = LinearForces.IsEmpty() ? nullptr : Particles.GetConstArrayView(LinearForces).GetData(); if (!LinearVelocitiesView && !LinearForcesView) { return; } Softs::FSolverVec3* const Acceleration = Particles.GetAcceleration().GetData(); const Softs::FSolverReal* const InvM = Particles.GetInvM().GetData(); for (int32 Index = 0; Index < Particles.GetRangeSize(); ++Index) { if (InvM[Index] != (Softs::FSolverReal)0.) { if (LinearForcesView) { Acceleration[Index] += Softs::FSolverVec3(LinearForcesView[Index]) * InvM[Index]; } if (LinearVelocitiesView) { Acceleration[Index] += Softs::FSolverVec3(LinearVelocitiesView[Index]) / Dt; } } } })
1370 Если (XStretchBiasConstraints)
1372   Объявляет — constexpr bool bInitParticles = false;
1373   Вызывает RuleCreator.AddXPBDParallelInitRule<bInitParticles>(XStretchBiasConstraints.Get())
1374   Объявляет — constexpr bool bPostCollisions = false;
1375   Вызывает RuleCreator.AddPerIterationPBDConstraintRule_Apply<bPostCollisions>(XStretchBiasConstraints.Get())
1377 Если (XEdgeConstraints)
1379   Объявляет — constexpr bool bInitParticles = false;
1380   Вызывает RuleCreator.AddXPBDParallelInitRule<bInitParticles>(XEdgeConstraints.Get())
1381   Объявляет — constexpr bool bPostCollisions = false;
1382   Вызывает RuleCreator.AddPerIterationPBDConstraintRule_Apply<bPostCollisions>(XEdgeConstraints.Get())
1383   Вызывает RuleCreator.AddUpdateLinearSystemRule_UpdateLinearSystem(XEdgeConstraints.Get())
1385 Если (EdgeConstraints)
1387   Вызывает RuleCreator.AddPBDParallelInitRule(EdgeConstraints.Get())
1388   Объявляет — constexpr bool bPostCollisions = false;
1389   Вызывает RuleCreator.AddPerIterationPBDConstraintRule_Apply<bPostCollisions>(EdgeConstraints.Get())
1391 Если (XAnisoSpringConstraints)
1393   Объявляет — constexpr bool bInitParticles = false;
1394   Вызывает RuleCreator.AddXPBDParallelInitRule<bInitParticles>(XAnisoSpringConstraints.Get())
1395   Объявляет — constexpr bool bPostCollisions = false;
1396   Вызывает RuleCreator.AddPerIterationPBDConstraintRule_Apply<bPostCollisions>(&XAnisoSpringConstraints->GetEdgeConstraints())
1397   Вызывает RuleCreator.AddUpdateLinearSystemRule( [this](const Softs::FSolverParticlesRange& Particles, const FSolverReal Dt, Softs::FEvolutionLinearSystem& LinearSystem) { XAnisoSpringConstraints->GetEdgeConstraints().UpdateLinearSystem(Particles, Dt, LinearSystem); XAnisoSpringConstraints->GetAxialConstraints().UpdateLinearSystem(Particles, Dt, LinearSystem); })
1405 Если (XBendingConstraints)
1407   Объявляет — constexpr bool bInitParticles = false;
1408   Вызывает RuleCreator.AddXPBDParallelInitRule<bInitParticles>(XBendingConstraints.Get())
1409   Объявляет — constexpr bool bPostCollisions = false;
1410   Вызывает RuleCreator.AddPerIterationPBDConstraintRule_Apply<bPostCollisions>(XBendingConstraints.Get())
1411   Вызывает RuleCreator.AddUpdateLinearSystemRule_UpdateLinearSystem(XBendingConstraints.Get())
1413 Если (BendingConstraints)
1415   Вызывает RuleCreator.AddPBDParallelInitRule(BendingConstraints.Get())
1416   Объявляет — constexpr bool bPostCollisions = false;
1417   Вызывает RuleCreator.AddPerIterationPBDConstraintRule_Apply<bPostCollisions>(BendingConstraints.Get())
1419 Если (BendingElementConstraints)
1424   Объявляет — constexpr bool bInitParticles = true;
1425   Вызывает RuleCreator.AddXPBDParallelInitRule<bInitParticles>(BendingElementConstraints.Get())
1426   Объявляет — constexpr bool bPostCollisions = false;
1427   Вызывает RuleCreator.AddPerIterationPBDConstraintRule_Apply<bPostCollisions>(BendingElementConstraints.Get())
1429 Если (XBendingElementConstraints)
1431   Объявляет — constexpr bool bInitParticles = true;
1432   Вызывает RuleCreator.AddXPBDParallelInitRule<bInitParticles>(XBendingElementConstraints.Get())
1433   Объявляет — constexpr bool bPostCollisions = false;
1434   Вызывает RuleCreator.AddPerIterationPBDConstraintRule_Apply<bPostCollisions>(XBendingElementConstraints.Get())
1436 Если (XAnisoBendingElementConstraints)
1438   Объявляет — constexpr bool bInitParticles = true;
1439   Вызывает RuleCreator.AddXPBDParallelInitRule<bInitParticles>(XAnisoBendingElementConstraints.Get())
1440   Объявляет — constexpr bool bPostCollisions = false;
1441   Вызывает RuleCreator.AddPerIterationPBDConstraintRule_Apply<bPostCollisions>(XAnisoBendingElementConstraints.Get())
1443 Если (XAreaConstraints)
1445   Объявляет — constexpr bool bInitParticles = false;
1446   Вызывает RuleCreator.AddXPBDParallelInitRule<bInitParticles>(XAreaConstraints.Get())
1447   Объявляет — constexpr bool bPostCollisions = false;
1448   Вызывает RuleCreator.AddPerIterationPBDConstraintRule_Apply<bPostCollisions>(XAreaConstraints.Get())
1450 Если (AreaConstraints)
1452   Вызывает RuleCreator.AddPBDParallelInitRule(AreaConstraints.Get())
1453   Объявляет — constexpr bool bPostCollisions = false;
1454   Вызывает RuleCreator.AddPerIterationPBDConstraintRule_Apply<bPostCollisions>(AreaConstraints.Get())
1456 Если (XAnisoSpringConstraints)
1458   Объявляет — constexpr bool bPostCollisions = false;
1459   Вызывает RuleCreator.AddPerIterationPBDConstraintRule_Apply<bPostCollisions>(&XAnisoSpringConstraints->GetAxialConstraints())
1461 Если (MaximumDistanceConstraints)
1463   Объявляет — constexpr bool bPostCollisions = false;
1464   Вызывает RuleCreator.AddPerIterationPBDConstraintRule_Apply<bPostCollisions>(MaximumDistanceConstraints.Get())
1466 Если (BackstopConstraints && !ClothConstraints::Private::bSwapBackstopAnimDriveApply)
1468   Объявляет — constexpr bool bPostCollisions = false;
1469   Вызывает RuleCreator.AddPerIterationPBDConstraintRule_Apply<bPostCollisions>(BackstopConstraints.Get())
1471 Если (AnimDriveConstraints)
1473   Вызывает RuleCreator.AddPBDParallelInitRule(AnimDriveConstraints.Get())
1474   Объявляет — constexpr bool bPostCollisions = false;
1475   Вызывает RuleCreator.AddPerIterationPBDConstraintRule_Apply<bPostCollisions>(AnimDriveConstraints.Get())
1477 Если (BackstopConstraints && ClothConstraints::Private::bSwapBackstopAnimDriveApply)
1479   Объявляет — constexpr bool bPostCollisions = false;
1480   Вызывает RuleCreator.AddPerIterationPBDConstraintRule_Apply<bPostCollisions>(BackstopConstraints.Get())
1482 Если (ClothVertexSpringConstraints)
1484   Объявляет — constexpr bool bInitParticles = false;
1485   Вызывает RuleCreator.AddXPBDParallelInitRule<bInitParticles>(ClothVertexSpringConstraints.Get())
1486   Объявляет — constexpr bool bPostCollisions = false;
1487   Вызывает RuleCreator.AddPerIterationPBDConstraintRule_Apply<bPostCollisions>(ClothVertexSpringConstraints.Get())
1489 Если (ClothVertexFaceSpringConstraints)
1491   Объявляет — constexpr bool bInitParticles = false;
1492   Вызывает RuleCreator.AddXPBDParallelInitRule<bInitParticles>(ClothVertexFaceSpringConstraints.Get())
1493   Объявляет — constexpr bool bPostCollisions = false;
1494   Вызывает RuleCreator.AddPerIterationPBDConstraintRule_Apply<bPostCollisions>(ClothVertexFaceSpringConstraints.Get())
1496 Если (ClothFaceSpringConstraints)
1498   Объявляет — constexpr bool bInitParticles = false;
1499   Вызывает RuleCreator.AddXPBDParallelInitRule<bInitParticles>(ClothFaceSpringConstraints.Get())
1500   Объявляет — constexpr bool bPostCollisions = false;
1501   Вызывает RuleCreator.AddPerIterationPBDConstraintRule_Apply<bPostCollisions>(ClothFaceSpringConstraints.Get())
1504 Если (CollisionConstraint)
1506   Вызывает RuleCreator.AddPerIterationCollisionPBDConstraintRule( [this](Softs::FSolverParticlesRange& Particles, const Softs::FSolverReal Dt, const TArray<Softs::FSolverCollisionParticlesRange>& CollisionParticles) { const Softs::FEvolutionGroupContext& Context = Evolution->GetGroupContextForSoftBody(Particles.GetRangeId()); if (Context.NumPBDIterations == 1) { // When only doing one PBDIteration, there's no need for planar constraints. CollisionConstraint->Apply(Particles, Dt, CollisionParticles); } else { CollisionConstraint->ApplyWithPlanarConstraints(Particles, Dt, CollisionParticles, Context.CurrentPBDIteration == 0); } })
1521   Вызывает RuleCreator.AddUpdateLinearSystemCollisionsRule_UpdateLinearSystem(CollisionConstraint.Get())
1524 Если (SkinnedTriangleCollisionsConstraint)
1526   Вызывает RuleCreator.AddPostInitialGuessParallelInitRule( [this](const Softs::FSolverParticlesRange& Particles, const Softs::FSolverReal Dt, const Softs::ESolverMode SolverMode) { if (bSkipSelfCollisionInit && SkinnedTriangleCollisionsConstraint->GetUseSelfCollisionSubstepsForSkinnedTriangleMeshes()) { return; } SkinnedTriangleCollisionsConstraint->Init(Particles, Dt); })
1535   Объявляет — constexpr bool bPostCollisions = true;
1536   Вызывает RuleCreator.AddPerIterationPBDConstraintRule_Apply<bPostCollisions>(SkinnedTriangleCollisionsConstraint.Get())
1539 Если (SelfCollisionInit && SelfCollisionConstraints)
1541   Вызывает RuleCreator.AddPostInitialGuessParallelInitRule( [this](const Softs::FSolverParticlesRange& Particles, const Softs::FSolverReal Dt, const Softs::ESolverMode SolverMode) { if (bSkipSelfCollisionInit) { return; } SelfCollisionInit->Init(Particles, SelfCollisionConstraints->GetThicknessWeighted()); SelfCollisionConstraints->Init(Particles, Dt, SelfCollisionInit->GetCollidableSubMesh(), SelfCollisionInit->GetDynamicSpatialHash(), SelfCollisionInit->GetKinematicColliderSpatialHash(), SelfCollisionInit->GetVertexGIAColors(), SelfCollisionInit->GetTriangleGIAColors()); })
1552   Объявляет — constexpr bool bPostCollisions = true;
1553   Вызывает RuleCreator.AddPerIterationPBDConstraintRule_Apply<bPostCollisions>(SelfCollisionConstraints.Get())
1554   Вызывает RuleCreator.AddUpdateLinearSystemRule_UpdateLinearSystem(SelfCollisionConstraints.Get())
1557 Если (RepulsionConstraints)
1559   Объявляет — constexpr bool bPostCollisions = true;
1560   Вызывает RuleCreator.AddPerIterationPBDConstraintRule_Apply<bPostCollisions>(RepulsionConstraints.Get())
1563 Если (SelfCollisionSphereConstraints)
1565   Вызывает RuleCreator.AddPostInitialGuessParallelInitRule( [this](const Softs::FSolverParticlesRange& Particles, const Softs::FSolverReal Dt, const Softs::ESolverMode SolverMode) { if (bSkipSelfCollisionInit) { return; } SelfCollisionSphereConstraints->Init(Particles); })
1575   Объявляет — constexpr bool bPostCollisions = true;
1576   Вызывает RuleCreator.AddPerIterationPBDConstraintRule_Apply<bPostCollisions>(SelfCollisionSphereConstraints.Get())
1579 Если (SelfCollisionInit && SelfIntersectionConstraints)
1581   Вызывает RuleCreator.AddPreSubstepConstraintRule( [this](Softs::FSolverParticlesRange& Particles, const Softs::FSolverReal Dt, const Softs::ESolverMode SolverMode) { if (bSkipSelfCollisionInit) { return; } SelfIntersectionConstraints->Apply(Particles, SelfCollisionInit->GetContourMinimizationIntersections(), Dt); })
1591   Вызывает RuleCreator.AddPostSubstepConstraintRule( [this](Softs::FSolverParticlesRange& Particles, const Softs::FSolverReal Dt, const Softs::ESolverMode SolverMode) { if (bSkipSelfCollisionInit) { return; } const int32 NumContourIterations = SelfCollisionInit->GetNumContourMinimizationPostSteps(); for (int32 Iter = 0; Iter < NumContourIterations; ++Iter) { SelfCollisionInit->PostStepInit(Particles); SelfIntersectionConstraints->Apply(Particles, SelfCollisionInit->GetPostStepContourMinimizationIntersections(), Dt); } })
1606 Если (LongRangeConstraints)
1608   Вызывает RuleCreator.AddPreSubstepConstraintRule( [this](Softs::FSolverParticlesRange& Particles, const Softs::FSolverReal Dt, const Softs::ESolverMode SolverMode) { if ((SolverMode & Softs::ESolverMode::PBD) != Softs::ESolverMode::None) { // Only doing one iteration. constexpr int32 NumLRAIterations = 1; LongRangeConstraints->ApplyProperties(Dt, NumLRAIterations); LongRangeConstraints->Apply(Particles, Dt); // Run the LRA constraint only once per timestep } })
```

<a id="sym-111618"></a>

## Chaos::FClothConstraints::CreateForceBasedRules::__anond60530760a02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1336 · function

```
Chaos::FClothConstraints::CreateForceBasedRules::__anond60530760a02(Softs::FSolverParticlesRange& Particles, const Softs::FSolverReal Dt)
```

Лямбда AST · строки 1336–1365

```
1335 Захват лямбды — [this]
1337 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PerSolverField)
1338 Объявляет — const TArray<FVector>& LinearVelocities = PerSolverField->GetOutputResults(EFieldCommandOutputType::LinearVelocity);
1339 Объявляет — const TArray<FVector>& LinearForces = PerSolverField->GetOutputResults(EFieldCommandOutputType::LinearForce);
1340 Объявляет — const FVector* const LinearVelocitiesView = LinearVelocities.IsEmpty() ? nullptr : Particles.GetConstArrayView(LinearVelocities).GetData();
1342 Объявляет — const FVector* const LinearForcesView = LinearForces.IsEmpty() ? nullptr : Particles.GetConstArrayView(LinearForces).GetData();
1344 Если (!LinearVelocitiesView && !LinearForcesView)
1346   Завершает вызов без значения
1349 Объявляет — Softs::FSolverVec3* const Acceleration = Particles.GetAcceleration().GetData();
1350 Объявляет — const Softs::FSolverReal* const InvM = Particles.GetInvM().GetData();
1351 Цикл — for (int32 Index = 0; Index < Particles.GetRangeSize(); ++Index)
1353   Если (InvM[Index] != (Softs::FSolverReal)0.)
1355     Если (LinearForcesView)
1357       Обновляет Acceleration[Index] операцией += с Softs::FSolverVec3(LinearForcesView[Index]) * InvM[Index]
1359     Если (LinearVelocitiesView)
1361       Обновляет Acceleration[Index] операцией += с Softs::FSolverVec3(LinearVelocitiesView[Index]) / Dt
```

<a id="sym-111619"></a>

## Chaos::FClothConstraints::CreateForceBasedRules::__anond60530760b02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1399 · function

```
Chaos::FClothConstraints::CreateForceBasedRules::__anond60530760b02(const Softs::FSolverParticlesRange& Particles, const FSolverReal Dt, Softs::FEvolutionLinearSystem& LinearSystem)
```

Лямбда AST · строки 1399–1402

```
1398 Захват лямбды — [this]
1400 Вызывает XAnisoSpringConstraints->GetEdgeConstraints().UpdateLinearSystem(Particles, Dt, LinearSystem)
1401 Вызывает XAnisoSpringConstraints->GetAxialConstraints().UpdateLinearSystem(Particles, Dt, LinearSystem)
```

<a id="sym-111620"></a>

## Chaos::FClothConstraints::CreateForceBasedRules::__anond60530760c02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1508 · function

```
Chaos::FClothConstraints::CreateForceBasedRules::__anond60530760c02(Softs::FSolverParticlesRange& Particles, const Softs::FSolverReal Dt, const TArray<Softs::FSolverCollisionParticlesRange>& CollisionParticles)
```

Лямбда AST · строки 1508–1520

```
1507 Захват лямбды — [this]
1509 Объявляет — const Softs::FEvolutionGroupContext& Context = Evolution->GetGroupContextForSoftBody(Particles.GetRangeId());
1511 Если (Context.NumPBDIterations == 1)
1514   Вызывает CollisionConstraint->Apply(Particles, Dt, CollisionParticles)
1516 Иначе
1518   Вызывает CollisionConstraint->ApplyWithPlanarConstraints(Particles, Dt, CollisionParticles, Context.CurrentPBDIteration == 0)
```

<a id="sym-111621"></a>

## Chaos::FClothConstraints::CreateForceBasedRules::__anond60530760d02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1528 · function

```
Chaos::FClothConstraints::CreateForceBasedRules::__anond60530760d02(const Softs::FSolverParticlesRange& Particles, const Softs::FSolverReal Dt, const Softs::ESolverMode SolverMode)
```

Лямбда AST · строки 1528–1534

```
1527 Захват лямбды — [this]
1529 Если (bSkipSelfCollisionInit && SkinnedTriangleCollisionsConstraint->GetUseSelfCollisionSubstepsForSkinnedTriangleMeshes())
1531   Завершает вызов без значения
1533 Вызывает SkinnedTriangleCollisionsConstraint->Init(Particles, Dt)
```

<a id="sym-111622"></a>

## Chaos::FClothConstraints::CreateForceBasedRules::__anond60530760e02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1543 · function

```
Chaos::FClothConstraints::CreateForceBasedRules::__anond60530760e02(const Softs::FSolverParticlesRange& Particles, const Softs::FSolverReal Dt, const Softs::ESolverMode SolverMode)
```

Лямбда AST · строки 1543–1550

```
1542 Захват лямбды — [this]
1544 Если (bSkipSelfCollisionInit)
1546   Завершает вызов без значения
1548 Вызывает SelfCollisionInit->Init(Particles, SelfCollisionConstraints->GetThicknessWeighted())
1549 Вызывает SelfCollisionConstraints->Init(Particles, Dt, SelfCollisionInit->GetCollidableSubMesh(), SelfCollisionInit->GetDynamicSpatialHash(), SelfCollisionInit->GetKinematicColliderSpatialHash(), SelfCollisionInit->GetVertexGIAColors(), SelfCollisionInit->GetTriangleGIAColors())
```

<a id="sym-111623"></a>

## Chaos::FClothConstraints::CreateForceBasedRules::__anond60530760f02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1567 · function

```
Chaos::FClothConstraints::CreateForceBasedRules::__anond60530760f02(const Softs::FSolverParticlesRange& Particles, const Softs::FSolverReal Dt, const Softs::ESolverMode SolverMode)
```

Лямбда AST · строки 1567–1573

```
1566 Захват лямбды — [this]
1568 Если (bSkipSelfCollisionInit)
1570   Завершает вызов без значения
1572 Вызывает SelfCollisionSphereConstraints->Init(Particles)
```

<a id="sym-111624"></a>

## Chaos::FClothConstraints::CreateForceBasedRules::__anond60530761002

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1583 · function

```
Chaos::FClothConstraints::CreateForceBasedRules::__anond60530761002(Softs::FSolverParticlesRange& Particles, const Softs::FSolverReal Dt, const Softs::ESolverMode SolverMode)
```

Лямбда AST · строки 1583–1589

```
1582 Захват лямбды — [this]
1584 Если (bSkipSelfCollisionInit)
1586   Завершает вызов без значения
1588 Вызывает SelfIntersectionConstraints->Apply(Particles, SelfCollisionInit->GetContourMinimizationIntersections(), Dt)
```

<a id="sym-111625"></a>

## Chaos::FClothConstraints::CreateForceBasedRules::__anond60530761102

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1593 · function

```
Chaos::FClothConstraints::CreateForceBasedRules::__anond60530761102(Softs::FSolverParticlesRange& Particles, const Softs::FSolverReal Dt, const Softs::ESolverMode SolverMode)
```

Лямбда AST · строки 1593–1604

```
1592 Захват лямбды — [this]
1594 Если (bSkipSelfCollisionInit)
1596   Завершает вызов без значения
1598 Объявляет — const int32 NumContourIterations = SelfCollisionInit->GetNumContourMinimizationPostSteps();
1599 Цикл — for (int32 Iter = 0; Iter < NumContourIterations; ++Iter)
1601   Вызывает SelfCollisionInit->PostStepInit(Particles)
1602   Вызывает SelfIntersectionConstraints->Apply(Particles, SelfCollisionInit->GetPostStepContourMinimizationIntersections(), Dt)
```

<a id="sym-111626"></a>

## Chaos::FClothConstraints::CreateForceBasedRules::__anond60530761202

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1610 · function

```
Chaos::FClothConstraints::CreateForceBasedRules::__anond60530761202(Softs::FSolverParticlesRange& Particles, const Softs::FSolverReal Dt, const Softs::ESolverMode SolverMode)
```

Лямбда AST · строки 1610–1618

```
1609 Захват лямбды — [this]
1611 Если ((SolverMode & Softs::ESolverMode::PBD) != Softs::ESolverMode::None)
1614   Объявляет — constexpr int32 NumLRAIterations = 1;
1615   Вызывает LongRangeConstraints->ApplyProperties(Dt, NumLRAIterations)
1616   Вызывает LongRangeConstraints->Apply(Particles, Dt)
```

<a id="sym-111627"></a>

## Chaos::FClothConstraints::CreatePBDRules

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1623 · function

```
void Chaos::FClothConstraints::CreatePBDRules()
```

AST с фрагментами · строки 1623–1939

```
1625 Вызывает check(PBDEvolution)
1626 Вызывает check(ConstraintInitOffset == INDEX_NONE)
1627 Если (NumConstraintInits)
1629   Записывает в ConstraintInitOffset значение PBDEvolution->AddConstraintInitRange(NumConstraintInits, false)
1631 Вызывает check(ConstraintRuleOffset == INDEX_NONE)
1633 Если (NumConstraintRules)
1635   Записывает в ConstraintRuleOffset значение PBDEvolution->AddConstraintRuleRange(NumConstraintRules, false)
1637 Вызывает check(PostCollisionConstraintRuleOffset == INDEX_NONE)
1638 Если (NumPostCollisionConstraintRules)
1640   Записывает в PostCollisionConstraintRuleOffset значение PBDEvolution->AddPostCollisionConstraintRuleRange(NumPostCollisionConstraintRules, false)
1642 Вызывает check(PostprocessingConstraintRuleOffset == INDEX_NONE)
1643 Если (NumPostprocessingConstraintRules)
1645   Записывает в PostprocessingConstraintRuleOffset значение PBDEvolution->AddConstraintPostprocessingsRange(NumPostprocessingConstraintRules, false)
1648 Объявляет — TFunction<void(Softs::FSolverParticles&, const Softs::FSolverReal)>* const ConstraintInits = PBDEvolution->ConstraintInits().GetData() + ConstraintInitOffset;
1649 Объявляет — TFunction<void(Softs::FSolverParticles&, const Softs::FSolverReal)>* const ConstraintRules = PBDEvolution->ConstraintRules().GetData() + ConstraintRuleOffset;
1650 Объявляет — TFunction<void(Softs::FSolverParticles&, const Softs::FSolverReal)>* const PostCollisionConstraintRules = PBDEvolution->PostCollisionConstraintRules().GetData() + PostCollisionConstraintRuleOffset;
1651 Объявляет — TFunction<void(Softs::FSolverParticles&, const Softs::FSolverReal)>* const PostprocessingConstraintRules = PBDEvolution->ConstraintPostprocessings().GetData() + PostprocessingConstraintRuleOffset;
1653 Объявляет — int32 ConstraintInitIndex = 0;
1654 Объявляет — int32 ConstraintRuleIndex = 0;
1655 Объявляет — int32 PostCollisionConstraintRuleIndex = 0;
1656 Объявляет — int32 PostprocessingConstraintRuleIndex = 0;
1658 Если (XStretchBiasConstraints)
1660   Записывает в ConstraintInits[ConstraintInitIndex++] значение [this](Softs::FSolverParticles& /*Particles*/, const Softs::FSolverReal Dt) { XStretchBiasConstraints->Init(); XStretchBiasConstraints->ApplyProperties(Dt, PBDEvolution->GetIterations()); }
1667   Записывает в ConstraintRules[ConstraintRuleIndex++] значение [this](Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt) { XStretchBiasConstraints->Apply(Particles, Dt); }
1673 Если (XEdgeConstraints)
1675   Записывает в ConstraintInits[ConstraintInitIndex++] значение [this](Softs::FSolverParticles& /*Particles*/, const Softs::FSolverReal Dt) { XEdgeConstraints->Init(); XEdgeConstraints->ApplyProperties(Dt, PBDEvolution->GetIterations()); }
1682   Записывает в ConstraintRules[ConstraintRuleIndex++] значение [this](Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt) { XEdgeConstraints->Apply(Particles, Dt); }
1688 Если (EdgeConstraints)
1690   Записывает в ConstraintInits[ConstraintInitIndex++] значение [this](Softs::FSolverParticles& /*Particles*/, const Softs::FSolverReal Dt) { EdgeConstraints->ApplyProperties(Dt, PBDEvolution->GetIterations()); }
1695   Записывает в ConstraintRules[ConstraintRuleIndex++] значение [this](Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt) { EdgeConstraints->Apply(Particles, Dt); }
1701 Если (XAnisoSpringConstraints)
1703   Записывает в ConstraintInits[ConstraintInitIndex++] значение [this](Softs::FSolverParticles& /*Particles*/, const Softs::FSolverReal Dt) { XAnisoSpringConstraints->Init(); XAnisoSpringConstraints->ApplyProperties(Dt, PBDEvolution->GetIterations()); }
1709   Записывает в ConstraintRules[ConstraintRuleIndex++] значение [this](Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt) { XAnisoSpringConstraints->GetEdgeConstraints().Apply(Particles, Dt); }
1715 Если (XBendingConstraints)
1717   Записывает в ConstraintInits[ConstraintInitIndex++] значение [this](Softs::FSolverParticles& /*Particles*/, const Softs::FSolverReal Dt) { XBendingConstraints->ApplyProperties(Dt, PBDEvolution->GetIterations()); XBendingConstraints->Init(); }
1723   Записывает в ConstraintRules[ConstraintRuleIndex++] значение [this](Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt) { XBendingConstraints->Apply(Particles, Dt); }
1729 Если (BendingConstraints)
1731   Записывает в ConstraintInits[ConstraintInitIndex++] значение [this](Softs::FSolverParticles& /*Particles*/, const Softs::FSolverReal Dt) { BendingConstraints->ApplyProperties(Dt, PBDEvolution->GetIterations()); }
1736   Записывает в ConstraintRules[ConstraintRuleIndex++] значение [this](Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt) { BendingConstraints->Apply(Particles, Dt); }
1742 Если (BendingElementConstraints)
1744   Записывает в ConstraintInits[ConstraintInitIndex++] значение [this](Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt) { BendingElementConstraints->ApplyProperties(Dt, PBDEvolution->GetIterations()); BendingElementConstraints->Init(Particles); }
1750   Записывает в ConstraintRules[ConstraintRuleIndex++] значение [this](Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt) { BendingElementConstraints->Apply(Particles, Dt); }
1756 Если (XBendingElementConstraints)
1758   Записывает в ConstraintInits[ConstraintInitIndex++] значение [this](Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt) { XBendingElementConstraints->ApplyProperties(Dt, PBDEvolution->GetIterations()); XBendingElementConstraints->Init(Particles); }
1764   Записывает в ConstraintRules[ConstraintRuleIndex++] значение [this](Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt) { XBendingElementConstraints->Apply(Particles, Dt); }
1770 Если (XAnisoBendingElementConstraints)
1772   Записывает в ConstraintInits[ConstraintInitIndex++] значение [this](Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt) { XAnisoBendingElementConstraints->ApplyProperties(Dt, PBDEvolution->GetIterations()); XAnisoBendingElementConstraints->Init(Particles); }
1778   Записывает в ConstraintRules[ConstraintRuleIndex++] значение [this](Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt) { XAnisoBendingElementConstraints->Apply(Particles, Dt); }
1784 Если (XAreaConstraints)
1786   Записывает в ConstraintInits[ConstraintInitIndex++] значение [this](Softs::FSolverParticles& /*Particles*/, const Softs::FSolverReal Dt) { XAreaConstraints->Init(); XAreaConstraints->ApplyProperties(Dt, PBDEvolution->GetIterations()); }
1792   Записывает в ConstraintRules[ConstraintRuleIndex++] значение [this](Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt) { XAreaConstraints->Apply(Particles, Dt); }
1798 Если (AreaConstraints)
1800   Записывает в ConstraintInits[ConstraintInitIndex++] значение [this](Softs::FSolverParticles& /*Particles*/, const Softs::FSolverReal Dt) { AreaConstraints->ApplyProperties(Dt, PBDEvolution->GetIterations()); }
1805   Записывает в ConstraintRules[ConstraintRuleIndex++] значение [this](Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt) { AreaConstraints->Apply(Particles, Dt); }
1811 Если (XAnisoSpringConstraints)
1813   Записывает в ConstraintRules[ConstraintRuleIndex++] значение [this](Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt) { XAnisoSpringConstraints->GetAxialConstraints().Apply(Particles, Dt); }
1819 Если (MaximumDistanceConstraints)
1821   Записывает в ConstraintRules[ConstraintRuleIndex++] значение [this](Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt) { MaximumDistanceConstraints->Apply(Particles, Dt); }
1827 Если (BackstopConstraints)
1829   Записывает в ConstraintRules[ConstraintRuleIndex++] значение [this](Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt) { BackstopConstraints->Apply(Particles, Dt); }
1835 Если (AnimDriveConstraints)
1837   Записывает в ConstraintInits[ConstraintInitIndex++] значение [this](Softs::FSolverParticles& /*Particles*/, const Softs::FSolverReal Dt) { AnimDriveConstraints->ApplyProperties(Dt, PBDEvolution->GetIterations()); }
1843   Записывает в ConstraintRules[ConstraintRuleIndex++] значение [this](Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt) { AnimDriveConstraints->Apply(Particles, Dt); }
1850 Если (SelfCollisionInit && SelfCollisionConstraints)
1852   Записывает в ConstraintInits[ConstraintInitIndex++] значение [this](Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt) { if (bSkipSelfCollisionInit) { return; } // Thickness * 2 to account for collision radius for both particles SelfCollisionInit->Init(Particles, SelfCollisionConstraints->GetThicknessWeighted()); SelfCollisionConstraints->Init(Particles, Dt, SelfCollisionInit->GetCollidableSubMesh(), SelfCollisionInit->GetDynamicSpatialHash(), SelfCollisionInit->GetKinematicColliderSpatialHash(), SelfCollisionInit->GetVertexGIAColors(), SelfCollisionInit->GetTriangleGIAColors()); }
1864   Записывает в PostCollisionConstraintRules[PostCollisionConstraintRuleIndex++] значение [this](Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt) { SelfCollisionConstraints->Apply(Particles, Dt); }
1872 Если (SelfCollisionSphereConstraints)
1874   Записывает в ConstraintInits[ConstraintInitIndex++] значение [this](Softs::FSolverParticles& Particles, const Softs::FSolverReal /*Dt*/) { if (bSkipSelfCollisionInit) { return; } SelfCollisionSphereConstraints->Init(Particles); }
1884   Записывает в PostCollisionConstraintRules[PostCollisionConstraintRuleIndex++] значение [this](Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt) { SelfCollisionSphereConstraints->Apply(Particles, Dt); }
1893 Если (SelfCollisionInit && SelfIntersectionConstraints)
1897   Записывает в ConstraintInits[ConstraintInitIndex++] значение [this](Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt) { if (bSkipSelfCollisionInit) { return; } SelfIntersectionConstraints->Apply(Particles, SelfCollisionInit->GetContourMinimizationIntersections(), Dt); }
1907   Записывает в PostprocessingConstraintRules[PostprocessingConstraintRuleIndex++] значение [this](Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt) { if (bSkipSelfCollisionInit) { return; } const int32 NumContourIterations = SelfCollisionInit->GetNumContourMinimizationPostSteps(); for (int32 Iter = 0; Iter < NumContourIterations; ++Iter) { SelfCollisionInit->PostStepInit(Particles); SelfIntersectionConstraints->Apply(Particles, SelfCollisionInit->GetPostStepContourMinimizationIntersections(), Dt); } }
1925 Если (LongRangeConstraints)
1927   Записывает в ConstraintInits[ConstraintInitIndex++] значение [this](Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt) { // Only doing one iteration. constexpr int32 NumLRAIterations = 1; LongRangeConstraints->ApplyProperties(Dt, NumLRAIterations); LongRangeConstraints->Apply(Particles, Dt); // Run the LRA constraint only once per timestep }
1936 Вызывает check(ConstraintInitIndex == NumConstraintInits)
1937 Вызывает check(ConstraintRuleIndex == NumConstraintRules)
1938 Вызывает check(PostCollisionConstraintRuleIndex == NumPostCollisionConstraintRules)
```

<a id="sym-111628"></a>

## Chaos::FClothConstraints::CreatePBDRules::__anond60530761302

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1662 · function

```
Chaos::FClothConstraints::CreatePBDRules::__anond60530761302(Softs::FSolverParticles& , const Softs::FSolverReal Dt)
```

Лямбда AST · строки 1662–1665

```
1661 Захват лямбды — [this]
1663 Вызывает XStretchBiasConstraints->Init()
1664 Вызывает XStretchBiasConstraints->ApplyProperties(Dt, PBDEvolution->GetIterations())
```

<a id="sym-111629"></a>

## Chaos::FClothConstraints::CreatePBDRules::__anond60530761402

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1669 · function

```
Chaos::FClothConstraints::CreatePBDRules::__anond60530761402(Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt)
```

Лямбда AST · строки 1669–1671

```
1668 Захват лямбды — [this]
1670 Вызывает XStretchBiasConstraints->Apply(Particles, Dt)
```

<a id="sym-111630"></a>

## Chaos::FClothConstraints::CreatePBDRules::__anond60530761502

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1677 · function

```
Chaos::FClothConstraints::CreatePBDRules::__anond60530761502(Softs::FSolverParticles& , const Softs::FSolverReal Dt)
```

Лямбда AST · строки 1677–1680

```
1676 Захват лямбды — [this]
1678 Вызывает XEdgeConstraints->Init()
1679 Вызывает XEdgeConstraints->ApplyProperties(Dt, PBDEvolution->GetIterations())
```

<a id="sym-111631"></a>

## Chaos::FClothConstraints::CreatePBDRules::__anond60530761602

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1684 · function

```
Chaos::FClothConstraints::CreatePBDRules::__anond60530761602(Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt)
```

Лямбда AST · строки 1684–1686

```
1683 Захват лямбды — [this]
1685 Вызывает XEdgeConstraints->Apply(Particles, Dt)
```

<a id="sym-111632"></a>

## Chaos::FClothConstraints::CreatePBDRules::__anond60530761702

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1692 · function

```
Chaos::FClothConstraints::CreatePBDRules::__anond60530761702(Softs::FSolverParticles& , const Softs::FSolverReal Dt)
```

Лямбда AST · строки 1692–1694

```
1691 Захват лямбды — [this]
1693 Вызывает EdgeConstraints->ApplyProperties(Dt, PBDEvolution->GetIterations())
```

<a id="sym-111633"></a>

## Chaos::FClothConstraints::CreatePBDRules::__anond60530761802

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1697 · function

```
Chaos::FClothConstraints::CreatePBDRules::__anond60530761802(Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt)
```

Лямбда AST · строки 1697–1699

```
1696 Захват лямбды — [this]
1698 Вызывает EdgeConstraints->Apply(Particles, Dt)
```

<a id="sym-111634"></a>

## Chaos::FClothConstraints::CreatePBDRules::__anond60530761902

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1705 · function

```
Chaos::FClothConstraints::CreatePBDRules::__anond60530761902(Softs::FSolverParticles& , const Softs::FSolverReal Dt)
```

Лямбда AST · строки 1705–1708

```
1704 Захват лямбды — [this]
1706 Вызывает XAnisoSpringConstraints->Init()
1707 Вызывает XAnisoSpringConstraints->ApplyProperties(Dt, PBDEvolution->GetIterations())
```

<a id="sym-111635"></a>

## Chaos::FClothConstraints::CreatePBDRules::__anond60530761a02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1711 · function

```
Chaos::FClothConstraints::CreatePBDRules::__anond60530761a02(Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt)
```

Лямбда AST · строки 1711–1713

```
1710 Захват лямбды — [this]
1712 Вызывает XAnisoSpringConstraints->GetEdgeConstraints().Apply(Particles, Dt)
```

<a id="sym-111636"></a>

## Chaos::FClothConstraints::CreatePBDRules::__anond60530761b02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1719 · function

```
Chaos::FClothConstraints::CreatePBDRules::__anond60530761b02(Softs::FSolverParticles& , const Softs::FSolverReal Dt)
```

Лямбда AST · строки 1719–1722

```
1718 Захват лямбды — [this]
1720 Вызывает XBendingConstraints->ApplyProperties(Dt, PBDEvolution->GetIterations())
1721 Вызывает XBendingConstraints->Init()
```

<a id="sym-111637"></a>

## Chaos::FClothConstraints::CreatePBDRules::__anond60530761c02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1725 · function

```
Chaos::FClothConstraints::CreatePBDRules::__anond60530761c02(Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt)
```

Лямбда AST · строки 1725–1727

```
1724 Захват лямбды — [this]
1726 Вызывает XBendingConstraints->Apply(Particles, Dt)
```

<a id="sym-111638"></a>

## Chaos::FClothConstraints::CreatePBDRules::__anond60530761d02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1733 · function

```
Chaos::FClothConstraints::CreatePBDRules::__anond60530761d02(Softs::FSolverParticles& , const Softs::FSolverReal Dt)
```

Лямбда AST · строки 1733–1735

```
1732 Захват лямбды — [this]
1734 Вызывает BendingConstraints->ApplyProperties(Dt, PBDEvolution->GetIterations())
```

<a id="sym-111639"></a>

## Chaos::FClothConstraints::CreatePBDRules::__anond60530761e02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1738 · function

```
Chaos::FClothConstraints::CreatePBDRules::__anond60530761e02(Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt)
```

Лямбда AST · строки 1738–1740

```
1737 Захват лямбды — [this]
1739 Вызывает BendingConstraints->Apply(Particles, Dt)
```

<a id="sym-111640"></a>

## Chaos::FClothConstraints::CreatePBDRules::__anond60530761f02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1746 · function

```
Chaos::FClothConstraints::CreatePBDRules::__anond60530761f02(Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt)
```

Лямбда AST · строки 1746–1749

```
1745 Захват лямбды — [this]
1747 Вызывает BendingElementConstraints->ApplyProperties(Dt, PBDEvolution->GetIterations())
1748 Вызывает BendingElementConstraints->Init(Particles)
```

<a id="sym-111641"></a>

## Chaos::FClothConstraints::CreatePBDRules::__anond60530762002

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1752 · function

```
Chaos::FClothConstraints::CreatePBDRules::__anond60530762002(Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt)
```

Лямбда AST · строки 1752–1754

```
1751 Захват лямбды — [this]
1753 Вызывает BendingElementConstraints->Apply(Particles, Dt)
```

<a id="sym-111642"></a>

## Chaos::FClothConstraints::CreatePBDRules::__anond60530762102

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1760 · function

```
Chaos::FClothConstraints::CreatePBDRules::__anond60530762102(Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt)
```

Лямбда AST · строки 1760–1763

```
1759 Захват лямбды — [this]
1761 Вызывает XBendingElementConstraints->ApplyProperties(Dt, PBDEvolution->GetIterations())
1762 Вызывает XBendingElementConstraints->Init(Particles)
```

<a id="sym-111643"></a>

## Chaos::FClothConstraints::CreatePBDRules::__anond60530762202

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1766 · function

```
Chaos::FClothConstraints::CreatePBDRules::__anond60530762202(Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt)
```

Лямбда AST · строки 1766–1768

```
1765 Захват лямбды — [this]
1767 Вызывает XBendingElementConstraints->Apply(Particles, Dt)
```

<a id="sym-111644"></a>

## Chaos::FClothConstraints::CreatePBDRules::__anond60530762302

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1774 · function

```
Chaos::FClothConstraints::CreatePBDRules::__anond60530762302(Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt)
```

Лямбда AST · строки 1774–1777

```
1773 Захват лямбды — [this]
1775 Вызывает XAnisoBendingElementConstraints->ApplyProperties(Dt, PBDEvolution->GetIterations())
1776 Вызывает XAnisoBendingElementConstraints->Init(Particles)
```

<a id="sym-111645"></a>

## Chaos::FClothConstraints::CreatePBDRules::__anond60530762402

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1780 · function

```
Chaos::FClothConstraints::CreatePBDRules::__anond60530762402(Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt)
```

Лямбда AST · строки 1780–1782

```
1779 Захват лямбды — [this]
1781 Вызывает XAnisoBendingElementConstraints->Apply(Particles, Dt)
```

<a id="sym-111646"></a>

## Chaos::FClothConstraints::CreatePBDRules::__anond60530762502

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1788 · function

```
Chaos::FClothConstraints::CreatePBDRules::__anond60530762502(Softs::FSolverParticles& , const Softs::FSolverReal Dt)
```

Лямбда AST · строки 1788–1791

```
1787 Захват лямбды — [this]
1789 Вызывает XAreaConstraints->Init()
1790 Вызывает XAreaConstraints->ApplyProperties(Dt, PBDEvolution->GetIterations())
```

<a id="sym-111647"></a>

## Chaos::FClothConstraints::CreatePBDRules::__anond60530762602

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1794 · function

```
Chaos::FClothConstraints::CreatePBDRules::__anond60530762602(Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt)
```

Лямбда AST · строки 1794–1796

```
1793 Захват лямбды — [this]
1795 Вызывает XAreaConstraints->Apply(Particles, Dt)
```

<a id="sym-111648"></a>

## Chaos::FClothConstraints::CreatePBDRules::__anond60530762702

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1802 · function

```
Chaos::FClothConstraints::CreatePBDRules::__anond60530762702(Softs::FSolverParticles& , const Softs::FSolverReal Dt)
```

Лямбда AST · строки 1802–1804

```
1801 Захват лямбды — [this]
1803 Вызывает AreaConstraints->ApplyProperties(Dt, PBDEvolution->GetIterations())
```

<a id="sym-111649"></a>

## Chaos::FClothConstraints::CreatePBDRules::__anond60530762802

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1807 · function

```
Chaos::FClothConstraints::CreatePBDRules::__anond60530762802(Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt)
```

Лямбда AST · строки 1807–1809

```
1806 Захват лямбды — [this]
1808 Вызывает AreaConstraints->Apply(Particles, Dt)
```

<a id="sym-111650"></a>

## Chaos::FClothConstraints::CreatePBDRules::__anond60530762902

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1815 · function

```
Chaos::FClothConstraints::CreatePBDRules::__anond60530762902(Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt)
```

Лямбда AST · строки 1815–1817

```
1814 Захват лямбды — [this]
1816 Вызывает XAnisoSpringConstraints->GetAxialConstraints().Apply(Particles, Dt)
```

<a id="sym-111651"></a>

## Chaos::FClothConstraints::CreatePBDRules::__anond60530762a02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1823 · function

```
Chaos::FClothConstraints::CreatePBDRules::__anond60530762a02(Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt)
```

Лямбда AST · строки 1823–1825

```
1822 Захват лямбды — [this]
1824 Вызывает MaximumDistanceConstraints->Apply(Particles, Dt)
```

<a id="sym-111652"></a>

## Chaos::FClothConstraints::CreatePBDRules::__anond60530762b02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1831 · function

```
Chaos::FClothConstraints::CreatePBDRules::__anond60530762b02(Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt)
```

Лямбда AST · строки 1831–1833

```
1830 Захват лямбды — [this]
1832 Вызывает BackstopConstraints->Apply(Particles, Dt)
```

<a id="sym-111653"></a>

## Chaos::FClothConstraints::CreatePBDRules::__anond60530762c02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1839 · function

```
Chaos::FClothConstraints::CreatePBDRules::__anond60530762c02(Softs::FSolverParticles& , const Softs::FSolverReal Dt)
```

Лямбда AST · строки 1839–1841

```
1838 Захват лямбды — [this]
1840 Вызывает AnimDriveConstraints->ApplyProperties(Dt, PBDEvolution->GetIterations())
```

<a id="sym-111654"></a>

## Chaos::FClothConstraints::CreatePBDRules::__anond60530762d02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1845 · function

```
Chaos::FClothConstraints::CreatePBDRules::__anond60530762d02(Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt)
```

Лямбда AST · строки 1845–1847

```
1844 Захват лямбды — [this]
1846 Вызывает AnimDriveConstraints->Apply(Particles, Dt)
```

<a id="sym-111655"></a>

## Chaos::FClothConstraints::CreatePBDRules::__anond60530762e02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1854 · function

```
Chaos::FClothConstraints::CreatePBDRules::__anond60530762e02(Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt)
```

Лямбда AST · строки 1854–1862

```
1853 Захват лямбды — [this]
1855 Если (bSkipSelfCollisionInit)
1857   Завершает вызов без значения
1860 Вызывает SelfCollisionInit->Init(Particles, SelfCollisionConstraints->GetThicknessWeighted())
1861 Вызывает SelfCollisionConstraints->Init(Particles, Dt, SelfCollisionInit->GetCollidableSubMesh(), SelfCollisionInit->GetDynamicSpatialHash(), SelfCollisionInit->GetKinematicColliderSpatialHash(), SelfCollisionInit->GetVertexGIAColors(), SelfCollisionInit->GetTriangleGIAColors())
```

<a id="sym-111656"></a>

## Chaos::FClothConstraints::CreatePBDRules::__anond60530762f02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1866 · function

```
Chaos::FClothConstraints::CreatePBDRules::__anond60530762f02(Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt)
```

Лямбда AST · строки 1866–1868

```
1865 Захват лямбды — [this]
1867 Вызывает SelfCollisionConstraints->Apply(Particles, Dt)
```

<a id="sym-111657"></a>

## Chaos::FClothConstraints::CreatePBDRules::__anond60530763002

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1876 · function

```
Chaos::FClothConstraints::CreatePBDRules::__anond60530763002(Softs::FSolverParticles& Particles, const Softs::FSolverReal )
```

Лямбда AST · строки 1876–1882

```
1875 Захват лямбды — [this]
1877 Если (bSkipSelfCollisionInit)
1879   Завершает вызов без значения
1881 Вызывает SelfCollisionSphereConstraints->Init(Particles)
```

<a id="sym-111658"></a>

## Chaos::FClothConstraints::CreatePBDRules::__anond60530763102

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1886 · function

```
Chaos::FClothConstraints::CreatePBDRules::__anond60530763102(Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt)
```

Лямбда AST · строки 1886–1888

```
1885 Захват лямбды — [this]
1887 Вызывает SelfCollisionSphereConstraints->Apply(Particles, Dt)
```

<a id="sym-111659"></a>

## Chaos::FClothConstraints::CreatePBDRules::__anond60530763202

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1899 · function

```
Chaos::FClothConstraints::CreatePBDRules::__anond60530763202(Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt)
```

Лямбда AST · строки 1899–1905

```
1898 Захват лямбды — [this]
1900 Если (bSkipSelfCollisionInit)
1902   Завершает вызов без значения
1904 Вызывает SelfIntersectionConstraints->Apply(Particles, SelfCollisionInit->GetContourMinimizationIntersections(), Dt)
```

<a id="sym-111660"></a>

## Chaos::FClothConstraints::CreatePBDRules::__anond60530763302

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1909 · function

```
Chaos::FClothConstraints::CreatePBDRules::__anond60530763302(Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt)
```

Лямбда AST · строки 1909–1920

```
1908 Захват лямбды — [this]
1910 Если (bSkipSelfCollisionInit)
1912   Завершает вызов без значения
1914 Объявляет — const int32 NumContourIterations = SelfCollisionInit->GetNumContourMinimizationPostSteps();
1915 Цикл — for (int32 Iter = 0; Iter < NumContourIterations; ++Iter)
1917   Вызывает SelfCollisionInit->PostStepInit(Particles)
1918   Вызывает SelfIntersectionConstraints->Apply(Particles, SelfCollisionInit->GetPostStepContourMinimizationIntersections(), Dt)
```

<a id="sym-111661"></a>

## Chaos::FClothConstraints::CreatePBDRules::__anond60530763402

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1929 · function

```
Chaos::FClothConstraints::CreatePBDRules::__anond60530763402(Softs::FSolverParticles& Particles, const Softs::FSolverReal Dt)
```

Лямбда AST · строки 1929–1934

```
1928 Захват лямбды — [this]
1931 Объявляет — constexpr int32 NumLRAIterations = 1;
1932 Вызывает LongRangeConstraints->ApplyProperties(Dt, NumLRAIterations)
1933 Вызывает LongRangeConstraints->Apply(Particles, Dt)
```

<a id="sym-111662"></a>

## Chaos::FClothConstraints::UpdateFromSolver

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1941 · function

```
void Chaos::FClothConstraints::UpdateFromSolver(const FSolverVec3 & SolverGravity,bool bPerClothGravityOverrideEnabled,const FSolverVec3 & FictitiousAngularVelocity,const FSolverVec3 & ReferenceSpaceLocation,const FSolverVec3 & InSolverWindVelocity,const FSolverReal LegacyWindAdaptation)
```

AST · строки 1941–1953

```
1945 Если (ExternalForces)
1947   Вызывает ExternalForces->SetWorldGravityMultiplier((FSolverReal)ClothingSimulationClothConsoleVariables::CVarGravityMultiplier.GetValueOnAnyThread())
1948   Вызывает ExternalForces->SetSolverGravityProperties(SolverGravity, bPerClothGravityOverrideEnabled)
1949   Вызывает ExternalForces->SetFictitiousForcesData(FictitiousAngularVelocity, ReferenceSpaceLocation)
1950   Вызывает ExternalForces->SetSolverWind(InSolverWindVelocity, LegacyWindAdaptation)
1952 Записывает в SolverWindVelocity значение InSolverWindVelocity
```

<a id="sym-111663"></a>

## Chaos::FClothConstraints::Update

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 1955 · function

```
void Chaos::FClothConstraints::Update(const Softs::FCollectionPropertyConstFacade & ConfigProperties,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const TMap<FString,const TSet<int32> * > & VertexSets,const TMap<FString,const TSet<int32> * > & FaceSets,const TMap<FString,TConstArrayView<int32>> & FaceIntMaps,Softs::FSolverReal MeshScale,Softs::FSolverReal MaxDistancesScale,const FRotation3 & LocalSpaceRotation,const FRotation3 & ReferenceSpaceRotation,const FReal LocalSpaceScale,const FSolverVec3 LocalSpaceLocation)
```

AST · строки 1955–2117

```
1968 Если (EdgeConstraints)
1970   Вызывает EdgeConstraints->SetProperties(ConfigProperties, WeightMaps)
1972 Если (XEdgeConstraints)
1974   Вызывает XEdgeConstraints->SetProperties(ConfigProperties, WeightMaps)
1976 Если (XStretchBiasConstraints)
1978   Вызывает XStretchBiasConstraints->SetProperties(ConfigProperties, WeightMaps)
1980 Если (XAnisoSpringConstraints)
1982   Вызывает XAnisoSpringConstraints->SetProperties(ConfigProperties, WeightMaps)
1984 Если (BendingConstraints)
1986   Вызывает BendingConstraints->SetProperties(ConfigProperties, WeightMaps)
1988 Если (XBendingConstraints)
1990   Вызывает XBendingConstraints->SetProperties(ConfigProperties, WeightMaps)
1992 Если (BendingElementConstraints)
1994   Вызывает BendingElementConstraints->SetProperties(ConfigProperties, WeightMaps)
1996 Если (XBendingElementConstraints)
1998   Вызывает XBendingElementConstraints->SetProperties(ConfigProperties, WeightMaps)
2000 Если (XAnisoBendingElementConstraints)
2002   Вызывает XAnisoBendingElementConstraints->SetProperties(ConfigProperties, WeightMaps)
2004 Если (ExtremeDeformationConstraints)
2006   Вызывает ExtremeDeformationConstraints->SetProperties(ConfigProperties, WeightMaps)
2008 Если (AreaConstraints)
2010   Вызывает AreaConstraints->SetProperties(ConfigProperties, WeightMaps)
2012 Если (XAreaConstraints)
2014   Вызывает XAreaConstraints->SetProperties(ConfigProperties, WeightMaps)
2016 Если (LongRangeConstraints)
2018   Вызывает LongRangeConstraints->SetProperties(ConfigProperties, WeightMaps, MeshScale)
2020 Если (MaximumDistanceConstraints)
2022   Вызывает MaximumDistanceConstraints->SetProperties(ConfigProperties, WeightMaps, MeshScale * MaxDistancesScale)
2024 Если (BackstopConstraints)
2026   Вызывает BackstopConstraints->SetProperties(ConfigProperties, WeightMaps, MeshScale)
2028 Если (AnimDriveConstraints)
2030   Вызывает AnimDriveConstraints->SetProperties(ConfigProperties, WeightMaps)
2032 Если (ClothVertexSpringConstraints)
2034   Вызывает ClothVertexSpringConstraints->SetProperties(ConfigProperties)
2036 Если (ClothVertexFaceSpringConstraints)
2038   Вызывает ClothVertexFaceSpringConstraints->SetProperties(ConfigProperties)
2040 Если (ClothFaceSpringConstraints)
2042   Вызывает ClothFaceSpringConstraints->SetProperties(ConfigProperties)
2044 Объявляет — bool bSelfCollisionInitCollidableSubMeshWillRebuild = false;
2045 Если (SelfCollisionInit)
2047   Вызывает SelfCollisionInit->SetProperties(ConfigProperties, FaceSets)
2048   Записывает в bSelfCollisionInitCollidableSubMeshWillRebuild значение SelfCollisionInit->GetCollidableSubMeshDirty()
2050 Если (SelfCollisionConstraints)
2052   Вызывает SelfCollisionConstraints->SetProperties(ConfigProperties, WeightMaps, FaceIntMaps)
2053   Если (bSelfCollisionInitCollidableSubMeshWillRebuild)
2056     Вызывает SelfCollisionConstraints->ResetKinematicCollider()
2059 Если (SelfCollisionSphereConstraints)
2061   Вызывает SelfCollisionSphereConstraints->SetProperties(ConfigProperties, VertexSets)
2063 Если (RepulsionConstraints)
2065   Вызывает RepulsionConstraints->SetProperties(ConfigProperties)
2068 Объявляет — bool bUsePointBasedWindModel = false;
2069 Если (ExternalForces)
2071   Вызывает ExternalForces->SetProperties(ConfigProperties, WeightMaps)
2072   Записывает в bUsePointBasedWindModel значение ExternalForces->UsePointBasedWindModel()
2074 Если (VelocityAndPressureField)
2076   Объявляет — constexpr FSolverReal WorldScale = 100.f;
2077   Объявляет — const bool bPointBasedWindDisablesAccurateWind = ClothingSimulationClothConsoleVariables::CVarLegacyDisablesAccurateWind.GetValueOnAnyThread();
2078   Объявляет — const bool bEnableAerodynamics = !(bUsePointBasedWindModel && bPointBasedWindDisablesAccurateWind);
2079   Вызывает VelocityAndPressureField->SetPropertiesAndWind( ConfigProperties, WeightMaps, WorldScale, bEnableAerodynamics, SolverWindVelocity, LocalSpaceRotation, ReferenceSpaceRotation )
2089 Если (VelocityPressureAndBuoyancyField)
2091   Объявляет — constexpr FSolverReal WorldScale = 100.f;
2092   Объявляет — const bool bPointBasedWindDisablesAccurateWind = ClothingSimulationClothConsoleVariables::CVarLegacyDisablesAccurateWind.GetValueOnAnyThread();
2093   Объявляет — const bool bEnableAerodynamics = !(bUsePointBasedWindModel && bPointBasedWindDisablesAccurateWind);
2094   Вызывает VelocityPressureAndBuoyancyField->SetPropertiesAndBuoyancy( ConfigProperties, WeightMaps, WorldScale, bEnableAerodynamics, SolverWindVelocity, LocalSpaceRotation, LocalSpaceScale, LocalSpaceLocation, ReferenceSpaceRotation )
2106 Если (CollisionConstraint)
2108   Объявляет — static IConsoleVariable* const WriteCCDContacts = IConsoleManager::Get().FindConsoleVariable(TEXT("p.Chaos.PBDEvolution.WriteCCDContacts"));
2109   Объявляет — const bool bWriteCCDContacts = WriteCCDContacts ? WriteCCDContacts->GetBool() : false;
2110   Вызывает CollisionConstraint->SetProperties(ConfigProperties, WeightMaps)
2111   Вызывает CollisionConstraint->SetWriteDebugContacts(bWriteCCDContacts)
2113 Если (SkinnedTriangleCollisionsConstraint)
2115   Вызывает SkinnedTriangleCollisionsConstraint->SetProperties(ConfigProperties, WeightMaps)
```

<a id="sym-111664"></a>

## Chaos::FClothConstraints::ResetRestLengths

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothConstraints.cpp, строка 2119 · function

```
void Chaos::FClothConstraints::ResetRestLengths(const TConstArrayView<Softs::FSolverVec3> & NewRestLengthPositions,const Softs::FCollectionPropertyConstFacade & ConfigProperties,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps)
```

AST · строки 2119–2169

```
2125 Если (XStretchBiasConstraints)
2129 Если (XEdgeConstraints)
2131   Вызывает XEdgeConstraints->ResetRestLengths(NewRestLengthPositions)
2133 Если (EdgeConstraints)
2135   Вызывает EdgeConstraints->ResetRestLengths(NewRestLengthPositions)
2137 Если (XAnisoSpringConstraints)
2139   Вызывает XAnisoSpringConstraints->ResetRestLengths(NewRestLengthPositions)
2141 Если (XBendingConstraints)
2143   Вызывает XBendingConstraints->ResetRestLengths(NewRestLengthPositions)
2145 Если (BendingConstraints)
2147   Вызывает BendingConstraints->ResetRestLengths(NewRestLengthPositions)
2149 Если (BendingElementConstraints)
2151   Вызывает BendingElementConstraints->ResetRestLengths(NewRestLengthPositions, ConfigProperties, WeightMaps)
2153 Если (XBendingElementConstraints)
2155   Вызывает XBendingElementConstraints->ResetRestLengths(NewRestLengthPositions, ConfigProperties, WeightMaps)
2157 Если (XAnisoBendingElementConstraints)
2159   Вызывает XAnisoBendingElementConstraints->ResetRestLengths(NewRestLengthPositions, ConfigProperties, WeightMaps)
2161 Если (XAreaConstraints)
2163   Вызывает XAreaConstraints->ResetRestLengths(NewRestLengthPositions)
2165 Если (AreaConstraints)
2167   Вызывает AreaConstraints->ResetRestLengths(NewRestLengthPositions)
```

<a id="sym-111665"></a>

## FChaosClothModule::StartupModule

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothModule.cpp, строка 16 · function

```
void FChaosClothModule::StartupModule()
```

AST · строки 16–23

```
18 Вызывает check(GConfig)
19 Вызывает IModularFeatures::Get().RegisterModularFeature(IClothingSimulationFactoryClassProvider::FeatureName, this)
21 Записывает в SkeletalMeshAdapter значение MakeUnique<Chaos::FSkeletalMeshCacheAdapter>()
22 Вызывает Chaos::RegisterAdapter(SkeletalMeshAdapter.Get())
```

<a id="sym-111666"></a>

## FChaosClothModule::ShutdownModule

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothModule.cpp, строка 25 · function

```
void FChaosClothModule::ShutdownModule()
```

AST · строки 25–31

```
27 Вызывает IModularFeatures::Get().UnregisterModularFeature(IClothingSimulationFactoryClassProvider::FeatureName, this)
29 Вызывает UnregisterAdapter(SkeletalMeshAdapter.Get())
30 Записывает в SkeletalMeshAdapter значение nullptr
```

<a id="sym-111667"></a>

## FChaosClothModule::GetClothingSimulationFactoryClass

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothModule.cpp, строка 33 · function

```
TSubclassOf<UClothingSimulationFactory> FChaosClothModule::GetClothingSimulationFactoryClass() const
```

Возвращает результат UChaosClothingSimulationFactory::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает UChaosClothingSimulationFactory::StaticClass()
```

<a id="sym-111668"></a>

## IMPLEMENT_MODULE

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothModule.cpp, строка 43 · prototype

```
IMPLEMENT_MODULE(FChaosClothModule,ChaosCloth)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-111669"></a>

## DEFINE_LOG_CATEGORY

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothModule.cpp, строка 44 · prototype

```
DEFINE_LOG_CATEGORY(LogChaosCloth)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-111670"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothPrivate.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogChaosCloth,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-111671"></a>

## FChaosClothSharedConfigCustomVersion::FChaosClothSharedConfigCustomVersion

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothSharedConfigCustomVersion.h, строка 27 · function

```
FChaosClothSharedConfigCustomVersion::FChaosClothSharedConfigCustomVersion()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-111672"></a>

## Chaos::Private::PseudoRandomColor

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 111 · function

```
FLinearColor Chaos::Private::PseudoRandomColor(int32 NumColorRotations)
```

AST · строки 111–121

```
113 Объявляет — constexpr uint8 Spread = 157;
114 Объявляет — uint8 Seed = Spread;
115 Записывает в NumColorRotations значение FMath::Abs(NumColorRotations)
116 Цикл — for (int32 Rotation = 0; Rotation < NumColorRotations; ++Rotation)
118   Обновляет Seed операцией += с Spread
120 Возвращает FLinearColor::MakeFromHSV8(Seed, 180, 140)
```

<a id="sym-111673"></a>

## Chaos::Private::GetDepthPriority

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 123 · function

```
uint8 Chaos::Private::GetDepthPriority()
```

Выбирает возвращаемое выражение по условию bDrawInForeground. При истинном условии вычисляется SDPG_MAX, при ложном — SDPG_World.

AST · строки 123–128

```
127 Возвращает bDrawInForeground ? SDPG_MAX : SDPG_World
```

<a id="sym-111674"></a>

## Chaos::Private::ShouldDrawParticle

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 130 · function

```
bool Chaos::Private::ShouldDrawParticle(const FClothVisualizationNoGC::FDrawFilter & Filter,const TSet<int32> * const DebugFilterSet,int32 ParticleIndex,int32 GlobalParticleOffset)
```

AST · строки 130–139

```
132 Возвращает (Filter.SingleVertex == INDEX_NONE || Filter.SingleVertex == ParticleIndex + GlobalParticleOffset) && (!DebugFilterSet || DebugFilterSet->Contains(ParticleIndex))
```

<a id="sym-111675"></a>

## Chaos::Private::ShouldDrawEdge

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 141 · function

```
bool Chaos::Private::ShouldDrawEdge(const FClothVisualizationNoGC::FDrawFilter & Filter,const TSet<int32> * const DebugFilterSet,const FUintVector2 & Edge,int32 EdgeToGlobalOffset,int32 EdgeToLocalOffset)
```

AST · строки 141–152

```
143 Возвращает (Filter.SingleVertex == INDEX_NONE || Filter.SingleVertex == Edge[0] + EdgeToGlobalOffset || Filter.SingleVertex == Edge[1] + EdgeToGlobalOffset) && (!DebugFilterSet || DebugFilterSet->Contains(Edge[0] + EdgeToLocalOffset) || DebugFilterSet->Contains(Edge[1] + EdgeToLocalOffset))
```

<a id="sym-111676"></a>

## Chaos::Private::ShouldDrawConstraint2

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 154 · function

```
bool Chaos::Private::ShouldDrawConstraint2(const FClothVisualizationNoGC::FDrawFilter & Filter,const TSet<int32> * const DebugFilterSet,const TVec2<int32> & Constraint,int32 ConstraintToGlobalOffset,int32 ConstraintToLocalOffset)
```

AST · строки 154–165

```
156 Возвращает (Filter.SingleVertex == INDEX_NONE || Filter.SingleVertex == Constraint[0] + ConstraintToGlobalOffset || Filter.SingleVertex == Constraint[1] + ConstraintToGlobalOffset) && (!DebugFilterSet || DebugFilterSet->Contains(Constraint[0] + ConstraintToLocalOffset) || DebugFilterSet->Contains(Constraint[1] + ConstraintToLocalOffset))
```

<a id="sym-111677"></a>

## Chaos::Private::ShouldDrawElement

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 167 · function

```
bool Chaos::Private::ShouldDrawElement(const FClothVisualizationNoGC::FDrawFilter & Filter,const TSet<int32> * const DebugFilterSet,const TVec3<int32> & Element,int32 ElementToGlobalOffset,int32 ElementToLocalOffset)
```

AST · строки 167–180

```
169 Возвращает (Filter.SingleVertex == INDEX_NONE || Filter.SingleVertex == Element.X + ElementToGlobalOffset || Filter.SingleVertex == Element.Y + ElementToGlobalOffset || Filter.SingleVertex == Element.Z + ElementToGlobalOffset) && (!DebugFilterSet || DebugFilterSet->Contains(Element.X + ElementToLocalOffset) || DebugFilterSet->Contains(Element.Y + ElementToLocalOffset) || DebugFilterSet->Contains(Element.Z + ElementToLocalOffset))
```

<a id="sym-111678"></a>

## Chaos::Private::ShouldDrawConstraint4

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 182 · function

```
bool Chaos::Private::ShouldDrawConstraint4(const FClothVisualizationNoGC::FDrawFilter & Filter,const TSet<int32> * const DebugFilterSet,const TVec4<int32> & Constraint,int32 ConstraintToGlobalOffset,int32 ConstraintToLocalOffset)
```

AST · строки 182–197

```
184 Возвращает (Filter.SingleVertex == INDEX_NONE || Filter.SingleVertex == Constraint[0] + ConstraintToGlobalOffset || Filter.SingleVertex == Constraint[1] + ConstraintToGlobalOffset || Filter.SingleVertex == Constraint[2] + ConstraintToGlobalOffset || Filter.SingleVertex == Constraint[3] + ConstraintToGlobalOffset) && (!DebugFilterSet || DebugFilterSet->Contains(Constraint[0] + ConstraintToLocalOffset) || DebugFilterSet->Contains(Constraint[1] + ConstraintToLocalOffset) || DebugFilterSet->Contains(Constraint[2] + ConstraintToLocalOffset) || DebugFilterSet->Contains(Constraint[3] + ConstraintToLocalOffset))
```

<a id="sym-111679"></a>

## Chaos::FClothVisualizationNoGC::FMaterials::FMaterials

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 206 · function

```
Chaos::FClothVisualizationNoGC::FMaterials::FMaterials()
```

AST · строки 206–211

```
207 Инициализирует — : ClothMaterial(LoadObject<UMaterial>(nullptr, TEXT("/Engine/EditorMaterials/Cloth/CameraLitDoubleSided.CameraLitDoubleSided"), nullptr, LOAD_None, nullptr)) , ClothMaterialColor(LoadObject<UMaterial>(nullptr, TEXT("/Engine/EditorMaterials/Cloth/CameraLitVertexColor.CameraLitVertexColor"), nullptr, LOAD_None, nullptr)) , ClothMaterialVertex(LoadObject<UMaterial>(nullptr, TEXT("/Engine/EditorMaterials/WidgetVertexColorMaterial"), nullptr, LOAD_None, nullptr)) , CollisionMaterial(LoadObject<UMaterial>(nullptr, TEXT("/Engine/EditorMaterials/PhAT_UnselectedMaterial"), nullptr, LOAD_None, nullptr))
211 Пустое тело функции.
```

<a id="sym-111680"></a>

## Chaos::FClothVisualizationNoGC::FMaterials::~FMaterials

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 213 · prototype

```
Chaos::FClothVisualizationNoGC::FMaterials::~FMaterials()
```

Явное объявление · строки 213–213

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-111681"></a>

## Chaos::FClothVisualizationNoGC::FMaterials::AddReferencedObjects

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 216 · function

```
void Chaos::FClothVisualizationNoGC::FMaterials::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 216–222

```
218 Вызывает Collector.AddReferencedObject(ClothMaterial)
219 Вызывает Collector.AddReferencedObject(ClothMaterialColor)
220 Вызывает Collector.AddReferencedObject(ClothMaterialVertex)
221 Вызывает Collector.AddReferencedObject(CollisionMaterial)
```

<a id="sym-111682"></a>

## Chaos::FClothVisualizationNoGC::FMaterials::GetReferencerName

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 224 · function

```
FString Chaos::FClothVisualizationNoGC::FMaterials::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "Chaos::Private::FClothVisualizationMaterials". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–224

```
224 Возвращает TEXT("Chaos::Private::FClothVisualizationMaterials")
```

<a id="sym-111683"></a>

## Chaos::FClothVisualizationNoGC::FMaterials::GetClothMaterial

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 234 · function

```
TObjectPtr<const UMaterial> Chaos::FClothVisualizationNoGC::FMaterials::GetClothMaterial() const
```

AST · строки 234–234

```
234 Возвращает ClothMaterial
```

<a id="sym-111684"></a>

## Chaos::FClothVisualizationNoGC::FMaterials::GetClothMaterialColor

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 235 · function

```
TObjectPtr<const UMaterial> Chaos::FClothVisualizationNoGC::FMaterials::GetClothMaterialColor() const
```

AST · строки 235–235

```
235 Возвращает ClothMaterialColor
```

<a id="sym-111685"></a>

## Chaos::FClothVisualizationNoGC::FMaterials::GetClothMaterialVertex

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 236 · function

```
TObjectPtr<const UMaterial> Chaos::FClothVisualizationNoGC::FMaterials::GetClothMaterialVertex() const
```

AST · строки 236–236

```
236 Возвращает ClothMaterialVertex
```

<a id="sym-111686"></a>

## Chaos::FClothVisualizationNoGC::FMaterials::GetCollisionMaterial

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 237 · function

```
TObjectPtr<const UMaterial> Chaos::FClothVisualizationNoGC::FMaterials::GetCollisionMaterial() const
```

AST · строки 237–237

```
237 Возвращает CollisionMaterial
```

<a id="sym-111687"></a>

## Chaos::FClothVisualizationNoGC::FMaterials::GetInstance

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 252 · function

```
FMaterials & Chaos::FClothVisualizationNoGC::FMaterials::GetInstance()
```

Границы Ctags · строки 252–252

```
252 Возвращает TLazySingleton<FMaterials>::Get()
```

<a id="sym-111688"></a>

## Chaos::FClothVisualizationNoGC::FMaterials::TearDown

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 253 · function

```
void Chaos::FClothVisualizationNoGC::FMaterials::TearDown()
```

AST · строки 253–253

```
253 Вызывает TLazySingleton<FMaterials>::TearDown()
```

<a id="sym-111689"></a>

## Chaos::FClothVisualizationNoGC::FClothVisualizationNoGC

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 256 · function

```
Chaos::FClothVisualizationNoGC::FClothVisualizationNoGC(const::Chaos::FClothingSimulationSolver * InSolver)
```

AST · строки 256–259

```
257 Инициализирует — : Solver(InSolver)
258 Пустое тело функции.
```

<a id="sym-111690"></a>

## Chaos::FClothVisualizationNoGC::~FClothVisualizationNoGC

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 261 · prototype

```
Chaos::FClothVisualizationNoGC::~FClothVisualizationNoGC()
```

Явное объявление · строки 261–261

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-111691"></a>

## Chaos::FClothVisualizationNoGC::SetSolver

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 263 · function

```
void Chaos::FClothVisualizationNoGC::SetSolver(const::Chaos::FClothingSimulationSolver * InSolver)
```

Выполняет присваивание Solver из InSolver. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 263–266

```
265 Записывает в Solver значение InSolver
```

<a id="sym-111692"></a>

## Chaos::GetLocalSpaceToWorld

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 268 · function

```
FMatrix Chaos::GetLocalSpaceToWorld(const::Chaos::FClothingSimulationSolver & Solver)
```

AST · строки 268–275

```
270 Возвращает FMatrix( FVector(Solver.GetLocalSpaceScale(), 0., 0.), FVector(0., Solver.GetLocalSpaceScale(), 0.), FVector(0., 0., Solver.GetLocalSpaceScale()), Solver.GetLocalSpaceLocation())
```

<a id="sym-111693"></a>

## Chaos::GetWorldPosition

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 277 · function

```
FVector Chaos::GetWorldPosition(const::Chaos::FClothingSimulationSolver & Solver,const::Chaos::Softs::FSolverVec3 & SolverPosition)
```

AST · строки 277–280

```
279 Возвращает FVector(SolverPosition) * Solver.GetLocalSpaceScale() + Solver.GetLocalSpaceLocation()
```

<a id="sym-111694"></a>

## Chaos::GetWorldVector

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 282 · function

```
FVector Chaos::GetWorldVector(const::Chaos::FClothingSimulationSolver & Solver,const::Chaos::Softs::FSolverVec3 & SolverVector)
```

AST · строки 282–285

```
284 Возвращает FVector(SolverVector) * Solver.GetLocalSpaceScale()
```

<a id="sym-111695"></a>

## Chaos::DrawText

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 287 · function

```
void Chaos::DrawText(FCanvas * Canvas,const FSceneView * SceneView,const FVector & Pos,const FText & Text,const FLinearColor & Color,const float Scale=1.f)
```

AST с фрагментами · строки 287–308

```
289 Ветка препроцессора — #if WITH_EDITOR
290   Если (Canvas && SceneView)
292     Объявляет — FVector2D PixelLocation;
293     Если (SceneView->WorldToPixel(Pos, PixelLocation))
296       Объявляет — const float DPIScale = Canvas->GetDPIScale();
297       Объявляет — FCanvasTextItem TextItem(PixelLocation / DPIScale, Text, GEngine->GetSmallFont(), Color);
298       Записывает в TextItem.Scale значение FVector2D::UnitVector * Scale
299       Вызывает TextItem.EnableShadow(FLinearColor::Black)
300       Вызывает TextItem.Draw(Canvas)
303   Фрагмент с неоднозначным синтаксисом — else
306 Вызывает FDebugDrawQueue::GetInstance().DrawDebugString(Pos, Text.ToString(), nullptr, Color.ToFColor(true), KINDA_SMALL_NUMBER, true, 0.75f * Scale)
```

<a id="sym-111696"></a>

## Chaos::FClothVisualizationNoGC::DrawPhysMeshShaded

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 311 · function

```
void Chaos::FClothVisualizationNoGC::DrawPhysMeshShaded(const FDrawContext & Context) const
```

AST · строки 311–371

```
313 Если (!Solver || !FMaterials::GetInstance().GetClothMaterial() || !Context.PDI)
315   Завершает вызов без значения
318 Объявляет — FDynamicMeshBuilder MeshBuilder(Context.PDI->View->GetFeatureLevel());
319 Объявляет — int32 VertexIndex = 0;
321 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
323   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
324   Если (ParticleRangeId == INDEX_NONE)
326     Переходит к следующей итерации — continue;
331   Объявляет — const int32 Offset = Solver->IsLegacySolver() ? ParticleRangeId : 0;
332   Объявляет — const TSet<int32>* const DebugFilterSet = Context.Filter.VertexSet.IsEmpty() ? nullptr : Cloth->GetVertexSetByName(Solver, Context.Filter.VertexSet);
333   Объявляет — const int32 GlobalParticleOffset = Solver->GetGlobalParticleOffset(ParticleRangeId);
334   Объявляет — auto ShouldDrawElement = [&Context, DebugFilterSet, GlobalParticleOffset, Offset](const TVec3<int32>& Element) { return Private::ShouldDrawElement(Context.Filter, DebugFilterSet, Element, GlobalParticleOffset - Offset, -Offset); };
339   Объявляет — const TConstArrayView<TVec3<int32>> Elements = Cloth->GetTriangleMesh(Solver).GetElements();
340   Объявляет — const TConstArrayView<Softs::FSolverVec3> Positions = Cloth->GetParticlePositions(Solver);
341   Объявляет — const TConstArrayView<Softs::FSolverReal> InvMasses = Cloth->GetParticleInvMasses(Solver);
342   Вызывает check(InvMasses.Num() == Positions.Num())
344   Цикл — for (int32 ElementIndex = 0; ElementIndex < Elements.Num(); ++ElementIndex)
346     Объявляет — const TVec3<int32>& Element = Elements[ElementIndex];
347     Если (ShouldDrawElement(Element))
349       Объявляет — const FVector3f Pos0(Positions[Element.X - Offset]);
350       Объявляет — const FVector3f Pos1(Positions[Element.Y - Offset]);
351       Объявляет — const FVector3f Pos2(Positions[Element.Z - Offset]);
353       Объявляет — const FVector3f Normal = FVector3f::CrossProduct(Pos2 - Pos0, Pos1 - Pos0).GetSafeNormal();
354       Объявляет — const FVector3f Tangent = ((Pos1 + Pos2) * 0.5f - Pos0).GetSafeNormal();
356       Объявляет — const bool bIsKinematic0 = (InvMasses[Element.X - Offset] == (Softs::FSolverReal)0.);
357       Объявляет — const bool bIsKinematic1 = (InvMasses[Element.Y - Offset] == (Softs::FSolverReal)0.);
358       Объявляет — const bool bIsKinematic2 = (InvMasses[Element.Z - Offset] == (Softs::FSolverReal)0.);
360       Вызывает MeshBuilder.AddVertex(FDynamicMeshVertex(Pos0, Tangent, Normal, FVector2f(0.f, 0.f), bIsKinematic0 ? FColor::Purple : FColor::White))
361       Вызывает MeshBuilder.AddVertex(FDynamicMeshVertex(Pos1, Tangent, Normal, FVector2f(0.f, 1.f), bIsKinematic1 ? FColor::Purple : FColor::White))
362       Вызывает MeshBuilder.AddVertex(FDynamicMeshVertex(Pos2, Tangent, Normal, FVector2f(1.f, 1.f), bIsKinematic2 ? FColor::Purple : FColor::White))
363       Вызывает MeshBuilder.AddTriangle(VertexIndex, VertexIndex + 1, VertexIndex + 2)
364       Обновляет VertexIndex операцией += с 3
369 Объявляет — const FMatrix LocalSimSpaceToWorld = GetLocalSpaceToWorld(*Solver);
370 Вызывает MeshBuilder.Draw(Context.PDI, LocalSimSpaceToWorld, FMaterials::GetInstance().GetClothMaterial()->GetRenderProxy(), Chaos::Private::GetDepthPriority(), false, false)
```

<a id="sym-111697"></a>

## Chaos::FClothVisualizationNoGC::DrawPhysMeshShaded::__anonc1e6f1900102

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 335 · function

```
Chaos::FClothVisualizationNoGC::DrawPhysMeshShaded::__anonc1e6f1900102(const TVec3<int32>& Element)
```

Лямбда AST · строки 335–337

```
334 Захват лямбды — [&Context, DebugFilterSet, GlobalParticleOffset, Offset]
336 Возвращает Private::ShouldDrawElement(Context.Filter, DebugFilterSet, Element, GlobalParticleOffset - Offset, -Offset)
```

<a id="sym-111698"></a>

## Chaos::FClothVisualizationNoGC::DrawWeightMapWithName

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 373 · function

```
void Chaos::FClothVisualizationNoGC::DrawWeightMapWithName(const FDrawContext & Context,const FString & Name) const
```

AST · строки 373–441

```
375 Если (!Solver || !FMaterials::GetInstance().GetClothMaterialColor() || !Context.PDI)
377   Завершает вызов без значения
380 Объявляет — FDynamicMeshBuilder MeshBuilder(Context.PDI->View->GetFeatureLevel());
381 Объявляет — int32 VertexIndex = 0;
383 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
385   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
386   Если (ParticleRangeId == INDEX_NONE)
388     Переходит к следующей итерации — continue;
391   Объявляет — const int32 Offset = Solver->IsLegacySolver() ? ParticleRangeId : 0;
392   Объявляет — const TSet<int32>* const DebugFilterSet = Context.Filter.VertexSet.IsEmpty() ? nullptr : Cloth->GetVertexSetByName(Solver, Context.Filter.VertexSet);
393   Объявляет — const int32 GlobalParticleOffset = Solver->GetGlobalParticleOffset(ParticleRangeId);
394   Объявляет — auto ShouldDrawElement = [&Context, DebugFilterSet, GlobalParticleOffset, Offset](const TVec3<int32>& Element) { return Private::ShouldDrawElement(Context.Filter, DebugFilterSet, Element, GlobalParticleOffset - Offset, -Offset); };
398   Объявляет — const TConstArrayView<TVec3<int32>> Elements = Cloth->GetTriangleMesh(Solver).GetElements();
399   Объявляет — const TConstArrayView<Softs::FSolverVec3> Positions = Cloth->GetParticlePositions(Solver);
400   Объявляет — const TConstArrayView<FRealSingle>& WeightMap = Cloth->GetWeightMapByName(Solver, Name.IsEmpty() ? Private::WeightMapName : Name);
402   Цикл — for (int32 ElementIndex = 0; ElementIndex < Elements.Num(); ++ElementIndex)
404     Объявляет — const TVec3<int32>& Element = Elements[ElementIndex];
406     Если (ShouldDrawElement(Element))
408       Объявляет — const FVector3f Pos0(Positions[Element.X - Offset]);
409       Объявляет — const FVector3f Pos1(Positions[Element.Y - Offset]);
410       Объявляет — const FVector3f Pos2(Positions[Element.Z - Offset]);
412       Объявляет — const FVector3f Normal = FVector3f::CrossProduct(Pos2 - Pos0, Pos1 - Pos0).GetSafeNormal();
413       Объявляет — const FVector3f Tangent = ((Pos1 + Pos2) * 0.5f - Pos0).GetSafeNormal();
415       Объявляет — FLinearColor VertexColor1 = FLinearColor::Black;
416       Объявляет — FLinearColor VertexColor2 = FLinearColor::Black;
417       Объявляет — FLinearColor VertexColor3 = FLinearColor::Black;
419       Если (!WeightMap.IsEmpty() && WeightMap.Num() == Positions.Num())
421         Объявляет — const FRealSingle Value0(WeightMap[Element.X - Offset]);
422         Объявляет — const FRealSingle Value1(WeightMap[Element.Y - Offset]);
423         Объявляет — const FRealSingle Value2(WeightMap[Element.Z - Offset]);
425         Записывает в VertexColor1 значение FLinearColor::LerpUsingHSV(FLinearColor::Black, FLinearColor::White, (float)Value0)
426         Записывает в VertexColor2 значение FLinearColor::LerpUsingHSV(FLinearColor::Black, FLinearColor::White, (float)Value1)
427         Записывает в VertexColor3 значение FLinearColor::LerpUsingHSV(FLinearColor::Black, FLinearColor::White, (float)Value2)
430       Вызывает MeshBuilder.AddVertex(FDynamicMeshVertex(Pos0, Tangent, Normal, FVector2f(0.f, 0.f), VertexColor1.ToFColor(true)))
431       Вызывает MeshBuilder.AddVertex(FDynamicMeshVertex(Pos1, Tangent, Normal, FVector2f(0.f, 1.f), VertexColor2.ToFColor(true)))
432       Вызывает MeshBuilder.AddVertex(FDynamicMeshVertex(Pos2, Tangent, Normal, FVector2f(1.f, 1.f), VertexColor3.ToFColor(true)))
433       Вызывает MeshBuilder.AddTriangle(VertexIndex, VertexIndex + 1, VertexIndex + 2)
434       Обновляет VertexIndex операцией += с 3
439 Объявляет — const FMatrix LocalSimSpaceToWorld = GetLocalSpaceToWorld(*Solver);
440 Вызывает MeshBuilder.Draw(Context.PDI, LocalSimSpaceToWorld, FMaterials::GetInstance().GetClothMaterialColor()->GetRenderProxy(), Chaos::Private::GetDepthPriority(), false, false)
```

<a id="sym-111699"></a>

## Chaos::FClothVisualizationNoGC::DrawWeightMapWithName::__anonc1e6f1900202

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 395 · function

```
Chaos::FClothVisualizationNoGC::DrawWeightMapWithName::__anonc1e6f1900202(const TVec3<int32>& Element)
```

Лямбда AST · строки 395–397

```
394 Захват лямбды — [&Context, DebugFilterSet, GlobalParticleOffset, Offset]
396 Возвращает Private::ShouldDrawElement(Context.Filter, DebugFilterSet, Element, GlobalParticleOffset - Offset, -Offset)
```

<a id="sym-111700"></a>

## Chaos::FClothVisualizationNoGC::DrawInpaintWeightsMatched

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 443 · function

```
void Chaos::FClothVisualizationNoGC::DrawInpaintWeightsMatched(const FDrawContext & Context) const
```

AST · строки 443–446

```
445 Вызывает DrawWeightMapWithName(Context, TEXT("_InpaintWeightMask"))
```

<a id="sym-111701"></a>

## Chaos::FClothVisualizationNoGC::DrawSelfCollisionLayers

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 448 · function

```
void Chaos::FClothVisualizationNoGC::DrawSelfCollisionLayers(const FDrawContext & Context) const
```

AST · строки 448–511

```
451 Если (!Solver || !FMaterials::GetInstance().GetClothMaterialColor() || !Context.PDI)
453   Завершает вызов без значения
456 Объявляет — FDynamicMeshBuilder MeshBuilder(Context.PDI->View->GetFeatureLevel());
457 Объявляет — int32 VertexIndex = 0;
459 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
461   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
462   Если (ParticleRangeId == INDEX_NONE)
464     Переходит к следующей итерации — continue;
467   Объявляет — const int32 Offset = Solver->IsLegacySolver() ? ParticleRangeId : 0;
468   Объявляет — const TSet<int32>* const DebugFilterSet = Context.Filter.VertexSet.IsEmpty() ? nullptr : Cloth->GetVertexSetByName(Solver, Context.Filter.VertexSet);
469   Объявляет — const int32 GlobalParticleOffset = Solver->GetGlobalParticleOffset(ParticleRangeId);
470   Объявляет — auto ShouldDrawElement = [&Context, DebugFilterSet, GlobalParticleOffset, Offset](const TVec3<int32>& Element) { return Private::ShouldDrawElement(Context.Filter, DebugFilterSet, Element, GlobalParticleOffset - Offset, -Offset); };
474   Объявляет — const TConstArrayView<TVec3<int32>> Elements = Cloth->GetTriangleMesh(Solver).GetElements();
475   Объявляет — const TConstArrayView<Softs::FSolverVec3> Positions = Cloth->GetParticlePositions(Solver);
476   Объявляет — const TConstArrayView<int32>& WeightMap = Cloth->GetFaceIntMapByProperty(Solver, Softs::FPBDCollisionSpringConstraints::SelfCollisionLayersName);
478   Цикл — for (int32 ElementIndex = 0; ElementIndex < Elements.Num(); ++ElementIndex)
480     Объявляет — const TVec3<int32>& Element = Elements[ElementIndex];
481     Если (ShouldDrawElement(Element))
483       Объявляет — const FVector3f Pos0(Positions[Element.X - Offset]);
484       Объявляет — const FVector3f Pos1(Positions[Element.Y - Offset]);
485       Объявляет — const FVector3f Pos2(Positions[Element.Z - Offset]);
487       Объявляет — const FVector3f Normal = FVector3f::CrossProduct(Pos2 - Pos0, Pos1 - Pos0).GetSafeNormal();
488       Объявляет — const FVector3f Tangent = ((Pos1 + Pos2) * 0.5f - Pos0).GetSafeNormal();
490       Объявляет — FLinearColor VertexColor1 = FLinearColor::Gray;
491       Объявляет — FLinearColor VertexColor2 = FLinearColor::Gray;
492       Объявляет — FLinearColor VertexColor3 = FLinearColor::Gray;
494       Если (!WeightMap.IsEmpty() && WeightMap.Num() == Elements.Num() && WeightMap[ElementIndex] != INDEX_NONE)
496         Записывает в VertexColor1 значение VertexColor2 = VertexColor3 = Chaos::Private::PseudoRandomColor(WeightMap[ElementIndex])
499       Вызывает MeshBuilder.AddVertex(FDynamicMeshVertex(Pos0, Tangent, Normal, FVector2f(0.f, 0.f), VertexColor1.ToFColor(true)))
500       Вызывает MeshBuilder.AddVertex(FDynamicMeshVertex(Pos1, Tangent, Normal, FVector2f(0.f, 1.f), VertexColor2.ToFColor(true)))
501       Вызывает MeshBuilder.AddVertex(FDynamicMeshVertex(Pos2, Tangent, Normal, FVector2f(1.f, 1.f), VertexColor3.ToFColor(true)))
502       Вызывает MeshBuilder.AddTriangle(VertexIndex, VertexIndex + 1, VertexIndex + 2)
503       Обновляет VertexIndex операцией += с 3
508 Объявляет — FMatrix LocalSimSpaceToWorld(FMatrix::Identity);
509 Вызывает LocalSimSpaceToWorld.SetOrigin(Solver->GetLocalSpaceLocation())
510 Вызывает MeshBuilder.Draw(Context.PDI, LocalSimSpaceToWorld, FMaterials::GetInstance().GetClothMaterialColor()->GetRenderProxy(), Chaos::Private::GetDepthPriority(), false, false)
```

<a id="sym-111702"></a>

## Chaos::FClothVisualizationNoGC::DrawSelfCollisionLayers::__anonc1e6f1900302

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 471 · function

```
Chaos::FClothVisualizationNoGC::DrawSelfCollisionLayers::__anonc1e6f1900302(const TVec3<int32>& Element)
```

Лямбда AST · строки 471–473

```
470 Захват лямбды — [&Context, DebugFilterSet, GlobalParticleOffset, Offset]
472 Возвращает Private::ShouldDrawElement(Context.Filter, DebugFilterSet, Element, GlobalParticleOffset - Offset, -Offset)
```

<a id="sym-111703"></a>

## Chaos::FClothVisualizationNoGC::DrawParticleIndices

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 514 · function

```
void Chaos::FClothVisualizationNoGC::DrawParticleIndices(const FDrawTextsContext & Context) const
```

AST · строки 514–553

```
516 Если (!Solver)
518   Завершает вызов без значения
521 Объявляет — static const FLinearColor DynamicColor = FColor::White;
522 Объявляет — static const FLinearColor KinematicColor = FColor::Purple;
524 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
526   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
527   Если (ParticleRangeId == INDEX_NONE)
529     Переходит к следующей итерации — continue;
531   Объявляет — const TSet<int32>* const DebugFilterSet = Context.Filter.VertexSet.IsEmpty() ? nullptr : Cloth->GetVertexSetByName(Solver, Context.Filter.VertexSet);
532   Объявляет — const int32 Offset = Solver->GetGlobalParticleOffset(ParticleRangeId);
533   Объявляет — auto ShouldDrawParticle = [&Context, DebugFilterSet, Offset](const int32 Index) { return Private::ShouldDrawParticle(Context.Filter, DebugFilterSet, Index, Offset); };
538   Объявляет — const TConstArrayView<Softs::FSolverVec3> Positions = Cloth->GetParticlePositions(Solver);
539   Объявляет — const TConstArrayView<Softs::FSolverReal> InvMasses = Cloth->GetParticleInvMasses(Solver);
540   Вызывает check(InvMasses.Num() == Positions.Num())
542   Цикл — for (int32 Index = 0; Index < Positions.Num(); ++Index)
544     Если (ShouldDrawParticle(Index))
546       Объявляет — const FVector Position = GetWorldPosition(*Solver, Positions[Index]);
548       Объявляет — const FText Text = FText::AsNumber(Offset + Index);
549       Вызывает DrawText(Context.Canvas, Context.SceneView, Position, Text, InvMasses[Index] == (Softs::FSolverReal)0. ? KinematicColor : DynamicColor)
```

<a id="sym-111704"></a>

## Chaos::FClothVisualizationNoGC::DrawParticleIndices::__anonc1e6f1900402

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 534 · function

```
Chaos::FClothVisualizationNoGC::DrawParticleIndices::__anonc1e6f1900402(const int32 Index)
```

Лямбда AST · строки 534–536

```
533 Захват лямбды — [&Context, DebugFilterSet, Offset]
535 Возвращает Private::ShouldDrawParticle(Context.Filter, DebugFilterSet, Index, Offset)
```

<a id="sym-111705"></a>

## Chaos::FClothVisualizationNoGC::DrawElementIndices

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 555 · function

```
void Chaos::FClothVisualizationNoGC::DrawElementIndices(const FDrawTextsContext & Context) const
```

AST · строки 555–605

```
557 Если (!Solver)
559   Завершает вызов без значения
562 Объявляет — static const FLinearColor DynamicColor = FColor::White;
563 Объявляет — static const FLinearColor KinematicColor = FColor::Purple;
565 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
567   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
568   Если (ParticleRangeId == INDEX_NONE)
570     Переходит к следующей итерации — continue;
573   Объявляет — const int32 Offset = Solver->IsLegacySolver() ? ParticleRangeId : 0;
574   Объявляет — const TSet<int32>* const DebugFilterSet = Context.Filter.VertexSet.IsEmpty() ? nullptr : Cloth->GetVertexSetByName(Solver, Context.Filter.VertexSet);
575   Объявляет — const int32 GlobalParticleOffset = Solver->GetGlobalParticleOffset(ParticleRangeId);
576   Объявляет — auto ShouldDrawElement = [&Context, DebugFilterSet, GlobalParticleOffset, Offset](const TVec3<int32>& Element) { return Private::ShouldDrawElement(Context.Filter, DebugFilterSet, Element, GlobalParticleOffset - Offset, -Offset); };
581   Объявляет — const TArray<TVec3<int32>>& Elements = Cloth->GetTriangleMesh(Solver).GetElements();
582   Объявляет — const TConstArrayView<Softs::FSolverVec3> Positions = Cloth->GetParticlePositions(Solver);
583   Объявляет — const TConstArrayView<Softs::FSolverReal> InvMasses = Cloth->GetParticleInvMasses(Solver);
584   Вызывает check(InvMasses.Num() == Positions.Num())
586   Цикл — for (int32 Index = 0; Index < Elements.Num(); ++Index)
588     Объявляет — const TVec3<int32>& Element = Elements[Index];
589     Если (ShouldDrawElement(Element))
591       Объявляет — const FVector Position = GetWorldPosition(*Solver, (Positions[Element[0] - Offset] + Positions[Element[1] - Offset] + Positions[Element[2] - Offset]) / (Softs::FSolverReal)3.f);
596       Объявляет — const bool bIsKinematic0 = (InvMasses[Element.X - Offset] == (Softs::FSolverReal)0.);
597       Объявляет — const bool bIsKinematic1 = (InvMasses[Element.Y - Offset] == (Softs::FSolverReal)0.);
598       Объявляет — const bool bIsKinematic2 = (InvMasses[Element.Z - Offset] == (Softs::FSolverReal)0.);
599       Объявляет — const FLinearColor& Color = (bIsKinematic0 && bIsKinematic1 && bIsKinematic2) ? KinematicColor : DynamicColor;
600       Объявляет — const FText Text = FText::AsNumber(Index);
601       Вызывает DrawText(Context.Canvas, Context.SceneView, Position, Text, Color)
```

<a id="sym-111706"></a>

## Chaos::FClothVisualizationNoGC::DrawElementIndices::__anonc1e6f1900502

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 577 · function

```
Chaos::FClothVisualizationNoGC::DrawElementIndices::__anonc1e6f1900502(const TVec3<int32>& Element)
```

Лямбда AST · строки 577–579

```
576 Захват лямбды — [&Context, DebugFilterSet, GlobalParticleOffset, Offset]
578 Возвращает Private::ShouldDrawElement(Context.Filter, DebugFilterSet, Element, GlobalParticleOffset - Offset, -Offset)
```

<a id="sym-111707"></a>

## Chaos::FClothVisualizationNoGC::DrawMaxDistanceValues

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 607 · function

```
void Chaos::FClothVisualizationNoGC::DrawMaxDistanceValues(const FDrawTextsContext & Context) const
```

AST · строки 607–663

```
609 Если (!Solver)
611   Завершает вызов без значения
614 Объявляет — static const FLinearColor DynamicColor = FColor::White;
615 Объявляет — static const FLinearColor KinematicColor = FColor::Purple;
617 Объявляет — FNumberFormattingOptions NumberFormattingOptions;
618 Записывает в NumberFormattingOptions.AlwaysSign значение false
619 Записывает в NumberFormattingOptions.UseGrouping значение false
620 Записывает в NumberFormattingOptions.RoundingMode значение ERoundingMode::HalfFromZero
621 Записывает в NumberFormattingOptions.MinimumIntegralDigits значение 1
622 Записывает в NumberFormattingOptions.MaximumIntegralDigits значение 6
623 Записывает в NumberFormattingOptions.MinimumFractionalDigits значение 2
624 Записывает в NumberFormattingOptions.MaximumFractionalDigits значение 2
626 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
628   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
629   Если (ParticleRangeId == INDEX_NONE)
631     Переходит к следующей итерации — continue;
634   Объявляет — const TSet<int32>* const DebugFilterSet = Context.Filter.VertexSet.IsEmpty() ? nullptr : Cloth->GetVertexSetByName(Solver, Context.Filter.VertexSet);
635   Объявляет — const int32 GlobalParticleOffset = Solver->GetGlobalParticleOffset(ParticleRangeId);
636   Объявляет — auto ShouldDrawParticle = [&Context, DebugFilterSet, GlobalParticleOffset](int32 Index) { return Private::ShouldDrawParticle(Context.Filter, DebugFilterSet, Index, GlobalParticleOffset); };
640   Объявляет — const int32 NumParticles = Cloth->GetNumParticles(Solver);
641   Объявляет — const Softs::FPBDFlatWeightMapView MaxDistances( (Softs::FSolverVec2)(Softs::FPBDSphericalConstraint::GetWeightedFloatMaxDistance(Cloth->GetConfig()->GetProperties(Cloth->GetLODIndex(Solver)), FVector2f(0.f, 1.f))), Cloth->GetWeightMapByProperty(Solver, Softs::FPBDSphericalConstraint::MaxDistanceName), NumParticles);
646   Объявляет — const TConstArrayView<Softs::FSolverVec3> Positions = Cloth->GetAnimationPositions(Solver);
647   Объявляет — const TConstArrayView<Softs::FSolverReal> InvMasses = Cloth->GetParticleInvMasses(Solver);
648   Вызывает check(NumParticles == Positions.Num())
649   Вызывает check(NumParticles == InvMasses.Num())
651   Цикл — for (int32 Index = 0; Index < MaxDistances.Num(); ++Index)
653     Если (ShouldDrawParticle(Index))
655       Объявляет — const FReal MaxDistance = (FReal)MaxDistances.GetValue(Index);
656       Объявляет — const FVector Position = GetWorldPosition(*Solver, Positions[Index]);
658       Объявляет — const FText Text = FText::AsNumber(MaxDistance, &NumberFormattingOptions);
659       Вызывает DrawText(Context.Canvas, Context.SceneView, Position, Text, InvMasses[Index] == (Softs::FSolverReal)0. ? KinematicColor : DynamicColor)
```

<a id="sym-111708"></a>

## Chaos::FClothVisualizationNoGC::DrawMaxDistanceValues::__anonc1e6f1900602

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 637 · function

```
Chaos::FClothVisualizationNoGC::DrawMaxDistanceValues::__anonc1e6f1900602(int32 Index)
```

Лямбда AST · строки 637–639

```
636 Захват лямбды — [&Context, DebugFilterSet, GlobalParticleOffset]
638 Возвращает Private::ShouldDrawParticle(Context.Filter, DebugFilterSet, Index, GlobalParticleOffset)
```

<a id="sym-111709"></a>

## Chaos::FClothVisualizationNoGC::DrawLocalSpaceBoneNames

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 665 · function

```
void Chaos::FClothVisualizationNoGC::DrawLocalSpaceBoneNames(const FDrawTextsContext & Context) const
```

AST · строки 665–687

```
667 Если (!Solver)
669   Завершает вызов без значения
673 Вызывает DrawText(Context.Canvas, Context.SceneView, Solver->GetLocalSpaceLocation() + FVec3(2.), LOCTEXT("SimulationSpace", "Simulation Space"), FLinearColor::White, 1.5f)
676 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
678   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
679   Если (ParticleRangeId == INDEX_NONE)
681     Переходит к следующей итерации — continue;
683   Объявляет — const FRigidTransform3& ReferenceSpaceTransform = Cloth->GetReferenceSpaceTransform();
684   Вызывает check(Cloth->GetMesh())
685   Вызывает DrawText(Context.Canvas, Context.SceneView, ReferenceSpaceTransform.GetLocation() + FVec3(-2.), FText::FromName(Cloth->GetMesh()->GetReferenceBoneName()), FLinearColor::White, 1.5f)
```

<a id="sym-111710"></a>

## Chaos::DrawPoint

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 689 · function

```
void Chaos::DrawPoint(FPrimitiveDrawInterface * PDI,const FVector & Pos,const FLinearColor & Color,const UMaterial * ClothMaterialVertex,const float Thickness=1.f)
```

AST · строки 689–709

```
691 Если (!PDI)
693   Вызывает FDebugDrawQueue::GetInstance().DrawDebugPoint(Pos, Color.ToFColor(true), false, KINDA_SMALL_NUMBER, Chaos::Private::GetDepthPriority(), Thickness)
694   Завершает вызов без значения
696 Ветка препроцессора — #if WITH_EDITOR
697   Если (ClothMaterialVertex)
699     Объявляет — const FMatrix& ViewMatrix = PDI->View->ViewMatrices.GetWorldToView();
700     Объявляет — const FVector XAxis = ViewMatrix.GetColumn(0);
701     Объявляет — const FVector YAxis = ViewMatrix.GetColumn(1);
702     Вызывает DrawDisc(PDI, Pos, XAxis, YAxis, Color.ToFColor(true), 0.5f, 10, ClothMaterialVertex->GetRenderProxy(), Chaos::Private::GetDepthPriority())
704   Иначе
706     Вызывает PDI->DrawPoint(Pos, Color, Thickness, Chaos::Private::GetDepthPriority())
```

<a id="sym-111711"></a>

## Chaos::DrawLine

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 711 · function

```
void Chaos::DrawLine(FPrimitiveDrawInterface * PDI,const FVector & Pos0,const FVector & Pos1,const FLinearColor & Color)
```

AST · строки 711–721

```
713 Если (!PDI)
715   Вызывает FDebugDrawQueue::GetInstance().DrawDebugLine(Pos0, Pos1, Color.ToFColor(true), false, KINDA_SMALL_NUMBER, Chaos::Private::GetDepthPriority(), 0.f)
716   Завершает вызов без значения
718 Ветка препроцессора — #if WITH_EDITOR
719   Вызывает PDI->DrawLine(Pos0, Pos1, Color, Chaos::Private::GetDepthPriority(), 0.0f, 0.001f)
```

<a id="sym-111712"></a>

## Chaos::DrawArrow

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 723 · function

```
void Chaos::DrawArrow(FPrimitiveDrawInterface * PDI,const FVector & StartLocation,const FVector & EndLocation,const FLinearColor & Color)
```

AST · строки 723–749

```
727 Объявляет — const FVector LineVectorToDraw = EndLocation - StartLocation;
729 Объявляет — FVector ArrowDir;
730 Объявляет — float ArrowLength;
731 Вызывает LineVectorToDraw.ToDirectionAndLength(ArrowDir, ArrowLength)
733 Объявляет — FVector YAxis, ZAxis;
734 Вызывает ArrowDir.FindBestAxisVectors(YAxis, ZAxis)
735 Объявляет — const FMatrix ArrowTransformMatrix(ArrowDir, YAxis, ZAxis, StartLocation);
737 Объявляет — constexpr float MinTipOfArrowSize = 0.2f;
738 Объявляет — constexpr float MaxTipOfArrowSize = 10.0f;
739 Объявляет — constexpr float MaxVectorSizeForArrow = 100.0f;
741 Объявляет — const float ProportionalArrowSize = MaxTipOfArrowSize * (ArrowLength / MaxVectorSizeForArrow);
742 Объявляет — const float ArrowSize = FMath::Clamp(ProportionalArrowSize, MinTipOfArrowSize, MaxTipOfArrowSize);
744 Вызывает DrawLine(PDI, ArrowTransformMatrix.TransformPosition(FVector(ArrowLength, 0, 0)), ArrowTransformMatrix.TransformPosition(FVector::ZeroVector), Color)
745 Вызывает DrawLine(PDI, ArrowTransformMatrix.TransformPosition(FVector(ArrowLength, 0, 0)), ArrowTransformMatrix.TransformPosition(FVector(ArrowLength - ArrowSize, +ArrowSize, +ArrowSize)), Color)
746 Вызывает DrawLine(PDI, ArrowTransformMatrix.TransformPosition(FVector(ArrowLength, 0, 0)), ArrowTransformMatrix.TransformPosition(FVector(ArrowLength - ArrowSize, +ArrowSize, -ArrowSize)), Color)
747 Вызывает DrawLine(PDI, ArrowTransformMatrix.TransformPosition(FVector(ArrowLength, 0, 0)), ArrowTransformMatrix.TransformPosition(FVector(ArrowLength - ArrowSize, -ArrowSize, +ArrowSize)), Color)
748 Вызывает DrawLine(PDI, ArrowTransformMatrix.TransformPosition(FVector(ArrowLength, 0, 0)), ArrowTransformMatrix.TransformPosition(FVector(ArrowLength - ArrowSize, -ArrowSize, -ArrowSize)), Color)
```

<a id="sym-111713"></a>

## Chaos::DrawArc

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 751 · function

```
void Chaos::DrawArc(FPrimitiveDrawInterface * PDI,const FVector & Base,const FVector & X,const FVector & Y,::Chaos::FReal MinAngle,float MaxAngle,::Chaos::FReal Radius,const FLinearColor & Color)
```

AST · строки 751–765

```
753 Объявляет — static const int32 Sections = 10;
754 Объявляет — const FReal AngleStep = FMath::DegreesToRadians((MaxAngle - MinAngle) / (FReal)Sections);
755 Объявляет — FReal CurrentAngle = FMath::DegreesToRadians(MinAngle);
756 Объявляет — FVector LastVertex = Base + Radius * (FMath::Cos(CurrentAngle) * X + FMath::Sin(CurrentAngle) * Y);
758 Цикл — for(int32 i = 0; i < Sections; i++)
760   Обновляет CurrentAngle операцией += с AngleStep
761   Объявляет — const FVector ThisVertex = Base + Radius * (FMath::Cos(CurrentAngle) * X + FMath::Sin(CurrentAngle) * Y);
762   Вызывает DrawLine(PDI, LastVertex, ThisVertex, Color)
763   Записывает в LastVertex значение ThisVertex
```

<a id="sym-111714"></a>

## Chaos::DrawSphere

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 768 · function

```
void Chaos::DrawSphere(FPrimitiveDrawInterface * PDI,const FVector & Center,const FQuat & Rotation,const FReal Radius,const FLinearColor & Color,const FMaterialRenderProxy * SolidMaterial=nullptr)
```

AST · строки 768–786

```
770 Если (!PDI)
772   Вызывает FDebugDrawQueue::GetInstance().DrawDebugSphere(Center, Radius, Chaos::Private::NumSphereSections, Color.ToFColor(true), false, KINDA_SMALL_NUMBER, Chaos::Private::GetDepthPriority(), 0.f)
773   Завершает вызов без значения
775 Ветка препроцессора — #if WITH_EDITOR
776   Если (SolidMaterial)
778     Вызывает ::DrawSphere(PDI, Center, FRotator(Rotation), FVector(Radius), 32, 16, SolidMaterial, Chaos::Private::GetDepthPriority())
780   Иначе
782     Объявляет — const FTransform Transform(Rotation, Center, FVector(1.));
783     Вызывает DrawWireSphereAutoSides(PDI, Transform, Color, Radius, Chaos::Private::GetDepthPriority(), 0.0f, 0.001f, false)
```

<a id="sym-111715"></a>

## Chaos::DrawSphere

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 788 · function

```
void Chaos::DrawSphere(FPrimitiveDrawInterface * PDI,const::Chaos::TSphere<::Chaos::FReal,3> & Sphere,const FQuat & Rotation,const FVector & Position,const FReal Scale,const FLinearColor & Color,const FMaterialRenderProxy * SolidMaterial=nullptr)
```

AST · строки 788–793

```
790 Объявляет — const FVec3 Center = Position + Rotation.RotateVector(Scale * FVec3(Sphere.GetCenterf()));
791 Объявляет — const FReal Radius = Sphere.GetRadiusf() * Scale;
792 Вызывает DrawSphere(PDI, Center, Rotation, Radius, Color, SolidMaterial)
```

<a id="sym-111716"></a>

## Chaos::DrawBox

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 795 · function

```
void Chaos::DrawBox(FPrimitiveDrawInterface * PDI,const::Chaos::FAABB3 & Box,const FQuat & Rotation,const FVector & Position,FReal Scale,const FLinearColor & Color)
```

AST · строки 795–807

```
797 Если (!PDI)
799   Объявляет — const FVec3 Center = Position + Rotation.RotateVector(Scale * Box.GetCenter());
800   Вызывает FDebugDrawQueue::GetInstance().DrawDebugBox(Center, Scale * Box.Extents() * 0.5f, Rotation, Color.ToFColor(true), false, KINDA_SMALL_NUMBER, Chaos::Private::GetDepthPriority(), 0.f)
801   Завершает вызов без значения
803 Ветка препроцессора — #if WITH_EDITOR
804   Объявляет — const FMatrix BoxToWorld = FTransform(Rotation, Position, FVector(Scale)).ToMatrixWithScale();
805   Вызывает DrawWireBox(PDI, BoxToWorld, FBox(Box.Min(), Box.Max()), Color, Chaos::Private::GetDepthPriority(), 0.0f, 0.001f, false)
```

<a id="sym-111717"></a>

## Chaos::DrawCapsule

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 809 · function

```
void Chaos::DrawCapsule(FPrimitiveDrawInterface * PDI,const::Chaos::FCapsule & Capsule,const FQuat & Rotation,const FVector & Position,FReal Scale,const FLinearColor & Color)
```

AST · строки 809–829

```
811 Объявляет — const FReal Radius = Scale * Capsule.GetRadiusf();
812 Объявляет — const FReal HalfHeight = Scale * Capsule.GetHeightf() * 0.5f + Radius;
813 Объявляет — const FVec3 Center = Position + Rotation.RotateVector(Scale * FVec3(Capsule.GetCenterf()));
814 Если (!PDI)
816   Объявляет — const FQuat Orientation = FQuat::FindBetweenNormals(FVec3::UpVector, Capsule.GetAxis());
817   Вызывает FDebugDrawQueue::GetInstance().DrawDebugCapsule(Center, HalfHeight, Radius, Rotation * Orientation, Color.ToFColor(true), false, KINDA_SMALL_NUMBER, Chaos::Private::GetDepthPriority(), 0.f)
818   Завершает вызов без значения
820 Ветка препроцессора — #if WITH_EDITOR
821   Объявляет — const FVec3 Up = Capsule.GetAxis();
822   Объявляет — FVec3 Forward, Right;
823   Вызывает Up.FindBestAxisVectors(Forward, Right)
824   Объявляет — const FVector X = Rotation.RotateVector(Forward);
825   Объявляет — const FVector Y = Rotation.RotateVector(Right);
826   Объявляет — const FVector Z = Rotation.RotateVector(Up);
827   Вызывает DrawWireCapsule(PDI, Center, X, Y, Z, Color, Radius, HalfHeight, 12, Chaos::Private::GetDepthPriority(), 0.0f, 0.001f, false)
```

<a id="sym-111718"></a>

## Chaos::AppendTaperedCylinderTriangles

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 832 · function

```
void Chaos::AppendTaperedCylinderTriangles(FDynamicMeshBuilder & MeshBuilder,const FVector3f & Position1,const FVector3f & Position2,const FRealSingle Radius1,const FRealSingle Radius2,const int32 NumSides,const FLinearColor & Color)
```

AST · строки 832–859

```
834 Объявляет — const FQuat4f Q = (Position2 - Position1).ToOrientationQuat();
835 Объявляет — const FVector3f I = Q.GetRightVector();
836 Объявляет — const FVector3f J = Q.GetUpVector();
837 Объявляет — const FVector3f K = Q.GetForwardVector();
839 Объявляет — const FRealSingle AngleDelta = (FRealSingle)2. * (FRealSingle)PI / NumSides;
840 Объявляет — int32 LastVertex1 = MeshBuilder.AddVertex(FDynamicMeshVertex(Position1 + I * Radius1, -K, I, FVector2f(0.f, 0.f), Color.ToFColor(true)));
841 Объявляет — int32 LastVertex2 = MeshBuilder.AddVertex(FDynamicMeshVertex(Position2 + I * Radius2, -K, I, FVector2f(1.f, 0.f), Color.ToFColor(true)));
842 Цикл — for (int32 SideIndex = 1; SideIndex <= NumSides; ++SideIndex)
844   Объявляет — const FRealSingle Angle = AngleDelta * FRealSingle(SideIndex);
845   Объявляет — const FVector3f ArcPos = I * FMath::Cos(Angle) + J * FMath::Sin(Angle);
847   Объявляет — const FVector3f Pos1 = Position1 + ArcPos * Radius1;
848   Объявляет — const FVector3f Pos2 = Position2 + ArcPos * Radius2;
849   Объявляет — const FVector3f Normal = (Pos1 - Position1).GetSafeNormal();
851   Объявляет — const int32 Vertex1 = MeshBuilder.AddVertex(FDynamicMeshVertex(Pos1, -K, Normal, FVector2f(0.f, 0.f), Color.ToFColor(true)));
852   Объявляет — const int32 Vertex2 = MeshBuilder.AddVertex(FDynamicMeshVertex(Pos2, -K, Normal, FVector2f(1.f, 0.f), Color.ToFColor(true)));
853   Вызывает MeshBuilder.AddTriangle(LastVertex1, LastVertex2, Vertex1)
854   Вызывает MeshBuilder.AddTriangle(LastVertex2, Vertex2, Vertex1)
856   Записывает в LastVertex1 значение Vertex1
857   Записывает в LastVertex2 значение Vertex2
```

<a id="sym-111719"></a>

## Chaos::DrawTaperedCylinder

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 862 · function

```
void Chaos::DrawTaperedCylinder(FPrimitiveDrawInterface * PDI,const FVector & Position1,const FVector & Position2,const FReal Radius1,const FReal Radius2,const int32 NumSides,const FLinearColor & Color)
```

AST · строки 862–886

```
864 Объявляет — const FQuat Q = (Position2 - Position1).ToOrientationQuat();
865 Объявляет — const FVector I = Q.GetRightVector();
866 Объявляет — const FVector J = Q.GetUpVector();
868 Объявляет — const FReal AngleDelta = (FReal)2. * (FReal)PI / NumSides;
869 Объявляет — FVector LastVertex1 = Position1 + I * Radius1;
870 Объявляет — FVector LastVertex2 = Position2 + I * Radius2;
872 Цикл — for (int32 SideIndex = 1; SideIndex <= NumSides; ++SideIndex)
874   Объявляет — const FReal Angle = AngleDelta * FReal(SideIndex);
875   Объявляет — const FVector ArcPos = I * FMath::Cos(Angle) + J * FMath::Sin(Angle);
876   Объявляет — const FVector Vertex1 = Position1 + ArcPos * Radius1;
877   Объявляет — const FVector Vertex2 = Position2 + ArcPos * Radius2;
879   Вызывает DrawLine(PDI, LastVertex1, Vertex1, Color)
880   Вызывает DrawLine(PDI, LastVertex2, Vertex2, Color)
881   Вызывает DrawLine(PDI, LastVertex1, LastVertex2, Color)
883   Записывает в LastVertex1 значение Vertex1
884   Записывает в LastVertex2 значение Vertex2
```

<a id="sym-111720"></a>

## Chaos::DrawTaperedCylinder

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 888 · function

```
void Chaos::DrawTaperedCylinder(FPrimitiveDrawInterface * PDI,const::Chaos::FTaperedCylinder & TaperedCylinder,const FQuat & Rotation,const FVector & Position,const FReal Scale,const FLinearColor & Color)
```

AST · строки 888–895

```
890 Объявляет — const FReal Radius1 = Scale * TaperedCylinder.GetRadius1();
891 Объявляет — const FReal Radius2 = Scale * TaperedCylinder.GetRadius2();
892 Объявляет — const FVector Position1 = Position + Rotation.RotateVector(Scale * TaperedCylinder.GetX1());
893 Объявляет — const FVector Position2 = Position + Rotation.RotateVector(Scale * TaperedCylinder.GetX2());
894 Вызывает DrawTaperedCylinder(PDI, Position1, Position2, Radius1, Radius2, 12, Color)
```

<a id="sym-111721"></a>

## Chaos::DrawExtrudedTaperedCapsule

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 897 · function

```
void Chaos::DrawExtrudedTaperedCapsule(FPrimitiveDrawInterface * PDI,const::Chaos::FExtrudedTaperedCapsule & TaperedCapsule,const FQuat & Rotation,const FVector & Position,const FReal Scale,const FLinearColor & Color)
```

AST · строки 897–1019

```
899 Объявляет — const float ScaledHalfLength = TaperedCapsule.GetHalfLength() * Scale;
900 Объявляет — const float ScaledLength = 2.f * ScaledHalfLength;
901 Объявляет — float ScaledRadius0 = TaperedCapsule.GetRadius1() * Scale;
902 Объявляет — float ScaledRadius1 = TaperedCapsule.GetRadius2() * Scale;
903 Объявляет — const float ScaledHalfWidth = TaperedCapsule.GetHalfWidth() * Scale;
905 Объявляет — float SphereOffset0 = ScaledHalfLength;
906 Объявляет — float SphereOffset1 = -ScaledHalfLength;
907 Если (FMath::IsNearlyZero(ScaledLength) || ScaledLength <= FMath::Abs(ScaledRadius0 - ScaledRadius1))
910   Если (ScaledRadius0 > ScaledRadius1)
912     Записывает в SphereOffset1 значение SphereOffset0
913     Записывает в ScaledRadius1 значение ScaledRadius0
915   Иначе
917     Записывает в SphereOffset0 значение SphereOffset1
918     Записывает в ScaledRadius0 значение ScaledRadius1
922 Объявляет — constexpr int32 NumNonExtrudedSides = 12;
923 Объявляет — constexpr int32 NumSides = NumNonExtrudedSides + 2;
924 Объявляет — constexpr int32 NumRings = 8;
926 Объявляет — constexpr int32 NumVerts = (NumSides + 1) * (NumRings + 1);
927 Объявляет — TArray<FVector3f> Verts, ArcVerts;
928 Вызывает Verts.SetNumUninitialized(NumVerts)
929 Вызывает ArcVerts.SetNumUninitialized(NumRings + 1)
932 Объявляет — const float OffsetZ = FMath::IsNearlyZero(ScaledLength) ? 0.f : ((ScaledRadius0 - ScaledRadius1) * ScaledRadius0) / ScaledLength;
933 Объявляет — const float SplitAngle = FMath::IsNearlyZero(ScaledRadius0) ? 90.f : 90.0f - FMath::RadiansToDegrees(FMath::Asin(OffsetZ / ScaledRadius0));
934 Объявляет — const int32 SplitPoint = (int32)((float)NumRings * ((180.0f - SplitAngle) / 180.0f));
935 Цикл — for (int32 RingIdx = 0; RingIdx < NumRings + 1; RingIdx++)
938   Объявляет — FVector3f SpherePos;
939   Записывает в SpherePos.X значение 0.0f
940   Объявляет — float ZOffset;
942   Если (RingIdx <= SplitPoint)
944     Объявляет — float Angle = ((float)RingIdx / (NumRings - 1)) * UE_PI;
945     Записывает в ZOffset значение SphereOffset0
946     Записывает в SpherePos.Y значение ScaledRadius0 * FMath::Sin(Angle)
947     Записывает в SpherePos.Z значение ScaledRadius0 * FMath::Cos(Angle)
949   Иначе
951     Объявляет — float Angle = ((float)(RingIdx - 1) / (NumRings - 1)) * UE_PI;
952     Записывает в ZOffset значение SphereOffset1
953     Записывает в SpherePos.Y значение ScaledRadius1 * FMath::Sin(Angle)
954     Записывает в SpherePos.Z значение ScaledRadius1 * FMath::Cos(Angle)
957   Записывает в ArcVerts[RingIdx] значение SpherePos + FVector3f(0.f, 0.f, ZOffset)
961 Цикл — for (int32 SideIdx = 0; SideIdx < NumNonExtrudedSides + 1; SideIdx++)
963   Объявляет — const FRotator3f ArcRotator(0, 360.f * ((float)SideIdx / NumNonExtrudedSides), 0);
964   Объявляет — const FRotationMatrix44f ArcRot(ArcRotator);
966   Объявляет — const FVector3f XOffset(SideIdx <= NumNonExtrudedSides / 2 ? -ScaledHalfWidth : ScaledHalfWidth, 0, 0);
967   Объявляет — const int32 SideIdxToVIxOffset = (SideIdx > NumNonExtrudedSides / 2) ? 1 : 0;
968   Цикл — for (int32 VertIdx = 0; VertIdx < NumRings + 1; VertIdx++)
970     Объявляет — const int32 VIx = (NumRings + 1) * (SideIdx + SideIdxToVIxOffset) + VertIdx;
971     Записывает в Verts[VIx] значение ArcRot.TransformPosition(ArcVerts[VertIdx]) + XOffset
974   Если (SideIdx == NumNonExtrudedSides / 2)
977     Цикл — for (int32 VertIdx = 0; VertIdx < NumRings + 1; VertIdx++)
979       Объявляет — const int32 VIx = (NumRings + 1) * (SideIdx + 1) + VertIdx;
980       Записывает в Verts[VIx] значение ArcRot.TransformPosition(ArcVerts[VertIdx]) + FVector3f(ScaledHalfWidth, 0.f, 0.f)
983   Иначе
983     Если (SideIdx == NumNonExtrudedSides)
986       Цикл — for (int32 VertIdx = 0; VertIdx < NumRings + 1; VertIdx++)
988         Объявляет — const int32 VIx = (NumRings + 1) * (SideIdx + 2) + VertIdx;
989         Записывает в Verts[VIx] значение ArcRot.TransformPosition(ArcVerts[VertIdx]) - FVector3f(ScaledHalfWidth, 0.f, 0.f)
993 Объявляет — FMatrix CapsuleTransform = FRotationMatrix::MakeFromZX(FVector(TaperedCapsule.GetMajorAxis()), FVector(TaperedCapsule.GetMinorAxis()));
994 Вызывает CapsuleTransform.SetOrigin(FVector(TaperedCapsule.GetOrigin()))
995 Объявляет — FMatrix BoneTransform = Rotation.ToMatrix();
996 Вызывает BoneTransform.SetOrigin(Position)
997 Объявляет — const FMatrix FullTransform = CapsuleTransform * BoneTransform;
999 Цикл — for (int32 SideIdx = 0; SideIdx < NumSides; SideIdx++)
1001   Объявляет — const int32 Side0Start = (SideIdx + 0) * (NumRings + 1);
1002   Объявляет — const int32 Side1Start = (SideIdx + 1) * (NumRings + 1);
1004   Цикл — for (int32 RingIdx = 0; RingIdx < NumRings; RingIdx++)
1006     Объявляет — const FVector S0R0 = FullTransform.TransformPosition(FVector(Verts[Side0Start + RingIdx]));
1007     Объявляет — const FVector S0R1 = FullTransform.TransformPosition(FVector(Verts[Side0Start + RingIdx + 1]));
1008     Объявляет — const FVector S1R0 = FullTransform.TransformPosition(FVector(Verts[Side1Start + RingIdx]));
1009     Вызывает DrawLine(PDI, S0R0, S1R0, Color)
1010     Вызывает DrawLine(PDI, S0R0, S0R1, Color)
1012     Если (RingIdx == NumRings - 1)
1014       Объявляет — const FVector S1R1 = FullTransform.TransformPosition(FVector(Verts[Side1Start + RingIdx + 1]));
1015       Вызывает DrawLine(PDI, S0R1, S1R1, Color)
```

<a id="sym-111722"></a>

## Chaos::DrawConvex

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 1021 · function

```
void Chaos::DrawConvex(FPrimitiveDrawInterface * PDI,const::Chaos::FConvex & Convex,const FQuat & Rotation,const FVector & Position,const FReal Scale,const FLinearColor & Color)
```

AST · строки 1021–1057

```
1023 Объявляет — const TArray<FConvex::FPlaneType>& Planes = Convex.GetFaces();
1024 Цикл — for (int32 PlaneIndex1 = 0; PlaneIndex1 < Planes.Num(); ++PlaneIndex1)
1026   Объявляет — const FConvex::FPlaneType& Plane1 = Planes[PlaneIndex1];
1028   Цикл — for (int32 PlaneIndex2 = PlaneIndex1 + 1; PlaneIndex2 < Planes.Num(); ++PlaneIndex2)
1030     Объявляет — const FConvex::FPlaneType& Plane2 = Planes[PlaneIndex2];
1033     Объявляет — uint32 ParticleIndex1 = INDEX_NONE;
1035     Объявляет — const TArray<FConvex::FVec3Type>& Vertices = Convex.GetVertices();
1036     Цикл — for (int32 ParticleIndex = 0; ParticleIndex < Vertices.Num(); ++ParticleIndex)
1038       Объявляет — const FConvex::FVec3Type& X = Vertices[ParticleIndex];
1040       Если (FMath::Square(Plane1.SignedDistance(X)) < KINDA_SMALL_NUMBER && FMath::Square(Plane2.SignedDistance(X)) < KINDA_SMALL_NUMBER)
1043         Если (ParticleIndex1 != INDEX_NONE)
1045           Объявляет — const FVector X1(Vertices[ParticleIndex1]);
1046           Объявляет — const FVector X2(X);
1047           Объявляет — const FVector Position1 = Position + Rotation.RotateVector(Scale * X1);
1048           Объявляет — const FVector Position2 = Position + Rotation.RotateVector(Scale * X2);
1049           Вызывает DrawLine(PDI, Position1, Position2, Color)
1050           Выходит из ближайшего цикла или switch — break;
1052         Записывает в ParticleIndex1 значение ParticleIndex
```

<a id="sym-111723"></a>

## Chaos::DrawCoordinateSystem

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 1059 · function

```
void Chaos::DrawCoordinateSystem(FPrimitiveDrawInterface * PDI,const FQuat & Rotation,const FVector & Position,const float LengthScale=10.f,const float ColorScale=1.f)
```

AST · строки 1059–1068

```
1061 Объявляет — const FVector X = Rotation.RotateVector(FVector::ForwardVector) * LengthScale;
1062 Объявляет — const FVector Y = Rotation.RotateVector(FVector::RightVector) * LengthScale;
1063 Объявляет — const FVector Z = Rotation.RotateVector(FVector::UpVector) * LengthScale;
1065 Вызывает DrawLine(PDI, Position, Position + X, FLinearColor::Red * ColorScale)
1066 Вызывает DrawLine(PDI, Position, Position + Y, FLinearColor::Green * ColorScale)
1067 Вызывает DrawLine(PDI, Position, Position + Z, FLinearColor::Blue * ColorScale)
```

<a id="sym-111724"></a>

## Chaos::DrawLevelSet

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 1070 · function

```
void Chaos::DrawLevelSet(FPrimitiveDrawInterface * PDI,const FTransform & Transform,const FMaterialRenderProxy * MaterialRenderProxy,const FLevelSet & LevelSet)
```

AST с фрагментами · строки 1070–1096

```
1072 Ветка препроцессора — #if WITH_EDITOR
1073   Если (PDI && MaterialRenderProxy)
1075     Объявляет — TArray<FVector3f> Vertices;
1076     Объявляет — TArray<FIntVector> Tris;
1077     Вызывает LevelSet.GetZeroIsosurfaceGridCellFaces(Vertices, Tris)
1079     Объявляет — FDynamicMeshBuilder MeshBuilder(PDI->View->GetFeatureLevel());
1080     Перебор — for (const FVector3f& V : Vertices)
1082       Вызывает MeshBuilder.AddVertex(FDynamicMeshVertex(V))
1084     Перебор — for (const FIntVector& T : Tris)
1086       Вызывает MeshBuilder.AddTriangle(T[0], T[1], T[2])
1089     Вызывает MeshBuilder.Draw(PDI, Transform.ToMatrixWithScale(), MaterialRenderProxy, Chaos::Private::GetDepthPriority(), false, false)
1091   Фрагмент с неоднозначным синтаксисом — else
1094 Вызывает DrawCoordinateSystem(PDI, Transform.GetRotation(), Transform.GetTranslation())
```

<a id="sym-111725"></a>

## Chaos::DrawSkinnedLevelSet

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 1098 · function

```
void Chaos::DrawSkinnedLevelSet(FPrimitiveDrawInterface * PDI,const TWeightedLatticeImplicitObject<FLevelSet> & SkinnedLevelSet,const FQuat & Rotation,const FVector & Position,const FReal Scale,const FMaterialRenderProxy * MaterialRenderProxy)
```

AST с фрагментами · строки 1098–1175

```
1100 Ветка препроцессора — #if WITH_EDITOR
1101   Если (PDI && MaterialRenderProxy)
1103     Объявляет — TArray<FVector3f> Vertices;
1104     Объявляет — TArray<FIntVector> Tris;
1105     Объявляет — const FLevelSet* const LevelSet = SkinnedLevelSet.GetEmbeddedObject();
1106     Вызывает LevelSet->GetZeroIsosurfaceGridCellFaces(Vertices, Tris)
1108     Объявляет — FDynamicMeshBuilder MeshBuilder(PDI->View->GetFeatureLevel());
1109     Перебор — for (const FVector3f& V : Vertices)
1111       Вызывает MeshBuilder.AddVertex(FDynamicMeshVertex(FVector3f(SkinnedLevelSet.GetDeformedPoint(FVec3(V)))))
1113     Перебор — for (const FIntVector& T : Tris)
1115       Вызывает MeshBuilder.AddTriangle(T[0], T[1], T[2])
1118     Объявляет — const FTransform LocalToWorld(Rotation, Position, FVector(Scale));
1119     Вызывает MeshBuilder.Draw(PDI, LocalToWorld.ToMatrixWithScale(), MaterialRenderProxy, Chaos::Private::GetDepthPriority(), false, false)
1121     Если (Private::DrawSkinnedLattice)
1123       Объявляет — const Chaos::TUniformGrid<double, 3>& LatticeGrid = SkinnedLevelSet.GetGrid();
1124       Объявляет — const Chaos::TArrayND<Chaos::FVec3, 3>& DeformedPoints = SkinnedLevelSet.GetDeformedPoints();
1125       Объявляет — const Chaos::TArrayND<bool, 3>& EmptyCells = SkinnedLevelSet.GetEmptyCells();
1126       Объявляет — const FColor LatticeColor = FColor::Cyan;
1127       Объявляет — const FColor EmptyLatticeColor = FColor::White;
1128       Объявляет — const Chaos::TVec3<int32> CellCounts = LatticeGrid.Counts();
1130       Цикл — for (int32 I = 0; I < CellCounts.X; ++I)
1132         Цикл — for (int32 J = 0; J < CellCounts.Y; ++J)
1134           Цикл — for (int32 K = 0; K < CellCounts.Z; ++K)
1136             Объявляет — const bool bIsEmpty = EmptyCells(I, J, K);
1137             Объявляет — const int32 EmptyDrawMask = bIsEmpty ? 2 : 1;
1138             Если (EmptyDrawMask & Private::DrawSkinnedLattice)
1140               Объявляет — const FVector P000 = LocalToWorld.TransformPosition(FVector(DeformedPoints(I, J, K)));
1141               Объявляет — const FVector P001 = LocalToWorld.TransformPosition(FVector(DeformedPoints(I, J, K + 1)));
1142               Объявляет — const FVector P010 = LocalToWorld.TransformPosition(FVector(DeformedPoints(I, J + 1, K)));
1143               Объявляет — const FVector P011 = LocalToWorld.TransformPosition(FVector(DeformedPoints(I, J + 1, K + 1)));
1144               Объявляет — const FVector P100 = LocalToWorld.TransformPosition(FVector(DeformedPoints(I + 1, J, K)));
1145               Объявляет — const FVector P101 = LocalToWorld.TransformPosition(FVector(DeformedPoints(I + 1, J, K + 1)));
1146               Объявляет — const FVector P110 = LocalToWorld.TransformPosition(FVector(DeformedPoints(I + 1, J + 1, K)));
1147               Объявляет — const FVector P111 = LocalToWorld.TransformPosition(FVector(DeformedPoints(I + 1, J + 1, K + 1)));
1149               Вызывает PDI->AddReserveLines(Chaos::Private::GetDepthPriority(), 12)
1150               Объявляет — const FColor& Color = bIsEmpty ? EmptyLatticeColor : LatticeColor;
1151               Вызывает PDI->DrawLine(P000, P001, Color, Chaos::Private::GetDepthPriority())
1152               Вызывает PDI->DrawLine(P000, P010, Color, Chaos::Private::GetDepthPriority())
1153               Вызывает PDI->DrawLine(P000, P100, Color, Chaos::Private::GetDepthPriority())
1154               Вызывает PDI->DrawLine(P001, P011, Color, Chaos::Private::GetDepthPriority())
1155               Вызывает PDI->DrawLine(P001, P101, Color, Chaos::Private::GetDepthPriority())
1156               Вызывает PDI->DrawLine(P010, P011, Color, Chaos::Private::GetDepthPriority())
1157               Вызывает PDI->DrawLine(P010, P110, Color, Chaos::Private::GetDepthPriority())
1158               Вызывает PDI->DrawLine(P011, P111, Color, Chaos::Private::GetDepthPriority())
1159               Вызывает PDI->DrawLine(P100, P101, Color, Chaos::Private::GetDepthPriority())
1160               Вызывает PDI->DrawLine(P100, P110, Color, Chaos::Private::GetDepthPriority())
1161               Вызывает PDI->DrawLine(P101, P111, Color, Chaos::Private::GetDepthPriority())
1162               Вызывает PDI->DrawLine(P110, P111, Color, Chaos::Private::GetDepthPriority())
1170   Фрагмент с неоднозначным синтаксисом — else
1173 Вызывает DrawCoordinateSystem(PDI, Rotation, Position)
```

<a id="sym-111726"></a>

## Chaos::DrawMLLevelSet

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 1177 · function

```
void Chaos::DrawMLLevelSet(FPrimitiveDrawInterface * PDI,const FTransform & Transform,const FMaterialRenderProxy * MaterialRenderProxy,const FMLLevelSet & MLLevelSet)
```

AST с фрагментами · строки 1177–1287

```
1179 Ветка препроцессора — #if WITH_EDITOR
1180   Если (PDI && MaterialRenderProxy)
1183     Если (Private::DrawMLLevelSetFlag%2 == 1)
1185       Объявляет — TArray<FVector3f> Vertices;
1186       Объявляет — TArray<FIntVector> Tris;
1187       Вызывает MLLevelSet.GetZeroIsosurfaceGridCellFaces(Vertices, Tris)
1189       Объявляет — FDynamicMeshBuilder MeshBuilder(PDI->View->GetFeatureLevel());
1190       Перебор — for (const FVector3f& V : Vertices)
1192         Вызывает MeshBuilder.AddVertex(FDynamicMeshVertex(V))
1194       Перебор — for (const FIntVector& T : Tris)
1196         Вызывает MeshBuilder.AddTriangle(T[0], T[1], T[2])
1199       Вызывает MeshBuilder.Draw(PDI, Transform.ToMatrixWithScale(), MaterialRenderProxy, Chaos::Private::GetDepthPriority(), false, false)
1203     Если (Private::DrawMLLevelSetFlag == 2 || Private::DrawMLLevelSetFlag == 3)
1205       Объявляет — TArray<FVector> LocalGridCorners;
1206       Вызывает LocalGridCorners.SetNum(8)
1207       Объявляет — TUniformGrid<FReal, 3> MGrid = MLLevelSet.GetGrid();
1208       Объявляет — TArray<FVector> MinMaxCorners;
1209       Вызывает MinMaxCorners.SetNum(2)
1210       Записывает в MinMaxCorners[0] значение MGrid.MinCorner()
1211       Записывает в MinMaxCorners[1] значение MGrid.MaxCorner()
1213       Цикл — for (int32 i1 = 0; i1 < 2; i1++)
1215         Цикл — for (int32 i2 = 0; i2 < 2; i2++)
1217           Цикл — for (int32 i3 = 0; i3 < 2; i3++)
1219             Объявляет — int32 i = 4 * i1 + 2 * i2 + i3;
1220             Записывает в LocalGridCorners[i][0] значение MinMaxCorners[i1][0]
1221             Записывает в LocalGridCorners[i][1] значение MinMaxCorners[i2][1]
1222             Записывает в LocalGridCorners[i][2] значение MinMaxCorners[i3][2]
1227       Объявляет — const FVector P000 = Transform.TransformPosition(LocalGridCorners[0]);
1228       Объявляет — const FVector P001 = Transform.TransformPosition(LocalGridCorners[1]);
1229       Объявляет — const FVector P010 = Transform.TransformPosition(LocalGridCorners[2]);
1230       Объявляет — const FVector P011 = Transform.TransformPosition(LocalGridCorners[3]);
1231       Объявляет — const FVector P100 = Transform.TransformPosition(LocalGridCorners[4]);
1232       Объявляет — const FVector P101 = Transform.TransformPosition(LocalGridCorners[5]);
1233       Объявляет — const FVector P110 = Transform.TransformPosition(LocalGridCorners[6]);
1234       Объявляет — const FVector P111 = Transform.TransformPosition(LocalGridCorners[7]);
1236       Вызывает PDI->AddReserveLines(Chaos::Private::GetDepthPriority(), 12)
1237       Объявляет — const FColor& Color = FColor::Purple;
1238       Объявляет — const FColor& ColorZ = FColor::Blue;
1239       Объявляет — const FColor& ColorY = FColor::Green;
1240       Объявляет — const FColor& ColorX = FColor::Red;
1241       Вызывает PDI->DrawLine(P000, P001, ColorZ, Chaos::Private::GetDepthPriority())
1242       Вызывает PDI->DrawLine(P000, P010, ColorY, Chaos::Private::GetDepthPriority())
1243       Вызывает PDI->DrawLine(P000, P100, ColorX, Chaos::Private::GetDepthPriority())
1244       Вызывает PDI->DrawLine(P001, P011, Color, Chaos::Private::GetDepthPriority())
1245       Вызывает PDI->DrawLine(P001, P101, Color, Chaos::Private::GetDepthPriority())
1246       Вызывает PDI->DrawLine(P010, P011, Color, Chaos::Private::GetDepthPriority())
1247       Вызывает PDI->DrawLine(P010, P110, Color, Chaos::Private::GetDepthPriority())
1248       Вызывает PDI->DrawLine(P011, P111, Color, Chaos::Private::GetDepthPriority())
1249       Вызывает PDI->DrawLine(P100, P101, Color, Chaos::Private::GetDepthPriority())
1250       Вызывает PDI->DrawLine(P100, P110, Color, Chaos::Private::GetDepthPriority())
1251       Вызывает PDI->DrawLine(P101, P111, Color, Chaos::Private::GetDepthPriority())
1252       Вызывает PDI->DrawLine(P110, P111, Color, Chaos::Private::GetDepthPriority())
1256     Если (Private::DrawMLLevelSetFlag == 4 || Private::DrawMLLevelSetFlag == 5)
1258       Объявляет — FVector3f LocalGridCorner = MLLevelSet.GetTrainingGridMin();
1260       Объявляет — TArray<FVector3f> CornersXYZ;
1261       Вызывает CornersXYZ.SetNum(3)
1262       Цикл — for (int32 i = 0; i < 3; i++)
1264         Записывает в CornersXYZ[i] значение LocalGridCorner + MLLevelSet.GetTrainingGridVector(i)
1267       Объявляет — const FVector P000 = Transform.TransformPosition((FVector)LocalGridCorner);
1268       Объявляет — const FVector P001 = Transform.TransformPosition((FVector)CornersXYZ[2]);
1269       Объявляет — const FVector P010 = Transform.TransformPosition((FVector)CornersXYZ[1]);
1270       Объявляет — const FVector P100 = Transform.TransformPosition((FVector)CornersXYZ[0]);
1272       Вызывает PDI->AddReserveLines(Chaos::Private::GetDepthPriority(), 3)
1273       Объявляет — const FColor& Color = FColor::Purple;
1274       Объявляет — const FColor& ColorZ = FColor::Blue;
1275       Объявляет — const FColor& ColorY = FColor::Green;
1276       Объявляет — const FColor& ColorX = FColor::Red;
1277       Вызывает PDI->DrawLine(P000, P001, ColorZ, Chaos::Private::GetDepthPriority())
1278       Вызывает PDI->DrawLine(P000, P010, ColorY, Chaos::Private::GetDepthPriority())
1279       Вызывает PDI->DrawLine(P000, P100, ColorX, Chaos::Private::GetDepthPriority())
1282   Фрагмент с неоднозначным синтаксисом — else
1285 Вызывает DrawCoordinateSystem(PDI, Transform.GetRotation(), Transform.GetTranslation())
```

<a id="sym-111727"></a>

## Chaos::DrawSkinnedTriangleMesh

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 1289 · function

```
void Chaos::DrawSkinnedTriangleMesh(FPrimitiveDrawInterface * PDI,const FMaterialRenderProxy * MaterialRenderProxy,const FClothingSimulationSolver * Solver,const FLinearColor & Color,const FSkinnedTriangleMesh & Mesh)
```

AST с фрагментами · строки 1289–1326

```
1291 Ветка препроцессора — #if WITH_EDITOR
1292   Если (PDI && MaterialRenderProxy)
1294     Объявляет — const FColor ColorRGB = Color.ToFColorSRGB();
1295     Объявляет — FDynamicMeshBuilder MeshBuilder(PDI->View->GetFeatureLevel());
1296     Объявляет — const TArray<Softs::FSolverVec3>& Positions = Mesh.GetLocalPositions();
1297     Перебор — for (const Softs::FSolverVec3& Pos : Positions)
1299       Вызывает MeshBuilder.AddVertex(FDynamicMeshVertex(FVector3f(Pos), FVector2f(0.f), ColorRGB))
1301     Объявляет — const TArray<TVec3<int32>>& Elements = Mesh.GetTriangleMesh().GetElements();
1302     Перебор — for (const TVec3<int32>& Element : Elements)
1304       Вызывает MeshBuilder.AddTriangle(Element[0], Element[1], Element[2])
1307     Объявляет — const FMatrix LocalSimSpaceToWorld = GetLocalSpaceToWorld(*Solver);
1308     Вызывает MeshBuilder.Draw(PDI, LocalSimSpaceToWorld, MaterialRenderProxy, Chaos::Private::GetDepthPriority(), false, false)
1310   Фрагмент с неоднозначным синтаксисом — else
1313 Объявляет — const TArray<Softs::FSolverVec3>& Positions = Mesh.GetLocalPositions();
1314 Объявляет — const TArray<TVec3<int32>>& Elements = Mesh.GetTriangleMesh().GetElements();
1315 Перебор — for (const TVec3<int32>& Element : Elements)
1317   Объявляет — const FVector Pos0 = GetWorldPosition(*Solver, Positions[Element.X]);
1318   Объявляет — const FVector Pos1 = GetWorldPosition(*Solver, Positions[Element.Y]);
1319   Объявляет — const FVector Pos2 = GetWorldPosition(*Solver, Positions[Element.Z]);
1321   Вызывает DrawLine(PDI, Pos0, Pos1, Color)
1322   Вызывает DrawLine(PDI, Pos1, Pos2, Color)
1323   Вызывает DrawLine(PDI, Pos2, Pos0, Color)
```

<a id="sym-111728"></a>

## Chaos::FClothVisualizationNoGC::DrawBounds

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 1328 · function

```
void Chaos::FClothVisualizationNoGC::DrawBounds(const FDrawContext & Context) const
```

AST · строки 1328–1355

```
1330 Если (!Solver)
1332   Завершает вызов без значения
1336 Объявляет — const FBoxSphereBounds Bounds = Solver->CalculateBounds();
1339 Вызывает DrawBox(Context.PDI, FAABB3(-Bounds.BoxExtent, Bounds.BoxExtent), FQuat::Identity, Bounds.Origin, 1., FLinearColor(FColor::Purple))
1340 Вызывает DrawSphere(Context.PDI, FSphere(FVector::ZeroVector, Bounds.SphereRadius), FQuat::Identity, Bounds.Origin, 1., FLinearColor(FColor::Orange))
1343 Объявляет — static const FLinearColor Color = FLinearColor(FColor::Purple).Desaturate(0.5);
1344 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
1346   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
1347   Если (ParticleRangeId == INDEX_NONE)
1349     Переходит к следующей итерации — continue;
1352   Объявляет — const FAABB3 BoundingBox = Cloth->CalculateBoundingBox(Solver);
1353   Вызывает DrawBox(Context.PDI, BoundingBox, FQuat::Identity, FVector::ZeroVector, 1.f, Color)
```

<a id="sym-111729"></a>

## Chaos::FClothVisualizationNoGC::DrawGravity

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 1357 · function

```
void Chaos::FClothVisualizationNoGC::DrawGravity(const FDrawContext & Context) const
```

AST · строки 1357–1412

```
1359 Если (!Solver)
1361   Завершает вызов без значения
1365 Объявляет — constexpr FReal GravityVectorLengthMultiplier = 0.01;
1366 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
1368   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
1369   Если (ParticleRangeId == INDEX_NONE)
1371     Переходит к следующей итерации — continue;
1373   Объявляет — const FClothConstraints& ClothConstraints = Solver->GetClothConstraints(ParticleRangeId);
1374   Если (const Softs::FExternalForces* const ExternalForces = ClothConstraints.GetExternalForces().Get())
1376     Вызывает check(!Solver->IsLegacySolver())
1377     Если (ExternalForces->HasPerParticleGravity())
1379       Объявляет — const TSet<int32>* const DebugFilterSet = Context.Filter.VertexSet.IsEmpty() ? nullptr : Cloth->GetVertexSetByName(Solver, Context.Filter.VertexSet);
1380       Объявляет — const int32 GlobalParticleOffset = Solver->GetGlobalParticleOffset(ParticleRangeId);
1381       Объявляет — auto ShouldDrawParticle = [&Context, &DebugFilterSet, GlobalParticleOffset](int32 ParticleIndex) { return Private::ShouldDrawParticle(Context.Filter, DebugFilterSet, ParticleIndex, GlobalParticleOffset); };
1385       Объявляет — const TConstArrayView<Softs::FSolverVec3> Positions = Solver->GetParticleXsView(ParticleRangeId);
1386       Цикл — for (int32 ParticleIndex = 0; ParticleIndex < Positions.Num(); ++ParticleIndex)
1388         Если (ShouldDrawParticle(ParticleIndex))
1390           Объявляет — const FVector Pos0 = GetWorldPosition(*Solver, Positions[ParticleIndex]);
1391           Объявляет — const FVector Pos1 = Pos0 + GravityVectorLengthMultiplier * GetWorldVector(*Solver, ExternalForces->GetScaledGravity(ParticleIndex));
1392           Вызывает DrawArrow(Context.PDI, Pos0, Pos1, FLinearColor::Red)
1396     Иначе
1398       Объявляет — const FRigidTransform3& ReferenceSpaceTransform = Cloth->GetReferenceSpaceTransform();
1399       Объявляет — const FVector Pos0 = ReferenceSpaceTransform.GetLocation();
1400       Объявляет — const FVector Pos1 = Pos0 + GravityVectorLengthMultiplier * GetWorldVector(*Solver, ExternalForces->GetScaledGravity(0));
1401       Вызывает DrawArrow(Context.PDI, Pos0, Pos1, FLinearColor::Red)
1404   Иначе
1406     Объявляет — const FRigidTransform3& ReferenceSpaceTransform = Cloth->GetReferenceSpaceTransform();
1407     Объявляет — const FVector Pos0 = ReferenceSpaceTransform.GetLocation();
1408     Объявляет — const FVector Pos1 = Pos0 + GravityVectorLengthMultiplier * GetWorldVector(*Solver, Cloth->GetGravity(Solver));
1409     Вызывает DrawArrow(Context.PDI, Pos0, Pos1, FLinearColor::Red)
```

<a id="sym-111730"></a>

## Chaos::FClothVisualizationNoGC::DrawGravity::__anonc1e6f1900702

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 1382 · function

```
Chaos::FClothVisualizationNoGC::DrawGravity::__anonc1e6f1900702(int32 ParticleIndex)
```

Лямбда AST · строки 1382–1384

```
1381 Захват лямбды — [&Context, &DebugFilterSet, GlobalParticleOffset]
1383 Возвращает Private::ShouldDrawParticle(Context.Filter, DebugFilterSet, ParticleIndex, GlobalParticleOffset)
```

<a id="sym-111731"></a>

## Chaos::FClothVisualizationNoGC::DrawFictitiousAngularForces

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 1415 · function

```
void Chaos::FClothVisualizationNoGC::DrawFictitiousAngularForces(const FDrawContext & Context) const
```

AST · строки 1415–1459

```
1417 Если (!Solver)
1419   Завершает вызов без значения
1422 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
1424   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
1425   Если (ParticleRangeId == INDEX_NONE)
1427     Переходит к следующей итерации — continue;
1429   Объявляет — const FClothConstraints& ClothConstraints = Solver->GetClothConstraints(ParticleRangeId);
1430   Если (const Softs::FExternalForces* const ExternalForces = ClothConstraints.GetExternalForces().Get())
1432     Вызывает check(!Solver->IsLegacySolver())
1434     Объявляет — const TSet<int32>* const DebugFilterSet = Context.Filter.VertexSet.IsEmpty() ? nullptr : Cloth->GetVertexSetByName(Solver, Context.Filter.VertexSet);
1435     Объявляет — const int32 GlobalParticleOffset = Solver->GetGlobalParticleOffset(ParticleRangeId);
1436     Объявляет — auto ShouldDrawParticle = [&Context, DebugFilterSet, GlobalParticleOffset](const int32 Index) { return Private::ShouldDrawParticle(Context.Filter, DebugFilterSet, Index, GlobalParticleOffset); };
1441     Объявляет — const TConstArrayView<Softs::FSolverVec3> Positions = Solver->GetParticleXsView(ParticleRangeId);
1442     Объявляет — const Softs::FSolverVec3& FictitousAngularVelocity = ExternalForces->GetFictitiousAngularVelocity();
1443     Объявляет — const Softs::FSolverVec3& ReferenceSpaceLocation = ExternalForces->GetReferenceSpaceLocation();
1445     Цикл — for (int32 ParticleIndex = 0; ParticleIndex < Positions.Num(); ++ParticleIndex)
1447       Если (ShouldDrawParticle(ParticleIndex))
1449         Объявляет — const FVector Pos0 = GetWorldPosition(*Solver, Positions[ParticleIndex]);
1450         Объявляет — const Softs::FSolverVec3 CentrifugalAccel = -Softs::FSolverVec3::CrossProduct(FictitousAngularVelocity, Softs::FSolverVec3::CrossProduct(FictitousAngularVelocity, Positions[ParticleIndex] - ReferenceSpaceLocation));
1452         Объявляет — const FVector Pos1 = Pos0 + GetWorldVector(*Solver, CentrifugalAccel);
1453         Вызывает DrawLine(Context.PDI, Pos0, Pos1, FLinearColor::Red)
```

<a id="sym-111732"></a>

## Chaos::FClothVisualizationNoGC::DrawFictitiousAngularForces::__anonc1e6f1900802

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 1437 · function

```
Chaos::FClothVisualizationNoGC::DrawFictitiousAngularForces::__anonc1e6f1900802(const int32 Index)
```

Лямбда AST · строки 1437–1439

```
1436 Захват лямбды — [&Context, DebugFilterSet, GlobalParticleOffset]
1438 Возвращает Private::ShouldDrawParticle(Context.Filter, DebugFilterSet, Index, GlobalParticleOffset)
```

<a id="sym-111733"></a>

## Chaos::FClothVisualizationNoGC::DrawPhysMeshWired

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 1461 · function

```
void Chaos::FClothVisualizationNoGC::DrawPhysMeshWired(const FDrawContext & Context) const
```

AST · строки 1461–1511

```
1463 Если (!Solver)
1465   Завершает вызов без значения
1468 Объявляет — static const FLinearColor DynamicColor = FColor::White;
1469 Объявляет — static const FLinearColor KinematicColor = FColor::Purple;
1471 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
1473   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
1474   Если (ParticleRangeId == INDEX_NONE)
1476     Переходит к следующей итерации — continue;
1479   Объявляет — const int32 Offset = Solver->IsLegacySolver() ? ParticleRangeId : 0;
1480   Объявляет — const TSet<int32>* const DebugFilterSet = Context.Filter.VertexSet.IsEmpty() ? nullptr : Cloth->GetVertexSetByName(Solver, Context.Filter.VertexSet);
1481   Объявляет — const int32 GlobalParticleOffset = Solver->GetGlobalParticleOffset(ParticleRangeId);
1482   Объявляет — auto ShouldDrawElement = [&Context, DebugFilterSet, GlobalParticleOffset, Offset](const TVec3<int32>& Element) { return Private::ShouldDrawElement(Context.Filter, DebugFilterSet, Element, GlobalParticleOffset - Offset, -Offset); };
1486   Объявляет — const TConstArrayView<TVec3<int32>> Elements = Cloth->GetTriangleMesh(Solver).GetElements();
1487   Объявляет — const TConstArrayView<Softs::FSolverVec3> Positions = Cloth->GetParticlePositions(Solver);
1488   Объявляет — const TConstArrayView<Softs::FSolverReal> InvMasses = Cloth->GetParticleInvMasses(Solver);
1489   Вызывает check(InvMasses.Num() == Positions.Num())
1491   Цикл — for (int32 ElementIndex = 0; ElementIndex < Elements.Num(); ++ElementIndex)
1493     Объявляет — const TVec3<int32>& Element = Elements[ElementIndex];
1495     Если (ShouldDrawElement(Element))
1497       Объявляет — const FVector Pos0 = GetWorldPosition(*Solver, Positions[Element.X - Offset]);
1498       Объявляет — const FVector Pos1 = GetWorldPosition(*Solver, Positions[Element.Y - Offset]);
1499       Объявляет — const FVector Pos2 = GetWorldPosition(*Solver, Positions[Element.Z - Offset]);
1501       Объявляет — const bool bIsKinematic0 = (InvMasses[Element.X - Offset] == (Softs::FSolverReal)0.);
1502       Объявляет — const bool bIsKinematic1 = (InvMasses[Element.Y - Offset] == (Softs::FSolverReal)0.);
1503       Объявляет — const bool bIsKinematic2 = (InvMasses[Element.Z - Offset] == (Softs::FSolverReal)0.);
1505       Вызывает DrawLine(Context.PDI, Pos0, Pos1, bIsKinematic0 && bIsKinematic1 ? KinematicColor : DynamicColor)
1506       Вызывает DrawLine(Context.PDI, Pos1, Pos2, bIsKinematic1 && bIsKinematic2 ? KinematicColor : DynamicColor)
1507       Вызывает DrawLine(Context.PDI, Pos2, Pos0, bIsKinematic2 && bIsKinematic0 ? KinematicColor : DynamicColor)
```

<a id="sym-111734"></a>

## Chaos::FClothVisualizationNoGC::DrawPhysMeshWired::__anonc1e6f1900902

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 1483 · function

```
Chaos::FClothVisualizationNoGC::DrawPhysMeshWired::__anonc1e6f1900902(const TVec3<int32>& Element)
```

Лямбда AST · строки 1483–1485

```
1482 Захват лямбды — [&Context, DebugFilterSet, GlobalParticleOffset, Offset]
1484 Возвращает Private::ShouldDrawElement(Context.Filter, DebugFilterSet, Element, GlobalParticleOffset - Offset, -Offset)
```

<a id="sym-111735"></a>

## Chaos::FClothVisualizationNoGC::DrawAnimMeshWired

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 1513 · function

```
void Chaos::FClothVisualizationNoGC::DrawAnimMeshWired(const FDrawContext & Context) const
```

AST · строки 1513–1558

```
1515 Если (!Solver)
1517   Завершает вызов без значения
1520 Объявляет — static const FLinearColor KinematicColor = FColor::Purple;
1522 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
1524   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
1525   Если (ParticleRangeId == INDEX_NONE)
1527     Переходит к следующей итерации — continue;
1530   Объявляет — const int32 Offset = Solver->IsLegacySolver() ? ParticleRangeId : 0;
1531   Объявляет — const TSet<int32>* const DebugFilterSet = Context.Filter.VertexSet.IsEmpty() ? nullptr : Cloth->GetVertexSetByName(Solver, Context.Filter.VertexSet);
1532   Объявляет — const int32 GlobalParticleOffset = Solver->GetGlobalParticleOffset(ParticleRangeId);
1533   Объявляет — auto ShouldDrawElement = [&Context, DebugFilterSet, GlobalParticleOffset, Offset](const TVec3<int32>& Element) { return Private::ShouldDrawElement(Context.Filter, DebugFilterSet, Element, GlobalParticleOffset - Offset, -Offset); };
1538   Объявляет — const TConstArrayView<TVec3<int32>> Elements = Cloth->GetTriangleMesh(Solver).GetElements();
1539   Объявляет — const TConstArrayView<Softs::FSolverVec3> Positions = Cloth->GetAnimationPositions(Solver);
1541   Цикл — for (int32 ElementIndex = 0; ElementIndex < Elements.Num(); ++ElementIndex)
1543     Объявляет — const TVec3<int32>& Element = Elements[ElementIndex];
1545     Если (ShouldDrawElement(Element))
1548       Объявляет — const FVector Pos0 = GetWorldPosition(*Solver, Positions[Element.X - Offset]);
1549       Объявляет — const FVector Pos1 = GetWorldPosition(*Solver, Positions[Element.Y - Offset]);
1550       Объявляет — const FVector Pos2 = GetWorldPosition(*Solver, Positions[Element.Z - Offset]);
1552       Вызывает DrawLine(Context.PDI, Pos0, Pos1, KinematicColor)
1553       Вызывает DrawLine(Context.PDI, Pos1, Pos2, KinematicColor)
1554       Вызывает DrawLine(Context.PDI, Pos2, Pos0, KinematicColor)
```

<a id="sym-111736"></a>

## Chaos::FClothVisualizationNoGC::DrawAnimMeshWired::__anonc1e6f1900a02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 1534 · function

```
Chaos::FClothVisualizationNoGC::DrawAnimMeshWired::__anonc1e6f1900a02(const TVec3<int32>& Element)
```

Лямбда AST · строки 1534–1536

```
1533 Захват лямбды — [&Context, DebugFilterSet, GlobalParticleOffset, Offset]
1535 Возвращает Private::ShouldDrawElement(Context.Filter, DebugFilterSet, Element, GlobalParticleOffset - Offset, -Offset)
```

<a id="sym-111737"></a>

## Chaos::FClothVisualizationNoGC::DrawAccessoryMesh

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 1560 · function

```
void Chaos::FClothVisualizationNoGC::DrawAccessoryMesh(const FDrawContext & Context,const FName & AccessoryMeshName) const
```

AST · строки 1560–1609

```
1562 Если (!Solver)
1564   Завершает вызов без значения
1567 Объявляет — static const FLinearColor AccessoryColor = FColor::Turquoise;
1569 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
1571   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
1572   Если (ParticleRangeId == INDEX_NONE)
1574     Переходит к следующей итерации — continue;
1576   Если (!Cloth->AccessoryMeshExists(Solver, AccessoryMeshName))
1578     Переходит к следующей итерации — continue;
1582   Объявляет — const int32 Offset = Solver->IsLegacySolver() ? ParticleRangeId : 0;
1583   Объявляет — const TSet<int32>* const DebugFilterSet = Context.Filter.VertexSet.IsEmpty() ? nullptr : Cloth->GetVertexSetByName(Solver, Context.Filter.VertexSet);
1584   Объявляет — const int32 GlobalParticleOffset = Solver->GetGlobalParticleOffset(ParticleRangeId);
1585   Объявляет — auto ShouldDrawElement = [&Context, &DebugFilterSet, GlobalParticleOffset, Offset](const TVec3<int32>& Element) { return Private::ShouldDrawElement(Context.Filter, DebugFilterSet, Element, GlobalParticleOffset - Offset, -Offset); };
1590   Объявляет — const TConstArrayView<TVec3<int32>> Elements = Cloth->GetTriangleMesh(Solver).GetElements();
1591   Объявляет — const TConstArrayView<Softs::FSolverVec3> Positions = Cloth->GetAccessoryMeshPositions(Solver, AccessoryMeshName);
1593   Цикл — for (int32 ElementIndex = 0; ElementIndex < Elements.Num(); ++ElementIndex)
1595     Объявляет — const TVec3<int32>& Element = Elements[ElementIndex];
1596     Если (ShouldDrawElement(Element))
1599       Объявляет — const FVector Pos0 = GetWorldPosition(*Solver, Positions[Element.X - Offset]);
1600       Объявляет — const FVector Pos1 = GetWorldPosition(*Solver, Positions[Element.Y - Offset]);
1601       Объявляет — const FVector Pos2 = GetWorldPosition(*Solver, Positions[Element.Z - Offset]);
1603       Вызывает DrawLine(Context.PDI, Pos0, Pos1, AccessoryColor)
1604       Вызывает DrawLine(Context.PDI, Pos1, Pos2, AccessoryColor)
1605       Вызывает DrawLine(Context.PDI, Pos2, Pos0, AccessoryColor)
```

<a id="sym-111738"></a>

## Chaos::FClothVisualizationNoGC::DrawAccessoryMesh::__anonc1e6f1900b02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 1586 · function

```
Chaos::FClothVisualizationNoGC::DrawAccessoryMesh::__anonc1e6f1900b02(const TVec3<int32>& Element)
```

Лямбда AST · строки 1586–1588

```
1585 Захват лямбды — [&Context, &DebugFilterSet, GlobalParticleOffset, Offset]
1587 Возвращает Private::ShouldDrawElement(Context.Filter, DebugFilterSet, Element, GlobalParticleOffset - Offset, -Offset)
```

<a id="sym-111739"></a>

## Chaos::FClothVisualizationNoGC::DrawAccessoryMeshNormals

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 1612 · function

```
void Chaos::FClothVisualizationNoGC::DrawAccessoryMeshNormals(const FDrawContext & Context,const FName & AccessoryMeshName,const FReal NormalLength) const
```

AST · строки 1612–1654

```
1614 Если (!Solver)
1616   Завершает вызов без значения
1619 Объявляет — static const FLinearColor AccessoryColor = FColor::Turquoise;
1621 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
1623   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
1624   Если (ParticleRangeId == INDEX_NONE)
1626     Переходит к следующей итерации — continue;
1628   Если (!Cloth->AccessoryMeshExists(Solver, AccessoryMeshName))
1630     Переходит к следующей итерации — continue;
1633   Объявляет — const TConstArrayView<Softs::FSolverVec3> Positions = Cloth->GetAccessoryMeshPositions(Solver, AccessoryMeshName);
1634   Объявляет — const TConstArrayView<Softs::FSolverVec3> Normals = Cloth->GetAccessoryMeshNormals(Solver, AccessoryMeshName);
1635   Объявляет — const TSet<int32>* const DebugFilterSet = Context.Filter.VertexSet.IsEmpty() ? nullptr : Cloth->GetVertexSetByName(Solver, Context.Filter.VertexSet);
1636   Объявляет — const int32 Offset = Solver->GetGlobalParticleOffset(ParticleRangeId);
1637   Объявляет — auto ShouldDrawParticle = [&Context, DebugFilterSet, Offset](const int32 Index) { return Private::ShouldDrawParticle(Context.Filter, DebugFilterSet, Index, Offset); };
1641   Вызывает check(Normals.Num() == Positions.Num())
1643   Цикл — for (int32 Index = 0; Index < Positions.Num(); ++Index)
1645     Если (ShouldDrawParticle(Index))
1647       Объявляет — const FVector Pos0 = GetWorldPosition(*Solver, Positions[Index]);
1648       Объявляет — const FVector Pos1 = Pos0 + GetWorldVector(*Solver, Normals[Index]) * NormalLength;
1650       Вызывает DrawLine(Context.PDI, Pos0, Pos1, AccessoryColor)
```

<a id="sym-111740"></a>

## Chaos::FClothVisualizationNoGC::DrawAccessoryMeshNormals::__anonc1e6f1900c02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 1638 · function

```
Chaos::FClothVisualizationNoGC::DrawAccessoryMeshNormals::__anonc1e6f1900c02(const int32 Index)
```

Лямбда AST · строки 1638–1640

```
1637 Захват лямбды — [&Context, DebugFilterSet, Offset]
1639 Возвращает Private::ShouldDrawParticle(Context.Filter, DebugFilterSet, Index, Offset)
```

<a id="sym-111741"></a>

## Chaos::FClothVisualizationNoGC::DrawOpenEdges

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 1656 · function

```
void Chaos::FClothVisualizationNoGC::DrawOpenEdges(const FDrawContext & Context) const
```

AST · строки 1656–1729

```
1658 Объявляет — auto MakeSortedUintVector2 = [](uint32 Index0, uint32 Index1) -> FUintVector2 { return Index0 < Index1 ? FUintVector2(Index0, Index1) : FUintVector2(Index1, Index0); };
1663 Объявляет — auto BuildEdgeMap = [&MakeSortedUintVector2](const TConstArrayView<TVec3<int32>>& Elements, TMap<FUintVector2, TArray<uint32>>& OutEdgeToTrianglesMap) { OutEdgeToTrianglesMap.Empty(Elements.Num() * 2); // Rough estimate for the number of edges for (int32 ElementIndex = 0; ElementIndex < Elements.Num(); ++ElementIndex) { const TVec3<int32>& Element = Elements[ElementIndex]; const uint32 Index0 = Element[0]; const uint32 Index1 = Element[1]; const uint32 Index2 = Element[2]; const FUintVector2 Edge0 = MakeSortedUintVector2(Index0, Index1); const FUintVector2 Edge1 = MakeSortedUintVector2(Index1, Index2); const FUintVector2 Edge2 = MakeSortedUintVector2(Index2, Index0); OutEdgeToTrianglesMap.FindOrAdd(Edge0).Add(ElementIndex); OutEdgeToTrianglesMap.FindOrAdd(Edge1).Add(ElementIndex); OutEdgeToTrianglesMap.FindOrAdd(Edge2).Add(ElementIndex); } };
1684 Если (!Solver)
1686   Завершает вызов без значения
1689 Объявляет — static const FLinearColor OpenedEdgeColor = FColor::Emerald;
1690 Объявляет — static const FLinearColor ClosedEdgeColor = FColor::White;
1692 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
1694   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
1695   Если (ParticleRangeId == INDEX_NONE)
1697     Переходит к следующей итерации — continue;
1700   Объявляет — const int32 Offset = Solver->IsLegacySolver() ? ParticleRangeId : 0;
1701   Объявляет — const TSet<int32>* const DebugFilterSet = Context.Filter.VertexSet.IsEmpty() ? nullptr : Cloth->GetVertexSetByName(Solver, Context.Filter.VertexSet);
1702   Объявляет — const int32 GlobalParticleOffset = Solver->GetGlobalParticleOffset(ParticleRangeId);
1703   Объявляет — auto ShouldDrawEdge = [&Context, DebugFilterSet, GlobalParticleOffset, Offset](const FUintVector2& Edge) { return Private::ShouldDrawEdge(Context.Filter, DebugFilterSet, Edge, GlobalParticleOffset - Offset, -Offset); };
1708   Объявляет — const TConstArrayView<TVec3<int32>> Elements = Cloth->GetTriangleMesh(Solver).GetElements();
1709   Объявляет — const TConstArrayView<Softs::FSolverVec3> Positions = Cloth->GetAnimationPositions(Solver);
1711   Объявляет — TMap<FUintVector2, TArray<uint32>> EdgeToTrianglesMap;
1712   Вызывает BuildEdgeMap(Elements, EdgeToTrianglesMap)
1714   Перебор — for (const TPair<FUintVector2, TArray<uint32>>& EdgeToTriangles : EdgeToTrianglesMap)
1716     Объявляет — const FUintVector2& Edge = EdgeToTriangles.Key;
1717     Если (ShouldDrawEdge(Edge))
1719       Объявляет — const TArray<uint32>& Triangles = EdgeToTriangles.Value;
1721       Объявляет — const FVector Pos0 = GetWorldPosition(*Solver, Positions[Edge[0] - Offset]);
1722       Объявляет — const FVector Pos1 = GetWorldPosition(*Solver, Positions[Edge[1] - Offset]);
1723       Объявляет — const FLinearColor& Color = (Triangles.Num() > 1) ? ClosedEdgeColor : OpenedEdgeColor;
1725       Вызывает DrawLine(Context.PDI, Pos0, Pos1, Color)
```

<a id="sym-111742"></a>

## Chaos::FClothVisualizationNoGC::DrawOpenEdges::__anonc1e6f1900d02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 1659 · function

```
FUintVector2 Chaos::FClothVisualizationNoGC::DrawOpenEdges::__anonc1e6f1900d02(uint32 Index0, uint32 Index1)
```

Лямбда AST · строки 1659–1661

```
1658 Захват лямбды — []
1660 Возвращает Index0 < Index1 ? FUintVector2(Index0, Index1) : FUintVector2(Index1, Index0)
```

<a id="sym-111743"></a>

## Chaos::FClothVisualizationNoGC::DrawOpenEdges::__anonc1e6f1900e02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 1664 · function

```
Chaos::FClothVisualizationNoGC::DrawOpenEdges::__anonc1e6f1900e02(const TConstArrayView<TVec3<int32>>& Elements, TMap<FUintVector2, TArray<uint32>>& OutEdgeToTrianglesMap)
```

Лямбда AST · строки 1664–1682

```
1663 Захват лямбды — [&MakeSortedUintVector2]
1665 Вызывает OutEdgeToTrianglesMap.Empty(Elements.Num() * 2)
1667 Цикл — for (int32 ElementIndex = 0; ElementIndex < Elements.Num(); ++ElementIndex)
1669   Объявляет — const TVec3<int32>& Element = Elements[ElementIndex];
1670   Объявляет — const uint32 Index0 = Element[0];
1671   Объявляет — const uint32 Index1 = Element[1];
1672   Объявляет — const uint32 Index2 = Element[2];
1674   Объявляет — const FUintVector2 Edge0 = MakeSortedUintVector2(Index0, Index1);
1675   Объявляет — const FUintVector2 Edge1 = MakeSortedUintVector2(Index1, Index2);
1676   Объявляет — const FUintVector2 Edge2 = MakeSortedUintVector2(Index2, Index0);
1678   Вызывает OutEdgeToTrianglesMap.FindOrAdd(Edge0).Add(ElementIndex)
1679   Вызывает OutEdgeToTrianglesMap.FindOrAdd(Edge1).Add(ElementIndex)
1680   Вызывает OutEdgeToTrianglesMap.FindOrAdd(Edge2).Add(ElementIndex)
```

<a id="sym-111744"></a>

## Chaos::FClothVisualizationNoGC::DrawOpenEdges::__anonc1e6f1900f02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 1704 · function

```
Chaos::FClothVisualizationNoGC::DrawOpenEdges::__anonc1e6f1900f02(const FUintVector2& Edge)
```

Лямбда AST · строки 1704–1706

```
1703 Захват лямбды — [&Context, DebugFilterSet, GlobalParticleOffset, Offset]
1705 Возвращает Private::ShouldDrawEdge(Context.Filter, DebugFilterSet, Edge, GlobalParticleOffset - Offset, -Offset)
```

<a id="sym-111745"></a>

## Chaos::FClothVisualizationNoGC::DrawAnimNormals

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 1731 · function

```
void Chaos::FClothVisualizationNoGC::DrawAnimNormals(const FDrawContext & Context,const FReal Length) const
```

AST · строки 1731–1769

```
1733 Если (!Solver)
1735   Завершает вызов без значения
1738 Объявляет — static const FLinearColor KinematicColor = FColor::Magenta;
1740 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
1742   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
1743   Если (ParticleRangeId == INDEX_NONE)
1745     Переходит к следующей итерации — continue;
1748   Объявляет — const TSet<int32>* const DebugFilterSet = Context.Filter.VertexSet.IsEmpty() ? nullptr : Cloth->GetVertexSetByName(Solver, Context.Filter.VertexSet);
1749   Объявляет — const int32 GlobalParticleOffset = Solver->GetGlobalParticleOffset(ParticleRangeId);
1750   Объявляет — auto ShouldDrawParticle = [&Context, DebugFilterSet, GlobalParticleOffset](const int32 Index) { return Private::ShouldDrawParticle(Context.Filter, DebugFilterSet, Index, GlobalParticleOffset); };
1754   Объявляет — const TConstArrayView<Softs::FSolverVec3> Positions = Cloth->GetAnimationPositions(Solver);
1755   Объявляет — const TConstArrayView<Softs::FSolverVec3> Normals = Cloth->GetAnimationNormals(Solver);
1756   Вызывает check(Normals.Num() == Positions.Num())
1758   Цикл — for (int32 Index = 0; Index < Positions.Num(); ++Index)
1760     Если (ShouldDrawParticle(Index))
1762       Объявляет — const FVector Pos0 = GetWorldPosition(*Solver, Positions[Index]);
1763       Объявляет — const FVector Pos1 = Pos0 + GetWorldVector(*Solver, Normals[Index]) * Length;
1765       Вызывает DrawLine(Context.PDI, Pos0, Pos1, KinematicColor)
```

<a id="sym-111746"></a>

## Chaos::FClothVisualizationNoGC::DrawAnimNormals::__anonc1e6f1901002

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 1751 · function

```
Chaos::FClothVisualizationNoGC::DrawAnimNormals::__anonc1e6f1901002(const int32 Index)
```

Лямбда AST · строки 1751–1753

```
1750 Захват лямбды — [&Context, DebugFilterSet, GlobalParticleOffset]
1752 Возвращает Private::ShouldDrawParticle(Context.Filter, DebugFilterSet, Index, GlobalParticleOffset)
```

<a id="sym-111747"></a>

## Chaos::FClothVisualizationNoGC::DrawAnimVelocities

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 1771 · function

```
void Chaos::FClothVisualizationNoGC::DrawAnimVelocities(const FDrawContext & Context) const
```

AST · строки 1771–1831

```
1773 Если (!Solver)
1775   Завершает вызов без значения
1778 Объявляет — static const FLinearColor KinematicColor = FLinearColor::Black;
1779 Объявляет — static const FLinearColor KinematicMeshColor = (FLinearColor::Black + FLinearColor(FColor::Purple)) * .5;
1781 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
1783   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
1784   Если (ParticleRangeId == INDEX_NONE)
1786     Переходит к следующей итерации — continue;
1789   Объявляет — const TSet<int32>* const DebugFilterSet = Context.Filter.VertexSet.IsEmpty() ? nullptr : Cloth->GetVertexSetByName(Solver, Context.Filter.VertexSet);
1790   Объявляет — const int32 GlobalParticleOffset = Solver->GetGlobalParticleOffset(ParticleRangeId);
1791   Объявляет — auto ShouldDrawParticle = [&Context, &DebugFilterSet, GlobalParticleOffset](const int32 Index) { return Private::ShouldDrawParticle(Context.Filter, DebugFilterSet, Index, GlobalParticleOffset); };
1795   Объявляет — const TConstArrayView<Softs::FSolverVec3> Positions = Cloth->GetAnimationPositions(Solver);
1796   Объявляет — const TConstArrayView<Softs::FSolverVec3> OldPositions = Cloth->GetOldAnimationPositions(Solver);
1797   Вызывает checkSlow(OldPositions.Num() == Positions.Num())
1799   Цикл — for (int32 Index = 0; Index < Positions.Num(); ++Index)
1801     Если (ShouldDrawParticle(Index))
1803       Объявляет — const FVector Pos0 = GetWorldPosition(*Solver, Positions[Index]);
1804       Объявляет — const FVector Pos1 = GetWorldPosition(*Solver, OldPositions[Index]);
1805       Вызывает DrawLine(Context.PDI, Pos0, Pos1, KinematicColor)
1809   Объявляет — const int32 Offset = Solver->IsLegacySolver() ? ParticleRangeId : 0;
1810   Объявляет — auto ShouldDrawElement = [&Context, DebugFilterSet, GlobalParticleOffset, Offset](const TVec3<int32>& Element) { return Private::ShouldDrawElement(Context.Filter, DebugFilterSet, Element, GlobalParticleOffset - Offset, -Offset); };
1814   Объявляет — const TConstArrayView<TVec3<int32>> Elements = Cloth->GetTriangleMesh(Solver).GetElements();
1815   Цикл — for (int32 ElementIndex = 0; ElementIndex < Elements.Num(); ++ElementIndex)
1817     Объявляет — const TVec3<int32>& Element = Elements[ElementIndex];
1818     Если (ShouldDrawElement(Element))
1821       Объявляет — const FVector Pos0 = GetWorldPosition(*Solver, OldPositions[Element.X - Offset]);
1822       Объявляет — const FVector Pos1 = GetWorldPosition(*Solver, OldPositions[Element.Y - Offset]);
1823       Объявляет — const FVector Pos2 = GetWorldPosition(*Solver, OldPositions[Element.Z - Offset]);
1825       Вызывает DrawLine(Context.PDI, Pos0, Pos1, KinematicMeshColor)
1826       Вызывает DrawLine(Context.PDI, Pos1, Pos2, KinematicMeshColor)
1827       Вызывает DrawLine(Context.PDI, Pos2, Pos0, KinematicMeshColor)
```

<a id="sym-111748"></a>

## Chaos::FClothVisualizationNoGC::DrawAnimVelocities::__anonc1e6f1901102

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 1792 · function

```
Chaos::FClothVisualizationNoGC::DrawAnimVelocities::__anonc1e6f1901102(const int32 Index)
```

Лямбда AST · строки 1792–1794

```
1791 Захват лямбды — [&Context, &DebugFilterSet, GlobalParticleOffset]
1793 Возвращает Private::ShouldDrawParticle(Context.Filter, DebugFilterSet, Index, GlobalParticleOffset)
```

<a id="sym-111749"></a>

## Chaos::FClothVisualizationNoGC::DrawAnimVelocities::__anonc1e6f1901202

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 1811 · function

```
Chaos::FClothVisualizationNoGC::DrawAnimVelocities::__anonc1e6f1901202(const TVec3<int32>& Element)
```

Лямбда AST · строки 1811–1813

```
1810 Захват лямбды — [&Context, DebugFilterSet, GlobalParticleOffset, Offset]
1812 Возвращает Private::ShouldDrawElement(Context.Filter, DebugFilterSet, Element, GlobalParticleOffset - Offset, -Offset)
```

<a id="sym-111750"></a>

## Chaos::FClothVisualizationNoGC::DrawPointNormals

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 1833 · function

```
void Chaos::FClothVisualizationNoGC::DrawPointNormals(const FDrawContext & Context,const FReal NormalLength) const
```

AST · строки 1833–1875

```
1835 Если (!Solver)
1837   Завершает вызов без значения
1840 Объявляет — static const FLinearColor DynamicColor = FColor::White;
1841 Объявляет — static const FLinearColor KinematicColor = FColor::Purple;
1843 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
1845   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
1846   Если (ParticleRangeId == INDEX_NONE)
1848     Переходит к следующей итерации — continue;
1851   Объявляет — const TConstArrayView<Softs::FSolverVec3> Positions = Cloth->GetParticlePositions(Solver);
1852   Объявляет — const TConstArrayView<Softs::FSolverVec3> Normals = Cloth->GetParticleNormals(Solver);
1853   Объявляет — const TConstArrayView<Softs::FSolverReal> InvMasses = Cloth->GetParticleInvMasses(Solver);
1854   Объявляет — const TSet<int32>* const DebugFilterSet = Context.Filter.VertexSet.IsEmpty() ? nullptr : Cloth->GetVertexSetByName(Solver, Context.Filter.VertexSet);
1855   Объявляет — const int32 Offset = Solver->GetGlobalParticleOffset(ParticleRangeId);
1856   Объявляет — auto ShouldDrawParticle = [&Context, DebugFilterSet, Offset](const int32 Index) { return Private::ShouldDrawParticle(Context.Filter, DebugFilterSet, Index, Offset); };
1860   Вызывает check(Normals.Num() == Positions.Num())
1861   Вызывает check(InvMasses.Num() == Positions.Num())
1863   Цикл — for (int32 Index = 0; Index < Positions.Num(); ++Index)
1865     Если (ShouldDrawParticle(Index))
1867       Объявляет — const bool bIsKinematic = (InvMasses[Index] == (Softs::FSolverReal)0.);
1868       Объявляет — const FVector Pos0 = GetWorldPosition(*Solver, Positions[Index]);
1869       Объявляет — const FVector Pos1 = Pos0 + GetWorldVector(*Solver, Normals[Index]) * NormalLength;
1871       Вызывает DrawLine(Context.PDI, Pos0, Pos1, bIsKinematic ? KinematicColor : DynamicColor)
```

<a id="sym-111751"></a>

## Chaos::FClothVisualizationNoGC::DrawPointNormals::__anonc1e6f1901302

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 1857 · function

```
Chaos::FClothVisualizationNoGC::DrawPointNormals::__anonc1e6f1901302(const int32 Index)
```

Лямбда AST · строки 1857–1859

```
1856 Захват лямбды — [&Context, DebugFilterSet, Offset]
1858 Возвращает Private::ShouldDrawParticle(Context.Filter, DebugFilterSet, Index, Offset)
```

<a id="sym-111752"></a>

## Chaos::FClothVisualizationNoGC::DrawPointVelocities

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 1877 · function

```
void Chaos::FClothVisualizationNoGC::DrawPointVelocities(const FDrawContext & Context) const
```

AST · строки 1877–1919

```
1879 Если (!Solver)
1881   Завершает вызов без значения
1884 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
1886   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
1887   Если (ParticleRangeId == INDEX_NONE)
1889     Переходит к следующей итерации — continue;
1892   Объявляет — const TConstArrayView<Softs::FSolverVec3> Positions = Cloth->GetParticlePositions(Solver);
1893   Объявляет — const TConstArrayView<Softs::FSolverVec3> Velocities = Cloth->GetParticleVelocities(Solver);
1894   Объявляет — const TSet<int32>* const DebugFilterSet = Context.Filter.VertexSet.IsEmpty() ? nullptr : Cloth->GetVertexSetByName(Solver, Context.Filter.VertexSet);
1895   Объявляет — const int32 Offset = Solver->GetGlobalParticleOffset(ParticleRangeId);
1896   Объявляет — auto ShouldDrawParticle = [&Context, DebugFilterSet, Offset](const int32 Index) { return Private::ShouldDrawParticle(Context.Filter, DebugFilterSet, Index, Offset); };
1900   Вызывает check(Velocities.Num() == Positions.Num())
1902   Объявляет — const TConstArrayView<Softs::FSolverReal> InvMasses = Cloth->GetParticleInvMasses(Solver);
1903   Вызывает check(InvMasses.Num() == Positions.Num())
1905   Цикл — for (int32 Index = 0; Index < Positions.Num(); ++Index)
1907     Если (ShouldDrawParticle(Index))
1909       Объявляет — constexpr FReal DefaultFPS = (FReal)60.;
1910       Объявляет — const bool bIsKinematic = (InvMasses[Index] == 0.f);
1912       Объявляет — const FVec3 Pos0 = GetWorldPosition(*Solver, Positions[Index]);
1913       Объявляет — const FVec3 Pos1 = Pos0 + GetWorldVector(*Solver, Velocities[Index]) / DefaultFPS;
1915       Вызывает DrawLine(Context.PDI, Pos0, Pos1, bIsKinematic ? FLinearColor::Black : FLinearColor::Yellow)
```

<a id="sym-111753"></a>

## Chaos::FClothVisualizationNoGC::DrawPointVelocities::__anonc1e6f1901402

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 1897 · function

```
Chaos::FClothVisualizationNoGC::DrawPointVelocities::__anonc1e6f1901402(const int32 Index)
```

Лямбда AST · строки 1897–1899

```
1896 Захват лямбды — [&Context, DebugFilterSet, Offset]
1898 Возвращает Private::ShouldDrawParticle(Context.Filter, DebugFilterSet, Index, Offset)
```

<a id="sym-111754"></a>

## Chaos::FClothVisualizationNoGC::DrawCollision

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 1921 · function

```
void Chaos::FClothVisualizationNoGC::DrawCollision(const FDrawContext & Context,bool bWireframe) const
```

AST с фрагментами · строки 1921–2124

```
1923 Если (!Solver)
1925   Завершает вызов без значения
1928 Объявляет — auto DrawCollision = [this, &Context, bWireframe](const FClothingSimulationCollider* Collider, const FClothingSimulationCloth* Cloth, FClothingSimulationCollider::ECollisionDataType CollisionDataType) { static const FLinearColor GlobalColor(FColor::Cyan); static const FLinearColor DynamicColor(FColor::Orange); static const FLinearColor LODsColor(FColor::Silver); static const FLinearColor CollidedColor(FColor::Red); const FLinearColor TypeColor = (CollisionDataType == FClothingSimulationCollider::ECollisionDataType::LODless) ? GlobalColor : (CollisionDataType == FClothingSimulationCollider::ECollisionDataType::External) ? DynamicColor : LODsColor; const TConstArrayView<FImplicitObjectPtr> CollisionGeometries = Collider->GetCollisionGeometry(Solver, Cloth, CollisionDataType); const TConstArrayView<Softs::FSolverVec3> Translations = Collider->GetCollisionTranslations(Solver, Cloth, CollisionDataType); const TConstArrayView<Softs::FSolverRotation3> Rotations = Collider->GetCollisionRotations(Solver, Cloth, CollisionDataType); const TConstArrayView<bool> CollisionStatus = Collider->GetCollisionStatus(Solver, Cloth, CollisionDataType); check(CollisionGeometries.Num() == Translations.Num()); check(CollisionGeometries.Num() == Rotations.Num()); for (int32 Index = 0; Index < CollisionGeometries.Num(); ++Index) { if (const FImplicitObject* const Object = CollisionGeometries[Index].GetReference()) { const FLinearColor Color = CollisionStatus[Index] ? CollidedColor : TypeColor; const FVec3 Position = GetWorldPosition(*Solver, Translations[Index]); const FRotation3 Rotation(Rotations[Index]); switch (Object->GetType()) { case ImplicitObjectType::Sphere: DrawSphere(Context.PDI, Object->GetObjectChecked<FSphere>(), Rotation, Position, Solver->GetLocalSpaceScale(), Color); break; case ImplicitObjectType::Box: DrawBox(Context.PDI, Object->GetObjectChecked<TBox<FReal, 3>>().BoundingBox(), Rotation, Position, Solver->GetLocalSpaceScale(), Color); break; case ImplicitObjectType::Capsule: DrawCapsule(Context.PDI, Object->GetObjectChecked<FCapsule>(), Rotation, Position, Solver->GetLocalSpaceScale(), Color); break; case ImplicitObjectType::Union: // Union only used as old style tapered capsules for (const FImplicitObjectPtr& SubObjectPtr : Object->GetObjectChecked<FImplicitObjectUnion>().GetObjects()) { if (const FImplicitObject* const SubObject = SubObjectPtr.GetReference()) { switch (SubObject->GetType()) { case ImplicitObjectType::Sphere: DrawSphere(Context.PDI, SubObject->GetObjectChecked<FSphere>(), Rotation, Position, Solver->GetLocalSpaceScale(), Color); break; case ImplicitObjectType::TaperedCylinder: DrawTaperedCylinder(Context.PDI, SubObject->GetObjectChecked<FTaperedCylinder>(), Rotation, Position, Solver->GetLocalSpaceScale(), Color); break; default: break; } } } break; case ImplicitObjectType::TaperedCapsule: // New collision tapered capsules implicit type that replaces the union { const FTaperedCapsule& TaperedCapsule = Object->GetObjectChecked<FTaperedCapsule>(); const FVec3 X1 = TaperedCapsule.GetX1(); const FVec3 X2 = TaperedCapsule.GetX2(); const FReal Radius1 = TaperedCapsule.GetRadius1(); const FReal Radius2 = TaperedCapsule.GetRadius2(); DrawSphere(Context.PDI, FSphere(X1, Radius1), Rotation, Position, Solver->GetLocalSpaceScale(), Color); DrawSphere(Context.PDI, FSphere(X2, Radius2), Rotation, Position, Solver->GetLocalSpaceScale(), Color); DrawTaperedCylinder(Context.PDI, FTaperedCylinder(X1, X2, Radius1, Radius2), Rotation, Position, Solver->GetLocalSpaceScale(), Color); if (TaperedCapsule.IsOneSided()) { const FVec3 Center = Position + Rotation.RotateVector(Solver->GetLocalSpaceScale() * .5 * (X1 + X2)); const FVec3 NormalEnd = Center + Rotation.RotateVector(Solver->GetLocalSpaceScale() * .5 * (Radius1 + Radius2) * TaperedCapsule.GetOneSidedPlaneNormal()); DrawLine(Context.PDI, Center, NormalEnd, Color); } } break; case ImplicitObjectType::Convex: DrawConvex(Context.PDI, Object->GetObjectChecked<FConvex>(), Rotation, Position, Solver->GetLocalSpaceScale(), Color); break; case ImplicitObjectType::Transformed: // Transformed only used for levelsets if (Object->GetObjectChecked<TImplicitObjectTransformed<FReal, 3>>().GetGeometry()->GetType() == ImplicitObjectType::LevelSet) { const TRigidTransform<FReal, 3>& Transform = Object->GetObjectChecked<TImplicitObjectTransformed<FReal, 3>>().GetTransform(); const FTransform CombinedTransform = Transform * FTransform(Rotation, Position, FVector(Solver->GetLocalSpaceScale())); const FLevelSet& LevelSet = Object->GetObjectChecked<TImplicitObjectTransformed<FReal, 3>>().GetGeometry()->GetObjectChecked<FLevelSet>(); const FMaterialRenderProxy* MaterialRenderProxy = #if WITH_EDITOR FMaterials::GetInstance().GetCollisionMaterial() ? FMaterials::GetInstance().GetCollisionMaterial()->GetRenderProxy() : nullptr; #else nullptr; #endif DrawLevelSet(Context.PDI, CombinedTransform, MaterialRenderProxy, LevelSet); } break; case (ImplicitObjectType::LevelSet | ImplicitObjectType::IsWeightedLattice): { const TWeightedLatticeImplicitObject<FLevelSet>& WeightedLevelset = Object->GetObjectChecked< TWeightedLatticeImplicitObject<FLevelSet> >(); const FMaterialRenderProxy* MaterialRenderProxy = #if WITH_EDITOR FMaterials::GetInstance().GetCollisionMaterial() ? FMaterials::GetInstance().GetCollisionMaterial()->GetRenderProxy() : nullptr; #else nullptr; #endif DrawSkinnedLevelSet(Context.PDI, WeightedLevelset, Rotation, Position, Solver->GetLocalSpaceScale(), MaterialRenderProxy); } break; case (ImplicitObjectType::MLLevelSet): { const FTransform CombinedTransform = FTransform(Rotation, Position); const FMLLevelSet& MLLevelSet = Object->GetObjectChecked<FMLLevelSet>(); const FMaterialRenderProxy* MaterialRenderProxy = #if WITH_EDITOR FMaterials::GetInstance().GetCollisionMaterial() ? FMaterials::GetInstance().GetCollisionMaterial()->GetRenderProxy() : nullptr; #else nullptr; #endif DrawMLLevelSet(Context.PDI, CombinedTransform, MaterialRenderProxy, MLLevelSet); } break; case ImplicitObjectType::SkinnedTriangleMesh: { const FSkinnedTriangleMesh& Mesh = Object->GetObjectChecked<FSkinnedTriangleMesh>(); const FMaterialRenderProxy* MaterialRenderProxy = #if WITH_EDITOR !bWireframe && FMaterials::GetInstance().GetClothMaterialColor() ? FMaterials::GetInstance().GetClothMaterialColor()->GetRenderProxy() : nullptr; #else nullptr; #endif DrawSkinnedTriangleMesh(Context.PDI, MaterialRenderProxy, Solver, Color, Mesh); } break; case ImplicitObjectType::ExtrudedTaperedCapsule: { const FExtrudedTaperedCapsule& Capsule = Object->GetObjectChecked<FExtrudedTaperedCapsule>(); DrawExtrudedTaperedCapsule(Context.PDI, Capsule, Rotation, Position, Solver->GetLocalSpaceScale(), Color); } break; default: DrawCoordinateSystem(Context.PDI, Rotation, Position); // Draw everything else as a coordinate for now break; } } } };
2083 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
2085   Перебор — for (const FClothingSimulationCollider* const Collider : Cloth->GetColliders())
2087     Вызывает DrawCollision(Collider, Cloth, FClothingSimulationCollider::ECollisionDataType::LODless)
2088     Вызывает DrawCollision(Collider, Cloth, FClothingSimulationCollider::ECollisionDataType::External)
2089     Вызывает DrawCollision(Collider, Cloth, FClothingSimulationCollider::ECollisionDataType::LODs)
2094 Вызывает check(Solver->GetCollisionContacts().Num() == Solver->GetCollisionNormals().Num())
2095 Объявляет — const bool bDrawPhis = Solver->GetCollisionContacts().Num() == Solver->GetCollisionPhis().Num();
2096 Объявляет — constexpr FReal NormalLength = (FReal)10.;
2098 Цикл — for (int32 i = 0; i < Solver->GetCollisionContacts().Num(); ++i)
2100   Объявляет — const FVec3 Pos0 = GetWorldPosition(*Solver, Solver->GetCollisionContacts()[i]);
2101   Объявляет — const FVec3 Normal = GetWorldVector(*Solver, Solver->GetCollisionNormals()[i]);
2104   Объявляет — FVec3 TangentU, TangentV;
2105   Вызывает Normal.FindBestAxisVectors(TangentU, TangentV)
2107   Вызывает DrawLine(Context.PDI, Pos0 + TangentU, Pos0 + TangentV, FLinearColor::Black)
2108   Вызывает DrawLine(Context.PDI, Pos0 + TangentU, Pos0 - TangentV, FLinearColor::Black)
2109   Вызывает DrawLine(Context.PDI, Pos0 - TangentU, Pos0 - TangentV, FLinearColor::Black)
2110   Вызывает DrawLine(Context.PDI, Pos0 - TangentU, Pos0 + TangentV, FLinearColor::Black)
2113   Объявляет — static const FLinearColor Brown(0.1f, 0.05f, 0.f);
2114   Объявляет — const FVec3 Pos1 = Pos0 + NormalLength * Normal;
2115   Вызывает DrawLine(Context.PDI, Pos0, Pos1, Brown)
2117   Если (bDrawPhis)
2119     Объявляет — const FVec3 PhiLocation = Pos0 - Solver->GetCollisionPhis()[i] * Normal;
2120     Вызывает DrawLine(Context.PDI, Pos0, PhiLocation, Brown)
2121     Вызывает DrawPoint(Context.PDI, PhiLocation, FLinearColor::Red, nullptr, 5)
```

<a id="sym-111755"></a>

## Chaos::FClothVisualizationNoGC::DrawCollision::__anonc1e6f1901502

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 1930 · function

```
Chaos::FClothVisualizationNoGC::DrawCollision::__anonc1e6f1901502(const FClothingSimulationCollider* Collider, const FClothingSimulationCloth* Cloth, FClothingSimulationCollider::ECollisionDataType CollisionDataType)
```

Лямбда AST с фрагментами · строки 1930–2080

```
1929 Захват лямбды — [this, &Context, bWireframe]
1931 Объявляет — static const FLinearColor GlobalColor(FColor::Cyan);
1932 Объявляет — static const FLinearColor DynamicColor(FColor::Orange);
1933 Объявляет — static const FLinearColor LODsColor(FColor::Silver);
1934 Объявляет — static const FLinearColor CollidedColor(FColor::Red);
1936 Объявляет — const FLinearColor TypeColor = (CollisionDataType == FClothingSimulationCollider::ECollisionDataType::LODless) ? GlobalColor : (CollisionDataType == FClothingSimulationCollider::ECollisionDataType::External) ? DynamicColor : LODsColor;
1940 Объявляет — const TConstArrayView<FImplicitObjectPtr> CollisionGeometries = Collider->GetCollisionGeometry(Solver, Cloth, CollisionDataType);
1941 Объявляет — const TConstArrayView<Softs::FSolverVec3> Translations = Collider->GetCollisionTranslations(Solver, Cloth, CollisionDataType);
1942 Объявляет — const TConstArrayView<Softs::FSolverRotation3> Rotations = Collider->GetCollisionRotations(Solver, Cloth, CollisionDataType);
1943 Объявляет — const TConstArrayView<bool> CollisionStatus = Collider->GetCollisionStatus(Solver, Cloth, CollisionDataType);
1944 Вызывает check(CollisionGeometries.Num() == Translations.Num())
1945 Вызывает check(CollisionGeometries.Num() == Rotations.Num())
1947 Цикл — for (int32 Index = 0; Index < CollisionGeometries.Num(); ++Index)
1949   Если (const FImplicitObject* const Object = CollisionGeometries[Index].GetReference())
1951     Объявляет — const FLinearColor Color = CollisionStatus[Index] ? CollidedColor : TypeColor;
1952     Объявляет — const FVec3 Position = GetWorldPosition(*Solver, Translations[Index]);
1953     Объявляет — const FRotation3 Rotation(Rotations[Index]);
1955     Выбор ветви — switch (Object->GetType())
1957       Ветка ImplicitObjectType::Sphere
1958         Вызывает DrawSphere(Context.PDI, Object->GetObjectChecked<FSphere>(), Rotation, Position, Solver->GetLocalSpaceScale(), Color)
1959         Выходит из ближайшего цикла или switch — break;
1961       Ветка ImplicitObjectType::Box
1962         Вызывает DrawBox(Context.PDI, Object->GetObjectChecked<TBox<FReal, 3>>().BoundingBox(), Rotation, Position, Solver->GetLocalSpaceScale(), Color)
1963         Выходит из ближайшего цикла или switch — break;
1965       Ветка ImplicitObjectType::Capsule
1966         Вызывает DrawCapsule(Context.PDI, Object->GetObjectChecked<FCapsule>(), Rotation, Position, Solver->GetLocalSpaceScale(), Color)
1967         Выходит из ближайшего цикла или switch — break;
1969       Ветка ImplicitObjectType::Union
1970         Перебор — for (const FImplicitObjectPtr& SubObjectPtr : Object->GetObjectChecked<FImplicitObjectUnion>().GetObjects())
1972           Если (const FImplicitObject* const SubObject = SubObjectPtr.GetReference())
1974             Выбор ветви — switch (SubObject->GetType())
1976               Ветка ImplicitObjectType::Sphere
1977                 Вызывает DrawSphere(Context.PDI, SubObject->GetObjectChecked<FSphere>(), Rotation, Position, Solver->GetLocalSpaceScale(), Color)
1978                 Выходит из ближайшего цикла или switch — break;
1980               Ветка ImplicitObjectType::TaperedCylinder
1981                 Вызывает DrawTaperedCylinder(Context.PDI, SubObject->GetObjectChecked<FTaperedCylinder>(), Rotation, Position, Solver->GetLocalSpaceScale(), Color)
1982                 Выходит из ближайшего цикла или switch — break;
1984               Ветка default
1985                 Выходит из ближайшего цикла или switch — break;
1989         Выходит из ближайшего цикла или switch — break;
1991       Ветка ImplicitObjectType::TaperedCapsule
1993         Объявляет — const FTaperedCapsule& TaperedCapsule = Object->GetObjectChecked<FTaperedCapsule>();
1994         Объявляет — const FVec3 X1 = TaperedCapsule.GetX1();
1995         Объявляет — const FVec3 X2 = TaperedCapsule.GetX2();
1996         Объявляет — const FReal Radius1 = TaperedCapsule.GetRadius1();
1997         Объявляет — const FReal Radius2 = TaperedCapsule.GetRadius2();
1998         Вызывает DrawSphere(Context.PDI, FSphere(X1, Radius1), Rotation, Position, Solver->GetLocalSpaceScale(), Color)
1999         Вызывает DrawSphere(Context.PDI, FSphere(X2, Radius2), Rotation, Position, Solver->GetLocalSpaceScale(), Color)
2000         Вызывает DrawTaperedCylinder(Context.PDI, FTaperedCylinder(X1, X2, Radius1, Radius2), Rotation, Position, Solver->GetLocalSpaceScale(), Color)
2001         Если (TaperedCapsule.IsOneSided())
2003           Объявляет — const FVec3 Center = Position + Rotation.RotateVector(Solver->GetLocalSpaceScale() * .5 * (X1 + X2));
2004           Объявляет — const FVec3 NormalEnd = Center + Rotation.RotateVector(Solver->GetLocalSpaceScale() * .5 * (Radius1 + Radius2) * TaperedCapsule.GetOneSidedPlaneNormal());
2005           Вызывает DrawLine(Context.PDI, Center, NormalEnd, Color)
2008         Выходит из ближайшего цикла или switch — break;
2010       Ветка ImplicitObjectType::Convex
2011         Вызывает DrawConvex(Context.PDI, Object->GetObjectChecked<FConvex>(), Rotation, Position, Solver->GetLocalSpaceScale(), Color)
2012         Выходит из ближайшего цикла или switch — break;
2014       Ветка ImplicitObjectType::Transformed
2015         Если (Object->GetObjectChecked<TImplicitObjectTransformed<FReal, 3>>().GetGeometry()->GetType() == ImplicitObjectType::LevelSet)
2017           Объявляет — const TRigidTransform<FReal, 3>& Transform = Object->GetObjectChecked<TImplicitObjectTransformed<FReal, 3>>().GetTransform();
2018           Объявляет — const FTransform CombinedTransform = Transform * FTransform(Rotation, Position, FVector(Solver->GetLocalSpaceScale()));
2019           Объявляет — const FLevelSet& LevelSet = Object->GetObjectChecked<TImplicitObjectTransformed<FReal, 3>>().GetGeometry()->GetObjectChecked<FLevelSet>();
2020           Фрагмент с неоднозначным синтаксисом — const FMaterialRenderProxy* MaterialRenderProxy =
2021           Ветка препроцессора — #if WITH_EDITOR
2022             Операция — FMaterials::GetInstance().GetCollisionMaterial() ? FMaterials::GetInstance().GetCollisionMaterial()->GetRenderProxy() : nullptr
2023             Ветка препроцессора — #else
2024               Операция — nullptr
2026           Вызывает DrawLevelSet(Context.PDI, CombinedTransform, MaterialRenderProxy, LevelSet)
2028         Выходит из ближайшего цикла или switch — break;
2029       Ветка (ImplicitObjectType::LevelSet | ImplicitObjectType::IsWeightedLattice)
2031         Объявляет — const TWeightedLatticeImplicitObject<FLevelSet>& WeightedLevelset = Object->GetObjectChecked< TWeightedLatticeImplicitObject<FLevelSet> >();
2032         Фрагмент с неоднозначным синтаксисом — const FMaterialRenderProxy* MaterialRenderProxy =
2033         Ветка препроцессора — #if WITH_EDITOR
2034           Операция — FMaterials::GetInstance().GetCollisionMaterial() ? FMaterials::GetInstance().GetCollisionMaterial()->GetRenderProxy() : nullptr
2035           Ветка препроцессора — #else
2036             Операция — nullptr
2038         Вызывает DrawSkinnedLevelSet(Context.PDI, WeightedLevelset, Rotation, Position, Solver->GetLocalSpaceScale(), MaterialRenderProxy)
2041         Выходит из ближайшего цикла или switch — break;
2042       Ветка (ImplicitObjectType::MLLevelSet)
2044         Объявляет — const FTransform CombinedTransform = FTransform(Rotation, Position);
2045         Объявляет — const FMLLevelSet& MLLevelSet = Object->GetObjectChecked<FMLLevelSet>();
2046         Фрагмент с неоднозначным синтаксисом — const FMaterialRenderProxy* MaterialRenderProxy =
2047         Ветка препроцессора — #if WITH_EDITOR
2048           Операция — FMaterials::GetInstance().GetCollisionMaterial() ? FMaterials::GetInstance().GetCollisionMaterial()->GetRenderProxy() : nullptr
2049           Ветка препроцессора — #else
2050             Операция — nullptr
2052         Вызывает DrawMLLevelSet(Context.PDI, CombinedTransform, MaterialRenderProxy, MLLevelSet)
2054         Выходит из ближайшего цикла или switch — break;
2055       Ветка ImplicitObjectType::SkinnedTriangleMesh
2057         Объявляет — const FSkinnedTriangleMesh& Mesh = Object->GetObjectChecked<FSkinnedTriangleMesh>();
2058         Фрагмент с неоднозначным синтаксисом — const FMaterialRenderProxy* MaterialRenderProxy =
2059         Ветка препроцессора — #if WITH_EDITOR
2060           Операция — !bWireframe && FMaterials::GetInstance().GetClothMaterialColor() ? FMaterials::GetInstance().GetClothMaterialColor()->GetRenderProxy() : nullptr
2061           Ветка препроцессора — #else
2062             Операция — nullptr
2064         Вызывает DrawSkinnedTriangleMesh(Context.PDI, MaterialRenderProxy, Solver, Color, Mesh)
2067         Выходит из ближайшего цикла или switch — break;
2068       Ветка ImplicitObjectType::ExtrudedTaperedCapsule
2070         Объявляет — const FExtrudedTaperedCapsule& Capsule = Object->GetObjectChecked<FExtrudedTaperedCapsule>();
2071         Вызывает DrawExtrudedTaperedCapsule(Context.PDI, Capsule, Rotation, Position, Solver->GetLocalSpaceScale(), Color)
2073         Выходит из ближайшего цикла или switch — break;
2074       Ветка default
2075         Вызывает DrawCoordinateSystem(Context.PDI, Rotation, Position)
2076         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-111756"></a>

## Chaos::FClothVisualizationNoGC::DrawBackstops

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2126 · function

```
void Chaos::FClothVisualizationNoGC::DrawBackstops(const FDrawContext & Context) const
```

AST с фрагментами · строки 2126–2237

```
2128 Если (!Solver)
2130   Завершает вызов без значения
2133 Объявляет — auto DrawBackstop = [&Context](const FVector& Position, const FVector& Normal, FReal Radius, const FVector& Axis, const FLinearColor& Color) { static const FReal MaxCosAngle = (FReal)0.99; if (FMath::Abs(FVector::DotProduct(Normal, Axis)) < MaxCosAngle) { static const FReal ArcLength = (FReal)5.; // Arch length in cm const FReal ArcAngle = (FReal)360. * ArcLength / FMath::Max((Radius * (FReal)2. * (FReal)PI), ArcLength); DrawArc(Context.PDI, Position, Normal, FVector::CrossProduct(Axis, Normal).GetSafeNormal(), -ArcAngle / (FReal)2., ArcAngle / (FReal)2., Radius, Color); } };
2144 Объявляет — uint8 ColorSeed = 0;
2146 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
2148   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
2149   Если (ParticleRangeId == INDEX_NONE)
2151     Переходит к следующей итерации — continue;
2154   Объявляет — const FClothConstraints& ClothConstraints = Solver->GetClothConstraints(ParticleRangeId);
2155   Если (const Softs::FPBDSphericalBackstopConstraint* const BackstopConstraint = ClothConstraints.GetBackstopConstraints().Get())
2157     Объявляет — const bool bUseLegacyBackstop = BackstopConstraint->UseLegacyBackstop();
2158     Объявляет — const FName BackstopMeshName = FName(Cloth->GetPropertyString(Solver, Softs::FPBDSphericalBackstopConstraint::BackstopMeshNameName));
2159     Объявляет — const bool AccessoryMeshExists = Cloth->AccessoryMeshExists(Solver, BackstopMeshName);
2161     Объявляет — const TConstArrayView<Softs::FSolverVec3> AnimationPositions = AccessoryMeshExists ? Cloth->GetAccessoryMeshPositions(Solver, BackstopMeshName) : Cloth->GetAnimationPositions(Solver);
2162     Объявляет — const TConstArrayView<Softs::FSolverVec3> AnimationNormals = AccessoryMeshExists ? Cloth->GetAccessoryMeshNormals(Solver, BackstopMeshName) : Cloth->GetAnimationNormals(Solver);
2163     Объявляет — const TConstArrayView<Softs::FSolverVec3> ParticlePositions = Cloth->GetParticlePositions(Solver);
2164     Объявляет — const int32 Offset = Solver->GetGlobalParticleOffset(ParticleRangeId);
2166     Если (Context.Filter.SingleVertex != INDEX_NONE && AnimationPositions.IsValidIndex(Context.Filter.SingleVertex-Offset))
2168       Объявляет — const FLinearColor ColorLight = FLinearColor::MakeFromHSV8(ColorSeed, 160, 128);
2169       Объявляет — const FLinearColor ColorDark = FLinearColor::MakeFromHSV8(ColorSeed, 160, 64);
2170       Объявляет — const int32 BackstopVertexIndex = Context.Filter.SingleVertex - Offset;
2172       Объявляет — const FReal BackstopRadius = BackstopConstraint->GetBackstopRadius(BackstopVertexIndex) * BackstopConstraint->GetScale() * Solver->GetLocalSpaceScale();
2173       Объявляет — const FReal BackstopDistance = BackstopConstraint->GetBackstopDistance(BackstopVertexIndex) * BackstopConstraint->GetScale() * Solver->GetLocalSpaceScale();
2175       Объявляет — const FVector AnimationNormal(AnimationNormals[BackstopVertexIndex]);
2178       Объявляет — const FVector Pos0 = GetWorldPosition(*Solver, AnimationPositions[BackstopVertexIndex]);
2179       Объявляет — const FVector Pos1 = Pos0 - (bUseLegacyBackstop ? BackstopDistance - BackstopRadius : BackstopDistance) * AnimationNormal;
2180       Объявляет — const FVector Pos2 = GetWorldPosition(*Solver, ParticlePositions[BackstopVertexIndex]);
2181       Вызывает DrawPoint(Context.PDI, Pos2, ColorLight, nullptr, 5.f)
2182       Вызывает DrawLine(Context.PDI, Pos1, Pos2, ColorLight)
2185       Если (BackstopRadius > 0.f)
2187         Объявляет — const FVector Center = Pos0 - (bUseLegacyBackstop ? BackstopDistance : BackstopRadius + BackstopDistance) * AnimationNormal;
2188         Вызывает DrawLine(Context.PDI, Pos1, Center, ColorDark)
2189         Фрагмент с неоднозначным синтаксисом — const FMaterialRenderProxy* MaterialRenderProxy =
2190         Ветка препроцессора — #if WITH_EDITOR
2191           Операция — FMaterials::GetInstance().GetCollisionMaterial() ? FMaterials::GetInstance().GetCollisionMaterial()->GetRenderProxy() : nullptr
2192           Ветка препроцессора — #else
2193             Операция — nullptr
2195         Вызывает DrawSphere(Context.PDI, FSphere(FVector::ZeroVector, BackstopRadius), FQuat::Identity, Center, 1.f, ColorDark, MaterialRenderProxy)
2198     Иначе
2200       Объявляет — const TSet<int32>* const DebugFilterSet = Context.Filter.VertexSet.IsEmpty() ? nullptr : Cloth->GetVertexSetByName(Solver, Context.Filter.VertexSet);
2201       Объявляет — auto ShouldDrawParticle = [&Context, &DebugFilterSet, Offset](const int32 Index) { return Private::ShouldDrawParticle(Context.Filter, DebugFilterSet, Index, Offset); };
2205       Цикл — for (int32 Index = 0; Index < AnimationPositions.Num(); ++Index)
2207         Если (ShouldDrawParticle(Index))
2209           Обновляет ColorSeed операцией += с 157
2210           Объявляет — const FLinearColor ColorLight = FLinearColor::MakeFromHSV8(ColorSeed, 160, 128);
2211           Объявляет — const FLinearColor ColorDark = FLinearColor::MakeFromHSV8(ColorSeed, 160, 64);
2213           Объявляет — const FReal BackstopRadius = BackstopConstraint->GetBackstopRadius(Index) * BackstopConstraint->GetScale() * Solver->GetLocalSpaceScale();
2214           Объявляет — const FReal BackstopDistance = BackstopConstraint->GetBackstopDistance(Index) * BackstopConstraint->GetScale() * Solver->GetLocalSpaceScale();
2216           Объявляет — const FVector AnimationNormal(AnimationNormals[Index]);
2219           Объявляет — const FVector Pos0 = GetWorldPosition(*Solver, AnimationPositions[Index]);
2220           Объявляет — const FVector Pos1 = Pos0 - (bUseLegacyBackstop ? BackstopDistance - BackstopRadius : BackstopDistance) * AnimationNormal;
2221           Объявляет — const FVector Pos2 = GetWorldPosition(*Solver, ParticlePositions[Index]);
2222           Вызывает DrawLine(Context.PDI, Pos1, Pos2, ColorLight)
2225           Если (BackstopRadius > 0.f)
2227             Объявляет — const FVector Center = Pos0 - (bUseLegacyBackstop ? BackstopDistance : BackstopRadius + BackstopDistance) * AnimationNormal;
2228             Вызывает DrawBackstop(Center, AnimationNormal, BackstopRadius, FVector::ForwardVector, ColorDark)
2229             Вызывает DrawBackstop(Center, AnimationNormal, BackstopRadius, FVector::UpVector, ColorDark)
2230             Вызывает DrawBackstop(Center, AnimationNormal, BackstopRadius, FVector::RightVector, ColorDark)
```

<a id="sym-111757"></a>

## Chaos::FClothVisualizationNoGC::DrawBackstops::__anonc1e6f1901602

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2134 · function

```
Chaos::FClothVisualizationNoGC::DrawBackstops::__anonc1e6f1901602(const FVector& Position, const FVector& Normal, FReal Radius, const FVector& Axis, const FLinearColor& Color)
```

Лямбда AST · строки 2134–2142

```
2133 Захват лямбды — [&Context]
2135 Объявляет — static const FReal MaxCosAngle = (FReal)0.99;
2136 Если (FMath::Abs(FVector::DotProduct(Normal, Axis)) < MaxCosAngle)
2138   Объявляет — static const FReal ArcLength = (FReal)5.;
2139   Объявляет — const FReal ArcAngle = (FReal)360. * ArcLength / FMath::Max((Radius * (FReal)2. * (FReal)PI), ArcLength);
2140   Вызывает DrawArc(Context.PDI, Position, Normal, FVector::CrossProduct(Axis, Normal).GetSafeNormal(), -ArcAngle / (FReal)2., ArcAngle / (FReal)2., Radius, Color)
```

<a id="sym-111758"></a>

## Chaos::FClothVisualizationNoGC::DrawBackstops::__anonc1e6f1901702

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2202 · function

```
Chaos::FClothVisualizationNoGC::DrawBackstops::__anonc1e6f1901702(const int32 Index)
```

Лямбда AST · строки 2202–2204

```
2201 Захват лямбды — [&Context, &DebugFilterSet, Offset]
2203 Возвращает Private::ShouldDrawParticle(Context.Filter, DebugFilterSet, Index, Offset)
```

<a id="sym-111759"></a>

## Chaos::FClothVisualizationNoGC::DrawBackstopDistances

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2239 · function

```
void Chaos::FClothVisualizationNoGC::DrawBackstopDistances(const FDrawContext & Context) const
```

AST · строки 2239–2293

```
2241 Если (!Solver)
2243   Завершает вызов без значения
2246 Объявляет — uint8 ColorSeed = 0;
2248 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
2250   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
2251   Если (ParticleRangeId == INDEX_NONE)
2253     Переходит к следующей итерации — continue;
2256   Объявляет — const FClothConstraints& ClothConstraints = Solver->GetClothConstraints(ParticleRangeId);
2257   Если (const Softs::FPBDSphericalBackstopConstraint* const BackstopConstraint = ClothConstraints.GetBackstopConstraints().Get())
2259     Объявляет — const bool bUseLegacyBackstop = BackstopConstraint->UseLegacyBackstop();
2260     Объявляет — const FName BackstopMeshName = FName(Cloth->GetPropertyString(Solver, Softs::FPBDSphericalBackstopConstraint::BackstopMeshNameName));
2261     Объявляет — const bool AccessoryMeshExists = Cloth->AccessoryMeshExists(Solver, BackstopMeshName);
2263     Объявляет — const TConstArrayView<Softs::FSolverVec3> AnimationPositions = AccessoryMeshExists ? Cloth->GetAccessoryMeshPositions(Solver, BackstopMeshName) : Cloth->GetAnimationPositions(Solver);
2264     Объявляет — const TConstArrayView<Softs::FSolverVec3> AnimationNormals = AccessoryMeshExists ? Cloth->GetAccessoryMeshNormals(Solver, BackstopMeshName) : Cloth->GetAnimationNormals(Solver);
2265     Объявляет — const TSet<int32>* const DebugFilterSet = Context.Filter.VertexSet.IsEmpty() ? nullptr : Cloth->GetVertexSetByName(Solver, Context.Filter.VertexSet);
2266     Объявляет — const int32 Offset = Solver->GetGlobalParticleOffset(ParticleRangeId);
2267     Объявляет — auto ShouldDrawParticle = [&Context, DebugFilterSet, Offset](const int32 Index) { return Private::ShouldDrawParticle(Context.Filter, DebugFilterSet, Index, Offset); };
2272     Цикл — for (int32 Index = 0; Index < AnimationPositions.Num(); ++Index)
2274       Если (ShouldDrawParticle(Index))
2276         Обновляет ColorSeed операцией += с 157
2277         Объявляет — const FLinearColor ColorLight = FLinearColor::MakeFromHSV8(ColorSeed, 160, 128);
2278         Объявляет — const FLinearColor ColorDark = FLinearColor::MakeFromHSV8(ColorSeed, 160, 64);
2280         Объявляет — const FReal BackstopRadius = BackstopConstraint->GetBackstopRadius(Index) * BackstopConstraint->GetScale() * Solver->GetLocalSpaceScale();
2281         Объявляет — const FReal BackstopDistance = BackstopConstraint->GetBackstopDistance(Index) * BackstopConstraint->GetScale() * Solver->GetLocalSpaceScale();
2283         Объявляет — const FVector AnimationNormal(AnimationNormals[Index]);
2286         Объявляет — const FVector Pos0 = GetWorldPosition(*Solver, AnimationPositions[Index]);
2287         Объявляет — const FVector Pos1 = Pos0 - (bUseLegacyBackstop ? BackstopDistance - BackstopRadius : BackstopDistance) * AnimationNormal;
2288         Вызывает DrawLine(Context.PDI, Pos0, Pos1, ColorDark)
```

<a id="sym-111760"></a>

## Chaos::FClothVisualizationNoGC::DrawBackstopDistances::__anonc1e6f1901802

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2268 · function

```
Chaos::FClothVisualizationNoGC::DrawBackstopDistances::__anonc1e6f1901802(const int32 Index)
```

Лямбда AST · строки 2268–2270

```
2267 Захват лямбды — [&Context, DebugFilterSet, Offset]
2269 Возвращает Private::ShouldDrawParticle(Context.Filter, DebugFilterSet, Index, Offset)
```

<a id="sym-111761"></a>

## Chaos::FClothVisualizationNoGC::DrawMaxDistances

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2295 · function

```
void Chaos::FClothVisualizationNoGC::DrawMaxDistances(const FDrawContext & Context) const
```

AST · строки 2295–2351

```
2297 Если (!Solver)
2299   Завершает вызов без значения
2303 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
2305   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
2306   Если (ParticleRangeId == INDEX_NONE)
2308     Переходит к следующей итерации — continue;
2311   Объявляет — const TSet<int32>* const DebugFilterSet = Context.Filter.VertexSet.IsEmpty() ? nullptr : Cloth->GetVertexSetByName(Solver, Context.Filter.VertexSet);
2312   Объявляет — const int32 Offset = Solver->GetGlobalParticleOffset(ParticleRangeId);
2313   Объявляет — auto ShouldDrawParticle = [&Context, DebugFilterSet, Offset](const int32 Index) { return Private::ShouldDrawParticle(Context.Filter, DebugFilterSet, Index, Offset); };
2317   Объявляет — const int32 NumParticles = Cloth->GetNumParticles(Solver);
2318   Объявляет — const Softs::FPBDFlatWeightMapView MaxDistances( (Softs::FSolverVec2)(Softs::FPBDSphericalConstraint::GetWeightedFloatMaxDistance(Cloth->GetConfig()->GetProperties(Cloth->GetLODIndex(Solver)), FVector2f(0.f, 1.f))), Cloth->GetWeightMapByProperty(Solver, Softs::FPBDSphericalConstraint::MaxDistanceName), NumParticles);
2323   Объявляет — const TConstArrayView<Softs::FSolverReal> InvMasses = Cloth->GetParticleInvMasses(Solver);
2324   Объявляет — const TConstArrayView<Softs::FSolverVec3> Positions = Cloth->GetAnimationPositions(Solver);
2325   Объявляет — const TConstArrayView<Softs::FSolverVec3> Normals = Cloth->GetAnimationNormals(Solver);
2326   Вызывает check(NumParticles == InvMasses.Num())
2327   Вызывает check(NumParticles == Positions.Num())
2328   Вызывает check(NumParticles == Normals.Num())
2330   Цикл — for (int32 Index = 0; Index < MaxDistances.Num(); ++Index)
2332     Если (ShouldDrawParticle(Index))
2334       Объявляет — const FReal MaxDistance = (FReal)MaxDistances.GetValue(Index);
2335       Объявляет — const FVector Position = GetWorldPosition(*Solver, Positions[Index]);
2336       Если (InvMasses[Index] == (Softs::FSolverReal)0.)
2338         Ветка препроцессора — #if WITH_EDITOR
2339           Вызывает DrawPoint(Context.PDI, Position, FLinearColor::Red, FMaterials::GetInstance().GetClothMaterialVertex())
2340           Ветка препроцессора — #else
2341             Вызывает DrawPoint(nullptr, Position, FLinearColor::Red, nullptr)
2344       Иначе
2346         Вызывает DrawLine(Context.PDI, Position, Position + GetWorldVector(*Solver, Normals[Index]) * MaxDistance, FLinearColor::White)
```

<a id="sym-111762"></a>

## Chaos::FClothVisualizationNoGC::DrawMaxDistances::__anonc1e6f1901902

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2314 · function

```
Chaos::FClothVisualizationNoGC::DrawMaxDistances::__anonc1e6f1901902(const int32 Index)
```

Лямбда AST · строки 2314–2316

```
2313 Захват лямбды — [&Context, DebugFilterSet, Offset]
2315 Возвращает Private::ShouldDrawParticle(Context.Filter, DebugFilterSet, Index, Offset)
```

<a id="sym-111763"></a>

## Chaos::FClothVisualizationNoGC::DrawAnimDrive

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2353 · function

```
void Chaos::FClothVisualizationNoGC::DrawAnimDrive(const FDrawContext & Context) const
```

AST · строки 2353–2402

```
2355 Если (!Solver)
2357   Завершает вызов без значения
2360 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
2362   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
2363   Если (ParticleRangeId == INDEX_NONE)
2365     Переходит к следующей итерации — continue;
2368   Объявляет — const FClothConstraints& ClothConstraints = Solver->GetClothConstraints(ParticleRangeId);
2369   Если (const Softs::FPBDAnimDriveConstraint* const AnimDriveConstraint = ClothConstraints.GetAnimDriveConstraints().Get())
2371     Объявляет — const TConstArrayView<FRealSingle>& AnimDriveStiffnessMultipliers = Cloth->GetWeightMapByProperty(Solver, Softs::FPBDAnimDriveConstraint::AnimDriveStiffnessName);
2372     Объявляет — const TConstArrayView<Softs::FSolverVec3> AnimationPositions = Cloth->GetAnimationPositions(Solver);
2373     Объявляет — const TConstArrayView<Softs::FSolverVec3> ParticlePositions = Cloth->GetParticlePositions(Solver);
2374     Вызывает check(ParticlePositions.Num() == AnimationPositions.Num())
2376     Объявляет — const FVec2 AnimDriveStiffness = AnimDriveConstraint->GetStiffness();
2377     Объявляет — const FRealSingle StiffnessOffset = AnimDriveStiffness[0];
2378     Объявляет — const FRealSingle StiffnessRange = AnimDriveStiffness[1] - AnimDriveStiffness[0];
2380     Объявляет — const TSet<int32>* const DebugFilterSet = Context.Filter.VertexSet.IsEmpty() ? nullptr : Cloth->GetVertexSetByName(Solver, Context.Filter.VertexSet);
2381     Объявляет — const int32 Offset = Solver->GetGlobalParticleOffset(ParticleRangeId);
2382     Объявляет — auto ShouldDrawParticle = [&Context, DebugFilterSet, Offset](const int32 Index) { return Private::ShouldDrawParticle(Context.Filter, DebugFilterSet, Index, Offset); };
2387     Цикл — for (int32 Index = 0; Index < ParticlePositions.Num(); ++Index)
2389       Если (ShouldDrawParticle(Index))
2391         Объявляет — const FRealSingle Stiffness = AnimDriveStiffnessMultipliers.IsValidIndex(Index) ? StiffnessOffset + AnimDriveStiffnessMultipliers[Index] * StiffnessRange : StiffnessOffset;
2395         Объявляет — const FVector AnimationPosition = GetWorldPosition(*Solver, AnimationPositions[Index]);
2396         Объявляет — const FVector ParticlePosition = GetWorldPosition(*Solver, ParticlePositions[Index]);
2397         Вызывает DrawLine(Context.PDI, AnimationPosition, ParticlePosition, FLinearColor(FColor::Cyan) * Stiffness)
```

<a id="sym-111764"></a>

## Chaos::FClothVisualizationNoGC::DrawAnimDrive::__anonc1e6f1901a02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2383 · function

```
Chaos::FClothVisualizationNoGC::DrawAnimDrive::__anonc1e6f1901a02(const int32 Index)
```

Лямбда AST · строки 2383–2385

```
2382 Захват лямбды — [&Context, DebugFilterSet, Offset]
2384 Возвращает Private::ShouldDrawParticle(Context.Filter, DebugFilterSet, Index, Offset)
```

<a id="sym-111765"></a>

## Chaos::DrawSpringConstraintColors

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2404 · function

```
void Chaos::DrawSpringConstraintColors(FPrimitiveDrawInterface * PDI,const::Chaos::FClothingSimulationSolver & Solver,const SpringConstraintType * const SpringConstraints,GetEndPointsFuncType GetEndPoints,ShouldDrawConstraintFuncType ShouldDrawConstraint)
```

AST · строки 2404–2456

```
2406 Вызывает check(SpringConstraints)
2408 Объявляет — const TArray<int32>& ConstraintsPerColorStartIndex = SpringConstraints->GetConstraintsPerColorStartIndex();
2409 Если (ConstraintsPerColorStartIndex.Num() > 1)
2411   Объявляет — const int32 ConstraintColorNum = ConstraintsPerColorStartIndex.Num() - 1;
2412   Объявляет — const uint8 HueOffset = 196 / ConstraintColorNum;
2413   Объявляет — auto ConstraintColor = [HueOffset](int32 ColorIndex)->FLinearColor { return FLinearColor::MakeFromHSV8(ColorIndex * HueOffset, 255, 255); };
2419   Цикл — for (int32 ConstraintColorIndex = 0; ConstraintColorIndex < ConstraintColorNum; ++ConstraintColorIndex)
2421     Объявляет — const int32 ColorStart = ConstraintsPerColorStartIndex[ConstraintColorIndex];
2422     Объявляет — const int32 ColorEnd = ConstraintsPerColorStartIndex[ConstraintColorIndex + 1];
2423     Объявляет — const FLinearColor DrawColor = ConstraintColor(ConstraintColorIndex);
2424     Цикл — for (int32 ConstraintIndex = ColorStart; ConstraintIndex < ColorEnd; ++ConstraintIndex)
2426       Если (ShouldDrawConstraint(ConstraintIndex))
2429         Объявляет — Softs::FSolverVec3 P1, P2;
2430         Вызывает GetEndPoints(ConstraintIndex, P1, P2)
2432         Объявляет — const FVec3 Pos0 = GetWorldPosition(Solver, P1);
2433         Объявляет — const FVec3 Pos1 = GetWorldPosition(Solver, P2);
2434         Вызывает DrawLine(PDI, Pos0, Pos1, DrawColor)
2439 Иначе
2441   Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < SpringConstraints->GetConstraints().Num(); ++ConstraintIndex)
2443     Если (ShouldDrawConstraint(ConstraintIndex))
2446       Объявляет — Softs::FSolverVec3 P1, P2;
2447       Вызывает GetEndPoints(ConstraintIndex, P1, P2)
2449       Объявляет — const FVec3 Pos0 = GetWorldPosition(Solver, P1);
2450       Объявляет — const FVec3 Pos1 = GetWorldPosition(Solver, P2);
2452       Вызывает DrawLine(PDI, Pos0, Pos1, FLinearColor::Black)
```

<a id="sym-111766"></a>

## Chaos::DrawSpringConstraintColors::__anonc1e6f1901b02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2415 · function

```
FLinearColor Chaos::DrawSpringConstraintColors::__anonc1e6f1901b02(int32 ColorIndex)
```

Лямбда AST · строки 2415–2417

```
2414 Захват лямбды — [HueOffset]
2416 Возвращает FLinearColor::MakeFromHSV8(ColorIndex * HueOffset, 255, 255)
```

<a id="sym-111767"></a>

## Chaos::DrawSpringConstraintColors

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2459 · function

```
void Chaos::DrawSpringConstraintColors(FPrimitiveDrawInterface * PDI,const TConstArrayView<::Chaos::Softs::FSolverVec3> & Positions,const::Chaos::FClothingSimulationSolver & Solver,const SpringConstraintType * const SpringConstraints,const ShouldDrawConstraintFuncType & ShouldDrawConstraint)
```

AST · строки 2459–2466

```
2461 Вызывает DrawSpringConstraintColors(PDI, Solver, SpringConstraints, [&SpringConstraints, &Positions](const int32 ConstraintIndex, Softs::FSolverVec3& P1, Softs::FSolverVec3& P2) { P1 = Positions[SpringConstraints->GetConstraints()[ConstraintIndex][0]]; P2 = Positions[SpringConstraints->GetConstraints()[ConstraintIndex][1]]; }, ShouldDrawConstraint)
```

<a id="sym-111768"></a>

## Chaos::DrawSpringConstraintColors::__anonc1e6f1901c02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2462 · function

```
Chaos::DrawSpringConstraintColors::__anonc1e6f1901c02(const int32 ConstraintIndex, Softs::FSolverVec3& P1, Softs::FSolverVec3& P2)
```

Лямбда AST · строки 2462–2465

```
2461 Захват лямбды — [&SpringConstraints, &Positions]
2463 Записывает в P1 значение Positions[SpringConstraints->GetConstraints()[ConstraintIndex][0]]
2464 Записывает в P2 значение Positions[SpringConstraints->GetConstraints()[ConstraintIndex][1]]
```

<a id="sym-111769"></a>

## Chaos::DrawStretchBiasConstraints_ParallelGraphColor

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2468 · function

```
void Chaos::DrawStretchBiasConstraints_ParallelGraphColor(const FClothVisualizationNoGC::FDrawContext & Context,const TConstArrayView<::Chaos::Softs::FSolverVec3> & Positions,const::Chaos::FClothingSimulationSolver & Solver,const FMaterialRenderProxy * MaterialRenderProxy,const Softs::FXPBDStretchBiasElementConstraints * const SpringConstraints,const TSet<int32> * const DebugFilterSet,int32 ConstraintToGlobalOffset,int32 ConstraintToLocalOffset)
```

AST · строки 2468–2520

```
2470 Ветка препроцессора — #if WITH_EDITOR
2471   Если (Context.PDI && MaterialRenderProxy)
2473     Объявляет — auto ShouldDrawElement = [&Context, DebugFilterSet, ConstraintToGlobalOffset, ConstraintToLocalOffset](const TVec3<int32>& Element) { return Private::ShouldDrawElement(Context.Filter, DebugFilterSet, Element, ConstraintToGlobalOffset, ConstraintToLocalOffset); };
2478     Объявляет — const TArray<TVec3<int32>>& Constraints = SpringConstraints->GetConstraints();
2479     Объявляет — const TArray<int32>& ConstraintsPerColorStartIndex = SpringConstraints->GetConstraintsPerColorStartIndex();
2481     Объявляет — const int32 ConstraintColorNum = ConstraintsPerColorStartIndex.Num() - 1;
2482     Объявляет — const uint8 HueOffset = 196 / ConstraintColorNum;
2484     Объявляет — auto ConstraintColor = [HueOffset](int32 ColorIndex)->FColor { return FLinearColor::MakeFromHSV8(ColorIndex * HueOffset, 255, 255).ToFColor(true); };
2490     Объявляет — FDynamicMeshBuilder MeshBuilder(Context.PDI->View->GetFeatureLevel());
2491     Объявляет — int32 VertexIndex = 0;
2492     Цикл — for (int32 ConstraintColorIndex = 0; ConstraintColorIndex < ConstraintColorNum; ++ConstraintColorIndex)
2494       Объявляет — const int32 ColorStart = ConstraintsPerColorStartIndex[ConstraintColorIndex];
2495       Объявляет — const int32 ColorEnd = ConstraintsPerColorStartIndex[ConstraintColorIndex + 1];
2496       Объявляет — const FColor DrawColor = ConstraintColor(ConstraintColorIndex);
2497       Цикл — for (int32 ConstraintIndex = ColorStart; ConstraintIndex < ColorEnd; ++ConstraintIndex, VertexIndex += 3)
2499         Объявляет — const TVec3<int32>& Constraint = Constraints[ConstraintIndex];
2500         Если (ShouldDrawElement(Constraint))
2502           Объявляет — const FVector3f Pos0 = FVector3f(Positions[Constraint[0]]);
2503           Объявляет — const FVector3f Pos1 = FVector3f(Positions[Constraint[1]]);
2504           Объявляет — const FVector3f Pos2 = FVector3f(Positions[Constraint[2]]);
2505           Объявляет — const FVector3f Normal = FVector3f::CrossProduct(Pos2 - Pos0, Pos1 - Pos0).GetSafeNormal();
2506           Объявляет — const FVector3f Tangent = ((Pos1 + Pos2) * 0.5f - Pos0).GetSafeNormal();
2508           Вызывает MeshBuilder.AddVertex(FDynamicMeshVertex(Pos0, Tangent, Normal, FVector2f(0.f, 0.f), DrawColor))
2509           Вызывает MeshBuilder.AddVertex(FDynamicMeshVertex(Pos1, Tangent, Normal, FVector2f(0.f, 1.f), DrawColor))
2510           Вызывает MeshBuilder.AddVertex(FDynamicMeshVertex(Pos2, Tangent, Normal, FVector2f(1.f, 1.f), DrawColor))
2511           Вызывает MeshBuilder.AddTriangle(VertexIndex, VertexIndex + 1, VertexIndex + 2)
2516     Объявляет — const FMatrix LocalSimSpaceToWorld = GetLocalSpaceToWorld(Solver);
2517     Вызывает MeshBuilder.Draw(Context.PDI, LocalSimSpaceToWorld, MaterialRenderProxy, Chaos::Private::GetDepthPriority(), false, false)
```

<a id="sym-111770"></a>

## Chaos::DrawStretchBiasConstraints_ParallelGraphColor::__anonc1e6f1901d02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2474 · function

```
Chaos::DrawStretchBiasConstraints_ParallelGraphColor::__anonc1e6f1901d02(const TVec3<int32>& Element)
```

Лямбда AST · строки 2474–2476

```
2473 Захват лямбды — [&Context, DebugFilterSet, ConstraintToGlobalOffset, ConstraintToLocalOffset]
2475 Возвращает Private::ShouldDrawElement(Context.Filter, DebugFilterSet, Element, ConstraintToGlobalOffset, ConstraintToLocalOffset)
```

<a id="sym-111771"></a>

## Chaos::DrawStretchBiasConstraints_ParallelGraphColor::__anonc1e6f1901e02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2486 · function

```
FColor Chaos::DrawStretchBiasConstraints_ParallelGraphColor::__anonc1e6f1901e02(int32 ColorIndex)
```

Лямбда AST · строки 2486–2488

```
2485 Захват лямбды — [HueOffset]
2487 Возвращает FLinearColor::MakeFromHSV8(ColorIndex * HueOffset, 255, 255).ToFColor(true)
```

<a id="sym-111772"></a>

## Chaos::DrawStretchBiasConstraints_WarpWeftStretch

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2522 · function

```
void Chaos::DrawStretchBiasConstraints_WarpWeftStretch(const FClothVisualizationNoGC::FDrawContext & Context,const TConstArrayView<::Chaos::Softs::FSolverVec3> & Positions,const::Chaos::FClothingSimulationSolver & Solver,const FMaterialRenderProxy * MaterialRenderProxy,const Softs::FXPBDStretchBiasElementConstraints * const SpringConstraints,const TSet<int32> * const DebugFilterSet,int32 ConstraintToGlobalOffset,int32 ConstraintToLocalOffset)
```

AST · строки 2522–2614

```
2524 Ветка препроцессора — #if WITH_EDITOR
2525   Если (Context.PDI && MaterialRenderProxy)
2527     Объявляет — auto ShouldDrawElement = [&Context, DebugFilterSet, ConstraintToGlobalOffset, ConstraintToLocalOffset](const TVec3<int32>& Element) { return Private::ShouldDrawElement(Context.Filter, DebugFilterSet, Element, ConstraintToGlobalOffset, ConstraintToLocalOffset); };
2531     Объявляет — const TArray<TVec3<int32>>& Constraints = SpringConstraints->GetConstraints();
2532     Объявляет — const float StretchRangeMinClamped = Private::StretchBiasDrawRangeMin <= Private::StretchBiasDrawRangeMax ? Private::StretchBiasDrawRangeMin : 0.f;
2533     Объявляет — const float StretchRangeMaxClamped = Private::StretchBiasDrawRangeMin <= Private::StretchBiasDrawRangeMax ? Private::StretchBiasDrawRangeMax : 0.f;
2534     Объявляет — const float StretchRange = StretchRangeMaxClamped - StretchRangeMinClamped;
2535     Объявляет — const float StretchRangeInv = StretchRange > UE_KINDA_SMALL_NUMBER ? 1.f / StretchRange : 0.f;
2536     Объявляет — const bool bIsWeftStretch = (Private::EStretchBiasDrawMode)Private::StretchBiasDrawMode == Private::EStretchBiasDrawMode::WeftStretch;
2537     Объявляет — auto ConstraintColor = [bIsWeftStretch, StretchRangeMinClamped, StretchRangeMaxClamped, StretchRangeInv, &Constraints, &Positions, &SpringConstraints](int32 ConstraintIndex, bool& bOutOfRange)->FColor { bOutOfRange = false; // TODO: make these configurable constexpr float OutOfRangeMinHue = 240.f; // blue constexpr float MinHue = 180.f; // cyan constexpr float MaxHue = 60.f; // yellow constexpr float OutOfRangeMaxHue = 0.f; // red constexpr float StretchedValue = 1.f; constexpr float CompressedValue = 0.5; const TVec3<int32>& Constraint = Constraints[ConstraintIndex]; const Softs::FSolverVec3& P0 = Positions[Constraint[0]]; const Softs::FSolverVec3& P1 = Positions[Constraint[1]]; const Softs::FSolverVec3& P2 = Positions[Constraint[2]]; Softs::FSolverVec3 dX_dU, dX_dV; SpringConstraints->CalculateUVStretch(ConstraintIndex, P0, P1, P2, dX_dU, dX_dV); const Softs::FSolverReal Stretch = bIsWeftStretch ? dX_dV.Length() : dX_dU.Length(); const int32 WarpWeftIndex = bIsWeftStretch ? 1 : 0; const Softs::FSolverVec2 StretchScale = SpringConstraints->GetWarpWeftScale(ConstraintIndex); const Softs::FSolverReal RestStretch = SpringConstraints->GetRestStretchLengths()[ConstraintIndex][WarpWeftIndex] * StretchScale[WarpWeftIndex]; const Softs::FSolverReal RestStretchInv = (Softs::FSolverReal)1. / FMath::Max(RestStretch, UE_KINDA_SMALL_NUMBER); const float StretchRatio = (Stretch - RestStretch) * RestStretchInv; if (StretchRatio < StretchRangeMinClamped) { bOutOfRange = true; return FLinearColor(OutOfRangeMinHue, 1.f, StretchRatio < 0 ? CompressedValue : StretchedValue).HSVToLinearRGB().ToFColor(true); } if (StretchRatio > StretchRangeMaxClamped) { bOutOfRange = true; return FLinearColor(OutOfRangeMaxHue, 1.f, StretchRatio < 0 ? CompressedValue : StretchedValue).HSVToLinearRGB().ToFColor(true); } // Convert from [StretchRangeMinClamped, StretchRangeMaxClamped] --> [MinHue, MaxHue] const float Hue = (MinHue + (MaxHue - MinHue) * (StretchRatio - StretchRangeMinClamped) * StretchRangeInv); return FLinearColor(Hue, 1.f, StretchRatio < 0 ? CompressedValue : StretchedValue).HSVToLinearRGB().ToFColor(true); };
2581     Объявляет — FDynamicMeshBuilder MeshBuilder(Context.PDI->View->GetFeatureLevel());
2582     Объявляет — int32 VertexIndex = 0;
2583     Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < Constraints.Num(); ++ConstraintIndex)
2585       Объявляет — const TVec3<int32>& Constraint = Constraints[ConstraintIndex];
2586       Если (ShouldDrawElement(Constraint))
2589         Объявляет — bool bIsOutOfRange;
2590         Объявляет — const FColor DrawColor = ConstraintColor(ConstraintIndex, bIsOutOfRange);
2591         Если (bIsOutOfRange && !Private::bStretchBiasDrawOutOfRange)
2593           Переходит к следующей итерации — continue;
2596         Объявляет — const FVector3f Pos0 = FVector3f(Positions[Constraint[0]]);
2597         Объявляет — const FVector3f Pos1 = FVector3f(Positions[Constraint[1]]);
2598         Объявляет — const FVector3f Pos2 = FVector3f(Positions[Constraint[2]]);
2599         Объявляет — const FVector3f Normal = FVector3f::CrossProduct(Pos2 - Pos0, Pos1 - Pos0).GetSafeNormal();
2600         Объявляет — const FVector3f Tangent = ((Pos1 + Pos2) * 0.5f - Pos0).GetSafeNormal();
2602         Вызывает MeshBuilder.AddVertex(FDynamicMeshVertex(Pos0, Tangent, Normal, FVector2f(0.f, 0.f), DrawColor))
2603         Вызывает MeshBuilder.AddVertex(FDynamicMeshVertex(Pos1, Tangent, Normal, FVector2f(0.f, 1.f), DrawColor))
2604         Вызывает MeshBuilder.AddVertex(FDynamicMeshVertex(Pos2, Tangent, Normal, FVector2f(1.f, 1.f), DrawColor))
2605         Вызывает MeshBuilder.AddTriangle(VertexIndex, VertexIndex + 1, VertexIndex + 2)
2606         Обновляет VertexIndex операцией += с 3
2610     Объявляет — const FMatrix LocalSimSpaceToWorld = GetLocalSpaceToWorld(Solver);
2611     Вызывает MeshBuilder.Draw(Context.PDI, LocalSimSpaceToWorld, MaterialRenderProxy, Chaos::Private::GetDepthPriority(), false, false)
```

<a id="sym-111773"></a>

## Chaos::DrawStretchBiasConstraints_WarpWeftStretch::__anonc1e6f1901f02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2528 · function

```
Chaos::DrawStretchBiasConstraints_WarpWeftStretch::__anonc1e6f1901f02(const TVec3<int32>& Element)
```

Лямбда AST · строки 2528–2530

```
2527 Захват лямбды — [&Context, DebugFilterSet, ConstraintToGlobalOffset, ConstraintToLocalOffset]
2529 Возвращает Private::ShouldDrawElement(Context.Filter, DebugFilterSet, Element, ConstraintToGlobalOffset, ConstraintToLocalOffset)
```

<a id="sym-111774"></a>

## Chaos::DrawStretchBiasConstraints_WarpWeftStretch::__anonc1e6f1902002

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2539 · function

```
FColor Chaos::DrawStretchBiasConstraints_WarpWeftStretch::__anonc1e6f1902002(int32 ConstraintIndex, bool& bOutOfRange)
```

Лямбда AST · строки 2539–2579

```
2538 Захват лямбды — [bIsWeftStretch, StretchRangeMinClamped, StretchRangeMaxClamped, StretchRangeInv, &Constraints, &Positions, &SpringConstraints]
2540 Записывает в bOutOfRange значение false
2543 Объявляет — constexpr float OutOfRangeMinHue = 240.f;
2544 Объявляет — constexpr float MinHue = 180.f;
2545 Объявляет — constexpr float MaxHue = 60.f;
2546 Объявляет — constexpr float OutOfRangeMaxHue = 0.f;
2547 Объявляет — constexpr float StretchedValue = 1.f;
2548 Объявляет — constexpr float CompressedValue = 0.5;
2550 Объявляет — const TVec3<int32>& Constraint = Constraints[ConstraintIndex];
2551 Объявляет — const Softs::FSolverVec3& P0 = Positions[Constraint[0]];
2552 Объявляет — const Softs::FSolverVec3& P1 = Positions[Constraint[1]];
2553 Объявляет — const Softs::FSolverVec3& P2 = Positions[Constraint[2]];
2554 Объявляет — Softs::FSolverVec3 dX_dU, dX_dV;
2555 Вызывает SpringConstraints->CalculateUVStretch(ConstraintIndex, P0, P1, P2, dX_dU, dX_dV)
2556 Объявляет — const Softs::FSolverReal Stretch = bIsWeftStretch ? dX_dV.Length() : dX_dU.Length();
2558 Объявляет — const int32 WarpWeftIndex = bIsWeftStretch ? 1 : 0;
2560 Объявляет — const Softs::FSolverVec2 StretchScale = SpringConstraints->GetWarpWeftScale(ConstraintIndex);
2561 Объявляет — const Softs::FSolverReal RestStretch = SpringConstraints->GetRestStretchLengths()[ConstraintIndex][WarpWeftIndex] * StretchScale[WarpWeftIndex];
2562 Объявляет — const Softs::FSolverReal RestStretchInv = (Softs::FSolverReal)1. / FMath::Max(RestStretch, UE_KINDA_SMALL_NUMBER);
2564 Объявляет — const float StretchRatio = (Stretch - RestStretch) * RestStretchInv;
2565 Если (StretchRatio < StretchRangeMinClamped)
2567   Записывает в bOutOfRange значение true
2568   Возвращает FLinearColor(OutOfRangeMinHue, 1.f, StretchRatio < 0 ? CompressedValue : StretchedValue).HSVToLinearRGB().ToFColor(true)
2570 Если (StretchRatio > StretchRangeMaxClamped)
2572   Записывает в bOutOfRange значение true
2573   Возвращает FLinearColor(OutOfRangeMaxHue, 1.f, StretchRatio < 0 ? CompressedValue : StretchedValue).HSVToLinearRGB().ToFColor(true)
2577 Объявляет — const float Hue = (MinHue + (MaxHue - MinHue) * (StretchRatio - StretchRangeMinClamped) * StretchRangeInv);
2578 Возвращает FLinearColor(Hue, 1.f, StretchRatio < 0 ? CompressedValue : StretchedValue).HSVToLinearRGB().ToFColor(true)
```

<a id="sym-111775"></a>

## Chaos::DrawStretchBiasConstraints_BiasStretch

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2616 · function

```
void Chaos::DrawStretchBiasConstraints_BiasStretch(const FClothVisualizationNoGC::FDrawContext & Context,const TConstArrayView<::Chaos::Softs::FSolverVec3> & Positions,const::Chaos::FClothingSimulationSolver & Solver,const FMaterialRenderProxy * MaterialRenderProxy,const Softs::FXPBDStretchBiasElementConstraints * const SpringConstraints,const TSet<int32> * const DebugFilterSet,int32 ConstraintToGlobalOffset,int32 ConstraintToLocalOffset)
```

AST · строки 2616–2673

```
2619 Ветка препроцессора — #if WITH_EDITOR
2620   Если (Context.PDI && MaterialRenderProxy)
2622     Объявляет — auto ShouldDrawElement = [&Context, DebugFilterSet, ConstraintToGlobalOffset, ConstraintToLocalOffset](const TVec3<int32>& Element) { return Private::ShouldDrawElement(Context.Filter, DebugFilterSet, Element, ConstraintToGlobalOffset, ConstraintToLocalOffset); };
2626     Объявляет — const TArray<TVec3<int32>>& Constraints = SpringConstraints->GetConstraints();
2627     Объявляет — auto ConstraintColor = [&Constraints, &Positions, &SpringConstraints](int32 ConstraintIndex)->FColor { const TVec3<int32>& Constraint = Constraints[ConstraintIndex]; const Softs::FSolverVec3& P0 = Positions[Constraint[0]]; const Softs::FSolverVec3& P1 = Positions[Constraint[1]]; const Softs::FSolverVec3& P2 = Positions[Constraint[2]]; Softs::FSolverVec3 dX_dU, dX_dV; SpringConstraints->CalculateUVStretch(ConstraintIndex, P0, P1, P2, dX_dU, dX_dV); const Softs::FSolverVec3 dX_dU_normalized = dX_dU.GetSafeNormal(); const Softs::FSolverVec3 dX_dV_normalized = dX_dV.GetSafeNormal(); const Softs::FSolverReal Shear = FMath::Abs(Softs::FSolverVec3::DotProduct(dX_dU_normalized, dX_dV_normalized)); constexpr float UndeformedHue = 240.f; // blue constexpr float MaxDeformedHue = 360.f; // red return FLinearColor(UndeformedHue + Shear * (MaxDeformedHue - UndeformedHue), 1.f, 1.f).HSVToLinearRGB().ToFColor(true); };
2646     Объявляет — FDynamicMeshBuilder MeshBuilder(Context.PDI->View->GetFeatureLevel());
2647     Объявляет — int32 VertexIndex = 0;
2648     Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < Constraints.Num(); ++ConstraintIndex)
2650       Объявляет — const TVec3<int32>& Constraint = Constraints[ConstraintIndex];
2651       Если (ShouldDrawElement(Constraint))
2653         Объявляет — const FColor DrawColor = ConstraintColor(ConstraintIndex);
2655         Объявляет — const FVector3f Pos0 = FVector3f(Positions[Constraint[0]]);
2656         Объявляет — const FVector3f Pos1 = FVector3f(Positions[Constraint[1]]);
2657         Объявляет — const FVector3f Pos2 = FVector3f(Positions[Constraint[2]]);
2658         Объявляет — const FVector3f Normal = FVector3f::CrossProduct(Pos2 - Pos0, Pos1 - Pos0).GetSafeNormal();
2659         Объявляет — const FVector3f Tangent = ((Pos1 + Pos2) * 0.5f - Pos0).GetSafeNormal();
2661         Вызывает MeshBuilder.AddVertex(FDynamicMeshVertex(Pos0, Tangent, Normal, FVector2f(0.f, 0.f), DrawColor))
2662         Вызывает MeshBuilder.AddVertex(FDynamicMeshVertex(Pos1, Tangent, Normal, FVector2f(0.f, 1.f), DrawColor))
2663         Вызывает MeshBuilder.AddVertex(FDynamicMeshVertex(Pos2, Tangent, Normal, FVector2f(1.f, 1.f), DrawColor))
2664         Вызывает MeshBuilder.AddTriangle(VertexIndex, VertexIndex + 1, VertexIndex + 2)
2665         Обновляет VertexIndex операцией += с 3
2669     Объявляет — const FMatrix LocalSimSpaceToWorld = GetLocalSpaceToWorld(Solver);
2670     Вызывает MeshBuilder.Draw(Context.PDI, LocalSimSpaceToWorld, MaterialRenderProxy, Chaos::Private::GetDepthPriority(), false, false)
```

<a id="sym-111776"></a>

## Chaos::DrawStretchBiasConstraints_BiasStretch::__anonc1e6f1902102

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2623 · function

```
Chaos::DrawStretchBiasConstraints_BiasStretch::__anonc1e6f1902102(const TVec3<int32>& Element)
```

Лямбда AST · строки 2623–2625

```
2622 Захват лямбды — [&Context, DebugFilterSet, ConstraintToGlobalOffset, ConstraintToLocalOffset]
2624 Возвращает Private::ShouldDrawElement(Context.Filter, DebugFilterSet, Element, ConstraintToGlobalOffset, ConstraintToLocalOffset)
```

<a id="sym-111777"></a>

## Chaos::DrawStretchBiasConstraints_BiasStretch::__anonc1e6f1902202

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2628 · function

```
FColor Chaos::DrawStretchBiasConstraints_BiasStretch::__anonc1e6f1902202(int32 ConstraintIndex)
```

Лямбда AST · строки 2628–2644

```
2627 Захват лямбды — [&Constraints, &Positions, &SpringConstraints]
2629 Объявляет — const TVec3<int32>& Constraint = Constraints[ConstraintIndex];
2630 Объявляет — const Softs::FSolverVec3& P0 = Positions[Constraint[0]];
2631 Объявляет — const Softs::FSolverVec3& P1 = Positions[Constraint[1]];
2632 Объявляет — const Softs::FSolverVec3& P2 = Positions[Constraint[2]];
2633 Объявляет — Softs::FSolverVec3 dX_dU, dX_dV;
2634 Вызывает SpringConstraints->CalculateUVStretch(ConstraintIndex, P0, P1, P2, dX_dU, dX_dV)
2636 Объявляет — const Softs::FSolverVec3 dX_dU_normalized = dX_dU.GetSafeNormal();
2637 Объявляет — const Softs::FSolverVec3 dX_dV_normalized = dX_dV.GetSafeNormal();
2638 Объявляет — const Softs::FSolverReal Shear = FMath::Abs(Softs::FSolverVec3::DotProduct(dX_dU_normalized, dX_dV_normalized));
2640 Объявляет — constexpr float UndeformedHue = 240.f;
2641 Объявляет — constexpr float MaxDeformedHue = 360.f;
2643 Возвращает FLinearColor(UndeformedHue + Shear * (MaxDeformedHue - UndeformedHue), 1.f, 1.f).HSVToLinearRGB().ToFColor(true)
```

<a id="sym-111778"></a>

## Chaos::DrawEdgeAnisotropy

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2676 · function

```
void Chaos::DrawEdgeAnisotropy(const FClothVisualizationNoGC::FDrawContext & Context,const TConstArrayView<::Chaos::Softs::FSolverVec3> & Positions,const::Chaos::FClothingSimulationSolver & Solver,const ConstraintType * const BendingConstraints,ShouldDrawConstraintFuncType ShouldDrawConstraint)
```

AST · строки 2676–2694

```
2678 Объявляет — const auto& Constraints = BendingConstraints->GetConstraints();
2679 Объявляет — const TArray<Softs::FSolverVec3>& WarpWeftBiasBaseMultipliers = BendingConstraints->GetWarpWeftBiasBaseMultipliers();
2681 Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < Constraints.Num(); ++ConstraintIndex)
2683   Если (ShouldDrawConstraint(ConstraintIndex))
2685     Объявляет — const Softs::FSolverVec3& P1 = Positions[Constraints[ConstraintIndex][0]];
2686     Объявляет — const Softs::FSolverVec3& P2 = Positions[Constraints[ConstraintIndex][1]];
2687     Объявляет — const Softs::FSolverVec3& Multiplier = WarpWeftBiasBaseMultipliers[ConstraintIndex];
2689     Объявляет — const FVec3 Pos0 = GetWorldPosition(Solver, P1);
2690     Объявляет — const FVec3 Pos1 = GetWorldPosition(Solver, P2);
2691     Вызывает DrawLine(Context.PDI, Pos0, Pos1, FLinearColor(Multiplier[0], Multiplier[1], Multiplier[2]))
```

<a id="sym-111779"></a>

## Chaos::DrawAxialSpringAnisotropy

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2697 · function

```
void Chaos::DrawAxialSpringAnisotropy(const FClothVisualizationNoGC::FDrawContext & Context,const TConstArrayView<::Chaos::Softs::FSolverVec3> & Positions,const::Chaos::FClothingSimulationSolver & Solver,const ConstraintType * const AxialConstraints,const TSet<int32> * const DebugFilterSet,int32 ConstraintToGlobalOffset,int32 ConstraintToLocalOffset)
```

AST · строки 2697–2721

```
2699 Объявляет — auto ShouldDrawElement = [&Context, DebugFilterSet, ConstraintToGlobalOffset, ConstraintToLocalOffset](const TVec3<int32>& Element) { return Private::ShouldDrawElement(Context.Filter, DebugFilterSet, Element, ConstraintToGlobalOffset, ConstraintToLocalOffset); };
2703 Объявляет — const TArray<TVec3<int32>>& Constraints = AxialConstraints->GetConstraints();
2704 Объявляет — const TArray<Softs::FSolverVec3>& WarpWeftBiasBaseMultipliers = AxialConstraints->GetWarpWeftBiasBaseMultipliers();
2705 Объявляет — const TArray<Softs::FSolverReal>& Barys = AxialConstraints->GetBarys();
2706 Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < Constraints.Num(); ++ConstraintIndex)
2708   Если (ShouldDrawElement(Constraints[ConstraintIndex]))
2710     Объявляет — const Softs::FSolverVec3& P1 = Positions[Constraints[ConstraintIndex][0]];
2711     Объявляет — const Softs::FSolverVec3& P2 = Positions[Constraints[ConstraintIndex][1]];
2712     Объявляет — const Softs::FSolverVec3& P3 = Positions[Constraints[ConstraintIndex][2]];
2713     Объявляет — const Softs::FSolverVec3 P = Barys[ConstraintIndex] * P2 + ((FSolverReal)1. - Barys[ConstraintIndex]) * P3;
2714     Объявляет — const Softs::FSolverVec3& Multiplier = WarpWeftBiasBaseMultipliers[ConstraintIndex];
2716     Объявляет — const FVec3 Pos0 = GetWorldPosition(Solver, P1);
2717     Объявляет — const FVec3 Pos1 = GetWorldPosition(Solver, P);
2718     Вызывает DrawLine(Context.PDI, Pos0, Pos1, FLinearColor(Multiplier[0], Multiplier[1], Multiplier[2]))
```

<a id="sym-111780"></a>

## Chaos::DrawAxialSpringAnisotropy::__anonc1e6f1902302

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2700 · function

```
Chaos::DrawAxialSpringAnisotropy::__anonc1e6f1902302(const TVec3<int32>& Element)
```

Лямбда AST · строки 2700–2702

```
2699 Захват лямбды — [&Context, DebugFilterSet, ConstraintToGlobalOffset, ConstraintToLocalOffset]
2701 Возвращает Private::ShouldDrawElement(Context.Filter, DebugFilterSet, Element, ConstraintToGlobalOffset, ConstraintToLocalOffset)
```

<a id="sym-111781"></a>

## Chaos::DrawAxialSpringConstraintColors

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2724 · function

```
void Chaos::DrawAxialSpringConstraintColors(const FClothVisualizationNoGC::FDrawContext & Context,const TConstArrayView<::Chaos::Softs::FSolverVec3> & Positions,const::Chaos::FClothingSimulationSolver & Solver,const SpringConstraintType * const SpringConstraints,const ShouldDrawConstraintFuncType & ShouldDrawConstraint)
```

AST · строки 2724–2734

```
2726 Вызывает DrawSpringConstraintColors(Context.PDI, Solver, SpringConstraints, [&SpringConstraints, &Positions](const int32 ConstraintIndex, Softs::FSolverVec3& P1, Softs::FSolverVec3& P2) { P1 = Positions[SpringConstraints->GetConstraints()[ConstraintIndex][0]]; const Softs::FSolverReal Bary = SpringConstraints->GetBarys()[ConstraintIndex]; P2 = Bary * Positions[SpringConstraints->GetConstraints()[ConstraintIndex][1]] + ((FSolverReal)1. - Bary)* Positions[SpringConstraints->GetConstraints()[ConstraintIndex][2]]; }, ShouldDrawConstraint)
```

<a id="sym-111782"></a>

## Chaos::DrawAxialSpringConstraintColors::__anonc1e6f1902402

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2728 · function

```
Chaos::DrawAxialSpringConstraintColors::__anonc1e6f1902402(const int32 ConstraintIndex, Softs::FSolverVec3& P1, Softs::FSolverVec3& P2)
```

Лямбда AST · строки 2728–2733

```
2727 Захват лямбды — [&SpringConstraints, &Positions]
2729 Записывает в P1 значение Positions[SpringConstraints->GetConstraints()[ConstraintIndex][0]]
2730 Объявляет — const Softs::FSolverReal Bary = SpringConstraints->GetBarys()[ConstraintIndex];
2732 Записывает в P2 значение Bary * Positions[SpringConstraints->GetConstraints()[ConstraintIndex][1]] + ((FSolverReal)1. - Bary)* Positions[SpringConstraints->GetConstraints()[ConstraintIndex][2]]
```

<a id="sym-111783"></a>

## Chaos::FClothVisualizationNoGC::DrawEdgeConstraint

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2736 · function

```
void Chaos::FClothVisualizationNoGC::DrawEdgeConstraint(const FDrawContext & Context) const
```

AST с фрагментами · строки 2736–2833

```
2738 Если (!Solver)
2740   Завершает вызов без значения
2742 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
2744   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
2745   Если (ParticleRangeId == INDEX_NONE)
2747     Переходит к следующей итерации — continue;
2750   Объявляет — const FClothConstraints& ClothConstraints = Solver->GetClothConstraints(ParticleRangeId);
2753   Объявляет — const TConstArrayView<Softs::FSolverVec3> Positions = Solver->IsLegacySolver() ? TConstArrayView<Softs::FSolverVec3>(Solver->GetParticleXs()) : Solver->GetParticleXsView(ParticleRangeId);
2754   Объявляет — const int32 Offset = Solver->IsLegacySolver() ? ParticleRangeId : 0;
2755   Объявляет — const TSet<int32>* const DebugFilterSet = Context.Filter.VertexSet.IsEmpty() ? nullptr : Cloth->GetVertexSetByName(Solver, Context.Filter.VertexSet);
2756   Объявляет — const int32 GlobalParticleOffset = Solver->GetGlobalParticleOffset(ParticleRangeId);
2758   Если (const Softs::FPBDEdgeSpringConstraints* const EdgeConstraints = ClothConstraints.GetEdgeSpringConstraints().Get())
2760     Вызывает DrawSpringConstraintColors(Context.PDI, Positions, *Solver, EdgeConstraints, [&Context, EdgeConstraints, DebugFilterSet, GlobalParticleOffset, Offset](int32 ConstraintIndex) { const TVec2<int32>& Constraint = EdgeConstraints->GetConstraints()[ConstraintIndex]; return Private::ShouldDrawConstraint2(Context.Filter, DebugFilterSet, Constraint, GlobalParticleOffset - Offset, -Offset); })
2768   Если (const Softs::FXPBDEdgeSpringConstraints* const EdgeConstraints = ClothConstraints.GetXEdgeSpringConstraints().Get())
2770     Вызывает DrawSpringConstraintColors(Context.PDI, Positions, *Solver, EdgeConstraints, [&Context, EdgeConstraints, DebugFilterSet, GlobalParticleOffset, Offset](int32 ConstraintIndex) { const TVec2<int32>& Constraint = EdgeConstraints->GetConstraints()[ConstraintIndex]; return Private::ShouldDrawConstraint2(Context.Filter, DebugFilterSet, Constraint, GlobalParticleOffset - Offset, -Offset); })
2778   Если (const Softs::FXPBDAnisotropicSpringConstraints* const AnisoSpringConstraints = ClothConstraints.GetXAnisoSpringConstraints().Get())
2780     Выбор ветви — switch ((Private::EAnisoSpringDrawMode)Private::AnisoSpringDrawMode)
2782       Ветка Private::EAnisoSpringDrawMode::Anisotropy
2783         Вызывает DrawEdgeAnisotropy(Context, Positions, *Solver, &AnisoSpringConstraints->GetEdgeConstraints(), [&Context, AnisoSpringConstraints, DebugFilterSet, GlobalParticleOffset, Offset](int32 ConstraintIndex) { const TVec2<int32>& Constraint = AnisoSpringConstraints->GetEdgeConstraints().GetConstraints()[ConstraintIndex]; return Private::ShouldDrawConstraint2(Context.Filter, DebugFilterSet, Constraint, GlobalParticleOffset - Offset, -Offset); })
2789         Вызывает DrawAxialSpringAnisotropy(Context, Positions, *Solver, &AnisoSpringConstraints->GetAxialConstraints(), DebugFilterSet, GlobalParticleOffset - Offset, -Offset)
2790         Выходит из ближайшего цикла или switch — break;
2791       Ветка Private::EAnisoSpringDrawMode::ParallelGraphColor
2792       Ветка default
2793         Вызывает DrawSpringConstraintColors(Context.PDI, Positions, *Solver, &AnisoSpringConstraints->GetEdgeConstraints(), [&Context, AnisoSpringConstraints, DebugFilterSet, GlobalParticleOffset, Offset](int32 ConstraintIndex) { const TVec2<int32>& Constraint = AnisoSpringConstraints->GetEdgeConstraints().GetConstraints()[ConstraintIndex]; return Private::ShouldDrawConstraint2(Context.Filter, DebugFilterSet, Constraint, GlobalParticleOffset - Offset, -Offset); })
2799         Вызывает DrawAxialSpringConstraintColors(Context, Positions, *Solver, &AnisoSpringConstraints->GetAxialConstraints(), [&Context, AnisoSpringConstraints, DebugFilterSet, GlobalParticleOffset, Offset](int32 ConstraintIndex) { const TVec3<int32>& Constraint = AnisoSpringConstraints->GetAxialConstraints().GetConstraints()[ConstraintIndex]; return Private::ShouldDrawElement(Context.Filter, DebugFilterSet, Constraint, GlobalParticleOffset - Offset, -Offset); })
2805         Выходит из ближайшего цикла или switch — break;
2809   Если (const Softs::FXPBDStretchBiasElementConstraints* const StretchConstraints = ClothConstraints.GetXStretchBiasConstraints().Get())
2811     Фрагмент с неоднозначным синтаксисом — const FMaterialRenderProxy* MaterialRenderProxy =
2812     Ветка препроцессора — #if WITH_EDITOR
2813       Вызывает FMaterials::GetInstance().GetClothMaterialColor()->GetRenderProxy()
2814       Ветка препроцессора — #else
2815         Операция — nullptr
2817     Выбор ветви — switch ((Private::EStretchBiasDrawMode)Private::StretchBiasDrawMode)
2819       Ветка Private::EStretchBiasDrawMode::WarpStretch
2820       Ветка Private::EStretchBiasDrawMode::WeftStretch
2821         Вызывает DrawStretchBiasConstraints_WarpWeftStretch(Context, Positions, *Solver, MaterialRenderProxy, StretchConstraints, DebugFilterSet, GlobalParticleOffset - Offset, -Offset)
2822         Выходит из ближайшего цикла или switch — break;
2823       Ветка Private::EStretchBiasDrawMode::BiasStretch
2824         Вызывает DrawStretchBiasConstraints_BiasStretch(Context, Positions, *Solver, MaterialRenderProxy, StretchConstraints, DebugFilterSet, GlobalParticleOffset - Offset, -Offset)
2825         Выходит из ближайшего цикла или switch — break;
2826       Ветка Private::EStretchBiasDrawMode::ParallelGraphColor
2827       Ветка default
2828         Вызывает DrawStretchBiasConstraints_ParallelGraphColor(Context, Positions, *Solver, MaterialRenderProxy, StretchConstraints, DebugFilterSet, GlobalParticleOffset - Offset, -Offset)
```

<a id="sym-111784"></a>

## Chaos::FClothVisualizationNoGC::DrawEdgeConstraint::__anonc1e6f1902502

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2762 · function

```
Chaos::FClothVisualizationNoGC::DrawEdgeConstraint::__anonc1e6f1902502(int32 ConstraintIndex)
```

Лямбда AST · строки 2762–2765

```
2761 Захват лямбды — [&Context, EdgeConstraints, DebugFilterSet, GlobalParticleOffset, Offset]
2763 Объявляет — const TVec2<int32>& Constraint = EdgeConstraints->GetConstraints()[ConstraintIndex];
2764 Возвращает Private::ShouldDrawConstraint2(Context.Filter, DebugFilterSet, Constraint, GlobalParticleOffset - Offset, -Offset)
```

<a id="sym-111785"></a>

## Chaos::FClothVisualizationNoGC::DrawEdgeConstraint::__anonc1e6f1902602

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2772 · function

```
Chaos::FClothVisualizationNoGC::DrawEdgeConstraint::__anonc1e6f1902602(int32 ConstraintIndex)
```

Лямбда AST · строки 2772–2775

```
2771 Захват лямбды — [&Context, EdgeConstraints, DebugFilterSet, GlobalParticleOffset, Offset]
2773 Объявляет — const TVec2<int32>& Constraint = EdgeConstraints->GetConstraints()[ConstraintIndex];
2774 Возвращает Private::ShouldDrawConstraint2(Context.Filter, DebugFilterSet, Constraint, GlobalParticleOffset - Offset, -Offset)
```

<a id="sym-111786"></a>

## Chaos::FClothVisualizationNoGC::DrawEdgeConstraint::__anonc1e6f1902702

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2785 · function

```
Chaos::FClothVisualizationNoGC::DrawEdgeConstraint::__anonc1e6f1902702(int32 ConstraintIndex)
```

Лямбда AST · строки 2785–2788

```
2784 Захват лямбды — [&Context, AnisoSpringConstraints, DebugFilterSet, GlobalParticleOffset, Offset]
2786 Объявляет — const TVec2<int32>& Constraint = AnisoSpringConstraints->GetEdgeConstraints().GetConstraints()[ConstraintIndex];
2787 Возвращает Private::ShouldDrawConstraint2(Context.Filter, DebugFilterSet, Constraint, GlobalParticleOffset - Offset, -Offset)
```

<a id="sym-111787"></a>

## Chaos::FClothVisualizationNoGC::DrawEdgeConstraint::__anonc1e6f1902802

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2795 · function

```
Chaos::FClothVisualizationNoGC::DrawEdgeConstraint::__anonc1e6f1902802(int32 ConstraintIndex)
```

Лямбда AST · строки 2795–2798

```
2794 Захват лямбды — [&Context, AnisoSpringConstraints, DebugFilterSet, GlobalParticleOffset, Offset]
2796 Объявляет — const TVec2<int32>& Constraint = AnisoSpringConstraints->GetEdgeConstraints().GetConstraints()[ConstraintIndex];
2797 Возвращает Private::ShouldDrawConstraint2(Context.Filter, DebugFilterSet, Constraint, GlobalParticleOffset - Offset, -Offset)
```

<a id="sym-111788"></a>

## Chaos::FClothVisualizationNoGC::DrawEdgeConstraint::__anonc1e6f1902902

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2801 · function

```
Chaos::FClothVisualizationNoGC::DrawEdgeConstraint::__anonc1e6f1902902(int32 ConstraintIndex)
```

Лямбда AST · строки 2801–2804

```
2800 Захват лямбды — [&Context, AnisoSpringConstraints, DebugFilterSet, GlobalParticleOffset, Offset]
2802 Объявляет — const TVec3<int32>& Constraint = AnisoSpringConstraints->GetAxialConstraints().GetConstraints()[ConstraintIndex];
2803 Возвращает Private::ShouldDrawElement(Context.Filter, DebugFilterSet, Constraint, GlobalParticleOffset - Offset, -Offset)
```

<a id="sym-111789"></a>

## Chaos::DrawBendingElementBuckleStatus

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2835 · function

```
void Chaos::DrawBendingElementBuckleStatus(const FClothVisualizationNoGC::FDrawContext & Context,const TConstArrayView<::Chaos::Softs::FSolverVec3> & Positions,const::Chaos::FClothingSimulationSolver & Solver,const::Chaos::Softs::FPBDBendingConstraintsBase * const BendingConstraints,const TSet<int32> * const DebugFilterSet,int32 ConstraintToGlobalOffset,int32 ConstraintToLocalOffset)
```

AST · строки 2835–2860

```
2837 Объявляет — const TArray<TVec4<int32>>& Constraints = BendingConstraints->GetConstraints();
2838 Объявляет — const TArray<bool>& IsBuckled = BendingConstraints->GetIsBuckled();
2840 Объявляет — auto ShouldDrawConstraint4 = [&Context, DebugFilterSet, ConstraintToGlobalOffset, ConstraintToLocalOffset](const TVec4<int32>& Element) { return Private::ShouldDrawConstraint4(Context.Filter, DebugFilterSet, Element, ConstraintToGlobalOffset, ConstraintToLocalOffset); };
2846 Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < Constraints.Num(); ++ConstraintIndex)
2848   Если (ShouldDrawConstraint4(Constraints[ConstraintIndex]))
2850     Объявляет — const Softs::FSolverVec3& P1 = Positions[Constraints[ConstraintIndex][0]];
2851     Объявляет — const Softs::FSolverVec3& P2 = Positions[Constraints[ConstraintIndex][1]];
2853     Объявляет — const bool bIsBuckled = IsBuckled.IsValidIndex(ConstraintIndex) ? IsBuckled[ConstraintIndex] : false;
2855     Объявляет — const FVec3 Pos0 = GetWorldPosition(Solver, P1);
2856     Объявляет — const FVec3 Pos1 = GetWorldPosition(Solver, P2);
2857     Вызывает DrawLine(Context.PDI, Pos0, Pos1, bIsBuckled ? FLinearColor::Red : FLinearColor::Blue)
```

<a id="sym-111790"></a>

## Chaos::DrawBendingElementBuckleStatus::__anonc1e6f1902a02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2841 · function

```
Chaos::DrawBendingElementBuckleStatus::__anonc1e6f1902a02(const TVec4<int32>& Element)
```

Лямбда AST · строки 2841–2843

```
2840 Захват лямбды — [&Context, DebugFilterSet, ConstraintToGlobalOffset, ConstraintToLocalOffset]
2842 Возвращает Private::ShouldDrawConstraint4(Context.Filter, DebugFilterSet, Element, ConstraintToGlobalOffset, ConstraintToLocalOffset)
```

<a id="sym-111791"></a>

## Chaos::DrawBendingElementRestAngle

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2864 · function

```
void Chaos::DrawBendingElementRestAngle(const FClothVisualizationNoGC::FDrawContext & Context,const TConstArrayView<::Chaos::Softs::FSolverVec3> & Positions,const::Chaos::FClothingSimulationSolver & Solver,const::Chaos::Softs::FPBDBendingConstraintsBase * const BendingConstraints,const TSet<int32> * const DebugFilterSet,int32 ConstraintToGlobalOffset,int32 ConstraintToLocalOffset)
```

AST · строки 2864–2887

```
2866 Объявляет — const TArray<TVec4<int32>>& Constraints = BendingConstraints->GetConstraints();
2867 Объявляет — const TArray<Softs::FSolverReal>& RestAngles = BendingConstraints->GetRestAngles();
2869 Объявляет — auto ShouldDrawConstraint4 = [&Context, DebugFilterSet, ConstraintToGlobalOffset, ConstraintToLocalOffset](const TVec4<int32>& Element) { return Private::ShouldDrawConstraint4(Context.Filter, DebugFilterSet, Element, ConstraintToGlobalOffset, ConstraintToLocalOffset); };
2873 Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < Constraints.Num(); ++ConstraintIndex)
2875   Если (ShouldDrawConstraint4(Constraints[ConstraintIndex]))
2877     Объявляет — const Softs::FSolverVec3& P1 = Positions[Constraints[ConstraintIndex][0]];
2878     Объявляет — const Softs::FSolverVec3& P2 = Positions[Constraints[ConstraintIndex][1]];
2879     Объявляет — const Softs::FSolverReal RestAngle = RestAngles[ConstraintIndex];
2880     Объявляет — const uint8 ColorSat = (uint8)FMath::Clamp(FMath::Abs(RestAngle) / UE_PI * 256, 0, 255);
2882     Объявляет — const FVec3 Pos0 = GetWorldPosition(Solver, P1);
2883     Объявляет — const FVec3 Pos1 = GetWorldPosition(Solver, P2);
2884     Вызывает DrawLine(Context.PDI, Pos0, Pos1, FLinearColor::MakeFromHSV8(RestAngle > 0 ? 170 : 0, ColorSat, 255))
```

<a id="sym-111792"></a>

## Chaos::DrawBendingElementRestAngle::__anonc1e6f1902b02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2870 · function

```
Chaos::DrawBendingElementRestAngle::__anonc1e6f1902b02(const TVec4<int32>& Element)
```

Лямбда AST · строки 2870–2872

```
2869 Захват лямбды — [&Context, DebugFilterSet, ConstraintToGlobalOffset, ConstraintToLocalOffset]
2871 Возвращает Private::ShouldDrawConstraint4(Context.Filter, DebugFilterSet, Element, ConstraintToGlobalOffset, ConstraintToLocalOffset)
```

<a id="sym-111793"></a>

## Chaos::FClothVisualizationNoGC::DrawBendingConstraint

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2889 · function

```
void Chaos::FClothVisualizationNoGC::DrawBendingConstraint(const FDrawContext & Context) const
```

AST · строки 2889–3007

```
2891 Если (!Solver)
2893   Завершает вызов без значения
2896 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
2898   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
2899   Если (ParticleRangeId == INDEX_NONE)
2901     Переходит к следующей итерации — continue;
2904   Объявляет — const FClothConstraints& ClothConstraints = Solver->GetClothConstraints(ParticleRangeId);
2908   Объявляет — const TConstArrayView<Softs::FSolverVec3> Positions = Solver->IsLegacySolver() ? TConstArrayView<Softs::FSolverVec3>(Solver->GetParticleXs()) : Solver->GetParticleXsView(ParticleRangeId);
2909   Объявляет — const int32 Offset = Solver->IsLegacySolver() ? ParticleRangeId : 0;
2910   Объявляет — const TSet<int32>* const DebugFilterSet = Context.Filter.VertexSet.IsEmpty() ? nullptr : Cloth->GetVertexSetByName(Solver, Context.Filter.VertexSet);
2911   Объявляет — const int32 GlobalParticleOffset = Solver->GetGlobalParticleOffset(ParticleRangeId);
2913   Если (const Softs::FPBDBendingSpringConstraints* const BendingConstraints = ClothConstraints.GetBendingSpringConstraints().Get())
2915     Вызывает DrawSpringConstraintColors(Context.PDI, Positions, *Solver, BendingConstraints, [&Context, BendingConstraints, DebugFilterSet, GlobalParticleOffset, Offset](int32 ConstraintIndex) { const TVec2<int32>& Constraint = BendingConstraints->GetConstraints()[ConstraintIndex]; return Private::ShouldDrawConstraint2(Context.Filter, DebugFilterSet, Constraint, GlobalParticleOffset - Offset, -Offset); })
2923   Если (const Softs::FXPBDBendingSpringConstraints* const BendingConstraints = ClothConstraints.GetXBendingSpringConstraints().Get())
2925     Вызывает DrawSpringConstraintColors(Context.PDI, Positions, *Solver, BendingConstraints, [&Context, BendingConstraints, DebugFilterSet, GlobalParticleOffset, Offset](int32 ConstraintIndex) { const TVec2<int32>& Constraint = BendingConstraints->GetConstraints()[ConstraintIndex]; return Private::ShouldDrawConstraint2(Context.Filter, DebugFilterSet, Constraint, GlobalParticleOffset - Offset, -Offset); })
2933   Если (const Softs::FPBDBendingConstraints* const BendingConstraints = ClothConstraints.GetBendingElementConstraints().Get())
2935     Выбор ветви — switch ((Private::EBendingDrawMode)Private::BendingDrawMode)
2937       Ветка Private::EBendingDrawMode::RestAngle
2938         Вызывает DrawBendingElementRestAngle(Context, Positions, *Solver, BendingConstraints, DebugFilterSet, GlobalParticleOffset - Offset, -Offset)
2939         Выходит из ближайшего цикла или switch — break;
2940       Ветка Private::EBendingDrawMode::ParallelGraphColor
2941         Вызывает DrawSpringConstraintColors(Context.PDI, Positions, *Solver, BendingConstraints, [&Context, BendingConstraints, DebugFilterSet, GlobalParticleOffset, Offset](int32 ConstraintIndex) { const TVec4<int32>& Constraint = BendingConstraints->GetConstraints()[ConstraintIndex]; return Private::ShouldDrawConstraint4(Context.Filter, DebugFilterSet, Constraint, GlobalParticleOffset - Offset, -Offset); })
2947         Выходит из ближайшего цикла или switch — break;
2948       Ветка Private::EBendingDrawMode::BuckleStatus
2949       Ветка default
2950         Вызывает DrawBendingElementBuckleStatus(Context, Positions, *Solver, BendingConstraints, DebugFilterSet, GlobalParticleOffset - Offset, -Offset)
2951         Выходит из ближайшего цикла или switch — break;
2955   Если (const Softs::FXPBDBendingConstraints* const BendingConstraints = ClothConstraints.GetXBendingElementConstraints().Get())
2957     Выбор ветви — switch ((Private::EBendingDrawMode)Private::BendingDrawMode)
2959       Ветка Private::EBendingDrawMode::RestAngle
2960         Вызывает DrawBendingElementRestAngle(Context, Positions, *Solver, BendingConstraints, DebugFilterSet, GlobalParticleOffset - Offset, -Offset)
2961         Выходит из ближайшего цикла или switch — break;
2962       Ветка Private::EBendingDrawMode::ParallelGraphColor
2963         Вызывает DrawSpringConstraintColors(Context.PDI, Positions, *Solver, BendingConstraints, [&Context, BendingConstraints, DebugFilterSet, GlobalParticleOffset, Offset](int32 ConstraintIndex) { const TVec4<int32>& Constraint = BendingConstraints->GetConstraints()[ConstraintIndex]; return Private::ShouldDrawConstraint4(Context.Filter, DebugFilterSet, Constraint, GlobalParticleOffset - Offset, -Offset); })
2969         Выходит из ближайшего цикла или switch — break;
2970       Ветка Private::EBendingDrawMode::BuckleStatus
2971       Ветка default
2972         Вызывает DrawBendingElementBuckleStatus(Context, Positions, *Solver, BendingConstraints, DebugFilterSet, GlobalParticleOffset - Offset, -Offset)
2973         Выходит из ближайшего цикла или switch — break;
2977   Если (const Softs::FXPBDAnisotropicBendingConstraints* const BendingConstraints = ClothConstraints.GetXAnisoBendingElementConstraints().Get())
2979     Выбор ветви — switch ((Private::EBendingDrawMode)Private::BendingDrawMode)
2981       Ветка Private::EBendingDrawMode::RestAngle
2982         Вызывает DrawBendingElementRestAngle(Context, Positions, *Solver, BendingConstraints, DebugFilterSet, GlobalParticleOffset - Offset, -Offset)
2983         Выходит из ближайшего цикла или switch — break;
2984       Ветка Private::EBendingDrawMode::ParallelGraphColor
2985         Вызывает DrawSpringConstraintColors(Context.PDI, Positions, *Solver, BendingConstraints, [&Context, BendingConstraints, DebugFilterSet, GlobalParticleOffset, Offset](int32 ConstraintIndex) { const TVec4<int32>& Constraint = BendingConstraints->GetConstraints()[ConstraintIndex]; return Private::ShouldDrawConstraint4(Context.Filter, DebugFilterSet, Constraint, GlobalParticleOffset - Offset, -Offset); })
2991         Выходит из ближайшего цикла или switch — break;
2992       Ветка Private::EBendingDrawMode::Anisotropy
2993         Вызывает DrawEdgeAnisotropy(Context, Positions, *Solver, BendingConstraints, [&Context, BendingConstraints, DebugFilterSet, GlobalParticleOffset, Offset](int32 ConstraintIndex) { const TVec4<int32>& Constraint = BendingConstraints->GetConstraints()[ConstraintIndex]; return Private::ShouldDrawConstraint4(Context.Filter, DebugFilterSet, Constraint, GlobalParticleOffset - Offset, -Offset); })
2999         Выходит из ближайшего цикла или switch — break;
3000       Ветка Private::EBendingDrawMode::BuckleStatus
3001       Ветка default
3002         Вызывает DrawBendingElementBuckleStatus(Context, Positions, *Solver, BendingConstraints, DebugFilterSet, GlobalParticleOffset - Offset, -Offset)
3003         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-111794"></a>

## Chaos::FClothVisualizationNoGC::DrawBendingConstraint::__anonc1e6f1902c02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2917 · function

```
Chaos::FClothVisualizationNoGC::DrawBendingConstraint::__anonc1e6f1902c02(int32 ConstraintIndex)
```

Лямбда AST · строки 2917–2920

```
2916 Захват лямбды — [&Context, BendingConstraints, DebugFilterSet, GlobalParticleOffset, Offset]
2918 Объявляет — const TVec2<int32>& Constraint = BendingConstraints->GetConstraints()[ConstraintIndex];
2919 Возвращает Private::ShouldDrawConstraint2(Context.Filter, DebugFilterSet, Constraint, GlobalParticleOffset - Offset, -Offset)
```

<a id="sym-111795"></a>

## Chaos::FClothVisualizationNoGC::DrawBendingConstraint::__anonc1e6f1902d02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2927 · function

```
Chaos::FClothVisualizationNoGC::DrawBendingConstraint::__anonc1e6f1902d02(int32 ConstraintIndex)
```

Лямбда AST · строки 2927–2930

```
2926 Захват лямбды — [&Context, BendingConstraints, DebugFilterSet, GlobalParticleOffset, Offset]
2928 Объявляет — const TVec2<int32>& Constraint = BendingConstraints->GetConstraints()[ConstraintIndex];
2929 Возвращает Private::ShouldDrawConstraint2(Context.Filter, DebugFilterSet, Constraint, GlobalParticleOffset - Offset, -Offset)
```

<a id="sym-111796"></a>

## Chaos::FClothVisualizationNoGC::DrawBendingConstraint::__anonc1e6f1902e02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2943 · function

```
Chaos::FClothVisualizationNoGC::DrawBendingConstraint::__anonc1e6f1902e02(int32 ConstraintIndex)
```

Лямбда AST · строки 2943–2946

```
2942 Захват лямбды — [&Context, BendingConstraints, DebugFilterSet, GlobalParticleOffset, Offset]
2944 Объявляет — const TVec4<int32>& Constraint = BendingConstraints->GetConstraints()[ConstraintIndex];
2945 Возвращает Private::ShouldDrawConstraint4(Context.Filter, DebugFilterSet, Constraint, GlobalParticleOffset - Offset, -Offset)
```

<a id="sym-111797"></a>

## Chaos::FClothVisualizationNoGC::DrawBendingConstraint::__anonc1e6f1902f02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2965 · function

```
Chaos::FClothVisualizationNoGC::DrawBendingConstraint::__anonc1e6f1902f02(int32 ConstraintIndex)
```

Лямбда AST · строки 2965–2968

```
2964 Захват лямбды — [&Context, BendingConstraints, DebugFilterSet, GlobalParticleOffset, Offset]
2966 Объявляет — const TVec4<int32>& Constraint = BendingConstraints->GetConstraints()[ConstraintIndex];
2967 Возвращает Private::ShouldDrawConstraint4(Context.Filter, DebugFilterSet, Constraint, GlobalParticleOffset - Offset, -Offset)
```

<a id="sym-111798"></a>

## Chaos::FClothVisualizationNoGC::DrawBendingConstraint::__anonc1e6f1903002

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2987 · function

```
Chaos::FClothVisualizationNoGC::DrawBendingConstraint::__anonc1e6f1903002(int32 ConstraintIndex)
```

Лямбда AST · строки 2987–2990

```
2986 Захват лямбды — [&Context, BendingConstraints, DebugFilterSet, GlobalParticleOffset, Offset]
2988 Объявляет — const TVec4<int32>& Constraint = BendingConstraints->GetConstraints()[ConstraintIndex];
2989 Возвращает Private::ShouldDrawConstraint4(Context.Filter, DebugFilterSet, Constraint, GlobalParticleOffset - Offset, -Offset)
```

<a id="sym-111799"></a>

## Chaos::FClothVisualizationNoGC::DrawBendingConstraint::__anonc1e6f1903102

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 2995 · function

```
Chaos::FClothVisualizationNoGC::DrawBendingConstraint::__anonc1e6f1903102(int32 ConstraintIndex)
```

Лямбда AST · строки 2995–2998

```
2994 Захват лямбды — [&Context, BendingConstraints, DebugFilterSet, GlobalParticleOffset, Offset]
2996 Объявляет — const TVec4<int32>& Constraint = BendingConstraints->GetConstraints()[ConstraintIndex];
2997 Возвращает Private::ShouldDrawConstraint4(Context.Filter, DebugFilterSet, Constraint, GlobalParticleOffset - Offset, -Offset)
```

<a id="sym-111800"></a>

## Chaos::FClothVisualizationNoGC::DrawLongRangeConstraint

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 3009 · function

```
void Chaos::FClothVisualizationNoGC::DrawLongRangeConstraint(const FDrawContext & Context) const
```

AST · строки 3009–3104

```
3011 Если (!Solver)
3013   Завершает вызов без значения
3016 Объявляет — auto PseudoRandomColor = [](int32 NumColorRotations) -> FLinearColor { static const uint8 Spread = 157; // Prime number that gives a good spread of colors without getting too similar as a rand might do. uint8 Seed = Spread; for (int32 i = 0; i < NumColorRotations; ++i) { Seed += Spread; } return FLinearColor::MakeFromHSV8(Seed, 160, 128); };
3028 Объявляет — auto Darken = [](const FLinearColor& Color) -> FLinearColor { FLinearColor ColorHSV = Color.LinearRGBToHSV(); ColorHSV.B *= .5f; return ColorHSV.HSVToLinearRGB(); };
3036 Объявляет — int32 ColorOffset = 0;
3038 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
3040   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
3041   Если (ParticleRangeId == INDEX_NONE)
3043     Переходит к следующей итерации — continue;
3046   Объявляет — const FClothConstraints& ClothConstraints = Solver->GetClothConstraints(ParticleRangeId);
3047   Объявляет — const TConstArrayView<Softs::FSolverVec3> Positions = Cloth->GetParticlePositions(Solver);
3049   Если (const Softs::FPBDLongRangeConstraints* const LongRangeConstraints = ClothConstraints.GetLongRangeConstraints().Get())
3051     Объявляет — const TArray<TConstArrayView<Softs::FPBDLongRangeConstraints::FTether>>& Tethers = LongRangeConstraints->GetTethers();
3053     Объявляет — const TSet<int32>* const DebugFilterSet = Context.Filter.VertexSet.IsEmpty() ? nullptr : Cloth->GetVertexSetByName(Solver, Context.Filter.VertexSet);
3054     Объявляет — const int32 Offset = Solver->GetGlobalParticleOffset(ParticleRangeId);
3055     Объявляет — auto ShouldDrawParticle = [&Context, DebugFilterSet, Offset](const int32 Index) { return Private::ShouldDrawParticle(Context.Filter, DebugFilterSet, Index, Offset); };
3060     Цикл — for (int32 BatchIndex = 0; BatchIndex < Tethers.Num(); ++BatchIndex)
3062       Объявляет — const FLinearColor Color = PseudoRandomColor(ColorOffset + BatchIndex);
3063       Объявляет — const FLinearColor DarkenedColor = Darken(Color);
3065       Объявляет — const TConstArrayView<Softs::FPBDLongRangeConstraints::FTether>& TetherBatch = Tethers[BatchIndex];
3068       Перебор — for (const Softs::FPBDLongRangeConstraints::FTether& Tether : TetherBatch)
3070         Объявляет — const int32 KinematicIndex = LongRangeConstraints->GetStartIndex(Tether);
3071         Объявляет — const int32 DynamicIndex = LongRangeConstraints->GetEndIndex(Tether);
3072         Объявляет — const FReal TargetLength = LongRangeConstraints->GetTargetLength(Tether);
3073         Если (ShouldDrawParticle(KinematicIndex) || ShouldDrawParticle(DynamicIndex))
3077           Объявляет — const Softs::FSolverVec3 KinematicPos = Positions[KinematicIndex];
3078           Объявляет — const Softs::FSolverVec3 DynamicPos = Positions[DynamicIndex];
3080           Объявляет — const FVec3 Pos0 = GetWorldPosition(*Solver, KinematicPos);
3081           Объявляет — const FVec3 Pos1 = GetWorldPosition(*Solver, DynamicPos);
3083           Вызывает DrawLine(Context.PDI, Pos0, Pos1, Color)
3084           Ветка препроцессора — #if WITH_EDITOR
3085             Вызывает DrawPoint(Context.PDI, Pos1, Color, FMaterials::GetInstance().GetClothMaterialVertex())
3086             Ветка препроцессора — #else
3087               Вызывает DrawPoint(nullptr, Pos1, Color, nullptr)
3089           Объявляет — Softs::FSolverVec3 Direction = DynamicPos - KinematicPos;
3090           Объявляет — const float Length = Direction.SafeNormalize();
3091           Если (Length > SMALL_NUMBER)
3093             Объявляет — const FVec3 Pos2 = Pos1 + GetWorldVector(*Solver, Direction * (TargetLength - Length));
3094             Вызывает DrawLine(Context.PDI, Pos1, Pos2, DarkenedColor)
3101     Обновляет ColorOffset операцией += с Tethers.Num()
```

<a id="sym-111801"></a>

## Chaos::FClothVisualizationNoGC::DrawLongRangeConstraint::__anonc1e6f1903202

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 3018 · function

```
FLinearColor Chaos::FClothVisualizationNoGC::DrawLongRangeConstraint::__anonc1e6f1903202(int32 NumColorRotations)
```

Лямбда AST · строки 3018–3026

```
3017 Захват лямбды — []
3019 Объявляет — static const uint8 Spread = 157;
3020 Объявляет — uint8 Seed = Spread;
3021 Цикл — for (int32 i = 0; i < NumColorRotations; ++i)
3023   Обновляет Seed операцией += с Spread
3025 Возвращает FLinearColor::MakeFromHSV8(Seed, 160, 128)
```

<a id="sym-111802"></a>

## Chaos::FClothVisualizationNoGC::DrawLongRangeConstraint::__anonc1e6f1903302

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 3030 · function

```
FLinearColor Chaos::FClothVisualizationNoGC::DrawLongRangeConstraint::__anonc1e6f1903302(const FLinearColor& Color)
```

Лямбда AST · строки 3030–3034

```
3029 Захват лямбды — []
3031 Объявляет — FLinearColor ColorHSV = Color.LinearRGBToHSV();
3032 Обновляет ColorHSV.B операцией *= с .5f
3033 Возвращает ColorHSV.HSVToLinearRGB()
```

<a id="sym-111803"></a>

## Chaos::FClothVisualizationNoGC::DrawLongRangeConstraint::__anonc1e6f1903402

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 3056 · function

```
Chaos::FClothVisualizationNoGC::DrawLongRangeConstraint::__anonc1e6f1903402(const int32 Index)
```

Лямбда AST · строки 3056–3058

```
3055 Захват лямбды — [&Context, DebugFilterSet, Offset]
3057 Возвращает Private::ShouldDrawParticle(Context.Filter, DebugFilterSet, Index, Offset)
```

<a id="sym-111804"></a>

## Chaos::FClothVisualizationNoGC::DrawWindAndPressureForces

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 3106 · function

```
void Chaos::FClothVisualizationNoGC::DrawWindAndPressureForces(const FDrawContext & Context,const FReal ForceLength) const
```

AST · строки 3106–3173

```
3108 Если (!Solver)
3110   Завершает вызов без значения
3113 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
3115   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
3116   Если (ParticleRangeId == INDEX_NONE)
3118     Переходит к следующей итерации — continue;
3121   Объявляет — const Softs::FVelocityAndPressureField* VelocityField = nullptr;
3122   Если (!Solver->IsLegacySolver())
3124     Объявляет — const FClothConstraints& ClothConstraints = Solver->GetClothConstraints(ParticleRangeId);
3125     Записывает в VelocityField значение ClothConstraints.GetVelocityAndPressureField().Get()
3126     Если (!VelocityField)
3128       Переходит к следующей итерации — continue;
3131   Иначе
3133     Записывает в VelocityField значение &Solver->GetWindVelocityAndPressureField(Cloth->GetGroupId())
3137   Объявляет — const TConstArrayView<Softs::FSolverVec3> Positions = Solver->IsLegacySolver() ? TConstArrayView<Softs::FSolverVec3>(Solver->GetParticleXs()) : Solver->GetParticleXsView(ParticleRangeId);
3138   Объявляет — const TConstArrayView<Softs::FSolverReal> InvMasses = Solver->IsLegacySolver() ? TConstArrayView<Softs::FSolverReal>(Solver->GetParticleInvMasses()) : Solver->GetParticleInvMassesView(ParticleRangeId);
3139   Объявляет — const TConstArrayView<Softs::FSolverVec3> Velocities = Solver->IsLegacySolver() ? TConstArrayView<Softs::FSolverVec3>(Solver->GetParticleVs()) : Solver->GetParticleVsView(ParticleRangeId);
3141   Объявляет — const int32 Offset = Solver->IsLegacySolver() ? ParticleRangeId : 0;
3142   Объявляет — const TSet<int32>* const DebugFilterSet = Context.Filter.VertexSet.IsEmpty() ? nullptr : Cloth->GetVertexSetByName(Solver, Context.Filter.VertexSet);
3143   Объявляет — const int32 GlobalParticleOffset = Solver->GetGlobalParticleOffset(ParticleRangeId);
3144   Объявляет — auto ShouldDrawElement = [&Context, DebugFilterSet, GlobalParticleOffset, Offset](const TVec3<int32>& Element) { return Private::ShouldDrawElement(Context.Filter, DebugFilterSet, Element, GlobalParticleOffset - Offset, -Offset); };
3149   Объявляет — const TConstArrayView<TVec3<int32>>& Elements = VelocityField->GetElements();
3150   Вызывает check(InvMasses.Num() == Positions.Num())
3151   Вызывает check(InvMasses.Num() == Velocities.Num())
3153   Цикл — for (int32 ElementIndex = 0; ElementIndex < Elements.Num(); ++ElementIndex)
3155     Объявляет — const TVec3<int32>& Element = Elements[ElementIndex];
3156     Если (ShouldDrawElement(Element))
3158       Объявляет — const FVec3 Position = GetWorldPosition(*Solver, (Positions[Element.X] + Positions[Element.Y] + Positions[Element.Z]) / (Softs::FSolverReal)3.f);
3163       Объявляет — const bool bIsKinematic0 = !InvMasses[Element.X];
3164       Объявляет — const bool bIsKinematic1 = !InvMasses[Element.Y];
3165       Объявляет — const bool bIsKinematic2 = !InvMasses[Element.Z];
3166       Объявляет — const bool bIsKinematic = bIsKinematic0 || bIsKinematic1 || bIsKinematic2;
3168       Объявляет — const FVec3 Force = GetWorldVector(*Solver, FVec3(VelocityField->CalculateForce(Positions, Velocities, ElementIndex)) * ForceLength);
3169       Вызывает DrawLine(Context.PDI, Position, Position + Force, bIsKinematic ? FColor::Cyan : FColor::Green)
```

<a id="sym-111805"></a>

## Chaos::FClothVisualizationNoGC::DrawWindAndPressureForces::__anonc1e6f1903502

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 3145 · function

```
Chaos::FClothVisualizationNoGC::DrawWindAndPressureForces::__anonc1e6f1903502(const TVec3<int32>& Element)
```

Лямбда AST · строки 3145–3147

```
3144 Захват лямбды — [&Context, DebugFilterSet, GlobalParticleOffset, Offset]
3146 Возвращает Private::ShouldDrawElement(Context.Filter, DebugFilterSet, Element, GlobalParticleOffset - Offset, -Offset)
```

<a id="sym-111806"></a>

## Chaos::FClothVisualizationNoGC::DrawWindVelocity

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 3175 · function

```
void Chaos::FClothVisualizationNoGC::DrawWindVelocity(const FDrawContext & Context,const FReal LengthScale) const
```

AST · строки 3175–3209

```
3177 Если (!Solver)
3179   Завершает вызов без значения
3182 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
3184   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
3185   Если (ParticleRangeId == INDEX_NONE)
3187     Переходит к следующей итерации — continue;
3190   Объявляет — const Softs::FVelocityAndPressureField* VelocityField = nullptr;
3191   Если (!Solver->IsLegacySolver())
3193     Объявляет — const FClothConstraints& ClothConstraints = Solver->GetClothConstraints(ParticleRangeId);
3194     Записывает в VelocityField значение ClothConstraints.GetVelocityAndPressureField().Get()
3196   Иначе
3198     Записывает в VelocityField значение &Solver->GetWindVelocityAndPressureField(Cloth->GetGroupId())
3201   Если (VelocityField)
3203     Объявляет — const FRigidTransform3& ReferenceSpaceTransform = Cloth->GetReferenceSpaceTransform();
3204     Объявляет — const FVector Pos0 = ReferenceSpaceTransform.GetLocation();
3205     Объявляет — const FVector Pos1 = Pos0 + LengthScale * GetWorldVector(*Solver, VelocityField->GetVelocity());
3206     Вызывает DrawArrow(Context.PDI, Pos0, Pos1, FLinearColor::Blue)
```

<a id="sym-111807"></a>

## Chaos::FClothVisualizationNoGC::DrawLocalSpace

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 3211 · function

```
void Chaos::FClothVisualizationNoGC::DrawLocalSpace(const FDrawContext & Context,const FReal LocalSpaceLengthScale) const
```

AST · строки 3211–3236

```
3213 Если (!Solver)
3215   Завершает вызов без значения
3219 Вызывает DrawCoordinateSystem(Context.PDI, FQuat::Identity, Solver->GetLocalSpaceLocation(), 5.f * Solver->GetLocalSpaceScale() * LocalSpaceLengthScale, 0.25f)
3220 Вызывает DrawCoordinateSystem(Context.PDI, Solver->GetLocalSpaceRotation(), Solver->GetLocalSpaceLocation(), 7.f * Solver->GetLocalSpaceScale() * LocalSpaceLengthScale, 0.5f)
3221 Вызывает DrawText(nullptr, nullptr, Solver->GetLocalSpaceLocation() + FVec3(2.), LOCTEXT("SimulationSpace", "Simulation Space"), FLinearColor::White, 1.5f)
3224 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
3226   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
3227   Если (ParticleRangeId == INDEX_NONE)
3229     Переходит к следующей итерации — continue;
3231   Объявляет — const FRigidTransform3& ReferenceSpaceTransform = Cloth->GetReferenceSpaceTransform();
3232   Вызывает DrawCoordinateSystem(Context.PDI, ReferenceSpaceTransform.GetRotation(), ReferenceSpaceTransform.GetLocation(), 10.f * Solver->GetLocalSpaceScale() * LocalSpaceLengthScale)
3233   Вызывает check(Cloth->GetMesh())
3234   Вызывает DrawText(nullptr, nullptr, ReferenceSpaceTransform.GetLocation() + FVec3(-2.), FText::FromName(Cloth->GetMesh()->GetReferenceBoneName()), FLinearColor::White, 1.5f)
```

<a id="sym-111808"></a>

## Chaos::FClothVisualizationNoGC::DrawVelocityScale

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 3238 · function

```
void Chaos::FClothVisualizationNoGC::DrawVelocityScale(const FDrawContext & Context,const FReal LengthScale) const
```

AST · строки 3238–3309

```
3240 Если (!Solver)
3242   Завершает вызов без значения
3244 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
3246   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
3247   Если (ParticleRangeId == INDEX_NONE)
3249     Переходит к следующей итерации — continue;
3251   Объявляет — const uint32 GroupId = Cloth->GetGroupId();
3253   Объявляет — const FRigidTransform3& ReferenceSpaceTransform = Cloth->GetReferenceSpaceTransform();
3254   Объявляет — const EChaosSoftsSimulationSpace VelocityScaleSpace = (EChaosSoftsSimulationSpace)FClothingSimulationCloth::GetVelocityScaleSpace(Cloth->GetConfig()->GetProperties(Cloth->GetLODIndex(Solver)), (int32)EChaosSoftsSimulationSpace::ReferenceBoneSpace);
3256   Объявляет — const FVector OriginalVelocity = FVector(Solver->GetOriginalReferenceSpaceVelocity(GroupId));
3257   Объявляет — const FVector OriginalAngularVelocity = FVector(Solver->GetOriginalReferenceSpaceAngularVelocity(GroupId));
3258   Объявляет — const FVector AppliedVelocity = FVector(Solver->GetAppliedReferenceSpaceVelocity(GroupId));
3259   Объявляет — const FVector AppliedAngularVelocity = FVector(Solver->GetAppliedReferenceSpaceAngularVelocity(GroupId));
3261   Объявляет — const FQuat& VelocityScaleSpaceRot = VelocityScaleSpace == EChaosSoftsSimulationSpace::WorldSpace ? FQuat::Identity : (VelocityScaleSpace == EChaosSoftsSimulationSpace::ComponentSpace ? FQuat(Solver->GetLocalSpaceRotation()) : ReferenceSpaceTransform.GetRotation());
3263   Объявляет — const FVector XDir = VelocityScaleSpaceRot.RotateVector(FVector::ForwardVector);
3264   Объявляет — const FVector YDir = VelocityScaleSpaceRot.RotateVector(FVector::RightVector);
3265   Объявляет — const FVector ZDir = VelocityScaleSpaceRot.RotateVector(FVector::UpVector);
3267   Объявляет — const FReal XOrig = FVector::DotProduct(OriginalVelocity, XDir);
3268   Объявляет — const FReal YOrig = FVector::DotProduct(OriginalVelocity, YDir);
3269   Объявляет — const FReal ZOrig = FVector::DotProduct(OriginalVelocity, ZDir);
3271   Объявляет — const FReal XApplied = FVector::DotProduct(AppliedVelocity, XDir);
3272   Объявляет — const FReal YApplied = FVector::DotProduct(AppliedVelocity, YDir);
3273   Объявляет — const FReal ZApplied = FVector::DotProduct(AppliedVelocity, ZDir);
3275   Вызывает DrawArrow(Context.PDI, ReferenceSpaceTransform.GetLocation(), ReferenceSpaceTransform.GetLocation() + LengthScale * AppliedVelocity , FLinearColor::White)
3276   Вызывает DrawArrow(Context.PDI, ReferenceSpaceTransform.GetLocation(), ReferenceSpaceTransform.GetLocation() + LengthScale * XApplied * XDir, FLinearColor::Red)
3277   Вызывает DrawArrow(Context.PDI, ReferenceSpaceTransform.GetLocation(), ReferenceSpaceTransform.GetLocation() + LengthScale * YApplied * YDir, FLinearColor::Green)
3278   Вызывает DrawArrow(Context.PDI, ReferenceSpaceTransform.GetLocation(), ReferenceSpaceTransform.GetLocation() + LengthScale * ZApplied * ZDir, FLinearColor::Blue)
3281   Объявляет — constexpr float OrigColorScale = 0.5f;
3282   Вызывает DrawArrow(Context.PDI, ReferenceSpaceTransform.GetLocation(), ReferenceSpaceTransform.GetLocation() + LengthScale * OriginalVelocity, FLinearColor::White * OrigColorScale)
3283   Если (XOrig > XApplied)
3285     Вызывает DrawArrow(Context.PDI, ReferenceSpaceTransform.GetLocation() + LengthScale * XApplied * XDir, ReferenceSpaceTransform.GetLocation() + LengthScale * XOrig * XDir, FLinearColor::Red * OrigColorScale)
3287   Если (YOrig > YApplied)
3289     Вызывает DrawArrow(Context.PDI, ReferenceSpaceTransform.GetLocation() + LengthScale * YApplied * YDir, ReferenceSpaceTransform.GetLocation() + LengthScale * YOrig * YDir, FLinearColor::Green * OrigColorScale)
3291   Если (ZOrig > ZApplied)
3293     Вызывает DrawArrow(Context.PDI, ReferenceSpaceTransform.GetLocation() + LengthScale * ZApplied * ZDir, ReferenceSpaceTransform.GetLocation() + LengthScale * ZOrig * ZDir, FLinearColor::Blue * OrigColorScale)
3297   Вызывает DrawArrow(Context.PDI, ReferenceSpaceTransform.GetLocation(), ReferenceSpaceTransform.GetLocation() + OriginalAngularVelocity, FLinearColor::Yellow * OrigColorScale)
3298   Вызывает DrawArrow(Context.PDI, ReferenceSpaceTransform.GetLocation(), ReferenceSpaceTransform.GetLocation() + AppliedAngularVelocity, FLinearColor::Yellow)
3301   Объявляет — const FText Label = FText::Format(FText::FromString("VelocityScale\nV: {0} ({1})\nX: {2} ({3})\nY: {4} ({5})\nZ: {6} ({7})\nA: {8} ({9})"), FText::AsNumber(AppliedVelocity.Length()), FText::AsNumber(OriginalVelocity.Length()), FText::AsNumber(XApplied), FText::AsNumber(XOrig), FText::AsNumber(YApplied), FText::AsNumber(YOrig), FText::AsNumber(ZApplied), FText::AsNumber(ZOrig), FText::AsNumber(AppliedAngularVelocity.Length()), FText::AsNumber(OriginalAngularVelocity.Length()));
3307   Вызывает DrawText(nullptr, nullptr, ReferenceSpaceTransform.GetLocation() + FVec3(5.), Label, FLinearColor::White, 1.5f)
```

<a id="sym-111809"></a>

## Chaos::FClothVisualizationNoGC::DrawSelfCollision

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 3311 · function

```
void Chaos::FClothVisualizationNoGC::DrawSelfCollision(const FDrawContext & Context) const
```

AST · строки 3311–3464

```
3313 Если (!Solver)
3315   Завершает вызов без значения
3318 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
3320   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
3321   Если (ParticleRangeId == INDEX_NONE)
3323     Переходит к следующей итерации — continue;
3326   Объявляет — const FClothConstraints& ClothConstraints = Solver->GetClothConstraints(ParticleRangeId);
3328   Если (const Softs::FPBDCollisionSpringConstraints* const SelfCollisionConstraints = ClothConstraints.GetSelfCollisionConstraints().Get())
3331     Объявляет — const TConstArrayView<Softs::FSolverVec3> Positions = Solver->IsLegacySolver() ? TConstArrayView<Softs::FSolverVec3>(Solver->GetParticleXs()) : Solver->GetParticleXsView(ParticleRangeId);
3332     Объявляет — const int32 Offset = Solver->IsLegacySolver() ? ParticleRangeId : 0;
3333     Объявляет — const TSet<int32>* const DebugFilterSet = Context.Filter.VertexSet.IsEmpty() ? nullptr : Cloth->GetVertexSetByName(Solver, Context.Filter.VertexSet);
3334     Объявляет — const int32 GlobalParticleOffset = Solver->GetGlobalParticleOffset(ParticleRangeId);
3335     Объявляет — auto ShouldDrawElement = [&Context, DebugFilterSet, GlobalParticleOffset, Offset](const TVec4<int32>& Element) { return Private::ShouldDrawConstraint4(Context.Filter, DebugFilterSet, Element, GlobalParticleOffset - Offset, -Offset); };
3339     Объявляет — const TArray<TVec4<int32>>& Constraints = SelfCollisionConstraints->GetConstraints();
3340     Объявляет — const TArray<Softs::FSolverVec3>& Barys = SelfCollisionConstraints->GetBarys();
3341     Объявляет — const TArray<bool>& FlipNormals = SelfCollisionConstraints->GetFlipNormals();
3343     Цикл — for (int32 Index = 0; Index < Constraints.Num(); ++Index)
3345       Объявляет — const TVec4<int32>& Constraint = Constraints[Index];
3346       Если (ShouldDrawElement(Constraint))
3348         Объявляет — const FReal Height = (FReal)SelfCollisionConstraints->GetConstraintThickness(Index);
3349         Объявляет — const FVec3 Bary(Barys[Index]);
3351         Объявляет — const FVector P = GetWorldPosition(*Solver, Positions[Constraint[0]]);
3352         Объявляет — const FVector P0 = GetWorldPosition(*Solver, Positions[Constraint[1]]);
3353         Объявляет — const FVector P1 = GetWorldPosition(*Solver, Positions[Constraint[2]]);
3354         Объявляет — const FVector P2 = GetWorldPosition(*Solver, Positions[Constraint[3]]);
3356         Объявляет — const FVector Pos0 = P0 * Bary[0] + P1 * Bary[1] + P2 * Bary[2];
3358         Объявляет — static const FLinearColor Brown(0.1f, 0.05f, 0.f);
3359         Объявляет — static const FLinearColor Red(0.3f, 0.f, 0.f);
3360         Объявляет — const FTriangle Triangle(P0, P1, P2);
3361         Объявляет — const FVector Normal = FlipNormals[Index] ? -Triangle.GetNormal() : Triangle.GetNormal();
3364         Объявляет — const FVector Pos1 = Pos0 + GetWorldVector(*Solver, Height * Normal);
3365         Вызывает DrawPoint(Context.PDI, Pos0, Brown, nullptr, 2.f)
3366         Вызывает DrawLine(Context.PDI, Pos0, Pos1, FlipNormals[Index] ? Red : Brown)
3369         Объявляет — static const FLinearColor Orange(0.3f, 0.15f, 0.f);
3370         Вызывает DrawPoint(Context.PDI, P, Orange, nullptr, 2.f)
3371         Вызывает DrawLine(Context.PDI, Pos1, P, Orange)
3375     Объявляет — const TArray<int32>& KinematicCollidingParticles = SelfCollisionConstraints->GetKinematicCollidingParticles();
3376     Объявляет — const TArray<TMap<int32, Softs::FSolverReal>>& KinematicColliderTimers = SelfCollisionConstraints->GetKinematicColliderTimers();
3377     Если (const FTriangleMesh* TriangleMesh = SelfCollisionConstraints->GetKinematicColliderTriangleMesh())
3380       Перебор — for (int32 Index1 : KinematicCollidingParticles)
3382         Объявляет — const FVector P = GetWorldPosition(*Solver, Positions[Index1]);
3384         Объявляет — bool bShouldDrawPoint = false;
3386         Объявляет — const TMap<int32, Softs::FSolverReal>& Timers = KinematicColliderTimers[Index1 - Offset];
3387         Перебор — for (const TPair<int32, Softs::FSolverReal>& ElemAndTimer : Timers)
3389           Объявляет — const int32 Index2 = TriangleMesh->GetElements()[ElemAndTimer.Get<0>()][0];
3390           Объявляет — const int32 Index3 = TriangleMesh->GetElements()[ElemAndTimer.Get<0>()][1];
3391           Объявляет — const int32 Index4 = TriangleMesh->GetElements()[ElemAndTimer.Get<0>()][2];
3393           Если (ShouldDrawElement(TVec4<int32>(Index1, Index2, Index3, Index4)))
3395             Записывает в bShouldDrawPoint значение true
3396             Объявляет — const Softs::FSolverVec3& P1 = Positions[Index1];
3397             Объявляет — const Softs::FSolverVec3& P2 = Positions[Index2];
3398             Объявляет — const Softs::FSolverVec3& P3 = Positions[Index3];
3399             Объявляет — const Softs::FSolverVec3& P4 = Positions[Index4];
3400             Объявляет — Softs::FSolverVec3 Bary;
3401             Объявляет — const FVector Pos1 = GetWorldPosition(*Solver, FindClosestPointAndBaryOnTriangle(P2, P3, P4, P1, Bary));
3403             Объявляет — static const FLinearColor LtRed(0.6f, 0.f, 0.f);
3404             Объявляет — static const FLinearColor DkRed(0.3f, 0.f, 0.f);
3405             Объявляет — const FLinearColor& Color = ElemAndTimer.Get<1>() > 0.f ? LtRed : DkRed;
3406             Вызывает DrawPoint(Context.PDI, Pos1, Color, nullptr, 2.f)
3407             Вызывает DrawLine(Context.PDI, Pos1, P, Color)
3411         Если (bShouldDrawPoint)
3413           Объявляет — static const FLinearColor Orange(0.3f, 0.15f, 0.f);
3414           Вызывает DrawPoint(Context.PDI, P, Orange, nullptr, 2.f)
3420   Если (const Softs::FPBDSelfCollisionSphereConstraints* const SelfCollisionSphereConstraints = ClothConstraints.GetSelfCollisionSphereConstraints().Get())
3424     Объявляет — const TConstArrayView<Softs::FSolverVec3> Positions = Solver->IsLegacySolver() ? TConstArrayView<Softs::FSolverVec3>(Solver->GetParticleXs()) : Solver->GetParticleXsView(ParticleRangeId);
3425     Объявляет — const int32 Offset = Solver->IsLegacySolver() ? ParticleRangeId : 0;
3426     Объявляет — const TSet<int32>* const DebugFilterSet = Context.Filter.VertexSet.IsEmpty() ? nullptr : Cloth->GetVertexSetByName(Solver, Context.Filter.VertexSet);
3427     Объявляет — const int32 GlobalParticleOffset = Solver->GetGlobalParticleOffset(ParticleRangeId);
3428     Объявляет — auto ShouldDrawConstraint2 = [&Context, DebugFilterSet, GlobalParticleOffset, Offset](const TVec2<int32>& Element) { return Private::ShouldDrawConstraint2(Context.Filter, DebugFilterSet, Element, GlobalParticleOffset - Offset, -Offset); };
3432     Объявляет — auto ShouldDrawParticle = [&Context, DebugFilterSet, GlobalParticleOffset](const int32 Index) { return Private::ShouldDrawParticle(Context.Filter, DebugFilterSet, Index, GlobalParticleOffset); };
3436     Объявляет — const TArray<TVec2<int32>>& Constraints = SelfCollisionSphereConstraints->GetConstraints();
3437     Цикл — for (int32 Index = 0; Index < Constraints.Num(); ++Index)
3439       Объявляет — const TVec2<int32>& Constraint = Constraints[Index];
3440       Если (ShouldDrawConstraint2(Constraint))
3442         Объявляет — const FVector P0 = GetWorldPosition(*Solver, Positions[Constraint[0]]);
3443         Объявляет — const FVector P1 = GetWorldPosition(*Solver, Positions[Constraint[1]]);
3444         Объявляет — static const FLinearColor Brown(0.1f, 0.05f, 0.f);
3445         Вызывает DrawLine(Context.PDI, P0, P1, Brown)
3449     Если (const TSet<int32>* const VertexSet = SelfCollisionSphereConstraints->GetVertexSet())
3451       Объявляет — const FReal Radius = (FReal)SelfCollisionSphereConstraints->GetRadius() * Solver->GetLocalSpaceScale();
3452       Перебор — for (const int32 Vertex : *VertexSet)
3454         Если (ShouldDrawParticle(Vertex))
3456           Объявляет — const FVector P0 = GetWorldPosition(*Solver, Positions[Vertex + Offset]);
3457           Вызывает DrawSphere(Context.PDI, FSphere(FVector::ZeroVector, Radius), FQuat::Identity, P0, 1., FLinearColor(FColor::Orange))
```

<a id="sym-111810"></a>

## Chaos::FClothVisualizationNoGC::DrawSelfCollision::__anonc1e6f1903602

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 3336 · function

```
Chaos::FClothVisualizationNoGC::DrawSelfCollision::__anonc1e6f1903602(const TVec4<int32>& Element)
```

Лямбда AST · строки 3336–3338

```
3335 Захват лямбды — [&Context, DebugFilterSet, GlobalParticleOffset, Offset]
3337 Возвращает Private::ShouldDrawConstraint4(Context.Filter, DebugFilterSet, Element, GlobalParticleOffset - Offset, -Offset)
```

<a id="sym-111811"></a>

## Chaos::FClothVisualizationNoGC::DrawSelfCollision::__anonc1e6f1903702

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 3429 · function

```
Chaos::FClothVisualizationNoGC::DrawSelfCollision::__anonc1e6f1903702(const TVec2<int32>& Element)
```

Лямбда AST · строки 3429–3431

```
3428 Захват лямбды — [&Context, DebugFilterSet, GlobalParticleOffset, Offset]
3430 Возвращает Private::ShouldDrawConstraint2(Context.Filter, DebugFilterSet, Element, GlobalParticleOffset - Offset, -Offset)
```

<a id="sym-111812"></a>

## Chaos::FClothVisualizationNoGC::DrawSelfCollision::__anonc1e6f1903802

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 3433 · function

```
Chaos::FClothVisualizationNoGC::DrawSelfCollision::__anonc1e6f1903802(const int32 Index)
```

Лямбда AST · строки 3433–3435

```
3432 Захват лямбды — [&Context, DebugFilterSet, GlobalParticleOffset]
3434 Возвращает Private::ShouldDrawParticle(Context.Filter, DebugFilterSet, Index, GlobalParticleOffset)
```

<a id="sym-111813"></a>

## Chaos::FClothVisualizationNoGC::DrawSelfIntersection

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 3466 · function

```
void Chaos::FClothVisualizationNoGC::DrawSelfIntersection(const FDrawContext & Context) const
```

AST · строки 3466–3605

```
3468 Если (!Solver)
3470   Завершает вызов без значения
3473 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
3475   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
3476   Если (ParticleRangeId == INDEX_NONE)
3478     Переходит к следующей итерации — continue;
3481   Объявляет — const FClothConstraints& ClothConstraints = Solver->GetClothConstraints(ParticleRangeId);
3483   Объявляет — static const FLinearColor Red(1.f, 0.f, 0.f);
3484   Объявляет — static const FLinearColor White(1.f, 1.f, 1.f);
3485   Объявляет — static const FLinearColor Black(0.f, 0.f, 0.f);
3486   Объявляет — static const FLinearColor Teal(0.f, 0.5f, 0.5f);
3487   Объявляет — static const FLinearColor Orange(1.f, .5f, 0.f);
3488   Объявляет — static const FLinearColor Green(0.f, 1.f, 0.f);
3489   Объявляет — static const FLinearColor Yellow(1.f, 1.f, 0.f);
3490   Объявляет — static const FLinearColor Blue(0.f, 0.f, 1.f);
3492   Если (const Softs::FPBDTriangleMeshCollisions* const SelfCollisionInit = ClothConstraints.GetSelfCollisionInit().Get())
3495     Объявляет — const TConstArrayView<Softs::FSolverVec3> Positions = Solver->IsLegacySolver() ? TConstArrayView<Softs::FSolverVec3>(Solver->GetParticleXs()) : Solver->GetParticleXsView(ParticleRangeId);
3496     Объявляет — const int32 Offset = Solver->IsLegacySolver() ? ParticleRangeId : 0;
3498     Объявляет — const FTriangleMesh& TriangleMesh = Cloth->GetTriangleMesh(Solver);
3501     Объявляет — const TArray<TArray<Softs::FPBDTriangleMeshCollisions::FBarycentricPoint>>& ContourPoints = SelfCollisionInit->GetIntersectionContourPoints();
3502     Объявляет — const TArray<TArray<Softs::FPBDTriangleMeshCollisions::FBarycentricPoint>>& PostStepContourPoints = SelfCollisionInit->GetPostStepIntersectionContourPoints();
3503     Объявляет — const TArray<Softs::FPBDTriangleMeshCollisions::FContourType>& ContourTypes = SelfCollisionInit->GetIntersectionContourTypes();
3504     Вызывает check(ContourPoints.Num() == ContourTypes.Num())
3506     Объявляет — static const FLinearColor ColorsForType[(int8)Softs::FPBDTriangleMeshCollisions::FContourType::Count] = { Teal, Red, Blue, Yellow, White, Black };
3517     Объявляет — auto DrawContour = [this, &Context, &Positions](const TArray<Softs::FPBDTriangleMeshCollisions::FBarycentricPoint>& Contour, const FLinearColor& ContourColor) { for (int32 PointIdx = 0; PointIdx < Contour.Num() - 1; ++PointIdx) { const Softs::FPBDTriangleMeshCollisions::FBarycentricPoint& Point0 = Contour[PointIdx]; const FVector EndPoint0 = GetWorldPosition(*Solver, (1.f - Point0.Bary[0] - Point0.Bary[1]) * Positions[Point0.Vertices[0]] + Point0.Bary[0] * Positions[Point0.Vertices[1]] + Point0.Bary[1] * Positions[Point0.Vertices[2]]); const Softs::FPBDTriangleMeshCollisions::FBarycentricPoint& Point1 = Contour[PointIdx + 1]; const FVector EndPoint1 = GetWorldPosition(*Solver, (1.f - Point1.Bary[0] - Point1.Bary[1]) * Positions[Point1.Vertices[0]] + Point1.Bary[0] * Positions[Point1.Vertices[1]] + Point1.Bary[1] * Positions[Point1.Vertices[2]]); DrawLine(Context.PDI, EndPoint0, EndPoint1, ContourColor); DrawPoint(Context.PDI, EndPoint0, ContourColor, nullptr, 1.f); DrawPoint(Context.PDI, EndPoint1, ContourColor, nullptr, 1.f); } };
3533     Цикл — for( int32 ContourIndex = 0; ContourIndex < ContourPoints.Num(); ++ContourIndex)
3535       Объявляет — const TArray<Softs::FPBDTriangleMeshCollisions::FBarycentricPoint>& Contour = ContourPoints[ContourIndex];
3536       Объявляет — const FLinearColor& ContourColor = ColorsForType[(int8)ContourTypes[ContourIndex]];
3537       Вызывает DrawContour(Contour, ContourColor)
3539     Цикл — for (int32 ContourIndex = 0; ContourIndex < PostStepContourPoints.Num(); ++ContourIndex)
3541       Объявляет — const TArray<Softs::FPBDTriangleMeshCollisions::FBarycentricPoint>& Contour = PostStepContourPoints[ContourIndex];
3542       Вызывает DrawContour(Contour, Orange)
3546     Объявляет — const TConstArrayView<Softs::FPBDTriangleMeshCollisions::FGIAColor>& VertexGIAColors = SelfCollisionInit->GetVertexGIAColors();
3547     Объявляет — static const FLinearColor Gray(0.5f, 0.5f, 0.5f);
3548     Если (VertexGIAColors.Num())
3550       Объявляет — const TArray<TVec3<int32>>& Elements = TriangleMesh.GetElements();
3551       Цикл — for (int32 ParticleIdx = Offset; ParticleIdx < VertexGIAColors.Num(); ++ParticleIdx)
3553         Если (VertexGIAColors[ParticleIdx].ContourIndexBits)
3555           Объявляет — const bool bIsLoop = VertexGIAColors[ParticleIdx].IsLoop();
3556           Объявляет — const bool bIsBoundary = VertexGIAColors[ParticleIdx].IsBoundary();
3557           Объявляет — const bool bAnyWhite = (VertexGIAColors[ParticleIdx].ContourIndexBits & ~VertexGIAColors[ParticleIdx].ColorBits);
3558           Объявляет — const bool bAnyBlack = (VertexGIAColors[ParticleIdx].ContourIndexBits & VertexGIAColors[ParticleIdx].ColorBits);
3559           Объявляет — const FLinearColor& VertColor = bIsLoop ? Red : bIsBoundary ? Blue : (bAnyWhite && bAnyBlack) ? Gray : bAnyWhite ? White : Black;
3561           Вызывает DrawPoint(Context.PDI, GetWorldPosition(*Solver, Positions[ParticleIdx]), VertColor, nullptr, 5.f)
3565     Объявляет — const TArray<Softs::FPBDTriangleMeshCollisions::FGIAColor>& TriangleGIAColors = SelfCollisionInit->GetTriangleGIAColors();
3566     Если (TriangleGIAColors.Num() == TriangleMesh.GetNumElements())
3568       Объявляет — const TArray<TVec3<int32>>& Elements = TriangleMesh.GetElements();
3569       Цикл — for (int32 TriangleIdx = 0; TriangleIdx < TriangleGIAColors.Num(); ++TriangleIdx)
3571         Если (TriangleGIAColors[TriangleIdx].ContourIndexBits)
3573           Объявляет — const bool bIsLoop = TriangleGIAColors[TriangleIdx].IsLoop();
3574           Объявляет — const bool bAnyWhite = (TriangleGIAColors[TriangleIdx].ContourIndexBits & ~TriangleGIAColors[TriangleIdx].ColorBits);
3575           Объявляет — const bool bAnyBlack = (TriangleGIAColors[TriangleIdx].ContourIndexBits & TriangleGIAColors[TriangleIdx].ColorBits);
3576           Объявляет — const FLinearColor& TriColor = bIsLoop ? Red : (bAnyWhite && bAnyBlack) ? Gray : bAnyWhite ? White : Black;
3577           Вызывает DrawLine(Context.PDI, GetWorldPosition(*Solver, Positions[Elements[TriangleIdx][0]]), GetWorldPosition(*Solver, Positions[Elements[TriangleIdx][1]]), TriColor)
3578           Вызывает DrawLine(Context.PDI, GetWorldPosition(*Solver, Positions[Elements[TriangleIdx][1]]), GetWorldPosition(*Solver, Positions[Elements[TriangleIdx][2]]), TriColor)
3579           Вызывает DrawLine(Context.PDI, GetWorldPosition(*Solver, Positions[Elements[TriangleIdx][0]]), GetWorldPosition(*Solver, Positions[Elements[TriangleIdx][2]]), TriColor)
3585     Объявляет — const TArray<Softs::FPBDTriangleMeshCollisions::FContourMinimizationIntersection>& ContourMinimizationIntersections = SelfCollisionInit->GetContourMinimizationIntersections();
3586     Объявляет — constexpr FReal MaxDrawImpulse = 1.;
3587     Объявляет — constexpr FReal RegularizeEpsilonSq = 1.;
3588     Перебор — for (const Softs::FPBDTriangleMeshCollisions::FContourMinimizationIntersection& Intersection : ContourMinimizationIntersections)
3590       Объявляет — Softs::FSolverReal GradientLength;
3591       Объявляет — Softs::FSolverVec3 GradientDir;
3592       Вызывает Intersection.GlobalGradientVector.ToDirectionAndLength(GradientDir, GradientLength)
3593       Объявляет — const FVector Delta = FVector(GradientDir) * MaxDrawImpulse * GradientLength * FMath::InvSqrt(GradientLength * GradientLength + RegularizeEpsilonSq);
3595       Объявляет — const FVector EdgeCenter = GetWorldPosition(*Solver, .5 * (Positions[Intersection.EdgeVertices[0]] + Positions[Intersection.EdgeVertices[1]]));
3596       Объявляет — const FVector TriCenter = GetWorldPosition(*Solver, (Positions[Intersection.FaceVertices[0]] + Positions[Intersection.FaceVertices[1]] + Positions[Intersection.FaceVertices[2]]) / 3.);
3598       Вызывает DrawPoint(Context.PDI, EdgeCenter, Green, nullptr, 2.f)
3599       Вызывает DrawLine(Context.PDI, EdgeCenter, EdgeCenter + Delta, Green)
3600       Вызывает DrawPoint(Context.PDI, TriCenter, Green, nullptr, 2.f)
3601       Вызывает DrawLine(Context.PDI, TriCenter, TriCenter - Delta, Green)
```

<a id="sym-111814"></a>

## Chaos::FClothVisualizationNoGC::DrawSelfIntersection::__anonc1e6f1903902

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 3519 · function

```
Chaos::FClothVisualizationNoGC::DrawSelfIntersection::__anonc1e6f1903902(const TArray<Softs::FPBDTriangleMeshCollisions::FBarycentricPoint>& Contour, const FLinearColor& ContourColor)
```

Лямбда AST · строки 3519–3531

```
3517 Захват лямбды — [this, &Context, &Positions]
3520 Цикл — for (int32 PointIdx = 0; PointIdx < Contour.Num() - 1; ++PointIdx)
3522   Объявляет — const Softs::FPBDTriangleMeshCollisions::FBarycentricPoint& Point0 = Contour[PointIdx];
3523   Объявляет — const FVector EndPoint0 = GetWorldPosition(*Solver, (1.f - Point0.Bary[0] - Point0.Bary[1]) * Positions[Point0.Vertices[0]] + Point0.Bary[0] * Positions[Point0.Vertices[1]] + Point0.Bary[1] * Positions[Point0.Vertices[2]]);
3524   Объявляет — const Softs::FPBDTriangleMeshCollisions::FBarycentricPoint& Point1 = Contour[PointIdx + 1];
3525   Объявляет — const FVector EndPoint1 = GetWorldPosition(*Solver, (1.f - Point1.Bary[0] - Point1.Bary[1]) * Positions[Point1.Vertices[0]] + Point1.Bary[0] * Positions[Point1.Vertices[1]] + Point1.Bary[1] * Positions[Point1.Vertices[2]]);
3526   Вызывает DrawLine(Context.PDI, EndPoint0, EndPoint1, ContourColor)
3527   Вызывает DrawPoint(Context.PDI, EndPoint0, ContourColor, nullptr, 1.f)
3528   Вызывает DrawPoint(Context.PDI, EndPoint1, ContourColor, nullptr, 1.f)
```

<a id="sym-111815"></a>

## Chaos::FClothVisualizationNoGC::DrawSelfCollisionThickness

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 3607 · function

```
void Chaos::FClothVisualizationNoGC::DrawSelfCollisionThickness(const FDrawContext & Context) const
```

AST с фрагментами · строки 3607–3734

```
3609 Если (!Solver)
3611   Завершает вызов без значения
3614 Ветка препроцессора — #if WITH_EDITOR
3615   Если (FMaterials::GetInstance().GetClothMaterialColor() && Context.PDI)
3617     Объявляет — FDynamicMeshBuilder MeshBuilder(Context.PDI->View->GetFeatureLevel());
3619     Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
3621       Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
3622       Если (ParticleRangeId == INDEX_NONE)
3624         Переходит к следующей итерации — continue;
3627       Объявляет — const FClothConstraints& ClothConstraints = Solver->GetClothConstraints(ParticleRangeId);
3629       Если (const Softs::FPBDCollisionSpringConstraints* const SelfCollisionConstraints = ClothConstraints.GetSelfCollisionConstraints().Get())
3631         Объявляет — const int32 Offset = Solver->IsLegacySolver() ? ParticleRangeId : 0;
3632         Объявляет — const TSet<int32>* const DebugFilterSet = Context.Filter.VertexSet.IsEmpty() ? nullptr : Cloth->GetVertexSetByName(Solver, Context.Filter.VertexSet);
3633         Объявляет — const int32 GlobalParticleOffset = Solver->GetGlobalParticleOffset(ParticleRangeId);
3634         Объявляет — auto ShouldDrawEdge = [&Context, DebugFilterSet, GlobalParticleOffset, Offset](const TVec2<int32>& Element) { return Private::ShouldDrawConstraint2(Context.Filter, DebugFilterSet, Element, GlobalParticleOffset - Offset, -Offset); };
3638         Объявляет — const TConstArrayView<Softs::FSolverVec3> Positions = Cloth->GetParticlePositions(Solver);
3639         Объявляет — const TConstArrayView<Softs::FSolverReal> InvMasses = Cloth->GetParticleInvMasses(Solver);
3640         Объявляет — const TConstArrayView<int32>& WeightMap = Cloth->GetFaceIntMapByProperty(Solver, Softs::FPBDCollisionSpringConstraints::SelfCollisionLayersName);
3642         Объявляет — const TConstArrayView<TVec2<int32>> Edges = Cloth->GetTriangleMesh(Solver).GetSegmentMesh().GetElements();
3643         Объявляет — const TArray<TVec2<int32>>& EdgeToFaces = Cloth->GetTriangleMesh(Solver).GetEdgeToFaces();
3644         Цикл — for(int32 EdgeIndex = 0; EdgeIndex < Edges.Num(); ++EdgeIndex)
3646           Объявляет — const TVec2<int32>& Edge = Edges[EdgeIndex];
3648           Объявляет — const bool bIsKinematic0 = (InvMasses[Edge[0] - Offset] == (Softs::FSolverReal)0.);
3649           Объявляет — const bool bIsKinematic1 = (InvMasses[Edge[1] - Offset] == (Softs::FSolverReal)0.);
3650           Если ((bIsKinematic0 && bIsKinematic1) || !ShouldDrawEdge(Edge))
3652             Переходит к следующей итерации — continue;
3655           Объявляет — const FVector3f Position1(Positions[Edge[0] - Offset]);
3656           Объявляет — const FVector3f Position2(Positions[Edge[1] - Offset]);
3658           Объявляет — const FRealSingle Radius1 = (FRealSingle)SelfCollisionConstraints->GetParticleThickness(Edge[0]);
3659           Объявляет — const FRealSingle Radius2 = (FRealSingle)SelfCollisionConstraints->GetParticleThickness(Edge[1]);
3660           Объявляет — const int32 Face1Layer = WeightMap.IsValidIndex(EdgeToFaces[EdgeIndex][0]) ? WeightMap[EdgeToFaces[EdgeIndex][0]] : INDEX_NONE;
3661           Объявляет — const int32 Face2Layer = WeightMap.IsValidIndex(EdgeToFaces[EdgeIndex][1]) ? WeightMap[EdgeToFaces[EdgeIndex][1]] : INDEX_NONE;
3662           Объявляет — const FLinearColor Color = Chaos::Private::PseudoRandomColor((Face1Layer == Face2Layer || Face2Layer == INDEX_NONE) ? Face1Layer : INDEX_NONE);
3664           Вызывает AppendTaperedCylinderTriangles(MeshBuilder, Position1, Position2, Radius1, Radius2, 6, Color)
3668     Объявляет — const FMatrix LocalSimSpaceToWorld = GetLocalSpaceToWorld(*Solver);
3669     Вызывает MeshBuilder.Draw(Context.PDI, LocalSimSpaceToWorld, FMaterials::GetInstance().GetClothMaterialColor()->GetRenderProxy(), Chaos::Private::GetDepthPriority(), false, false)
3671   Фрагмент с неоднозначным синтаксисом — else
3674 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
3676   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
3677   Если (ParticleRangeId == INDEX_NONE)
3679     Переходит к следующей итерации — continue;
3682   Объявляет — const FClothConstraints& ClothConstraints = Solver->GetClothConstraints(ParticleRangeId);
3684   Если (const Softs::FPBDCollisionSpringConstraints* const SelfCollisionConstraints = ClothConstraints.GetSelfCollisionConstraints().Get())
3686     Объявляет — const int32 Offset = Solver->IsLegacySolver() ? ParticleRangeId : 0;
3687     Объявляет — const TSet<int32>* const DebugFilterSet = Context.Filter.VertexSet.IsEmpty() ? nullptr : Cloth->GetVertexSetByName(Solver, Context.Filter.VertexSet);
3688     Объявляет — const int32 GlobalParticleOffset = Solver->GetGlobalParticleOffset(ParticleRangeId);
3689     Объявляет — auto ShouldDrawEdge = [&Context, DebugFilterSet, GlobalParticleOffset, Offset](const TVec2<int32>& Element) { return Private::ShouldDrawConstraint2(Context.Filter, DebugFilterSet, Element, GlobalParticleOffset - Offset, -Offset); };
3693     Объявляет — auto ShouldDrawParticle = [&Context, DebugFilterSet, GlobalParticleOffset](const int32 Index) { return Private::ShouldDrawParticle(Context.Filter, DebugFilterSet, Index, GlobalParticleOffset); };
3697     Объявляет — const TConstArrayView<Softs::FSolverVec3> Positions = Cloth->GetParticlePositions(Solver);
3698     Объявляет — const TConstArrayView<Softs::FSolverReal> InvMasses = Cloth->GetParticleInvMasses(Solver);
3700     Объявляет — const TConstArrayView<TVec2<int32>> Edges = Cloth->GetTriangleMesh(Solver).GetSegmentMesh().GetElements();
3701     Перебор — for (const TVec2<int32>& Edge : Edges)
3703       Объявляет — const bool bIsKinematic0 = (InvMasses[Edge[0] - Offset] == (Softs::FSolverReal)0.);
3704       Объявляет — const bool bIsKinematic1 = (InvMasses[Edge[1] - Offset] == (Softs::FSolverReal)0.);
3705       Если ((bIsKinematic0 && bIsKinematic1) || !ShouldDrawEdge(Edge))
3707         Переходит к следующей итерации — continue;
3710       Объявляет — const FVector Position1(Positions[Edge[0] - Offset]);
3711       Объявляет — const FVector Position2(Positions[Edge[1] - Offset]);
3713       Объявляет — const FReal Radius1 = (FReal)SelfCollisionConstraints->GetParticleThickness(Edge[0]) * Solver->GetLocalSpaceScale();
3714       Объявляет — const FReal Radius2 = (FReal)SelfCollisionConstraints->GetParticleThickness(Edge[1]) * Solver->GetLocalSpaceScale();
3715       Вызывает DrawTaperedCylinder(Context.PDI, GetWorldPosition(*Solver, Position1), GetWorldPosition(*Solver, Position2), Radius1, Radius2, 6, FLinearColor::Gray)
3718     Цикл — for (int32 VertexIndex = 0; VertexIndex < Positions.Num(); ++VertexIndex)
3720       Объявляет — const bool bIsKinematic0 = (InvMasses[VertexIndex] == (Softs::FSolverReal)0.);
3721       Если (bIsKinematic0 || !ShouldDrawParticle(VertexIndex))
3723         Переходит к следующей итерации — continue;
3726       Объявляет — const FVector Position1(Positions[VertexIndex]);
3727       Объявляет — const FReal Radius1 = (FReal)SelfCollisionConstraints->GetParticleThickness(VertexIndex + Offset);
3728       Объявляет — const FTransform Transform(FRotator::ZeroRotator, GetWorldPosition(*Solver, Position1), FVector(Solver->GetLocalSpaceScale()));
3729       Вызывает DrawWireSphere(Context.PDI, Transform, FLinearColor::Gray, Radius1, 6, Chaos::Private::GetDepthPriority(), 0.0f, 0.001f, false)
```

<a id="sym-111816"></a>

## Chaos::FClothVisualizationNoGC::DrawSelfCollisionThickness::__anonc1e6f1903a02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 3635 · function

```
Chaos::FClothVisualizationNoGC::DrawSelfCollisionThickness::__anonc1e6f1903a02(const TVec2<int32>& Element)
```

Лямбда AST · строки 3635–3637

```
3634 Захват лямбды — [&Context, DebugFilterSet, GlobalParticleOffset, Offset]
3636 Возвращает Private::ShouldDrawConstraint2(Context.Filter, DebugFilterSet, Element, GlobalParticleOffset - Offset, -Offset)
```

<a id="sym-111817"></a>

## Chaos::FClothVisualizationNoGC::DrawSelfCollisionThickness::__anonc1e6f1903b02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 3690 · function

```
Chaos::FClothVisualizationNoGC::DrawSelfCollisionThickness::__anonc1e6f1903b02(const TVec2<int32>& Element)
```

Лямбда AST · строки 3690–3692

```
3689 Захват лямбды — [&Context, DebugFilterSet, GlobalParticleOffset, Offset]
3691 Возвращает Private::ShouldDrawConstraint2(Context.Filter, DebugFilterSet, Element, GlobalParticleOffset - Offset, -Offset)
```

<a id="sym-111818"></a>

## Chaos::FClothVisualizationNoGC::DrawSelfCollisionThickness::__anonc1e6f1903c02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 3694 · function

```
Chaos::FClothVisualizationNoGC::DrawSelfCollisionThickness::__anonc1e6f1903c02(const int32 Index)
```

Лямбда AST · строки 3694–3696

```
3693 Захват лямбды — [&Context, DebugFilterSet, GlobalParticleOffset]
3695 Возвращает Private::ShouldDrawParticle(Context.Filter, DebugFilterSet, Index, GlobalParticleOffset)
```

<a id="sym-111819"></a>

## Chaos::FClothVisualizationNoGC::DrawClothCollisionThickness

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 3736 · function

```
void Chaos::FClothVisualizationNoGC::DrawClothCollisionThickness(const FDrawContext & Context) const
```

AST · строки 3736–3777

```
3738 Если (!Solver)
3740   Завершает вызов без значения
3742 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
3744   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
3745   Если (ParticleRangeId == INDEX_NONE)
3747     Переходит к следующей итерации — continue;
3750   Объявляет — const FClothConstraints& ClothConstraints = Solver->GetClothConstraints(ParticleRangeId);
3752   Если (const Softs::FPBDSoftBodyCollisionConstraint* const CollisionConstraints = ClothConstraints.GetCollisionConstraint().Get())
3754     Объявляет — const int32 Offset = Solver->IsLegacySolver() ? ParticleRangeId : 0;
3755     Объявляет — const TSet<int32>* const DebugFilterSet = Context.Filter.VertexSet.IsEmpty() ? nullptr : Cloth->GetVertexSetByName(Solver, Context.Filter.VertexSet);
3756     Объявляет — const int32 GlobalParticleOffset = Solver->GetGlobalParticleOffset(ParticleRangeId);
3757     Объявляет — auto ShouldDrawParticle = [&Context, DebugFilterSet, GlobalParticleOffset](const int32 Index) { return Private::ShouldDrawParticle(Context.Filter, DebugFilterSet, Index, GlobalParticleOffset); };
3761     Объявляет — const TConstArrayView<Softs::FSolverVec3> Positions = Cloth->GetParticlePositions(Solver);
3762     Объявляет — const TConstArrayView<Softs::FSolverReal> InvMasses = Cloth->GetParticleInvMasses(Solver);
3763     Цикл — for (int32 VertexIndex = 0; VertexIndex < Positions.Num(); ++VertexIndex)
3765       Объявляет — const bool bIsKinematic0 = (InvMasses[VertexIndex] == (Softs::FSolverReal)0.);
3766       Если (bIsKinematic0 || !ShouldDrawParticle(VertexIndex))
3768         Переходит к следующей итерации — continue;
3771       Объявляет — const FVec3 Pos0 = GetWorldPosition(*Solver, Positions[VertexIndex]);
3772       Объявляет — const FReal Radius1 = (FReal)CollisionConstraints->GetParticleClothThickness(VertexIndex + Offset);
3773       Вызывает DrawSphere(Context.PDI, Pos0, FQuat::Identity, Radius1, FLinearColor::White, nullptr)
```

<a id="sym-111820"></a>

## Chaos::FClothVisualizationNoGC::DrawClothCollisionThickness::__anonc1e6f1903d02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 3758 · function

```
Chaos::FClothVisualizationNoGC::DrawClothCollisionThickness::__anonc1e6f1903d02(const int32 Index)
```

Лямбда AST · строки 3758–3760

```
3757 Захват лямбды — [&Context, DebugFilterSet, GlobalParticleOffset]
3759 Возвращает Private::ShouldDrawParticle(Context.Filter, DebugFilterSet, Index, GlobalParticleOffset)
```

<a id="sym-111821"></a>

## Chaos::FClothVisualizationNoGC::DrawInnerCollisionThickness

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 3779 · function

```
void Chaos::FClothVisualizationNoGC::DrawInnerCollisionThickness(const FDrawContext & Context) const
```

AST · строки 3779–3821

```
3781 Если (!Solver)
3783   Завершает вызов без значения
3786 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
3788   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
3789   Если (ParticleRangeId == INDEX_NONE)
3791     Переходит к следующей итерации — continue;
3794   Объявляет — const FClothConstraints& ClothConstraints = Solver->GetClothConstraints(ParticleRangeId);
3796   Если (const Softs::FPBDSoftBodyCollisionConstraint* const CollisionConstraints = ClothConstraints.GetCollisionConstraint().Get())
3798     Объявляет — const int32 Offset = Solver->IsLegacySolver() ? ParticleRangeId : 0;
3799     Объявляет — const TSet<int32>* const DebugFilterSet = Context.Filter.VertexSet.IsEmpty() ? nullptr : Cloth->GetVertexSetByName(Solver, Context.Filter.VertexSet);
3800     Объявляет — const int32 GlobalParticleOffset = Solver->GetGlobalParticleOffset(ParticleRangeId);
3801     Объявляет — auto ShouldDrawParticle = [&Context, DebugFilterSet, GlobalParticleOffset](const int32 Index) { return Private::ShouldDrawParticle(Context.Filter, DebugFilterSet, Index, GlobalParticleOffset); };
3805     Объявляет — const TConstArrayView<Softs::FSolverVec3> Positions = Cloth->GetParticlePositions(Solver);
3806     Объявляет — const TConstArrayView<Softs::FSolverReal> InvMasses = Cloth->GetParticleInvMasses(Solver);
3807     Цикл — for (int32 VertexIndex = 0; VertexIndex < Positions.Num(); ++VertexIndex)
3809       Объявляет — const bool bIsKinematic0 = (InvMasses[VertexIndex] == (Softs::FSolverReal)0.);
3810       Если (bIsKinematic0 || !ShouldDrawParticle(VertexIndex))
3812         Переходит к следующей итерации — continue;
3815       Объявляет — const FVec3 Pos0 = GetWorldPosition(*Solver, Positions[VertexIndex]);
3816       Объявляет — const FReal Radius1 = (FReal)CollisionConstraints->GetParticleInnerThickness(VertexIndex + Offset);
3817       Вызывает DrawSphere(Context.PDI, Pos0, FQuat::Identity, Radius1, FLinearColor::Gray, nullptr)
```

<a id="sym-111822"></a>

## Chaos::FClothVisualizationNoGC::DrawInnerCollisionThickness::__anonc1e6f1903e02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 3802 · function

```
Chaos::FClothVisualizationNoGC::DrawInnerCollisionThickness::__anonc1e6f1903e02(const int32 Index)
```

Лямбда AST · строки 3802–3804

```
3801 Захват лямбды — [&Context, DebugFilterSet, GlobalParticleOffset]
3803 Возвращает Private::ShouldDrawParticle(Context.Filter, DebugFilterSet, Index, GlobalParticleOffset)
```

<a id="sym-111823"></a>

## Chaos::FClothVisualizationNoGC::DrawKinematicColliderWired

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 3823 · function

```
void Chaos::FClothVisualizationNoGC::DrawKinematicColliderWired(const FDrawContext & Context) const
```

AST · строки 3823–3861

```
3825 Если (!Solver)
3827   Завершает вызов без значения
3830 Объявляет — static const FLinearColor WireframeColor = FColor::Silver;
3831 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
3833   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
3834   Если (ParticleRangeId == INDEX_NONE)
3836     Переходит к следующей итерации — continue;
3839   Объявляет — const FClothConstraints& ClothConstraints = Solver->GetClothConstraints(ParticleRangeId);
3840   Если (const Softs::FPBDTriangleMeshCollisions* const SelfCollisionInit = ClothConstraints.GetSelfCollisionInit().Get())
3842     Объявляет — const FTriangleMesh& KinematicColliderMesh = SelfCollisionInit->GetCollidableSubMesh().GetKinematicColliderSubMesh();
3844     Объявляет — const int32 Offset = Solver->IsLegacySolver() ? ParticleRangeId : 0;
3845     Объявляет — const TConstArrayView<TVec3<int32>> Elements = KinematicColliderMesh.GetElements();
3846     Объявляет — const TConstArrayView<Softs::FSolverVec3> Positions = Cloth->GetParticlePositions(Solver);
3847     Цикл — for (int32 ElementIndex = 0; ElementIndex < Elements.Num(); ++ElementIndex)
3849       Объявляет — const TVec3<int32>& Element = Elements[ElementIndex];
3851       Объявляет — const FVector Pos0 = GetWorldPosition(*Solver, Positions[Element.X - Offset]);
3852       Объявляет — const FVector Pos1 = GetWorldPosition(*Solver, Positions[Element.Y - Offset]);
3853       Объявляет — const FVector Pos2 = GetWorldPosition(*Solver, Positions[Element.Z - Offset]);
3855       Вызывает DrawLine(Context.PDI, Pos0, Pos1, WireframeColor)
3856       Вызывает DrawLine(Context.PDI, Pos1, Pos2, WireframeColor)
3857       Вызывает DrawLine(Context.PDI, Pos2, Pos0, WireframeColor)
```

<a id="sym-111824"></a>

## Chaos::FClothVisualizationNoGC::DrawClothClothConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 3863 · function

```
void Chaos::FClothVisualizationNoGC::DrawClothClothConstraints(const FDrawContext & Context) const
```

AST · строки 3863–4013

```
3865 Если (!Solver)
3867   Завершает вызов без значения
3869 Объявляет — static const FLinearColor ActiveConstraintColor = FColor::Turquoise;
3870 Объявляет — static const FLinearColor InactiveConstraintColor = FColor::Silver;
3871 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
3873   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
3874   Если (ParticleRangeId == INDEX_NONE)
3876     Переходит к следующей итерации — continue;
3879   Объявляет — const FClothConstraints& ClothConstraints = Solver->GetClothConstraints(ParticleRangeId);
3880   Объявляет — const int32 Offset = Solver->IsLegacySolver() ? ParticleRangeId : 0;
3881   Объявляет — const TSet<int32>* const DebugFilterSet = Context.Filter.VertexSet.IsEmpty() ? nullptr : Cloth->GetVertexSetByName(Solver, Context.Filter.VertexSet);
3882   Объявляет — const int32 GlobalParticleOffset = Solver->GetGlobalParticleOffset(ParticleRangeId);
3883   Если (const Softs::FXPBDVertexConstraints* const ClothVertexConstraints = ClothConstraints.GetClothVertexSpringConstraints().Get())
3885     Объявляет — const TConstArrayView<Softs::FSolverVec3> Positions = Cloth->GetParticlePositions(Solver);
3886     Объявляет — const TArray<TVec2<int32>>& Constraints = ClothVertexConstraints->GetConstraints();
3887     Объявляет — const TArray<Softs::FSolverReal>& SpringLengths = ClothVertexConstraints->GetSpringLengths();
3888     Объявляет — auto ShouldDrawConstraint2 = [&Context, DebugFilterSet, GlobalParticleOffset, Offset](const TVec2<int32>& Element) { return Private::ShouldDrawConstraint2(Context.Filter, DebugFilterSet, Element, GlobalParticleOffset - Offset, -Offset); };
3892     Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < Constraints.Num(); ++ConstraintIndex)
3894       Если (ShouldDrawConstraint2(Constraints[ConstraintIndex]))
3896         Объявляет — const Softs::FSolverVec3& P1 = Positions[Constraints[ConstraintIndex][0]];
3897         Объявляет — const Softs::FSolverVec3& P2 = Positions[Constraints[ConstraintIndex][1]];
3899         Объявляет — const Softs::FSolverReal DistSq = Softs::FSolverVec3::DistSquared(P1, P2);
3900         Объявляет — const Softs::FSolverReal Stiffness = DistSq >= FMath::Square(SpringLengths[ConstraintIndex]) ? ClothVertexConstraints->GetExtensionStiffness(ConstraintIndex) : ClothVertexConstraints->GetCompressionStiffness(ConstraintIndex);
3901         Объявляет — const bool bIsActive = Stiffness > (Softs::FSolverReal)0.f;
3902         Объявляет — const FVec3 Pos0 = GetWorldPosition(*Solver, P1);
3903         Объявляет — const FVec3 Pos1 = GetWorldPosition(*Solver, P2);
3904         Объявляет — const FLinearColor& ConstraintColor = bIsActive ? ActiveConstraintColor : InactiveConstraintColor;
3905         Вызывает DrawLine(Context.PDI, Pos0, Pos1, ConstraintColor)
3906         Вызывает DrawPoint(Context.PDI, Pos0, ConstraintColor, nullptr)
3907         Вызывает DrawPoint(Context.PDI, Pos1, ConstraintColor, nullptr)
3911   Если (const Softs::FXPBDVertexFaceConstraints* const ClothVertexFaceConstraints = ClothConstraints.GetClothVertexFaceSpringConstraints().Get())
3913     Объявляет — const TConstArrayView<Softs::FSolverVec3> Positions = Cloth->GetParticlePositions(Solver);
3914     Объявляет — const TArray<TVec4<int32>>& Constraints = ClothVertexFaceConstraints->GetConstraints();
3915     Объявляет — const TArray<TVec4<Softs::FSolverReal>>& Weights = ClothVertexFaceConstraints->GetWeights();
3916     Объявляет — const TArray<Softs::FSolverReal>& SpringLengths = ClothVertexFaceConstraints->GetSpringLengths();
3917     Объявляет — auto ShouldDrawConstraint4 = [&Context, DebugFilterSet, GlobalParticleOffset, Offset](const TVec4<int32>& Element) { return Private::ShouldDrawConstraint4(Context.Filter, DebugFilterSet, Element, GlobalParticleOffset - Offset, -Offset); };
3921     Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < Constraints.Num(); ++ConstraintIndex)
3923       Если (ShouldDrawConstraint4(Constraints[ConstraintIndex]))
3925         Объявляет — const Softs::FSolverVec3& P1 = Positions[Constraints[ConstraintIndex][0]];
3926         Объявляет — const Softs::FSolverVec3& P2 = Positions[Constraints[ConstraintIndex][1]];
3927         Объявляет — const Softs::FSolverVec3& P3 = Positions[Constraints[ConstraintIndex][2]];
3928         Объявляет — const Softs::FSolverVec3& P4 = Positions[Constraints[ConstraintIndex][3]];
3930         Объявляет — const Softs::FSolverVec3 P = -Weights[ConstraintIndex][1] * P2 - Weights[ConstraintIndex][2] * P3 - Weights[ConstraintIndex][3] * P4;
3932         Объявляет — const Softs::FSolverReal DistSq = Softs::FSolverVec3::DistSquared(P1, P);
3933         Объявляет — const Softs::FSolverReal Stiffness = DistSq >= FMath::Square(SpringLengths[ConstraintIndex]) ? ClothVertexFaceConstraints->GetExtensionStiffness(ConstraintIndex) : ClothVertexFaceConstraints->GetCompressionStiffness(ConstraintIndex);
3934         Объявляет — const bool bIsActive = Stiffness > (Softs::FSolverReal)0.f;
3935         Объявляет — const FVec3 Pos0 = GetWorldPosition(*Solver, P1);
3936         Объявляет — const FVec3 Pos1 = GetWorldPosition(*Solver, P);
3937         Объявляет — const FLinearColor& ConstraintColor = bIsActive ? ActiveConstraintColor : InactiveConstraintColor;
3938         Вызывает DrawLine(Context.PDI, Pos0, Pos1, ConstraintColor)
3939         Вызывает DrawPoint(Context.PDI, Pos0, ConstraintColor, nullptr)
3940         Вызывает DrawPoint(Context.PDI, Pos1, ConstraintColor, nullptr)
3944   Если (const Softs::FXPBDFaceConstraints* const ClothFaceConstraints = ClothConstraints.GetClothFaceSpringConstraints().Get())
3946     Объявляет — const TConstArrayView<Softs::FSolverVec3> Positions = Cloth->GetParticlePositions(Solver);
3947     Объявляет — const TArray<TVector<int32,6>>& Constraints = ClothFaceConstraints->GetConstraints();
3948     Объявляет — const TArray<TVector<Softs::FSolverReal,6>>& Weights = ClothFaceConstraints->GetWeights();
3949     Объявляет — const TArray<Softs::FSolverReal>& SpringLengths = ClothFaceConstraints->GetSpringLengths();
3950     Объявляет — auto ShouldDrawConstraint6 = [&Context, DebugFilterSet, GlobalParticleOffset, Offset](const TVector<int32, 6>& Element) { return Private::ShouldDrawElement(Context.Filter, DebugFilterSet, TVec3<int32>(Element[0], Element[1], Element[2]), GlobalParticleOffset - Offset, -Offset) || Private::ShouldDrawElement(Context.Filter, DebugFilterSet, TVec3<int32>(Element[3], Element[4], Element[5]), GlobalParticleOffset - Offset, -Offset); };
3955     Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < Constraints.Num(); ++ConstraintIndex)
3957       Если (ShouldDrawConstraint6(Constraints[ConstraintIndex]))
3959         Объявляет — const Softs::FSolverVec3& P1 = Positions[Constraints[ConstraintIndex][0]];
3960         Объявляет — const Softs::FSolverVec3& P2 = Positions[Constraints[ConstraintIndex][1]];
3961         Объявляет — const Softs::FSolverVec3& P3 = Positions[Constraints[ConstraintIndex][2]];
3962         Объявляет — const Softs::FSolverVec3& P4 = Positions[Constraints[ConstraintIndex][3]];
3963         Объявляет — const Softs::FSolverVec3& P5 = Positions[Constraints[ConstraintIndex][4]];
3964         Объявляет — const Softs::FSolverVec3& P6 = Positions[Constraints[ConstraintIndex][5]];
3966         Объявляет — const Softs::FSolverVec3 Ps = Weights[ConstraintIndex][0] * P1 + Weights[ConstraintIndex][1] * P2 + Weights[ConstraintIndex][2] * P3;
3967         Объявляет — const Softs::FSolverVec3 Pt = -Weights[ConstraintIndex][3] * P4 - Weights[ConstraintIndex][4] * P5 - Weights[ConstraintIndex][5] * P6;
3969         Объявляет — const Softs::FSolverReal DistSq = Softs::FSolverVec3::DistSquared(Ps, Pt);
3970         Объявляет — const Softs::FSolverReal Stiffness = DistSq >= FMath::Square(SpringLengths[ConstraintIndex]) ? ClothFaceConstraints->GetExtensionStiffness(ConstraintIndex) : ClothFaceConstraints->GetCompressionStiffness(ConstraintIndex);
3971         Объявляет — const bool bIsActive = Stiffness > (Softs::FSolverReal)0.f;
3972         Объявляет — const FVec3 Pos0 = GetWorldPosition(*Solver, Ps);
3973         Объявляет — const FVec3 Pos1 = GetWorldPosition(*Solver, Pt);
3974         Объявляет — const FLinearColor& ConstraintColor = bIsActive ? ActiveConstraintColor : InactiveConstraintColor;
3975         Вызывает DrawLine(Context.PDI, Pos0, Pos1, ConstraintColor)
3976         Вызывает DrawPoint(Context.PDI, Pos0, ConstraintColor, nullptr)
3977         Вызывает DrawPoint(Context.PDI, Pos1, ConstraintColor, nullptr)
3981   Если (const Softs::FPBDVertexFaceRepulsionConstraints* const RepulsionConstraints = ClothConstraints.GetRepulsionConstraints().Get())
3983     Объявляет — const TConstArrayView<Softs::FSolverVec3> Positions = Cloth->GetParticlePositions(Solver);
3984     Объявляет — const TArray<TVec4<int32>>& Constraints = RepulsionConstraints->GetConstraints();
3985     Объявляет — const TArray<bool>& IsActive = RepulsionConstraints->GetConstraintIsActive();
3986     Объявляет — auto ShouldDrawConstraint4 = [&Context, DebugFilterSet, GlobalParticleOffset, Offset](const TVec4<int32>& Element) { return Private::ShouldDrawConstraint4(Context.Filter, DebugFilterSet, Element, GlobalParticleOffset - Offset, -Offset); };
3990     Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < Constraints.Num(); ++ConstraintIndex)
3992       Если (ShouldDrawConstraint4(Constraints[ConstraintIndex]))
3994         Объявляет — const Softs::FSolverVec3& P1 = Positions[Constraints[ConstraintIndex][0]];
3995         Объявляет — const Softs::FSolverVec3& P2 = Positions[Constraints[ConstraintIndex][1]];
3996         Объявляет — const Softs::FSolverVec3& P3 = Positions[Constraints[ConstraintIndex][2]];
3997         Объявляет — const Softs::FSolverVec3& P4 = Positions[Constraints[ConstraintIndex][3]];
3999         Объявляет — FSolverVec3 Bary;
4000         Объявляет — const Softs::FSolverVec3 P = FindClosestPointAndBaryOnTriangle(P2, P3, P4, P1, Bary);
4002         Объявляет — const Softs::FSolverReal DistSq = Softs::FSolverVec3::DistSquared(P1, P);
4003         Объявляет — const FVec3 Pos0 = GetWorldPosition(*Solver, P1);
4004         Объявляет — const FVec3 Pos1 = GetWorldPosition(*Solver, P);
4005         Объявляет — const FLinearColor& ConstraintColor = IsActive[ConstraintIndex] ? ActiveConstraintColor : InactiveConstraintColor;
4006         Вызывает DrawLine(Context.PDI, Pos0, Pos1, ConstraintColor)
4007         Вызывает DrawPoint(Context.PDI, Pos0, ConstraintColor, nullptr)
4008         Вызывает DrawPoint(Context.PDI, Pos1, ConstraintColor, nullptr)
```

<a id="sym-111825"></a>

## Chaos::FClothVisualizationNoGC::DrawClothClothConstraints::__anonc1e6f1903f02

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 3889 · function

```
Chaos::FClothVisualizationNoGC::DrawClothClothConstraints::__anonc1e6f1903f02(const TVec2<int32>& Element)
```

Лямбда AST · строки 3889–3891

```
3888 Захват лямбды — [&Context, DebugFilterSet, GlobalParticleOffset, Offset]
3890 Возвращает Private::ShouldDrawConstraint2(Context.Filter, DebugFilterSet, Element, GlobalParticleOffset - Offset, -Offset)
```

<a id="sym-111826"></a>

## Chaos::FClothVisualizationNoGC::DrawClothClothConstraints::__anonc1e6f1904002

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 3918 · function

```
Chaos::FClothVisualizationNoGC::DrawClothClothConstraints::__anonc1e6f1904002(const TVec4<int32>& Element)
```

Лямбда AST · строки 3918–3920

```
3917 Захват лямбды — [&Context, DebugFilterSet, GlobalParticleOffset, Offset]
3919 Возвращает Private::ShouldDrawConstraint4(Context.Filter, DebugFilterSet, Element, GlobalParticleOffset - Offset, -Offset)
```

<a id="sym-111827"></a>

## Chaos::FClothVisualizationNoGC::DrawClothClothConstraints::__anonc1e6f1904102

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 3951 · function

```
Chaos::FClothVisualizationNoGC::DrawClothClothConstraints::__anonc1e6f1904102(const TVector<int32, 6>& Element)
```

Лямбда AST · строки 3951–3954

```
3950 Захват лямбды — [&Context, DebugFilterSet, GlobalParticleOffset, Offset]
3952 Возвращает Private::ShouldDrawElement(Context.Filter, DebugFilterSet, TVec3<int32>(Element[0], Element[1], Element[2]), GlobalParticleOffset - Offset, -Offset) || Private::ShouldDrawElement(Context.Filter, DebugFilterSet, TVec3<int32>(Element[3], Element[4], Element[5]), GlobalParticleOffset - Offset, -Offset)
```

<a id="sym-111828"></a>

## Chaos::FClothVisualizationNoGC::DrawClothClothConstraints::__anonc1e6f1904202

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 3987 · function

```
Chaos::FClothVisualizationNoGC::DrawClothClothConstraints::__anonc1e6f1904202(const TVec4<int32>& Element)
```

Лямбда AST · строки 3987–3989

```
3986 Захват лямбды — [&Context, DebugFilterSet, GlobalParticleOffset, Offset]
3988 Возвращает Private::ShouldDrawConstraint4(Context.Filter, DebugFilterSet, Element, GlobalParticleOffset - Offset, -Offset)
```

<a id="sym-111829"></a>

## Chaos::FClothVisualizationNoGC::DrawTeleportReset

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 4015 · function

```
void Chaos::FClothVisualizationNoGC::DrawTeleportReset(const FDrawContext & Context) const
```

AST · строки 4015–4065

```
4017 Если (!Solver)
4019   Завершает вызов без значения
4021 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
4023   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
4024   Если (ParticleRangeId == INDEX_NONE)
4026     Переходит к следующей итерации — continue;
4029   Объявляет — FLinearColor Color;
4030   Объявляет — constexpr FRealSingle ColorHysteresis = .25f;
4031   Если (Cloth->GetTimeSinceLastReset() <= Cloth->GetTimeSinceLastTeleport())
4034     Записывает в Color.R значение 1.f
4035     Записывает в Color.A значение 1.f
4036     Записывает в Color.G значение Color.B = Cloth->GetTimeSinceLastReset() == 0.f ? 0.f : FMath::Clamp(.5f * (Cloth->GetTimeSinceLastReset() / ColorHysteresis + 1.f), 0.f, 1.f)
4038   Иначе
4041     Записывает в Color.G значение 1.f
4042     Записывает в Color.A значение 1.f
4043     Записывает в Color.R значение Color.B = Cloth->GetTimeSinceLastTeleport() == 0.f ? 0.f : FMath::Clamp(.5f * (Cloth->GetTimeSinceLastReset() / ColorHysteresis + 1.f), 0.f, 1.f)
4047   Объявляет — const int32 Offset = Solver->IsLegacySolver() ? ParticleRangeId : 0;
4049   Объявляет — const TConstArrayView<TVec3<int32>> Elements = Cloth->GetTriangleMesh(Solver).GetElements();
4050   Объявляет — const TConstArrayView<Softs::FSolverVec3> Positions = Cloth->GetParticlePositions(Solver);
4052   Цикл — for (int32 ElementIndex = 0; ElementIndex < Elements.Num(); ++ElementIndex)
4054     Объявляет — const TVec3<int32>& Element = Elements[ElementIndex];
4056     Объявляет — const FVector Pos0 = GetWorldPosition(*Solver, Positions[Element.X - Offset]);
4057     Объявляет — const FVector Pos1 = GetWorldPosition(*Solver, Positions[Element.Y - Offset]);
4058     Объявляет — const FVector Pos2 = GetWorldPosition(*Solver, Positions[Element.Z - Offset]);
4060     Вызывает DrawLine(Context.PDI, Pos0, Pos1, Color)
4061     Вызывает DrawLine(Context.PDI, Pos1, Pos2, Color)
4062     Вызывает DrawLine(Context.PDI, Pos2, Pos0, Color)
```

<a id="sym-111830"></a>

## Chaos::FClothVisualizationNoGC::DrawExtremlyDeformedEdges

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 4067 · function

```
void Chaos::FClothVisualizationNoGC::DrawExtremlyDeformedEdges(const FDrawContext & Context) const
```

AST · строки 4067–4110

```
4069 Объявляет — static const FLinearColor DynamicColor = FColor::Red;
4070 Объявляет — static const FLinearColor KinematicColor = FColor::Purple;
4072 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
4074   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
4075   Если (ParticleRangeId == INDEX_NONE)
4077     Переходит к следующей итерации — continue;
4080   Объявляет — const int32 Offset = Solver->IsLegacySolver() ? ParticleRangeId : 0;
4081   Объявляет — const TSet<int32>* const DebugFilterSet = Context.Filter.VertexSet.IsEmpty() ? nullptr : Cloth->GetVertexSetByName(Solver, Context.Filter.VertexSet);
4082   Объявляет — const int32 GlobalParticleOffset = Solver->GetGlobalParticleOffset(ParticleRangeId);
4083   Объявляет — auto ShouldDrawConstraint2 = [&Context, DebugFilterSet, GlobalParticleOffset, Offset](const TVec2<int32>& Element) { return Private::ShouldDrawConstraint2(Context.Filter, DebugFilterSet, Element, GlobalParticleOffset - Offset, -Offset); };
4087   Объявляет — const FClothConstraints& ClothConstraint = Solver->GetClothConstraints(ParticleRangeId);
4088   Если (const Softs::FPBDExtremeDeformationConstraints* const ExtremeDeformationConstraints = Solver->GetClothConstraints(ParticleRangeId).GetExtremeDeformationConstraints().Get())
4090     Объявляет — const TConstArrayView<Softs::FSolverVec3> Positions = Cloth->GetParticlePositions(Solver);
4091     Объявляет — const TConstArrayView<Softs::FSolverReal> InvMasses = Cloth->GetParticleInvMasses(Solver);
4092     Объявляет — const TArray<TVec2<int32>> ExtremelyDeformedEdges = Solver->IsLegacySolver() ? ExtremeDeformationConstraints->GetExtremelyDeformedEdges(Solver->GetParticleXs()) : ExtremeDeformationConstraints->GetExtremelyDeformedEdges(Solver->GetParticleXsView(ParticleRangeId));
4095     Вызывает check(InvMasses.Num() == Positions.Num())
4096     Цикл — for (int32 EdgeIndex = 0; EdgeIndex < ExtremelyDeformedEdges.Num(); ++EdgeIndex)
4098       Объявляет — const TVec2<int32>& Edge = ExtremelyDeformedEdges[EdgeIndex];
4099       Если (ShouldDrawConstraint2(Edge))
4101         Объявляет — const FVector Pos0 = GetWorldPosition(*Solver, Positions[Edge[0] - Offset]);
4102         Объявляет — const FVector Pos1 = GetWorldPosition(*Solver, Positions[Edge[1] - Offset]);
4103         Объявляет — const bool bIsKinematic0 = (InvMasses[Edge[0] - Offset] == (Softs::FSolverReal)0.);
4104         Объявляет — const bool bIsKinematic1 = (InvMasses[Edge[1] - Offset] == (Softs::FSolverReal)0.);
4105         Вызывает DrawLine(Context.PDI, Pos0, Pos1, bIsKinematic0 && bIsKinematic1 ? KinematicColor : DynamicColor)
```

<a id="sym-111831"></a>

## Chaos::FClothVisualizationNoGC::DrawExtremlyDeformedEdges::__anonc1e6f1904302

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 4084 · function

```
Chaos::FClothVisualizationNoGC::DrawExtremlyDeformedEdges::__anonc1e6f1904302(const TVec2<int32>& Element)
```

Лямбда AST · строки 4084–4086

```
4083 Захват лямбды — [&Context, DebugFilterSet, GlobalParticleOffset, Offset]
4085 Возвращает Private::ShouldDrawConstraint2(Context.Filter, DebugFilterSet, Element, GlobalParticleOffset - Offset, -Offset)
```

<a id="sym-111832"></a>

## Chaos::FClothVisualizationNoGC::GetAllWeightMapNames

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 4113 · function

```
TArray<FString> Chaos::FClothVisualizationNoGC::GetAllWeightMapNames() const
```

AST · строки 4113–4121

```
4115 Объявляет — TSet<FString> AllNames;
4116 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
4118   Вызывает AllNames.Append(Cloth->GetAllWeightMapNames())
4120 Возвращает AllNames.Array()
```

<a id="sym-111833"></a>

## Chaos::FClothVisualizationNoGC::GetAllMorphTargetNames

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 4123 · function

```
TArray<FString> Chaos::FClothVisualizationNoGC::GetAllMorphTargetNames() const
```

AST · строки 4123–4131

```
4125 Объявляет — TSet<FString> AllNames;
4126 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
4128   Вызывает AllNames.Append(Cloth->GetAllMorphTargetNames())
4130 Возвращает AllNames.Array()
```

<a id="sym-111834"></a>

## Chaos::FClothVisualizationNoGC::GetAllVertexSetNames

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 4133 · function

```
TArray<FString> Chaos::FClothVisualizationNoGC::GetAllVertexSetNames() const
```

AST · строки 4133–4141

```
4135 Объявляет — TSet<FString> AllNames;
4136 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
4138   Вызывает AllNames.Append(Cloth->GetAllVertexSetNames())
4140 Возвращает AllNames.Array()
```

<a id="sym-111835"></a>

## Chaos::FClothVisualizationNoGC::GetAllAccessoryMeshNames

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 4143 · function

```
TArray<FName> Chaos::FClothVisualizationNoGC::GetAllAccessoryMeshNames() const
```

AST · строки 4143–4151

```
4145 Объявляет — TSet<FName> AllNames;
4146 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
4148   Вызывает AllNames.Append(Cloth->GetAllAccessoryMeshNames())
4150 Возвращает AllNames.Array()
```

<a id="sym-111836"></a>

## Chaos::FClothVisualizationNoGC::DrawKinematicColliderShaded

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 4153 · function

```
void Chaos::FClothVisualizationNoGC::DrawKinematicColliderShaded(const FDrawContext & Context) const
```

AST · строки 4153–4199

```
4155 Если (!Solver || !FMaterials::GetInstance().GetCollisionMaterial())
4157   Завершает вызов без значения
4160 Объявляет — FDynamicMeshBuilder MeshBuilder(Context.PDI->View->GetFeatureLevel());
4161 Объявляет — int32 VertexIndex = 0;
4163 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
4165   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
4166   Если (ParticleRangeId == INDEX_NONE)
4168     Переходит к следующей итерации — continue;
4171   Объявляет — const FClothConstraints& ClothConstraints = Solver->GetClothConstraints(ParticleRangeId);
4172   Если (const Softs::FPBDTriangleMeshCollisions* const SelfCollisionInit = ClothConstraints.GetSelfCollisionInit().Get())
4174     Объявляет — const FTriangleMesh& KinematicColliderMesh = SelfCollisionInit->GetCollidableSubMesh().GetKinematicColliderSubMesh();
4176     Объявляет — const int32 Offset = Solver->IsLegacySolver() ? ParticleRangeId : 0;
4177     Объявляет — const TConstArrayView<TVec3<int32>> Elements = KinematicColliderMesh.GetElements();
4178     Объявляет — const TConstArrayView<Softs::FSolverVec3> Positions = Cloth->GetParticlePositions(Solver);
4179     Цикл — for (int32 ElementIndex = 0; ElementIndex < Elements.Num(); ++ElementIndex, VertexIndex += 3)
4181       Объявляет — const TVec3<int32>& Element = Elements[ElementIndex];
4182       Объявляет — const FVector3f Pos0(Positions[Element.X - Offset]);
4183       Объявляет — const FVector3f Pos1(Positions[Element.Y - Offset]);
4184       Объявляет — const FVector3f Pos2(Positions[Element.Z - Offset]);
4186       Объявляет — const FVector3f Normal = FVector3f::CrossProduct(Pos2 - Pos0, Pos1 - Pos0).GetSafeNormal();
4187       Объявляет — const FVector3f Tangent = ((Pos1 + Pos2) * 0.5f - Pos0).GetSafeNormal();
4189       Вызывает MeshBuilder.AddVertex(FDynamicMeshVertex(Pos0, Tangent, Normal, FVector2f(0.f, 0.f), FColor::White))
4190       Вызывает MeshBuilder.AddVertex(FDynamicMeshVertex(Pos1, Tangent, Normal, FVector2f(0.f, 1.f), FColor::White))
4191       Вызывает MeshBuilder.AddVertex(FDynamicMeshVertex(Pos2, Tangent, Normal, FVector2f(1.f, 1.f), FColor::White))
4192       Вызывает MeshBuilder.AddTriangle(VertexIndex, VertexIndex + 1, VertexIndex + 2)
4197 Объявляет — const FMatrix LocalSimSpaceToWorld = GetLocalSpaceToWorld(*Solver);
4198 Вызывает MeshBuilder.Draw(Context.PDI, LocalSimSpaceToWorld, FMaterials::GetInstance().GetCollisionMaterial()->GetRenderProxy(), Chaos::Private::GetDepthPriority(), false, false)
```

<a id="sym-111837"></a>

## Chaos::FClothVisualizationNoGC::DrawSimMorphTarget

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 4201 · function

```
void Chaos::FClothVisualizationNoGC::DrawSimMorphTarget(const FDrawContext & Context,const FString & Name) const
```

AST · строки 4201–4268

```
4203 Если (!Solver)
4205   Завершает вызов без значения
4207 Объявляет — static const FLinearColor Color = FColor::Turquoise;
4208 Перебор — for (const FClothingSimulationCloth* const Cloth : Solver->GetCloths())
4210   Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(Solver);
4211   Если (ParticleRangeId == INDEX_NONE)
4213     Переходит к следующей итерации — continue;
4216   Объявляет — const int32 LODIndex = Cloth->GetLODIndex(Solver);
4218   Если (const FClothingSimulationMesh* const Mesh = Cloth->GetMesh())
4220     Объявляет — int32 MorphTargetIndex = Mesh->FindMorphTargetByName(LODIndex, Name);
4221     Если (MorphTargetIndex == INDEX_NONE)
4223       Записывает в MorphTargetIndex значение Cloth->GetCurrentMorphTargetIndex(Solver)
4226     Если (MorphTargetIndex != INDEX_NONE)
4228       Объявляет — TConstArrayView<FVector3f> PositionDeltas = Mesh->GetMorphTargetPositionDeltas(LODIndex, MorphTargetIndex);
4229       Объявляет — TConstArrayView<int32> Indices = Mesh->GetMorphTargetIndices(LODIndex, MorphTargetIndex);
4230       Объявляет — TConstArrayView<FVector3f> OrigPositions = Mesh->GetPositions(LODIndex);
4232       Объявляет — TArray<FVector3f> Positions(OrigPositions.GetData(), OrigPositions.Num());
4233       Цикл — for (int32 Index = 0; Index < Indices.Num(); ++Index)
4235         Объявляет — const int32 Vertex = Indices[Index];
4236         Обновляет Positions[Vertex] операцией += с PositionDeltas[Index]
4241       Объявляет — const int32 Offset = Solver->IsLegacySolver() ? ParticleRangeId : 0;
4242       Объявляет — const TSet<int32>* const DebugFilterSet = Context.Filter.VertexSet.IsEmpty() ? nullptr : Cloth->GetVertexSetByName(Solver, Context.Filter.VertexSet);
4243       Объявляет — const int32 GlobalParticleOffset = Solver->GetGlobalParticleOffset(ParticleRangeId);
4244       Объявляет — auto ShouldDrawElement = [&Context, DebugFilterSet, GlobalParticleOffset, Offset](const TVec3<int32>& Element) { return Private::ShouldDrawElement(Context.Filter, DebugFilterSet, Element, GlobalParticleOffset - Offset, -Offset); };
4249       Объявляет — const TConstArrayView<TVec3<int32>> Elements = Cloth->GetTriangleMesh(Solver).GetElements();
4250       Цикл — for (int32 ElementIndex = 0; ElementIndex < Elements.Num(); ++ElementIndex)
4252         Объявляет — const TVec3<int32>& Element = Elements[ElementIndex];
4253         Если (ShouldDrawElement(Element))
4256           Объявляет — const FVector Pos0 = GetWorldPosition(*Solver, Positions[Element.X - Offset]);
4257           Объявляет — const FVector Pos1 = GetWorldPosition(*Solver, Positions[Element.Y - Offset]);
4258           Объявляет — const FVector Pos2 = GetWorldPosition(*Solver, Positions[Element.Z - Offset]);
4260           Вызывает DrawLine(Context.PDI, Pos0, Pos1, Color)
4261           Вызывает DrawLine(Context.PDI, Pos1, Pos2, Color)
4262           Вызывает DrawLine(Context.PDI, Pos2, Pos0, Color)
```

<a id="sym-111838"></a>

## Chaos::FClothVisualizationNoGC::DrawSimMorphTarget::__anonc1e6f1904402

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothVisualization.cpp, строка 4245 · function

```
Chaos::FClothVisualizationNoGC::DrawSimMorphTarget::__anonc1e6f1904402(const TVec3<int32>& Element)
```

Лямбда AST · строки 4245–4247

```
4244 Захват лямбды — [&Context, DebugFilterSet, GlobalParticleOffset, Offset]
4246 Возвращает Private::ShouldDrawElement(Context.Filter, DebugFilterSet, Element, GlobalParticleOffset - Offset, -Offset)
```

<a id="sym-111839"></a>

## Chaos::FClothingAccessoryMeshData::FClothingAccessoryMeshData

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingAccessoryMeshData.cpp, строка 11 · function

```
Chaos::FClothingAccessoryMeshData::FClothingAccessoryMeshData(int32 InNumParticles,const FClothingSimulationAccessoryMesh & InAccessoryMesh)
```

AST · строки 11–18

```
14 Инициализирует — : NumParticles(InNumParticles) , AccessoryMesh(InAccessoryMesh)
17 Вызывает check(NumParticles == AccessoryMesh.GetNumPoints())
```

<a id="sym-111840"></a>

## Chaos::FClothingAccessoryMeshData::AllocateParticles

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingAccessoryMeshData.cpp, строка 20 · function

```
void Chaos::FClothingAccessoryMeshData::AllocateParticles()
```

AST · строки 20–29

```
22 Вызывает OldAnimationPositions.SetNum(NumParticles)
23 Вызывает AnimationPositions.SetNum(NumParticles)
24 Вызывает InterpolatedAnimationPositions.SetNum(NumParticles)
25 Вызывает OldAnimationNormals.SetNum(NumParticles)
26 Вызывает AnimationNormals.SetNum(NumParticles)
27 Вызывает InterpolatedAnimationNormals.SetNum(NumParticles)
28 Вызывает AnimationVelocities.SetNum(NumParticles)
```

<a id="sym-111841"></a>

## Chaos::FClothingAccessoryMeshData::DeallocateParticles

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingAccessoryMeshData.cpp, строка 31 · function

```
void Chaos::FClothingAccessoryMeshData::DeallocateParticles()
```

AST · строки 31–40

```
33 Вызывает OldAnimationPositions.Empty()
34 Вызывает AnimationPositions.Empty()
35 Вызывает InterpolatedAnimationPositions.Empty()
36 Вызывает OldAnimationNormals.Empty()
37 Вызывает AnimationNormals.Empty()
38 Вызывает InterpolatedAnimationNormals.Empty()
39 Вызывает AnimationVelocities.Empty()
```

<a id="sym-111842"></a>

## Chaos::FClothingAccessoryMeshData::ResetStartPose

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingAccessoryMeshData.cpp, строка 42 · function

```
void Chaos::FClothingAccessoryMeshData::ResetStartPose()
```

AST · строки 42–49

```
44 Записывает в OldAnimationPositions значение InterpolatedAnimationPositions = AnimationPositions
45 Записывает в OldAnimationNormals значение InterpolatedAnimationNormals = AnimationNormals
47 Вызывает AnimationVelocities.Reset()
48 Вызывает AnimationVelocities.SetNumZeroed(NumParticles)
```

<a id="sym-111843"></a>

## Chaos::FClothingAccessoryMeshData::Update

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingAccessoryMeshData.cpp, строка 51 · function

```
void Chaos::FClothingAccessoryMeshData::Update(const FClothingSimulationSolver * Solver)
```

AST · строки 51–59

```
53 Если (AnimationPositions.Num() == NumParticles)
55   Вызывает Swap(OldAnimationPositions, AnimationPositions)
56   Вызывает Swap(OldAnimationNormals, AnimationNormals)
57   Вызывает AccessoryMesh.Update(Solver, TArrayView<Softs::FSolverVec3>(AnimationPositions), TArrayView<Softs::FSolverVec3>(AnimationNormals))
```

<a id="sym-111844"></a>

## Chaos::FClothingAccessoryMeshData::ApplyPreSimulationTransforms

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingAccessoryMeshData.cpp, строка 61 · function

```
void Chaos::FClothingAccessoryMeshData::ApplyPreSimulationTransforms(const Softs::FSolverVec3 & DeltaLocalSpaceLocation,const Softs::FSolverRigidTransform3 & GroupSpaceTransform,const Softs::FSolverReal DeltaTime)
```

AST с фрагментами · строки 61–85

```
63 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FClothingAccessoryMeshData_ApplyPreSimulationTransforms)
64 Ветка препроцессора — #if INTEL_ISPC
65   Если (bRealTypeCompatibleWithISPC && bChaos_PreSimulationTransforms_ISPC_Enabled)
67     Вызывает ispc::ApplyAnimationPreSimulationTransform( (ispc::FVector3f*)OldAnimationPositions.GetData(), (ispc::FVector3f*)AnimationVelocities.GetData(), (const ispc::FVector3f*)AnimationPositions.GetData(), (const ispc::FTransform3f&)GroupSpaceTransform, (const ispc::FVector3f&)DeltaLocalSpaceLocation, DeltaTime, OldAnimationPositions.Num())
76   Фрагмент с неоднозначным синтаксисом — else
79 Цикл — for (int32 Index = 0; Index < OldAnimationPositions.Num(); ++Index)
81   Записывает в OldAnimationPositions[Index] значение GroupSpaceTransform.TransformPositionNoScale(OldAnimationPositions[Index]) - DeltaLocalSpaceLocation
82   Записывает в AnimationVelocities[Index] значение (AnimationPositions[Index] - OldAnimationPositions[Index]) / DeltaTime
```

<a id="sym-111845"></a>

## Chaos::FClothingAccessoryMeshData::PreSubstep

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingAccessoryMeshData.cpp, строка 87 · function

```
void Chaos::FClothingAccessoryMeshData::PreSubstep(const Softs::FSolverReal InterpolationAlpha)
```

AST с фрагментами · строки 87–113

```
89 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FClothingAccessoryMeshData_PreSubstep)
90 Ветка препроцессора — #if INTEL_ISPC
91   Если (bRealTypeCompatibleWithISPC && bChaos_PreSubstepInterpolation_ISPC_Enabled)
93     Вызывает ispc::PreSubstepInterpolation( (ispc::FVector3f*)InterpolatedAnimationPositions.GetData(), (ispc::FVector3f*)InterpolatedAnimationNormals.GetData(), (const ispc::FVector3f*)AnimationPositions.GetData(), (const ispc::FVector3f*)OldAnimationPositions.GetData(), (const ispc::FVector3f*)AnimationNormals.GetData(), (const ispc::FVector3f*)OldAnimationNormals.GetData(), InterpolationAlpha, 0, InterpolatedAnimationPositions.Num())
104   Фрагмент с неоднозначным синтаксисом — else
107 Цикл — for (int32 Index = 0; Index < InterpolatedAnimationPositions.Num(); ++Index)
109   Записывает в InterpolatedAnimationPositions[Index] значение InterpolationAlpha * AnimationPositions[Index] + ((Softs::FSolverReal)1. - InterpolationAlpha) * OldAnimationPositions[Index]
110   Записывает в InterpolatedAnimationNormals[Index] значение (InterpolationAlpha * AnimationNormals[Index] + ((Softs::FSolverReal)1. - InterpolationAlpha) * OldAnimationNormals[Index]).GetSafeNormal()
```

<a id="sym-111846"></a>

## Chaos::FClothingAccessoryMeshData::FClothingAccessoryMeshData

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingAccessoryMeshData.h, строка 17 · prototype

```
Chaos::FClothingAccessoryMeshData::FClothingAccessoryMeshData(int32 InNumParticles,const FClothingSimulationAccessoryMesh & InAccessoryMesh)
```

[Разбор связанной реализации](symbols-0112.md#sym-111839)

<a id="sym-111847"></a>

## Chaos::FClothingAccessoryMeshData::AllocateParticles

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingAccessoryMeshData.h, строка 21 · prototype

```
void Chaos::FClothingAccessoryMeshData::AllocateParticles()
```

[Разбор связанной реализации](symbols-0112.md#sym-111840)

<a id="sym-111848"></a>

## Chaos::FClothingAccessoryMeshData::DeallocateParticles

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingAccessoryMeshData.h, строка 22 · prototype

```
void Chaos::FClothingAccessoryMeshData::DeallocateParticles()
```

[Разбор связанной реализации](symbols-0112.md#sym-111841)

<a id="sym-111849"></a>

## Chaos::FClothingAccessoryMeshData::ResetStartPose

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingAccessoryMeshData.h, строка 23 · prototype

```
void Chaos::FClothingAccessoryMeshData::ResetStartPose()
```

[Разбор связанной реализации](symbols-0112.md#sym-111842)

<a id="sym-111850"></a>

## Chaos::FClothingAccessoryMeshData::Update

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingAccessoryMeshData.h, строка 24 · prototype

```
void Chaos::FClothingAccessoryMeshData::Update(const FClothingSimulationSolver * Solver)
```

[Разбор связанной реализации](symbols-0112.md#sym-111843)

<a id="sym-111851"></a>

## Chaos::FClothingAccessoryMeshData::ApplyPreSimulationTransforms

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingAccessoryMeshData.h, строка 25 · prototype

```
void Chaos::FClothingAccessoryMeshData::ApplyPreSimulationTransforms(const Softs::FSolverVec3 & DeltaLocalSpaceLocation,const Softs::FSolverRigidTransform3 & GroupSpaceTransform,const Softs::FSolverReal DeltaTime)
```

[Разбор связанной реализации](symbols-0112.md#sym-111844)

<a id="sym-111852"></a>

## Chaos::FClothingAccessoryMeshData::PreSubstep

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingAccessoryMeshData.h, строка 26 · prototype

```
void Chaos::FClothingAccessoryMeshData::PreSubstep(const Softs::FSolverReal InterpolationAlpha)
```

[Разбор связанной реализации](symbols-0112.md#sym-111845)

<a id="sym-111853"></a>

## Chaos::FClothingAccessoryMeshData::GetOldAnimationPositions

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingAccessoryMeshData.h, строка 28 · function

```
const TArray<Softs::FSolverVec3> & Chaos::FClothingAccessoryMeshData::GetOldAnimationPositions() const
```

Границы Ctags · строки 28–31

```
30 Возвращает OldAnimationPositions
```

<a id="sym-111854"></a>

## Chaos::FClothingAccessoryMeshData::GetAnimationPositions

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingAccessoryMeshData.h, строка 32 · function

```
const TArray<Softs::FSolverVec3> & Chaos::FClothingAccessoryMeshData::GetAnimationPositions() const
```

Границы Ctags · строки 32–35

```
34 Возвращает AnimationPositions
```

<a id="sym-111855"></a>

## Chaos::FClothingAccessoryMeshData::GetInterpolatedAnimationPositions

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingAccessoryMeshData.h, строка 36 · function

```
const TArray<Softs::FSolverVec3> & Chaos::FClothingAccessoryMeshData::GetInterpolatedAnimationPositions() const
```

Границы Ctags · строки 36–39

```
38 Возвращает InterpolatedAnimationPositions
```

<a id="sym-111856"></a>

## Chaos::FClothingAccessoryMeshData::GetOldAnimationNormals

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingAccessoryMeshData.h, строка 40 · function

```
const TArray<Softs::FSolverVec3> & Chaos::FClothingAccessoryMeshData::GetOldAnimationNormals() const
```

Границы Ctags · строки 40–43

```
42 Возвращает OldAnimationNormals
```

<a id="sym-111857"></a>

## Chaos::FClothingAccessoryMeshData::GetAnimationNormals

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingAccessoryMeshData.h, строка 44 · function

```
const TArray<Softs::FSolverVec3> & Chaos::FClothingAccessoryMeshData::GetAnimationNormals() const
```

Границы Ctags · строки 44–47

```
46 Возвращает AnimationNormals
```

<a id="sym-111858"></a>

## Chaos::FClothingAccessoryMeshData::GetInterpolatedAnimationNormals

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingAccessoryMeshData.h, строка 48 · function

```
const TArray<Softs::FSolverVec3> & Chaos::FClothingAccessoryMeshData::GetInterpolatedAnimationNormals() const
```

Границы Ctags · строки 48–51

```
50 Возвращает InterpolatedAnimationNormals
```

<a id="sym-111859"></a>

## Chaos::FClothingAccessoryMeshData::GetAnimationVelocities

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingAccessoryMeshData.h, строка 52 · function

```
const TArray<Softs::FSolverVec3> & Chaos::FClothingAccessoryMeshData::GetAnimationVelocities() const
```

Границы Ctags · строки 52–55

```
54 Возвращает AnimationVelocities
```

<a id="sym-111860"></a>

## Chaos::FClothingCacheSchema::RecordPostSolve

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingCacheSchema.cpp, строка 13 · function

```
void Chaos::FClothingCacheSchema::RecordPostSolve(const FClothingSimulationSolver & ClothSolver,FPendingFrameWrite & OutFrame,FReal InTime)
```

AST · строки 13–67

```
15 Объявляет — const int32 NumParticles = ClothSolver.GetNumActiveParticles();
16 Если (NumParticles > 0)
18   Объявляет — const Softs::FSolverVec3* const ParticleXs = ClothSolver.GetParticleXs(0);
19   Объявляет — const Softs::FSolverVec3* const ParticleVs = ClothSolver.GetParticleVs(0);
21   Объявляет — TArray<float> PendingVX, PendingVY, PendingVZ, PendingPX, PendingPY, PendingPZ;
22   Объявляет — TArray<int32>& PendingID = OutFrame.PendingChannelsIndices;
24   Вызывает PendingID.Reserve(NumParticles)
25   Вызывает PendingVX.Reserve(NumParticles)
26   Вызывает PendingVY.Reserve(NumParticles)
27   Вызывает PendingVZ.Reserve(NumParticles)
28   Вызывает PendingPX.Reserve(NumParticles)
29   Вызывает PendingPY.Reserve(NumParticles)
30   Вызывает PendingPZ.Reserve(NumParticles)
32   Объявляет — const TConstArrayView<const FClothingSimulationCloth*> Cloths = ClothSolver.GetCloths();
33   Цикл — for (int32 ClothIndex = 0; ClothIndex < Cloths.Num(); ++ClothIndex)
35     Объявляет — const FClothingSimulationCloth* Cloth = Cloths[ClothIndex];
36     Объявляет — const FTransform& ReferenceSpaceTransform = Cloth->GetReferenceSpaceTransform();
37     Объявляет — const FName ReferenceTransformNameAndIndex(ReferenceTransformsName, Cloth->GetGroupId());
38     Вызывает OutFrame.PendingNamedTransformData.Add(ReferenceTransformNameAndIndex, ReferenceSpaceTransform)
40     Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(&ClothSolver);
41     Объявляет — const int32 NumClothParticles = Cloth->GetNumParticles(&ClothSolver);
42     Объявляет — const int32 GlobalOffset = ClothSolver.GetGlobalParticleOffset(ParticleRangeId);
43     Цикл — for (int32 ParticleIndex = GlobalOffset; ParticleIndex < GlobalOffset + NumClothParticles; ++ParticleIndex)
45       Объявляет — const Softs::FSolverVec3& ParticleV = ParticleVs[ParticleIndex];
46       Объявляет — const Softs::FSolverVec3& ParticleX = ParticleXs[ParticleIndex];
49       Вызывает PendingID.Add(ParticleIndex)
50       Вызывает PendingVX.Add(ParticleV.X)
51       Вызывает PendingVY.Add(ParticleV.Y)
52       Вызывает PendingVZ.Add(ParticleV.Z)
54       Вызывает PendingPX.Add(ParticleX.X)
55       Вызывает PendingPY.Add(ParticleX.Y)
56       Вызывает PendingPZ.Add(ParticleX.Z)
60   Вызывает OutFrame.PendingChannelsData.Add(VelocityXName, PendingVX)
61   Вызывает OutFrame.PendingChannelsData.Add(VelocityYName, PendingVY)
62   Вызывает OutFrame.PendingChannelsData.Add(VelocityZName, PendingVZ)
63   Вызывает OutFrame.PendingChannelsData.Add(PositionXName, PendingPX)
64   Вызывает OutFrame.PendingChannelsData.Add(PositionYName, PendingPY)
65   Вызывает OutFrame.PendingChannelsData.Add(PositionZName, PendingPZ)
```

<a id="sym-111861"></a>

## Chaos::FClothingCacheSchema::PlaybackPreSolve

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingCacheSchema.cpp, строка 69 · function

```
void Chaos::FClothingCacheSchema::PlaybackPreSolve(UChaosCache & InCache,FReal InTime,FPlaybackTickRecord & TickRecord,FClothingSimulationSolver & ClothSolver)
```

AST · строки 69–153

```
71 Объявляет — FCacheEvaluationContext Context(TickRecord);
72 Записывает в Context.bEvaluateTransform значение false
73 Записывает в Context.bEvaluateCurves значение false
74 Записывает в Context.bEvaluateEvents значение false
75 Записывает в Context.bEvaluateChannels значение true
76 Записывает в Context.bEvaluateNamedTransforms значение true
79 Объявляет — FCacheEvaluationResult EvaluatedResult = InCache.Evaluate(Context, nullptr);
81 Объявляет — const TArray<float>* PendingVX = EvaluatedResult.Channels.Find(VelocityXName);
82 Объявляет — const TArray<float>* PendingVY = EvaluatedResult.Channels.Find(VelocityYName);
83 Объявляет — const TArray<float>* PendingVZ = EvaluatedResult.Channels.Find(VelocityZName);
84 Объявляет — const TArray<float>* PendingPX = EvaluatedResult.Channels.Find(PositionXName);
85 Объявляет — const TArray<float>* PendingPY = EvaluatedResult.Channels.Find(PositionYName);
86 Объявляет — const TArray<float>* PendingPZ = EvaluatedResult.Channels.Find(PositionZName);
87 Объявляет — const int32 NumCachedParticles = EvaluatedResult.ParticleIndices.Num();
89 Если (PendingVX && PendingVY && PendingVZ && PendingPX && PendingPY && PendingPZ && NumCachedParticles)
92   Объявляет — Softs::FSolverVec3* const ParticleXs = ClothSolver.GetParticleXs(0);
93   Объявляет — Softs::FSolverVec3* const ParticleVs = ClothSolver.GetParticleVs(0);
94   Объявляет — const int32 NumParticles = ClothSolver.GetNumParticles();
95   Цикл — for (int32 CachedIndex = 0; CachedIndex < NumCachedParticles; ++CachedIndex)
97     Объявляет — const int32 ParticleIndex = EvaluatedResult.ParticleIndices[CachedIndex];
98     Вызывает check(ParticleIndex < NumParticles)
99     Объявляет — Softs::FSolverVec3& ParticleV = ParticleVs[ParticleIndex];
100     Объявляет — Softs::FSolverVec3& ParticleX = ParticleXs[ParticleIndex];
101     Записывает в ParticleV.X значение (*PendingVX)[CachedIndex]
102     Записывает в ParticleV.Y значение (*PendingVY)[CachedIndex]
103     Записывает в ParticleV.Z значение (*PendingVZ)[CachedIndex]
104     Записывает в ParticleX.X значение (*PendingPX)[CachedIndex]
105     Записывает в ParticleX.Y значение (*PendingPY)[CachedIndex]
106     Записывает в ParticleX.Z значение (*PendingPZ)[CachedIndex]
110   Объявляет — TConstArrayView<const FClothingSimulationCloth*> Cloths = ClothSolver.GetCloths();
111   Объявляет — auto GetCloth = [&Cloths](const int32 GroupId) { const FClothingSimulationCloth* const* Found = Cloths.FindByPredicate( [GroupId](const FClothingSimulationCloth* InCloth) { return InCloth->GetGroupId() == GroupId; }); return Found ? *Found : nullptr; };
121   Объявляет — const FVec3& LocalSpaceLocation = ClothSolver.GetLocalSpaceLocation();
122   Объявляет — constexpr bool bNoCompareNumber = false;
123   Перебор — for (const TPair<FName, FTransform>& NamedTransform : EvaluatedResult.NamedTransforms)
125     Если (NamedTransform.Key.IsEqual(ReferenceTransformsName, ENameCase::CaseSensitive, bNoCompareNumber))
127       Объявляет — const int32 ClothGroupId = NamedTransform.Key.GetNumber();
128       Объявляет — const FClothingSimulationCloth* Cloth = GetCloth(ClothGroupId);
129       Если (Cloth)
131         Объявляет — const FRigidTransform3& CurrentTransform = Cloth->GetReferenceSpaceTransform();
132         Объявляет — const FTransform& CachedTransform = NamedTransform.Value;
133         Если (!CurrentTransform.Equals(CachedTransform))
135           Объявляет — const int32 ParticleRangeId = Cloth->GetParticleRangeId(&ClothSolver);
136           Объявляет — const int32 GlobalOffset = ClothSolver.GetGlobalParticleOffset(ParticleRangeId);
138           Объявляет — const FTransform RelativeTransform = CurrentTransform.GetRelativeTransform(CachedTransform);
139           Объявляет — const int32 NumClothParticles = Cloth->GetNumParticles(&ClothSolver);
140           Вызывает check(GlobalOffset + NumClothParticles <= NumParticles)
141           Цикл — for (int32 ParticleIndex = GlobalOffset; ParticleIndex < GlobalOffset + NumClothParticles; ++ParticleIndex)
143             Объявляет — Softs::FSolverVec3& ParticleX = ParticleXs[ParticleIndex];
144             Записывает в ParticleX значение Softs::FSolverVec3(RelativeTransform.TransformPosition(FVec3(ParticleX + LocalSpaceLocation)) - LocalSpaceLocation)
145             Объявляет — Softs::FSolverVec3& ParticleV = ParticleVs[ParticleIndex];
146             Записывает в ParticleV значение Softs::FSolverVec3(RelativeTransform.TransformVector(FVec3(ParticleV)))
```

<a id="sym-111862"></a>

## Chaos::FClothingCacheSchema::PlaybackPreSolve::__anon449d1b610102

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingCacheSchema.cpp, строка 112 · function

```
Chaos::FClothingCacheSchema::PlaybackPreSolve::__anon449d1b610102(const int32 GroupId)
```

Лямбда AST · строки 112–119

```
111 Захват лямбды — [&Cloths]
113 Объявляет — const FClothingSimulationCloth* const* Found = Cloths.FindByPredicate( [GroupId](const FClothingSimulationCloth* InCloth) { return InCloth->GetGroupId() == GroupId; });
118 Возвращает Found ? *Found : nullptr
```

<a id="sym-111863"></a>

## Chaos::FClothingCacheSchema::PlaybackPreSolve::__anon449d1b610102::__anon449d1b610202

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingCacheSchema.cpp, строка 115 · function

```
Chaos::FClothingCacheSchema::PlaybackPreSolve::__anon449d1b610102::__anon449d1b610202(const FClothingSimulationCloth* InCloth)
```

Лямбда AST · строки 115–117

```
114 Захват лямбды — [GroupId]
116 Возвращает InCloth->GetGroupId() == GroupId
```

<a id="sym-111864"></a>

## Chaos::FClothingCacheSchema::LoadCacheData

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingCacheSchema.cpp, строка 155 · function

```
void Chaos::FClothingCacheSchema::LoadCacheData(UChaosCache * InCache,Chaos::FReal InTime,FClothingSimulationCacheData & CacheData)
```

AST · строки 155–210

```
157 Объявляет — FPlaybackTickRecord TickRecord;
158 Вызывает TickRecord.SetLastTime(InTime)
160 Объявляет — FCacheEvaluationContext Context(TickRecord);
161 Записывает в Context.bEvaluateTransform значение false
162 Записывает в Context.bEvaluateCurves значение false
163 Записывает в Context.bEvaluateEvents значение false
164 Записывает в Context.bEvaluateChannels значение true
165 Записывает в Context.bEvaluateNamedTransforms значение true
167 Объявляет — const FCacheEvaluationResult EvaluatedResult = InCache->Evaluate(Context, nullptr);
169 Объявляет — const TArray<float>* PendingVX = EvaluatedResult.Channels.Find(VelocityXName);
170 Объявляет — const TArray<float>* PendingVY = EvaluatedResult.Channels.Find(VelocityYName);
171 Объявляет — const TArray<float>* PendingVZ = EvaluatedResult.Channels.Find(VelocityZName);
172 Объявляет — const TArray<float>* PendingPX = EvaluatedResult.Channels.Find(PositionXName);
173 Объявляет — const TArray<float>* PendingPY = EvaluatedResult.Channels.Find(PositionYName);
174 Объявляет — const TArray<float>* PendingPZ = EvaluatedResult.Channels.Find(PositionZName);
176 Объявляет — const bool bHasPositions = PendingPX && PendingPY && PendingPZ;
177 Объявляет — const bool bHasVelocities = PendingVX && PendingVY && PendingVZ;
179 Если ( bHasPositions )
181   Записывает в CacheData.CacheIndices значение EvaluatedResult.ParticleIndices
182   Объявляет — const int32 NumParticles = EvaluatedResult.ParticleIndices.Num();
184   Вызывает CacheData.CachedPositions.SetNum(NumParticles)
185   Вызывает CacheData.CachedVelocities.SetNum(bHasVelocities ? NumParticles : 0)
187   Цикл — for (int32 ParticleIndex = 0; ParticleIndex < NumParticles; ++ParticleIndex)
189     Записывает в CacheData.CachedPositions[ParticleIndex].X значение (*PendingPX)[ParticleIndex]
190     Записывает в CacheData.CachedPositions[ParticleIndex].Y значение (*PendingPY)[ParticleIndex]
191     Записывает в CacheData.CachedPositions[ParticleIndex].Z значение (*PendingPZ)[ParticleIndex]
192     Если (bHasVelocities)
194       Записывает в CacheData.CachedVelocities[ParticleIndex].X значение (*PendingVX)[ParticleIndex]
195       Записывает в CacheData.CachedVelocities[ParticleIndex].Y значение (*PendingVY)[ParticleIndex]
196       Записывает в CacheData.CachedVelocities[ParticleIndex].Z значение (*PendingVZ)[ParticleIndex]
201 Вызывает CacheData.CachedReferenceSpaceTransforms.Reset()
202 Перебор — for (const TPair<FName, FTransform>& NamedTransform : EvaluatedResult.NamedTransforms)
204   Объявляет — constexpr bool bNoCompareNumber = false;
205   Если (NamedTransform.Key.IsEqual(ReferenceTransformsName, ENameCase::CaseSensitive, bNoCompareNumber))
207     Вызывает CacheData.CachedReferenceSpaceTransforms.Add(NamedTransform.Key.GetNumber(), NamedTransform.Value)
```

<a id="sym-111865"></a>

## Chaos::FClothingCacheSchema::CacheIsValidForPlayback

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingCacheSchema.cpp, строка 212 · function

```
bool Chaos::FClothingCacheSchema::CacheIsValidForPlayback(UChaosCache * InCache)
```

AST · строки 212–216

```
215 Возвращает InCache->TrackToParticle.Num() > 0 || InCache->ChannelCurveToParticle.Num() > 0
```

<a id="sym-111866"></a>

## Chaos::FClothingPatternData::FClothingPatternData

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingPatternData.cpp, строка 9 · function

```
Chaos::FClothingPatternData::FClothingPatternData(int32 InNumParticles,const TConstArrayView<uint32> & InIndices,const TConstArrayView<FVector2f> & InPatternPositions,const TConstArrayView<uint32> & InPatternIndices,const TConstArrayView<uint32> & InPatternToWeldedIndices)
```

AST · строки 9–19

```
15 Инициализирует — : PatternPositions(InPatternPositions) , PatternToWeldedIndices(InPatternToWeldedIndices)
18 Вызывает GenerateDerivedPatternData(InNumParticles, InIndices, InPatternIndices)
```

<a id="sym-111867"></a>

## Chaos::InitializeTriangleMesh

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingPatternData.cpp, строка 21 · function

```
void Chaos::InitializeTriangleMesh(FTriangleMesh & TriangleMesh,const TConstArrayView<uint32> & Indices,const int32 NumParticles)
```

AST · строки 21–39

```
23 Вызывает checkSlow(Indices.Num() % 3 == 0)
24 Объявляет — const int32 NumElements = Indices.Num() / 3;
25 Объявляет — TArray<TVec3<int32>> Elements;
26 Вызывает Elements.Reserve(NumElements)
28 Цикл — for (int32 i = 0; i < NumElements; ++i)
30   Объявляет — const int32 Index = 3 * i;
31   Вызывает Elements.Add( { static_cast<int32>(Indices[Index]), static_cast<int32>(Indices[Index + 1]), static_cast<int32>(Indices[Index + 2]) })
37 Объявляет — constexpr bool bCullDegenerateElementsFalse = false;
38 Вызывает TriangleMesh.Init(MoveTemp(Elements), 0, NumParticles - 1, bCullDegenerateElementsFalse)
```

<a id="sym-111868"></a>

## Chaos::FClothingPatternData::Reset

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingPatternData.cpp, строка 41 · function

```
void Chaos::FClothingPatternData::Reset()
```

AST · строки 41–48

```
44 Записывает в PatternPositions значение TConstArrayView<FVector2f>()
45 Записывает в PatternToWeldedIndices значение TConstArrayView<uint32>()
46 Вызывает InitializeTriangleMesh(PatternTriangleMesh, TConstArrayView<uint32>(), 0)
47 Вызывает WeldedFaceVertexPatternPositions.Reset()
```

<a id="sym-111869"></a>

## Chaos::FClothingPatternData::GenerateDerivedPatternData

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingPatternData.cpp, строка 50 · function

```
void Chaos::FClothingPatternData::GenerateDerivedPatternData(int32 NumParticles,const TConstArrayView<uint32> & Indices,const TConstArrayView<uint32> & PatternIndices)
```

AST · строки 50–165

```
55 Если (Indices.Num() != PatternIndices.Num())
58   Вызывает Reset()
59   Завершает вызов без значения
62 Объявляет — const int32 NumPatternParticles = PatternPositions.Num();
63 Вызывает InitializeTriangleMesh(PatternTriangleMesh, PatternIndices, NumPatternParticles)
65 Если (NumPatternParticles)
67   Объявляет — FTriangleMesh NoOffsetWeldedMesh;
68   Вызывает InitializeTriangleMesh(NoOffsetWeldedMesh, Indices, NumParticles)
69   Объявляет — const TArray<TVec3<int32>>& WeldedElements = NoOffsetWeldedMesh.GetElements();
71   Объявляет — auto SortedElement = [](const TVec3<int32>& Element) { return TVec3<int32>(Element.Min(), Element.Mid(), Element.Max()); };
76   Объявляет — TArray<TVec3<int32>> SortedWeldedElements;
77   Вызывает SortedWeldedElements.SetNumUninitialized(WeldedElements.Num())
78   Цикл — for (int32 ElemIdx = 0; ElemIdx < WeldedElements.Num(); ++ElemIdx)
80     Записывает в SortedWeldedElements[ElemIdx] значение SortedElement(WeldedElements[ElemIdx])
83   Объявляет — TConstArrayView<TArray<int32>> WeldedPointToTriangleMap = NoOffsetWeldedMesh.GetPointToTriangleMap();
84   Объявляет — const TArray<TVec3<int32>>& PatternElements = PatternTriangleMesh.GetElements();
86   Объявляет — TArray<TVec3<int32>> WeldedToPatternFaceVertexIndices;
87   Вызывает WeldedToPatternFaceVertexIndices.Init(TVec3<int32>(INDEX_NONE), NoOffsetWeldedMesh.GetNumElements())
88   Цикл — for(int32 PatternElemIdx = 0; PatternElemIdx < PatternElements.Num(); ++PatternElemIdx)
90     Объявляет — const TVec3<int32>& PatternElement = PatternElements[PatternElemIdx];
93     Объявляет — const TVec3<int32> WeldedPatternElement = TVec3<int32>(PatternToWeldedIndices[PatternElement[0]], PatternToWeldedIndices[PatternElement[1]], PatternToWeldedIndices[PatternElement[2]]);
94     Объявляет — const TVec3<int32> SortedWeldedPatternElement = SortedElement(WeldedPatternElement);
97     Объявляет — int32 TriangleIndex = INDEX_NONE;
98     Если (SortedWeldedPatternElement == SortedWeldedElements[PatternElemIdx] && WeldedToPatternFaceVertexIndices[PatternElemIdx] == TVec3<int32>(INDEX_NONE))
101       Записывает в TriangleIndex значение PatternElemIdx
103     Иначе
107       Объявляет — const TArray<int32>& PossibleTriangles = WeldedPointToTriangleMap[WeldedPatternElement[0]];
109       Перебор — for (int32 Triangle : PossibleTriangles)
111         Объявляет — const TVec3<int32>& TriangleElements = SortedWeldedElements[Triangle];
112         Если (TriangleElements == SortedWeldedPatternElement && WeldedToPatternFaceVertexIndices[Triangle] == TVec3<int32>(INDEX_NONE))
115           Записывает в TriangleIndex значение Triangle
116           Выходит из ближайшего цикла или switch — break;
120     Если (TriangleIndex == INDEX_NONE)
123       Вызывает UE_LOGF(LogChaosCloth, Warning, "Invalid pattern data. Failed to find a matching welded triangle. Panel-based cloth is disabled for this LOD.")
126       Вызывает Reset()
127       Завершает вызов без значения
130     Объявляет — const TVec3<int32>& WeldedElement = WeldedElements[TriangleIndex];
131     Объявляет — auto MatchIndex = [&WeldedPatternElement, &WeldedElement](int32 WeldedIndex) { check(WeldedPatternElement[0] == WeldedElement[WeldedIndex] || WeldedPatternElement[1] == WeldedElement[WeldedIndex] || WeldedPatternElement[2] == WeldedElement[WeldedIndex]); // TODO: checkSlow return WeldedPatternElement[0] == WeldedElement[WeldedIndex] ? 0 : WeldedPatternElement[1] == WeldedElement[WeldedIndex] ? 1 : 2; };
137     Объявляет — TVec3<int32>& FaceVertex = WeldedToPatternFaceVertexIndices[TriangleIndex];
138     Вызывает check(FaceVertex == TVec3<int32>(INDEX_NONE))
139     Записывает в FaceVertex[0] значение PatternElement[MatchIndex(0)]
140     Записывает в FaceVertex[1] значение PatternElement[MatchIndex(1)]
141     Записывает в FaceVertex[2] значение PatternElement[MatchIndex(2)]
143   Вызывает WeldedFaceVertexPatternPositions.SetNumUninitialized(WeldedElements.Num())
144   Цикл — for (int32 ElemIdx = 0; ElemIdx < WeldedElements.Num(); ++ElemIdx)
146     Объявляет — const TVec3<int32>& FaceVertex = WeldedToPatternFaceVertexIndices[ElemIdx];
149     Объявляет — const TVec3<int32>& WeldedElement = WeldedElements[ElemIdx];
150     Вызывает check(!(FaceVertex == TVec3<int32>(INDEX_NONE)))
151     Вызывает check(PatternToWeldedIndices[FaceVertex[0]] == WeldedElement[0])
152     Вызывает check(PatternToWeldedIndices[FaceVertex[1]] == WeldedElement[1])
153     Вызывает check(PatternToWeldedIndices[FaceVertex[2]] == WeldedElement[2])
155     Объявляет — TVec3<FVec2f>& FaceVertexPositions = WeldedFaceVertexPatternPositions[ElemIdx];
156     Записывает в FaceVertexPositions[0] значение PatternPositions[FaceVertex[0]]
157     Записывает в FaceVertexPositions[1] значение PatternPositions[FaceVertex[1]]
158     Записывает в FaceVertexPositions[2] значение PatternPositions[FaceVertex[2]]
161 Иначе
163   Вызывает WeldedFaceVertexPatternPositions.Reset()
```

<a id="sym-111870"></a>

## Chaos::FClothingPatternData::GenerateDerivedPatternData::__anon41bf58140102

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingPatternData.cpp, строка 72 · function

```
Chaos::FClothingPatternData::GenerateDerivedPatternData::__anon41bf58140102(const TVec3<int32>& Element)
```

Лямбда AST · строки 72–74

```
71 Захват лямбды — []
73 Возвращает TVec3<int32>(Element.Min(), Element.Mid(), Element.Max())
```

<a id="sym-111871"></a>

## Chaos::FClothingPatternData::GenerateDerivedPatternData::__anon41bf58140202

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingPatternData.cpp, строка 132 · function

```
Chaos::FClothingPatternData::GenerateDerivedPatternData::__anon41bf58140202(int32 WeldedIndex)
```

Лямбда AST · строки 132–135

```
131 Захват лямбды — [&WeldedPatternElement, &WeldedElement]
133 Вызывает check(WeldedPatternElement[0] == WeldedElement[WeldedIndex] || WeldedPatternElement[1] == WeldedElement[WeldedIndex] || WeldedPatternElement[2] == WeldedElement[WeldedIndex])
134 Возвращает WeldedPatternElement[0] == WeldedElement[WeldedIndex] ? 0 : WeldedPatternElement[1] == WeldedElement[WeldedIndex] ? 1 : 2
```

<a id="sym-111872"></a>

## Chaos::ClothingSimulationConsole::__anon12ebe1410102

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulation.cpp, строка 121 · function

```
Chaos::ClothingSimulationConsole::__anon12ebe1410102(const TArray<FString>& Args)
```

Лямбда AST · строки 121–165

```
120 Захват лямбды — []
122 Объявляет — bool bEnableISPC;
123 Выбор ветви — switch (Args.Num())
125   Ветка default
126     Выходит из ближайшего цикла или switch — break;
127   Ветка 1
128     Если (Args[0] == TEXT("1") || Args[0] == TEXT("true") || Args[0] == TEXT("on"))
130       Записывает в bEnableISPC значение true
132     Иначе
132       Если (Args[0] == TEXT("0") || Args[0] == TEXT("false") || Args[0] == TEXT("off"))
134         Записывает в bEnableISPC значение false
136       Иначе
138         Выходит из ближайшего цикла или switch — break;
140     Записывает в bChaos_AxialSpring_ISPC_Enabled значение bChaos_LongRange_ISPC_Enabled = bChaos_Spherical_ISPC_Enabled = bChaos_Spring_ISPC_Enabled = bChaos_DampVelocity_ISPC_Enabled = bChaos_PerParticleCollision_ISPC_Enabled = bChaos_VelocityField_ISPC_Enabled = bChaos_GetSimData_ISPC_Enabled = bChaos_SkinPhysicsMesh_ISPC_Enabled = bChaos_PreSimulationTransforms_ISPC_Enabled = bChaos_CalculateBounds_ISPC_Enabled = bChaos_PostIterationUpdates_ISPC_Enabled = bChaos_Bending_ISPC_Enabled = bChaos_XPBDSpring_ISPC_Enabled = bChaos_XPBDBending_ISPC_Enabled = bChaos_MultiRes_ISPC_Enabled = bChaos_KinematicTriangleMesh_ISPC_Enabled = bEnableISPC
158     Завершает вызов без значения
161 Вызывает UE_LOGF(LogChaosCloth, Display, "Invalid arguments.")
162 Вызывает UE_LOGF(LogChaosCloth, Display, "Usage:")
163 Вызывает UE_LOGF(LogChaosCloth, Display, "  p.ChaosCloth.Ispc [0|1]|[true|false]|[on|off]")
164 Вызывает UE_LOGF(LogChaosCloth, Display, "Example: p.Chaos.Ispc on")
```

<a id="sym-111873"></a>

## Chaos::ClothingSimulationConsole::FCommand::FCommand

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulation.cpp, строка 173 · function

```
Chaos::ClothingSimulationConsole::FCommand::FCommand()
```

AST · строки 173–191

```
174 Инициализирует — : StepCount(0) , bIsPaused(false) , ResetCount(0)
179 Вызывает ConsoleObjects.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("p.ChaosCloth.DebugStep"), TEXT("Pause/step/resume cloth simulations."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FCommand::DebugStep), ECVF_Cheat))
186 Вызывает ConsoleObjects.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("p.ChaosCloth.Reset"), TEXT("Reset all cloth simulations."), FConsoleCommandDelegate::CreateRaw(this, &FCommand::Reset), ECVF_Cheat))
```

<a id="sym-111874"></a>

## Chaos::ClothingSimulationConsole::FCommand::~FCommand

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulation.cpp, строка 193 · function

```
Chaos::ClothingSimulationConsole::FCommand::~FCommand()
```

AST · строки 193–199

```
195 Перебор — for (IConsoleObject* ConsoleObject : ConsoleObjects)
197   Вызывает IConsoleManager::Get().UnregisterConsoleObject(ConsoleObject)
```

<a id="sym-111875"></a>

## Chaos::ClothingSimulationConsole::FCommand::MustStep

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulation.cpp, строка 201 · function

```
bool Chaos::ClothingSimulationConsole::FCommand::MustStep(int32 & InOutStepCount) const
```

AST · строки 201–206

```
203 Объявляет — const bool bMustStep = !bIsPaused || (InOutStepCount != StepCount);
204 Записывает в InOutStepCount значение StepCount
205 Возвращает bMustStep
```

<a id="sym-111876"></a>

## Chaos::ClothingSimulationConsole::FCommand::MustReset

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulation.cpp, строка 208 · function

```
bool Chaos::ClothingSimulationConsole::FCommand::MustReset(int32 & InOutResetCount) const
```

AST · строки 208–213

```
210 Объявляет — const bool bMustReset = (InOutResetCount != ResetCount);
211 Записывает в InOutResetCount значение ResetCount
212 Возвращает bMustReset
```

<a id="sym-111877"></a>

## Chaos::ClothingSimulationConsole::FCommand::DebugStep

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulation.cpp, строка 216 · function

```
void Chaos::ClothingSimulationConsole::FCommand::DebugStep(const TArray<FString> & Args)
```

AST · строки 216–258

```
218 Выбор ветви — switch (Args.Num())
220   Ветка default
221     Выходит из ближайшего цикла или switch — break;
222   Ветка 1
223     Если (Args[0].Compare(TEXT("Pause"), ESearchCase::IgnoreCase) == 0)
225       Вызывает UE_CLOGF(bIsPaused, LogChaosCloth, Warning, "Cloth simulations are already paused!")
226       Вызывает UE_CLOGF(!bIsPaused, LogChaosCloth, Display, "Cloth simulations are now pausing...")
227       Записывает в bIsPaused значение true
229     Иначе
229       Если (Args[0].Compare(TEXT("Step"), ESearchCase::IgnoreCase) == 0)
231         Если (bIsPaused)
233           Вызывает UE_LOGF(LogChaosCloth, Display, "Cloth simulations are now stepping...")
234           Операция — ++StepCount
236         Иначе
238           Вызывает UE_LOGF(LogChaosCloth, Warning, "The Cloth simulations aren't paused yet!")
239           Вызывает UE_LOGF(LogChaosCloth, Display, "Cloth simulations are now pausing...")
240           Записывает в bIsPaused значение true
243       Иначе
243         Если (Args[0].Compare(TEXT("Resume"), ESearchCase::IgnoreCase) == 0)
245           Вызывает UE_CLOGF(!bIsPaused, LogChaosCloth, Warning, "Cloth simulations haven't been paused yet!")
246           Вызывает UE_CLOGF(bIsPaused, LogChaosCloth, Display, "Cloth simulations are now resuming...")
247           Записывает в bIsPaused значение false
249         Иначе
251           Выходит из ближайшего цикла или switch — break;
253     Завершает вызов без значения
255 Вызывает UE_LOGF(LogChaosCloth, Display, "Invalid arguments.")
256 Вызывает UE_LOGF(LogChaosCloth, Display, "Usage:")
257 Вызывает UE_LOGF(LogChaosCloth, Display, "  p.ChaosCloth.DebugStep [Pause|Step|Resume]")
```

<a id="sym-111878"></a>

## Chaos::ClothingSimulationConsole::FCommand::Reset

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulation.cpp, строка 260 · function

```
void Chaos::ClothingSimulationConsole::FCommand::Reset()
```

AST · строки 260–264

```
262 Вызывает UE_LOGF(LogChaosCloth, Display, "All cloth simulations have now been asked to reset.")
263 Операция — ++ResetCount
```

<a id="sym-111879"></a>

## Chaos::FClothingSimulation::FClothingSimulation

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulation.cpp, строка 285 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS Chaos::FClothingSimulation::FClothingSimulation()
```

Границы Ctags · строки 285–303

```
297 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
298   Если (!ClothingSimulationConsole::Command)
300     Записывает в ClothingSimulationConsole::Command значение MakeUnique<ClothingSimulationConsole::FCommand>()
```

<a id="sym-111880"></a>

## Chaos::FClothingSimulation::~FClothingSimulation

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulation.cpp, строка 305 · function

```
Chaos::FClothingSimulation::~FClothingSimulation()
```

AST · строки 305–306

```
306 Пустое тело функции.
```

<a id="sym-111881"></a>

## Chaos::FClothingSimulation::Initialize

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulation.cpp, строка 309 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void Chaos::FClothingSimulation::Initialize()
```

AST · строки 309–319

```
312 Объявляет — constexpr FClothingSimulationConfig* InConfig = nullptr;
313 Записывает в Solver значение MakeUnique<FClothingSimulationSolver>(InConfig, bClothUseLegacyEvolution)
316 Вызывает Visualization.SetSolver(Solver.Get())
318 Вызывает ResetStats()
```

<a id="sym-111882"></a>

## Chaos::FClothingSimulation::Shutdown

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulation.cpp, строка 321 · function

```
void Chaos::FClothingSimulation::Shutdown()
```

AST · строки 321–330

```
323 Вызывает Visualization.SetSolver(nullptr)
324 Вызывает Solver.Reset()
325 Вызывает Meshes.Reset()
326 Вызывает Cloths.Reset()
327 Вызывает Colliders.Reset()
328 Вызывает Configs.Reset()
329 Записывает в ClothSharedSimConfig значение nullptr
```

<a id="sym-111883"></a>

## Chaos::FClothingSimulation::DestroyActors

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulation.cpp, строка 332 · function

```
void Chaos::FClothingSimulation::DestroyActors()
```

AST · строки 332–336

```
334 Вызывает Shutdown()
335 Вызывает Initialize()
```

<a id="sym-111884"></a>

## Chaos::FClothingSimulation::CreateContext

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulation.cpp, строка 340 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS IClothingSimulationContext * Chaos::FClothingSimulation::CreateContext()
```

AST · строки 340–343

```
342 Возвращает new FClothingSimulationContext()
```

<a id="sym-111885"></a>

## Chaos::FClothingSimulation::CreateActor

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulation.cpp, строка 346 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void Chaos::FClothingSimulation::CreateActor(USkeletalMeshComponent * InOwnerComponent,const UClothingAssetBase * InAsset,int32 InSimDataIndex)
```

AST · строки 346–423

```
348 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FClothingSimulation_CreateActor)
349 Вызывает SCOPE_CYCLE_COUNTER(STAT_ChaosClothCreateActor)
351 Вызывает check(InOwnerComponent)
352 Вызывает check(Solver)
354 Если (!InAsset)
356   Завершает вызов без значения
360 Объявляет — const UClothingAssetCommon* const Asset = Cast<UClothingAssetCommon>(InAsset);
361 Если (!ClothSharedSimConfig)
363   Записывает в ClothSharedSimConfig значение Asset->GetClothConfig<UChaosClothSharedSimConfig>()
365   Вызывает UpdateSimulationFromSharedSimConfig()
368   Объявляет — const FClothingSimulationContext* const Context = GetClothingSimulationContext(InOwnerComponent);
369   Вызывает check(Context)
370   Объявляет — static const bool bReset = true;
371   Объявляет — const FReal WorldToSolverScale = bUseLocalSpaceSimulation ? Context->SolverGeometryScale : 1.;
372   Объявляет — const FReal LocalSpaceScale = 1. / FMath::Max(WorldToSolverScale, UE_SMALL_NUMBER);
373   Вызывает Solver->SetLocalSpaceScale(LocalSpaceScale, bReset)
374   Вызывает Solver->SetLocalSpaceLocation(bUseLocalSpaceSimulation ? (FVec3)Context->ComponentToWorld.GetLocation() : FVec3(0.), bReset)
375   Вызывает Solver->SetLocalSpaceRotation(bUseLocalSpaceSimulation ? (FQuat)Context->ComponentToWorld.GetRotation() : FQuat::Identity)
377 Иначе
379   Вызывает check(ClothSharedSimConfig == Asset->GetClothConfig<UChaosClothSharedSimConfig>())
383 Объявляет — const UChaosClothConfig* const ClothConfig = Asset->GetClothConfig<UChaosClothConfig>();
384 Если (!ClothConfig)
386   Вызывает UE_LOGF(LogChaosCloth, Warning, "Missing Chaos config Cloth LOD asset to %ls in sim slot %d", InOwnerComponent->GetOwner() ? *InOwnerComponent->GetOwner()->GetName() : TEXT("None"), InSimDataIndex)
387   Завершает вызов без значения
391 Объявляет — const int32 MeshIndex = Meshes.Emplace(MakeUnique<FClothingSimulationSkeletalMesh>( Asset, InOwnerComponent));
396 Объявляет — const FReferenceSkeleton* const ReferenceSkeleton = &CastChecked<USkeletalMesh>(Asset->GetOuter())->GetRefSkeleton();
397 Объявляет — const int32 ColliderIndex = Colliders.Emplace(MakeUnique<FClothingSimulationCollider>( Asset->PhysicsAsset, ReferenceSkeleton));
402 Вызывает Colliders[ColliderIndex]->SetCollisionData(&ExternalCollisionData)
405 Объявляет — const int32 ClothConfigIndex = Configs.Emplace(MakeUnique<FClothingSimulationConfig>());
406 Объявляет — constexpr bool bUseLegacyConfig = true;
407 Вызывает Configs[ClothConfigIndex]->Initialize(ClothConfig, nullptr, bUseLegacyConfig)
410 Объявляет — const int32 ClothIndex = Cloths.Emplace(MakeUnique<FClothingSimulationCloth>( Configs[ClothConfigIndex].Get(), Meshes[MeshIndex].Get(), TArray<FClothingSimulationCollider*>({ Colliders[ColliderIndex].Get() }), InSimDataIndex));
417 Вызывает Solver->AddCloth(Cloths[ClothIndex].Get())
420 Вызывает UpdateStats(Cloths[ClothIndex].Get())
422 Вызывает UE_LOGF(LogChaosCloth, Verbose, "Added Cloth asset to %ls in sim slot %d", InOwnerComponent->GetOwner() ? *InOwnerComponent->GetOwner()->GetName() : TEXT("None"), InSimDataIndex)
```

<a id="sym-111886"></a>

## Chaos::FClothingSimulation::EndCreateActor

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulation.cpp, строка 425 · function

```
void Chaos::FClothingSimulation::EndCreateActor()
```

AST · строки 425–464

```
427 Вызывает LODHasAnyRenderClothMappingData.Reset()
428 Перебор — for (const TUniquePtr<FClothingSimulationCloth>& Cloth : Cloths)
430   Объявляет — const int32 AssetIndex = Cloth->GetGroupId();
431   Если (const FClothingSimulationSkeletalMesh* const SimulationMesh = static_cast<const FClothingSimulationSkeletalMesh*>(Cloth->GetMesh()))
433     Если (const USkeletalMeshComponent* const OwnerComponent = SimulationMesh->GetSkeletalMeshComponent())
435       Если (const USkeletalMesh* const SkeletalMesh = OwnerComponent->GetSkeletalMeshAsset())
437         Если (const FSkeletalMeshRenderData* const SkeletalMeshRenderData = SkeletalMesh->GetResourceForRendering())
439           Если (LODHasAnyRenderClothMappingData.Num() < SkeletalMeshRenderData->LODRenderData.Num())
441             Вызывает LODHasAnyRenderClothMappingData.SetNum(SkeletalMeshRenderData->LODRenderData.Num(), false)
443           Цикл — for (int32 LodIndex = 0; LodIndex < SkeletalMeshRenderData->LODRenderData.Num(); ++LodIndex)
445             Если (LODHasAnyRenderClothMappingData[LodIndex])
447               Переходит к следующей итерации — continue;
449             Перебор — for (const FSkelMeshRenderSection& SkelMeshRenderSection : SkeletalMeshRenderData->LODRenderData[LodIndex].RenderSections)
451               Если (SkelMeshRenderSection.HasClothingData() && SkelMeshRenderSection.CorrespondClothAssetIndex == AssetIndex)
454                 Записывает в LODHasAnyRenderClothMappingData[LodIndex] значение true
455                 Переходит к следующей итерации — continue;
```

<a id="sym-111887"></a>

## Chaos::FClothingSimulation::ResetStats

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulation.cpp, строка 466 · function

```
void Chaos::FClothingSimulation::ResetStats()
```

AST · строки 466–476

```
468 Вызывает check(Solver)
469 Записывает в NumCloths значение 0
470 Записывает в NumKinematicParticles значение 0
471 Записывает в NumDynamicParticles значение 0
472 Записывает в SimulationTime значение 0.f
473 Записывает в NumSubsteps значение Solver->GetNumSubsteps()
474 Записывает в NumIterations значение Solver->GetNumIterations()
475 Записывает в bHasInvalidReferenceBoneTransforms значение false
```

<a id="sym-111888"></a>

## Chaos::FClothingSimulation::UpdateStats

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulation.cpp, строка 478 · function

```
void Chaos::FClothingSimulation::UpdateStats(const FClothingSimulationCloth * Cloth)
```

AST · строки 478–483

```
480 Записывает в NumCloths значение Cloths.Num()
481 Обновляет NumKinematicParticles операцией += с Cloth->GetNumActiveKinematicParticles()
482 Обновляет NumDynamicParticles операцией += с Cloth->GetNumActiveDynamicParticles()
```

<a id="sym-111889"></a>

## Chaos::FClothingSimulation::UpdateSimulationFromSharedSimConfig

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulation.cpp, строка 485 · function

```
void Chaos::FClothingSimulation::UpdateSimulationFromSharedSimConfig()
```

AST · строки 485–506

```
487 Вызывает check(Solver)
488 Если (ClothSharedSimConfig)
490   Объявляет — FClothingSimulationConfig* SolverConfig = Solver->GetConfig();
491   Если (!SolverConfig)
494     Объявляет — const int32 SolverConfigIndex = Configs.Emplace(MakeUnique<FClothingSimulationConfig>());
495     Записывает в SolverConfig значение Configs[SolverConfigIndex].Get()
496     Вызывает Solver->SetConfig(SolverConfig)
498   Объявляет — constexpr bool bUseLegacyConfig = true;
499   Вызывает SolverConfig->Initialize(nullptr, ClothSharedSimConfig, bUseLegacyConfig)
501 Иначе
504   Вызывает Solver->SetConfig(nullptr)
```

<a id="sym-111890"></a>

## Chaos::FClothingSimulation::FillContextAndPrepareTick

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulation.cpp, строка 508 · function

```
void Chaos::FClothingSimulation::FillContextAndPrepareTick(const USkeletalMeshComponent * InComponent,float InDeltaTime,IClothingSimulationContext * InOutContext,bool bIsInitialization,bool bForceTeleportResetOnly)
```

AST с фрагментами · строки 508–533

```
510 Если (bForceTeleportResetOnly)
513   Завершает вызов без значения
517 Если (InComponent)
519   Объявляет — UWorld* OwnerWorld = InComponent->GetWorld();
520   Если (OwnerWorld && OwnerWorld->PhysicsField && Solver)
522     Объявляет — const FBox BoundingBox = InComponent->CalcBounds(InComponent->GetComponentTransform()).GetBox();
524     Вызывает OwnerWorld->PhysicsField->FillTransientCommands(false, BoundingBox, Solver->GetTime(), Solver->GetPerSolverField().GetTransientCommands())
525     Вызывает OwnerWorld->PhysicsField->FillPersistentCommands(false, BoundingBox, Solver->GetTime(), Solver->GetPerSolverField().GetPersistentCommands())
530 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // UE_DEPRECATED(5.7, "Use IClothingSimulationInterface instead.") FClothingSimulationCommon::FillContextAndPrepareTick(InComponent, InDeltaTime, InOutContext, bIsInitialization, bForceTeleportResetOnly);
532 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-111891"></a>

## Chaos::FClothingSimulation::ShouldSimulateLOD

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulation.cpp, строка 535 · function

```
bool Chaos::FClothingSimulation::ShouldSimulateLOD(int32 OwnerLODIndex) const
```

AST · строки 535–554

```
537 Если (!LODHasAnyRenderClothMappingData.IsValidIndex(OwnerLODIndex) || !LODHasAnyRenderClothMappingData[OwnerLODIndex])
539   Возвращает false
542 Перебор — for (const TUniquePtr<FClothingSimulationCloth>& Cloth : Cloths)
544   Если (const FClothingSimulationMesh* const SimulationMesh = Cloth->GetMesh())
546     Объявляет — const int32 ClothLODIndex = SimulationMesh->GetLODIndexFromOwnerLODIndex(OwnerLODIndex);
547     Если (SimulationMesh->IsValidLODIndex(ClothLODIndex) && SimulationMesh->GetNumPoints(ClothLODIndex) > 0)
549       Возвращает true
553 Возвращает false
```

<a id="sym-111892"></a>

## Chaos::FClothingSimulation::ForceClothNextUpdateTeleportAndReset_AnyThread

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulation.cpp, строка 556 · function

```
void Chaos::FClothingSimulation::ForceClothNextUpdateTeleportAndReset_AnyThread()
```

AST · строки 556–562

```
558 Перебор — for (const TUniquePtr<FClothingSimulationCloth>& Cloth : Cloths)
560   Вызывает Cloth->Reset()
```

<a id="sym-111893"></a>

## Chaos::FClothingSimulation::Simulate_AnyThread

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulation.cpp, строка 564 · function

```
void Chaos::FClothingSimulation::Simulate_AnyThread(const IClothingSimulationContext * InContext)
```

AST с фрагментами · строки 564–688

```
566 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FClothingSimulation_Simulate)
567 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
568   Если (ClothingSimulationConsole::Command && ClothingSimulationConsole::Command->MustStep(StepCount))
571     Вызывает SCOPE_CYCLE_COUNTER(STAT_ChaosClothSimulate)
572     Объявляет — const FClothingSimulationContext* const Context = static_cast<const FClothingSimulationContext*>(InContext);
573     Если (Context->DeltaSeconds == 0.f)
575       Завершает вызов без значения
579     Объявляет — constexpr Softs::FSolverReal DeltaTimeDecay = (Softs::FSolverReal)0.1;
580     Объявляет — const Softs::FSolverReal DeltaTime = (Softs::FSolverReal)Context->DeltaSeconds;
581     Объявляет — const Softs::FSolverReal PrevDeltaTime = Solver->GetDeltaTime();
582     Объявляет — const Softs::FSolverReal SmoothedDeltaTime = bClothUseTimeStepSmoothing ? PrevDeltaTime + (DeltaTime - PrevDeltaTime) * DeltaTimeDecay : DeltaTime;
586     Объявляет — const double StartTime = FPlatformTime::Seconds();
587     Объявляет — const float PrevSimulationTime = SimulationTime;
589     Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
590       Объявляет — const bool bNeedsReset = (ClothingSimulationConsole::Command && ClothingSimulationConsole::Command->MustReset(ResetCount)) || Context->TeleportMode >= EClothingTeleportMode::TeleportAndReset || PrevSimulationTime == 0.f;
592       Ветка препроцессора — #else
593         Объявляет — const bool bNeedsReset = Context->TeleportMode >= EClothingTeleportMode::TeleportAndReset || PrevSimulationTime == 0.f;
595     Объявляет — const bool bNeedsTeleport = (Context->TeleportMode > EClothingTeleportMode::None);
596     Записывает в bIsTeleported значение bNeedsTeleport
599     Вызывает Solver->SetLocalSpaceLocation(bUseLocalSpaceSimulation ? (FVec3)Context->ComponentToWorld.GetLocation() : FVec3(0), bNeedsReset)
600     Вызывает Solver->SetLocalSpaceRotation(bUseLocalSpaceSimulation ? (FQuat)Context->ComponentToWorld.GetRotation() : FQuat::Identity)
601     Вызывает Solver->SetWindVelocity(Context->WindVelocity, Context->WindAdaption)
602     Вызывает Solver->SetGravity(bUseGravityOverride ? GravityOverride : Context->WorldGravity)
603     Вызывает Solver->EnableClothGravityOverride(!bUseGravityOverride)
604     Вызывает Solver->SetVelocityScale(!bNeedsReset ? (FReal)Context->VelocityScale * (FReal)SmoothedDeltaTime / DeltaTime : 1.f)
607     Перебор — for (const TUniquePtr<FClothingSimulationCloth>& Cloth : Cloths)
610       Вызывает Cloth->SetMaxDistancesMultiplier(Context->MaxDistanceScale)
612       Если (bNeedsReset)
614         Вызывает Cloth->Reset()
616       Если (bNeedsTeleport)
618         Вызывает Cloth->Teleport()
623     Если (Solver->GetEnableSolver() || !Context->CacheData.HasData())
625       Вызывает Solver->Update(SmoothedDeltaTime)
627       Перебор — for (TUniquePtr<FClothingSimulationConfig>& Config : Configs)
629         Вызывает Config->GetProperties().ClearDirtyFlags()
632     Иначе
634       Вызывает Solver->UpdateFromCache(Context->CacheData)
638     Записывает в NumIterations значение Solver->GetNumUsedIterations()
641     Объявляет — const float CurrSimulationTime = (float)((FPlatformTime::Seconds() - StartTime) * 1000.);
642     Объявляет — static const float SimulationTimeDecay = 0.03f;
643     Записывает в SimulationTime значение PrevSimulationTime ? PrevSimulationTime + (CurrSimulationTime - PrevSimulationTime) * SimulationTimeDecay : CurrSimulationTime
645     Ветка препроцессора — #if FRAMEPRO_ENABLED
646       Вызывает FRAMEPRO_CUSTOM_STAT("ChaosClothSimulationTimeMs", SimulationTime, "ChaosCloth", "ms", FRAMEPRO_COLOUR(0,128,255))
647       Вызывает FRAMEPRO_CUSTOM_STAT("ChaosClothNumDynamicParticles", NumDynamicParticles, "ChaosCloth", "Particles", FRAMEPRO_COLOUR(0,128,128))
648       Вызывает FRAMEPRO_CUSTOM_STAT("ChaosClothNumKinematicParticles", NumKinematicParticles, "ChaosCloth", "Particles", FRAMEPRO_COLOUR(128, 0, 128))
653   Ветка препроцессора — #if CHAOS_DEBUG_DRAW
654     Объявляет — FClothVisualizationNoGC::FDrawContext DrawContext;
655     Записывает в DrawContext.Filter.SingleVertex значение ClothingSimulationCVar::DebugDrawSingleVertex.GetValueOnAnyThread()
656     Записывает в DrawContext.Filter.VertexSet значение ClothingSimulationCVar::DebugDrawFilterSet.GetValueOnAnyThread()
657     Объявляет — FClothVisualizationNoGC::FDrawTextsContext DrawTextsContext;
658     Записывает в DrawTextsContext.Filter значение DrawContext.Filter
660     Если (ClothingSimulationCVar::DebugDrawLocalSpace .GetValueOnAnyThread())
660       Вызывает Visualization.DrawLocalSpace (DrawContext)
661     Если (ClothingSimulationCVar::DebugDrawBounds .GetValueOnAnyThread())
661       Вызывает Visualization.DrawBounds (DrawContext)
662     Если (ClothingSimulationCVar::DebugDrawGravity .GetValueOnAnyThread())
662       Вызывает Visualization.DrawGravity (DrawContext)
663     Если (ClothingSimulationCVar::DebugDrawPhysMeshWired .GetValueOnAnyThread())
663       Вызывает Visualization.DrawPhysMeshWired (DrawContext)
664     Если (ClothingSimulationCVar::DebugDrawAnimMeshWired .GetValueOnAnyThread())
664       Вызывает Visualization.DrawAnimMeshWired (DrawContext)
665     Если (ClothingSimulationCVar::DebugDrawPointVelocities .GetValueOnAnyThread())
665       Вызывает Visualization.DrawPointVelocities (DrawContext)
666     Если (ClothingSimulationCVar::DebugDrawAnimNormals .GetValueOnAnyThread())
666       Вызывает Visualization.DrawAnimNormals (DrawContext)
667     Если (ClothingSimulationCVar::DebugDrawAnimVelocities .GetValueOnAnyThread())
667       Вызывает Visualization.DrawAnimVelocities (DrawContext)
668     Если (ClothingSimulationCVar::DebugDrawPointNormals .GetValueOnAnyThread())
668       Вызывает Visualization.DrawPointNormals (DrawContext)
669     Если (ClothingSimulationCVar::DebugDrawCollision .GetValueOnAnyThread())
669       Вызывает Visualization.DrawCollision (DrawContext)
670     Если (ClothingSimulationCVar::DebugDrawBackstops .GetValueOnAnyThread())
670       Вызывает Visualization.DrawBackstops (DrawContext)
671     Если (ClothingSimulationCVar::DebugDrawBackstopDistances .GetValueOnAnyThread())
671       Вызывает Visualization.DrawBackstopDistances (DrawContext)
672     Если (ClothingSimulationCVar::DebugDrawMaxDistances .GetValueOnAnyThread())
672       Вызывает Visualization.DrawMaxDistances (DrawContext)
673     Если (ClothingSimulationCVar::DebugDrawMaxDistanceValues .GetValueOnAnyThread())
673       Вызывает Visualization.DrawMaxDistanceValues (DrawTextsContext)
674     Если (ClothingSimulationCVar::DebugDrawAnimDrive .GetValueOnAnyThread())
674       Вызывает Visualization.DrawAnimDrive (DrawContext)
675     Если (ClothingSimulationCVar::DebugDrawEdgeConstraint .GetValueOnAnyThread())
675       Вызывает Visualization.DrawEdgeConstraint (DrawContext)
676     Если (ClothingSimulationCVar::DebugDrawBendingConstraint .GetValueOnAnyThread())
676       Вызывает Visualization.DrawBendingConstraint (DrawContext)
677     Если (ClothingSimulationCVar::DebugDrawLongRangeConstraint .GetValueOnAnyThread())
677       Вызывает Visualization.DrawLongRangeConstraint (DrawContext)
678     Если (ClothingSimulationCVar::DebugDrawWindForces .GetValueOnAnyThread())
678       Вызывает Visualization.DrawWindAndPressureForces(DrawContext)
679     Если (ClothingSimulationCVar::DebugDrawWindVelocity .GetValueOnAnyThread())
679       Вызывает Visualization.DrawWindVelocity (DrawContext)
680     Если (ClothingSimulationCVar::DebugDrawSelfCollision .GetValueOnAnyThread())
680       Вызывает Visualization.DrawSelfCollision (DrawContext)
681     Если (ClothingSimulationCVar::DebugDrawSelfIntersection .GetValueOnAnyThread())
681       Вызывает Visualization.DrawSelfIntersection (DrawContext)
682     Если (ClothingSimulationCVar::DebugDrawParticleIndices .GetValueOnAnyThread())
682       Вызывает Visualization.DrawParticleIndices (DrawTextsContext)
683     Если (ClothingSimulationCVar::DebugDrawElementIndices .GetValueOnAnyThread())
683       Вызывает Visualization.DrawElementIndices (DrawTextsContext)
684     Если (ClothingSimulationCVar::DebugDrawTeleportReset .GetValueOnAnyThread())
684       Вызывает Visualization.DrawTeleportReset (DrawContext)
685     Если (ClothingSimulationCVar::DebugDrawExtremlyDeformedEdges.GetValueOnAnyThread())
685       Вызывает Visualization.DrawExtremlyDeformedEdges(DrawContext)
686     Если (ClothingSimulationCVar::DebugDrawVelocityScale .GetValueOnAnyThread())
686       Вызывает Visualization.DrawVelocityScale (DrawContext)
```

<a id="sym-111894"></a>

## Chaos::FClothingSimulation::AppendSimulationData

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulation.cpp, строка 690 · function

```
void Chaos::FClothingSimulation::AppendSimulationData(TMap<int32,FClothSimulData> & OutData,const USkeletalMeshComponent * InOwnerComponent,const USkinnedMeshComponent * InOverrideComponent) const
```

AST с фрагментами · строки 690–804

```
695 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FClothingSimulation_GetSimulationData)
696 Вызывает SCOPE_CYCLE_COUNTER(STAT_ChaosClothGetSimulationData)
700 Объявляет — const FVec3& LocalSpaceLocation = Solver->GetLocalSpaceLocation();
701 Объявляет — const FReal LocalSpaceScale = Solver->GetLocalSpaceScale();
704 Объявляет — const FClothingSimulationContext* const Context = GetClothingSimulationContext(InOwnerComponent);
705 Вызывает check(Context)
706 Объявляет — const FTransform& OwnerTransform = Context->ComponentToWorld;
708 Объявляет — const TArray<FTransform>& ComponentSpaceTransforms = InOverrideComponent ? InOverrideComponent->GetComponentSpaceTransforms() : InOwnerComponent->GetComponentSpaceTransforms();
711 Перебор — for (const TUniquePtr<FClothingSimulationCloth>& Cloth : Cloths)
713   Объявляет — const int32 AssetIndex = Cloth->GetGroupId();
715   Если (!Cloth->GetMesh())
717     Вызывает OutData.Remove(AssetIndex)
718     Переходит к следующей итерации — continue;
722   Объявляет — const int32 LODIndex = Cloth->GetMesh()->GetLODIndex();
723   Если (LODIndex != Cloth->GetLODIndex(Solver.Get()))
725     Вызывает Solver->Update(FSolverReal(0.))
728   Если (Cloth->GetParticleRangeId(Solver.Get()) == INDEX_NONE || Cloth->GetLODIndex(Solver.Get()) == INDEX_NONE)
730     Вызывает OutData.Remove(AssetIndex)
731     Переходит к следующей итерации — continue;
735   Объявляет — const int32 ReferenceBoneIndex = InOverrideComponent ? InOwnerComponent->GetLeaderBoneMap()[Cloth->GetReferenceBoneIndex()] : Cloth->GetReferenceBoneIndex();
736   Если (!ComponentSpaceTransforms.IsValidIndex(ReferenceBoneIndex))
738     Вызывает UE_CLOGF(!bHasInvalidReferenceBoneTransforms, LogSkeletalMesh, Warning, "Failed to write back clothing simulation data for component %ls as bone transforms are invalid.", *InOwnerComponent->GetName())
739     Записывает в bHasInvalidReferenceBoneTransforms значение true
740     Завершает вызов без значения
744   Объявляет — FTransform ReferenceBoneTransform = ComponentSpaceTransforms[ReferenceBoneIndex];
745   Обновляет ReferenceBoneTransform операцией *= с OwnerTransform
746   Объявляет — const bool bIsMirrored = (ReferenceBoneTransform.GetDeterminant() < 0);
747   Вызывает ReferenceBoneTransform.SetScale3D(FVector(1.0f))
750   Объявляет — FClothSimulData& Data = OutData.FindOrAdd(AssetIndex);
751   Записывает в Data.Transform значение ReferenceBoneTransform
752   Записывает в Data.ComponentRelativeTransform значение ReferenceBoneTransform.GetRelativeTransform(OwnerTransform)
757   Объявляет — const FRigidTransform3& ReferenceSpaceTransform = Cloth->GetReferenceSpaceTransform();
760   Записывает в Data.Positions значение Cloth->GetParticlePositions(Solver.Get())
761   Записывает в Data.Normals значение Cloth->GetParticleNormals(Solver.Get())
764   Ветка препроцессора — #if INTEL_ISPC
765     Если (bChaos_GetSimData_ISPC_Enabled)
768       Вызывает check(sizeof(ispc::FVector3f) == Data.Positions.GetTypeSize())
769       Вызывает check(sizeof(ispc::FVector3f) == Data.Normals.GetTypeSize())
771       Вызывает ispc::GetClothingSimulationData( (ispc::FVector3f*)Data.Positions.GetData(), (ispc::FVector3f*)Data.Normals.GetData(), (ispc::FTransform&)ReferenceSpaceTransform, (ispc::FVector&)LocalSpaceLocation, LocalSpaceScale, Data.Positions.Num())
779     Фрагмент с неоднозначным синтаксисом — else
782   Цикл — for (int32 Index = 0; Index < Data.Positions.Num(); ++Index)
784     Операция — using FPositionsType = decltype(Data.Positions)::ElementType;
785     Операция — using FNormalsType = decltype(Data.Normals)::ElementType;
786     Записывает в Data.Positions[Index] значение FPositionsType(ReferenceSpaceTransform.InverseTransformPosition(LocalSpaceScale * FVec3(Data.Positions[Index]) + LocalSpaceLocation))
787     Записывает в Data.Normals[Index] значение FNormalsType(ReferenceSpaceTransform.InverseTransformVector(FVec3(-Data.Normals[Index])))
792   Если (bIsMirrored)
794     Операция — using FNormalsType = decltype(Data.Normals)::ElementType;
795     Перебор — for (FNormalsType& Normal : Data.Normals)
797       Записывает в Normal значение -Normal
802   Записывает в Data.LODIndex значение Cloth->GetMesh()->GetOwnerLODIndex(LODIndex)
```

<a id="sym-111895"></a>

## Chaos::FClothingSimulation::GetBounds

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulation.cpp, строка 806 · function

```
FBoxSphereBounds Chaos::FClothingSimulation::GetBounds(const USkeletalMeshComponent * InOwnerComponent) const
```

AST · строки 806–828

```
808 Вызывает check(Solver)
809 Объявляет — FBoxSphereBounds Bounds = Solver->CalculateBounds();
811 Если (bUseLocalSpaceSimulation)
816   Записывает в Bounds значение Bounds.TransformBy(FTransform((FQuat)Solver->GetLocalSpaceRotation(), (FVector)Solver->GetLocalSpaceLocation()).Inverse())
818 Иначе
818   Если (InOwnerComponent)
820     Объявляет — const FClothingSimulationContext* const Context = GetClothingSimulationContext(InOwnerComponent);
821     Вызывает check(Context)
822     Объявляет — const FTransform& OwnerTransform = Context->ComponentToWorld;
824     Записывает в Bounds значение Bounds.TransformBy(OwnerTransform.Inverse())
827 Возвращает Bounds
```

<a id="sym-111896"></a>

## Chaos::FClothingSimulation::AddExternalCollisions

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulation.cpp, строка 830 · function

```
void Chaos::FClothingSimulation::AddExternalCollisions(const FClothCollisionData & InData)
```

Передаёт управление ExternalCollisionData.Append с аргументами InData. Сам вызов записан как отдельная инструкция.

AST · строки 830–833

```
832 Вызывает ExternalCollisionData.Append(InData)
```

<a id="sym-111897"></a>

## Chaos::FClothingSimulation::ClearExternalCollisions

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulation.cpp, строка 835 · function

```
void Chaos::FClothingSimulation::ClearExternalCollisions()
```

Передаёт управление ExternalCollisionData.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 835–838

```
837 Вызывает ExternalCollisionData.Reset()
```

<a id="sym-111898"></a>

## Chaos::FClothingSimulation::RefreshClothConfig

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulation.cpp, строка 840 · function

```
void Chaos::FClothingSimulation::RefreshClothConfig(const IClothingSimulationContext * InContext)
```

AST · строки 840–887

```
842 Вызывает UpdateSimulationFromSharedSimConfig()
845 Объявляет — const FClothingSimulationContext* const Context = static_cast<const FClothingSimulationContext*>(InContext);
846 Объявляет — static const bool bReset = true;
847 Объявляет — const FReal WorldToSolverScale = bUseLocalSpaceSimulation ? Context->SolverGeometryScale : 1.;
848 Объявляет — const FReal LocalSpaceScale = 1. / FMath::Max(WorldToSolverScale, UE_SMALL_NUMBER);
849 Вызывает Solver->SetLocalSpaceScale(LocalSpaceScale, bReset)
850 Вызывает Solver->SetLocalSpaceLocation(bUseLocalSpaceSimulation ? (FVec3)Context->ComponentToWorld.GetLocation() : FVec3(0), bReset)
851 Вызывает Solver->SetLocalSpaceRotation(bUseLocalSpaceSimulation ? (FQuat)Context->ComponentToWorld.GetRotation() : FQuat::Identity)
854 Вызывает ResetStats()
857 Вызывает Solver->RemoveCloths()
860 Перебор — for (TUniquePtr<FClothingSimulationCloth>& Cloth : Cloths)
862   Объявляет — FClothingSimulationSkeletalMesh* const Mesh = static_cast<FClothingSimulationSkeletalMesh*>(Cloth->GetMesh());
863   Объявляет — TArray<FClothingSimulationCollider*> ClothColliders = Cloth->GetColliders();
864   Объявляет — const uint32 GroupId = Cloth->GetGroupId();
865   Объявляет — const UChaosClothConfig* const ClothConfig = Mesh->GetAsset()->GetClothConfig<UChaosClothConfig>();
868   Объявляет — FClothingSimulationConfig* const Config = Cloth->GetConfig();
869   Вызывает check(Config)
870   Объявляет — constexpr bool bUseLegacyConfig = true;
871   Вызывает Config->Initialize(ClothConfig, nullptr, bUseLegacyConfig)
874   Записывает в Cloth значение MakeUnique<FClothingSimulationCloth>( Config, Mesh, MoveTemp(ClothColliders), GroupId)
881   Вызывает Solver->AddCloth(Cloth.Get())
884   Вызывает UpdateStats(Cloth.Get())
886 Вызывает UE_LOGF(LogChaosCloth, VeryVerbose, "RefreshClothConfig, all constraints and self-collisions have been updated for all clothing assets and LODs.")
```

<a id="sym-111899"></a>

## Chaos::FClothingSimulation::RefreshPhysicsAsset

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulation.cpp, строка 889 · function

```
void Chaos::FClothingSimulation::RefreshPhysicsAsset()
```

AST · строки 889–895

```
892 Вызывает Solver->RefreshCloths()
894 Вызывает UE_LOGF(LogChaosCloth, VeryVerbose, "RefreshPhysicsAsset, all collisions have been re-added for all clothing assets")
```

<a id="sym-111900"></a>

## Chaos::FClothingSimulation::SetGravityOverride

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulation.cpp, строка 897 · function

```
void Chaos::FClothingSimulation::SetGravityOverride(const FVector & InGravityOverride)
```

AST · строки 897–901

```
899 Записывает в bUseGravityOverride значение true
900 Записывает в GravityOverride значение InGravityOverride
```

<a id="sym-111901"></a>

## Chaos::FClothingSimulation::DisableGravityOverride

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulation.cpp, строка 903 · function

```
void Chaos::FClothingSimulation::DisableGravityOverride()
```

Выполняет присваивание bUseGravityOverride из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 903–906

```
905 Записывает в bUseGravityOverride значение false
```

<a id="sym-111902"></a>

## Chaos::FClothingSimulation::GetCloth

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulation.cpp, строка 910 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FClothingSimulationCloth * Chaos::FClothingSimulation::GetCloth(int32 ClothId)
```

AST · строки 910–919

```
912 Объявляет — TUniquePtr<FClothingSimulationCloth>* const Cloth = Cloths.FindByPredicate( [ClothId](TUniquePtr<FClothingSimulationCloth>& InCloth) { return InCloth->GetGroupId() == ClothId; });
918 Возвращает Cloth ? Cloth->Get(): nullptr
```

<a id="sym-111903"></a>

## Chaos::FClothingSimulation::GetCloth::__anon12ebe1410202

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulation.cpp, строка 914 · function

```
Chaos::FClothingSimulation::GetCloth::__anon12ebe1410202(TUniquePtr<FClothingSimulationCloth>& InCloth)
```

Лямбда AST · строки 914–916

```
913 Захват лямбды — [ClothId]
915 Возвращает InCloth->GetGroupId() == ClothId
```

<a id="sym-111904"></a>

## Chaos::FClothingSimulation::GetClothingSimulationContext

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulation.cpp, строка 921 · function

```
const FClothingSimulationContext * Chaos::FClothingSimulation::GetClothingSimulationContext(const USkeletalMeshComponent * SkeletalMeshComponent) const
```

AST · строки 921–931

```
923 Перебор — for (const FClothingSimulationInstance& ClothingSimulationInstance : SkeletalMeshComponent->GetClothingSimulationInstances())
925   Если (ClothingSimulationInstance.GetClothingSimulation() == this)
927     Возвращает static_cast<const FClothingSimulationContext*>(ClothingSimulationInstance.GetClothingSimulationContext())
930 Возвращает nullptr
```

<a id="sym-111905"></a>

## Chaos::Private::ApplyMorphTargetInternal

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationAccessoryMesh.cpp, строка 36 · function

```
void Chaos::Private::ApplyMorphTargetInternal(float ActiveMorphTargetWeight,const TConstArrayView<FVector3f> & MorphTargetPositionDeltas,const TConstArrayView<FVector3f> & MorphTargetTangentZDeltas,const TConstArrayView<int32> & MorphTargetIndices,const TArrayView<InOutVectorType> & InOutPositions,const TArrayView<InOutVectorType> & InOutNormals)
```

AST · строки 36–52

```
44 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FClothingSimulationMesh_ApplyMorphTargetInternal)
46 Цикл — for (int32 Index = 0; Index < MorphTargetIndices.Num(); ++Index)
48   Объявляет — const int32 VertexIndex = MorphTargetIndices[Index];
49   Обновляет InOutPositions[VertexIndex] операцией += с ActiveMorphTargetWeight * MorphTargetPositionDeltas[Index]
50   Записывает в InOutNormals[VertexIndex] значение (InOutNormals[VertexIndex] + ActiveMorphTargetWeight * MorphTargetTangentZDeltas[Index]).GetSafeNormal()
```

<a id="sym-111906"></a>

## Chaos::Private::AddInfluence

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationAccessoryMesh.cpp, строка 55 · function

```
void Chaos::Private::AddInfluence(FVector3f & OutPosition,FVector3f & OutNormal,const FVector3f & RefParticle,const FVector3f & RefNormal,const FMatrix44f & BoneMatrix,const float Weight)
```

AST · строки 55–59

```
57 Обновляет OutPosition операцией += с BoneMatrix.TransformPosition(RefParticle) * Weight
58 Обновляет OutNormal операцией += с BoneMatrix.TransformVector(RefNormal) * Weight
```

<a id="sym-111907"></a>

## Chaos::FClothingSimulationAccessoryMesh::FClothingSimulationAccessoryMesh

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationAccessoryMesh.cpp, строка 62 · function

```
Chaos::FClothingSimulationAccessoryMesh::FClothingSimulationAccessoryMesh(const FClothingSimulationMesh & InMesh,const FName & InAccessoryMeshName)
```

AST · строки 62–66

```
63 Инициализирует — : Mesh(InMesh) , AccessoryMeshName(InAccessoryMeshName)
65 Пустое тело функции.
```

<a id="sym-111908"></a>

## Chaos::FClothingSimulationAccessoryMesh::~FClothingSimulationAccessoryMesh

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationAccessoryMesh.cpp, строка 68 · prototype

```
Chaos::FClothingSimulationAccessoryMesh::~FClothingSimulationAccessoryMesh()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-111909"></a>

## Chaos::FClothingSimulationAccessoryMesh::ApplyMorphTarget

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationAccessoryMesh.cpp, строка 70 · function

```
void Chaos::FClothingSimulationAccessoryMesh::ApplyMorphTarget(int32 ActiveMorphTargetIndex,float ActiveMorphTargetWeight,const TArrayView<Softs::FSolverVec3> & InOutPositions,const TArrayView<Softs::FSolverVec3> & InOutNormals) const
```

AST · строки 70–86

```
76 Объявляет — const TConstArrayView<FVector3f> MorphTargetPositionDeltas = GetMorphTargetPositionDeltas(ActiveMorphTargetIndex);
77 Объявляет — const TConstArrayView<FVector3f> MorphTargetTangentZDeltas = GetMorphTargetTangentZDeltas(ActiveMorphTargetIndex);
78 Объявляет — const TConstArrayView<int32> MorphTargetIndices = GetMorphTargetIndices(ActiveMorphTargetIndex);
80 Если (!FMath::IsNearlyZero(ActiveMorphTargetWeight) && !MorphTargetPositionDeltas.IsEmpty() && MorphTargetPositionDeltas.Num() == MorphTargetTangentZDeltas.Num() && MorphTargetPositionDeltas.Num() == MorphTargetIndices.Num())
84   Вызывает Private::ApplyMorphTargetInternal(ActiveMorphTargetWeight, MorphTargetPositionDeltas, MorphTargetTangentZDeltas, MorphTargetIndices, InOutPositions, InOutNormals)
```

<a id="sym-111910"></a>

## Chaos::FClothingSimulationAccessoryMesh::SkinPhysicsMesh

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationAccessoryMesh.cpp, строка 88 · function

```
void Chaos::FClothingSimulationAccessoryMesh::SkinPhysicsMesh(int32 ActiveMorphTargetIndex,float ActiveMorphTargetWeight,const FReal LocalSpaceScale,const FVec3 & LocalSpaceLocation,const TArrayView<Softs::FSolverVec3> & OutPositions,const TArrayView<Softs::FSolverVec3> & OutNormals) const
```

AST с фрагментами · строки 88–187

```
90 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FClothingSimulationMesh_SkinPhysicsMesh)
91 Вызывает SCOPE_CYCLE_COUNTER(STAT_ChaosClothSkinPhysicsMesh)
92 Вызывает SCOPE_CYCLE_COUNTER(STAT_ClothSkinPhysMesh)
94 Объявляет — FTransform ComponentToLocalSpaceReal = Mesh.GetComponentToWorldTransform();
95 Вызывает ComponentToLocalSpaceReal.AddToTranslation(-LocalSpaceLocation)
96 Вызывает check(LocalSpaceScale > UE_SMALL_NUMBER)
97 Объявляет — const FReal LocalSpaceScaleInv = 1. / LocalSpaceScale;
98 Вызывает ComponentToLocalSpaceReal.MultiplyScale3D(FVec3(LocalSpaceScaleInv))
99 Вызывает ComponentToLocalSpaceReal.ScaleTranslation(LocalSpaceScaleInv)
100 Объявляет — const FTransform3f ComponentToLocalSpace(ComponentToLocalSpaceReal);
102 Объявляет — const int32* const RESTRICT BoneMap = Mesh.GetBoneMap().GetData();
103 Объявляет — const FMatrix44f* const RESTRICT RefToLocalMatrices = Mesh.GetRefToLocalMatrices().GetData();
105 Объявляет — const uint32 NumPoints = GetNumPoints();
106 Вызывает check(NumPoints == OutPositions.Num())
107 Вызывает check(NumPoints == OutNormals.Num())
108 Объявляет — const TConstArrayView<FClothVertBoneData> BoneData = GetBoneData();
109 Объявляет — TConstArrayView<FVector3f> Positions = GetPositions();
110 Объявляет — TConstArrayView<FVector3f> Normals = GetNormals();
111 Объявляет — TArray<FVector3f> WritablePositions;
112 Объявляет — TArray<FVector3f> WritableNormals;
114 Объявляет — const TConstArrayView<FVector3f> MorphTargetPositionDeltas = GetMorphTargetPositionDeltas(ActiveMorphTargetIndex);
115 Объявляет — const TConstArrayView<FVector3f> MorphTargetTangentZDeltas = GetMorphTargetTangentZDeltas(ActiveMorphTargetIndex);
116 Объявляет — const TConstArrayView<int32> MorphTargetIndices = GetMorphTargetIndices(ActiveMorphTargetIndex);
118 Если (!FMath::IsNearlyZero(ActiveMorphTargetWeight) && !MorphTargetPositionDeltas.IsEmpty() && MorphTargetPositionDeltas.Num() == MorphTargetTangentZDeltas.Num() && MorphTargetPositionDeltas.Num() == MorphTargetIndices.Num())
122   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FClothingSimulationMesh_SkinPhysicsMesh_MorphTargets)
124   Записывает в WritablePositions значение Positions
125   Записывает в WritableNormals значение Normals
126   Вызывает Private::ApplyMorphTargetInternal(ActiveMorphTargetWeight, MorphTargetPositionDeltas, MorphTargetTangentZDeltas, MorphTargetIndices, TArrayView<FVector3f>(WritablePositions), TArrayView<FVector3f>(WritableNormals))
127   Записывает в Positions значение WritablePositions
128   Записывает в Normals значение WritableNormals
131 Ветка препроцессора — #if INTEL_ISPC
132   Если (bChaos_SkinPhysicsMesh_ISPC_Enabled)
134     Вызывает ispc::SkinPhysicsMesh( (ispc::FVector3f*)OutPositions.GetData(), (ispc::FVector3f*)OutNormals.GetData(), (ispc::FVector3f*)Positions.GetData(), (ispc::FVector3f*)Normals.GetData(), (ispc::FClothVertBoneData*)BoneData.GetData(), BoneMap, (ispc::FMatrix44f*)RefToLocalMatrices, (ispc::FTransform3f&)ComponentToLocalSpace, NumPoints)
145   Фрагмент с неоднозначным синтаксисом — else
148 Объявляет — static const uint32 MinParallelVertices = 500;
150 Вызывает ParallelFor(NumPoints, [&BoneData, &Positions, &Normals, &ComponentToLocalSpace, BoneMap, RefToLocalMatrices, &OutPositions, &OutNormals](uint32 VertIndex) { const uint16* const RESTRICT BoneIndices = BoneData[VertIndex].BoneIndices; const float* const RESTRICT BoneWeights = BoneData[VertIndex].BoneWeights; // WARNING - HORRIBLE UNROLLED LOOP + JUMP TABLE BELOW // done this way because this is a pretty tight and performance critical loop. essentially // rather than checking each influence we can just jump into this switch and fall through // everything to compose the final skinned data const FVector3f& RefParticle = Positions[VertIndex]; const FVector3f& RefNormal = Normals[VertIndex]; FVector3f Position(ForceInitToZero); FVector3f Normal(ForceInitToZero); switch (BoneData[VertIndex].NumInfluences) { default: // Intentional fall through case 12: Private::AddInfluence(Position, Normal, RefParticle, RefNormal, RefToLocalMatrices[BoneMap[BoneIndices[11]]], BoneWeights[11]); // Intentional fall through case 11: Private::AddInfluence(Position, Normal, RefParticle, RefNormal, RefToLocalMatrices[BoneMap[BoneIndices[10]]], BoneWeights[10]); // Intentional fall through case 10: Private::AddInfluence(Position, Normal, RefParticle, RefNormal, RefToLocalMatrices[BoneMap[BoneIndices[ 9]]], BoneWeights[ 9]); // Intentional fall through case 9: Private::AddInfluence(Position, Normal, RefParticle, RefNormal, RefToLocalMatrices[BoneMap[BoneIndices[ 8]]], BoneWeights[ 8]); // Intentional fall through case 8: Private::AddInfluence(Position, Normal, RefParticle, RefNormal, RefToLocalMatrices[BoneMap[BoneIndices[ 7]]], BoneWeights[ 7]); // Intentional fall through case 7: Private::AddInfluence(Position, Normal, RefParticle, RefNormal, RefToLocalMatrices[BoneMap[BoneIndices[ 6]]], BoneWeights[ 6]); // Intentional fall through case 6: Private::AddInfluence(Position, Normal, RefParticle, RefNormal, RefToLocalMatrices[BoneMap[BoneIndices[ 5]]], BoneWeights[ 5]); // Intentional fall through case 5: Private::AddInfluence(Position, Normal, RefParticle, RefNormal, RefToLocalMatrices[BoneMap[BoneIndices[ 4]]], BoneWeights[ 4]); // Intentional fall through case 4: Private::AddInfluence(Position, Normal, RefParticle, RefNormal, RefToLocalMatrices[BoneMap[BoneIndices[ 3]]], BoneWeights[ 3]); // Intentional fall through case 3: Private::AddInfluence(Position, Normal, RefParticle, RefNormal, RefToLocalMatrices[BoneMap[BoneIndices[ 2]]], BoneWeights[ 2]); // Intentional fall through case 2: Private::AddInfluence(Position, Normal, RefParticle, RefNormal, RefToLocalMatrices[BoneMap[BoneIndices[ 1]]], BoneWeights[ 1]); // Intentional fall through case 1: Private::AddInfluence(Position, Normal, RefParticle, RefNormal, RefToLocalMatrices[BoneMap[BoneIndices[ 0]]], BoneWeights[ 0]); // Intentional fall through case 0: break; } OutPositions[VertIndex] = FSolverVec3(ComponentToLocalSpace.TransformPosition(Position)); OutNormals[VertIndex] = FSolverVec3(ComponentToLocalSpace.TransformVector(Normal).GetSafeNormal()); }, NumPoints > MinParallelVertices ? EParallelForFlags::None : EParallelForFlags::ForceSingleThread)
```

<a id="sym-111911"></a>

## Chaos::FClothingSimulationAccessoryMesh::SkinPhysicsMesh::__anon9c82d71a0102

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationAccessoryMesh.cpp, строка 151 · function

```
Chaos::FClothingSimulationAccessoryMesh::SkinPhysicsMesh::__anon9c82d71a0102(uint32 VertIndex)
```

Лямбда AST с фрагментами · строки 151–185

```
150 Захват лямбды — [&BoneData, &Positions, &Normals, &ComponentToLocalSpace, BoneMap, RefToLocalMatrices, &OutPositions, &OutNormals]
152 Объявляет — const uint16* const RESTRICT BoneIndices = BoneData[VertIndex].BoneIndices;
153 Объявляет — const float* const RESTRICT BoneWeights = BoneData[VertIndex].BoneWeights;
159 Объявляет — const FVector3f& RefParticle = Positions[VertIndex];
160 Объявляет — const FVector3f& RefNormal = Normals[VertIndex];
162 Объявляет — FVector3f Position(ForceInitToZero);
163 Объявляет — FVector3f Normal(ForceInitToZero);
164 Выбор ветви — switch (BoneData[VertIndex].NumInfluences)
166   Ветка default
167   Ветка 12
167     Вызывает Private::AddInfluence(Position, Normal, RefParticle, RefNormal, RefToLocalMatrices[BoneMap[BoneIndices[11]]], BoneWeights[11])
168   Ветка 11
168     Вызывает Private::AddInfluence(Position, Normal, RefParticle, RefNormal, RefToLocalMatrices[BoneMap[BoneIndices[10]]], BoneWeights[10])
169   Ветка 10
169     Вызывает Private::AddInfluence(Position, Normal, RefParticle, RefNormal, RefToLocalMatrices[BoneMap[BoneIndices[ 9]]], BoneWeights[ 9])
170   Ветка 9
170     Вызывает Private::AddInfluence(Position, Normal, RefParticle, RefNormal, RefToLocalMatrices[BoneMap[BoneIndices[ 8]]], BoneWeights[ 8])
171   Ветка 8
171     Вызывает Private::AddInfluence(Position, Normal, RefParticle, RefNormal, RefToLocalMatrices[BoneMap[BoneIndices[ 7]]], BoneWeights[ 7])
172   Ветка 7
172     Вызывает Private::AddInfluence(Position, Normal, RefParticle, RefNormal, RefToLocalMatrices[BoneMap[BoneIndices[ 6]]], BoneWeights[ 6])
173   Ветка 6
173     Вызывает Private::AddInfluence(Position, Normal, RefParticle, RefNormal, RefToLocalMatrices[BoneMap[BoneIndices[ 5]]], BoneWeights[ 5])
174   Ветка 5
174     Вызывает Private::AddInfluence(Position, Normal, RefParticle, RefNormal, RefToLocalMatrices[BoneMap[BoneIndices[ 4]]], BoneWeights[ 4])
175   Ветка 4
175     Вызывает Private::AddInfluence(Position, Normal, RefParticle, RefNormal, RefToLocalMatrices[BoneMap[BoneIndices[ 3]]], BoneWeights[ 3])
176   Ветка 3
176     Вызывает Private::AddInfluence(Position, Normal, RefParticle, RefNormal, RefToLocalMatrices[BoneMap[BoneIndices[ 2]]], BoneWeights[ 2])
177   Ветка 2
177     Вызывает Private::AddInfluence(Position, Normal, RefParticle, RefNormal, RefToLocalMatrices[BoneMap[BoneIndices[ 1]]], BoneWeights[ 1])
178   Ветка 1
178     Вызывает Private::AddInfluence(Position, Normal, RefParticle, RefNormal, RefToLocalMatrices[BoneMap[BoneIndices[ 0]]], BoneWeights[ 0])
179   Ветка 0
179     Выходит из ближайшего цикла или switch — break;
182 Записывает в OutPositions[VertIndex] значение FSolverVec3(ComponentToLocalSpace.TransformPosition(Position))
183 Записывает в OutNormals[VertIndex] значение FSolverVec3(ComponentToLocalSpace.TransformVector(Normal).GetSafeNormal())
```

<a id="sym-111912"></a>

## Chaos::FClothingSimulationAccessoryMesh::Update

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationAccessoryMesh.cpp, строка 190 · function

```
void Chaos::FClothingSimulationAccessoryMesh::Update(const FClothingSimulationSolver * Solver,const TArrayView<Softs::FSolverVec3> & OutPositions,const TArrayView<Softs::FSolverVec3> & OutNormals,int32 ActiveMorphTargetIndex,float ActiveMorphTargetWeight) const
```

AST · строки 190–204

```
197 Вызывает check(Solver)
200 Объявляет — const FReal LocalSpaceScale = Solver->GetLocalSpaceScale();
201 Объявляет — const FVec3& LocalSpaceLocation = Solver->GetLocalSpaceLocation();
203 Вызывает SkinPhysicsMesh(ActiveMorphTargetIndex, ActiveMorphTargetWeight, LocalSpaceScale, LocalSpaceLocation, OutPositions, OutNormals)
```

<a id="sym-111913"></a>

## Chaos::FClothingSimulationCloth::FLODData::FLODData

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 131 · prototype

```
Chaos::FClothingSimulationCloth::FLODData::FLODData(const FClothingSimulationMesh & Mesh,const int32 LODIndex,bool bUseGeodesicTethers,TMap<FString,TConstArrayView<FRealSingle>> && InWeightMaps,TMap<FString,const TSet<int32> * > && InVertexSets,TMap<FString,const TSet<int32> * > && InFaceSets,TMap<FString,TConstArrayView<int32>> && InFaceIntMaps,const Softs::FCollectionPropertyFacade & ConfigProperties)
```

[Разбор связанной реализации](symbols-0112.md#sym-111928)

<a id="sym-111914"></a>

## Chaos::FClothingSimulationCloth::FLODData::BuildTriangleMesh

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 141 · prototype

```
FTriangleMesh Chaos::FClothingSimulationCloth::FLODData::BuildTriangleMesh(const TConstArrayView<uint32> & Indices,const int32 NumParticles)
```

[Разбор связанной реализации](symbols-0112.md#sym-111929)

<a id="sym-111915"></a>

## Chaos::FClothingSimulationCloth::FLODData::UpdateCachedProperties

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 143 · prototype

```
void Chaos::FClothingSimulationCloth::FLODData::UpdateCachedProperties(const FClothingSimulationMesh & Mesh,const int32 LODIndex,const Softs::FCollectionPropertyFacade & PropertyCollection,bool bForce=false)
```

[Разбор связанной реализации](symbols-0112.md#sym-111930)

<a id="sym-111916"></a>

## Chaos::FClothingSimulationCloth::FLODData::AddParticles

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 146 · prototype

```
void Chaos::FClothingSimulationCloth::FLODData::AddParticles(FClothingSimulationSolver * Solver,FClothingSimulationCloth * Cloth,int32 LODIndex)
```

[Разбор связанной реализации](symbols-0112.md#sym-111931)

<a id="sym-111917"></a>

## Chaos::FClothingSimulationCloth::FLODData::Add

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 147 · prototype

```
void Chaos::FClothingSimulationCloth::FLODData::Add(FClothingSimulationSolver * Solver,FClothingSimulationCloth * Cloth,int32 LODIndex)
```

[Разбор связанной реализации](symbols-0112.md#sym-111933)

<a id="sym-111918"></a>

## Chaos::FClothingSimulationCloth::FLODData::Remove

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 148 · prototype

```
void Chaos::FClothingSimulationCloth::FLODData::Remove(FClothingSimulationSolver * Solver)
```

[Разбор связанной реализации](symbols-0112.md#sym-111934)

<a id="sym-111919"></a>

## Chaos::FClothingSimulationCloth::FLODData::Update

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 150 · prototype

```
void Chaos::FClothingSimulationCloth::FLODData::Update(FClothingSimulationSolver * Solver,FClothingSimulationCloth * Cloth)
```

[Разбор связанной реализации](symbols-0112.md#sym-111935)

<a id="sym-111920"></a>

## Chaos::FClothingSimulationCloth::FLODData::Enable

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 152 · prototype

```
void Chaos::FClothingSimulationCloth::FLODData::Enable(FClothingSimulationSolver * Solver,bool bEnable) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111936)

<a id="sym-111921"></a>

## Chaos::FClothingSimulationCloth::FLODData::UpdateAccessoryMeshes

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 154 · prototype

```
void Chaos::FClothingSimulationCloth::FLODData::UpdateAccessoryMeshes(FClothingSimulationSolver * Solver)
```

[Разбор связанной реализации](symbols-0112.md#sym-111938)

<a id="sym-111922"></a>

## Chaos::FClothingSimulationCloth::FLODData::ResetAccessoryMeshes

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 155 · prototype

```
void Chaos::FClothingSimulationCloth::FLODData::ResetAccessoryMeshes(FClothingSimulationSolver * Solver)
```

[Разбор связанной реализации](symbols-0112.md#sym-111939)

<a id="sym-111923"></a>

## Chaos::FClothingSimulationCloth::FLODData::ResetStartPose

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 156 · prototype

```
void Chaos::FClothingSimulationCloth::FLODData::ResetStartPose(FClothingSimulationSolver * Solver)
```

[Разбор связанной реализации](symbols-0112.md#sym-111937)

<a id="sym-111924"></a>

## Chaos::FClothingSimulationCloth::FLODData::ApplyPreSimulationTransformsToAccessoryMeshes

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 157 · prototype

```
void Chaos::FClothingSimulationCloth::FLODData::ApplyPreSimulationTransformsToAccessoryMeshes(FClothingSimulationSolver * Solver,const Softs::FSolverVec3 & DeltaLocalSpaceLocation,const Softs::FSolverRigidTransform3 & GroupSpaceTransform,const Softs::FSolverReal DeltaTime)
```

[Разбор связанной реализации](symbols-0112.md#sym-111940)

<a id="sym-111925"></a>

## Chaos::FClothingSimulationCloth::FLODData::PreSubstepAccessoryMeshes

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 158 · prototype

```
void Chaos::FClothingSimulationCloth::FLODData::PreSubstepAccessoryMeshes(FClothingSimulationSolver * Solver,const Softs::FSolverReal InterpolationAlpha)
```

[Разбор связанной реализации](symbols-0112.md#sym-111941)

<a id="sym-111926"></a>

## Chaos::FClothingSimulationCloth::FLODData::UpdateNormals

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 160 · prototype

```
void Chaos::FClothingSimulationCloth::FLODData::UpdateNormals(FClothingSimulationSolver * Solver) const
```

[Разбор связанной реализации](symbols-0112.md#sym-111942)

<a id="sym-111927"></a>

## Chaos::FClothingSimulationCloth::FLODData::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 163 · prototype

```
Chaos::FClothingSimulationCloth::FLODData::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(ActiveMorphTarget,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

Комментарий исходника

```
This can update every frame, so should be cached
```

<a id="sym-111928"></a>

## Chaos::FClothingSimulationCloth::FLODData::FLODData

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 167 · function

```
Chaos::FClothingSimulationCloth::FLODData::FLODData(const FClothingSimulationMesh & InMesh,const int32 LODIndex,bool bUseGeodesicTethers,TMap<FString,TConstArrayView<FRealSingle>> && InWeightMaps,TMap<FString,const TSet<int32> * > && InVertexSets,TMap<FString,const TSet<int32> * > && InFaceSets,TMap<FString,TConstArrayView<int32>> && InFaceIntMaps,const Softs::FCollectionPropertyFacade & PropertyCollection)
```

Передаёт управление UpdateCachedProperties с аргументами InMesh, LODIndex, PropertyCollection, true. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 167–188

```
187 Вызывает UpdateCachedProperties(InMesh, LODIndex, PropertyCollection, true)
```

<a id="sym-111929"></a>

## Chaos::FClothingSimulationCloth::FLODData::BuildTriangleMesh

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 190 · function

```
FTriangleMesh Chaos::FClothingSimulationCloth::FLODData::BuildTriangleMesh(const TConstArrayView<uint32> & Indices,const int32 InNumParticles)
```

Границы Ctags · строки 190–210

```
192 Объявляет — FTriangleMesh OutTriangleMesh;
194 Объявляет — const int32 NumElements = Indices.Num() / 3;
195 Объявляет — TArray<TVec3<int32>> Elements;
196 Вызывает Elements.Reserve(NumElements)
198 Цикл — for (int32 i = 0; i < NumElements; ++i)
200   Объявляет — const int32 Index = 3 * i;
201   Вызывает Elements.Add( { static_cast<int32>(Indices[Index]), static_cast<int32>(Indices[Index + 1]), static_cast<int32>(Indices[Index + 2]) })
207 Вызывает OutTriangleMesh.Init(MoveTemp(Elements), 0, InNumParticles - 1)
208 Вызывает OutTriangleMesh.GetPointToTriangleMap()
209 Возвращает OutTriangleMesh
```

<a id="sym-111930"></a>

## Chaos::FClothingSimulationCloth::FLODData::UpdateCachedProperties

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 212 · function

```
void Chaos::FClothingSimulationCloth::FLODData::UpdateCachedProperties(const FClothingSimulationMesh & InMesh,const int32 LODIndex,const Softs::FCollectionPropertyFacade & InPropertyCollection,bool bForce)
```

Границы Ctags · строки 212–224

```
215 Если (ActiveMorphTargetIndex != INDEX_NONE && (bForce || IsActiveMorphTargetMutable(InPropertyCollection)))
217   Записывает в ActiveMorphTargetWeight значение FMath::Clamp(GetActiveMorphTarget(InPropertyCollection), -1.f, 1.f)
219   Если (bForce || IsActiveMorphTargetStringDirty(InPropertyCollection))
221     Записывает в ActiveMorphTarget значение InMesh.FindMorphTargetByName(LODIndex, GetActiveMorphTargetString(InPropertyCollection))
```

<a id="sym-111931"></a>

## Chaos::FClothingSimulationCloth::FLODData::AddParticles

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 226 · function

```
void Chaos::FClothingSimulationCloth::FLODData::AddParticles(FClothingSimulationSolver * Solver,FClothingSimulationCloth * Cloth,int32 InLODIndex)
```

Границы Ctags · строки 226–333

```
228 Вызывает check(Solver)
229 Вызывает check(Cloth)
230 Вызывает check(Cloth->Mesh)
233 Вызывает check(!SolverData.Find(Solver))
234 Объявляет — FSolverData& SolverDatum = SolverData.Add(Solver);
235 Записывает в SolverDatum.LODIndex значение InLODIndex
237 Записывает в SolverDatum.ParticleRangeId значение Solver->AddParticles(NumParticles, Cloth->GroupId)
238 Если (!NumParticles)
240   Завершает вызов без значения
243 Если (Solver->IsLegacySolver())
245   Объявляет — const TArray<TVec3<int32>>& Elements = NoOffsetTriangleMesh.GetElements();
246   Объявляет — TArray<TVec3<int32>> OffsetElements;
247   Вызывает OffsetElements.Reserve(Elements.Num())
248   Перебор — for (const TVec3<int32>& Element : Elements)
250     Вызывает OffsetElements.Add({ Element[0] + SolverDatum.ParticleRangeId, Element[1] + SolverDatum.ParticleRangeId, Element[2] + SolverDatum.ParticleRangeId })
256   Вызывает SolverDatum.OffsetTriangleMesh.Init(MoveTemp(OffsetElements), SolverDatum.ParticleRangeId, SolverDatum.ParticleRangeId + NumParticles - 1)
257   Вызывает SolverDatum.OffsetTriangleMesh.GetPointToTriangleMap()
260 Объявляет — TConstArrayView<FName> AccessoryMeshes = Cloth->Mesh->GetAllAccessoryMeshNames(InLODIndex);
261 Вызывает SolverDatum.AccessoryMeshData.Reserve(AccessoryMeshes.Num())
262 Перебор — for (const FName& AccessoryMeshName : AccessoryMeshes)
264   Если (const FClothingSimulationAccessoryMesh* const AccessoryMesh = Cloth->Mesh->GetAccessoryMesh(InLODIndex, AccessoryMeshName))
266     Объявляет — FClothingAccessoryMeshData& MeshData = SolverDatum.AccessoryMeshData.Add(AccessoryMeshName, FClothingAccessoryMeshData(NumParticles, *AccessoryMesh));
267     Вызывает MeshData.AllocateParticles()
271 Объявляет — const FTriangleMesh& TriangleMesh = Solver->IsLegacySolver() ? SolverDatum.OffsetTriangleMesh : NoOffsetTriangleMesh;
274 Вызывает Cloth->Mesh->Update(Solver, INDEX_NONE, InLODIndex, 0, SolverDatum.ParticleRangeId)
275 Вызывает UpdateAccessoryMeshes(Solver)
278 Вызывает ResetStartPose(Solver)
281 Вызывает UpdateNormals(Solver)
284 Вызывает check(Cloth->Config)
285 Объявляет — const Softs::FCollectionPropertyFacade& ConfigProperties = Cloth->Config->GetProperties(InLODIndex);
288 Объявляет — const Softs::FPBDFlatWeightMapView MaxDistances( Softs::FPBDSphericalConstraint::GetWeightedFloatMaxDistance(ConfigProperties, FVector2f(0.f, 1.f)), WeightMaps.FindRef(Softs::FPBDSphericalConstraint::GetMaxDistanceString(ConfigProperties, Softs::FPBDSphericalConstraint::MaxDistanceName.ToString())), NumParticles);
293 Объявляет — const TSet<int32>* const KinematicVertices3DSet = VertexSets.FindRef(FClothingSimulationCloth::GetKinematicVertices3DString(ConfigProperties, KinematicVertices3DName.ToString()), nullptr);
296 Объявляет — static const FRealSingle KinematicDistanceThreshold = 0.1f;
297 Объявляет — auto KinematicPredicate = [&MaxDistances, KinematicVertices3DSet](int32 Index) { return MaxDistances.GetValue(Index) < KinematicDistanceThreshold || (KinematicVertices3DSet && KinematicVertices3DSet->Contains(Index)); };
303 Объявляет — const int32 MassMode = FClothingSimulationCloth::GetMassMode(ConfigProperties, ClothingSimulationClothDefault::MassMode);
305 Объявляет — constexpr FRealSingle MinPerParticleMassClampMin = UE_SMALL_NUMBER;
306 Объявляет — const FRealSingle MinPerParticleMass = FMath::Max((FRealSingle)FClothingSimulationCloth::GetMinPerParticleMass(ConfigProperties, ClothingSimulationClothDefault::MinPerParticleMass), MinPerParticleMassClampMin);
308 Выбор ветви — switch (MassMode)
310   Ветка default
311     Вызывает check(false)
312   Ветка EMassMode::UniformMass
314     Объявляет — const FVector2f MassValue = FClothingSimulationCloth::GetWeightedFloatMassValue(ConfigProperties, ClothingSimulationClothDefault::MassValue);
315     Объявляет — const TConstArrayView<float> MassValueMultipliers = WeightMaps.FindRef(FClothingSimulationCloth::GetMassValueString(ConfigProperties, MassValueName.ToString()));
316     Вызывает Solver->SetParticleMassUniform(SolverDatum.ParticleRangeId, MassValue, MassValueMultipliers, MinPerParticleMass, TriangleMesh, KinematicPredicate)
318     Выходит из ближайшего цикла или switch — break;
319   Ветка EMassMode::TotalMass
321     Объявляет — const FRealSingle MassValue = FClothingSimulationCloth::GetMassValue(ConfigProperties, ClothingSimulationClothDefault::MassValue);
322     Вызывает Solver->SetParticleMassFromTotalMass(SolverDatum.ParticleRangeId, MassValue, MinPerParticleMass, TriangleMesh, KinematicPredicate)
324     Выходит из ближайшего цикла или switch — break;
325   Ветка EMassMode::Density
327     Объявляет — const FVector2f MassValue = FClothingSimulationCloth::GetWeightedFloatMassValue(ConfigProperties, ClothingSimulationClothDefault::MassValue);
328     Объявляет — const TConstArrayView<float> MassValueMultipliers = WeightMaps.FindRef(FClothingSimulationCloth::GetMassValueString(ConfigProperties, MassValueName.ToString()));
329     Вызывает Solver->SetParticleMassFromDensity(SolverDatum.ParticleRangeId, MassValue, MassValueMultipliers, MinPerParticleMass, TriangleMesh, KinematicPredicate)
331     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-111932"></a>

## Chaos::FClothingSimulationCloth::FLODData::AddParticles::__anonae74da7b0102

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 299 · function

```
Chaos::FClothingSimulationCloth::FLODData::AddParticles::__anonae74da7b0102(int32 Index)
```

Лямбда AST · строки 299–301

```
298 Захват лямбды — [&MaxDistances, KinematicVertices3DSet]
300 Возвращает MaxDistances.GetValue(Index) < KinematicDistanceThreshold || (KinematicVertices3DSet && KinematicVertices3DSet->Contains(Index))
```

<a id="sym-111933"></a>

## Chaos::FClothingSimulationCloth::FLODData::Add

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 335 · function

```
void Chaos::FClothingSimulationCloth::FLODData::Add(FClothingSimulationSolver * Solver,FClothingSimulationCloth * Cloth,int32 InLODIndex)
```

Границы Ctags · строки 335–399

```
337 Вызывает check(Solver)
338 Вызывает check(Cloth)
339 Вызывает check(Cloth->Mesh)
341 Объявляет — FSolverData& SolverDatum = SolverData.FindChecked(Solver);
342 Вызывает check(SolverDatum.LODIndex == InLODIndex)
343 Если (!NumParticles)
345   Завершает вызов без значения
348 Вызывает check(SolverDatum.ParticleRangeId != INDEX_NONE)
349 Объявляет — const int32 ParticleRangeId = SolverDatum.ParticleRangeId;
352 Объявляет — const FReal LocalSpaceScale = Solver->GetLocalSpaceScale();
353 Вызывает check(LocalSpaceScale > UE_SMALL_NUMBER)
354 Объявляет — const FReal LocalSpaceScaleInv = 1. / LocalSpaceScale;
355 Объявляет — const Softs::FSolverReal MeshScale = Cloth->Mesh->GetScale() * LocalSpaceScaleInv;
357 Объявляет — const FTriangleMesh& TriangleMesh = Solver->IsLegacySolver() ? SolverDatum.OffsetTriangleMesh : NoOffsetTriangleMesh;
360 Вызывает check(Cloth->Config)
361 Объявляет — const Softs::FCollectionPropertyFacade& ConfigProperties = Cloth->Config->GetProperties(InLODIndex);
364 Объявляет — FClothConstraints& ClothConstraints = Solver->GetClothConstraints(ParticleRangeId);
366 Объявляет — TArray<const FClothComplexColliders*> ComplexColliders;
367 Перебор — for (const FClothingSimulationCollider* const Collider : Cloth->GetColliders())
369   Вызывает check(Collider)
370   Перебор — for (FClothingSimulationCollider::ECollisionDataType CollisionType : TEnumRange<FClothingSimulationCollider::ECollisionDataType>())
372     Объявляет — const int32 CollisionRangeId = Collider->GetCollisionRangeId(Solver, Cloth, CollisionType);
373     Если (const FClothComplexColliders* const ComplexCollider = Solver->GetComplexColliders(CollisionRangeId))
375       Вызывает ComplexColliders.Add(ComplexCollider)
381 Объявляет — const bool bEnabled = false;
382 Вызывает ClothConstraints.AddRules(ConfigProperties, TriangleMesh, &PatternData, WeightMaps, VertexSets, FaceSets, FaceIntMaps, Tethers, MeshScale, bEnabled, ComplexColliders, ManagedArrayCollection, &SolverDatum.AccessoryMeshData)
385 Объявляет — const TConstArrayView<Softs::FSolverReal> InvMasses(Solver->GetParticleInvMasses(ParticleRangeId), NumParticles);
386 Записывает в NumKinematicParticles значение 0
387 Записывает в NumDynamicParticles значение 0
388 Цикл — for (int32 Index = 0; Index < NumParticles; ++Index)
390   Если (InvMasses[Index] == (Softs::FSolverReal)0.)
392     Операция — ++NumKinematicParticles
394   Иначе
396     Операция — ++NumDynamicParticles
```

<a id="sym-111934"></a>

## Chaos::FClothingSimulationCloth::FLODData::Remove

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 401 · function

```
void Chaos::FClothingSimulationCloth::FLODData::Remove(FClothingSimulationSolver * Solver)
```

Передаёт управление SolverData.Remove с аргументами Solver. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 401–404

```
403 Вызывает SolverData.Remove(Solver)
```

<a id="sym-111935"></a>

## Chaos::FClothingSimulationCloth::FLODData::Update

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 406 · function

```
void Chaos::FClothingSimulationCloth::FLODData::Update(FClothingSimulationSolver * Solver,FClothingSimulationCloth * Cloth)
```

Границы Ctags · строки 406–456

```
408 Вызывает check(Solver)
409 Вызывает check(Cloth)
410 Объявляет — const FSolverData& SolverDatum = SolverData.FindChecked(Solver);
412 Объявляет — const int32 ParticleRangeId = SolverDatum.ParticleRangeId;
414 Если (ParticleRangeId != INDEX_NONE)
417   Объявляет — FClothConstraints& ClothConstraints = Solver->GetClothConstraints(ParticleRangeId);
419   Вызывает check(Cloth->Config)
420   Объявляет — const FReal LocalSpaceScale = Solver->GetLocalSpaceScale();
421   Вызывает check(LocalSpaceScale > UE_SMALL_NUMBER)
422   Объявляет — const FReal LocalSpaceScaleInv = 1. / LocalSpaceScale;
423   Объявляет — const Softs::FSolverReal MeshScale = Cloth->Mesh->GetScale() * LocalSpaceScaleInv;
424   Объявляет — const Softs::FSolverReal MaxDistancesScale = (Softs::FSolverReal)Cloth->MaxDistancesMultiplier;
425   Вызывает ClothConstraints.Update( Cloth->Config->GetProperties(SolverDatum.LODIndex), WeightMaps, VertexSets, FaceSets, FaceIntMaps, MeshScale, MaxDistancesScale, Solver->GetLocalSpaceRotation(), Cloth->ReferenceSpaceTransform.GetRotation(), LocalSpaceScale, Solver->GetLocalSpaceLocation())
438   Если (const TSharedPtr<Softs::FPBDSkinnedTriangleMeshCollisionConstraints>& SkinnedTriangleCollisionConstraint = ClothConstraints.GetSkinnedTriangleCollisionsConstraint())
440     Объявляет — const Softs::FSolverReal MinLODSize = SkinnedTriangleCollisionConstraint->GetCollisionThickness() + SkinnedTriangleCollisionConstraint->GetMaxClothCollisionThickness();
442     Перебор — for (FClothingSimulationCollider* const Collider : Cloth->GetColliders())
444       Вызывает check(Collider)
445       Перебор — for (FClothingSimulationCollider::ECollisionDataType CollisionType : TEnumRange<FClothingSimulationCollider::ECollisionDataType>())
447         Объявляет — const int32 CollisionRangeId = Collider->GetCollisionRangeId(Solver, Cloth, CollisionType);
448         Если (FClothComplexColliders* const ComplexCollider = Solver->GetComplexColliders(CollisionRangeId))
450           Вызывает ComplexCollider->SetMinLODSize(MinLODSize)
```

<a id="sym-111936"></a>

## Chaos::FClothingSimulationCloth::FLODData::Enable

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 458 · function

```
void Chaos::FClothingSimulationCloth::FLODData::Enable(FClothingSimulationSolver * Solver,bool bEnable) const
```

Границы Ctags · строки 458–468

```
460 Вызывает check(Solver)
461 Объявляет — const int32 ParticleRangeId = SolverData.FindChecked(Solver).ParticleRangeId;
463 Если (ParticleRangeId != INDEX_NONE)
466   Вызывает Solver->EnableParticles(ParticleRangeId, bEnable)
```

<a id="sym-111937"></a>

## Chaos::FClothingSimulationCloth::FLODData::ResetStartPose

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 470 · function

```
void Chaos::FClothingSimulationCloth::FLODData::ResetStartPose(FClothingSimulationSolver * Solver)
```

Границы Ctags · строки 470–481

```
472 Вызывает check(Solver)
474 Объявляет — FSolverData& SolverDatum = SolverData.FindChecked(Solver);
475 Объявляет — const int32 ParticleRangeId = SolverDatum.ParticleRangeId;
476 Если (ParticleRangeId != INDEX_NONE)
478   Вызывает Solver->ResetStartPose(ParticleRangeId, NumParticles)
479   Вызывает ResetAccessoryMeshes(Solver)
```

<a id="sym-111938"></a>

## Chaos::FClothingSimulationCloth::FLODData::UpdateAccessoryMeshes

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 483 · function

```
void Chaos::FClothingSimulationCloth::FLODData::UpdateAccessoryMeshes(FClothingSimulationSolver * Solver)
```

Границы Ctags · строки 483–492

```
485 Вызывает check(Solver)
487 Объявляет — FSolverData& SolverDatum = SolverData.FindChecked(Solver);
488 Перебор — for (TPair<FName, FClothingAccessoryMeshData>& AccessoryMesh : SolverDatum.AccessoryMeshData)
490   Вызывает AccessoryMesh.Get<1>().Update(Solver)
```

<a id="sym-111939"></a>

## Chaos::FClothingSimulationCloth::FLODData::ResetAccessoryMeshes

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 494 · function

```
void Chaos::FClothingSimulationCloth::FLODData::ResetAccessoryMeshes(FClothingSimulationSolver * Solver)
```

Границы Ctags · строки 494–503

```
496 Вызывает check(Solver)
498 Объявляет — FSolverData& SolverDatum = SolverData.FindChecked(Solver);
499 Перебор — for (TPair<FName, FClothingAccessoryMeshData>& AccessoryMesh : SolverDatum.AccessoryMeshData)
501   Вызывает AccessoryMesh.Get<1>().ResetStartPose()
```

<a id="sym-111940"></a>

## Chaos::FClothingSimulationCloth::FLODData::ApplyPreSimulationTransformsToAccessoryMeshes

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 505 · function

```
void Chaos::FClothingSimulationCloth::FLODData::ApplyPreSimulationTransformsToAccessoryMeshes(FClothingSimulationSolver * Solver,const Softs::FSolverVec3 & DeltaLocalSpaceLocation,const Softs::FSolverRigidTransform3 & GroupSpaceTransform,const Softs::FSolverReal DeltaTime)
```

Границы Ctags · строки 505–514

```
507 Вызывает check(Solver)
509 Объявляет — FSolverData& SolverDatum = SolverData.FindChecked(Solver);
510 Перебор — for (TPair<FName, FClothingAccessoryMeshData>& AccessoryMesh : SolverDatum.AccessoryMeshData)
512   Вызывает AccessoryMesh.Get<1>().ApplyPreSimulationTransforms(DeltaLocalSpaceLocation, GroupSpaceTransform, DeltaTime)
```

<a id="sym-111941"></a>

## Chaos::FClothingSimulationCloth::FLODData::PreSubstepAccessoryMeshes

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 516 · function

```
void Chaos::FClothingSimulationCloth::FLODData::PreSubstepAccessoryMeshes(FClothingSimulationSolver * Solver,const Softs::FSolverReal InterpolationAlpha)
```

Границы Ctags · строки 516–525

```
518 Вызывает check(Solver)
520 Объявляет — FSolverData& SolverDatum = SolverData.FindChecked(Solver);
521 Перебор — for (TPair<FName, FClothingAccessoryMeshData>& AccessoryMesh : SolverDatum.AccessoryMeshData)
523   Вызывает AccessoryMesh.Get<1>().PreSubstep(InterpolationAlpha)
```

<a id="sym-111942"></a>

## Chaos::FClothingSimulationCloth::FLODData::UpdateNormals

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 527 · function

```
void Chaos::FClothingSimulationCloth::FLODData::UpdateNormals(FClothingSimulationSolver * Solver) const
```

Границы Ctags · строки 527–542

```
529 Вызывает check(Solver)
531 Объявляет — const FSolverData& SolverDatum = SolverData.FindChecked(Solver);
532 Объявляет — const int32 ParticleRangeId = SolverDatum.ParticleRangeId;
534 Если (ParticleRangeId != INDEX_NONE)
536   Объявляет — TConstArrayView<Softs::FSolverVec3> Points = Solver->GetParticleXsView(ParticleRangeId);
537   Объявляет — TArrayView<Softs::FSolverVec3> Normals = Solver->GetNormalsView(ParticleRangeId);
538   Объявляет — TArray<Softs::FSolverVec3> FaceNormals;
539   Вызывает NoOffsetTriangleMesh.GetFaceNormals(FaceNormals, Points, /*ReturnEmptyOnError =*/ false)
540   Вызывает NoOffsetTriangleMesh.GetPointNormals(Normals, TConstArrayView<Softs::FSolverVec3>(FaceNormals), /*bUseGlobalArray =*/ false)
```

<a id="sym-111943"></a>

## Chaos::FClothingSimulationCloth::FClothingSimulationCloth

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 544 · function

```
Chaos::FClothingSimulationCloth::FClothingSimulationCloth(FClothingSimulationConfig * InConfig,FClothingSimulationMesh * InMesh,TArray<FClothingSimulationCollider * > && InColliders,uint32 InGroupId)
```

AST · строки 544–554

```
549 Инициализирует — : GroupId(InGroupId)
551 Вызывает SetConfig(InConfig)
552 Вызывает SetMesh(InMesh)
553 Вызывает SetColliders(MoveTemp(InColliders))
```

<a id="sym-111944"></a>

## Chaos::FClothingSimulationCloth::~FClothingSimulationCloth

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 556 · function

```
Chaos::FClothingSimulationCloth::~FClothingSimulationCloth()
```

AST · строки 556–563

```
559 Если (PropertyCollection.IsValid())
561   Операция — delete Config
```

<a id="sym-111945"></a>

## Chaos::FClothingSimulationCloth::SetMesh

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 565 · function

```
void Chaos::FClothingSimulationCloth::SetMesh(FClothingSimulationMesh * InMesh)
```

AST · строки 565–617

```
567 Записывает в Mesh значение InMesh
570 Объявляет — const int32 NumLODs = Mesh ? Mesh->GetNumLODs() : 0;
571 Вызывает LODData.Reset(NumLODs)
572 Цикл — for (int32 LODIndex = 0; LODIndex < NumLODs; ++LODIndex)
575   Объявляет — const TArray<FName> WeightMapNames = Mesh->GetWeightMapNames(LODIndex);
576   Объявляет — TMap<FString, TConstArrayView<FRealSingle>> WeightMaps;
577   Вызывает WeightMaps.Reserve(WeightMapNames.Num())
579   Объявляет — const TArray<TConstArrayView<FRealSingle>> WeightMapArray = Mesh->GetWeightMaps(LODIndex);
580   Вызывает ensure(WeightMapArray.Num() == WeightMapNames.Num())
582   Цикл — for (int32 WeightMapIndex = 0; WeightMapIndex < WeightMapNames.Num(); ++WeightMapIndex)
584     Вызывает WeightMaps.Add(WeightMapNames[WeightMapIndex].ToString(), WeightMapArray.IsValidIndex(WeightMapIndex) ? WeightMapArray[WeightMapIndex] : TConstArrayView<FRealSingle>())
590   Объявляет — TMap<FString, const TSet<int32>*> VertexSets = Mesh->GetVertexSets(LODIndex);
591   Объявляет — TMap<FString, const TSet<int32>*> FaceSets = Mesh->GetFaceSets(LODIndex);
592   Объявляет — TMap<FString, TConstArrayView<int32>> FaceIntMaps = Mesh->GetFaceIntMaps(LODIndex);
594   Объявляет — const bool bUseGeodesicTethers = GetUseGeodesicTethers(Config->GetProperties(LODIndex), ClothingSimulationClothDefault::bUseGeodesicTethers);
597   Вызывает LODData.Add(MakeUnique<FLODData>( *Mesh, LODIndex, bUseGeodesicTethers, MoveTemp(WeightMaps), MoveTemp(VertexSets), MoveTemp(FaceSets), MoveTemp(FaceIntMaps), Config->GetProperties(LODIndex) ))
610 Объявляет — TArray<FClothingSimulationSolver*> Solvers;
611 Вызывает LODIndices.GetKeys(Solvers)
612 Перебор — for (FClothingSimulationSolver* const Solver : Solvers)
615   Вызывает Solver->RefreshCloth(this)
```

<a id="sym-111946"></a>

## Chaos::FClothingSimulationCloth::SetConfig

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 619 · function

```
void Chaos::FClothingSimulationCloth::SetConfig(FClothingSimulationConfig * InConfig)
```

AST с фрагментами · строки 619–640

```
622 Если (PropertyCollection.IsValid())
624   Операция — delete Config
625   Вызывает PropertyCollection.Reset()
628 Если (InConfig)
630   Записывает в Config значение InConfig
632 Иначе
635   Записывает в PropertyCollection значение MakeShared<FManagedArrayCollection>()
636   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // TODO Remove these pragmas when the method is removed and the TArray can be correctly deducted again Config = new FClothingSimulationConfig({ PropertyCollection });
638   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-111947"></a>

## Chaos::FClothingSimulationCloth::SetColliders

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 642 · function

```
void Chaos::FClothingSimulationCloth::SetColliders(TArray<FClothingSimulationCollider * > && InColliders)
```

AST · строки 642–664

```
645 Объявляет — const TArray<FClothingSimulationCollider*> TempColliders = MoveTemp(Colliders);
648 Записывает в Colliders значение InColliders
651 Объявляет — TArray<FClothingSimulationSolver*> Solvers;
652 Вызывает LODIndices.GetKeys(Solvers)
653 Перебор — for (FClothingSimulationSolver* const Solver : Solvers)
656   Перебор — for (FClothingSimulationCollider* const Collider : TempColliders)
658     Вызывает Collider->Remove(Solver, this)
662   Вызывает Solver->RefreshCloth(this)
```

<a id="sym-111948"></a>

## Chaos::FClothingSimulationCloth::AddCollider

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 666 · function

```
void Chaos::FClothingSimulationCloth::AddCollider(FClothingSimulationCollider * InCollider)
```

AST · строки 666–686

```
668 Вызывает check(InCollider)
670 Если (Colliders.Find(InCollider) != INDEX_NONE)
672   Завершает вызов без значения
676 Вызывает Colliders.Emplace(InCollider)
679 Объявляет — TArray<FClothingSimulationSolver*> Solvers;
680 Вызывает LODIndices.GetKeys(Solvers)
681 Перебор — for (FClothingSimulationSolver* const Solver : Solvers)
684   Вызывает Solver->RefreshCloth(this)
```

<a id="sym-111949"></a>

## Chaos::FClothingSimulationCloth::RemoveCollider

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 688 · function

```
void Chaos::FClothingSimulationCloth::RemoveCollider(FClothingSimulationCollider * InCollider)
```

AST · строки 688–709

```
690 Если (Colliders.Find(InCollider) == INDEX_NONE)
692   Завершает вызов без значения
696 Вызывает Colliders.RemoveSwap(InCollider)
699 Объявляет — TArray<FClothingSimulationSolver*> Solvers;
700 Вызывает LODIndices.GetKeys(Solvers)
701 Перебор — for (FClothingSimulationSolver* const Solver : Solvers)
704   Вызывает InCollider->Remove(Solver, this)
707   Вызывает Solver->RefreshCloth(this)
```

<a id="sym-111950"></a>

## Chaos::FClothingSimulationCloth::RemoveColliders

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 711 · function

```
void Chaos::FClothingSimulationCloth::RemoveColliders()
```

AST · строки 711–730

```
714 Объявляет — const TArray<FClothingSimulationCollider*> TempColliders = MoveTemp(Colliders);
717 Объявляет — TArray<FClothingSimulationSolver*> Solvers;
718 Вызывает LODIndices.GetKeys(Solvers)
719 Перебор — for (FClothingSimulationSolver* const Solver : Solvers)
722   Перебор — for (FClothingSimulationCollider* const Collider : TempColliders)
724     Вызывает Collider->Remove(Solver, this)
728   Вызывает Solver->RefreshCloth(this)
```

<a id="sym-111951"></a>

## Chaos::FClothingSimulationCloth::Add

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 732 · function

```
void Chaos::FClothingSimulationCloth::Add(FClothingSimulationSolver * Solver)
```

AST · строки 732–759

```
734 Вызывает check(Solver)
737 Перебор — for (FClothingSimulationCollider* Collider : Colliders)
739   Вызывает Collider->Add(Solver, this)
743 Вызывает check(!LODIndices.Find(Solver))
746 Объявляет — int32& LODIndex = LODIndices.Add(Solver);
747 Записывает в LODIndex значение INDEX_NONE
750 Цикл — for (int32 Index = LODData.Num() - 1; Index >= 0; --Index)
752   Вызывает LODData[Index]->AddParticles(Solver, this, Index)
755 Цикл — for (int32 Index = 0; Index < LODData.Num(); ++Index)
757   Вызывает LODData[Index]->Add(Solver, this, Index)
```

<a id="sym-111952"></a>

## Chaos::FClothingSimulationCloth::Remove

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 761 · function

```
void Chaos::FClothingSimulationCloth::Remove(FClothingSimulationSolver * Solver)
```

AST · строки 761–775

```
764 Перебор — for (FClothingSimulationCollider* Collider : Colliders)
766   Вызывает Collider->Remove(Solver, this)
770 Вызывает LODIndices.Remove(Solver)
771 Перебор — for (TUniquePtr<FLODData>& LODDatum: LODData)
773   Вызывает LODDatum->Remove(Solver)
```

<a id="sym-111953"></a>

## Chaos::FClothingSimulationCloth::GetNumParticles

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 777 · function

```
int32 Chaos::FClothingSimulationCloth::GetNumParticles(int32 InLODIndex) const
```

AST · строки 777–780

```
779 Возвращает LODData.IsValidIndex(InLODIndex) ? LODData[InLODIndex]->NumParticles : 0
```

<a id="sym-111954"></a>

## Chaos::FClothingSimulationCloth::GetParticleRangeId

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 782 · function

```
int32 Chaos::FClothingSimulationCloth::GetParticleRangeId(const FClothingSimulationSolver * Solver,int32 InLODIndex) const
```

AST · строки 782–785

```
784 Возвращает LODData.IsValidIndex(InLODIndex) ? LODData[InLODIndex]->SolverData.FindChecked(Solver).ParticleRangeId : INDEX_NONE
```

<a id="sym-111955"></a>

## Chaos::FClothingSimulationCloth::GetGravity

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 787 · function

```
TVec3<FRealSingle> Chaos::FClothingSimulationCloth::GetGravity(const FClothingSimulationSolver * Solver) const
```

AST · строки 787–814

```
789 Вызывает check(Solver)
790 Если (!Solver->IsLegacySolver())
792   Объявляет — const int32 ParticleRangeId = GetParticleRangeId(Solver);
793   Если (const Softs::FExternalForces* const ExternalForces = Solver->GetClothConstraints(ParticleRangeId).GetExternalForces().Get())
795     Возвращает ExternalForces->GetGravity()
797   Иначе
799     Возвращает TVec3<FRealSingle>(0.f, 0.f, Softs::FExternalForces::DefaultGravityZOverride)
802 Иначе
804   Вызывает check(Config)
805   Объявляет — const Softs::FCollectionPropertyFacade& ConfigProperties = Config->GetProperties(GetLODIndex(Solver));
807   Объявляет — const bool bUseGravityOverride = GetUseGravityOverride(ConfigProperties, false);
808   Объявляет — const TVec3<FRealSingle> GravityOverride = (TVec3<FRealSingle>)GetGravityOverride(ConfigProperties, FVector3f(0.f, 0.f, ClothingSimulationClothDefault::GravityZOverride));
809   Объявляет — const FRealSingle GravityScale = (FRealSingle)GetGravityScale(ConfigProperties, 1.f);
810   Объявляет — const FRealSingle GravityMultiplier = (FRealSingle)ClothingSimulationClothConsoleVariables::CVarGravityMultiplier.GetValueOnAnyThread();
812   Возвращает (Solver->IsClothGravityOverrideEnabled() && bUseGravityOverride ? GravityOverride : Solver->GetGravity() * GravityScale) * GravityMultiplier
```

<a id="sym-111956"></a>

## Chaos::FClothingSimulationCloth::CalculateBoundingBox

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 816 · function

```
FAABB3 Chaos::FClothingSimulationCloth::CalculateBoundingBox(const FClothingSimulationSolver * Solver) const
```

AST · строки 816–831

```
818 Вызывает check(Solver)
821 Объявляет — Softs::FSolverAABB3 BoundingBox = Softs::FSolverAABB3::EmptyAABB();
823 Объявляет — const TConstArrayView<Softs::FSolverVec3> ParticlePositions = GetParticlePositions(Solver);
824 Перебор — for (const Softs::FSolverVec3& ParticlePosition : ParticlePositions)
826   Вызывает BoundingBox.GrowToInclude(ParticlePosition)
830 Возвращает FAABB3(BoundingBox).TransformedAABB(FTransform(FRotation3::Identity, Solver->GetLocalSpaceLocation(), FVector(Solver->GetLocalSpaceScale())))
```

<a id="sym-111957"></a>

## Chaos::FClothingSimulationCloth::GetParticleRangeId

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 833 · function

```
int32 Chaos::FClothingSimulationCloth::GetParticleRangeId(const FClothingSimulationSolver * Solver) const
```

AST · строки 833–837

```
835 Объявляет — const int32 LODIndex = LODIndices.FindChecked(Solver);
836 Возвращает LODData.IsValidIndex(LODIndex) ? GetParticleRangeId(Solver, LODIndex) : INDEX_NONE
```

<a id="sym-111958"></a>

## Chaos::FClothingSimulationCloth::GetNumParticles

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 839 · function

```
int32 Chaos::FClothingSimulationCloth::GetNumParticles(const FClothingSimulationSolver * Solver) const
```

AST · строки 839–843

```
841 Объявляет — const int32 LODIndex = LODIndices.FindChecked(Solver);
842 Возвращает LODData.IsValidIndex(LODIndex) ? GetNumParticles(LODIndex) : 0
```

<a id="sym-111959"></a>

## Chaos::FClothingSimulationCloth::GetTriangleMesh

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 845 · function

```
const FTriangleMesh & Chaos::FClothingSimulationCloth::GetTriangleMesh(const FClothingSimulationSolver * Solver) const
```

Границы Ctags · строки 845–851

```
847 Объявляет — const int32 LODIndex = LODIndices.FindChecked(Solver);
848 Объявляет — static const FTriangleMesh EmptyTriangleMesh;
850 Возвращает LODData.IsValidIndex(LODIndex) ? (Solver->IsLegacySolver() ? LODData[LODIndex]->SolverData.FindChecked(Solver).OffsetTriangleMesh: LODData[LODIndex]->NoOffsetTriangleMesh) : EmptyTriangleMesh
```

<a id="sym-111960"></a>

## Chaos::FClothingSimulationCloth::GetWeightMapByName

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 853 · function

```
TConstArrayView<FRealSingle> Chaos::FClothingSimulationCloth::GetWeightMapByName(const FClothingSimulationSolver * Solver,const FString & Name) const
```

AST · строки 853–857

```
855 Объявляет — const int32 LODIndex = LODIndices.FindChecked(Solver);
856 Возвращает LODData.IsValidIndex(LODIndex) ? LODData[LODIndex]->WeightMaps.FindRef(Name) : TConstArrayView<FRealSingle>()
```

<a id="sym-111961"></a>

## Chaos::FClothingSimulationCloth::GetPropertyString

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 859 · function

```
FString Chaos::FClothingSimulationCloth::GetPropertyString(const FClothingSimulationSolver * Solver,const FName & Property) const
```

AST · строки 859–863

```
861 Вызывает check(Config)
862 Возвращает Config->GetProperties(GetLODIndex(Solver)).GetStringValue(Property)
```

<a id="sym-111962"></a>

## Chaos::FClothingSimulationCloth::GetWeightMapByProperty

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 865 · function

```
TConstArrayView<FRealSingle> Chaos::FClothingSimulationCloth::GetWeightMapByProperty(const FClothingSimulationSolver * Solver,const FName & Property) const
```

AST · строки 865–870

```
867 Вызывает check(Config)
868 Объявляет — const FString PropertyString = Config->GetProperties(GetLODIndex(Solver)).GetStringValue(Property);
869 Возвращает GetWeightMapByName(Solver, PropertyString)
```

<a id="sym-111963"></a>

## Chaos::FClothingSimulationCloth::GetAllWeightMapNames

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 872 · function

```
TSet<FString> Chaos::FClothingSimulationCloth::GetAllWeightMapNames() const
```

AST · строки 872–882

```
874 Объявляет — TSet<FString> Names;
875 Перебор — for (const TUniquePtr<FLODData>& Data : LODData)
877   Объявляет — TSet<FString> LODNames;
878   Вызывает Data->WeightMaps.GetKeys(LODNames)
879   Вызывает Names.Append(MoveTemp(LODNames))
881 Возвращает Names
```

<a id="sym-111964"></a>

## Chaos::FClothingSimulationCloth::GetFaceIntMapByName

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 884 · function

```
TConstArrayView<int32> Chaos::FClothingSimulationCloth::GetFaceIntMapByName(const FClothingSimulationSolver * Solver,const FString & Name) const
```

AST · строки 884–888

```
886 Объявляет — const int32 LODIndex = LODIndices.FindChecked(Solver);
887 Возвращает LODData.IsValidIndex(LODIndex) ? LODData[LODIndex]->FaceIntMaps.FindRef(Name) : TConstArrayView<int32>()
```

<a id="sym-111965"></a>

## Chaos::FClothingSimulationCloth::GetFaceIntMapByProperty

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 890 · function

```
TConstArrayView<int32> Chaos::FClothingSimulationCloth::GetFaceIntMapByProperty(const FClothingSimulationSolver * Solver,const FName & Property) const
```

AST · строки 890–895

```
892 Вызывает check(Config)
893 Объявляет — const FString PropertyString = Config->GetProperties(GetLODIndex(Solver)).GetStringValue(Property);
894 Возвращает GetFaceIntMapByName(Solver, PropertyString)
```

<a id="sym-111966"></a>

## Chaos::FClothingSimulationCloth::GetAllVertexSetNames

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 897 · function

```
TSet<FString> Chaos::FClothingSimulationCloth::GetAllVertexSetNames() const
```

AST · строки 897–907

```
899 Объявляет — TSet<FString> Names;
900 Перебор — for (const TUniquePtr<FLODData>& Data : LODData)
902   Объявляет — TSet<FString> LODNames;
903   Вызывает Data->VertexSets.GetKeys(LODNames)
904   Вызывает Names.Append(MoveTemp(LODNames))
906 Возвращает Names
```

<a id="sym-111967"></a>

## Chaos::FClothingSimulationCloth::GetVertexSetByName

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 909 · function

```
const TSet<int32> * Chaos::FClothingSimulationCloth::GetVertexSetByName(const FClothingSimulationSolver * Solver,const FString & Name) const
```

AST · строки 909–913

```
911 Объявляет — const int32 LODIndex = LODIndices.FindChecked(Solver);
912 Возвращает LODData.IsValidIndex(LODIndex) ? LODData[LODIndex]->VertexSets.FindRef(Name) : nullptr
```

<a id="sym-111968"></a>

## Chaos::FClothingSimulationCloth::GetVertexSetByProperty

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 915 · function

```
const TSet<int32> * Chaos::FClothingSimulationCloth::GetVertexSetByProperty(const FClothingSimulationSolver * Solver,const FName & Property) const
```

AST · строки 915–920

```
917 Вызывает check(Config)
918 Объявляет — const FString PropertyString = Config->GetProperties(GetLODIndex(Solver)).GetStringValue(Property);
919 Возвращает GetVertexSetByName(Solver, PropertyString)
```

<a id="sym-111969"></a>

## Chaos::FClothingSimulationCloth::GetTethers

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 922 · function

```
const TArray<TConstArrayView<TTuple<int32,int32,float>>> & Chaos::FClothingSimulationCloth::GetTethers(const FClothingSimulationSolver * Solver) const
```

Границы Ctags · строки 922–927

```
924 Объявляет — const int32 LODIndex = LODIndices.FindChecked(Solver);
925 Объявляет — static const TArray<TConstArrayView<TTuple<int32, int32, float>>> EmptyTethers;
926 Возвращает LODData.IsValidIndex(LODIndex) ? LODData[LODIndex]->Tethers : EmptyTethers
```

<a id="sym-111970"></a>

## Chaos::FClothingSimulationCloth::GetReferenceBoneIndex

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 929 · function

```
int32 Chaos::FClothingSimulationCloth::GetReferenceBoneIndex() const
```

AST · строки 929–932

```
931 Возвращает Mesh ? Mesh->GetReferenceBoneIndex() : INDEX_NONE
```

<a id="sym-111971"></a>

## Chaos::FClothingSimulationCloth::GetCurrentMorphTargetIndex

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 934 · function

```
int32 Chaos::FClothingSimulationCloth::GetCurrentMorphTargetIndex(const FClothingSimulationSolver * Solver) const
```

AST · строки 934–938

```
936 Объявляет — const int32 LODIndex = LODIndices.FindChecked(Solver);
937 Возвращает LODData.IsValidIndex(LODIndex) ? LODData[LODIndex]->ActiveMorphTarget : INDEX_NONE
```

<a id="sym-111972"></a>

## Chaos::FClothingSimulationCloth::GetCurrentMorphTargetWeight

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 940 · function

```
FRealSingle Chaos::FClothingSimulationCloth::GetCurrentMorphTargetWeight(const FClothingSimulationSolver * Solver) const
```

AST · строки 940–944

```
942 Объявляет — const int32 LODIndex = LODIndices.FindChecked(Solver);
943 Возвращает LODData.IsValidIndex(LODIndex) ? LODData[LODIndex]->ActiveMorphTargetWeight : 0.f
```

<a id="sym-111973"></a>

## Chaos::FClothingSimulationCloth::GetAllMorphTargetNames

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 946 · function

```
TSet<FString> Chaos::FClothingSimulationCloth::GetAllMorphTargetNames() const
```

AST · строки 946–954

```
948 Объявляет — TSet<FString> Names;
949 Цикл — for (int32 LODIndex = 0; LODIndex < LODData.Num(); ++LODIndex)
951   Вызывает Names.Append(Mesh->GetAllMorphTargetNames(LODIndex))
953 Возвращает Names
```

<a id="sym-111974"></a>

## Chaos::FClothingSimulationCloth::GetAllAccessoryMeshNames

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 956 · function

```
TSet<FName> Chaos::FClothingSimulationCloth::GetAllAccessoryMeshNames() const
```

AST · строки 956–964

```
958 Объявляет — TSet<FName> Names;
959 Цикл — for (int32 LODIndex = 0; LODIndex < LODData.Num(); ++LODIndex)
961   Вызывает Names.Append(Mesh->GetAllAccessoryMeshNames(LODIndex))
963 Возвращает Names
```

<a id="sym-111975"></a>

## Chaos::FClothingSimulationCloth::PreUpdate

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 966 · function

```
void Chaos::FClothingSimulationCloth::PreUpdate(FClothingSimulationSolver * Solver)
```

AST · строки 966–985

```
968 Вызывает check(Solver)
971 Если (!Mesh)
973   Завершает вызов без значения
978 Вызывает SCOPE_CYCLE_COUNTER(STAT_ClothUpdateCollisions)
980 Перебор — for (FClothingSimulationCollider* Collider : Colliders)
982   Вызывает Collider->PreUpdate(Solver, this)
```

<a id="sym-111976"></a>

## Chaos::FClothingSimulationCloth::Update

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 987 · function

```
void Chaos::FClothingSimulationCloth::Update(FClothingSimulationSolver * Solver)
```

AST · строки 987–1278

```
989 Вызывает check(Solver)
992 Если (!Mesh)
994   Завершает вызов без значения
998 Объявляет — int32& LODIndex = LODIndices.FindChecked(Solver);
1000 Объявляет — const int32 PrevLODIndex = LODIndex;
1001 Записывает в LODIndex значение bUseLODIndexOverride && LODData.IsValidIndex(LODIndexOverride) ? LODIndexOverride : Mesh->GetLODIndex()
1004 Объявляет — FRigidTransform3 OldReferenceSpaceTransform = ReferenceSpaceTransform;
1005 Записывает в ReferenceSpaceTransform значение Mesh->GetReferenceBoneTransform()
1006 Вызывает ReferenceSpaceTransform.SetScale3D(FVec3(1.f))
1010 Вызывает SCOPE_CYCLE_COUNTER(STAT_ClothUpdateCollisions)
1012 Перебор — for (FClothingSimulationCollider* Collider : Colliders)
1014   Вызывает Collider->Update(Solver, this)
1019 Объявляет — const int32 PrevParticleRangeId = GetParticleRangeId(Solver, PrevLODIndex);
1020 Объявляет — const int32 ParticleRangeId = GetParticleRangeId(Solver, LODIndex);
1021 Если (PrevParticleRangeId == INDEX_NONE && ParticleRangeId == INDEX_NONE)
1023   Завершает вызов без значения
1027 Вызывает check(Config)
1028 Объявляет — const Softs::FCollectionPropertyFacade* const ConfigProperties = LODIndex == INDEX_NONE ? nullptr : &Config->GetProperties(LODIndex);
1029 Объявляет — int32 CurrentLODMorphTargetIndex = INDEX_NONE;
1030 Объявляет — float CurrentLODMorphTargetWeight = 0.f;
1031 Если (LODIndex != INDEX_NONE)
1033   Вызывает LODData[LODIndex]->UpdateCachedProperties(*Mesh, LODIndex, *ConfigProperties)
1034   Записывает в CurrentLODMorphTargetIndex значение LODData[LODIndex]->ActiveMorphTarget
1035   Записывает в CurrentLODMorphTargetWeight значение LODData[LODIndex]->ActiveMorphTargetWeight
1036   Вызывает LODData[LODIndex]->UpdateAccessoryMeshes(Solver)
1039 Вызывает Mesh->Update(Solver, PrevLODIndex, LODIndex, PrevParticleRangeId, ParticleRangeId, CurrentLODMorphTargetIndex, CurrentLODMorphTargetWeight)
1042 Если (LODIndex != PrevLODIndex)
1044   Если (PrevLODIndex != INDEX_NONE)
1047     Вызывает LODData[PrevLODIndex]->Enable(Solver, false)
1049   Если (LODIndex != INDEX_NONE)
1052     Вызывает LODData[LODIndex]->Enable(Solver, true)
1053     Записывает в NumActiveKinematicParticles значение LODData[LODIndex]->NumKinematicParticles
1054     Записывает в NumActiveDynamicParticles значение LODData[LODIndex]->NumDynamicParticles
1057     Записывает в bNeedsReset значение bNeedsReset || ParticleRangeId == INDEX_NONE || PrevParticleRangeId == INDEX_NONE || !Mesh->WrapDeformLOD( PrevLODIndex, LODIndex, Solver->GetNormals(PrevParticleRangeId), Solver->GetParticlePandInvMs(PrevParticleRangeId), Solver->GetParticleVs(PrevParticleRangeId), Solver->GetParticlePandInvMs(ParticleRangeId), Solver->GetParticleXs(ParticleRangeId), Solver->GetParticleVs(ParticleRangeId))
1068     Если (!bNeedsReset)
1070       Вызывает LODData[LODIndex]->ResetAccessoryMeshes(Solver)
1073     Если (Solver->IsLegacySolver())
1076       Вызывает Solver->SetWindAndPressureGeometry(GroupId, GetTriangleMesh(Solver), *ConfigProperties, LODData[LODIndex]->WeightMaps)
1079   Иначе
1081     Записывает в NumActiveKinematicParticles значение 0
1082     Записывает в NumActiveDynamicParticles значение 0
1087 Если (LODIndex != INDEX_NONE && ParticleRangeId != INDEX_NONE)
1092   Объявляет — EChaosSoftsSimulationSpace VelocityScaleSpace = ClothingSimulationClothDefault::VelocityScaleSpace;
1093   Объявляет — FVec3f OutLinearVelocityScale;
1094   Объявляет — FRealSingle OutAngularVelocityScale;
1095   Объявляет — FRealSingle OutMaxVelocityScale;
1096   Объявляет — bool bDisableFictitiousForces = false;
1097   Объявляет — FVec3f MaxLinearVelocity(ClothingSimulationClothDefault::MaxVelocity);
1098   Объявляет — FVec3f MaxLinearAcceleration(ClothingSimulationClothDefault::MaxAcceleration);
1099   Объявляет — FRealSingle MaxAngularVelocity = ClothingSimulationClothDefault::MaxVelocity;
1100   Объявляет — FRealSingle MaxAngularAcceleration = ClothingSimulationClothDefault::MaxAcceleration;
1101   Если (bNeedsReset)
1104     Записывает в OldReferenceSpaceTransform значение ReferenceSpaceTransform
1105     Записывает в OutLinearVelocityScale значение FVec3f(1.f)
1106     Записывает в OutAngularVelocityScale значение 1.f
1107     Записывает в OutMaxVelocityScale значение 1.f
1108     Записывает в AppliedReferenceSpaceAngularVelocity значение FVec3(0.)
1109     Записывает в AppliedReferenceSpaceVelocity значение FVec3(0.)
1110     Записывает в bDisableFictitiousForces значение true
1113     Вызывает LODData[LODIndex]->ResetStartPose(Solver)
1114     Перебор — for (FClothingSimulationCollider* Collider : Colliders)
1116       Вызывает Collider->ResetStartPose(Solver, this)
1119     Вызывает UE_LOGF(LogChaosCloth, Verbose, "Cloth in group Id %d Needs reset.", GroupId)
1121   Иначе
1121     Если (bNeedsTeleport)
1124       Записывает в OutLinearVelocityScale значение FVec3f(0.f)
1125       Записывает в OutAngularVelocityScale значение 0.f
1126       Записывает в OutMaxVelocityScale значение 1.f
1127       Записывает в AppliedReferenceSpaceAngularVelocity значение FVec3(0.)
1128       Записывает в AppliedReferenceSpaceVelocity значение FVec3(0.)
1129       Записывает в bDisableFictitiousForces значение true
1130       Вызывает UE_LOGF(LogChaosCloth, Verbose, "Cloth in group Id %d Needs teleport.", GroupId)
1132     Иначе
1135       Записывает в VelocityScaleSpace значение (EChaosSoftsSimulationSpace)GetVelocityScaleSpace(*ConfigProperties, (int32)ClothingSimulationClothDefault::VelocityScaleSpace)
1136       Записывает в OutLinearVelocityScale значение GetLinearVelocityScale(*ConfigProperties, FVector3f(ClothingSimulationClothDefault::VelocityScale))
1137       Записывает в OutAngularVelocityScale значение GetAngularVelocityScale(*ConfigProperties, ClothingSimulationClothDefault::VelocityScale)
1138       Записывает в OutMaxVelocityScale значение GetMaxVelocityScale(*ConfigProperties, ClothingSimulationClothDefault::MaxVelocityScale)
1139       Записывает в MaxLinearVelocity значение GetMaxLinearVelocity(*ConfigProperties, MaxLinearVelocity)
1140       Записывает в MaxLinearAcceleration значение GetMaxLinearAcceleration(*ConfigProperties, MaxLinearAcceleration)
1141       Записывает в MaxAngularVelocity значение GetMaxAngularVelocity(*ConfigProperties, MaxAngularVelocity)
1142       Записывает в MaxAngularAcceleration значение GetMaxAngularAcceleration(*ConfigProperties, MaxAngularAcceleration)
1145       Объявляет — using namespace ClothingSimulationClothConsoleVariables;
1146       Записывает в MaxLinearVelocity значение (GlobalMaxLinearVelocity > 0.f) ? MaxLinearVelocity.ComponentwiseMin(FVec3f(GlobalMaxLinearVelocity)) : MaxLinearVelocity
1147       Записывает в MaxLinearAcceleration значение (GlobalMaxLinearAcceleration > 0.f) ? MaxLinearAcceleration.ComponentwiseMin(FVec3f(GlobalMaxLinearAcceleration)) : MaxLinearAcceleration
1148       Записывает в MaxAngularVelocity значение (GlobalMaxAngularVelocity > 0.f) ? FMath::Min(MaxAngularVelocity, (FRealSingle)GlobalMaxAngularVelocity) : MaxAngularVelocity
1149       Записывает в MaxAngularAcceleration значение (GlobalMaxAngularAcceleration > 0.f) ? FMath::Min(MaxAngularAcceleration, (FRealSingle)GlobalMaxAngularAcceleration) : MaxAngularAcceleration
1151   Операция — using EFictitiousForcesModel = FClothingSimulationSolver::EFictitiousForcesModel;
1152   Объявляет — const EFictitiousForcesModel FictitiousForcesModel = bDisableFictitiousForces ? EFictitiousForcesModel::None : (EFictitiousForcesModel)GetFictitiousForcesModel(*ConfigProperties, (int32)EFictitiousForcesModel::Legacy);
1157   Объявляет — const FRealSingle FictitiousAngularScale = GetFictitiousAngularScale(*ConfigProperties, ClothingSimulationClothDefault::FictitiousAngularScale);
1158   Вызывает Solver->SetReferenceVelocityScale( GroupId, OldReferenceSpaceTransform, ReferenceSpaceTransform, AppliedReferenceSpaceVelocity, AppliedReferenceSpaceAngularVelocity, VelocityScaleSpace, OutLinearVelocityScale, MaxLinearVelocity, MaxLinearAcceleration, OutAngularVelocityScale, MaxAngularVelocity, MaxAngularAcceleration, FictitiousAngularScale, OutMaxVelocityScale, FictitiousForcesModel)
1175   Если (bNeedsReset || bNeedsTeleport)
1178     Записывает в AppliedReferenceSpaceAngularVelocity значение FVec3(0.)
1179     Записывает в AppliedReferenceSpaceVelocity значение FVec3(0.)
1181   Если (!Solver->IsLegacySolver())
1183     Вызывает Solver->SetProperties(ParticleRangeId, *ConfigProperties, LODData[LODIndex]->WeightMaps)
1185   Иначе
1191     Вызывает Solver->SetGravity(GroupId, GetGravity(Solver))
1194     Объявляет — const bool bUsePointBasedWindModel = GetUsePointBasedWindModel(*ConfigProperties, false);
1195     Вызывает Solver->AddExternalForces(GroupId, bUsePointBasedWindModel)
1197     Объявляет — const bool bPointBasedWindDisablesAccurateWind = ClothingSimulationClothConsoleVariables::CVarLegacyDisablesAccurateWind.GetValueOnAnyThread();
1198     Объявляет — const bool bEnableAerodynamics = !(bUsePointBasedWindModel && bPointBasedWindDisablesAccurateWind);
1199     Вызывает Solver->SetWindAndPressureProperties(GroupId, *ConfigProperties, LODData[LODIndex]->WeightMaps, bEnableAerodynamics)
1201     Объявляет — constexpr float WorldScale = 100.f;
1202     Объявляет — const FVec3f WindVelocity = Softs::FVelocityAndPressureField::GetWindVelocity(*ConfigProperties, FVector3f(0.f)) * WorldScale;
1203     Вызывает Solver->SetWindVelocity(GroupId, WindVelocity + Solver->GetWindVelocity())
1206     Объявляет — const FReal LocalSpaceScale = Solver->GetLocalSpaceScale();
1207     Вызывает check(LocalSpaceScale > UE_SMALL_NUMBER)
1208     Объявляет — const FReal LocalSpaceScaleInv = 1. / LocalSpaceScale;
1209     Объявляет — const Softs::FSolverReal MeshScale = Mesh->GetScale() * LocalSpaceScaleInv;
1211     Объявляет — const FRealSingle DampingCoefficient = GetDampingCoefficient(*ConfigProperties, ClothingSimulationClothDefault::DampingCoefficient);
1212     Объявляет — const FRealSingle LocalDampingCoefficient = GetLocalDampingCoefficient(*ConfigProperties, ClothingSimulationClothDefault::LocalDampingCoefficient);
1213     Объявляет — const FRealSingle CollisionThickness = GetCollisionThickness(*ConfigProperties, ClothingSimulationClothDefault::CollisionThickness);
1214     Объявляет — const FRealSingle FrictionCoefficient = GetFrictionCoefficient(*ConfigProperties, ClothingSimulationClothDefault::FrictionCoefficient);
1215     Вызывает Solver->SetProperties(GroupId, DampingCoefficient, LocalDampingCoefficient, CollisionThickness * MeshScale, FrictionCoefficient)
1218     Объявляет — const bool bUseCCD = GetUseCCD(*ConfigProperties, false);
1219     Вызывает Solver->SetUseCCD(GroupId, bUseCCD)
1223   Если (!Config->IsLegacySingleLOD())
1225     Вызывает LODData[LODIndex]->Update(Solver, this)
1230 Если (Config->IsLegacySingleLOD())
1232   Перебор — for (TUniquePtr<FLODData>& LODDatum : LODData)
1234     Вызывает LODDatum->Update(Solver, this)
1238 Если (bResetRestLengthsFromMorphTarget)
1240   Вызывает check(!Solver->IsLegacySolver())
1241   Цикл — for (int32 Index = 0; Index < LODData.Num(); ++Index)
1243     Объявляет — const int32 CurrParticleRangeId = GetParticleRangeId(Solver, Index);
1244     Объявляет — TArray<Softs::FSolverVec3> RestLengthPositions(Mesh->GetPositions(Index));
1245     Объявляет — TArray<Softs::FSolverVec3> RestLengthNormals(Mesh->GetNormals(Index));
1246     Объявляет — const int32 MorphTargetIndex = Mesh->FindMorphTargetByName(Index, ResetRestLengthsMorphTargetName);
1247     Если (MorphTargetIndex != INDEX_NONE)
1249       Вызывает Mesh->ApplyMorphTarget(Index, MorphTargetIndex, 1.f, RestLengthPositions, RestLengthNormals)
1251     Объявляет — FClothConstraints& ClothConstraints = Solver->GetClothConstraints(CurrParticleRangeId);
1252     Вызывает ClothConstraints.ResetRestLengths(RestLengthPositions, Config->GetProperties(Index), LODData[Index]->WeightMaps)
1257 Ветка препроцессора — #if CHAOS_DEBUG_DRAW
1258   Если (bNeedsReset)
1260     Записывает в TimeSinceLastReset значение 0.f
1261     Записывает в TimeSinceLastTeleport значение 0.f
1263   Иначе
1263     Если (bNeedsTeleport)
1265       Обновляет TimeSinceLastReset операцией += с Solver->GetDeltaTime()
1266       Записывает в TimeSinceLastTeleport значение 0.f
1268     Иначе
1270       Обновляет TimeSinceLastReset операцией += с Solver->GetDeltaTime()
1271       Обновляет TimeSinceLastTeleport операцией += с Solver->GetDeltaTime()
1275 Записывает в bNeedsTeleport значение false
1276 Записывает в bNeedsReset значение false
1277 Записывает в bResetRestLengthsFromMorphTarget значение false
```

<a id="sym-111977"></a>

## Chaos::FClothingSimulationCloth::PostUpdate

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 1280 · function

```
void Chaos::FClothingSimulationCloth::PostUpdate(FClothingSimulationSolver * Solver)
```

AST · строки 1280–1290

```
1282 Вызывает check(Solver)
1284 Объявляет — const int32 LODIndex = LODIndices.FindChecked(Solver);
1285 Если (LODIndex != INDEX_NONE)
1288   Вызывает LODData[LODIndex]->UpdateNormals(Solver)
```

<a id="sym-111978"></a>

## Chaos::FClothingSimulationCloth::UpdateFromCache

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 1292 · function

```
void Chaos::FClothingSimulationCloth::UpdateFromCache(const FClothingSimulationCacheData & CacheData)
```

AST · строки 1292–1299

```
1294 Если (const FTransform* CachedReferenceSpaceTransform = CacheData.CachedReferenceSpaceTransforms.Find(GetGroupId()))
1296   Записывает в ReferenceSpaceTransform значение *CachedReferenceSpaceTransform
1297   Вызывает ReferenceSpaceTransform.SetScale3D(FVec3(1.f))
```

<a id="sym-111979"></a>

## Chaos::FClothingSimulationCloth::ApplyPreSimulationTransforms

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 1301 · function

```
void Chaos::FClothingSimulationCloth::ApplyPreSimulationTransforms(FClothingSimulationSolver * Solver,const Softs::FSolverVec3 & DeltaLocalSpaceLocation,const Softs::FSolverRigidTransform3 & GroupSpaceTransform,const Softs::FSolverReal DeltaTime)
```

AST · строки 1301–1308

```
1303 Объявляет — const int32 LODIndex = LODIndices.FindChecked(Solver);
1304 Если (LODIndex != INDEX_NONE)
1306   Вызывает LODData[LODIndex]->ApplyPreSimulationTransformsToAccessoryMeshes(Solver, DeltaLocalSpaceLocation, GroupSpaceTransform, DeltaTime)
```

<a id="sym-111980"></a>

## Chaos::FClothingSimulationCloth::PreSubstep

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 1310 · function

```
void Chaos::FClothingSimulationCloth::PreSubstep(FClothingSimulationSolver * Solver,const Softs::FSolverReal InterpolationAlpha)
```

AST · строки 1310–1317

```
1312 Объявляет — const int32 LODIndex = LODIndices.FindChecked(Solver);
1313 Если (LODIndex != INDEX_NONE)
1315   Вызывает LODData[LODIndex]->PreSubstepAccessoryMeshes(Solver, InterpolationAlpha)
```

<a id="sym-111981"></a>

## Chaos::FClothingSimulationCloth::GetAnimationPositions

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 1319 · function

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationCloth::GetAnimationPositions(const FClothingSimulationSolver * Solver) const
```

AST · строки 1319–1325

```
1321 Вызывает check(Solver)
1322 Объявляет — const int32 LODIndex = LODIndices.FindChecked(Solver);
1323 Вызывает check(GetParticleRangeId(Solver, LODIndex) != INDEX_NONE)
1324 Возвращает TConstArrayView<Softs::FSolverVec3>(Solver->GetAnimationPositions(GetParticleRangeId(Solver, LODIndex)), GetNumParticles(LODIndex))
```

<a id="sym-111982"></a>

## Chaos::FClothingSimulationCloth::GetOldAnimationPositions

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 1327 · function

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationCloth::GetOldAnimationPositions(const FClothingSimulationSolver * Solver) const
```

AST · строки 1327–1333

```
1329 Вызывает check(Solver)
1330 Объявляет — const int32 LODIndex = LODIndices.FindChecked(Solver);
1331 Вызывает check(GetParticleRangeId(Solver, LODIndex) != INDEX_NONE)
1332 Возвращает TConstArrayView<Softs::FSolverVec3>(Solver->GetOldAnimationPositions(GetParticleRangeId(Solver, LODIndex)), GetNumParticles(LODIndex))
```

<a id="sym-111983"></a>

## Chaos::FClothingSimulationCloth::GetAnimationVelocities

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 1335 · function

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationCloth::GetAnimationVelocities(const FClothingSimulationSolver * Solver) const
```

AST · строки 1335–1341

```
1337 Вызывает check(Solver)
1338 Объявляет — const int32 LODIndex = LODIndices.FindChecked(Solver);
1339 Вызывает check(GetParticleRangeId(Solver, LODIndex) != INDEX_NONE)
1340 Возвращает TConstArrayView<Softs::FSolverVec3>(Solver->GetAnimationVelocities(GetParticleRangeId(Solver, LODIndex)), GetNumParticles(LODIndex))
```

<a id="sym-111984"></a>

## Chaos::FClothingSimulationCloth::GetAnimationNormals

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 1343 · function

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationCloth::GetAnimationNormals(const FClothingSimulationSolver * Solver) const
```

AST · строки 1343–1349

```
1345 Вызывает check(Solver)
1346 Объявляет — const int32 LODIndex = LODIndices.FindChecked(Solver);
1347 Вызывает check(GetParticleRangeId(Solver, LODIndex) != INDEX_NONE)
1348 Возвращает TConstArrayView<Softs::FSolverVec3>(Solver->GetAnimationNormals(GetParticleRangeId(Solver, LODIndex)), GetNumParticles(LODIndex))
```

<a id="sym-111985"></a>

## Chaos::FClothingSimulationCloth::AccessoryMeshExists

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 1351 · function

```
bool Chaos::FClothingSimulationCloth::AccessoryMeshExists(const FClothingSimulationSolver * Solver,const FName & AccessoryMeshName) const
```

AST · строки 1351–1361

```
1353 Вызывает check(Solver)
1354 Объявляет — const int32 LODIndex = LODIndices.FindChecked(Solver);
1355 Если (LODData.IsValidIndex(LODIndex))
1357   Объявляет — const FLODData::FSolverData& SolverDatum = LODData[LODIndex]->SolverData.FindChecked(Solver);
1358   Возвращает SolverDatum.AccessoryMeshData.Find(AccessoryMeshName) != nullptr
1360 Возвращает false
```

<a id="sym-111986"></a>

## Chaos::FClothingSimulationCloth::GetAccessoryMeshPositions

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 1363 · function

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationCloth::GetAccessoryMeshPositions(const FClothingSimulationSolver * Solver,const FName & AccessoryMeshName) const
```

AST · строки 1363–1376

```
1365 Вызывает check(Solver)
1366 Объявляет — const int32 LODIndex = LODIndices.FindChecked(Solver);
1367 Если (LODData.IsValidIndex(LODIndex))
1369   Объявляет — const FLODData::FSolverData& SolverDatum = LODData[LODIndex]->SolverData.FindChecked(Solver);
1370   Если (const FClothingAccessoryMeshData* const AccessoryMesh = SolverDatum.AccessoryMeshData.Find(AccessoryMeshName))
1372     Возвращает TConstArrayView<Softs::FSolverVec3>(AccessoryMesh->GetAnimationPositions())
1375 Возвращает TConstArrayView<Softs::FSolverVec3>()
```

<a id="sym-111987"></a>

## Chaos::FClothingSimulationCloth::GetOldAccessoryMeshPositions

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 1378 · function

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationCloth::GetOldAccessoryMeshPositions(const FClothingSimulationSolver * Solver,const FName & AccessoryMeshName) const
```

AST · строки 1378–1391

```
1380 Вызывает check(Solver)
1381 Объявляет — const int32 LODIndex = LODIndices.FindChecked(Solver);
1382 Если (LODData.IsValidIndex(LODIndex))
1384   Объявляет — const FLODData::FSolverData& SolverDatum = LODData[LODIndex]->SolverData.FindChecked(Solver);
1385   Если (const FClothingAccessoryMeshData* const AccessoryMesh = SolverDatum.AccessoryMeshData.Find(AccessoryMeshName))
1387     Возвращает TConstArrayView<Softs::FSolverVec3>(AccessoryMesh->GetOldAnimationPositions())
1390 Возвращает TConstArrayView<Softs::FSolverVec3>()
```

<a id="sym-111988"></a>

## Chaos::FClothingSimulationCloth::GetAccessoryMeshNormals

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 1393 · function

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationCloth::GetAccessoryMeshNormals(const FClothingSimulationSolver * Solver,const FName & AccessoryMeshName) const
```

AST · строки 1393–1406

```
1395 Вызывает check(Solver)
1396 Объявляет — const int32 LODIndex = LODIndices.FindChecked(Solver);
1397 Если (LODData.IsValidIndex(LODIndex))
1399   Объявляет — const FLODData::FSolverData& SolverDatum = LODData[LODIndex]->SolverData.FindChecked(Solver);
1400   Если (const FClothingAccessoryMeshData* const AccessoryMesh = SolverDatum.AccessoryMeshData.Find(AccessoryMeshName))
1402     Возвращает TConstArrayView<Softs::FSolverVec3>(AccessoryMesh->GetAnimationNormals())
1405 Возвращает TConstArrayView<Softs::FSolverVec3>()
```

<a id="sym-111989"></a>

## Chaos::FClothingSimulationCloth::GetAccessoryMeshVelocities

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 1408 · function

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationCloth::GetAccessoryMeshVelocities(const FClothingSimulationSolver * Solver,const FName & AccessoryMeshName) const
```

AST · строки 1408–1421

```
1410 Вызывает check(Solver)
1411 Объявляет — const int32 LODIndex = LODIndices.FindChecked(Solver);
1412 Если (LODData.IsValidIndex(LODIndex))
1414   Объявляет — const FLODData::FSolverData& SolverDatum = LODData[LODIndex]->SolverData.FindChecked(Solver);
1415   Если (const FClothingAccessoryMeshData* const AccessoryMesh = SolverDatum.AccessoryMeshData.Find(AccessoryMeshName))
1417     Возвращает TConstArrayView<Softs::FSolverVec3>(AccessoryMesh->GetAnimationVelocities())
1420 Возвращает TConstArrayView<Softs::FSolverVec3>()
```

<a id="sym-111990"></a>

## Chaos::FClothingSimulationCloth::GetParticlePositions

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 1423 · function

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationCloth::GetParticlePositions(const FClothingSimulationSolver * Solver) const
```

AST · строки 1423–1429

```
1425 Вызывает check(Solver)
1426 Объявляет — const int32 LODIndex = LODIndices.FindChecked(Solver);
1427 Вызывает check(GetParticleRangeId(Solver, LODIndex) != INDEX_NONE)
1428 Возвращает TConstArrayView<Softs::FSolverVec3>(Solver->GetParticleXs(GetParticleRangeId(Solver, LODIndex)), GetNumParticles(LODIndex))
```

<a id="sym-111991"></a>

## Chaos::FClothingSimulationCloth::GetParticleNormals

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 1431 · function

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationCloth::GetParticleNormals(const FClothingSimulationSolver * Solver) const
```

AST · строки 1431–1437

```
1433 Вызывает check(Solver)
1434 Объявляет — const int32 LODIndex = LODIndices.FindChecked(Solver);
1435 Вызывает check(GetParticleRangeId(Solver, LODIndex) != INDEX_NONE)
1436 Возвращает TConstArrayView<Softs::FSolverVec3>(Solver->GetNormals(GetParticleRangeId(Solver, LODIndex)), GetNumParticles(LODIndex))
```

<a id="sym-111992"></a>

## Chaos::FClothingSimulationCloth::GetParticleVelocities

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 1439 · function

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationCloth::GetParticleVelocities(const FClothingSimulationSolver * Solver) const
```

AST · строки 1439–1445

```
1441 Вызывает check(Solver)
1442 Объявляет — const int32 LODIndex = LODIndices.FindChecked(Solver);
1443 Вызывает check(GetParticleRangeId(Solver, LODIndex) != INDEX_NONE)
1444 Возвращает TConstArrayView<Softs::FSolverVec3>(Solver->GetParticleVs(GetParticleRangeId(Solver, LODIndex)), GetNumParticles(LODIndex))
```

<a id="sym-111993"></a>

## Chaos::FClothingSimulationCloth::GetParticleInvMasses

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCloth.cpp, строка 1447 · function

```
TConstArrayView<Softs::FSolverReal> Chaos::FClothingSimulationCloth::GetParticleInvMasses(const FClothingSimulationSolver * Solver) const
```

AST · строки 1447–1453

```
1449 Вызывает check(Solver)
1450 Объявляет — const int32 LODIndex = LODIndices.FindChecked(Solver);
1451 Вызывает check(GetParticleRangeId(Solver, LODIndex) != INDEX_NONE)
1452 Возвращает TConstArrayView<Softs::FSolverReal>(Solver->GetParticleInvMasses(GetParticleRangeId(Solver, LODIndex)), GetNumParticles(LODIndex))
```

<a id="sym-111994"></a>

## Chaos::FClothingSimulationCollider::FLODData::FLODData

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCollider.cpp, строка 44 · function

```
Chaos::FClothingSimulationCollider::FLODData::FLODData()
```

AST · строки 44–44

```
44 Инициализирует — : NumGeometries(0)
44 Пустое тело функции.
```

<a id="sym-111995"></a>

## Chaos::FClothingSimulationCollider::FLODData::Add

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCollider.cpp, строка 46 · prototype

```
void Chaos::FClothingSimulationCollider::FLODData::Add(FClothingSimulationSolver * Solver,FClothingSimulationCloth * Cloth,const FClothCollisionData & InClothCollisionData,const FClothCollisionDataExtended & InClothCollisionDataExtended,const FReal InScale=1.f,const TArray<int32> & UsedBoneIndices=TArray<int32> (),const TArray<int32> & UsedSubBoneIndices=TArray<int32> ())
```

[Разбор связанной реализации](symbols-0113.md#sym-112001)

<a id="sym-111996"></a>

## Chaos::FClothingSimulationCollider::FLODData::Remove

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCollider.cpp, строка 55 · prototype

```
void Chaos::FClothingSimulationCollider::FLODData::Remove(FClothingSimulationSolver * Solver,FClothingSimulationCloth * Cloth)
```

[Разбор связанной реализации](symbols-0113.md#sym-112002)

<a id="sym-111997"></a>

## Chaos::FClothingSimulationCollider::FLODData::Update

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCollider.cpp, строка 57 · prototype

```
void Chaos::FClothingSimulationCollider::FLODData::Update(FClothingSimulationSolver * Solver,FClothingSimulationCloth * Cloth,const FTransform & ComponentTransform,const TArray<FTransform> & BoneTransforms)
```

[Разбор связанной реализации](symbols-0113.md#sym-112003)

<a id="sym-111998"></a>

## Chaos::FClothingSimulationCollider::FLODData::Enable

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCollider.cpp, строка 59 · prototype

```
void Chaos::FClothingSimulationCollider::FLODData::Enable(FClothingSimulationSolver * Solver,FClothingSimulationCloth * Cloth,bool bEnable)
```

[Разбор связанной реализации](symbols-0113.md#sym-112004)

<a id="sym-111999"></a>

## Chaos::FClothingSimulationCollider::FLODData::ResetStartPose

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCollider.cpp, строка 61 · prototype

```
void Chaos::FClothingSimulationCollider::FLODData::ResetStartPose(FClothingSimulationSolver * Solver,FClothingSimulationCloth * Cloth)
```

[Разбор связанной реализации](symbols-0113.md#sym-112005)

<a id="sym-112000"></a>

## Chaos::FClothingSimulationCollider::FLODData::GetMappedBoneIndex

Plugins/ChaosCloth/Source/ChaosCloth/Private/ChaosCloth/ChaosClothingSimulationCollider.cpp, строка 63 · function

```
int32 Chaos::FClothingSimulationCollider::FLODData::GetMappedBoneIndex(const TArray<int32> & UsedBoneIndices,int32 BoneIndex)
```

AST · строки 63–66

```
65 Возвращает UsedBoneIndices.IsValidIndex(BoneIndex) ? UsedBoneIndices[BoneIndex] : INDEX_NONE
```

