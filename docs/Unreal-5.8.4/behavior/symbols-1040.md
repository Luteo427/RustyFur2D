# Записи 1039001–1040000

[По модулям](README.md) · [Предыдущий том](symbols-1039.md) · [Следующий том](symbols-1041.md)

<a id="sym-1039001"></a>

## SGraphEditorImpl::GetBoundsForNode

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 342 · prototype

```
bool SGraphEditorImpl::GetBoundsForNode(const UEdGraphNode * InNode,class FSlateRect & Rect,float Padding) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038884)

<a id="sym-1039002"></a>

## SGraphEditorImpl::NotifyGraphChanged

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 343 · prototype

```
void SGraphEditorImpl::NotifyGraphChanged()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038855)

<a id="sym-1039003"></a>

## SGraphEditorImpl::GetTitleBar

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 344 · prototype

```
TSharedPtr<SWidget> SGraphEditorImpl::GetTitleBar() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038923)

<a id="sym-1039004"></a>

## SGraphEditorImpl::SetViewLocation

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 345 · prototype

```
void SGraphEditorImpl::SetViewLocation(const FVector2f & Location,float ZoomAmount,const FGuid & BookmarkId=FGuid ())
```

[Разбор связанной реализации](symbols-1039.md#sym-1038924)

<a id="sym-1039005"></a>

## SGraphEditorImpl::GetViewLocation

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 346 · prototype

```
void SGraphEditorImpl::GetViewLocation(FVector2f & Location,float & ZoomAmount)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038925)

<a id="sym-1039006"></a>

## SGraphEditorImpl::GetViewBookmark

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 347 · prototype

```
void SGraphEditorImpl::GetViewBookmark(FGuid & BookmarkId)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038926)

<a id="sym-1039007"></a>

## SGraphEditorImpl::LockToGraphEditor

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 348 · prototype

```
void SGraphEditorImpl::LockToGraphEditor(TWeakPtr<SGraphEditor> Other)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038927)

<a id="sym-1039008"></a>

## SGraphEditorImpl::UnlockFromGraphEditor

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 349 · prototype

```
void SGraphEditorImpl::UnlockFromGraphEditor(TWeakPtr<SGraphEditor> Other)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038928)

<a id="sym-1039009"></a>

## SGraphEditorImpl::AddNotification

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 350 · prototype

```
void SGraphEditorImpl::AddNotification(FNotificationInfo & Info,bool bSuccess)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038929)

<a id="sym-1039010"></a>

## SGraphEditorImpl::AddNotification

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 351 · prototype

```
TSharedPtr<SNotificationItem> SGraphEditorImpl::AddNotification(FNotificationInfo & Info)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038930)

<a id="sym-1039011"></a>

## SGraphEditorImpl::SetPinVisibility

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 352 · prototype

```
void SGraphEditorImpl::SetPinVisibility(SGraphEditor::EPinVisibility Visibility)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038933)

<a id="sym-1039012"></a>

## SGraphEditorImpl::RegisterActiveTimer

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 353 · prototype

```
TSharedRef<FActiveTimerHandle> SGraphEditorImpl::RegisterActiveTimer(float TickPeriod,FWidgetActiveTimerDelegate TickFunction)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038934)

<a id="sym-1039013"></a>

## SGraphEditorImpl::StraightenConnections

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 354 · prototype

```
void SGraphEditorImpl::StraightenConnections()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038885)

<a id="sym-1039014"></a>

## SGraphEditorImpl::StraightenConnections

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 355 · prototype

```
void SGraphEditorImpl::StraightenConnections(UEdGraphPin * SourcePin,UEdGraphPin * PinToAlign) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038886)

<a id="sym-1039015"></a>

## SGraphEditorImpl::RefreshNode

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 356 · prototype

```
void SGraphEditorImpl::RefreshNode(UEdGraphNode & Node)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038887)

<a id="sym-1039016"></a>

## SGraphEditorImpl::CaptureKeyboard

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 357 · prototype

```
void SGraphEditorImpl::CaptureKeyboard()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038941)

<a id="sym-1039017"></a>

## SGraphEditorImpl::SetNodeFactory

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 358 · prototype

```
void SGraphEditorImpl::SetNodeFactory(const TSharedRef<class FGraphNodeFactory> & NewNodeFactory)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038942)

<a id="sym-1039018"></a>

## SGraphEditorImpl::OnAlignTop

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 359 · prototype

```
void SGraphEditorImpl::OnAlignTop()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038943)

<a id="sym-1039019"></a>

## SGraphEditorImpl::OnAlignMiddle

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 360 · prototype

```
void SGraphEditorImpl::OnAlignMiddle()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038944)

<a id="sym-1039020"></a>

## SGraphEditorImpl::OnAlignBottom

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 361 · prototype

```
void SGraphEditorImpl::OnAlignBottom()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038945)

<a id="sym-1039021"></a>

## SGraphEditorImpl::OnAlignLeft

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 362 · prototype

```
void SGraphEditorImpl::OnAlignLeft()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038946)

<a id="sym-1039022"></a>

## SGraphEditorImpl::OnAlignCenter

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 363 · prototype

```
void SGraphEditorImpl::OnAlignCenter()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038947)

<a id="sym-1039023"></a>

## SGraphEditorImpl::OnAlignRight

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 364 · prototype

```
void SGraphEditorImpl::OnAlignRight()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038948)

<a id="sym-1039024"></a>

## SGraphEditorImpl::OnStraightenConnections

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 366 · prototype

```
void SGraphEditorImpl::OnStraightenConnections()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038949)

<a id="sym-1039025"></a>

## SGraphEditorImpl::OnDistributeNodesH

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 368 · prototype

```
void SGraphEditorImpl::OnDistributeNodesH()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038952)

<a id="sym-1039026"></a>

## SGraphEditorImpl::OnDistributeNodesV

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 369 · prototype

```
void SGraphEditorImpl::OnDistributeNodesV()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038953)

<a id="sym-1039027"></a>

## SGraphEditorImpl::OnStackNodesH

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 371 · prototype

```
void SGraphEditorImpl::OnStackNodesH()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038956)

<a id="sym-1039028"></a>

## SGraphEditorImpl::OnStackNodesV

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 372 · prototype

```
void SGraphEditorImpl::OnStackNodesV()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038957)

<a id="sym-1039029"></a>

## SGraphEditorImpl::GetNumberOfSelectedNodes

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 374 · prototype

```
int32 SGraphEditorImpl::GetNumberOfSelectedNodes() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038958)

<a id="sym-1039030"></a>

## SGraphEditorImpl::GetSingleSelectedNode

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 376 · prototype

```
UEdGraphNode * SGraphEditorImpl::GetSingleSelectedNode() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038959)

<a id="sym-1039031"></a>

## SGraphEditorImpl::GetGraphPanel

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 378 · prototype

```
SGraphPanel * SGraphEditorImpl::GetGraphPanel() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038960)

<a id="sym-1039032"></a>

## SGraphEditorImpl::SetOnTick

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 380 · prototype

```
void SGraphEditorImpl::SetOnTick(FOnGraphEditorTickDelegate InOnTickDelegate)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038961)

<a id="sym-1039033"></a>

## SGraphEditorImpl::CanReconstructNodes

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 387 · prototype

```
bool SGraphEditorImpl::CanReconstructNodes() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038912)

Комментарий исходника

```

COMMAND HANDLING
```

<a id="sym-1039034"></a>

## SGraphEditorImpl::CanBreakNodeLinks

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 388 · prototype

```
bool SGraphEditorImpl::CanBreakNodeLinks() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038913)

<a id="sym-1039035"></a>

## SGraphEditorImpl::CanSummonCreateNodeMenu

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 389 · prototype

```
bool SGraphEditorImpl::CanSummonCreateNodeMenu() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038914)

<a id="sym-1039036"></a>

## SGraphEditorImpl::ReconstructNodes

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 391 · prototype

```
void SGraphEditorImpl::ReconstructNodes()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038915)

<a id="sym-1039037"></a>

## SGraphEditorImpl::BreakNodeLinks

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 392 · prototype

```
void SGraphEditorImpl::BreakNodeLinks()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038916)

<a id="sym-1039038"></a>

## SGraphEditorImpl::SummonCreateNodeMenu

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 394 · prototype

```
void SGraphEditorImpl::SummonCreateNodeMenu()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038917)

<a id="sym-1039039"></a>

## SGraphEditorImpl::OnGraphChanged

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 397 · prototype

```
void SGraphEditorImpl::OnGraphChanged(const FEdGraphEditAction & InAction)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038856)

Комментарий исходника

```
SGraphEditor interface
```

<a id="sym-1039040"></a>

## SGraphEditorImpl::GetZoomText

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 401 · prototype

```
FText SGraphEditorImpl::GetZoomText() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038918)

<a id="sym-1039041"></a>

## SGraphEditorImpl::GetZoomTextColorAndOpacity

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 403 · prototype

```
FSlateColor SGraphEditorImpl::GetZoomTextColorAndOpacity() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038919)

<a id="sym-1039042"></a>

## SGraphEditorImpl::IsGraphEditable

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 405 · prototype

```
bool SGraphEditorImpl::IsGraphEditable() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038920)

<a id="sym-1039043"></a>

## SGraphEditorImpl::DisplayGraphAsReadOnly

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 408 · prototype

```
bool SGraphEditorImpl::DisplayGraphAsReadOnly() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038921)

Комментарий исходника

```
Helper function to decide whether to display the graph in a read-only state
```

<a id="sym-1039044"></a>

## SGraphEditorImpl::IsLocked

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 410 · prototype

```
bool SGraphEditorImpl::IsLocked() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038922)

<a id="sym-1039045"></a>

## SGraphEditorImpl::RegisterContextMenu

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 412 · prototype

```
void SGraphEditorImpl::RegisterContextMenu(const class UEdGraphSchema * Schema,struct FToolMenuContext & MenuContext) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038903)

<a id="sym-1039046"></a>

## SGraphEditorImpl::GenerateContextMenu

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 413 · prototype

```
class:UToolMenu * SGraphEditorImpl::GenerateContextMenu(const class UEdGraphSchema * Schema,struct FToolMenuContext & MenuContext) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038909)

<a id="sym-1039047"></a>

## SGraphEditorImpl::GetNodeParentContextMenuName

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 415 · prototype

```
FName SGraphEditorImpl::GetNodeParentContextMenuName(UClass * InClass)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038901)

<a id="sym-1039048"></a>

## SGraphEditorImpl::GetNodeContextMenuName

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 416 · prototype

```
FName SGraphEditorImpl::GetNodeContextMenuName(UClass * InClass)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038902)

<a id="sym-1039049"></a>

## SGraphEditorImpl::AddContextMenuCommentSection

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 417 · prototype

```
void SGraphEditorImpl::AddContextMenuCommentSection(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038897)

<a id="sym-1039050"></a>

## SGraphEditorImpl::GetPinContextMenuActionsForSchema

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 419 · prototype

```
void SGraphEditorImpl::GetPinContextMenuActionsForSchema(UToolMenu * InMenu) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038857)

<a id="sym-1039051"></a>

## SGraphEditorImpl::ExecuteBreakPinLinks

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 420 · prototype

```
void SGraphEditorImpl::ExecuteBreakPinLinks(const FToolMenuContext & InContext) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038866)

<a id="sym-1039052"></a>

## SGraphEditorImpl::IsBreakPinLinksVisible

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 421 · prototype

```
bool SGraphEditorImpl::IsBreakPinLinksVisible(const FToolMenuContext & InContext) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038867)

<a id="sym-1039053"></a>

## SGraphEditorImpl::IsBreakThisLinkVisible

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 422 · prototype

```
bool SGraphEditorImpl::IsBreakThisLinkVisible(const FToolMenuContext & InContext) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038868)

<a id="sym-1039054"></a>

## SGraphEditorImpl::HasAnyLinkedPins

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 423 · prototype

```
bool SGraphEditorImpl::HasAnyLinkedPins(const FToolMenuContext & InContext) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038869)

<a id="sym-1039055"></a>

## SGraphEditorImpl::ExecuteSelectConnectedNodesFromPin

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 425 · prototype

```
void SGraphEditorImpl::ExecuteSelectConnectedNodesFromPin(const FToolMenuContext & InContext) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038870)

<a id="sym-1039056"></a>

## SGraphEditorImpl::SelectAllNodesInDirection

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 426 · prototype

```
void SGraphEditorImpl::SelectAllNodesInDirection(const UEdGraphPin * InGraphPin) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038871)

<a id="sym-1039057"></a>

## SGraphEditorImpl::IsSelectConnectedNodesFromPinVisible

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 427 · prototype

```
bool SGraphEditorImpl::IsSelectConnectedNodesFromPinVisible(const FToolMenuContext & InContext,EEdGraphPinDirection DirectionToSelect) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038875)

<a id="sym-1039058"></a>

## SGraphEditorImpl::HandleFocusEditorDeferred

Source/Editor/GraphEditor/Private/SGraphEditorImpl.h, строка 429 · prototype

```
EActiveTimerReturnType SGraphEditorImpl::HandleFocusEditorDeferred(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038931)

<a id="sym-1039059"></a>

## SNodeTitle::Construct

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 78 · function

```
void SNodeTitle::Construct(const FArguments & InArgs,UEdGraphNode * InNode)
```

AST · строки 78–99

```
80 Записывает в GraphNode значение InNode
82 Записывает в ExtraLineStyle значение InArgs._ExtraLineStyle
84 Записывает в StyleSet значение InArgs._StyleSet
86 Записывает в CachedSize значение FVector2f::ZeroVector
89 Если (InArgs._Text.IsSet())
91   Записывает в TitleText значение InArgs._Text
93 Иначе
95   Записывает в TitleText значение TAttribute<FText>(this, &SNodeTitle::GetNodeTitle)
97 Вызывает NodeTitleCache.SetCachedText(TitleText.Get(), GraphNode.Get())
98 Вызывает RebuildWidget()
```

<a id="sym-1039060"></a>

## SNodeTitle::Tick

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 101 · function

```
void SNodeTitle::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 101–115

```
103 Записывает в CachedSize значение AllottedGeometry.GetLocalSize()
106 Если (NodeTitleCache.IsOutOfDate(GraphNode.Get()))
109   Если (!(NodeTitleCache.GetCachedText().IsEmpty() && TitleText.Get().IsEmpty()))
111     Вызывает NodeTitleCache.SetCachedText(TitleText.Get(), GraphNode.Get())
112     Вызывает RebuildWidget()
```

<a id="sym-1039061"></a>

## SNodeTitle::GetNodeTitle

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 117 · function

```
FText SNodeTitle::GetNodeTitle() const
```

AST · строки 117–129

```
119 Если (GetDefault<UBlueprintEditorSettings>()->bBlueprintNodeUniqueNames && GraphNode.IsValid())
121   Возвращает FText::FromName(GraphNode->GetFName())
123 Иначе
125   Возвращает GraphNode.IsValid() ? GraphNode->GetNodeTitle(ENodeTitleType::FullTitle) : NSLOCTEXT("GraphEditor", "NullNode", "Null Node")
```

<a id="sym-1039062"></a>

## SNodeTitle::GetHeadTitle

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 131 · function

```
FText SNodeTitle::GetHeadTitle() const
```

AST · строки 131–134

```
133 Возвращает (GraphNode.IsValid() && GraphNode->GetCanRenameNode()) ? GraphNode->GetNodeTitle(ENodeTitleType::EditableTitle) : CachedHeadTitle
```

<a id="sym-1039063"></a>

## SNodeTitle::GetTitleSize

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 136 · function

```
UE::Slate::FDeprecateVector2DResult SNodeTitle::GetTitleSize() const
```

AST · строки 136–139

```
138 Возвращает CachedSize
```

<a id="sym-1039064"></a>

## SNodeTitle::MarkDirty

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 141 · function

```
void SNodeTitle::MarkDirty()
```

Передаёт управление NodeTitleCache.MarkDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает NodeTitleCache.MarkDirty()
```

<a id="sym-1039065"></a>

## SNodeTitle::RebuildWidget

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 146 · function

```
void SNodeTitle::RebuildWidget()
```

AST · строки 146–197

```
149 Объявляет — TSharedPtr<SVerticalBox> VerticalBox;
150 Операция — this->ChildSlot [ SAssignNew(VerticalBox, SVerticalBox) ]
156 Объявляет — TArray<FString> Lines;
157 Объявляет — const FString CachedTitleString = NodeTitleCache.GetCachedText().ToString().Replace(TEXT("\r"), TEXT(""));
158 Вызывает CachedTitleString.ParseIntoArray(Lines, TEXT("\n"), false)
160 Если (Lines.Num())
162   Записывает в CachedHeadTitle значение FText::FromString(Lines[0])
167 Если (Lines.Num() > 1)
171   Объявляет — const int32 EstimatedExtraHeight = (Lines.Num() - 1) * 14;
173   Объявляет — const int32 SnapSize = (int32)SNodePanel::GetSnapGridSize();
174   Объявляет — const int32 PadSize = SnapSize - (EstimatedExtraHeight % SnapSize);
176   Если (PadSize < SnapSize)
178     Операция — VerticalBox->AddSlot() [ SNew(SSpacer) .Size(FVector2D(1.0f, PadSize)) ]
187 Цикл — for (int32 Index = 1; Index < Lines.Num(); ++Index)
189   Операция — VerticalBox->AddSlot() .AutoHeight() [ SNew(STextBlock) .TextStyle( StyleSet, ExtraLineStyle ) .Text(FText::FromString(Lines[Index])) ]
```

<a id="sym-1039066"></a>

## SGraphNode::CanAllowInteractionUsingDragDropOp

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 204 · function

```
bool SGraphNode::CanAllowInteractionUsingDragDropOp(const UEdGraphNode * GraphNodePtr,const TSharedPtr<FActorDragDropOp> & DragDropOp)
```

AST · строки 204–215

```
206 Объявляет — bool bReturn = false;
210 Если ( GraphNodePtr->IsA( UK2Node_Literal::StaticClass() ) && DragDropOp->Actors.Num() == 1 )
212   Записывает в bReturn значение true
214 Возвращает bReturn
```

<a id="sym-1039067"></a>

## SGraphNode::SetIsEditable

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 217 · function

```
void SGraphNode::SetIsEditable(TAttribute<bool> InIsEditable)
```

Выполняет присваивание IsEditable из InIsEditable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 217–220

```
219 Записывает в IsEditable значение InIsEditable
```

<a id="sym-1039068"></a>

## SGraphNode::IsNodeEditable

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 222 · function

```
bool SGraphNode::IsNodeEditable() const
```

AST · строки 222–226

```
224 Объявляет — bool bIsEditable = OwnerGraphPanelPtr.IsValid() ? OwnerGraphPanelPtr.Pin()->IsGraphEditable() : true;
225 Возвращает IsEditable.Get() && bIsEditable
```

<a id="sym-1039069"></a>

## SGraphNode::SetDoubleClickEvent

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 229 · function

```
void SGraphNode::SetDoubleClickEvent(FSingleNodeEvent InDoubleClickEvent)
```

Выполняет присваивание OnDoubleClick из InDoubleClickEvent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 229–232

```
231 Записывает в OnDoubleClick значение InDoubleClickEvent
```

<a id="sym-1039070"></a>

## SGraphNode::SetVerifyTextCommitEvent

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 234 · function

```
void SGraphNode::SetVerifyTextCommitEvent(FOnNodeVerifyTextCommit InOnVerifyTextCommit)
```

Выполняет присваивание OnVerifyTextCommit из InOnVerifyTextCommit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 234–237

```
236 Записывает в OnVerifyTextCommit значение InOnVerifyTextCommit
```

<a id="sym-1039071"></a>

## SGraphNode::SetTextCommittedEvent

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 239 · function

```
void SGraphNode::SetTextCommittedEvent(FOnNodeTextCommitted InOnTextCommitted)
```

Выполняет присваивание OnTextCommitted из InOnTextCommitted. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 239–242

```
241 Записывает в OnTextCommitted значение InOnTextCommitted
```

<a id="sym-1039072"></a>

## SGraphNode::OnCommentTextCommitted

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 244 · function

```
void SGraphNode::OnCommentTextCommitted(const FText & NewComment,ETextCommit::Type CommitInfo)
```

AST · строки 244–247

```
246 Вызывает GetNodeObj()->OnUpdateCommentText(NewComment.ToString())
```

<a id="sym-1039073"></a>

## SGraphNode::OnCommentBubbleToggled

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 249 · function

```
void SGraphNode::OnCommentBubbleToggled(bool bInCommentBubbleVisible)
```

AST · строки 249–252

```
251 Вызывает GetNodeObj()->OnCommentBubbleToggled(bInCommentBubbleVisible)
```

<a id="sym-1039074"></a>

## SGraphNode::SetDisallowedPinConnectionEvent

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 254 · function

```
void SGraphNode::SetDisallowedPinConnectionEvent(SGraphEditor::FOnDisallowedPinConnection InOnDisallowedPinConnection)
```

Выполняет присваивание OnDisallowedPinConnection из InOnDisallowedPinConnection. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 254–257

```
256 Записывает в OnDisallowedPinConnection значение InOnDisallowedPinConnection
```

<a id="sym-1039075"></a>

## SGraphNode::OnDragEnter

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 259 · function

```
void SGraphNode::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 259–305

```
261 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
262 Если (!Operation.IsValid())
264   Завершает вызов без значения
268 Если (Operation->IsOfType<FGraphEditorDragDropAction>())
271   Объявляет — TSharedPtr<FGraphEditorDragDropAction> DragConnectionOp = StaticCastSharedPtr<FGraphEditorDragDropAction>(Operation);
272   Вызывает DragConnectionOp->SetHoveredNode( SharedThis(this) )
274 Иначе
274   Если (Operation->IsOfType<FActorDragDropGraphEdOp>())
276     Объявляет — TSharedPtr<FActorDragDropGraphEdOp> DragConnectionOp = StaticCastSharedPtr<FActorDragDropGraphEdOp>(Operation);
277     Если ( GraphNode->IsA( UK2Node_Literal::StaticClass() ) )
280       Если ( DragConnectionOp->Actors.Num() == 1 )
282         Объявляет — UK2Node_Literal* LiteralNode = CastChecked< UK2Node_Literal > ( GraphNode );
285         Если ( LiteralNode->GetObjectRef() != DragConnectionOp->Actors[0].Get() )
287           Вызывает DragConnectionOp->SetToolTip(FActorDragDropGraphEdOp::ToolTip_Compatible)
290       Иначе
293         Вызывает DragConnectionOp->SetToolTip(FActorDragDropGraphEdOp::ToolTip_MultipleSelection_Incompatible)
296     Иначе
298       Вызывает DragConnectionOp->SetToolTip( (DragConnectionOp->Actors.Num() == 1) ? FActorDragDropGraphEdOp::ToolTip_Incompatible : FActorDragDropGraphEdOp::ToolTip_MultipleSelection_Incompatible)
301   Иначе
301     Если (Operation->IsOfType<FBoneDragDropOp>())
```

<a id="sym-1039076"></a>

## SGraphNode::OnDragLeave

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 307 · function

```
void SGraphNode::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 307–337

```
309 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
310 Если (!Operation.IsValid())
312   Завершает вызов без значения
316 Если (Operation->IsOfType<FGraphEditorDragDropAction>())
319   Объявляет — TSharedPtr<FGraphEditorDragDropAction> DragConnectionOp = StaticCastSharedPtr<FGraphEditorDragDropAction>(Operation);
320   Вызывает DragConnectionOp->SetHoveredNode( TSharedPtr<SGraphNode>(NULL) )
322 Иначе
322   Если (Operation->IsOfType<FActorDragDropGraphEdOp>())
325     Объявляет — TSharedPtr<FActorDragDropGraphEdOp> DragConnectionOp = StaticCastSharedPtr<FActorDragDropGraphEdOp>(Operation);
326     Вызывает DragConnectionOp->ResetToDefaultToolTip()
328   Иначе
328     Если (Operation->IsOfType<FAssetDragDropOp>())
330       Объявляет — TSharedPtr<FAssetDragDropOp> AssetOp = StaticCastSharedPtr<FAssetDragDropOp>(Operation);
331       Вызывает AssetOp->ResetToDefaultToolTip()
333     Иначе
333       Если (Operation->IsOfType<FBoneDragDropOp>())
```

<a id="sym-1039077"></a>

## SGraphNode::OnDragOver

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 339 · function

```
FReply SGraphNode::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 339–360

```
341 Объявляет — TSharedPtr<FAssetDragDropOp> AssetOp = DragDropEvent.GetOperationAs<FAssetDragDropOp>();
342 Если (AssetOp.IsValid())
344   Если (GraphNode != NULL && GraphNode->GetSchema() != NULL)
346     Объявляет — bool bOkIcon = false;
347     Объявляет — FString TooltipText;
348     Если (AssetOp->HasAssets())
350       Вызывает GraphNode->GetSchema()->GetAssetsNodeHoverMessage(AssetOp->GetAssets(), GraphNode, TooltipText, bOkIcon)
352     Объявляет — bool bReadOnly = OwnerGraphPanelPtr.IsValid() ? !OwnerGraphPanelPtr.Pin()->IsGraphEditable() : false;
353     Записывает в bOkIcon значение bReadOnly ? false : bOkIcon
354     Объявляет — const FSlateBrush* TooltipIcon = bOkIcon ? FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK")) : FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"));
354     Операция — ;
355     Вызывает AssetOp->SetToolTip(FText::FromString(TooltipText), TooltipIcon)
357   Возвращает FReply::Handled()
359 Возвращает FReply::Unhandled()
```

<a id="sym-1039078"></a>

## SGraphNode::NodeCoordToGraphCoord

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 363 · function

```
UE::Slate::FDeprecateVector2DResult SGraphNode::NodeCoordToGraphCoord(const UE::Slate::FDeprecateVector2DParameter & NodeSpaceCoordinate) const
```

AST · строки 363–376

```
365 Объявляет — TSharedPtr<SGraphPanel> OwnerCanvas = OwnerGraphPanelPtr.Pin();
366 Если (OwnerCanvas.IsValid())
369   Объявляет — FVector2f PanelSpaceCoordinate = NodeSpaceCoordinate;
370   Возвращает OwnerCanvas->PanelCoordToGraphCoord( PanelSpaceCoordinate )
372 Иначе
374   Возвращает FVector2f::ZeroVector
```

<a id="sym-1039079"></a>

## SGraphNode::OnDrop

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 378 · function

```
FReply SGraphNode::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 378–442

```
380 Объявляет — bool bReadOnly = OwnerGraphPanelPtr.IsValid() ? !OwnerGraphPanelPtr.Pin()->IsGraphEditable() : false;
381 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
382 Если (!Operation.IsValid() || bReadOnly)
384   Возвращает FReply::Unhandled()
388 Если (Operation->IsOfType<FGraphEditorDragDropAction>())
390   Объявляет — TSharedPtr<FGraphEditorDragDropAction> DragConnectionOp = StaticCastSharedPtr<FGraphEditorDragDropAction>(Operation);
392   Объявляет — const FVector2f NodeAddPosition = NodeCoordToGraphCoord( MyGeometry.AbsoluteToLocal( DragDropEvent.GetScreenSpacePosition() ) );
394   Объявляет — FReply Result = DragConnectionOp->DroppedOnNode(DragDropEvent.GetScreenSpacePosition(), NodeAddPosition);
396   Если (Result.IsEventHandled() && (GraphNode != NULL))
398     Вызывает GraphNode->GetGraph()->NotifyGraphChanged()
400   Возвращает Result
402 Иначе
402   Если (Operation->IsOfType<FActorDragDropGraphEdOp>())
404     Объявляет — TSharedPtr<FActorDragDropGraphEdOp> DragConnectionOp = StaticCastSharedPtr<FActorDragDropGraphEdOp>(Operation);
405     Если ( CanAllowInteractionUsingDragDropOp( GraphNode, DragConnectionOp ) )
407       Объявляет — UK2Node_Literal* LiteralNode = CastChecked< UK2Node_Literal > ( GraphNode );
410       Если ( LiteralNode->GetObjectRef() != DragConnectionOp->Actors[0].Get() )
413         Вызывает LiteralNode->SetObjectRef( DragConnectionOp->Actors[ 0 ].Get() )
415         Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(CastChecked<UEdGraph>(GraphNode->GetOuter()));
416         Если (Blueprint != nullptr)
418           Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
422     Возвращает FReply::Handled()
424   Иначе
424     Если (Operation->IsOfType<FAssetDragDropOp>())
426       Объявляет — UEdGraphNode* Node = GetNodeObj();
427       Если (Node != NULL && Node->GetSchema() != NULL)
429         Объявляет — TSharedPtr<FAssetDragDropOp> AssetOp = StaticCastSharedPtr<FAssetDragDropOp>(Operation);
430         Если (AssetOp->HasAssets())
432           Вызывает Node->GetSchema()->DroppedAssetsOnNode(AssetOp->GetAssets(), DragDropEvent.GetScreenSpacePosition(), Node)
435       Возвращает FReply::Handled()
437     Иначе
437       Если (Operation->IsOfType<FBoneDragDropOp>())
441 Возвращает FReply::Unhandled()
```

<a id="sym-1039080"></a>

## SGraphNode::OnMouseButtonDown

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 452 · function

```
FReply SGraphNode::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 452–455

```
454 Возвращает FReply::Unhandled()
```

<a id="sym-1039081"></a>

## SGraphNode::OnMouseButtonUp

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 458 · function

```
FReply SGraphNode::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 458–461

```
460 Возвращает FReply::Unhandled()
```

<a id="sym-1039082"></a>

## SGraphNode::OnMouseButtonDoubleClick

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 464 · function

```
FReply SGraphNode::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 464–472

```
466 Если (InMouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
468   Вызывает OnDoubleClick.ExecuteIfBound(GraphNode)
469   Возвращает FReply::Handled()
471 Возвращает FReply::Unhandled()
```

<a id="sym-1039083"></a>

## SGraphNode::GetToolTip

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 474 · function

```
TSharedPtr<IToolTip> SGraphNode::GetToolTip()
```

AST · строки 474–488

```
476 Объявляет — TSharedPtr<IToolTip> CurrentTooltip = SWidget::GetToolTip();
477 Если (!CurrentTooltip.IsValid())
479   Объявляет — TSharedPtr<SToolTip> ComplexTooltip = GetComplexTooltip();
480   Если (ComplexTooltip.IsValid())
482     Вызывает SetToolTip(ComplexTooltip)
483     Записывает в bProvidedComplexTooltip значение true
487 Возвращает SWidget::GetToolTip()
```

<a id="sym-1039084"></a>

## SGraphNode::OnToolTipClosing

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 490 · function

```
void SGraphNode::OnToolTipClosing()
```

AST · строки 490–497

```
492 Если (bProvidedComplexTooltip)
494   Вызывает SetToolTip(nullptr)
495   Записывает в bProvidedComplexTooltip значение false
```

<a id="sym-1039085"></a>

## SGraphNode::Tick

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 499 · function

```
void SGraphNode::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 499–526

```
501 Записывает в CachedUnscaledPosition значение AllottedGeometry.AbsolutePosition/AllottedGeometry.Scale
503 Вызывает SNodePanel::SNode::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
505 Объявляет — const bool bNeedToUpdateCommentBubble = GetNodeObj()->ShouldMakeCommentBubbleVisible();
507 Если (IsHovered() || bNeedToUpdateCommentBubble)
509   Если (FNodeSlot* CommentSlot = GetSlot(ENodeZone::TopCenter))
511     Объявляет — TSharedPtr<SCommentBubble> CommentBubble = StaticCastSharedRef<SCommentBubble>(CommentSlot->GetWidget());
512     Если (CommentBubble.IsValid())
514       Если (bNeedToUpdateCommentBubble)
516         Вызывает CommentBubble->SetCommentBubbleVisibility(true)
517         Вызывает GetNodeObj()->SetMakeCommentBubbleVisible(false)
519       Иначе
521         Вызывает CommentBubble->TickVisibility(InCurrentTime, InDeltaTime)
```

<a id="sym-1039086"></a>

## SGraphNode::IsSelectedExclusively

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 528 · function

```
bool SGraphNode::IsSelectedExclusively() const
```

AST · строки 528–542

```
530 Объявляет — TSharedPtr<SGraphPanel> OwnerPanel = OwnerGraphPanelPtr.Pin();
531 Если (!OwnerPanel.IsValid())
533   Возвращает false
536 Если (!OwnerPanel->HasKeyboardFocus() || OwnerPanel->SelectionManager.GetSelectedNodes().Num() > 1)
538   Возвращает false
541 Возвращает OwnerPanel->SelectionManager.IsNodeSelected(GraphNode)
```

<a id="sym-1039087"></a>

## SGraphNode::SetOwner

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 545 · function

```
void SGraphNode::SetOwner(const TSharedRef<SGraphPanel> & OwnerPanel)
```

AST · строки 545–581

```
547 Вызывает check( !OwnerGraphPanelPtr.IsValid() )
548 Вызывает SetParentPanel(OwnerPanel)
549 Записывает в OwnerGraphPanelPtr значение OwnerPanel
550 Записывает в GraphNode->DEPRECATED_NodeWidget значение SharedThis(this)
553 Если (OwnerGraphPanelPtr.Pin()->GetPinVisibility() != SGraphEditor::Pin_Show && LeftNodeBox.IsValid() && RightNodeBox.IsValid())
557   Если (this->LeftNodeBox.IsValid())
559     Вызывает this->LeftNodeBox->ClearChildren()
561   Если (this->RightNodeBox.IsValid())
563     Вызывает this->RightNodeBox->ClearChildren()
565   Вызывает CreatePinWidgets()
568 Если (TitleLODBranchNode.IsValid())
570   Вызывает TitleLODBranchNode->RefreshLODSlotContent()
573 Перебор — for (TSharedRef<SGraphPin> Pin : InputPins)
575   Вызывает Pin->RefreshLOD()
577 Перебор — for (TSharedRef<SGraphPin> Pin : OutputPins)
579   Вызывает Pin->RefreshLOD()
```

<a id="sym-1039088"></a>

## SGraphNode::MoveTo

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 584 · function

```
void SGraphNode::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty)
```

AST · строки 584–596

```
586 Если ( !NodeFilter.Find( SharedThis( this )))
588   Если (GraphNode && !RequiresSecondPassLayout())
590     Вызывает NodeFilter.Add( SharedThis( this ) )
591     Вызывает GraphNode->Modify(bMarkDirty)
592     Вызывает GraphNode->SetPosition(NewPosition)
593     Вызывает Invalidate(EInvalidateWidgetReason::RenderTransform)
```

<a id="sym-1039089"></a>

## SGraphNode::GetPosition2f

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 599 · function

```
FVector2f SGraphNode::GetPosition2f() const
```

Возвращает результат GraphNode->GetPosition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 599–602

```
601 Возвращает GraphNode->GetPosition()
```

<a id="sym-1039090"></a>

## SGraphNode::GetDesiredSizeForMarquee2f

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 604 · function

```
FVector2f SGraphNode::GetDesiredSizeForMarquee2f() const
```

AST · строки 604–608

```
606 Возвращает ControlFlowSequence ? UE::Slate::CastToVector2f(ControlFlowSequence->GetChildren()->GetChildAt(0)->GetCachedGeometry().GetLocalSize()) : SNodePanel::SNode::GetDesiredSizeForMarquee2f()
```

<a id="sym-1039091"></a>

## SGraphNode::GetEditableNodeTitle

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 610 · function

```
FString SGraphNode::GetEditableNodeTitle() const
```

AST · строки 610–620

```
612 Если (GraphNode != nullptr)
615   Вызывает check(GraphNode->IsValidLowLevel())
616   Возвращает GraphNode->GetNodeTitle(ENodeTitleType::EditableTitle).ToString()
619 Возвращает NSLOCTEXT("GraphEditor", "NullNode", "Null Node").ToString()
```

<a id="sym-1039092"></a>

## SGraphNode::GetEditableNodeTitleAsText

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 622 · function

```
FText SGraphNode::GetEditableNodeTitleAsText() const
```

AST · строки 622–626

```
624 Объявляет — FString NewString = GetEditableNodeTitle();
625 Возвращает FText::FromString(NewString)
```

<a id="sym-1039093"></a>

## SGraphNode::GetNodeComment

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 628 · function

```
FString SGraphNode::GetNodeComment() const
```

AST · строки 628–631

```
630 Возвращает GetNodeObj()->NodeComment
```

<a id="sym-1039094"></a>

## SGraphNode::GetObjectBeingDisplayed

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 633 · function

```
UObject * SGraphNode::GetObjectBeingDisplayed() const
```

Возвращает результат GetNodeObj без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 633–636

```
635 Возвращает GetNodeObj()
```

<a id="sym-1039095"></a>

## SGraphNode::GetNodeTitleColor

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 638 · function

```
FSlateColor SGraphNode::GetNodeTitleColor() const
```

AST · строки 638–651

```
640 Объявляет — FLinearColor ReturnTitleColor = GraphNode->IsDeprecated() ? FLinearColor::Red : GetNodeObj()->GetNodeTitleColor();
642 Если (!GraphNode->IsNodeEnabled() || GraphNode->IsDisplayAsDisabledForced() || GraphNode->IsNodeUnrelated())
644   Обновляет ReturnTitleColor операцией *= с FLinearColor(0.5f, 0.5f, 0.5f, 0.4f)
646 Иначе
648   Записывает в ReturnTitleColor.A значение FadeCurve.GetLerp()
650 Возвращает ReturnTitleColor
```

<a id="sym-1039096"></a>

## SGraphNode::GetNodeBodyColor

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 653 · function

```
FSlateColor SGraphNode::GetNodeBodyColor() const
```

AST · строки 653–661

```
655 Объявляет — FLinearColor ReturnBodyColor = GraphNode->GetNodeBodyTintColor();
656 Если (!GraphNode->IsNodeEnabled() || GraphNode->IsDisplayAsDisabledForced() || GraphNode->IsNodeUnrelated())
658   Обновляет ReturnBodyColor операцией *= с FLinearColor(1.0f, 1.0f, 1.0f, 0.5f)
660 Возвращает ReturnBodyColor
```

<a id="sym-1039097"></a>

## SGraphNode::GetNodeBodyBrush

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 663 · function

```
const FSlateBrush * SGraphNode::GetNodeBodyBrush() const
```

AST · строки 663–667

```
665 Объявляет — static const FSlateBrush* Brush = FAppStyle::GetBrush("Graph.Node.Body");
666 Возвращает Brush
```

<a id="sym-1039098"></a>

## SGraphNode::GetNodeTitleIconColor

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 669 · function

```
FSlateColor SGraphNode::GetNodeTitleIconColor() const
```

AST · строки 669–677

```
671 Объявляет — FLinearColor ReturnIconColor = IconColor;
672 Если (!GraphNode->IsNodeEnabled() || GraphNode->IsDisplayAsDisabledForced() || GraphNode->IsNodeUnrelated())
674   Обновляет ReturnIconColor операцией *= с FLinearColor(1.0f, 1.0f, 1.0f, 0.3f)
676 Возвращает ReturnIconColor
```

<a id="sym-1039099"></a>

## SGraphNode::GetNodeTitleTextColor

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 679 · function

```
FLinearColor SGraphNode::GetNodeTitleTextColor() const
```

AST · строки 679–682

```
681 Возвращает GetNodeObj()->GetNodeTitleTextColor()
```

<a id="sym-1039100"></a>

## SGraphNode::GetNodeCommentColor

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 684 · function

```
FSlateColor SGraphNode::GetNodeCommentColor() const
```

AST · строки 684–687

```
686 Возвращает GetNodeObj()->GetNodeCommentColor()
```

<a id="sym-1039101"></a>

## SGraphNode::GetNodeTooltip

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 690 · function

```
FText SGraphNode::GetNodeTooltip() const
```

AST · строки 690–736

```
692 Если (GraphNode != NULL)
695   Перебор — for (UEdGraphPin* Pin : GraphNode->GetAllPins())
697     Объявляет — TSharedPtr<SGraphPin> PinWidget = FindWidgetForPin(Pin);
699     Если (PinWidget.IsValid() && PinWidget->HasInteractiveTooltip())
701       Возвращает FText::GetEmpty()
706   Если (FSlateApplication::Get().GetModifierKeys().IsAltDown())
708     Возвращает FText::FromString(GraphNode->GetNodeTitle(ENodeTitleType::ListView).BuildSourceString())
711   Объявляет — FText TooltipText = GraphNode->GetTooltipText();
713   Если (UEdGraph* Graph = GraphNode->GetGraph())
716     Если (Graph->HasAnyFlags(RF_Transient))
718       Объявляет — FFormatNamedArguments Args;
719       Вызывает Args.Add(TEXT("NodeName"), FText::FromString(GraphNode->GetName()))
720       Вызывает Args.Add(TEXT("TooltipText"), TooltipText)
721       Записывает в TooltipText значение FText::Format(NSLOCTEXT("GraphEditor", "GraphNodeTooltip", "{NodeName}\n\n{TooltipText}"), Args)
725   Если (TooltipText.IsEmpty())
727     Записывает в TooltipText значение GraphNode->GetNodeTitle(ENodeTitleType::FullTitle)
730   Возвращает TooltipText
732 Иначе
734   Возвращает NSLOCTEXT("GraphEditor", "InvalidGraphNode", "<Invalid graph node>")
```

<a id="sym-1039102"></a>

## SGraphNode::GetNodeObj

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 740 · function

```
UEdGraphNode * SGraphNode::GetNodeObj() const
```

AST · строки 740–743

```
742 Возвращает GraphNode
```

<a id="sym-1039103"></a>

## SGraphNode::GetNodeUnderMouse

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 745 · function

```
TSharedRef<SGraphNode> SGraphNode::GetNodeUnderMouse(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 745–748

```
747 Возвращает StaticCastSharedRef<SGraphNode>(AsShared())
```

<a id="sym-1039104"></a>

## SGraphNode::GetOwnerPanel

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 750 · function

```
TSharedPtr<SGraphPanel> SGraphNode::GetOwnerPanel() const
```

Возвращает результат OwnerGraphPanelPtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 750–753

```
752 Возвращает OwnerGraphPanelPtr.Pin()
```

<a id="sym-1039105"></a>

## SGraphNode::UpdateErrorInfo

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 755 · function

```
void SGraphNode::UpdateErrorInfo()
```

AST · строки 755–789

```
758 Если (GraphNode->bHasCompilerMessage)
760   Если (GraphNode->ErrorType <= EMessageSeverity::Error)
762     Записывает в ErrorMsg значение FString( TEXT("ERROR!") )
763     Записывает в ErrorColor значение FAppStyle::GetColor("ErrorReporting.BackgroundColor")
765   Иначе
765     Если (GraphNode->ErrorType <= EMessageSeverity::Warning)
767       Записывает в ErrorMsg значение FString( TEXT("WARNING!") )
768       Записывает в ErrorColor значение FAppStyle::GetColor("ErrorReporting.WarningBackgroundColor")
770     Иначе
772       Записывает в ErrorMsg значение FString( TEXT("NOTE") )
773       Записывает в ErrorColor значение FAppStyle::GetColor("InfoReporting.BackgroundColor")
776 Иначе
776   Если (!GraphNode->NodeUpgradeMessage.IsEmpty())
778     Записывает в ErrorMsg значение FString(TEXT("UPGRADE NOTE"))
779     Записывает в ErrorColor значение FAppStyle::GetColor("InfoReporting.BackgroundColor")
781   Иначе
783     Записывает в ErrorColor значение FLinearColor(0,0,0)
784     Вызывает ErrorMsg.Empty()
787 Записывает в VisualWarningMsg значение FString(TEXT("WARNING!"))
788 Записывает в VisualWarningColor значение FAppStyle::GetColor("ErrorReporting.WarningBackgroundColor")
```

<a id="sym-1039106"></a>

## SGraphNode::SetupErrorReporting

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 791 · function

```
void SGraphNode::SetupErrorReporting()
```

AST · строки 791–821

```
793 Вызывает UpdateErrorInfo()
795 Если ( !ErrorReporting.IsValid() )
797   Объявляет — TSharedPtr<SErrorText> ErrorTextWidget;
800   Вызывает SAssignNew(ErrorTextWidget, SErrorText) .BackgroundColor( this, &SGraphNode::GetErrorColor ) .ToolTipText( this, &SGraphNode::GetErrorMsgToolTip )
804   Записывает в ErrorReporting значение ErrorTextWidget
806 Вызывает ErrorReporting->SetError(ErrorMsg)
808 Если (!VisualWarningReporting.IsValid())
810   Объявляет — TSharedPtr<SErrorText> ErrorTextWidget;
813   Вызывает SAssignNew(ErrorTextWidget, SErrorText) .Visibility(this, &SGraphNode::VisualWarningVisibility) .BackgroundColor(this, &SGraphNode::GetVisualWarningColor) .ToolTipText(this, &SGraphNode::GetVisualWarningMsgToolTip)
818   Записывает в VisualWarningReporting значение ErrorTextWidget
820 Вызывает VisualWarningReporting->SetError(VisualWarningMsg)
```

<a id="sym-1039107"></a>

## SGraphNode::CreateTitleWidget

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 823 · function

```
TSharedRef<SWidget> SGraphNode::CreateTitleWidget(TSharedPtr<SNodeTitle> NodeTitle)
```

AST · строки 823–836

```
825 Вызывает SAssignNew(InlineEditableText, SInlineEditableTextBlock) .Style(FAppStyle::Get(), "Graph.Node.NodeTitleInlineEditableText") .Text(NodeTitle.Get(), &SNodeTitle::GetHeadTitle) .OnVerifyTextChanged(this, &SGraphNode::OnVerifyNameTextChanged) .OnTextCommitted(this, &SGraphNode::OnNameTextCommited) .IsReadOnly(this, &SGraphNode::IsNameReadOnly) .IsSelected(this, &SGraphNode::IsSelectedExclusively) .OverflowPolicy(GetNameOverflowPolicy())
833 Вызывает InlineEditableText->SetColorAndOpacity(TAttribute<FLinearColor>::Create(TAttribute<FLinearColor>::FGetter::CreateSP(this, &SGraphNode::GetNodeTitleTextColor)))
835 Возвращает InlineEditableText.ToSharedRef()
```

<a id="sym-1039108"></a>

## SGraphNode::CreateTitleRightWidget

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 838 · function

```
TSharedRef<SWidget> SGraphNode::CreateTitleRightWidget()
```

AST · строки 838–841

```
840 Возвращает SNullWidget::NullWidget
```

<a id="sym-1039109"></a>

## SGraphNode::UpdateGraphNode

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 847 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SGraphNode::UpdateGraphNode()
```

AST · строки 847–1078

```
849 Вызывает InputPins.Empty()
850 Вызывает OutputPins.Empty()
853 Вызывает RightNodeBox.Reset()
854 Вызывает LeftNodeBox.Reset()
867 Объявляет — TSharedPtr<SVerticalBox> MainVerticalBox;
868 Вызывает SetupErrorReporting()
870 Объявляет — TSharedPtr<SNodeTitle> NodeTitle = SNew(SNodeTitle, GraphNode);
872 Объявляет — TSharedRef<SOverlay> DefaultTitleAreaWidget = SNew(SOverlay) +SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SImage) .Image( FAppStyle::GetBrush("Graph.Node.TitleGloss") ) .ColorAndOpacity( this, &SGraphNode::GetNodeTitleIconColor ) ] +SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("Graph.Node.ColorSpill") ) .Padding(TitleBorderMargin) .BorderBackgroundColor(this, &SGraphNode::GetNodeTitleColor) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Top) .Padding(FMargin(0.f, 0.f, 4.f, 0.f)) .AutoWidth() [ CreateIconWidget() ] + SHorizontalBox::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ CreateTitleWidget(NodeTitle) ] + SVerticalBox::Slot() .AutoHeight() [ NodeTitle.ToSharedRef() ] ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(0, 0, 5, 0) .AutoWidth() [ CreateTitleRightWidget() ] ] ] +SOverlay::Slot() .VAlign(VAlign_Top) [ SNew(SBorder) .Visibility(EVisibility::HitTestInvisible) .BorderImage( FAppStyle::GetBrush( "Graph.Node.TitleHighlight" ) ) .BorderBackgroundColor( this, &SGraphNode::GetNodeTitleIconColor ) [ SNew(SSpacer) .Size(FVector2D(20,20)) ] ];
941 Вызывает SetDefaultTitleAreaWidget(DefaultTitleAreaWidget)
943 Операция — SAssignNew(TitleLODBranchNode, SLevelOfDetailBranchNode) .UseLowDetailSlot(this, &SGraphNode::UseLowDetailNodeTitles) .LowDetail() [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("Graph.Node.ColorSpill") ) .Padding( FMargin(75.0f, 22.0f) ) // Saving enough space for a 'typical' title so the transition isn't quite so abrupt .BorderBackgroundColor( this, &SGraphNode::GetNodeTitleColor ) ] .HighDetail() [ DefaultTitleAreaWidget ]
958 Если (!SWidget::GetToolTip().IsValid())
960   Объявляет — TSharedRef<SToolTip> DefaultToolTip = IDocumentation::Get()->CreateToolTip( TAttribute< FText >( this, &SGraphNode::GetNodeTooltip ), NULL, GraphNode->GetDocumentationLink(), GraphNode->GetDocumentationExcerptName() );
961   Вызывает SetToolTip(DefaultToolTip)
965 Объявляет — FGraphNodeMetaData TagMeta(TEXT("Graphnode"));
966 Вызывает PopulateMetaTag(&TagMeta)
968 Объявляет — TSharedPtr<SVerticalBox> InnerVerticalBox = SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .Padding(Settings->GetNonPinNodeBodyPadding()) [ TitleLODBranchNode.ToSharedRef() ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ CreateNodeContentArea() ];
986 Объявляет — TSharedPtr<SWidget> EnabledStateWidget = GetEnabledStateWidget();
987 Если (EnabledStateWidget.IsValid())
989   Операция — InnerVerticalBox->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .Padding(FMargin(2, 0)) [ EnabledStateWidget.ToSharedRef() ]
999 Операция — InnerVerticalBox->AddSlot() .AutoHeight() .Padding(Settings->GetNonPinNodeBodyPadding()) [ ErrorReporting->AsWidget() ]
1006 Операция — InnerVerticalBox->AddSlot() .AutoHeight() .Padding(Settings->GetNonPinNodeBodyPadding()) [ VisualWarningReporting->AsWidget() ]
1014 Операция — this->GetOrAddSlot( ENodeZone::Center ) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SAssignNew(MainVerticalBox, SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SOverlay) .AddMetaData<FGraphNodeMetaData>(TagMeta) +SOverlay::Slot() .Padding(Settings->GetNonPinNodeBodyPadding()) [ SNew(SImage) .Image(this, &SGraphNode::GetNodeBodyBrush) .ColorAndOpacity(this, &SGraphNode::GetNodeBodyColor) ] +SOverlay::Slot() [ InnerVerticalBox.ToSharedRef() ] ] ]
1038 Объявляет — bool SupportsBubble = true;
1039 Если (GraphNode != nullptr)
1041   Записывает в SupportsBubble значение GraphNode->SupportsCommentBubble()
1044 Если (SupportsBubble)
1047   Объявляет — TSharedPtr<SCommentBubble> CommentBubble;
1048   Объявляет — const FSlateColor CommentColor = GetDefault<UGraphEditorSettings>()->DefaultCommentNodeTitleColor;
1050   Вызывает SAssignNew(CommentBubble, SCommentBubble) .GraphNode(GraphNode) .Text(this, &SGraphNode::GetNodeComment) .OnTextCommitted(this, &SGraphNode::OnCommentTextCommitted) .OnToggled(this, &SGraphNode::OnCommentBubbleToggled) .ColorAndOpacity(CommentColor) .AllowPinning(true) .EnableTitleBarBubble(true) .EnableBubbleCtrls(true) .GraphLOD(this, &SGraphNode::GetCurrentLOD) .IsGraphNodeHovered(this, &SGraphNode::IsHovered)
1062   Операция — GetOrAddSlot(ENodeZone::TopCenter) .SlotOffset2f(TAttribute<FVector2f>(CommentBubble.Get(), &SCommentBubble::GetOffset2f)) .SlotSize2f(TAttribute<FVector2f>(CommentBubble.Get(), &SCommentBubble::GetSize2f)) .AllowScaling(TAttribute<bool>(CommentBubble.Get(), &SCommentBubble::IsScalingAllowed)) .VAlign(VAlign_Top) [ CommentBubble.ToSharedRef() ]
1072 Вызывает CreateBelowWidgetControls(MainVerticalBox)
1073 Вызывает CreatePinWidgets()
1074 Вызывает CreateInputSideAddButton(LeftNodeBox)
1075 Вызывает CreateOutputSideAddButton(RightNodeBox)
1076 Вызывает CreateBelowPinControls(InnerVerticalBox)
1077 Вызывает CreateAdvancedViewArrow(InnerVerticalBox)
```

<a id="sym-1039110"></a>

## SGraphNode::GetEnabledStateWidget

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1082 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedPtr<SWidget> SGraphNode::GetEnabledStateWidget() const
```

AST · строки 1082–1108

```
1084 Если ((GraphNode->GetDesiredEnabledState() != ENodeEnabledState::Enabled) && !GraphNode->IsAutomaticallyPlacedGhostNode())
1086   Объявляет — const bool bDevelopmentOnly = GraphNode->GetDesiredEnabledState() == ENodeEnabledState::DevelopmentOnly;
1087   Объявляет — const FText StatusMessage = bDevelopmentOnly ? NSLOCTEXT("SGraphNode", "DevelopmentOnly", "Development Only") : NSLOCTEXT("SGraphNode", "DisabledNode", "Disabled");
1088   Объявляет — const FText StatusMessageTooltip = bDevelopmentOnly ? NSLOCTEXT("SGraphNode", "DevelopmentOnlyTooltip", "This node will only be executed in the editor and in Development builds in a packaged game (it will be treated as disabled in Shipping or Test builds cooked from a commandlet)") : NSLOCTEXT("SGraphNode", "DisabledNodeTooltip", "This node is currently disabled and will not be executed");
1092   Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush(bDevelopmentOnly ? "Graph.Node.DevelopmentBanner" : "Graph.Node.DisabledBanner")) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(STextBlock) .Text(StatusMessage) .ToolTipText(StatusMessageTooltip) .Justification(ETextJustify::Center) .ColorAndOpacity(FLinearColor::White) .ShadowOffset(FVector2D::UnitVector) .Visibility(EVisibility::Visible) ]
1107 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-1039111"></a>

## SGraphNode::CreateNodeContentArea

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1110 · function

```
TSharedRef<SWidget> SGraphNode::CreateNodeContentArea()
```

AST · строки 1110–1135

```
1113 Возвращает SNew(SBorder) .BorderImage( FAppStyle::GetBrush("NoBorder") ) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding( FMargin(0,3) ) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .FillWidth(1.0f) [ // LEFT SAssignNew(LeftNodeBox, SVerticalBox) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ // RIGHT SAssignNew(RightNodeBox, SVerticalBox) ] ]
```

<a id="sym-1039112"></a>

## SGraphNode::AdvancedViewArrowVisibility

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1138 · function

```
EVisibility SGraphNode::AdvancedViewArrowVisibility() const
```

AST · строки 1138–1142

```
1140 Объявляет — const bool bShowAdvancedViewArrow = GraphNode && (ENodeAdvancedPins::NoPins != GraphNode->AdvancedPinDisplay);
1141 Возвращает bShowAdvancedViewArrow ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1039113"></a>

## SGraphNode::OnAdvancedViewChanged

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1144 · function

```
void SGraphNode::OnAdvancedViewChanged(const ECheckBoxState NewCheckedState)
```

AST · строки 1144–1151

```
1146 Если (GraphNode && (ENodeAdvancedPins::NoPins != GraphNode->AdvancedPinDisplay))
1148   Объявляет — const bool bAdvancedPinsHidden = (NewCheckedState != ECheckBoxState::Checked);
1149   Записывает в GraphNode->AdvancedPinDisplay значение bAdvancedPinsHidden ? ENodeAdvancedPins::Hidden : ENodeAdvancedPins::Shown
```

<a id="sym-1039114"></a>

## SGraphNode::IsAdvancedViewChecked

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1153 · function

```
ECheckBoxState SGraphNode::IsAdvancedViewChecked() const
```

AST · строки 1153–1157

```
1155 Объявляет — const bool bAdvancedPinsHidden = GraphNode && (ENodeAdvancedPins::Hidden == GraphNode->AdvancedPinDisplay);
1156 Возвращает bAdvancedPinsHidden ? ECheckBoxState::Unchecked : ECheckBoxState::Checked
```

<a id="sym-1039115"></a>

## SGraphNode::GetAdvancedViewArrow

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1159 · function

```
const FSlateBrush * SGraphNode::GetAdvancedViewArrow() const
```

AST · строки 1159–1163

```
1161 Объявляет — const bool bAdvancedPinsHidden = GraphNode && (ENodeAdvancedPins::Hidden == GraphNode->AdvancedPinDisplay);
1162 Возвращает FAppStyle::GetBrush(bAdvancedPinsHidden ? TEXT("Icons.ChevronDown") : TEXT("Icons.ChevronUp"))
```

<a id="sym-1039116"></a>

## SGraphNode::CreateAdvancedViewArrow

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1166 · function

```
void SGraphNode::CreateAdvancedViewArrow(TSharedPtr<SVerticalBox> MainBox)
```

AST · строки 1166–1196

```
1168 Объявляет — const bool bHidePins = OwnerGraphPanelPtr.IsValid() && (OwnerGraphPanelPtr.Pin()->GetPinVisibility() != SGraphEditor::Pin_Show);
1169 Объявляет — const bool bAnyAdvancedPin = GraphNode && (ENodeAdvancedPins::NoPins != GraphNode->AdvancedPinDisplay);
1170 Если (!bHidePins && GraphNode && MainBox.IsValid())
1172   Операция — MainBox->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .Padding(3, 0, 3, 3) [ SNew(SCheckBox) .Visibility(this, &SGraphNode::AdvancedViewArrowVisibility) .OnCheckStateChanged( this, &SGraphNode::OnAdvancedViewChanged ) .IsChecked( this, &SGraphNode::IsAdvancedViewChecked ) .Cursor(EMouseCursor::Default) .Style(FAppStyle::Get(), "Graph.Node.AdvancedView") [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) . Image(this, &SGraphNode::GetAdvancedViewArrow) ] ] ]
```

<a id="sym-1039117"></a>

## SGraphNode::ShouldPinBeHidden

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1198 · function

```
bool SGraphNode::ShouldPinBeHidden(const UEdGraphPin * InPin) const
```

AST · строки 1198–1224

```
1200 Объявляет — bool bHideNoConnectionPins = false;
1201 Объявляет — bool bHideNoConnectionNoDefaultPins = false;
1204 Объявляет — const bool bCanHidePin = (InPin->PinType.PinCategory != UEdGraphSchema_K2::PC_Exec);
1206 Если (OwnerGraphPanelPtr.IsValid() && bCanHidePin)
1208   Записывает в bHideNoConnectionPins значение OwnerGraphPanelPtr.Pin()->GetPinVisibility() == SGraphEditor::Pin_HideNoConnection
1209   Записывает в bHideNoConnectionNoDefaultPins значение OwnerGraphPanelPtr.Pin()->GetPinVisibility() == SGraphEditor::Pin_HideNoConnectionNoDefault
1212 Объявляет — const bool bIsOutputPin = InPin->Direction == EGPD_Output;
1213 Объявляет — const bool bPinHasDefaultValue = !InPin->DefaultValue.IsEmpty() || (InPin->DefaultObject != NULL);
1214 Объявляет — const bool bIsSelfTarget = (InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Object) && (InPin->PinName == UEdGraphSchema_K2::PN_Self);
1215 Объявляет — const bool bPinHasValidDefault = !bIsOutputPin && (bPinHasDefaultValue || bIsSelfTarget);
1216 Объявляет — const bool bPinHasConections = InPin->LinkedTo.Num() > 0;
1218 Объявляет — const bool bPinDesiresToBeHidden = InPin->bHidden || (bHideNoConnectionPins && !bPinHasConections) || (bHideNoConnectionNoDefaultPins && !bPinHasConections && !bPinHasValidDefault);
1221 Объявляет — const bool bShowPin = !bPinDesiresToBeHidden || bPinHasConections;
1223 Возвращает bShowPin
```

<a id="sym-1039118"></a>

## SGraphNode::CreateStandardPinWidget

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1226 · function

```
void SGraphNode::CreateStandardPinWidget(UEdGraphPin * CurPin)
```

AST · строки 1226–1237

```
1228 Объявляет — const bool bShowPin = ShouldPinBeHidden(CurPin);
1230 Если (bShowPin)
1232   Объявляет — TSharedPtr<SGraphPin> NewPin = CreatePinWidget(CurPin);
1233   Вызывает check(NewPin.IsValid())
1235   Вызывает this->AddPin(NewPin.ToSharedRef())
```

<a id="sym-1039119"></a>

## SGraphNode::CreatePinWidgets

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1239 · function

```
void SGraphNode::CreatePinWidgets()
```

AST · строки 1239–1260

```
1242 Цикл — for (int32 PinIndex = 0; PinIndex < GraphNode->Pins.Num(); ++PinIndex)
1244   Объявляет — UEdGraphPin* CurPin = GraphNode->Pins[PinIndex];
1246   Если ( !ensureMsgf(CurPin->GetOuter() == GraphNode , TEXT("Graph node ('%s' - %s) has an invalid %s pin: '%s'; (with a bad %s outer: '%s'); skiping creation of a widget for this pin.") , *GraphNode->GetNodeTitle(ENodeTitleType::ListView).ToString() , *GraphNode->GetPathName() , (CurPin->Direction == EEdGraphPinDirection::EGPD_Input) ? TEXT("input") : TEXT("output") , CurPin->PinFriendlyName.IsEmpty() ? *CurPin->PinName.ToString() : *CurPin->PinFriendlyName.ToString() , CurPin->GetOuter() ? *CurPin->GetOuter()->GetClass()->GetName() : TEXT("UNKNOWN") , CurPin->GetOuter() ? *CurPin->GetOuter()->GetPathName() : TEXT("NULL")) )
1255     Переходит к следующей итерации — continue;
1258   Вызывает CreateStandardPinWidget(CurPin)
```

<a id="sym-1039120"></a>

## SGraphNode::CreatePinWidget

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1262 · function

```
TSharedPtr<SGraphPin> SGraphNode::CreatePinWidget(UEdGraphPin * Pin) const
```

Возвращает результат FNodeFactory::CreatePinWidget с аргументами Pin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1262–1265

```
1264 Возвращает FNodeFactory::CreatePinWidget(Pin)
```

<a id="sym-1039121"></a>

## SGraphNode::AddPin

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1267 · function

```
void SGraphNode::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

AST · строки 1267–1302

```
1269 Вызывает PinToAdd->SetOwner(SharedThis(this))
1271 Объявляет — const UEdGraphPin* PinObj = PinToAdd->GetPinObj();
1272 Объявляет — const bool bAdvancedParameter = (PinObj != nullptr) && PinObj->bAdvancedView;
1273 Если (bAdvancedParameter)
1275   Вызывает PinToAdd->SetVisibility( TAttribute<EVisibility>(PinToAdd, &SGraphPin::IsPinVisibleAsAdvanced) )
1278 Если (PinToAdd->GetDirection() == EEdGraphPinDirection::EGPD_Input)
1280   Операция — LeftNodeBox->AddSlot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(Settings->GetInputPinPadding()) [ PinToAdd ]
1288   Вызывает InputPins.Add(PinToAdd)
1290 Иначе
1292   Операция — RightNodeBox->AddSlot() .AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(Settings->GetOutputPinPadding()) [ PinToAdd ]
1300   Вызывает OutputPins.Add(PinToAdd)
```

<a id="sym-1039122"></a>

## SGraphNode::GetPins

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1309 · function

```
void SGraphNode::GetPins(TSet<TSharedRef<SWidget>> & AllPins) const
```

AST · строки 1309–1323

```
1312 Цикл — for( int32 PinIndex=0; PinIndex < this->InputPins.Num(); ++PinIndex )
1314   Вызывает AllPins.Add(InputPins[PinIndex])
1318 Цикл — for( int32 PinIndex=0; PinIndex < this->OutputPins.Num(); ++PinIndex )
1320   Вызывает AllPins.Add(OutputPins[PinIndex])
```

<a id="sym-1039123"></a>

## SGraphNode::GetPins

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1325 · function

```
void SGraphNode::GetPins(TArray<TSharedRef<SWidget>> & AllPins) const
```

AST · строки 1325–1339

```
1328 Цикл — for( int32 PinIndex=0; PinIndex < this->InputPins.Num(); ++PinIndex )
1330   Вызывает AllPins.Add(InputPins[PinIndex])
1334 Цикл — for( int32 PinIndex=0; PinIndex < this->OutputPins.Num(); ++PinIndex )
1336   Вызывает AllPins.Add(OutputPins[PinIndex])
```

<a id="sym-1039124"></a>

## SGraphNode::GetHoveredPin

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1341 · function

```
TSharedPtr<SGraphPin> SGraphNode::GetHoveredPin(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent) const
```

AST · строки 1341–1364

```
1344 Объявляет — TSet< TSharedRef<SWidget> > MyPins;
1346 Вызывает GetPins( MyPins )
1348 Объявляет — TMap<TSharedRef<SWidget>, FArrangedWidget> Result;
1350 Вызывает FindChildGeometries(MyGeometry, MyPins, Result)
1352 Если ( Result.Num() > 0 )
1354   Объявляет — FArrangedChildren ArrangedPins(EVisibility::Visible);
1355   Вызывает Result.GenerateValueArray( ArrangedPins.GetInternalArray() )
1356   Объявляет — int32 HoveredPinIndex = SWidget::FindChildUnderMouse( ArrangedPins, MouseEvent );
1357   Если ( HoveredPinIndex != INDEX_NONE )
1359     Возвращает StaticCastSharedRef<SGraphPin>(ArrangedPins[HoveredPinIndex].Widget)
1363 Возвращает TSharedPtr<SGraphPin>()
```

<a id="sym-1039125"></a>

## SGraphNode::FindWidgetForPin

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1366 · function

```
TSharedPtr<SGraphPin> SGraphNode::FindWidgetForPin(UEdGraphPin * ThePin) const
```

AST · строки 1366–1381

```
1369 Объявляет — const TArray< TSharedRef<SGraphPin> > &PinsToSearch = (ThePin->Direction == EGPD_Input) ? InputPins : OutputPins;
1372 Цикл — for( int32 PinIndex=0; PinIndex < PinsToSearch.Num(); ++PinIndex )
1374   Если ( PinsToSearch[PinIndex]->GetPinObj() == ThePin )
1376     Возвращает PinsToSearch[PinIndex]
1380 Возвращает TSharedPtr<SGraphPin>(NULL)
```

<a id="sym-1039126"></a>

## SGraphNode::PlaySpawnEffect

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1383 · function

```
void SGraphNode::PlaySpawnEffect()
```

AST · строки 1383–1386

```
1385 Вызывает SpawnAnim.Play( this->AsShared() )
```

<a id="sym-1039127"></a>

## SGraphNode::GetContentScale

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1388 · function

```
UE::Slate::FDeprecateVector2DResult SGraphNode::GetContentScale() const
```

AST · строки 1388–1392

```
1390 Объявляет — const float CurZoomValue = ZoomCurve.GetLerp();
1391 Возвращает FVector2f( CurZoomValue, CurZoomValue )
```

<a id="sym-1039128"></a>

## SGraphNode::GetColorAndOpacity

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1394 · function

```
FLinearColor SGraphNode::GetColorAndOpacity() const
```

AST · строки 1394–1397

```
1396 Возвращает FLinearColor(1,1,1,FadeCurve.GetLerp())
```

<a id="sym-1039129"></a>

## SGraphNode::GetPinLabelColorAndOpacity

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1399 · function

```
FLinearColor SGraphNode::GetPinLabelColorAndOpacity() const
```

AST · строки 1399–1402

```
1401 Возвращает FLinearColor(0,0,0,FadeCurve.GetLerp())
```

<a id="sym-1039130"></a>

## SGraphNode::SGraphNode

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1405 · function

```
SGraphNode::SGraphNode()
```

AST · строки 1405–1419

```
1406 Инициализирует — : IsEditable(true) , bProvidedComplexTooltip(false) , bRenameIsPending( false ) , ErrorColor( FLinearColor::White ) , CachedUnscaledPosition( FVector2f::ZeroVector ) , Settings( GetDefault<UGraphEditorSettings>() )
1415 Записывает в ZoomCurve значение SpawnAnim.AddCurve(0, 0.1f)
1416 Записывает в FadeCurve значение SpawnAnim.AddCurve(0.15f, 0.15f)
1417 Вызывает SpawnAnim.JumpToEnd()
```

<a id="sym-1039131"></a>

## SGraphNode::PositionThisNodeBetweenOtherNodes

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1421 · function

```
void SGraphNode::PositionThisNodeBetweenOtherNodes(const TMap<UObject *,TSharedRef<SNode>> & NodeToWidgetLookup,UEdGraphNode * PreviousNode,UEdGraphNode * NextNode,float HeightAboveWire) const
```

AST · строки 1421–1433

```
1423 Если ((PreviousNode != NULL) && (NextNode != NULL))
1425   Объявляет — TSet<UEdGraphNode*> PrevNodes;
1426   Вызывает PrevNodes.Add(PreviousNode)
1428   Объявляет — TSet<UEdGraphNode*> NextNodes;
1429   Вызывает NextNodes.Add(NextNode)
1431   Вызывает PositionThisNodeBetweenOtherNodes(NodeToWidgetLookup, PrevNodes, NextNodes, HeightAboveWire)
```

<a id="sym-1039132"></a>

## SGraphNode::PositionThisNodeBetweenOtherNodes

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1435 · function

```
void SGraphNode::PositionThisNodeBetweenOtherNodes(const TMap<UObject *,TSharedRef<SNode>> & NodeToWidgetLookup,TSet<UEdGraphNode * > & PreviousNodes,TSet<UEdGraphNode * > & NextNodes,float HeightAboveWire) const
```

AST · строки 1435–1456

```
1438 Объявляет — FVector2f PrevPos(0.0f, 0.0f);
1439 Цикл — for (auto NodeIt = PreviousNodes.CreateConstIterator(); NodeIt; ++NodeIt)
1441   Объявляет — UEdGraphNode* PreviousNode = *NodeIt;
1442   Объявляет — const FVector2f CornerPos = PreviousNode->GetPosition();
1443   Обновляет PrevPos операцией += с CornerPos + NodeToWidgetLookup.FindChecked(PreviousNode)->GetDesiredSize() * 0.5f
1447 Объявляет — FVector2f NextPos(0.0f, 0.0f);
1448 Цикл — for (auto NodeIt = NextNodes.CreateConstIterator(); NodeIt; ++NodeIt)
1450   Объявляет — UEdGraphNode* NextNode = *NodeIt;
1451   Объявляет — const FVector2f CornerPos = NextNode->GetPosition();
1452   Обновляет NextPos операцией += с CornerPos + NodeToWidgetLookup.FindChecked(NextNode)->GetDesiredSize() * 0.5f
1455 Вызывает PositionThisNodeBetweenOtherNodes(PrevPos, NextPos, HeightAboveWire)
```

<a id="sym-1039133"></a>

## SGraphNode::PositionThisNodeBetweenOtherNodes

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1458 · function

```
void SGraphNode::PositionThisNodeBetweenOtherNodes(const FVector2f & PrevPos,const FVector2f & NextPos,float HeightAboveWire) const
```

AST · строки 1458–1478

```
1460 Объявляет — const FVector2f DesiredNodeSize = GetDesiredSize();
1462 Объявляет — FVector2f DeltaPos(NextPos - PrevPos);
1463 Если (DeltaPos.IsNearlyZero())
1465   Записывает в DeltaPos значение FVector2f(10.0f, 0.0f)
1468 Объявляет — const FVector2f Normal = FVector2f(DeltaPos.Y, -DeltaPos.X).GetSafeNormal();
1470 Объявляет — const FVector2f SlidingCapsuleBias = FVector2f::ZeroVector;
1472 Объявляет — const FVector2f NewCenter = PrevPos + (0.5f * DeltaPos) + (HeightAboveWire * Normal) + SlidingCapsuleBias;
1475 Объявляет — const FVector2f NewCorner = NewCenter - (0.5f * DesiredNodeSize);
1477 Вызывает GraphNode->SetPosition(NewCorner)
```

<a id="sym-1039134"></a>

## SGraphNode::GetErrorMsgToolTip

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1480 · function

```
FText SGraphNode::GetErrorMsgToolTip() const
```

AST · строки 1480–1502

```
1482 Объявляет — FText Result = FText::GetEmpty();
1483 Если (GraphNode != nullptr)
1485   Записывает в Result значение FText::FromString(GraphNode->ErrorMsg)
1488   Если (!GraphNode->NodeUpgradeMessage.IsEmpty())
1490     Если (Result.IsEmpty())
1492       Записывает в Result значение GraphNode->NodeUpgradeMessage
1494     Иначе
1496       Записывает в Result значение FText::Format(FText::FromString(TEXT("{0}\n\n{1}")), Result, GraphNode->NodeUpgradeMessage)
1501 Возвращает Result
```

<a id="sym-1039135"></a>

## SGraphNode::VisualWarningVisibility

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1504 · function

```
EVisibility SGraphNode::VisualWarningVisibility() const
```

AST · строки 1504–1508

```
1506 Объявляет — const bool bShowVisualWarning = GraphNode && GraphNode->ShowVisualWarning();
1507 Возвращает bShowVisualWarning ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1039136"></a>

## SGraphNode::GetVisualWarningColor

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1511 · function

```
FSlateColor SGraphNode::GetVisualWarningColor() const
```

AST · строки 1511–1514

```
1513 Возвращает VisualWarningColor
```

<a id="sym-1039137"></a>

## SGraphNode::GetVisualWarningMsgToolTip

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1516 · function

```
FText SGraphNode::GetVisualWarningMsgToolTip() const
```

AST · строки 1516–1525

```
1518 Объявляет — FText Result = FText::GetEmpty();
1519 Если (GraphNode != nullptr)
1521   Записывает в Result значение GraphNode->GetVisualWarningTooltipText()
1524 Возвращает Result
```

<a id="sym-1039138"></a>

## SGraphNode::IsNameReadOnly

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1528 · function

```
bool SGraphNode::IsNameReadOnly() const
```

AST · строки 1528–1531

```
1530 Возвращает (!GraphNode->GetCanRenameNode() || !IsNodeEditable())
```

<a id="sym-1039139"></a>

## SGraphNode::OnVerifyNameTextChanged

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1533 · function

```
bool SGraphNode::OnVerifyNameTextChanged(const FText & InText,FText & OutErrorMessage)
```

AST · строки 1533–1551

```
1535 Объявляет — bool bValid(true);
1537 Если ((GetEditableNodeTitle() != InText.ToString()) && OnVerifyTextCommit.IsBound())
1539   Записывает в bValid значение OnVerifyTextCommit.Execute(InText, GraphNode, OutErrorMessage)
1542 Если ( OutErrorMessage.IsEmpty() )
1544   Записывает в OutErrorMessage значение FText::FromString(TEXT("Error"))
1550 Возвращает bValid
```

<a id="sym-1039140"></a>

## SGraphNode::OnNameTextCommited

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1553 · function

```
void SGraphNode::OnNameTextCommited(const FText & InText,ETextCommit::Type CommitInfo)
```

AST · строки 1553–1562

```
1555 Вызывает OnTextCommitted.ExecuteIfBound(InText, CommitInfo, GraphNode)
1557 Вызывает UpdateErrorInfo()
1558 Если (ErrorReporting.IsValid())
1560   Вызывает ErrorReporting->SetError(ErrorMsg)
```

<a id="sym-1039141"></a>

## SGraphNode::RequestRename

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1564 · function

```
void SGraphNode::RequestRename()
```

AST · строки 1564–1570

```
1566 Если ((GraphNode != nullptr) && GraphNode->GetCanRenameNode())
1568   Записывает в bRenameIsPending значение true
```

<a id="sym-1039142"></a>

## SGraphNode::ApplyRename

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1572 · function

```
void SGraphNode::ApplyRename()
```

AST · строки 1572–1579

```
1574 Если (bRenameIsPending)
1576   Записывает в bRenameIsPending значение false
1577   Вызывает InlineEditableText->EnterEditingMode()
```

<a id="sym-1039143"></a>

## SGraphNode::CancelRename

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1581 · function

```
void SGraphNode::CancelRename()
```

AST · строки 1581–1590

```
1583 Если (InlineEditableText.IsValid())
1585   Если (InlineEditableText->IsInEditMode())
1587     Вызывает InlineEditableText->ExitEditingMode()
```

<a id="sym-1039144"></a>

## SGraphNode::GetTitleRect

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1592 · function

```
FSlateRect SGraphNode::GetTitleRect() const
```

AST · строки 1592–1598

```
1594 Объявляет — const FVector2f NodePosition = GetPosition2f();
1595 Объявляет — const FVector2f NodeSize = GraphNode ? InlineEditableText->GetDesiredSize() : GetDesiredSize();
1597 Возвращает FSlateRect( NodePosition.X, NodePosition.Y + NodeSize.Y, NodePosition.X + NodeSize.X, NodePosition.Y )
```

<a id="sym-1039145"></a>

## SGraphNode::NotifyDisallowedPinConnection

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1600 · function

```
void SGraphNode::NotifyDisallowedPinConnection(const UEdGraphPin * PinA,const UEdGraphPin * PinB) const
```

Передаёт управление OnDisallowedPinConnection.ExecuteIfBound с аргументами PinA, PinB. Сам вызов записан как отдельная инструкция.

AST · строки 1600–1603

```
1602 Вызывает OnDisallowedPinConnection.ExecuteIfBound(PinA, PinB)
```

<a id="sym-1039146"></a>

## SGraphNode::UseLowDetailNodeTitles

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1605 · function

```
bool SGraphNode::UseLowDetailNodeTitles() const
```

AST · строки 1605–1616

```
1607 Если (InlineEditableText.IsValid())
1609   Если (const SGraphPanel* MyOwnerPanel = GetOwnerPanel().Get())
1611     Возвращает (MyOwnerPanel->GetCurrentLOD() <= EGraphRenderingLOD::LowestDetail) && !InlineEditableText->IsInEditMode()
1615 Возвращает false
```

<a id="sym-1039147"></a>

## SGraphNode::AddPinButtonContent

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1618 · function

```
TSharedRef<SWidget> SGraphNode::AddPinButtonContent(FText PinText,FText PinTooltipText,bool bRightSide,FString DocumentationExcerpt,TSharedPtr<SToolTip> CustomTooltip)
```

AST · строки 1618–1688

```
1620 Объявляет — TSharedPtr<SWidget> ButtonContent;
1621 Если (bRightSide)
1623   Операция — SAssignNew(ButtonContent, SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(PinText) .ColorAndOpacity(FLinearColor::White) ] +SHorizontalBox::Slot() .AutoWidth() . VAlign(VAlign_Center) . Padding( 7,0,0,0 ) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Icons.PlusCircle"))) ]
1641 Иначе
1643   Операция — SAssignNew(ButtonContent, SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() . VAlign(VAlign_Center) . Padding( 0,0,7,0 ) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Icons.PlusCircle"))) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(PinText) .ColorAndOpacity(FLinearColor::White) ]
1662 Объявляет — TSharedPtr<SToolTip> Tooltip;
1664 Если (CustomTooltip.IsValid())
1666   Записывает в Tooltip значение CustomTooltip
1668 Иначе
1668   Если (!DocumentationExcerpt.IsEmpty())
1670     Записывает в Tooltip значение IDocumentation::Get()->CreateToolTip( PinTooltipText, NULL, GraphNode->GetDocumentationLink(), DocumentationExcerpt )
1673 Объявляет — TSharedRef<SButton> AddPinButton = SNew(SButton) .ContentPadding(0.0f) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) .OnClicked( this, &SGraphNode::OnAddPin ) .IsEnabled( this, &SGraphNode::IsNodeEditable ) .ToolTipText(PinTooltipText) .ToolTip(Tooltip) .Visibility(this, &SGraphNode::IsAddPinButtonVisible) [ ButtonContent.ToSharedRef() ];
1685 Вызывает AddPinButton->SetCursor( EMouseCursor::Hand )
1687 Возвращает AddPinButton
```

<a id="sym-1039148"></a>

## SGraphNode::IsAddPinButtonVisible

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1690 · function

```
EVisibility SGraphNode::IsAddPinButtonVisible() const
```

AST · строки 1690–1701

```
1692 Объявляет — bool bIsHidden = false;
1693 Объявляет — auto OwnerGraphPanel = OwnerGraphPanelPtr.Pin();
1694 Если (OwnerGraphPanel.IsValid())
1696   Обновляет bIsHidden операцией |= с (SGraphEditor::EPinVisibility::Pin_Show != OwnerGraphPanel->GetPinVisibility())
1697   Обновляет bIsHidden операцией |= с (OwnerGraphPanel->GetCurrentLOD() <= EGraphRenderingLOD::LowDetail)
1700 Возвращает bIsHidden ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1039149"></a>

## SGraphNode::PopulateMetaTag

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1703 · function

```
void SGraphNode::PopulateMetaTag(FGraphNodeMetaData * TagMeta) const
```

AST · строки 1703–1715

```
1705 Если (GraphNode && TagMeta)
1708   Объявляет — UObject* OutermostObject = GraphNode->GetOutermostObject();
1709   Вызывает check(OutermostObject)
1710   Записывает в TagMeta->Tag значение FName(*FString::Printf(TEXT("GraphNode_%s_%s"), *OutermostObject->GetFullName(), *GraphNode->NodeGuid.ToString()))
1711   Записывает в TagMeta->OuterName значение OutermostObject->GetFullName()
1712   Записывает в TagMeta->GUID значение GraphNode->NodeGuid
1713   Записывает в TagMeta->FriendlyName значение FString::Printf(TEXT("%s in %s"), *GraphNode->GetNodeTitle(ENodeTitleType::ListView).ToString(), *TagMeta->OuterName)
```

<a id="sym-1039150"></a>

## SGraphNode::GetCurrentLOD

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1717 · function

```
EGraphRenderingLOD::Type SGraphNode::GetCurrentLOD() const
```

AST · строки 1717–1720

```
1719 Возвращает OwnerGraphPanelPtr.IsValid() ? OwnerGraphPanelPtr.Pin()->GetCurrentLOD() : EGraphRenderingLOD::DefaultDetail
```

<a id="sym-1039151"></a>

## SGraphNode::RefreshErrorInfo

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1722 · function

```
void SGraphNode::RefreshErrorInfo()
```

Передаёт управление SetupErrorReporting без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1722–1725

```
1724 Вызывает SetupErrorReporting()
```

<a id="sym-1039152"></a>

## SGraphNode::InvalidateGraphData

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1727 · function

```
void SGraphNode::InvalidateGraphData()
```

AST · строки 1727–1749

```
1729 Объявляет — TSharedPtr<SGraphPanel> OwnerGraphPanel = OwnerGraphPanelPtr.Pin();
1730 Объявляет — auto InvalidateGraphPinDataLambda = [&OwnerGraphPanel](TSharedRef<SGraphPin>& Pin) { Pin->InvalidateGraphData(); // Ensure that the graph panel's current marked pin reference is cleared if it equates to one of the pins being invalidated. if (OwnerGraphPanel.IsValid() && OwnerGraphPanel->MarkedPin.IsValid() && OwnerGraphPanel->MarkedPin.HasSameObject(&Pin.Get())) { OwnerGraphPanel->MarkedPin.Reset(); } };
1741 Перебор — for (TSharedRef<SGraphPin>& Pin : InputPins)
1743   Вызывает InvalidateGraphPinDataLambda(Pin)
1745 Перебор — for (TSharedRef<SGraphPin>& Pin : OutputPins)
1747   Вызывает InvalidateGraphPinDataLambda(Pin)
```

<a id="sym-1039153"></a>

## SGraphNode::InvalidateGraphData::__anon6b3565090102

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1731 · function

```
SGraphNode::InvalidateGraphData::__anon6b3565090102(TSharedRef<SGraphPin>& Pin)
```

Лямбда AST · строки 1731–1739

```
1730 Захват лямбды — [&OwnerGraphPanel]
1732 Вызывает Pin->InvalidateGraphData()
1735 Если (OwnerGraphPanel.IsValid() && OwnerGraphPanel->MarkedPin.IsValid() && OwnerGraphPanel->MarkedPin.HasSameObject(&Pin.Get()))
1737   Вызывает OwnerGraphPanel->MarkedPin.Reset()
```

<a id="sym-1039154"></a>

## SGraphNode::CreateIconWidget

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1751 · function

```
TSharedRef<SWidget> SGraphNode::CreateIconWidget()
```

AST · строки 1751–1764

```
1754 Записывает в IconColor значение FLinearColor::White
1755 Объявляет — const FSlateBrush* IconBrush = nullptr;
1756 Если (GraphNode != nullptr && GraphNode->ShowPaletteIconOnNode())
1758   Записывает в IconBrush значение GraphNode->GetIconAndTint(IconColor).GetOptionalIcon()
1761 Возвращает SNew(SImage) .Image(IconBrush) .ColorAndOpacity(this, &SGraphNode::GetNodeTitleIconColor)
```

<a id="sym-1039155"></a>

## SGraphNode::GetArrangedSnappedChildNodes

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1766 · function

```
TArray<FArrangedWidget> SGraphNode::GetArrangedSnappedChildNodes(const FGeometry & Geometry)
```

AST · строки 1766–1788

```
1768 Объявляет — TArray<FArrangedWidget> FinalResult;
1769 Объявляет — TSet< TSharedRef<SWidget> > MyPins;
1771 Вызывает GetPins( MyPins )
1773 Объявляет — TMap<TSharedRef<SWidget>, FArrangedWidget> Result;
1774 Вызывает FindChildGeometries(Geometry, MyPins, Result)
1777 Перебор — for(const TPair<TSharedRef<SWidget>, FArrangedWidget>& ArrangedPin : Result)
1779   Объявляет — TSharedRef<SGraphPin> AsPin = StaticCastSharedRef<SGraphPin>(ArrangedPin.Key);
1780   Объявляет — TOptional<FArrangedWidget> ChildNode = AsPin->GetArrangedSnappedChildNode(ArrangedPin.Value.Geometry);
1781   Если (ChildNode.IsSet())
1783     Вызывает FinalResult.Emplace(MoveTemp(ChildNode.GetValue()))
1787 Возвращает FinalResult
```

<a id="sym-1039156"></a>

## SGraphNode::GetSnappedChildForPosition

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1790 · function

```
TSharedPtr<SGraphNode> SGraphNode::GetSnappedChildForPosition(const FGeometry & Geometry,const FVector2f & Position,FVector2f & OutPositionInNode)
```

AST · строки 1790–1843

```
1793 Если (ControlFlowSequence)
1795   Объявляет — FChildren* ControlFlowChildren = ControlFlowSequence->GetChildren();
1796   Если (ControlFlowChildren->Num() > 1)
1798     Объявляет — TSet< TSharedRef<SWidget> > SubNodes;
1799     Цикл — for(int32 I = 1; I < ControlFlowChildren->Num(); ++I)
1801       Вызывает SubNodes.Add( ControlFlowChildren->GetChildAt(I) )
1803     Объявляет — TMap<TSharedRef<SWidget>, FArrangedWidget> Result;
1804     Вызывает FindChildGeometries(Geometry, SubNodes, Result)
1806     Перебор — for( const TPair<TSharedRef<SWidget>, FArrangedWidget>& SubNode : Result)
1808       Если (SubNode.Value.Geometry.IsUnderLocation( Position ))
1810         Возвращает StaticCastSharedRef<SGraphNode>(SubNode.Key)->GetSnappedChildForPosition(SubNode.Value.Geometry, Position, OutPositionInNode)
1816 Объявляет — TSet< TSharedRef<SWidget> > MyPins;
1818 Вызывает GetPins( MyPins )
1821 Объявляет — TMap<TSharedRef<SWidget>, FArrangedWidget> Result;
1822 Вызывает FindChildGeometries(Geometry, MyPins, Result)
1824 Если ( Result.Num() > 0 )
1826   Объявляет — FArrangedChildren ArrangedPins(EVisibility::Visible);
1827   Вызывает Result.GenerateValueArray( ArrangedPins.GetInternalArray() )
1828   Объявляет — int32 HoveredPinIndex = SWidget::FindChildUnderPosition( ArrangedPins, Position );
1829   Если ( HoveredPinIndex != INDEX_NONE )
1831     Объявляет — TSharedRef<SGraphPin> HoveredPin = StaticCastSharedRef<SGraphPin>( ArrangedPins[HoveredPinIndex].Widget);
1834     Объявляет — TSharedPtr<SGraphNode> NodeSnappedToPin = HoveredPin->GetSnappedChildForPosition(ArrangedPins[HoveredPinIndex].Geometry, Position, OutPositionInNode);
1835     Если (NodeSnappedToPin)
1837       Возвращает NodeSnappedToPin
1841 Записывает в OutPositionInNode значение Geometry.AbsoluteToLocal(Position)
1842 Возвращает StaticCastSharedRef<SGraphNode>(AsShared())
```

<a id="sym-1039157"></a>

## SGraphNode::GetNodeGeometry

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1845 · function

```
FGeometry SGraphNode::GetNodeGeometry(const FGeometry & Geometry) const
```

AST · строки 1845–1860

```
1848 Если (ControlFlowSequence )
1850   Объявляет — TMap<TSharedRef<SWidget>, FArrangedWidget> Result;
1851   Вызывает FindChildGeometries(Geometry, {ControlFlowSequence->GetChildren()->GetChildAt(0)}, Result)
1853   Если ( Result.Num() > 0 )
1855     Объявляет — TMap<TSharedRef<SWidget>, FArrangedWidget>::TIterator Begin(Result);
1856     Возвращает Begin->Value.Geometry
1859 Возвращает Geometry
```

<a id="sym-1039158"></a>

## SGraphNode::DrawChildrenNodeShadow

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1862 · function

```
void SGraphNode::DrawChildrenNodeShadow(const FGraphPanelSelectionSet & SelectionSet,FSlateWindowElementList & OutDrawElements,int32 NodeShadowsLayerId,const FGeometry & Geometry,FLinearColor Color)
```

AST · строки 1862–1914

```
1864 Объявляет — const FVector2f NodeShadowSize = UE::Slate::CastToVector2f(GetDefault<UGraphEditorSettings>()->GetShadowDeltaSize());
1865 Объявляет — const FSlateBrush* ShadowBrush = GetShadowBrush(SelectionSet.Contains(GraphNode));
1866 Если (ShadowBrush == nullptr)
1868   Завершает вызов без значения
1870 Объявляет — FGeometry ChildGeometry = GetNodeGeometry(Geometry);
1871 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, NodeShadowsLayerId, ChildGeometry.ToInflatedPaintGeometry(NodeShadowSize), ShadowBrush, ESlateDrawEffect::None, Color )
1880 Объявляет — TArray<FArrangedWidget> AllDataPinChildren = GetArrangedSnappedChildNodes(Geometry);
1881 Перебор — for(const FArrangedWidget& DataPinNode : AllDataPinChildren)
1884   Вызывает StaticCastSharedRef<SGraphNode>(DataPinNode.Widget)->DrawChildrenNodeShadow(SelectionSet, OutDrawElements, NodeShadowsLayerId, DataPinNode.Geometry, Color)
1887 Если (!ControlFlowSequence)
1889   Завершает вызов без значения
1892 Объявляет — FChildren* ControlFlowChildren = ControlFlowSequence->GetChildren();
1893 Если (ControlFlowChildren->Num() <= 1)
1895   Завершает вызов без значения
1898 Объявляет — TSet< TSharedRef<SWidget> > SubNodes;
1899 Цикл — for(int32 I = 1; I < ControlFlowChildren->Num(); ++I)
1901   Вызывает SubNodes.Add( ControlFlowChildren->GetChildAt(I) )
1903 Объявляет — TMap<TSharedRef<SWidget>, FArrangedWidget> Result;
1904 Вызывает FindChildGeometries(Geometry, SubNodes, Result)
1906 Если ( Result.Num() > 0 )
1908   Перебор — for( const TPair<TSharedRef<SWidget>, FArrangedWidget>& SubNode : Result)
1910     Объявляет — TSharedRef<SGraphNode> ChildNode = StaticCastSharedRef<SGraphNode>(SubNode.Key);
1911     Вызывает ChildNode->DrawChildrenNodeShadow(SelectionSet, OutDrawElements, NodeShadowsLayerId, SubNode.Value.Geometry, Color)
```

<a id="sym-1039159"></a>

## SGraphNode::GetPinsIncludingSnappedChildren

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1916 · function

```
void SGraphNode::GetPinsIncludingSnappedChildren(TSet<TSharedRef<SWidget>> & AllPins) const
```

AST · строки 1916–1921

```
1918 Вызывает ForEachPinOnSnappedChild([&AllPins](const TSharedRef<SGraphPin>& GraphPin) { AllPins.Add(GraphPin); })
```

<a id="sym-1039160"></a>

## SGraphNode::GetPinsIncludingSnappedChildren::__anon6b3565090202

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1918 · function

```
SGraphNode::GetPinsIncludingSnappedChildren::__anon6b3565090202(const TSharedRef<SGraphPin>& GraphPin)
```

Лямбда AST · строки 1918–1920

```
1918 Захват лямбды — [&AllPins]
1919 Вызывает AllPins.Add(GraphPin)
```

<a id="sym-1039161"></a>

## SGraphNode::GetPinsToDraw

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1923 · function

```
void SGraphNode::GetPinsToDraw(TSet<TSharedRef<SWidget>> & AllPins) const
```

AST · строки 1923–1931

```
1925 Вызывает ForEachPinOnSnappedChild([&AllPins](const TSharedRef<SGraphPin>& GraphPin) { if(!GraphPin->IsSnapped()) { AllPins.Add(GraphPin); } })
```

<a id="sym-1039162"></a>

## SGraphNode::GetPinsToDraw::__anon6b3565090302

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1925 · function

```
SGraphNode::GetPinsToDraw::__anon6b3565090302(const TSharedRef<SGraphPin>& GraphPin)
```

Лямбда AST · строки 1925–1930

```
1925 Захват лямбды — [&AllPins]
1926 Если (!GraphPin->IsSnapped())
1928   Вызывает AllPins.Add(GraphPin)
```

<a id="sym-1039163"></a>

## SGraphNode::ForEachNodeIncludingChildren

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1933 · function

```
void SGraphNode::ForEachNodeIncludingChildren(TFunctionRef<void (const TSharedRef<SGraphNode> &)> Ftor)
```

AST · строки 1933–1938

```
1935 Вызывает Ftor(StaticCastSharedRef<SGraphNode>(AsShared()))
1936 Вызывает ForEachNodeSnappedToControlFlowPin( Ftor )
1937 Вызывает ForEachNodeSnappedToDataPin(Ftor)
```

<a id="sym-1039164"></a>

## SGraphNode::ForEachPinOnSnappedChild

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1940 · function

```
void SGraphNode::ForEachPinOnSnappedChild(TFunctionRef<void (const TSharedRef<SGraphPin> &)> Ftor) const
```

AST · строки 1940–1966

```
1942 Перебор — for( TSharedRef<SGraphPin> InputPin : InputPins )
1944   Вызывает Ftor(InputPin)
1945   Объявляет — TSharedPtr<SGraphNode> SnappedNode = InputPin->GetSnappedNode();
1946   Если (SnappedNode)
1948     Вызывает SnappedNode->ForEachPinOnSnappedChild(Ftor)
1952 Перебор — for( TSharedRef<SGraphPin> OutputPin : OutputPins )
1954   Вызывает Ftor(OutputPin)
1955   Объявляет — TSharedPtr<SGraphNode> SnappedNode = OutputPin->GetSnappedNode();
1956   Если (SnappedNode)
1958     Вызывает SnappedNode->ForEachPinOnSnappedChild(Ftor)
1963 Вызывает ForEachNodeSnappedToControlFlowPin([Ftor](const TSharedRef<SGraphNode>& AttachedNode) { AttachedNode->ForEachPinOnSnappedChild(Ftor); })
```

<a id="sym-1039165"></a>

## SGraphNode::ForEachPinOnSnappedChild::__anon6b3565090402

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1963 · function

```
SGraphNode::ForEachPinOnSnappedChild::__anon6b3565090402(const TSharedRef<SGraphNode>& AttachedNode)
```

Лямбда AST · строки 1963–1965

```
1963 Захват лямбды — [Ftor]
1964 Вызывает AttachedNode->ForEachPinOnSnappedChild(Ftor)
```

<a id="sym-1039166"></a>

## SGraphNode::ForEachNodeSnappedToControlFlowPin

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1968 · function

```
void SGraphNode::ForEachNodeSnappedToControlFlowPin(TFunctionRef<void (const TSharedRef<SGraphNode> &)> Ftor) const
```

AST · строки 1968–1985

```
1970 Если (!ControlFlowSequence)
1972   Завершает вызов без значения
1975 Объявляет — FChildren* ControlFlowChildren = ControlFlowSequence->GetChildren();
1976 Если (ControlFlowChildren->Num() <= 1)
1978   Завершает вызов без значения
1981 Цикл — for(int32 I = 1; I < ControlFlowChildren->Num(); ++I)
1983   Вызывает StaticCastSharedRef<SGraphNode>(ControlFlowChildren->GetChildAt(I))->ForEachNodeIncludingChildren(Ftor)
```

<a id="sym-1039167"></a>

## SGraphNode::ForEachNodeSnappedToDataPin

Source/Editor/GraphEditor/Private/SGraphNode.cpp, строка 1987 · function

```
void SGraphNode::ForEachNodeSnappedToDataPin(TFunctionRef<void (const TSharedRef<SGraphNode> &)> Ftor) const
```

AST · строки 1987–2006

```
1989 Перебор — for( TSharedRef<SGraphPin> InputPin : InputPins )
1991   Объявляет — TSharedPtr<SGraphNode> SnappedNode = InputPin->GetSnappedNode();
1992   Если (SnappedNode)
1994     Вызывает SnappedNode->ForEachNodeIncludingChildren(Ftor)
1998 Перебор — for( TSharedRef<SGraphPin> OutputPin : OutputPins )
2000   Объявляет — TSharedPtr<SGraphNode> SnappedNode = OutputPin->GetSnappedNode();
2001   Если (SnappedNode)
2003     Вызывает SnappedNode->ForEachNodeIncludingChildren(Ftor)
```

<a id="sym-1039168"></a>

## SGraphNodeComment::Construct

Source/Editor/GraphEditor/Private/SGraphNodeComment.cpp, строка 70 · function

```
void SGraphNodeComment::Construct(const FArguments & InArgs,UEdGraphNode_Comment * InNode)
```

AST · строки 70–95

```
72 Записывает в this->GraphNode значение InNode
73 Записывает в this->bIsSelected значение false
77 Записывает в ZoomCurve значение SpawnAnim.AddCurve(0, 0.1f)
78 Записывает в FadeCurve значение SpawnAnim.AddCurve(0.15f, 0.15f)
82 Записывает в CachedCommentTitle значение GetNodeComment()
83 Записывает в CachedWidth значение InNode->NodeWidth
85 Вызывает this->UpdateGraphNode()
88 Записывает в UserSize значение InNode->GetSize()
91 Вызывает CacheDesiredSize(1.0f)
93 Записывает в MouseZone значение CRWZ_NotInWindow
94 Записывает в bUserIsDragging значение false
```

<a id="sym-1039169"></a>

## SGraphNodeComment::Tick

Source/Editor/GraphEditor/Private/SGraphNodeComment.cpp, строка 97 · function

```
void SGraphNodeComment::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 97–124

```
99 Вызывает SGraphNode::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
101 Объявляет — const FString CurrentCommentTitle = GetNodeComment();
102 Если (CurrentCommentTitle != CachedCommentTitle)
104   Записывает в CachedCommentTitle значение CurrentCommentTitle
107 Объявляет — const int32 CurrentWidth = static_cast<int32>(UserSize.X);
108 Если (CurrentWidth != CachedWidth)
110   Записывает в CachedWidth значение CurrentWidth
113 Объявляет — UEdGraphNode_Comment* CommentNode = CastChecked<UEdGraphNode_Comment>(GraphNode);
114 Если (bCachedBubbleVisibility != CommentNode->bCommentBubbleVisible_InDetailsPanel)
116   Вызывает CommentBubble->UpdateBubble()
117   Записывает в bCachedBubbleVisibility значение CommentNode->bCommentBubbleVisible_InDetailsPanel
120 Если (CachedFontSize != CommentNode->GetFontSize())
122   Вызывает UpdateGraphNode()
```

<a id="sym-1039170"></a>

## SGraphNodeComment::OnDrop

Source/Editor/GraphEditor/Private/SGraphNodeComment.cpp, строка 126 · function

```
FReply SGraphNodeComment::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает FReply::Unhandled()
```

<a id="sym-1039171"></a>

## SGraphNodeComment::OnDragEnter

Source/Editor/GraphEditor/Private/SGraphNodeComment.cpp, строка 131 · function

```
void SGraphNodeComment::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 131–134

```
132 Пустое тело функции.
```

<a id="sym-1039172"></a>

## SGraphNodeComment::GetWrapAt

Source/Editor/GraphEditor/Private/SGraphNodeComment.cpp, строка 136 · function

```
float SGraphNodeComment::GetWrapAt() const
```

AST · строки 136–139

```
138 Возвращает static_cast<float>(CachedWidth) - 32.0f
```

<a id="sym-1039173"></a>

## SGraphNodeComment::IsNameReadOnly

Source/Editor/GraphEditor/Private/SGraphNodeComment.cpp, строка 141 · function

```
bool SGraphNodeComment::IsNameReadOnly() const
```

AST · строки 141–144

```
143 Возвращает !IsEditable.Get() || SGraphNode::IsNameReadOnly()
```

<a id="sym-1039174"></a>

## SGraphNodeComment::UpdateGraphNode

Source/Editor/GraphEditor/Private/SGraphNodeComment.cpp, строка 146 · function

```
void SGraphNodeComment::UpdateGraphNode()
```

AST · строки 146–248

```
149 Вызывает InputPins.Empty()
150 Вызывает OutputPins.Empty()
153 Вызывает RightNodeBox.Reset()
154 Вызывает LeftNodeBox.Reset()
157 Объявляет — UEdGraphNode_Comment* CommentNode = CastChecked<UEdGraphNode_Comment>(GraphNode);
158 Записывает в bCachedBubbleVisibility значение CommentNode->bCommentBubbleVisible_InDetailsPanel
160 Вызывает SetupErrorReporting()
163 Объявляет — FGraphNodeMetaData TagMeta(TEXT("Graphnode"));
164 Вызывает PopulateMetaTag(&TagMeta)
166 Записывает в CachedFontSize значение CommentNode->GetFontSize()
168 Записывает в CommentStyle значение FAppStyle::Get().GetWidgetStyle<FInlineEditableTextBlockStyle>("Graph.CommentBlock.TitleInlineEditableText")
169 Записывает в CommentStyle.EditableTextBoxStyle.TextStyle.Font.Size значение static_cast<float>(CachedFontSize)
170 Записывает в CommentStyle.TextStyle.Font.Size значение static_cast<float>(CachedFontSize)
172 Операция — this->GetOrAddSlot( ENodeZone::Center ) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("Kismet.Comment.Background") ) .ColorAndOpacity( FLinearColor::White ) .BorderBackgroundColor( this, &SGraphNodeComment::GetCommentBodyColor ) .Padding( FMargin(3.0f) ) .AddMetaData<FGraphNodeMetaData>(TagMeta) [ SNew(SVerticalBox) .ToolTipText( this, &SGraphNode::GetNodeTooltip ) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SAssignNew(TitleBar, SBorder) .BorderImage( FAppStyle::GetBrush("Graph.Node.TitleBackground") ) .BorderBackgroundColor( this, &SGraphNodeComment::GetCommentTitleBarColor ) .Padding( FMargin(10,5,5,3) ) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SAssignNew(InlineEditableText, SInlineEditableTextBlock) .Style( &CommentStyle ) .Text( this, &SGraphNodeComment::GetEditableNodeTitleAsText ) .OnVerifyTextChanged(this, &SGraphNodeComment::OnVerifyNameTextChanged) .OnTextCommitted(this, &SGraphNodeComment::OnNameTextCommited) .IsReadOnly( this, &SGraphNodeComment::IsNameReadOnly ) .IsSelected( this, &SGraphNodeComment::IsSelectedExclusively ) .WrapTextAt( this, &SGraphNodeComment::GetWrapAt ) .MultiLine(true) .ModiferKeyForNewLine(EModifierKey::Shift) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(1.0f) [ ErrorReporting->AsWidget() ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ // NODE CONTENT AREA SNew(SBorder) .BorderImage( FAppStyle::GetBrush("NoBorder") ) ] ] ]
228 Записывает в CommentBubble значение SNew(SCommentBubble) .GraphNode(GraphNode) .Text(this, &SGraphNodeComment::GetNodeComment) .OnTextCommitted(this, &SGraphNodeComment::OnNameTextCommited) .ColorAndOpacity(this, &SGraphNodeComment::GetCommentBubbleColor ) .AllowPinning(true) .EnableTitleBarBubble(false) .EnableBubbleCtrls(false) .GraphLOD(this, &SGraphNode::GetCurrentLOD) .InvertLODCulling(true) .IsGraphNodeHovered(this, &SGraphNode::IsHovered)
240 Операция — GetOrAddSlot(ENodeZone::TopCenter) .SlotOffset2f(TAttribute<FVector2f>(CommentBubble.Get(), &SCommentBubble::GetOffset2f)) .SlotSize2f(TAttribute<FVector2f>(CommentBubble.Get(), &SCommentBubble::GetSize2f)) .AllowScaling(TAttribute<bool>(CommentBubble.Get(), &SCommentBubble::IsScalingAllowed)) .VAlign(VAlign_Top) [ CommentBubble.ToSharedRef() ]
```

<a id="sym-1039175"></a>

## SGraphNodeComment::ComputeDesiredSize

Source/Editor/GraphEditor/Private/SGraphNodeComment.cpp, строка 250 · function

```
FVector2D SGraphNodeComment::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами UserSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает FVector2D(UserSize)
```

<a id="sym-1039176"></a>

## SGraphNodeComment::GetNodeComment

Source/Editor/GraphEditor/Private/SGraphNodeComment.cpp, строка 255 · function

```
FString SGraphNodeComment::GetNodeComment() const
```

AST · строки 255–259

```
257 Объявляет — const FString Title = GetEditableNodeTitle();
257 Операция — ;
258 Возвращает Title
```

<a id="sym-1039177"></a>

## SGraphNodeComment::OnMouseButtonDoubleClick

Source/Editor/GraphEditor/Private/SGraphNodeComment.cpp, строка 261 · function

```
FReply SGraphNodeComment::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 261–282

```
264 Если (FindMouseZone(InMyGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition())) == CRWZ_TitleBar && IsEditable.Get())
267   Вызывает RequestRename()
270   Если (!HasKeyboardFocus())
272     Вызывает FSlateApplication::Get().SetKeyboardFocus(SharedThis(this), EFocusCause::SetDirectly)
275   Возвращает FReply::Handled()
277 Иначе
280   Возвращает FReply::Unhandled()
```

<a id="sym-1039178"></a>

## SGraphNodeComment::OnMouseButtonUp

Source/Editor/GraphEditor/Private/SGraphNodeComment.cpp, строка 284 · function

```
FReply SGraphNodeComment::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 284–306

```
286 Если ( (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton) && bUserIsDragging )
288   Записывает в bUserIsDragging значение false
291   Записывает в UserSize.X значение FMath::RoundToFloat(UserSize.X)
292   Записывает в UserSize.Y значение FMath::RoundToFloat(UserSize.Y)
294   Вызывает GetNodeObj()->ResizeNode(UserSize)
295   Вызывает Invalidate(EInvalidateWidgetReason::Prepass)
298   Вызывает ResizeTransactionPtr.Reset()
301   Вызывает HandleSelection( bIsSelected, true )
303   Возвращает FReply::Handled().ReleaseMouseCapture()
305 Возвращает FReply::Unhandled()
```

<a id="sym-1039179"></a>

## SGraphNodeComment::GetSortDepth

Source/Editor/GraphEditor/Private/SGraphNodeComment.cpp, строка 308 · function

```
int32 SGraphNodeComment::GetSortDepth() const
```

AST · строки 308–312

```
310 Объявляет — UEdGraphNode_Comment* CommentNode = Cast<UEdGraphNode_Comment>( GraphNode );
311 Возвращает CommentNode ? CommentNode->CommentDepth : -1
```

<a id="sym-1039180"></a>

## SGraphNodeComment::HandleSelection

Source/Editor/GraphEditor/Private/SGraphNodeComment.cpp, строка 314 · function

```
void SGraphNodeComment::HandleSelection(bool bSelected,bool bUpdateNodesUnderComment) const
```

AST · строки 314–347

```
316 Объявляет — const FVector2f NodeSize = GetDesiredSize();
318 Если ( !NodeSize.IsZero() )
320   Если ((!this->bIsSelected && bSelected) || bUpdateNodesUnderComment)
322     Объявляет — SGraphNodeComment* Comment = const_cast<SGraphNodeComment*> (this);
323     Объявляет — UEdGraphNode_Comment* CommentNode = Cast<UEdGraphNode_Comment>(GraphNode);
324     Если (CommentNode)
326       Объявляет — TSharedPtr<SGraphPanel> Panel = Comment->GetOwnerPanel();
327       Объявляет — FChildren* PanelChildren = Panel->GetManagedChildren();
328       Объявляет — int32 NumChildren = PanelChildren->Num();
329       Вызывает CommentNode->ClearNodesUnderComment()
331       Цикл — for ( int32 NodeIndex=0; NodeIndex < NumChildren; ++NodeIndex )
333         Объявляет — const TSharedRef<SGraphNode> SomeNodeWidget = StaticCastSharedRef<SGraphNode>(PanelChildren->GetChildAt(NodeIndex));
334         Объявляет — UObject* GraphObject = SomeNodeWidget->GetObjectBeingDisplayed();
335         Если (GraphObject != CommentNode)
337           Если (IsNodeUnderComment(CommentNode, SomeNodeWidget))
339             Вызывает CommentNode->AddNodeUnderComment(GraphObject)
345   Записывает в bIsSelected значение bSelected
```

<a id="sym-1039181"></a>

## SGraphNodeComment::IsNodeUnderComment

Source/Editor/GraphEditor/Private/SGraphNodeComment.cpp, строка 349 · function

```
bool SGraphNodeComment::IsNodeUnderComment(UEdGraphNode_Comment * InCommentNode,const TSharedRef<SGraphNode> InNodeWidget) const
```

AST · строки 349–360

```
351 Объявляет — const FVector2f NodePosition = GetPosition2f();
352 Объявляет — const FVector2f NodeSize = GetDesiredSize();
353 Объявляет — const FSlateRect CommentRect(NodePosition.X, NodePosition.Y, NodePosition.X + NodeSize.X, NodePosition.Y + NodeSize.Y);
355 Объявляет — const FVector2f InNodePosition = InNodeWidget->GetPosition2f();
356 Объявляет — const FVector2f InNodeSize = InNodeWidget->GetDesiredSize();
358 Объявляет — const FSlateRect NodeGeometryGraphSpace(InNodePosition.X, InNodePosition.Y, InNodePosition.X + InNodeSize.X, InNodePosition.Y + InNodeSize.Y);
359 Возвращает FSlateRect::IsRectangleContained(CommentRect, NodeGeometryGraphSpace)
```

<a id="sym-1039182"></a>

## SGraphNodeComment::GetShadowBrush

Source/Editor/GraphEditor/Private/SGraphNodeComment.cpp, строка 362 · function

```
const FSlateBrush * SGraphNodeComment::GetShadowBrush(bool bSelected) const
```

AST · строки 362–366

```
364 Вызывает HandleSelection(bSelected)
365 Возвращает SGraphNode::GetShadowBrush(bSelected)
```

<a id="sym-1039183"></a>

## SGraphNodeComment::GetOverlayBrushes

Source/Editor/GraphEditor/Private/SGraphNodeComment.cpp, строка 368 · function

```
void SGraphNodeComment::GetOverlayBrushes(bool bSelected,const FVector2f & WidgetSize,TArray<FOverlayBrushInfo> & Brushes) const
```

AST · строки 368–381

```
370 Объявляет — const float Fudge = 3.0f;
372 Вызывает HandleSelection(bSelected)
374 Объявляет — FOverlayBrushInfo HandleBrush = FAppStyle::GetBrush( TEXT("Graph.Node.Comment.Handle") );
376 Записывает в HandleBrush.OverlayOffset.X значение WidgetSize.X - HandleBrush.Brush->ImageSize.X - Fudge
377 Записывает в HandleBrush.OverlayOffset.Y значение WidgetSize.Y - HandleBrush.Brush->ImageSize.Y - Fudge
379 Вызывает Brushes.Add(HandleBrush)
380 Возвращает SGraphNode::GetOverlayBrushes(bSelected, UE::Slate::CastToVector2f(WidgetSize), Brushes)
```

<a id="sym-1039184"></a>

## SGraphNodeComment::MoveTo

Source/Editor/GraphEditor/Private/SGraphNodeComment.cpp, строка 383 · function

```
void SGraphNodeComment::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty)
```

AST · строки 383–412

```
385 Объявляет — FVector2f PositionDelta = NewPosition - GetPosition2f();
386 Вызывает SGraphNode::MoveTo(NewPosition, NodeFilter, bMarkDirty)
388 Объявляет — FModifierKeysState KeysState = FSlateApplication::Get().GetModifierKeys();
389 Если (!KeysState.IsShiftDown())
391   Объявляет — UEdGraphNode_Comment* CommentNode = Cast<UEdGraphNode_Comment>(GraphNode);
392   Если (CommentNode && CommentNode->MoveMode == ECommentBoxMode::GroupMovement)
396     Объявляет — TSharedPtr< SGraphPanel > Panel = GetOwnerPanel();
398     Цикл — for (FCommentNodeSet::TConstIterator NodeIt( CommentNode->GetNodesUnderComment() ); NodeIt; ++NodeIt)
400       Если (UEdGraphNode* Node = Cast<UEdGraphNode>(*NodeIt))
402         Если (!Panel->SelectionManager.IsNodeSelected(Node) && !NodeFilter.Find(Node->DEPRECATED_NodeWidget.Pin()))
404           Вызывает NodeFilter.Add(Node->DEPRECATED_NodeWidget.Pin())
405           Вызывает Node->Modify(bMarkDirty)
406           Вызывает Node->SetPosition(Node->GetPosition() + PositionDelta)
```

<a id="sym-1039185"></a>

## SGraphNodeComment::EndUserInteraction

Source/Editor/GraphEditor/Private/SGraphNodeComment.cpp, строка 414 · function

```
void SGraphNodeComment::EndUserInteraction() const
```

AST · строки 414–450

```
417 Объявляет — const FVector2f NodeSize = GetDesiredSize();
418 Если ( !NodeSize.IsZero() )
420   Объявляет — const FVector2f NodePosition = GetPosition2f();
421   Объявляет — const FSlateRect CommentRect( NodePosition.X, NodePosition.Y, NodePosition.X + NodeSize.X, NodePosition.Y + NodeSize.Y );
423   Объявляет — TSharedPtr<SGraphPanel> Panel = GetOwnerPanel();
424   Объявляет — FChildren* PanelChildren = Panel->GetManagedChildren();
425   Объявляет — int32 NumChildren = PanelChildren->Num();
426   Объявляет — static FString SGraphNodeCommentType = "SGraphNodeComment";
428   Цикл — for ( int32 NodeIndex=0; NodeIndex < NumChildren; ++NodeIndex )
430     Объявляет — const TSharedPtr<SGraphNode> SomeNodeWidget = StaticCastSharedRef<SGraphNode>(PanelChildren->GetChildAt(NodeIndex));
432     Объявляет — UObject* GraphObject = SomeNodeWidget->GetObjectBeingDisplayed();
433     Если ( !GraphObject->IsA<UEdGraphNode_Comment>() )
435       Переходит к следующей итерации — continue;
438     Объявляет — const FVector2f SomeNodePosition = SomeNodeWidget->GetPosition2f();
439     Объявляет — const FVector2f SomeNodeSize = SomeNodeWidget->GetDesiredSize();
441     Объявляет — const FSlateRect NodeGeometryGraphSpace(SomeNodePosition.X, SomeNodePosition.Y, SomeNodePosition.X + SomeNodeSize.X, SomeNodePosition.Y + SomeNodeSize.Y);
442     Если (FSlateRect::DoRectanglesIntersect(CommentRect, NodeGeometryGraphSpace))
445       Объявляет — TSharedPtr<SGraphNodeComment> CommentWidget = StaticCastSharedPtr<SGraphNodeComment>(SomeNodeWidget);
446       Вызывает CommentWidget->HandleSelection(CommentWidget->bIsSelected, true)
```

<a id="sym-1039186"></a>

## SGraphNodeComment::GetTitleBarHeight

Source/Editor/GraphEditor/Private/SGraphNodeComment.cpp, строка 452 · function

```
float SGraphNodeComment::GetTitleBarHeight() const
```

AST · строки 452–455

```
454 Возвращает TitleBar.IsValid() ? TitleBar->GetDesiredSize().Y : 0.0f
```

<a id="sym-1039187"></a>

## SGraphNodeComment::GetHitTestingBorder

Source/Editor/GraphEditor/Private/SGraphNodeComment.cpp, строка 457 · function

```
FSlateRect SGraphNodeComment::GetHitTestingBorder() const
```

AST · строки 457–460

```
459 Возвращает SCommentNodeDefs::HitResultBorderSize
```

<a id="sym-1039188"></a>

## SGraphNodeComment::GetNodeMaximumSize2f

Source/Editor/GraphEditor/Private/SGraphNodeComment.cpp, строка 462 · function

```
FVector2f SGraphNodeComment::GetNodeMaximumSize2f() const
```

Возвращает результат FVector2f с аргументами  UserSize.X + 100.0f, UserSize.Y + 100.0f . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 462–465

```
464 Возвращает FVector2f( UserSize.X + 100.0f, UserSize.Y + 100.0f )
```

<a id="sym-1039189"></a>

## SGraphNodeComment::GetCommentBodyColor

Source/Editor/GraphEditor/Private/SGraphNodeComment.cpp, строка 467 · function

```
FSlateColor SGraphNodeComment::GetCommentBodyColor() const
```

AST · строки 467–479

```
469 Объявляет — UEdGraphNode_Comment* CommentNode = Cast<UEdGraphNode_Comment>(GraphNode);
471 Если (CommentNode)
473   Возвращает CommentNode->CommentColor
475 Иначе
477   Возвращает FLinearColor::White
```

<a id="sym-1039190"></a>

## SGraphNodeComment::GetCommentTitleBarColor

Source/Editor/GraphEditor/Private/SGraphNodeComment.cpp, строка 481 · function

```
FSlateColor SGraphNodeComment::GetCommentTitleBarColor() const
```

AST · строки 481–494

```
483 Объявляет — UEdGraphNode_Comment* CommentNode = Cast<UEdGraphNode_Comment>(GraphNode);
484 Если (CommentNode)
486   Объявляет — const FLinearColor Color = CommentNode->CommentColor * SCommentNodeDefs::TitleBarColorMultiplier;
487   Возвращает FLinearColor(Color.R, Color.G, Color.B)
489 Иначе
491   Объявляет — const FLinearColor Color = FLinearColor::White * SCommentNodeDefs::TitleBarColorMultiplier;
492   Возвращает FLinearColor(Color.R, Color.G, Color.B)
```

<a id="sym-1039191"></a>

## SGraphNodeComment::GetCommentBubbleColor

Source/Editor/GraphEditor/Private/SGraphNodeComment.cpp, строка 496 · function

```
FSlateColor SGraphNodeComment::GetCommentBubbleColor() const
```

AST · строки 496–510

```
498 Объявляет — UEdGraphNode_Comment* CommentNode = Cast<UEdGraphNode_Comment>(GraphNode);
499 Если (CommentNode)
501   Объявляет — const FLinearColor Color = CommentNode->bColorCommentBubble ? (CommentNode->CommentColor * SCommentNodeDefs::TitleBarColorMultiplier) : GetDefault<UGraphEditorSettings>()->DefaultCommentNodeTitleColor;
503   Возвращает FLinearColor(Color.R, Color.G, Color.B)
505 Иначе
507   Объявляет — const FLinearColor Color = FLinearColor::White * SCommentNodeDefs::TitleBarColorMultiplier;
508   Возвращает FLinearColor(Color.R, Color.G, Color.B)
```

<a id="sym-1039192"></a>

## SGraphNodeComment::CanBeSelected

Source/Editor/GraphEditor/Private/SGraphNodeComment.cpp, строка 512 · function

```
bool SGraphNodeComment::CanBeSelected(const FVector2f & MousePositionInNode) const
```

AST · строки 512–516

```
514 Объявляет — const EResizableWindowZone InMouseZone = FindMouseZone(MousePositionInNode);
515 Возвращает CRWZ_TitleBar == InMouseZone
```

<a id="sym-1039193"></a>

## SGraphNodeComment::GetDesiredSizeForMarquee2f

Source/Editor/GraphEditor/Private/SGraphNodeComment.cpp, строка 518 · function

```
FVector2f SGraphNodeComment::GetDesiredSizeForMarquee2f() const
```

AST · строки 518–522

```
520 Объявляет — const float TitleBarHeight = TitleBar.IsValid() ? TitleBar->GetDesiredSize().Y : 0.0f;
521 Возвращает FVector2f(UserSize.X, TitleBarHeight)
```

<a id="sym-1039194"></a>

## SGraphNodeComment::GetTitleRect

Source/Editor/GraphEditor/Private/SGraphNodeComment.cpp, строка 524 · function

```
FSlateRect SGraphNodeComment::GetTitleRect() const
```

AST · строки 524–529

```
526 Объявляет — const FVector2f NodePosition = GetPosition2f();
527 Объявляет — FVector2f NodeSize = TitleBar.IsValid() ? TitleBar->GetDesiredSize() : GetDesiredSize();
528 Возвращает FSlateRect( NodePosition.X, NodePosition.Y, NodePosition.X + NodeSize.X, NodePosition.Y + NodeSize.Y ) + SCommentNodeDefs::TitleBarOffset
```

<a id="sym-1039195"></a>

## SGraphNodeComment::PopulateMetaTag

Source/Editor/GraphEditor/Private/SGraphNodeComment.cpp, строка 531 · function

```
void SGraphNodeComment::PopulateMetaTag(FGraphNodeMetaData * TagMeta) const
```

AST · строки 531–542

```
533 Если (GraphNode != nullptr)
536   Объявляет — UObject* LastOuter = GraphNode->GetOutermostObject();
537   Записывает в TagMeta->Tag значение FName(*FString::Printf(TEXT("GraphNode_%s_%s"), *LastOuter->GetFullName(), *GraphNode->NodeGuid.ToString()))
538   Записывает в TagMeta->OuterName значение LastOuter->GetFullName()
539   Записывает в TagMeta->GUID значение GraphNode->NodeGuid
540   Записывает в TagMeta->FriendlyName значение FString::Printf(TEXT("%s in %s"), *GraphNode->GetNodeTitle(ENodeTitleType::FullTitle).ToString(), *TagMeta->OuterName)
```

<a id="sym-1039196"></a>

## SGraphNodeDefault::Construct

Source/Editor/GraphEditor/Private/SGraphNodeDefault.cpp, строка 9 · function

```
void SGraphNodeDefault::Construct(const FArguments & InArgs)
```

AST · строки 9–16

```
11 Записывает в this->GraphNode значение InArgs._GraphNodeObj
13 Вызывает this->SetCursor( EMouseCursor::CardinalCross )
15 Вызывает this->UpdateGraphNode()
```

<a id="sym-1039197"></a>

## SGraphNodeDocumentation::Construct

Source/Editor/GraphEditor/Private/SGraphNodeDocumentation.cpp, строка 74 · function

```
void SGraphNodeDocumentation::Construct(const FArguments & InArgs,UEdGraphNode * InNode)
```

AST · строки 74–86

```
76 Записывает в GraphNode значение InNode
80 Записывает в ZoomCurve значение SpawnAnim.AddCurve( 0, 0.1f )
81 Записывает в FadeCurve значение SpawnAnim.AddCurve( 0.15f, 0.15f )
83 Записывает в UserSize значение InNode->GetSize()
84 Записывает в bUserIsDragging значение false
85 Вызывает UpdateGraphNode()
```

<a id="sym-1039198"></a>

## SGraphNodeDocumentation::UpdateGraphNode

Source/Editor/GraphEditor/Private/SGraphNodeDocumentation.cpp, строка 88 · function

```
void SGraphNodeDocumentation::UpdateGraphNode()
```

AST · строки 88–201

```
91 Вызывает InputPins.Empty()
92 Вызывает OutputPins.Empty()
95 Вызывает RightNodeBox.Reset()
96 Вызывает LeftNodeBox.Reset()
98 Вызывает SetupErrorReporting()
101 Объявляет — TSharedPtr<SNodeTitle> NodeTitle = SNew( SNodeTitle, GraphNode );
104 Объявляет — FGraphNodeMetaData TagMeta(TEXT("Graphnode"));
105 Вызывает PopulateMetaTag(&TagMeta)
107 Объявляет — TSharedRef<SOverlay> DefaultTitleAreaWidget = SNew( SOverlay ) .AddMetaData<FGraphNodeMetaData>(TagMeta) +SOverlay::Slot() [ SNew( SImage ) .Image( FAppStyle::GetBrush( "Graph.Node.TitleGloss" )) ] +SOverlay::Slot() .HAlign( HAlign_Left ) .VAlign( VAlign_Center ) [ SNew( SBorder ) .BorderImage( FAppStyle::GetBrush( "Graph.Node.ColorSpill" )) .Padding( FMargin( 10, 5, 30, 3 )) .BorderBackgroundColor( this, &SGraphNodeDocumentation::GetNodeTitleColor ) [ SNew( SVerticalBox ) +SVerticalBox::Slot() .AutoHeight() [ SAssignNew( InlineEditableText,SInlineEditableTextBlock ) .Style( FAppStyle::Get(), "Graph.Node.NodeTitleInlineEditableText" ) .Text( this, &SGraphNodeDocumentation::GetDocumentationTitle ) ] +SVerticalBox::Slot() .AutoHeight() [ NodeTitle.ToSharedRef() ] ] ] +SOverlay::Slot() .VAlign( VAlign_Top ) [ SNew( SBorder ) .Visibility( EVisibility::HitTestInvisible ) .BorderImage( FAppStyle::GetBrush( "Graph.Node.TitleHighlight" )) [ SNew( SSpacer ) .Size( FVector2D( 20, 20 )) ] ];
152 Операция — SAssignNew( TitleBar, SLevelOfDetailBranchNode ) .UseLowDetailSlot( this, &SGraphNodeDocumentation::UseLowDetailNodeTitles ) .LowDetail() [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush( "Graph.Node.ColorSpill" )) .BorderBackgroundColor( this, &SGraphNodeDocumentation::GetNodeTitleColor ) ] .HighDetail() [ DefaultTitleAreaWidget ]
166 Объявляет — TSharedPtr<SWidget> DocumentationPage = CreateDocumentationPage();
168 Объявляет — TSharedPtr<SVerticalBox> InnerVerticalBox;
169 Операция — GetOrAddSlot( ENodeZone::Center ) .HAlign( HAlign_Center ) .VAlign( VAlign_Center ) [ SNew( SVerticalBox ) +SVerticalBox::Slot() .AutoHeight() .HAlign( HAlign_Fill ) .VAlign( VAlign_Fill ) [ SNew( SBorder ) .BorderImage( FAppStyle::GetBrush( "Graph.Node.Body" )) .Visibility( this, &SGraphNodeDocumentation::GetWidgetVisibility ) .Padding( 0.f ) [ SAssignNew( InnerVerticalBox, SVerticalBox ) +SVerticalBox::Slot() .AutoHeight() .HAlign( HAlign_Fill ) .VAlign( VAlign_Top ) [ TitleBar.ToSharedRef() ] +SVerticalBox::Slot() .HAlign( HAlign_Left ) .VAlign( VAlign_Top ) [ DocumentationPage.ToSharedRef() ] ] ] ]
```

<a id="sym-1039199"></a>

## SGraphNodeDocumentation::GetDocumentationTitle

Source/Editor/GraphEditor/Private/SGraphNodeDocumentation.cpp, строка 203 · function

```
FText SGraphNodeDocumentation::GetDocumentationTitle() const
```

AST · строки 203–206

```
205 Возвращает FText::Format( LOCTEXT( "DocumentationNode", "UDN - {0}" ), FText::FromString( GraphNode->GetDocumentationExcerptName() ))
```

<a id="sym-1039200"></a>

## SGraphNodeDocumentation::CreateDocumentationPage

Source/Editor/GraphEditor/Private/SGraphNodeDocumentation.cpp, строка 208 · function

```
TSharedPtr<SWidget> SGraphNodeDocumentation::CreateDocumentationPage()
```

AST · строки 208–306

```
210 Объявляет — TSharedPtr<SWidget> DocumentationWidget;
212 Если ( IDocumentation::Get()->PageExists( GraphNode->GetDocumentationLink() ))
214   Объявляет — TSharedRef< IDocumentationPage > DocumentationPage = IDocumentation::Get()->GetPage( GraphNode->GetDocumentationLink(), NULL );
215   Объявляет — TMap< FString, FString > InVariables;
216   Объявляет — FExcerpt DesiredExcerpt( GraphNode->GetDocumentationExcerptName(), SNullWidget::NullWidget, InVariables, 0 );
219   Вызывает DocumentationPage->SetTextWrapAt( TAttribute<float>( this, &SGraphNodeDocumentation::GetDocumentationWrapWidth ) )
221   Если ( DocumentationPage->GetExcerptContent( DesiredExcerpt ))
224     Операция — SAssignNew( DocumentationWidget, SBox ) .WidthOverride( this, &SGraphNodeDocumentation::GetContentWidth ) .HeightOverride( this, &SGraphNodeDocumentation::GetContentHeight ) [ SAssignNew( ContentWidget, SVerticalBox ) +SVerticalBox::Slot() .Padding( GraphNodeDocumentationDefs::DefaultContentBorder ) [ SNew( SBorder ) .HAlign( HAlign_Left ) .Content() [ SNew( SScrollBox ) +SScrollBox::Slot() [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SSimpleGradient) .StartColor(this, &SGraphNodeDocumentation::GetPageGradientStartColor) .EndColor(this, &SGraphNodeDocumentation::GetPageGradientEndColor) ] +SOverlay::Slot() [ DesiredExcerpt.Content.ToSharedRef() ] ] ] ] ]
255     Записывает в UserSize значение GraphNodeDocumentationDefs::MaximumNodeSize
256     Вызывает ContentWidget->SlatePrepass()
257     Записывает в DocumentationSize значение ContentWidget->GetDesiredSize()
258     Если ( GraphNode->NodeWidth != 0 && GraphNode->NodeHeight != 0 )
261       Записывает в UserSize значение GraphNode->GetSize()
263     Иначе
266       Записывает в UserSize значение GraphNodeDocumentationDefs::DefaultContentSize
267       Вызывает ContentWidget->SlatePrepass()
268       Записывает в UserSize значение ContentWidget->GetDesiredSize()
272 Если ( !DocumentationWidget.IsValid() )
275   Операция — SAssignNew( DocumentationWidget, SBox ) .WidthOverride( this, &SGraphNodeDocumentation::GetContentWidth ) .HeightOverride( this, &SGraphNodeDocumentation::GetContentHeight ) [ SAssignNew( ContentWidget, SVerticalBox ) +SVerticalBox::Slot() .Padding( GraphNodeDocumentationDefs::DefaultContentBorder ) [ SNew( SBorder ) .HAlign( HAlign_Left ) .Content() [ SNew( SScrollBox ) +SScrollBox::Slot() [ SNew( STextBlock ) .WrapTextAt( this, &SGraphNodeDocumentation::GetDocumentationWrapWidth ) .Text( LOCTEXT( "InvalidContentNotification", "No valid content to display.Please choose a valid link and excerpt in the details panel" )) ] ] ] ]
298   Записывает в UserSize значение GraphNodeDocumentationDefs::PlaceholderContentSize
299   Записывает в DocumentationSize значение GraphNodeDocumentationDefs::PlaceholderContentSize
302 Записывает в CachedDocumentationLink значение GraphNode->GetDocumentationLink()
303 Записывает в CachedDocumentationExcerpt значение GraphNode->GetDocumentationExcerptName()
305 Возвращает DocumentationWidget
```

<a id="sym-1039201"></a>

## SGraphNodeDocumentation::GetContentWidth

Source/Editor/GraphEditor/Private/SGraphNodeDocumentation.cpp, строка 308 · function

```
FOptionalSize SGraphNodeDocumentation::GetContentWidth() const
```

AST · строки 308–311

```
310 Возвращает UserSize.X
```

<a id="sym-1039202"></a>

## SGraphNodeDocumentation::GetContentHeight

Source/Editor/GraphEditor/Private/SGraphNodeDocumentation.cpp, строка 313 · function

```
FOptionalSize SGraphNodeDocumentation::GetContentHeight() const
```

AST · строки 313–316

```
315 Возвращает UserSize.Y
```

<a id="sym-1039203"></a>

## SGraphNodeDocumentation::GetDocumentationWrapWidth

Source/Editor/GraphEditor/Private/SGraphNodeDocumentation.cpp, строка 318 · function

```
float SGraphNodeDocumentation::GetDocumentationWrapWidth() const
```

AST · строки 318–321

```
320 Возвращает UserSize.X - GraphNodeDocumentationDefs::LineWrapAdjustment
```

<a id="sym-1039204"></a>

## SGraphNodeDocumentation::ComputeDesiredSize

Source/Editor/GraphEditor/Private/SGraphNodeDocumentation.cpp, строка 323 · function

```
FVector2D SGraphNodeDocumentation::ComputeDesiredSize(float) const
```

AST · строки 323–326

```
325 Возвращает FVector2D( UserSize.X, UserSize.Y + GetTitleBarHeight() )
```

<a id="sym-1039205"></a>

## SGraphNodeDocumentation::GetNodeMinimumSize2f

Source/Editor/GraphEditor/Private/SGraphNodeDocumentation.cpp, строка 328 · function

```
FVector2f SGraphNodeDocumentation::GetNodeMinimumSize2f() const
```

AST · строки 328–331

```
330 Возвращает GraphNodeDocumentationDefs::MinNodeSize
```

<a id="sym-1039206"></a>

## SGraphNodeDocumentation::GetNodeMaximumSize2f

Source/Editor/GraphEditor/Private/SGraphNodeDocumentation.cpp, строка 333 · function

```
FVector2f SGraphNodeDocumentation::GetNodeMaximumSize2f() const
```

AST · строки 333–336

```
335 Возвращает FVector2f( DocumentationSize.X, ContentWidget->GetDesiredSize().Y )
```

<a id="sym-1039207"></a>

## SGraphNodeDocumentation::OnMouseWheel

Source/Editor/GraphEditor/Private/SGraphNodeDocumentation.cpp, строка 338 · function

```
FReply SGraphNodeDocumentation::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–341

```
340 Возвращает FReply::Unhandled()
```

<a id="sym-1039208"></a>

## SGraphNodeDocumentation::GetWidgetVisibility

Source/Editor/GraphEditor/Private/SGraphNodeDocumentation.cpp, строка 343 · function

```
EVisibility SGraphNodeDocumentation::GetWidgetVisibility() const
```

AST · строки 343–346

```
345 Возвращает ChildWidgetVisibility
```

<a id="sym-1039209"></a>

## SGraphNodeDocumentation::GetTitleBarHeight

Source/Editor/GraphEditor/Private/SGraphNodeDocumentation.cpp, строка 348 · function

```
float SGraphNodeDocumentation::GetTitleBarHeight() const
```

AST · строки 348–351

```
350 Возвращает TitleBar.IsValid() ? TitleBar->GetDesiredSize().Y : 0.f
```

<a id="sym-1039210"></a>

## SGraphNodeDocumentation::GetHitTestingBorder

Source/Editor/GraphEditor/Private/SGraphNodeDocumentation.cpp, строка 353 · function

```
FSlateRect SGraphNodeDocumentation::GetHitTestingBorder() const
```

AST · строки 353–356

```
355 Возвращает GraphNodeDocumentationDefs::HitTestBorderSize
```

<a id="sym-1039211"></a>

## SGraphNodeDocumentation::Tick

Source/Editor/GraphEditor/Private/SGraphNodeDocumentation.cpp, строка 358 · function

```
void SGraphNodeDocumentation::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 358–380

```
360 Если ( !bUserIsDragging )
362   Записывает в ChildWidgetVisibility значение EVisibility::HitTestInvisible
363   Объявляет — FVector2f LocalMouseCoordinates = AllottedGeometry.AbsoluteToLocal( FSlateApplication::Get().GetCursorPos() );
365   Объявляет — EResizableWindowZone CurrMouseZone = FindMouseZone( LocalMouseCoordinates );
367   Если ( CurrMouseZone == CRWZ_InWindow )
369     Записывает в ChildWidgetVisibility значение EVisibility::Visible
373 Если ( CachedDocumentationLink != GraphNode->GetDocumentationLink() || CachedDocumentationExcerpt != GraphNode->GetDocumentationExcerptName())
376   Записывает в GraphNode->NodeWidth значение 0
377   Записывает в GraphNode->NodeHeight значение 0
378   Вызывает UpdateGraphNode()
```

<a id="sym-1039212"></a>

## SGraphNodeDocumentation::GetPageGradientStartColor

Source/Editor/GraphEditor/Private/SGraphNodeDocumentation.cpp, строка 382 · function

```
FLinearColor SGraphNodeDocumentation::GetPageGradientStartColor() const
```

AST · строки 382–386

```
384 Объявляет — FLinearColor Color = GraphNodeDocumentationDefs::PageGradientStartColor;
385 Возвращает Color
```

<a id="sym-1039213"></a>

## SGraphNodeDocumentation::GetPageGradientEndColor

Source/Editor/GraphEditor/Private/SGraphNodeDocumentation.cpp, строка 388 · function

```
FLinearColor SGraphNodeDocumentation::GetPageGradientEndColor() const
```

AST · строки 388–392

```
390 Объявляет — FLinearColor Color = GraphNodeDocumentationDefs::PageGradientEndColor;
391 Возвращает Color
```

<a id="sym-1039214"></a>

## FAmbivalentDirectionDragConnection::OnDragged

Source/Editor/GraphEditor/Private/SGraphNodeKnot.cpp, строка 69 · prototype

```
void FAmbivalentDirectionDragConnection::OnDragged(const class FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039220)

Комментарий исходника

```
FDragDropOperation interface
```

<a id="sym-1039215"></a>

## FAmbivalentDirectionDragConnection::GetBestPin

Source/Editor/GraphEditor/Private/SGraphNodeKnot.cpp, строка 72 · prototype

```
UEdGraphPin * FAmbivalentDirectionDragConnection::GetBestPin() const
```

[Разбор связанной реализации](symbols-1040.md#sym-1039219)

<a id="sym-1039216"></a>

## FAmbivalentDirectionDragConnection::ValidateGraphPinList

Source/Editor/GraphEditor/Private/SGraphNodeKnot.cpp, строка 75 · prototype

```
void FAmbivalentDirectionDragConnection::ValidateGraphPinList(TArray<UEdGraphPin * > & OutValidPins)
```

[Разбор связанной реализации](symbols-1040.md#sym-1039221)

Комментарий исходника

```
FDragConnection interface
```

<a id="sym-1039217"></a>

## FAmbivalentDirectionDragConnection::New

Source/Editor/GraphEditor/Private/SGraphNodeKnot.cpp, строка 79 · function

```
TSharedRef<FAmbivalentDirectionDragConnection> FAmbivalentDirectionDragConnection::New(UEdGraphNode * InKnot,const TSharedRef<SGraphPanel> & InGraphPanel,const FDraggedPinTable & InStartingPins)
```

AST · строки 79–85

```
81 Объявляет — TSharedRef<FAmbivalentDirectionDragConnection> Operation = MakeShareable(new FAmbivalentDirectionDragConnection(InKnot, InGraphPanel, InStartingPins));
82 Вызывает Operation->Construct()
84 Возвращает Operation
```

<a id="sym-1039218"></a>

## FAmbivalentDirectionDragConnection::FAmbivalentDirectionDragConnection

Source/Editor/GraphEditor/Private/SGraphNodeKnot.cpp, строка 88 · function

```
FAmbivalentDirectionDragConnection::FAmbivalentDirectionDragConnection(UEdGraphNode * InKnot,const TSharedRef<SGraphPanel> & InGraphPanel,const FDraggedPinTable & InStartingPins)
```

AST · строки 88–95

```
89 Инициализирует — : FDragConnection(InGraphPanel, InStartingPins) , KnotPtr(InKnot) , StartScreenPos(FVector2f::ZeroVector) , MostRecentScreenPos(FVector2f::ZeroVector) , bLatchedStartScreenPos(false)
94 Пустое тело функции.
```

<a id="sym-1039219"></a>

## FAmbivalentDirectionDragConnection::GetBestPin

Source/Editor/GraphEditor/Private/SGraphNodeKnot.cpp, строка 105 · function

```
UEdGraphPin * FAmbivalentDirectionDragConnection::GetBestPin() const
```

AST · строки 105–120

```
107 Если (bLatchedStartScreenPos)
109   Объявляет — int32 InputPinIndex = -1;
110   Объявляет — int32 OutputPinIndex = -1;
112   Если (KnotPtr.Get() && KnotPtr->ShouldDrawNodeAsControlPointOnly(InputPinIndex, OutputPinIndex))
114     Объявляет — const bool bIsRight = MostRecentScreenPos.X >= StartScreenPos.X;
115     Возвращает bIsRight ? KnotPtr->GetPinAt(OutputPinIndex) : KnotPtr->GetPinAt(InputPinIndex)
119 Возвращает nullptr
```

<a id="sym-1039220"></a>

## FAmbivalentDirectionDragConnection::OnDragged

Source/Editor/GraphEditor/Private/SGraphNodeKnot.cpp, строка 122 · function

```
void FAmbivalentDirectionDragConnection::OnDragged(const class FDragDropEvent & DragDropEvent)
```

AST · строки 122–147

```
124 Если (bLatchedStartScreenPos)
126   Объявляет — const FVector2f LastScreenPos = MostRecentScreenPos;
127   Записывает в MostRecentScreenPos значение DragDropEvent.GetScreenSpacePosition()
130   Объявляет — const bool bWasRight = LastScreenPos.X >= StartScreenPos.X;
131   Объявляет — const bool bIsRight = MostRecentScreenPos.X >= StartScreenPos.X;
133   Если (bWasRight ^ bIsRight)
135     Вызывает GraphPanel->OnStopMakingConnection(/*bForceStop=*/ true)
136     Вызывает GraphPanel->OnBeginMakingConnection(GetBestPin())
139 Иначе
141   Записывает в StartScreenPos значение DragDropEvent.GetScreenSpacePosition()
142   Записывает в MostRecentScreenPos значение StartScreenPos
143   Записывает в bLatchedStartScreenPos значение true
146 Вызывает FDragConnection::OnDragged(DragDropEvent)
```

<a id="sym-1039221"></a>

## FAmbivalentDirectionDragConnection::ValidateGraphPinList

Source/Editor/GraphEditor/Private/SGraphNodeKnot.cpp, строка 149 · function

```
void FAmbivalentDirectionDragConnection::ValidateGraphPinList(TArray<UEdGraphPin * > & OutValidPins)
```

AST · строки 149–197

```
151 Вызывает OutValidPins.Empty(DraggingPins.Num())
153 Если (KnotPtr.Get() != nullptr)
155   Объявляет — bool bUseOutput = true;
158   Если (bLatchedStartScreenPos)
160     Записывает в bUseOutput значение (StartScreenPos.X < MostRecentScreenPos.X)
163   Если (UEdGraphPin* TargetPinObj = GetHoveredPin())
166     Если (TargetPinObj->Direction == EGPD_Input)
168       Записывает в bUseOutput значение true
170     Иначе
172       Записывает в bUseOutput значение false
176   Объявляет — int32 InputPinIndex = -1;
177   Объявляет — int32 OutputPinIndex = -1;
179   Если (KnotPtr->ShouldDrawNodeAsControlPointOnly(InputPinIndex, OutputPinIndex))
182     Если (bUseOutput)
184       Вызывает OutValidPins.Add(KnotPtr->GetPinAt(OutputPinIndex))
186     Иначе
188       Вызывает OutValidPins.Add(KnotPtr->GetPinAt(InputPinIndex))
192 Иначе
195   Вызывает FDragConnection::ValidateGraphPinList(OutValidPins)
```

<a id="sym-1039222"></a>

## SGraphPinKnot::Construct

Source/Editor/GraphEditor/Private/SGraphNodeKnot.cpp, строка 202 · function

```
void SGraphPinKnot::Construct(const FArguments & InArgs,UEdGraphPin * InPin)
```

AST · строки 202–205

```
204 Вызывает SGraphPin::Construct(SGraphPin::FArguments().SideToSideMargin(0.0f), InPin)
```

<a id="sym-1039223"></a>

## SGraphPinKnot::OnDragEnter

Source/Editor/GraphEditor/Private/SGraphNodeKnot.cpp, строка 207 · function

```
void SGraphPinKnot::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 207–244

```
209 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
210 Если (Operation.IsValid() && Operation->IsOfType<FDragConnection>())
212   Объявляет — TSharedPtr<FDragConnection> DragConnectionOp = StaticCastSharedPtr<FDragConnection>(Operation);
214   Объявляет — TArray<UEdGraphPin*> ValidPins;
215   Вызывает DragConnectionOp->ValidateGraphPinList(/*out*/ ValidPins)
217   Если (ValidPins.Num() > 0)
219     Объявляет — UEdGraphPin* PinToHoverOver = nullptr;
220     Объявляет — UEdGraphNode* Knot = GraphPinObj->GetOwningNode();
221     Объявляет — int32 InputPinIndex = -1;
222     Объявляет — int32 OutputPinIndex = -1;
224     Если (Knot != nullptr && Knot->ShouldDrawNodeAsControlPointOnly(InputPinIndex, OutputPinIndex))
227       Записывает в PinToHoverOver значение (ValidPins[0]->Direction == EGPD_Input) ? Knot->GetPinAt(OutputPinIndex) : Knot->GetPinAt(InputPinIndex)
228       Вызывает check(PinToHoverOver)
231     Если (PinToHoverOver != nullptr)
233       Вызывает DragConnectionOp->SetHoveredPin(PinToHoverOver)
236       Вызывает SBorder::OnMouseEnter(MyGeometry, DragDropEvent)
238       Завершает вызов без значения
243 Вызывает SGraphPin::OnDragEnter(MyGeometry, DragDropEvent)
```

<a id="sym-1039224"></a>

## SGraphPinKnot::GetPinColor

Source/Editor/GraphEditor/Private/SGraphNodeKnot.cpp, строка 246 · function

```
FSlateColor SGraphPinKnot::GetPinColor() const
```

AST · строки 246–257

```
249 Если (UEdGraphPin* PinObj = GetPinObj())
251   Если (PinObj->Direction == EEdGraphPinDirection::EGPD_Input)
253     Возвращает FLinearColor::Transparent
256 Возвращает SGraphPin::GetPinColor()
```

<a id="sym-1039225"></a>

## SGraphPinKnot::GetDefaultValueWidget

Source/Editor/GraphEditor/Private/SGraphNodeKnot.cpp, строка 259 · function

```
TSharedRef<SWidget> SGraphPinKnot::GetDefaultValueWidget()
```

AST · строки 259–262

```
261 Возвращает SNullWidget::NullWidget
```

<a id="sym-1039226"></a>

## SGraphPinKnot::SpawnPinDragEvent

Source/Editor/GraphEditor/Private/SGraphNodeKnot.cpp, строка 264 · function

```
TSharedRef<FDragDropOperation> SGraphPinKnot::SpawnPinDragEvent(const TSharedRef<SGraphPanel> & InGraphPanel,const TArray<TSharedRef<SGraphPin>> & InStartingPins)
```

AST · строки 264–278

```
266 Объявляет — FAmbivalentDirectionDragConnection::FDraggedPinTable PinHandles;
267 Вызывает PinHandles.Reserve(InStartingPins.Num())
271 Перебор — for (const TSharedRef<SGraphPin>& PinWidget : InStartingPins)
273   Вызывает PinHandles.Add(PinWidget->GetPinObj())
276 Объявляет — TSharedRef<FAmbivalentDirectionDragConnection> Operation = FAmbivalentDirectionDragConnection::New(GetPinObj()->GetOwningNode(), InGraphPanel, PinHandles);
277 Возвращает Operation
```

<a id="sym-1039227"></a>

## SGraphPinKnot::OnPinMouseDown

Source/Editor/GraphEditor/Private/SGraphNodeKnot.cpp, строка 280 · function

```
FReply SGraphPinKnot::OnPinMouseDown(const FGeometry & SenderGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 280–317

```
282 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
284   Если (!GraphPinObj->bNotConnectable && IsEditingEnabled())
286     Если (MouseEvent.IsAltDown())
289       Объявляет — const FScopedTransaction Transaction(FGenericCommands::Get().Delete->GetDescription());
291       Объявляет — UEdGraphNode* NodeToDelete = GetPinObj()->GetOwningNode();
292       Если (NodeToDelete != nullptr)
294         Объявляет — UEdGraph* Graph = NodeToDelete->GetGraph();
295         Если (Graph != nullptr)
297           Объявляет — const UEdGraphSchema* Schema = Graph->GetSchema();
298           Если (Schema != nullptr && Schema->SafeDeleteNodeFromGraph(Graph, NodeToDelete))
300             Возвращает FReply::Handled()
305       Возвращает FReply::Unhandled()
307     Иначе
307       Если (MouseEvent.IsControlDown())
311         Возвращает FReply::Unhandled()
316 Возвращает SGraphPin::OnPinMouseDown(SenderGeometry, MouseEvent)
```

<a id="sym-1039228"></a>

## SGraphNodeKnot::Construct

Source/Editor/GraphEditor/Private/SGraphNodeKnot.cpp, строка 322 · function

```
void SGraphNodeKnot::Construct(const FArguments & InArgs,UEdGraphNode * InKnot)
```

AST · строки 322–329

```
324 Объявляет — int32 InputPinIndex = -1;
325 Объявляет — int32 OutputPinIndex = -1;
326 Вызывает verify(InKnot->ShouldDrawNodeAsControlPointOnly(InputPinIndex, OutputPinIndex) == true && InputPinIndex >= 0 && OutputPinIndex >= 0)
328 Вызывает SGraphNodeDefault::Construct(SGraphNodeDefault::FArguments().GraphNodeObj(InKnot))
```

<a id="sym-1039229"></a>

## SGraphNodeKnot::UpdateGraphNode

Source/Editor/GraphEditor/Private/SGraphNodeKnot.cpp, строка 332 · function

```
void SGraphNodeKnot::UpdateGraphNode()
```

AST · строки 332–426

```
334 Вызывает InputPins.Empty()
335 Вызывает OutputPins.Empty()
338 Вызывает RightNodeBox.Reset()
339 Вызывает LeftNodeBox.Reset()
342 Записывает в InlineEditableText значение SNew(SInlineEditableTextBlock) .ColorAndOpacity(FLinearColor::Transparent) .Style(FAppStyle::Get(), "Graph.Node.NodeTitleInlineEditableText") .Text(this, &SGraphNodeKnot::GetEditableNodeTitleAsText) .OnVerifyTextChanged(this, &SGraphNodeKnot::OnVerifyNameTextChanged) .OnTextCommitted(this, &SGraphNodeKnot::OnNameTextCommited) .IsReadOnly(this, &SGraphNodeKnot::IsNameReadOnly) .IsSelected(this, &SGraphNodeKnot::IsSelectedExclusively)
351 Вызывает SetupErrorReporting()
353 Операция — this->GetOrAddSlot( ENodeZone::Center ) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SOverlay) +SOverlay::Slot() [ // Grab handle to be able to move the node SNew(SSpacer) .Size(SKnotNodeDefinitions::NodeSpacerSize) .Visibility(EVisibility::Visible) .Cursor(EMouseCursor::CardinalCross) ] +SOverlay::Slot() // .VAlign(VAlign_Center) // .HAlign(HAlign_Center) [ SNew(SVerticalBox) +SVerticalBox::Slot() .VAlign(VAlign_Top) .HAlign(HAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SOverlay) +SOverlay::Slot() [ // LEFT SAssignNew(LeftNodeBox, SVerticalBox) ] +SOverlay::Slot() [ // RIGHT SAssignNew(RightNodeBox, SVerticalBox) ] ] ] +SVerticalBox::Slot() .VAlign(VAlign_Bottom) .HAlign(HAlign_Center) .AutoHeight() [ ErrorReporting->AsWidget() ] ] ]
403 Объявляет — const FSlateColor CommentColor = GetDefault<UGraphEditorSettings>()->DefaultCommentNodeTitleColor;
405 Вызывает SAssignNew(CommentBubble, SCommentBubble) .GraphNode(GraphNode) .Text(this, &SGraphNode::GetNodeComment) .OnTextCommitted(this, &SGraphNode::OnCommentTextCommitted) .EnableTitleBarBubble(true) .EnableBubbleCtrls(true) .AllowPinning(true) .ColorAndOpacity(CommentColor) .GraphLOD(this, &SGraphNode::GetCurrentLOD) .IsGraphNodeHovered(this, &SGraphNode::IsHovered) .OnToggled(this, &SGraphNode::OnCommentBubbleToggled)
417 Операция — GetOrAddSlot(ENodeZone::TopCenter) .SlotOffset2f(TAttribute<FVector2f>(this, &SGraphNodeKnot::GetCommentOffset)) .SlotSize2f( TAttribute<FVector2f>( CommentBubble.Get(), &SCommentBubble::GetSize2f)) .AllowScaling( TAttribute<bool>(CommentBubble.Get(), &SCommentBubble::IsScalingAllowed)) .VAlign(VAlign_Top) [ CommentBubble.ToSharedRef() ]
425 Вызывает CreatePinWidgets()
```

<a id="sym-1039230"></a>

## SGraphNodeKnot::GetShadowBrush

Source/Editor/GraphEditor/Private/SGraphNodeKnot.cpp, строка 428 · function

```
const FSlateBrush * SGraphNodeKnot::GetShadowBrush(bool bSelected) const
```

AST · строки 428–431

```
430 Возвращает bSelected ? FAppStyle::GetBrush(TEXT("Graph.Node.ShadowSelected")) : FAppStyle::GetNoBrush()
```

<a id="sym-1039231"></a>

## SGraphNodeKnot::CreatePinWidget

Source/Editor/GraphEditor/Private/SGraphNodeKnot.cpp, строка 433 · function

```
TSharedPtr<SGraphPin> SGraphNodeKnot::CreatePinWidget(UEdGraphPin * Pin) const
```

Возвращает результат SNew с аргументами SGraphPinKnot, Pin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 433–436

```
435 Возвращает SNew(SGraphPinKnot, Pin)
```

<a id="sym-1039232"></a>

## SGraphNodeKnot::AddPin

Source/Editor/GraphEditor/Private/SGraphNodeKnot.cpp, строка 438 · function

```
void SGraphNodeKnot::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

AST · строки 438–469

```
440 Вызывает PinToAdd->SetOwner(SharedThis(this))
442 Объявляет — const UEdGraphPin* PinObj = PinToAdd->GetPinObj();
443 Вызывает PinToAdd->SetShowLabel(false)
445 Если (PinToAdd->GetDirection() == EEdGraphPinDirection::EGPD_Input)
447   Операция — LeftNodeBox->AddSlot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Center) //.Padding(10, 4) [ PinToAdd ]
455   Вызывает InputPins.Add(PinToAdd)
457 Иначе
459   Операция — RightNodeBox->AddSlot() .AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Center) //.Padding(10, 4) [ PinToAdd ]
467   Вызывает OutputPins.Add(PinToAdd)
```

<a id="sym-1039233"></a>

## SGraphNodeKnot::GetCommentOffset

Source/Editor/GraphEditor/Private/SGraphNodeKnot.cpp, строка 471 · function

```
FVector2f SGraphNodeKnot::GetCommentOffset() const
```

AST · строки 471–479

```
473 Объявляет — const bool bBubbleVisible = GraphNode->bCommentBubbleVisible || bAlwaysShowCommentBubble;
474 Объявляет — const float ZoomAmount = GraphNode->bCommentBubblePinned && OwnerGraphPanelPtr.IsValid() ? OwnerGraphPanelPtr.Pin()->GetZoomAmount() : 1.f;
475 Объявляет — const float NodeWidthOffset = bBubbleVisible ? SKnotNodeDefinitions::KnotCenterBubbleAdjust * ZoomAmount : SKnotNodeDefinitions::KnotCenterButtonAdjust * ZoomAmount;
478 Возвращает FVector2f(NodeWidthOffset - CommentBubble->GetArrowCenterOffset(), -CommentBubble->GetDesiredSize().Y)
```

<a id="sym-1039234"></a>

## SGraphNodeKnot::OnCommentBubbleToggled

Source/Editor/GraphEditor/Private/SGraphNodeKnot.cpp, строка 481 · function

```
void SGraphNodeKnot::OnCommentBubbleToggled(bool bInCommentBubbleVisible)
```

AST · строки 481–485

```
483 Вызывает SGraphNode::OnCommentBubbleToggled(bInCommentBubbleVisible)
484 Записывает в bAlwaysShowCommentBubble значение bInCommentBubbleVisible
```

<a id="sym-1039235"></a>

## SGraphNodeKnot::OnCommentTextCommitted

Source/Editor/GraphEditor/Private/SGraphNodeKnot.cpp, строка 487 · function

```
void SGraphNodeKnot::OnCommentTextCommitted(const FText & NewComment,ETextCommit::Type CommitInfo)
```

AST · строки 487–495

```
489 Вызывает SGraphNode::OnCommentTextCommitted(NewComment, CommitInfo)
490 Если (!bAlwaysShowCommentBubble && !CommentBubble->TextBlockHasKeyboardFocus() && !CommentBubble->IsHovered())
493   Вызывает CommentBubble->SetCommentBubbleVisibility(/*bVisible =*/false)
```

<a id="sym-1039236"></a>

## SGraphNodePromotableOperator::Construct

Source/Editor/GraphEditor/Private/SGraphNodePromotableOperator.cpp, строка 26 · function

```
void SGraphNodePromotableOperator::Construct(const FArguments & InArgs,UK2Node_PromotableOperator * InNode)
```

AST · строки 26–31

```
28 Вызывает SGraphNodeK2Sequence::Construct(SGraphNodeK2Sequence::FArguments(), InNode)
30 Вызывает LoadCachedIcons()
```

<a id="sym-1039237"></a>

## SGraphNodePromotableOperator::CreatePinWidgets

Source/Editor/GraphEditor/Private/SGraphNodePromotableOperator.cpp, строка 33 · function

```
void SGraphNodePromotableOperator::CreatePinWidgets()
```

AST · строки 33–65

```
35 Вызывает SGraphNodeK2Sequence::CreatePinWidgets()
37 Объявляет — TSet<TSharedRef<SWidget>> AllPins;
38 Вызывает GetPins(AllPins)
40 Вызывает LoadCachedIcons()
42 Перебор — for(TSharedRef<SWidget>& Widget : AllPins)
45   Если (TSharedPtr<SGraphPin> Pin = StaticCastSharedRef<SGraphPin>(Widget))
47     Объявляет — UEdGraphPin* SourcePin = Pin->GetPinObj();
50     Если (!SourcePin || SourcePin->ParentPin)
52       Переходит к следующей итерации — continue;
55     Если (TSharedPtr<SLayeredImage> PinImage = StaticCastSharedPtr<SLayeredImage>(Pin->GetPinImageWidget()))
58       Вызывает PinImage->SetLayerBrush(0, CachedOuterIcon)
61       Вызывает PinImage->AddLayer(CachedInnerIcon, GetDefault<UGraphEditorSettings>()->WildcardPinTypeColor)
```

<a id="sym-1039238"></a>

## SGraphNodePromotableOperator::LoadCachedIcons

Source/Editor/GraphEditor/Private/SGraphNodePromotableOperator.cpp, строка 67 · function

```
void SGraphNodePromotableOperator::LoadCachedIcons()
```

AST · строки 67–82

```
69 Объявляет — static const FName PromotableTypeOuterName("Kismet.VariableList.PromotableTypeOuterIcon");
70 Объявляет — static const FName PromotableTypeInnerName("Kismet.VariableList.PromotableTypeInnerIcon");
73 Если (!CachedOuterIcon)
75   Записывает в CachedOuterIcon значение FAppStyle::GetBrush(PromotableTypeOuterName)
78 Если (!CachedInnerIcon)
80   Записывает в CachedInnerIcon значение FAppStyle::GetBrush(PromotableTypeInnerName)
```

<a id="sym-1039239"></a>

## SGraphNodeResizable::InSelectionArea

Source/Editor/GraphEditor/Private/SGraphNodeResizable.cpp, строка 35 · function

```
bool SGraphNodeResizable::InSelectionArea(EResizableWindowZone InMouseZone) const
```

AST · строки 35–40

```
37 Возвращает ( (InMouseZone == CRWZ_RightBorder) || (InMouseZone == CRWZ_BottomBorder) || (InMouseZone == CRWZ_BottomRightBorder) || (InMouseZone == CRWZ_LeftBorder) || (InMouseZone == CRWZ_TopBorder) || (InMouseZone == CRWZ_TopLeftBorder) || (InMouseZone == CRWZ_TopRightBorder) || (InMouseZone == CRWZ_BottomLeftBorder) )
```

<a id="sym-1039240"></a>

## SGraphNodeResizable::OnMouseEnter

Source/Editor/GraphEditor/Private/SGraphNodeResizable.cpp, строка 42 · function

```
void SGraphNodeResizable::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 42–51

```
45 Если ( !bUserIsDragging )
47   Объявляет — FVector2f LocalMouseCoordinates = MyGeometry.AbsoluteToLocal( MouseEvent.GetScreenSpacePosition() );
48   Записывает в MouseZone значение FindMouseZone(LocalMouseCoordinates)
49   Вызывает SNodePanel::SNode::OnMouseEnter( MyGeometry, MouseEvent )
```

<a id="sym-1039241"></a>

## SGraphNodeResizable::OnMouseLeave

Source/Editor/GraphEditor/Private/SGraphNodeResizable.cpp, строка 53 · function

```
void SGraphNodeResizable::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 53–61

```
55 Если ( !bUserIsDragging )
58   Записывает в MouseZone значение CRWZ_NotInWindow
59   Вызывает SNodePanel::SNode::OnMouseLeave( MouseEvent )
```

<a id="sym-1039242"></a>

## SGraphNodeResizable::OnCursorQuery

Source/Editor/GraphEditor/Private/SGraphNodeResizable.cpp, строка 63 · function

```
FCursorReply SGraphNodeResizable::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 63–91

```
65 Если (MouseZone == CRWZ_RightBorder || MouseZone == CRWZ_LeftBorder)
68   Возвращает FCursorReply::Cursor(EMouseCursor::ResizeLeftRight)
70 Иначе
70   Если (MouseZone == CRWZ_BottomRightBorder || MouseZone == CRWZ_TopLeftBorder)
73     Возвращает FCursorReply::Cursor( EMouseCursor::ResizeSouthEast )
75   Иначе
75     Если (MouseZone == CRWZ_BottomBorder || MouseZone == CRWZ_TopBorder)
78       Возвращает FCursorReply::Cursor(EMouseCursor::ResizeUpDown)
80     Иначе
80       Если (MouseZone == CRWZ_BottomLeftBorder || MouseZone == CRWZ_TopRightBorder)
83         Возвращает FCursorReply::Cursor( EMouseCursor::ResizeSouthWest )
85       Иначе
85         Если (MouseZone == CRWZ_TitleBar)
87           Возвращает FCursorReply::Cursor(EMouseCursor::CardinalCross)
90 Возвращает FCursorReply::Unhandled()
```

<a id="sym-1039243"></a>

## SGraphNodeResizable::OnMouseButtonDown

Source/Editor/GraphEditor/Private/SGraphNodeResizable.cpp, строка 93 · function

```
FReply SGraphNodeResizable::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 93–109

```
95 Если ( InSelectionArea() && (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton) && IsEditable.Get() )
97   Записывает в bUserIsDragging значение true
98   Записывает в StoredUserSize значение UserSize
99   Записывает в DragSize значение UserSize
101   Вызывает InitNodeAnchorPoint()
103   Возвращает FReply::Handled().CaptureMouse( SharedThis(this) )
105 Иначе
107   Возвращает FReply::Unhandled()
```

<a id="sym-1039244"></a>

## SGraphNodeResizable::OnMouseButtonUp

Source/Editor/GraphEditor/Private/SGraphNodeResizable.cpp, строка 111 · function

```
FReply SGraphNodeResizable::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 111–130

```
113 Если ( (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton) && bUserIsDragging )
115   Записывает в bUserIsDragging значение false
118   Записывает в UserSize.X значение FMath::RoundToFloat(UserSize.X)
119   Записывает в UserSize.Y значение FMath::RoundToFloat(UserSize.Y)
121   Вызывает GetNodeObj()->ResizeNode(UserSize)
122   Вызывает Invalidate(EInvalidateWidgetReason::Prepass)
125   Вызывает ResizeTransactionPtr.Reset()
127   Возвращает FReply::Handled().ReleaseMouseCapture()
129 Возвращает FReply::Unhandled()
```

<a id="sym-1039245"></a>

## SGraphNodeResizable::OnMouseMove

Source/Editor/GraphEditor/Private/SGraphNodeResizable.cpp, строка 133 · function

```
FReply SGraphNodeResizable::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 133–229

```
135 Если (bUserIsDragging)
137   Объявляет — FVector2f GraphSpaceCoordinates = NodeCoordToGraphCoord( MouseEvent.GetScreenSpacePosition() );
138   Объявляет — FVector2f OldGraphSpaceCoordinates = NodeCoordToGraphCoord( MouseEvent.GetLastScreenSpacePosition() );
139   Объявляет — TSharedPtr<SWindow> OwnerWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
140   Объявляет — FVector2f Delta = (GraphSpaceCoordinates - OldGraphSpaceCoordinates) / (OwnerWindow.IsValid() ? OwnerWindow->GetDPIScaleFactor() : 1.0f);
144   Если ( MouseZone == CRWZ_LeftBorder || MouseZone == CRWZ_RightBorder )
146     Записывает в Delta.Y значение 0.0f
148   Иначе
148     Если ( MouseZone == CRWZ_TopBorder || MouseZone == CRWZ_BottomBorder )
150       Записывает в Delta.X значение 0.0f
154   Объявляет — FVector2f DeltaNodeSize = Delta;
157   Если ( (MouseZone == CRWZ_LeftBorder) || (MouseZone == CRWZ_TopBorder) || (MouseZone == CRWZ_TopLeftBorder) )
159     Записывает в DeltaNodeSize значение -DeltaNodeSize
161   Иначе
161     Если ( MouseZone == CRWZ_TopRightBorder )
163       Записывает в DeltaNodeSize.Y значение -DeltaNodeSize.Y
165     Иначе
165       Если ( MouseZone == CRWZ_BottomLeftBorder )
167         Записывает в DeltaNodeSize.X значение -DeltaNodeSize.X
170   Обновляет DragSize.X операцией += с DeltaNodeSize.X
171   Обновляет DragSize.Y операцией += с DeltaNodeSize.Y
173   Объявляет — const float SnapSize = static_cast<float>(SNodePanel::GetSnapGridSize());
174   Объявляет — FVector2f SnappedSize;
175   Записывает в SnappedSize.X значение SnapSize * FMath::RoundToFloat( DragSize.X/SnapSize )
176   Записывает в SnappedSize.Y значение SnapSize * FMath::RoundToFloat( DragSize.Y/SnapSize )
179   Объявляет — const FVector2f MinSize = GetNodeMinimumSize2f();
180   Записывает в SnappedSize.X значение FMath::Max( SnappedSize.X, MinSize.X )
181   Записывает в SnappedSize.Y значение FMath::Max( SnappedSize.Y, MinSize.Y )
183   Объявляет — const FVector2f MaxSize = GetNodeMaximumSize2f();
184   Записывает в SnappedSize.X значение FMath::Min( SnappedSize.X, MaxSize.X )
185   Записывает в SnappedSize.Y значение FMath::Min( SnappedSize.Y, MaxSize.Y )
187   Объявляет — FVector2f DeltaNodePos(0.0f,0.0f);
189   Если ( UserSize != SnappedSize )
192     Если ( MouseZone != CRWZ_BottomBorder && MouseZone != CRWZ_RightBorder && MouseZone != CRWZ_BottomRightBorder )
195       Записывает в DeltaNodePos значение UserSize - SnappedSize
198       Если ( MouseZone == CRWZ_BottomLeftBorder )
200         Записывает в DeltaNodePos.Y значение 0.0f
202       Иначе
202         Если ( MouseZone == CRWZ_TopRightBorder )
204           Записывает в DeltaNodePos.X значение 0.0f
207     Записывает в UserSize значение SnappedSize
208     Вызывает GraphNode->ResizeNode( UserSize )
209     Записывает в DeltaNodePos значение GetCorrectedNodePosition() - GetPosition2f()
210     Вызывает Invalidate(EInvalidateWidgetReason::Prepass)
213   Если (!ResizeTransactionPtr.IsValid() && UserSize != StoredUserSize)
217     Записывает в ResizeTransactionPtr значение MakeShareable(new FScopedTransaction(NSLOCTEXT("GraphEditor", "ResizeNodeAction", "Resize Node")))
220   Объявляет — SGraphNode::FNodeSet NodeFilter;
221   Вызывает SGraphNode::MoveTo( GetPosition2f() + DeltaNodePos, NodeFilter )
223 Иначе
225   Объявляет — const FVector2f LocalMouseCoordinates = MyGeometry.AbsoluteToLocal( MouseEvent.GetScreenSpacePosition() );
226   Записывает в MouseZone значение FindMouseZone(LocalMouseCoordinates)
228 Возвращает SGraphNode::OnMouseMove( MyGeometry, MouseEvent )
```

<a id="sym-1039246"></a>

## SGraphNodeResizable::InitNodeAnchorPoint

Source/Editor/GraphEditor/Private/SGraphNodeResizable.cpp, строка 231 · function

```
void SGraphNodeResizable::InitNodeAnchorPoint()
```

AST · строки 231–247

```
233 Записывает в NodeAnchorPoint значение GetPosition2f()
235 Если ( (MouseZone == CRWZ_LeftBorder) || (MouseZone == CRWZ_TopBorder) || (MouseZone == CRWZ_TopLeftBorder) )
237   Обновляет NodeAnchorPoint операцией += с UserSize
239 Иначе
239   Если ( MouseZone == CRWZ_BottomLeftBorder )
241     Обновляет NodeAnchorPoint.X операцией += с UserSize.X
243   Иначе
243     Если ( MouseZone == CRWZ_TopRightBorder )
245       Обновляет NodeAnchorPoint.Y операцией += с UserSize.Y
```

<a id="sym-1039247"></a>

## SGraphNodeResizable::GetCorrectedNodePosition

Source/Editor/GraphEditor/Private/SGraphNodeResizable.cpp, строка 250 · function

```
UE::Slate::FDeprecateVector2DResult SGraphNodeResizable::GetCorrectedNodePosition() const
```

AST · строки 250–268

```
252 Объявляет — FVector2f CorrectedPos = NodeAnchorPoint;
254 Если ( (MouseZone == CRWZ_LeftBorder) || (MouseZone == CRWZ_TopBorder) || (MouseZone == CRWZ_TopLeftBorder) )
256   Обновляет CorrectedPos операцией -= с UserSize
258 Иначе
258   Если ( MouseZone == CRWZ_BottomLeftBorder )
260     Обновляет CorrectedPos.X операцией -= с UserSize.X
262   Иначе
262     Если ( MouseZone == CRWZ_TopRightBorder )
264       Обновляет CorrectedPos.Y операцией -= с UserSize.Y
267 Возвращает CorrectedPos
```

<a id="sym-1039248"></a>

## SGraphNodeResizable::FindMouseZone

Source/Editor/GraphEditor/Private/SGraphNodeResizable.cpp, строка 269 · function

```
SGraphNodeResizable::EResizableWindowZone SGraphNodeResizable::FindMouseZone(const FVector2f & LocalMouseCoordinates) const
```

AST с фрагментами · строки 269–274

```
271 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return FindMouseZone(FVector2D(LocalMouseCoordinates));
273 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1039249"></a>

## SGraphNodeResizable::FindMouseZone

Source/Editor/GraphEditor/Private/SGraphNodeResizable.cpp, строка 276 · function

```
SGraphNodeResizable::EResizableWindowZone SGraphNodeResizable::FindMouseZone(const FVector2D & LocalMouseCoordinates) const
```

AST · строки 276–367

```
278 Объявляет — EResizableWindowZone OutMouseZone = CRWZ_NotInWindow;
279 Объявляет — FSlateRect HitResultBorderSize = GetHitTestingBorder();
280 Объявляет — const FVector2f NodeSize = GetDesiredSize();
281 Объявляет — const FVector2f& LocalMouseCoords = UE::Slate::CastToVector2f(LocalMouseCoordinates);
282 Объявляет — const float TitleBarHeight = GetTitleBarHeight();
284 Объявляет — const float Zoom = GetOwnerPanel()->GetZoomAmount();
286 Если (Zoom > 0.0f && Zoom < 1.0f)
289   Объявляет — const float Scale = 1.0f / Zoom;
290   Записывает в HitResultBorderSize значение FSlateRect(HitResultBorderSize.Left * Scale, HitResultBorderSize.Top * Scale, HitResultBorderSize.Right * Scale, HitResultBorderSize.Bottom * Scale)
294 Если (LocalMouseCoords.Y > (NodeSize.Y - HitResultBorderSize.Bottom))
296   Записывает в OutMouseZone значение CRWZ_BottomBorder
298 Иначе
298   Если (TitleBarHeight <= HitResultBorderSize.Top * 1.5f)
301     Объявляет — const float LargestZone = FMath::Max(TitleBarHeight, HitResultBorderSize.Top);
305     Если (LocalMouseCoords.Y < LargestZone * 0.4)
307       Записывает в OutMouseZone значение CRWZ_TopBorder
309     Иначе
309       Если (LocalMouseCoords.Y < LargestZone)
311         Записывает в OutMouseZone значение CRWZ_TitleBar
314   Иначе
314     Если (LocalMouseCoords.Y <= (HitResultBorderSize.Top))
316       Записывает в OutMouseZone значение CRWZ_TopBorder
318     Иначе
318       Если (LocalMouseCoords.Y <= TitleBarHeight)
320         Записывает в OutMouseZone значение CRWZ_TitleBar
323 Если (LocalMouseCoords.X > (NodeSize.X - HitResultBorderSize.Right))
325   Если (OutMouseZone == CRWZ_BottomBorder)
327     Записывает в OutMouseZone значение CRWZ_BottomRightBorder
329   Иначе
329     Если (OutMouseZone == CRWZ_TopBorder)
331       Записывает в OutMouseZone значение CRWZ_TopRightBorder
333     Иначе
335       Записывает в OutMouseZone значение CRWZ_RightBorder
338 Иначе
338   Если (LocalMouseCoords.X <= HitResultBorderSize.Left)
340     Если (OutMouseZone == CRWZ_TopBorder)
342       Записывает в OutMouseZone значение CRWZ_TopLeftBorder
344     Иначе
344       Если (OutMouseZone == CRWZ_BottomBorder)
346         Записывает в OutMouseZone значение CRWZ_BottomLeftBorder
348       Иначе
350         Записывает в OutMouseZone значение CRWZ_LeftBorder
355 Если (OutMouseZone == CRWZ_NotInWindow)
357   Если (LocalMouseCoords.Y > HitResultBorderSize.Top)
359     Записывает в OutMouseZone значение CRWZ_InWindow
361   Иначе
361     Если (LocalMouseCoords.X > HitResultBorderSize.Left)
363       Записывает в OutMouseZone значение CRWZ_InWindow
366 Возвращает OutMouseZone
```

<a id="sym-1039250"></a>

## SGraphNodeResizable::GetTitleBarHeight

Source/Editor/GraphEditor/Private/SGraphNodeResizable.cpp, строка 369 · function

```
float SGraphNodeResizable::GetTitleBarHeight() const
```

AST · строки 369–373

```
372 Возвращает GraphNodeResizableDefs::DefaultTitleBarHeight
```

<a id="sym-1039251"></a>

## SGraphNodeResizable::GetNodeMinimumSize

Source/Editor/GraphEditor/Private/SGraphNodeResizable.cpp, строка 375 · function

```
FVector2D SGraphNodeResizable::GetNodeMinimumSize() const
```

Возвращает результат FVector2D с аргументами GraphNodeResizableDefs::MinNodeSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 375–378

```
377 Возвращает FVector2D(GraphNodeResizableDefs::MinNodeSize)
```

<a id="sym-1039252"></a>

## SGraphNodeResizable::GetNodeMinimumSize2f

Source/Editor/GraphEditor/Private/SGraphNodeResizable.cpp, строка 380 · function

```
FVector2f SGraphNodeResizable::GetNodeMinimumSize2f() const
```

AST с фрагментами · строки 380–385

```
382 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return UE::Slate::CastToVector2f(GetNodeMinimumSize());
384 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1039253"></a>

## SGraphNodeResizable::GetNodeMaximumSize

Source/Editor/GraphEditor/Private/SGraphNodeResizable.cpp, строка 387 · function

```
FVector2D SGraphNodeResizable::GetNodeMaximumSize() const
```

AST · строки 387–390

```
389 Возвращает GraphNodeResizableDefs::MaxNodeSize
```

<a id="sym-1039254"></a>

## SGraphNodeResizable::GetNodeMaximumSize2f

Source/Editor/GraphEditor/Private/SGraphNodeResizable.cpp, строка 392 · function

```
FVector2f SGraphNodeResizable::GetNodeMaximumSize2f() const
```

AST с фрагментами · строки 392–397

```
394 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return UE::Slate::CastToVector2f(GetNodeMaximumSize());
396 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1039255"></a>

## SGraphNodeResizable::GetHitTestingBorder

Source/Editor/GraphEditor/Private/SGraphNodeResizable.cpp, строка 399 · function

```
FSlateRect SGraphNodeResizable::GetHitTestingBorder() const
```

AST · строки 399–402

```
401 Возвращает GraphNodeResizableDefs::HitResultBorderSize
```

<a id="sym-1039256"></a>

## SGraphPaletteItem::Construct

Source/Editor/GraphEditor/Private/SGraphPalette.cpp, строка 35 · function

```
void SGraphPaletteItem::Construct(const FArguments & InArgs,FCreateWidgetForActionData * const InCreateData)
```

AST · строки 35–70

```
37 Вызывает check(InCreateData->Action.IsValid())
39 Объявляет — TSharedPtr<FEdGraphSchemaAction> GraphAction = InCreateData->Action;
40 Записывает в ActionPtr значение InCreateData->Action
43 Объявляет — const FSlateBrush* IconBrush = FAppStyle::GetBrush(TEXT("NoBrush"));
44 Объявляет — FSlateColor IconColor = FSlateColor::UseForeground();
45 Объявляет — FText IconToolTip = GraphAction->GetTooltipDescription();
46 Объявляет — bool bIsReadOnly = false;
48 Объявляет — TSharedRef<SWidget> IconWidget = CreateIconWidget( IconToolTip, IconBrush, IconColor );
49 Объявляет — TSharedRef<SWidget> NameSlotWidget = CreateTextSlotWidget(InCreateData, bIsReadOnly );
52 Операция — this->ChildSlot [ SNew(SHorizontalBox) // Icon slot +SHorizontalBox::Slot() .AutoWidth() [ IconWidget ] // Name slot +SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) .Padding(3,0) [ NameSlotWidget ] ]
```

<a id="sym-1039257"></a>

## SGraphPaletteItem::OnDrop

Source/Editor/GraphEditor/Private/SGraphPalette.cpp, строка 72 · function

```
FReply SGraphPaletteItem::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 72–81

```
74 Объявляет — TSharedPtr<FGraphEditorDragDropAction> GraphDropOp = DragDropEvent.GetOperationAs<FGraphEditorDragDropAction>();
75 Если (GraphDropOp.IsValid())
77   Вызывает GraphDropOp->DroppedOnAction(ActionPtr.Pin().ToSharedRef())
78   Возвращает FReply::Handled()
80 Возвращает FReply::Unhandled()
```

<a id="sym-1039258"></a>

## SGraphPaletteItem::OnDragEnter

Source/Editor/GraphEditor/Private/SGraphPalette.cpp, строка 83 · function

```
void SGraphPaletteItem::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 83–90

```
85 Объявляет — TSharedPtr<FGraphEditorDragDropAction> GraphDropOp = DragDropEvent.GetOperationAs<FGraphEditorDragDropAction>();
86 Если (GraphDropOp.IsValid())
88   Вызывает GraphDropOp->SetHoveredAction( ActionPtr.Pin() )
```

<a id="sym-1039259"></a>

## SGraphPaletteItem::OnDragLeave

Source/Editor/GraphEditor/Private/SGraphPalette.cpp, строка 92 · function

```
void SGraphPaletteItem::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 92–99

```
94 Объявляет — TSharedPtr<FGraphEditorDragDropAction> GraphDropOp = DragDropEvent.GetOperationAs<FGraphEditorDragDropAction>();
95 Если (GraphDropOp.IsValid())
97   Вызывает GraphDropOp->SetHoveredAction( NULL )
```

<a id="sym-1039260"></a>

## SGraphPaletteItem::OnMouseButtonDown

Source/Editor/GraphEditor/Private/SGraphPalette.cpp, строка 101 · function

```
FReply SGraphPaletteItem::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 101–111

```
103 Если ( MouseButtonDownDelegate.IsBound() )
105   Если ( MouseButtonDownDelegate.Execute( ActionPtr ) == true )
107     Возвращает FReply::Handled()
110 Возвращает FReply::Unhandled()
```

<a id="sym-1039261"></a>

## SGraphPaletteItem::CreateIconWidget

Source/Editor/GraphEditor/Private/SGraphPalette.cpp, строка 113 · function

```
TSharedRef<SWidget> SGraphPaletteItem::CreateIconWidget(const FText & IconToolTip,const FSlateBrush * IconBrush,const FSlateColor & IconColor)
```

AST · строки 113–119

```
115 Возвращает SNew(SImage) .ToolTipText(IconToolTip) .Image(IconBrush) .ColorAndOpacity(IconColor)
```

<a id="sym-1039262"></a>

## SGraphPaletteItem::CreateIconWidget

Source/Editor/GraphEditor/Private/SGraphPalette.cpp, строка 121 · function

```
TSharedRef<SWidget> SGraphPaletteItem::CreateIconWidget(const FText & IconToolTip,const FSlateBrush * IconBrush,const FSlateColor & IconColor,const FString & DocLink,const FString & DocExcerpt,const FSlateBrush * SecondaryIconBrush,const FSlateColor & SecondaryColor)
```

AST · строки 121–129

```
123 Возвращает SPinTypeSelector::ConstructPinTypeImage( IconBrush, IconColor, SecondaryIconBrush, SecondaryColor, IDocumentation::Get()->CreateToolTip(IconToolTip, NULL, DocLink, DocExcerpt))
```

<a id="sym-1039263"></a>

## SGraphPaletteItem::CreateTextSlotWidget

Source/Editor/GraphEditor/Private/SGraphPalette.cpp, строка 131 · function

```
TSharedRef<SWidget> SGraphPaletteItem::CreateTextSlotWidget(FCreateWidgetForActionData * const InCreateData,TAttribute<bool> bIsReadOnly)
```

AST · строки 131–160

```
133 Объявляет — TSharedPtr< SWidget > DisplayWidget;
136 Если ( InCreateData->bHandleMouseButtonDown )
138   Записывает в MouseButtonDownDelegate значение InCreateData->MouseButtonDownDelegate
142 Если (InCreateData->bIsReadOnly)
144   Записывает в bIsReadOnly значение true
147 Записывает в InlineRenameWidget значение SAssignNew(DisplayWidget, SInlineEditableTextBlock) .Text(this, &SGraphPaletteItem::GetDisplayText) .HighlightText(InCreateData->HighlightText) .ToolTipText(this, &SGraphPaletteItem::GetItemTooltip) .OnTextCommitted(this, &SGraphPaletteItem::OnNameTextCommitted) .OnVerifyTextChanged(this, &SGraphPaletteItem::OnNameTextVerifyChanged) .IsSelected( InCreateData->IsRowSelectedDelegate ) .IsReadOnly( bIsReadOnly )
157 Вызывает InCreateData->OnRenameRequest->BindSP( InlineRenameWidget.Get(), &SInlineEditableTextBlock::EnterEditingMode )
159 Возвращает DisplayWidget.ToSharedRef()
```

<a id="sym-1039264"></a>

## SGraphPaletteItem::OnNameTextVerifyChanged

Source/Editor/GraphEditor/Private/SGraphPalette.cpp, строка 162 · function

```
bool SGraphPaletteItem::OnNameTextVerifyChanged(const FText & InNewText,FText & OutErrorMessage)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 162–165

```
164 Возвращает true
```

<a id="sym-1039265"></a>

## SGraphPaletteItem::OnNameTextCommitted

Source/Editor/GraphEditor/Private/SGraphPalette.cpp, строка 167 · function

```
void SGraphPaletteItem::OnNameTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit)
```

AST · строки 167–169

```
168 Пустое тело функции.
```

<a id="sym-1039266"></a>

## SGraphPaletteItem::GetDisplayText

Source/Editor/GraphEditor/Private/SGraphPalette.cpp, строка 171 · function

```
FText SGraphPaletteItem::GetDisplayText() const
```

AST · строки 171–174

```
173 Возвращает ActionPtr.Pin()->GetMenuDescription()
```

<a id="sym-1039267"></a>

## SGraphPaletteItem::GetItemTooltip

Source/Editor/GraphEditor/Private/SGraphPalette.cpp, строка 176 · function

```
FText SGraphPaletteItem::GetItemTooltip() const
```

AST · строки 176–179

```
178 Возвращает ActionPtr.Pin()->GetTooltipDescription()
```

<a id="sym-1039268"></a>

## SGraphPalette::Construct

Source/Editor/GraphEditor/Private/SGraphPalette.cpp, строка 185 · function

```
void SGraphPalette::Construct(const FArguments & InArgs)
```

AST · строки 185–231

```
188 Объявляет — FEditorWidgetsModule& EditorWidgetsModule = FModuleManager::LoadModuleChecked<FEditorWidgetsModule>("EditorWidgets");
189 Объявляет — TSharedRef<SWidget> AssetDiscoveryIndicator = EditorWidgetsModule.CreateAssetDiscoveryIndicator(EAssetDiscoveryIndicatorScaleMode::Scale_Vertical);
191 Операция — this->ChildSlot [ SNew(SBorder) .Padding(2.0f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) // Content list +SVerticalBox::Slot() [ SNew(SOverlay) +SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(GraphActionMenu, SGraphActionMenu) .OnActionDragged(this, &SGraphPalette::OnActionDragged) .OnCreateWidgetForAction(this, &SGraphPalette::OnCreateWidgetForAction) .OnCollectAllActions(this, &SGraphPalette::CollectAllActions) .AutoExpandActionMenu(InArgs._AutoExpandActionMenu) ] +SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Bottom) .Padding(FMargin(24, 0, 24, 0)) [ // Asset discovery indicator AssetDiscoveryIndicator ] ] ] ]
229 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
230 Вызывает AssetRegistryModule.Get().OnFilesLoaded().AddSP(this, &SGraphPalette::RefreshActionsList, true)
```

<a id="sym-1039269"></a>

## SGraphPalette::OnCreateWidgetForAction

Source/Editor/GraphEditor/Private/SGraphPalette.cpp, строка 233 · function

```
TSharedRef<SWidget> SGraphPalette::OnCreateWidgetForAction(FCreateWidgetForActionData * const InCreateData)
```

Возвращает результат SNew с аргументами SGraphPaletteItem, InCreateData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает SNew(SGraphPaletteItem, InCreateData)
```

<a id="sym-1039270"></a>

## SGraphPalette::OnActionDragged

Source/Editor/GraphEditor/Private/SGraphPalette.cpp, строка 238 · function

```
FReply SGraphPalette::OnActionDragged(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions,const FPointerEvent & MouseEvent)
```

AST · строки 238–248

```
240 Если ( InActions.Num() > 0 && InActions[0].IsValid() )
242   Объявляет — TSharedPtr<FEdGraphSchemaAction> InAction = InActions[0];
244   Возвращает FReply::Handled().BeginDragDrop(FGraphSchemaActionDragDropAction::New(InAction))
247 Возвращает FReply::Unhandled()
```

<a id="sym-1039271"></a>

## SGraphPalette::RefreshActionsList

Source/Editor/GraphEditor/Private/SGraphPalette.cpp, строка 250 · function

```
void SGraphPalette::RefreshActionsList(bool bPreserveExpansion)
```

Передаёт управление GraphActionMenu->RefreshAllActions с аргументами bPreserveExpansion. Сам вызов записан как отдельная инструкция.

AST · строки 250–253

```
252 Вызывает GraphActionMenu->RefreshAllActions(bPreserveExpansion)
```

<a id="sym-1039272"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 86 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGraphPanel,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1039273"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 91 · function

```
SLATE_IMPLEMENT_WIDGET(SGraphPanel)
```

Границы Ctags · строки 91–98

```
94 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, ShowGraphStateOverlayAttribute, EInvalidateWidgetReason::Paint)
95 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, ShouldDrawBackgroundAttribute, EInvalidateWidgetReason::Paint)
96 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, ShouldDrawSurroundingShadowAttribute, EInvalidateWidgetReason::Paint)
97 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, DisplayAsReadOnlyAttribute, EInvalidateWidgetReason::Paint)
```

<a id="sym-1039274"></a>

## SGraphPanel::SGraphPanel

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 101 · function

```
SGraphPanel::SGraphPanel()
```

AST · строки 101–107

```
102 Инициализирует — : ShowGraphStateOverlayAttribute(*this, true) , ShouldDrawBackgroundAttribute(*this, true) , ShouldDrawSurroundingShadowAttribute(*this, true) , DisplayAsReadOnlyAttribute(*this, false)
106 Пустое тело функции.
```

<a id="sym-1039275"></a>

## SGraphPanel::Construct

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 109 · function

```
void SGraphPanel::Construct(const SGraphPanel::FArguments & InArgs)
```

AST · строки 109–171

```
111 Вызывает SNodePanel::Construct()
113 Записывает в this->OnGetContextMenuFor значение InArgs._OnGetContextMenuFor
114 Записывает в this->GraphObj значение InArgs._GraphObj
115 Записывает в this->DiffResults значение InArgs._DiffResults
116 Записывает в this->FocusedDiffResult значение InArgs._FocusedDiffResult
117 Записывает в this->OnSelectionChangedDelegate значение InArgs._OnSelectionChanged
118 Вызывает SetIsEditable(InArgs._IsEditable)
119 Вызывает SetDisplayAsReadOnly(InArgs._DisplayAsReadOnly)
120 Записывает в this->OnNodeDoubleClicked значение InArgs._OnNodeDoubleClicked
121 Записывает в this->OnDropActors значение InArgs._OnDropActors
122 Записывает в this->OnDropStreamingLevels значение InArgs._OnDropStreamingLevels
123 Записывает в this->OnVerifyTextCommit значение InArgs._OnVerifyTextCommit
124 Записывает в this->OnTextCommitted значение InArgs._OnTextCommitted
125 Записывает в this->OnSpawnNodeByShortcutAtLocation значение InArgs._OnSpawnNodeByShortcutAtLocation
126 Записывает в this->OnUpdateGraphPanel значение InArgs._OnUpdateGraphPanel
127 Записывает в this->OnDisallowedPinConnection значение InArgs._OnDisallowedPinConnection
128 Записывает в this->OnDoubleClicked значение InArgs._OnDoubleClicked
129 Записывает в this->OnClicked значение InArgs._OnMouseButtonDown
130 Записывает в this->OnNodeSingleClicked значение InArgs._OnNodeSingleClicked
131 Записывает в this->bAllowZoom значение InArgs._AllowZoom
132 Записывает в this->bAllowPanning значение InArgs._AllowPanning
134 Записывает в this->bPreservePinPreviewConnection значение false
135 Записывает в this->PinVisibility значение SGraphEditor::Pin_Show
137 Записывает в CachedAllottedGeometryScaledSize значение FVector2f(160, 120)
138 Если (InArgs._InitialZoomToFit)
140   Вызывает ZoomToFit(/*bOnlySelection=*/ false)
141   Записывает в bTeleportInsteadOfScrollingWhenZoomingToFit значение true
144 Вызывает BounceCurve.AddCurve(0.0f, 1.0f)
146 Вызывает FEditorDelegates::BeginPIE.AddRaw( this, &SGraphPanel::OnBeginPIE )
147 Вызывает FEditorDelegates::EndPIE.AddRaw( this, &SGraphPanel::OnEndPIE )
150 Записывает в MyRegisteredGraphChangedDelegate значение FOnGraphChanged::FDelegate::CreateSP(this, &SGraphPanel::OnGraphChanged)
151 Записывает в MyRegisteredGraphChangedDelegateHandle значение this->GraphObj->AddOnGraphChangedHandler(MyRegisteredGraphChangedDelegate)
153 Вызывает SetShowGraphStateOverlay(InArgs._ShowGraphStateOverlay)
154 Записывает в AllowConnectionSlicing значение InArgs._AllowConnectionSlicing
155 Вызывает SetShouldDrawBackground(InArgs._ShouldDrawBackground)
156 Вызывает SetShouldDrawSurroundingShadow(InArgs._ShouldDrawSurroundingShadow)
158 Записывает в SavedMousePosForOnPaintEventLocalSpace значение FVector2f::ZeroVector
159 Записывает в PreviousFrameSavedMousePosForSplineOverlap значение FVector2f::ZeroVector
160 Записывает в PreviewConnectorEndpoint значение FVector2f::ZeroVector
162 Записывает в TimeLeftToInvalidatePerTick значение 0.0f
164 Записывает в bHasCustomPrepass значение true
165 Записывает в bCheckNodeGraphObjValidity значение false
167 Если (FNodeSnappingManager::IsNodeSnappingEnabled())
169   Записывает в NodeSnappingManager значение MakePimpl<FNodeSnappingManager>(StaticCastSharedRef<SGraphPanel>(AsShared()))
```

<a id="sym-1039276"></a>

## SGraphPanel::~SGraphPanel

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 173 · function

```
SGraphPanel::~SGraphPanel()
```

AST · строки 173–179

```
175 Вызывает FEditorDelegates::BeginPIE.RemoveAll( this )
176 Вызывает FEditorDelegates::EndPIE.RemoveAll( this )
178 Вызывает this->GraphObj->RemoveOnGraphChangedHandler(MyRegisteredGraphChangedDelegateHandle)
```

<a id="sym-1039277"></a>

## SGraphPanel::OnPaint

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 183 · function

```
int32 SGraphPanel::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 183–747

```
185 Записывает в CachedAllottedGeometryScaledSize значение AllottedGeometry.GetLocalSize() * AllottedGeometry.Scale
188 Объявляет — FWidgetStyle FadedStyle = InWidgetStyle;
189 Вызывает FadedStyle.BlendColorAndOpacityTint(FLinearColor(0.45f,0.45f,0.45f,0.30f))
192 Объявляет — const UEditorExperimentalSettings& Options = *GetDefault<UEditorExperimentalSettings>();
194 Если (GetShouldDrawBackground())
196   Объявляет — const FSlateBrush* DefaultBackground = FAppStyle::GetBrush(TEXT("Graph.Panel.SolidBackground"));
197   Объявляет — const FSlateBrush* CustomBackground = &GetDefault<UEditorStyleSettings>()->GraphBackgroundBrush;
198   Объявляет — const FSlateBrush* BackgroundImage = CustomBackground->HasUObject() ? CustomBackground : DefaultBackground;
199   Вызывает PaintBackgroundAsLines(BackgroundImage, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
202 Объявляет — const float ZoomFactor = AllottedGeometry.Scale * GetZoomAmount();
204 Объявляет — FArrangedChildren ArrangedChildren(EVisibility::Visible);
205 Вызывает ArrangeChildNodes(AllottedGeometry, ArrangedChildren)
208 Объявляет — const bool bDrawShadowsThisFrame = GetCurrentLOD() > EGraphRenderingLOD::LowestDetail;
214 Объявляет — const int32 CommentNodeShadowLayerId = LayerId++;
215 Объявляет — const int32 CommentNodeLayerId = LayerId++;
217 Объявляет — const int32 NodeDiffHighlightLayerID = LayerId++;
221 Объявляет — const int32 WireLayerId = LayerId++;
223 Объявляет — const int32 NodeShadowsLayerId = LayerId;
224 Объявляет — const int32 NodeLayerId = NodeShadowsLayerId + 1;
225 Объявляет — int32 MaxLayerId = NodeLayerId;
227 Объявляет — const FPaintArgs NewArgs = Args.WithNewParent(this);
229 Объявляет — const FVector2f NodeShadowSize = UE::Slate::CastToVector2f(GetDefault<UGraphEditorSettings>()->GetShadowDeltaSize());
230 Объявляет — const UEdGraphSchema* Schema = GraphObj->GetSchema();
234 Объявляет — TMap<UEdGraphNode*, FDiffSingleResult> NodeDiffResults;
235 Объявляет — TMap<UEdGraphPin*, FDiffSingleResult> PinDiffResults;
236 Если (DiffResults.IsValid())
239   Перебор — for (const FDiffSingleResult& Result : *DiffResults)
241     Если (Result.Pin1)
243       Вызывает PinDiffResults.FindOrAdd(Result.Pin1, Result)
246       Если (ZoomLevel <= 6)
248         Вызывает NodeDiffResults.FindOrAdd(Result.Pin1->GetOwningNode(), Result)
251     Иначе
251       Если (Result.Node1)
253         Вызывает NodeDiffResults.FindOrAdd(Result.Node1, Result)
258   Перебор — for (const FDiffSingleResult& Result : *DiffResults)
260     Если (Result.Pin2)
262       Вызывает PinDiffResults.FindOrAdd(Result.Pin2, Result)
265       Если (ZoomLevel <= 6)
267         Вызывает NodeDiffResults.FindOrAdd(Result.Pin2->GetOwningNode(), Result)
270     Иначе
270       Если (!Result.Pin1 && Result.Node2)
272         Вызывает NodeDiffResults.FindOrAdd(Result.Node2, Result)
280 Объявляет — const FGraphPanelSelectionSet* SelectionToVisualize = &ObjectPtrDecay(SelectionManager.SelectedNodes);
281 Объявляет — decltype(SelectionManager.SelectedNodes) SelectionPreview;
282 Если ( Marquee.IsValid() )
284   Вызывает ApplyMarqueeSelection(Marquee, ObjectPtrDecay(SelectionManager.SelectedNodes), SelectionPreview)
285   Записывает в SelectionToVisualize значение &ObjectPtrDecay(SelectionPreview)
289 Объявляет — FKismetNodeInfoContext Context(GraphObj);
292 Объявляет — TArray<int32> PaintOrder;
293 Объявляет — TArray<int32> SelectedIndices;
294 Вызывает PaintOrder.Reserve(ArrangedChildren.Num())
295 Вызывает SelectedIndices.Reserve(ArrangedChildren.Num())
296 Цикл — for (int32 i = 0; i < ArrangedChildren.Num(); ++i)
298   Если (SelectionToVisualize->Contains(StaticCastSharedRef<SNodePanel::SNode>(ArrangedChildren[i].Widget)->GetObjectBeingDisplayed()))
300     Вызывает SelectedIndices.Add(i)
302   Иначе
304     Вызывает PaintOrder.Add(i)
307 Объявляет — const int32 FirstSelectedIndex = PaintOrder.Num();
308 Вызывает PaintOrder.Append(SelectedIndices)
312 Цикл — for (int32 OrderIndex = 0; OrderIndex < PaintOrder.Num(); ++OrderIndex)
314   Объявляет — int32 ChildIndex = PaintOrder[OrderIndex];
315   Объявляет — const bool bSelected = (OrderIndex >= FirstSelectedIndex);
316   Объявляет — FArrangedWidget& CurWidget = ArrangedChildren[ChildIndex];
317   Объявляет — TSharedRef<SGraphNode> ChildNode = StaticCastSharedRef<SGraphNode>(CurWidget.Widget);
320   Объявляет — int32 ShadowLayerId = bSelected ? MaxLayerId : NodeShadowsLayerId;
321   Объявляет — int32 ChildLayerId = MaxLayerId;
325   Объявляет — UObject* NodeObj = ChildNode->GetObjectBeingDisplayed();
326   Если (NodeObj && NodeObj->IsA(UEdGraphNode_Comment::StaticClass()))
328     Записывает в ShadowLayerId значение CommentNodeShadowLayerId
329     Записывает в ChildLayerId значение CommentNodeLayerId
334   Объявляет — UEdGraphNode* NodeObj = Cast<UEdGraphNode>(ChildNode->GetObjectBeingDisplayed());
335   Объявляет — float Alpha = 1.0f;
338   Если ( bSelected && ChildNode->IsRenamePending() )
341     Объявляет — TSharedPtr<SWindow> OwnerWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
342     Если (!OwnerWindow.IsValid() || FSlateApplication::Get().HasFocusedDescendants(OwnerWindow.ToSharedRef()))
344       Вызывает ChildNode->ApplyRename()
349   Если (DiffResults.IsValid())
352     Если (NodeDiffResults.Contains(NodeObj))
354       Объявляет — const FDiffSingleResult& DiffResult = NodeDiffResults[NodeObj];
355       Перебор — for (const SNode::DiffHighlightInfo& Highlight : ChildNode->GetDiffHighlights(DiffResult))
357         Вызывает FSlateDrawElement::MakeBox( OutDrawElements, NodeDiffHighlightLayerID, CurWidget.Geometry.ToInflatedPaintGeometry(NodeShadowSize), Highlight.Brush, ESlateDrawEffect::None, Highlight.Tint )
370   Перебор — for (UEdGraphPin* Pin : NodeObj->Pins)
372     Если (TSharedPtr<SGraphPin> PinWidget = ChildNode->FindWidgetForPin(Pin))
374       Если (FDiffSingleResult* DiffResult = PinDiffResults.Find(Pin))
377         Если (DiffResults.IsValid() && FocusedDiffResult.IsSet())
379           Объявляет — const int32 Index = FocusedDiffResult.Get();
380           Если (DiffResults->IsValidIndex(Index))
382             Объявляет — const FDiffSingleResult& Focused = (*DiffResults)[Index];
383             Вызывает PinWidget->SetDiffHighlighted(*DiffResult == Focused)
387         Объявляет — FLinearColor PinDiffColor = DiffResult->GetDisplayColor();
388         Записывает в PinDiffColor.A значение 0.7f
389         Вызывает PinWidget->SetPinDiffColor(PinDiffColor)
390         Вызывает PinWidget->SetFadeConnections(false)
392       Иначе
394         Вызывает PinWidget->SetDiffHighlighted(false)
395         Вызывает PinWidget->SetPinDiffColor(TOptional<FLinearColor>())
398         Вызывает PinWidget->SetFadeConnections(ZoomLevel <= 6 && (!NodeDiffResults.Contains(NodeObj) || NodeDiffResults[NodeObj].Pin1))
404   Если (bDrawShadowsThisFrame || bSelected)
407     Вызывает ChildNode->DrawChildrenNodeShadow( *SelectionToVisualize, /*FSlateWindowElementList& */OutDrawElements, ShadowLayerId, CurWidget.Geometry, FLinearColor(1.0f, 1.0f, 1.0f, Alpha) )
418   Объявляет — const SNodePanel::SNode::FNodeSlot* CommentSlot = ChildNode->GetSlot( ENodeZone::TopCenter );
419   Объявляет — float CommentBubbleY = CommentSlot ? -CommentSlot->GetSlotOffset().Y : 0.f;
420   Записывает в Context.bSelected значение bSelected
421   Объявляет — TArray<FGraphInformationPopupInfo> Popups;
424   Вызывает ChildNode->GetNodeInfoPopups(&Context, /*out*/ Popups)
427   Цикл — for (int32 PopupIndex = 0; PopupIndex < Popups.Num(); ++PopupIndex)
429     Объявляет — FGraphInformationPopupInfo& Popup = Popups[PopupIndex];
430     Вызывает PaintComment(Popup.Message, CurWidget.Geometry, MyCullingRect, OutDrawElements, ChildLayerId, Popup.BackgroundColor, /*inout*/ CommentBubbleY, InWidgetStyle)
434   Объявляет — int32 CurWidgetsMaxLayerId;
437   Объявляет — TSharedPtr< SGraphPin > OnlyStartPin = (1 == PreviewConnectorFromPins.Num()) ? PreviewConnectorFromPins[0].FindInGraphPanel(*this) : TSharedPtr< SGraphPin >();
438   Объявляет — const bool bNodeIsNotUsableInCurrentContext = Schema->FadeNodeWhenDraggingOffPin(NodeObj, OnlyStartPin.IsValid() ? OnlyStartPin.Get()->GetPinObj() : nullptr);
440   Объявляет — const bool bCleanDiff = DiffResults.IsValid() && !NodeDiffResults.Contains(NodeObj);
442   Объявляет — FWidgetStyle NodeStyleToUse = InWidgetStyle;
443   Если (bNodeIsNotUsableInCurrentContext)
445     Записывает в NodeStyleToUse значение FadedStyle
447   Иначе
447     Если (ZoomLevel <= 6 && bCleanDiff)
449       Записывает в NodeStyleToUse значение FadedStyle
451   Вызывает NodeStyleToUse.BlendColorAndOpacityTint(FLinearColor(1.0f, 1.0f, 1.0f, Alpha))
454   Записывает в CurWidgetsMaxLayerId значение CurWidget.Widget->Paint(NewArgs, CurWidget.Geometry, MyCullingRect, OutDrawElements, ChildLayerId, NodeStyleToUse, !DisplayAsReadOnlyAttribute.Get() && ShouldBeEnabled( bParentEnabled ) )
460   Объявляет — const FVector2f WidgetSize = CurWidget.Geometry.Size;
463   Объявляет — TArray<FOverlayBrushInfo> OverlayBrushes;
464   Вызывает ChildNode->GetOverlayBrushes(bSelected, WidgetSize, /*out*/ OverlayBrushes)
466   Цикл — for (int32 BrushIndex = 0; BrushIndex < OverlayBrushes.Num(); ++BrushIndex)
468     Объявляет — FOverlayBrushInfo& OverlayInfo = OverlayBrushes[BrushIndex];
469     Объявляет — const FSlateBrush* OverlayBrush = OverlayInfo.Brush;
470     Если (OverlayBrush != nullptr)
472       Объявляет — FPaintGeometry BouncedGeometry = CurWidget.Geometry.ToPaintGeometry(OverlayBrush->ImageSize, FSlateLayoutTransform(OverlayInfo.OverlayOffset));
475       Объявляет — const float BounceValue = FMath::Sin(2.0f * PI * BounceCurve.GetLerp());
476       Обновляет BouncedGeometry.DrawPosition операцией += с FVector2f(OverlayInfo.AnimationEnvelope * BounceValue * ZoomFactor)
478       Объявляет — FLinearColor FinalColorAndOpacity(InWidgetStyle.GetColorAndOpacityTint()* OverlayBrush->GetTint(InWidgetStyle));
481       Операция — CurWidgetsMaxLayerId++
482       Вызывает FSlateDrawElement::MakeBox( OutDrawElements, CurWidgetsMaxLayerId, BouncedGeometry, OverlayBrush, ESlateDrawEffect::None, FinalColorAndOpacity )
496   Объявляет — TArray<FOverlayWidgetInfo> OverlayWidgets = ChildNode->GetOverlayWidgets(bSelected, WidgetSize);
498   Цикл — for (int32 WidgetIndex = 0; WidgetIndex < OverlayWidgets.Num(); ++WidgetIndex)
500     Объявляет — FOverlayWidgetInfo& OverlayInfo = OverlayWidgets[WidgetIndex];
501     Если (SWidget* Widget = OverlayInfo.Widget.Get())
503       Вызывает FSlateAttributeMetaData::UpdateOnlyVisibilityAttributes(*Widget, FSlateAttributeMetaData::EInvalidationPermission::AllowInvalidationIfConstructed)
504       Если (Widget->GetVisibility() == EVisibility::Visible)
507         Вызывает Widget->SlatePrepass(AllottedGeometry.GetAccumulatedLayoutTransform().GetScale())
509         Объявляет — const FGeometry WidgetGeometry = CurWidget.Geometry.MakeChild(Widget->GetDesiredSize(), FSlateLayoutTransform(OverlayInfo.OverlayOffset));
511         Вызывает Widget->Paint(NewArgs, WidgetGeometry, MyCullingRect, OutDrawElements, CurWidgetsMaxLayerId, InWidgetStyle, bParentEnabled)
518   Записывает в MaxLayerId значение FMath::Max( MaxLayerId, CurWidgetsMaxLayerId + 1 )
522 Обновляет MaxLayerId операцией += с 1
525 Если (Children.Num() > 0 )
527   Записывает в ConnectionDrawingPolicy значение TUniquePtr<FConnectionDrawingPolicy>{ NodeFactory.IsValid() ? NodeFactory->CreateConnectionPolicy(Schema, WireLayerId, MaxLayerId, ZoomFactor, MyCullingRect, OutDrawElements, GraphObj) : FNodeFactory::CreateConnectionPolicy(Schema, WireLayerId, MaxLayerId, ZoomFactor, MyCullingRect, OutDrawElements, GraphObj) }
532   Объявляет — const bool bUseDrawStateCaching = ConnectionDrawingPolicy->UseDrawStateCaching();
536   Объявляет — const bool bShouldPreviewSliceLine = CurrentSlice.IsSet() && FSlateApplication::Get().GetModifierKeys().IsAltDown();
539   Если (bShouldPreviewSliceLine)
541     Объявляет — FMarqueeRect AbsoluteLine = FMarqueeRect(AllottedGeometry.LocalToAbsolute(GraphCoordToPanelCoord(CurrentSlice->Line.StartPoint)));
542     Вызывает AbsoluteLine.UpdateEndPoint(AllottedGeometry.LocalToAbsolute(GraphCoordToPanelCoord(CurrentSlice->Line.EndPoint)))
543     Вызывает ConnectionDrawingPolicy->SetSliceLine(AbsoluteLine)
545   Иначе
547     Объявляет — TArray<TSharedPtr<SGraphPin>> OverridePins;
548     Перебор — for (const FGraphPinHandle& Handle : PreviewConnectorFromPins)
550       Объявляет — TSharedPtr<SGraphPin> Pin = Handle.FindInGraphPanel(*this);
551       Если (Pin.IsValid() && Pin->GetPinObj())
553         Вызывает OverridePins.Add(Pin)
557     Вызывает ConnectionDrawingPolicy->SetHoveredPins(CurrentHoveredPins, OverridePins, TimeWhenMouseEnteredPin)
558     Вызывает ConnectionDrawingPolicy->SetMarkedPin(MarkedPin)
560     Вызывает ConnectionDrawingPolicy->SetAbsoluteMousePosition(AllottedGeometry.LocalToAbsolute(SavedMousePosForOnPaintEventLocalSpace))
562     Если (IsRelinkingConnection())
564       Вызывает ConnectionDrawingPolicy->SetRelinkConnections(RelinkConnections)
565       Вызывает ConnectionDrawingPolicy->SetSelectedNodes(GetSelectedGraphNodes())
570   Объявляет — TMap<TSharedRef<SWidget>, FArrangedWidget> PinGeometries;
571   Объявляет — TSet< TSharedRef<SWidget> > VisiblePins;
572   Цикл — for (int32 ChildIndex = 0; ChildIndex < Children.Num(); ++ChildIndex)
574     Объявляет — TSharedRef<SGraphNode> ChildNode = StaticCastSharedRef<SGraphNode>(Children[ChildIndex]);
577     Если (IsNodeCulled(ChildNode, AllottedGeometry) || ChildNode->IsHidingPinWidgets())
579       Объявляет — TArray< TSharedRef<SWidget> > NodePins;
580       Вызывает ChildNode->GetPins(NodePins)
582       Объявляет — const FVector2f NodeLoc = ChildNode->GetPosition2f();
583       Объявляет — const FGeometry SynthesizedNodeGeometry(GraphCoordToPanelCoord(NodeLoc) * AllottedGeometry.Scale, AllottedGeometry.AbsolutePosition, FVector2f::ZeroVector, 1.f);
585       Цикл — for (TArray< TSharedRef<SWidget> >::TConstIterator NodePinIterator(NodePins); NodePinIterator; ++NodePinIterator)
587         Объявляет — const SGraphPin& PinWidget = static_cast<const SGraphPin&>((*NodePinIterator).Get());
588         Если (PinWidget.GetPinObj())
590           Объявляет — FVector2f PinLoc = NodeLoc + UE::Slate::CastToVector2f(PinWidget.GetNodeOffset());
592           Объявляет — const FGeometry SynthesizedPinGeometry(GraphCoordToPanelCoord(PinLoc) * AllottedGeometry.Scale, AllottedGeometry.AbsolutePosition, FVector2f::ZeroVector, 1.f);
593           Вызывает PinGeometries.Add(*NodePinIterator, FArrangedWidget(*NodePinIterator, SynthesizedPinGeometry))
598       Вызывает ArrangedChildren.AddWidget( FArrangedWidget(ChildNode, SynthesizedNodeGeometry) )
600     Иначе
604       Вызывает ChildNode->GetPinsToDraw(VisiblePins)
609   Объявляет — TMap<TSharedRef<SWidget>, FArrangedWidget> VisiblePinGeometries;
611   Вызывает this->FindChildGeometries(AllottedGeometry, VisiblePins, VisiblePinGeometries)
612   Вызывает PinGeometries.Append(VisiblePinGeometries)
616   Если (PreviewConnectorFromPins.Num() > 0)
618     Перебор — for (const FGraphPinHandle& Handle : PreviewConnectorFromPins)
620       Объявляет — TSharedPtr< SGraphPin > CurrentStartPin = Handle.FindInGraphPanel(*this);
621       Если (!CurrentStartPin.IsValid() || !CurrentStartPin->GetPinObj())
623         Переходит к следующей итерации — continue;
625       Объявляет — const FArrangedWidget* PinGeometry = PinGeometries.Find( CurrentStartPin.ToSharedRef() );
627       Если (PinGeometry != nullptr)
629         Объявляет — FVector2f StartPoint;
630         Объявляет — FVector2f EndPoint;
632         Если (CurrentStartPin->GetDirection() == EGPD_Input)
634           Записывает в StartPoint значение AllottedGeometry.LocalToAbsolute(PreviewConnectorEndpoint)
635           Записывает в EndPoint значение FGeometryHelper::VerticalMiddleLeftOf( PinGeometry->Geometry ) - FVector2f(ConnectionDrawingPolicy->ArrowRadius.X, 0)
637         Иначе
639           Записывает в StartPoint значение FGeometryHelper::VerticalMiddleRightOf( PinGeometry->Geometry )
640           Записывает в EndPoint значение AllottedGeometry.LocalToAbsolute(PreviewConnectorEndpoint)
643         Вызывает ConnectionDrawingPolicy->DrawPreviewConnector(PinGeometry->Geometry, StartPoint, EndPoint, CurrentStartPin.Get()->GetPinObj())
646       Если (!bUseDrawStateCaching || !bIsDrawStateCached)
649         Вызывает ConnectionDrawingPolicy->SetIncompatiblePinDrawState(CurrentStartPin, VisiblePins)
652     Записывает в bIsDrawStateCached значение true
654   Иначе
657     Вызывает ConnectionDrawingPolicy->ResetIncompatiblePinDrawState(VisiblePins)
661   Вызывает ConnectionDrawingPolicy->Draw(PinGeometries, ArrangedChildren)
665   Объявляет — FGraphSplineOverlapResult OverlapData = ConnectionDrawingPolicy->SplineOverlapResult;
667   Если (OverlapData.IsValid())
669     Вызывает OverlapData.ComputeBestPin()
672     Объявляет — const FVector2f PaintAbsoluteSpaceMousePos = AllottedGeometry.LocalToAbsolute(SavedMousePosForOnPaintEventLocalSpace);
673     Объявляет — const int32 HoveredNodeIndex = SWidget::FindChildUnderPosition(ArrangedChildren, PaintAbsoluteSpaceMousePos);
674     Если (HoveredNodeIndex != INDEX_NONE)
676       Объявляет — TSharedRef<SGraphNode> HoveredNode = StaticCastSharedRef<SGraphNode>(ArrangedChildren[HoveredNodeIndex].Widget);
677       Объявляет — UEdGraphNode_Comment* CommentNode = Cast<UEdGraphNode_Comment>(HoveredNode->GetObjectBeingDisplayed());
678       Если (CommentNode == nullptr)
681         Записывает в OverlapData значение FGraphSplineOverlapResult(OverlapData.GetCloseToSpline())
687   Если (const_cast<SGraphPanel*>(this)->OnSplineHoverStateChanged(OverlapData))
690     Вызывает const_cast<SGraphPanel*>(this)->SetToolTip(ConnectionDrawingPolicy->GetConnectionToolTip(*this, OverlapData))
694   Если (bShouldPreviewSliceLine && ConnectionDrawingPolicy->DrawSliceLine())
697     Записывает в const_cast<SGraphPanel*>(this)->CurrentSlice->ConnectionsIntersectingSliceLine значение MoveTemp(ConnectionDrawingPolicy->ConnectionsIntersectingSliceLine)
701 Иначе
703   Вызывает ConnectionDrawingPolicy.Reset()
706 Если (GetShouldDrawSurroundingShadow())
709   Операция — ++MaxLayerId
710   Вызывает PaintSurroundSunkenShadow(FAppStyle::GetBrush(TEXT("Graph.Shadow")), AllottedGeometry, MyCullingRect, OutDrawElements, MaxLayerId)
713 Если (GetShowGraphStateOverlay())
715   Объявляет — const FSlateBrush* BorderBrush = nullptr;
716   Если ((GEditor->bIsSimulatingInEditor || GEditor->PlayWorld != nullptr))
719     Записывает в BorderBrush значение FAppStyle::GetBrush(TEXT("Graph.PlayInEditor"))
721   Иначе
721     Если (!GetIsEditable())
724       Записывает в BorderBrush значение FAppStyle::GetBrush(TEXT("Graph.ReadOnlyBorder"))
727   Если (BorderBrush != nullptr)
730     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, MaxLayerId, AllottedGeometry.ToPaintGeometry(), BorderBrush )
740 Вызывает PaintMarquee(AllottedGeometry, MyCullingRect, OutDrawElements, MaxLayerId)
743 Операция — ++MaxLayerId
744 Вызывает PaintSoftwareCursor(AllottedGeometry, MyCullingRect, OutDrawElements, MaxLayerId)
746 Возвращает MaxLayerId
```

<a id="sym-1039278"></a>

## SGraphPanel::OnSplineHoverStateChanged

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 749 · function

```
bool SGraphPanel::OnSplineHoverStateChanged(const FGraphSplineOverlapResult & NewSplineHoverState)
```

AST · строки 749–799

```
751 Объявляет — TSharedPtr<SGraphPin> OldPin1Widget;
752 Объявляет — TSharedPtr<SGraphPin> OldPin2Widget;
753 Вызывает PreviousFrameSplineOverlap.GetPinWidgets(*this, OldPin1Widget, OldPin2Widget)
755 Записывает в PreviousFrameSplineOverlap значение NewSplineHoverState
757 Объявляет — TSharedPtr<SGraphPin> NewPin1Widget;
758 Объявляет — TSharedPtr<SGraphPin> NewPin2Widget;
759 Вызывает PreviousFrameSplineOverlap.GetPinWidgets(*this, NewPin1Widget, NewPin2Widget)
761 Записывает в PreviousFrameSavedMousePosForSplineOverlap значение SavedMousePosForOnPaintEventLocalSpace
764 Если (OldPin1Widget.IsValid() && OldPin1Widget != NewPin1Widget && OldPin1Widget != NewPin2Widget)
766   Вызывает OldPin1Widget->OnMouseLeave(LastPointerEvent)
768   Вызывает SetToolTipText(FText())
771 Если (OldPin2Widget.IsValid() && OldPin2Widget != NewPin1Widget && OldPin2Widget != NewPin2Widget)
773   Вызывает OldPin2Widget->OnMouseLeave(LastPointerEvent)
775   Вызывает SetToolTipText(FText())
779 Объявляет — bool bChangedHover = false;
780 Если (NewPin1Widget.IsValid() && NewPin1Widget != OldPin1Widget && NewPin1Widget != OldPin2Widget)
782   Вызывает NewPin1Widget->OnMouseEnter(LastPointerGeometry, LastPointerEvent)
783   Записывает в bChangedHover значение true
786 Если (NewPin2Widget.IsValid() && NewPin2Widget != OldPin1Widget && NewPin2Widget != OldPin2Widget)
788   Вызывает NewPin2Widget->OnMouseEnter(LastPointerGeometry, LastPointerEvent)
789   Записывает в bChangedHover значение true
792 Если (bChangedHover)
796   Обновляет TimeWhenMouseEnteredPin операцией -= с 0.75f
798 Возвращает bChangedHover
```

<a id="sym-1039279"></a>

## SGraphPanel::SupportsKeyboardFocus

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 801 · function

```
bool SGraphPanel::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 801–804

```
803 Возвращает true
```

<a id="sym-1039280"></a>

## SGraphPanel::OnArrangeChildren

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 806 · function

```
void SGraphPanel::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 806–827

```
808 Вызывает SNodePanel::OnArrangeChildren(AllottedGeometry, ArrangedChildren)
810 Объявляет — FArrangedChildren MyArrangedChildren(ArrangedChildren.GetFilter());
811 Цикл — for (int32 ChildIndex = 0; ChildIndex < ArrangedChildren.Num(); ++ChildIndex)
813   Объявляет — FArrangedWidget& CurWidget = ArrangedChildren[ChildIndex];
814   Объявляет — TSharedRef<SGraphNode> ChildNode = StaticCastSharedRef<SGraphNode>(CurWidget.Widget);
816   Объявляет — TArray<FOverlayWidgetInfo> OverlayWidgets = ChildNode->GetOverlayWidgets(false, CurWidget.Geometry.Size);
818   Цикл — for (int32 WidgetIndex = 0; WidgetIndex < OverlayWidgets.Num(); ++WidgetIndex)
820     Объявляет — FOverlayWidgetInfo& OverlayInfo = OverlayWidgets[WidgetIndex];
822     Вызывает MyArrangedChildren.AddWidget(AllottedGeometry.MakeChild( OverlayInfo.Widget.ToSharedRef(), CurWidget.Geometry.Position + OverlayInfo.OverlayOffset, OverlayInfo.Widget->GetDesiredSize(), GetZoomAmount() ))
826 Вызывает ArrangedChildren.Append(MyArrangedChildren)
```

<a id="sym-1039281"></a>

## SGraphPanel::CustomPrepass

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 829 · function

```
bool SGraphPanel::CustomPrepass(float LayoutScaleMultiplier)
```

AST · строки 829–837

```
831 Если (bCheckNodeGraphObjValidity)
833   Записывает в bCheckNodeGraphObjValidity значение false
834   Вызывает RemoveAllNodesWithInvalidPointers()
836 Возвращает true
```

<a id="sym-1039282"></a>

## SGraphPanel::UpdateSelectedNodesPositions

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 839 · function

```
void SGraphPanel::UpdateSelectedNodesPositions(const FVector2f & PositionIncrement)
```

AST · строки 839–852

```
841 Объявляет — FScopedTransaction Transaction(NSLOCTEXT("GraphEditor", "NudgeNodeAction", "Nudge Node"));
842 Перебор — for (auto& NodeIt : SelectionManager.SelectedNodes)
844   Объявляет — TSharedRef<SNode>* pWidget = NodeToWidgetLookup.Find(NodeIt);
845   Если (pWidget != nullptr)
847     Объявляет — SNode& Widget = pWidget->Get();
848     Объявляет — SNode::FNodeSet NodeFilter;
849     Вызывает Widget.MoveTo(Widget.GetPosition2f() + PositionIncrement, NodeFilter)
```

<a id="sym-1039283"></a>

## SGraphPanel::OnKeyDown

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 854 · function

```
FReply SGraphPanel::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 854–1032

```
856 Если ( GetIsEditable() )
858   Объявляет — const bool bIsModifierActive = InKeyEvent.IsCommandDown() || InKeyEvent.IsAltDown() || InKeyEvent.IsShiftDown() || InKeyEvent.IsControlDown();
859   Если (!bIsModifierActive)
861     Объявляет — const float SnapGridSize = static_cast<float>(GetSnapGridSize());
862     Если ( InKeyEvent.GetKey() == EKeys::Up || InKeyEvent.GetKey() == EKeys::NumPadEight )
864       Вызывает UpdateSelectedNodesPositions(FVector2f(0.0f,-1.0f * SnapGridSize))
865       Возвращает FReply::Handled()
867     Если ( InKeyEvent.GetKey() == EKeys::Down || InKeyEvent.GetKey() == EKeys::NumPadTwo )
869       Вызывает UpdateSelectedNodesPositions(FVector2f(0.0f, SnapGridSize))
870       Возвращает FReply::Handled()
872     Если ( InKeyEvent.GetKey() == EKeys::Right || InKeyEvent.GetKey() == EKeys::NumPadSix )
874       Вызывает UpdateSelectedNodesPositions(FVector2f(SnapGridSize,0.0f))
875       Возвращает FReply::Handled()
877     Если ( InKeyEvent.GetKey() == EKeys::Left || InKeyEvent.GetKey() == EKeys::NumPadFour )
879       Вызывает UpdateSelectedNodesPositions(FVector2f(-1.0f * SnapGridSize,0.0f))
880       Возвращает FReply::Handled()
883   Объявляет — bool bZoomOutKeyEvent = false;
884   Объявляет — bool bZoomInKeyEvent = false;
886   Цикл — for (uint32 i = 0; i < static_cast<uint8>(EMultipleKeyBindingIndex::NumChords); ++i)
888     Объявляет — EMultipleKeyBindingIndex ChordIndex = static_cast<EMultipleKeyBindingIndex>(i);
889     Объявляет — const FInputChord& ZoomOutChord = *FGraphEditorCommands::Get().ZoomOut->GetActiveChord(ChordIndex);
890     Объявляет — const FInputChord& ZoomInChord = *FGraphEditorCommands::Get().ZoomIn->GetActiveChord(ChordIndex);
891     Обновляет bZoomOutKeyEvent операцией |= с ZoomOutChord.IsValidChord() && InKeyEvent.GetKey() == ZoomOutChord.Key
892     Обновляет bZoomInKeyEvent операцией |= с ZoomInChord.IsValidChord() && InKeyEvent.GetKey() == ZoomInChord.Key
895   Если (bZoomOutKeyEvent)
897     Вызывает ChangeZoomLevel(-1, CachedAllottedGeometryScaledSize / 2.f, InKeyEvent.IsControlDown())
898     Возвращает FReply::Handled()
900   Если ( bZoomInKeyEvent)
902     Вызывает ChangeZoomLevel(+1, CachedAllottedGeometryScaledSize / 2.f, InKeyEvent.IsControlDown())
903     Возвращает FReply::Handled()
909   Объявляет — UEdGraphPin* PreviewConnectionPin = PreviewConnectorFromPins.Num() == 1 ? PreviewConnectorFromPins[0].GetPinObj(*this) : nullptr;
910   Если (OnSpawnNodeByShortcutAtLocation.IsBound() && PreviewConnectionPin)
914     Объявляет — FVector2f NewNodePosition = PanelCoordToGraphCoord(MyGeometry.AbsoluteToLocal(FSlateApplication::Get().GetCursorPos()));
915     Объявляет — FInputChord KeyChord = FInputChord(InKeyEvent.GetKey(), EModifierKey::FromBools(InKeyEvent.IsControlDown(), InKeyEvent.IsAltDown(), InKeyEvent.IsShiftDown(), InKeyEvent.IsCommandDown()));
917     Объявляет — int32 NodeCountBefore = GraphObj->Nodes.Num();
918     Объявляет — FReply SpawnNodeReply = OnSpawnNodeByShortcutAtLocation.Execute(KeyChord, NewNodePosition);
919     Объявляет — int32 NodeCountAfter = GraphObj->Nodes.Num();
922     Объявляет — int32 NumSpawnedNodes = NodeCountAfter - NodeCountBefore;
923     Если (NumSpawnedNodes > 0)
925       Объявляет — TArrayView<UEdGraphNode* const> SpawnedNodes = MakeArrayView(&GraphObj->Nodes[NodeCountBefore], NumSpawnedNodes);
931       Если (NumSpawnedNodes == 1)
933         Объявляет — bool bWasAutoWired = false;
934         Перебор — for (const UEdGraphPin* Pin : SpawnedNodes[0]->Pins)
936           Если (Pin->LinkedTo.Num() > 0)
938             Записывает в bWasAutoWired значение true
939             Выходит из ближайшего цикла или switch — break;
943         Если (!bWasAutoWired)
945           Вызывает SpawnedNodes[0]->AutowireNewNode(PreviewConnectionPin)
951       Записывает в LastKeyChordDetected значение FInputChord()
955       Вызывает FSlateApplication::Get().CancelDragDrop()
957       Вызывает OnStopMakingConnection(/*bForceStop=*/ true)
960       Объявляет — TArrayView<UEdGraphPin*> DraggedFromPins = MakeArrayView(&PreviewConnectionPin, 1);
961       Вызывает AdjustNewlySpawnedNodePositions(SpawnedNodes, DraggedFromPins, NewNodePosition)
963       Объявляет — UEdGraphPin* ResumeDraggingFromPin = nullptr;
968       Если (SpawnedNodes.Num() == 1)
970         Объявляет — UEdGraphNode* SpawnedNode = SpawnedNodes[0];
971         Объявляет — int32 OutPinIndex, InPinIndex;
972         Если (SpawnedNode && SpawnedNode->ShouldDrawNodeAsControlPointOnly(OutPinIndex, InPinIndex))
974           Записывает в ResumeDraggingFromPin значение PreviewConnectionPin->Direction == EGPD_Input ? SpawnedNode->Pins[OutPinIndex] : SpawnedNode->Pins[InPinIndex]
979       Если (ResumeDraggingFromPin)
984         Объявляет — static auto ResumeDragDelegate = [](double, float, TSharedRef<SGraphPanel> Panel, FGraphPinHandle DragFromPinHandle) -> EActiveTimerReturnType { TSharedPtr<SGraphPin> DragFromPinWidget = DragFromPinHandle.FindInGraphPanel(*Panel); if (DragFromPinWidget.IsValid()) { FPointerEvent MouseEvent = FPointerEvent( Panel->LastPointerEvent.GetUserIndex(), Panel->LastPointerEvent.GetPointerIndex(), FSlateApplication::Get().GetCursorPos(), FSlateApplication::Get().GetLastCursorPos(), FSlateApplication::Get().GetPressedMouseButtons(), EKeys::LeftMouseButton, /* EffectingButton */ 0.f, /* WheelDelta */ FModifierKeysState() /* InModifierKeys */ ); // This will technically be a frame behind but it shouldn't matter too much for this case
							FGeometry PinGeometry = DragFromPinWidget->GetTickSpaceGeometry();

							// This is far from ideal, but SGraphPin doesn't expose its SpawnPinDragEvent method, and even if we made a public equivalent // there's still some extra validation and bookkeeping that we'd probably want to ensure gets run, // so emulating a mousedown to keep things to a single code-path might actually be an okay option for now // If the pin is editable and able to be dragged from, then it should return a reply that wants to begin an FDragConnection FReply ResumeDragReply = DragFromPinWidget->OnPinMouseDown(PinGeometry, MouseEvent); if (ResumeDragReply.GetDragDropContent().IsValid()) { // Then to start a drag event outside of a Slate event reply, we'll sneakily pretend an external drag started TSharedPtr<SWindow> WidgetWindow = FSlateApplication::Get().FindWidgetWindow(DragFromPinWidget.ToSharedRef()); if (WidgetWindow) { FDragDropEvent DragDropEvent(MouseEvent, ResumeDragReply.GetDragDropContent()); FSlateApplication::Get().ProcessDragEnterEvent(WidgetWindow.ToSharedRef(), DragDropEvent); } } } return EActiveTimerReturnType::Stop; };
1023         Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateStatic(ResumeDragDelegate, SharedThis(this), FGraphPinHandle(ResumeDraggingFromPin)))
1026       Возвращает FReply::Handled()
1031 Возвращает SNodePanel::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-1039284"></a>

## SGraphPanel::OnKeyDown::__anond54c4bb30102

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 985 · function

```
EActiveTimerReturnType SGraphPanel::OnKeyDown::__anond54c4bb30102(double, float, TSharedRef<SGraphPanel> Panel, FGraphPinHandle DragFromPinHandle)
```

Лямбда AST · строки 985–1021

```
984 Захват лямбды — []
986 Объявляет — TSharedPtr<SGraphPin> DragFromPinWidget = DragFromPinHandle.FindInGraphPanel(*Panel);
987 Если (DragFromPinWidget.IsValid())
989   Объявляет — FPointerEvent MouseEvent = FPointerEvent( Panel->LastPointerEvent.GetUserIndex(), Panel->LastPointerEvent.GetPointerIndex(), FSlateApplication::Get().GetCursorPos(), FSlateApplication::Get().GetLastCursorPos(), FSlateApplication::Get().GetPressedMouseButtons(), EKeys::LeftMouseButton, /* EffectingButton */ 0.f, /* WheelDelta */ FModifierKeysState() /* InModifierKeys */ );
1001   Объявляет — FGeometry PinGeometry = DragFromPinWidget->GetTickSpaceGeometry();
1007   Объявляет — FReply ResumeDragReply = DragFromPinWidget->OnPinMouseDown(PinGeometry, MouseEvent);
1008   Если (ResumeDragReply.GetDragDropContent().IsValid())
1011     Объявляет — TSharedPtr<SWindow> WidgetWindow = FSlateApplication::Get().FindWidgetWindow(DragFromPinWidget.ToSharedRef());
1012     Если (WidgetWindow)
1014       Объявляет — FDragDropEvent DragDropEvent(MouseEvent, ResumeDragReply.GetDragDropContent());
1015       Вызывает FSlateApplication::Get().ProcessDragEnterEvent(WidgetWindow.ToSharedRef(), DragDropEvent)
1020 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1039285"></a>

## SGraphPanel::OnMouseButtonDown

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1034 · function

```
FReply SGraphPanel::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1034–1124

```
1036 Объявляет — const bool bIsControlDown = MouseEvent.IsControlDown();
1037 Объявляет — const bool bIsAltDown = MouseEvent.IsAltDown();
1039 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && (bIsAltDown || bIsControlDown))
1041   Если (bIsAltDown)
1044     Если (AllowConnectionSlicing.Get())
1046       Записывает в LastClickSplineOverlap значение PreviousFrameSplineOverlap
1048       Если (!NodeUnderMousePtr.IsValid() && IsGraphEditable() && !DisplayAsReadOnlyAttribute.Get())
1050         Объявляет — const FVector2f GraphMousePos = PanelCoordToGraphCoord( MyGeometry.AbsoluteToLocal( MouseEvent.GetScreenSpacePosition() ) );
1051         Записывает в CurrentSlice значение FConnectionSlice(GraphMousePos)
1052         Вызывает Invalidate(EInvalidateWidgetReason::Paint)
1053         Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
1057     Иначе
1059       Объявляет — UEdGraphPin* Pin1;
1060       Объявляет — UEdGraphPin* Pin2;
1061       Если (PreviousFrameSplineOverlap.GetPins(*this, Pin1, Pin2))
1063         Объявляет — const UEdGraphSchema* Schema = GraphObj->GetSchema();
1064         Вызывает Schema->BreakSinglePinLink(Pin1, Pin2)
1065         Вызывает Invalidate(EInvalidateWidgetReason::Paint)
1066         Возвращает FReply::Handled()
1070   Иначе
1070     Если (SGraphPin* BestPinFromHoveredSpline = GetBestPinFromHoveredSpline())
1072       Если (bIsControlDown)
1075         Объявляет — TSharedPtr<SGraphPin> BestPin = PreviousFrameSplineOverlap.GetPin1Handle().FindInGraphPanel(*this);
1076         Объявляет — TSharedPtr<SGraphPin> OtherPin = PreviousFrameSplineOverlap.GetPin2Handle().FindInGraphPanel(*this);
1077         Если (BestPin && OtherPin)
1079           Если (BestPin.Get() != BestPinFromHoveredSpline)
1081             Вызывает std::swap(BestPin, OtherPin)
1084           Возвращает OnMouseDownDisconnectClosestPinFromWire( BestPin.ToSharedRef(), OtherPin.ToSharedRef())
1091       Вызывает Invalidate(EInvalidateWidgetReason::Paint)
1092       Возвращает BestPinFromHoveredSpline->OnPinMouseDown(MyGeometry, MouseEvent)
1096 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
1098   Объявляет — FGraphPinHandle Pin1Handle = PreviousFrameSplineOverlap.GetPin1Handle();
1099   Если (Pin1Handle.IsValid())
1101     Объявляет — TSharedPtr<class SGraphPin> SourcePin = Pin1Handle.FindInGraphPanel(*this);
1102     Если (SourcePin.IsValid())
1104       Объявляет — const UEdGraphSchema* Schema = GraphObj->GetSchema();
1105       Если (Schema->IsConnectionRelinkingAllowed(SourcePin->GetPinObj()))
1107         Вызывает Invalidate(EInvalidateWidgetReason::Paint)
1108         Возвращает SourcePin->OnPinMouseDown(MyGeometry, MouseEvent)
1114 Если (OnClicked.IsBound())
1116   Если (const FReply Reply = OnClicked.Execute(MyGeometry, MouseEvent); Reply.IsEventHandled())
1118     Вызывает Invalidate(EInvalidateWidgetReason::Paint)
1119     Возвращает FReply::Handled()
1123 Возвращает SNodePanel::OnMouseButtonDown(MyGeometry, MouseEvent)
```

<a id="sym-1039286"></a>

## SGraphPanel::GetSelectedGraphNodes

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1126 · function

```
TArray<UEdGraphNode * > SGraphPanel::GetSelectedGraphNodes() const
```

AST · строки 1126–1145

```
1128 Объявляет — TArray<UEdGraphNode*> SelectedGraphNodes;
1129 Вызывает SelectedGraphNodes.Reserve(SelectionManager.SelectedNodes.Num())
1131 Цикл — for (auto NodeIt = SelectionManager.SelectedNodes.CreateConstIterator(); NodeIt; ++NodeIt)
1133   Объявляет — const TSharedRef<SNode>* SelectedNode = NodeToWidgetLookup.Find(*NodeIt);
1134   Если (SelectedNode)
1136     Объявляет — UEdGraphNode* SelectedGraphNode = Cast<UEdGraphNode>(SelectedNode->Get().GetObjectBeingDisplayed());
1137     Если (SelectedGraphNode)
1139       Вызывает SelectedGraphNodes.Add(SelectedGraphNode)
1144 Возвращает SelectedGraphNodes
```

<a id="sym-1039287"></a>

## SGraphPanel::OnMouseButtonUp

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1147 · function

```
FReply SGraphPanel::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1147–1197

```
1149 Объявляет — const bool bIsAltDown = MouseEvent.IsAltDown();
1150 Если (CurrentSlice && MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && bIsAltDown)
1152   Если (bInSlicingMode)
1154     Вызывает ensure(HasMouseCapture())
1155     Объявляет — const FScopedTransaction SliceTransaction(NSLOCTEXT("GraphEditor", "SliceConnectionsAction", "Slice Connections"));
1157     Объявляет — const UEdGraphSchema* Schema = GraphObj->GetSchema();
1159     Перебор — for (const TPair<FEdGraphPinReference, FEdGraphPinReference>& ConnectionPair : CurrentSlice->ConnectionsIntersectingSliceLine)
1161       Объявляет — UEdGraphPin* Pin1 = ConnectionPair.Key.Get();
1162       Объявляет — UEdGraphPin* Pin2 = ConnectionPair.Value.Get();
1164       Если (Pin1 && Pin2)
1166         Вызывает Schema->BreakSinglePinLink(Pin1, Pin2)
1170     Вызывает CurrentSlice.Reset()
1171     Записывает в bInSlicingMode значение false
1172     Возвращает FReply::Handled().ReleaseMouseCapture()
1176   Объявляет — UEdGraphPin* Pin1;
1177   Объявляет — UEdGraphPin* Pin2;
1178   Если (LastClickSplineOverlap.GetPins(*this, Pin1, Pin2))
1180     Объявляет — const UEdGraphSchema* Schema = GraphObj->GetSchema();
1181     Вызывает Schema->BreakSinglePinLink(Pin1, Pin2)
1182     Вызывает CurrentSlice.Reset()
1183     Возвращает FReply::Handled().ReleaseMouseCapture()
1187 Если (!NodeUnderMousePtr.IsValid() && !Marquee.IsValid() && (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton) && (MouseEvent.IsShiftDown()))
1189   Если (SGraphPin* BestPinFromHoveredSpline = GetBestPinFromHoveredSpline())
1191     Вызывает Invalidate(EInvalidateWidgetReason::Paint)
1192     Возвращает BestPinFromHoveredSpline->OnMouseButtonUp(MyGeometry, MouseEvent)
1196 Возвращает SNodePanel::OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-1039288"></a>

## SGraphPanel::OnMouseButtonDoubleClick

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1199 · function

```
FReply SGraphPanel::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1199–1217

```
1201 Объявляет — UEdGraphPin* Pin1;
1202 Объявляет — UEdGraphPin* Pin2;
1203 Если (PreviousFrameSplineOverlap.GetPins(*this, /*out*/ Pin1, /*out*/ Pin2))
1206   Объявляет — const FVector2f DoubleClickPositionInGraphSpace = PanelCoordToGraphCoord(MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition()));
1208   Объявляет — const UEdGraphSchema* Schema = GraphObj->GetSchema();
1209   Вызывает Schema->OnPinConnectionDoubleCicked(Pin1, Pin2, DoubleClickPositionInGraphSpace)
1211 Иначе
1211   Если (!PreviousFrameSplineOverlap.GetCloseToSpline())
1213     Вызывает OnDoubleClicked.ExecuteIfBound()
1216 Возвращает SNodePanel::OnMouseButtonDoubleClick(MyGeometry, MouseEvent)
```

<a id="sym-1039289"></a>

## SGraphPanel::GetBestPinFromHoveredSpline

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1219 · function

```
class:SGraphPin * SGraphPanel::GetBestPinFromHoveredSpline() const
```

AST · строки 1219–1223

```
1221 Объявляет — TSharedPtr<SGraphPin> BestPinWidget = PreviousFrameSplineOverlap.GetBestPinWidget(*this);
1222 Возвращает BestPinWidget.Get()
```

<a id="sym-1039290"></a>

## SGraphPanel::GetAllPins

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1225 · function

```
void SGraphPanel::GetAllPins(TSet<TSharedRef<SWidget>> & AllPins)
```

AST · строки 1225–1233

```
1228 Цикл — for (int32 ChildIndex = 0; ChildIndex < Children.Num(); ++ChildIndex)
1230   Объявляет — TSharedRef<SGraphNode> ChildNode = StaticCastSharedRef<SGraphNode>(Children[ChildIndex]);
1231   Вызывает ChildNode->GetPinsIncludingSnappedChildren(AllPins)
```

<a id="sym-1039291"></a>

## SGraphPanel::AddPinToHoverSet

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1235 · function

```
void SGraphPanel::AddPinToHoverSet(UEdGraphPin * HoveredPin)
```

AST · строки 1235–1248

```
1237 Вызывает CurrentHoveredPins.Add(HoveredPin)
1238 Записывает в TimeWhenMouseEnteredPin значение FSlateApplication::Get().GetCurrentTime()
1241 Записывает в TimeLeftToInvalidatePerTick значение 1.5f
1244 Если (!ActiveTimerHandleInvalidatePerTick.IsValid())
1246   Записывает в ActiveTimerHandleInvalidatePerTick значение RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &SGraphPanel::InvalidatePerTick))
```

<a id="sym-1039292"></a>

## SGraphPanel::RemovePinFromHoverSet

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1250 · function

```
void SGraphPanel::RemovePinFromHoverSet(UEdGraphPin * UnhoveredPin)
```

AST · строки 1250–1254

```
1252 Вызывает CurrentHoveredPins.Remove(UnhoveredPin)
1253 Записывает в TimeWhenMouseLeftPin значение FSlateApplication::Get().GetCurrentTime()
```

<a id="sym-1039293"></a>

## SGraphPanel::ArrangeChildrenForContextMenuSummon

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1256 · function

```
void SGraphPanel::ArrangeChildrenForContextMenuSummon(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 1256–1278

```
1259 Цикл — for (int32 ChildIndex = 0; ChildIndex < VisibleChildren.Num(); ++ChildIndex)
1261   Объявляет — const TSharedRef<SNode>& SomeChild = VisibleChildren[ChildIndex];
1262   Если (!SomeChild->RequiresSecondPassLayout())
1264     Вызывает ArrangedChildren.AddWidget(AllottedGeometry.MakeChild(SomeChild, SomeChild->GetPosition2f() - GetViewOffset(), SomeChild->GetDesiredSizeForMarquee2f(), GetZoomAmount()))
1269 Цикл — for (int32 ChildIndex = 0; ChildIndex < VisibleChildren.Num(); ++ChildIndex)
1271   Объявляет — const TSharedRef<SNode>& SomeChild = VisibleChildren[ChildIndex];
1272   Если (SomeChild->RequiresSecondPassLayout())
1274     Вызывает SomeChild->PerformSecondPassLayout(NodeToWidgetLookup)
1275     Вызывает ArrangedChildren.AddWidget(AllottedGeometry.MakeChild(SomeChild, SomeChild->GetPosition2f() - GetViewOffset(), SomeChild->GetDesiredSizeForMarquee2f(), GetZoomAmount()))
```

<a id="sym-1039294"></a>

## SGraphPanel::OnSummonContextMenu

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1280 · function

```
TSharedPtr<SWidget> SGraphPanel::OnSummonContextMenu(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1280–1301

```
1282 Объявляет — TSharedPtr<SGraphNode> NodeUnderMouse = GetGraphNodeUnderMouse(MyGeometry, MouseEvent);
1283 Объявляет — UEdGraphPin* PinUnderCursor = GetPinUnderMouse(MyGeometry, MouseEvent, NodeUnderMouse);
1284 Объявляет — UEdGraphNode* EdNodeUnderMouse = NodeUnderMouse.IsValid() ? NodeUnderMouse->GetNodeObj() : nullptr;
1285 Объявляет — TArray<UEdGraphPin*> SourcePins;
1287 Если (!EdNodeUnderMouse && !PinUnderCursor)
1290   Объявляет — UEdGraphPin* Pin1;
1291   Объявляет — UEdGraphPin* Pin2;
1292   Если (PreviousFrameSplineOverlap.GetPins(*this, Pin1, Pin2))
1294     Вызывает SourcePins.Add(Pin1)
1295     Вызывает SourcePins.Add(Pin2)
1299 Объявляет — const FVector2f NodeAddPosition = PanelCoordToGraphCoord(MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition()));
1300 Возвращает SummonContextMenu(MouseEvent.GetScreenSpacePosition(), NodeAddPosition, EdNodeUnderMouse, PinUnderCursor, SourcePins)
```

<a id="sym-1039295"></a>

## SGraphPanel::OnHandleLeftMouseRelease

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1304 · function

```
bool SGraphPanel::OnHandleLeftMouseRelease(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1304–1353

```
1306 Объявляет — TSharedPtr<SGraphPin> PreviewConnectionPin = PreviewConnectorFromPins.Num() > 0 ? PreviewConnectorFromPins[0].FindInGraphPanel(*this) : nullptr;
1307 Если (PreviewConnectionPin.IsValid() && GetIsEditable())
1309   Объявляет — TSet< TSharedRef<SWidget> > AllConnectors;
1310   Цикл — for (int32 ChildIndex = 0; ChildIndex < Children.Num(); ++ChildIndex)
1313     Объявляет — TSharedRef<SGraphNode> ChildNode = StaticCastSharedRef<SGraphNode>(Children[ChildIndex]);
1314     Вызывает ChildNode->GetPins(AllConnectors)
1317   Объявляет — TMap<TSharedRef<SWidget>, FArrangedWidget> PinGeometries;
1318   Вызывает this->FindChildGeometries(MyGeometry, AllConnectors, PinGeometries)
1320   Объявляет — bool bHandledDrop = false;
1321   Объявляет — TSet<UEdGraphNode*> NodeList;
1322   Цикл — for ( TMap<TSharedRef<SWidget>, FArrangedWidget>::TIterator SomePinIt(PinGeometries); !bHandledDrop && SomePinIt; ++SomePinIt )
1324     Объявляет — FArrangedWidget& PinWidgetGeometry = SomePinIt.Value();
1325     Если ( PinWidgetGeometry.Geometry.IsUnderLocation( MouseEvent.GetScreenSpacePosition() ) )
1327       Объявляет — SGraphPin& TargetPin = static_cast<SGraphPin&>( PinWidgetGeometry.Widget.Get() );
1329       Если (PreviewConnectionPin->TryHandlePinConnection(TargetPin))
1332         Объявляет — UEdGraphPin* PreviewConnectionPinObj = PreviewConnectionPin->GetPinObj();
1333         Объявляет — UEdGraphPin* TargetPinObj = TargetPin.GetPinObj();
1334         Если (TargetPinObj && PreviewConnectionPinObj)
1336           Вызывает NodeList.Add(TargetPinObj->GetOwningNode())
1337           Вызывает NodeList.Add(PreviewConnectionPinObj->GetOwningNode())
1340       Записывает в bHandledDrop значение true
1345   Вызывает OnStopMakingConnection(/*bForceStop=*/ true)
1347   Возвращает true
1349 Иначе
1351   Возвращает false
```

<a id="sym-1039296"></a>

## SGraphPanel::OnMouseMove

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1355 · function

```
FReply SGraphPanel::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1355–1412

```
1357 Записывает в LastPointerEvent значение MouseEvent
1358 Записывает в LastPointerGeometry значение MyGeometry
1361 Записывает в SavedMousePosForOnPaintEventLocalSpace значение MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition())
1363 Если (Children.Num() > 0 && ConnectionDrawingPolicy)
1365   Объявляет — UE::Slate::FDeprecateVector2DResult AbsolutePos = GetPersistentState().AllottedGeometry.LocalToAbsolute(SavedMousePosForOnPaintEventLocalSpace);
1366   Если (ConnectionDrawingPolicy->HaveConnectionsGraphicallyChanged(*this, AbsolutePos))
1368     Вызывает Invalidate(EInvalidateWidgetReason::Paint)
1372 Объявляет — const FVector2f MouseDelta = SavedMousePosForOnPaintEventLocalSpace - PreviousFrameSavedMousePosForSplineOverlap;
1373 Объявляет — const float MouseDeltaLengthSquared = MouseDelta.SizeSquared();
1374 Объявляет — const bool bCursorInDeadZone = MouseDeltaLengthSquared <= FMath::Square(FSlateApplication::Get().GetDragTriggerDistance());
1376 Если (!bCursorInDeadZone)
1380   Вызывает OnSplineHoverStateChanged(FGraphSplineOverlapResult())
1383 Если (NodeSnappingManager && NodeSnappingManager->IsDragging())
1385   Вызывает NodeSnappingManager->UpdateDrag(MyGeometry, MouseEvent)
1386   Вызывает Invalidate(EInvalidateWidgetReason::Paint)
1387   Возвращает FReply::Handled()
1392 Если (CurrentSlice)
1394   Вызывает Invalidate(EInvalidateWidgetReason::Paint)
1396   Если (this->HasMouseCapture())
1398     Объявляет — const FVector2f GraphMousePos = PanelCoordToGraphCoord(MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition()));
1399     Вызывает CurrentSlice->Line.UpdateEndPoint(GraphMousePos)
1400     Если (!CurrentSlice->Line.GetSize().IsNearlyZero())
1402       Записывает в bInSlicingMode значение true
1404     Возвращает FReply::Handled()
1408   Вызывает CurrentSlice.Reset()
1411 Возвращает SNodePanel::OnMouseMove(MyGeometry, MouseEvent)
```

<a id="sym-1039297"></a>

## SGraphPanel::OnDragEnter

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1414 · function

```
void SGraphPanel::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 1414–1422

```
1416 Объявляет — TSharedPtr<FGraphEditorDragDropAction> DragConnectionOp = DragDropEvent.GetOperationAs<FGraphEditorDragDropAction>();
1417 Если (DragConnectionOp.IsValid())
1419   Вызывает DragConnectionOp->SetHoveredGraph( SharedThis(this) )
1420   Записывает в PreviewConnectorEndpoint значение MyGeometry.AbsoluteToLocal(DragDropEvent.GetScreenSpacePosition())
```

<a id="sym-1039298"></a>

## SGraphPanel::OnDragLeave

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1424 · function

```
void SGraphPanel::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 1424–1439

```
1426 Объявляет — TSharedPtr<FGraphEditorDragDropAction> Operation = DragDropEvent.GetOperationAs<FGraphEditorDragDropAction>();
1427 Если ( Operation.IsValid() )
1429   Вызывает Operation->SetHoveredGraph(TSharedPtr<SGraphPanel>(nullptr))
1431 Иначе
1433   Объявляет — TSharedPtr<FDecoratedDragDropOp> AssetOp = DragDropEvent.GetOperationAs<FDecoratedDragDropOp>();
1434   Если ( AssetOp.IsValid() )
1436     Вызывает AssetOp->ResetToDefaultToolTip()
```

<a id="sym-1039299"></a>

## SGraphPanel::OnDragOver

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1441 · function

```
FReply SGraphPanel::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 1441–1506

```
1443 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
1444 Если (!Operation.IsValid())
1446   Возвращает FReply::Unhandled()
1450 Если (!GetIsEditable())
1452   Объявляет — TSharedPtr<FGraphEditorDragDropAction> GraphDragDropOp = DragDropEvent.GetOperationAs<FGraphEditorDragDropAction>();
1454   Если (GraphDragDropOp.IsValid())
1456     Вызывает GraphDragDropOp->SetDropTargetValid(false)
1458   Иначе
1460     Объявляет — TSharedPtr<FDecoratedDragDropOp> AssetOp = DragDropEvent.GetOperationAs<FDecoratedDragDropOp>();
1461     Если (AssetOp.IsValid())
1463       Объявляет — FText Tooltip = AssetOp->GetHoverText();
1464       Если (Tooltip.IsEmpty())
1466         Записывает в Tooltip значение NSLOCTEXT( "GraphPanel", "DragDropOperation", "Graph is Read-Only" )
1468       Вызывает AssetOp->SetToolTip(Tooltip, FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error")))
1471   Возвращает FReply::Handled()
1474 Если (Operation->IsOfType<FGraphEditorDragDropAction>())
1476   Записывает в PreviewConnectorEndpoint значение MyGeometry.AbsoluteToLocal( DragDropEvent.GetScreenSpacePosition() )
1477   Возвращает FReply::Handled()
1479 Иначе
1479   Если (Operation->IsOfType<FExternalDragOperation>())
1481     Возвращает AssetUtil::CanHandleAssetDrag(DragDropEvent)
1483   Иначе
1483     Если (Operation->IsOfType<FAssetDragDropOp>())
1485       Если ((GraphObj != nullptr) && (GraphObj->GetSchema() != nullptr))
1487         Объявляет — TSharedPtr<FAssetDragDropOp> AssetOp = StaticCastSharedPtr<FAssetDragDropOp>(Operation);
1488         Объявляет — bool bOkIcon = false;
1489         Объявляет — FText TooltipText;
1490         Если (AssetOp->HasAssets())
1492           Объявляет — const TArray<FAssetData>& HoveredAssetData = AssetOp->GetAssets();
1493           Объявляет — FString TooltipTextString;
1494           Вызывает GraphObj->GetSchema()->GetAssetsGraphHoverMessage(HoveredAssetData, GraphObj, /*out*/ TooltipTextString, /*out*/ bOkIcon)
1495           Записывает в TooltipText значение FText::FromString(TooltipTextString)
1497         Объявляет — const FSlateBrush* TooltipIcon = bOkIcon ? FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK")) : FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"));
1498         Вызывает AssetOp->SetToolTip(TooltipText, TooltipIcon)
1500       Возвращает FReply::Handled()
1502     Иначе
1504       Возвращает FReply::Unhandled()
```

<a id="sym-1039300"></a>

## SGraphPanel::OnDrop

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1508 · function

```
FReply SGraphPanel::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 1508–1566

```
1510 Объявляет — const FVector2f NodeAddPosition = PanelCoordToGraphCoord( MyGeometry.AbsoluteToLocal( DragDropEvent.GetScreenSpacePosition() ) );
1512 Вызывает FSlateApplication::Get().SetKeyboardFocus(AsShared(), EFocusCause::SetDirectly)
1514 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
1515 Если (!Operation.IsValid() || !GetIsEditable())
1517   Возвращает FReply::Unhandled()
1520 Если (Operation->IsOfType<FGraphEditorDragDropAction>())
1522   Вызывает check(GraphObj)
1523   Объявляет — TSharedPtr<FGraphEditorDragDropAction> DragConn = StaticCastSharedPtr<FGraphEditorDragDropAction>(Operation);
1524   Если (DragConn.IsValid() && DragConn->IsSupportedBySchema(GraphObj->GetSchema()))
1526     Возвращает DragConn->DroppedOnPanel(SharedThis(this), DragDropEvent.GetScreenSpacePosition(), NodeAddPosition, *GraphObj)
1529   Возвращает FReply::Unhandled()
1531 Иначе
1531   Если (Operation->IsOfType<FActorDragDropGraphEdOp>())
1533     Объявляет — TSharedPtr<FActorDragDropGraphEdOp> ActorOp = StaticCastSharedPtr<FActorDragDropGraphEdOp>(Operation);
1534     Вызывает OnDropActors.ExecuteIfBound(ActorOp->Actors, GraphObj, NodeAddPosition)
1535     Возвращает FReply::Handled()
1538   Иначе
1538     Если (Operation->IsOfType<FLevelDragDropOp>())
1540       Объявляет — TSharedPtr<FLevelDragDropOp> LevelOp = StaticCastSharedPtr<FLevelDragDropOp>(Operation);
1541       Вызывает OnDropStreamingLevels.ExecuteIfBound(LevelOp->StreamingLevelsToDrop, GraphObj, NodeAddPosition)
1542       Возвращает FReply::Handled()
1545     Иначе
1545       Если (Operation->IsOfType<FGraphNodeDragDropOp>())
1547         Объявляет — TSharedPtr<FGraphNodeDragDropOp> NodeDropOp = StaticCastSharedPtr<FGraphNodeDragDropOp>(Operation);
1548         Вызывает NodeDropOp->OnPerformDropToGraphAtLocation.ExecuteIfBound(NodeDropOp, GraphObj, NodeAddPosition, DragDropEvent.GetScreenSpacePosition())
1549         Возвращает FReply::Handled()
1551       Иначе
1553         Если ((GraphObj != nullptr) && (GraphObj->GetSchema() != nullptr))
1555           Объявляет — TArray< FAssetData > DroppedAssetData = AssetUtil::ExtractAssetDataFromDrag( DragDropEvent );
1557           Если ( DroppedAssetData.Num() > 0 )
1559             Вызывает GraphObj->GetSchema()->DroppedAssetsOnGraph(DroppedAssetData, NodeAddPosition, GraphObj)
1560             Возвращает FReply::Handled()
1564         Возвращает FReply::Unhandled()
```

<a id="sym-1039301"></a>

## SGraphPanel::GetGraphNodeUnderMouse

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1568 · function

```
TSharedPtr<SGraphNode> SGraphPanel::GetGraphNodeUnderMouse(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1568–1602

```
1570 Объявляет — FArrangedChildren ArrangedNodes(EVisibility::Visible);
1571 Вызывает this->ArrangeChildrenForContextMenuSummon(MyGeometry, ArrangedNodes)
1572 Объявляет — FArrangedGraphNode ArrangedWidget = {};
1573 Если (FNodeSnappingManager* SnapManager = GetSnappingManager())
1575   Записывает в ArrangedWidget значение SnapManager->GetGraphNodeUnderMouse(MyGeometry, MouseEvent)
1577 Иначе
1579   Объявляет — const int32 HoveredNodeIndex = SWidget::FindChildUnderMouse(ArrangedNodes, MouseEvent);
1580   Если (HoveredNodeIndex != INDEX_NONE)
1582     Объявляет — const FArrangedWidget& HoveredNode = ArrangedNodes[HoveredNodeIndex];
1583     Записывает в ArrangedWidget.Geometry значение HoveredNode.Geometry
1584     Записывает в ArrangedWidget.Widget значение StaticCastSharedRef<SGraphNode>(HoveredNode.Widget)
1588 Если (ArrangedWidget.Widget)
1593   Объявляет — TSharedPtr<SGraphNode> GraphSubNode = ArrangedWidget.Widget->GetNodeUnderMouse(ArrangedWidget.Geometry, MouseEvent);
1594   Записывает в ArrangedWidget.Widget значение GraphSubNode.IsValid() ? GraphSubNode.ToSharedRef() : ArrangedWidget.Widget
1595   Если (!SelectionManager.IsNodeSelected(ArrangedWidget.Widget->GetObjectBeingDisplayed()))
1597     Вызывает SelectionManager.SelectSingleNode(ArrangedWidget.Widget->GetObjectBeingDisplayed())
1601 Возвращает ArrangedWidget.Widget
```

<a id="sym-1039302"></a>

## SGraphPanel::GetPinUnderMouse

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1604 · function

```
UEdGraphPin * SGraphPanel::GetPinUnderMouse(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,TSharedPtr<SGraphNode> GraphNode) const
```

AST · строки 1604–1617

```
1606 Объявляет — UEdGraphPin* PinUnderCursor = nullptr;
1607 Если (GraphNode.IsValid())
1609   Объявляет — const TSharedPtr<SGraphPin> HoveredPin = GraphNode->GetHoveredPin(GraphNode->GetCachedGeometry(), MouseEvent);
1610   Если (HoveredPin.IsValid())
1612     Записывает в PinUnderCursor значение HoveredPin->GetPinObj()
1616 Возвращает PinUnderCursor
```

<a id="sym-1039303"></a>

## SGraphPanel::AdjustNewlySpawnedNodePositions

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1619 · function

```
void SGraphPanel::AdjustNewlySpawnedNodePositions(TArrayView<UEdGraphNode * const> SpawnedNodes,TArrayView<UEdGraphPin * > DraggedFromPins,FVector2f AnchorPosition)
```

AST · строки 1619–1641

```
1621 Объявляет — static auto FindFirstLinkedAutoWiredPin = [](TArrayView<UEdGraphNode* const> SpawnedNodes, TArrayView<UEdGraphPin*> DraggedFromPins) -> UEdGraphPin* { for (UEdGraphPin* DraggedPin : DraggedFromPins) { for (UEdGraphPin* LinkedToPin : DraggedPin->LinkedTo) { if (SpawnedNodes.Contains(LinkedToPin->GetOwningNode())) { return LinkedToPin; } } } return nullptr; };
1637 Если (UEdGraphPin* DraggedConnectionWasAutoWiredToNewPin = FindFirstLinkedAutoWiredPin(SpawnedNodes, DraggedFromPins))
1639   Вызывает MoveNodesToAnchorPinAtGraphPosition(SpawnedNodes, FGraphPinHandle(DraggedConnectionWasAutoWiredToNewPin), AnchorPosition)
```

<a id="sym-1039304"></a>

## SGraphPanel::AdjustNewlySpawnedNodePositions::__anond54c4bb30202

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1622 · function

```
UEdGraphPin * SGraphPanel::AdjustNewlySpawnedNodePositions::__anond54c4bb30202(TArrayView<UEdGraphNode* const> SpawnedNodes, TArrayView<UEdGraphPin*> DraggedFromPins)
```

Лямбда AST · строки 1622–1635

```
1621 Захват лямбды — []
1623 Перебор — for (UEdGraphPin* DraggedPin : DraggedFromPins)
1625   Перебор — for (UEdGraphPin* LinkedToPin : DraggedPin->LinkedTo)
1627     Если (SpawnedNodes.Contains(LinkedToPin->GetOwningNode()))
1629       Возвращает LinkedToPin
1634 Возвращает nullptr
```

<a id="sym-1039305"></a>

## SGraphPanel::MoveNodesToAnchorPinAtGraphPosition

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1643 · function

```
void SGraphPanel::MoveNodesToAnchorPinAtGraphPosition(TArrayView<UEdGraphNode * const> NodesToMove,FGraphPinHandle PinToAnchor,FVector2f DesiredPinGraphPosition)
```

AST · строки 1643–1789

```
1645 Операция — struct FAnchorUtils { static int32 RoundToGrid(int32 Value, int32 GridSize) { return FMath::RoundToInt(static_cast<float>(Value) / static_cast<float>(GridSize)) * GridSize; } // The standard SnapToGrid() will floor values, but this will round them instead static void SnapToGridRounded(UEdGraphNode* Node, uint32 GridSnapSize) { Node->NodePosX = RoundToGrid(Node->NodePosX, GridSnapSize); Node->NodePosY = RoundToGrid(Node->NodePosY, GridSnapSize); } static EActiveTimerReturnType AlignPinToPositionDelayed(double, float, TSharedRef<SGraphPanel> Panel, FGraphPinHandle DragFromPinHandle, FVector2f DesiredPinImageCenterGraph, TArray<UEdGraphNode*> SpawnedNodes) { AlignPinToPosition(Panel, DragFromPinHandle, DesiredPinImageCenterGraph, SpawnedNodes); return EActiveTimerReturnType::Stop; } static void AlignPinToPosition(TSharedRef<SGraphPanel> Panel, FGraphPinHandle DragFromPinHandle, FVector2f DesiredPinImageCenterGraph, TArrayView<UEdGraphNode* const> SpawnedNodes) { TSharedPtr<SGraphPin> DragFromPinWidget = DragFromPinHandle.FindInGraphPanel(*Panel); if (!DragFromPinWidget.IsValid()) { return; } // Normally, the new node's widgets haven't been painted yet, so can't use GetTickSpaceGeometry(),
			// but we want to avoid them painting in the wrong position for a frame anyway, so will just
			// arrange all nodes synchronously as part of FindChildGeometry so we know where they'd be without actually // painting to screen. We could theoretically set the node's visibility to hidden until we've done this, // but then would also need the connections and overlays etc. to also be hidden // TODO: Theoretically we only need to arrange the single node and its descendants, not the whole graph // (like ArrangeChildrenForContextMenuSummon but even more reduced), but if it requires SecondPassLayout // then would need to do the whole graph anyway, so might be better to just make both types have the same cost // for now now to avoid the extra complexity, given certain schemas purge all nodes on any graph change anyway // Note: If this schema return true for `ShouldAlwaysPurgeOnModification` then new nodes might have been created, // but this timer will be executed before the SNodePanel's Paint, and thus Tick have been called, which is where
			// it populates the VisibleChildren list. And since ArrangeChildren uses this list to know which nodes to arrange,
			// if we don't force it to be populated here then we won't be able to arrange and find the new node's pin if (Panel->VisibleChildren.Num() == 0) { Panel->PopulateVisibleChildren(Panel->GetTickSpaceGeometry()); } UEdGraphPin* PinObj = DragFromPinWidget->GetPinObj(); UEdGraphNode* OwningNode = PinObj ? PinObj->GetOwningNode() : nullptr; TSharedPtr<SGraphNode> OwningNodeWidget = OwningNode ? Panel->GetNodeWidgetFromGuid(OwningNode->NodeGuid) : nullptr; if (OwningNodeWidget) { bool bNodeNeedsPrepass = OwningNodeWidget->NeedsPrepass(); bool bNoDesiredSize = OwningNodeWidget->GetDesiredSize().GetMax() <= 0.001f; if (bNodeNeedsPrepass || bNoDesiredSize) { const int32 ChildIndex = Panel->Children.Find(OwningNodeWidget.ToSharedRef()); const float SelfLayoutScaleMultiplier = Panel->GetPrepassLayoutScaleMultiplier(); const float ChildLayoutScaleMultiplier = Panel->bHasRelativeLayoutScale ? SelfLayoutScaleMultiplier * Panel->GetRelativeLayoutScale(ChildIndex, SelfLayoutScaleMultiplier) : SelfLayoutScaleMultiplier; OwningNodeWidget->MarkPrepassAsDirty(); OwningNodeWidget->SlatePrepass(ChildLayoutScaleMultiplier); } } TSharedPtr<SWidget> PinImageWidget = DragFromPinWidget->GetPinImageWidget(); TSet<TSharedRef<SWidget>> WidgetsToFind = { DragFromPinWidget.ToSharedRef() }; // If this pin had an image, then may as well look for that too since it can be // more accurate than the center of the overall pin if it has any text wrapping etc. if (PinImageWidget.IsValid()) { WidgetsToFind.Add(PinImageWidget.ToSharedRef()); } // Purposefully not using FindChildGeometry() since that's actually checked,
			// and we don't want to panic if the node doesn't happen to exist yet. This util will both
			// force layout to be computed, and if we had an image widget, give us that widget's geometry too TMap<TSharedRef<SWidget>, FArrangedWidget> Result; Panel->FindChildGeometries(Panel->GetTickSpaceGeometry(), WidgetsToFind, Result); // Check if we found anything FArrangedWidget* ArrangedDragFromPinWidget = Result.Find(DragFromPinWidget.ToSharedRef()); FArrangedWidget* ArrangedPinImageWidget = PinImageWidget.IsValid() ? Result.Find(PinImageWidget.ToSharedRef()) : nullptr; // If we couldn't even find the pin widget we dragged from then we can't do much else if (!ArrangedDragFromPinWidget) { return; } // Default to a similar calculation to Paint(), though we don't have access to the drawing policy so can't add the arrow offset FVector2f PinImageCenterAbsolute = DragFromPinWidget->GetDirection() == EGPD_Input ? FGeometryHelper::VerticalMiddleLeftOf(ArrangedDragFromPinWidget->Geometry) : FGeometryHelper::VerticalMiddleRightOf(ArrangedDragFromPinWidget->Geometry); // Though if we found the actual pin image widget, then we can use its exact center instead, which will probably be more accurate // Either should be close enough given we'll be snapping to the grid afterwards anyway
			if (ArrangedPinImageWidget)
			{
				PinImageCenterAbsolute = ArrangedPinImageWidget->Geometry.GetAbsolutePositionAtCoordinates(FVector2f(0.5f, 0.5f));
			}

			FVector2f PinImageCenterPanel = Panel->GetTickSpaceGeometry().AbsoluteToLocal(PinImageCenterAbsolute);
			FVector2f PinImageCenterGraph = Panel->PanelCoordToGraphCoord(PinImageCenterPanel);
			FVector2f Delta = DesiredPinImageCenterGraph - PinImageCenterGraph;

			// Offset all nodes that were spawned by this same delta so that their relative
			// positioning is maintained (re-snapping them each individually though)
			for (UEdGraphNode* SpawnedNode : SpawnedNodes)
			{
				// Extra safety in case this was called from within a timer
				if (IsValid(SpawnedNode))
				{
					SpawnedNode->SetPosition(SpawnedNode->GetPosition() + Delta);

					// Note: Not using the standard SnapToGrid() on purpose since we actually want to be as close
					// to the user's dragged location as possible, and flooring ends up with noticeably more error // when you eg. drop just a few px above the previous node SnapToGridRounded(SpawnedNode, Panel->GetSnapGridSize()); } } } }
1770 Если (NodesToMove.Num() == 0)
1772   Завершает вызов без значения
1778 Объявляет — TSharedPtr<SGraphPin> DragFromPinWidget = PinToAnchor.FindInGraphPanel(*this);
1779 Если (DragFromPinWidget.IsValid())
1781   Вызывает FAnchorUtils::AlignPinToPosition(SharedThis(this), PinToAnchor, DesiredPinGraphPosition, NodesToMove)
1783 Иначе
1785   Объявляет — TArray<UEdGraphNode*> NodesToMoveCopy;
1786   Вызывает NodesToMoveCopy.Append(NodesToMove)
1787   Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateStatic(FAnchorUtils::AlignPinToPositionDelayed, SharedThis(this), PinToAnchor, DesiredPinGraphPosition, NodesToMoveCopy))
```

<a id="sym-1039306"></a>

## SGraphPanel::MoveNodesToAnchorPinAtGraphPosition::FAnchorUtils::RoundToGrid

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1647 · function

```
int32 SGraphPanel::MoveNodesToAnchorPinAtGraphPosition::FAnchorUtils::RoundToGrid(int32 Value,int32 GridSize)
```

AST · строки 1647–1650

```
1649 Возвращает FMath::RoundToInt(static_cast<float>(Value) / static_cast<float>(GridSize)) * GridSize
```

<a id="sym-1039307"></a>

## SGraphPanel::MoveNodesToAnchorPinAtGraphPosition::FAnchorUtils::SnapToGridRounded

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1653 · function

```
void SGraphPanel::MoveNodesToAnchorPinAtGraphPosition::FAnchorUtils::SnapToGridRounded(UEdGraphNode * Node,uint32 GridSnapSize)
```

AST · строки 1653–1657

```
1655 Записывает в Node->NodePosX значение RoundToGrid(Node->NodePosX, GridSnapSize)
1656 Записывает в Node->NodePosY значение RoundToGrid(Node->NodePosY, GridSnapSize)
```

<a id="sym-1039308"></a>

## SGraphPanel::MoveNodesToAnchorPinAtGraphPosition::FAnchorUtils::AlignPinToPositionDelayed

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1659 · function

```
EActiveTimerReturnType SGraphPanel::MoveNodesToAnchorPinAtGraphPosition::FAnchorUtils::AlignPinToPositionDelayed(double,float,TSharedRef<SGraphPanel> Panel,FGraphPinHandle DragFromPinHandle,FVector2f DesiredPinImageCenterGraph,TArray<UEdGraphNode * > SpawnedNodes)
```

AST · строки 1659–1663

```
1661 Вызывает AlignPinToPosition(Panel, DragFromPinHandle, DesiredPinImageCenterGraph, SpawnedNodes)
1662 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1039309"></a>

## SGraphPanel::MoveNodesToAnchorPinAtGraphPosition::FAnchorUtils::AlignPinToPosition

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1665 · function

```
void SGraphPanel::MoveNodesToAnchorPinAtGraphPosition::FAnchorUtils::AlignPinToPosition(TSharedRef<SGraphPanel> Panel,FGraphPinHandle DragFromPinHandle,FVector2f DesiredPinImageCenterGraph,TArrayView<UEdGraphNode * const> SpawnedNodes)
```

AST · строки 1665–1767

```
1667 Объявляет — TSharedPtr<SGraphPin> DragFromPinWidget = DragFromPinHandle.FindInGraphPanel(*Panel);
1668 Если (!DragFromPinWidget.IsValid())
1670   Завершает вызов без значения
1687 Если (Panel->VisibleChildren.Num() == 0)
1689   Вызывает Panel->PopulateVisibleChildren(Panel->GetTickSpaceGeometry())
1692 Объявляет — UEdGraphPin* PinObj = DragFromPinWidget->GetPinObj();
1693 Объявляет — UEdGraphNode* OwningNode = PinObj ? PinObj->GetOwningNode() : nullptr;
1694 Объявляет — TSharedPtr<SGraphNode> OwningNodeWidget = OwningNode ? Panel->GetNodeWidgetFromGuid(OwningNode->NodeGuid) : nullptr;
1695 Если (OwningNodeWidget)
1697   Объявляет — bool bNodeNeedsPrepass = OwningNodeWidget->NeedsPrepass();
1698   Объявляет — bool bNoDesiredSize = OwningNodeWidget->GetDesiredSize().GetMax() <= 0.001f;
1699   Если (bNodeNeedsPrepass || bNoDesiredSize)
1701     Объявляет — const int32 ChildIndex = Panel->Children.Find(OwningNodeWidget.ToSharedRef());
1702     Объявляет — const float SelfLayoutScaleMultiplier = Panel->GetPrepassLayoutScaleMultiplier();
1703     Объявляет — const float ChildLayoutScaleMultiplier = Panel->bHasRelativeLayoutScale ? SelfLayoutScaleMultiplier * Panel->GetRelativeLayoutScale(ChildIndex, SelfLayoutScaleMultiplier) : SelfLayoutScaleMultiplier;
1707     Вызывает OwningNodeWidget->MarkPrepassAsDirty()
1708     Вызывает OwningNodeWidget->SlatePrepass(ChildLayoutScaleMultiplier)
1712 Объявляет — TSharedPtr<SWidget> PinImageWidget = DragFromPinWidget->GetPinImageWidget();
1713 Объявляет — TSet<TSharedRef<SWidget>> WidgetsToFind = { DragFromPinWidget.ToSharedRef() };
1717 Если (PinImageWidget.IsValid())
1719   Вызывает WidgetsToFind.Add(PinImageWidget.ToSharedRef())
1725 Объявляет — TMap<TSharedRef<SWidget>, FArrangedWidget> Result;
1726 Вызывает Panel->FindChildGeometries(Panel->GetTickSpaceGeometry(), WidgetsToFind, Result)
1729 Объявляет — FArrangedWidget* ArrangedDragFromPinWidget = Result.Find(DragFromPinWidget.ToSharedRef());
1730 Объявляет — FArrangedWidget* ArrangedPinImageWidget = PinImageWidget.IsValid() ? Result.Find(PinImageWidget.ToSharedRef()) : nullptr;
1733 Если (!ArrangedDragFromPinWidget)
1735   Завершает вызов без значения
1739 Объявляет — FVector2f PinImageCenterAbsolute = DragFromPinWidget->GetDirection() == EGPD_Input ? FGeometryHelper::VerticalMiddleLeftOf(ArrangedDragFromPinWidget->Geometry) : FGeometryHelper::VerticalMiddleRightOf(ArrangedDragFromPinWidget->Geometry);
1743 Если (ArrangedPinImageWidget)
1745   Записывает в PinImageCenterAbsolute значение ArrangedPinImageWidget->Geometry.GetAbsolutePositionAtCoordinates(FVector2f(0.5f, 0.5f))
1748 Объявляет — FVector2f PinImageCenterPanel = Panel->GetTickSpaceGeometry().AbsoluteToLocal(PinImageCenterAbsolute);
1749 Объявляет — FVector2f PinImageCenterGraph = Panel->PanelCoordToGraphCoord(PinImageCenterPanel);
1750 Объявляет — FVector2f Delta = DesiredPinImageCenterGraph - PinImageCenterGraph;
1754 Перебор — for (UEdGraphNode* SpawnedNode : SpawnedNodes)
1757   Если (IsValid(SpawnedNode))
1759     Вызывает SpawnedNode->SetPosition(SpawnedNode->GetPosition() + Delta)
1764     Вызывает SnapToGridRounded(SpawnedNode, Panel->GetSnapGridSize())
```

<a id="sym-1039310"></a>

## SGraphPanel::OnMouseDownDisconnectClosestPinFromWire

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1791 · function

```
FReply SGraphPanel::OnMouseDownDisconnectClosestPinFromWire(TSharedRef<SGraphPin> ClosestPin,TSharedRef<SGraphPin> ConnectedPin)
```

AST · строки 1791–1801

```
1793 Объявляет — TArray<TSharedRef<SGraphPin>> PinArray;
1794 Вызывает PinArray.Add(ConnectedPin)
1795 Объявляет — TSharedPtr<FDragDropOperation> DragEvent = ClosestPin->SpawnPinDragEvent(SharedThis(this), PinArray);
1796 Объявляет — const UEdGraphSchema* Schema = GraphObj->GetSchema();
1797 Вызывает Schema->BreakSinglePinLink(ClosestPin->GetPinObj(), ConnectedPin->GetPinObj())
1798 Записывает в ClosestPin->bIsMovingLinks значение true
1799 Вызывает Invalidate(EInvalidateWidgetReason::Paint)
1800 Возвращает FReply::Handled().BeginDragDrop(DragEvent.ToSharedRef())
```

<a id="sym-1039311"></a>

## SGraphPanel::OnBeginMakingConnection

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1803 · function

```
void SGraphPanel::OnBeginMakingConnection(UEdGraphPin * InOriginatingPin)
```

AST · строки 1803–1806

```
1805 Вызывает OnBeginMakingConnection(FGraphPinHandle(InOriginatingPin))
```

<a id="sym-1039312"></a>

## SGraphPanel::OnBeginMakingConnection

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1808 · function

```
void SGraphPanel::OnBeginMakingConnection(FGraphPinHandle PinHandle)
```

AST · строки 1808–1818

```
1810 Если (PinHandle.IsValid())
1812   Вызывает DismissContextMenu()
1814   Вызывает PreviewConnectorFromPins.Add(PinHandle)
1815   Записывает в PreviewConnectorEndpoint значение SavedMousePosForOnPaintEventLocalSpace
1816   Записывает в bIsDrawStateCached значение false
```

<a id="sym-1039313"></a>

## SGraphPanel::OnStopMakingConnection

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1820 · function

```
void SGraphPanel::OnStopMakingConnection(bool bForceStop)
```

AST · строки 1820–1828

```
1822 Если (bForceStop || !bPreservePinPreviewConnection)
1824   Вызывает PreviewConnectorFromPins.Reset()
1825   Записывает в bPreservePinPreviewConnection значение false
1826   Записывает в bIsDrawStateCached значение false
```

<a id="sym-1039314"></a>

## SGraphPanel::OnBeginRelinkConnection

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1830 · function

```
void SGraphPanel::OnBeginRelinkConnection(const FGraphPinHandle & InSourcePinHandle,const FGraphPinHandle & InTargetPinHandle)
```

AST · строки 1830–1834

```
1832 Вызывает RelinkConnections.Add({ InSourcePinHandle.GetPinObj(*this), InTargetPinHandle.GetPinObj(*this) })
1833 Вызывает OnBeginMakingConnection(InSourcePinHandle)
```

<a id="sym-1039315"></a>

## SGraphPanel::OnEndRelinkConnection

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1836 · function

```
void SGraphPanel::OnEndRelinkConnection(bool bForceStop)
```

AST · строки 1836–1840

```
1838 Вызывает OnStopMakingConnection(bForceStop)
1839 Вызывает RelinkConnections.Empty()
```

<a id="sym-1039316"></a>

## SGraphPanel::IsRelinkingConnection

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1842 · function

```
bool SGraphPanel::IsRelinkingConnection() const
```

AST · строки 1842–1845

```
1844 Возвращает (RelinkConnections.IsEmpty() == false)
```

<a id="sym-1039317"></a>

## SGraphPanel::PreservePinPreviewUntilForced

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1847 · function

```
void SGraphPanel::PreservePinPreviewUntilForced()
```

Выполняет присваивание bPreservePinPreviewConnection из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1847–1850

```
1849 Записывает в bPreservePinPreviewConnection значение true
```

<a id="sym-1039318"></a>

## SGraphPanel::AddGraphNode

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1853 · function

```
void SGraphPanel::AddGraphNode(const TSharedRef<SNodePanel::SNode> & NodeToAdd)
```

AST · строки 1853–1865

```
1855 Объявляет — TSharedRef<SGraphNode> GraphNode = StaticCastSharedRef<SGraphNode>(NodeToAdd);
1856 Вызывает GraphNode->SetOwner( SharedThis(this) )
1858 Объявляет — const UEdGraphNode* Node = GraphNode->GetNodeObj();
1859 Если (Node)
1861   Вызывает NodeGuidMap.Add(Node->NodeGuid, GraphNode)
1864 Вызывает SNodePanel::AddGraphNode(NodeToAdd)
```

<a id="sym-1039319"></a>

## SGraphPanel::RemoveAllNodes

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1867 · function

```
void SGraphPanel::RemoveAllNodes()
```

AST · строки 1867–1879

```
1869 Вызывает NodeGuidMap.Empty()
1870 Вызывает CurrentHoveredPins.Empty()
1871 Вызывает ConnectionDrawingPolicy.Reset()
1873 Цикл — for (int32 Iter = 0; Iter != Children.Num(); ++Iter)
1875   Вызывает GetChild(Iter)->InvalidateGraphData()
1878 Вызывает SNodePanel::RemoveAllNodes()
```

<a id="sym-1039320"></a>

## SGraphPanel::SummonContextMenu

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1881 · function

```
TSharedPtr<SWidget> SGraphPanel::SummonContextMenu(const UE::Slate::FDeprecateVector2DParameter & WhereToSummon,const UE::Slate::FDeprecateVector2DParameter & WhereToAddNode,UEdGraphNode * ForNode,UEdGraphPin * ForPin,const TArray<UEdGraphPin * > & DragFromPins)
```

AST · строки 1881–1925

```
1883 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SGraphPanel::SummonContextMenu)
1885 Если (OnGetContextMenuFor.IsBound())
1887   Объявляет — FGraphContextMenuArguments SpawnInfo;
1888   Записывает в SpawnInfo.NodeAddPosition значение WhereToAddNode
1889   Записывает в SpawnInfo.GraphNode значение ForNode
1890   Записывает в SpawnInfo.GraphPin значение ForPin
1891   Записывает в SpawnInfo.DragFromPins значение DragFromPins
1893   Объявляет — FActionMenuContent FocusedContent = OnGetContextMenuFor.Execute(SpawnInfo);
1895   Объявляет — TSharedRef<SWidget> MenuContent = FocusedContent.Content;
1897   Объявляет — TSharedPtr<IMenu> Menu = FSlateApplication::Get().PushMenu( AsShared(), FWidgetPath(), MenuContent, WhereToSummon, FPopupTransitionEffect( FPopupTransitionEffect::ContextMenu ) );
1905   Если (Menu.IsValid() && Menu->GetOwnedWindow().IsValid() && FocusedContent.WidgetToFocus.IsValid())
1907     Вызывает Menu->GetOwnedWindow()->SetWidgetToFocusOnActivate(FocusedContent.WidgetToFocus)
1910   Если (Menu.IsValid())
1912     Вызывает Menu->GetOnMenuDismissed().AddLambda([DelegateList=FocusedContent.OnMenuDismissed](TSharedRef<IMenu>) { DelegateList.Broadcast(); })
1914   Иначе
1916     Вызывает FocusedContent.OnMenuDismissed.Broadcast()
1919   Записывает в ContextMenu значение Menu
1921   Возвращает FocusedContent.WidgetToFocus
1924 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-1039321"></a>

## SGraphPanel::SummonContextMenu::__anond54c4bb30302

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1912 · function

```
SGraphPanel::SummonContextMenu::__anond54c4bb30302(TSharedRef<IMenu>)
```

Лямбда AST · строки 1912–1912

```
1912 Захват лямбды — [DelegateList=FocusedContent.OnMenuDismissed]
1912 Вызывает DelegateList.Broadcast()
```

<a id="sym-1039322"></a>

## SGraphPanel::SummonCreateNodeMenuFromUICommand

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1927 · function

```
void SGraphPanel::SummonCreateNodeMenuFromUICommand(uint32 NumNodesAdded)
```

AST · строки 1927–1949

```
1929 Объявляет — FVector2f WhereToSummonMenu = LastPointerEvent.GetScreenSpacePosition();
1930 Объявляет — const float AdditionalOffset = 1.0f + (static_cast<float>(NumNodesAdded) * GetDefault<UGraphEditorSettings>()->PaddingAutoCollateIncrement);
1931 Объявляет — FVector2f WhereToAddNode = PastePosition + AdditionalOffset;
1933 Объявляет — TSharedPtr<SGraphNode> NodeUnderMouse = GetGraphNodeUnderMouse(LastPointerGeometry, LastPointerEvent);
1936 Если (NodeUnderMouse.IsValid())
1938   Завершает вызов без значения
1941 Объявляет — TArray<UEdGraphPin*> DragFromPins;
1942 Объявляет — TSharedPtr<SWidget> CreateNodeMenuWidget = SummonContextMenu(WhereToSummonMenu, WhereToAddNode, nullptr, nullptr, DragFromPins);
1944 Если (CreateNodeMenuWidget.IsValid())
1946   Вызывает FSlateApplication::Get().SetKeyboardFocus(CreateNodeMenuWidget)
1947   Завершает вызов без значения
```

<a id="sym-1039323"></a>

## SGraphPanel::DismissContextMenu

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1951 · function

```
void SGraphPanel::DismissContextMenu()
```

AST · строки 1951–1959

```
1953 Если (TSharedPtr<IMenu> ContextMenuPinned = ContextMenu.Pin())
1955   Вызывает ContextMenuPinned->Dismiss()
1958 Вызывает ContextMenu.Reset()
```

<a id="sym-1039324"></a>

## SGraphPanel::AttachGraphEvents

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1961 · function

```
void SGraphPanel::AttachGraphEvents(TSharedPtr<SGraphNode> CreatedSubNode)
```

AST · строки 1961–1968

```
1963 Вызывает check(CreatedSubNode.IsValid())
1964 Вызывает CreatedSubNode->SetIsEditable(GetIsEditableAttribute().ToAttribute())
1965 Вызывает CreatedSubNode->SetDoubleClickEvent(OnNodeDoubleClicked)
1966 Вызывает CreatedSubNode->SetVerifyTextCommitEvent(OnVerifyTextCommit)
1967 Вызывает CreatedSubNode->SetTextCommittedEvent(OnTextCommitted)
```

<a id="sym-1039325"></a>

## SGraphPanel::GetBoundsForNode

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1970 · function

```
bool SGraphPanel::GetBoundsForNode(const UObject * InNode,FVector2D & MinCorner,FVector2D & MaxCorner,float Padding) const
```

AST · строки 1970–1978

```
1972 Объявляет — FVector2f TempMinCorner, TempMaxCorner;
1973 Объявляет — bool bRetVal = SNodePanel::GetBoundsForNode(InNode, TempMinCorner, TempMaxCorner, Padding);
1974 Записывает в MinCorner значение FVector2D(TempMinCorner)
1975 Записывает в MaxCorner значение FVector2D(TempMaxCorner)
1977 Возвращает bRetVal
```

<a id="sym-1039326"></a>

## SGraphPanel::GetBoundsForNode

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1979 · function

```
bool SGraphPanel::GetBoundsForNode(const UObject * InNode,FVector2f & MinCorner,FVector2f & MaxCorner,float Padding) const
```

AST с фрагментами · строки 1979–1989

```
1981 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FVector2D TempMinCorner, TempMaxCorner;
1983 Объявляет — bool bRetVal = GetBoundsForNode(InNode, TempMinCorner, TempMaxCorner, Padding);
1984 Записывает в MinCorner значение UE::Slate::CastToVector2f(TempMinCorner)
1985 Записывает в MaxCorner значение UE::Slate::CastToVector2f(TempMaxCorner)
1986 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return bRetVal;
```

<a id="sym-1039327"></a>

## FConnectionAligner::DefineConnection

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 1994 · function

```
void FConnectionAligner::DefineConnection(UEdGraphNode * SourceNode,const TSharedPtr<SGraphPin> & SourcePin,UEdGraphNode * DestinationNode,const TSharedPtr<SGraphPin> & DestinationPin)
```

AST · строки 1994–2005

```
1996 Объявляет — auto& Dependencies = Connections.FindOrAdd(SourceNode);
1997 Если (SourcePin->GetPinObj()->Direction == EEdGraphPinDirection::EGPD_Output)
1999   Вызывает Dependencies.Outputs.FindOrAdd(DestinationNode).Add(FPinPair{ SourcePin, DestinationPin })
2001 Иначе
2003   Вызывает Dependencies.Inputs.FindOrAdd(DestinationNode).Add(FPinPair{ SourcePin, DestinationPin })
```

<a id="sym-1039328"></a>

## FConnectionAligner::Process

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 2008 · function

```
void FConnectionAligner::Process()
```

AST · строки 2008–2047

```
2010 Операция — struct FRankedNode { UEdGraphNode* Node; uint32 Rank; }
2016 Объявляет — TArray<FRankedNode> RankedNodes;
2017 Вызывает RankedNodes.Reserve(Connections.Num())
2019 Объявляет — TMap<UEdGraphNode*, uint32> LongestChainCache;
2020 Вызывает LongestChainCache.Reserve(Connections.Num())
2022 Перебор — for (auto& Pair : Connections)
2024   Вызывает RankedNodes.Add(FRankedNode{ Pair.Key, CalculateNodeRank(Pair.Key, LongestChainCache) })
2028 Вызывает RankedNodes.Sort([](const FRankedNode& A, const FRankedNode& B){ return A.Rank > B.Rank; })
2032 Объявляет — TSet<UEdGraphNode*> VisitedNodes;
2033 Перебор — for (FRankedNode& RankedNode : RankedNodes)
2035   Вызывает StraightenConnectionsForNode(RankedNode.Node, VisitedNodes, EEdGraphPinDirection::EGPD_Output)
2036   Если (VisitedNodes.Num() == RankedNodes.Num())
2038     Завершает вызов без значения
2041   Вызывает StraightenConnectionsForNode(RankedNode.Node, VisitedNodes, EEdGraphPinDirection::EGPD_Input)
2042   Если (VisitedNodes.Num() == RankedNodes.Num())
2044     Завершает вызов без значения
```

<a id="sym-1039329"></a>

## FConnectionAligner::Process::__anond54c4bb30402

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 2028 · function

```
FConnectionAligner::Process::__anond54c4bb30402(const FRankedNode& A, const FRankedNode& B)
```

Лямбда AST · строки 2028–2030

```
2028 Захват лямбды — []
2029 Возвращает A.Rank > B.Rank
```

<a id="sym-1039330"></a>

## FConnectionAligner::StraightenConnectionsForNode

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 2051 · function

```
void FConnectionAligner::StraightenConnectionsForNode(UEdGraphNode * Node,TSet<UEdGraphNode * > & VisitedNodes,EEdGraphPinDirection Direction)
```

AST · строки 2051–2087

```
2053 Объявляет — FDependencyInfo* Info = Connections.Find(Node);
2054 Если (!Info)
2056   Завершает вызов без значения
2059 Перебор — for (auto& NodeToPins : Info->GetDirection(Direction))
2061   Если (NodeToPins.Value.Num() == 0 || VisitedNodes.Contains(NodeToPins.Key))
2063     Переходит к следующей итерации — continue;
2067   Объявляет — float AlignmentDelta = 0.f;
2068   Перебор — for (const FPinPair& Pins : NodeToPins.Value)
2070     Обновляет AlignmentDelta операцией += с (Node->GetNodePosY() + Pins.SrcPin->GetNodeOffset().Y) - (NodeToPins.Key->GetNodePosY() + Pins.DstPin->GetNodeOffset().Y)
2073   Объявляет — UEdGraph* GraphObj = NodeToPins.Key->GetGraph();
2075   Вызывает check(GraphObj)
2077   Объявляет — const UEdGraphSchema* Schema = GraphObj->GetSchema();
2079   Объявляет — float NewNodePosY = NodeToPins.Key->GetNodePosY() + (AlignmentDelta / static_cast<float>(NodeToPins.Value.Num()));
2080   Вызывает Schema->SetNodePosition(NodeToPins.Key, FVector2f(NodeToPins.Key->GetNodePosX(), NewNodePosY))
2082   Вызывает VisitedNodes.Add(Node)
2083   Вызывает VisitedNodes.Add(NodeToPins.Key)
2085   Вызывает StraightenConnectionsForNode(NodeToPins.Key, VisitedNodes, Direction)
```

<a id="sym-1039331"></a>

## FConnectionAligner::FindLongestUniqueChain

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 2090 · function

```
uint32 FConnectionAligner::FindLongestUniqueChain(UEdGraphNode * Node,TMap<UEdGraphNode *,uint32> & LongestChainCache,EEdGraphPinDirection Direction)
```

AST · строки 2090–2119

```
2092 Если (uint32* Length = LongestChainCache.Find(Node))
2095   Возвращает *Length
2099 Вызывает LongestChainCache.Add(Node, 0)
2101 Объявляет — uint32 ThisLength = 0;
2103 Если (FDependencyInfo* Dependencies = Connections.Find(Node))
2105   Объявляет — auto& ConnectedNodes = Dependencies->GetDirection(Direction);
2108   Если (ConnectedNodes.Num() == 1)
2110     Перебор — for (auto& NodeToPins : ConnectedNodes)
2112       Записывает в ThisLength значение FindLongestUniqueChain(NodeToPins.Key, LongestChainCache, Direction) + 1
2117 Записывает в LongestChainCache[Node] значение ThisLength
2118 Возвращает ThisLength
```

<a id="sym-1039332"></a>

## FConnectionAligner::CalculateNodeRank

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 2122 · function

```
uint32 FConnectionAligner::CalculateNodeRank(UEdGraphNode * Node,TMap<UEdGraphNode *,uint32> & LongestChainCache)
```

AST · строки 2122–2137

```
2124 Объявляет — uint32 Rank = 0;
2125 Если (FDependencyInfo* PinMap = Connections.Find(Node))
2127   Перебор — for (auto& NodeToPins : PinMap->Outputs)
2129     Обновляет Rank операцией += с FindLongestUniqueChain(NodeToPins.Key, LongestChainCache, EEdGraphPinDirection::EGPD_Output) + 1
2131   Перебор — for (auto& NodeToPins : PinMap->Inputs)
2133     Обновляет Rank операцией += с FindLongestUniqueChain(NodeToPins.Key, LongestChainCache, EEdGraphPinDirection::EGPD_Input) + 1
2136 Возвращает Rank
```

<a id="sym-1039333"></a>

## FConnectionAligner::FDependencyInfo::GetDirection

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 2154 · function

```
TMap<UEdGraphNode *,TArray<FPinPair>> & FConnectionAligner::FDependencyInfo::GetDirection(EEdGraphPinDirection Direction)
```

Границы Ctags · строки 2154–2157

```
2156 Возвращает Direction == EEdGraphPinDirection::EGPD_Output ? Outputs : Inputs
```

<a id="sym-1039334"></a>

## SGraphPanel::StraightenConnections

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 2164 · function

```
void SGraphPanel::StraightenConnections()
```

AST · строки 2164–2256

```
2166 Объявляет — bool bHasAlignedNodes = false;
2168 Объявляет — FConnectionAligner Aligner;
2169 Перебор — for (auto& It : SelectionManager.SelectedNodes)
2171   Объявляет — UEdGraphNode* SourceNode = Cast<UEdGraphNode>(It);
2172   Если (!SourceNode)
2174     Переходит к следующей итерации — continue;
2177   Объявляет — TSharedRef<SNode>* ThisNodePtr = NodeToWidgetLookup.Find(SourceNode);
2178   Если (!ThisNodePtr)
2180     Переходит к следующей итерации — continue;
2183   Перебор — for (UEdGraphPin* SourcePin : SourceNode->Pins)
2185     Перебор — for (UEdGraphPin* LinkedTo : SourcePin->LinkedTo)
2187       Объявляет — UEdGraphNode* DestNode = LinkedTo ? LinkedTo->GetOwningNode() : nullptr;
2188       Если (DestNode && SelectionManager.SelectedNodes.Contains(DestNode))
2190         Объявляет — TSharedRef<SNode>* DestGraphNodePtr = NodeToWidgetLookup.Find(DestNode);
2191         Если (!DestGraphNodePtr)
2193           Переходит к следующей итерации — continue;
2196         Объявляет — TSharedPtr<SGraphPin> PinWidget = StaticCastSharedRef<SGraphNode>(*ThisNodePtr)->FindWidgetForPin(SourcePin);
2197         Объявляет — TSharedPtr<SGraphPin> LinkedPinWidget = StaticCastSharedRef<SGraphNode>(*DestGraphNodePtr)->FindWidgetForPin(LinkedTo);
2199         Если (PinWidget.IsValid() && LinkedPinWidget.IsValid())
2201           Записывает в bHasAlignedNodes значение true
2202           Вызывает Aligner.DefineConnection(SourceNode, PinWidget, DestNode, LinkedPinWidget)
2210 Если (!bHasAlignedNodes && CurrentHoveredPins.Num() > 0)
2212   Объявляет — UEdGraphPin* SourcePin = nullptr;
2213   Перебор — for (const FEdGraphPinReference& CurrentHoverPin : CurrentHoveredPins)
2215     Объявляет — int32 InputPinIndex = INDEX_NONE;
2216     Объявляет — int32 OutputPinIndex = INDEX_NONE;
2217     Объявляет — UEdGraphNode* InKnot = CurrentHoverPin.Get()->GetOwningNodeUnchecked();
2218     Объявляет — bool bIsKnot = (InKnot != nullptr && InKnot->ShouldDrawNodeAsControlPointOnly(InputPinIndex, OutputPinIndex) == true && InputPinIndex >= 0 && OutputPinIndex >= 0);
2222     Если (!bIsKnot)
2224       Записывает в SourcePin значение CurrentHoverPin.Get()
2228   Если (SourcePin)
2230     Объявляет — UEdGraphNode* SourceNode = SourcePin->GetOwningNode();
2231     Если (SourceNode)
2233       Объявляет — UEdGraphPin* DestPin = (SourcePin->LinkedTo.Num() == 1) ? SourcePin->LinkedTo[0] : nullptr;
2234       Объявляет — UEdGraphNode* DestNode = DestPin ? DestPin->GetOwningNode() : nullptr;
2235       Если (DestPin && DestNode)
2237         Объявляет — TSharedRef<SNode>* SrcNodePtr = NodeToWidgetLookup.Find(SourceNode);
2238         Объявляет — TSharedRef<SNode>* DstNodePtr = NodeToWidgetLookup.Find(DestNode);
2240         Если (SrcNodePtr && DstNodePtr)
2242           Объявляет — TSharedPtr<SGraphPin> PinWidget = StaticCastSharedRef<SGraphNode>(*SrcNodePtr)->FindWidgetForPin(SourcePin);
2243           Объявляет — TSharedPtr<SGraphPin> LinkedPinWidget = StaticCastSharedRef<SGraphNode>(*DstNodePtr)->FindWidgetForPin(DestPin);
2245           Если (PinWidget.IsValid() && LinkedPinWidget.IsValid())
2247             Вызывает Aligner.DefineConnection(SourceNode, PinWidget, DestNode, LinkedPinWidget)
2255 Вызывает Aligner.Process()
```

<a id="sym-1039335"></a>

## SGraphPanel::StraightenConnections

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 2258 · function

```
void SGraphPanel::StraightenConnections(UEdGraphPin * SourcePin,UEdGraphPin * PinToAlign)
```

AST · строки 2258–2306

```
2260 Объявляет — UEdGraphNode* OwningNode = SourcePin->GetOwningNode();
2262 Объявляет — TSharedRef<SNode>* OwningNodeWidgetPtr = NodeToWidgetLookup.Find(OwningNode);
2263 Если (!OwningNodeWidgetPtr)
2265   Завершает вызов без значения
2268 Объявляет — TSharedRef<SGraphNode> SourceGraphNode = StaticCastSharedRef<SGraphNode>(*OwningNodeWidgetPtr);
2270 Объявляет — FConnectionAligner Aligner;
2272 Объявляет — auto AddConnectedPin = [&](UEdGraphPin* ConnectedPin){ UEdGraphNode* ConnectedNode = ConnectedPin ? ConnectedPin->GetOwningNode() : nullptr; if (!ConnectedNode) { return; } TSharedRef<SNode>* DestGraphNodePtr = NodeToWidgetLookup.Find(ConnectedNode); if (!DestGraphNodePtr) { return; } TSharedPtr<SGraphPin> PinWidget = SourceGraphNode->FindWidgetForPin(SourcePin); TSharedPtr<SGraphPin> LinkedPinWidget = StaticCastSharedRef<SGraphNode>(*DestGraphNodePtr)->FindWidgetForPin(ConnectedPin); if (PinWidget.IsValid() && LinkedPinWidget.IsValid()) { Aligner.DefineConnection(OwningNode, PinWidget, ConnectedNode, LinkedPinWidget); } };
2294 Если (PinToAlign)
2297   Вызывает AddConnectedPin(PinToAlign)
2300 Иначе
2300   Перебор — for (UEdGraphPin* ConnectedPin : SourcePin->LinkedTo)
2302     Вызывает AddConnectedPin(ConnectedPin)
2305 Вызывает Aligner.Process()
```

<a id="sym-1039336"></a>

## SGraphPanel::StraightenConnections::__anond54c4bb30502

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 2272 · function

```
SGraphPanel::StraightenConnections::__anond54c4bb30502(UEdGraphPin* ConnectedPin)
```

Лямбда AST · строки 2272–2292

```
2272 Захват лямбды — [&]
2273 Объявляет — UEdGraphNode* ConnectedNode = ConnectedPin ? ConnectedPin->GetOwningNode() : nullptr;
2274 Если (!ConnectedNode)
2276   Завершает вызов без значения
2279 Объявляет — TSharedRef<SNode>* DestGraphNodePtr = NodeToWidgetLookup.Find(ConnectedNode);
2280 Если (!DestGraphNodePtr)
2282   Завершает вызов без значения
2285 Объявляет — TSharedPtr<SGraphPin> PinWidget = SourceGraphNode->FindWidgetForPin(SourcePin);
2286 Объявляет — TSharedPtr<SGraphPin> LinkedPinWidget = StaticCastSharedRef<SGraphNode>(*DestGraphNodePtr)->FindWidgetForPin(ConnectedPin);
2288 Если (PinWidget.IsValid() && LinkedPinWidget.IsValid())
2290   Вызывает Aligner.DefineConnection(OwningNode, PinWidget, ConnectedNode, LinkedPinWidget)
```

<a id="sym-1039337"></a>

## SGraphPanel::RefreshNode

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 2308 · function

```
void SGraphPanel::RefreshNode(UEdGraphNode & Node)
```

AST · строки 2308–2315

```
2310 Объявляет — TSharedPtr<SGraphNode> GraphNode = GetNodeWidgetFromGuid(Node.NodeGuid);
2311 Если (GraphNode.IsValid())
2313   Вызывает GraphNode->UpdateGraphNode()
```

<a id="sym-1039338"></a>

## SGraphPanel::GetChild

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 2317 · function

```
const TSharedRef<SGraphNode> SGraphPanel::GetChild(int32 ChildIndex)
```

AST · строки 2317–2320

```
2319 Возвращает StaticCastSharedRef<SGraphNode>(Children[ChildIndex])
```

<a id="sym-1039339"></a>

## SGraphPanel::AddNode

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 2322 · function

```
void SGraphPanel::AddNode(UEdGraphNode * Node,AddNodeBehavior Behavior)
```

AST · строки 2322–2380

```
2324 Объявляет — TSharedPtr<SGraphNode> NewNode;
2325 Если (NodeFactory.IsValid())
2327   Записывает в NewNode значение NodeFactory->CreateNodeWidget(Node)
2329 Иначе
2331   Записывает в NewNode значение FNodeFactory::CreateNodeWidget(Node)
2334 Вызывает check(NewNode.IsValid())
2336 Объявляет — const bool bWasUserAdded = Behavior == WasUserAdded ? true : Behavior == NotUserAdded ? false : (UserAddedNodes.Find(Node) != nullptr);
2341 Вызывает NewNode->SetIsEditable(GetIsEditableAttribute().ToAttribute())
2342 Вызывает NewNode->SetDoubleClickEvent(OnNodeDoubleClicked)
2343 Вызывает NewNode->SetVerifyTextCommitEvent(OnVerifyTextCommit)
2344 Вызывает NewNode->SetTextCommittedEvent(OnTextCommitted)
2345 Вызывает NewNode->SetDisallowedPinConnectionEvent(OnDisallowedPinConnection)
2347 Вызывает this->AddGraphNode ( NewNode.ToSharedRef() )
2352 Если (bWasUserAdded)
2355   Вызывает VisibleChildren.Add(NewNode.ToSharedRef())
2357   Вызывает NewNode->PlaySpawnEffect()
2358   Вызывает NewNode->RequestRenameOnSpawn()
2372 Объявляет — const int32 ChildIndex = Children.Num() - 1;
2373 Объявляет — const float SelfLayoutScaleMultiplier = GetPrepassLayoutScaleMultiplier();
2374 Объявляет — const float ChildLayoutScaleMultiplier = bHasRelativeLayoutScale ? SelfLayoutScaleMultiplier * GetRelativeLayoutScale(ChildIndex, SelfLayoutScaleMultiplier) : SelfLayoutScaleMultiplier;
2378 Вызывает NewNode->MarkPrepassAsDirty()
2379 Вызывает NewNode->SlatePrepass(ChildLayoutScaleMultiplier)
```

<a id="sym-1039340"></a>

## SGraphPanel::RemoveNode

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 2382 · function

```
void SGraphPanel::RemoveNode(const UEdGraphNode * Node)
```

AST · строки 2382–2410

```
2384 Если (NodeSnappingManager)
2386   Вызывает NodeSnappingManager->RemoveNode(Node)
2389 Цикл — for (int32 Iter = 0; Iter != Children.Num(); ++Iter)
2391   Объявляет — TSharedRef<SGraphNode> Child = GetChild(Iter);
2392   Если (Child->GetNodeObj() == Node)
2394     Вызывает Child->InvalidateGraphData()
2395     Вызывает Children.RemoveAt(Iter)
2396     Выходит из ближайшего цикла или switch — break;
2399 Цикл — for (int32 Iter = 0; Iter != VisibleChildren.Num(); ++Iter)
2401   Объявляет — TSharedRef<SGraphNode> Child = StaticCastSharedRef<SGraphNode>(VisibleChildren[Iter]);
2402   Если (Child->GetNodeObj() == Node)
2404     Вызывает VisibleChildren.RemoveAt(Iter)
2405     Выходит из ближайшего цикла или switch — break;
2409 Вызывает NodeToWidgetLookup.Remove(Node)
```

<a id="sym-1039341"></a>

## SGraphPanel::RemoveAllNodesWithInvalidPointers

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 2412 · function

```
void SGraphPanel::RemoveAllNodesWithInvalidPointers()
```

AST · строки 2412–2440

```
2414 Если (GraphObj == nullptr)
2416   Завершает вызов без значения
2419 Объявляет — TArray<TSharedRef<SGraphNode>> NodesWithInvalidPointers;
2421 Цикл — for (int32 Iter = 0; Iter != Children.Num(); ++Iter)
2423   Объявляет — TSharedRef<SGraphNode> Child = GetChild(Iter);
2424   Если (const UEdGraphNode* NodeObj = Child->GetNodeObj())
2426     Если (!GraphObj->Nodes.Contains(NodeObj))
2428       Вызывает NodesWithInvalidPointers.Add(Child)
2433 Перебор — for (const TSharedRef<SGraphNode>& NodeWithInvalidPoint : NodesWithInvalidPointers)
2435   Если (const UEdGraphNode* NodeObj = NodeWithInvalidPoint->GetNodeObj())
2437     Вызывает RemoveNode(NodeObj)
```

<a id="sym-1039342"></a>

## SGraphPanel::OnSelectionChanged

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 2442 · function

```
void SGraphPanel::OnSelectionChanged(const TSet<UObject * > & Objects)
```

AST · строки 2442–2446

```
2444 Вызывает SNodePanel::OnSelectionChanged(Objects)
2445 Вызывает OnSelectionChangedDelegate.ExecuteIfBound(Objects)
```

<a id="sym-1039343"></a>

## SGraphPanel::GetNodeWidgetFromGuid

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 2448 · function

```
TSharedPtr<SGraphNode> SGraphPanel::GetNodeWidgetFromGuid(FGuid Guid) const
```

AST · строки 2448–2451

```
2450 Возвращает NodeGuidMap.FindRef(Guid).Pin()
```

<a id="sym-1039344"></a>

## SGraphPanel::Update

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 2453 · function

```
void SGraphPanel::Update()
```

AST · строки 2453–2531

```
2455 Объявляет — static bool bIsUpdating = false;
2456 Если (bIsUpdating)
2458   Завершает вызов без значения
2460 Объявляет — TGuardValue<bool> ReentrancyGuard(bIsUpdating, true);
2463 Если (GraphObj != nullptr)
2466   Цикл — for (int32 NodeIndex = 0; NodeIndex < GraphObj->Nodes.Num(); ++NodeIndex)
2468     Объявляет — UEdGraphNode* Node = GraphObj->Nodes[NodeIndex];
2469     Если (Node)
2473       Если (ensureMsgf(Node->GetOuter() == GraphObj, TEXT("Found %s ('%s') that does not belong to %s. Node Outer: %s, Node Outer Type: %s, Graph Outer: %s, Graph Outer Type: %s"), *Node->GetName(), *Node->GetClass()->GetName(), *GraphObj->GetName(), *Node->GetOuter()->GetName(), *Node->GetOuter()->GetClass()->GetName(), *GraphObj->GetOuter()->GetName(), *GraphObj->GetOuter()->GetClass()->GetName() ))
2480         Вызывает AddNode(Node, CheckUserAddedNodesList)
2482       Иначе
2484         Вызывает UE_LOGF(LogGraphPanel, Error, "Found %ls ('%ls') that does not belong to %ls. Node Outer: %ls, Node Outer Type: %ls, Graph Outer: %ls, Graph Outer Type: %ls", *Node->GetName(), *Node->GetClass()->GetName(), *GraphObj->GetName(), *Node->GetOuter()->GetName(), *Node->GetOuter()->GetClass()->GetName(), *GraphObj->GetOuter()->GetName(), *GraphObj->GetOuter()->GetClass()->GetName() )
2492     Иначе
2494       Вызывает UE_LOGF(LogGraphPanel, Warning, "Found NULL Node in GraphObj array of a graph in asset '%ls'. A node type has been deleted without creating an ActiveClassRedirector to K2Node_DeadClass.", *GraphObj->GetOutermost()->GetName())
2499   Если (!UserSelectedNodes.IsEmpty())
2501     Вызывает DeferredSelectionTargetObjects.Empty()
2502     Перебор — for (TWeakObjectPtr<UEdGraphNode>& NodePtr : UserSelectedNodes)
2504       Если (NodePtr.IsValid())
2506         Объявляет — UEdGraphNode* Node = NodePtr.Get();
2507         Вызывает DeferredSelectionTargetObjects.Add(Node)
2512 Иначе
2514   Вызывает RemoveAllNodes()
2517 Если (NodeSnappingManager)
2519   Вызывает NodeSnappingManager->HandleGraphChanged()
2523 Вызывает UserAddedNodes.Reset()
2524 Вызывает UserSelectedNodes.Reset()
2527 Вызывает OnUpdateGraphPanel.ExecuteIfBound()
2530 Записывает в bVisualUpdatePending значение false
```

<a id="sym-1039345"></a>

## SGraphPanel::PurgeVisualRepresentation

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 2534 · function

```
void SGraphPanel::PurgeVisualRepresentation()
```

AST · строки 2534–2544

```
2537 Записывает в PreviousFrameSplineOverlap значение FGraphSplineOverlapResult()
2540 Вызывает RemoveAllNodes()
2543 Записывает в bVisualUpdatePending значение true
```

<a id="sym-1039346"></a>

## SGraphPanel::IsNodeTitleVisible

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 2546 · function

```
bool SGraphPanel::IsNodeTitleVisible(const class UEdGraphNode * Node,bool bRequestRename)
```

AST · строки 2546–2577

```
2548 Объявляет — bool bTitleVisible = false;
2549 Объявляет — TSharedRef<SNode>* pWidget = NodeToWidgetLookup.Find(Node);
2551 Если (pWidget != nullptr)
2553   Объявляет — TWeakPtr<SGraphNode> GraphNode = StaticCastSharedRef<SGraphNode>(*pWidget);
2554   Если (GraphNode.IsValid() && !HasMouseCapture())
2556     Объявляет — FSlateRect TitleRect = GraphNode.Pin()->GetTitleRect();
2557     Объявляет — const FVector2f TopLeft = FVector2f( TitleRect.Left, TitleRect.Top );
2558     Объявляет — const FVector2f BottomRight = FVector2f( TitleRect.Right, TitleRect.Bottom );
2560     Если ( IsRectVisible( TopLeft, BottomRight ))
2562       Записывает в bTitleVisible значение true
2564     Иначе
2564       Если ( bRequestRename )
2566         Записывает в bTitleVisible значение JumpToRect( TopLeft, BottomRight )
2569     Если ( bTitleVisible && bRequestRename )
2571       Вызывает GraphNode.Pin()->RequestRename()
2572       Вызывает SelectAndCenterObject(Node, false)
2576 Возвращает bTitleVisible
```

<a id="sym-1039347"></a>

## SGraphPanel::IsRectVisible

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 2579 · function

```
bool SGraphPanel::IsRectVisible(const UE::Slate::FDeprecateVector2DParameter & TopLeft,const UE::Slate::FDeprecateVector2DParameter & BottomRight)
```

AST · строки 2579–2583

```
2581 Возвращает TopLeft.ComponentwiseAllGreaterOrEqual( PanelCoordToGraphCoord( FVector2f::ZeroVector )) && BottomRight.ComponentwiseAllLessOrEqual( PanelCoordToGraphCoord( CachedAllottedGeometryScaledSize ) )
```

<a id="sym-1039348"></a>

## SGraphPanel::JumpToRect

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 2585 · function

```
bool SGraphPanel::JumpToRect(const UE::Slate::FDeprecateVector2DParameter & TopLeft,const UE::Slate::FDeprecateVector2DParameter & BottomRight)
```

AST · строки 2585–2590

```
2587 Вызывает ZoomToTarget(TopLeft, BottomRight)
2589 Возвращает true
```

<a id="sym-1039349"></a>

## SGraphPanel::JumpToNode

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 2592 · function

```
void SGraphPanel::JumpToNode(const UEdGraphNode * JumpToMe,bool bRequestRename,bool bSelectNode)
```

AST · строки 2592–2617

```
2594 Если (JumpToMe != nullptr)
2596   Если (bRequestRename)
2598     Объявляет — TSharedRef<SNode>* pWidget = NodeToWidgetLookup.Find(JumpToMe);
2599     Если (pWidget != nullptr)
2601       Объявляет — TSharedRef<SGraphNode> GraphNode = StaticCastSharedRef<SGraphNode>(*pWidget);
2602       Вызывает GraphNode->RequestRename()
2606   Если (bSelectNode)
2609     Вызывает SelectAndCenterObject(JumpToMe, true)
2611   Иначе
2614     Вызывает CenterObject(JumpToMe)
```

<a id="sym-1039350"></a>

## SGraphPanel::JumpToPin

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 2619 · function

```
void SGraphPanel::JumpToPin(const UEdGraphPin * JumpToMe)
```

AST · строки 2619–2625

```
2621 Если (JumpToMe != nullptr)
2623   Вызывает JumpToNode(JumpToMe->GetOwningNode(), false, true)
```

<a id="sym-1039351"></a>

## SGraphPanel::OnBeginPIE

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 2627 · function

```
void SGraphPanel::OnBeginPIE(const bool bIsSimulating)
```

AST · строки 2627–2631

```
2630 Вызывает BounceCurve.Play( this->AsShared(), true )
```

<a id="sym-1039352"></a>

## SGraphPanel::OnEndPIE

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 2633 · function

```
void SGraphPanel::OnEndPIE(const bool bIsSimulating)
```

Передаёт управление BounceCurve.JumpToEnd без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2633–2637

```
2636 Вызывает BounceCurve.JumpToEnd()
```

<a id="sym-1039353"></a>

## SGraphPanel::OnGraphChanged

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 2639 · function

```
void SGraphPanel::OnGraphChanged(const FEdGraphEditAction & EditAction)
```

AST · строки 2639–2820

```
2641 Объявляет — const bool bShouldPurge = GraphObj->GetSchema()->ShouldAlwaysPurgeOnModification();
2642 Если (bShouldPurge || EditAction.Action == GRAPHACTION_Default)
2644   Если (!bVisualUpdatePending)
2646     Вызывает PurgeVisualRepresentation()
2648     Объявляет — const auto RefreshPanelDelegateWrapper = [](double, float, TWeakPtr<SGraphPanel> WeakParent) -> EActiveTimerReturnType { TSharedPtr<SGraphPanel> Parent = WeakParent.Pin(); if (Parent.IsValid()) { Parent->Update(); } return EActiveTimerReturnType::Stop; };
2659     Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateLambda(RefreshPanelDelegateWrapper, StaticCastWeakPtr<SGraphPanel>(AsWeak())))
2662   Если ((EditAction.Graph == GraphObj) && (EditAction.Nodes.Num() > 0) && EditAction.bUserInvoked)
2666     Если (EditAction.Action & GRAPHACTION_AddNode)
2668       Вызывает UserAddedNodes.Append(EditAction.Nodes)
2670     Если (EditAction.Action & GRAPHACTION_SelectNode)
2672       Вызывает UserSelectedNodes.Reset()
2673       Перебор — for (const UEdGraphNode* Node : EditAction.Nodes)
2675         Объявляет — TWeakObjectPtr<UEdGraphNode> NodePtr = MakeWeakObjectPtr(const_cast<UEdGraphNode*>(Node));
2676         Вызывает UserSelectedNodes.Add(NodePtr)
2681 Иначе
2681   Если ((EditAction.Graph == GraphObj) && (EditAction.Nodes.Num() > 0) )
2684     Объявляет — constexpr int32 HandledActionsMask = (GRAPHACTION_AddNode | GRAPHACTION_EditNode | GRAPHACTION_SelectNode | GRAPHACTION_RemoveNode);
2685     Вызывает ensureMsgf((EditAction.Action & ~HandledActionsMask) == 0, TEXT("Unhandled actions: %08x"), EditAction.Action & ~HandledActionsMask)
2688     Объявляет — const bool bWasAddAction = (EditAction.Action & GRAPHACTION_AddNode) != 0;
2689     Объявляет — const bool bWasEditAction = (EditAction.Action & GRAPHACTION_EditNode) != 0;
2690     Объявляет — const bool bWasSelectAction = (EditAction.Action & GRAPHACTION_SelectNode) != 0;
2691     Объявляет — const bool bWasRemoveAction = (EditAction.Action & GRAPHACTION_RemoveNode) != 0;
2701     Если (bWasRemoveAction)
2703       Объявляет — const auto RemoveNodesDelegateWrapper = [](double, float, TWeakPtr<SGraphPanel> WeakParent, TSet< TWeakObjectPtr<UEdGraphNode> > NodePtrs) -> EActiveTimerReturnType { TSharedPtr<SGraphPanel> Parent = WeakParent.Pin(); if (Parent.IsValid()) { for (TWeakObjectPtr<UEdGraphNode>& NodePtr : NodePtrs) { if (NodePtr.IsValid()) { UEdGraphNode* Node = NodePtr.Get(); Parent->RemoveNode(Node); } } } return EActiveTimerReturnType::Stop; };
2720       Объявляет — TSet< TWeakObjectPtr<UEdGraphNode> > NodePtrSet;
2721       Перебор — for (const UEdGraphNode* Node : EditAction.Nodes)
2723         Объявляет — TWeakObjectPtr<UEdGraphNode> NodePtr = MakeWeakObjectPtr(const_cast<UEdGraphNode*>(Node));
2724         Вызывает NodePtrSet.Add(NodePtr)
2727       Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateLambda(RemoveNodesDelegateWrapper, StaticCastWeakPtr<SGraphPanel>(AsWeak()), NodePtrSet))
2728       Записывает в bCheckNodeGraphObjValidity значение true
2730     Если (bWasAddAction)
2732       Объявляет — const auto AddNodesDelegateWrapper = [](double, float, TWeakPtr<SGraphPanel> WeakParent, TSet< TWeakObjectPtr<UEdGraphNode> > NodePtrs, bool bForceUserAdded) -> EActiveTimerReturnType { TSharedPtr<SGraphPanel> Parent = WeakParent.Pin(); if (Parent.IsValid()) { for (TWeakObjectPtr<UEdGraphNode>& NodePtr : NodePtrs) { if (NodePtr.IsValid()) { UEdGraphNode* Node = NodePtr.Get(); if (IsValid(Node)) { if (Parent->bVisualUpdatePending) { if (bForceUserAdded) { Parent->UserAddedNodes.Add(Node); } } else { Parent->RemoveNode(Node); Parent->AddNode(Node, bForceUserAdded ? WasUserAdded : NotUserAdded); } } } } } return EActiveTimerReturnType::Stop; };
2763       Объявляет — TSet< TWeakObjectPtr<UEdGraphNode> > NodePtrSet;
2764       Перебор — for (const UEdGraphNode* Node : EditAction.Nodes)
2766         Объявляет — TWeakObjectPtr<UEdGraphNode> NodePtr = MakeWeakObjectPtr(const_cast<UEdGraphNode*>(Node));
2767         Вызывает NodePtrSet.Add(NodePtr)
2770       Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateLambda(AddNodesDelegateWrapper, StaticCastWeakPtr<SGraphPanel>(AsWeak()), NodePtrSet, EditAction.bUserInvoked))
2772     Если (bWasSelectAction)
2774       Объявляет — const auto SelectNodeDelegateWrapper = [](double, float, TWeakPtr<SGraphPanel> WeakParent, TSet< TWeakObjectPtr<UEdGraphNode> > NodePtrs, bool bForceUserAdded) -> EActiveTimerReturnType { TSharedPtr<SGraphPanel> Parent = WeakParent.Pin(); if (Parent.IsValid()) { if (Parent->bVisualUpdatePending) { if (bForceUserAdded) { Parent->UserSelectedNodes = NodePtrs; } } else { Parent->DeferredSelectionTargetObjects.Empty(); for (TWeakObjectPtr<UEdGraphNode>& NodePtr : NodePtrs) { if (NodePtr.IsValid()) { UEdGraphNode* Node = NodePtr.Get(); Parent->DeferredSelectionTargetObjects.Add(Node); } } } } return EActiveTimerReturnType::Stop; };
2803       Объявляет — TSet< TWeakObjectPtr<UEdGraphNode> > NodePtrSet;
2804       Перебор — for (const UEdGraphNode* Node : EditAction.Nodes)
2806         Объявляет — TWeakObjectPtr<UEdGraphNode> NodePtr = MakeWeakObjectPtr(const_cast<UEdGraphNode*>(Node));
2807         Вызывает NodePtrSet.Add(NodePtr)
2810       Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateLambda(SelectNodeDelegateWrapper, StaticCastWeakPtr<SGraphPanel>(AsWeak()), NodePtrSet, EditAction.bUserInvoked))
2812     Если (bWasEditAction)
2814       Перебор — for (const UEdGraphNode* Node : EditAction.Nodes)
2816         Вызывает RefreshNode(const_cast<UEdGraphNode&>(*Node))
```

<a id="sym-1039354"></a>

## SGraphPanel::OnGraphChanged::__anond54c4bb30602

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 2649 · function

```
EActiveTimerReturnType SGraphPanel::OnGraphChanged::__anond54c4bb30602(double, float, TWeakPtr<SGraphPanel> WeakParent)
```

Лямбда AST · строки 2649–2656

```
2648 Захват лямбды — []
2650 Объявляет — TSharedPtr<SGraphPanel> Parent = WeakParent.Pin();
2651 Если (Parent.IsValid())
2653   Вызывает Parent->Update()
2655 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1039355"></a>

## SGraphPanel::OnGraphChanged::__anond54c4bb30702

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 2704 · function

```
EActiveTimerReturnType SGraphPanel::OnGraphChanged::__anond54c4bb30702(double, float, TWeakPtr<SGraphPanel> WeakParent, TSet< TWeakObjectPtr<UEdGraphNode> > NodePtrs)
```

Лямбда AST · строки 2704–2718

```
2703 Захват лямбды — []
2705 Объявляет — TSharedPtr<SGraphPanel> Parent = WeakParent.Pin();
2706 Если (Parent.IsValid())
2708   Перебор — for (TWeakObjectPtr<UEdGraphNode>& NodePtr : NodePtrs)
2710     Если (NodePtr.IsValid())
2712       Объявляет — UEdGraphNode* Node = NodePtr.Get();
2713       Вызывает Parent->RemoveNode(Node)
2717 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1039356"></a>

## SGraphPanel::OnGraphChanged::__anond54c4bb30802

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 2733 · function

```
EActiveTimerReturnType SGraphPanel::OnGraphChanged::__anond54c4bb30802(double, float, TWeakPtr<SGraphPanel> WeakParent, TSet< TWeakObjectPtr<UEdGraphNode> > NodePtrs, bool bForceUserAdded)
```

Лямбда AST · строки 2733–2761

```
2732 Захват лямбды — []
2734 Объявляет — TSharedPtr<SGraphPanel> Parent = WeakParent.Pin();
2735 Если (Parent.IsValid())
2737   Перебор — for (TWeakObjectPtr<UEdGraphNode>& NodePtr : NodePtrs)
2739     Если (NodePtr.IsValid())
2741       Объявляет — UEdGraphNode* Node = NodePtr.Get();
2742       Если (IsValid(Node))
2744         Если (Parent->bVisualUpdatePending)
2746           Если (bForceUserAdded)
2748             Вызывает Parent->UserAddedNodes.Add(Node)
2751         Иначе
2753           Вызывает Parent->RemoveNode(Node)
2754           Вызывает Parent->AddNode(Node, bForceUserAdded ? WasUserAdded : NotUserAdded)
2760 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1039357"></a>

## SGraphPanel::OnGraphChanged::__anond54c4bb30902

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 2775 · function

```
EActiveTimerReturnType SGraphPanel::OnGraphChanged::__anond54c4bb30902(double, float, TWeakPtr<SGraphPanel> WeakParent, TSet< TWeakObjectPtr<UEdGraphNode> > NodePtrs, bool bForceUserAdded)
```

Лямбда AST · строки 2775–2801

```
2774 Захват лямбды — []
2776 Объявляет — TSharedPtr<SGraphPanel> Parent = WeakParent.Pin();
2777 Если (Parent.IsValid())
2779   Если (Parent->bVisualUpdatePending)
2781     Если (bForceUserAdded)
2783       Записывает в Parent->UserSelectedNodes значение NodePtrs
2786   Иначе
2788     Вызывает Parent->DeferredSelectionTargetObjects.Empty()
2789     Перебор — for (TWeakObjectPtr<UEdGraphNode>& NodePtr : NodePtrs)
2791       Если (NodePtr.IsValid())
2793         Объявляет — UEdGraphNode* Node = NodePtr.Get();
2794         Вызывает Parent->DeferredSelectionTargetObjects.Add(Node)
2800 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1039358"></a>

## SGraphPanel::NotifyGraphChanged

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 2822 · function

```
void SGraphPanel::NotifyGraphChanged(const FEdGraphEditAction & EditAction)
```

Передаёт управление OnGraphChanged с аргументами EditAction. Сам вызов записан как отдельная инструкция.

AST · строки 2822–2826

```
2825 Вызывает OnGraphChanged(EditAction)
```

<a id="sym-1039359"></a>

## SGraphPanel::AddReferencedObjects

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 2828 · function

```
void SGraphPanel::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами  GraphObj . Сам вызов записан как отдельная инструкция.

AST · строки 2828–2831

```
2830 Вызывает Collector.AddReferencedObject( GraphObj )
```

<a id="sym-1039360"></a>

## SGraphPanel::GetReferencerName

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 2833 · function

```
FString SGraphPanel::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SGraphPanel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2833–2836

```
2835 Возвращает TEXT("SGraphPanel")
```

<a id="sym-1039361"></a>

## SGraphPanel::InvalidatePerTick

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 2838 · function

```
EActiveTimerReturnType SGraphPanel::InvalidatePerTick(double InCurrentTime,float InDeltaTime)
```

AST · строки 2838–2852

```
2841 Вызывает Invalidate(EInvalidateWidget::Layout)
2843 Обновляет TimeLeftToInvalidatePerTick операцией -= с InDeltaTime
2846 Если (TimeLeftToInvalidatePerTick <= 0.0f)
2848   Записывает в TimeLeftToInvalidatePerTick значение 0.0f
2849   Возвращает EActiveTimerReturnType::Stop
2851 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1039362"></a>

## SGraphPanel::SetNodeFactory

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 2854 · function

```
void SGraphPanel::SetNodeFactory(const TSharedRef<class FGraphNodeFactory> & NewNodeFactory)
```

Выполняет присваивание NodeFactory из NewNodeFactory. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2854–2857

```
2856 Записывает в NodeFactory значение NewNodeFactory
```

<a id="sym-1039363"></a>

## SGraphPanel::IsSnappingEnabled

Source/Editor/GraphEditor/Private/SGraphPanel.cpp, строка 2859 · function

```
bool SGraphPanel::IsSnappingEnabled()
```

Возвращает результат FNodeSnappingManager::IsNodeSnappingEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2859–2862

```
2861 Возвращает FNodeSnappingManager::IsNodeSnappingEnabled()
```

<a id="sym-1039364"></a>

## FGraphPinHandle::FGraphPinHandle

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 62 · function

```
FGraphPinHandle::FGraphPinHandle(UEdGraphPin * InPin)
```

AST · строки 62–72

```
64 Если (InPin != nullptr)
66   Если (UEdGraphNode* Node = InPin->GetOwningNodeUnchecked())
68     Записывает в NodeGuid значение Node->NodeGuid
69     Записывает в PinId значение InPin->PinId
```

<a id="sym-1039365"></a>

## FGraphPinHandle::GetPinObj

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 74 · function

```
UEdGraphPin * FGraphPinHandle::GetPinObj(const SGraphPanel & Panel) const
```

AST · строки 74–87

```
76 Объявляет — UEdGraphPin* AssociatedPin = nullptr;
77 Если (IsValid())
79   Объявляет — TSharedPtr<SGraphNode> NodeWidget = Panel.GetNodeWidgetFromGuid(NodeGuid);
80   Если (NodeWidget.IsValid())
82     Объявляет — UEdGraphNode* NodeObj = NodeWidget->GetNodeObj();
83     Записывает в AssociatedPin значение NodeObj->FindPinById(PinId)
86 Возвращает AssociatedPin
```

<a id="sym-1039366"></a>

## FGraphPinHandle::FindInGraphPanel

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 89 · function

```
TSharedPtr<SGraphPin> FGraphPinHandle::FindInGraphPanel(const SGraphPanel & InPanel) const
```

AST · строки 89–97

```
91 Если (UEdGraphPin* ReferencedPin = GetPinObj(InPanel))
93   Объявляет — TSharedPtr<SGraphNode> GraphNode = InPanel.GetNodeWidgetFromGuid(NodeGuid);
94   Возвращает GraphNode->FindWidgetForPin(ReferencedPin)
96 Возвращает TSharedPtr<SGraphPin>()
```

<a id="sym-1039367"></a>

## SGraphPin::SGraphPin

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 104 · function

```
SGraphPin::SGraphPin()
```

AST · строки 104–189

```
105 Инициализирует — : PinImageHighDetailSlot(nullptr) , GraphPinObj(nullptr) , PinColorModifier(FLinearColor::White) , CachedNodeOffset(FVector2f::ZeroVector) , Custom_Brush_Connected(nullptr) , Custom_Brush_Disconnected(nullptr) , bGraphDataInvalid(false) , bShowLabel(true) , bOnlyShowDefaultValue(false) , bIsMovingLinks(false) , bUsePinColorForText(false) , bDragAndDropEnabled(true) , bIsDiffHighlighted(false) , bFadeConnections(false) , bIsSnappingEnabled(false)
121 Записывает в IsEditable значение true
126 Объявляет — static const FName NAME_Pin_Connected("Graph.Pin.Connected");
127 Объявляет — static const FName NAME_Pin_Disconnected("Graph.Pin.Disconnected");
130 Объявляет — static const FName NAME_Pin_Connected_VarA("Graph.Pin.Connected_VarA");
131 Объявляет — static const FName NAME_Pin_Disconnected_VarA("Graph.Pin.Disconnected_VarA");
133 Объявляет — static const FName NAME_ArrayPin_Connected("Graph.ArrayPin.Connected");
134 Объявляет — static const FName NAME_ArrayPin_Disconnected("Graph.ArrayPin.Disconnected");
136 Объявляет — static const FName NAME_RefPin_Connected("Graph.RefPin.Connected");
137 Объявляет — static const FName NAME_RefPin_Disconnected("Graph.RefPin.Disconnected");
139 Объявляет — static const FName NAME_DelegatePin_Connected("Graph.DelegatePin.Connected");
140 Объявляет — static const FName NAME_DelegatePin_Disconnected("Graph.DelegatePin.Disconnected");
142 Объявляет — static const FName NAME_SetPin("Kismet.VariableList.SetTypeIcon");
143 Объявляет — static const FName NAME_MapPinKey("Kismet.VariableList.MapKeyTypeIcon");
144 Объявляет — static const FName NAME_MapPinValue("Kismet.VariableList.MapValueTypeIcon");
146 Объявляет — static const FName NAME_Pin_Background("Graph.Pin.Background");
147 Объявляет — static const FName NAME_Pin_BackgroundHovered("Graph.Pin.BackgroundHovered");
149 Объявляет — static const FName NAME_Pin_DiffOutline("Graph.Pin.DiffHighlight");
151 Объявляет — static const FName NAME_PosePin_Connected("Graph.PosePin.Connected");
152 Объявляет — static const FName NAME_PosePin_Disconnected("Graph.PosePin.Disconnected");
154 Объявляет — const EBlueprintPinStyleType StyleType = GetDefault<UGraphEditorSettings>()->DataPinStyle;
156 Выбор ветви — switch(StyleType)
158   Ветка BPST_VariantA
159     Записывает в CachedImg_Pin_Connected значение FAppStyle::GetBrush( NAME_Pin_Connected_VarA )
160     Записывает в CachedImg_Pin_Disconnected значение FAppStyle::GetBrush( NAME_Pin_Disconnected_VarA )
161     Выходит из ближайшего цикла или switch — break;
162   Ветка BPST_Original
163   Ветка default
164     Записывает в CachedImg_Pin_Connected значение FAppStyle::GetBrush( NAME_Pin_Connected )
165     Записывает в CachedImg_Pin_Disconnected значение FAppStyle::GetBrush( NAME_Pin_Disconnected )
166     Выходит из ближайшего цикла или switch — break;
169 Записывает в CachedImg_RefPin_Connected значение FAppStyle::GetBrush( NAME_RefPin_Connected )
170 Записывает в CachedImg_RefPin_Disconnected значение FAppStyle::GetBrush( NAME_RefPin_Disconnected )
172 Записывает в CachedImg_ArrayPin_Connected значение FAppStyle::GetBrush( NAME_ArrayPin_Connected )
173 Записывает в CachedImg_ArrayPin_Disconnected значение FAppStyle::GetBrush( NAME_ArrayPin_Disconnected )
175 Записывает в CachedImg_DelegatePin_Connected значение FAppStyle::GetBrush( NAME_DelegatePin_Connected )
176 Записывает в CachedImg_DelegatePin_Disconnected значение FAppStyle::GetBrush( NAME_DelegatePin_Disconnected )
178 Записывает в CachedImg_PosePin_Connected значение FAppStyle::GetBrush(NAME_PosePin_Connected)
179 Записывает в CachedImg_PosePin_Disconnected значение FAppStyle::GetBrush(NAME_PosePin_Disconnected)
181 Записывает в CachedImg_SetPin значение FAppStyle::GetBrush(NAME_SetPin)
182 Записывает в CachedImg_MapPinKey значение FAppStyle::GetBrush(NAME_MapPinKey)
183 Записывает в CachedImg_MapPinValue значение FAppStyle::GetBrush(NAME_MapPinValue)
185 Записывает в CachedImg_Pin_Background значение FAppStyle::GetBrush( NAME_Pin_Background )
186 Записывает в CachedImg_Pin_BackgroundHovered значение FAppStyle::GetBrush( NAME_Pin_BackgroundHovered )
188 Записывает в CachedImg_Pin_DiffOutline значение FAppStyle::GetBrush( NAME_Pin_DiffOutline )
```

<a id="sym-1039368"></a>

## SGraphPin::~SGraphPin

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 191 · function

```
SGraphPin::~SGraphPin()
```

AST · строки 191–198

```
193 Если (ValueInspectorTooltip.IsValid())
195   Объявляет — bool bForceDismiss = true;
196   Вызывает ValueInspectorTooltip.Pin()->TryDismissTooltip(bForceDismiss)
```

<a id="sym-1039369"></a>

## SGraphPin::Construct

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 200 · function

```
void SGraphPin::Construct(const FArguments & InArgs,UEdGraphPin * InPin)
```

AST · строки 200–396

```
202 Записывает в bUsePinColorForText значение InArgs._UsePinColorForText
203 Вызывает this->SetCursor(EMouseCursor::Default)
205 Вызывает SetVisibility(MakeAttributeSP(this, &SGraphPin::GetPinVisiblity))
207 Записывает в GraphPinObj значение InPin
208 Вызывает check(GraphPinObj != NULL)
210 Объявляет — const UEdGraphSchema* Schema = GraphPinObj->GetSchema();
211 Вызывает checkf( Schema, TEXT("Missing schema for pin: %s with outer: %s of type %s"), *(GraphPinObj->GetName()), GraphPinObj->GetOuter() ? *(GraphPinObj->GetOuter()->GetName()) : TEXT("NULL OUTER"), GraphPinObj->GetOuter() ? *(GraphPinObj->GetOuter()->GetClass()->GetName()) : TEXT("NULL OUTER") )
219 Объявляет — const bool bIsInput = (GetDirection() == EGPD_Input);
222 Объявляет — TSharedRef<SWidget> PinWidgetRef = SPinTypeSelector::ConstructPinTypeImage( MakeAttributeSP(this, &SGraphPin::GetPinIcon ), MakeAttributeSP(this, &SGraphPin::GetPinColor), MakeAttributeSP(this, &SGraphPin::GetSecondaryPinIcon), MakeAttributeSP(this, &SGraphPin::GetSecondaryPinColor));
227 Записывает в PinImage значение PinWidgetRef
229 Вызывает PinWidgetRef->SetCursor( TAttribute<TOptional<EMouseCursor::Type> >::Create ( TAttribute<TOptional<EMouseCursor::Type> >::FGetter::CreateRaw( this, &SGraphPin::GetPinCursor ) ) )
236 Объявляет — static const FName NAME_NoBorder("NoBorder");
237 Объявляет — TSharedRef<SWidget> PinStatusIndicator = SNew(SButton) .ButtonStyle(FAppStyle::Get(), NAME_NoBorder) .Visibility(this, &SGraphPin::GetPinStatusIconVisibility) .ContentPadding(0.0f) .OnClicked(this, &SGraphPin::ClickedOnPinStatusIcon) [ SNew(SImage) .Image(this, &SGraphPin::GetPinStatusIcon) ];
248 Объявляет — TSharedRef<SWidget> LabelWidget = GetLabelWidget(InArgs._PinLabelStyle);
251 Записывает в LabelAndValue значение SNew(SWrapBox) .PreferredSize(150.f)
255 Объявляет — TSharedPtr<SWidget> PinDeprecationIndicator;
256 Если (InPin->bDeprecated)
258   Объявляет — static const FName DeprecationWarning("Icons.WarningWithColor");
259   Записывает в PinDeprecationIndicator значение SNew(SImage) .Image(FAppStyle::GetBrush(DeprecationWarning)) .ToolTipText(FText::FromString(InPin->DeprecationMessage))
264 Если (!bIsInput)
266   Операция — LabelAndValue->AddSlot() .VAlign(VAlign_Center) [ PinStatusIndicator ]
272   Если (PinDeprecationIndicator)
274     Операция — LabelAndValue->AddSlot() .VAlign(VAlign_Center) [ PinDeprecationIndicator.ToSharedRef() ]
281   Операция — LabelAndValue->AddSlot() .VAlign(VAlign_Center) [ LabelWidget ]
287 Иначе
289   Если (PinDeprecationIndicator)
291     Операция — LabelAndValue->AddSlot() .VAlign(VAlign_Center) [ PinDeprecationIndicator.ToSharedRef() ]
298   Операция — LabelAndValue->AddSlot() .VAlign(VAlign_Center) [ LabelWidget ]
304   Записывает в ValueWidget значение GetDefaultValueWidget()
306   Если (ValueWidget != SNullWidget::NullWidget)
308     Объявляет — TSharedPtr<SBox> ValueBox;
309     Операция — LabelAndValue->AddSlot() .Padding(bIsInput ? FMargin(InArgs._SideToSideMargin, 0.0f, 0.0f, 0.0f) : FMargin(0.0f, 0.0f, InArgs._SideToSideMargin, 0.0f)) .VAlign(VAlign_Center) [ SAssignNew(ValueBox, SBox) .Padding(0.0f) [ ValueWidget.ToSharedRef() ] ]
320     Если (!DoesWidgetHandleSettingEditingEnabled())
322       Вызывает ValueBox->SetEnabled(TAttribute<bool>(this, &SGraphPin::IsEditingEnabled))
326   Операция — LabelAndValue->AddSlot() .VAlign(VAlign_Center) [ PinStatusIndicator ]
333 Объявляет — TSharedPtr<SHorizontalBox> PinContent;
334 Если (bIsInput)
337   Записывает в FullPinHorizontalRowWidget значение PinContent = SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, InArgs._SideToSideMargin, 0.0f) .Expose(PinImageHighDetailSlot) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ LabelAndValue.ToSharedRef() ]
351 Иначе
354   Записывает в FullPinHorizontalRowWidget значение PinContent = SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ LabelAndValue.ToSharedRef() ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(InArgs._SideToSideMargin, 0.0f, 0.0f, 0.0f) .Expose(PinImageHighDetailSlot)
370 Вызывает SBorder::Construct(SBorder::FArguments() .BorderImage(this, &SGraphPin::GetPinBorder) .BorderBackgroundColor(this, &SGraphPin::GetHighlightColor) .OnMouseButtonDown(this, &SGraphPin::OnPinNameMouseDown) [ SNew(SBorder) .BorderImage(CachedImg_Pin_DiffOutline) .BorderBackgroundColor(this, &SGraphPin::GetPinDiffColor) [ SAssignNew(PinNameLODBranchNode, SLevelOfDetailBranchNode) .UseLowDetailSlot(this, &SGraphPin::UseLowDetailPinNames) .OnGetActiveDetailSlotContent(this, &SGraphPin::OnGetActiveDetailSlotContent) .HighDetail() [ PinContent.ToSharedRef() ] ] ] )
390 Объявляет — TSharedPtr<IToolTip> TooltipWidget = SNew(SToolTip) .Text(this, &SGraphPin::GetTooltipText);
393 Вызывает SetToolTip(TooltipWidget)
395 Записывает в bIsSnappingEnabled значение SGraphPanel::IsSnappingEnabled()
```

<a id="sym-1039370"></a>

## SGraphPin::GetDefaultValueWidget

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 398 · function

```
TSharedRef<SWidget> SGraphPin::GetDefaultValueWidget()
```

AST · строки 398–401

```
400 Возвращает SNullWidget::NullWidget
```

<a id="sym-1039371"></a>

## SGraphPin::GetLabelWidget

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 403 · function

```
TSharedRef<SWidget> SGraphPin::GetLabelWidget(const FName & InLabelStyle)
```

AST · строки 403–410

```
405 Возвращает SNew(STextBlock) .Text(this, &SGraphPin::GetPinLabel) .TextStyle(FAppStyle::Get(), InLabelStyle) .Visibility(this, &SGraphPin::GetPinLabelVisibility) .ColorAndOpacity(this, &SGraphPin::GetPinTextColor)
```

<a id="sym-1039372"></a>

## SGraphPin::RefreshLOD

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 412 · function

```
void SGraphPin::RefreshLOD()
```

AST · строки 412–418

```
414 Если (PinNameLODBranchNode.IsValid())
416   Вызывает PinNameLODBranchNode->RefreshLODSlotContent()
```

<a id="sym-1039373"></a>

## SGraphPin::SetIsEditable

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 420 · function

```
void SGraphPin::SetIsEditable(TAttribute<bool> InIsEditable)
```

AST · строки 420–423

```
422 Записывает в IsEditable значение MoveTemp(InIsEditable)
```

<a id="sym-1039374"></a>

## SGraphPin::OnPinMouseDown

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 425 · function

```
FReply SGraphPin::OnPinMouseDown(const FGeometry & SenderGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 425–575

```
427 Записывает в bIsMovingLinks значение false
429 Если (IsSnapped())
431   Возвращает FReply::Unhandled()
434 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && ensure(!bGraphDataInvalid))
436   Если (IsEditingEnabled())
438     Если (MouseEvent.IsAltDown())
441       Объявляет — const UEdGraphSchema* Schema = GraphPinObj->GetSchema();
442       Вызывает Schema->BreakPinLinks(*GraphPinObj, true)
443       Возвращает FReply::Handled()
446     Объявляет — TSharedPtr<SGraphNode> OwnerNodePinned = OwnerNodePtr.Pin();
447     Если ((MouseEvent.IsControlDown() || MouseEvent.IsShiftDown()) && (GraphPinObj->LinkedTo.Num() > 0))
450       Вызывает check(OwnerNodePinned.IsValid())
451       Объявляет — TSharedPtr<SGraphPanel> OwnerPanelPtr = OwnerNodePinned->GetOwnerPanel();
452       Вызывает check(OwnerPanelPtr.IsValid())
455       Объявляет — TSet<TSharedRef<SWidget> > AllPins;
456       Вызывает OwnerPanelPtr->GetAllPins(AllPins)
459       Объявляет — TMap< FGraphPinHandle, TSharedRef<SGraphPin> > PinToPinWidgetMap;
460       Перебор — for (const TSharedRef<SWidget>& SomePinWidget : AllPins)
462         Объявляет — const SGraphPin& PinWidget = static_cast<const SGraphPin&>(SomePinWidget.Get());
464         Объявляет — UEdGraphPin* GraphPin = PinWidget.GetPinObj();
465         Если (GraphPin->LinkedTo.Num() > 0)
467           Вызывает PinToPinWidgetMap.Add(FGraphPinHandle(GraphPin), StaticCastSharedRef<SGraphPin>(SomePinWidget))
472       Операция — struct FLinkedToPinInfo { // Pin name string FName PinName; // A weak reference to the node object that owns the pin TWeakObjectPtr<UEdGraphNode> OwnerNodePtr; // The direction of the pin EEdGraphPinDirection Direction; }
485       Объявляет — TArray<FLinkedToPinInfo> LinkedToPinInfoArray;
486       Перебор — for (UEdGraphPin* Pin : GetPinObj()->LinkedTo)
488         Если (TSharedRef<SGraphPin>* PinWidget = PinToPinWidgetMap.Find(Pin))
490           Вызывает check((*PinWidget)->OwnerNodePtr.IsValid())
492           Объявляет — FLinkedToPinInfo PinInfo;
493           Записывает в PinInfo.PinName значение (*PinWidget)->GetPinObj()->PinName
494           Записывает в PinInfo.OwnerNodePtr значение (*PinWidget)->OwnerNodePtr.Pin()->GetNodeObj()
495           Записывает в PinInfo.Direction значение (*PinWidget)->GetPinObj()->Direction
496           Вызывает LinkedToPinInfoArray.Add(MoveTemp(PinInfo))
502       Объявляет — TArray<TSharedRef<SGraphPin>> PinArray;
503       Перебор — for (FLinkedToPinInfo PinInfo : LinkedToPinInfoArray)
505         Если (UEdGraphNode* OwnerNodeObj = PinInfo.OwnerNodePtr.Get())
507           Перебор — for (UEdGraphPin* Pin : PinInfo.OwnerNodePtr.Get()->Pins)
509             Если (Pin->PinName == PinInfo.PinName && Pin->Direction == PinInfo.Direction)
511               Если (TSharedRef<SGraphPin>* pWidget = PinToPinWidgetMap.Find(FGraphPinHandle(Pin)))
513                 Вызывает PinArray.Add(*pWidget)
520       Объявляет — TSharedPtr<FDragDropOperation> DragEvent;
521       Если (PinArray.Num() > 0)
523         Записывает в DragEvent значение SpawnPinDragEvent(OwnerPanelPtr.ToSharedRef(), PinArray)
530       Если (MouseEvent.IsControlDown())
532         Объявляет — const UEdGraphSchema* Schema = GraphPinObj->GetSchema();
533         Вызывает Schema->BreakPinLinks(*GraphPinObj, true)
536       Если (DragEvent.IsValid())
538         Записывает в bIsMovingLinks значение true
539         Возвращает FReply::Handled().BeginDragDrop(DragEvent.ToSharedRef())
541       Иначе
544         Возвращает FReply::Handled()
548     Если (!MouseEvent.IsShiftDown() && !GraphPinObj->bNotConnectable && bDragAndDropEnabled)
551       Если (ensure(OwnerNodePinned.IsValid()))
553         Объявляет — TArray<TSharedRef<SGraphPin>> PinArray;
554         Вызывает PinArray.Add(SharedThis(this))
556         Если (TSharedPtr<SGraphPanel> OwnerGraphPanel = OwnerNodePinned->GetOwnerPanel())
558           Возвращает FReply::Handled().BeginDragDrop(SpawnPinDragEvent(OwnerGraphPanel.ToSharedRef(), PinArray))
561       Иначе
563         Возвращает FReply::Unhandled()
569   Возвращает FReply::Handled()
571 Иначе
573   Возвращает FReply::Unhandled()
```

<a id="sym-1039375"></a>

## SGraphPin::OnPinNameMouseDown

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 577 · function

```
FReply SGraphPin::OnPinNameMouseDown(const FGeometry & SenderGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 577–590

```
579 Объявляет — const float LocalX = SenderGeometry.AbsoluteToLocal( MouseEvent.GetScreenSpacePosition() ).X;
581 Если ((GetDirection() == EGPD_Input) || FMath::Abs( SenderGeometry.GetLocalSize().X - LocalX ) < 60.f )
584   Возвращает OnPinMouseDown(SenderGeometry, MouseEvent)
586 Иначе
588   Возвращает FReply::Unhandled()
```

<a id="sym-1039376"></a>

## SGraphPin::OnMouseMove

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 592 · function

```
FReply SGraphPin::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 592–600

```
594 Если (UEdGraphPin* GraphPin = GetPinObj())
596   Записывает в bIsMovingLinks значение MouseEvent.IsControlDown() && (GraphPin->LinkedTo.Num() > 0)
599 Возвращает FReply::Unhandled()
```

<a id="sym-1039377"></a>

## SGraphPin::GetPinCursor

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 602 · function

```
TOptional<EMouseCursor::Type> SGraphPin::GetPinCursor() const
```

AST · строки 602–621

```
604 Вызывает check(PinImage.IsValid())
606 Если (PinImage->IsHovered())
608   Если (bIsMovingLinks)
610     Возвращает EMouseCursor::GrabHandClosed
612   Иначе
614     Возвращает EMouseCursor::Crosshairs
617 Иначе
619   Возвращает EMouseCursor::Default
```

<a id="sym-1039378"></a>

## SGraphPin::SpawnPinDragEvent

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 623 · function

```
TSharedRef<FDragDropOperation> SGraphPin::SpawnPinDragEvent(const TSharedRef<SGraphPanel> & InGraphPanel,const TArray<TSharedRef<SGraphPin>> & InStartingPins)
```

AST · строки 623–636

```
625 Объявляет — FDragConnection::FDraggedPinTable PinHandles;
626 Вызывает PinHandles.Reserve(InStartingPins.Num())
630 Перебор — for (const TSharedRef<SGraphPin>& PinWidget : InStartingPins)
632   Вызывает PinHandles.Add(PinWidget->GetPinObj())
635 Возвращает FDragConnection::New(InGraphPanel, PinHandles)
```

<a id="sym-1039379"></a>

## SGraphPin::OnMouseButtonUp

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 646 · function

```
FReply SGraphPin::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 646–670

```
648 Если (MouseEvent.IsShiftDown())
651   Объявляет — TSharedPtr<SGraphPanel> OwnerPanelPtr = OwnerNodePtr.Pin()->GetOwnerPanel();
652   Вызывает check(OwnerPanelPtr.IsValid())
653   Если (OwnerPanelPtr->MarkedPin.IsValid())
656     Если (!OwnerPanelPtr->MarkedPin.HasSameObject(this))
658       Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("UnrealEd", "GraphEd_CreateConnection", "Create Pin Link") );
659       Вызывает TryHandlePinConnection(*OwnerPanelPtr->MarkedPin.Pin())
661     Вызывает OwnerPanelPtr->MarkedPin.Reset()
663   Иначе
665     Записывает в OwnerPanelPtr->MarkedPin значение SharedThis(this)
667   Возвращает FReply::Handled()
669 Возвращает FReply::Unhandled()
```

<a id="sym-1039380"></a>

## SGraphPin::OnMouseEnter

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 672 · function

```
void SGraphPin::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 672–739

```
674 Если (!IsHovered() && ensure(!bGraphDataInvalid) && GetIsConnectable())
676   Объявляет — UEdGraphPin* MyPin = GetPinObj();
677   Если (MyPin && !MyPin->IsPendingKill() && MyPin->GetOuter() && MyPin->GetOuter()->IsA(UEdGraphNode::StaticClass()))
679     Операция — struct FHoverPinHelper { FHoverPinHelper(TSharedPtr<SGraphPanel> Panel, TSet<FEdGraphPinReference>& PinSet) : PinSetOut(PinSet), TargetPanel(Panel) {} void SetHovered(UEdGraphPin* Pin) { bool bAlreadyAdded = false; PinSetOut.Add(Pin, &bAlreadyAdded); if (bAlreadyAdded) { return; } TargetPanel->AddPinToHoverSet(Pin); for (UEdGraphPin* LinkedPin : Pin->LinkedTo) { int32 InputPinIndex = -1; int32 OutputPinIndex = -1; UEdGraphNode* InKnot = LinkedPin->GetOwningNodeUnchecked(); if (InKnot != nullptr && InKnot->ShouldDrawNodeAsControlPointOnly(InputPinIndex, OutputPinIndex) == true && InputPinIndex >= 0 && OutputPinIndex >= 0) { SetHovered(InKnot); } } } private: void SetHovered(UEdGraphNode* KnotNode) { bool bAlreadyTraversed = false; IntermediateNodes.Add(KnotNode, &bAlreadyTraversed); if (!bAlreadyTraversed) { for (UEdGraphPin* KnotPin : KnotNode->Pins) { SetHovered(KnotPin); } } } private: TSet<UEdGraphNode*> IntermediateNodes; TSet<FEdGraphPinReference>& PinSetOut; TSharedPtr<SGraphPanel> TargetPanel; }
730     Объявляет — TSharedPtr<SGraphPanel> Panel = OwnerNodePtr.Pin()->GetOwnerPanel();
731     Если (Panel.IsValid())
733       Вызывает FHoverPinHelper(Panel, HoverPinSet).SetHovered(MyPin)
738 Вызывает SCompoundWidget::OnMouseEnter(MyGeometry, MouseEvent)
```

<a id="sym-1039381"></a>

## SGraphPin::OnMouseEnter::FHoverPinHelper::FHoverPinHelper

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 681 · function

```
SGraphPin::OnMouseEnter::FHoverPinHelper::FHoverPinHelper(TSharedPtr<SGraphPanel> Panel,TSet<FEdGraphPinReference> & PinSet)
```

AST · строки 681–683

```
682 Инициализирует — : PinSetOut(PinSet), TargetPanel(Panel)
683 Пустое тело функции.
```

<a id="sym-1039382"></a>

## SGraphPin::OnMouseEnter::FHoverPinHelper::SetHovered

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 685 · function

```
void SGraphPin::OnMouseEnter::FHoverPinHelper::SetHovered(UEdGraphPin * Pin)
```

AST · строки 685–706

```
687 Объявляет — bool bAlreadyAdded = false;
688 Вызывает PinSetOut.Add(Pin, &bAlreadyAdded)
689 Если (bAlreadyAdded)
691   Завершает вызов без значения
693 Вызывает TargetPanel->AddPinToHoverSet(Pin)
695 Перебор — for (UEdGraphPin* LinkedPin : Pin->LinkedTo)
697   Объявляет — int32 InputPinIndex = -1;
698   Объявляет — int32 OutputPinIndex = -1;
699   Объявляет — UEdGraphNode* InKnot = LinkedPin->GetOwningNodeUnchecked();
700   Если (InKnot != nullptr && InKnot->ShouldDrawNodeAsControlPointOnly(InputPinIndex, OutputPinIndex) == true && InputPinIndex >= 0 && OutputPinIndex >= 0)
703     Вызывает SetHovered(InKnot)
```

<a id="sym-1039383"></a>

## SGraphPin::OnMouseEnter::FHoverPinHelper::SetHovered

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 709 · function

```
void SGraphPin::OnMouseEnter::FHoverPinHelper::SetHovered(UEdGraphNode * KnotNode)
```

AST · строки 709–721

```
711 Объявляет — bool bAlreadyTraversed = false;
712 Вызывает IntermediateNodes.Add(KnotNode, &bAlreadyTraversed)
714 Если (!bAlreadyTraversed)
716   Перебор — for (UEdGraphPin* KnotPin : KnotNode->Pins)
718     Вызывает SetHovered(KnotPin)
```

<a id="sym-1039384"></a>

## SGraphPin::OnMouseLeave

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 741 · function

```
void SGraphPin::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 741–755

```
743 Объявляет — TSharedPtr<SGraphPanel> Panel = OwnerNodePtr.Pin()->GetOwnerPanel();
745 Перебор — for (const FEdGraphPinReference& WeakPin : HoverPinSet)
747   Если (UEdGraphPin* PinInNet = WeakPin.Get())
749     Вызывает Panel->RemovePinFromHoverSet(PinInNet)
752 Вызывает HoverPinSet.Empty()
754 Вызывает SCompoundWidget::OnMouseLeave(MouseEvent)
```

<a id="sym-1039385"></a>

## SGraphPin::OnDragEnter

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 757 · function

```
void SGraphPin::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 757–783

```
759 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
760 Если (!Operation.IsValid())
762   Завершает вызов без значения
766 Если (Operation->IsOfType<FGraphEditorDragDropAction>())
770   Если (!bGraphDataInvalid && GraphPinObj != NULL && !GraphPinObj->IsPendingKill() && GraphPinObj->GetOuter() != NULL && GraphPinObj->GetOuter()->IsA(UEdGraphNode::StaticClass()))
772     Если (GetIsConnectable())
775       Объявляет — TSharedPtr<FGraphEditorDragDropAction> DragConnectionOp = StaticCastSharedPtr<FGraphEditorDragDropAction>(Operation);
776       Вызывает DragConnectionOp->SetHoveredPin(GraphPinObj)
779       Вызывает SBorder::OnMouseEnter(MyGeometry, DragDropEvent)
```

<a id="sym-1039386"></a>

## SGraphPin::OnDragLeave

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 785 · function

```
void SGraphPin::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 785–808

```
787 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
788 Если (!Operation.IsValid())
790   Завершает вызов без значения
794 Если (Operation->IsOfType<FGraphEditorDragDropAction>() && GetIsConnectable())
797   Объявляет — TSharedPtr<FGraphEditorDragDropAction> DragConnectionOp = StaticCastSharedPtr<FGraphEditorDragDropAction>(Operation);
798   Вызывает DragConnectionOp->SetHoveredPin(nullptr)
800   Вызывает SBorder::OnMouseLeave(DragDropEvent)
803 Иначе
803   Если (Operation->IsOfType<FAssetDragDropOp>())
805     Объявляет — TSharedPtr<FAssetDragDropOp> AssetOp = StaticCastSharedPtr<FAssetDragDropOp>(Operation);
806     Вызывает AssetOp->ResetToDefaultToolTip()
```

<a id="sym-1039387"></a>

## SGraphPin::OnDragOver

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 810 · function

```
FReply SGraphPin::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 810–842

```
812 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
813 Если (!Operation.IsValid())
815   Возвращает FReply::Unhandled()
818 Если (Operation->IsOfType<FAssetDragDropOp>())
820   Объявляет — TSharedPtr<SGraphNode> NodeWidget = OwnerNodePtr.Pin();
821   Если (NodeWidget.IsValid())
823     Объявляет — UEdGraphNode* Node = NodeWidget->GetNodeObj();
824     Если (Node != NULL && Node->GetSchema() != NULL)
826       Объявляет — TSharedPtr<FAssetDragDropOp> AssetOp = StaticCastSharedPtr<FAssetDragDropOp>(Operation);
827       Объявляет — bool bOkIcon = false;
828       Объявляет — FString TooltipText;
829       Если (AssetOp->HasAssets())
831         Вызывает Node->GetSchema()->GetAssetsPinHoverMessage(AssetOp->GetAssets(), GraphPinObj, TooltipText, bOkIcon)
833       Объявляет — const FSlateBrush* TooltipIcon = bOkIcon ? FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK")) : FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"));
833       Операция — ;
834       Вызывает AssetOp->SetToolTip(FText::FromString(TooltipText), TooltipIcon)
836       Возвращает FReply::Handled()
841 Возвращает FReply::Unhandled()
```

<a id="sym-1039388"></a>

## SGraphPin::TryHandlePinConnection

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 844 · function

```
bool SGraphPin::TryHandlePinConnection(SGraphPin & OtherSPin)
```

AST · строки 844–855

```
846 Объявляет — UEdGraphPin* PinA = GetPinObj();
847 Объявляет — UEdGraphPin* PinB = OtherSPin.GetPinObj();
848 Если (PinA && PinB)
850   Объявляет — UEdGraph* MyGraphObj = PinA->GetOwningNode()->GetGraph();
851   Вызывает check(MyGraphObj)
852   Возвращает MyGraphObj->GetSchema()->TryCreateConnection(PinA, PinB)
854 Возвращает false
```

<a id="sym-1039389"></a>

## SGraphPin::OnDrop

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 857 · function

```
FReply SGraphPin::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 857–925

```
859 Объявляет — TSharedPtr<SGraphNode> NodeWidget = OwnerNodePtr.Pin();
860 Объявляет — bool bReadOnly = NodeWidget.IsValid() ? !NodeWidget->IsNodeEditable() : false;
862 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
863 Если (!Operation.IsValid() || bReadOnly)
865   Возвращает FReply::Unhandled()
869 Если (Operation->IsOfType<FGraphEditorDragDropAction>() && GetIsConnectable())
871   Объявляет — TSharedPtr<FGraphEditorDragDropAction> DragConnectionOp = StaticCastSharedPtr<FGraphEditorDragDropAction>(Operation);
873   Объявляет — FVector2f NodeAddPosition = FVector2f::ZeroVector;
874   Объявляет — TSharedPtr<SGraphNode> OwnerNode = OwnerNodePtr.Pin();
875   Если (OwnerNode.IsValid())
877     Записывает в NodeAddPosition значение OwnerNode->GetPosition2f() + MyGeometry.Position
880     Объявляет — const float FixedOffset = 200.0f;
883     Обновляет NodeAddPosition.Y операцией += с MyGeometry.Size.Y
886     Если (MyGeometry.Position == FVector2f::ZeroVector)
888       Объявляет — FVector2f PinOffsetPosition = MyGeometry.AbsolutePosition - NodeWidget->GetTickSpaceGeometry().AbsolutePosition;
889       Записывает в NodeAddPosition значение OwnerNode->GetPosition2f() + PinOffsetPosition
892     Если (GetDirection() == EEdGraphPinDirection::EGPD_Input)
897       Обновляет NodeAddPosition.X операцией -= с FixedOffset
899     Иначе
902       Обновляет NodeAddPosition.X операцией += с MyGeometry.Size.X + FixedOffset
907   Возвращает DragConnectionOp->DroppedOnPin(DragDropEvent.GetScreenSpacePosition(), NodeAddPosition)
910 Иначе
910   Если (Operation->IsOfType<FAssetDragDropOp>() && NodeWidget.IsValid())
912     Объявляет — UEdGraphNode* Node = NodeWidget->GetNodeObj();
913     Если (Node != NULL && Node->GetSchema() != NULL)
915       Объявляет — TSharedPtr<FAssetDragDropOp> AssetOp = StaticCastSharedPtr<FAssetDragDropOp>(Operation);
916       Если (AssetOp->HasAssets())
918         Вызывает Node->GetSchema()->DroppedAssetsOnPin(AssetOp->GetAssets(), NodeWidget->GetPosition2f() + MyGeometry.Position, GraphPinObj)
921     Возвращает FReply::Handled()
924 Возвращает FReply::Unhandled()
```

<a id="sym-1039390"></a>

## SGraphPin::Tick

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 927 · function

```
void SGraphPin::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 927–948

```
929 Записывает в CachedNodeOffset значение AllottedGeometry.AbsolutePosition / AllottedGeometry.Scale - UE::Slate::CastToVector2f(OwnerNodePtr.Pin()->GetUnscaledPosition())
930 Обновляет CachedNodeOffset.Y операцией += с AllottedGeometry.Size.Y * 0.5f
932 Если (!ValueInspectorTooltip.IsValid() && IsHovered() && FKismetDebugUtilities::CanInspectPinValue(GetPinObj()))
934   Записывает в ValueInspectorTooltip значение FPinValueInspectorTooltip::SummonTooltip(GetPinObj())
935   Объявляет — TSharedPtr<FPinValueInspectorTooltip> ValueTooltip = ValueInspectorTooltip.Pin();
937   Если (ValueTooltip.IsValid())
939     Объявляет — FVector2f TooltipLocation;
940     Вызывает GetInteractiveTooltipLocation(TooltipLocation)
941     Вызывает ValueTooltip->MoveTooltip(TooltipLocation)
944 Иначе
944   Если (ValueInspectorTooltip.IsValid() && ((!IsHovered()) || !FKismetDebugUtilities::CanInspectPinValue(GetPinObj())))
946     Вызывает ValueInspectorTooltip.Pin()->TryDismissTooltip()
```

<a id="sym-1039391"></a>

## SGraphPin::GetPinObj

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 950 · function

```
UEdGraphPin * SGraphPin::GetPinObj() const
```

AST · строки 950–960

```
952 Вызывает ensureMsgf(!bGraphDataInvalid, TEXT("The Graph Pin Object has been invalidated. Someone is keeping a hard ref on the SGraphPin (%s). See InvalidateGraphData for more info"), *ToString())
954 Если (bGraphDataInvalid || (GraphPinObj && GraphPinObj->bWasTrashed))
956   Возвращает nullptr
959 Возвращает GraphPinObj
```

<a id="sym-1039392"></a>

## SGraphPin::SetOwner

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 963 · function

```
void SGraphPin::SetOwner(const TSharedRef<SGraphNode> OwnerNode)
```

AST · строки 963–967

```
965 Вызывает check( !OwnerNodePtr.IsValid() )
966 Записывает в OwnerNodePtr значение OwnerNode
```

<a id="sym-1039393"></a>

## SGraphPin::SetPinObj

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 969 · function

```
void SGraphPin::SetPinObj(UEdGraphPin * PinObj)
```

Выполняет присваивание GraphPinObj из PinObj. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 969–972

```
971 Записывает в GraphPinObj значение PinObj
```

<a id="sym-1039394"></a>

## SGraphPin::IsPinVisibleAsAdvanced

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 974 · function

```
EVisibility SGraphPin::IsPinVisibleAsAdvanced() const
```

AST · строки 974–990

```
976 Объявляет — bool bHideAdvancedPin = false;
977 Объявляет — const TSharedPtr<SGraphNode> NodeWidget = OwnerNodePtr.Pin();
978 Если (NodeWidget.IsValid())
980   Если (const UEdGraphNode* Node = NodeWidget->GetNodeObj())
982     Записывает в bHideAdvancedPin значение (ENodeAdvancedPins::Hidden == Node->AdvancedPinDisplay)
986 Объявляет — UEdGraphPin* GraphPin = GetPinObj();
987 Объявляет — const bool bIsAdvancedPin = GraphPin && !GraphPin->IsPendingKill() && GraphPin->bAdvancedView;
988 Объявляет — const bool bCanBeHidden = !IsConnected();
989 Возвращает (bIsAdvancedPin && bHideAdvancedPin && bCanBeHidden) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1039395"></a>

## SGraphPin::GetNodeOffset

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 992 · function

```
UE::Slate::FDeprecateVector2DResult SGraphPin::GetNodeOffset() const
```

AST · строки 992–995

```
994 Возвращает CachedNodeOffset
```

<a id="sym-1039396"></a>

## SGraphPin::GetPinLabel

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 997 · function

```
FText SGraphPin::GetPinLabel() const
```

AST · строки 997–1008

```
999 Объявляет — UEdGraphPin* GraphPin = GetPinObj();
1000 Если (GraphPin && !GraphPin->IsPendingKill())
1002   Если (UEdGraphNode* GraphNode = GraphPin->GetOwningNodeUnchecked())
1004     Возвращает GraphNode->GetPinDisplayName(GraphPin)
1007 Возвращает FText::GetEmpty()
```

<a id="sym-1039397"></a>

## SGraphPin::GetDirection

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1011 · function

```
EEdGraphPinDirection SGraphPin::GetDirection() const
```

AST · строки 1011–1015

```
1013 Объявляет — UEdGraphPin* GraphPin = GetPinObj();
1014 Возвращает GraphPin ? static_cast<EEdGraphPinDirection>(GraphPinObj->Direction) : EEdGraphPinDirection::EGPD_MAX
```

<a id="sym-1039398"></a>

## SGraphPin::IsArray

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1017 · function

```
bool SGraphPin::IsArray() const
```

AST · строки 1017–1021

```
1019 Объявляет — UEdGraphPin* GraphPin = GetPinObj();
1020 Возвращает GraphPin ? GraphPin->PinType.IsArray() : false
```

<a id="sym-1039399"></a>

## SGraphPin::IsSet

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1023 · function

```
bool SGraphPin::IsSet() const
```

AST · строки 1023–1027

```
1025 Объявляет — UEdGraphPin* GraphPin = GetPinObj();
1026 Возвращает GraphPin ? GraphPinObj->PinType.IsSet() : false
```

<a id="sym-1039400"></a>

## SGraphPin::IsMap

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1029 · function

```
bool SGraphPin::IsMap() const
```

AST · строки 1029–1033

```
1031 Объявляет — UEdGraphPin* GraphPin = GetPinObj();
1032 Возвращает GraphPin ? GraphPin->PinType.IsMap() : false
```

<a id="sym-1039401"></a>

## SGraphPin::IsByMutableRef

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1035 · function

```
bool SGraphPin::IsByMutableRef() const
```

AST · строки 1035–1039

```
1037 Объявляет — UEdGraphPin* GraphPin = GetPinObj();
1038 Возвращает GraphPin ? (GraphPin->PinType.bIsReference && !GraphPin->PinType.bIsConst) : false
```

<a id="sym-1039402"></a>

## SGraphPin::IsDelegate

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1041 · function

```
bool SGraphPin::IsDelegate() const
```

AST · строки 1041–1046

```
1043 Объявляет — UEdGraphPin* GraphPin = GetPinObj();
1044 Объявляет — const UEdGraphSchema* Schema = GraphPin ? GraphPin->GetSchema() : nullptr;
1045 Возвращает Schema && Schema->IsDelegateCategory(GraphPin->PinType.PinCategory)
```

<a id="sym-1039403"></a>

## SGraphPin::IsConnected

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1049 · function

```
bool SGraphPin::IsConnected() const
```

AST · строки 1049–1053

```
1051 Объявляет — UEdGraphPin* GraphPin = GetPinObj();
1052 Возвращает GraphPin? GraphPin->LinkedTo.Num() > 0 : false
```

<a id="sym-1039404"></a>

## SGraphPin::AreConnectionsFaded

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1055 · function

```
bool SGraphPin::AreConnectionsFaded() const
```

AST · строки 1055–1058

```
1057 Возвращает bFadeConnections
```

<a id="sym-1039405"></a>

## SGraphPin::GetPinIcon

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1061 · function

```
const FSlateBrush * SGraphPin::GetPinIcon() const
```

AST · строки 1061–1145

```
1063 Объявляет — UEdGraphPin* GraphPin = GetPinObj();
1064 Если (!GraphPin || GraphPin->IsPendingKill() || !GraphPin->GetOwningNodeUnchecked())
1066   Возвращает CachedImg_Pin_Disconnected
1069 Если (Custom_Brush_Connected && Custom_Brush_Disconnected)
1071   Если (IsConnected())
1073     Возвращает Custom_Brush_Connected
1075   Иначе
1077     Возвращает Custom_Brush_Disconnected
1081 Если (IsArray())
1083   Если (IsConnected())
1085     Возвращает CachedImg_ArrayPin_Connected
1087   Иначе
1089     Возвращает CachedImg_ArrayPin_Disconnected
1092 Иначе
1092   Если (IsDelegate())
1094     Если (IsConnected())
1096       Возвращает CachedImg_DelegatePin_Connected
1098     Иначе
1100       Возвращает CachedImg_DelegatePin_Disconnected
1103   Иначе
1103     Если (GraphPin->bDisplayAsMutableRef || IsByMutableRef())
1105       Если (IsConnected())
1107         Возвращает CachedImg_RefPin_Connected
1109       Иначе
1111         Возвращает CachedImg_RefPin_Disconnected
1115     Иначе
1115       Если (IsSet())
1117         Возвращает CachedImg_SetPin
1119       Иначе
1119         Если (IsMap())
1121           Возвращает CachedImg_MapPinKey
1123         Иначе
1123           Если (GraphPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Struct && ((GraphPin->PinType.PinSubCategoryObject == FPoseLink::StaticStruct()) || (GraphPin->PinType.PinSubCategoryObject == FComponentSpacePoseLink::StaticStruct())))
1125             Если (IsConnected())
1127               Возвращает CachedImg_PosePin_Connected
1129             Иначе
1131               Возвращает CachedImg_PosePin_Disconnected
1134           Иначе
1136             Если (IsConnected())
1138               Возвращает CachedImg_Pin_Connected
1140             Иначе
1142               Возвращает CachedImg_Pin_Disconnected
```

<a id="sym-1039406"></a>

## SGraphPin::GetSecondaryPinIcon

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1147 · function

```
const FSlateBrush * SGraphPin::GetSecondaryPinIcon() const
```

AST · строки 1147–1155

```
1149 Объявляет — UEdGraphPin* GraphPin = GetPinObj();
1150 Если ( GraphPin && !GraphPin->IsPendingKill() && GraphPin->PinType.IsMap() )
1152   Возвращает CachedImg_MapPinValue
1154 Возвращает nullptr
```

<a id="sym-1039407"></a>

## SGraphPin::GetPinBorder

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1157 · function

```
const FSlateBrush * SGraphPin::GetPinBorder() const
```

AST · строки 1157–1179

```
1159 Объявляет — bool bIsMarkedPin = false;
1160 Объявляет — const TSharedPtr<SGraphNode> OwnerNode = OwnerNodePtr.Pin();
1161 Если (OwnerNode.IsValid())
1163   Объявляет — const TSharedPtr<SGraphPanel> OwnerPanelPtr = OwnerNodePtr.Pin()->GetOwnerPanel();
1164   Если (OwnerPanelPtr.IsValid())
1166     Если (OwnerPanelPtr->MarkedPin.IsValid())
1168       Записывает в bIsMarkedPin значение (OwnerPanelPtr->MarkedPin.Pin() == SharedThis(this))
1172   Объявляет — TOptional<const FSlateBrush*> OptionalPinBorder = OwnerNode->GetPinBorder(this);
1173   Если (OptionalPinBorder.IsSet())
1175     Возвращает OptionalPinBorder.GetValue()
1178 Возвращает (IsHovered() || bIsMarkedPin || bIsDiffHighlighted || bOnlyShowDefaultValue) ? CachedImg_Pin_BackgroundHovered : CachedImg_Pin_Background
```

<a id="sym-1039408"></a>

## SGraphPin::GetPinColor

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1182 · function

```
FSlateColor SGraphPin::GetPinColor() const
```

AST · строки 1182–1207

```
1184 Объявляет — UEdGraphPin* GraphPin = GetPinObj();
1185 Если (GraphPin && !GraphPin->IsPendingKill())
1187   Если (bIsDiffHighlighted)
1189     Возвращает FSlateColor(FLinearColor(0.9f, 0.2f, 0.15f))
1191   Если (GraphPin->bOrphanedPin)
1193     Возвращает FSlateColor(FLinearColor::Red)
1195   Если (const UEdGraphSchema* Schema = GraphPin->GetSchema())
1197     Если (!GetPinObj()->GetOwningNode()->IsNodeEnabled() || GetPinObj()->GetOwningNode()->IsDisplayAsDisabledForced() || !IsEditingEnabled() || GetPinObj()->GetOwningNode()->IsNodeUnrelated())
1199       Возвращает Schema->GetPinColor(GraphPin) * FLinearColor(1.0f, 1.0f, 1.0f, 0.5f)
1202     Возвращает Schema->GetPinColor(GraphPin) * PinColorModifier
1206 Возвращает FLinearColor::White
```

<a id="sym-1039409"></a>

## SGraphPin::GetHighlightColor

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1209 · function

```
FSlateColor SGraphPin::GetHighlightColor() const
```

AST · строки 1209–1227

```
1211 Если (PinDiffColor.IsSet())
1213   Возвращает PinDiffColor.GetValue()
1216 Объявляет — const TSharedPtr<SGraphNode> OwnerNode = OwnerNodePtr.Pin();
1217 Если (OwnerNode.IsValid())
1219   Объявляет — TOptional<FSlateColor> OptionalHighlightColor = OwnerNode->GetHighlightColor(this);
1220   Если (OptionalHighlightColor.IsSet())
1222     Возвращает OptionalHighlightColor.GetValue()
1226 Возвращает GetPinColor()
```

<a id="sym-1039410"></a>

## SGraphPin::GetPinDiffColor

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1229 · function

```
FSlateColor SGraphPin::GetPinDiffColor() const
```

AST · строки 1229–1236

```
1231 Если (PinDiffColor.IsSet())
1233   Возвращает PinDiffColor.GetValue()
1235 Возвращает FLinearColor(0.f,0.f,0.f,0.f)
```

<a id="sym-1039411"></a>

## SGraphPin::GetSecondaryPinColor

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1238 · function

```
FSlateColor SGraphPin::GetSecondaryPinColor() const
```

AST · строки 1238–1251

```
1240 Если (UEdGraphPin* GraphPin = GetPinObj())
1242   Если (!GraphPin->IsPendingKill())
1244     Если (const UEdGraphSchema_K2* Schema = Cast<UEdGraphSchema_K2>(GraphPin->GetSchema()))
1246       Возвращает Schema->GetSecondaryPinTypeColor(GraphPin->PinType)
1250 Возвращает FLinearColor::White
```

<a id="sym-1039412"></a>

## SGraphPin::GetPinTextColor

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1253 · function

```
FSlateColor SGraphPin::GetPinTextColor() const
```

AST · строки 1253–1289

```
1255 Объявляет — const TSharedPtr<SGraphNode> OwnerNode = OwnerNodePtr.Pin();
1256 Если (OwnerNode.IsValid())
1258   Объявляет — TOptional<FSlateColor> OptionalPinTextColor = OwnerNode->GetPinTextColor(this);
1259   Если (OptionalPinTextColor.IsSet())
1261     Возвращает OptionalPinTextColor.GetValue()
1265 Объявляет — UEdGraphPin* GraphPin = GetPinObj();
1267 Если (UEdGraphNode* GraphNode = GraphPin ? GraphPin->GetOwningNodeUnchecked() : nullptr)
1269   Объявляет — const bool bDisabled = (!GraphNode->IsNodeEnabled() || GraphNode->IsDisplayAsDisabledForced() || !IsEditingEnabled() || GraphNode->IsNodeUnrelated());
1270   Если (GraphPin->bOrphanedPin)
1272     Объявляет — FLinearColor PinColor = FLinearColor::Red;
1273     Если (bDisabled)
1275       Записывает в PinColor.A значение .25f
1277     Возвращает PinColor
1279   Иначе
1279     Если (bDisabled)
1281       Возвращает FLinearColor(1.0f, 1.0f, 1.0f, 0.5f)
1283   Если (bUsePinColorForText)
1285     Возвращает GetPinColor()
1288 Возвращает FLinearColor::White
```

<a id="sym-1039413"></a>

## SGraphPin::GetPinStatusIcon

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1292 · function

```
const FSlateBrush * SGraphPin::GetPinStatusIcon() const
```

AST · строки 1292–1311

```
1294 Объявляет — UEdGraphPin* GraphPin = GetPinObj();
1295 Если (GraphPin && !GraphPin->IsPendingKill())
1297   Объявляет — UEdGraphPin* WatchedPin = ((GraphPin->Direction == EGPD_Input) && (GraphPin->LinkedTo.Num() > 0)) ? GraphPin->LinkedTo[0] : GraphPin;
1299   Если (UEdGraphNode* GraphNode = WatchedPin->GetOwningNodeUnchecked())
1301     Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNodeChecked(GraphNode);
1303     Если (FKismetDebugUtilities::DoesPinHaveWatches(Blueprint, WatchedPin))
1305       Возвращает FAppStyle::GetBrush(TEXT("Graph.WatchedPinIcon_Pinned"))
1310 Возвращает nullptr
```

<a id="sym-1039414"></a>

## SGraphPin::GetPinStatusIconVisibility

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1313 · function

```
EVisibility SGraphPin::GetPinStatusIconVisibility() const
```

AST · строки 1313–1331

```
1315 Объявляет — UEdGraphPin* GraphPin = GetPinObj();
1316 Если (GraphPin == nullptr || GraphPinObj->IsPendingKill())
1318   Возвращает EVisibility::Collapsed
1321 Объявляет — UEdGraphNode* GraphNode = GraphPin->GetOwningNode();
1322 Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNode(GraphNode);
1323 Если (!Blueprint)
1325   Возвращает EVisibility::Collapsed
1328 Объявляет — UEdGraphPin const* WatchedPin = ((GraphPin->Direction == EGPD_Input) && (GraphPin->LinkedTo.Num() > 0)) ? GraphPin->LinkedTo[0] : GraphPin;
1330 Возвращает FKismetDebugUtilities::DoesPinHaveWatches(Blueprint, WatchedPin) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1039415"></a>

## SGraphPin::ClickedOnPinStatusIcon

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1333 · function

```
FReply SGraphPin::ClickedOnPinStatusIcon()
```

AST · строки 1333–1347

```
1335 Объявляет — UEdGraphPin* GraphPin = GetPinObj();
1336 Если (GraphPin == nullptr || GraphPinObj->IsPendingKill())
1338   Возвращает FReply::Handled()
1341 Объявляет — UEdGraphPin* WatchedPin = ((GraphPin->Direction == EGPD_Input) && (GraphPin->LinkedTo.Num() > 0)) ? GraphPin->LinkedTo[0] : GraphPin;
1343 Объявляет — UEdGraphSchema const* Schema = GraphPin->GetSchema();
1344 Вызывает Schema->ClearPinWatch(WatchedPin)
1346 Возвращает FReply::Handled()
```

<a id="sym-1039416"></a>

## SGraphPin::GetDefaultValueVisibility

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1349 · function

```
EVisibility SGraphPin::GetDefaultValueVisibility() const
```

AST · строки 1349–1380

```
1352 Если (bOnlyShowDefaultValue)
1354   Возвращает EVisibility::Visible
1358 Объявляет — UEdGraphPin* GraphPin = GetPinObj();
1359 Объявляет — const UEdGraphSchema* Schema = (GraphPin && !GraphPin->IsPendingKill()) ? GraphPin->GetSchema() : nullptr;
1360 Если (Schema == nullptr || Schema->ShouldHidePinDefaultValue(GraphPin))
1362   Возвращает EVisibility::Collapsed
1365 Если (GraphPin->bNotConnectable && !GraphPin->bOrphanedPin)
1368   Возвращает EVisibility::Visible
1371 Если (GraphPin->Direction == EGPD_Output)
1374   Возвращает EVisibility::Collapsed
1376 Иначе
1378   Возвращает IsConnected() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1039417"></a>

## SGraphPin::SetShowLabel

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1382 · function

```
void SGraphPin::SetShowLabel(bool bNewShowLabel)
```

Выполняет присваивание bShowLabel из bNewShowLabel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1382–1385

```
1384 Записывает в bShowLabel значение bNewShowLabel
```

<a id="sym-1039418"></a>

## SGraphPin::SetOnlyShowDefaultValue

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1387 · function

```
void SGraphPin::SetOnlyShowDefaultValue(bool bNewOnlyShowDefaultValue)
```

Выполняет присваивание bOnlyShowDefaultValue из bNewOnlyShowDefaultValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1387–1390

```
1389 Записывает в bOnlyShowDefaultValue значение bNewOnlyShowDefaultValue
```

<a id="sym-1039419"></a>

## SGraphPin::GetToolTip

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1392 · function

```
TSharedPtr<IToolTip> SGraphPin::GetToolTip()
```

AST · строки 1392–1402

```
1395 Объявляет — const UEdGraphPin* GraphPin = GetPinObj();
1396 Если (GraphPin && FKismetDebugUtilities::CanInspectPinValue(GraphPin))
1398   Возвращает nullptr
1401 Возвращает SBorder::GetToolTip()
```

<a id="sym-1039420"></a>

## SGraphPin::GetTooltipText

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1404 · function

```
FText SGraphPin::GetTooltipText() const
```

AST · строки 1404–1426

```
1406 Если (bGraphDataInvalid)
1408   Возвращает FText()
1411 Объявляет — FText HoverText = FText::GetEmpty();
1413 Объявляет — UEdGraphPin* GraphPin = GetPinObj();
1414 Объявляет — UEdGraphNode* GraphNode = (GraphPin && !GraphPin->IsPendingKill()) ? GraphPin->GetOwningNodeUnchecked() : nullptr;
1415 Если (GraphNode != nullptr)
1417   Объявляет — FString HoverStr;
1418   Вызывает GraphNode->GetPinHoverText(*GraphPin, /*out*/HoverStr)
1419   Если (!HoverStr.IsEmpty())
1421     Записывает в HoverText значение FText::FromString(HoverStr)
1425 Возвращает HoverText
```

<a id="sym-1039421"></a>

## SGraphPin::GetInteractiveTooltipLocation

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1428 · function

```
void SGraphPin::GetInteractiveTooltipLocation(FVector2D & InOutDesiredLocation) const
```

AST · строки 1428–1471

```
1430 Объявляет — FVector2f OutDesiredLocation = UE::Slate::CastToVector2f(InOutDesiredLocation);
1431 Объявляет — TSharedPtr<SGraphNode> OwnerNode = OwnerNodePtr.Pin();
1432 Если (OwnerNode.IsValid())
1434   Объявляет — TSharedPtr<SGraphPanel> GraphPanel = OwnerNode->GetOwnerPanel();
1435   Если (GraphPanel.IsValid())
1438     Записывает в OutDesiredLocation значение OwnerNode->GetPosition2f() + CachedNodeOffset
1441     Обновляет OutDesiredLocation.X операцией += с GetTickSpaceGeometry().Size.X
1444     Объявляет — TSharedPtr<FPinValueInspectorTooltip> Inspector = ValueInspectorTooltip.Pin();
1445     Если (Inspector.IsValid() && Inspector->ValueInspectorWidget.IsValid())
1448       Объявляет — static const float VerticalOffsetWithSearchFilter = 41.0f;
1449       Объявляет — static const float VerticalOffsetWithoutSearchFilter = 19.0f;
1451       Если (Inspector->ValueInspectorWidget->ShouldShowSearchFilter())
1453         Обновляет OutDesiredLocation.Y операцией -= с VerticalOffsetWithSearchFilter
1455       Иначе
1457         Обновляет OutDesiredLocation.Y операцией -= с VerticalOffsetWithoutSearchFilter
1462     Обновляет OutDesiredLocation операцией -= с GraphPanel->GetViewOffset()
1463     Обновляет OutDesiredLocation операцией *= с GraphPanel->GetZoomAmount()
1466     Записывает в OutDesiredLocation значение GraphPanel->GetTickSpaceGeometry().LocalToAbsolute(OutDesiredLocation)
1470 Записывает в InOutDesiredLocation значение FVector2D(OutDesiredLocation)
```

<a id="sym-1039422"></a>

## SGraphPin::GetInteractiveTooltipLocation

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1473 · function

```
void SGraphPin::GetInteractiveTooltipLocation(FVector2f & InOutDesiredLocation) const
```

AST с фрагментами · строки 1473–1480

```
1475 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FVector2D TempVector2f = FVector2D(InOutDesiredLocation);
1477 Вызывает GetInteractiveTooltipLocation(TempVector2f)
1478 Записывает в InOutDesiredLocation значение UE::Slate::CastToVector2f(TempVector2f)
1479 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1039423"></a>

## SGraphPin::IsEditingEnabled

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1482 · function

```
bool SGraphPin::IsEditingEnabled() const
```

AST · строки 1482–1489

```
1484 Если (OwnerNodePtr.IsValid())
1486   Возвращает OwnerNodePtr.Pin()->IsNodeEditable() && IsEditable.Get()
1488 Возвращает IsEditable.Get()
```

<a id="sym-1039424"></a>

## SGraphPin::UseLowDetailPinNames

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1491 · function

```
bool SGraphPin::UseLowDetailPinNames() const
```

AST · строки 1491–1507

```
1493 Объявляет — SGraphNode* MyOwnerNode = OwnerNodePtr.Pin().Get();
1494 Если (MyOwnerNode)
1496   Если (MyOwnerNode->UseLowDetailPinNames())
1498     Возвращает true
1501   Если (MyOwnerNode->GetOwnerPanel().IsValid())
1503     Возвращает MyOwnerNode->GetOwnerPanel()->GetCurrentLOD() <= EGraphRenderingLOD::LowDetail
1506 Возвращает false
```

<a id="sym-1039425"></a>

## SGraphPin::OnGetActiveDetailSlotContent

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1509 · function

```
TSharedRef<SWidget> SGraphPin::OnGetActiveDetailSlotContent(bool bChangedToHighDetail) const
```

AST · строки 1509–1538

```
1511 Если (PinImage)
1514   Вызывает PinImage->ConditionallyDetatchParentWidget(PinImage->GetParentWidget().Get())
1516   Если (bChangedToHighDetail)
1518     Если (const TSharedPtr<SHorizontalBox> RowWidget = FullPinHorizontalRowWidget.Pin())
1520       Цикл — for (int32 i = 0; i < RowWidget->GetChildren()->NumSlot(); ++i)
1522         Если (&RowWidget->GetSlot(i) == PinImageHighDetailSlot)
1524           Вызывает RowWidget->GetSlot(i).AttachWidget(PinImage.ToSharedRef())
1525           Выходит из ближайшего цикла или switch — break;
1528       Возвращает RowWidget.ToSharedRef()
1531   Иначе
1533     Возвращает PinImage.ToSharedRef()
1537 Возвращает SNullWidget::NullWidget
```

<a id="sym-1039426"></a>

## SGraphPin::GetPinVisiblity

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1540 · function

```
EVisibility SGraphPin::GetPinVisiblity() const
```

AST · строки 1540–1548

```
1543 Если (UseLowDetailPinNames())
1545   Возвращает EVisibility::HitTestInvisible
1547 Возвращает EVisibility::Visible
```

<a id="sym-1039427"></a>

## SGraphPin::GetPinImageWidget

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1550 · function

```
TSharedPtr<SWidget> SGraphPin::GetPinImageWidget() const
```

AST · строки 1550–1553

```
1552 Возвращает PinImage
```

<a id="sym-1039428"></a>

## SGraphPin::SetPinImageWidget

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1555 · function

```
void SGraphPin::SetPinImageWidget(TSharedRef<SWidget> NewWidget)
```

Выполняет присваивание PinImage из NewWidget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1555–1558

```
1557 Записывает в PinImage значение NewWidget
```

<a id="sym-1039429"></a>

## SGraphPin::SetCustomPinIcon

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1560 · function

```
void SGraphPin::SetCustomPinIcon(const FSlateBrush * InConnectedBrush,const FSlateBrush * InDisconnectedBrush)
```

AST · строки 1560–1564

```
1562 Записывает в Custom_Brush_Connected значение InConnectedBrush
1563 Записывает в Custom_Brush_Disconnected значение InDisconnectedBrush
```

<a id="sym-1039430"></a>

## SGraphPin::HasInteractiveTooltip

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1566 · function

```
bool SGraphPin::HasInteractiveTooltip() const
```

Возвращает результат ValueInspectorTooltip.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1566–1569

```
1568 Возвращает ValueInspectorTooltip.IsValid()
```

<a id="sym-1039431"></a>

## SGraphPin::SnapSGraphNode

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1571 · function

```
bool SGraphPin::SnapSGraphNode(TSharedRef<SGraphNode> Node)
```

AST · строки 1571–1588

```
1573 Если (!SnappedDataNodeContainer)
1575   Объявляет — const bool bIsInput = (GetDirection() == EGPD_Input);
1576   Операция — LabelAndValue->AddSlot() .Padding(bIsInput ? FMargin(5.f, 0.0f, 0.0f, 0.0f) : FMargin(0.0f, 0.0f, 5.f, 0.0f)) .VAlign(VAlign_Center) [ SAssignNew(SnappedDataNodeContainer, SBox) .Padding(0.0f) ]
1585 Вызывает SnappedDataNodeContainer->SetContent(Node)
1586 Записывает в SnappedNode значение Node
1587 Возвращает true
```

<a id="sym-1039432"></a>

## SGraphPin::ClearSnappedSGraphNode

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1590 · function

```
void SGraphPin::ClearSnappedSGraphNode()
```

AST · строки 1590–1597

```
1592 Если (SnappedDataNodeContainer)
1594   Вызывает SnappedDataNodeContainer->SetContent(SNullWidget::NullWidget)
1596 Вызывает SnappedNode.Reset()
```

<a id="sym-1039433"></a>

## SGraphPin::IsSnapped

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1599 · function

```
bool SGraphPin::IsSnapped() const
```

AST · строки 1599–1612

```
1601 Если (!bIsSnappingEnabled)
1603   Возвращает false
1606 Объявляет — UEdGraphPin* GraphPin = GetPinObj();
1607 Если (!GraphPin)
1609   Возвращает false
1611 Возвращает GraphPin->IsSnapped()
```

<a id="sym-1039434"></a>

## SGraphPin::GetSnappedChildForPosition

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1614 · function

```
TSharedPtr<SGraphNode> SGraphPin::GetSnappedChildForPosition(const FGeometry & MyGeometry,const FVector2f & Position,FVector2f & OutPositionInNode) const
```

AST · строки 1614–1639

```
1616 Объявляет — TSet< TSharedRef<SWidget> > ValueWidgets;
1617 Объявляет — TSharedPtr<SGraphNode> SnappedNodePinned = SnappedNode.Pin();
1618 Если (!SnappedNodePinned)
1620   Возвращает nullptr
1622 Вызывает ValueWidgets.Add(SnappedNodePinned.ToSharedRef())
1623 Объявляет — TMap<TSharedRef<SWidget>, FArrangedWidget> Result;
1624 Вызывает FindChildGeometries(MyGeometry, ValueWidgets, Result)
1625 Если ( Result.Num() > 0 )
1627   Объявляет — FArrangedChildren ArrangedPins(EVisibility::Visible);
1628   Вызывает Result.GenerateValueArray( ArrangedPins.GetInternalArray() )
1629   Объявляет — int32 HoveredPinIndex = SWidget::FindChildUnderPosition( ArrangedPins, Position );
1630   Если ( HoveredPinIndex != INDEX_NONE )
1632     Объявляет — TSharedPtr<SGraphNode> HoveredNode = StaticCastSharedRef<SGraphNode>( ArrangedPins[HoveredPinIndex].Widget);
1634     Записывает в OutPositionInNode значение ArrangedPins[HoveredPinIndex].Geometry.AbsoluteToLocal(Position)
1635     Возвращает HoveredNode->GetSnappedChildForPosition(ArrangedPins[HoveredPinIndex].Geometry, Position, OutPositionInNode)
1638 Возвращает nullptr
```

<a id="sym-1039435"></a>

## SGraphPin::GetArrangedSnappedChildNode

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1641 · function

```
TOptional<FArrangedWidget> SGraphPin::GetArrangedSnappedChildNode(const FGeometry & MyGeometry) const
```

AST · строки 1641–1662

```
1643 Объявляет — TSharedPtr<SGraphNode> SnappedNodePinned = SnappedNode.Pin();
1644 Если (!SnappedNodePinned)
1646   Возвращает {}
1649 Объявляет — TSet< TSharedRef<SWidget> > ValueWidgets;
1650 Вызывает ValueWidgets.Add(SnappedNodePinned.ToSharedRef())
1651 Объявляет — TMap<TSharedRef<SWidget>, FArrangedWidget> Result;
1652 Вызывает FindChildGeometries(MyGeometry, ValueWidgets, Result)
1653 Если (Result.Num() == 0)
1656   Возвращает {}
1658 Вызывает check(Result.Num() == 1)
1659 Объявляет — FArrangedChildren ArrangedChildNodes(EVisibility::Visible);
1660 Вызывает Result.GenerateValueArray( ArrangedChildNodes.GetInternalArray() )
1661 Возвращает ArrangedChildNodes[0]
```

<a id="sym-1039436"></a>

## SGraphPin::GetSnappedNode

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1664 · function

```
TSharedPtr<SGraphNode> SGraphPin::GetSnappedNode() const
```

Возвращает результат SnappedNode.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1664–1667

```
1666 Возвращает SnappedNode.Pin()
```

<a id="sym-1039437"></a>

## SGraphPin::GetIsConnectable

Source/Editor/GraphEditor/Private/SGraphPin.cpp, строка 1669 · function

```
bool SGraphPin::GetIsConnectable() const
```

AST · строки 1669–1673

```
1671 Объявляет — UEdGraphPin* GraphPin = GetPinObj();
1672 Возвращает GraphPin ? !GraphPin->bNotConnectable : false
```

<a id="sym-1039438"></a>

## SGraphPreviewer::RefreshGraphTimer

Source/Editor/GraphEditor/Private/SGraphPreviewer.cpp, строка 17 · function

```
EActiveTimerReturnType SGraphPreviewer::RefreshGraphTimer(const double InCurrentTime,const float InDeltaTime)
```

AST · строки 17–29

```
19 Если (NeedsRefreshCounter > 0)
21   Вызывает GraphPanel->ZoomToFit(false)
22   Операция — NeedsRefreshCounter--
23   Возвращает EActiveTimerReturnType::Continue
25 Иначе
27   Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1039439"></a>

## SGraphPreviewer::Construct

Source/Editor/GraphEditor/Private/SGraphPreviewer.cpp, строка 31 · function

```
void SGraphPreviewer::Construct(const FArguments & InArgs,UEdGraph * InGraphObj)
```

AST · строки 31–78

```
33 Записывает в EdGraphObj значение InGraphObj
34 Записывает в NeedsRefreshCounter значение 0
36 Объявляет — TSharedPtr<SOverlay> DisplayStack;
38 Операция — this->ChildSlot [ SAssignNew(DisplayStack, SOverlay) // The graph panel +SOverlay::Slot() [ SAssignNew(GraphPanel, SGraphPanel) .GraphObj(EdGraphObj) .IsEditable(false) .ShowGraphStateOverlay(InArgs._ShowGraphStateOverlay) .InitialZoomToFit(true) .OnUpdateGraphPanel(this, &SGraphPreviewer::OnUpdateGraphPanel) ] // Bottom-right corner text indicating the type of tool +SOverlay::Slot() .Padding(4) .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) [ SNew(STextBlock) .Visibility( EVisibility::HitTestInvisible ) .TextStyle( FAppStyle::Get(), "GraphPreview.CornerText" ) .Text( InArgs._CornerOverlayText ) ] ]
67 Вызывает GraphPanel->Update()
70 Если (InArgs._TitleBar.IsValid())
72   Операция — DisplayStack->AddSlot() .VAlign(VAlign_Top) [ InArgs._TitleBar.ToSharedRef() ]
```

<a id="sym-1039440"></a>

## SGraphPreviewer::OnUpdateGraphPanel

Source/Editor/GraphEditor/Private/SGraphPreviewer.cpp, строка 80 · function

```
void SGraphPreviewer::OnUpdateGraphPanel()
```

AST · строки 80–88

```
82 Если (!NeedsRefreshCounter)
85   Записывает в NeedsRefreshCounter значение 2
86   Вызывает RegisterActiveTimer(0.0f, FWidgetActiveTimerDelegate::CreateSP(this, &SGraphPreviewer::RefreshGraphTimer))
```

<a id="sym-1039441"></a>

## FZoomLevelEntry::FZoomLevelEntry

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 41 · function

```
FZoomLevelEntry::FZoomLevelEntry(float InZoomAmount,const FText & InDisplayText,EGraphRenderingLOD::Type InLOD)
```

AST · строки 41–46

```
42 Инициализирует — : DisplayText(FText::Format(NSLOCTEXT("GraphEditor", "Zoom", "Zoom {0}"), InDisplayText)) , ZoomAmount(InZoomAmount) , LOD(InLOD)
45 Пустое тело функции.
```

<a id="sym-1039442"></a>

## FFixedZoomLevelsContainer::FFixedZoomLevelsContainer

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 56 · function

```
FFixedZoomLevelsContainer::FFixedZoomLevelsContainer()
```

AST · строки 56–79

```
58 Вызывает ZoomLevels.Reserve(20)
59 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.100f, FText::FromString(TEXT("-12")), EGraphRenderingLOD::LowestDetail))
60 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.125f, FText::FromString(TEXT("-11")), EGraphRenderingLOD::LowestDetail))
61 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.150f, FText::FromString(TEXT("-10")), EGraphRenderingLOD::LowestDetail))
62 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.175f, FText::FromString(TEXT("-9")), EGraphRenderingLOD::LowestDetail))
63 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.200f, FText::FromString(TEXT("-8")), EGraphRenderingLOD::LowestDetail))
64 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.225f, FText::FromString(TEXT("-7")), EGraphRenderingLOD::LowDetail))
65 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.250f, FText::FromString(TEXT("-6")), EGraphRenderingLOD::LowDetail))
66 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.375f, FText::FromString(TEXT("-5")), EGraphRenderingLOD::MediumDetail))
67 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.500f, FText::FromString(TEXT("-4")), EGraphRenderingLOD::MediumDetail))
68 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.675f, FText::FromString(TEXT("-3")), EGraphRenderingLOD::MediumDetail))
69 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.750f, FText::FromString(TEXT("-2")), EGraphRenderingLOD::DefaultDetail))
70 Вызывает ZoomLevels.Add(FZoomLevelEntry(0.875f, FText::FromString(TEXT("-1")), EGraphRenderingLOD::DefaultDetail))
71 Вызывает ZoomLevels.Add(FZoomLevelEntry(1.000f, FText::FromString(TEXT("1:1")), EGraphRenderingLOD::DefaultDetail))
72 Вызывает ZoomLevels.Add(FZoomLevelEntry(1.250f, FText::FromString(TEXT("+1")), EGraphRenderingLOD::DefaultDetail))
73 Вызывает ZoomLevels.Add(FZoomLevelEntry(1.375f, FText::FromString(TEXT("+2")), EGraphRenderingLOD::DefaultDetail))
74 Вызывает ZoomLevels.Add(FZoomLevelEntry(1.500f, FText::FromString(TEXT("+3")), EGraphRenderingLOD::FullyZoomedIn))
75 Вызывает ZoomLevels.Add(FZoomLevelEntry(1.675f, FText::FromString(TEXT("+4")), EGraphRenderingLOD::FullyZoomedIn))
76 Вызывает ZoomLevels.Add(FZoomLevelEntry(1.750f, FText::FromString(TEXT("+5")), EGraphRenderingLOD::FullyZoomedIn))
77 Вызывает ZoomLevels.Add(FZoomLevelEntry(1.875f, FText::FromString(TEXT("+6")), EGraphRenderingLOD::FullyZoomedIn))
78 Вызывает ZoomLevels.Add(FZoomLevelEntry(2.000f, FText::FromString(TEXT("+7")), EGraphRenderingLOD::FullyZoomedIn))
```

<a id="sym-1039443"></a>

## FFixedZoomLevelsContainer::GetZoomAmount

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 81 · function

```
float FFixedZoomLevelsContainer::GetZoomAmount(int32 InZoomLevel) const
```

AST · строки 81–85

```
83 Вызывает checkSlow(ZoomLevels.IsValidIndex(InZoomLevel))
84 Возвращает ZoomLevels[InZoomLevel].ZoomAmount
```

<a id="sym-1039444"></a>

## FFixedZoomLevelsContainer::GetNearestZoomLevel

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 87 · function

```
int32 FFixedZoomLevelsContainer::GetNearestZoomLevel(float InZoomAmount) const
```

AST · строки 87–98

```
89 Цикл — for (int32 ZoomLevelIndex=0; ZoomLevelIndex < GetNumZoomLevels(); ++ZoomLevelIndex)
91   Если (InZoomAmount <= GetZoomAmount(ZoomLevelIndex))
93     Возвращает ZoomLevelIndex
97 Возвращает GetDefaultZoomLevel()
```

<a id="sym-1039445"></a>

## FFixedZoomLevelsContainer::GetZoomText

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 100 · function

```
FText FFixedZoomLevelsContainer::GetZoomText(int32 InZoomLevel) const
```

AST · строки 100–104

```
102 Вызывает checkSlow(ZoomLevels.IsValidIndex(InZoomLevel))
103 Возвращает ZoomLevels[InZoomLevel].DisplayText
```

<a id="sym-1039446"></a>

## FFixedZoomLevelsContainer::GetNumZoomLevels

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 106 · function

```
int32 FFixedZoomLevelsContainer::GetNumZoomLevels() const
```

Возвращает результат ZoomLevels.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает ZoomLevels.Num()
```

<a id="sym-1039447"></a>

## FFixedZoomLevelsContainer::GetDefaultZoomLevel

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 111 · function

```
int32 FFixedZoomLevelsContainer::GetDefaultZoomLevel() const
```

AST · строки 111–114

```
113 Возвращает 12
```

<a id="sym-1039448"></a>

## FFixedZoomLevelsContainer::GetLOD

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 116 · function

```
EGraphRenderingLOD::Type FFixedZoomLevelsContainer::GetLOD(int32 InZoomLevel) const
```

AST · строки 116–120

```
118 Вызывает checkSlow(ZoomLevels.IsValidIndex(InZoomLevel))
119 Возвращает ZoomLevels[InZoomLevel].LOD
```

<a id="sym-1039449"></a>

## FGraphSelectionManager::GetSelectedNodes

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 130 · function

```
const FGraphPanelSelectionSet & FGraphSelectionManager::GetSelectedNodes() const
```

Возвращает результат ObjectPtrDecay с аргументами SelectedNodes. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 130–133

```
132 Возвращает ObjectPtrDecay(SelectedNodes)
```

<a id="sym-1039450"></a>

## FGraphSelectionManager::SelectSingleNode

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 135 · function

```
void FGraphSelectionManager::SelectSingleNode(SelectedItemType Node)
```

AST · строки 135–139

```
137 Вызывает SelectedNodes.Empty()
138 Вызывает SetNodeSelection(Node, true)
```

<a id="sym-1039451"></a>

## FGraphSelectionManager::ClearSelectionSet

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 142 · function

```
void FGraphSelectionManager::ClearSelectionSet()
```

AST · строки 142–149

```
144 Если (SelectedNodes.Num())
146   Вызывает SelectedNodes.Empty()
147   Вызывает OnSelectionChanged.ExecuteIfBound(ObjectPtrDecay(SelectedNodes))
```

<a id="sym-1039452"></a>

## FGraphSelectionManager::SetSelectionSet

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 152 · function

```
void FGraphSelectionManager::SetSelectionSet(FGraphPanelSelectionSet & NewSet)
```

AST · строки 152–156

```
154 Записывает в SelectedNodes значение ObjectPtrWrap(NewSet)
155 Вызывает OnSelectionChanged.ExecuteIfBound(ObjectPtrDecay(SelectedNodes))
```

<a id="sym-1039453"></a>

## FGraphSelectionManager::SetNodeSelection

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 158 · function

```
void FGraphSelectionManager::SetNodeSelection(SelectedItemType Node,bool bSelect)
```

AST · строки 158–171

```
160 Вызывает ensureMsgf(Node != nullptr, TEXT("Node is invalid"))
161 Если (bSelect)
163   Вызывает SelectedNodes.Add(Node)
164   Вызывает OnSelectionChanged.ExecuteIfBound(ObjectPtrDecay(SelectedNodes))
166 Иначе
168   Вызывает SelectedNodes.Remove(Node)
169   Вызывает OnSelectionChanged.ExecuteIfBound(ObjectPtrDecay(SelectedNodes))
```

<a id="sym-1039454"></a>

## FGraphSelectionManager::IsNodeSelected

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 173 · function

```
bool FGraphSelectionManager::IsNodeSelected(SelectedItemType Node) const
```

Возвращает результат SelectedNodes.Contains с аргументами Node. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает SelectedNodes.Contains(Node)
```

<a id="sym-1039455"></a>

## FGraphSelectionManager::StartDraggingNode

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 179 · function

```
void FGraphSelectionManager::StartDraggingNode(SelectedItemType NodeBeingDragged,const FPointerEvent & MouseEvent)
```

AST · строки 179–193

```
181 Если (!IsNodeSelected(NodeBeingDragged))
183   Если (MouseEvent.IsControlDown() || MouseEvent.IsShiftDown())
186     Вызывает SetNodeSelection(NodeBeingDragged, true)
188   Иначе
190     Вызывает SelectSingleNode(NodeBeingDragged)
```

<a id="sym-1039456"></a>

## FGraphSelectionManager::ClickedOnNode

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 195 · function

```
void FGraphSelectionManager::ClickedOnNode(SelectedItemType Node,const FPointerEvent & MouseEvent)
```

AST · строки 195–212

```
197 Если (MouseEvent.IsShiftDown())
200   Вызывает SetNodeSelection(Node, true)
202 Иначе
202   Если (MouseEvent.IsControlDown())
205     Вызывает SetNodeSelection(Node, !IsNodeSelected(Node))
207   Иначе
210     Вызывает SelectSingleNode(Node)
```

<a id="sym-1039457"></a>

## FGraphSelectionManager::AddReferencedObjects

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 214 · function

```
void FGraphSelectionManager::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObjects с аргументами SelectedNodes. Сам вызов записан как отдельная инструкция.

AST · строки 214–217

```
216 Вызывает Collector.AddReferencedObjects(SelectedNodes)
```

<a id="sym-1039458"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 233 · function

```
SLATE_IMPLEMENT_WIDGET(SNodePanel)
```

Границы Ctags · строки 233–238

```
236 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, IsEditableAttribute, EInvalidateWidgetReason::Paint)
237 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, ViewOffsetAttribute, EInvalidateWidgetReason::Layout)
```

<a id="sym-1039459"></a>

## SNodePanel::SNode::PrivateRegisterAttributes

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 244 · function

```
void SNodePanel::SNode::PrivateRegisterAttributes(FSlateAttributeInitializer & AttributeInitializer)
```

Границы Ctags · строки 244–250

```
246 Объявляет — FSlateWidgetSlotAttributeInitializer Initializer = SLATE_ADD_PANELCHILDREN_DEFINITION(AttributeInitializer, Children);
247 Вызывает FNodeSlot::RegisterAttributes(Initializer)
249 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION(AttributeInitializer, DesiredSizeScaleAttribute, EInvalidateWidgetReason::Prepass)
```

<a id="sym-1039460"></a>

## SNodePanel::SNode::FNodeSlot::RegisterAttributes

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 252 · function

```
void SNodePanel::SNode::FNodeSlot::RegisterAttributes(FSlateWidgetSlotAttributeInitializer & AttributeInitializer)
```

Границы Ctags · строки 252–260

```
254 Вызывает TBasicLayoutWidgetSlot::RegisterAttributes(AttributeInitializer)
256 Вызывает SLATE_ADD_SLOT_ATTRIBUTE_DEFINITION_WITH_NAME(FNodeSlot, AttributeInitializer, "Slot.AllowScale", AllowScale, EInvalidateWidgetReason::Prepass | EInvalidateWidgetReason::Paint)
257 Вызывает SLATE_ADD_SLOT_ATTRIBUTE_DEFINITION_WITH_NAME(FNodeSlot, AttributeInitializer, "Slot.Size", Size, EInvalidateWidgetReason::Layout)
258 Вызывает SLATE_ADD_SLOT_ATTRIBUTE_DEFINITION_WITH_NAME(FNodeSlot, AttributeInitializer, "Slot.Offset", Offset, EInvalidateWidgetReason::Layout) .UpdatePrerequisite("Slot.Size")
```

<a id="sym-1039461"></a>

## SNodePanel::SNode::FNodeSlot::Construct

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 262 · function

```
void SNodePanel::SNode::FNodeSlot::Construct(const FChildren & SlotOwner,FSlotArguments && InArgs)
```

Границы Ctags с фрагментами · строки 262–293

```
264 Вызывает TBasicLayoutWidgetSlot<FNodeSlot>::Construct(SlotOwner, MoveTemp(InArgs))
266 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (InArgs._SlotOffset.IsSet())
269 Вызывает SetSlotOffset(InArgs._SlotOffset)
271 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (InArgs._SlotOffset2f.IsSet())
275 Вызывает Offset.Assign(*this, MoveTemp(InArgs._SlotOffset2f))
278 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (InArgs._SlotSize.IsSet())
281 Вызывает SetSlotSize(InArgs._SlotSize)
283 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (InArgs._SlotSize2f.IsSet())
287 Вызывает SetSlotSize(MoveTemp(InArgs._SlotSize2f))
289 Если (InArgs._AllowScaling.IsSet())
291   Вызывает AllowScale.Assign(*this, MoveTemp(InArgs._AllowScaling))
```

<a id="sym-1039462"></a>

## SNodePanel::SNode::GetDiffHighlights

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 295 · function

```
TArray<SNodePanel::SNode::DiffHighlightInfo> SNodePanel::SNode::GetDiffHighlights(const FDiffSingleResult & DiffResult) const
```

Границы Ctags · строки 295–323

```
298 Объявляет — FLinearColor BackgroundColor = DiffResult.GetDisplayColor();
299 Записывает в BackgroundColor.A значение 1.f
301 Объявляет — FLinearColor ShadingColorHSV = BackgroundColor.LinearRGBToHSV();
302 Обновляет ShadingColorHSV.R операцией -= с 15.f
303 Если (ShadingColorHSV.R < 0.f)
305   Обновляет ShadingColorHSV.R операцией += с 360.f
307 Обновляет ShadingColorHSV.B операцией *= с 0.2f
309 Объявляет — const FSlateBrush* BackgroundBrush;
310 Объявляет — const FSlateBrush* ForegroundBrush;
311 Вызывает GetDiffHighlightBrushes(BackgroundBrush, ForegroundBrush)
313 Возвращает { { BackgroundBrush, BackgroundColor }, { ForegroundBrush, ShadingColorHSV.HSVToLinearRGB() }, }
```

<a id="sym-1039463"></a>

## SNodePanel::SNodePanel

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 325 · function

```
SNodePanel::SNodePanel()
```

AST · строки 325–334

```
326 Инициализирует — : ZoomLevel(0) , Children(this) , VisibleChildren(this) , NodeSnappingManager(nullptr) , IsEditableAttribute(*this, true) , ViewOffsetAttribute(*this, FVector2f::ZeroVector)
333 Записывает в bHasRelativeLayoutScale значение true
```

<a id="sym-1039464"></a>

## SNodePanel::OnArrangeChildren

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 336 · function

```
void SNodePanel::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

Передаёт управление ArrangeChildNodes с аргументами AllottedGeometry, ArrangedChildren. Сам вызов записан как отдельная инструкция.

AST · строки 336–339

```
338 Вызывает ArrangeChildNodes(AllottedGeometry, ArrangedChildren)
```

<a id="sym-1039465"></a>

## SNodePanel::ArrangeChildNodes

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 341 · function

```
void SNodePanel::ArrangeChildNodes(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 341–365

```
343 Объявляет — FChildren* ChildrenToArrange = ArrangedChildren.Accepts(EVisibility::Hidden) ? (FChildren*)&Children : (FChildren*)&VisibleChildren;
346 Вызывает ChildrenToArrange->ForEachWidget([&, this](SWidget& ChildWidget) { SNode& SomeChild = static_cast<SNode&>(ChildWidget); if (!SomeChild.RequiresSecondPassLayout()) { ArrangedChildren.AddWidget(AllottedGeometry.MakeChild(SomeChild.AsShared(), SomeChild.GetPosition2f() - GetViewOffset(), SomeChild.GetDesiredSize(), GetZoomAmount())); } })
356 Вызывает ChildrenToArrange->ForEachWidget([&, this](SWidget& ChildWidget) { SNode& SomeChild = static_cast<SNode&>(ChildWidget); if (SomeChild.RequiresSecondPassLayout()) { SomeChild.PerformSecondPassLayout(NodeToWidgetLookup); ArrangedChildren.AddWidget(AllottedGeometry.MakeChild(SomeChild.AsShared(), SomeChild.GetPosition2f() - GetViewOffset(), SomeChild.GetDesiredSize(), GetZoomAmount())); } })
```

<a id="sym-1039466"></a>

## SNodePanel::ArrangeChildNodes::__anonbaa83ec70102

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 347 · function

```
SNodePanel::ArrangeChildNodes::__anonbaa83ec70102(SWidget& ChildWidget)
```

Лямбда AST · строки 347–353

```
346 Захват лямбды — [&, this]
348 Объявляет — SNode& SomeChild = static_cast<SNode&>(ChildWidget);
349 Если (!SomeChild.RequiresSecondPassLayout())
351   Вызывает ArrangedChildren.AddWidget(AllottedGeometry.MakeChild(SomeChild.AsShared(), SomeChild.GetPosition2f() - GetViewOffset(), SomeChild.GetDesiredSize(), GetZoomAmount()))
```

<a id="sym-1039467"></a>

## SNodePanel::ArrangeChildNodes::__anonbaa83ec70202

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 357 · function

```
SNodePanel::ArrangeChildNodes::__anonbaa83ec70202(SWidget& ChildWidget)
```

Лямбда AST · строки 357–364

```
356 Захват лямбды — [&, this]
358 Объявляет — SNode& SomeChild = static_cast<SNode&>(ChildWidget);
359 Если (SomeChild.RequiresSecondPassLayout())
361   Вызывает SomeChild.PerformSecondPassLayout(NodeToWidgetLookup)
362   Вызывает ArrangedChildren.AddWidget(AllottedGeometry.MakeChild(SomeChild.AsShared(), SomeChild.GetPosition2f() - GetViewOffset(), SomeChild.GetDesiredSize(), GetZoomAmount()))
```

<a id="sym-1039468"></a>

## SNodePanel::ComputeDesiredSize

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 367 · function

```
FVector2D SNodePanel::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами 160.0f, 120.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 367–372

```
371 Возвращает FVector2D(160.0f, 120.0f)
```

<a id="sym-1039469"></a>

## SNodePanel::GetChildren

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 374 · function

```
FChildren * SNodePanel::GetChildren()
```

Применяет унарный оператор & к VisibleChildren и возвращает результат.

AST · строки 374–377

```
376 Возвращает &VisibleChildren
```

<a id="sym-1039470"></a>

## SNodePanel::GetAllChildren

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 379 · function

```
FChildren * SNodePanel::GetAllChildren()
```

Применяет унарный оператор & к VisibleChildren и возвращает результат.

AST · строки 379–382

```
381 Возвращает &VisibleChildren
```

<a id="sym-1039471"></a>

## SNodePanel::GetVisibleChildren

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 384 · function

```
FChildren * SNodePanel::GetVisibleChildren()
```

Применяет унарный оператор & к VisibleChildren и возвращает результат.

AST · строки 384–387

```
386 Возвращает &VisibleChildren
```

<a id="sym-1039472"></a>

## SNodePanel::GetManagedChildren

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 389 · function

```
FChildren * SNodePanel::GetManagedChildren()
```

Применяет унарный оператор & к Children и возвращает результат.

AST · строки 389–392

```
391 Возвращает &Children
```

<a id="sym-1039473"></a>

## SNodePanel::GetZoomAmount

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 394 · function

```
float SNodePanel::GetZoomAmount() const
```

AST · строки 394–404

```
396 Если (bAllowContinousZoomInterpolation)
398   Возвращает FMath::Lerp(ZoomLevels->GetZoomAmount(PreviousZoomLevel), ZoomLevels->GetZoomAmount(ZoomLevel), ZoomLevelGraphFade.GetLerp())
400 Иначе
402   Возвращает ZoomLevels->GetZoomAmount(ZoomLevel)
```

<a id="sym-1039474"></a>

## SNodePanel::GetZoomText

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 406 · function

```
FText SNodePanel::GetZoomText() const
```

Возвращает результат ZoomLevels->GetZoomText с аргументами ZoomLevel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 406–409

```
408 Возвращает ZoomLevels->GetZoomText(ZoomLevel)
```

<a id="sym-1039475"></a>

## SNodePanel::GetZoomTextColorAndOpacity

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 411 · function

```
FSlateColor SNodePanel::GetZoomTextColorAndOpacity() const
```

AST · строки 411–414

```
413 Возвращает FLinearColor( 1, 1, 1, 1.25f - ZoomLevelFade.GetLerp() )
```

<a id="sym-1039476"></a>

## SNodePanel::GetViewOffset

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 416 · function

```
UE::Slate::FDeprecateVector2DResult SNodePanel::GetViewOffset() const
```

Возвращает результат ViewOffsetAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 416–419

```
418 Возвращает ViewOffsetAttribute.Get()
```

<a id="sym-1039477"></a>

## SNodePanel::GetZoomTargetRect

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 421 · function

```
bool SNodePanel::GetZoomTargetRect(FVector2D & TopLeft,FVector2D & BottomRight) const
```

AST · строки 421–428

```
423 Объявляет — FVector2f TempTopLeft, TempBottomRight;
424 Объявляет — bool bRetVal = GetZoomTargetRect(TempTopLeft, TempBottomRight);
425 Записывает в TopLeft значение FVector2D(TempTopLeft)
426 Записывает в BottomRight значение FVector2D(TempBottomRight)
427 Возвращает bRetVal
```

<a id="sym-1039478"></a>

## SNodePanel::GetZoomTargetRect

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 430 · function

```
bool SNodePanel::GetZoomTargetRect(FVector2f & TopLeft,FVector2f & BottomRight) const
```

AST · строки 430–437

```
432 Записывает в TopLeft значение ZoomTargetTopLeft
433 Записывает в BottomRight значение ZoomTargetBottomRight
436 Возвращает !(ZoomTargetTopLeft == FVector2f::ZeroVector && ZoomTargetBottomRight == FVector2f::ZeroVector)
```

<a id="sym-1039479"></a>

## SNodePanel::Construct

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 439 · function

```
void SNodePanel::Construct()
```

AST · строки 439–492

```
441 Если (!ZoomLevels)
443   Вызывает SetZoomLevelsContainer<FFixedZoomLevelsContainer>()
445 Записывает в ZoomLevel значение ZoomLevels->GetDefaultZoomLevel()
446 Записывает в PreviousZoomLevel значение ZoomLevels->GetDefaultZoomLevel()
447 Вызывает PostChangedZoom()
449 Вызывает SetViewOffset(FVector2f::ZeroVector)
450 Записывает в TotalMouseDelta значение 0
451 Записывает в TotalMouseDeltaXY значение 0
452 Записывает в bDeferredZoomToSelection значение false
453 Записывает в bDeferredZoomToNodeExtents значение false
455 Записывает в ZoomTargetTopLeft значение FVector2f::ZeroVector
456 Записывает в ZoomTargetBottomRight значение FVector2f::ZeroVector
457 Записывает в ZoomPadding значение NodePanelDefs::DefaultZoomPadding
459 Записывает в bAllowZoom значение true
460 Записывает в bAllowPanning значение true
461 Записывает в bAllowContinousZoomInterpolation значение false
462 Записывает в bTeleportInsteadOfScrollingWhenZoomingToFit значение false
464 Вызывает DeferredSelectionTargetObjects.Empty()
465 Записывает в DeferredMovementTargetObject значение nullptr
467 Записывает в bIsPanning значение false
468 Записывает в bIsZoomingWithTrackpad значение false
469 Вызывает SetIsEditable(true)
471 Записывает в ZoomLevelFade значение FCurveSequence( 0.0f, 1.0f )
472 Вызывает ZoomLevelFade.Play( this->AsShared() )
474 Записывает в ZoomLevelGraphFade значение FCurveSequence( 0.0f, 0.5f )
475 Вызывает ZoomLevelGraphFade.Play( this->AsShared() )
477 Записывает в PastePosition значение FVector2f::ZeroVector
479 Записывает в DeferredPanPosition значение FVector2f::ZeroVector
480 Записывает в bRequestDeferredPan значение false
482 Записывает в OldViewOffset значение GetViewOffset()
483 Записывает в OldZoomAmount значение GetZoomAmount()
484 Записывает в ZoomStartOffset значение FVector2f::ZeroVector
485 Записывает в TotalGestureMagnify значение 0.0f
487 Вызывает ScopedTransactionPtr.Reset()
489 Записывает в bVisualUpdatePending значение false
491 Вызывает SelectionManager.OnSelectionChanged.BindRaw(this, &SNodePanel::OnSelectionChanged)
```

<a id="sym-1039480"></a>

## SNodePanel::ComputeEdgePanAmount

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 494 · function

```
FVector2f SNodePanel::ComputeEdgePanAmount(const FGeometry & MyGeometry,const FVector2f & TargetPosition)
```

AST · строки 494–530

```
497 Объявляет — static const float EdgePanSpeedCoefficient = 2.f, EdgePanSpeedPower = 0.6f;
500 Объявляет — static const float MaxPanSpeed = 200.0f;
503 Объявляет — static const float EdgePanForgivenessZone = 30.0f;
505 Объявляет — const FVector2f LocalCursorPos = FVector2f(MyGeometry.AbsoluteToLocal( TargetPosition ));
510 Объявляет — FVector2f EdgePanThisTick(0,0);
511 Если ( LocalCursorPos.X <= EdgePanForgivenessZone )
513   Обновляет EdgePanThisTick.X операцией += с FMath::Max( -MaxPanSpeed, EdgePanSpeedCoefficient * -FMath::Pow(EdgePanForgivenessZone - LocalCursorPos.X, EdgePanSpeedPower) )
515 Иначе
515   Если ( LocalCursorPos.X >= MyGeometry.GetLocalSize().X - EdgePanForgivenessZone )
517     Записывает в EdgePanThisTick.X значение FMath::Min( MaxPanSpeed, EdgePanSpeedCoefficient * FMath::Pow(LocalCursorPos.X - float(MyGeometry.GetLocalSize().X) + EdgePanForgivenessZone, EdgePanSpeedPower) )
520 Если ( LocalCursorPos.Y <= EdgePanForgivenessZone )
522   Обновляет EdgePanThisTick.Y операцией += с FMath::Max( -MaxPanSpeed, EdgePanSpeedCoefficient * -FMath::Pow(EdgePanForgivenessZone - LocalCursorPos.Y, EdgePanSpeedPower) )
524 Иначе
524   Если ( LocalCursorPos.Y >= MyGeometry.GetLocalSize().Y - EdgePanForgivenessZone )
526     Записывает в EdgePanThisTick.Y значение FMath::Min( MaxPanSpeed, EdgePanSpeedCoefficient * FMath::Pow(LocalCursorPos.Y - float(MyGeometry.GetLocalSize().Y) + EdgePanForgivenessZone, EdgePanSpeedPower) )
529 Возвращает EdgePanThisTick
```

<a id="sym-1039481"></a>

## SNodePanel::UpdateViewOffset

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 532 · function

```
void SNodePanel::UpdateViewOffset(const FGeometry & MyGeometry,const FVector2f & TargetPosition)
```

AST · строки 532–540

```
534 Если (!bAllowPanning)
536   Завершает вызов без значения
538 Объявляет — const FVector2f PanAmount = ComputeEdgePanAmount( MyGeometry, TargetPosition ) / GetZoomAmount();
539 Вызывает SetViewOffset(GetViewOffset() + PanAmount)
```

<a id="sym-1039482"></a>

## SNodePanel::RequestDeferredPan

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 542 · function

```
void SNodePanel::RequestDeferredPan(const UE::Slate::FDeprecateVector2DParameter & UpdatePosition)
```

AST · строки 542–546

```
544 Записывает в bRequestDeferredPan значение true
545 Записывает в DeferredPanPosition значение UpdatePosition
```

<a id="sym-1039483"></a>

## SNodePanel::GraphCoordToPanelCoord

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 548 · function

```
FVector2f SNodePanel::GraphCoordToPanelCoord(const UE::Slate::FDeprecateVector2DParameter & GraphSpaceCoordinate) const
```

AST · строки 548–551

```
550 Возвращает (GraphSpaceCoordinate - GetViewOffset()) * GetZoomAmount()
```

<a id="sym-1039484"></a>

## SNodePanel::PanelCoordToGraphCoord

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 553 · function

```
UE::Slate::FDeprecateVector2DResult SNodePanel::PanelCoordToGraphCoord(const UE::Slate::FDeprecateVector2DParameter & PanelSpaceCoordinate) const
```

AST · строки 553–556

```
555 Возвращает PanelSpaceCoordinate / GetZoomAmount() + GetViewOffset()
```

<a id="sym-1039485"></a>

## SNodePanel::PanelRectToGraphRect

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 558 · function

```
FSlateRect SNodePanel::PanelRectToGraphRect(const FSlateRect & PanelSpaceRect) const
```

AST · строки 558–566

```
560 Объявляет — FVector2f UpperLeft = PanelCoordToGraphCoord( FVector2f(PanelSpaceRect.Left, PanelSpaceRect.Top) );
561 Объявляет — FVector2f LowerRight = PanelCoordToGraphCoord( FVector2f(PanelSpaceRect.Right, PanelSpaceRect.Bottom) );
563 Возвращает FSlateRect( UpperLeft.X, UpperLeft.Y, LowerRight.X, LowerRight.Y )
```

<a id="sym-1039486"></a>

## SNodePanel::OnBeginNodeInteraction

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 568 · function

```
void SNodePanel::OnBeginNodeInteraction(const TSharedRef<SNode> & InNodeToDrag,const FVector2D & GrabOffset)
```

AST · строки 568–572

```
570 Записывает в NodeUnderMousePtr значение InNodeToDrag
571 Записывает в NodeGrabOffset значение UE::Slate::CastToVector2f(GrabOffset)
```

<a id="sym-1039487"></a>

## SNodePanel::OnBeginNodeInteraction

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 574 · function

```
void SNodePanel::OnBeginNodeInteraction(const TSharedRef<SNode> & InNodeToDrag,const FVector2f & GrabOffset)
```

AST с фрагментами · строки 574–579

```
576 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OnBeginNodeInteraction(InNodeToDrag, FVector2D(GrabOffset));
578 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1039488"></a>

## SNodePanel::OnEndNodeInteraction

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 581 · function

```
void SNodePanel::OnEndNodeInteraction(const TSharedRef<SNode> & InNodeToDrag)
```

Передаёт управление InNodeToDrag->EndUserInteraction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 581–584

```
583 Вызывает InNodeToDrag->EndUserInteraction()
```

<a id="sym-1039489"></a>

## SNodePanel::GetSnappingManager

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 586 · function

```
FNodeSnappingManager * SNodePanel::GetSnappingManager()
```

Возвращает результат NodeSnappingManager.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 586–589

```
588 Возвращает NodeSnappingManager.Get()
```

<a id="sym-1039490"></a>

## SNodePanel::GetSnappingManager

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 591 · function

```
const FNodeSnappingManager * SNodePanel::GetSnappingManager() const
```

AST · строки 591–594

```
593 Возвращает const_cast<SNodePanel*>(this)->GetSnappingManager()
```

<a id="sym-1039491"></a>

## SNodePanel::HandleZoomToFit

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 596 · function

```
EActiveTimerReturnType SNodePanel::HandleZoomToFit(double InCurrentTime,float InDeltaTime)
```

AST · строки 596–624

```
599 Если (!bAllowPanning || !bAllowZoom)
601   Возвращает EActiveTimerReturnType::Stop
604 Объявляет — const FVector2f DesiredViewCenter = ( ZoomTargetTopLeft + ZoomTargetBottomRight ) * 0.5f;
605 Объявляет — const bool bDoneScrolling = ScrollToLocation(CachedGeometry, DesiredViewCenter, bTeleportInsteadOfScrollingWhenZoomingToFit ? 1000.0f : InDeltaTime);
606 Объявляет — bool bDoneZooming = ZoomToLocation(CachedGeometry.GetLocalSize(), ZoomTargetBottomRight - ZoomTargetTopLeft, bDoneScrolling);
608 Если (bDoneZooming && bDoneScrolling)
611   Вызывает SetViewOffset(DesiredViewCenter - ( 0.5f * CachedGeometry.GetLocalSize() / GetZoomAmount() ))
614   Записывает в ZoomPadding значение NodePanelDefs::DefaultZoomPadding
615   Записывает в ZoomTargetTopLeft значение FVector2f::ZeroVector
616   Записывает в ZoomTargetBottomRight значение FVector2f::ZeroVector
618   Записывает в DeferredMovementTargetObject значение nullptr
620   Возвращает EActiveTimerReturnType::Stop
623 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1039492"></a>

## SNodePanel::Tick

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 626 · function

```
void SNodePanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 626–708

```
628 Записывает в CachedGeometry значение AllottedGeometry
629 Объявляет — bool bCanMoveToTargetObjectThisFrame = true;
631 Если (DeferredSelectionTargetObjects.Num() > 0)
633   Объявляет — FGraphPanelSelectionSet NewSelectionSet;
634   Перебор — for (const UObject* SelectionTarget : DeferredSelectionTargetObjects)
636     Если (TSharedRef<SNode>* pWidget = NodeToWidgetLookup.Find(SelectionTarget))
638       Вызывает NewSelectionSet.Add(const_cast<SelectedItemType>(SelectionTarget))
642   Если (NewSelectionSet.Num() > 0)
644     Вызывает SelectionManager.SetSelectionSet(NewSelectionSet)
647   Вызывает DeferredSelectionTargetObjects.Empty()
650   Записывает в bCanMoveToTargetObjectThisFrame значение false
653 Если (DeferredMovementTargetObject)
656   Записывает в bDeferredZoomToNodeExtents значение false
658   Если (bCanMoveToTargetObjectThisFrame && GetBoundsForNode(DeferredMovementTargetObject, ZoomTargetTopLeft, ZoomTargetBottomRight, ZoomPadding))
660     Записывает в DeferredMovementTargetObject значение nullptr
661     Вызывает RequestZoomToFit()
666 Если ( bDeferredZoomToNodeExtents && bVisualUpdatePending == false )
668   Записывает в bDeferredZoomToNodeExtents значение false
669   Записывает в ZoomPadding значение NodePanelDefs::DefaultZoomPadding
670   Если ( GetBoundsForNodes(bDeferredZoomToSelection, ZoomTargetTopLeft, ZoomTargetBottomRight, ZoomPadding))
672     Записывает в bDeferredZoomToSelection значение false
673     Вызывает RequestZoomToFit()
678 Если (bRequestDeferredPan)
680   Записывает в bRequestDeferredPan значение false
681   Вызывает UpdateViewOffset(AllottedGeometry, DeferredPanPosition)
684 Если ( !HasMouseCapture() )
686   Записывает в bShowSoftwareCursor значение false
687   Записывает в bIsPanning значение false
690 Вызывает PopulateVisibleChildren(AllottedGeometry)
693 Объявляет — const float CurZoomAmount = GetZoomAmount();
694 Если (CurrentBookmarkGuid.IsValid() && (OldViewOffset != GetViewOffset() || OldZoomAmount != CurZoomAmount))
696   Вызывает CurrentBookmarkGuid.Invalidate()
699 Записывает в OldZoomAmount значение CurZoomAmount
700 Записывает в OldViewOffset значение GetViewOffset()
702 Вызывает SPanel::Tick( AllottedGeometry, InCurrentTime, InDeltaTime )
704 Если (!bCanMoveToTargetObjectThisFrame)
706   Вызывает Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-1039493"></a>

## SNodePanel::OnMouseButtonDown

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 711 · function

```
FReply SNodePanel::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 711–865

```
713 Объявляет — const bool bIsLeftMouseButtonEffecting = MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton;
714 Объявляет — const bool bIsRightMouseButtonEffecting = MouseEvent.GetEffectingButton() == EKeys::RightMouseButton;
715 Объявляет — const bool bIsMiddleMouseButtonEffecting = MouseEvent.GetEffectingButton() == EKeys::MiddleMouseButton;
716 Объявляет — const bool bIsRightMouseButtonDown = MouseEvent.IsMouseButtonDown( EKeys::RightMouseButton );
717 Объявляет — const bool bIsLeftMouseButtonDown = MouseEvent.IsMouseButtonDown( EKeys::LeftMouseButton );
718 Объявляет — const bool bIsMiddleMouseButtonDown = MouseEvent.IsMouseButtonDown(EKeys::MiddleMouseButton);
720 Записывает в TotalMouseDelta значение 0
722 Объявляет — auto PerformMousePan = [this, &MyGeometry, &MouseEvent]() { if (!bAllowPanning) { return FReply::Unhandled(); } // Cache current cursor position as zoom origin and software cursor position ZoomStartOffset = MyGeometry.AbsoluteToLocal( MouseEvent.GetLastScreenSpacePosition() ); SoftwareCursorPosition = PanelCoordToGraphCoord( ZoomStartOffset ); FReply ReplyState = FReply::Handled(); ReplyState.CaptureMouse( SharedThis(this) ); if (GetDefault<UGraphEditorSettings>()->bUseHighPrecisionMouseMovement) { ReplyState.UseHighPrecisionMouseMovement( SharedThis(this) ); } SoftwareCursorPosition = PanelCoordToGraphCoord( MyGeometry.AbsoluteToLocal( MouseEvent.GetScreenSpacePosition() ) ); if (!GetDefault<UGraphEditorSettings>()->bUseInterpolationWithManualPanning) { DeferredMovementTargetObject = nullptr; // clear any interpolation when you manually pan } CancelZoomToFit(); Invalidate(EInvalidateWidgetReason::Paint); return ReplyState; };
752 Если ((bIsLeftMouseButtonEffecting && bIsRightMouseButtonDown) || (bIsRightMouseButtonEffecting && (bIsLeftMouseButtonDown || FSlateApplication::Get().IsUsingTrackpad())))
756   Объявляет — FReply ReplyState = FReply::Handled();
757   Вызывает ReplyState.CaptureMouse( SharedThis(this) )
758   Вызывает ReplyState.UseHighPrecisionMouseMovement( SharedThis(this) )
760   Записывает в DeferredMovementTargetObject значение nullptr
761   Вызывает CancelZoomToFit()
762   Записывает в TotalMouseDeltaXY значение 0
764   Если (!FSlateApplication::Get().IsUsingTrackpad())
766     Записывает в bShowSoftwareCursor значение true
769   Если (bIsLeftMouseButtonEffecting)
772     Объявляет — const FVector2f WidgetSpaceCursorPos = GraphCoordToPanelCoord( SoftwareCursorPosition );
773     Записывает в ZoomStartOffset значение WidgetSpaceCursorPos
774     Записывает в this->bIsPanning значение false
776   Иначе
779     Записывает в ZoomStartOffset значение MyGeometry.AbsoluteToLocal( MouseEvent.GetLastScreenSpacePosition() )
780     Записывает в SoftwareCursorPosition значение PanelCoordToGraphCoord( ZoomStartOffset )
782     Если (bIsRightMouseButtonEffecting)
785       Если (NodeUnderMousePtr.IsValid())
787         Вызывает OnEndNodeInteraction(NodeUnderMousePtr.Pin().ToSharedRef())
790       Если ( Marquee.IsValid() )
792         Объявляет — auto PreviouslySelectedNodes = SelectionManager.SelectedNodes;
793         Вызывает ApplyMarqueeSelection(Marquee, ObjectPtrDecay(PreviouslySelectedNodes), SelectionManager.SelectedNodes)
794         Если (SelectionManager.SelectedNodes.Num() > 0 || PreviouslySelectedNodes.Num() > 0)
796           Вызывает SelectionManager.OnSelectionChanged.ExecuteIfBound(ObjectPtrDecay(SelectionManager.SelectedNodes))
800       Записывает в Marquee значение FMarqueeOperation()
804   Вызывает Invalidate(EInvalidateWidgetReason::Paint)
805   Возвращает ReplyState
807 Иначе
807   Если (bIsRightMouseButtonEffecting && ( GetDefault<UGraphEditorSettings>()->PanningMouseButton == EGraphPanningMouseButton::Right || GetDefault<UGraphEditorSettings>()->PanningMouseButton == EGraphPanningMouseButton::Both ) )
809     Возвращает PerformMousePan()
811   Иначе
811     Если (bIsMiddleMouseButtonEffecting && (GetDefault<UGraphEditorSettings>()->PanningMouseButton == EGraphPanningMouseButton::Middle || GetDefault<UGraphEditorSettings>()->PanningMouseButton == EGraphPanningMouseButton::Both))
813       Возвращает PerformMousePan()
815     Иначе
815       Если ( bIsLeftMouseButtonEffecting )
818         Если (FNodeSnappingManager* SnapManager = GetSnappingManager())
820           Если (SnapManager->BeginDragWithSnap(MyGeometry, MouseEvent))
822             Вызывает Invalidate(EInvalidateWidgetReason::Paint)
823             Возвращает FReply::Handled().CaptureMouse( SharedThis(this) )
826         Иначе
828           Объявляет — FArrangedChildren ArrangedChildren(EVisibility::Visible);
829           Вызывает ArrangeChildNodes(MyGeometry, ArrangedChildren)
831           Объявляет — const int32 NodeUnderMouseIndex = SWidget::FindChildUnderMouse( ArrangedChildren, MouseEvent );
832           Если ( NodeUnderMouseIndex != INDEX_NONE )
837             Объявляет — const FArrangedWidget& NodeGeometry = ArrangedChildren[NodeUnderMouseIndex];
838             Объявляет — const FVector2f MousePositionInNode = NodeGeometry.Geometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
839             Объявляет — TSharedRef<SNode> NodeWidgetUnderMouse = StaticCastSharedRef<SNode>( NodeGeometry.Widget );
841             Если ( NodeWidgetUnderMouse->CanBeSelected(MousePositionInNode) )
844               Вызывает this->OnBeginNodeInteraction(NodeWidgetUnderMouse, MousePositionInNode)
845               Вызывает Invalidate(EInvalidateWidgetReason::Paint)
846               Возвращает FReply::Handled().CaptureMouse( SharedThis(this) )
852         Объявляет — const FVector2f GraphMousePos = PanelCoordToGraphCoord( MyGeometry.AbsoluteToLocal( MouseEvent.GetScreenSpacePosition() ) );
853         Вызывает Marquee.Start( GraphMousePos, FMarqueeOperation::OperationTypeFromMouseEvent(MouseEvent) )
856         Вызывает NodeUnderMousePtr.Reset()
858         Вызывает Invalidate(EInvalidateWidgetReason::Paint)
859         Возвращает FReply::Handled().CaptureMouse( SharedThis(this) )
861       Иначе
863         Возвращает FReply::Unhandled()
```

<a id="sym-1039494"></a>

## SNodePanel::OnMouseButtonDown::__anonbaa83ec70302

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 723 · function

```
SNodePanel::OnMouseButtonDown::__anonbaa83ec70302()
```

Лямбда AST · строки 723–750

```
722 Захват лямбды — [this, &MyGeometry, &MouseEvent]
724 Если (!bAllowPanning)
726   Возвращает FReply::Unhandled()
730 Записывает в ZoomStartOffset значение MyGeometry.AbsoluteToLocal( MouseEvent.GetLastScreenSpacePosition() )
731 Записывает в SoftwareCursorPosition значение PanelCoordToGraphCoord( ZoomStartOffset )
733 Объявляет — FReply ReplyState = FReply::Handled();
734 Вызывает ReplyState.CaptureMouse( SharedThis(this) )
735 Если (GetDefault<UGraphEditorSettings>()->bUseHighPrecisionMouseMovement)
737   Вызывает ReplyState.UseHighPrecisionMouseMovement( SharedThis(this) )
740 Записывает в SoftwareCursorPosition значение PanelCoordToGraphCoord( MyGeometry.AbsoluteToLocal( MouseEvent.GetScreenSpacePosition() ) )
742 Если (!GetDefault<UGraphEditorSettings>()->bUseInterpolationWithManualPanning)
744   Записывает в DeferredMovementTargetObject значение nullptr
746 Вызывает CancelZoomToFit()
748 Вызывает Invalidate(EInvalidateWidgetReason::Paint)
749 Возвращает ReplyState
```

<a id="sym-1039495"></a>

## SNodePanel::OnMouseMove

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 868 · function

```
FReply SNodePanel::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 868–1041

```
870 Объявляет — const bool bIsRightMouseButtonDown = MouseEvent.IsMouseButtonDown( EKeys::RightMouseButton );
871 Объявляет — const bool bIsLeftMouseButtonDown = MouseEvent.IsMouseButtonDown( EKeys::LeftMouseButton );
872 Объявляет — const bool bIsMiddleMouseButtonDown = MouseEvent.IsMouseButtonDown(EKeys::MiddleMouseButton);
873 Объявляет — const FModifierKeysState ModifierKeysState = FSlateApplication::Get().GetModifierKeys();
875 Записывает в PastePosition значение PanelCoordToGraphCoord( MyGeometry.AbsoluteToLocal( MouseEvent.GetScreenSpacePosition() ) )
877 Если ( this->HasMouseCapture() )
879   Вызывает Invalidate(EInvalidateWidgetReason::Paint)
881   Объявляет — const FVector2f CursorDelta = MouseEvent.GetCursorDelta();
883   Обновляет TotalMouseDelta операцией += с CursorDelta.Size()
885   Объявляет — const bool bShouldZoom = bIsRightMouseButtonDown && (bIsLeftMouseButtonDown || bIsMiddleMouseButtonDown || ModifierKeysState.IsAltDown() || FSlateApplication::Get().IsUsingTrackpad());
886   Если (bShouldZoom)
888     Объявляет — FReply ReplyState = FReply::Handled();
890     Обновляет TotalMouseDeltaXY операцией += с CursorDelta.X + CursorDelta.Y
892     Объявляет — const int32 ZoomLevelDelta = FMath::RoundToInt(TotalMouseDeltaXY * NodePanelDefs::MouseZoomScaling);
895     Если (ZoomLevelDelta != 0)
897       Обновляет TotalMouseDeltaXY операцией -= с (static_cast<float>(ZoomLevelDelta) / NodePanelDefs::MouseZoomScaling)
901     Вызывает ChangeZoomLevel(ZoomLevelDelta, ZoomStartOffset, MouseEvent.IsControlDown())
903     Записывает в this->bIsPanning значение false
905     Если (FSlateApplication::Get().IsUsingTrackpad() && ZoomLevelDelta != 0)
907       Записывает в this->bIsZoomingWithTrackpad значение true
908       Записывает в bShowSoftwareCursor значение true
912     Вызывает CancelZoomToFit()
914     Возвращает ReplyState
916   Иначе
916     Если (bIsRightMouseButtonDown)
918       Объявляет — FReply ReplyState = FReply::Handled();
920       Если ( !CursorDelta.IsZero() )
922         Записывает в bShowSoftwareCursor значение true
926       Записывает в PastePosition значение PanelCoordToGraphCoord( 0.5f * MyGeometry.GetLocalSize() )
928       Записывает в this->bIsPanning значение true
929       Вызывает SetViewOffset(GetViewOffset() - CursorDelta / GetZoomAmount())
932       Вызывает CancelZoomToFit()
934       Возвращает ReplyState
936     Иначе
936       Если (bIsMiddleMouseButtonDown)
938         Объявляет — FReply ReplyState = FReply::Handled();
940         Если (!CursorDelta.IsZero())
942           Записывает в bShowSoftwareCursor значение true
946         Записывает в PastePosition значение PanelCoordToGraphCoord(0.5f * MyGeometry.Size)
948         Записывает в this->bIsPanning значение true
949         Вызывает SetViewOffset(GetViewOffset() - CursorDelta / GetZoomAmount())
951         Возвращает ReplyState
953       Иначе
953         Если (bIsLeftMouseButtonDown)
955           Объявляет — TSharedPtr<SNode> NodeBeingDragged = NodeUnderMousePtr.Pin();
957           Если ( GetIsEditable() )
960             Вызывает UpdateViewOffset(MyGeometry, MouseEvent.GetScreenSpacePosition())
962             Объявляет — const bool bCursorInDeadZone = TotalMouseDelta <= FSlateApplication::Get().GetDragTriggerDistance();
964             Если ( NodeBeingDragged.IsValid() )
966               Если ( !bCursorInDeadZone )
969                 Объявляет — FVector2f AnchorNodeNewPos = PanelCoordToGraphCoord( MyGeometry.AbsoluteToLocal( MouseEvent.GetScreenSpacePosition() ) ) - NodeGrabOffset;
972                 Объявляет — const float SnapSize = static_cast<float>(GetSnapGridSize());
973                 Записывает в AnchorNodeNewPos.X значение SnapSize * FMath::RoundToFloat( AnchorNodeNewPos.X / SnapSize )
974                 Записывает в AnchorNodeNewPos.Y значение SnapSize * FMath::RoundToFloat( AnchorNodeNewPos.Y / SnapSize )
977                 Вызывает SelectionManager.StartDraggingNode(NodeBeingDragged->GetObjectBeingDisplayed(), MouseEvent)
981                 Объявляет — const FVector2f AnchorNodeOldPos = NodeBeingDragged->GetPosition2f();
982                 Объявляет — const FVector2f DeltaPos = AnchorNodeNewPos - AnchorNodeOldPos;
987                 Операция — struct FDefferedNodePosition { SNode* Node; FVector2f NewPosition; }
992                 Объявляет — TArray<FDefferedNodePosition> DefferedNodesToMove;
995                 Объявляет — bool bStoreOriginalNodePositions = OriginalNodePositions.Num() == 0;
996                 Цикл — for (decltype(SelectionManager.SelectedNodes)::TIterator NodeIt(SelectionManager.SelectedNodes); NodeIt; ++NodeIt)
998                   Если (TSharedRef<SNode>* pWidget = NodeToWidgetLookup.Find(*NodeIt))
1000                     Объявляет — SNode& Widget = pWidget->Get();
1001                     Объявляет — FDefferedNodePosition NodePosition = { &Widget, Widget.GetPosition2f() + DeltaPos };
1002                     Вызывает DefferedNodesToMove.Add(NodePosition)
1004                     Если (bStoreOriginalNodePositions)
1006                       Записывает в OriginalNodePositions.FindOrAdd(*pWidget) значение Widget.GetPosition2f()
1012                 Объявляет — SNode::FNodeSet NodeFilter;
1014                 Цикл — for (int32 NodeIdx = 0; NodeIdx < DefferedNodesToMove.Num(); ++NodeIdx)
1016                   Вызывает DefferedNodesToMove[NodeIdx].Node->MoveTo(DefferedNodesToMove[NodeIdx].NewPosition, NodeFilter, false)
1021               Возвращает FReply::Handled()
1025           Если ( !NodeBeingDragged.IsValid() )
1028             Объявляет — const FVector2f GraphMousePos = PanelCoordToGraphCoord( MyGeometry.AbsoluteToLocal( MouseEvent.GetScreenSpacePosition() ) );
1029             Вызывает Marquee.Rect.UpdateEndPoint(GraphMousePos)
1031             Вызывает FindNodesAffectedByMarquee( /*out*/ Marquee.AffectedNodes )
1032             Возвращает FReply::Handled()
1036           Вызывает CancelZoomToFit()
1040 Возвращает FReply::Unhandled()
```

<a id="sym-1039496"></a>

## SNodePanel::OnMouseButtonUp

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1044 · function

```
FReply SNodePanel::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1044–1190

```
1046 Объявляет — FReply ReplyState = FReply::Unhandled();
1048 Объявляет — const bool bIsLeftMouseButtonEffecting = MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton;
1049 Объявляет — const bool bIsRightMouseButtonEffecting = MouseEvent.GetEffectingButton() == EKeys::RightMouseButton;
1050 Объявляет — const bool bIsMiddleMouseButtonEffecting = MouseEvent.GetEffectingButton() == EKeys::MiddleMouseButton;
1051 Объявляет — const bool bIsRightMouseButtonDown = MouseEvent.IsMouseButtonDown( EKeys::RightMouseButton );
1052 Объявляет — const bool bIsLeftMouseButtonDown = MouseEvent.IsMouseButtonDown( EKeys::LeftMouseButton );
1053 Объявляет — const bool bIsMiddleMouseButtonDown = MouseEvent.IsMouseButtonDown(EKeys::MiddleMouseButton);
1058 Объявляет — const bool bCursorInDeadZone = TotalMouseDelta <= FSlateApplication::Get().GetDragTriggerDistance();
1061 Объявляет — bool bRemoveSoftwareCursor = false;
1063 Если ((bIsLeftMouseButtonEffecting && bIsRightMouseButtonDown) || (bIsRightMouseButtonEffecting && (bIsLeftMouseButtonDown || (FSlateApplication::Get().IsUsingTrackpad() && bIsZoomingWithTrackpad))) || (bIsMiddleMouseButtonEffecting && bIsRightMouseButtonDown))
1068   Записывает в ReplyState значение FReply::Handled()
1070   Если (bIsLeftMouseButtonDown || FSlateApplication::Get().IsUsingTrackpad())
1073     Записывает в bRemoveSoftwareCursor значение true
1074     Записывает в bIsZoomingWithTrackpad значение false
1075     Вызывает ReplyState.ReleaseMouseCapture()
1078 Иначе
1078   Если ( bIsRightMouseButtonEffecting )
1080     Записывает в ReplyState значение FReply::Handled().ReleaseMouseCapture()
1082     Записывает в bRemoveSoftwareCursor значение true
1084     Объявляет — TSharedPtr<SWidget> WidgetToFocus;
1085     Если (bCursorInDeadZone)
1087       Записывает в WidgetToFocus значение OnSummonContextMenu(MyGeometry, MouseEvent)
1090     Записывает в this->bIsPanning значение false
1092     Если (WidgetToFocus.IsValid())
1094       Вызывает ReplyState.SetUserFocus(WidgetToFocus.ToSharedRef(), EFocusCause::SetDirectly)
1097   Иначе
1097     Если ( bIsMiddleMouseButtonEffecting )
1099       Записывает в ReplyState значение FReply::Handled().ReleaseMouseCapture()
1101       Записывает в bRemoveSoftwareCursor значение true
1103       Записывает в this->bIsPanning значение false
1105     Иначе
1105       Если ( bIsLeftMouseButtonEffecting )
1107         Если (NodeUnderMousePtr.IsValid())
1109           Вызывает OnEndNodeInteraction(NodeUnderMousePtr.Pin().ToSharedRef())
1111           Вызывает FinalizeNodeMovements()
1112           Вызывает ScopedTransactionPtr.Reset()
1115         Если (OnHandleLeftMouseRelease(MyGeometry, MouseEvent))
1119         Иначе
1119           Если ( bCursorInDeadZone )
1122             Если ( NodeUnderMousePtr.IsValid() )
1125               Объявляет — TSharedRef<SNode> NodeWidgetUnderMouse = NodeUnderMousePtr.Pin().ToSharedRef();
1127               Вызывает SelectionManager.ClickedOnNode(NodeWidgetUnderMouse->GetObjectBeingDisplayed(), MouseEvent)
1130               Вызывает NodeUnderMousePtr.Reset()
1132               Если (OnNodeSingleClicked.IsBound())
1134                 Вызывает OnNodeSingleClicked.Execute(NodeWidgetUnderMouse->GetObjectBeingDisplayed())
1138             Иначе
1138               Если (this->HasMouseCapture())
1141                 Вызывает this->SelectionManager.ClearSelectionSet()
1143                 Если (OnSpawnNodeByShortcutAtLocation.IsBound())
1145                   Вызывает OnSpawnNodeByShortcutAtLocation.Execute(LastKeyChordDetected, PanelCoordToGraphCoord( MyGeometry.AbsoluteToLocal( MouseEvent.GetScreenSpacePosition() ) ))
1148                 Записывает в LastKeyChordDetected значение FInputChord()
1151           Иначе
1151             Если ( Marquee.IsValid() )
1153               Объявляет — auto PreviouslySelectedNodes = SelectionManager.SelectedNodes;
1154               Вызывает ApplyMarqueeSelection(Marquee, ObjectPtrDecay(PreviouslySelectedNodes), SelectionManager.SelectedNodes)
1155               Если (SelectionManager.SelectedNodes.Num() > 0 || PreviouslySelectedNodes.Num() > 0)
1157                 Вызывает SelectionManager.OnSelectionChanged.ExecuteIfBound(ObjectPtrDecay(SelectionManager.SelectedNodes))
1162         Записывает в Marquee значение FMarqueeOperation()
1164         Записывает в ReplyState значение FReply::Handled().ReleaseMouseCapture()
1167 Если (bRemoveSoftwareCursor)
1170   Если ( this->HasMouseCapture() )
1172     Объявляет — FSlateRect ThisPanelScreenSpaceRect = MyGeometry.GetLayoutBoundingRect();
1173     Объявляет — const FVector2f ScreenSpaceCursorPos = MyGeometry.LocalToAbsolute( GraphCoordToPanelCoord( SoftwareCursorPosition ) );
1175     Объявляет — FIntPoint BestPositionInViewport( FMath::RoundToInt( FMath::Clamp( ScreenSpaceCursorPos.X, ThisPanelScreenSpaceRect.Left, ThisPanelScreenSpaceRect.Right ) ), FMath::RoundToInt( FMath::Clamp( ScreenSpaceCursorPos.Y, ThisPanelScreenSpaceRect.Top, ThisPanelScreenSpaceRect.Bottom ) ) );
1180     Если (!bCursorInDeadZone)
1182       Вызывает ReplyState.SetMousePos(BestPositionInViewport)
1186   Записывает в bShowSoftwareCursor значение false
1189 Возвращает ReplyState
```

<a id="sym-1039497"></a>

## SNodePanel::OnMouseCaptureLost

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1192 · function

```
void SNodePanel::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

AST · строки 1192–1202

```
1194 Если (OriginalNodePositions.Num() > 0)
1196   Вызывает FinalizeNodeMovements()
1199 Вызывает Invalidate(EInvalidateWidgetReason::Paint)
1201 Вызывает SPanel::OnMouseCaptureLost(CaptureLostEvent)
```

<a id="sym-1039498"></a>

## SNodePanel::OnMouseWheel

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1204 · function

```
FReply SNodePanel::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1204–1215

```
1207 Объявляет — const FVector2f WidgetSpaceCursorPos = MyGeometry.AbsoluteToLocal( MouseEvent.GetScreenSpacePosition() );
1208 Объявляет — const int32 ZoomLevelDelta = FMath::TruncToInt( FMath::RoundFromZero( MouseEvent.GetWheelDelta() ) );
1209 Вызывает ChangeZoomLevel( ZoomLevelDelta, WidgetSpaceCursorPos, MouseEvent.IsControlDown() )
1212 Вызывает CancelZoomToFit()
1214 Возвращает FReply::Handled()
```

<a id="sym-1039499"></a>

## SNodePanel::OnCursorQuery

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1217 · function

```
FCursorReply SNodePanel::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 1217–1222

```
1219 Возвращает bShowSoftwareCursor ? FCursorReply::Cursor( EMouseCursor::None ) : FCursorReply::Cursor( EMouseCursor::Default )
```

<a id="sym-1039500"></a>

## SNodePanel::OnKeyDown

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1224 · function

```
FReply SNodePanel::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 1224–1232

```
1226 Если ( GetIsEditable())
1228   Записывает в LastKeyChordDetected значение FInputChord(InKeyEvent.GetKey(), EModifierKey::FromBools(InKeyEvent.IsControlDown(), InKeyEvent.IsAltDown(), InKeyEvent.IsShiftDown(), InKeyEvent.IsCommandDown()))
1231 Возвращает FReply::Unhandled()
```

<a id="sym-1039501"></a>

## SNodePanel::OnKeyUp

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1234 · function

```
FReply SNodePanel::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 1234–1242

```
1236 Если (LastKeyChordDetected.Key == InKeyEvent.GetKey())
1238   Записывает в LastKeyChordDetected значение FInputChord()
1241 Возвращает FReply::Unhandled()
```

<a id="sym-1039502"></a>

## SNodePanel::OnFocusLost

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1244 · function

```
void SNodePanel::OnFocusLost(const FFocusEvent & InFocusEvent)
```

AST · строки 1244–1247

```
1246 Записывает в LastKeyChordDetected значение FInputChord()
```

<a id="sym-1039503"></a>

## SNodePanel::OnTouchGesture

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1249 · function

```
FReply SNodePanel::OnTouchGesture(const FGeometry & MyGeometry,const FPointerEvent & GestureEvent)
```

AST · строки 1249–1284

```
1251 Объявляет — const EGestureEvent GestureType = GestureEvent.GetGestureType();
1252 Объявляет — const FVector2f& GestureDelta = GestureEvent.GetGestureDelta();
1253 Если (GestureType == EGestureEvent::Magnify)
1255   Обновляет TotalGestureMagnify операцией += с GestureDelta.X
1256   Если (FMath::Abs(TotalGestureMagnify) > 0.07f)
1259     Объявляет — const FVector2f WidgetSpaceCursorPos = MyGeometry.AbsoluteToLocal(GestureEvent.GetScreenSpacePosition());
1260     Объявляет — const int32 ZoomLevelDelta = TotalGestureMagnify > 0.0f ? 1 : -1;
1261     Вызывает ChangeZoomLevel(ZoomLevelDelta, WidgetSpaceCursorPos, GestureEvent.IsControlDown())
1262     Записывает в TotalGestureMagnify значение 0.0f
1266   Вызывает CancelZoomToFit()
1268   Возвращает FReply::Handled()
1270 Иначе
1270   Если (GestureType == EGestureEvent::Scroll)
1272     Объявляет — const EScrollGestureDirection DirectionSetting = GetDefault<ULevelEditorViewportSettings>()->ScrollGestureDirectionForOrthoViewports;
1273     Объявляет — const bool bUseDirectionInvertedFromDevice = DirectionSetting == EScrollGestureDirection::Natural || (DirectionSetting == EScrollGestureDirection::UseSystemSetting && GestureEvent.IsDirectionInvertedFromDevice());
1275     Записывает в this->bIsPanning значение true
1276     Вызывает SetViewOffset(GetViewOffset() - (bUseDirectionInvertedFromDevice == GestureEvent.IsDirectionInvertedFromDevice() ? GestureDelta : -GestureDelta) / GetZoomAmount())
1279     Вызывает CancelZoomToFit()
1281     Возвращает FReply::Handled()
1283 Возвращает FReply::Unhandled()
```

<a id="sym-1039504"></a>

## SNodePanel::OnTouchEnded

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1286 · function

```
FReply SNodePanel::OnTouchEnded(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

AST · строки 1286–1290

```
1288 Записывает в TotalGestureMagnify значение 0.0f
1289 Возвращает FReply::Unhandled()
```

<a id="sym-1039505"></a>

## SNodePanel::GetRelativeLayoutScale

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1292 · function

```
float SNodePanel::GetRelativeLayoutScale(int32 ChildIndex,float LayoutScaleMultiplier) const
```

Возвращает результат GetZoomAmount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1292–1295

```
1294 Возвращает GetZoomAmount()
```

<a id="sym-1039506"></a>

## SNodePanel::FindNodesAffectedByMarquee

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1297 · function

```
void SNodePanel::FindNodesAffectedByMarquee(FGraphPanelSelectionSet & OutAffectedNodes) const
```

AST · строки 1297–1332

```
1299 Вызывает OutAffectedNodes.Empty()
1301 Объявляет — FSlateRect MarqueeSlateRect = Marquee.Rect.ToSlateRect();
1302 Объявляет — const auto FindNodeAffectedByMarquee = [&OutAffectedNodes, &MarqueeSlateRect = std::as_const(MarqueeSlateRect)](const TSharedRef<SNode>& SomeNodeWidget) { const FVector2f NodePosition = SomeNodeWidget->GetPosition2f(); const FVector2f NodeSize = SomeNodeWidget->GetDesiredSizeForMarquee2f(); if (NodeSize.X > 0.f && NodeSize.Y > 0.f) { const FSlateRect NodeGeometryGraphSpace( NodePosition.X, NodePosition.Y, NodePosition.X + NodeSize.X, NodePosition.Y + NodeSize.Y ); const bool bIsInMarqueeRect = FSlateRect::DoRectanglesIntersect( MarqueeSlateRect, NodeGeometryGraphSpace ); if (bIsInMarqueeRect) { // This node is affected by the marquee rect OutAffectedNodes.Add(SomeNodeWidget->GetObjectBeingDisplayed()); } } };
1319 Если (const FNodeSnappingManager* SnapManager = GetSnappingManager())
1321   Вызывает SnapManager->ForEachNode([&FindNodeAffectedByMarquee](const TSharedRef<SNode>& Node) { FindNodeAffectedByMarquee(Node); })
1325   Завершает вызов без значения
1328 Цикл — for ( int32 NodeIndex=0; NodeIndex < Children.Num(); ++NodeIndex )
1330   Вызывает FindNodeAffectedByMarquee(Children[NodeIndex])
```

<a id="sym-1039507"></a>

## SNodePanel::FindNodesAffectedByMarquee::__anonbaa83ec70402

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1303 · function

```
SNodePanel::FindNodesAffectedByMarquee::__anonbaa83ec70402(const TSharedRef<SNode>& SomeNodeWidget)
```

Лямбда AST · строки 1303–1317

```
1302 Захват лямбды — [&OutAffectedNodes, &MarqueeSlateRect = std::as_const(MarqueeSlateRect)]
1304 Объявляет — const FVector2f NodePosition = SomeNodeWidget->GetPosition2f();
1305 Объявляет — const FVector2f NodeSize = SomeNodeWidget->GetDesiredSizeForMarquee2f();
1307 Если (NodeSize.X > 0.f && NodeSize.Y > 0.f)
1309   Объявляет — const FSlateRect NodeGeometryGraphSpace( NodePosition.X, NodePosition.Y, NodePosition.X + NodeSize.X, NodePosition.Y + NodeSize.Y );
1310   Объявляет — const bool bIsInMarqueeRect = FSlateRect::DoRectanglesIntersect( MarqueeSlateRect, NodeGeometryGraphSpace );
1311   Если (bIsInMarqueeRect)
1314     Вызывает OutAffectedNodes.Add(SomeNodeWidget->GetObjectBeingDisplayed())
```

<a id="sym-1039508"></a>

## SNodePanel::FindNodesAffectedByMarquee::__anonbaa83ec70502

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1322 · function

```
SNodePanel::FindNodesAffectedByMarquee::__anonbaa83ec70502(const TSharedRef<SNode>& Node)
```

Лямбда AST · строки 1322–1324

```
1321 Захват лямбды — [&FindNodeAffectedByMarquee]
1323 Вызывает FindNodeAffectedByMarquee(Node)
```

<a id="sym-1039509"></a>

## SNodePanel::ApplyMarqueeSelection

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1334 · function

```
void SNodePanel::ApplyMarqueeSelection(const FMarqueeOperation & InMarquee,const FGraphPanelSelectionSet & CurrentSelection,TSet<TObjectPtr<UObject>> & OutNewSelection)
```

AST · строки 1334–1367

```
1336 Выбор ветви — switch (InMarquee.Operation )
1338   Ветка default
1339   Ветка FMarqueeOperation::Replace
1341     Записывает в OutNewSelection значение ObjectPtrWrap(InMarquee.AffectedNodes)
1343     Выходит из ближайшего цикла или switch — break;
1345   Ветка FMarqueeOperation::Remove
1347     Записывает в OutNewSelection значение ObjectPtrWrap(CurrentSelection.Difference(InMarquee.AffectedNodes))
1349     Выходит из ближайшего цикла или switch — break;
1351   Ветка FMarqueeOperation::Add
1353     Записывает в OutNewSelection значение ObjectPtrWrap(CurrentSelection.Union(InMarquee.AffectedNodes))
1355     Выходит из ближайшего цикла или switch — break;
1357   Ветка FMarqueeOperation::Invert
1360     Объявляет — FGraphPanelSelectionSet ToAdd = InMarquee.AffectedNodes.Difference(CurrentSelection);
1362     Записывает в OutNewSelection значение ObjectPtrWrap(CurrentSelection.Difference(InMarquee.AffectedNodes))
1363     Вызывает OutNewSelection.Append(ObjectPtrWrap(ToAdd))
1365     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1039510"></a>

## SNodePanel::SelectAndCenterObject

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1369 · function

```
void SNodePanel::SelectAndCenterObject(const UObject * ObjectToSelect,bool bCenter)
```

AST · строки 1369–1380

```
1371 Вызывает DeferredSelectionTargetObjects.Empty()
1372 Вызывает DeferredSelectionTargetObjects.Add(ObjectToSelect)
1374 Если ( bCenter )
1376   Записывает в DeferredMovementTargetObject значение ObjectToSelect
1379 Вызывает CancelZoomToFit()
```

<a id="sym-1039511"></a>

## SNodePanel::CenterObject

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1382 · function

```
void SNodePanel::CenterObject(const UObject * ObjectToCenter)
```

AST · строки 1382–1386

```
1384 Записывает в DeferredMovementTargetObject значение ObjectToCenter
1385 Вызывает CancelZoomToFit()
```

<a id="sym-1039512"></a>

## SNodePanel::AddGraphNode

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1389 · function

```
void SNodePanel::AddGraphNode(const TSharedRef<SNodePanel::SNode> & NodeToAdd)
```

AST · строки 1389–1393

```
1391 Вызывает Children.Add( NodeToAdd )
1392 Вызывает NodeToWidgetLookup.Add( NodeToAdd->GetObjectBeingDisplayed(), NodeToAdd )
```

<a id="sym-1039513"></a>

## SNodePanel::RemoveAllNodes

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1396 · function

```
void SNodePanel::RemoveAllNodes()
```

AST · строки 1396–1401

```
1398 Вызывает Children.Empty()
1399 Вызывает NodeToWidgetLookup.Empty()
1400 Вызывает VisibleChildren.Empty()
```

<a id="sym-1039514"></a>

## SNodePanel::PopulateVisibleChildren

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1403 · function

```
void SNodePanel::PopulateVisibleChildren(const FGeometry & AllottedGeometry)
```

AST с фрагментами · строки 1403–1437

```
1405 Объявляет — bool bRequiresSort = false;
1406 Цикл — for (int32 ChildIndex = 0; ChildIndex < Children.Num(); ++ChildIndex)
1408   Объявляет — const TSharedRef<SNode>& SomeChild = Children[ChildIndex];
1409   Если ( !IsNodeCulled(SomeChild, AllottedGeometry) )
1411     Если (VisibleChildren.Find(SomeChild) == INDEX_NONE)
1413       Вызывает VisibleChildren.Add(SomeChild)
1414       Записывает в bRequiresSort значение true
1417   Иначе
1419     Если (VisibleChildren.Find(SomeChild) != INDEX_NONE)
1421       Вызывает VisibleChildren.Remove(SomeChild)
1422       Записывает в bRequiresSort значение true
1429 Если ( bRequiresSort && (VisibleChildren.Num() > 0) )
1431   Операция — struct SNodeLessThanSort { FORCEINLINE bool operator()(const TSharedRef<SNodePanel::SNode>& A, const TSharedRef<SNodePanel::SNode>& B) const { return A.Get() < B.Get(); } }
1435   Вызывает VisibleChildren.Sort( SNodeLessThanSort() )
```

<a id="sym-1039515"></a>

## SNodePanel::PopulateVisibleChildren::SNodeLessThanSort::operator ()

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1433 · function

```
bool SNodePanel::PopulateVisibleChildren::SNodeLessThanSort::operator ()(const TSharedRef<SNodePanel::SNode> & A,const TSharedRef<SNodePanel::SNode> & B) const
```

AST · строки 1433–1433

```
1433 Возвращает A.Get() < B.Get()
```

<a id="sym-1039516"></a>

## SNodePanel::Contains

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1440 · function

```
bool SNodePanel::Contains(UObject * Node) const
```

AST · строки 1440–1443

```
1442 Возвращает NodeToWidgetLookup.Find(Node) != nullptr
```

<a id="sym-1039517"></a>

## SNodePanel::RestoreViewSettings

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1445 · function

```
void SNodePanel::RestoreViewSettings(const UE::Slate::FDeprecateVector2DParameter & InViewOffset,float InZoomAmount,const FGuid & InBookmarkGuid)
```

AST · строки 1445–1472

```
1447 Вызывает SetViewOffset(InViewOffset)
1449 Если (InZoomAmount <= 0.0f)
1452   Записывает в ZoomLevel значение ZoomLevels->GetDefaultZoomLevel()
1453   Записывает в bDeferredZoomToNodeExtents значение true
1455 Иначе
1457   Записывает в ZoomLevel значение ZoomLevels->GetNearestZoomLevel(InZoomAmount)
1458   Записывает в bDeferredZoomToNodeExtents значение false
1460   Вызывает CancelZoomToFit()
1463 Вызывает PostChangedZoom()
1467 Записывает в OldViewOffset значение GetViewOffset()
1468 Записывает в OldZoomAmount значение GetZoomAmount()
1471 Записывает в CurrentBookmarkGuid значение InBookmarkGuid
```

<a id="sym-1039518"></a>

## SNodePanel::GetSnapGridSize

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1474 · function

```
uint32 SNodePanel::GetSnapGridSize()
```

AST · строки 1474–1477

```
1476 Возвращает GetDefault<UEditorStyleSettings>()->GridSnapSize
```

<a id="sym-1039519"></a>

## FancyMod

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1479 · function

```
float FancyMod(float Value,float Size)
```

AST · строки 1479–1482

```
1481 Возвращает ((Value >= 0) ? 0.0f : Size) + FMath::Fmod(Value, Size)
```

<a id="sym-1039520"></a>

## SNodePanel::PaintBackgroundAsLines

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1484 · function

```
void SNodePanel::PaintBackgroundAsLines(const FSlateBrush * BackgroundImage,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 & DrawLayerId) const
```

AST · строки 1484–1590

```
1486 Объявляет — const bool bAntialias = GetDefault<UEditorStyleSettings>()->bAntiAliasGrid;
1488 Объявляет — const int32 RulePeriod = (int32)FAppStyle::GetFloat("Graph.Panel.GridRulePeriod");
1489 Вызывает check(RulePeriod > 0)
1491 Объявляет — const FLinearColor GraphBackGroundImageColor(BackgroundImage->TintColor.GetSpecifiedColor());
1492 Объявляет — const FLinearColor RegularColor(GetDefault<UEditorStyleSettings>()->RegularColor);
1493 Объявляет — const FLinearColor RuleColor(GetDefault<UEditorStyleSettings>()->RuleColor);
1494 Объявляет — const FLinearColor CenterColor(GetDefault<UEditorStyleSettings>()->CenterColor);
1495 Объявляет — const float GraphSmallestGridSize = 8.0f;
1496 Объявляет — const float RawZoomFactor = GetZoomAmount();
1497 Объявляет — const float NominalGridSize = static_cast<float>(GetSnapGridSize());
1499 Объявляет — float ZoomFactor = RawZoomFactor;
1500 Объявляет — float Inflation = 1.0f;
1501 Цикл с условием — while (ZoomFactor*Inflation*NominalGridSize <= GraphSmallestGridSize)
1503   Обновляет Inflation операцией *= с 2.0f
1506 Объявляет — const float GridCellSize = NominalGridSize * ZoomFactor * Inflation;
1508 Объявляет — const float GraphSpaceGridX0 = FancyMod(GetViewOffset().X, Inflation * NominalGridSize * static_cast<float>(RulePeriod));
1509 Объявляет — const float GraphSpaceGridY0 = FancyMod(GetViewOffset().Y, Inflation * NominalGridSize * static_cast<float>(RulePeriod));
1511 Объявляет — float ImageOffsetX = GraphSpaceGridX0 * -ZoomFactor;
1512 Объявляет — float ImageOffsetY = GraphSpaceGridY0 * -ZoomFactor;
1514 Объявляет — const FVector2f ZeroSpace = GraphCoordToPanelCoord(FVector2f::ZeroVector);
1517 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, DrawLayerId, AllottedGeometry.ToPaintGeometry(), BackgroundImage, ESlateDrawEffect::None, GraphBackGroundImageColor )
1526 Объявляет — TArray<FVector2f> LinePoints;
1527 Операция — new (LinePoints) FVector2f(0.0f, 0.0f)
1528 Операция — new (LinePoints) FVector2f(0.0f, 0.0f)
1531 Если (GetDefault<UEditorStyleSettings>()->bUseGrid == true)
1534   Цикл — for (int32 GridIndex = 0; ImageOffsetY < AllottedGeometry.GetLocalSize().Y; ImageOffsetY += GridCellSize, ++GridIndex)
1536     Если (ImageOffsetY >= 0.0f)
1538       Объявляет — const bool bIsRuleLine = (GridIndex % RulePeriod) == 0;
1539       Объявляет — const int32 Layer = bIsRuleLine ? (DrawLayerId + 1) : DrawLayerId;
1541       Объявляет — const FLinearColor* Color = bIsRuleLine ? &RuleColor : &RegularColor;
1542       Если (FMath::IsNearlyEqual(ZeroSpace.Y, ImageOffsetY, 1.0f))
1544         Записывает в Color значение &CenterColor
1547       Записывает в LinePoints[0] значение FVector2f(0.0f, ImageOffsetY)
1548       Записывает в LinePoints[1] значение FVector2f(AllottedGeometry.GetLocalSize().X, ImageOffsetY)
1550       Вызывает FSlateDrawElement::MakeLines( OutDrawElements, Layer, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, *Color, bAntialias)
1562   Цикл — for (int32 GridIndex = 0; ImageOffsetX < AllottedGeometry.GetLocalSize().X; ImageOffsetX += GridCellSize, ++GridIndex)
1564     Если (ImageOffsetX >= 0.0f)
1566       Объявляет — const bool bIsRuleLine = (GridIndex % RulePeriod) == 0;
1567       Объявляет — const int32 Layer = bIsRuleLine ? (DrawLayerId + 1) : DrawLayerId;
1569       Объявляет — const FLinearColor* Color = bIsRuleLine ? &RuleColor : &RegularColor;
1570       Если (FMath::IsNearlyEqual(ZeroSpace.X, ImageOffsetX, 1.0f))
1572         Записывает в Color значение &CenterColor
1575       Записывает в LinePoints[0] значение FVector2f(ImageOffsetX, 0.0f)
1576       Записывает в LinePoints[1] значение FVector2f(ImageOffsetX, AllottedGeometry.GetLocalSize().Y)
1578       Вызывает FSlateDrawElement::MakeLines( OutDrawElements, Layer, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, *Color, bAntialias)
1589 Обновляет DrawLayerId операцией += с 2
```

<a id="sym-1039521"></a>

## SNodePanel::PaintSurroundSunkenShadow

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1592 · function

```
void SNodePanel::PaintSurroundSunkenShadow(const FSlateBrush * ShadowImage,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 DrawLayerId) const
```

AST · строки 1592–1600

```
1594 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, DrawLayerId, AllottedGeometry.ToPaintGeometry(), ShadowImage )
```

<a id="sym-1039522"></a>

## SNodePanel::PaintMarquee

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1602 · function

```
void SNodePanel::PaintMarquee(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 DrawLayerId) const
```

AST · строки 1602–1613

```
1604 Если (Marquee.IsValid())
1606   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, DrawLayerId, AllottedGeometry.ToPaintGeometry( Marquee.Rect.GetSize()*GetZoomAmount(), FSlateLayoutTransform(GraphCoordToPanelCoord(Marquee.Rect.GetUpperLeft())) ), FAppStyle::GetBrush(TEXT("MarqueeSelection")) )
```

<a id="sym-1039523"></a>

## SNodePanel::PaintSoftwareCursor

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1615 · function

```
void SNodePanel::PaintSoftwareCursor(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 DrawLayerId) const
```

AST · строки 1615–1631

```
1617 Если ( !bShowSoftwareCursor )
1619   Завершает вызов без значения
1623 Объявляет — const FSlateBrush* Brush = FAppStyle::GetBrush(bIsPanning ? TEXT("SoftwareCursor_Grab") : TEXT("SoftwareCursor_UpDown"));
1625 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, DrawLayerId, AllottedGeometry.ToPaintGeometry( Brush->ImageSize, FSlateLayoutTransform(GraphCoordToPanelCoord( SoftwareCursorPosition ) - ( Brush->ImageSize / 2 )) ), Brush )
```

<a id="sym-1039524"></a>

## SNodePanel::PaintComment

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1633 · function

```
void SNodePanel::PaintComment(const FString & CommentText,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 DrawLayerId,const FLinearColor & CommentTinting,float & HeightAboveNode,const FWidgetStyle & InWidgetStyle) const
```

AST · строки 1633–1688

```
1637 Объявляет — const FSlateBrush* CommentCalloutArrow = FAppStyle::GetBrush(TEXT("Graph.Node.CommentArrow"));
1638 Объявляет — const FSlateBrush* CommentCalloutBubble = FAppStyle::GetBrush(TEXT("Graph.Node.CommentBubble"));
1639 Объявляет — const FSlateFontInfo CommentFont = FAppStyle::GetFontStyle( TEXT("Graph.Node.CommentFont") );
1640 Объявляет — const FSlateColor CommentTextColor = FAppStyle::GetColor( TEXT("Graph.Node.Comment.TextColor") );
1641 Объявляет — const FVector2f CommentBubblePadding = UE::Slate::CastToVector2f(FAppStyle::GetVector( TEXT("Graph.Node.Comment.BubblePadding") ));
1643 Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
1644 Объявляет — FVector2f CommentTextSize = FontMeasureService->Measure( CommentText, CommentFont ) + (CommentBubblePadding * 2);
1646 Объявляет — const float PositionBias = HeightAboveNode;
1647 Обновляет HeightAboveNode операцией += с CommentTextSize.Y + 8.0f
1649 Объявляет — const FVector2f CommentBubbleOffset = FVector2f(0, -(CommentTextSize.Y + CommentCalloutArrow->ImageSize.Y) - PositionBias);
1650 Объявляет — const FVector2f CommentBubbleArrowOffset = FVector2f( CommentCalloutArrow->ImageSize.X, -CommentCalloutArrow->ImageSize.Y - PositionBias);
1654 Объявляет — static constexpr int32 CommentBubbleLayer = 100;
1656 Объявляет — const int32 DrawingLayer = DrawLayerId + CommentBubbleLayer;
1659 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, DrawingLayer - 1, // Put the background 1 layer behind, so the text is on top AllottedGeometry.ToPaintGeometry(CommentTextSize, FSlateLayoutTransform(CommentBubbleOffset)), CommentCalloutBubble, ESlateDrawEffect::None, CommentTinting )
1668 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, DrawingLayer - 1, // Put the background 1 layer behind, so the text is on top AllottedGeometry.ToPaintGeometry( CommentCalloutArrow->ImageSize, FSlateLayoutTransform(CommentBubbleArrowOffset) ), CommentCalloutArrow, ESlateDrawEffect::None, CommentTinting )
1678 Вызывает FSlateDrawElement::MakeText( OutDrawElements, DrawingLayer, AllottedGeometry.ToPaintGeometry( CommentTextSize, FSlateLayoutTransform(CommentBubbleOffset + CommentBubblePadding) ), CommentText, CommentFont, ESlateDrawEffect::None, CommentTextColor.GetColor( InWidgetStyle ) )
```

<a id="sym-1039525"></a>

## SNodePanel::IsNodeCulled

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1690 · function

```
bool SNodePanel::IsNodeCulled(const TSharedRef<SNode> & Node,const FGeometry & AllottedGeometry) const
```

AST · строки 1690–1710

```
1692 Если ( Node->ShouldAllowCulling() )
1694   Объявляет — const FVector2f MinClipArea = AllottedGeometry.GetDrawSize() * -NodePanelDefs::GuardBandArea;
1695   Объявляет — const FVector2f MaxClipArea = AllottedGeometry.GetDrawSize() * ( 1.f + NodePanelDefs::GuardBandArea );
1696   Объявляет — const FVector2f NodeTopLeft = GraphCoordToPanelCoord( Node->GetPosition2f() );
1697   Объявляет — const FVector2f NodeBottomRight = GraphCoordToPanelCoord( Node->GetPosition2f() + Node->GetDesiredSize() );
1699   Возвращает NodeBottomRight.X < MinClipArea.X || NodeBottomRight.Y < MinClipArea.Y || NodeTopLeft.X > MaxClipArea.X || NodeTopLeft.Y > MaxClipArea.Y
1705 Иначе
1707   Возвращает false
```

<a id="sym-1039526"></a>

## SNodePanel::GetBoundsForNode

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1711 · function

```
bool SNodePanel::GetBoundsForNode(const UObject * InNode,FVector2D & MinCorner,FVector2D & MaxCorner,float Padding) const
```

AST · строки 1711–1719

```
1713 Объявляет — FVector2f TempMinCorner, TempMaxCorner;
1714 Объявляет — bool bRetVal = SNodePanel::GetBoundsForNode(InNode, TempMinCorner, TempMaxCorner, Padding);
1715 Записывает в MinCorner значение FVector2D(TempMinCorner)
1716 Записывает в MaxCorner значение FVector2D(TempMaxCorner)
1718 Возвращает bRetVal
```

<a id="sym-1039527"></a>

## SNodePanel::GetBoundsForNode

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1721 · function

```
bool SNodePanel::GetBoundsForNode(const UObject * InNode,FVector2f & MinCorner,FVector2f & MaxCorner,float Padding) const
```

AST · строки 1721–1752

```
1723 Записывает в MinCorner значение FVector2f(MAX_FLT, MAX_FLT)
1724 Записывает в MaxCorner значение FVector2f(-MAX_FLT, -MAX_FLT)
1726 Объявляет — bool bValid = false;
1728 Объявляет — const TSharedRef<SNode>* pWidget = (InNode) ? NodeToWidgetLookup.Find(InNode) : nullptr;
1729 Если (pWidget)
1731   Объявляет — const SNode& Widget = pWidget->Get();
1732   Объявляет — const FVector2f Lower = Widget.GetPosition2f();
1733   Объявляет — const FVector2f Upper = Lower + Widget.GetDesiredSize();
1735   Записывает в MinCorner.X значение FMath::Min(MinCorner.X, Lower.X)
1736   Записывает в MinCorner.Y значение FMath::Min(MinCorner.Y, Lower.Y)
1737   Записывает в MaxCorner.X значение FMath::Max(MaxCorner.X, Upper.X)
1738   Записывает в MaxCorner.Y значение FMath::Max(MaxCorner.Y, Upper.Y)
1740   Записывает в bValid значение true
1743 Если (bValid)
1745   Обновляет MinCorner.X операцией -= с Padding
1746   Обновляет MinCorner.Y операцией -= с Padding
1747   Обновляет MaxCorner.X операцией += с Padding
1748   Обновляет MaxCorner.Y операцией += с Padding
1751 Возвращает bValid
```

<a id="sym-1039528"></a>

## SNodePanel::GetBoundsForNodes

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1753 · function

```
bool SNodePanel::GetBoundsForNodes(bool bSelectionSetOnly,FVector2D & MinCorner,FVector2D & MaxCorner,float Padding) const
```

AST · строки 1753–1761

```
1755 Объявляет — FVector2f TempMinCorner, TempMaxCorner;
1756 Объявляет — bool bRetVal = SNodePanel::GetBoundsForNodes(bSelectionSetOnly, TempMinCorner, TempMaxCorner, Padding);
1757 Записывает в MinCorner значение FVector2D(TempMinCorner)
1758 Записывает в MaxCorner значение FVector2D(TempMaxCorner)
1760 Возвращает bRetVal
```

<a id="sym-1039529"></a>

## SNodePanel::GetBoundsForNodes

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1763 · function

```
bool SNodePanel::GetBoundsForNodes(bool bSelectionSetOnly,FVector2f & MinCorner,FVector2f & MaxCorner,float Padding) const
```

AST · строки 1763–1815

```
1765 Записывает в MinCorner значение FVector2f(MAX_FLT, MAX_FLT)
1766 Записывает в MaxCorner значение FVector2f(-MAX_FLT, -MAX_FLT)
1768 Объявляет — bool bValid = false;
1770 Если (bSelectionSetOnly && (SelectionManager.GetSelectedNodes().Num() > 0))
1772   Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectionManager.GetSelectedNodes()); NodeIt; ++NodeIt)
1774     Объявляет — const TSharedRef<SNode>* pWidget = NodeToWidgetLookup.Find(*NodeIt);
1775     Если (pWidget != nullptr)
1777       Объявляет — SNode& Widget = pWidget->Get();
1778       Объявляет — const FVector2f Lower = Widget.GetPosition2f();
1779       Объявляет — const FVector2f Upper = Lower + Widget.GetDesiredSize();
1781       Записывает в MinCorner.X значение FMath::Min(MinCorner.X, Lower.X)
1782       Записывает в MinCorner.Y значение FMath::Min(MinCorner.Y, Lower.Y)
1783       Записывает в MaxCorner.X значение FMath::Max(MaxCorner.X, Upper.X)
1784       Записывает в MaxCorner.Y значение FMath::Max(MaxCorner.Y, Upper.Y)
1785       Записывает в bValid значение true
1789 Иначе
1791   Записывает в bValid значение NodeToWidgetLookup.Num() > 0
1792   Цикл — for (auto NodeIt = NodeToWidgetLookup.CreateConstIterator(); NodeIt; ++NodeIt)
1794     Объявляет — SNode& Widget = NodeIt.Value().Get();
1796     Объявляет — const FVector2f Lower = Widget.GetPosition2f();
1797     Объявляет — const FVector2f Upper = Lower + Widget.GetDesiredSize();
1799     Записывает в MinCorner.X значение FMath::Min(MinCorner.X, Lower.X)
1800     Записывает в MinCorner.Y значение FMath::Min(MinCorner.Y, Lower.Y)
1801     Записывает в MaxCorner.X значение FMath::Max(MaxCorner.X, Upper.X)
1802     Записывает в MaxCorner.Y значение FMath::Max(MaxCorner.Y, Upper.Y)
1806 Если (bValid)
1808   Обновляет MinCorner.X операцией -= с Padding
1809   Обновляет MinCorner.Y операцией -= с Padding
1810   Обновляет MaxCorner.X операцией += с Padding
1811   Обновляет MaxCorner.Y операцией += с Padding
1814 Возвращает bValid
```

<a id="sym-1039530"></a>

## SNodePanel::ScrollToLocation

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1817 · function

```
bool SNodePanel::ScrollToLocation(const FGeometry & MyGeometry,FVector2f DesiredCenterPosition,const float InDeltaTime)
```

AST · строки 1817–1827

```
1819 Объявляет — const FVector2f HalfOFScreenInGraphSpace = 0.5f * MyGeometry.GetLocalSize() / GetZoomAmount();
1820 Объявляет — FVector2f CurrentPosition = GetViewOffset() + HalfOFScreenInGraphSpace;
1822 Объявляет — FVector2f NewPosition = FMath::Vector2DInterpTo(CurrentPosition, DesiredCenterPosition, InDeltaTime, 10.f);
1823 Вызывает SetViewOffset(NewPosition - HalfOFScreenInGraphSpace)
1826 Возвращает ((NewPosition - DesiredCenterPosition).SizeSquared() < 1.f)
```

<a id="sym-1039531"></a>

## SNodePanel::ZoomToLocation

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1829 · function

```
bool SNodePanel::ZoomToLocation(const FVector2f & CurrentSizeWithoutZoom,const FVector2f & InDesiredSize,bool bDoneScrolling)
```

AST · строки 1829–1893

```
1831 Если (!bAllowZoom)
1833   Возвращает false
1836 Если (bAllowContinousZoomInterpolation && ZoomLevelGraphFade.IsPlaying())
1838   Возвращает false
1841 Объявляет — const int32 DefaultZoomLevel = ZoomLevels->GetDefaultZoomLevel();
1842 Объявляет — const int32 NumZoomLevels = ZoomLevels->GetNumZoomLevels();
1843 Объявляет — int32 DesiredZoom = DefaultZoomLevel;
1846 Цикл — for (int32 Zoom = 0; Zoom < DefaultZoomLevel; ++Zoom)
1848   Объявляет — const FVector2f SizeWithZoom = CurrentSizeWithoutZoom / ZoomLevels->GetZoomAmount(Zoom);
1849   Объявляет — const FVector2f LeftOverSize = SizeWithZoom - InDesiredSize;
1851   Если ((InDesiredSize.X > SizeWithZoom.X) || (InDesiredSize.Y > SizeWithZoom.Y))
1854     Записывает в DesiredZoom значение FMath::Max(0, Zoom - 1)
1855     Выходит из ближайшего цикла или switch — break;
1859 Если (DesiredZoom != ZoomLevel)
1861   Если (bAllowContinousZoomInterpolation)
1864     Записывает в PreviousZoomLevel значение ZoomLevel
1865     Записывает в ZoomLevel значение FMath::Clamp(DesiredZoom, 0, NumZoomLevels-1)
1866     Вызывает ZoomLevelGraphFade.Play( this->AsShared() )
1867     Возвращает false
1869   Иначе
1872     Если (DesiredZoom < ZoomLevel)
1875       Записывает в ZoomLevel значение PreviousZoomLevel = DesiredZoom
1876       Вызывает ZoomLevelFade.Play( this->AsShared() )
1878     Иначе
1881       Если (bDoneScrolling)
1883         Записывает в ZoomLevel значение PreviousZoomLevel = DesiredZoom
1884         Вызывает ZoomLevelFade.Play( this->AsShared() )
1889   Вызывает PostChangedZoom()
1892 Возвращает true
```

<a id="sym-1039532"></a>

## SNodePanel::ZoomToFit

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1895 · function

```
void SNodePanel::ZoomToFit(bool bOnlySelection)
```

AST · строки 1895–1905

```
1897 Если (!bAllowZoom)
1899   Завершает вызов без значения
1902 Записывает в bDeferredZoomToNodeExtents значение true
1903 Записывает в bDeferredZoomToSelection значение bOnlySelection
1904 Записывает в ZoomPadding значение NodePanelDefs::DefaultZoomPadding
```

<a id="sym-1039533"></a>

## SNodePanel::ZoomToTarget

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1907 · function

```
void SNodePanel::ZoomToTarget(const FVector2f & TopLeft,const FVector2f & BottomRight)
```

AST · строки 1907–1920

```
1909 Если (!bAllowZoom)
1911   Завершает вызов без значения
1914 Записывает в bDeferredZoomToNodeExtents значение false
1916 Записывает в ZoomTargetTopLeft значение TopLeft
1917 Записывает в ZoomTargetBottomRight значение BottomRight
1919 Вызывает RequestZoomToFit()
```

<a id="sym-1039534"></a>

## SNodePanel::ChangeZoomLevel

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1922 · function

```
void SNodePanel::ChangeZoomLevel(int32 ZoomLevelDelta,const FVector2f & WidgetSpaceZoomOrigin,bool bOverrideZoomLimiting)
```

AST · строки 1922–1966

```
1924 Если (!bAllowZoom)
1926   Завершает вызов без значения
1930 Объявляет — const FVector2f PointToMaintainGraphSpace = PanelCoordToGraphCoord( WidgetSpaceZoomOrigin );
1932 Объявляет — const int32 DefaultZoomLevel = ZoomLevels->GetDefaultZoomLevel();
1933 Объявляет — const int32 NumZoomLevels = ZoomLevels->GetNumZoomLevels();
1934 Объявляет — EGraphZoomLimitHandling ZoomLimitHandling = ZoomLevels->GetZoomLimitHandling();
1936 Объявляет — bool bAllowLimitBreak = (bOverrideZoomLimiting && ZoomLimitHandling == EGraphZoomLimitHandling::Default) || ZoomLimitHandling == EGraphZoomLimitHandling::AllowLimitBreak;
1937 Объявляет — const bool bAllowFullZoomRange = // To zoom in past 1:1 the user must press control (ZoomLevel == DefaultZoomLevel && ZoomLevelDelta > 0 && bAllowLimitBreak) || // If they are already zoomed in past 1:1, user may zoom freely (ZoomLevel > DefaultZoomLevel);
1944 Объявляет — const int32 OldZoomLevel = ZoomLevel;
1946 Если ( bAllowFullZoomRange )
1948   Записывает в ZoomLevel значение FMath::Clamp( ZoomLevel + ZoomLevelDelta, 0, NumZoomLevels-1 )
1950 Иначе
1953   Записывает в ZoomLevel значение FMath::Clamp( ZoomLevel + ZoomLevelDelta, 0, DefaultZoomLevel )
1956 Если (OldZoomLevel != ZoomLevel)
1958   Вызывает PostChangedZoom()
1962 Вызывает ZoomLevelFade.Play( this->AsShared() )
1965 Вызывает this->SetViewOffset(PointToMaintainGraphSpace - WidgetSpaceZoomOrigin / GetZoomAmount())
```

<a id="sym-1039535"></a>

## SNodePanel::SetZoomLevel

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1968 · function

```
void SNodePanel::SetZoomLevel(int32 InZoomLevel)
```

AST · строки 1968–1979

```
1970 Если (!ZoomLevels)
1972   Завершает вызов без значения
1974 Если (InZoomLevel >= 0 && InZoomLevel < ZoomLevels->GetNumZoomLevels())
1976   Записывает в ZoomLevel значение InZoomLevel
1977   Вызывает PostChangedZoom()
```

<a id="sym-1039536"></a>

## SNodePanel::GetBoundsForSelectedNodes

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1981 · function

```
bool SNodePanel::GetBoundsForSelectedNodes(class FSlateRect & Rect,float Padding)
```

AST · строки 1981–1992

```
1983 Объявляет — bool Result = false;
1984 Если (SelectionManager.GetSelectedNodes().Num() > 0)
1986   Объявляет — FVector2f MinCorner, MaxCorner;
1987   Записывает в Result значение GetBoundsForNodes(true, MinCorner, MaxCorner,Padding)
1989   Записывает в Rect значение FSlateRect(MinCorner.X, MinCorner.Y, MaxCorner.X, MaxCorner.Y)
1991 Возвращает Result
```

<a id="sym-1039537"></a>

## SNodePanel::GetPastePosition

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1994 · function

```
UE::Slate::FDeprecateVector2DResult SNodePanel::GetPastePosition() const
```

AST · строки 1994–1997

```
1996 Возвращает PastePosition
```

<a id="sym-1039538"></a>

## SNodePanel::HasDeferredObjectFocus

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 1999 · function

```
bool SNodePanel::HasDeferredObjectFocus() const
```

Результат определяет оператор != для левого операнда DeferredMovementTargetObject и правого операнда nullptr.

AST · строки 1999–2002

```
2001 Возвращает DeferredMovementTargetObject != nullptr
```

<a id="sym-1039539"></a>

## SNodePanel::HasDeferredZoomDestination

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 2004 · function

```
bool SNodePanel::HasDeferredZoomDestination() const
```

AST · строки 2004–2007

```
2006 Возвращает HasDeferredObjectFocus() || bDeferredZoomToSelection || bDeferredZoomToNodeExtents
```

<a id="sym-1039540"></a>

## SNodePanel::FinalizeNodeMovements

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 2009 · function

```
void SNodePanel::FinalizeNodeMovements()
```

AST · строки 2009–2064

```
2011 Если (FNodeSnappingManager* SnapManager = GetSnappingManager())
2013   Если (SnapManager->FinalizeNodeMovements())
2015     Завершает вызов без значения
2020 Если (OriginalNodePositions.Num() > 0)
2023   Объявляет — TMap<SNode*, FVector2f> CurrentNodePositions;
2025   Цикл — for (decltype(SelectionManager.SelectedNodes)::TIterator NodeIt(SelectionManager.SelectedNodes); NodeIt; ++NodeIt)
2027     Объявляет — TSharedRef<SNode>* pWidget = NodeToWidgetLookup.Find(*NodeIt);
2028     Если (pWidget != nullptr)
2030       Объявляет — SNode& Widget = pWidget->Get();
2031       Записывает в CurrentNodePositions.FindOrAdd(&Widget) значение Widget.GetPosition2f()
2036   Объявляет — SNode::FNodeSet OriginalNodeFilter;
2038   Перебор — for (TPair<TWeakPtr<SNode>, FVector2f>& OriginalNodePosition : OriginalNodePositions)
2040     Если (OriginalNodePosition.Key.IsValid())
2042       Вызывает OriginalNodePosition.Key.Pin()->MoveTo(OriginalNodePosition.Value, OriginalNodeFilter, false)
2046   Вызывает OriginalNodePositions.Reset()
2048   Если (CurrentNodePositions.Num() > 0)
2050     Объявляет — FScopedTransaction NodeMoveTransaction( CurrentNodePositions.Num() > 1 ? NSLOCTEXT("GraphEditor", "MoveNodesAction", "Move Nodes") : NSLOCTEXT("GraphEditor", "MoveNodeAction", "Move Node"));
2056     Объявляет — SNode::FNodeSet CurrentNodeFilter;
2058     Перебор — for (TPair<SNode*, FVector2f>& CurrentNodePosition : CurrentNodePositions)
2060       Вызывает CurrentNodePosition.Key->MoveTo(CurrentNodePosition.Value, CurrentNodeFilter, true)
```

<a id="sym-1039541"></a>

## SNodePanel::PostChangedZoom

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 2066 · function

```
void SNodePanel::PostChangedZoom()
```

AST · строки 2066–2073

```
2068 Записывает в CurrentLOD значение ZoomLevels->GetLOD(ZoomLevel)
2071 Вызывает CurrentBookmarkGuid.Invalidate()
2072 Вызывает Invalidate(EInvalidateWidgetReason::Prepass)
```

<a id="sym-1039542"></a>

## SNodePanel::RequestZoomToFit

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 2075 · function

```
void SNodePanel::RequestZoomToFit()
```

AST · строки 2075–2081

```
2077 Если (!ActiveTimerHandle.IsValid())
2079   Записывает в ActiveTimerHandle значение RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &SNodePanel::HandleZoomToFit))
```

<a id="sym-1039543"></a>

## SNodePanel::CancelZoomToFit

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 2083 · function

```
void SNodePanel::CancelZoomToFit()
```

AST · строки 2083–2093

```
2085 Если (ActiveTimerHandle.IsValid())
2088   Записывает в ZoomPadding значение NodePanelDefs::DefaultZoomPadding
2089   Записывает в ZoomTargetTopLeft значение FVector2f::ZeroVector
2090   Записывает в ZoomTargetBottomRight значение FVector2f::ZeroVector
2091   Вызывает UnRegisterActiveTimer(ActiveTimerHandle.Pin().ToSharedRef())
```

<a id="sym-1039544"></a>

## SNodePanel::OnSelectionChanged

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 2095 · function

```
void SNodePanel::OnSelectionChanged(const TSet<UObject * > & Objects)
```

Передаёт управление Invalidate с аргументами EInvalidateWidgetReason::Paint. Сам вызов записан как отдельная инструкция.

AST · строки 2095–2098

```
2097 Вызывает Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-1039545"></a>

## SNodePanel::HasMoved

Source/Editor/GraphEditor/Private/SNodePanel.cpp, строка 2100 · function

```
bool SNodePanel::HasMoved() const
```

AST · строки 2100–2103

```
2102 Возвращает (!FMath::IsNearlyEqual(GetZoomAmount(), OldZoomAmount) || !GetViewOffset().Equals(OldViewOffset, SMALL_NUMBER))
```

<a id="sym-1039546"></a>

## FKismetConnectionDrawingPolicy::FTimePair::FTimePair

Source/Editor/GraphEditor/Public/BlueprintConnectionDrawingPolicy.h, строка 44 · function

```
FKismetConnectionDrawingPolicy::FTimePair::FTimePair()
```

AST · строки 44–48

```
45 Инициализирует — : PredExecTime(0.0) , ThisExecTime(0.0)
47 Пустое тело функции.
```

<a id="sym-1039547"></a>

## FKismetConnectionDrawingPolicy::TreatWireAsExecutionPin

Source/Editor/GraphEditor/Public/BlueprintConnectionDrawingPolicy.h, строка 88 · prototype

```
UE_API bool FKismetConnectionDrawingPolicy::TreatWireAsExecutionPin(UEdGraphPin * InputPin,UEdGraphPin * OutputPin) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038097)

Комментарий исходника

```
Should this wire be treated as an execution pin, querying the execution trace for connected nodes to draw it differently?
```

<a id="sym-1039548"></a>

## FKismetConnectionDrawingPolicy::GetTargetBlueprint

Source/Editor/GraphEditor/Public/BlueprintConnectionDrawingPolicy.h, строка 91 · prototype

```
UE_API UBlueprint * FKismetConnectionDrawingPolicy::GetTargetBlueprint() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038092)

Комментарий исходника

```
Determines the target Blueprint for querying the active debugging context.
```

<a id="sym-1039549"></a>

## FKismetConnectionDrawingPolicy::CanBuildRoadmap

Source/Editor/GraphEditor/Public/BlueprintConnectionDrawingPolicy.h, строка 94 · prototype

```
UE_API bool FKismetConnectionDrawingPolicy::CanBuildRoadmap(UBlueprint * TargetBP) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038093)

Комментарий исходника

```
Determines if the given Blueprint context has a valid object for debugging.
```

<a id="sym-1039550"></a>

## FKismetConnectionDrawingPolicy::FKismetConnectionDrawingPolicy

Source/Editor/GraphEditor/Public/BlueprintConnectionDrawingPolicy.h, строка 97 · prototype

```
UE_API FKismetConnectionDrawingPolicy::FKismetConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038090)

<a id="sym-1039551"></a>

## FKismetConnectionDrawingPolicy::BuildExecutionRoadmap

Source/Editor/GraphEditor/Public/BlueprintConnectionDrawingPolicy.h, строка 99 · prototype

```
UE_API void FKismetConnectionDrawingPolicy::BuildExecutionRoadmap()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038095)

<a id="sym-1039552"></a>

## FKismetConnectionDrawingPolicy::CanBuildRoadmap

Source/Editor/GraphEditor/Public/BlueprintConnectionDrawingPolicy.h, строка 101 · prototype

```
UE_API bool FKismetConnectionDrawingPolicy::CanBuildRoadmap() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038094)

<a id="sym-1039553"></a>

## FKismetConnectionDrawingPolicy::CalculateEnvelopeAlphas

Source/Editor/GraphEditor/Public/BlueprintConnectionDrawingPolicy.h, строка 103 · prototype

```
UE_API void FKismetConnectionDrawingPolicy::CalculateEnvelopeAlphas(double ExecutionTime,float & AttackAlpha,float & SustainAlpha) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038096)

<a id="sym-1039554"></a>

## FKismetConnectionDrawingPolicy::DetermineWiringStyle

Source/Editor/GraphEditor/Public/BlueprintConnectionDrawingPolicy.h, строка 106 · prototype

```
UE_API void FKismetConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FConnectionParams & Params)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038105)

Комментарий исходника

```
FConnectionDrawingPolicy interface
```

<a id="sym-1039555"></a>

## FKismetConnectionDrawingPolicy::Draw

Source/Editor/GraphEditor/Public/BlueprintConnectionDrawingPolicy.h, строка 107 · prototype

```
UE_API void FKismetConnectionDrawingPolicy::Draw(TMap<TSharedRef<SWidget>,FArrangedWidget> & PinGeometries,FArrangedChildren & ArrangedNodes)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038091)

<a id="sym-1039556"></a>

## FKismetConnectionDrawingPolicy::DetermineStyleOfExecWire

Source/Editor/GraphEditor/Public/BlueprintConnectionDrawingPolicy.h, строка 110 · prototype

```
UE_API void FKismetConnectionDrawingPolicy::DetermineStyleOfExecWire(float & Thickness,FLinearColor & WireColor,bool & bDrawBubbles,const FTimePair & Times)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038099)

<a id="sym-1039557"></a>

## FKismetConnectionDrawingPolicy::SetIncompatiblePinDrawState

Source/Editor/GraphEditor/Public/BlueprintConnectionDrawingPolicy.h, строка 112 · prototype

```
UE_API void FKismetConnectionDrawingPolicy::SetIncompatiblePinDrawState(const TSharedPtr<SGraphPin> & StartPin,const TSet<TSharedRef<SWidget>> & VisiblePins)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038106)

<a id="sym-1039558"></a>

## FKismetConnectionDrawingPolicy::ResetIncompatiblePinDrawState

Source/Editor/GraphEditor/Public/BlueprintConnectionDrawingPolicy.h, строка 113 · prototype

```
UE_API void FKismetConnectionDrawingPolicy::ResetIncompatiblePinDrawState(const TSet<TSharedRef<SWidget>> & VisiblePins)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038107)

<a id="sym-1039559"></a>

## FKismetConnectionDrawingPolicy::AreNodesGraphicallySequential

Source/Editor/GraphEditor/Public/BlueprintConnectionDrawingPolicy.h, строка 124 · prototype

```
UE_API bool FKismetConnectionDrawingPolicy::AreNodesGraphicallySequential(UEdGraphNode * InputNode,UEdGraphNode * OutputNode) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038098)

Комментарий исходника

```
Checks that the specified nodes are connected in the graph directly by an 
exec pin.

@param  InputNode	The node whose exec output(s) should be connected to OutputNode.
@param  OutputNode	The node whose exec input should be coming from the InputNode.
@return True if the two nodes are connected in the graph, otherwise false.
```

<a id="sym-1039560"></a>

## FKismetConnectionDrawingPolicy::BackTraceExecPath

Source/Editor/GraphEditor/Public/BlueprintConnectionDrawingPolicy.h, строка 140 · prototype

```
UE_API FTimePair const * FKismetConnectionDrawingPolicy::BackTraceExecPath(UEdGraphPin const * const OutputPin,FExecPairingMap const * const NodeExecutionList)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038100)

Комментарий исходника

```
With the introduction of "reroute" (UK2Node_Knot) nodes, we have to 
backtrace to find a node that was actually executed before the one in 
question (knot nodes are removed at compile time, and therefore never
executed).

This function recursively searches for any pins feeding the OutputPin (or 
the OutputPin itself); it looks for a pin on a non-reroute node (one that
is listed in NodeExecutionList).

@param  OutputPin			An exec pin, leading into the node in question (an output pin on some other node).
@param  NodeExecutionList	A list of pins that feed the execution of a specific node.
@return Null if OutputPin did not cause the invocation of the node in question, otherwise a valid time pair denoting when the node was executed.
```

<a id="sym-1039561"></a>

## FKismetConnectionDrawingPolicy::ShouldChangeTangentForKnot

Source/Editor/GraphEditor/Public/BlueprintConnectionDrawingPolicy.h, строка 142 · prototype

```
UE_API bool FKismetConnectionDrawingPolicy::ShouldChangeTangentForKnot(class UK2Node_Knot * Knot)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038104)

<a id="sym-1039562"></a>

## FKismetConnectionDrawingPolicy::GetAverageConnectedPosition

Source/Editor/GraphEditor/Public/BlueprintConnectionDrawingPolicy.h, строка 143 · prototype

```
UE_API bool FKismetConnectionDrawingPolicy::GetAverageConnectedPosition(class UK2Node_Knot * Knot,EEdGraphPinDirection Direction,FVector2f & OutPos) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038103)

<a id="sym-1039563"></a>

## FKismetConnectionDrawingPolicy::FindPinCenter

Source/Editor/GraphEditor/Public/BlueprintConnectionDrawingPolicy.h, строка 144 · prototype

```
UE_API bool FKismetConnectionDrawingPolicy::FindPinCenter(UEdGraphPin * Pin,FVector2f & OutCenter) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038101)

<a id="sym-1039564"></a>

## FKismetConnectionDrawingPolicy::GetObjectBeingDebugged

Source/Editor/GraphEditor/Public/BlueprintConnectionDrawingPolicy.h, строка 145 · prototype

```
UE_API UObject * FKismetConnectionDrawingPolicy::GetObjectBeingDebugged(UBlueprint * TargetBP)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038102)

<a id="sym-1039565"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 38 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogConnectionDrawingPolicy,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1039566"></a>

## FGeometryHelper::VerticalMiddleLeftOf

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 46 · prototype

```
UE_API UE::Slate::FDeprecateVector2DResult FGeometryHelper::VerticalMiddleLeftOf(const FGeometry & SomeGeometry)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038109)

<a id="sym-1039567"></a>

## FGeometryHelper::VerticalMiddleRightOf

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 47 · prototype

```
UE_API UE::Slate::FDeprecateVector2DResult FGeometryHelper::VerticalMiddleRightOf(const FGeometry & SomeGeometry)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038110)

<a id="sym-1039568"></a>

## FGeometryHelper::CenterOf

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 49 · prototype

```
UE_API UE::Slate::FDeprecateVector2DResult FGeometryHelper::CenterOf(const FGeometry & SomeGeometry)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038111)

<a id="sym-1039569"></a>

## FGeometryHelper::ConvertToPoints

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 51 · prototype

```
UE_API void FGeometryHelper::ConvertToPoints(const FGeometry & Geom,TArray<FVector2D> & Points)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038112)

<a id="sym-1039570"></a>

## FGeometryHelper::ConvertToPoints

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 52 · prototype

```
UE_API void FGeometryHelper::ConvertToPoints(const FGeometry & Geom,TArray<FVector2f> & Points)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038114)

<a id="sym-1039571"></a>

## FGeometryHelper::FindClosestPointOnLine

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 55 · prototype

```
UE_API UE::Slate::FDeprecateVector2DResult FGeometryHelper::FindClosestPointOnLine(const UE::Slate::FDeprecateVector2DParameter & LineStart,const UE::Slate::FDeprecateVector2DParameter & LineEnd,const UE::Slate::FDeprecateVector2DParameter & TestPoint)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038115)

Комментарий исходника

```
Find the point on line segment from LineStart to LineEnd which is closest to Point
```

<a id="sym-1039572"></a>

## FGeometryHelper::FindClosestPointOnGeom

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 57 · prototype

```
UE_API UE::Slate::FDeprecateVector2DResult FGeometryHelper::FindClosestPointOnGeom(const FGeometry & Geom,const UE::Slate::FDeprecateVector2DParameter & TestPoint)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038116)

<a id="sym-1039573"></a>

## FConnectionParams::FConnectionParams

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 80 · function

```
FConnectionParams::FConnectionParams()
```

AST · строки 80–93

```
81 Инициализирует — : WireColor(FLinearColor::White) , AssociatedPin1(nullptr) , AssociatedPin2(nullptr) , WireThickness(1.5f) , bDrawBubbles(false) , bUserFlag1(false) , bUserFlag2(false) , StartDirection(EGPD_Output) , EndDirection(EGPD_Input) , StartTangent(FVector2f::ZeroVector) , EndTangent(FVector2f::ZeroVector)
92 Пустое тело функции.
```

<a id="sym-1039574"></a>

## FConnectionDrawingPolicy::~FConnectionDrawingPolicy

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 150 · prototype

```
FConnectionDrawingPolicy::~FConnectionDrawingPolicy()
```

Явное объявление · строки 150–150

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1039575"></a>

## FConnectionDrawingPolicy::FConnectionDrawingPolicy

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 152 · prototype

```
UE_API FConnectionDrawingPolicy::FConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038118)

<a id="sym-1039576"></a>

## FConnectionDrawingPolicy::SetHoveredPins

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 155 · prototype

```
UE_API void FConnectionDrawingPolicy::SetHoveredPins(const TSet<FEdGraphPinReference> & InHoveredPins,const TArray<TSharedPtr<SGraphPin>> & OverridePins,double HoverTime)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038124)

Комментарий исходника

```
Update the drawing policy with the set of hovered pins (which can be empty)
```

<a id="sym-1039577"></a>

## FConnectionDrawingPolicy::SetMousePosition

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 158 · prototype

```
UE_API void FConnectionDrawingPolicy::SetMousePosition(const UE::Slate::FDeprecateVector2DParameter & InMousePos)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038125)

<a id="sym-1039578"></a>

## FConnectionDrawingPolicy::SetAbsoluteMousePosition

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 159 · prototype

```
UE_API void FConnectionDrawingPolicy::SetAbsoluteMousePosition(FVector2f InAbsoluteMousePos)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038126)

<a id="sym-1039579"></a>

## FConnectionDrawingPolicy::SetSliceLine

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 163 · prototype

```
UE_API void FConnectionDrawingPolicy::SetSliceLine(const FMarqueeRect & InLine)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038127)

Комментарий исходника

```
If a (valid) slice line has been set, we'll intersect any drawn splines via DrawConnection() with that line,
and add any intersecting pin pairs to the public ConnectionsIntersectingSliceLine array.
```

<a id="sym-1039580"></a>

## FConnectionDrawingPolicy::SetMarkedPin

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 166 · prototype

```
UE_API void FConnectionDrawingPolicy::SetMarkedPin(TWeakPtr<SGraphPin> InMarkedPin)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038128)

Комментарий исходника

```
Update the drawing policy with the marked pin (which may not be valid)
```

<a id="sym-1039581"></a>

## FConnectionDrawingPolicy::SetSelectedNodes

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 169 · function

```
void FConnectionDrawingPolicy::SetSelectedNodes(const TArray<UEdGraphNode * > & InSelectedNodes)
```

Выполняет присваивание SelectedGraphNodes из InSelectedNodes. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 169–169

```
169 Записывает в SelectedGraphNodes значение InSelectedNodes
```

<a id="sym-1039582"></a>

## FConnectionDrawingPolicy::SetRelinkConnections

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 172 · function

```
void FConnectionDrawingPolicy::SetRelinkConnections(const TArray<FRelinkConnection> & Connections)
```

Выполняет присваивание RelinkConnections из Connections. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 172–172

```
172 Записывает в RelinkConnections значение Connections
```

<a id="sym-1039583"></a>

## FConnectionDrawingPolicy::MakeSplineReparamTable

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 174 · prototype

```
UE_API float FConnectionDrawingPolicy::MakeSplineReparamTable(const UE::Slate::FDeprecateVector2DParameter & P0,const UE::Slate::FDeprecateVector2DParameter & P0Tangent,const UE::Slate::FDeprecateVector2DParameter & P1,const UE::Slate::FDeprecateVector2DParameter & P1Tangent,FInterpCurve<float> & OutReparamTable)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038129)

<a id="sym-1039584"></a>

## FConnectionDrawingPolicy::DrawSplineWithArrow

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 177 · prototype

```
UE_API void FConnectionDrawingPolicy::DrawSplineWithArrow(const FVector2D & StartPoint,const FVector2D & EndPoint,const FConnectionParams & Params)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038119)

<a id="sym-1039585"></a>

## FConnectionDrawingPolicy::DrawSplineWithArrow

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 178 · prototype

```
UE_API void FConnectionDrawingPolicy::DrawSplineWithArrow(const FVector2f & StartPoint,const FVector2f & EndPoint,const FConnectionParams & Params)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038120)

<a id="sym-1039586"></a>

## FConnectionDrawingPolicy::DrawSplineWithArrow

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 180 · prototype

```
UE_API void FConnectionDrawingPolicy::DrawSplineWithArrow(const FGeometry & StartGeom,const FGeometry & EndGeom,const FConnectionParams & Params)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038123)

<a id="sym-1039587"></a>

## FConnectionDrawingPolicy::ComputeSplineTangent

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 183 · prototype

```
UE_API FVector2D FConnectionDrawingPolicy::ComputeSplineTangent(const FVector2D & Start,const FVector2D & End) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038130)

<a id="sym-1039588"></a>

## FConnectionDrawingPolicy::ComputeSplineTangent

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 184 · prototype

```
UE_API FVector2f FConnectionDrawingPolicy::ComputeSplineTangent(const FVector2f & Start,const FVector2f & End) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038131)

<a id="sym-1039589"></a>

## FConnectionDrawingPolicy::DrawConnection

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 188 · prototype

```
UE_API void FConnectionDrawingPolicy::DrawConnection(int32 LayerId,const FVector2D & Start,const FVector2D & End,const FConnectionParams & Params)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038133)

<a id="sym-1039590"></a>

## FConnectionDrawingPolicy::DrawConnection

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 189 · prototype

```
UE_API void FConnectionDrawingPolicy::DrawConnection(int32 LayerId,const FVector2f & Start,const FVector2f & End,const FConnectionParams & Params)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038134)

<a id="sym-1039591"></a>

## FConnectionDrawingPolicy::DrawPreviewConnector

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 192 · prototype

```
UE_API void FConnectionDrawingPolicy::DrawPreviewConnector(const FGeometry & PinGeometry,const FVector2D & StartPoint,const FVector2D & EndPoint,UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038136)

<a id="sym-1039592"></a>

## FConnectionDrawingPolicy::DrawPreviewConnector

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 193 · prototype

```
UE_API void FConnectionDrawingPolicy::DrawPreviewConnector(const FGeometry & PinGeometry,const FVector2f & StartPoint,const FVector2f & EndPoint,UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038137)

<a id="sym-1039593"></a>

## FConnectionDrawingPolicy::DrawSliceLine

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 197 · prototype

```
UE_API bool FConnectionDrawingPolicy::DrawSliceLine()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038139)

Комментарий исходника

```
If a SliceLine has already been set, draw it. Subclasses may return false to indicate they don't support drawing a
slice line or draw it in a different style.
```

<a id="sym-1039594"></a>

## FConnectionDrawingPolicy::DetermineWiringStyle

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 200 · prototype

```
UE_API void FConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FConnectionParams & Params)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038140)

Комментарий исходника

```
Give specific editor modes a chance to highlight this connection or darken non-interesting connections
```

<a id="sym-1039595"></a>

## FConnectionDrawingPolicy::Draw

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 202 · prototype

```
UE_API void FConnectionDrawingPolicy::Draw(TMap<TSharedRef<SWidget>,FArrangedWidget> & InPinGeometries,FArrangedChildren & ArrangedNodes)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038142)

<a id="sym-1039596"></a>

## FConnectionDrawingPolicy::DetermineLinkGeometry

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 204 · prototype

```
UE_API void FConnectionDrawingPolicy::DetermineLinkGeometry(FArrangedChildren & ArrangedNodes,TSharedRef<SWidget> & OutputPinWidget,UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FArrangedWidget * & StartWidgetGeometry,FArrangedWidget * & EndWidgetGeometry)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038141)

<a id="sym-1039597"></a>

## FConnectionDrawingPolicy::UseDrawStateCaching

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 214 · function

```
bool FConnectionDrawingPolicy::UseDrawStateCaching() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 214–214

```
214 Возвращает false
```

<a id="sym-1039598"></a>

## FConnectionDrawingPolicy::SetIncompatiblePinDrawState

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 216 · prototype

```
UE_API void FConnectionDrawingPolicy::SetIncompatiblePinDrawState(const TSharedPtr<SGraphPin> & StartPin,const TSet<TSharedRef<SWidget>> & VisiblePins)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038149)

<a id="sym-1039599"></a>

## FConnectionDrawingPolicy::ResetIncompatiblePinDrawState

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 217 · prototype

```
UE_API void FConnectionDrawingPolicy::ResetIncompatiblePinDrawState(const TSet<TSharedRef<SWidget>> & VisiblePins)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038150)

<a id="sym-1039600"></a>

## FConnectionDrawingPolicy::ApplyHoverDeemphasis

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 219 · prototype

```
UE_API void FConnectionDrawingPolicy::ApplyHoverDeemphasis(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,float & Thickness,FLinearColor & WireColor)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038151)

<a id="sym-1039601"></a>

## FConnectionDrawingPolicy::IsConnectionCulled

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 221 · prototype

```
UE_API bool FConnectionDrawingPolicy::IsConnectionCulled(const FArrangedWidget & StartLink,const FArrangedWidget & EndLink) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038148)

<a id="sym-1039602"></a>

## FConnectionDrawingPolicy::GetConnectionToolTip

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 223 · prototype

```
UE_API TSharedPtr<IToolTip> FConnectionDrawingPolicy::GetConnectionToolTip(const SGraphPanel & GraphPanel,const FGraphSplineOverlapResult & OverlapData) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038155)

<a id="sym-1039603"></a>

## FConnectionDrawingPolicy::HaveConnectionsGraphicallyChanged

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 229 · prototype

```
UE_API bool FConnectionDrawingPolicy::HaveConnectionsGraphicallyChanged(const SGraphPanel & InGraphPanel,const FVector2f & AbsoluteCursorPosition) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038143)

Комментарий исходника

```
Used in MouseMove to check if the connections have graphically changed and need the GraphPanel to invalidate.
The default implementation checks for a difference in HoveredPins, or in difference in connection WireColor or WireThickness.
```

<a id="sym-1039604"></a>

## FConnectionDrawingPolicy::HaveConnectionsGraphicallyChanged

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 235 · prototype

```
UE_API bool FConnectionDrawingPolicy::HaveConnectionsGraphicallyChanged(const SGraphPanel & InGraphPanel,const TSet<FEdGraphPinReference> & InNewlyHoveredPins) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038144)

Комментарий исходника

```
Used in MouseMove to check if the connections have graphically changed and need the GraphPanel to invalidate.
The default implementation checks for a difference in HoveredPins, or in difference in connection WireColor or WireThickness.
```

<a id="sym-1039605"></a>

## FConnectionDrawingPolicy::BuildPinToPinWidgetMap

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 239 · prototype

```
UE_API void FConnectionDrawingPolicy::BuildPinToPinWidgetMap(TMap<TSharedRef<SWidget>,FArrangedWidget> & InPinGeometries)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038145)

Комментарий исходника

```
Helper function used by Draw(). Called before DrawPinGeometries to populate PinToPinWidgetMap
```

<a id="sym-1039606"></a>

## FConnectionDrawingPolicy::DrawPinGeometries

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 242 · prototype

```
UE_API void FConnectionDrawingPolicy::DrawPinGeometries(TMap<TSharedRef<SWidget>,FArrangedWidget> & InPinGeometries,FArrangedChildren & ArrangedNodes)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038146)

Комментарий исходника

```
Helper function used by Draw(). Iterates over the pin geometries, drawing connections between them
```

<a id="sym-1039607"></a>

## FConnectionDrawingPolicy::CheckSplineConnectionOverlapWithCursor

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 253 · prototype

```
UE_API void FConnectionDrawingPolicy::CheckSplineConnectionOverlapWithCursor(const FVector2f & AbsoluteCursorPosition,const FVector2f & Start,const FVector2f & End,const FConnectionParams & Params,FGraphSplineOverlapResult & InOutOverlapResults,bool * bOutSliceLineIntersectsSpline=nullptr) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038147)

Комментарий исходника

```
Checks if the given spline overlaps with the Cursor.
@param AbsoluteCursorPosition Absolute position of the cursor
@param Start Start point of the Spline
@param End End point of the Spline
@param Params Parameters of the Spline
@param InOutOverlapResults Will hold the overlap result. Pass in previous results used to find the closest spline to the cursor
@param bOutSliceLineIntersectsSpline If not null, will return true if the SliceLine intersects this spline
```

<a id="sym-1039608"></a>

## FConnectionDrawingPolicy::DrawSplineWithArrow_DeprecationHelper

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 275 · prototype

```
UE_API void FConnectionDrawingPolicy::DrawSplineWithArrow_DeprecationHelper(const UE::Slate::FDeprecateVector2DParameter & StartPoint,const UE::Slate::FDeprecateVector2DParameter & EndPoint,const FConnectionParams & Params)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038121)

Комментарий исходника

```
Note - these helpers are temporary, to be replaced entirely by the public API's 2f/float functions once the 2D/double deprecated functions can be removed
```

<a id="sym-1039609"></a>

## FConnectionDrawingPolicy::ComputeSplineTangent_DeprecationHelper

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 276 · prototype

```
UE_API UE::Slate::FDeprecateVector2DResult FConnectionDrawingPolicy::ComputeSplineTangent_DeprecationHelper(const UE::Slate::FDeprecateVector2DParameter & Start,const UE::Slate::FDeprecateVector2DParameter & End) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038132)

<a id="sym-1039610"></a>

## FConnectionDrawingPolicy::DrawConnection_DeprecationHelper

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 277 · prototype

```
UE_API void FConnectionDrawingPolicy::DrawConnection_DeprecationHelper(int32 LayerId,const UE::Slate::FDeprecateVector2DParameter & Start,const UE::Slate::FDeprecateVector2DParameter & End,const FConnectionParams & Params)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038135)

<a id="sym-1039611"></a>

## FConnectionDrawingPolicy::DrawPreviewConnector_DeprecationHelper

Source/Editor/GraphEditor/Public/ConnectionDrawingPolicy.h, строка 278 · prototype

```
UE_API void FConnectionDrawingPolicy::DrawPreviewConnector_DeprecationHelper(const FGeometry & PinGeometry,const UE::Slate::FDeprecateVector2DParameter & StartPoint,const UE::Slate::FDeprecateVector2DParameter & EndPoint,UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038138)

<a id="sym-1039612"></a>

## FGraphNodeDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/GraphEditor/Public/DragAndDrop/GraphNodeDragDropOp.h, строка 12 · prototype

```
FGraphNodeDragDropOp::DRAG_DROP_OPERATOR_TYPE(FGraphNodeDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1039613"></a>

## FGraphNodeDragDropOp::DECLARE_DELEGATE_FourParams

Source/Editor/GraphEditor/Public/DragAndDrop/GraphNodeDragDropOp.h, строка 16 · prototype

```
FGraphNodeDragDropOp::DECLARE_DELEGATE_FourParams(FOnPerformDropToGraphAtLocation,TSharedPtr<FDragDropOperation>,UEdGraph *,const FVector2f &,const FVector2f &)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPerformDropToGraphAtLocation,TSharedPtr<FDragDropOperation>,UEdGraph *,const FVector2f &,const FVector2f &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1039614"></a>

## FGraphNodeDragDropOp::__anondc0c94460102

Source/Editor/GraphEditor/Public/DragAndDrop/GraphNodeDragDropOp.h, строка 24 · function

```
FGraphNodeDragDropOp::__anondc0c94460102(TSharedPtr<FDragDropOperation> InOperation, UEdGraph* InGraph, const FVector2f& InNodePos, const FVector2f& InScreenPos)
```

Лямбда AST с фрагментами · строки 24–28

```
23 Захват лямбды — [this]
25 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OnPerformDropToGraph.ExecuteIfBound(InOperation, InGraph, FVector2D(InNodePos), FVector2D(InScreenPos));
27 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1039615"></a>

## FEdGraphNodeHandle::FEdGraphNodeHandle

Source/Editor/GraphEditor/Public/EdGraphHandleTypes.h, строка 15 · function

```
FEdGraphNodeHandle::FEdGraphNodeHandle(const UEdGraphNode * InNode)
```

Границы Ctags · строки 15–18

```
18 Пустое тело функции.
```

<a id="sym-1039616"></a>

## GetTypeHash

Source/Editor/GraphEditor/Public/EdGraphHandleTypes.h, строка 20 · function

```
uint32 GetTypeHash(const FEdGraphNodeHandle & InHandle)
```

AST · строки 20–23

```
22 Возвращает HashCombine(GetTypeHash(InHandle.Graph.ToSoftObjectPath()), GetTypeHash(InHandle.NodeName))
```

<a id="sym-1039617"></a>

## FEdGraphNodeHandle::operator ==

Source/Editor/GraphEditor/Public/EdGraphHandleTypes.h, строка 25 · function

```
bool FEdGraphNodeHandle::operator ==(const FEdGraphNodeHandle & InOther) const
```

AST · строки 25–29

```
27 Возвращает Graph.GetUniqueID() == InOther.Graph.GetUniqueID() && NodeName.IsEqual(InOther.NodeName, ENameCase::CaseSensitive, true)
```

<a id="sym-1039618"></a>

## FEdGraphNodeHandle::GetGraph

Source/Editor/GraphEditor/Public/EdGraphHandleTypes.h, строка 31 · function

```
const UEdGraph * FEdGraphNodeHandle::GetGraph() const
```

Возвращает результат Graph.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает Graph.Get()
```

<a id="sym-1039619"></a>

## FEdGraphNodeHandle::GetNode

Source/Editor/GraphEditor/Public/EdGraphHandleTypes.h, строка 33 · function

```
UEdGraphNode * FEdGraphNodeHandle::GetNode() const
```

AST · строки 33–47

```
35 Если (const UEdGraph* EdGraph = GetGraph())
37   Объявляет — const TObjectPtr<UEdGraphNode>* Node = EdGraph->Nodes.FindByPredicate([this](TObjectPtr<UEdGraphNode> Node) -> bool { return Node->GetFName() == NodeName; });
41   Если (Node)
43     Возвращает Node->Get()
46 Возвращает nullptr
```

<a id="sym-1039620"></a>

## FEdGraphNodeHandle::GetNode::__anon63ce1ce30102

Source/Editor/GraphEditor/Public/EdGraphHandleTypes.h, строка 38 · function

```
bool FEdGraphNodeHandle::GetNode::__anon63ce1ce30102(TObjectPtr<UEdGraphNode> Node)
```

Лямбда AST · строки 38–40

```
37 Захват лямбды — [this]
39 Возвращает Node->GetFName() == NodeName
```

<a id="sym-1039621"></a>

## FEdGraphPinHandle::FEdGraphPinHandle

Source/Editor/GraphEditor/Public/EdGraphHandleTypes.h, строка 58 · function

```
FEdGraphPinHandle::FEdGraphPinHandle(const UEdGraphPin * InPin)
```

Границы Ctags · строки 58–77

```
62 Если (InPin)
64   Записывает в PinName значение InPin->GetFName()
65   Записывает в PinDirection значение InPin->Direction.GetValue()
66   Записывает в PersistentPinGuid значение InPin->PersistentGuid
68   Если (const UEdGraphNode* Node = InPin->GetOwningNode())
70     Записывает в PinIndex значение Node->Pins.Find((UEdGraphPin*)InPin)
73 Иначе
75   Записывает в PinDirection значение EEdGraphPinDirection::EGPD_Input
```

<a id="sym-1039622"></a>

## GetTypeHash

Source/Editor/GraphEditor/Public/EdGraphHandleTypes.h, строка 79 · function

```
uint32 GetTypeHash(const FEdGraphPinHandle & InHandle)
```

AST · строки 79–92

```
81 Возвращает InHandle.PersistentPinGuid.IsValid() ? HashCombine( HashCombine( GetTypeHash((FEdGraphNodeHandle)InHandle), GetTypeHash(InHandle.PersistentPinGuid)), GetTypeHash(InHandle.PinDirection)) : HashCombine( HashCombine( GetTypeHash((FEdGraphNodeHandle)InHandle), GetTypeHash(InHandle.PinName)), GetTypeHash(InHandle.PinDirection))
```

<a id="sym-1039623"></a>

## FEdGraphPinHandle::operator ==

Source/Editor/GraphEditor/Public/EdGraphHandleTypes.h, строка 94 · function

```
bool FEdGraphPinHandle::operator ==(const FEdGraphPinHandle & InOther) const
```

AST · строки 94–99

```
96 Возвращает FEdGraphNodeHandle::operator==(InOther) && ((PersistentPinGuid == InOther.PersistentPinGuid) || (PinName.IsEqual(InOther.PinName, ENameCase::CaseSensitive, true))) && PinDirection == InOther.PinDirection
```

<a id="sym-1039624"></a>

## FEdGraphPinHandle::GetPin

Source/Editor/GraphEditor/Public/EdGraphHandleTypes.h, строка 101 · function

```
UEdGraphPin * FEdGraphPinHandle::GetPin() const
```

AST · строки 101–136

```
103 Если (UEdGraphNode* EdNode = GetNode())
106   Объявляет — const UEdGraphPin*const* Pin = EdNode->Pins.FindByPredicate([this](UEdGraphPin* Pin) -> bool { return Pin->PersistentGuid.IsValid() && Pin->PersistentGuid == PersistentPinGuid && Pin->Direction == PinDirection; });
113   Если (Pin == nullptr && EdNode->Pins.IsValidIndex(PinIndex))
115     Если (EdNode->Pins[PinIndex]->GetFName() == PinName && EdNode->Pins[PinIndex]->Direction == PinDirection)
117       Записывает в Pin значение &EdNode->Pins[PinIndex]
122   Если (Pin == nullptr)
124     Записывает в Pin значение EdNode->Pins.FindByPredicate([this](UEdGraphPin* Pin) -> bool { return Pin->GetFName() == PinName && Pin->Direction == PinDirection; })
130   Если (Pin)
132     Возвращает (UEdGraphPin*)*Pin
135 Возвращает nullptr
```

<a id="sym-1039625"></a>

## FEdGraphPinHandle::GetPin::__anon63ce1ce30202

Source/Editor/GraphEditor/Public/EdGraphHandleTypes.h, строка 107 · function

```
bool FEdGraphPinHandle::GetPin::__anon63ce1ce30202(UEdGraphPin* Pin)
```

Лямбда AST · строки 107–109

```
106 Захват лямбды — [this]
108 Возвращает Pin->PersistentGuid.IsValid() && Pin->PersistentGuid == PersistentPinGuid && Pin->Direction == PinDirection
```

<a id="sym-1039626"></a>

## FEdGraphPinHandle::GetPin::__anon63ce1ce30302

Source/Editor/GraphEditor/Public/EdGraphHandleTypes.h, строка 125 · function

```
bool FEdGraphPinHandle::GetPin::__anon63ce1ce30302(UEdGraphPin* Pin)
```

Лямбда AST · строки 125–127

```
124 Захват лямбды — [this]
126 Возвращает Pin->GetFName() == PinName && Pin->Direction == PinDirection
```

<a id="sym-1039627"></a>

## FFindInGraphResult::~FFindInGraphResult

Source/Editor/GraphEditor/Public/FindInGraph.h, строка 26 · prototype

```
FFindInGraphResult::~FFindInGraphResult()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1039628"></a>

## FFindInGraphResult::FFindInGraphResult

Source/Editor/GraphEditor/Public/FindInGraph.h, строка 39 · prototype

```
UE_API FFindInGraphResult::FFindInGraphResult(const FCreateParams & InCreateParams)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038192)

Комментарий исходника

```
Create a root (or only text) result
```

<a id="sym-1039629"></a>

## FFindInGraphResult::JumpToNode

Source/Editor/GraphEditor/Public/FindInGraph.h, строка 42 · prototype

```
UE_API void FFindInGraphResult::JumpToNode(TWeakPtr<FAssetEditorToolkit> AssetEditorToolkit,const UEdGraphNode * InNode) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038193)

Комментарий исходника

```
By default NoOp, implement this to make your result jump to a node or node owning pin on click
```

<a id="sym-1039630"></a>

## FFindInGraphResult::OnClick

Source/Editor/GraphEditor/Public/FindInGraph.h, строка 45 · prototype

```
UE_API FReply FFindInGraphResult::OnClick(TWeakPtr<FAssetEditorToolkit> AssetEditorToolkit)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038194)

Комментарий исходника

```
Called when user clicks on the search item
```

<a id="sym-1039631"></a>

## FFindInGraphResult::GetCategory

Source/Editor/GraphEditor/Public/FindInGraph.h, строка 48 · prototype

```
UE_API FText FFindInGraphResult::GetCategory() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038195)

Комментарий исходника

```
Get Category for this search result
```

<a id="sym-1039632"></a>

## FFindInGraphResult::CreateIcon

Source/Editor/GraphEditor/Public/FindInGraph.h, строка 51 · prototype

```
UE_API TSharedRef<SWidget> FFindInGraphResult::CreateIcon() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038196)

Комментарий исходника

```
Create an icon to represent the result
```

<a id="sym-1039633"></a>

## FFindInGraphResult::GetCommentText

Source/Editor/GraphEditor/Public/FindInGraph.h, строка 54 · prototype

```
UE_API FString FFindInGraphResult::GetCommentText() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038197)

Комментарий исходника

```
Gets the comment on this node if any
```

<a id="sym-1039634"></a>

## FFindInGraphResult::GetValueText

Source/Editor/GraphEditor/Public/FindInGraph.h, строка 57 · prototype

```
UE_API FString FFindInGraphResult::GetValueText() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038198)

Комментарий исходника

```
Gets the value of the pin if any
```

<a id="sym-1039635"></a>

## SFindInGraph::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/FindInGraph.h, строка 89 · function

```
SFindInGraph::SLATE_BEGIN_ARGS(SFindInGraph)
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-1039636"></a>

## SFindInGraph::SLATE_END_ARGS

Source/Editor/GraphEditor/Public/FindInGraph.h, строка 90 · prototype

```
SFindInGraph::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1039637"></a>

## SFindInGraph::FocusForUse

Source/Editor/GraphEditor/Public/FindInGraph.h, строка 95 · prototype

```
UE_API void SFindInGraph::FocusForUse()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038200)

Комментарий исходника

```
Focuses this widget's search box
```

<a id="sym-1039638"></a>

## SFindInGraph::MakeSearchResult

Source/Editor/GraphEditor/Public/FindInGraph.h, строка 102 · prototype

```
UE_API TSharedPtr<FFindInGraphResult> SFindInGraph::MakeSearchResult(const FFindInGraphResult::FCreateParams & InParams)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038201)

Комментарий исходника

```
Override this to create the search result of your type
```

<a id="sym-1039639"></a>

## SFindInGraph::OnSearchTextChanged

Source/Editor/GraphEditor/Public/FindInGraph.h, строка 105 · prototype

```
UE_API void SFindInGraph::OnSearchTextChanged(const FText & Text)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038202)

Комментарий исходника

```
Called when user changes the text they are searching for
```

<a id="sym-1039640"></a>

## SFindInGraph::OnSearchTextCommitted

Source/Editor/GraphEditor/Public/FindInGraph.h, строка 108 · prototype

```
UE_API void SFindInGraph::OnSearchTextCommitted(const FText & Text,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038203)

Комментарий исходника

```
Called when user changes commits text to the search box
```

<a id="sym-1039641"></a>

## SFindInGraph::OnGetChildren

Source/Editor/GraphEditor/Public/FindInGraph.h, строка 111 · prototype

```
UE_API void SFindInGraph::OnGetChildren(FSearchResult InItem,TArray<FSearchResult> & OutChildren)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038211)

Комментарий исходника

```
Get the children of a row
```

<a id="sym-1039642"></a>

## SFindInGraph::OnTreeSelectionChanged

Source/Editor/GraphEditor/Public/FindInGraph.h, строка 114 · prototype

```
UE_API void SFindInGraph::OnTreeSelectionChanged(FSearchResult Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038212)

Комментарий исходника

```
Called when user clicks on a new result
```

<a id="sym-1039643"></a>

## SFindInGraph::OnTreeSelectionDoubleClick

Source/Editor/GraphEditor/Public/FindInGraph.h, строка 117 · prototype

```
UE_API void SFindInGraph::OnTreeSelectionDoubleClick(FSearchResult Item)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038213)

Комментарий исходника

```
Called when user double clicks on a new result
```

<a id="sym-1039644"></a>

## SFindInGraph::OnGenerateRow

Source/Editor/GraphEditor/Public/FindInGraph.h, строка 120 · prototype

```
UE_API TSharedRef<ITableRow> SFindInGraph::OnGenerateRow(FSearchResult InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038210)

Комментарий исходника

```
Called when a new row is being generated
```

<a id="sym-1039645"></a>

## SFindInGraph::InitiateSearch

Source/Editor/GraphEditor/Public/FindInGraph.h, строка 123 · prototype

```
UE_API void SFindInGraph::InitiateSearch()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038204)

Комментарий исходника

```
Begins the search based on the SearchValue
```

<a id="sym-1039646"></a>

## SFindInGraph::GetGraph

Source/Editor/GraphEditor/Public/FindInGraph.h, строка 126 · prototype

```
UE_API const UEdGraph * SFindInGraph::GetGraph()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038206)

Комментарий исходника

```
Get a graph corresponding to this editor, implement if you want to want to use the default graph node search
```

<a id="sym-1039647"></a>

## SFindInGraph::MatchTokens

Source/Editor/GraphEditor/Public/FindInGraph.h, строка 129 · prototype

```
UE_API void SFindInGraph::MatchTokens(const TArray<FString> & Tokens)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038207)

Комментарий исходника

```
Find any results that contain all of the tokens
```

<a id="sym-1039648"></a>

## SFindInGraph::MatchTokensInNode

Source/Editor/GraphEditor/Public/FindInGraph.h, строка 135 · prototype

```
UE_API bool SFindInGraph::MatchTokensInNode(const UEdGraphNode * Node,const TArray<FString> & Tokens)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038208)

Комментарий исходника

```
Implement this if you have node-specific search behavior. IE: Casting into child types to compare tokens. 
@return true if all tokens are valid for this node, false otherwisee
```

<a id="sym-1039649"></a>

## SFindInGraph::MatchTokensInGraph

Source/Editor/GraphEditor/Public/FindInGraph.h, строка 138 · prototype

```
UE_API void SFindInGraph::MatchTokensInGraph(const UEdGraph * Graph,const TArray<FString> & Tokens)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038209)

Комментарий исходника

```
Find any results that contain all of the tokens in provided graph and subgraphs
```

<a id="sym-1039650"></a>

## SFindInGraph::StringMatchesSearchTokens

Source/Editor/GraphEditor/Public/FindInGraph.h, строка 141 · prototype

```
UE_API bool SFindInGraph::StringMatchesSearchTokens(const TArray<FString> & Tokens,const FString & ComparisonString)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038214)

Комментарий исходника

```
Determines if a string matches the search tokens
```

<a id="sym-1039651"></a>

## FGraphActionNode::FGraphActionNode

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 28 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FGraphActionNode::FGraphActionNode(const FGraphActionNode & Node)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1039652"></a>

## FGraphActionNode::operator =

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 29 · prototype

```
FGraphActionNode & FGraphActionNode::operator =(const FGraphActionNode & Node)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1039653"></a>

## FGraphActionNode::FGraphActionNode

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 30 · prototype

```
FGraphActionNode::FGraphActionNode(FGraphActionNode && Node)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1039654"></a>

## FGraphActionNode::operator =

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 31 · prototype

```
FGraphActionNode & FGraphActionNode::operator =(FGraphActionNode && Node)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1039655"></a>

## FGraphActionNode::~FGraphActionNode

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 32 · prototype

```
FGraphActionNode::~FGraphActionNode()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1039656"></a>

## FGraphActionNode::NewRootNode

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 60 · prototype

```
UE_API TSharedPtr<FGraphActionNode> FGraphActionNode::NewRootNode()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038219)

Комментарий исходника

```
Static allocator for a new root node (so external users have a starting
point to build graph action trees from).

@return A newly allocated root node (should not be displayed in the tree view).
```

<a id="sym-1039657"></a>

## FGraphActionNode::AddChild

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 72 · prototype

```
UE_API TSharedPtr<FGraphActionNode> FGraphActionNode::AddChild(const TSharedPtr<FEdGraphSchemaAction> & Action)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038222)

Комментарий исходника

```
Inserts a new action node (and any accompanying category nodes) based off
the provided Action. 

NOTE: This does NOT insert the node in a sorted manner. Call SortChildren() 
      separately or use AddChildAlphabetical

@param  Action	An action that you want the node to execute when picked.
@return The new action node.
```

<a id="sym-1039658"></a>

## FGraphActionNode::AddChild

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 75 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_API TSharedPtr<FGraphActionNode> FGraphActionNode::AddChild(FGraphActionListBuilderBase::ActionGroup const & ActionSet)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038223)

<a id="sym-1039659"></a>

## FGraphActionNode::AddChildAlphabetical

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 85 · prototype

```
UE_API PRAGMA_ENABLE_DEPRECATION_WARNINGS TSharedPtr<FGraphActionNode> FGraphActionNode::AddChildAlphabetical(const TSharedPtr<FEdGraphSchemaAction> & Action)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038224)

Комментарий исходника

```
Inserts a new action node (and any required category nodes) based off
the provided Action. Inserts in alphabetical order.

@param  Action	An action that you want the node to execute when picked.
@return The new action node.
```

<a id="sym-1039660"></a>

## FGraphActionNode::AddChildAlphabetical

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 88 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_API TSharedPtr<FGraphActionNode> FGraphActionNode::AddChildAlphabetical(FGraphActionListBuilderBase::ActionGroup const & ActionSet)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038225)

<a id="sym-1039661"></a>

## FGraphActionNode::AddSection

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 91 · prototype

```
UE_API PRAGMA_ENABLE_DEPRECATION_WARNINGS TSharedPtr<FGraphActionNode> FGraphActionNode::AddSection(int32 Grouping,int32 InSectionID)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038226)

<a id="sym-1039662"></a>

## FGraphActionNode::SortChildren

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 100 · prototype

```
UE_API void FGraphActionNode::SortChildren(bool bAlphabetically=true,bool bRecursive=true)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038227)

Комментарий исходника

```
Sorts all child nodes by section, group, and type (additionally, can
sort alphabetically if wanted).

@param  bAlphabetically	Determines if we sort alphabetically on top of section/group/type.
@param  bRecursive		Determines if we should sort all decendent nodes' children ass well.
```

<a id="sym-1039663"></a>

## FGraphActionNode::GetParentNode

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 105 · function

```
TWeakPtr<FGraphActionNode> FGraphActionNode::GetParentNode() const
```

AST · строки 105–105

```
105 Возвращает ParentNode
```

<a id="sym-1039664"></a>

## FGraphActionNode::GetAllNodes

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 112 · prototype

```
UE_API void FGraphActionNode::GetAllNodes(TArray<TSharedPtr<FGraphActionNode>> & OutNodeArray) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038228)

Комментарий исходника

```
Recursively collects all child/grandchild/decendent nodes.

@param  OutNodeArray	The array to fill out with decendent nodes.
```

<a id="sym-1039665"></a>

## FGraphActionNode::GetAllActionNodes

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 119 · prototype

```
UE_API void FGraphActionNode::GetAllActionNodes(TArray<TSharedPtr<FGraphActionNode>> & OutNodeArray) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038229)

Комментарий исходника

```
Recursively collects all child/grandchild/decendent action nodes.

@param  OutNodeArray	The array to fill out with decendent nodes.
```

<a id="sym-1039666"></a>

## FGraphActionNode::GetLeafNodes

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 127 · prototype

```
UE_API void FGraphActionNode::GetLeafNodes(TArray<TSharedPtr<FGraphActionNode>> & OutLeafArray) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038230)

Комментарий исходника

```
Recursively collects all decendent action/separator nodes (leaves out 
branching category-nodes).

@param  OutLeafArray	The array to fill out with decendent leaf nodes.
```

<a id="sym-1039667"></a>

## FGraphActionNode::GetTotalLeafNodes

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 130 · prototype

```
UE_API int32 FGraphActionNode::GetTotalLeafNodes() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038231)

Комментарий исходника

```
Returns the number of leaf nodes
```

<a id="sym-1039668"></a>

## FGraphActionNode::ExpandAllChildren

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 138 · prototype

```
UE_API void FGraphActionNode::ExpandAllChildren(TSharedPtr<STreeView<TSharedPtr<FGraphActionNode>>> TreeView,bool bRecursive=true)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038232)

Комментарий исходника

```
Takes the tree view and expands its elements for each child.

@param  TreeView		The tree responsible for visualizing this node hierarchy.
@param  bRecursive	Determines if you want children/decendents to expand their children as well.
```

<a id="sym-1039669"></a>

## FGraphActionNode::ClearChildren

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 144 · prototype

```
UE_API void FGraphActionNode::ClearChildren()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038233)

Комментарий исходника

```
Clears all children (not recursively... the TSharedPtrs should clean up 
appropriately).
```

<a id="sym-1039670"></a>

## FGraphActionNode::IsRootNode

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 152 · prototype

```
UE_API bool FGraphActionNode::IsRootNode() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038234)

Комментарий исходника

```
Query to determine this node's type (there are five distinguishable node
types: root, section heading, category, action, & group-divider).

@return True if this is the type your queried about, otherwise false.
```

<a id="sym-1039671"></a>

## FGraphActionNode::IsSectionHeadingNode

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 153 · prototype

```
UE_API bool FGraphActionNode::IsSectionHeadingNode() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038235)

<a id="sym-1039672"></a>

## FGraphActionNode::IsCategoryNode

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 154 · prototype

```
UE_API bool FGraphActionNode::IsCategoryNode() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038236)

<a id="sym-1039673"></a>

## FGraphActionNode::IsActionNode

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 155 · prototype

```
UE_API bool FGraphActionNode::IsActionNode() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038237)

<a id="sym-1039674"></a>

## FGraphActionNode::IsGroupDividerNode

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 156 · prototype

```
UE_API bool FGraphActionNode::IsGroupDividerNode() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038238)

<a id="sym-1039675"></a>

## FGraphActionNode::IsSeparator

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 164 · prototype

```
UE_API bool FGraphActionNode::IsSeparator() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038239)

Комментарий исходника

```
Determines if this node is a menu separator of some kind (either a
"group-divider" or a "section heading").

@return True if this is a menu divider, otherwise false.
```

<a id="sym-1039676"></a>

## FGraphActionNode::GetDisplayName

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 171 · prototype

```
UE_API FText const & FGraphActionNode::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038240)

Комментарий исходника

```
Retrieves this node's display name (for category and action nodes). The
text string will be empty for separator and root nodes.

@return The name to present this node with in the tree view (will be an empty text string if this is a separator node)
```

<a id="sym-1039677"></a>

## FGraphActionNode::GetCategoryPath

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 180 · prototype

```
UE_API FText FGraphActionNode::GetCategoryPath() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038241)

Комментарий исходника

```
Walks the node chain backwards, constructing a category path (delimited
by '|' characters). This includes this node's category (if it is a
category node).

@return A category path string, denoting the category hierarchy up to this node.
```

<a id="sym-1039678"></a>

## FGraphActionNode::HasValidAction

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 187 · prototype

```
UE_API bool FGraphActionNode::HasValidAction() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038242)

Комментарий исходника

```
Checks to see if this node contains at least one valid action.

@return True is the Actions array contains a valid entry, otherwise false.
```

<a id="sym-1039679"></a>

## FGraphActionNode::GetPrimaryAction

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 195 · prototype

```
UE_API TSharedPtr<FEdGraphSchemaAction> FGraphActionNode::GetPrimaryAction() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038243)

Комментарий исходника

```
Looks through this node's Actions array, and returns the first valid
action it finds.

@return This node's first valid action (will be an empty pointer if this is not an action node).
```

<a id="sym-1039680"></a>

## FGraphActionNode::OnRenameRequest

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 204 · function

```
FOnRenameRequestActionNode & FGraphActionNode::OnRenameRequest()
```

Границы Ctags · строки 204–204

```
204 Возвращает RenameRequestEvent
```

<a id="sym-1039681"></a>

## FGraphActionNode::BroadcastRenameRequest

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 212 · prototype

```
UE_API bool FGraphActionNode::BroadcastRenameRequest()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038244)

Комментарий исходника

```
Executes the node's RenameRequestEvent if it is bound. Otherwise, it will
mark the node as having a pending rename request.

@return True if the broadcast went through, false if the "pending rename request" flag was set.
```

<a id="sym-1039682"></a>

## FGraphActionNode::IsRenameRequestPending

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 222 · prototype

```
UE_API bool FGraphActionNode::IsRenameRequestPending() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038245)

Комментарий исходника

```
Sometimes a call to BroadcastRenameRequest() is made before the
RenameRequestEvent has been bound. When that happens, this node is
marked with a pending rename request. This method determines if that is
the case for this node.

@return True if a call to BroadcastRenameRequest() was made without a valid RenameRequestEvent.
```

<a id="sym-1039683"></a>

## FGraphActionNode::GetLinearizedIndex

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 225 · prototype

```
UE_API int32 FGraphActionNode::GetLinearizedIndex(TSharedPtr<FGraphActionNode> Node) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038246)

Комментарий исходника

```
Returns the 'linearized' index of the node, including category nodes, useful for getting displayed position
```

<a id="sym-1039684"></a>

## FGraphActionNode::FGraphActionNode

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 233 · prototype

```
UE_API FGraphActionNode::FGraphActionNode(int32 Grouping,int32 SectionID)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038220)

Комментарий исходника

```
@param  Grouping
@param  SectionID
```

<a id="sym-1039685"></a>

## FGraphActionNode::FGraphActionNode

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 242 · prototype

```
UE_API FGraphActionNode::FGraphActionNode(const TSharedPtr<FEdGraphSchemaAction> & InAction,int32 InGrouping,int32 InSectionID)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038221)

Комментарий исходника

```
Constructor for action nodes. Private so that users go through AddChild().

@param  InAction
@param  Grouping
@param  SectionID
```

<a id="sym-1039686"></a>

## FGraphActionNode::NewSectionHeadingNode

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 252 · prototype

```
UE_API TSharedPtr<FGraphActionNode> FGraphActionNode::NewSectionHeadingNode(TWeakPtr<FGraphActionNode> Parent,int32 Grouping,int32 SectionID)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038247)

Комментарий исходника

```
@param  Parent
@param  Grouping
@param  SectionID
@return
```

<a id="sym-1039687"></a>

## FGraphActionNode::NewCategoryNode

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 262 · prototype

```
UE_API TSharedPtr<FGraphActionNode> FGraphActionNode::NewCategoryNode(FString const & Category,int32 Grouping,int32 SectionID)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038248)

Комментарий исходника

```
@param  Category
@param  Grouping
@param  SectionID
@return
```

<a id="sym-1039688"></a>

## FGraphActionNode::NewActionNode

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 270 · prototype

```
UE_API TSharedPtr<FGraphActionNode> FGraphActionNode::NewActionNode(TSharedPtr<FEdGraphSchemaAction> const & ActionNode)
```

Комментарий исходника

```
@param  ActionNode
@return
```

<a id="sym-1039689"></a>

## FGraphActionNode::NewGroupDividerNode

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 279 · prototype

```
UE_API TSharedPtr<FGraphActionNode> FGraphActionNode::NewGroupDividerNode(TWeakPtr<FGraphActionNode> Parent,int32 Grouping)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038250)

Комментарий исходника

```
@param  Parent
@param  Grouping
@return
```

<a id="sym-1039690"></a>

## FGraphActionNode::AddChildRecursively

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 289 · prototype

```
UE_API void FGraphActionNode::AddChildRecursively(const TArray<FString> & CategoryStack,int32 Idx,TSharedPtr<FGraphActionNode> NodeToAdd)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038251)

Комментарий исходника

```
Iterates the CategoryStack, adding category-nodes as needed. The
last category is what the node will be inserted under.

@param  CategoryStack	A list of categories denoting where to nest the new node (the first element is the highest category)
@param  Idx				Current point in the category stack that we have iterated to
@param  NodeToAdd		The node you want inserted.
```

<a id="sym-1039691"></a>

## FGraphActionNode::FindMatchingParent

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 299 · prototype

```
UE_API TSharedPtr<FGraphActionNode> FGraphActionNode::FindMatchingParent(FString const & ParentName,TSharedPtr<FGraphActionNode> NodeToAdd)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038252)

Комментарий исходника

```
Looks through this node's children to see if a there already exists a 
node matching one we'd have to spawn (to parent the supplied NodeToAdd).

@param   ParentName	The name of the category NodeToAdd wants to nest under.
@param   NodeToAdd	The node that we'll be adding to this child.
@return  A child node matching the supplied parameters (will be empty if no match was found).
```

<a id="sym-1039692"></a>

## FGraphActionNode::InsertChild

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 308 · prototype

```
UE_API void FGraphActionNode::InsertChild(TSharedPtr<FGraphActionNode> NodeToAdd)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038253)

Комментарий исходника

```
Adds the specified node directly to this node's Children array. Will
create and insert separators if needed (if the node has a new group or
section).

@param  NodeToAdd The node you want inserted.
```

<a id="sym-1039693"></a>

## FGraphActionNode::AddChildGrouping

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 310 · prototype

```
UE_API void FGraphActionNode::AddChildGrouping(TSharedPtr<FGraphActionNode> ActionNode,TWeakPtr<FGraphActionNode> Parent,bool bInsertAlphabetically)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038254)

<a id="sym-1039694"></a>

## FGraphActionNode::InsertChildAlphabetical

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 311 · prototype

```
UE_API void FGraphActionNode::InsertChildAlphabetical(TSharedPtr<FGraphActionNode> NodeToAdd)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038255)

<a id="sym-1039695"></a>

## FGraphActionNode::GetLinearizedIndex

Source/Editor/GraphEditor/Public/GraphActionNode.h, строка 314 · prototype

```
UE_API int32 FGraphActionNode::GetLinearizedIndex(TSharedPtr<FGraphActionNode> Node,int32 & Iter) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038256)

Комментарий исходника

```
Recursive implementation helper for GetLinearizedIndex
```

<a id="sym-1039696"></a>

## FGraphDiffControl::FNodeDiffContext::FNodeDiffContext

Source/Editor/GraphEditor/Public/GraphDiffControl.h, строка 53 · function

```
FGraphDiffControl::FNodeDiffContext::FNodeDiffContext()
```

AST · строки 53–59

```
54 Инициализирует — : DiffMode(EDiffMode::Additive) , DiffFlags(EDiffFlags::All) , NodeTypeDisplayName() , bIsRootNode(true)
58 Пустое тело функции.
```

<a id="sym-1039697"></a>

## FGraphDiffControl::FNodeMatch::FNodeMatch

Source/Editor/GraphEditor/Public/GraphDiffControl.h, строка 77 · function

```
FGraphDiffControl::FNodeMatch::FNodeMatch()
```

AST · строки 77–80

```
78 Инициализирует — : NewNode(nullptr) , OldNode(nullptr)
80 Пустое тело функции.
```

<a id="sym-1039698"></a>

## FGraphDiffControl::FNodeMatch::Diff

Source/Editor/GraphEditor/Public/GraphDiffControl.h, строка 93 · prototype

```
UE_API bool FGraphDiffControl::FNodeMatch::Diff(const FNodeDiffContext & DiffContext,TArray<FDiffSingleResult> * DiffsResultsOut=nullptr) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038276)

Комментарий исходника

```
Looks at the two node members and compares them to see if there are any
differences. If one of the nodes is nullptr, then this will return true with
a EDiffType::NODE_ADDED result.

@param  DiffsArrayOut	If supplied, this will be filled out with all the differences that were found.
@return True if there were differences found, false if the two nodes are identical.
```

<a id="sym-1039699"></a>

## FGraphDiffControl::FNodeMatch::Diff

Source/Editor/GraphEditor/Public/GraphDiffControl.h, строка 94 · prototype

```
UE_API bool FGraphDiffControl::FNodeMatch::Diff(const FNodeDiffContext & DiffContext,FDiffResults & DiffsOut) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038277)

<a id="sym-1039700"></a>

## FGraphDiffControl::FNodeMatch::IsValid

Source/Editor/GraphEditor/Public/GraphDiffControl.h, строка 100 · prototype

```
UE_API bool FGraphDiffControl::FNodeMatch::IsValid() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038275)

Комментарий исходника

```
Checks to see if this is a valid match.
@return False if NewNode or OldNode is nullptr, true if both are valid.
```

<a id="sym-1039701"></a>

## FGraphDiffControl::FindNodeMatch

Source/Editor/GraphEditor/Public/GraphDiffControl.h, строка 114 · prototype

```
UE_API FNodeMatch FGraphDiffControl::FindNodeMatch(UEdGraph * OldGraph,UEdGraphNode * NewNode,TArray<FNodeMatch> const & PriorMatches)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038278)

Комментарий исходника

```
Looks through the supplied graph for a node that best matches the one specified.
Sometimes (when diffing separate assets) there could be more than one possible
match, so providing a list of already matched nodes helps us narrow it down (and 
prevents us from matching one node with multiple others).

@param  OldGraph		The graph you want to search.
@param  NewNode		The new node you want to match.
@param  PriorMatches	Previous made matches to exclude from our search.
@return A pair of nodes (including the supplied one) that best match each other (one may be nullptr if no match was found).
```

<a id="sym-1039702"></a>

## FGraphDiffControl::IsNodeMatch

Source/Editor/GraphEditor/Public/GraphDiffControl.h, строка 123 · prototype

```
UE_API bool FGraphDiffControl::IsNodeMatch(UEdGraphNode * Node1,UEdGraphNode * Node2,bool bExactOnly=false,TArray<FGraphDiffControl::FNodeMatch> const * Exclusions=nullptr)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038279)

Комментарий исходника

```
Returns true if the two Nodes are the same 

@param  Node1		First node to check
@param  Node2		Second node
@param  Exclusions	Previous made matches to exclude from our search.
```

<a id="sym-1039703"></a>

## FGraphDiffControl::DiffGraphs

Source/Editor/GraphEditor/Public/GraphDiffControl.h, строка 134 · prototype

```
UE_API bool FGraphDiffControl::DiffGraphs(UEdGraph * const OldGraph,UEdGraph * const NewGraph,TArray<FDiffSingleResult> & DiffsOut)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038280)

Комментарий исходника

```
Looks for node differences between the two supplied graphs. Diffs will be
returned in the context of "what has changed from OldGraph in NewGraph?" 

@param  OldGraph		The baseline graph to compare against.
@param  NewGraph		The second graph to look for changes in.
@param  DiffsOut		All the differences that were found between the two.
@return True if any differences were found, false if both graphs are identical.
```

<a id="sym-1039704"></a>

## FGraphDiffControl::GetGraphPath

Source/Editor/GraphEditor/Public/GraphDiffControl.h, строка 137 · prototype

```
UE_API FString FGraphDiffControl::GetGraphPath(UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038281)

Комментарий исходника

```
Computes an object path for a specific graph, relative to the blueprint/asset root
```

<a id="sym-1039705"></a>

## FGraphEditorCommandsImpl::FGraphEditorCommandsImpl

Source/Editor/GraphEditor/Public/GraphEditorActions.h, строка 26 · function

```
FGraphEditorCommandsImpl::FGraphEditorCommandsImpl()
```

AST · строки 26–29

```
27 Инициализирует — : TCommands<FGraphEditorCommandsImpl>( TEXT("GraphEditor"), NSLOCTEXT("Contexts", "GraphEditor", "Graph Editor"), NAME_None, FAppStyle::GetAppStyleSetName() )
28 Пустое тело функции.
```

<a id="sym-1039706"></a>

## FGraphEditorCommandsImpl::~FGraphEditorCommandsImpl

Source/Editor/GraphEditor/Public/GraphEditorActions.h, строка 31 · prototype

```
FGraphEditorCommandsImpl::~FGraphEditorCommandsImpl()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1039707"></a>

## FGraphEditorCommandsImpl::RegisterCommands

Source/Editor/GraphEditor/Public/GraphEditorActions.h, строка 33 · prototype

```
void FGraphEditorCommandsImpl::RegisterCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-1039708"></a>

## FGraphEditorCommandsImpl::GetFindReferences

Source/Editor/GraphEditor/Public/GraphEditorActions.h, строка 112 · function

```
TSharedPtr<FUICommandInfo> FGraphEditorCommandsImpl::GetFindReferences() const
```

AST · строки 112–112

```
112 Возвращает FindReferences
```

<a id="sym-1039709"></a>

## FGraphEditorCommands::Register

Source/Editor/GraphEditor/Public/GraphEditorActions.h, строка 171 · prototype

```
UE_API void FGraphEditorCommands::Register()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038283)

<a id="sym-1039710"></a>

## FGraphEditorCommands::Get

Source/Editor/GraphEditor/Public/GraphEditorActions.h, строка 173 · prototype

```
UE_API const FGraphEditorCommandsImpl & FGraphEditorCommands::Get()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038284)

<a id="sym-1039711"></a>

## FGraphEditorCommands::BuildFindReferencesMenu

Source/Editor/GraphEditor/Public/GraphEditorActions.h, строка 176 · prototype

```
UE_API void FGraphEditorCommands::BuildFindReferencesMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038285)

Комментарий исходника

```
Build "Find References" submenu when a context allows for it
```

<a id="sym-1039712"></a>

## FGraphEditorCommands::Unregister

Source/Editor/GraphEditor/Public/GraphEditorActions.h, строка 178 · prototype

```
UE_API void FGraphEditorCommands::Unregister()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038286)

<a id="sym-1039713"></a>

## FGraphEditorDragDropAction::DRAG_DROP_OPERATOR_TYPE

Source/Editor/GraphEditor/Public/GraphEditorDragDropAction.h, строка 34 · prototype

```
FGraphEditorDragDropAction::DRAG_DROP_OPERATOR_TYPE(FGraphEditorDragDropAction,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1039714"></a>

## FGraphEditorDragDropAction::SetHoveredPin

Source/Editor/GraphEditor/Public/GraphEditorDragDropAction.h, строка 38 · prototype

```
UE_API void FGraphEditorDragDropAction::SetHoveredPin(UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038291)

<a id="sym-1039715"></a>

## FGraphEditorDragDropAction::SetHoveredNode

Source/Editor/GraphEditor/Public/GraphEditorDragDropAction.h, строка 39 · prototype

```
UE_API void FGraphEditorDragDropAction::SetHoveredNode(const TSharedPtr<SGraphNode> & InNode)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038292)

<a id="sym-1039716"></a>

## FGraphEditorDragDropAction::SetHoveredNode

Source/Editor/GraphEditor/Public/GraphEditorDragDropAction.h, строка 40 · prototype

```
UE_API void FGraphEditorDragDropAction::SetHoveredNode(UEdGraphNode * InNode)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038293)

<a id="sym-1039717"></a>

## FGraphEditorDragDropAction::SetHoveredGraph

Source/Editor/GraphEditor/Public/GraphEditorDragDropAction.h, строка 41 · prototype

```
UE_API void FGraphEditorDragDropAction::SetHoveredGraph(const TSharedPtr<SGraphPanel> & InGraph)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038294)

<a id="sym-1039718"></a>

## FGraphEditorDragDropAction::SetHoveredCategoryName

Source/Editor/GraphEditor/Public/GraphEditorDragDropAction.h, строка 42 · prototype

```
UE_API void FGraphEditorDragDropAction::SetHoveredCategoryName(const FText & InHoverCategoryName)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038295)

<a id="sym-1039719"></a>

## FGraphEditorDragDropAction::SetHoveredAction

Source/Editor/GraphEditor/Public/GraphEditorDragDropAction.h, строка 43 · prototype

```
UE_API void FGraphEditorDragDropAction::SetHoveredAction(TSharedPtr<struct FEdGraphSchemaAction> Action)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038296)

<a id="sym-1039720"></a>

## FGraphEditorDragDropAction::SetDropTargetValid

Source/Editor/GraphEditor/Public/GraphEditorDragDropAction.h, строка 44 · function

```
void FGraphEditorDragDropAction::SetDropTargetValid(bool bValid)
```

Выполняет присваивание bDropTargetValid из bValid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–44

```
44 Записывает в bDropTargetValid значение bValid
```

<a id="sym-1039721"></a>

## FGraphEditorDragDropAction::HoverTargetChanged

Source/Editor/GraphEditor/Public/GraphEditorDragDropAction.h, строка 47 · function

```
void FGraphEditorDragDropAction::HoverTargetChanged()
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1039722"></a>

## FGraphEditorDragDropAction::DroppedOnPin

Source/Editor/GraphEditor/Public/GraphEditorDragDropAction.h, строка 49 · prototype

```
UE_API FReply FGraphEditorDragDropAction::DroppedOnPin(FVector2D ScreenPosition,FVector2D GraphPosition)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038297)

<a id="sym-1039723"></a>

## FGraphEditorDragDropAction::DroppedOnPin

Source/Editor/GraphEditor/Public/GraphEditorDragDropAction.h, строка 50 · prototype

```
UE_API FReply FGraphEditorDragDropAction::DroppedOnPin(const FVector2f & ScreenPosition,const FVector2f & GraphPosition)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038298)

<a id="sym-1039724"></a>

## FGraphEditorDragDropAction::DroppedOnNode

Source/Editor/GraphEditor/Public/GraphEditorDragDropAction.h, строка 52 · prototype

```
UE_API FReply FGraphEditorDragDropAction::DroppedOnNode(FVector2D ScreenPosition,FVector2D GraphPosition)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038299)

<a id="sym-1039725"></a>

## FGraphEditorDragDropAction::DroppedOnNode

Source/Editor/GraphEditor/Public/GraphEditorDragDropAction.h, строка 53 · prototype

```
UE_API FReply FGraphEditorDragDropAction::DroppedOnNode(const FVector2f & ScreenPosition,const FVector2f & GraphPosition)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038300)

<a id="sym-1039726"></a>

## FGraphEditorDragDropAction::DroppedOnPanel

Source/Editor/GraphEditor/Public/GraphEditorDragDropAction.h, строка 55 · prototype

```
UE_API FReply FGraphEditorDragDropAction::DroppedOnPanel(const TSharedRef<SWidget> & Panel,FVector2D ScreenPosition,FVector2D GraphPosition,UEdGraph & Graph)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038301)

<a id="sym-1039727"></a>

## FGraphEditorDragDropAction::DroppedOnPanel

Source/Editor/GraphEditor/Public/GraphEditorDragDropAction.h, строка 56 · prototype

```
UE_API FReply FGraphEditorDragDropAction::DroppedOnPanel(const TSharedRef<SWidget> & Panel,const FVector2f & ScreenPosition,const FVector2f & GraphPosition,UEdGraph & Graph)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038302)

<a id="sym-1039728"></a>

## FGraphEditorDragDropAction::DroppedOnAction

Source/Editor/GraphEditor/Public/GraphEditorDragDropAction.h, строка 57 · function

```
FReply FGraphEditorDragDropAction::DroppedOnAction(TSharedRef<struct FEdGraphSchemaAction> Action)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает FReply::Unhandled()
```

<a id="sym-1039729"></a>

## FGraphEditorDragDropAction::DroppedOnCategory

Source/Editor/GraphEditor/Public/GraphEditorDragDropAction.h, строка 58 · function

```
FReply FGraphEditorDragDropAction::DroppedOnCategory(FText Category)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает FReply::Unhandled()
```

<a id="sym-1039730"></a>

## FGraphEditorDragDropAction::IsSupportedBySchema

Source/Editor/GraphEditor/Public/GraphEditorDragDropAction.h, строка 61 · function

```
bool FGraphEditorDragDropAction::IsSupportedBySchema(const UEdGraphSchema * Schema) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 61–61

```
61 Возвращает true
```

<a id="sym-1039731"></a>

## FGraphEditorDragDropAction::HasFeedbackMessage

Source/Editor/GraphEditor/Public/GraphEditorDragDropAction.h, строка 63 · prototype

```
UE_API bool FGraphEditorDragDropAction::HasFeedbackMessage()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038304)

<a id="sym-1039732"></a>

## FGraphEditorDragDropAction::SetFeedbackMessage

Source/Editor/GraphEditor/Public/GraphEditorDragDropAction.h, строка 64 · prototype

```
UE_API void FGraphEditorDragDropAction::SetFeedbackMessage(const TSharedPtr<SWidget> & Message)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038305)

<a id="sym-1039733"></a>

## FGraphEditorDragDropAction::SetSimpleFeedbackMessage

Source/Editor/GraphEditor/Public/GraphEditorDragDropAction.h, строка 65 · prototype

```
UE_API void FGraphEditorDragDropAction::SetSimpleFeedbackMessage(const FSlateBrush * Icon,const FSlateColor & IconColor,const FText & Message,const FSlateBrush * SecondaryIcon=nullptr,const FSlateColor SecondaryColor=FSlateColor ())
```

[Разбор связанной реализации](symbols-1039.md#sym-1038306)

<a id="sym-1039734"></a>

## FGraphEditorDragDropAction::GetHoveredPin

Source/Editor/GraphEditor/Public/GraphEditorDragDropAction.h, строка 68 · prototype

```
UE_API UEdGraphPin * FGraphEditorDragDropAction::GetHoveredPin() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038288)

<a id="sym-1039735"></a>

## FGraphEditorDragDropAction::GetHoveredNode

Source/Editor/GraphEditor/Public/GraphEditorDragDropAction.h, строка 69 · prototype

```
UE_API UEdGraphNode * FGraphEditorDragDropAction::GetHoveredNode() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038289)

<a id="sym-1039736"></a>

## FGraphEditorDragDropAction::GetHoveredGraph

Source/Editor/GraphEditor/Public/GraphEditorDragDropAction.h, строка 70 · prototype

```
UE_API UEdGraph * FGraphEditorDragDropAction::GetHoveredGraph() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038290)

<a id="sym-1039737"></a>

## FGraphEditorDragDropAction::Construct

Source/Editor/GraphEditor/Public/GraphEditorDragDropAction.h, строка 73 · prototype

```
UE_API void FGraphEditorDragDropAction::Construct()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038303)

Комментарий исходника

```
Constructs the window and widget if applicable
```

<a id="sym-1039738"></a>

## FGraphEditorDragDropAction::GetIconVisible

Source/Editor/GraphEditor/Public/GraphEditorDragDropAction.h, строка 75 · prototype

```
UE_API EVisibility FGraphEditorDragDropAction::GetIconVisible() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038307)

<a id="sym-1039739"></a>

## FGraphEditorDragDropAction::GetErrorIconVisible

Source/Editor/GraphEditor/Public/GraphEditorDragDropAction.h, строка 76 · prototype

```
UE_API EVisibility FGraphEditorDragDropAction::GetErrorIconVisible() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038308)

<a id="sym-1039740"></a>

## FGraphSchemaActionDragDropAction::DRAG_DROP_OPERATOR_TYPE

Source/Editor/GraphEditor/Public/GraphEditorDragDropAction.h, строка 105 · prototype

```
FGraphSchemaActionDragDropAction::DRAG_DROP_OPERATOR_TYPE(FGraphSchemaActionDragDropAction,FGraphEditorDragDropAction)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1039741"></a>

## FGraphSchemaActionDragDropAction::DroppedOnPanel

Source/Editor/GraphEditor/Public/GraphEditorDragDropAction.h, строка 109 · prototype

```
UE_API FReply FGraphSchemaActionDragDropAction::DroppedOnPanel(const TSharedRef<SWidget> & Panel,const FVector2f & ScreenPosition,const FVector2f & GraphPosition,UEdGraph & Graph)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038311)

<a id="sym-1039742"></a>

## FGraphSchemaActionDragDropAction::DroppedOnPin

Source/Editor/GraphEditor/Public/GraphEditorDragDropAction.h, строка 110 · prototype

```
UE_API FReply FGraphSchemaActionDragDropAction::DroppedOnPin(const FVector2f & ScreenPosition,const FVector2f & GraphPosition)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038312)

<a id="sym-1039743"></a>

## FGraphSchemaActionDragDropAction::New

Source/Editor/GraphEditor/Public/GraphEditorDragDropAction.h, строка 113 · function

```
TSharedRef<FGraphSchemaActionDragDropAction> FGraphSchemaActionDragDropAction::New(TSharedPtr<FEdGraphSchemaAction> InActionNode)
```

AST · строки 113–119

```
115 Объявляет — TSharedRef<FGraphSchemaActionDragDropAction> Operation = MakeShareable(new FGraphSchemaActionDragDropAction);
116 Записывает в Operation->SourceAction значение InActionNode
117 Вызывает Operation->Construct()
118 Возвращает Operation
```

<a id="sym-1039744"></a>

## FGraphSchemaActionDragDropAction::GetDefaultStatusSymbol

Source/Editor/GraphEditor/Public/GraphEditorDragDropAction.h, строка 122 · prototype

```
UE_API void FGraphSchemaActionDragDropAction::GetDefaultStatusSymbol(const FSlateBrush * & PrimaryBrushOut,FSlateColor & IconColorOut,FSlateBrush const * & SecondaryBrushOut,FSlateColor & SecondaryColorOut) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038310)

<a id="sym-1039745"></a>

## FGraphEditorModule::StartupModule

Source/Editor/GraphEditor/Public/GraphEditorModule.h, строка 30 · prototype

```
void FGraphEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038314)

<a id="sym-1039746"></a>

## FGraphEditorModule::ShutdownModule

Source/Editor/GraphEditor/Public/GraphEditorModule.h, строка 31 · prototype

```
void FGraphEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038315)

<a id="sym-1039747"></a>

## FGraphEditorModule::DECLARE_DELEGATE_RetVal_FiveParams

Source/Editor/GraphEditor/Public/GraphEditorModule.h, строка 35 · prototype

```
FGraphEditorModule::DECLARE_DELEGATE_RetVal_FiveParams(TSharedRef<FExtender>,FGraphEditorMenuExtender_SelectedNode,const TSharedRef<FUICommandList>,const UEdGraph *,const UEdGraphNode *,const UEdGraphPin *,bool)
```

Явное объявление · строки 35–35

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<FExtender>,FGraphEditorMenuExtender_SelectedNode,const TSharedRef<FUICommandList>,const UEdGraph *,const UEdGraphNode *,const UEdGraphPin *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:90  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-1039748"></a>

## FGraphEditorModule::GetAllGraphEditorContextMenuExtender

Source/Editor/GraphEditor/Public/GraphEditorModule.h, строка 36 · function

```
TArray<FGraphEditorMenuExtender_SelectedNode> & FGraphEditorModule::GetAllGraphEditorContextMenuExtender()
```

Границы Ctags · строки 36–36

```
36 Возвращает GraphEditorContextMenuExtender
```

<a id="sym-1039749"></a>

## FGraphEditorModule::PRIVATE_MakeGraphEditor

Source/Editor/GraphEditor/Public/GraphEditorModule.h, строка 46 · prototype

```
TSharedRef<SGraphEditor> FGraphEditorModule::PRIVATE_MakeGraphEditor(const TSharedPtr<FUICommandList> & InAdditionalCommands,const TAttribute<bool> & InIsEditable,const TAttribute<bool> & InDisplayAsReadOnly,const TAttribute<bool> & InIsEmpty,TAttribute<FGraphAppearanceInfo> Appearance,TSharedPtr<SWidget> InTitleBar,UEdGraph * InGraphToEdit,SGraphEditor::FGraphEditorEvents GraphEvents,bool InAutoExpandActionMenu,TSharedPtr<TArray<FDiffSingleResult>> DiffResults,TAttribute<int32> FocusedDiffResult,FSimpleDelegate InOnNavigateHistoryBack,FSimpleDelegate InOnNavigateHistoryForward,TAttribute<bool> ShowGraphStateOverlay,TAttribute<bool> AllowConnectionSlicing,FOnGraphEditorTickDelegate InOnTickDelegate,bool bGraphSupportsInvalidation)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038316)

Комментарий исходника

```
DO NOT CALL THIS METHOD. Use SNew(SGraphEditor) to make instances of SGraphEditor.

@return A GraphEditor implementation.
```

<a id="sym-1039750"></a>

## UGraphEditorSettings::PostEditChangeProperty

Source/Editor/GraphEditor/Public/GraphEditorSettings.h, строка 43 · prototype

```
UE_API void UGraphEditorSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038318)

Комментарий исходника

```
UObject interface
```

<a id="sym-1039751"></a>

## UGraphEditorSettings::GetInputPinPadding

Source/Editor/GraphEditor/Public/GraphEditorSettings.h, строка 86 · prototype

```
UE_API FMargin UGraphEditorSettings::GetInputPinPadding() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038319)

Комментарий исходника

```
Returns the padding to use for an input pin on a graph node
```

<a id="sym-1039752"></a>

## UGraphEditorSettings::GetOutputPinPadding

Source/Editor/GraphEditor/Public/GraphEditorSettings.h, строка 89 · prototype

```
UE_API FMargin UGraphEditorSettings::GetOutputPinPadding() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038320)

Комментарий исходника

```
Returns the padding to use for an output pin on a graph node
```

<a id="sym-1039753"></a>

## UGraphEditorSettings::GetNonPinNodeBodyPadding

Source/Editor/GraphEditor/Public/GraphEditorSettings.h, строка 92 · prototype

```
UE_API FMargin UGraphEditorSettings::GetNonPinNodeBodyPadding() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038321)

Комментарий исходника

```
Returns the padding to use for a node region that won't contain a pin
```

<a id="sym-1039754"></a>

## UGraphEditorSettings::GetShadowDeltaSize

Source/Editor/GraphEditor/Public/GraphEditorSettings.h, строка 95 · prototype

```
UE_API UE::Slate::FDeprecateVector2DResult UGraphEditorSettings::GetShadowDeltaSize() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038322)

Комментарий исходника

```
Returns the size adjustment from node render geometry to shadow render geometry
```

<a id="sym-1039755"></a>

## UGraphEditorSettings::ComputeSplineTangent

Source/Editor/GraphEditor/Public/GraphEditorSettings.h, строка 144 · prototype

```
UE_API UE::Slate::FDeprecateVector2DResult UGraphEditorSettings::ComputeSplineTangent(const UE::Slate::FDeprecateVector2DParameter & Start,const UE::Slate::FDeprecateVector2DParameter & End) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038323)

Комментарий исходника

```
Compute a tangent given the start and end points of the spline
```

<a id="sym-1039756"></a>

## FGraphSplineOverlapResult::FGraphSplineOverlapResult

Source/Editor/GraphEditor/Public/GraphSplineOverlapResult.h, строка 16 · function

```
FGraphSplineOverlapResult::FGraphSplineOverlapResult(bool InCloseToSpline=false)
```

AST · строки 16–27

```
17 Инициализирует — : Pin1Handle(nullptr) , Pin2Handle(nullptr) , BestPinHandle(nullptr) , Pin1(nullptr) , Pin2(nullptr) , DistanceSquared(FLT_MAX) , DistanceSquaredToPin1(FLT_MAX) , DistanceSquaredToPin2(FLT_MAX) , bCloseToSpline(InCloseToSpline)
26 Пустое тело функции.
```

<a id="sym-1039757"></a>

## FGraphSplineOverlapResult::FGraphSplineOverlapResult

Source/Editor/GraphEditor/Public/GraphSplineOverlapResult.h, строка 29 · function

```
FGraphSplineOverlapResult::FGraphSplineOverlapResult(UEdGraphPin * InPin1,UEdGraphPin * InPin2,float InDistanceSquared,float InDistanceSquaredToPin1,float InDistanceSquaredToPin2,bool InCloseToSpline)
```

AST · строки 29–40

```
30 Инициализирует — : Pin1Handle(InPin1) , Pin2Handle(InPin2) , BestPinHandle(nullptr) , Pin1(InPin1) , Pin2(InPin2) , DistanceSquared(InDistanceSquared) , DistanceSquaredToPin1(InDistanceSquaredToPin1) , DistanceSquaredToPin2(InDistanceSquaredToPin2) , bCloseToSpline(InCloseToSpline)
39 Пустое тело функции.
```

<a id="sym-1039758"></a>

## FGraphSplineOverlapResult::IsValid

Source/Editor/GraphEditor/Public/GraphSplineOverlapResult.h, строка 42 · function

```
bool FGraphSplineOverlapResult::IsValid() const
```

Результат определяет оператор < для левого операнда DistanceSquared и правого операнда FLT_MAX.

AST · строки 42–45

```
44 Возвращает DistanceSquared < FLT_MAX
```

<a id="sym-1039759"></a>

## FGraphSplineOverlapResult::ComputeBestPin

Source/Editor/GraphEditor/Public/GraphSplineOverlapResult.h, строка 47 · prototype

```
UE_API void FGraphSplineOverlapResult::ComputeBestPin()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038152)

<a id="sym-1039760"></a>

## FGraphSplineOverlapResult::GetDistanceSquared

Source/Editor/GraphEditor/Public/GraphSplineOverlapResult.h, строка 49 · function

```
float FGraphSplineOverlapResult::GetDistanceSquared() const
```

AST · строки 49–52

```
51 Возвращает DistanceSquared
```

<a id="sym-1039761"></a>

## FGraphSplineOverlapResult::GetCloseToSpline

Source/Editor/GraphEditor/Public/GraphSplineOverlapResult.h, строка 54 · function

```
bool FGraphSplineOverlapResult::GetCloseToSpline() const
```

AST · строки 54–57

```
56 Возвращает bCloseToSpline
```

<a id="sym-1039762"></a>

## FGraphSplineOverlapResult::SetCloseToSpline

Source/Editor/GraphEditor/Public/GraphSplineOverlapResult.h, строка 59 · function

```
void FGraphSplineOverlapResult::SetCloseToSpline(bool InCloseToSpline)
```

Выполняет присваивание bCloseToSpline из InCloseToSpline. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–62

```
61 Записывает в bCloseToSpline значение InCloseToSpline
```

<a id="sym-1039763"></a>

## FGraphSplineOverlapResult::GetBestPinWidget

Source/Editor/GraphEditor/Public/GraphSplineOverlapResult.h, строка 64 · function

```
TSharedPtr<class SGraphPin> FGraphSplineOverlapResult::GetBestPinWidget(const class SGraphPanel & InGraphPanel) const
```

AST · строки 64–72

```
66 Объявляет — TSharedPtr<class SGraphPin> Result;
67 Если (IsValid())
69   Записывает в Result значение BestPinHandle.FindInGraphPanel(InGraphPanel)
71 Возвращает Result
```

<a id="sym-1039764"></a>

## FGraphSplineOverlapResult::GetBestPinHandle

Source/Editor/GraphEditor/Public/GraphSplineOverlapResult.h, строка 74 · function

```
FGraphPinHandle FGraphSplineOverlapResult::GetBestPinHandle() const
```

AST · строки 74–77

```
76 Возвращает BestPinHandle
```

<a id="sym-1039765"></a>

## FGraphSplineOverlapResult::GetPin1Handle

Source/Editor/GraphEditor/Public/GraphSplineOverlapResult.h, строка 79 · function

```
FGraphPinHandle FGraphSplineOverlapResult::GetPin1Handle() const
```

AST · строки 79–79

```
79 Возвращает Pin1Handle
```

<a id="sym-1039766"></a>

## FGraphSplineOverlapResult::GetPin2Handle

Source/Editor/GraphEditor/Public/GraphSplineOverlapResult.h, строка 80 · function

```
FGraphPinHandle FGraphSplineOverlapResult::GetPin2Handle() const
```

AST · строки 80–80

```
80 Возвращает Pin2Handle
```

<a id="sym-1039767"></a>

## FGraphSplineOverlapResult::GetPins

Source/Editor/GraphEditor/Public/GraphSplineOverlapResult.h, строка 82 · prototype

```
UE_API bool FGraphSplineOverlapResult::GetPins(const class SGraphPanel & InGraphPanel,UEdGraphPin * & OutPin1,UEdGraphPin * & OutPin2) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038153)

<a id="sym-1039768"></a>

## FGraphSplineOverlapResult::GetPinWidgets

Source/Editor/GraphEditor/Public/GraphSplineOverlapResult.h, строка 83 · prototype

```
UE_API void FGraphSplineOverlapResult::GetPinWidgets(const class SGraphPanel & InGraphPanel,TSharedPtr<class SGraphPin> & OutPin1,TSharedPtr<class SGraphPin> & OutPin2) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038154)

<a id="sym-1039769"></a>

## FKismetNodeInfoContext::FObjectUUIDPair::FObjectUUIDPair

Source/Editor/GraphEditor/Public/KismetNodes/KismetNodeInfoContext.h, строка 30 · function

```
FKismetNodeInfoContext::FObjectUUIDPair::FObjectUUIDPair(class UObject * InObject,int32 InUUID)
```

AST · строки 30–30

```
30 Инициализирует — : Object(InObject), UUID(InUUID)
30 Пустое тело функции.
```

<a id="sym-1039770"></a>

## FKismetNodeInfoContext::FObjectUUIDPair::GetDisplayName

Source/Editor/GraphEditor/Public/KismetNodes/KismetNodeInfoContext.h, строка 32 · function

```
FString FKismetNodeInfoContext::FObjectUUIDPair::GetDisplayName() const
```

AST · строки 32–42

```
34 Если (AActor* Actor = Cast<AActor>(Object))
36   Возвращает Actor->GetActorLabel()
38 Иначе
40   Возвращает (Object != NULL) ? Object->GetName() : TEXT("(null)")
```

<a id="sym-1039771"></a>

## FKismetNodeInfoContext::FKismetNodeInfoContext

Source/Editor/GraphEditor/Public/KismetNodes/KismetNodeInfoContext.h, строка 60 · prototype

```
FKismetNodeInfoContext::FKismetNodeInfoContext(class UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038401)

<a id="sym-1039772"></a>

## SGraphNodeK2Base::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/KismetNodes/SGraphNodeK2Base.h, строка 27 · function

```
SGraphNodeK2Base::SLATE_BEGIN_ARGS(SGraphNodeK2Base)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1039773"></a>

## SGraphNodeK2Base::SLATE_ARGUMENT

Source/Editor/GraphEditor/Public/KismetNodes/SGraphNodeK2Base.h, строка 28 · prototype

```
SGraphNodeK2Base::SLATE_ARGUMENT(TSharedPtr<ISlateStyle>,Style)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1039774"></a>

## SGraphNodeK2Base::UpdateGraphNode

Source/Editor/GraphEditor/Public/KismetNodes/SGraphNodeK2Base.h, строка 34 · prototype

```
UE_API void SGraphNodeK2Base::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038427)

Комментарий исходника

```
~ Begin SGraphNode Interface
```

<a id="sym-1039775"></a>

## SGraphNodeK2Base::GetOverlayBrushes

Source/Editor/GraphEditor/Public/KismetNodes/SGraphNodeK2Base.h, строка 37 · prototype

```
UE_API void SGraphNodeK2Base::GetOverlayBrushes(bool bSelected,const FVector2f & WidgetSize,TArray<FOverlayBrushInfo> & Brushes) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038429)

Комментарий исходника

```
~ Begin SNodePanel::SNode Interface
```

<a id="sym-1039776"></a>

## SGraphNodeK2Base::GetNodeInfoPopups

Source/Editor/GraphEditor/Public/KismetNodes/SGraphNodeK2Base.h, строка 38 · prototype

```
UE_API void SGraphNodeK2Base::GetNodeInfoPopups(FNodeInfoContext * Context,TArray<FGraphInformationPopupInfo> & Popups) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038430)

<a id="sym-1039777"></a>

## SGraphNodeK2Base::GetShadowBrush

Source/Editor/GraphEditor/Public/KismetNodes/SGraphNodeK2Base.h, строка 39 · prototype

```
UE_API const FSlateBrush * SGraphNodeK2Base::GetShadowBrush(bool bSelected) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038431)

<a id="sym-1039778"></a>

## SGraphNodeK2Base::GetDiffHighlightBrushes

Source/Editor/GraphEditor/Public/KismetNodes/SGraphNodeK2Base.h, строка 40 · prototype

```
UE_API void SGraphNodeK2Base::GetDiffHighlightBrushes(const FSlateBrush * & BackgroundOut,const FSlateBrush * & ForegroundOut) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038432)

<a id="sym-1039779"></a>

## SGraphNodeK2Base::PerformSecondPassLayout

Source/Editor/GraphEditor/Public/KismetNodes/SGraphNodeK2Base.h, строка 41 · prototype

```
UE_API void SGraphNodeK2Base::PerformSecondPassLayout(const TMap<UObject *,TSharedRef<SNode>> & NodeToWidgetLookup) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038433)

<a id="sym-1039780"></a>

## SGraphNodeK2Base::GetComplexTooltip

Source/Editor/GraphEditor/Public/KismetNodes/SGraphNodeK2Base.h, строка 45 · prototype

```
UE_API TSharedPtr<SToolTip> SGraphNodeK2Base::GetComplexTooltip()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038419)

Комментарий исходника

```
~ Begin SGraphNode Interface
```

<a id="sym-1039781"></a>

## SGraphNodeK2Base::UpdateStandardNode

Source/Editor/GraphEditor/Public/KismetNodes/SGraphNodeK2Base.h, строка 49 · prototype

```
UE_API void SGraphNodeK2Base::UpdateStandardNode()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038417)

Комментарий исходника

```
Set up node in 'standard' mode
```

<a id="sym-1039782"></a>

## SGraphNodeK2Base::UpdateCompactNode

Source/Editor/GraphEditor/Public/KismetNodes/SGraphNodeK2Base.h, строка 51 · prototype

```
UE_API void SGraphNodeK2Base::UpdateCompactNode()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038418)

Комментарий исходника

```
Set up node in 'compact' mode
```

<a id="sym-1039783"></a>

## SGraphNodeK2Base::GetNodeCompactTitle

Source/Editor/GraphEditor/Public/KismetNodes/SGraphNodeK2Base.h, строка 54 · prototype

```
UE_API FText SGraphNodeK2Base::GetNodeCompactTitle() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038428)

Комментарий исходника

```
Get title in compact mode
```

<a id="sym-1039784"></a>

## SGraphNodeK2Base::GetToolTipHeading

Source/Editor/GraphEditor/Public/KismetNodes/SGraphNodeK2Base.h, строка 57 · prototype

```
UE_API FText SGraphNodeK2Base::GetToolTipHeading() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038424)

Комментарий исходника

```
Retrieves text to tack on to the top of the tooltip (above the standard text)
```

<a id="sym-1039785"></a>

## SGraphNodeK2Base::GetStyleSet

Source/Editor/GraphEditor/Public/KismetNodes/SGraphNodeK2Base.h, строка 60 · prototype

```
UE_API const ISlateStyle & SGraphNodeK2Base::GetStyleSet() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038425)

Комментарий исходника

```
Returns the slate style to use for this node
```

<a id="sym-1039786"></a>

## SGraphNodeK2Composite::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/KismetNodes/SGraphNodeK2Composite.h, строка 22 · function

```
SGraphNodeK2Composite::SLATE_BEGIN_ARGS(SGraphNodeK2Composite)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1039787"></a>

## SGraphNodeK2Composite::SLATE_END_ARGS

Source/Editor/GraphEditor/Public/KismetNodes/SGraphNodeK2Composite.h, строка 23 · prototype

```
SGraphNodeK2Composite::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1039788"></a>

## SGraphNodeK2Composite::UpdateGraphNode

Source/Editor/GraphEditor/Public/KismetNodes/SGraphNodeK2Composite.h, строка 28 · prototype

```
UE_API void SGraphNodeK2Composite::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038435)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-1039789"></a>

## SGraphNodeK2Composite::GetComplexTooltip

Source/Editor/GraphEditor/Public/KismetNodes/SGraphNodeK2Composite.h, строка 29 · prototype

```
UE_API TSharedPtr<SToolTip> SGraphNodeK2Composite::GetComplexTooltip()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038437)

<a id="sym-1039790"></a>

## SGraphNodeK2Composite::GetInnerGraph

Source/Editor/GraphEditor/Public/KismetNodes/SGraphNodeK2Composite.h, строка 32 · prototype

```
UE_API UEdGraph * SGraphNodeK2Composite::GetInnerGraph() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038436)

<a id="sym-1039791"></a>

## SGraphNodeK2Composite::GetPreviewCornerText

Source/Editor/GraphEditor/Public/KismetNodes/SGraphNodeK2Composite.h, строка 34 · prototype

```
UE_API FText SGraphNodeK2Composite::GetPreviewCornerText() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038439)

<a id="sym-1039792"></a>

## SGraphNodeK2Composite::GetTooltipTextForNode

Source/Editor/GraphEditor/Public/KismetNodes/SGraphNodeK2Composite.h, строка 35 · prototype

```
UE_API FText SGraphNodeK2Composite::GetTooltipTextForNode() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038440)

<a id="sym-1039793"></a>

## SGraphNodeK2Composite::CreateNodeBody

Source/Editor/GraphEditor/Public/KismetNodes/SGraphNodeK2Composite.h, строка 37 · prototype

```
UE_API TSharedRef<SWidget> SGraphNodeK2Composite::CreateNodeBody()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038441)

<a id="sym-1039794"></a>

## SGraphNodeK2Default::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/KismetNodes/SGraphNodeK2Default.h, строка 16 · function

```
SGraphNodeK2Default::SLATE_BEGIN_ARGS(SGraphNodeK2Default)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1039795"></a>

## SGraphNodeK2Default::SLATE_END_ARGS

Source/Editor/GraphEditor/Public/KismetNodes/SGraphNodeK2Default.h, строка 17 · prototype

```
SGraphNodeK2Default::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1039796"></a>

## SGraphNodeK2Event::SGraphNodeK2Event

Source/Editor/GraphEditor/Public/KismetNodes/SGraphNodeK2Event.h, строка 23 · function

```
SGraphNodeK2Event::SGraphNodeK2Event()
```

AST · строки 23–23

```
23 Инициализирует — : SGraphNodeK2Default(), bHasDelegateOutputPin(false)
23 Пустое тело функции.
```

<a id="sym-1039797"></a>

## SGraphNodeK2Event::CreateTitleWidget

Source/Editor/GraphEditor/Public/KismetNodes/SGraphNodeK2Event.h, строка 26 · prototype

```
UE_API TSharedRef<SWidget> SGraphNodeK2Event::CreateTitleWidget(TSharedPtr<SNodeTitle> NodeTitle)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038482)

<a id="sym-1039798"></a>

## SGraphNodeK2Event::UseLowDetailNodeTitles

Source/Editor/GraphEditor/Public/KismetNodes/SGraphNodeK2Event.h, строка 27 · prototype

```
UE_API bool SGraphNodeK2Event::UseLowDetailNodeTitles() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038480)

<a id="sym-1039799"></a>

## SGraphNodeK2Event::AddPin

Source/Editor/GraphEditor/Public/KismetNodes/SGraphNodeK2Event.h, строка 28 · prototype

```
UE_API void SGraphNodeK2Event::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038479)

<a id="sym-1039800"></a>

## SGraphNodeK2Event::SetDefaultTitleAreaWidget

Source/Editor/GraphEditor/Public/KismetNodes/SGraphNodeK2Event.h, строка 31 · function

```
void SGraphNodeK2Event::SetDefaultTitleAreaWidget(TSharedRef<SOverlay> DefaultTitleAreaWidget)
```

Выполняет присваивание TitleAreaWidget из DefaultTitleAreaWidget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–34

```
33 Записывает в TitleAreaWidget значение DefaultTitleAreaWidget
```

<a id="sym-1039801"></a>

## SGraphNodeK2Event::ParentUseLowDetailNodeTitles

Source/Editor/GraphEditor/Public/KismetNodes/SGraphNodeK2Event.h, строка 37 · function

```
bool SGraphNodeK2Event::ParentUseLowDetailNodeTitles() const
```

Возвращает результат SGraphNodeK2Default::UseLowDetailNodeTitles без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает SGraphNodeK2Default::UseLowDetailNodeTitles()
```

<a id="sym-1039802"></a>

## SGraphNodeK2Event::GetTitleVisibility

Source/Editor/GraphEditor/Public/KismetNodes/SGraphNodeK2Event.h, строка 42 · prototype

```
UE_API EVisibility SGraphNodeK2Event::GetTitleVisibility() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038481)

<a id="sym-1039803"></a>

## SGraphNodeK2Var::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/KismetNodes/SGraphNodeK2Var.h, строка 23 · function

```
SGraphNodeK2Var::SLATE_BEGIN_ARGS(SGraphNodeK2Var)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1039804"></a>

## SGraphNodeK2Var::SLATE_END_ARGS

Source/Editor/GraphEditor/Public/KismetNodes/SGraphNodeK2Var.h, строка 24 · prototype

```
SGraphNodeK2Var::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1039805"></a>

## SGraphNodeK2Var::GetShadowBrush

Source/Editor/GraphEditor/Public/KismetNodes/SGraphNodeK2Var.h, строка 28 · prototype

```
UE_API const FSlateBrush * SGraphNodeK2Var::GetShadowBrush(bool bSelected) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038508)

<a id="sym-1039806"></a>

## SGraphNodeK2Var::GetDiffHighlightBrushes

Source/Editor/GraphEditor/Public/KismetNodes/SGraphNodeK2Var.h, строка 30 · prototype

```
UE_API void SGraphNodeK2Var::GetDiffHighlightBrushes(const FSlateBrush * & BackgroundOut,const FSlateBrush * & ForegroundOut) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038509)

<a id="sym-1039807"></a>

## SGraphNodeK2Var::UpdateGraphNode

Source/Editor/GraphEditor/Public/KismetNodes/SGraphNodeK2Var.h, строка 33 · prototype

```
UE_API void SGraphNodeK2Var::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038507)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-1039808"></a>

## SGraphNodeK2Var::GetVariableColor

Source/Editor/GraphEditor/Public/KismetNodes/SGraphNodeK2Var.h, строка 37 · prototype

```
UE_API FSlateColor SGraphNodeK2Var::GetVariableColor() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038505)

<a id="sym-1039809"></a>

## SGraphNodeK2Var::UpdateTitleWidget

Source/Editor/GraphEditor/Public/KismetNodes/SGraphNodeK2Var.h, строка 40 · prototype

```
UE_API TSharedRef<SWidget> SGraphNodeK2Var::UpdateTitleWidget(FText InTitleText,TSharedPtr<SWidget> InTitleWidget,EHorizontalAlignment & InOutTitleHAlign,FMargin & InOutTitleMargin) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038506)

Комментарий исходника

```
Allow derived classes to override title widget
```

<a id="sym-1039810"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinBool.h, строка 20 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–20

```
20 Возвращает true
```

<a id="sym-1039811"></a>

## SGraphPinBool::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinBool.h, строка 26 · function

```
SGraphPinBool::SLATE_BEGIN_ARGS(SGraphPinBool)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1039812"></a>

## SGraphPinBool::SLATE_END_ARGS

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinBool.h, строка 27 · prototype

```
SGraphPinBool::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1039813"></a>

## SGraphPinBool::GetDefaultValueWidget

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinBool.h, строка 33 · prototype

```
UE_API TSharedRef<SWidget> SGraphPinBool::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038571)

Комментарий исходника

```
~ Begin SGraphPin Interface
```

<a id="sym-1039814"></a>

## SGraphPinBool::IsDefaultValueChecked

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinBool.h, строка 37 · prototype

```
UE_API ECheckBoxState SGraphPinBool::IsDefaultValueChecked() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038572)

Комментарий исходника

```
Determine if the check box should be checked or not
```

<a id="sym-1039815"></a>

## SGraphPinBool::OnDefaultValueCheckBoxChanged

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinBool.h, строка 40 · prototype

```
UE_API void SGraphPinBool::OnDefaultValueCheckBoxChanged(ECheckBoxState InIsChecked)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038573)

Комментарий исходника

```
Called when check box is changed
```

<a id="sym-1039816"></a>

## SGraphPinClass::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinClass.h, строка 27 · function

```
SGraphPinClass::SLATE_BEGIN_ARGS(SGraphPinClass)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1039817"></a>

## SGraphPinClass::SLATE_END_ARGS

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinClass.h, строка 28 · prototype

```
SGraphPinClass::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1039818"></a>

## SGraphPinClass::SetAllowAbstractClasses

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinClass.h, строка 31 · function

```
void SGraphPinClass::SetAllowAbstractClasses(bool bAllow)
```

Выполняет присваивание bAllowAbstractClasses из bAllow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–31

```
31 Записывает в bAllowAbstractClasses значение bAllow
```

<a id="sym-1039819"></a>

## SGraphPinClass::OnPickedNewClass

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinClass.h, строка 35 · prototype

```
UE_API void SGraphPinClass::OnPickedNewClass(UClass * ChosenClass)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038580)

Комментарий исходника

```
Called when a new class was picked via the asset picker
```

<a id="sym-1039820"></a>

## SGraphPinClass::OnClickUse

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinClass.h, строка 38 · prototype

```
UE_API FReply SGraphPinClass::OnClickUse()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038575)

Комментарий исходника

```
~ Begin SGraphPinObject Interface
```

<a id="sym-1039821"></a>

## SGraphPinClass::AllowSelfPinWidget

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinClass.h, строка 39 · function

```
bool SGraphPinClass::AllowSelfPinWidget() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 39–39

```
39 Возвращает false
```

<a id="sym-1039822"></a>

## SGraphPinClass::GenerateAssetPicker

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinClass.h, строка 40 · prototype

```
UE_API TSharedRef<SWidget> SGraphPinClass::GenerateAssetPicker()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038578)

<a id="sym-1039823"></a>

## SGraphPinClass::GetDefaultComboText

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinClass.h, строка 41 · prototype

```
UE_API FText SGraphPinClass::GetDefaultComboText() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038581)

<a id="sym-1039824"></a>

## SGraphPinClass::GetOnUseButtonDelegate

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinClass.h, строка 42 · prototype

```
UE_API FOnClicked SGraphPinClass::GetOnUseButtonDelegate()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038579)

<a id="sym-1039825"></a>

## SGraphPinClass::GetAssetData

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinClass.h, строка 43 · prototype

```
UE_API const FAssetData & SGraphPinClass::GetAssetData(bool bRuntimePath) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038582)

<a id="sym-1039826"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinColor.h, строка 24 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-1039827"></a>

## SGraphPinColor::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinColor.h, строка 30 · function

```
SGraphPinColor::SLATE_BEGIN_ARGS(SGraphPinColor)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1039828"></a>

## SGraphPinColor::SLATE_END_ARGS

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinColor.h, строка 31 · prototype

```
SGraphPinColor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1039829"></a>

## SGraphPinColor::GetColor

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinColor.h, строка 36 · prototype

```
UE_API FLinearColor SGraphPinColor::GetColor() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038601)

Комментарий исходника

```
Return the current color value stored in the pin
```

<a id="sym-1039830"></a>

## SGraphPinColor::GetDefaultValueWidget

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinColor.h, строка 40 · prototype

```
UE_API TSharedRef<SWidget> SGraphPinColor::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038599)

Комментарий исходника

```
~ Begin SGraphPin Interface
```

<a id="sym-1039831"></a>

## SGraphPinColor::OnColorBoxClicked

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinColor.h, строка 44 · prototype

```
UE_API FReply SGraphPinColor::OnColorBoxClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038600)

Комментарий исходника

```
Called when clicking on the color button
```

<a id="sym-1039832"></a>

## SGraphPinColor::OnColorCommitted

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinColor.h, строка 47 · prototype

```
UE_API void SGraphPinColor::OnColorCommitted(FLinearColor color)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038602)

Комментарий исходника

```
Called when the color picker commits a color value
```

<a id="sym-1039833"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinEnum.h, строка 22 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-1039834"></a>

## SGraphPinEnum::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinEnum.h, строка 28 · function

```
SGraphPinEnum::SLATE_BEGIN_ARGS(SGraphPinEnum)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1039835"></a>

## SGraphPinEnum::SLATE_ARGUMENT

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinEnum.h, строка 31 · prototype

```
SGraphPinEnum::SLATE_ARGUMENT(TArray<FString>,ValidEnumValues)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The array of values to allow in the combobox. All values permitted if this array is empty.
```

<a id="sym-1039836"></a>

## SGraphPinEnum::GetDefaultValueWidget

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinEnum.h, строка 44 · prototype

```
UE_API TSharedRef<SWidget> SGraphPinEnum::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038615)

Комментарий исходника

```
Function to create class specific widget.

@return Reference to the newly created widget object
```

<a id="sym-1039837"></a>

## SGraphPinEnum::OnGetText

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinEnum.h, строка 53 · prototype

```
UE_API FString SGraphPinEnum::OnGetText() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038619)

Комментарий исходника

```
Function to get current string associated with the combo box selection

@return currently selected string
```

<a id="sym-1039838"></a>

## SGraphPinEnum::GenerateComboBoxIndexes

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinEnum.h, строка 60 · prototype

```
UE_API void SGraphPinEnum::GenerateComboBoxIndexes(TArray<TSharedPtr<int32>> & OutComboBoxIndexes)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038620)

Комментарий исходника

```
Function to generate the list of indexes from the enum object

@param OutComboBoxIndexes - Int array reference to store the list of indexes
```

<a id="sym-1039839"></a>

## SGraphPinEnum::ComboBoxSelectionChanged

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinEnum.h, строка 68 · prototype

```
UE_API void SGraphPinEnum::ComboBoxSelectionChanged(TSharedPtr<int32> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038618)

Комментарий исходника

```
Function to set the newly selected index

@param NewSelection The newly selected item in the combo box
@param SelectInfo Provides context on how the selection changed
```

<a id="sym-1039840"></a>

## SGraphPinEnum::OnGetFriendlyName

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinEnum.h, строка 75 · prototype

```
UE_API FText SGraphPinEnum::OnGetFriendlyName(int32 EnumIndex)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038616)

Комментарий исходника

```
Returns the friendly name of the enum at index EnumIndex

@param EnumIndex	- The index of the enum to return the friendly name for
```

<a id="sym-1039841"></a>

## SGraphPinEnum::OnGetTooltip

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinEnum.h, строка 82 · prototype

```
UE_API FText SGraphPinEnum::OnGetTooltip(int32 EnumIndex)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038617)

Комментарий исходника

```
Returns the tooltip of the enum at index EnumIndex

@param EnumIndex	- The index of the enum to return the tooltip for
```

<a id="sym-1039842"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinExec.h, строка 21 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–21

```
21 Возвращает true
```

<a id="sym-1039843"></a>

## SGraphPinExec::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinExec.h, строка 27 · function

```
SGraphPinExec::SLATE_BEGIN_ARGS(SGraphPinExec)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1039844"></a>

## SGraphPinExec::SLATE_END_ARGS

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinExec.h, строка 28 · prototype

```
SGraphPinExec::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1039845"></a>

## SGraphPinExec::GetDefaultValueWidget

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinExec.h, строка 34 · prototype

```
UE_API TSharedRef<SWidget> SGraphPinExec::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038623)

Комментарий исходника

```
~ Begin SGraphPin Interface
```

<a id="sym-1039846"></a>

## SGraphPinExec::GetPinIcon

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinExec.h, строка 35 · prototype

```
UE_API const FSlateBrush * SGraphPinExec::GetPinIcon() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038624)

<a id="sym-1039847"></a>

## SGraphPinExec::CachePinIcons

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinExec.h, строка 38 · prototype

```
UE_API void SGraphPinExec::CachePinIcons()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038622)

<a id="sym-1039848"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinInteger.h, строка 24 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-1039849"></a>

## SGraphPinInteger::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinInteger.h, строка 30 · function

```
SGraphPinInteger::SLATE_BEGIN_ARGS(SGraphPinInteger)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1039850"></a>

## SGraphPinInteger::SLATE_END_ARGS

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinInteger.h, строка 31 · prototype

```
SGraphPinInteger::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1039851"></a>

## SGraphPinInteger::GetDefaultValueWidget

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinInteger.h, строка 37 · prototype

```
UE_API TSharedRef<SWidget> SGraphPinInteger::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038635)

Комментарий исходника

```
~ Begin SGraphPinString Interface
```

<a id="sym-1039852"></a>

## SGraphPinIntegerSlider::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinIntegerSlider.h, строка 24 · function

```
SGraphPinIntegerSlider::SLATE_BEGIN_ARGS(SGraphPinIntegerSlider)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1039853"></a>

## SGraphPinIntegerSlider::SLATE_END_ARGS

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinIntegerSlider.h, строка 25 · prototype

```
SGraphPinIntegerSlider::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1039854"></a>

## SGraphPinIntegerSlider::GetDefaultValueWidget

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinIntegerSlider.h, строка 31 · prototype

```
UE_API TSharedRef<SWidget> SGraphPinIntegerSlider::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038642)

Комментарий исходника

```
~ Begin SGraphPinString Interface
```

<a id="sym-1039855"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinNum.h, строка 20 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–20

```
20 Возвращает true
```

<a id="sym-1039856"></a>

## SGraphPinNum::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinNum.h, строка 27 · function

```
SGraphPinNum::SLATE_BEGIN_ARGS(SGraphPinNum)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1039857"></a>

## SGraphPinNum::SLATE_END_ARGS

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinNum.h, строка 28 · function

```
SGraphPinNum::SLATE_END_ARGS()
```

Границы Ctags · строки 28–33

```
32 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-1039858"></a>

## SGraphPinNum::GetDefaultValueWidget

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinNum.h, строка 37 · function

```
TSharedRef<SWidget> SGraphPinNum::GetDefaultValueWidget()
```

AST · строки 37–51

```
39 Возвращает SNew(SBox) .MinDesiredWidth(18.0f) .MaxDesiredWidth(400.0f) [ SNew(SNumericEntryBox<NumericType>) .EditableTextBoxStyle(FAppStyle::Get(), "Graph.EditableTextBox") .BorderForegroundColor(FSlateColor::UseForeground()) .Visibility(this, &SGraphPinNum::GetDefaultValueVisibility) .IsEnabled(this, &SGraphPinNum::GetDefaultValueIsEditable) .Value(this, &SGraphPinNum::GetNumericValue) .OnValueCommitted(this, &SGraphPinNum::SetNumericValue) ]
```

<a id="sym-1039859"></a>

## SGraphPinNum::GetNumericValue

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinNum.h, строка 53 · function

```
TOptional<NumericType> SGraphPinNum::GetNumericValue() const
```

AST · строки 53–58

```
55 Объявляет — NumericType Num = NumericType();
56 Вызывает LexFromString(Num, *GraphPinObj->GetDefaultAsString())
57 Возвращает Num
```

<a id="sym-1039860"></a>

## SGraphPinNum::SetNumericValue

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinNum.h, строка 60 · function

```
void SGraphPinNum::SetNumericValue(NumericType InValue,ETextCommit::Type CommitType)
```

AST · строки 60–74

```
62 Если (GraphPinObj->IsPendingKill())
64   Завершает вызов без значения
67 Если (GetNumericValue() != InValue)
69   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("GraphEditor", "ChangeNumberPinValue", "Change Number Pin Value"));
70   Вызывает GraphPinObj->Modify()
72   Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, *LexToString(InValue))
```

<a id="sym-1039861"></a>

## SGraphPinNumSlider::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinNumSlider.h, строка 20 · function

```
SGraphPinNumSlider::SLATE_BEGIN_ARGS(SGraphPinNumSlider)
```

AST · строки 20–23

```
21 Инициализирует — :_MinDesiredBoxWidth(18.0f) ,_ShouldShowDisabledWhenConnected(false)
23 Пустое тело функции.
```

<a id="sym-1039862"></a>

## SGraphPinNumSlider::SLATE_ARGUMENT

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinNumSlider.h, строка 25 · function

```
SGraphPinNumSlider::SLATE_ARGUMENT(float,MinDesiredBoxWidth)
```

Границы Ctags · строки 25–36

```
31 Записывает в PinProperty значение InProperty
32 Записывает в MinDesiredBoxWidth значение InArgs._MinDesiredBoxWidth
33 Записывает в bShouldShowDisabledWhenConnected значение InArgs._ShouldShowDisabledWhenConnected
34 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-1039863"></a>

## SGraphPinNumSlider::GetDefaultValueWidget

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinNumSlider.h, строка 40 · function

```
TSharedRef<SWidget> SGraphPinNumSlider::GetDefaultValueWidget()
```

AST · строки 40–79

```
42 Объявляет — const typename TNumericPropertyParams<NumericType>::FMetaDataGetter MetaDataGetter = TNumericPropertyParams<NumericType>::FMetaDataGetter::CreateLambda([&](const FName& Key) { return (PinProperty) ? PinProperty->GetMetaData(Key) : FString(); });
47 Объявляет — TNumericPropertyParams<NumericType> NumericPropertyParams(PinProperty, PinProperty ? MetaDataGetter : nullptr);
49 Объявляет — const bool bAllowSpin = !(PinProperty && PinProperty->GetBoolMetaData("NoSpinbox"));
52 Записывает в LastSliderCommittedValue значение GetNumericValue().GetValue()
54 Возвращает SNew(SBox) .MinDesiredWidth(MinDesiredBoxWidth) .MaxDesiredWidth(400.0f) [ SNew(SNumericEntryBox<NumericType>) .EditableTextBoxStyle(FAppStyle::Get(), "Graph.EditableTextBox") .BorderForegroundColor(FSlateColor::UseForeground()) .Visibility(this, &SGraphPinNumSlider::GetDefaultValueVisibility) .IsEnabled(this, &SGraphPinNumSlider::GetDefaultValueIsEditable) .Value(this, &SGraphPinNumSlider::GetNumericValue) .MinValue(NumericPropertyParams.MinValue) .MaxValue(NumericPropertyParams.MaxValue) .MinSliderValue(NumericPropertyParams.MinSliderValue) .MaxSliderValue(NumericPropertyParams.MaxSliderValue) .SliderExponent(NumericPropertyParams.SliderExponent) .Delta(NumericPropertyParams.Delta) .LinearDeltaSensitivity(NumericPropertyParams.GetLinearDeltaSensitivityAttribute()) .AllowWheel(bAllowSpin) .WheelStep(NumericPropertyParams.WheelStep) .AllowSpin(bAllowSpin) .OnValueCommitted(this, &SGraphPinNumSlider::OnValueCommitted) .OnValueChanged(this, &SGraphPinNumSlider::OnValueChanged) .OnBeginSliderMovement(this, &SGraphPinNumSlider::OnBeginSliderMovement) .OnEndSliderMovement(this, &SGraphPinNumSlider::OnEndSliderMovement) ]
```

<a id="sym-1039864"></a>

## SGraphPinNumSlider::GetDefaultValueWidget::__anoncaaddd3c0102

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinNumSlider.h, строка 43 · function

```
SGraphPinNumSlider::GetDefaultValueWidget::__anoncaaddd3c0102(const FName& Key)
```

Лямбда AST · строки 43–45

```
42 Захват лямбды — [&]
44 Возвращает (PinProperty) ? PinProperty->GetMetaData(Key) : FString()
```

<a id="sym-1039865"></a>

## SGraphPinNumSlider::OnValueChanged

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinNumSlider.h, строка 81 · function

```
void SGraphPinNumSlider::OnValueChanged(NumericType NewValue)
```

AST · строки 81–85

```
83 Записывает в SliderValue значение NewValue
84 Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, *LexToSanitizedString(NewValue), false)
```

<a id="sym-1039866"></a>

## SGraphPinNumSlider::OnValueCommitted

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinNumSlider.h, строка 87 · function

```
void SGraphPinNumSlider::OnValueCommitted(NumericType NewValue,ETextCommit::Type CommitInfo)
```

AST · строки 87–101

```
89 Если (GraphPinObj->IsPendingKill())
91   Завершает вызов без значения
94 Если (LastSliderCommittedValue != NewValue)
96   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("GraphEditor", "ChangeNumberPinValue", "Change Number Pin Value"));
97   Вызывает GraphPinObj->Modify()
98   Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, *LexToSanitizedString(NewValue))
99   Записывает в LastSliderCommittedValue значение NewValue
```

<a id="sym-1039867"></a>

## SGraphPinNumSlider::OnBeginSliderMovement

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinNumSlider.h, строка 106 · function

```
void SGraphPinNumSlider::OnBeginSliderMovement()
```

AST · строки 106–113

```
108 Вызывает GEditor->BeginTransaction(NSLOCTEXT("GraphEditor", "ChangeNumberPinValueSlider", "Change Number Pin Value slider"))
109 Вызывает GraphPinObj->Modify()
111 Записывает в SliderValue значение LastSliderCommittedValue = GetNumericValue().GetValue()
112 Записывает в bIsUsingSlider значение true
```

<a id="sym-1039868"></a>

## SGraphPinNumSlider::OnEndSliderMovement

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinNumSlider.h, строка 118 · function

```
void SGraphPinNumSlider::OnEndSliderMovement(NumericType NewValue)
```

AST · строки 118–122

```
120 Записывает в bIsUsingSlider значение false
121 Вызывает GEditor->EndTransaction()
```

<a id="sym-1039869"></a>

## SGraphPinNumSlider::GetNumericValue

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinNumSlider.h, строка 124 · function

```
TOptional<NumericType> SGraphPinNumSlider::GetNumericValue() const
```

AST · строки 124–129

```
126 Объявляет — NumericType Num = NumericType();
127 Вызывает LexFromString(Num, *GraphPinObj->GetDefaultAsString())
128 Возвращает bIsUsingSlider ? SliderValue : Num
```

<a id="sym-1039870"></a>

## SGraphPinNumSlider::GetDefaultValueVisibility

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinNumSlider.h, строка 131 · function

```
EVisibility SGraphPinNumSlider::GetDefaultValueVisibility() const
```

AST · строки 131–162

```
134 Если (bOnlyShowDefaultValue)
136   Возвращает EVisibility::Visible
140 Объявляет — UEdGraphPin* GraphPin = GetPinObj();
141 Объявляет — const UEdGraphSchema* Schema = (GraphPin && !GraphPin->IsPendingKill()) ? GraphPin->GetSchema() : nullptr;
142 Если (Schema == nullptr || Schema->ShouldHidePinDefaultValue(GraphPin))
144   Возвращает EVisibility::Collapsed
147 Если (GraphPin->bNotConnectable && !GraphPin->bOrphanedPin)
150   Возвращает EVisibility::Visible
153 Если (GraphPin->Direction == EGPD_Output)
156   Возвращает EVisibility::Collapsed
158 Иначе
160   Возвращает IsConnected() && !bShouldShowDisabledWhenConnected ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1039871"></a>

## SGraphPinObject::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinObject.h, строка 28 · function

```
SGraphPinObject::SLATE_BEGIN_ARGS(SGraphPinObject)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1039872"></a>

## SGraphPinObject::SLATE_END_ARGS

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinObject.h, строка 29 · prototype

```
SGraphPinObject::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1039873"></a>

## SGraphPinObject::GetDefaultValueWidget

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinObject.h, строка 35 · prototype

```
UE_API TSharedRef<SWidget> SGraphPinObject::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038661)

Комментарий исходника

```
~ Begin SGraphPin Interface
```

<a id="sym-1039874"></a>

## SGraphPinObject::DoesWidgetHandleSettingEditingEnabled

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinObject.h, строка 36 · function

```
bool SGraphPinObject::DoesWidgetHandleSettingEditingEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-1039875"></a>

## SGraphPinObject::GetOnUseButtonDelegate

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinObject.h, строка 40 · prototype

```
UE_API FOnClicked SGraphPinObject::GetOnUseButtonDelegate()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038662)

Комментарий исходника

```
Delegate to be called when the use current selected item in asset browser button is clicked
```

<a id="sym-1039876"></a>

## SGraphPinObject::GetOnBrowseButtonDelegate

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinObject.h, строка 42 · prototype

```
UE_API FOnClicked SGraphPinObject::GetOnBrowseButtonDelegate()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038663)

Комментарий исходника

```
Delegate to be called when the browse for item button is clicked
```

<a id="sym-1039877"></a>

## SGraphPinObject::OnClickUse

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinObject.h, строка 45 · prototype

```
UE_API FReply SGraphPinObject::OnClickUse()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038666)

Комментарий исходника

```
Clicked Use button
```

<a id="sym-1039878"></a>

## SGraphPinObject::OnClickBrowse

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinObject.h, строка 47 · prototype

```
UE_API FReply SGraphPinObject::OnClickBrowse()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038667)

Комментарий исходника

```
Clicked Browse button
```

<a id="sym-1039879"></a>

## SGraphPinObject::GetObjectToolTip

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinObject.h, строка 49 · prototype

```
UE_API FText SGraphPinObject::GetObjectToolTip() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038664)

Комментарий исходника

```
Get text tooltip for object
```

<a id="sym-1039880"></a>

## SGraphPinObject::GetObjectToolTipAsString

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinObject.h, строка 51 · prototype

```
UE_API FString SGraphPinObject::GetObjectToolTipAsString() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038665)

Комментарий исходника

```
Get text tooltip for object
```

<a id="sym-1039881"></a>

## SGraphPinObject::GetValue

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinObject.h, строка 53 · prototype

```
UE_API FText SGraphPinObject::GetValue() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038672)

Комментарий исходника

```
Get string value for object
```

<a id="sym-1039882"></a>

## SGraphPinObject::GetObjectName

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinObject.h, строка 55 · prototype

```
UE_API FText SGraphPinObject::GetObjectName() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038673)

Комментарий исходника

```
Get name of the object
```

<a id="sym-1039883"></a>

## SGraphPinObject::GetDefaultComboText

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinObject.h, строка 57 · prototype

```
UE_API FText SGraphPinObject::GetDefaultComboText() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038674)

Комментарий исходника

```
Get default text for the picker combo
```

<a id="sym-1039884"></a>

## SGraphPinObject::AllowSelfPinWidget

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinObject.h, строка 59 · function

```
bool SGraphPinObject::AllowSelfPinWidget() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–59

```
59 Возвращает true
```

<a id="sym-1039885"></a>

## SGraphPinObject::ShouldDisplayAsSelfPin

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinObject.h, строка 61 · prototype

```
UE_API bool SGraphPinObject::ShouldDisplayAsSelfPin() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038671)

Комментарий исходника

```
True if this specific pin should be treated as a self pin
```

<a id="sym-1039886"></a>

## SGraphPinObject::GenerateAssetPicker

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinObject.h, строка 63 · prototype

```
UE_API TSharedRef<SWidget> SGraphPinObject::GenerateAssetPicker()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038668)

Комментарий исходника

```
Generate asset picker window
```

<a id="sym-1039887"></a>

## SGraphPinObject::OnAssetSelectedFromPicker

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinObject.h, строка 65 · prototype

```
UE_API void SGraphPinObject::OnAssetSelectedFromPicker(const struct FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038669)

Комментарий исходника

```
Called to validate selection from picker window
```

<a id="sym-1039888"></a>

## SGraphPinObject::OnAssetEnterPressedInPicker

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinObject.h, строка 67 · prototype

```
UE_API void SGraphPinObject::OnAssetEnterPressedInPicker(const TArray<FAssetData> & InSelectedAssets)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038670)

Комментарий исходника

```
Called when enter is pressed when items are selected in the picker window
```

<a id="sym-1039889"></a>

## SGraphPinObject::OnGetComboTextValue

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinObject.h, строка 70 · prototype

```
UE_API FText SGraphPinObject::OnGetComboTextValue() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038675)

Комментарий исходника

```
Used to update the combo button text
```

<a id="sym-1039890"></a>

## SGraphPinObject::OnGetComboForeground

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinObject.h, строка 72 · prototype

```
UE_API FSlateColor SGraphPinObject::OnGetComboForeground() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038676)

Комментарий исходника

```
Combo Button Color and Opacity delegate
```

<a id="sym-1039891"></a>

## SGraphPinObject::OnGetWidgetForeground

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinObject.h, строка 74 · prototype

```
UE_API FSlateColor SGraphPinObject::OnGetWidgetForeground() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038677)

Комментарий исходника

```
Button Color and Opacity delegate
```

<a id="sym-1039892"></a>

## SGraphPinObject::OnGetWidgetBackground

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinObject.h, строка 76 · prototype

```
UE_API FSlateColor SGraphPinObject::OnGetWidgetBackground() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038678)

Комментарий исходника

```
Button Color and Opacity delegate
```

<a id="sym-1039893"></a>

## SGraphPinObject::GetAssetData

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinObject.h, строка 79 · prototype

```
UE_API const FAssetData & SGraphPinObject::GetAssetData(bool bRuntimePath) const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038679)

Комментарий исходника

```
Returns asset data of currently selected object, if bRuntimePath is true this will include _C for blueprint classes, for false it will point to UBlueprint instead
```

<a id="sym-1039894"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinString.h, строка 21 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–21

```
21 Возвращает true
```

<a id="sym-1039895"></a>

## SGraphPinString::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinString.h, строка 27 · function

```
SGraphPinString::SLATE_BEGIN_ARGS(SGraphPinString)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1039896"></a>

## SGraphPinString::SLATE_END_ARGS

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinString.h, строка 28 · prototype

```
SGraphPinString::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1039897"></a>

## SGraphPinString::GetDefaultValueWidget

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinString.h, строка 34 · prototype

```
UE_API TSharedRef<SWidget> SGraphPinString::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038681)

Комментарий исходника

```
~ Begin SGraphPin Interface
```

<a id="sym-1039898"></a>

## SGraphPinString::GetTypeInValue

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinString.h, строка 37 · prototype

```
UE_API FText SGraphPinString::GetTypeInValue() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038682)

<a id="sym-1039899"></a>

## SGraphPinString::SetTypeInValue

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinString.h, строка 38 · prototype

```
UE_API void SGraphPinString::SetTypeInValue(const FText & NewTypeInValue,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038683)

<a id="sym-1039900"></a>

## SGraphPinString::GetDefaultValueIsReadOnly

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinString.h, строка 41 · prototype

```
UE_API bool SGraphPinString::GetDefaultValueIsReadOnly() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038684)

Комментарий исходника

```
@return True if the pin default value field is read-only
```

<a id="sym-1039901"></a>

## SGraphPinString::GenerateComboBoxEntry

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinString.h, строка 44 · prototype

```
UE_API TSharedRef<SWidget> SGraphPinString::GenerateComboBoxEntry(TSharedPtr<FString> Value)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038685)

<a id="sym-1039902"></a>

## SGraphPinString::HandleComboBoxSelectionChanged

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinString.h, строка 45 · prototype

```
UE_API void SGraphPinString::HandleComboBoxSelectionChanged(TSharedPtr<FString> Value,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038686)

<a id="sym-1039903"></a>

## SGraphPinString::TryBuildComboBoxWidget

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinString.h, строка 46 · prototype

```
UE_API TSharedPtr<SWidget> SGraphPinString::TryBuildComboBoxWidget()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038687)

<a id="sym-1039904"></a>

## FPinStructEditWrapper::~FPinStructEditWrapper

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinStructInstance.h, строка 38 · prototype

```
FPinStructEditWrapper::~FPinStructEditWrapper()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1039905"></a>

## FPinStructEditWrapper::GetPreviewDescription

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinStructInstance.h, строка 41 · function

```
FText FPinStructEditWrapper::GetPreviewDescription() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает FText()
```

<a id="sym-1039906"></a>

## FPinStructEditWrapper::GetDataScriptStruct

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinStructInstance.h, строка 44 · function

```
const UScriptStruct * FPinStructEditWrapper::GetDataScriptStruct() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 44–44

```
44 Возвращает nullptr
```

<a id="sym-1039907"></a>

## FPinStructEditWrapper::GetDataMemory

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinStructInstance.h, строка 47 · function

```
uint8 * FPinStructEditWrapper::GetDataMemory()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 47–47

```
47 Возвращает nullptr
```

<a id="sym-1039908"></a>

## SGraphPinStructInstance::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinStructInstance.h, строка 77 · function

```
SGraphPinStructInstance::SLATE_BEGIN_ARGS(SGraphPinStructInstance)
```

AST · строки 77–79

```
78 Инициализирует — : _StructEditWrapper(nullptr)
79 Пустое тело функции.
```

<a id="sym-1039909"></a>

## SGraphPinStructInstance::SLATE_ARGUMENT

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinStructInstance.h, строка 80 · prototype

```
SGraphPinStructInstance::SLATE_ARGUMENT(const UScriptStruct *,StructEditWrapper)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1039910"></a>

## SGraphPinStructInstance::GetDefaultValueWidget

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinStructInstance.h, строка 88 · prototype

```
UE_API TSharedRef<SWidget> SGraphPinStructInstance::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038709)

Комментарий исходника

```
~ Begin SGraphPin Interface
```

<a id="sym-1039911"></a>

## SGraphPinStructInstance::ParseDefaultValueData

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinStructInstance.h, строка 92 · prototype

```
UE_API void SGraphPinStructInstance::ParseDefaultValueData()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038706)

Комментарий исходника

```
Parses the struct ata from the pin to fill in the struct instance
```

<a id="sym-1039912"></a>

## SGraphPinStructInstance::SaveDefaultValueData

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinStructInstance.h, строка 95 · prototype

```
UE_API void SGraphPinStructInstance::SaveDefaultValueData()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038707)

Комментарий исходника

```
Call to push changes from edit instance to pin
```

<a id="sym-1039913"></a>

## SGraphPinStructInstance::RefreshCachedData

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinStructInstance.h, строка 98 · prototype

```
UE_API void SGraphPinStructInstance::RefreshCachedData()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038708)

Комментарий исходника

```
Refreshes cached description and edit data after an edit change
```

<a id="sym-1039914"></a>

## SGraphPinStructInstance::GetEditContent

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinStructInstance.h, строка 101 · prototype

```
UE_API TSharedRef<SWidget> SGraphPinStructInstance::GetEditContent()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038710)

Комментарий исходника

```
Creates widget used to edit the struct instance
```

<a id="sym-1039915"></a>

## SGraphPinStructInstance::GetDescriptionContent

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinStructInstance.h, строка 104 · prototype

```
UE_API TSharedRef<SWidget> SGraphPinStructInstance::GetDescriptionContent()
```

[Разбор связанной реализации](symbols-1039.md#sym-1038711)

Комментарий исходника

```
Creates widget for displaying preview on the pin
```

<a id="sym-1039916"></a>

## SGraphPinStructInstance::GetCachedDescriptionText

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinStructInstance.h, строка 107 · prototype

```
UE_API FText SGraphPinStructInstance::GetCachedDescriptionText() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038712)

Комментарий исходника

```
Slate accessor to shows cached description value
```

<a id="sym-1039917"></a>

## SGraphPinStructInstance::GetEditWrapper

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinStructInstance.h, строка 110 · prototype

```
UE_API FPinStructEditWrapper * SGraphPinStructInstance::GetEditWrapper() const
```

[Разбор связанной реализации](symbols-1039.md#sym-1038713)

Комментарий исходника

```
Returns the base instance inside EditStruct, if null this is assumed to be a subclass that overrides other functions
```

<a id="sym-1039918"></a>

## SGraphPinStructInstance::PropertyValueChanged

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinStructInstance.h, строка 113 · prototype

```
UE_API void SGraphPinStructInstance::PropertyValueChanged(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1039.md#sym-1038714)

Комментарий исходника

```
Called when struct is modified by the details view
```

<a id="sym-1039919"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector.h, строка 24 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-1039920"></a>

## SGraphPinVector::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector.h, строка 31 · function

```
SGraphPinVector::SLATE_BEGIN_ARGS(SGraphPinVector)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-1039921"></a>

## SGraphPinVector::SLATE_END_ARGS

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector.h, строка 32 · function

```
SGraphPinVector::SLATE_END_ARGS()
```

Границы Ctags · строки 32–37

```
36 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-1039922"></a>

## SGraphPinVector::GetDefaultValueWidget

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector.h, строка 46 · function

```
TSharedRef<SWidget> SGraphPinVector::GetDefaultValueWidget()
```

AST · строки 46–60

```
48 Объявляет — UScriptStruct* RotatorStruct = TBaseStructure<FRotator>::Get();
49 Записывает в bIsRotator значение (GraphPinObj->PinType.PinSubCategoryObject == RotatorStruct) ? true : false
51 Возвращает SNew( SVectorTextBox<NumericType>, bIsRotator ) .VisibleText_0(this, &SGraphPinVector::GetCurrentValue_0) .VisibleText_1(this, &SGraphPinVector::GetCurrentValue_1) .VisibleText_2(this, &SGraphPinVector::GetCurrentValue_2) .Visibility( this, &SGraphPin::GetDefaultValueVisibility) .IsEnabled(this, &SGraphPin::GetDefaultValueIsEditable) .OnNumericCommitted_Box_0(this, &SGraphPinVector::OnChangedValueTextBox_0) .OnNumericCommitted_Box_1(this, &SGraphPinVector::OnChangedValueTextBox_1) .OnNumericCommitted_Box_2(this, &SGraphPinVector::OnChangedValueTextBox_2)
```

<a id="sym-1039923"></a>

## SGraphPinVector::GetCurrentValue_0

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector.h, строка 81 · function

```
FString SGraphPinVector::GetCurrentValue_0() const
```

Возвращает результат GetValue с аргументами bIsRotator ? TextBox_2 : TextBox_0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–85

```
84 Возвращает GetValue(bIsRotator ? TextBox_2 : TextBox_0)
```

<a id="sym-1039924"></a>

## SGraphPinVector::GetCurrentValue_1

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector.h, строка 92 · function

```
FString SGraphPinVector::GetCurrentValue_1() const
```

Возвращает результат GetValue с аргументами bIsRotator ? TextBox_0 : TextBox_1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–96

```
95 Возвращает GetValue(bIsRotator ? TextBox_0 : TextBox_1)
```

<a id="sym-1039925"></a>

## SGraphPinVector::GetCurrentValue_2

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector.h, строка 103 · function

```
FString SGraphPinVector::GetCurrentValue_2() const
```

Возвращает результат GetValue с аргументами bIsRotator ? TextBox_1 : TextBox_2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–107

```
106 Возвращает GetValue(bIsRotator ? TextBox_1 : TextBox_2)
```

<a id="sym-1039926"></a>

## SGraphPinVector::GetComponentArray

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector.h, строка 115 · function

```
TArray<FString> SGraphPinVector::GetComponentArray() const
```

AST · строки 115–126

```
117 Объявляет — TArray<FString> VecComponentStrings;
119 Объявляет — FString DefaultString = GraphPinObj->GetDefaultAsString();
121 Вызывает DefaultString.TrimStartInline()
122 Вызывает DefaultString.TrimEndInline()
123 Вызывает DefaultString.ParseIntoArray(VecComponentStrings, TEXT(","), true)
125 Возвращает VecComponentStrings
```

<a id="sym-1039927"></a>

## SGraphPinVector::GetValue

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector.h, строка 135 · function

```
FString SGraphPinVector::GetValue(ETextBoxIndex Index) const
```

AST · строки 135–147

```
137 Объявляет — const TArray<FString> VecComponentStrings = GetComponentArray();
139 Если (Index < VecComponentStrings.Num())
141   Возвращает VecComponentStrings[Index]
143 Иначе
145   Возвращает FString(TEXT("0"))
```

<a id="sym-1039928"></a>

## SGraphPinVector::OnChangedValueTextBox_0

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector.h, строка 154 · function

```
void SGraphPinVector::OnChangedValueTextBox_0(NumericType NewValue,ETextCommit::Type CommitInfo)
```

AST · строки 154–158

```
156 Объявляет — const EAxis::Type Axis = bIsRotator ? /* update roll */ EAxis::Z : EAxis::X;
157 Вызывает SetNewValueHelper(Axis, NewValue)
```

<a id="sym-1039929"></a>

## SGraphPinVector::OnChangedValueTextBox_1

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector.h, строка 165 · function

```
void SGraphPinVector::OnChangedValueTextBox_1(NumericType NewValue,ETextCommit::Type CommitInfo)
```

AST · строки 165–169

```
167 Объявляет — const EAxis::Type Axis = bIsRotator ? /* update pitch */ EAxis::X : EAxis::Y;
168 Вызывает SetNewValueHelper(Axis, NewValue)
```

<a id="sym-1039930"></a>

## SGraphPinVector::OnChangedValueTextBox_2

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector.h, строка 176 · function

```
void SGraphPinVector::OnChangedValueTextBox_2(NumericType NewValue,ETextCommit::Type CommitInfo)
```

AST · строки 176–180

```
178 Объявляет — const EAxis::Type Axis = bIsRotator ? /* update yaw */ EAxis::Y : EAxis::Z;
179 Вызывает SetNewValueHelper(Axis, NewValue)
```

<a id="sym-1039931"></a>

## SGraphPinVector::SetNewValueHelper

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector.h, строка 182 · function

```
void SGraphPinVector::SetNewValueHelper(EAxis::Type Axis,NumericType NewValue)
```

AST · строки 182–207

```
184 Если (GraphPinObj->IsPendingKill())
186   Завершает вызов без значения
189 Объявляет — FVectorType NewVector = ConvertDefaultValueStringToVector();
190 Объявляет — const NumericType OldValue = NewVector.GetComponentForAxis(Axis);
192 Если (OldValue == NewValue)
194   Завершает вызов без значения
197 Вызывает NewVector.SetComponentForAxis(Axis, NewValue)
199 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("GraphEditor", "ChangeVectorPinValue", "Change Vector Pin Value"));
200 Вызывает GraphPinObj->Modify()
203 Объявляет — FString DefaultValue = FString::Format(TEXT("{0},{1},{2}"), { NewVector.X, NewVector.Y, NewVector.Z });
206 Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, DefaultValue)
```

<a id="sym-1039932"></a>

## SGraphPinVector::ConvertDefaultValueStringToVector

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector.h, строка 214 · function

```
FVectorType SGraphPinVector::ConvertDefaultValueStringToVector() const
```

AST · строки 214–231

```
216 Объявляет — const TArray<FString> VecComponentStrings = GetComponentArray();
219 Объявляет — FVectorType Vec = FVectorType::ZeroVector;
220 Объявляет — TDefaultNumericTypeInterface<NumericType> NumericTypeInterface{};
223 Если (VecComponentStrings.Num() == 3)
225   Записывает в Vec.X значение NumericTypeInterface.FromString(VecComponentStrings[0], 0).Get(0)
226   Записывает в Vec.Y значение NumericTypeInterface.FromString(VecComponentStrings[1], 0).Get(0)
227   Записывает в Vec.Z значение NumericTypeInterface.FromString(VecComponentStrings[2], 0).Get(0)
230 Возвращает Vec
```

<a id="sym-1039933"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector2D.h, строка 25 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-1039934"></a>

## SGraphPinVector2D::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector2D.h, строка 33 · function

```
SGraphPinVector2D::SLATE_BEGIN_ARGS(SGraphPinVector2D)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1039935"></a>

## SGraphPinVector2D::SLATE_END_ARGS

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector2D.h, строка 34 · function

```
SGraphPinVector2D::SLATE_END_ARGS()
```

Границы Ctags · строки 34–39

```
38 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-1039936"></a>

## SGraphPinVector2D::GetDefaultValueWidget

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector2D.h, строка 48 · function

```
TSharedRef<SWidget> SGraphPinVector2D::GetDefaultValueWidget()
```

AST · строки 48–58

```
51 Возвращает SNew(SVector2DTextBox<NumericType>) .VisibleText_X(this, &SGraphPinVector2D::GetCurrentValue_X) .VisibleText_Y(this, &SGraphPinVector2D::GetCurrentValue_Y) .Visibility(this, &SGraphPin::GetDefaultValueVisibility) .IsEnabled(this, &SGraphPin::GetDefaultValueIsEditable) .OnNumericCommitted_Box_X(this, &SGraphPinVector2D::OnChangedValueTextBox_X) .OnNumericCommitted_Box_Y(this, &SGraphPinVector2D::OnChangedValueTextBox_Y)
```

<a id="sym-1039937"></a>

## SGraphPinVector2D::GetCurrentValue_X

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector2D.h, строка 74 · function

```
FString SGraphPinVector2D::GetCurrentValue_X() const
```

AST · строки 74–77

```
76 Возвращает FString::Printf(TEXT("%f"), GetValue().X)
```

<a id="sym-1039938"></a>

## SGraphPinVector2D::GetCurrentValue_Y

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector2D.h, строка 84 · function

```
FString SGraphPinVector2D::GetCurrentValue_Y() const
```

AST · строки 84–87

```
86 Возвращает FString::Printf(TEXT("%f"), GetValue().Y)
```

<a id="sym-1039939"></a>

## SGraphPinVector2D::GetValue

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector2D.h, строка 96 · function

```
FVector2D SGraphPinVector2D::GetValue() const
```

AST · строки 96–104

```
98 Объявляет — const FString& DefaultString = GraphPinObj->GetDefaultAsString();
100 Объявляет — FVector2D Value;
101 Вызывает Value.InitFromString(DefaultString)
103 Возвращает Value
```

<a id="sym-1039940"></a>

## SGraphPinVector2D::MakeVector2DString

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector2D.h, строка 106 · function

```
FString SGraphPinVector2D::MakeVector2DString(NumericType X,NumericType Y)
```

AST · строки 106–109

```
108 Возвращает FString::Format(TEXT("(X={0},Y={1})"), { X, Y })
```

<a id="sym-1039941"></a>

## SGraphPinVector2D::OnChangedValueTextBox_X

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector2D.h, строка 116 · function

```
void SGraphPinVector2D::OnChangedValueTextBox_X(NumericType NewValue,ETextCommit::Type CommitInfo)
```

AST · строки 116–132

```
118 Если (GraphPinObj->IsPendingKill())
120   Завершает вызов без значения
123 Объявляет — const FVector2D OldValue = GetValue();
124 Если (NewValue != OldValue.X)
126   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("GraphEditor", "ChangeVectorPinValue", "Change Vector Pin Value"));
127   Вызывает GraphPinObj->Modify()
129   Объявляет — const FString Vector2DString = MakeVector2DString(NewValue, OldValue.Y);
130   Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, Vector2DString)
```

<a id="sym-1039942"></a>

## SGraphPinVector2D::OnChangedValueTextBox_Y

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector2D.h, строка 139 · function

```
void SGraphPinVector2D::OnChangedValueTextBox_Y(NumericType NewValue,ETextCommit::Type CommitInfo)
```

AST · строки 139–155

```
141 Если (GraphPinObj->IsPendingKill())
143   Завершает вызов без значения
146 Объявляет — const FVector2D OldValue = GetValue();
147 Если (NewValue != OldValue.Y)
149   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("GraphEditor", "ChangeVectorPinValue", "Change Vector Pin Value"));
150   Вызывает GraphPinObj->Modify()
152   Объявляет — const FString Vector2DString = MakeVector2DString(OldValue.X, NewValue);
153   Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, Vector2DString)
```

<a id="sym-1039943"></a>

## SGraphPinVector2DSlider::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector2DSlider.h, строка 26 · function

```
SGraphPinVector2DSlider::SLATE_BEGIN_ARGS(SGraphPinVector2DSlider)
```

AST · строки 26–27

```
27 Пустое тело функции.
```

<a id="sym-1039944"></a>

## SGraphPinVector2DSlider::SLATE_END_ARGS

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector2DSlider.h, строка 28 · function

```
SGraphPinVector2DSlider::SLATE_END_ARGS()
```

Границы Ctags · строки 28–35

```
32 Записывает в PinProperty значение InProperty
33 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-1039945"></a>

## SGraphPinVector2DSlider::GetDefaultValueWidget

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector2DSlider.h, строка 43 · function

```
TSharedRef<SWidget> SGraphPinVector2DSlider::GetDefaultValueWidget()
```

AST · строки 43–53

```
46 Возвращает SNew(SVector2DSlider<NumericType>, PinProperty) .VisibleText_X(this, &SGraphPinVector2DSlider::GetCurrentValue_X) .VisibleText_Y(this, &SGraphPinVector2DSlider::GetCurrentValue_Y) .Visibility(this, &SGraphPin::GetDefaultValueVisibility) .IsEnabled(this, &SGraphPin::GetDefaultValueIsEditable) .OnNumericCommitted_Box_X(this, &SGraphPinVector2DSlider::OnChangedValueTextBox_X) .OnNumericCommitted_Box_Y(this, &SGraphPinVector2DSlider::OnChangedValueTextBox_Y)
```

<a id="sym-1039946"></a>

## SGraphPinVector2DSlider::GetCurrentValue_X

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector2DSlider.h, строка 69 · function

```
FString SGraphPinVector2DSlider::GetCurrentValue_X() const
```

AST · строки 69–72

```
71 Возвращает FString::Printf(TEXT("%f"), GetValue().X)
```

<a id="sym-1039947"></a>

## SGraphPinVector2DSlider::GetCurrentValue_Y

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector2DSlider.h, строка 79 · function

```
FString SGraphPinVector2DSlider::GetCurrentValue_Y() const
```

AST · строки 79–82

```
81 Возвращает FString::Printf(TEXT("%f"), GetValue().Y)
```

<a id="sym-1039948"></a>

## SGraphPinVector2DSlider::GetValue

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector2DSlider.h, строка 91 · function

```
FVector2D SGraphPinVector2DSlider::GetValue() const
```

AST · строки 91–99

```
93 Объявляет — const FString& DefaultString = GraphPinObj->GetDefaultAsString();
95 Объявляет — FVector2D Value;
96 Вызывает Value.InitFromString(DefaultString)
98 Возвращает Value
```

<a id="sym-1039949"></a>

## SGraphPinVector2DSlider::MakeVector2DString

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector2DSlider.h, строка 101 · function

```
FString SGraphPinVector2DSlider::MakeVector2DString(NumericType X,NumericType Y)
```

AST · строки 101–104

```
103 Возвращает FString::Format(TEXT("(X={0},Y={1})"), { X, Y })
```

<a id="sym-1039950"></a>

## SGraphPinVector2DSlider::OnChangedValueTextBox_X

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector2DSlider.h, строка 111 · function

```
void SGraphPinVector2DSlider::OnChangedValueTextBox_X(NumericType NewValue,ETextCommit::Type CommitInfo)
```

AST · строки 111–127

```
113 Если (GraphPinObj->IsPendingKill())
115   Завершает вызов без значения
118 Объявляет — const FVector2D OldValue = GetValue();
119 Если (NewValue != OldValue.X)
121   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("GraphEditor", "ChangeVectorPinValue", "Change Vector Pin Value"));
122   Вызывает GraphPinObj->Modify()
124   Объявляет — const FString Vector2DString = MakeVector2DString(NewValue, OldValue.Y);
125   Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, Vector2DString)
```

<a id="sym-1039951"></a>

## SGraphPinVector2DSlider::OnChangedValueTextBox_Y

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector2DSlider.h, строка 134 · function

```
void SGraphPinVector2DSlider::OnChangedValueTextBox_Y(NumericType NewValue,ETextCommit::Type CommitInfo)
```

AST · строки 134–150

```
136 Если (GraphPinObj->IsPendingKill())
138   Завершает вызов без значения
141 Объявляет — const FVector2D OldValue = GetValue();
142 Если (NewValue != OldValue.Y)
144   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("GraphEditor", "ChangeVectorPinValue", "Change Vector Pin Value"));
145   Вызывает GraphPinObj->Modify()
147   Объявляет — const FString Vector2DString = MakeVector2DString(OldValue.X, NewValue);
148   Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, Vector2DString)
```

<a id="sym-1039952"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector4.h, строка 26 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-1039953"></a>

## SGraphPinVector4::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector4.h, строка 34 · function

```
SGraphPinVector4::SLATE_BEGIN_ARGS(SGraphPinVector4)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1039954"></a>

## SGraphPinVector4::SLATE_END_ARGS

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector4.h, строка 35 · function

```
SGraphPinVector4::SLATE_END_ARGS()
```

Границы Ctags · строки 35–40

```
39 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-1039955"></a>

## SGraphPinVector4::GetDefaultValueWidget

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector4.h, строка 49 · function

```
TSharedRef<SWidget> SGraphPinVector4::GetDefaultValueWidget()
```

AST · строки 49–64

```
51 Объявляет — UScriptStruct* RotatorStruct = TBaseStructure<FRotator>::Get();
53 Возвращает SNew(SVector4TextBox<NumericType>) .VisibleText_0(this, &SGraphPinVector4::GetCurrentValue_0) .VisibleText_1(this, &SGraphPinVector4::GetCurrentValue_1) .VisibleText_2(this, &SGraphPinVector4::GetCurrentValue_2) .VisibleText_3(this, &SGraphPinVector4::GetCurrentValue_3) .Visibility(this, &SGraphPin::GetDefaultValueVisibility) .IsEnabled(this, &SGraphPin::GetDefaultValueIsEditable) .OnNumericCommitted_Box_0(this, &SGraphPinVector4::OnChangedValueTextBox_0) .OnNumericCommitted_Box_1(this, &SGraphPinVector4::OnChangedValueTextBox_1) .OnNumericCommitted_Box_2(this, &SGraphPinVector4::OnChangedValueTextBox_2) .OnNumericCommitted_Box_3(this, &SGraphPinVector4::OnChangedValueTextBox_3)
```

<a id="sym-1039956"></a>

## SGraphPinVector4::GetCurrentValue_0

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector4.h, строка 79 · function

```
FString SGraphPinVector4::GetCurrentValue_0() const
```

Возвращает результат GetValue с аргументами TextBox_0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–83

```
82 Возвращает GetValue(TextBox_0)
```

<a id="sym-1039957"></a>

## SGraphPinVector4::GetCurrentValue_1

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector4.h, строка 85 · function

```
FString SGraphPinVector4::GetCurrentValue_1() const
```

Возвращает результат GetValue с аргументами TextBox_1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–89

```
88 Возвращает GetValue(TextBox_1)
```

<a id="sym-1039958"></a>

## SGraphPinVector4::GetCurrentValue_2

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector4.h, строка 91 · function

```
FString SGraphPinVector4::GetCurrentValue_2() const
```

Возвращает результат GetValue с аргументами TextBox_2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–95

```
94 Возвращает GetValue(TextBox_2)
```

<a id="sym-1039959"></a>

## SGraphPinVector4::GetCurrentValue_3

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector4.h, строка 97 · function

```
FString SGraphPinVector4::GetCurrentValue_3() const
```

Возвращает результат GetValue с аргументами TextBox_3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–101

```
100 Возвращает GetValue(TextBox_3)
```

<a id="sym-1039960"></a>

## SGraphPinVector4::GetValue

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector4.h, строка 110 · function

```
FString SGraphPinVector4::GetValue(ETextBoxIndex Index) const
```

AST · строки 110–127

```
112 Объявляет — FString DefaultString = GraphPinObj->GetDefaultAsString();
113 Объявляет — TArray<FString> ResultString;
116 Вызывает DefaultString.TrimStartAndEndInline()
117 Вызывает DefaultString.ParseIntoArray(ResultString, TEXT(","), true)
119 Если (Index < ResultString.Num())
121   Возвращает ResultString[Index]
123 Иначе
125   Возвращает FString(TEXT("0"))
```

<a id="sym-1039961"></a>

## SGraphPinVector4::OnChangedValueTextBox_0

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector4.h, строка 134 · function

```
void SGraphPinVector4::OnChangedValueTextBox_0(NumericType NewValue,ETextCommit::Type CommitInfo)
```

AST · строки 134–150

```
136 Объявляет — const FString ValueStr = FString::Printf(TEXT("%f"), NewValue);
138 Объявляет — FString DefaultValue;
140 Записывает в DefaultValue значение ValueStr + FString(TEXT(",")) + GetValue(TextBox_1) + FString(TEXT(",")) + GetValue(TextBox_2) + FString(TEXT(",")) + GetValue(TextBox_3)
142 Если (GraphPinObj->GetDefaultAsString() != DefaultValue)
144   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("GraphEditor", "ChangeVector4PinValue", "Change Vector4 Pin Value"));
145   Вызывает GraphPinObj->Modify()
148   Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, DefaultValue)
```

<a id="sym-1039962"></a>

## SGraphPinVector4::OnChangedValueTextBox_1

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector4.h, строка 152 · function

```
void SGraphPinVector4::OnChangedValueTextBox_1(NumericType NewValue,ETextCommit::Type CommitInfo)
```

AST · строки 152–168

```
154 Объявляет — const FString ValueStr = FString::Printf(TEXT("%f"), NewValue);
156 Объявляет — FString DefaultValue;
158 Записывает в DefaultValue значение GetValue(TextBox_0) + FString(TEXT(",")) + ValueStr + FString(TEXT(",")) + GetValue(TextBox_2) + FString(TEXT(",")) + GetValue(TextBox_3)
160 Если (GraphPinObj->GetDefaultAsString() != DefaultValue)
162   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("GraphEditor", "ChangeVector4PinValue", "Change Vector4 Pin Value"));
163   Вызывает GraphPinObj->Modify()
166   Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, DefaultValue)
```

<a id="sym-1039963"></a>

## SGraphPinVector4::OnChangedValueTextBox_2

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector4.h, строка 170 · function

```
void SGraphPinVector4::OnChangedValueTextBox_2(NumericType NewValue,ETextCommit::Type CommitInfo)
```

AST · строки 170–186

```
172 Объявляет — const FString ValueStr = FString::Printf(TEXT("%f"), NewValue);
174 Объявляет — FString DefaultValue;
176 Записывает в DefaultValue значение GetValue(TextBox_0) + FString(TEXT(",")) + GetValue(TextBox_1) + FString(TEXT(",")) + ValueStr + FString(TEXT(",")) + GetValue(TextBox_3)
178 Если (GraphPinObj->GetDefaultAsString() != DefaultValue)
180   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("GraphEditor", "ChangeVector4PinValue", "Change Vector4 Pin Value"));
181   Вызывает GraphPinObj->Modify()
184   Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, DefaultValue)
```

<a id="sym-1039964"></a>

## SGraphPinVector4::OnChangedValueTextBox_3

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector4.h, строка 188 · function

```
void SGraphPinVector4::OnChangedValueTextBox_3(NumericType NewValue,ETextCommit::Type CommitInfo)
```

AST · строки 188–204

```
190 Объявляет — const FString ValueStr = FString::Printf(TEXT("%f"), NewValue);
192 Объявляет — FString DefaultValue;
194 Записывает в DefaultValue значение GetValue(TextBox_0) + FString(TEXT(",")) + GetValue(TextBox_1) + FString(TEXT(",")) + GetValue(TextBox_2) + FString(TEXT(",")) + ValueStr
196 Если (GraphPinObj->GetDefaultAsString() != DefaultValue)
198   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("GraphEditor", "ChangeVector4PinValue", "Change Vector4 Pin Value"));
199   Вызывает GraphPinObj->Modify()
202   Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, DefaultValue)
```

<a id="sym-1039965"></a>

## SGraphPinVector4Slider::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector4Slider.h, строка 23 · function

```
SGraphPinVector4Slider::SLATE_BEGIN_ARGS(SGraphPinVector4Slider)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1039966"></a>

## SGraphPinVector4Slider::SLATE_END_ARGS

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector4Slider.h, строка 24 · function

```
SGraphPinVector4Slider::SLATE_END_ARGS()
```

Границы Ctags · строки 24–30

```
28 Записывает в PinProperty значение InProperty
29 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-1039967"></a>

## SGraphPinVector4Slider::GetDefaultValueWidget

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector4Slider.h, строка 39 · function

```
TSharedRef<SWidget> SGraphPinVector4Slider::GetDefaultValueWidget()
```

AST · строки 39–54

```
41 Объявляет — UScriptStruct* RotatorStruct = TBaseStructure<FRotator>::Get();
43 Возвращает SNew(SVector4Slider<NumericType>, PinProperty) .VisibleText_0(this, &SGraphPinVector4Slider::GetCurrentValue_0) .VisibleText_1(this, &SGraphPinVector4Slider::GetCurrentValue_1) .VisibleText_2(this, &SGraphPinVector4Slider::GetCurrentValue_2) .VisibleText_3(this, &SGraphPinVector4Slider::GetCurrentValue_3) .Visibility(this, &SGraphPin::GetDefaultValueVisibility) .IsEnabled(this, &SGraphPin::GetDefaultValueIsEditable) .OnNumericCommitted_Box_0(this, &SGraphPinVector4Slider::OnChangedValueTextBox_0) .OnNumericCommitted_Box_1(this, &SGraphPinVector4Slider::OnChangedValueTextBox_1) .OnNumericCommitted_Box_2(this, &SGraphPinVector4Slider::OnChangedValueTextBox_2) .OnNumericCommitted_Box_3(this, &SGraphPinVector4Slider::OnChangedValueTextBox_3)
```

<a id="sym-1039968"></a>

## SGraphPinVector4Slider::GetCurrentValue_0

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector4Slider.h, строка 69 · function

```
FString SGraphPinVector4Slider::GetCurrentValue_0() const
```

Возвращает результат GetValue с аргументами TextBox_0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–73

```
72 Возвращает GetValue(TextBox_0)
```

<a id="sym-1039969"></a>

## SGraphPinVector4Slider::GetCurrentValue_1

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector4Slider.h, строка 75 · function

```
FString SGraphPinVector4Slider::GetCurrentValue_1() const
```

Возвращает результат GetValue с аргументами TextBox_1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–79

```
78 Возвращает GetValue(TextBox_1)
```

<a id="sym-1039970"></a>

## SGraphPinVector4Slider::GetCurrentValue_2

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector4Slider.h, строка 81 · function

```
FString SGraphPinVector4Slider::GetCurrentValue_2() const
```

Возвращает результат GetValue с аргументами TextBox_2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–85

```
84 Возвращает GetValue(TextBox_2)
```

<a id="sym-1039971"></a>

## SGraphPinVector4Slider::GetCurrentValue_3

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector4Slider.h, строка 87 · function

```
FString SGraphPinVector4Slider::GetCurrentValue_3() const
```

Возвращает результат GetValue с аргументами TextBox_3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–91

```
90 Возвращает GetValue(TextBox_3)
```

<a id="sym-1039972"></a>

## SGraphPinVector4Slider::GetValue

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector4Slider.h, строка 100 · function

```
FString SGraphPinVector4Slider::GetValue(ETextBoxIndex Index) const
```

AST · строки 100–117

```
102 Объявляет — FString DefaultString = GraphPinObj->GetDefaultAsString();
103 Объявляет — TArray<FString> ResultString;
106 Вызывает DefaultString.TrimStartAndEndInline()
107 Вызывает DefaultString.ParseIntoArray(ResultString, TEXT(","), true)
109 Если (Index < ResultString.Num())
111   Возвращает ResultString[Index]
113 Иначе
115   Возвращает FString(TEXT("0"))
```

<a id="sym-1039973"></a>

## SGraphPinVector4Slider::OnChangedValueTextBox_0

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector4Slider.h, строка 124 · function

```
void SGraphPinVector4Slider::OnChangedValueTextBox_0(NumericType NewValue,ETextCommit::Type CommitInfo)
```

AST · строки 124–140

```
126 Объявляет — const FString ValueStr = FString::Printf(TEXT("%f"), NewValue);
128 Объявляет — FString DefaultValue;
130 Записывает в DefaultValue значение ValueStr + FString(TEXT(",")) + GetValue(TextBox_1) + FString(TEXT(",")) + GetValue(TextBox_2) + FString(TEXT(",")) + GetValue(TextBox_3)
132 Если (GraphPinObj->GetDefaultAsString() != DefaultValue)
134   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("GraphEditor", "ChangeVector4PinValue", "Change Vector4 Pin Value"));
135   Вызывает GraphPinObj->Modify()
138   Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, DefaultValue)
```

<a id="sym-1039974"></a>

## SGraphPinVector4Slider::OnChangedValueTextBox_1

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector4Slider.h, строка 142 · function

```
void SGraphPinVector4Slider::OnChangedValueTextBox_1(NumericType NewValue,ETextCommit::Type CommitInfo)
```

AST · строки 142–158

```
144 Объявляет — const FString ValueStr = FString::Printf(TEXT("%f"), NewValue);
146 Объявляет — FString DefaultValue;
148 Записывает в DefaultValue значение GetValue(TextBox_0) + FString(TEXT(",")) + ValueStr + FString(TEXT(",")) + GetValue(TextBox_2) + FString(TEXT(",")) + GetValue(TextBox_3)
150 Если (GraphPinObj->GetDefaultAsString() != DefaultValue)
152   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("GraphEditor", "ChangeVector4PinValue", "Change Vector4 Pin Value"));
153   Вызывает GraphPinObj->Modify()
156   Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, DefaultValue)
```

<a id="sym-1039975"></a>

## SGraphPinVector4Slider::OnChangedValueTextBox_2

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector4Slider.h, строка 160 · function

```
void SGraphPinVector4Slider::OnChangedValueTextBox_2(NumericType NewValue,ETextCommit::Type CommitInfo)
```

AST · строки 160–176

```
162 Объявляет — const FString ValueStr = FString::Printf(TEXT("%f"), NewValue);
164 Объявляет — FString DefaultValue;
166 Записывает в DefaultValue значение GetValue(TextBox_0) + FString(TEXT(",")) + GetValue(TextBox_1) + FString(TEXT(",")) + ValueStr + FString(TEXT(",")) + GetValue(TextBox_3)
168 Если (GraphPinObj->GetDefaultAsString() != DefaultValue)
170   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("GraphEditor", "ChangeVector4PinValue", "Change Vector4 Pin Value"));
171   Вызывает GraphPinObj->Modify()
174   Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, DefaultValue)
```

<a id="sym-1039976"></a>

## SGraphPinVector4Slider::OnChangedValueTextBox_3

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVector4Slider.h, строка 178 · function

```
void SGraphPinVector4Slider::OnChangedValueTextBox_3(NumericType NewValue,ETextCommit::Type CommitInfo)
```

AST · строки 178–194

```
180 Объявляет — const FString ValueStr = FString::Printf(TEXT("%f"), NewValue);
182 Объявляет — FString DefaultValue;
184 Записывает в DefaultValue значение GetValue(TextBox_0) + FString(TEXT(",")) + GetValue(TextBox_1) + FString(TEXT(",")) + GetValue(TextBox_2) + FString(TEXT(",")) + ValueStr
186 Если (GraphPinObj->GetDefaultAsString() != DefaultValue)
188   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("GraphEditor", "ChangeVector4PinValue", "Change Vector4 Pin Value"));
189   Вызывает GraphPinObj->Modify()
192   Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, DefaultValue)
```

<a id="sym-1039977"></a>

## SGraphPinVectorSlider::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVectorSlider.h, строка 24 · function

```
SGraphPinVectorSlider::SLATE_BEGIN_ARGS(SGraphPinVectorSlider)
```

AST · строки 24–25

```
25 Пустое тело функции.
```

<a id="sym-1039978"></a>

## SGraphPinVectorSlider::SLATE_END_ARGS

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVectorSlider.h, строка 26 · function

```
SGraphPinVectorSlider::SLATE_END_ARGS()
```

Границы Ctags · строки 26–33

```
30 Записывает в PinProperty значение InProperty
31 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-1039979"></a>

## SGraphPinVectorSlider::GetDefaultValueWidget

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVectorSlider.h, строка 41 · function

```
TSharedRef<SWidget> SGraphPinVectorSlider::GetDefaultValueWidget()
```

AST · строки 41–56

```
43 Объявляет — UScriptStruct* RotatorStruct = TBaseStructure<FRotator>::Get();
44 Записывает в bIsRotator значение (GraphPinObj->PinType.PinSubCategoryObject == RotatorStruct)
47 Возвращает SNew(SVectorSlider<NumericType>, bIsRotator, PinProperty) .VisibleText_0(this, &SGraphPinVectorSlider::GetCurrentValue_0) .VisibleText_1(this, &SGraphPinVectorSlider::GetCurrentValue_1) .VisibleText_2(this, &SGraphPinVectorSlider::GetCurrentValue_2) .Visibility(this, &SGraphPin::GetDefaultValueVisibility) .IsEnabled(this, &SGraphPin::GetDefaultValueIsEditable) .OnNumericCommitted_Box_0(this, &SGraphPinVectorSlider::OnChangedValueTextBox_0) .OnNumericCommitted_Box_1(this, &SGraphPinVectorSlider::OnChangedValueTextBox_1) .OnNumericCommitted_Box_2(this, &SGraphPinVectorSlider::OnChangedValueTextBox_2)
```

<a id="sym-1039980"></a>

## SGraphPinVectorSlider::GetCurrentValue_0

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVectorSlider.h, строка 77 · function

```
FString SGraphPinVectorSlider::GetCurrentValue_0() const
```

Возвращает результат GetValue с аргументами bIsRotator ? TextBox_2 : TextBox_0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–81

```
80 Возвращает GetValue(bIsRotator ? TextBox_2 : TextBox_0)
```

<a id="sym-1039981"></a>

## SGraphPinVectorSlider::GetCurrentValue_1

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVectorSlider.h, строка 88 · function

```
FString SGraphPinVectorSlider::GetCurrentValue_1() const
```

Возвращает результат GetValue с аргументами bIsRotator ? TextBox_0 : TextBox_1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–92

```
91 Возвращает GetValue(bIsRotator ? TextBox_0 : TextBox_1)
```

<a id="sym-1039982"></a>

## SGraphPinVectorSlider::GetCurrentValue_2

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVectorSlider.h, строка 99 · function

```
FString SGraphPinVectorSlider::GetCurrentValue_2() const
```

Возвращает результат GetValue с аргументами bIsRotator ? TextBox_1 : TextBox_2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–103

```
102 Возвращает GetValue(bIsRotator ? TextBox_1 : TextBox_2)
```

<a id="sym-1039983"></a>

## SGraphPinVectorSlider::GetComponentArray

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVectorSlider.h, строка 111 · function

```
TArray<FString> SGraphPinVectorSlider::GetComponentArray() const
```

AST · строки 111–122

```
113 Объявляет — TArray<FString> VecComponentStrings;
115 Объявляет — FString DefaultString = GraphPinObj->GetDefaultAsString();
117 Вызывает DefaultString.TrimStartInline()
118 Вызывает DefaultString.TrimEndInline()
119 Вызывает DefaultString.ParseIntoArray(VecComponentStrings, TEXT(","), true)
121 Возвращает VecComponentStrings
```

<a id="sym-1039984"></a>

## SGraphPinVectorSlider::GetValue

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVectorSlider.h, строка 131 · function

```
FString SGraphPinVectorSlider::GetValue(ETextBoxIndex Index) const
```

AST · строки 131–143

```
133 Объявляет — const TArray<FString> VecComponentStrings = GetComponentArray();
135 Если (Index < VecComponentStrings.Num())
137   Возвращает VecComponentStrings[Index]
139 Иначе
141   Возвращает FString(TEXT("0"))
```

<a id="sym-1039985"></a>

## SGraphPinVectorSlider::OnChangedValueTextBox_0

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVectorSlider.h, строка 150 · function

```
void SGraphPinVectorSlider::OnChangedValueTextBox_0(NumericType NewValue,ETextCommit::Type CommitInfo)
```

AST · строки 150–154

```
152 Объявляет — const EAxis::Type Axis = bIsRotator ? /* update roll */ EAxis::Z : EAxis::X;
153 Вызывает SetNewValueHelper(Axis, NewValue)
```

<a id="sym-1039986"></a>

## SGraphPinVectorSlider::OnChangedValueTextBox_1

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVectorSlider.h, строка 161 · function

```
void SGraphPinVectorSlider::OnChangedValueTextBox_1(NumericType NewValue,ETextCommit::Type CommitInfo)
```

AST · строки 161–165

```
163 Объявляет — const EAxis::Type Axis = bIsRotator ? /* update pitch */ EAxis::X : EAxis::Y;
164 Вызывает SetNewValueHelper(Axis, NewValue)
```

<a id="sym-1039987"></a>

## SGraphPinVectorSlider::OnChangedValueTextBox_2

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVectorSlider.h, строка 172 · function

```
void SGraphPinVectorSlider::OnChangedValueTextBox_2(NumericType NewValue,ETextCommit::Type CommitInfo)
```

AST · строки 172–176

```
174 Объявляет — const EAxis::Type Axis = bIsRotator ? /* update yaw */ EAxis::Y : EAxis::Z;
175 Вызывает SetNewValueHelper(Axis, NewValue)
```

<a id="sym-1039988"></a>

## SGraphPinVectorSlider::SetNewValueHelper

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVectorSlider.h, строка 178 · function

```
void SGraphPinVectorSlider::SetNewValueHelper(EAxis::Type Axis,NumericType NewValue)
```

AST · строки 178–203

```
180 Если (GraphPinObj->IsPendingKill())
182   Завершает вызов без значения
185 Объявляет — FVectorType NewVector = ConvertDefaultValueStringToVector();
186 Объявляет — const NumericType OldValue = NewVector.GetComponentForAxis(Axis);
188 Если (OldValue == NewValue)
190   Завершает вызов без значения
193 Вызывает NewVector.SetComponentForAxis(Axis, NewValue)
195 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("GraphEditor", "ChangeVectorPinValue", "Change Vector Pin Value"));
196 Вызывает GraphPinObj->Modify()
199 Объявляет — FString DefaultValue = FString::Format(TEXT("{0},{1},{2}"), { NewVector.X, NewVector.Y, NewVector.Z });
202 Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, DefaultValue)
```

<a id="sym-1039989"></a>

## SGraphPinVectorSlider::ConvertDefaultValueStringToVector

Source/Editor/GraphEditor/Public/KismetPins/SGraphPinVectorSlider.h, строка 210 · function

```
FVectorType SGraphPinVectorSlider::ConvertDefaultValueStringToVector() const
```

AST · строки 210–227

```
212 Объявляет — const TArray<FString> VecComponentStrings = GetComponentArray();
215 Объявляет — FVectorType Vec = FVectorType::ZeroVector;
216 Объявляет — TDefaultNumericTypeInterface<NumericType> NumericTypeInterface{};
219 Если (VecComponentStrings.Num() == 3)
221   Записывает в Vec.X значение NumericTypeInterface.FromString(VecComponentStrings[0], 0).Get(0)
222   Записывает в Vec.Y значение NumericTypeInterface.FromString(VecComponentStrings[1], 0).Get(0)
223   Записывает в Vec.Z значение NumericTypeInterface.FromString(VecComponentStrings[2], 0).Get(0)
226 Возвращает Vec
```

<a id="sym-1039990"></a>

## SVector2DSlider::DECLARE_DELEGATE_TwoParams

Source/Editor/GraphEditor/Public/KismetPins/SVector2DSlider.h, строка 21 · prototype

```
SVector2DSlider::DECLARE_DELEGATE_TwoParams(FOnNumericValueCommitted,NumericType,ETextCommit::Type)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNumericValueCommitted,NumericType,ETextCommit::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1039991"></a>

## SVector2DSlider::SLATE_BEGIN_ARGS

Source/Editor/GraphEditor/Public/KismetPins/SVector2DSlider.h, строка 23 · function

```
SVector2DSlider::SLATE_BEGIN_ARGS(SVector2DSlider)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1039992"></a>

## SVector2DSlider::SLATE_ATTRIBUTE

Source/Editor/GraphEditor/Public/KismetPins/SVector2DSlider.h, строка 24 · function

```
SVector2DSlider::SLATE_ATTRIBUTE(FString,VisibleText_X)
```

Границы Ctags · строки 24–134

```
33 Записывает в PinProperty значение InProperty
34 Записывает в VisibleText_X значение InArgs._VisibleText_X
35 Записывает в VisibleText_Y значение InArgs._VisibleText_Y
36 Записывает в OnNumericCommitted_X значение InArgs._OnNumericCommitted_Box_X
37 Записывает в OnNumericCommitted_Y значение InArgs._OnNumericCommitted_Box_Y
39 Объявляет — const FLinearColor LabelClr = FLinearColor( 1.f, 1.f, 1.f, 0.4f );
41 Объявляет — const typename TNumericPropertyParams<NumericType>::FMetaDataGetter MetaDataGetter = TNumericPropertyParams<NumericType>::FMetaDataGetter::CreateLambda([&](const FName& Key) { return PinProperty->GetMetaData(Key); });
46 Объявляет — TNumericPropertyParams<NumericType> NumericPropertyParams(PinProperty, PinProperty ? MetaDataGetter : nullptr);
48 Объявляет — const bool bAllowSpin = !(PinProperty && PinProperty->GetBoolMetaData("NoSpinbox"));
50 Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth().Padding(2) .HAlign(HAlign_Fill) [ // Create Text box 0 SNew( SNumericEntryBox<NumericType> ) .LabelVAlign(VAlign_Center) .MaxFractionalDigits(3) .MinDesiredValueWidth(45.0f) .Label() [ SNew( STextBlock ) .Font( FAppStyle::GetFontStyle( "Graph.VectorEditableTextBox" ) ) .Text( LOCTEXT("VectorNodeXAxisValueLabel", "X") ) .ColorAndOpacity( LabelClr ) ] .MinValue(NumericPropertyParams.MinValue) .MaxValue(NumericPropertyParams.MaxValue) .MinSliderValue(NumericPropertyParams.MinSliderValue) .MaxSliderValue(NumericPropertyParams.MaxSliderValue) .SliderExponent(NumericPropertyParams.SliderExponent) .Delta(NumericPropertyParams.Delta) .Value( this, &SVector2DSlider::GetTypeInValue_X ) .LinearDeltaSensitivity(NumericPropertyParams.GetLinearDeltaSensitivityAttribute()) .AllowWheel(bAllowSpin) .WheelStep(NumericPropertyParams.WheelStep) .AllowSpin(bAllowSpin) .OnValueCommitted( InArgs._OnNumericCommitted_Box_X ) .OnValueChanged(this, &SVector2DSlider::OnValueChanged_X) .OnBeginSliderMovement(this, &SVector2DSlider::OnBeginSliderMovement_X) .OnEndSliderMovement(this, &SVector2DSlider::OnEndSliderMovement_X) .Font( FAppStyle::GetFontStyle( "Graph.VectorEditableTextBox" ) ) .UndeterminedString( LOCTEXT("MultipleValues", "Multiple Values") ) .ToolTipText(LOCTEXT("VectorNodeXAxisValueLabel_ToolTip", "X value") ) .EditableTextBoxStyle( &FAppStyle::GetWidgetStyle<FEditableTextBoxStyle>( "Graph.VectorEditableTextBox" )) .BorderForegroundColor( FLinearColor::White ) .BorderBackgroundColor( FLinearColor::White ) ] +SHorizontalBox::Slot() .AutoWidth().Padding(2) .HAlign(HAlign_Fill) [ // Create Text box 1 SNew( SNumericEntryBox<NumericType> ) .LabelVAlign(VAlign_Center) .MaxFractionalDigits(3) .MinDesiredValueWidth(45.0f) .Label() [ SNew( STextBlock ) .Font( FAppStyle::GetFontStyle( "Graph.VectorEditableTextBox" ) ) .Text( LOCTEXT("VectorNodeYAxisValueLabel", "Y") ) .ColorAndOpacity( LabelClr ) ] .MinValue(NumericPropertyParams.MinValue) .MaxValue(NumericPropertyParams.MaxValue) .MinSliderValue(NumericPropertyParams.MinSliderValue) .MaxSliderValue(NumericPropertyParams.MaxSliderValue) .SliderExponent(NumericPropertyParams.SliderExponent) .Delta(NumericPropertyParams.Delta) .Value( this, &SVector2DSlider::GetTypeInValue_Y ) .LinearDeltaSensitivity(NumericPropertyParams.GetLinearDeltaSensitivityAttribute()) .AllowWheel(bAllowSpin) .WheelStep(NumericPropertyParams.WheelStep) .AllowSpin(bAllowSpin) .OnValueCommitted( InArgs._OnNumericCommitted_Box_Y ) .OnValueChanged(this, &SVector2DSlider::OnValueChanged_Y) .OnBeginSliderMovement(this, &SVector2DSlider::OnBeginSliderMovement_Y) .OnEndSliderMovement(this, &SVector2DSlider::OnEndSliderMovement_Y) .Font( FAppStyle::GetFontStyle( "Graph.VectorEditableTextBox" ) ) .UndeterminedString( LOCTEXT("MultipleValues", "Multiple Values") ) .ToolTipText(LOCTEXT("VectorNodeYAxisValueLabel_ToolTip", "Y value")) .EditableTextBoxStyle( &FAppStyle::GetWidgetStyle<FEditableTextBoxStyle>( "Graph.VectorEditableTextBox" )) .BorderForegroundColor( FLinearColor::White ) .BorderBackgroundColor( FLinearColor::White ) ] ] ]
```

<a id="sym-1039993"></a>

## SVector2DSlider::SLATE_ATTRIBUTE::__anon0ef5897c0102

Source/Editor/GraphEditor/Public/KismetPins/SVector2DSlider.h, строка 42 · function

```
SVector2DSlider::SLATE_ATTRIBUTE::__anon0ef5897c0102(const FName& Key)
```

Лямбда AST · строки 42–44

```
41 Захват лямбды — [&]
43 Возвращает PinProperty->GetMetaData(Key)
```

<a id="sym-1039994"></a>

## SVector2DSlider::OnValueChanged_X

Source/Editor/GraphEditor/Public/KismetPins/SVector2DSlider.h, строка 141 · function

```
void SVector2DSlider::OnValueChanged_X(NumericType NewValue)
```

Выполняет присваивание SliderValue_X из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–144

```
143 Записывает в SliderValue_X значение NewValue
```

<a id="sym-1039995"></a>

## SVector2DSlider::OnValueChanged_Y

Source/Editor/GraphEditor/Public/KismetPins/SVector2DSlider.h, строка 149 · function

```
void SVector2DSlider::OnValueChanged_Y(NumericType NewValue)
```

Выполняет присваивание SliderValue_Y из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 149–152

```
151 Записывает в SliderValue_Y значение NewValue
```

<a id="sym-1039996"></a>

## SVector2DSlider::OnBeginSliderMovement_X

Source/Editor/GraphEditor/Public/KismetPins/SVector2DSlider.h, строка 157 · function

```
void SVector2DSlider::OnBeginSliderMovement_X()
```

AST · строки 157–161

```
159 Вызывает SyncValues()
160 Записывает в bIsUsingSlider значение true
```

<a id="sym-1039997"></a>

## SVector2DSlider::OnEndSliderMovement_X

Source/Editor/GraphEditor/Public/KismetPins/SVector2DSlider.h, строка 166 · function

```
void SVector2DSlider::OnEndSliderMovement_X(NumericType NewValue)
```

AST · строки 166–174

```
168 Записывает в bIsUsingSlider значение false
169 Если (LastSliderCommittedValue_X != NewValue)
171   Вызывает OnNumericCommitted_X.ExecuteIfBound(NewValue, ETextCommit::Default)
172   Записывает в LastSliderCommittedValue_X значение NewValue
```

<a id="sym-1039998"></a>

## SVector2DSlider::OnBeginSliderMovement_Y

Source/Editor/GraphEditor/Public/KismetPins/SVector2DSlider.h, строка 179 · function

```
void SVector2DSlider::OnBeginSliderMovement_Y()
```

AST · строки 179–183

```
181 Вызывает SyncValues()
182 Записывает в bIsUsingSlider значение true
```

<a id="sym-1039999"></a>

## SVector2DSlider::OnEndSliderMovement_Y

Source/Editor/GraphEditor/Public/KismetPins/SVector2DSlider.h, строка 188 · function

```
void SVector2DSlider::OnEndSliderMovement_Y(NumericType NewValue)
```

AST · строки 188–196

```
190 Записывает в bIsUsingSlider значение false
191 Если (LastSliderCommittedValue_Y != NewValue)
193   Вызывает OnNumericCommitted_Y.ExecuteIfBound(NewValue, ETextCommit::Default)
194   Записывает в LastSliderCommittedValue_Y значение NewValue
```

<a id="sym-1040000"></a>

## SVector2DSlider::SyncValues

Source/Editor/GraphEditor/Public/KismetPins/SVector2DSlider.h, строка 198 · function

```
void SVector2DSlider::SyncValues()
```

AST · строки 198–202

```
200 Записывает в SliderValue_X значение LastSliderCommittedValue_X = GetTypeInValue_X().GetValue()
201 Записывает в SliderValue_Y значение LastSliderCommittedValue_Y = GetTypeInValue_Y().GetValue()
```

